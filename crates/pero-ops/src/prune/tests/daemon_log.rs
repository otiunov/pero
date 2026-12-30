//! Case 83: the trim of the log of the daemon, with the test acting between its steps.
//!
//! Every file is a file of the test's own `TempDir`. The test itself changes such a file
//! only as a second writer or a hand would: it appends, cuts, and moves another file of the
//! same folder over the name.

use std::cell::{Cell, RefCell};
use std::fs::OpenOptions;
use std::io::{self, Read, Write};
use std::os::unix::fs::{FileExt, MetadataExt};
use std::path::PathBuf;

use tempfile::TempDir;

use crate::prune::daemon_log::{Moment, copy, trim, trim_with};
use crate::{DaemonLog, DaemonLogError, DaemonLogLimits, daemon_log_path};

/// The bounds of most variants: trimmed above 1 000 bytes, to 300.
const LIMITS: DaemonLogLimits = DaemonLogLimits {
    max_bytes: 1_000,
    keep_bytes: 300,
};

/// `count` lines of 40 bytes each, numbered from `first`: 39 bytes and a line feed.
fn lines(first: usize, count: usize) -> Vec<u8> {
    let mut text = Vec::new();
    for number in first..first + count {
        text.extend_from_slice(format!("line {number:034}\n").as_bytes());
    }
    assert_eq!(text.len(), count * 40);
    text
}

/// A data root of the test with a log of the daemon in it.
struct Log {
    /// Removes the folder when the test ends.
    _tmp: TempDir,
    folder: PathBuf,
    path: String,
    /// The owner of the folder, which is the user of the test.
    user: u32,
}

impl Log {
    fn new(content: &[u8]) -> Log {
        let tmp = tempfile::tempdir().unwrap();
        let folder = tmp.path().canonicalize().unwrap().join("data");
        std::fs::create_dir(&folder).unwrap();
        let path = daemon_log_path(folder.to_str().unwrap());
        assert_eq!(PathBuf::from(&path), folder.join("daemon.log"));
        std::fs::write(&path, content).unwrap();
        let user = std::fs::metadata(&folder).unwrap().uid();
        Log {
            _tmp: tmp,
            folder,
            path,
            user,
        }
    }

    fn content(&self) -> Vec<u8> {
        std::fs::read(&self.path).unwrap()
    }

    /// Cuts the file as a hand would, through a handle of the test.
    fn cut(&self, length: u64) {
        OpenOptions::new()
            .write(true)
            .open(&self.path)
            .unwrap()
            .set_len(length)
            .unwrap();
    }

    /// The names in the data root.
    fn names(&self) -> Vec<String> {
        let mut names: Vec<_> = std::fs::read_dir(&self.folder)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    /// The trim, with the moments it passed and what the test does at each.
    fn trim_with(
        &self,
        limits: DaemonLogLimits,
        mut act: impl FnMut(Moment),
    ) -> (Result<DaemonLog, DaemonLogError>, Vec<Moment>) {
        let mut moments = Vec::new();
        let result = trim_with(&self.path, limits, self.user, &mut |moment| {
            moments.push(moment);
            act(moment);
        });
        (result, moments)
    }
}

fn is_changed(result: &Result<DaemonLog, DaemonLogError>, log: &Log) -> bool {
    matches!(result, Err(DaemonLogError::Changed { path }) if *path == log.path)
}

// Case 83 (a): a writer in append mode writes between the copy and the last look.
#[test]
fn case_83_a_what_a_writer_appends_before_the_last_look_is_kept_in_order() {
    let before = lines(0, 50);
    let added = lines(50, 3);
    let log = Log::new(&before);
    let inode = std::fs::metadata(&log.path).unwrap().ino();
    let (result, moments) = log.trim_with(LIMITS, |moment| {
        if moment == Moment::Copied {
            let mut writer = OpenOptions::new().append(true).open(&log.path).unwrap();
            writer.write_all(&added).unwrap();
        }
    });
    assert_eq!(
        result.unwrap(),
        DaemonLog::Trimmed {
            before: 2_120,
            after: 400
        }
    );
    assert_eq!(
        moments,
        [
            Moment::Looked,
            Moment::Measured,
            Moment::Placed { start: 1_720 },
            Moment::Copied
        ]
    );
    let mut expected = before[1_720..].to_vec();
    expected.extend_from_slice(&added);
    assert_eq!(log.content(), expected);
    // The same file, and no other entry.
    assert_eq!(std::fs::metadata(&log.path).unwrap().ino(), inode);
    assert_eq!(log.names(), ["daemon.log"]);
}

// Case 83 (b): the file became shorter between the copy and the last look.
#[test]
fn case_83_b_a_file_that_became_shorter_before_the_last_look_is_not_cut() {
    let log = Log::new(&lines(0, 50));
    let (result, _) = log.trim_with(LIMITS, |moment| {
        if moment == Moment::Copied {
            log.cut(1_500);
        }
    });
    assert!(is_changed(&result, &log), "{result:?}");
    assert_eq!(log.content().len(), 1_500);
}

// Case 83 (c): another file is at the name when it is opened.
#[test]
fn case_83_c_a_file_that_is_not_the_one_that_was_looked_at_is_not_written() {
    let first = lines(0, 50);
    let second = lines(1_000, 60);
    let log = Log::new(&first);
    let other = log.folder.join("other.log");
    std::fs::write(&other, &second).unwrap();
    // The test keeps the first file open, so that it can read it after it lost its name.
    let mut held = std::fs::File::open(&log.path).unwrap();

    let (result, moments) = log.trim_with(LIMITS, |moment| {
        if moment == Moment::Looked {
            std::fs::rename(&other, &log.path).unwrap();
        }
    });
    assert!(is_changed(&result, &log), "{result:?}");
    assert_eq!(moments, [Moment::Looked]);
    assert_eq!(log.content(), second);
    let mut still = Vec::new();
    held.read_to_end(&mut still).unwrap();
    assert_eq!(still, first);
    assert_eq!(log.names(), ["daemon.log"]);
}

// Case 83 (d): the file of another user.
#[test]
fn case_83_d_a_log_of_another_user_is_not_opened() {
    let before = lines(0, 50);
    let log = Log::new(&before);
    let mut moments = 0;
    let result = trim_with(&log.path, LIMITS, log.user + 1, &mut |_| moments += 1);
    assert!(
        matches!(
            &result,
            Err(DaemonLogError::NotOwner { path, owner, user })
                if *path == log.path && *owner == log.user && *user == log.user + 1
        ),
        "{result:?}"
    );
    assert_eq!(moments, 0);
    assert_eq!(log.content(), before);
}

// Case 83 (e): a kept part of three buffers, which overlaps the place it is copied to.
#[test]
fn case_83_e_a_kept_part_that_is_longer_than_the_buffer_is_copied_whole() {
    let before = lines(0, 7_500);
    let log = Log::new(&before);
    let limits = DaemonLogLimits {
        max_bytes: 250_000,
        keep_bytes: 200_000,
    };
    let result = trim(&log.path, limits, log.user);
    assert_eq!(
        result.unwrap(),
        DaemonLog::Trimmed {
            before: 300_000,
            after: 199_960
        }
    );
    assert!(log.content() == before[100_040..], "the kept part differs");

    // A second trim finds the file within its bound and changes nothing.
    assert_eq!(
        trim(&log.path, limits, log.user).unwrap(),
        DaemonLog::Within { bytes: 199_960 }
    );
    assert_eq!(log.content().len(), 199_960);
}

// Case 83 (f): the file is cut below the kept part before the copy.
#[test]
fn case_83_f_a_file_that_is_cut_below_the_kept_part_ends_the_trim() {
    let log = Log::new(&lines(0, 50));
    let (result, moments) = log.trim_with(LIMITS, |moment| {
        if let Moment::Placed { start } = moment {
            assert_eq!(start, 1_720);
            log.cut(start - 10);
        }
    });
    assert!(is_changed(&result, &log), "{result:?}");
    // The trim ended in the copy: it did not go on to its last look.
    assert_eq!(moments.last(), Some(&Moment::Placed { start: 1_720 }));
    assert_eq!(log.content(), lines(0, 50)[..1_710]);

    // The same before the search for the end of a line: the search ends at the read that
    // gives no byte.
    let log = Log::new(&lines(0, 50));
    let (result, moments) = log.trim_with(LIMITS, |moment| {
        if moment == Moment::Measured {
            log.cut(1_690);
        }
    });
    assert!(is_changed(&result, &log), "{result:?}");
    assert_eq!(moments.last(), Some(&Moment::Measured));
    assert_eq!(log.content(), lines(0, 50)[..1_690]);
}

// Case 83 (g): the file is cut inside the kept part before the copy.
#[test]
fn case_83_g_a_file_that_is_cut_inside_the_kept_part_ends_the_trim() {
    let before = lines(0, 50);
    let log = Log::new(&before);
    let (result, moments) = log.trim_with(LIMITS, |moment| {
        if let Moment::Placed { start } = moment {
            log.cut(start + 100);
        }
    });
    assert!(is_changed(&result, &log), "{result:?}");
    assert_eq!(moments.last(), Some(&Moment::Placed { start: 1_720 }));
    // The file was not cut: it has the length that the test gave it. Its head holds the
    // bytes of its tail that were copied before the read that gave no byte.
    let after = log.content();
    assert_eq!(after.len(), 1_820);
    assert_eq!(after[..100], before[1_720..1_820]);
    assert_eq!(after[100..], before[100..1_820]);
}

// OL2 to OL4 and OL6, with no writer beside the trim.
#[test]
fn a_log_that_is_absent_or_within_its_bound_is_left_alone() {
    let log = Log::new(&lines(0, 25));
    let mut moments = 0;
    let result = trim_with(&log.path, LIMITS, log.user, &mut |_| moments += 1);
    assert_eq!(result.unwrap(), DaemonLog::Within { bytes: 1_000 });
    assert_eq!(moments, 0);
    assert_eq!(log.content(), lines(0, 25));

    // Nothing at the path, and nothing is created.
    let absent = daemon_log_path(log.folder.join("deeper").to_str().unwrap());
    let result = trim(&absent, LIMITS, log.user);
    assert_eq!(result.unwrap(), DaemonLog::Absent);
    assert_eq!(log.names(), ["daemon.log"]);

    // A folder at the path is no regular file.
    let folder = Log::new(b"");
    let inner = folder.folder.join("inner");
    std::fs::create_dir_all(inner.join("daemon.log")).unwrap();
    let path = daemon_log_path(inner.to_str().unwrap());
    assert!(matches!(
        trim(&path, LIMITS, folder.user),
        Err(DaemonLogError::NotAFile { path: refused }) if refused == path
    ));

    // The file became shorter between the look and the open: within the bound, unchanged.
    let log = Log::new(&lines(0, 50));
    let (result, moments) = log.trim_with(LIMITS, |moment| {
        if moment == Moment::Looked {
            log.cut(800);
        }
    });
    assert_eq!(result.unwrap(), DaemonLog::Within { bytes: 800 });
    assert_eq!(moments, [Moment::Looked]);
    assert_eq!(log.content(), lines(0, 20));
}

/// A file of the test: its bytes, of which only the first `visible` can be read, as of a
/// file that became shorter. It gives at most `most` bytes to a read and records every call.
struct Fake {
    bytes: RefCell<Vec<u8>>,
    visible: usize,
    most: usize,
    /// How many reads are still to be answered as interrupted by a signal.
    interrupted: Cell<u32>,
    reads: RefCell<Vec<(u64, usize)>>,
    writes: RefCell<Vec<(u64, usize)>>,
}

impl Fake {
    fn new(bytes: Vec<u8>, visible: usize, most: usize) -> Fake {
        Fake {
            bytes: RefCell::new(bytes),
            visible,
            most,
            interrupted: Cell::new(0),
            reads: RefCell::new(Vec::new()),
            writes: RefCell::new(Vec::new()),
        }
    }
}

impl FileExt for Fake {
    fn read_at(&self, buffer: &mut [u8], offset: u64) -> io::Result<usize> {
        if self.interrupted.get() > 0 {
            self.interrupted.set(self.interrupted.get() - 1);
            return Err(io::Error::from(io::ErrorKind::Interrupted));
        }
        let offset = usize::try_from(offset).unwrap();
        let count = buffer
            .len()
            .min(self.most)
            .min(self.visible.saturating_sub(offset));
        buffer[..count].copy_from_slice(&self.bytes.borrow()[offset..offset + count]);
        self.reads.borrow_mut().push((offset as u64, count));
        Ok(count)
    }

    fn write_at(&self, buffer: &[u8], offset: u64) -> io::Result<usize> {
        let start = usize::try_from(offset).unwrap();
        self.bytes.borrow_mut()[start..start + buffer.len()].copy_from_slice(buffer);
        self.writes.borrow_mut().push((offset, buffer.len()));
        Ok(buffer.len())
    }
}

// OL8: the copy goes in rising order, also with reads that give less than was asked.
#[test]
fn the_copy_writes_every_position_after_the_positions_before_it() {
    let bytes: Vec<u8> = (0..40).collect();
    let file = Fake::new(bytes.clone(), 40, 5);
    file.interrupted.set(2);
    let mut buffer = [0_u8; 8];
    // The part from 10 to 40 goes to 3: it overlaps its target.
    assert!(copy(&file, 10, 40, 3, &mut buffer).unwrap());
    assert_eq!(file.bytes.borrow()[3..33], bytes[10..40]);
    assert_eq!(file.bytes.borrow()[..3], bytes[..3]);
    let writes = file.writes.borrow();
    assert_eq!(writes.len(), 6);
    let mut next = 3;
    for (offset, count) in writes.iter() {
        assert_eq!(*offset, next);
        next += *count as u64;
    }
    assert_eq!(next, 33);
    // Nothing was read behind the end of the part.
    assert_eq!(file.reads.borrow().last(), Some(&(35, 5)));

    // An empty part is no read and no write.
    let file = Fake::new(bytes, 40, 5);
    assert!(copy(&file, 40, 40, 0, &mut buffer).unwrap());
    assert!(file.reads.borrow().is_empty() && file.writes.borrow().is_empty());
}

// OL16: a read that gives no byte ends the copy, and no read is tried again.
#[test]
fn a_read_that_gives_no_byte_ends_the_copy_at_once() {
    let bytes: Vec<u8> = (0..40).collect();
    // Only the first 18 bytes can be read: the file became shorter.
    let file = Fake::new(bytes, 18, 5);
    let mut buffer = [0_u8; 8];
    assert!(!copy(&file, 10, 40, 0, &mut buffer).unwrap());
    // Two reads that gave bytes, and one that gave none, which is the last call.
    assert_eq!(*file.reads.borrow(), [(10, 5), (15, 3), (18, 0)]);
    assert_eq!(*file.writes.borrow(), [(0, 5), (5, 3)]);
}
