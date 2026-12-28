//! Unit tests of the API contracts. The acceptance tests in
//! `tests/acceptance/tests/contracts_api/` cover the statements of the specification; these
//! cover what only a build of this crate alone shows, and the private parts.

use std::num::NonZeroU32;

use schemars::schema_for;
use serde_json::json;

use super::*;
use crate::state::{RunContext, RunState, StepKey, StepState, StepStatus};
use crate::step_log::{LogEntry, LogGap, LogLine, LogStream};
use crate::workflow::Workflow;

const START: &str = r#"{"space":"team","workflow":"w"}"#;

fn line(text: &str) -> LogEntry {
    LogEntry::Line(LogLine {
        at: "2026-12-10T03:00:03.120Z".parse().unwrap(),
        stream: LogStream::Out,
        continued: false,
        text: text.to_string(),
    })
}

fn gap(bytes: u64, lines: u64) -> LogEntry {
    LogEntry::Gap(LogGap {
        at: "2026-12-10T03:00:03.120Z".parse().unwrap(),
        bytes,
        lines,
    })
}

fn bad_request<C: Command + std::fmt::Debug>(body: &str) -> String {
    let error = decode_request::<C>(body.as_bytes()).unwrap_err();
    assert_eq!(error.code, ErrorCode::BadRequest, "{body}");
    error.message
}

/// Test case 88 (statement X3): in the build of this crate alone, a number with a fraction
/// reads back as the value that was written. Without the feature `float_roundtrip` of
/// `serde_json` the text written holds `902233.914176318` and `0.102`.
#[test]
fn case_88_a_float_reads_back_as_written() {
    let body = r#"{"space":"team","workflow":"w","params":{"a":902233.9141763181,"b":0.10200000000000001}}"#;
    let request = decode_request::<RunStartRequest>(body.as_bytes()).unwrap();
    assert_eq!(serde_json::to_string(&request).unwrap(), body);
}

#[test]
fn the_codes_and_the_levels_have_their_texts() {
    for code in ErrorCode::ALL {
        let json = serde_json::to_string(&code).unwrap();
        assert_eq!(json, format!("\"{}\"", code.as_str()));
        assert_eq!(code.to_string(), code.as_str());
        assert_eq!(serde_json::from_str::<ErrorCode>(&json).unwrap(), code);
    }
    for level in [
        AccessLevel::Reader,
        AccessLevel::Member,
        AccessLevel::Administrator,
    ] {
        let json = serde_json::to_string(&level).unwrap();
        assert_eq!(json, format!("\"{}\"", level.as_str()));
        assert_eq!(level.to_string(), level.as_str());
        assert_eq!(serde_json::from_str::<AccessLevel>(&json).unwrap(), level);
    }
    assert!(AccessLevel::Reader < AccessLevel::Member);
    assert!(AccessLevel::Member < AccessLevel::Administrator);
    assert_eq!(ErrorCode::UnknownCommand.status(), 404);
    assert_eq!(ErrorCode::Invalid.status(), 422);
}

#[test]
fn a_message_is_cut_at_a_character() {
    let error = ApiError::new(ErrorCode::Internal, "é".repeat(600));
    assert_eq!(error.message, "é".repeat(MAX_MESSAGE_CHARS));
    let short = ApiError::new(ErrorCode::Internal, "é".repeat(MAX_MESSAGE_CHARS));
    assert_eq!(short.message.chars().count(), MAX_MESSAGE_CHARS);
    assert_eq!(ApiError::new(ErrorCode::Conflict, "").message, "");
    assert_eq!(error.to_string(), error.message);
}

#[test]
fn route_finds_every_command_and_names_what_it_refuses() {
    for info in COMMANDS {
        let found = route(API_METHOD, &command_path(info.name)).unwrap();
        assert_eq!(found.name, info.name);
        assert_eq!(command(info.name).unwrap().name, info.name);
    }
    let unknown = route("GET", "/v1/nope").unwrap_err();
    assert_eq!(unknown.code, ErrorCode::UnknownCommand);
    assert_eq!(unknown.message, "no command has the path \"/v1/nope\"");

    let long = route("POST", &format!("/v1/{}", "\u{10ffff}".repeat(200))).unwrap_err();
    assert_eq!(long.message.chars().count(), MAX_MESSAGE_CHARS);

    let method = route("GET", "/v1/run_show").unwrap_err();
    assert_eq!(method.code, ErrorCode::MethodNotAllowed);
    assert_eq!(
        method.message,
        "the command run_show is called with POST, not with \"GET\""
    );
    let method = route(&"\u{10ffff}".repeat(40), "/v1/run_show").unwrap_err();
    assert_eq!(method.message.chars().count(), 213);
}

#[test]
fn the_table_holds_the_seven_run_commands_in_order() {
    let names: Vec<&str> = COMMANDS.iter().take(7).map(|info| info.name).collect();
    assert_eq!(
        names,
        [
            "run_start",
            "run_rerun",
            "run_resume",
            "run_cancel",
            "run_list",
            "run_show",
            "run_log"
        ]
    );
    const INFO: CommandInfo = CommandInfo::of::<RunShowRequest>();
    let info = INFO;
    assert_eq!(info.name, "run_show");
    assert_eq!(info.read_only, RunShowRequest::READ_ONLY);
    assert_eq!(INFO.level, AccessLevel::Reader);
    assert_eq!(
        serde_json::to_value((INFO.request_schema)()).unwrap(),
        serde_json::to_value(schema_for!(RunShowRequest)).unwrap()
    );
    assert_eq!(
        serde_json::to_value((INFO.response_schema)()).unwrap(),
        serde_json::to_value(schema_for!(RunDetail)).unwrap()
    );
}

#[test]
fn decode_request_checks_the_length_then_the_object_then_the_rules() {
    let too_large = vec![b' '; MAX_REQUEST_BYTES + 1];
    let error = decode_request::<RunListRequest>(&too_large).unwrap_err();
    assert_eq!(error.code, ErrorCode::TooLarge);
    assert_eq!(
        error.message,
        "the request of run_list has 1048577 bytes, more than the 1048576 that a request may have"
    );

    let mut largest = vec![b' '; MAX_REQUEST_BYTES - 2];
    largest.extend_from_slice(b"{}");
    assert_eq!(
        decode_request::<RunListRequest>(&largest).unwrap(),
        RunListRequest::default()
    );
    assert_eq!(
        decode_request::<RunListRequest>(b"").unwrap(),
        RunListRequest::default()
    );

    for body in ["[]", "null", " ", "\u{feff}{}", "5"] {
        assert_eq!(
            bad_request::<RunListRequest>(body),
            "the request of run_list is not valid: expected a JSON object",
            "{body:?}"
        );
    }
    assert!(bad_request::<RunStartRequest>("").contains("space"));
    assert_eq!(
        bad_request::<RunListRequest>(r#"{"workflow":"w"}"#),
        "the request of run_list is not valid: the member workflow needs the member space"
    );
    let long = format!(r#"{{"limit":"{}"}}"#, "a".repeat(10_000));
    assert_eq!(
        bad_request::<RunListRequest>(&long).chars().count(),
        MAX_MESSAGE_CHARS
    );
}

#[test]
fn params_refuses_a_name_twice_and_null() {
    let twice = r#"{"space":"team","workflow":"w","params":{"a":1,"a":2}}"#;
    assert!(bad_request::<RunStartRequest>(twice).contains("the parameter a occurs twice"));
    bad_request::<RunStartRequest>(r#"{"space":"team","workflow":"w","params":null}"#);
    bad_request::<RunStartRequest>(r#"{"space":"team","workflow":"w","params":{"A":1}}"#);

    let empty: RunStartRequest =
        serde_json::from_str(r#"{"space":"team","workflow":"w","params":{}}"#).unwrap();
    assert!(empty.params.is_empty());
    assert_eq!(serde_json::to_string(&empty).unwrap(), START);
}

#[test]
fn answers_are_written_and_read_back() {
    let error = ApiError::new(
        ErrorCode::NotFound,
        "no space team is visible to the caller",
    );
    let (status, body) = encode_response::<RunListRequest>(&Err(error.clone()));
    assert_eq!(status, 404);
    assert_eq!(
        String::from_utf8(body.clone()).unwrap(),
        r#"{"error":{"code":"not_found","message":"no space team is visible to the caller"}}"#
    );
    match decode_response::<RunListRequest>(status, &body) {
        Err(ResponseError::Api(read)) => assert_eq!(read, error),
        other => panic!("{other:?}"),
    }

    let answer = RunListResponse {
        runs: Vec::new(),
        next: None,
    };
    let (status, body) = encode_response::<RunListRequest>(&Ok(answer.clone()));
    assert_eq!(
        (status, body.as_slice()),
        (STATUS_OK, &b"{\"runs\":[]}"[..])
    );
    assert_eq!(
        decode_response::<RunListRequest>(status, &body).unwrap(),
        answer
    );

    // The body decides, not the status; and a body that does not read is malformed.
    match decode_response::<RunListRequest>(200, br#"{"error":{"code":"conflict","message":"x"}}"#)
    {
        Err(ResponseError::Malformed {
            command, status, ..
        }) => assert_eq!((command, status), ("run_list", 200)),
        other => panic!("{other:?}"),
    }
    let malformed = decode_response::<RunListRequest>(503, b"").unwrap_err();
    assert!(
        malformed
            .to_string()
            .starts_with("the answer of run_list with the status 503 is not valid: ")
    );
}

#[test]
fn the_views_follow_the_workflow_and_then_the_keys() {
    let state: RunState = serde_json::from_value(json!({
        "format": 1, "run_id": "2026-12-10T03-00-02Z_k7f2", "space": "team", "workflow": "w",
        "status": "running", "started_at": "2026-12-10T03:00:02.417Z",
        "requests": [{"kind": "resume", "by": {"kind": "daemon"}, "at": "2026-12-10T03:06:10.000Z"}]
    }))
    .unwrap();
    let context: RunContext = serde_json::from_value(json!({
        "format": 1, "run_id": "2026-12-10T03-00-02Z_k7f2", "space": "team", "workflow": "w",
        "workflow_version": 7,
        "workflow_hash": "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
        "trigger": {"kind": "manual"}, "started_by": {"kind": "daemon"},
        "started_at": "2026-12-10T03:00:02.417Z",
        "interval": {"start": "2026-12-09T03:00:00.000Z", "end": "2026-12-10T03:00:00.000Z"},
        "run_attempt": 1, "params": {}, "overridden": [], "vars": {}
    }))
    .unwrap();
    let workflow: Workflow = serde_json::from_value(json!({
        "format": 1, "name": "w",
        "steps": [{"id": "b", "run": "true"}, {"id": "a", "needs": ["b"], "run": "true"}]
    }))
    .unwrap();
    let step = |key: &str, status: &str| -> StepState {
        serde_json::from_value(json!({
            "format": 1, "run_id": "2026-12-10T03-00-02Z_k7f2", "step": key, "status": status,
            "attempts": []
        }))
        .unwrap()
    };

    // A resume request alone is not a cancel request.
    assert!(!RunSummary::new(&state, &context).cancel_requested);

    let detail = RunDetail::new(
        &state,
        &context,
        &workflow,
        vec![
            step("always.0", "success"),
            step("zz", "success"),
            step("a", "failed"),
            step("a", "success"),
        ],
    );
    let keys: Vec<String> = detail
        .steps
        .iter()
        .map(|view| view.step.to_string())
        .collect();
    assert_eq!(keys, ["b", "a", "zz", "always.0"]);
    assert_eq!(detail.steps[0].status, StepStatus::Waiting);
    // Of two states with the same key the later one is used.
    assert_eq!(detail.steps[1].status, StepStatus::Success);
    assert_eq!(detail.steps[1].needs.len(), 1);
    assert_eq!(detail.steps[1].step, "a".parse::<StepKey>().unwrap());
    assert_eq!(
        detail.run.run_ref().list_order(&detail.run.run_ref()),
        std::cmp::Ordering::Equal
    );
}

#[test]
fn an_entry_is_counted_as_the_log_file_holds_it() {
    for entry in [
        line(""),
        line("ERROR portal answered 503"),
        gap(1_048_576, 9_000),
    ] {
        let mut encoded = Vec::new();
        entry.encode(&mut encoded).unwrap();
        assert_eq!(log_entry_bytes(&entry), encoded.len() as u64);
    }
    // The formula holds for entries that `encode` refuses.
    assert_eq!(log_entry_bytes(&line(&"a".repeat(20_000))), 20_030);
    assert_eq!(log_entry_bytes(&gap(0, 0)), 45);
    assert_eq!(log_entry_bytes(&gap(u64::MAX, u64::MAX)), 83);
}

#[test]
fn a_budget_takes_the_first_entry_and_stays_closed_after_a_refusal() {
    let budget = LogBudget::new(None, None);
    assert_eq!(
        (
            budget.limit(),
            budget.max_bytes(),
            budget.entries(),
            budget.bytes()
        ),
        (DEFAULT_LOG_LIMIT, DEFAULT_LOG_BYTES, 0, 0)
    );
    let largest = LogBudget::new(NonZeroU32::new(u32::MAX), NonZeroU32::new(u32::MAX));
    assert_eq!(
        (largest.limit(), largest.max_bytes()),
        (MAX_LOG_LIMIT, MAX_LOG_BYTES)
    );

    let mut budget = LogBudget::new(None, NonZeroU32::new(60));
    assert!(budget.take(&line(&"a".repeat(100))));
    assert_eq!((budget.entries(), budget.bytes()), (1, 130));
    assert!(!budget.take(&line("")));
    assert!(!budget.take(&line("")));
    assert_eq!((budget.entries(), budget.bytes()), (1, 130));

    let mut budget = LogBudget::new(NonZeroU32::new(2), NonZeroU32::new(60));
    assert!(budget.take(&line("")));
    assert!(budget.take(&line("")));
    assert_eq!(budget.bytes(), 60);
    assert!(!budget.take(&line("")));

    let mut budget = LogBudget::new(None, NonZeroU32::new(60));
    assert!(budget.take(&line("")));
    assert!(!budget.take(&line("a")));
    // An entry that would fit is refused after a refusal.
    assert!(!budget.take(&line("")));
}

#[test]
fn the_schemas_carry_the_three_keywords_that_are_not_derived() {
    let list = serde_json::to_value(schema_for!(RunListRequest)).unwrap();
    let log = serde_json::to_value(schema_for!(RunLogRequest)).unwrap();
    assert_eq!(list["dependentRequired"], json!({"workflow": ["space"]}));
    assert_eq!(log["dependentRequired"], json!({"after": ["attempt"]}));
    assert_eq!(list["properties"]["limit"]["minimum"], json!(1));
    assert_eq!(list["properties"]["limit"]["maximum"], json!(u32::MAX));
    assert_eq!(log["properties"]["attempt"]["minimum"], json!(0));
    assert_eq!(log["properties"]["attempt"]["maximum"], json!(u32::MAX));
    assert_eq!(log["properties"]["max_bytes"]["maximum"], json!(u32::MAX));
    assert_eq!(log["properties"]["search"]["minLength"], json!(1));
}
