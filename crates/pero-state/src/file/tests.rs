//! Unit tests of the file store: what cannot be provoked from outside the crate. They use
//! the failure switch of the file operations, which belongs to one store value.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::future::Future;
use std::path::Path;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use pero_contracts::state::{Actor, RunStatus, StepStatus, Trigger};
use pero_contracts::{FormatVersion, Interval, Timestamp};
use tempfile::TempDir;

use super::io::Fault;
use super::*;

const YAML: &[u8] =
    b"format: 1\nname: portal-export\nsteps:\n  - id: fetch\n    run: echo hi\n    timeout: 1m\n";
const R1_ID: &str = "2026-12-10T03-00-02Z_k7f2";
const OTHER_ID: &str = "2026-12-10T03-00-02Z_aaaa";
const MARKER: &str = "active/team.portal-export.2026-12-10T03-00-02Z_k7f2.json";
const DIR: &str = "runs/team/portal-export/2026-12-10T03-00-02Z_k7f2";

/// A temporary folder with the data root `data` in it, which does not exist yet.
struct Tmp {
    _guard: TempDir,
    root: String,
}

impl Tmp {
    fn new() -> Tmp {
        let guard = tempfile::tempdir().unwrap();
        let path = guard.path().canonicalize().unwrap();
        let root = format!("{}/data", path.to_str().unwrap());
        Tmp {
            _guard: guard,
            root,
        }
    }

    fn store(&self) -> FileStore {
        FileStore::new(self.root.as_str()).unwrap()
    }

    /// The path of `rest` below the data root.
    fn path(&self, rest: &str) -> String {
        format!("{}/{rest}", self.root)
    }

    fn exists(&self, rest: &str) -> bool {
        fs::symlink_metadata(self.path(rest)).is_ok()
    }

    /// Every entry below the data root by its path from there, with the bytes of a file and
    /// `None` for a folder. Empty when the data root does not exist.
    fn tree(&self) -> BTreeMap<String, Option<Vec<u8>>> {
        fn walk(dir: &Path, prefix: &str, into: &mut BTreeMap<String, Option<Vec<u8>>>) {
            let Ok(entries) = fs::read_dir(dir) else {
                return;
            };
            for entry in entries {
                let entry = entry.unwrap();
                let name = format!("{prefix}{}", entry.file_name().to_str().unwrap());
                if entry.file_type().unwrap().is_dir() {
                    into.insert(name.clone(), None);
                    walk(&entry.path(), &format!("{name}/"), into);
                } else {
                    into.insert(name, Some(fs::read(entry.path()).unwrap()));
                }
            }
        }
        let mut tree = BTreeMap::new();
        walk(Path::new(&self.root), "", &mut tree);
        tree
    }

    /// The paths of `tree()`.
    fn names(&self) -> BTreeSet<String> {
        self.tree().into_keys().collect()
    }
}

/// One poll, and the future must be ready.
fn ready<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    match future.as_mut().poll(&mut context) {
        Poll::Ready(output) => output,
        Poll::Pending => panic!("the future is not ready at its first poll"),
    }
}

fn ts(text: &str) -> Timestamp {
    text.parse().unwrap()
}

fn run(id: &str) -> RunRef {
    RunRef {
        space: "team".parse().unwrap(),
        workflow: "portal-export".parse().unwrap(),
        run_id: id.parse().unwrap(),
    }
}

fn r1() -> RunRef {
    run(R1_ID)
}

fn state(r: &RunRef, status: RunStatus) -> RunState {
    RunState {
        format: RunState::FORMAT,
        run_id: r.run_id.clone(),
        space: r.space.clone(),
        workflow: r.workflow.clone(),
        status,
        started_at: ts("2026-12-10T03:00:02.417Z"),
        ended_at: status.is_finished().then(|| ts("2026-12-10T03:07:11Z")),
        requests: Vec::new(),
    }
}

fn context(r: &RunRef) -> RunContext {
    RunContext {
        format: RunContext::FORMAT,
        run_id: r.run_id.clone(),
        space: r.space.clone(),
        workflow: r.workflow.clone(),
        workflow_version: 7,
        workflow_hash: ContentHash::of(YAML),
        trigger: Trigger::Manual,
        started_by: Actor::User {
            name: "alice".to_owned(),
        },
        started_at: ts("2026-12-10T03:00:02.417Z"),
        interval: Interval::new(ts("2026-12-09T03:00:00Z"), ts("2026-12-10T03:00:00Z")).unwrap(),
        run_attempt: 1,
        params: BTreeMap::new(),
        overridden: BTreeSet::new(),
        vars: BTreeMap::new(),
        source_root: None,
    }
}

fn step(r: &RunRef, key: &str, status: StepStatus) -> StepState {
    StepState {
        format: StepState::FORMAT,
        run_id: r.run_id.clone(),
        step: key.parse().unwrap(),
        status,
        not_run: None,
        reused_from: None,
        retry_at: None,
        invocation: None,
        attempts: Vec::new(),
    }
}

fn new_run(r: &RunRef, keys: &[&str]) -> NewRun {
    NewRun {
        state: state(r, RunStatus::Queued),
        context: context(r),
        workflow: YAML.to_vec(),
        steps: keys
            .iter()
            .map(|key| step(r, key, StepStatus::Waiting))
            .collect(),
    }
}

/// Which kind of file operation a step of the creation is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    Folder,
    File,
}

/// The file operations of `create_run(new_run(R1, ["fetch", "publish"]))` in the order of
/// N5: the kind of each, the path it is reported with, and everything it creates, as paths
/// below the data root.
fn creation() -> Vec<(Op, String, Vec<String>)> {
    let dir = |rest: &str| format!("{DIR}{rest}");
    let one = |op: Op, path: String| (op, path.clone(), vec![path]);
    vec![
        (
            Op::Folder,
            "runs/team/portal-export".to_owned(),
            vec![
                "runs".to_owned(),
                "runs/team".to_owned(),
                "runs/team/portal-export".to_owned(),
            ],
        ),
        one(Op::Folder, "active".to_owned()),
        one(Op::Folder, dir("")),
        one(Op::File, MARKER.to_owned()),
        one(Op::File, dir("/workflow.yaml")),
        one(Op::File, dir("/context.json")),
        one(Op::Folder, dir("/steps")),
        one(Op::Folder, dir("/steps/fetch")),
        one(Op::File, dir("/steps/fetch/state.json")),
        one(Op::Folder, dir("/steps/publish")),
        one(Op::File, dir("/steps/publish/state.json")),
        one(Op::File, dir("/run.json")),
    ]
}

/// What the first `count` operations of `creation()` create.
fn created_by_the_first(count: usize) -> BTreeSet<String> {
    creation()
        .into_iter()
        .take(count)
        .flat_map(|(_, _, created)| created)
        .collect()
}

/// Asserts that the error is the storage failure of the operation `n` of `creation()`,
/// counted from 1: its variant and its path.
fn assert_fails_at(tmp: &Tmp, error: &CreateRunError, n: usize) {
    let (op, path, _) = &creation()[n - 1];
    let expected = tmp.path(path);
    match (op, error) {
        (Op::Folder, CreateRunError::Storage(StorageError::CreateFolder { path, .. }))
        | (Op::File, CreateRunError::Storage(StorageError::Write { path, .. })) => {
            assert_eq!(*path, expected, "operation {n}");
        }
        _ => panic!("operation {n}: unexpected error {error:?}"),
    }
}

/// Case 32.
#[test]
fn case_32_a_creation_that_dies_at_any_operation_leaves_what_the_operations_before_it_made() {
    let operations = creation().len();
    assert_eq!(operations, 12);
    let new = new_run(&r1(), &["fetch", "publish"]);

    // The call has exactly these operations: with the switch one call later it succeeds.
    {
        let tmp = Tmp::new();
        let store = tmp.store();
        store.io.set_fault(Some(Fault::From(operations + 1)));
        ready(store.create_run(&new)).unwrap();
        assert_eq!(tmp.names(), created_by_the_first(operations));
    }

    for n in 1..=operations {
        let tmp = Tmp::new();
        let store = tmp.store();
        store.io.set_fault(Some(Fault::From(n)));
        let error = ready(store.create_run(&new)).unwrap_err();
        assert_fails_at(&tmp, &error, n);
        store.io.set_fault(None);

        // Exactly what the first n - 1 operations create, in the order of N5.
        let names = tmp.names();
        assert_eq!(names, created_by_the_first(n - 1), "operation {n}");
        let has_marker = names.contains(MARKER);
        assert_eq!(has_marker, n > 4, "operation {n}");
        assert!(!tmp.exists(&format!("{DIR}/run.json")), "operation {n}");
        let of_the_run = names
            .iter()
            .any(|name| name.starts_with(&format!("{DIR}/")));
        assert!(has_marker || !of_the_run, "operation {n}");

        // What the next store value finds (K1).
        let next = tmp.store();
        assert_eq!(ready(next.run_state(&r1())).unwrap(), None, "operation {n}");
        let expected = if has_marker {
            Take::Leftover
        } else {
            Take::NotActive
        };
        assert_eq!(
            ready(next.take_run(&r1())).unwrap(),
            expected,
            "operation {n}"
        );
        assert!(!tmp.exists(MARKER), "operation {n}");
        assert_eq!(ready(next.take_run(&r1())).unwrap(), Take::NotActive);
    }
}

/// Case 33.
#[test]
fn case_33_a_creation_that_fails_after_the_marker_removes_the_marker_again() {
    let new = new_run(&r1(), &["fetch", "publish"]);
    for n in 5..=creation().len() {
        let tmp = Tmp::new();
        let store = tmp.store();
        store.io.set_fault(Some(Fault::At(n)));
        let error = ready(store.create_run(&new)).unwrap_err();
        assert_fails_at(&tmp, &error, n);
        store.io.set_fault(None);

        assert!(!tmp.exists(MARKER), "operation {n}");
        let mut expected = created_by_the_first(n - 1);
        expected.remove(MARKER);
        assert_eq!(tmp.names(), expected, "operation {n}");
        assert!(!tmp.exists(&format!("{DIR}/run.json")), "operation {n}");

        // The store does not own the run, and the run does not exist.
        assert_eq!(ready(store.take_run(&r1())).unwrap(), Take::NotActive);
        assert_eq!(ready(store.run_state(&r1())).unwrap(), None);
        assert!(matches!(
            ready(store.write_run_state(&state(&r1(), RunStatus::Running))),
            Err(WriteStateError::NotOwned { .. })
        ));
    }
}

/// Case 50.
#[test]
fn case_50_a_step_folder_without_a_state_is_left_out() {
    let tmp = Tmp::new();
    let store = tmp.store();
    ready(store.create_run(&new_run(&r1(), &[]))).unwrap();
    let fetch: StepKey = "fetch".parse().unwrap();

    // The operations of the write: the folder `steps`, the step folder, the state.
    store.io.set_fault(Some(Fault::From(3)));
    let error = ready(store.write_step_state(&r1(), &step(&r1(), "fetch", StepStatus::Waiting)))
        .unwrap_err();
    store.io.set_fault(None);
    match error {
        WriteStateError::Storage(StorageError::Write { path, .. }) => {
            assert_eq!(path, tmp.path(&format!("{DIR}/steps/fetch/state.json")));
        }
        other => panic!("unexpected error {other:?}"),
    }

    assert!(
        fs::metadata(tmp.path(&format!("{DIR}/steps/fetch")))
            .unwrap()
            .is_dir()
    );
    assert_eq!(
        fs::read_dir(tmp.path(&format!("{DIR}/steps/fetch")))
            .unwrap()
            .count(),
        0
    );
    assert_eq!(ready(store.step_states(&r1())).unwrap(), Vec::new());
    assert_eq!(ready(store.step_state(&r1(), &fetch)).unwrap(), None);
}

/// Case 84.
#[test]
fn case_84_a_finished_state_that_dies_before_or_after_the_write_is_found_with_its_marker() {
    let done = state(&r1(), RunStatus::Success);

    // The process dies before the state is written.
    {
        let tmp = Tmp::new();
        let store = tmp.store();
        ready(store.create_run(&new_run(&r1(), &[]))).unwrap();
        store.io.set_fault(Some(Fault::From(1)));
        let error = ready(store.write_run_state(&done)).unwrap_err();
        store.io.set_fault(None);
        assert!(matches!(
            error,
            WriteStateError::Storage(StorageError::Write { .. })
        ));

        let next = tmp.store();
        assert!(tmp.exists(MARKER));
        assert_eq!(
            ready(next.run_state(&r1())).unwrap(),
            Some(state(&r1(), RunStatus::Queued))
        );
        assert_eq!(ready(next.take_run(&r1())).unwrap(), Take::Taken);
    }

    // The process dies between the state and the removal of the marker.
    {
        let tmp = Tmp::new();
        let store = tmp.store();
        ready(store.create_run(&new_run(&r1(), &[]))).unwrap();
        store.io.set_fault(Some(Fault::From(2)));
        let error = ready(store.write_run_state(&done)).unwrap_err();
        store.io.set_fault(None);
        match error {
            WriteStateError::Storage(StorageError::Remove { path, .. }) => {
                assert_eq!(path, tmp.path(MARKER));
            }
            other => panic!("unexpected error {other:?}"),
        }
        // The store that failed still owns the run (W5).
        assert_eq!(ready(store.take_run(&r1())).unwrap(), Take::Owned);

        let next = tmp.store();
        assert!(tmp.exists(MARKER));
        assert_eq!(ready(next.active_runs()).unwrap(), vec![r1()]);
        assert_eq!(ready(next.take_run(&r1())).unwrap(), Take::Taken);
        let found = ready(next.run_state(&r1())).unwrap().unwrap();
        assert_eq!(found, done);
        ready(next.write_run_state(&found)).unwrap();
        assert!(!tmp.exists(MARKER));
        assert_eq!(ready(next.take_run(&r1())).unwrap(), Take::NotActive);
        assert_eq!(ready(next.active_runs()).unwrap(), Vec::new());
    }
}

/// Case 85.
#[test]
fn case_85_a_leftover_whose_marker_cannot_be_removed_stays_a_leftover() {
    let tmp = Tmp::new();
    fs::create_dir_all(tmp.path("active")).unwrap();
    fs::write(tmp.path(MARKER), b"{}").unwrap();
    let store = tmp.store();

    // The operations of the take: look at the marker, look at the run state, remove.
    store.io.set_fault(Some(Fault::At(3)));
    let error = ready(store.take_run(&r1())).unwrap_err();
    store.io.set_fault(None);
    match error {
        StorageError::Remove { path, .. } => assert_eq!(path, tmp.path(MARKER)),
        other => panic!("unexpected error {other:?}"),
    }
    assert!(tmp.exists(MARKER));

    assert_eq!(ready(store.take_run(&r1())).unwrap(), Take::Leftover);
    assert!(!tmp.exists(MARKER));
    assert!(!tmp.exists("runs"));
}

/// The switch of one store value does not reach another one: unit tests run in parallel.
#[test]
fn the_failure_switch_belongs_to_one_store_value() {
    let tmp = Tmp::new();
    let failing = tmp.store();
    let other = tmp.store();
    failing.io.set_fault(Some(Fault::From(1)));
    assert!(ready(failing.active_runs()).is_err());
    assert!(ready(failing.run_state(&r1())).is_err());
    assert_eq!(ready(other.active_runs()).unwrap(), Vec::new());
    ready(other.create_run(&new_run(&r1(), &["fetch"]))).unwrap();
    failing.io.set_fault(None);
    assert_eq!(ready(failing.active_runs()).unwrap(), vec![r1()]);
}

/// W7: the ownership is checked before the bytes. Design review 1, finding 9 (a).
#[test]
fn a_step_state_of_another_format_is_not_owned_for_a_store_that_does_not_own_the_run() {
    let tmp = Tmp::new();
    let store = tmp.store();
    ready(store.create_run(&new_run(&r1(), &["fetch"]))).unwrap();
    let mut wrong = step(&r1(), "fetch", StepStatus::Running);
    wrong.format = FormatVersion::new(2).unwrap();

    let before = tmp.tree();
    assert!(matches!(
        ready(tmp.store().write_step_state(&r1(), &wrong)),
        Err(WriteStateError::NotOwned { .. })
    ));
    assert!(matches!(
        ready(store.write_step_state(&r1(), &wrong)),
        Err(WriteStateError::Encode { .. })
    ));
    assert_eq!(tmp.tree(), before);
}

/// N3: a step state is turned into bytes before the run state. Design review 1, finding 9 (b).
#[test]
fn a_step_state_of_another_format_is_reported_before_the_run_state() {
    let tmp = Tmp::new();
    let mut new = new_run(&r1(), &["fetch"]);
    new.steps[0].format = FormatVersion::new(2).unwrap();
    new.state.format = FormatVersion::new(2).unwrap();
    match ready(tmp.store().create_run(&new)) {
        Err(CreateRunError::Encode {
            source: WriteError::WrongFormat { kind, .. },
            ..
        }) => assert_eq!(kind, "step state"),
        other => panic!("unexpected answer {other:?}"),
    }
    assert!(tmp.tree().is_empty());
}

/// N2: an element with another run id and the key of an earlier element is reported for
/// its run id. Design review 1, finding 9 (c).
#[test]
fn a_step_state_with_two_faults_is_reported_for_its_run_id() {
    let tmp = Tmp::new();
    let mut new = new_run(&r1(), &["fetch"]);
    new.steps
        .push(step(&run(OTHER_ID), "fetch", StepStatus::Waiting));
    match ready(tmp.store().create_run(&new)) {
        Err(CreateRunError::StepMismatch { step, found, .. }) => {
            assert_eq!(step.to_string(), "fetch");
            assert_eq!(found.as_str(), OTHER_ID);
        }
        other => panic!("unexpected answer {other:?}"),
    }
    assert!(tmp.tree().is_empty());
}
