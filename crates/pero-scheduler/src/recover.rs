//! The recovery at the start of the daemon: every run that has a marker is handed to the
//! engine, the gate is told of each run that was adopted, and then the gate and the schedule
//! are released.
//!
//! The recovery decides nothing about a run. Whether a step finished, still runs or is lost
//! is the engine's to say, from the documents of the run; [`Scheduler::recover`] passes an
//! address in and an answer on. It reads the list of the markers and nothing else, starts no
//! task and no timer, reads no clock and keeps nothing after it has returned.

use pero_config::SecretProvider;
use pero_contracts::api::{RunRef, RunSummary};
use pero_contracts::state::RunStatus;
use pero_engine::{AdoptError, Adoption, ResultChecker, StepLauncher};
use pero_state::{HistoryStore, RunStore, StorageError, WorkflowStore};

use crate::error::{Chain, RecoverError};
use crate::scheduler::Scheduler;
use crate::start::LimitedStarts;

#[cfg(test)]
mod tests;

/// What a recovery made of the markers: one entry for each, in the order of the adoptions.
#[derive(Debug)]
pub struct Recovery {
    pub runs: Vec<RecoveredRun>,
}

/// One marker.
#[derive(Debug)]
pub struct RecoveredRun {
    /// The address that the marker names.
    pub run: RunRef,
    pub outcome: RecoveryOutcome,
}

/// What became of one marker.
#[derive(Debug)]
pub enum RecoveryOutcome {
    /// `Adoption::Driven`: the run has a run task again, and the gate was told. The summary
    /// is that of the `StartedRun`: the run as it was found.
    Driven(RunSummary),
    /// `Adoption::Finished`: the run was found finished, or was given up, and has lost its
    /// marker.
    Finished(RunStatus),
    /// `Adoption::Leftover`: the marker of a run that was never created, now removed.
    Leftover,
    /// `Adoption::NotActive`: the marker was gone when the run was taken.
    NotActive,
    /// `Engine::adopt` answered an error. The run keeps its marker and nothing drives it.
    Failed(AdoptError),
}

impl<S, P, L, H, C> Scheduler<S, LimitedStarts<S, P, L, H, C>>
where
    S: RunStore + WorkflowStore + 'static,
    P: SecretProvider + 'static,
    L: StepLauncher + 'static,
    H: HistoryStore + 'static,
    C: ResultChecker + 'static,
{
    /// The recovery at the start of the daemon: adopts every run that has a marker, tells
    /// the gate of each run that was adopted, and then releases the gate and the schedule.
    /// Must be called on the local runtime. The daemon calls it once, after `load`, before
    /// it spawns the loop of `Scheduler::run` and before it serves a command.
    ///
    /// A list of markers that cannot be read is the only error, and nothing is released
    /// after it. An adoption that fails is an entry of the report: the run keeps its marker,
    /// the other runs are adopted, and the gate and the schedule are released all the same.
    ///
    /// Two things are the caller's to keep, because nothing in this crate enforces them.
    /// The order: a loop of `Scheduler::run` that is spawned before this call and was not
    /// polled before it takes its first turn before the run task of any adopted run, and
    /// a fire time that was missed is then decided against runs as they were found. And
    /// the call is awaited to its end: a future that is dropped before it completes leaves
    /// the gate and the schedule held, until a second call completes the recovery.
    pub async fn recover(&self) -> Result<Recovery, RecoverError> {
        let addresses = ordered(self.store.active_runs().await)?;
        let engine = self.starter.engine();
        let limits = self.starter.limits();

        let mut runs = Vec::with_capacity(addresses.len());
        for run in addresses {
            let outcome = match engine.adopt(&run).await {
                Ok(Adoption::Driven(started)) => {
                    // The gate is told in the turn in which `adopt` answered: nothing is
                    // awaited between the answer and `adopted`.
                    let summary = started.summary().clone();
                    limits.adopted(started);
                    RecoveryOutcome::Driven(summary)
                }
                Ok(Adoption::Finished(status)) => RecoveryOutcome::Finished(status),
                Ok(Adoption::Leftover) => RecoveryOutcome::Leftover,
                Ok(Adoption::NotActive) => RecoveryOutcome::NotActive,
                Err(error) => RecoveryOutcome::Failed(error),
            };
            log_outcome(&run, &outcome);
            runs.push(RecoveredRun { run, outcome });
        }

        // Nothing more will be adopted: first the gate, then the schedule, with nothing
        // awaited since the last `adopted` and nothing between the two.
        limits.release();
        self.release();
        log_end(&runs);
        Ok(Recovery { runs })
    }
}

/// The addresses of the list of the store in the order of the adoptions: ascending by the
/// run id, then by the space, then by the workflow, which is the oldest run first whatever
/// order the store answered in. A list that could not be read is the error of the recovery,
/// and nothing is logged for it: the caller has the error.
fn ordered(listed: Result<Vec<RunRef>, StorageError>) -> Result<Vec<RunRef>, RecoverError> {
    let mut addresses = listed.map_err(RecoverError::ActiveRuns)?;
    addresses.sort_by(|one, other| {
        one.run_id
            .cmp(&other.run_id)
            .then_with(|| one.space.cmp(&other.space))
            .then_with(|| one.workflow.cmp(&other.workflow))
    });
    Ok(addresses)
}

/// The line of the log for one marker. A run that is driven has none: the engine logs the
/// adoption.
fn log_outcome(run: &RunRef, outcome: &RecoveryOutcome) {
    let RunRef {
        space,
        workflow,
        run_id,
    } = run;
    match outcome {
        RecoveryOutcome::Driven(_) => {}
        RecoveryOutcome::Finished(status) => log::info!(
            "run {run_id} of the workflow {workflow} in the space {space}: it was found \
             finished as {status}, and its marker is removed"
        ),
        RecoveryOutcome::Leftover => log::info!(
            "run {run_id} of the workflow {workflow} in the space {space}: its marker was left \
             by a creation that did not complete and is removed"
        ),
        RecoveryOutcome::NotActive => log::info!(
            "run {run_id} of the workflow {workflow} in the space {space}: its marker was gone \
             when the run was taken"
        ),
        RecoveryOutcome::Failed(AdoptError::Held { .. }) => log::warn!(
            "run {run_id} of the workflow {workflow} in the space {space}: the engine of this \
             daemon already holds the run"
        ),
        RecoveryOutcome::Failed(error) => log::error!(
            "run {run_id} of the workflow {workflow} in the space {space}: the run was not \
             adopted; it keeps its marker and is tried again at the next start of the daemon: {}",
            Chain(error)
        ),
    }
}

/// The line of the log at the end of a recovery: the number of markers and of each outcome.
fn log_end(runs: &[RecoveredRun]) {
    let (mut driven, mut finished, mut leftover, mut not_active, mut failed) = (0, 0, 0, 0, 0);
    for entry in runs {
        match entry.outcome {
            RecoveryOutcome::Driven(_) => driven += 1,
            RecoveryOutcome::Finished(_) => finished += 1,
            RecoveryOutcome::Leftover => leftover += 1,
            RecoveryOutcome::NotActive => not_active += 1,
            RecoveryOutcome::Failed(_) => failed += 1,
        }
    }
    log::info!(
        "the recovery is done: {} markers; {driven} driven, {finished} finished, {leftover} \
         leftover, {not_active} not active, {failed} failed",
        runs.len()
    );
}
