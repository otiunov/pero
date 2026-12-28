//! Cases 20 to 30: reading a request (specification, R1 to R8, and G1 for `decode_request`).

use std::fmt::Debug;

use pero_contracts::api::{
    ApiError, Command, ErrorCode, MAX_REQUEST_BYTES, RunListRequest, RunLogRequest,
    RunRerunRequest, RunShowRequest, RunStartRequest, decode_request,
};
use pero_contracts::state::StepKey;
use pero_contracts::step_log::LogPosition;
use pero_contracts::workflow::ParamName;
use pero_contracts::{RunId, SpaceName};
use serde_json::json;

use crate::support::{
    EX3, EX4, EX5, EX6, EX7_FULL, EX9_FULL, EX9_PLAIN, Plain, Probe, accepted, bad_request, decode,
    ex3, ex4, ex5, ex6_show, ex7_full, ex9_full, fails_with, prefix, set, without,
};

/// The message of a body that is not a JSON object (statement R4).
fn not_an_object(name: &str) -> String {
    format!("the request of {name} is not valid: expected a JSON object")
}

/// The message of a `RunListRequest` with a workflow and without a space (statement Q6).
const WORKFLOW_NEEDS_SPACE: &str =
    "the request of run_list is not valid: the member workflow needs the member space";

#[test]
fn case_20_a_body_of_more_than_the_limit_is_too_large() {
    let body = vec![b' '; 1_048_577];
    assert_eq!(body.len(), MAX_REQUEST_BYTES + 1);

    let error = fails_with(
        decode_request::<RunStartRequest>(&body),
        ErrorCode::TooLarge,
    );
    assert_eq!(error.status(), 413);
    assert_eq!(
        error.message,
        "the request of run_start has 1048577 bytes, more than the 1048576 that a request may have"
    );

    let error = fails_with(decode_request::<RunListRequest>(&body), ErrorCode::TooLarge);
    assert_eq!(error.status(), 413);
    assert_eq!(
        error.message,
        "the request of run_list has 1048577 bytes, more than the 1048576 that a request may have"
    );
}

#[test]
fn case_21_a_body_of_exactly_the_limit_is_read() {
    let mut body = vec![b' '; 1_048_574];
    body.extend_from_slice(b"{}");
    assert_eq!(body.len(), 1_048_576);
    assert_eq!(body.len(), MAX_REQUEST_BYTES);

    assert_eq!(
        decode_request::<RunListRequest>(&body),
        Ok(RunListRequest::default())
    );
}

#[test]
fn case_22_an_empty_body_is_read_as_an_empty_object() {
    assert_eq!(
        decode_request::<RunListRequest>(b""),
        Ok(RunListRequest::default())
    );

    let message = bad_request::<RunStartRequest>(b"");
    assert!(message.starts_with(&prefix("run_start")), "{message}");
    assert!(message.contains("space"), "{message}");

    assert_eq!(decode_request::<Plain>(b""), Ok(Plain {}));
}

#[test]
fn case_23_a_body_that_is_not_an_object_is_a_bad_request() {
    let bodies: [&[u8]; 9] = [
        b"[]",
        br#"["team","portal-export"]"#,
        b"null",
        br#""x""#,
        b"5",
        b"true",
        b" ",
        b" \t\r\n",
        b"\xEF\xBB\xBF{}",
    ];
    for body in bodies {
        let error = fails_with(
            decode_request::<RunListRequest>(body),
            ErrorCode::BadRequest,
        );
        assert_eq!(error.status(), 400);
        assert_eq!(error.message, not_an_object("run_list"), "{body:?}");

        let error = fails_with(
            decode_request::<RunStartRequest>(body),
            ErrorCode::BadRequest,
        );
        assert_eq!(error.status(), 400);
        assert_eq!(error.message, not_an_object("run_start"), "{body:?}");
    }
}

/// The message that statement R5 gives for a body that `serde_json` refuses: the request
/// prefix followed by the text of the error of `serde_json::from_slice::<C>`.
fn serde_message<C: Command + Debug>(body: &[u8]) -> String {
    match serde_json::from_slice::<C>(body) {
        Ok(request) => panic!("serde_json read the body as {request:?}"),
        Err(error) => format!("{}{error}", prefix(C::NAME)),
    }
}

#[test]
fn case_24_what_serde_json_refuses_is_a_bad_request_with_its_text() {
    let mut not_utf8 = br#"{"space":""#.to_vec();
    not_utf8.push(0xFF);
    not_utf8.extend_from_slice(br#"","workflow":"w"}"#);

    let with_colour = set(EX4, "colour", json!(1));
    let without_workflow = without(EX4, "workflow");
    let with_team = set(EX4, "space", json!("Team"));

    let bodies: Vec<Vec<u8>> = vec![
        br#"{"space":"#.to_vec(),
        format!("{EX4} x").into_bytes(),
        with_colour.clone().into_bytes(),
        without_workflow.clone().into_bytes(),
        br#"{"space":"team","space":"team","workflow":"portal-export"}"#.to_vec(),
        set(EX4, "space", json!(5)).into_bytes(),
        with_team.clone().into_bytes(),
        not_utf8,
    ];
    for body in &bodies {
        let message = bad_request::<RunStartRequest>(body);
        assert_eq!(message, serde_message::<RunStartRequest>(body));
        assert!(message.starts_with("the request of run_start is not valid: "));
        assert!(message.chars().count() < 512, "{message}");
    }

    let message = bad_request::<RunStartRequest>(&with_colour);
    assert!(message.contains("colour"), "{message}");

    let message = bad_request::<RunStartRequest>(&without_workflow);
    assert!(message.contains("workflow"), "{message}");

    let name_error = SpaceName::new("Team").unwrap_err().to_string();
    let message = bad_request::<RunStartRequest>(&with_team);
    assert!(message.contains(&name_error), "{message}");
}

#[test]
fn case_25_a_value_that_its_type_refuses_is_named_with_the_text_of_the_typed_error() {
    let run_id_error = "2026-12-10T03:00:02Z"
        .parse::<RunId>()
        .unwrap_err()
        .to_string();
    let message = bad_request::<RunShowRequest>(set(EX6, "run_id", json!("2026-12-10T03:00:02Z")));
    assert!(message.contains(&run_id_error), "{message}");

    let step_key_error = "fetch.0".parse::<StepKey>().unwrap_err().to_string();
    let message = bad_request::<RunLogRequest>(set(EX9_PLAIN, "step", json!("fetch.0")));
    assert!(message.contains(&step_key_error), "{message}");

    let position_error = "01".parse::<LogPosition>().unwrap_err().to_string();
    let message = bad_request::<RunLogRequest>(set(EX9_FULL, "after", json!("01")));
    assert!(message.contains(&position_error), "{message}");

    let param_error = ParamName::new("A").unwrap_err().to_string();
    let message = bad_request::<RunStartRequest>(set(EX3, "params", json!({"A": 1})));
    assert!(message.contains(&param_error), "{message}");
}

#[test]
fn case_26_the_error_of_validate_is_returned_unchanged() {
    assert_eq!(
        decode_request::<Probe>(br#"{"n":7}"#),
        Err(ApiError {
            code: ErrorCode::BadRequest,
            message: "seven".to_string(),
        })
    );

    assert_eq!(
        decode_request::<Probe>(br#"{"n":8}"#),
        Ok(Probe { space: None, n: 8 })
    );
}

#[test]
fn case_27_the_checks_are_made_in_order_and_the_first_failure_is_returned() {
    // The length comes first: the body is not JSON either.
    let too_long = vec![b'x'; 1_048_577];
    let error = fails_with(
        decode_request::<RunListRequest>(&too_long),
        ErrorCode::TooLarge,
    );
    assert_eq!(error.status(), 413);

    // Then the object: what the list holds would fail `validate`.
    let error = fails_with(
        decode::<RunListRequest>(r#"[{"workflow":"w"}]"#),
        ErrorCode::BadRequest,
    );
    assert_eq!(error.message, not_an_object("run_list"));

    // A body that reads is checked by `validate`.
    let error = fails_with(
        decode::<RunListRequest>(r#"{"workflow":"w"}"#),
        ErrorCode::BadRequest,
    );
    assert_eq!(error.message, WORKFLOW_NEEDS_SPACE);

    // Reading comes before `validate`.
    let message = bad_request::<RunListRequest>(r#"{"workflow":"w","colour":1}"#);
    assert!(message.contains("colour"), "{message}");
    assert!(!message.contains("needs the member"), "{message}");
}

#[test]
fn case_28_reading_accepts_what_is_valid_and_not_canonical() {
    assert_eq!(
        decode::<RunStartRequest>(
            "{ \"workflow\" : \"portal-export\" ,\n\t\"params\" : { } , \"space\" : \"team\" }"
        ),
        Ok(ex4())
    );

    assert_eq!(
        decode::<RunListRequest>("\t\r\n {} "),
        Ok(RunListRequest::default())
    );

    assert_eq!(
        decode::<RunShowRequest>(
            r#"{"run_id":"2026-12-10T03-00-02Z_k7f2","workflow":"portal-export","space":"team"}"#
        ),
        Ok(ex6_show())
    );
}

#[test]
fn case_29_no_message_of_decode_request_has_more_than_512_characters() {
    let bodies = [
        format!(r#"{{"limit":"{}"}}"#, "a".repeat(10_000)),
        format!(r#"{{"space":"{}"}}"#, "A".repeat(10_000)),
        format!(r#"{{"{}":1}}"#, "k".repeat(10_000)),
    ];
    for body in &bodies {
        let message = bad_request::<RunListRequest>(body);
        assert_eq!(message.chars().count(), 512, "{}", &body[..20]);
        assert!(message.starts_with(&prefix("run_list")), "{message}");
    }
}

/// `decode_request::<C>` of the body returns, with `Ok` or with the code `BadRequest`. True
/// for `Ok`.
fn is_read<C: Command + Debug>(body: &[u8]) -> bool {
    match decode_request::<C>(body) {
        Ok(_) => true,
        Err(error) => {
            assert_eq!(error.code, ErrorCode::BadRequest, "{error:?}");
            assert_eq!(error.status(), 400, "{error:?}");
            false
        }
    }
}

/// Every beginning of the text and every copy with one byte replaced is read or refused as
/// a bad request, and nothing panics (case 30).
fn survives_damage<C: Command + Debug + PartialEq>(text: &str, whole: &C, empty_is_read: bool) {
    let bytes = text.as_bytes();

    for length in 0..=bytes.len() {
        let read = is_read::<C>(&bytes[..length]);
        if length == 0 {
            assert_eq!(read, empty_is_read, "the beginning of length 0 of {text}");
        }
        if length == bytes.len() {
            assert!(read, "the whole text {text}");
        }
    }
    assert_eq!(accepted::<C>(bytes), *whole);

    let replacements = [b'{', b'"', b'\\', b'0', b',', 0x00, 0xFF];
    let mut calls = 0_usize;
    for index in 0..bytes.len() {
        for replacement in replacements {
            let mut copy = bytes.to_vec();
            copy[index] = replacement;
            let _ = is_read::<C>(&copy);
            calls += 1;
        }
    }
    assert_eq!(calls, bytes.len() * 7);
}

#[test]
fn case_30_decode_request_never_panics_on_a_damaged_body() {
    survives_damage::<RunStartRequest>(EX3, &ex3(), false);
    survives_damage::<RunRerunRequest>(EX5, &ex5(), false);
    survives_damage::<RunListRequest>(EX7_FULL, &ex7_full(), true);
    survives_damage::<RunLogRequest>(EX9_FULL, &ex9_full(), false);

    let deep = format!(r#"{{"limit":{}"#, "[".repeat(200_000));
    let _ = bad_request::<RunListRequest>(&deep);
}
