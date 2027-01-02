//! What the four frozen support files lack for the cases of this task (specification,
//! section 9.1): one poll of a future, a waker that counts, builders for a run reference of
//! any space and workflow, the spaces **S** and the gates of the direct cases, the workflow
//! texts of the task, the seed of a run that was found running with its steps ready, and the
//! words of the cases with the engine.
//!
//! Every function here that awaits does so through `within`.

use std::future::Future;
use std::num::NonZeroU32;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, Wake, Waker};

use pero_acceptance::{t0, within};
use pero_config::Spaces;
use pero_contracts::api::{RunRef, RunSummary, StepLoad};
use pero_contracts::state::{RunState, RunStatus, StepKey, StepStatus};
use pero_contracts::workflow::{OnOverlap, PoolName, Workflow};
use pero_contracts::{Duration, Interval, RunId, SpaceName, Timestamp, WorkflowName};
use pero_engine::{NoChecker, NoHistory, StartRunError};
use pero_scheduler::{
    DueRun, LimitedStarts, Limits, OverlapError, Reservation, StartRuns, Started,
};
use pero_state::{FileStore, NewRun};

use crate::adopt_kit::{self, Adopting, Kit, new_run};
use crate::bench::Bench;
use crate::cancel_kit::{self, Cancelling, Launcher, Provider, Rig};
use crate::support::{Fixture, ONE, RecStore, at, demo, run_of, w, workflow_of};

// ------------------------------------------------------------------ the workflow texts

/// `TWO` of the test cases: two runs at a time, the one step `a`.
pub const TWO: &str = "concurrency: {max_runs: 2}\nsteps:\n  - {id: a, run: echo a}\n";

/// `TWO_DB` of the test cases: `TWO` with `a` in the pool `db`.
pub const TWO_DB: &str = "concurrency: {max_runs: 2}\nsteps:\n  - {id: a, run: echo a, pool: db}\n";

/// `PAR2` of the test cases: two runs at a time, the steps `a` and `b`, neither with needs.
pub const PAR2: &str =
    "concurrency: {max_runs: 2}\nsteps:\n  - {id: a, run: echo a}\n  - {id: b, run: echo b}\n";

/// `ALWAYS2` of the test cases: two runs at a time, the one step `a` and one `always` command.
pub const ALWAYS2: &str =
    "concurrency: {max_runs: 2}\nsteps:\n  - {id: a, run: echo a}\nalways:\n  - {run: echo end}\n";

/// The workflow of one step with `max_runs: 1` and `on_overlap: skip`, both written out.
pub const SKIP1: &str =
    "concurrency: {max_runs: 1, on_overlap: skip}\nsteps:\n  - {id: a, run: echo a}\n";

/// The workflow of one step with `max_runs: 1` and `on_overlap: queue`.
pub const QUEUE1: &str =
    "concurrency: {max_runs: 1, on_overlap: queue}\nsteps:\n  - {id: a, run: echo a}\n";

/// The space file of `demo` with the pool `db` of the limit 1.
pub const DB1: &str = "[pools]\ndb = 1\n";

/// The id of the second run of `demo/w` in the cases with the engine: the run id that the
/// clock of the fixture and the entropy 8 give.
pub const SECOND: &str = "2026-12-25T03-00-00Z_0008";

// ------------------------------------------------------------------ one poll

/// "Asks", and every later poll of a direct case: one poll with a waker that does nothing.
pub fn poll_once<F: Future + ?Sized>(future: Pin<&mut F>) -> Poll<F::Output> {
    let mut context = Context::from_waker(Waker::noop());
    future.poll(&mut context)
}

/// One poll that the case expects to be Ready. The answer is the permit: a case binds it to
/// a name for as long as its place is to count.
#[must_use = "a permit that is not bound is dropped at once and frees its place"]
pub fn ready<F: Future + ?Sized>(what: &str, future: Pin<&mut F>) -> F::Output {
    match poll_once(future) {
        Poll::Ready(permit) => permit,
        Poll::Pending => panic!("{what} is Pending, and the case expects Ready"),
    }
}

/// One poll that the case expects to be Pending.
pub fn pending<F: Future + ?Sized>(what: &str, future: Pin<&mut F>) {
    if poll_once(future).is_ready() {
        panic!("{what} is Ready, and the case expects Pending");
    }
}

/// A waker that counts its calls.
#[derive(Default)]
pub struct Calls {
    count: AtomicUsize,
}

impl Calls {
    /// How often the waker was called.
    pub fn count(&self) -> usize {
        self.count.load(Ordering::SeqCst)
    }
}

impl Wake for Calls {
    fn wake(self: Arc<Self>) {
        self.count.fetch_add(1, Ordering::SeqCst);
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.count.fetch_add(1, Ordering::SeqCst);
    }
}

/// A waker that counts, with its count.
pub fn counting() -> (Arc<Calls>, Waker) {
    let calls = Arc::new(Calls::default());
    let waker = Waker::from(Arc::clone(&calls));
    (calls, waker)
}

/// One poll with this waker.
pub fn poll_with<F: Future + ?Sized>(future: Pin<&mut F>, waker: &Waker) -> Poll<F::Output> {
    let mut context = Context::from_waker(waker);
    future.poll(&mut context)
}

// ------------------------------------------------------------------ names and numbers

/// `{limit, running, waiting}` of the test cases.
pub fn load(limit: u32, running: u32, waiting: u32) -> StepLoad {
    StepLoad {
        limit,
        running,
        waiting,
    }
}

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

/// "A run of `space/workflow`": a run reference made by hand, with an id of its own for
/// every `number`.
pub fn run(space_name: &str, workflow_name: &str, number: u32) -> RunRef {
    RunRef {
        space: space(space_name),
        workflow: workflow(workflow_name),
        run_id: RunId::new(t0(), number),
    }
}

/// A run of `demo/w` with an id of its own.
pub fn run_w(number: u32) -> RunRef {
    run("demo", "w", number)
}

/// A pool name.
pub fn pool(name: &str) -> PoolName {
    match PoolName::new(name) {
        Ok(pool) => pool,
        Err(error) => panic!("{name:?} is no pool name: {error}"),
    }
}

/// `max_runs` of a `reserve` call.
pub fn max(number: u32) -> NonZeroU32 {
    match NonZeroU32::new(number) {
        Some(number) => number,
        None => panic!("max_runs is at least 1"),
    }
}

/// "The workflow with `max_runs` m": parsed from text with `concurrency: {max_runs: m}`.
pub fn wf(max_runs: u32) -> Workflow {
    let parsed = workflow_of(&format!("concurrency: {{max_runs: {max_runs}}}\n{ONE}"));
    assert_eq!(parsed.max_runs(), max(max_runs), "max_runs of the text");
    parsed
}

// ------------------------------------------------------------------ the gates

/// **The spaces S** of the test cases, section 1, read from configuration text by the bench
/// of task 210. The bench is kept for as long as the case lasts.
pub fn spaces_s() -> Bench {
    Bench::with_spaces(
        t0(),
        "[pools]\nshared = 2\n",
        &[
            ("prod", "[pools]\ndb = 2\nheavy = 1\n"),
            ("dev", "parent = \"prod\"\n"),
            ("own", "parent = \"prod\"\n[pools]\ndb = 1\n"),
            ("solo", ""),
        ],
    )
}

/// "Gate(n)" over these spaces: held.
pub fn gate(max_steps: u32, spaces: &Rc<Spaces>) -> Rc<Limits> {
    Rc::new(Limits::new(max_steps, Rc::clone(spaces)))
}

/// "Open gate(n)" over these spaces: the same after `release()`.
pub fn open_gate(max_steps: u32, spaces: &Rc<Spaces>) -> Rc<Limits> {
    let limits = gate(max_steps, spaces);
    limits.release();
    assert!(limits.is_open(), "a gate is open after release()");
    limits
}

/// The load of one pool as this space sees it.
pub fn pool_load(limits: &Limits, space_name: &str, pool_name: &str) -> StepLoad {
    let pools = limits.pools_of(&space(space_name));
    match pools.get(&pool(pool_name)) {
        Some(load) => *load,
        None => panic!("pools_of({space_name}) has no pool {pool_name}: {pools:?}"),
    }
}

/// `pools_of` of a space as a case writes it: the names with their loads, in order.
pub fn pools_of(limits: &Limits, space_name: &str) -> Vec<(String, StepLoad)> {
    limits
        .pools_of(&space(space_name))
        .into_iter()
        .map(|(name, load)| (name.to_string(), load))
        .collect()
}

/// The pools as a case writes them.
pub fn loads(expected: &[(&str, StepLoad)]) -> Vec<(String, StepLoad)> {
    expected
        .iter()
        .map(|(name, load)| ((*name).to_owned(), *load))
        .collect()
}

// ------------------------------------------------------------------ the decision

/// `reserve(demo, w, max_runs, on_overlap)`.
pub fn reserve_w(
    limits: &Limits,
    max_runs: u32,
    on_overlap: OnOverlap,
) -> Result<Reservation, OverlapError> {
    limits.reserve(&demo(), &w(), max(max_runs), on_overlap)
}

/// The reservation of an answer that the case expects to be allowed.
#[must_use = "a reservation that is not bound is dropped at once and gives its place back"]
pub fn allowed(what: &str, answer: Result<Reservation, OverlapError>) -> Reservation {
    match answer {
        Ok(reservation) => reservation,
        Err(error) => panic!("{what} is refused, and the case expects it allowed: {error}"),
    }
}

/// The error of an answer that the case expects to be a refusal.
pub fn refusal(what: &str, answer: Result<Reservation, OverlapError>) -> OverlapError {
    match answer {
        Ok(_) => panic!("{what} is allowed, and the case expects a refusal"),
        Err(error) => error,
    }
}

/// `OverlapError::Busy` of `demo/w` with this `max_runs`.
pub fn busy(max_runs: u32) -> OverlapError {
    OverlapError::Busy {
        space: demo(),
        workflow: w(),
        max_runs: max(max_runs),
    }
}

/// `OverlapError::QueueTaken` of `demo/w` with this `max_runs`.
pub fn queue_taken(max_runs: u32) -> OverlapError {
    OverlapError::QueueTaken {
        space: demo(),
        workflow: w(),
        max_runs: max(max_runs),
    }
}

/// Fails unless `reserve(demo, w, max_runs, Skip)` answers `Busy`.
pub fn assert_busy(what: &str, limits: &Limits, max_runs: u32) {
    let answer = reserve_w(limits, max_runs, OnOverlap::Skip);
    assert_eq!(refusal(what, answer), busy(max_runs), "{what}");
}

/// Fails unless `reserve(demo, w, max_runs, Queue)` answers `QueueTaken`.
pub fn assert_queue_taken(what: &str, limits: &Limits, max_runs: u32) {
    let answer = reserve_w(limits, max_runs, OnOverlap::Queue);
    assert_eq!(refusal(what, answer), queue_taken(max_runs), "{what}");
}

// ------------------------------------------------------------------ the engine cases

/// The starter of a case on the rig.
pub type RigStarts = LimitedStarts<RecStore, Provider, Launcher, NoHistory, NoChecker>;

/// An open gate(n) over the spaces of the rig, and the starter around the engine of the rig.
pub fn rig_starts(rig: &Rig, max_steps: u32) -> (Rc<Limits>, RigStarts) {
    let limits = open_gate(max_steps, &rig.fx.spaces);
    let starter = LimitedStarts::new(rig.engine(), Rc::clone(&limits));
    (limits, starter)
}

/// The second run of `demo/w` of a case: the run with the id `SECOND`.
pub fn second() -> RunRef {
    run_of(SECOND)
}

/// T0 + `hours` hours: a fire time.
pub fn fire(hours: u64) -> Timestamp {
    at(hours * 3600)
}

/// The interval of one hour that ends at this moment.
pub fn hour_before(end: Timestamp) -> Interval {
    let Some(start) = end.checked_sub(Duration::from_secs(3600)) else {
        panic!("{end} − 1 hour is no timestamp");
    };
    match Interval::new(start, end) {
        Ok(interval) => interval,
        Err(error) => panic!("the interval that ends at {end} is refused: {error}"),
    }
}

/// A `DueRun` of `demo/w` for the fire time T0 + `hours` hours, with the interval of the hour
/// before it.
pub fn due(hours: u64, max_runs: u32, on_overlap: OnOverlap) -> DueRun {
    DueRun {
        space: demo(),
        workflow: w(),
        scheduled_for: fire(hours),
        interval: hour_before(fire(hours)),
        max_runs: max(max_runs),
        on_overlap,
    }
}

/// `start_scheduled`, under the watchdog.
pub async fn scheduled<R: StartRuns<Error = StartRunError>>(
    starter: &R,
    due: &DueRun,
    entropy: u32,
) -> Result<Started, StartRunError> {
    within(
        "the answer of start_scheduled",
        starter.start_scheduled(due, entropy),
    )
    .await
}

/// `start_scheduled` where the case expects `Ok(Started::Run(run))`.
pub async fn scheduled_run<R: StartRuns<Error = StartRunError>>(
    what: &str,
    starter: &R,
    due: &DueRun,
    entropy: u32,
) -> RunRef {
    match scheduled(starter, due, entropy).await {
        Ok(Started::Run(run)) => run,
        other => panic!("{what} did not answer Ok(Started::Run): {other:?}"),
    }
}

/// `start_scheduled` where the case expects `Ok(Started::Skipped)`.
pub async fn scheduled_skip<R: StartRuns<Error = StartRunError>>(
    what: &str,
    starter: &R,
    due: &DueRun,
    entropy: u32,
) {
    match scheduled(starter, due, entropy).await {
        Ok(Started::Skipped) => {}
        other => panic!("{what} did not answer Ok(Started::Skipped): {other:?}"),
    }
}

/// How often the store of the fixture was called so far, as far as the fixture counts it:
/// the creations and writes of runs, and the reads of the record of a workflow. A case
/// compares the value before and after a start that is skipped.
pub fn store_calls(fixture: &Fixture) -> (usize, u32) {
    let writes = fixture
        .events()
        .iter()
        .filter(|event| event.is_write())
        .count();
    (writes, fixture.store.record_reads())
}

/// The launches of the fixture as a case writes them: the run id and the key, in the order
/// of the calls of the launcher.
pub fn launches(fixture: &Fixture) -> Vec<(String, String)> {
    fixture
        .launches()
        .iter()
        .map(|launch| (launch.run_id.to_string(), launch.step.to_string()))
        .collect()
}

/// Launches as a case writes them.
pub fn launched(expected: &[(&RunRef, &str)]) -> Vec<(String, String)> {
    expected
        .iter()
        .map(|(run, key)| (run.run_id.to_string(), (*key).to_owned()))
        .collect()
}

/// The stored status of a run.
pub async fn status_of(fixture: &Fixture, run: &RunRef) -> RunStatus {
    fixture.stored_run(run).await.status
}

/// The stored steps of a run as a case writes them: the key and the status.
pub async fn steps_of(fixture: &Fixture, run: &RunRef) -> Vec<(String, StepStatus)> {
    fixture
        .stored_steps(run)
        .await
        .into_iter()
        .map(|state| (state.step.to_string(), state.status))
        .collect()
}

/// Waits until the fixture has seen `times` writes of a run state with this status, then
/// lets the tasks settle, so that a run task that wrote its last state has ended.
pub async fn run_written(fixture: &Fixture, status: &str, times: usize) {
    fixture.seen_times(&format!("run {status}"), times).await;
    fixture.settle().await;
}

/// Waits until `steps()` reads this load, lets the tasks settle and reads it again. For a
/// reading that follows the end of an attempt: what the engine does between the end of an
/// attempt and its next request is not all done on the thread of the runtime, so a fixed
/// number of turns does not say how far it has come.
pub async fn steps_read(fixture: &Fixture, limits: &Limits, expected: StepLoad) {
    within(&format!("steps() as {expected:?}"), async {
        while limits.steps() != expected {
            tokio::task::yield_now().await;
        }
    })
    .await;
    fixture.settle().await;
    assert_eq!(limits.steps(), expected, "after the settling");
}

// ------------------------------------------------------------------ the restart cases

/// The engine of the rig with this gate: "a new engine with gate(n)".
pub fn rig_engine(rig: &Rig, limits: &Rc<Limits>) -> Cancelling<Limits> {
    rig.engine().with_gate(Rc::clone(limits))
}

/// "Adopt the run and hand the answer to `adopted`", on the rig: `adopt`, which the case
/// expects to answer `Adoption::Driven`, and `Limits::adopted` with nothing awaited in
/// between. The answer is the summary of the `StartedRun`.
pub async fn adopt_into(engine: &Cancelling<Limits>, limits: &Limits, run: &RunRef) -> RunSummary {
    let started = cancel_kit::adopted(cancel_kit::adopt_of(engine, run).await);
    let summary = started.summary().clone();
    limits.adopted(started);
    summary
}

/// The same on the kit of 203.
pub async fn kit_adopt_into(
    engine: &Adopting<Limits, FileStore>,
    limits: &Limits,
    run: &RunRef,
) -> RunSummary {
    let started = adopt_kit::driven(adopt_kit::adopt_of(engine, run).await);
    let summary = started.summary().clone();
    limits.adopted(started);
    summary
}

/// "The attempt that was found ends": the result of attempt 1 of `a` of the run `RID` is
/// written with exit 0, and one wait of the watch passes.
pub async fn found_ends(kit: &Kit) {
    kit.res("a", 1, 5, 0);
    kit.waits_pass(1).await;
}

// ------------------------------------------------------------------ the seeds

/// The `NewRun` of `HEAD` + `body` for a run of `demo/w` with this id: the id stands in its
/// state, in its context and in each of its step states.
pub fn new_run_as(body: &str, run: &RunRef) -> NewRun {
    let mut new = new_run(body);
    new.state.run_id = run.run_id.clone();
    new.context.run_id = run.run_id.clone();
    for step in &mut new.steps {
        step.run_id = run.run_id.clone();
    }
    new
}

/// Seeds a run with this id as an earlier daemon left it while it was `queued`.
pub async fn seed_queued(kit: &Kit, body: &str, run: &RunRef) {
    kit.seed_with(&new_run_as(body, run), &[], &[]).await;
}

/// **A run found running with a step that is ready** (test cases, section 1): the run state
/// says `running`, every step is `waiting` and has no attempt.
pub async fn seed_ready(kit: &Kit, body: &str, run: &RunRef) {
    let new = new_run_as(body, run);
    let running = RunState {
        status: RunStatus::Running,
        ..new.state.clone()
    };
    kit.seed_with(&new, &[], &[running]).await;
}

/// The key of an entry or of a step from its text, such as `on_failure.0`.
pub fn key_text(text: &str) -> StepKey {
    crate::adopt_kit::key_of(text)
}
