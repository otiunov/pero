//! What the frozen support file of task 200 and the frozen kits of the tasks 202, 203 and 205
//! lack for the cases of this task (specification, TC2 to TC9): the workflow texts of the
//! task, the launcher of the kit with its list of stops, the provider of the kit, the counting
//! clock, the engines of the cases, `cancel` and `adopt` under the watchdog, the end of an
//! attempt with the answer of the wait that a case names, and the words of
//! `tasks/204-engine-cancel/test-cases.md`, "The fixture of `engine_cancel`".
//!
//! Everything here is built from the public items of those files and of `pero_engine`. The
//! launchers and the engines of the frozen kits are used in no case (TC2): the kit of 203 is
//! taken for its fixture, its recording history, its seeding, its waits of a watch and its
//! expected documents only.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::future::poll_fn;
use std::io;
use std::ops::Deref;
use std::os::unix::process::ExitStatusExt;
use std::path::PathBuf;
use std::process::ExitStatus;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Poll, Waker};

use pero_acceptance::within;
use pero_config::{SecretProvider, SecretValue, SecretsError};
use pero_contracts::api::{RunRef, RunSummary};
use pero_contracts::state::{
    Attempt, Exit, FailureReason, NotRunReason, ProcessRef, RunRequest, RunRequestKind, RunState,
    RunStatus, StepKey, StepResult, StepState, StepStatus, StopCause,
};
use pero_contracts::workflow::SecretName;
use pero_contracts::{Clock, ManualClock, RunId, SharedClock, Sleep, SpaceName, Timestamp};
use pero_engine::{
    AdoptError, Adoption, Cancel, CancelError, DETAIL_STOPPED_EARLY, Engine, Gate, NoChecker,
    NoHistory, ResultChecker, RunError, StartedAttempt, StartedRun, StepLaunch, StepLauncher,
    StopFn, Unlimited,
};
use pero_state::HistoryStore;
use pero_wrapper::{ProcessRefError, StartError, StopError, StopRequest, WaitError};

use crate::adopt_kit::{Kit, json, key_of, new_run, p1, p2, q, result_of, write_renamed};
use crate::support::{
    Event, Fixture, Log, RecGate, RecLauncher, RecProvider, RecStore, alice, at, rid, rid_ref,
    run_state, start,
};

// ------------------------------------------------------------------ the workflow texts

/// `SEC1` of the test cases.
pub const SEC1: &str =
    "steps:\n  - {id: a, run: echo a, secrets: [TOKEN]}\n  - {id: b, run: echo b, needs: [a]}\n";

/// `RETRY3` of the test cases.
pub const RETRY3: &str = "steps:\n  - {id: a, run: echo a, retries: {attempts: 3, delay: 10m}}\n  - {id: b, run: echo b, needs: [a]}\n";

/// `SAFE` of the test cases.
pub const SAFE: &str = "steps:\n  - {id: a, run: echo a, safe_to_restart: true}\n  - {id: b, run: echo b, needs: [a]}\n";

/// `FAILB` of the test cases.
pub const FAILB: &str = "steps:\n  - {id: a, run: echo a}\n  - {id: b, run: echo b, needs: [a]}\n  - {id: c, run: echo c}\n  - {id: d, run: echo d, needs: [c]}\n";

/// `OK2` of the test cases.
pub const OK2: &str = "steps:\n  - {id: a, run: echo a}\non_success:\n  - {run: echo s0}\n  - {run: echo s1}\nalways:\n  - {run: echo e0}\n";

/// The workflow of the third form of case 57 (design review 2, N3): one `always` entry, which
/// names a secret.
pub const ENDSEC: &str =
    "steps:\n  - {id: a, run: echo a}\nalways:\n  - {run: echo e0, secrets: [TOKEN]}\n";

/// The value of the secret `TOKEN` in the cases of this task. It is made up.
pub const TOKEN_204: &str = "tok-204-not-real";

// ------------------------------------------------------------------ the list of the kit

/// One record of the kit (TC4): a call of a `StopFn` or of `StepLauncher::request_stop`.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Record {
    /// `stop k` or `request_stop P`.
    name: String,
    /// How many events the list of the fixture held at that moment.
    events: usize,
}

/// The list of the kit, which every `StopFn` of the kit and the launcher of the kit share.
struct Records {
    log: Rc<Log>,
    list: RefCell<Vec<Record>>,
    waiting: RefCell<Vec<Waker>>,
}

impl Records {
    fn push(&self, name: String) {
        let events = self.log.events().len();
        self.list.borrow_mut().push(Record { name, events });
        let waiting: Vec<Waker> = self.waiting.borrow_mut().drain(..).collect();
        for waker in waiting {
            waker.wake();
        }
    }
}

/// The name of a process in a record: `P1`, `P2`, `Q`, or its two members.
fn process_name(process: &ProcessRef) -> String {
    if *process == p1() {
        "P1".to_owned()
    } else if *process == p2() {
        "P2".to_owned()
    } else if *process == q() {
        "Q".to_owned()
    } else {
        format!("{}/{}", process.pid, process.start)
    }
}

// ------------------------------------------------------------------ the launcher

/// How the wait of an attempt answers when the test ends it (TC3.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wait {
    /// `Ok` with the exit status 0.
    Exit0,
    /// `Ok` with an exit by the signal with this number.
    Signal(i32),
    /// An error of the wait.
    Error,
}

/// The end of the wait of one attempt.
struct Open {
    run_id: RunId,
    /// The text of the key of the attempt.
    key: String,
    /// The answer of the wait, once the test has ended it.
    answer: Cell<Option<Wait>>,
    /// Whether the engine has polled the wait of the attempt.
    awaited: Cell<bool>,
    waiting: RefCell<Option<Waker>>,
}

/// A start that the launcher holds back.
#[derive(Default)]
struct HeldStart {
    /// `Some(refused)` once the test has released the start.
    released: Cell<Option<bool>>,
    waiting: RefCell<Option<Waker>>,
}

/// Who waits for the engine to await an attempt.
#[derive(Default)]
struct Watchers {
    wakers: RefCell<Vec<Waker>>,
}

/// The launcher of the kit (TC3): the recording launcher of the fixture, which records
/// `start K`, and around it what the cases of a cancel need. It starts nothing.
pub struct Launcher {
    inner: Rc<RecLauncher>,
    records: Rc<Records>,
    /// The attempts that were started and not yet ended, in the order of their launches.
    open: RefCell<Vec<Rc<Open>>>,
    watchers: Rc<Watchers>,
    /// Whether a started attempt gets no process.
    without_process: Cell<bool>,
    /// The processes that are alive. Every other process is gone.
    alive: RefCell<Vec<ProcessRef>>,
    /// Every question of `is_alive`, in the order of the calls.
    questions: RefCell<Vec<ProcessRef>>,
    /// The keys whose `StopFn` answers an error.
    failing_stops: Rc<RefCell<Vec<String>>>,
    /// The processes for which `request_stop` answers an error.
    failing_requests: RefCell<Vec<ProcessRef>>,
    /// The starts that are held back, by the text of the key.
    held: RefCell<BTreeMap<String, Rc<HeldStart>>>,
}

impl Launcher {
    /// "Without a process": gives every attempt that is started from now on no process.
    pub fn without_process(&self) {
        self.without_process.set(true);
    }

    /// "P is alive": `is_alive` answers `Ok(true)` for this process from now on.
    pub fn alive(&self, process: &ProcessRef) {
        let mut alive = self.alive.borrow_mut();
        if !alive.contains(process) {
            alive.push(process.clone());
        }
    }

    /// "P is gone": `is_alive` answers `Ok(false)` for this process from now on, as it does
    /// for every process that no case has named alive.
    pub fn gone(&self, process: &ProcessRef) {
        self.alive.borrow_mut().retain(|named| named != process);
    }

    /// "The questions of P": how often `is_alive` was called with this process.
    pub fn questions(&self, process: &ProcessRef) -> usize {
        self.questions
            .borrow()
            .iter()
            .filter(|asked| *asked == process)
            .count()
    }

    /// How often `is_alive` was called at all.
    pub fn all_questions(&self) -> usize {
        self.questions.borrow().len()
    }

    /// Makes the `StopFn` of every attempt of `k` answer `Err(StopError::Refused)` with the
    /// process id of `Q`.
    pub fn fail_stop(&self, k: &str) {
        self.failing_stops.borrow_mut().push(k.to_owned());
    }

    /// Makes `request_stop` of this process answer `Err(StopError::Refused)` with its id.
    pub fn fail_request(&self, process: &ProcessRef) {
        self.failing_requests.borrow_mut().push(process.clone());
    }

    /// "The launcher holds the start of `k`": the answer of the next `start` for `k` stays
    /// pending, after the event `start k`, until the test releases it.
    pub fn hold_start(&self, k: &str) {
        self.held
            .borrow_mut()
            .insert(k.to_owned(), Rc::new(HeldStart::default()));
    }

    fn release(&self, k: &str, refused: bool) {
        let Some(held) = self.held.borrow().get(k).cloned() else {
            panic!("the launcher of the kit holds no start of {k}");
        };
        held.released.set(Some(refused));
        let waiting = held.waiting.borrow_mut().take();
        if let Some(waker) = waiting {
            waker.wake();
        }
    }

    /// "The start is released": the held start of `k` answers with the started attempt.
    pub fn release_start(&self, k: &str) {
        self.release(k, false);
    }

    /// "The start is released, refused": the held start of `k` answers `StartError::Spawn`.
    pub fn refuse_start(&self, k: &str) {
        self.release(k, true);
    }

    /// Ends the wait of the attempt of `k` of this run that was started first and has not
    /// ended, with this answer.
    pub fn end(&self, run_id: &RunId, k: &str, answer: Wait) {
        let end = {
            let mut open = self.open.borrow_mut();
            let found = open
                .iter()
                .position(|end| end.run_id == *run_id && end.key == k);
            match found {
                Some(found) => open.remove(found),
                None => {
                    panic!("the launcher of the kit holds no open attempt of {k} of {run_id}")
                }
            }
        };
        end.answer.set(Some(answer));
        let waiting = end.waiting.borrow_mut().take();
        if let Some(waker) = waiting {
            waker.wake();
        }
    }

    /// Completes when the engine has polled the wait of an open attempt of `k` of this run.
    async fn awaited(&self, run_id: &RunId, k: &str) {
        poll_fn(|context| {
            let awaited = self
                .open
                .borrow()
                .iter()
                .any(|end| end.run_id == *run_id && end.key == k && end.awaited.get());
            if awaited {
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

impl StepLauncher for Launcher {
    type Started = Started;

    async fn start(&self, launch: StepLaunch) -> Result<Started, StartError> {
        let (run_id, key) = (launch.run_id.clone(), launch.step.to_string());
        // The launcher of the fixture records `start K`, with what the store held. Its own
        // attempt is dropped: its stop would fail the fixture (200 Y2), and its wait always
        // answers the exit status 0.
        drop(self.inner.start(launch).await?);

        let held = self.held.borrow().get(&key).cloned();
        if let Some(held) = held {
            let refused = poll_fn(|context| match held.released.get() {
                Some(refused) => Poll::Ready(refused),
                None => {
                    *held.waiting.borrow_mut() = Some(context.waker().clone());
                    Poll::Pending
                }
            })
            .await;
            self.held.borrow_mut().remove(&key);
            if refused {
                return Err(StartError::Spawn {
                    executable: PathBuf::from("/nonexistent/pero"),
                    source: io::Error::new(io::ErrorKind::NotFound, "no such program"),
                });
            }
        }

        let end = Rc::new(Open {
            run_id,
            key: key.clone(),
            answer: Cell::new(None),
            awaited: Cell::new(false),
            waiting: RefCell::new(None),
        });
        self.open.borrow_mut().push(Rc::clone(&end));
        Ok(Started {
            process: (!self.without_process.get()).then(q),
            key,
            end,
            records: Rc::clone(&self.records),
            failing_stops: Rc::clone(&self.failing_stops),
            watchers: Rc::clone(&self.watchers),
        })
    }

    fn is_alive(&self, process: &ProcessRef) -> Result<bool, ProcessRefError> {
        self.questions.borrow_mut().push(process.clone());
        Ok(self.alive.borrow().contains(process))
    }

    fn request_stop(&self, process: &ProcessRef) -> Result<StopRequest, StopError> {
        self.records
            .push(format!("request_stop {}", process_name(process)));
        if self.failing_requests.borrow().contains(process) {
            return Err(StopError::Refused { pid: process.pid });
        }
        Ok(StopRequest::Sent)
    }
}

/// An attempt that [`Launcher`] started.
pub struct Started {
    process: Option<ProcessRef>,
    key: String,
    end: Rc<Open>,
    records: Rc<Records>,
    failing_stops: Rc<RefCell<Vec<String>>>,
    watchers: Rc<Watchers>,
}

impl StartedAttempt for Started {
    fn process(&self) -> Option<&ProcessRef> {
        self.process.as_ref()
    }

    fn stopper(&self) -> StopFn {
        let records = Rc::clone(&self.records);
        let failing = Rc::clone(&self.failing_stops);
        let key = self.key.clone();
        Box::new(move || {
            records.push(format!("stop {key}"));
            if failing.borrow().contains(&key) {
                return Err(StopError::Refused { pid: q().pid });
            }
            Ok(StopRequest::Sent)
        })
    }

    async fn wait(self) -> Result<ExitStatus, WaitError> {
        let Started { end, watchers, .. } = self;
        let answer = poll_fn(|context| {
            if !end.awaited.replace(true) {
                let wakers: Vec<Waker> = watchers.wakers.borrow_mut().drain(..).collect();
                for waker in wakers {
                    waker.wake();
                }
            }
            if let Some(answer) = end.answer.get() {
                return Poll::Ready(answer);
            }
            *end.waiting.borrow_mut() = Some(context.waker().clone());
            Poll::Pending
        })
        .await;
        match answer {
            Wait::Exit0 => Ok(ExitStatus::from_raw(0)),
            // The wait status of a process that a signal ended is the number of the signal.
            Wait::Signal(signal) => Ok(ExitStatus::from_raw(signal)),
            Wait::Error => Err(WaitError::Wait {
                pid: 0,
                source: io::Error::other("the launcher of the kit was told to fail this wait"),
            }),
        }
    }
}

// ------------------------------------------------------------------ the provider

/// A `fetch` that the provider holds back.
#[derive(Default)]
struct HeldFetch {
    released: Cell<bool>,
    waiting: RefCell<Option<Waker>>,
}

/// The provider of the kit (TC5): the recording provider of the fixture, which records
/// `fetch` and answers from its table or refuses, and a hold of the answer of a `fetch`.
pub struct Provider {
    inner: Rc<RecProvider>,
    /// Whether the next `fetch` is held back.
    hold_next: Cell<bool>,
    held: RefCell<Option<Rc<HeldFetch>>>,
}

impl Provider {
    /// "The provider of the kit holds its next `fetch`": the answer of the next `fetch` stays
    /// pending, after the event `fetch`, until the test releases it.
    pub fn hold_next_fetch(&self) {
        self.hold_next.set(true);
    }

    /// "The fetch is released."
    pub fn release_fetch(&self) {
        let Some(held) = self.held.borrow_mut().take() else {
            panic!("the provider of the kit holds no fetch");
        };
        held.released.set(true);
        let waiting = held.waiting.borrow_mut().take();
        if let Some(waker) = waiting {
            waker.wake();
        }
    }
}

impl SecretProvider for Provider {
    async fn names(
        &self,
        space: &SpaceName,
    ) -> Result<std::collections::BTreeSet<SecretName>, SecretsError> {
        self.inner.names(space).await
    }

    async fn fetch(
        &self,
        space: &SpaceName,
        names: &[SecretName],
    ) -> Result<BTreeMap<SecretName, SecretValue>, SecretsError> {
        // The provider of the fixture records `fetch` and gives the answer, or its refusal.
        let answer = self.inner.fetch(space, names).await;
        if self.hold_next.replace(false) {
            let held = Rc::new(HeldFetch::default());
            *self.held.borrow_mut() = Some(Rc::clone(&held));
            poll_fn(|context| {
                if held.released.get() {
                    return Poll::Ready(());
                }
                *held.waiting.borrow_mut() = Some(context.waker().clone());
                Poll::Pending
            })
            .await;
        }
        answer
    }
}

// ------------------------------------------------------------------ the counting clock

/// The clock of the engines of the kit: the `ManualClock` of the fixture, with a count of the
/// sleeps that were made, as the counting clock of the frozen check kit is. The default
/// `sleep` of the trait reaches `sleep_until`, so every sleep is counted once.
pub struct CountingClock {
    inner: Arc<ManualClock>,
    sleeps: AtomicUsize,
}

impl Clock for CountingClock {
    fn now(&self) -> Timestamp {
        self.inner.now()
    }

    fn sleep_until(&self, deadline: Timestamp) -> Sleep {
        self.sleeps.fetch_add(1, Ordering::SeqCst);
        self.inner.sleep_until(deadline)
    }
}

// ------------------------------------------------------------------ the rig

/// The engine of this target with the gate `G`, the history `H` and the checker `C`.
pub type Cancelling<G = Unlimited, H = NoHistory, C = NoChecker> =
    Engine<RecStore, Provider, Launcher, G, H, C>;

/// The fixture of `test-cases.md`, "The fixture of `engine_cancel`": the kit of
/// `engine_adopt` for its fixture, its recording history, its seeding and its words, with
/// the launcher, the provider and the list of this file. It reads as that kit; what this
/// type defines under the same name stands before it.
pub struct Rig {
    kit: Kit,
    /// The launcher of the kit (TC3). The field of the same name of the frozen kit, its own
    /// launcher, is used in no case.
    pub launcher: Rc<Launcher>,
    /// The provider of the kit (TC5).
    pub provider: Rc<Provider>,
    records: Rc<Records>,
    clock: Arc<CountingClock>,
}

impl Deref for Rig {
    type Target = Kit;

    fn deref(&self) -> &Kit {
        &self.kit
    }
}

impl Rig {
    /// The rig with nothing accepted.
    pub fn bare() -> Rig {
        Rig::around(Kit::bare())
    }

    /// The rig with `HEAD` + `body` accepted as version 1 of `w`.
    pub async fn accepted(body: &str) -> Rig {
        Rig::around(Kit::accepted(body).await)
    }

    fn around(kit: Kit) -> Rig {
        let records = Rc::new(Records {
            log: Rc::clone(&kit.fx.log),
            list: RefCell::default(),
            waiting: RefCell::default(),
        });
        let launcher = Rc::new(Launcher {
            inner: Rc::clone(&kit.fx.launcher),
            records: Rc::clone(&records),
            open: RefCell::default(),
            watchers: Rc::default(),
            without_process: Cell::new(false),
            alive: RefCell::default(),
            questions: RefCell::default(),
            failing_stops: Rc::default(),
            failing_requests: RefCell::default(),
            held: RefCell::default(),
        });
        let provider = Rc::new(Provider {
            inner: Rc::clone(&kit.fx.provider),
            hold_next: Cell::new(false),
            held: RefCell::default(),
        });
        let clock = Arc::new(CountingClock {
            inner: Arc::clone(&kit.fx.clock),
            sleeps: AtomicUsize::new(0),
        });
        Rig {
            kit,
            launcher,
            provider,
            records,
            clock,
        }
    }

    // -------------------------------------------------------------- the engine

    /// "The engine": `Engine::new` with the store and the spaces of the fixture, the provider
    /// and the launcher of the kit, the clock of the fixture behind its count of sleeps, and
    /// `Fixture::settings()`. A case gives it a gate, a history or a checker with the
    /// `with_…` methods of the engine.
    pub fn engine(&self) -> Cancelling {
        let clock: SharedClock = self.clock.clone();
        Engine::new(
            Rc::clone(&self.kit.fx.store),
            Rc::clone(&self.kit.fx.spaces),
            Rc::clone(&self.provider),
            Rc::clone(&self.launcher),
            clock,
            Fixture::settings(),
        )
    }

    /// "The gate by hand": the recording gate of the frozen support file (TC10). It stands
    /// before the method of the same name of the frozen kit, whose gate is not used here.
    pub fn gate_by_hand(&self) -> Rc<RecGate> {
        self.kit.fx.gate_by_hand()
    }

    /// "The gate at once": the recording gate of the frozen support file (TC10).
    pub fn gate_at_once(&self) -> Rc<RecGate> {
        self.kit.fx.gate_at_once()
    }

    /// How many sleeps the engines of this rig have made.
    pub fn sleeps(&self) -> usize {
        self.clock.sleeps.load(Ordering::SeqCst)
    }

    /// "`cancel` at T0 + s s": sets the clock and calls `cancel` of the run `RID` by `alice`
    /// under `within`.
    pub async fn cancel_at<G, H, C>(
        &self,
        engine: &Cancelling<G, H, C>,
        secs: u64,
    ) -> Result<Cancel, CancelError>
    where
        G: Gate + 'static,
        H: HistoryStore + 'static,
        C: ResultChecker + 'static,
    {
        self.kit.fx.clock.set(at(secs));
        cancel_of(engine, &rid_ref()).await
    }

    /// "`adopt` at T0 + s s": sets the clock and calls `adopt` of the run `RID` under
    /// `within`.
    pub async fn adopt_at<G, H, C>(
        &self,
        engine: &Cancelling<G, H, C>,
        secs: u64,
    ) -> Result<Adoption, AdoptError>
    where
        G: Gate + 'static,
        H: HistoryStore + 'static,
        C: ResultChecker + 'static,
    {
        self.kit.fx.clock.set(at(secs));
        adopt_of(engine, &rid_ref()).await
    }

    /// "`adopt` at T0 + s s" where the case expects `Ok(Adoption::Driven(run))`.
    pub async fn driven_at<G, H, C>(&self, engine: &Cancelling<G, H, C>, secs: u64) -> StartedRun
    where
        G: Gate + 'static,
        H: HistoryStore + 'static,
        C: ResultChecker + 'static,
    {
        adopted(self.adopt_at(engine, secs).await)
    }

    // -------------------------------------------------------------- the seeding (TC6)

    /// "Seeded: W; the run state S with the requests `[REQ(s), …]`; then the states": the
    /// seeding of 203 TA3, with the run state written last, with its requests.
    pub async fn seed_requested(
        &self,
        body: &str,
        status: RunStatus,
        states: &[StepState],
        requests: &[u64],
    ) {
        let state = requested(run_state(status, None), requests);
        self.kit.seed_with(&new_run(body), states, &[state]).await;
    }

    /// The step states of the cases 34 and 46, which cannot be taken up: `a: open(P1)`; `b`
    /// with the status `running` and no attempt; `c: lost(5, P2)`.
    pub fn unusable(&self) -> Vec<StepState> {
        vec![
            self.kit.open_with("a", &p1()),
            self.kit.state("b", StepStatus::Running, Vec::new()),
            self.kit.lost_with("c", 5, &p2()),
        ]
    }

    /// The file of the workflow copy of the run `RID`.
    pub fn workflow_copy(&self) -> String {
        format!("{}/workflow.yaml", self.kit.fx.run_files().dir)
    }

    /// The file of the state of the step `x` of the run `RID`.
    pub fn state_file(&self, x: &str) -> String {
        format!("{}/state.json", self.kit.fx.step_files(x).dir)
    }

    // -------------------------------------------------------------- the list of the kit

    /// The names of the records of the kit, in their order.
    pub fn records(&self) -> Vec<String> {
        self.records
            .list
            .borrow()
            .iter()
            .map(|record| record.name.clone())
            .collect()
    }

    /// How many records of the kit have this name.
    pub fn recorded(&self, name: &str) -> usize {
        self.records
            .list
            .borrow()
            .iter()
            .filter(|record| record.name == name)
            .count()
    }

    /// The records of the kit that are a call of a `StopFn`.
    pub fn stops(&self) -> Vec<String> {
        self.records()
            .into_iter()
            .filter(|name| name.starts_with("stop "))
            .collect()
    }

    /// The records of the kit that are a call of `StepLauncher::request_stop`.
    pub fn stop_requests(&self) -> Vec<String> {
        self.records()
            .into_iter()
            .filter(|name| name.starts_with("request_stop "))
            .collect()
    }

    /// Waits until the list of the kit holds a record of this name: "`stop k` was awaited".
    pub async fn record_seen(&self, name: &str) {
        let seen = poll_fn(|context| {
            if self.recorded(name) > 0 {
                return Poll::Ready(());
            }
            self.records
                .waiting
                .borrow_mut()
                .push(context.waker().clone());
            Poll::Pending
        });
        within(&format!("the record {name:?} of the kit"), seen).await;
    }

    /// "The merged list" (TC4): the names of the events of the fixture, with every record of
    /// the kit put in after the events that the fixture held when it was made.
    pub fn merged(&self) -> Vec<String> {
        self.merged_marked()
            .into_iter()
            .map(|(name, _)| name)
            .collect()
    }

    /// The merged list, each name with whether it is an event of the fixture.
    fn merged_marked(&self) -> Vec<(String, bool)> {
        let names = self.kit.fx.names();
        let records = self.records.list.borrow();
        let mut merged = Vec::new();
        let mut next = 0;
        for (index, name) in names.iter().enumerate() {
            while let Some(record) = records.get(next).filter(|record| record.events <= index) {
                merged.push((record.name.clone(), false));
                next += 1;
            }
            merged.push((name.clone(), true));
        }
        for record in records.iter().skip(next) {
            merged.push((record.name.clone(), false));
        }
        merged
    }

    /// The merged list after the `times`-th event of the fixture that has this name.
    pub fn merged_after(&self, name: &str, times: usize) -> Vec<String> {
        let merged = self.merged_marked();
        let mut seen = 0;
        for (index, (event, of_fixture)) in merged.iter().enumerate() {
            if *of_fixture && event == name {
                seen += 1;
                if seen == times {
                    return merged[index + 1..]
                        .iter()
                        .map(|(name, _)| name.clone())
                        .collect();
                }
            }
        }
        panic!("no {times} events {name:?} in {:?}", self.merged());
    }

    /// The place of the first entry of this name in the merged list.
    pub fn merged_index(&self, name: &str) -> usize {
        let merged = self.merged();
        match merged.iter().position(|entry| entry == name) {
            Some(index) => index,
            None => panic!("no {name:?} in the merged list {merged:?}"),
        }
    }

    // -------------------------------------------------------------- the end of an attempt

    /// The launch of `k` in this run that the launcher got last.
    fn last_launch(&self, run_id: &RunId, k: &str) -> StepLaunch {
        let key = key_of(k);
        let found = self
            .kit
            .fx
            .launches()
            .into_iter()
            .rfind(|launch| launch.run_id == *run_id && launch.step == key);
        match found {
            Some(launch) => launch,
            None => panic!(
                "the launcher was not called for {k} of {run_id}: {:?}",
                self.kit.fx.names()
            ),
        }
    }

    /// "`k` is launched": waits until the engine awaits the wait of an attempt of `k` of the
    /// run `RID` that the launcher of the kit started.
    pub async fn launched(&self, k: &str) {
        self.launched_in(&rid(), k).await;
    }

    /// The same for an attempt of another run.
    pub async fn launched_in(&self, run_id: &RunId, k: &str) {
        within(
            &format!("the launch of {k} of {run_id}"),
            self.launcher.awaited(run_id, k),
        )
        .await;
    }

    /// TC8 for any run: writes this result of the attempt of `k` that was launched last to
    /// `result_file` of its launch, as the wrapper would, with one rename; sets the clock to
    /// `ended_at` of the result; and ends the wait with the exit status 0.
    fn end_with(&self, run_id: &RunId, k: &str, result: &StepResult) {
        let launch = self.last_launch(run_id, k);
        write_renamed(&launch.result_file, &json(result));
        self.kit.fx.clock.set(result.ended_at);
        self.launcher.end(run_id, k, Wait::Exit0);
    }

    /// The result of the attempt of `k` of this run that was launched last: started at the
    /// moment that the clock still shows, ended at T0 + `secs` s, with this exit.
    fn result_in(&self, run_id: &RunId, k: &str, secs: u64, exit: Exit) -> StepResult {
        let launch = self.last_launch(run_id, k);
        StepResult {
            run_id: run_id.clone(),
            started_at: self.kit.fx.clock.now(),
            exit,
            ..result_of(k, launch.attempt, secs, 0)
        }
    }

    /// "`k` ends with code c at T0 + s s", its result without `stop`: for an attempt of the
    /// run `RID` that is launched.
    pub fn ends(&self, k: &str, secs: u64, code: i32) {
        self.ends_in(&rid(), k, secs, code);
    }

    /// The same for an attempt of another run.
    pub fn ends_in(&self, run_id: &RunId, k: &str, secs: u64, code: i32) {
        let result = self.result_in(run_id, k, secs, Exit::Exited { code });
        self.end_with(run_id, k, &result);
    }

    /// "`k` is stopped at T0 + s s": awaits the record `stop k`, then writes the result of
    /// the attempt with `exit: signaled 15`, `stop: requested` and `ended_at` T0 + s s, sets
    /// the clock and ends the wait with the exit status 0.
    pub async fn stopped(&self, k: &str, secs: u64) {
        self.record_seen(&format!("stop {k}")).await;
        let result = StepResult {
            stop: Some(StopCause::Requested),
            ..self.result_in(&rid(), k, secs, Exit::Signaled { signal: 15 })
        };
        self.end_with(&rid(), k, &result);
    }

    /// "The wait of `k` ends … with no result at T0 + s s": sets the clock and ends the wait
    /// with this answer. No file is written.
    pub fn ends_without(&self, k: &str, secs: u64, answer: Wait) {
        self.kit.fx.clock.set(at(secs));
        self.launcher.end(&rid(), k, answer);
    }

    /// Writes the result of a watched attempt 1 of `k` that the cancel stopped: `exit:
    /// signaled 15`, `stop: requested`, `ended_at` T0 + s s, as the wrapper would.
    pub fn stop_result(&self, k: &str, secs: u64) {
        let result = StepResult {
            exit: Exit::Signaled { signal: 15 },
            stop: Some(StopCause::Requested),
            ..result_of(k, 1, secs, 0)
        };
        self.kit.write_result(k, 1, &json(&result));
    }

    // -------------------------------------------------------------- what a case expects

    /// The write of the run state that the list holds last.
    pub fn last_run_write(&self) -> RunState {
        match self.kit.fx.run_writes().pop() {
            Some(state) => state,
            None => panic!("no write of the run state in {:?}", self.kit.fx.names()),
        }
    }

    /// The name of the last event of the fixture that is a write.
    pub fn last_write(&self) -> Option<String> {
        self.kit
            .fx
            .events()
            .iter()
            .rev()
            .find(|event| event.is_write())
            .map(Event::name)
    }

    /// The statuses of the run states that were written, in their order.
    pub fn run_statuses_written(&self) -> Vec<RunStatus> {
        self.kit
            .fx
            .run_writes()
            .iter()
            .map(|state| state.status)
            .collect()
    }

    /// "The run ends cancelled", with no time given: `end()` answers `Ok(Cancelled)`; the
    /// last write of the list is `run cancelled`; the stored run state has the status
    /// `cancelled`, an `ended_at` and these requests; `active_runs` is empty; no sleep of
    /// the clock is pending.
    pub async fn ends_cancelled(&self, run: StartedRun, requests: &[u64]) {
        let stored = self.cancelled_run(run, requests).await;
        assert!(stored.ended_at.is_some(), "{stored:?}");
    }

    /// "The run ends cancelled at T0 + s s."
    pub async fn ends_cancelled_at(&self, run: StartedRun, secs: u64, requests: &[u64]) {
        let stored = self.cancelled_run(run, requests).await;
        assert_eq!(stored.ended_at, Some(at(secs)), "{stored:?}");
    }

    async fn cancelled_run(&self, run: StartedRun, requests: &[u64]) -> RunState {
        let answer = within("the end of the run", run.end()).await;
        assert_ended(answer, RunStatus::Cancelled);
        assert_eq!(
            self.last_write().as_deref(),
            Some("run cancelled"),
            "{:?}",
            self.kit.fx.names()
        );
        let stored = self.kit.fx.stored_run(&rid_ref()).await;
        assert_eq!(stored.status, RunStatus::Cancelled);
        assert_eq!(stored.requests, reqs(requests));
        assert_eq!(self.kit.fx.active().await, Vec::<RunRef>::new());
        assert_eq!(self.kit.fx.clock.pending_sleeps(), 0);
        stored
    }

    /// The keys of the states of this run that the store holds and that name an entry.
    pub async fn entries_of(&self, run: &RunRef) -> Vec<String> {
        self.kit
            .fx
            .stored_steps(run)
            .await
            .into_iter()
            .filter(|state| matches!(state.step, StepKey::Entry { .. }))
            .map(|state| state.step.to_string())
            .collect()
    }

    /// The keys of the entries of the run `RID` that have a state.
    pub async fn entries(&self) -> Vec<String> {
        self.entries_of(&rid_ref()).await
    }

    /// The value of `PERO_RUN_STATUS` that the one launch of `k` was given.
    pub fn told(&self, k: &str) -> Option<String> {
        self.kit.launch(k).env.get("PERO_RUN_STATUS").cloned()
    }
}

// ------------------------------------------------------------------ calls of the engine

/// `cancel` of this run by `alice` under `within`. The clock is not moved.
pub async fn cancel_of<G, H, C>(
    engine: &Cancelling<G, H, C>,
    run: &RunRef,
) -> Result<Cancel, CancelError>
where
    G: Gate + 'static,
    H: HistoryStore + 'static,
    C: ResultChecker + 'static,
{
    within("the answer of cancel", engine.cancel(run, alice())).await
}

/// `adopt` of this run under `within`. The clock is not moved.
pub async fn adopt_of<G, H, C>(
    engine: &Cancelling<G, H, C>,
    run: &RunRef,
) -> Result<Adoption, AdoptError>
where
    G: Gate + 'static,
    H: HistoryStore + 'static,
    C: ResultChecker + 'static,
{
    within("the answer of adopt", engine.adopt(run)).await
}

/// `start_run` with the start of the fixture under `within`: the run `RID` when the clock
/// shows T0. The case expects it to succeed.
pub async fn start_run<G, H, C>(engine: &Cancelling<G, H, C>) -> StartedRun
where
    G: Gate + 'static,
    H: HistoryStore + 'static,
    C: ResultChecker + 'static,
{
    match within("the answer of start_run", engine.start_run(start())).await {
        Ok(run) => run,
        Err(error) => panic!("start_run failed: {error:?}"),
    }
}

/// `end()` of a run under `within`.
pub async fn ended(run: StartedRun) -> Result<RunStatus, RunError> {
    within("the end of the run", run.end()).await
}

/// Fails unless the run ended with `Ok` of this status.
pub fn assert_ended(answer: Result<RunStatus, RunError>, expected: RunStatus) {
    match answer {
        Ok(status) => assert_eq!(status, expected, "the status that end() answered"),
        Err(error) => panic!("end() answered with an error, not with {expected}: {error:?}"),
    }
}

/// The summary of an answer that the case expects to be `Ok(Cancel::Requested(summary))`.
pub fn asked(answer: Result<Cancel, CancelError>) -> RunSummary {
    match answer {
        Ok(Cancel::Requested(summary)) => summary,
        other => panic!("cancel did not answer Ok(Requested): {other:?}"),
    }
}

/// The run of an answer that the case expects to be `Ok(Cancel::Driven(run))`.
pub fn driven(answer: Result<Cancel, CancelError>) -> StartedRun {
    match answer {
        Ok(Cancel::Driven(run)) => run,
        other => panic!("cancel did not answer Ok(Driven): {other:?}"),
    }
}

/// The summary of an answer that the case expects to be `Ok(Cancel::GivenUp(summary))`.
pub fn given_up(answer: Result<Cancel, CancelError>) -> RunSummary {
    match answer {
        Ok(Cancel::GivenUp(summary)) => summary,
        other => panic!("cancel did not answer Ok(GivenUp): {other:?}"),
    }
}

/// The run of an answer that the case expects to be `Ok(Adoption::Driven(run))`.
pub fn adopted(answer: Result<Adoption, AdoptError>) -> StartedRun {
    match answer {
        Ok(Adoption::Driven(run)) => run,
        other => panic!("adopt did not answer Ok(Driven): {other:?}"),
    }
}

// ------------------------------------------------------------------ expected documents

/// `REQ(s)`: the cancel request of `alice` at T0 + `secs` s.
pub fn req(secs: u64) -> RunRequest {
    RunRequest {
        kind: RunRequestKind::Cancel,
        by: alice(),
        at: at(secs),
    }
}

/// `[REQ(s), …]`.
pub fn reqs(secs: &[u64]) -> Vec<RunRequest> {
    secs.iter().map(|secs| req(*secs)).collect()
}

/// This run state with the requests `[REQ(s), …]`.
pub fn requested(state: RunState, secs: &[u64]) -> RunState {
    RunState {
        requests: reqs(secs),
        ..state
    }
}

/// Fails unless the state is `CANCELLED`: the status `not_run`, `not_run: {kind: cancelled}`
/// and no attempt.
pub fn assert_cancelled(state: &StepState) {
    assert_eq!(state.status, StepStatus::NotRun, "{state:?}");
    assert_eq!(state.not_run, Some(NotRunReason::Cancelled), "{state:?}");
    assert!(state.attempts.is_empty(), "{state:?}");
}

/// Fails unless the state of an entry is `WAITING`: the status `waiting`, no attempt and no
/// invocation.
pub fn assert_entry_waiting(state: &StepState) {
    assert_eq!(state.status, StepStatus::Waiting, "{state:?}");
    assert!(state.attempts.is_empty(), "{state:?}");
    assert_eq!(state.invocation, None, "{state:?}");
}

/// The one attempt of a state, which the case expects to have exactly one.
pub fn the_attempt(state: &StepState) -> &Attempt {
    let [attempt] = state.attempts.as_slice() else {
        panic!("{} has not one attempt: {state:?}", state.step);
    };
    attempt
}

/// Fails unless the state holds the one attempt `STOPPED(s)`: the number 1, `ended_at`
/// T0 + s s, the signal 15, the reason `stopped`, this process, and nothing else but its
/// `started_at`.
pub fn assert_stopped(state: &StepState, secs: u64, process: Option<ProcessRef>) {
    let attempt = the_attempt(state);
    let expected = Attempt {
        number: 1,
        started_at: attempt.started_at,
        ended_at: Some(at(secs)),
        exit_code: None,
        signal: Some(15),
        reason: Some(FailureReason::Stopped),
        detail: None,
        process,
        log_stop: None,
    };
    assert_eq!(*attempt, expected);
}

/// Fails unless the state holds the one attempt `EARLY(s)`: the number 1, `ended_at`
/// T0 + s s, the reason `stopped`, the detail `DETAIL_STOPPED_EARLY`, the process `Q`, and
/// nothing else but its `started_at`.
pub fn assert_early(state: &StepState, secs: u64) {
    let attempt = the_attempt(state);
    let expected = Attempt {
        number: 1,
        started_at: attempt.started_at,
        ended_at: Some(at(secs)),
        exit_code: None,
        signal: None,
        reason: Some(FailureReason::Stopped),
        detail: Some(DETAIL_STOPPED_EARLY.to_owned()),
        process: Some(q()),
        log_stop: None,
    };
    assert_eq!(*attempt, expected);
}
