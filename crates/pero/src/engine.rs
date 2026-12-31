//! The run of the one step of a workflow, through the wrapper.
//!
//! A stub of task 020-skeleton: it is no interface. It runs one step once, enforces no
//! timeout and stops nothing. Task 200 builds the run engine (several steps, dependencies,
//! parameters, the context file), task 203 owns lost steps and the resume, and task 300
//! removes this module.

use std::collections::BTreeMap;
use std::error::Error;

use pero_contracts::state::{
    Attempt, Exit, FailureReason, Invocation, RunState, RunStatus, StateFile, StepKey, StepResult,
    StepState, StepStatus,
};
use pero_contracts::{RunId, SharedClock, Timestamp};
use pero_wrapper::{Launcher, StepStart};

use crate::chain;
use crate::store::{self, RunPaths, StoreError};

/// The number of the one attempt that the stub makes.
const ATTEMPT: u32 = 1;

/// What the run of a step needs beyond the run itself.
pub(crate) struct Engine {
    pub(crate) clock: SharedClock,
    pub(crate) launcher: Launcher,
    /// The apps root, as the setting gives it: the working directory of the step.
    pub(crate) apps_root: String,
    /// The `PATH` that a step gets.
    pub(crate) path: String,
    /// The host name, read at the start of the daemon.
    pub(crate) machine: String,
}

/// A run that was just created: its folder, the two state documents as they were written,
/// and the command of its one step.
pub(crate) struct NewRun {
    pub(crate) paths: RunPaths,
    pub(crate) run: RunState,
    pub(crate) step: StepState,
    pub(crate) command: String,
}

impl Engine {
    /// The task of one run. A failure is logged, ends this task and nothing else.
    pub(crate) async fn run(&self, new: NewRun) {
        let run_id = new.run.run_id.clone();
        if let Err(error) = self.run_step(new).await {
            log::error!("the run {run_id} was given up: {}", chain(&error));
        }
    }

    async fn run_step(&self, new: NewRun) -> Result<(), StoreError> {
        let NewRun {
            paths,
            mut run,
            mut step,
            command,
        } = new;
        let key = step.step.clone();
        let run_file = paths.run_file();
        let state_file = paths.step_state_file(&key);
        let result_file = paths.result_file(&key);

        run.status = RunStatus::Running;
        store::write_state(&run_file, &run)?;

        let env = BTreeMap::from([
            ("PATH".to_owned(), self.path.clone()),
            ("PERO_RUN_ID".to_owned(), run.run_id.to_string()),
        ]);
        step.invocation = Some(Invocation {
            command: command.clone(),
            workdir: self.apps_root.clone(),
            machine: self.machine.clone(),
            env: env.clone(),
        });

        let started_at = self.clock.now();
        let start = StepStart::new(
            run.run_id.clone(),
            key.clone(),
            ATTEMPT,
            command,
            self.apps_root.clone(),
            result_file.clone(),
        )
        .env(env);
        let mut attempt = Attempt {
            number: ATTEMPT,
            started_at,
            ended_at: None,
            exit_code: None,
            signal: None,
            reason: None,
            detail: None,
            process: None,
            log_stop: None,
        };

        let end = match self.launcher.start(start).await {
            Ok(started) => {
                attempt.process = started.process().cloned();
                step.status = StepStatus::Running;
                step.attempts = vec![attempt.clone()];
                store::write_state(&state_file, &step)?;

                if let Err(error) = started.wait().await {
                    // Treated as the end of the wrapper: the result file decides.
                    log::warn!(
                        "the end of the wrapper of the step {key} of the run {} is not known: {}",
                        run.run_id,
                        chain(&error)
                    );
                }
                let result = match store::read_optional(&result_file) {
                    Ok(Some(bytes)) => ResultFile::Found(bytes),
                    Ok(None) => ResultFile::Missing,
                    Err(error) => ResultFile::Unreadable(error.to_string()),
                };
                end_attempt(attempt, &run.run_id, &key, &result, self.clock.now())
            }
            Err(error) => start_failed(attempt, &error),
        };

        step.status = end.step;
        step.attempts = vec![end.attempt];
        store::write_state(&state_file, &step)?;

        let run = end_run(run, end.run, self.clock.now());
        store::write_state(&run_file, &run)
    }
}

/// What the daemon found where the wrapper writes the step result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ResultFile {
    /// The bytes of the file.
    Found(Vec<u8>),
    /// There is no file.
    Missing,
    /// The file could not be read, for this reason.
    Unreadable(String),
}

/// How an attempt ended, and what that makes of its step and of its run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AttemptEnd {
    pub(crate) attempt: Attempt,
    pub(crate) step: StepStatus,
    pub(crate) run: RunStatus,
}

/// Ends an attempt whose wrapper has ended. `now` is used only when there is no usable result.
///
/// A result is usable when it reads as a step result of this run, this step and this attempt.
/// Without one the step is lost. Such a step is not safe to restart, so its run needs
/// attention and does not end.
pub(crate) fn end_attempt(
    mut attempt: Attempt,
    run_id: &RunId,
    step: &StepKey,
    result: &ResultFile,
    now: Timestamp,
) -> AttemptEnd {
    let usable = match result {
        ResultFile::Found(bytes) => match StepResult::from_json(bytes) {
            Ok(result)
                if result.run_id == *run_id
                    && result.step == *step
                    && result.attempt == attempt.number =>
            {
                Ok(result)
            }
            Ok(result) => Err(format!(
                "the step result is for the attempt {} of the step {} of the run {}",
                result.attempt, result.step, result.run_id
            )),
            Err(error) => Err(format!("the step result does not read: {}", chain(&error))),
        },
        ResultFile::Missing => Err("the wrapper process ended without a step result".to_owned()),
        ResultFile::Unreadable(error) => Err(format!("cannot read the step result: {error}")),
    };

    let (step, run) = match usable {
        Ok(result) => {
            attempt.ended_at = Some(result.ended_at);
            match result.exit {
                Exit::Exited { code: 0 } => {
                    attempt.exit_code = Some(0);
                    (StepStatus::Success, RunStatus::Success)
                }
                Exit::Exited { code } => {
                    attempt.exit_code = Some(code);
                    attempt.reason = Some(FailureReason::ExitCode);
                    (StepStatus::Failed, RunStatus::Failed)
                }
                Exit::Signaled { signal } => {
                    attempt.signal = Some(signal);
                    attempt.reason = Some(FailureReason::Signal);
                    (StepStatus::Failed, RunStatus::Failed)
                }
                Exit::NotStarted { error } => {
                    attempt.reason = Some(FailureReason::StartFailed);
                    attempt.detail = Some(one_line(&error));
                    (StepStatus::Failed, RunStatus::Failed)
                }
            }
        }
        Err(why) => {
            attempt.ended_at = Some(now);
            attempt.reason = Some(FailureReason::Lost);
            attempt.detail = Some(one_line(&why));
            (StepStatus::Lost, RunStatus::NeedsAttention)
        }
    };
    AttemptEnd { attempt, step, run }
}

/// Ends an attempt whose wrapper could not be started: it ends when it started.
fn start_failed(mut attempt: Attempt, error: &dyn Error) -> AttemptEnd {
    attempt.process = None;
    attempt.ended_at = Some(attempt.started_at);
    attempt.reason = Some(FailureReason::StartFailed);
    attempt.detail = Some(one_line(&chain(error)));
    AttemptEnd {
        attempt,
        step: StepStatus::Failed,
        run: RunStatus::Failed,
    }
}

/// The run state with this status: with `now` as its end when the status is a finished one,
/// and without an end otherwise.
pub(crate) fn end_run(mut run: RunState, status: RunStatus, now: Timestamp) -> RunState {
    run.status = status;
    run.ended_at = status.is_finished().then_some(now);
    run
}

/// A text without line breaks.
fn one_line(text: &str) -> String {
    text.replace(['\n', '\r'], " ")
}

#[cfg(test)]
mod tests {
    use pero_contracts::StepId;
    use pero_contracts::state::Exit;

    use super::*;

    fn t0() -> Timestamp {
        "2026-12-25T03:00:00.000Z".parse().unwrap()
    }

    fn later() -> Timestamp {
        "2026-12-25T03:00:09.000Z".parse().unwrap()
    }

    fn key() -> StepKey {
        StepKey::Step(StepId::new("hello").unwrap())
    }

    fn started() -> Attempt {
        Attempt {
            number: 1,
            started_at: t0(),
            ended_at: None,
            exit_code: None,
            signal: None,
            reason: None,
            detail: None,
            process: None,
            log_stop: None,
        }
    }

    fn result(attempt: u32, exit: Exit) -> ResultFile {
        let result = StepResult {
            format: StepResult::FORMAT,
            run_id: RunId::new(t0(), 7),
            step: key(),
            attempt,
            started_at: t0(),
            ended_at: t0(),
            exit,
            stop: None,
            log_stop: None,
        };
        ResultFile::Found(result.to_json().unwrap())
    }

    fn ended(result: &ResultFile) -> (AttemptEnd, RunState) {
        let end = end_attempt(started(), &RunId::new(t0(), 7), &key(), result, later());
        let run = RunState {
            format: RunState::FORMAT,
            run_id: RunId::new(t0(), 7),
            space: "demo".parse().unwrap(),
            workflow: "hello".parse().unwrap(),
            status: RunStatus::Running,
            started_at: t0(),
            ended_at: None,
            requests: Vec::new(),
        };
        let run = end_run(run, end.run, later());
        (end, run)
    }

    /// Case 81 (R2): the first five rows of the table.
    #[test]
    fn an_attempt_ends_as_the_table_of_the_specification_says() {
        // Exited with 0.
        let (end, run) = ended(&result(1, Exit::Exited { code: 0 }));
        assert_eq!(
            end.attempt,
            Attempt {
                ended_at: Some(t0()),
                exit_code: Some(0),
                ..started()
            }
        );
        assert_eq!(
            (end.step, end.run),
            (StepStatus::Success, RunStatus::Success)
        );
        assert_eq!(
            (run.status, run.ended_at),
            (RunStatus::Success, Some(later()))
        );

        // Exited with 3.
        let (end, run) = ended(&result(1, Exit::Exited { code: 3 }));
        assert_eq!(
            end.attempt,
            Attempt {
                ended_at: Some(t0()),
                exit_code: Some(3),
                reason: Some(FailureReason::ExitCode),
                ..started()
            }
        );
        assert_eq!((end.step, end.run), (StepStatus::Failed, RunStatus::Failed));
        assert_eq!(
            (run.status, run.ended_at),
            (RunStatus::Failed, Some(later()))
        );

        // Ended by the signal 9.
        let (end, run) = ended(&result(1, Exit::Signaled { signal: 9 }));
        assert_eq!(
            end.attempt,
            Attempt {
                ended_at: Some(t0()),
                signal: Some(9),
                reason: Some(FailureReason::Signal),
                ..started()
            }
        );
        assert_eq!((end.step, end.run), (StepStatus::Failed, RunStatus::Failed));
        assert_eq!(
            (run.status, run.ended_at),
            (RunStatus::Failed, Some(later()))
        );

        // Not started.
        let not_started = Exit::NotStarted {
            error: "no such folder".to_owned(),
        };
        let (end, run) = ended(&result(1, not_started));
        assert_eq!(
            end.attempt,
            Attempt {
                ended_at: Some(t0()),
                reason: Some(FailureReason::StartFailed),
                detail: Some("no such folder".to_owned()),
                ..started()
            }
        );
        assert_eq!((end.step, end.run), (StepStatus::Failed, RunStatus::Failed));
        assert_eq!(
            (run.status, run.ended_at),
            (RunStatus::Failed, Some(later()))
        );

        // No usable result: another attempt number, bytes that are no result, no file.
        for unusable in [
            result(2, Exit::Exited { code: 0 }),
            ResultFile::Found(b"not a step result\n".to_vec()),
            ResultFile::Missing,
            ResultFile::Unreadable("permission denied".to_owned()),
        ] {
            let (end, run) = ended(&unusable);
            let detail = end.attempt.detail.clone().expect("a lost attempt says why");
            assert!(!detail.is_empty());
            assert!(!detail.contains('\n'), "{detail:?}");
            assert_eq!(
                end.attempt,
                Attempt {
                    ended_at: Some(later()),
                    reason: Some(FailureReason::Lost),
                    detail: Some(detail),
                    ..started()
                }
            );
            assert_eq!(
                (end.step, end.run),
                (StepStatus::Lost, RunStatus::NeedsAttention)
            );
            assert_eq!(
                (run.status, run.ended_at),
                (RunStatus::NeedsAttention, None)
            );
        }
    }
}
