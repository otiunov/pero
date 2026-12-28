//! Runs as the API shows them: the address of a run and the two views.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::hash::ContentHash;
use crate::ids::{RunId, SpaceName, StepId, WorkflowName};
use crate::state::{
    Actor, Attempt, Invocation, NotRunReason, RunContext, RunRequest, RunRequestKind, RunState,
    RunStatus, StepKey, StepState, StepStatus, Trigger,
};
use crate::time::{Interval, Timestamp};
use crate::workflow::Workflow;

/// The address of one run.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RunRef {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The workflow of the run.
    pub workflow: WorkflowName,
    /// The id of the run.
    pub run_id: RunId,
}

impl RunRef {
    /// The order of the run list: `Less` when `self` comes before `other`. A later run id
    /// comes first; for equal run ids the space decides and then the workflow, in rising order.
    pub fn list_order(&self, other: &RunRef) -> Ordering {
        other
            .run_id
            .cmp(&self.run_id)
            .then_with(|| self.space.cmp(&other.space))
            .then_with(|| self.workflow.cmp(&other.workflow))
    }
}

/// One run, as a list shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RunSummary {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The workflow of the run.
    pub workflow: WorkflowName,
    /// The id of the run.
    pub run_id: RunId,
    /// The status of the run.
    pub status: RunStatus,
    /// When the daemon created the run.
    pub started_at: Timestamp,
    /// When the run reached a finished status. Absent before that.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended_at: Option<Timestamp>,
    /// True when the daemon accepted a cancel command for the run. In a run that is not
    /// finished it means that the run is being stopped.
    pub cancel_requested: bool,
    /// How the run was started.
    pub trigger: Trigger,
    /// Who started it.
    pub started_by: Actor,
    /// The interval the run covers.
    pub interval: Interval,
    /// The version of the workflow the run started from.
    pub workflow_version: u32,
}

impl RunSummary {
    /// The summary of the run that the two documents describe.
    ///
    /// The names, the run id, the status and the times come from the state; the trigger, the
    /// actor, the interval and the workflow version from the context. Nothing of the two
    /// documents is compared.
    pub fn new(state: &RunState, context: &RunContext) -> RunSummary {
        RunSummary {
            space: state.space.clone(),
            workflow: state.workflow.clone(),
            run_id: state.run_id.clone(),
            status: state.status,
            started_at: state.started_at,
            ended_at: state.ended_at,
            cancel_requested: state
                .requests
                .iter()
                .any(|request| request.kind == RunRequestKind::Cancel),
            trigger: context.trigger.clone(),
            started_by: context.started_by.clone(),
            interval: context.interval,
            workflow_version: context.workflow_version,
        }
    }

    /// The address of the run.
    pub fn run_ref(&self) -> RunRef {
        RunRef {
            space: self.space.clone(),
            workflow: self.workflow.clone(),
            run_id: self.run_id.clone(),
        }
    }
}

/// One command of a run: a step, or a command of a hook or of a notification.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StepView {
    /// Which command.
    pub step: StepKey,
    /// The steps that must succeed before this one starts, as the workflow lists them.
    /// Empty for a command of a hook or of a notification.
    pub needs: Vec<StepId>,
    /// The status.
    pub status: StepStatus,
    /// Why the step was not run. Present with the status `not_run`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub not_run: Option<NotRunReason>,
    /// The run whose output this step reuses. Present with the status `reused`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reused_from: Option<RunId>,
    /// When the next attempt is due. Present with the status `waiting_for_retry`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retry_at: Option<Timestamp>,
    /// What the latest attempt was started with: the command, the working directory, the
    /// machine and the variables that are not secret. Absent until the first attempt starts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invocation: Option<Invocation>,
    /// The attempts, oldest first.
    pub attempts: Vec<Attempt>,
}

impl StepView {
    /// The view of a command with this state.
    fn of_state(needs: Vec<StepId>, state: StepState) -> StepView {
        StepView {
            step: state.step,
            needs,
            status: state.status,
            not_run: state.not_run,
            reused_from: state.reused_from,
            retry_at: state.retry_at,
            invocation: state.invocation,
            attempts: state.attempts,
        }
    }

    /// The view of a step that has no state yet.
    fn waiting(step: StepKey, needs: Vec<StepId>) -> StepView {
        StepView {
            step,
            needs,
            status: StepStatus::Waiting,
            not_run: None,
            reused_from: None,
            retry_at: None,
            invocation: None,
            attempts: Vec::new(),
        }
    }
}

/// One run with everything the daemon recorded about it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RunDetail {
    /// The run.
    pub run: RunSummary,
    /// The hash of the workflow file the run started from.
    pub workflow_hash: ContentHash,
    /// 1 for a run that is not a rerun; for a rerun, the number of the run it is based on plus 1.
    pub run_attempt: u32,
    /// The value of every parameter of the workflow, by parameter name.
    pub params: BTreeMap<String, serde_json::Value>,
    /// The names of the parameters whose value the caller gave.
    pub overridden: BTreeSet<String>,
    /// The variables of the space as the run started, by key.
    pub vars: BTreeMap<String, String>,
    /// The cancel and resume commands the daemon accepted for the run, oldest first.
    pub requests: Vec<RunRequest>,
    /// The steps in the order of the workflow file, then the commands of hooks and
    /// notifications that have a state.
    pub steps: Vec<StepView>,
}

impl RunDetail {
    /// The view of a run. `workflow` is the workflow the run started from, and `steps` the
    /// step states of the run, in any order.
    ///
    /// The view has one entry for every step of the workflow, in the order of the workflow:
    /// with its state when `steps` holds one, and as `waiting` otherwise. After them comes
    /// one entry for every other state, in the order of the keys. Of two states with the same
    /// key the later one in the vector is used.
    pub fn new(
        state: &RunState,
        context: &RunContext,
        workflow: &Workflow,
        steps: Vec<StepState>,
    ) -> RunDetail {
        let mut states: BTreeMap<StepKey, StepState> = BTreeMap::new();
        for step in steps {
            states.insert(step.step.clone(), step);
        }

        let mut views = Vec::with_capacity(workflow.steps.len().max(states.len()));
        let mut of_the_workflow: BTreeSet<StepKey> = BTreeSet::new();
        for step in &workflow.steps {
            let key = StepKey::from(step.id.clone());
            let needs = step.needs.clone();
            views.push(match states.get(&key) {
                Some(step_state) => StepView::of_state(needs, step_state.clone()),
                None => StepView::waiting(key.clone(), needs),
            });
            of_the_workflow.insert(key);
        }
        for (key, step_state) in states {
            if !of_the_workflow.contains(&key) {
                views.push(StepView::of_state(Vec::new(), step_state));
            }
        }

        RunDetail {
            run: RunSummary::new(state, context),
            workflow_hash: context.workflow_hash,
            run_attempt: context.run_attempt,
            params: context.params.clone(),
            overridden: context.overridden.clone(),
            vars: context.vars.clone(),
            requests: state.requests.clone(),
            steps: views,
        }
    }
}
