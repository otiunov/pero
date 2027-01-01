//! What the end of an attempt writes into its record, and the output folder of a step.

use pero_contracts::Timestamp;
use pero_contracts::state::{Attempt, Exit, FailureReason, StepResult, StepStatus, StopCause};

use crate::environment::one_line;
use crate::error::StepStartError;

/// A new attempt that has only started.
pub(crate) fn open(number: u32, started_at: Timestamp) -> Attempt {
    Attempt {
        number,
        started_at,
        ended_at: None,
        exit_code: None,
        signal: None,
        reason: None,
        detail: None,
        process: None,
        log_stop: None,
    }
}

/// Records the end of an attempt from the result that its wrapper wrote, and answers with
/// the status of the step: `success` when the attempt has no reason, `failed` otherwise.
///
/// The end time and the log stop are those of the result. The reason is `timeout` or
/// `stopped` when the wrapper stopped the command, whatever the exit says, and otherwise
/// the reason that the exit gives.
pub(crate) fn record_result(attempt: &mut Attempt, result: &StepResult) -> StepStatus {
    attempt.ended_at = Some(result.ended_at);
    let by_exit = match &result.exit {
        Exit::Exited { code } => {
            attempt.exit_code = Some(*code);
            (*code != 0).then_some(FailureReason::ExitCode)
        }
        Exit::Signaled { signal } => {
            attempt.signal = Some(*signal);
            Some(FailureReason::Signal)
        }
        Exit::NotStarted { error } => {
            attempt.detail = Some(one_line(error));
            Some(FailureReason::StartFailed)
        }
    };
    attempt.reason = match result.stop {
        Some(StopCause::Timeout) => Some(FailureReason::Timeout),
        Some(StopCause::Requested) => Some(FailureReason::Stopped),
        None => by_exit,
    };
    attempt.log_stop = result.log_stop;
    if attempt.reason.is_none() {
        StepStatus::Success
    } else {
        StepStatus::Failed
    }
}

/// Records the failed result check of an attempt whose result is already recorded: the
/// command exited with 0, and the attempt has no reason yet. This is the one place that
/// writes the reason `check_failed`.
pub(crate) fn record_check_failure(attempt: &mut Attempt, detail: String) {
    attempt.reason = Some(FailureReason::CheckFailed);
    attempt.detail = Some(detail);
}

/// Records an attempt whose wrapper ended without a usable result.
pub(crate) fn record_lost(attempt: &mut Attempt, found_at: Timestamp, detail: String) {
    attempt.ended_at = Some(found_at);
    attempt.reason = Some(FailureReason::Lost);
    attempt.detail = Some(detail);
}

/// Records an attempt that could not be started: it ends at the moment it started.
pub(crate) fn record_start_failure(attempt: &mut Attempt, detail: String) {
    attempt.ended_at = Some(attempt.started_at);
    attempt.reason = Some(FailureReason::StartFailed);
    attempt.detail = Some(detail);
}

/// Makes sure that the output folder of a step is a folder.
///
/// It is created without its parents. A folder that is there already is accepted as it is;
/// anything else in its place, a symbolic link to a folder included, is refused with the
/// error of the creation.
pub(crate) fn ensure_output_dir(path: &str) -> Result<(), StepStartError> {
    let Err(source) = std::fs::create_dir(path) else {
        return Ok(());
    };
    if source.kind() == std::io::ErrorKind::AlreadyExists
        && std::fs::symlink_metadata(path).is_ok_and(|found| found.file_type().is_dir())
    {
        return Ok(());
    }
    Err(StepStartError::OutputDir {
        path: path.to_owned(),
        source,
    })
}
