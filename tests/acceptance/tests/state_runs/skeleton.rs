//! Cases 1 to 5: the names of the crate root, the bounds of the types, the texts of the
//! errors, and the interface used through generics, on the local runtime and outside every
//! runtime (specification, section 5 and G1 to G3).

use std::error::Error;
use std::fmt::Debug;
use std::hash::Hash;
use std::rc::Rc;

use pero_contracts::api::RunRef;
use pero_contracts::state::{ReadError, RunState, RunStatus, StateFile, StepStatus, WriteError};
use pero_contracts::{ContentHash, RunId};
use pero_platform::AtomicWriteError;
use pero_state::{
    AttemptFiles, CreateRunError, DataRootError, FileStore, NewRun, ReadStateError, RunFiles,
    RunStore, StepFiles, StorageError, Take, WriteStateError,
};

use crate::support::{
    OTHER_ID, Tmp, YAML, context, exists, format_2, new_run, r1, ready, run, state, step, step_key,
};

fn named<T>() {}
fn a_run_store<S: RunStore>() {}

#[test]
fn case_01_every_name_of_section_5_is_imported_from_the_crate_root() {
    a_run_store::<FileStore>();
    named::<FileStore>();
    named::<NewRun>();
    named::<Take>();
    named::<RunFiles>();
    named::<StepFiles>();
    named::<AttemptFiles>();
    named::<StorageError>();
    named::<CreateRunError>();
    named::<WriteStateError>();
    named::<ReadStateError>();
    named::<DataRootError>();
}

fn value<T: Debug + Clone + PartialEq + Eq>() {}
fn answer<T: Debug + Clone + Copy + PartialEq + Eq + Hash>() {}
fn printable<T: Debug>() {}
fn an_error<T: Error + 'static>() {}
fn comparable<T: Clone + PartialEq + Eq>() {}

#[test]
fn case_02_the_types_have_the_bounds_and_the_public_fields_of_section_5() {
    value::<NewRun>();
    value::<RunFiles>();
    value::<StepFiles>();
    value::<AttemptFiles>();
    answer::<Take>();
    printable::<FileStore>();
    an_error::<StorageError>();
    an_error::<CreateRunError>();
    an_error::<WriteStateError>();
    an_error::<ReadStateError>();
    an_error::<DataRootError>();
    comparable::<DataRootError>();

    // The four values are built from their public fields, all of them.
    let r1 = r1();
    let new = NewRun {
        state: state(&r1, RunStatus::Queued),
        context: context(&r1, YAML),
        workflow: YAML.to_vec(),
        steps: vec![step(&r1, "fetch", StepStatus::Waiting)],
    };
    assert_eq!(new.clone(), new);
    assert_eq!(new, new_run(&r1, &["fetch"]));

    let run_files = RunFiles {
        dir: "/d".to_owned(),
        context_file: "/d/context.json".to_owned(),
        steps_dir: "/d/steps".to_owned(),
    };
    assert_eq!(run_files.clone(), run_files);
    let step_files = StepFiles {
        dir: "/d/steps/fetch".to_owned(),
        output_dir: "/d/steps/fetch/output".to_owned(),
    };
    assert_eq!(step_files.clone(), step_files);
    let attempt_files = AttemptFiles {
        result_file: "/d/steps/fetch/attempt-1.result.json".to_owned(),
        log_file: "/d/steps/fetch/attempt-1.log".to_owned(),
    };
    assert_eq!(attempt_files.clone(), attempt_files);

    let answers = [Take::Taken, Take::Owned, Take::NotActive, Take::Leftover];
    for (position, answer) in answers.iter().enumerate() {
        for (other_position, other) in answers.iter().enumerate() {
            assert_eq!(answer == other, position == other_position);
        }
    }

    // The address of a new run is that of its state (N1), whatever its context names.
    assert_eq!(new_run(&r1, &[]).run_ref(), r1);
    let elsewhere = run("sandbox", "other", OTHER_ID);
    let mut mixed = new_run(&r1, &[]);
    mixed.context = context(&elsewhere, YAML);
    assert_eq!(mixed.run_ref(), r1);
}

/// The message of an error and the message of its direct cause.
fn described(error: &dyn Error) -> (String, Option<String>) {
    (
        error.to_string(),
        error.source().map(|cause| cause.to_string()),
    )
}

fn cause() -> std::io::Error {
    std::io::Error::other("cause")
}

fn path() -> String {
    "/d/f".to_owned()
}

/// The `WriteError` that `to_json()` gives for `state(R1, Queued)` with the format 2.
fn write_error() -> WriteError {
    let mut wrong = state(&r1(), RunStatus::Queued);
    wrong.format = format_2();
    wrong.to_json().unwrap_err()
}

/// The `ReadError` that `RunState::from_json(b"")` gives.
fn read_error() -> ReadError {
    RunState::from_json(b"").unwrap_err()
}

#[test]
fn case_03_every_error_prints_the_text_of_section_5_4_and_keeps_its_cause() {
    const WRITE_CAUSE: &str =
        "the run state has format version 2, and this version of Pero writes 1";
    const READ_CAUSE: &str = "the run state is not valid";
    assert_eq!(write_error().to_string(), WRITE_CAUSE);
    assert_eq!(read_error().to_string(), READ_CAUSE);

    let r1 = r1();
    let h1 = ContentHash::of(b"a");
    let h2 = ContentHash::of(b"b");
    let found: RunId = OTHER_ID.parse().unwrap();
    let with = |message: &str, cause: &str| (message.to_owned(), Some(cause.to_owned()));
    let alone = |message: &str| (message.to_owned(), None);

    // The storage.
    let no_file_name = || AtomicWriteError::NoFileName { path: "/".into() };
    let storage = [
        (
            StorageError::CreateFolder {
                path: path(),
                source: cause(),
            },
            "cannot create the folder /d/f",
        ),
        (
            StorageError::ListFolder {
                path: path(),
                source: cause(),
            },
            "cannot list the folder /d/f",
        ),
        (
            StorageError::Inspect {
                path: path(),
                source: cause(),
            },
            "cannot look at the file /d/f",
        ),
        (
            StorageError::Read {
                path: path(),
                source: cause(),
            },
            "cannot read the file /d/f",
        ),
        (
            StorageError::Remove {
                path: path(),
                source: cause(),
            },
            "cannot remove the file /d/f",
        ),
    ];
    for (error, message) in &storage {
        assert_eq!(described(error), with(message, "cause"));
    }
    let write = StorageError::Write {
        path: path(),
        source: no_file_name(),
    };
    assert_eq!(
        described(&write),
        with("cannot write the file /d/f", &no_file_name().to_string())
    );

    // Creating a run.
    let create = [
        (
            CreateRunError::Finished {
                run: r1.clone(),
                status: RunStatus::Success,
            },
            alone(
                "the run 2026-12-10T03-00-02Z_k7f2 of the workflow portal-export in the space \
                 team cannot be created with the status success",
            ),
        ),
        (
            CreateRunError::ContextMismatch { run: r1.clone() },
            alone(
                "the run context does not name the run 2026-12-10T03-00-02Z_k7f2 of the \
                 workflow portal-export in the space team",
            ),
        ),
        (
            CreateRunError::StepMismatch {
                run: r1.clone(),
                step: step_key("fetch"),
                found: found.clone(),
            },
            alone(
                "the state of the step fetch names the run 2026-12-10T03-00-02Z_aaaa, not the \
                 run 2026-12-10T03-00-02Z_k7f2",
            ),
        ),
        (
            CreateRunError::DuplicateStep {
                run: r1.clone(),
                step: step_key("on_failure.0"),
            },
            alone("the step on_failure.0 has two states in the new run 2026-12-10T03-00-02Z_k7f2"),
        ),
        (
            CreateRunError::HashMismatch {
                run: r1.clone(),
                expected: h1,
                found: h2,
            },
            alone(&format!(
                "the workflow file of the run 2026-12-10T03-00-02Z_k7f2 has the hash {h2}, and \
                 its run context names {h1}"
            )),
        ),
        (
            CreateRunError::Encode {
                run: r1.clone(),
                source: write_error(),
            },
            with(
                "a document of the run 2026-12-10T03-00-02Z_k7f2 of the workflow portal-export \
                 in the space team cannot be written",
                WRITE_CAUSE,
            ),
        ),
        (
            CreateRunError::IdTaken { run: r1.clone() },
            alone(
                "the run id 2026-12-10T03-00-02Z_k7f2 is taken in the workflow portal-export of \
                 the space team",
            ),
        ),
        (
            CreateRunError::from(StorageError::Read {
                path: path(),
                source: cause(),
            }),
            with("cannot read the file /d/f", "cause"),
        ),
    ];
    for (error, expected) in &create {
        assert_eq!(described(error), *expected);
    }

    // Writing a state.
    let write_state = [
        (
            WriteStateError::NotOwned { run: r1.clone() },
            alone(
                "the run 2026-12-10T03-00-02Z_k7f2 of the workflow portal-export in the space \
                 team is not owned by this store",
            ),
        ),
        (
            WriteStateError::StepMismatch {
                run: r1.clone(),
                step: step_key("fetch"),
                found,
            },
            alone(
                "the state of the step fetch names the run 2026-12-10T03-00-02Z_aaaa, not the \
                 run 2026-12-10T03-00-02Z_k7f2",
            ),
        ),
        (
            WriteStateError::Encode {
                run: r1.clone(),
                source: write_error(),
            },
            with(
                "a document of the run 2026-12-10T03-00-02Z_k7f2 of the workflow portal-export \
                 in the space team cannot be written",
                WRITE_CAUSE,
            ),
        ),
        (
            WriteStateError::from(StorageError::Read {
                path: path(),
                source: cause(),
            }),
            with("cannot read the file /d/f", "cause"),
        ),
    ];
    for (error, expected) in &write_state {
        assert_eq!(described(error), *expected);
    }

    // Reading.
    let read = [
        (
            ReadStateError::Document {
                path: path(),
                source: read_error(),
            },
            with("the file /d/f cannot be used", READ_CAUSE),
        ),
        (
            ReadStateError::Misplaced {
                path: path(),
                kind: "run state",
            },
            alone("the run state in the file /d/f belongs to another place"),
        ),
        (
            ReadStateError::CopyMissing { path: path() },
            alone("the workflow copy /d/f is missing"),
        ),
        (
            ReadStateError::CopyHash {
                path: path(),
                expected: h1,
                found: h2,
            },
            alone(&format!(
                "the workflow copy /d/f has the hash {h2}, and the run context names {h1}"
            )),
        ),
        (
            ReadStateError::from(StorageError::Read {
                path: path(),
                source: cause(),
            }),
            with("cannot read the file /d/f", "cause"),
        ),
    ];
    for (error, expected) in &read {
        assert_eq!(described(error), *expected);
    }

    // The data root.
    let relative = DataRootError::NotAbsolute {
        path: "data".to_owned(),
    };
    assert_eq!(
        described(&relative),
        alone("the data root \"data\" is not an absolute path")
    );
}

/// `drive` of case 4: the life of a run, through a store of any type.
async fn drive<S: RunStore>(store: &S, r: &RunRef) -> RunStatus {
    let mut state = store.run_state(r).await.unwrap().unwrap();
    state.status = RunStatus::Running;
    store.write_run_state(&state).await.unwrap();
    store
        .write_step_state(r, &step(r, "fetch", StepStatus::Running))
        .await
        .unwrap();
    state.status = RunStatus::Success;
    store.write_run_state(&state).await.unwrap();
    store.run_state(r).await.unwrap().unwrap().status
}

#[tokio::test(flavor = "local")]
async fn case_04_a_shared_store_is_used_through_generics_on_the_local_runtime() {
    let tmp = Tmp::new();
    let r1 = r1();
    let store = Rc::new(tmp.store());
    store.create_run(&new_run(&r1, &["fetch"])).await.unwrap();

    let shared = Rc::clone(&store);
    let address = r1.clone();
    let task = tokio::task::spawn_local(async move { drive(&*shared, &address).await });

    assert_eq!(task.await.unwrap(), RunStatus::Success);
    assert!(!exists(&tmp.marker(&r1)));
}

/// Every waiting method but `create_run`, called once through a store of any type and polled
/// once.
fn poll_every_method_once<S: RunStore>(store: &S, r: &RunRef) {
    let fetch = step_key("fetch");
    ready(store.write_run_state(&state(r, RunStatus::Running))).unwrap();
    ready(store.write_step_state(r, &step(r, "fetch", StepStatus::Running))).unwrap();
    ready(store.run_state(r)).unwrap();
    ready(store.run_context(r)).unwrap();
    ready(store.workflow_copy(&context(r, YAML))).unwrap();
    ready(store.step_state(r, &fetch)).unwrap();
    ready(store.step_states(r)).unwrap();
    ready(store.step_result(r, &fetch, 1)).unwrap();
    ready(store.active_runs()).unwrap();
    ready(store.take_run(r)).unwrap();
}

#[test]
fn case_05_every_future_of_the_file_store_is_ready_at_its_first_poll() {
    let tmp = Tmp::new();
    let r1 = r1();
    let store = tmp.store();
    ready(store.create_run(&new_run(&r1, &["fetch"]))).unwrap();

    poll_every_method_once(&store, &r1);
}
