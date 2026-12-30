//! Cases 6 to 9: writing a step result (specification, W1 to W3 and F1).

use pero_contracts::state::{StateFile, StepResult, WriteError};
use serde_json::Value;

use crate::examples::{C10, C11, C12, E4, X1, X1_LINE, X2, X2_INDENTED, c10, c11, c12, e4, x1, x2};
use crate::support::{read, version};

/// The output of `to_json` as text.
fn written(name: &str, value: &StepResult) -> String {
    let bytes = match value.to_json() {
        Ok(bytes) => bytes,
        Err(error) => panic!("{name} was not written: {error:?}"),
    };
    match String::from_utf8(bytes) {
        Ok(text) => text,
        Err(error) => panic!("{name} is not written as UTF-8: {error}"),
    }
}

/// The output of `serde_json::to_string`.
fn on_one_line(name: &str, value: &StepResult) -> String {
    match serde_json::to_string(value) {
        Ok(text) => text,
        Err(error) => panic!("{name} was not written: {error}"),
    }
}

#[test]
fn case_06_a_step_result_without_the_member_is_written_as_before() {
    let outputs = [
        ("to_json of E4", written("E4", &e4())),
        ("to_string of C10", on_one_line("C10", &c10())),
        ("to_string of C11", on_one_line("C11", &c11())),
        ("to_string of C12", on_one_line("C12", &c12())),
        ("to_json of C10", written("C10", &c10())),
        ("to_json of C11", written("C11", &c11())),
        ("to_json of C12", written("C12", &c12())),
    ];

    assert_eq!(outputs[0].1, E4, "E4");
    assert_eq!(outputs[1].1, C10, "C10");
    assert_eq!(outputs[2].1, C11, "C11");
    assert_eq!(outputs[3].1, C12, "C12");

    assert_eq!(outputs.len(), 7);
    for (name, output) in &outputs {
        assert!(
            !output.contains("log_stop"),
            "{name} names log_stop: {output}"
        );
    }
}

#[test]
fn case_07_a_step_result_with_the_member_is_written_with_it_last() {
    assert_eq!(written("X1", &x1()), X1, "to_json of X1");
    assert_eq!(on_one_line("X1", &x1()), X1_LINE, "to_string of X1");

    assert_eq!(written("X2", &x2()), X2_INDENTED, "to_json of X2");
    assert_eq!(on_one_line("X2", &x2()), X2, "to_string of X2");
}

#[test]
fn case_08_writing_with_the_member_keeps_the_rules_of_the_state_files() {
    for (name, value) in [("X1", x1()), ("X2", x2())] {
        let bytes = value.to_json().unwrap();

        // What was written reads back as the value.
        assert_eq!(read(&bytes), value, "{name}");

        // The JSON value of `to_json` is that of `serde_json::to_value`.
        let from_bytes: Value = serde_json::from_slice(&bytes).unwrap();
        let from_value = serde_json::to_value(&value).unwrap();
        assert_eq!(from_bytes, from_value, "{name}");
    }

    // Equal values give equal bytes.
    let first = x1();
    let second = x1();
    let third = second.clone();
    let bytes = first.to_json().unwrap();
    assert_eq!(second.to_json().unwrap(), bytes);
    assert_eq!(third.to_json().unwrap(), bytes);

    // The layout of `to_json`.
    let text = String::from_utf8(bytes).unwrap();
    assert!(text.starts_with("{\n  \"format\": 1,\n"), "{text}");
    assert!(
        text.ends_with("\n  \"log_stop\": \"write_failed\"\n}\n"),
        "{text}"
    );
    assert!(!text.ends_with("\n\n"), "{text}");
    assert!(!text.contains('\r'), "{text}");
    assert!(!text.contains('\t'), "{text}");
}

#[test]
fn case_09_a_step_result_of_another_format_is_not_written() {
    for (name, mut value) in [("X1", x1()), ("E4", e4())] {
        value.format = version(2);

        let result = value.to_json();
        assert!(
            matches!(
                result,
                Err(WriteError::WrongFormat {
                    kind: "step result",
                    found: 2,
                    expected: 1,
                })
            ),
            "{name} with format 2: {result:?}"
        );
    }
}
