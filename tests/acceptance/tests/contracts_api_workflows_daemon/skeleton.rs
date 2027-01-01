//! Case 101: the names of the module and the members of its types (specification, section 5).

use std::collections::{BTreeMap, BTreeSet};

use pero_contracts::api::{
    AcceptedVersion, AccessLevel, ApiError, ApplyOutcome, Backend, CheckFinding, CheckLayer,
    CheckReport, CheckedCommand, Command, DaemonBackend, DaemonReloadRequest, DaemonReloadResponse,
    DaemonStatus, DaemonStatusRequest, Handle, ManagedBy, PauseChange, ReloadOutcome, ReloadedFile,
    RunBackend, RunCancelRequest, RunListRequest, RunLogRequest, RunRerunRequest, RunResumeRequest,
    RunShowRequest, RunStartRequest, ScheduleStatus, SecretNamesRequest, SecretNamesResponse,
    SpaceStatus, SpaceVarsRequest, SpaceVarsResponse, StepLoad, WorkflowApplyRequest,
    WorkflowApplyResponse, WorkflowBackend, WorkflowCheckRequest, WorkflowDeleteRequest,
    WorkflowDeleteResponse, WorkflowDetail, WorkflowListRequest, WorkflowListResponse,
    WorkflowPauseRequest, WorkflowResumeRequest, WorkflowSchemaRequest, WorkflowSchemaResponse,
    WorkflowShowRequest, WorkflowSummary, daemon_version,
};
use pero_contracts::state::{AcceptedThrough, AcceptedWorkflow, Actor, PausedState, StepKey};
use pero_contracts::workflow::{
    PoolName, Schedule, SecretName, VarName, Workflow, workflow_schema,
};
use pero_contracts::{ContentHash, SpaceName, Timestamp, WorkflowName};

use crate::support::{key, pool, secret, sp, ts, var, wf2, wn};

/// Compiles only when `Handle` is implemented by `B` for the command `C`.
fn handles<B: Handle<C>, C: Command>() {}

/// Compiles only when `WorkflowBackend` asks for `Handle` of the eight workflow commands.
fn is_a_workflow_backend<B: WorkflowBackend>() {
    handles::<B, WorkflowListRequest>();
    handles::<B, WorkflowShowRequest>();
    handles::<B, WorkflowSchemaRequest>();
    handles::<B, WorkflowCheckRequest>();
    handles::<B, WorkflowApplyRequest>();
    handles::<B, WorkflowDeleteRequest>();
    handles::<B, WorkflowPauseRequest>();
    handles::<B, WorkflowResumeRequest>();
}

/// Compiles only when `DaemonBackend` asks for `Handle` of the four daemon commands.
fn is_a_daemon_backend<B: DaemonBackend>() {
    handles::<B, DaemonStatusRequest>();
    handles::<B, DaemonReloadRequest>();
    handles::<B, SecretNamesRequest>();
    handles::<B, SpaceVarsRequest>();
}

/// Compiles only when `RunBackend` asks for `Handle` of the seven run commands.
fn is_a_run_backend<B: RunBackend>() {
    handles::<B, RunStartRequest>();
    handles::<B, RunRerunRequest>();
    handles::<B, RunResumeRequest>();
    handles::<B, RunCancelRequest>();
    handles::<B, RunListRequest>();
    handles::<B, RunShowRequest>();
    handles::<B, RunLogRequest>();
}

/// Never called: it only has to compile. A `Backend` handles the nineteen commands.
#[allow(dead_code)]
fn the_traits_have_the_shape_of_the_specification<B: Backend>() {
    is_a_run_backend::<B>();
    is_a_workflow_backend::<B>();
    is_a_daemon_backend::<B>();
}

/// The signature of `ScheduleStatus::new`.
type NewScheduleStatus = fn(Option<&Schedule>, Option<&PausedState>, bool) -> ScheduleStatus;

/// The signature of `WorkflowSummary::new`.
type NewSummary = fn(&AcceptedWorkflow, &Workflow, Option<&PausedState>, bool) -> WorkflowSummary;

/// The signature of `WorkflowDetail::new`, with a `String` as the text.
type NewDetail =
    fn(&AcceptedWorkflow, &Workflow, String, Option<&PausedState>, bool) -> WorkflowDetail;

/// The signature of `WorkflowApplyResponse::new`.
type NewApplyResponse =
    fn(SpaceName, WorkflowName, Option<AcceptedVersion>, AcceptedVersion) -> WorkflowApplyResponse;

#[test]
fn case_101_the_module_exports_its_names_and_the_members_of_its_types() {
    let at: Timestamp = ts("2026-12-08T14:00:00.000Z");
    let hash: ContentHash = ContentHash::of(b"a");
    let team: SpaceName = sp("team");
    let nightly: WorkflowName = wn("nightly");
    let fetch: StepKey = key("fetch");

    // The workflow views (section 5.2).
    let accepted = AcceptedVersion {
        version: 2u32,
        hash,
        accepted_at: at,
        accepted_by: Actor::Daemon,
        through: AcceptedThrough::Reload,
        source_root: Some(String::from("/srv/a")),
        source_file: Some(String::from("/srv/a/pero/nightly.yaml")),
    };
    let change = PauseChange {
        at,
        by: Actor::User {
            name: String::from("carol"),
        },
    };
    let schedule = ScheduleStatus {
        definition: Some(Schedule {
            cron: String::from("0 3 * * *"),
            timezone: None,
            enabled: None,
        }),
        paused: true,
        changed: Some(change.clone()),
        active: false,
    };
    let summary = WorkflowSummary {
        space: team.clone(),
        workflow: nightly.clone(),
        description: Some(String::from("d")),
        accepted: accepted.clone(),
        schedule: schedule.clone(),
    };
    let definition: Workflow = wf2();
    let detail = WorkflowDetail {
        summary: summary.clone(),
        definition,
        yaml: String::from("y"),
    };

    // List, show and the workflow schema (section 5.3).
    let list_request = WorkflowListRequest {
        space: Some(team.clone()),
    };
    let list = WorkflowListResponse {
        workflows: vec![summary.clone()],
    };
    let show = WorkflowShowRequest {
        space: team.clone(),
        workflow: nightly.clone(),
    };
    let schema_request = WorkflowSchemaRequest {};
    let schema: schemars::Schema = workflow_schema();
    let schema_response = WorkflowSchemaResponse { schema };

    // The check (section 5.4).
    let layers = [CheckLayer::File, CheckLayer::Environment, CheckLayer::Probe];
    let finding = CheckFinding {
        layer: CheckLayer::Environment,
        step: Some(fetch.clone()),
        message: String::from("m"),
    };
    let checked = CheckedCommand {
        step: fetch,
        workdir: Some(String::from("/srv/apps")),
    };
    let report = CheckReport {
        layers: layers.to_vec(),
        findings: vec![finding.clone()],
        commands: vec![checked.clone()],
    };
    let check = WorkflowCheckRequest {
        space: team.clone(),
        yaml: String::from("y"),
        source_root: Some(String::from("/r")),
    };

    // Apply, delete, pause and resume (section 5.5).
    let apply = WorkflowApplyRequest {
        space: team.clone(),
        yaml: String::from("y"),
        source_root: Some(String::from("/r")),
        base_version: Some(2u32),
    };
    let outcomes = [
        ApplyOutcome::Created,
        ApplyOutcome::Replaced,
        ApplyOutcome::Unchanged,
    ];
    let applied = WorkflowApplyResponse {
        space: team.clone(),
        workflow: nightly.clone(),
        outcome: ApplyOutcome::Unchanged,
        accepted: accepted.clone(),
        previous: Some(accepted.clone()),
    };
    let delete = WorkflowDeleteRequest {
        space: team.clone(),
        workflow: nightly.clone(),
    };
    let deleted = WorkflowDeleteResponse {
        space: team.clone(),
        workflow: nightly.clone(),
        deleted: accepted.clone(),
    };
    let pause = WorkflowPauseRequest {
        space: team.clone(),
        workflow: nightly.clone(),
    };
    let resume = WorkflowResumeRequest {
        space: team.clone(),
        workflow: nightly.clone(),
    };

    // The daemon commands (section 5.6).
    let modes = [ManagedBy::Folder, ManagedBy::Api];
    let load = StepLoad {
        limit: 8u32,
        running: 3u32,
        waiting: 2u32,
    };
    let browsers: PoolName = pool("browsers");
    let status_of_space = SpaceStatus {
        space: team.clone(),
        level: AccessLevel::Member,
        managed_by: ManagedBy::Api,
        parent: Some(sp("parent")),
        timezone: String::from("UTC"),
        schedules_on: true,
        pools: BTreeMap::from([(browsers, load)]),
    };
    let status_request = DaemonStatusRequest {};
    let status = DaemonStatus {
        version: String::from("0.1.0"),
        steps: load,
        spaces: vec![status_of_space.clone()],
    };
    let reload = DaemonReloadRequest {
        space: Some(team.clone()),
    };
    let reload_outcomes = [
        ReloadOutcome::Accepted,
        ReloadOutcome::Rejected,
        ReloadOutcome::Removed,
    ];
    let file = ReloadedFile {
        space: team.clone(),
        file: Some(String::from("/srv/a/pero/nightly.yaml")),
        workflow: Some(nightly),
        outcome: ReloadOutcome::Rejected,
        version: Some(2u32),
        findings: vec![finding],
    };
    let reloaded = DaemonReloadResponse {
        files: vec![file.clone()],
    };
    let secrets_request = SecretNamesRequest {
        space: team.clone(),
    };
    let token: SecretName = secret("PORTAL_TOKEN");
    let secrets = SecretNamesResponse {
        space: team.clone(),
        secrets: BTreeSet::from([token]),
    };
    let vars_request = SpaceVarsRequest {
        space: team.clone(),
    };
    let bucket: VarName = var("BUCKET");
    let vars = SpaceVarsResponse {
        space: team.clone(),
        vars: BTreeMap::from([(bucket, String::from("exports"))]),
    };

    // The functions, with the signatures of section 5.
    let _: fn(&AcceptedWorkflow) -> AcceptedVersion = AcceptedVersion::new;
    let _: NewScheduleStatus = ScheduleStatus::new;
    let _: NewSummary = WorkflowSummary::new;
    let _: NewDetail = WorkflowDetail::new;
    let _: fn(Vec<WorkflowSummary>) -> WorkflowListResponse = WorkflowListResponse::new;
    let _: fn(CheckLayer) -> &'static str = CheckLayer::as_str;
    let _: fn(&CheckReport) -> bool = CheckReport::passed;
    let _: fn(&CheckReport) -> Option<ApiError> = CheckReport::refusal;
    let _: fn(ApplyOutcome) -> &'static str = ApplyOutcome::as_str;
    let _: NewApplyResponse = WorkflowApplyResponse::new;
    let _: fn(ManagedBy) -> &'static str = ManagedBy::as_str;
    let _: fn(String, StepLoad, Vec<SpaceStatus>) -> DaemonStatus = DaemonStatus::new;
    let _: fn(&[u8]) -> Option<String> = daemon_version;
    let _: fn(ReloadOutcome) -> &'static str = ReloadOutcome::as_str;
    let _: fn(Vec<ReloadedFile>) -> DaemonReloadResponse = DaemonReloadResponse::new;

    // `as_str` is usable in a constant.
    const LAYER: &str = CheckLayer::Probe.as_str();
    const OUTCOME: &str = ApplyOutcome::Created.as_str();
    const MODE: &str = ManagedBy::Api.as_str();
    const RELOADED: &str = ReloadOutcome::Removed.as_str();
    assert_eq!([LAYER, OUTCOME, MODE, RELOADED].len(), 4);

    // Every value holds what it was built from.
    assert_eq!(detail.summary, summary);
    assert_eq!(summary.schedule, schedule);
    assert_eq!(schedule.changed, Some(change));
    assert_eq!(list.workflows, [summary]);
    assert_eq!(list_request.space, Some(team.clone()));
    assert_eq!(show.space, team);
    assert_eq!(schema_request, WorkflowSchemaRequest {});
    assert_eq!(schema_response.schema, workflow_schema());
    assert_eq!(report.layers, layers);
    assert_eq!(report.commands, [checked]);
    assert_eq!(check.source_root.as_deref(), Some("/r"));
    assert_eq!(apply.base_version, Some(2));
    assert_eq!(outcomes.len(), 3);
    assert_eq!(applied.previous, Some(accepted.clone()));
    assert_eq!(deleted.deleted, accepted);
    assert_eq!(delete.space, pause.space);
    assert_eq!(pause.workflow, resume.workflow);
    assert_eq!(modes.len(), 2);
    assert_eq!(status_request, DaemonStatusRequest {});
    assert_eq!(status.spaces, [status_of_space]);
    assert_eq!(status.steps, load);
    assert_eq!(reload.space, Some(team.clone()));
    assert_eq!(reload_outcomes.len(), 3);
    assert_eq!(reloaded.files, [file]);
    assert_eq!(secrets_request.space, team);
    assert_eq!(secrets.secrets.len(), 1);
    assert_eq!(vars_request.space, team);
    assert_eq!(vars.vars.len(), 1);
}
