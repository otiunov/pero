//! Cases 34 to 42: `workflow_pause` and `workflow_resume` in every cell of their rows of the
//! workflow table of 016 (specification, W5 and W7 to W9, with G3 and G7).
//!
//! `R`, `A` and `P` are the three requests of the test cases: `portal-export` of `team`,
//! which is folder-managed and paused by `carol`; `adhoc-report` of `sandbox`, which is
//! API-managed, has no schedule and no paused state, in a space whose schedules are off by
//! default; and `prune` of `system`, which has a schedule and no paused state.

use pero_contracts::api::{WorkflowDetail, WorkflowShowRequest, decode_response};
use serde_json::Value;

use crate::support::{
    A, ALICE, BOB, CAROL, P, R, assert_exactly, assert_is, assert_json, base, json, list_of, more,
    no_workflow, ok_json, record, recorded, space, start, with_schedule, workflow,
};
use crate::values::{AW, D_PORTAL, S_ADHOC, S_ADHOC_TEAM, S_PORTAL, S_PRUNE, S_TIDY, YML};

#[test]
fn case_34_a_resume_records_the_time_of_the_clock_and_the_name_of_the_caller() {
    let started = start(base());
    started.at(100);

    assert_json(
        "workflow_resume of portal-export by alice",
        &started.call(ALICE, "workflow_resume", R),
        &with_schedule(
            S_PORTAL,
            r#"{"definition":{"cron":"0 3 * * *","timezone":"Europe/Warsaw"},"paused":false,"changed":{"at":"2026-12-25T03:01:40.000Z","by":{"kind":"user","name":"alice"}},"active":true}"#,
        ),
    );
    started.assert_state(&base().paused(recorded("team", "portal-export", false, 100, "alice")));
}

#[test]
fn case_35_a_pause_of_a_paused_workflow_succeeds_and_records_nothing() {
    let started = start(base());
    started.at(100);

    // The first text of 016, Ex15: the workflow was paused by carol on the 10th, and the
    // answer still names her and that time.
    let by_alice = started.call(ALICE, "workflow_pause", R);
    assert_exactly(
        "workflow_pause of portal-export by alice",
        &by_alice,
        S_PORTAL,
    );
    started.assert_unchanged();

    assert_is(
        "workflow_pause of portal-export by carol",
        &started.call(CAROL, "workflow_pause", R),
        &by_alice,
    );
    started.assert_unchanged();
}

#[test]
fn case_36_a_pause_records_a_state_also_when_the_default_of_the_space_already_pauses() {
    let started = start(base());
    started.at(100);

    assert_json(
        "workflow_pause of adhoc-report by bob",
        &started.call(BOB, "workflow_pause", A),
        &with_schedule(
            S_ADHOC,
            r#"{"paused":true,"changed":{"at":"2026-12-25T03:01:40.000Z","by":{"kind":"user","name":"bob"}},"active":false}"#,
        ),
    );
    started.assert_state(&base().paused(recorded("sandbox", "adhoc-report", true, 100, "bob")));
}

#[test]
fn case_37_a_resume_records_a_state_also_when_the_default_of_the_space_already_runs() {
    let started = start(base());
    started.at(100);

    assert_json(
        "workflow_resume of prune by carol",
        &started.call(CAROL, "workflow_resume", P),
        &with_schedule(
            S_PRUNE,
            r#"{"definition":{"cron":"30 2 * * *"},"paused":false,"changed":{"at":"2026-12-25T03:01:40.000Z","by":{"kind":"user","name":"carol"}},"active":true}"#,
        ),
    );
    started.assert_state(&base().paused(recorded("system", "prune", false, 100, "carol")));
}

#[test]
fn case_38_a_pause_of_a_workflow_that_runs_on_its_schedule_switches_it_off() {
    let started = start(base());
    started.at(100);

    assert_json(
        "workflow_pause of prune by carol",
        &started.call(CAROL, "workflow_pause", P),
        &with_schedule(
            S_PRUNE,
            r#"{"definition":{"cron":"30 2 * * *"},"paused":true,"changed":{"at":"2026-12-25T03:01:40.000Z","by":{"kind":"user","name":"carol"}},"active":false}"#,
        ),
    );
    started.assert_state(&base().paused(recorded("system", "prune", true, 100, "carol")));
}

#[test]
fn case_39_a_command_that_asks_for_what_the_last_one_set_keeps_its_time_and_its_name() {
    const BY_BOB_AT_1: &str = r#"{"paused":true,"changed":{"at":"2026-12-25T03:00:01.000Z","by":{"kind":"user","name":"bob"}},"active":false}"#;
    const BY_CAROL_AT_3: &str = r#"{"paused":false,"changed":{"at":"2026-12-25T03:00:03.000Z","by":{"kind":"user","name":"carol"}},"active":false}"#;
    const BY_BOB_AT_5: &str = r#"{"paused":true,"changed":{"at":"2026-12-25T03:00:05.000Z","by":{"kind":"user","name":"bob"}},"active":false}"#;

    let started = start(base());
    let (sandbox, adhoc) = (space("sandbox"), workflow("adhoc-report"));

    // The time of the call, the caller, the command, the `schedule` of the answer, and the
    // state after the call: `paused`, the second of `changed_at` and the name in `changed_by`.
    let rows = [
        (1, BOB, "workflow_pause", BY_BOB_AT_1, (true, 1, "bob")),
        // Nothing is recorded: the state is the one of the row above.
        (2, CAROL, "workflow_pause", BY_BOB_AT_1, (true, 1, "bob")),
        (
            3,
            CAROL,
            "workflow_resume",
            BY_CAROL_AT_3,
            (false, 3, "carol"),
        ),
        // Nothing is recorded: the state is the one of the row above.
        (
            4,
            BOB,
            "workflow_resume",
            BY_CAROL_AT_3,
            (false, 3, "carol"),
        ),
        (5, BOB, "workflow_pause", BY_BOB_AT_5, (true, 5, "bob")),
    ];
    for (time, uid, name, schedule, (is_paused, at, by)) in rows {
        let what = format!("{name} at T({time}) by the user id {uid}");
        started.at(time);
        assert_json(
            &what,
            &started.call(uid, name, A),
            &with_schedule(S_ADHOC, schedule),
        );
        let state = recorded("sandbox", "adhoc-report", is_paused, at, by);
        assert_eq!(
            started.stub.snapshot().paused_state(&sandbox, &adhoc),
            Some(&state),
            "{what}"
        );
        // W9: nothing but the paused state of this one workflow has changed.
        started.assert_state(&base().paused(state));
    }

    started.assert_state(&base().paused(recorded("sandbox", "adhoc-report", true, 5, "bob")));
}

#[test]
fn case_40_a_workflow_without_a_schedule_to_pause_is_paused_and_resumed_all_the_same() {
    // A workflow whose file has no schedule.
    let started = start(base());
    started.at(100);
    assert_json(
        "workflow_resume of adhoc-report by bob",
        &started.call(BOB, "workflow_resume", A),
        &with_schedule(
            S_ADHOC,
            r#"{"paused":false,"changed":{"at":"2026-12-25T03:01:40.000Z","by":{"kind":"user","name":"bob"}},"active":false}"#,
        ),
    );
    started.assert_state(&base().paused(recorded("sandbox", "adhoc-report", false, 100, "bob")));

    // A workflow whose file switches its schedule off.
    const Y: &str = r#"{"space":"team","workflow":"tidy"}"#;
    let started = start(more());
    started.at(7);
    assert_json(
        "workflow_pause of tidy by alice",
        &started.call(ALICE, "workflow_pause", Y),
        &with_schedule(
            S_TIDY,
            r#"{"definition":{"cron":"15 4 * * 1","enabled":false},"paused":true,"changed":{"at":"2026-12-25T03:00:07.000Z","by":{"kind":"user","name":"alice"}},"active":false}"#,
        ),
    );
    started.assert_state(&more().paused(recorded("team", "tidy", true, 7, "alice")));

    started.at(8);
    assert_json(
        "workflow_resume of tidy by alice",
        &started.call(ALICE, "workflow_resume", Y),
        &with_schedule(
            S_TIDY,
            r#"{"definition":{"cron":"15 4 * * 1","enabled":false},"paused":false,"changed":{"at":"2026-12-25T03:00:08.000Z","by":{"kind":"user","name":"alice"}},"active":false}"#,
        ),
    );
    started.assert_state(&more().paused(recorded("team", "tidy", false, 8, "alice")));
}

#[test]
fn case_41_a_pause_and_a_resume_of_a_workflow_that_the_space_does_not_have_are_not_found() {
    let started = start(base());
    started.at(100);

    let missing = [
        (ALICE, "workflow_pause", "team", "nope"),
        (ALICE, "workflow_resume", "team", "nope"),
        // The workflow exists in `sandbox` only.
        (ALICE, "workflow_pause", "team", "adhoc-report"),
        (BOB, "workflow_resume", "archive", "portal-export"),
    ];
    for (uid, name, in_space, of_workflow) in missing {
        assert_is(
            &format!("{name} of {of_workflow} in {in_space}"),
            &started.call(
                uid,
                name,
                &format!(r#"{{"space":"{in_space}","workflow":"{of_workflow}"}}"#),
            ),
            &no_workflow(of_workflow, in_space),
        );
    }
    started.assert_unchanged();
}

#[test]
fn case_42_a_resume_changes_nothing_but_the_paused_state_of_the_one_workflow() {
    let started = start(more());
    started.at(100);

    let before = ok_json(
        "workflow_list before the resume",
        &started.call(CAROL, "workflow_list", "{}"),
    );
    assert_eq!(
        before,
        json(&list_of(&[
            S_ADHOC,
            S_PRUNE,
            S_ADHOC_TEAM,
            S_PORTAL,
            S_TIDY
        ]))
    );

    let resumed = ok_json(
        "workflow_resume of portal-export by alice",
        &started.call(ALICE, "workflow_resume", R),
    );

    // Only the fourth summary differs from the list before, and it is the answer of the resume.
    let after = ok_json(
        "workflow_list after the resume",
        &started.call(CAROL, "workflow_list", "{}"),
    );
    let entries = |list: &Value| -> Vec<Value> {
        match list.get("workflows").and_then(Value::as_array) {
            Some(entries) => entries.clone(),
            None => panic!("{list} has no list of workflows"),
        }
    };
    let (was, is) = (entries(&before), entries(&after));
    assert_eq!(is.len(), 5, "{after}");
    for place in [0, 1, 2, 4] {
        assert_eq!(is[place], was[place], "the summary at the place {place}");
    }
    assert_eq!(is[3], resumed);
    assert_ne!(is[3], was[3]);

    // The record, the definition and the text of the workflow are as they were.
    let shown = started.call(BOB, "workflow_show", R);
    let shown_json = ok_json("workflow_show of portal-export by bob", &shown);
    let expected = json(D_PORTAL);
    assert_eq!(shown_json.get("summary"), Some(&resumed));
    assert_eq!(shown_json.get("definition"), expected.get("definition"));
    assert_eq!(shown_json.get("yaml"), expected.get("yaml"));
    let detail: WorkflowDetail = match decode_response::<WorkflowShowRequest>(shown.0, &shown.1) {
        Ok(detail) => detail,
        Err(error) => panic!("the answer is no detail of a workflow: {error}"),
    };
    assert_eq!(detail.yaml, YML);

    let snapshot = started.stub.snapshot();
    let (team, portal) = (space("team"), workflow("portal-export"));
    assert_eq!(
        snapshot.accepted_workflow(&team, &portal),
        Some(&record(AW))
    );
    assert_eq!(snapshot.workflow_yaml(&team, &portal), Some(YML));

    started.assert_state(&more().paused(recorded("team", "portal-export", false, 100, "alice")));
}
