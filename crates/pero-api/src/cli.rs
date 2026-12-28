//! The CLI commands: for each, the `clap` arguments type and the function that runs it.
//!
//! Task 020-skeleton added the one command `pero run`, as small as the end-to-end path needs
//! it. Task 152 owns the growth of this module: the other commands and their options.

use std::collections::BTreeMap;
use std::io::Write;

use pero_contracts::api::RunStartRequest;
use pero_contracts::{SpaceName, WorkflowName};

use crate::client::{Client, ClientError};

/// Starts a run of a workflow and prints its run id.
#[derive(Debug, Clone, clap::Args)]
pub struct RunArgs {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The name of the workflow.
    pub workflow: WorkflowName,
}

/// The command `pero run`.
///
/// It calls `run_start` with the space and the workflow of the arguments and no parameters,
/// writes the run id of the answer and a line feed to `out`, and does not wait for the run.
pub async fn run(args: RunArgs, client: &Client, out: &mut dyn Write) -> Result<(), CliError> {
    let request = RunStartRequest {
        space: args.space,
        workflow: args.workflow,
        params: BTreeMap::new(),
    };
    let response = client.call(&request).await?;
    writeln!(out, "{}", response.run.run_id).map_err(CliError::Output)
}

/// Why a CLI command failed.
#[derive(Debug, thiserror::Error)]
pub enum CliError {
    /// The daemon was not reached, or it answered with an error.
    #[error(transparent)]
    Client(#[from] ClientError),
    /// The output of the command could not be written.
    #[error("cannot write the output")]
    Output(#[source] std::io::Error),
}
