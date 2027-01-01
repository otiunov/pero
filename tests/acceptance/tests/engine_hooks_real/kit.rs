//! What the frozen support file of `engine_core_real` lacks for the cases of this task: an
//! engine whose history is the `FileStore` of the fixture, a run that is started at a moment
//! and awaited to its end, and reads of the store by any key of any run. Everything here is
//! built from the public members of `Real`.

use std::collections::BTreeMap;
use std::rc::Rc;

use pero_acceptance::{STEP_PATH, launcher, within};
use pero_contracts::api::{LogItem, RunLogRequest, RunRef};
use pero_contracts::state::{RunStatus, StepKey, StepResult, StepState};
use pero_contracts::step_log::LogEntry;
use pero_contracts::workflow::{ParamName, ParamValue};
use pero_contracts::{SharedClock, Timestamp};
use pero_engine::{Engine, EngineSettings, RunError, Unlimited};
use pero_state::{FileStore, LogStore, RunStore};

use crate::support::{Real, Table};

/// The secret value of case 30. It is made up.
pub const TOKEN_202: &str = "tok-202-not-real";

/// The engine of this target: the real launcher, the gate `Unlimited`, and the `FileStore`
/// of the fixture as the history.
pub type RealEngine = Engine<FileStore, Table, pero_wrapper::Launcher, Unlimited, FileStore>;

/// The engine: every attempt is a real `pero wrapper`, started by the launcher of the
/// sandbox, and the notifications read the run history of the store.
pub fn engine(real: &Real) -> RealEngine {
    let clock: SharedClock = real.clock.clone();
    Engine::new(
        Rc::clone(&real.store),
        Rc::clone(&real.spaces),
        Rc::clone(&real.provider),
        Rc::new(launcher(&real.sandbox)),
        clock,
        EngineSettings::new(STEP_PATH, "testhost"),
    )
    .with_history(Rc::clone(&real.store))
}

/// The key that the text `k` names: a step, or an entry such as `on_success.0`.
pub fn key_of(k: &str) -> StepKey {
    match k.parse() {
        Ok(key) => key,
        Err(error) => panic!("{k:?} is no step key: {error}"),
    }
}

/// Moves both clocks to `moment`: the clock of the wrappers first, then that of the engine.
pub fn set_clocks(real: &Real, moment: Timestamp) {
    real.sandbox.clock().set(moment);
    real.clock.set(moment);
}

/// `start_run` with the start of the fixture and these parameter values, then `end()`, both
/// through `within`. Returns the address of the run and the answer of `end()`.
pub async fn run_to_its_end(
    engine: &RealEngine,
    params: BTreeMap<ParamName, ParamValue>,
) -> (RunRef, Result<RunStatus, RunError>) {
    let start = Real::start().params(params);
    let run = match within("the answer of start_run", engine.start_run(start)).await {
        Ok(run) => run,
        Err(error) => panic!("start_run failed: {error:?}"),
    };
    let address = run.run_ref();
    let answer = within("the end of the run", run.end()).await;
    (address, answer)
}

/// Fails unless the run ended with `Ok` of this status.
pub fn assert_status(answer: Result<RunStatus, RunError>, expected: RunStatus) {
    match answer {
        Ok(status) => assert_eq!(status, expected, "the status that end() answered"),
        Err(error) => panic!("end() answered with an error, not with {expected}: {error:?}"),
    }
}

/// The state of `k` of this run that the store holds, if it holds one.
pub async fn stored(real: &Real, run: &RunRef, k: &str) -> Option<StepState> {
    let key = key_of(k);
    match within(
        "a step state of the store",
        real.store.step_state(run, &key),
    )
    .await
    {
        Ok(state) => state,
        Err(error) => panic!("the store cannot read the state of {k}: {error:?}"),
    }
}

/// The state of `k` of this run, which the case expects to be there.
pub async fn state_of(real: &Real, run: &RunRef, k: &str) -> StepState {
    match stored(real, run, k).await {
        Some(state) => state,
        None => panic!("the store has no state of {k} in the run {}", run.run_id),
    }
}

/// The keys of the states of this run that the store holds and that name an entry.
pub async fn stored_entries(real: &Real, run: &RunRef) -> Vec<String> {
    let states = match within("the step states of the store", real.store.step_states(run)).await {
        Ok(states) => states,
        Err(error) => panic!(
            "the store cannot read the steps of {}: {error:?}",
            run.run_id
        ),
    };
    states
        .into_iter()
        .filter(|state| matches!(state.step, StepKey::Entry { .. }))
        .map(|state| state.step.to_string())
        .collect()
}

/// The result of attempt 1 of `k` of this run that the store reads.
pub async fn result_of(real: &Real, run: &RunRef, k: &str) -> StepResult {
    let key = key_of(k);
    let read = real.store.step_result(run, &key, 1);
    match within("the result of the attempt", read).await {
        Ok(Some(result)) => result,
        other => panic!("the store has no result of {k}: {other:?}"),
    }
}

/// The texts of the entries of the log of attempt 1 of `k` of this run, read through the
/// store by the key and the number of the attempt.
pub async fn log_texts(real: &Real, run: &RunRef, k: &str) -> Vec<String> {
    let request = RunLogRequest {
        space: run.space.clone(),
        workflow: run.workflow.clone(),
        run_id: run.run_id.clone(),
        step: key_of(k),
        attempt: Some(1),
        after: None,
        search: None,
        limit: None,
        max_bytes: None,
    };
    let read = match within("the log of the attempt", real.store.read_log(&request)).await {
        Ok(read) => read,
        Err(error) => panic!("the store cannot read the log of {k}: {error:?}"),
    };
    assert!(!read.cut, "the log of {k} was not read to its end");
    assert!(!read.answer.more);
    read.answer
        .entries
        .into_iter()
        .map(|LogItem { entry, .. }| match entry {
            LogEntry::Line(line) => line.text,
            LogEntry::Gap(gap) => panic!("the log of {k} has a gap: {gap:?}"),
        })
        .collect()
}
