//! Unit tests of the run queries of the daemon (303-daemon-run-queries): the two searches of
//! the source (cases 58 and 59), the private helpers (case 60), and the four rules that the
//! frozen acceptance tests cannot show (the ruling on the acceptance tests in design review 1,
//! findings P3-16 to P3-19): the limit of the query (L1), the order of the entries of a log
//! answer (R5.6), the check of the largest number before the check of progress (R5.3 before
//! R5.4), and the run state of the first read in the view of a run (S4).
//!
//! The tests whose names begin with `p1_1_`, `p2_1_` and `p3_2_` hold what the two code
//! reviews found unheld; each names its findings and the seeded faults of the reviews in its
//! comment. `p1_1_`: a caller is checked again at every call, and neither an admission nor a
//! refusal is remembered (C1, C4, G2; code review 1, P1-1, and code review 2, P1-2). `p2_1_`:
//! an answer of the store that breaks the contract of the store is sent unchanged, and a
//! named space is the scope whatever the authorizer answers (L1, L3, R5.6, A8; code review 1,
//! P2-1, and code review 2, P2-2, P3-5 and P3-6). `p3_2_`: the module names nothing in which
//! a value could be kept (G2, D11; code review 1, P3-2).
//!
//! The store is scripted: it returns what a test staged and fails the test on every other
//! call, and so does the authorizer of the `p1_1_` tests. No test asserts "no record": the
//! listener that this crate's tests share hears nothing below `debug` (specification, 11.5),
//! and the acceptance target holds those cases.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use log::Level;
use pero_access::{
    AuthenticationError, Authenticator, AuthorizationError, Authorizer, Identity, Scope,
};
use pero_contracts::api::{
    AccessLevel, Caller, ErrorCode, Handle, LogItem, RunDetail, RunListRequest, RunListResponse,
    RunLogRequest, RunLogResponse, RunRef, RunShowRequest,
};
use pero_contracts::state::{
    Actor, RunContext, RunState, RunStatus, StateFile, StepKey, StepResult, StepState, Trigger,
};
use pero_contracts::step_log::{LogEntry, LogLine, LogPosition, LogStream};
use pero_contracts::{ContentHash, Interval, RunId, SpaceName, StepId, Timestamp, WorkflowName};
use pero_state::{
    AttemptFiles, CreateRunError, DamagedLines, ForeignEntries, HistoryStore, ListRunsError,
    LogRead, LogStore, NewRun, ReadLogError, ReadStateError, RunFiles, RunPage, RunQuery, RunScope,
    RunStore, StepFiles, StorageError, Take, WriteStateError,
};

use super::captured;
use crate::queries::{RunQueries, at, chain, cut_page, damaged_lines};

/// The workflow of the tests: one step.
const YAML: &[u8] =
    b"format: 1\nname: portal-export\nsteps:\n  - id: fetch\n    run: echo hi\n    timeout: 1m\n";

/// The staged results of one method of the store.
type Staged<T> = RefCell<VecDeque<T>>;

/// A store that returns what a test staged, in order, and records the queries of a list.
#[derive(Default)]
struct Scripted {
    pages: Staged<Result<RunPage, ListRunsError>>,
    reads: Staged<Result<LogRead, ReadLogError>>,
    states: Staged<Result<Option<RunState>, ReadStateError>>,
    contexts: Staged<Result<Option<RunContext>, ReadStateError>>,
    copies: Staged<Result<Vec<u8>, ReadStateError>>,
    steps: Staged<Result<Vec<StepState>, ReadStateError>>,
    queries: RefCell<Vec<RunQuery>>,
}

/// The next staged result of a method; a call that nothing was staged for fails the test.
fn next<T>(staged: &Staged<T>, method: &str) -> T {
    match staged.borrow_mut().pop_front() {
        Some(result) => result,
        None => panic!("{method} was called and nothing is staged for it"),
    }
}

impl HistoryStore for Scripted {
    async fn list_runs(&self, query: &RunQuery) -> Result<RunPage, ListRunsError> {
        self.queries.borrow_mut().push(query.clone());
        next(&self.pages, "list_runs")
    }
}

impl LogStore for Scripted {
    async fn read_log(&self, _request: &RunLogRequest) -> Result<LogRead, ReadLogError> {
        next(&self.reads, "read_log")
    }
}

impl RunStore for Scripted {
    async fn create_run(&self, _new: &NewRun) -> Result<(), CreateRunError> {
        panic!("create_run was called");
    }

    async fn write_run_state(&self, _state: &RunState) -> Result<(), WriteStateError> {
        panic!("write_run_state was called");
    }

    async fn write_step_state(
        &self,
        _run: &RunRef,
        _state: &StepState,
    ) -> Result<(), WriteStateError> {
        panic!("write_step_state was called");
    }

    async fn run_state(&self, _run: &RunRef) -> Result<Option<RunState>, ReadStateError> {
        next(&self.states, "run_state")
    }

    async fn run_context(&self, _run: &RunRef) -> Result<Option<RunContext>, ReadStateError> {
        next(&self.contexts, "run_context")
    }

    async fn workflow_copy(&self, _context: &RunContext) -> Result<Vec<u8>, ReadStateError> {
        next(&self.copies, "workflow_copy")
    }

    async fn step_state(
        &self,
        _run: &RunRef,
        _step: &StepKey,
    ) -> Result<Option<StepState>, ReadStateError> {
        panic!("step_state was called");
    }

    async fn step_states(&self, _run: &RunRef) -> Result<Vec<StepState>, ReadStateError> {
        next(&self.steps, "step_states")
    }

    async fn step_result(
        &self,
        _run: &RunRef,
        _step: &StepKey,
        _attempt: u32,
    ) -> Result<Option<StepResult>, ReadStateError> {
        panic!("step_result was called");
    }

    async fn active_runs(&self) -> Result<Vec<RunRef>, StorageError> {
        panic!("active_runs was called");
    }

    async fn take_run(&self, _run: &RunRef) -> Result<Take, StorageError> {
        panic!("take_run was called");
    }

    fn run_files(&self, _run: &RunRef) -> RunFiles {
        panic!("run_files was called");
    }

    fn step_files(&self, _run: &RunRef, _step: &StepKey) -> StepFiles {
        panic!("step_files was called");
    }

    fn attempt_files(&self, _run: &RunRef, _step: &StepKey, _attempt: u32) -> AttemptFiles {
        panic!("attempt_files was called");
    }
}

/// An authenticator for which every caller is `alice`.
struct Alice;

impl Authenticator for Alice {
    async fn authenticate(&self, _caller: &Caller) -> Result<Identity, AuthenticationError> {
        Ok(Identity::new("alice", Vec::<String>::new()))
    }
}

/// An authorizer for which every identity is a reader of the space `team` and of no other.
struct Team;

impl Authorizer for Team {
    fn check(
        &self,
        _identity: &Identity,
        _space: Option<&SpaceName>,
        _needed: AccessLevel,
    ) -> Result<Scope, AuthorizationError> {
        Ok(Scope::new(BTreeMap::from([(team(), AccessLevel::Reader)])))
    }
}

fn value(store: &Rc<Scripted>) -> RunQueries<Scripted, Alice, Team> {
    RunQueries::new(Rc::clone(store), Rc::new(Alice), Rc::new(Team))
}

fn caller() -> Caller {
    Caller::Local { uid: 1001 }
}

fn team() -> SpaceName {
    SpaceName::new("team").unwrap()
}

fn moment(text: &str) -> Timestamp {
    text.parse().unwrap()
}

/// The run `2026-12-10T03-00-00Z_0000` of the workflow `portal-export` of the space `team`.
fn run() -> RunRef {
    RunRef {
        space: team(),
        workflow: WorkflowName::new("portal-export").unwrap(),
        run_id: RunId::new(moment("2026-12-10T03:00:00.000Z"), 0),
    }
}

/// `<at>` of the run of the tests, as section 7 of the specification writes it.
const AT: &str = "2026-12-10T03-00-00Z_0000 of the workflow portal-export of the space team";

fn run_state(status: RunStatus) -> RunState {
    let run = run();
    let started_at = run.run_id.start();
    RunState {
        format: RunState::FORMAT,
        run_id: run.run_id,
        space: run.space,
        workflow: run.workflow,
        status,
        started_at,
        ended_at: status
            .is_finished()
            .then(|| moment("2026-12-10T03:07:00.000Z")),
        requests: Vec::new(),
    }
}

fn run_context() -> RunContext {
    let run = run();
    let started_at = run.run_id.start();
    RunContext {
        format: RunContext::FORMAT,
        run_id: run.run_id,
        space: run.space,
        workflow: run.workflow,
        workflow_version: 7,
        workflow_hash: ContentHash::of(YAML),
        trigger: Trigger::Manual,
        started_by: Actor::User {
            name: "alice".to_owned(),
        },
        started_at,
        interval: Interval::new(
            moment("2026-12-09T03:00:00.000Z"),
            moment("2026-12-10T03:00:00.000Z"),
        )
        .unwrap(),
        run_attempt: 1,
        params: BTreeMap::new(),
        overridden: BTreeSet::new(),
        vars: BTreeMap::new(),
        source_root: None,
    }
}

/// `run_log` of the step `fetch` of the run of the tests, with nothing else set.
fn log_request() -> RunLogRequest {
    let run = run();
    RunLogRequest {
        space: run.space,
        workflow: run.workflow,
        run_id: run.run_id,
        step: StepKey::Step(StepId::new("fetch").unwrap()),
        attempt: None,
        after: None,
        search: None,
        limit: None,
        max_bytes: None,
    }
}

/// A line of a log with this text, at this position.
fn item(text: &str, position: u64) -> LogItem {
    LogItem {
        position: LogPosition::new(position),
        entry: LogEntry::Line(LogLine {
            at: moment("2026-12-10T03:00:02.500Z"),
            stream: LogStream::Out,
            continued: false,
            text: text.to_owned(),
        }),
    }
}

/// A read of the store that is not cut and met no damaged line.
fn clean(answer: RunLogResponse) -> LogRead {
    LogRead {
        answer,
        cut: false,
        damaged: DamagedLines::default(),
    }
}

/// A page without runs and with nothing beside it.
fn empty_page() -> RunPage {
    RunPage {
        answer: RunListResponse {
            runs: Vec::new(),
            next: None,
        },
        cut: false,
        unlisted: Vec::new(),
        foreign: ForeignEntries::default(),
    }
}

/// Every `.rs` file below the folder, with its text. A folder that cannot be listed or that
/// holds no such file fails the test.
fn rust_files(folder: &Path) -> Vec<(PathBuf, String)> {
    let mut found = Vec::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                let text = std::fs::read_to_string(&path).unwrap();
                found.push((path, text));
            }
        }
    }
    assert!(
        !found.is_empty(),
        "no source file below {}",
        folder.display()
    );
    found
}

fn source_file(path: &Path) -> (PathBuf, String) {
    (path.to_path_buf(), std::fs::read_to_string(path).unwrap())
}

/// Asserts that no line of the files that is not a comment holds one of the texts.
fn holds_none(files: &[(PathBuf, String)], forbidden: &[&str]) {
    for (path, text) in files {
        for (number, line) in text.lines().enumerate() {
            if line.trim_start().starts_with("//") {
                continue;
            }
            for word in forbidden {
                assert!(
                    !line.contains(word),
                    "{}:{} holds {word}: {line}",
                    path.display(),
                    number + 1
                );
            }
        }
    }
}

/// The source of the module: `src/queries.rs` and every `.rs` file below `src/queries/`,
/// both when both are there (code review 1, P3-1). Neither fails the test.
fn module_source() -> Vec<(PathBuf, String)> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let file = src.join("queries.rs");
    let folder = src.join("queries");
    let mut files = Vec::new();
    if file.is_file() {
        files.push(source_file(&file));
    }
    if folder.is_dir() {
        files.extend(rust_files(&folder));
    }
    assert!(
        !files.is_empty(),
        "neither src/queries.rs nor src/queries/ is there"
    );
    files
}

/// Code review 1, P3-2 (G2, D11, case 63): the module has nothing in which a value could be
/// kept between two calls.
#[test]
fn p3_2_the_module_names_nothing_that_keeps_a_value_between_two_calls() {
    holds_none(
        &module_source(),
        &[
            "static",
            "thread_local!",
            "Cell",
            "Mutex",
            "RwLock",
            "OnceLock",
            "LazyLock",
            "Atomic",
        ],
    );
}

/// Case 58 (G3, G4, D1): what the module does not name.
#[test]
fn the_module_names_no_file_no_runtime_and_no_writing_method_of_the_store() {
    let files = module_source();
    holds_none(
        &files,
        &[
            "FileStore",
            "run_files",
            "step_files",
            "attempt_files",
            "std::fs",
            "std::path",
            "tokio",
            "std::thread",
            "std::process",
            "std::net",
            "std::time",
            "getrandom",
            "create_run",
            "write_run_state",
            "write_step_state",
            "take_run",
            "active_runs",
            "step_result",
            ".step_state(",
            "println!",
            "eprintln!",
            "dbg!",
        ],
    );
}

/// Case 59 (D1): no client and no file of the stub names the module or the store.
#[test]
fn no_client_and_no_file_of_the_stub_names_the_module_or_the_store() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    for folder in ["cli", "mcp", "stub"] {
        files.extend(rust_files(&src.join(folder)));
    }
    files.push(source_file(&src.join("client.rs")));
    files.push(source_file(&src.join("mcp.rs")));
    holds_none(&files, &["pero_state", "queries::", "RunQueries"]);

    let (_, lib) = source_file(&src.join("lib.rs"));
    assert!(lib.lines().any(|line| line == "pub mod queries;"));
}

/// An error of a test with a text and, perhaps, a cause.
#[derive(Debug, thiserror::Error)]
#[error("{text}")]
struct Link {
    text: &'static str,
    #[source]
    cause: Option<Box<Link>>,
}

/// Case 60: the chain of an error with no source, with one and with two.
#[test]
fn a_chain_is_the_error_and_every_cause_in_turn() {
    let alone = Link {
        text: "first",
        cause: None,
    };
    assert_eq!(chain(&alone), "first");

    let inner = || Link {
        text: "second",
        cause: None,
    };
    let one = Link {
        text: "first",
        cause: Some(Box::new(inner())),
    };
    assert_eq!(chain(&one), "first: second");

    let two = Link {
        text: "first",
        cause: Some(Box::new(Link {
            text: "second",
            cause: Some(Box::new(Link {
                text: "third",
                cause: None,
            })),
        })),
    };
    assert_eq!(chain(&two), "first: second: third");
}

/// Case 60: the text of an address, W5 with and without `next`, W8 with and without `first`.
#[test]
fn the_texts_of_an_address_of_a_cut_page_and_of_damaged_lines() {
    assert_eq!(at(&run()), AT);

    assert_eq!(cut_page(None), "run_list ended a page at its bound");
    assert_eq!(
        cut_page(Some(&run())),
        format!("run_list ended a page at its bound, at {AT}")
    );

    let request = log_request();
    assert_eq!(
        damaged_lines(&request, 2, 3, None),
        format!("the log of the attempt 2 of the step fetch of the run {AT} has damaged lines: 3")
    );
    assert_eq!(
        damaged_lines(&request, 2, 3, Some(LogPosition::new(45))),
        format!(
            "the log of the attempt 2 of the step fetch of the run {AT} has damaged lines: 3, the first is at the position 45"
        )
    );
}

/// L1 (design review 1, P3-16): the limit of the query is `request.effective_limit()`, so a
/// request with the limit 501 asks the store for 500.
#[tokio::test(flavor = "local")]
async fn a_limit_above_the_largest_asks_the_store_for_the_largest() {
    let store = Rc::new(Scripted::default());
    let queries = value(&store);
    for (limit, expected) in [(501, 500), (u32::MAX, 500), (500, 500), (499, 499)] {
        store.pages.borrow_mut().push_back(Ok(empty_page()));
        let request = RunListRequest {
            limit: NonZeroU32::new(limit),
            ..RunListRequest::default()
        };
        assert_eq!(request.effective_limit(), expected);
        queries.handle(&caller(), request).await.unwrap();
    }

    let asked = store.queries.borrow();
    let limits: Vec<u32> = asked.iter().map(|query| query.limit).collect();
    assert_eq!(limits, [500, 500, 500, 499]);
    // The rest of the query is that of a request with nothing else set (L1, C4).
    assert_eq!(
        asked[0],
        RunQuery {
            scope: RunScope::Spaces(BTreeSet::from([team()])),
            active_only: false,
            after: None,
            limit: 500,
        }
    );
    assert!(store.pages.borrow().is_empty());
}

/// R5.6 (design review 1, P3-17): the entries are sent in the order in which the store gave
/// them, also when that is not the order of their positions.
#[tokio::test(flavor = "local")]
async fn the_entries_of_a_log_answer_are_never_sorted() {
    let staged = RunLogResponse {
        attempt: 9,
        entries: vec![item("fetching page 2", 140), item("fetching page 1", 131)],
        next: LogPosition::new(200),
        more: true,
        ended: true,
    };
    // Without `after` and with it: the same entries, in the same order.
    for request in [
        log_request(),
        RunLogRequest {
            attempt: Some(2),
            after: Some(LogPosition::new(45)),
            ..log_request()
        },
    ] {
        let store = Rc::new(Scripted::default());
        store
            .reads
            .borrow_mut()
            .push_back(Ok(clean(staged.clone())));
        let answer = value(&store).handle(&caller(), request).await.unwrap();
        assert_eq!(answer, staged);
        let positions: Vec<u64> = answer
            .entries
            .iter()
            .map(|item| item.position.get())
            .collect();
        assert_eq!(positions, [140, 131]);
        assert!(store.reads.borrow().is_empty());
    }
}

/// R5.3 before R5.4 (design review 1, P3-18): an answer that breaks both checks, an entry at
/// the largest number with a `next` below `after`, writes W7 with the words of R5.3.
#[tokio::test(flavor = "local")]
async fn the_largest_number_is_checked_before_progress() {
    captured::start();
    let store = Rc::new(Scripted::default());
    store.reads.borrow_mut().push_back(Ok(clean(RunLogResponse {
        attempt: 1,
        entries: vec![item("fetching page 1", u64::MAX)],
        next: LogPosition::new(4),
        more: false,
        ended: false,
    })));
    let request = RunLogRequest {
        attempt: Some(1),
        after: Some(LogPosition::new(5)),
        ..log_request()
    };

    let error = value(&store).handle(&caller(), request).await.unwrap_err();
    assert_eq!(error.code, ErrorCode::Internal);
    assert_eq!(
        error.message,
        "the log of the step fetch of the run 2026-12-10T03-00-00Z_0000 could not be read"
    );
    assert_eq!(
        captured::at(Level::Error),
        [format!(
            "run_log of the step fetch of the run {AT} failed: a position of the answer is the largest number"
        )]
    );
    assert!(captured::at(Level::Warn).is_empty());
    assert!(store.reads.borrow().is_empty());
}

/// R5.4 alone, beside the test above: the same request with an answer that breaks only the
/// check of progress writes W7 with the words of R5.4.
#[tokio::test(flavor = "local")]
async fn an_answer_that_only_goes_back_has_the_words_of_progress() {
    captured::start();
    let store = Rc::new(Scripted::default());
    store.reads.borrow_mut().push_back(Ok(clean(RunLogResponse {
        attempt: 1,
        entries: vec![item("fetching page 1", 0)],
        next: LogPosition::new(4),
        more: false,
        ended: false,
    })));
    let request = RunLogRequest {
        attempt: Some(1),
        after: Some(LogPosition::new(5)),
        ..log_request()
    };

    let error = value(&store).handle(&caller(), request).await.unwrap_err();
    assert_eq!(error.code, ErrorCode::Internal);
    assert_eq!(
        captured::at(Level::Error),
        [format!(
            "run_log of the step fetch of the run {AT} failed: the answer for the position 5 goes on at the position 4"
        )]
    );
}

/// S4 (design review 1, P3-19): the view is built with the run state of the first read and
/// not of the second.
#[tokio::test(flavor = "local")]
async fn the_view_of_a_run_has_the_run_state_of_the_first_read() {
    let store = Rc::new(Scripted::default());
    let first = run_state(RunStatus::Running);
    let second = run_state(RunStatus::Success);
    assert_ne!(first, second);
    store.states.borrow_mut().push_back(Ok(Some(first.clone())));
    store.states.borrow_mut().push_back(Ok(Some(second)));
    store
        .contexts
        .borrow_mut()
        .push_back(Ok(Some(run_context())));
    store.copies.borrow_mut().push_back(Ok(YAML.to_vec()));
    store.steps.borrow_mut().push_back(Ok(Vec::new()));

    let run = run();
    let request = RunShowRequest {
        space: run.space,
        workflow: run.workflow,
        run_id: run.run_id,
    };
    let answer = value(&store).handle(&caller(), request).await.unwrap();

    let workflow = pero_workflow::parse_bytes(YAML).unwrap();
    assert_eq!(
        answer,
        RunDetail::new(&first, &run_context(), &workflow, Vec::new())
    );
    assert_eq!(answer.run.status, RunStatus::Running);
    assert_eq!(answer.run.ended_at, None);
    // Both reads of the run state were made.
    assert!(store.states.borrow().is_empty());
}

// ---------------------------------------------------------------------------------------
// Code review 1, P1-1: a caller is checked again at every call (C1, C4, G2).
// ---------------------------------------------------------------------------------------

/// An authenticator for which every caller is `alice`, and which counts its calls.
#[derive(Default)]
struct Counting {
    calls: RefCell<Vec<Caller>>,
}

impl Authenticator for Counting {
    async fn authenticate(&self, caller: &Caller) -> Result<Identity, AuthenticationError> {
        self.calls.borrow_mut().push(caller.clone());
        Ok(Identity::new("alice", Vec::<String>::new()))
    }
}

/// An authorizer that gives its staged answers in turn and records the space of every call.
/// A call that nothing was staged for fails the test.
#[derive(Default)]
struct Turns {
    answers: Staged<Result<Scope, AuthorizationError>>,
    asked: RefCell<Vec<Option<SpaceName>>>,
}

impl Turns {
    fn new(answers: impl IntoIterator<Item = Result<Scope, AuthorizationError>>) -> Turns {
        Turns {
            answers: RefCell::new(answers.into_iter().collect()),
            asked: RefCell::new(Vec::new()),
        }
    }
}

impl Authorizer for Turns {
    fn check(
        &self,
        _identity: &Identity,
        space: Option<&SpaceName>,
        _needed: AccessLevel,
    ) -> Result<Scope, AuthorizationError> {
        self.asked.borrow_mut().push(space.cloned());
        next(&self.answers, "check")
    }
}

fn space(name: &str) -> SpaceName {
    SpaceName::new(name).unwrap()
}

/// The scope of a reader of these spaces.
fn readers(names: &[&str]) -> Scope {
    Scope::new(
        names
            .iter()
            .map(|name| (space(name), AccessLevel::Reader))
            .collect(),
    )
}

/// The refusal of an authorizer for the space `team`.
fn team_not_visible() -> Result<Scope, AuthorizationError> {
    Err(AuthorizationError::NotVisible { space: team() })
}

/// The parts of a value whose authorizer admits the first call for `team` with this level,
/// refuses the second as not visible, and admits the third again, as a reader (code review 2,
/// P1-2: the check is held in both directions, and for a first level above `reader`).
fn admitted_refused_admitted(first: AccessLevel) -> (Rc<Scripted>, Rc<Counting>, Rc<Turns>) {
    (
        Rc::new(Scripted::default()),
        Rc::new(Counting::default()),
        Rc::new(Turns::new([
            Ok(Scope::new(BTreeMap::from([(team(), first)]))),
            team_not_visible(),
            Ok(readers(&["team"])),
        ])),
    )
}

/// Asserts the second answer of a caller whose level was withdrawn between two calls, and
/// that both interfaces were asked at each of the two calls.
fn assert_refused_at_the_second_call(
    error: &pero_contracts::api::ApiError,
    users: &Counting,
    access: &Turns,
) {
    assert_eq!(error.code, ErrorCode::NotFound);
    assert_eq!(error.message, "no space team is visible to the caller");
    assert_eq!(*users.calls.borrow(), [caller(), caller()]);
    assert_eq!(*access.asked.borrow(), [Some(team()), Some(team())]);
    assert_eq!(access.answers.borrow().len(), 1);
}

/// Asserts, after the third call of a caller that was admitted, refused and admitted again,
/// that both interfaces were asked at each of the three calls.
fn assert_asked_at_each_of_three_calls(users: &Counting, access: &Turns) {
    assert_eq!(*users.calls.borrow(), [caller(), caller(), caller()]);
    assert_eq!(
        *access.asked.borrow(),
        [Some(team()), Some(team()), Some(team())]
    );
    assert!(access.answers.borrow().is_empty());
}

/// Stages the reads of one `run_show` of a run with this status.
fn stage_show(store: &Scripted, status: RunStatus) {
    for _ in 0..2 {
        store
            .states
            .borrow_mut()
            .push_back(Ok(Some(run_state(status))));
    }
    store
        .contexts
        .borrow_mut()
        .push_back(Ok(Some(run_context())));
    store.copies.borrow_mut().push_back(Ok(YAML.to_vec()));
    store.steps.borrow_mut().push_back(Ok(Vec::new()));
}

fn show_request() -> RunShowRequest {
    let run = run();
    RunShowRequest {
        space: run.space,
        workflow: run.workflow,
        run_id: run.run_id,
    }
}

/// Code review 1, P1-1 (fault 174), and code review 2, P1-2 (faults 200, 204, 260, 215 and
/// 216): `run_show` asks both interfaces at every call and remembers neither an admission
/// nor a refusal. A caller that was admitted as an administrator and whose level is then
/// withdrawn is refused, and nothing is read; given a level again, it is answered from the
/// store.
#[tokio::test(flavor = "local")]
async fn p1_1_run_show_checks_the_caller_again_at_every_call() {
    let (store, users, access) = admitted_refused_admitted(AccessLevel::Administrator);
    let queries = RunQueries::new(Rc::clone(&store), Rc::clone(&users), Rc::clone(&access));

    // The reads of the first call alone: a read at the second call finds nothing staged.
    stage_show(&store, RunStatus::Success);
    let first = queries.handle(&caller(), show_request()).await.unwrap();
    assert_eq!(first.run.status, RunStatus::Success);
    assert!(store.states.borrow().is_empty());

    let second = queries.handle(&caller(), show_request()).await.unwrap_err();
    assert_refused_at_the_second_call(&second, &users, &access);

    stage_show(&store, RunStatus::Failed);
    let third = queries.handle(&caller(), show_request()).await.unwrap();
    assert_eq!(third.run.status, RunStatus::Failed);
    assert!(store.states.borrow().is_empty());
    assert!(store.steps.borrow().is_empty());
    assert_asked_at_each_of_three_calls(&users, &access);
}

/// Code review 1, P1-1 (fault 174), and code review 2, P1-2 (faults 200, 204, 260, 215 and
/// 216): `run_log` asks both interfaces at every call and remembers neither an admission nor
/// a refusal. The first admission is that of a member.
#[tokio::test(flavor = "local")]
async fn p1_1_run_log_checks_the_caller_again_at_every_call() {
    let (store, users, access) = admitted_refused_admitted(AccessLevel::Member);
    let staged = |text: &str| RunLogResponse {
        attempt: 1,
        entries: vec![item(text, 0)],
        next: LogPosition::new(45),
        more: false,
        ended: true,
    };
    let queries = RunQueries::new(Rc::clone(&store), Rc::clone(&users), Rc::clone(&access));

    store
        .reads
        .borrow_mut()
        .push_back(Ok(clean(staged("fetching page 1"))));
    let first = queries.handle(&caller(), log_request()).await.unwrap();
    assert_eq!(first, staged("fetching page 1"));
    assert!(store.reads.borrow().is_empty());

    let second = queries.handle(&caller(), log_request()).await.unwrap_err();
    assert_refused_at_the_second_call(&second, &users, &access);

    store
        .reads
        .borrow_mut()
        .push_back(Ok(clean(staged("fetching page 2"))));
    let third = queries.handle(&caller(), log_request()).await.unwrap();
    assert_eq!(third, staged("fetching page 2"));
    assert!(store.reads.borrow().is_empty());
    assert_asked_at_each_of_three_calls(&users, &access);
}

/// Code review 1, P1-1 (fault 175), and code review 2, P1-2 (faults 200, 204, 260 and 215):
/// `run_list` with a named space asks both interfaces at every call and remembers neither an
/// admission nor a refusal.
#[tokio::test(flavor = "local")]
async fn p1_1_run_list_of_a_space_checks_the_caller_again_at_every_call() {
    let (store, users, access) = admitted_refused_admitted(AccessLevel::Reader);
    let queries = RunQueries::new(Rc::clone(&store), Rc::clone(&users), Rc::clone(&access));
    let request = || RunListRequest {
        space: Some(team()),
        ..RunListRequest::default()
    };

    store.pages.borrow_mut().push_back(Ok(empty_page()));
    queries.handle(&caller(), request()).await.unwrap();
    assert!(store.pages.borrow().is_empty());

    let second = queries.handle(&caller(), request()).await.unwrap_err();
    assert_refused_at_the_second_call(&second, &users, &access);
    // The store was asked for the first call alone.
    assert_eq!(store.queries.borrow().len(), 1);

    let page = page_of(3);
    store.pages.borrow_mut().push_back(Ok(RunPage {
        answer: page.clone(),
        ..empty_page()
    }));
    let third = queries.handle(&caller(), request()).await.unwrap();
    assert_eq!(third, page);
    assert_eq!(store.queries.borrow().len(), 2);
    assert_asked_at_each_of_three_calls(&users, &access);
}

/// Code review 1, P1-1 (fault 177), and code review 2, P1-2 (fault 211): `run_list` without
/// a space takes the spaces of the authorizer's answer to this call, never those of an
/// earlier call of the same caller: a space that is withdrawn is gone at the next call, and a
/// space that is given after none is there at the next call.
#[tokio::test(flavor = "local")]
async fn p1_1_run_list_without_a_space_takes_the_spaces_of_each_call() {
    let store = Rc::new(Scripted::default());
    let users = Rc::new(Counting::default());
    let access = Rc::new(Turns::new([
        Ok(readers(&["team", "ops"])),
        Ok(readers(&["ops"])),
        Ok(readers(&[])),
        Ok(readers(&["team"])),
    ]));
    let queries = RunQueries::new(Rc::clone(&store), Rc::clone(&users), Rc::clone(&access));
    for _ in 0..4 {
        store.pages.borrow_mut().push_back(Ok(empty_page()));
        queries
            .handle(&caller(), RunListRequest::default())
            .await
            .unwrap();
    }

    let scopes: Vec<RunScope> = store
        .queries
        .borrow()
        .iter()
        .map(|query| query.scope.clone())
        .collect();
    assert_eq!(
        scopes,
        [
            RunScope::Spaces(BTreeSet::from([space("ops"), space("team")])),
            RunScope::Spaces(BTreeSet::from([space("ops")])),
            RunScope::Spaces(BTreeSet::new()),
            RunScope::Spaces(BTreeSet::from([space("team")])),
        ]
    );
    assert_eq!(
        *users.calls.borrow(),
        [caller(), caller(), caller(), caller()]
    );
    assert_eq!(*access.asked.borrow(), [None, None, None, None]);
    assert!(access.answers.borrow().is_empty());
}

// ---------------------------------------------------------------------------------------
// Code review 1, P2-1: an answer of a part that breaks its contract is sent unchanged
// (L3, R5.6, A8), and a named space is the scope (L1).
// ---------------------------------------------------------------------------------------

/// An answer of a log read with this many lines, the line `n` at the position 45 times `n`,
/// and `next` after the last.
fn log_of(lines: u64) -> RunLogResponse {
    RunLogResponse {
        attempt: 1,
        entries: (0..lines)
            .map(|n| item("fetching page 1", 45 * n))
            .collect(),
        next: LogPosition::new(45 * lines),
        more: false,
        ended: false,
    }
}

/// An answer of a list with this many different runs, and `next` the last of them.
fn page_of(runs: u32) -> RunListResponse {
    let runs: Vec<_> = (0..runs)
        .map(|entropy| {
            let mut summary = pero_contracts::api::RunSummary::new(
                &run_state(RunStatus::Success),
                &run_context(),
            );
            summary.run_id = RunId::new(moment("2026-12-10T03:00:00.000Z"), entropy);
            summary
        })
        .collect();
    RunListResponse {
        next: runs.last().map(pero_contracts::api::RunSummary::run_ref),
        runs,
    }
}

/// Asserts that the value sends this read of the store as its answer, unchanged.
async fn assert_read_is_sent_as_it_is(row: &str, request: RunLogRequest, read: LogRead) {
    let staged = read.answer.clone();
    let store = Rc::new(Scripted::default());
    store.reads.borrow_mut().push_back(Ok(read));
    let answer = value(&store).handle(&caller(), request).await.unwrap();
    assert_eq!(answer.entries.len(), staged.entries.len(), "{row}");
    assert!(answer == staged, "{row}: the answer is not the staged one");
    assert!(store.reads.borrow().is_empty(), "{row}");
}

/// Asserts that the value sends this answer of the store's page as its answer, unchanged.
async fn assert_page_is_sent_as_it_is(row: &str, request: RunListRequest, staged: RunListResponse) {
    let store = Rc::new(Scripted::default());
    store.pages.borrow_mut().push_back(Ok(RunPage {
        answer: staged.clone(),
        ..empty_page()
    }));
    let answer = value(&store).handle(&caller(), request).await.unwrap();
    assert_eq!(answer.runs.len(), staged.runs.len(), "{row}");
    assert!(answer == staged, "{row}: the answer is not the staged one");
    assert!(store.pages.borrow().is_empty(), "{row}");
}

/// Code review 1, P2-1 (fault 119), and code review 2, P2-2 (faults 221, 225) and P3-5
/// (faults 220, 226, 227, 233): a read whose answer has more than a limit allows is sent as
/// it is. The value does not count the entries or their bytes again (A8, R5.6).
#[tokio::test(flavor = "local")]
async fn p2_1_a_log_answer_above_its_limit_is_sent_as_it_is() {
    let limit = NonZeroU32::new(2);
    let from_the_start = || RunLogRequest {
        attempt: Some(1),
        after: Some(LogPosition::new(0)),
        ..log_request()
    };

    // Review 1, fault 119: three entries for the limit 2, from the end and from a position.
    assert_read_is_sent_as_it_is(
        "three entries for the limit 2, from the end",
        RunLogRequest {
            limit,
            ..log_request()
        },
        clean(log_of(3)),
    )
    .await;
    assert_read_is_sent_as_it_is(
        "three entries for the limit 2, from a position",
        RunLogRequest {
            limit,
            ..from_the_start()
        },
        clean(log_of(3)),
    )
    .await;

    // Review 2, P2-2 row 1 (faults 221 and 220): 1001 entries for a request without a limit.
    assert_read_is_sent_as_it_is(
        "1001 entries without a limit, from the end",
        log_request(),
        clean(log_of(1001)),
    )
    .await;
    assert_read_is_sent_as_it_is(
        "1001 entries without a limit, from a position",
        from_the_start(),
        clean(log_of(1001)),
    )
    .await;

    // Review 2, P2-2 row 2 (fault 225): three entries for the byte limit 1.
    assert_read_is_sent_as_it_is(
        "three entries for max_bytes 1",
        RunLogRequest {
            max_bytes: NonZeroU32::new(1),
            ..log_request()
        },
        clean(log_of(3)),
    )
    .await;

    // Review 2, P3-5 (fault 226): above its limit with `more` true.
    let mut more = log_of(3);
    more.more = true;
    assert_read_is_sent_as_it_is(
        "three entries for the limit 2 with more true",
        RunLogRequest {
            limit,
            ..from_the_start()
        },
        clean(more.clone()),
    )
    .await;

    // Review 2, P3-5 (fault 227): a cut read with `after`, above its limit (R5.6, the last
    // sentence).
    assert_read_is_sent_as_it_is(
        "a cut read of three entries for the limit 2, from a position",
        RunLogRequest {
            limit,
            ..from_the_start()
        },
        LogRead {
            answer: more,
            cut: true,
            damaged: DamagedLines::default(),
        },
    )
    .await;

    // Review 2, P3-5 (fault 233): above its limit for a request with a search text.
    assert_read_is_sent_as_it_is(
        "three entries for the limit 2 with a search text",
        RunLogRequest {
            limit,
            search: Some("page".to_owned()),
            ..log_request()
        },
        clean(log_of(3)),
    )
    .await;
}

/// Code review 1, P2-1 (fault 172), and code review 2, P2-2 (fault 232): two entries at one
/// position are both sent, and so is an entry below the `after` of the request.
#[tokio::test(flavor = "local")]
async fn p2_1_two_entries_at_one_position_are_sent_as_they_are() {
    let staged = RunLogResponse {
        attempt: 1,
        entries: vec![
            item("fetching page 1", 45),
            item("fetching page 2", 45),
            item("fetching page 2", 45),
        ],
        next: LogPosition::new(90),
        more: false,
        ended: false,
    };
    let from_45 = || RunLogRequest {
        attempt: Some(1),
        after: Some(LogPosition::new(45)),
        ..log_request()
    };
    assert_read_is_sent_as_it_is(
        "three entries at one position, from the end",
        log_request(),
        clean(staged.clone()),
    )
    .await;
    assert_read_is_sent_as_it_is(
        "three entries at one position, from a position",
        from_45(),
        clean(staged),
    )
    .await;

    // Review 2, P2-2 row 3 (fault 232): an entry at 0 and one at 45 for `after` 45.
    assert_read_is_sent_as_it_is(
        "an entry below after",
        from_45(),
        clean(RunLogResponse {
            attempt: 1,
            entries: vec![item("fetching page 1", 0), item("fetching page 2", 45)],
            next: LogPosition::new(90),
            more: false,
            ended: false,
        }),
    )
    .await;
}

/// Code review 1, P2-1 (fault 170), and code review 2, P2-2 (faults 240, 244) and P3-5
/// (faults 241, 243, 249): a page with more runs than a limit allows, or with one run twice,
/// is sent as it is (L3, A8).
#[tokio::test(flavor = "local")]
async fn p2_1_a_page_above_its_limit_is_sent_as_it_is() {
    let limit = NonZeroU32::new(2);
    let of_team = || RunListRequest {
        space: Some(team()),
        ..RunListRequest::default()
    };

    // Review 1, fault 170: three runs for the limit 2.
    assert_page_is_sent_as_it_is(
        "three runs for the limit 2, of a space",
        RunListRequest { limit, ..of_team() },
        page_of(3),
    )
    .await;

    // Review 2, P2-2 row 4 (faults 240 and 241): 501 runs for a request without a limit.
    assert_page_is_sent_as_it_is("501 runs without a limit", of_team(), page_of(501)).await;

    // Review 2, P2-2 row 5 (fault 244): the same run twice, one after the other.
    let mut twice = page_of(2);
    twice.runs.insert(1, twice.runs[0].clone());
    assert_page_is_sent_as_it_is("one run twice", of_team(), twice).await;

    // Review 2, P3-5 (fault 243): above its limit for a request without a space.
    assert_page_is_sent_as_it_is(
        "three runs for the limit 2, without a space",
        RunListRequest {
            limit,
            ..RunListRequest::default()
        },
        page_of(3),
    )
    .await;

    // Review 2, P3-5 (fault 249): above its limit for a request with a space and a workflow.
    assert_page_is_sent_as_it_is(
        "three runs for the limit 2, of a workflow",
        RunListRequest {
            workflow: Some(run().workflow),
            limit,
            ..of_team()
        },
        page_of(3),
    )
    .await;
}

/// Code review 1, P2-1 (fault 183), and code review 2, P3-6 (faults 252, 254, 255, 256): a
/// request that names a space asks the store for that space alone, whatever the authorizer
/// answers: more spaces than the one that was named, with the named one first, in the middle
/// or last in the order of the set, or another space alone. With a workflow the scope is the
/// workflow of the named space.
#[tokio::test(flavor = "local")]
async fn p2_1_a_named_space_is_the_scope_whatever_the_authorizer_answers() {
    let answers: [&[&str]; 3] = [
        &["team", "ops", "alpha"],
        &["alpha", "team", "zeta"],
        &["ops"],
    ];
    for answered in answers {
        for workflow in [None, Some(run().workflow)] {
            let store = Rc::new(Scripted::default());
            store.pages.borrow_mut().push_back(Ok(empty_page()));
            let access = Rc::new(Turns::new([Ok(readers(answered))]));
            let queries = RunQueries::new(
                Rc::clone(&store),
                Rc::new(Counting::default()),
                Rc::clone(&access),
            );
            let request = RunListRequest {
                space: Some(team()),
                workflow: workflow.clone(),
                ..RunListRequest::default()
            };

            queries.handle(&caller(), request).await.unwrap();
            assert_eq!(*access.asked.borrow(), [Some(team())]);
            let expected = match workflow {
                Some(workflow) => RunScope::Workflow {
                    space: team(),
                    workflow,
                },
                None => RunScope::Spaces(BTreeSet::from([team()])),
            };
            assert_eq!(store.queries.borrow()[0].scope, expected, "{answered:?}");
        }
    }
}
