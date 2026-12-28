//! The command `pero wrapper`: the end of the wrapper that runs the command of a step.

use std::io::Read;
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::Stdio;

use pero_contracts::SharedClock;
use pero_contracts::state::{Exit, StateFile, StepKey, StepResult, WriteError};
use pero_platform::{AtomicWriteError, write_atomic};
use tokio::process::Command;

use crate::document::Document;

/// The shell that runs the command of a step, by this fixed path.
const SHELL: &str = "/bin/sh";

/// The arguments of `pero wrapper`: none.
#[derive(Debug, Clone, clap::Args)]
pub struct WrapperArgs {}

/// The command `pero wrapper`: reads one step from `input`, runs its command and writes the
/// step result. `Ok` means that the result file is written.
pub async fn run_wrapper(
    args: WrapperArgs,
    clock: SharedClock,
    input: &mut dyn Read,
) -> Result<(), WrapperError> {
    let WrapperArgs {} = args;

    // The input is read to its end before anything else is done: the daemon reads the start
    // of this process before it closes the input.
    let mut bytes = Vec::new();
    input.read_to_end(&mut bytes).map_err(WrapperError::Read)?;
    let document: Document = serde_json::from_slice(&bytes).map_err(WrapperError::Input)?;

    // The environment holds exactly the variables of the step, and the shell leads a new
    // process group whose id is its own process id.
    let mut command = Command::new(SHELL);
    command
        .arg("-c")
        .arg(&document.command)
        .current_dir(&document.workdir)
        .env_clear()
        .envs(&document.env)
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    let started_at = clock.now();
    let (exit, ended_at) = match command.spawn() {
        Ok(mut child) => {
            let status = child.wait().await.map_err(|source| WrapperError::Wait {
                step: document.step.clone(),
                source,
            })?;
            let exit = match status.code() {
                Some(code) => Exit::Exited { code },
                // A status without a code is the end by a signal.
                None => Exit::Signaled {
                    signal: status.signal().unwrap_or(0),
                },
            };
            (exit, clock.now())
        }
        Err(error) => (
            Exit::NotStarted {
                error: error.to_string(),
            },
            started_at,
        ),
    };

    let result = StepResult {
        format: StepResult::FORMAT,
        run_id: document.run_id,
        step: document.step,
        attempt: document.attempt,
        started_at,
        ended_at,
        exit,
        stop: None,
    };
    let bytes = result.to_json().map_err(WrapperError::Encode)?;
    write_atomic(Path::new(&document.result_file), &bytes).map_err(|source| WrapperError::Write {
        path: document.result_file.clone(),
        source,
    })
}

/// Why the wrapper wrote no step result.
#[derive(Debug, thiserror::Error)]
pub enum WrapperError {
    /// The input could not be read; nothing was started and nothing was written.
    #[error("cannot read the step from standard input")]
    Read(#[source] std::io::Error),
    /// The input holds no step; nothing was started and nothing was written.
    #[error("standard input does not hold a step")]
    Input(#[source] serde_json::Error),
    /// The system could not wait for the command.
    #[error("cannot wait for the command of the step {step}")]
    Wait {
        /// The command of the run.
        step: StepKey,
        /// The error of the system.
        #[source]
        source: std::io::Error,
    },
    /// The step result could not be written as JSON.
    #[error("the step result cannot be written as JSON")]
    Encode(#[source] WriteError),
    /// The result file could not be written.
    #[error("cannot write the step result file {path}")]
    Write {
        /// The path of the result file.
        path: String,
        /// The error of the write.
        #[source]
        source: AtomicWriteError,
    },
}
