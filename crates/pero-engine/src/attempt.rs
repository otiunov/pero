//! What the end of an attempt writes into its record, the output folder of a step, and
//! the output of a reused step: the look, the link and the check at a start.

use pero_contracts::state::{Attempt, Exit, FailureReason, StepResult, StepStatus, StopCause};
use pero_contracts::{RunId, StepId, Timestamp};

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

/// The look at the output of a step in the run that a rerun would reuse it from: whether a
/// folder stands at the place. A symbolic link is no folder, and a look that answers an
/// error shows none.
pub(crate) fn is_output_folder(path: &str) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|found| found.file_type().is_dir())
}

/// Makes the symbolic link of a reused step: at `place`, the place of the output of the
/// step in its run, with the text `origin`, the output folder of the step in the run that
/// holds it. The link is made whatever is at `origin`, also nothing.
///
/// Whatever stands at `place` already is left as it is, and that is no error: a link of an
/// earlier take-up, a folder, a file, a link with another text. Every other answer of the
/// system is returned, for the log of the caller.
pub(crate) fn link_reused_output(origin: &str, place: &str) -> Result<(), std::io::Error> {
    match std::os::unix::fs::symlink(origin, place) {
        Err(error) if error.kind() != std::io::ErrorKind::AlreadyExists => Err(error),
        _ => Ok(()),
    }
}

/// The check of the output of a reused step at the start of a step that needs it: `place`
/// holds a symbolic link whose text is `origin`, unchanged, and the folder behind it opens.
///
/// Two calls, in this order: the text of the link is read and compared, then the folder is
/// opened through the link and closed at once. Neither text is made canonical. A text that
/// is not UTF-8 is another text.
pub(crate) fn check_reused_output(
    step: &StepId,
    run: &RunId,
    origin: &str,
    place: &str,
) -> Result<(), StepStartError> {
    let not_reached = |source| StepStartError::ReusedOutput {
        step: step.clone(),
        run: run.clone(),
        path: place.to_owned(),
        source,
    };
    let found = std::fs::read_link(place).map_err(not_reached)?;
    if found.as_os_str() != std::ffi::OsStr::new(origin) {
        return Err(StepStartError::ReusedLink {
            step: step.clone(),
            run: run.clone(),
            path: place.to_owned(),
            found: found.to_string_lossy().into_owned(),
        });
    }
    std::fs::read_dir(place).map(drop).map_err(not_reached)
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
