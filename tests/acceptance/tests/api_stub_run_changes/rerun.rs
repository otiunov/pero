//! Cases 20 to 25: `run_rerun` (specification, RR1 to RR4, RR6, RR7, LM2, CC3, CG3, CG6 and
//! CG7; 013, section 7; the concept, “Rerun from a step”), and the assertion of finding F6 of
//! design review 1.
//!
//! No test compares the parameters of a rerun: the reruns that are compared whole are of a
//! workflow without parameters, and the rerun of `F` is compared by its summary. No test
//! reruns a run that is `queued` or needs attention, and no request has two faults with one
//! code.

use pero_contracts::state::RunStatus::{Running, Success};

use crate::seeds::{b, c, ch, dead, e, f, none, r_b, r_e, r_f, rr, rr2, rs, six, st, u};
use crate::support::{
    ALICE, BOB, CAROL, Started, addr_of, assert_conflict_naming, assert_invalid_naming,
    assert_json, assert_not_found_naming, assert_ok, start, t,
};
use crate::values::{S_RR, d_rr, d_rr2, run_of, s_re, s_rp, s_rr2};

/// The steps of case 20, which case 21 goes on from: the rerun of `B` by `carol` in a stub
/// of `RS`, with every assertion of the case.
fn rerun_of_b() -> Started {
    let s = start(rs());

    // The version 3 of today and not the version 2 of the base, the interval of the base,
    // and the trigger with the base and the step.
    assert_json(
        "run_rerun(carol, B, report)",
        &s.run_rerun(CAROL, &b(), "report"),
        &run_of(S_RR),
    );
    // The run attempt of the base plus 1.
    assert_json("show(bob, RR)", &s.show(BOB, &rr().run_ref()), &d_rr());

    // The base is not changed.
    assert_ok("show(bob, B)", &s.show(BOB, &b()));
    s.assert_run(&r_b());
    s.assert_state(&rs().run(rr()).entropy(1));
    s
}

#[test]
fn case_20_a_rerun_takes_the_interval_and_the_attempt_of_its_base_and_the_version_of_today() {
    rerun_of_b();
}

#[test]
fn case_21_a_rerun_of_a_rerun_counts_the_attempt_on_and_keeps_the_first_interval() {
    let s = rerun_of_b();

    // The test ends the first rerun, and moves the clock.
    s.set_run(rr().status(Success).ended_at(t(8)));
    s.at(9);

    assert_json(
        "run_rerun(bob, RR, report)",
        &s.run_rerun(BOB, &rr().run_ref(), "report"),
        &run_of(&s_rr2()),
    );
    // The run attempt 3, and the interval of the first base.
    assert_json("show(bob, RR2)", &s.show(BOB, &rr2().run_ref()), &d_rr2());
    s.assert_run(&rr2());
}

#[test]
fn case_22_a_rerun_from_a_later_step_in_a_folder_managed_space() {
    // A step that is not the first, of a paused workflow, by a member of `team`.
    let s = start(ch().run(r_f()));
    assert_json(
        "run_rerun(alice, F, load)",
        &s.run_rerun(ALICE, &f(), "load"),
        &run_of(&s_rp()),
    );
    s.assert_run(&r_f());
}

#[test]
fn finding_f6_of_design_review_1_a_cancelled_run_that_has_ended_is_rerun() {
    // RR6: a base that is `cancelled`, has an `ended_at` and a run attempt below the largest
    // is accepted. The workflow has no unfinished run.
    let s = start(ch().run(r_e()));
    assert_json(
        "run_rerun(bob, E, report)",
        &s.run_rerun(BOB, &e(), "report"),
        &run_of(&s_re()),
    );
    s.assert_run(&r_e());
}

#[test]
fn case_23_a_rerun_of_an_address_without_a_run_is_not_found() {
    let s = start(six().run(r_b()));
    let b_id = b().run_id;
    let finished_id = st(3).run_ref().run_id;

    let in_sandbox = [
        // An address that no seed has.
        (none(), "only"),
        // The unusable address.
        (dead(), "only"),
        // The run id of a run of another workflow.
        (addr_of("sandbox", "wide", b_id.clone()), "only"),
        (addr_of("sandbox", "pair", finished_id), "only"),
    ];
    for (address, from_step) in &in_sandbox {
        assert_not_found_naming(
            &format!(
                "run_rerun(bob, {}/{}, {from_step})",
                address.workflow, address.run_id
            ),
            &s.run_rerun(BOB, address, from_step),
            address.run_id.as_str(),
        );
    }
    // The run id of a run of another space.
    let in_team = addr_of("team", "portal-export", b_id);
    assert_not_found_naming(
        "run_rerun(alice, team/portal-export at the run id of B, fetch)",
        &s.run_rerun(ALICE, &in_team, "fetch"),
        in_team.run_id.as_str(),
    );
    s.assert_unchanged();

    // A workflow without a record, also when the run of the request exists (016, B32).
    assert_ok(
        "delete(bob, sandbox, adhoc-report)",
        &s.delete(BOB, "sandbox", "adhoc-report"),
    );
    assert_not_found_naming(
        "run_rerun(bob, B, report), after the delete",
        &s.run_rerun(BOB, &b(), "report"),
        "adhoc-report",
    );
}

#[test]
fn case_24_a_step_that_the_accepted_version_does_not_have_is_invalid() {
    let seed = rs().run(u("pair", 0, Running));
    let s = start(seed);
    let busy = u("pair", 0, Running).run_ref();

    assert_invalid_naming(
        "run_rerun(bob, B, ghost)",
        &s.run_rerun(BOB, &b(), "ghost"),
        "ghost",
    );
    // A step of the copy of the base that the accepted version does not have.
    assert_invalid_naming(
        "run_rerun(bob, C, publish)",
        &s.run_rerun(BOB, &c(), "publish"),
        "publish",
    );
    // `invalid` comes before the `conflict` of a base that is running.
    assert_invalid_naming(
        "run_rerun(bob, the running run of pair, ghost)",
        &s.run_rerun(BOB, &busy, "ghost"),
        "ghost",
    );
    s.assert_unchanged();
}

#[test]
fn case_25_a_running_base_and_a_full_workflow_are_a_conflict() {
    // A base that is running.
    let s = start(rs().run(u("pair", 0, Running)));
    let busy = u("pair", 0, Running).run_ref();
    assert_conflict_naming(
        "run_rerun(bob, the running run of pair, only)",
        &s.run_rerun(BOB, &busy, "only"),
        busy.run_id.as_str(),
    );
    s.assert_unchanged();

    // A finished base of a workflow that is at its limit of one run.
    let s = start(rs().run(u("adhoc-report", 0, Running)));
    assert_conflict_naming(
        "run_rerun(bob, B, report), beside a running run of adhoc-report",
        &s.run_rerun(BOB, &b(), "report"),
        "adhoc-report",
    );
    s.assert_unchanged();
}
