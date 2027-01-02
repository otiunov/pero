//! The seam of a start: who creates the run of a fire time.

use std::future::Future;
use std::num::NonZeroU32;
use std::rc::Rc;

use pero_config::SecretProvider;
use pero_contracts::api::RunRef;
use pero_contracts::workflow::OnOverlap;
use pero_contracts::{Interval, SpaceName, Timestamp, WorkflowName};
use pero_engine::{Engine, Gate, ResultChecker, RunStart, StartRunError, StartedRun, StepLauncher};
use pero_state::{HistoryStore, RunStore, WorkflowStore};

use crate::limits::{Limits, Reservation};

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

/// The engine behind the limits: the starter of the schedule.
pub struct LimitedStarts<S, P, L, H, C> {
    engine: Engine<S, P, L, Limits, H, C>,
    limits: Rc<Limits>,
}

impl<S, P, L, H, C> LimitedStarts<S, P, L, H, C>
where
    S: RunStore + WorkflowStore + 'static,
    P: SecretProvider + 'static,
    L: StepLauncher + 'static,
    H: HistoryStore + 'static,
    C: ResultChecker + 'static,
{
    /// Puts `limits` into the engine as its gate, with `Engine::with_gate`. The engine
    /// must not have started or adopted a run.
    pub fn new<G: Gate + 'static>(
        engine: Engine<S, P, L, G, H, C>,
        limits: Rc<Limits>,
    ) -> LimitedStarts<S, P, L, H, C> {
        LimitedStarts {
            engine: engine.with_gate(Rc::clone(&limits)),
            limits,
        }
    }

    /// The engine whose gate is `limits()`. A clone of it is the same engine.
    pub fn engine(&self) -> &Engine<S, P, L, Limits, H, C> {
        &self.engine
    }

    /// The gate.
    pub fn limits(&self) -> &Rc<Limits> {
        &self.limits
    }
}

/// A fire time whose workflow has no place is skipped before a run exists. A run that has
/// a place in the queue of one is created, and waits for its place in its own run task.
impl<S, P, L, H, C> StartRuns for LimitedStarts<S, P, L, H, C>
where
    S: RunStore + WorkflowStore + 'static,
    P: SecretProvider + 'static,
    L: StepLauncher + 'static,
    H: HistoryStore + 'static,
    C: ResultChecker + 'static,
{
    type Error = StartRunError;

    async fn start_scheduled(&self, due: &DueRun, entropy: u32) -> Result<Started, StartRunError> {
        start_limited(
            &self.limits,
            due,
            || {
                self.engine.start_run(RunStart::scheduled(
                    due.space.clone(),
                    due.workflow.clone(),
                    due.scheduled_for,
                    due.interval,
                    entropy,
                ))
            },
            |reservation, started: StartedRun| {
                let run = started.run_ref();
                reservation.bind(started);
                run
            },
        )
        .await
    }
}

/// The scheduled start under the limits: the decision, then the creation, then the binding
/// of the reservation with nothing awaited in between. `create` is not called when the
/// decision is a refusal, and the one call of `create` is all that is awaited.
pub(crate) async fn start_limited<T, E, F>(
    limits: &Limits,
    due: &DueRun,
    create: impl FnOnce() -> F,
    bind: impl FnOnce(Reservation, T) -> RunRef,
) -> Result<Started, E>
where
    F: Future<Output = Result<T, E>>,
{
    let reservation = match limits.reserve(&due.space, &due.workflow, due.max_runs, due.on_overlap)
    {
        Ok(reservation) => reservation,
        Err(refusal) => {
            log::info!(
                "workflow {} in the space {}: no run is created for the fire time {}: {}",
                due.workflow,
                due.space,
                due.scheduled_for,
                refusal
            );
            return Ok(Started::Skipped);
        }
    };
    match create().await {
        Ok(started) => Ok(Started::Run(bind(reservation, started))),
        Err(error) => {
            // The place is given back before the answer.
            drop(reservation);
            Err(error)
        }
    }
}
