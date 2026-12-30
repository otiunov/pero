//! State file types. Owned by task 012-contracts-state.
//!
//! A state file is one JSON document in UTF-8: an object whose first member, `format`, is the
//! format version of that kind of file. There are nine kinds, each a type that implements
//! [`StateFile`]: [`RunState`], [`StepState`], [`StepResult`], [`RunContext`],
//! [`ActiveRunMarker`], [`LastInterval`], [`PausedState`], [`AcceptedWorkflow`] and
//! [`AuditRecord`]. Every kind has exactly one writer: the wrapper writes the step result and
//! the daemon writes the rest.
//!
//! [`StateFile::to_json`] and [`StateFile::from_json`] turn a document into the bytes of its
//! file and back. The module names no file and no folder: where a document lives is the
//! business of the state store.
//!
//! The types are plain data. Each member is valid by its own type; rules that span several
//! members, such as “a finished run has an end time”, are the meaning of the members, written
//! in their documentation, and are kept by the code that writes the files. A sentence that
//! begins with “Present” or “Absent” says what the writer does; the types do not check it.
//!
//! A writer fills the member `format` from the constant, as in `format: RunState::FORMAT`,
//! and never with a literal.

mod file;
mod run;
mod step;
mod step_key;
mod text;
mod who;
mod workflow;

pub use file::{ReadError, StateFile, WriteError};
pub use run::{ActiveRunMarker, RunContext, RunRequest, RunRequestKind, RunState, RunStatus};
pub use step::{
    Attempt, Exit, FailureReason, Invocation, LogStopCause, NotRunReason, ProcessRef, StepResult,
    StepState, StepStatus, StopCause,
};
pub use step_key::{CommandList, StepKey, StepKeyError};
pub use who::{Actor, Trigger};
pub use workflow::{
    AcceptedThrough, AcceptedWorkflow, AuditEvent, AuditRecord, LastInterval, PausedState,
};
