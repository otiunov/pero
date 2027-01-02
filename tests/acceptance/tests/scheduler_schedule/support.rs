//! The bench of `test-cases.md`, section 2: the store `FS`, the starter `REC`, the entropy
//! source that counts its calls, the spaces, the workflow texts and the moments.
//!
//! Every function here that awaits does so through `within`, so a test that awaits one of
//! them is under the watchdog of the harness as well.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::future::poll_fn;
use std::io;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;
use std::task::{Poll, Waker};

use pero_acceptance::within;
use pero_config::{Config, Environment, SYSTEM_SPACE, Spaces, SystemValues};
use pero_contracts::api::RunRef;
use pero_contracts::state::{
    AcceptedThrough, AcceptedWorkflow, Actor, LastInterval, PausedState, RunContext, RunState,
    RunStatus, StateFile, StepKey, StepResult, StepState, Trigger,
};
use pero_contracts::{
    Interval, ManualClock, RunId, SharedClock, SpaceName, Timestamp, WorkflowName,
};
use pero_scheduler::{DueRun, EntropySource, LoadError, Scheduler, StartRuns, Started};
use pero_state::{
    Acceptance, AcceptedCopy, AttemptFiles, AuditTrail, ChangeWorkflowError, CreateRunError,
    FileStore, NewRun, NewVersion, ReadStateError, ReadWorkflowError, Removal, RunFiles, RunStore,
    StepFiles, StorageError, Take, WorkflowStore, WriteStateError, WriteWorkflowError,
};
use tempfile::TempDir;
use tokio::task::JoinHandle;

// ------------------------------------------------------------------ the workflow texts

/// The schedule line **D** of the test cases.
pub const D: &str = "schedule: {cron: \"0 3 * * *\"}\n";
/// The schedule line **H**.
pub const H: &str = "schedule: {cron: \"0 * * * *\"}\n";
/// The schedule line **D15**.
pub const D15: &str = "schedule: {cron: \"0 15 * * *\"}\n";
/// The schedule line **G**.
pub const G: &str = "schedule: {cron: \"30 2 * * *\"}\n";
/// The schedule line **OFF**.
pub const OFF: &str = "schedule: {cron: \"0 3 * * *\", enabled: false}\n";
/// The schedule line **MARS**.
pub const MARS: &str = "schedule: {cron: \"0 3 * * *\", timezone: Mars/Olympus}\n";
/// The schedule line **WAW**.
pub const WAW: &str = "schedule: {cron: \"0 3 * * *\", timezone: Europe/Warsaw}\n";
/// "No schedule": `WF` without a schedule line.
pub const NO_SCHEDULE: &str = "";
/// The text of the cases 44 and 61 that is no workflow.
pub const NOT_A_WORKFLOW: &str = "not a workflow";

/// `WF(name, lines)` of the test cases. `lines` is empty or ends with a line feed.
pub fn wf(name: &str, lines: &str) -> String {
    format!(
        "format: 1\nname: {name}\ndefaults: {{timeout: 1m}}\n{lines}steps:\n  - {{id: only, run: \"true\"}}\n"
    )
}

// ------------------------------------------------------------------ names and moments

/// A space name.
pub fn space(name: &str) -> SpaceName {
    match SpaceName::new(name) {
        Ok(space) => space,
        Err(error) => panic!("{name:?} is no space name: {error}"),
    }
}

/// A workflow name.
pub fn workflow(name: &str) -> WorkflowName {
    match WorkflowName::new(name) {
        Ok(workflow) => workflow,
        Err(error) => panic!("{name:?} is no workflow name: {error}"),
    }
}

/// A moment from its text.
pub fn ts(text: &str) -> Timestamp {
    match text.parse() {
        Ok(moment) => moment,
        Err(error) => panic!("{text:?} is no timestamp: {error}"),
    }
}

/// `T(d)` of the test cases: `2026-12-<d>T03:00:00.000Z`.
pub fn t(day: u32) -> Timestamp {
    ts(&format!("2026-12-{day:02}T03:00:00.000Z"))
}

/// The interval from one moment to another.
pub fn between(start: Timestamp, end: Timestamp) -> Interval {
    match Interval::new(start, end) {
        Ok(interval) => interval,
        Err(error) => panic!("the interval {start} to {end} is refused: {error}"),
    }
}

/// "An interval `x` to `y`" of the test cases, from the two texts.
pub fn span(start: &str, end: &str) -> Interval {
    between(ts(start), ts(end))
}

/// `I(a, b)` of the test cases: the interval from `T(a)` to `T(b)`.
pub fn i(a: u32, b: u32) -> Interval {
    between(t(a), t(b))
}

/// The user of the cases that need one.
pub fn alice() -> Actor {
    Actor::User {
        name: "alice".to_owned(),
    }
}

/// The address of a run.
pub fn run_ref(space_name: &str, name: &str, run_id: RunId) -> RunRef {
    RunRef {
        space: space(space_name),
        workflow: workflow(name),
        run_id,
    }
}

/// `space/workflow`: how the record of `FS` names a workflow.
pub fn target(space: &SpaceName, workflow: &WorkflowName) -> String {
    format!("{space}/{workflow}")
}

/// `space/workflow/run id`: how the record of `FS` names a run.
pub fn run_target(run: &RunRef) -> String {
    format!("{}/{}/{}", run.space, run.workflow, run.run_id)
}

// ------------------------------------------------------------------ the store FS

/// One call that `FS` saw: the name of the method and what it was about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreCall {
    /// The name of the method of `WorkflowStore` or `RunStore`.
    pub name: &'static str,
    /// The space, `space/workflow` or `space/workflow/run id` of the call; empty for
    /// `active_runs`.
    pub target: String,
}

/// An order to fail a call.
struct FailOrder {
    name: &'static str,
    /// `None`: whatever the call is about.
    target: Option<String>,
    /// The order is used up by the first call that it fails.
    once: bool,
}

/// The calls that a case can tell `FS` to fail.
const CAN_FAIL: [&str; 7] = [
    "accepted_workflow",
    "active_runs",
    "last_interval",
    "run_context",
    "run_state",
    "workflow_names",
    "write_last_interval",
];

/// **FS** of the test cases: it hands every call on to the `FileStore`, keeps the calls by
/// name, and can be told to fail a named call, to answer `None` from `run_state` for a run,
/// or to add an address to the answer of `active_runs`.
///
/// A test gives it to the scheduler and to nothing else, and does its own reads and writes
/// on the `FileStore` directly, so the record holds the calls of the code under test only.
pub struct Fs {
    inner: Rc<FileStore>,
    calls: RefCell<Vec<StoreCall>>,
    orders: RefCell<Vec<FailOrder>>,
    without_state: RefCell<BTreeSet<String>>,
    more_active: RefCell<Vec<RunRef>>,
}

impl Fs {
    fn around(inner: Rc<FileStore>) -> Fs {
        Fs {
            inner,
            calls: RefCell::default(),
            orders: RefCell::default(),
            without_state: RefCell::default(),
            more_active: RefCell::default(),
        }
    }

    fn order(&self, name: &str, target: Option<&str>, once: bool) {
        let Some(name) = CAN_FAIL.iter().find(|known| **known == name) else {
            panic!("the stand-in store cannot fail the call {name}");
        };
        self.orders.borrow_mut().push(FailOrder {
            name,
            target: target.map(str::to_owned),
            once,
        });
    }

    /// Fails every call of this name from now on.
    pub fn fail(&self, name: &str) {
        self.order(name, None, false);
    }

    /// Fails the next call of this name, and that one only.
    pub fn fail_next(&self, name: &str) {
        self.order(name, None, true);
    }

    /// Fails every call of this name that is about this target, from now on.
    pub fn fail_for(&self, name: &str, target: &str) {
        self.order(name, Some(target), false);
    }

    /// Takes back every order to fail a call of this name.
    pub fn lift(&self, name: &str) {
        self.orders.borrow_mut().retain(|order| order.name != name);
    }

    /// Answers `Ok(None)` from `run_state` for this run from now on.
    pub fn no_run_state(&self, run: &RunRef) {
        self.without_state.borrow_mut().insert(run_target(run));
    }

    /// Adds this address to every answer of `active_runs`.
    pub fn add_active(&self, run: RunRef) {
        self.more_active.borrow_mut().push(run);
    }

    /// How many calls the store has seen.
    pub fn seen(&self) -> usize {
        self.calls.borrow().len()
    }

    /// The calls from the position `from` on.
    pub fn since(&self, from: usize) -> Vec<StoreCall> {
        self.calls.borrow()[from..].to_vec()
    }

    /// What the calls of this name were about, in their order.
    pub fn targets_of(&self, name: &str) -> Vec<String> {
        self.targets_since(0, name)
    }

    /// How many calls of this name the store has seen.
    pub fn count_of(&self, name: &str) -> usize {
        self.targets_of(name).len()
    }

    /// What the calls of this name from the position `from` on were about.
    pub fn targets_since(&self, from: usize, name: &str) -> Vec<String> {
        self.calls.borrow()[from..]
            .iter()
            .filter(|call| call.name == name)
            .map(|call| call.target.clone())
            .collect()
    }

    fn note(&self, name: &'static str, target: String) {
        self.calls.borrow_mut().push(StoreCall { name, target });
    }

    /// Whether this call is to fail; an order for the next call only is used up by it.
    fn fails(&self, name: &str, target: &str) -> bool {
        let mut orders = self.orders.borrow_mut();
        let found = orders.iter().position(|order| {
            order.name == name
                && order
                    .target
                    .as_deref()
                    .is_none_or(|wanted| wanted == target)
        });
        match found {
            Some(place) => {
                if orders[place].once {
                    orders.remove(place);
                }
                true
            }
            None => false,
        }
    }
}

/// The error of a call that `FS` was told to fail.
fn told_to_fail(name: &str, target: &str) -> StorageError {
    StorageError::Read {
        path: format!("stand-in://{name}/{target}"),
        source: io::Error::other("the stand-in store was told to fail this call"),
    }
}

impl WorkflowStore for Fs {
    async fn accept_workflow(
        &self,
        new: &NewVersion,
        base_version: Option<u32>,
    ) -> Result<Acceptance, ChangeWorkflowError> {
        self.note("accept_workflow", target(&new.space, &new.workflow));
        self.inner.accept_workflow(new, base_version).await
    }

    async fn remove_workflow(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
        at: Timestamp,
        by: &Actor,
    ) -> Result<Removal, ChangeWorkflowError> {
        self.note("remove_workflow", target(space, workflow));
        self.inner.remove_workflow(space, workflow, at, by).await
    }

    async fn accepted_record(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<Option<AcceptedWorkflow>, ReadWorkflowError> {
        self.note("accepted_record", target(space, workflow));
        self.inner.accepted_record(space, workflow).await
    }

    async fn accepted_workflow(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<Option<AcceptedCopy>, ReadWorkflowError> {
        let about = target(space, workflow);
        self.note("accepted_workflow", about.clone());
        if self.fails("accepted_workflow", &about) {
            return Err(told_to_fail("accepted_workflow", &about).into());
        }
        self.inner.accepted_workflow(space, workflow).await
    }

    async fn workflow_names(&self, space: &SpaceName) -> Result<Vec<WorkflowName>, StorageError> {
        self.note("workflow_names", space.to_string());
        if self.fails("workflow_names", space.as_str()) {
            return Err(told_to_fail("workflow_names", space.as_str()));
        }
        self.inner.workflow_names(space).await
    }

    async fn paused_state(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<Option<PausedState>, ReadWorkflowError> {
        self.note("paused_state", target(space, workflow));
        self.inner.paused_state(space, workflow).await
    }

    async fn write_paused_state(&self, state: &PausedState) -> Result<(), WriteWorkflowError> {
        self.note("write_paused_state", target(&state.space, &state.workflow));
        self.inner.write_paused_state(state).await
    }

    async fn remove_paused_state(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<(), StorageError> {
        self.note("remove_paused_state", target(space, workflow));
        self.inner.remove_paused_state(space, workflow).await
    }

    async fn last_interval(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<Option<LastInterval>, ReadWorkflowError> {
        let about = target(space, workflow);
        self.note("last_interval", about.clone());
        if self.fails("last_interval", &about) {
            return Err(told_to_fail("last_interval", &about).into());
        }
        self.inner.last_interval(space, workflow).await
    }

    async fn write_last_interval(&self, last: &LastInterval) -> Result<(), WriteWorkflowError> {
        let about = target(&last.space, &last.workflow);
        self.note("write_last_interval", about.clone());
        if self.fails("write_last_interval", &about) {
            return Err(told_to_fail("write_last_interval", &about).into());
        }
        self.inner.write_last_interval(last).await
    }

    async fn remove_last_interval(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<(), StorageError> {
        self.note("remove_last_interval", target(space, workflow));
        self.inner.remove_last_interval(space, workflow).await
    }

    async fn audit_trail(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<AuditTrail, StorageError> {
        self.note("audit_trail", target(space, workflow));
        self.inner.audit_trail(space, workflow).await
    }
}

impl RunStore for Fs {
    async fn create_run(&self, new: &NewRun) -> Result<(), CreateRunError> {
        self.note("create_run", run_target(&new.run_ref()));
        self.inner.create_run(new).await
    }

    async fn write_run_state(&self, state: &RunState) -> Result<(), WriteStateError> {
        self.note(
            "write_run_state",
            format!("{}/{}/{}", state.space, state.workflow, state.run_id),
        );
        self.inner.write_run_state(state).await
    }

    async fn write_step_state(
        &self,
        run: &RunRef,
        state: &StepState,
    ) -> Result<(), WriteStateError> {
        self.note("write_step_state", run_target(run));
        self.inner.write_step_state(run, state).await
    }

    async fn run_state(&self, run: &RunRef) -> Result<Option<RunState>, ReadStateError> {
        let about = run_target(run);
        self.note("run_state", about.clone());
        if self.fails("run_state", &about) {
            return Err(told_to_fail("run_state", &about).into());
        }
        if self.without_state.borrow().contains(&about) {
            return Ok(None);
        }
        self.inner.run_state(run).await
    }

    async fn run_context(&self, run: &RunRef) -> Result<Option<RunContext>, ReadStateError> {
        let about = run_target(run);
        self.note("run_context", about.clone());
        if self.fails("run_context", &about) {
            return Err(told_to_fail("run_context", &about).into());
        }
        self.inner.run_context(run).await
    }

    async fn workflow_copy(&self, context: &RunContext) -> Result<Vec<u8>, ReadStateError> {
        self.note(
            "workflow_copy",
            format!("{}/{}/{}", context.space, context.workflow, context.run_id),
        );
        self.inner.workflow_copy(context).await
    }

    async fn step_state(
        &self,
        run: &RunRef,
        step: &StepKey,
    ) -> Result<Option<StepState>, ReadStateError> {
        self.note("step_state", run_target(run));
        self.inner.step_state(run, step).await
    }

    async fn step_states(&self, run: &RunRef) -> Result<Vec<StepState>, ReadStateError> {
        self.note("step_states", run_target(run));
        self.inner.step_states(run).await
    }

    async fn step_result(
        &self,
        run: &RunRef,
        step: &StepKey,
        attempt: u32,
    ) -> Result<Option<StepResult>, ReadStateError> {
        self.note("step_result", run_target(run));
        self.inner.step_result(run, step, attempt).await
    }

    async fn active_runs(&self) -> Result<Vec<RunRef>, StorageError> {
        self.note("active_runs", String::new());
        if self.fails("active_runs", "") {
            return Err(told_to_fail("active_runs", ""));
        }
        let mut runs = self.inner.active_runs().await?;
        runs.extend(self.more_active.borrow().iter().cloned());
        runs.sort_by(RunRef::list_order);
        Ok(runs)
    }

    async fn take_run(&self, run: &RunRef) -> Result<Take, StorageError> {
        self.note("take_run", run_target(run));
        self.inner.take_run(run).await
    }

    fn run_files(&self, run: &RunRef) -> RunFiles {
        self.inner.run_files(run)
    }

    fn step_files(&self, run: &RunRef, step: &StepKey) -> StepFiles {
        self.inner.step_files(run, step)
    }

    fn attempt_files(&self, run: &RunRef, step: &StepKey, attempt: u32) -> AttemptFiles {
        self.inner.attempt_files(run, step, attempt)
    }
}

// ------------------------------------------------------------------ the starter REC

/// One recorded call of `REC::start_scheduled`: "a call" of the test cases.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Start {
    /// The due run as it was handed over.
    pub due: DueRun,
    /// The entropy that came with it.
    pub entropy: u32,
}

impl Start {
    /// `space/workflow` of the call.
    pub fn of(&self) -> String {
        target(&self.due.space, &self.due.workflow)
    }
}

/// What `REC` answers for a workflow when the case tells it to answer something else than a
/// run.
#[derive(Clone, Copy)]
enum Told {
    Skipped,
    Error,
}

/// The error that `REC` answers with when a case tells it to.
#[derive(Debug)]
pub struct RecError {
    of: String,
}

impl fmt::Display for RecError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "the stand-in starter was told to fail the start of {}",
            self.of
        )
    }
}

impl std::error::Error for RecError {}

/// **REC** of the test cases: it records every `DueRun` with its entropy, in order, and
/// answers `Started::Run` with the run id of the fire time and the entropy, without creating
/// anything, unless the case tells it to answer `Started::Skipped` or an error for a
/// workflow. A case can tell it to wait inside `start_scheduled`, after it has recorded the
/// call, until the case lets it go.
#[derive(Default)]
pub struct Rec {
    calls: RefCell<Vec<Start>>,
    told: RefCell<BTreeMap<String, Told>>,
    waits: Cell<bool>,
    /// The calls that wait inside `start_scheduled`.
    held: RefCell<Vec<Waker>>,
    /// The tests that wait for a call.
    watchers: RefCell<Vec<Waker>>,
}

impl Rec {
    /// Every call so far, in order.
    pub fn calls(&self) -> Vec<Start> {
        self.calls.borrow().clone()
    }

    /// How many calls there were so far.
    pub fn count(&self) -> usize {
        self.calls.borrow().len()
    }

    /// The calls from the position `from` on.
    pub fn since(&self, from: usize) -> Vec<Start> {
        self.calls.borrow()[from..].to_vec()
    }

    /// Answers `Started::Skipped` for this workflow from now on.
    pub fn skip(&self, space_name: &str, name: &str) {
        self.told
            .borrow_mut()
            .insert(format!("{space_name}/{name}"), Told::Skipped);
    }

    /// Answers an error for this workflow from now on.
    pub fn fail(&self, space_name: &str, name: &str) {
        self.told
            .borrow_mut()
            .insert(format!("{space_name}/{name}"), Told::Error);
    }

    /// Answers well again for this workflow.
    pub fn well(&self, space_name: &str, name: &str) {
        self.told
            .borrow_mut()
            .remove(&format!("{space_name}/{name}"));
    }

    /// Waits inside `start_scheduled` from now on, until `let_go`.
    pub fn wait(&self) {
        self.waits.set(true);
    }

    /// Ends every wait inside `start_scheduled`, and waits in no later call.
    pub fn let_go(&self) {
        self.waits.set(false);
        let held: Vec<Waker> = self.held.borrow_mut().drain(..).collect();
        for waker in held {
            waker.wake();
        }
    }

    /// Completes when `REC` has had `count` calls: "wait until REC has its call".
    pub async fn called(&self, count: usize) {
        let calls = poll_fn(|context| {
            if self.calls.borrow().len() >= count {
                return Poll::Ready(());
            }
            self.watchers.borrow_mut().push(context.waker().clone());
            Poll::Pending
        });
        within("a call of the stand-in starter", calls).await;
    }
}

impl StartRuns for Rec {
    type Error = RecError;

    async fn start_scheduled(&self, due: &DueRun, entropy: u32) -> Result<Started, RecError> {
        self.calls.borrow_mut().push(Start {
            due: due.clone(),
            entropy,
        });
        let watchers: Vec<Waker> = self.watchers.borrow_mut().drain(..).collect();
        for waker in watchers {
            waker.wake();
        }
        poll_fn(|context| {
            if !self.waits.get() {
                return Poll::Ready(());
            }
            self.held.borrow_mut().push(context.waker().clone());
            Poll::Pending
        })
        .await;
        let of = target(&due.space, &due.workflow);
        let told = self.told.borrow().get(&of).copied();
        match told {
            Some(Told::Skipped) => Ok(Started::Skipped),
            Some(Told::Error) => Err(RecError { of }),
            None => Ok(Started::Run(RunRef {
                space: due.space.clone(),
                workflow: due.workflow.clone(),
                run_id: RunId::new(due.scheduled_for, entropy),
            })),
        }
    }
}

// ------------------------------------------------------------------ the entropy

/// The entropy source of the test cases: it gives 7, 8, 9 and so on, and a test can ask how
/// often it was called.
#[derive(Clone, Default)]
pub struct Entropy {
    calls: Rc<Cell<u32>>,
}

impl Entropy {
    /// The source as the scheduler takes it.
    pub fn source(&self) -> EntropySource {
        let calls = Rc::clone(&self.calls);
        Box::new(move || {
            let before = calls.get();
            calls.set(before + 1);
            7 + before
        })
    }

    /// How often the source was called.
    pub fn calls(&self) -> u32 {
        self.calls.get()
    }
}

// ------------------------------------------------------------------ the spaces

/// The space file of `team`: zone `UTC`, schedules on.
pub const TEAM_FILE: &str = "timezone = \"UTC\"\nschedules_on = true\n";
/// The space file of `waw`: zone `Europe/Warsaw`, schedules on.
pub const WAW_FILE: &str = "timezone = \"Europe/Warsaw\"\nschedules_on = true\n";
/// The space file of `quiet`: zone `UTC`, schedules off.
pub const QUIET_FILE: &str = "timezone = \"UTC\"\nschedules_on = false\n";
/// The space file of a space `team` whose schedules are off (case 39).
pub const TEAM_OFF_FILE: &str = "timezone = \"UTC\"\nschedules_on = false\n";

fn create_folder(path: &str) {
    if let Err(error) = fs::create_dir_all(path) {
        panic!("cannot create the folder {path}: {error}");
    }
}

fn write_file(path: &str, text: &str) {
    if let Err(error) = fs::write(path, text) {
        panic!("cannot write the file {path}: {error}");
    }
}

/// What a case says about one space: its zone and whether its schedules are on.
pub fn zone_and_default(spaces: &Spaces, name: &str) -> (String, bool) {
    match spaces.get(&space(name)) {
        Some(found) => (found.timezone().to_owned(), found.schedules_on()),
        None => panic!("the spaces of the case have no space {name}"),
    }
}

// ------------------------------------------------------------------ the bench

/// One store in a temporary folder with its clock and its spaces.
pub struct Bench {
    /// The canonical path of the temporary folder.
    pub root: String,
    /// The `FileStore`: the hands of the test.
    pub files: Rc<FileStore>,
    /// **FS** around it: the store of the scheduler.
    pub fs: Rc<Fs>,
    /// The spaces of the case.
    pub spaces: Rc<Spaces>,
    /// The clock of the case.
    pub clock: Arc<ManualClock>,
    // Dropping it removes the folder, so it comes last.
    _folder: TempDir,
}

impl Bench {
    /// The bench of section 2 with the clock at `now`: the spaces `team` (zone `UTC`,
    /// schedules on), `waw` (zone `Europe/Warsaw`, schedules on) and `quiet` (zone `UTC`,
    /// schedules off), read from configuration files whose main file is empty.
    pub fn new(now: Timestamp) -> Bench {
        let bench = Bench::with_spaces(
            now,
            "",
            &[
                ("team", TEAM_FILE),
                ("waw", WAW_FILE),
                ("quiet", QUIET_FILE),
            ],
        );
        let names: Vec<&str> = bench
            .spaces
            .all()
            .iter()
            .map(|found| found.name().as_str())
            .collect();
        assert_eq!(names, ["quiet", "team", "waw"], "the spaces of the bench");
        assert_eq!(
            zone_and_default(&bench.spaces, "team"),
            ("UTC".to_owned(), true)
        );
        assert_eq!(
            zone_and_default(&bench.spaces, "waw"),
            ("Europe/Warsaw".to_owned(), true)
        );
        assert_eq!(
            zone_and_default(&bench.spaces, "quiet"),
            ("UTC".to_owned(), false)
        );
        bench
    }

    /// A bench whose spaces are read from this main file and these space files.
    pub fn with_spaces(now: Timestamp, main: &str, space_files: &[(&str, &str)]) -> Bench {
        let folder = match tempfile::tempdir() {
            Ok(folder) => folder,
            Err(error) => panic!("cannot create the temporary folder of the bench: {error}"),
        };
        let root = match folder.path().canonicalize() {
            Ok(root) => root,
            Err(error) => panic!("cannot resolve the temporary folder: {error}"),
        };
        let Some(root) = root.to_str().map(str::to_owned) else {
            panic!("the temporary folder {} is not UTF-8", root.display());
        };
        create_folder(&format!("{root}/spaces"));
        create_folder(&format!("{root}/apps"));
        let (_, spaces) = read_spaces(&root, "conf", main, space_files);
        let files = match FileStore::new(format!("{root}/data")) {
            Ok(files) => Rc::new(files),
            Err(error) => panic!("the data root of the bench is refused: {error:?}"),
        };
        Bench {
            fs: Rc::new(Fs::around(Rc::clone(&files))),
            files,
            spaces: Rc::new(spaces),
            clock: Arc::new(ManualClock::new(now)),
            root,
            _folder: folder,
        }
    }

    /// The bench of case 3: the configuration of the daemon has `schedules_on = false` and
    /// the zone `UTC`; the spaces are `team`, which inherits both, and the system space,
    /// added with `Spaces::add_system`.
    pub fn with_system_space(now: Timestamp) -> Bench {
        let mut bench = Bench::with_spaces(now, "", &[]);
        let main = "timezone = \"UTC\"\nschedules_on = false\n";
        let (config, mut spaces) = read_spaces(&bench.root, "conf-system", main, &[("team", "")]);
        assert!(
            !config.schedules_on(),
            "the setting schedules_on of the daemon is off in this case"
        );
        if let Err(error) =
            spaces.add_system(&space(SYSTEM_SPACE), &config, &SystemValues::default())
        {
            panic!("the system space is refused: {error:?}");
        }
        bench.spaces = Rc::new(spaces);
        bench
    }

    /// Other spaces over the same store, read from configuration files of their own in the
    /// folder `conf` below the root of the bench.
    pub fn other_spaces(&self, conf: &str, main: &str, space_files: &[(&str, &str)]) -> Rc<Spaces> {
        Rc::new(read_spaces(&self.root, conf, main, space_files).1)
    }

    /// The data root.
    pub fn data_root(&self) -> String {
        format!("{}/data", self.root)
    }

    /// Sets the clock.
    pub fn set(&self, now: Timestamp) {
        self.clock.set(now);
    }

    /// The time of the clock.
    pub fn now(&self) -> Timestamp {
        pero_contracts::Clock::now(&*self.clock)
    }

    /// The clock as the scheduler and the engine take it.
    pub fn shared_clock(&self) -> SharedClock {
        self.clock.clone()
    }

    // -------------------------------------------------------------- what a case puts there

    /// "Accepted": hands this text to `WorkflowStore::accept_workflow` without a base
    /// version, as the workflow `name` of the space.
    pub async fn accept_text(&self, space_name: &str, name: &str, text: &str) {
        let new = NewVersion {
            space: space(space_name),
            workflow: workflow(name),
            yaml: text.to_owned(),
            accepted_at: self.now(),
            accepted_by: Actor::Daemon,
            through: AcceptedThrough::Reload,
            source_root: None,
            source_file: None,
        };
        let accepted = within(
            "the acceptance of a workflow",
            self.files.accept_workflow(&new, None),
        )
        .await;
        if let Err(error) = accepted {
            panic!("the store refuses the workflow {space_name}/{name}: {error:?}");
        }
    }

    /// Accepts `WF(name, lines)` in the space.
    pub async fn accept(&self, space_name: &str, name: &str, lines: &str) {
        self.accept_text(space_name, name, &wf(name, lines)).await;
    }

    /// Puts the file of a workflow there, with `write_last_interval`.
    pub async fn put_file(&self, space_name: &str, name: &str, interval: Interval) {
        let last = LastInterval {
            format: LastInterval::FORMAT,
            space: space(space_name),
            workflow: workflow(name),
            interval,
        };
        let written = within(
            "the write of a last interval",
            self.files.write_last_interval(&last),
        )
        .await;
        if let Err(error) = written {
            panic!("the store refuses the file of {space_name}/{name}: {error:?}");
        }
    }

    /// "The file" of a workflow, read with `WorkflowStore::last_interval`: its interval, or
    /// `None` when there is no file. A file that is there names the format, the space and
    /// the workflow (S13).
    pub async fn file(&self, space_name: &str, name: &str) -> Option<Interval> {
        let read = within(
            "the read of a last interval",
            self.files
                .last_interval(&space(space_name), &workflow(name)),
        )
        .await;
        let last = match read {
            Ok(last) => last?,
            Err(error) => panic!("the file of {space_name}/{name} cannot be read: {error:?}"),
        };
        assert_eq!(
            last,
            LastInterval {
                format: LastInterval::FORMAT,
                space: space(space_name),
                workflow: workflow(name),
                interval: last.interval,
            },
            "the file of {space_name}/{name}"
        );
        Some(last.interval)
    }

    /// Puts a paused state there, with `write_paused_state`, and answers with the document.
    pub async fn pause(&self, space_name: &str, name: &str, paused: bool) -> PausedState {
        let state = PausedState {
            format: PausedState::FORMAT,
            space: space(space_name),
            workflow: workflow(name),
            paused,
            changed_at: self.now(),
            changed_by: alice(),
        };
        let written = within(
            "the write of a paused state",
            self.files.write_paused_state(&state),
        )
        .await;
        if let Err(error) = written {
            panic!("the store refuses the paused state of {space_name}/{name}: {error:?}");
        }
        state
    }

    /// The paused state of a workflow as the store holds it.
    pub async fn paused_state(&self, space_name: &str, name: &str) -> Option<PausedState> {
        let read = within(
            "the read of a paused state",
            self.files.paused_state(&space(space_name), &workflow(name)),
        )
        .await;
        match read {
            Ok(state) => state,
            Err(error) => {
                panic!("the paused state of {space_name}/{name} cannot be read: {error:?}")
            }
        }
    }

    /// `WorkflowStore::remove_workflow` for this workflow, which must exist.
    pub async fn remove(&self, space_name: &str, name: &str) {
        let removed = within(
            "the removal of a workflow",
            self.files
                .remove_workflow(&space(space_name), &workflow(name), self.now(), &alice()),
        )
        .await;
        match removed {
            Ok(Removal::Removed(_)) => {}
            other => panic!("the workflow {space_name}/{name} was not removed: {other:?}"),
        }
    }

    /// An active run of an accepted workflow, created with `RunStore::create_run` and not
    /// finished: its id is `RunId::new(started_at, 7)`, and its context has this trigger,
    /// this actor and this interval.
    pub async fn active_run(
        &self,
        space_name: &str,
        name: &str,
        started_at: Timestamp,
        trigger: Trigger,
        started_by: Actor,
        interval: Interval,
    ) -> RunRef {
        let read = within(
            "the read of an accepted copy",
            self.files
                .accepted_workflow(&space(space_name), &workflow(name)),
        )
        .await;
        let copy = match read {
            Ok(Some(copy)) => copy,
            other => panic!("the workflow {space_name}/{name} is not accepted: {other:?}"),
        };
        let run = run_ref(space_name, name, RunId::new(started_at, 7));
        let new = NewRun {
            state: RunState {
                format: RunState::FORMAT,
                run_id: run.run_id.clone(),
                space: run.space.clone(),
                workflow: run.workflow.clone(),
                status: RunStatus::Running,
                started_at,
                ended_at: None,
                requests: Vec::new(),
            },
            context: RunContext {
                format: RunContext::FORMAT,
                run_id: run.run_id.clone(),
                space: run.space.clone(),
                workflow: run.workflow.clone(),
                workflow_version: copy.record.version,
                workflow_hash: copy.record.hash,
                trigger,
                started_by,
                started_at,
                interval,
                run_attempt: 1,
                params: BTreeMap::new(),
                overridden: BTreeSet::new(),
                vars: BTreeMap::new(),
                source_root: None,
            },
            workflow: copy.yaml.into_bytes(),
            steps: Vec::new(),
        };
        let created = within("the creation of a run", self.files.create_run(&new)).await;
        if let Err(error) = created {
            panic!("the store refuses the run of {space_name}/{name}: {error:?}");
        }
        run
    }

    /// An active scheduled run of an accepted workflow for the fire time `T(day)`: its
    /// context has `trigger: schedule` with `scheduled_for: T(day)`, `started_by: daemon` and
    /// `interval: I(day - 1, day)`.
    pub async fn scheduled_run(&self, space_name: &str, name: &str, day: u32) -> RunRef {
        self.active_run(
            space_name,
            name,
            t(day),
            Trigger::Schedule {
                scheduled_for: t(day),
            },
            Actor::Daemon,
            i(day - 1, day),
        )
        .await
    }

    /// "The run `X(d)`" of section 5: an active scheduled run of `team/daily` for `T(d)`.
    pub async fn x(&self, day: u32) -> RunRef {
        self.scheduled_run("team", "daily", day).await
    }

    /// The runs that have a marker, as the `FileStore` lists them.
    pub async fn active_runs(&self) -> Vec<RunRef> {
        match within("the list of the active runs", self.files.active_runs()).await {
            Ok(runs) => runs,
            Err(error) => panic!("the active runs cannot be listed: {error:?}"),
        }
    }

    /// The context of a run, which must be there.
    pub async fn context(&self, run: &RunRef) -> RunContext {
        match within("the read of a run context", self.files.run_context(run)).await {
            Ok(Some(context)) => context,
            other => panic!("the run {run:?} has no context that reads: {other:?}"),
        }
    }

    // -------------------------------------------------------------- the scheduler

    /// `Scheduler::load` over `FS` with the spaces of the bench, this starter and this
    /// entropy source.
    pub async fn try_load<R: StartRuns + 'static>(
        &self,
        spaces: &Rc<Spaces>,
        starter: &Rc<R>,
        entropy: &Entropy,
    ) -> Result<Scheduler<Fs, R>, LoadError> {
        within(
            "the load of the scheduler",
            Scheduler::load(
                Rc::clone(&self.fs),
                Rc::clone(spaces),
                Rc::clone(starter),
                self.shared_clock(),
                entropy.source(),
            ),
        )
        .await
    }

    /// `load` with this starter, which the case expects to answer `Ok`.
    pub async fn load_over<R: StartRuns + 'static>(
        &self,
        spaces: &Rc<Spaces>,
        starter: &Rc<R>,
        entropy: &Entropy,
    ) -> Rc<Scheduler<Fs, R>> {
        match self.try_load(spaces, starter, entropy).await {
            Ok(scheduler) => Rc::new(scheduler),
            Err(error) => panic!("Scheduler::load answered with an error: {error:?}"),
        }
    }

    /// "A new scheduler": `Scheduler::load` over the same store, with a new `REC` and a new
    /// entropy source, as after a restart. It is not released.
    pub async fn load(&self) -> Session {
        self.load_with(&self.spaces).await
    }

    /// A new scheduler with other spaces than those of the bench.
    pub async fn load_with(&self, spaces: &Rc<Spaces>) -> Session {
        let rec = Rc::new(Rec::default());
        let entropy = Entropy::default();
        let scheduler = self.load_over(spaces, &rec, &entropy).await;
        Session {
            scheduler,
            rec,
            entropy,
        }
    }

    /// A new scheduler that is released.
    pub async fn released(&self) -> Session {
        let session = self.load().await;
        session.scheduler.release();
        session
    }
}

/// `Config::load` and `Spaces::load` for a main file and space files that are written to
/// the folder `conf` below `root`. The three roots are below `root` as well.
fn read_spaces(
    root: &str,
    conf: &str,
    main: &str,
    space_files: &[(&str, &str)],
) -> (Config, Spaces) {
    create_folder(&format!("{root}/{conf}/spaces.d"));
    let main_file = format!("{root}/{conf}/pero.toml");
    write_file(&main_file, main);
    for (name, text) in space_files {
        write_file(&format!("{root}/{conf}/spaces.d/{name}.toml"), text);
    }
    let environment = Environment::new([
        ("PERO_DAEMON_SPACES_ROOT", format!("{root}/spaces")),
        ("PERO_DAEMON_APPS_ROOT", format!("{root}/apps")),
        ("PERO_DAEMON_DATA_ROOT", format!("{root}/data")),
    ]);
    let config = match Config::load(Some(Path::new(&main_file)), &environment) {
        Ok(config) => config,
        Err(error) => panic!("the configuration of the bench is refused: {error:?}"),
    };
    let spaces = match Spaces::load(&config) {
        Ok(spaces) => spaces,
        Err(error) => panic!(
            "the spaces of the bench are refused: {error:?}; the acceptance tests of \
             210-scheduler-schedule need the time zone database of the system with the zone \
             Europe/Warsaw, on Linux from the package tzdata"
        ),
    };
    (config, spaces)
}

/// `turn` of a scheduler, under the watchdog.
pub async fn turn<R: StartRuns + 'static>(scheduler: &Scheduler<Fs, R>) -> Option<Timestamp> {
    within("a turn of the scheduler", scheduler.turn()).await
}

/// Lets the runtime run the other tasks of the test: some calls of
/// `tokio::task::yield_now`. Where a case says that something does not happen, this only
/// gives a wrong scheduler room to do it.
pub async fn let_run() {
    for _ in 0..8 {
        tokio::task::yield_now().await;
    }
}

/// A scheduler over `FS` with its `REC` and its entropy source.
pub struct Session {
    pub scheduler: Rc<Scheduler<Fs, Rec>>,
    pub rec: Rc<Rec>,
    pub entropy: Entropy,
}

impl Session {
    /// One turn, under the watchdog.
    pub async fn turn(&self) -> Option<Timestamp> {
        turn(&self.scheduler).await
    }

    /// `Scheduler::changed` for this workflow.
    pub fn changed(&self, space_name: &str, name: &str) {
        self.scheduler.changed(&space(space_name), &workflow(name));
    }

    /// `Scheduler::next_fire_of` for this workflow.
    pub fn next_fire_of(&self, space_name: &str, name: &str) -> Option<Timestamp> {
        self.scheduler
            .next_fire_of(&space(space_name), &workflow(name))
    }

    /// "With `run`, started with `spawn_local`".
    pub fn spawn_run(&self) -> JoinHandle<()> {
        let scheduler = Rc::clone(&self.scheduler);
        tokio::task::spawn_local(async move { scheduler.run().await })
    }

    /// A turn in a task of its own, started with `spawn_local`.
    pub fn spawn_turn(&self) -> JoinHandle<Option<Timestamp>> {
        let scheduler = Rc::clone(&self.scheduler);
        tokio::task::spawn_local(async move { scheduler.turn().await })
    }
}

/// What one turn did: its answer, and the calls of `REC` that it added.
pub struct Turned {
    pub answer: Option<Timestamp>,
    pub calls: Vec<Start>,
}

impl Turned {
    /// The one call of the turn. Fails unless the turn made exactly one.
    pub fn one(&self) -> &Start {
        assert_eq!(
            self.calls.len(),
            1,
            "expected exactly one call in the turn, got {:?}",
            self.calls
        );
        &self.calls[0]
    }
}

impl Session {
    /// One turn at the present time of the clock, with the calls that it added.
    pub async fn turned(&self) -> Turned {
        let before = self.rec.count();
        let answer = self.turn().await;
        Turned {
            answer,
            calls: self.rec.since(before),
        }
    }
}

impl Bench {
    /// "Clock to `now`, `turn`".
    pub async fn turn_at(&self, session: &Session, now: Timestamp) -> Turned {
        self.set(now);
        session.turned().await
    }
}

/// The clock of case 1.
pub fn noon_24() -> Timestamp {
    ts("2026-12-24T12:00:00.000Z")
}

/// The start of case 1: `team/daily` is `WF(daily, D)`, accepted, with no paused state and
/// no file, and the clock is at `2026-12-24T12:00:00.000Z`.
pub async fn case_1_start() -> Bench {
    let bench = Bench::new(noon_24());
    bench.accept("team", "daily", D).await;
    bench
}

/// "Case 1 after `load`": the scheduler is not released.
pub async fn case_1() -> (Bench, Session) {
    let bench = case_1_start().await;
    let session = bench.load().await;
    (bench, session)
}

/// "Case 1 after `load`, released".
pub async fn case_1_released() -> (Bench, Session) {
    let (bench, session) = case_1().await;
    session.scheduler.release();
    (bench, session)
}

/// `ManualClock::wait_for_pending(count)`, under the watchdog.
pub async fn pending(clock: &ManualClock, count: usize) {
    within(
        "a pending sleep of the clock",
        clock.wait_for_pending(count),
    )
    .await;
}

/// The answer of a task that a test started, under the watchdog.
pub async fn joined<T>(what: &str, task: JoinHandle<T>) -> T {
    match within(what, task).await {
        Ok(answer) => answer,
        Err(error) => panic!("the task of {what} failed: {error}"),
    }
}
