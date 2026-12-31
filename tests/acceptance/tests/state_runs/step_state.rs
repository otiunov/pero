//! Cases 43 to 49: writing a step state (specification, W7 to W10).
//!
//! “As case 43 before its action” is `created(&["fetch", "publish"])`: a store that created
//! `R1` with the steps `fetch` and `publish`.

use std::fs;

use pero_contracts::state::{Attempt, StepStatus, WriteError};
use pero_state::{RunStore, WriteStateError};

use crate::support::{
    OTHER_ID, changed, created, format_2, is_file, is_folder, json, keys_of, names_in, not_owned,
    other, r1, ready, run, step, step_key, storage_failure, ts,
};

#[test]
fn case_43_a_step_state_replaces_state_json_and_nothing_else() {
    let (tmp, store, _new) = created(&["fetch", "publish"]);
    let r1 = r1();
    let state_file = format!("{}/steps/fetch/state.json", tmp.dir(&r1));
    let mut s = step(&r1, "fetch", StepStatus::Running);
    s.attempts.push(Attempt {
        number: 1,
        started_at: ts("2026-12-10T03:01:05.300Z"),
        ended_at: None,
        exit_code: None,
        signal: None,
        reason: None,
        detail: None,
        process: None,
        log_stop: None,
    });
    let before = tmp.tree();

    ready(store.write_step_state(&r1, &s)).unwrap();

    assert_eq!(fs::read(&state_file).unwrap(), json(&s));
    assert_eq!(changed(&before, &tmp.tree()), [tmp.name(&state_file)]);
    assert_eq!(
        ready(store.step_state(&r1, &step_key("fetch"))).unwrap(),
        Some(s)
    );
}

#[test]
fn case_44_a_key_without_a_state_gets_its_folder_and_its_state() {
    let (tmp, store, new) = created(&["fetch", "publish"]);
    let r1 = r1();
    let folder = format!("{}/steps/on_failure.0", tmp.dir(&r1));
    let h = step(&r1, "on_failure.0", StepStatus::Running);
    let before = tmp.tree();

    ready(store.write_step_state(&r1, &h)).unwrap();

    assert!(is_folder(&folder));
    assert_eq!(names_in(&folder), ["state.json"]);
    assert_eq!(fs::read(format!("{folder}/state.json")).unwrap(), json(&h));
    assert_eq!(
        changed(&before, &tmp.tree()),
        [tmp.name(&folder), tmp.name(&format!("{folder}/state.json"))]
    );
    assert_eq!(
        ready(store.step_state(&r1, &step_key("on_failure.0"))).unwrap(),
        Some(h.clone())
    );
    let listed = ready(store.step_states(&r1)).unwrap();
    assert_eq!(keys_of(&listed), ["fetch", "publish", "on_failure.0"]);
    assert_eq!(listed, [new.steps[0].clone(), new.steps[1].clone(), h]);
}

#[test]
fn case_45_a_step_state_of_another_run_is_refused_before_the_ownership_is_checked() {
    let (tmp, store, _new) = created(&["fetch", "publish"]);
    let r1 = r1();
    let new_store = tmp.store();
    let foreign = step(&other(), "fetch", StepStatus::Running);
    let before = tmp.tree();

    for (name, store) in [("the first store", &store), ("a new store", &new_store)] {
        let error = ready(store.write_step_state(&r1, &foreign)).unwrap_err();
        assert!(
            matches!(
                &error,
                WriteStateError::StepMismatch { run, step, found }
                    if *run == r1 && *step == step_key("fetch") && found.as_str() == OTHER_ID
            ),
            "{name}: {error:?}"
        );
        assert_eq!(
            error.to_string(),
            "the state of the step fetch names the run 2026-12-10T03-00-02Z_aaaa, not the run \
             2026-12-10T03-00-02Z_k7f2",
            "{name}"
        );
        assert_eq!(tmp.tree(), before, "{name}");
    }
}

#[test]
fn case_46_a_step_state_is_written_only_by_the_store_that_owns_the_run() {
    let (tmp, store, _new) = created(&["fetch", "publish"]);
    let r1 = r1();
    let new_store = tmp.store();
    let never_created = run("team", "portal-export", "2026-12-10T03-00-03Z_0001");
    let before = tmp.tree();

    not_owned(
        ready(new_store.write_step_state(&r1, &step(&r1, "fetch", StepStatus::Running))),
        &r1,
    );
    assert_eq!(tmp.tree(), before);

    not_owned(
        ready(store.write_step_state(
            &never_created,
            &step(&never_created, "fetch", StepStatus::Running),
        )),
        &never_created,
    );
    assert_eq!(tmp.tree(), before);
}

#[test]
fn case_47_a_step_state_of_another_format_is_refused() {
    let (tmp, store, _new) = created(&["fetch", "publish"]);
    let r1 = r1();
    let mut wrong = step(&r1, "fetch", StepStatus::Running);
    wrong.format = format_2();
    let before = tmp.tree();

    let error = ready(store.write_step_state(&r1, &wrong)).unwrap_err();

    assert!(
        matches!(
            &error,
            WriteStateError::Encode {
                run,
                source: WriteError::WrongFormat { kind: "step state", .. }
            } if *run == r1
        ),
        "{error:?}"
    );
    assert_eq!(tmp.tree(), before);
}

#[test]
fn case_48_the_steps_folder_is_made_again_when_it_is_missing() {
    let (tmp, store, _new) = created(&[]);
    let r1 = r1();
    let steps = format!("{}/steps", tmp.dir(&r1));
    fs::remove_dir(&steps).unwrap();
    let s = step(&r1, "fetch", StepStatus::Waiting);

    ready(store.write_step_state(&r1, &s)).unwrap();

    assert!(is_folder(&steps));
    assert!(is_folder(&format!("{steps}/fetch")));
    assert_eq!(
        fs::read(format!("{steps}/fetch/state.json")).unwrap(),
        json(&s)
    );
    assert_eq!(ready(store.step_states(&r1)).unwrap(), [s]);
}

#[test]
fn case_49_what_stands_in_the_way_of_a_step_state_fails_the_write_and_the_read() {
    let (tmp, store, _new) = created(&["fetch"]);
    let r1 = r1();
    let steps = format!("{}/steps", tmp.dir(&r1));
    let fetch_state = format!("{steps}/fetch/state.json");
    let publish_state = format!("{steps}/publish/state.json");
    fs::remove_file(&fetch_state).unwrap();
    fs::create_dir(&fetch_state).unwrap();
    fs::write(format!("{steps}/publish"), b"x").unwrap();
    let before = tmp.tree();

    let failure = storage_failure(ready(
        store.write_step_state(&r1, &step(&r1, "fetch", StepStatus::Running)),
    ));
    assert_eq!(failure, ("Write", fetch_state.clone()));

    let failure = storage_failure(ready(
        store.write_step_state(&r1, &step(&r1, "publish", StepStatus::Running)),
    ));
    assert_eq!(failure, ("Write", publish_state.clone()));

    // What was made by hand is still there, and nothing else changed.
    assert!(is_folder(&fetch_state));
    assert!(is_file(&format!("{steps}/publish")));
    assert_eq!(fs::read(format!("{steps}/publish")).unwrap(), b"x");
    assert_eq!(tmp.tree(), before);

    let failure = storage_failure(ready(store.step_state(&r1, &step_key("publish"))));
    assert_eq!(failure, ("Read", publish_state));

    let failure = storage_failure(ready(store.step_states(&r1)));
    assert_eq!(failure, ("Read", fetch_state));
}
