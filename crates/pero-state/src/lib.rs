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
//! [`PruneStore`] is the interface for the cleanup: the runs with the oldest first, how one
//! run stands, the removal of one run folder, of the logs of one run and of what a dead
//! cleanup or a dead writer left, and the size of everything below `runs`. It is the only
//! interface that removes a run, it never removes a run that has a marker, and it removes
//! only for the user that owns the data root.
//!
//! [`CommandStore`] is the interface for a command that belongs to no run, which is the
//! probe of a check and the notification of the reload gate: make a place for the two files
//! of the wrapper, `<data root>/commands/<command id>`, read the step result and the end of
//! the log in it, remove it, and sweep what an earlier daemon process left. Only the daemon
//! calls it. A value owns a place in memory from its creation until its removal, nothing of
//! such a command is kept, and no method follows a link below the data root.
//!
//! Every method does its work on the thread that calls it, with four exceptions: a listing
//! of the runs hands the pass over its folders to a blocking thread when it is called on a
//! Tokio runtime, a log, like a listing of the runs, is read on a blocking thread when the
//! call is made on a Tokio runtime, the log of a command without a run is read the same
//! way, and every method of the cleanup but `run_standing` does its work on a blocking
//! thread when it is called on a Tokio runtime. That is the only work of the crate that
//! leaves the calling thread; outside a runtime all of it runs in place too.
//!
//! The crate is plain file handling: it has no code that differs between Linux and macOS and
//! nothing that the compiler cannot check for memory safety, it reads no clock, starts no
//! process, sends no signal, uses no randomness, and neither logs nor prints. A file is
//! written through `pero_platform::write_atomic`, the cleanup asks the platform module for
//! the user of the process, and every other file operation is one of the standard library.

mod command_store;
mod error;
mod file;
mod history_store;
mod log_store;
mod prune_store;
mod store;
mod workflow_store;

pub use command_store::{CommandFiles, CommandStore, CommandSweep};
pub use error::{
    ChangeWorkflowError, CommandError, CreateRunError, DataRootError, ListRunsError, PruneError,
    ReadLogError, ReadStateError, ReadWorkflowError, StorageError, UnlistedRunError,
    WriteStateError, WriteWorkflowError,
};
pub use file::FileStore;
pub use history_store::{
    ForeignEntries, HistoryStore, RUN_LIST_SLACK, RunPage, RunQuery, RunScope, UnlistedRun,
};
pub use log_store::{DamagedLines, LOG_SCAN_LIMIT, LogRead, LogStore};
pub use prune_store::{
    BlockReason, LogsRemoval, OLD_RUNS_MAX, OldRuns, OldRunsQuery, PRUNE_GRACE, PruneStore,
    RunRemoval, RunStanding, Sweep, TreeSize,
};
pub use store::{AttemptFiles, NewRun, RunFiles, RunStore, StepFiles, Take};
pub use workflow_store::{
    Acceptance, AcceptedCopy, AuditTrail, NewVersion, Removal, WorkflowStore,
};
