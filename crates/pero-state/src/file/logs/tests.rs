//! Unit tests of the step logs: what cannot be staged or counted from outside the crate.
//! They use the failure switch of the file operations, its count of calls and the action
//! that runs before one operation, which belong to one store value, and they call the
//! private reading function with a bound of the scan of their own.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::future::Future;
use std::io::Write as _;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use pero_contracts::state::{
    Actor, Attempt, RunContext, RunState, RunStatus, StateFile, StepKey, StepState, StepStatus,
    Trigger,
};
use pero_contracts::step_log::{LogLine, LogStream};
use pero_contracts::{ContentHash, Duration, Interval, RunId, StepId, Timestamp};
use tempfile::TempDir;

use crate::error::{ReadStateError, StorageError};
use crate::store::{NewRun, RunStore};

use super::super::io::Fault;
use super::*;

const YAML: &[u8] =
    b"format: 1\nname: portal-export\nsteps:\n  - id: fetch\n    run: echo hi\n    timeout: 1m\n";

/// `HEAD`: the header of a log without a note.
const HEAD: &[u8] = b"pero-log 1\n";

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

fn ts(text: &str) -> Timestamp {
    text.parse().unwrap()
}

/// `RUN`.
fn run() -> RunRef {
    RunRef {
        space: "team".parse().unwrap(),
        workflow: "portal-export".parse().unwrap(),
        run_id: RunId::new(ts("2026-12-10T03:00:00Z"), 0),
    }
}

/// `STEP`.
fn step() -> StepKey {
    StepKey::Step(StepId::new("fetch").unwrap())
}

fn state(r: &RunRef, status: RunStatus) -> RunState {
    RunState {
        format: RunState::FORMAT,
        run_id: r.run_id.clone(),
        space: r.space.clone(),
        workflow: r.workflow.clone(),
        status,
        started_at: r.run_id.start(),
        ended_at: None,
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
        interval: Interval::new(ts("2026-12-09T03:00:00Z"), ts("2026-12-10T03:00:00Z")).unwrap(),
        run_attempt: 1,
        params: BTreeMap::new(),
        overridden: BTreeSet::new(),
        vars: BTreeMap::new(),
        source_root: None,
    }
}

/// `att(n, ended)`.
fn att(n: u32, ended: bool) -> Attempt {
    let started_at = ts("2026-12-10T03:00:00Z")
        .checked_add(Duration::from_secs(60 * u64::from(n)))
        .unwrap();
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

fn step_state(attempts: &[Attempt]) -> StepState {
    let status = match attempts.last() {
        None => StepStatus::Waiting,
        Some(last) if last.ended_at.is_none() => StepStatus::Running,
        Some(_) => StepStatus::Success,
    };
    StepState {
        format: StepState::FORMAT,
        run_id: run().run_id,
        step: step(),
        status,
        not_run: None,
        reused_from: None,
        retry_at: None,
        invocation: None,
        attempts: attempts.to_vec(),
    }
}

/// A scene: a temporary folder with the data root `data` in it, the run `RUN` and the step
/// state of `STEP`.
struct Scene {
    _guard: TempDir,
    root: String,
}

impl Scene {
    /// `scene([attempts])`.
    fn new(attempts: &[Attempt]) -> Scene {
        let guard = tempfile::tempdir().unwrap();
        let path = guard.path().canonicalize().unwrap();
        let scene = Scene {
            root: format!("{}/data", path.to_str().unwrap()),
            _guard: guard,
        };
        let store = scene.store();
        let new = NewRun {
            state: state(&run(), RunStatus::Queued),
            context: context(&run()),
            workflow: YAML.to_vec(),
            steps: Vec::new(),
        };
        ready(store.create_run(&new)).unwrap();
        ready(store.write_run_state(&state(&run(), RunStatus::Running))).unwrap();
        ready(store.write_step_state(&run(), &step_state(attempts))).unwrap();
        scene
    }

    /// `one(bytes)`.
    fn one(bytes: &[u8]) -> Scene {
        let scene = Scene::new(&[att(1, false)]);
        fs::write(scene.log(), bytes).unwrap();
        scene
    }

    fn store(&self) -> FileStore {
        FileStore::new(self.root.as_str()).unwrap()
    }

    /// `LOG(1)`.
    fn log(&self) -> String {
        self.store().attempt_files(&run(), &step(), 1).log_file
    }

    /// The path of a file with this name in the step folder.
    fn beside(&self, name: &str) -> String {
        format!("{}/{name}", self.store().step_files(&run(), &step()).dir)
    }

    /// `STATE`.
    fn state_path(&self) -> String {
        self.beside("state.json")
    }

    /// One call outside a runtime on a new store value.
    fn read(&self, request: &RunLogRequest) -> Result<LogRead, ReadLogError> {
        ready(self.store().read_log(request))
    }

    /// One call outside a runtime on a new store value without a fault, and the number of
    /// file operations it made.
    fn counted(&self, request: &RunLogRequest) -> (Result<LogRead, ReadLogError>, usize) {
        let store = self.store();
        store.io.set_fault(None);
        let result = ready(store.read_log(request));
        (result, store.io.calls())
    }

    /// One call outside a runtime on a new store value whose n-th operation fails.
    fn failing(&self, request: &RunLogRequest, n: usize) -> ReadLogError {
        let store = self.store();
        store.io.set_fault(Some(Fault::At(n)));
        match ready(store.read_log(request)) {
            Err(error) => error,
            Ok(read) => panic!("the operation {n} failed and the call gave {read:?}"),
        }
    }

    /// One call outside a runtime on a new store value, with the action directly before
    /// its n-th operation.
    fn acting(
        &self,
        request: &RunLogRequest,
        n: usize,
        action: impl FnOnce() + 'static,
    ) -> Result<LogRead, ReadLogError> {
        let store = self.store();
        store.io.before(n, action);
        let result = ready(store.read_log(request));
        assert!(store.io.calls() >= n, "the operation {n} was never made");
        result
    }
}

/// `req()`.
fn req() -> RunLogRequest {
    RunLogRequest {
        space: run().space,
        workflow: run().workflow,
        run_id: run().run_id,
        step: step(),
        attempt: None,
        after: None,
        search: None,
        limit: None,
        max_bytes: None,
    }
}

/// The builders of a request.
trait Asking {
    fn attempt(self, n: u32) -> Self;
    fn after(self, position: u64) -> Self;
    fn search(self, text: &str) -> Self;
    fn limit(self, n: u32) -> Self;
    fn max_bytes(self, n: u32) -> Self;
}

impl Asking for RunLogRequest {
    fn attempt(mut self, n: u32) -> Self {
        self.attempt = Some(n);
        self
    }

    fn after(mut self, position: u64) -> Self {
        self.after = Some(LogPosition::new(position));
        self
    }

    fn search(mut self, text: &str) -> Self {
        self.search = Some(text.to_owned());
        self
    }

    fn limit(mut self, n: u32) -> Self {
        self.limit = NonZeroU32::new(n);
        self
    }

    fn max_bytes(mut self, n: u32) -> Self {
        self.max_bytes = NonZeroU32::new(n);
        self
    }
}

/// What the store tells the work on the log file of this request, for the attempt 1 that
/// has not ended.
fn ask(request: &RunLogRequest) -> Ask {
    Ask {
        attempt: 1,
        ended: false,
        after: request.after,
        search: Search::of(request.search.as_deref()),
        limit: request.limit,
        max_bytes: request.max_bytes,
    }
}

/// A file with these bytes in a temporary folder of its own.
struct Lone {
    _guard: TempDir,
    path: String,
}

impl Lone {
    fn new(bytes: &[u8]) -> Lone {
        let guard = tempfile::tempdir().unwrap();
        let path = format!("{}/attempt-1.log", guard.path().to_str().unwrap());
        fs::write(&path, bytes).unwrap();
        Lone {
            _guard: guard,
            path,
        }
    }

    /// The private reading function with a scan of `scan` bytes.
    fn scan(&self, request: &RunLogRequest, scan: u64) -> Result<LogRead, ReadLogError> {
        read(&Io::default(), &self.path, &ask(request), scan)
    }
}

fn line(at: &str, stream: LogStream, continued: bool, text: &str) -> LogEntry {
    LogEntry::Line(LogLine {
        at: ts(at),
        stream,
        continued,
        text: text.to_owned(),
    })
}

fn gap(at: &str, bytes: u64, lines: u64) -> LogEntry {
    LogEntry::Gap(LogGap {
        at: ts(at),
        bytes,
        lines,
    })
}

/// The line of an entry in a log file, with its line feed.
fn line_of(entry: &LogEntry) -> Vec<u8> {
    let mut out = Vec::new();
    entry.encode(&mut out).unwrap();
    out
}

/// `log(gap_at, [entries])`.
fn log(gap_at: Option<u64>, entries: &[LogEntry]) -> Vec<u8> {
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

// The entries and the files of section 7 of the 015 specification.

fn e1() -> LogEntry {
    let text = "fetching page 1";
    line("2026-12-10T03:00:02.500Z", LogStream::Out, false, text)
}

fn e2() -> LogEntry {
    let text = "warning: slow response";
    line("2026-12-10T03:00:02.731Z", LogStream::Err, false, text)
}

fn e3() -> LogEntry {
    line("2026-12-10T03:00:03.004Z", LogStream::Out, false, "done")
}

fn e4() -> LogEntry {
    let text = "fetching page 2";
    line("2026-12-10T03:00:04.000Z", LogStream::Out, false, text)
}

fn e5() -> LogEntry {
    line("2026-12-10T03:00:04.250Z", LogStream::Out, true, " (retry)")
}

fn e6() -> LogEntry {
    line("2026-12-10T03:00:05.000Z", LogStream::Err, false, "")
}

fn g3() -> LogEntry {
    gap("2026-12-10T03:00:05.100Z", 86, 2)
}

fn file_e1() -> Vec<u8> {
    let bytes = log(None, &[e1(), e2(), e3()]);
    assert_eq!(bytes.len(), 142);
    bytes
}

fn file_e2() -> Vec<u8> {
    let bytes = log(None, &[e1(), e2(), e3(), e4(), e5()]);
    assert_eq!(bytes.len(), 225);
    bytes
}

fn file_e3() -> Vec<u8> {
    let bytes = log(Some(45), &[e1(), g3(), e4(), e5(), e6()]);
    assert_eq!(bytes.len(), 222);
    bytes
}

/// `t(n)` of `TALL`: a line of 100 bytes.
fn t(n: u64) -> LogEntry {
    let text = format!("row {n:05} {}", "a".repeat(60));
    line("2026-12-10T03:00:00.000Z", LogStream::Out, false, &text)
}

/// `TALL`: 100 000 lines of 100 bytes.
fn file_tall() -> Vec<u8> {
    let mut bytes = HEAD.to_vec();
    for n in 0..100_000 {
        bytes.extend_from_slice(&line_of(&t(n)));
    }
    assert_eq!(bytes.len(), 10_000_011);
    bytes
}

/// `b(n)` of `BIG`: a line of 1 000 bytes.
fn b(n: u64) -> LogEntry {
    let text = format!("row {n:05} {}", "a".repeat(960));
    line("2026-12-10T03:00:00.000Z", LogStream::Out, false, &text)
}

/// An expected result for the attempt 1 that has not ended: the entries with their
/// positions and `next`, not `more`, clean.
fn want(entries: &[(LogEntry, u64)], next: u64) -> LogRead {
    LogRead {
        answer: RunLogResponse {
            attempt: 1,
            entries: entries
                .iter()
                .map(|(entry, position)| LogItem {
                    position: LogPosition::new(*position),
                    entry: entry.clone(),
                })
                .collect(),
            next: LogPosition::new(next),
            more: false,
            ended: false,
        },
        cut: false,
        damaged: DamagedLines::default(),
    }
}

/// The changes of an expected result.
trait Wanting {
    fn more(self) -> Self;
    fn cut(self) -> Self;
    fn damaged(self, count: u32, first: u64) -> Self;
}

impl Wanting for LogRead {
    fn more(mut self) -> Self {
        self.answer.more = true;
        self
    }

    fn cut(mut self) -> Self {
        self.cut = true;
        self
    }

    fn damaged(mut self, count: u32, first: u64) -> Self {
        self.damaged = DamagedLines {
            count,
            first: Some(LogPosition::new(first)),
        };
        self
    }
}

/// The five entries of `E2` with their positions.
fn all_of_e2() -> [(LogEntry, u64); 5] {
    [(e1(), 0), (e2(), 45), (e3(), 97), (e4(), 131), (e5(), 176)]
}

/// The result of case 2: the whole of `E2`.
fn whole_e2() -> LogRead {
    want(&all_of_e2(), 214)
}

/// `count` entries from `first(n)` on, each `len` bytes long, with their positions.
fn rows(make: fn(u64) -> LogEntry, first: u64, count: u64, len: u64) -> Vec<(LogEntry, u64)> {
    (first..first + count).map(|n| (make(n), n * len)).collect()
}

/// The answer of a read that must be `Ok`, by its numbers: far shorter than the entries in
/// a failure message.
fn brief(read: &LogRead) -> String {
    format!(
        "{} entries from {:?} to {:?}, next {}, more {}, cut {}, {:?}",
        read.answer.entries.len(),
        read.answer.entries.first().map(|item| item.position),
        read.answer.entries.last().map(|item| item.position),
        read.answer.next,
        read.answer.more,
        read.cut,
        read.damaged
    )
}

/// Compares a read with the expected one without printing every entry of a long answer.
fn assert_read(label: &str, got: Result<LogRead, ReadLogError>, want: &LogRead) {
    let got = match got {
        Ok(got) => got,
        Err(error) => panic!("{label}: the call failed with {error:?}"),
    };
    assert!(
        got == *want,
        "{label}: got {}, want {}",
        brief(&got),
        brief(want)
    );
}

fn storage_read_path(error: &ReadLogError) -> &str {
    match error {
        ReadLogError::Storage(StorageError::Read { path, .. }) => path,
        other => panic!("not a refused read of the log: {other:?}"),
    }
}

/// Case 67: a refusal of the storage at each operation of a call, in the order of section 6.
#[test]
fn case_67_a_refusal_of_the_storage_is_reported_for_the_operation_that_met_it() {
    let scene = Scene::one(&file_e2());
    let first = scene.failing(&req(), 1);
    assert!(
        matches!(
            &first,
            ReadLogError::State(ReadStateError::Storage(StorageError::Read { path, .. }))
                if *path == scene.state_path()
        ),
        "{first:?}"
    );
    let second = scene.failing(&req(), 2);
    assert!(
        matches!(
            &second,
            ReadLogError::Storage(StorageError::Inspect { path, .. }) if *path == scene.log()
        ),
        "{second:?}"
    );
    for n in 3..=5 {
        assert_eq!(storage_read_path(&scene.failing(&req(), n)), scene.log());
    }

    let scene = Scene::one(&file_e3());
    for n in 5..=7 {
        let error = scene.failing(&req().attempt(1).after(131), n);
        assert_eq!(storage_read_path(&error), scene.log(), "operation {n}");
    }
}

/// Case 68: the number of file operations of one call, and that none is made after the
/// check that ends the call.
#[test]
fn case_68_one_call_makes_the_operations_of_section_6_and_no_other() {
    let e2 = Scene::one(&file_e2());
    let e3 = Scene::one(&file_e3());
    assert_eq!(e2.counted(&req()).1, 5);
    assert_eq!(e3.counted(&req()).1, 6);
    assert_eq!(e2.counted(&req().attempt(1).after(97)).1, 6);
    assert_eq!(e3.counted(&req().attempt(1).after(131)).1, 7);
    assert_eq!(e2.counted(&req().attempt(1).after(214)).1, 5);
    let (beyond, calls) = e2.counted(&req().attempt(1).after(215));
    assert!(matches!(beyond, Err(ReadLogError::NotAPosition { .. })));
    assert_eq!(calls, 4);

    let no_log = Scene::new(&[att(1, false)]);
    assert_eq!(no_log.counted(&req()).1, 2);
    let (no_attempt, calls) = e2.counted(&req().attempt(4));
    assert!(matches!(no_attempt, Err(ReadLogError::NoAttempt { .. })));
    assert_eq!(calls, 1);
    assert_eq!(Scene::one(b"").counted(&req()).1, 3);
    assert_eq!(Scene::one(HEAD).counted(&req()).1, 4);
    assert_eq!(Scene::one(b"pero-lo").counted(&req()).1, 4);

    let folder = Scene::new(&[att(1, false)]);
    fs::create_dir(folder.log()).unwrap();
    let (not_a_file, calls) = folder.counted(&req());
    assert!(matches!(not_a_file, Err(ReadLogError::NotAFile { .. })));
    assert_eq!(calls, 2);
}

/// Case 69: the cost of a read does not grow with the file, except for a search that
/// passes all of it.
#[test]
fn case_69_a_tail_and_a_read_from_a_position_cost_the_pieces_of_their_answer() {
    let scene = Scene::one(&file_tall());
    let end = 10_000_000;

    let (read, calls) = scene.counted(&req());
    assert_read("the tail", read, &want(&rows(t, 99_800, 200, 100), end));
    assert_eq!(calls, 5);

    let largest = req().limit(1000).max_bytes(1_048_576);
    let (read, calls) = scene.counted(&largest);
    assert_read(
        "the largest tail",
        read,
        &want(&rows(t, 99_000, 1000, 100), end),
    );
    assert_eq!(calls, 6);

    let (read, calls) = scene.counted(&req().attempt(1).after(0));
    assert_read("from 0", read, &want(&rows(t, 0, 200, 100), 20_000).more());
    assert_eq!(calls, 5);

    let (read, calls) = scene.counted(&req().attempt(1).after(5_000_000));
    assert_read(
        "from the middle",
        read,
        &want(&rows(t, 50_000, 200, 100), 5_020_000).more(),
    );
    assert_eq!(calls, 6);

    let (read, calls) = scene.counted(&req().attempt(1).after(end));
    assert_read("from the end", read, &want(&[], end));
    assert_eq!(calls, 5);

    let (read, calls) = scene.counted(&req().search("row 00007 "));
    assert_read("the search", read, &want(&[(t(7), 700)], end));
    assert_eq!(calls, 157);
}

/// Case 70: a log that is gone at the open is missing, as if the look had found nothing.
#[test]
fn case_70_a_log_that_is_gone_at_the_open_is_the_empty_log_while_the_attempt_runs() {
    let scene = Scene::one(&file_e2());
    let path = scene.log();
    let read = scene.acting(&req(), 3, move || fs::remove_file(path).unwrap());
    assert_read("gone at the open", read, &want(&[], 0));
}

/// Case 70, the second test: after the attempt has ended the same log is missed.
#[test]
fn case_70_a_log_that_is_gone_at_the_open_is_missed_after_the_attempt_has_ended() {
    let scene = Scene::new(&[att(1, true)]);
    fs::write(scene.log(), file_e2()).unwrap();
    let path = scene.log();
    let read = scene.acting(&req(), 3, move || fs::remove_file(path).unwrap());
    assert!(
        matches!(&read, Err(ReadLogError::NoLog { path }) if *path == scene.log()),
        "{read:?}"
    );
}

/// Case 71: the kind is taken again from the opened handle.
#[test]
fn case_71_a_folder_that_takes_the_place_of_the_log_before_the_open_is_no_file() {
    let scene = Scene::one(&file_e2());
    let path = scene.log();
    let read = scene.acting(&req(), 3, move || {
        fs::remove_file(&path).unwrap();
        fs::create_dir(&path).unwrap();
    });
    assert!(
        matches!(&read, Err(ReadLogError::NotAFile { path }) if *path == scene.log()),
        "{read:?}"
    );
}

/// Case 72: a file that takes the place of the log after the open is not seen.
#[test]
fn case_72_a_log_that_is_replaced_after_the_open_is_read_as_it_was_opened() {
    for n in [4, 5] {
        let scene = Scene::one(&file_e2());
        let (second, path) = (scene.beside("second"), scene.log());
        fs::write(&second, file_e3()).unwrap();
        let read = scene.acting(&req(), n, move || fs::rename(second, path).unwrap());
        assert_read(&format!("before the operation {n}"), read, &whole_e2());
        // The file at the path is the new one: the next call reads it.
        assert_eq!(fs::read(scene.log()).unwrap(), file_e3());
    }
}

/// Case 73: the same with a note, before the read of the note, of the byte before the
/// start and of the first piece.
#[test]
fn case_73_a_log_with_a_note_that_is_replaced_after_the_open_is_read_as_it_was_opened() {
    let whole = want(
        &[(e1(), 0), (g3(), 45), (e4(), 131), (e5(), 176), (e6(), 214)],
        244,
    );
    let rest = want(&[(e4(), 131), (e5(), 176), (e6(), 214)], 244);
    for (n, request, want) in [
        (5, req(), &whole),
        (6, req().attempt(1).after(131), &rest),
        (7, req().attempt(1).after(131), &rest),
    ] {
        let scene = Scene::one(&file_e3());
        let (second, path) = (scene.beside("second"), scene.log());
        fs::write(&second, file_e2()).unwrap();
        let read = scene.acting(&request, n, move || fs::rename(second, path).unwrap());
        assert_read(&format!("before the operation {n}"), read, want);
    }
}

/// Case 74: a replacement between two pieces of one scan.
#[test]
fn case_74_a_log_that_is_replaced_between_two_pieces_is_read_as_it_was_opened() {
    let scene = Scene::one(&file_tall());
    let (second, path) = (scene.beside("second"), scene.log());
    fs::write(&second, file_e2()).unwrap();
    let request = req().limit(1000).max_bytes(1_048_576);
    let read = scene.acting(&request, 6, move || fs::rename(second, path).unwrap());
    assert_read(
        "before the second piece",
        read,
        &want(&rows(t, 99_000, 1000, 100), 10_000_000),
    );
}

/// Case 75: bytes that are appended after the open are not in the answer.
#[test]
fn case_75_what_is_appended_after_the_open_is_not_in_the_answer() {
    let expected = want(&[(e1(), 0), (e2(), 45), (e3(), 97)], 131);
    for request in [req(), req().attempt(1).after(0)] {
        let scene = Scene::one(&file_e1());
        let path = scene.log();
        let read = scene.acting(&request, 4, move || {
            let mut file = fs::OpenOptions::new().append(true).open(path).unwrap();
            file.write_all(&line_of(&e4())).unwrap();
            file.write_all(&line_of(&e5())).unwrap();
        });
        assert_read("appended before the header is read", read, &expected);
        assert_eq!(fs::read(scene.log()).unwrap(), file_e2());
    }
}

/// Case 76: a file that became shorter than it was at the open fails the read.
#[test]
fn case_76_a_file_that_was_made_shorter_fails_the_read_with_an_unexpected_end() {
    let scene = Scene::one(&file_e2());
    let path = scene.log();
    let read = scene.acting(&req(), 5, move || {
        let file = fs::OpenOptions::new().write(true).open(path).unwrap();
        file.set_len(20).unwrap();
    });
    match read {
        Err(ReadLogError::Storage(StorageError::Read { path, source })) => {
            assert_eq!(path, scene.log());
            assert_eq!(source.kind(), std::io::ErrorKind::UnexpectedEof);
        }
        other => panic!("{other:?}"),
    }
}

/// Case 77: `ended` is what the step state said before anything of the log was read.
#[test]
fn case_77_the_step_state_is_read_once_and_before_the_log() {
    let scene = Scene::one(&file_e1());
    let state_path = scene.state_path();
    let ended = step_state(&[att(1, true)]).to_json().unwrap();
    let read = scene.acting(&req(), 2, move || fs::write(state_path, ended).unwrap());
    assert_read(
        "the state changed before the look",
        read,
        &want(&[(e1(), 0), (e2(), 45), (e3(), 97)], 131),
    );
    // The next call reads the new state.
    assert!(scene.read(&req()).unwrap().answer.ended);
}

/// Case 78: the rows S1 to S7 of section 8 of the specification, a scan of 100 bytes.
#[test]
fn case_78_the_examples_of_a_scan_of_100_bytes() {
    let file = Lone::new(&file_e2());
    let rows = [
        (
            "S1",
            req().after(0),
            want(&[(e1(), 0), (e2(), 45)], 97).more().cut(),
        ),
        (
            "S2",
            req().after(97),
            want(&[(e3(), 97), (e4(), 131)], 176).more().cut(),
        ),
        ("S3", req().after(176), want(&[(e5(), 176)], 214)),
        ("S4", req(), want(&[(e4(), 131), (e5(), 176)], 214).cut()),
        ("S5", req().limit(1), want(&[(e5(), 176)], 214)),
        (
            "S6",
            req().after(0).search("retry"),
            want(&[], 97).more().cut(),
        ),
        ("S7", req().search("page"), want(&[(e4(), 131)], 214).cut()),
    ];
    for (label, request, want) in rows {
        assert_read(label, file.scan(&request, 100), &want);
    }
}

fn is_no_line_end(result: &Result<LogRead, ReadLogError>, path: &str) -> bool {
    matches!(result, Err(ReadLogError::NoLineEnd { path: found }) if found == path)
}

/// Case 79: where a scan ends and where it starts, to the byte.
#[test]
fn case_79_the_borders_of_the_scan() {
    let file = Lone::new(&file_e2());
    let all = all_of_e2();

    // Forwards: a line is within the scan when its line feed is before the end of the scan.
    for scan in [30, 44] {
        let read = file.scan(&req().after(0), scan);
        assert!(is_no_line_end(&read, &file.path), "{scan}: {read:?}");
    }
    assert_read(
        "forwards, 45",
        file.scan(&req().after(0), 45),
        &want(&all[..1], 45).more().cut(),
    );
    assert_read(
        "forwards, 213",
        file.scan(&req().after(0), 213),
        &want(&all[..4], 176).more().cut(),
    );
    assert_read(
        "forwards, 214",
        file.scan(&req().after(0), 214),
        &whole_e2(),
    );

    // From the end: a line is within the scan when the line feed before it is.
    for (scan, first) in [(30, 5), (83, 4), (84, 3), (213, 1)] {
        assert_read(
            &format!("from the end, {scan}"),
            file.scan(&req(), scan),
            &want(&all[first..], 214).cut(),
        );
    }
    assert_read("from the end, 214", file.scan(&req(), 214), &whole_e2());

    // A limit that refuses an entry forwards is no cut; a tail that is full when the lines
    // of the scan run out is one (TL5).
    assert_read(
        "forwards with a limit",
        file.scan(&req().after(0).limit(1), 100),
        &want(&all[..1], 45).more(),
    );
    assert_read(
        "from the end with a limit",
        file.scan(&req().limit(2), 100),
        &want(&all[3..], 214).cut(),
    );

    // `Z`: `E2` and a fragment of 40 bytes.
    let mut z = file_e2();
    z.extend_from_slice("z".repeat(40).as_bytes());
    let file = Lone::new(&z);
    let read = file.scan(&req(), 30);
    assert!(is_no_line_end(&read, &file.path), "{read:?}");
    assert_read(
        "Z from the end, 41",
        file.scan(&req(), 41),
        &want(&[], 214).cut(),
    );
    let read = file.scan(&req().after(214), 30);
    assert!(is_no_line_end(&read, &file.path), "{read:?}");
    assert_read(
        "Z forwards, 40",
        file.scan(&req().after(214), 40),
        &want(&[], 214),
    );
}

/// Case 80: the note at the borders of a scan.
#[test]
fn case_80_the_note_and_the_borders_of_the_scan() {
    let file = Lone::new(&file_e3());
    assert_read(
        "from the end, 120",
        file.scan(&req(), 120),
        &want(&[(e4(), 131), (e5(), 176), (e6(), 214)], 244).cut(),
    );
    assert_read(
        "from 0, 60",
        file.scan(&req().after(0), 60),
        &want(&[(e1(), 0)], 45).more().cut(),
    );
    assert_read(
        "from the note, 60",
        file.scan(&req().after(45), 60),
        &want(&[(g3(), 45)], 131).more().cut(),
    );
}

/// A walk: from the position 0 with `next` of the answer before, while `more` is true.
fn walk(scene: &Scene, request: &RunLogRequest) -> (Vec<LogItem>, LogPosition, DamagedLines) {
    let mut entries = Vec::new();
    let mut damaged = DamagedLines::default();
    let mut after = 0;
    for _ in 0..1000 {
        let read = scene
            .read(&request.clone().attempt(1).after(after))
            .unwrap();
        assert!(!read.cut);
        entries.extend(read.answer.entries);
        damaged.count += read.damaged.count;
        damaged.first = match (damaged.first, read.damaged.first) {
            (Some(one), Some(other)) => Some(one.min(other)),
            (one, other) => one.or(other),
        };
        if !read.answer.more {
            return (entries, read.answer.next, damaged);
        }
        assert!(read.answer.next.get() > after, "the walk does not move");
        after = read.answer.next.get();
    }
    panic!("the walk did not end");
}

/// Case 81, the first file: lines that lie across the ends of the pieces are read once and
/// in order, from the end and forwards.
#[test]
fn case_81_lines_of_1000_bytes_across_the_pieces_are_read_once_and_in_order() {
    let lines: Vec<LogEntry> = (0..300).map(b).collect();
    let scene = Scene::one(&log(None, &lines));
    let expected = want(&rows(b, 0, 300, 1000), 300_000);

    let tail = scene.read(&req().limit(1000).max_bytes(1_048_576));
    assert_read("the tail", tail, &expected);
    let (entries, next, damaged) = walk(&scene, &req());
    assert!(entries == expected.answer.entries, "the walk");
    assert_eq!(next, LogPosition::new(300_000));
    assert_eq!(damaged, DamagedLines::default());
}

/// Case 81, the second file: the longest entry and a line that is one byte too long, each
/// across the end of the first piece of a read forwards and across the start of the last
/// piece of a read from the end.
#[test]
fn case_81_the_longest_entry_and_a_line_too_long_across_the_pieces() {
    let long = line(
        "2026-12-10T03:00:03.000Z",
        LogStream::Out,
        false,
        &"x".repeat(MAX_TEXT_LEN),
    );
    let long_line = line_of(&long);
    assert_eq!(long_line.len(), MAX_LINE_LEN + 1);
    let mut too_long = b"2026-12-10T03:00:03.100Z out ".to_vec();
    too_long.extend_from_slice("y".repeat(MAX_TEXT_LEN + 1).as_bytes());
    too_long.push(b'\n');
    assert_eq!(too_long.len(), MAX_LINE_LEN + 2);

    for entry_first in [true, false] {
        // The header, 60 lines of 1 000 bytes, the two lines, 10 lines, the two lines, and
        // 60 lines. What is expected is collected while the file is built.
        let mut bytes = HEAD.to_vec();
        let mut expected = Vec::new();
        let mut damaged = Vec::new();
        let mut row = 0;
        let mut rows_of = |bytes: &mut Vec<u8>, expected: &mut Vec<(LogEntry, u64)>, count| {
            for _ in 0..count {
                expected.push((b(row), (bytes.len() - HEAD.len()) as u64));
                bytes.extend_from_slice(&line_of(&b(row)));
                row += 1;
            }
        };
        let mut pair = |bytes: &mut Vec<u8>, expected: &mut Vec<(LogEntry, u64)>| {
            let mut ranges = Vec::new();
            for is_entry in [entry_first, !entry_first] {
                let start = bytes.len();
                if is_entry {
                    expected.push((long.clone(), (start - HEAD.len()) as u64));
                    bytes.extend_from_slice(&long_line);
                } else {
                    damaged.push((start - HEAD.len()) as u64);
                    bytes.extend_from_slice(&too_long);
                }
                ranges.push(start..bytes.len());
            }
            ranges
        };
        rows_of(&mut bytes, &mut expected, 60);
        let front = pair(&mut bytes, &mut expected);
        rows_of(&mut bytes, &mut expected, 10);
        let back = pair(&mut bytes, &mut expected);
        rows_of(&mut bytes, &mut expected, 60);

        // Where the pieces end: forwards after 65 536 bytes from the header, from the end
        // 65 536 bytes before the end of the file. Both lie inside one of the two lines.
        let forwards = HEAD.len() + 65_536;
        let backwards = bytes.len() - 65_536;
        assert!(front[0].contains(&forwards) && front[0].contains(&(forwards - 1)));
        assert!(back[1].contains(&backwards) && back[1].contains(&(backwards - 1)));

        let end = (bytes.len() - HEAD.len()) as u64;
        let expected = want(&expected, end).damaged(2, damaged[0]);
        let scene = Scene::one(&bytes);
        let tail = scene.read(&req().limit(1000).max_bytes(1_048_576));
        assert_read(&format!("the tail, {entry_first}"), tail, &expected);
        let (entries, next, counted) = walk(&scene, &req());
        assert!(
            entries == expected.answer.entries,
            "the walk, {entry_first}"
        );
        assert_eq!(next, LogPosition::new(end));
        assert_eq!(counted, expected.damaged);
    }
}

/// Case 81, `TALL`: a search text that lies across the end of a piece is found, forwards
/// and from the end (SR2).
#[test]
fn case_81_a_search_text_across_the_end_of_a_piece_is_found() {
    let bytes = file_tall();
    // Forwards the first piece ends inside the number of `t(655)`, and from the end the
    // 13th piece starts between `row` and the space of `t(91480)`.
    let forwards = 11 + 65_536;
    assert_eq!(&bytes[forwards - 7..forwards + 3], b"row 00655 ");
    let backwards = bytes.len() - 13 * 65_536;
    assert_eq!(&bytes[backwards - 3..backwards + 7], b"row 91480 ");

    let scene = Scene::one(&bytes);
    assert_read(
        "forwards",
        scene.read(&req().attempt(1).after(0).search("row 00655 ")),
        &want(&[(t(655), 65_500)], 10_000_000),
    );
    assert_read(
        "from the end",
        scene.read(&req().search("row 91480 ")),
        &want(&[(t(91_480), 9_148_000)], 10_000_000),
    );
}

/// Case 82: the result is the same on a runtime and outside one.
#[test]
fn case_82_the_result_is_the_same_on_a_runtime_and_outside_one() {
    let scene = Scene::one(&file_e2());
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build_local(Default::default())
        .unwrap();
    let store = scene.store();

    let outside = scene.read(&req());
    let inside = runtime.block_on(store.read_log(&req()));
    assert_eq!(inside.unwrap(), whole_e2());
    assert_read("outside", outside, &whole_e2());

    let refused = req().attempt(1).after(1);
    let outside = scene.read(&refused);
    let inside = runtime.block_on(store.read_log(&refused));
    for result in [outside, inside] {
        assert!(
            matches!(
                &result,
                Err(ReadLogError::NotAPosition { path, after })
                    if *path == scene.log() && *after == LogPosition::new(1)
            ),
            "{result:?}"
        );
    }
}

/// FI6, the byte before the note: a header that names a place inside a line has no note
/// there, also when the bytes from that place on are a note.
#[test]
fn a_note_that_does_not_begin_a_line_is_not_at_its_place() {
    let mut bytes = b"pero-log 1 gap=30\n".to_vec();
    bytes.extend_from_slice(b"2026-12-10T03:00:02.500Z out X");
    bytes.extend_from_slice(&line_of(&g3()));
    bytes.extend_from_slice(&line_of(&e4()));
    let scene = Scene::one(&bytes);
    for request in [req(), req().attempt(1).after(0)] {
        let read = scene.read(&request);
        assert!(
            matches!(
                &read,
                Err(ReadLogError::NoNote { path, at })
                    if *path == scene.log() && *at == LogPosition::new(30)
            ),
            "{read:?}"
        );
    }
    // The same bytes with the line feed before the note are a log.
    let mut bytes = b"pero-log 1 gap=31\n".to_vec();
    bytes.extend_from_slice(b"2026-12-10T03:00:02.500Z out X\n");
    bytes.extend_from_slice(&line_of(&g3()));
    let read = Scene::one(&bytes).read(&req()).unwrap();
    assert_eq!(read.answer.entries.len(), 2);
}

/// DL4: a damaged line that lies after the entry that the budget refused, in the direction
/// of the read, is not counted.
#[test]
fn a_damaged_line_after_the_refused_entry_is_not_counted() {
    // `D2`: e1, three damaged lines, `cr` and e3. From the end, the limit refuses `cr`,
    // and the damaged lines lie before it in the file.
    let mut d2 = HEAD.to_vec();
    d2.extend_from_slice(&line_of(&e1()));
    d2.extend_from_slice(b"2026-12-10T03:00:03.000Z out \xFF\xFE page\n");
    d2.extend_from_slice(b"\n");
    d2.extend_from_slice(b"2026-12-10T03:00:03.500Z gap bytes=5 lines=1\n");
    d2.extend_from_slice(b"2026-12-10T03:00:03.600Z out tail\r\n");
    d2.extend_from_slice(&line_of(&e3()));
    assert_eq!(d2.len(), 208);
    let scene = Scene::one(&d2);
    assert_read(
        "from the end",
        scene.read(&req().limit(1)),
        &want(&[(e3(), 163)], 197),
    );
    // One entry more, and the read examines the three lines.
    let cr = line("2026-12-10T03:00:03.600Z", LogStream::Out, false, "tail\r");
    assert_read(
        "from the end, to the start",
        scene.read(&req().limit(3)),
        &want(&[(e1(), 0), (cr, 128), (e3(), 163)], 197).damaged(3, 45),
    );

    // Forwards, the limit refuses e4, and the damaged line follows it.
    let mut bytes = HEAD.to_vec();
    bytes.extend_from_slice(&line_of(&e1()));
    bytes.extend_from_slice(&line_of(&e4()));
    bytes.extend_from_slice(b"garbage line\n");
    let scene = Scene::one(&bytes);
    assert_read(
        "forwards",
        scene.read(&req().attempt(1).after(0).limit(1)),
        &want(&[(e1(), 0)], 45).more(),
    );
    assert_read(
        "forwards, to the end",
        scene.read(&req().attempt(1).after(0)),
        &want(&[(e1(), 0), (e4(), 45)], 103).damaged(1, 90),
    );
}

/// SR9 and BD2: a search text that no line can hold is not copied for the work on the
/// file, and an empty one is no search.
#[test]
fn a_search_text_that_no_line_can_hold_is_not_kept() {
    assert!(matches!(Search::of(None), Search::None));
    assert!(matches!(Search::of(Some("")), Search::None));
    let longest = "x".repeat(MAX_TEXT_LEN);
    assert!(matches!(Search::of(Some(&longest)), Search::Text(text) if text == longest));
    let longer = "x".repeat(MAX_TEXT_LEN + 1);
    assert!(matches!(Search::of(Some(&longer)), Search::InNoLine));
    assert!(Search::InNoLine.passes_over(&line_of(&e1())));
}

/// SR2 and SR9: the search of the bytes of a line that need not be UTF-8.
#[test]
fn the_search_of_a_line_is_on_its_bytes() {
    assert!(holds(b"fetching page 1", "page"));
    assert!(!holds(b"fetching page 1", "Page"));
    assert!(holds(b"\xFF\xFE page", " page"));
    assert!(holds(b"caf\xC3\xA9\xFFx", "\u{e9}"));
    // A text never lies across bytes that are not UTF-8.
    assert!(!holds(b"pa\xFFge", "page"));
    assert!(!holds(b"", "page"));
    // The prefix of a line is not searched, and a line that is shorter than a prefix has
    // no text.
    let search = Search::of(Some("out"));
    assert!(search.passes_over(b"2026-12-10T03:00:03.004Z out done"));
    assert!(!search.passes_over(b"2026-12-10T03:00:03.004Z out without"));
    assert!(search.passes_over(b"out"));
}

/// The count of the damaged lines stops at its bound, and `first` is the least position.
#[test]
fn the_count_of_damaged_lines_stops_at_its_bound() {
    let search = Search::None;
    let mut examining = Examining {
        map: LogMap::without_gap(HEAD.len()),
        note: None,
        search: &search,
        budget: LogBudget::new(None, None),
        entries: Vec::new(),
        damaged: DamagedLines {
            count: u32::MAX - 1,
            first: Some(LogPosition::new(50)),
        },
    };
    assert!(!examining.examine(111, Some(b"garbage")));
    assert!(!examining.examine(31, None));
    assert!(!examining.examine(71, Some(b"")));
    assert_eq!(
        examining.damaged,
        DamagedLines {
            count: u32::MAX,
            first: Some(LogPosition::new(20)),
        }
    );
    assert!(examining.entries.is_empty());
}
