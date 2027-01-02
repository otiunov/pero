//! Section 9 of the test cases: the cases through the real scheduler, 63 to 68.
//!
//! The bench of `scheduler_schedule` with the space `team`. The engine stands over the store
//! of the bench, with a provider that knows no secret and a launcher that starts nothing,
//! ends an attempt when it is asked to stop and never otherwise. The starter of
//! `Scheduler::load` is an `Rc<LimitedStarts<…>>`; the gate and the scheduler are released.
//!
//! The clock starts half an hour before the first fire time. A workflow that has no file of
//! its last interval when the scheduler loads starts nothing for the past (210 S26), so the
//! first run is that of the first fire time.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::future::poll_fn;
use std::os::unix::process::ExitStatusExt;
use std::process::ExitStatus;
use std::rc::Rc;
use std::task::{Poll, Waker};

use pero_acceptance::within;
use pero_config::{SecretProvider, SecretValue, SecretsError};
use pero_contracts::api::{RunRef, StepLoad};
use pero_contracts::state::{Actor, ProcessRef, RunStatus, StepKey, StepStatus};
use pero_contracts::workflow::SecretName;
use pero_contracts::{SpaceName, Timestamp};
use pero_engine::{
    Engine, EngineSettings, NoChecker, NoHistory, StartedAttempt, StepLaunch, StepLauncher, StopFn,
};
use pero_scheduler::{LimitedStarts, Limits, Scheduler};
use pero_state::RunStore;
use pero_wrapper::{StartError, StopRequest, WaitError};

use crate::bench::{self, Bench, Entropy, Fs, H, span, ts};
use crate::own::{gate, load};

// ------------------------------------------------------------------ the stand-ins

/// A provider that knows no secret. The workflows of these cases name none.
struct NoSecrets;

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

/// Whether an attempt was asked to stop, and who waits for that.
#[derive(Default)]
struct Asked {
    stop: Cell<bool>,
    waiting: RefCell<Option<Waker>>,
}

/// The launcher of these cases. It starts nothing and keeps the run and the key of every
/// launch. An attempt ends when its stop function was called, and never otherwise.
#[derive(Default)]
struct EndsAtStop {
    launches: RefCell<Vec<(String, String)>>,
}

impl EndsAtStop {
    /// The launches: the run id and the key, in the order of the calls.
    fn launches(&self) -> Vec<(String, String)> {
        self.launches.borrow().clone()
    }
}

/// An attempt of `EndsAtStop`.
struct UntilStopped {
    asked: Rc<Asked>,
}

impl StepLauncher for EndsAtStop {
    type Started = UntilStopped;

    async fn start(&self, launch: StepLaunch) -> Result<UntilStopped, StartError> {
        self.launches
            .borrow_mut()
            .push((launch.run_id.to_string(), launch.step.to_string()));
        Ok(UntilStopped {
            asked: Rc::default(),
        })
    }
}

impl StartedAttempt for UntilStopped {
    fn process(&self) -> Option<&ProcessRef> {
        None
    }

    fn stopper(&self) -> StopFn {
        let asked = Rc::clone(&self.asked);
        Box::new(move || {
            asked.stop.set(true);
            let waiting = asked.waiting.borrow_mut().take();
            if let Some(waker) = waiting {
                waker.wake();
            }
            Ok(StopRequest::Sent)
        })
    }

    /// Answers the exit status 0 once the stop function was called, and writes no result.
    async fn wait(self) -> Result<ExitStatus, WaitError> {
        let asked = self.asked;
        poll_fn(|context| {
            if asked.stop.get() {
                return Poll::Ready(());
            }
            *asked.waiting.borrow_mut() = Some(context.waker().clone());
            Poll::Pending
        })
        .await;
        Ok(ExitStatus::from_raw(0))
    }
}

// ------------------------------------------------------------------ the setting

/// The starter of these cases.
type Starts = LimitedStarts<Fs, NoSecrets, EndsAtStop, NoHistory, NoChecker>;

/// The bench with its gate, its starter and its scheduler, all released.
struct Stage {
    bench: Bench,
    limits: Rc<Limits>,
    launcher: Rc<EndsAtStop>,
    starter: Rc<Starts>,
    scheduler: Rc<Scheduler<Fs, Starts>>,
}

/// The clock before the first fire time.
fn before_the_first() -> Timestamp {
    ts("2026-12-25T02:30:00.000Z")
}

/// The fire time of this hour of the day.
fn fire_at(hour: u32) -> Timestamp {
    ts(&format!("2026-12-25T{hour:02}:00:00.000Z"))
}

/// The lines of a workflow with an hourly schedule and this block `concurrency`.
fn hourly(max_runs: u32, on_overlap: &str) -> String {
    format!("{H}concurrency: {{max_runs: {max_runs}, on_overlap: {on_overlap}}}\n")
}

impl Stage {
    /// The bench with these workflows of `team` accepted, the clock before the first fire
    /// time, gate(n) over the spaces of the bench, the engine over the store of the bench,
    /// and the scheduler loaded with the starter; the gate and the scheduler are released.
    async fn new(max_steps: u32, workflows: &[(&str, String)]) -> Stage {
        let bench = Bench::new(before_the_first());
        for (name, lines) in workflows {
            bench.accept("team", name, lines).await;
        }
        let limits = gate(max_steps, &bench.spaces);
        let launcher = Rc::new(EndsAtStop::default());
        let engine = Engine::new(
            Rc::clone(&bench.fs),
            Rc::clone(&bench.spaces),
            Rc::new(NoSecrets),
            Rc::clone(&launcher),
            bench.shared_clock(),
            EngineSettings::new("/usr/bin:/bin", "testhost"),
        );
        let starter = Rc::new(LimitedStarts::new(engine, Rc::clone(&limits)));
        let scheduler = bench
            .load_over(&bench.spaces, &starter, &Entropy::default())
            .await;
        limits.release();
        assert!(limits.is_open(), "nothing was adopted, so release() opens");
        scheduler.release();
        Stage {
            bench,
            limits,
            launcher,
            starter,
            scheduler,
        }
    }

    /// "Move the clock to this fire time and make a turn", and then let the tasks settle.
    /// The turn completes, or the watchdog ends the case.
    async fn turn_at(&self, hour: u32) {
        self.bench.set(fire_at(hour));
        bench::turn(&self.scheduler).await;
        self.settle().await;
    }

    /// Lets the other tasks of the runtime work for a few turns.
    async fn settle(&self) {
        for _ in 0..32 {
            within("a turn of the runtime", tokio::task::yield_now()).await;
        }
    }

    /// Waits until this holds, under the watchdog. What the engine does for a run after it
    /// has created it is not all done on the thread of the runtime, so a fixed number of
    /// turns does not say how far a run has come: a case waits for the state it names.
    async fn until<F: AsyncFnMut() -> bool>(&self, what: &str, mut holds: F) {
        within(what, async {
            while !holds().await {
                tokio::task::yield_now().await;
            }
        })
        .await;
    }

    /// Waits until each of these runs reads `running`.
    async fn running(&self, runs: &[RunRef]) {
        self.until("the runs read running", async || {
            self.statuses(runs)
                .await
                .iter()
                .all(|status| *status == RunStatus::Running)
        })
        .await;
    }

    /// Waits until the launcher was called this many times.
    async fn launched(&self, count: usize) {
        self.until(&format!("{count} launch(es)"), async || {
            self.launcher.launches().len() >= count
        })
        .await;
    }

    /// Waits until `steps()` of the gate reads this load.
    async fn steps(&self, expected: StepLoad) {
        self.until(&format!("steps() as {expected:?}"), async || {
            self.limits.steps() == expected
        })
        .await;
    }

    /// The active runs of this workflow of `team`.
    async fn active_of(&self, name: &str) -> Vec<RunRef> {
        self.bench
            .active_runs()
            .await
            .into_iter()
            .filter(|run| run.workflow.as_str() == name)
            .collect()
    }

    /// The stored status of a run.
    async fn status(&self, run: &RunRef) -> RunStatus {
        match within("a run state of the store", self.bench.files.run_state(run)).await {
            Ok(Some(state)) => state.status,
            other => panic!("the store has no run state of {run:?}: {other:?}"),
        }
    }

    /// The stored statuses of these runs.
    async fn statuses(&self, runs: &[RunRef]) -> Vec<RunStatus> {
        let mut statuses = Vec::new();
        for run in runs {
            statuses.push(self.status(run).await);
        }
        statuses
    }

    /// How many calls of `create_run` the store saw for this workflow of `team`.
    fn created(&self, name: &str) -> usize {
        let prefix = format!("team/{name}/");
        self.bench
            .fs
            .targets_of("create_run")
            .iter()
            .filter(|target| target.starts_with(&prefix))
            .count()
    }
}

// ------------------------------------------------------------------ the cases

/// Case 63: a skipped fire time is settled.
#[tokio::test(flavor = "local")]
async fn case_63_a_skipped_fire_time_is_settled() {
    let stage = Stage::new(8, &[("h", hourly(1, "skip"))]).await;

    stage.turn_at(3).await;
    stage.turn_at(4).await;

    assert_eq!(stage.bench.active_runs().await.len(), 1, "one active run");
    assert_eq!(stage.bench.fs.count_of("create_run"), 1);
    assert_eq!(
        stage.bench.file("team", "h").await,
        Some(span("2026-12-25T03:00:00.000Z", "2026-12-25T04:00:00.000Z")),
        "the file holds the interval that ends at the second fire time"
    );
}

/// Case 64: the queue of one through the scheduler.
#[tokio::test(flavor = "local")]
async fn case_64_the_queue_of_one_through_the_scheduler() {
    let stage = Stage::new(8, &[("h", hourly(1, "queue"))]).await;

    stage.turn_at(3).await;
    let first = stage.bench.active_runs().await;
    assert_eq!(first.len(), 1, "one run after the first turn: {first:?}");

    stage.turn_at(4).await;
    let runs = stage.bench.active_runs().await;
    assert_eq!(
        runs.len(),
        2,
        "a second run after the second turn: {runs:?}"
    );
    let second: Vec<RunRef> = runs
        .iter()
        .filter(|run| !first.contains(run))
        .cloned()
        .collect();
    stage.running(&first).await;
    stage.settle().await;
    assert_eq!(
        stage.statuses(&second).await,
        [RunStatus::Queued],
        "the second run waits in the queue"
    );

    stage.turn_at(5).await;
    assert_eq!(
        stage.bench.active_runs().await,
        runs,
        "still two active runs after the third turn"
    );
    assert_eq!(stage.bench.fs.count_of("create_run"), 2);
}

/// Case 65: the values of the copy reach the decision.
#[tokio::test(flavor = "local")]
async fn case_65_the_values_of_the_copy_reach_the_decision() {
    let stage = Stage::new(8, &[("h", hourly(2, "skip"))]).await;

    stage.turn_at(3).await;
    stage.turn_at(4).await;
    stage.turn_at(5).await;

    let runs = stage.bench.active_runs().await;
    assert_eq!(runs.len(), 2, "two runs: {runs:?}");
    stage.running(&runs).await;
    assert_eq!(
        stage.bench.fs.count_of("create_run"),
        2,
        "the third fire time is skipped"
    );
    stage.steps(load(8, 2, 0)).await;
    stage.settle().await;
    assert_eq!(stage.limits.steps(), load(8, 2, 0));
}

/// Case 66: a new version changes the limit for the next fire time.
#[tokio::test(flavor = "local")]
async fn case_66_a_new_version_changes_the_limit_for_the_next_fire_time() {
    let stage = Stage::new(8, &[("h", hourly(1, "skip"))]).await;
    stage.turn_at(3).await;
    assert_eq!(stage.bench.active_runs().await.len(), 1);

    stage.bench.accept("team", "h", &hourly(2, "skip")).await;
    stage
        .scheduler
        .changed(&bench::space("team"), &bench::workflow("h"));
    stage.turn_at(4).await;

    let runs = stage.bench.active_runs().await;
    assert_eq!(runs.len(), 2, "a second run is created: {runs:?}");
    stage.running(&runs).await;
}

/// Case 67: two workflows at one fire time, one of them at its limit.
#[tokio::test(flavor = "local")]
async fn case_67_two_workflows_at_one_fire_time_one_at_its_limit() {
    let stage = Stage::new(8, &[("h", hourly(1, "skip")), ("k", hourly(1, "skip"))]).await;
    stage.turn_at(3).await;
    let (of_h, of_k) = (stage.active_of("h").await, stage.active_of("k").await);
    assert_eq!((of_h.len(), of_k.len()), (1, 1), "both have an active run");
    // Both attempts are there, so the cancel has an attempt to ask.
    stage.launched(2).await;

    let cancel = stage.starter.engine().cancel(&of_k[0], Actor::Daemon);
    if let Err(error) = within("the answer of cancel", cancel).await {
        panic!("the cancel of the run of k failed: {error:?}");
    }
    stage
        .until("the run of k reads cancelled", async || {
            stage.status(&of_k[0]).await == RunStatus::Cancelled
        })
        .await;
    stage
        .until("one active run, that of h", async || {
            stage.bench.active_runs().await == of_h
        })
        .await;
    stage.settle().await;
    assert_eq!(stage.limits.steps(), load(8, 1, 0));

    stage.turn_at(4).await;

    assert_eq!(stage.active_of("h").await, of_h, "h is skipped");
    let new_of_k = stage.active_of("k").await;
    assert_eq!(new_of_k.len(), 1, "k gets a new run: {new_of_k:?}");
    assert_ne!(new_of_k, of_k);
    assert_eq!((stage.created("h"), stage.created("k")), (1, 2));
    assert_eq!(stage.bench.fs.count_of("create_run"), 3);
}

/// Case 68: a step limit does not hold a turn.
#[tokio::test(flavor = "local")]
async fn case_68_a_step_limit_does_not_hold_a_turn() {
    let stage = Stage::new(1, &[("h", hourly(1, "skip")), ("k", hourly(1, "skip"))]).await;

    stage.turn_at(3).await;

    let runs = stage.bench.active_runs().await;
    assert_eq!(runs.len(), 2, "both runs exist: {runs:?}");
    stage.running(&runs).await;
    stage.launched(1).await;
    stage.steps(load(1, 1, 1)).await;
    stage.settle().await;
    let launches = stage.launcher.launches();
    assert_eq!(launches.len(), 1, "one step is launched: {launches:?}");
    assert_eq!(stage.limits.steps(), load(1, 1, 1));

    let waits: Vec<&RunRef> = runs
        .iter()
        .filter(|run| run.run_id.to_string() != launches[0].0)
        .collect();
    let [waiting] = waits.as_slice() else {
        panic!("not one run beside the one whose step is launched: {runs:?}, {launches:?}");
    };
    let only: StepKey = match "only".parse() {
        Ok(key) => key,
        Err(error) => panic!("\"only\" is no step key: {error}"),
    };
    let read = stage.bench.files.step_state(waiting, &only);
    match within("a step state of the store", read).await {
        Ok(Some(state)) => assert_eq!(state.status, StepStatus::Waiting, "{state:?}"),
        other => panic!("the store has no state of the step of {waiting:?}: {other:?}"),
    }
}
