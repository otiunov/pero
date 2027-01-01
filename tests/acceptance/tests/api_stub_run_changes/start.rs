//! Cases 6 to 9, 18 and 19: what `run_start` records and answers (specification, ST5 to ST9,
//! ID1, ID2, ID4, ID5, CC3, CG6, CG7 and CS3; 016, B31 and B33).
//!
//! Every answer is compared whole with a text of `values`, and what was recorded with a run
//! that `seeds` builds through the builders.

use crate::seeds::{ch, n1, n2, n3, n4, n4d, n5};
use crate::support::{
    ALICE, BOB, CAROL, ERIN, addr, assert_json, assert_ok, assert_same_json, json, ok_json, start,
    ts,
};
use crate::values::{
    BY_BOB, D_N1, H_YM2, I0, LATE, NO_ITEMS, NO_MEMBERS, S_N1, T0, VS, YM2B, d_n2, d_n3, d_n4,
    d_n4d, d_n5, det, new_summary, run_of, runs_of, s_n2, s_n3, s_n4, s_n5, waiting,
};

#[test]
fn case_06_a_start_creates_a_queued_run_that_the_other_commands_show_at_once() {
    // The formulas of “Values” give the two texts that the document writes in full.
    assert_same_json(
        "NEW(sandbox, adhoc-report, I0, BOB, 3, T(0)) and S_N1",
        &new_summary("sandbox", "adhoc-report", I0, BY_BOB, 3, T0),
        S_N1,
    );
    assert_same_json(
        "DET(S_N1, H(YM2), 1, {}, [], VS, [], W(report)) and D_N1",
        &det(
            S_N1,
            H_YM2,
            1,
            [NO_MEMBERS, NO_ITEMS, VS, NO_ITEMS, &waiting("report")],
        ),
        D_N1,
    );

    let s = start(ch());
    assert_json(
        "run_start(bob, sandbox, adhoc-report)",
        &s.run_start(BOB, "sandbox", "adhoc-report"),
        &run_of(S_N1),
    );

    // One run more, and the next entropy.
    s.assert_state(&ch().run(n1()).entropy(1));
    s.assert_run(&n1());
    // The created run has no state of a step: it equals a run of the builders.
    let snapshot = s.snapshot();
    let Some(created) = snapshot.run_seed(&n1().run_ref()) else {
        panic!("the snapshot has no run at the address of N1");
    };
    assert!(
        created.step_states().is_empty(),
        "the created run has states of steps: {:?}",
        created.step_states()
    );
    assert!(n1().step_states().is_empty());

    // The other commands answer from the changed state at once, to a member and to a reader.
    for uid in [BOB, ERIN] {
        assert_json(
            &format!("show({uid}, N1)"),
            &s.show(uid, &n1().run_ref()),
            D_N1,
        );
    }
    assert_json(
        "list(erin, sandbox)",
        &s.list(ERIN, r#"{"space":"sandbox"}"#),
        &runs_of(&[S_N1]),
    );
}

#[test]
fn case_07_the_run_id_and_the_interval_come_from_the_clock_and_the_entropy_of_the_seed() {
    let s = start(ch().entropy(942_734));
    s.clock.set(ts(LATE));

    // The workflow is paused and has a schedule. The run id has the second of the clock and
    // the suffix of the entropy; `started_at` and the interval have its milliseconds.
    assert_json(
        "run_start(alice, team, portal-export, region us)",
        &s.run_start_with(ALICE, "team", "portal-export", r#"{"region":"us"}"#),
        &run_of(&s_n2()),
    );
    assert_json("show(alice, N2)", &s.show(ALICE, &n2().run_ref()), &d_n2());

    // The paused state of `portal-export` is in the seed and in this state alike.
    s.assert_state(&ch().run(n2()).entropy(942_735));
}

#[test]
fn case_08_a_parameter_has_the_value_of_the_request_or_its_default() {
    // Both parameters are given: `label` is overridden though its value is the default.
    let s = start(ch());
    assert_json(
        "run_start(bob, sandbox, typed, count 250 and label plain)",
        &s.run_start_with(BOB, "sandbox", "typed", r#"{"count":250,"label":"plain"}"#),
        &run_of(&s_n4()),
    );
    assert_json("show(bob, N4)", &s.show(BOB, &n4().run_ref()), &d_n4());
    s.assert_state(&ch().run(n4()).entropy(1));

    // No parameter is given, with an empty member `params`.
    let s = start(ch());
    assert_json(
        "run_start(bob, sandbox, typed, {})",
        &s.run_start_with(BOB, "sandbox", "typed", "{}"),
        &run_of(&s_n4()),
    );
    assert_json("show(bob, N4D)", &s.show(BOB, &n4d().run_ref()), &d_n4d());
    s.assert_state(&ch().run(n4d()).entropy(1));

    // No parameter is given, without the member.
    let s = start(ch());
    assert_json(
        "run_start(bob, sandbox, typed)",
        &s.run_start(BOB, "sandbox", "typed"),
        &run_of(&s_n4()),
    );
    assert_json(
        "show(bob, N4D), after a start without the member params",
        &s.show(BOB, &n4d().run_ref()),
        &d_n4d(),
    );
    s.assert_state(&ch().run(n4d()).entropy(1));
}

#[test]
fn case_09_an_address_of_another_workflow_or_space_takes_nothing() {
    // Two unusable marks at the run id that the start takes: of another workflow of the
    // space, and of the same workflow name in another space.
    let seed = ch()
        .unusable_run(&addr("sandbox", "typed", I0))
        .unusable_run(&addr("team", "adhoc-report", I0));
    let s = start(seed.clone());
    assert_json(
        "run_start(bob, sandbox, adhoc-report)",
        &s.run_start(BOB, "sandbox", "adhoc-report"),
        &run_of(S_N1),
    );

    // An administrator without a grant, the next entropy, and a space without variables.
    assert_json(
        "run_start(carol, system, prune)",
        &s.run_start(CAROL, "system", "prune"),
        &run_of(&s_n3()),
    );
    assert_json("show(carol, N3)", &s.show(CAROL, &n3().run_ref()), &d_n3());

    s.assert_state(&seed.run(n1()).run(n3()).entropy(2));
}

#[test]
fn case_18_a_start_after_an_apply_takes_the_new_version() {
    let s = start(ch());
    s.at(100);

    let applied = ok_json("apply(bob, sandbox, YM2B)", &s.apply(BOB, "sandbox", YM2B));
    assert_eq!(
        applied["accepted"]["version"],
        json("4"),
        "the apply of YM2B is answered with {applied}"
    );

    // The version 4 and the hash of the new text, which is also the copy of the run.
    assert_json(
        "run_start(bob, sandbox, adhoc-report)",
        &s.run_start(BOB, "sandbox", "adhoc-report"),
        &run_of(&s_n5()),
    );
    assert_json("show(bob, N5)", &s.show(BOB, &n5().run_ref()), &d_n5());
    s.assert_run(&n5());
}

#[test]
fn case_19_a_paused_workflow_starts_and_stays_paused() {
    let s = start(ch());
    assert_ok(
        "pause(bob, sandbox, adhoc-report)",
        &s.pause(BOB, "sandbox", "adhoc-report"),
    );
    let before = s.snapshot();

    assert_json(
        "run_start(bob, sandbox, adhoc-report)",
        &s.run_start(BOB, "sandbox", "adhoc-report"),
        &run_of(S_N1),
    );
    // The paused state is as the pause left it.
    s.assert_state(&before.run(n1()).entropy(1));
}
