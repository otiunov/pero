//! Scheduler: the schedule of one daemon.
//!
//! [`Scheduler::load`] reads the accepted workflows of every space once and keeps one small
//! entry for each workflow that is on the schedule: its timetable and its *mark*, the latest
//! fire time that is settled. A run is due when the latest fire time at or before the present
//! time is later than the mark. That one rule gives the ordinary run at a fire time, the most
//! recent missed run at a start of the daemon, one run after the clock jumped far forward
//! and no run after it stepped back.
//!
//! At a fire time the run is created first, through the seam [`StartRuns`], and the last
//! interval file is written second. A start of the daemon reads that file and, where it is
//! behind, the scheduled runs that are still active, so a run that was created before a
//! crash is not started a second time and a run that was never created is not lost.
//!
//! The scheduler is told of a change with [`Scheduler::changed`] and reads the workflow again
//! from the store at its next turn. It is held until [`Scheduler::release`]: a scheduler
//! that is held starts nothing. [`Scheduler::turn`] is one pass, and [`Scheduler::run`] is
//! `turn` in a loop with one sleep of the clock, until the earliest next fire time.
//!
//! The crate starts no task and no thread, keeps no workflow, and takes its time only from
//! the clock it is given. It reaches a workflow only through the store: it opens no file and
//! no folder itself.
//!
//! [`manual_interval`] gives the interval of a manual run that is started without dates.
//!
//! [`Limits`] is the gate of the engine: the global limit on concurrent commands, the pools
//! of the spaces, shared with the parent space, and the parallel runs of one workflow. It
//! never refuses a request, it only makes it wait. Whether a new run is created at all is
//! decided before, by [`Limits::reserve`]: start it, let it wait in the queue of one, or
//! skip it. [`LimitedStarts`] is the starter of the schedule that takes that decision for
//! every fire time. The gate starts held, counts at once what a restart found running, and
//! admits nothing new until [`Limits::release`] was called and every adopted run that
//! already ran has told its place.
//!
//! [`Scheduler::recover`] is the recovery at the start of the daemon, on the scheduler whose
//! starter is [`LimitedStarts`]: it lists the markers of the active runs once, hands each
//! address to `Engine::adopt`, the oldest run first, tells the gate of every run that was
//! adopted, and then releases the gate and the schedule. A run whose adoption failed keeps
//! its marker and is tried again at the next start; the [`Recovery`] that the call answers
//! has one entry for every marker. The loop of [`Scheduler::run`] is spawned only after it
//! has returned.

mod error;
mod limits;
mod manual;
mod read;
mod recover;
mod scheduler;
mod start;

#[cfg(test)]
mod tests;

pub use error::{LoadError, ManualIntervalError, OverlapError, RecoverError};
pub use limits::{Limits, Reservation, RunPermit, StepPermit};
pub use manual::manual_interval;
pub use recover::{RecoveredRun, Recovery, RecoveryOutcome};
pub use scheduler::{EntropySource, Scheduler};
pub use start::{DueRun, LimitedStarts, StartRuns, Started};
