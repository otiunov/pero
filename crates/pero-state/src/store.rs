//! The interface for the state of runs, and the values that pass through it.

use pero_contracts::api::RunRef;
use pero_contracts::state::{RunContext, RunState, StepKey, StepResult, StepState};

use crate::error::{CreateRunError, ReadStateError, StorageError, WriteStateError};

/// What a run is created from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewRun {
    /// The first run state. It names the run: its space, workflow and run id are the address.
    pub state: RunState,
    /// The run context. It names the same run, and the hash of `workflow`.
    pub context: RunContext,
    /// The bytes of the workflow file the run starts with.
    pub workflow: Vec<u8>,
    /// The first state of every command that already has one, in any order; a key occurs once.
    pub steps: Vec<StepState>,
}

impl NewRun {
    /// The address of the run: the space, the workflow and the run id of `state`.
    pub fn run_ref(&self) -> RunRef {
        RunRef {
            space: self.state.space.clone(),
            workflow: self.state.workflow.clone(),
            run_id: self.state.run_id.clone(),
        }
    }
}

/// The answer of `RunStore::take_run`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Take {
    /// Nobody owned the run. It is owned by this store from now on.
    Taken,
    /// The run already has an owner, and the call changed nothing. With the file store the
    /// owner is this store value.
    Owned,
    /// The run has no marker: it is finished, or it does not exist. Nothing was changed.
    NotActive,
    /// The run had a marker and does not exist: what an interrupted creation leaves.
    /// The marker was removed. Nobody owns the run.
    Leftover,
}

/// The local places of a run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunFiles {
    /// The run folder.
    pub dir: String,
    /// The run context, as a file that a step may read.
    pub context_file: String,
    /// The folder that holds one folder per command of the run, named by its step key.
    pub steps_dir: String,
}

/// The local places of one command of a run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepFiles {
    /// The step folder.
    pub dir: String,
    /// Where the command writes its output files. The store never creates it.
    pub output_dir: String,
}

/// The local places of one attempt of a command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttemptFiles {
    /// Where the wrapper writes the step result of the attempt.
    pub result_file: String,
    /// Where the wrapper writes the log of the attempt.
    pub log_file: String,
}

/// The state of runs. The methods wait; the trait is used through generics and asks for no
/// `Send` (`CLAUDE.md`, "Interfaces that wait").
pub trait RunStore {
    /// Creates a run that is not finished, with its marker. The store owns it afterwards.
    async fn create_run(&self, new: &NewRun) -> Result<(), CreateRunError>;

    /// Replaces the run state of a run that this store owns. A finished status ends the run:
    /// its marker is removed and the store no longer owns it.
    async fn write_run_state(&self, state: &RunState) -> Result<(), WriteStateError>;

    /// Replaces or adds the state of one command of a run that this store owns.
    async fn write_step_state(
        &self,
        run: &RunRef,
        state: &StepState,
    ) -> Result<(), WriteStateError>;

    /// The run state, or `None` when the run does not exist.
    async fn run_state(&self, run: &RunRef) -> Result<Option<RunState>, ReadStateError>;

    /// The run context, or `None` when there is none.
    async fn run_context(&self, run: &RunRef) -> Result<Option<RunContext>, ReadStateError>;

    /// The bytes of the workflow file that the run of this context started with, checked
    /// against the hash that the context names.
    async fn workflow_copy(&self, context: &RunContext) -> Result<Vec<u8>, ReadStateError>;

    /// The state of one command of a run, or `None` when it has none.
    async fn step_state(
        &self,
        run: &RunRef,
        step: &StepKey,
    ) -> Result<Option<StepState>, ReadStateError>;

    /// The states of all commands of a run, in the order of `StepKey`.
    async fn step_states(&self, run: &RunRef) -> Result<Vec<StepState>, ReadStateError>;

    /// The result that the wrapper wrote for one attempt, or `None` when there is none yet.
    async fn step_result(
        &self,
        run: &RunRef,
        step: &StepKey,
        attempt: u32,
    ) -> Result<Option<StepResult>, ReadStateError>;

    /// The runs that have a marker, in the order of `RunRef::list_order`.
    async fn active_runs(&self) -> Result<Vec<RunRef>, StorageError>;

    /// Takes the run if nobody owns it.
    async fn take_run(&self, run: &RunRef) -> Result<Take, StorageError>;

    /// The local places of a run. No input or output: it does not say whether they exist.
    fn run_files(&self, run: &RunRef) -> RunFiles;

    /// The local places of one command of a run. No input or output.
    fn step_files(&self, run: &RunRef, step: &StepKey) -> StepFiles;

    /// The local places of one attempt of a command. No input or output.
    fn attempt_files(&self, run: &RunRef, step: &StepKey, attempt: u32) -> AttemptFiles;
}
