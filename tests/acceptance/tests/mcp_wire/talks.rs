//! Cases 9 to 12: conversations (specification, MW3, MO1, MO3, MO5, MD1, MD6 and ME1).
//!
//! The cases 9 and 10 run against the stub engine, in the two eras of the protocol. What the
//! bridge passes on is compared with what the same server answers to the same request of the
//! test itself (`On::direct`): no text of the stub is a literal here. Case 9 reads who
//! accepted a version and through what, which 016 defines: the daemon sees the user of the
//! `pero mcp` process. The cases 11 and 12 run against a `Canned`, which records every
//! request.

use pero_contracts::api::{ErrorCode, WorkflowApplyRequest, decode_response};
use pero_contracts::state::{AcceptedThrough, Actor};
use serde_json::{Value, json};

use crate::mcp_support::{
    Canned, ONE, On, REFUSED, ack, assert_same, bad, call, call_with, canned, discovered, good,
    listed, listed_modern, m, mcall_with, mreq, note, note_with, refused, req, res, stub,
};
use crate::support::{HELLO, base, body_of, ghost, init, initialized_result, mcp, short, text_of};

/// The start of the cases 9 and 10: the stub of `BASE`, and the bodies of `d1`, the answer to
/// `daemon_status`, whose status is 200, and of `d2`, the answer to a start of `GHOST`, whose
/// status is not 200.
#[track_caller]
fn stub_with_answers() -> (On, String, String) {
    let on = stub(base());
    let d1 = on.direct("daemon_status", &json!({}));
    let status = body_of(&d1);
    assert_eq!(d1.status, 200, "daemon_status is answered with {status}");
    let d2 = on.direct("run_start", &ghost());
    let refusal = body_of(&d2);
    assert_ne!(d2.status, 200, "run_start is answered with {refusal}");
    (on, status, refusal)
}

#[test]
fn case_09_a_legacy_conversation_against_the_stub_engine() {
    let (on, status, refusal) = stub_with_answers();
    let mut c = mcp(&on);

    c.say(&init(1));
    c.hear_as(&res(1, initialized_result()));
    c.say(&note("notifications/initialized"));
    c.say(&req(2, "tools/list"));
    c.hear_as(&res(2, listed()));
    c.say(&call_with(3, "daemon_status", json!({})));
    c.hear_as(&res(3, good(&status)));
    c.say(&call_with(4, "run_start", ghost()));
    c.hear_as(&res(4, bad(&refusal)));
    c.say(&call_with(
        5,
        "workflow_apply",
        json!({ "space": "sandbox", "yaml": HELLO }),
    ));
    let fifth = c.hear();
    c.say(&req(6, "ping"));
    c.hear_as(&res(6, json!({})));
    c.close_input();
    let ended = c.end();

    // The fifth is `res(5, GOOD(t))` for its own text `t`, which reads as the answer of an
    // apply that the user of the process made.
    let text = text_of(&fifth);
    assert_same(
        &fifth,
        &res(5, good(text)),
        "the result of the call of workflow_apply",
    );
    let applied = match decode_response::<WorkflowApplyRequest>(200, text.as_bytes()) {
        Ok(applied) => applied,
        Err(error) => panic!(
            "the text {} does not read as the answer of workflow_apply: {error}",
            short(text)
        ),
    };
    assert_eq!(
        applied.accepted.accepted_by,
        Actor::User {
            name: "tester".to_owned()
        }
    );
    assert_eq!(applied.accepted.through, AcceptedThrough::Apply);

    ended.assert_code(Some(0));
    ended.assert_only(6);
    ended.assert_quiet();
    on.stop();
}

#[test]
fn case_10_a_modern_conversation_against_the_stub_engine() {
    let (on, status, refusal) = stub_with_answers();
    let mut c = mcp(&on);

    c.say(&mreq(1, "server/discover"));
    c.hear_as(&res(1, discovered()));
    c.say(&mreq(2, "tools/list"));
    c.hear_as(&res(2, listed_modern()));
    c.say(&mcall_with(3, "daemon_status", json!({})));
    c.hear_as(&res(3, m(good(&status))));
    c.say(&mcall_with(4, "run_start", ghost()));
    c.hear_as(&res(4, m(bad(&refusal))));
    c.say(&mreq(5, "subscriptions/listen"));
    c.hear_as(&ack(5));
    c.close_input();
    let ended = c.end();

    ended.assert_code(Some(0));
    ended.assert_only(5);
    ended.assert_quiet();
    on.stop();
}

#[test]
fn case_11_one_request_reaches_the_daemon_for_each_call_and_none_for_anything_else() {
    let hello = json!({ "space": "team", "workflow": "hello" });
    let on = canned(Canned::new().answer("daemon_status", 200, ONE).error(
        "run_start",
        ErrorCode::NotFound,
        REFUSED,
    ));
    let mut c = mcp(&on);

    c.say(&init(1));
    c.hear_as(&res(1, initialized_result()));
    c.say(&req(2, "tools/list"));
    c.hear_as(&res(2, listed()));
    c.say(&req(3, "ping"));
    c.hear_as(&res(3, json!({})));
    c.say(&call(4, "daemon_status"));
    c.hear_as(&res(4, good(ONE)));
    c.say(&call_with(5, "run_start", hello.clone()));
    c.hear_as(&res(5, bad(&refused(ErrorCode::NotFound))));
    // A call without an `id` is a notification: it is not answered and not carried out.
    c.say(&note_with("tools/call", json!({ "name": "daemon_status" })));
    c.say(&req(6, "ping"));
    c.hear_as(&res(6, json!({})));
    c.close_input();
    let ended = c.end();

    ended.assert_code(Some(0));
    ended.assert_only(6);
    ended.assert_quiet();
    on.assert_requests(&[("daemon_status", json!({})), ("run_start", hello)]);
    on.stop();
}

/// `BIG`: the JSON text of an object with the one member `names`, a list of the 60 000
/// strings `NAME_000000` to `NAME_059999`, as `serde_json` writes it: more than 800 000
/// bytes, many times what a pipe holds.
fn big() -> String {
    let names: Vec<Value> = (0..60_000)
        .map(|number| json!(format!("NAME_{number:06}")))
        .collect();
    let text = json!({ "names": names }).to_string();
    assert!(text.len() > 800_000, "BIG has {} bytes", text.len());
    text
}

#[test]
fn case_12_a_message_that_is_longer_than_a_pipe_holds_passes_whole_both_ways() {
    let big = big();
    // `LONG`: 300 000 letters.
    let long = "x".repeat(300_000);
    let on = canned(Canned::new().answer("secret_names", 200, big.clone()));
    let mut c = mcp(&on);

    c.say(&call_with(1, "secret_names", json!({ "space": "team" })));
    c.hear_as(&res(1, good(&big)));
    assert!(
        c.last_len() > 1_000_000,
        "the line of the first answer has {} bytes",
        c.last_len()
    );
    c.say(&call_with(2, "secret_names", json!({ "space": long })));
    c.hear_as(&res(2, good(&big)));
    c.close_input();
    let ended = c.end();

    ended.assert_code(Some(0));
    ended.assert_only(2);
    ended.assert_quiet();
    // The long request passed whole.
    on.assert_requests(&[
        ("secret_names", json!({ "space": "team" })),
        ("secret_names", json!({ "space": long })),
    ]);
    on.stop();
}
