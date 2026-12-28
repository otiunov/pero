//! Cases 34 to 42: writing the run state (specification, W1 to W6, W9, W10, and M6).
//!
//! “As case 34 before its action” is `created(&["fetch"])`: a store that created `R1` with
//! the step `fetch`.

use std::error::Error;
use std::fs;

use pero_contracts::state::{RunStatus, StepStatus, WriteError};
use pero_state::{RunStore, Take, WriteStateError};

use crate::support::{
    Tmp, YAML, changed, created, exists, format_2, is_file, is_folder, json, names_in, new_run,
    not_owned, r1, ready, run, state, step, storage_failure,
};

#[test]
fn case_34_a_state_that_is_not_finished_replaces_run_json_and_keeps_the_marker() {
    let (tmp, store, _new) = created(&["fetch"]);
    let r1 = r1();
    let run_file = format!("{}/run.json", tmp.dir(&r1));

    for status in [
        RunStatus::Running,
        RunStatus::NeedsAttention,
        RunStatus::Running,
        RunStatus::Queued,
    ] {
        let next = state(&r1, status);
        let before = tmp.tree();

        ready(store.write_run_state(&next)).unwrap();

        assert_eq!(fs::read(&run_file).unwrap(), json(&next), "{status:?}");
        assert_eq!(ready(store.run_state(&r1)).unwrap(), Some(next));
        assert!(is_file(&tmp.marker(&r1)), "{status:?}");
        assert_eq!(
            changed(&before, &tmp.tree()),
            [tmp.name(&run_file)],
            "{status:?}"
        );
    }
}

#[test]
fn case_35_a_store_that_does_not_own_the_run_does_not_write_it_and_reads_it() {
    let (tmp, _store, new) = created(&["fetch"]);
    let r1 = r1();
    let new_store = tmp.store();
    let before = tmp.tree();

    let error = not_owned(
        ready(new_store.write_run_state(&state(&r1, RunStatus::Running))),
        &r1,
    );

    assert_eq!(
        error.to_string(),
        "the run 2026-12-10T03-00-02Z_k7f2 of the workflow portal-export in the space team is \
         not owned by this store"
    );
    assert!(error.source().is_none());
    assert_eq!(tmp.tree(), before);
    assert_eq!(ready(new_store.run_state(&r1)).unwrap(), Some(new.state));
}

#[test]
fn case_36_a_run_that_never_existed_is_not_owned_and_nothing_is_created() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let r1 = r1();

    not_owned(
        ready(store.write_run_state(&state(&r1, RunStatus::Running))),
        &r1,
    );
    not_owned(
        ready(store.write_step_state(&r1, &step(&r1, "fetch", StepStatus::Waiting))),
        &r1,
    );

    assert!(!exists(tmp.root()));
    assert!(tmp.tree().is_empty());
}

#[test]
fn case_37_a_state_of_another_format_is_refused_after_the_check_of_the_ownership() {
    let (tmp, store, _new) = created(&["fetch"]);
    let r1 = r1();
    let new_store = tmp.store();
    let mut wrong = state(&r1, RunStatus::Running);
    wrong.format = format_2();
    let before = tmp.tree();

    let error = ready(store.write_run_state(&wrong)).unwrap_err();

    assert!(
        matches!(
            &error,
            WriteStateError::Encode {
                run,
                source: WriteError::WrongFormat { kind: "run state", .. }
            } if *run == r1
        ),
        "{error:?}"
    );
    assert_eq!(tmp.tree(), before);
    assert_eq!(ready(store.take_run(&r1)).unwrap(), Take::Owned);

    // The ownership is checked first.
    not_owned(ready(new_store.write_run_state(&wrong)), &r1);
    assert_eq!(tmp.tree(), before);
}

#[test]
fn case_38_a_finished_state_ends_the_run_removes_its_marker_and_the_run_stays_readable() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let runs = [
        (r1(), RunStatus::Success),
        (
            run("team", "portal-export", "2026-12-10T03-00-03Z_0001"),
            RunStatus::Failed,
        ),
        (
            run("team", "portal-export", "2026-12-10T03-00-04Z_0002"),
            RunStatus::Cancelled,
        ),
    ];
    for (r, _) in &runs {
        ready(store.create_run(&new_run(r, &["fetch"]))).unwrap();
    }

    for (r, status) in &runs {
        let done = state(r, *status);
        ready(store.write_run_state(&done)).unwrap();
        assert_eq!(
            fs::read(format!("{}/run.json", tmp.dir(r))).unwrap(),
            json(&done),
            "{status:?}"
        );
        assert!(!exists(&tmp.marker(r)), "{status:?}");
    }
    let active = format!("{}/active", tmp.root());
    assert!(is_folder(&active));
    assert!(names_in(&active).is_empty());
    assert!(ready(store.active_runs()).unwrap().is_empty());

    for (r, status) in &runs {
        let done = state(r, *status);
        let created = new_run(r, &["fetch"]);
        let before = tmp.tree();

        assert!(ready(store.active_runs()).unwrap().is_empty());
        assert_eq!(ready(store.take_run(r)).unwrap(), Take::NotActive);
        not_owned(ready(store.write_run_state(&done)), r);
        not_owned(
            ready(store.write_step_state(r, &step(r, "fetch", StepStatus::Failed))),
            r,
        );
        assert_eq!(ready(store.run_state(r)).unwrap(), Some(done));
        assert_eq!(
            ready(store.run_context(r)).unwrap(),
            Some(created.context.clone())
        );
        assert_eq!(ready(store.workflow_copy(&created.context)).unwrap(), YAML);
        assert_eq!(ready(store.step_states(r)).unwrap(), created.steps);

        assert_eq!(tmp.tree(), before, "{status:?}");
    }
}

#[test]
fn case_39_a_marker_that_is_already_gone_does_not_fail_the_finished_state() {
    let (tmp, store, _new) = created(&["fetch"]);
    let r1 = r1();
    fs::remove_file(tmp.marker(&r1)).unwrap();

    ready(store.write_run_state(&state(&r1, RunStatus::Success))).unwrap();

    assert_eq!(ready(store.take_run(&r1)).unwrap(), Take::NotActive);
}

#[test]
fn case_40_a_marker_that_cannot_be_removed_keeps_the_run_owned_until_the_call_is_repeated() {
    let (tmp, store, _new) = created(&["fetch"]);
    let r1 = r1();
    let marker_file = tmp.marker(&r1);
    fs::remove_file(&marker_file).unwrap();
    fs::create_dir(&marker_file).unwrap();
    let done = state(&r1, RunStatus::Success);

    let failure = storage_failure(ready(store.write_run_state(&done)));

    assert_eq!(failure, ("Remove", marker_file.clone()));
    assert_eq!(ready(store.run_state(&r1)).unwrap(), Some(done.clone()));
    assert_eq!(ready(store.take_run(&r1)).unwrap(), Take::Owned);

    fs::remove_dir(&marker_file).unwrap();
    ready(store.write_run_state(&done)).unwrap();
    assert_eq!(ready(store.take_run(&r1)).unwrap(), Take::NotActive);
    assert_eq!(ready(store.run_state(&r1)).unwrap(), Some(done));
}

#[test]
fn case_41_no_write_creates_a_run_folder_that_is_gone() {
    let (tmp, store, _new) = created(&["fetch"]);
    let r1 = r1();
    let dir = tmp.dir(&r1);
    fs::rename(&dir, tmp.path().join("moved")).unwrap();
    let before = tmp.tree();

    let failure = storage_failure(ready(
        store.write_run_state(&state(&r1, RunStatus::Running)),
    ));
    assert_eq!(failure, ("Write", format!("{dir}/run.json")));
    assert_eq!(tmp.tree(), before);

    let failure = storage_failure(ready(
        store.write_step_state(&r1, &step(&r1, "fetch", StepStatus::Running)),
    ));
    assert_eq!(failure, ("CreateFolder", format!("{dir}/steps")));
    assert_eq!(tmp.tree(), before);

    assert!(!exists(&dir));
    assert_eq!(ready(store.take_run(&r1)).unwrap(), Take::Owned);
}

#[test]
fn case_42_a_folder_in_place_of_run_json_fails_the_write_and_stays() {
    let (tmp, store, _new) = created(&["fetch"]);
    let r1 = r1();
    let run_file = format!("{}/run.json", tmp.dir(&r1));
    fs::remove_file(&run_file).unwrap();
    fs::create_dir(&run_file).unwrap();
    let before = tmp.tree();

    let failure = storage_failure(ready(
        store.write_run_state(&state(&r1, RunStatus::Running)),
    ));

    assert_eq!(failure, ("Write", run_file.clone()));
    assert!(is_folder(&run_file));
    assert_eq!(tmp.tree(), before);
    assert_eq!(ready(store.take_run(&r1)).unwrap(), Take::Owned);
}
