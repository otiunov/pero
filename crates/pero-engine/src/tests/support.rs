//! The bench of the unit tests: a `FileStore` in a temporary folder behind a store that
//! records and can refuse a write, a `ManualClock`, and stand-ins for the launcher, the
//! provider and the gate. All of them append to one list of events.
//!
//! A test waits for an event of the list, never for time.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::future::poll_fn;
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::ExitStatus;
use std::rc::Rc;
use std::sync::Arc;
use std::task::{Poll, Waker};

use pero_config::{Config, Environment, SecretProvider, SecretValue, SecretsError, Spaces};
use pero_contracts::api::RunRef;
use pero_contracts::state::{
    AcceptedThrough, AcceptedWorkflow, Actor, Exit, LastInterval, PausedState, ProcessRef,
    RunContext, RunState, StateFile, StepKey, StepResult, StepState,
};
use pero_contracts::workflow::{PoolName, SecretName, Workflow};
use pero_contracts::{
    Clock, ContentHash, Duration, Interval, ManualClock, SharedClock, SpaceName, Timestamp,
    WorkflowName,
};
use pero_state::{
    Acceptance, AcceptedCopy, AttemptFiles, AuditTrail, ChangeWorkflowError, CreateRunError,
    FileStore, NewRun, NewVersion, ReadStateError, ReadWorkflowError, Removal, RunFiles, RunStore,
    StepFiles, StorageError, Take, WorkflowStore, WriteStateError, WriteWorkflowError,
};
use pero_wrapper::{ProcessRefError, StartError, StopError, StopRequest, WaitError};
use tempfile::TempDir;

use crate::engine::Accepted;
use crate::{
    Engine, EngineSettings, Gate, RunStart, StartedAttempt, StepLaunch, StepLauncher, StopFn,
};

/// The first three lines of every workflow text of the tests.
pub(crate) const HEAD: &str = "format: 1\nname: w\ndefaults: {timeout: 1m}\n";

/// A made-up secret value.
pub(crate) const TOKEN_VALUE: &str = "tok-unit-not-real";

pub(crate) fn t0() -> Timestamp {
    "2026-12-25T03:00:00.000Z".parse().unwrap()
}

/// T0 + `secs` seconds.
pub(crate) fn at(secs: u64) -> Timestamp {
    t0().checked_add(Duration::from_secs(secs)).unwrap()
}

pub(crate) fn demo() -> SpaceName {
    SpaceName::new("demo").unwrap()
}

pub(crate) fn w() -> WorkflowName {
    WorkflowName::new("w").unwrap()
}

/// The key with this text: a step, such as `a`, or an entry, such as `on_success.0`.
pub(crate) fn key(x: &str) -> StepKey {
    x.parse().unwrap()
}

pub(crate) fn run_of(id: &str) -> RunRef {
    RunRef {
        space: demo(),
        workflow: w(),
        run_id: id.parse().unwrap(),
    }
}

/// The run of every test that starts one run with the entropy 7 at T0.
pub(crate) fn rid() -> RunRef {
    run_of("2026-12-25T03-00-00Z_0007")
}

pub(crate) fn interval() -> Interval {
    Interval::new(t0().checked_sub(Duration::from_secs(86_400)).unwrap(), t0()).unwrap()
}

pub(crate) fn start() -> RunStart {
    let by = Actor::User {
        name: "alice".to_owned(),
    };
    RunStart::manual(demo(), w(), by, interval(), 7)
}

/// A context for this run as a manual start by the daemon at T0 would write it, for a
/// test that needs the value and no store. The hash is that of an empty file.
pub(crate) fn context_of(run: &RunRef) -> RunContext {
    RunContext {
        format: RunContext::FORMAT,
        run_id: run.run_id.clone(),
        space: run.space.clone(),
        workflow: run.workflow.clone(),
        workflow_version: 1,
        workflow_hash: ContentHash::of(b""),
        trigger: pero_contracts::state::Trigger::Manual,
        started_by: Actor::Daemon,
        started_at: t0(),
        interval: interval(),
        run_attempt: 1,
        params: BTreeMap::new(),
        overridden: BTreeSet::new(),
        vars: BTreeMap::new(),
        source_root: None,
    }
}

pub(crate) fn names(expected: &[&str]) -> Vec<String> {
    expected.iter().map(|name| (*name).to_owned()).collect()
}

// ---------------------------------------------------------------------- the events

/// The one list of events of a bench.
#[derive(Default)]
pub(crate) struct Events {
    list: RefCell<Vec<String>>,
    waiting: RefCell<Vec<Waker>>,
}

impl Events {
    pub(crate) fn push(&self, event: String) {
        self.list.borrow_mut().push(event);
        let waiting: Vec<Waker> = self.waiting.borrow_mut().drain(..).collect();
        for waker in waiting {
            waker.wake();
        }
    }

    pub(crate) fn names(&self) -> Vec<String> {
        self.list.borrow().clone()
    }

    pub(crate) fn count(&self, name: &str) -> usize {
        self.list
            .borrow()
            .iter()
            .filter(|event| *event == name)
            .count()
    }

    /// The events after the first event of this name.
    pub(crate) fn after(&self, name: &str) -> Vec<String> {
        let list = self.names();
        let place = list.iter().position(|event| event == name).unwrap();
        list[place + 1..].to_vec()
    }

    /// Completes when the list holds `times` events of this name.
    pub(crate) async fn seen_times(&self, name: &str, times: usize) {
        poll_fn(|context| {
            if self.count(name) >= times {
                return Poll::Ready(());
            }
            self.waiting.borrow_mut().push(context.waker().clone());
            Poll::Pending
        })
        .await;
    }

    pub(crate) async fn seen(&self, name: &str) {
        self.seen_times(name, 1).await;
    }
}

// ---------------------------------------------------------------------- the store

/// Passes every call on to the `FileStore`, records the writes of runs, and refuses the
/// writes that the test names.
pub(crate) struct TestStore {
    files: Rc<FileStore>,
    events: Rc<Events>,
    clock: Arc<ManualClock>,
    /// The names of the writes to refuse, each once: `a success`, `run running`. The number
    /// says how many writes of that name pass before the one that is refused.
    refused: RefCell<Vec<(String, usize)>>,
    /// How many of the next `create_run` calls answer `IdTaken`.
    taken: Cell<u32>,
    /// What every `create_run` was given.
    pub(crate) created: RefCell<Vec<NewRun>>,
    /// Every call of `step_result`, as the step and the number of the attempt: `a 1`.
    pub(crate) results_read: RefCell<Vec<String>>,
    /// The calls that give way until the test releases them: a write by its name, such as
    /// `run success`, a read by the name of its method, such as `run_state`.
    held: RefCell<BTreeSet<String>>,
    held_waiting: RefCell<Vec<Waker>>,
    /// Every read of a run, `take_run` included, and every read of the accepted workflow,
    /// by the name of its method, in the order of the calls.
    pub(crate) calls: RefCell<Vec<String>>,
    /// The reads that answer an error, each once, by the name of their method.
    failing: RefCell<Vec<String>>,
    /// Every call of the run store that reads or writes, in the order of the calls: a read
    /// by the name of its method, a write as `write_step_state a lost` or
    /// `write_run_state running`. So a call that a test does not expect shows here.
    pub(crate) all: RefCell<Vec<String>>,
    /// `Some`: the store has lost its runs. `take_run` answers this and `run_state`
    /// answers that there is none, which the file store never does for a run it holds.
    lost: Cell<Option<Take>>,
}

impl TestStore {
    /// Every call of this name gives way from now on, after the event `hold <name>`, until
    /// the test releases the name.
    pub(crate) fn hold(&self, name: &str) {
        self.held.borrow_mut().insert(name.to_owned());
    }

    /// Lets the calls of this name that are held complete, and holds no further one.
    pub(crate) fn release(&self, name: &str) {
        self.held.borrow_mut().remove(name);
        let waiting: Vec<Waker> = self.held_waiting.borrow_mut().drain(..).collect();
        for waker in waiting {
            waker.wake();
        }
    }

    /// The next read of this method answers an error of the storage: `take_run`,
    /// `run_state`, `run_context`, `workflow_copy`, `step_states`.
    pub(crate) fn fail(&self, read: &str) {
        self.failing.borrow_mut().push(read.to_owned());
    }

    /// From now on the store answers as one that has lost its runs: `take_run` with
    /// `answer`, and `run_state` with no state.
    pub(crate) fn lose(&self, answer: Take) {
        self.lost.set(Some(answer));
    }

    fn fails(&self, read: &str) -> Option<StorageError> {
        let mut failing = self.failing.borrow_mut();
        let place = failing.iter().position(|name| name == read)?;
        failing.remove(place);
        Some(StorageError::Read {
            path: read.to_owned(),
            source: std::io::Error::other("refused by the test"),
        })
    }

    /// Notes a read, and gives way while the test holds calls of this name.
    async fn pass(&self, name: &str) {
        if !self.held.borrow().contains(name) {
            return;
        }
        self.events.push(format!("hold {name}"));
        poll_fn(|context| {
            if !self.held.borrow().contains(name) {
                return Poll::Ready(());
            }
            self.held_waiting.borrow_mut().push(context.waker().clone());
            Poll::Pending
        })
        .await;
    }

    async fn read(&self, name: &str) {
        self.calls.borrow_mut().push(name.to_owned());
        self.all.borrow_mut().push(name.to_owned());
        self.pass(name).await;
    }

    /// The error of a read that the test told to fail.
    fn fails_read(&self, read: &str) -> Result<(), ReadStateError> {
        match self.fails(read) {
            Some(error) => Err(ReadStateError::Storage(error)),
            None => Ok(()),
        }
    }

    /// Refuses the next write of this name.
    pub(crate) fn refuse(&self, write: &str) {
        self.refuse_after(write, 0);
    }

    /// Lets `passing` writes of this name pass and refuses the one after them.
    pub(crate) fn refuse_after(&self, write: &str, passing: usize) {
        self.refused.borrow_mut().push((write.to_owned(), passing));
    }

    /// The next `times` calls of `create_run` answer that the id is taken, and each moves
    /// the clock forward by two seconds.
    pub(crate) fn take_ids(&self, times: u32) {
        self.taken.set(times);
    }

    fn refuses(&self, write: &str) -> bool {
        let mut refused = self.refused.borrow_mut();
        let Some(place) = refused.iter().position(|(name, _)| name == write) else {
            return false;
        };
        match refused.get_mut(place) {
            Some((_, passing)) if *passing > 0 => {
                *passing -= 1;
                false
            }
            _ => {
                refused.remove(place);
                true
            }
        }
    }
}

impl RunStore for TestStore {
    async fn create_run(&self, new: &NewRun) -> Result<(), CreateRunError> {
        self.all.borrow_mut().push("create_run".to_owned());
        self.created.borrow_mut().push(new.clone());
        self.events.push("create".to_owned());
        if self.taken.get() > 0 {
            self.taken.set(self.taken.get() - 1);
            self.clock.advance(Duration::from_secs(2));
            return Err(CreateRunError::IdTaken { run: new.run_ref() });
        }
        self.files.create_run(new).await
    }

    async fn write_run_state(&self, state: &RunState) -> Result<(), WriteStateError> {
        let name = format!("run {}", state.status);
        self.all
            .borrow_mut()
            .push(format!("write_run_state {}", state.status));
        self.pass(&name).await;
        let answer = if self.refuses(&name) {
            Err(WriteStateError::NotOwned {
                run: RunRef {
                    space: state.space.clone(),
                    workflow: state.workflow.clone(),
                    run_id: state.run_id.clone(),
                },
            })
        } else {
            self.files.write_run_state(state).await
        };
        self.events.push(name);
        answer
    }

    async fn write_step_state(
        &self,
        run: &RunRef,
        state: &StepState,
    ) -> Result<(), WriteStateError> {
        let name = format!("{} {}", state.step, state.status);
        self.all
            .borrow_mut()
            .push(format!("write_step_state {name}"));
        let answer = if self.refuses(&name) {
            Err(WriteStateError::NotOwned { run: run.clone() })
        } else {
            self.files.write_step_state(run, state).await
        };
        self.events.push(name);
        answer
    }

    async fn run_state(&self, run: &RunRef) -> Result<Option<RunState>, ReadStateError> {
        self.read("run_state").await;
        self.fails_read("run_state")?;
        if self.lost.get().is_some() {
            return Ok(None);
        }
        self.files.run_state(run).await
    }

    async fn run_context(&self, run: &RunRef) -> Result<Option<RunContext>, ReadStateError> {
        self.read("run_context").await;
        self.fails_read("run_context")?;
        self.files.run_context(run).await
    }

    async fn workflow_copy(&self, context: &RunContext) -> Result<Vec<u8>, ReadStateError> {
        self.read("workflow_copy").await;
        self.fails_read("workflow_copy")?;
        self.files.workflow_copy(context).await
    }

    async fn step_state(
        &self,
        run: &RunRef,
        step: &StepKey,
    ) -> Result<Option<StepState>, ReadStateError> {
        self.all.borrow_mut().push("step_state".to_owned());
        self.files.step_state(run, step).await
    }

    async fn step_states(&self, run: &RunRef) -> Result<Vec<StepState>, ReadStateError> {
        self.read("step_states").await;
        if let Some(error) = self.fails("step_states") {
            return Err(ReadStateError::Storage(error));
        }
        self.files.step_states(run).await
    }

    async fn step_result(
        &self,
        run: &RunRef,
        step: &StepKey,
        attempt: u32,
    ) -> Result<Option<StepResult>, ReadStateError> {
        self.all.borrow_mut().push("step_result".to_owned());
        self.results_read
            .borrow_mut()
            .push(format!("{step} {attempt}"));
        self.files.step_result(run, step, attempt).await
    }

    async fn active_runs(&self) -> Result<Vec<RunRef>, StorageError> {
        self.all.borrow_mut().push("active_runs".to_owned());
        self.files.active_runs().await
    }

    async fn take_run(&self, run: &RunRef) -> Result<Take, StorageError> {
        self.read("take_run").await;
        if let Some(error) = self.fails("take_run") {
            return Err(error);
        }
        if let Some(answer) = self.lost.get() {
            return Ok(answer);
        }
        self.files.take_run(run).await
    }

    fn run_files(&self, run: &RunRef) -> RunFiles {
        self.files.run_files(run)
    }

    fn step_files(&self, run: &RunRef, step: &StepKey) -> StepFiles {
        self.files.step_files(run, step)
    }

    fn attempt_files(&self, run: &RunRef, step: &StepKey, attempt: u32) -> AttemptFiles {
        self.files.attempt_files(run, step, attempt)
    }
}

impl WorkflowStore for TestStore {
    async fn accept_workflow(
        &self,
        new: &NewVersion,
        base_version: Option<u32>,
    ) -> Result<Acceptance, ChangeWorkflowError> {
        self.files.accept_workflow(new, base_version).await
    }

    async fn remove_workflow(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
        at: Timestamp,
        by: &Actor,
    ) -> Result<Removal, ChangeWorkflowError> {
        self.files.remove_workflow(space, workflow, at, by).await
    }

    async fn accepted_record(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<Option<AcceptedWorkflow>, ReadWorkflowError> {
        self.calls.borrow_mut().push("accepted_record".to_owned());
        self.files.accepted_record(space, workflow).await
    }

    async fn accepted_workflow(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<Option<AcceptedCopy>, ReadWorkflowError> {
        self.calls.borrow_mut().push("accepted_workflow".to_owned());
        self.files.accepted_workflow(space, workflow).await
    }

    async fn workflow_names(&self, space: &SpaceName) -> Result<Vec<WorkflowName>, StorageError> {
        self.files.workflow_names(space).await
    }

    async fn paused_state(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<Option<PausedState>, ReadWorkflowError> {
        self.files.paused_state(space, workflow).await
    }

    async fn write_paused_state(&self, state: &PausedState) -> Result<(), WriteWorkflowError> {
        self.files.write_paused_state(state).await
    }

    async fn remove_paused_state(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<(), StorageError> {
        self.files.remove_paused_state(space, workflow).await
    }

    async fn last_interval(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<Option<LastInterval>, ReadWorkflowError> {
        self.files.last_interval(space, workflow).await
    }

    async fn write_last_interval(&self, last: &LastInterval) -> Result<(), WriteWorkflowError> {
        self.files.write_last_interval(last).await
    }

    async fn remove_last_interval(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<(), StorageError> {
        self.files.remove_last_interval(space, workflow).await
    }

    async fn audit_trail(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<AuditTrail, StorageError> {
        self.files.audit_trail(space, workflow).await
    }
}

// ---------------------------------------------------------------------- the launcher

/// The end of one held attempt: the test sets it, the wait reads it.
#[derive(Default)]
struct Hold {
    ended: Cell<bool>,
    waiting: RefCell<Option<Waker>>,
}

/// A launcher that starts nothing. An attempt is held until the test ends it, or, in the
/// mode `auto`, ends at once with a result that the launcher writes.
pub(crate) struct TestLauncher {
    events: Rc<Events>,
    clock: Arc<ManualClock>,
    /// `Some`: every attempt ends at once, with the exit code of its step, 0 when the map
    /// has none.
    auto: RefCell<Option<BTreeMap<String, i32>>>,
    /// The steps whose attempts end at once with the code 0 while the others are held. A
    /// test names here the step that must not start, so that a start does not hang the test.
    at_once: RefCell<BTreeSet<String>>,
    /// The steps whose wait answers with an error.
    wait_fails: RefCell<BTreeSet<String>>,
    /// Every stop request answers an error: those of the stop handles and those that are
    /// made through a process.
    stops_fail: Rc<Cell<bool>>,
    open: RefCell<BTreeMap<String, Rc<Hold>>>,
    pub(crate) launches: RefCell<Vec<StepLaunch>>,
    /// `Some`: what `is_alive` answers for every process. `None`: the answer of the
    /// trait, which asks the system about the process of the stand-in.
    alive: Cell<Option<Alive>>,
    /// The process ids that `is_alive` was asked about, in the order of the questions.
    pub(crate) questions: RefCell<Vec<u32>>,
}

/// What the launcher of the bench answers to `is_alive`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Alive {
    /// The wrapper runs.
    Yes,
    /// The wrapper is gone.
    No,
    /// The question cannot be answered: the error that the wrapper crate gives for the
    /// process id 0.
    Unknown,
}

impl TestLauncher {
    /// Every attempt ends at once with the code 0, or with the code given here for its step.
    pub(crate) fn auto(&self, codes: &[(&str, i32)]) {
        let codes = codes
            .iter()
            .map(|(step, code)| ((*step).to_owned(), *code))
            .collect();
        *self.auto.borrow_mut() = Some(codes);
    }

    /// Every attempt of this step ends at once with the code 0.
    pub(crate) fn at_once(&self, step: &str) {
        self.at_once.borrow_mut().insert(step.to_owned());
    }

    pub(crate) fn fail_wait(&self, step: &str) {
        self.wait_fails.borrow_mut().insert(step.to_owned());
    }

    /// Every stop request answers an error from now on.
    pub(crate) fn fail_stops(&self) {
        self.stops_fail.set(true);
    }

    /// `is_alive` answers this for every process from now on.
    pub(crate) fn alive(&self, answer: Alive) {
        self.alive.set(Some(answer));
    }

    /// The last launch of a step: that of its latest attempt.
    pub(crate) fn launch(&self, step: &str) -> StepLaunch {
        let launches = self.launches.borrow();
        launches
            .iter()
            .rfind(|launch| launch.step == key(step))
            .unwrap()
            .clone()
    }

    pub(crate) fn launched(&self) -> Vec<String> {
        let launches = self.launches.borrow();
        launches
            .iter()
            .map(|launch| launch.step.to_string())
            .collect()
    }

    /// The result of the latest attempt of a launched step, started at T0 and ended now.
    pub(crate) fn result(&self, step: &str, exit: Exit) -> StepResult {
        let launch = self.launch(step);
        StepResult {
            format: StepResult::FORMAT,
            run_id: launch.run_id,
            step: launch.step,
            attempt: launch.attempt,
            started_at: t0(),
            ended_at: self.clock.now(),
            exit,
            stop: None,
            log_stop: None,
        }
    }

    /// Writes this result as the wrapper would and ends the wait of the step.
    pub(crate) fn end_with(&self, step: &str, result: &StepResult) {
        write_result(&self.launch(step).result_file, result);
        self.end_without(step);
    }

    /// Ends the step with `exited` and this code, at the time of the clock.
    pub(crate) fn end(&self, step: &str, code: i32) {
        self.end_with(step, &self.result(step, Exit::Exited { code }));
    }

    /// Ends the wait of the step and writes no result.
    pub(crate) fn end_without(&self, step: &str) {
        let hold = self.open.borrow_mut().remove(step).unwrap();
        hold.ended.set(true);
        let waiting = hold.waiting.borrow_mut().take();
        if let Some(waker) = waiting {
            waker.wake();
        }
    }
}

fn write_result(result_file: &str, result: &StepResult) {
    let path = Path::new(result_file);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, result.to_json().unwrap()).unwrap();
}

impl StepLauncher for TestLauncher {
    type Started = TestStarted;

    async fn start(&self, launch: StepLaunch) -> Result<TestStarted, StartError> {
        let step = launch.step.to_string();
        self.events.push(format!("start {step}"));
        self.launches.borrow_mut().push(launch);
        let auto = self.auto.borrow();
        let code = auto
            .as_ref()
            .map(|codes| codes.get(&step).copied().unwrap_or(0))
            .or_else(|| self.at_once.borrow().contains(&step).then_some(0));
        drop(auto);
        let hold = match code {
            Some(code) => {
                let result = self.result(&step, Exit::Exited { code });
                write_result(&self.launch(&step).result_file, &result);
                None
            }
            None => {
                let hold = Rc::new(Hold::default());
                self.open
                    .borrow_mut()
                    .insert(step.clone(), Rc::clone(&hold));
                Some(hold)
            }
        };
        Ok(TestStarted {
            process: ProcessRef {
                pid: 2_147_483_647,
                start: "stand-in".to_owned(),
            },
            hold,
            fails: self.wait_fails.borrow().contains(&step),
            stops_fail: Rc::clone(&self.stops_fail),
            events: Rc::clone(&self.events),
            step,
        })
    }

    fn is_alive(&self, process: &ProcessRef) -> Result<bool, ProcessRefError> {
        self.questions.borrow_mut().push(process.pid);
        match self.alive.get() {
            Some(Alive::Yes) => Ok(true),
            Some(Alive::No) => Ok(false),
            Some(Alive::Unknown) => pero_wrapper::wrapper_is_alive(&ProcessRef {
                pid: 0,
                start: process.start.clone(),
            }),
            None => pero_wrapper::wrapper_is_alive(process),
        }
    }

    /// Sends nothing: the process of a stand-in is no process. The event is
    /// `request_stop <pid>`.
    fn request_stop(&self, process: &ProcessRef) -> Result<StopRequest, StopError> {
        self.events.push(format!("request_stop {}", process.pid));
        if self.stops_fail.get() {
            return Err(StopError::Refused { pid: process.pid });
        }
        Ok(StopRequest::NotSent)
    }
}

pub(crate) struct TestStarted {
    process: ProcessRef,
    hold: Option<Rc<Hold>>,
    fails: bool,
    stops_fail: Rc<Cell<bool>>,
    events: Rc<Events>,
    step: String,
}

impl StartedAttempt for TestStarted {
    fn process(&self) -> Option<&ProcessRef> {
        Some(&self.process)
    }

    fn stopper(&self) -> StopFn {
        let (events, step) = (Rc::clone(&self.events), self.step.clone());
        let (fails, pid) = (Rc::clone(&self.stops_fail), self.process.pid);
        Box::new(move || {
            events.push(format!("stop {step}"));
            if fails.get() {
                return Err(StopError::Refused { pid });
            }
            Ok(StopRequest::NotSent)
        })
    }

    async fn wait(self) -> Result<ExitStatus, WaitError> {
        if let Some(hold) = &self.hold {
            poll_fn(|context| {
                if hold.ended.get() {
                    return Poll::Ready(());
                }
                *hold.waiting.borrow_mut() = Some(context.waker().clone());
                Poll::Pending
            })
            .await;
        }
        if self.fails {
            return Err(WaitError::Wait {
                pid: self.process.pid,
                source: std::io::Error::other("the wait broke\nin two lines"),
            });
        }
        Ok(ExitStatus::from_raw(0))
    }
}

// ---------------------------------------------------------------------- the provider

/// A provider with one secret, `TOKEN`.
pub(crate) struct TestProvider {
    events: Rc<Events>,
}

impl SecretProvider for TestProvider {
    async fn names(&self, _space: &SpaceName) -> Result<BTreeSet<SecretName>, SecretsError> {
        Ok(BTreeSet::from([SecretName::new("TOKEN").unwrap()]))
    }

    async fn fetch(
        &self,
        _space: &SpaceName,
        names: &[SecretName],
    ) -> Result<BTreeMap<SecretName, SecretValue>, SecretsError> {
        self.events.push("fetch".to_owned());
        Ok(names
            .iter()
            .map(|name| (name.clone(), SecretValue::new(TOKEN_VALUE)))
            .collect())
    }
}

// ---------------------------------------------------------------------- the gate

/// A gate that records. A request gets its permit when the test grants it.
pub(crate) struct TestGate {
    events: Rc<Events>,
    granted: RefCell<BTreeSet<String>>,
    waiting: RefCell<Vec<Waker>>,
}

impl TestGate {
    /// Gives the request for `what` its permit: `run`, or the name of a step. Nothing is
    /// polled by this call, so several grants in a row are there at the same moment.
    pub(crate) fn grant(&self, what: &str) {
        self.granted.borrow_mut().insert(what.to_owned());
        let waiting: Vec<Waker> = self.waiting.borrow_mut().drain(..).collect();
        for waker in waiting {
            waker.wake();
        }
    }

    async fn permit(&self, what: &str) -> TestPermit {
        self.events.push(format!("ask {what}"));
        poll_fn(|context| {
            if self.granted.borrow_mut().remove(what) {
                return Poll::Ready(());
            }
            self.waiting.borrow_mut().push(context.waker().clone());
            Poll::Pending
        })
        .await;
        TestPermit {
            events: Rc::clone(&self.events),
            what: what.to_owned(),
        }
    }
}

pub(crate) struct TestPermit {
    events: Rc<Events>,
    what: String,
}

impl Drop for TestPermit {
    fn drop(&mut self) {
        self.events.push(format!("drop {}", self.what));
    }
}

impl Gate for TestGate {
    type RunPermit = TestPermit;
    type StepPermit = TestPermit;

    async fn run(&self, _run: &RunRef, _workflow: &Workflow) -> TestPermit {
        self.permit("run").await
    }

    async fn step(&self, _run: &RunRef, step: &StepKey, _pool: Option<&PoolName>) -> TestPermit {
        self.permit(&step.to_string()).await
    }
}

// ---------------------------------------------------------------------- the bench

pub(crate) type Plain = Engine<TestStore, TestProvider, TestLauncher>;
pub(crate) type Gated = Engine<TestStore, TestProvider, TestLauncher, TestGate>;

pub(crate) struct Bench {
    pub(crate) events: Rc<Events>,
    pub(crate) files: Rc<FileStore>,
    pub(crate) store: Rc<TestStore>,
    pub(crate) spaces: Rc<Spaces>,
    pub(crate) launcher: Rc<TestLauncher>,
    pub(crate) clock: Arc<ManualClock>,
    /// The temporary folder of the bench: the main apps root is `apps` in it, and the apps
    /// root of the space, when it has one, is `apps-demo`.
    pub(crate) root: String,
    // Dropping it removes the folder, so it comes last.
    _folder: TempDir,
}

impl Bench {
    /// A bench with nothing accepted.
    pub(crate) fn bare() -> Bench {
        Bench::build(false)
    }

    /// A bench with nothing accepted whose space has an apps root of its own, `apps-demo`,
    /// from a space file. `Space::apps_roots()` is then that root and the main one.
    pub(crate) fn with_own_apps_root() -> Bench {
        Bench::build(true)
    }

    /// A bench with nothing accepted whose one space has this name and this space file.
    /// The unit tests of a notice without a run use it: the default notification of a
    /// space is in its file, and a name of its own tells the lines of one test apart in
    /// the log, which all tests of the program share.
    pub(crate) fn with_space(space: &str, file: &str) -> Bench {
        Bench::assemble(space, |_| Some(file.to_owned()))
    }

    fn build(own_apps_root: bool) -> Bench {
        Bench::assemble("demo", |root| {
            own_apps_root.then(|| {
                std::fs::create_dir_all(format!("{root}/apps-demo")).unwrap();
                format!("apps_root = \"{root}/apps-demo\"\n")
            })
        })
    }

    /// `file` gets the root of the bench and answers with the text of the space file, or
    /// with `None` for a space without a file.
    fn assemble(space: &str, file: impl FnOnce(&str) -> Option<String>) -> Bench {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path().canonicalize().unwrap();
        let root = root.to_str().unwrap().to_owned();
        std::fs::create_dir_all(format!("{root}/spaces/{space}")).unwrap();
        std::fs::create_dir_all(format!("{root}/apps")).unwrap();
        let environment = Environment::new([
            ("PERO_DAEMON_SPACES_ROOT", format!("{root}/spaces")),
            ("PERO_DAEMON_APPS_ROOT", format!("{root}/apps")),
            ("PERO_DAEMON_DATA_ROOT", format!("{root}/data")),
            ("PERO_DAEMON_PATH", "/usr/bin:/bin".to_owned()),
        ]);
        let config = if let Some(text) = file(&root) {
            // A space file lives in `spaces.d` next to the main file.
            std::fs::create_dir_all(format!("{root}/spaces.d")).unwrap();
            std::fs::write(format!("{root}/pero.toml"), "").unwrap();
            std::fs::write(format!("{root}/spaces.d/{space}.toml"), text).unwrap();
            let main_file = format!("{root}/pero.toml");
            Config::load(Some(Path::new(&main_file)), &environment).unwrap()
        } else {
            Config::load(None, &environment).unwrap()
        };
        let spaces = Rc::new(Spaces::load(&config).unwrap());
        let files = Rc::new(FileStore::new(format!("{root}/data")).unwrap());
        let events = Rc::new(Events::default());
        let clock = Arc::new(ManualClock::new(t0()));
        let store = Rc::new(TestStore {
            files: Rc::clone(&files),
            events: Rc::clone(&events),
            clock: Arc::clone(&clock),
            refused: RefCell::default(),
            taken: Cell::new(0),
            created: RefCell::default(),
            results_read: RefCell::default(),
            held: RefCell::default(),
            held_waiting: RefCell::default(),
            calls: RefCell::default(),
            failing: RefCell::default(),
            all: RefCell::default(),
            lost: Cell::new(None),
        });
        let launcher = Rc::new(TestLauncher {
            events: Rc::clone(&events),
            clock: Arc::clone(&clock),
            auto: RefCell::new(None),
            at_once: RefCell::default(),
            wait_fails: RefCell::default(),
            stops_fail: Rc::new(Cell::new(false)),
            open: RefCell::default(),
            launches: RefCell::default(),
            alive: Cell::new(None),
            questions: RefCell::default(),
        });
        Bench {
            events,
            files,
            store,
            spaces,
            launcher,
            clock,
            root,
            _folder: folder,
        }
    }

    /// The output folder of a step of the run of the test.
    pub(crate) fn output_dir(&self, x: &str) -> String {
        self.files.step_files(&rid(), &key(x)).output_dir
    }

    /// A bench with `HEAD` + `body` accepted as version 1 of `w`.
    pub(crate) async fn new(body: &str) -> Bench {
        let bench = Bench::bare();
        bench.accept(body).await;
        bench
    }

    /// Accepts `HEAD` + `body` as the next version of `w`.
    pub(crate) async fn accept(&self, body: &str) {
        let new = NewVersion {
            space: demo(),
            workflow: w(),
            yaml: format!("{HEAD}{body}"),
            accepted_at: t0(),
            accepted_by: Actor::Daemon,
            through: AcceptedThrough::Reload,
            source_root: None,
            source_file: None,
        };
        self.files.accept_workflow(&new, None).await.unwrap();
    }

    /// A provider that records `fetch` in the events of the bench.
    pub(crate) fn provider(&self) -> Rc<TestProvider> {
        Rc::new(TestProvider {
            events: Rc::clone(&self.events),
        })
    }

    pub(crate) fn engine(&self) -> Plain {
        let clock: SharedClock = self.clock.clone();
        Engine::new(
            Rc::clone(&self.store),
            Rc::clone(&self.spaces),
            self.provider(),
            Rc::clone(&self.launcher),
            clock,
            EngineSettings::new("/usr/bin:/bin", "testhost"),
        )
    }

    pub(crate) fn gate(&self) -> Rc<TestGate> {
        Rc::new(TestGate {
            events: Rc::clone(&self.events),
            granted: RefCell::default(),
            waiting: RefCell::default(),
        })
    }

    pub(crate) fn gated(&self, gate: &Rc<TestGate>) -> Gated {
        self.engine().with_gate(Rc::clone(gate))
    }

    /// What `Engine::create` takes for a workflow value that no check has seen: the bytes
    /// of the copy are `text`, and the workflow is the one given.
    pub(crate) fn unchecked(text: &str, workflow: Workflow) -> Accepted {
        Accepted {
            version: 1,
            source_root: None,
            hash: ContentHash::of(text.as_bytes()),
            bytes: text.as_bytes().to_vec(),
            workflow,
        }
    }

    pub(crate) async fn step(&self, x: &str) -> StepState {
        self.files
            .step_state(&rid(), &key(x))
            .await
            .unwrap()
            .unwrap()
    }

    pub(crate) async fn run(&self) -> RunState {
        self.files.run_state(&rid()).await.unwrap().unwrap()
    }

    pub(crate) async fn context(&self, run: &RunRef) -> RunContext {
        self.files.run_context(run).await.unwrap().unwrap()
    }

    /// The runs that still have a marker.
    pub(crate) async fn files_active(&self) -> Vec<RunRef> {
        self.files.active_runs().await.unwrap()
    }
}
