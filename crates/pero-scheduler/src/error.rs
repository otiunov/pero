//! The errors of the crate, and how a failure is written to the log.

use std::error::Error;
use std::fmt;
use std::num::NonZeroU32;

use pero_contracts::{IntervalError, SpaceName, Timestamp, WorkflowName};
use pero_state::{ReadWorkflowError, StorageError};
use pero_workflow::{ParseError, ScheduleError};

/// Why there is no scheduler.
#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    /// The markers of the active runs cannot be listed.
    #[error("cannot list the active runs")]
    ActiveRuns(#[source] StorageError),
}

/// Why a recovery did not take place.
#[derive(Debug, thiserror::Error)]
pub enum RecoverError {
    /// The markers of the active runs cannot be listed.
    #[error("cannot list the active runs")]
    ActiveRuns(#[source] StorageError),
}

/// Why a manual run without dates has no interval.
#[derive(Debug, thiserror::Error)]
pub enum ManualIntervalError {
    /// The space is not one of the daemon.
    #[error("the daemon has no space {space}")]
    UnknownSpace { space: SpaceName },
    /// The store has no accepted version of the workflow.
    #[error("the workflow {workflow} has no accepted version in the space {space}")]
    NoWorkflow {
        space: SpaceName,
        workflow: WorkflowName,
    },
    /// The accepted copy cannot be read.
    #[error("cannot read the accepted copy of the workflow {workflow} in the space {space}")]
    Read {
        space: SpaceName,
        workflow: WorkflowName,
        #[source]
        source: Box<ReadWorkflowError>,
    },
    /// The accepted copy does not parse.
    #[error("the accepted copy of the workflow {workflow} in the space {space} is not a workflow")]
    Parse {
        space: SpaceName,
        workflow: WorkflowName,
        #[source]
        source: ParseError,
    },
    /// The schedule gives no timetable, for example because its zone is not known.
    #[error("the schedule of the workflow {workflow} in the space {space} gives no fire times")]
    Schedule {
        space: SpaceName,
        workflow: WorkflowName,
        #[source]
        source: ScheduleError,
    },
    /// Not reachable: an interval from a moment to the same moment is valid. The variant is
    /// there because the code may not panic.
    #[error("the moment {at} gives no interval")]
    Interval {
        at: Timestamp,
        #[source]
        source: IntervalError,
    },
}

/// Why a new run of a workflow is not created now.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum OverlapError {
    /// `on_overlap: skip`, and the workflow has no place for a further run.
    #[error(
        "workflow {workflow} in the space {space} is at its limit of parallel runs ({max_runs}): a further run is skipped"
    )]
    Busy {
        space: SpaceName,
        workflow: WorkflowName,
        max_runs: NonZeroU32,
    },
    /// `on_overlap: queue`, and a run already waits.
    #[error(
        "workflow {workflow} in the space {space} is at its limit of parallel runs ({max_runs}) and a run already waits: the queue holds one run"
    )]
    QueueTaken {
        space: SpaceName,
        workflow: WorkflowName,
        max_runs: NonZeroU32,
    },
}

/// An error with its sources, for one line of the log: the messages from the outermost to
/// the innermost, joined with `: `.
pub(crate) struct Chain<'a>(pub(crate) &'a dyn Error);

impl fmt::Display for Chain<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.0)?;
        let mut source = self.0.source();
        while let Some(cause) = source {
            write!(formatter, ": {cause}")?;
            source = cause.source();
        }
        Ok(())
    }
}
