//! State store: the state interface and its file implementation.
//!
//! All state of Pero is reached through this crate: the daemon and the tests name the
//! interface they need and never a file below the data root. The interface is a small number
//! of traits, one per subject, and the one value [`FileStore`] implements all of them over a
//! data root.
//!
//! [`RunStore`] is the interface for runs: create a run, write its run state and its step
//! states, read every document of a run, list the runs that are not finished, and take a run
//! that nobody owns.
//!
//! [`WorkflowStore`] is the interface for what the daemon keeps per workflow: the accepted
//! version with its record and its copy, the paused state, the last scheduled interval and
//! the audit trail.
//!
//! [`HistoryStore`] is the interface for the run list: one page of the runs of a workflow or
//! of a set of spaces, the newest first, with what the listing could not list beside it.
//! Nothing of the history is kept between two calls.
//!
//! [`LogStore`] is the interface for step logs: the last entries of the log of one attempt,
//! the entries that hold a text, or the entries from a position on, which is how a log is
//! followed. It only reads, and nothing of a log is kept between two calls.
//!
//! The removal of runs is a task of its own.
//!
//! Every method does its work on the thread that calls it, with two exceptions: a listing of
//! the runs hands the pass over its folders to a blocking thread when it is called on a Tokio
//! runtime, and a log, like a listing of the runs, is read on a blocking thread when the
//! call is made on a Tokio runtime. That is the only work of the crate that leaves the
//! calling thread; outside a runtime both run in place too.
//!
//! The crate is plain file handling: it has no code that differs between Linux and macOS and
//! nothing that the compiler cannot check for memory safety, it reads no clock, starts no
//! process, sends no signal, uses no randomness, and neither logs nor prints. A file is
//! written through `pero_platform::write_atomic`, and every other file operation is one of
//! the standard library.

mod error;
mod file;
mod history_store;
mod log_store;
mod store;
mod workflow_store;

pub use error::{
    ChangeWorkflowError, CreateRunError, DataRootError, ListRunsError, ReadLogError,
    ReadStateError, ReadWorkflowError, StorageError, UnlistedRunError, WriteStateError,
    WriteWorkflowError,
};
pub use file::FileStore;
pub use history_store::{
    ForeignEntries, HistoryStore, RUN_LIST_SLACK, RunPage, RunQuery, RunScope, UnlistedRun,
};
pub use log_store::{DamagedLines, LOG_SCAN_LIMIT, LogRead, LogStore};
pub use store::{AttemptFiles, NewRun, RunFiles, RunStore, StepFiles, Take};
pub use workflow_store::{
    Acceptance, AcceptedCopy, AuditTrail, NewVersion, Removal, WorkflowStore,
};
