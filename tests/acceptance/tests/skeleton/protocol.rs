//! Cases 20 to 28: the protocol on the socket (specification, T2 to T6, E1, E3, E4, E6 to E8;
//! 013, statements S1 to S6 and B6, for `run_start`).
//!
//! Start of every case: `hello` and `bad` written, with the daemon.

use pero_acceptance::{Daemon, Sandbox, http_request, t0};
use pero_contracts::api::{
    ErrorCode, MAX_REQUEST_BYTES, RunResponse, RunStartRequest, decode_request, decode_response,
    encode_error, route,
};
use pero_contracts::state::{Actor, RunStatus, Trigger};

use crate::support::{REQ, code_of, data, error_of, me, post, run_id_of, sandbox_with};

/// The start of every case of this module.
fn started() -> (Sandbox, Daemon) {
    let sb = sandbox_with(&["hello", "bad"]);
    let daemon = sb.start_daemon();
    (sb, daemon)
}

/// `count` spaces followed by `REQ`: a request that reads as `REQ` does.
fn padded(count: usize) -> Vec<u8> {
    let mut body = vec![b' '; count];
    body.extend_from_slice(REQ);
    body
}

/// Case 20, which case 42 runs too: `run_start` is answered with the run, and the run was
/// recorded before the answer came.
pub fn run_start_is_answered_and_recorded(sb: &Sandbox) {
    let a = post(sb, REQ);
    // At once: what the data root holds when the answer has come.
    let s = sb.state();

    assert_eq!(a.status, 200, "{}", String::from_utf8_lossy(&a.body));
    assert_eq!(a.header("content-type"), Some("application/json"));
    let r = decode_response::<RunStartRequest>(200, &a.body).unwrap();
    assert_eq!(r.run.space.as_str(), "demo");
    assert_eq!(r.run.workflow.as_str(), "hello");
    assert!(
        matches!(r.run.status, RunStatus::Queued | RunStatus::Running),
        "{:?}",
        r.run.status
    );
    assert_eq!(r.run.started_at, t0());
    assert!(!r.run.cancel_requested);
    assert_eq!(r.run.trigger, Trigger::Manual);
    assert_eq!(r.run.started_by, Actor::User { name: me() });
    assert_eq!(r.run.workflow_version, 1);
    assert!(s.run(&r.run.run_id).is_some(), "{s:?}");

    sb.wait_finished(&r.run.run_id);
}

#[test]
fn case_20_run_start_is_answered_with_the_run_and_the_run_is_recorded_first() {
    let (sb, _daemon) = started();

    run_start_is_answered_and_recorded(&sb);
}

#[test]
fn case_21_another_method_is_answered_405_with_the_allow_header() {
    let (sb, _daemon) = started();
    let before = data(&sb);

    for method in ["GET", "PUT"] {
        let a = http_request(sb.socket(), method, "/v1/run_start", &[], b"");

        assert_eq!(a.status, 405, "{method}");
        assert_eq!(a.header("allow"), Some("POST"), "{method}");
        assert_eq!(
            a.header("content-type"),
            Some("application/json"),
            "{method}"
        );
        let expected = encode_error(&route(method, "/v1/run_start").unwrap_err()).1;
        assert_eq!(a.body, expected, "{method}");
    }

    assert_eq!(data(&sb), before);
}

#[test]
fn case_22_a_target_that_is_no_command_is_answered_404() {
    let (sb, _daemon) = started();
    let before = data(&sb);
    let requests = [
        ("POST", "/v1/nope"),
        ("POST", "/v1/run_start/"),
        ("POST", "/v1/run_start?x=1"),
        ("POST", "/v1/"),
        ("POST", "/"),
        ("GET", "/v1/nope"),
    ];

    for (method, target) in requests {
        // The one `GET` of the case has no body.
        let body = if method == "POST" { REQ } else { b"" };

        let a = http_request(sb.socket(), method, target, &[], body);

        let error = route(method, target).unwrap_err();
        assert_eq!(error.code, ErrorCode::UnknownCommand, "{method} {target}");
        assert_eq!(a.status, 404, "{method} {target}");
        assert_eq!(a.body, encode_error(&error).1, "{method} {target}");
    }

    assert_eq!(data(&sb), before);
}

#[test]
fn case_23_a_body_that_is_no_request_is_answered_400_with_the_error_of_the_contracts() {
    let (sb, _daemon) = started();
    let before = data(&sb);
    let bodies: [&[u8]; 6] = [
        br#"{"space":"#,
        b"",
        b"[]",
        br#"{"space":"demo"}"#,
        br#"{"space":"demo","workflow":"hello","extra":1}"#,
        br#"{"space":"Demo","workflow":"hello"}"#,
    ];

    for body in bodies {
        let shown = String::from_utf8_lossy(body);

        let a = post(&sb, body);

        let error = decode_request::<RunStartRequest>(body).unwrap_err();
        assert_eq!(a.status, 400, "{shown}");
        assert_eq!(a.body, encode_error(&error).1, "{shown}");
    }

    assert_eq!(data(&sb), before);
}

#[test]
fn case_24_a_body_of_one_byte_more_than_the_limit_is_too_large_and_the_limit_itself_is_not() {
    let (sb, _daemon) = started();
    let before = data(&sb);
    let big = padded(1_048_542);
    let full = padded(1_048_541);
    assert_eq!(big.len(), MAX_REQUEST_BYTES + 1);
    assert_eq!(full.len(), MAX_REQUEST_BYTES);

    let first = post(&sb, &big);

    assert_eq!(first.status, 413);
    assert_eq!(code_of(&first), ErrorCode::TooLarge);
    assert_eq!(data(&sb), before);

    let second = post(&sb, &full);

    assert_eq!(second.status, 200);
    let response = serde_json::from_slice::<RunResponse>(&second.body).unwrap();
    sb.wait_finished(&response.run.run_id);
}

#[test]
fn case_25_a_space_that_does_not_exist_is_answered_404() {
    let (sb, _daemon) = started();
    let before = data(&sb);

    let a = post(&sb, br#"{"space":"nope","workflow":"hello"}"#);

    assert_eq!(a.status, 404);
    let error = error_of(&a).error;
    assert_eq!(error.code, ErrorCode::NotFound);
    assert!(error.message.contains("nope"), "{error:?}");
    assert_eq!(data(&sb), before);
}

#[test]
fn case_26_a_workflow_that_is_missing_or_not_valid_is_answered_404() {
    let (sb, _daemon) = started();
    let before = data(&sb);
    let bodies: [&[u8]; 2] = [
        br#"{"space":"demo","workflow":"missing"}"#,
        br#"{"space":"demo","workflow":"bad"}"#,
    ];

    for body in bodies {
        let shown = String::from_utf8_lossy(body);

        let a = post(&sb, body);

        assert_eq!(a.status, 404, "{shown}");
        assert_eq!(code_of(&a), ErrorCode::NotFound, "{shown}");
    }

    assert_eq!(data(&sb), before);
}

#[test]
fn case_27_a_parameter_that_the_workflow_does_not_have_is_answered_422() {
    let (sb, _daemon) = started();
    let before = data(&sb);

    let a = post(
        &sb,
        br#"{"space":"demo","workflow":"hello","params":{"region":"eu"}}"#,
    );

    assert_eq!(a.status, 422);
    assert_eq!(code_of(&a), ErrorCode::Invalid);
    assert_eq!(data(&sb), before);
}

#[test]
fn case_28_the_content_type_of_a_request_is_not_looked_at() {
    let (sb, _daemon) = started();

    let a = http_request(
        sb.socket(),
        "POST",
        "/v1/run_start",
        &[("Content-Type", "text/plain")],
        REQ,
    );

    assert_eq!(a.status, 200, "{}", String::from_utf8_lossy(&a.body));
    sb.wait_finished(&run_id_of(&a));
}
