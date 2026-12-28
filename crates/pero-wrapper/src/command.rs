//! The command `pero wrapper`: the end of the wrapper that runs the command of a step.

use std::io::Read;
use std::os::unix::process::ExitStatusExt;
use std::path::Path;

use pero_contracts::state::{Exit, StateFile, StepKey, StepResult, StopCause, WriteError};
use pero_contracts::{Clock, SharedClock, Timestamp};
use pero_platform::{AtomicWriteError, write_atomic};

use crate::document::Document;
use crate::sequence::{Events, Limits};
use crate::shell::{HeldShell, Shell};
use crate::signals::{Install, ListenFor, Listener, Sender, system_listener};

/// The arguments of `pero wrapper`: none.
#[derive(Debug, Clone, clap::Args)]
pub struct WrapperArgs {}

/// The command `pero wrapper`: reads one step from `input`, runs its command and writes the
/// step result. `Ok` means that the result file is written.
///
/// It enforces the timeout of the step and answers a stop request, which is the signal
/// SIGTERM for this process: the command then gets the termination signal for its process
/// group, the grace to end, and the kill of the group.
///
/// It must be called on a Tokio runtime that has the I/O driver, as the one runtime of the
/// binary has: Tokio needs that driver for the two signal listeners and for the child
/// process, and it panics without it.
pub async fn run_wrapper(
    args: WrapperArgs,
    clock: SharedClock,
    input: &mut dyn Read,
) -> Result<(), WrapperError> {
    let WrapperArgs {} = args;
    // The one place that hands in the sender and the installation of the system.
    run_with(clock.as_ref(), input, Sender::system(), &system_listener).await
}

/// The wrapper, with the sender and the installation of the listeners given as values.
pub(crate) async fn run_with(
    clock: &dyn Clock,
    input: &mut dyn Read,
    sender: Sender,
    install: &Install<'_>,
) -> Result<(), WrapperError> {
    // The input is read to its end before anything else is done: the daemon reads the start
    // of this process before it closes the input.
    let mut bytes = Vec::new();
    input.read_to_end(&mut bytes).map_err(WrapperError::Read)?;
    let document: Document = serde_json::from_slice(&bytes).map_err(WrapperError::Input)?;

    // The listeners come before the shell, first the one for a stop request and then the one
    // for an ended child, and they stay for the life of the process. So a stop request can
    // end this process only while no command is started, and the system keeps an ended shell
    // until this process collects it.
    let mut events = match install_listeners(install) {
        Ok(events) => events,
        Err(error) => {
            // Nothing more is installed and no command is started.
            let found_at = clock.now();
            return write_result(
                &document,
                found_at,
                found_at,
                Exit::NotStarted { error },
                None,
            );
        }
    };

    let started_at = clock.now();
    let mut shell = match HeldShell::start(&document, sender) {
        Ok(shell) => shell,
        Err(error) => {
            let exit = Exit::NotStarted {
                error: one_line(&error.to_string()),
            };
            return write_result(&document, started_at, started_at, exit, None);
        }
    };
    let result = supervise(&document, started_at, &mut shell, clock, &mut events).await?;
    write(&document, &result)
}

/// Installs the listener for SIGTERM and then the one for SIGCHLD. The error is the text of
/// the step result.
fn install_listeners(install: &Install<'_>) -> Result<Events, String> {
    let listen = |listen_for: ListenFor| -> Result<Box<dyn Listener>, String> {
        install(listen_for)
            .map_err(|error| format!("cannot listen for {}: {error}", listen_for.name()))
    };
    let terminate = listen(ListenFor::Terminate)?;
    let child = listen(ListenFor::Child)?;
    Ok(Events { terminate, child })
}

/// Waits for a started shell, stops it when it has to be stopped, and builds the step
/// result once the shell is collected.
pub(crate) async fn supervise<S: Shell>(
    document: &Document,
    started_at: Timestamp,
    shell: &mut S,
    clock: &dyn Clock,
    events: &mut Events,
) -> Result<StepResult, WrapperError> {
    let limits = Limits {
        deadline: document
            .timeout
            .map(|timeout| started_at.saturating_add(timeout)),
        grace: document.grace,
    };
    let ended = crate::sequence::run(shell, clock, events, limits, &document.step)
        .await
        .map_err(|source| WrapperError::Wait {
            step: document.step.clone(),
            source,
        })?;
    // The shell is collected: this is the end of the step.
    let ended_at = clock.now();
    let exit = match ended.status.code() {
        Some(code) => Exit::Exited { code },
        // A status without a code is the end by a signal.
        None => Exit::Signaled {
            signal: ended.status.signal().unwrap_or(0),
        },
    };
    Ok(result(document, started_at, ended_at, exit, ended.stop))
}

fn result(
    document: &Document,
    started_at: Timestamp,
    ended_at: Timestamp,
    exit: Exit,
    stop: Option<StopCause>,
) -> StepResult {
    StepResult {
        format: StepResult::FORMAT,
        run_id: document.run_id.clone(),
        step: document.step.clone(),
        attempt: document.attempt,
        started_at,
        ended_at,
        exit,
        stop,
    }
}

fn write_result(
    document: &Document,
    started_at: Timestamp,
    ended_at: Timestamp,
    exit: Exit,
    stop: Option<StopCause>,
) -> Result<(), WrapperError> {
    write(
        document,
        &result(document, started_at, ended_at, exit, stop),
    )
}

/// Writes the step result, once, through a temporary file and a rename.
fn write(document: &Document, result: &StepResult) -> Result<(), WrapperError> {
    let bytes = result.to_json().map_err(WrapperError::Encode)?;
    write_atomic(Path::new(&document.result_file), &bytes).map_err(|source| WrapperError::Write {
        path: document.result_file.clone(),
        source,
    })
}

/// The text in one line.
fn one_line(text: &str) -> String {
    text.replace(['\n', '\r'], " ")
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
