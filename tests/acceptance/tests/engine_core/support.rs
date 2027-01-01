//! The fixture of `test-cases.md` and the stand-ins of the specification, section 9.3: a
//! store that records, a launcher, a secrets provider and a gate. All of them append to one
//! list of events, so a test can assert the order of everything that happened.
//!
//! Every function here that awaits does so through `within` (H2), so a test that awaits one
//! of them is under the watchdog as well.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::future::poll_fn;
use std::io;
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::ExitStatus;
use std::rc::Rc;
use std::sync::Arc;
use std::task::{Poll, Waker};

use pero_acceptance::{t0, within};
use pero_config::{Config, Environment, SecretProvider, SecretValue, SecretsError, Spaces};
use pero_contracts::api::RunRef;
use pero_contracts::state::{
    AcceptedThrough, AcceptedWorkflow, Actor, Attempt, Exit, Invocation, LastInterval, PausedState,
    ProcessRef, RunContext, RunState, RunStatus, StateFile, StepKey, StepResult, StepState,
    StepStatus, Trigger,
};
use pero_contracts::workflow::{PoolName, SecretName, Workflow};
use pero_contracts::{
    ContentHash, Duration, Interval, ManualClock, RunId, SharedClock, SpaceName, StepId, Timestamp,
    WorkflowName,
};
use pero_engine::{
    Engine, EngineSettings, Gate, RunError, RunStart, StartRunError, StartedAttempt, StartedRun,
    StepLaunch, StepLauncher, StopFn,
};
use pero_state::{
    Acceptance, AcceptedCopy, AttemptFiles, AuditTrail, ChangeWorkflowError, CreateRunError,
    FileStore, NewRun, NewVersion, ReadStateError, ReadWorkflowError, Removal, RunFiles, RunStore,
    StepFiles, StorageError, Take, WorkflowStore, WriteStateError, WriteWorkflowError,
};
use pero_wrapper::{StartError, StopRequest, WaitError};
use tempfile::TempDir;

// ------------------------------------------------------------------ the workflow texts

/// `HEAD` of the test cases.
pub const HEAD: &str = "format: 1\nname: w\ndefaults: {timeout: 1m}\n";

/// `ONE` of the test cases.
pub const ONE: &str = "steps:\n  - {id: a, run: echo a}\n";

/// `PAR` of the test cases.
pub const PAR: &str =
    "steps:\n  - {id: a, run: echo a}\n  - {id: b, run: echo b}\n  - {id: c, run: echo c}\n";

/// `CHAIN` of the test cases.
pub const CHAIN: &str = "steps:\n  - {id: a, run: echo a}\n  - {id: b, run: echo b, needs: [a]}\n  - {id: c, run: echo c, needs: [b]}\n";

/// `DIAMOND` of the test cases.
pub const DIAMOND: &str = "steps:\n  - {id: a, run: echo a}\n  - {id: b, run: echo b, needs: [a]}\n  - {id: c, run: echo c}\n  - {id: d, run: echo d, needs: [b, c]}\n";

/// `JOIN` of the test cases.
pub const JOIN: &str = "steps:\n  - {id: a, run: echo a}\n  - {id: b, run: echo b}\n  - {id: c, run: echo c, needs: [a, b]}\n";

/// `FORK` of the test cases.
pub const FORK: &str = "steps:\n  - {id: a, run: echo a}\n  - {id: b, run: echo b}\n  - {id: c, run: echo c, needs: [b]}\n";

/// `PARAMS` of the test cases.
pub const PARAMS: &str = "params:\n  region: {type: string, default: eu}\n  limit: {type: number, default: 3}\n  full: {type: bool, default: false}\nsteps:\n  - {id: a, run: echo a}\n";

/// `SECRET` of the test cases.
pub const SECRET: &str =
    "steps:\n  - {id: a, run: echo a, secrets: [TOKEN, API_KEY]}\n  - {id: b, run: echo b}\n";

/// `POOL` of the test cases.
pub const POOL: &str = "steps:\n  - {id: a, run: echo a, pool: db}\n  - {id: b, run: echo b}\n  - {id: c, run: echo c}\n";

/// `LIMITS` of the test cases.
pub const LIMITS: &str =
    "steps:\n  - {id: a, run: echo a, timeout: 5m, grace: 10s}\n  - {id: b, run: echo b}\n";

/// `RESERVED` of the test cases.
pub const RESERVED: &str =
    "steps:\n  - {id: a, run: echo a, secrets: [TOKEN, PERO_RUN_ID, PATH]}\n";

/// `TEXT` of the test cases: `\t` is the two characters of the YAML escape.
pub const TEXT: &str = "steps:\n  - id: a\n    run: \"printf 'a\\tb'; echo ü\"\n";

/// `WD(x)` of the test cases.
pub fn wd(x: &str) -> String {
    format!(
        "steps:\n  - {{id: a, run: echo a, workdir: {x}}}\n  - {{id: b, run: echo b, needs: [a]}}\n"
    )
}

/// The whole workflow text of a case: `HEAD` followed by `body`.
pub fn text(body: &str) -> String {
    format!("{HEAD}{body}")
}

/// `HASH` of the test cases, for the workflow text `HEAD` + `body`.
pub fn hash(body: &str) -> ContentHash {
    ContentHash::of(text(body).as_bytes())
}

/// The workflow that `pero_workflow::check_bytes` reads from `HEAD` + `body`.
pub fn workflow_of(body: &str) -> Workflow {
    match pero_workflow::check_bytes(text(body).as_bytes()).result {
        Ok(workflow) => workflow,
        Err(error) => panic!("the workflow text of the case does not pass the check: {error}"),
    }
}

// ------------------------------------------------------------------ names and times

/// The two secret values of the cases. Both are made up.
pub const TOKEN_VALUE: &str = "tok-200-not-real";
/// The second secret value.
pub const API_KEY_VALUE: &str = "key-200-not-real";

/// The text of `RID`.
pub const RID: &str = "2026-12-25T03-00-00Z_0007";

/// The space `demo`.
pub fn demo() -> SpaceName {
    space("demo")
}

/// A space name.
pub fn space(name: &str) -> SpaceName {
    match SpaceName::new(name) {
        Ok(space) => space,
        Err(error) => panic!("{name:?} is no space name: {error}"),
    }
}

/// The workflow `w`.
pub fn w() -> WorkflowName {
    match WorkflowName::new("w") {
        Ok(workflow) => workflow,
        Err(error) => panic!("\"w\" is no workflow name: {error}"),
    }
}

/// The key of the step `x`.
pub fn key(x: &str) -> StepKey {
    StepKey::Step(step_id(x))
}

/// The id of the step `x`.
pub fn step_id(x: &str) -> StepId {
    match StepId::new(x) {
        Ok(id) => id,
        Err(error) => panic!("{x:?} is no step id: {error}"),
    }
}

/// A run id from its text.
pub fn run_id(text: &str) -> RunId {
    match text.parse() {
        Ok(id) => id,
        Err(error) => panic!("{text:?} is no run id: {error}"),
    }
}

/// `RID` of the test cases.
pub fn rid() -> RunId {
    run_id(RID)
}

/// The address of the run of `demo` and `w` with this id.
pub fn run_of(id: &str) -> RunRef {
    RunRef {
        space: demo(),
        workflow: w(),
        run_id: run_id(id),
    }
}

/// The address of the run `RID`.
pub fn rid_ref() -> RunRef {
    run_of(RID)
}

/// T0 + `secs` seconds.
pub fn at(secs: u64) -> Timestamp {
    match t0().checked_add(Duration::from_secs(secs)) {
        Some(moment) => moment,
        None => panic!("T0 + {secs} s is no timestamp"),
    }
}

/// The interval of the fixture: from T0 − 1 day to T0.
pub fn interval() -> Interval {
    let Some(start) = t0().checked_sub(Duration::from_secs(86_400)) else {
        panic!("T0 − 1 day is no timestamp");
    };
    match Interval::new(start, t0()) {
        Ok(interval) => interval,
        Err(error) => panic!("the interval of the fixture is refused: {error}"),
    }
}

/// The user of the fixture.
pub fn alice() -> Actor {
    Actor::User {
        name: "alice".to_owned(),
    }
}

/// The start of the fixture, with this entropy.
pub fn start_with(entropy: u32) -> RunStart {
    RunStart::manual(demo(), w(), alice(), interval(), entropy)
}

/// The start of the fixture: its run id is `RID`.
pub fn start() -> RunStart {
    start_with(7)
}

// ------------------------------------------------------------------ expected documents

/// The process that the stand-in launcher gives every attempt.
pub fn process() -> ProcessRef {
    ProcessRef {
        pid: 2_147_483_647,
        start: "stand-in".to_owned(),
    }
}

/// The run state of the run `RID` with this status and this end.
pub fn run_state(status: RunStatus, ended_at: Option<Timestamp>) -> RunState {
    RunState {
        format: RunState::FORMAT,
        run_id: rid(),
        space: demo(),
        workflow: w(),
        status,
        started_at: t0(),
        ended_at,
        requests: Vec::new(),
    }
}

/// The context of case 1 for the workflow text `HEAD` + `body`.
pub fn context(body: &str) -> RunContext {
    RunContext {
        format: RunContext::FORMAT,
        run_id: rid(),
        space: demo(),
        workflow: w(),
        workflow_version: 1,
        workflow_hash: hash(body),
        trigger: Trigger::Manual,
        started_by: alice(),
        started_at: t0(),
        interval: interval(),
        run_attempt: 1,
        params: BTreeMap::new(),
        overridden: BTreeSet::new(),
        vars: BTreeMap::new(),
        source_root: None,
    }
}

/// The state of a step of the run `RID` with this status and nothing else.
pub fn step_state(x: &str, status: StepStatus) -> StepState {
    StepState {
        format: StepState::FORMAT,
        run_id: rid(),
        step: key(x),
        status,
        not_run: None,
        reused_from: None,
        retry_at: None,
        invocation: None,
        attempts: Vec::new(),
    }
}

/// The first state of a step: `waiting`, no attempt.
pub fn waiting(x: &str) -> StepState {
    step_state(x, StepStatus::Waiting)
}

/// The attempt 1 that started at T0 and has nothing else.
pub fn attempt() -> Attempt {
    Attempt {
        number: 1,
        started_at: t0(),
        ended_at: None,
        exit_code: None,
        signal: None,
        reason: None,
        detail: None,
        process: None,
        log_stop: None,
    }
}

/// The attempt 1 that started at T0, has the process of the stand-in and ended at T0 + `secs`.
pub fn ended_attempt(secs: u64) -> Attempt {
    Attempt {
        ended_at: Some(at(secs)),
        process: Some(process()),
        ..attempt()
    }
}

/// The result of attempt 1 of the step `x` of the run `RID`: started at T0, ended at
/// T0 + `secs`, with this exit, no `stop` and no `log_stop`.
pub fn result(x: &str, secs: u64, exit: Exit) -> StepResult {
    StepResult {
        format: StepResult::FORMAT,
        run_id: rid(),
        step: key(x),
        attempt: 1,
        started_at: t0(),
        ended_at: at(secs),
        exit,
        stop: None,
        log_stop: None,
    }
}

/// `exited` with this code.
pub fn exited(code: i32) -> Exit {
    Exit::Exited { code }
}

// ------------------------------------------------------------------ the list of events

/// One thing that happened, in the vocabulary of `test-cases.md`.
#[derive(Debug, Clone)]
pub enum Event {
    /// `create`: a call of `create_run`, with what it was given.
    Create { new: Box<NewRun>, failed: bool },
    /// `run S`: a write of the run state.
    Run { state: RunState, failed: bool },
    /// `x S`: a write of the state of the step `x`.
    Step {
        run: RunRef,
        state: Box<StepState>,
        failed: bool,
    },
    /// `start x`: the launcher was called, with what the store held for the step then and
    /// whether the output folder of the step was a folder.
    Start {
        launch: Box<StepLaunch>,
        held: Option<Box<StepState>>,
        output_dir: bool,
    },
    /// `fetch`: the provider was called. `watched` says whether the folder that the test
    /// asked the provider to look at was a folder then.
    Fetch {
        space: SpaceName,
        names: Vec<SecretName>,
        watched: Option<bool>,
    },
    /// `ask run`: a request of `Gate::run`.
    AskRun {
        run: RunRef,
        workflow: Box<Workflow>,
    },
    /// `ask x`: a request of `Gate::step`.
    AskStep {
        run: RunRef,
        step: StepKey,
        pool: Option<PoolName>,
    },
    /// `grant`: the request for `what` (`run` or a step) got its permit.
    Grant { what: String },
    /// `drop x`: the permit of the step `x` was dropped.
    DropStep { step: String },
    /// `drop run`: the run permit was dropped.
    DropRun,
    /// `drop ask x`: a request was dropped before it got a permit.
    DropAsk { what: String },
    /// A call of a `StopFn`, which no case expects (Y2).
    Stop { step: String },
}

impl Event {
    /// The event as `test-cases.md` writes it.
    pub fn name(&self) -> String {
        match self {
            Event::Create { .. } => "create".to_owned(),
            Event::Run { state, .. } => format!("run {}", state.status),
            Event::Step { state, .. } => format!("{} {}", state.step, state.status),
            Event::Start { launch, .. } => format!("start {}", launch.step),
            Event::Fetch { .. } => "fetch".to_owned(),
            Event::AskRun { .. } => "ask run".to_owned(),
            Event::AskStep { step, .. } => format!("ask {step}"),
            Event::Grant { .. } => "grant".to_owned(),
            Event::DropStep { step } => format!("drop {step}"),
            Event::DropRun => "drop run".to_owned(),
            Event::DropAsk { what } => format!("drop ask {what}"),
            Event::Stop { step } => format!("stop {step}"),
        }
    }

    /// Whether the event is a call of the store that writes.
    pub fn is_write(&self) -> bool {
        matches!(
            self,
            Event::Create { .. } | Event::Run { .. } | Event::Step { .. }
        )
    }

    /// Whether the event is a call of the launcher.
    pub fn is_launch(&self) -> bool {
        matches!(self, Event::Start { .. })
    }

    /// Whether the event is a request to the gate.
    pub fn is_request(&self) -> bool {
        matches!(self, Event::AskRun { .. } | Event::AskStep { .. })
    }

    /// Whether the store was told to fail this write, or failed it itself.
    pub fn failed(&self) -> bool {
        match self {
            Event::Create { failed, .. }
            | Event::Run { failed, .. }
            | Event::Step { failed, .. } => *failed,
            _ => false,
        }
    }
}

/// The one list of events of a fixture.
#[derive(Default)]
pub struct Log {
    events: RefCell<Vec<Event>>,
    waiting: RefCell<Vec<Waker>>,
}

impl Log {
    fn push(&self, event: Event) {
        self.events.borrow_mut().push(event);
        let waiting: Vec<Waker> = self.waiting.borrow_mut().drain(..).collect();
        for waker in waiting {
            waker.wake();
        }
    }

    /// A copy of the list.
    pub fn events(&self) -> Vec<Event> {
        self.events.borrow().clone()
    }

    /// Completes when `probe` answers for the list as it stands.
    async fn until<T>(&self, mut probe: impl FnMut(&[Event]) -> Option<T>) -> T {
        poll_fn(|context| {
            if let Some(value) = probe(&self.events.borrow()) {
                return Poll::Ready(value);
            }
            self.waiting.borrow_mut().push(context.waker().clone());
            Poll::Pending
        })
        .await
    }
}

// ------------------------------------------------------------------ the store

/// What the test told the store to fail.
#[derive(Default)]
struct StoreScript {
    /// The name of the write to fail, once: `a running`, `run success` and so on.
    write: Option<String>,
    create: bool,
    /// The path of the `CopyMissing` that `accepted_workflow` answers with, once.
    accepted: Option<String>,
}

/// The store of 9.3: it passes every call on to the `FileStore` and records the writes of
/// runs.
pub struct RecStore {
    inner: Rc<FileStore>,
    log: Rc<Log>,
    script: RefCell<StoreScript>,
    record_reads: Cell<u32>,
    record_reads_at_create: Cell<u32>,
}

impl RecStore {
    /// Fails the next write of this name with `WriteStateError::NotOwned`, without passing
    /// it on.
    pub fn fail_write(&self, name: &str) {
        self.script.borrow_mut().write = Some(name.to_owned());
    }

    /// Fails the next `create_run` with `CreateRunError::ContextMismatch`, without passing
    /// it on.
    pub fn fail_create(&self) {
        self.script.borrow_mut().create = true;
    }

    /// Answers the next `accepted_workflow` with `ReadWorkflowError::CopyMissing`, without
    /// passing it on.
    pub fn fail_accepted(&self, path: &str) {
        self.script.borrow_mut().accepted = Some(path.to_owned());
    }

    /// How often the record of a workflow was asked for through this store:
    /// `accepted_workflow` and `accepted_record` together.
    pub fn record_reads(&self) -> u32 {
        self.record_reads.get()
    }

    /// What `record_reads` was when `create_run` was called last.
    pub fn record_reads_at_create(&self) -> u32 {
        self.record_reads_at_create.get()
    }

    /// Whether the write of this name is the one to fail; the order is used up by it.
    fn fails(&self, name: &str) -> bool {
        let mut script = self.script.borrow_mut();
        if script.write.as_deref() == Some(name) {
            script.write = None;
            true
        } else {
            false
        }
    }
}

impl RunStore for RecStore {
    async fn create_run(&self, new: &NewRun) -> Result<(), CreateRunError> {
        self.record_reads_at_create.set(self.record_reads.get());
        let refuse = std::mem::take(&mut self.script.borrow_mut().create);
        let answer = if refuse {
            Err(CreateRunError::ContextMismatch { run: new.run_ref() })
        } else {
            self.inner.create_run(new).await
        };
        self.log.push(Event::Create {
            new: Box::new(new.clone()),
            failed: answer.is_err(),
        });
        answer
    }

    async fn write_run_state(&self, state: &RunState) -> Result<(), WriteStateError> {
        let answer = if self.fails(&format!("run {}", state.status)) {
            Err(WriteStateError::NotOwned {
                run: RunRef {
                    space: state.space.clone(),
                    workflow: state.workflow.clone(),
                    run_id: state.run_id.clone(),
                },
            })
        } else {
            self.inner.write_run_state(state).await
        };
        self.log.push(Event::Run {
            state: state.clone(),
            failed: answer.is_err(),
        });
        answer
    }

    async fn write_step_state(
        &self,
        run: &RunRef,
        state: &StepState,
    ) -> Result<(), WriteStateError> {
        let answer = if self.fails(&format!("{} {}", state.step, state.status)) {
            Err(WriteStateError::NotOwned { run: run.clone() })
        } else {
            self.inner.write_step_state(run, state).await
        };
        self.log.push(Event::Step {
            run: run.clone(),
            state: Box::new(state.clone()),
            failed: answer.is_err(),
        });
        answer
    }

    async fn run_state(&self, run: &RunRef) -> Result<Option<RunState>, ReadStateError> {
        self.inner.run_state(run).await
    }

    async fn run_context(&self, run: &RunRef) -> Result<Option<RunContext>, ReadStateError> {
        self.inner.run_context(run).await
    }

    async fn workflow_copy(&self, context: &RunContext) -> Result<Vec<u8>, ReadStateError> {
        self.inner.workflow_copy(context).await
    }

    async fn step_state(
        &self,
        run: &RunRef,
        step: &StepKey,
    ) -> Result<Option<StepState>, ReadStateError> {
        self.inner.step_state(run, step).await
    }

    async fn step_states(&self, run: &RunRef) -> Result<Vec<StepState>, ReadStateError> {
        self.inner.step_states(run).await
    }

    async fn step_result(
        &self,
        run: &RunRef,
        step: &StepKey,
        attempt: u32,
    ) -> Result<Option<StepResult>, ReadStateError> {
        self.inner.step_result(run, step, attempt).await
    }

    async fn active_runs(&self) -> Result<Vec<RunRef>, StorageError> {
        self.inner.active_runs().await
    }

    async fn take_run(&self, run: &RunRef) -> Result<Take, StorageError> {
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

impl WorkflowStore for RecStore {
    async fn accept_workflow(
        &self,
        new: &NewVersion,
        base_version: Option<u32>,
    ) -> Result<Acceptance, ChangeWorkflowError> {
        self.inner.accept_workflow(new, base_version).await
    }

    async fn remove_workflow(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
        at: Timestamp,
        by: &Actor,
    ) -> Result<Removal, ChangeWorkflowError> {
        self.inner.remove_workflow(space, workflow, at, by).await
    }

    async fn accepted_record(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<Option<AcceptedWorkflow>, ReadWorkflowError> {
        self.record_reads.set(self.record_reads.get() + 1);
        self.inner.accepted_record(space, workflow).await
    }

    async fn accepted_workflow(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<Option<AcceptedCopy>, ReadWorkflowError> {
        self.record_reads.set(self.record_reads.get() + 1);
        let refuse = self.script.borrow_mut().accepted.take();
        if let Some(path) = refuse {
            return Err(ReadWorkflowError::CopyMissing { path });
        }
        self.inner.accepted_workflow(space, workflow).await
    }

    async fn workflow_names(&self, space: &SpaceName) -> Result<Vec<WorkflowName>, StorageError> {
        self.inner.workflow_names(space).await
    }

    async fn paused_state(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<Option<PausedState>, ReadWorkflowError> {
        self.inner.paused_state(space, workflow).await
    }

    async fn write_paused_state(&self, state: &PausedState) -> Result<(), WriteWorkflowError> {
        self.inner.write_paused_state(state).await
    }

    async fn remove_paused_state(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<(), StorageError> {
        self.inner.remove_paused_state(space, workflow).await
    }

    async fn last_interval(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<Option<LastInterval>, ReadWorkflowError> {
        self.inner.last_interval(space, workflow).await
    }

    async fn write_last_interval(&self, last: &LastInterval) -> Result<(), WriteWorkflowError> {
        self.inner.write_last_interval(last).await
    }

    async fn remove_last_interval(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<(), StorageError> {
        self.inner.remove_last_interval(space, workflow).await
    }

    async fn audit_trail(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<AuditTrail, StorageError> {
        self.inner.audit_trail(space, workflow).await
    }
}

// ------------------------------------------------------------------ the launcher

/// The end of one attempt of the stand-in launcher: the test sets it, the wait reads it.
#[derive(Default)]
struct AttemptEnd {
    ended: Cell<bool>,
    waiting: RefCell<Option<Waker>>,
}

/// The launcher of 9.3. It starts nothing.
pub struct RecLauncher {
    log: Rc<Log>,
    store: Rc<FileStore>,
    refused: RefCell<BTreeSet<String>>,
    without_process: Cell<bool>,
    /// The attempts that were started and not yet ended, by run id and step.
    open: RefCell<BTreeMap<(String, String), Rc<AttemptEnd>>>,
}

impl RecLauncher {
    /// Refuses every launch of the step `x` with `StartError::Spawn`.
    pub fn refuse(&self, x: &str) {
        self.refused.borrow_mut().insert(x.to_owned());
    }

    /// Gives every started attempt no process.
    pub fn without_process(&self) {
        self.without_process.set(true);
    }

    /// Ends the wait of the attempt of the step `x` of this run.
    fn end(&self, run_id: &RunId, x: &str) {
        let place = (run_id.to_string(), x.to_owned());
        let Some(end) = self.open.borrow_mut().remove(&place) else {
            panic!(
                "the stand-in launcher holds no open attempt of the step {x} of the run {run_id}"
            );
        };
        end.ended.set(true);
        let waiting = end.waiting.borrow_mut().take();
        if let Some(waker) = waiting {
            waker.wake();
        }
    }
}

impl StepLauncher for RecLauncher {
    type Started = RecStarted;

    async fn start(&self, launch: StepLaunch) -> Result<RecStarted, StartError> {
        let run = RunRef {
            space: demo(),
            workflow: w(),
            run_id: launch.run_id.clone(),
        };
        let held = match self.store.step_state(&run, &launch.step).await {
            Ok(held) => held.map(Box::new),
            Err(error) => panic!(
                "the store cannot read the state of the step {} at its launch: {error:?}",
                launch.step
            ),
        };
        let output_dir = Path::new(&self.store.step_files(&run, &launch.step).output_dir).is_dir();
        let step = launch.step.to_string();
        let place = (launch.run_id.to_string(), step.clone());
        self.log.push(Event::Start {
            launch: Box::new(launch),
            held,
            output_dir,
        });

        if self.refused.borrow().contains(&step) {
            return Err(StartError::Spawn {
                executable: PathBuf::from("/nonexistent/pero"),
                source: io::Error::new(io::ErrorKind::NotFound, "no such program"),
            });
        }
        let end = Rc::new(AttemptEnd::default());
        self.open.borrow_mut().insert(place, Rc::clone(&end));
        Ok(RecStarted {
            process: (!self.without_process.get()).then(process),
            end,
            log: Rc::clone(&self.log),
            step,
        })
    }
}

/// An attempt that the stand-in launcher started.
pub struct RecStarted {
    process: Option<ProcessRef>,
    end: Rc<AttemptEnd>,
    log: Rc<Log>,
    step: String,
}

impl StartedAttempt for RecStarted {
    fn process(&self) -> Option<&ProcessRef> {
        self.process.as_ref()
    }

    fn stopper(&self) -> StopFn {
        let log = Rc::clone(&self.log);
        let step = self.step.clone();
        Box::new(move || {
            log.push(Event::Stop { step: step.clone() });
            Ok(StopRequest::NotSent)
        })
    }

    async fn wait(self) -> Result<ExitStatus, WaitError> {
        let end = Rc::clone(&self.end);
        poll_fn(move |context| {
            if end.ended.get() {
                return Poll::Ready(());
            }
            *end.waiting.borrow_mut() = Some(context.waker().clone());
            Poll::Pending
        })
        .await;
        Ok(ExitStatus::from_raw(0))
    }
}

// ------------------------------------------------------------------ the provider

/// The provider of 9.3: it answers from a table, or with `SecretsError::UnknownSpace`.
pub struct RecProvider {
    log: Rc<Log>,
    /// `None`: every call is refused.
    table: RefCell<Option<BTreeMap<String, String>>>,
    watched: RefCell<Option<String>>,
}

impl RecProvider {
    /// Gives the provider these secrets.
    pub fn set(&self, pairs: &[(&str, &str)]) {
        let table = pairs
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect();
        *self.table.borrow_mut() = Some(table);
    }

    /// Makes the provider answer `SecretsError::UnknownSpace`.
    pub fn refuse(&self) {
        *self.table.borrow_mut() = None;
    }

    /// Makes every `fetch` record whether this path is a folder at that moment.
    pub fn watch(&self, folder: &str) {
        *self.watched.borrow_mut() = Some(folder.to_owned());
    }
}

impl SecretProvider for RecProvider {
    async fn names(&self, space: &SpaceName) -> Result<BTreeSet<SecretName>, SecretsError> {
        let table = self.table.borrow();
        let Some(table) = table.as_ref() else {
            return Err(SecretsError::UnknownSpace {
                space: space.clone(),
            });
        };
        Ok(table.keys().map(|name| secret_name(name)).collect())
    }

    async fn fetch(
        &self,
        space: &SpaceName,
        names: &[SecretName],
    ) -> Result<BTreeMap<SecretName, SecretValue>, SecretsError> {
        let watched = self
            .watched
            .borrow()
            .as_ref()
            .map(|folder| Path::new(folder).is_dir());
        self.log.push(Event::Fetch {
            space: space.clone(),
            names: names.to_vec(),
            watched,
        });
        let table = self.table.borrow();
        let Some(table) = table.as_ref() else {
            return Err(SecretsError::UnknownSpace {
                space: space.clone(),
            });
        };
        let mut answer = BTreeMap::new();
        for name in names {
            let Some(value) = table.get(name.as_str()) else {
                panic!("the table of the stand-in provider has no secret {name}");
            };
            answer.insert(name.clone(), SecretValue::new(value.clone()));
        }
        Ok(answer)
    }
}

/// A secret name.
pub fn secret_name(name: &str) -> SecretName {
    match SecretName::new(name) {
        Ok(secret) => secret,
        Err(error) => panic!("{name:?} is no secret name: {error}"),
    }
}

// ------------------------------------------------------------------ the gate

/// The gate of 9.3. A request is recorded when it is first polled, and gets its permit by
/// hand, when the test grants it, or at once.
pub struct RecGate {
    log: Rc<Log>,
    by_hand: bool,
    granted: RefCell<BTreeSet<String>>,
    waiting: RefCell<Vec<Waker>>,
}

impl RecGate {
    /// Gives the request for `what` its permit: `run`, or the name of a step. A grant that
    /// comes before its request is kept for it.
    pub fn grant(&self, what: &str) {
        self.granted.borrow_mut().insert(what.to_owned());
        let waiting: Vec<Waker> = self.waiting.borrow_mut().drain(..).collect();
        for waker in waiting {
            waker.wake();
        }
    }

    /// Completes when the request for `what` has its permit, and records the grant. When
    /// the future is dropped before that, it records `drop ask <what>`.
    async fn permit(&self, what: &str) {
        let mut ask = Ask {
            log: Rc::clone(&self.log),
            what: what.to_owned(),
            open: true,
        };
        if self.by_hand {
            poll_fn(|context| {
                if self.granted.borrow_mut().remove(what) {
                    return Poll::Ready(());
                }
                self.waiting.borrow_mut().push(context.waker().clone());
                Poll::Pending
            })
            .await;
        }
        ask.open = false;
        self.log.push(Event::Grant {
            what: what.to_owned(),
        });
    }
}

/// A request that waits: dropped while it is open, it records the drop.
struct Ask {
    log: Rc<Log>,
    what: String,
    open: bool,
}

impl Drop for Ask {
    fn drop(&mut self) {
        if self.open {
            self.log.push(Event::DropAsk {
                what: self.what.clone(),
            });
        }
    }
}

/// The run permit of the recording gate.
pub struct RunPermit {
    log: Rc<Log>,
}

impl Drop for RunPermit {
    fn drop(&mut self) {
        self.log.push(Event::DropRun);
    }
}

/// A step permit of the recording gate.
pub struct StepPermit {
    log: Rc<Log>,
    step: String,
}

impl Drop for StepPermit {
    fn drop(&mut self) {
        self.log.push(Event::DropStep {
            step: self.step.clone(),
        });
    }
}

impl Gate for RecGate {
    type RunPermit = RunPermit;
    type StepPermit = StepPermit;

    async fn run(&self, run: &RunRef, workflow: &Workflow) -> RunPermit {
        self.log.push(Event::AskRun {
            run: run.clone(),
            workflow: Box::new(workflow.clone()),
        });
        self.permit("run").await;
        RunPermit {
            log: Rc::clone(&self.log),
        }
    }

    async fn step(&self, run: &RunRef, step: &StepKey, pool: Option<&PoolName>) -> StepPermit {
        self.log.push(Event::AskStep {
            run: run.clone(),
            step: step.clone(),
            pool: pool.cloned(),
        });
        let step = step.to_string();
        self.permit(&step).await;
        StepPermit {
            log: Rc::clone(&self.log),
            step,
        }
    }
}

// ------------------------------------------------------------------ the fixture

/// The engine of the fixture with the gate `Unlimited`.
pub type Plain = Engine<RecStore, RecProvider, RecLauncher>;
/// The engine of the fixture with the recording gate.
pub type Gated = Engine<RecStore, RecProvider, RecLauncher, RecGate>;

/// The fixture of `test-cases.md`.
pub struct Fixture {
    /// `ROOT`: the canonical path of the temporary folder.
    pub root: String,
    pub log: Rc<Log>,
    /// The `FileStore` that the recording store wraps.
    pub files: Rc<FileStore>,
    pub store: Rc<RecStore>,
    pub spaces: Rc<Spaces>,
    pub provider: Rc<RecProvider>,
    pub launcher: Rc<RecLauncher>,
    pub clock: Arc<ManualClock>,
    // Dropping it removes the folder, so it comes last.
    _folder: TempDir,
}

/// At the end of every case the list of events holds no call of a `StopFn` (Y2).
impl Drop for Fixture {
    fn drop(&mut self) {
        if std::thread::panicking() {
            return;
        }
        let stops: Vec<String> = self
            .names()
            .into_iter()
            .filter(|name| name.starts_with("stop "))
            .collect();
        assert!(
            stops.is_empty(),
            "a StopFn was called, which nothing in this task does (Y2): {stops:?}"
        );
    }
}

fn create_folder(path: &str) {
    if let Err(error) = fs::create_dir_all(path) {
        panic!("cannot create the folder {path}: {error}");
    }
}

fn write_file(path: &str, bytes: &[u8]) {
    if let Err(error) = fs::write(path, bytes) {
        panic!("cannot write the file {path}: {error}");
    }
}

impl Fixture {
    /// The fixture with nothing accepted, and the configuration read without a file.
    pub fn bare() -> Fixture {
        Fixture::build(None)
    }

    /// The fixture with nothing accepted, the configuration read from the empty main file
    /// `ROOT/conf/pero.toml`, and this text in the space file of `demo` (case 47).
    pub fn with_space_file(space_file: &str) -> Fixture {
        Fixture::build(Some(space_file))
    }

    /// The fixture of the test cases: `HEAD` + `body` is accepted as version 1 of `w`,
    /// without a source root.
    pub async fn new(body: &str) -> Fixture {
        let fixture = Fixture::bare();
        fixture.accept(body, None).await;
        fixture
    }

    fn build(space_file: Option<&str>) -> Fixture {
        let folder = match tempfile::tempdir() {
            Ok(folder) => folder,
            Err(error) => panic!("cannot create the temporary folder of the fixture: {error}"),
        };
        let root = match folder.path().canonicalize() {
            Ok(root) => root,
            Err(error) => panic!("cannot resolve the temporary folder: {error}"),
        };
        let Some(root) = root.to_str().map(str::to_owned) else {
            panic!("the temporary folder {} is not UTF-8", root.display());
        };
        create_folder(&format!("{root}/spaces/demo"));
        create_folder(&format!("{root}/apps"));

        let environment = Environment::new([
            ("PERO_DAEMON_SPACES_ROOT", format!("{root}/spaces")),
            ("PERO_DAEMON_APPS_ROOT", format!("{root}/apps")),
            ("PERO_DAEMON_DATA_ROOT", format!("{root}/data")),
            ("PERO_DAEMON_PATH", "/usr/bin:/bin".to_owned()),
        ]);
        let main_file = format!("{root}/conf/pero.toml");
        if let Some(space_file) = space_file {
            create_folder(&format!("{root}/conf/spaces.d"));
            write_file(&main_file, b"");
            write_file(
                &format!("{root}/conf/spaces.d/demo.toml"),
                space_file.as_bytes(),
            );
        }
        let option = space_file.map(|_| Path::new(&main_file));
        let config = match Config::load(option, &environment) {
            Ok(config) => config,
            Err(error) => panic!("the configuration of the fixture is refused: {error:?}"),
        };
        let spaces = match Spaces::load(&config) {
            Ok(spaces) => Rc::new(spaces),
            Err(error) => panic!("the spaces of the fixture are refused: {error:?}"),
        };

        let files = match FileStore::new(format!("{root}/data")) {
            Ok(files) => Rc::new(files),
            Err(error) => panic!("the data root of the fixture is refused: {error:?}"),
        };
        let log = Rc::new(Log::default());
        let store = Rc::new(RecStore {
            inner: Rc::clone(&files),
            log: Rc::clone(&log),
            script: RefCell::default(),
            record_reads: Cell::new(0),
            record_reads_at_create: Cell::new(0),
        });
        let provider = Rc::new(RecProvider {
            log: Rc::clone(&log),
            table: RefCell::new(Some(BTreeMap::new())),
            watched: RefCell::new(None),
        });
        let launcher = Rc::new(RecLauncher {
            log: Rc::clone(&log),
            store: Rc::clone(&files),
            refused: RefCell::default(),
            without_process: Cell::new(false),
            open: RefCell::default(),
        });
        Fixture {
            root,
            log,
            files,
            store,
            spaces,
            provider,
            launcher,
            clock: Arc::new(ManualClock::new(t0())),
            _folder: folder,
        }
    }

    /// Accepts `HEAD` + `body` as the next version of `w`, as the fixture says: at T0, by
    /// the daemon, through reload, without a source file.
    pub async fn accept(&self, body: &str, source_root: Option<&str>) -> Acceptance {
        let new = NewVersion {
            space: demo(),
            workflow: w(),
            yaml: text(body),
            accepted_at: t0(),
            accepted_by: Actor::Daemon,
            through: AcceptedThrough::Reload,
            source_root: source_root.map(str::to_owned),
            source_file: None,
        };
        match within(
            "the acceptance of the workflow",
            self.files.accept_workflow(&new, None),
        )
        .await
        {
            Ok(acceptance) => acceptance,
            Err(error) => panic!("the store refuses the workflow of the case: {error:?}"),
        }
    }

    /// A folder below `ROOT`, created with its parents.
    pub fn folder(&self, relative: &str) -> String {
        let path = format!("{}/{relative}", self.root);
        create_folder(&path);
        path
    }

    /// The settings of the fixture.
    pub fn settings() -> EngineSettings {
        EngineSettings::new("/usr/bin:/bin", "testhost")
    }

    /// The engine of the fixture, with the gate `Unlimited`.
    pub fn engine(&self) -> Plain {
        self.engine_with(Fixture::settings())
    }

    /// The engine of the fixture with other settings.
    pub fn engine_with(&self, settings: EngineSettings) -> Plain {
        let clock: SharedClock = self.clock.clone();
        Engine::new(
            Rc::clone(&self.store),
            Rc::clone(&self.spaces),
            Rc::clone(&self.provider),
            Rc::clone(&self.launcher),
            clock,
            settings,
        )
    }

    /// The recording gate in the mode *by hand*.
    pub fn gate_by_hand(&self) -> Rc<RecGate> {
        self.gate(true)
    }

    /// The recording gate in the mode *at once*.
    pub fn gate_at_once(&self) -> Rc<RecGate> {
        self.gate(false)
    }

    fn gate(&self, by_hand: bool) -> Rc<RecGate> {
        Rc::new(RecGate {
            log: Rc::clone(&self.log),
            by_hand,
            granted: RefCell::default(),
            waiting: RefCell::default(),
        })
    }

    /// The engine of the fixture with this gate.
    pub fn gated(&self, gate: &Rc<RecGate>) -> Gated {
        self.engine().with_gate(Rc::clone(gate))
    }

    /// `Space::apps_roots()` of `demo`.
    pub fn apps_roots(&self) -> Vec<String> {
        match self.spaces.get(&demo()) {
            Some(space) => space.apps_roots().to_vec(),
            None => panic!("the spaces of the fixture have no space demo"),
        }
    }

    // -------------------------------------------------------------- the places of a run

    /// `RUN` of the test cases.
    pub fn run_files(&self) -> RunFiles {
        self.store.run_files(&rid_ref())
    }

    /// `STEP(x)` of the test cases.
    pub fn step_files(&self, x: &str) -> StepFiles {
        self.store.step_files(&rid_ref(), &key(x))
    }

    /// `ATT(x)` of the test cases.
    pub fn attempt_files(&self, x: &str) -> AttemptFiles {
        self.store.attempt_files(&rid_ref(), &key(x), 1)
    }

    /// `ENV(x)` of the test cases.
    pub fn env(&self, x: &str) -> BTreeMap<String, String> {
        let run = self.run_files();
        [
            ("PATH", "/usr/bin:/bin".to_owned()),
            ("PERO_CONTEXT_FILE", run.context_file),
            ("PERO_INPUTS_DIR", run.steps_dir),
            ("PERO_INTERVAL_END", "2026-12-25T03:00:00.000Z".to_owned()),
            ("PERO_INTERVAL_START", "2026-12-24T03:00:00.000Z".to_owned()),
            ("PERO_OUTPUT_DIR", self.step_files(x).output_dir),
            ("PERO_RUN_ID", RID.to_owned()),
        ]
        .into_iter()
        .map(|(name, value)| (name.to_owned(), value))
        .collect()
    }

    /// The invocation of the step `x` in the fixture: this command, this working directory,
    /// the machine `testhost` and `ENV(x)`.
    pub fn invocation(&self, x: &str, command: &str, workdir: &str) -> Invocation {
        Invocation {
            command: command.to_owned(),
            workdir: workdir.to_owned(),
            machine: "testhost".to_owned(),
            env: self.env(x),
        }
    }

    /// The invocation of a step `x` whose command is `echo x` and which runs in the apps
    /// root.
    pub fn echo(&self, x: &str) -> Invocation {
        self.invocation(x, &format!("echo {x}"), &format!("{}/apps", self.root))
    }

    /// The state of the step `x` with the status `running`, its `echo` invocation and this
    /// one attempt.
    pub fn with_attempt(&self, x: &str, status: StepStatus, attempt: Attempt) -> StepState {
        StepState {
            invocation: Some(self.echo(x)),
            attempts: vec![attempt],
            ..step_state(x, status)
        }
    }

    // -------------------------------------------------------------- the events

    /// The events, as `test-cases.md` writes them.
    pub fn names(&self) -> Vec<String> {
        self.log.events().iter().map(Event::name).collect()
    }

    /// The events.
    pub fn events(&self) -> Vec<Event> {
        self.log.events()
    }

    /// How many events have this name.
    pub fn count(&self, name: &str) -> usize {
        self.names().iter().filter(|event| *event == name).count()
    }

    /// The place of the first event of this name in the list.
    pub fn index(&self, name: &str) -> usize {
        match self.names().iter().position(|event| event == name) {
            Some(index) => index,
            None => panic!("no event {name:?} in {:?}", self.names()),
        }
    }

    /// The names of the events after the first event of this name.
    pub fn names_after(&self, name: &str) -> Vec<String> {
        let index = self.index(name);
        self.names().split_off(index + 1)
    }

    /// Waits until the list holds an event of this name.
    pub async fn seen(&self, name: &str) {
        self.seen_times(name, 1).await;
    }

    /// Waits until the list holds `times` events of this name.
    pub async fn seen_times(&self, name: &str, times: usize) {
        let enough = |events: &[Event]| {
            (events.iter().filter(|event| event.name() == name).count() >= times).then_some(())
        };
        within(
            &format!("the event {name:?}, {times} time(s)"),
            self.log.until(enough),
        )
        .await;
    }

    /// Waits until the step `x` is launched and the state with its process is written: the
    /// second `x running`.
    pub async fn launched(&self, x: &str) {
        self.seen_times(&format!("{x} running"), 2).await;
    }

    /// Lets the other tasks of the runtime work for a few turns. Nothing depends on how
    /// many: it only gives a wrong engine room to do what a case says must not happen.
    pub async fn settle(&self) {
        for _ in 0..32 {
            within("a turn of the runtime", tokio::task::yield_now()).await;
        }
    }

    /// The `StepLaunch` values that the launcher got, in their order.
    pub fn launches(&self) -> Vec<StepLaunch> {
        self.events()
            .into_iter()
            .filter_map(|event| match event {
                Event::Start { launch, .. } => Some(*launch),
                _ => None,
            })
            .collect()
    }

    /// The steps that the launcher was called for, in their order.
    pub fn launched_steps(&self) -> Vec<String> {
        self.launches()
            .iter()
            .map(|launch| launch.step.to_string())
            .collect()
    }

    /// The `StepLaunch` of the step `x` of this run.
    pub fn launch_of(&self, run_id: &RunId, x: &str) -> StepLaunch {
        let found = self
            .launches()
            .into_iter()
            .find(|launch| launch.run_id == *run_id && launch.step == key(x));
        match found {
            Some(launch) => launch,
            None => panic!("the launcher was not called for the step {x} of the run {run_id}"),
        }
    }

    /// The `StepLaunch` of the step `x` of the run `RID`.
    pub fn launch(&self, x: &str) -> StepLaunch {
        self.launch_of(&rid(), x)
    }

    /// What the store held for the step `x` of the run `RID` when the launcher was called
    /// for it, and whether its output folder was a folder then.
    pub fn at_launch(&self, x: &str) -> (Option<StepState>, bool) {
        let found = self.events().into_iter().find_map(|event| match event {
            Event::Start {
                launch,
                held,
                output_dir,
            } if launch.run_id == rid() && launch.step == key(x) => {
                Some((held.map(|state| *state), output_dir))
            }
            _ => None,
        });
        match found {
            Some(found) => found,
            None => panic!("the launcher was not called for the step {x}"),
        }
    }

    /// The documents of the writes of the state of the step `x`, in their order, for every
    /// run.
    pub fn step_writes(&self, x: &str) -> Vec<StepState> {
        self.events()
            .into_iter()
            .filter_map(|event| match event {
                Event::Step { state, .. } if state.step == key(x) => Some(*state),
                _ => None,
            })
            .collect()
    }

    /// The documents of the writes of the run state, in their order, for every run.
    pub fn run_writes(&self) -> Vec<RunState> {
        self.events()
            .into_iter()
            .filter_map(|event| match event {
                Event::Run { state, .. } => Some(state),
                _ => None,
            })
            .collect()
    }

    // -------------------------------------------------------------- the end of an attempt

    /// "`x` ends with E at T0 + n s": sets the clock, writes the result to
    /// `StepLaunch::result_file` and ends the wait of `x`.
    pub fn end(&self, x: &str, secs: u64, exit: Exit) {
        self.end_with(x, secs, &result(x, secs, exit));
    }

    /// The same with a result that the test built.
    pub fn end_with(&self, x: &str, secs: u64, result: &StepResult) {
        let bytes = match result.to_json() {
            Ok(bytes) => bytes,
            Err(error) => panic!("the result of the step {x} cannot be written: {error}"),
        };
        self.end_bytes(x, secs, &bytes);
    }

    /// Sets the clock to T0 + `secs`, writes these bytes to the result file of `x` and ends
    /// its wait.
    pub fn end_bytes(&self, x: &str, secs: u64, bytes: &[u8]) {
        self.clock.set(at(secs));
        write_result(&self.launch(x).result_file, bytes);
        self.launcher.end(&rid(), x);
    }

    /// Sets the clock to T0 + `secs` and ends the wait of `x` with no result file.
    pub fn end_without(&self, x: &str, secs: u64) {
        self.clock.set(at(secs));
        self.launcher.end(&rid(), x);
    }

    /// Writes the result of the step `x` of another run than `RID` and ends its wait. The
    /// clock is not moved.
    pub fn end_of(&self, run_id: &RunId, x: &str, result: &StepResult) {
        let bytes = match result.to_json() {
            Ok(bytes) => bytes,
            Err(error) => panic!("the result of the step {x} cannot be written: {error}"),
        };
        write_result(&self.launch_of(run_id, x).result_file, &bytes);
        self.launcher.end(run_id, x);
    }

    /// Writes a result to `ATT(x).result_file` and ends nothing: for a result that appears
    /// after the end of its attempt was recorded.
    pub fn write_late_result(&self, x: &str, result: &StepResult) {
        let bytes = match result.to_json() {
            Ok(bytes) => bytes,
            Err(error) => panic!("the result of the step {x} cannot be written: {error}"),
        };
        write_result(&self.attempt_files(x).result_file, &bytes);
    }

    // -------------------------------------------------------------- reads of the store

    /// The run state that the store holds.
    pub async fn stored_run(&self, run: &RunRef) -> RunState {
        match within("the run state of the store", self.store.run_state(run)).await {
            Ok(Some(state)) => state,
            other => panic!("the store has no run state of {}: {other:?}", run.run_id),
        }
    }

    /// The run context that the store holds.
    pub async fn stored_context(&self, run: &RunRef) -> RunContext {
        match within("the run context of the store", self.store.run_context(run)).await {
            Ok(Some(context)) => context,
            other => panic!("the store has no context of {}: {other:?}", run.run_id),
        }
    }

    /// The state of the step `x` of the run `RID` that the store holds.
    pub async fn stored_step(&self, x: &str) -> StepState {
        let (run, step) = (rid_ref(), key(x));
        let read = self.store.step_state(&run, &step);
        match within("a step state of the store", read).await {
            Ok(Some(state)) => state,
            other => panic!("the store has no state of the step {x}: {other:?}"),
        }
    }

    /// The states of all steps of a run that the store holds.
    pub async fn stored_steps(&self, run: &RunRef) -> Vec<StepState> {
        match within("the step states of the store", self.store.step_states(run)).await {
            Ok(states) => states,
            Err(error) => panic!(
                "the store cannot read the steps of {}: {error:?}",
                run.run_id
            ),
        }
    }

    /// The status of every step of the run `RID` that the store holds, by step.
    pub async fn stored_statuses(&self) -> Vec<(String, StepStatus)> {
        self.stored_steps(&rid_ref())
            .await
            .into_iter()
            .map(|state| (state.step.to_string(), state.status))
            .collect()
    }

    /// `active_runs()` of the store.
    pub async fn active(&self) -> Vec<RunRef> {
        match within("the active runs of the store", self.store.active_runs()).await {
            Ok(runs) => runs,
            Err(error) => panic!("the store cannot list its active runs: {error:?}"),
        }
    }

    /// The tree below `ROOT/data`.
    pub fn data_tree(&self) -> BTreeMap<String, Option<Vec<u8>>> {
        pero_acceptance::tree(Path::new(&format!("{}/data", self.root)))
    }
}

/// Writes a result as the wrapper would: the whole file at once, under its name.
fn write_result(result_file: &str, bytes: &[u8]) {
    let path = Path::new(result_file);
    if let Some(parent) = path.parent()
        && let Err(error) = fs::create_dir_all(parent)
    {
        panic!("cannot create the folder {}: {error}", parent.display());
    }
    let temporary = format!("{result_file}.stand-in");
    write_file(&temporary, bytes);
    if let Err(error) = fs::rename(&temporary, path) {
        panic!("cannot move the result to {result_file}: {error}");
    }
}

/// The statuses of steps as a test writes them: `[("a", StepStatus::Success), …]`.
pub fn statuses(expected: &[(&str, StepStatus)]) -> Vec<(String, StepStatus)> {
    expected
        .iter()
        .map(|(step, status)| ((*step).to_owned(), *status))
        .collect()
}

/// The names of events as a test writes them.
pub fn names(expected: &[&str]) -> Vec<String> {
    expected.iter().map(|name| (*name).to_owned()).collect()
}

// ------------------------------------------------------------------ the engine under test

/// `start_run`, which the case expects to succeed.
pub async fn started<G: Gate + 'static>(
    engine: &Engine<RecStore, RecProvider, RecLauncher, G>,
    start: RunStart,
) -> StartedRun {
    match within("the answer of start_run", engine.start_run(start)).await {
        Ok(run) => run,
        Err(error) => panic!("start_run failed: {error:?}"),
    }
}

/// `start_run`, which the case expects to fail.
pub async fn refused<G: Gate + 'static>(
    engine: &Engine<RecStore, RecProvider, RecLauncher, G>,
    start: RunStart,
) -> StartRunError {
    match within("the answer of start_run", engine.start_run(start)).await {
        Ok(run) => panic!("start_run created the run {}", run.run_ref().run_id),
        Err(error) => error,
    }
}

/// `end()` of a started run.
pub async fn ended(run: StartedRun) -> Result<RunStatus, RunError> {
    within("the end of the run", run.end()).await
}

/// Fails unless the run ended with `Ok` of this status.
pub fn assert_status(answer: Result<RunStatus, RunError>, expected: RunStatus) {
    match answer {
        Ok(status) => assert_eq!(status, expected, "the status that end() answered"),
        Err(error) => panic!("end() answered with an error, not with {expected}: {error:?}"),
    }
}

/// The events of case 14, which several cases expect again.
pub const ONE_RUN: [&str; 7] = [
    "create",
    "run running",
    "a running",
    "start a",
    "a running",
    "a success",
    "run success",
];

/// The action of case 14 after the fixture: `start_run`; when the launcher has been called,
/// `a` ends with `exited`, code 0, at T0 + 5 s; `end()`.
pub async fn one_step_run<G: Gate + 'static>(
    fixture: &Fixture,
    engine: &Engine<RecStore, RecProvider, RecLauncher, G>,
) -> Result<RunStatus, RunError> {
    let run = started(engine, start()).await;
    fixture.seen("start a").await;
    fixture.end("a", 5, exited(0));
    ended(run).await
}

/// Whether `bytes` holds `part`.
pub fn holds(bytes: &[u8], part: &[u8]) -> bool {
    bytes.windows(part.len()).any(|window| window == part)
}

/// `end()` as a task of its own, so that a test can see that it has not answered yet.
pub fn ending(run: StartedRun) -> tokio::task::JoinHandle<Result<RunStatus, RunError>> {
    tokio::task::spawn_local(run.end())
}

/// The answer of a task that `ending` started.
pub async fn joined(
    task: tokio::task::JoinHandle<Result<RunStatus, RunError>>,
) -> Result<RunStatus, RunError> {
    match within("the end of the run", task).await {
        Ok(answer) => answer,
        Err(error) => panic!("the task that awaits the end of the run failed: {error}"),
    }
}
