//! State store: the state interface and its file implementation.
//!
//! All state of Pero is reached through this crate: the daemon and the tests name the
//! interface they need and never a file below the data root. The interface is a small number
//! of traits, one per subject, and the one value [`FileStore`] implements all of them over a
//! data root.
//!
//! [`RunStore`] is the interface for runs: create a run, write its run state and its step
//! states, read every document of a run, list the runs that are not finished, and take a run
//! that nobody owns. The tasks 111-state-workflows (accepted workflows, the paused state, the
//! audit records, the run history) and 112-state-logs (reading a step log) add their
//! interfaces next to it.
//!
//! The crate is plain file handling: it has no code that differs between Linux and macOS and
//! nothing that the compiler cannot check for memory safety, it reads no clock, starts no
//! process, sends no signal, uses no randomness, and neither logs nor prints. A file is
//! written through `pero_platform::write_atomic`, and every other file operation is one of
//! the standard library.

mod error;
mod file;
mod store;

pub use error::{CreateRunError, DataRootError, ReadStateError, StorageError, WriteStateError};
pub use file::FileStore;
pub use store::{AttemptFiles, NewRun, RunFiles, RunStore, StepFiles, Take};
