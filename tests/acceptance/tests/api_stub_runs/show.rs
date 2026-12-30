//! Cases 31 to 37: `run_show` in the four cells of its row (specification, RH1 to RH4, with
//! RC5, RG6, RL2 and RL9; 013, section 7; 016, B31, B32 and B33).
//!
//! What a detail holds is compared with the JSON texts of `values` (FS4), and an answer
//! before and after something that changes nothing it reads is compared with the same text
//! both times, never with the answer before. The message of a `not_found` for a run is
//! checked for its form and for the run id that it names, and compared with no text (FS3).
//!
//! After a `workflow_apply` and a `workflow_delete` the state is read through the readers of
//! the snapshot, as the cases of 156 read it (156, F2): the record, the text, every run, and
//! the other workflows as they were seeded. Nothing is said about a paused state after a
//! delete.

use pero_contracts::ContentHash;
use pero_contracts::api::RunRef;
use pero_contracts::state::AcceptedWorkflow;

use crate::seeds::{
    E, SIX_MARKS, dead, e1, e2, e3, e4, item, nine_runs, none, pa, pb, q1, r_e1, r_q1, runs,
    runs_u, s1, six, xr,
};
use crate::support::{
    ALICE, BOB, CAROL, ERIN, Started, addr, assert_json, assert_not_found_naming, ok_json, paused,
    record, recorded, runs_of, short, show, space, start, t, workflow,
};
use crate::values::{
    AA, AS, AW, D_E1, D_E2, D_E3, D_E4, D_PA, D_PB, D_Q1, D_S1, D_XR, PP, S_E1, S_E2, S_PA, S_PB,
    S_Q1, YM2, YM2B, YM3, YML,
};

/// Every run of `RUNS` is in the state as it was seeded: no command of 154 or of 156 changes
/// a run (RG6).
#[track_caller]
fn assert_runs_as_seeded(started: &Started) {
    let snapshot = started.snapshot();
    for run in nine_runs() {
        let address = run.run_ref();
        assert_eq!(
            snapshot.run_seed(&address),
            Some(&run),
            "the run {} of the state",
            short(&address)
        );
    }
}

/// The record, the text and the paused state of a workflow of the state.
type Seeded<'a> = (Option<AcceptedWorkflow>, Option<&'a str>, bool);

/// The record and the text of a workflow of the state are these, and it has a paused state
/// or none as `is_paused` says.
#[track_caller]
fn assert_workflow(started: &Started, space_name: &str, name: &str, expected: Seeded<'_>) {
    let snapshot = started.snapshot();
    let (in_space, named) = (space(space_name), workflow(name));
    assert_eq!(
        snapshot.accepted_workflow(&in_space, &named),
        expected.0.as_ref(),
        "the record of {name} in {space_name}"
    );
    assert_eq!(
        snapshot.workflow_yaml(&in_space, &named),
        expected.1,
        "the text of {name} in {space_name}"
    );
    assert_eq!(
        snapshot.paused_state(&in_space, &named).is_some(),
        expected.2,
        "the paused state of {name} in {space_name}"
    );
}

#[test]
fn case_31_a_run_is_shown_from_its_documents_its_copy_and_its_step_states() {
    let started = start(runs());

    // `fetch` with `reused_from`; `transform` with `retry_at`, its invocation and its attempt;
    // `load`, which has no state, as `waiting` with no attempt; no entry for the hook, which
    // has no state; and the context of a rerun by `alice` with `run_attempt` 2.
    assert_json("XR for alice", &started.show(ALICE, &xr()), D_XR);
    // Who started the run and who sent a request are what the seed states, whoever asks.
    assert_json("XR for bob", &started.show(BOB, &xr()), D_XR);
    assert_json("XR for carol", &started.show(CAROL, &xr()), D_XR);

    started.assert_unchanged();
}

#[test]
fn case_32_every_run_is_shown_with_the_steps_of_its_own_copy() {
    let started = start(runs());

    let details: [(RunRef, &str); 8] = [
        (q1(), D_Q1),
        (s1(), D_S1),
        // In `D_PB` and `D_PA` the command `on_failure.0` stands after the two steps.
        (pb(), D_PB),
        (pa(), D_PA),
        (e1(), D_E1),
        (e2(), D_E2),
        (e3(), D_E3),
        (e4(), D_E4),
    ];
    for (address, detail) in &details {
        assert_json(
            &format!("{} for carol", short(address)),
            &started.show(CAROL, address),
            detail,
        );
    }
    assert_json("PA for bob", &started.show(BOB, &pa()), D_PA);
    assert_json("E2 for erin", &started.show(ERIN, &e2()), D_E2);

    started.assert_unchanged();
}

#[test]
fn case_33_a_run_keeps_its_copy_after_an_apply_of_its_workflow() {
    let started = start(runs());
    started.at(100);

    let applied = started.apply(BOB, "sandbox", YM2B);
    let answer = ok_json("the apply of YM2B", &applied);
    assert_eq!(answer["outcome"], "replaced", "{}", show(&applied));
    assert_eq!(answer["accepted"]["version"], 4, "{}", show(&applied));

    // Still with the version 3 and the hash of `YM2`.
    assert_json("Q1 after the apply", &started.show(BOB, &q1()), D_Q1);
    assert_json("E1 after the apply", &started.show(ERIN, &e1()), D_E1);
    assert_json(
        "the runs of adhoc-report after the apply",
        &started.list(ERIN, r#"{"space":"sandbox","workflow":"adhoc-report"}"#),
        &runs_of(&[S_Q1, S_E1], None),
    );
    let snapshot = started.snapshot();
    assert_eq!(snapshot.run_seed(&q1()), Some(&r_q1()));
    assert_eq!(snapshot.run_seed(&e1()), Some(&r_e1()));

    // The state: `RUNS` with the record and the text of the apply (016, B31; 156, AP5).
    let accepted = record(&format!(
        r#"{{"format":1,"space":"sandbox","workflow":"adhoc-report","version":4,"hash":"{}","accepted_at":"{}","accepted_by":{{"kind":"user","name":"bob"}},"through":"apply"}}"#,
        ContentHash::of(YM2B.as_bytes()),
        t(100)
    ));
    assert_workflow(
        &started,
        "sandbox",
        "adhoc-report",
        (Some(accepted), Some(YM2B), false),
    );
    assert_workflow(
        &started,
        "team",
        "portal-export",
        (Some(record(AW)), Some(YML), true),
    );
    assert_eq!(
        snapshot.paused_state(&space("team"), &workflow("portal-export")),
        Some(&paused(PP))
    );
    assert_workflow(
        &started,
        "system",
        "prune",
        (Some(record(AS)), Some(YM3), false),
    );
    assert_runs_as_seeded(&started);
}

#[test]
fn case_34_the_runs_of_a_deleted_workflow_stay_and_are_shown_and_listed() {
    let started = start(runs());

    let deleted = started.delete(BOB, "sandbox", "adhoc-report");
    assert_eq!(deleted.0, 200, "the delete: {}", show(&deleted));
    let gone = started.wshow(BOB, "sandbox", "adhoc-report");
    assert_eq!(
        gone.0,
        404,
        "the workflow after its delete: {}",
        show(&gone)
    );

    assert_json("Q1 after the delete", &started.show(BOB, &q1()), D_Q1);
    assert_json("E1 after the delete", &started.show(ERIN, &e1()), D_E1);
    assert_json(
        "the runs of sandbox after the delete",
        &started.list(BOB, r#"{"space":"sandbox"}"#),
        &runs_of(&[S_Q1, S_E1, S_E2], None),
    );
    assert_json(
        "the runs of adhoc-report after the delete",
        &started.list(BOB, r#"{"space":"sandbox","workflow":"adhoc-report"}"#),
        &runs_of(&[S_Q1, S_E1], None),
    );
    assert_json(
        "the active runs of erin after the delete",
        &started.list(ERIN, r#"{"active":true}"#),
        &runs_of(&[S_Q1], None),
    );
    assert_eq!(started.snapshot().run_seed(&q1()), Some(&r_q1()));

    // A workflow with a run that is under way.
    let deleted = started.delete(CAROL, "system", "prune");
    assert_eq!(deleted.0, 200, "the delete of prune: {}", show(&deleted));
    assert_json("S1 after the delete", &started.show(CAROL, &s1()), D_S1);

    // The state: `RUNS` without the two workflows, as 156, DL3 says. The record and the text
    // of each are gone; nothing is said about a paused state after a delete.
    let snapshot = started.snapshot();
    for (space_name, name) in [("sandbox", "adhoc-report"), ("system", "prune")] {
        let (in_space, named) = (space(space_name), workflow(name));
        assert_eq!(snapshot.accepted_workflow(&in_space, &named), None);
        assert_eq!(snapshot.workflow_yaml(&in_space, &named), None);
    }
    assert_workflow(
        &started,
        "team",
        "portal-export",
        (Some(record(AW)), Some(YML), true),
    );
    assert_runs_as_seeded(&started);
}

#[test]
fn case_35_a_pause_and_a_resume_change_nothing_that_the_two_commands_answer() {
    // `portal-export` is paused in the seed.
    let started = start(runs());
    assert_eq!(
        started
            .snapshot()
            .paused_state(&space("team"), &workflow("portal-export")),
        Some(&paused(PP))
    );
    assert_eq!(
        started
            .snapshot()
            .accepted_workflow(&space("sandbox"), &workflow("adhoc-report")),
        Some(&record(AA))
    );
    assert_eq!(
        started
            .snapshot()
            .workflow_yaml(&space("sandbox"), &workflow("adhoc-report")),
        Some(YM2)
    );

    let resumed = started.resume(ALICE, "team", "portal-export");
    assert_eq!(resumed.0, 200, "the resume: {}", show(&resumed));
    // The answers of the cases 32 and 18.
    assert_json("PB after the resume", &started.show(ALICE, &pb()), D_PB);
    assert_json(
        "the runs of portal-export after the resume",
        &started.list(ALICE, r#"{"space":"team","workflow":"portal-export"}"#),
        &runs_of(&[S_PB, S_PA], None),
    );

    // A pause stops no run.
    let paused_now = started.pause(BOB, "sandbox", "adhoc-report");
    assert_eq!(paused_now.0, 200, "the pause: {}", show(&paused_now));
    assert_json("Q1 after the pause", &started.show(BOB, &q1()), D_Q1);
    assert_json(
        "the active runs of sandbox after the pause",
        &started.list(BOB, r#"{"space":"sandbox","active":true}"#),
        &runs_of(&[S_Q1], None),
    );
    assert_eq!(started.snapshot().run_seed(&q1()), Some(&r_q1()));

    // The state: `RUNS` with the two paused states, which 154, W7 fixes.
    started.assert_state(
        &runs()
            .seed
            .paused(recorded("team", "portal-export", false, 0, "alice"))
            .paused(recorded("sandbox", "adhoc-report", true, 0, "bob")),
    );
    assert_runs_as_seeded(&started);
}

#[test]
fn case_36_an_address_without_a_run_is_not_found_with_a_message_that_names_the_run_id() {
    let started = start(runs_u());

    let missing: [(&str, u32, RunRef); 6] = [
        ("an address that no seed has", ALICE, none()),
        (
            "the run id of a run of another workflow",
            ALICE,
            addr("team", "portal-export", xr().run_id.as_str()),
        ),
        (
            "the run id of a run of another space",
            BOB,
            addr("team", "adhoc-report", q1().run_id.as_str()),
        ),
        (
            "a space without runs",
            BOB,
            addr("archive", "adhoc-report", E),
        ),
        (
            "a workflow that the seed does not know",
            ALICE,
            addr("team", "ghost", E),
        ),
        ("the unusable address", ALICE, dead()),
    ];
    for (what, uid, address) in &missing {
        // The form of the message and the run id of the request, and nothing else: no message
        // is compared with a text or with another answer.
        assert_not_found_naming(what, &started.show(*uid, address), address.run_id.as_str());
    }

    started.assert_unchanged();
}

#[test]
fn case_37_a_run_is_shown_in_each_of_the_six_statuses() {
    let started = start(six());

    let statuses = [
        "queued",
        "running",
        "needs_attention",
        "success",
        "failed",
        "cancelled",
    ];
    assert_eq!(SIX_MARKS.len(), statuses.len());
    for (k, status) in statuses.into_iter().enumerate() {
        let answer = started.show(ALICE, &item(k));
        let detail = ok_json(&format!("item({k})"), &answer);
        assert_eq!(detail["run"]["status"], status, "{}", show(&answer));
        assert_eq!(
            detail["run"]["run_id"],
            item(k).run_id.as_str(),
            "{}",
            show(&answer)
        );
    }
    // With the cases 31 and 32 (a run with two requests, one with one, runs of a paused
    // workflow, of a folder-managed and of two API-managed spaces) and 34 and 35, every state
    // in which another run command answers `invalid` or `conflict` is answered 200 here.

    started.assert_unchanged();
}
