//! The error types of the engine, and the two fixed texts of `Attempt::detail`.
//!
//! Every cause is boxed, so that an error value of this crate stays small.

use pero_config::{SecretsError, WorkdirError};
use pero_contracts::api::RunRef;
use pero_contracts::state::StepKey;
use pero_contracts::workflow::{ParamName, ParamValueError, SecretName};
use pero_contracts::{SpaceName, WorkflowName};
use pero_state::{CreateRunError, ReadWorkflowError, WriteStateError};
use pero_workflow::FileError;
use pero_wrapper::StartError;

/// Why a run was not started.
#[derive(Debug, thiserror::Error)]
pub enum StartRunError {
    /// The configuration has no space of this name.
    #[error("the space {space} is not known")]
    UnknownSpace {
        /// The space that was asked for.
        space: SpaceName,
    },
    /// The store has no accepted version of the workflow.
    #[error("the workflow {workflow} has no accepted version in the space {space}")]
    NoWorkflow {
        /// The space of the workflow.
        space: SpaceName,
        /// The workflow that was asked for.
        workflow: WorkflowName,
    },
    /// The store could not read the accepted version.
    #[error("cannot read the accepted workflow {workflow} of the space {space}")]
    ReadWorkflow {
        /// The space of the workflow.
        space: SpaceName,
        /// The workflow that was asked for.
        workflow: WorkflowName,
        /// The answer of the store.
        #[source]
        source: Box<ReadWorkflowError>,
    },
    /// The accepted copy does not pass the check of the workflow format.
    #[error(
        "the accepted copy of the workflow {workflow} of the space {space}, version {version}, is not valid"
    )]
    Workflow {
        /// The space of the workflow.
        space: SpaceName,
        /// The workflow that was asked for.
        workflow: WorkflowName,
        /// The version of the accepted record.
        version: u32,
        /// The answer of the check.
        #[source]
        source: Box<FileError>,
    },
    /// The caller gave a value for a parameter that the workflow does not declare.
    #[error("the workflow {workflow} has no parameter {name}")]
    UnknownParam {
        /// The workflow.
        workflow: WorkflowName,
        /// The first such name, in the order of the names.
        name: ParamName,
    },
    /// The value that the caller gave does not fit the parameter.
    #[error("the value of the parameter {name} of the workflow {workflow} is refused")]
    ParamValue {
        /// The workflow.
        workflow: WorkflowName,
        /// The parameter.
        name: ParamName,
        /// Why the value is refused. It names the value; a parameter value is no secret.
        #[source]
        source: Box<ParamValueError>,
    },
    /// The text that the caller gave holds the character U+0000, which no environment
    /// variable can hold.
    #[error("the value of the parameter {name} of the workflow {workflow} holds a NUL character")]
    ParamNul {
        /// The workflow.
        workflow: WorkflowName,
        /// The parameter.
        name: ParamName,
    },
    /// The store refused the creation of the run.
    #[error("cannot create a run of the workflow {workflow} of the space {space}")]
    Create {
        /// The space of the workflow.
        space: SpaceName,
        /// The workflow.
        workflow: WorkflowName,
        /// The answer of the store.
        #[source]
        source: Box<CreateRunError>,
    },
    /// Every run id that was tried is taken.
    #[error("no free run id for the workflow {workflow} of the space {space} after {tried} tries")]
    IdsTaken {
        /// The space of the workflow.
        space: SpaceName,
        /// The workflow.
        workflow: WorkflowName,
        /// How many ids were tried: `RUN_ID_TRIES`.
        tried: u32,
    },
}

/// Why the engine stopped driving a run before it had a finished status.
#[derive(Debug, thiserror::Error)]
pub enum RunError {
    /// The store refused a write of the run state.
    #[error("cannot write the state of the run {}", .run.run_id)]
    WriteRunState {
        /// The run.
        run: RunRef,
        /// The answer of the store.
        #[source]
        source: Box<WriteStateError>,
    },
    /// The store refused a write of a step state.
    #[error("cannot write the state of the step {step} of the run {}", .run.run_id)]
    WriteStepState {
        /// The run.
        run: RunRef,
        /// The command of the run.
        step: StepKey,
        /// The answer of the store.
        #[source]
        source: Box<WriteStateError>,
    },
    /// A step waits, nothing runs and nothing could start it. A workflow that passed the
    /// check never comes here.
    #[error("the run {} has a step that waits and nothing that could start it", .run.run_id)]
    Stuck {
        /// The run.
        run: RunRef,
    },
    /// A command of a hook or of a notification left no result, and the wait for its wrapper
    /// failed: the wrapper may still run, so the run is not finished.
    #[error("the command {step} of the run {} left no result and its wrapper was not seen to end", .run.run_id)]
    Unsettled {
        /// The run.
        run: RunRef,
        /// The command.
        step: StepKey,
    },
    /// The run task ended without an answer: it panicked, or the runtime was dropped.
    #[error("the task of the run {} ended without an answer", .run.run_id)]
    Gone {
        /// The run.
        run: RunRef,
    },
}

/// Why an attempt could not be started. `error_line` of it is the `detail` of the attempt.
#[derive(Debug, thiserror::Error)]
pub enum StepStartError {
    /// The settings of the step give no timeout, and no command starts without one.
    #[error("the step {step} has no timeout")]
    NoTimeout {
        /// The command of the run.
        step: StepKey,
    },
    /// A secret of the step would take the place of a variable that Pero sets.
    #[error("the secret {name} has a reserved name and cannot be passed to a step")]
    ReservedSecret {
        /// The first such name, in the order of the step's list.
        name: SecretName,
    },
    /// The lookup refused the working directory.
    #[error("cannot find the working directory")]
    Workdir(#[source] Box<WorkdirError>),
    /// The blocking task of the lookup did not return.
    #[error("the lookup of the working directory did not finish")]
    WorkdirLookup,
    /// The output folder could not be created, or something that is no folder is in its place.
    #[error("cannot create the output folder {path}")]
    OutputDir {
        /// The path of the output folder.
        path: String,
        /// The answer of the system to the creation.
        #[source]
        source: std::io::Error,
    },
    /// The provider gave no secrets.
    #[error("cannot fetch the secrets")]
    Secrets(#[source] Box<SecretsError>),
    /// The launcher could not start the wrapper.
    #[error("cannot start the wrapper")]
    Launch(#[source] Box<StartError>),
}

/// The detail of an attempt whose wrapper ended and left no result.
pub const DETAIL_NO_RESULT: &str = "the process is gone and left no result";

/// The beginning of the detail of an attempt whose result cannot be read; the line of the
/// error follows.
pub const DETAIL_BAD_RESULT: &str = "the step result cannot be used: ";
