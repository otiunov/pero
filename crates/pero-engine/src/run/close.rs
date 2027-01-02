//! The close of a run: the hooks and the notification, when nothing of the steps runs or
//! waits any more.
//!
//! A close is one straight sequence inside the run task. Its commands, the entries, run
//! one at a time: an entry starts only when the end of the entry before it is written. An
//! entry is an attempt like that of a step, with the same start and the same end, but
//! nothing follows from its end: it is not retried, it marks nothing, and it changes
//! neither the verdict nor the status of the run. Only a failure of the engine itself ends
//! a close early: a refused write, or an entry without a result whose wrapper was not seen
//! to end before a run would be finished.

use pero_config::SecretProvider;
use pero_contracts::state::{CommandList, RunStatus, StateFile, StepKey, StepState, StepStatus};
use pero_contracts::workflow::{DEFAULT_GRACE, Hook};
use pero_state::{HistoryStore, RunStore, WorkflowStore};

use std::rc::Rc;

use super::{
    Command, Driver, Loss, Target, Told, entry_is_due, list_has_fired, record_end,
    record_stopped_early, stopped_early, unless_requested,
};
use crate::attempt::{open, record_start_failure};
use crate::checker::ResultChecker;
use crate::environment::error_line;
use crate::error::{RunError, StepStartError};
use crate::gate::Gate;
use crate::launch::{StartedAttempt, StepLauncher};
use crate::notify::{
    Health, LookAhead, LookBack, NOTIFY_LOOK_BACK, NotifyEvent, failed_step, look_ahead, look_back,
    notify_event,
};

impl<S, P, L, G, H, C> Driver<S, P, L, G, H, C>
where
    S: RunStore + WorkflowStore + 'static,
    P: SecretProvider + 'static,
    L: StepLauncher + 'static,
    G: Gate + 'static,
    H: HistoryStore + 'static,
    C: ResultChecker + 'static,
{
    /// Runs the close of a run that is at rest. `status` is the verdict, `success` or
    /// `failed`, in the close before the finished write, and `needs_attention` in the close
    /// of a run that has a lost step. A close without an entry does nothing at all.
    pub(super) async fn close(&mut self, status: RunStatus) {
        let Some(now) = Health::of(status) else {
            return;
        };
        // The hooks of this close, in their order. `always` belongs to the end of a run,
        // and a run that needs attention has not ended.
        let hooks: Vec<(CommandList, Vec<Hook>)> = match status {
            RunStatus::Success => vec![
                (CommandList::OnSuccess, self.workflow.on_success.clone()),
                (CommandList::Always, self.workflow.always.clone()),
            ],
            RunStatus::Failed => vec![
                (CommandList::OnFailure, self.workflow.on_failure.clone()),
                (CommandList::Always, self.workflow.always.clone()),
            ],
            _ => vec![(CommandList::OnFailure, self.workflow.on_failure.clone())],
        };
        let failed_step = failed_step(&self.steps);
        for (list, commands) in hooks {
            let told = Told {
                list,
                status,
                failed_step: failed_step.clone(),
            };
            if !self.run_list(&commands, &told).await {
                return;
            }
        }

        // The notification comes last. Its list is read now, from the space as the engine
        // holds it; an empty list asks the history nothing.
        let event = NotifyEvent::of(now);
        let commands = self.notify_list(event);
        if commands.is_empty() {
            return;
        }
        let list = event.list();
        let told = Told {
            list,
            status,
            failed_step,
        };
        // An entry of the list has a state: an earlier daemon decided that the event
        // fires. The decision stands, the entries that are due run, and the history is
        // not read.
        if list_has_fired(&self.entries, list) {
            self.run_list(&commands, &told).await;
            return;
        }
        // A run that was found at rest in needs attention is not decided again: only the
        // run task that brought the run to its attention close decides.
        if status == RunStatus::NeedsAttention && !self.brought {
            return;
        }
        // A run that was resumed said `failing` itself when it needed attention: that is
        // the state before, and no look-back is made. So a close that says `failing` again
        // fires nothing, and one that says `ok` fires `recovered` unless a later run of the
        // workflow has spoken since.
        if self.resumes > 0 {
            if now == Health::Failing || !self.recovers().await {
                return;
            }
            self.log_fires(list, commands.len());
            self.run_list(&commands, &told).await;
            return;
        }
        // One look-back for the close, whatever the number of commands.
        let before = match look_back(self.engine.history.as_ref(), &self.run).await {
            LookBack::Before(before) => before,
            LookBack::Bound => {
                log::warn!(
                    "run {} of the workflow {} in the space {}: no earlier run with an outcome within {NOTIFY_LOOK_BACK} pages of the run history, the notification is decided as for a first run",
                    self.run.run_id,
                    self.run.workflow,
                    self.run.space
                );
                None
            }
            LookBack::Failed(error) => {
                log::warn!(
                    "run {} of the workflow {} in the space {}: cannot read the run history, the notification is decided as for a first run: {}",
                    self.run.run_id,
                    self.run.workflow,
                    self.run.space,
                    error_line(&error)
                );
                None
            }
        };
        if notify_event(before, now) != Some(event) {
            return;
        }
        self.log_fires(list, commands.len());
        self.run_list(&commands, &told).await;
    }

    /// The one line of the log for a notification that fires.
    fn log_fires(&self, list: CommandList, commands: usize) {
        log::info!(
            "run {} of the workflow {} in the space {}: the notification {list} fires with {commands} commands",
            self.run.run_id,
            self.run.workflow,
            self.run.space
        );
    }

    /// Whether a resumed run that succeeded tells a recovery: the one look ahead of its
    /// close. What is not known never claims a recovery.
    async fn recovers(&self) -> bool {
        match look_ahead(self.engine.history.as_ref(), &self.run).await {
            LookAhead::Recovered => true,
            LookAhead::Spoken(later) => {
                log::info!(
                    "run {} of the workflow {} in the space {}: the later run {} has an outcome, the notification of the recovery does not fire",
                    self.run.run_id,
                    self.run.workflow,
                    self.run.space,
                    later.run_id
                );
                false
            }
            LookAhead::Bound => {
                log::warn!(
                    "run {} of the workflow {} in the space {}: more than {NOTIFY_LOOK_BACK} pages of the run history hold later runs without an outcome, the notification of the recovery does not fire",
                    self.run.run_id,
                    self.run.workflow,
                    self.run.space
                );
                false
            }
            LookAhead::Failed(error) => {
                log::warn!(
                    "run {} of the workflow {} in the space {}: cannot read the run history, the notification of the recovery does not fire: {}",
                    self.run.run_id,
                    self.run.workflow,
                    self.run.space,
                    error_line(&error)
                );
                false
            }
        }
    }

    /// The cancel close: the entries of `always` that are due, told that the run is
    /// cancelled, when nothing of the run runs, is watched or is left to settle. It is the
    /// one close that a cancelling run task begins. A run whose space is not configured
    /// has none: an entry needs the apps roots of its space.
    pub(super) async fn close_cancelled(&mut self) {
        if self.engine.spaces.get(&self.run.space).is_none() {
            return;
        }
        let told = Told {
            list: CommandList::Always,
            status: RunStatus::Cancelled,
            failed_step: failed_step(&self.steps),
        };
        let commands = self.workflow.always.clone();
        self.run_list(&commands, &told).await;
    }

    /// Whether the request cuts this close short: the state of the run holds it, and the
    /// close is not the cancel close, which the request began.
    fn cut_short(&self, told: &Told) -> bool {
        told.status != RunStatus::Cancelled && self.shared.requested()
    }

    /// Runs the entries of one list that are due, from the index 0, one after the other.
    /// An entry that has an attempt is passed over: it started in an earlier daemon, and
    /// no entry is started twice, but for an entry of `on_failure` of a run that was
    /// resumed, which runs once more for every resume. The answer is `false` when the run is broken or the
    /// request has cut the close short: nothing more starts then.
    async fn run_list(&mut self, commands: &[Hook], told: &Told) -> bool {
        for (index, hook) in (0u32..).zip(commands) {
            if self.broken.is_some() || self.cut_short(told) {
                return false;
            }
            let key = StepKey::Entry {
                list: told.list,
                index,
            };
            if entry_is_due(&self.entries, &key, self.resumes) {
                self.run_entry(key, hook, told).await;
            }
        }
        self.broken.is_none() && !self.cut_short(told)
    }

    /// One entry from the request to the gate to the write of its end.
    ///
    /// In a close that a cancel can cut short, the requests are looked at while the entry
    /// waits for its permit, when the permit is there, once inside its start sequence, and
    /// while it waits for its wrapper. An entry of the cancel close is stopped by nothing.
    async fn run_entry(&mut self, key: StepKey, hook: &Hook, told: &Told) {
        if told.list == CommandList::OnFailure {
            self.brought = true;
        }
        let gate = Rc::clone(&self.engine.gate);
        let shared = Rc::clone(&self.shared);
        // Dropped when this function returns: after the last write of the entry.
        let _permit = if told.status == RunStatus::Cancelled {
            gate.step(&self.run, &key, None).await
        } else {
            // A request ends the wait, and nothing is written for the entry.
            let Some(permit) = unless_requested(&shared, gate.step(&self.run, &key, None)).await
            else {
                return;
            };
            permit
        };
        // The look of an entry, when its permit is there and before its first write.
        if self.cut_short(told) {
            return;
        }

        // An entry gets its first state when it starts, unless an earlier daemon wrote it
        // and did not get to the start: the first write creates its folder.
        let place = match self.entries.iter().position(|state| state.step == key) {
            Some(place) => place,
            None => {
                self.entries.push(StepState {
                    format: StepState::FORMAT,
                    run_id: self.run.run_id.clone(),
                    step: key.clone(),
                    status: StepStatus::Waiting,
                    not_run: None,
                    reused_from: None,
                    retry_at: None,
                    invocation: None,
                    attempts: Vec::new(),
                });
                let place = self.entries.len() - 1;
                if !self.write_entry(place).await {
                    return;
                }
                place
            }
        };
        let attempts = self
            .entries
            .get(place)
            .map_or(0, |state| state.attempts.len());
        let number = u32::try_from(attempts).unwrap_or(u32::MAX - 1) + 1;
        let started_at = self.engine.clock.now();

        let command = Command {
            key: &key,
            run: &hook.run,
            workdir: hook.workdir.as_deref(),
            secrets: &hook.secrets,
            needs: &[],
            timeout: self.workflow.hook_timeout(hook),
            grace: DEFAULT_GRACE,
            told: Some(told),
        };
        let prepared = self.prepare(&command, number).await;
        // The look inside the start sequence: with the request the start ends here, also
        // when a lookup failed. The entry keeps its first state, `waiting` with no attempt.
        if self.cut_short(told) {
            return;
        }
        let (launch, invocation) = match prepared {
            Ok(prepared) => prepared,
            Err(error) => {
                // No invocation is written: the attempt never came to a launch.
                if let Some(state) = self.entries.get_mut(place) {
                    let mut attempt = open(number, started_at);
                    record_start_failure(&mut attempt, error_line(&error));
                    state.attempts.push(attempt);
                }
                self.end_entry(place, StepStatus::Failed).await;
                return;
            }
        };

        if let Some(state) = self.entries.get_mut(place) {
            state.status = StepStatus::Running;
            state.invocation = Some(invocation);
            state.attempts.push(open(number, started_at));
        }
        // The state with the open attempt is on disk before the launcher is called.
        if !self.write_entry(place).await {
            return;
        }

        let started = match self.engine.launcher.start(launch).await {
            Ok(started) => started,
            Err(source) => {
                let error = StepStartError::Launch(Box::new(source));
                if let Some(attempt) = self
                    .entries
                    .get_mut(place)
                    .and_then(|state| state.attempts.last_mut())
                {
                    record_start_failure(attempt, error_line(&error));
                }
                self.end_entry(place, StepStatus::Failed).await;
                return;
            }
        };

        if let Some(process) = started.process()
            && let Some(attempt) = self
                .entries
                .get_mut(place)
                .and_then(|state| state.attempts.last_mut())
        {
            attempt.process = Some(process.clone());
            // A refusal breaks the run; the entry runs all the same and is awaited, and
            // the write of its end is tried.
            self.write_entry(place).await;
        }

        // The stop handle is kept until the end of the entry is recorded. A request that
        // is found while the entry runs makes the cancel turn, which calls the handle; the
        // wrapper is then awaited to its end all the same.
        let target = Target::Entry(place);
        self.stoppers.push((target, started.stopper()));
        let wait = started.wait();
        tokio::pin!(wait);
        let waited = if told.status == RunStatus::Cancelled {
            wait.await
        } else {
            match unless_requested(&shared, &mut wait).await {
                Some(waited) => waited,
                None => {
                    self.look().await;
                    wait.await
                }
            }
        };
        self.stoppers.retain(|(place, _)| *place != target);
        if let Err(error) = &waited {
            log::warn!(
                "run {} of the workflow {} in the space {}, step {key}, attempt {number}: the wait for the wrapper failed, the result decides: {}",
                self.run.run_id,
                self.run.workflow,
                self.run.space,
                error_line(error)
            );
        }
        // The result is read once and decides.
        let read = self.engine.store.step_result(&self.run, &key, number).await;
        let found_at = self.engine.clock.now();
        let early = stopped_early(self.stop_called.contains(&target), Some(&waited), &read);
        let status = if early {
            record_stopped_early(self.entries.get_mut(place), number, found_at)
        } else {
            record_end(
                self.entries.get_mut(place),
                number,
                read.map_err(|error| error_line(&error)),
                found_at,
            )
        };
        if status == StepStatus::Lost {
            let loss = if waited.is_ok() {
                Loss::AfterWait
            } else {
                Loss::AfterFailedWait
            };
            self.note_loss(&key, loss);
        }
        self.end_entry(place, status).await;

        // Without a result and without an end of the wrapper that was seen, the wrapper
        // may still write: a run must not be finished over it. A run that needs attention
        // is not finished here, so its close goes on, unless the run is being cancelled:
        // that run is about to be finished.
        if status == StepStatus::Lost
            && waited.is_err()
            && (told.status != RunStatus::NeedsAttention || self.shared.requested())
        {
            self.break_run(RunError::Unsettled {
                run: self.run.clone(),
                step: key,
            });
        }
    }

    /// Writes the end of an entry, once, and logs an attempt that ended with a reason.
    /// Nothing else follows from the end of an entry.
    pub(super) async fn end_entry(&mut self, place: usize, status: StepStatus) {
        self.brought = true;
        let Some(state) = self.entries.get_mut(place) else {
            return;
        };
        state.status = status;
        if let Some(attempt) = state.attempts.last()
            && let Some(reason) = attempt.reason
        {
            // The reason only: the detail of the attempt stays in its state.
            log::warn!(
                "run {} of the workflow {} in the space {}, step {}, attempt {}: ended with the reason {reason}",
                self.run.run_id,
                self.run.workflow,
                self.run.space,
                state.step,
                attempt.number
            );
        }
        self.write_entry(place).await;
    }

    /// Writes the state of one entry. A refusal breaks the run; the answer says whether it
    /// was written.
    async fn write_entry(&mut self, place: usize) -> bool {
        let Some(state) = self.entries.get(place) else {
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
}
