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
//! group. The wait after the termination signal covers every process of the group of the
//! step, not the shell alone, and [`GROUP_POLL`] is its poll: how long the wrapper waits
//! between two looks at a group whose shell has ended. The daemon asks for a stop through a [`Stopper`], or through [`request_stop`] for a
//! step that an earlier daemon started, and [`wrapper_is_alive`] tells whether such a step
//! still has its wrapper.
//!
//! # The log of an attempt
//!
//! The daemon names the log file of an attempt with [`StepStart::log_file`] and the values
//! that must not reach it with [`StepStart::mask`]. For such a step the wrapper process
//! takes the standard output and the standard error of the command through two pipes and
//! writes them to that file, in the format of `pero_contracts::step_log`, with the time of
//! the clock and the stream marker on every entry and with [`MASK_TEXT`] in the place of
//! every value. A step that names no log file keeps `/dev/null` for both outputs.
//!
//! The log file of one attempt has a size cap: [`DEFAULT_LOG_CAP`] bytes, or what the
//! daemon gave the step with [`StepStart::log_cap`], between [`MIN_LOG_CAP`] and
//! [`MAX_LOG_CAP`]. Past the cap the head and the tail of the log are kept and the middle
//! is dropped, with the note of `pero_contracts::step_log` in its place, which says how
//! many bytes and lines are missing: a new file takes the name of the log by one rename,
//! so that name leads to a whole log at every moment. A log that the wrapper gave up,
//! because a write to it or the drop of its middle failed, is named by `log_stop` of the
//! step result; its command goes on.
//!
//! The log writer is made of four public types that need no process: [`Mask`] and
//! [`MaskStream`] (the mask of one stream), [`LogEncoder`] (the bytes of the two streams
//! in, encoded entries out) and [`LogFile`] (the file). They are public so that they can
//! be tested from outside the crate. In the first version the wrapper process alone uses
//! them: the daemon calls none of the four and never writes a log file, because a log has
//! one writer.
//!
//! A stream is read until its pipe ends, and for at most [`LOG_DRAIN`] on the clock after
//! the shell of the step was collected. The wrapper sends no signal because of a pipe. Where
//! it stops reading a stream that has not ended, at that bound or after a read that failed,
//! it drops what the mask held back, so no beginning of a value is written, and it closes
//! the pipe: a process that still holds the other end finds it closed at its next write.
//!
//! What a command gets from the wrapper: `/dev/null` as its standard input, the writing
//! ends of the two pipes as its standard output and standard error, and nothing else that
//! the wrapper or the launcher opened. One limit is stated and not promised as behaviour:
//! a descriptor above 2 that the daemon process itself was started with, and that is not
//! marked to be closed in a new program, is not the wrapper's to close and reaches the
//! command. A daemon that runs as a service is started with the three standard descriptors
//! alone.
//!
//! # What the wrapper writes
//!
//! The wrapper writes two files, the log of the attempt and the step result, and only
//! into files that it created itself: each is created as a new file under a temporary
//! name, `.` + the file name + `.tmp` in the same folder, and gets its name by a rename,
//! which replaces the entry at that name itself. What has a temporary name and is no folder
//! is removed, as a name, and never opened; a folder there fails the write and stays. So the
//! wrapper writes nothing through a symbolic link and nothing into a file that has another
//! name in the attempt folder, and it creates nothing where a link leads.
//!
//! Every signal of this crate goes through one sender, which only `signals.rs` connects to
//! the system, and reaches only a process that this crate started and holds, or the process
//! of a step state after it was found alive.

mod adopted;
mod capture;
mod command;
mod document;
mod encoder;
mod launcher;
mod logfile;
mod mask;
mod newfile;
mod sequence;
mod shell;
mod signals;

pub use adopted::{request_stop, wrapper_is_alive};
pub use capture::LOG_DRAIN;
pub use command::{WrapperArgs, WrapperError, run_wrapper};
pub use document::StepStart;
pub use encoder::LogEncoder;
pub use launcher::{
    Launcher, ProcessRefError, StartError, StartedStep, StopError, StopRequest, Stopper, WaitError,
};
pub use logfile::{DEFAULT_LOG_CAP, LogFile, LogFileError, MAX_LOG_CAP, MIN_LOG_CAP};
pub use mask::{MASK_TEXT, Mask, MaskStream};
pub use sequence::GROUP_POLL;

#[cfg(test)]
mod tests;
