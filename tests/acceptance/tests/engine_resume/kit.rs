//! What the frozen support file of task 200 and the frozen kits of the tasks 203 and 204 lack
//! for the cases of this task (specification, TC4): `resume` under the watchdog, the actor
//! `bob` and the request `RSM(s)`, the state `BACK`, a later run, the workflow `FAIL2`, the
//! launcher of case 11, and the words of `tasks/208-engine-resume/test-cases.md`, "The fixture
//! of `engine_resume`".
//!
//! Everything here is built from the public items of those files and of `pero_engine`. The
//! fixture of every case is the `Rig` of the frozen kit of task 204 (TC3).

use std::cell::Cell;
use std::fs;
use std::rc::Rc;

use pero_acceptance::within;
use pero_contracts::api::RunRef;
use pero_contracts::state::{
    Actor, FailureReason, ProcessRef, RunContext, RunRequest, RunRequestKind, RunState, RunStatus,
    StepState, StepStatus,
};
use pero_contracts::{Duration, RunId, SharedClock};
use pero_engine::{
    DETAIL_NO_RESULT, Engine, Gate, ResultChecker, ResumeError, StartedRun, StepLaunch,
    StepLauncher,
};
use pero_state::{HistoryStore, NewRun, RunQuery, RunScope, RunStore};
use pero_wrapper::{ProcessRefError, StartError, StopError, StopRequest};

use crate::adopt_kit::{lost_attempt, with_process};
use crate::cancel_kit::{
    Cancelling, Launcher, Provider, Rig, Started, Wait, assert_ended, ended, start_run,
};
use crate::support::{
    Event, Fixture, RecStore, at, context, demo, rid_ref, run_state, text, w, waiting, workflow_of,
};

// ------------------------------------------------------------------ the workflow text

/// `FAIL2` of the test cases: one step, two entries of `on_failure` and one of `always`.
pub const FAIL2: &str = "steps:\n  - {id: a, run: echo a}\non_failure:\n  - {run: echo f0}\n  - {run: echo f1}\nalways:\n  - {run: echo e0}\n";

// ------------------------------------------------------------------ who resumes

/// `bob`: who resumes the run of every case. The run was started by `alice`.
pub fn bob() -> Actor {
    Actor::User {
        name: "bob".to_owned(),
    }
}

/// `RSM(s)`: the resume request of `bob` at T0 + `secs` s.
pub fn rsm(secs: u64) -> RunRequest {
    RunRequest {
        kind: RunRequestKind::Resume,
        by: bob(),
        at: at(secs),
    }
}

/// This run state with these requests.
pub fn with_requests(state: RunState, requests: &[RunRequest]) -> RunState {
    RunState {
        requests: requests.to_vec(),
        ..state
    }
}

// ------------------------------------------------------------------ the call

/// `resume` of this run by `bob` under `within`. The clock is not moved.
pub async fn resume_of<L, G, H, C>(
    engine: &Engine<RecStore, Provider, L, G, H, C>,
    run: &RunRef,
) -> Result<StartedRun, ResumeError>
where
    L: StepLauncher + 'static,
    G: Gate + 'static,
    H: HistoryStore + 'static,
    C: ResultChecker + 'static,
{
    within("the answer of resume", engine.resume(run, bob())).await
}

/// "`resume` at T0 + s s": sets the clock and calls `resume` of the run `RID` by `bob` under
/// `within`.
pub async fn resume_at<L, G, H, C>(
    rig: &Rig,
    engine: &Engine<RecStore, Provider, L, G, H, C>,
    secs: u64,
) -> Result<StartedRun, ResumeError>
where
    L: StepLauncher + 'static,
    G: Gate + 'static,
    H: HistoryStore + 'static,
    C: ResultChecker + 'static,
{
    rig.fx.clock.set(at(secs));
    resume_of(engine, &rid_ref()).await
}

/// The run of an answer that the case expects to be `Ok(run)`.
pub fn resumed(answer: Result<StartedRun, ResumeError>) -> StartedRun {
    match answer {
        Ok(run) => run,
        Err(error) => panic!("resume did not answer Ok: {error:?}"),
    }
}

/// The error of an answer that the case expects to be `Err`.
pub fn refusal(answer: Result<StartedRun, ResumeError>) -> ResumeError {
    match answer {
        Ok(run) => panic!("resume answered Ok for the run {}", run.run_ref().run_id),
        Err(error) => error,
    }
}

// ------------------------------------------------------------------ the lists from a moment on

/// A moment of a case: how many events the list of the fixture and how many records the list
/// of the rig held then.
#[derive(Debug, Clone, Copy)]
pub struct Mark {
    events: usize,
    records: usize,
}

/// The moment of this call.
pub fn mark(rig: &Rig) -> Mark {
    Mark {
        events: rig.fx.names().len(),
        records: rig.records().len(),
    }
}

/// The names of the events that the list of the fixture got after this moment: "the events
/// of the resume" when the moment was taken before the call.
pub fn events_since(rig: &Rig, moment: Mark) -> Vec<String> {
    rig.fx.names().split_off(moment.events)
}

/// The merged list of the rig after this moment. Every event and every record of before the
/// moment stands before every later one in that list, so the earlier ones are its first
/// entries.
pub fn merged_since(rig: &Rig, moment: Mark) -> Vec<String> {
    rig.merged().split_off(moment.events + moment.records)
}

/// The events that the list of the fixture got after this moment, with their documents.
pub fn documents_since(rig: &Rig, moment: Mark) -> Vec<Event> {
    rig.fx.events().split_off(moment.events)
}

/// The state of the `index`-th event of a list, which the case expects to be a write of a
/// step state that the store did not refuse.
pub fn step_write(events: &[Event], index: usize) -> StepState {
    match events.get(index) {
        Some(Event::Step { state, failed, .. }) if !failed => (**state).clone(),
        other => panic!("the event {index} is no write of a step state: {other:?}"),
    }
}

/// The state of the `index`-th event of a list, which the case expects to be a write of the
/// run state that the store did not refuse.
pub fn run_write(events: &[Event], index: usize) -> RunState {
    match events.get(index) {
        Some(Event::Run { state, failed }) if !failed => state.clone(),
        other => panic!("the event {index} is no write of the run state: {other:?}"),
    }
}

/// The events of `names` that belong to `k`: its writes, its launches, and what the gate
/// records under its name.
pub fn events_of(names: &[String], k: &str) -> Vec<String> {
    let own = [
        format!("ask {k}"),
        format!("start {k}"),
        format!("drop {k}"),
        format!("drop ask {k}"),
    ];
    let write = format!("{k} ");
    names
        .iter()
        .filter(|name| own.contains(name) || name.starts_with(&write))
        .cloned()
        .collect()
}

// ------------------------------------------------------------------ states of a step

/// Fails unless the state is `LOST(k)` of a loss at T0 + `secs` s: the status `lost` and one
/// attempt with the number 1, `ended_at` T0 + `secs` s, the reason `lost`, the detail
/// `DETAIL_NO_RESULT` and this process.
pub fn assert_lost(state: &StepState, secs: u64, process: Option<&ProcessRef>) {
    assert_eq!(state.status, StepStatus::Lost, "{state:?}");
    assert_eq!(state.retry_at, None, "{state:?}");
    let [attempt] = state.attempts.as_slice() else {
        panic!("{} has not one attempt: {state:?}", state.step);
    };
    assert_eq!(attempt.number, 1, "{state:?}");
    assert_eq!(attempt.ended_at, Some(at(secs)), "{state:?}");
    assert_eq!(attempt.reason, Some(FailureReason::Lost), "{state:?}");
    assert_eq!(attempt.detail.as_deref(), Some(DETAIL_NO_RESULT));
    assert_eq!(attempt.process.as_ref(), process, "{state:?}");
}

/// The document that WR1 writes for this lost state: the status `waiting_for_retry`,
/// `retry_at` equal to the `ended_at` of its last attempt, and everything else unchanged.
pub fn written_back(lost: &StepState) -> StepState {
    let Some(last) = lost.attempts.last() else {
        panic!("{} has no attempt: {lost:?}", lost.step);
    };
    let Some(ended_at) = last.ended_at else {
        panic!("the last attempt of {} has not ended: {lost:?}", lost.step);
    };
    StepState {
        status: StepStatus::WaitingForRetry,
        retry_at: Some(ended_at),
        ..lost.clone()
    }
}

/// `BACK(k, s, P)`: the status `waiting_for_retry`, `retry_at` T0 + `secs` s, and the one
/// attempt of `k: lost(s, P)`.
pub fn back(rig: &Rig, k: &str, secs: u64, process: &ProcessRef) -> StepState {
    let attempt = with_process(lost_attempt(1, 0, secs), process);
    StepState {
        retry_at: Some(at(secs)),
        ..rig.state(k, StepStatus::WaitingForRetry, vec![attempt])
    }
}

// ------------------------------------------------------------------ a run that rests

/// "W rests after the loss of `k` at T0 + s s", on a rig with W accepted and with the engine
/// of the case: the run is started; `k` is launched; the wait of `k` ends with the exit
/// status 0 and no result at T0 + `secs` s; every entry that the attention close starts,
/// which the case names in `entries`, is launched and ends with code 0, the first at
/// T0 + (`secs` + 1) s and each next one a second later; `end()` answers
/// `Ok(NeedsAttention)`; then 32 turns. The answer is the stored state of `k`, which is
/// `LOST(k)` with the process `Q`.
pub async fn rests_after_loss<G, H, C>(
    rig: &Rig,
    engine: &Cancelling<G, H, C>,
    k: &str,
    secs: u64,
    entries: &[&str],
) -> StepState
where
    G: Gate + 'static,
    H: HistoryStore + 'static,
    C: ResultChecker + 'static,
{
    let run = start_run(engine).await;
    rig.launched(k).await;
    rig.ends_without(k, secs, Wait::Exit0);
    let mut moment = secs;
    for entry in entries {
        moment += 1;
        rig.launched(entry).await;
        rig.ends(entry, moment, 0);
    }
    assert_ended(ended(run).await, RunStatus::NeedsAttention);
    rig.fx.settle().await;
    let lost = rig.stored(k).await;
    assert_lost(&lost, secs, Some(&crate::adopt_kit::q()));
    lost
}

// ------------------------------------------------------------------ launches

/// "`k` is launched again", where the launch is the `times`-th of `k` in the case: awaits
/// the `times`-th `start k` and then the wait of the attempt that it started.
pub async fn launched_again(rig: &Rig, k: &str, times: usize) {
    rig.fx.seen_times(&format!("start {k}"), times).await;
    rig.launched(k).await;
}

/// The launch of `k` in the run `RID` that the launcher got last.
pub fn last_launch(rig: &Rig, k: &str) -> StepLaunch {
    match rig.launches(k).pop() {
        Some(launch) => launch,
        None => panic!("the launcher was not called for {k}: {:?}", rig.fx.names()),
    }
}

/// The value of `PERO_RUN_STATUS` that the last launch of `k` was given.
pub fn told_last(rig: &Rig, k: &str) -> Option<String> {
    last_launch(rig, k).env.get("PERO_RUN_STATUS").cloned()
}

// ------------------------------------------------------------------ the end of the run

/// "`run.end()` answers `Ok(S)`", and then 32 turns: for a case that names the answer of
/// `end()` and not "the run ends S", and before a comparison of a whole list of events.
pub async fn end_answers(rig: &Rig, run: StartedRun, status: RunStatus) {
    assert_ended(ended(run).await, status);
    rig.fx.settle().await;
}

/// "The run ends S at T0 + s s", for the `StartedRun` that `resume` answered: `end()` answers
/// `Ok(S)`; then 32 turns; the last write of the list is `run S`, and what follows it is
/// `drop run` when the case has the recording gate and nothing otherwise; the stored run
/// state has the status S, `ended_at` T0 + `secs` s (or any, when the case gives no time)
/// and the requests that the case names, when it names them; `active_runs` is empty; no
/// sleep of the clock is pending.
pub async fn run_ends(
    rig: &Rig,
    run: StartedRun,
    status: RunStatus,
    secs: Option<u64>,
    requests: Option<&[RunRequest]>,
) {
    run_ends_beside(rig, run, status, secs, requests, &[]).await;
}

/// The same for a case that made later runs which are not finished: `active_runs` holds
/// those runs and no other.
pub async fn run_ends_beside(
    rig: &Rig,
    run: StartedRun,
    status: RunStatus,
    secs: Option<u64>,
    requests: Option<&[RunRequest]>,
    others: &[RunRef],
) {
    end_answers(rig, run, status).await;

    let names = rig.fx.names();
    let last_write = format!("run {status}");
    assert_eq!(rig.last_write(), Some(last_write.clone()), "{names:?}");
    let Some(index) = names.iter().rposition(|name| *name == last_write) else {
        panic!("no {last_write:?} in {names:?}");
    };
    let gated = names.iter().any(|name| name == "ask run");
    let after: Vec<&str> = names[index + 1..].iter().map(String::as_str).collect();
    if gated {
        assert_eq!(after, vec!["drop run"], "{names:?}");
    } else {
        assert_eq!(after, Vec::<&str>::new(), "{names:?}");
    }

    let stored = rig.fx.stored_run(&rid_ref()).await;
    assert_eq!(stored.status, status, "{stored:?}");
    match secs {
        Some(secs) => assert_eq!(stored.ended_at, Some(at(secs)), "{stored:?}"),
        None => assert!(stored.ended_at.is_some(), "{stored:?}"),
    }
    if let Some(requests) = requests {
        assert_eq!(stored.requests, requests, "{stored:?}");
    }

    let mut active = rig.fx.active().await;
    active.sort_by(|one, other| one.run_id.cmp(&other.run_id));
    let mut expected = others.to_vec();
    expected.sort_by(|one, other| one.run_id.cmp(&other.run_id));
    assert_eq!(active, expected);
    assert_eq!(rig.fx.clock.pending_sleeps(), 0);
}

// ------------------------------------------------------------------ later runs

/// The address of the run of `demo/w` whose id is that of T0 + `secs` s with the entropy 7.
pub fn later_ref(secs: u64) -> RunRef {
    RunRef {
        space: demo(),
        workflow: w(),
        run_id: RunId::new(at(secs), 7),
    }
}

/// "A later run `N(s, X)`": a run of `demo/w` whose id is that of T0 + `secs` s with the
/// entropy 7, created through the `FileStore` of the fixture with the documents of a run of
/// `HEAD` + `body`, and then written once with the status `X`, with `ended_at` one second
/// after its start when `X` is `success`, `failed` or `cancelled`. No event of the fixture
/// records it. It is the counterpart of `Kit::earlier` of the frozen kit of task 203.
pub async fn later(rig: &Rig, body: &str, secs: u64, status: RunStatus) -> RunRef {
    let started_at = at(secs);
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
    assert_eq!(run, later_ref(secs));
    let files = &rig.fx.files;
    if let Err(error) = within("the creation of a later run", files.create_run(&new)).await {
        panic!("the store refuses the later run {run_id}: {error:?}");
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
    if let Err(error) = within("the write of a later run", write).await {
        panic!("the store refuses the state {status} of the later run {run_id}: {error:?}");
    }
    run
}

/// `LOOK(after)`: the query of the look ahead.
pub fn look(after: Option<RunRef>) -> RunQuery {
    RunQuery {
        scope: RunScope::Workflow {
            space: demo(),
            workflow: w(),
        },
        active_only: false,
        after,
        limit: 1,
    }
}

// ------------------------------------------------------------------ the launcher of case 11

/// "The asking launcher" of case 11 (TC4): it stands around the launcher of the rig and
/// passes every call on, but for `is_alive` of the process that the case names: for that it
/// counts the question and answers the error that `pero_wrapper::wrapper_is_alive` gives for
/// the process id 0.
pub struct AskingLauncher {
    inner: Rc<Launcher>,
    about: ProcessRef,
    asked: Cell<usize>,
}

impl AskingLauncher {
    /// How often `is_alive` was called with the process that the case names.
    pub fn asked(&self) -> usize {
        self.asked.get()
    }
}

impl StepLauncher for AskingLauncher {
    type Started = Started;

    async fn start(&self, launch: StepLaunch) -> Result<Started, StartError> {
        self.inner.start(launch).await
    }

    fn is_alive(&self, process: &ProcessRef) -> Result<bool, ProcessRefError> {
        if *process != self.about {
            return self.inner.is_alive(process);
        }
        self.asked.set(self.asked.get() + 1);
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

    fn request_stop(&self, process: &ProcessRef) -> Result<StopRequest, StopError> {
        self.inner.request_stop(process)
    }
}

/// The engine of case 11.
pub type Asking = Engine<RecStore, Provider, AskingLauncher>;

/// The asking launcher for this process, and the engine of case 11: `Engine::new` with the
/// store, the spaces and the provider of the rig, that launcher, the clock of the fixture
/// and `Fixture::settings()`.
pub fn asking_engine(rig: &Rig, about: &ProcessRef) -> (Rc<AskingLauncher>, Asking) {
    let launcher = Rc::new(AskingLauncher {
        inner: Rc::clone(&rig.launcher),
        about: about.clone(),
        asked: Cell::new(0),
    });
    let clock: SharedClock = rig.fx.clock.clone();
    let engine = Engine::new(
        Rc::clone(&rig.fx.store),
        Rc::clone(&rig.fx.spaces),
        Rc::clone(&rig.provider),
        Rc::clone(&launcher),
        clock,
        Fixture::settings(),
    );
    (launcher, engine)
}

// ------------------------------------------------------------------ files

/// The bytes of a file, which must be there.
pub fn read_file(path: &str) -> Vec<u8> {
    match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) => panic!("cannot read the file {path}: {error}"),
    }
}

/// `OUT(R, x)`: the output folder of the step `x` of this run, as the store gives it.
pub fn out(rig: &Rig, run: &RunRef, x: &str) -> String {
    rig.fx
        .store
        .step_files(run, &crate::support::key(x))
        .output_dir
}

/// The text of the symbolic link at `place`, read with `std::fs::read_link`.
pub fn link_text(place: &str) -> String {
    match fs::read_link(place) {
        Ok(target) => match target.to_str() {
            Some(text) => text.to_owned(),
            None => panic!("the link {place} has a text that is not UTF-8"),
        },
        Err(error) => panic!("no symbolic link at {place}: {error}"),
    }
}
