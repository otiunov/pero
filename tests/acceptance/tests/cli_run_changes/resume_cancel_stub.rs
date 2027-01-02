//! Cases 22 to 27: `pero resume` and `pero cancel` against the stub engine (specification,
//! RES1, RES2, CAN1 to CAN3, 5.4 and 5.5).
//!
//! What a case rests on is frozen by 159: the recorded request of a resume (RE3) and of a
//! cancel (CA3, CA4), who sent it (CC3), that a second cancel records nothing (CA5), that a
//! finished run refuses a cancel (CA6) and a run that does not need attention a resume (RE5),
//! and that an answer with an error changed nothing (CG3). No case resumes a run twice, and no
//! case compares the status in an answer of a resume or of a cancel.

use std::collections::BTreeSet;

use pero_api::cli::{CancelArgs, ResumeArgs, cancel, resume};
use pero_contracts::api::{AccessLevel, ErrorCode};
use pero_contracts::state::RunRequestKind;

use crate::kit::{
    DONE, GONE, LIVE, LOST, addr, api, listed, nobody, one_json_line, run_id, runs, shown, tester,
};
use crate::support::{Called, On, parsed, stub};

/// `call(resume, parse(&["demo", "export", id]))`.
async fn resume_of(on: &On, id: &str) -> Called {
    on.call(resume, parsed::<ResumeArgs>(&["demo", "export", id]))
        .await
}

/// `call(cancel, parse(&["demo", "export", id]))`.
async fn cancel_of(on: &On, id: &str) -> Called {
    on.call(cancel, parsed::<CancelArgs>(&["demo", "export", id]))
        .await
}

/// “→ `Err(e)`, nothing written; `api(e)` is the code; `L(e)` equals `msg(name, ADDR(id))`”.
#[track_caller]
fn assert_refused_by_the_daemon(called: &Called, on: &On, code: ErrorCode, name: &str, id: &str) {
    let error = called.assert_failed_silently();
    assert_eq!(api(error), code, "{name} of {id}");
    assert_eq!(called.line(), on.msg(name, &addr(id)), "{name} of {id}");
}

/// `shown(id).requests` is empty for each of the three seeded runs.
#[track_caller]
fn assert_no_request_is_recorded(on: &On) {
    for id in [DONE, LOST, LIVE] {
        let requests = shown(on, id).requests;
        assert!(requests.is_empty(), "{id}: {requests:?}");
    }
}

#[tokio::test(flavor = "local")]
async fn case_22_resume_says_that_it_was_requested_and_the_daemon_records_who_asked() {
    let on = stub(runs(AccessLevel::Member));

    let called = resume_of(&on, LOST).await;

    called.assert_ok("resume requested for the run 2026-12-24T04-00-00Z_lost\n");
    let requests = shown(&on, LOST).requests;
    let [request] = requests.as_slice() else {
        panic!("not exactly one request is recorded: {requests:?}");
    };
    assert_eq!(request.kind, RunRequestKind::Resume);
    assert_eq!(request.by, tester());
    assert!(shown(&on, DONE).requests.is_empty());
    assert!(shown(&on, LIVE).requests.is_empty());
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_23_resume_with_json_prints_the_answer_on_one_line() {
    let on = stub(runs(AccessLevel::Member));

    let called = on
        .call(
            resume,
            parsed::<ResumeArgs>(&["demo", "export", LOST, "--json"]),
        )
        .await;

    let answer = one_json_line(&called);
    assert_eq!(answer.run.run_id, run_id(LOST));
    // The status of the answer is not compared.
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_24_cancel_says_that_it_was_requested_and_a_second_cancel_succeeds_too() {
    let on = stub(runs(AccessLevel::Member));

    for _ in 0..2 {
        let called = cancel_of(&on, LIVE).await;

        called.assert_ok("cancel requested for the run 2026-12-24T05-00-00Z_live\n");
    }

    let detail = shown(&on, LIVE);
    assert!(detail.run.cancel_requested, "{detail:?}");
    let [request] = detail.requests.as_slice() else {
        panic!("not exactly one request is recorded: {:?}", detail.requests);
    };
    assert_eq!(request.kind, RunRequestKind::Cancel);
    assert_eq!(request.by, tester());
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_25_cancel_with_json_prints_the_answer_on_one_line() {
    let on = stub(runs(AccessLevel::Member));

    let called = on
        .call(
            cancel,
            parsed::<CancelArgs>(&["demo", "export", LOST, "--json"]),
        )
        .await;

    let answer = one_json_line(&called);
    assert_eq!(answer.run.run_id, run_id(LOST));
    assert!(answer.run.cancel_requested, "{answer:?}");
    let requests = shown(&on, LOST).requests;
    let [request] = requests.as_slice() else {
        panic!("not exactly one request is recorded: {requests:?}");
    };
    assert_eq!(request.kind, RunRequestKind::Cancel);
    // The status of the answer is not compared.
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_26_the_errors_of_a_resume_and_of_a_cancel_are_the_messages_of_the_daemon() {
    let on = stub(runs(AccessLevel::Member));

    // (a) A run that does not exist.
    let called = resume_of(&on, GONE).await;
    assert_refused_by_the_daemon(&called, &on, ErrorCode::NotFound, "run_resume", GONE);
    // (b) A running run does not need attention.
    let called = resume_of(&on, LIVE).await;
    assert_refused_by_the_daemon(&called, &on, ErrorCode::Conflict, "run_resume", LIVE);
    // (c) Nor does a finished one.
    let called = resume_of(&on, DONE).await;
    assert_refused_by_the_daemon(&called, &on, ErrorCode::Conflict, "run_resume", DONE);
    // (d) A run that does not exist.
    let called = cancel_of(&on, GONE).await;
    assert_refused_by_the_daemon(&called, &on, ErrorCode::NotFound, "run_cancel", GONE);
    // (e) The run is finished.
    let called = cancel_of(&on, DONE).await;
    assert_refused_by_the_daemon(&called, &on, ErrorCode::Conflict, "run_cancel", DONE);

    assert_no_request_is_recorded(&on);
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_27_a_reader_and_an_unknown_caller_are_refused_a_resume_and_a_cancel() {
    // (a) and (b): a reader.
    let on = stub(runs(AccessLevel::Reader));
    let called = resume_of(&on, LOST).await;
    assert_refused_by_the_daemon(&called, &on, ErrorCode::Forbidden, "run_resume", LOST);
    let called = cancel_of(&on, LIVE).await;
    assert_refused_by_the_daemon(&called, &on, ErrorCode::Forbidden, "run_cancel", LIVE);
    assert_eq!(
        listed(&on),
        BTreeSet::from([run_id(DONE), run_id(LOST), run_id(LIVE)])
    );
    assert_no_request_is_recorded(&on);
    on.stop();

    // (c) and (d): a caller that the daemon does not know.
    let on = stub(nobody());
    let called = resume_of(&on, LOST).await;
    assert_refused_by_the_daemon(&called, &on, ErrorCode::Unauthenticated, "run_resume", LOST);
    let called = cancel_of(&on, LIVE).await;
    assert_refused_by_the_daemon(&called, &on, ErrorCode::Unauthenticated, "run_cancel", LIVE);
    on.stop();
}
