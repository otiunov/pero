//! The preflight check as the API shows it: the layers, the findings, the report and the
//! request of `workflow_check`.

use std::fmt;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::access::AccessLevel;
use super::command::Command;
use super::error::{ApiError, ErrorCode};
use super::requests::rule_broken;
use crate::ids::SpaceName;
use crate::state::StepKey;

/// The rule of a `source_root`, as the error of a request names it.
const SOURCE_ROOT_RULE: &str = "the member source_root is not an absolute path";

/// Checks the `source_root` of a request of the command `C`: when it is given, its text
/// starts with `/`. Nothing else of the path is looked at.
pub(super) fn check_source_root<C: Command>(source_root: Option<&str>) -> Result<(), ApiError> {
    match source_root {
        Some(root) if !root.starts_with('/') => Err(rule_broken::<C>(SOURCE_ROOT_RULE)),
        _ => Ok(()),
    }
}

/// A layer of the preflight check. The order is the order in which the layers are run.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum CheckLayer {
    /// Layer 1, the file: the syntax, unknown fields, the dependencies between the steps, the
    /// schedule and the parameters.
    File,
    /// Layer 2, the environment: secrets, space variables, pools, working directories,
    /// programs and schema files.
    Environment,
    /// Layer 3, the application: the probe commands of the steps.
    Probe,
}

impl CheckLayer {
    /// The text of the layer, as JSON writes it.
    pub const fn as_str(self) -> &'static str {
        match self {
            CheckLayer::File => "file",
            CheckLayer::Environment => "environment",
            CheckLayer::Probe => "probe",
        }
    }
}

impl fmt::Display for CheckLayer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One thing that the preflight check found wrong with a workflow file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CheckFinding {
    /// The layer that found it.
    pub layer: CheckLayer,
    /// The command that the finding is about: a step id, or the key of a command of a hook or
    /// of a notification, such as `on_failure.0`. Absent when it is about no single command.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step: Option<StepKey>,
    /// One sentence for a person or an agent. It starts in lower case, has no full stop at
    /// the end, names the offending value and never holds a secret value. For a fault of the
    /// syntax it names the line and the column.
    pub message: String,
}

/// Writes the message alone when the finding is about no single command, and otherwise the
/// step key, a colon, one space and the message. The layer is not written.
impl fmt::Display for CheckFinding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.step {
            Some(step) => write!(f, "{step}: {}", self.message),
            None => f.write_str(&self.message),
        }
    }
}

/// One command of a checked workflow and the working directory it would run in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CheckedCommand {
    /// Which command: a step id, or the key of a command of a hook or of a notification.
    pub step: StepKey,
    /// The working directory that the command resolved to, as an absolute path. Absent when
    /// the daemon found none; a finding then says so.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workdir: Option<String>,
}

/// What the preflight check found for one workflow file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CheckReport {
    /// The layers that were run, in their order.
    pub layers: Vec<CheckLayer>,
    /// What is wrong with the file. Empty when the file passed.
    pub findings: Vec<CheckFinding>,
    /// Every command of the workflow with the working directory it resolved to: the steps in
    /// the order of the file, then the commands of hooks and notifications. Empty when the
    /// environment layer was not run.
    pub commands: Vec<CheckedCommand>,
}

impl CheckReport {
    /// True when the check found nothing wrong: `findings` is empty.
    pub fn passed(&self) -> bool {
        self.findings.is_empty()
    }

    /// The error that refuses the file: `None` when the check passed, and otherwise an error
    /// with the code `invalid` that names the first finding and says how many there are.
    pub fn refusal(&self) -> Option<ApiError> {
        let first = self.findings.first()?;
        Some(ApiError::new(
            ErrorCode::Invalid,
            format!(
                "the workflow file fails the preflight check, finding 1 of {}: {first}",
                self.findings.len()
            ),
        ))
    }
}

/// Checks a workflow file against a space without accepting it: the file, the environment
/// of the space, and the probe commands of the steps, which the daemon runs. The answer
/// lists what is wrong and the working directory of every command.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WorkflowCheckRequest {
    /// The space to check the file against.
    pub space: SpaceName,
    /// The text of the workflow file.
    pub yaml: String,
    /// The root of the clone that the file belongs to, as an absolute path on the machine of
    /// the daemon. A working directory that starts with `./` is looked for under it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(extend("pattern" = "^/"))]
    pub source_root: Option<String>,
}

impl Command for WorkflowCheckRequest {
    type Response = CheckReport;
    const NAME: &'static str = "workflow_check";
    const READ_ONLY: bool = false;
    const LEVEL: AccessLevel = AccessLevel::Member;

    fn space(&self) -> Option<&SpaceName> {
        Some(&self.space)
    }

    fn validate(&self) -> Result<(), ApiError> {
        check_source_root::<Self>(self.source_root.as_deref())
    }
}
