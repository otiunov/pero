//! Unit tests of the step log format: the cases 57 to 60 of the task's test cases, whose
//! names start with `case_` and the number, and a few of the module's own.

use super::*;
use crate::{FormatVersionError, Timestamp};

const E1_LINE: &str = "2026-12-10T03:00:02.500Z out fetching page 1";
const E2_LINE: &str = "2026-12-10T03:00:02.731Z err warning: slow response";
const G3_LINE: &str = "2026-12-10T03:00:05.100Z gap bytes=86 lines=2";
const HEADERS: [&[u8]; 2] = [b"pero-log 1\n", b"pero-log 1 gap=45\n"];

fn ts(text: &str) -> Timestamp {
    text.parse().unwrap()
}

fn pos(bytes: u64) -> LogPosition {
    LogPosition::new(bytes)
}

fn note(bytes: u64, lines: u64) -> LogGap {
    LogGap {
        at: ts("2026-12-10T03:07:40Z"),
        bytes,
        lines,
    }
}

fn bytes_of(entry: &LogEntry) -> Vec<u8> {
    let mut out = Vec::new();
    entry.encode(&mut out).unwrap();
    out
}

fn g3() -> LogEntry {
    LogEntry::Gap(LogGap {
        at: ts("2026-12-10T03:00:05.100Z"),
        bytes: 86,
        lines: 2,
    })
}

#[test]
fn case_57_the_map_counts_the_digits_of_a_note_as_encode_writes_them() {
    for b in 1..=20_u32 {
        for l in 1..=20_u32 {
            let bytes = 10_u64.pow(b - 1);
            let lines = 10_u64.pow(l - 1);
            let note = note(bytes, lines);
            let n = u64::try_from(bytes_of(&LogEntry::Gap(note)).len()).unwrap();
            assert_eq!(n, 43 + u64::from(b) + u64::from(l), "{b} and {l} digits");

            let map = LogMap::with_gap(18, pos(45), &note);
            assert_eq!(map.offset_of(pos(45 + bytes)), 63 + n, "{b} and {l} digits");
            assert_eq!(
                map.position_of(63 + n),
                pos(45 + bytes),
                "{b} and {l} digits"
            );
            assert_eq!(map.position_of(63 + n - 1), pos(45), "{b} and {l} digits");
        }
    }
}

#[test]
fn case_58_every_beginning_of_a_line_and_of_a_header_is_read_as_what_it_is() {
    let e1 = E1_LINE.as_bytes();
    for len in 0..=e1.len() {
        let beginning = &E1_LINE[..len];
        let result = LogEntry::decode(beginning.as_bytes());
        if len < LINE_PREFIX_LEN {
            assert_eq!(
                result,
                Err(LogDecodeError::Prefix {
                    start: beginning.to_owned()
                }),
                "length {len}"
            );
        } else {
            assert_eq!(
                result,
                Ok(LogEntry::Line(LogLine {
                    at: ts("2026-12-10T03:00:02.500Z"),
                    stream: LogStream::Out,
                    continued: false,
                    text: "fetching page 1"[..len - LINE_PREFIX_LEN].to_owned(),
                })),
                "length {len}"
            );
        }
    }

    assert_eq!(G3_LINE.len(), 45);
    for len in 0..=G3_LINE.len() {
        let beginning = &G3_LINE[..len];
        let result = LogEntry::decode(beginning.as_bytes());
        if len < LINE_PREFIX_LEN {
            assert_eq!(
                result,
                Err(LogDecodeError::Prefix {
                    start: beginning.to_owned()
                }),
                "length {len}"
            );
        } else if len < G3_LINE.len() {
            assert_eq!(
                result,
                Err(LogDecodeError::Gap {
                    text: beginning[LINE_PREFIX_LEN..].to_owned()
                }),
                "length {len}"
            );
        } else {
            assert_eq!(result, Ok(g3()));
        }
    }

    for header in HEADERS {
        for len in 0..header.len() {
            assert!(
                matches!(
                    LogHeader::decode(&header[..len]),
                    Err(LogHeaderError::Malformed { .. })
                ),
                "{:?}",
                String::from_utf8_lossy(&header[..len])
            );
        }
        let (_, len) = LogHeader::decode(header).unwrap();
        assert_eq!(len, header.len());
    }
}

#[test]
fn case_59_a_changed_byte_of_the_prefix_is_reported_and_one_of_the_text_is_kept() {
    let line = E2_LINE.as_bytes();
    assert_eq!(line.len(), 51);
    let changed = |index: usize, byte: u8| {
        let mut copy = line.to_vec();
        copy[index] = byte;
        LogEntry::decode(&copy)
    };

    for index in 0..LINE_PREFIX_LEN {
        assert!(
            matches!(changed(index, b'x'), Err(LogDecodeError::Prefix { .. })),
            "x at {index}"
        );
        assert_eq!(
            changed(index, b'\n'),
            Err(LogDecodeError::LineFeed { index }),
            "a line feed at {index}"
        );
        assert_eq!(
            changed(index, 0xff),
            Err(LogDecodeError::NotUtf8 { valid_up_to: index }),
            "the byte FF at {index}"
        );
    }
    for index in LINE_PREFIX_LEN..line.len() {
        assert!(
            matches!(changed(index, b'x'), Ok(LogEntry::Line(_))),
            "x at {index}"
        );
    }
}

#[test]
fn case_60_whatever_decode_accepts_encodes_back_to_the_same_bytes() {
    let lines = [
        "2026-12-10T03:00:02.500Z out fetching page 1",
        "2026-12-10T03:00:04.250Z err+x",
        "2026-12-10T03:00:05.100Z gap bytes=86 lines=2",
        "2026-12-10T03:00:05.100Z gap bytes=10 lines=100",
    ];
    let mut accepted = 0;
    for line in lines {
        for index in 0..line.len() {
            for value in 0..=u8::MAX {
                let mut changed = line.as_bytes().to_vec();
                changed[index] = value;
                if let Ok(entry) = LogEntry::decode(&changed) {
                    accepted += 1;
                    changed.push(b'\n');
                    assert_eq!(
                        bytes_of(&entry),
                        changed,
                        "{line:?} with {value} at {index}"
                    );
                }
            }
        }
    }
    assert!(accepted > 1000, "{accepted} changed lines were accepted");

    for header in HEADERS {
        for index in 0..header.len() {
            for value in 0..=u8::MAX {
                let mut changed = header.to_vec();
                changed[index] = value;
                if let Ok((decoded, len)) = LogHeader::decode(&changed) {
                    let mut out = Vec::new();
                    decoded.encode(&mut out);
                    assert_eq!(out, &changed[..len], "header with {value} at {index}");
                }
            }
        }
    }
}

/// Design review 2, finding 1: statement M2 promises no panic for a note of 0 bytes or of
/// 0 lines, which no file holds. Zero is written with one digit.
#[test]
fn a_map_takes_a_note_of_zero_bytes_or_zero_lines() {
    for (bytes, lines) in [(0, 0), (0, 3), (86, 0)] {
        let map = LogMap::with_gap(18, pos(45), &note(bytes, lines));
        // The line of such a note would have 43 bytes and one digit for each number.
        let after_note = 63 + 43 + 1 + if bytes == 0 { 1 } else { 2 };
        assert_eq!(map.position_of(after_note), pos(45 + bytes));
        assert_eq!(map.position_of(after_note - 1), pos(45));
        assert_eq!(map.position_of(63), pos(45));
        assert_eq!(map.offset_of(pos(44)), 62);
        assert_eq!(map.offset_of(pos(45 + bytes + 1)), after_note + 1);
        // Which of the two offsets the position of the note gets is not part of the contract.
        let at_note = map.offset_of(pos(45));
        assert!(at_note == 63 || at_note == after_note, "{at_note}");
    }

    for header_len in [0, usize::MAX] {
        for at in [0, u64::MAX] {
            let map = LogMap::with_gap(header_len, pos(at), &note(0, 0));
            for value in [0, 1, u64::MAX - 1, u64::MAX] {
                let _ = map.offset_of(pos(value));
                let _ = map.position_of(value);
            }
        }
    }
}

#[test]
fn the_constants_agree_with_what_encode_writes() {
    assert_eq!(MAX_LINE_LEN, LINE_PREFIX_LEN + MAX_TEXT_LEN);

    let mut header = Vec::new();
    LogHeader {
        gap_at: Some(pos(u64::MAX)),
    }
    .encode(&mut header);
    assert_eq!(header.len(), MAX_HEADER_LEN);

    let largest = LogEntry::Gap(LogGap {
        at: Timestamp::MAX,
        bytes: u64::MAX,
        lines: u64::MAX,
    });
    assert_eq!(bytes_of(&largest).len(), MAX_GAP_LEN);

    let mut line = Vec::new();
    let text = "a".repeat(MAX_TEXT_LEN);
    encode_line(&mut line, Timestamp::MAX, LogStream::Err, true, &text).unwrap();
    assert_eq!(line.len(), MAX_LINE_LEN + 1);
    assert!(line.starts_with(b"9998-12-31T23:59:59.999Z err+a"));
}

#[test]
fn a_number_has_one_text() {
    assert_eq!(parse_number(b"0"), Some(0));
    assert_eq!(parse_number(b"45"), Some(45));
    assert_eq!(parse_number(b"18446744073709551615"), Some(u64::MAX));
    for text in [
        "",
        "00",
        "045",
        "+1",
        "-1",
        " 1",
        "1 ",
        "1_000",
        "1e3",
        "٣",
        "18446744073709551616",
        "99999999999999999999",
        "100000000000000000000",
    ] {
        assert_eq!(parse_number(text.as_bytes()), None, "{text:?}");
    }
}

#[test]
fn an_error_leaves_the_output_as_it_was() {
    let mut out = b"kept".to_vec();
    assert_eq!(
        encode_line(
            &mut out,
            Timestamp::UNIX_EPOCH,
            LogStream::Out,
            false,
            "a\nb"
        ),
        Err(LogEncodeError::LineFeed { index: 1 })
    );
    assert_eq!(
        LogEntry::Gap(note(0, 3)).encode(&mut out),
        Err(LogEncodeError::EmptyGap { bytes: 0, lines: 3 })
    );
    assert_eq!(out, b"kept");

    LogEntry::Gap(note(86, 2)).encode(&mut out).unwrap();
    assert_eq!(out, b"kept2026-12-10T03:07:40.000Z gap bytes=86 lines=2\n");
}

#[test]
fn a_newer_header_is_unsupported_whatever_follows_its_version() {
    for (start, found) in [
        (&b"pero-log 2\n"[..], 2),
        (b"pero-log 2 anything at all", 2),
        (b"pero-log 4294967295\n", u32::MAX),
    ] {
        assert_eq!(
            LogHeader::decode(start),
            Err(LogHeaderError::Unsupported {
                source: FormatVersionError::Unsupported { found, newest: 1 }
            })
        );
    }
    for start in [
        &b"pero-log 2"[..],
        b"pero-log 0\n",
        b"pero-log 4294967296\n",
    ] {
        assert!(matches!(
            LogHeader::decode(start),
            Err(LogHeaderError::Malformed { .. })
        ));
    }
}

#[test]
fn a_position_is_a_string_of_digits_in_json() {
    assert_eq!(serde_json::to_string(&pos(131)).unwrap(), "\"131\"");
    assert_eq!(
        serde_json::from_str::<LogPosition>("\"18446744073709551615\"").unwrap(),
        pos(u64::MAX)
    );
    assert!(serde_json::from_str::<LogPosition>("131").is_err());
    let error = serde_json::from_str::<LogPosition>("\"01\"").unwrap_err();
    let expected = LogPositionError::Malformed {
        value: "01".to_owned(),
    };
    assert!(error.to_string().contains(&expected.to_string()));
}
