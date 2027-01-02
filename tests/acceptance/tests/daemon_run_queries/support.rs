//! Helpers shared by the test modules of this task: the conventions of section 2 of
//! `test-cases.md`. Every helper is written for this target; no file of another target is
//! taken.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::error::Error;
use std::fmt::Debug;
use std::fs::{self, OpenOptions};
use std::future::Future;
use std::io::Write as _;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::pin::pin;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, Once};
use std::task::{Context, Poll, Waker};
use std::thread::ThreadId;

use pero_access::{
    AccessMap, AuthenticationError, Authenticator, AuthorizationError, Authorizer, Grants,
    Identity, Scope, Subject,
};
use pero_api::queries::RunQueries;
use pero_contracts::api::{
    AccessLevel, ApiError, Caller, Command, ErrorCode, Handle, LogItem, RunListRequest,
    RunListResponse, RunLogRequest, RunLogResponse, RunRef, RunShowRequest, RunSummary,
};
use pero_contracts::state::{
    Actor, Attempt, CommandList, RunContext, RunState, RunStatus, StateFile, StepKey, StepResult,
    StepState, StepStatus, Trigger,
};
use pero_contracts::step_log::{LogEntry, LogGap, LogHeader, LogLine, LogPosition, LogStream};
use pero_contracts::{
    ContentHash, Duration, Interval, RunId, SpaceName, StepId, Timestamp, WorkflowName,
};
use pero_state::{
    AttemptFiles, CreateRunError, DamagedLines, FileStore, ForeignEntries, HistoryStore,
    ListRunsError, LogRead, LogStore, NewRun, ReadLogError, ReadStateError, RunFiles, RunPage,
    RunQuery, RunScope, RunStore, StepFiles, StorageError, Take, WriteStateError,
};
use tempfile::TempDir;

// ---------------------------------------------------------------------------------------
// 2.1 Values
// ---------------------------------------------------------------------------------------

/// `YAML` of the test cases: the workflow `portal-export`.
pub const YAML: &[u8] = b"format: 1\nname: portal-export\ndefaults:\n  timeout: 10m\nsteps:\n  - id: fetch\n    run: echo fetch\n  - id: transform\n    needs: [fetch]\n    run: echo transform\n  - id: load\n    needs: [transform]\n    run: echo load\non_failure:\n  - run: echo failed\n";

/// `YAML_B` of the test cases: the workflow `billing`.
pub const YAML_B: &[u8] =
    b"format: 1\nname: billing\ndefaults:\n  timeout: 10m\nsteps:\n  - id: fetch\n    run: echo fetch\n";

/// `ID` of the test cases: the run id of `r(0)`.
pub const ID: &str = "2026-12-10T03-00-00Z_0000";

/// What `tree()` gives: every entry below `TMP` by its name, with the bytes of a file and
/// `None` for anything else.
pub type Tree = BTreeMap<String, Option<Vec<u8>>>;

/// The records of a case: the level and the text of each, in order.
pub type Records = Vec<(log::Level, String)>;

thread_local! {
    /// The text of every `TMP` that a test of this thread holds: what `checked` looks for in
    /// a message.
    static TMPS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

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
        TMPS.with(|tmps| tmps.borrow_mut().push(text.clone()));
        Tmp {
            _guard: guard,
            path,
            text,
            root,
        }
    }

    /// `ROOT`: `TMP/data`, which does not exist when a test starts.
    pub fn root(&self) -> &str {
        &self.root
    }

    /// `tree()` of the test cases.
    pub fn tree(&self) -> Tree {
        let path: &Path = &self.path;
        pero_acceptance::tree(path)
    }
}

impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = TMPS.try_with(|tmps| tmps.borrow_mut().retain(|text| text != &self.text));
    }
}

/// The timestamp that the text names.
pub fn ts(text: &str) -> Timestamp {
    match text.parse::<Timestamp>() {
        Ok(timestamp) => timestamp,
        Err(error) => panic!("{text:?} is not a timestamp: {error}"),
    }
}

/// `T0` of the test cases: `2026-12-10T03:00:00Z`.
pub fn t0() -> Timestamp {
    ts("2026-12-10T03:00:00Z")
}

/// The moment this many seconds after the other one.
pub fn later(moment: Timestamp, secs: u64) -> Timestamp {
    moment.checked_add(Duration::from_secs(secs)).unwrap()
}

/// The space with this name.
pub fn space(name: &str) -> SpaceName {
    match SpaceName::new(name) {
        Ok(space) => space,
        Err(error) => panic!("{name} is no name of a space: {error}"),
    }
}

/// The workflow with this name.
pub fn workflow(name: &str) -> WorkflowName {
    match WorkflowName::new(name) {
        Ok(workflow) => workflow,
        Err(error) => panic!("{name} is no name of a workflow: {error}"),
    }
}

/// The run id that the text names.
pub fn run_id(text: &str) -> RunId {
    match text.parse::<RunId>() {
        Ok(run_id) => run_id,
        Err(error) => panic!("{text} is no run id: {error}"),
    }
}

/// `rr(space, workflow, n)` of the test cases.
pub fn rr(space_name: &str, workflow_name: &str, n: u64) -> RunRef {
    RunRef {
        space: space(space_name),
        workflow: workflow(workflow_name),
        run_id: RunId::new(later(t0(), 60 * n), 0),
    }
}

/// `r(n)` of the test cases: a run of `team`/`portal-export`.
pub fn r(n: u64) -> RunRef {
    rr("team", "portal-export", n)
}

/// `tb(n)` of the test cases: a run of `team`/`billing`.
pub fn tb(n: u64) -> RunRef {
    rr("team", "billing", n)
}

/// `ob(n)` of the test cases: a run of `ops`/`billing`.
pub fn ob(n: u64) -> RunRef {
    rr("ops", "billing", n)
}

/// `AT(run)` of the test cases.
pub fn at(run: &RunRef) -> String {
    format!(
        "{} of the workflow {} of the space {}",
        run.run_id, run.workflow, run.space
    )
}

/// The key of the step with this id.
pub fn step_key(id: &str) -> StepKey {
    StepKey::Step(StepId::new(id).unwrap())
}

/// `FETCH` of the test cases.
pub fn fetch() -> StepKey {
    step_key("fetch")
}

/// `TRANSFORM` of the test cases.
pub fn transform() -> StepKey {
    step_key("transform")
}

/// `LOAD` of the test cases.
pub fn load() -> StepKey {
    step_key("load")
}

/// `HOOK` of the test cases: `on_failure.0`.
pub fn hook() -> StepKey {
    StepKey::Entry {
        list: CommandList::OnFailure,
        index: 0,
    }
}

/// The workflow text that `made` takes when a case names none: `YAML` for `portal-export`
/// and `YAML_B` for `billing`.
pub fn yaml_of(run: &RunRef) -> &'static [u8] {
    if run.workflow.as_str() == "billing" {
        YAML_B
    } else {
        YAML
    }
}

/// `state(run, status)` of the test cases.
pub fn state(run: &RunRef, status: RunStatus) -> RunState {
    let started_at = run.run_id.start();
    RunState {
        format: RunState::FORMAT,
        run_id: run.run_id.clone(),
        space: run.space.clone(),
        workflow: run.workflow.clone(),
        status,
        started_at,
        ended_at: status.is_finished().then(|| later(started_at, 7 * 60)),
        requests: Vec::new(),
    }
}

/// `context(run, yaml)` of the test cases.
pub fn context(run: &RunRef, yaml: &[u8]) -> RunContext {
    RunContext {
        format: RunContext::FORMAT,
        run_id: run.run_id.clone(),
        space: run.space.clone(),
        workflow: run.workflow.clone(),
        workflow_version: 7,
        workflow_hash: ContentHash::of(yaml),
        trigger: Trigger::Manual,
        started_by: Actor::User {
            name: "alice".to_owned(),
        },
        started_at: run.run_id.start(),
        interval: Interval::new(ts("2026-12-09T03:00:00Z"), ts("2026-12-10T03:00:00Z")).unwrap(),
        run_attempt: 1,
        params: BTreeMap::new(),
        overridden: BTreeSet::new(),
        vars: BTreeMap::new(),
        source_root: None,
    }
}

/// The expected summary of a run that `made` wrote with this status and the workflow text
/// of its workflow.
pub fn summary(run: &RunRef, status: RunStatus) -> RunSummary {
    RunSummary::new(&state(run, status), &context(run, yaml_of(run)))
}

/// `att(n, ended)` of the test cases.
pub fn att(n: u32, ended: bool) -> Attempt {
    let started_at = later(t0(), 60 * u64::from(n));
    Attempt {
        number: n,
        started_at,
        ended_at: ended.then(|| later(started_at, 30)),
        exit_code: ended.then_some(0),
        signal: None,
        reason: None,
        detail: None,
        process: None,
        log_stop: None,
    }
}

/// `step(run, key, status, [attempts])` of the test cases.
pub fn step(run: &RunRef, key: &StepKey, status: StepStatus, attempts: &[Attempt]) -> StepState {
    StepState {
        format: StepState::FORMAT,
        run_id: run.run_id.clone(),
        step: key.clone(),
        status,
        not_run: None,
        reused_from: None,
        retry_at: None,
        invocation: None,
        attempts: attempts.to_vec(),
    }
}

/// Writes a file by hand. A file that is there is replaced. The folder above it exists.
pub fn write(path: &str, bytes: &[u8]) {
    if let Err(error) = fs::write(path, bytes) {
        panic!("cannot write the file {path}: {error}");
    }
}

/// *Damaged* of the test cases: the file holds `{` and nothing else, which is no document.
pub fn damage(path: &str) {
    write(path, b"{");
}

/// Removes a file of the test's own temporary folder by hand.
pub fn remove(path: &str) {
    if let Err(error) = fs::remove_file(path) {
        panic!("cannot remove the file {path}: {error}");
    }
}

/// Creates the folder at the path, with the folders above it.
pub fn folder(path: &str) {
    if let Err(error) = fs::create_dir_all(path) {
        panic!("cannot create the folder {path}: {error}");
    }
}

/// Whether anything is at the path. No link is followed.
pub fn exists(path: &str) -> bool {
    fs::symlink_metadata(path).is_ok()
}

// ---------------------------------------------------------------------------------------
// 2.2 Logs
// ---------------------------------------------------------------------------------------

/// A line of a log.
pub fn line(at: &str, stream: LogStream, continued: bool, text: &str) -> LogEntry {
    LogEntry::Line(LogLine {
        at: ts(at),
        stream,
        continued,
        text: text.to_owned(),
    })
}

pub fn e1() -> LogEntry {
    line(
        "2026-12-10T03:00:02.500Z",
        LogStream::Out,
        false,
        "fetching page 1",
    )
}

pub fn e2() -> LogEntry {
    line(
        "2026-12-10T03:00:02.731Z",
        LogStream::Err,
        false,
        "warning: slow response",
    )
}

pub fn e3() -> LogEntry {
    line("2026-12-10T03:00:03.004Z", LogStream::Out, false, "done")
}

pub fn e4() -> LogEntry {
    line(
        "2026-12-10T03:00:04.000Z",
        LogStream::Out,
        false,
        "fetching page 2",
    )
}

pub fn e5() -> LogEntry {
    line("2026-12-10T03:00:04.250Z", LogStream::Out, true, " (retry)")
}

pub fn e6() -> LogEntry {
    line("2026-12-10T03:00:05.000Z", LogStream::Err, false, "")
}

pub fn g3() -> LogEntry {
    LogEntry::Gap(LogGap {
        at: ts("2026-12-10T03:00:05.100Z"),
        bytes: 86,
        lines: 2,
    })
}

/// The line of an entry in a log file, with its line feed.
pub fn line_of(entry: &LogEntry) -> Vec<u8> {
    let mut out = Vec::new();
    if let Err(error) = entry.encode(&mut out) {
        panic!("{entry:?} was not encoded: {error}");
    }
    out
}

/// `log(gap_at, [entries])` of the test cases: the header and the line of every entry.
pub fn log_bytes(gap_at: Option<u64>, entries: &[LogEntry]) -> Vec<u8> {
    let mut out = Vec::new();
    LogHeader {
        gap_at: gap_at.map(LogPosition::new),
    }
    .encode(&mut out);
    for entry in entries {
        out.extend_from_slice(&line_of(entry));
    }
    out
}

/// `E1` of the test cases: the end of the log is 131.
pub fn file_e1() -> Vec<u8> {
    log_bytes(None, &[e1(), e2(), e3()])
}

/// `E2` of the test cases: the end of the log is 214.
pub fn file_e2() -> Vec<u8> {
    log_bytes(None, &[e1(), e2(), e3(), e4(), e5()])
}

/// `E3` of the test cases: the end of the log is 244.
pub fn file_e3() -> Vec<u8> {
    log_bytes(Some(45), &[e1(), g3(), e4(), e5(), e6()])
}

/// `D1` of the test cases: a damaged line at the position 45, the end of the log is 103.
pub fn file_d1() -> Vec<u8> {
    [
        b"pero-log 1\n".to_vec(),
        line_of(&e1()),
        b"garbage line\n".to_vec(),
        line_of(&e4()),
    ]
    .concat()
}

/// One entry of an expected answer with its position.
pub fn item(entry: LogEntry, position: u64) -> LogItem {
    LogItem {
        position: LogPosition::new(position),
        entry,
    }
}

/// The entries of an expected answer, written as in the test cases: `items![e1@0, e2@45]`.
/// A name is a function without arguments that gives the entry.
macro_rules! items {
    ($($name:ident @ $position:literal),* $(,)?) => {
        vec![$($crate::support::item($crate::support::$name(), $position)),*]
    };
}
pub(crate) use items;

/// An expected answer of the test cases, `attempt N [entries] next P`: `more` is false and
/// the attempt has not ended.
pub fn got(attempt: u32, entries: Vec<LogItem>, next: u64) -> RunLogResponse {
    RunLogResponse {
        attempt,
        entries,
        next: LogPosition::new(next),
        more: false,
        ended: false,
    }
}

/// The words `more` and `ended` of an expected answer.
pub trait AnswerExt {
    /// `more` is true.
    fn more(self) -> RunLogResponse;
    /// `ended` is true.
    fn ended(self) -> RunLogResponse;
}

impl AnswerExt for RunLogResponse {
    fn more(mut self) -> RunLogResponse {
        self.more = true;
        self
    }

    fn ended(mut self) -> RunLogResponse {
        self.ended = true;
        self
    }
}

/// A read of the store without damaged lines that is not cut.
pub fn clean(answer: RunLogResponse) -> LogRead {
    LogRead {
        answer,
        cut: false,
        damaged: DamagedLines::default(),
    }
}

/// A read of the store without damaged lines that is cut.
pub fn cut(answer: RunLogResponse) -> LogRead {
    LogRead {
        answer,
        cut: true,
        damaged: DamagedLines::default(),
    }
}

// ---------------------------------------------------------------------------------------
// The requests
// ---------------------------------------------------------------------------------------

/// `run_show` of this run.
pub fn show(run: &RunRef) -> RunShowRequest {
    RunShowRequest {
        space: run.space.clone(),
        workflow: run.workflow.clone(),
        run_id: run.run_id.clone(),
    }
}

/// `run_log` of this command of this run, with nothing else set.
pub fn log_of(run: &RunRef, key: &StepKey) -> RunLogRequest {
    RunLogRequest {
        space: run.space.clone(),
        workflow: run.workflow.clone(),
        run_id: run.run_id.clone(),
        step: key.clone(),
        attempt: None,
        after: None,
        search: None,
        limit: None,
        max_bytes: None,
    }
}

/// The members of a log request, written as in the test cases.
pub trait LogRequestExt {
    fn attempt(self, n: u32) -> RunLogRequest;
    fn after(self, position: u64) -> RunLogRequest;
    fn search(self, text: &str) -> RunLogRequest;
    fn limit(self, n: u32) -> RunLogRequest;
    fn max_bytes(self, n: u32) -> RunLogRequest;
}

impl LogRequestExt for RunLogRequest {
    fn attempt(mut self, n: u32) -> RunLogRequest {
        self.attempt = Some(n);
        self
    }

    fn after(mut self, position: u64) -> RunLogRequest {
        self.after = Some(LogPosition::new(position));
        self
    }

    fn search(mut self, text: &str) -> RunLogRequest {
        self.search = Some(text.to_owned());
        self
    }

    fn limit(mut self, n: u32) -> RunLogRequest {
        self.limit = Some(NonZeroU32::new(n).unwrap());
        self
    }

    fn max_bytes(mut self, n: u32) -> RunLogRequest {
        self.max_bytes = Some(NonZeroU32::new(n).unwrap());
        self
    }
}

/// `run_list` with nothing set.
pub fn list() -> RunListRequest {
    RunListRequest::default()
}

/// The members of a list request, written as in the test cases.
pub trait ListRequestExt {
    fn space(self, name: &str) -> RunListRequest;
    fn workflow(self, name: &str) -> RunListRequest;
    fn active(self, active: bool) -> RunListRequest;
    fn limit(self, n: u32) -> RunListRequest;
    fn after(self, run: &RunRef) -> RunListRequest;
}

impl ListRequestExt for RunListRequest {
    fn space(mut self, name: &str) -> RunListRequest {
        self.space = Some(space(name));
        self
    }

    fn workflow(mut self, name: &str) -> RunListRequest {
        self.workflow = Some(workflow(name));
        self
    }

    fn active(mut self, active: bool) -> RunListRequest {
        self.active = Some(active);
        self
    }

    fn limit(mut self, n: u32) -> RunListRequest {
        self.limit = Some(NonZeroU32::new(n).unwrap());
        self
    }

    fn after(mut self, run: &RunRef) -> RunListRequest {
        self.after = Some(run.clone());
        self
    }
}

/// The scope of these spaces.
pub fn spaces_scope(names: &[&str]) -> RunScope {
    RunScope::Spaces(names.iter().map(|name| space(name)).collect())
}

/// The scope of one workflow.
pub fn workflow_scope(space_name: &str, workflow_name: &str) -> RunScope {
    RunScope::Workflow {
        space: space(space_name),
        workflow: workflow(workflow_name),
    }
}

/// The query of a request that names nothing but its scope: every run, from the start of
/// the list, 50 in a page.
pub fn query(scope: RunScope) -> RunQuery {
    RunQuery {
        scope,
        active_only: false,
        after: None,
        limit: 50,
    }
}

/// An answer of `run_list`.
pub fn listed(runs: Vec<RunSummary>, next: Option<RunRef>) -> RunListResponse {
    RunListResponse { runs, next }
}

/// A page of the store that is not cut and met nothing beside its runs.
pub fn page(runs: Vec<RunSummary>, next: Option<RunRef>) -> RunPage {
    RunPage {
        answer: listed(runs, next),
        cut: false,
        unlisted: Vec::new(),
        foreign: ForeignEntries::default(),
    }
}

// ---------------------------------------------------------------------------------------
// 2.4 The callers
// ---------------------------------------------------------------------------------------

pub const ALICE: Caller = Caller::Local { uid: 1001 };
pub const BOB: Caller = Caller::Local { uid: 1002 };
pub const CAROL: Caller = Caller::Local { uid: 1003 };
pub const DAVE: Caller = Caller::Local { uid: 1004 };
pub const NOBODY: Caller = Caller::Local { uid: 1999 };

/// The identity of a user of the table of `Users`: the name and no groups.
pub fn identity(name: &str) -> Identity {
    Identity::new(name, Vec::<String>::new())
}

/// `Users` of the test cases: an authenticator with a table of four users, a queue of
/// staged errors and the list of its calls.
#[derive(Default)]
pub struct Users {
    staged: RefCell<VecDeque<AuthenticationError>>,
    calls: RefCell<Vec<Caller>>,
}

impl Users {
    pub fn new() -> Users {
        Users::default()
    }

    /// Stages an error: the next call that finds it returns it.
    pub fn stage(&self, error: AuthenticationError) {
        self.staged.borrow_mut().push_back(error);
    }

    /// Every caller that was asked for, in order.
    pub fn calls(&self) -> Vec<Caller> {
        self.calls.borrow().clone()
    }
}

impl Authenticator for Users {
    async fn authenticate(&self, caller: &Caller) -> Result<Identity, AuthenticationError> {
        self.calls.borrow_mut().push(caller.clone());
        if let Some(error) = self.staged.borrow_mut().pop_front() {
            return Err(error);
        }
        let Caller::Local { uid } = caller;
        match *uid {
            1001 => Ok(identity("alice")),
            1002 => Ok(identity("bob")),
            1003 => Ok(identity("carol")),
            1004 => Ok(identity("dave")),
            uid => Err(AuthenticationError::UnknownUser { uid }),
        }
    }
}

/// `MAP` of the test cases.
pub fn map() -> AccessMap {
    let spaces: BTreeMap<SpaceName, Grants> = BTreeMap::from([
        (
            space("team"),
            Grants::from([
                (Subject::user("alice"), AccessLevel::Member),
                (Subject::user("bob"), AccessLevel::Reader),
            ]),
        ),
        (
            space("ops"),
            Grants::from([(Subject::user("bob"), AccessLevel::Reader)]),
        ),
    ]);
    match AccessMap::new(BTreeSet::from([Subject::user("carol")]), spaces) {
        Ok(map) => map,
        Err(error) => panic!("the map of the test cases is refused: {error}"),
    }
}

/// One call of the check: the identity, the space and the level.
pub type Check = (Identity, Option<SpaceName>, AccessLevel);

/// `Recording` of the test cases: an authorizer that returns one fixed answer and records
/// every call.
pub struct Recording {
    answer: Result<Scope, AuthorizationError>,
    calls: RefCell<Vec<Check>>,
}

impl Recording {
    pub fn new(answer: Result<Scope, AuthorizationError>) -> Recording {
        Recording {
            answer,
            calls: RefCell::new(Vec::new()),
        }
    }

    /// An authorizer that answers with the scope of these spaces and levels.
    pub fn admits(levels: &[(&str, AccessLevel)]) -> Recording {
        Recording::new(Ok(Scope::new(
            levels
                .iter()
                .map(|(name, level)| (space(name), *level))
                .collect(),
        )))
    }

    /// Every call, in order.
    pub fn calls(&self) -> Vec<Check> {
        self.calls.borrow().clone()
    }
}

impl Authorizer for Recording {
    fn check(
        &self,
        identity: &Identity,
        space: Option<&SpaceName>,
        needed: AccessLevel,
    ) -> Result<Scope, AuthorizationError> {
        self.calls
            .borrow_mut()
            .push((identity.clone(), space.cloned(), needed));
        self.answer.clone()
    }
}

/// `value(store)` of the test cases: the value over this store, a new `Users` and `MAP`.
pub fn value<S>(store: &Rc<S>) -> RunQueries<S, Users, AccessMap> {
    RunQueries::new(Rc::clone(store), Rc::new(Users::new()), Rc::new(map()))
}

// ---------------------------------------------------------------------------------------
// 2.1 and 2.3 The file store and its scenes
// ---------------------------------------------------------------------------------------

/// `TMP` with `FS`, the one store value that makes and writes every run of a case.
pub struct Scene {
    pub tmp: Tmp,
    pub fs: Rc<FileStore>,
}

impl Scene {
    /// A new `TMP` and `FS` over `ROOT`, which does not exist.
    pub fn new() -> Scene {
        let tmp = Tmp::new();
        let fs = Rc::new(FileStore::new(tmp.root()).unwrap());
        Scene { tmp, fs }
    }

    /// `value(FS)` of the test cases.
    pub fn value(&self) -> RunQueries<FileStore, Users, AccessMap> {
        value(&self.fs)
    }

    /// `made(run, status, yaml, steps)` of the test cases, awaited.
    pub async fn made_with_async(
        &self,
        run: &RunRef,
        status: RunStatus,
        yaml: &[u8],
        steps: Vec<StepState>,
    ) {
        let new = NewRun {
            state: state(run, RunStatus::Queued),
            context: context(run, yaml),
            workflow: yaml.to_vec(),
            steps,
        };
        if let Err(error) = self.fs.create_run(&new).await {
            panic!("the run {run:?} was not created: {error:?}");
        }
        if status != RunStatus::Queued {
            self.write_state_async(&state(run, status)).await;
        }
    }

    /// `made(run, status, yaml, steps)` of the test cases.
    pub fn made_with(&self, run: &RunRef, status: RunStatus, yaml: &[u8], steps: Vec<StepState>) {
        ready(self.made_with_async(run, status, yaml, steps));
    }

    /// `made(run, status)` of the test cases: the workflow text of its workflow, no steps.
    pub async fn made_async(&self, run: &RunRef, status: RunStatus) {
        self.made_with_async(run, status, yaml_of(run), Vec::new())
            .await;
    }

    /// `made(run, status)` of the test cases.
    pub fn made(&self, run: &RunRef, status: RunStatus) {
        ready(self.made_async(run, status));
    }

    /// `FS.write_run_state(&state)`, awaited.
    pub async fn write_state_async(&self, state: &RunState) {
        if let Err(error) = self.fs.write_run_state(state).await {
            panic!("the run state {state:?} was not written: {error:?}");
        }
    }

    /// `FS.write_run_state(&state)`.
    pub fn write_state(&self, state: &RunState) {
        ready(self.write_state_async(state));
    }

    /// `put_step(run, state)` of the test cases, awaited.
    pub async fn put_step_async(&self, run: &RunRef, state: &StepState) {
        if let Err(error) = self.fs.write_step_state(run, state).await {
            panic!("the step state {state:?} was not written: {error:?}");
        }
    }

    /// `put_step(run, state)` of the test cases.
    pub fn put_step(&self, run: &RunRef, state: &StepState) {
        ready(self.put_step_async(run, state));
    }

    /// `HISTORY` of the test cases, awaited. Without `r(0)` it is what a case builds after
    /// `LOGS`, where `r(0)` is there already and is `running`.
    pub async fn history_async(&self, with_r0: bool) {
        if with_r0 {
            self.made_async(&r(0), RunStatus::Success).await;
        }
        for n in 1..=3 {
            self.made_async(&r(n), RunStatus::Success).await;
        }
        self.made_async(&r(4), RunStatus::Running).await;
        self.made_async(&tb(2), RunStatus::Failed).await;
        self.made_async(&ob(1), RunStatus::Queued).await;
    }

    /// `LOGS` of the test cases, awaited.
    pub async fn logs_async(&self) {
        let run = r(0);
        let steps = vec![
            step(
                &run,
                &fetch(),
                StepStatus::Running,
                &[att(1, true), att(2, true), att(3, false)],
            ),
            step(&run, &hook(), StepStatus::Success, &[att(1, true)]),
        ];
        self.made_with_async(&run, RunStatus::Running, YAML, steps)
            .await;
        self.put(&run, &fetch(), 1, &file_e1());
        self.put(&run, &fetch(), 2, &file_e3());
        self.put(&run, &fetch(), 3, &file_e2());
        self.put(&run, &hook(), 1, &file_e1());
    }

    /// A new scene with `HISTORY`.
    pub fn history() -> Scene {
        let scene = Scene::new();
        ready(scene.history_async(true));
        scene
    }

    /// A new scene with `LOGS`.
    pub fn logs() -> Scene {
        let scene = Scene::new();
        ready(scene.logs_async());
        scene
    }

    /// A new scene with both scenes, awaited: `LOGS`, then the runs of `HISTORY` except
    /// `r(0)`, which is `running`.
    pub async fn both_async() -> Scene {
        let scene = Scene::new();
        scene.logs_async().await;
        scene.history_async(false).await;
        scene
    }

    /// A new scene with both scenes.
    pub fn both() -> Scene {
        ready(Scene::both_async())
    }

    /// `tree()` of the test cases.
    pub fn tree(&self) -> Tree {
        self.tmp.tree()
    }

    /// `DIR(run)` of the test cases.
    pub fn dir(&self, run: &RunRef) -> String {
        self.fs.run_files(run).dir
    }

    /// `WF(run)` of the test cases: the folder above `DIR(run)`.
    pub fn wf(&self, run: &RunRef) -> String {
        let dir = self.dir(run);
        match Path::new(&dir).parent().and_then(Path::to_str) {
            Some(parent) => parent.to_owned(),
            None => panic!("the run folder {dir} has no folder above it"),
        }
    }

    /// `RUN(run)` of the test cases.
    pub fn run_json(&self, run: &RunRef) -> String {
        format!("{}/run.json", self.dir(run))
    }

    /// `CONTEXT(run)` of the test cases.
    pub fn context_file(&self, run: &RunRef) -> String {
        self.fs.run_files(run).context_file
    }

    /// `COPY(run)` of the test cases.
    pub fn copy(&self, run: &RunRef) -> String {
        format!("{}/workflow.yaml", self.dir(run))
    }

    /// `STATE(run, key)` of the test cases.
    pub fn state_json(&self, run: &RunRef, key: &StepKey) -> String {
        format!("{}/state.json", self.fs.step_files(run, key).dir)
    }

    /// `LOG(run, key, n)` of the test cases.
    pub fn log(&self, run: &RunRef, key: &StepKey, n: u32) -> String {
        self.fs.attempt_files(run, key, n).log_file
    }

    /// `put(run, key, n, bytes)` of the test cases.
    pub fn put(&self, run: &RunRef, key: &StepKey, n: u32, bytes: &[u8]) {
        write(&self.log(run, key, n), bytes);
    }

    /// Appends bytes to `LOG(run, key, n)`.
    pub fn append(&self, run: &RunRef, key: &StepKey, n: u32, bytes: &[u8]) {
        let path = self.log(run, key, n);
        let mut file = match OpenOptions::new().append(true).open(&path) {
            Ok(file) => file,
            Err(error) => panic!("cannot open the file {path} for appending: {error}"),
        };
        if let Err(error) = file.write_all(bytes) {
            panic!("cannot append to the file {path}: {error}");
        }
    }

    /// *The oracle* of a list: `FS.list_runs(&query)`, awaited.
    pub async fn list_oracle_async(&self, query: &RunQuery) -> RunPage {
        match self.fs.list_runs(query).await {
            Ok(page) => page,
            Err(error) => panic!("the oracle of {query:?} failed: {error:?}"),
        }
    }

    /// *The oracle* of a list.
    pub fn list_oracle(&self, query: &RunQuery) -> RunPage {
        ready(self.list_oracle_async(query))
    }

    /// *The oracle* of a read of a log: `FS.read_log(&request)`, awaited. It must be `Ok`.
    pub async fn log_oracle_async(&self, request: &RunLogRequest) -> LogRead {
        match self.fs.read_log(request).await {
            Ok(read) => read,
            Err(error) => panic!("the oracle of {request:?} failed: {error:?}"),
        }
    }
}

// ---------------------------------------------------------------------------------------
// 2.5 The scripted store
// ---------------------------------------------------------------------------------------

/// One call of the scripted store, with its argument.
#[derive(Debug, Clone, PartialEq)]
pub enum Call {
    ListRuns(RunQuery),
    ReadLog(RunLogRequest),
    RunState(RunRef),
    RunContext(RunRef),
    WorkflowCopy(RunContext),
    StepStates(RunRef),
}

/// `Script` of the test cases: a store that returns what a case staged and records every
/// call.
#[derive(Default)]
pub struct Script {
    list_runs: RefCell<VecDeque<Result<RunPage, ListRunsError>>>,
    read_log: RefCell<VecDeque<Result<LogRead, ReadLogError>>>,
    run_state: RefCell<VecDeque<Result<Option<RunState>, ReadStateError>>>,
    run_context: RefCell<VecDeque<Result<Option<RunContext>, ReadStateError>>>,
    workflow_copy: RefCell<VecDeque<Result<Vec<u8>, ReadStateError>>>,
    step_states: RefCell<VecDeque<Result<Vec<StepState>, ReadStateError>>>,
    calls: RefCell<Vec<Call>>,
}

/// Takes the first staged result of a queue; an empty queue fails the test.
fn staged<T>(queue: &RefCell<VecDeque<T>>, method: &str) -> T {
    match queue.borrow_mut().pop_front() {
        Some(result) => result,
        None => panic!("the store was asked for {method}, and nothing is staged for it"),
    }
}

impl Script {
    /// A store with nothing staged: every call fails the test.
    pub fn new() -> Script {
        Script::default()
    }

    /// Stages a result of `list_runs`.
    pub fn list(self, result: Result<RunPage, ListRunsError>) -> Script {
        self.list_runs.borrow_mut().push_back(result);
        self
    }

    /// Stages a result of `read_log`.
    pub fn log(self, result: Result<LogRead, ReadLogError>) -> Script {
        self.read_log.borrow_mut().push_back(result);
        self
    }

    /// Stages a result of `run_state`.
    pub fn state(self, result: Result<Option<RunState>, ReadStateError>) -> Script {
        self.run_state.borrow_mut().push_back(result);
        self
    }

    /// Stages a result of `run_context`.
    pub fn context(self, result: Result<Option<RunContext>, ReadStateError>) -> Script {
        self.run_context.borrow_mut().push_back(result);
        self
    }

    /// Stages a result of `workflow_copy`.
    pub fn copy(self, result: Result<Vec<u8>, ReadStateError>) -> Script {
        self.workflow_copy.borrow_mut().push_back(result);
        self
    }

    /// Stages a result of `step_states`.
    pub fn steps(self, result: Result<Vec<StepState>, ReadStateError>) -> Script {
        self.step_states.borrow_mut().push_back(result);
        self
    }

    /// Every call, in order.
    pub fn calls(&self) -> Vec<Call> {
        self.calls.borrow().clone()
    }

    /// How many results are still staged, for each method that has some.
    fn unspent(&self) -> Vec<(&'static str, usize)> {
        [
            ("list_runs", self.list_runs.borrow().len()),
            ("read_log", self.read_log.borrow().len()),
            ("run_state", self.run_state.borrow().len()),
            ("run_context", self.run_context.borrow().len()),
            ("workflow_copy", self.workflow_copy.borrow().len()),
            ("step_states", self.step_states.borrow().len()),
        ]
        .into_iter()
        .filter(|(_, left)| *left != 0)
        .collect()
    }

    /// Throws away a store that a case sends no request to, with everything that is staged
    /// in it: a row of a table that the case does not take.
    pub fn discard(self) {
        self.list_runs.borrow_mut().clear();
        self.read_log.borrow_mut().clear();
        self.run_state.borrow_mut().clear();
        self.run_context.borrow_mut().clear();
        self.workflow_copy.borrow_mut().clear();
        self.step_states.borrow_mut().clear();
    }

    /// Every queue is empty: what was staged was asked for.
    #[track_caller]
    pub fn spent(&self, label: &str) {
        let unspent = self.unspent();
        assert!(
            unspent.is_empty(),
            "{label}: staged and never asked for: {unspent:?}"
        );
    }
}

impl Drop for Script {
    /// A case that forgot `spent` still fails when something staged was never asked for.
    fn drop(&mut self) {
        if !std::thread::panicking() {
            let unspent = self.unspent();
            assert!(
                unspent.is_empty(),
                "a scripted store was dropped with results that were never asked for: {unspent:?}"
            );
        }
    }
}

impl HistoryStore for Script {
    async fn list_runs(&self, query: &RunQuery) -> Result<RunPage, ListRunsError> {
        self.calls.borrow_mut().push(Call::ListRuns(query.clone()));
        staged(&self.list_runs, "list_runs")
    }
}

impl LogStore for Script {
    async fn read_log(&self, request: &RunLogRequest) -> Result<LogRead, ReadLogError> {
        self.calls.borrow_mut().push(Call::ReadLog(request.clone()));
        staged(&self.read_log, "read_log")
    }
}

impl RunStore for Script {
    async fn create_run(&self, new: &NewRun) -> Result<(), CreateRunError> {
        panic!("the value called create_run for {:?}", new.run_ref());
    }

    async fn write_run_state(&self, state: &RunState) -> Result<(), WriteStateError> {
        panic!("the value called write_run_state with {state:?}");
    }

    async fn write_step_state(
        &self,
        run: &RunRef,
        state: &StepState,
    ) -> Result<(), WriteStateError> {
        panic!("the value called write_step_state for {run:?} with {state:?}");
    }

    async fn run_state(&self, run: &RunRef) -> Result<Option<RunState>, ReadStateError> {
        self.calls.borrow_mut().push(Call::RunState(run.clone()));
        staged(&self.run_state, "run_state")
    }

    async fn run_context(&self, run: &RunRef) -> Result<Option<RunContext>, ReadStateError> {
        self.calls.borrow_mut().push(Call::RunContext(run.clone()));
        staged(&self.run_context, "run_context")
    }

    async fn workflow_copy(&self, context: &RunContext) -> Result<Vec<u8>, ReadStateError> {
        self.calls
            .borrow_mut()
            .push(Call::WorkflowCopy(context.clone()));
        staged(&self.workflow_copy, "workflow_copy")
    }

    async fn step_state(
        &self,
        run: &RunRef,
        step: &StepKey,
    ) -> Result<Option<StepState>, ReadStateError> {
        panic!("the value called step_state for {step} of {run:?}");
    }

    async fn step_states(&self, run: &RunRef) -> Result<Vec<StepState>, ReadStateError> {
        self.calls.borrow_mut().push(Call::StepStates(run.clone()));
        staged(&self.step_states, "step_states")
    }

    async fn step_result(
        &self,
        run: &RunRef,
        step: &StepKey,
        attempt: u32,
    ) -> Result<Option<StepResult>, ReadStateError> {
        panic!("the value called step_result for the attempt {attempt} of {step} of {run:?}");
    }

    async fn active_runs(&self) -> Result<Vec<RunRef>, StorageError> {
        panic!("the value called active_runs");
    }

    async fn take_run(&self, run: &RunRef) -> Result<Take, StorageError> {
        panic!("the value called take_run for {run:?}");
    }

    fn run_files(&self, run: &RunRef) -> RunFiles {
        panic!("the value called run_files for {run:?}");
    }

    fn step_files(&self, run: &RunRef, step: &StepKey) -> StepFiles {
        panic!("the value called step_files for {step} of {run:?}");
    }

    fn attempt_files(&self, run: &RunRef, step: &StepKey, attempt: u32) -> AttemptFiles {
        panic!("the value called attempt_files for the attempt {attempt} of {step} of {run:?}");
    }
}

/// A staged `std::io::Error` of the test cases.
pub fn staged_io() -> std::io::Error {
    std::io::Error::other("staged")
}

/// A staged `JoinError` of the test cases: the error of a task of the local runtime that
/// was aborted before it ran. The task never ends by itself, so nothing is waited for.
pub async fn join_error() -> tokio::task::JoinError {
    let handle = tokio::task::spawn_local(std::future::pending::<()>());
    handle.abort();
    match handle.await {
        Err(error) => error,
        Ok(()) => panic!("a task that never ends has ended"),
    }
}

// ---------------------------------------------------------------------------------------
// 2.6 The daemon's log
// ---------------------------------------------------------------------------------------

/// One record of the `log` facade.
#[derive(Clone)]
struct Heard {
    thread: ThreadId,
    level: log::Level,
    target: String,
    text: String,
}

/// The one listener of the test target: it keeps the thread, the level, the target and the
/// text of every record.
struct Listener {
    records: Mutex<Vec<Heard>>,
}

impl Listener {
    fn with<T>(&self, f: impl FnOnce(&mut Vec<Heard>) -> T) -> T {
        match self.records.lock() {
            Ok(mut records) => f(&mut records),
            Err(poisoned) => f(&mut poisoned.into_inner()),
        }
    }
}

impl log::Log for Listener {
    fn enabled(&self, _metadata: &log::Metadata<'_>) -> bool {
        true
    }

    fn log(&self, record: &log::Record<'_>) {
        let heard = Heard {
            thread: std::thread::current().id(),
            level: record.level(),
            target: record.target().to_owned(),
            text: record.args().to_string(),
        };
        self.with(|records| records.push(heard));
    }

    fn flush(&self) {}
}

static LISTENER: Listener = Listener {
    records: Mutex::new(Vec::new()),
};
static INSTALL: Once = Once::new();
static MARKS: AtomicU64 = AtomicU64::new(0);

/// The target of the record with which `heard` finds out that the listener hears the
/// lowest level. Such a record is no record of a case.
const MARK_TARGET: &str = "daemon_run_queries::mark";

/// Installs the listener, once, with the level `Trace`. A process that has a logger already
/// fails the case.
fn listen() {
    INSTALL.call_once(|| {
        if let Err(error) = log::set_logger(&LISTENER) {
            panic!("the test process has a logger already, and the cases need their own: {error}");
        }
        log::set_max_level(log::LevelFilter::Trace);
    });
}

/// Where the records of a case start: the number of records that the listener held when
/// the case began to listen.
struct Mark {
    start: usize,
    thread: ThreadId,
}

/// Begins to listen. It writes a record of its own at the lowest level and looks for it, so
/// a listener that does not hear every level fails the case.
fn mark() -> Mark {
    listen();
    let thread = std::thread::current().id();
    let text = format!("mark {}", MARKS.fetch_add(1, Ordering::Relaxed));
    log::trace!(target: MARK_TARGET, "{text}");
    let start = LISTENER.with(|records| {
        records
            .iter()
            .rposition(|heard| heard.target == MARK_TARGET && heard.text == text)
            .map(|index| index + 1)
    });
    match start {
        Some(start) => Mark { start, thread },
        None => panic!("the listener of the test target did not hear a record at the level trace"),
    }
}

/// The records that were written on the thread of the case since the mark, in order. The
/// target of each is `pero_api::queries` or starts with `pero_api::queries::`.
#[track_caller]
fn since(mark: &Mark) -> Records {
    let heard: Vec<Heard> = LISTENER.with(|records| {
        records[mark.start..]
            .iter()
            .filter(|heard| heard.thread == mark.thread && heard.target != MARK_TARGET)
            .cloned()
            .collect()
    });
    for record in &heard {
        assert!(
            record.target == "pero_api::queries"
                || record.target.starts_with("pero_api::queries::"),
            "a record of the case has the target {}: {} {}",
            record.target,
            record.level,
            record.text
        );
    }
    heard
        .into_iter()
        .map(|record| (record.level, record.text))
        .collect()
}

/// `heard(f)` of the test cases: runs `f` and returns what it gave and the records that
/// were written on the thread of the case while it ran.
#[track_caller]
pub fn heard<T>(f: impl FnOnce() -> T) -> (T, Records) {
    let mark = mark();
    let output = f();
    let records = since(&mark);
    (output, records)
}

/// `heard` for a case on a runtime: the records that were written on the thread of the
/// case while the future was awaited.
pub async fn heard_async<F: Future>(future: F) -> (F::Output, Records) {
    let mark = mark();
    let output = future.await;
    let records = since(&mark);
    (output, records)
}

/// `chain(error)` of the test cases: the `Display` of the error, then for every `source()`
/// in turn `: ` and its `Display`.
pub fn chain(error: &dyn Error) -> String {
    let mut text = error.to_string();
    let mut source = error.source();
    while let Some(cause) = source {
        text.push_str(": ");
        text.push_str(&cause.to_string());
        source = cause.source();
    }
    text
}

// ---------------------------------------------------------------------------------------
// 2.7 Every answer
// ---------------------------------------------------------------------------------------

/// `ready(future)` of the test cases: one poll with `Waker::noop()`; a future that is not
/// ready fails the case (G5).
#[track_caller]
pub fn ready<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    match future.as_mut().poll(&mut context) {
        Poll::Ready(output) => output,
        Poll::Pending => panic!("the future is not ready at its first poll"),
    }
}

/// `checked(error)` of the test cases: G7 and G8 for an error answer of the command with
/// this name.
#[track_caller]
pub fn checked(command: &str, error: ApiError) -> ApiError {
    let allowed = match error.code {
        ErrorCode::BadRequest
        | ErrorCode::Unauthenticated
        | ErrorCode::Forbidden
        | ErrorCode::NotFound
        | ErrorCode::Internal => true,
        ErrorCode::Invalid => command == "run_log",
        ErrorCode::UnknownCommand
        | ErrorCode::MethodNotAllowed
        | ErrorCode::Conflict
        | ErrorCode::TooLarge
        | ErrorCode::Unavailable => false,
    };
    assert!(
        allowed,
        "{command} answered with the code {}: {}",
        error.code, error.message
    );
    let message = &error.message;
    // M8 of the specification starts with the position of the request, a decimal number,
    // so a digit is accepted beside a lower-case letter.
    assert!(
        message
            .chars()
            .next()
            .is_some_and(|first| first.is_lowercase() || first.is_ascii_digit()),
        "the message of {command} starts neither with a lower-case letter nor with a digit: {message:?}"
    );
    assert!(
        !message.ends_with('.'),
        "the message of {command} ends with a full stop: {message:?}"
    );
    assert!(
        !message.contains('\n') && !message.contains('\r'),
        "the message of {command} has a line break: {message:?}"
    );
    assert!(
        message.chars().count() <= 512,
        "the message of {command} has more than 512 characters: {message:?}"
    );
    assert!(
        !message.contains("/staged"),
        "the message of {command} holds a staged path: {message:?}"
    );
    TMPS.with(|tmps| {
        for tmp in tmps.borrow().iter() {
            assert!(
                !message.contains(tmp.as_str()),
                "the message of {command} holds the temporary folder: {message:?}"
            );
        }
    });
    error
}

/// One answer of the value, awaited, with an error put through `checked`.
pub async fn answered<B, C>(
    backend: &B,
    caller: &Caller,
    request: C,
) -> Result<C::Response, ApiError>
where
    B: Handle<C>,
    C: Command,
{
    backend
        .handle(caller, request)
        .await
        .map_err(|error| checked(C::NAME, error))
}

/// An answer of the value and the records that were written while it was made.
pub struct Told<T> {
    pub answer: Result<T, ApiError>,
    pub records: Records,
}

/// One command on a runtime: the answer, with an error put through `checked`, and the
/// records of the call.
pub async fn told<B, C>(backend: &B, caller: &Caller, request: C) -> Told<C::Response>
where
    B: Handle<C>,
    C: Command,
{
    let (answer, records) = heard_async(answered(backend, caller, request)).await;
    Told { answer, records }
}

/// One command outside a runtime, through `ready`: the answer, with an error put through
/// `checked`, and the records of the call.
#[track_caller]
pub fn ask<B, C>(backend: &B, caller: &Caller, request: C) -> Told<C::Response>
where
    B: Handle<C>,
    C: Command,
{
    ready(told(backend, caller, request))
}

impl<T: Debug + PartialEq> Told<T> {
    /// The answer is a success, and it is returned.
    #[track_caller]
    pub fn success(self, label: &str) -> T {
        match self.answer {
            Ok(answer) => answer,
            Err(error) => panic!("{label}: {} {:?}", error.code, error.message),
        }
    }

    /// The answer is this success.
    #[track_caller]
    pub fn is(&self, label: &str, want: &T) -> &Told<T> {
        match &self.answer {
            Ok(answer) => assert!(
                answer == want,
                "{label}:\n   got {answer:?}\n  want {want:?}"
            ),
            Err(error) => panic!(
                "{label}: {} {:?}\n  want {want:?}",
                error.code, error.message
            ),
        }
        self
    }

    /// The answer is an error with this code, and it is returned.
    #[track_caller]
    pub fn error(&self, label: &str, code: ErrorCode) -> &ApiError {
        match &self.answer {
            Ok(answer) => panic!("{label}: a success, and not {code}: {answer:?}"),
            Err(error) => {
                assert_eq!(error.code, code, "{label}: {:?}", error.message);
                error
            }
        }
    }

    /// The answer is an error with this code and this message.
    #[track_caller]
    pub fn refused(&self, label: &str, code: ErrorCode, message: &str) -> &Told<T> {
        let error = self.error(label, code);
        assert_eq!(error.message, message, "{label}");
        self
    }

    /// *No record*: nothing was written, at any level.
    #[track_caller]
    pub fn silent(&self, label: &str) -> &Told<T> {
        assert!(
            self.records.is_empty(),
            "{label}: records were written: {:?}",
            self.records
        );
        self
    }

    /// *The records are X*: the list equals this one exactly.
    #[track_caller]
    pub fn wrote(&self, label: &str, want: &[(log::Level, String)]) -> &Told<T> {
        assert!(
            self.records == want,
            "{label}: the records:\n   got {:?}\n  want {want:?}",
            self.records
        );
        self
    }
}

/// What a case says of the text of one record: the whole text, or how it ends.
#[derive(Debug)]
pub enum Said {
    Is(String),
    Ends(String),
}

/// What a case says of one record: its level and its text.
pub type Wanted = (log::Level, Said);

/// The records are these, one for one and in this order.
#[track_caller]
pub fn assert_records(label: &str, records: &Records, want: &[Wanted]) {
    let alike = records.len() == want.len()
        && records
            .iter()
            .zip(want)
            .all(|((level, text), (want_level, said))| {
                level == want_level
                    && match said {
                        Said::Is(whole) => text == whole,
                        Said::Ends(end) => text.ends_with(end.as_str()),
                    }
            });
    assert!(
        alike,
        "{label}: the records:\n   got {records:?}\n  want {want:?}"
    );
}

/// A record at the level `error`.
pub fn error_record(text: impl Into<String>) -> (log::Level, String) {
    (log::Level::Error, text.into())
}

/// A record at the level `warn`.
pub fn warn_record(text: impl Into<String>) -> (log::Level, String) {
    (log::Level::Warn, text.into())
}

/// A record at the level `info`.
pub fn info_record(text: impl Into<String>) -> (log::Level, String) {
    (log::Level::Info, text.into())
}
