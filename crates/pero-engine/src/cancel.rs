//! The cancel of a run: the request in the run state, and who acts on it.
//!
//! `cancel` records the request and answers. For a run that a run task drives it writes
//! the request into the one run state that the engine holds for the run, and the run task
//! does the rest at its next turn. A run that no run task drives is taken by `cancel`
//! itself and gets a run task that cancels it. When the workflow copy or the step states
//! of such a run cannot be taken up, the run is given up: the processes that its step
//! states name are asked to stop, and the run state is written as cancelled at once.
//!
//! `cancel` stops nothing, marks nothing and writes no step state, and it waits for no
//! step, no hook and not for the end of the run.

use std::any::Any;

use pero_config::SecretProvider;
use pero_contracts::api::{RunRef, RunSummary};
use pero_contracts::state::{
    Actor, CommandList, FailureReason, RunContext, RunRequest, RunRequestKind, RunState, RunStatus,
    StepKey, StepState,
};
use pero_contracts::workflow::Workflow;
use pero_state::{HistoryStore, RunStore, Take, WorkflowStore, WriteStateError};

use crate::adopt::{first_unusable, sorted};
use crate::checker::ResultChecker;
use crate::engine::{Engine, StartedRun};
use crate::environment::{error_line, one_line};
use crate::error::CancelError;
use crate::gate::Gate;
use crate::held::{Found, Hold, Shared, has_cancel_request};
use crate::launch::StepLauncher;
use crate::run::Plan;

/// What `Engine::cancel` did.
#[derive(Debug)]
pub enum Cancel {
    /// A run task of this engine drives the run. The request is in the run state, and the
    /// run task acts on it.
    Requested(RunSummary),
    /// No run task drove the run: it rested in needs attention, or the engine did not hold
    /// it. The request is in the run state, and the run has a run task that cancels it.
    Driven(StartedRun),
    /// The documents of the run could not be taken up. The run state was written as
    /// cancelled, and nothing drives the run.
    GivenUp(RunSummary),
}

impl Cancel {
    /// The run as it is after the command.
    pub fn summary(&self) -> &RunSummary {
        match self {
            Cancel::Requested(summary) | Cancel::GivenUp(summary) => summary,
            Cancel::Driven(started) => started.summary(),
        }
    }
}

/// The documents of a run that a run task needs beside the run state and the context.
pub(crate) enum Documents {
    /// The workflow of the run, the states of its steps in the order of the file and the
    /// states of its entries in the order of their keys.
    Usable {
        workflow: Box<Workflow>,
        steps: Vec<StepState>,
        entries: Vec<StepState>,
    },
    /// The workflow copy or the step states cannot be taken up. `states` are the step
    /// states as the store answered them; none when it answered an error.
    Unusable {
        reason: String,
        states: Vec<StepState>,
    },
}

/// What `cancel` made of a run that no run task drove.
enum Taken {
    /// The documents for a run task, and the run as it is with the request.
    Usable(Box<Plan>, RunSummary),
    /// The run was written as cancelled.
    GivenUp(RunSummary),
}

/// Whether a run with this status is finished.
fn is_finished(status: RunStatus) -> bool {
    matches!(
        status,
        RunStatus::Success | RunStatus::Failed | RunStatus::Cancelled
    )
}

impl<S, P, L, G, H, C> Engine<S, P, L, G, H, C>
where
    S: RunStore + WorkflowStore + 'static,
    P: SecretProvider + 'static,
    L: StepLauncher + 'static,
    G: Gate + 'static,
    H: HistoryStore + 'static,
    C: ResultChecker + 'static,
{
    /// Records the cancel request of a run and sees to it that the run is cancelled. Must be
    /// called on the local runtime. It answers when the request is recorded, and waits for
    /// no step, no hook and not for the end of the run.
    pub async fn cancel(&self, run: &RunRef, by: Actor) -> Result<Cancel, CancelError> {
        loop {
            match self.held.find(run) {
                Found::Driven(shared) => {
                    if let Some(answer) = self.record(run, &shared, &by).await {
                        return answer;
                    }
                    // The run task took its last look before this call had the order of
                    // the writes: the list says by now where the run is.
                }
                // An `adopt` or another `cancel` reads the documents of the run. It answers
                // after its store calls, and the list changes then.
                Found::TakingUp => self.held.changed().await,
                Found::Resting => {
                    if let Some((hold, permit)) = Hold::take_back(&self.held, run) {
                        return self.take(run, by, hold, Some(permit)).await;
                    }
                }
                Found::Absent => {
                    // The run is noted as being taken up before anything is awaited.
                    if let Some(hold) = Hold::take(&self.held, run) {
                        return self.take(run, by, hold, None).await;
                    }
                }
            }
        }
    }

    /// Records the request of a driven run in the run state that the run task shares.
    /// `None`: the run task has taken its last look, and the list is looked at again.
    async fn record(
        &self,
        run: &RunRef,
        shared: &Shared,
        by: &Actor,
    ) -> Option<Result<Cancel, CancelError>> {
        // The order of the writes: a write of the run state of this run that is under way
        // ends first. Nothing but the one write of the store is awaited under it.
        let mut state = shared.state.lock().await;
        if shared.ended() {
            return None;
        }
        if has_cancel_request(&state) {
            let summary = RunSummary::new(&state, &shared.context);
            return Some(Ok(Cancel::Requested(summary)));
        }
        let mut next = state.clone();
        next.requests.push(RunRequest {
            kind: RunRequestKind::Cancel,
            by: by.clone(),
            at: self.clock.now(),
        });
        if let Err(source) = self.store.write_run_state(&next).await {
            // The state that the engine holds has no request, and the run task is not told.
            return Some(Err(CancelError::Write {
                run: run.clone(),
                source: Box::new(source),
            }));
        }
        *state = next;
        shared.note_request();
        log_request(run, by);
        let summary = RunSummary::new(&state, &shared.context);
        Some(Ok(Cancel::Requested(summary)))
    }

    /// Takes a run that no run task drives. `kept` is the run permit of a run that rested.
    async fn take(
        &self,
        run: &RunRef,
        by: Actor,
        hold: Hold,
        kept: Option<Box<dyn Any>>,
    ) -> Result<Cancel, CancelError> {
        match self.taken(run, by).await {
            Ok(Taken::Usable(plan, summary)) => {
                let task = self.spawn(*plan, Some(hold), kept);
                Ok(Cancel::Driven(StartedRun { summary, task }))
            }
            Ok(Taken::GivenUp(summary)) => {
                // The run permit of a run that rested goes back after the write, and then
                // the run leaves the list.
                drop(kept);
                drop(hold);
                Ok(Cancel::GivenUp(summary))
            }
            Err(error) => {
                match kept {
                    // A run that rested rests again, with its run permit.
                    Some(permit) if !matches!(error, CancelError::Finished { .. }) => {
                        hold.rest(permit);
                    }
                    kept => {
                        drop(kept);
                        drop(hold);
                    }
                }
                Err(error)
            }
        }
    }

    /// The store calls of a `cancel` that takes a run, in their order, each at most once.
    async fn taken(&self, run: &RunRef, by: Actor) -> Result<Taken, CancelError> {
        let active = match self.store.take_run(run).await {
            Ok(Take::Taken | Take::Owned) => true,
            Ok(Take::NotActive) => false,
            Ok(Take::Leftover) => return Err(CancelError::NotFound { run: run.clone() }),
            Err(source) => {
                return Err(CancelError::Take {
                    run: run.clone(),
                    source: Box::new(source),
                });
            }
        };

        let read = |source| CancelError::Read {
            run: run.clone(),
            source: Box::new(source),
        };
        let mut state = match (self.store.run_state(run).await.map_err(read)?, active) {
            (Some(state), true) => state,
            (None, true) => return Err(CancelError::NoRunState { run: run.clone() }),
            (None, false) => return Err(CancelError::NotFound { run: run.clone() }),
            (Some(state), false) if is_finished(state.status) => {
                return Err(CancelError::Finished {
                    run: run.clone(),
                    status: state.status,
                });
            }
            (Some(state), false) => {
                return Err(CancelError::NotActive {
                    run: run.clone(),
                    status: state.status,
                });
            }
        };

        // A finished run that kept its marker loses it, as at an adoption.
        if is_finished(state.status) {
            return Err(match self.store.write_run_state(&state).await {
                Ok(()) => CancelError::Finished {
                    run: run.clone(),
                    status: state.status,
                },
                Err(source) => CancelError::Write {
                    run: run.clone(),
                    source: Box::new(source),
                },
            });
        }

        let Some(context) = self.store.run_context(run).await.map_err(read)? else {
            return Err(CancelError::NoContext { run: run.clone() });
        };

        if !has_cancel_request(&state) {
            let mut next = state.clone();
            next.requests.push(RunRequest {
                kind: RunRequestKind::Cancel,
                by: by.clone(),
                at: self.clock.now(),
            });
            if let Err(source) = self.store.write_run_state(&next).await {
                return Err(CancelError::Write {
                    run: run.clone(),
                    source: Box::new(source),
                });
            }
            state = next;
            log_request(run, &by);
        }

        match self.documents(run, &context).await {
            Documents::Usable {
                workflow,
                steps,
                entries,
            } => {
                let summary = RunSummary::new(&state, &context);
                let plan = Plan {
                    run: run.clone(),
                    workflow: *workflow,
                    context,
                    state,
                    steps,
                    entries,
                };
                Ok(Taken::Usable(Box::new(plan), summary))
            }
            Documents::Unusable { reason, states } => {
                match self.give_up(run, state, &states, &reason).await {
                    Ok(state) => Ok(Taken::GivenUp(RunSummary::new(&state, &context))),
                    Err(source) => Err(CancelError::Write {
                        run: run.clone(),
                        source: Box::new(source),
                    }),
                }
            }
        }
    }

    /// Reads the workflow copy and the step states of a run that has the request, both
    /// once, and says whether a run task can take them up.
    pub(crate) async fn documents(&self, run: &RunRef, context: &RunContext) -> Documents {
        let workflow = match self.store.workflow_copy(context).await {
            Ok(bytes) => pero_workflow::check_bytes(&bytes)
                .result
                .map_err(|error| format!("the workflow copy is not valid: {}", error_line(&error))),
            Err(error) => Err(format!(
                "cannot read the workflow copy: {}",
                error_line(&error)
            )),
        };
        let states = match self.store.step_states(run).await {
            Ok(states) => states,
            Err(error) => {
                // The first reason is named; nothing can be asked to stop.
                let reason = workflow.err().unwrap_or_else(|| {
                    format!("cannot read the step states: {}", error_line(&error))
                });
                return Documents::Unusable {
                    reason,
                    states: Vec::new(),
                };
            }
        };
        let workflow = match workflow {
            Ok(workflow) => workflow,
            Err(reason) => return Documents::Unusable { reason, states },
        };
        if let Some(step) = first_unusable(&workflow, &states) {
            return Documents::Unusable {
                reason: format!("the state of the step {step} cannot be taken up"),
                states,
            };
        }
        let (steps, entries) = sorted(&workflow, states);
        Documents::Usable {
            workflow: Box::new(workflow),
            steps,
            entries,
        }
    }

    /// Gives a run up: every process that its step states name for an open or a lost last
    /// attempt is asked to stop, once, and the run state is written as cancelled, which
    /// removes the marker. No step state is written, and nothing waits for the processes.
    /// An entry of `always` is passed over: no such entry is asked to stop through its
    /// process. The answer is the state that was written.
    pub(crate) async fn give_up(
        &self,
        run: &RunRef,
        mut state: RunState,
        states: &[StepState],
        reason: &str,
    ) -> Result<RunState, WriteStateError> {
        log::warn!(
            "run {} of the workflow {} in the space {} is given up and written as cancelled: {reason}",
            run.run_id,
            run.workflow,
            run.space
        );
        for step in states {
            if matches!(
                step.step,
                StepKey::Entry {
                    list: CommandList::Always,
                    ..
                }
            ) {
                continue;
            }
            let Some(attempt) = step.attempts.last() else {
                continue;
            };
            if attempt.ended_at.is_some() && attempt.reason != Some(FailureReason::Lost) {
                continue;
            }
            let Some(process) = &attempt.process else {
                continue;
            };
            if let Err(error) = self.launcher.request_stop(process) {
                log::warn!(
                    "run {} of the workflow {} in the space {}, step {}: the stop request failed: {}",
                    run.run_id,
                    run.workflow,
                    run.space,
                    step.step,
                    error_line(&error)
                );
            }
        }
        state.status = RunStatus::Cancelled;
        state.ended_at = Some(self.clock.now());
        self.store.write_run_state(&state).await?;
        Ok(state)
    }
}

/// The one line of the log for a request that is recorded.
fn log_request(run: &RunRef, by: &Actor) {
    let who = match by {
        Actor::Daemon => "the daemon".to_owned(),
        Actor::User { name } => format!("the user {}", one_line(name)),
    };
    log::info!(
        "run {} of the workflow {} in the space {}: the cancel was requested by {who}",
        run.run_id,
        run.workflow,
        run.space
    );
}
