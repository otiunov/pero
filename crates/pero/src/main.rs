//! Assembly: the `pero` binary, which holds the daemon and every command.
//!
//! Task 020-skeleton built the end-to-end skeleton: the commands `daemon`, `run` and the
//! hidden `wrapper`, on one Tokio `LocalRuntime`. Task 233-ops-wire-prune added the command
//! `prune`, which the module `prune` joins to the cleanup of `pero-ops`, and the global
//! option `--config`. Only this crate parses arguments, reads
//! environment variables and writes to standard output and standard error. The modules
//! `settings`, `backend`, `engine` and `store` are stubs of what no part crate offers yet;
//! they are no interfaces, and task 300 removes them when it joins the parts.

mod backend;
mod daemon;
mod engine;
mod logger;
mod prune;
mod settings;
mod store;

use std::error::Error;
use std::ffi::OsString;
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::error::{ContextKind, ContextValue, ErrorKind};
use clap::{CommandFactory, Parser, Subcommand};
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
    /// The main configuration file. Without it the environment variable PERO_CONFIG names
    /// the file, and without both no file is read.
    #[arg(long, global = true, value_name = "FILE")]
    config: Option<PathBuf>,
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Runs the daemon: it serves the API on the Unix socket and runs the workflows.
    Daemon,
    /// Starts a run of a workflow and prints its run id.
    Run(RunArgs),
    /// Removes what the retention rules no longer keep.
    Prune(pero_ops::PruneArgs),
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
    #[error(transparent)]
    Config(#[from] pero_config::ConfigError),
    #[error(transparent)]
    StepVars(#[from] pero_ops::StepVarsError),
    #[error(transparent)]
    Cleanup(#[from] pero_ops::CleanupError),
    /// What the command `prune` answers in a test build, where the cleanup is not compiled.
    #[cfg(test)]
    #[error("pero prune does not run in a test build of the binary")]
    TestBuild,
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

/// The option that names the main configuration file, as it is written and as an error
/// names it.
const CONFIG_OPTION: &str = "--config";
const CONFIG_ARGUMENT: &str = "'--config <FILE>'";

/// Parses the arguments of the process, the name of the program first.
///
/// The error is the answer of `clap`, the help or the version or a wrong usage, or one of
/// the three wrong usages of the binary, which have the form of an answer of `clap`:
///
/// 1. `clap` puts the usage into most of its wrong usages and leaves it out of some: a
///    value that its parser refuses, such as the space or the workflow of `run`, and an
///    option without its value. Those get the usage of the command of the arguments here,
///    so every wrong usage shows one.
/// 2. `--config` more than once in the command line, also once in front of the command and
///    once behind it, which `clap` accepts.
/// 3. `--config` with a command that reads no configuration file.
/// 4. `--config` with `prune --step`.
fn parse(args: &[OsString]) -> Result<Cli, clap::Error> {
    let cli = Cli::try_parse_from(args).map_err(|mut error| {
        let has_usage = error
            .render()
            .to_string()
            .lines()
            .any(|line| line.starts_with("Usage: "));
        if error.exit_code() == 2 && !has_usage {
            error.insert(
                ContextKind::Usage,
                ContextValue::StyledStr(command_of(args).render_usage()),
            );
        }
        error
    })?;
    if config_count(args) > 1 {
        return Err(refusal(
            args,
            format!("the argument {CONFIG_ARGUMENT} cannot be used multiple times"),
        ));
    }
    if cli.config.is_some() {
        if !reads_config(&cli.command) {
            let mut command = command_of(args);
            let message = format!(
                "the argument {CONFIG_ARGUMENT} cannot be used with the command '{}': the command reads no configuration file",
                command.get_name()
            );
            return Err(command.error(ErrorKind::ArgumentConflict, message));
        }
        if matches!(cli.command, Commands::Prune(prune) if prune.step) {
            return Err(refusal(
                args,
                format!(
                    "the argument {CONFIG_ARGUMENT} cannot be used with '--step': a step takes its settings from its variables"
                ),
            ));
        }
    }
    Ok(cli)
}

/// The built command that the arguments name. The walk starts at `pero` and goes over the
/// arguments behind the name of the program: `--config` is passed over together with its
/// value, an argument that names a command of the command reached so far leads one level
/// down, and the first other argument ends the walk.
fn command_of(args: &[OsString]) -> clap::Command {
    let mut command = Cli::command();
    // Building gives every command its full name, `pero run`, for its usage.
    command.build();
    let mut rest = args.iter().skip(1);
    while let Some(arg) = rest.next() {
        if arg == CONFIG_OPTION {
            // The argument behind it is its value, whatever it reads as.
            rest.next();
            continue;
        }
        if is_config_with_value(arg) {
            continue;
        }
        let name = arg.to_string_lossy();
        match command.find_subcommand(name.as_ref()) {
            Some(found) => command = found.clone(),
            None => break,
        }
    }
    command
}

/// A wrong usage of the binary, in the form, on the stream and with the exit code of an
/// answer of `clap`, with the usage of the command that the arguments name.
fn refusal(args: &[OsString], message: String) -> clap::Error {
    command_of(args).error(ErrorKind::ArgumentConflict, message)
}

/// Whether the argument is the option `--config` with its value behind an equals sign.
fn is_config_with_value(arg: &OsString) -> bool {
    arg.as_encoded_bytes().starts_with(b"--config=")
}

/// How many times the arguments give the option `--config`: among the arguments behind the
/// name of the program and in front of the first `--`, those that are exactly `--config` or
/// begin with `--config=`, compared as bytes.
///
/// The count is exact for every command line that `clap` accepted: the option has no short
/// form and no abbreviation, and `clap` takes no argument that begins with `-` as the value
/// of an option.
fn config_count(args: &[OsString]) -> usize {
    args.iter()
        .skip(1)
        .take_while(|arg| *arg != "--")
        .filter(|arg| *arg == CONFIG_OPTION || is_config_with_value(arg))
        .count()
}

/// Whether the command reads the main configuration file, so that `--config` may be given
/// with it.
///
/// The `match` names every command and has no wildcard arm: a command that a later task
/// adds does not compile until that task says whether it reads a configuration file.
fn reads_config(command: &Commands) -> bool {
    match command {
        Commands::Prune(_) => true,
        // Task 300 gives `daemon` and `run` the configuration and turns these two to
        // `true`. Until then a named file would be ignored without a word, and a daemon
        // would start on other roots than the caller named.
        Commands::Daemon => false,
        Commands::Run(_) => false,
        // The wrapper loads no configuration.
        Commands::Wrapper(_) => false,
    }
}

fn main() -> ExitCode {
    // A wrong usage is found before anything else is done: the message of `clap` is
    // written and the process exits with 2, and with 0 for the help and the version.
    let args: Vec<OsString> = std::env::args_os().collect();
    let cli = match parse(&args) {
        Ok(cli) => cli,
        Err(error) => error.exit(),
    };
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
    runtime.block_on(command(cli.command, cli.config, clock))
}

async fn command(
    command: Commands,
    config: Option<PathBuf>,
    clock: SharedClock,
) -> Result<(), CommandError> {
    let env = |variable: &str| -> Option<OsString> { std::env::var_os(variable) };
    match command {
        Commands::Daemon => daemon::run(clock, &env).await?,
        Commands::Run(args) => {
            let settings = settings::client(&env)?;
            let client = Client::new(settings.socket);
            let mut out = std::io::stdout().lock();
            pero_api::cli::run(args, &client, &mut out).await?;
        }
        Commands::Prune(args) => prune::run(args, config.as_deref(), clock.now()).await?,
        Commands::Wrapper(args) => {
            let mut input = std::io::stdin().lock();
            pero_wrapper::run_wrapper(args, clock, &mut input).await?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
