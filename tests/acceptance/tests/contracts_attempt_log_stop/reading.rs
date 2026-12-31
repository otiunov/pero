//! Cases 9 to 22: reading an attempt and a step state (specification, R1 to R10).

use pero_contracts::FormatVersionError;
use pero_contracts::state::{Attempt, LogStopCause, StateFile, StepState};
use serde_json::{Value, json};

use crate::examples::{a1, a2, e3, not_a_log_stop, y1, y2};
use crate::support::{
    KIND, bytes, in_attempt, invalid, invalid_step_state, json as document, out_of_attempt, read,
    replaced, unsupported, with,
};
use crate::values::{A1, A1R, A2, E3, LOG_STOP_IN_Y1, NEAR_NAMES, RUN, Y1, Y1_LINE, Y2_LINE};

#[test]
fn case_09_a_step_state_from_before_the_member_reads_as_before() {
    let value = read(E3.as_bytes());
    assert_eq!(value, e3());
    assert_eq!(value.attempts[0].log_stop, None);
}

#[test]
fn case_10_a_step_state_without_the_member_reads_with_none() {
    let input = bytes(&out_of_attempt(Y1, "log_stop"));
    assert_eq!(read(&input), e3());
}

#[test]
fn case_11_null_reads_as_no_member() {
    let input = bytes(&in_attempt(Y1, "log_stop", Value::Null));
    assert_eq!(read(&input), e3());
}

#[test]
fn case_12_the_member_reads_in_every_layout_of_the_text() {
    let with_carriage_returns = Y1.replace('\n', "\r\n");
    assert_eq!(
        with_carriage_returns.matches("\r\n").count(),
        Y1.matches('\n').count()
    );
    assert_eq!(
        with_carriage_returns.len(),
        Y1.len() + Y1.matches('\n').count()
    );

    let inputs: [(&str, &str, StepState); 4] = [
        ("the text of Y1", Y1, y1()),
        ("the line of Y1", Y1_LINE, y1()),
        ("the line of Y2", Y2_LINE, y2()),
        (
            "the text of Y1 with carriage returns",
            with_carriage_returns.as_str(),
            y1(),
        ),
    ];
    for (name, input, expected) in inputs {
        assert_eq!(read(input.as_bytes()), expected, "{name}");
    }
}

#[test]
fn case_13_the_member_reads_wherever_it_stands_in_its_attempt() {
    let value: Attempt = match serde_json::from_str(A1R) {
        Ok(value) => value,
        Err(error) => panic!("A1R was not read: {error}"),
    };
    assert_eq!(value, a1());
}

#[test]
fn case_14_another_value_of_the_member_is_an_error() {
    let values = not_a_log_stop();
    assert_eq!(values.len(), 16);

    for value in values {
        // In a step state.
        let input = bytes(&in_attempt(Y1, "log_stop", value.clone()));
        let error = invalid_step_state(&input);
        assert!(
            std::error::Error::source(&error).is_some(),
            "the error for log_stop set to {value} has no source: {error:?}"
        );

        // In the attempt alone.
        let attempt = with(document(A1), "log_stop", value.clone());
        if let Ok(read) = serde_json::from_value::<Attempt>(attempt) {
            panic!("an attempt with log_stop set to {value} was read as {read:?}");
        }
    }
}

#[test]
fn case_15_the_member_twice_is_invalid() {
    let twice = replaced(
        Y1,
        LOG_STOP_IN_Y1,
        r#""log_stop": "write_failed", "log_stop": "write_failed""#,
    );
    assert_eq!(twice.matches("log_stop").count(), 2);
    invalid(twice.as_bytes());

    let null_first = replaced(
        Y1,
        LOG_STOP_IN_Y1,
        r#""log_stop": null, "log_stop": "write_failed""#,
    );
    assert_eq!(null_first.matches("log_stop").count(), 2);
    invalid(null_first.as_bytes());
}

#[test]
fn case_16_a_member_with_a_near_name_is_invalid() {
    assert_eq!(
        NEAR_NAMES,
        ["log", "log_stopped", "logStop", "log_stop_cause"]
    );

    let mut inputs = 0;
    for name in NEAR_NAMES {
        // Y1, whose attempt has `log_stop`, with the member.
        invalid_step_state(&bytes(&in_attempt(Y1, name, json!("write_failed"))));
        // E3, whose attempt has no `log_stop`, with the member: a near name that was read as
        // another name of the member would be refused in Y1 as the member twice.
        invalid_step_state(&bytes(&in_attempt(E3, name, json!("write_failed"))));
        inputs += 2;
    }
    assert_eq!(inputs, 8);
}

#[test]
fn case_17_the_member_beside_attempts_is_invalid() {
    let moved = with(document(Y1), "log_stop", json!("write_failed"));
    assert_eq!(moved["log_stop"], "write_failed");
    assert_eq!(moved["attempts"][0]["log_stop"], "write_failed");
    invalid(&bytes(&moved));
}

#[test]
fn case_18_the_format_is_read_before_the_member() {
    // (a) Y1 with `format` set to 2.
    assert_eq!(
        unsupported(&bytes(&with(document(Y1), "format", json!(2)))),
        (
            KIND,
            FormatVersionError::Unsupported {
                found: 2,
                newest: 1
            }
        )
    );

    // (b) A newer format, whatever the member holds.
    unsupported(br#"{"format":2,"attempts":[{"log_stop":5}]}"#);

    // (c) Y1 with `format` set to 0.
    invalid(&bytes(&with(document(Y1), "format", json!(0))));
}

#[test]
fn case_19_reading_returns_for_every_cut_text() {
    assert_eq!(Y1.len(), 743, "the text of Y1 of the specification");
    let whole = match Y1.strip_suffix('\n') {
        Some(whole) => whole.as_bytes(),
        None => panic!("the text of Y1 has no final line feed"),
    };
    assert_eq!(whole.len(), 742);

    // Every length from 0 to 741: a prefix that is shorter than the text without its final
    // line feed.
    let mut errors = 0;
    for length in 0..whole.len() {
        assert!(
            StepState::from_json(&whole[..length]).is_err(),
            "a step state was read from the first {length} bytes of Y1"
        );
        errors += 1;
    }
    assert_eq!(errors, 742);

    // The first 742 bytes: the text without its final line feed.
    assert_eq!(read(whole), y1());
}

#[test]
fn case_20_reading_returns_for_a_deep_value_of_the_member() {
    let deep = format!(
        r#""log_stop": {}{}"#,
        "[".repeat(100_000),
        "]".repeat(100_000)
    );
    let nested = replaced(Y1, LOG_STOP_IN_Y1, &deep);
    assert_eq!(nested.len(), Y1.len() - "\"write_failed\"".len() + 200_000);
    invalid(nested.as_bytes());
}

#[test]
fn case_21_round_trips_both_ways() {
    // A value, written and read.
    for (name, value) in [("Y1", y1()), ("Y2", y2()), ("E3", e3())] {
        let written = match value.to_json() {
            Ok(written) => written,
            Err(error) => panic!("{name} was not written: {error:?}"),
        };
        assert_eq!(read(&written), value, "{name}");
    }

    // The text, read and written.
    let written = match read(Y1.as_bytes()).to_json() {
        Ok(written) => written,
        Err(error) => panic!("what was read from the text of Y1 was not written: {error:?}"),
    };
    assert_eq!(String::from_utf8(written).unwrap(), Y1);

    // The lines, read and written with `serde_json`.
    for (name, line, expected) in [("A1", A1, a1()), ("A2", A2, a2())] {
        let value: Attempt = match serde_json::from_str(line) {
            Ok(value) => value,
            Err(error) => panic!("the line of {name} was not read: {error}"),
        };
        assert_eq!(value, expected, "{name}");
        assert_eq!(serde_json::to_string(&value).unwrap(), line, "{name}");
    }
    for (name, line, expected) in [("Y1", Y1_LINE, y1()), ("Y2", Y2_LINE, y2())] {
        let value: StepState = match serde_json::from_str(line) {
            Ok(value) => value,
            Err(error) => panic!("the line of {name} was not read: {error}"),
        };
        assert_eq!(value, expected, "{name}");
        assert_eq!(serde_json::to_string(&value).unwrap(), line, "{name}");
    }
}

#[test]
fn case_22_the_type_checks_no_rule_across_members() {
    let value: Attempt = match serde_json::from_str(RUN) {
        Ok(value) => value,
        Err(error) => panic!("RUN was not read: {error}"),
    };
    assert_eq!(value.ended_at, None);
    assert_eq!(value.log_stop, Some(LogStopCause::WriteFailed));
    assert_eq!(serde_json::to_string(&value).unwrap(), RUN);
}
