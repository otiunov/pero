//! The workflow commands: the views of an accepted workflow, and list, show, the workflow
//! schema, apply, delete, pause and resume. The check is in `check.rs`.

use std::fmt;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::access::AccessLevel;
use super::check::check_source_root;
use super::command::Command;
use super::error::ApiError;
use crate::hash::ContentHash;
use crate::ids::{SpaceName, WorkflowName};
use crate::state::{AcceptedThrough, AcceptedWorkflow, Actor, PausedState};
use crate::time::Timestamp;
use crate::workflow::{Schedule, Workflow};

/// One accepted version of a workflow: what the daemon recorded when it accepted the file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AcceptedVersion {
    /// The workflow version: 1 for the first accepted file, one more for every accepted file
    /// with a new hash.
    pub version: u32,
    /// The hash of the accepted file.
    pub hash: ContentHash,
    /// When the daemon accepted the file.
    pub accepted_at: Timestamp,
    /// Who made the change: the caller of the apply or of the reload command; the daemon for
    /// the periodic check of the folders and for a definition built into the binary.
    pub accepted_by: Actor,
    /// Through what the file was accepted.
    pub through: AcceptedThrough,
    /// The root of the source the workflow came from, as an absolute path. A working
    /// directory that starts with `./` is relative to it. Absent when there is none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_root: Option<String>,
    /// The file that the workflow was read from, as an absolute path. Present only for a
    /// workflow of a folder-managed space.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_file: Option<String>,
}

impl AcceptedVersion {
    /// The view of the record that the daemon keeps next to the accepted copy.
    ///
    /// Every member is taken from the record as it is. The format, the space and the
    /// workflow of the record are not looked at.
    pub fn new(record: &AcceptedWorkflow) -> AcceptedVersion {
        AcceptedVersion {
            version: record.version,
            hash: record.hash,
            accepted_at: record.accepted_at,
            accepted_by: record.accepted_by.clone(),
            through: record.through,
            source_root: record.source_root.clone(),
            source_file: record.source_file.clone(),
        }
    }
}

/// A pause or a resume command that the daemon accepted for a workflow.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PauseChange {
    /// When the daemon accepted the command.
    pub at: Timestamp,
    /// Who gave it.
    pub by: Actor,
}

/// Whether a workflow runs on its schedule, and what decides it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScheduleStatus {
    /// The schedule of the workflow file, as the file has it. Absent when the file has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub definition: Option<Schedule>,
    /// True when the workflow is paused: by the last pause or resume command for it or,
    /// when there was none, by the default of the space.
    pub paused: bool,
    /// The last pause or resume command for the workflow. Absent when there was none: the
    /// default of the space then decides `paused`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub changed: Option<PauseChange>,
    /// True when the daemon starts runs of the workflow on its schedule: the file has a
    /// schedule, the file does not switch it off, and the workflow is not paused.
    pub active: bool,
}

impl ScheduleStatus {
    /// The status of a workflow. `schedule` is the schedule of its accepted file, `paused`
    /// the paused state that the daemon keeps for it, and `schedules_on` the setting of the
    /// space that says whether schedules are on by default.
    ///
    /// With a paused state, the state decides `paused` and `schedules_on` is not looked at;
    /// without one, the workflow is paused exactly when schedules are off by default. The
    /// scheduler takes `active` from this function, so an answer and the scheduler agree.
    pub fn new(
        schedule: Option<&Schedule>,
        paused: Option<&PausedState>,
        schedules_on: bool,
    ) -> ScheduleStatus {
        let is_paused = match paused {
            Some(state) => state.paused,
            None => !schedules_on,
        };
        ScheduleStatus {
            definition: schedule.cloned(),
            paused: is_paused,
            changed: paused.map(|state| PauseChange {
                at: state.changed_at,
                by: state.changed_by.clone(),
            }),
            active: schedule.is_some_and(Schedule::is_enabled) && !is_paused,
        }
    }
}

/// One workflow, as a list shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WorkflowSummary {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The name of the workflow.
    pub workflow: WorkflowName,
    /// The description that the workflow file gives. Absent when the file gives none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The accepted version: the one that runs start from.
    pub accepted: AcceptedVersion,
    /// Whether the workflow runs on its schedule.
    pub schedule: ScheduleStatus,
}

impl WorkflowSummary {
    /// The summary of an accepted workflow. `record` is what the daemon keeps next to the
    /// accepted copy, `definition` the accepted file as it was read, `paused` the paused state
    /// of the workflow, and `schedules_on` the setting of the space.
    ///
    /// The space and the workflow come from the record, the description and the schedule
    /// from the definition. Nothing of the arguments is compared.
    pub fn new(
        record: &AcceptedWorkflow,
        definition: &Workflow,
        paused: Option<&PausedState>,
        schedules_on: bool,
    ) -> WorkflowSummary {
        WorkflowSummary {
            space: record.space.clone(),
            workflow: record.workflow.clone(),
            description: definition.description.clone(),
            accepted: AcceptedVersion::new(record),
            schedule: ScheduleStatus::new(definition.schedule.as_ref(), paused, schedules_on),
        }
    }
}

/// One workflow with its definition.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WorkflowDetail {
    /// The workflow, as a list shows it.
    pub summary: WorkflowSummary,
    /// The accepted file as the daemon read it: the steps, the parameters with their
    /// definitions, the schedule, the hooks and the notifications.
    pub definition: Workflow,
    /// The text of the accepted file, byte for byte.
    pub yaml: String,
}

impl WorkflowDetail {
    /// The view of an accepted workflow. `yaml` is the text of the accepted copy; the other
    /// arguments are those of `WorkflowSummary::new`.
    ///
    /// The text is kept as it is: it is not read and not compared with the definition or
    /// with the hash.
    pub fn new(
        record: &AcceptedWorkflow,
        definition: &Workflow,
        yaml: impl Into<String>,
        paused: Option<&PausedState>,
        schedules_on: bool,
    ) -> WorkflowDetail {
        WorkflowDetail {
            summary: WorkflowSummary::new(record, definition, paused, schedules_on),
            definition: definition.clone(),
            yaml: yaml.into(),
        }
    }
}

/// Lists the workflows of a space, or of every space the caller sees: for each its accepted
/// version, who accepted it and when, and whether it runs on its schedule.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WorkflowListRequest {
    /// Only workflows of this space. Without it: the workflows of every space the caller sees.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub space: Option<SpaceName>,
}

impl Command for WorkflowListRequest {
    type Response = WorkflowListResponse;
    const NAME: &'static str = "workflow_list";
    const READ_ONLY: bool = true;
    const LEVEL: AccessLevel = AccessLevel::Reader;

    fn space(&self) -> Option<&SpaceName> {
        self.space.as_ref()
    }
}

/// The answer of `workflow_list`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WorkflowListResponse {
    /// The workflows, in the order of their spaces and, within a space, of their names.
    pub workflows: Vec<WorkflowSummary>,
}

impl WorkflowListResponse {
    /// The answer that holds these workflows, in the order of their spaces and names.
    ///
    /// Every summary is kept as it was given. Summaries with the same space and the same
    /// workflow keep the order they were given in: no other member is compared.
    pub fn new(mut workflows: Vec<WorkflowSummary>) -> WorkflowListResponse {
        // A stable sort: equal keys keep the order of the argument.
        workflows.sort_by(|a, b| {
            a.space
                .cmp(&b.space)
                .then_with(|| a.workflow.cmp(&b.workflow))
        });
        WorkflowListResponse { workflows }
    }
}

/// Shows one workflow: its accepted version, who accepted it and when, its schedule, its
/// definition with the parameters, and the text of its file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WorkflowShowRequest {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The name of the workflow.
    pub workflow: WorkflowName,
}

impl Command for WorkflowShowRequest {
    type Response = WorkflowDetail;
    const NAME: &'static str = "workflow_show";
    const READ_ONLY: bool = true;
    const LEVEL: AccessLevel = AccessLevel::Reader;

    fn space(&self) -> Option<&SpaceName> {
        Some(&self.space)
    }
}

/// Returns the JSON Schema of a workflow file, as this daemon reads it.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WorkflowSchemaRequest {}

impl Command for WorkflowSchemaRequest {
    type Response = WorkflowSchemaResponse;
    const NAME: &'static str = "workflow_schema";
    const READ_ONLY: bool = true;
    const LEVEL: AccessLevel = AccessLevel::Reader;

    fn space(&self) -> Option<&SpaceName> {
        None
    }
}

/// The answer of `workflow_schema`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WorkflowSchemaResponse {
    /// The JSON Schema of a workflow file.
    pub schema: schemars::Schema,
}

/// Creates or changes a workflow of an API-managed space: the daemon checks the file,
/// stores it and gives it the next version. The answer says which version replaced which.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WorkflowApplyRequest {
    /// The space of the workflow. The name of the workflow is the one the file gives.
    pub space: SpaceName,
    /// The text of the workflow file.
    pub yaml: String,
    /// The root of the clone that the file was applied from, as an absolute path on the
    /// machine of the daemon. A working directory that starts with `./` is relative to it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(extend("pattern" = "^/"))]
    pub source_root: Option<String>,
    /// The version that the change is based on. With it, the daemon refuses the file when
    /// the accepted version of the workflow is another one. Without it, the file replaces
    /// whatever is accepted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(extend("maximum" = u32::MAX))]
    pub base_version: Option<u32>,
}

impl Command for WorkflowApplyRequest {
    type Response = WorkflowApplyResponse;
    const NAME: &'static str = "workflow_apply";
    const READ_ONLY: bool = false;
    const LEVEL: AccessLevel = AccessLevel::Member;

    fn space(&self) -> Option<&SpaceName> {
        Some(&self.space)
    }

    fn validate(&self) -> Result<(), ApiError> {
        check_source_root::<Self>(self.source_root.as_deref())
    }
}

/// What an apply command did with the version of a workflow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ApplyOutcome {
    /// The workflow had no accepted version: the file is its first one.
    Created,
    /// The file replaced the accepted version and got the next version.
    Replaced,
    /// The file is the accepted one, byte for byte: the version stays.
    Unchanged,
}

impl ApplyOutcome {
    /// The text of the outcome, as JSON writes it.
    pub const fn as_str(self) -> &'static str {
        match self {
            ApplyOutcome::Created => "created",
            ApplyOutcome::Replaced => "replaced",
            ApplyOutcome::Unchanged => "unchanged",
        }
    }
}

impl fmt::Display for ApplyOutcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The answer of `workflow_apply`: what happened.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WorkflowApplyResponse {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The name of the workflow, as the file gives it.
    pub workflow: WorkflowName,
    /// What the command did with the version.
    pub outcome: ApplyOutcome,
    /// The accepted version after the command.
    pub accepted: AcceptedVersion,
    /// The accepted version before the command: which version was replaced, and who made
    /// the previous change and when. Absent with the outcome `created`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous: Option<AcceptedVersion>,
}

impl WorkflowApplyResponse {
    /// The answer for a workflow whose accepted version was `previous` before the command
    /// and is `accepted` after it. The outcome follows from the two.
    ///
    /// It is `created` without a previous version, `unchanged` when the two version numbers
    /// are equal, and `replaced` otherwise. Only the version numbers are compared.
    pub fn new(
        space: SpaceName,
        workflow: WorkflowName,
        previous: Option<AcceptedVersion>,
        accepted: AcceptedVersion,
    ) -> WorkflowApplyResponse {
        let outcome = match &previous {
            None => ApplyOutcome::Created,
            Some(before) if before.version == accepted.version => ApplyOutcome::Unchanged,
            Some(_) => ApplyOutcome::Replaced,
        };
        WorkflowApplyResponse {
            space,
            workflow,
            outcome,
            accepted,
            previous,
        }
    }
}

/// Deletes a workflow of an API-managed space. Its runs stay in the history.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WorkflowDeleteRequest {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The name of the workflow.
    pub workflow: WorkflowName,
}

impl Command for WorkflowDeleteRequest {
    type Response = WorkflowDeleteResponse;
    const NAME: &'static str = "workflow_delete";
    const READ_ONLY: bool = false;
    const LEVEL: AccessLevel = AccessLevel::Member;

    fn space(&self) -> Option<&SpaceName> {
        Some(&self.space)
    }
}

/// The answer of `workflow_delete`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WorkflowDeleteResponse {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The name of the workflow.
    pub workflow: WorkflowName,
    /// The accepted version that was deleted.
    pub deleted: AcceptedVersion,
}

/// Pauses the schedule of a workflow. A paused workflow can still be started by hand.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WorkflowPauseRequest {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The name of the workflow.
    pub workflow: WorkflowName,
}

impl Command for WorkflowPauseRequest {
    type Response = WorkflowSummary;
    const NAME: &'static str = "workflow_pause";
    const READ_ONLY: bool = false;
    const LEVEL: AccessLevel = AccessLevel::Member;

    fn space(&self) -> Option<&SpaceName> {
        Some(&self.space)
    }
}

/// Resumes the schedule of a workflow.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WorkflowResumeRequest {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The name of the workflow.
    pub workflow: WorkflowName,
}

impl Command for WorkflowResumeRequest {
    type Response = WorkflowSummary;
    const NAME: &'static str = "workflow_resume";
    const READ_ONLY: bool = false;
    const LEVEL: AccessLevel = AccessLevel::Member;

    fn space(&self) -> Option<&SpaceName> {
        Some(&self.space)
    }
}
