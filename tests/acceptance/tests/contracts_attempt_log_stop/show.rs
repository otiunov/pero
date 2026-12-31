//! Cases 28 to 32: the answer of `run_show` (specification, V2, V3, S2 and S4).

use pero_contracts::api::{
    ResponseError, RunDetail, RunShowRequest, STATUS_OK, decode_response, encode_response,
};
use pero_contracts::state::LogStopCause;
use serde_json::Value;

use crate::support::{
    assert_validates, command_of, json as document, replaced, schema_of, schemas_of, validator_of,
};
use crate::values::{D1, MEMBER, MEMBER_WITH_COMMA, RUN_COMMANDS};

/// D0: D1 without the text `,"log_stop":"write_failed"`, 743 bytes.
fn d0() -> String {
    let text = replaced(D1, MEMBER_WITH_COMMA, "");
    assert_eq!(text.len(), 743, "D0 of the specification");
    text
}

/// D1 with `null` for the member.
fn d1_with_null() -> String {
    replaced(D1, MEMBER, r#""log_stop":null"#)
}

/// D1 with `"capped"` for the member.
fn d1_with_capped() -> String {
    replaced(D1, MEMBER, r#""log_stop":"capped""#)
}

/// D1 with the member renamed to `log_stopped`.
fn d1_renamed() -> String {
    replaced(D1, MEMBER, r#""log_stopped":"write_failed""#)
}

/// The answer that a client reads from a body with the status 200.
#[track_caller]
fn decoded(what: &str, body: &str) -> RunDetail {
    match decode_response::<RunShowRequest>(STATUS_OK, body.as_bytes()) {
        Ok(detail) => detail,
        Err(error) => panic!("{what} was not read as an answer of run_show: {error:?}"),
    }
}

/// A client answers `ResponseError::Malformed { command: "run_show", status: 200, .. }`.
#[track_caller]
fn assert_malformed(what: &str, body: &str) {
    let result = decode_response::<RunShowRequest>(STATUS_OK, body.as_bytes());
    assert!(
        matches!(
            result,
            Err(ResponseError::Malformed {
                command: "run_show",
                status: 200,
                ..
            })
        ),
        "{what}: {result:?}"
    );
}

#[test]
fn case_28_a_client_reads_the_member_and_writes_it_back() {
    assert_eq!(D1.len(), 769, "D1 of the specification");

    let detail = decoded("D1", D1);
    assert_eq!(detail.steps.len(), 1);
    assert_eq!(detail.steps[0].attempts.len(), 1);
    assert_eq!(
        detail.steps[0].attempts[0].log_stop,
        Some(LogStopCause::WriteFailed)
    );

    let (status, body) = encode_response::<RunShowRequest>(&Ok(detail));
    assert_eq!(status, 200);
    assert_eq!(String::from_utf8(body).unwrap(), D1);
}

#[test]
fn case_29_a_client_reads_an_answer_without_the_member_and_refuses_another_value() {
    // D0 reads, with no member, as the value of D1 with `log_stop` set to `None`.
    let from_d0 = decoded("D0", &d0());
    assert_eq!(from_d0.steps[0].attempts[0].log_stop, None);
    let mut expected = decoded("D1", D1);
    expected.steps[0].attempts[0].log_stop = None;
    assert_eq!(from_d0, expected);

    // `null` reads as the value of D0.
    assert_eq!(decoded("D1 with null", &d1_with_null()), from_d0);

    // Another value, and a near name.
    assert_malformed("D1 with capped", &d1_with_capped());
    assert_malformed("D1 with the member renamed", &d1_renamed());
}

#[test]
fn case_30_the_answer_schema_of_run_show_is_the_schema_of_the_answer() {
    let (request, response) = schemas_of(command_of("run_show"));
    assert_eq!(response, schema_of::<RunDetail>());

    let validator = validator_of(&response);
    let valid: [(String, Value); 3] = [
        ("D1".to_string(), document(D1)),
        ("D0".to_string(), document(&d0())),
        ("D1 with null".to_string(), document(&d1_with_null())),
    ];
    let not_valid: [(String, Value); 2] = [
        ("D1 with capped".to_string(), document(&d1_with_capped())),
        (
            "D1 with the member renamed".to_string(),
            document(&d1_renamed()),
        ),
    ];
    assert_validates(&validator, &valid, &not_valid);

    let request_text = request.to_string();
    assert!(!request_text.contains("log_stop"), "{request_text}");
}

#[test]
fn case_31_of_the_run_commands_only_the_answer_of_run_show_names_the_member() {
    assert_eq!(RUN_COMMANDS.len(), 7);

    for name in RUN_COMMANDS {
        let (request, response) = schemas_of(command_of(name));
        let (request_text, response_text) = (request.to_string(), response.to_string());
        assert!(
            !request_text.contains("log_stop"),
            "the request schema of {name} names the member: {request_text}"
        );
        assert_eq!(
            response_text.contains("log_stop"),
            name == "run_show",
            "the answer schema of {name}: {response_text}"
        );
    }
}

/// This case examines the text D1 of the specification and no code: no fault of the code
/// fails it (design review 1, finding 4). That an answer which the code writes is D1 is held
/// by the cases 28, 36 and 37.
#[test]
fn case_32_the_member_is_the_last_of_its_attempt_in_d1() {
    assert_eq!(D1.matches("log_stop").count(), 1);
    assert!(D1.ends_with(r#""exit_code":0,"log_stop":"write_failed"}]}]}"#));
}
