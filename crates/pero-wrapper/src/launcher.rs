//! The end of the wrapper that the daemon holds: it starts `pero wrapper` and hands it a step.

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::{ExitStatus, Stdio};

use pero_contracts::state::{ProcessRef, StepKey};
use pero_platform::{Pid, TEST_CLOCK_ENV, process_start};
use tokio::io::AsyncWriteExt;
use tokio::process::{Child, Command};

use crate::document::StepStart;

/// The one argument of the wrapper process: the name of the command `pero wrapper`.
const WRAPPER_COMMAND: &str = "wrapper";

/// Starts steps through `pero wrapper`: the end of the wrapper that the daemon holds.
#[derive(Debug, Clone)]
pub struct Launcher {
    executable: PathBuf,
    test_clock: Option<OsString>,
}

impl Launcher {
    /// `executable` is the path of the `pero` executable. `test_clock` is the value of
    /// `PERO_TEST_CLOCK` in the daemon, when it is set.
    pub fn new(executable: impl Into<PathBuf>, test_clock: Option<OsString>) -> Launcher {
        Launcher {
            executable: executable.into(),
            test_clock,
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
        // The process group is not changed: the wrapper stays in the group of the daemon.
        let mut command = Command::new(&self.executable);
        command
            .arg(WRAPPER_COMMAND)
            .env_clear()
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
        let pid = child.id().unwrap_or(0);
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
            child,
            pid,
            process,
        })
    }
}

/// A started attempt.
#[derive(Debug)]
pub struct StartedStep {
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

    /// Waits until the wrapper process has ended. The step result is then in the result file,
    /// or the attempt is lost.
    pub async fn wait(mut self) -> Result<ExitStatus, WaitError> {
        self.child.wait().await.map_err(|source| WaitError::Wait {
            pid: self.pid,
            source,
        })
    }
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
