//! The unit tests of the gate: what only the inside of the crate shows. The log lines, a
//! waker that calls back into the gate, what the gate keeps when everything is gone, and the
//! scheduled start without an engine.
//!
//! A test reaches an awaited run and a bound reservation through the private halves of
//! `adopted` and `bind`, because a `StartedRun` exists only behind a whole engine.

use std::cell::{Cell, RefCell};
use std::future::Future;
use std::io;
use std::num::NonZeroU32;
use std::path::Path;
use std::pin::{Pin, pin};
use std::rc::Rc;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};

use pero_config::{Config, Environment, Spaces};
use pero_contracts::api::{RunRef, StepLoad};
use pero_contracts::state::StepKey;
use pero_contracts::workflow::{OnOverlap, PoolName, Workflow};
use pero_contracts::{Interval, RunId, SpaceName, StepId, Timestamp, WorkflowName};
use pero_engine::Gate;
use tempfile::TempDir;

use super::{Ended, Limits};
use crate::start::start_limited;
use crate::tests::{capture, poll_once, records, records_at};
use crate::{DueRun, OverlapError, Started};

// ------------------------------------------------------------------ the words

/// The spaces of a test: the main file and one file for each space.
fn spaces_of(main: &str, files: &[(&str, &str)]) -> (Rc<Spaces>, TempDir) {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path().canonicalize().unwrap();
    let root = root.to_str().unwrap().to_owned();
    for folder in ["spaces", "apps", "conf/spaces.d"] {
        std::fs::create_dir_all(format!("{root}/{folder}")).unwrap();
    }
    let main_file = format!("{root}/conf/pero.toml");
    std::fs::write(&main_file, main).unwrap();
    for (space, text) in files {
        std::fs::write(format!("{root}/conf/spaces.d/{space}.toml"), text).unwrap();
    }
    let environment = Environment::new([
        ("PERO_DAEMON_SPACES_ROOT", format!("{root}/spaces")),
        ("PERO_DAEMON_APPS_ROOT", format!("{root}/apps")),
        ("PERO_DAEMON_DATA_ROOT", format!("{root}/data")),
    ]);
    let config = Config::load(Some(Path::new(&main_file)), &environment).unwrap();
    (Rc::new(Spaces::load(&config).unwrap()), folder)
}

/// `prod` with the pools `db` (2) and `heavy` (1), and the pool `shared` (2) of the daemon.
fn prod_spaces() -> (Rc<Spaces>, TempDir) {
    spaces_of(
        "[pools]\nshared = 2\n",
        &[("prod", "[pools]\ndb = 2\nheavy = 1\n")],
    )
}

fn held_gate(max_steps: u32, spaces: &Rc<Spaces>) -> Rc<Limits> {
    Rc::new(Limits::new(max_steps, Rc::clone(spaces)))
}

fn open_gate(max_steps: u32, spaces: &Rc<Spaces>) -> Rc<Limits> {
    let limits = held_gate(max_steps, spaces);
    limits.release();
    assert!(limits.is_open());
    limits
}

fn space(text: &str) -> SpaceName {
    SpaceName::new(text).unwrap()
}

fn name(text: &str) -> WorkflowName {
    WorkflowName::new(text).unwrap()
}

fn pool(text: &str) -> PoolName {
    PoolName::new(text).unwrap()
}

fn key(text: &str) -> StepKey {
    StepKey::Step(StepId::new(text).unwrap())
}

fn max(number: u32) -> NonZeroU32 {
    NonZeroU32::new(number).unwrap()
}

fn t0() -> Timestamp {
    "2026-12-25T03:00:00.000Z".parse().unwrap()
}

/// A run of `prod/<workflow>` with an id of its own for every number.
fn run(workflow: &str, number: u32) -> RunRef {
    RunRef {
        space: space("prod"),
        workflow: name(workflow),
        run_id: RunId::new(t0(), number),
    }
}

/// A workflow with this `max_runs`.
fn wf(max_runs: u32) -> Workflow {
    let parsed = pero_workflow::parse(&format!(
        "format: 1\nname: w\ndefaults: {{timeout: 1m}}\nconcurrency: {{max_runs: {max_runs}}}\n\
         steps:\n  - {{id: a, run: \"true\"}}\n"
    ))
    .unwrap();
    assert_eq!(parsed.max_runs(), max(max_runs));
    parsed
}

fn load(limit: u32, running: u32, waiting: u32) -> StepLoad {
    StepLoad {
        limit,
        running,
        waiting,
    }
}

/// One poll that must be Ready.
fn ready<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    match poll_once(future.as_mut()) {
        Poll::Ready(answer) => answer,
        Poll::Pending => panic!("the future is Pending at its first poll"),
    }
}

/// A boxed future after one poll that must be Pending.
fn waiting<'a, T>(future: impl Future<Output = T> + 'a) -> Pin<Box<dyn Future<Output = T> + 'a>> {
    let mut future: Pin<Box<dyn Future<Output = T> + 'a>> = Box::pin(future);
    assert!(poll_once(future.as_mut()).is_pending());
    future
}

/// A future for `bind_ended` and `expect_run` that completes once the switch is set.
fn ended_when(switch: &Rc<Cell<bool>>) -> Ended {
    let switch = Rc::clone(switch);
    Box::pin(std::future::poll_fn(move |_| {
        if switch.get() {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    }))
}

fn due(workflow: &str, max_runs: u32, on_overlap: OnOverlap) -> DueRun {
    let start: Timestamp = "2026-12-24T03:00:00.000Z".parse().unwrap();
    DueRun {
        space: space("prod"),
        workflow: name(workflow),
        scheduled_for: t0(),
        interval: Interval::new(start, t0()).unwrap(),
        max_runs: max(max_runs),
        on_overlap,
    }
}

/// `start_limited` with a creation that answers `answer` and counts its calls, and a
/// binding to a run task that never ends.
async fn start(
    limits: &Limits,
    due: &DueRun,
    answer: Result<RunRef, io::Error>,
    creations: &Cell<u32>,
) -> Result<Started, io::Error> {
    start_limited(
        limits,
        due,
        || {
            creations.set(creations.get() + 1);
            std::future::ready(answer)
        },
        |reservation, run: RunRef| {
            reservation.bind_ended(run.run_id.clone(), Box::pin(std::future::pending()));
            run
        },
    )
    .await
}

// ------------------------------------------------------------------ the log

/// U1 (L46, L40 to L42): a skipped scheduled start logs one line at `info` with the space,
/// the workflow, the fire time and the text of the `OverlapError`, and creates nothing; a
/// start that creates a run logs no line.
#[tokio::test(flavor = "local")]
async fn a_skipped_start_is_logged_at_info_and_a_start_that_creates_a_run_is_not() {
    let (spaces, _folder) = prod_spaces();
    let limits = open_gate(8, &spaces);
    let due = due("w", 1, OnOverlap::Skip);
    let creations = Cell::new(0);
    capture();

    let first = start(&limits, &due, Ok(run("w", 1)), &creations).await;
    assert_eq!(first.unwrap(), Started::Run(run("w", 1)));
    assert_eq!(creations.get(), 1);
    assert_eq!(records(), [], "a start that creates a run logs nothing");

    // The reservation of the first run is bound and its run has not asked: no place.
    let second = start(&limits, &due, Ok(run("w", 2)), &creations).await;
    assert_eq!(second.unwrap(), Started::Skipped);
    assert_eq!(creations.get(), 1, "a skipped start creates nothing");

    let all = records();
    assert_eq!(all.len(), 1, "{all:?}");
    let (level, line) = &all[0];
    assert_eq!(*level, log::Level::Info);
    let refusal = OverlapError::Busy {
        space: space("prod"),
        workflow: name("w"),
        max_runs: max(1),
    }
    .to_string();
    for part in ["prod", "w", "2026-12-25T03:00:00.000Z", refusal.as_str()] {
        assert!(line.contains(part), "{part:?} is not in {line:?}");
    }
}

/// L41: a creation that fails is handed on unchanged, and its place is given back.
#[tokio::test(flavor = "local")]
async fn a_start_that_fails_gives_its_place_back() {
    let (spaces, _folder) = prod_spaces();
    let limits = open_gate(8, &spaces);
    let due = due("w", 1, OnOverlap::Skip);
    let creations = Cell::new(0);
    capture();

    let failed = start(&limits, &due, Err(io::Error::other("no disk")), &creations).await;
    assert_eq!(failed.unwrap_err().to_string(), "no disk");
    assert_eq!(records(), [], "the failure is the caller's to log");
    assert_eq!(limits.kept(), (0, 0, 0, 0));

    let again = start(&limits, &due, Ok(run("w", 2)), &creations).await;
    assert_eq!(again.unwrap(), Started::Run(run("w", 2)));
    assert_eq!(creations.get(), 2);
}

/// U2 (L47, L16): a step that names a pool its space does not have logs one line at `warn`
/// for each call, for `step` and for `step_again`, with the space, the workflow, the run
/// id, the step key and the pool.
#[test]
fn a_pool_that_is_not_found_is_logged_at_warn_for_each_call() {
    let (spaces, _folder) = prod_spaces();
    let limits = open_gate(8, &spaces);
    let (of_prod, of_ghost) = (run("w", 1), {
        let mut ghost = run("v", 2);
        ghost.space = space("ghost");
        ghost
    });
    capture();

    let _first = ready(limits.step(&of_prod, &key("a"), Some(&pool("nope"))));
    let _second = ready(limits.step_again(&of_ghost, &key("b"), Some(&pool("db"))));
    let _known = ready(limits.step(&of_prod, &key("c"), Some(&pool("db"))));
    assert_eq!(limits.steps(), load(8, 3, 0));

    let all = records();
    assert_eq!(all.len(), 2, "{all:?}");
    let (prod_id, ghost_id) = (of_prod.run_id.to_string(), of_ghost.run_id.to_string());
    let expected = [
        ["prod", "w", prod_id.as_str(), "a", "nope"],
        ["ghost", "v", ghost_id.as_str(), "b", "db"],
    ];
    for ((level, line), parts) in all.iter().zip(expected) {
        assert_eq!(*level, log::Level::Warn);
        for part in parts {
            assert!(line.contains(part), "{part:?} is not in {line:?}");
        }
    }

    // A request that waits was logged when it asked, and not again at a later poll.
    let full = open_gate(0, &spaces);
    let (a, nope) = (key("a"), pool("nope"));
    capture();
    let mut request = waiting(full.step(&of_prod, &a, Some(&nope)));
    assert!(poll_once(request.as_mut()).is_pending());
    assert_eq!(records_at(log::Level::Warn).len(), 1);
}

/// U3 (L48): the opening logs one line at `info` with the number of run places taken, for
/// an opening inside `release()` and for one inside `run_again`; the line names no number
/// of step places; a second `release` logs nothing.
#[test]
fn the_opening_is_logged_once_at_info_with_the_run_places() {
    let (spaces, _folder) = prod_spaces();
    let one = wf(1);

    // Inside `release()`: two runs told their places before.
    let limits = held_gate(8, &spaces);
    let _first = ready(limits.run_again(&run("w", 1), &one));
    let _second = ready(limits.run_again(&run("v", 2), &one));
    let _attempt = ready(limits.step_again(&run("w", 1), &key("a"), None));
    capture();
    limits.release();
    let all = records();
    assert_eq!(all.len(), 1, "{all:?}");
    assert_eq!(all[0].0, log::Level::Info);
    assert!(all[0].1.contains("2 run places"), "{all:?}");
    assert!(!all[0].1.contains("step"), "{all:?}");
    limits.release();
    assert_eq!(records().len(), 1, "a second release logs nothing");

    // Inside `run_again`: the run that opens is counted, and a run request that the
    // opening serves too.
    let limits = held_gate(8, &spaces);
    limits.await_run(&run("w", 1));
    let other = run("v", 2);
    let mut request = waiting(limits.run(&other, &one));
    capture();
    limits.release();
    assert!(!limits.is_open());
    assert_eq!(records(), [], "a release that does not open logs nothing");
    let _opener = ready(limits.run_again(&run("w", 1), &one));
    assert!(limits.is_open());
    let all = records();
    assert_eq!(all.len(), 1, "{all:?}");
    assert_eq!(all[0].0, log::Level::Info);
    assert!(all[0].1.contains("2 run places"), "{all:?}");
    assert!(!all[0].1.contains("step"), "{all:?}");
    assert!(poll_once(request.as_mut()).is_ready());
    limits.release();
    assert_eq!(records().len(), 1);
}

/// U4 (L2, L49): requests that are served, requests that wait and permits that are dropped
/// log nothing, and neither do the decisions of `reserve`.
#[test]
fn serving_waiting_and_dropping_log_nothing() {
    let (spaces, _folder) = prod_spaces();
    let limits = open_gate(1, &spaces);
    let (one, a) = (wf(1), key("a"));
    let (first, second) = (run("w", 1), run("w", 2));
    let (heavy, db) = (pool("heavy"), pool("db"));
    capture();

    let run_permit = ready(limits.run(&first, &one));
    let mut run_request = waiting(limits.run(&second, &one));
    let step_permit = ready(limits.step(&first, &a, Some(&heavy)));
    let mut step_request = waiting(limits.step(&second, &a, Some(&heavy)));
    let reservation = limits.reserve(&space("prod"), &name("v"), max(1), OnOverlap::Skip);
    assert!(
        limits
            .reserve(&space("prod"), &name("v"), max(1), OnOverlap::Skip)
            .is_err()
    );
    drop(reservation);
    drop(step_permit);
    drop(run_permit);
    let Poll::Ready(served) = poll_once(step_request.as_mut()) else {
        panic!("the step request is Pending after the drop of the permit");
    };
    assert!(poll_once(run_request.as_mut()).is_ready());
    // A request that waits and is dropped, while `served` holds the one place.
    drop(waiting(limits.step(&first, &a, None)));
    drop(served);
    drop(ready(limits.step_again(&first, &a, Some(&db))));
    drop(ready(limits.run_again(&first, &one)));
    limits.pools_of(&space("prod"));

    assert_eq!(records(), []);
    assert_eq!(limits.kept(), (0, 0, 0, 0));
}

// ------------------------------------------------------------------ a waker that calls back

thread_local! {
    /// The gate that the waker of this thread calls, and how often it was woken.
    static CALLED: RefCell<Option<Rc<Limits>>> = const { RefCell::new(None) };
    static WAKES: Cell<u32> = const { Cell::new(0) };
}

/// A waker that calls the synchronous methods of the gate inside `wake`.
struct CallsBack;

impl CallsBack {
    fn call() {
        let limits = CALLED.with(|called| called.borrow().clone());
        if let Some(limits) = limits {
            limits.steps();
            limits.pools_of(&space("prod"));
            limits.is_open();
            drop(limits.reserve(&space("prod"), &name("w"), max(1), OnOverlap::Queue));
        }
        WAKES.with(|wakes| wakes.set(wakes.get() + 1));
    }
}

impl Wake for CallsBack {
    fn wake(self: Arc<Self>) {
        CallsBack::call();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        CallsBack::call();
    }
}

fn wakes() -> u32 {
    WAKES.with(Cell::get)
}

/// One poll with the waker that calls back, which must be Pending.
fn asks_calling_back<'a, T>(
    future: impl Future<Output = T> + 'a,
) -> Pin<Box<dyn Future<Output = T> + 'a>> {
    let waker = Waker::from(Arc::new(CallsBack));
    let mut future: Pin<Box<dyn Future<Output = T> + 'a>> = Box::pin(future);
    assert!(
        future
            .as_mut()
            .poll(&mut Context::from_waker(&waker))
            .is_pending()
    );
    future
}

/// U5 (L4): a waker that calls `steps()`, `pools_of`, `reserve` and `is_open()` inside
/// `wake` runs without a panic, for the wake of a step request, of a run request and of
/// the opening, inside `release()` and inside `run_again`.
#[test]
fn a_waker_may_call_the_gate() {
    let (spaces, _folder) = prod_spaces();
    let (one, a) = (wf(1), key("a"));
    let (first, second) = (run("w", 1), run("w", 2));
    let heavy = pool("heavy");

    // A step request and a run request that a dropped permit serves.
    let limits = open_gate(1, &spaces);
    CALLED.with(|called| *called.borrow_mut() = Some(Rc::clone(&limits)));
    let step_permit = ready(limits.step(&first, &a, Some(&heavy)));
    let mut step_request = asks_calling_back(limits.step(&second, &a, Some(&heavy)));
    drop(step_permit);
    assert_eq!(wakes(), 1);
    assert!(poll_once(step_request.as_mut()).is_ready());

    let run_permit = ready(limits.run(&first, &one));
    let mut run_request = asks_calling_back(limits.run(&second, &one));
    drop(run_permit);
    assert_eq!(wakes(), 2);
    assert!(poll_once(run_request.as_mut()).is_ready());
    drop((step_request, run_request));

    // The opening inside `release()` serves and wakes both.
    let limits = held_gate(1, &spaces);
    CALLED.with(|called| *called.borrow_mut() = Some(Rc::clone(&limits)));
    let step_request = asks_calling_back(limits.step(&first, &a, None));
    let run_request = asks_calling_back(limits.run(&first, &one));
    limits.release();
    assert_eq!(wakes(), 4);
    drop((step_request, run_request));

    // The opening inside `run_again` serves the run request and wakes the step request.
    let limits = held_gate(1, &spaces);
    CALLED.with(|called| *called.borrow_mut() = Some(Rc::clone(&limits)));
    limits.await_run(&run("v", 3));
    limits.release();
    let step_request = asks_calling_back(limits.step(&first, &a, None));
    let run_request = asks_calling_back(limits.run(&first, &one));
    let _opener = ready(limits.run_again(&run("v", 3), &one));
    assert!(limits.is_open());
    assert_eq!(wakes(), 6);
    drop((step_request, run_request));

    CALLED.with(|called| *called.borrow_mut() = None);
}

// ------------------------------------------------------------------ what the gate keeps

/// U7 (L51, L1): a new gate over spaces with pools has empty collections.
#[test]
fn a_new_gate_keeps_nothing() {
    let (spaces, _folder) = prod_spaces();
    let limits = held_gate(8, &spaces);
    assert_eq!(limits.kept(), (0, 0, 0, 0));
    limits.release();
    limits.pools_of(&space("prod"));
    assert_eq!(limits.kept(), (0, 0, 0, 0));
}

/// U6 (L50), with finding 14 of design review 2: after 100 workflows each had a run
/// permit, a waiting request and a reservation, and 10 pools each had a permit and a
/// waiting request, and all of them are gone, the collections of the gate are empty. The
/// notes of runs that asked `run_again` are dropped when the gate opens, and none is made
/// on an open gate.
#[test]
fn nothing_is_left_when_everything_is_gone() {
    let main: String = (0..10).fold("[pools]\n".to_owned(), |text, number| {
        format!("{text}p{number} = 1\n")
    });
    let (spaces, _folder) = spaces_of(&main, &[("prod", "")]);
    let limits = held_gate(100, &spaces);
    let (one, a) = (wf(1), key("a"));

    // Finding 14: five runs ask `run_again` before the opening, one of them awaited.
    let old: Vec<RunRef> = (0..5).map(|number| run("old", number)).collect();
    limits.await_run(&old[0]);
    let old_permits: Vec<_> = old
        .iter()
        .map(|run| ready(limits.run_again(run, &one)))
        .collect();
    assert_eq!(limits.kept().3, 5, "a note for each run that asked again");
    // A late `adopted` of a run that asked is not awaited: the release opens.
    limits.await_run(&old[1]);
    limits.release();
    assert!(limits.is_open());
    assert_eq!(limits.kept().3, 0, "the notes are dropped at the opening");
    let late = ready(limits.run_again(&run("old", 9), &one));
    assert_eq!(limits.kept().3, 0, "no note is made on an open gate");
    drop((old_permits, late));
    assert_eq!(limits.kept(), (0, 0, 0, 0));

    let names: Vec<String> = (0..100).map(|number| format!("w{number}")).collect();
    let runs: Vec<(RunRef, RunRef)> = names.iter().map(|w| (run(w, 1), run(w, 2))).collect();
    let pools: Vec<PoolName> = (0..10).map(|number| pool(&format!("p{number}"))).collect();

    let mut run_permits = Vec::new();
    let mut run_requests = Vec::new();
    let mut reservations = Vec::new();
    for (first, second) in &runs {
        run_permits.push(ready(limits.run(first, &one)));
        run_requests.push(waiting(limits.run(second, &one)));
        let reservation = limits.reserve(&first.space, &first.workflow, max(3), OnOverlap::Skip);
        reservations.push(reservation.unwrap());
    }
    let mut step_permits = Vec::new();
    let mut step_requests = Vec::new();
    for pool in &pools {
        step_permits.push(ready(limits.step(&runs[0].0, &a, Some(pool))));
        step_requests.push(waiting(limits.step(&runs[0].1, &a, Some(pool))));
    }
    assert_eq!(limits.kept(), (100, 10, 10, 0));
    assert_eq!(limits.steps(), load(100, 10, 10));

    // The permits first: every waiting request is served, and is dropped without a poll.
    drop(run_permits);
    drop(step_permits);
    assert_eq!(limits.steps(), load(100, 10, 0));
    drop(run_requests);
    drop(step_requests);
    drop(reservations);
    assert_eq!(limits.kept(), (0, 0, 0, 0));
    assert_eq!(limits.steps(), load(100, 0, 0));
}

// ------------------------------------------------------------------ clauses without a case

/// Finding 15 of design review 2, first clause (L53): a `run_again` after the opening
/// serves no step request, also when a place is free.
#[test]
fn a_run_again_after_the_opening_serves_no_step_request() {
    let (spaces, _folder) = prod_spaces();
    let limits = held_gate(2, &spaces);
    let (one, a) = (wf(1), key("a"));
    limits.await_run(&run("w", 1));
    limits.release();
    let other = run("v", 2);
    let mut request = waiting(limits.step(&other, &a, None));

    let _opener = ready(limits.run_again(&run("w", 1), &one));
    assert!(limits.is_open());
    assert_eq!(limits.steps(), load(2, 0, 1));
    let _unnamed = ready(limits.run_again(&run("u", 3), &one));
    assert_eq!(limits.steps(), load(2, 0, 1), "after a further run_again");

    let Poll::Ready(_permit) = poll_once(request.as_mut()) else {
        panic!("the request is Pending in the poll that makes the pass");
    };
    assert_eq!(limits.steps(), load(2, 1, 0));
}

/// Finding 15 of design review 2, second clause (L27, L38): an `adopted` of a `queued` run
/// that comes after the run has asked `Gate::run` counts beside its permit, until the look
/// of `reserve` finds the run task ended.
#[test]
fn a_late_adopted_of_a_queued_run_counts_until_its_run_task_has_ended() {
    let (spaces, _folder) = prod_spaces();
    let limits = open_gate(8, &spaces);
    let two = wf(2);
    let queued = run("w", 1);
    let ended = Rc::new(Cell::new(false));
    let reserve = || limits.reserve(&space("prod"), &name("w"), max(2), OnOverlap::Skip);

    let permit = ready(limits.run(&queued, &two));
    assert!(reserve().is_ok(), "one run holds, one place is free");
    limits.expect_run(&queued, ended_when(&ended));
    assert!(reserve().is_err(), "the run counts twice");
    assert!(
        reserve().is_err(),
        "the look removes nothing while the run task lives"
    );

    ended.set(true);
    assert!(reserve().is_ok(), "the look found the run task ended");
    drop(permit);
    assert_eq!(limits.kept(), (0, 0, 0, 0));
}

/// L36, L37: a bound reservation is removed when its run asks `Gate::run`, and when its run
/// task has ended without asking; until then it counts as one waiting run.
#[test]
fn a_bound_reservation_ends_by_what_its_run_does() {
    let (spaces, _folder) = prod_spaces();
    let limits = open_gate(8, &spaces);
    let one = wf(1);
    let reserve = || limits.reserve(&space("prod"), &name("w"), max(1), OnOverlap::Skip);

    // The run asks: the request takes the place of the reservation.
    let asks = run("w", 1);
    let never = Rc::new(Cell::new(false));
    reserve()
        .unwrap()
        .bind_ended(asks.run_id.clone(), ended_when(&never));
    assert!(reserve().is_err());
    let permit = ready(limits.run(&asks, &one));
    assert!(reserve().is_err(), "the run holds the place now");
    drop(permit);
    assert_eq!(limits.kept(), (0, 0, 0, 0));

    // The run task ends without asking.
    let ended = Rc::new(Cell::new(false));
    reserve()
        .unwrap()
        .bind_ended(run("w", 2).run_id, ended_when(&ended));
    assert!(reserve().is_err());
    ended.set(true);
    let next = reserve();
    assert!(next.is_ok());
    drop(next);
    assert_eq!(limits.kept(), (0, 0, 0, 0));
}

/// Finding 16 of design review 2 (L23, L24, L6): `run_again` and `step_again` complete at
/// their first poll, and so does a `Gate::step` with a free place, also when the task that
/// asks has used up its cooperative budget.
#[tokio::test(flavor = "local")]
async fn the_gate_answers_at_the_first_poll_of_a_task_without_budget() {
    let (spaces, _folder) = prod_spaces();
    let limits = held_gate(1, &spaces);
    let task = tokio::task::spawn_local(async move {
        let mut turns = 0;
        while tokio::task::coop::has_budget_remaining() {
            tokio::task::coop::consume_budget().await;
            turns += 1;
        }
        let (one, a, b) = (wf(1), key("a"), key("b"));
        let found = run("w", 1);
        limits.await_run(&found);
        limits.release();
        let run_permit = ready(limits.run_again(&found, &one));
        let first = ready(limits.step_again(&found, &a, Some(&pool("heavy"))));
        let second = ready(limits.step_again(&found, &b, Some(&pool("heavy"))));
        assert!(limits.is_open());
        assert_eq!(limits.steps(), load(1, 2, 0));
        drop((first, second));
        let third = ready(limits.step(&found, &a, Some(&pool("heavy"))));
        drop((third, run_permit));
        assert!(!tokio::task::coop::has_budget_remaining());
        turns
    });
    assert!(task.await.unwrap() > 0, "the loop ran at least once");
}
