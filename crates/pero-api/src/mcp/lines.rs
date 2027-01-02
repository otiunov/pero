//! One message of the input: the bytes up to the next line feed.

use std::io::{BufRead, ErrorKind};

use super::MAX_MESSAGE_BYTES;

/// What stood in front of a line feed, or in front of the end of the input.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Line {
    /// The bytes of a message, without its line feed: at most `MAX_MESSAGE_BYTES`.
    Message(Vec<u8>),
    /// A message of more than `MAX_MESSAGE_BYTES` bytes. None of its bytes is kept.
    TooLong,
}

/// One message and whether the input ended behind it.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Read {
    /// The message.
    pub(crate) line: Line,
    /// True when the message was ended by the end of the input and not by a line feed. The
    /// input is then not asked again.
    pub(crate) ended: bool,
}

/// Takes the next message from the input: its bytes and the line feed behind them. `None` when
/// the input has ended and no byte stands behind the last line feed.
///
/// It returns as soon as it has taken the line feed, and it calls nothing of `input` after
/// that. A read that was interrupted is made again; every other error of the input is
/// returned, and what was read of the message is dropped. Of a message over the bound it keeps
/// nothing: the bytes are taken from the buffer of `input` up to the line feed and forgotten.
pub(crate) fn next(input: &mut dyn BufRead) -> std::io::Result<Option<Read>> {
    let mut held = Vec::new();
    let mut too_long = false;
    let mut any = false;
    loop {
        let chunk = match input.fill_buf() {
            Ok(chunk) => chunk,
            Err(error) if error.kind() == ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        if chunk.is_empty() {
            if !any {
                return Ok(None);
            }
            return Ok(Some(Read {
                line: line_of(held, too_long),
                ended: true,
            }));
        }
        any = true;
        let feed = chunk.iter().position(|byte| *byte == b'\n');
        let part = match feed {
            Some(at) => chunk.get(..at).unwrap_or(chunk),
            None => chunk,
        };
        if !too_long {
            if held.len() + part.len() > MAX_MESSAGE_BYTES {
                too_long = true;
                held = Vec::new();
            } else {
                keep(&mut held, part);
            }
        }
        let taken = part.len() + usize::from(feed.is_some());
        input.consume(taken);
        if feed.is_some() {
            return Ok(Some(Read {
                line: line_of(held, too_long),
                ended: false,
            }));
        }
    }
}

fn line_of(held: Vec<u8>, too_long: bool) -> Line {
    if too_long {
        Line::TooLong
    } else {
        Line::Message(held)
    }
}

/// Adds the bytes to what is held of a message. The caller has checked that the two together
/// are within the bound; the space that is reserved grows by doubling and never beyond the
/// bound, so a line without an end cannot make the bridge hold more than one message.
fn keep(held: &mut Vec<u8>, part: &[u8]) {
    let needed = held.len() + part.len();
    if needed > held.capacity() {
        let wanted = needed
            .max(held.capacity().saturating_mul(2))
            .min(MAX_MESSAGE_BYTES.max(needed));
        held.reserve_exact(wanted - held.len());
    }
    held.extend_from_slice(part);
}

/// Whether a message has no byte, or nothing but spaces, tabs and carriage returns.
pub(crate) fn is_blank(message: &[u8]) -> bool {
    message
        .iter()
        .all(|byte| matches!(byte, b' ' | b'\t' | b'\r'))
}
