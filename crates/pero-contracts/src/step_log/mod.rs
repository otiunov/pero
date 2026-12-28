//! The format of a step log file: its header, an entry, the position in a log, and the
//! functions that turn one entry into the bytes of one line and back.
//!
//! The functions work on bytes in memory. Nothing here opens, reads or writes a file, and
//! nothing reads a clock. The wrapper writes the file with [`LogHeader::encode`] and
//! [`encode_line`], the state store reads it with [`LogHeader::decode`], [`LogEntry::decode`]
//! and [`LogMap`], and the API carries [`LogEntry`] and [`LogPosition`].
//!
//! # The file
//!
//! A step log is a text file in UTF-8. Every line ends with one line feed (the byte `0A`) and
//! never with a carriage return and a line feed; the file has no byte order mark. `SP` is one
//! space.
//!
//! ```text
//! file     = header *line [ note *line ] [ fragment ]
//!
//! header   = "pero-log " version [ " gap=" number ] LF
//! line     = time SP stream sep text LF
//! note     = time SP "gap" SP "bytes=" count " lines=" count LF
//!
//! version  = "1"
//! time     = 4DIGIT "-" 2DIGIT "-" 2DIGIT "T" 2DIGIT ":" 2DIGIT ":" 2DIGIT "." 3DIGIT "Z"
//! stream   = "out" / "err"
//! sep      = SP / "+"
//! text     = 0 to 16384 bytes of UTF-8 without LF
//! number   = "0", or 1 to 20 digits that do not start with "0", at most 18446744073709551615
//! count    = number, at least 1
//! fragment = bytes without LF: an entry that is being written
//! ```
//!
//! The lines after the header are the entries. An entry is a `line`, one line of output, or
//! the `note`, which stands for the dropped middle. Every entry has the same layout:
//!
//! | Bytes | Hold |
//! | --- | --- |
//! | 0 to 23 | The time, as `Timestamp` writes it: always 24 bytes, always with milliseconds |
//! | 24 | A space |
//! | 25 to 27 | The marker: `out` for standard output, `err` for standard error, `gap` for the note |
//! | 28 | A space. For `out` and `err` it is `+` when the entry continues the latest entry of the same stream before it |
//! | 29 and on | For `out` and `err`: the text of the line, as it is. For `gap`: `bytes=N lines=M` |
//! | The last | A line feed |
//!
//! # Positions
//!
//! The position of a point in a log ([`LogPosition`]) is the number of bytes of all lines of
//! output written to the log before that point, each counted with its prefix and its line
//! feed, whether or not they are still in the file. The header and the note are not counted.
//! So the first entry of every log has the position 0, an entry of `n` bytes at the position
//! `p` is followed by the position `p + n`, and dropping the middle changes no position. The
//! note stands at the position of the first dropped entry, which the header names after
//! `gap=`, and the entry after the note has that position plus the `bytes` of the note. The
//! end of a log is the position after its last complete entry.
//!
//! # Rules for the writer of a file
//!
//! No function here checks them.
//!
//! A whole file:
//!
//! - The file has at most one note. The header has `gap=` exactly when the file has a note,
//!   and the line of the note starts exactly that many bytes after the header.
//! - Only whole entries are dropped, and the dropped entries are one run of neighbours in the
//!   order of writing. A later drop only makes that run longer. `bytes` and `lines` of the
//!   note count everything dropped since the log began.
//! - An entry is appended whole, with its line feed, and every entry is one that `encode`
//!   accepts. The bytes after the last line feed are the beginning of one entry and are not
//!   part of the log.
//! - An entry with `+` continues the latest entry of the same stream that was written before
//!   it. When that entry was dropped, the entry with `+` stays as it is.
//! - Masking comes before cutting. A secret value that the output of one stream holds does
//!   not reach the file, wherever it lies: inside one entry, across the cut between two
//!   entries of one line, across a line feed, or across the border between two reads from the
//!   command. So the writer masks the output of each stream as one run of bytes, before it
//!   cuts that output into lines and into entries, and never one entry at a time. While the
//!   last bytes it has read may be the beginning of a secret value, it puts them into no
//!   entry; these are always fewer bytes than the longest secret value has.
//!
//! How a file changes:
//!
//! - The file is created empty, and the first bytes written to it are the header. Until the
//!   line feed of the header is in the file, the file holds no line feed and fewer than
//!   [`MAX_HEADER_LEN`] bytes; it is then a log without entries whose end is the position 0.
//! - A file changes in two ways only: bytes are appended at its end, or a new file takes its
//!   place as a whole. No byte that is in a file is ever changed or removed, and a file is
//!   never made shorter. An entry of which only the beginning has reached the file can only
//!   be completed.
//! - The middle is dropped by a replacement: the new file is written whole under another
//!   name, with its header, the entries that are kept and the note, and gets the name of the
//!   log by one rename when it is complete. Every line of output of the replaced file is in
//!   the new file at the same position or is counted by its note, and the end of the log
//!   never moves back.
//! - Nothing but its writer changes the bytes of a log file. Whoever else removes a log
//!   removes the whole file.
//!
//! # Rules for the reader of a file
//!
//! A reader does all the reading of one request through one handle, opened once. Behind one
//! handle the header, the note and the offset of every entry never change and the file only
//! grows, so everything read through it belongs to one version of the file. An offset, a
//! header and a [`LogMap`] belong to the version they were taken from; what a reader carries
//! from one version to a later one is a position, and nothing else.
//!
//! Reading everything after a position: give the first [`MAX_HEADER_LEN`] bytes of the file
//! to [`LogHeader::decode`]; when the header names a note, the note is the line that starts
//! at the offset `header_len + gap_at`, its line feed is among the [`MAX_GAP_LEN`] bytes from
//! there, and [`LogEntry::decode`] of it gives the note for [`LogMap::with_gap`]; start at
//! [`LogMap::offset_of`] of the position and decode line by line up to the last line feed;
//! the position of each entry, and the position to continue from, is
//! [`LogMap::position_of`] of its offset.

mod entry;
mod header;
mod map;
mod position;
#[cfg(test)]
mod tests;

use std::fmt;

use crate::FormatVersion;

pub use entry::{
    LogDecodeError, LogEncodeError, LogEntry, LogGap, LogLine, LogStream, encode_line,
};
pub use header::{LogHeader, LogHeaderError};
pub use map::LogMap;
pub use position::{LogPosition, LogPositionError};

/// The newest format version of a step log, and the one that this version of Pero writes.
pub const LOG_FORMAT: FormatVersion = FormatVersion::V1;

/// The number of bytes of an entry before its text: the time (24), a space, the marker (3)
/// and the separator.
pub const LINE_PREFIX_LEN: usize = 29;

/// The longest text of one entry, in bytes.
pub const MAX_TEXT_LEN: usize = 16_384;

/// The longest entry, in bytes, without its line feed: `LINE_PREFIX_LEN + MAX_TEXT_LEN`.
/// The start of an entry is at most this many bytes before its line feed.
pub const MAX_LINE_LEN: usize = 16_413;

/// The longest header, in bytes, with its line feed. A reader gives this many bytes of the
/// start of a file to `LogHeader::decode`, or the whole file when it is shorter.
pub const MAX_HEADER_LEN: usize = 36;

/// The longest note, in bytes, with its line feed.
pub const MAX_GAP_LEN: usize = 83;

/// The longest text of a number in a log file: the digits of `u64::MAX`.
const MAX_NUMBER_DIGITS: usize = 20;

/// The number that `digits` writes in the one form a log file allows: `0`, or 1 to 20 ASCII
/// digits that do not start with `0` and give at most `u64::MAX`.
fn parse_number(digits: &[u8]) -> Option<u64> {
    if digits.is_empty() || digits.len() > MAX_NUMBER_DIGITS {
        return None;
    }
    if digits.len() > 1 && digits.first() == Some(&b'0') {
        return None;
    }
    let mut number: u64 = 0;
    for byte in digits {
        if !byte.is_ascii_digit() {
            return None;
        }
        number = number
            .checked_mul(10)?
            .checked_add(u64::from(byte - b'0'))?;
    }
    Some(number)
}

/// Appends formatted text to `out`.
fn append(out: &mut Vec<u8>, text: fmt::Arguments<'_>) {
    struct Sink<'a>(&'a mut Vec<u8>);

    impl fmt::Write for Sink<'_> {
        fn write_str(&mut self, text: &str) -> fmt::Result {
            self.0.extend_from_slice(text.as_bytes());
            Ok(())
        }
    }

    // The sink never fails, and neither does `Display` of the values written through it: a
    // timestamp, a stream marker and whole numbers. So there is no error to pass on.
    let _ = fmt::Write::write_fmt(&mut Sink(out), text);
}
