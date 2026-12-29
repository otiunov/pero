//! Helpers shared by the test modules of this target: the conventions of `test-cases.md`
//! (“Conventions of cases 1 to 45 and 130 to 133”).
//!
//! The functions named `ref_…` are the references that a test compares the product with.
//! Each is written from its definition in the plainest way and shares no code with the
//! product.

use std::ops::Range;

use pero_contracts::step_log::{
    LogEntry, LogHeader, LogMap, LogPosition, LogStream, MAX_HEADER_LEN, MAX_TEXT_LEN,
};
use pero_contracts::{Duration, Timestamp};
use pero_wrapper::Mask;

/// What stands in the place of a masked run. The references use this text of their own, and
/// case 2 compares the constant of the product with it.
pub const STARS: &[u8] = b"***";

/// T0 of the test cases: `2026-12-25T03:00:00.000Z`.
pub fn t0() -> Timestamp {
    match "2026-12-25T03:00:00.000Z".parse() {
        Ok(timestamp) => timestamp,
        Err(error) => panic!("T0 is not a timestamp: {error}"),
    }
}

/// “T0 + n s”.
pub fn t0_plus(seconds: u64) -> Timestamp {
    t0().checked_add(Duration::from_secs(seconds)).unwrap()
}

/// Bytes as text, for the message of a failed comparison.
pub fn shown(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    if text.len() > 200 {
        let start: String = text.chars().take(200).collect();
        format!("{start:?}… ({} bytes)", bytes.len())
    } else {
        format!("{text:?}")
    }
}

/// Compares bytes and shows them as text when they differ.
#[track_caller]
pub fn assert_bytes(actual: &[u8], expected: &[u8]) {
    assert!(
        actual == expected,
        "the bytes are {}, expected {}",
        shown(actual),
        shown(expected)
    );
}

// The mask.

/// `masked(values, pieces)`: a new stream of the mask of these values, one `push` for every
/// piece in order into one `out`, then `finish`.
pub fn masked<S: AsRef<str>>(values: &[S], pieces: &[&[u8]]) -> Vec<u8> {
    let mut stream = Mask::new(values).stream();
    let mut out = Vec::new();
    for piece in pieces {
        stream.push(piece, &mut out);
    }
    stream.finish(&mut out);
    out
}

/// `masked` with one byte per piece.
pub fn masked_byte_by_byte<S: AsRef<str>>(values: &[S], stream: &[u8]) -> Vec<u8> {
    let pieces: Vec<&[u8]> = stream.chunks(1).collect();
    masked(values, &pieces)
}

/// The flags of M2: one per byte of the stream, set for every byte that lies inside a place
/// where the stream holds the bytes of a value that is not empty.
pub fn ref_flags<S: AsRef<str>>(values: &[S], stream: &[u8]) -> Vec<bool> {
    let mut flags = vec![false; stream.len()];
    for value in values {
        let value = value.as_ref().as_bytes();
        if value.is_empty() || value.len() > stream.len() {
            continue;
        }
        for at in 0..=stream.len() - value.len() {
            if &stream[at..at + value.len()] == value {
                for flag in &mut flags[at..at + value.len()] {
                    *flag = true;
                }
            }
        }
    }
    flags
}

/// `bytes` with every longest run of flagged bytes replaced by `***`, and every other byte as
/// it is.
pub fn replace_runs(bytes: &[u8], flags: &[bool]) -> Vec<u8> {
    assert_eq!(bytes.len(), flags.len());
    let mut out = Vec::new();
    let mut in_run = false;
    for (byte, flagged) in bytes.iter().zip(flags) {
        if *flagged {
            if !in_run {
                out.extend_from_slice(STARS);
            }
        } else {
            out.push(*byte);
        }
        in_run = *flagged;
    }
    out
}

/// `ref_mask(values, stream)`: the masked stream of M2.
pub fn ref_mask<S: AsRef<str>>(values: &[S], stream: &[u8]) -> Vec<u8> {
    replace_runs(stream, &ref_flags(values, stream))
}

/// `ref_held(values, stream)`, from M5: the length of the longest end of `stream` that equals
/// a beginning of a value that is not empty, where a whole value counts as a beginning of
/// itself; 0 when there is none.
pub fn ref_held<S: AsRef<str>>(values: &[S], stream: &[u8]) -> usize {
    let mut held = 0;
    for value in values {
        let value = value.as_ref().as_bytes();
        for len in 1..=value.len().min(stream.len()) {
            if stream[stream.len() - len..] == value[..len] {
                held = held.max(len);
            }
        }
    }
    held
}

/// `ref_cut_off(values, stream)`, from M6: the flags of `ref_mask` for the whole of `stream`;
/// then only the bytes in front of the last `ref_held(values, stream)` bytes are taken, and
/// among them every longest run of flagged bytes becomes `***` and every other byte stays.
pub fn ref_cut_off<S: AsRef<str>>(values: &[S], stream: &[u8]) -> Vec<u8> {
    let flags = ref_flags(values, stream);
    let kept = stream.len() - ref_held(values, stream);
    replace_runs(&stream[..kept], &flags[..kept])
}

// The encoder.

/// `Out` of the test cases.
pub const OUT: LogStream = LogStream::Out;
/// `Err` of the test cases.
pub const ERR: LogStream = LogStream::Err;

/// A line of a log as the test cases write it: (time, stream, continued, text).
pub type Line = (Timestamp, LogStream, bool, String);

/// A line with this text.
pub fn line(at: Timestamp, stream: LogStream, continued: bool, text: &str) -> Line {
    (at, stream, continued, text.to_owned())
}

/// “The lines of `out`”: `out` is cut at line feeds; it must end with a line feed or be
/// empty; every piece is given to `LogEntry::decode`, which must return a `LogEntry::Line`.
#[track_caller]
pub fn lines_of(out: &[u8]) -> Vec<Line> {
    let Some((last, pieces)) = out.split_last() else {
        return Vec::new();
    };
    assert!(
        *last == b'\n',
        "what the encoder appended does not end with a line feed: {}",
        shown(out)
    );
    pieces
        .split(|byte| *byte == b'\n')
        .map(|piece| match LogEntry::decode(piece) {
            Ok(LogEntry::Line(line)) => (line.at, line.stream, line.continued, line.text),
            other => panic!(
                "a line that the encoder appended is no line of a log: {other:?}: {}",
                shown(piece)
            ),
        })
        .collect()
}

/// The (continued, text) of the lines of one stream, in their order.
pub fn entries_of(lines: &[Line], stream: LogStream) -> Vec<(bool, String)> {
    lines
        .iter()
        .filter(|line| line.1 == stream)
        .map(|line| (line.2, line.3.clone()))
        .collect()
}

/// `ref_entries(values, bytes)`, from V1 to V4: the text is `String::from_utf8_lossy(bytes)`;
/// it is masked with `ref_mask`; it is cut at line feeds, where what follows the last line
/// feed is a line only when it is not empty; every line becomes one entry, or, when it has
/// more than 16 384 bytes, several: each takes as many whole characters as fit into 16 384
/// bytes, and all but the first are continued. The result is a list of (continued, text).
pub fn ref_entries<S: AsRef<str>>(values: &[S], bytes: &[u8]) -> Vec<(bool, String)> {
    let text = String::from_utf8_lossy(bytes);
    let masked = ref_mask(values, text.as_bytes());
    // The values are strings and the text is valid UTF-8, so every masked run begins and
    // ends between two characters.
    let masked = match String::from_utf8(masked) {
        Ok(masked) => masked,
        Err(error) => panic!("the reference of the mask gave bytes that are no text: {error}"),
    };

    let mut lines: Vec<&str> = masked.split('\n').collect();
    // `split` gives what follows the last line feed, also when that is nothing.
    if lines.last().is_some_and(|last| last.is_empty()) {
        lines.pop();
    }

    let mut entries = Vec::new();
    for line in lines {
        let mut rest = line;
        let mut continued = false;
        while rest.len() > MAX_TEXT_LEN {
            let mut cut = MAX_TEXT_LEN;
            while !rest.is_char_boundary(cut) {
                cut -= 1;
            }
            entries.push((continued, rest[..cut].to_owned()));
            rest = &rest[cut..];
            continued = true;
        }
        entries.push((continued, rest.to_owned()));
    }
    entries
}

// The file.

/// `read_after(file, after)` of section 5.9 of the 015 specification, for a file whose header
/// names no note: the header and its length, the entries after the position `after`, each
/// with its position, and the position to continue from.
pub fn read_after(
    file: &[u8],
    after: LogPosition,
) -> (LogHeader, usize, Vec<(LogPosition, LogEntry)>, LogPosition) {
    let start = &file[..file.len().min(MAX_HEADER_LEN)];
    let (header, header_len) = match LogHeader::decode(start) {
        Ok(decoded) => decoded,
        Err(error) => panic!("the file does not begin with a header: {error}"),
    };
    assert_eq!(header.gap_at, None, "the header names a note");
    let map = LogMap::without_gap(header_len);

    let mut offset = usize::try_from(map.offset_of(after)).unwrap();
    let mut entries = Vec::new();
    while let Some(len) = file[offset..].iter().position(|byte| *byte == b'\n') {
        let entry = match LogEntry::decode(&file[offset..offset + len]) {
            Ok(entry) => entry,
            Err(error) => panic!("the line at the offset {offset} is no entry: {error}"),
        };
        entries.push((map.position_of(offset as u64), entry));
        offset += len + 1;
    }
    (header, header_len, entries, map.position_of(offset as u64))
}

// Generated inputs.

/// The generator of the generated cases: xorshift on 64 bits, started with the seed that the
/// case names.
pub struct Xorshift(u64);

impl Xorshift {
    pub fn new(seed: u64) -> Xorshift {
        assert_ne!(seed, 0, "xorshift stays at 0 for ever");
        Xorshift(seed)
    }

    /// The next number.
    pub fn draw(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    /// One draw, as a number from 0 to `n - 1`. It is taken from the upper half of the draw.
    pub fn below(&mut self, n: usize) -> usize {
        ((self.draw() >> 32) % n as u64) as usize
    }

    /// One draw, as a number from `low` to `high`, both included.
    pub fn between(&mut self, low: usize, high: usize) -> usize {
        low + self.below(high - low + 1)
    }

    /// Divides `range` into pieces of 1 to `max` random bytes, one draw for each piece, and
    /// appends them to `pieces`. The last piece is cut to what is left.
    pub fn cut(&mut self, range: Range<usize>, max: usize, pieces: &mut Vec<Range<usize>>) {
        let mut at = range.start;
        while at < range.end {
            let end = (at + self.between(1, max)).min(range.end);
            pieces.push(at..end);
            at = end;
        }
    }
}
