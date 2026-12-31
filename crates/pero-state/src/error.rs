//! The errors of the state store.

use pero_contracts::api::RunRef;
use pero_contracts::state::{ReadError, RunStatus, StepKey, WriteError};
use pero_contracts::step_log::LogPosition;
use pero_contracts::{ContentHash, FormatVersionError, RunId, SpaceName, WorkflowName};

/// The storage refused an operation.
#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    /// A folder could not be created.
    #[error("cannot create the folder {path}")]
    CreateFolder {
        /// The folder that was to be created.
        path: String,
        /// The answer of the system.
        #[source]
        source: std::io::Error,
    },
    /// A folder could not be listed.
    #[error("cannot list the folder {path}")]
    ListFolder {
        /// The folder that was to be listed.
        path: String,
        /// The answer of the system.
        #[source]
        source: std::io::Error,
    },
    /// The store could not tell whether something exists at a path.
    #[error("cannot look at the file {path}")]
    Inspect {
        /// The path that was looked at.
        path: String,
        /// The answer of the system.
        #[source]
        source: std::io::Error,
    },
    /// A file is there and could not be read.
    #[error("cannot read the file {path}")]
    Read {
        /// The file that was to be read.
        path: String,
        /// The answer of the system.
        #[source]
        source: std::io::Error,
    },
    /// A file could not be written.
    #[error("cannot write the file {path}")]
    Write {
        /// The file that was to be written.
        path: String,
        /// Which part of the write failed.
        #[source]
        source: pero_platform::AtomicWriteError,
    },
    /// A file could not be removed.
    #[error("cannot remove the file {path}")]
    Remove {
        /// The file that was to be removed.
        path: String,
        /// The answer of the system.
        #[source]
        source: std::io::Error,
    },
}

/// Why a run was not created.
#[derive(Debug, thiserror::Error)]
pub enum CreateRunError {
    /// The first run state has a finished status.
    #[error(
        "the run {} of the workflow {} in the space {} cannot be created with the status {status}",
        .run.run_id, .run.workflow, .run.space
    )]
    Finished {
        /// The address of the new run.
        run: RunRef,
        /// The status of its first run state.
        status: RunStatus,
    },
    /// The run context names another run than the run state.
    #[error(
        "the run context does not name the run {} of the workflow {} in the space {}",
        .run.run_id, .run.workflow, .run.space
    )]
    ContextMismatch {
        /// The address of the new run.
        run: RunRef,
    },
    /// A step state names another run.
    #[error("the state of the step {step} names the run {found}, not the run {}", .run.run_id)]
    StepMismatch {
        /// The address of the new run.
        run: RunRef,
        /// The key of the step state.
        step: StepKey,
        /// The run id that the step state holds.
        found: RunId,
    },
    /// Two step states have the same key.
    #[error("the step {step} has two states in the new run {}", .run.run_id)]
    DuplicateStep {
        /// The address of the new run.
        run: RunRef,
        /// The key that occurs twice.
        step: StepKey,
    },
    /// The workflow bytes do not have the hash that the run context names.
    #[error(
        "the workflow file of the run {} has the hash {found}, and its run context names {expected}",
        .run.run_id
    )]
    HashMismatch {
        /// The address of the new run.
        run: RunRef,
        /// The hash that the run context names.
        expected: ContentHash,
        /// The hash of the workflow bytes.
        found: ContentHash,
    },
    /// A document could not be turned into the bytes of its file.
    #[error(
        "a document of the run {} of the workflow {} in the space {} cannot be written",
        .run.run_id, .run.workflow, .run.space
    )]
    Encode {
        /// The address of the new run.
        run: RunRef,
        /// Which document was refused, and why.
        #[source]
        source: WriteError,
    },
    /// Something has the name of the run folder already.
    #[error(
        "the run id {} is taken in the workflow {} of the space {}",
        .run.run_id, .run.workflow, .run.space
    )]
    IdTaken {
        /// The address of the new run.
        run: RunRef,
    },
    /// The storage refused an operation.
    #[error(transparent)]
    Storage(#[from] StorageError),
}

/// Why a run state or a step state was not written.
#[derive(Debug, thiserror::Error)]
pub enum WriteStateError {
    /// The store does not own the run: another store value owns it, it is finished, or it
    /// never existed.
    #[error(
        "the run {} of the workflow {} in the space {} is not owned by this store",
        .run.run_id, .run.workflow, .run.space
    )]
    NotOwned {
        /// The run that was to be written.
        run: RunRef,
    },
    /// The step state names another run than the one it was to be stored for.
    #[error("the state of the step {step} names the run {found}, not the run {}", .run.run_id)]
    StepMismatch {
        /// The run that was to be written.
        run: RunRef,
        /// The key of the step state.
        step: StepKey,
        /// The run id that the step state holds.
        found: RunId,
    },
    /// The document could not be turned into the bytes of its file.
    #[error(
        "a document of the run {} of the workflow {} in the space {} cannot be written",
        .run.run_id, .run.workflow, .run.space
    )]
    Encode {
        /// The run that was to be written.
        run: RunRef,
        /// Which document was refused, and why.
        #[source]
        source: WriteError,
    },
    /// The storage refused an operation.
    #[error(transparent)]
    Storage(#[from] StorageError),
}

/// Why a document of a run was not read.
#[derive(Debug, thiserror::Error)]
pub enum ReadStateError {
    /// The file is there and is not a document of its kind that this build reads.
    #[error("the file {path} cannot be used")]
    Document {
        /// The file that was read.
        path: String,
        /// What is wrong with its bytes.
        #[source]
        source: ReadError,
    },
    /// The document is whole and names another run, step or attempt than its place.
    /// `kind` is `StateFile::KIND` of the document, for example `run state`.
    #[error("the {kind} in the file {path} belongs to another place")]
    Misplaced {
        /// The file that was read.
        path: String,
        /// The kind of document.
        kind: &'static str,
    },
    /// The run has no workflow copy.
    #[error("the workflow copy {path} is missing")]
    CopyMissing {
        /// Where the copy must be.
        path: String,
    },
    /// The workflow copy does not have the hash that the run context names.
    #[error("the workflow copy {path} has the hash {found}, and the run context names {expected}")]
    CopyHash {
        /// The file that was read.
        path: String,
        /// The hash that the run context names.
        expected: ContentHash,
        /// The hash of the bytes of the file.
        found: ContentHash,
    },
    /// The storage refused an operation.
    #[error(transparent)]
    Storage(#[from] StorageError),
}

/// Why something of a workflow was not read.
#[derive(Debug, thiserror::Error)]
pub enum ReadWorkflowError {
    /// The file is there and is not a document of its kind that this build reads.
    #[error("the file {path} cannot be used")]
    Document {
        /// The file that was read.
        path: String,
        /// What is wrong with its bytes.
        #[source]
        source: ReadError,
    },
    /// The document is whole and names another space or workflow than its place.
    /// `kind` is `StateFile::KIND` of the document, for example `accepted workflow`.
    #[error("the {kind} in the file {path} belongs to another place")]
    Misplaced {
        /// The file that was read.
        path: String,
        /// The kind of document.
        kind: &'static str,
    },
    /// The record is there and the accepted copy that it names is not.
    #[error("the accepted copy {path} is missing")]
    CopyMissing {
        /// Where the copy must be.
        path: String,
    },
    /// The accepted copy does not have the hash that its record names.
    #[error("the accepted copy {path} has the hash {found}, and its record names {expected}")]
    CopyHash {
        /// The file that was read.
        path: String,
        /// The hash that the record names.
        expected: ContentHash,
        /// The hash of the bytes of the file.
        found: ContentHash,
    },
    /// The accepted copy has the hash of its record and is not UTF-8 text.
    #[error("the accepted copy {path} is not UTF-8 text")]
    CopyNotText {
        /// The file that was read.
        path: String,
    },
    /// The storage refused an operation.
    #[error(transparent)]
    Storage(#[from] StorageError),
}

/// Why a workflow was not accepted or not removed.
#[derive(Debug, thiserror::Error)]
pub enum ChangeWorkflowError {
    /// The base version of the caller is not the accepted version. `found` is the accepted
    /// version, or `None` when the workflow does not exist.
    #[error(
        "the workflow {workflow} of the space {space} is not at the version {base}: {}",
        accepted_version(.found)
    )]
    Conflict {
        /// The space of the workflow.
        space: SpaceName,
        /// The workflow.
        workflow: WorkflowName,
        /// The base version of the caller.
        base: u32,
        /// The accepted version, if the workflow exists.
        found: Option<u32>,
    },
    /// The last version of the workflow is the greatest number there is.
    #[error(
        "the workflow {workflow} of the space {space} has the version 4294967295, and there is no next one"
    )]
    VersionOverflow {
        /// The space of the workflow.
        space: SpaceName,
        /// The workflow.
        workflow: WorkflowName,
    },
    /// The audit trail of the workflow holds the greatest number there is.
    #[error(
        "the audit trail of the workflow {workflow} of the space {space} has the number 4294967295, and there is no next one"
    )]
    AuditFull {
        /// The space of the workflow.
        space: SpaceName,
        /// The workflow.
        workflow: WorkflowName,
    },
    /// A document could not be turned into the bytes of its file.
    #[error("a document of the workflow {workflow} of the space {space} cannot be written")]
    Encode {
        /// The space of the workflow.
        space: SpaceName,
        /// The workflow.
        workflow: WorkflowName,
        /// Which document was refused, and why.
        #[source]
        source: WriteError,
    },
    /// A record or a tombstone that the change must read is there and cannot be used, and
    /// the change does not get past it: the document has a newer format, or the file is
    /// damaged and the call has a base version.
    #[error("the file {path} cannot be used")]
    Document {
        /// The file that was read.
        path: String,
        /// What is wrong with its bytes.
        #[source]
        source: ReadError,
    },
    /// A document that the change must read names another space or workflow than its place.
    #[error("the {kind} in the file {path} belongs to another place")]
    Misplaced {
        /// The file that was read.
        path: String,
        /// The kind of document.
        kind: &'static str,
    },
    /// The storage refused an operation.
    #[error(transparent)]
    Storage(#[from] StorageError),
}

/// The second half of the message of a conflict: what the accepted version is.
fn accepted_version(found: &Option<u32>) -> String {
    match found {
        Some(version) => format!("its accepted version is {version}"),
        None => "it does not exist".to_owned(),
    }
}

/// Why a paused state or a last interval was not written.
#[derive(Debug, thiserror::Error)]
pub enum WriteWorkflowError {
    /// The workflow that the document names does not exist.
    #[error("the workflow {workflow} does not exist in the space {space}")]
    NotFound {
        /// The space that the document names.
        space: SpaceName,
        /// The workflow that the document names.
        workflow: WorkflowName,
    },
    /// The document could not be turned into the bytes of its file.
    #[error("a document of the workflow {workflow} of the space {space} cannot be written")]
    Encode {
        /// The space that the document names.
        space: SpaceName,
        /// The workflow that the document names.
        workflow: WorkflowName,
        /// Why the document was refused.
        #[source]
        source: WriteError,
    },
    /// The storage refused an operation.
    #[error(transparent)]
    Storage(#[from] StorageError),
}

/// Why a path cannot be a data root.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DataRootError {
    /// The path does not start with a slash.
    #[error("the data root {path:?} is not an absolute path")]
    NotAbsolute {
        /// The path as it was given.
        path: String,
    },
}

/// Why an address is not a run that the list can show.
#[derive(Debug, thiserror::Error)]
pub enum UnlistedRunError {
    /// A run folder or a marker is there, and no run state: the run does not exist.
    #[error("the run has no run state: nothing is at {path}")]
    NoRunState {
        /// Where the run state would be.
        path: String,
    },
    /// The run state is there and the run context is not.
    #[error("the run has no run context: nothing is at {path}")]
    NoRunContext {
        /// Where the run context would be.
        path: String,
    },
    /// Something that is no folder is where a folder on the way to the run should be.
    #[error("the entry {path} is not a folder")]
    NotAFolder {
        /// The entry that is no folder.
        path: String,
    },
    /// Something that is no regular file is where a document of the run should be.
    #[error("the entry {path} is not a regular file")]
    NotAFile {
        /// The entry that is no regular file.
        path: String,
    },
    /// The file is there and is not a document of its kind that this build reads.
    #[error("the file {path} cannot be used")]
    Document {
        /// The file.
        path: String,
        /// What is wrong with it.
        #[source]
        source: ReadError,
    },
    /// The document is whole and names another run than its place.
    #[error("the {kind} in the file {path} belongs to another place")]
    Misplaced {
        /// The file.
        path: String,
        /// `StateFile::KIND` of the document: `run state` or `run context`.
        kind: &'static str,
    },
    /// The storage refused a look or a read for this run.
    #[error(transparent)]
    Storage(#[from] StorageError),
}

/// Why a listing gave no page.
#[derive(Debug, thiserror::Error)]
pub enum ListRunsError {
    /// Something that is no folder is at `<root>/runs` or at `<root>/active`.
    #[error("the entry {path} is not a folder")]
    NotAFolder {
        /// The entry that is no folder.
        path: String,
    },
    /// The pass over the folders did not finish on its thread.
    #[error("the listing of the runs did not finish")]
    Worker {
        /// What the runtime says of the task.
        #[source]
        source: tokio::task::JoinError,
    },
    /// The storage refused a look or a listing of a folder.
    #[error(transparent)]
    Storage(#[from] StorageError),
}

/// Why a step log was not read.
#[derive(Debug, thiserror::Error)]
pub enum ReadLogError {
    /// The command has no state in the run: the run does not exist, or it has no such
    /// command. `path` is where the step state would be.
    #[error("the step has no state: nothing is at {path}")]
    NoStepState {
        /// Where the step state would be.
        path: String,
    },
    /// The command has no attempt with the number asked for. `attempt` is the number of
    /// the request, and `None` when the request names none and the command has no attempt.
    #[error("the step {step} of the run {} has {}", .run.run_id, missing_attempt(.attempt))]
    NoAttempt {
        /// The run of the request.
        run: RunRef,
        /// The command of the request.
        step: StepKey,
        /// The number of the request.
        attempt: Option<u32>,
    },
    /// The attempt has ended, and nothing is where its log would be.
    #[error("the log {path} of an attempt that has ended is missing")]
    NoLog {
        /// Where the log would be.
        path: String,
    },
    /// `after` is not a position of the log.
    #[error("{after} is not a position of the log {path}")]
    NotAPosition {
        /// The log.
        path: String,
        /// The position of the request.
        after: LogPosition,
    },
    /// Something that is no regular file is where the log should be.
    #[error("the entry {path} is not a regular file")]
    NotAFile {
        /// The entry.
        path: String,
    },
    /// The file does not begin with the header of a step log.
    #[error("the file {path} does not begin with the header of a step log")]
    NotALog {
        /// The file.
        path: String,
    },
    /// The log was written by a newer Pero.
    #[error("the step log {path} has a format that this version of Pero does not read")]
    Unsupported {
        /// The file.
        path: String,
        /// The format version that was found, and the newest one that is read.
        #[source]
        source: FormatVersionError,
    },
    /// The header names a note, and no note is at that place.
    #[error("the step log {path} has no note at the position {at} that its header names")]
    NoNote {
        /// The file.
        path: String,
        /// The position that the header names.
        at: LogPosition,
    },
    /// The bytes that one call may read hold no line feed, and they are not the whole of
    /// what was to be read.
    #[error("the step log {path} has 67108864 bytes without a line feed")]
    NoLineEnd {
        /// The file.
        path: String,
    },
    /// The step state could not be read: the error that `RunStore::step_state` gives for
    /// the same run and command.
    #[error(transparent)]
    State(#[from] ReadStateError),
    /// The reading did not finish on its thread.
    #[error("the reading of the step log did not finish")]
    Worker {
        /// What the runtime says of the task.
        #[source]
        source: tokio::task::JoinError,
    },
    /// The storage refused the look at the log, its open or a read of it.
    #[error(transparent)]
    Storage(#[from] StorageError),
}

/// Why a call of the cleanup did not do its work.
#[derive(Debug, thiserror::Error)]
pub enum PruneError {
    /// The process does not run as the user that owns the data root. Nothing below the data
    /// root was looked at.
    #[error(
        "the data root {path} belongs to the user {owner}, and the cleanup runs as the user {user}"
    )]
    NotOwner {
        /// The data root.
        path: String,
        /// The user id of its owner.
        owner: u32,
        /// The effective user id of the process.
        user: u32,
    },
    /// Something that is no folder is at `<root>/runs`, at `<root>/active` or, for a
    /// failure that a sweep went past, in the place of a folder above a parked folder.
    #[error("the entry {path} is not a folder")]
    NotAFolder {
        /// The entry that is no folder.
        path: String,
    },
    /// The run folder could not be given its parked name. Nothing was changed.
    #[error("cannot move the folder {from} to {to}")]
    Park {
        /// The run folder.
        from: String,
        /// The parked name it was to get.
        to: String,
        /// The answer of the system.
        #[source]
        source: std::io::Error,
    },
    /// A parked folder could not be removed, or not all of it. A later sweep removes what
    /// is left.
    #[error("cannot remove the folder {path}")]
    RemoveFolder {
        /// The parked folder.
        path: String,
        /// The answer of the system.
        #[source]
        source: std::io::Error,
    },
    /// The work did not finish on its thread.
    #[error("the cleanup did not finish")]
    Worker {
        /// What the runtime says of the task.
        #[source]
        source: tokio::task::JoinError,
    },
    /// The storage refused a look, a listing, a read or the removal of a file.
    #[error(transparent)]
    Storage(#[from] StorageError),
}

/// A method of `CommandStore` failed.
///
/// Every text but the one of `NotOwned` names a path of the layout: the text of such an
/// error belongs in the daemon log and in no answer that a client reads.
#[derive(Debug, thiserror::Error)]
pub enum CommandError {
    /// The value made no place for this command, or has removed it.
    #[error("this store value has no place for the command {command}")]
    NotOwned {
        /// The command of the call.
        command: RunId,
    },
    /// `create_command`: the value owns the place already, or something has its name.
    #[error("the place {path} of the command {command} exists already")]
    IdTaken {
        /// The command of the call.
        command: RunId,
        /// The place of the command.
        path: String,
    },
    /// `commands`, a place or a parked name is something that is no folder: a symbolic
    /// link, whatever it leads to, a file, or anything else.
    #[error("the entry {path} is not a folder")]
    NotAFolder {
        /// The entry that is no folder.
        path: String,
    },
    /// The entry at the name of the result file is no regular file.
    #[error("the entry {path} is not a regular file")]
    NotAFile {
        /// The entry.
        path: String,
    },
    /// The result file is no step result that this version reads.
    #[error("the file {path} cannot be used")]
    Document {
        /// The result file.
        path: String,
        /// Why its bytes are no step result.
        #[source]
        source: ReadError,
    },
    /// The step result in the place names another command.
    #[error("the step result in the file {path} names {found}, and not the command of its place")]
    Misplaced {
        /// The result file.
        path: String,
        /// The id that the step result names.
        found: RunId,
    },
    /// The rename of a place to its parked name failed. Nothing was changed.
    #[error("cannot move the folder {from} to {to}")]
    Park {
        /// The place.
        from: String,
        /// The parked name it was to get.
        to: String,
        /// The answer of the system.
        #[source]
        source: std::io::Error,
    },
    /// The removal of a parked folder failed, or not all of it went. The same call made
    /// again removes what is left, and so does a sweep.
    #[error("cannot remove the folder {path}")]
    RemoveFolder {
        /// The parked folder.
        path: String,
        /// The answer of the system.
        #[source]
        source: std::io::Error,
    },
    /// What the read of the log reports, as `LogStore::read_log` reports it.
    #[error(transparent)]
    Log(#[from] ReadLogError),
    /// Any other file operation failed.
    #[error(transparent)]
    Storage(#[from] StorageError),
}

/// The end of the message of a missing attempt: which attempt the command does not have.
fn missing_attempt(attempt: &Option<u32>) -> String {
    match attempt {
        Some(number) => format!("no attempt {number}"),
        None => "no attempt".to_owned(),
    }
}
