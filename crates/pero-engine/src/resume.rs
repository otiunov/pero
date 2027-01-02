//! The resume of a run that needs attention: its lost steps start again as new attempts, on
//! the word of the caller.
//!
//! `resume` takes a run that no run task drives: one that rests in the list of the engine,
//! or one that needs attention on disk and that the engine does not hold. It asks the
//! launcher whether the wrapper of each lost attempt still runs, and refuses when one does.
//! Then it writes every lost step as a step that waits for its restart, and the run state
//! once, as `running` with the request that names the caller. The run task that it starts
//! is the run task of every run: it finds the steps waiting for a moment that has passed
//! and starts them.
//!
//! A run that a run task still drives is never resumed, so `resume` never writes through
//! the run state that a run task shares: of that state it only reads, under its lock, to
//! answer a refusal. Its one write of the run state goes to the store directly, while the
//! list notes the run as being taken up and no run task of the run exists.
//!
//! The work of a call is done in a task of its own, so a call that was polled once runs to
//! its end also when its future is dropped.

use std::any::Any;

use pero_config::SecretProvider;
use pero_contracts::api::{RunRef, RunSummary};
use pero_contracts::state::{Actor, RunRequest, RunRequestKind, RunStatus, StepState, StepStatus};
use pero_state::{HistoryStore, RunStore, Take, WorkflowStore};

use crate::adopt::{first_unusable, sorted};
use crate::checker::ResultChecker;
use crate::engine::{Engine, StartedRun};
use crate::environment::{error_line, one_line};
use crate::error::ResumeError;
use crate::gate::Gate;
use crate::held::{Found, Hold, Shared, has_cancel_request};
use crate::launch::StepLauncher;
use crate::run::Plan;

impl<S, P, L, G, H, C> Engine<S, P, L, G, H, C>
where
    S: RunStore + WorkflowStore + 'static,
    P: SecretProvider + 'static,
    L: StepLauncher + 'static,
    G: Gate + 'static,
    H: HistoryStore + 'static,
    C: ResultChecker + 'static,
{
    /// Resumes a run that needs attention: its lost steps start again as new attempts, on
    /// the responsibility of `by`. Must be called on the local runtime. It answers when the
    /// request is in the run state, and waits for no step, no hook and not for the end of
    /// the run. A call that was polled once runs to its end also when its future is dropped.
    pub async fn resume(&self, run: &RunRef, by: Actor) -> Result<StartedRun, ResumeError> {
        let engine = self.clone();
        let target = run.clone();
        let work = tokio::task::spawn_local(async move { engine.resume_run(&target, by).await });
        match work.await {
            Ok(answer) => answer,
            // The task panicked, or the runtime was shut down under it.
            Err(_) => Err(ResumeError::Gone { run: run.clone() }),
        }
    }

    /// The work of one call: where the run is in the list decides what is done.
    async fn resume_run(&self, run: &RunRef, by: Actor) -> Result<StartedRun, ResumeError> {
        loop {
            match self.held.find(run) {
                Found::Driven(shared) => {
                    if let Some(refusal) = refusal_of_driven(run, &shared).await {
                        return Err(refusal);
                    }
                    // The run task took its last look in the meantime: the list says by
                    // now where the run is.
                }
                // An `adopt`, a `cancel` or another `resume` reads the documents of the
                // run. It answers after its store calls, and the list changes then.
                Found::TakingUp => self.held.changed().await,
                Found::Resting => {
                    if let Some((hold, permit)) = Hold::take_back(&self.held, run) {
                        return self.resume_held(run, by, hold, Some(permit)).await;
                    }
                }
                Found::Absent => {
                    // The run is noted as being taken up before anything is awaited.
                    if let Some(hold) = Hold::take(&self.held, run) {
                        return self.resume_held(run, by, hold, None).await;
                    }
                }
            }
        }
    }

    /// Resumes a run that this call holds in the list. `kept` is the run permit of a run
    /// that rested.
    async fn resume_held(
        &self,
        run: &RunRef,
        by: Actor,
        hold: Hold,
        kept: Option<Box<dyn Any>>,
    ) -> Result<StartedRun, ResumeError> {
        match self.resumed_plan(run, by).await {
            // Nothing was awaited since the write of the run state: no other call sees
            // the run as being taken up with a state that already reads `running`.
            Ok(plan) => {
                let summary = RunSummary::new(&plan.state, &plan.context);
                let task = self.spawn(plan, Some(hold), kept);
                Ok(StartedRun { summary, task })
            }
            Err(error) => {
                match kept {
                    // A run that rested rests again, with its run permit, unless the store
                    // says that it is finished or does not exist.
                    Some(permit) if !leaves_the_list(&error) => hold.rest(permit),
                    kept => {
                        drop(kept);
                        drop(hold);
                    }
                }
                Err(error)
            }
        }
    }

    /// The take-up of a resume, in its order: the store calls, each at most once, the
    /// question about the lost attempts, and the writes. The answer holds the documents of
    /// the run as they are after the writes. Nothing is written before every read and
    /// every question has passed.
    async fn resumed_plan(&self, run: &RunRef, by: Actor) -> Result<Plan, ResumeError> {
        let active = match self.store.take_run(run).await {
            Ok(Take::Taken | Take::Owned) => true,
            Ok(Take::NotActive) => false,
            Ok(Take::Leftover) => return Err(ResumeError::NotFound { run: run.clone() }),
            Err(source) => {
                return Err(ResumeError::Take {
                    run: run.clone(),
                    source: Box::new(source),
                });
            }
        };

        let read = |source| ResumeError::Read {
            run: run.clone(),
            source: Box::new(source),
        };
        let mut state = match self.store.run_state(run).await.map_err(read)? {
            Some(state) => state,
            None if active => return Err(ResumeError::NoRunState { run: run.clone() }),
            None => return Err(ResumeError::NotFound { run: run.clone() }),
        };
        // The status and the request come before the marker and the space: a finished run
        // is answered so whatever else is wrong with it, and it is not written again.
        if state.status != RunStatus::NeedsAttention {
            return Err(ResumeError::NotWaiting {
                run: run.clone(),
                status: state.status,
            });
        }
        if has_cancel_request(&state) {
            return Err(ResumeError::CancelRequested { run: run.clone() });
        }
        if !active {
            return Err(ResumeError::NotActive { run: run.clone() });
        }
        if self.spaces.get(&run.space).is_none() {
            return Err(ResumeError::UnknownSpace { run: run.clone() });
        }

        let Some(context) = self.store.run_context(run).await.map_err(read)? else {
            return Err(ResumeError::NoContext { run: run.clone() });
        };
        let bytes = self.store.workflow_copy(&context).await.map_err(read)?;
        let workflow = match pero_workflow::check_bytes(&bytes).result {
            Ok(workflow) => workflow,
            Err(source) => {
                return Err(ResumeError::Workflow {
                    run: run.clone(),
                    source: Box::new(source),
                });
            }
        };
        let states = self.store.step_states(run).await.map_err(read)?;
        if let Some(step) = first_unusable(&workflow, &states) {
            return Err(ResumeError::StepState {
                run: run.clone(),
                step,
            });
        }
        let (mut steps, entries) = sorted(&workflow, states);

        // The question, before the first write, for the lost steps in the order of the
        // file. The first wrapper that lives refuses the call, and no later step is asked
        // about. An error means "unknown": the step starts again on the word of the caller.
        for step in steps.iter().filter(|step| step.status == StepStatus::Lost) {
            let Some(attempt) = step.attempts.last() else {
                continue;
            };
            let Some(process) = &attempt.process else {
                continue;
            };
            match self.launcher.is_alive(process) {
                Ok(false) => {}
                Ok(true) => {
                    if let Some(id) = step.step.as_step() {
                        return Err(ResumeError::StepAlive {
                            run: run.clone(),
                            step: id.clone(),
                        });
                    }
                }
                Err(error) => log::warn!(
                    "run {} of the workflow {} in the space {}, step {}, attempt {}: cannot ask whether the wrapper of the lost attempt still runs, the step starts again on the word of the caller: {}",
                    run.run_id,
                    run.workflow,
                    run.space,
                    step.step,
                    attempt.number,
                    error_line(&error)
                ),
            }
        }

        // The steps first, in the order of the file: a run that reads `running` never
        // holds a lost step that this call found.
        let write = |source| ResumeError::Write {
            run: run.clone(),
            source: Box::new(source),
        };
        for step in steps.iter_mut() {
            if step.status != StepStatus::Lost {
                continue;
            }
            let next = written_back(step);
            self.store
                .write_step_state(run, &next)
                .await
                .map_err(write)?;
            *step = next;
        }

        // Then the run state, once. The clock is read here and nowhere else in the call.
        let mut next = state.clone();
        next.status = RunStatus::Running;
        next.requests.push(RunRequest {
            kind: RunRequestKind::Resume,
            by: by.clone(),
            at: self.clock.now(),
        });
        self.store.write_run_state(&next).await.map_err(write)?;
        state = next;
        log_request(run, &by);

        Ok(Plan {
            run: run.clone(),
            workflow,
            context,
            state,
            steps,
            entries,
        })
    }
}

/// Why a run that a run task drives is not resumed. The run state that the engine holds is
/// read inside the order of the writes of the run: a write that is under way ends first.
/// `None`: the run task has taken its last look, and the list is looked at again.
async fn refusal_of_driven(run: &RunRef, shared: &Shared) -> Option<ResumeError> {
    let state = shared.state.lock().await;
    if shared.ended() {
        return None;
    }
    let run = run.clone();
    Some(if state.status != RunStatus::NeedsAttention {
        ResumeError::NotWaiting {
            run,
            status: state.status,
        }
    } else if has_cancel_request(&state) {
        ResumeError::CancelRequested { run }
    } else {
        ResumeError::NotAtRest { run }
    })
}

/// Whether a run that rested leaves the list after this answer: the store says that the
/// run does not exist, or that it is finished.
fn leaves_the_list(error: &ResumeError) -> bool {
    matches!(
        error,
        ResumeError::NotFound { .. }
            | ResumeError::NotWaiting {
                status: RunStatus::Success | RunStatus::Failed | RunStatus::Cancelled,
                ..
            }
    )
}

/// The state of a lost step as a resume writes it: the step waits for its restart, from
/// the moment at which its lost attempt ended, and everything else is as it was.
pub(crate) fn written_back(lost: &StepState) -> StepState {
    let mut next = lost.clone();
    next.status = StepStatus::WaitingForRetry;
    next.retry_at = lost.attempts.last().and_then(|attempt| attempt.ended_at);
    next
}

/// The one line of the log for a request that is recorded.
fn log_request(run: &RunRef, by: &Actor) {
    let who = match by {
        Actor::Daemon => "the daemon".to_owned(),
        Actor::User { name } => format!("the user {}", one_line(name)),
    };
    log::info!(
        "run {} of the workflow {} in the space {}: resumed by {who}",
        run.run_id,
        run.workflow,
        run.space
    );
}
