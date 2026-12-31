//! Helpers shared by the test modules of this task: the conventions of `test-cases.md`.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Debug;
use std::fs;
use std::future::Future;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use pero_contracts::api::{RunRef, RunSummary};
use pero_contracts::state::{
    ActiveRunMarker, Actor, ReadError, RunContext, RunState, RunStatus, StateFile, Trigger,
};
use pero_contracts::{ContentHash, Duration, Interval, RunId, Timestamp};
use pero_state::{
    FileStore, ForeignEntries, HistoryStore, ListRunsError, NewRun, RunPage, RunQuery, RunScope,
    RunStore, StorageError, UnlistedRunError,
};
use tempfile::TempDir;

/// `YAML` of the test cases: the bytes of a small workflow file.
pub const YAML: &[u8] =
    b"format: 1\nname: portal-export\nsteps:\n  - id: fetch\n    run: echo hi\n    timeout: 1m\n";

/// What `tree()` gives: every entry below `TMP` by its name, with the bytes of a file and
/// `None` for anything else.
pub type Tree = BTreeMap<String, Option<Vec<u8>>>;

/// The temporary folder of one test: `TMP`, and `ROOT` in it.
pub struct Tmp {
    /// Removes the folder when the test ends.
    _guard: TempDir,
    path: PathBuf,
    text: String,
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
        let text = text.to_owned();
        let root = format!("{text}/data");
        Tmp {
            _guard: guard,
            path,
            text,
            root,
        }
    }

    /// `TMP`, as a text.
    pub fn path(&self) -> &str {
        &self.text
    }

    /// `ROOT`: `TMP/data`, which does not exist when a test starts.
    pub fn root(&self) -> &str {
        &self.root
    }

    /// `store()` of the test cases: a new store value over `ROOT`.
    pub fn store(&self) -> FileStore {
        FileStore::new(self.root()).unwrap()
    }

    /// `tree()` of the test cases.
    pub fn tree(&self) -> Tree {
        let path: &Path = &self.path;
        pero_acceptance::tree(path)
    }

    /// `ROOT/runs`.
    pub fn runs(&self) -> String {
        format!("{}/runs", self.root)
    }

    /// `ROOT/active`.
    pub fn active(&self) -> String {
        format!("{}/active", self.root)
    }

    /// `WF`: the folder of the workflow `portal-export` of the space `team`.
    pub fn wf(&self) -> String {
        format!("{}/runs/team/portal-export", self.root)
    }

    /// `DIR(r)`.
    pub fn dir(&self, r: &RunRef) -> String {
        format!("{}/runs/{}/{}/{}", self.root, r.space, r.workflow, r.run_id)
    }

    /// `RUN(r)`.
    pub fn run(&self, r: &RunRef) -> String {
        format!("{}/run.json", self.dir(r))
    }

    /// `CONTEXT(r)`.
    pub fn context(&self, r: &RunRef) -> String {
        format!("{}/context.json", self.dir(r))
    }

    /// `MARKER(r)`.
    pub fn marker(&self, r: &RunRef) -> String {
        format!("{}/{}", self.active(), marker_name(r))
    }

    /// `hand(r, status)` of the test cases: by hand the folder `DIR(r)` with its two
    /// documents and nothing else.
    pub fn hand(&self, r: &RunRef, status: RunStatus) {
        write(&self.run(r), &json(&state(r, status)));
        write(&self.context(r), &json(&context(r)));
    }

    /// `hand_marker(r)` of the test cases: by hand the file `MARKER(r)` with the bytes of
    /// the marker of the address.
    pub fn hand_marker(&self, r: &RunRef) {
        let marker = ActiveRunMarker {
            format: ActiveRunMarker::FORMAT,
            space: r.space.clone(),
            workflow: r.workflow.clone(),
            run_id: r.run_id.clone(),
        };
        write(&self.marker(r), &json(&marker));
    }

    /// One call on a new store value, outside a runtime, through `ready`. Whatever the call
    /// gives, it changes nothing below `TMP` (HG5).
    fn call(&self, query: &RunQuery) -> Result<RunPage, ListRunsError> {
        let before = self.tree();
        let result = ready(self.store().list_runs(query));
        let after = self.tree();
        assert!(
            before == after,
            "the listing of {query:?} changed {:?}",
            changed(&before, &after)
        );
        result
    }

    /// `list(q)` of the test cases: one call on a new store value, outside a runtime, through
    /// `ready`. It must be `Ok`.
    pub fn list(&self, query: &RunQuery) -> RunPage {
        match self.call(query) {
            Ok(page) => page,
            Err(error) => panic!("the listing of {query:?} failed: {error:?}"),
        }
    }

    /// One call on a new store value, outside a runtime, through `ready`. It must be `Err`.
    pub fn refused(&self, query: &RunQuery) -> ListRunsError {
        match self.call(query) {
            Ok(page) => panic!("the listing of {query:?} gave a page: {page:?}"),
            Err(error) => error,
        }
    }

    /// A walk of the query: `list` without `after`, then with the `next` of the page before,
    /// until a page has no `next`.
    pub fn walk(&self, query: &RunQuery) -> Vec<RunPage> {
        assert_eq!(query.after, None, "a walk starts without `after`");
        let mut query = query.clone();
        let mut pages = Vec::new();
        loop {
            assert!(pages.len() < 1000, "the walk of {query:?} does not end");
            let page = self.list(&query);
            let next = page.answer.next.clone();
            pages.push(page);
            match next {
                Some(address) => query.after = Some(address),
                None => return pages,
            }
        }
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

/// `ready(future)` of the test cases: one poll with `Waker::noop()`, and the future must be
/// ready (HG3).
pub fn ready<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    match future.as_mut().poll(&mut context) {
        Poll::Ready(output) => output,
        Poll::Pending => panic!("the future is not ready at its first poll"),
    }
}

/// Creates the folder at the path, with the folders above it.
pub fn folder(path: &str) {
    if let Err(error) = fs::create_dir_all(path) {
        panic!("cannot create the folder {path}: {error}");
    }
}

/// The folders above the path.
fn folders_above(path: &str) {
    let Some(parent) = Path::new(path).parent().and_then(Path::to_str) else {
        panic!("{path} has no folder above it");
    };
    folder(parent);
}

/// Writes a file by hand, with the folders above it. A file that is there is replaced.
pub fn write(path: &str, bytes: &[u8]) {
    folders_above(path);
    if let Err(error) = fs::write(path, bytes) {
        panic!("cannot write the file {path}: {error}");
    }
}

/// Makes a symbolic link at `path` that leads to `target`, with the folders above it.
pub fn link(target: &str, path: &str) {
    folders_above(path);
    if let Err(error) = symlink(target, path) {
        panic!("cannot make the link {path} to {target}: {error}");
    }
}

/// Whether a regular file is at the path. No link is followed.
pub fn is_file(path: &str) -> bool {
    fs::symlink_metadata(path).is_ok_and(|entry| entry.is_file())
}

/// Whether anything is at the path. No link is followed.
pub fn exists(path: &str) -> bool {
    fs::symlink_metadata(path).is_ok()
}

/// The timestamp that the text names.
pub fn ts(text: &str) -> Timestamp {
    match text.parse::<Timestamp>() {
        Ok(timestamp) => timestamp,
        Err(error) => panic!("{text:?} is not a timestamp: {error}"),
    }
}

/// `T0` of the test cases.
pub fn t0() -> Timestamp {
    ts("2026-12-10T03:00:00Z")
}

/// `T0` plus `n` minutes.
pub fn t0_plus(n: u64) -> Timestamp {
    t0().checked_add(Duration::from_secs(60 * n)).unwrap()
}

/// `id(n)` of the test cases: the run id of `T0` plus `n` minutes with the suffix `0000`.
pub fn id(n: u64) -> RunId {
    RunId::new(t0_plus(n), 0)
}

/// The address of the run with this id in this workflow of this space.
pub fn at(space: &str, workflow: &str, id: &str) -> RunRef {
    RunRef {
        space: space.parse().unwrap(),
        workflow: workflow.parse().unwrap(),
        run_id: id.parse().unwrap(),
    }
}

/// `rr(space, workflow, n)` of the test cases.
pub fn rr(space: &str, workflow: &str, n: u64) -> RunRef {
    RunRef {
        space: space.parse().unwrap(),
        workflow: workflow.parse().unwrap(),
        run_id: id(n),
    }
}

/// `r(n)` of the test cases: the run `id(n)` of the workflow `portal-export` in the space
/// `team`.
pub fn r(n: u64) -> RunRef {
    rr("team", "portal-export", n)
}

/// `r(n)` for every `n` from `first` down to `last`: the order of the run list.
pub fn r_down(first: u64, last: u64) -> Vec<RunRef> {
    (last..=first).rev().map(r).collect()
}

/// The name of the marker of a run: `<space>.<workflow>.<run id>.json`.
pub fn marker_name(r: &RunRef) -> String {
    format!("{}.{}.{}.json", r.space, r.workflow, r.run_id)
}

/// `state(r, status)` of the test cases.
pub fn state(r: &RunRef, status: RunStatus) -> RunState {
    let started_at = r.run_id.start();
    RunState {
        format: RunState::FORMAT,
        run_id: r.run_id.clone(),
        space: r.space.clone(),
        workflow: r.workflow.clone(),
        status,
        started_at,
        ended_at: status
            .is_finished()
            .then(|| started_at.checked_add(Duration::from_secs(7 * 60)).unwrap()),
        requests: Vec::new(),
    }
}

/// `context(r)` of the test cases.
pub fn context(r: &RunRef) -> RunContext {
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
        interval: Interval::new(ts("2026-12-09T03:00:00Z"), ts("2026-12-10T03:00:00Z")).unwrap(),
        run_attempt: 1,
        params: BTreeMap::new(),
        overridden: BTreeSet::new(),
        vars: BTreeMap::new(),
        source_root: None,
    }
}

/// `summary(r, status)` of the test cases.
pub fn summary(r: &RunRef, status: RunStatus) -> RunSummary {
    RunSummary::new(&state(r, status), &context(r))
}

/// The bytes of `to_json()` of a document that this build writes.
pub fn json<T: StateFile + Debug>(document: &T) -> Vec<u8> {
    match document.to_json() {
        Ok(bytes) => bytes,
        Err(error) => panic!("{document:?} was not written: {error}"),
    }
}

/// `made(r, status)` of the test cases: the run is made through the store.
pub fn made(store: &FileStore, r: &RunRef, status: RunStatus) {
    let new = NewRun {
        state: state(r, RunStatus::Queued),
        context: context(r),
        workflow: YAML.to_vec(),
        steps: Vec::new(),
    };
    if let Err(error) = ready(store.create_run(&new)) {
        panic!("the run {r:?} was not created: {error:?}");
    }
    if status != RunStatus::Queued
        && let Err(error) = ready(store.write_run_state(&state(r, status)))
    {
        panic!("the state {status:?} of the run {r:?} was not written: {error:?}");
    }
}

/// The query with the scope of one workflow, `active_only: false`, no `after` and the limit.
pub fn wf_of(space: &str, workflow: &str, limit: u32) -> RunQuery {
    RunQuery {
        scope: RunScope::Workflow {
            space: space.parse().unwrap(),
            workflow: workflow.parse().unwrap(),
        },
        active_only: false,
        after: None,
        limit,
    }
}

/// `wf(L)` of the test cases: the scope of the workflow `portal-export` of `team`.
pub fn wf(limit: u32) -> RunQuery {
    wf_of("team", "portal-export", limit)
}

/// `sp([a, b], L)` of the test cases: the scope `Spaces` of the named spaces.
pub fn sp(spaces: &[&str], limit: u32) -> RunQuery {
    RunQuery {
        scope: RunScope::Spaces(spaces.iter().map(|space| space.parse().unwrap()).collect()),
        active_only: false,
        after: None,
        limit,
    }
}

/// `.after(x)` and `.active()` of the test cases.
pub trait QueryExt {
    /// The query with `after` set to the address.
    fn after(self, address: &RunRef) -> RunQuery;
    /// The query with `active_only` set to `true`.
    fn active(self) -> RunQuery;
}

impl QueryExt for RunQuery {
    fn after(mut self, address: &RunRef) -> RunQuery {
        self.after = Some(address.clone());
        self
    }

    fn active(mut self) -> RunQuery {
        self.active_only = true;
        self
    }
}

/// Why a run is unlisted, in a form that can be compared: the variant of `UnlistedRunError`
/// with its path, and for `Document` the variant of `ReadError` with the kind of the document.
/// The cause that the operating system or the reader of a document names is never compared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Said {
    NoRunState(String),
    NoRunContext(String),
    NotAFolder(String),
    NotAFile(String),
    /// `Document` with `ReadError::Invalid`.
    Invalid {
        path: String,
        kind: &'static str,
    },
    /// `Document` with `ReadError::Unsupported`.
    Unsupported {
        path: String,
        kind: &'static str,
    },
    Misplaced {
        path: String,
        kind: &'static str,
    },
    /// `Storage`, with the name of the variant of `StorageError`.
    Storage(&'static str, String),
}

impl Said {
    /// `Document { path }` with `ReadError::Invalid` for a run state.
    pub fn invalid_state(path: String) -> Said {
        Said::Invalid {
            path,
            kind: RunState::KIND,
        }
    }

    /// `Document { path }` with `ReadError::Invalid` for a run context.
    pub fn invalid_context(path: String) -> Said {
        Said::Invalid {
            path,
            kind: RunContext::KIND,
        }
    }
}

/// The name of the variant of a `StorageError` and its path.
pub fn storage(error: &StorageError) -> (&'static str, String) {
    match error {
        StorageError::CreateFolder { path, .. } => ("CreateFolder", path.clone()),
        StorageError::ListFolder { path, .. } => ("ListFolder", path.clone()),
        StorageError::Inspect { path, .. } => ("Inspect", path.clone()),
        StorageError::Read { path, .. } => ("Read", path.clone()),
        StorageError::Write { path, .. } => ("Write", path.clone()),
        StorageError::Remove { path, .. } => ("Remove", path.clone()),
    }
}

/// What a reason says. Every variant is named: one more or one less does not compile.
pub fn said(error: &UnlistedRunError) -> Said {
    match error {
        UnlistedRunError::NoRunState { path } => Said::NoRunState(path.clone()),
        UnlistedRunError::NoRunContext { path } => Said::NoRunContext(path.clone()),
        UnlistedRunError::NotAFolder { path } => Said::NotAFolder(path.clone()),
        UnlistedRunError::NotAFile { path } => Said::NotAFile(path.clone()),
        UnlistedRunError::Document { path, source } => match source {
            ReadError::Invalid { kind, .. } => Said::Invalid {
                path: path.clone(),
                kind,
            },
            ReadError::Unsupported { kind, .. } => Said::Unsupported {
                path: path.clone(),
                kind,
            },
        },
        UnlistedRunError::Misplaced { path, kind } => Said::Misplaced {
            path: path.clone(),
            kind,
        },
        UnlistedRunError::Storage(error) => {
            let (variant, path) = storage(error);
            Said::Storage(variant, path)
        }
    }
}

/// `refs(page)` of the test cases: the addresses of the runs of the page.
pub fn refs(page: &RunPage) -> Vec<RunRef> {
    page.answer.runs.iter().map(RunSummary::run_ref).collect()
}

/// The unlisted entries of a page: the address and what the reason says.
pub fn unlisted(page: &RunPage) -> Vec<(RunRef, Said)> {
    page.unlisted
        .iter()
        .map(|entry| (entry.run.clone(), said(&entry.error)))
        .collect()
}

/// The reason that a page gives for an address.
pub fn reason<'a>(page: &'a RunPage, r: &RunRef) -> &'a UnlistedRunError {
    match page.unlisted.iter().find(|entry| entry.run == *r) {
        Some(entry) => &entry.error,
        None => panic!("the page has no unlisted entry for {r:?}: {page:?}"),
    }
}

/// `ForeignEntries` with this count and this path as `first`.
pub fn foreign(count: u32, first: String) -> ForeignEntries {
    ForeignEntries {
        count,
        first: Some(first),
    }
}

/// Everything that a page holds, in a form that can be compared: the addresses of its runs,
/// `next`, `cut`, the unlisted entries and `foreign`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shown {
    pub runs: Vec<RunRef>,
    pub next: Option<RunRef>,
    pub cut: bool,
    pub unlisted: Vec<(RunRef, Said)>,
    pub foreign: ForeignEntries,
}

/// What a page shows.
pub fn shown(page: &RunPage) -> Shown {
    Shown {
        runs: refs(page),
        next: page.answer.next.clone(),
        cut: page.cut,
        unlisted: unlisted(page),
        foreign: page.foreign.clone(),
    }
}

/// A *clean* page of the test cases with these runs and this `next`: `cut` is `false`,
/// `unlisted` is empty and `foreign` is `ForeignEntries::default()`.
pub fn clean(runs: &[RunRef], next: Option<&RunRef>) -> Shown {
    Shown {
        runs: runs.to_vec(),
        next: next.cloned(),
        cut: false,
        unlisted: Vec::new(),
        foreign: ForeignEntries::default(),
    }
}

/// The *empty page* of the test cases (HO7): clean, with no runs and no `next`.
pub fn empty() -> Shown {
    clean(&[], None)
}

/// The runs of a page are the summaries of these runs with these statuses.
pub fn assert_summaries(page: &RunPage, expected: &[(RunRef, RunStatus)]) {
    let expected: Vec<RunSummary> = expected
        .iter()
        .map(|(r, status)| summary(r, *status))
        .collect();
    assert_eq!(page.answer.runs, expected);
}
