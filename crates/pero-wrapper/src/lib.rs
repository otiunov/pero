//! Wrapper: runs the command of one step in its own process group and writes the step result.
//!
//! The wrapper is the same executable as the daemon. This crate owns both ends: the daemon
//! holds a [`Launcher`] and starts one attempt with [`Launcher::start`], which runs
//! `pero wrapper`; the command `pero wrapper` is [`run_wrapper`] with [`WrapperArgs`]. What
//! passes between the two ends, one JSON document on the standard input of the wrapper
//! process, is private to this crate, and nothing of a step is in the arguments.
//!
//! Task 020-skeleton added these items as a stub behind the final seam: the wrapper enforces
//! no timeout, sends no signal and captures no output. Tasks 120 and 121 own the growth of
//! this crate: the timeout, the termination signal with its wait and the group kill, the log
//! capture and the masking of secrets.

mod command;
mod document;
mod launcher;

pub use command::{WrapperArgs, WrapperError, run_wrapper};
pub use document::StepStart;
pub use launcher::{Launcher, StartError, StartedStep, WaitError};

#[cfg(test)]
mod tests;
