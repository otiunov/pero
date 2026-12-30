//! The trim of the log of the daemon on macOS.
//!
//! launchd sends the standard error of the daemon to one file, which the daemon holds open
//! and never reopens. So the file cannot be replaced: the trim copies the tail of the file
//! to its head and cuts the file there, in place. With a writer in append mode every later
//! line lands at the new end; lines written between the last look and the cut are lost.
//!
//! This is the only file that the crate writes. It is opened without creating and without
//! truncating, never through a link, and nothing else of the file system is changed.

use std::fs::OpenOptions;
use std::io;
use std::os::unix::fs::{FileExt, MetadataExt};

use super::error::DaemonLogError;
use super::report::DaemonLog;

/// The name of the log file of the daemon on macOS, directly in the data root.
pub const DAEMON_LOG_FILE: &str = "daemon.log";
/// The log of the daemon is trimmed when it is longer than this: 16 MiB.
pub const DAEMON_LOG_MAX_BYTES: u64 = 16_777_216;
/// The most that a trim keeps of the log of the daemon: 4 MiB.
pub const DAEMON_LOG_KEEP_BYTES: u64 = 4_194_304;

/// The length of the one buffer of a trim.
const BUFFER_BYTES: usize = 65_536;

/// When the log of the daemon is trimmed, and to what.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DaemonLogLimits {
    /// The log is trimmed when it is longer than this.
    pub max_bytes: u64,
    /// The most that a trim keeps. More than `max_bytes` is taken as `max_bytes`.
    pub keep_bytes: u64,
}

/// `DAEMON_LOG_MAX_BYTES` and `DAEMON_LOG_KEEP_BYTES`.
impl Default for DaemonLogLimits {
    fn default() -> DaemonLogLimits {
        DaemonLogLimits {
            max_bytes: DAEMON_LOG_MAX_BYTES,
            keep_bytes: DAEMON_LOG_KEEP_BYTES,
        }
    }
}

/// The path of the log file of the daemon on macOS for a data root: the data root without
/// the `/` characters at its end, then `/daemon.log`. 232 writes this path into the service
/// setup. The function asks nothing of the file system.
pub fn daemon_log_path(data_root: &str) -> String {
    format!("{}/{DAEMON_LOG_FILE}", data_root.trim_end_matches('/'))
}

/// A moment of a trim between two of its steps. Only a test acts there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Moment {
    /// The file was looked at and is to be opened.
    Looked,
    /// The file was opened and its length read; the end of a line is to be searched.
    Measured,
    /// The kept part is known and is to be copied. `start` is where it begins.
    Placed {
        /// The position at which the kept part begins.
        start: u64,
    },
    /// The kept part was copied; the length is to be read once more.
    Copied,
}

/// Trims the file at `path` when it is longer than the bound. `user` is the user the cleanup
/// runs as.
pub(crate) fn trim(
    path: &str,
    limits: DaemonLogLimits,
    user: u32,
) -> Result<DaemonLog, DaemonLogError> {
    trim_with(path, limits, user, &mut |_| {})
}

/// The trim, with `between` called at every [`Moment`].
pub(crate) fn trim_with(
    path: &str,
    limits: DaemonLogLimits,
    user: u32,
    between: &mut dyn FnMut(Moment),
) -> Result<DaemonLog, DaemonLogError> {
    let refused = |source: io::Error| DaemonLogError::Io {
        path: path.to_owned(),
        source,
    };
    let changed = || DaemonLogError::Changed {
        path: path.to_owned(),
    };

    // The look, which follows no link.
    let look = match std::fs::symlink_metadata(path) {
        Ok(look) => look,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(DaemonLog::Absent),
        Err(error) => return Err(refused(error)),
    };
    if !look.file_type().is_file() {
        return Err(DaemonLogError::NotAFile {
            path: path.to_owned(),
        });
    }
    if look.nlink() > 1 {
        return Err(DaemonLogError::SeveralNames {
            path: path.to_owned(),
            names: look.nlink(),
        });
    }
    if look.uid() != user {
        return Err(DaemonLogError::NotOwner {
            path: path.to_owned(),
            owner: look.uid(),
            user,
        });
    }
    if look.len() <= limits.max_bytes {
        return Ok(DaemonLog::Within { bytes: look.len() });
    }
    between(Moment::Looked);

    // The open, without creating and without truncating. What was opened must be what the
    // look saw.
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .map_err(refused)?;
    let opened = file.metadata().map_err(refused)?;
    if !opened.file_type().is_file()
        || opened.nlink() != 1
        || opened.uid() != user
        || opened.dev() != look.dev()
        || opened.ino() != look.ino()
    {
        return Err(changed());
    }
    let length = opened.len();
    if length <= limits.max_bytes {
        return Ok(DaemonLog::Within { bytes: length });
    }
    let keep = limits.keep_bytes.min(limits.max_bytes);
    let from = length - keep;
    between(Moment::Measured);

    let mut buffer = vec![0_u8; BUFFER_BYTES];
    let start = match line_start(&file, from, length, &mut buffer).map_err(refused)? {
        Search::Found(start) => start,
        Search::None => from,
        Search::Shorter => return Err(changed()),
    };
    between(Moment::Placed { start });

    // The kept part goes to the head of the file.
    if !copy(&file, start, length, 0, &mut buffer).map_err(refused)? {
        return Err(changed());
    }
    between(Moment::Copied);

    // What the writer added in the meantime goes behind it.
    let grown = file.metadata().map_err(refused)?.len();
    if grown < length {
        return Err(changed());
    }
    if grown > length
        && !copy(&file, length, grown, length - start, &mut buffer).map_err(refused)?
    {
        return Err(changed());
    }

    // The cut.
    let after = grown - start;
    file.set_len(after).map_err(refused)?;
    Ok(DaemonLog::Trimmed {
        before: grown,
        after,
    })
}

/// What the search for the beginning of a line found.
enum Search {
    /// The position behind the first line feed of the tail.
    Found(u64),
    /// The tail holds no line feed before its last byte.
    None,
    /// A read gave no byte: the file became shorter.
    Shorter,
}

/// The position `p + 1` for the first line feed at a position `p` with `from <= p` and
/// `p + 1 < length`.
fn line_start<F: FileExt>(
    file: &F,
    from: u64,
    length: u64,
    buffer: &mut [u8],
) -> io::Result<Search> {
    let end = length.saturating_sub(1);
    let mut position = from;
    while position < end {
        let wanted = wanted(end - position, buffer.len());
        let read = read_some(file, &mut buffer[..wanted], position)?;
        if read == 0 {
            return Ok(Search::Shorter);
        }
        if let Some(index) = buffer[..read].iter().position(|byte| *byte == b'\n') {
            return Ok(Search::Found(position + index as u64 + 1));
        }
        position += read as u64;
    }
    Ok(Search::None)
}

/// Copies the bytes from `from` to `end` to the positions from `to` on, in rising order: a
/// position is written only after every position before it. `to` is never behind `from`, so
/// a part that overlaps its target is copied whole.
///
/// `false` when a read gave no byte before the end of the part: the file became shorter. No
/// read is tried again then.
pub(crate) fn copy<F: FileExt>(
    file: &F,
    from: u64,
    end: u64,
    to: u64,
    buffer: &mut [u8],
) -> io::Result<bool> {
    let mut done: u64 = 0;
    while from + done < end {
        let wanted = wanted(end - from - done, buffer.len());
        let read = read_some(file, &mut buffer[..wanted], from + done)?;
        if read == 0 {
            return Ok(false);
        }
        file.write_all_at(&buffer[..read], to + done)?;
        done += read as u64;
    }
    Ok(true)
}

/// How many bytes one read asks for: what is left, and no more than the buffer.
fn wanted(left: u64, buffer: usize) -> usize {
    usize::try_from(left).map_or(buffer, |left| left.min(buffer))
}

/// One read at a position. A read that a signal interrupted is made again.
fn read_some<F: FileExt>(file: &F, buffer: &mut [u8], position: u64) -> io::Result<usize> {
    loop {
        match file.read_at(buffer, position) {
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            answer => return answer,
        }
    }
}
