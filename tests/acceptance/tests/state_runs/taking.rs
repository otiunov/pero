//! Cases 77 to 83: taking a run that nobody owns, and what the next store finds after a
//! crash (specification, T1 to T4, K1, K2).

use std::fs;
use std::slice;

use pero_contracts::state::{RunStatus, StepStatus};
use pero_state::{ReadStateError, RunStore, Take};

use crate::support::{
    Tmp, changed, created, exists, id_taken, is_file, json, new_run, not_owned, r1, ready, run,
    state, step, storage_failure,
};

#[test]
fn case_77_a_run_is_owned_by_its_creator_and_taken_once_by_a_new_store() {
    let (tmp, store, _new) = created(&["fetch"]);
    let r1 = r1();
    let new_store = tmp.store();

    assert_eq!(ready(store.take_run(&r1)).unwrap(), Take::Owned);

    let before = tmp.tree();
    assert_eq!(ready(new_store.take_run(&r1)).unwrap(), Take::Taken);
    assert_eq!(ready(new_store.take_run(&r1)).unwrap(), Take::Owned);
    assert_eq!(tmp.tree(), before);

    let running = state(&r1, RunStatus::Running);
    let fetch_running = step(&r1, "fetch", StepStatus::Running);
    ready(new_store.write_run_state(&running)).unwrap();
    ready(new_store.write_step_state(&r1, &fetch_running)).unwrap();
    assert_eq!(ready(new_store.run_state(&r1)).unwrap(), Some(running));
    assert_eq!(ready(new_store.step_states(&r1)).unwrap(), [fetch_running]);
}

#[test]
fn case_78_a_finished_run_and_a_run_that_never_existed_are_not_active() {
    let (tmp, store, _new) = created(&["fetch"]);
    let r1 = r1();
    let never_created = run("team", "portal-export", "2026-12-10T03-00-03Z_0001");
    ready(store.write_run_state(&state(&r1, RunStatus::Success))).unwrap();
    let before = tmp.tree();

    assert_eq!(ready(store.take_run(&r1)).unwrap(), Take::NotActive);
    assert_eq!(
        ready(store.take_run(&never_created)).unwrap(),
        Take::NotActive
    );

    assert_eq!(tmp.tree(), before);
}

#[test]
fn case_79_a_marker_whose_run_has_no_run_json_is_a_leftover_and_is_removed() {
    let (tmp, _store, new) = created(&["fetch"]);
    let r1 = r1();
    fs::remove_file(format!("{}/run.json", tmp.dir(&r1))).unwrap();
    let new_store = tmp.store();

    assert_eq!(
        ready(new_store.active_runs()).unwrap(),
        slice::from_ref(&r1)
    );
    assert_eq!(ready(new_store.run_state(&r1)).unwrap(), None);

    let before = tmp.tree();
    assert_eq!(ready(new_store.take_run(&r1)).unwrap(), Take::Leftover);
    let after = tmp.tree();
    assert_eq!(changed(&before, &after), [tmp.name(&tmp.marker(&r1))]);
    assert!(!exists(&tmp.marker(&r1)));

    assert_eq!(ready(new_store.take_run(&r1)).unwrap(), Take::NotActive);
    assert!(ready(new_store.active_runs()).unwrap().is_empty());
    not_owned(
        ready(new_store.write_run_state(&state(&r1, RunStatus::Running))),
        &r1,
    );
    id_taken(ready(new_store.create_run(&new)), &r1);
    assert_eq!(tmp.tree(), after);
}

#[test]
fn case_80_a_marker_without_a_run_folder_is_a_leftover_and_nothing_is_created() {
    let tmp = Tmp::new();
    let root = tmp.root();
    let r1 = r1();
    fs::create_dir(root).unwrap();
    fs::create_dir(format!("{root}/active")).unwrap();
    fs::write(tmp.marker(&r1), b"{}").unwrap();
    let store = tmp.store();

    assert_eq!(ready(store.active_runs()).unwrap(), slice::from_ref(&r1));
    assert_eq!(ready(store.take_run(&r1)).unwrap(), Take::Leftover);

    assert!(!exists(&tmp.marker(&r1)));
    assert!(!exists(&format!("{root}/runs")));
}

#[test]
fn case_81_a_finished_state_with_a_marker_is_taken_and_ended_by_writing_the_state_again() {
    let (tmp, _store, _new) = created(&[]);
    let r1 = r1();
    let done = state(&r1, RunStatus::Success);
    fs::write(format!("{}/run.json", tmp.dir(&r1)), json(&done)).unwrap();
    let new_store = tmp.store();

    assert_eq!(
        ready(new_store.active_runs()).unwrap(),
        slice::from_ref(&r1)
    );
    assert_eq!(ready(new_store.take_run(&r1)).unwrap(), Take::Taken);
    assert_eq!(ready(new_store.run_state(&r1)).unwrap(), Some(done.clone()));
    ready(new_store.write_run_state(&done)).unwrap();
    assert!(ready(new_store.active_runs()).unwrap().is_empty());
    assert_eq!(ready(new_store.take_run(&r1)).unwrap(), Take::NotActive);

    assert!(!exists(&tmp.marker(&r1)));
}

#[test]
fn case_82_a_run_with_a_damaged_run_state_is_taken_and_a_write_repairs_it() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let r1 = r1();
    let r2 = run("team", "portal-export", "2026-12-10T03-00-03Z_0001");
    ready(store.create_run(&new_run(&r1, &[]))).unwrap();
    ready(store.create_run(&new_run(&r2, &[]))).unwrap();
    let run_file_1 = format!("{}/run.json", tmp.dir(&r1));
    let run_file_2 = format!("{}/run.json", tmp.dir(&r2));
    fs::write(&run_file_1, b"").unwrap();
    fs::remove_file(&run_file_2).unwrap();
    fs::create_dir(&run_file_2).unwrap();
    let new_store = tmp.store();
    let failed = state(&r1, RunStatus::Failed);

    assert_eq!(ready(new_store.take_run(&r1)).unwrap(), Take::Taken);
    let damaged = ready(new_store.run_state(&r1));
    assert!(
        matches!(&damaged, Err(ReadStateError::Document { path, .. }) if *path == run_file_1),
        "{damaged:?}"
    );
    ready(new_store.write_run_state(&failed)).unwrap();
    assert_eq!(ready(new_store.run_state(&r1)).unwrap(), Some(failed));
    assert!(!exists(&tmp.marker(&r1)));

    assert_eq!(ready(new_store.take_run(&r2)).unwrap(), Take::Taken);
}

#[test]
fn case_83_a_path_that_cannot_be_looked_at_fails_the_take_and_nothing_is_owned() {
    let r1 = r1();

    // The first folder: a file in place of the folder `active`.
    let first = Tmp::new();
    fs::create_dir(first.root()).unwrap();
    fs::write(format!("{}/active", first.root()), b"x").unwrap();
    let store = first.store();

    let failure = storage_failure(ready(store.take_run(&r1)));

    assert_eq!(failure, ("Inspect", first.marker(&r1)));

    // The second folder: a marker, and a file in place of the folder `runs`.
    let second = Tmp::new();
    let root = second.root();
    fs::create_dir(root).unwrap();
    fs::create_dir(format!("{root}/active")).unwrap();
    fs::write(format!("{root}/runs"), b"x").unwrap();
    fs::write(second.marker(&r1), b"").unwrap();
    let store = second.store();
    let before = second.tree();

    for _ in 0..2 {
        let failure = storage_failure(ready(store.take_run(&r1)));
        assert_eq!(
            failure,
            ("Inspect", format!("{}/run.json", second.dir(&r1)))
        );
    }

    assert!(is_file(&second.marker(&r1)));
    assert_eq!(second.tree(), before);
}
