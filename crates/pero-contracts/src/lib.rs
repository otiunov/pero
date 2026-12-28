//! Contracts: types for workflows from YAML, state files, API requests and responses, and the
//! schemas for validation.
//!
//! The crate holds data types and interfaces only. It does no input or output and does not
//! depend on Tokio.
//!
//! The base types live in the files of this folder and are re-exported from the crate root:
//! the format version ([`FormatVersion`]), the names and the run id ([`WorkflowName`],
//! [`StepId`], [`SpaceName`], [`RunId`]), the content hash ([`ContentHash`]), the time types
//! ([`Timestamp`], [`Duration`], [`Interval`]) and the clock ([`Clock`], [`ManualClock`]).
//!
//! Rules for the contract tasks that follow (task 010 specification, section 4):
//!
//! - Each of them adds and changes files only inside its own folder: [`workflow`] belongs to
//!   011, [`state`] to 012 and [`api`] to 013. Their types are reached by path, for example
//!   `pero_contracts::workflow::Workflow`; they add no re-export to this file.
//! - They do not edit the base files. A type that two of them need and that is missing from
//!   the base goes into the folder of the task that needs it first.
//! - They do not edit `Cargo.toml`, with one exception: a task that needs `serde_json` outside
//!   tests moves its line from `[dev-dependencies]` to `[dependencies]`, in alphabetical
//!   order, and changes nothing else.
//!
//! The module [`step_log`], the format of a step log file, was added by 015-contracts-log and
//! belongs to it. It is reached by path as well, and nothing of it is re-exported here.

pub mod api;
pub mod clock;
pub mod format;
pub mod hash;
pub mod ids;
pub mod state;
pub mod step_log;
pub mod time;
pub mod workflow;

pub use clock::{Clock, ManualClock, SharedClock, Sleep};
pub use format::{FormatVersion, FormatVersionError};
pub use hash::{ContentHash, ContentHashError};
pub use ids::{NameError, RunId, RunIdError, SpaceName, StepId, WorkflowName, check_name};
pub use time::{Duration, DurationError, Interval, IntervalError, Timestamp, TimestampError};
