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
//! What this crate does not do yet, each with a task of its own: the result check, rerun
//! and resume, cancel. Until then a step with a `check` ends as a step without one, and
//! nothing here asks a wrapper to stop its command.
//!
//! The engine takes its time from the clock it was built with, and the one sleep it awaits
//! is the wait of a step for its retry. It touches the file system in two places only, the
//! output folder of a command and the lookup of the working directory; everything else
//! goes through the store, the read of the run history included.

mod attempt;
mod engine;
mod environment;
mod error;
mod gate;
mod launch;
mod notify;
mod pending;
mod retry;
mod run;

#[cfg(test)]
mod tests;

pub use engine::{Engine, EngineSettings, RUN_ID_TRIES, RunStart, StartedRun};
pub use environment::{
    base_environment, close_environment, error_line, is_reserved, param_text, step_environment,
};
pub use error::{DETAIL_BAD_RESULT, DETAIL_NO_RESULT, RunError, StartRunError, StepStartError};
pub use gate::{Gate, Unlimited};
pub use launch::{StartedAttempt, StepLaunch, StepLauncher, StopFn};
pub use notify::{Health, NOTIFY_LOOK_BACK, NoHistory, NotifyEvent, notify_commands, notify_event};
pub use retry::retry_delay;
