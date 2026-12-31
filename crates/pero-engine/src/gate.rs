//! The gate seam: the place of the limits and pools.

use pero_contracts::api::RunRef;
use pero_contracts::state::StepKey;
use pero_contracts::workflow::{PoolName, Workflow};

/// Admits runs and attempts: the place of the limits and pools.
///
/// A future of a gate must hold nothing when it is dropped before it completes: the engine
/// drops the requests of a run that needs attention or is broken.
pub trait Gate {
    /// Held from the admission of a run until its run task ends.
    type RunPermit: 'static;
    /// Held from the admission of an attempt until its end is recorded.
    type StepPermit: 'static;

    /// Completes when the run may leave the status `queued`.
    async fn run(&self, run: &RunRef, workflow: &Workflow) -> Self::RunPermit;

    /// Completes when an attempt of this command may start. `pool` is the pool of a step.
    async fn step(&self, run: &RunRef, step: &StepKey, pool: Option<&PoolName>)
    -> Self::StepPermit;
}

/// The gate that admits everything at once. Both permits are `()`.
#[derive(Debug, Clone, Copy, Default)]
pub struct Unlimited;

impl Gate for Unlimited {
    type RunPermit = ();
    type StepPermit = ();

    async fn run(&self, _run: &RunRef, _workflow: &Workflow) {}

    async fn step(&self, _run: &RunRef, _step: &StepKey, _pool: Option<&PoolName>) {}
}
