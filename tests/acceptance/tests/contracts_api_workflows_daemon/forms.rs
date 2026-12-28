//! Cases 139 to 146: the JSON forms of the views and the answers (specification, J1 to J5).

use std::collections::BTreeSet;
use std::fmt::Debug;

use pero_contracts::api::{
    AcceptedVersion, AccessLevel, ApplyOutcome, CheckFinding, CheckReport, CheckedCommand,
    DaemonReloadResponse, DaemonStatus, PauseChange, ReloadedFile, ScheduleStatus,
    SecretNamesResponse, SpaceStatus, SpaceVarsResponse, StepLoad, WorkflowApplyResponse,
    WorkflowDeleteResponse, WorkflowDetail, WorkflowListResponse, WorkflowSchemaResponse,
    WorkflowSummary,
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::examples::{
    EX13, EX14, EX15_1, EX15_2, EX16_1, EX18_THREE, EX19_2, EX20_1, EX20_2, EX21, EX22_1, EX22_2,
    EX23_1, EX24,
};
use crate::support::{
    compact, ex24_secrets, read, rejected, secret, set, sp, value, value_of, var, without, written,
    written_pretty,
};

/// The texts of case 139, one for each of the nineteen types of the table of J1.
const PAUSE_CHANGE: &str =
    r#"{"at":"2026-12-10T09:30:00.000Z","by":{"kind":"user","name":"carol"}}"#;
const SCHEMA_ANSWER: &str = r#"{"schema":{}}"#;
const FINDING: &str = r#"{"layer":"environment","step":"fetch","message":"m"}"#;
const CHECKED_COMMAND: &str = r#"{"step":"fetch","workdir":"/x"}"#;
const STEP_LOAD: &str = r#"{"limit":8,"running":3,"waiting":2}"#;
const SPACE_STATUS: &str = r#"{"space":"sandbox","level":"member","managed_by":"api","parent":"team","timezone":"Europe/Warsaw","schedules_on":false,"pools":{"browsers":{"limit":2,"running":2,"waiting":1}}}"#;
const RELOADED_FILE: &str = r#"{"space":"team","file":"/f.yaml","workflow":"w","outcome":"rejected","version":2,"findings":[{"layer":"file","message":"m"}]}"#;

/// The text reads as a `T`, and without any one of these members it is rejected. Returns
/// the number of members.
fn requires<T: DeserializeOwned + Debug>(text: &str, required: &[&str]) -> usize {
    let _: T = read(text);
    for member in required {
        rejected::<T>(&without(text, member));
    }
    required.len()
}

#[test]
fn case_139_a_required_member_must_be_there() {
    let mut members = 0;
    members += requires::<AcceptedVersion>(
        EX13[0],
        &["version", "hash", "accepted_at", "accepted_by", "through"],
    );
    members += requires::<PauseChange>(PAUSE_CHANGE, &["at", "by"]);
    members += requires::<ScheduleStatus>(EX14[0], &["paused", "active"]);
    members += requires::<WorkflowSummary>(EX15_1, &["space", "workflow", "accepted", "schedule"]);
    members += requires::<WorkflowDetail>(EX16_1, &["summary", "definition", "yaml"]);
    members += requires::<WorkflowListResponse>(EX18_THREE, &["workflows"]);
    members += requires::<WorkflowSchemaResponse>(SCHEMA_ANSWER, &["schema"]);
    members += requires::<CheckFinding>(FINDING, &["layer", "message"]);
    members += requires::<CheckedCommand>(CHECKED_COMMAND, &["step"]);
    members += requires::<CheckReport>(EX19_2, &["layers", "findings", "commands"]);
    members +=
        requires::<WorkflowApplyResponse>(EX20_1, &["space", "workflow", "outcome", "accepted"]);
    members += requires::<WorkflowDeleteResponse>(EX21, &["space", "workflow", "deleted"]);
    members += requires::<StepLoad>(STEP_LOAD, &["limit", "running", "waiting"]);
    members += requires::<SpaceStatus>(
        SPACE_STATUS,
        &[
            "space",
            "level",
            "managed_by",
            "timezone",
            "schedules_on",
            "pools",
        ],
    );
    members += requires::<DaemonStatus>(EX22_1, &["version", "steps", "spaces"]);
    members += requires::<ReloadedFile>(RELOADED_FILE, &["space", "file", "outcome", "findings"]);
    members += requires::<DaemonReloadResponse>(EX23_1, &["files"]);
    members += requires::<SecretNamesResponse>(EX24[0], &["space", "secrets"]);
    members += requires::<SpaceVarsResponse>(EX24[2], &["space", "vars"]);
    assert_eq!(members, 52);

    // A required member of an inner type must be there too.
    rejected::<WorkflowSummary>(&without(EX15_1, "accepted.hash"));
    rejected::<WorkflowSummary>(&without(EX15_1, "schedule.changed.at"));
    rejected::<DaemonStatus>(&without(EX22_1, "steps.waiting"));
    rejected::<DaemonStatus>(&without(EX22_1, "spaces[1].pools.db.limit"));
    rejected::<DaemonReloadResponse>(&without(EX23_1, "files[1].findings[0].message"));
}

/// The text has the optional member `name`. With `null` for it and without it, the text
/// reads as one value, which is not the value of the text itself and is written without the
/// member and with every other one.
fn may_be_absent<T: DeserializeOwned + Serialize + PartialEq + Debug>(text: &str, name: &str) {
    let full: T = read(text);
    let as_null: T = read(&set(text, name, Value::Null));
    let absent_text = without(text, name);
    let absent: T = read(&absent_text);

    assert_eq!(as_null, absent, "{name}");
    assert_ne!(full, absent, "{name}");

    let back = value_of(&absent);
    assert!(back.get(name).is_none(), "{name} is written: {back}");
    assert_eq!(back, value(&absent_text), "{name}");
}

#[test]
fn case_140_an_optional_member_may_be_null_or_absent_and_is_not_written() {
    may_be_absent::<AcceptedVersion>(EX13[0], "source_root");
    may_be_absent::<AcceptedVersion>(EX13[0], "source_file");
    may_be_absent::<ScheduleStatus>(EX14[0], "definition");
    may_be_absent::<ScheduleStatus>(EX14[0], "changed");
    may_be_absent::<WorkflowSummary>(EX15_1, "description");
    may_be_absent::<CheckFinding>(FINDING, "step");
    may_be_absent::<CheckedCommand>(CHECKED_COMMAND, "workdir");
    may_be_absent::<WorkflowApplyResponse>(EX20_1, "previous");
    may_be_absent::<SpaceStatus>(SPACE_STATUS, "parent");
    may_be_absent::<ReloadedFile>(RELOADED_FILE, "workflow");
    may_be_absent::<ReloadedFile>(RELOADED_FILE, "version");

    // The written text, member for member.
    assert_eq!(
        written(&read::<AcceptedVersion>(&without(EX13[0], "source_root"))),
        EX13[3]
    );
    assert_eq!(
        written(&read::<CheckedCommand>(
            r#"{"step":"fetch","workdir":null}"#
        )),
        r#"{"step":"fetch"}"#
    );
    assert_eq!(
        written(&read::<ReloadedFile>(&set(
            RELOADED_FILE,
            "workflow",
            Value::Null
        ))),
        r#"{"space":"team","file":"/f.yaml","outcome":"rejected","version":2,"findings":[{"layer":"file","message":"m"}]}"#
    );
    assert_eq!(
        written(&read::<ReloadedFile>(&set(
            RELOADED_FILE,
            "version",
            Value::Null
        ))),
        r#"{"space":"team","file":"/f.yaml","workflow":"w","outcome":"rejected","findings":[{"layer":"file","message":"m"}]}"#
    );

    let status: ScheduleStatus =
        read(r#"{"definition":null,"paused":true,"changed":null,"active":false}"#);
    assert_eq!(status.definition, None);
    assert_eq!(status.changed, None);
    assert_eq!(written(&status), r#"{"paused":true,"active":false}"#);
}

#[test]
fn case_141_an_unknown_member_is_rejected() {
    // The two members that a state document has and its view has not.
    rejected::<AcceptedVersion>(&set(EX13[0], "space", json!("team")));
    rejected::<AcceptedVersion>(&set(EX13[0], "format", json!(1)));

    rejected::<PauseChange>(&set(PAUSE_CHANGE, "paused", json!(true)));
    rejected::<ScheduleStatus>(&set(EX14[0], "enabled", json!(true)));
    rejected::<WorkflowSummary>(&set(EX15_1, "version", json!(7)));
    rejected::<WorkflowDetail>(&set(EX16_1, "params", json!({})));
    rejected::<WorkflowListResponse>(&set(EX18_THREE, "next", Value::Null));
    rejected::<WorkflowSchemaResponse>(&set(SCHEMA_ANSWER, "format", json!(1)));
    rejected::<CheckFinding>(&set(FINDING, "line", json!(4)));
    rejected::<CheckedCommand>(&set(CHECKED_COMMAND, "program", json!("/usr/bin/uv")));
    rejected::<CheckReport>(&set(EX19_2, "passed", json!(false)));
    rejected::<WorkflowApplyResponse>(&set(EX20_1, "version", json!(3)));
    rejected::<WorkflowDeleteResponse>(&set(EX21, "previous", Value::Null));
    rejected::<StepLoad>(&set(STEP_LOAD, "queued", json!(0)));
    rejected::<SpaceStatus>(&set(SPACE_STATUS, "token", json!("x")));
    rejected::<DaemonStatus>(&set(EX22_1, "pools", json!([])));
    rejected::<ReloadedFile>(&set(RELOADED_FILE, "hash", json!("x")));
    rejected::<DaemonReloadResponse>(&set(EX23_1, "next", Value::Null));
    rejected::<SecretNamesResponse>(&set(EX24[0], "values", json!({})));
    rejected::<SpaceVarsResponse>(&set(EX24[2], "secrets", json!([])));

    // Also inside an answer.
    rejected::<WorkflowSummary>(&set(EX15_1, "accepted.space", json!("team")));
    rejected::<DaemonStatus>(&set(EX22_1, "steps.queued", json!(0)));
    rejected::<DaemonStatus>(&set(EX22_1, "spaces[0].token", json!("x")));
}

#[test]
fn case_142_a_value_that_its_type_refuses_is_rejected() {
    rejected::<AcceptedVersion>(&set(EX13[0], "through", json!("api")));
    rejected::<AcceptedVersion>(&set(EX13[0], "version", json!(-1)));
    rejected::<AcceptedVersion>(&set(EX13[0], "version", json!(4_294_967_296_u64)));

    rejected::<ScheduleStatus>(&set(EX14[0], "paused", json!("yes")));
    rejected::<ScheduleStatus>(&set(
        EX14[0],
        "changed",
        json!({"at": "2026-12-10T09:30:00.000Z"}),
    ));
    rejected::<ScheduleStatus>(&set(EX14[0], "definition", json!({"timezone": "UTC"})));
    rejected::<ScheduleStatus>(&set(
        EX14[0],
        "definition",
        json!({"cron": "* * * * *", "catchup": true}),
    ));

    rejected::<WorkflowApplyResponse>(&set(EX20_1, "outcome", json!("updated")));
    rejected::<ReloadedFile>(&set(RELOADED_FILE, "outcome", json!("unchanged")));

    rejected::<SpaceStatus>(&set(SPACE_STATUS, "managed_by", json!("git")));
    rejected::<SpaceStatus>(&set(SPACE_STATUS, "level", json!("runner")));
    rejected::<SpaceStatus>(&set(
        SPACE_STATUS,
        "pools",
        json!({"Browsers": {"limit": 2, "running": 2, "waiting": 1}}),
    ));

    rejected::<CheckFinding>(&set(FINDING, "layer", json!("syntax")));
    rejected::<CheckFinding>(&set(FINDING, "step", json!("fetch.0")));

    rejected::<StepLoad>(&set(STEP_LOAD, "limit", json!(-1)));

    rejected::<SecretNamesResponse>(&set(EX24[0], "secrets", json!(["portal_token"])));
    rejected::<SecretNamesResponse>(&set(EX24[0], "secrets", json!({"PORTAL_TOKEN": "x"})));

    rejected::<SpaceVarsResponse>(&set(EX24[2], "vars", json!({"bucket": "x"})));
    rejected::<SpaceVarsResponse>(&set(EX24[2], "vars", json!({"BUCKET": 1})));
    rejected::<SpaceVarsResponse>(&set(EX24[2], "vars", json!({"BUCKET": null})));

    rejected::<WorkflowDetail>(&set(EX16_1, "yaml", Value::Null));

    // The number 0 is read for every whole number, and a variable may be the empty text.
    let zero: AcceptedVersion = read(&set(EX13[0], "version", json!(0)));
    assert_eq!(zero.version, 0);
    let idle: StepLoad = read(r#"{"limit":0,"running":0,"waiting":0}"#);
    assert_eq!(
        idle,
        StepLoad {
            limit: 0,
            running: 0,
            waiting: 0,
        }
    );
    let empty: SpaceVarsResponse = read(&set(EX24[2], "vars", json!({"BUCKET": ""})));
    assert_eq!(empty.vars.len(), 1);
    assert_eq!(empty.vars.get(&var("BUCKET")).map(String::as_str), Some(""));
}

/// The text reads as a `T`; without the list, the set or the map `name`, and with `null`
/// for it, it is rejected.
fn must_be_written<T: DeserializeOwned + Debug>(text: &str, name: &str) {
    let _: T = read(text);
    rejected::<T>(&without(text, name));
    rejected::<T>(&set(text, name, Value::Null));
}

#[test]
fn case_143_a_list_a_set_or_a_map_of_an_answer_is_never_missing_or_null() {
    rejected::<WorkflowListResponse>("{}");
    rejected::<WorkflowListResponse>(r#"{"workflows":null}"#);

    must_be_written::<CheckReport>(EX19_2, "layers");
    must_be_written::<CheckReport>(EX19_2, "findings");
    must_be_written::<CheckReport>(EX19_2, "commands");
    must_be_written::<DaemonStatus>(EX22_2, "spaces");
    must_be_written::<SpaceStatus>(SPACE_STATUS, "pools");
    must_be_written::<ReloadedFile>(RELOADED_FILE, "findings");

    rejected::<DaemonReloadResponse>("{}");
    rejected::<DaemonReloadResponse>(r#"{"files":null}"#);
    rejected::<SecretNamesResponse>(r#"{"space":"team"}"#);
    rejected::<SecretNamesResponse>(r#"{"space":"team","secrets":null}"#);
    rejected::<SpaceVarsResponse>(r#"{"space":"team"}"#);
    rejected::<SpaceVarsResponse>(r#"{"space":"team","vars":null}"#);

    // An empty one is read, and written as it was read.
    let texts = [
        r#"{"layers":[],"findings":[],"commands":[]}"#,
        r#"{"space":"team","file":"/f.yaml","outcome":"accepted","version":1,"findings":[]}"#,
        r#"{"space":"team","level":"reader","managed_by":"folder","timezone":"UTC","schedules_on":true,"pools":{}}"#,
    ];
    assert_eq!(written(&read::<CheckReport>(texts[0])), texts[0]);
    assert_eq!(written(&read::<ReloadedFile>(texts[1])), texts[1]);
    assert_eq!(written(&read::<SpaceStatus>(texts[2])), texts[2]);
    assert_eq!(
        written(&read::<WorkflowListResponse>(r#"{"workflows":[]}"#)),
        r#"{"workflows":[]}"#
    );
    assert_eq!(written(&read::<DaemonStatus>(EX22_2)), EX22_2);
    assert_eq!(
        written(&read::<DaemonReloadResponse>(r#"{"files":[]}"#)),
        r#"{"files":[]}"#
    );
    assert_eq!(written(&read::<SecretNamesResponse>(EX24[1])), EX24[1]);
    assert_eq!(written(&read::<SpaceVarsResponse>(EX24[3])), EX24[3]);
}

#[test]
fn case_144_a_workflow_keeps_its_own_forms_inside_an_answer() {
    let _: WorkflowDetail = read(EX16_1);

    // `steps` is required in a workflow file, and a member of a later wave is refused.
    rejected::<WorkflowDetail>(&without(EX16_1, "definition.steps"));
    rejected::<WorkflowDetail>(&set(EX16_1, "definition.when", json!({})));

    // `choices` of a parameter is left out when it is empty.
    let with_empty_choices = set(EX16_1, "definition.params.full_refresh.choices", json!([]));
    let detail: WorkflowDetail = read(&with_empty_choices);
    assert_eq!(detail, read::<WorkflowDetail>(EX16_1));
    assert_eq!(written_pretty(&detail), EX16_1);
}

#[test]
fn case_145_reading_orders_nothing_and_derives_nothing() {
    // `team` before `sandbox`: not the order of `WorkflowListResponse::new`.
    let text = format!(r#"{{"workflows":[{},{}]}}"#, compact(EX15_1), EX15_2);
    let list: WorkflowListResponse = read(&text);
    let spaces: Vec<&str> = list
        .workflows
        .iter()
        .map(|summary| summary.space.as_str())
        .collect();
    assert_eq!(spaces, ["team", "sandbox"]);
    assert_eq!(written(&list), text);

    // `replaced` without `previous`: not an outcome of `WorkflowApplyResponse::new`.
    let text = set(EX20_2, "outcome", json!("replaced"));
    let answer: WorkflowApplyResponse = read(&text);
    assert_eq!(answer.outcome, ApplyOutcome::Replaced);
    assert_eq!(answer.previous, None);
    assert_eq!(value_of(&answer), value(&text));
}

#[test]
fn case_146_a_set_and_a_map_are_written_in_the_order_of_the_names() {
    let mut names = BTreeSet::new();
    names.insert(secret("S3_KEY"));
    names.insert(secret("A"));
    names.insert(secret("PORTAL_TOKEN"));
    let answer = SecretNamesResponse {
        space: sp("team"),
        secrets: names,
    };
    assert_eq!(
        written(&answer),
        r#"{"space":"team","secrets":["A","PORTAL_TOKEN","S3_KEY"]}"#
    );

    // Reading takes any order.
    let unordered: SecretNamesResponse =
        read(r#"{"space":"team","secrets":["S3_KEY","PORTAL_TOKEN"]}"#);
    assert_eq!(unordered, ex24_secrets());
    assert_eq!(unordered, read::<SecretNamesResponse>(EX24[0]));

    // A name that the text lists twice is read once.
    let twice: SecretNamesResponse = read(r#"{"space":"team","secrets":["A","A","S3_KEY"]}"#);
    assert_eq!(twice.secrets.len(), 2);
    assert_eq!(
        written(&twice),
        r#"{"space":"team","secrets":["A","S3_KEY"]}"#
    );

    let vars: SpaceVarsResponse = read(r#"{"space":"team","vars":{"Z":"1","A":"2","M_1":""}}"#);
    assert_eq!(vars.vars.len(), 3);
    assert_eq!(
        written(&vars),
        r#"{"space":"team","vars":{"A":"2","M_1":"","Z":"1"}}"#
    );

    let status: SpaceStatus = read(
        r#"{"space":"team","level":"administrator","managed_by":"folder","timezone":"UTC","schedules_on":true,"pools":{"db":{"limit":4,"running":0,"waiting":0},"browsers":{"limit":0,"running":0,"waiting":0}}}"#,
    );
    assert_eq!(status.level, AccessLevel::Administrator);
    assert_eq!(status.parent, None);
    assert_eq!(
        written(&status),
        r#"{"space":"team","level":"administrator","managed_by":"folder","timezone":"UTC","schedules_on":true,"pools":{"browsers":{"limit":0,"running":0,"waiting":0},"db":{"limit":4,"running":0,"waiting":0}}}"#
    );
}
