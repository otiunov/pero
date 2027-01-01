//! Helpers shared by the test modules of this task: the conventions of `test-cases.md`.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{Debug, Write as _};
use std::fs::{self, File, OpenOptions};
use std::future::Future;
use std::io::{BufWriter, Write as _};
use std::num::NonZeroU32;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::pin::pin;
use std::process::{Command, Stdio};
use std::task::{Context, Poll, Waker};

use pero_contracts::api::{LogItem, RunLogRequest, RunLogResponse, RunRef};
use pero_contracts::state::{
    Actor, Attempt, CommandList, ReadError, RunContext, RunState, RunStatus, StateFile, StepKey,
    StepState, StepStatus, Trigger,
};
use pero_contracts::step_log::{LogEntry, LogGap, LogHeader, LogLine, LogPosition, LogStream};
use pero_contracts::{
    ContentHash, Duration, FormatVersionError, Interval, RunId, StepId, Timestamp,
};
use pero_state::{
    DamagedLines, FileStore, LogRead, LogStore, NewRun, ReadLogError, ReadStateError, RunStore,
    StorageError,
};
use tempfile::TempDir;

/// `YAML` of the test cases: the bytes of a small workflow file.
pub const YAML: &[u8] =
    b"format: 1\nname: portal-export\nsteps:\n  - id: fetch\n    run: echo hi\n    timeout: 1m\n";

/// `HEAD` of the test cases: the header of a log without a note.
pub const HEAD: &[u8] = b"pero-log 1\n";

/// The bound of the scan as a number of the test cases: 64 MiB. The fixtures use the number
/// and not the constant of the crate, so that a wrong constant is noticed.
pub const SCAN: u64 = 67_108_864;

/// The number of lines of `BIG`.
pub const BIG_LINES: u64 = 72_000;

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

    /// `LOG(r, key, n)` of the test cases.
    pub fn log_of(&self, r: &RunRef, key: &StepKey, n: u32) -> String {
        self.store().attempt_files(r, key, n).log_file
    }

    /// The step folder of a command, as `step_files` gives it.
    pub fn step_dir_of(&self, r: &RunRef, key: &StepKey) -> String {
        self.store().step_files(r, key).dir
    }

    /// Where the step state of a command is: the step folder followed by `/state.json`.
    pub fn state_of(&self, r: &RunRef, key: &StepKey) -> String {
        format!("{}/state.json", self.step_dir_of(r, key))
    }

    /// One call on a new store value, outside a runtime, through `ready`. Whatever the call
    /// gives, it changes nothing below `TMP` (GA5).
    pub fn read(&self, request: &RunLogRequest) -> Result<LogRead, ReadLogError> {
        let before = self.tree();
        let result = ready(self.store().read_log(request));
        let after = self.tree();
        assert!(
            before == after,
            "the read of {} changed {:?}",
            describe(request),
            changed(&before, &after)
        );
        result
    }

    /// One call on a new store value, outside a runtime, through `ready`, without the
    /// comparison of the trees: for the files of 64 MiB and more.
    pub fn read_large(&self, request: &RunLogRequest) -> Result<LogRead, ReadLogError> {
        ready(self.store().read_log(request))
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
/// ready (TH1).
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

/// Writes a file by hand. A file that is there is replaced. The folder above it exists.
pub fn write(path: &str, bytes: &[u8]) {
    if let Err(error) = fs::write(path, bytes) {
        panic!("cannot write the file {path}: {error}");
    }
}

/// Makes a symbolic link at `path` that leads to `target`.
pub fn link(target: &str, path: &str) {
    if let Err(error) = symlink(target, path) {
        panic!("cannot make the link {path} to {target}: {error}");
    }
}

/// Renames an entry by hand.
pub fn rename(from: &str, to: &str) {
    if let Err(error) = fs::rename(from, to) {
        panic!("cannot rename {from} to {to}: {error}");
    }
}

/// Removes a file of the test's own temporary folder by hand.
pub fn remove(path: &str) {
    if let Err(error) = fs::remove_file(path) {
        panic!("cannot remove the file {path}: {error}");
    }
}

/// Whether anything is at the path. No link is followed.
pub fn exists(path: &str) -> bool {
    fs::symlink_metadata(path).is_ok()
}

/// Creates a named pipe with the command `mkfifo` and checks that it succeeded. Nothing
/// ever opens the pipe.
pub fn pipe(path: &str) {
    // `mkfifo` ends at once; `status` runs it to its end and collects it.
    let status = match Command::new("mkfifo")
        .arg(path)
        .stdin(Stdio::null())
        .status()
    {
        Ok(status) => status,
        Err(error) => panic!("cannot run mkfifo: {error}"),
    };
    assert!(status.success(), "mkfifo {path} ended with {status}");
}

/// The timestamp that the text names.
pub fn ts(text: &str) -> Timestamp {
    match text.parse::<Timestamp>() {
        Ok(timestamp) => timestamp,
        Err(error) => panic!("{text:?} is not a timestamp: {error}"),
    }
}

/// `2026-12-10T03:00:00Z`.
pub fn t0() -> Timestamp {
    ts("2026-12-10T03:00:00Z")
}

/// `2026-12-10T03:00:00Z` plus this many seconds.
fn t0_plus_secs(secs: u64) -> Timestamp {
    t0().checked_add(Duration::from_secs(secs)).unwrap()
}

/// The run of the workflow `portal-export` in this space that starts this many minutes
/// after `2026-12-10T03:00:00Z`, with the suffix `0000`.
pub fn run_in(space: &str, minutes: u64) -> RunRef {
    RunRef {
        space: space.parse().unwrap(),
        workflow: "portal-export".parse().unwrap(),
        run_id: RunId::new(t0_plus_secs(60 * minutes), 0),
    }
}

/// `RUN` of the test cases: the run `2026-12-10T03-00-00Z_0000` of the workflow
/// `portal-export` in the space `team`.
pub fn run() -> RunRef {
    run_in("team", 0)
}

/// The key of the step with this id.
pub fn step_named(id: &str) -> StepKey {
    StepKey::Step(StepId::new(id).unwrap())
}

/// `STEP` of the test cases: the step `fetch`.
pub fn step() -> StepKey {
    step_named("fetch")
}

/// `HOOK` of the test cases: the first command of the hook `on_failure`.
pub fn hook() -> StepKey {
    StepKey::Entry {
        list: CommandList::OnFailure,
        index: 0,
    }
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

/// The bytes of `to_json()` of a document that this build writes.
pub fn json<T: StateFile + Debug>(document: &T) -> Vec<u8> {
    match document.to_json() {
        Ok(bytes) => bytes,
        Err(error) => panic!("{document:?} was not written: {error}"),
    }
}

/// `made(r)` of the test cases: the run is made through the store value, which is kept for
/// every later write of the run.
pub fn made(store: &FileStore, r: &RunRef) {
    let new = NewRun {
        state: state(r, RunStatus::Queued),
        context: context(r),
        workflow: YAML.to_vec(),
        steps: Vec::new(),
    };
    if let Err(error) = ready(store.create_run(&new)) {
        panic!("the run {r:?} was not created: {error:?}");
    }
    if let Err(error) = ready(store.write_run_state(&state(r, RunStatus::Running))) {
        panic!("the state running of the run {r:?} was not written: {error:?}");
    }
}

/// `att(n, ended)` of the test cases.
pub fn att(n: u32, ended: bool) -> Attempt {
    let started_at = t0_plus_secs(60 * u64::from(n));
    Attempt {
        number: n,
        started_at,
        ended_at: ended.then(|| started_at.checked_add(Duration::from_secs(30)).unwrap()),
        exit_code: ended.then_some(0),
        signal: None,
        reason: None,
        detail: None,
        process: None,
        log_stop: None,
    }
}

/// The step state that `steps(r, key, [attempts])` writes.
pub fn step_state(r: &RunRef, key: &StepKey, attempts: &[Attempt]) -> StepState {
    let status = match attempts.last() {
        None => StepStatus::Waiting,
        Some(last) if last.ended_at.is_none() => StepStatus::Running,
        Some(_) => StepStatus::Success,
    };
    StepState {
        format: StepState::FORMAT,
        run_id: r.run_id.clone(),
        step: key.clone(),
        status,
        not_run: None,
        reused_from: None,
        retry_at: None,
        invocation: None,
        attempts: attempts.to_vec(),
    }
}

/// Writes a step state with `write_step_state` of the store value that made the run.
pub fn write_step(store: &FileStore, r: &RunRef, state: &StepState) {
    if let Err(error) = ready(store.write_step_state(r, state)) {
        panic!("the step state {state:?} was not written: {error:?}");
    }
}

/// `steps(r, key, [attempts])` of the test cases.
pub fn steps(store: &FileStore, r: &RunRef, key: &StepKey, attempts: &[Attempt]) {
    write_step(store, r, &step_state(r, key, attempts));
}

/// A scene of the test cases: `TMP`, and the store value that made `RUN` and writes its
/// documents.
pub struct Scene {
    pub tmp: Tmp,
    pub store: FileStore,
    /// Whether `read` compares the trees: not for the files of 64 MiB and more.
    compare: bool,
}

impl Scene {
    /// `scene([attempts])` of the test cases: `made(RUN)` and then
    /// `steps(RUN, STEP, [attempts])`, in a new `TMP`.
    pub fn new(attempts: &[Attempt]) -> Scene {
        let tmp = Tmp::new();
        let store = tmp.store();
        made(&store, &run());
        steps(&store, &run(), &step(), attempts);
        Scene {
            tmp,
            store,
            compare: true,
        }
    }

    /// `one(bytes)` when `ended` is false and `one_ended(bytes)` when it is true.
    pub fn of(ended: bool, bytes: &[u8]) -> Scene {
        let scene = Scene::new(&[att(1, ended)]);
        scene.put(1, bytes);
        scene
    }

    /// `one(bytes)` of the test cases.
    pub fn one(bytes: &[u8]) -> Scene {
        Scene::of(false, bytes)
    }

    /// `one_ended(bytes)` of the test cases.
    pub fn one_ended(bytes: &[u8]) -> Scene {
        Scene::of(true, bytes)
    }

    /// The state of case 4: three attempts, of which the first two have ended, with the
    /// logs `E1`, `E3` and `E2`.
    pub fn three() -> Scene {
        let scene = Scene::new(&[att(1, true), att(2, true), att(3, false)]);
        scene.put(1, &file_e1());
        scene.put(2, &file_e3());
        scene.put(3, &file_e2());
        scene
    }

    /// `one(BIG)` of the test cases. The file is written once, through a buffered writer.
    pub fn one_big() -> Scene {
        let mut scene = Scene::new(&[att(1, false)]);
        scene.compare = false;
        write_big(&scene.log(1));
        scene
    }

    /// `one(ZEROS(k))` of the test cases.
    pub fn one_zeros(k: u64) -> Scene {
        let mut scene = Scene::new(&[att(1, false)]);
        scene.compare = false;
        write_zeros(&scene.log(1), k);
        scene
    }

    /// `steps(RUN, STEP, [attempts])` of the test cases, with the store value of the scene.
    pub fn steps(&self, attempts: &[Attempt]) {
        steps(&self.store, &run(), &step(), attempts);
    }

    /// `LOG(n)` of the test cases.
    pub fn log(&self, n: u32) -> String {
        self.tmp.log_of(&run(), &step(), n)
    }

    /// The step folder of `STEP` of `RUN`.
    pub fn step_dir(&self) -> String {
        self.tmp.step_dir_of(&run(), &step())
    }

    /// `STATE` of the test cases.
    pub fn state_path(&self) -> String {
        self.tmp.state_of(&run(), &step())
    }

    /// `put(n, bytes)` of the test cases.
    pub fn put(&self, n: u32, bytes: &[u8]) {
        write(&self.log(n), bytes);
    }

    /// `append(n, bytes)` of the test cases.
    pub fn append(&self, n: u32, bytes: &[u8]) {
        let path = self.log(n);
        let mut file = match OpenOptions::new().append(true).open(&path) {
            Ok(file) => file,
            Err(error) => panic!("cannot open the file {path} for appending: {error}"),
        };
        if let Err(error) = file.write_all(bytes) {
            panic!("cannot append to the file {path}: {error}");
        }
    }

    /// `replace(n, bytes)` of the test cases: the bytes are written to `LOG(n)` followed by
    /// `.new`, and that file gets the name of the log by one rename.
    pub fn replace(&self, n: u32, bytes: &[u8]) {
        let path = self.log(n);
        let new = format!("{path}.new");
        write(&new, bytes);
        rename(&new, &path);
    }

    /// `read(request)` of the test cases.
    pub fn read(&self, request: &RunLogRequest) -> Result<LogRead, ReadLogError> {
        if self.compare {
            self.tmp.read(request)
        } else {
            self.tmp.read_large(request)
        }
    }

    /// `got(request)` of the test cases: `read` that must be `Ok`.
    pub fn got(&self, request: &RunLogRequest) -> LogRead {
        match self.read(request) {
            Ok(read) => read,
            Err(error) => panic!("the read of {} failed: {error:?}", describe(request)),
        }
    }

    /// `refused(request)` of the test cases: `read` that must be `Err`.
    pub fn refused(&self, request: &RunLogRequest) -> ReadLogError {
        match self.read(request) {
            Ok(read) => panic!("the read of {} gave {}", describe(request), brief(&read)),
            Err(error) => error,
        }
    }

    /// `got(request)`, and the result is the expected one.
    #[track_caller]
    pub fn expect(&self, label: &str, request: &RunLogRequest, want: &LogRead) {
        let got = self.got(request);
        assert_read(&format!("{label}, {}", describe(request)), &got, want);
    }

    /// `refused(request)`, and the error says the expected.
    #[track_caller]
    pub fn expect_refused(&self, label: &str, request: &RunLogRequest, want: &Said) {
        let error = self.refused(request);
        assert_eq!(&said(&error), want, "{label}, {}", describe(request));
    }
}

/// `req(r, key)` of the test cases: the request for this run and command with every other
/// member `None`.
pub fn req_of(r: &RunRef, key: &StepKey) -> RunLogRequest {
    RunLogRequest {
        space: r.space.clone(),
        workflow: r.workflow.clone(),
        run_id: r.run_id.clone(),
        step: key.clone(),
        attempt: None,
        after: None,
        search: None,
        limit: None,
        max_bytes: None,
    }
}

/// `req()` of the test cases.
pub fn req() -> RunLogRequest {
    req_of(&run(), &step())
}

/// `.attempt(n)`, `.after(p)`, `.search(text)`, `.limit(n)` and `.max_bytes(n)` of the test
/// cases.
pub trait RequestExt {
    /// The request with `attempt` set.
    fn attempt(self, n: u32) -> RunLogRequest;
    /// The request with `after` set.
    fn after(self, position: u64) -> RunLogRequest;
    /// The request with `search` set.
    fn search(self, text: &str) -> RunLogRequest;
    /// The request with `limit` set.
    fn limit(self, n: u32) -> RunLogRequest;
    /// The request with `max_bytes` set.
    fn max_bytes(self, n: u32) -> RunLogRequest;
}

impl RequestExt for RunLogRequest {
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

/// A text of at most 40 characters for a message: a longer one is cut, with its length.
fn short(text: &str) -> String {
    if text.chars().count() <= 40 {
        format!("{text:?}")
    } else {
        let start: String = text.chars().take(24).collect();
        format!("{start:?}… ({} bytes)", text.len())
    }
}

/// A request in a few words, for a message. A long search text is cut.
pub fn describe(request: &RunLogRequest) -> String {
    let mut text = format!(
        "the request for {}/{}/{} {}",
        request.space, request.workflow, request.run_id, request.step
    );
    if let Some(attempt) = request.attempt {
        let _ = write!(text, " attempt {attempt}");
    }
    if let Some(after) = request.after {
        let _ = write!(text, " after {after}");
    }
    if let Some(search) = &request.search {
        let _ = write!(text, " search {}", short(search));
    }
    if let Some(limit) = request.limit {
        let _ = write!(text, " limit {limit}");
    }
    if let Some(max_bytes) = request.max_bytes {
        let _ = write!(text, " max_bytes {max_bytes}");
    }
    text
}

/// One entry of an expected answer with its position.
pub fn item(entry: LogEntry, position: u64) -> LogItem {
    LogItem {
        position: LogPosition::new(position),
        entry,
    }
}

/// The entries of an expected answer, written as in the test cases: `entries![e1@0, e2@45]`.
/// A name is a function without arguments that gives the entry.
macro_rules! entries {
    ($($name:ident @ $position:literal),* $(,)?) => {
        vec![$($crate::support::item($name(), $position)),*]
    };
}
pub(crate) use entries;

/// An expected result of the test cases, `[entries] next N`: `more` is false, the read is
/// clean, the attempt is 1 and it has not ended.
pub fn want(entries: Vec<LogItem>, next: u64) -> LogRead {
    LogRead {
        answer: RunLogResponse {
            attempt: 1,
            entries,
            next: LogPosition::new(next),
            more: false,
            ended: false,
        },
        cut: false,
        damaged: DamagedLines::default(),
    }
}

/// What an expected result says beyond its entries and `next`.
pub trait Expected {
    /// The word `more` of the test cases: `answer.more` is true.
    fn more(self) -> LogRead;
    /// `cut` is true.
    fn cut(self) -> LogRead;
    /// `damaged (c, p)` of the test cases.
    fn damaged(self, count: u32, first: u64) -> LogRead;
    /// `answer.attempt` is this number.
    fn attempt(self, n: u32) -> LogRead;
    /// `answer.ended` is this.
    fn ended(self, ended: bool) -> LogRead;
}

impl Expected for LogRead {
    fn more(mut self) -> LogRead {
        self.answer.more = true;
        self
    }

    fn cut(mut self) -> LogRead {
        self.cut = true;
        self
    }

    fn damaged(mut self, count: u32, first: u64) -> LogRead {
        self.damaged = DamagedLines {
            count,
            first: Some(LogPosition::new(first)),
        };
        self
    }

    fn attempt(mut self, n: u32) -> LogRead {
        self.answer.attempt = n;
        self
    }

    fn ended(mut self, ended: bool) -> LogRead {
        self.answer.ended = ended;
        self
    }
}

/// One entry in a few words: its position, what it is and the start of its text.
fn brief_item(item: &LogItem) -> String {
    match &item.entry {
        LogEntry::Line(line) => {
            let plus = if line.continued { "+" } else { "" };
            format!(
                "{}@{} {}{plus} {}",
                line.at,
                item.position,
                line.stream,
                short(&line.text)
            )
        }
        LogEntry::Gap(gap) => format!(
            "{}@{} gap bytes={} lines={}",
            gap.at, item.position, gap.bytes, gap.lines
        ),
    }
}

/// A result in a few lines, for a message: of a long answer the first and the last entries.
pub fn brief(read: &LogRead) -> String {
    let entries = &read.answer.entries;
    let mut text = format!("{} entries [", entries.len());
    for (index, item) in entries.iter().enumerate() {
        if entries.len() > 8 && (3..entries.len() - 3).contains(&index) {
            if index == 3 {
                text.push_str("\n    …");
            }
            continue;
        }
        let _ = write!(text, "\n    {}", brief_item(item));
    }
    let _ = write!(
        text,
        "\n  ] next {} more {} cut {} damaged {:?} attempt {} ended {}",
        read.answer.next,
        read.answer.more,
        read.cut,
        read.damaged,
        read.answer.attempt,
        read.answer.ended
    );
    text
}

/// The two results are equal in every member. The message of a failure names the case and
/// shows both in a few lines, and the first entry in which they differ.
#[track_caller]
pub fn assert_read(label: &str, got: &LogRead, want: &LogRead) {
    if got == want {
        return;
    }
    let differ = got
        .answer
        .entries
        .iter()
        .zip(&want.answer.entries)
        .position(|(got, want)| got != want);
    let first = match differ {
        Some(index) => format!(
            "\nthe entries with the index {index} differ:\n   got {}\n  want {}",
            brief_item(&got.answer.entries[index]),
            brief_item(&want.answer.entries[index])
        ),
        None => String::new(),
    };
    panic!(
        "{label}:\n   got {}\n  want {}{first}",
        brief(got),
        brief(want)
    );
}

/// What an error of the step state says, in a form that can be compared. The cause that the
/// reader of a document or the operating system names is never compared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StateSaid {
    /// `Document`, with the name of the variant of `ReadError` and the kind of the document.
    Document {
        path: String,
        reason: &'static str,
        kind: &'static str,
    },
    Misplaced {
        path: String,
        kind: &'static str,
    },
    CopyMissing(String),
    CopyHash(String),
    /// `Storage`, with the name of the variant of `StorageError` and its path.
    Storage(&'static str, String),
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

/// What an error of the step state says.
pub fn state_said(error: &ReadStateError) -> StateSaid {
    match error {
        ReadStateError::Document { path, source } => {
            let (reason, kind) = match source {
                ReadError::Invalid { kind, .. } => ("Invalid", *kind),
                ReadError::Unsupported { kind, .. } => ("Unsupported", *kind),
            };
            StateSaid::Document {
                path: path.clone(),
                reason,
                kind,
            }
        }
        ReadStateError::Misplaced { path, kind } => StateSaid::Misplaced {
            path: path.clone(),
            kind,
        },
        ReadStateError::CopyMissing { path } => StateSaid::CopyMissing(path.clone()),
        ReadStateError::CopyHash { path, .. } => StateSaid::CopyHash(path.clone()),
        ReadStateError::Storage(error) => {
            let (variant, path) = storage(error);
            StateSaid::Storage(variant, path)
        }
    }
}

/// What an error of `read_log` says, in a form that can be compared: the variant and its
/// members, without the cause that the operating system or the runtime names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Said {
    NoStepState {
        path: String,
    },
    NoAttempt {
        run: RunRef,
        step: StepKey,
        attempt: Option<u32>,
    },
    NoLog {
        path: String,
    },
    NotAPosition {
        path: String,
        after: u64,
    },
    NotAFile {
        path: String,
    },
    NotALog {
        path: String,
    },
    Unsupported {
        path: String,
        source: FormatVersionError,
    },
    NoNote {
        path: String,
        at: u64,
    },
    NoLineEnd {
        path: String,
    },
    State(StateSaid),
    Worker,
    /// `Storage`, with the name of the variant of `StorageError` and its path.
    Storage(&'static str, String),
}

/// What an error says. Every variant is named: one more or one less does not compile.
pub fn said(error: &ReadLogError) -> Said {
    match error {
        ReadLogError::NoStepState { path } => Said::NoStepState { path: path.clone() },
        ReadLogError::NoAttempt { run, step, attempt } => Said::NoAttempt {
            run: run.clone(),
            step: step.clone(),
            attempt: *attempt,
        },
        ReadLogError::NoLog { path } => Said::NoLog { path: path.clone() },
        ReadLogError::NotAPosition { path, after } => Said::NotAPosition {
            path: path.clone(),
            after: after.get(),
        },
        ReadLogError::NotAFile { path } => Said::NotAFile { path: path.clone() },
        ReadLogError::NotALog { path } => Said::NotALog { path: path.clone() },
        ReadLogError::Unsupported { path, source } => Said::Unsupported {
            path: path.clone(),
            source: source.clone(),
        },
        ReadLogError::NoNote { path, at } => Said::NoNote {
            path: path.clone(),
            at: at.get(),
        },
        ReadLogError::NoLineEnd { path } => Said::NoLineEnd { path: path.clone() },
        ReadLogError::State(error) => Said::State(state_said(error)),
        ReadLogError::Worker { .. } => Said::Worker,
        ReadLogError::Storage(error) => {
            let (variant, path) = storage(error);
            Said::Storage(variant, path)
        }
    }
}

/// `NoAttempt { run: RUN, step: STEP, attempt }`.
pub fn no_attempt(attempt: Option<u32>) -> Said {
    Said::NoAttempt {
        run: run(),
        step: step(),
        attempt,
    }
}

/// `NotAPosition { path, after }`.
pub fn not_a_position(path: String, after: u64) -> Said {
    Said::NotAPosition { path, after }
}

/// The result of a call in a form that can be compared: the `LogRead`, or what the error
/// says.
pub fn outcome(result: Result<LogRead, ReadLogError>) -> Result<LogRead, Said> {
    result.map_err(|error| said(&error))
}

/// `line(at, stream, continued, text)` of the test cases.
pub fn line(at: &str, stream: LogStream, continued: bool, text: &str) -> LogEntry {
    LogEntry::Line(LogLine {
        at: ts(at),
        stream,
        continued,
        text: text.to_owned(),
    })
}

/// `gap(at, bytes, lines)` of the test cases.
pub fn gap(at: &str, bytes: u64, lines: u64) -> LogEntry {
    LogEntry::Gap(LogGap {
        at: ts(at),
        bytes,
        lines,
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
pub fn log(gap_at: Option<u64>, entries: &[LogEntry]) -> Vec<u8> {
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

/// The parts joined to one run of bytes.
pub fn joined(parts: &[&[u8]]) -> Vec<u8> {
    parts.concat()
}

// The entries e1 to e7 and the notes g3 and g4 of section 7 of the 015 specification.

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

pub fn e7() -> LogEntry {
    line("2026-12-10T03:00:06.000Z", LogStream::Out, false, "bye")
}

pub fn g3() -> LogEntry {
    gap("2026-12-10T03:00:05.100Z", 86, 2)
}

pub fn g4() -> LogEntry {
    gap("2026-12-10T03:00:06.100Z", 131, 3)
}

/// The bytes of a file of the test cases, which has this many bytes.
fn sized(name: &str, bytes: Vec<u8>, len: usize) -> Vec<u8> {
    assert_eq!(bytes.len(), len, "the file {name} of the test cases");
    bytes
}

/// `E1`: 142 bytes, the end of the log is 131.
pub fn file_e1() -> Vec<u8> {
    sized("E1", log(None, &[e1(), e2(), e3()]), 142)
}

/// `E2`: 225 bytes, the end of the log is 214.
pub fn file_e2() -> Vec<u8> {
    sized("E2", log(None, &[e1(), e2(), e3(), e4(), e5()]), 225)
}

/// `E3`: 222 bytes, the end of the log is 244.
pub fn file_e3() -> Vec<u8> {
    sized("E3", log(Some(45), &[e1(), g3(), e4(), e5(), e6()]), 222)
}

/// `E4`: 211 bytes, the end of the log is 277.
pub fn file_e4() -> Vec<u8> {
    sized("E4", log(Some(45), &[e1(), g4(), e5(), e6(), e7()]), 211)
}

/// `FRAG`: `E1` followed by 34 bytes of an entry that is being written.
pub fn file_frag() -> Vec<u8> {
    let fragment: &[u8] = b"2026-12-10T03:00:04.000Z out fetch";
    assert_eq!(fragment.len(), 34);
    joined(&[&file_e1(), fragment])
}

/// `n0` of case 25: the note of `G0`.
pub fn n0() -> LogEntry {
    gap("2026-12-10T03:00:05.100Z", 45, 1)
}

/// `G0`: the note at the position 0, e2 at 45, e3 at 97; the end is 131.
pub fn file_g0() -> Vec<u8> {
    log(Some(0), &[n0(), e2(), e3()])
}

/// `D1`: 114 bytes. e1 at 0, the damaged line at 45, e4 at 58; the end is 103.
pub fn file_d1() -> Vec<u8> {
    sized(
        "D1",
        joined(&[HEAD, &line_of(&e1()), b"garbage line\n", &line_of(&e4())]),
        114,
    )
}

/// `cr` of the test cases: a line whose text ends with a carriage return.
pub fn cr() -> LogEntry {
    line("2026-12-10T03:00:03.600Z", LogStream::Out, false, "tail\r")
}

/// `D2`: 208 bytes. e1 at 0, a line that is not UTF-8 at 45, a line of no bytes at 82, a
/// note that is not at the place of one at 83, `cr` at 128, e3 at 163; the end is 197.
pub fn file_d2() -> Vec<u8> {
    sized(
        "D2",
        joined(&[
            HEAD,
            &line_of(&e1()),
            b"2026-12-10T03:00:03.000Z out \xFF\xFE page\n",
            b"\n",
            b"2026-12-10T03:00:03.500Z gap bytes=5 lines=1\n",
            b"2026-12-10T03:00:03.600Z out tail\r\n",
            &line_of(&e3()),
        ]),
        208,
    )
}

/// `long` of the test cases: a line with the longest text that an entry holds, 16 384
/// times `x`.
pub fn long() -> LogEntry {
    line(
        "2026-12-10T03:00:03.000Z",
        LogStream::Out,
        false,
        &"x".repeat(16_384),
    )
}

/// `D3`: 32 919 bytes. e1 at 0, `long` at 45, a line that is one byte too long at 16 459,
/// e3 at 32 874; the end is 32 908.
pub fn file_d3() -> Vec<u8> {
    let too_long = format!("2026-12-10T03:00:03.100Z out {}\n", "y".repeat(16_385));
    assert_eq!(too_long.len(), 16_415);
    sized(
        "D3",
        joined(&[
            HEAD,
            &line_of(&e1()),
            &line_of(&long()),
            too_long.as_bytes(),
            &line_of(&e3()),
        ]),
        32_919,
    )
}

/// `m(n)` of the test cases: a line of 35 bytes.
pub fn m(n: u64) -> LogEntry {
    line(
        "2026-12-10T03:00:00.000Z",
        LogStream::Out,
        false,
        &format!("n{n:04}"),
    )
}

/// The entries `m(first)` to `m(last)` with their positions, 35 times the number.
pub fn m_items(first: u64, last: u64) -> Vec<LogItem> {
    (first..=last).map(|n| item(m(n), 35 * n)).collect()
}

/// `MANY`: 1 500 lines of 35 bytes; the end is 52 500.
pub fn file_many() -> Vec<u8> {
    let entries: Vec<LogEntry> = (0..1500).map(m).collect();
    sized("MANY", log(None, &entries), 11 + 52_500)
}

/// `w` of the test cases: a line of 16 414 bytes.
pub fn w() -> LogEntry {
    line(
        "2026-12-10T03:00:00.000Z",
        LogStream::Err,
        false,
        &"w".repeat(16_384),
    )
}

/// The lines of `WIDE` from the one with the index `first` to the one with the index `last`,
/// with their positions, 16 414 times the index.
pub fn w_items(first: u64, last: u64) -> Vec<LogItem> {
    (first..=last).map(|n| item(w(), 16_414 * n)).collect()
}

/// `WIDE`: 20 lines of 16 414 bytes; the end is 328 280.
pub fn file_wide() -> Vec<u8> {
    let entries = vec![w(); 20];
    sized("WIDE", log(None, &entries), 11 + 328_280)
}

/// The text of `b(n)`: `row `, the number in five digits, a space and 960 times `a`.
fn b_text(n: u64) -> String {
    format!("row {n:05} {}", "a".repeat(960))
}

/// `b(n)` of the test cases: a line of 1 000 bytes.
pub fn b(n: u64) -> LogEntry {
    line(
        "2026-12-10T03:00:00.000Z",
        LogStream::Out,
        false,
        &b_text(n),
    )
}

/// The entries `b(first)` to `b(last)` with their positions, 1 000 times the number.
pub fn b_items(first: u64, last: u64) -> Vec<LogItem> {
    (first..=last).map(|n| item(b(n), 1_000 * n)).collect()
}

/// Writes `BIG` to the path, through a buffered writer: 72 000 lines of 1 000 bytes, 72 000 011
/// bytes; the end of the log is 72 000 000.
fn write_big(path: &str) {
    let file = match File::create(path) {
        Ok(file) => file,
        Err(error) => panic!("cannot create the file {path}: {error}"),
    };
    let mut writer = BufWriter::with_capacity(1 << 20, file);
    let mut written = HEAD.len();
    writer.write_all(HEAD).unwrap();
    for n in 0..BIG_LINES {
        let line = line_of(&b(n));
        assert_eq!(line.len(), 1_000);
        written += line.len();
        writer.write_all(&line).unwrap();
    }
    writer.flush().unwrap();
    assert_eq!(written, 72_000_011);
    assert_eq!(fs::metadata(path).unwrap().len(), 72_000_011);
}

/// Writes `ZEROS(k)` to the path: `HEAD` in a file that is then made `11 + 67 108 864 + k`
/// bytes long with `File::set_len`, so that everything after the header is the byte 0.
fn write_zeros(path: &str, k: u64) {
    let mut file = match File::create(path) {
        Ok(file) => file,
        Err(error) => panic!("cannot create the file {path}: {error}"),
    };
    file.write_all(HEAD).unwrap();
    file.set_len(11 + SCAN + k).unwrap();
    drop(file);
    assert_eq!(fs::metadata(path).unwrap().len(), 11 + SCAN + k);
}

/// The five entries of `E2` with their positions: the entries of case 2.
pub fn e2_items() -> Vec<LogItem> {
    entries![e1@0, e2@45, e3@97, e4@131, e5@176]
}

/// The three entries of `E1` with their positions.
pub fn e1_items() -> Vec<LogItem> {
    entries![e1@0, e2@45, e3@97]
}

/// The five entries of `E3` with their positions.
pub fn e3_items() -> Vec<LogItem> {
    entries![e1@0, g3@45, e4@131, e5@176, e6@214]
}

/// The result of case 2: the five entries of `E2`, `next` 214, the attempt 1, not ended,
/// clean.
pub fn case_2() -> LogRead {
    want(e2_items(), 214)
}
