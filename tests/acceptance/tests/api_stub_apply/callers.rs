//! Cases 1 and 2: the way of a request to the three commands, before a command looks at
//! anything of its own (specification, GE2 and GE3; 5.5, the first five rows).
//!
//! The three refusals of a caller are the texts of `pero_access` (140), which the cases of 140
//! and of 154 hold whole, so case 1 compares each answer whole. Case 2 compares each answer
//! with the error that `decode_request` returns for the same body in the test.

use pero_contracts::api::{
    ApiError, Command, ErrorCode, MAX_REQUEST_BYTES, WorkflowApplyRequest, WorkflowCheckRequest,
    WorkflowDeleteRequest, decode_request, encode_error,
};

use crate::support::{
    ALICE, BOB, CAROL, DAVE, ERIN, NOBODY, Started, UID_ZERO, assert_is, base, file_body, low,
    named_body, no_space, no_user, shorten, start,
};
use crate::values::YM2;

/// The request of case 1 for this command, with `S` as its space.
fn request_of(name: &str, space_name: &str) -> String {
    match name {
        "workflow_check" | "workflow_apply" => file_body(space_name, YM2, None, None),
        "workflow_delete" => named_body(space_name, "adhoc-report"),
        _ => panic!("{name} is none of the three commands"),
    }
}

#[test]
fn case_01_the_caller_the_space_and_the_level_come_before_the_command() {
    let started = start(base());

    for name in ["workflow_check", "workflow_apply", "workflow_delete"] {
        // The seed has no user with the user id of the caller.
        for uid in [NOBODY, UID_ZERO] {
            assert_is(
                &format!("{name} by the user id {uid}"),
                &started.call(uid, name, &request_of(name, "sandbox")),
                &no_user(uid),
            );
        }

        // The caller has no level in the space, or the seed has no such space: the same answer.
        // `alice` is a member of the parent of `sandbox`, which gives her nothing there.
        for (uid, space_name) in [
            (DAVE, "sandbox"),
            (ALICE, "sandbox"),
            (ALICE, "system"),
            (DAVE, "team"),
            (CAROL, "nowhere"),
        ] {
            assert_is(
                &format!("{name} by the user id {uid} in {space_name}"),
                &started.call(uid, name, &request_of(name, space_name)),
                &no_space(space_name),
            );
        }

        // A reader. `team` is folder-managed, and the level is looked at before AP1 and DL1.
        assert_is(
            &format!("{name} by erin, a reader of sandbox"),
            &started.call(ERIN, name, &request_of(name, "sandbox")),
            &low(name, "sandbox", "reader"),
        );
        assert_is(
            &format!("{name} by bob, a reader of team"),
            &started.call(BOB, name, &request_of(name, "team")),
            &low(name, "team", "reader"),
        );
    }

    started.assert_unchanged();
}

/// The error with which `decode_request` refuses this body as a request of `C`.
#[track_caller]
fn refused<C: Command>(body: &str) -> ApiError {
    match decode_request::<C>(body.as_bytes()) {
        Ok(_) => panic!(
            "the body {:?} reads as a request of {}",
            shorten(body),
            C::NAME
        ),
        Err(error) => error,
    }
}

/// As `bob` and as a user id that no seed has, the answer to this body is the error of
/// `decode_request`, which has this code and this status: the request is read before the
/// caller is looked at.
#[track_caller]
fn assert_refused<C: Command>(started: &Started, body: &str, code: ErrorCode, status: u16) {
    let error = refused::<C>(body);
    assert_eq!(
        error.code,
        code,
        "{} with the body {:?}: {error}",
        C::NAME,
        shorten(body)
    );
    let expected = encode_error(&error);
    assert_eq!(expected.0, status, "{}", C::NAME);
    for uid in [BOB, NOBODY] {
        assert_is(
            &format!(
                "{} with the body {:?} by the user id {uid}",
                C::NAME,
                shorten(body)
            ),
            &started.call(uid, C::NAME, body),
            &expected,
        );
    }
}

#[test]
fn case_02_a_body_that_is_no_request_is_refused_whoever_calls() {
    let started = start(base());

    // `""` is no body.
    for body in [
        "[]",
        "",
        r#"{"space":"sandbox"}"#,
        r#"{"space":"sandbox","yaml":7}"#,
        r#"{"space":"sandbox","yaml":"x","base_version":1}"#,
        r#"{"space":"sandbox","yaml":"x","probes":false}"#,
        r#"{"space":"sandbox","yaml":"x","source_root":"reports"}"#,
        r#"{"space":"sandbox","yaml":"x","source_root":""}"#,
    ] {
        assert_refused::<WorkflowCheckRequest>(&started, body, ErrorCode::BadRequest, 400);
    }
    for body in [
        "[]",
        "",
        r#"{"space":"sandbox"}"#,
        r#"{"space":"sandbox","yaml":"x","workflow":"adhoc-report"}"#,
        r#"{"space":"sandbox","yaml":"x","draft":true}"#,
        r#"{"space":"sandbox","yaml":"x","source_root":"./reports"}"#,
        r#"{"space":"sandbox","yaml":"x","base_version":-1}"#,
        r#"{"space":"sandbox","yaml":"x","base_version":4294967296}"#,
    ] {
        assert_refused::<WorkflowApplyRequest>(&started, body, ErrorCode::BadRequest, 400);
    }
    for body in [
        "[]",
        "",
        r#"{"space":"sandbox"}"#,
        r#"{"space":"sandbox","workflow":"Adhoc Report"}"#,
        r#"{"space":"sandbox","workflow":"adhoc-report","base_version":3}"#,
    ] {
        assert_refused::<WorkflowDeleteRequest>(&started, body, ErrorCode::BadRequest, 400);
    }

    // A body of `MAX_REQUEST_BYTES + 1` letters. In the test process only: on a socket the
    // connection answers such a body, with another message (150, Q4).
    let large = "a".repeat(MAX_REQUEST_BYTES + 1);
    assert_refused::<WorkflowCheckRequest>(&started, &large, ErrorCode::TooLarge, 413);
    assert_refused::<WorkflowApplyRequest>(&started, &large, ErrorCode::TooLarge, 413);
    assert_refused::<WorkflowDeleteRequest>(&started, &large, ErrorCode::TooLarge, 413);

    started.assert_unchanged();
}
