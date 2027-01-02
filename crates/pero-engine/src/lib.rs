//! Run engine: executes one run.
//!
//! [`Engine::start_run`] creates a run from the accepted copy of a workflow and starts one
//! task that drives it: steps in the order that their dependencies allow, steps without a
//! dependency between them at the same time, every attempt through the wrapper, with an
//! environment that is built from nothing. The daemon is the one writer of the run state
//! and of the step states, through the store; the wrapper writes the result of an attempt,
//! and the engine reads it once, when the wrapper process has ended.
//!
//! The caller fills two seams: the [`StepLauncher`], which is `pero_wrapper::Launcher` in
//! the daemon and a stand-in in a test, and the [`Gate`], the place of the limits and
//! pools, which is [`Unlimited`] until a task gives another one.
//!
//! A failed attempt is retried while the step has an attempt left: the decision is written
//! with the end of the attempt, in one write, and the step waits until the moment that this
//! write names. [`retry_delay`] is the length of that wait.
//!
//! When the steps of a run have ended, the run is closed: the hook of the verdict
//! (`on_success` or `on_failure`), then `always`, then the notification, one command at a
//! time, each an attempt like that of a step. The finished state is written after the
//! close. A run that comes to need attention is closed when none of its attempts runs any
//! more, with `on_failure` and the notification. A notification fires on a change of state
//! only: [`notify_event`] decides, from what the run history says about the workflow
//! before this run. The history is a third seam, [`NoHistory`] until the caller gives one
//! with [`Engine::with_history`].
//!
//! After a restart of the daemon, [`Engine::adopt`] takes a run that still has a marker
//! and drives it again, from the documents of the run alone. An attempt that was left open
//! is watched: a result ends it, and so does a wrapper that is gone; an attempt whose
//! process cannot be asked is lost when the time of [`lost_after`] has passed, counted in
//! waits of [`WATCH_POLL`]. A lost attempt of a step that is `safe_to_restart` is started
//! again by the daemon when the loss is certain, once in a row ([`restart_after_loss`]);
//! every other lost attempt leaves the run in needs attention. Such a run rests in the
//! engine, which keeps its run permit.
//!
//! Something that is no run, such as a workflow file that the reload refused, is told with
//! [`Engine::notify_failed`]: the default `failed` commands of a space, one at a time, each
//! in a place of the command store that is removed when the command has ended. Nothing of
//! it is kept, no gate, no history and no checker is asked, and the engine remembers no
//! notice. That method exists on an engine whose store is a `pero_state::CommandStore`.
//!
//! A step with a `check` is checked when an attempt of it would otherwise succeed: the
//! command exited with 0 and was not stopped. The engine never judges in its own process.
//! It asks its [`ResultChecker`], the fourth seam, once for the attempt, and waits for the
//! answer in the run task for at most [`CHECK_TIME_LIMIT`]; every answer but
//! [`CheckVerdict::Passed`] gives the attempt the reason `check_failed`, which is retried
//! like every other failure. The end of the attempt is still one write. An engine that was
//! given no checker has [`NoChecker`], which fails every check and never passes one.
//! [`check_result`] is the function that judges: a checker calls it where its time and its
//! stack are bounded from outside, and nothing that runs for an engine calls it.
//!
//! [`Engine::cancel`] records a cancel request in the run state and answers at once. The
//! run task of the run acts on it at its next turn: it asks every command that runs to
//! stop, through the wrapper, marks the steps that have not started, records the ends of
//! the attempts, runs the `always` hooks and writes `cancelled` last. The engine sends no
//! signal and holds no timer for the grace: both are the wrapper's. A run that rests is
//! taken up again for its cancel, and a run whose documents cannot be taken up is given up:
//! its wrappers are asked to stop and the run is written `cancelled` at once.
//!
//! [`Engine::rerun`] creates a new run of the current accepted version from a finished
//! run, with its interval and its run attempt plus 1. The step of the call runs again, and
//! so does every step without a usable result in that run and every step that needs such a
//! step; the others are `reused` and name the run whose folder holds their output. Nothing
//! is copied: every run task begins by making one symbolic link for each reused step of
//! its run, at the place of the output of that step, and a step that needs a reused step
//! starts only when that link names the output of the origin and the folder behind it
//! opens. The engine writes nothing into the run that a rerun is based on.
//!
//! [`Engine::resume`] resumes a run that needs attention, on the word of its caller: it
//! asks whether the wrapper of each lost attempt still runs and refuses when one does,
//! writes every lost step as a step that waits for its restart, writes the run state as
//! `running` with a request that names the caller, and answers. The run task that it
//! starts is that of every run, and each lost step gets a new attempt. Only a run that no
//! run task drives is resumed: one that rests, with the run permit that it kept, or one
//! that needs attention on disk. The failure hook runs once more for every resume, in the
//! next close that runs it, and a resumed run that succeeds tells the recovery unless a
//! later run of its workflow has spoken since. From the first write of a resume on, the
//! old attempt of a step that it wrote back counts as gone: a cancel that follows neither
//! asks its wrapper to stop nor waits for it.
//!
//! What this crate does not do yet, with a task of its own: the checker that starts a
//! process for a check.
//!
//! The engine takes its time from the clock it was built with. It awaits three kinds of
//! sleep: the wait of a step for its retry, the wait of [`WATCH_POLL`] between two looks
//! at an attempt that it watches, and the time limit of a result check, which is alive
//! only while its check is under way; a notice without a run awaits none. The crate
//! touches the file system in four places only: the output folder of a command of a run,
//! the lookup of the working directory, [`check_result`], which opens its two files for
//! reading and which no code that runs for an engine reaches, and the output of a reused
//! step, which is looked at when a rerun is planned, linked when a run task begins and
//! read through its link when a step that needs it starts. Everything else goes through
//! the store, the read of the run history included.

mod adopt;
mod attempt;
mod cancel;
mod check;
mod checker;
mod engine;
mod environment;
mod error;
mod gate;
mod held;
mod launch;
mod notice;
mod notify;
mod pending;
mod rerun;
mod resume;
mod retry;
mod run;
mod watch;

#[cfg(test)]
mod tests;

pub use adopt::Adoption;
pub use cancel::Cancel;
pub use check::{
    CheckError, CheckField, JsonFault, MAX_CHECK_DETAIL_CHARS, MAX_RESULT_BYTES, MAX_SCHEMA_BYTES,
    check_detail, check_result,
};
pub use checker::{
    CHECK_TIME_LIMIT, CheckFailure, CheckRequest, CheckVerdict, DETAIL_CHECK_NOT_MADE,
    DETAIL_CHECK_TIMED_OUT, NoChecker, NoCheckerError, ResultChecker,
};
pub use engine::{Engine, EngineSettings, RUN_ID_TRIES, RunStart, StartedRun};
pub use environment::{
    base_environment, close_environment, error_line, is_reserved, param_text, step_environment,
};
pub use error::{
    AdoptError, CancelError, DETAIL_BAD_RESULT, DETAIL_NO_RESULT, DETAIL_STOPPED_EARLY, RerunError,
    ResumeError, RunError, StartRunError, StepStartError,
};
pub use gate::{Gate, Unlimited};
pub use launch::{StartedAttempt, StepLaunch, StepLauncher, StopFn};
pub use notice::{
    NOTICE_ID_TRIES, NOTICE_TEXT_MAX, Notice, NoticeCommand, NoticeCommandError, NoticeError,
    NoticeReport, notice_environment,
};
pub use notify::{Health, NOTIFY_LOOK_BACK, NoHistory, NotifyEvent, notify_commands, notify_event};
pub use rerun::Rerun;
pub use retry::retry_delay;
pub use watch::{LOST_ROOM, WATCH_POLL, lost_after, restart_after_loss, waits_until_lost};
