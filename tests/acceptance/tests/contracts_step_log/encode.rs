//! Cases 9 to 17: writing an entry (specification, W1 to W8, and F1 for case 11).

use pero_contracts::Timestamp;
use pero_contracts::step_log::{
    LINE_PREFIX_LEN, LogEncodeError, LogEntry, LogHeader, LogLine, LogStream, MAX_GAP_LEN,
    MAX_LINE_LEN, encode_line,
};

use crate::support::{
    E1_LINE, E2_LINE, E3_LINE, FILE_E1, G3_LINE, G4_LINE, bytes_of, e1, e2, e3, examples, g3, g4,
    gap, members, repeat, ts,
};

/// What `encode_line` appends to an empty `Vec`, as text. The call must succeed.
fn written(at: Timestamp, stream: LogStream, continued: bool, text: &str) -> String {
    let mut out = Vec::new();
    assert_eq!(
        encode_line(&mut out, at, stream, continued, text),
        Ok(()),
        "a text of {} bytes was not accepted",
        text.len()
    );
    as_text(out)
}

/// What `encode_line` appends to an empty `Vec` for the members of a line.
fn written_for(line: &LogLine) -> String {
    written(line.at, line.stream, line.continued, &line.text)
}

fn as_text(bytes: Vec<u8>) -> String {
    match String::from_utf8(bytes) {
        Ok(text) => text,
        Err(error) => panic!("the bytes written are not UTF-8: {error}"),
    }
}

#[test]
fn case_09_encode_line_writes_the_line_and_one_line_feed() {
    let expected = [
        (e1(), E1_LINE, 45),
        (e2(), E2_LINE, 52),
        (e3(), E3_LINE, 34),
    ];
    for (entry, line, len) in expected {
        let out = written_for(members(&entry));
        assert_eq!(out, format!("{line}\n"));
        assert_eq!(out.len(), len);
    }

    let out = written_for(members(&e1()));
    assert_eq!(out.len(), LINE_PREFIX_LEN + "fetching page 1".len() + 1);
}

#[test]
fn case_10_a_continued_entry_has_a_plus_sign_after_the_marker() {
    let at = ts("2026-12-10T03:00:04.250Z");

    let out = written(at, LogStream::Out, true, " (retry)");
    assert_eq!(out, "2026-12-10T03:00:04.250Z out+ (retry)\n");
    assert_eq!(out.len(), 38);

    assert_eq!(
        written(at, LogStream::Err, true, "x"),
        "2026-12-10T03:00:04.250Z err+x\n"
    );
    assert_eq!(
        written(at, LogStream::Err, false, "x"),
        "2026-12-10T03:00:04.250Z err x\n"
    );
}

#[test]
fn case_11_writing_appends_and_a_header_with_three_lines_is_the_file_e1() {
    let mut file = Vec::new();
    LogHeader::default().encode(&mut file);
    for entry in [e1(), e2(), e3()] {
        let line = members(&entry);
        assert_eq!(
            encode_line(&mut file, line.at, line.stream, line.continued, &line.text),
            Ok(())
        );
    }
    assert_eq!(as_text(file), FILE_E1);
    assert_eq!(FILE_E1.len(), 142);

    let mut kept = b"kept".to_vec();
    let entry = e3();
    let line = members(&entry);
    assert_eq!(
        encode_line(&mut kept, line.at, line.stream, line.continued, &line.text),
        Ok(())
    );
    assert_eq!(as_text(kept), "kept2026-12-10T03:00:03.004Z out done\n");
}

#[test]
fn case_12_every_text_without_a_line_feed_is_written_as_it_is() {
    let at = ts("2026-12-10T03:00:05Z");

    let out = written(at, LogStream::Err, false, "");
    assert_eq!(out, "2026-12-10T03:00:05.000Z err \n");
    assert_eq!(out.len(), 30);

    let longest = repeat("a", 16384);
    let crabs = repeat("🦀", 4096);
    assert_eq!(crabs.len(), 16384);
    let texts = [
        "a\rb",
        "ends with a carriage return\r",
        "\ttab",
        "nul\0nul",
        "\u{1b}[31mred\u{1b}[0m",
        "  two spaces before and after  ",
        "é",
        "日本語",
        "line\u{2028}separator",
        "\u{85}",
        "2026-12-10T03:00:05.000Z out nested",
        "+",
        longest.as_str(),
        crabs.as_str(),
    ];
    for text in texts {
        let out = written(at, LogStream::Out, false, text);
        assert!(
            out == format!("2026-12-10T03:00:05.000Z out {text}\n"),
            "a text of {} bytes was not written as it is",
            text.len()
        );
        assert_eq!(out.len(), 29 + text.len() + 1);
    }

    let out = written(at, LogStream::Out, false, &longest);
    assert_eq!(out.len(), 16414);
    assert_eq!(out.len(), MAX_LINE_LEN + 1);
}

#[test]
fn case_13_a_long_text_and_a_line_feed_are_refused_and_nothing_is_written() {
    let at = ts("2026-12-10T03:00:05Z");
    let table = [
        (
            repeat("a", 16385),
            LogEncodeError::TextTooLong { len: 16385 },
        ),
        (
            format!("{}a", repeat("🦀", 4096)),
            LogEncodeError::TextTooLong { len: 16385 },
        ),
        ("a\nb".to_string(), LogEncodeError::LineFeed { index: 1 }),
        ("\n".to_string(), LogEncodeError::LineFeed { index: 0 }),
        ("ends\n".to_string(), LogEncodeError::LineFeed { index: 4 }),
        ("é\nb\nc".to_string(), LogEncodeError::LineFeed { index: 2 }),
        ("a\r\nb".to_string(), LogEncodeError::LineFeed { index: 2 }),
        (
            format!("\n{}", repeat("a", 16385)),
            LogEncodeError::TextTooLong { len: 16386 },
        ),
    ];

    for (row, (text, error)) in table.iter().enumerate() {
        for continued in [false, true] {
            let mut out = b"kept".to_vec();
            assert_eq!(
                encode_line(&mut out, at, LogStream::Out, continued, text),
                Err(error.clone()),
                "encode_line, row {row}, continued {continued}"
            );
            assert_eq!(
                out, b"kept",
                "encode_line, row {row}, continued {continued}"
            );

            let entry = LogEntry::Line(LogLine {
                at,
                stream: LogStream::Out,
                continued,
                text: text.clone(),
            });
            let mut out = b"kept".to_vec();
            assert_eq!(
                entry.encode(&mut out),
                Err(error.clone()),
                "LogEntry::encode, row {row}, continued {continued}"
            );
            assert_eq!(
                out, b"kept",
                "LogEntry::encode, row {row}, continued {continued}"
            );
        }
    }
}

#[test]
fn case_14_the_time_is_always_written_with_milliseconds() {
    let expected = [
        (Timestamp::UNIX_EPOCH, "1970-01-01T00:00:00.000Z out x\n"),
        (Timestamp::MAX, "9998-12-31T23:59:59.999Z out x\n"),
        (
            ts("2026-12-25T03:00:00Z"),
            "2026-12-25T03:00:00.000Z out x\n",
        ),
        (
            ts("2026-12-25T03:00:00.007Z"),
            "2026-12-25T03:00:00.007Z out x\n",
        ),
    ];
    for (at, line) in expected {
        assert_eq!(written(at, LogStream::Out, false, "x"), line);
    }
}

#[test]
fn case_15_an_entry_is_encoded_as_its_line_and_a_note_with_its_two_numbers() {
    for example in examples() {
        let bytes = as_text(bytes_of(&example.entry));
        assert_eq!(
            bytes,
            written_for(members(&example.entry)),
            "{}",
            example.name
        );
        assert_eq!(bytes, format!("{}\n", example.line), "{}", example.name);
        assert_eq!(bytes.len(), example.len, "{}", example.name);
    }

    let bytes = as_text(bytes_of(&g3()));
    assert_eq!(bytes, format!("{G3_LINE}\n"));
    assert_eq!(bytes.len(), 46);

    let bytes = as_text(bytes_of(&g4()));
    assert_eq!(bytes, format!("{G4_LINE}\n"));
    assert_eq!(bytes.len(), 47);

    let bytes = as_text(bytes_of(&gap("2026-12-10T03:07:40Z", 1, 1)));
    assert_eq!(bytes, "2026-12-10T03:07:40.000Z gap bytes=1 lines=1\n");
    assert_eq!(bytes.len(), 45);

    let bytes = as_text(bytes_of(&gap("2026-12-10T03:07:40Z", 1_048_576, 20_000)));
    assert_eq!(
        bytes,
        "2026-12-10T03:07:40.000Z gap bytes=1048576 lines=20000\n"
    );

    let bytes = as_text(bytes_of(&gap("2026-12-10T03:07:40Z", u64::MAX, u64::MAX)));
    assert_eq!(
        bytes,
        "2026-12-10T03:07:40.000Z gap bytes=18446744073709551615 lines=18446744073709551615\n"
    );
    assert_eq!(bytes.len(), 83);
    assert_eq!(bytes.len(), MAX_GAP_LEN);

    let mut kept = b"kept".to_vec();
    assert_eq!(g3().encode(&mut kept), Ok(()));
    assert_eq!(as_text(kept), format!("kept{G3_LINE}\n"));
}

#[test]
fn case_16_a_note_for_nothing_is_refused_and_nothing_is_written() {
    for (bytes, lines) in [(0, 3), (3, 0), (0, 0)] {
        let mut out = b"kept".to_vec();
        assert_eq!(
            gap("2026-12-10T03:07:40Z", bytes, lines).encode(&mut out),
            Err(LogEncodeError::EmptyGap { bytes, lines })
        );
        assert_eq!(out, b"kept", "a note for {bytes} bytes in {lines} lines");
    }
}

#[test]
fn case_17_an_encode_error_prints_its_text() {
    assert_eq!(
        LogEncodeError::TextTooLong { len: 16385 }.to_string(),
        "the text of a log line has 16385 bytes, more than the 16384 that one entry holds"
    );
    assert_eq!(
        LogEncodeError::LineFeed { index: 1 }.to_string(),
        "the text of a log line holds a line feed at byte 1"
    );
    assert_eq!(
        LogEncodeError::EmptyGap { bytes: 0, lines: 3 }.to_string(),
        "a gap note for 0 bytes in 3 lines is not valid: both numbers are at least 1"
    );
}
