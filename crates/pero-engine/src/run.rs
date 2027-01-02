//! The run task: the life of one run from its admission to the moment the engine stops
//! driving it.
//!
//! One task drives one run. It holds the workflow, the context and the states of the run,
//! and they are freed when it ends. Start sequences never overlap: the task does one thing
//! at a time, and waits only for the gate, for the ends of attempts and for the moments at
//! which a retry is due, all at once. A step that waits for its retry holds one sleep of
//! the clock, and no permit, no task and no thread.
//!
//! A run task begins with the take-up: it brings the task to the state that a run task of
//! an earlier daemon would have had, from the documents of the run alone. For a run that
//! was just created the take-up finds nothing but the steps that are ready. For an adopted
//! run it writes the marks that a daemon did not get to write, watches the attempts that
//! were left open (the module `watch` of the crate), and takes up the waits for a retry.
//!
//! When nothing of the steps runs or waits any more, the task closes the run (the module
//! `close`): the hooks and the notification, one command after the other, in place.
//!
//! The run state of a run is not the task's own: it is the one value that the task shares
//! with `Engine::cancel` (`held::Shared`), and every write of it is made under the lock of
//! that value. A cancel request is recorded there by `cancel`, and only the run task acts
//! on it, at its next turn: it looks at the request at its start, whenever it waits, after
//! every start sequence and every end sequence, once inside a start sequence, and a last
//! time before the run rests or is finished. The first look that finds the request makes
//! the cancel turn: the stops, through the wrappers, and the marks. From then on nothing
//! new starts; the attempts that run are ended and recorded, what was lost is settled, the
//! `always` hooks run, and the last write is `cancelled`.

mod close;
#[cfg(test)]
mod tests;

use std::any::Any;
use std::future::Future;
use std::process::ExitStatus;
use std::rc::Rc;

use pero_config::SecretProvider;
use pero_contracts::api::RunRef;
use pero_contracts::state::{
    Attempt, CommandList, Exit, FailureReason, Invocation, NotRunReason, ProcessRef, RunContext,
    RunRequestKind, RunState, RunStatus, StepKey, StepResult, StepState, StepStatus,
};
use pero_contracts::workflow::{DEFAULT_GRACE, Hook, PoolName, SecretName, Workflow};
use pero_contracts::{Duration, RunId, StepId, Timestamp};
use pero_state::{HistoryStore, ReadStateError, RunStore, WorkflowStore};
use pero_wrapper::{StopError, StopRequest, WaitError};

use crate::attempt::{
    check_reused_output, ensure_output_dir, link_reused_output, open, record_check_failure,
    record_lost, record_result, record_start_failure,
};
use crate::check::cut;
use crate::checker::{
    Asked, CHECK_TIME_LIMIT, CheckRequest, CheckVerdict, DETAIL_CHECK_NOT_MADE,
    DETAIL_CHECK_TIMED_OUT, NotAsked, ResultChecker, ask,
};
use crate::engine::Engine;
use crate::environment::{close_environment, error_line, is_reserved, step_environment};
use crate::error::{
    DETAIL_BAD_RESULT, DETAIL_NO_RESULT, DETAIL_STOPPED_EARLY, RunError, StepStartError,
};
use crate::gate::Gate;
use crate::held::{Hold, Shared};
use crate::launch::{StartedAttempt, StepLaunch, StepLauncher, StopFn};
use crate::notify::{NotifyEvent, notify_commands};
use crate::pending::Pending;
use crate::retry::retry_at;
use crate::watch::{Watch, WatchEnd, restart_after_loss, waits_until_lost};

/// What a run task starts with: the documents that `create_run` was given, or those that
/// `adopt` read.
pub(crate) struct Plan {
    pub(crate) run: RunRef,
    /// The workflow of the run. Its steps are in the order of `steps`.
    pub(crate) workflow: Workflow,
    pub(crate) context: RunContext,
    pub(crate) state: RunState,
    /// The state of every step, in the order of the workflow file.
    pub(crate) steps: Vec<StepState>,
    /// The states of the entries that the run has, in the order of their keys. A run that
    /// was just created has none.
    pub(crate) entries: Vec<StepState>,
}

/// A command of the run by its place in the run task: a step by its place in the file, an
/// entry by its place in the list of the entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Target {
    Step(usize),
    Entry(usize),
}

/// What the run task waited for and got.
enum Arrival<Permit> {
    /// The gate admitted an attempt of the step at this place of the file.
    Permit { index: usize, permit: Permit },
    /// The wrapper of an attempt has ended, or the wait for it failed.
    End {
        index: usize,
        number: u32,
        waited: Result<ExitStatus, WaitError>,
        permit: Permit,
    },
    /// The retry of the step at this place of the file is due: its wait has completed.
    Due { index: usize },
    /// The watch of an attempt that an earlier daemon left open has ended.
    Watched {
        target: Target,
        number: u32,
        end: WatchEnd,
        permit: Permit,
    },
    /// A command that was recorded as lost is settled: its wrapper writes nothing more.
    Settled { key: StepKey, end: WatchEnd },
}

/// How the run task came to hold a lost attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Loss {
    /// It found the loss in the documents of the run.
    Found,
    /// It recorded the loss after a wait for the wrapper that answered `Ok`.
    AfterWait,
    /// It recorded the loss after a wait for the wrapper that answered an error.
    AfterFailedWait,
    /// It recorded the loss at the end of a watch.
    AfterWatch,
    /// The launcher answered `Ok(false)` to `is_alive` for the attempt.
    Gone,
}

/// Whether a command with such a lost attempt must be settled before a cancelled run is
/// finished: the run task does not know that the wrapper of the attempt has ended.
pub(crate) fn must_be_settled(loss: Loss) -> bool {
    match loss {
        Loss::Found | Loss::AfterFailedWait => true,
        Loss::AfterWait | Loss::AfterWatch | Loss::Gone => false,
    }
}

/// Whether an attempt that left no result was stopped before its wrapper started the
/// command: this run task started the attempt and called its stop handle, the wait for the
/// wrapper answered that the termination signal ended it, and the one read of the result
/// found no file. Only a parent of a wrapper sees how it ended, so this is never the
/// answer for a watched attempt, which has no wait.
pub(crate) fn stopped_early(
    stop_called: bool,
    waited: Option<&Result<ExitStatus, WaitError>>,
    read: &Result<Option<StepResult>, ReadStateError>,
) -> bool {
    use std::os::unix::process::ExitStatusExt;
    stop_called
        && matches!(waited, Some(Ok(status)) if status.signal() == Some(TERMINATION_SIGNAL))
        && matches!(read, Ok(None))
}

/// The number of the termination signal, which the wrapper gets when it is asked to stop.
const TERMINATION_SIGNAL: i32 = 15;

/// Awaits `future` unless the run has a cancel request. `None`: the request was recorded
/// before the future completed, and the future is dropped. A future that is ready is taken
/// before the request is looked at again.
pub(super) async fn unless_requested<T>(
    shared: &Shared,
    future: impl Future<Output = T>,
) -> Option<T> {
    tokio::pin!(future);
    loop {
        if shared.requested() {
            return None;
        }
        tokio::select! {
            biased;
            output = &mut future => return Some(output),
            () = shared.woken() => {}
        }
    }
}

/// How the run task learnt that an attempt of a step has ended.
enum Ended {
    /// The wait for the wrapper that this run task started has answered.
    Waited(Result<ExitStatus, WaitError>),
    /// The watch of an attempt that an earlier daemon started has ended.
    Watched(WatchEnd),
}

/// Whether a step with this status meets the need of a step that names it.
fn meets_a_need(status: StepStatus) -> bool {
    matches!(status, StepStatus::Success | StepStatus::Reused)
}

/// The steps that a take-up marks as not run, in the order in which they are written, each
/// with the failed step that it names: for every failed step in the order of the file, the
/// steps that need it, directly or through other steps, and still wait without an attempt,
/// in the order of the file. A step is named once, with the first failed step.
fn unmarked_after_failures(graph: &Graph, steps: &[StepState]) -> Vec<(usize, StepId)> {
    let mut marks: Vec<(usize, StepId)> = Vec::new();
    for (index, state) in steps.iter().enumerate() {
        if state.status != StepStatus::Failed {
            continue;
        }
        let Some(failed) = state.step.as_step() else {
            continue;
        };
        for dependent in graph.all_dependents(index) {
            let waits = steps.get(dependent).is_some_and(|state| {
                state.status == StepStatus::Waiting && state.attempts.is_empty()
            });
            if waits && !marks.iter().any(|(marked, _)| *marked == dependent) {
                marks.push((dependent, failed.clone()));
            }
        }
    }
    marks
}

/// The last attempt of a state when it is open: it has no end.
fn open_attempt(state: &StepState) -> Option<&Attempt> {
    state
        .attempts
        .last()
        .filter(|attempt| attempt.ended_at.is_none())
}

/// Whether an entry is due in a close: it has no state, or its state has no attempt. An
/// entry of `on_failure` is also due while its state has at most `resumes` attempts, the
/// number of the resume requests with which the run task began: the failure hook runs once
/// more for every resume. An open attempt counts. An entry of every other list is never
/// started again once it has an attempt.
fn entry_is_due(entries: &[StepState], key: &StepKey, resumes: usize) -> bool {
    let again = match key {
        StepKey::Entry {
            list: CommandList::OnFailure,
            ..
        } => resumes,
        _ => 0,
    };
    entries
        .iter()
        .find(|state| state.step == *key)
        .is_none_or(|state| state.attempts.len() <= again)
}

/// The number of the resume requests of a run state. A cancel request does not count.
fn resume_requests(state: &RunState) -> usize {
    state
        .requests
        .iter()
        .filter(|request| request.kind == RunRequestKind::Resume)
        .count()
}

/// Whether the event of this notification list has fired for the run: an entry of the
/// list has a state.
fn list_has_fired(entries: &[StepState], list: CommandList) -> bool {
    entries
        .iter()
        .any(|state| matches!(&state.step, StepKey::Entry { list: named, .. } if *named == list))
}

/// Who needs whom, by the place of a step in the file.
struct Graph {
    /// For every step, the steps that name it in their `needs`, in the order of the file.
    dependents: Vec<Vec<usize>>,
    /// For every step, how many of the steps it needs are not met yet. A step that needs a
    /// step the workflow does not have never comes to 0.
    unmet: Vec<usize>,
}

impl Graph {
    /// The needs are counted from the states that the run task starts with: a step that
    /// has succeeded or is reused is a need that is met.
    fn new(workflow: &Workflow, steps: &[StepState]) -> Graph {
        let place = |id: &StepId| workflow.steps.iter().position(|step| step.id == *id);
        let mut dependents = vec![Vec::new(); workflow.steps.len()];
        let mut unmet = vec![0; workflow.steps.len()];
        for (index, step) in workflow.steps.iter().enumerate() {
            let mut seen: Vec<&StepId> = Vec::new();
            for needed in &step.needs {
                if seen.contains(&needed) {
                    continue;
                }
                seen.push(needed);
                let needed = place(needed);
                let met = needed
                    .and_then(|needed| steps.get(needed))
                    .is_some_and(|state| meets_a_need(state.status));
                if !met && let Some(count) = unmet.get_mut(index) {
                    *count += 1;
                }
                if let Some(list) = needed.and_then(|needed| dependents.get_mut(needed)) {
                    list.push(index);
                }
            }
        }
        Graph { dependents, unmet }
    }

    /// The steps that need the step at `index`, directly or through other steps, in the
    /// order of the file. No recursion: a long chain does not use the stack.
    fn all_dependents(&self, index: usize) -> Vec<usize> {
        let mut reached = vec![false; self.dependents.len()];
        let mut todo = vec![index];
        while let Some(next) = todo.pop() {
            for dependent in self.dependents.get(next).into_iter().flatten() {
                if let Some(flag) = reached.get_mut(*dependent)
                    && !*flag
                {
                    *flag = true;
                    todo.push(*dependent);
                }
            }
        }
        reached
            .iter()
            .enumerate()
            .filter_map(|(place, reached)| reached.then_some(place))
            .collect()
    }
}

/// One command as the start sequence takes it: a step, or an entry of a close.
struct Command<'a> {
    key: &'a StepKey,
    /// The text for `sh -c`.
    run: &'a str,
    workdir: Option<&'a str>,
    secrets: &'a [SecretName],
    /// The steps that a step names in its `needs`. Empty for an entry of a close.
    needs: &'a [StepId],
    /// `None`: the command does not start.
    timeout: Option<Duration>,
    grace: Duration,
    /// What an entry of a close is told about its run. `None` for a step.
    told: Option<&'a Told>,
}

/// What the entries of one close are told about their run.
struct Told {
    /// The list of the entry.
    list: CommandList,
    /// The verdict of the run, or `needs_attention`.
    status: RunStatus,
    failed_step: Option<StepId>,
}

struct Driver<S, P, L, G: Gate, H, C> {
    engine: Engine<S, P, L, G, H, C>,
    run: RunRef,
    workflow: Workflow,
    context: Rc<RunContext>,
    /// The run state, its order of writes and the request, shared with `Engine::cancel`.
    shared: Rc<Shared>,
    /// The place of the run in the list of the engine, until the run leaves it or rests.
    hold: Option<Hold>,
    /// The run permit, from the admission of the run until the run task ends or the run
    /// rests. A run that was cancelled as a queued run never has one.
    run_permit: Option<G::RunPermit>,
    /// The status that the run state had when this task began, and after every write of
    /// the run state that this task made: what the task decides by. It is never written.
    status: RunStatus,
    steps: Vec<StepState>,
    /// The states of the entries of the run: those that the run had when it was adopted,
    /// in the order of their keys, and after them those that this run task has started,
    /// in the order of their first start.
    entries: Vec<StepState>,
    graph: Graph,
    pending: Pending<Arrival<G::StepPermit>>,
    /// A step of the run is lost: nothing new starts.
    needs_attention: bool,
    /// This run task brought the run to where it is: it wrote the status `needs_attention`,
    /// recorded the end of an attempt, or started an entry of `on_failure`. A run that was
    /// found at rest in needs attention is not decided again.
    brought: bool,
    /// How many resume requests the run state held when this run task began. It is read
    /// once: a run that a run task drives is not resumed.
    resumes: usize,
    /// The first failure of the engine itself: nothing new starts and nothing is finished.
    broken: Option<RunError>,
    /// The cancel turn was made: the run is cancelling.
    cancelling: bool,
    /// The stop handle of every attempt that this run task started and whose end it has
    /// not recorded, with the place of its command.
    stoppers: Vec<(Target, StopFn)>,
    /// The commands whose stop handle this run task called.
    stop_called: Vec<Target>,
    /// The commands that were asked to stop, through a stop handle or through the process
    /// of their state. No command is asked twice in a run task.
    asked: Vec<StepKey>,
    /// The commands whose open attempt the take-up found and whose watch has not ended.
    watched: Vec<Target>,
    /// How this run task came to hold each lost attempt that it recorded or settled. A
    /// lost command that is not here was found in the documents of the run.
    losses: Vec<(StepKey, Loss)>,
    /// The lost commands that are being settled or were settled.
    settling: Vec<StepKey>,
}

/// What a write of the run state with a new status came to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Wrote {
    /// The store took the state.
    Written,
    /// The store refused the write, and the run is broken.
    Refused,
    /// The state holds a cancel request, and nothing was written.
    Requested,
}

/// Drives one run to the moment the engine stops driving it, and answers with the status
/// that it left. `hold` is the place of the run in the list of the engine: the run is
/// noted there as driven before this returns, so a `cancel` that follows at once finds the
/// run state that the task shares. `kept` is the run permit of a run that rested.
pub(crate) fn drive<S, P, L, G, H, C>(
    engine: Engine<S, P, L, G, H, C>,
    plan: Plan,
    hold: Option<Hold>,
    kept: Option<Box<dyn Any>>,
) -> impl Future<Output = Result<RunStatus, RunError>>
where
    S: RunStore + WorkflowStore + 'static,
    P: SecretProvider + 'static,
    L: StepLauncher + 'static,
    G: Gate + 'static,
    H: HistoryStore + 'static,
    C: ResultChecker + 'static,
{
    let graph = Graph::new(&plan.workflow, &plan.steps);
    let status = plan.state.status;
    let resumes = resume_requests(&plan.state);
    let context = Rc::new(plan.context);
    let shared = Rc::new(Shared::new(plan.state, Rc::clone(&context)));
    if let Some(hold) = &hold {
        hold.drive(&shared);
    }
    let mut driver = Driver {
        engine,
        run: plan.run,
        workflow: plan.workflow,
        context,
        shared,
        hold,
        run_permit: None,
        status,
        needs_attention: status == RunStatus::NeedsAttention,
        steps: plan.steps,
        entries: plan.entries,
        graph,
        pending: Pending::new(),
        brought: false,
        resumes,
        broken: None,
        cancelling: false,
        stoppers: Vec::new(),
        stop_called: Vec::new(),
        asked: Vec::new(),
        watched: Vec::new(),
        losses: Vec::new(),
        settling: Vec::new(),
    };
    async move {
        let answer = driver.run(kept).await;
        driver.leave();
        answer
    }
}

impl<S, P, L, G, H, C> Driver<S, P, L, G, H, C>
where
    S: RunStore + WorkflowStore + 'static,
    P: SecretProvider + 'static,
    L: StepLauncher + 'static,
    G: Gate + 'static,
    H: HistoryStore + 'static,
    C: ResultChecker + 'static,
{
    /// The whole of the run task.
    async fn run(&mut self, kept: Option<Box<dyn Any>>) -> Result<RunStatus, RunError> {
        let gate = Rc::clone(&self.engine.gate);
        let shared = Rc::clone(&self.shared);
        if self.status == RunStatus::Queued {
            // A run that no daemon admitted waits for its place. A request ends the wait,
            // and one that is there at the start keeps the gate from being asked at all.
            let asked = unless_requested(&shared, gate.run(&self.run, &self.workflow)).await;
            let Some(permit) = asked else {
                return self.cancel_queued().await;
            };
            // The look before `running`, under the order of the writes: a `cancel` records
            // its request before this look or finds the run as it is after the write.
            let mut state = shared.state.lock().await;
            if shared.requested() {
                drop(state);
                // The gate answered in the turn in which the request was found.
                drop(permit);
                return self.cancel_queued().await;
            }
            self.run_permit = Some(permit);
            let mut next = state.clone();
            next.status = RunStatus::Running;
            match self.engine.store.write_run_state(&next).await {
                Ok(()) => {
                    *state = next;
                    self.status = RunStatus::Running;
                }
                Err(source) => self.break_run(RunError::WriteRunState {
                    run: self.run.clone(),
                    source: Box::new(source),
                }),
            }
            drop(state);
        } else {
            // A run that an earlier daemon admitted already has its place, and the gate is
            // told of it. A run that rested kept its run permit, and no gate is asked. A
            // request does not end the wait for the place of a run that runs.
            let permit = match kept.map(|kept| kept.downcast::<G::RunPermit>()) {
                Some(Ok(permit)) => *permit,
                Some(Err(other)) => {
                    // One engine has one gate, so this does not happen. The value goes
                    // back to whoever made it, and the run asks for its place again.
                    drop(other);
                    log::error!(
                        "run {} of the workflow {} in the space {}: the run permit that the run kept at rest is not of the gate of this engine, the gate is asked again",
                        self.run.run_id,
                        self.run.workflow,
                        self.run.space
                    );
                    gate.run_again(&self.run, &self.workflow).await
                }
                None => gate.run_again(&self.run, &self.workflow).await,
            };
            self.run_permit = Some(permit);
        }

        // The links of the reused steps, before anything of the take-up, in every run task
        // that has its place: of a run that was started, rerun or adopted, and also of one
        // that is taken up with the request, whose `always` entries read the outputs. A
        // run whose write of `running` was refused gets none.
        if self.broken.is_none() {
            self.link_reused();
        }
        self.take_up().await;
        self.look().await;
        loop {
            self.wait().await;
            if self.cancelling {
                return self.finish_cancelled().await;
            }
            if let Some(answer) = self.finish().await {
                return answer;
            }
        }
    }

    /// The main wait of the run task: for permits, ends of attempts, retries and watches,
    /// until nothing is left to wait for. A request that is recorded ends a wait at once.
    async fn wait(&mut self) {
        while !self.pending.is_empty() {
            let arrivals = if self.cancelling {
                self.pending.ready().await
            } else {
                let shared = Rc::clone(&self.shared);
                match unless_requested(&shared, self.pending.ready()).await {
                    Some(arrivals) => arrivals,
                    None => {
                        self.cancel_turn().await;
                        continue;
                    }
                }
            };
            let mut permits = Vec::new();
            let mut due = Vec::new();
            // The ends of attempts first, in the order in which their attempts were started
            // or their watches were begun; then the retries that are due, and then the
            // permits, both in the order of the file. The requests are looked at after
            // every sequence.
            for arrival in arrivals {
                match arrival {
                    Arrival::Permit { index, permit } => permits.push((index, permit)),
                    Arrival::End {
                        index,
                        number,
                        waited,
                        permit,
                    } => {
                        self.end_attempt(index, number, Ended::Waited(waited), permit)
                            .await;
                        self.look().await;
                    }
                    Arrival::Due { index } => due.push(index),
                    Arrival::Watched {
                        target,
                        number,
                        end,
                        permit,
                    } => {
                        self.end_watched(target, number, end, permit).await;
                        self.look().await;
                    }
                    // Nothing is written for a command that is settled: it only held the
                    // run open.
                    Arrival::Settled { key, end } => {
                        if end == WatchEnd::Gone {
                            self.note_loss(&key, Loss::Gone);
                        }
                    }
                }
            }
            // A retry that came due for a run that starts nothing more is not asked for: the
            // step stays as it is on disk.
            if !self.halted() {
                due.sort_unstable();
                self.request(&due);
            }
            permits.sort_by_key(|(index, _)| *index);
            for (index, permit) in permits {
                // A permit that came for a run that starts nothing more is given back.
                if !self.halted() {
                    self.start_attempt(index, permit).await;
                    self.look().await;
                }
            }
        }
    }

    /// Whether the run starts nothing more.
    fn halted(&self) -> bool {
        self.needs_attention || self.broken.is_some() || self.shared.requested()
    }

    /// A look at the requests: the first one that finds the request makes the cancel turn.
    async fn look(&mut self) {
        if !self.cancelling && self.shared.requested() {
            self.cancel_turn().await;
        }
    }

    /// The run task stops driving the run: the run permit goes back first, and then the
    /// run leaves the list. Nothing happens for a run that was put to rest.
    fn leave(&mut self) {
        drop(self.run_permit.take());
        drop(self.hold.take());
        self.shared.end();
    }

    /// The run rests in needs attention: it stays in the list, with its run permit.
    fn rest(&mut self) {
        if let (Some(hold), Some(permit)) = (self.hold.take(), self.run_permit.take()) {
            hold.rest(Box::new(permit));
        }
        self.shared.end();
    }

    /// Writes the run state with the status `needs_attention`, under the order of the
    /// writes, unless the state holds the request: a run with the request never comes to
    /// need attention.
    async fn write_needs_attention(&mut self) -> Wrote {
        let shared = Rc::clone(&self.shared);
        let mut state = shared.state.lock().await;
        if shared.requested() {
            return Wrote::Requested;
        }
        let mut next = state.clone();
        next.status = RunStatus::NeedsAttention;
        match self.engine.store.write_run_state(&next).await {
            Ok(()) => {
                *state = next;
                self.status = RunStatus::NeedsAttention;
                Wrote::Written
            }
            Err(source) => {
                drop(state);
                self.break_run(RunError::WriteRunState {
                    run: self.run.clone(),
                    source: Box::new(source),
                });
                Wrote::Refused
            }
        }
    }

    // ------------------------------------------------------------ the take-up

    /// Makes the symbolic link of every reused step, in the order of the workflow file: at
    /// the place of the output of the step in this run, to its output folder in the run
    /// that its state names, which has the space and the workflow of this run. The text
    /// of the link is the path that the store gives, unchanged.
    ///
    /// The steps are those of the workflow copy of the run, so a `reused` state whose key
    /// is no step of that workflow gets no link. Nothing is looked at first and nothing is
    /// replaced: what stands at the place stays, and a start of a step that needs the
    /// reused step decides whether it may be read. A link that cannot be made is logged,
    /// and the run goes on.
    fn link_reused(&self) {
        for state in &self.steps {
            let (StepStatus::Reused, Some(origin)) = (state.status, &state.reused_from) else {
                continue;
            };
            let store = &self.engine.store;
            let from = store.step_files(&self.origin_of(origin), &state.step);
            let place = store.step_files(&self.run, &state.step).output_dir;
            if let Err(error) = link_reused_output(&from.output_dir, &place) {
                log::warn!(
                    "run {} of the workflow {} in the space {}, step {}: cannot make the link to the output that is reused from the run {origin}: {}",
                    self.run.run_id,
                    self.run.workflow,
                    self.run.space,
                    state.step,
                    error_line(&error)
                );
            }
        }
    }

    /// The address of the run that a reused step of this run names: it has the space and
    /// the workflow of this run.
    fn origin_of(&self, origin: &RunId) -> RunRef {
        RunRef {
            space: self.run.space.clone(),
            workflow: self.run.workflow.clone(),
            run_id: origin.clone(),
        }
    }

    /// Brings the run task to the state that a run task of an earlier daemon would have
    /// had. Every write of it is one that such a task would have made at this place, and a
    /// take-up that finds nothing to repair writes nothing. For a run that was just
    /// created it only asks for the steps that are ready.
    ///
    /// The requests are looked at first: the gate has just answered, and nothing of the
    /// take-up is written yet. A take-up with the request only watches the attempts that
    /// were left open; the cancel turn, which follows at once, does the rest. The links of
    /// the reused steps are made before every take-up, also before this one: they stand
    /// before the take-up and are no part of what the request drops.
    async fn take_up(&mut self) {
        // A lost step that a daemon did not get to answer with the status of the run.
        let lost = self
            .steps
            .iter()
            .any(|state| state.status == StepStatus::Lost);
        if !self.shared.requested()
            && self.broken.is_none()
            && self.status == RunStatus::Running
            && lost
            && self.write_needs_attention().await != Wrote::Requested
        {
            self.needs_attention = true;
            self.brought = true;
        }

        // What a failed step leaves not run. A broken run marks nothing, and from the
        // request on nothing is marked for a failed step.
        if self.broken.is_none() && !self.shared.requested() {
            for (index, failed) in unmarked_after_failures(&self.graph, &self.steps) {
                if self.shared.requested() {
                    break;
                }
                if let Some(state) = self.steps.get_mut(index) {
                    state.status = StepStatus::NotRun;
                    state.not_run = Some(NotRunReason::StepFailed { step: failed });
                }
                if !self.write_step(index).await {
                    break;
                }
            }
        }

        // The attempts that were left open: first the steps in the order of the file, then
        // the entries in the order of their keys. They are watched in every run, also in
        // one that starts nothing more: an attempt that runs is never left alone.
        let open_steps: Vec<usize> = (0..self.steps.len())
            .filter(|index| self.steps.get(*index).and_then(open_attempt).is_some())
            .collect();
        for index in open_steps {
            self.watch(Target::Step(index));
        }
        let open_entries: Vec<usize> = (0..self.entries.len())
            .filter(|place| self.entries.get(*place).and_then(open_attempt).is_some())
            .collect();
        for place in open_entries {
            self.watch(Target::Entry(place));
        }

        if self.halted() {
            return;
        }

        // The entries that were recorded as lost: their wrappers may still write, so they
        // hold the run open until they are settled.
        let lost_entries: Vec<usize> = (0..self.entries.len())
            .filter(|place| {
                self.entries
                    .get(*place)
                    .and_then(|state| state.attempts.last())
                    .is_some_and(|attempt| attempt.reason == Some(FailureReason::Lost))
            })
            .collect();
        for place in lost_entries {
            self.settle(Target::Entry(place));
        }

        // The steps that wait for their retry, in the order of the file.
        for index in 0..self.steps.len() {
            let Some(state) = self.steps.get(index) else {
                continue;
            };
            if state.status != StepStatus::WaitingForRetry {
                continue;
            }
            match state.retry_at {
                Some(retry_at) => self.wait_for_retry(index, retry_at),
                // A state without the moment is due at once.
                None => self.pending.wait(async move { Arrival::Due { index } }),
            }
        }

        let ready: Vec<usize> = (0..self.steps.len())
            .filter(|index| self.is_ready(*index))
            .collect();
        self.request(&ready);
    }

    /// The one sleep of a step that waits for its retry. It is dropped with the requests
    /// of the run.
    fn wait_for_retry(&mut self, index: usize, retry_at: Timestamp) {
        let sleep = self.engine.clock.sleep_until(retry_at);
        self.pending.wait(async move {
            sleep.await;
            Arrival::Due { index }
        });
    }

    /// The commands of a notification list as they run today: those of the workflow of the
    /// run and the default commands of the space as the engine holds it.
    fn notify_list(&self, event: NotifyEvent) -> Vec<Hook> {
        let defaults: Vec<Hook> = self
            .engine
            .spaces
            .get(&self.run.space)
            .map(|space| match event {
                NotifyEvent::Failed => space.notify_failed().to_vec(),
                NotifyEvent::Recovered => space.notify_recovered().to_vec(),
            })
            .unwrap_or_default();
        notify_commands(&self.workflow, event, &defaults)
    }

    /// The waits that the time rule lets pass for an attempt of this command: from the
    /// timeout and the grace that a start of the command would hand to the wrapper.
    /// `None`: no timeout is known for the command.
    fn waits_of(&self, key: &StepKey) -> Option<u64> {
        match key {
            StepKey::Step(id) => {
                let step = self.workflow.steps.iter().find(|step| step.id == *id)?;
                let settings = self.workflow.step_settings(step);
                Some(waits_until_lost(settings.timeout?, settings.grace))
            }
            StepKey::Entry { list, index } => {
                let place = usize::try_from(*index).ok()?;
                let timeout = match list {
                    CommandList::OnSuccess => self.workflow.on_success.get(place),
                    CommandList::OnFailure => self.workflow.on_failure.get(place),
                    CommandList::Always => self.workflow.always.get(place),
                    CommandList::NotifyFailed => {
                        return self.notify_timeout(NotifyEvent::Failed, place);
                    }
                    CommandList::NotifyRecovered => {
                        return self.notify_timeout(NotifyEvent::Recovered, place);
                    }
                }
                .and_then(|hook| self.workflow.hook_timeout(hook))?;
                Some(waits_until_lost(timeout, DEFAULT_GRACE))
            }
        }
    }

    /// `waits_of` for the command of a notification list at this place of today's list.
    fn notify_timeout(&self, event: NotifyEvent, place: usize) -> Option<u64> {
        let commands = self.notify_list(event);
        let timeout = self.workflow.hook_timeout(commands.get(place)?)?;
        Some(waits_until_lost(timeout, DEFAULT_GRACE))
    }

    /// What looks at the last attempt of this command: the store, the launcher and the
    /// clock of the engine, and the process and the times of the attempt.
    fn watch_of(&self, state: &StepState) -> Option<Watch<S, L>> {
        let attempt = state.attempts.last()?;
        Some(Watch {
            store: Rc::clone(&self.engine.store),
            launcher: Rc::clone(&self.engine.launcher),
            clock: self.engine.clock.clone(),
            run: self.run.clone(),
            key: state.step.clone(),
            number: attempt.number,
            process: attempt.process.clone(),
            limit: self.waits_of(&state.step),
        })
    }

    /// Asks the gate for the permit of an attempt that was left open, and watches the
    /// attempt from the moment the permit is there. The request holds back nothing, and
    /// nothing drops it: it counts as an attempt that runs.
    fn watch(&mut self, target: Target) {
        let (state, pool): (Option<&StepState>, Option<PoolName>) = match target {
            Target::Step(index) => (
                self.steps.get(index),
                self.workflow
                    .steps
                    .get(index)
                    .and_then(|step| step.pool.clone()),
            ),
            Target::Entry(place) => (self.entries.get(place), None),
        };
        let Some(watch) = state.and_then(|state| self.watch_of(state)) else {
            return;
        };
        let gate = Rc::clone(&self.engine.gate);
        let number = watch.number;
        self.watched.push(target);
        self.pending.attempt(async move {
            let permit = gate.step_again(&watch.run, &watch.key, pool.as_ref()).await;
            let end = watch.watch().await;
            Arrival::Watched {
                target,
                number,
                end,
                permit,
            }
        });
    }

    /// The state of a command by its place in the run task.
    fn state_of(&self, target: Target) -> Option<&StepState> {
        match target {
            Target::Step(index) => self.steps.get(index),
            Target::Entry(place) => self.entries.get(place),
        }
    }

    /// Holds the run open until the wrapper of a command that was recorded as lost is gone
    /// or its time is up. Nothing is written for it, and no command is settled twice.
    fn settle(&mut self, target: Target) {
        let Some(state) = self.state_of(target) else {
            return;
        };
        if self.settling.contains(&state.step) {
            return;
        }
        let Some(watch) = self.watch_of(state) else {
            return;
        };
        let key = state.step.clone();
        self.settling.push(key.clone());
        self.pending.attempt(async move {
            let end = watch.settle().await;
            Arrival::Settled { key, end }
        });
    }

    /// The end of a watch: the end sequence runs, and the result is read once more.
    async fn end_watched(
        &mut self,
        target: Target,
        number: u32,
        end: WatchEnd,
        permit: G::StepPermit,
    ) {
        self.watched.retain(|watched| *watched != target);
        let key = self.state_of(target).map(|state| state.step.clone());
        if end == WatchEnd::NotKnown
            && let Some(key) = &key
        {
            log::warn!(
                "run {} of the workflow {} in the space {}, step {key}, attempt {number}: nothing is known about the wrapper and no time is known for the command, the result decides",
                self.run.run_id,
                self.run.workflow,
                self.run.space
            );
        }
        match target {
            Target::Step(index) => {
                self.end_attempt(index, number, Ended::Watched(end), permit)
                    .await;
            }
            Target::Entry(place) => {
                let Some(key) = key else {
                    return;
                };
                let read = self.engine.store.step_result(&self.run, &key, number).await;
                let found_at = self.engine.clock.now();
                let status = record_end(
                    self.entries.get_mut(place),
                    number,
                    read.map_err(|error| error_line(&error)),
                    found_at,
                );
                if status == StepStatus::Lost {
                    self.note_loss(&key, Loss::AfterWatch);
                }
                // An entry is never started again, and its end changes nothing of the run.
                self.end_entry(place, status).await;
                drop(permit);
            }
        }
    }

    fn status(&self, index: usize) -> Option<StepStatus> {
        self.steps.get(index).map(|state| state.status)
    }

    fn is_ready(&self, index: usize) -> bool {
        self.status(index) == Some(StepStatus::Waiting) && self.graph.unmet.get(index) == Some(&0)
    }

    /// Asks the gate for each of these steps, in this order. The requests wait in the set
    /// of the run task and hold back nothing.
    fn request(&mut self, indexes: &[usize]) {
        for index in indexes.iter().copied() {
            let Some(step) = self.workflow.steps.get(index) else {
                continue;
            };
            let gate = Rc::clone(&self.engine.gate);
            let run = self.run.clone();
            let key = StepKey::Step(step.id.clone());
            let pool = step.pool.clone();
            self.pending.request(async move {
                let permit = gate.step(&run, &key, pool.as_ref()).await;
                Arrival::Permit { index, permit }
            });
        }
    }

    /// Notes a failure of the engine itself. The first one breaks the run: nothing new
    /// starts, and the requests and the waits for a retry are dropped.
    fn break_run(&mut self, error: RunError) {
        if self.broken.is_some() {
            log::warn!(
                "run {} of the workflow {} in the space {}: {}",
                self.run.run_id,
                self.run.workflow,
                self.run.space,
                error_line(&error)
            );
            return;
        }
        log::error!(
            "run {} of the workflow {} in the space {} is broken and is no longer driven: {}",
            self.run.run_id,
            self.run.workflow,
            self.run.space,
            error_line(&error)
        );
        self.broken = Some(error);
        self.pending.drop_requests();
    }

    /// Writes the state of one step. A refusal breaks the run; the answer says whether it
    /// was written.
    async fn write_step(&mut self, index: usize) -> bool {
        let Some(state) = self.steps.get(index) else {
            return false;
        };
        match self.engine.store.write_step_state(&self.run, state).await {
            Ok(()) => true,
            Err(source) => {
                let step = state.step.clone();
                self.break_run(RunError::WriteStepState {
                    run: self.run.clone(),
                    step,
                    source: Box::new(source),
                });
                false
            }
        }
    }

    // ------------------------------------------------------------ the cancel turn

    /// The cancel turn, once in a run task: the requests to the gate and the waits for a
    /// retry are dropped, every command that runs is asked to stop through its wrapper,
    /// and the steps that have not started are marked. From here on the run is cancelling:
    /// no start sequence of a step begins, and nothing waits for a retry.
    ///
    /// A request to `Gate::step_again` is not dropped and no watch is: both belong to an
    /// attempt that runs. The engine sends no signal and sets no timer: the grace and the
    /// kill of the group are the wrapper's.
    async fn cancel_turn(&mut self) {
        self.cancelling = true;
        self.pending.drop_requests();

        // The stops: first the steps in the order of the workflow file, then the entries
        // in the order of their keys.
        for index in 0..self.steps.len() {
            self.stop(Target::Step(index));
        }
        let mut places: Vec<usize> = (0..self.entries.len()).collect();
        places.sort_by(|one, other| {
            let key = |place: &usize| self.entries.get(*place).map(|state| &state.step);
            key(one).cmp(&key(other))
        });
        for place in places {
            self.stop(Target::Entry(place));
        }

        // The marks come after the stops. A broken run makes none.
        if self.broken.is_none() {
            self.mark_cancelled().await;
        }
    }

    /// The stop of one command at the cancel turn; for each command at most one request.
    fn stop(&mut self, target: Target) {
        // An attempt that this run task started and whose end it has not recorded: its
        // stop handle. Its wrapper may have ended already; the call then changes nothing.
        if let Some((_, stopper)) = self.stoppers.iter().find(|(place, _)| *place == target) {
            let Some(key) = self.state_of(target).map(|state| state.step.clone()) else {
                return;
            };
            if self.asked.contains(&key) {
                return;
            }
            let answer = stopper();
            self.asked.push(key.clone());
            self.stop_called.push(target);
            self.log_stop(&key, answer);
            return;
        }

        let Some(state) = self.state_of(target) else {
            return;
        };
        let key = state.step.clone();
        let process = state
            .attempts
            .last()
            .and_then(|attempt| attempt.process.clone());
        if self.watched.contains(&target) {
            // An open attempt that the take-up found, whether or not its permit is there.
            self.stop_through_process(&key, process.as_ref());
        } else if self.is_unsettled(target) {
            // An attempt that was recorded as lost while its wrapper may live: it is asked
            // to stop before the first look of its settle.
            self.stop_through_process(&key, process.as_ref());
            self.settle(target);
        }
    }

    /// Whether a command must be settled: it is `lost`, and this run task does not know
    /// that the wrapper of its last attempt has ended. A step that waits for its restart
    /// after a loss is not among them: a restart is decided only for a loss that is
    /// certain, so its wrapper has ended.
    fn is_unsettled(&self, target: Target) -> bool {
        self.state_of(target).is_some_and(|state| {
            state.status == StepStatus::Lost
                && state
                    .attempts
                    .last()
                    .is_some_and(|attempt| attempt.reason == Some(FailureReason::Lost))
                && must_be_settled(self.loss_of(&state.step))
        })
    }

    /// How this run task came to hold the lost attempt of a command.
    fn loss_of(&self, key: &StepKey) -> Loss {
        self.losses
            .iter()
            .rfind(|(lost, _)| lost == key)
            .map_or(Loss::Found, |(_, loss)| *loss)
    }

    /// Notes how the run task came to hold the lost attempt of a command.
    pub(super) fn note_loss(&mut self, key: &StepKey, loss: Loss) {
        self.losses.push((key.clone(), loss));
    }

    /// Asks the wrapper process that the state of a command names to stop, once. Nothing
    /// is asked for an attempt without a process, and nothing for an entry of `always`:
    /// the cleanup of a cancelled run is stopped only by the run task that started it.
    fn stop_through_process(&mut self, key: &StepKey, process: Option<&ProcessRef>) {
        let always = matches!(
            key,
            StepKey::Entry {
                list: CommandList::Always,
                ..
            }
        );
        let Some(process) = process else {
            return;
        };
        if always || self.asked.contains(key) {
            return;
        }
        self.asked.push(key.clone());
        let answer = self.engine.launcher.request_stop(process);
        self.log_stop(key, answer);
    }

    /// A stop request that answered an error is logged and is not repeated. Whether the
    /// request was sent or found the wrapper gone is not told apart.
    fn log_stop(&self, key: &StepKey, answer: Result<StopRequest, StopError>) {
        if let Err(error) = answer {
            log::warn!(
                "run {} of the workflow {} in the space {}, step {key}: the stop request failed: {}",
                self.run.run_id,
                self.run.workflow,
                self.run.space,
                error_line(&error)
            );
        }
    }

    /// The marks of a cancel, in the order of the workflow file, one write for each step:
    /// a step that waits for its retry becomes `failed`, with its attempts unchanged, and
    /// a step that waits becomes `not_run` with the reason `cancelled`. A refused write
    /// breaks the run, and the marks that were still to be made are not made.
    async fn mark_cancelled(&mut self) {
        for index in 0..self.steps.len() {
            let Some(state) = self.steps.get_mut(index) else {
                continue;
            };
            match state.status {
                StepStatus::WaitingForRetry => {
                    state.status = StepStatus::Failed;
                    state.retry_at = None;
                }
                StepStatus::Waiting => {
                    state.status = StepStatus::NotRun;
                    state.not_run = Some(NotRunReason::Cancelled);
                }
                _ => continue,
            }
            if !self.write_step(index).await {
                return;
            }
        }
    }

    /// The cancel of a run that was never admitted: every step is marked, no close runs,
    /// and the last write follows. No gate, no provider and no launcher is called.
    async fn cancel_queued(&mut self) -> Result<RunStatus, RunError> {
        self.cancelling = true;
        self.mark_cancelled().await;
        if let Some(error) = self.broken.take() {
            return Err(error);
        }
        self.write_cancelled().await
    }

    /// The end of a cancelling run, when nothing of it runs, is watched or is left to
    /// settle: the cancel close, and after it the last write.
    async fn finish_cancelled(&mut self) -> Result<RunStatus, RunError> {
        if let Some(error) = self.broken.take() {
            return Err(error);
        }
        self.close_cancelled().await;
        if let Some(error) = self.broken.take() {
            return Err(error);
        }
        self.write_cancelled().await
    }

    /// The last write of a cancelled run: the status `cancelled`, with the time read after
    /// the cancel close and the requests unchanged. The store removes the marker with it.
    async fn write_cancelled(&mut self) -> Result<RunStatus, RunError> {
        let shared = Rc::clone(&self.shared);
        let mut state = shared.state.lock().await;
        let mut next = state.clone();
        next.status = RunStatus::Cancelled;
        next.ended_at = Some(self.engine.clock.now());
        if let Err(source) = self.engine.store.write_run_state(&next).await {
            drop(state);
            self.break_run(RunError::WriteRunState {
                run: self.run.clone(),
                source: Box::new(source),
            });
            return Err(self.broken.take().unwrap_or(RunError::Gone {
                run: self.run.clone(),
            }));
        }
        *state = next;
        self.status = RunStatus::Cancelled;
        self.log_end();
        // The run leaves the list before the order of the writes is given up.
        self.leave();
        drop(state);
        Ok(RunStatus::Cancelled)
    }

    /// The line of the log for the end of a run.
    fn log_end(&self) {
        log::info!(
            "run {} of the workflow {} in the space {}: ended as {}",
            self.run.run_id,
            self.run.workflow,
            self.run.space,
            self.status
        );
    }

    // ------------------------------------------------------------ the start of an attempt

    /// The start sequence of the step at `index`, with the permit that the gate gave.
    async fn start_attempt(&mut self, index: usize, permit: G::StepPermit) {
        let Some(step) = self.workflow.steps.get(index).cloned() else {
            return;
        };
        let key = StepKey::Step(step.id.clone());
        let number = self.attempts_so_far(index) + 1;
        let started_at = self.engine.clock.now();

        let settings = self.workflow.step_settings(&step);
        let command = Command {
            key: &key,
            run: &step.run,
            workdir: step.workdir.as_deref(),
            secrets: &step.secrets,
            needs: &step.needs,
            timeout: settings.timeout,
            grace: settings.grace,
            told: None,
        };
        let prepared = self.prepare(&command, number).await;
        // The look inside the start sequence, when its lookups have answered: with the
        // request the start ends here. No attempt is recorded, also when a lookup failed;
        // nothing is written and the launcher is not called. The step keeps its status
        // until the marks of the turn, which follows at once.
        if self.shared.requested() {
            drop(permit);
            return;
        }
        let (launch, invocation) = match prepared {
            Ok(prepared) => prepared,
            Err(error) => {
                // No invocation is written: the attempt never came to a launch.
                if let Some(state) = self.steps.get_mut(index) {
                    let mut attempt = open(number, started_at);
                    record_start_failure(&mut attempt, error_line(&error));
                    state.attempts.push(attempt);
                }
                self.attempt_failed(index, permit).await;
                return;
            }
        };

        if let Some(state) = self.steps.get_mut(index) {
            state.status = StepStatus::Running;
            state.retry_at = None;
            state.invocation = Some(invocation);
            state.attempts.push(open(number, started_at));
        }
        // The state with the open attempt is on disk before the launcher is called.
        if !self.write_step(index).await {
            return;
        }

        let started = match self.engine.launcher.start(launch).await {
            Ok(started) => started,
            Err(source) => {
                let error = StepStartError::Launch(Box::new(source));
                if let Some(attempt) = self
                    .steps
                    .get_mut(index)
                    .and_then(|state| state.attempts.last_mut())
                {
                    record_start_failure(attempt, error_line(&error));
                }
                self.attempt_failed(index, permit).await;
                return;
            }
        };

        if let Some(process) = started.process()
            && let Some(attempt) = self
                .steps
                .get_mut(index)
                .and_then(|state| state.attempts.last_mut())
        {
            attempt.process = Some(process.clone());
            // A refusal breaks the run; the attempt runs all the same and is awaited.
            self.write_step(index).await;
        }
        // The stop handle is kept until the end of the attempt is recorded.
        self.stoppers.push((Target::Step(index), started.stopper()));
        self.pending.attempt(async move {
            let waited = started.wait().await;
            Arrival::End {
                index,
                number,
                waited,
                permit,
            }
        });
    }

    /// How many attempts the step at `index` has had.
    fn attempts_so_far(&self, index: usize) -> u32 {
        let attempts = self
            .steps
            .get(index)
            .map_or(0, |state| state.attempts.len());
        u32::try_from(attempts).unwrap_or(u32::MAX - 1)
    }

    /// The checks of a start, in their order, and what a launch needs when all pass: five
    /// for an entry of a close, and six for a step, whose reused needs are checked between
    /// the output folder and the secrets. Otherwise the sequence is the same for both.
    async fn prepare(
        &self,
        command: &Command<'_>,
        number: u32,
    ) -> Result<(StepLaunch, Invocation), StepStartError> {
        let key = command.key;
        let Some(timeout) = command.timeout else {
            return Err(StepStartError::NoTimeout { step: key.clone() });
        };
        if let Some(name) = command
            .secrets
            .iter()
            .find(|name| is_reserved(name.as_str()))
        {
            return Err(StepStartError::ReservedSecret { name: name.clone() });
        }

        // The lookup blocks its thread, so it never runs on the thread of the runtime. The
        // source root is that of the run's own document, at every start.
        let workdir = command.workdir.map(str::to_owned);
        let apps_roots: Vec<String> = self
            .engine
            .spaces
            .get(&self.run.space)
            .map(|space| space.apps_roots().to_vec())
            .unwrap_or_default();
        let source_root = self.context.source_root.clone();
        let lookup = tokio::task::spawn_blocking(move || {
            pero_config::resolve_workdir(workdir.as_deref(), &apps_roots, source_root.as_deref())
        });
        let workdir = match lookup.await {
            Ok(Ok(workdir)) => workdir,
            Ok(Err(error)) => return Err(StepStartError::Workdir(Box::new(error))),
            Err(_) => return Err(StepStartError::WorkdirLookup),
        };

        let store = &self.engine.store;
        let step_files = store.step_files(&self.run, key);
        ensure_output_dir(&step_files.output_dir)?;

        // The reused steps that the step names itself, in the order in which they are
        // written: each is read only through the link of this run that names its origin.
        // The first that cannot be reached so ends the start, before any secret is asked
        // for. An entry of a close names no step.
        for needed in command.needs {
            let reused = self.steps.iter().find_map(|state| {
                let named = state.step.as_step() == Some(needed);
                let origin = state.reused_from.as_ref()?;
                (named && state.status == StepStatus::Reused).then_some(origin)
            });
            let Some(origin) = reused else {
                continue;
            };
            let needed_key = StepKey::Step(needed.clone());
            let from = store.step_files(&self.origin_of(origin), &needed_key);
            let place = store.step_files(&self.run, &needed_key).output_dir;
            check_reused_output(needed, origin, &from.output_dir, &place)?;
        }

        let path = &self.engine.settings.path;
        let run_files = store.run_files(&self.run);
        let invocation = Invocation {
            command: command.run.to_owned(),
            workdir: workdir.clone(),
            machine: self.engine.settings.machine.clone(),
            env: match command.told {
                None => step_environment(path, &self.context, &run_files, &step_files),
                Some(told) => close_environment(
                    path,
                    &self.context,
                    &run_files,
                    &step_files,
                    told.list,
                    told.status,
                    told.failed_step.as_ref(),
                ),
            },
        };

        // The secrets come last, and their values go into the launch and nowhere else.
        let mut env = invocation.env.clone();
        let mut mask = Vec::new();
        if !command.secrets.is_empty() {
            let fetched = self
                .engine
                .secrets
                .fetch(&self.run.space, command.secrets)
                .await
                .map_err(|error| StepStartError::Secrets(Box::new(error)))?;
            for (name, value) in &fetched {
                env.insert(name.as_str().to_owned(), value.expose().to_owned());
                mask.push(value.expose().to_owned());
            }
        }

        let files = store.attempt_files(&self.run, key, number);
        let launch = StepLaunch {
            run_id: self.run.run_id.clone(),
            step: key.clone(),
            attempt: number,
            command: command.run.to_owned(),
            workdir,
            env,
            timeout: Some(timeout),
            grace: command.grace,
            result_file: files.result_file,
            log_file: files.log_file,
            mask,
        };
        Ok((launch, invocation))
    }

    // ------------------------------------------------------------ the end of an attempt

    /// The end sequence of an attempt of a step, when its wrapper has ended or its watch
    /// has: the result is read and decides.
    ///
    /// The result is read once. Only after a wait that failed, for a step that the daemon
    /// would start again, the launcher is asked about the wrapper; when it is gone, the
    /// result is read once more, and that read decides: the wrapper may have written
    /// between the first read and the question.
    async fn end_attempt(
        &mut self,
        index: usize,
        number: u32,
        ended: Ended,
        permit: G::StepPermit,
    ) {
        let Some(key) = self.steps.get(index).map(|state| state.step.clone()) else {
            return;
        };
        if let Ended::Waited(Err(error)) = &ended {
            log::warn!(
                "run {} of the workflow {} in the space {}, step {key}, attempt {number}: the wait for the wrapper failed, the result decides: {}",
                self.run.run_id,
                self.run.workflow,
                self.run.space,
                error_line(error)
            );
        }

        let mut read = self.engine.store.step_result(&self.run, &key, number).await;
        // Whether the wrapper is known to have ended, which a loss needs to be certain.
        let mut certain = match &ended {
            Ended::Waited(waited) => waited.is_ok(),
            Ended::Watched(end) => end.is_certain(),
        };
        let unanswered = matches!(ended, Ended::Waited(Err(_))) && !matches!(read, Ok(Some(_)));
        // With the request no step is started again, so the launcher is not asked.
        if unanswered
            && !self.shared.requested()
            && self.restarts_after_loss(index, true)
            && let Some(process) = self
                .steps
                .get(index)
                .and_then(|state| state.attempts.last())
                .and_then(|attempt| attempt.process.clone())
        {
            match self.engine.launcher.is_alive(&process) {
                Ok(false) => {
                    certain = true;
                    read = self.engine.store.step_result(&self.run, &key, number).await;
                }
                Ok(true) => {}
                Err(error) => log::warn!(
                    "run {} of the workflow {} in the space {}, step {key}, attempt {number}: cannot tell whether the wrapper still runs: {}",
                    self.run.run_id,
                    self.run.workflow,
                    self.run.space,
                    error_line(&error)
                ),
            }
        }

        // The result check, for an attempt that would otherwise succeed. It is awaited in
        // place: from the read of the result to the one write of the end, the run task
        // does nothing else for the run, and nothing says on disk that a check is under way.
        let failed_check = match &read {
            Ok(Some(result)) => self.check(index, &key, number, result).await,
            _ => None,
        };

        // The requests are read here, at the last moment before the write of the attempt is
        // formed: a request that was recorded while the sequence ran counts.
        let requested = self.shared.requested();
        let target = Target::Step(index);
        self.stoppers.retain(|(place, _)| *place != target);
        let waited = match &ended {
            Ended::Waited(waited) => Some(waited),
            Ended::Watched(_) => None,
        };
        let early = stopped_early(self.stop_called.contains(&target), waited, &read);
        let loss = match &ended {
            Ended::Waited(Ok(_)) => Loss::AfterWait,
            Ended::Waited(Err(_)) if certain => Loss::Gone,
            Ended::Waited(Err(_)) => Loss::AfterFailedWait,
            Ended::Watched(_) => Loss::AfterWatch,
        };

        let found_at = self.engine.clock.now();
        let mut status = if early {
            record_stopped_early(self.steps.get_mut(index), number, found_at)
        } else {
            record_end(
                self.steps.get_mut(index),
                number,
                read.map_err(|error| error_line(&error)),
                found_at,
            )
        };
        if status == StepStatus::Success
            && let Some(detail) = failed_check
            && let Some(attempt) = self
                .steps
                .get_mut(index)
                .and_then(|state| state.attempts.last_mut())
        {
            record_check_failure(attempt, detail);
            status = StepStatus::Failed;
        }
        if let Some(state) = self.steps.get_mut(index) {
            state.status = status;
        }
        self.brought = true;

        match status {
            StepStatus::Success => {
                if self.write_step(index).await {
                    drop(permit);
                    self.step_succeeded(index);
                }
            }
            StepStatus::Lost => {
                log::warn!(
                    "run {} of the workflow {} in the space {}, step {key}, attempt {number}: the attempt is lost",
                    self.run.run_id,
                    self.run.workflow,
                    self.run.space
                );
                self.note_loss(&key, loss);
                if requested {
                    // The step is written `lost`: it is not started again, and the run
                    // does not come to need attention.
                    self.write_step(index).await;
                    drop(permit);
                    if must_be_settled(loss) {
                        // The wrapper may live: it is asked to stop through its process
                        // unless its stop handle was called, and the step is settled.
                        let process = self
                            .steps
                            .get(index)
                            .and_then(|state| state.attempts.last())
                            .and_then(|attempt| attempt.process.clone());
                        self.stop_through_process(&key, process.as_ref());
                        self.settle(target);
                    }
                    return;
                }
                if self.restarts_after_loss(index, certain) {
                    self.restart_lost(index, permit).await;
                    return;
                }
                let written = self.write_step(index).await;
                drop(permit);
                if written
                    && self.broken.is_none()
                    && !self.needs_attention
                    && self.write_needs_attention().await != Wrote::Requested
                {
                    self.needs_attention = true;
                    self.pending.drop_requests();
                }
            }
            _ => self.attempt_failed(index, permit).await,
        }
    }

    /// The result check of an attempt of the step at `index` whose wrapper wrote `result`.
    /// `None`: no check is due, or the check passed. `Some`: the `detail` of the attempt,
    /// whose reason is then `check_failed`.
    ///
    /// A check is due exactly when the attempt would otherwise succeed and its step has a
    /// `check`: the result belongs to the last attempt of the state, the command exited
    /// with 0, and the wrapper did not stop it. In every other case the checker is not
    /// called and no sleep is created.
    ///
    /// The engine judges nothing itself. It passes on the output folder of the step, the
    /// working directory that this attempt resolved to and the `check` of the workflow,
    /// unchanged, and waits for the one answer of its checker under the time limit.
    async fn check(
        &self,
        index: usize,
        key: &StepKey,
        number: u32,
        result: &StepResult,
    ) -> Option<String> {
        if result.stop.is_some() || !matches!(result.exit, Exit::Exited { code: 0 }) {
            return None;
        }
        let state = self.steps.get(index)?;
        if state.attempts.last()?.number != number {
            return None;
        }
        let check = self.workflow.steps.get(index)?.check.clone()?;

        let Some(invocation) = &state.invocation else {
            // The start of an attempt writes the invocation before every launch, so an
            // attempt with a result has one. Without it nothing can be asked.
            return Some(self.check_not_made(key, number, &NotAsked::NoWorkdir));
        };
        let request = CheckRequest::new(
            self.engine.store.step_files(&self.run, key).output_dir,
            invocation.workdir.clone(),
            check,
        );
        match ask(&*self.engine.checker, &self.engine.clock, &request).await {
            Asked::Answered(Ok(CheckVerdict::Passed)) => None,
            // A check that was made logs nothing of its own.
            Asked::Answered(Ok(CheckVerdict::Failed(failure))) => Some(failure.detail().to_owned()),
            Asked::Answered(Err(error)) => Some(self.check_not_made(key, number, &error)),
            Asked::TimedOut => {
                log::warn!(
                    "run {} of the workflow {} in the space {}, step {key}, attempt {number}: the result check gave no answer within {CHECK_TIME_LIMIT}",
                    self.run.run_id,
                    self.run.workflow,
                    self.run.space
                );
                Some(DETAIL_CHECK_TIMED_OUT.to_owned())
            }
        }
    }

    /// The `detail` of an attempt whose check could not be made, and the one line of the
    /// log for it. The line of the error holds nothing of either file, by the contract of
    /// the checker.
    fn check_not_made(
        &self,
        key: &StepKey,
        number: u32,
        error: &(dyn std::error::Error + 'static),
    ) -> String {
        let line = error_line(error);
        log::warn!(
            "run {} of the workflow {} in the space {}, step {key}, attempt {number}: the result check could not be made: {line}",
            self.run.run_id,
            self.run.workflow,
            self.run.space
        );
        cut(format!("{DETAIL_CHECK_NOT_MADE}{line}"))
    }

    /// The restart decision for the last attempt of the step at `index`, lost or still
    /// open: whether the daemon starts the step again when that attempt is lost and the
    /// loss is `certain`. It looks at the attempts of the state and at the settings of the
    /// step and at nothing else, so it is the same in a run that starts nothing more.
    fn restarts_after_loss(&self, index: usize, certain: bool) -> bool {
        let (Some(state), Some(step)) = (self.steps.get(index), self.workflow.steps.get(index))
        else {
            return false;
        };
        let Some((_, earlier)) = state.attempts.split_last() else {
            return false;
        };
        let safe_to_restart = self.workflow.step_settings(step).safe_to_restart;
        restart_after_loss(earlier, safe_to_restart, certain)
    }

    /// The one write for a lost attempt of a step that the daemon starts again: the step
    /// waits for its retry, which is due at the end of the lost attempt. The run does not
    /// come to need attention because of this attempt. What follows is the retry of any
    /// step; a run that starts nothing more holds no wait for it.
    async fn restart_lost(&mut self, index: usize, permit: G::StepPermit) {
        let Some(state) = self.steps.get_mut(index) else {
            return;
        };
        let Some(retry_at) = state.attempts.last().and_then(|attempt| attempt.ended_at) else {
            return;
        };
        state.status = StepStatus::WaitingForRetry;
        state.retry_at = Some(retry_at);
        let (key, number) = (
            state.step.clone(),
            state.attempts.last().map_or(0, |attempt| attempt.number),
        );

        let written = self.write_step(index).await;
        drop(permit);
        if !written {
            return;
        }
        log::info!(
            "run {} of the workflow {} in the space {}, step {key}, attempt {number}: the step is safe to restart and is started again",
            self.run.run_id,
            self.run.workflow,
            self.run.space
        );
        if self.halted() {
            return;
        }
        self.wait_for_retry(index, retry_at);
    }

    /// The one write for an attempt that has ended with a reason, with the retry decision
    /// in it: the step waits for its retry, or it has failed for good.
    ///
    /// The decision looks at the step state and the settings of the step and at nothing
    /// else, so the document is the same in a run that starts nothing more. Such a run only
    /// holds no wait for the step.
    async fn attempt_failed(&mut self, index: usize, permit: G::StepPermit) {
        // The request is the one further input of the decision: with it no step waits for
        // a retry, whatever the reason and however many attempts are left.
        let retry_at = match (self.steps.get(index), self.workflow.steps.get(index)) {
            _ if self.shared.requested() => None,
            (Some(state), Some(step)) => retry_at(state, &self.workflow.step_settings(step)),
            _ => None,
        };
        if let Some(state) = self.steps.get_mut(index) {
            state.retry_at = retry_at;
            state.status = match retry_at {
                Some(_) => StepStatus::WaitingForRetry,
                None => StepStatus::Failed,
            };
        }
        let Some(retry_at) = retry_at else {
            self.step_failed(index, permit).await;
            return;
        };

        let written = self.write_step(index).await;
        drop(permit);
        if !written {
            return;
        }
        let ended = self.steps.get(index).and_then(|state| {
            let attempt = state.attempts.last()?;
            Some((state.step.clone(), attempt.number, attempt.reason?))
        });
        if let Some((key, number, reason)) = ended {
            // The reason and the moment only: the detail of the attempt stays in its state.
            log::info!(
                "run {} of the workflow {} in the space {}, step {key}, attempt {number}: ended with the reason {reason}, the next attempt is due at {retry_at}",
                self.run.run_id,
                self.run.workflow,
                self.run.space
            );
        }
        if self.halted() {
            return;
        }
        self.wait_for_retry(index, retry_at);
    }

    /// After the end of a successful step is written: the steps that are ready now are
    /// asked for, unless the run starts nothing more.
    fn step_succeeded(&mut self, index: usize) {
        let dependents = self
            .graph
            .dependents
            .get(index)
            .cloned()
            .unwrap_or_default();
        for dependent in &dependents {
            if let Some(count) = self.graph.unmet.get_mut(*dependent) {
                *count = count.saturating_sub(1);
            }
        }
        if self.halted() {
            return;
        }
        let ready: Vec<usize> = dependents
            .into_iter()
            .filter(|dependent| self.is_ready(*dependent))
            .collect();
        self.request(&ready);
    }

    /// Writes the state of a step that has failed, gives its permit back, and marks every
    /// step that needs it and still waits as not run, in the order of the file. A broken run
    /// marks nothing.
    async fn step_failed(&mut self, index: usize, permit: G::StepPermit) {
        let written = self.write_step(index).await;
        drop(permit);
        if !written || self.broken.is_some() {
            return;
        }
        let Some(failed) = self
            .steps
            .get(index)
            .and_then(|state| state.step.as_step())
            .cloned()
        else {
            return;
        };
        for dependent in self.graph.all_dependents(index) {
            // From the request on a failed step marks no other step: the steps that have
            // not started get the marks of the cancel turn.
            if self.shared.requested() {
                return;
            }
            let Some(state) = self.steps.get_mut(dependent) else {
                continue;
            };
            if state.status != StepStatus::Waiting {
                continue;
            }
            state.status = StepStatus::NotRun;
            state.not_run = Some(NotRunReason::StepFailed {
                step: failed.clone(),
            });
            if !self.write_step(dependent).await {
                return;
            }
        }
    }

    // ------------------------------------------------------------ the end of the run

    /// Nothing runs and nothing waits for the gate: the close of the run, and the answer
    /// of the run task. A broken run has no close. `None`: a look found the request and
    /// the cancel turn was made, so the run is cancelled and not finished here.
    ///
    /// The last look is made while the order of the writes is held, and the order is given
    /// up only when what follows the look is done: the finished write, or the note in the
    /// list that the run rests. So no `cancel` comes between the two.
    async fn finish(&mut self) -> Option<Result<RunStatus, RunError>> {
        self.look().await;
        if self.cancelling {
            return None;
        }
        if let Some(error) = self.broken.take() {
            return Some(Err(error));
        }
        let shared = Rc::clone(&self.shared);
        if self.needs_attention {
            // The status is on disk since the step was lost. Nothing is finished here.
            self.close(RunStatus::NeedsAttention).await;
            if self.cancelling {
                return None;
            }
            if let Some(error) = self.broken.take() {
                return Some(Err(error));
            }
            let state = shared.state.lock().await;
            if shared.requested() {
                drop(state);
                self.look().await;
                return None;
            }
            self.rest();
            drop(state);
            return Some(Ok(RunStatus::NeedsAttention));
        }
        let stuck = self.steps.iter().any(|state| {
            !matches!(
                state.status,
                StepStatus::Success | StepStatus::Reused | StepStatus::Failed | StepStatus::NotRun
            )
        });
        if stuck {
            self.break_run(RunError::Stuck {
                run: self.run.clone(),
            });
            return self.broken.take().map(Err);
        }
        let failed = self
            .steps
            .iter()
            .any(|state| state.status == StepStatus::Failed);
        let verdict = if failed {
            RunStatus::Failed
        } else {
            RunStatus::Success
        };
        // The close comes between the verdict and the finished write, which stays the
        // last write of the run and reads the clock after the last entry.
        self.close(verdict).await;
        if self.cancelling {
            return None;
        }
        if let Some(error) = self.broken.take() {
            return Some(Err(error));
        }
        let mut state = shared.state.lock().await;
        if shared.requested() {
            drop(state);
            self.look().await;
            return None;
        }
        let mut next = state.clone();
        next.status = verdict;
        next.ended_at = Some(self.engine.clock.now());
        if let Err(source) = self.engine.store.write_run_state(&next).await {
            drop(state);
            self.break_run(RunError::WriteRunState {
                run: self.run.clone(),
                source: Box::new(source),
            });
            return self.broken.take().map(Err);
        }
        *state = next;
        self.status = verdict;
        self.log_end();
        // The run leaves the list before the order of the writes is given up.
        self.leave();
        drop(state);
        Some(Ok(verdict))
    }
}

/// Writes the end of an attempt that was stopped before its wrapper started the command,
/// and answers with the status of the command, `failed`. The attempt gets no exit code, no
/// signal and no log stop: there is no result to take them from.
fn record_stopped_early(
    state: Option<&mut StepState>,
    number: u32,
    found_at: Timestamp,
) -> StepStatus {
    let attempt = state
        .and_then(|state| state.attempts.last_mut())
        .filter(|attempt| attempt.number == number);
    if let Some(attempt) = attempt {
        attempt.ended_at = Some(found_at);
        attempt.reason = Some(FailureReason::Stopped);
        attempt.detail = Some(DETAIL_STOPPED_EARLY.to_owned());
    }
    StepStatus::Failed
}

/// Writes the end of the last attempt of a command into its record and answers with the
/// status of the command: `success` or `failed` by the result, `lost` without a usable
/// one. `read` is the answer of the store, with the line of its error.
fn record_end(
    state: Option<&mut StepState>,
    number: u32,
    read: Result<Option<StepResult>, String>,
    found_at: Timestamp,
) -> StepStatus {
    let attempt = state
        .and_then(|state| state.attempts.last_mut())
        .filter(|attempt| attempt.number == number);
    let Some(attempt) = attempt else {
        return StepStatus::Lost;
    };
    match read {
        Ok(Some(result)) => record_result(attempt, &result),
        Ok(None) => {
            record_lost(attempt, found_at, DETAIL_NO_RESULT.to_owned());
            StepStatus::Lost
        }
        Err(line) => {
            record_lost(attempt, found_at, format!("{DETAIL_BAD_RESULT}{line}"));
            StepStatus::Lost
        }
    }
}
