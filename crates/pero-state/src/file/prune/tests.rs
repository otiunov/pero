//! Unit tests of the cleanup: what cannot be staged from outside one call. They use the
//! failure switch of the file operations, its count of calls and its action, which belong to
//! one store value, and the user id that a test can tell an `Io`.
//!
//! The rules of section 6 of the specification hold for every test here. A test lets the
//! product remove only below `<its own TempDir>/data`: [`Tmp::store`] checks the place of
//! the data root before it builds a store. No path comes from an argument, an environment
//! variable or the working directory. A link that leads beside the data root leads into
//! [`Out`], a second `TempDir` of the same test, whose picture is compared afterwards. No
//! test changes a mode, sends a signal or starts a process. Where a case says that
//! something is removed between two operations, the action of the test moves it to a path
//! of the test's own temporary folder outside the data root: the test itself removes
//! nothing, and for the product the entry is gone all the same.

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs;
use std::future::Future;
use std::io::Write as _;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
use std::path::Path;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use pero_contracts::state::{
    Actor, Attempt, RunContext, RunStatus, StepKey, StepState, StepStatus, Trigger,
};
use pero_contracts::{ContentHash, Duration, Interval, StepId};
use tempfile::TempDir;

use crate::history_store::{HistoryStore, RunQuery, RunScope};
use crate::store::{NewRun, RunStore};

use super::super::io::Fault;
use super::*;

const YAML: &[u8] =
    b"format: 1\nname: portal-export\nsteps:\n  - id: fetch\n    run: echo hi\n    timeout: 1m\n";
const LOG: &[u8] = b"pero-log 1\nnot an entry\n";

/// What one entry is, taken without following a link.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Seen {
    Folder { mode: u32 },
    File { mode: u32, bytes: Vec<u8> },
    Link { target: String },
    Other,
}

/// Every path below a folder, relative to it, with what is there. The folder itself has
/// the empty path. Nothing at the path gives the empty picture.
type Picture = BTreeMap<String, Seen>;

fn picture(top: &str) -> Picture {
    fn walk(path: &Path, name: String, into: &mut Picture) {
        let Ok(found) = fs::symlink_metadata(path) else {
            return;
        };
        let mode = found.permissions().mode() & 0o7777;
        let kind = found.file_type();
        if kind.is_dir() {
            into.insert(name.clone(), Seen::Folder { mode });
            for entry in fs::read_dir(path).unwrap() {
                let entry = entry.unwrap();
                let below = format!("{name}/{}", entry.file_name().to_string_lossy());
                walk(&entry.path(), below, into);
            }
        } else if kind.is_file() {
            let bytes = fs::read(path).unwrap();
            into.insert(name, Seen::File { mode, bytes });
        } else if kind.is_symlink() {
            let target = fs::read_link(path).unwrap().to_string_lossy().into_owned();
            into.insert(name, Seen::Link { target });
        } else {
            into.insert(name, Seen::Other);
        }
    }
    let mut seen = Picture::new();
    walk(Path::new(top), String::new(), &mut seen);
    seen
}

/// The picture without the entry at the relative path `gone` and everything below it.
fn without(mut seen: Picture, gone: &str) -> Picture {
    let below = format!("{gone}/");
    seen.retain(|name, _| name != gone && !name.starts_with(&below));
    seen
}

/// The names of a picture whose last part ends as a parked name does.
fn parked_names(seen: &Picture) -> Vec<&String> {
    seen.keys()
        .filter(|name| name.ends_with(".removed"))
        .collect()
}

/// A temporary folder with the data root `data` in it, which does not exist yet.
struct Tmp {
    guard: TempDir,
    /// The canonical path of the temporary folder.
    top: String,
    /// `ROOT`: `<top>/data`.
    root: String,
}

impl Tmp {
    fn new() -> Tmp {
        let guard = tempfile::tempdir().unwrap();
        let top = guard
            .path()
            .canonicalize()
            .unwrap()
            .to_str()
            .unwrap()
            .to_owned();
        let root = format!("{top}/data");
        Tmp { guard, top, root }
    }

    /// A store over `ROOT`, after the check of T3: the data root lies directly in the
    /// temporary folder that this value holds.
    fn store(&self) -> FileStore {
        let parent = Path::new(&self.root).parent().unwrap();
        assert_eq!(
            parent.canonicalize().unwrap(),
            self.guard.path().canonicalize().unwrap(),
            "the data root of a test lies in its own temporary folder"
        );
        FileStore::new(self.root.as_str()).unwrap()
    }

    /// A path of the temporary folder outside the data root.
    fn aside(&self, name: &str) -> String {
        format!("{}/{name}", self.top)
    }

    fn runs(&self) -> String {
        format!("{}/runs", self.root)
    }

    fn active(&self) -> String {
        format!("{}/active", self.root)
    }

    fn space_of(&self, r: &RunRef) -> String {
        format!("{}/runs/{}", self.root, r.space)
    }

    fn wf_of(&self, r: &RunRef) -> String {
        format!("{}/{}", self.space_of(r), r.workflow)
    }

    fn dir(&self, r: &RunRef) -> String {
        format!("{}/{}", self.wf_of(r), r.run_id)
    }

    fn run(&self, r: &RunRef) -> String {
        format!("{}/run.json", self.dir(r))
    }

    fn steps(&self, r: &RunRef) -> String {
        format!("{}/steps", self.dir(r))
    }

    fn marker(&self, r: &RunRef) -> String {
        format!(
            "{}/{}.{}.{}.json",
            self.active(),
            r.space,
            r.workflow,
            r.run_id
        )
    }

    fn temporary_marker(&self, r: &RunRef) -> String {
        format!(
            "{}/.{}.{}.{}.json.tmp",
            self.active(),
            r.space,
            r.workflow,
            r.run_id
        )
    }

    fn parked(&self, r: &RunRef) -> String {
        format!("{}/.{}.removed", self.wf_of(r), r.run_id)
    }

    /// `hand(r, status)`: the run folder with its two documents, by hand.
    fn hand(&self, r: &RunRef, status: RunStatus) {
        run_folder(&self.dir(r), r, status);
    }

    /// `empty(r)`: the run folder with nothing in it, by hand.
    fn empty(&self, r: &RunRef) {
        fs::create_dir_all(self.dir(r)).unwrap();
    }

    /// An empty folder `ACTIVE`.
    fn empty_active(&self) {
        fs::create_dir_all(self.active()).unwrap();
    }

    /// The picture of the data root.
    fn seen(&self) -> Picture {
        picture(&self.root)
    }

    /// The path of an entry from the data root, as a picture of the data root names it.
    fn relative(&self, path: &str) -> String {
        path.strip_prefix(&self.root).unwrap().to_owned()
    }
}

/// `OUT`: a second temporary folder of the same test, beside the data root.
struct Out {
    _guard: TempDir,
    path: String,
}

impl Out {
    fn new() -> Out {
        let guard = tempfile::tempdir().unwrap();
        let path = guard
            .path()
            .canonicalize()
            .unwrap()
            .to_str()
            .unwrap()
            .to_owned();
        Out {
            _guard: guard,
            path,
        }
    }

    fn at(&self, rest: &str) -> String {
        format!("{}/{rest}", self.path)
    }

    fn seen(&self) -> Picture {
        picture(&self.path)
    }
}

/// One poll, which must find the future ready.
fn ready<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    match future
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    {
        Poll::Ready(output) => output,
        Poll::Pending => panic!("the future is not ready at its first poll"),
    }
}

fn write(path: &str, bytes: &[u8]) {
    fs::create_dir_all(Path::new(path).parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}

/// A file that is written and synced, so that the system reports its blocks.
fn write_synced(path: &str, bytes: &[u8]) {
    fs::create_dir_all(Path::new(path).parent().unwrap()).unwrap();
    let mut file = fs::File::create(path).unwrap();
    file.write_all(bytes).unwrap();
    file.sync_all().unwrap();
}

/// A run folder at `dir` with the two documents of `hand` for the run.
fn run_folder(dir: &str, r: &RunRef, status: RunStatus) {
    write(
        &format!("{dir}/run.json"),
        &state(r, status).to_json().unwrap(),
    );
    write(
        &format!("{dir}/context.json"),
        &context(r).to_json().unwrap(),
    );
}

/// What moves an entry to another path, as an action of a test.
fn mover(from: String, to: String) -> impl FnOnce() + 'static {
    move || fs::rename(&from, &to).unwrap()
}

/// What moves a folder aside and puts a link to `target` in its place.
fn swapper(folder: String, aside: String, target: String) -> impl FnOnce() + 'static {
    move || {
        fs::rename(&folder, &aside).unwrap();
        symlink(&target, &folder).unwrap();
    }
}

fn t0() -> Timestamp {
    "2026-12-10T03:00:00Z".parse().unwrap()
}

fn plus(at: Timestamp, secs: u64) -> Timestamp {
    at.checked_add(Duration::from_secs(secs)).unwrap()
}

fn later() -> Timestamp {
    plus(t0(), 30 * 24 * 3_600)
}

fn id(n: u64) -> RunId {
    RunId::new(plus(t0(), 60 * n), 0)
}

fn rr(space: &str, workflow: &str, n: u64) -> RunRef {
    RunRef {
        space: space.parse().unwrap(),
        workflow: workflow.parse().unwrap(),
        run_id: id(n),
    }
}

fn r(n: u64) -> RunRef {
    rr("team", "portal-export", n)
}

/// The first moment at which `id(n)` is old: the literal hour of the specification, so
/// that a wrong constant is noticed.
fn old(n: u64) -> Timestamp {
    plus(id(n).start(), 3_600)
}

fn young(n: u64) -> Timestamp {
    Timestamp::from_unix_millis(old(n).as_unix_millis() - 1).unwrap()
}

fn state(r: &RunRef, status: RunStatus) -> RunState {
    let started_at = r.run_id.start();
    RunState {
        format: RunState::FORMAT,
        run_id: r.run_id.clone(),
        space: r.space.clone(),
        workflow: r.workflow.clone(),
        status,
        started_at,
        ended_at: status.is_finished().then(|| plus(started_at, 7 * 60)),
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
        started_at: r.run_id.start(),
        interval: Interval::new(
            "2026-12-09T03:00:00Z".parse().unwrap(),
            "2026-12-10T03:00:00Z".parse().unwrap(),
        )
        .unwrap(),
        run_attempt: 1,
        params: BTreeMap::new(),
        overridden: Default::default(),
        vars: BTreeMap::new(),
        source_root: None,
    }
}

fn fetch() -> StepKey {
    StepKey::Step(StepId::new("fetch").unwrap())
}

fn waiting(r: &RunRef) -> StepState {
    StepState {
        format: StepState::FORMAT,
        run_id: r.run_id.clone(),
        step: fetch(),
        status: StepStatus::Waiting,
        not_run: None,
        reused_from: None,
        retry_at: None,
        invocation: None,
        attempts: Vec::new(),
    }
}

fn attempted(r: &RunRef) -> StepState {
    let started_at = r.run_id.start();
    StepState {
        status: StepStatus::Success,
        attempts: vec![Attempt {
            number: 1,
            started_at,
            ended_at: Some(plus(started_at, 30)),
            exit_code: Some(0),
            signal: None,
            reason: None,
            detail: None,
            process: None,
            log_stop: None,
        }],
        ..waiting(r)
    }
}

fn create(store: &FileStore, r: &RunRef, steps: Vec<StepState>) {
    let new = NewRun {
        state: state(r, RunStatus::Queued),
        context: context(r),
        workflow: YAML.to_vec(),
        steps,
    };
    ready(store.create_run(&new)).unwrap();
}

/// `made(r, status)`: the run is made through the store.
fn made(store: &FileStore, r: &RunRef, status: RunStatus) {
    create(store, r, Vec::new());
    if status != RunStatus::Queued {
        ready(store.write_run_state(&state(r, status))).unwrap();
    }
}

/// `full(r, status)`: a run with the step `fetch` and the log of its one attempt, made
/// through the store. Its folder weighs 8 entries.
fn full(store: &FileStore, r: &RunRef, status: RunStatus) {
    create(store, r, vec![waiting(r)]);
    ready(store.write_step_state(r, &attempted(r))).unwrap();
    write(&store.attempt_files(r, &fetch(), 1).log_file, LOG);
    if status != RunStatus::Queued {
        ready(store.write_run_state(&state(r, status))).unwrap();
    }
}

/// The weight of the entry at a path, as section 7 of the specification defines it,
/// computed by the test and following no link.
fn weight(path: impl AsRef<Path>) -> TreeSize {
    let found = fs::symlink_metadata(&path).unwrap();
    let mut total = TreeSize {
        bytes: if found.is_file() { found.len() } else { 0 },
        on_disk: found.blocks() * 512,
        entries: 1,
    };
    if found.is_dir() {
        for entry in fs::read_dir(&path).unwrap() {
            total.add(weight(entry.unwrap().path()));
        }
    }
    total
}

/// The sum of the weights of the entries of a folder, the folder itself not counted.
fn weight_below(path: &str) -> TreeSize {
    let mut total = TreeSize::default();
    for entry in fs::read_dir(path).unwrap() {
        total.add(weight(entry.unwrap().path()));
    }
    total
}

/// Two weights are the same for a case when their entries and their bytes are: a file
/// system may report the blocks of a file that was just written only later.
#[track_caller]
fn assert_weight(got: TreeSize, want: TreeSize) {
    assert_eq!(
        (got.entries, got.bytes),
        (want.entries, want.bytes),
        "{got:?} against {want:?}"
    );
    assert_eq!(got.on_disk % 512, 0, "{got:?}");
}

fn finished(n: u64) -> RunStanding {
    RunStanding::Finished {
        status: RunStatus::Success,
        started_at: id(n).start(),
        ended_at: Some(plus(id(n).start(), 7 * 60)),
    }
}

fn blocked(path: String) -> RunStanding {
    RunStanding::Blocked {
        path,
        reason: BlockReason::NotAFolder,
    }
}

/// What a `StorageError` says, in a form that can be compared: the variant and its path.
fn storage(error: &StorageError) -> (&'static str, String) {
    match error {
        StorageError::CreateFolder { path, .. } => ("CreateFolder", path.clone()),
        StorageError::ListFolder { path, .. } => ("ListFolder", path.clone()),
        StorageError::Inspect { path, .. } => ("Inspect", path.clone()),
        StorageError::Read { path, .. } => ("Read", path.clone()),
        StorageError::Write { path, .. } => ("Write", path.clone()),
        StorageError::Remove { path, .. } => ("Remove", path.clone()),
    }
}

/// What a `PruneError` says, in a form that can be compared: the variant and its values.
fn refused(error: &PruneError) -> (&'static str, String) {
    match error {
        PruneError::NotOwner { path, owner, user } => {
            ("NotOwner", format!("{path} owner {owner} user {user}"))
        }
        PruneError::NotAFolder { path } => ("NotAFolder", path.clone()),
        PruneError::Park { from, to, .. } => ("Park", format!("{from} -> {to}")),
        PruneError::RemoveFolder { path, .. } => ("RemoveFolder", path.clone()),
        PruneError::Worker { .. } => ("Worker", String::new()),
        PruneError::Storage(error) => storage(error),
    }
}

fn page(store: &FileStore, after: Option<RunRef>, limit: u32) -> OldRuns {
    ready(store.old_runs(&OldRunsQuery { after, limit })).unwrap()
}

/// The name that a listing of the folder gives first. A folder that nobody changes is
/// listed in the same order every time, so this is the entry the product meets first.
fn first_listed(dir: &str) -> String {
    let first = fs::read_dir(dir).unwrap().next().unwrap().unwrap();
    first.file_name().to_str().unwrap().to_owned()
}

fn wf_query() -> RunQuery {
    RunQuery {
        scope: RunScope::Workflow {
            space: "team".parse().unwrap(),
            workflow: "portal-export".parse().unwrap(),
        },
        active_only: false,
        after: None,
        limit: 10,
    }
}

// ---------------------------------------------------------------------------------------
// Cases 56 to 58: the count of the file operations, and a refusal at each of them.
// ---------------------------------------------------------------------------------------

/// Case 56, with a real folder at `ACTIVE`.
#[test]
fn case_56_run_standing_makes_9_file_operations_and_remove_run_16() {
    let tmp = Tmp::new();
    let store = tmp.store();
    made(&store, &r(0), RunStatus::Success);
    assert!(fs::symlink_metadata(tmp.active()).unwrap().is_dir());

    store.io.set_fault(None);
    assert_eq!(ready(store.run_standing(&r(0))).unwrap(), finished(0));
    assert_eq!(store.io.calls(), 9);

    store.io.set_fault(None);
    let removal = ready(store.remove_run(&r(0), later())).unwrap();
    assert!(matches!(removal, RunRemoval::Removed { .. }), "{removal:?}");
    assert_eq!(store.io.calls(), 16);
}

/// Case 56, with nothing at `ACTIVE`: the first look at the marker is not made.
#[test]
fn case_56_without_active_run_standing_makes_8_file_operations_and_remove_run_15() {
    let tmp = Tmp::new();
    let store = tmp.store();
    tmp.hand(&r(0), RunStatus::Success);

    store.io.set_fault(None);
    assert_eq!(ready(store.run_standing(&r(0))).unwrap(), finished(0));
    assert_eq!(store.io.calls(), 8);

    store.io.set_fault(None);
    let removal = ready(store.remove_run(&r(0), later())).unwrap();
    assert!(matches!(removal, RunRemoval::Removed { .. }), "{removal:?}");
    assert_eq!(store.io.calls(), 15);
    assert!(!Path::new(&tmp.root).join("active").exists());
}

/// Case 57: a refusal at each operation of the examination names the path of that look.
#[test]
fn case_57_a_refusal_during_the_examination_names_its_path_and_changes_nothing() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let run = r(0);
    made(&store, &run, RunStatus::Success);
    let before = tmp.seen();
    let examination = [
        ("Inspect", tmp.runs()),
        ("Inspect", tmp.space_of(&run)),
        ("Inspect", tmp.wf_of(&run)),
        ("Inspect", tmp.dir(&run)),
        ("Inspect", tmp.active()),
        ("Inspect", tmp.marker(&run)),
        ("Inspect", tmp.run(&run)),
        ("Read", tmp.run(&run)),
        ("Inspect", tmp.marker(&run)),
    ];

    for (n, want) in (1..).zip(&examination) {
        store.io.set_fault(Some(Fault::At(n)));
        let error = ready(store.run_standing(&run)).unwrap_err();
        assert_eq!(storage(&error), (want.0, want.1.clone()), "operation {n}");
        assert_eq!(store.io.calls(), n);
        assert_eq!(tmp.seen(), before, "operation {n}");
    }

    store.io.set_fault(Some(Fault::At(1)));
    let error = ready(store.remove_run(&run, later())).unwrap_err();
    assert_eq!(refused(&error), ("Inspect", tmp.root.clone()));
    assert_eq!(tmp.seen(), before);
    for (n, want) in (2..).zip(&examination) {
        store.io.set_fault(Some(Fault::At(n)));
        let error = ready(store.remove_run(&run, later())).unwrap_err();
        assert!(matches!(error, PruneError::Storage(_)), "{error:?}");
        assert_eq!(refused(&error), (want.0, want.1.clone()), "operation {n}");
        assert_eq!(store.io.calls(), n);
        assert_eq!(tmp.seen(), before, "operation {n}");
    }
    store.io.set_fault(None);
}

/// Case 58: a refusal at each operation of the removal itself, and what the readers and a
/// later sweep see of a run whose tree removal failed.
#[test]
fn case_58_a_refusal_during_the_removal_leaves_the_run_whole_or_parked() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let run = r(0);
    full(&store, &run, RunStatus::Success);
    made(&store, &r(1), RunStatus::Success);
    let before = tmp.seen();
    let whole = picture(&tmp.dir(&run));
    let w = weight(tmp.dir(&run));
    assert_eq!(w.entries, 8);

    for (n, path) in [
        (11, tmp.dir(&run)),
        (12, tmp.runs()),
        (13, tmp.space_of(&run)),
        (14, tmp.wf_of(&run)),
    ] {
        store.io.set_fault(Some(Fault::At(n)));
        let error = ready(store.remove_run(&run, later())).unwrap_err();
        assert!(matches!(error, PruneError::Storage(_)), "{error:?}");
        assert_eq!(refused(&error), ("Inspect", path), "operation {n}");
        assert_eq!(tmp.seen(), before, "operation {n}");
    }

    store.io.set_fault(Some(Fault::At(15)));
    let error = ready(store.remove_run(&run, later())).unwrap_err();
    assert_eq!(
        refused(&error),
        ("Park", format!("{} -> {}", tmp.dir(&run), tmp.parked(&run)))
    );
    assert_eq!(tmp.seen(), before);

    store.io.set_fault(Some(Fault::At(16)));
    let error = ready(store.remove_run(&run, later())).unwrap_err();
    assert_eq!(refused(&error), ("RemoveFolder", tmp.parked(&run)));
    assert_eq!(store.io.calls(), 16);
    store.io.set_fault(None);
    assert!(fs::symlink_metadata(tmp.dir(&run)).is_err());
    assert_eq!(picture(&tmp.parked(&run)), whole);

    // Section 9, R1: no reader sees the run.
    assert!(ready(store.run_state(&run)).unwrap().is_none());
    let listed = ready(store.list_runs(&wf_query())).unwrap();
    let ids: Vec<_> = listed.answer.runs.iter().map(|run| &run.run_id).collect();
    assert_eq!(ids, [&id(1)]);
    assert!(listed.unlisted.is_empty() && !listed.cut);
    assert_eq!(listed.foreign, ForeignEntries::default());
    assert_eq!(page(&store, None, 10).runs, [r(1)]);

    let sweep = ready(store.sweep_leftovers(later())).unwrap();
    assert_eq!((sweep.parked, sweep.temporary, sweep.failed), (1, 0, 0));
    assert!(sweep.first_failure.is_none());
    assert_weight(sweep.freed, w);
    assert!(fs::symlink_metadata(tmp.parked(&run)).is_err());
    assert_eq!(
        tmp.seen(),
        without(before, &tmp.relative(&tmp.dir(&run))),
        "exactly the run is gone"
    );
}

// ---------------------------------------------------------------------------------------
// Cases 59 to 62, 87 and 88: the daemon acts between two operations of one call.
// ---------------------------------------------------------------------------------------

/// Case 59: a marker that is written after the read is found by the second look.
#[test]
fn case_59_a_marker_written_before_the_second_look_makes_the_run_marked() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let run = r(0);
    tmp.hand(&run, RunStatus::Running);
    tmp.empty_active();

    store.io.set_fault(None);
    assert_eq!(
        ready(store.run_standing(&run)).unwrap(),
        RunStanding::Unfinished {
            status: RunStatus::Running
        }
    );
    assert_eq!(store.io.calls(), 9);

    let marker = tmp.marker(&run);
    store.io.before(9, move || fs::write(marker, b"").unwrap());
    assert_eq!(
        ready(store.run_standing(&run)).unwrap(),
        RunStanding::Marked
    );
    assert_eq!(store.io.calls(), 9);
}

/// Case 60: a creation that writes its marker while the cleanup looks is kept.
#[test]
fn case_60_a_marker_written_before_the_first_look_at_it_keeps_a_leftover() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let run = r(0);
    tmp.empty(&run);
    tmp.empty_active();
    let before = tmp.seen();

    let marker = tmp.marker(&run);
    store.io.before(7, move || fs::write(marker, b"").unwrap());
    assert_eq!(
        ready(store.remove_run(&run, old(0))).unwrap(),
        RunRemoval::Kept(RunStanding::Marked)
    );
    assert_eq!(store.io.calls(), 7);
    assert_eq!(
        without(tmp.seen(), &tmp.relative(&tmp.marker(&run))),
        before,
        "unchanged but for the marker"
    );
    assert!(fs::symlink_metadata(tmp.marker(&run)).unwrap().is_file());
}

/// Case 61 (a): `run.json` goes between the look and the read, and the folder stays.
#[test]
fn case_61_a_a_run_state_that_goes_before_the_read_makes_the_run_a_leftover() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let run = r(0);
    tmp.hand(&run, RunStatus::Success);
    tmp.empty_active();

    store
        .io
        .before(8, mover(tmp.run(&run), tmp.aside("run.json")));
    assert_eq!(
        ready(store.run_standing(&run)).unwrap(),
        RunStanding::Leftover
    );
    assert_eq!(store.io.calls(), 10);
}

/// Case 61 (b): the whole run folder goes between the look and the read.
#[test]
fn case_61_b_a_run_folder_that_goes_before_the_read_makes_the_run_absent() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let run = r(0);
    tmp.hand(&run, RunStatus::Success);
    tmp.empty_active();

    store.io.before(8, mover(tmp.dir(&run), tmp.aside("moved")));
    assert_eq!(
        ready(store.run_standing(&run)).unwrap(),
        RunStanding::Absent
    );
    assert_eq!(store.io.calls(), 9);
}

/// Case 62: the folder of the run goes at each of the three steps of the removal.
#[test]
fn case_62_a_run_folder_that_goes_during_the_removal() {
    // (a) before the weight, (b) before the rename: nothing was there to remove.
    for at in [11, 15] {
        let tmp = Tmp::new();
        let store = tmp.store();
        let run = r(0);
        tmp.hand(&run, RunStatus::Success);
        tmp.empty_active();
        let whole = picture(&tmp.dir(&run));

        store
            .io
            .before(at, mover(tmp.dir(&run), tmp.aside("moved")));
        assert_eq!(
            ready(store.remove_run(&run, later())).unwrap(),
            RunRemoval::Kept(RunStanding::Absent),
            "operation {at}"
        );
        assert_eq!(store.io.calls(), at);
        assert!(fs::symlink_metadata(tmp.parked(&run)).is_err());
        assert_eq!(picture(&tmp.aside("moved")), whole, "operation {at}");
    }

    // (c) before the tree removal, from the parked name: the run is gone, and its weight
    // was taken.
    let tmp = Tmp::new();
    let store = tmp.store();
    let run = r(0);
    tmp.hand(&run, RunStatus::Success);
    tmp.empty_active();
    let whole = picture(&tmp.dir(&run));
    let w = weight(tmp.dir(&run));

    store
        .io
        .before(16, mover(tmp.parked(&run), tmp.aside("moved")));
    match ready(store.remove_run(&run, later())).unwrap() {
        RunRemoval::Removed { standing, freed } => {
            assert_eq!(standing, finished(0));
            assert_weight(freed, w);
        }
        kept => panic!("{kept:?}"),
    }
    assert_eq!(store.io.calls(), 16);
    assert!(fs::symlink_metadata(tmp.dir(&run)).is_err());
    assert!(fs::symlink_metadata(tmp.parked(&run)).is_err());
    assert_eq!(picture(&tmp.aside("moved")), whole);
}

/// The three start states of case 87, each with an empty folder `ACTIVE`.
#[derive(Debug, Clone, Copy)]
enum Start {
    Finished,
    Empty,
    Damaged,
}

impl Start {
    fn make(self, tmp: &Tmp, run: &RunRef) {
        match self {
            Start::Finished => tmp.hand(run, RunStatus::Success),
            Start::Empty => tmp.empty(run),
            Start::Damaged => write(&tmp.run(run), b"{"),
        }
        tmp.empty_active();
    }

    /// The number of the last look at the marker in `run_standing`: without a `run.json`
    /// there is no read.
    fn last_look(self) -> usize {
        match self {
            Start::Finished | Start::Damaged => 9,
            Start::Empty => 8,
        }
    }

    fn standing(self, tmp: &Tmp, run: &RunRef) -> RunStanding {
        match self {
            Start::Finished => finished(0),
            Start::Empty => RunStanding::Leftover,
            Start::Damaged => RunStanding::Damaged { path: tmp.run(run) },
        }
    }
}

/// Case 87: the marker is looked at after the read whatever the run state says. A marker
/// that the daemon writes directly before that look keeps a finished run, a leftover and a
/// damaged run alike, in all three methods.
#[test]
fn case_87_a_marker_written_before_the_last_look_keeps_every_kind_of_run() {
    let run = r(0);
    for start in [Start::Finished, Start::Empty, Start::Damaged] {
        // With the action: `run_standing`, `remove_run`, `remove_run_logs`.
        for method in 0..3 {
            let tmp = Tmp::new();
            let store = tmp.store();
            start.make(&tmp, &run);
            let before = tmp.seen();
            let marker = tmp.marker(&run);
            let write_marker = move || fs::write(marker, b"").unwrap();
            let what = format!("{start:?}, method {method}");
            match method {
                0 => {
                    store.io.before(start.last_look(), write_marker);
                    assert_eq!(
                        ready(store.run_standing(&run)).unwrap(),
                        RunStanding::Marked,
                        "{what}"
                    );
                    assert_eq!(store.io.calls(), start.last_look(), "{what}");
                }
                1 => {
                    store.io.before(start.last_look() + 1, write_marker);
                    assert_eq!(
                        ready(store.remove_run(&run, Timestamp::MAX)).unwrap(),
                        RunRemoval::Kept(RunStanding::Marked),
                        "{what}"
                    );
                    assert_eq!(store.io.calls(), start.last_look() + 1, "{what}");
                }
                _ => {
                    store.io.before(start.last_look() + 1, write_marker);
                    assert_eq!(
                        ready(store.remove_run_logs(&run)).unwrap(),
                        LogsRemoval::Kept(RunStanding::Marked),
                        "{what}"
                    );
                    assert_eq!(store.io.calls(), start.last_look() + 1, "{what}");
                }
            }
            assert!(
                fs::symlink_metadata(tmp.marker(&run)).unwrap().is_file(),
                "{what}: the action ran"
            );
            assert_eq!(
                without(tmp.seen(), &tmp.relative(&tmp.marker(&run))),
                before,
                "{what}: unchanged but for the marker"
            );
        }

        // Without the action.
        let tmp = Tmp::new();
        let store = tmp.store();
        start.make(&tmp, &run);
        let standing = start.standing(&tmp, &run);
        assert_eq!(ready(store.run_standing(&run)).unwrap(), standing);
        let logs = ready(store.remove_run_logs(&run)).unwrap();
        match start {
            Start::Finished => assert_eq!(
                logs,
                LogsRemoval::Removed {
                    freed: TreeSize::default()
                }
            ),
            Start::Empty | Start::Damaged => {
                assert_eq!(logs, LogsRemoval::Kept(standing.clone()));
            }
        }
        match ready(store.remove_run(&run, Timestamp::MAX)).unwrap() {
            RunRemoval::Removed { standing: was, .. } => assert_eq!(was, standing),
            kept => panic!("{start:?}: {kept:?}"),
        }
        assert!(fs::symlink_metadata(tmp.dir(&run)).is_err());
    }
}

/// Case 88: the second look at the marker is made also when nothing was at `ACTIVE`.
#[test]
fn case_88_a_marker_in_a_folder_active_that_is_made_during_the_call_is_found() {
    let run = r(0);
    for (method, at) in [(0, 8), (1, 9)] {
        let tmp = Tmp::new();
        let store = tmp.store();
        tmp.hand(&run, RunStatus::Success);
        let before = tmp.seen();
        let marker = tmp.marker(&run);
        let action = move || write(&marker, b"");
        if method == 0 {
            store.io.before(at, action);
            assert_eq!(
                ready(store.run_standing(&run)).unwrap(),
                RunStanding::Marked
            );
        } else {
            store.io.before(at, action);
            assert_eq!(
                ready(store.remove_run(&run, later())).unwrap(),
                RunRemoval::Kept(RunStanding::Marked)
            );
        }
        assert_eq!(store.io.calls(), at, "method {method}");
        assert_eq!(
            without(tmp.seen(), "/active"),
            before,
            "unchanged but for ACTIVE and the marker"
        );
        assert!(fs::symlink_metadata(tmp.marker(&run)).unwrap().is_file());
    }
}

// ---------------------------------------------------------------------------------------
// Case 63: the logs.
// ---------------------------------------------------------------------------------------

/// A finished run by hand with the logs of the attempts 1, 2 and 3 in one step folder, and
/// an empty folder `ACTIVE`. The operations of `remove_run_logs` are then: 1 the owner, 2
/// to 10 the examination, 11 the look at `STEPS(r)`, 12 its listing, 13 the listing of the
/// step folder, and a look and a removal for each log from 14 on.
fn three_logs(tmp: &Tmp, run: &RunRef) -> [String; 3] {
    tmp.hand(run, RunStatus::Success);
    tmp.empty_active();
    let logs = [1, 2, 3].map(|n| format!("{}/fetch/attempt-{n}.log", tmp.steps(run)));
    for (log, len) in logs.iter().zip([10, 20, 40]) {
        write(log, &vec![b'x'; len]);
    }
    logs
}

fn left(logs: &[String; 3]) -> Vec<&String> {
    logs.iter()
        .filter(|log| fs::symlink_metadata(log).is_ok())
        .collect()
}

/// Case 63 (a): a removal that the storage refuses ends the call, and the call can be
/// repeated.
#[test]
fn case_63_a_a_refused_removal_of_a_log_ends_the_call_which_can_be_repeated() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let run = r(0);
    let logs = three_logs(&tmp, &run);

    store.io.set_fault(Some(Fault::At(17)));
    let error = ready(store.remove_run_logs(&run)).unwrap_err();
    let (variant, path) = refused(&error);
    assert_eq!(variant, "Remove");
    assert!(logs.contains(&path), "{path}");
    let still = left(&logs);
    assert_eq!(still.len(), 2, "exactly one log is gone");
    assert!(
        still.contains(&&path),
        "the log of the refusal is still there"
    );
    let rest: u64 = still
        .iter()
        .map(|log| fs::metadata(log).unwrap().len())
        .sum();

    store.io.set_fault(None);
    match ready(store.remove_run_logs(&run)).unwrap() {
        LogsRemoval::Removed { freed } => {
            assert_eq!((freed.entries, freed.bytes), (2, rest));
        }
        kept => panic!("{kept:?}"),
    }
    assert!(left(&logs).is_empty());
    // PB3: 1 look, 2 listings, and a look and a removal for each of the two logs.
    assert_eq!(store.io.calls(), 10 + 3 + 4);
}

/// Case 63 (b): a listing that the storage refuses ends the call before anything is removed.
#[test]
fn case_63_b_a_refused_listing_of_steps_changes_nothing() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let run = r(0);
    three_logs(&tmp, &run);
    let before = tmp.seen();

    store.io.set_fault(Some(Fault::At(12)));
    let error = ready(store.remove_run_logs(&run)).unwrap_err();
    assert_eq!(refused(&error), ("ListFolder", tmp.steps(&run)));
    assert_eq!(tmp.seen(), before);
}

/// Case 63 (c): a log that is gone at its look is not counted and is no error.
#[test]
fn case_63_c_a_log_that_is_gone_at_its_look_is_not_counted() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let run = r(0);
    let logs = three_logs(&tmp, &run);

    // After the listing of the step folder and before the first look: whichever log is
    // looked at first, this one is in the list of the call and gone when its turn comes.
    store
        .io
        .before(14, mover(logs[1].clone(), tmp.aside("log")));
    match ready(store.remove_run_logs(&run)).unwrap() {
        LogsRemoval::Removed { freed } => assert_eq!((freed.entries, freed.bytes), (2, 50)),
        kept => panic!("{kept:?}"),
    }
    assert!(left(&logs).is_empty());
    // Three looks and two removals.
    assert_eq!(store.io.calls(), 13 + 5);
}

/// PL5: a log that is gone at its removal, after its look, is not counted either.
#[test]
fn a_log_that_is_gone_at_its_removal_is_not_counted() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let run = r(0);
    let logs = three_logs(&tmp, &run);

    // Directly before the first removal the whole step folder is moved away, with the log
    // that was just looked at.
    let step_dir = format!("{}/fetch", tmp.steps(&run));
    store.io.before(15, mover(step_dir, tmp.aside("fetch")));
    assert_eq!(
        ready(store.remove_run_logs(&run)).unwrap(),
        LogsRemoval::Removed {
            freed: TreeSize::default()
        }
    );
    assert!(left(&logs).is_empty());
    // The moved logs are whole: nothing was removed through another path.
    assert_eq!(fs::read_dir(tmp.aside("fetch")).unwrap().count(), 3);
}

// ---------------------------------------------------------------------------------------
// Cases 64, 90 and 93: the sweep.
// ---------------------------------------------------------------------------------------

/// Two parked folders in two workflow folders of one space, and one old temporary marker
/// file. The operations of a sweep are then: 1 the owner, 2 the look at `RUNS`, 3 the look
/// at `ACTIVE`, 4 the listing of `RUNS`, 5 the listing of the space folder, 6 the listing
/// of the first workflow folder, 7 the weight of its parked folder, 8 to 10 the three
/// looks, 11 the tree removal, 12 to 17 the same for the second workflow folder, 18 the
/// listing of `ACTIVE`, 19 the look at the temporary file and 20 its removal.
fn two_parked(tmp: &Tmp) -> ([String; 2], String) {
    let parked = [tmp.parked(&r(0)), tmp.parked(&rr("team", "billing", 1))];
    write(&format!("{}/file", parked[0]), b"12345");
    write(&format!("{}/steps/fetch/file", parked[1]), b"123");
    let temporary = tmp.temporary_marker(&r(2));
    write(&temporary, b"abc");
    (parked, temporary)
}

fn there(paths: &[String; 2]) -> Vec<&String> {
    paths
        .iter()
        .filter(|path| fs::symlink_metadata(path).is_ok())
        .collect()
}

/// The start of case 64 swept without a switch: the count of the operations.
#[test]
fn case_64_a_sweep_removes_both_parked_folders_and_the_temporary_file() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let (parked, temporary) = two_parked(&tmp);
    let mut want = weight(&parked[0]);
    want.add(weight(&parked[1]));
    want.add(weight(&temporary));

    store.io.set_fault(None);
    let sweep = ready(store.sweep_leftovers(later())).unwrap();
    assert_eq!((sweep.parked, sweep.temporary, sweep.failed), (2, 1, 0));
    assert!(sweep.first_failure.is_none());
    assert_weight(sweep.freed, want);
    assert_eq!(store.io.calls(), 20);
    assert!(there(&parked).is_empty());
    assert!(fs::symlink_metadata(&temporary).is_err());
}

/// Case 64 (a): a tree removal that fails is gone past.
#[test]
fn case_64_a_a_refused_tree_removal_is_counted_and_the_sweep_goes_on() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let (parked, temporary) = two_parked(&tmp);

    store.io.set_fault(Some(Fault::At(11)));
    let sweep = ready(store.sweep_leftovers(later())).unwrap();
    assert_eq!((sweep.parked, sweep.temporary, sweep.failed), (1, 1, 1));
    let still = there(&parked);
    assert_eq!(still.len(), 1);
    assert_eq!(
        refused(&sweep.first_failure.unwrap()),
        ("RemoveFolder", still[0].clone())
    );
    assert!(fs::symlink_metadata(&temporary).is_err());
}

/// Case 64 (b): a listing that fails is gone past.
#[test]
fn case_64_b_a_refused_listing_of_a_workflow_folder_is_counted_and_the_sweep_goes_on() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let (parked, temporary) = two_parked(&tmp);

    store.io.set_fault(Some(Fault::At(6)));
    let sweep = ready(store.sweep_leftovers(later())).unwrap();
    assert_eq!((sweep.parked, sweep.temporary, sweep.failed), (1, 1, 1));
    let still = there(&parked);
    assert_eq!(still.len(), 1);
    let workflow_dir = Path::new(still[0]).parent().unwrap().to_str().unwrap();
    assert_eq!(
        refused(&sweep.first_failure.unwrap()),
        ("ListFolder", workflow_dir.to_owned())
    );
    assert!(fs::symlink_metadata(&temporary).is_err());
}

/// Case 64 (c): the owner and the two first looks end the call, before anything is removed.
#[test]
fn case_64_c_a_refusal_at_one_of_the_first_three_operations_ends_the_sweep() {
    let tmp = Tmp::new();
    let store = tmp.store();
    two_parked(&tmp);
    let before = tmp.seen();

    for (n, path) in [(1, tmp.root.clone()), (2, tmp.runs()), (3, tmp.active())] {
        store.io.set_fault(Some(Fault::At(n)));
        let error = ready(store.sweep_leftovers(later())).unwrap_err();
        assert!(matches!(error, PruneError::Storage(_)), "{error:?}");
        assert_eq!(refused(&error), ("Inspect", path), "operation {n}");
        assert_eq!(store.io.calls(), n);
        assert_eq!(tmp.seen(), before, "operation {n}");
    }
}

/// Case 64 (d): a refused look after the weighing leaves that parked folder.
#[test]
fn case_64_d_a_refused_look_after_the_weighing_leaves_the_parked_folder() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let (parked, temporary) = two_parked(&tmp);
    let first = format!(
        "{}/{}",
        tmp.space_of(&r(0)),
        first_listed(&tmp.space_of(&r(0)))
    );

    store.io.set_fault(Some(Fault::At(8)));
    let sweep = ready(store.sweep_leftovers(later())).unwrap();
    assert_eq!((sweep.parked, sweep.temporary, sweep.failed), (1, 1, 1));
    assert_eq!(
        refused(&sweep.first_failure.unwrap()),
        ("Inspect", tmp.runs())
    );
    let still = there(&parked);
    assert_eq!(still.len(), 1);
    assert!(
        still[0].starts_with(&format!("{first}/")),
        "the parked folder of that weighing is still there: {still:?}"
    );
    assert!(fs::symlink_metadata(&temporary).is_err());
}

/// Case 90: a folder above a parked folder is swapped for a link, or goes, between the
/// weighing and the looks that stand before the tree removal.
#[test]
fn case_90_a_folder_swapped_after_the_weighing_stops_the_removal_of_the_parked_folder() {
    let run = r(0);
    for case in ['a', 'b', 'c', 'd'] {
        let tmp = Tmp::new();
        let out = Out::new();
        let store = tmp.store();
        write(&format!("{}/file", tmp.parked(&run)), b"12345");
        let name = layout::parked_name(&run.run_id);
        write(&out.at(&format!("wf/{name}/file")), b"outside");
        write(&out.at(&format!("space/portal-export/{name}/file")), b"o");
        write(
            &out.at(&format!("runs/team/portal-export/{name}/file")),
            b"o",
        );
        let outside = out.seen();

        let (at, folder, target) = match case {
            'a' => (8, tmp.runs(), Some(out.at("runs"))),
            'b' => (9, tmp.space_of(&run), Some(out.at("space"))),
            'c' => (10, tmp.wf_of(&run), Some(out.at("wf"))),
            _ => (10, tmp.wf_of(&run), None),
        };
        let whole = picture(&folder);
        match &target {
            Some(target) => store.io.before(
                at,
                swapper(folder.clone(), tmp.aside("moved"), target.clone()),
            ),
            None => store
                .io
                .before(at, mover(folder.clone(), tmp.aside("moved"))),
        }
        let sweep = ready(store.sweep_leftovers(later())).unwrap();
        assert_eq!(store.io.calls(), at, "case {case}: nothing after the look");
        assert_eq!((sweep.parked, sweep.temporary), (0, 0), "case {case}");
        assert_eq!(sweep.freed, TreeSize::default(), "case {case}");
        match target {
            Some(_) => {
                assert_eq!(sweep.failed, 1, "case {case}");
                let failure = sweep.first_failure.unwrap();
                assert!(matches!(failure, PruneError::NotAFolder { .. }));
                assert_eq!(refused(&failure), ("NotAFolder", folder), "case {case}");
            }
            None => {
                assert_eq!(sweep.failed, 0, "case {case}");
                assert!(sweep.first_failure.is_none(), "case {case}");
            }
        }
        // The folder that was moved is whole, with its parked folder.
        let moved = picture(&tmp.aside("moved"));
        assert_eq!(moved, whole, "case {case}");
        assert_eq!(parked_names(&moved).len(), 1, "case {case}");
        assert_eq!(out.seen(), outside, "case {case}: OUT is unchanged");
    }
}

/// Runs in two workflow folders of one space, and one parked folder in each of the two.
fn two_workflows(tmp: &Tmp) -> [RunRef; 2] {
    let runs = [r(0), rr("team", "billing", 1)];
    for run in &runs {
        tmp.hand(run, RunStatus::Success);
        tmp.hand(
            &RunRef {
                run_id: id(5),
                ..run.clone()
            },
            RunStatus::Success,
        );
        write(&format!("{}/file", tmp.parked(run)), b"1234567");
    }
    runs
}

/// The run of `two_workflows` whose workflow folder a listing of the space folder gives
/// first, and the other one.
fn first_and_other(tmp: &Tmp, runs: [RunRef; 2]) -> (RunRef, RunRef) {
    let first = first_listed(&tmp.space_of(&runs[0]));
    let [one, two] = runs;
    if one.workflow.as_str() == first {
        (one, two)
    } else {
        (two, one)
    }
}

/// Case 93 (a): a workflow folder that is gone when it is listed gives no entries.
#[test]
fn case_93_a_a_workflow_folder_that_goes_before_its_listing_gives_no_runs() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let (first, other) = first_and_other(&tmp, two_workflows(&tmp));
    let whole = picture(&tmp.wf_of(&first));

    // 1 the look at `RUNS`, 2 its listing, 3 the listing of the space folder, 4 the listing
    // of the first workflow folder.
    store
        .io
        .before(4, mover(tmp.wf_of(&first), tmp.aside("moved")));
    let answer = page(&store, None, 10);
    assert_eq!(
        answer.runs,
        [
            other.clone(),
            RunRef {
                run_id: id(5),
                ..other
            }
        ]
    );
    assert_eq!(answer.next, None);
    assert_eq!(answer.foreign, ForeignEntries::default());
    assert_eq!(store.io.calls(), 5);
    assert_eq!(picture(&tmp.aside("moved")), whole);
}

/// Case 93 (b) and (c): a parked folder that is gone at its weighing or at its tree removal
/// is passed over, is no failure and is not counted.
#[test]
fn case_93_b_c_a_parked_folder_that_goes_during_the_sweep_is_passed_over() {
    for at in [7, 11] {
        let tmp = Tmp::new();
        let store = tmp.store();
        let (first, other) = first_and_other(&tmp, two_workflows(&tmp));
        let whole = picture(&tmp.parked(&first));
        let w = weight(tmp.parked(&other));

        store
            .io
            .before(at, mover(tmp.parked(&first), tmp.aside("moved")));
        let sweep = ready(store.sweep_leftovers(later())).unwrap();
        assert_eq!(
            (sweep.parked, sweep.temporary, sweep.failed),
            (1, 0, 0),
            "operation {at}"
        );
        assert!(sweep.first_failure.is_none());
        assert_eq!(sweep.freed.entries, w.entries, "operation {at}");
        assert_eq!(sweep.freed.bytes, w.bytes, "operation {at}");
        assert_eq!(picture(&tmp.aside("moved")), whole, "operation {at}");
        assert!(fs::symlink_metadata(tmp.parked(&other)).is_err());
        // No run folder went with a parked folder.
        assert_eq!(page(&store, None, 10).runs.len(), 4);
    }
}

// ---------------------------------------------------------------------------------------
// Case 89: a folder above the run is swapped between the weighing and the rename.
// ---------------------------------------------------------------------------------------

/// Case 89: the looks that stand before the rename find a folder above the run that was
/// swapped for a link during the weighing, and nothing is renamed or removed anywhere.
#[test]
fn case_89_a_folder_swapped_after_the_weighing_stops_the_removal_of_the_run() {
    let run = r(0);
    for case in ['a', 'b', 'c', 'd'] {
        let tmp = Tmp::new();
        let out = Out::new();
        let store = tmp.store();
        full(&store, &run, RunStatus::Success);
        let id = run.run_id.as_str();
        run_folder(
            &out.at(&format!("runs/team/portal-export/{id}")),
            &run,
            RunStatus::Success,
        );
        run_folder(
            &out.at(&format!("space/portal-export/{id}")),
            &run,
            RunStatus::Success,
        );
        run_folder(&out.at(&format!("wf/{id}")), &run, RunStatus::Success);
        let outside = out.seen();

        let (at, folder, target) = match case {
            'a' => (12, tmp.runs(), Some(out.at("runs"))),
            'b' => (13, tmp.space_of(&run), Some(out.at("space"))),
            'c' => (14, tmp.wf_of(&run), Some(out.at("wf"))),
            _ => (14, tmp.wf_of(&run), None),
        };
        let whole = picture(&folder);
        match &target {
            Some(target) => store.io.before(
                at,
                swapper(folder.clone(), tmp.aside("moved"), target.clone()),
            ),
            None => store
                .io
                .before(at, mover(folder.clone(), tmp.aside("moved"))),
        }
        let removal = ready(store.remove_run(&run, later())).unwrap();
        assert_eq!(store.io.calls(), at, "case {case}: nothing after the look");
        match target {
            Some(_) => {
                assert_eq!(removal, RunRemoval::Kept(blocked(folder)), "case {case}");
            }
            None => assert_eq!(
                removal,
                RunRemoval::Kept(RunStanding::Absent),
                "case {case}"
            ),
        }
        assert_eq!(picture(&tmp.aside("moved")), whole, "case {case}");
        assert_eq!(out.seen(), outside, "case {case}: OUT is unchanged");
        for seen in [picture(&tmp.top), out.seen()] {
            assert!(parked_names(&seen).is_empty(), "case {case}: {seen:?}");
        }
    }
}

// ---------------------------------------------------------------------------------------
// Case 91: only the owner of the data root removes.
// ---------------------------------------------------------------------------------------

/// A finished run with a log, a parked folder with a file and an old temporary marker file.
fn owned_start(tmp: &Tmp, store: &FileStore) -> u32 {
    full(store, &r(0), RunStatus::Success);
    write(&format!("{}/file", tmp.parked(&r(1))), b"12345");
    write(&tmp.temporary_marker(&r(2)), b"abc");
    fs::metadata(&tmp.root).unwrap().uid()
}

/// The three methods that remove, as the user `user`: each refuses after one operation.
fn assert_not_owner(tmp: &Tmp, store: &FileStore, owner: u32, user: u32) {
    let before = tmp.seen();
    let want = (
        "NotOwner",
        format!("{} owner {owner} user {user}", tmp.root),
    );
    store.io.set_user(Some(user));

    store.io.set_fault(None);
    let error = ready(store.remove_run(&r(0), later())).unwrap_err();
    assert_eq!(refused(&error), want);
    assert_eq!(store.io.calls(), 1);

    store.io.set_fault(None);
    let error = ready(store.remove_run_logs(&r(0))).unwrap_err();
    assert_eq!(refused(&error), want);
    assert_eq!(store.io.calls(), 1);

    store.io.set_fault(None);
    let error = ready(store.sweep_leftovers(later())).unwrap_err();
    assert_eq!(refused(&error), want);
    assert_eq!(store.io.calls(), 1);

    assert_eq!(
        tmp.seen(),
        before,
        "nothing was changed for the user {user}"
    );
}

/// Case 91 (a): another user is refused by the three methods that remove, and the three
/// reading methods do not ask.
#[test]
fn case_91_a_a_user_that_does_not_own_the_data_root_is_refused() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let owner = owned_start(&tmp, &store);
    let listed = page(&store, None, 10);
    let standing = ready(store.run_standing(&r(0))).unwrap();
    let size = ready(store.runs_size()).unwrap();
    assert_eq!(listed.runs, [r(0)]);
    assert_eq!(standing, finished(0));

    assert_not_owner(&tmp, &store, owner, owner + 1);

    assert_eq!(page(&store, None, 10), listed);
    assert_eq!(ready(store.run_standing(&r(0))).unwrap(), standing);
    assert_eq!(ready(store.runs_size()).unwrap(), size);
}

/// Case 91 (b): the user root is refused like any other when it is not the owner.
#[test]
fn case_91_b_the_user_root_is_refused_when_it_does_not_own_the_data_root() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let owner = owned_start(&tmp, &store);
    assert_ne!(
        owner, 0,
        "case 91 (b) cannot give its verdict: the test runs as the user root, which owns \
         its temporary folder"
    );
    assert_not_owner(&tmp, &store, owner, 0);
}

/// Case 91 (c): nothing is told, and the user of the test owns its temporary folder.
#[test]
fn case_91_c_the_owner_of_the_data_root_removes() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let owner = owned_start(&tmp, &store);
    // The answer that the comparison uses when nothing is told is the one of the platform
    // module, and the test owns what it made.
    assert_eq!(store.io.user(), pero_platform::current_uid());
    assert_eq!(store.io.user(), owner);

    let logs = ready(store.remove_run_logs(&r(0))).unwrap();
    assert!(matches!(logs, LogsRemoval::Removed { freed } if freed.entries == 1));
    let removal = ready(store.remove_run(&r(0), later())).unwrap();
    assert!(matches!(removal, RunRemoval::Removed { .. }), "{removal:?}");
    let sweep = ready(store.sweep_leftovers(later())).unwrap();
    assert_eq!((sweep.parked, sweep.temporary, sweep.failed), (1, 1, 0));
}

/// PG7: with no data root there is nothing to compare, and the call goes on, whoever asks.
#[test]
fn without_a_data_root_nobody_is_refused() {
    let tmp = Tmp::new();
    let store = tmp.store();
    store.io.set_user(Some(u32::MAX));
    assert_eq!(
        ready(store.remove_run(&r(0), later())).unwrap(),
        RunRemoval::Kept(RunStanding::Absent)
    );
    assert_eq!(
        ready(store.remove_run_logs(&r(0))).unwrap(),
        LogsRemoval::Kept(RunStanding::Absent)
    );
    let sweep = ready(store.sweep_leftovers(later())).unwrap();
    assert_eq!((sweep.parked, sweep.temporary, sweep.failed), (0, 0, 0));
    assert!(fs::symlink_metadata(&tmp.root).is_err());
}

// ---------------------------------------------------------------------------------------
// Case 65: the helpers that weigh and remove a tree.
// ---------------------------------------------------------------------------------------

/// Case 65: the weight and the tree removal follow no link, at their path or below it.
#[test]
fn case_65_the_weight_and_the_tree_removal_follow_no_link() {
    let tmp = Tmp::new();
    let out = Out::new();
    write(&out.at("folder/big"), &vec![b'o'; 1_000]);
    let t = tmp.aside("data/t");
    write_synced(&format!("{t}/file"), b"0123456789");
    fs::create_dir(format!("{t}/empty")).unwrap();
    symlink(out.at("folder"), format!("{t}/link")).unwrap();
    symlink(out.at("nothing"), format!("{t}/dangling")).unwrap();
    let l = tmp.aside("data/l");
    symlink(out.at("folder"), &l).unwrap();
    let nothing = tmp.aside("data/nothing");
    let outside = out.seen();
    // T3: every path of this test that is removed lies below the data root of the test.
    let store = tmp.store();
    let io = &store.io;

    io.set_fault(None);
    let weighed = io.weigh(&t).unwrap().unwrap();
    assert_eq!(io.calls(), 1, "a walk is one file operation");
    let whole = weighed.whole();
    assert_eq!((whole.entries, whole.bytes), (5, 10));
    assert_eq!((weighed.own.entries, weighed.own.bytes), (1, 0));
    assert_eq!((weighed.inside.entries, weighed.inside.bytes), (4, 10));
    // The space on disk is the blocks of every entry, folders and links included. On a
    // file system whose folders report blocks, such as ext4, this fails a sum that counts
    // the blocks of the files alone.
    assert_eq!(whole, weight(&t));
    assert_eq!(whole.on_disk % 512, 0);
    assert!(whole.on_disk >= fs::metadata(format!("{t}/file")).unwrap().blocks() * 512);

    let link = io.weigh(&l).unwrap().unwrap();
    assert_eq!((link.whole().entries, link.whole().bytes), (1, 0));
    assert_eq!(link.inside, TreeSize::default());
    assert_eq!(link.whole(), weight(&l));
    assert!(io.weigh(&nothing).unwrap().is_none());

    let (kind, looked) = io.look_with_length(&format!("{t}/file")).unwrap().unwrap();
    assert_eq!(kind, Kind::File);
    assert_eq!(looked, weight(format!("{t}/file")));
    let (kind, looked) = io.look_with_length(&format!("{t}/link")).unwrap().unwrap();
    assert_eq!(kind, Kind::Other);
    assert_eq!((looked.entries, looked.bytes), (1, 0));
    assert!(io.look_with_length(&nothing).unwrap().is_none());

    assert!(io.remove_tree(&t).unwrap());
    assert!(fs::symlink_metadata(&t).is_err());
    assert_eq!(out.seen(), outside);
    assert!(!io.remove_tree(&nothing).unwrap(), "nothing was there");
    // Whatever the helper answers for a link at its path, what the link leads to stays.
    let _ = io.remove_tree(&l);
    assert_eq!(out.seen(), outside);

    // The rename says when nothing was at the old name, and moves a link as a link.
    assert!(!io.rename(&nothing, &tmp.aside("data/other")).unwrap());
    symlink(out.at("folder"), &l).ok();
    assert!(io.rename(&l, &tmp.aside("data/moved")).unwrap());
    assert!(
        fs::symlink_metadata(tmp.aside("data/moved"))
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(out.seen(), outside);

    // The owner is asked following a link, and nothing gives nothing.
    let me = fs::metadata(&tmp.top).unwrap().uid();
    assert_eq!(io.owner(&tmp.root).unwrap(), Some(me));
    assert_eq!(io.owner(&tmp.aside("data/moved")).unwrap(), Some(me));
    assert_eq!(io.owner(&nothing).unwrap(), None);
}

/// The failure switch of the five helpers: each failure is reported as the system's.
#[test]
fn a_failure_of_the_switch_is_reported_as_the_one_of_the_system() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let io = &store.io;
    let path = tmp.aside("data/x");
    let to = tmp.aside("data/y");
    io.set_fault(Some(Fault::From(1)));
    assert_eq!(
        refused(&io.rename(&path, &to).unwrap_err()),
        ("Park", format!("{path} -> {to}"))
    );
    assert_eq!(
        refused(&io.remove_tree(&path).unwrap_err()),
        ("RemoveFolder", path.clone())
    );
    assert_eq!(
        storage(&io.weigh(&path).unwrap_err()),
        ("Inspect", path.clone())
    );
    assert_eq!(
        storage(&io.look_with_length(&path).unwrap_err()),
        ("Inspect", path.clone())
    );
    assert_eq!(
        storage(&io.owner(&path).unwrap_err()),
        ("Inspect", path.clone())
    );
    assert_eq!(io.calls(), 5);
    // The user of the process is no file operation.
    let _ = io.user();
    assert_eq!(io.calls(), 5);
}

// ---------------------------------------------------------------------------------------
// Cases 66 to 68: the names, the age and the selection.
// ---------------------------------------------------------------------------------------

/// Case 66: the names of section 7.
#[test]
fn case_66_the_parked_name_the_log_names_and_the_temporary_marker_name() {
    let parked = layout::parked_name(&id(0));
    assert_eq!(parked, ".2026-12-10T03-00-00Z_0000.removed");
    assert_eq!(layout::run_of_parked_name(&parked), Some(id(0)));
    let layout = Layout::new("/d");
    assert_eq!(
        layout.parked_dir(&r(0)),
        "/d/runs/team/portal-export/.2026-12-10T03-00-00Z_0000.removed"
    );
    for foreign in [
        "2026-12-10T03-00-00Z_0000.removed",
        ".2026-12-10T03-00-00Z_0000",
        ".2026-12-10T03-00-00Z_0000.removed.bak",
        "..2026-12-10T03-00-00Z_0000.removed",
        ".notanid.removed",
        ".2026-13-40T25-61-61Z_k7f2.removed",
        ".removed",
        "",
    ] {
        assert_eq!(layout::run_of_parked_name(foreign), None, "{foreign:?}");
    }

    for log in ["attempt-1.log", "attempt-10.log", "attempt-4294967295.log"] {
        assert!(layout::is_log_name(log), "{log}");
        assert!(!layout::is_temporary_log_name(log), "{log}");
    }
    for foreign in [
        "attempt-0.log",
        "attempt-01.log",
        "attempt-.log",
        "attempt-3.LOG",
        "attempt-1.log.bak",
        "xattempt-1.log",
        "attempt-4294967296.log",
        ".attempt-1.log",
        "attempt-2.log.tmp",
        "attempt--1.log",
        "attempt-+1.log",
        "attempt-1.result.json",
        "attempt-\u{661}.log",
        "",
    ] {
        assert!(!layout::is_log_name(foreign), "{foreign:?}");
        assert!(!layout::is_temporary_log_name(foreign), "{foreign:?}");
    }
    assert!(layout::is_temporary_log_name(".attempt-2.log.tmp"));
    assert!(!layout::is_log_name(".attempt-2.log.tmp"));
    for foreign in [
        ".attempt-2.result.json.tmp",
        ".attempt-0.log.tmp",
        "..attempt-2.log.tmp",
        ".attempt-2.log.tmp.tmp",
    ] {
        assert!(!layout::is_temporary_log_name(foreign), "{foreign:?}");
    }

    let two = id(2);
    assert_eq!(
        layout::run_of_temporary_marker_name(
            ".team.portal-export.2026-12-10T03-00-00Z_0000.json.tmp"
        ),
        Some(r(0))
    );
    for foreign in [
        ".x.tmp".to_owned(),
        ".team.portal-export.notanid.json.tmp".to_owned(),
        format!(".team.{two}.json.tmp"),
        format!("team.portal-export.{two}.json.tmp"),
        format!(".team.portal-export.{two}.json"),
        format!("team.portal-export.{two}.json"),
        format!("..team.portal-export.{two}.json.tmp"),
    ] {
        assert_eq!(
            layout::run_of_temporary_marker_name(&foreign),
            None,
            "{foreign:?}"
        );
    }

    assert_eq!(
        layout::space_of_folder_name("team"),
        Some("team".parse().unwrap())
    );
    for foreign in ["Bad", ".hidden", "a/b", ""] {
        assert_eq!(layout::space_of_folder_name(foreign), None, "{foreign:?}");
    }
    assert_eq!(
        layout::listed_entry("/d/active", ".x.tmp"),
        "/d/active/.x.tmp"
    );
}

/// Case 67: a run id is old when its creation time lies the grace period before `now`.
#[test]
fn case_67_a_run_id_is_old_one_hour_after_its_creation_time() {
    assert_eq!(PRUNE_GRACE, Duration::from_secs(3_600));
    assert!(!is_old(&id(0), young(0)));
    assert!(!is_old(&id(0), Timestamp::UNIX_EPOCH));
    assert!(!is_old(&id(0), id(0).start()));
    assert!(is_old(&id(0), old(0)));
    assert!(is_old(&id(0), Timestamp::MAX));

    // The creation time plus the grace period is beyond the last moment there is.
    let last = RunId::new(Timestamp::MAX, 0);
    assert!(last.start().checked_add(PRUNE_GRACE).is_none());
    assert!(!is_old(&last, Timestamp::MAX));
}

/// Case 68: the selection holds one page and one address more, whatever it is offered.
#[test]
fn case_68_the_selection_never_holds_more_than_the_page_and_one() {
    let mut oldest = Oldest::new(11);
    // 7919 and 5000 share no factor, so every number from 0 to 4999 comes once.
    for n in 0..5_000_u64 {
        oldest.offer(&r((n * 7_919) % 5_000));
        assert!(oldest.held.len() <= 11);
    }
    assert_eq!(oldest.held, (0..11).map(r).collect::<Vec<_>>());
    assert_eq!(oldest.held.capacity(), 11, "it never grew");
    // An address that is held already is no offer.
    oldest.offer(&r(3));
    assert_eq!(oldest.held, (0..11).map(r).collect::<Vec<_>>());
}

// ---------------------------------------------------------------------------------------
// What the frozen acceptance tests leave open (`notes.md`, "Acceptance tests").
// ---------------------------------------------------------------------------------------

/// PO3: the order is run id, then space, then workflow. With the same run id under two
/// spaces and two workflows whose names rise against each other, the order by run id,
/// workflow, space would be the other way round.
#[test]
fn the_oldest_first_order_compares_the_space_before_the_workflow() {
    let a_w = rr("a", "w", 1);
    let b_v = rr("b", "v", 1);
    assert_eq!(oldest_first(&a_w, &b_v), Ordering::Less);
    assert_eq!(oldest_first(&b_v, &a_w), Ordering::Greater);
    assert_eq!(oldest_first(&a_w, &a_w), Ordering::Equal);
    // The run id decides before both names.
    assert_eq!(oldest_first(&rr("z", "z", 0), &a_w), Ordering::Less);
    assert_eq!(
        oldest_first(&rr("a", "a", 2), &rr("z", "z", 1)),
        Ordering::Greater
    );

    let tmp = Tmp::new();
    let store = tmp.store();
    for run in [&b_v, &a_w, &rr("a", "v", 2), &rr("b", "w", 0)] {
        tmp.empty(run);
    }
    let all = [rr("b", "w", 0), a_w.clone(), b_v.clone(), rr("a", "v", 2)];
    assert_eq!(page(&store, None, 10).runs, all);
    // The cursor and the page boundary use the same order.
    let first = page(&store, None, 2);
    assert_eq!(first.runs, all[..2]);
    assert_eq!(first.next, Some(a_w.clone()));
    let second = page(&store, Some(a_w), 2);
    assert_eq!(second.runs, all[2..]);
    assert_eq!(second.next, None);
    assert_eq!(page(&store, Some(b_v), 10).runs, all[3..]);
}

/// PS8: the times of a finished run are those of the file, not those of the run id.
#[test]
fn the_times_of_a_finished_run_are_taken_from_the_run_state() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let run = r(0);
    let started_at = plus(run.run_id.start(), 12_345);
    let ended_at = plus(started_at, 99);
    for (ended_at, status) in [
        (Some(ended_at), RunStatus::Failed),
        (None, RunStatus::Cancelled),
    ] {
        let written = RunState {
            started_at,
            ended_at,
            ..state(&run, status)
        };
        write(&tmp.run(&run), &written.to_json().unwrap());
        assert_ne!(started_at, run.run_id.start());
        assert_eq!(
            ready(store.run_standing(&run)).unwrap(),
            RunStanding::Finished {
                status,
                started_at,
                ended_at,
            }
        );
    }
}

/// PS8 and PN2: a run with a marker is `Marked` also when its run state is damaged, and
/// nothing of it is removed.
#[test]
fn a_damaged_run_with_a_marker_is_marked_and_kept() {
    let tmp = Tmp::new();
    let store = tmp.store();
    write(&tmp.run(&r(0)), b"{");
    write(&tmp.marker(&r(0)), b"");
    write(&format!("{}/fetch/attempt-1.log", tmp.steps(&r(0))), LOG);
    write(&tmp.run(&r(1)), b"");
    write(&tmp.marker(&r(1)), b"not a marker");
    let before = tmp.seen();

    for run in [r(0), r(1)] {
        assert_eq!(
            ready(store.run_standing(&run)).unwrap(),
            RunStanding::Marked
        );
        assert_eq!(
            ready(store.remove_run(&run, Timestamp::MAX)).unwrap(),
            RunRemoval::Kept(RunStanding::Marked)
        );
        assert_eq!(
            ready(store.remove_run_logs(&run)).unwrap(),
            LogsRemoval::Kept(RunStanding::Marked)
        );
    }
    let sweep = ready(store.sweep_leftovers(Timestamp::MAX)).unwrap();
    assert_eq!((sweep.parked, sweep.temporary, sweep.failed), (0, 0, 0));
    assert_eq!(tmp.seen(), before);

    // Without the marker the same run is damaged.
    let tmp = Tmp::new();
    let store = tmp.store();
    write(&tmp.run(&r(0)), b"{");
    tmp.empty_active();
    assert_eq!(
        ready(store.run_standing(&r(0))).unwrap(),
        RunStanding::Damaged {
            path: tmp.run(&r(0))
        }
    );
}

/// PK2 and PW1: a sweep goes through no link at `RUNS`.
#[test]
fn a_sweep_goes_through_no_link_at_runs() {
    let tmp = Tmp::new();
    let out = Out::new();
    let store = tmp.store();
    let name = layout::parked_name(&id(0));
    write(
        &out.at(&format!("runs/team/portal-export/{name}/file")),
        b"outside",
    );
    fs::create_dir_all(&tmp.root).unwrap();
    symlink(out.at("runs"), tmp.runs()).unwrap();
    write(&tmp.temporary_marker(&r(1)), b"abc");
    let before = tmp.seen();
    let outside = out.seen();

    let error = ready(store.sweep_leftovers(later())).unwrap_err();
    assert!(matches!(error, PruneError::NotAFolder { .. }), "{error:?}");
    assert_eq!(refused(&error), ("NotAFolder", tmp.runs()));
    assert_eq!(tmp.seen(), before, "the temporary file is still there");
    assert_eq!(out.seen(), outside);

    // The size and the listing do not go through it either.
    let error = ready(store.runs_size()).unwrap_err();
    assert_eq!(refused(&error), ("NotAFolder", tmp.runs()));
    assert!(
        ready(store.old_runs(&OldRunsQuery {
            after: None,
            limit: 10
        }))
        .is_err()
    );
    assert_eq!(out.seen(), outside);
}

/// PK2, PK4 and PW4: a sweep goes through no link in the place of a space folder or of a
/// workflow folder, and removes no link and no file that has a parked name.
#[test]
fn a_sweep_goes_through_no_link_in_the_place_of_a_space_folder() {
    let tmp = Tmp::new();
    let out = Out::new();
    let store = tmp.store();
    let name = layout::parked_name(&id(0));
    write(
        &out.at(&format!("space/portal-export/{name}/file")),
        b"outside",
    );
    write(&out.at(&format!("wf/{name}/file")), b"outside");
    fs::create_dir_all(tmp.runs()).unwrap();
    symlink(out.at("space"), format!("{}/team", tmp.runs())).unwrap();
    fs::create_dir_all(format!("{}/sandbox", tmp.runs())).unwrap();
    symlink(out.at("wf"), format!("{}/sandbox/nightly", tmp.runs())).unwrap();
    // PK4: in a real workflow folder, a link and a regular file with a parked name.
    let real = format!("{}/sandbox/real", tmp.runs());
    fs::create_dir_all(&real).unwrap();
    symlink(
        out.at(&format!("wf/{name}")),
        format!("{real}/{}", layout::parked_name(&id(4))),
    )
    .unwrap();
    write(&format!("{real}/{}", layout::parked_name(&id(5))), b"file");
    let before = tmp.seen();
    let outside = out.seen();

    let sweep = ready(store.sweep_leftovers(later())).unwrap();
    assert_eq!((sweep.parked, sweep.temporary, sweep.failed), (0, 0, 0));
    assert_eq!(sweep.freed, TreeSize::default());
    assert_eq!(tmp.seen(), before, "the links are still links");
    assert_eq!(out.seen(), outside);

    // The listing counts both as foreign and opens neither.
    let listed = page(&store, None, 10);
    assert!(listed.runs.is_empty());
    assert_eq!(listed.foreign.count, 2);
    assert_eq!(out.seen(), outside);
}

/// PW4 and A12: a sweep removes nothing inside a run folder, whatever its name is.
#[test]
fn a_sweep_leaves_the_temporary_files_inside_a_run_folder() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let run = r(0);
    tmp.hand(&run, RunStatus::Success);
    tmp.empty_active();
    let dir = tmp.dir(&run);
    write(&format!("{dir}/.run.json.tmp"), b"half");
    write(
        &format!("{dir}/.team.portal-export.{}.json.tmp", run.run_id),
        b"abc",
    );
    write(&format!("{dir}/steps/fetch/.attempt-1.log.tmp"), b"abc");
    write(&format!("{dir}/steps/fetch/.state.json.tmp"), b"abc");
    write(
        &format!("{dir}/{}/file", layout::parked_name(&id(3))),
        b"abc",
    );
    // A temporary file with a marker name that is not directly in `ACTIVE`.
    write(
        &format!(
            "{}/sub/.team.portal-export.{}.json.tmp",
            tmp.active(),
            run.run_id
        ),
        b"abc",
    );
    let before = tmp.seen();

    let sweep = ready(store.sweep_leftovers(Timestamp::MAX)).unwrap();
    assert_eq!((sweep.parked, sweep.temporary, sweep.failed), (0, 0, 0));
    assert_eq!(sweep.freed, TreeSize::default());
    assert_eq!(tmp.seen(), before);
}

/// What an action of the tests of the look puts at the name of a file that the listing of
/// the call has: the file is moved aside, and a link to a file of `OUT` or a folder with a
/// file takes its name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Instead {
    Link,
    Folder,
}

fn replacer(file: String, aside: String, target: String, instead: Instead) -> impl FnOnce() {
    move || {
        fs::rename(&file, &aside).unwrap();
        match instead {
            Instead::Link => symlink(&target, &file).unwrap(),
            Instead::Folder => write(&format!("{file}/inside"), b"kept"),
        }
    }
}

/// PL3, PK1 and S4: the look that stands before the removal of a log decides. A log that
/// the listing showed as a regular file and that is a link or a folder at its look is left
/// as it is, is not counted and is no failure.
#[test]
fn a_log_that_is_no_regular_file_at_its_look_is_left() {
    for instead in [Instead::Link, Instead::Folder] {
        let tmp = Tmp::new();
        let out = Out::new();
        let store = tmp.store();
        let run = r(0);
        tmp.hand(&run, RunStatus::Success);
        tmp.empty_active();
        let log = format!("{}/fetch/attempt-1.log", tmp.steps(&run));
        write(&log, LOG);
        write(&out.at("file"), b"outside");
        let outside = out.seen();

        // 1 the owner, 2 to 10 the examination, 11 the look at `STEPS(r)`, 12 its listing,
        // 13 the listing of the step folder, 14 the look at the one log.
        store.io.before(
            14,
            replacer(log.clone(), tmp.aside("log"), out.at("file"), instead),
        );
        assert_eq!(
            ready(store.remove_run_logs(&run)).unwrap(),
            LogsRemoval::Removed {
                freed: TreeSize::default()
            },
            "{instead:?}"
        );
        assert_eq!(
            store.io.calls(),
            14,
            "{instead:?}: no removal follows the look"
        );
        let found = fs::symlink_metadata(&log).unwrap().file_type();
        match instead {
            Instead::Link => assert!(found.is_symlink()),
            Instead::Folder => {
                assert!(found.is_dir());
                assert_eq!(fs::read(format!("{log}/inside")).unwrap(), b"kept");
            }
        }
        assert_eq!(fs::read(tmp.aside("log")).unwrap(), LOG);
        assert_eq!(out.seen(), outside, "{instead:?}: OUT is unchanged");
    }
}

/// PW3, PK1 and S4: the same for a temporary marker file in `ACTIVE`.
#[test]
fn a_temporary_marker_file_that_is_no_regular_file_at_its_look_is_left() {
    for instead in [Instead::Link, Instead::Folder] {
        let tmp = Tmp::new();
        let out = Out::new();
        let store = tmp.store();
        let (parked, temporary) = two_parked(&tmp);
        write(&out.at("file"), b"outside");
        let outside = out.seen();

        // The start of case 64: operation 19 is the look at the temporary marker file.
        store.io.before(
            19,
            replacer(
                temporary.clone(),
                tmp.aside("temporary"),
                out.at("file"),
                instead,
            ),
        );
        let sweep = ready(store.sweep_leftovers(Timestamp::MAX)).unwrap();
        assert_eq!(
            (sweep.parked, sweep.temporary, sweep.failed),
            (2, 0, 0),
            "{instead:?}"
        );
        assert!(sweep.first_failure.is_none(), "{instead:?}");
        // Only the two parked folders are in what was freed: 2 and 4 entries, 5 and 3 bytes.
        assert_eq!(
            (sweep.freed.entries, sweep.freed.bytes),
            (6, 8),
            "{instead:?}"
        );
        assert_eq!(
            store.io.calls(),
            19,
            "{instead:?}: no removal follows the look"
        );
        assert!(there(&parked).is_empty());
        let found = fs::symlink_metadata(&temporary).unwrap().file_type();
        match instead {
            Instead::Link => assert!(found.is_symlink()),
            Instead::Folder => {
                assert!(found.is_dir());
                assert_eq!(fs::read(format!("{temporary}/inside")).unwrap(), b"kept");
            }
        }
        assert_eq!(fs::read(tmp.aside("temporary")).unwrap(), b"abc");
        assert_eq!(out.seen(), outside, "{instead:?}: OUT is unchanged");
    }
}

/// PW5: a refused listing of `RUNS` or of a space folder is counted, and the sweep goes on
/// with `ACTIVE`.
#[test]
fn a_refused_listing_of_runs_or_of_a_space_folder_is_counted_and_the_sweep_goes_on() {
    for at in [4, 5] {
        let tmp = Tmp::new();
        let store = tmp.store();
        let (parked, temporary) = two_parked(&tmp);
        let folder = if at == 4 {
            tmp.runs()
        } else {
            tmp.space_of(&r(0))
        };

        store.io.set_fault(Some(Fault::At(at)));
        let sweep = ready(store.sweep_leftovers(later())).unwrap();
        assert_eq!(
            (sweep.parked, sweep.temporary, sweep.failed),
            (0, 1, 1),
            "operation {at}"
        );
        let failure = sweep.first_failure.unwrap();
        assert!(matches!(failure, PruneError::Storage(_)), "{failure:?}");
        assert_eq!(refused(&failure), ("ListFolder", folder), "operation {at}");
        assert_eq!(there(&parked).len(), 2, "operation {at}");
        assert!(fs::symlink_metadata(&temporary).is_err());
        assert_eq!((sweep.freed.entries, sweep.freed.bytes), (1, 3));
    }
}

/// PW5: a refusal in the `ACTIVE` half of a sweep is counted: of the listing, of the look
/// at a temporary marker file and of its removal.
#[test]
fn a_refusal_in_active_is_counted() {
    for at in [18, 19, 20] {
        let tmp = Tmp::new();
        let store = tmp.store();
        let (parked, temporary) = two_parked(&tmp);
        let want = match at {
            18 => ("ListFolder", tmp.active()),
            19 => ("Inspect", temporary.clone()),
            _ => ("Remove", temporary.clone()),
        };

        store.io.set_fault(Some(Fault::At(at)));
        let sweep = ready(store.sweep_leftovers(later())).unwrap();
        assert_eq!(
            (sweep.parked, sweep.temporary, sweep.failed),
            (2, 0, 1),
            "operation {at}"
        );
        let failure = sweep.first_failure.unwrap();
        assert!(matches!(failure, PruneError::Storage(_)), "{failure:?}");
        assert_eq!(refused(&failure), want, "operation {at}");
        assert!(there(&parked).is_empty(), "operation {at}");
        assert_eq!(fs::read(&temporary).unwrap(), b"abc", "operation {at}");
        assert_eq!(store.io.calls(), at, "operation {at}");
    }
}

/// PW5: `first_failure` is the first refusal in the order they were met, and `failed`
/// counts every one of them.
#[test]
fn the_first_of_several_refusals_is_kept_and_all_are_counted() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let (parked, temporary) = two_parked(&tmp);
    let first = format!(
        "{}/{}",
        tmp.space_of(&r(0)),
        first_listed(&tmp.space_of(&r(0)))
    );
    let before = tmp.seen();

    // From the first tree removal on everything fails: that removal, the listing of the
    // second workflow folder and the listing of `ACTIVE`.
    store.io.set_fault(Some(Fault::From(11)));
    let sweep = ready(store.sweep_leftovers(later())).unwrap();
    assert_eq!((sweep.parked, sweep.temporary, sweep.failed), (0, 0, 3));
    assert_eq!(sweep.freed, TreeSize::default());
    assert_eq!(store.io.calls(), 13);
    let failure = sweep.first_failure.unwrap();
    let (variant, path) = refused(&failure);
    assert_eq!(variant, "RemoveFolder", "the first refusal, not the last");
    assert!(parked.contains(&path), "{path}");
    assert!(path.starts_with(&format!("{first}/")), "{path}");
    assert_eq!(tmp.seen(), before);
    assert!(fs::symlink_metadata(&temporary).is_ok());
}

/// PO2: a name that starts with a dot is passed over in every folder that `old_runs`
/// lists, in `RUNS` and in a space folder too: it is not counted and never opened.
#[test]
fn a_name_with_a_dot_in_runs_and_in_a_space_folder_is_passed_over() {
    let tmp = Tmp::new();
    let store = tmp.store();
    tmp.empty(&r(0));
    let space = tmp.space_of(&r(0));
    for folder in [tmp.runs(), space.clone(), tmp.wf_of(&r(0))] {
        write(&format!("{folder}/.x"), b"1");
        // What would be runs if the folder were opened.
        fs::create_dir_all(format!("{folder}/.hidden/portal-export/{}", id(7))).unwrap();
        fs::create_dir_all(format!("{folder}/.hidden/{}", id(8))).unwrap();
    }

    store.io.set_fault(None);
    let listed = page(&store, None, 10);
    assert_eq!(listed.runs, [r(0)]);
    assert_eq!(listed.next, None);
    assert_eq!(listed.foreign, ForeignEntries::default());
    assert_eq!(store.io.calls(), 4, "one look and three listings");

    // An entry without a dot beside them is foreign, at each level.
    write(&format!("{}/readme.txt", tmp.runs()), b"1");
    write(&format!("{space}/Bad"), b"1");
    let listed = page(&store, None, 10);
    assert_eq!(listed.runs, [r(0)]);
    assert_eq!(listed.foreign.count, 2);
    assert_eq!(
        listed.foreign.first,
        Some(format!("{}/readme.txt", tmp.runs()))
    );
}

/// Section 7: the sums of a weight stop at the largest `u64`.
#[test]
fn the_sums_of_a_weight_saturate() {
    let one = TreeSize {
        bytes: 1,
        on_disk: 512,
        entries: 1,
    };
    for field in 0..3 {
        let mut total = TreeSize {
            bytes: if field == 0 { u64::MAX } else { 7 },
            on_disk: if field == 1 { u64::MAX } else { 1_024 },
            entries: if field == 2 { u64::MAX } else { 3 },
        };
        total.add(one);
        total.add(one);
        assert_eq!(
            total,
            TreeSize {
                bytes: if field == 0 { u64::MAX } else { 9 },
                on_disk: if field == 1 { u64::MAX } else { 2_048 },
                entries: if field == 2 { u64::MAX } else { 5 },
            }
        );
    }
    let mut most = TreeSize {
        bytes: u64::MAX,
        on_disk: u64::MAX,
        entries: u64::MAX,
    };
    most.add(most);
    assert_eq!(most.entries, u64::MAX);
    assert_eq!(most.bytes, u64::MAX);
    assert_eq!(most.on_disk, u64::MAX);
}

/// PT1 and PT2: on a runtime the five methods that walk or remove do all their file
/// operations on a blocking thread, with file operations of their own, and `run_standing`
/// stays on the calling thread. The switch of the store value is set to fail every
/// operation: work that stayed on the calling thread would meet it.
#[tokio::test(flavor = "local")]
async fn on_a_runtime_only_run_standing_works_on_the_calling_thread() {
    let tmp = Tmp::new();
    let store = tmp.store();
    full(&store, &r(0), RunStatus::Success);
    made(&store, &r(1), RunStatus::Success);
    write(&format!("{}/file", tmp.parked(&r(2))), b"12345");
    write(&format!("{}/.hidden/file", tmp.wf_of(&r(0))), b"123");
    write(&tmp.temporary_marker(&r(3)), b"abc");
    // What the size has to count: everything below `RUNS`, the names with a dot included.
    let below = weight_below(&tmp.runs());
    let hidden = weight(format!("{}/.hidden", tmp.wf_of(&r(0))));
    assert_eq!(hidden.entries, 2);

    store.io.set_fault(Some(Fault::From(1)));
    let listed = store
        .old_runs(&OldRunsQuery {
            after: None,
            limit: 10,
        })
        .await
        .unwrap();
    assert_eq!(listed.runs, [r(0), r(1)]);
    let size = store.runs_size().await.unwrap();
    assert_weight(size, below);
    let logs = store.remove_run_logs(&r(0)).await.unwrap();
    assert!(matches!(logs, LogsRemoval::Removed { freed } if freed.entries == 1));
    let removal = store.remove_run(&r(0), later()).await.unwrap();
    assert!(matches!(removal, RunRemoval::Removed { .. }), "{removal:?}");
    let sweep = store.sweep_leftovers(later()).await.unwrap();
    assert_eq!((sweep.parked, sweep.temporary, sweep.failed), (1, 1, 0));
    assert_eq!(
        store.io.calls(),
        0,
        "none of the five made a file operation on the calling thread"
    );
    // The size after the removals still counts the hidden folder.
    let size = store.runs_size().await.unwrap();
    assert_weight(size, weight_below(&tmp.runs()));
    assert!(size.entries >= hidden.entries + 2);

    let error = ready(store.run_standing(&r(1))).unwrap_err();
    assert_eq!(storage(&error), ("Inspect", tmp.runs()));
    assert_eq!(store.io.calls(), 1);
    store.io.set_fault(None);
    assert_eq!(ready(store.run_standing(&r(1))).unwrap(), finished(1));
}

/// PZ2: outside a runtime too, the size counts every name below `RUNS`, and `RUNS` itself
/// not.
#[test]
fn the_size_counts_names_with_a_dot_and_not_runs_itself() {
    let tmp = Tmp::new();
    let out = Out::new();
    let store = tmp.store();
    write(&out.at("big/file"), &vec![b'o'; 4_096]);
    tmp.hand(&r(0), RunStatus::Success);
    write(&format!("{}/file", tmp.parked(&r(2))), b"12345");
    write(&format!("{}/.hidden/file", tmp.wf_of(&r(0))), b"123");
    write(&format!("{}/.top", tmp.runs()), b"1");
    symlink(out.at("big"), format!("{}/link", tmp.wf_of(&r(0)))).unwrap();
    let outside = out.seen();

    store.io.set_fault(None);
    let size = ready(store.runs_size()).unwrap();
    assert_eq!(store.io.calls(), 2, "one look and one walk");
    assert_weight(size, weight_below(&tmp.runs()));
    // 2 folders above the run, the run with its 2 files, the parked folder with its file,
    // the hidden folder with its file, the file `.top` and the link.
    assert_eq!(size.entries, 2 + 3 + 2 + 2 + 1 + 1);
    assert_eq!(out.seen(), outside);
}

// ---------------------------------------------------------------------------------------
// Case 92: names that are not UTF-8.
// ---------------------------------------------------------------------------------------

/// Case 92: an entry whose name is not UTF-8 is counted and goes with the tree it lies in,
/// and is foreign or passed over where the cleanup goes by names.
///
/// The file system of macOS refuses such a name. The test then writes directly to standard
/// error, which a passing test does not hide, that it gave no verdict, and ends. On Linux
/// the file system takes such a name: a refusal there fails the test, so a green check on
/// Linux is a verdict.
#[test]
fn case_92_a_name_that_is_not_utf_8_is_counted_and_goes_with_its_tree() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let run = r(0);
    full(&store, &run, RunStatus::Success);
    let output = format!("{}/fetch/output", tmp.steps(&run));
    fs::create_dir_all(&output).unwrap();
    let wf = tmp.wf_of(&run);
    let parked = tmp.parked(&r(1));
    fs::create_dir_all(&parked).unwrap();
    let name = |bytes: &'static [u8]| OsStr::from_bytes(bytes);
    let folders = [
        Path::new(&output).join(name(b"d\xFE")),
        Path::new(&wf).join(name(b"\xFFrun")),
        Path::new(&wf).join(name(b".\xFF")),
    ];
    let files = [
        (Path::new(&output).join(name(b"f\xFF.bin")), 4),
        (folders[0].join("file"), 3),
        (folders[1].join("file"), 2),
        (folders[2].join("file"), 1),
        (Path::new(&parked).join(name(b"x\xFF")), 5),
    ];
    let made = folders.iter().try_for_each(fs::create_dir).and_then(|()| {
        files
            .iter()
            .try_for_each(|(path, len)| fs::write(path, vec![b'x'; *len]))
    });
    if let Err(error) = made {
        let system = pero_platform::Platform::current();
        if system == pero_platform::Platform::Linux {
            panic!(
                "case 92 cannot run: the file system refuses a name that is not UTF-8 on \
                 {system:?}, where the case has to give its verdict: {error}"
            );
        }
        writeln!(
            std::io::stderr(),
            "case 92 DID NOT RUN and gives no verdict: the file system of this system \
             ({system:?}) refuses a name that is not UTF-8: {error}"
        )
        .unwrap();
        return;
    }
    writeln!(
        std::io::stderr(),
        "case 92 ran: the file system took the names"
    )
    .unwrap();

    let listed = page(&store, None, 10);
    assert_eq!(listed.runs, std::slice::from_ref(&run));
    assert_eq!(
        listed.foreign,
        ForeignEntries {
            count: 1,
            first: Some(format!("{wf}/\u{FFFD}run")),
        }
    );

    let size = ready(store.runs_size()).unwrap();
    assert_weight(size, weight_below(&tmp.runs()));
    // The 8 entries of the run, `output` with its 3, the 2 foreign folders with a file
    // each, the parked folder with its file, and the 2 folders above the run.
    assert_eq!(size.entries, 8 + 4 + 4 + 2 + 2);

    let before = tmp.seen();
    let w = weight(tmp.dir(&run));
    assert_eq!((w.entries, w.bytes > 7), (12, true));
    match ready(store.remove_run(&run, later())).unwrap() {
        RunRemoval::Removed { freed, .. } => assert_weight(freed, w),
        kept => panic!("{kept:?}"),
    }
    let after_run = without(before, &tmp.relative(&tmp.dir(&run)));
    assert_eq!(tmp.seen(), after_run, "exactly the run folder is gone");

    let w = weight(&parked);
    let sweep = ready(store.sweep_leftovers(later())).unwrap();
    assert_eq!((sweep.parked, sweep.temporary, sweep.failed), (1, 0, 0));
    assert_weight(sweep.freed, w);
    assert_eq!((w.entries, w.bytes), (2, 5));
    assert_eq!(
        tmp.seen(),
        without(after_run, &tmp.relative(&parked)),
        "exactly the parked folder is gone: the two folders in WF are as before"
    );
    assert!(folders[1].join("file").exists() && folders[2].join("file").exists());
}
