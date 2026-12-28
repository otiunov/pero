//! Cases 29 to 34: the header of a log file (specification, H1 to H6).

use std::error::Error;

use pero_contracts::FormatVersionError;
use pero_contracts::step_log::{LogHeader, LogHeaderError, LogPosition, MAX_HEADER_LEN};

use crate::support::{example_files, pos, repeat};

/// The header that names this position of the note.
fn header(gap_at: Option<LogPosition>) -> LogHeader {
    LogHeader { gap_at }
}

/// What `encode` appends to an empty `Vec`.
fn encoded(header: LogHeader) -> Vec<u8> {
    let mut out = Vec::new();
    header.encode(&mut out);
    out
}

#[test]
fn case_29_encode_writes_the_header_line() {
    assert_eq!(LogHeader::default(), LogHeader { gap_at: None });

    assert_eq!(encoded(LogHeader::default()), b"pero-log 1\n");
    assert_eq!(encoded(header(Some(pos(45)))), b"pero-log 1 gap=45\n");
    assert_eq!(encoded(header(Some(pos(0)))), b"pero-log 1 gap=0\n");

    let longest = encoded(header(Some(pos(u64::MAX))));
    assert_eq!(longest, b"pero-log 1 gap=18446744073709551615\n");
    assert_eq!(longest.len(), MAX_HEADER_LEN);

    let mut kept = b"kept".to_vec();
    header(Some(pos(45))).encode(&mut kept);
    assert_eq!(kept, b"keptpero-log 1 gap=45\n");
}

#[test]
fn case_30_decode_reads_the_header_and_its_length() {
    let table: [(&[u8], Option<LogPosition>, usize); 4] = [
        (b"pero-log 1\n", None, 11),
        (b"pero-log 1 gap=45\n", Some(pos(45)), 18),
        (b"pero-log 1 gap=0\n", Some(pos(0)), 17),
        (
            b"pero-log 1 gap=18446744073709551615\n",
            Some(pos(u64::MAX)),
            36,
        ),
    ];
    for (start, gap_at, len) in table {
        assert_eq!(
            LogHeader::decode(start),
            Ok((header(gap_at), len)),
            "{:?}",
            String::from_utf8_lossy(start)
        );
    }

    for file in example_files() {
        let expected = Ok((header(file.gap_at.map(pos)), file.header_len));
        assert_eq!(LogHeader::decode(file.bytes), expected, "{}", file.name);
        assert_eq!(
            LogHeader::decode(&file.bytes[..MAX_HEADER_LEN]),
            expected,
            "the first bytes of {}",
            file.name
        );
    }

    // Nothing after the first line feed is looked at.
    assert_eq!(
        LogHeader::decode(b"pero-log 1\n\xff\xfe not a log line \n\n"),
        Ok((header(None), 11))
    );
    assert_eq!(
        LogHeader::decode(b"pero-log 1\npero-log 2\n"),
        Ok((header(None), 11))
    );

    let positions = [
        None,
        Some(pos(0)),
        Some(pos(7)),
        Some(pos(26_214_400)),
        Some(pos(u64::MAX)),
    ];
    for gap_at in positions {
        let bytes = encoded(header(gap_at));
        assert_eq!(
            LogHeader::decode(&bytes),
            Ok((header(gap_at), bytes.len())),
            "{gap_at:?}"
        );
    }
}

#[test]
fn case_31_a_newer_format_is_unsupported_whatever_follows_the_version() {
    let table: [(&[u8], u32); 6] = [
        (b"pero-log 2\n", 2),
        (b"pero-log 2 gap=45\n", 2),
        (b"pero-log 2 anything at all", 2),
        (b"pero-log 3 \xff\xff", 3),
        (b"pero-log 10\n", 10),
        (b"pero-log 4294967295\n", 4_294_967_295),
    ];
    for (start, found) in table {
        assert_eq!(
            LogHeader::decode(start),
            Err(LogHeaderError::Unsupported {
                source: FormatVersionError::Unsupported { found, newest: 1 }
            }),
            "{:?}",
            String::from_utf8_lossy(start)
        );
    }
}

#[test]
fn case_32_everything_that_is_not_a_header_is_malformed() {
    let inputs: [&[u8]; 33] = [
        b"",
        b"\n",
        b"pero-log",
        b"pero-log ",
        b"pero-log \n",
        b"pero-log 1",
        b"pero-log 2",
        b"pero-log 1 ",
        b"pero-log 1 \n",
        b"pero-log 1 gap=\n",
        b"pero-log 1 gap=45",
        b"pero-log 1 gap=01\n",
        b"pero-log 1 gap=45 \n",
        b"pero-log 1 gap=-1\n",
        b"pero-log 1 gap=18446744073709551616\n",
        b"pero-log 1 cut=45\n",
        b"pero-log 1  gap=45\n",
        b"pero-log 1 gap=45 gap=45\n",
        b"pero-log 1 GAP=45\n",
        b"pero-log 0\n",
        b"pero-log 01\n",
        b"pero-log 4294967296\n",
        b"pero-log -1\n",
        b"pero-log +1\n",
        b"pero-log one\n",
        b"Pero-log 1\n",
        b"pero-log  1\n",
        b"pero-log1\n",
        b"pero-log 1\r\n",
        b" pero-log 1\n",
        b"\xef\xbb\xbfpero-log 1\n",
        b"pero-log 1x\n",
        b"2026-12-10T03:00:02.500Z out fetching page 1\n",
    ];
    for input in inputs {
        let result = LogHeader::decode(input);
        assert!(
            matches!(result, Err(LogHeaderError::Malformed { .. })),
            "{:?} gave {result:?}",
            String::from_utf8_lossy(input)
        );
    }
}

#[test]
fn case_33_a_malformed_header_is_reported_with_its_first_line_cut_to_36_bytes() {
    let hundred = repeat("a", 100);
    let thirty_six = repeat("a", 36);
    let table: [(&[u8], &str); 7] = [
        (b"", ""),
        (b"hello world\nmore", "hello world"),
        (b"pero-log 1 gap=01\nrest", "pero-log 1 gap=01"),
        (b"pero-log 1", "pero-log 1"),
        (hundred.as_bytes(), thirty_six.as_str()),
        (
            b"2026-12-10T03:00:02.500Z out fetching page 1\n",
            "2026-12-10T03:00:02.500Z out fetchin",
        ),
        (b"\nx", ""),
    ];
    for (input, start) in table {
        assert_eq!(
            LogHeader::decode(input),
            Err(LogHeaderError::Malformed {
                start: start.to_string()
            }),
            "{:?}",
            String::from_utf8_lossy(input)
        );
    }
}

#[test]
fn case_34_a_header_error_prints_its_text_and_names_its_source() {
    let unsupported = LogHeader::decode(b"pero-log 2\n").unwrap_err();
    assert_eq!(
        unsupported.to_string(),
        "the step log has a format that this version of Pero does not read"
    );
    let Some(source) = unsupported.source() else {
        panic!("an unsupported format must name its source");
    };
    assert_eq!(
        source.to_string(),
        "format version 2 is newer than this version of Pero reads (up to 1)"
    );

    let malformed = LogHeader::decode(b"hello world\nmore").unwrap_err();
    assert_eq!(
        malformed.to_string(),
        "a step log starts with \"hello world\", which is not a header such as pero-log 1 or pero-log 1 gap=45"
    );
    assert!(malformed.source().is_none());
}
