//! Cases 14 to 31: creating a run (specification, N1 to N9, and what the next calls find
//! after a creation that failed).
//!
//! Case 24 asks that a refused new run changes nothing. It is checked twice: `refused` compares
//! the tree around every such call of the cases 18 to 23, and the test of case 24 goes through
//! all of them on one store.

use std::error::Error;
use std::fs;
use std::path::Path;
use std::slice;

use pero_acceptance::StateDocs;
use pero_contracts::ContentHash;
use pero_contracts::state::{RunContext, RunStatus, StateFile, StepStatus, WriteError};
use pero_state::{CreateRunError, FileStore, NewRun, RunStore, Take};

use crate::support::{
    OTHER_ID, R1_ID, Tmp, Tree, YAML, chain, context, created, exists, format_2, id_taken, is_file,
    is_folder, json, keys_of, marker, names_in, new_run, not_owned, other, r1, ready, run, state,
    step, step_key, storage_failure,
};

/// `create_run` for a new run that the values of N2 or N3 refuse. Returns the error, after the
/// check of case 24: the call changed nothing.
fn refused(tmp: &Tmp, store: &FileStore, new: &NewRun) -> CreateRunError {
    let before = tmp.tree();
    let error = match ready(store.create_run(new)) {
        Ok(()) => panic!("the run was created: {new:?}"),
        Err(error) => error,
    };
    assert_eq!(
        tmp.tree(),
        before,
        "a refused new run changed the folder: {error:?}"
    );
    error
}

/// `YAML` with one more byte, a line feed.
fn longer_yaml() -> Vec<u8> {
    let mut bytes = YAML.to_vec();
    bytes.push(b'\n');
    bytes
}

/// Case 18: new runs for `R1` whose state is finished, with their statuses.
fn finished_runs() -> Vec<(NewRun, RunStatus)> {
    [RunStatus::Success, RunStatus::Failed, RunStatus::Cancelled]
        .into_iter()
        .map(|status| {
            let mut new = new_run(&r1(), &[]);
            new.state = state(&r1(), status);
            (new, status)
        })
        .collect()
}

/// Case 19: new runs for `R1` whose context names another space, another workflow and another
/// run id.
fn runs_with_the_context_of_another_run() -> Vec<NewRun> {
    [
        run("sandbox", "portal-export", R1_ID),
        run("team", "other", R1_ID),
        other(),
    ]
    .iter()
    .map(|elsewhere| {
        let mut new = new_run(&r1(), &[]);
        new.context = context(elsewhere, YAML);
        new
    })
    .collect()
}

/// Case 20: a new run for `R1` with a step state of the run `OTHER`, and one with two states
/// for the step `fetch`.
fn runs_with_wrong_steps() -> (NewRun, NewRun) {
    let r1 = r1();
    let mut mismatch = new_run(&r1, &[]);
    mismatch.steps = vec![
        step(&r1, "fetch", StepStatus::Waiting),
        step(&other(), "publish", StepStatus::Waiting),
    ];
    let duplicate = new_run(&r1, &["fetch", "publish", "fetch"]);
    (mismatch, duplicate)
}

/// Case 21: a new run for `R1` whose workflow is one byte longer than its context says.
fn run_with_a_longer_workflow() -> NewRun {
    let mut new = new_run(&r1(), &[]);
    new.workflow = longer_yaml();
    new
}

/// Case 22: new runs for `R1` with a document of the format 2, and the kind of the document
/// that is refused.
fn runs_with_another_format() -> Vec<(NewRun, &'static str)> {
    let r1 = r1();
    let mut wrong_context = new_run(&r1, &["fetch"]);
    wrong_context.context.format = format_2();
    let mut wrong_step = new_run(&r1, &["fetch"]);
    wrong_step.steps[0].format = format_2();
    let mut wrong_state = new_run(&r1, &["fetch"]);
    wrong_state.state.format = format_2();
    let mut wrong_twice = new_run(&r1, &["fetch"]);
    wrong_twice.context.format = format_2();
    wrong_twice.state.format = format_2();
    vec![
        (wrong_context, "run context"),
        (wrong_step, "step state"),
        (wrong_state, "run state"),
        (wrong_twice, "run context"),
    ]
}

/// Case 23: a new run for `R1` that is wrong in every way, and what it is after each of its
/// six corrections. The last one is right.
fn stages_of_one_new_run() -> Vec<NewRun> {
    let r1 = r1();
    let mut new = NewRun {
        state: state(&r1, RunStatus::Success),
        context: RunContext {
            format: format_2(),
            ..context(&run("sandbox", "portal-export", R1_ID), YAML)
        },
        workflow: longer_yaml(),
        steps: vec![
            step(&r1, "fetch", StepStatus::Waiting),
            step(&other(), "publish", StepStatus::Waiting),
            step(&r1, "fetch", StepStatus::Waiting),
        ],
    };
    let mut stages = vec![new.clone()];

    new.state.status = RunStatus::Queued;
    new.state.ended_at = None;
    stages.push(new.clone());

    new.context.space = r1.space.clone();
    stages.push(new.clone());

    new.steps[1] = step(&r1, "publish", StepStatus::Waiting);
    stages.push(new.clone());

    new.steps.remove(2);
    stages.push(new.clone());

    new.workflow = YAML.to_vec();
    stages.push(new.clone());

    new.context.format = RunContext::FORMAT;
    stages.push(new);
    stages
}

#[test]
fn case_14_a_new_run_is_the_tree_of_section_6_with_its_marker_and_is_owned() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let r1 = r1();
    let new = new_run(&r1, &["fetch", "publish"]);

    ready(store.create_run(&new)).unwrap();

    let root = tmp.root();
    let dir = format!("{root}/runs/team/portal-export/2026-12-10T03-00-02Z_k7f2");
    assert_eq!(dir, tmp.dir(&r1));
    let marker_file = format!("{root}/active/team.portal-export.2026-12-10T03-00-02Z_k7f2.json");
    assert_eq!(marker_file, tmp.marker(&r1));

    let mut expected = Tree::new();
    let folders = [
        root.to_owned(),
        format!("{root}/active"),
        format!("{root}/runs"),
        format!("{root}/runs/team"),
        format!("{root}/runs/team/portal-export"),
        dir.clone(),
        format!("{dir}/steps"),
        format!("{dir}/steps/fetch"),
        format!("{dir}/steps/publish"),
    ];
    for folder in &folders {
        expected.insert(tmp.name(folder), None);
    }
    let files = [
        (marker_file, json(&marker(&r1))),
        (format!("{dir}/workflow.yaml"), YAML.to_vec()),
        (format!("{dir}/context.json"), json(&new.context)),
        (format!("{dir}/run.json"), json(&new.state)),
        (format!("{dir}/steps/fetch/state.json"), json(&new.steps[0])),
        (
            format!("{dir}/steps/publish/state.json"),
            json(&new.steps[1]),
        ),
    ];
    for (file, bytes) in files {
        expected.insert(tmp.name(&file), Some(bytes));
    }
    assert_eq!(tmp.tree(), expected);

    assert_eq!(
        ready(store.run_state(&r1)).unwrap(),
        Some(new.state.clone())
    );
    assert_eq!(
        ready(store.run_context(&r1)).unwrap(),
        Some(new.context.clone())
    );
    assert_eq!(ready(store.workflow_copy(&new.context)).unwrap(), YAML);
    assert_eq!(ready(store.step_states(&r1)).unwrap(), new.steps);
    assert_eq!(ready(store.active_runs()).unwrap(), slice::from_ref(&r1));
    assert_eq!(ready(store.take_run(&r1)).unwrap(), Take::Owned);
}

#[test]
fn case_15_the_frozen_reader_of_the_harness_finds_the_documents_of_a_new_run() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let r1 = r1();
    let new = new_run(&r1, &["fetch", "publish"]);
    ready(store.create_run(&new)).unwrap();

    let docs = StateDocs::read(Path::new(tmp.root()));

    assert_eq!(docs.runs, slice::from_ref(&new.state));
    assert_eq!(docs.contexts, slice::from_ref(&new.context));
    assert_eq!(docs.steps.len(), 2, "{:?}", docs.steps);
    for state in &new.steps {
        assert!(docs.steps.contains(state), "{state:?} was not found");
    }
    assert_eq!(docs.markers, [marker(&r1)]);
    assert!(docs.results.is_empty(), "{:?}", docs.results);
}

#[test]
fn case_16_a_run_without_steps_has_an_empty_steps_folder() {
    let (tmp, store, _new) = created(&[]);
    let r1 = r1();

    let steps = format!("{}/steps", tmp.dir(&r1));
    assert!(is_folder(&steps));
    assert!(names_in(&steps).is_empty());
    assert!(ready(store.step_states(&r1)).unwrap().is_empty());
}

#[test]
fn case_17_the_step_states_are_listed_in_the_order_of_the_step_keys() {
    let given = [
        "notify_recovered.0",
        "on_failure.10",
        "publish",
        "always.0",
        "on_failure.2",
        "fetch",
        "on_success.0",
        "notify_failed.0",
    ];
    let (tmp, store, new) = created(&given);
    let r1 = r1();

    let steps = format!("{}/steps", tmp.dir(&r1));
    let mut sorted_names: Vec<String> = given.iter().map(|key| (*key).to_owned()).collect();
    sorted_names.sort();
    assert_eq!(names_in(&steps), sorted_names);
    for state in &new.steps {
        let folder = format!("{steps}/{}", state.step);
        assert_eq!(names_in(&folder), ["state.json"]);
        assert_eq!(
            fs::read(format!("{folder}/state.json")).unwrap(),
            json(state)
        );
    }

    let listed = ready(store.step_states(&r1)).unwrap();
    assert_eq!(
        keys_of(&listed),
        [
            "fetch",
            "publish",
            "on_success.0",
            "on_failure.2",
            "on_failure.10",
            "always.0",
            "notify_failed.0",
            "notify_recovered.0",
        ]
    );
    for state in &listed {
        assert!(new.steps.contains(state), "{state:?} was not given");
    }
}

#[test]
fn case_18_a_finished_status_is_refused_and_every_other_status_is_accepted() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let r1 = r1();

    for (position, (new, expected)) in finished_runs().iter().enumerate() {
        let error = refused(&tmp, &store, new);
        assert!(
            matches!(
                &error,
                CreateRunError::Finished { run, status } if *run == r1 && status == expected
            ),
            "{error:?}"
        );
        if position == 0 {
            assert_eq!(
                error.to_string(),
                "the run 2026-12-10T03-00-02Z_k7f2 of the workflow portal-export in the space \
                 team cannot be created with the status success"
            );
            assert!(error.source().is_none());
        }
    }

    let accepted = [
        ("2026-12-10T03-00-03Z_0001", RunStatus::Queued),
        ("2026-12-10T03-00-04Z_0002", RunStatus::Running),
        ("2026-12-10T03-00-05Z_0003", RunStatus::NeedsAttention),
    ];
    for (id, status) in accepted {
        let r = run("team", "portal-export", id);
        let mut new = new_run(&r, &[]);
        new.state = state(&r, status);
        ready(store.create_run(&new)).unwrap();
        assert!(is_file(&tmp.marker(&r)), "the run {id} has no marker");
        assert_eq!(ready(store.run_state(&r)).unwrap(), Some(new.state));
    }
}

#[test]
fn case_19_a_context_of_another_run_is_refused() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let r1 = r1();

    for new in &runs_with_the_context_of_another_run() {
        let error = refused(&tmp, &store, new);
        assert!(
            matches!(&error, CreateRunError::ContextMismatch { run } if *run == r1),
            "{error:?}"
        );
    }
}

#[test]
fn case_20_a_step_state_of_another_run_and_a_second_state_of_a_step_are_refused() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let r1 = r1();
    let (mismatch, duplicate) = runs_with_wrong_steps();

    let error = refused(&tmp, &store, &mismatch);
    assert!(
        matches!(
            &error,
            CreateRunError::StepMismatch { run, step, found }
                if *run == r1 && *step == step_key("publish") && found.as_str() == OTHER_ID
        ),
        "{error:?}"
    );

    let error = refused(&tmp, &store, &duplicate);
    assert!(
        matches!(
            &error,
            CreateRunError::DuplicateStep { run, step }
                if *run == r1 && *step == step_key("fetch")
        ),
        "{error:?}"
    );
}

#[test]
fn case_21_workflow_bytes_with_another_hash_than_the_context_names_are_refused() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let r1 = r1();
    let expected_hash = ContentHash::of(YAML);
    let found_hash = ContentHash::of(&longer_yaml());

    let error = refused(&tmp, &store, &run_with_a_longer_workflow());

    assert!(
        matches!(
            &error,
            CreateRunError::HashMismatch { run, expected, found }
                if *run == r1 && *expected == expected_hash && *found == found_hash
        ),
        "{error:?}"
    );
    assert_eq!(
        error.to_string(),
        format!(
            "the workflow file of the run 2026-12-10T03-00-02Z_k7f2 has the hash {found_hash}, \
             and its run context names {expected_hash}"
        )
    );
    assert!(error.source().is_none());
}

#[test]
fn case_22_a_document_of_another_format_is_refused_with_the_first_one_in_the_order_of_n3() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let r1 = r1();

    for (position, (new, expected)) in runs_with_another_format().iter().enumerate() {
        let error = refused(&tmp, &store, new);
        assert!(
            matches!(
                &error,
                CreateRunError::Encode { run, source: WriteError::WrongFormat { kind, .. } }
                    if *run == r1 && kind == expected
            ),
            "expected Encode for the {expected}, got {error:?}"
        );
        if position == 0 {
            assert_eq!(
                chain(&error),
                "a document of the run 2026-12-10T03-00-02Z_k7f2 of the workflow portal-export \
                 in the space team cannot be written: the run context has format version 2, and \
                 this version of Pero writes 1"
            );
        }
    }
}

#[test]
fn case_23_the_values_are_checked_in_the_order_of_n2_and_n3() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let r1 = r1();
    let mut stages = stages_of_one_new_run();
    let right = stages.pop().unwrap();
    let errors: Vec<CreateRunError> = stages
        .iter()
        .map(|new| refused(&tmp, &store, new))
        .collect();

    assert_eq!(errors.len(), 6);
    assert!(
        matches!(
            &errors[0],
            CreateRunError::Finished { run, status: RunStatus::Success } if *run == r1
        ),
        "{:?}",
        errors[0]
    );
    assert!(
        matches!(&errors[1], CreateRunError::ContextMismatch { run } if *run == r1),
        "{:?}",
        errors[1]
    );
    assert!(
        matches!(
            &errors[2],
            CreateRunError::StepMismatch { run, step, found }
                if *run == r1 && *step == step_key("publish") && found.as_str() == OTHER_ID
        ),
        "{:?}",
        errors[2]
    );
    assert!(
        matches!(
            &errors[3],
            CreateRunError::DuplicateStep { run, step }
                if *run == r1 && *step == step_key("fetch")
        ),
        "{:?}",
        errors[3]
    );
    assert!(
        matches!(
            &errors[4],
            CreateRunError::HashMismatch { run, expected, found }
                if *run == r1
                    && *expected == ContentHash::of(YAML)
                    && *found == ContentHash::of(&longer_yaml())
        ),
        "{:?}",
        errors[4]
    );
    assert!(
        matches!(
            &errors[5],
            CreateRunError::Encode {
                run,
                source: WriteError::WrongFormat { kind: "run context", .. }
            } if *run == r1
        ),
        "{:?}",
        errors[5]
    );

    ready(store.create_run(&right)).unwrap();
    assert_eq!(right.run_ref(), r1);
}

#[test]
fn case_24_a_refused_new_run_changes_nothing_and_leaves_the_id_free() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let r1 = r1();

    let mut all: Vec<NewRun> = Vec::new();
    all.extend(finished_runs().into_iter().map(|(new, _)| new));
    all.extend(runs_with_the_context_of_another_run());
    let (mismatch, duplicate) = runs_with_wrong_steps();
    all.push(mismatch);
    all.push(duplicate);
    all.push(run_with_a_longer_workflow());
    all.extend(runs_with_another_format().into_iter().map(|(new, _)| new));
    let mut stages = stages_of_one_new_run();
    let right = stages.pop().unwrap();
    all.extend(stages);
    assert_eq!(all.len(), 19);

    for new in &all {
        assert_eq!(new.run_ref(), r1);
        refused(&tmp, &store, new);
        assert!(
            !exists(tmp.root()),
            "the data root exists after a refused new run: {new:?}"
        );
    }
    assert!(tmp.tree().is_empty());

    // The id is as free as before: the first right value for the same address is created.
    assert_eq!(right.run_ref(), r1);
    ready(store.create_run(&right)).unwrap();
    assert_eq!(ready(store.run_state(&r1)).unwrap(), Some(right.state));
    assert_eq!(ready(store.take_run(&r1)).unwrap(), Take::Owned);
}

#[test]
fn case_25_an_id_is_taken_for_the_store_that_created_the_run_and_for_a_new_store() {
    let (tmp, store, new) = created(&["fetch"]);
    let r1 = r1();

    let again = id_taken(Err(refused(&tmp, &store, &new)), &r1);
    assert_eq!(
        again.to_string(),
        "the run id 2026-12-10T03-00-02Z_k7f2 is taken in the workflow portal-export of the \
         space team"
    );
    assert!(again.source().is_none());

    let new_store = tmp.store();
    let elsewhere = id_taken(Err(refused(&tmp, &new_store, &new)), &r1);
    assert_eq!(elsewhere.to_string(), again.to_string());
    assert!(elsewhere.source().is_none());

    assert_eq!(ready(store.take_run(&r1)).unwrap(), Take::Owned);
}

#[test]
fn case_26_a_file_with_the_name_of_the_run_folder_takes_the_id() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let r1 = r1();
    let dir = tmp.dir(&r1);
    fs::create_dir_all(format!("{}/runs/team/portal-export", tmp.root())).unwrap();
    fs::write(&dir, b"x").unwrap();
    let before = tmp.tree();

    id_taken(ready(store.create_run(&new_run(&r1, &[]))), &r1);

    // All that the call created is the empty folder `active`.
    let mut expected = before;
    expected.insert(tmp.name(&format!("{}/active", tmp.root())), None);
    assert_eq!(tmp.tree(), expected);
    assert_eq!(fs::read(&dir).unwrap(), b"x");
}

#[test]
fn case_27_an_id_is_taken_only_within_its_workflow() {
    let (tmp, store, _new) = created(&[]);
    let r1 = r1();
    let in_another_workflow = run("team", "other", R1_ID);
    let in_another_space = run("sandbox", "portal-export", R1_ID);

    ready(store.create_run(&new_run(&in_another_workflow, &[]))).unwrap();
    ready(store.create_run(&new_run(&in_another_space, &[]))).unwrap();

    for r in [&r1, &in_another_workflow, &in_another_space] {
        assert!(is_folder(&tmp.dir(r)), "no run folder for {r:?}");
        assert!(is_file(&tmp.marker(r)), "no marker for {r:?}");
        assert_eq!(
            ready(store.run_state(r)).unwrap(),
            Some(state(r, RunStatus::Queued))
        );
    }
    assert_eq!(names_in(&format!("{}/active", tmp.root())).len(), 3);
}

#[test]
fn case_28_the_workflow_bytes_are_kept_exactly_whatever_they_are() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let contents: [(&str, Vec<u8>); 3] = [
        ("2026-12-10T03-00-03Z_0001", Vec::new()),
        ("2026-12-10T03-00-04Z_0002", vec![0, 159, 146, 150, 255, 10]),
        (
            "2026-12-10T03-00-05Z_0003",
            "0123456789".repeat(20_000).into_bytes(),
        ),
    ];
    assert_eq!(contents[2].1.len(), 200_000);

    for (id, bytes) in &contents {
        let r = run("team", "portal-export", id);
        let mut new = new_run(&r, &[]);
        new.workflow = bytes.clone();
        new.context = context(&r, bytes);

        ready(store.create_run(&new)).unwrap();

        let copy = format!("{}/workflow.yaml", tmp.dir(&r));
        assert!(fs::read(&copy).unwrap() == *bytes, "the copy of {id}");
        assert!(
            ready(store.workflow_copy(&new.context)).unwrap() == *bytes,
            "the copy of {id}, as read"
        );
    }
}

#[test]
fn case_29_a_file_in_place_of_the_runs_folder_fails_the_creation_and_changes_nothing() {
    let tmp = Tmp::new();
    let root = tmp.root();
    let r1 = r1();
    fs::create_dir(root).unwrap();
    fs::write(format!("{root}/runs"), b"x").unwrap();
    let store = tmp.store();
    let before = tmp.tree();

    let failure = storage_failure(ready(store.create_run(&new_run(&r1, &[]))));

    assert_eq!(
        failure,
        ("CreateFolder", format!("{root}/runs/team/portal-export"))
    );
    assert_eq!(tmp.tree(), before);
    not_owned(
        ready(store.write_run_state(&state(&r1, RunStatus::Running))),
        &r1,
    );
    assert_eq!(tmp.tree(), before);
}

#[test]
fn case_30_a_file_in_place_of_the_active_folder_fails_before_the_id_is_taken() {
    let tmp = Tmp::new();
    let root = tmp.root();
    let r1 = r1();
    let active = format!("{root}/active");
    fs::create_dir(root).unwrap();
    fs::write(&active, b"x").unwrap();
    let store = tmp.store();
    let new = new_run(&r1, &["fetch"]);
    let before = tmp.tree();

    let failure = storage_failure(ready(store.create_run(&new)));

    assert_eq!(failure, ("CreateFolder", active.clone()));
    let mut expected = before;
    for folder in ["runs", "runs/team", "runs/team/portal-export"] {
        expected.insert(tmp.name(&format!("{root}/{folder}")), None);
    }
    assert_eq!(tmp.tree(), expected);
    assert!(!exists(&tmp.dir(&r1)));

    // The id was not taken: the same value is created once the file is out of the way.
    fs::remove_file(&active).unwrap();
    ready(store.create_run(&new)).unwrap();
    assert_eq!(ready(store.run_state(&r1)).unwrap(), Some(new.state));
    assert!(is_file(&tmp.marker(&r1)));
}

#[test]
fn case_31_a_marker_that_cannot_be_written_leaves_an_empty_run_folder_and_no_run() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let r1 = r1();
    let sibling = run("team", "portal-export", "2026-12-10T03-00-03Z_0001");
    ready(store.create_run(&new_run(&sibling, &[]))).unwrap();
    let marker_file = tmp.marker(&r1);
    fs::create_dir(&marker_file).unwrap();
    let new = new_run(&r1, &["fetch"]);
    let before = tmp.tree();

    let failure = storage_failure(ready(store.create_run(&new)));

    assert_eq!(failure, ("Write", marker_file.clone()));
    let dir = tmp.dir(&r1);
    assert!(is_folder(&dir));
    assert!(names_in(&dir).is_empty());
    assert!(is_folder(&marker_file));
    // Nothing else was made: the tree is the one before with the empty run folder.
    let mut expected = before;
    expected.insert(tmp.name(&dir), None);
    assert_eq!(tmp.tree(), expected);

    assert_eq!(ready(store.run_state(&r1)).unwrap(), None);
    assert_eq!(ready(store.active_runs()).unwrap(), [sibling]);
    assert_eq!(ready(store.take_run(&r1)).unwrap(), Take::NotActive);
    not_owned(
        ready(store.write_run_state(&state(&r1, RunStatus::Running))),
        &r1,
    );
    id_taken(ready(store.create_run(&new)), &r1);
}
