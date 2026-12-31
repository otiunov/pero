//! The log file of one attempt: created with its header through a temporary name and one
//! rename, appended to through the one handle of this value, and kept under a size cap.
//!
//! An entry that would take the file past the cap causes a drop: a new file with the
//! header that names a note, the head of the log, the note and the tail is written under
//! the temporary name and takes the name of the log by one rename. The file under the
//! temporary name is always one that the call created itself (`crate::newfile`): what had
//! that name and was no folder is removed and never opened. The head and the tail
//! are copied from the replaced file, through the handle that wrote it, with reads at
//! given offsets.
//!
//! Nothing here asks the system to write its buffers out, nothing moves the place of
//! writing of a handle, and no byte that is in a file with the name of a log is ever
//! changed or removed: a file is appended to at its end, or replaced as a whole.

use std::ffi::OsString;
use std::fs::File;
use std::io::{Error, ErrorKind, Write};
use std::os::unix::fs::FileExt;
use std::path::{Path, PathBuf};

use pero_contracts::Timestamp;
use pero_contracts::step_log::{LogEntry, LogGap, LogHeader, LogPosition, MAX_LINE_LEN};

use crate::newfile::open_new;

/// The cap of the log of a step that was given none: the most bytes that the log file of
/// one attempt has. 50 MiB.
pub const DEFAULT_LOG_CAP: u64 = 52_428_800;

/// The smallest cap. A smaller value is taken as this one.
pub const MIN_LOG_CAP: u64 = 65_536;

/// The largest cap, 64 MiB: what one call of the log reader of the state store looks at
/// (`pero_state::LOG_SCAN_LIMIT`). A larger value is taken as this one.
pub const MAX_LOG_CAP: u64 = 67_108_864;

/// The most bytes that one read or one write of the copy of a drop takes.
const COPY_BLOCK: usize = 65_536;

/// The most bytes of one entry, with its line feed.
const MAX_ENTRY_LEN: usize = MAX_LINE_LEN + 1;

/// The log file of one attempt, open for appending. It has one writer: this value.
///
/// It holds numbers, a path and one handle, and nothing that grows with the log.
#[derive(Debug)]
pub struct LogFile {
    /// The handle that wrote the whole file which has the name of the log. It stands at
    /// the end of that file, and nothing else writes to the file.
    file: File,
    /// The path that the file was created with.
    path: PathBuf,
    /// The temporary name: `.` + file name + `.tmp` in the folder of `path`.
    temporary: PathBuf,
    /// The cap, after the bounds were applied.
    cap: u64,
    /// `true` once a call returned an error: nothing more is written.
    failed: bool,
    /// The bytes of the file.
    len: u64,
    /// The bytes of the header of the file.
    header_len: u64,
    /// The bytes of the note of the file; 0 while it has none.
    note_len: u64,
    /// The bytes of the entries of the head, which stand directly behind the header.
    head_len: u64,
    /// `true` while the next entry may still belong to the head.
    head_open: bool,
    /// The bytes and the entries that were dropped since the log began.
    dropped_bytes: u64,
    dropped_lines: u64,
    /// The entries of the file behind its head that begin in front of `cap - cap / 4`.
    middle_lines: u64,
    /// The entries of the file behind its head that begin at `cap - cap / 4` or later.
    tail_lines: u64,
    /// The offset in the file of the first of them.
    tail_start: Option<u64>,
}

impl LogFile {
    /// Creates the log file at `path` with its header and nothing else, with the cap
    /// `DEFAULT_LOG_CAP`: the file is written under the name `.` + file name + `.tmp` in
    /// the same folder and then gets the name `path` by one rename, so that name always
    /// leads to a file with a complete header. A file that had the name before is replaced
    /// and never changed. The file under the temporary name is a new file of this call:
    /// what had that name and was no folder is removed, as a name, and never opened; a
    /// folder there fails the call and stays. No folder is created.
    pub fn create(path: &Path) -> Result<LogFile, LogFileError> {
        LogFile::with_cap(path, DEFAULT_LOG_CAP)
    }

    /// As `create`, with the cap `cap`: the file at `path` never has more bytes. A value
    /// below `MIN_LOG_CAP` or above `MAX_LOG_CAP` is taken as that bound.
    pub fn with_cap(path: &Path, cap: u64) -> Result<LogFile, LogFileError> {
        let failed = |source: Error| LogFileError::Create {
            path: path.to_path_buf(),
            source,
        };
        let Some(name) = path.file_name() else {
            return Err(failed(Error::new(
                ErrorKind::InvalidInput,
                "the path of a log file has no file name",
            )));
        };
        let mut temporary_name = OsString::from(".");
        temporary_name.push(name);
        temporary_name.push(".tmp");
        let temporary = path.with_file_name(temporary_name);

        // The temporary file is a new file of this call. After a failure here no file of
        // this call has the temporary name, and nothing more is removed.
        let mut file = open_new(&temporary).map_err(failed)?;
        let mut header = Vec::new();
        LogHeader::default().encode(&mut header);
        let written = file
            .write_all(&header)
            .and_then(|()| std::fs::rename(&temporary, path));
        if let Err(source) = written {
            // The error that is reported is the first one, also when the removal fails and
            // the temporary file stays behind.
            let _ = std::fs::remove_file(&temporary);
            return Err(failed(source));
        }
        let header_len = header.len() as u64;
        Ok(LogFile {
            file,
            path: path.to_path_buf(),
            temporary,
            cap: cap.clamp(MIN_LOG_CAP, MAX_LOG_CAP),
            failed: false,
            len: header_len,
            header_len,
            note_len: 0,
            head_len: 0,
            head_open: true,
            dropped_bytes: 0,
            dropped_lines: 0,
            middle_lines: 0,
            tail_lines: 0,
            tail_start: None,
        })
    }

    /// The cap of this log, after the bounds were applied.
    pub fn cap(&self) -> u64 {
        self.cap
    }

    /// Appends `entries`, which are whole encoded entries as `LogEncoder` writes them, to
    /// the log. An entry that would take the file past the cap is written after the middle
    /// of the log was dropped: a new file with the head, a note and the tail takes the
    /// place of the file, and the entry is appended to it. After an error this value
    /// writes nothing more.
    pub fn append(&mut self, entries: &[u8]) -> Result<(), LogFileError> {
        if self.failed {
            return Err(
                self.append_error(Error::other("the log was given up after an earlier error"))
            );
        }
        let result = self.append_checked(entries);
        if result.is_err() {
            self.failed = true;
        }
        result
    }

    fn append_checked(&mut self, entries: &[u8]) -> Result<(), LogFileError> {
        if entries.is_empty() {
            return Ok(());
        }
        // Nothing is written before all of `entries` is known to be whole entries of a
        // length that the bound of the file rests on.
        if entries.last() != Some(&b'\n') {
            return Err(self.append_error(Error::new(
                ErrorKind::InvalidInput,
                "the bytes for the log do not end with a line feed",
            )));
        }
        if entries
            .split_inclusive(|byte| *byte == b'\n')
            .any(|entry| entry.len() > MAX_ENTRY_LEN)
        {
            return Err(self.append_error(Error::new(
                ErrorKind::InvalidInput,
                "an entry for the log is longer than an entry may be",
            )));
        }

        // The entries that fit are written with one write, at the latest in front of a
        // drop and at the end of the call.
        // `entries[written..next]` are entries that fit and are not written yet.
        let part = |from: usize, to: usize| entries.get(from..to).unwrap_or(&[]);
        let mut written = 0;
        let mut next = 0;
        for entry in entries.split_inclusive(|byte| *byte == b'\n') {
            let pending = (next - written) as u64;
            if self.len + pending + entry.len() as u64 > self.cap {
                // The entries of this call in front of the one that does not fit are
                // written first, so the file that is replaced is whole.
                self.write(part(written, next))?;
                written = next;
                let at = self.time_of(entry)?;
                self.drop_middle(at)
                    .map_err(|source| LogFileError::Replace {
                        path: self.path.clone(),
                        source,
                    })?;
                // A drop always makes room for one entry: it is the first that is
                // appended to the new file.
            }
            next += entry.len();
        }
        self.write(part(written, next))
    }

    /// Writes whole entries that fit at the end of the file, and counts them.
    fn write(&mut self, entries: &[u8]) -> Result<(), LogFileError> {
        if entries.is_empty() {
            return Ok(());
        }
        // `write_all` goes on with the rest when the system took only a part of the bytes.
        self.file
            .write_all(entries)
            .map_err(|source| self.append_error(source))?;
        let quarter = self.cap / 4;
        let tail_from = self.cap - quarter;
        for entry in entries.split_inclusive(|byte| *byte == b'\n') {
            let entry_len = entry.len() as u64;
            if self.head_open && self.head_len + entry_len <= quarter {
                self.head_len += entry_len;
            } else {
                // The head is the longest run of the first entries that has at most a
                // quarter of the cap: the first entry that does not fit closes it.
                self.head_open = false;
                if self.len >= tail_from {
                    self.tail_start.get_or_insert(self.len);
                    self.tail_lines += 1;
                } else {
                    self.middle_lines += 1;
                }
            }
            self.len += entry_len;
        }
        Ok(())
    }

    /// The time of the entry that causes a drop, which must be a line of output.
    fn time_of(&self, entry: &[u8]) -> Result<Timestamp, LogFileError> {
        let line = entry.strip_suffix(b"\n").unwrap_or(entry);
        match LogEntry::decode(line) {
            Ok(LogEntry::Line(line)) => Ok(line.at),
            Ok(LogEntry::Gap(_)) | Err(_) => Err(self.append_error(Error::new(
                ErrorKind::InvalidInput,
                "the entry that does not fit under the cap of the log is no line of output",
            ))),
        }
    }

    /// Drops the middle of the log: writes the new file whole under the temporary name,
    /// gives it the name of the log by one rename, and goes on with it. `at` is the time
    /// of the note. After an error the file that has the name of the log is untouched.
    fn drop_middle(&mut self, at: Timestamp) -> Result<(), Error> {
        let head_start = self.header_len;
        let middle_start = self.header_len + self.head_len + self.note_len;
        let tail_start = self.tail_start.unwrap_or(self.len);
        let tail_len = self.len - tail_start;
        let dropped_bytes = self.dropped_bytes + (tail_start - middle_start);
        let dropped_lines = self.dropped_lines + self.middle_lines;

        let mut header = Vec::new();
        LogHeader {
            gap_at: Some(LogPosition::new(self.head_len)),
        }
        .encode(&mut header);
        let mut note = Vec::new();
        LogEntry::Gap(LogGap {
            at,
            bytes: dropped_bytes,
            lines: dropped_lines,
        })
        .encode(&mut note)
        .map_err(|error| Error::new(ErrorKind::InvalidData, error))?;

        // The temporary file is a new file of this call: what had its name and was no
        // folder was removed and never opened, and a folder there is left as it is.
        let mut new = open_new(&self.temporary)?;
        let written = new
            .write_all(&header)
            .and_then(|()| copy(&self.file, &mut new, head_start, self.head_len))
            .and_then(|()| new.write_all(&note))
            .and_then(|()| copy(&self.file, &mut new, tail_start, tail_len))
            .and_then(|()| std::fs::rename(&self.temporary, &self.path));
        if let Err(source) = written {
            // The error that is reported is the first one, also when the removal fails and
            // the temporary file stays behind.
            drop(new);
            let _ = std::fs::remove_file(&self.temporary);
            return Err(source);
        }

        // From here on this value appends to the new file. The handle of the replaced
        // file is closed by this assignment, and that file is never written again.
        self.file = new;
        self.header_len = header.len() as u64;
        self.note_len = note.len() as u64;
        self.len = self.header_len + self.head_len + self.note_len + tail_len;
        self.head_open = false;
        self.dropped_bytes = dropped_bytes;
        self.dropped_lines = dropped_lines;
        // The kept tail begins in the new file in front of `cap - cap / 4`: the header,
        // the head, the note and the tail have at most `36 + cap / 4 + 83 + cap / 4`
        // bytes, which is less for every cap from `MIN_LOG_CAP` on. So its entries are the
        // first that the next drop takes.
        self.middle_lines = self.tail_lines;
        self.tail_lines = 0;
        self.tail_start = None;
        Ok(())
    }

    fn append_error(&self, source: Error) -> LogFileError {
        LogFileError::Append {
            path: self.path.clone(),
            source,
        }
    }
}

/// Copies `len` bytes of `from`, beginning at `offset`, to the end of `to`, in blocks of
/// at most `COPY_BLOCK` bytes. The place of writing of `from` is not moved. A read that
/// gives fewer bytes than the file must hold is an error of the kind `UnexpectedEof`.
fn copy(from: &File, to: &mut File, mut offset: u64, mut len: u64) -> Result<(), Error> {
    if len == 0 {
        return Ok(());
    }
    let mut buffer = vec![0; COPY_BLOCK];
    while len > 0 {
        let take = usize::try_from(len).map_or(COPY_BLOCK, |len| len.min(COPY_BLOCK));
        let block = buffer.get_mut(..take).unwrap_or(&mut []);
        // Fills the block, and fails with `UnexpectedEof` where the file ends before it.
        from.read_exact_at(block, offset)?;
        to.write_all(block)?;
        offset += take as u64;
        len -= take as u64;
    }
    Ok(())
}

/// Why a log file could not be created or written.
#[derive(Debug, thiserror::Error)]
pub enum LogFileError {
    /// The log file could not be created. `path` is the path that was given.
    #[error("cannot create the log file {}", path.display())]
    Create {
        /// The path that was given.
        path: PathBuf,
        /// The error of the system, or the one that is made for a folder at the temporary
        /// name.
        #[source]
        source: std::io::Error,
    },
    /// The bytes could not be appended. `path` is the path that the file was created with.
    #[error("cannot write to the log file {}", path.display())]
    Append {
        /// The path that the file was created with.
        path: PathBuf,
        /// The error of the system, or what was wrong with the bytes.
        #[source]
        source: std::io::Error,
    },
    /// The middle of the log could not be dropped: the new file could not be written or
    /// could not be given the name of the log. `path` is the path that the file was created
    /// with; the file that has that name is untouched.
    #[error("cannot drop the middle of the log file {}", path.display())]
    Replace {
        /// The path that the file was created with.
        path: PathBuf,
        /// The first error of the drop.
        #[source]
        source: std::io::Error,
    },
}
