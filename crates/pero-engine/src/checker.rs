//! The seam of the result check: who makes the checks of an engine, what the engine asks,
//! what it gets, and how long it waits.
//!
//! The engine never judges a result in its own process. It knows when a check is due, what
//! is asked and what is recorded; the verdict comes from its [`ResultChecker`], and the
//! engine waits for it under a time limit of its own clock, in the run task, without a
//! task, a thread or a blocking task of its own.

use std::future::{Future, poll_fn};
use std::pin::pin;
use std::task::Poll;

use pero_contracts::workflow::ResultCheck;
use pero_contracts::{Duration, SharedClock};

use crate::check::{CheckError, check_detail};

/// How long the engine waits for the answer of one result check.
pub const CHECK_TIME_LIMIT: Duration = Duration::from_secs(10);

/// The `detail` of an attempt whose result check gave no answer within `CHECK_TIME_LIMIT`.
pub const DETAIL_CHECK_TIMED_OUT: &str = "the result check gave no answer within 10s";

/// The beginning of the `detail` of an attempt whose result check could not be made; the
/// line of the error follows.
pub const DETAIL_CHECK_NOT_MADE: &str = "the result check could not be made: ";

/// What the engine asks of a checker for one attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct CheckRequest {
    /// The output folder of the step, an absolute path.
    pub output_dir: String,
    /// The working directory that the attempt resolved to, an absolute path.
    pub workdir: String,
    /// The `check` of the step, as the workflow of the run has it.
    pub check: ResultCheck,
}

impl CheckRequest {
    /// The request for these two folders and this `check`.
    pub fn new(output_dir: String, workdir: String, check: ResultCheck) -> CheckRequest {
        CheckRequest {
            output_dir,
            workdir,
            check,
        }
    }
}

/// A failed check as the state records it. It can only be made from a `CheckError`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckFailure {
    detail: String,
}

impl CheckFailure {
    /// The failure of `error`. Its line is `check_detail(error)`.
    pub fn of(error: &CheckError) -> CheckFailure {
        CheckFailure {
            detail: check_detail(error),
        }
    }

    /// The line for `Attempt::detail`.
    pub fn detail(&self) -> &str {
        &self.detail
    }
}

/// What a result check answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckVerdict {
    /// The result file matches the schema.
    Passed,
    /// The check was made, and it failed.
    Failed(CheckFailure),
}

/// `Ok(())` is `Passed`; `Err(error)` is `Failed(CheckFailure::of(&error))`.
impl From<Result<(), CheckError>> for CheckVerdict {
    fn from(answer: Result<(), CheckError>) -> CheckVerdict {
        match answer {
            Ok(()) => CheckVerdict::Passed,
            Err(error) => CheckVerdict::Failed(CheckFailure::of(&error)),
        }
    }
}

/// Who makes the result checks of an engine.
pub trait ResultChecker {
    /// Why a check could not be made. Its `Display` texts, and those of its causes, hold
    /// nothing that was read from the result file or from the schema file.
    type Error: std::error::Error + 'static;

    /// Judges one result. `Ok` is the verdict of a check that was made; `Err` says that it
    /// could not be made.
    ///
    /// The engine may drop the future before it has completed. After the drop nothing goes
    /// on working for that check: no thread and no process.
    async fn check(&self, request: &CheckRequest) -> Result<CheckVerdict, Self::Error>;
}

/// The checker of an engine that was given none: it makes no check and says so.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoChecker;

/// Why `NoChecker` makes no check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum NoCheckerError {
    /// The engine was built without a checker.
    #[error("this engine has no result checker")]
    Absent,
}

impl ResultChecker for NoChecker {
    type Error = NoCheckerError;

    /// Always `Err(NoCheckerError::Absent)`, at the first poll.
    async fn check(&self, _request: &CheckRequest) -> Result<CheckVerdict, NoCheckerError> {
        Err(NoCheckerError::Absent)
    }
}

/// Why the engine did not ask its checker for a check that was due.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub(crate) enum NotAsked {
    /// The state of the step has no invocation, so no working directory is known.
    #[error("the step state names no working directory")]
    NoWorkdir,
}

/// What came first for one check: the answer of the checker, or the time limit.
pub(crate) enum Asked<E> {
    /// The checker answered.
    Answered(Result<CheckVerdict, E>),
    /// The sleep of the limit completed and the check had not answered.
    TimedOut,
}

/// Asks the checker once and waits for its answer for at most `CHECK_TIME_LIMIT` of the
/// clock, in place.
///
/// The sleep is created first and the checker is called after it. Whenever both are
/// polled, the check is polled first, so an answer that is there when the sleep has
/// completed stands. When this returns, the future of the check and the sleep are both
/// dropped: nothing of the check is alive at the write that records the attempt.
pub(crate) async fn ask<C: ResultChecker>(
    checker: &C,
    clock: &SharedClock,
    request: &CheckRequest,
) -> Asked<C::Error> {
    let mut limit = clock.sleep(CHECK_TIME_LIMIT);
    let mut check = pin!(checker.check(request));
    poll_fn(|context| {
        if let Poll::Ready(answer) = check.as_mut().poll(context) {
            return Poll::Ready(Asked::Answered(answer));
        }
        if limit.as_mut().poll(context).is_ready() {
            return Poll::Ready(Asked::TimedOut);
        }
        Poll::Pending
    })
    .await
}
