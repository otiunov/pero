//! The run commands: start, rerun from a step, resume, cancel, list and show.

use std::collections::BTreeMap;
use std::fmt;
use std::num::NonZeroU32;

use schemars::JsonSchema;
use serde::de::{Deserializer, Error as _, MapAccess, Visitor};
use serde::{Deserialize, Serialize};

use super::access::AccessLevel;
use super::command::Command;
use super::error::{ApiError, ErrorCode};
use super::run::{RunDetail, RunRef, RunSummary};
use crate::ids::{RunId, SpaceName, StepId, WorkflowName};
use crate::workflow::{ParamName, ParamValue};

/// The error of a request of the command `C` that breaks a rule spanning several members.
pub(super) fn rule_broken<C: Command>(rule: &str) -> ApiError {
    ApiError::new(
        ErrorCode::BadRequest,
        format!("the request of {} is not valid: {rule}", C::NAME),
    )
}

/// Reads the parameter values of a start request: an object whose keys are parameter names.
/// A name that occurs twice is an error, so that no value is dropped silently.
fn deserialize_params<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<BTreeMap<ParamName, ParamValue>, D::Error> {
    struct ParamsVisitor;

    impl<'de> Visitor<'de> for ParamsVisitor {
        type Value = BTreeMap<ParamName, ParamValue>;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("an object of parameter values by parameter name")
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
            let mut params = BTreeMap::new();
            while let Some(name) = map.next_key::<ParamName>()? {
                if params.contains_key(&name) {
                    return Err(A::Error::custom(format_args!(
                        "the parameter {name} occurs twice"
                    )));
                }
                let value = map.next_value::<ParamValue>()?;
                params.insert(name, value);
            }
            Ok(params)
        }
    }

    deserializer.deserialize_map(ParamsVisitor)
}

/// Starts a run of a workflow. The run is created and the answer comes at once; the command
/// does not wait for the run to finish.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RunStartRequest {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The name of the workflow.
    pub workflow: WorkflowName,
    /// Values for parameters of the workflow, by parameter name. A parameter that is not
    /// named gets its default.
    #[serde(
        default,
        skip_serializing_if = "BTreeMap::is_empty",
        deserialize_with = "deserialize_params"
    )]
    pub params: BTreeMap<ParamName, ParamValue>,
}

impl Command for RunStartRequest {
    type Response = RunResponse;
    const NAME: &'static str = "run_start";
    const READ_ONLY: bool = false;
    const LEVEL: AccessLevel = AccessLevel::Member;

    fn space(&self) -> Option<&SpaceName> {
        Some(&self.space)
    }
}

/// Starts a new run that runs one step of an earlier run again, and every step after it.
/// The steps before it are reused from the earlier run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RunRerunRequest {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The name of the workflow.
    pub workflow: WorkflowName,
    /// The earlier run.
    pub run_id: RunId,
    /// The first step that runs again.
    pub from_step: StepId,
}

impl Command for RunRerunRequest {
    type Response = RunResponse;
    const NAME: &'static str = "run_rerun";
    const READ_ONLY: bool = false;
    const LEVEL: AccessLevel = AccessLevel::Member;

    fn space(&self) -> Option<&SpaceName> {
        Some(&self.space)
    }
}

/// Continues a run that needs attention: the lost step runs again, on the responsibility of
/// the caller.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RunResumeRequest {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The name of the workflow.
    pub workflow: WorkflowName,
    /// The run.
    pub run_id: RunId,
}

impl Command for RunResumeRequest {
    type Response = RunResponse;
    const NAME: &'static str = "run_resume";
    const READ_ONLY: bool = false;
    const LEVEL: AccessLevel = AccessLevel::Member;

    fn space(&self) -> Option<&SpaceName> {
        Some(&self.space)
    }
}

/// Stops a run that is not finished.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RunCancelRequest {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The name of the workflow.
    pub workflow: WorkflowName,
    /// The run.
    pub run_id: RunId,
}

impl Command for RunCancelRequest {
    type Response = RunResponse;
    const NAME: &'static str = "run_cancel";
    const READ_ONLY: bool = false;
    const LEVEL: AccessLevel = AccessLevel::Member;

    fn space(&self) -> Option<&SpaceName> {
        Some(&self.space)
    }
}

/// The answer of the commands that start or change one run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RunResponse {
    /// The run as it is after the daemon accepted the command.
    pub run: RunSummary,
}

/// The number of runs in an answer of `run_list` when the request names none.
pub const DEFAULT_RUN_LIST_LIMIT: u32 = 50;
/// The most runs in an answer of `run_list`.
pub const MAX_RUN_LIST_LIMIT: u32 = 500;

/// Lists runs, newest first.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("dependentRequired" = {"workflow": ["space"]}))]
pub struct RunListRequest {
    /// Only runs of this space. Without it: the runs of every space the caller sees.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub space: Option<SpaceName>,
    /// Only runs of this workflow. Needs `space`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workflow: Option<WorkflowName>,
    /// `true`: only runs that are not finished. Left out or `false`: finished runs too.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    /// The most runs in one answer: 50 when left out, and at most 500.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(extend("maximum" = u32::MAX))]
    pub limit: Option<NonZeroU32>,
    /// Only the runs that follow this address in the list: send the `next` of the answer
    /// before to read on, until an answer has no `next`. An answer with a `next` can hold
    /// fewer runs than `limit`, also none: only an answer without `next` ends the list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<RunRef>,
}

impl RunListRequest {
    /// True when the request asks only for runs that are not finished: `active` is
    /// `Some(true)`.
    pub fn active_only(&self) -> bool {
        self.active == Some(true)
    }

    /// The most runs the answer may hold: `limit`, or `DEFAULT_RUN_LIST_LIMIT` without it,
    /// and never more than `MAX_RUN_LIST_LIMIT`.
    pub fn effective_limit(&self) -> u32 {
        match self.limit {
            Some(limit) => limit.get().min(MAX_RUN_LIST_LIMIT),
            None => DEFAULT_RUN_LIST_LIMIT,
        }
    }
}

impl Command for RunListRequest {
    type Response = RunListResponse;
    const NAME: &'static str = "run_list";
    const READ_ONLY: bool = true;
    const LEVEL: AccessLevel = AccessLevel::Reader;

    fn space(&self) -> Option<&SpaceName> {
        self.space.as_ref()
    }

    fn validate(&self) -> Result<(), ApiError> {
        if self.workflow.is_some() && self.space.is_none() {
            return Err(rule_broken::<Self>(
                "the member workflow needs the member space",
            ));
        }
        Ok(())
    }
}

/// The answer of `run_list`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RunListResponse {
    /// The runs, newest first.
    pub runs: Vec<RunSummary>,
    /// The address at which this answer stopped: send it as `after` to read on. Without it
    /// the answer holds the list to its end; with it, nothing says that a run follows.
    /// It is the last run of `runs`, unless the daemon ended the answer early: then it can be
    /// another address, and `runs` can hold fewer runs than the limit, also none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<RunRef>,
}

/// Shows one run: what it was started with, and every step with its attempts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RunShowRequest {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The name of the workflow.
    pub workflow: WorkflowName,
    /// The run.
    pub run_id: RunId,
}

impl Command for RunShowRequest {
    type Response = RunDetail;
    const NAME: &'static str = "run_show";
    const READ_ONLY: bool = true;
    const LEVEL: AccessLevel = AccessLevel::Reader;

    fn space(&self) -> Option<&SpaceName> {
        Some(&self.space)
    }
}
