//! Wrapper: runs the command of one step in its own process group and writes the step result.
//!
//! The wrapper is the same executable as the daemon. This crate owns both ends: the daemon
//! holds a [`Launcher`] and starts one attempt with [`Launcher::start`], which runs
//! `pero wrapper`; the command `pero wrapper` is [`run_wrapper`] with [`WrapperArgs`]. What
//! passes between the two ends, one JSON document on the standard input of the wrapper
//! process, is private to this crate, and nothing of a step is in the arguments.
//!
//! The wrapper process leads a process group of its own, and the shell of the step leads
//! another. The wrapper enforces the timeout of the step and answers a stop request with the
//! stop sequence: the termination signal for the group of the step, the wait, the kill of the
//! group. The daemon asks for a stop through a [`Stopper`], or through [`request_stop`] for a
//! step that an earlier daemon started, and [`wrapper_is_alive`] tells whether such a step
//! still has its wrapper. Task 121 adds the log capture and the masking of secrets.
//!
//! Every signal of this crate goes through one sender, which only `signals.rs` connects to
//! the system, and reaches only a process that this crate started and holds, or the process
//! of a step state after it was found alive.

mod adopted;
mod command;
mod document;
mod launcher;
mod sequence;
mod shell;
mod signals;

pub use adopted::{request_stop, wrapper_is_alive};
pub use command::{WrapperArgs, WrapperError, run_wrapper};
pub use document::StepStart;
pub use launcher::{
    Launcher, ProcessRefError, StartError, StartedStep, StopError, StopRequest, Stopper, WaitError,
};

#[cfg(test)]
mod tests;
