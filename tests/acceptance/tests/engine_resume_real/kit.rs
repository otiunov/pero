//! What the frozen support file of `engine_core_real` and the frozen kit of
//! `engine_adopt_real` lack for the cases 50 and 51 (specification, TX1): the workflow of
//! case 50, `resume` under the watchdog, the stored run state, and the step of case 51 as an
//! earlier daemon recorded it by the time rule.
//!
//! Everything here is built from the public items of those files, of `pero_engine` and of
//! `pero_state`.

use pero_acceptance::{t0, within};
use pero_contracts::state::{
    Actor, Attempt, FailureReason, RunState, RunStatus, StepState, StepStatus,
};
use pero_engine::{DETAIL_NO_RESULT, ResumeError, StartedRun};
use pero_state::{FileStore, RunStore, Take};

use crate::adopt_kit::utf8;
use crate::support::{Real, RealEngine, rid_ref};

/// The command of the step of case 50.
pub const WRITES_AGAIN: &str = "echo again > \"$PERO_OUTPUT_DIR/out\"";

/// The workflow of case 50: one step `a` with the command [`WRITES_AGAIN`], which is not
/// `safe_to_restart`.
pub const ONCE: &str = "steps:\n  - {id: a, run: 'echo again > \"$PERO_OUTPUT_DIR/out\"'}\n";

/// `bob`: who resumes the run. The run was started by `alice`.
pub fn bob() -> Actor {
    Actor::User {
        name: "bob".to_owned(),
    }
}

/// `resume` of the run `RID` by `bob` under `within`.
pub async fn resume(engine: &RealEngine) -> Result<StartedRun, ResumeError> {
    let run = rid_ref();
    within("the answer of resume", engine.resume(&run, bob())).await
}

/// The run state of the run `RID` that the store of the fixture holds.
pub async fn stored_run(real: &Real) -> RunState {
    let run = rid_ref();
    match within("the run state of the store", real.store.run_state(&run)).await {
        Ok(Some(state)) => state,
        other => panic!("the store has no state of the run: {other:?}"),
    }
}

/// Writes `a` as an earlier daemon recorded it by the time rule (203 K3), after the seeding
/// of the frozen kit and from the state that it wrote: the status `lost`, its attempt 1 with
/// `ended_at` T0, the reason `lost` and the detail `DETAIL_NO_RESULT`, its process kept; and
/// then the run state `needs_attention`. The writes go through a `FileStore` value of its
/// own over the data root of the sandbox, which takes the run and is dropped here, before
/// the engine is used (TX1, 203 TA3). The answer is the two documents that were written.
pub async fn recorded_as_lost(real: &Real) -> (StepState, RunState) {
    let open = real.stored_step("a").await;
    let [attempt] = open.attempts.as_slice() else {
        panic!("the seeded a has not one attempt: {open:?}");
    };
    assert!(attempt.process.is_some(), "{attempt:?}");
    let lost = StepState {
        status: StepStatus::Lost,
        attempts: vec![Attempt {
            ended_at: Some(t0()),
            reason: Some(FailureReason::Lost),
            detail: Some(DETAIL_NO_RESULT.to_owned()),
            ..attempt.clone()
        }],
        ..open.clone()
    };
    let resting = RunState {
        status: RunStatus::NeedsAttention,
        ..stored_run(real).await
    };

    let store = match FileStore::new(utf8(real.sandbox.data_root())) {
        Ok(store) => store,
        Err(error) => panic!("the data root is refused for the store of the kit: {error:?}"),
    };
    let run = rid_ref();
    match within("the take of the seeded run", store.take_run(&run)).await {
        Ok(Take::Taken) => {}
        other => panic!("the store of the kit did not take the seeded run: {other:?}"),
    }
    let write = store.write_step_state(&run, &lost);
    if let Err(error) = within("a write of the store of the kit", write).await {
        panic!("the store of the kit refuses the lost state of a: {error:?}");
    }
    let write = store.write_run_state(&resting);
    if let Err(error) = within("a write of the store of the kit", write).await {
        panic!("the store of the kit refuses the run state: {error:?}");
    }
    drop(store);
    (lost, resting)
}
