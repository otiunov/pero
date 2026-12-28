//! Assembly: the `pero` binary, which holds the daemon and every command.
//!
//! Task 020-skeleton built the end-to-end skeleton: the commands `daemon`, `run` and the
//! hidden `wrapper`, on one Tokio `LocalRuntime`. Only this crate parses arguments, reads
//! environment variables and writes to standard output and standard error. The modules
//! `settings`, `backend`, `engine` and `store` are stubs of what no part crate offers yet;
//! they are no interfaces, and task 300 removes them when it joins the parts.

mod backend;
mod daemon;
mod engine;
mod logger;
mod settings;
mod store;

use std::error::Error;
use std::ffi::OsString;
use std::io::Write;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use pero_api::cli::{CliError, RunArgs};
use pero_api::client::Client;
use pero_contracts::SharedClock;
use pero_platform::ClockError;
use pero_wrapper::{WrapperArgs, WrapperError};

use crate::daemon::DaemonError;
use crate::settings::SettingsError;

/// The top-level command.
#[derive(Debug, Parser)]
#[command(name = "pero", version, about, arg_required_else_help = true)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Runs the daemon: it serves the API on the Unix socket and runs the workflows.
    Daemon,
    /// Starts a run of a workflow and prints its run id.
    Run(RunArgs),
    /// Runs the command of one step. The daemon starts it; it is not for a person.
    #[command(hide = true)]
    Wrapper(WrapperArgs),
}

/// Why a command failed.
#[derive(Debug, thiserror::Error)]
enum CommandError {
    #[error(transparent)]
    Clock(#[from] ClockError),
    #[error("cannot build the runtime")]
    Runtime(#[source] std::io::Error),
    #[error(transparent)]
    Settings(#[from] SettingsError),
    #[error(transparent)]
    Daemon(#[from] DaemonError),
    #[error(transparent)]
    Cli(#[from] CliError),
    #[error(transparent)]
    Wrapper(#[from] WrapperError),
}

/// The `Display` text of an error followed, for every source in turn, by `: ` and the
/// `Display` text of the source.
pub(crate) fn chain(error: &dyn Error) -> String {
    let mut text = error.to_string();
    let mut source = error.source();
    while let Some(error) = source {
        text.push_str(": ");
        text.push_str(&error.to_string());
        source = error.source();
    }
    text
}

fn main() -> ExitCode {
    // A wrong usage is found before anything else is done: `clap` writes its message and
    // exits with 2, and with 0 for the help and the version.
    let cli = Cli::parse();
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            // One line, written with one call. If standard error is gone, nothing can be said.
            let line = format!("pero: {}\n", chain(&error));
            let _ = std::io::stderr().write_all(line.as_bytes());
            ExitCode::FAILURE
        }
    }
}

/// Runs a command: the clock, the logger, the one runtime, and the command inside it.
fn run(cli: Cli) -> Result<(), CommandError> {
    let clock = pero_platform::clock_from_env()?;
    logger::install(SharedClock::clone(&clock));

    // The one runtime of the process: one thread, with the I/O driver and the timer, which
    // the clocks need.
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .build_local(Default::default())
        .map_err(CommandError::Runtime)?;
    runtime.block_on(command(cli.command, clock))
}

async fn command(command: Commands, clock: SharedClock) -> Result<(), CommandError> {
    let env = |variable: &str| -> Option<OsString> { std::env::var_os(variable) };
    match command {
        Commands::Daemon => daemon::run(clock, &env).await?,
        Commands::Run(args) => {
            let settings = settings::client(&env)?;
            let client = Client::new(settings.socket);
            let mut out = std::io::stdout().lock();
            pero_api::cli::run(args, &client, &mut out).await?;
        }
        Commands::Wrapper(args) => {
            let mut input = std::io::stdin().lock();
            pero_wrapper::run_wrapper(args, clock, &mut input).await?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
