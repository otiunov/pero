//! The interface for what the daemon keeps per workflow, and the values that pass through it.

use pero_contracts::state::{
    AcceptedThrough, AcceptedWorkflow, Actor, AuditRecord, LastInterval, PausedState,
};
use pero_contracts::{SpaceName, Timestamp, WorkflowName};

use crate::error::{ChangeWorkflowError, ReadWorkflowError, StorageError, WriteWorkflowError};

/// A workflow file that the caller has decided to accept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewVersion {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The workflow. The store does not look for the name in `yaml`.
    pub workflow: WorkflowName,
    /// The text of the workflow file. Its bytes become the accepted copy, unchanged.
    pub yaml: String,
    /// The time of the command.
    pub accepted_at: Timestamp,
    /// Who asked for it.
    pub accepted_by: Actor,
    /// Through what the file comes.
    pub through: AcceptedThrough,
    /// The root of the source of the file, if it has one.
    pub source_root: Option<String>,
    /// The file it was read from, for a file of a folder-managed space.
    pub source_file: Option<String>,
}

/// The answer of `WorkflowStore::accept_workflow`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Acceptance {
    /// The record before the call; `None` when the workflow did not exist, and when its
    /// record was damaged.
    pub previous: Option<AcceptedWorkflow>,
    /// The record after the call.
    pub accepted: AcceptedWorkflow,
    /// The path of the record or of the tombstone that was damaged, when the call took the
    /// version number from what survives of the workflow. `None` in every other call.
    pub damaged: Option<String>,
}

/// The answer of `WorkflowStore::remove_workflow`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Removal {
    /// The workflow did not exist. Nothing was changed.
    Absent,
    /// The workflow was removed. This was its record.
    Removed(AcceptedWorkflow),
    /// The workflow was removed, and its record was damaged.
    RemovedDamaged {
        /// The path of the record.
        path: String,
        /// The last version that the surviving files of the workflow name, or 0 when they
        /// name none.
        version: u32,
    },
}

/// An accepted workflow: its record and the text of its accepted copy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcceptedCopy {
    /// The record.
    pub record: AcceptedWorkflow,
    /// The text of the accepted copy. Its hash is `record.hash`.
    pub yaml: String,
}

/// The audit trail of one workflow.
#[derive(Debug)]
pub struct AuditTrail {
    /// The records that could be read, the oldest first.
    pub records: Vec<AuditRecord>,
    /// One error for every record file that could not be used, in the order of the files.
    pub damaged: Vec<ReadWorkflowError>,
}

/// What the daemon keeps per workflow. The methods wait; the trait is used through generics
/// and asks for no `Send` (`CLAUDE.md`, "Interfaces that wait").
///
/// The six methods that change something (`accept_workflow`, `remove_workflow`,
/// `write_paused_state`, `remove_paused_state`, `write_last_interval`,
/// `remove_last_interval`) are for the daemon alone: it is the one writer.
pub trait WorkflowStore {
    /// Makes the file the accepted version of its workflow, or, when its text is the
    /// accepted one, lets the record take the source of this call. With a base version
    /// the call is refused unless that is the accepted version. Without one, the file
    /// also replaces a record that is damaged.
    async fn accept_workflow(
        &self,
        new: &NewVersion,
        base_version: Option<u32>,
    ) -> Result<Acceptance, ChangeWorkflowError>;

    /// Removes a workflow: its record and its accepted copy. Its paused state, its last
    /// interval, its audit trail and its version count stay.
    async fn remove_workflow(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
        at: Timestamp,
        by: &Actor,
    ) -> Result<Removal, ChangeWorkflowError>;

    /// The record of a workflow, or `None` when the workflow does not exist.
    async fn accepted_record(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<Option<AcceptedWorkflow>, ReadWorkflowError>;

    /// The record of a workflow with the text of its accepted copy, checked against the
    /// hash of the record; `None` when the workflow does not exist.
    async fn accepted_workflow(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<Option<AcceptedCopy>, ReadWorkflowError>;

    /// The workflows that exist in a space, in ascending order.
    async fn workflow_names(&self, space: &SpaceName) -> Result<Vec<WorkflowName>, StorageError>;

    /// The paused state of a workflow, or `None` when it has none.
    async fn paused_state(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<Option<PausedState>, ReadWorkflowError>;

    /// Replaces the paused state of the workflow that the document names.
    async fn write_paused_state(&self, state: &PausedState) -> Result<(), WriteWorkflowError>;

    /// Removes the paused state of a workflow, whether or not the workflow exists. A
    /// workflow without one follows the default of its space.
    async fn remove_paused_state(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<(), StorageError>;

    /// The last scheduled interval of a workflow, or `None` when it has none.
    async fn last_interval(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<Option<LastInterval>, ReadWorkflowError>;

    /// Replaces the last scheduled interval of the workflow that the document names.
    async fn write_last_interval(&self, last: &LastInterval) -> Result<(), WriteWorkflowError>;

    /// Removes the last scheduled interval of a workflow, whether or not the workflow
    /// exists.
    async fn remove_last_interval(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<(), StorageError>;

    /// The audit trail of a workflow, the oldest record first.
    async fn audit_trail(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<AuditTrail, StorageError>;
}
