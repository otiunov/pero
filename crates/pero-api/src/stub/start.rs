//! `run_start` and `run_rerun` of the stub, in memory (task 159-api-stub-run-changes).
//!
//! Both record what a daemon records on accepting the command, one run, and nothing happens
//! after: the run is `queued`, has its two documents and its copy, and no state of a step.
//! Nothing moves it but `Stub::set_run`.
//!
//! The run id comes from the clock, which is read once, and from the entropy of the seed,
//! which counts up; no random number is asked for. The copy of a created run is the accepted
//! text, whose definition the state holds already, so no text is read here.
//!
//! Three rules are models of what other tasks own, and a later task may change them: the
//! limit on parallel runs is a count of the runs of the workflow that are not finished; the
//! interval of a started run is the empty interval at the moment of its creation; and a
//! rerun takes the interval and the run attempt of its base, and the parameter defaults of
//! the accepted version.

use std::collections::BTreeMap;

use pero_access::Admitted;
use pero_contracts::api::{
    ApiError, Caller, ErrorCode, Handle, RunRef, RunRerunRequest, RunResponse, RunStartRequest,
    RunSummary,
};
use pero_contracts::state::{RunStatus, Trigger};
use pero_contracts::workflow::{OnOverlap, ParamName, ParamValue, Workflow};
use pero_contracts::{Interval, RunId, StepId, WorkflowName};

use super::list::no_run;
use super::{RUN_ID_TRIES, RunSeed, RunSlot, State, Stub, WorkflowKey, no_workflow, run_key};

/// What the two commands give to the code that creates a run.
struct NewRun {
    trigger: Trigger,
    run_attempt: u32,
    /// The interval of the base of a rerun; `None` for a start, whose interval is the empty
    /// one at the moment of the creation.
    interval: Option<Interval>,
    /// The values that the caller gave, each checked. A parameter without one has its default.
    given: BTreeMap<ParamName, ParamValue>,
}

/// The answer for a parameter that the workflow does not declare.
fn no_param(workflow: &WorkflowName, name: &ParamName) -> ApiError {
    ApiError::new(
        ErrorCode::Invalid,
        format!("the workflow {workflow} has no parameter {name}"),
    )
}

/// The answer for a `from_step` that is no step of the accepted version.
fn no_step(workflow: &WorkflowName, step: &StepId) -> ApiError {
    ApiError::new(
        ErrorCode::Invalid,
        format!("the workflow {workflow} has no step {step}"),
    )
}

/// The answer of the limit on parallel runs.
fn refused_by_the_limit(workflow: &WorkflowName) -> ApiError {
    ApiError::new(
        ErrorCode::Conflict,
        format!("the limit on parallel runs of the workflow {workflow} refuses a new run"),
    )
}

/// The answer for a base that is not finished.
fn base_not_finished(base: &RunRef) -> ApiError {
    ApiError::new(
        ErrorCode::Conflict,
        format!(
            "the run {} of the workflow {} is not finished and cannot be the base of a rerun",
            base.run_id, base.workflow
        ),
    )
}

/// The answer for a base after whose run attempt there is none.
fn no_next_attempt(base: &RunRef) -> ApiError {
    ApiError::new(
        ErrorCode::Conflict,
        format!(
            "the run {} of the workflow {} has the largest run attempt and cannot be the base of a rerun",
            base.run_id, base.workflow
        ),
    )
}

/// The answer when every address that a command tries is taken.
fn no_free_id((space, workflow): &WorkflowKey) -> ApiError {
    ApiError::new(
        ErrorCode::Internal,
        format!(
            "no free run id for the workflow {workflow} of the space {space} after {RUN_ID_TRIES} tries"
        ),
    )
}

/// The parameters of a start request against the accepted definition: the least name that
/// the workflow does not declare; without one, the first declared parameter, in the order of
/// the names, whose value the definition refuses or, after that check, holds a NUL character.
fn check_params(
    workflow: &WorkflowName,
    definition: &Workflow,
    given: &BTreeMap<ParamName, ParamValue>,
) -> Result<(), ApiError> {
    if let Some(name) = given
        .keys()
        .find(|name| !definition.params.contains_key(*name))
    {
        return Err(no_param(workflow, name));
    }
    for (name, value) in given {
        let Some(declared) = definition.params.get(name) else {
            continue;
        };
        if let Err(cause) = declared.check_value(value) {
            return Err(ApiError::new(
                ErrorCode::Invalid,
                format!(
                    "the value of the parameter {name} of the workflow {workflow} is refused: {cause}"
                ),
            ));
        }
        if matches!(value, ParamValue::String(text) if text.contains('\0')) {
            return Err(ApiError::new(
                ErrorCode::Invalid,
                format!(
                    "the value of the parameter {name} of the workflow {workflow} holds a NUL character"
                ),
            ));
        }
    }
    Ok(())
}

impl State {
    /// True when the limit on parallel runs refuses one more run of the workflow: a count of
    /// its runs that are not finished, by their status alone, whatever made them. An unusable
    /// address is no run. With `skip` the places are `max_runs`, with `queue` one more.
    fn at_the_limit(&self, (space, workflow): &WorkflowKey, definition: &Workflow) -> bool {
        let unfinished = self
            .seed
            .runs
            .iter()
            .filter(|((of_space, of_workflow, _), _)| of_space == space && of_workflow == workflow)
            .filter(
                |(_, slot)| matches!(slot, RunSlot::Run(run) if !run.state().status.is_finished()),
            )
            .count();
        let queue = match definition.on_overlap() {
            OnOverlap::Skip => 0,
            OnOverlap::Queue => 1,
        };
        let places = u64::from(definition.max_runs().get()).saturating_add(queue);
        u64::try_from(unfinished).unwrap_or(u64::MAX) >= places
    }
}

impl Stub {
    /// The end of both commands, after their own checks: the limit, the clock, the search for
    /// a free address, and the run. Every value is built before the first change, and an
    /// error changes nothing.
    fn create(
        &self,
        state: &mut State,
        key: &WorkflowKey,
        admitted: &Admitted,
        new: NewRun,
    ) -> Result<RunResponse, ApiError> {
        let (Some(seeded), Some(definition)) =
            (state.seed.workflows.get(key), state.definitions.get(key))
        else {
            return Err(no_workflow(key));
        };
        if state.at_the_limit(key, definition) {
            return Err(refused_by_the_limit(&key.1));
        }

        // The one read of the clock, after every check and before the search.
        let now = self.inner.clock.now();
        let first = state.seed.entropy;
        let free = (0..RUN_ID_TRIES)
            .map(|tried| {
                let entropy = first.wrapping_add(tried);
                let address = RunRef {
                    space: key.0.clone(),
                    workflow: key.1.clone(),
                    run_id: RunId::new(now, entropy),
                };
                (entropy, address)
            })
            .find(|(_, address)| !state.seed.runs.contains_key(&run_key(address)));
        let Some((entropy, address)) = free else {
            return Err(no_free_id(key));
        };
        let interval = match new.interval {
            Some(interval) => interval,
            // An interval from a moment to the same moment is never refused.
            None => Interval::new(now, now)
                .map_err(|error| ApiError::new(ErrorCode::Internal, error.to_string()))?,
        };

        let mut run = RunSeed::new(
            &address,
            seeded.record.version,
            seeded.yaml.as_str(),
            RunStatus::Queued,
            interval,
        )
        .started_at(now)
        .begun(new.trigger, admitted.identity.actor(), new.run_attempt);
        for (name, declared) in &definition.params {
            run = match new.given.get(name) {
                Some(value) => run.given_param(name.as_str(), value.clone()),
                None => run.default_param(name.as_str(), declared.default.clone()),
            };
        }
        let vars = state
            .seed
            .spaces
            .get(&key.0)
            .map(|space| state.vars(space))
            .unwrap_or_default();
        for (name, value) in vars {
            run = run.var(name.into_string(), value);
        }
        let response = RunResponse {
            run: RunSummary::new(run.state(), run.context()),
        };

        let copy = definition.clone();
        let slot = run_key(&address);
        state.copies.insert(slot.clone(), copy);
        state.seed.runs.insert(slot, RunSlot::Run(Box::new(run)));
        state.seed.entropy = entropy.wrapping_add(1);
        Ok(response)
    }
}

impl Handle<RunStartRequest> for Stub {
    async fn handle(
        &self,
        caller: &Caller,
        request: RunStartRequest,
    ) -> Result<RunResponse, ApiError> {
        let admitted = self.admit(caller, &request).await?;
        let key = (request.space, request.workflow);
        let mut state = self.state();
        let Some(definition) = state.definitions.get(&key) else {
            return Err(no_workflow(&key));
        };
        check_params(&key.1, definition, &request.params)?;
        let new = NewRun {
            trigger: Trigger::Manual,
            run_attempt: 1,
            interval: None,
            given: request.params,
        };
        self.create(&mut state, &key, &admitted, new)
    }
}

impl Handle<RunRerunRequest> for Stub {
    async fn handle(
        &self,
        caller: &Caller,
        request: RunRerunRequest,
    ) -> Result<RunResponse, ApiError> {
        let admitted = self.admit(caller, &request).await?;
        let base = RunRef {
            space: request.space,
            workflow: request.workflow,
            run_id: request.run_id,
        };
        let key = (base.space.clone(), base.workflow.clone());
        let mut state = self.state();
        let Some(definition) = state.definitions.get(&key) else {
            return Err(no_workflow(&key));
        };
        let Some(RunSlot::Run(seeded)) = state.seed.runs.get(&run_key(&base)) else {
            return Err(no_run(&base));
        };
        // The step is one of the accepted version, whatever the copy of the base has.
        if !definition
            .steps
            .iter()
            .any(|step| step.id == request.from_step)
        {
            return Err(no_step(&key.1, &request.from_step));
        }
        if !seeded.state().status.is_finished() {
            return Err(base_not_finished(&base));
        }
        let Some(run_attempt) = seeded.context().run_attempt.checked_add(1) else {
            return Err(no_next_attempt(&base));
        };
        let new = NewRun {
            trigger: Trigger::Rerun {
                based_on: base.run_id,
                from_step: request.from_step,
            },
            run_attempt,
            interval: Some(seeded.context().interval),
            // Every parameter has its default, whatever the base had.
            given: BTreeMap::new(),
        };
        self.create(&mut state, &key, &admitted, new)
    }
}
