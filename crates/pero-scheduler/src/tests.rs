//! The unit tests of the crate: what the acceptance tests cannot show.
//!
//! The store of these tests is the file store in a temporary folder behind a wrapper whose
//! calls can wait, which the file store itself never does, and which can hide the context
//! of every run, fail the listing of the active runs and list addresses that have no marker.
//!
//! The tests that call `Scheduler::recover` and read the log are in `tests/recovery.rs`.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::io;
use std::num::NonZeroU32;
use std::path::Path;
use std::pin::{Pin, pin};
use std::rc::Rc;
use std::sync::{Arc, Once};
use std::task::{Context, Poll, Waker};

use pero_config::{Config, Environment, Spaces};
use pero_contracts::api::RunRef;
use pero_contracts::state::{
    AcceptedThrough, AcceptedWorkflow, Actor, LastInterval, PausedState, RunContext, RunState,
    RunStatus, StateFile, StepKey, StepResult, StepState, Trigger,
};
use pero_contracts::workflow::OnOverlap;
use pero_contracts::{Interval, ManualClock, RunId, SpaceName, Timestamp, WorkflowName};
use pero_state::{
    Acceptance, AcceptedCopy, AttemptFiles, AuditTrail, ChangeWorkflowError, CreateRunError,
    FileStore, NewRun, NewVersion, ReadStateError, ReadWorkflowError, Removal, RunFiles, RunStore,
    StepFiles, StorageError, Take, WorkflowStore, WriteStateError, WriteWorkflowError,
};
use tempfile::TempDir;

use crate::error::Chain;
use crate::scheduler::entry_bytes;
use crate::{DueRun, Scheduler, StartRuns, Started};

mod recovery;

// ------------------------------------------------------------------ the log

thread_local! {
    /// The records of the test that runs on this thread.
    static RECORDS: RefCell<Vec<(log::Level, String)>> = const { RefCell::new(Vec::new()) };
}

struct Capture;

impl log::Log for Capture {
    fn enabled(&self, _: &log::Metadata<'_>) -> bool {
        true
    }

    fn log(&self, record: &log::Record<'_>) {
        RECORDS.with(|records| {
            records
                .borrow_mut()
                .push((record.level(), record.args().to_string()));
        });
    }

    fn flush(&self) {}
}

static CAPTURE: Capture = Capture;

/// Installs the logger that keeps the records, and forgets those of this thread.
pub(crate) fn capture() {
    static INSTALL: Once = Once::new();
    INSTALL.call_once(|| {
        log::set_logger(&CAPTURE).unwrap();
        log::set_max_level(log::LevelFilter::Trace);
    });
    RECORDS.with(|records| records.borrow_mut().clear());
}

pub(crate) fn records() -> Vec<(log::Level, String)> {
    RECORDS.with(|records| records.borrow().clone())
}

pub(crate) fn records_at(level: log::Level) -> Vec<String> {
    records()
        .into_iter()
        .filter(|(found, _)| *found == level)
        .map(|(_, text)| text)
        .collect()
}

// ------------------------------------------------------------------ the store

/// The file store behind switches.
struct Store {
    inner: Rc<FileStore>,
    /// `accepted_workflow` does not answer while this is set.
    hold_accepted: Cell<bool>,
    /// `write_last_interval` does not answer while this is set.
    hold_write: Cell<bool>,
    /// `run_context` answers `Ok(None)` while this is set.
    no_context: Cell<bool>,
    /// `active_runs` answers an error while this is set.
    fail_active: Cell<bool>,
    /// Addresses that `active_runs` lists beside the markers of the file store. They have
    /// no marker and no run.
    extra_active: RefCell<Vec<RunRef>>,
    accepted_calls: Cell<u32>,
}

/// Does not complete while the switch is set. Nothing wakes it: the tests poll by hand.
async fn held(switch: &Cell<bool>) {
    std::future::poll_fn(|_| {
        if switch.get() {
            Poll::Pending
        } else {
            Poll::Ready(())
        }
    })
    .await;
}

impl WorkflowStore for Store {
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
        self.inner.accepted_record(space, workflow).await
    }

    async fn accepted_workflow(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<Option<AcceptedCopy>, ReadWorkflowError> {
        self.accepted_calls.set(self.accepted_calls.get() + 1);
        held(&self.hold_accepted).await;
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
        held(&self.hold_write).await;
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

impl RunStore for Store {
    async fn create_run(&self, new: &NewRun) -> Result<(), CreateRunError> {
        self.inner.create_run(new).await
    }

    async fn write_run_state(&self, state: &RunState) -> Result<(), WriteStateError> {
        self.inner.write_run_state(state).await
    }

    async fn write_step_state(
        &self,
        run: &RunRef,
        state: &StepState,
    ) -> Result<(), WriteStateError> {
        self.inner.write_step_state(run, state).await
    }

    async fn run_state(&self, run: &RunRef) -> Result<Option<RunState>, ReadStateError> {
        self.inner.run_state(run).await
    }

    async fn run_context(&self, run: &RunRef) -> Result<Option<RunContext>, ReadStateError> {
        if self.no_context.get() {
            return Ok(None);
        }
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
        if self.fail_active.get() {
            return Err(StorageError::ListFolder {
                path: "/data/active".to_owned(),
                source: io::Error::other("the disk is on fire"),
            });
        }
        let mut runs = self.inner.active_runs().await?;
        runs.extend(self.extra_active.borrow().iter().cloned());
        runs.sort_by(RunRef::list_order);
        Ok(runs)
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

// ------------------------------------------------------------------ the starter

#[derive(Debug, thiserror::Error)]
#[error("the start was refused")]
struct Refused(#[source] io::Error);

#[derive(Clone, Copy)]
enum Answer {
    Run,
    Skipped,
    Refused,
}

/// Records every call and answers what the test tells it to.
struct Starter {
    calls: RefCell<Vec<(DueRun, u32)>>,
    answer: Cell<Answer>,
    /// `start_scheduled` records its call and does not answer while this is set.
    hold: Cell<bool>,
}

impl Starter {
    fn new() -> Starter {
        Starter {
            calls: RefCell::default(),
            answer: Cell::new(Answer::Run),
            hold: Cell::new(false),
        }
    }

    fn fire_times(&self) -> Vec<Timestamp> {
        self.calls
            .borrow()
            .iter()
            .map(|(due, _)| due.scheduled_for)
            .collect()
    }
}

impl StartRuns for Starter {
    type Error = Refused;

    async fn start_scheduled(&self, due: &DueRun, entropy: u32) -> Result<Started, Refused> {
        self.calls.borrow_mut().push((due.clone(), entropy));
        held(&self.hold).await;
        match self.answer.get() {
            Answer::Run => Ok(Started::Run(RunRef {
                space: due.space.clone(),
                workflow: due.workflow.clone(),
                run_id: RunId::new(due.scheduled_for, entropy),
            })),
            Answer::Skipped => Ok(Started::Skipped),
            Answer::Refused => Err(Refused(io::Error::other("the disk is on fire"))),
        }
    }
}

// ------------------------------------------------------------------ the bench

const DAILY: &str = "schedule: {cron: \"0 3 * * *\"}\n";
const MARS: &str = "schedule: {cron: \"0 3 * * *\", timezone: Mars/Olympus}\n";
const NEVER: &str = "schedule: {cron: \"0 0 30 2 *\"}\n";
const NOT_A_WORKFLOW: &str = "not a workflow";

fn wf(name: &str, lines: &str) -> String {
    format!(
        "format: 1\nname: {name}\ndefaults: {{timeout: 1m}}\n{lines}steps:\n  - {{id: only, run: \"true\"}}\n"
    )
}

fn team() -> SpaceName {
    SpaceName::new("team").unwrap()
}

fn name(text: &str) -> WorkflowName {
    WorkflowName::new(text).unwrap()
}

fn ts(text: &str) -> Timestamp {
    text.parse().unwrap()
}

/// `2026-12-<day>T03:00:00.000Z`.
fn t(day: u32) -> Timestamp {
    ts(&format!("2026-12-{day:02}T03:00:00.000Z"))
}

fn i(from: u32, to: u32) -> Interval {
    Interval::new(t(from), t(to)).unwrap()
}

struct Bench {
    files: Rc<FileStore>,
    store: Rc<Store>,
    spaces: Rc<Spaces>,
    clock: Arc<ManualClock>,
    starter: Rc<Starter>,
    _folder: TempDir,
}

impl Bench {
    /// One space, `team`, in the zone `UTC` with schedules on.
    fn new(now: Timestamp) -> Bench {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path().canonicalize().unwrap();
        let root = root.to_str().unwrap().to_owned();
        for folder in ["spaces", "apps", "conf/spaces.d"] {
            std::fs::create_dir_all(format!("{root}/{folder}")).unwrap();
        }
        let main = format!("{root}/conf/pero.toml");
        std::fs::write(&main, "").unwrap();
        std::fs::write(
            format!("{root}/conf/spaces.d/team.toml"),
            "timezone = \"UTC\"\nschedules_on = true\n",
        )
        .unwrap();
        let environment = Environment::new([
            ("PERO_DAEMON_SPACES_ROOT", format!("{root}/spaces")),
            ("PERO_DAEMON_APPS_ROOT", format!("{root}/apps")),
            ("PERO_DAEMON_DATA_ROOT", format!("{root}/data")),
        ]);
        let config = Config::load(Some(Path::new(&main)), &environment).unwrap();
        let spaces = Spaces::load(&config).unwrap();
        let files = Rc::new(FileStore::new(format!("{root}/data")).unwrap());
        Bench {
            store: Rc::new(Store {
                inner: Rc::clone(&files),
                hold_accepted: Cell::new(false),
                hold_write: Cell::new(false),
                no_context: Cell::new(false),
                fail_active: Cell::new(false),
                extra_active: RefCell::default(),
                accepted_calls: Cell::new(0),
            }),
            files,
            spaces: Rc::new(spaces),
            clock: Arc::new(ManualClock::new(now)),
            starter: Rc::new(Starter::new()),
            _folder: folder,
        }
    }

    fn now(&self) -> Timestamp {
        pero_contracts::Clock::now(&*self.clock)
    }

    async fn accept_text(&self, workflow: &str, text: &str) {
        let new = NewVersion {
            space: team(),
            workflow: name(workflow),
            yaml: text.to_owned(),
            accepted_at: self.now(),
            accepted_by: Actor::Daemon,
            through: AcceptedThrough::Reload,
            source_root: None,
            source_file: None,
        };
        self.files.accept_workflow(&new, None).await.unwrap();
    }

    async fn accept(&self, workflow: &str, lines: &str) {
        self.accept_text(workflow, &wf(workflow, lines)).await;
    }

    async fn put_file(&self, workflow: &str, interval: Interval) {
        let last = LastInterval {
            format: LastInterval::FORMAT,
            space: team(),
            workflow: name(workflow),
            interval,
        };
        self.files.write_last_interval(&last).await.unwrap();
    }

    async fn file(&self, workflow: &str) -> Option<Interval> {
        let last = self
            .files
            .last_interval(&team(), &name(workflow))
            .await
            .unwrap();
        last.map(|last| last.interval)
    }

    async fn pause(&self, workflow: &str) {
        let state = PausedState {
            format: PausedState::FORMAT,
            space: team(),
            workflow: name(workflow),
            paused: true,
            changed_at: self.now(),
            changed_by: Actor::Daemon,
        };
        self.files.write_paused_state(&state).await.unwrap();
    }

    /// An active scheduled run of the workflow for the fire time `T(day)`.
    async fn scheduled_run(&self, workflow: &str, day: u32) {
        let copy = self
            .files
            .accepted_workflow(&team(), &name(workflow))
            .await
            .unwrap()
            .unwrap();
        let run_id = RunId::new(t(day), 7);
        let new = NewRun {
            state: RunState {
                format: RunState::FORMAT,
                run_id: run_id.clone(),
                space: team(),
                workflow: name(workflow),
                status: RunStatus::Running,
                started_at: t(day),
                ended_at: None,
                requests: Vec::new(),
            },
            context: RunContext {
                format: RunContext::FORMAT,
                run_id,
                space: team(),
                workflow: name(workflow),
                workflow_version: copy.record.version,
                workflow_hash: copy.record.hash,
                trigger: Trigger::Schedule {
                    scheduled_for: t(day),
                },
                started_by: Actor::Daemon,
                started_at: t(day),
                interval: i(day - 1, day),
                run_attempt: 1,
                params: BTreeMap::new(),
                overridden: BTreeSet::new(),
                vars: BTreeMap::new(),
                source_root: None,
            },
            workflow: copy.yaml.into_bytes(),
            steps: Vec::new(),
        };
        self.files.create_run(&new).await.unwrap();
    }

    async fn load(&self) -> Scheduler<Store, Starter> {
        let mut next = 7;
        Scheduler::load(
            Rc::clone(&self.store),
            Rc::clone(&self.spaces),
            Rc::clone(&self.starter),
            self.clock.clone(),
            Box::new(move || {
                next += 1;
                next - 1
            }),
        )
        .await
        .unwrap()
    }

    async fn released(&self) -> Scheduler<Store, Starter> {
        let scheduler = self.load().await;
        scheduler.release();
        scheduler
    }
}

/// `team/daily` accepted with the daily schedule, the clock at noon of 24 December 2026.
async fn daily() -> Bench {
    let bench = Bench::new(ts("2026-12-24T12:00:00.000Z"));
    bench.accept("daily", DAILY).await;
    bench
}

/// One poll of a future, with a waker that does nothing.
pub(crate) fn poll_once<F: Future + ?Sized>(future: Pin<&mut F>) -> Poll<F::Output> {
    future.poll(&mut Context::from_waker(Waker::noop()))
}

// ------------------------------------------------------------------ the tests

/// Case 71 (S56): the entry type with its key stays small.
#[test]
fn an_entry_is_at_most_1024_bytes() {
    let bytes = entry_bytes();
    assert!(bytes <= 1024, "an entry has {bytes} bytes");
}

/// Case 63, first part (S48, S52): a failed start is an `error` record that names the space,
/// the workflow, the fire time and the cause with its source.
#[tokio::test(flavor = "local")]
async fn a_failed_start_is_logged_at_error_with_its_fire_time() {
    let bench = daily().await;
    let scheduler = bench.released().await;
    capture();
    bench.starter.answer.set(Answer::Refused);
    bench.clock.set(t(25));
    assert_eq!(scheduler.turn().await, Some(t(26)));
    assert_eq!(bench.starter.fire_times(), [t(25)]);

    let errors = records_at(log::Level::Error);
    assert_eq!(errors.len(), 1, "{errors:?}");
    for part in [
        "team",
        "daily",
        "2026-12-25T03:00:00.000Z",
        "the start was refused: the disk is on fire",
    ] {
        assert!(errors[0].contains(part), "{part:?} is not in {errors:?}");
    }
    let text = wf("daily", DAILY);
    assert!(records().iter().all(|(_, line)| !line.contains(&text)));
}

/// Case 63, second part (S13, S52): a skipped fire time is an `info` record.
#[tokio::test(flavor = "local")]
async fn a_skipped_fire_time_is_logged_at_info() {
    let bench = daily().await;
    let scheduler = bench.released().await;
    capture();
    bench.starter.answer.set(Answer::Skipped);
    bench.clock.set(t(25));
    scheduler.turn().await;
    assert_eq!(bench.file("daily").await, Some(i(24, 25)));

    let all = records();
    assert_eq!(all.len(), 1, "{all:?}");
    let (level, line) = &all[0];
    assert_eq!(*level, log::Level::Info);
    for part in ["team", "daily", "2026-12-25T03:00:00.000Z", "skipped"] {
        assert!(line.contains(part), "{part:?} is not in {line:?}");
    }
}

/// S52: a started run is an `info` record with the fire time and the run id.
#[tokio::test(flavor = "local")]
async fn a_started_run_is_logged_at_info_with_its_run_id() {
    let bench = daily().await;
    let scheduler = bench.released().await;
    capture();
    bench.clock.set(t(25));
    scheduler.turn().await;

    let all = records();
    assert_eq!(all.len(), 1, "{all:?}");
    let (level, line) = &all[0];
    assert_eq!(*level, log::Level::Info);
    let run_id = RunId::new(t(25), 7).to_string();
    for part in ["team", "daily", "2026-12-25T03:00:00.000Z", run_id.as_str()] {
        assert!(line.contains(part), "{part:?} is not in {line:?}");
    }
}

/// Case 63, third part (S50, S52): a workflow that cannot be scheduled is an `error` record
/// that names it, and no record holds the text of a workflow file.
#[tokio::test(flavor = "local")]
async fn workflows_that_cannot_be_scheduled_are_logged_at_error() {
    let bench = Bench::new(ts("2026-12-24T12:00:00.000Z"));
    bench.accept("mars", MARS).await;
    bench.put_file("mars", i(20, 21)).await;
    bench.accept("never", NEVER).await;
    bench.accept_text("broken", NOT_A_WORKFLOW).await;
    bench.accept("daily", DAILY).await;
    capture();
    let scheduler = bench.load().await;
    assert_eq!(scheduler.scheduled(), 1);

    let errors = records_at(log::Level::Error);
    assert_eq!(errors.len(), 3, "{errors:?}");
    for workflow in ["mars", "never", "broken"] {
        let named = format!("workflow {workflow} in the space team");
        assert!(
            errors.iter().any(|line| line.contains(&named)),
            "{named:?} is not in {errors:?}"
        );
    }
    assert!(
        errors
            .iter()
            .any(|line| line.contains("mars") && line.contains("Mars/Olympus")),
        "{errors:?}"
    );
    assert_eq!(records().len(), 3, "only the three errors are logged");
    for text in [
        wf("mars", MARS),
        wf("never", NEVER),
        wf("daily", DAILY),
        NOT_A_WORKFLOW.to_owned(),
    ] {
        assert!(
            records().iter().all(|(_, line)| !line.contains(&text)),
            "a record holds the text {text:?}: {:?}",
            records()
        );
    }
}

/// S52: the file repaired from an active run is an `info` record with the fire time.
#[tokio::test(flavor = "local")]
async fn a_repaired_file_is_logged_at_info() {
    let bench = daily().await;
    bench.put_file("daily", i(23, 24)).await;
    bench.scheduled_run("daily", 25).await;
    bench.clock.set(ts("2026-12-25T03:05:00.000Z"));
    capture();
    let scheduler = bench.load().await;
    assert_eq!(bench.file("daily").await, Some(i(24, 25)));
    assert_eq!(scheduler.next_fire_of(&team(), &name("daily")), Some(t(26)));

    let all = records();
    assert_eq!(all.len(), 1, "{all:?}");
    assert_eq!(all[0].0, log::Level::Info);
    assert!(all[0].1.contains("2026-12-25T03:00:00.000Z"), "{all:?}");
}

/// Design review 2, finding 19 (S22): a run that exists and whose `run_context` answers
/// `None` raises no mark, and that is no failure: nothing is logged for it.
#[tokio::test(flavor = "local")]
async fn a_run_that_exists_without_a_context_settles_nothing() {
    let bench = daily().await;
    bench.put_file("daily", i(23, 24)).await;
    bench.scheduled_run("daily", 25).await;
    bench.clock.set(ts("2026-12-25T03:05:00.000Z"));
    bench.store.no_context.set(true);
    capture();
    let scheduler = bench.load().await;
    assert_eq!(bench.file("daily").await, Some(i(23, 24)));
    assert_eq!(scheduler.next_fire_of(&team(), &name("daily")), Some(t(25)));
    assert_eq!(records(), [], "an absent context is not logged");

    scheduler.release();
    assert_eq!(scheduler.turn().await, Some(t(26)));
    assert_eq!(bench.starter.fire_times(), [t(25)]);
    assert_eq!(bench.file("daily").await, Some(i(24, 25)));
}

/// Design review 2, finding 19 (S40, fourth sentence; S4): a turn that is dropped before it
/// has taken a named workflow up leaves the name for the next turn.
#[tokio::test(flavor = "local")]
async fn a_dropped_turn_leaves_the_name_for_the_next_turn() {
    let bench = daily().await;
    let scheduler = bench.released().await;
    assert_eq!(scheduler.scheduled(), 1);

    bench.pause("daily").await;
    scheduler.changed(&team(), &name("daily"));
    bench.store.hold_accepted.set(true);
    {
        let mut turn = pin!(scheduler.turn());
        assert_eq!(poll_once(turn.as_mut()), Poll::Pending);
        assert_eq!(poll_once(turn.as_mut()), Poll::Pending);
    }
    // The turn is gone in the middle of its read, and nothing was taken up.
    assert_eq!(scheduler.scheduled(), 1);
    assert_eq!(bench.file("daily").await, Some(i(23, 24)));

    bench.store.hold_accepted.set(false);
    assert_eq!(scheduler.turn().await, None);
    assert_eq!(scheduler.scheduled(), 0);
    assert_eq!(bench.file("daily").await, None);

    // The name is forgotten now: a further turn reads nothing.
    let before = bench.store.accepted_calls.get();
    assert_eq!(scheduler.turn().await, None);
    assert_eq!(bench.store.accepted_calls.get(), before);
}

/// S14, S40: a call of `changed` for a workflow whose take-up is in flight is not forgotten
/// with the name of that take-up: the next turn reads the workflow again, and the one after
/// it does not.
#[tokio::test(flavor = "local")]
async fn a_change_told_during_its_own_take_up_is_kept_for_the_next_turn() {
    let bench = daily().await;
    let scheduler = bench.released().await;

    scheduler.changed(&team(), &name("daily"));
    bench.store.hold_accepted.set(true);
    let before = bench.store.accepted_calls.get();
    {
        let mut turn = pin!(scheduler.turn());
        assert_eq!(poll_once(turn.as_mut()), Poll::Pending);
        assert_eq!(bench.store.accepted_calls.get(), before + 1);
        // The read of the take-up is under way, and the workflow is named again.
        scheduler.changed(&team(), &name("daily"));
        bench.store.hold_accepted.set(false);
        assert_eq!(poll_once(turn.as_mut()), Poll::Ready(Some(t(25))));
    }
    assert_eq!(bench.store.accepted_calls.get(), before + 1);

    assert_eq!(scheduler.turn().await, Some(t(25)));
    assert_eq!(bench.store.accepted_calls.get(), before + 2);
    assert_eq!(scheduler.turn().await, Some(t(25)));
    assert_eq!(bench.store.accepted_calls.get(), before + 2);
}

/// S4, S23: a turn that is dropped while the file is written leaves on disk what a crash
/// there leaves, the fire time counts as tried, and the next turn writes the file.
#[tokio::test(flavor = "local")]
async fn a_turn_dropped_in_the_file_write_is_made_up_for_by_the_next_turn() {
    let bench = daily().await;
    let scheduler = bench.released().await;
    bench.clock.set(t(25));
    bench.store.hold_write.set(true);
    {
        let mut turn = pin!(scheduler.turn());
        assert_eq!(poll_once(turn.as_mut()), Poll::Pending);
    }
    assert_eq!(bench.starter.fire_times(), [t(25)]);
    assert_eq!(bench.file("daily").await, Some(i(23, 24)));

    bench.store.hold_write.set(false);
    assert_eq!(scheduler.turn().await, Some(t(26)));
    assert_eq!(bench.starter.fire_times(), [t(25)], "no second start");
    assert_eq!(bench.file("daily").await, Some(i(24, 25)));
}

/// S4: a turn that is dropped while a start is in flight frees the place of the turn, and
/// its fire time counts as tried.
#[tokio::test(flavor = "local")]
async fn a_dropped_turn_frees_the_place_for_the_next_one() {
    let bench = daily().await;
    let scheduler = bench.released().await;
    bench.clock.set(t(25));
    bench.store.hold_write.set(true);
    {
        let mut first = pin!(scheduler.turn());
        assert_eq!(poll_once(first.as_mut()), Poll::Pending);
        // A second turn waits for the first and does nothing meanwhile.
        let mut second = pin!(scheduler.turn());
        assert_eq!(poll_once(second.as_mut()), Poll::Pending);
        assert_eq!(bench.starter.fire_times(), [t(25)]);
    }
    bench.store.hold_write.set(false);
    bench.clock.set(t(26));
    assert_eq!(scheduler.turn().await, Some(t(27)));
    assert_eq!(bench.starter.fire_times(), [t(25), t(26)]);
    assert_eq!(bench.file("daily").await, Some(i(25, 26)));
}

/// 211 U8, from the code review of 210, finding 2 (210 S4, S13): a turn that is dropped
/// inside `start_scheduled` and a second turn at the same time make one call for that fire
/// time, and the next fire time is started as always.
#[tokio::test(flavor = "local")]
async fn a_turn_dropped_inside_the_start_makes_one_call_for_its_fire_time() {
    let bench = daily().await;
    let scheduler = bench.released().await;
    bench.clock.set(t(25));
    bench.starter.hold.set(true);
    {
        let mut turn = pin!(scheduler.turn());
        assert_eq!(poll_once(turn.as_mut()), Poll::Pending);
        assert_eq!(bench.starter.fire_times(), [t(25)]);
        assert_eq!(poll_once(turn.as_mut()), Poll::Pending);
    }
    // The turn is gone inside the start. Its fire time counts as tried.
    bench.starter.hold.set(false);
    assert_eq!(scheduler.turn().await, Some(t(26)));
    assert_eq!(bench.starter.fire_times(), [t(25)], "no second start");

    bench.clock.set(t(26));
    assert_eq!(scheduler.turn().await, Some(t(27)));
    assert_eq!(bench.starter.fire_times(), [t(25), t(26)]);
    assert_eq!(bench.file("daily").await, Some(i(25, 26)));
}

/// 211 U9, from the code review of 210, finding 4 (210 S41, S47): after two changes of a
/// schedule in a row the entry follows the last one, and `max_runs` and `on_overlap` of the
/// `DueRun` are those of the copy with the other schedule.
#[tokio::test(flavor = "local")]
async fn two_changes_of_a_schedule_in_a_row_give_the_values_of_the_last_copy() {
    let bench = daily().await;
    let scheduler = bench.released().await;
    assert_eq!(scheduler.next_fire_of(&team(), &name("daily")), Some(t(25)));

    bench
        .accept(
            "daily",
            "schedule: {cron: \"0 4 * * *\"}\nconcurrency: {max_runs: 2, on_overlap: skip}\n",
        )
        .await;
    scheduler.changed(&team(), &name("daily"));
    assert_eq!(scheduler.turn().await, Some(ts("2026-12-25T04:00:00.000Z")));

    bench
        .accept(
            "daily",
            "schedule: {cron: \"0 5 * * *\"}\nconcurrency: {max_runs: 3, on_overlap: queue}\n",
        )
        .await;
    scheduler.changed(&team(), &name("daily"));
    let five = ts("2026-12-25T05:00:00.000Z");
    assert_eq!(scheduler.turn().await, Some(five));
    assert_eq!(scheduler.next_fire_of(&team(), &name("daily")), Some(five));
    assert_eq!(bench.starter.fire_times(), [], "a change starts nothing");

    // Neither the first schedule nor the second fires.
    bench.clock.set(ts("2026-12-25T04:30:00.000Z"));
    assert_eq!(scheduler.turn().await, Some(five));
    assert_eq!(bench.starter.fire_times(), []);

    bench.clock.set(five);
    scheduler.turn().await;
    let calls = bench.starter.calls.borrow();
    assert_eq!(calls.len(), 1, "{calls:?}");
    let due = &calls[0].0;
    assert_eq!(due.scheduled_for, five);
    assert_eq!(due.max_runs, NonZeroU32::new(3).unwrap());
    assert_eq!(due.on_overlap, OnOverlap::Queue);
}

/// 4.2: an entry without a mark answers the first fire time of its timetable, also when that
/// is the first moment of the range.
#[tokio::test(flavor = "local")]
async fn an_entry_without_a_mark_answers_the_first_fire_time() {
    let bench = Bench::new(Timestamp::UNIX_EPOCH);
    bench.accept("daily", DAILY).await;
    let scheduler = bench.released().await;
    assert_eq!(
        scheduler.next_fire(),
        Some(ts("1970-01-01T03:00:00.000Z")),
        "no fire time has passed at the first moment of the range"
    );
    assert_eq!(bench.file("daily").await, None);
}

/// S52: an error is logged with its sources, the outermost first.
#[test]
fn an_error_is_written_with_its_sources() {
    let error = Refused(io::Error::other("the disk is on fire"));
    assert_eq!(
        Chain(&error).to_string(),
        "the start was refused: the disk is on fire"
    );
}
