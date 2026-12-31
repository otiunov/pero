//! Cases 29 to 34: the run, the step, the attempt and the log that a request is about
//! (specification, LR1 to LR6, LF5, LE1 and FS3; 013, B12, B13 and B16; 112, AT2, FI3, FI4 and
//! N7).
//!
//! `not_found` has four causes behind one code. Where a test meets one, it checks the form of
//! the message and the one value that the case names: the run id of the request, or the text
//! of its step key. That value stands nowhere else in the message that the specification
//! gives for the request, so the check fails for a message without it. No message is
//! compared with a text or with another answer.

use pero_api::stub::{AttemptSeed, StepSeed, Stub};
use pero_contracts::api::RunRef;
use pero_contracts::state::StepStatus;

use crate::seeds::{
    a, b1, dead, failed, log_e1, none, one, one_done, reuse, rf, ro, rr, rs, run_start, steps,
    users,
};
use crate::support::{
    ALICE, CAROL, ERIN, Members, Outcome, addr, assert_exactly, assert_log,
    assert_not_found_naming, assert_outcome, at, got, invalid, items, log_body, log_on, m,
    not_found, ok, short, start, step,
};
use crate::values::X_NONE;

/// A request of a table: who calls, the address, the step key and the members.
pub type Request = (u32, RunRef, &'static str, Members);

/// The eight requests of case 29, each with the answer of the test cases. Case 39 sends them
/// again, to the stub made from a snapshot.
pub fn requests_of_case_29() -> Vec<(Request, Outcome)> {
    let second = || got(items![t3 @ 0], 47).attempt(2);
    vec![
        ((ALICE, rr(), "transform", m()), second().into()),
        ((ALICE, rr(), "transform", m().attempt(2)), second().into()),
        (
            (ALICE, rr(), "transform", m().attempt(1)),
            got(items![t1 @ 0, t2 @ 47], 100).ended().into(),
        ),
        (
            (ALICE, rr(), "transform", m().attempt(1).after(47)),
            got(items![t2 @ 47], 100).ended().into(),
        ),
        (
            (ALICE, rr(), "transform", m().attempt(2).after(47)),
            got(items![], 47).attempt(2).into(),
        ),
        // A position of the log of the other attempt.
        (
            (ALICE, rr(), "transform", m().attempt(2).after(100)),
            invalid(100),
        ),
        (
            (ALICE, rf(), "fetch", m()),
            got(items![f1 @ 0], 47).ended().into(),
        ),
        ((ERIN, rs(), "fetch", m()), ok(items![s1 @ 0], 41)),
    ]
}

/// The requests of a table, sent to this stub, each with the outcome that its row expects.
#[track_caller]
pub fn assert_requests(stub: &Stub, rows: Vec<(Request, Outcome)>) {
    for ((uid, address, step_key, members), outcome) in rows {
        let what = format!(
            "log({uid}, {}, {step_key}; {})",
            short(&address),
            members.show()
        );
        assert_outcome(
            &what,
            &log_on(stub, uid, &address, step_key, &members),
            &outcome,
        );
    }
}

#[test]
fn case_29_the_attempt_is_the_one_that_the_request_names_or_the_latest() {
    let s = start(steps());
    assert_requests(&s.stub, requests_of_case_29());
    s.assert_unchanged();
}

#[test]
fn case_30_a_new_attempt_beside_a_follower_of_the_first() {
    let s = start(one(log_e1().on(a())));
    assert_log(
        "the tail of E1, before the second attempt",
        &s.log(ALICE, &ro(), "fetch", m()),
        &log_e1().whole(),
    );

    let run = run_start().step(
        StepSeed::new(step("fetch"), StepStatus::Running)
            .attempt(failed(log_e1().on(a())))
            .attempt(b1().on(AttemptSeed::new(2, at("03:01:04.000")))),
    );
    s.set_run(run.clone());

    s.rows(
        ALICE,
        &ro(),
        "fetch",
        vec![
            // The follower of the first attempt has its whole log.
            (m().attempt(1).after(131), got(items![], 131).ended().into()),
            (m(), got(items![b1 @ 0], 40).attempt(2).into()),
            (
                m().attempt(2).after(0),
                got(items![b1 @ 0], 40).attempt(2).into(),
            ),
            (m().attempt(1), log_e1().whole().ended().into()),
        ],
    );
    s.assert_state(&users().run(run));
}

#[test]
fn case_31_a_step_without_a_state_or_without_the_attempt_is_not_found() {
    // Each is answered not found naming the text of the step key of the request.
    let rows: Vec<(RunRef, &str, Members)> = vec![
        // No state: a step that has not started.
        (rr(), "load", m()),
        (rr(), "load", m().attempt(1)),
        // Keys that the copy does not have.
        (rf(), "nosuch", m()),
        (rf(), "on_failure.1", m()),
        (rf(), "on_success.0", m()),
        // A command of a hook that has not run.
        (rr(), "on_failure.0", m()),
        // A state and no attempt: the reused step.
        (rr(), "fetch", m()),
        (rr(), "fetch", m().attempt(1)),
        // Steps that were not run.
        (rf(), "transform", m()),
        (rf(), "load", m().attempt(1)),
        // No such attempt.
        (rr(), "transform", m().attempt(3)),
        (rr(), "transform", m().attempt(0)),
        (rr(), "transform", m().attempt(4_294_967_295)),
        (rf(), "fetch", m().attempt(2)),
    ];
    let s = start(steps());
    for (address, step_key, members) in rows {
        let what = format!(
            "log(alice, {}, {step_key}; {})",
            short(&address),
            members.show()
        );
        assert_not_found_naming(&what, &s.log(ALICE, &address, step_key, members), step_key);
    }
    s.assert_unchanged();

    // The run that `RR` reuses `fetch` from has a log for that step, and the stub does not
    // follow `reused_from` to it (112, N7).
    let s = start(reuse());
    assert_log(
        "REUSE: the tail of fetch of RO",
        &s.log(ALICE, &ro(), "fetch", m()),
        &log_e1().whole().ended(),
    );
    for members in [m(), m().attempt(1)] {
        let what = format!("REUSE: log(alice, RR, fetch; {})", members.show());
        assert_not_found_naming(&what, &s.log(ALICE, &rr(), "fetch", members), "fetch");
    }
    s.assert_unchanged();
}

#[test]
fn case_32_the_command_of_a_hook_has_a_log_like_a_step() {
    let s = start(steps());
    assert!(
        log_body(&rf(), "on_failure.0", &m()).contains(r#""step":"on_failure.0""#),
        "the body names the key of the command"
    );
    s.rows(
        ALICE,
        &rf(),
        "on_failure.0",
        vec![
            (m(), got(items![m1 @ 0], 57).ended().into()),
            (m().attempt(1).after(57), got(items![], 57).ended().into()),
        ],
    );
    s.assert_unchanged();
}

#[test]
fn case_33_an_address_without_a_run_is_not_found() {
    let s = start(steps());
    // Each is answered not found naming the run id of the request.
    let rows: Vec<(u32, RunRef, &str, Members)> = vec![
        (ALICE, none(), "fetch", m()),
        // The unusable address.
        (ALICE, dead(), "fetch", m()),
        // The run id of a run of another space.
        (
            CAROL,
            addr("sandbox", "portal-export", rr().run_id.as_str()),
            "transform",
            m(),
        ),
        // Of a run of another workflow.
        (
            ALICE,
            addr("team", "other-wf", rf().run_id.as_str()),
            "fetch",
            m(),
        ),
        (ALICE, none(), "nosuch", m().attempt(9).after(7)),
    ];
    for (uid, address, step_key, members) in rows {
        let what = format!(
            "log({uid}, {}, {step_key}; {})",
            short(&address),
            members.show()
        );
        assert_not_found_naming(
            &what,
            &s.log(uid, &address, step_key, members),
            address.run_id.as_str(),
        );
    }
    s.assert_unchanged();
}

#[test]
fn case_34_a_log_with_no_entry_and_a_missing_log() {
    let from = |position: u64| m().attempt(1).after(position);

    // A log with no entry.
    let s = start(one(a()));
    for members in [m(), from(0)] {
        assert_exactly(
            &format!("one(A): {}", members.show()),
            &s.log(ALICE, &ro(), "fetch", members),
            X_NONE,
        );
    }
    s.rows(
        ALICE,
        &ro(),
        "fetch",
        vec![
            // The search text and the limits change nothing of it.
            (m().search("x").limit(1).max_bytes(1), ok(items![], 0)),
            (from(0).search("x"), ok(items![], 0)),
            (from(5), invalid(5)),
        ],
    );
    s.assert_unchanged();

    // The same of an attempt that has ended: answered 200, with `ended` true.
    let s = start(one_done(a()));
    s.rows(
        ALICE,
        &ro(),
        "fetch",
        vec![
            (m(), got(items![], 0).ended().into()),
            (from(0), got(items![], 0).ended().into()),
            (from(5), invalid(5)),
        ],
    );
    s.assert_unchanged();

    // A missing log of an attempt that has not ended is the log with no entry.
    let s = start(one(a().without_log()));
    for members in [m(), from(0)] {
        assert_exactly(
            &format!("one(A.without_log()): {}", members.show()),
            &s.log(ALICE, &ro(), "fetch", members),
            X_NONE,
        );
    }
    s.rows(ALICE, &ro(), "fetch", vec![(from(5), invalid(5))]);
    s.assert_unchanged();

    // A missing log of an attempt that has ended: not found, before the position is looked
    // at, so also with an `after` that is not 0 and with a search.
    let s = start(one_done(a().without_log()));
    s.rows(
        ALICE,
        &ro(),
        "fetch",
        vec![
            (m(), not_found("fetch")),
            (m().attempt(1), not_found("fetch")),
            (from(0), not_found("fetch")),
            (from(5), not_found("fetch")),
            (m().search("x"), not_found("fetch")),
        ],
    );
    s.assert_unchanged();
}
