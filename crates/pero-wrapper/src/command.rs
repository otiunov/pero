//! The command `pero wrapper`: the end of the wrapper that runs the command of a step.

use std::io::Read;
use std::os::unix::process::ExitStatusExt;
use std::path::Path;

use pero_contracts::state::{
    Exit, LogStopCause, StateFile, StepKey, StepResult, StopCause, WriteError,
};
use pero_contracts::{Clock, SharedClock, Timestamp};
use pero_platform::AtomicWriteError;

use crate::capture::{Capture, Captured};
use crate::document::Document;
use crate::encoder::LogEncoder;
use crate::logfile::{DEFAULT_LOG_CAP, LogFile, LogFileError};
use crate::mask::Mask;
use crate::newfile::write_result;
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
/// For a step with a log file it creates that file before it starts the command, writes the
/// standard output and the standard error of the command to it while the command runs, with
/// the values to mask replaced, and writes the step result only when the log is complete
/// and closed.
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
            // The log is created whenever the installation was tried, and before any
            // result is written. The result is the one of the listener, whether or not
            // the log could be created.
            if let Some(log_file) = &document.log_file {
                drop(LogFile::create(Path::new(log_file)));
            }
            return write(
                &document,
                &Outcome::not_started(found_at, Exit::NotStarted { error }),
                false,
            );
        }
    };

    // The log of the attempt comes after the listeners, so a wrapper that a stop request
    // ended before it could listen has created nothing, and before the command, also when
    // the command will write nothing. Without a log nothing is started. The cap of the log
    // is the one of the document, or the default; the file applies the bounds.
    let log_cap = document.log_cap.unwrap_or(DEFAULT_LOG_CAP);
    let log = match &document.log_file {
        None => None,
        Some(log_file) => match LogFile::with_cap(Path::new(log_file), log_cap) {
            Ok(log) => {
                // The values to mask are prepared once, for both streams.
                let encoder = LogEncoder::new(&Mask::new(&document.mask));
                Some((log, encoder))
            }
            Err(error) => {
                let found_at = clock.now();
                let (LogFileError::Create { source, .. }
                | LogFileError::Append { source, .. }
                | LogFileError::Replace { source, .. }) = &error;
                let exit = Exit::NotStarted {
                    error: one_line(&format!("cannot create the log file {log_file}: {source}")),
                };
                // A log that could not be created is not a log that was given up.
                return write(&document, &Outcome::not_started(found_at, exit), false);
            }
        },
    };

    let started_at = clock.now();
    let mut shell = match HeldShell::start(&document, sender) {
        Ok(shell) => shell,
        Err(error) => {
            // The log stays as it was created, the header alone, and is closed before the
            // result is written.
            drop(log);
            let exit = Exit::NotStarted {
                error: one_line(&error.to_string()),
            };
            return write(&document, &Outcome::not_started(started_at, exit), false);
        }
    };
    let (outcome, log_given_up) = match log {
        // Without a log file both outputs of the command are `/dev/null`: there is
        // nothing to read, and no log to give up.
        None => (
            supervise(&document, started_at, &mut shell, clock, &mut events).await,
            false,
        ),
        Some((log, encoder)) => {
            let (out, err) = shell.take_outputs();
            let capture = Capture {
                out,
                err,
                encoder,
                sink: log,
                clock,
                step: &document.step,
            };
            // The capture is polled in this one future, together with the wait for the
            // shell and the stop sequence. `ended_at` of the result is the moment at which
            // the shell was collected; a wait that failed has none. When this returns, the
            // capture has ended and the log file is closed.
            let Captured {
                shell: outcome,
                log_given_up,
            } = crate::capture::run(
                capture,
                supervise(&document, started_at, &mut shell, clock, &mut events),
                |supervised: &Result<Outcome, WrapperError>| {
                    supervised.as_ref().ok().map(|outcome| outcome.ended_at)
                },
            )
            .await;
            (outcome, log_given_up)
        }
    };
    // Where the system could not wait for the shell, no result is written.
    write(&document, &outcome?, log_given_up)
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

/// How one attempt ended, or why it did not start: what the step result says besides the
/// log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Outcome {
    pub(crate) started_at: Timestamp,
    pub(crate) ended_at: Timestamp,
    pub(crate) exit: Exit,
    pub(crate) stop: Option<StopCause>,
}

impl Outcome {
    /// An attempt whose command was not started: `exit` says why, and it began and ended
    /// at `found_at`.
    fn not_started(found_at: Timestamp, exit: Exit) -> Outcome {
        Outcome {
            started_at: found_at,
            ended_at: found_at,
            exit,
            stop: None,
        }
    }
}

/// Waits for a started shell, stops it when it has to be stopped, and says how the attempt
/// ended once the shell is collected.
pub(crate) async fn supervise<S: Shell>(
    document: &Document,
    started_at: Timestamp,
    shell: &mut S,
    clock: &dyn Clock,
    events: &mut Events,
) -> Result<Outcome, WrapperError> {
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
    Ok(Outcome {
        started_at,
        ended_at,
        exit,
        stop: ended.stop,
    })
}

/// Builds the step result. `log_given_up` is what the capture reported: whether an append
/// to the log of the attempt failed. This is the one place that sets `log_stop`.
pub(crate) fn result(document: &Document, outcome: &Outcome, log_given_up: bool) -> StepResult {
    StepResult {
        format: StepResult::FORMAT,
        run_id: document.run_id.clone(),
        step: document.step.clone(),
        attempt: document.attempt,
        started_at: outcome.started_at,
        ended_at: outcome.ended_at,
        exit: outcome.exit.clone(),
        stop: outcome.stop,
        log_stop: log_given_up.then_some(LogStopCause::WriteFailed),
    }
}

/// Writes the step result, once, through a temporary file and a rename. The temporary file
/// is a new file of this call, so nothing is written through a link in the attempt folder.
fn write(document: &Document, outcome: &Outcome, log_given_up: bool) -> Result<(), WrapperError> {
    let bytes = result(document, outcome, log_given_up)
        .to_json()
        .map_err(WrapperError::Encode)?;
    write_result(Path::new(&document.result_file), &bytes).map_err(|source| WrapperError::Write {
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
