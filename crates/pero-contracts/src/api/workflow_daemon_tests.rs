//! Unit tests of the workflow and the daemon commands. The acceptance tests in
//! `tests/acceptance/tests/contracts_api_workflows_daemon/` cover the statements of the
//! specification of 016; these check the same functions in a build of this crate alone.

use schemars::schema_for;
use serde_json::{Value, json};

use super::*;
use crate::state::{AcceptedWorkflow, PausedState};
use crate::workflow::{Schedule, Workflow, workflow_schema};

const RECORD: &str = r#"{"format":1,"space":"team","workflow":"portal-export","version":7,"hash":"sha256:fc7c0e3d24a1b7e9fa866847a83a25f504d78d1fdc9a09f862cbc8f904883f1f","accepted_at":"2026-12-08T14:00:00.000Z","accepted_by":{"kind":"user","name":"alice"},"through":"reload","source_root":"/srv/pero/spaces/team/portal","source_file":"/srv/pero/spaces/team/portal/pero/portal-export.yaml"}"#;
const DEFINITION: &str = r#"{"format":1,"name":"adhoc-report","description":"A report","schedule":{"cron":"0 3 * * *"},"steps":[{"id":"report","run":"uv run report.py"}]}"#;

fn record() -> AcceptedWorkflow {
    serde_json::from_str(RECORD).unwrap()
}

fn definition() -> Workflow {
    serde_json::from_str(DEFINITION).unwrap()
}

fn state(paused: bool) -> PausedState {
    serde_json::from_value(json!({
        "format": 1, "space": "sandbox", "workflow": "other", "paused": paused,
        "changed_at": "2026-12-10T09:30:00.000Z",
        "changed_by": {"kind": "user", "name": "carol"}
    }))
    .unwrap()
}

fn schedule(enabled: Option<bool>) -> Schedule {
    Schedule {
        cron: "0 3 * * *".to_string(),
        timezone: None,
        enabled,
    }
}

fn version(number: u32) -> AcceptedVersion {
    let mut version = AcceptedVersion::new(&record());
    version.version = number;
    version
}

fn summary(space: &str, workflow: &str, number: u32) -> WorkflowSummary {
    let mut summary = WorkflowSummary::new(&record(), &definition(), None, true);
    summary.space = space.parse().unwrap();
    summary.workflow = workflow.parse().unwrap();
    summary.accepted.version = number;
    summary
}

fn reloaded(space: &str, file: &str, outcome: ReloadOutcome) -> ReloadedFile {
    ReloadedFile {
        space: space.parse().unwrap(),
        file: Some(file.to_string()),
        workflow: None,
        outcome,
        version: None,
        findings: Vec::new(),
    }
}

/// A rejected path: an entry with a file and without a workflow and a version.
fn rej(space: &str, file: &str) -> ReloadedFile {
    reloaded(space, file, ReloadOutcome::Rejected)
}

/// The entry of a removed workflow, with the file of its record or without one.
fn removed(space: &str, file: Option<&str>, workflow: &str, version: u32) -> ReloadedFile {
    ReloadedFile {
        space: space.parse().unwrap(),
        file: file.map(str::to_string),
        workflow: Some(workflow.parse().unwrap()),
        outcome: ReloadOutcome::Removed,
        version: Some(version),
        findings: Vec::new(),
    }
}

/// The space, the file and the workflow of every entry of an answer, in its order.
fn keys(answer: &DaemonReloadResponse) -> Vec<(&str, Option<&str>, Option<&str>)> {
    answer
        .files
        .iter()
        .map(|file| {
            (
                file.space.as_str(),
                file.file.as_deref(),
                file.workflow.as_ref().map(|workflow| workflow.as_str()),
            )
        })
        .collect()
}

fn finding(step: Option<&str>, message: &str) -> CheckFinding {
    CheckFinding {
        layer: CheckLayer::Environment,
        step: step.map(|step| step.parse().unwrap()),
        message: message.to_string(),
    }
}

#[test]
fn the_table_holds_the_twelve_commands_after_the_seven() {
    let entries: Vec<(&str, bool, AccessLevel)> = COMMANDS
        .iter()
        .skip(7)
        .take(12)
        .map(|info| (info.name, info.read_only, info.level))
        .collect();
    let reader = AccessLevel::Reader;
    let member = AccessLevel::Member;
    assert_eq!(
        entries,
        [
            ("workflow_list", true, reader),
            ("workflow_show", true, reader),
            ("workflow_schema", true, reader),
            ("workflow_check", false, member),
            ("workflow_apply", false, member),
            ("workflow_delete", false, member),
            ("workflow_pause", false, member),
            ("workflow_resume", false, member),
            ("daemon_status", true, reader),
            ("daemon_reload", false, member),
            ("secret_names", true, reader),
            ("space_vars", true, reader),
        ]
    );
    let info = command("workflow_apply").unwrap();
    assert_eq!(
        serde_json::to_value((info.request_schema)()).unwrap(),
        serde_json::to_value(schema_for!(WorkflowApplyRequest)).unwrap()
    );
    assert_eq!(
        serde_json::to_value((info.response_schema)()).unwrap(),
        serde_json::to_value(schema_for!(WorkflowApplyResponse)).unwrap()
    );
    assert!(command("workflow").is_none());
    assert_eq!(
        route("GET", "/v1/daemon_status").unwrap_err().code,
        ErrorCode::MethodNotAllowed
    );
}

#[test]
fn a_request_names_its_space_or_none() {
    assert_eq!(WorkflowListRequest::default().space(), None);
    assert_eq!(DaemonReloadRequest::default().space(), None);
    assert_eq!(WorkflowSchemaRequest {}.space(), None);
    assert_eq!(DaemonStatusRequest {}.space(), None);
    let team: crate::SpaceName = "team".parse().unwrap();
    let list = WorkflowListRequest {
        space: Some(team.clone()),
    };
    assert_eq!(list.space(), Some(&team));
    let vars = SpaceVarsRequest {
        space: team.clone(),
    };
    assert_eq!(vars.space(), Some(&team));
}

#[test]
fn the_requests_without_members_are_written_as_an_empty_object() {
    assert_eq!(
        serde_json::to_string(&WorkflowSchemaRequest {}).unwrap(),
        "{}"
    );
    assert_eq!(
        serde_json::to_string(&DaemonStatusRequest {}).unwrap(),
        "{}"
    );
    assert_eq!(
        serde_json::to_string(&WorkflowListRequest::default()).unwrap(),
        "{}"
    );
    assert_eq!(
        decode_request::<DaemonStatusRequest>(b"").unwrap(),
        DaemonStatusRequest {}
    );
    let error = decode_request::<WorkflowSchemaRequest>(br#"{"space":"team"}"#).unwrap_err();
    assert_eq!(
        error.message,
        "the request of workflow_schema is not valid: unknown field `space`, there are no fields at line 1 column 8"
    );
}

#[test]
fn a_source_root_starts_with_a_slash() {
    for root in ["", "relative/path", "./x", "~/x", " /x", "C:\\x"] {
        let body = json!({"space": "team", "yaml": "", "source_root": root}).to_string();
        let check = decode_request::<WorkflowCheckRequest>(body.as_bytes()).unwrap_err();
        assert_eq!(check.code, ErrorCode::BadRequest, "{root}");
        assert_eq!(
            check.message,
            "the request of workflow_check is not valid: the member source_root is not an absolute path"
        );
        let apply = decode_request::<WorkflowApplyRequest>(body.as_bytes()).unwrap_err();
        assert_eq!(
            apply.message,
            "the request of workflow_apply is not valid: the member source_root is not an absolute path"
        );
    }
    for root in ["/", "/home/bob/reports", "/a/../b/", "//x", "/ü b"] {
        let body = json!({"space": "team", "yaml": "", "source_root": root}).to_string();
        let check = decode_request::<WorkflowCheckRequest>(body.as_bytes()).unwrap();
        assert_eq!(check.source_root.as_deref(), Some(root));
        let apply = decode_request::<WorkflowApplyRequest>(body.as_bytes()).unwrap();
        assert_eq!(apply.source_root.as_deref(), Some(root));
    }
    let none = decode_request::<WorkflowApplyRequest>(
        br#"{"space":"team","yaml":"","source_root":null,"base_version":null}"#,
    )
    .unwrap();
    assert_eq!(none.source_root, None);
    assert_eq!(none.base_version, None);
}

#[test]
fn the_schemas_carry_the_pattern_and_the_bounds() {
    for schema in [
        schema_for!(WorkflowCheckRequest),
        schema_for!(WorkflowApplyRequest),
    ] {
        let schema = serde_json::to_value(schema).unwrap();
        assert_eq!(schema["properties"]["source_root"]["pattern"], "^/");
    }
    let schema = serde_json::to_value(schema_for!(WorkflowApplyRequest)).unwrap();
    let base = &schema["properties"]["base_version"];
    assert_eq!(base["minimum"], 0);
    assert_eq!(base["maximum"], 4_294_967_295_u64);
    assert_eq!(schema["required"], json!(["space", "yaml"]));
    assert_eq!(schema["additionalProperties"], false);
}

#[test]
fn an_accepted_version_is_the_record_without_its_address() {
    let mut record = record();
    assert_eq!(
        serde_json::to_string(&AcceptedVersion::new(&record)).unwrap(),
        RECORD.replace(
            r#""format":1,"space":"team","workflow":"portal-export","#,
            ""
        )
    );
    record.source_root = None;
    let version = AcceptedVersion::new(&record);
    assert_eq!(version.source_root, None);
    assert_eq!(version.source_file, record.source_file);
    assert!(serde_json::from_str::<AcceptedVersion>(RECORD).is_err());
}

#[test]
fn the_status_of_a_schedule_for_the_24_combinations() {
    let schedules = [
        None,
        Some(schedule(None)),
        Some(schedule(Some(true))),
        Some(schedule(Some(false))),
    ];
    let states = [None, Some(state(true)), Some(state(false))];
    let mut active = 0;
    for schedule in &schedules {
        for state in &states {
            for schedules_on in [true, false] {
                let status = ScheduleStatus::new(schedule.as_ref(), state.as_ref(), schedules_on);
                let paused = match state {
                    Some(state) => state.paused,
                    None => !schedules_on,
                };
                let enabled = matches!(schedule, Some(schedule) if schedule.enabled != Some(false));
                assert_eq!(status.definition, *schedule);
                assert_eq!(status.paused, paused);
                assert_eq!(status.active, enabled && !paused);
                assert_eq!(status.changed.is_some(), state.is_some());
                if let (Some(changed), Some(state)) = (&status.changed, state) {
                    assert_eq!(changed.at, state.changed_at);
                    assert_eq!(changed.by, state.changed_by);
                }
                active += u32::from(status.active);
            }
        }
    }
    assert_eq!(active, 6);
    assert_eq!(
        serde_json::to_string(&ScheduleStatus::new(None, None, false)).unwrap(),
        r#"{"paused":true,"active":false}"#
    );
}

#[test]
fn a_summary_and_a_detail_compare_nothing() {
    let resumed = state(false);
    let summary = WorkflowSummary::new(&record(), &definition(), Some(&resumed), false);
    assert_eq!(summary.space.as_str(), "team");
    assert_eq!(summary.workflow.as_str(), "portal-export");
    assert_eq!(summary.description.as_deref(), Some("A report"));
    assert_eq!(summary.accepted, AcceptedVersion::new(&record()));
    assert!(!summary.schedule.paused);
    assert!(summary.schedule.active);

    let detail = WorkflowDetail::new(&record(), &definition(), "not yaml: [", None, false);
    assert_eq!(detail.yaml, "not yaml: [");
    assert_eq!(detail.definition, definition());
    assert_eq!(
        detail.summary,
        WorkflowSummary::new(&record(), &definition(), None, false)
    );
    let text = serde_json::to_string(&detail).unwrap();
    assert_eq!(
        serde_json::from_str::<WorkflowDetail>(&text).unwrap(),
        detail
    );
}

#[test]
fn a_workflow_list_is_ordered_by_space_and_name_and_keeps_equal_keys() {
    let given = vec![
        summary("team", "a_b", 1),
        summary("team", "a0", 2),
        summary("9", "w", 3),
        summary("team", "a-b", 4),
        summary("10", "w", 5),
        summary("team", "a0", 6),
        summary("team", "a0", 1),
    ];
    let answer = WorkflowListResponse::new(given);
    let order: Vec<u32> = answer
        .workflows
        .iter()
        .map(|summary| summary.accepted.version)
        .collect();
    assert_eq!(order, [5, 3, 4, 2, 6, 1, 1]);
    assert_eq!(
        serde_json::to_string(&WorkflowListResponse::new(Vec::new())).unwrap(),
        r#"{"workflows":[]}"#
    );
    assert!(serde_json::from_str::<WorkflowListResponse>("{}").is_err());
    assert!(serde_json::from_str::<WorkflowListResponse>(r#"{"workflows":null}"#).is_err());
}

#[test]
fn the_outcome_of_an_apply_follows_from_the_two_version_numbers() {
    let space: crate::SpaceName = "sandbox".parse().unwrap();
    let workflow: crate::WorkflowName = "adhoc-report".parse().unwrap();
    let answer = |previous: Option<AcceptedVersion>, accepted: AcceptedVersion| {
        WorkflowApplyResponse::new(space.clone(), workflow.clone(), previous, accepted)
    };
    assert_eq!(answer(None, version(1)).outcome, ApplyOutcome::Created);
    assert_eq!(
        answer(Some(version(2)), version(3)).outcome,
        ApplyOutcome::Replaced
    );
    assert_eq!(
        answer(Some(version(3)), version(2)).outcome,
        ApplyOutcome::Replaced
    );
    let mut moved = version(3);
    moved.source_root = Some("/home/bob/reports-2".to_string());
    let unchanged = answer(Some(version(3)), moved.clone());
    assert_eq!(unchanged.outcome, ApplyOutcome::Unchanged);
    assert_eq!(unchanged.accepted, moved);
    assert_eq!(unchanged.previous, Some(version(3)));
    let created = serde_json::to_value(answer(None, version(1))).unwrap();
    assert_eq!(created["outcome"], "created");
    assert!(created.get("previous").is_none());
}

#[test]
fn the_four_enums_have_their_texts() {
    fn texts<T>(values: &[T], as_str: fn(T) -> &'static str) -> Vec<&'static str>
    where
        T: Copy + std::fmt::Display + serde::Serialize + serde::de::DeserializeOwned + PartialEq,
    {
        values
            .iter()
            .map(|value| {
                let text = as_str(*value);
                assert_eq!(value.to_string(), text);
                let json = serde_json::to_string(value).unwrap();
                assert_eq!(json, format!("\"{text}\""));
                assert!(serde_json::from_str::<T>(&json).unwrap() == *value);
                text
            })
            .collect()
    }
    assert_eq!(
        texts(
            &[CheckLayer::File, CheckLayer::Environment, CheckLayer::Probe],
            CheckLayer::as_str
        ),
        ["file", "environment", "probe"]
    );
    assert!(CheckLayer::File < CheckLayer::Environment);
    assert!(CheckLayer::Environment < CheckLayer::Probe);
    assert_eq!(
        texts(
            &[
                ApplyOutcome::Created,
                ApplyOutcome::Replaced,
                ApplyOutcome::Unchanged
            ],
            ApplyOutcome::as_str
        ),
        ["created", "replaced", "unchanged"]
    );
    assert_eq!(
        texts(&[ManagedBy::Folder, ManagedBy::Api], ManagedBy::as_str),
        ["folder", "api"]
    );
    assert_eq!(
        texts(
            &[
                ReloadOutcome::Accepted,
                ReloadOutcome::Rejected,
                ReloadOutcome::Removed
            ],
            ReloadOutcome::as_str
        ),
        ["accepted", "rejected", "removed"]
    );
    for text in ["\"File\"", "\"layer1\"", "\"\"", "1", "null"] {
        assert!(serde_json::from_str::<CheckLayer>(text).is_err(), "{text}");
    }
}

#[test]
fn a_refusal_names_the_first_finding_and_how_many_there_are() {
    assert_eq!(finding(None, "m").to_string(), "m");
    assert_eq!(
        finding(Some("on_failure.0"), "m").to_string(),
        "on_failure.0: m"
    );
    let mut report = CheckReport {
        layers: Vec::new(),
        findings: Vec::new(),
        commands: Vec::new(),
    };
    assert!(report.passed());
    assert_eq!(report.refusal(), None);

    report.findings = vec![
        finding(None, "the space archive has no variable PORTAL_API_URL"),
        finding(Some("fetch"), "second"),
        finding(Some("load"), "third"),
    ];
    assert!(!report.passed());
    let error = report.refusal().unwrap();
    assert_eq!(error.code, ErrorCode::Invalid);
    assert_eq!(error.status(), 422);
    assert_eq!(
        error.message,
        "the workflow file fails the preflight check, finding 1 of 3: the space archive has no variable PORTAL_API_URL"
    );

    report.findings = vec![finding(None, &"é".repeat(600))];
    let cut = report.refusal().unwrap().message;
    assert_eq!(cut.chars().count(), MAX_MESSAGE_CHARS);
    assert_eq!(
        cut,
        format!(
            "the workflow file fails the preflight check, finding 1 of 1: {}",
            "é".repeat(451)
        )
    );
}

#[test]
fn a_report_always_names_its_three_lists() {
    let text = r#"{"layers":["file"],"findings":[{"layer":"file","message":"m"}],"commands":[]}"#;
    let report: CheckReport = serde_json::from_str(text).unwrap();
    assert_eq!(serde_json::to_string(&report).unwrap(), text);
    for member in ["layers", "findings", "commands"] {
        let mut value: Value = serde_json::from_str(text).unwrap();
        value[member] = Value::Null;
        assert!(serde_json::from_value::<CheckReport>(value.clone()).is_err());
        value.as_object_mut().unwrap().remove(member);
        assert!(serde_json::from_value::<CheckReport>(value).is_err());
    }
    let key = r#"{"layers":[],"findings":[{"layer":"file","step":"fetch.0","message":"m"}],"commands":[]}"#;
    assert!(serde_json::from_str::<CheckReport>(key).is_err());
}

#[test]
fn the_status_holds_its_spaces_in_the_order_of_their_names() {
    let entry = |space: &str, timezone: &str| SpaceStatus {
        space: space.parse().unwrap(),
        level: AccessLevel::Member,
        managed_by: ManagedBy::Folder,
        parent: None,
        timezone: timezone.to_string(),
        schedules_on: true,
        pools: Default::default(),
    };
    let load = StepLoad {
        limit: 8,
        running: 3,
        waiting: 2,
    };
    let status = DaemonStatus::new(
        "",
        load,
        vec![
            entry("team", "1"),
            entry("9", "2"),
            entry("team", "0"),
            entry("10", "3"),
        ],
    );
    assert_eq!(status.version, "");
    assert_eq!(status.steps, load);
    let order: Vec<&str> = status
        .spaces
        .iter()
        .map(|space| space.timezone.as_str())
        .collect();
    assert_eq!(order, ["3", "2", "1", "0"]);
    assert_eq!(
        daemon_version(&serde_json::to_vec(&status).unwrap()),
        Some(String::new())
    );
    let empty = DaemonStatus::new("0.1.0", load, Vec::new());
    assert_eq!(
        serde_json::to_string(&empty).unwrap(),
        r#"{"version":"0.1.0","steps":{"limit":8,"running":3,"waiting":2},"spaces":[]}"#
    );
}

#[test]
fn the_version_is_read_from_a_body_without_the_rest() {
    let some: [(&[u8], &str); 4] = [
        (
            br#"{"version":"0.2.0","later":{"a":[1,2]},"spaces":7}"#,
            "0.2.0",
        ),
        (b" {\"x\":null,\"version\":\"\"} ", ""),
        (b"\n{\"version\":\"a\\u00e9\"}\t\r\n", "a\u{e9}"),
        (br#"{"later":{"version":7,"version":8},"version":"1"}"#, "1"),
    ];
    for (body, version) in some {
        assert_eq!(daemon_version(body).as_deref(), Some(version));
    }
    let none: [&[u8]; 19] = [
        b"",
        b"{}",
        b"[]",
        b"null",
        br#"["version","0.1.0"]"#,
        br#"["0.1.0"]"#,
        br#"{"version":1}"#,
        br#"{"version":null}"#,
        br#"{"Version":"0.1.0"}"#,
        br#"{"version":"0.1.0","version":"0.1.0"}"#,
        br#"{"version":"0.1.0","version":7}"#,
        br#"{"version":"0.1.0"} x"#,
        br#"{"version":"0.1.0"}{}"#,
        br#"{"version":"0.1.0""#,
        br#"{"version":"0.1.0","a":"#,
        br#"{"error":{"code":"internal","message":"x"}}"#,
        br#"{"later":{"version":"9"}}"#,
        b"{\"version\":\"\xff\"}",
        b"{\"version\":\"0.1.0\",\"a\":\"\xff\"}",
    ];
    for body in none {
        assert_eq!(
            daemon_version(body),
            None,
            "{}",
            String::from_utf8_lossy(body)
        );
    }
}

#[test]
fn a_reload_answer_is_ordered_by_space_and_file_and_keeps_equal_keys() {
    let given = vec![
        reloaded("team", "/z/a/b.yaml", ReloadOutcome::Rejected),
        reloaded("team", "/z/a.yaml", ReloadOutcome::Accepted),
        reloaded("team", "/z/a.yaml", ReloadOutcome::Removed),
        reloaded("team", "/z/a-b.yaml", ReloadOutcome::Rejected),
        reloaded("team", "/z/B.yaml", ReloadOutcome::Rejected),
        reloaded("archive", "/z/z.yaml", ReloadOutcome::Removed),
    ];
    let answer = DaemonReloadResponse::new(given);
    let order: Vec<(&str, ReloadOutcome)> = answer
        .files
        .iter()
        .map(|file| (file.file.as_deref().unwrap(), file.outcome))
        .collect();
    assert_eq!(
        order,
        [
            ("/z/z.yaml", ReloadOutcome::Removed),
            ("/z/B.yaml", ReloadOutcome::Rejected),
            ("/z/a-b.yaml", ReloadOutcome::Rejected),
            ("/z/a.yaml", ReloadOutcome::Accepted),
            ("/z/a.yaml", ReloadOutcome::Removed),
            ("/z/a/b.yaml", ReloadOutcome::Rejected),
        ]
    );
    let other = DaemonReloadResponse::new(vec![
        reloaded("team", "/z/a.yaml", ReloadOutcome::Removed),
        reloaded("team", "/z/a.yaml", ReloadOutcome::Accepted),
    ]);
    assert_eq!(other.files[0].outcome, ReloadOutcome::Removed);
    assert_eq!(
        serde_json::to_string(&other.files[0]).unwrap(),
        r#"{"space":"team","file":"/z/a.yaml","outcome":"removed","findings":[]}"#
    );
    assert!(
        serde_json::from_str::<ReloadedFile>(
            r#"{"space":"team","file":"/z/a.yaml","outcome":"removed"}"#
        )
        .is_err()
    );
}

// Case 20 of 030: an entry without a file stands first in its space, a text stands before a
// longer text that starts with it, and entries without a file keep the order they were given
// in.
#[test]
fn a_reload_answer_puts_an_entry_without_a_file_first_and_a_text_before_a_longer_one() {
    let answer = DaemonReloadResponse::new(vec![
        rej("team-eu", "/a"),
        removed("team", None, "b", 2),
        rej("team", "/srv/x"),
        removed("team", None, "a", 1),
        rej("team", "/srv/x-eu/pero/r.yaml"),
        rej("team", "/srv/x/pero"),
    ]);
    assert_eq!(
        keys(&answer),
        [
            ("team", None, Some("b")),
            ("team", None, Some("a")),
            ("team", Some("/srv/x"), None),
            ("team", Some("/srv/x-eu/pero/r.yaml"), None),
            ("team", Some("/srv/x/pero"), None),
            ("team-eu", Some("/a"), None),
        ]
    );
    assert_eq!(answer.files[0].version, Some(2));
    assert_eq!(answer.files[1].version, Some(1));
}

// Beside case 20 of 030, for finding F3 of its design review 1: an entry without a file is
// not an entry with the empty text as its file, and it stands before that one, whichever is
// given first.
#[test]
fn a_reload_answer_puts_an_entry_without_a_file_before_one_with_the_empty_text() {
    let answer = DaemonReloadResponse::new(vec![
        rej("team", "/a"),
        rej("team", ""),
        removed("team", None, "b", 2),
        removed("team", Some(""), "c", 3),
        removed("team", None, "a", 1),
    ]);
    assert_eq!(
        keys(&answer),
        [
            ("team", None, Some("b")),
            ("team", None, Some("a")),
            ("team", Some(""), None),
            ("team", Some(""), Some("c")),
            ("team", Some("/a"), None),
        ]
    );
    let other = DaemonReloadResponse::new(vec![
        removed("team", None, "a", 1),
        rej("team", ""),
        removed("team", None, "b", 2),
    ]);
    assert_eq!(
        keys(&other),
        [
            ("team", None, Some("a")),
            ("team", None, Some("b")),
            ("team", Some(""), None),
        ]
    );
}

// Beside case 20 of 030, for finding F3 of its design review 1: the spaces are compared in
// the byte order of their whole names, so `team-eu` stands before `teamb`, which it would
// follow if the `-` were left out.
#[test]
fn a_reload_answer_compares_the_spaces_with_their_hyphens() {
    let answer = DaemonReloadResponse::new(vec![
        rej("teamb", "/a"),
        removed("teamb", None, "w", 1),
        rej("team-eu", "/b"),
        rej("team", "/c"),
        removed("team-eu", None, "v", 2),
        rej("team-a", "/d"),
    ]);
    assert_eq!(
        keys(&answer),
        [
            ("team", Some("/c"), None),
            ("team-a", Some("/d"), None),
            ("team-eu", None, Some("v")),
            ("team-eu", Some("/b"), None),
            ("teamb", None, Some("w")),
            ("teamb", Some("/a"), None),
        ]
    );
}

// Case 21 of 030: an absent `file` and `null` read as an entry without a file, which is
// written without the member.
#[test]
fn an_entry_without_a_file_is_read_from_an_absent_member_and_from_null() {
    const T1: &str =
        r#"{"space":"team","workflow":"nightly","outcome":"removed","version":2,"findings":[]}"#;
    const T1N: &str = r#"{"space":"team","file":null,"workflow":"nightly","outcome":"removed","version":2,"findings":[]}"#;
    let absent: ReloadedFile = serde_json::from_str(T1).unwrap();
    let null: ReloadedFile = serde_json::from_str(T1N).unwrap();
    assert_eq!(absent.file, None);
    assert_eq!(null.file, None);
    assert_eq!(absent, null);
    assert_eq!(absent, removed("team", None, "nightly", 2));
    assert_eq!(serde_json::to_string(&absent).unwrap(), T1);
    assert_eq!(serde_json::to_string(&null).unwrap(), T1);
}

#[test]
fn secret_names_and_space_variables_are_written_in_the_order_of_the_names() {
    let secrets: SecretNamesResponse =
        serde_json::from_str(r#"{"space":"team","secrets":["S3_KEY","PORTAL_TOKEN","S3_KEY"]}"#)
            .unwrap();
    assert_eq!(
        serde_json::to_string(&secrets).unwrap(),
        r#"{"space":"team","secrets":["PORTAL_TOKEN","S3_KEY"]}"#
    );
    let vars: SpaceVarsResponse =
        serde_json::from_str(r#"{"space":"team","vars":{"PORTAL_API_URL":"u","BUCKET":""}}"#)
            .unwrap();
    assert_eq!(
        serde_json::to_string(&vars).unwrap(),
        r#"{"space":"team","vars":{"BUCKET":"","PORTAL_API_URL":"u"}}"#
    );
    for text in [
        r#"{"space":"team"}"#,
        r#"{"space":"team","secrets":null}"#,
        r#"{"space":"team","secrets":["portal_token"]}"#,
    ] {
        assert!(
            serde_json::from_str::<SecretNamesResponse>(text).is_err(),
            "{text}"
        );
    }
    for text in [
        r#"{"space":"team"}"#,
        r#"{"space":"team","vars":null}"#,
        r#"{"space":"team","vars":{"bucket":"x"}}"#,
        r#"{"space":"team","vars":{"BUCKET":1}}"#,
    ] {
        assert!(
            serde_json::from_str::<SpaceVarsResponse>(text).is_err(),
            "{text}"
        );
    }
}

#[test]
fn the_answer_of_the_workflow_schema_holds_the_schema_as_it_is_written() {
    let answer = WorkflowSchemaResponse {
        schema: workflow_schema(),
    };
    let text = serde_json::to_string(&answer).unwrap();
    assert_eq!(
        text,
        format!(
            "{{\"schema\":{}}}",
            serde_json::to_string(&workflow_schema()).unwrap()
        )
    );
    assert_eq!(
        serde_json::from_str::<WorkflowSchemaResponse>(&text).unwrap(),
        answer
    );
    for text in [r#"{"schema":{}}"#, r#"{"schema":true}"#] {
        assert!(
            serde_json::from_str::<WorkflowSchemaResponse>(text).is_ok(),
            "{text}"
        );
    }
    for text in [
        r#"{"schema":"x"}"#,
        r#"{"schema":[]}"#,
        r#"{"schema":1}"#,
        r#"{"schema":null}"#,
        "{}",
        r#"{"schema":{},"more":1}"#,
    ] {
        assert!(
            serde_json::from_str::<WorkflowSchemaResponse>(text).is_err(),
            "{text}"
        );
    }
}
