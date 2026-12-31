//! The log file: no process, a temporary folder. The tests of 121-wrapper-logs, and cases
//! 42 and 43 of 123-wrapper-log-cap: the file under a cap, against a plain model that
//! keeps every entry in a list and builds the whole file anew.

use std::error::Error;
use std::path::{Path, PathBuf};

use pero_contracts::Timestamp;
use pero_contracts::step_log::{LogEntry, LogGap, LogHeader, LogPosition, LogStream, encode_line};

use crate::{DEFAULT_LOG_CAP, LogFile, LogFileError, MAX_LOG_CAP, MIN_LOG_CAP};

use super::support::t0;

const HEADER: &[u8] = b"pero-log 1\n";

/// G1, G4, G5.
#[test]
fn create_writes_the_header_and_append_writes_behind_it() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("attempt-1.log");
    std::fs::write(folder.path().join(".attempt-1.log.tmp"), b"left behind").unwrap();

    let mut log = LogFile::create(&path).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), HEADER);
    assert!(!folder.path().join(".attempt-1.log.tmp").exists());

    log.append(b"one\n").unwrap();
    log.append(b"").unwrap();
    log.append(b"two\n").unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"pero-log 1\none\ntwo\n");
}

/// G3, 4.5.
#[test]
fn a_log_that_cannot_be_created_names_its_path_and_leaves_nothing() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("missing").join("attempt-1.log");
    let error = LogFile::create(&path).unwrap_err();
    assert_eq!(
        error.to_string(),
        format!("cannot create the log file {}", path.display())
    );
    assert_eq!(
        error
            .source()
            .unwrap()
            .downcast_ref::<std::io::Error>()
            .unwrap()
            .kind(),
        std::io::ErrorKind::NotFound
    );
    assert_eq!(std::fs::read_dir(folder.path()).unwrap().count(), 0);

    // A folder at the path of the log: the rename fails, and the temporary file is removed.
    let taken = folder.path().join("attempt-2.log");
    std::fs::create_dir(&taken).unwrap();
    assert!(matches!(
        LogFile::create(&taken),
        Err(LogFileError::Create { .. })
    ));
    assert!(!folder.path().join(".attempt-2.log.tmp").exists());
    assert!(taken.is_dir());

    for path in ["/", ""] {
        match LogFile::create(std::path::Path::new(path)) {
            Err(LogFileError::Create { source, .. }) => {
                assert_eq!(source.kind(), std::io::ErrorKind::InvalidInput);
            }
            other => panic!("expected Create, found {other:?}"),
        }
    }
}

/// A line of output of exactly `len` bytes with its line feed, written at T0 + `number` ms.
fn entry(number: u64, len: usize) -> Vec<u8> {
    let at = Timestamp::from_unix_millis(t0().as_unix_millis() + number as i64).unwrap();
    let stream = if number.is_multiple_of(2) {
        LogStream::Out
    } else {
        LogStream::Err
    };
    let letter = char::from(b'a' + (number % 26) as u8);
    let text: String = std::iter::repeat_n(letter, len - 30).collect();
    let mut out = Vec::new();
    encode_line(&mut out, at, stream, false, &text).unwrap();
    assert_eq!(out.len(), len);
    out
}

/// The model of CF2 to CF4, in the plainest way: every entry in a list, and the file
/// built anew from the list whenever it is asked for.
struct Model {
    cap: u64,
    all: Vec<Vec<u8>>,
    /// Once a drop was made: the number of entries of the head, the number of the first
    /// entry of the tail, and the number of the entry that caused the latest drop.
    dropped: Option<(usize, usize, usize)>,
    drops: usize,
}

impl Model {
    fn new(cap: u64) -> Model {
        Model {
            cap,
            all: Vec::new(),
            dropped: None,
            drops: 0,
        }
    }

    fn sum(&self, from: usize, to: usize) -> u64 {
        self.all[from..to]
            .iter()
            .map(|entry| entry.len() as u64)
            .sum()
    }

    /// The header and, with a drop, the note of the file as it is.
    fn frame(&self) -> (Vec<u8>, Vec<u8>) {
        let mut header = Vec::new();
        let mut note = Vec::new();
        match self.dropped {
            None => LogHeader::default().encode(&mut header),
            Some((head, tail, cause)) => {
                LogHeader {
                    gap_at: Some(LogPosition::new(self.sum(0, head))),
                }
                .encode(&mut header);
                let Ok(LogEntry::Line(line)) =
                    LogEntry::decode(self.all[cause].strip_suffix(b"\n").unwrap())
                else {
                    panic!("the entry {cause} is no line");
                };
                LogEntry::Gap(LogGap {
                    at: line.at,
                    bytes: self.sum(head, tail),
                    lines: (tail - head) as u64,
                })
                .encode(&mut note)
                .unwrap();
            }
        }
        (header, note)
    }

    fn file(&self) -> Vec<u8> {
        let (header, note) = self.frame();
        let (head, tail) = self.dropped.map_or((0, 0), |(head, tail, _)| (head, tail));
        let mut file = header;
        file.extend(self.all[..head].iter().flatten());
        file.extend(note);
        file.extend(self.all[tail..].iter().flatten());
        file
    }

    fn push(&mut self, entry: Vec<u8>) {
        let file_len = self.file().len() as u64;
        if file_len + entry.len() as u64 > self.cap {
            let quarter = self.cap / 4;
            // The head: the longest run of the first entries of at most a quarter.
            let head = match self.dropped {
                Some((head, _, _)) => head,
                None => (0..=self.all.len())
                    .take_while(|count| self.sum(0, *count) <= quarter)
                    .last()
                    .unwrap(),
            };
            // The entries that the file holds behind its head, with their offsets in it.
            let (header, note) = self.frame();
            let first = self.dropped.map_or(head, |(_, tail, _)| tail);
            let mut offset = header.len() as u64 + self.sum(0, head) + note.len() as u64;
            let mut tail = self.all.len();
            for number in first..self.all.len() {
                if offset >= self.cap - quarter {
                    tail = number;
                    break;
                }
                offset += self.all[number].len() as u64;
            }
            self.dropped = Some((head, tail, self.all.len()));
            self.drops += 1;
        }
        self.all.push(entry);
    }
}

/// Xorshift on 64 bits.
struct Generator(u64);

impl Generator {
    fn below(&mut self, bound: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % bound
    }

    /// Mostly short entries, some of the largest size, some of the smallest.
    fn len(&mut self) -> usize {
        let len = match self.below(100) {
            0..60 => 30 + self.below(200),
            60..90 => 30 + self.below(4_000),
            90..97 => 16_414 - self.below(40),
            _ => 30,
        };
        len as usize
    }
}

struct Scene {
    _folder: tempfile::TempDir,
    path: PathBuf,
    temporary: PathBuf,
}

fn scene() -> Scene {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("attempt-1.log");
    let temporary = folder.path().join(".attempt-1.log.tmp");
    Scene {
        _folder: folder,
        path,
        temporary,
    }
}

fn names(path: &Path) -> Vec<String> {
    super::support::names(path.parent().unwrap())
}

/// Case 42 (CF1): the bounds of a cap, and the default.
#[test]
fn a_cap_is_taken_into_its_bounds() {
    let scene = scene();
    for (given, cap) in [
        (0, MIN_LOG_CAP),
        (MIN_LOG_CAP - 1, MIN_LOG_CAP),
        (100_000, 100_000),
        (MAX_LOG_CAP + 1, MAX_LOG_CAP),
        (u64::MAX, MAX_LOG_CAP),
    ] {
        assert_eq!(LogFile::with_cap(&scene.path, given).unwrap().cap(), cap);
        assert_eq!(std::fs::read(&scene.path).unwrap(), HEADER);
    }
    assert_eq!(LogFile::create(&scene.path).unwrap().cap(), DEFAULT_LOG_CAP);
    assert_eq!(DEFAULT_LOG_CAP, 52_428_800);
}

/// Case 42 (CF3, CF4, CF6, CF10, CR1): generated entries, one in a call and several in a
/// call, against the model after every call.
#[test]
fn generated_entries_give_the_file_of_the_model_after_every_call() {
    for (cap, seed, in_a_call) in [(65_536, 11, 1), (100_000, 12, 1), (65_536, 13, 9)] {
        let scene = scene();
        let mut log = LogFile::with_cap(&scene.path, cap).unwrap();
        let mut model = Model::new(cap);
        let mut generator = Generator(seed);
        let mut number = 0;
        while number < 1_500 {
            let mut call = Vec::new();
            for _ in 0..in_a_call {
                let entry = entry(number, generator.len());
                call.extend_from_slice(&entry);
                model.push(entry);
                number += 1;
            }
            log.append(&call).unwrap();
            let file = std::fs::read(&scene.path).unwrap();
            assert!(file.len() as u64 <= cap, "{} bytes", file.len());
            assert!(
                file == model.file(),
                "cap {cap}, seed {seed}: the file differs from the model after the entry {number}"
            );
            assert_eq!(names(&scene.path), ["attempt-1.log"]);
        }
        assert!(model.drops >= 30, "{} drops", model.drops);
    }
}

/// Case 42 (CR2): a cap whose quarter is more than one block of the copy, so the head and
/// the tail are each copied in several blocks.
#[test]
fn a_head_and_a_tail_of_several_blocks_are_copied_whole() {
    let cap = 1_048_576;
    let scene = scene();
    let mut log = LogFile::with_cap(&scene.path, cap).unwrap();
    let mut model = Model::new(cap);
    let mut generator = Generator(14);
    let mut drops = 0;
    for number in 0..2_500 {
        let entry = entry(number, 30 + generator.below(3_000) as usize);
        log.append(&entry).unwrap();
        model.push(entry);
        if model.drops > drops {
            drops = model.drops;
            let (head, tail, _) = model.dropped.unwrap();
            assert!(model.sum(0, head) > 65_536 * 3);
            assert!(model.sum(tail, model.all.len() - 1) > 65_536 * 3);
            assert!(std::fs::read(&scene.path).unwrap() == model.file());
        }
    }
    assert!(drops >= 3, "{drops} drops");
    assert!(std::fs::read(&scene.path).unwrap() == model.file());
    assert_eq!(names(&scene.path), ["attempt-1.log"]);
}

/// Case 42 (CV2, CR1, CY3): a handle that was opened before a drop goes on showing the
/// replaced file, and the new file takes the name.
#[test]
fn a_drop_replaces_the_file_and_leaves_the_replaced_one_as_it_was() {
    let scene = scene();
    let mut log = LogFile::with_cap(&scene.path, MIN_LOG_CAP).unwrap();
    for number in 0..65 {
        log.append(&entry(number, 1_000)).unwrap();
    }
    let before = std::fs::read(&scene.path).unwrap();
    assert_eq!(before.len(), 65_011);
    let old = std::fs::File::open(&scene.path).unwrap();

    log.append(&entry(65, 1_000)).unwrap();
    let after = std::fs::read(&scene.path).unwrap();
    assert_eq!(after.len(), 32_071);
    assert!(after.starts_with(b"pero-log 1 gap=16000\n"));
    let note = b"2026-12-25T03:00:00.065Z gap bytes=34000 lines=34\n";
    assert_eq!(&after[21 + 16_000..21 + 16_000 + note.len()], note);
    assert!(after.ends_with(&entry(65, 1_000)));

    let mut through_old = Vec::new();
    std::io::Read::read_to_end(&mut &old, &mut through_old).unwrap();
    assert!(through_old == before);
    assert_eq!(names(&scene.path), ["attempt-1.log"]);
}

/// Case 43 (CE5, CE6): a folder at the temporary name fails the drop; the value then
/// writes nothing more, and no file changes.
#[test]
fn a_drop_that_fails_is_a_replace_error_and_every_later_call_an_append_error() {
    let scene = scene();
    let mut log = LogFile::with_cap(&scene.path, MIN_LOG_CAP).unwrap();
    std::fs::create_dir(&scene.temporary).unwrap();
    for number in 0..65 {
        log.append(&entry(number, 1_000)).unwrap();
    }
    let before = std::fs::read(&scene.path).unwrap();

    let error = log.append(&entry(65, 1_000)).unwrap_err();
    let LogFileError::Replace { path, source } = &error else {
        panic!("expected Replace, found {error:?}");
    };
    assert_eq!(path, &scene.path);
    assert_eq!(source.kind(), std::io::ErrorKind::IsADirectory);
    assert_eq!(
        error.to_string(),
        format!(
            "cannot drop the middle of the log file {}",
            scene.path.display()
        )
    );

    for later in [entry(66, 30), Vec::new(), entry(67, 1_000)] {
        match log.append(&later) {
            Err(LogFileError::Append { path, .. }) => assert_eq!(path, scene.path),
            other => panic!("expected Append, found {other:?}"),
        }
    }
    assert!(std::fs::read(&scene.path).unwrap() == before);
    assert!(scene.temporary.is_dir());
    assert_eq!(std::fs::read_dir(&scene.temporary).unwrap().count(), 0);
    assert_eq!(names(&scene.path), [".attempt-1.log.tmp", "attempt-1.log"]);
}

/// Case 42 (CE1, CE2, CE6): bytes that are no whole entries are refused before anything
/// is written, and the entry that causes a drop must be a line of output.
#[test]
fn bytes_that_are_no_entries_are_refused_with_invalid_input() {
    let invalid = |result: Result<(), LogFileError>| match result {
        Err(LogFileError::Append { source, .. }) => {
            assert_eq!(source.kind(), std::io::ErrorKind::InvalidInput);
        }
        other => panic!("expected Append, found {other:?}"),
    };

    // No line feed at the end.
    let scene_1 = scene();
    let mut log = LogFile::with_cap(&scene_1.path, MIN_LOG_CAP).unwrap();
    let mut bytes = entry(0, 100);
    bytes.extend_from_slice(b"abc");
    invalid(log.append(&bytes));
    assert_eq!(std::fs::read(&scene_1.path).unwrap(), HEADER);
    assert!(matches!(
        log.append(&entry(1, 100)),
        Err(LogFileError::Append { .. })
    ));
    assert_eq!(std::fs::read(&scene_1.path).unwrap(), HEADER);

    // An entry of one byte more than the longest.
    let scene_2 = scene();
    let mut log = LogFile::with_cap(&scene_2.path, MIN_LOG_CAP).unwrap();
    log.append(&entry(0, 16_414)).unwrap();
    let mut bytes = entry(1, 100);
    bytes.extend(std::iter::repeat_n(b'x', 16_414));
    bytes.push(b'\n');
    invalid(log.append(&bytes));
    assert_eq!(std::fs::read(&scene_2.path).unwrap().len(), 11 + 16_414);

    // What does not fit is no line of output: the entries in front of it are written, and
    // nothing is replaced.
    let scene_3 = scene();
    let mut log = LogFile::with_cap(&scene_3.path, MIN_LOG_CAP).unwrap();
    for number in 0..65 {
        log.append(&entry(number, 1_000)).unwrap();
    }
    let mut bytes = entry(65, 400);
    bytes.extend(std::iter::repeat_n(b'x', 199));
    bytes.push(b'\n');
    invalid(log.append(&bytes));
    let file = std::fs::read(&scene_3.path).unwrap();
    assert_eq!(file.len(), 65_411);
    assert!(file.starts_with(HEADER));
    assert_eq!(names(&scene_3.path), ["attempt-1.log"]);
}

/// What a file with a note says of its drop: the position that the header names, and the
/// bytes and the lines of the note that stands there.
fn dropped(file: &[u8]) -> (u64, u64, u64) {
    let (header, header_len) = LogHeader::decode(file).unwrap();
    let at = header.gap_at.expect("the header names a note").get();
    let rest = &file[header_len + at as usize..];
    let line = &rest[..rest.iter().position(|byte| *byte == b'\n').unwrap()];
    match LogEntry::decode(line).unwrap() {
        LogEntry::Gap(gap) => (at, gap.bytes, gap.lines),
        LogEntry::Line(line) => panic!("a line stands where the note must: {line:?}"),
    }
}

/// The file of a log with the smallest cap after a first entry of `first` bytes and 64
/// entries of 1 024 bytes, which is one drop; it is also the file of the model.
fn after_one_drop(first: usize) -> Vec<u8> {
    let scene = scene();
    let mut log = LogFile::with_cap(&scene.path, MIN_LOG_CAP).unwrap();
    let mut model = Model::new(MIN_LOG_CAP);
    for number in 0..65 {
        let entry = entry(number, if number == 0 { first } else { 1_024 });
        log.append(&entry).unwrap();
        model.push(entry);
    }
    assert_eq!(model.drops, 1);
    let file = std::fs::read(&scene.path).unwrap();
    assert!(file == model.file(), "the file differs from the model");
    file
}

/// CF4, point 2 (code review 1, F3): the head is the longest run of the first entries
/// that has at most a quarter of the cap, 16 384 bytes: a run of exactly that length is
/// the head, and one byte more is not.
#[test]
fn the_head_ends_exactly_at_a_quarter_of_the_cap() {
    // 16 entries of 1 024 bytes are 16 384 bytes: all of them are the head.
    let (at, _, _) = dropped(&after_one_drop(1_024));
    assert_eq!(at, 16_384);
    // One byte less: the 16 entries are the head, and a 17th does not fit.
    let (at, _, _) = dropped(&after_one_drop(1_023));
    assert_eq!(at, 16_383);
    // One byte more: the 16th entry would end at 16 385, so the head is 15 entries.
    let (at, _, _) = dropped(&after_one_drop(1_025));
    assert_eq!(at, 1_025 + 14 * 1_024);
}

/// CF4, point 4 (code review 1, F3): the tail begins with the first entry that begins in
/// the file at three quarters of the cap, the offset 49 152, or later: an entry that
/// begins exactly there is kept, and one that begins a byte in front of it is dropped.
#[test]
fn the_tail_begins_exactly_at_three_quarters_of_the_cap() {
    // With a header of 11 bytes and a first entry of 1 013, the entry i begins at the
    // offset 1 024 * i. The head is the entries 0 to 15 in all three runs.
    //
    // The entry 48 begins at 49 152: it is the first of the tail, and the entries 16 to
    // 47 are dropped.
    let file = after_one_drop(1_013);
    assert_eq!(dropped(&file), (1_013 + 15 * 1_024, 32 * 1_024, 32));
    let kept = [entry(48, 1_024), entry(49, 1_024)].concat();
    let tail_at = 21 + 1_013 + 15 * 1_024 + 50;
    assert!(file[tail_at..].starts_with(&kept));

    // The entry 48 begins at 49 151, one byte in front: it is dropped too, and the tail
    // begins with the entry 49.
    let file = after_one_drop(1_012);
    assert_eq!(dropped(&file), (1_012 + 15 * 1_024, 33 * 1_024, 33));
    let tail_at = 21 + 1_012 + 15 * 1_024 + 50;
    assert!(file[tail_at..].starts_with(&entry(49, 1_024)));

    // The entry 48 begins at 49 153, one byte behind: it is kept, and the entry 47, which
    // begins at 48 129, is the last that is dropped.
    let file = after_one_drop(1_014);
    assert_eq!(dropped(&file), (1_014 + 15 * 1_024, 32 * 1_024, 32));
    let tail_at = 21 + 1_014 + 15 * 1_024 + 50;
    assert!(file[tail_at..].starts_with(&entry(48, 1_024)));
}

/// CR2, CE5, CE6, CR6, CY4 (code review 1, F2): a drop whose copy meets the end of the
/// file too early fails as `Replace` with the kind `UnexpectedEof`. The file that has the
/// name of the log is untouched, because the rename comes only after the whole copy; the
/// temporary file, which this call created, is removed; and the value writes nothing more.
#[test]
fn a_copy_that_reads_short_fails_the_drop_and_leaves_the_log_and_no_temporary_file() {
    // The file is cut through a second handle, to three lengths: inside the tail, between
    // the head and the tail, and inside the head. The head is the bytes 11 to 16 011, the
    // tail the bytes 50 011 to 65 011.
    for cut_to in [60_000, 30_000, 5_000] {
        let scene = scene();
        let mut log = LogFile::with_cap(&scene.path, MIN_LOG_CAP).unwrap();
        for number in 0..65 {
            log.append(&entry(number, 1_000)).unwrap();
        }
        std::fs::OpenOptions::new()
            .write(true)
            .open(&scene.path)
            .unwrap()
            .set_len(cut_to)
            .unwrap();
        let before = std::fs::read(&scene.path).unwrap();
        assert_eq!(before.len() as u64, cut_to);

        let error = log.append(&entry(65, 1_000)).unwrap_err();
        let LogFileError::Replace { path, source } = &error else {
            panic!("cut to {cut_to}: expected Replace, found {error:?}");
        };
        assert_eq!(path, &scene.path);
        assert_eq!(
            source.kind(),
            std::io::ErrorKind::UnexpectedEof,
            "cut to {cut_to}"
        );

        // The name of the log still leads to the file that was there, byte for byte, and
        // not to a new file without its tail.
        assert!(
            std::fs::read(&scene.path).unwrap() == before,
            "cut to {cut_to}: the file at the name of the log changed"
        );
        assert!(!scene.temporary.exists(), "cut to {cut_to}");
        assert_eq!(names(&scene.path), ["attempt-1.log"]);

        // The log is given up: nothing more is written.
        for later in [entry(66, 30), Vec::new()] {
            assert!(matches!(
                log.append(&later),
                Err(LogFileError::Append { .. })
            ));
        }
        assert!(std::fs::read(&scene.path).unwrap() == before);
        assert_eq!(names(&scene.path), ["attempt-1.log"]);
    }
}

/// Case 45 of 124-wrapper-links (NG1, NG2, NK2): a leftover at the temporary name is
/// removed and never opened, at the creation and in front of a drop. A handle that was
/// opened on it before reads its old bytes, so it was neither emptied nor written.
#[test]
fn a_leftover_at_the_temporary_name_is_neither_emptied_nor_written() {
    use super::newfile::{LEFTOVER, assert_nothing, plain_file, read_through};

    let scene = scene();
    std::fs::write(&scene.temporary, LEFTOVER).unwrap();
    let old = std::fs::File::open(&scene.temporary).unwrap();
    let mut log = LogFile::with_cap(&scene.path, MIN_LOG_CAP).unwrap();
    assert_eq!(plain_file(&scene.path), HEADER);
    assert_nothing(&scene.temporary);
    assert_eq!(read_through(&old), LEFTOVER);

    for number in 0..65 {
        log.append(&entry(number, 1_000)).unwrap();
    }
    std::fs::write(&scene.temporary, LEFTOVER).unwrap();
    let old = std::fs::File::open(&scene.temporary).unwrap();
    log.append(&entry(65, 1_000)).unwrap();
    let after = plain_file(&scene.path);
    assert_eq!(after.len(), 32_071);
    assert!(after.starts_with(b"pero-log 1 gap=16000\n"));
    assert!(after.ends_with(&entry(65, 1_000)));
    assert_eq!(read_through(&old), LEFTOVER);
    assert_eq!(names(&scene.path), ["attempt-1.log"]);
}
