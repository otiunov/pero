//! Cases 10 to 17: reading a step result (specification, R1 to R7 and F1).

use pero_contracts::FormatVersionError;
use pero_contracts::state::{LogStopCause, StateFile, StepResult};
use serde_json::{Value, json};

use crate::examples::{
    C10, C11, C12, E4, LOG_STOP_IN_X1, NEAR_NAMES, X1, X1_LINE, X1_OPPOSITE, X2, X2_INDENTED, c10,
    c11, c12, e4, not_a_log_stop, x1, x2,
};
use crate::support::{bytes, invalid, read, replaced, unsupported, with, without};

#[test]
fn case_10_a_step_result_without_the_member_reads_as_before() {
    let inputs: [(&str, Vec<u8>, StepResult); 6] = [
        ("E4", E4.as_bytes().to_vec(), e4()),
        ("C10", C10.as_bytes().to_vec(), c10()),
        ("C11", C11.as_bytes().to_vec(), c11()),
        ("C12", C12.as_bytes().to_vec(), c12()),
        ("X1 without log_stop", bytes(&without(X1, "log_stop")), e4()),
        (
            "X2 without log_stop",
            bytes(&without(X2, "log_stop")),
            c10(),
        ),
    ];

    for (name, input, expected) in inputs {
        let value = read(&input);
        assert_eq!(value, expected, "{name}");
        assert_eq!(value.log_stop, None, "{name}");
    }
}

#[test]
fn case_11_null_reads_as_no_member() {
    let from_x1 = read(&bytes(&with(X1, "log_stop", Value::Null)));
    assert_eq!(from_x1, e4());
    assert_eq!(from_x1.log_stop, None);

    let from_x2 = read(&bytes(&with(X2, "log_stop", Value::Null)));
    assert_eq!(from_x2, c10());
    assert_eq!(from_x2.log_stop, None);
}

#[test]
fn case_12_the_member_reads_wherever_it_stands() {
    let with_carriage_returns = X1.replace('\n', "\r\n");
    assert_eq!(with_carriage_returns.matches("\r\n").count(), 14);

    let inputs: [(&str, &str, StepResult); 6] = [
        ("the text of X1", X1, x1()),
        ("X1 on one line", X1_LINE, x1()),
        ("the text of X2", X2, x2()),
        ("X2 indented", X2_INDENTED, x2()),
        ("X1 in the opposite order", X1_OPPOSITE, x1()),
        (
            "X1 with carriage returns",
            with_carriage_returns.as_str(),
            x1(),
        ),
    ];

    for (name, input, expected) in inputs {
        let value = read(input.as_bytes());
        assert_eq!(value, expected, "{name}");
        assert_eq!(value.log_stop, Some(LogStopCause::WriteFailed), "{name}");
    }
}

#[test]
fn case_13_another_value_of_the_member_is_invalid() {
    let values = not_a_log_stop();
    assert_eq!(values.len(), 16);

    for value in values {
        let input = bytes(&with(X1, "log_stop", value.clone()));
        let error = invalid(&input);
        assert!(
            std::error::Error::source(&error).is_some(),
            "the error for log_stop set to {value} has no source: {error:?}"
        );
    }
}

#[test]
fn case_14_the_member_twice_is_invalid() {
    let twice = replaced(
        X1,
        LOG_STOP_IN_X1,
        r#""log_stop": "write_failed", "log_stop": "write_failed""#,
    );
    assert_eq!(twice.matches("\"log_stop\"").count(), 2);
    invalid(twice.as_bytes());

    let null_first = replaced(
        X1,
        LOG_STOP_IN_X1,
        r#""log_stop": null, "log_stop": "write_failed""#,
    );
    assert_eq!(null_first.matches("\"log_stop\"").count(), 2);
    invalid(null_first.as_bytes());
}

#[test]
fn case_15_the_format_is_checked_before_the_member() {
    assert_eq!(
        unsupported(&bytes(&with(X1, "format", json!(2)))),
        FormatVersionError::Unsupported {
            found: 2,
            newest: 1
        }
    );
    assert_eq!(
        unsupported(&bytes(&with(X1, "format", json!(4_294_967_295_u32)))),
        FormatVersionError::Unsupported {
            found: 4_294_967_295,
            newest: 1
        }
    );
    assert_eq!(
        unsupported(br#"{"format":2,"log_stop":5}"#),
        FormatVersionError::Unsupported {
            found: 2,
            newest: 1
        }
    );

    invalid(&bytes(&with(X1, "format", json!(0))));
}

#[test]
fn case_16_a_member_with_a_near_name_is_invalid() {
    assert_eq!(
        NEAR_NAMES,
        ["log", "log_stopped", "logStop", "log_stop_cause"]
    );

    // The four inputs of the case: X1, which has `log_stop`, with the new member.
    for name in NEAR_NAMES {
        invalid(&bytes(&with(X1, name, json!("write_failed"))));
    }

    // The same members in E4, which has no `log_stop`. In X1 a near name that was read as
    // another name of the member would be refused as the member twice, and the four inputs
    // above would not show it. Statement R6 holds for a document without the member too.
    for name in NEAR_NAMES {
        invalid(&bytes(&with(E4, name, json!("write_failed"))));
    }
}

#[test]
fn case_17_reading_returns_for_cut_and_for_deep_input() {
    // The text of X1 has 289 bytes with its line feed (specification, section 13).
    assert_eq!(X1.len(), 289);
    let whole = match X1.strip_suffix('\n') {
        Some(whole) => whole.as_bytes(),
        None => panic!("the text of X1 has no final line feed"),
    };

    // Every prefix that is shorter than the text without its final line feed.
    let mut errors = 0;
    for length in 0..whole.len() {
        assert!(
            StepResult::from_json(&whole[..length]).is_err(),
            "a step result was read from the first {length} bytes of X1"
        );
        errors += 1;
    }
    assert_eq!(errors, 288);

    // A value of `log_stop` that is nested 100 000 levels deep.
    let deep = format!(
        r#""log_stop": {}{}"#,
        "[".repeat(100_000),
        "]".repeat(100_000)
    );
    let nested = replaced(X1, LOG_STOP_IN_X1, &deep);
    assert_eq!(nested.len(), X1.len() - "\"write_failed\"".len() + 200_000);
    invalid(nested.as_bytes());
}
