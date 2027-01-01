//! Cases 35 to 37: what holds for every command of this task (specification, CS3, CG6 to CG8,
//! CA3 and LM2; 154, V4 and Q10; 151, RG6; 158, section 12).
//!
//! Case 35 is the one place where two answers of the stub are compared with each other: a
//! stub and the stub that is made from its snapshot answer alike (154, V4).

use pero_contracts::api::{ErrorCode, RunStartRequest, decode_response};
use pero_contracts::state::RunRequestKind::{Cancel, Resume};

use crate::seeds::{b, ch, l, n1, n4d, p, r_b, r_l, r_p, rq};
use crate::support::{
    ALICE, BOB, addr_of, assert_conflict_naming, assert_json, assert_ok, call_on, error_of,
    log_body, named_body, show, start, stub_of, t,
};
use crate::values::{S_N1, d_n1_c, run_of, runs_of, s_n1_c};

#[test]
fn case_35_a_stub_made_from_a_snapshot_creates_the_run_that_the_first_stub_creates() {
    let s = start(ch().entropy(5));
    assert_ok(
        "the first run_start(bob, sandbox, pair)",
        &s.run_start(BOB, "sandbox", "pair"),
    );

    // The snapshot holds the entropy that the next created run takes first.
    let second = stub_of(s.snapshot(), &s.clock);
    let body = named_body("sandbox", "pair");
    let of_first = s.call(BOB, "run_start", &body);
    let of_second = call_on(&second, BOB, "run_start", &body);
    assert_ok("the second run_start, on the first stub", &of_first);
    assert_ok(
        "the second run_start, on the stub of the snapshot",
        &of_second,
    );
    assert!(
        of_first.1 == of_second.1,
        "the two stubs answer with different bodies:\n  the first  {}\n  the second {}",
        show(&of_first),
        show(&of_second)
    );
    let response = match decode_response::<RunStartRequest>(of_first.0, &of_first.1) {
        Ok(response) => response,
        Err(error) => panic!(
            "the answer is no answer of run_start: {error}: {}",
            show(&of_first)
        ),
    };
    let run_id = response.run.run_ref().run_id;
    assert!(
        run_id.as_str().ends_with("_0006"),
        "the run id {run_id} has not the suffix 0006"
    );
    assert!(
        s.snapshot() == second.snapshot(),
        "the two stubs are in different states:\n  the first  {:?}\n  the second {:?}",
        s.snapshot(),
        second.snapshot()
    );
}

#[test]
fn case_36_nothing_happens_after_a_command() {
    let s = start(ch());
    let created = n1().run_ref();
    assert_json(
        "run_start(bob, sandbox, adhoc-report)",
        &s.run_start(BOB, "sandbox", "adhoc-report"),
        &run_of(S_N1),
    );

    // A cancel of the created run: it is still `queued`.
    s.at(3);
    assert_json(
        "run_cancel(bob, N1)",
        &s.run_cancel(BOB, &created),
        &run_of(&s_n1_c()),
    );
    assert_json("show(bob, N1)", &s.show(BOB, &created), &d_n1_c());

    // A long time later nothing has acted on the request, and the run has not moved.
    s.at(1000);
    assert_json(
        "show(bob, N1), at T(1000)",
        &s.show(BOB, &created),
        &d_n1_c(),
    );
    assert_json(
        "list(bob, the active runs of sandbox), at T(1000)",
        &s.list(BOB, r#"{"space":"sandbox","active":true}"#),
        &runs_of(&[&s_n1_c()]),
    );

    // The created run has no state of a step, so there is no log to read (158, section 12).
    error_of(
        "run_log of the step report of N1",
        &s.call(BOB, "run_log", &log_body(&created, "report")),
        404,
        ErrorCode::NotFound,
    );

    // The run still takes its place.
    assert_conflict_naming(
        "run_start(bob, sandbox, adhoc-report), beside the created run",
        &s.run_start(BOB, "sandbox", "adhoc-report"),
        "adhoc-report",
    );

    s.assert_state(&ch().run(n1().request(Cancel, "bob", t(3))).entropy(1));
}

#[test]
fn case_37_a_command_changes_one_thing_and_nothing_else_of_the_state() {
    let s = start(rq().run(r_b()));
    let before = s.snapshot();

    assert_ok(
        "run_start(bob, sandbox, typed)",
        &s.run_start(BOB, "sandbox", "typed"),
    );
    assert_ok("run_resume(bob, L)", &s.run_resume(BOB, &l()));
    assert_ok("run_cancel(alice, P)", &s.run_cancel(ALICE, &p()));
    // A rerun that is turned down: the run id of `B` in another space.
    let elsewhere = addr_of("team", "portal-export", b().run_id);
    let answer = s.run_rerun(ALICE, &elsewhere, "fetch");
    assert_eq!(
        answer.0,
        404,
        "run_rerun(alice, team/portal-export at the run id of B, fetch): {}",
        show(&answer)
    );

    // One run more, one request more in each of two runs, and the next entropy. Every record,
    // text, paused state, variable and other run is as it was.
    s.assert_state(
        &before
            .run(n4d())
            .run(r_l().request(Resume, "bob", t(0)))
            .run(r_p().request(Cancel, "alice", t(0)))
            .entropy(1),
    );
}
