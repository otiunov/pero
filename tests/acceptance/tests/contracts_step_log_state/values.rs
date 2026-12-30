//! Cases 4 and 5: the text of the cause (specification, V1 and V2).

use pero_contracts::state::LogStopCause;

use crate::support::rejected;

#[test]
fn case_04_write_failed_is_written_and_read_as_its_text() {
    let cause = LogStopCause::WriteFailed;

    let written = serde_json::to_string(&cause).unwrap();
    assert_eq!(written, r#""write_failed""#);
    assert_eq!(cause.as_str(), "write_failed");
    assert_eq!(cause.to_string(), "write_failed");
    assert_eq!(format!("{cause}"), "write_failed");

    let back: LogStopCause = serde_json::from_str(&written).unwrap();
    assert!(
        back == LogStopCause::WriteFailed,
        "{written} read as {back:?}"
    );
}

#[test]
fn case_05_the_cause_reads_from_exactly_its_text() {
    let inputs = [
        // Another case.
        r#""Write_failed""#,
        r#""WRITE_FAILED""#,
        r#""WriteFailed""#,
        // Another spelling.
        r#""write failed""#,
        r#""write-failed""#,
        r#""writefailed""#,
        // A space after and before the text.
        r#""write_failed ""#,
        r#"" write_failed""#,
        // The texts of `StopCause`, an unknown text and the empty string.
        r#""timeout""#,
        r#""requested""#,
        r#""capped""#,
        r#""""#,
        // No string.
        "5",
        "0",
        "1.5",
        "true",
        "false",
        "null",
        r#"["write_failed"]"#,
        "[]",
    ];
    assert_eq!(inputs.len(), 20);

    for input in inputs {
        rejected::<LogStopCause>(input);
    }
}
