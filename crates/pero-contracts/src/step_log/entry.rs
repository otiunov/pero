//! The entries of a step log, and the functions that write and read one line of the file.

use std::fmt;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{LINE_PREFIX_LEN, MAX_LINE_LEN, MAX_TEXT_LEN, append, parse_number};
use crate::Timestamp;
use crate::time::has_shape;

/// The number of bytes of the time at the start of an entry.
const TIME_LEN: usize = 24;

/// How many characters after the prefix the error of a malformed note shows.
const GAP_ERROR_CHARS: usize = 64;

/// Which output of the command a line came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum LogStream {
    /// Standard output. The text is `out`.
    Out,
    /// Standard error. The text is `err`.
    Err,
}

impl LogStream {
    /// The marker in a log file, which is also the text in JSON.
    pub const fn as_str(self) -> &'static str {
        match self {
            LogStream::Out => "out",
            LogStream::Err => "err",
        }
    }
}

impl fmt::Display for LogStream {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One line that the command wrote, or one part of such a line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LogLine {
    /// When the wrapper read the line from the command.
    pub at: Timestamp,
    /// Which output of the command the line came from.
    pub stream: LogStream,
    /// True when this entry continues the latest entry of the same stream before it: the two
    /// are parts of one line of output. The writer ends an entry before the line ends when
    /// the line is longer than one entry holds; whether it has other reasons is its own
    /// decision and changes nothing for a reader.
    pub continued: bool,
    /// The text of the line without its line feed, after masking.
    pub text: String,
}

/// The note that stands for the dropped middle of a log.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LogGap {
    /// When the wrapper wrote the note, which is the time of the latest drop.
    pub at: Timestamp,
    /// How many bytes of entries were dropped, with their prefixes and line feeds: the
    /// distance in positions between the note and the entry after it. At least 1 in a file.
    pub bytes: u64,
    /// How many entries were dropped. At least 1 in a file.
    pub lines: u64,
}

/// One entry of a step log.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LogEntry {
    /// One line of output, or one part of it: `"kind": "line"`.
    Line(LogLine),
    /// The note that stands for the dropped middle: `"kind": "gap"`.
    Gap(LogGap),
}

/// Appends to `out` the line of a log file that holds one line of output, with its line
/// feed. This is what the wrapper calls for every line; it needs no `LogEntry`.
///
/// The text has at most `MAX_TEXT_LEN` bytes and holds no line feed. After an error `out` is
/// as it was.
pub fn encode_line(
    out: &mut Vec<u8>,
    at: Timestamp,
    stream: LogStream,
    continued: bool,
    text: &str,
) -> Result<(), LogEncodeError> {
    if text.len() > MAX_TEXT_LEN {
        return Err(LogEncodeError::TextTooLong { len: text.len() });
    }
    if let Some(index) = text.bytes().position(|byte| byte == b'\n') {
        return Err(LogEncodeError::LineFeed { index });
    }
    out.reserve(LINE_PREFIX_LEN.saturating_add(text.len()).saturating_add(1));
    let separator = if continued { '+' } else { ' ' };
    append(out, format_args!("{at} {stream}{separator}"));
    out.extend_from_slice(text.as_bytes());
    out.push(b'\n');
    Ok(())
}

impl LogEntry {
    /// Appends to `out` the line of a log file that holds this entry, with its line feed.
    ///
    /// A line is refused as `encode_line` refuses it, and a note whose `bytes` or `lines`
    /// is 0 is refused too. After an error `out` is as it was.
    pub fn encode(&self, out: &mut Vec<u8>) -> Result<(), LogEncodeError> {
        match self {
            LogEntry::Line(line) => {
                encode_line(out, line.at, line.stream, line.continued, &line.text)
            }
            LogEntry::Gap(gap) => {
                if gap.bytes == 0 || gap.lines == 0 {
                    return Err(LogEncodeError::EmptyGap {
                        bytes: gap.bytes,
                        lines: gap.lines,
                    });
                }
                append(
                    out,
                    format_args!("{} gap bytes={} lines={}\n", gap.at, gap.bytes, gap.lines),
                );
                Ok(())
            }
        }
    }

    /// The entry that one line of a log file holds. `line` is the line without its line
    /// feed.
    ///
    /// Nothing of the text is trimmed or interpreted. A line has one entry and an entry one
    /// line: `encode` of the result appends exactly `line` and a line feed.
    pub fn decode(line: &[u8]) -> Result<LogEntry, LogDecodeError> {
        if line.len() > MAX_LINE_LEN {
            return Err(LogDecodeError::TooLong { len: line.len() });
        }
        if let Some(index) = line.iter().position(|byte| *byte == b'\n') {
            return Err(LogDecodeError::LineFeed { index });
        }
        let line = match std::str::from_utf8(line) {
            Ok(line) => line,
            Err(error) => {
                return Err(LogDecodeError::NotUtf8 {
                    valid_up_to: error.valid_up_to(),
                });
            }
        };
        let Some((at, marker, rest)) = split_prefix(line) else {
            return Err(LogDecodeError::Prefix {
                start: line.chars().take(LINE_PREFIX_LEN).collect(),
            });
        };
        match marker {
            Marker::Line { stream, continued } => Ok(LogEntry::Line(LogLine {
                at,
                stream,
                continued,
                text: rest.to_owned(),
            })),
            Marker::Gap => match parse_gap(rest) {
                Some((bytes, lines)) => Ok(LogEntry::Gap(LogGap { at, bytes, lines })),
                None => Err(LogDecodeError::Gap {
                    text: rest.chars().take(GAP_ERROR_CHARS).collect(),
                }),
            },
        }
    }
}

/// What bytes 25 to 28 of an entry say.
enum Marker {
    Line { stream: LogStream, continued: bool },
    Gap,
}

/// The time, the marker and what follows the prefix, when the prefix of `line` is valid.
fn split_prefix(line: &str) -> Option<(Timestamp, Marker, &str)> {
    // A prefix is ASCII, so in a line with a valid prefix these cuts are on character
    // boundaries; in any other line `get` answers `None` for a cut that is not.
    let time = line.get(..TIME_LEN)?;
    let marker = line.get(TIME_LEN..LINE_PREFIX_LEN)?;
    let rest = line.get(LINE_PREFIX_LEN..)?;
    // `Timestamp` also reads a time without milliseconds; a log line always has them.
    if !has_shape(time.as_bytes(), b"dddd-dd-ddTdd:dd:dd.dddZ") {
        return None;
    }
    let at = time.parse::<Timestamp>().ok()?;
    let marker = match marker {
        " out " => Marker::Line {
            stream: LogStream::Out,
            continued: false,
        },
        " out+" => Marker::Line {
            stream: LogStream::Out,
            continued: true,
        },
        " err " => Marker::Line {
            stream: LogStream::Err,
            continued: false,
        },
        " err+" => Marker::Line {
            stream: LogStream::Err,
            continued: true,
        },
        " gap " => Marker::Gap,
        _ => return None,
    };
    Some((at, marker, rest))
}

/// The two numbers of a note, when `text` is exactly `bytes=N lines=M` with both at least 1.
fn parse_gap(text: &str) -> Option<(u64, u64)> {
    let (bytes, lines) = text.strip_prefix("bytes=")?.split_once(" lines=")?;
    let bytes = parse_number(bytes.as_bytes())?;
    let lines = parse_number(lines.as_bytes())?;
    if bytes == 0 || lines == 0 {
        return None;
    }
    Some((bytes, lines))
}

/// Why an entry cannot be written to a log file. It holds numbers only, never the text.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LogEncodeError {
    /// The text is longer than one entry holds.
    #[error("the text of a log line has {len} bytes, more than the 16384 that one entry holds")]
    TextTooLong {
        /// The length of the text in bytes.
        len: usize,
    },

    /// The text holds a line feed.
    #[error("the text of a log line holds a line feed at byte {index}")]
    LineFeed {
        /// The place of the first line feed in the text, in bytes.
        index: usize,
    },

    /// A note for nothing: `bytes` or `lines` is 0.
    #[error(
        "a gap note for {bytes} bytes in {lines} lines is not valid: both numbers are at least 1"
    )]
    EmptyGap {
        /// The `bytes` of the note.
        bytes: u64,
        /// The `lines` of the note.
        lines: u64,
    },
}

/// Why a line of a log file is not an entry.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LogDecodeError {
    /// The line is longer than the longest entry.
    #[error("a log line has {len} bytes, more than the 16413 of the longest entry")]
    TooLong {
        /// The length of the line in bytes.
        len: usize,
    },

    /// The line holds a line feed, for example because it was passed with its own.
    #[error("a log line holds a line feed at byte {index}")]
    LineFeed {
        /// The place of the first line feed in the line, in bytes.
        index: usize,
    },

    /// The line is not valid UTF-8.
    #[error("a log line is not valid UTF-8 from byte {valid_up_to} on")]
    NotUtf8 {
        /// The number of bytes from the start of the line that are valid UTF-8.
        valid_up_to: usize,
    },

    /// The line does not start with the prefix of an entry.
    #[error(
        "a log line starts with {start:?}, which is not a timestamp with milliseconds, a space, one of out, err and gap, and a space or a plus sign"
    )]
    Prefix {
        /// The first 29 characters of the line, or all of it when it has fewer.
        start: String,
    },

    /// The marker is `gap` and what follows it is not the two numbers of a note.
    #[error(
        "the gap note {text:?} is malformed: expected the form bytes=1048576 lines=20000, with both numbers at least 1"
    )]
    Gap {
        /// The first 64 characters after the prefix, or all of them when there are fewer.
        text: String,
    },
}
