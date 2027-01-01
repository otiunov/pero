//! What the support file of `engine_core_real` lacks for the cases 46 to 48: the documents of
//! a run as an earlier daemon left it, the seeding store (specification, TA3), and a wrapper
//! that the test starts itself through the launcher of the sandbox (TA11).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use pero_acceptance::{STEP_PATH, launcher, t0, within};
use pero_contracts::state::{
    Actor, Attempt, Invocation, ProcessRef, RunContext, RunState, RunStatus, StateFile, StepState,
    StepStatus, Trigger,
};
use pero_contracts::{ContentHash, Duration, Interval};
use pero_engine::{AdoptError, Adoption, RunError, StartedRun};
use pero_state::{AttemptFiles, FileStore, NewRun, RunStore};
use pero_wrapper::{StartedStep, StepStart};

use crate::support::{HEAD, Real, RealEngine, demo, key, rid_ref, w};

/// The workflow of case 46.
pub const ONE: &str = "steps:\n  - {id: a, run: echo a}\n";

/// The command of case 47: it waits for the file `go` in its output folder, counts its turns
/// and gives up by itself after 600 of them.
pub const WAITS_FOR_GO: &str = "i=0; while [ ! -e \"$PERO_OUTPUT_DIR/go\" ] && [ \"$i\" -lt 600 ]; do i=$((i+1)); sleep 0.1; done; echo done";

/// The workflow of case 47: one step `a` with the command [`WAITS_FOR_GO`].
pub fn waiting_workflow() -> String {
    format!("steps:\n  - id: a\n    run: '{WAITS_FOR_GO}'\n")
}

/// The workflow of case 48.
pub const AGAIN: &str =
    "steps:\n  - {id: a, run: 'echo again > \"$PERO_OUTPUT_DIR/out\"', safe_to_restart: true}\n";

/// A path as text.
pub fn utf8(path: &Path) -> String {
    match path.to_str() {
        Some(text) => text.to_owned(),
        None => panic!("the path {} is not UTF-8", path.display()),
    }
}

/// Creates a folder with its parents, which must succeed.
pub fn create_folder(path: &str) {
    if let Err(error) = fs::create_dir_all(path) {
        panic!("cannot create the folder {path}: {error}");
    }
}

/// The run state of the run `RID` with this status.
fn run_state(status: RunStatus) -> RunState {
    let run = rid_ref();
    RunState {
        format: RunState::FORMAT,
        run_id: run.run_id,
        space: demo(),
        workflow: w(),
        status,
        started_at: t0(),
        ended_at: None,
        requests: Vec::new(),
    }
}

/// The context of the run `RID` for the workflow text `HEAD` + `body`, as `start_run` with
/// the start of the fixture writes it.
fn context(body: &str) -> RunContext {
    let Some(day_before) = t0().checked_sub(Duration::from_secs(86_400)) else {
        panic!("T0 − 1 day is no timestamp");
    };
    let interval = match Interval::new(day_before, t0()) {
        Ok(interval) => interval,
        Err(error) => panic!("the interval of the fixture is refused: {error}"),
    };
    RunContext {
        format: RunContext::FORMAT,
        run_id: rid_ref().run_id,
        space: demo(),
        workflow: w(),
        workflow_version: 1,
        workflow_hash: ContentHash::of(format!("{HEAD}{body}").as_bytes()),
        trigger: Trigger::Manual,
        started_by: Actor::User {
            name: "alice".to_owned(),
        },
        started_at: t0(),
        interval,
        run_attempt: 1,
        params: BTreeMap::new(),
        overridden: BTreeSet::new(),
        vars: BTreeMap::new(),
        source_root: None,
    }
}

/// The state of `a` with this status and no attempt.
fn state_of_a(status: StepStatus) -> StepState {
    StepState {
        format: StepState::FORMAT,
        run_id: rid_ref().run_id,
        step: key("a"),
        status,
        not_run: None,
        reused_from: None,
        retry_at: None,
        invocation: None,
        attempts: Vec::new(),
    }
}

/// The seeding store (TA3): a `FileStore` of its own over the data root of the sandbox,
/// which is not the one of the fixture.
pub struct Seeding {
    store: FileStore,
}

impl Seeding {
    /// Creates the run `RID` of `demo/w` from the run state `queued`, the context, the bytes
    /// of `HEAD` + `body` and the state `waiting` of the step `a`.
    pub async fn create(real: &Real, body: &str) -> Seeding {
        let store = match FileStore::new(utf8(real.sandbox.data_root())) {
            Ok(store) => store,
            Err(error) => panic!("the data root is refused for the seeding store: {error:?}"),
        };
        let new = NewRun {
            state: run_state(RunStatus::Queued),
            context: context(body),
            workflow: format!("{HEAD}{body}").into_bytes(),
            steps: vec![state_of_a(StepStatus::Waiting)],
        };
        if let Err(error) = within("the creation of the seeded run", store.create_run(&new)).await {
            panic!("the seeding store refuses the run: {error:?}");
        }
        Seeding { store }
    }

    /// Writes `a` as `running` with the open attempt 1, `started_at` T0 and this process,
    /// and then the run as `running`. The store is dropped.
    pub async fn running_with(self, real: &Real, command: &str, process: &ProcessRef) {
        let state = StepState {
            invocation: Some(Invocation {
                command: command.to_owned(),
                workdir: utf8(real.sandbox.apps_root()),
                machine: "oldhost".to_owned(),
                env: real.env("a"),
            }),
            attempts: vec![Attempt {
                number: 1,
                started_at: t0(),
                ended_at: None,
                exit_code: None,
                signal: None,
                reason: None,
                detail: None,
                process: Some(process.clone()),
                log_stop: None,
            }],
            ..state_of_a(StepStatus::Running)
        };
        let run = rid_ref();
        let write = self.store.write_step_state(&run, &state);
        if let Err(error) = within("a write of the seeding store", write).await {
            panic!("the seeding store refuses the state of a: {error:?}");
        }
        let running = run_state(RunStatus::Running);
        let write = self.store.write_run_state(&running);
        if let Err(error) = within("a write of the seeding store", write).await {
            panic!("the seeding store refuses the run state: {error:?}");
        }
    }
}

/// `ATT(a, n)` of the test cases.
pub fn att(real: &Real, n: u32) -> AttemptFiles {
    real.store.attempt_files(&rid_ref(), &key("a"), n)
}

/// Starts a wrapper for the attempt 1 of `a` through the launcher of the sandbox: this
/// command, the working directory the apps root, this environment, the timeout 60 s, the
/// grace 60 s, and these places for the result and the log.
pub async fn start_wrapper(
    real: &Real,
    command: &str,
    env: BTreeMap<String, String>,
    result_file: &str,
    log_file: &str,
) -> (StartedStep, ProcessRef) {
    let step = StepStart::new(
        rid_ref().run_id,
        key("a"),
        1,
        command,
        utf8(real.sandbox.apps_root()),
        result_file,
    )
    .env(env)
    .timeout(Duration::from_secs(60))
    .grace(Duration::from_secs(60))
    .log_file(log_file);
    let of_the_sandbox = launcher(&real.sandbox);
    let start = of_the_sandbox.start(step);
    let started = match within("the start of the wrapper", start).await {
        Ok(started) => started,
        Err(error) => panic!("the launcher of the sandbox cannot start the wrapper: {error:?}"),
    };
    let Some(process) = started.process().cloned() else {
        panic!("the wrapper that the test started has no process reference");
    };
    (started, process)
}

/// The environment of a wrapper that runs outside the run: `PATH` alone.
pub fn path_only() -> BTreeMap<String, String> {
    BTreeMap::from([("PATH".to_owned(), STEP_PATH.to_owned())])
}

/// `adopt` of the run `RID` under `within`, which the case expects to answer
/// `Ok(Adoption::Driven(run))`.
pub async fn adopted(engine: &RealEngine) -> StartedRun {
    let run = rid_ref();
    let answer: Result<Adoption, AdoptError> =
        within("the answer of adopt", engine.adopt(&run)).await;
    match answer {
        Ok(Adoption::Driven(run)) => run,
        other => panic!("adopt did not answer Ok(Driven): {other:?}"),
    }
}

/// `end()` of an adopted run, under `within`.
pub async fn ended(run: StartedRun) -> Result<RunStatus, RunError> {
    within("the end of the run", run.end()).await
}
