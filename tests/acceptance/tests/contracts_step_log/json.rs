//! Cases 45 to 49: entries in JSON (specification, J1 to J5).

use pero_contracts::step_log::{LogEncodeError, LogEntry, LogGap, LogLine, LogStream};
use serde_json::Value;

use crate::support::{C1, C2, C3, e1, e5, e6, g3, g3_note, gap, line, members, repeat};

fn write(entry: &LogEntry) -> String {
    serde_json::to_string(entry).unwrap()
}

fn read(json: &str) -> LogEntry {
    match serde_json::from_str::<LogEntry>(json) {
        Ok(entry) => entry,
        Err(error) => panic!("{json} was not read as an entry: {error}"),
    }
}

fn value(json: &str) -> Value {
    match serde_json::from_str::<Value>(json) {
        Ok(value) => value,
        Err(error) => panic!("{json} is not JSON: {error}"),
    }
}

/// “`example` with `member` set to …”: the text of the example read as a `Value`, with the
/// member set to the value that `json` writes, written again.
fn with(example: &str, member: &str, json: &str) -> String {
    let mut document = value(example);
    let Some(object) = document.as_object_mut() else {
        panic!("{example} is not an object");
    };
    object.insert(member.to_string(), value(json));
    serde_json::to_string(&document).unwrap()
}

/// “`example` without `member`”.
fn without(example: &str, member: &str) -> String {
    let mut document = value(example);
    let Some(object) = document.as_object_mut() else {
        panic!("{example} is not an object");
    };
    assert!(
        object.remove(member).is_some(),
        "{example} has no member {member}"
    );
    serde_json::to_string(&document).unwrap()
}

/// “In the text”: `example` with the one occurrence of `from` replaced by `to`.
fn replaced(example: &str, from: &str, to: &str) -> String {
    assert_eq!(example.matches(from).count(), 1, "{from} in {example}");
    example.replace(from, to)
}

#[test]
fn case_45_an_entry_is_written_with_kind_first_and_reads_back() {
    let table = [
        (e1(), C1),
        (e5(), C2),
        (g3(), C3),
        (
            line(
                "2026-12-10T03:00:05Z",
                LogStream::Err,
                false,
                "a\"b\\c\td\0é",
            ),
            r#"{"kind":"line","at":"2026-12-10T03:00:05.000Z","stream":"err","continued":false,"text":"a\"b\\c\td\u0000é"}"#,
        ),
        (
            gap("2026-12-10T03:00:05Z", u64::MAX, u64::MAX),
            r#"{"kind":"gap","at":"2026-12-10T03:00:05.000Z","bytes":18446744073709551615,"lines":18446744073709551615}"#,
        ),
    ];
    for (entry, json) in table {
        let written = write(&entry);
        assert_eq!(written, json);
        assert_eq!(read(&written), entry);
    }

    assert_eq!(read(C1), e1());
    assert_eq!(read(C2), e5());
    assert_eq!(read(C3), g3());
}

#[test]
fn case_46_reading_accepts_any_order_white_space_and_a_time_without_fraction() {
    let tokens = [
        "{",
        r#""text""#,
        ":",
        r#""fetching page 1""#,
        ",",
        r#""continued""#,
        ":",
        "false",
        ",",
        r#""kind""#,
        ":",
        r#""line""#,
        ",",
        r#""stream""#,
        ":",
        r#""out""#,
        ",",
        r#""at""#,
        ":",
        r#""2026-12-10T03:00:02.500Z""#,
        "}",
    ];
    assert_eq!(read(&tokens.join(" \n ")), e1());

    assert_eq!(
        read(r#"{"lines":2,"bytes":86,"at":"2026-12-10T03:00:05.100Z","kind":"gap"}"#),
        g3()
    );

    assert_eq!(
        read(
            r#"{"kind":"line","at":"2026-12-10T03:00:05Z","stream":"err","continued":false,"text":""}"#
        ),
        e6()
    );
}

#[test]
fn case_47_reading_rejects_what_is_missing_unknown_or_of_the_wrong_type() {
    // The way the texts below are made changes nothing by itself: a `Value` writes the
    // members in another order, and the examples still read.
    assert_eq!(read(&with(C1, "kind", r#""line""#)), e1());
    assert_eq!(read(&with(C3, "kind", r#""gap""#)), g3());

    let texts = [
        // C1 without a member.
        without(C1, "kind"),
        without(C1, "at"),
        without(C1, "stream"),
        without(C1, "continued"),
        without(C1, "text"),
        // C3 without a member.
        without(C3, "kind"),
        without(C3, "at"),
        without(C3, "bytes"),
        without(C3, "lines"),
        // C1 with a member set.
        with(C1, "kind", r#""Line""#),
        with(C1, "kind", r#""note""#),
        with(C1, "kind", r#""out""#),
        with(C1, "kind", "1"),
        with(C1, "kind", "null"),
        with(C1, "at", r#""2026-12-10T03:00:02+00:00""#),
        with(C1, "at", "1"),
        with(C1, "at", "null"),
        with(C1, "stream", r#""Out""#),
        with(C1, "stream", r#""gap""#),
        with(C1, "stream", "null"),
        with(C1, "continued", r#""false""#),
        with(C1, "continued", "0"),
        with(C1, "continued", "null"),
        with(C1, "text", "5"),
        with(C1, "text", "null"),
        with(C1, "text", r#"["a"]"#),
        with(C1, "extra", "1"),
        with(C1, "bytes", "86"),
        with(C1, "lines", "2"),
        with(C1, "position", r#""0""#),
        // C3 with a member set.
        with(C3, "bytes", "-1"),
        with(C3, "bytes", "1.5"),
        with(C3, "bytes", r#""86""#),
        with(C3, "bytes", "null"),
        with(C3, "lines", "-1"),
        with(C3, "lines", "2.5"),
        with(C3, "lines", r#""2""#),
        with(C3, "lines", "null"),
        with(C3, "extra", "1"),
        with(C3, "text", r#""x""#),
        with(C3, "stream", r#""out""#),
        with(C3, "continued", "false"),
        with(C3, "at", r#""yesterday""#),
        // Changed in the text, because a `Value` cannot hold it.
        replaced(C3, r#""bytes":86"#, r#""bytes":18446744073709551616"#),
        replaced(C3, r#""bytes":86"#, r#""bytes":86.0"#),
        replaced(C1, r#""kind":"line""#, r#""kind":"line","kind":"line""#),
        replaced(
            C1,
            r#""continued":false"#,
            r#""continued":false,"continued":false"#,
        ),
        // Something else in place of the entry.
        r#""line""#.to_string(),
        r#""gap""#.to_string(),
        "5".to_string(),
        "true".to_string(),
        "null".to_string(),
        "[]".to_string(),
        "{}".to_string(),
    ];
    assert_eq!(texts.len(), 54);

    for json in &texts {
        // Every text is JSON; it is the entry that is not valid.
        value(json);
        let result = serde_json::from_str::<LogEntry>(json);
        assert!(result.is_err(), "{json} was read as {result:?}");
    }
}

#[test]
fn case_48_json_applies_none_of_the_checks_of_encode() {
    // In this text `\n` is the escape of JSON.
    let entry = read(
        r#"{"kind":"line","at":"2026-12-10T03:00:05Z","stream":"out","continued":false,"text":"a\nb"}"#,
    );
    assert_eq!(
        entry,
        line("2026-12-10T03:00:05Z", LogStream::Out, false, "a\nb")
    );
    assert_eq!(
        write(&entry),
        r#"{"kind":"line","at":"2026-12-10T03:00:05.000Z","stream":"out","continued":false,"text":"a\nb"}"#
    );
    let mut out = Vec::new();
    assert_eq!(
        entry.encode(&mut out),
        Err(LogEncodeError::LineFeed { index: 1 })
    );

    let long = line(
        "2026-12-10T03:00:05Z",
        LogStream::Out,
        false,
        &repeat("a", 20000),
    );
    let entry = read(&write(&long));
    assert!(entry == long, "a line of 20000 bytes did not read back");
    let mut out = Vec::new();
    assert_eq!(
        entry.encode(&mut out),
        Err(LogEncodeError::TextTooLong { len: 20000 })
    );

    let entry = read(r#"{"kind":"gap","at":"2026-12-10T03:00:05Z","bytes":0,"lines":0}"#);
    assert_eq!(entry, gap("2026-12-10T03:00:05Z", 0, 0));
    let mut out = Vec::new();
    assert_eq!(
        entry.encode(&mut out),
        Err(LogEncodeError::EmptyGap { bytes: 0, lines: 0 })
    );
}

#[test]
fn case_49_a_line_and_a_note_on_their_own_have_no_kind() {
    let entry = e1();
    let log_line = members(&entry);
    let written = serde_json::to_string(log_line).unwrap();
    assert_eq!(
        written,
        r#"{"at":"2026-12-10T03:00:02.500Z","stream":"out","continued":false,"text":"fetching page 1"}"#
    );
    assert_eq!(
        &serde_json::from_str::<LogLine>(&written).unwrap(),
        log_line
    );

    let log_gap = g3_note();
    let written = serde_json::to_string(&log_gap).unwrap();
    assert_eq!(
        written,
        r#"{"at":"2026-12-10T03:00:05.100Z","bytes":86,"lines":2}"#
    );
    assert_eq!(serde_json::from_str::<LogGap>(&written).unwrap(), log_gap);

    // A member `kind` is unknown to both, and no member may be missing.
    assert!(serde_json::from_str::<LogLine>(C1).is_err());
    assert!(serde_json::from_str::<LogGap>(C3).is_err());
    assert!(
        serde_json::from_str::<LogGap>(r#"{"at":"2026-12-10T03:00:05.100Z","bytes":86}"#).is_err()
    );
    assert!(
        serde_json::from_str::<LogLine>(
            r#"{"at":"2026-12-10T03:00:02.500Z","stream":"out","text":"x"}"#
        )
        .is_err()
    );
}
