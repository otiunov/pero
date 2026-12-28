//! The arithmetic between positions in a log and offsets in its file.

use super::{LogGap, LogPosition};

/// The number of bytes of a note without the digits of its two numbers: the time (24),
/// ` gap bytes=` (11), ` lines=` (7) and the line feed.
const GAP_FIXED_LEN: u64 = 43;

/// Converts between positions and offsets in one log file, as the file was when it was
/// opened. An offset is a number of bytes from the start of the file.
///
/// Every sum saturates at `u64::MAX` and no difference goes below zero, so no function
/// panics, whatever numbers it is given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LogMap {
    /// The length of the header.
    header_len: u64,
    /// The note, when the file has one.
    gap: Option<MappedGap>,
}

/// What the map keeps of a note.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct MappedGap {
    /// The position of the note, which is the position of the first dropped entry.
    at: u64,
    /// The `bytes` of the note: the distance in positions that it stands for.
    bytes: u64,
    /// The length of the line of the note in the file, with its line feed.
    len: u64,
}

impl LogMap {
    /// The map of a file whose header names no note. `header_len` is the length that
    /// `LogHeader::decode` returned.
    pub fn without_gap(header_len: usize) -> LogMap {
        LogMap {
            header_len: to_u64(header_len),
            gap: None,
        }
    }

    /// The map of a file with a note: `at` is `LogHeader::gap_at`, and `gap` is the note that
    /// was read at that place. Only `gap.bytes` and `gap.lines` are used.
    pub fn with_gap(header_len: usize, at: LogPosition, gap: &LogGap) -> LogMap {
        let len = GAP_FIXED_LEN
            .saturating_add(decimal_digits(gap.bytes))
            .saturating_add(decimal_digits(gap.lines));
        LogMap {
            header_len: to_u64(header_len),
            gap: Some(MappedGap {
                at: at.get(),
                bytes: gap.bytes,
                len,
            }),
        }
    }

    /// The offset at which to start reading in order to get everything from `position` on.
    /// For a position inside the dropped middle it is the offset of the note.
    pub fn offset_of(&self, position: LogPosition) -> u64 {
        let position = position.get();
        let Some(gap) = self.gap else {
            return self.header_len.saturating_add(position);
        };
        if position <= gap.at {
            return self.header_len.saturating_add(position);
        }
        let note = self.header_len.saturating_add(gap.at);
        let after_gap = gap.at.saturating_add(gap.bytes);
        if position < after_gap {
            return note;
        }
        note.saturating_add(gap.len)
            .saturating_add(position.saturating_sub(after_gap))
    }

    /// The position of the entry that starts at `offset`. For the offset after the last
    /// complete entry it is the end of the log.
    pub fn position_of(&self, offset: u64) -> LogPosition {
        let Some(gap) = self.gap else {
            return LogPosition::new(offset.saturating_sub(self.header_len));
        };
        let note = self.header_len.saturating_add(gap.at);
        if offset <= note {
            return LogPosition::new(offset.saturating_sub(self.header_len));
        }
        let after_note = note.saturating_add(gap.len);
        if offset < after_note {
            return LogPosition::new(gap.at);
        }
        LogPosition::new(
            gap.at
                .saturating_add(gap.bytes)
                .saturating_add(offset.saturating_sub(after_note)),
        )
    }
}

/// A length as a `u64`. A length that a `u64` cannot hold saturates.
fn to_u64(len: usize) -> u64 {
    u64::try_from(len).unwrap_or(u64::MAX)
}

/// The number of decimal digits that `number` is written with; 0 is written with one.
fn decimal_digits(number: u64) -> u64 {
    let mut digits = 1;
    let mut rest = number / 10;
    while rest > 0 {
        digits += 1;
        rest /= 10;
    }
    digits
}
