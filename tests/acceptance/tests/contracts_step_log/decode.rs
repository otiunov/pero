//! Cases 18 to 28: reading an entry (specification, R1 to R7).

use pero_contracts::step_log::{LogDecodeError, LogEntry, LogStream, MAX_LINE_LEN};

use crate::support::{
    E1_LINE, E2_LINE, E5_LINE, E6_LINE, G3_LINE, G4_LINE, N, P, bytes_of, e1, e2, e5, e6,
    example_files, examples, g3, g4, gap, line, lines_after_header, repeat,
};

/// `decode` of a line that is given as text.
fn decode(line: &str) -> Result<LogEntry, LogDecodeError> {
    LogEntry::decode(line.as_bytes())
}

#[test]
fn case_18_decode_reads_lines_of_both_streams_and_notes() {
    assert_eq!(decode(E1_LINE), Ok(e1()));
    assert_eq!(decode(E2_LINE), Ok(e2()));
    assert_eq!(decode(E5_LINE), Ok(e5()));
    assert_eq!(decode(E6_LINE), Ok(e6()));

    assert_eq!(
        decode("2026-12-10T03:00:05.000Z err+"),
        Ok(line("2026-12-10T03:00:05Z", LogStream::Err, true, ""))
    );

    assert_eq!(decode(G3_LINE), Ok(g3()));
    assert_eq!(decode(G4_LINE), Ok(g4()));
}

#[test]
fn case_19_an_entry_and_its_line_give_each_other_back() {
    let mut entries: Vec<LogEntry> = examples()
        .into_iter()
        .map(|example| example.entry)
        .collect();
    entries.extend([
        g3(),
        g4(),
        gap("1970-01-01T00:00:00Z", 1, 1),
        gap("9998-12-31T23:59:59.999Z", u64::MAX, u64::MAX),
        line("1970-01-01T00:00:00Z", LogStream::Out, false, ""),
        line(
            "9998-12-31T23:59:59.999Z",
            LogStream::Err,
            true,
            &repeat("a", 16384),
        ),
        line(
            "2026-12-10T03:00:05Z",
            LogStream::Out,
            false,
            "a\rb\t\0é日本語🦀 ",
        ),
        line(
            "2026-12-10T03:00:05Z",
            LogStream::Out,
            false,
            "2026-12-10T03:00:05.000Z gap bytes=1 lines=1",
        ),
    ]);
    assert_eq!(entries.len(), 15);

    for (index, entry) in entries.iter().enumerate() {
        let bytes = bytes_of(entry);
        let Some((last, without_last)) = bytes.split_last() else {
            panic!("entry {index} was encoded as no bytes");
        };
        assert_eq!(*last, b'\n', "entry {index} must end with a line feed");
        assert!(
            !without_last.contains(&b'\n'),
            "entry {index} holds a second line feed"
        );
        assert!(
            bytes.len() <= MAX_LINE_LEN + 1,
            "entry {index} has {} bytes",
            bytes.len()
        );
        assert!(
            LogEntry::decode(without_last) == Ok(entry.clone()),
            "entry {index} did not come back from its bytes"
        );
    }

    for file in example_files() {
        let lines = lines_after_header(file.bytes);
        assert_eq!(
            lines.len(),
            file.entries.len(),
            "the lines of {}",
            file.name
        );
        for (index, line) in lines.into_iter().enumerate() {
            let entry = match LogEntry::decode(line) {
                Ok(entry) => entry,
                Err(error) => panic!("line {index} of {} was not read: {error}", file.name),
            };
            let mut expected = line.to_vec();
            expected.push(b'\n');
            assert_eq!(bytes_of(&entry), expected, "line {index} of {}", file.name);
        }
    }
}

#[test]
fn case_20_the_text_of_a_line_is_kept_as_it_is() {
    let texts = [
        "",
        " ",
        "  x  ",
        "x\r",
        "\tx",
        "+",
        " +x",
        "out ",
        "é",
        "\u{feff}x",
        "2026-12-10T03:00:02.500Z err nested",
        "bytes=1 lines=1",
    ];
    for text in texts {
        assert_eq!(
            decode(&format!("{P}{text}")),
            Ok(line(
                "2026-12-10T03:00:02.500Z",
                LogStream::Out,
                false,
                text
            )),
            "{text:?}"
        );
    }
}

#[test]
fn case_21_a_line_longer_than_the_longest_entry_is_rejected() {
    let longest = format!("{P}{}", repeat("a", 16384));
    assert_eq!(longest.len(), 16413);
    assert!(
        decode(&longest)
            == Ok(line(
                "2026-12-10T03:00:02.500Z",
                LogStream::Out,
                false,
                &repeat("a", 16384)
            )),
        "the longest entry was not read"
    );

    assert_eq!(
        decode(&format!("{P}{}", repeat("a", 16385))),
        Err(LogDecodeError::TooLong { len: 16414 })
    );
    assert_eq!(
        decode(&repeat("z", 100_000)),
        Err(LogDecodeError::TooLong { len: 100_000 })
    );
}

#[test]
fn case_22_a_line_feed_in_the_line_is_rejected_with_its_place() {
    let table: [(&[u8], usize); 4] = [
        (b"2026-12-10T03:00:03.004Z out done\n", 33),
        (b"2026-12-10T03:00:03.004Z out do\nne", 31),
        (b"\n", 0),
        (b"a\nb\nc", 1),
    ];
    for (line, index) in table {
        assert_eq!(
            LogEntry::decode(line),
            Err(LogDecodeError::LineFeed { index }),
            "{:?}",
            String::from_utf8_lossy(line)
        );
    }
}

#[test]
fn case_23_bytes_that_are_not_utf8_are_rejected_with_the_valid_length() {
    let table: [(&[u8], usize); 4] = [
        (b"2026-12-10T03:00:03.004Z out ab\xff", 31),
        (b"2026-12-10T03:00:03.004Z out \xc3", 29),
        (b"\xff2026-12-10T03:00:03.004Z out done", 0),
        (b"2026-12-10T03:00:03.004Z out \xed\xa0\x80", 29),
    ];
    for (line, valid_up_to) in table {
        assert_eq!(
            LogEntry::decode(line),
            Err(LogDecodeError::NotUtf8 { valid_up_to }),
            "{:?}",
            String::from_utf8_lossy(line)
        );
    }
}

#[test]
fn case_24_a_wrong_prefix_is_rejected_with_its_first_29_characters() {
    let forty = repeat("é", 40);
    let twenty_nine = repeat("é", 29);
    // The line, the `start` of the error, and why the prefix is not valid.
    let table = [
        ("", "", "empty"),
        ("x", "x", "too short"),
        (
            "2026-12-10T03:00:02.500Z out",
            "2026-12-10T03:00:02.500Z out",
            "28 bytes: the separator is missing",
        ),
        (
            "2026-12-10T03:00:02.500Z",
            "2026-12-10T03:00:02.500Z",
            "the time alone",
        ),
        (
            "2026-12-10T03:00:02Z out hello there",
            "2026-12-10T03:00:02Z out hell",
            "no milliseconds",
        ),
        (
            "2026-12-10t03:00:02.500Z out x",
            "2026-12-10t03:00:02.500Z out ",
            "lower-case t",
        ),
        (
            "2026-12-10T03:00:02.500z out x",
            "2026-12-10T03:00:02.500z out ",
            "lower-case z",
        ),
        (
            "2026-12-10 03:00:02.500Z out x",
            "2026-12-10 03:00:02.500Z out ",
            "a space in place of T",
        ),
        (
            "2026-12-10T03:00:02,500Z out x",
            "2026-12-10T03:00:02,500Z out ",
            "a comma",
        ),
        (
            "2026-12-10T03:00:02+00:00 out x",
            "2026-12-10T03:00:02+00:00 out",
            "an offset",
        ),
        (
            "2026-13-10T03:00:02.500Z out x",
            "2026-13-10T03:00:02.500Z out ",
            "month 13",
        ),
        (
            "2026-02-30T03:00:02.500Z out x",
            "2026-02-30T03:00:02.500Z out ",
            "30 February",
        ),
        (
            "2026-12-10T24:00:00.000Z out x",
            "2026-12-10T24:00:00.000Z out ",
            "hour 24",
        ),
        (
            "2026-12-31T23:59:60.000Z out x",
            "2026-12-31T23:59:60.000Z out ",
            "second 60",
        ),
        (
            "1969-12-31T23:59:59.999Z out x",
            "1969-12-31T23:59:59.999Z out ",
            "before the range of Timestamp",
        ),
        (
            "9999-01-01T00:00:00.000Z out x",
            "9999-01-01T00:00:00.000Z out ",
            "after the range of Timestamp",
        ),
        (
            "\u{ff12}026-12-10T03:00:02.500Z out x",
            "\u{ff12}026-12-10T03:00:02.500Z out ",
            "a full-width digit two; 29 characters, 31 bytes",
        ),
        (
            "2026-12-10T03:00:02.500Z-out x",
            "2026-12-10T03:00:02.500Z-out ",
            "no space after the time",
        ),
        (
            "2026-12-10T03:00:02.500Z  out x",
            "2026-12-10T03:00:02.500Z  out",
            "two spaces",
        ),
        (
            "2026-12-10T03:00:02.500Z OUT x",
            "2026-12-10T03:00:02.500Z OUT ",
            "upper case",
        ),
        (
            "2026-12-10T03:00:02.500Z log x",
            "2026-12-10T03:00:02.500Z log ",
            "an unknown marker",
        ),
        (
            "2026-12-10T03:00:02.500Z stdout x",
            "2026-12-10T03:00:02.500Z stdo",
            "a long marker",
        ),
        (
            "2026-12-10T03:00:02.500Z out-x",
            "2026-12-10T03:00:02.500Z out-",
            "a wrong separator",
        ),
        (
            "2026-12-10T03:00:02.500Z outx",
            "2026-12-10T03:00:02.500Z outx",
            "no separator",
        ),
        (
            "2026-12-10T03:00:02.500Z out\tx",
            "2026-12-10T03:00:02.500Z out\t",
            "a tab as the separator",
        ),
        (
            "2026-12-10T03:00:02.500Z gap+bytes=1 lines=1",
            "2026-12-10T03:00:02.500Z gap+",
            "+ after gap",
        ),
        (
            "2026-12-10T03:00:02.500Z éut x",
            "2026-12-10T03:00:02.500Z éut ",
            "a marker outside ASCII",
        ),
        (
            "2026-12-10T03:00:02.500Z outé",
            "2026-12-10T03:00:02.500Z outé",
            "a separator outside ASCII",
        ),
        ("pero-log 1", "pero-log 1", "a header"),
        ("pero-log 1 gap=45", "pero-log 1 gap=45", "a header"),
        (
            forty.as_str(),
            twenty_nine.as_str(),
            "29 characters, not 29 bytes",
        ),
    ];
    assert_eq!(table.len(), 31);

    for (line, start, why) in table {
        // The table against itself: `start` is the first 29 characters of the line.
        assert_eq!(start, line.chars().take(29).collect::<String>(), "{why}");
        assert!(start.chars().count() <= 29, "{why}");

        assert_eq!(
            decode(line),
            Err(LogDecodeError::Prefix {
                start: start.to_string()
            }),
            "{why}: {line:?}"
        );
    }
}

#[test]
fn case_25_decode_checks_in_the_order_of_the_specification() {
    let mut long = vec![b'z'; 16414];
    long[5] = b'\n';
    long[9] = 0xff;
    assert_eq!(
        LogEntry::decode(&long),
        Err(LogDecodeError::TooLong { len: 16414 })
    );

    assert_eq!(
        LogEntry::decode(b"\xff\n"),
        Err(LogDecodeError::LineFeed { index: 1 })
    );
    assert_eq!(
        LogEntry::decode(b"zz\xff"),
        Err(LogDecodeError::NotUtf8 { valid_up_to: 2 })
    );
    assert_eq!(
        LogEntry::decode(b"2026-12-10T03:00:02.500Z gap \xff"),
        Err(LogDecodeError::NotUtf8 { valid_up_to: 29 })
    );
    assert_eq!(
        decode("2026-12-10T03:00:02.500Z gup bytes=x"),
        Err(LogDecodeError::Prefix {
            start: "2026-12-10T03:00:02.500Z gup ".to_string()
        })
    );
}

#[test]
fn case_26_decode_reads_a_note_with_its_two_numbers() {
    let table: [(&str, u64, u64); 5] = [
        ("bytes=86 lines=2", 86, 2),
        ("bytes=1 lines=1", 1, 1),
        ("bytes=1048576 lines=20000", 1_048_576, 20_000),
        (
            "bytes=10 lines=10000000000000000000",
            10,
            10_000_000_000_000_000_000,
        ),
        (
            "bytes=18446744073709551615 lines=18446744073709551615",
            u64::MAX,
            u64::MAX,
        ),
    ];
    for (text, bytes, lines) in table {
        assert_eq!(
            decode(&format!("{N}{text}")),
            Ok(gap("2026-12-10T03:07:40Z", bytes, lines)),
            "{text:?}"
        );
    }
}

#[test]
fn case_27_a_malformed_note_is_rejected_with_its_first_64_characters() {
    let texts = [
        "",
        "bytes=0 lines=1",
        "bytes=1 lines=0",
        "bytes=0 lines=0",
        "bytes=01 lines=1",
        "bytes=1 lines=01",
        "bytes=+1 lines=1",
        "bytes=-1 lines=1",
        "bytes=1.0 lines=1",
        "bytes=1  lines=1",
        "bytes=1 lines=1 ",
        " bytes=1 lines=1",
        "bytes=1 lines=1\r",
        "bytes=1,lines=1",
        "bytes=1\tlines=1",
        "lines=1 bytes=1",
        "bytes=1",
        "bytes=1 lines=",
        "bytes= lines=1",
        "bytes=1 lines=1 lines=1",
        "Bytes=1 lines=1",
        "bytes=1 lines=1x",
        "bytes=x lines=1",
        "bytes=18446744073709551616 lines=1",
        "bytes=1 lines=18446744073709551616",
        "bytes=\u{ff11} lines=1",
        "5000 bytes in 100 lines",
    ];
    assert_eq!(texts.len(), 27);

    for text in texts {
        assert_eq!(
            decode(&format!("{N}{text}")),
            Err(LogDecodeError::Gap {
                text: text.to_string()
            }),
            "{text:?}"
        );
    }

    assert_eq!(
        decode(&format!("{N}{}", repeat("z", 100))),
        Err(LogDecodeError::Gap {
            text: repeat("z", 64)
        })
    );
    assert_eq!(
        decode(&format!("{N}{}", repeat("é", 100))),
        Err(LogDecodeError::Gap {
            text: repeat("é", 64)
        })
    );
}

#[test]
fn case_28_a_decode_error_prints_its_text() {
    assert_eq!(
        LogDecodeError::TooLong { len: 16414 }.to_string(),
        "a log line has 16414 bytes, more than the 16413 of the longest entry"
    );
    assert_eq!(
        LogDecodeError::LineFeed { index: 33 }.to_string(),
        "a log line holds a line feed at byte 33"
    );
    assert_eq!(
        LogDecodeError::NotUtf8 { valid_up_to: 31 }.to_string(),
        "a log line is not valid UTF-8 from byte 31 on"
    );

    let error = decode("2026-12-10T03:00:02Z out hello there").unwrap_err();
    assert_eq!(
        error.to_string(),
        "a log line starts with \"2026-12-10T03:00:02Z out hell\", which is not a timestamp with milliseconds, a space, one of out, err and gap, and a space or a plus sign"
    );

    let error = decode(&format!("{N}bytes=0 lines=1")).unwrap_err();
    assert_eq!(
        error.to_string(),
        "the gap note \"bytes=0 lines=1\" is malformed: expected the form bytes=1048576 lines=20000, with both numbers at least 1"
    );
}
