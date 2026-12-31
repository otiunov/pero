//! Cases 3 to 8: writing an attempt and a step state (specification, W1 to W4).

use pero_contracts::FormatVersion;
use pero_contracts::state::{StateFile, StepState, WriteError};

use crate::examples::{a0, a1, a2, e3, y1, y2};
use crate::values::{A0, A1, A2, E3, LOG_STOP_IN_Y1, MEMBER_WITH_COMMA, Y1, Y1_LINE, Y2_LINE};

/// What `to_json` gives for a value that carries the format this build writes, as text.
#[track_caller]
fn file_of(value: &StepState) -> String {
    match value.to_json() {
        Ok(bytes) => String::from_utf8(bytes).unwrap(),
        Err(error) => panic!("the step state was not written: {error:?}"),
    }
}

#[test]
fn case_03_a_step_state_without_the_member_is_written_as_before() {
    assert_eq!(E3.len(), 709, "the text of E3 of the specification");

    let text = file_of(&e3());
    assert_eq!(text, E3);
    assert_eq!(text.len(), 709);
    assert!(!text.contains("log_stop"), "{text}");
}

#[test]
fn case_04_the_member_is_written_last_in_an_attempt_with_a_process() {
    let line_a0 = serde_json::to_string(&a0()).unwrap();
    let line_a1 = serde_json::to_string(&a1()).unwrap();
    assert_eq!(line_a0, A0);
    assert_eq!(line_a1, A1);

    assert!(
        line_a1.ends_with(r#""},"log_stop":"write_failed"}"#),
        "{line_a1}"
    );
    assert_eq!(line_a1.matches(MEMBER_WITH_COMMA).count(), 1, "{line_a1}");
    assert_eq!(line_a1.replacen(MEMBER_WITH_COMMA, "", 1), line_a0);
}

#[test]
fn case_05_the_member_is_written_last_in_an_attempt_without_a_process() {
    let line = serde_json::to_string(&a2()).unwrap();
    assert_eq!(line, A2);
    assert!(
        line.ends_with(r#""exit_code":0,"log_stop":"write_failed"}"#),
        "{line}"
    );
}

#[test]
fn case_06_a_step_state_with_the_member_is_written_as_the_text_of_y1() {
    assert_eq!(Y1.len(), 743, "the text of Y1 of the specification");

    let text = file_of(&y1());
    assert_eq!(text, Y1);
    assert_eq!(text.len(), 743);

    // The text of Y1 is the text of E3 with a comma after the closing brace of `process`
    // and one more line.
    let end_in_e3 = "8412345\"\n      }\n    }";
    let end_in_y1 = format!("8412345\"\n      }},\n      {LOG_STOP_IN_Y1}\n    }}");
    assert_eq!(
        end_in_y1,
        "8412345\"\n      },\n      \"log_stop\": \"write_failed\"\n    }"
    );
    assert_eq!(E3.matches(end_in_e3).count(), 1);
    assert_eq!(text, E3.replacen(end_in_e3, &end_in_y1, 1));
}

#[test]
fn case_07_the_one_line_form_of_y1_and_of_y2() {
    assert_eq!(serde_json::to_string(&y1()).unwrap(), Y1_LINE);
    assert_eq!(serde_json::to_string(&y2()).unwrap(), Y2_LINE);
}

#[test]
fn case_08_a_step_state_of_another_format_is_not_written() {
    let value = StepState {
        format: FormatVersion::new(2).unwrap(),
        ..y1()
    };
    let result = value.to_json();
    assert!(
        matches!(
            result,
            Err(WriteError::WrongFormat {
                kind: "step state",
                found: 2,
                expected: 1
            })
        ),
        "{result:?}"
    );
}
