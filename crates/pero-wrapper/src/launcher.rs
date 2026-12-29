//! The end of the wrapper that the daemon holds: it starts `pero wrapper` and hands it a step.

use std::ffi::OsString;
use std::future::Future;
use std::path::PathBuf;
use std::pin::pin;
use std::process::{ExitStatus, Stdio};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use pero_contracts::state::{ProcessRef, StepKey};
use pero_platform::{
    Pid, Signal, SignalError, SignalOutcome, SignalTarget, TEST_CLOCK_ENV, process_start,
};
use tokio::io::AsyncWriteExt;
use tokio::process::{Child, Command};

use crate::document::StepStart;
use crate::signals::Sender;

/// The one argument of the wrapper process: the name of the command `pero wrapper`.
const WRAPPER_COMMAND: &str = "wrapper";

/// Starts steps through `pero wrapper`: the end of the wrapper that the daemon holds.
#[derive(Debug, Clone)]
pub struct Launcher {
    executable: PathBuf,
    test_clock: Option<OsString>,
    sender: Sender,
}

impl Launcher {
    /// `executable` is the path of the `pero` executable. `test_clock` is the value of
    /// `PERO_TEST_CLOCK` in the daemon, when it is set.
    pub fn new(executable: impl Into<PathBuf>, test_clock: Option<OsString>) -> Launcher {
        Launcher::with_sender(executable, test_clock, Sender::system())
    }

    /// A launcher whose stop handles send through `sender`.
    pub(crate) fn with_sender(
        executable: impl Into<PathBuf>,
        test_clock: Option<OsString>,
        sender: Sender,
    ) -> Launcher {
        Launcher {
            executable: executable.into(),
            test_clock,
            sender,
        }
    }

    /// Starts one attempt of one command. Returns when the wrapper process is started and has
    /// been given the step.
    pub async fn start(&self, step: StepStart) -> Result<StartedStep, StartError> {
        let document = serde_json::to_vec(&step.document).map_err(|source| StartError::Encode {
            step: step.document.step.clone(),
            source,
        })?;

        // The environment is built from nothing, and nothing of the step is in the arguments.
        // The wrapper process leads a process group of its own, so a signal for the group of
        // the daemon does not reach it.
        let mut command = Command::new(&self.executable);
        command
            .arg(WRAPPER_COMMAND)
            .env_clear()
            .process_group(0)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::inherit());
        if let Some(test_clock) = &self.test_clock {
            command.env(TEST_CLOCK_ENV, test_clock);
        }
        let mut child = command.spawn().map_err(|source| StartError::Spawn {
            executable: self.executable.clone(),
            source,
        })?;

        // The start of the process is read once, here: after the spawn and before the first
        // byte of the step is written. A wrapper that works cannot have ended by now, because
        // it reads its standard input to the end before it does anything else, and that end
        // comes only when the standard input is closed below.
        let spawned = child.id();
        let pid = spawned.unwrap_or(0);
        let process = Pid::new(pid)
            .ok()
            .and_then(|pid| process_start(pid).ok().flatten())
            .map(|start| ProcessRef {
                pid,
                start: start.as_str().to_owned(),
            });

        // Dropping `stdin` at the end of the block closes it, also when the write failed: the
        // wrapper process then finds no whole step and ends without running a command.
        let handover = match child.stdin.take() {
            Some(mut stdin) => match stdin.write_all(&document).await {
                Ok(()) => stdin.shutdown().await,
                Err(error) => Err(error),
            },
            None => Err(std::io::Error::other(
                "the wrapper process has no standard input",
            )),
        };
        handover.map_err(|source| StartError::Handover {
            step: step.document.step.clone(),
            pid,
            source,
        })?;

        Ok(StartedStep {
            held: Arc::new(Held::new(spawned, self.sender.clone())),
            child,
            pid,
            process,
        })
    }
}

/// What a `StartedStep` and its stoppers share: the process id of the wrapper process for as
/// long as the step is held, behind one lock.
///
/// The step is held from the start until `StartedStep::wait` returns or the `StartedStep` is
/// dropped. Afterwards the wrapper process is collected, or will be collected at a moment
/// the crate does not see, so its id is free and may name any process: nothing is sent then.
#[derive(Debug)]
pub(crate) struct Held {
    /// The id that the spawn gave, for messages.
    raw: u32,
    /// The id to signal; `None` once the step is no longer held, or when the spawn gave no
    /// id that is a process id.
    pid: Mutex<Option<Pid>>,
    sender: Sender,
}

impl Held {
    /// `spawned` is the id that the spawn of the wrapper process gave, when it gave one.
    pub(crate) fn new(spawned: Option<u32>, sender: Sender) -> Held {
        Held {
            raw: spawned.unwrap_or(0),
            pid: Mutex::new(spawned.and_then(|raw| Pid::new(raw).ok())),
            sender,
        }
    }

    /// The lock. A lock that another thread left poisoned is used as it is: the state is one
    /// value that no holder leaves half-changed.
    fn lock(&self) -> MutexGuard<'_, Option<Pid>> {
        self.pid.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Ends the held state. Called when `wait` has its answer and when a `StartedStep` is
    /// dropped.
    pub(crate) fn end(&self) {
        *self.lock() = None;
    }

    /// The id of a held step, as a test looks at it.
    #[cfg(test)]
    pub(crate) fn pid(&self) -> Option<Pid> {
        *self.lock()
    }

    /// Looks at the state and sends, as one step under the lock.
    fn request_stop(&self) -> Result<StopRequest, StopError> {
        let held = self.lock();
        match *held {
            None => Ok(StopRequest::NotSent),
            Some(pid) => answer(
                self.raw,
                self.sender
                    .send(SignalTarget::Process(pid), Signal::Terminate),
            ),
        }
    }
}

/// What the caller of a stop function is told about the one termination signal.
pub(crate) fn answer(
    pid: u32,
    sent: Result<SignalOutcome, SignalError>,
) -> Result<StopRequest, StopError> {
    match sent {
        Ok(SignalOutcome::Sent) => Ok(StopRequest::Sent),
        Ok(SignalOutcome::NoSuchProcess) => Ok(StopRequest::NotSent),
        Err(source) => Err(StopError::Signal { pid, source }),
    }
}

/// A started attempt.
#[derive(Debug)]
pub struct StartedStep {
    // The held state ends before the `Child` value is dropped: see `Drop`.
    held: Arc<Held>,
    child: Child,
    pid: u32,
    process: Option<ProcessRef>,
}

impl StartedStep {
    /// The wrapper process: its id and its start as `pero_platform::process_start` gave it
    /// right after the process was started. `None` when the platform could not tell the start.
    pub fn process(&self) -> Option<&ProcessRef> {
        self.process.as_ref()
    }

    /// A handle that asks the wrapper of this step to stop its command.
    pub fn stopper(&self) -> Stopper {
        Stopper {
            held: Arc::clone(&self.held),
        }
    }

    /// Waits until the wrapper process has ended. The step result is then in the result file,
    /// or the attempt is lost.
    pub async fn wait(mut self) -> Result<ExitStatus, WaitError> {
        let pid = self.pid;
        let held = Arc::clone(&self.held);
        let mut wait = pin!(self.child.wait());
        // Every poll of the Tokio wait, which is the only place where the wrapper process is
        // collected while the step is held, is made with the lock, and the poll that has the
        // answer ends the held state before it gives the lock back. The lock is taken inside
        // each poll and never kept across a pending wait, so a stop request can be made
        // while this wait is pending.
        let answer = std::future::poll_fn(|context| {
            let mut held = held.lock();
            let poll = wait.as_mut().poll(context);
            if poll.is_ready() {
                *held = None;
            }
            poll
        })
        .await;
        answer.map_err(|source| WaitError::Wait { pid, source })
    }
}

impl Drop for StartedStep {
    fn drop(&mut self) {
        // This runs before the fields are dropped, so the step stops being held before its
        // Tokio `Child` is dropped: Tokio collects a dropped child later by itself.
        self.held.end();
    }
}

/// Asks the wrapper of one started step to stop its command. It works while the
/// `StartedStep` it came from is held and does nothing afterwards.
#[derive(Debug, Clone)]
pub struct Stopper {
    held: Arc<Held>,
}

impl Stopper {
    /// A stopper over a held state.
    #[cfg(test)]
    pub(crate) fn over(held: Arc<Held>) -> Stopper {
        Stopper { held }
    }

    /// The held state this stopper shares.
    #[cfg(test)]
    pub(crate) fn held(&self) -> &Held {
        &self.held
    }

    /// Sends the stop request: the termination signal for the wrapper process. It does not
    /// wait for the step to end. A request may be repeated; it never turns into a kill.
    pub fn request_stop(&self) -> Result<StopRequest, StopError> {
        self.held.request_stop()
    }
}

/// What became of a stop request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopRequest {
    /// The system took the request for the wrapper process.
    Sent,
    /// Nothing was sent: the wrapper process is gone, or the step is no longer held.
    NotSent,
}

/// Why a stop request was not made.
#[derive(Debug, thiserror::Error)]
pub enum StopError {
    /// The process of the step state cannot be found; nothing was sent.
    #[error("cannot find the wrapper process to stop")]
    Process(#[source] ProcessRefError),
    /// The id is 1 or the id of the calling process; nothing was sent.
    #[error("refusing to signal process {pid}: it is not a wrapper")]
    Refused {
        /// The process id that was given.
        pid: u32,
    },
    /// The system did not take the signal.
    #[error("cannot ask the wrapper process {pid} to stop")]
    Signal {
        /// The process id of the wrapper process.
        pid: u32,
        /// The answer of the sender.
        #[source]
        source: SignalError,
    },
}

/// Why the process that a step state names cannot be looked at.
#[derive(Debug, thiserror::Error)]
pub enum ProcessRefError {
    /// `ProcessRef::pid` is not a process id.
    #[error("the process id {pid} of the step is not valid")]
    Pid {
        /// The number that the step state holds.
        pid: u32,
        /// Why it is not a process id.
        #[source]
        source: pero_platform::PidError,
    },
    /// `ProcessRef::start` is not the start of a process.
    #[error("the process start {start:?} of the step is not valid")]
    Start {
        /// The text that the step state holds.
        start: String,
        /// Why it is not the start of a process.
        #[source]
        source: pero_platform::ProcessStartError,
    },
    /// The system could not tell. This means "unknown", never "gone".
    #[error("cannot tell whether the wrapper process {pid} runs")]
    Liveness {
        /// The process id of the wrapper process.
        pid: u32,
        /// The answer of the system.
        #[source]
        source: pero_platform::ProcessError,
    },
}

/// Why an attempt was not started.
#[derive(Debug, thiserror::Error)]
pub enum StartError {
    /// The executable could not be started; nothing runs.
    #[error("cannot start the wrapper {}", executable.display())]
    Spawn {
        /// The path of the `pero` executable.
        executable: PathBuf,
        /// The error of the system.
        #[source]
        source: std::io::Error,
    },
    /// The step could not be written as the document for the wrapper; nothing runs.
    #[error("the step {step} cannot be written for the wrapper")]
    Encode {
        /// The command of the run.
        step: StepKey,
        /// The error of the JSON writer.
        #[source]
        source: serde_json::Error,
    },
    /// The document could not be handed over. The wrapper process then ends by itself without
    /// running a command.
    #[error("cannot give the step {step} to the wrapper process {pid}")]
    Handover {
        /// The command of the run.
        step: StepKey,
        /// The process id of the wrapper process.
        pid: u32,
        /// The error of the write.
        #[source]
        source: std::io::Error,
    },
}

/// Why the end of a wrapper process is not known.
#[derive(Debug, thiserror::Error)]
pub enum WaitError {
    /// The system could not wait for the wrapper process.
    #[error("cannot wait for the wrapper process {pid}")]
    Wait {
        /// The process id of the wrapper process.
        pid: u32,
        /// The error of the system.
        #[source]
        source: std::io::Error,
    },
}
