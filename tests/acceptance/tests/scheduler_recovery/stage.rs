//! What the five frozen support files lack for the cases of this task (test cases, section
//! 1): the stage, which is a daemon at its start; the recovery and a turn under the watchdog;
//! the report as a case writes it; the seeds of a scheduled run, of a run in a space that is
//! not configured and of a marker without a run; the last interval file; and, for the cases
//! on the bench, a secret provider without secrets and a launcher that starts nothing.
//!
//! Every function here that awaits does so through `within`.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::PathBuf;
use std::process::ExitStatus;
use std::rc::Rc;

use pero_acceptance::{t0, within};
use pero_config::{SecretProvider, SecretValue, SecretsError};
use pero_contracts::api::{RunRef, RunSummary};
use pero_contracts::state::{
    Actor, LastInterval, ProcessRef, RunState, RunStatus, StateFile, StepState, Trigger,
};
use pero_contracts::workflow::SecretName;
use pero_contracts::{Duration, SharedClock, SpaceName, Timestamp};
use pero_engine::{
    AdoptError, Engine, EngineSettings, Gate, NoChecker, NoHistory, ResultChecker, StartedAttempt,
    StepLaunch, StepLauncher, StopFn,
};
use pero_scheduler::{
    LimitedStarts, Limits, RecoverError, RecoveredRun, Recovery, RecoveryOutcome, Scheduler,
};
use pero_state::{FileStore, HistoryStore, NewRun, RunStore, WorkflowStore};
use pero_wrapper::{StartError, WaitError};
use tokio::task::JoinHandle;

use crate::adopt_kit::{Kit, KitLauncher, new_run, remove_file};
use crate::bench::{Bench, Entropy, Fs, H};
use crate::cancel_kit::{Launcher, Provider, Rig, requested};
use crate::own::{gate, hour_before};
use crate::support::{Fixture, RecProvider, RecStore, at, demo, rid_ref, run_state, space, w};

// ------------------------------------------------------------------ the stage

/// The scheduler of a stage: the type that has `recover` (`spec.md`, section 4.2).
pub type Recovering<S, P, L, H, C> = Scheduler<S, LimitedStarts<S, P, L, H, C>>;

/// **The stage** of the test cases, section 1: a daemon at its start. The gate is held, the
/// starter is the engine of the case behind that gate, and the scheduler was loaded over the
/// store of the case with that starter. Nothing was adopted and nothing was released.
pub struct Stage<S, P, L, H, C> {
    /// The gate: `LimitedStarts::limits()` of the starter.
    pub limits: Rc<Limits>,
    /// The starter that `Scheduler::load` was given.
    pub starter: Rc<LimitedStarts<S, P, L, H, C>>,
    /// The loaded scheduler.
    pub scheduler: Rc<Recovering<S, P, L, H, C>>,
    /// How many events the fixture of the case held when the stage was built.
    events: usize,
}

/// The stage of a case on the rig: the engine of the rig, whose history is `NoHistory`.
pub type RigStage = Stage<RecStore, Provider, Launcher, NoHistory, NoChecker>;

/// The stage of a case on the kit: the engine of the kit, whose history is the file store.
pub type KitStage = Stage<RecStore, RecProvider, KitLauncher, FileStore, NoChecker>;

/// The stage of a case on the bench.
pub type BenchStage = Stage<Fs, NoSecrets, NoLaunch, NoHistory, NoChecker>;

/// The stage over the store, the spaces and the clock of this fixture, with this engine and
/// gate(n). It is built after the seeds of the case, so that the store value of the case has
/// created none of the runs, as in a new daemon. `Scheduler::load` must answer `Ok`.
pub async fn over<P, L, G, H, C>(
    fixture: &Fixture,
    engine: Engine<RecStore, P, L, G, H, C>,
    max_steps: u32,
) -> Stage<RecStore, P, L, H, C>
where
    P: SecretProvider + 'static,
    L: StepLauncher + 'static,
    G: Gate + 'static,
    H: HistoryStore + 'static,
    C: ResultChecker + 'static,
{
    let limits = gate(max_steps, &fixture.spaces);
    let starter = Rc::new(LimitedStarts::new(engine, Rc::clone(&limits)));
    let clock: SharedClock = fixture.clock.clone();
    let load = Scheduler::load(
        Rc::clone(&fixture.store),
        Rc::clone(&fixture.spaces),
        Rc::clone(&starter),
        clock,
        Entropy::default().source(),
    );
    let scheduler = match within("the load of the scheduler", load).await {
        Ok(scheduler) => Rc::new(scheduler),
        Err(error) => panic!("Scheduler::load answered with an error: {error:?}"),
    };
    Stage {
        limits,
        starter,
        scheduler,
        events: fixture.names().len(),
    }
}

/// The stage of a case on the rig, with gate(n).
pub async fn on_rig(rig: &Rig, max_steps: u32) -> RigStage {
    over(&rig.fx, rig.engine(), max_steps).await
}

/// The stage of a case on the kit, with gate(n).
pub async fn on_kit(kit: &Kit, max_steps: u32) -> KitStage {
    over(&kit.fx, kit.engine(), max_steps).await
}

/// The stage of a case on the bench, with gate(n): the engine stands over the store `FS` of
/// the bench, with the stand-ins of this file, and the scheduler is loaded with
/// `Bench::load_over`.
pub async fn on_bench(bench: &Bench, max_steps: u32) -> BenchStage {
    let limits = gate(max_steps, &bench.spaces);
    let engine = Engine::new(
        Rc::clone(&bench.fs),
        Rc::clone(&bench.spaces),
        Rc::new(NoSecrets),
        Rc::new(NoLaunch),
        bench.shared_clock(),
        EngineSettings::new("/usr/bin:/bin", "testhost"),
    );
    let starter = Rc::new(LimitedStarts::new(engine, Rc::clone(&limits)));
    let scheduler = bench
        .load_over(&bench.spaces, &starter, &Entropy::default())
        .await;
    Stage {
        limits,
        starter,
        scheduler,
        events: 0,
    }
}

impl<S, P, L, H, C> Stage<S, P, L, H, C>
where
    S: RunStore + WorkflowStore + 'static,
    P: SecretProvider + 'static,
    L: StepLauncher + 'static,
    H: HistoryStore + 'static,
    C: ResultChecker + 'static,
{
    /// `scheduler.recover()` under the watchdog, with whatever it answers.
    pub async fn try_recover(&self) -> Result<Recovery, RecoverError> {
        within("the recovery", self.scheduler.recover()).await
    }

    /// **The recovery**: `scheduler.recover()` under the watchdog, which the case expects to
    /// answer `Ok`. The answer is **the report**.
    pub async fn recover(&self) -> Recovery {
        match self.try_recover().await {
            Ok(recovery) => recovery,
            Err(error) => panic!("the recovery answered with an error: {error:?}"),
        }
    }

    /// **A turn**: `scheduler.turn()` under the watchdog.
    pub async fn turn(&self) -> Option<Timestamp> {
        within("a turn of the scheduler", self.scheduler.turn()).await
    }

    /// `spawn_local` of `Scheduler::run`. The case aborts the task at its end.
    pub fn spawn_run(&self) -> JoinHandle<()> {
        let scheduler = Rc::clone(&self.scheduler);
        tokio::task::spawn_local(async move { scheduler.run().await })
    }

    /// `is_open()` of the test cases: `limits.is_open()`.
    pub fn is_open(&self) -> bool {
        self.limits.is_open()
    }

    /// `is_released()` of the test cases: `scheduler.is_released()`.
    pub fn is_released(&self) -> bool {
        self.scheduler.is_released()
    }

    /// The names of the events that the fixture recorded since the stage was built.
    pub fn events_since(&self, fixture: &Fixture) -> Vec<String> {
        fixture.names().split_off(self.events)
    }
}

// ------------------------------------------------------------------ the report

/// The name of the variant of an `AdoptError`: a case names the error by its variant alone.
fn variant(error: &AdoptError) -> &'static str {
    match error {
        AdoptError::Held { .. } => "Held",
        AdoptError::Take { .. } => "Take",
        AdoptError::UnknownSpace { .. } => "UnknownSpace",
        AdoptError::Read { .. } => "Read",
        AdoptError::NoRunState { .. } => "NoRunState",
        AdoptError::NoContext { .. } => "NoContext",
        AdoptError::Workflow { .. } => "Workflow",
        AdoptError::StepState { .. } => "StepState",
        AdoptError::Write { .. } => "Write",
    }
}

/// One outcome as a case writes it: `Driven as queued`, `Finished(success)`, `Leftover`,
/// `NotActive`, `Failed(AdoptError::Read)`.
fn outcome(outcome: &RecoveryOutcome) -> String {
    match outcome {
        RecoveryOutcome::Driven(summary) => format!("Driven as {}", summary.status),
        RecoveryOutcome::Finished(status) => format!("Finished({status})"),
        RecoveryOutcome::Leftover => "Leftover".to_owned(),
        RecoveryOutcome::NotActive => "NotActive".to_owned(),
        RecoveryOutcome::Failed(error) => format!("Failed(AdoptError::{})", variant(error)),
    }
}

/// **The report** as a case writes it: the address and the outcome of every entry, in the
/// order of the entries.
pub fn report(recovery: &Recovery) -> Vec<(RunRef, String)> {
    recovery
        .runs
        .iter()
        .map(|entry| (entry.run.clone(), outcome(&entry.outcome)))
        .collect()
}

/// A report as a case expects it.
pub fn entries(expected: &[(&RunRef, &str)]) -> Vec<(RunRef, String)> {
    expected
        .iter()
        .map(|(run, outcome)| ((*run).clone(), (*outcome).to_owned()))
        .collect()
}

/// The summary of an entry that the case expects to be `Driven`.
pub fn driven(entry: &RecoveredRun) -> &RunSummary {
    match &entry.outcome {
        RecoveryOutcome::Driven(summary) => summary,
        other => panic!("the entry of {} is not Driven: {other:?}", entry.run.run_id),
    }
}

// ------------------------------------------------------------------ the active runs

/// Puts addresses into one order, so that two lists of the same runs compare equal.
fn in_one_order(mut runs: Vec<RunRef>) -> Vec<RunRef> {
    runs.sort_by(|one, other| {
        one.run_id
            .cmp(&other.run_id)
            .then_with(|| one.space.cmp(&other.space))
            .then_with(|| one.workflow.cmp(&other.workflow))
    });
    runs
}

/// "The active runs": the runs that have a marker, whatever order the store lists them in.
pub async fn active(fixture: &Fixture) -> Vec<RunRef> {
    in_one_order(fixture.active().await)
}

/// The active runs as a case expects them.
pub fn runs(expected: &[&RunRef]) -> Vec<RunRef> {
    in_one_order(expected.iter().map(|run| (*run).clone()).collect())
}

/// "One run is active": the one active run.
pub async fn the_active_run(fixture: &Fixture) -> RunRef {
    let active = active(fixture).await;
    let [run] = active.as_slice() else {
        panic!("not one run is active: {active:?}");
    };
    run.clone()
}

// ------------------------------------------------------------------ the schedule

/// **The hourly workflow** with these steps: the body `H` followed by them.
pub fn hourly(steps: &str) -> String {
    format!("{H}{steps}")
}

/// T0 − `hours` hours.
pub fn hours_before(hours: u64) -> Timestamp {
    match t0().checked_sub(Duration::from_secs(hours * 3600)) {
        Some(moment) => moment,
        None => panic!("T0 − {hours} h is no timestamp"),
    }
}

/// The last interval file of `demo/w` that ends at this moment: its interval is the hour
/// before it.
fn file_that_ends_at(end: Timestamp) -> LastInterval {
    LastInterval {
        format: LastInterval::FORMAT,
        space: demo(),
        workflow: w(),
        interval: hour_before(end),
    }
}

/// "The file ends at X", as a start: `WorkflowStore::write_last_interval` on the file store
/// of the fixture.
pub async fn file_ends_at(fixture: &Fixture, end: Timestamp) {
    let last = file_that_ends_at(end);
    let write = fixture.files.write_last_interval(&last);
    if let Err(error) = within("the write of a last interval", write).await {
        panic!("the store refuses the last interval file of demo/w: {error:?}");
    }
}

/// "The file ends at X", as a reading: the end of the interval in the last interval file of
/// `demo/w`, as the file store of the fixture holds it. `None` when there is no file.
pub async fn file_end(fixture: &Fixture) -> Option<Timestamp> {
    let (space, workflow) = (demo(), w());
    let read = fixture.files.last_interval(&space, &workflow);
    match within("the read of a last interval", read).await {
        Ok(last) => last.map(|last| last.interval.end()),
        Err(error) => panic!("the last interval file of demo/w cannot be read: {error:?}"),
    }
}

// ------------------------------------------------------------------ the seeds

/// The `NewRun` of **a scheduled run for T0** (test cases, section 1): that of
/// `adopt_kit::new_run(body)` whose context has the trigger `schedule` with `scheduled_for`
/// T0, `started_by` the daemon and the interval of the hour before T0.
pub fn scheduled_new_run(body: &str) -> NewRun {
    let mut new = new_run(body);
    new.context.trigger = Trigger::Schedule {
        scheduled_for: at(0),
    };
    new.context.started_by = Actor::Daemon;
    new.context.interval = hour_before(at(0));
    new
}

/// Seeds R as a scheduled run for T0 that was found `running`, with these step states.
pub async fn seed_scheduled(kit: &Kit, body: &str, states: &[StepState]) {
    let running = run_state(RunStatus::Running, None);
    kit.seed_with(&scheduled_new_run(body), states, &[running])
        .await;
}

/// **A marker without a run**: the run is created through the seeding store, and then its
/// file `run.json` is removed.
pub async fn seed_marker(kit: &Kit, new: &NewRun) {
    kit.seed_with(new, &[], &[]).await;
    remove_file(&kit.run_json(&new.run_ref()));
}

/// R′ of the test cases: the address of R with the space `other`, which is not configured.
pub fn other_ref() -> RunRef {
    RunRef {
        space: space("other"),
        ..rid_ref()
    }
}

/// Seeds R′ **in the space `other`**: the `NewRun` of `adopt_kit::new_run(body)` with `other`
/// as the space of its state and of its context, then these step states, and one run state
/// that names `other`, is `running` and holds the cancel requests `[REQ(s), …]`.
pub async fn seed_other(kit: &Kit, body: &str, states: &[StepState], requests: &[u64]) {
    let mut new = new_run(body);
    new.state.space = space("other");
    new.context.space = space("other");
    let running = requested(
        RunState {
            space: space("other"),
            ..run_state(RunStatus::Running, None)
        },
        requests,
    );
    kit.seed_with(&new, states, &[running]).await;
}

// ------------------------------------------------------------------ the stand-ins of the bench

/// A secret provider without secrets. No case on the bench adopts a run that exists.
pub struct NoSecrets;

impl SecretProvider for NoSecrets {
    async fn names(&self, _space: &SpaceName) -> Result<BTreeSet<SecretName>, SecretsError> {
        Ok(BTreeSet::new())
    }

    async fn fetch(
        &self,
        _space: &SpaceName,
        _names: &[SecretName],
    ) -> Result<BTreeMap<SecretName, SecretValue>, SecretsError> {
        Ok(BTreeMap::new())
    }
}

/// A launcher that starts nothing: every start is refused.
pub struct NoLaunch;

/// The attempt of [`NoLaunch`]: there is none.
pub enum NeverStarted {}

impl StepLauncher for NoLaunch {
    type Started = NeverStarted;

    async fn start(&self, _launch: StepLaunch) -> Result<NeverStarted, StartError> {
        Err(StartError::Spawn {
            executable: PathBuf::from("/nonexistent/pero"),
            source: io::Error::new(
                io::ErrorKind::NotFound,
                "the launcher of the bench starts nothing",
            ),
        })
    }
}

impl StartedAttempt for NeverStarted {
    fn process(&self) -> Option<&ProcessRef> {
        match *self {}
    }

    fn stopper(&self) -> StopFn {
        match *self {}
    }

    async fn wait(self) -> Result<ExitStatus, WaitError> {
        match self {}
    }
}
