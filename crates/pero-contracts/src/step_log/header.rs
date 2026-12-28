//! The header line of a step log file.

use super::{LOG_FORMAT, LogPosition, MAX_HEADER_LEN, append, parse_number};
use crate::{FormatVersion, FormatVersionError};

/// The first line of a log file of format version 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LogHeader {
    /// The position of the note, when the file has one.
    pub gap_at: Option<LogPosition>,
}

impl LogHeader {
    /// Appends the header line to `out`, with its line feed. It cannot fail.
    pub fn encode(&self, out: &mut Vec<u8>) {
        match self.gap_at {
            None => append(out, format_args!("pero-log {LOG_FORMAT}\n")),
            Some(at) => append(out, format_args!("pero-log {LOG_FORMAT} gap={at}\n")),
        }
    }

    /// The header that a log file starts with, and the length of the header in bytes, with
    /// its line feed. `start` is the first bytes of the file, at least up to the first line
    /// feed; what follows that line feed is not looked at.
    pub fn decode(start: &[u8]) -> Result<(LogHeader, usize), LogHeaderError> {
        let malformed = || LogHeaderError::Malformed {
            start: shown(start),
        };

        let rest = start.strip_prefix(b"pero-log ").ok_or_else(malformed)?;
        let (version, rest) = split_digits(rest);
        let version = parse_number(version)
            .and_then(|number| u32::try_from(number).ok())
            .and_then(|number| FormatVersion::new(number).ok())
            .ok_or_else(malformed)?;
        if !matches!(rest.first(), Some(b' ' | b'\n')) {
            return Err(malformed());
        }
        // A newer header may hold anything after its version, so this comes before the rest
        // of the line is looked at.
        version
            .check_supported(LOG_FORMAT)
            .map_err(|source| LogHeaderError::Unsupported { source })?;

        let (gap_at, rest) = match rest.strip_prefix(b"\n") {
            Some(rest) => (None, rest),
            None => {
                let rest = rest.strip_prefix(b" gap=").ok_or_else(malformed)?;
                let (number, rest) = split_digits(rest);
                let number = parse_number(number).ok_or_else(malformed)?;
                let rest = rest.strip_prefix(b"\n").ok_or_else(malformed)?;
                (Some(LogPosition::new(number)), rest)
            }
        };
        let len = start.len().saturating_sub(rest.len());
        Ok((LogHeader { gap_at }, len))
    }
}

/// The ASCII digits that `bytes` starts with, and what follows them.
fn split_digits(bytes: &[u8]) -> (&[u8], &[u8]) {
    let end = bytes
        .iter()
        .position(|byte| !byte.is_ascii_digit())
        .unwrap_or(bytes.len());
    bytes.split_at(end)
}

/// What the error of a malformed header shows: the bytes before the first line feed, at most
/// the first `MAX_HEADER_LEN` of them, with bytes that are not UTF-8 replaced.
fn shown(start: &[u8]) -> String {
    let line = start.split(|byte| *byte == b'\n').next().unwrap_or(start);
    let line = line.get(..MAX_HEADER_LEN).unwrap_or(line);
    String::from_utf8_lossy(line).into_owned()
}

/// Why the start of a file is not the header of a step log that this version of Pero reads.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LogHeaderError {
    /// The file was written by a newer Pero.
    #[error("the step log has a format that this version of Pero does not read")]
    Unsupported {
        /// The format version that was found, and the newest one that is read.
        #[source]
        source: FormatVersionError,
    },

    /// The file does not start with a header line.
    #[error(
        "a step log starts with {start:?}, which is not a header such as pero-log 1 or pero-log 1 gap=45"
    )]
    Malformed {
        /// The bytes before the first line feed, at most the first 36 of them, with bytes
        /// that are not UTF-8 replaced.
        start: String,
    },
}
