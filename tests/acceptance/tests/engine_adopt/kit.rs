//! What the support file of task 200 lacks for the cases of this task (specification, TA2 to
//! TA8): the workflow texts, the seeding of a run as an earlier daemon left it, a launcher
//! stand-in that can end the wait of every key with or without an error and that answers
//! `is_alive` from a script, a gate that notes the two `…_again` calls, the recording
//! history, and the waits of a watch. Everything here is built from the public items of
//! `support`.
//!
//! **The looks of a watch (TA6).** [`Kit::waits_pass`] lets waits of the watch pass: each is
//! one `wait_for_pending(1)` under `within` and one `advance(WATCH_POLL)`. When it returns,
//! the last wait has completed on the clock and the run task has not run yet. The look that
//! follows a wait is made only when the test awaits again: [`Kit::looked`] is that await, one
//! more `wait_for_pending(1)`, and a test calls it before it changes anything that a look
//! reads and before it compares what was written or counted while a watch goes on. Where the
//! look after the last wait ends the watch, a test awaits an event or `end()` and never
//! `looked`.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::fs;
use std::future::poll_fn;
use std::io;
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::ExitStatus;
use std::rc::Rc;
use std::task::{Poll, Waker};

use pero_acceptance::{t0, within};
use pero_contracts::api::RunRef;
use pero_contracts::state::{
    Attempt, Exit, FailureReason, Invocation, ProcessRef, RunContext, RunState, RunStatus,
    StateFile, StepKey, StepResult, StepState, StepStatus,
};
use pero_contracts::workflow::{PoolName, Workflow};
use pero_contracts::{Clock, Duration, RunId, SharedClock, Timestamp};
use pero_engine::{
    AdoptError, Adoption, DETAIL_NO_RESULT, Engine, Gate, StartedAttempt, StartedRun, StepLaunch,
    StepLauncher, StopFn, Unlimited, WATCH_POLL,
};
use pero_state::{
    AttemptFiles, FileStore, HistoryStore, ListRunsError, NewRun, RunPage, RunQuery, RunStore,
};
use pero_wrapper::{ProcessRefError, StartError, WaitError};

use crate::support::{
    Event, Fixture, Log, RecGate, RecLauncher, RecProvider, RecStarted, RecStore, RunPermit,
    StepPermit, at, attempt, context, rid, rid_ref, run_state, start, step_state, text, waiting,
    workflow_of,
};

// ------------------------------------------------------------------ the workflow texts

/// `HOOKS` of the test cases, as task 202 has it.
pub const HOOKS: &str = "steps:\n  - {id: a, run: echo a}\non_success:\n  - {run: echo ok}\non_failure:\n  - {run: echo bad}\nalways:\n  - {run: echo end}\n";

/// `CHAINH` of the test cases, as task 202 has it.
pub const CHAINH: &str = "steps:\n  - {id: a, run: echo a}\n  - {id: b, run: echo b, needs: [a]}\non_failure:\n  - {run: echo bad}\nalways:\n  - {run: echo end}\n";

/// `PAIR` of the test cases, as task 202 has it.
pub const PAIR: &str = "steps:\n  - {id: a, run: echo a}\n  - {id: b, run: echo b}\non_failure:\n  - {run: echo bad}\nalways:\n  - {run: echo end}\nnotify:\n  failed:\n    - {run: echo nf}\n";

/// `NOTE` of the test cases, as task 202 has it.
pub const NOTE: &str = "steps:\n  - {id: a, run: echo a}\nnotify:\n  failed:\n    - {run: echo nf}\n  recovered:\n    - {run: echo nr}\n";

/// `SAFE` of the test cases.
pub const SAFE: &str = "steps:\n  - {id: a, run: echo a, safe_to_restart: true}\n  - {id: b, run: echo b, needs: [a]}\n";

/// `SAFE2` of the test cases.
pub const SAFE2: &str =
    "steps:\n  - {id: a, run: echo a, safe_to_restart: true, retries: {attempts: 2, delay: 30s}}\n";

/// `SAFE3` of the test cases.
pub const SAFE3: &str =
    "steps:\n  - {id: a, run: echo a, safe_to_restart: true, retries: {attempts: 3, delay: 30s}}\n";

/// `PAIR_SAFE` of the test cases.
pub const PAIR_SAFE: &str =
    "steps:\n  - {id: a, run: echo a}\n  - {id: b, run: echo b, safe_to_restart: true}\n";

/// `RETRY1` of the test cases.
pub const RETRY1: &str = "steps:\n  - {id: a, run: echo a, retries: {attempts: 2, delay: 30s}}\n";

/// `RETRY_PAIR` of the test cases.
pub const RETRY_PAIR: &str = "steps:\n  - {id: a, run: echo a, retries: {attempts: 2, delay: 30s}}\n  - {id: b, run: echo b}\n";

/// `TIMES` of the test cases.
pub const TIMES: &str = "steps:\n  - {id: a, run: echo a, timeout: 10s, grace: 4s}\n";

/// `SET1` of the test cases.
pub const SET1: &str =
    "steps:\n  - {id: a, run: echo a}\non_success:\n  - {run: echo ok, timeout: 90s}\n";

/// `NOTE2` of the test cases.
pub const NOTE2: &str = "steps:\n  - {id: a, run: echo a}\nnotify:\n  failed:\n    - {run: echo nf0}\n    - {run: echo nf1}\n";

/// `NOTE_PAR` of the test cases.
pub const NOTE_PAR: &str = "steps:\n  - {id: a, run: echo a}\n  - {id: b, run: echo b}\nnotify:\n  failed:\n    - {run: echo nf}\n";

/// `SRCP` of the test cases.
pub const SRCP: &str = "params:\n  region: {type: string, default: eu}\nsteps:\n  - {id: a, run: echo a, workdir: ./jobs}\n";

/// The space file `SPACE_N` of the test cases, as task 202 has it.
pub const SPACE_N: &str = "[[notify.failed]]\nrun = \"echo df\"\ntimeout = \"30s\"\n\n[[notify.recovered]]\nrun = \"echo dr\"\ntimeout = \"30s\"\n";

/// The two secret values of case 75. Both are made up.
pub const TOKEN_203: &str = "tok-203-not-real";
/// The second secret value of case 75.
pub const API_KEY_203: &str = "key-203-not-real";

// ------------------------------------------------------------------ keys, names, processes

/// The key that the text `k` names: a step, such as `a`, or an entry, such as
/// `on_success.0`.
pub fn key_of(k: &str) -> StepKey {
    match k.parse() {
        Ok(key) => key,
        Err(error) => panic!("{k:?} is no step key: {error}"),
    }
}

/// "The quartet of `K`": `K waiting`, `K running`, `start K`, `K running`.
pub fn quartet(k: &str) -> Vec<String> {
    vec![
        format!("{k} waiting"),
        format!("{k} running"),
        format!("start {k}"),
        format!("{k} running"),
    ]
}

/// The names of events that a test writes as a list of parts: a part is one name, or the
/// quartet of the entry that follows a `*`, as in `"*on_success.0"`.
pub fn sequence(parts: &[&str]) -> Vec<String> {
    let mut all = Vec::new();
    for part in parts {
        match part.strip_prefix('*') {
            Some(k) => all.extend(quartet(k)),
            None => all.push((*part).to_owned()),
        }
    }
    all
}

/// `P1` of the test cases. It is made up.
pub fn p1() -> ProcessRef {
    ProcessRef {
        pid: 4_000_001,
        start: "seed-1".to_owned(),
    }
}

/// `P2` of the test cases. It is made up.
pub fn p2() -> ProcessRef {
    ProcessRef {
        pid: 4_000_002,
        start: "seed-2".to_owned(),
    }
}

/// `Q` of the test cases: what the launcher of the kit gives an attempt where a case says
/// so.
pub fn q() -> ProcessRef {
    ProcessRef {
        pid: 4_000_009,
        start: "kit".to_owned(),
    }
}

/// `N` of the test cases: the waits of the time rule for a command with the timeout of
/// `HEAD` and the default grace.
pub fn n_waits() -> u64 {
    pero_engine::waits_until_lost(Duration::from_secs(60), Duration::from_secs(60))
}

// ------------------------------------------------------------------ the launcher

/// What the script of `is_alive` answers for a process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Liveness {
    /// `Ok(true)`.
    Alive,
    /// `Ok(false)`.
    Gone,
    /// The error that `pero_wrapper::wrapper_is_alive` gives for a process with the id 0.
    Unknown,
}

/// The end of the wait of one attempt.
struct Open {
    run_id: RunId,
    /// The text of the key of the attempt.
    key: String,
    ended: Cell<bool>,
    /// Whether the wait answers an error when it ends.
    fails: Cell<bool>,
    /// Whether the engine has polled the wait of the attempt.
    awaited: Cell<bool>,
    waiting: RefCell<Option<Waker>>,
}

/// Who waits for the engine to await an attempt.
#[derive(Default)]
struct Watchers {
    wakers: RefCell<Vec<Waker>>,
}

/// What runs at a question about a process.
type QuestionHook = Box<dyn FnOnce()>;

/// The launcher of this target (TA5): the recording launcher of the fixture, with an end of
/// the wait that a test reaches for every key and every run, with or without an error of
/// the wait, and with `is_alive` answered from a script. It starts nothing.
pub struct KitLauncher {
    inner: Rc<RecLauncher>,
    /// The attempts that were started and not yet ended, in the order of their launches.
    open: RefCell<Vec<Rc<Open>>>,
    watchers: Rc<Watchers>,
    /// Whether a started attempt gets the process `Q` in the place of that of the stand-in.
    gives_q: Cell<bool>,
    script: RefCell<Vec<(ProcessRef, Liveness)>>,
    hooks: RefCell<Vec<(ProcessRef, QuestionHook)>>,
    /// Every question, in the order of the calls.
    questions: RefCell<Vec<ProcessRef>>,
}

impl KitLauncher {
    /// Gives every attempt that is started from now on the process `Q`.
    pub fn give_q(&self) {
        self.gives_q.set(true);
    }

    /// "P is alive", "P is gone", "P is unknown": the answer of `is_alive` for this process
    /// from now on.
    pub fn script(&self, process: &ProcessRef, liveness: Liveness) {
        let mut script = self.script.borrow_mut();
        script.retain(|(named, _)| named != process);
        script.push((process.clone(), liveness));
    }

    /// Runs `hook` once, at the next question about this process, before the answer.
    pub fn at_next_question(&self, process: &ProcessRef, hook: impl FnOnce() + 'static) {
        self.hooks
            .borrow_mut()
            .push((process.clone(), Box::new(hook)));
    }

    /// "The questions of P": how often `is_alive` was asked for this process.
    pub fn questions(&self, process: &ProcessRef) -> usize {
        self.questions
            .borrow()
            .iter()
            .filter(|asked| *asked == process)
            .count()
    }

    /// How often `is_alive` was asked at all.
    pub fn all_questions(&self) -> usize {
        self.questions.borrow().len()
    }

    /// Ends the wait of the attempt of `k` of this run, with an error of the wait or
    /// without one.
    fn finish(&self, run_id: &RunId, k: &str, fails: bool) {
        let end = {
            let mut open = self.open.borrow_mut();
            let found = open
                .iter()
                .position(|end| end.run_id == *run_id && end.key == k);
            let Some(found) = found else {
                panic!("the stand-in launcher holds no open attempt of {k} of the run {run_id}");
            };
            open.remove(found)
        };
        end.fails.set(fails);
        end.ended.set(true);
        let waiting = end.waiting.borrow_mut().take();
        if let Some(waker) = waiting {
            waker.wake();
        }
    }

    /// Ends the wait of the attempt of `k` of this run: the wait answers `Ok`.
    pub fn end(&self, run_id: &RunId, k: &str) {
        self.finish(run_id, k, false);
    }

    /// Ends the wait of the attempt of `k` of this run: the wait answers an error.
    pub fn end_with_error(&self, run_id: &RunId, k: &str) {
        self.finish(run_id, k, true);
    }

    /// Completes when the engine awaits the wait of an open attempt of `k` of this run.
    async fn awaited(&self, run_id: &RunId, k: &str) {
        poll_fn(|context| {
            let found = self
                .open
                .borrow()
                .iter()
                .any(|end| end.run_id == *run_id && end.key == k && end.awaited.get());
            if found {
                return Poll::Ready(());
            }
            self.watchers
                .wakers
                .borrow_mut()
                .push(context.waker().clone());
            Poll::Pending
        })
        .await;
    }
}

impl StepLauncher for KitLauncher {
    type Started = KitStarted;

    async fn start(&self, launch: StepLaunch) -> Result<KitStarted, StartError> {
        let (run_id, key) = (launch.run_id.clone(), launch.step.to_string());
        // The launcher of the fixture records `start K`, with what the store held.
        let inner = self.inner.start(launch).await?;
        let process = if self.gives_q.get() {
            Some(q())
        } else {
            inner.process().cloned()
        };
        let end = Rc::new(Open {
            run_id,
            key,
            ended: Cell::new(false),
            fails: Cell::new(false),
            awaited: Cell::new(false),
            waiting: RefCell::new(None),
        });
        self.open.borrow_mut().push(Rc::clone(&end));
        Ok(KitStarted {
            inner,
            end,
            process,
            watchers: Rc::clone(&self.watchers),
        })
    }

    fn is_alive(&self, process: &ProcessRef) -> Result<bool, ProcessRefError> {
        self.questions.borrow_mut().push(process.clone());
        let hook = {
            let mut hooks = self.hooks.borrow_mut();
            let found = hooks.iter().position(|(named, _)| named == process);
            found.map(|found| hooks.remove(found).1)
        };
        if let Some(hook) = hook {
            hook();
        }
        let liveness = self
            .script
            .borrow()
            .iter()
            .find(|(named, _)| named == process)
            .map_or(Liveness::Unknown, |(_, liveness)| *liveness);
        match liveness {
            Liveness::Alive => Ok(true),
            Liveness::Gone => Ok(false),
            Liveness::Unknown => {
                let nobody = ProcessRef {
                    pid: 0,
                    start: process.start.clone(),
                };
                match pero_wrapper::wrapper_is_alive(&nobody) {
                    Err(error) => Err(error),
                    Ok(answer) => panic!(
                        "wrapper_is_alive answered {answer} for the process id 0, and the kit needs its error"
                    ),
                }
            }
        }
    }
}

/// An attempt that [`KitLauncher`] started.
pub struct KitStarted {
    inner: RecStarted,
    end: Rc<Open>,
    process: Option<ProcessRef>,
    watchers: Rc<Watchers>,
}

impl StartedAttempt for KitStarted {
    fn process(&self) -> Option<&ProcessRef> {
        self.process.as_ref()
    }

    fn stopper(&self) -> StopFn {
        self.inner.stopper()
    }

    async fn wait(self) -> Result<ExitStatus, WaitError> {
        let KitStarted {
            inner,
            end,
            process: _,
            watchers,
        } = self;
        poll_fn(|context| {
            if !end.awaited.replace(true) {
                let wakers: Vec<Waker> = watchers.wakers.borrow_mut().drain(..).collect();
                for waker in wakers {
                    waker.wake();
                }
            }
            if end.ended.get() {
                return Poll::Ready(());
            }
            *end.waiting.borrow_mut() = Some(context.waker().clone());
            Poll::Pending
        })
        .await;
        // The wait of the launcher of the fixture is never awaited: its end is private to
        // that file.
        drop(inner);
        if end.fails.get() {
            return Err(WaitError::Wait {
                pid: 0,
                source: io::Error::other("the stand-in launcher was told to fail this wait"),
            });
        }
        Ok(ExitStatus::from_raw(0))
    }
}

// ------------------------------------------------------------------ the gate

/// The gate of this target (TA5a): the recording gate of the fixture, with a list of the
/// calls of `run_again` and `step_again`.
pub struct KitGate {
    inner: Rc<RecGate>,
    again: RefCell<Vec<(String, Option<String>)>>,
}

impl KitGate {
    /// Gives the request for `what` its permit: `run`, or the text of a key.
    pub fn grant(&self, what: &str) {
        self.inner.grant(what);
    }

    /// "The list of the gate": `again run` and `again K` with the pool, in the order of the
    /// calls.
    pub fn again(&self) -> Vec<(String, Option<String>)> {
        self.again.borrow().clone()
    }
}

/// The list of the gate as a test writes it.
pub fn again(expected: &[(&str, Option<&str>)]) -> Vec<(String, Option<String>)> {
    expected
        .iter()
        .map(|(name, pool)| ((*name).to_owned(), pool.map(str::to_owned)))
        .collect()
}

impl Gate for KitGate {
    type RunPermit = RunPermit;
    type StepPermit = StepPermit;

    async fn run(&self, run: &RunRef, workflow: &Workflow) -> RunPermit {
        self.inner.run(run, workflow).await
    }

    async fn step(&self, run: &RunRef, step: &StepKey, pool: Option<&PoolName>) -> StepPermit {
        self.inner.step(run, step, pool).await
    }

    async fn run_again(&self, run: &RunRef, workflow: &Workflow) -> RunPermit {
        self.again.borrow_mut().push(("again run".to_owned(), None));
        self.inner.run(run, workflow).await
    }

    async fn step_again(
        &self,
        run: &RunRef,
        step: &StepKey,
        pool: Option<&PoolName>,
    ) -> StepPermit {
        self.again
            .borrow_mut()
            .push((format!("again {step}"), pool.map(ToString::to_string)));
        self.inner.step(run, step, pool).await
    }
}

// ------------------------------------------------------------------ the history

/// The recording history (TA8): it passes every call on to the `FileStore` of the fixture
/// and keeps every query, with the names of the events that the fixture held then.
pub struct RecHistory {
    inner: Rc<FileStore>,
    log: Rc<Log>,
    queries: RefCell<Vec<(RunQuery, Vec<String>)>>,
}

impl RecHistory {
    /// Every query, in the order of the calls.
    pub fn queries(&self) -> Vec<RunQuery> {
        self.queries
            .borrow()
            .iter()
            .map(|(query, _)| query.clone())
            .collect()
    }

    /// How often the history was asked.
    pub fn asked(&self) -> usize {
        self.queries.borrow().len()
    }

    /// The names of the events that the fixture held when the history was asked the first
    /// time.
    pub fn events_at_first_query(&self) -> Vec<String> {
        match self.queries.borrow().first() {
            Some((_, events)) => events.clone(),
            None => panic!("the history was never asked"),
        }
    }
}

impl HistoryStore for RecHistory {
    async fn list_runs(&self, query: &RunQuery) -> Result<RunPage, ListRunsError> {
        let events = self.log.events().iter().map(Event::name).collect();
        self.queries.borrow_mut().push((query.clone(), events));
        self.inner.list_runs(query).await
    }
}

// ------------------------------------------------------------------ documents of a seed

/// What `create_run` is given for "Seeded: W": the run `RID` of `demo/w`, `queued`, with
/// `context(W)`, the bytes of `HEAD` + W and the state `waiting` of every step of W.
pub fn new_run(body: &str) -> NewRun {
    NewRun {
        state: run_state(RunStatus::Queued, None),
        context: context(body),
        workflow: text(body).into_bytes(),
        steps: workflow_of(body)
            .steps
            .iter()
            .map(|step| waiting(step.id.as_str()))
            .collect(),
    }
}

/// `K: waiting`: the state of an entry that has not started.
pub fn entry_waiting(k: &str) -> StepState {
    StepState {
        step: key_of(k),
        ..waiting("a")
    }
}

/// An open attempt with this number that started at T0 + `started` s.
pub fn open_attempt(number: u32, started: u64) -> Attempt {
    Attempt {
        number,
        started_at: at(started),
        ..attempt()
    }
}

/// An attempt that ended with the reason `lost` and the detail `DETAIL_NO_RESULT`.
pub fn lost_attempt(number: u32, started: u64, ended: u64) -> Attempt {
    Attempt {
        ended_at: Some(at(ended)),
        reason: Some(FailureReason::Lost),
        detail: Some(DETAIL_NO_RESULT.to_owned()),
        ..open_attempt(number, started)
    }
}

/// An attempt that ended with this exit code: without a reason for 0, with the reason
/// `exit_code` otherwise.
pub fn exit_attempt(number: u32, started: u64, ended: u64, code: i32) -> Attempt {
    Attempt {
        ended_at: Some(at(ended)),
        exit_code: Some(code),
        reason: (code != 0).then_some(FailureReason::ExitCode),
        ..open_attempt(number, started)
    }
}

/// The same attempt with this process.
pub fn with_process(attempt: Attempt, process: &ProcessRef) -> Attempt {
    Attempt {
        process: Some(process.clone()),
        ..attempt
    }
}

/// The result of the attempt `n` of `k` of the run `RID`: started at T0, ended at
/// T0 + `secs` s, `exited` with this code, no `stop` and no `log_stop`.
pub fn result_of(k: &str, n: u32, secs: u64, code: i32) -> StepResult {
    StepResult {
        format: StepResult::FORMAT,
        run_id: rid(),
        step: key_of(k),
        attempt: n,
        started_at: t0(),
        ended_at: at(secs),
        exit: Exit::Exited { code },
        stop: None,
        log_stop: None,
    }
}

// ------------------------------------------------------------------ the kit

/// The engine of this target: the stand-ins of the fixture, the launcher of this file, a
/// gate and a history.
pub type Adopting<G, H> = Engine<RecStore, RecProvider, KitLauncher, G, H>;

/// The fixture of `test-cases.md`, "The fixture of `engine_adopt`": the fixture of
/// `engine_core`, the launcher of this file around its launcher, and the recording history
/// around its `FileStore`.
pub struct Kit {
    pub fx: Fixture,
    pub launcher: Rc<KitLauncher>,
    pub history: Rc<RecHistory>,
}

impl Kit {
    /// The kit with nothing accepted and no space file.
    pub fn bare() -> Kit {
        Kit::around(Fixture::bare())
    }

    /// The kit with nothing accepted, whose space `demo` has this space file.
    pub fn with_space_file(space_file: &str) -> Kit {
        Kit::around(Fixture::with_space_file(space_file))
    }

    /// The kit with `HEAD` + `body` accepted as version 1 of `w`, without a source root.
    pub async fn accepted(body: &str) -> Kit {
        Kit::around(Fixture::new(body).await)
    }

    fn around(fx: Fixture) -> Kit {
        let launcher = Rc::new(KitLauncher {
            inner: Rc::clone(&fx.launcher),
            open: RefCell::default(),
            watchers: Rc::default(),
            gives_q: Cell::new(false),
            script: RefCell::default(),
            hooks: RefCell::default(),
            questions: RefCell::default(),
        });
        let history = Rc::new(RecHistory {
            inner: Rc::clone(&fx.files),
            log: Rc::clone(&fx.log),
            queries: RefCell::default(),
        });
        Kit {
            fx,
            launcher,
            history,
        }
    }

    // -------------------------------------------------------------- the engines

    /// The engine as `Engine::new` gives it, with the launcher of the kit.
    fn engine_new(&self) -> Engine<RecStore, RecProvider, KitLauncher> {
        let clock: SharedClock = self.fx.clock.clone();
        Engine::new(
            Rc::clone(&self.fx.store),
            Rc::clone(&self.fx.spaces),
            Rc::clone(&self.fx.provider),
            Rc::clone(&self.launcher),
            clock,
            Fixture::settings(),
        )
    }

    /// The engine of the cases: the gate `Unlimited`, and the `FileStore` of the fixture as
    /// its history.
    pub fn engine(&self) -> Adopting<Unlimited, FileStore> {
        self.engine_new().with_history(Rc::clone(&self.fx.files))
    }

    /// The engine with the gate `Unlimited` and the recording history.
    pub fn engine_recording(&self) -> Adopting<Unlimited, RecHistory> {
        self.engine_new().with_history(Rc::clone(&self.history))
    }

    /// The gate of the kit around the recording gate of the fixture in the mode *by hand*.
    pub fn gate_by_hand(&self) -> Rc<KitGate> {
        Rc::new(KitGate {
            inner: self.fx.gate_by_hand(),
            again: RefCell::default(),
        })
    }

    /// The gate of the kit around the recording gate of the fixture in the mode *at once*.
    pub fn gate_at_once(&self) -> Rc<KitGate> {
        Rc::new(KitGate {
            inner: self.fx.gate_at_once(),
            again: RefCell::default(),
        })
    }

    /// The engine with this gate, and the `FileStore` of the fixture as its history.
    pub fn engine_gated<G: Gate + 'static>(&self, gate: &Rc<G>) -> Adopting<G, FileStore> {
        self.engine_new()
            .with_gate(Rc::clone(gate))
            .with_history(Rc::clone(&self.fx.files))
    }

    /// The engine with this gate and the recording history.
    pub fn engine_gated_recording(&self, gate: &Rc<KitGate>) -> Adopting<KitGate, RecHistory> {
        self.engine_new()
            .with_gate(Rc::clone(gate))
            .with_history(Rc::clone(&self.history))
    }

    // -------------------------------------------------------------- the seeding (TA3)

    /// Creates a run through a `FileStore` of its own over `<ROOT>/data`, which is not the
    /// one of the fixture, then writes these step states and these run states with it, in
    /// this order, and drops it. No event of the fixture records any of it.
    pub async fn seed_with(&self, new: &NewRun, states: &[StepState], runs: &[RunState]) {
        let store = match FileStore::new(format!("{}/data", self.fx.root)) {
            Ok(store) => store,
            Err(error) => panic!("the data root is refused for the seeding store: {error:?}"),
        };
        if let Err(error) = within("the creation of the seeded run", store.create_run(new)).await {
            panic!("the seeding store refuses the run: {error:?}");
        }
        let run = new.run_ref();
        for state in states {
            let write = store.write_step_state(&run, state);
            if let Err(error) = within("a write of the seeding store", write).await {
                panic!(
                    "the seeding store refuses the state of {}: {error:?}",
                    state.step
                );
            }
        }
        for state in runs {
            let write = store.write_run_state(state);
            if let Err(error) = within("a write of the seeding store", write).await {
                panic!(
                    "the seeding store refuses the run state {}: {error:?}",
                    state.status
                );
            }
        }
        drop(store);
    }

    /// "Seeded: W; run S; then the states".
    pub async fn seed(&self, body: &str, status: RunStatus, states: &[StepState]) {
        let runs = match status {
            RunStatus::Queued => Vec::new(),
            status => vec![run_state(status, None)],
        };
        self.seed_with(&new_run(body), states, &runs).await;
    }

    /// `SEEDED` of the test cases.
    pub fn seeded(&self) -> Invocation {
        Invocation {
            command: "echo seeded".to_owned(),
            workdir: format!("{}/apps", self.fx.root),
            machine: "oldhost".to_owned(),
            env: BTreeMap::new(),
        }
    }

    /// The state of `k` with this status and these attempts, and the invocation `SEEDED`
    /// when it has an attempt.
    pub fn state(&self, k: &str, status: StepStatus, attempts: Vec<Attempt>) -> StepState {
        StepState {
            step: key_of(k),
            invocation: (!attempts.is_empty()).then(|| self.seeded()),
            attempts,
            ..step_state("a", status)
        }
    }

    /// `x: open`.
    pub fn open(&self, k: &str) -> StepState {
        self.state(k, StepStatus::Running, vec![open_attempt(1, 0)])
    }

    /// `x: open(P)`.
    pub fn open_with(&self, k: &str, process: &ProcessRef) -> StepState {
        let attempt = with_process(open_attempt(1, 0), process);
        self.state(k, StepStatus::Running, vec![attempt])
    }

    /// `x: success(s)`.
    pub fn success(&self, k: &str, s: u64) -> StepState {
        self.state(k, StepStatus::Success, vec![exit_attempt(1, 0, s, 0)])
    }

    /// `x: failed(s)`.
    pub fn failed(&self, k: &str, s: u64) -> StepState {
        self.state(k, StepStatus::Failed, vec![exit_attempt(1, 0, s, 1)])
    }

    /// `x: lost(s)`.
    pub fn lost(&self, k: &str, s: u64) -> StepState {
        self.state(k, StepStatus::Lost, vec![lost_attempt(1, 0, s)])
    }

    /// `x: lost(s, P)`.
    pub fn lost_with(&self, k: &str, s: u64, process: &ProcessRef) -> StepState {
        let attempt = with_process(lost_attempt(1, 0, s), process);
        self.state(k, StepStatus::Lost, vec![attempt])
    }

    // -------------------------------------------------------------- the files of the run

    /// `ATT(K, n)` of the test cases.
    pub fn att(&self, k: &str, n: u32) -> AttemptFiles {
        self.fx.store.attempt_files(&rid_ref(), &key_of(k), n)
    }

    /// The file `run.json` of the run folder of this run.
    pub fn run_json(&self, run: &RunRef) -> String {
        format!("{}/run.json", self.fx.store.run_files(run).dir)
    }

    /// Replaces the file `run.json` of the run folder with the bytes of this state, as the
    /// frozen case 79 of `state_runs` does: a finished run that still has its marker.
    pub fn replace_run_json(&self, state: &RunState) {
        let bytes = match state.to_json() {
            Ok(bytes) => bytes,
            Err(error) => panic!("the run state cannot be written: {error}"),
        };
        let run = RunRef {
            space: state.space.clone(),
            workflow: state.workflow.clone(),
            run_id: state.run_id.clone(),
        };
        write_file(&self.run_json(&run), &bytes);
    }

    /// Writes these bytes as the result of the attempt `n` of `k`, as the wrapper would
    /// (TA4): the whole file under a temporary name in the attempt folder, then one rename.
    pub fn write_result(&self, k: &str, n: u32, bytes: &[u8]) {
        write_renamed(&self.att(k, n).result_file, bytes);
    }

    /// `RES(x, n, s, c)`: a result on disk.
    pub fn res(&self, k: &str, n: u32, secs: u64, code: i32) {
        self.write_result(k, n, &json(&result_of(k, n, secs, code)));
    }

    /// "A result that the storage refuses to read": an empty directory at the place of the
    /// result of the attempt `n` of `k`.
    pub fn refuse_result(&self, k: &str, n: u32) {
        let path = self.att(k, n).result_file;
        if let Err(error) = fs::create_dir_all(&path) {
            panic!("cannot create the directory {path}: {error}");
        }
    }

    /// Removes the directory of [`Kit::refuse_result`] with `std::fs::remove_dir`.
    pub fn allow_result(&self, k: &str, n: u32) {
        let path = self.att(k, n).result_file;
        if let Err(error) = fs::remove_dir(&path) {
            panic!("cannot remove the directory {path}: {error}");
        }
    }

    // -------------------------------------------------------------- adoption and time

    /// "`adopt` at T0 + s s": sets the clock and calls `adopt` of the run `RID` under
    /// `within`.
    pub async fn adopt_at<G, H>(
        &self,
        engine: &Adopting<G, H>,
        secs: u64,
    ) -> Result<Adoption, AdoptError>
    where
        G: Gate + 'static,
        H: HistoryStore + 'static,
    {
        self.fx.clock.set(at(secs));
        adopt_of(engine, &rid_ref()).await
    }

    /// "`adopt` at T0 + s s" where the case expects `Ok(Adoption::Driven(run))`.
    pub async fn driven_at<G, H>(&self, engine: &Adopting<G, H>, secs: u64) -> StartedRun
    where
        G: Gate + 'static,
        H: HistoryStore + 'static,
    {
        driven(self.adopt_at(engine, secs).await)
    }

    /// "The engine has looked": one `wait_for_pending(1)` under `within`. It returns when
    /// the engine has made the look of this moment and waits again, so it is used only
    /// where that look leaves the watch running.
    pub async fn looked(&self) {
        within(
            "the look of the watch and its next wait",
            self.fx.clock.wait_for_pending(1),
        )
        .await;
    }

    /// "n waits of the watch pass": n times, the test awaits `wait_for_pending(1)` under
    /// `within` and calls `advance(WATCH_POLL)`. The look after the last wait is not made
    /// when this returns.
    pub async fn waits_pass(&self, n: u64) {
        for _ in 0..n {
            self.looked().await;
            self.fx.clock.advance(WATCH_POLL);
        }
    }

    /// "The engine has looked", and then 32 turns of the runtime: before a comparison of
    /// what was written or counted while a watch goes on.
    pub async fn looked_and_settled(&self) {
        self.looked().await;
        self.fx.settle().await;
    }

    // -------------------------------------------------------------- the end of an attempt

    /// Every launch of `k` in the run `RID`, in the order of the calls.
    pub fn launches(&self, k: &str) -> Vec<StepLaunch> {
        let key = key_of(k);
        self.fx
            .launches()
            .into_iter()
            .filter(|launch| launch.run_id == rid() && launch.step == key)
            .collect()
    }

    /// The one launch of `k` in the run `RID`.
    pub fn launch(&self, k: &str) -> StepLaunch {
        let mut launches = self.launches(k);
        let Some(launch) = launches.pop() else {
            panic!("the launcher was not called for {k}: {:?}", self.fx.names());
        };
        assert!(
            launches.is_empty(),
            "the launcher was called more than once for {k}: {:?}",
            self.fx.names()
        );
        launch
    }

    /// The launch of `k` that the launcher got last.
    fn last_launch(&self, k: &str) -> StepLaunch {
        match self.launches(k).pop() {
            Some(launch) => launch,
            None => panic!("the launcher was not called for {k}: {:?}", self.fx.names()),
        }
    }

    /// Waits until the engine awaits the wait of an attempt of `k` that the launcher of the
    /// kit started: its launch is recorded and the state with its process is written.
    pub async fn launched(&self, k: &str) {
        within(
            &format!("the launch of {k}"),
            self.launcher.awaited(&rid(), k),
        )
        .await;
    }

    /// "`x` ends with code c at T0 + s s": awaits the launch, writes the result of that
    /// attempt, with the number of the launch, to `result_file` of the launch with one
    /// rename, sets the clock, and ends the wait.
    pub async fn ends(&self, k: &str, secs: u64, code: i32) {
        self.ends_at(k, at(secs), code).await;
    }

    /// The same, `later` seconds after the moment that the clock shows when the attempt is
    /// launched.
    pub async fn ends_after(&self, k: &str, later: u64, code: i32) {
        self.launched(k).await;
        let Some(moment) = self.fx.clock.now().checked_add(Duration::from_secs(later)) else {
            panic!("the clock cannot be moved by {later} s");
        };
        self.ends_at(k, moment, code).await;
    }

    async fn ends_at(&self, k: &str, moment: Timestamp, code: i32) {
        self.launched(k).await;
        let launch = self.last_launch(k);
        let result = StepResult {
            // The attempt started at the moment that the clock still shows.
            started_at: self.fx.clock.now(),
            ended_at: moment,
            ..result_of(k, launch.attempt, 0, code)
        };
        write_renamed(&launch.result_file, &json(&result));
        self.fx.clock.set(moment);
        self.launcher.end(&rid(), k);
    }

    /// "The wait of `x` ends with no result at T0 + s s".
    pub async fn ends_without(&self, k: &str, secs: u64) {
        self.launched(k).await;
        self.fx.clock.set(at(secs));
        self.launcher.end(&rid(), k);
    }

    /// "The wait of `x` ends with an error and no result at T0 + s s".
    pub async fn ends_with_error(&self, k: &str, secs: u64) {
        self.launched(k).await;
        self.fx.clock.set(at(secs));
        self.launcher.end_with_error(&rid(), k);
    }

    // -------------------------------------------------------------- what was written

    /// The documents of the writes of the state of `k`, in their order, for every run.
    pub fn writes(&self, k: &str) -> Vec<StepState> {
        let key = key_of(k);
        self.fx
            .events()
            .into_iter()
            .filter_map(|event| match event {
                Event::Step { state, .. } if state.step == key => Some(*state),
                _ => None,
            })
            .collect()
    }

    /// The documents of the writes of a step state that have this name, such as
    /// `a waiting_for_retry`, in their order.
    pub fn written(&self, name: &str) -> Vec<StepState> {
        self.fx
            .events()
            .into_iter()
            .filter_map(|event| match event {
                Event::Step { ref state, .. } if event.name() == name => Some((**state).clone()),
                _ => None,
            })
            .collect()
    }

    /// The one write of a step state that has this name.
    pub fn one_written(&self, name: &str) -> StepState {
        let mut written = self.written(name);
        let Some(state) = written.pop() else {
            panic!("no write {name:?} in {:?}", self.fx.names());
        };
        assert!(
            written.is_empty(),
            "more than one write {name:?} in {:?}",
            self.fx.names()
        );
        state
    }

    /// The names of the events that are a write or a launch.
    pub fn writes_and_launches(&self) -> Vec<String> {
        self.fx
            .events()
            .iter()
            .filter(|event| event.is_write() || event.is_launch())
            .map(Event::name)
            .collect()
    }

    /// The names of the events after the `times`-th event of this name.
    pub fn names_after(&self, name: &str, times: usize) -> Vec<String> {
        let names = self.fx.names();
        let mut seen = 0;
        for (index, event) in names.iter().enumerate() {
            if event == name {
                seen += 1;
                if seen == times {
                    return names[index + 1..].to_vec();
                }
            }
        }
        panic!("no {times} events {name:?} in {names:?}");
    }

    /// The names of the writes after the `times`-th event of this name.
    pub fn write_names_after(&self, name: &str, times: usize) -> Vec<String> {
        let events = self.fx.events();
        let mut seen = 0;
        for (index, event) in events.iter().enumerate() {
            if event.name() == name {
                seen += 1;
                if seen == times {
                    return events[index + 1..]
                        .iter()
                        .filter(|event| event.is_write())
                        .map(Event::name)
                        .collect();
                }
            }
        }
        panic!("no {times} events {name:?} in {:?}", self.fx.names());
    }

    /// The state of `k` of the run `RID` that the store holds, if it holds one.
    pub async fn stored_opt(&self, k: &str) -> Option<StepState> {
        let (run, key) = (rid_ref(), key_of(k));
        let read = self.fx.store.step_state(&run, &key);
        match within("a step state of the store", read).await {
            Ok(state) => state,
            Err(error) => panic!("the store cannot read the state of {k}: {error:?}"),
        }
    }

    /// The state of `k` of the run `RID` that the store holds.
    pub async fn stored(&self, k: &str) -> StepState {
        match self.stored_opt(k).await {
            Some(state) => state,
            None => panic!("the store has no state of {k}"),
        }
    }

    /// The status of the run `RID` that the store holds.
    pub async fn run_status(&self) -> RunStatus {
        self.fx.stored_run(&rid_ref()).await.status
    }

    /// `HENV(K, S, F)` of the test cases, written by hand: the variables of `ENV(x)` of 200
    /// with the output folder of `K`, and the six variables of a close.
    pub fn henv(&self, k: &str, status: &str, failed_step: &str) -> BTreeMap<String, String> {
        let StepKey::Entry { list, .. } = key_of(k) else {
            panic!("{k:?} is no entry");
        };
        let out = self.fx.store.step_files(&rid_ref(), &key_of(k)).output_dir;
        let mut env = self.fx.env("a");
        for (name, value) in [
            ("PERO_OUTPUT_DIR", out),
            ("PERO_SPACE", "demo".to_owned()),
            ("PERO_WORKFLOW", "w".to_owned()),
            ("PERO_RUN_DIR", self.fx.run_files().dir),
            ("PERO_EVENT", list.to_string()),
            ("PERO_RUN_STATUS", status.to_owned()),
            ("PERO_FAILED_STEP", failed_step.to_owned()),
        ] {
            env.insert(name.to_owned(), value);
        }
        env
    }

    // -------------------------------------------------------------- earlier runs

    /// "An earlier run `P(s, X)`" as task 202 defines it: a run of `demo/w` whose id is that
    /// of T0 − `s` s with the entropy 7, created through the `FileStore` of the fixture with
    /// the documents of a run of `HEAD` + `body`, and then written once with the status `X`.
    /// No event of the fixture records it.
    pub async fn earlier(&self, body: &str, s: u64, status: RunStatus) -> RunRef {
        let Some(started_at) = t0().checked_sub(Duration::from_secs(s)) else {
            panic!("T0 − {s} s is no timestamp");
        };
        let run_id = RunId::new(started_at, 7);
        let state = RunState {
            run_id: run_id.clone(),
            started_at,
            ..run_state(RunStatus::Queued, None)
        };
        let new = NewRun {
            state: state.clone(),
            context: RunContext {
                run_id: run_id.clone(),
                started_at,
                ..context(body)
            },
            workflow: text(body).into_bytes(),
            steps: workflow_of(body)
                .steps
                .iter()
                .map(|step| StepState {
                    run_id: run_id.clone(),
                    ..waiting(step.id.as_str())
                })
                .collect(),
        };
        let run = new.run_ref();
        let files = &self.fx.files;
        if let Err(error) = within("the creation of an earlier run", files.create_run(&new)).await {
            panic!("the store refuses the earlier run {run_id}: {error:?}");
        }
        let finished = matches!(
            status,
            RunStatus::Success | RunStatus::Failed | RunStatus::Cancelled
        );
        let written = RunState {
            status,
            ended_at: finished
                .then(|| started_at.checked_add(Duration::from_secs(1)))
                .flatten(),
            ..state
        };
        let write = files.write_run_state(&written);
        if let Err(error) = within("the write of an earlier run", write).await {
            panic!("the store refuses the state {status} of the earlier run {run_id}: {error:?}");
        }
        run
    }
}

// ------------------------------------------------------------------ small things

/// `adopt` of this run under `within`.
pub async fn adopt_of<G, H>(engine: &Adopting<G, H>, run: &RunRef) -> Result<Adoption, AdoptError>
where
    G: Gate + 'static,
    H: HistoryStore + 'static,
{
    within("the answer of adopt", engine.adopt(run)).await
}

/// `start_run` with the start of the fixture, whose run id is `RID`, under `within`. The
/// case expects it to succeed.
pub async fn start_run<G, H>(engine: &Adopting<G, H>) -> StartedRun
where
    G: Gate + 'static,
    H: HistoryStore + 'static,
{
    match within("the answer of start_run", engine.start_run(start())).await {
        Ok(run) => run,
        Err(error) => panic!("start_run failed: {error:?}"),
    }
}

/// The run of an answer that the case expects to be `Ok(Adoption::Driven(run))`.
pub fn driven(answer: Result<Adoption, AdoptError>) -> StartedRun {
    match answer {
        Ok(Adoption::Driven(run)) => run,
        other => panic!("adopt did not answer Ok(Driven): {other:?}"),
    }
}

/// The bytes of a document.
pub fn json<T: StateFile>(document: &T) -> Vec<u8> {
    match document.to_json() {
        Ok(bytes) => bytes,
        Err(error) => panic!("a document of the test cannot be written: {error}"),
    }
}

/// Writes a file, which must succeed.
pub fn write_file(path: &str, bytes: &[u8]) {
    if let Err(error) = fs::write(path, bytes) {
        panic!("cannot write the file {path}: {error}");
    }
}

/// Removes a file, which must succeed.
pub fn remove_file(path: &str) {
    if let Err(error) = fs::remove_file(path) {
        panic!("cannot remove the file {path}: {error}");
    }
}

/// Writes a file as the wrapper writes a result: the whole file under a temporary name next
/// to its place, then one rename. The folder is created when it is missing.
pub fn write_renamed(file: &str, bytes: &[u8]) {
    let path = Path::new(file);
    if let Some(parent) = path.parent()
        && let Err(error) = fs::create_dir_all(parent)
    {
        panic!("cannot create the folder {}: {error}", parent.display());
    }
    let temporary = format!("{file}.stand-in");
    write_file(&temporary, bytes);
    if let Err(error) = fs::rename(&temporary, path) {
        panic!("cannot move the file to {file}: {error}");
    }
}

/// The one attempt of a state, which the case expects to have exactly one.
pub fn one_attempt(state: &StepState) -> &Attempt {
    let [attempt] = state.attempts.as_slice() else {
        panic!("{} has not one attempt: {state:?}", state.step);
    };
    attempt
}
