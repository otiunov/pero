//! Cases 3 and 4: the stream of a line (specification, S1 and S2).

use pero_contracts::step_log::LogStream;

#[test]
fn case_03_a_stream_has_one_text_everywhere() {
    for (stream, text) in [(LogStream::Out, "out"), (LogStream::Err, "err")] {
        assert_eq!(stream.as_str(), text);
        assert_eq!(stream.to_string(), text);

        let json = format!("\"{text}\"");
        assert_eq!(serde_json::to_string(&stream).unwrap(), json);
        assert_eq!(serde_json::from_str::<LogStream>(&json).unwrap(), stream);
    }
}

#[test]
fn case_04_json_reads_only_the_two_texts() {
    let rejected = [
        r#""Out""#,
        r#""OUT""#,
        r#""stdout""#,
        r#""output""#,
        r#""error""#,
        r#""gap""#,
        r#""""#,
        "0",
        "true",
        "null",
        r#"["out"]"#,
    ];
    for json in rejected {
        assert!(
            serde_json::from_str::<LogStream>(json).is_err(),
            "{json} must not be read as a stream"
        );
    }
}
