//! Helpers shared by the test modules of this task: the conventions of `test-cases.md`.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt::Debug;
use std::fs;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use pero_contracts::api::RunRef;
use pero_contracts::state::{
    ActiveRunMarker, Actor, Exit, RunContext, RunState, RunStatus, StateFile, StepKey, StepResult,
    StepState, StepStatus, Trigger,
};
use pero_contracts::{ContentHash, FormatVersion, Interval, Timestamp};
use pero_state::{
    CreateRunError, FileStore, NewRun, ReadStateError, RunStore, StorageError, WriteStateError,
};
use tempfile::TempDir;

/// `YAML` of the test cases: the bytes of a small workflow file.
pub const YAML: &[u8] =
    b"format: 1\nname: portal-export\nsteps:\n  - id: fetch\n    run: echo hi\n    timeout: 1m\n";

/// The run id of `R1`.
pub const R1_ID: &str = "2026-12-10T03-00-02Z_k7f2";

/// The run id of `OTHER`.
pub const OTHER_ID: &str = "2026-12-10T03-00-02Z_aaaa";

/// What `tree()` gives: every entry below `TMP` by its name, with the bytes of a file and
/// `None` for anything else.
pub type Tree = BTreeMap<String, Option<Vec<u8>>>;

/// The temporary folder of one test: `TMP`, and `ROOT` in it.
pub struct Tmp {
    /// Removes the folder when the test ends.
    _guard: TempDir,
    path: PathBuf,
    root: String,
}

impl Tmp {
    /// A new temporary folder. Its path is resolved once, because the temporary folder of
    /// macOS is reached through a link and the tests compare paths as text.
    pub fn new() -> Tmp {
        let guard = tempfile::tempdir().unwrap();
        let path = guard.path().canonicalize().unwrap();
        let Some(text) = path.to_str() else {
            panic!("the temporary folder {} is not UTF-8", path.display());
        };
        let root = format!("{text}/data");
        Tmp {
            _guard: guard,
            path,
            root,
        }
    }

    /// `TMP`.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// `ROOT`: `TMP/data`, which does not exist when a test starts.
    pub fn root(&self) -> &str {
        &self.root
    }

    /// `store()` of the test cases. Every further call gives “a new store”, which stands for
    /// the daemon after a restart.
    pub fn store(&self) -> FileStore {
        FileStore::new(self.root()).unwrap()
    }

    /// `tree()` of the test cases.
    pub fn tree(&self) -> Tree {
        pero_acceptance::tree(&self.path)
    }

    /// The name that `tree()` gives to the entry at `path`, which is below `TMP`.
    pub fn name(&self, path: &str) -> String {
        let Ok(below) = Path::new(path).strip_prefix(&self.path) else {
            panic!("{path} is not below {}", self.path.display());
        };
        below.to_str().unwrap().to_owned()
    }

    /// `DIR(r)`.
    pub fn dir(&self, r: &RunRef) -> String {
        format!("{}/runs/{}/{}/{}", self.root, r.space, r.workflow, r.run_id)
    }

    /// `MARKER(r)`.
    pub fn marker(&self, r: &RunRef) -> String {
        format!(
            "{}/active/{}.{}.{}.json",
            self.root, r.space, r.workflow, r.run_id
        )
    }
}

/// The names of the entries in which two trees differ: those that only one of them has, and
/// those with other bytes.
pub fn changed(before: &Tree, after: &Tree) -> Vec<String> {
    let names: BTreeSet<&String> = before.keys().chain(after.keys()).collect();
    names
        .into_iter()
        .filter(|name| before.get(*name) != after.get(*name))
        .cloned()
        .collect()
}

/// Whether a regular file is at the path. No link is followed.
pub fn is_file(path: &str) -> bool {
    fs::symlink_metadata(path).is_ok_and(|entry| entry.is_file())
}

/// Whether a folder is at the path. No link is followed.
pub fn is_folder(path: &str) -> bool {
    fs::symlink_metadata(path).is_ok_and(|entry| entry.is_dir())
}

/// Whether anything is at the path. No link is followed.
pub fn exists(path: &str) -> bool {
    fs::symlink_metadata(path).is_ok()
}

/// The sorted names of the entries of a folder.
pub fn names_in(dir: &str) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

/// `ready(future)` of the test cases: one poll with `Waker::noop()`, and the future must be
/// ready (G3).
pub fn ready<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    match future.as_mut().poll(&mut context) {
        Poll::Ready(output) => output,
        Poll::Pending => panic!("the future is not ready at its first poll"),
    }
}

/// `ts("…")` of the test cases: the timestamp that the text names.
pub fn ts(text: &str) -> Timestamp {
    match text.parse::<Timestamp>() {
        Ok(timestamp) => timestamp,
        Err(error) => panic!("{text:?} is not a timestamp: {error}"),
    }
}

/// `run(space, workflow, id)` of the test cases.
pub fn run(space: &str, workflow: &str, id: &str) -> RunRef {
    RunRef {
        space: space.parse().unwrap(),
        workflow: workflow.parse().unwrap(),
        run_id: id.parse().unwrap(),
    }
}

/// `R1` of the test cases.
pub fn r1() -> RunRef {
    run("team", "portal-export", R1_ID)
}

/// `OTHER` of the test cases: `R1` with another run id.
pub fn other() -> RunRef {
    run("team", "portal-export", OTHER_ID)
}

/// The step key with this text, such as `fetch` or `on_failure.0`.
pub fn step_key(text: &str) -> StepKey {
    match text.parse::<StepKey>() {
        Ok(key) => key,
        Err(error) => panic!("{text:?} is not a step key: {error}"),
    }
}

/// The format version 2, which no document of this build may carry.
pub fn format_2() -> FormatVersion {
    FormatVersion::new(2).unwrap()
}

/// The moment at which every run of the tests started.
fn started_at() -> Timestamp {
    ts("2026-12-10T03:00:02.417Z")
}

/// `state(r, status)` of the test cases.
pub fn state(r: &RunRef, status: RunStatus) -> RunState {
    RunState {
        format: RunState::FORMAT,
        run_id: r.run_id.clone(),
        space: r.space.clone(),
        workflow: r.workflow.clone(),
        status,
        started_at: started_at(),
        ended_at: status.is_finished().then(|| ts("2026-12-10T03:07:11Z")),
        requests: Vec::new(),
    }
}

/// `context(r, bytes)` of the test cases.
pub fn context(r: &RunRef, bytes: &[u8]) -> RunContext {
    RunContext {
        format: RunContext::FORMAT,
        run_id: r.run_id.clone(),
        space: r.space.clone(),
        workflow: r.workflow.clone(),
        workflow_version: 7,
        workflow_hash: ContentHash::of(bytes),
        trigger: Trigger::Manual,
        started_by: Actor::User {
            name: "alice".to_owned(),
        },
        started_at: started_at(),
        interval: Interval::new(ts("2026-12-09T03:00:00Z"), ts("2026-12-10T03:00:00Z")).unwrap(),
        run_attempt: 1,
        params: BTreeMap::new(),
        overridden: BTreeSet::new(),
        vars: BTreeMap::new(),
        source_root: None,
    }
}

/// `step(r, key, status)` of the test cases.
pub fn step(r: &RunRef, key: &str, status: StepStatus) -> StepState {
    StepState {
        format: StepState::FORMAT,
        run_id: r.run_id.clone(),
        step: step_key(key),
        status,
        not_run: None,
        reused_from: None,
        retry_at: None,
        invocation: None,
        attempts: Vec::new(),
    }
}

/// `result(r, key, n)` of the test cases.
pub fn result(r: &RunRef, key: &str, n: u32) -> StepResult {
    StepResult {
        format: StepResult::FORMAT,
        run_id: r.run_id.clone(),
        step: step_key(key),
        attempt: n,
        started_at: ts("2026-12-10T03:01:05.300Z"),
        ended_at: ts("2026-12-10T03:11:06Z"),
        exit: Exit::Exited { code: 0 },
        stop: None,
        log_stop: None,
    }
}

/// `new_run(r, keys)` of the test cases.
pub fn new_run(r: &RunRef, keys: &[&str]) -> NewRun {
    NewRun {
        state: state(r, RunStatus::Queued),
        context: context(r, YAML),
        workflow: YAML.to_vec(),
        steps: keys
            .iter()
            .map(|key| step(r, key, StepStatus::Waiting))
            .collect(),
    }
}

/// `marker(r)` of the test cases.
pub fn marker(r: &RunRef) -> ActiveRunMarker {
    ActiveRunMarker {
        format: ActiveRunMarker::FORMAT,
        space: r.space.clone(),
        workflow: r.workflow.clone(),
        run_id: r.run_id.clone(),
    }
}

/// The bytes of `to_json()` of a document that this build writes.
pub fn json<T: StateFile + Debug>(document: &T) -> Vec<u8> {
    match document.to_json() {
        Ok(bytes) => bytes,
        Err(error) => panic!("{document:?} was not written: {error}"),
    }
}

/// A temporary folder, a `store()` over it and the run `R1`, created in that store from
/// `new_run(R1, keys)`, which is returned as the third value.
pub fn created(keys: &[&str]) -> (Tmp, FileStore, NewRun) {
    let tmp = Tmp::new();
    let store = tmp.store();
    let new = new_run(&r1(), keys);
    ready(store.create_run(&new)).unwrap();
    (tmp, store, new)
}

/// The keys of a list of step states, as texts.
pub fn keys_of(states: &[StepState]) -> Vec<String> {
    states.iter().map(|state| state.step.to_string()).collect()
}

/// `chain(error)` of the test cases: the message of the error and of each of its causes,
/// joined with `: `.
pub fn chain(error: &dyn Error) -> String {
    let mut text = error.to_string();
    let mut cause = error.source();
    while let Some(error) = cause {
        text.push_str(": ");
        text.push_str(&error.to_string());
        cause = error.source();
    }
    text
}

/// An error that is, or may hold, a refusal of the storage.
pub trait Refusal: Debug {
    /// The `StorageError` of the error, when it is one.
    fn storage(&self) -> Option<&StorageError>;
}

impl Refusal for StorageError {
    fn storage(&self) -> Option<&StorageError> {
        Some(self)
    }
}

impl Refusal for CreateRunError {
    fn storage(&self) -> Option<&StorageError> {
        match self {
            CreateRunError::Storage(error) => Some(error),
            _ => None,
        }
    }
}

impl Refusal for WriteStateError {
    fn storage(&self) -> Option<&StorageError> {
        match self {
            WriteStateError::Storage(error) => Some(error),
            _ => None,
        }
    }
}

impl Refusal for ReadStateError {
    fn storage(&self) -> Option<&StorageError> {
        match self {
            ReadStateError::Storage(error) => Some(error),
            _ => None,
        }
    }
}

/// What a call that the storage must refuse gave: the name of the `StorageError` variant and
/// its path. The cause comes from the operating system and is only required to be there, as
/// the source of the error.
pub fn storage_failure<T: Debug, E: Refusal + Error>(
    result: Result<T, E>,
) -> (&'static str, String) {
    let error = match result {
        Ok(value) => panic!("expected a StorageError, got Ok({value:?})"),
        Err(error) => error,
    };
    let Some(storage) = error.storage() else {
        panic!("expected a StorageError, got {error:?}");
    };
    assert!(
        error.source().is_some(),
        "the error has no cause: {error:?}"
    );
    match storage {
        StorageError::CreateFolder { path, .. } => ("CreateFolder", path.clone()),
        StorageError::ListFolder { path, .. } => ("ListFolder", path.clone()),
        StorageError::Inspect { path, .. } => ("Inspect", path.clone()),
        StorageError::Read { path, .. } => ("Read", path.clone()),
        StorageError::Write { path, .. } => ("Write", path.clone()),
        StorageError::Remove { path, .. } => ("Remove", path.clone()),
    }
}

/// `NotOwned` of the test cases: the write was refused because the store does not own `r`.
/// Returns the error.
pub fn not_owned(result: Result<(), WriteStateError>, r: &RunRef) -> WriteStateError {
    match result {
        Err(error @ WriteStateError::NotOwned { .. }) => {
            assert!(
                matches!(&error, WriteStateError::NotOwned { run } if run == r),
                "the error names another run than {r:?}: {error:?}"
            );
            error
        }
        other => panic!("expected WriteStateError::NotOwned, got {other:?}"),
    }
}

/// `IdTaken` of the test cases: the run was not created because its id is taken. Returns the
/// error.
pub fn id_taken(result: Result<(), CreateRunError>, r: &RunRef) -> CreateRunError {
    match result {
        Err(error @ CreateRunError::IdTaken { .. }) => {
            assert!(
                matches!(&error, CreateRunError::IdTaken { run } if run == r),
                "the error names another run than {r:?}: {error:?}"
            );
            error
        }
        other => panic!("expected CreateRunError::IdTaken, got {other:?}"),
    }
}
