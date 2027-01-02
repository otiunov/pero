//! The CLI commands: for each, the `clap` arguments type and the function that runs it.
//!
//! Task 020-skeleton added the one command `pero run`. Task 152-cli added the rules that every
//! client command keeps, and the commands of the daemon group in [`daemon`]:
//!
//! - A command does its work through the [`Client`] it is given and writes only to its writer:
//!   a text for a person, or with `--json` the answer of the daemon as one line of JSON.
//! - It writes at most once, with one `write_all`, after its last request was answered.
//! - A failure is a [`CliError`]; the binary turns it into one line and the exit code 1.
//! - A failure that a difference of versions explains is checked against `daemon_status`.
//! - No text of an answer reaches the writer with a character that can change a terminal:
//!   [`safe_text`], and the same rule for the JSON line.
//!
//! A later command is a module beside [`daemon`], with an arguments type that flattens
//! [`OutputArgs`] and a function of the same signature.

mod daemon;
pub(crate) mod run_changes;
pub(crate) mod text;

use std::io::Write;

use pero_contracts::api::{Command, ErrorCode, ResponseError, RunStartRequest};
use pero_contracts::{SpaceName, WorkflowName};

use crate::client::{Client, ClientError};

pub use daemon::{ReloadArgs, SecretsArgs, StatusArgs, VarsArgs, reload, secrets, status, vars};
pub use run_changes::{CancelArgs, ParamArgs, RerunArgs, ResumeArgs, cancel, rerun, resume};
pub use text::safe_text;

/// The version of this build of pero, as `daemon_status` of a daemon of the same build names it.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The option that every client command has.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, clap::Args)]
pub struct OutputArgs {
    /// Print the answer of the daemon as one line of JSON, for a script.
    #[arg(long)]
    pub json: bool,
}

/// The arguments of `pero run`.
#[derive(Debug, Clone, PartialEq, Eq, clap::Args)]
pub struct RunArgs {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The name of the workflow.
    pub workflow: WorkflowName,
    #[command(flatten)]
    pub output: OutputArgs,
    #[command(flatten)]
    pub params: ParamArgs,
}

/// The command `pero run`.
///
/// Without `--param` it calls `run_start` with the space and the workflow of the arguments
/// and no parameters. With `--param` it first calls `workflow_show` for the definitions of
/// the parameters and sends each value in the type that its definition names. It does not
/// wait for the run. For a person it writes the run id of the answer and a line feed, and
/// with `--json` the answer.
pub async fn run(args: RunArgs, client: &Client, out: &mut dyn Write) -> Result<(), CliError> {
    let params = run_changes::typed(client, &args.space, &args.workflow, args.params).await?;
    let request = RunStartRequest {
        space: args.space,
        workflow: args.workflow,
        params,
    };
    let response = ask(client, &request).await?;
    let text = if args.output.json {
        text::json_line::<RunStartRequest>(&response)?
    } else {
        format!("{}\n", response.run.run_id)
    };
    emit(out, &text)
}

/// Why a client command failed.
#[derive(Debug, thiserror::Error)]
pub enum CliError {
    /// The daemon gave no answer, or answered with an error.
    #[error(transparent)]
    Client(#[from] ClientError),

    /// The output could not be written.
    #[error("cannot write the output")]
    Output(#[source] std::io::Error),

    /// The daemon answered with something that this pero does not read, and it names the
    /// version of this pero or none.
    ///
    /// The cause is a field and no source: the text of `ResponseError::Malformed` already
    /// holds the text of its own cause, and a chain would write it twice.
    #[error("{error}")]
    Unreadable {
        /// `ResponseError::Malformed`, whose text already holds the text of its cause.
        error: ResponseError,
    },

    /// A request failed in a way that a difference of versions explains, and the daemon
    /// names another version than this pero.
    ///
    /// The failure is a field and no source, for the reason given at `Unreadable`.
    #[error(
        "{error}: the daemon has the version {daemon} and this pero has the version {client}, so the daemon has to be restarted"
    )]
    OtherVersion {
        /// The version that `daemon_status` names.
        daemon: String,
        /// `VERSION`.
        client: &'static str,
        /// The failure of the request.
        error: Box<ClientError>,
    },

    /// An answer could not be written as JSON.
    #[error("cannot write the answer of {command} as JSON")]
    Json {
        /// `Command::NAME`.
        command: &'static str,
        /// The error of the JSON writer.
        #[source]
        source: serde_json::Error,
    },

    /// A reload rejected at least one entry. The entries were written.
    #[error("the reload has rejected entries: {rejected} of {entries}")]
    Rejected {
        /// How many entries have the outcome `rejected`.
        rejected: usize,
        /// How many entries the answer has.
        entries: usize,
    },
}

/// One request of a command: the answer, or the failure as the command returns it.
///
/// A failure ends the command, so the version of the daemon is asked at most once in a
/// command. Nothing is retried.
async fn ask<C: Command>(client: &Client, request: &C) -> Result<C::Response, CliError> {
    match client.call(request).await {
        Ok(response) => Ok(response),
        Err(error) => Err(explain(client, error).await),
    }
}

/// The failure of a request as a command returns it. This is the one place that asks the
/// version of the daemon: after an answer that does not read, and after `unknown_command` or
/// `bad_request` for a request that this pero built.
async fn explain(client: &Client, error: ClientError) -> CliError {
    let a_version_may_explain_it = match &error {
        ClientError::Response(ResponseError::Malformed { .. }) => true,
        ClientError::Response(ResponseError::Api(api)) => {
            matches!(api.code, ErrorCode::UnknownCommand | ErrorCode::BadRequest)
        }
        ClientError::Connect { .. }
        | ClientError::Request { .. }
        | ClientError::Transport { .. }
        | ClientError::Encode { .. } => false,
    };
    if !a_version_may_explain_it {
        return CliError::Client(error);
    }
    match client.daemon_version().await {
        Some(daemon) if daemon != VERSION => CliError::OtherVersion {
            daemon,
            client: VERSION,
            error: Box::new(error),
        },
        Some(_) | None => match error {
            ClientError::Response(error @ ResponseError::Malformed { .. }) => {
                CliError::Unreadable { error }
            }
            other => CliError::Client(other),
        },
    }
}

/// The one write of a command. A text without a character is not written.
fn emit(out: &mut dyn Write, text: &str) -> Result<(), CliError> {
    if text.is_empty() {
        return Ok(());
    }
    out.write_all(text.as_bytes()).map_err(CliError::Output)
}
