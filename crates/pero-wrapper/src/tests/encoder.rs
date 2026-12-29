//! The encoder: case 94 of 121-wrapper-logs. No process, no sender, no clock.

use pero_contracts::Timestamp;
use pero_contracts::step_log::{LogEntry, LogStream, MAX_TEXT_LEN};

use crate::{LogEncoder, Mask};

use super::mask::{Xorshift, ref_cut_off, ref_mask};
use super::support::{after, t0};

/// A line of a log as a test looks at it: the time, the stream, `continued`, the text.
pub(super) type Line = (Timestamp, LogStream, bool, String);

/// The lines that were appended: whole lines of a log, each of which reads back.
pub(super) fn lines_of(out: &[u8]) -> Vec<Line> {
    let Some((last, pieces)) = out.split_last() else {
        return Vec::new();
    };
    assert_eq!(*last, b'\n', "what was appended ends with a line feed");
    pieces
        .split(|byte| *byte == b'\n')
        .map(|piece| match LogEntry::decode(piece) {
            Ok(LogEntry::Line(line)) => (line.at, line.stream, line.continued, line.text),
            other => panic!("no line of a log: {other:?}"),
        })
        .collect()
}

fn entries_of(out: &[u8]) -> Vec<(bool, String)> {
    lines_of(out)
        .into_iter()
        .map(|(_, _, continued, text)| (continued, text))
        .collect()
}

/// V3 and V4 for masked text: lines at line feeds, entries of whole characters.
fn ref_cut(masked: &[u8]) -> Vec<(bool, String)> {
    let masked = std::str::from_utf8(masked).unwrap();
    let mut lines: Vec<&str> = masked.split('\n').collect();
    if lines.last() == Some(&"") {
        lines.pop();
    }
    let mut entries = Vec::new();
    for line in lines {
        let mut text = String::new();
        let mut continued = false;
        for character in line.chars() {
            if text.len() + character.len_utf8() > MAX_TEXT_LEN {
                entries.push((continued, std::mem::take(&mut text)));
                continued = true;
            }
            text.push(character);
        }
        entries.push((continued, text));
    }
    entries
}

/// V1 to V4 with what V7 adds: the entries of a stream that ended.
fn ref_entries(values: &[&[u8]], bytes: &[u8]) -> Vec<(bool, String)> {
    let text = String::from_utf8_lossy(bytes);
    ref_cut(&ref_mask(values, text.as_bytes()))
}

/// V12: the entries of a stream that was cut off.
fn ref_entries_cut_off(values: &[&[u8]], bytes: &[u8]) -> Vec<(bool, String)> {
    // Without the bytes of a last character that is not complete.
    let open = (1..=3usize.min(bytes.len()))
        .rev()
        .find(|&len| {
            std::str::from_utf8(&bytes[bytes.len() - len..])
                .is_err_and(|error| error.valid_up_to() == 0 && error.error_len().is_none())
        })
        .unwrap_or(0);
    let text = String::from_utf8_lossy(&bytes[..bytes.len() - open]);
    ref_cut(&ref_cut_off(values, text.as_bytes()))
}

fn encoder_of(values: &[&[u8]]) -> LogEncoder {
    LogEncoder::new(&Mask::new(
        values
            .iter()
            .map(|value| std::str::from_utf8(value).unwrap()),
    ))
}

/// The examples of section 6 of the specification.
#[test]
fn the_examples_of_the_specification() {
    let mut encoder = LogEncoder::new(&Mask::new(["s3cr3t-not-real"]));
    let mut out = Vec::new();
    encoder.push(t0(), LogStream::Out, b"key=s3cr3t-", &mut out);
    assert!(out.is_empty());
    encoder.push(after(2), LogStream::Out, b"not-real\nnext", &mut out);
    assert_eq!(out, b"2026-12-25T03:00:02.000Z out key=***\n");
    encoder.end(after(3), LogStream::Out, &mut out);
    assert_eq!(
        out,
        b"2026-12-25T03:00:02.000Z out key=***\n2026-12-25T03:00:03.000Z out next\n"
    );

    for cut_off in [true, false] {
        let mut encoder = LogEncoder::new(&Mask::new(["tok-121-not-real"]));
        let mut out = Vec::new();
        encoder.push(t0(), LogStream::Out, b"last tok-121-not-re", &mut out);
        assert!(out.is_empty());
        let text = if cut_off {
            encoder.cut_off(after(1), LogStream::Out, &mut out);
            "last "
        } else {
            encoder.end(after(1), LogStream::Out, &mut out);
            "last tok-121-not-re"
        };
        assert_eq!(
            lines_of(&out),
            [(after(1), LogStream::Out, false, text.to_owned())]
        );
    }
}

/// Case 94 (V1, V5, section 3): while a stream of 100 000 bytes without a line feed is
/// pushed, the encoder holds at most 3 bytes of a character and at most one entry.
#[test]
fn the_encoder_holds_at_most_a_character_and_an_entry() {
    let mut generator = Xorshift(0x0121_0094_0000_0001);
    let mut stream = Vec::new();
    while stream.len() < 100_000 {
        stream.extend_from_slice(["a", "é", "€", "😀"][generator.below(4)].as_bytes());
    }
    let mut encoder = LogEncoder::new(&Mask::default());
    let mut out = Vec::new();
    for piece in generator.pieces(&stream, 5) {
        encoder.push(t0(), LogStream::Out, piece, &mut out);
        let (character, text) = encoder.held(LogStream::Out);
        assert!(character <= 3, "{character} bytes of a character are held");
        assert!(text <= MAX_TEXT_LEN, "{text} bytes of an entry are held");
        assert_eq!(encoder.held(LogStream::Err), (0, 0));
    }
    encoder.end(t0(), LogStream::Out, &mut out);
    assert_eq!(encoder.held(LogStream::Out), (0, 0));
    assert_eq!(entries_of(&out), ref_entries(&[], &stream));
    assert!(entries_of(&out).len() >= 6);
}

/// One generated stream: short parts, and in a long round a run that reaches the border of
/// an entry.
fn generated(generator: &mut Xorshift, long: bool) -> (Vec<Vec<u8>>, Vec<u8>) {
    const LETTERS: [&str; 4] = ["a", "b", "é", "\n"];
    const PARTS: [&[u8]; 6] = [b"a", b"b", "é".as_bytes(), "€".as_bytes(), b"\n", b"\xFF"];
    let mut values = Vec::new();
    for _ in 0..generator.below(3) {
        let mut value = Vec::new();
        for _ in 0..generator.between(1, 4) {
            value.extend_from_slice(LETTERS[generator.below(4)].as_bytes());
        }
        values.push(value);
    }
    let mut stream = Vec::new();
    let parts = |generator: &mut Xorshift, stream: &mut Vec<u8>, low: usize, high: usize| {
        for _ in 0..generator.between(low, high) {
            stream.extend_from_slice(PARTS[generator.below(6)]);
        }
    };
    if long {
        parts(generator, &mut stream, 0, 3);
        stream.extend_from_slice(&vec![b'x'; 16_380]);
        parts(generator, &mut stream, 2, 12);
    } else {
        parts(generator, &mut stream, 0, 30);
    }
    (values, stream)
}

/// Case 94 (V8): the entries do not depend on how the stream is divided.
#[test]
fn generated_streams_give_the_entries_of_the_reference() {
    let mut generator = Xorshift(0x0121_0094_0000_0002);
    for number in 0..1_100 {
        let long = number >= 1_000;
        let (values, stream) = generated(&mut generator, long);
        let values: Vec<&[u8]> = values.iter().map(Vec::as_slice).collect();
        let mut encoder = encoder_of(&values);
        let mut out = Vec::new();
        let small = if long {
            stream.len().saturating_sub(40)
        } else {
            0
        };
        encoder.push(t0(), LogStream::Out, &stream[..small], &mut out);
        for piece in generator.pieces(&stream[small..], 3) {
            encoder.push(t0(), LogStream::Out, piece, &mut out);
        }
        encoder.end(t0(), LogStream::Out, &mut out);
        assert_eq!(
            entries_of(&out),
            ref_entries(&values, &stream),
            "{values:?} {:?}",
            &stream[small..]
        );
    }
}

/// Case 94 (V12): a stream that is cut off, at every position of a short stream and near
/// the end of a long one, gives the list of V12 however it was divided.
#[test]
fn generated_streams_cut_off_give_the_entries_of_the_reference() {
    let mut generator = Xorshift(0x0121_0094_0000_0003);
    for number in 0..660 {
        let long = number >= 600;
        let (values, stream) = generated(&mut generator, long);
        let values: Vec<&[u8]> = values.iter().map(Vec::as_slice).collect();
        let first = if long {
            stream.len().saturating_sub(12)
        } else {
            0
        };
        for at in first..=stream.len() {
            let mut encoder = encoder_of(&values);
            let mut out = Vec::new();
            let small = if long { at.saturating_sub(40) } else { 0 };
            encoder.push(t0(), LogStream::Out, &stream[..small], &mut out);
            for piece in generator.pieces(&stream[small..at], 3) {
                encoder.push(t0(), LogStream::Out, piece, &mut out);
            }
            encoder.cut_off(after(1), LogStream::Out, &mut out);
            assert_eq!(
                entries_of(&out),
                ref_entries_cut_off(&values, &stream[..at]),
                "{values:?} {:?} cut off at {at}",
                &stream[small..]
            );
            assert_eq!(encoder.held(LogStream::Out), (0, 0));

            // The stream begins anew: nothing of what was dropped comes back.
            let before = out.len();
            encoder.push(after(2), LogStream::Out, b"new\n", &mut out);
            encoder.end(after(2), LogStream::Out, &mut out);
            assert_eq!(
                entries_of(&out[before..]),
                ref_entries(&values, b"new\n"),
                "{values:?} after a cut at {at}"
            );
            assert!(
                lines_of(&out[before..])
                    .iter()
                    .all(|line| line.0 == after(2))
            );
        }
    }
}

/// V9: the two streams are apart, and the end of one changes nothing of the other.
#[test]
fn the_two_streams_are_apart() {
    let mut encoder = LogEncoder::new(&Mask::new(["tok-121-not-real"]));
    let mut out = Vec::new();
    encoder.push(t0(), LogStream::Out, b"o tok-121-", &mut out);
    encoder.push(t0(), LogStream::Err, b"not-real e \xE2\x82", &mut out);
    encoder.push(t0(), LogStream::Out, b"\xAC", &mut out);
    encoder.cut_off(after(1), LogStream::Err, &mut out);
    encoder.end(after(2), LogStream::Out, &mut out);
    assert_eq!(
        lines_of(&out),
        [
            (after(1), LogStream::Err, false, "not-real e ".to_owned()),
            (
                after(2),
                LogStream::Out,
                false,
                "o tok-121-\u{FFFD}".to_owned()
            ),
        ]
    );
}

/// I3.
#[test]
fn debug_shows_no_value_and_no_byte() {
    let mut encoder = LogEncoder::new(&Mask::new(["tok-121-not-real"]));
    encoder.push(
        t0(),
        LogStream::Out,
        b"output-bytes tok-121-",
        &mut Vec::new(),
    );
    for text in [format!("{encoder:?}"), format!("{encoder:#?}")] {
        assert!(!text.contains("tok-121"), "{text}");
        assert!(!text.contains("not-real"), "{text}");
        assert!(!text.contains("output-bytes"), "{text}");
    }
}
