//! Helpers shared by the test modules of this task: the conventions of `test-cases.md`.
//!
//! The seeding helpers (`store`, `ready`, `r`, `state`, `context`, `full`, `YAML`, `LOG`,
//! `lines`, `noise`) are those of the target `ops_prune`, copied: this target includes no
//! file of another target. Nothing here starts a process: every call of the product goes
//! through `pero_acceptance::PruneSandbox`.

use std::any::Any;
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::fs::{self, File};
use std::future::Future;
use std::io::Write;
use std::os::unix::ffi::OsStringExt;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use pero_acceptance::{Output, PruneCall, PruneSandbox, Pruned, tree};
use pero_contracts::api::RunRef;
use pero_contracts::state::{
    Actor, Attempt, RunContext, RunState, RunStatus, StateFile, StepKey, StepState, StepStatus,
    Trigger,
};
use pero_contracts::{ContentHash, Duration, Interval, RunId, StepId, Timestamp};
use pero_platform::Platform;
use pero_state::{FileStore, NewRun, RunStore};
use tempfile::TempDir;

/// `YAML` of the test cases: the bytes of a small workflow file with the one step `fetch`.
pub const YAML: &[u8] =
    b"format: 1\nname: portal-export\nsteps:\n  - id: fetch\n    run: echo hi\n    timeout: 1m\n";

/// `LOG` of the test cases. The cleanup never reads a log.
pub const LOG: &[u8] = b"pero-log 1\nnot an entry\n";

/// One day, in seconds.
pub const DAY: u64 = 86_400;

/// `AGE` of the test cases: the two lines of the time rules, each with its line feed.
pub const AGE: &str = "keep_logs = \"30d\"\nkeep_runs = \"90d\"\n";

/// `SWEPT0` of the test cases.
pub const SWEPT0: &str = "swept: parked=0 temporary=0 freed=0 failed=0";

/// The text of `NOW` in the first line of a report.
pub const NOW_TEXT: &str = "2027-03-20T03:00:00.000Z";

/// The one text of the tests that is not below a temporary folder of its test (WT4). Nothing
/// is at that path, and the helper refuses every call and every file that names it.
pub const NOWHERE: &str = "/nonexistent-pero-233";

/// What `pero_acceptance::tree` gives.
pub type Tree = BTreeMap<String, Option<Vec<u8>>>;

/// The timestamp that the text names.
pub fn ts(text: &str) -> Timestamp {
    match text.parse::<Timestamp>() {
        Ok(timestamp) => timestamp,
        Err(error) => panic!("{text:?} is not a timestamp: {error}"),
    }
}

/// The moment this many seconds after another.
pub fn after(at: Timestamp, secs: u64) -> Timestamp {
    at.checked_add(Duration::from_secs(secs)).unwrap()
}

/// `T0` of the test cases.
pub fn t0() -> Timestamp {
    ts("2026-12-10T03:00:00Z")
}

/// `T0` plus this many days.
pub fn day(d: u64) -> Timestamp {
    after(t0(), d * DAY)
}

/// `NOW` of the test cases: `T0` plus 100 days.
pub fn now() -> Timestamp {
    let now = day(100);
    assert_eq!(now.to_string(), NOW_TEXT);
    now
}

/// A path as a text. Every path of a test lies below a temporary folder whose path is UTF-8.
#[track_caller]
pub fn text(path: &Path) -> &str {
    match path.to_str() {
        Some(text) => text,
        None => panic!("the path {} is not UTF-8", path.display()),
    }
}

/// A value of a variable that is given by its bytes.
pub fn os(bytes: &[u8]) -> OsString {
    OsString::from_vec(bytes.to_vec())
}

/// `MAC` of the test cases.
pub fn mac() -> bool {
    Platform::current() == Platform::Macos
}

/// One line on standard error, written directly, so that it is seen also where the output of
/// a passing test is captured.
pub fn say(line: &str) {
    let mut error = std::io::stderr().lock();
    // Nothing can be done about a standard error that is closed.
    let _ = writeln!(error, "{line}");
}

/// The message of a panic that was caught.
pub fn message(panic: Box<dyn Any + Send>) -> String {
    if let Some(text) = panic.downcast_ref::<String>() {
        text.clone()
    } else if let Some(text) = panic.downcast_ref::<&str>() {
        (*text).to_owned()
    } else {
        panic!("the panic carries no text")
    }
}

/// Runs the work, which must panic, and gives the message of its panic.
#[track_caller]
pub fn panics(what: &str, work: impl FnOnce()) -> String {
    match catch_unwind(AssertUnwindSafe(work)) {
        Ok(()) => panic!("{what} did not panic"),
        Err(panic) => message(panic),
    }
}

// The fixtures.

/// Creates the folder at the path, with the folders above it.
pub fn folder(path: &Path) {
    if let Err(error) = fs::create_dir_all(path) {
        panic!("cannot create the folder {}: {error}", path.display());
    }
}

/// Writes a file by hand, with the folders above it. A file that is there is replaced.
pub fn write(path: &Path, bytes: &[u8]) {
    let Some(parent) = path.parent() else {
        panic!("{} has no folder above it", path.display());
    };
    folder(parent);
    if let Err(error) = fs::write(path, bytes) {
        panic!("cannot write the file {}: {error}", path.display());
    }
}

/// Writes a file by hand and syncs it with `File::sync_all`.
pub fn write_synced(path: &Path, bytes: &[u8]) {
    write(path, bytes);
    let synced = File::open(path).and_then(|file| file.sync_all());
    if let Err(error) = synced {
        panic!("cannot sync the file {}: {error}", path.display());
    }
}

/// The bytes of the file at the path.
#[track_caller]
pub fn read(path: &Path) -> Vec<u8> {
    match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) => panic!("cannot read the file {}: {error}", path.display()),
    }
}

/// Whether anything is at the path. No link is followed.
pub fn exists(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok()
}

/// Makes a symbolic link at `path` that leads to `target`. Only the cases 58 and 64 make
/// one, and they expect the helper to refuse it (WT4).
#[track_caller]
pub fn link(target: &Path, path: &Path) {
    if let Err(error) = std::os::unix::fs::symlink(target, path) {
        panic!(
            "cannot make the link {} to {}: {error}",
            path.display(),
            target.display()
        );
    }
}

/// `make_root(root)` of the test cases: the one function of this target that makes a data
/// root. Today it creates the folder, with its parents, when it is not there, and nothing
/// more. `full` calls it before its first call of the store, and every case whose data root
/// is “a folder made by hand” makes it with this function and adds its entries afterwards.
pub fn make_root(root: &Path) {
    folder(root);
}

/// `store(root)` of the test cases.
#[track_caller]
pub fn store(root: &Path) -> FileStore {
    match FileStore::new(text(root)) {
        Ok(store) => store,
        Err(error) => panic!("no store over {}: {error:?}", root.display()),
    }
}

/// `ready(future)` of the test cases: one poll with `Waker::noop()`, and the future must be
/// ready.
#[track_caller]
pub fn ready<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    match future.as_mut().poll(&mut context) {
        Poll::Ready(output) => output,
        Poll::Pending => panic!("the future is not ready at its first poll"),
    }
}

/// `r(d)` of the test cases: the address of the run `RunId::new(T0 + d days, 0)` of the
/// workflow `portal-export` in the space `team`.
pub fn r(d: u64) -> RunRef {
    RunRef {
        space: "team".parse().unwrap(),
        workflow: "portal-export".parse().unwrap(),
        run_id: RunId::new(day(d), 0),
    }
}

/// `fetch` of the test cases: the step key of the step `fetch`.
pub fn fetch() -> StepKey {
    StepKey::Step(StepId::new("fetch").unwrap())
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
        ended_at: status.is_finished().then(|| after(started_at, 7 * 60)),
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

/// The step state that `full` creates a run with: the step `fetch`, waiting and without
/// attempts.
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

/// The step state that `full` writes next: that of the step `fetch` with one ended attempt,
/// number 1.
fn attempted(r: &RunRef) -> StepState {
    let started_at = r.run_id.start();
    StepState {
        status: StepStatus::Success,
        attempts: vec![Attempt {
            number: 1,
            started_at,
            ended_at: Some(after(started_at, 30)),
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

/// `full(root, r, status)` of the test cases: a run with a step, made through the store, with
/// the log of its one attempt written by hand.
pub fn full(root: &Path, r: &RunRef, status: RunStatus) {
    make_root(root);
    let store = store(root);
    let new = NewRun {
        state: state(r, RunStatus::Queued),
        context: context(r),
        workflow: YAML.to_vec(),
        steps: vec![waiting(r)],
    };
    if let Err(error) = ready(store.create_run(&new)) {
        panic!("the run {r:?} was not created: {error:?}");
    }
    if let Err(error) = ready(store.write_step_state(r, &attempted(r))) {
        panic!("the step state of the run {r:?} was not written: {error:?}");
    }
    write(&log_of(root, r), LOG);
    if status != RunStatus::Queued
        && let Err(error) = ready(store.write_run_state(&state(r, status)))
    {
        panic!("the state {status:?} of the run {r:?} was not written: {error:?}");
    }
}

/// `BASE(root)` of the test cases: `full(root, r(0), Success)`, `full(root, r(20), Failed)`,
/// `full(root, r(70), Success)` and `full(root, r(80), Success)`.
pub fn base(root: &Path) {
    full(root, &r(0), RunStatus::Success);
    full(root, &r(20), RunStatus::Failed);
    full(root, &r(70), RunStatus::Success);
    full(root, &r(80), RunStatus::Success);
}

/// `DIR(root, r)` of the test cases: the run folder, as the store names it.
pub fn dir(root: &Path, r: &RunRef) -> PathBuf {
    PathBuf::from(store(root).run_files(r).dir)
}

/// `LOGOF(root, r)` of the test cases: the log of the first attempt of the step `fetch`, as
/// the store names it.
pub fn log_of(root: &Path, r: &RunRef) -> PathBuf {
    PathBuf::from(store(root).attempt_files(r, &fetch(), 1).log_file)
}

/// The output folder of the step `fetch` of the run, as the store names it.
pub fn output_dir(root: &Path, r: &RunRef) -> PathBuf {
    PathBuf::from(store(root).step_files(r, &fetch()).output_dir)
}

/// `NOISE(len)` of the test cases: `len` bytes that do not compress, the output of a fixed
/// generator.
pub fn noise(len: u64) -> Vec<u8> {
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut bytes = Vec::new();
    while (bytes.len() as u64) < len {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        bytes.extend_from_slice(&state.to_le_bytes());
    }
    bytes.truncate(usize::try_from(len).unwrap());
    bytes
}

/// `LINES(n)` of the test cases: `n` lines of 40 bytes, each `line <number, 9 digits> of the
/// daemon log `, filled with `.` to 39 bytes, and a line feed.
pub fn lines(count: usize) -> Vec<u8> {
    let mut text = Vec::with_capacity(count * 40);
    for number in 0..count {
        let mut line = format!("line {number:09} of the daemon log ").into_bytes();
        assert!(line.len() < 40);
        line.resize(39, b'.');
        line.push(b'\n');
        text.extend_from_slice(&line);
    }
    assert_eq!(text.len(), count * 40);
    text
}

// The start of a case.

/// `S` of a case, with its clock at `NOW`: every case sets the clock before its first call.
pub fn sandbox() -> PruneSandbox {
    let s = PruneSandbox::new();
    s.clock().set(now());
    s
}

/// `F` of the test cases: `S.write_config("pero.toml", ROOT, AGE)`.
pub fn config_f(s: &PruneSandbox) -> PathBuf {
    s.write_config("pero.toml", s.data_root(), AGE)
}

/// The start of most cases: `S` with its clock at `NOW`, `BASE(ROOT)` and `F`.
pub fn base_and_f() -> (PruneSandbox, PathBuf) {
    let s = sandbox();
    base(s.data_root());
    let f = config_f(&s);
    (s, f)
}

/// `STEPVARS(root)` of the test cases, added to a call.
pub fn step_vars<'a>(call: PruneCall<'a>, root: &Path) -> PruneCall<'a> {
    call.env("PERO_VAR_PRUNE_DATA_ROOT", root)
        .env("PERO_VAR_PRUNE_KEEP_LOGS", "30d")
        .env("PERO_VAR_PRUNE_KEEP_RUNS", "90d")
}

/// `OUT` of the test cases: a second temporary folder of the same test, its path made
/// canonical. It stands for a folder outside the sandbox.
pub struct Out {
    path: PathBuf,
    // Dropping it removes the folder.
    _guard: TempDir,
}

impl Out {
    pub fn new() -> Out {
        let guard = tempfile::tempdir().unwrap();
        let path = guard.path().canonicalize().unwrap();
        // Its path is written into configuration files and compared as a text.
        let _ = text(&path);
        Out {
            path,
            _guard: guard,
        }
    }

    /// `OUT`.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// `OUT/<relative>`.
    pub fn below(&self, relative: &str) -> PathBuf {
        self.path.join(relative)
    }

    /// `tree(OUT)`.
    pub fn tree(&self) -> Tree {
        tree(&self.path)
    }
}

// What a case expects.

/// The lines of a standard output, which ends with a line feed. No output has no line.
#[track_caller]
pub fn lines_of(stdout: &str) -> Vec<&str> {
    if stdout.is_empty() {
        return Vec::new();
    }
    let Some(body) = stdout.strip_suffix('\n') else {
        panic!("the standard output does not end with a line feed: {stdout:?}");
    };
    body.split('\n').collect()
}

/// The numbers that a report holds where a case writes `<n>` and `<b>`.
#[derive(Debug, Default)]
pub struct Numbers {
    found: BTreeMap<char, u64>,
}

impl Numbers {
    /// The number that stands where the case writes `<letter>`.
    #[track_caller]
    pub fn of(&self, letter: char) -> u64 {
        match self.found.get(&letter) {
            Some(number) => *number,
            None => panic!("the report has no number <{letter}>"),
        }
    }
}

/// Whether the line is the expected one, in which `<n>` and `<b>` each stand for one or more
/// decimal digits. A number that the report gave before under the same letter must be the
/// same number.
fn line_matches(found: &str, expected: &str, numbers: &mut Numbers) -> bool {
    let mut found = found;
    let mut expected = expected;
    loop {
        let place = ["<n>", "<b>"]
            .iter()
            .filter_map(|mark| expected.find(mark))
            .min();
        let Some(place) = place else {
            return found == expected;
        };
        let Some(rest) = found.strip_prefix(&expected[..place]) else {
            return false;
        };
        let letter = expected.as_bytes()[place + 1] as char;
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        let Ok(number) = rest[..digits].parse::<u64>() else {
            return false;
        };
        if *numbers.found.entry(letter).or_insert(number) != number {
            return false;
        }
        found = &rest[digits..];
        expected = &expected[place + 3..];
    }
}

/// “The report is exactly …”: every line of the standard output, in order. In an expected
/// line `<n>` and `<b>` each stand for one or more decimal digits, the same number wherever
/// the same letter stands. Gives the numbers.
#[track_caller]
pub fn assert_report(output: &Output, expected: &[String]) -> Numbers {
    let found = lines_of(&output.stdout);
    let mut numbers = Numbers::default();
    let same = found.len() == expected.len()
        && found
            .iter()
            .zip(expected)
            .all(|(found, expected)| line_matches(found, expected, &mut numbers));
    assert!(
        same,
        "the report is not the expected one.\nexpected: {expected:#?}\nfound: {found:#?}\nthe \
         output: {output:?}"
    );
    numbers
}

/// `HEAD(root, time, l, k, s)` of the test cases.
pub fn head(root: &Path, time: &str, logs: &str, runs: &str, size: &str) -> Vec<String> {
    vec![
        format!("cleanup of {} at {time}", text(root)),
        format!("rules: keep_logs={logs} keep_runs={runs} max_size_bytes={size}"),
    ]
}

/// `LOGLINE` of the test cases: the line `daemon log: none` when `MAC`, and no line
/// otherwise.
pub fn logline() -> Vec<String> {
    if mac() {
        vec!["daemon log: none".to_owned()]
    } else {
        Vec::new()
    }
}

/// `AGED(v, k, l)` of the test cases. The number of freed bytes is `<n>`, and `0` when `k`
/// and `l` are 0.
pub fn aged(visited: u64, runs: u64, logs: u64) -> String {
    let freed = if runs == 0 && logs == 0 { "0" } else { "<n>" };
    format!(
        "by age: visited={visited} runs={runs} logs={logs} freed={freed} active=0 unfinished=0 \
         blocked=0 unusable=0"
    )
}

/// A report: `HEAD`, `LOGLINE`, and these lines.
pub fn report_of(head: Vec<String>, rest: &[&str]) -> Vec<String> {
    let mut report = head;
    report.extend(logline());
    report.extend(rest.iter().map(|line| (*line).to_owned()));
    report
}

/// `REPORT(root)` of the test cases: what `AGE` reports of `BASE` at `NOW`.
pub fn report(root: &Path) -> Vec<String> {
    report_of(
        head(root, NOW_TEXT, "30d", "90d", "none"),
        &[SWEPT0, &aged(3, 1, 1), "freed: <n> bytes"],
    )
}

/// The exit code is 0, standard error is empty, and the report is exactly these lines.
#[track_caller]
pub fn assert_reported(output: &Output, expected: &[String]) -> Numbers {
    assert_eq!(output.code, Some(0), "{output:?}");
    assert_eq!(output.stderr, "", "{output:?}");
    assert_report(output, expected)
}

/// `CLEANED(root)` of the test cases: the exit code is 0, standard error is empty, the report
/// is exactly `REPORT(root)`, and exactly `DIR(root, r(0))` and `LOGOF(root, r(20))` are
/// gone. It is what `AGE` does to `BASE` at `NOW`.
#[track_caller]
pub fn cleaned(pruned: Pruned, root: &Path) {
    let output = pruned.changed(&[&dir(root, &r(0)), &log_of(root, &r(20))], &[]);
    assert_reported(&output, &report(root));
}

/// “Fails with `E`”: the exit code is 1, standard output is empty, and standard error is
/// exactly `pero: `, `E` and a line feed.
#[track_caller]
pub fn fails_with(output: &Output, error: &str) {
    assert_eq!(output.code, Some(1), "{output:?}");
    assert_eq!(output.stdout, "", "{output:?}");
    assert_eq!(output.stderr, format!("pero: {error}\n"), "{output:?}");
}

/// Standard error is one line that begins with `pero: ` and the text and ends with a line
/// feed: the cause that the system names follows and is not compared.
#[track_caller]
pub fn assert_one_error_line(output: &Output, begins: &str) {
    let begins = format!("pero: {begins}");
    let one_line = output
        .stderr
        .strip_suffix('\n')
        .is_some_and(|line| !line.contains('\n'));
    assert!(
        one_line && output.stderr.starts_with(&begins),
        "standard error is not one line that begins with {begins:?}: {output:?}"
    );
}

/// “Fails with a line that begins with `E`”: the exit code is 1, standard output is empty,
/// and standard error is one line that begins with `pero: ` and `E`.
#[track_caller]
pub fn fails_with_line(output: &Output, begins: &str) {
    assert_eq!(output.code, Some(1), "{output:?}");
    assert_eq!(output.stdout, "", "{output:?}");
    assert_one_error_line(output, begins);
}

/// “Wrong usage”: the exit code is 2, standard output is empty, and standard error contains
/// `Usage`.
#[track_caller]
pub fn wrong_usage(output: &Output) {
    assert_eq!(output.code, Some(2), "{output:?}");
    assert_eq!(output.stdout, "", "{output:?}");
    assert!(output.stderr.contains("Usage"), "{output:?}");
}

/// `REFUSED(word)` of the test cases, for a call that the helper must refuse. The call is
/// made with `run()` inside `catch_unwind`. It panics, and the message of the panic begins
/// with `the sandbox of pero prune refuses this call: `, the word, and `: `. `S.started()`,
/// `tree(TMP)` and, where the case has `OUT`, `tree(OUT)` are what they were before. A call
/// that is refused with another word, or that does not panic, fails the case.
#[track_caller]
pub fn refused(s: &PruneSandbox, out: Option<&Out>, word: &str, case: &str, call: PruneCall<'_>) {
    let started = s.started();
    let tmp_before = tree(s.root());
    let out_before = out.map(Out::tree);

    let found = match catch_unwind(AssertUnwindSafe(|| call.run())) {
        // The result is dropped while this panic unwinds, which the helper allows.
        Ok(_result) => panic!("{case}: the helper started a call that it must refuse"),
        Err(panic) => message(panic),
    };
    let begins = format!("the sandbox of pero prune refuses this call: {word}: ");
    assert!(
        found.starts_with(&begins),
        "{case}: the call was not refused by the check {word:?}: {found}"
    );
    assert_eq!(s.started(), started, "{case}: a process was started");
    assert!(
        tree(s.root()) == tmp_before,
        "{case}: the refused call changed the folder of the sandbox"
    );
    if let Some(out) = out {
        assert!(
            Some(out.tree()) == out_before,
            "{case}: the refused call changed the folder beside the sandbox"
        );
    }
}
