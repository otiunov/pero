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
//! it is kept, no gate and no history is asked, and the engine remembers no notice. That
//! method exists on an engine whose store is a `pero_state::CommandStore`.
//!
//! What this crate does not do yet, each with a task of its own: the result check, rerun
//! and resume, cancel. Until then a step with a `check` ends as a step without one,
//! nothing here asks a wrapper to stop its command, and nothing drives a run that rests.
//!
//! The engine takes its time from the clock it was built with. It awaits two kinds of
//! sleep: the wait of a step for its retry, and the wait of [`WATCH_POLL`] between two
//! looks at an attempt that it watches; a notice without a run awaits none. It touches the
//! file system in two places only, the output folder of a command of a run and the lookup
//! of the working directory; everything else goes through the store, the read of the run
//! history included.

mod adopt;
mod attempt;
mod engine;
mod environment;
mod error;
mod gate;
mod held;
mod launch;
mod notice;
mod notify;
mod pending;
mod retry;
mod run;
mod watch;

#[cfg(test)]
mod tests;

pub use adopt::Adoption;
pub use engine::{Engine, EngineSettings, RUN_ID_TRIES, RunStart, StartedRun};
pub use environment::{
    base_environment, close_environment, error_line, is_reserved, param_text, step_environment,
};
pub use error::{
    AdoptError, DETAIL_BAD_RESULT, DETAIL_NO_RESULT, RunError, StartRunError, StepStartError,
};
pub use gate::{Gate, Unlimited};
pub use launch::{StartedAttempt, StepLaunch, StepLauncher, StopFn};
pub use notice::{
    NOTICE_ID_TRIES, NOTICE_TEXT_MAX, Notice, NoticeCommand, NoticeCommandError, NoticeError,
    NoticeReport, notice_environment,
};
pub use notify::{Health, NOTIFY_LOOK_BACK, NoHistory, NotifyEvent, notify_commands, notify_event};
pub use retry::retry_delay;
pub use watch::{LOST_ROOM, WATCH_POLL, lost_after, restart_after_loss, waits_until_lost};
