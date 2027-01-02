//! The rerun of a finished run from one of its steps: a new run of the current accepted
//! version of the workflow, with the interval of the earlier run.
//!
//! A step whose result the earlier run holds is not run again: its state in the new run is
//! `reused` and names the run whose folder holds the output. Nothing is copied. The run
//! task of the new run makes one symbolic link for every reused step, and a step that
//! needs a reused step starts only when that link leads to the output (the module
//! `attempt` has both).

use std::collections::{BTreeMap, BTreeSet};

use pero_config::SecretProvider;
use pero_contracts::api::RunRef;
use pero_contracts::state::{
    Actor, FailureReason, ProcessRef, RunContext, RunStatus, StepKey, StepState, StepStatus,
    Trigger,
};
use pero_contracts::workflow::{ParamName, ParamValue, ParamValueError, Workflow};
use pero_contracts::{RunId, StepId};
use pero_state::{HistoryStore, RunStore, WorkflowStore};

use crate::attempt::is_output_folder;
use crate::checker::ResultChecker;
use crate::engine::{
    Creation, Engine, NotAccepted, NotCreated, RUN_ID_TRIES, StartedRun, json_value,
};
use crate::environment::error_line;
use crate::error::RerunError;
use crate::gate::Gate;
use crate::launch::StepLauncher;

/// The rerun of one run from one step.
#[derive(Debug, Clone)]
pub struct Rerun {
    base: RunRef,
    from_step: StepId,
    started_by: Actor,
    entropy: u32,
}

impl Rerun {
    /// A rerun of the run `base` from the step `from_step`, asked for by `started_by`.
    /// `entropy` is the random value of the run id, as in `RunStart`.
    pub fn new(base: RunRef, from_step: StepId, started_by: Actor, entropy: u32) -> Rerun {
        Rerun {
            base,
            from_step,
            started_by,
            entropy,
        }
    }
}

impl<S, P, L, G, H, C> Engine<S, P, L, G, H, C>
where
    S: RunStore + WorkflowStore + 'static,
    P: SecretProvider + 'static,
    L: StepLauncher + 'static,
    G: Gate + 'static,
    H: HistoryStore + 'static,
    C: ResultChecker + 'static,
{
    /// Creates the rerun of a finished run and starts driving it. Must be called on the
    /// local runtime.
    ///
    /// The new run is a run of the current accepted version, which is read and checked
    /// here as `start_run` does; the workflow copy of the base is never read. It has the
    /// space, the workflow and the interval of the base and its run attempt plus 1. The
    /// step of the call runs again, and so does every step without a usable result in the
    /// base and every step that needs such a step; the others are reused.
    ///
    /// When this returns `Ok`, the run exists with the status `queued` and its run task has
    /// done nothing yet. A call that is refused has written nothing, and nothing is ever
    /// written into the base.
    pub async fn rerun(&self, rerun: Rerun) -> Result<StartedRun, RerunError> {
        let Rerun {
            base,
            from_step,
            started_by,
            entropy,
        } = rerun;
        let Some(vars) = self.vars_of(&base.space) else {
            return Err(RerunError::UnknownSpace { space: base.space });
        };

        // The accepted version is read before anything of the base.
        let accepted = match self.accepted(&base.space, &base.workflow).await {
            Ok(accepted) => accepted,
            Err(NotAccepted::None) => {
                return Err(RerunError::NoWorkflow {
                    space: base.space,
                    workflow: base.workflow,
                });
            }
            Err(NotAccepted::Read(source)) => {
                return Err(RerunError::ReadWorkflow {
                    space: base.space,
                    workflow: base.workflow,
                    source,
                });
            }
            Err(NotAccepted::Invalid { version, source }) => {
                return Err(RerunError::Workflow {
                    space: base.space,
                    workflow: base.workflow,
                    version,
                    source,
                });
            }
        };
        let workflow = &accepted.workflow;

        let state = match self.store.run_state(&base).await {
            Ok(Some(state)) => state,
            Ok(None) => return Err(RerunError::NoRun { run: base }),
            Err(source) => {
                return Err(RerunError::ReadBase {
                    run: base,
                    source: Box::new(source),
                });
            }
        };
        if !workflow.steps.iter().any(|step| step.id == from_step) {
            return Err(RerunError::NoStep {
                workflow: base.workflow,
                step: from_step,
            });
        }
        if !matches!(
            state.status,
            RunStatus::Success | RunStatus::Failed | RunStatus::Cancelled
        ) {
            return Err(RerunError::NotFinished {
                run: base,
                status: state.status,
            });
        }
        let context = match self.store.run_context(&base).await {
            Ok(Some(context)) => context,
            Ok(None) => return Err(RerunError::NoContext { run: base }),
            Err(source) => {
                return Err(RerunError::ReadBase {
                    run: base,
                    source: Box::new(source),
                });
            }
        };
        let Some(run_attempt) = context.run_attempt.checked_add(1) else {
            return Err(RerunError::LastAttempt { run: base });
        };
        let states = match self.store.step_states(&base).await {
            Ok(states) => states,
            Err(source) => {
                return Err(RerunError::ReadBase {
                    run: base,
                    source: Box::new(source),
                });
            }
        };

        // The look at the output of a step in the run that would be its origin, which has
        // the space and the workflow of the base.
        let origins = plan_reuse(workflow, &from_step, &states, |origin, step| {
            let run = RunRef {
                space: base.space.clone(),
                workflow: base.workflow.clone(),
                run_id: origin.clone(),
            };
            let files = self.store.step_files(&run, &StepKey::Step(step.clone()));
            is_output_folder(&files.output_dir)
        });

        // A wrapper of the base that still runs for a step that the rerun would start.
        for (step, origin) in workflow.steps.iter().zip(&origins) {
            if origin.is_some() {
                continue;
            }
            let Some(process) = process_to_ask_about(&states, &step.id) else {
                continue;
            };
            match self.launcher.is_alive(process) {
                Ok(true) => {
                    return Err(RerunError::StepAlive {
                        run: base,
                        step: step.id.clone(),
                    });
                }
                Ok(false) => {}
                Err(error) => log::warn!(
                    "run {} of the workflow {} in the space {}, step {}: cannot tell whether the wrapper still runs, the rerun goes on: {}",
                    base.run_id,
                    base.workflow,
                    base.space,
                    step.id,
                    error_line(&error)
                ),
            }
        }

        let (params, overridden) = match rerun_params(workflow, &context) {
            Ok(params) => params,
            Err((name, source)) => {
                return Err(RerunError::Param {
                    run: base,
                    name,
                    source: Box::new(source),
                });
            }
        };

        let creation = Creation {
            space: base.space.clone(),
            workflow: base.workflow.clone(),
            trigger: Trigger::Rerun {
                based_on: base.run_id,
                from_step,
            },
            started_by,
            interval: context.interval,
            run_attempt,
            entropy,
            params,
            overridden,
            vars,
            origins,
        };
        match self.create_run(creation, accepted).await {
            Ok(run) => Ok(run),
            Err(NotCreated::Refused(source)) => Err(RerunError::Create {
                space: base.space,
                workflow: base.workflow,
                source,
            }),
            Err(NotCreated::IdsTaken) => Err(RerunError::IdsTaken {
                space: base.space,
                workflow: base.workflow,
                tried: RUN_ID_TRIES,
            }),
        }
    }
}

/// The state that the base has of a step of the current version.
fn state_of<'a>(states: &'a [StepState], step: &StepId) -> Option<&'a StepState> {
    states
        .iter()
        .find(|state| state.step.as_step() == Some(step))
}

/// The process to ask about before a step of the base is started by a rerun: that of the
/// last attempt of its state, when that attempt names one and is open or was lost. An
/// attempt that ended with another reason has a wrapper that wrote its result and ended.
fn process_to_ask_about<'a>(states: &'a [StepState], step: &StepId) -> Option<&'a ProcessRef> {
    let attempt = state_of(states, step)?.attempts.last()?;
    let may_run = attempt.ended_at.is_none() || attempt.reason == Some(FailureReason::Lost);
    attempt.process.as_ref().filter(|_| may_run)
}

/// Which steps of `workflow` a rerun from `from_step` reuses: for every step, in the order
/// of the file, the run that holds its output when it is reused, and `None` when it runs
/// again. `base` are the step states of the base; those whose key is no step of the
/// workflow take no part.
///
/// A step has a usable result when its state in the base is `success`, with the base as
/// the origin, or `reused` with a `reused_from`, with that run as the origin, and
/// `is_folder(origin, step)` answers that the output folder of the step stands in that
/// run. The closure is asked only for such a state, and never for `from_step`.
///
/// A step runs again when it is `from_step`, when it has no usable result, or when it
/// needs a step that runs again; the last rule is applied until nothing changes, so the
/// order of the steps in the file plays no part.
pub(crate) fn plan_reuse(
    workflow: &Workflow,
    from_step: &StepId,
    base: &[StepState],
    mut is_folder: impl FnMut(&RunId, &StepId) -> bool,
) -> Vec<Option<RunId>> {
    let mut origins: Vec<Option<RunId>> = workflow
        .steps
        .iter()
        .map(|step| {
            if step.id == *from_step {
                return None;
            }
            let state = state_of(base, &step.id)?;
            let origin = match state.status {
                StepStatus::Success => &state.run_id,
                StepStatus::Reused => state.reused_from.as_ref()?,
                _ => return None,
            };
            is_folder(origin, &step.id).then(|| origin.clone())
        })
        .collect();

    loop {
        let runs_again = |id: &StepId| {
            workflow
                .steps
                .iter()
                .zip(&origins)
                .any(|(step, origin)| step.id == *id && origin.is_none())
        };
        let reached: Vec<usize> = workflow
            .steps
            .iter()
            .enumerate()
            .filter(|(index, step)| {
                origins.get(*index).is_some_and(Option::is_some)
                    && step.needs.iter().any(&runs_again)
            })
            .map(|(index, _)| index)
            .collect();
        if reached.is_empty() {
            return origins;
        }
        for index in reached {
            if let Some(origin) = origins.get_mut(index) {
                *origin = None;
            }
        }
    }
}

/// The parameters of a run as its context holds them: the values, and the names whose
/// value a caller gave.
pub(crate) type RunParams = (BTreeMap<String, serde_json::Value>, BTreeSet<String>);

/// The parameters of a rerun and the names whose values are carried from the base, or the
/// first refused name, in the order of the names, with the reason.
///
/// There is one entry for every parameter of the current version. A name that the caller
/// of the base gave, which `overridden` of its context says, keeps the value of the base
/// when that value is a string, a number or a boolean and the current definition takes
/// it, and stays overridden, also when the value equals the current default. Every other
/// entry is the default of the current version. A name of the base that the current
/// version does not declare is dropped.
pub(crate) fn rerun_params(
    workflow: &Workflow,
    base: &RunContext,
) -> Result<RunParams, (ParamName, ParamValueError)> {
    let mut params = BTreeMap::new();
    let mut overridden = BTreeSet::new();
    for (name, definition) in &workflow.params {
        let carried = base
            .overridden
            .contains(name.as_str())
            .then(|| base.params.get(name.as_str()))
            .flatten()
            .and_then(scalar);
        let value = match &carried {
            Some(given) => {
                if let Err(source) = definition.check_value(given) {
                    return Err((name.clone(), source));
                }
                overridden.insert(name.as_str().to_owned());
                given
            }
            None => &definition.default,
        };
        params.insert(name.as_str().to_owned(), json_value(value));
    }
    Ok((params, overridden))
}

/// The JSON value of a run context as a parameter value. `None`: it is no string, no
/// number and no boolean.
fn scalar(value: &serde_json::Value) -> Option<ParamValue> {
    match value {
        serde_json::Value::String(text) => Some(ParamValue::String(text.clone())),
        serde_json::Value::Number(number) => Some(ParamValue::Number(number.clone())),
        serde_json::Value::Bool(flag) => Some(ParamValue::Bool(*flag)),
        _ => None,
    }
}
