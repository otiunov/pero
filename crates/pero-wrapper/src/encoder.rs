//! The encoder: the output of one command in, the entries of its log out.
//!
//! Each of the two streams goes through three steps, in this order. The bytes become text,
//! with U+FFFD for what is not UTF-8, exactly as `String::from_utf8_lossy` would turn the
//! whole stream into text. The text is masked as one run of bytes. The masked text is cut
//! into lines at every line feed, and a line that is longer than an entry holds is cut into
//! entries at whole characters. Masking comes in front of the cut, so no cut between two
//! entries, no line feed inside a value and no border between two calls lets a value
//! through.
//!
//! A stream has two ends. [`LogEncoder::end`] is the real end, after its pipe was found at
//! its end: what the mask held back is a part of a value that nobody completed, and it is
//! written as it is. [`LogEncoder::cut_off`] is for a stream that its reader stops reading
//! while its writer may still write: what the mask held back, and a character that is not
//! complete, are dropped, so that no beginning of a value reaches the log.

use std::fmt;

use pero_contracts::Timestamp;
use pero_contracts::step_log::{LogStream, MAX_TEXT_LEN, encode_line};

use crate::mask::{Mask, MaskStream};

/// What stands in the text for bytes that are not UTF-8.
const REPLACEMENT: &str = "\u{FFFD}";

/// Turns the output of one command into the entries of its log. For each of the two
/// streams it replaces bytes that are not UTF-8, masks, cuts the text into lines and
/// entries, and encodes them as `pero_contracts::step_log::encode_line` does. It opens no
/// file and reads no clock. `Debug` shows no value and no byte of the output.
pub struct LogEncoder {
    out: Stream,
    err: Stream,
    /// What the mask let go in one step, before it is cut. Kept between the calls only as
    /// memory to use again.
    masked: Vec<u8>,
}

/// Where the entries of one call go, and what each of them carries.
struct Entries<'a> {
    at: Timestamp,
    stream: LogStream,
    out: &'a mut Vec<u8>,
}

/// One of the two streams.
struct Stream {
    /// The first bytes of a character that is not complete: at most 3 between two calls.
    partial: [u8; 4],
    partial_len: usize,
    mask: MaskStream,
    /// The masked text of the entry that is not written yet: at most `MAX_TEXT_LEN` bytes,
    /// and whole characters.
    text: Vec<u8>,
    /// Whether that entry goes on a line that an earlier entry began.
    continued: bool,
}

impl LogEncoder {
    /// An encoder that masks with the values of `mask`, each stream by itself.
    pub fn new(mask: &Mask) -> LogEncoder {
        LogEncoder {
            out: Stream::new(mask),
            err: Stream::new(mask),
            masked: Vec::new(),
        }
    }

    /// `bytes` were read from `stream` at the time `at`. Appends to `out` the entries that
    /// these bytes complete: whole lines of a log file, each with its line feed.
    pub fn push(&mut self, at: Timestamp, stream: LogStream, bytes: &[u8], out: &mut Vec<u8>) {
        let mut entries = Entries { at, stream, out };
        let masked = &mut self.masked;
        let state = match stream {
            LogStream::Out => &mut self.out,
            LogStream::Err => &mut self.err,
        };
        state.push(bytes, masked, &mut entries);
    }

    /// `stream` ends, which was found at the time `at`: its pipe is at its end. Appends
    /// what is left of it as entries, the bytes that the mask held back among them.
    /// Afterwards that stream is at its beginning again.
    pub fn end(&mut self, at: Timestamp, stream: LogStream, out: &mut Vec<u8>) {
        let mut entries = Entries { at, stream, out };
        let masked = &mut self.masked;
        let state = match stream {
            LogStream::Out => &mut self.out,
            LogStream::Err => &mut self.err,
        };
        // A character that is not complete becomes one replacement character, as it does
        // at the end of a whole stream.
        if state.partial_len > 0 {
            state.partial_len = 0;
            state.text(REPLACEMENT, masked, &mut entries);
        }
        masked.clear();
        state.mask.finish(masked);
        state.cut(masked, &mut entries);
        state.last_entry(&mut entries);
    }

    /// The reading of `stream` stops at the time `at` although the stream has not ended.
    /// Appends the text of the line that has not ended, up to the first byte that the mask
    /// holds back, as one entry when it is not empty. The held bytes and the bytes of a
    /// character that is not complete are dropped. Afterwards that stream is at its
    /// beginning again.
    pub fn cut_off(&mut self, at: Timestamp, stream: LogStream, out: &mut Vec<u8>) {
        let mut entries = Entries { at, stream, out };
        let state = match stream {
            LogStream::Out => &mut self.out,
            LogStream::Err => &mut self.err,
        };
        state.partial_len = 0;
        state.mask.cut_off();
        state.last_entry(&mut entries);
    }
}

impl fmt::Debug for LogEncoder {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("LogEncoder").finish_non_exhaustive()
    }
}

impl Stream {
    fn new(mask: &Mask) -> Stream {
        Stream {
            partial: [0; 4],
            partial_len: 0,
            mask: mask.stream(),
            text: Vec::new(),
            continued: false,
        }
    }

    /// The next bytes of the stream: they become text, and the text goes on to the mask.
    fn push(&mut self, bytes: &[u8], masked: &mut Vec<u8>, entries: &mut Entries<'_>) {
        let mut rest = bytes;

        // First the character that an earlier call began. It is looked at again with every
        // byte that is added, until it is a character, is known not to be one, or the bytes
        // of this call are used up.
        while self.partial_len > 0 {
            let pending = self.partial;
            let len = self.partial_len.min(pending.len());
            match std::str::from_utf8(&pending[..len]) {
                Ok(text) => {
                    self.partial_len = 0;
                    self.text(text, masked, entries);
                }
                Err(error) => match error.error_len() {
                    // These bytes begin no character: one replacement character for them,
                    // and what follows them is looked at anew.
                    Some(invalid) => {
                        let invalid = invalid.clamp(1, len);
                        self.partial.copy_within(invalid..len, 0);
                        self.partial_len = len.saturating_sub(invalid);
                        self.text(REPLACEMENT, masked, entries);
                    }
                    // The character needs more bytes.
                    None => match rest.split_first() {
                        Some((&byte, tail)) if len < pending.len() => {
                            self.partial[len] = byte;
                            self.partial_len = len.saturating_add(1);
                            rest = tail;
                        }
                        // No character has more than four bytes, so this is not reached
                        // with bytes left; without bytes the character waits.
                        Some(_) => self.partial_len = 0,
                        None => return,
                    },
                },
            }
        }

        // Then the bytes of this call, in chunks of valid text.
        let mut looked = 0usize;
        for chunk in rest.utf8_chunks() {
            let valid = chunk.valid();
            let invalid = chunk.invalid();
            looked = looked
                .saturating_add(valid.len())
                .saturating_add(invalid.len());
            if !valid.is_empty() {
                self.text(valid, masked, entries);
            }
            if invalid.is_empty() {
                continue;
            }
            // At the very end of the bytes, what is not valid may be the beginning of a
            // character whose other bytes come with the next call.
            let begins_a_character = looked == rest.len()
                && invalid.len() < self.partial.len()
                && std::str::from_utf8(invalid).is_err_and(|error| error.error_len().is_none());
            if begins_a_character {
                self.partial[..invalid.len()].copy_from_slice(invalid);
                self.partial_len = invalid.len();
            } else {
                self.text(REPLACEMENT, masked, entries);
            }
        }
    }

    /// The next text of the stream: it is masked, and what the mask lets go is cut.
    fn text(&mut self, text: &str, masked: &mut Vec<u8>, entries: &mut Entries<'_>) {
        masked.clear();
        self.mask.push(text.as_bytes(), masked);
        self.cut(masked, entries);
    }

    /// Cuts masked text into lines at every line feed, which belongs to no text.
    fn cut(&mut self, masked: &[u8], entries: &mut Entries<'_>) {
        let mut rest = masked;
        while let Some(line_feed) = rest.iter().position(|&byte| byte == b'\n') {
            self.add(&rest[..line_feed], entries);
            // The line ends here: its last entry, which is empty for an empty line.
            self.entry(entries);
            self.continued = false;
            rest = &rest[line_feed.saturating_add(1)..];
        }
        self.add(rest, entries);
    }

    /// Adds text without a line feed to the entry that is not written yet. An entry is
    /// written when the first character arrives that no longer fits into it, and the line
    /// goes on in a new entry.
    fn add(&mut self, mut text: &[u8], entries: &mut Entries<'_>) {
        while !text.is_empty() {
            let room = MAX_TEXT_LEN.saturating_sub(self.text.len());
            if text.len() <= room {
                self.text.extend_from_slice(text);
                return;
            }
            // As many whole characters as fit: back from the limit to the first byte of a
            // character.
            let mut fits = room;
            while fits > 0 && text.get(fits).is_some_and(|&byte| is_continuation(byte)) {
                fits = fits.saturating_sub(1);
            }
            if fits == 0 && self.text.is_empty() {
                // Text is whole characters, and every character fits into an empty entry:
                // this guards the loop against bytes that are not text.
                fits = room.min(text.len());
            }
            self.text.extend_from_slice(&text[..fits]);
            self.entry(entries);
            self.continued = true;
            text = &text[fits..];
        }
    }

    /// The text that is left without a line feed is one more entry, when it is not empty,
    /// and the stream is at its beginning again.
    fn last_entry(&mut self, entries: &mut Entries<'_>) {
        if !self.text.is_empty() {
            self.entry(entries);
        }
        self.continued = false;
    }

    /// Writes the entry.
    fn entry(&mut self, entries: &mut Entries<'_>) {
        // The text is valid UTF-8, has at most `MAX_TEXT_LEN` bytes and holds no line feed,
        // so the encoding cannot fail. Were it to fail, `out` would be as it was.
        let text = String::from_utf8_lossy(&self.text);
        let _ = encode_line(
            entries.out,
            entries.at,
            entries.stream,
            self.continued,
            &text,
        );
        self.text.clear();
    }
}

/// Whether the byte is a byte of a character other than its first.
fn is_continuation(byte: u8) -> bool {
    byte & 0b1100_0000 == 0b1000_0000
}

#[cfg(test)]
impl LogEncoder {
    /// What the encoder holds of one stream: the bytes of a character that is not
    /// complete, and the bytes of the entry that is not written yet.
    pub(crate) fn held(&self, stream: LogStream) -> (usize, usize) {
        let state = match stream {
            LogStream::Out => &self.out,
            LogStream::Err => &self.err,
        };
        (state.partial_len, state.text.len())
    }
}
