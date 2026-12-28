//! The errors of the state store.

use pero_contracts::api::RunRef;
use pero_contracts::state::{ReadError, RunStatus, StepKey, WriteError};
use pero_contracts::{ContentHash, RunId};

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
