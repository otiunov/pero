//! The seam of a start: who creates the run of a fire time.

use std::num::NonZeroU32;

use pero_config::SecretProvider;
use pero_contracts::api::RunRef;
use pero_contracts::workflow::OnOverlap;
use pero_contracts::{Interval, SpaceName, Timestamp, WorkflowName};
use pero_engine::{Engine, Gate, ResultChecker, RunStart, StartRunError, StepLauncher};
use pero_state::{HistoryStore, RunStore, WorkflowStore};

/// A run that the schedule asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DueRun {
    pub space: SpaceName,
    pub workflow: WorkflowName,
    /// The fire time.
    pub scheduled_for: Timestamp,
    /// The interval that ends at the fire time.
    pub interval: Interval,
    /// `Workflow::max_runs()` of the accepted copy that the scheduler read last.
    pub max_runs: NonZeroU32,
    /// `Workflow::on_overlap()` of the same copy.
    pub on_overlap: OnOverlap,
}

/// What became of a due run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Started {
    /// The run was created.
    Run(RunRef),
    /// No run was created, and none is wanted for this fire time.
    Skipped,
}

/// Who creates the run of a fire time.
pub trait StartRuns {
    type Error: std::error::Error + 'static;

    /// Creates the run of `due`, or decides that it is skipped. `entropy` is the random
    /// part of the run id.
    async fn start_scheduled(&self, due: &DueRun, entropy: u32) -> Result<Started, Self::Error>;
}

/// The engine creates the run and goes on driving it. It never skips a fire time.
impl<S, P, L, G, H, C> StartRuns for Engine<S, P, L, G, H, C>
where
    S: RunStore + WorkflowStore + 'static,
    P: SecretProvider + 'static,
    L: StepLauncher + 'static,
    G: Gate + 'static,
    H: HistoryStore + 'static,
    C: ResultChecker + 'static,
{
    type Error = StartRunError;

    async fn start_scheduled(&self, due: &DueRun, entropy: u32) -> Result<Started, StartRunError> {
        let started = self
            .start_run(RunStart::scheduled(
                due.space.clone(),
                due.workflow.clone(),
                due.scheduled_for,
                due.interval,
                entropy,
            ))
            .await?;
        // Dropping the handle changes nothing: the run goes on.
        Ok(Started::Run(started.run_ref()))
    }
}
