//! The run task: the life of one run from its admission to the moment the engine stops
//! driving it.
//!
//! One task drives one run. It holds the workflow, the context and the states of the run,
//! and they are freed when it ends. Start sequences never overlap: the task does one thing
//! at a time, and waits only for the gate, for the ends of attempts and for the moments at
//! which a retry is due, all at once. A step that waits for its retry holds one sleep of
//! the clock, and no permit, no task and no thread.
//!
//! When nothing of the steps runs or waits any more, the task closes the run (the module
//! `close`): the hooks and the notification, one command after the other, in place.

mod close;

use std::process::ExitStatus;
use std::rc::Rc;

use pero_config::SecretProvider;
use pero_contracts::api::RunRef;
use pero_contracts::state::{
    CommandList, Invocation, NotRunReason, RunContext, RunState, RunStatus, StepKey, StepResult,
    StepState, StepStatus,
};
use pero_contracts::workflow::{SecretName, Workflow};
use pero_contracts::{Duration, StepId, Timestamp};
use pero_state::{HistoryStore, RunStore, WorkflowStore};
use pero_wrapper::WaitError;

use crate::attempt::{ensure_output_dir, open, record_lost, record_result, record_start_failure};
use crate::engine::Engine;
use crate::environment::{close_environment, error_line, is_reserved, step_environment};
use crate::error::{DETAIL_BAD_RESULT, DETAIL_NO_RESULT, RunError, StepStartError};
use crate::gate::Gate;
use crate::launch::{StartedAttempt, StepLaunch, StepLauncher};
use crate::pending::Pending;
use crate::retry::retry_at;

/// What a run task starts with: the documents that `create_run` was given.
pub(crate) struct Plan {
    pub(crate) run: RunRef,
    /// The workflow of the run. Its steps are in the order of `steps`.
    pub(crate) workflow: Workflow,
    pub(crate) context: RunContext,
    pub(crate) state: RunState,
    /// The state of every step, in the order of the workflow file.
    pub(crate) steps: Vec<StepState>,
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
}

/// Who needs whom, by the place of a step in the file.
struct Graph {
    /// For every step, the steps that name it in their `needs`, in the order of the file.
    dependents: Vec<Vec<usize>>,
    /// For every step, how many of the steps it needs have not succeeded yet. A step that
    /// needs a step the workflow does not have never comes to 0.
    unmet: Vec<usize>,
}

impl Graph {
    fn new(workflow: &Workflow) -> Graph {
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
                if let Some(count) = unmet.get_mut(index) {
                    *count += 1;
                }
                if let Some(list) = place(needed).and_then(|needed| dependents.get_mut(needed)) {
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

struct Driver<S, P, L, G: Gate, H> {
    engine: Engine<S, P, L, G, H>,
    run: RunRef,
    workflow: Workflow,
    context: RunContext,
    state: RunState,
    steps: Vec<StepState>,
    /// The states of the entries that this run task has started, in the order of their
    /// first start.
    entries: Vec<StepState>,
    graph: Graph,
    pending: Pending<Arrival<G::StepPermit>>,
    /// A step of the run is lost: nothing new starts.
    needs_attention: bool,
    /// The first failure of the engine itself: nothing new starts and nothing is finished.
    broken: Option<RunError>,
}

/// Drives one run to the moment the engine stops driving it, and answers with the status
/// that it left.
pub(crate) async fn drive<S, P, L, G, H>(
    engine: Engine<S, P, L, G, H>,
    plan: Plan,
) -> Result<RunStatus, RunError>
where
    S: RunStore + WorkflowStore + 'static,
    P: SecretProvider + 'static,
    L: StepLauncher + 'static,
    G: Gate + 'static,
    H: HistoryStore + 'static,
{
    let graph = Graph::new(&plan.workflow);
    let driver = Driver {
        engine,
        run: plan.run,
        workflow: plan.workflow,
        context: plan.context,
        state: plan.state,
        steps: plan.steps,
        entries: Vec::new(),
        graph,
        pending: Pending::new(),
        needs_attention: false,
        broken: None,
    };

    // The run permit is held until this function returns, whatever the answer is.
    let _run_permit = driver.engine.gate.run(&driver.run, &driver.workflow).await;
    driver.run_admitted().await
}

impl<S, P, L, G, H> Driver<S, P, L, G, H>
where
    S: RunStore + WorkflowStore + 'static,
    P: SecretProvider + 'static,
    L: StepLauncher + 'static,
    G: Gate + 'static,
    H: HistoryStore + 'static,
{
    async fn run_admitted(mut self) -> Result<RunStatus, RunError> {
        self.state.status = RunStatus::Running;
        if self.write_run().await {
            let ready: Vec<usize> = (0..self.steps.len())
                .filter(|index| self.is_ready(*index))
                .collect();
            self.request(&ready);
        }

        while !self.pending.is_empty() {
            let mut permits = Vec::new();
            let mut due = Vec::new();
            // The ends of attempts first, in the order in which their attempts were started;
            // then the retries that are due, and then the permits, both in the order of the
            // file.
            for arrival in self.pending.ready().await {
                match arrival {
                    Arrival::Permit { index, permit } => permits.push((index, permit)),
                    Arrival::End {
                        index,
                        number,
                        waited,
                        permit,
                    } => self.end_attempt(index, number, waited, permit).await,
                    Arrival::Due { index } => due.push(index),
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
                }
            }
        }
        self.finish().await
    }

    /// Whether the run starts nothing more.
    fn halted(&self) -> bool {
        self.needs_attention || self.broken.is_some()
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

    /// Writes the run state. A refusal breaks the run; the answer says whether it was written.
    async fn write_run(&mut self) -> bool {
        match self.engine.store.write_run_state(&self.state).await {
            Ok(()) => true,
            Err(source) => {
                self.break_run(RunError::WriteRunState {
                    run: self.run.clone(),
                    source: Box::new(source),
                });
                false
            }
        }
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
            timeout: settings.timeout,
            grace: settings.grace,
            told: None,
        };
        let (launch, invocation) = match self.prepare(&command, number).await {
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

    /// The five checks of a start, in their order, and what a launch needs when all pass.
    /// The command is a step or an entry of a close: the sequence is the same.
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

    /// The end sequence of an attempt whose wrapper has ended: the result is read once and
    /// decides.
    async fn end_attempt(
        &mut self,
        index: usize,
        number: u32,
        waited: Result<ExitStatus, WaitError>,
        permit: G::StepPermit,
    ) {
        let Some(key) = self.steps.get(index).map(|state| state.step.clone()) else {
            return;
        };
        if let Err(error) = waited {
            log::warn!(
                "run {} of the workflow {} in the space {}, step {key}, attempt {number}: the wait for the wrapper failed, the result decides: {}",
                self.run.run_id,
                self.run.workflow,
                self.run.space,
                error_line(&error)
            );
        }

        let read = self.engine.store.step_result(&self.run, &key, number).await;
        let found_at = self.engine.clock.now();
        let status = record_end(
            self.steps.get_mut(index),
            number,
            read.map_err(|error| error_line(&error)),
            found_at,
        );
        if let Some(state) = self.steps.get_mut(index) {
            state.status = status;
        }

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
                let written = self.write_step(index).await;
                drop(permit);
                if written && self.broken.is_none() && !self.needs_attention {
                    self.needs_attention = true;
                    self.state.status = RunStatus::NeedsAttention;
                    self.write_run().await;
                    self.pending.drop_requests();
                }
            }
            _ => self.attempt_failed(index, permit).await,
        }
    }

    /// The one write for an attempt that has ended with a reason, with the retry decision
    /// in it: the step waits for its retry, or it has failed for good.
    ///
    /// The decision looks at the step state and the settings of the step and at nothing
    /// else, so the document is the same in a run that starts nothing more. Such a run only
    /// holds no wait for the step.
    async fn attempt_failed(&mut self, index: usize, permit: G::StepPermit) {
        let retry_at = match (self.steps.get(index), self.workflow.steps.get(index)) {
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
        // The one sleep of the step. It is dropped with the requests of the run.
        let sleep = self.engine.clock.sleep_until(retry_at);
        self.pending.wait(async move {
            sleep.await;
            Arrival::Due { index }
        });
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
    /// of the run task. A broken run has no close.
    async fn finish(mut self) -> Result<RunStatus, RunError> {
        if let Some(error) = self.broken.take() {
            return Err(error);
        }
        if self.needs_attention {
            // The status is on disk since the step was lost. Nothing is finished here.
            self.close(RunStatus::NeedsAttention).await;
            if let Some(error) = self.broken.take() {
                return Err(error);
            }
            return Ok(RunStatus::NeedsAttention);
        }
        let stuck = self.steps.iter().any(|state| {
            !matches!(
                state.status,
                StepStatus::Success | StepStatus::Failed | StepStatus::NotRun
            )
        });
        if stuck {
            self.break_run(RunError::Stuck {
                run: self.run.clone(),
            });
        } else {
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
            if self.broken.is_none() {
                self.state.status = verdict;
                self.state.ended_at = Some(self.engine.clock.now());
                self.write_run().await;
            }
        }
        if let Some(error) = self.broken.take() {
            return Err(error);
        }
        log::info!(
            "run {} of the workflow {} in the space {}: ended as {}",
            self.run.run_id,
            self.run.workflow,
            self.run.space,
            self.state.status
        );
        Ok(self.state.status)
    }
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
