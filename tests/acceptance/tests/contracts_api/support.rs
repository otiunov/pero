//! Helpers shared by the test modules of this task: the conventions of `test-cases.md`, the
//! inputs and the examples of section 8 of the specification, the commands that the tests
//! define, and the changes of an example text.

use std::any::type_name;
use std::collections::BTreeMap;
use std::fmt::Debug;
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use jsonschema::Validator;
use pero_contracts::api::{
    AccessLevel, ApiError, Caller, Command, ErrorCode, Handle, LogItem, RunCancelRequest,
    RunDetail, RunListRequest, RunListResponse, RunLogRequest, RunLogResponse, RunRef,
    RunRerunRequest, RunResponse, RunResumeRequest, RunShowRequest, RunStartRequest, RunSummary,
    decode_request, encode_response,
};
use pero_contracts::state::{RunContext, RunState, StepKey, StepState};
use pero_contracts::step_log::{LogEntry, LogGap, LogLine, LogPosition, LogStream};
use pero_contracts::workflow::{ParamName, ParamValue, Workflow};
use pero_contracts::{RunId, SpaceName, StepId, Timestamp, WorkflowName};
use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde::ser::SerializeStruct;
use serde::{Deserialize, Serialize, Serializer};
use serde_json::{Map, Number, Value};

// ---------------------------------------------------------------------------------------
// The conventions of the test cases
// ---------------------------------------------------------------------------------------

/// `ts("…")` of the test cases: the timestamp that the text names.
pub fn ts(text: &str) -> Timestamp {
    match text.parse::<Timestamp>() {
        Ok(timestamp) => timestamp,
        Err(error) => panic!("{text:?} is not a timestamp: {error}"),
    }
}

/// `rid("…")` of the test cases: the run id that the text names.
pub fn rid(text: &str) -> RunId {
    match text.parse::<RunId>() {
        Ok(run_id) => run_id,
        Err(error) => panic!("{text:?} is not a run id: {error}"),
    }
}

/// `pos(n)` of the test cases.
pub fn pos(bytes: u64) -> LogPosition {
    LogPosition::new(bytes)
}

/// The space with this name.
pub fn space(name: &str) -> SpaceName {
    match SpaceName::new(name) {
        Ok(space) => space,
        Err(error) => panic!("{name:?} is not a space name: {error}"),
    }
}

/// The workflow name with this text.
pub fn workflow(name: &str) -> WorkflowName {
    match WorkflowName::new(name) {
        Ok(workflow) => workflow,
        Err(error) => panic!("{name:?} is not a workflow name: {error}"),
    }
}

/// The step id with this text.
pub fn step_id(text: &str) -> StepId {
    match StepId::new(text) {
        Ok(step) => step,
        Err(error) => panic!("{text:?} is not a step id: {error}"),
    }
}

/// The step key with this text.
pub fn step_key(text: &str) -> StepKey {
    match text.parse::<StepKey>() {
        Ok(key) => key,
        Err(error) => panic!("{text:?} is not a step key: {error}"),
    }
}

/// The parameter name with this text.
pub fn param(name: &str) -> ParamName {
    match ParamName::new(name) {
        Ok(param) => param,
        Err(error) => panic!("{name:?} is not a parameter name: {error}"),
    }
}

/// “`T`” of the test cases.
pub fn t() -> Timestamp {
    ts("2026-12-10T03:00:03.120Z")
}

/// A line of output at `T` with these members.
pub fn log_line(stream: LogStream, continued: bool, text: &str) -> LogEntry {
    LogEntry::Line(LogLine {
        at: t(),
        stream,
        continued,
        text: text.to_string(),
    })
}

/// `line(text)` of the test cases: a whole line of standard output at `T`.
pub fn line(text: &str) -> LogEntry {
    log_line(LogStream::Out, false, text)
}

/// `gap(bytes, lines)` of the test cases: a note at `T`.
pub fn gap(bytes: u64, lines: u64) -> LogEntry {
    LogEntry::Gap(LogGap {
        at: t(),
        bytes,
        lines,
    })
}

/// `decode::<C>(text)` of the test cases.
pub fn decode<C: Command>(text: &str) -> Result<C, ApiError> {
    decode_request::<C>(text.as_bytes())
}

/// “The request prefix” of the command with this name (specification, section 6).
pub fn prefix(name: &str) -> String {
    format!("the request of {name} is not valid: ")
}

/// The status of a code, by the table of section 5.3 of the specification.
pub fn status_of(code: ErrorCode) -> u16 {
    match code {
        ErrorCode::BadRequest => 400,
        ErrorCode::Unauthenticated => 401,
        ErrorCode::Forbidden => 403,
        ErrorCode::NotFound | ErrorCode::UnknownCommand => 404,
        ErrorCode::MethodNotAllowed => 405,
        ErrorCode::Conflict => 409,
        ErrorCode::TooLarge => 413,
        ErrorCode::Invalid => 422,
        ErrorCode::Internal => 500,
        ErrorCode::Unavailable => 503,
    }
}

/// “Fails with `code`” of the test cases: the result is an error with that code and with the
/// status of that code. Returns the error.
pub fn fails_with<T: Debug>(result: Result<T, ApiError>, code: ErrorCode) -> ApiError {
    match result {
        Err(error) => {
            assert_eq!(error.code, code, "{error:?}");
            assert_eq!(error.status(), status_of(code), "{error:?}");
            error
        }
        Ok(value) => panic!("expected an error with the code {code:?}, got {value:?}"),
    }
}

/// `decode_request::<C>` of the body fails with `BadRequest`. Returns the message.
pub fn bad_request<C: Command + Debug>(body: impl AsRef<[u8]>) -> String {
    let body = body.as_ref();
    let error = fails_with(decode_request::<C>(body), ErrorCode::BadRequest);
    assert_eq!(error.status(), 400);
    error.message
}

/// `decode_request::<C>` of the body gives a request. Returns it.
pub fn accepted<C: Command + Debug>(body: impl AsRef<[u8]>) -> C {
    let body = body.as_ref();
    match decode_request::<C>(body) {
        Ok(request) => request,
        Err(error) => panic!(
            "the request of {} was not read: {error:?}\nbody: {}",
            C::NAME,
            shown(body)
        ),
    }
}

/// The start of an input, for the message of a failed assertion.
fn shown(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    if text.chars().count() <= 400 {
        return text.into_owned();
    }
    let start: String = text.chars().take(400).collect();
    format!("{start}… ({} bytes)", bytes.len())
}

/// `block_on(future)` of the test cases: polls the future once and returns its value. The
/// test fails when the future is not ready.
pub fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    match future.as_mut().poll(&mut context) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("the future is not ready after one poll"),
    }
}

/// `serve` of the test cases: the function of section 5.6 of the specification.
pub async fn serve<B: Handle<C>, C: Command>(
    backend: &B,
    caller: &Caller,
    body: &[u8],
) -> (u16, Vec<u8>) {
    let result = match decode_request::<C>(body) {
        Ok(request) => backend.handle(caller, request).await,
        Err(error) => Err(error),
    };
    encode_response::<C>(&result)
}

// ---------------------------------------------------------------------------------------
// Reading and writing
// ---------------------------------------------------------------------------------------

/// The value that `serde_json::from_str` reads from the text.
pub fn read<T: DeserializeOwned>(json: &str) -> T {
    match serde_json::from_str::<T>(json) {
        Ok(value) => value,
        Err(error) => panic!("{json} was not read as {}: {error}", type_name::<T>()),
    }
}

/// Reading the text as a `T` with `serde_json::from_str` gives an error.
pub fn rejected<T: DeserializeOwned + Debug>(json: &str) {
    if let Ok(value) = serde_json::from_str::<T>(json) {
        panic!(
            "{json} was read as {value:?}, expected an error for {}",
            type_name::<T>()
        );
    }
}

/// The text that `serde_json::to_string` writes.
pub fn written<T: Serialize>(value: &T) -> String {
    match serde_json::to_string(value) {
        Ok(text) => text,
        Err(error) => panic!("a {} was not written: {error}", type_name::<T>()),
    }
}

/// The text that `serde_json::to_string_pretty` writes.
pub fn written_pretty<T: Serialize>(value: &T) -> String {
    match serde_json::to_string_pretty(value) {
        Ok(text) => text,
        Err(error) => panic!("a {} was not written: {error}", type_name::<T>()),
    }
}

/// The text as a `serde_json::Value`.
pub fn value(json: &str) -> Value {
    read::<Value>(json)
}

/// The schema that `schemars::schema_for!(T)` gives, as a JSON value.
pub fn schema_of<T: JsonSchema>() -> Value {
    match serde_json::to_value(schemars::schema_for!(T)) {
        Ok(schema) => schema,
        Err(error) => panic!(
            "the schema of {} has no JSON value: {error}",
            type_name::<T>()
        ),
    }
}

/// A validator for the schema of `T`: `validator.is_valid(&value)` is “valid against the
/// schema of `T`” of the test cases.
pub fn validator_of<T: JsonSchema>() -> Validator {
    let schema = schema_of::<T>();
    match jsonschema::validator_for(&schema) {
        Ok(validator) => validator,
        Err(error) => panic!("the schema is not a valid JSON Schema: {error}\n{schema}"),
    }
}

// ---------------------------------------------------------------------------------------
// Changes of an example text
// ---------------------------------------------------------------------------------------

/// “`Ex6` with `member` set to …”: the text read as a `serde_json::Value`, with the member at
/// `path` set, written with `serde_json::to_string`. The example need not have the member.
pub fn set(text: &str, path: &str, new: Value) -> String {
    let mut root = value(text);
    let (object, name) = member(&mut root, path);
    object.insert(name.to_string(), new);
    written(&root)
}

/// “`Ex6` without `member`”: the text read as a `serde_json::Value`, with the member at
/// `path` removed, written with `serde_json::to_string`. The example has the member.
pub fn without(text: &str, path: &str) -> String {
    let mut root = value(text);
    let (object, name) = member(&mut root, path);
    assert!(
        object.remove(name).is_some(),
        "the example has no member {path}: {text}"
    );
    written(&root)
}

/// A change “in the text”: the text of an object with one more member, written as given,
/// after its last member. The text is compact and ends with `}`.
pub fn with_member(text: &str, name: &str, value_text: &str) -> String {
    let Some(start) = text.strip_suffix('}') else {
        panic!("{text} does not end with a brace");
    };
    let comma = if start == "{" { "" } else { "," };
    format!("{start}{comma}\"{name}\":{value_text}}}")
}

/// The object that holds the last member of `path`, and the name of that member. A path
/// names members with dots and elements of a list with brackets: `steps[0].needs`.
fn member<'a, 'p>(root: &'a mut Value, path: &'p str) -> (&'a mut Map<String, Value>, &'p str) {
    let (parents, name) = match path.rsplit_once('.') {
        Some((parents, name)) => (parents, name),
        None => ("", path),
    };
    let mut current = root;
    for segment in parents.split('.').filter(|segment| !segment.is_empty()) {
        let (key, index) = match segment.split_once('[') {
            Some((key, rest)) => match rest.trim_end_matches(']').parse::<usize>() {
                Ok(index) => (key, Some(index)),
                Err(error) => panic!("{path}: {segment} has no index: {error}"),
            },
            None => (segment, None),
        };
        current = match current.get_mut(key) {
            Some(inner) => inner,
            None => panic!("{path}: the example has no member {key}"),
        };
        if let Some(index) = index {
            current = match current.get_mut(index) {
                Some(inner) => inner,
                None => panic!("{path}: {key} has no element {index}"),
            };
        }
    }
    match current.as_object_mut() {
        Some(object) => (object, name),
        None => panic!("{path}: the parent of {name} is not an object"),
    }
}

/// The text of a pretty example without the white space between its tokens: what
/// `serde_json::to_string` writes for the value that `serde_json::to_string_pretty` writes
/// as `pretty`.
pub fn compact(pretty: &str) -> String {
    let mut out = String::with_capacity(pretty.len());
    let mut in_string = false;
    let mut escaped = false;
    for character in pretty.chars() {
        if in_string {
            out.push(character);
            if escaped {
                escaped = false;
            } else if character == '\\' {
                escaped = true;
            } else if character == '"' {
                in_string = false;
            }
        } else if character == '"' {
            in_string = true;
            out.push(character);
        } else if !character.is_ascii_whitespace() {
            out.push(character);
        }
    }
    out
}

// ---------------------------------------------------------------------------------------
// The inputs of section 8 of the specification
// ---------------------------------------------------------------------------------------

/// The run of the examples.
pub const RUN: &str = "2026-12-10T03-00-02Z_k7f2";

/// The names of the seven run commands, in the order of the table of section 5.2.
pub const RUN_COMMANDS: [&str; 7] = [
    "run_start",
    "run_rerun",
    "run_resume",
    "run_cancel",
    "run_list",
    "run_show",
    "run_log",
];

/// `CTX`, a `RunContext`.
pub const CTX: &str = r#"{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","space":"team","workflow":"portal-export","workflow_version":7,"workflow_hash":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","trigger":{"kind":"schedule","scheduled_for":"2026-12-10T03:00:00.000Z"},"started_by":{"kind":"daemon"},"started_at":"2026-12-10T03:00:02.417Z","interval":{"start":"2026-12-09T03:00:00.000Z","end":"2026-12-10T03:00:00.000Z"},"run_attempt":1,"params":{"full_refresh":false,"limit":250,"region":"eu"},"overridden":["limit","region"],"vars":{"BUCKET":"exports","PORTAL_API_URL":"https://portal.example/api"}}"#;

/// `ST`, a `RunState`.
pub const ST: &str = r#"{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","space":"team","workflow":"portal-export","status":"cancelled","started_at":"2026-12-10T03:00:02.417Z","ended_at":"2026-12-10T03:07:11.000Z","requests":[{"kind":"cancel","by":{"kind":"user","name":"alice"},"at":"2026-12-10T03:06:10.000Z"}]}"#;

/// `SF`, the `StepState` of the step `fetch`.
pub const SF: &str = r#"{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"fetch","status":"failed","invocation":{"command":"uv run fetch.py","workdir":"/srv/pero/apps/tasks/portal","machine":"etl-1","env":{"PATH":"/usr/local/bin:/usr/bin:/bin","PERO_RUN_ID":"2026-12-10T03-00-02Z_k7f2"}},"attempts":[{"number":1,"started_at":"2026-12-10T03:00:03.000Z","ended_at":"2026-12-10T03:07:10.500Z","signal":15,"reason":"stopped","process":{"pid":4242,"start":"linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8412345"}}]}"#;

/// `SL`, the `StepState` of the step `load`.
pub const SL: &str = r#"{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"load","status":"not_run","not_run":{"kind":"cancelled"},"attempts":[]}"#;

/// `SA`, the `StepState` of the step `archive`.
pub const SA: &str = r#"{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"archive","status":"success","attempts":[]}"#;

/// `SH`, the `StepState` of the command `always.0`.
pub const SH: &str = r#"{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"always.0","status":"success","attempts":[]}"#;

/// `WF`, a `Workflow` in its JSON form.
pub const WF: &str = r#"{"format":1,"name":"portal-export","steps":[{"id":"fetch","run":"uv run fetch.py"},{"id":"load","needs":["fetch"],"run":"uv run load.py"},{"id":"report","needs":["load"],"run":"uv run report.py"}],"always":[{"run":"echo done"}]}"#;

pub fn ctx() -> RunContext {
    read(CTX)
}

pub fn st() -> RunState {
    read(ST)
}

pub fn sf() -> StepState {
    read(SF)
}

pub fn sl() -> StepState {
    read(SL)
}

pub fn sa() -> StepState {
    read(SA)
}

pub fn sh() -> StepState {
    read(SH)
}

pub fn wf() -> Workflow {
    read(WF)
}

/// A `StepState` of the run of the examples with this key, the status `success` and no
/// attempts.
pub fn succeeded(key: &str) -> StepState {
    read(&format!(
        r#"{{"format":1,"run_id":"{RUN}","step":"{key}","status":"success","attempts":[]}}"#
    ))
}

/// `summary()` of the test cases.
pub fn summary() -> RunSummary {
    RunSummary::new(&st(), &ctx())
}

/// `detail()` of the test cases.
pub fn detail() -> RunDetail {
    RunDetail::new(&st(), &ctx(), &wf(), vec![sh(), sa(), sl(), sf()])
}

// ---------------------------------------------------------------------------------------
// The examples of section 8 of the specification
// ---------------------------------------------------------------------------------------

/// `Ex1`: what `serde_json::to_string_pretty` writes for `summary()`.
pub const EX1: &str = r#"{
  "space": "team",
  "workflow": "portal-export",
  "run_id": "2026-12-10T03-00-02Z_k7f2",
  "status": "cancelled",
  "started_at": "2026-12-10T03:00:02.417Z",
  "ended_at": "2026-12-10T03:07:11.000Z",
  "cancel_requested": true,
  "trigger": {
    "kind": "schedule",
    "scheduled_for": "2026-12-10T03:00:00.000Z"
  },
  "started_by": {
    "kind": "daemon"
  },
  "interval": {
    "start": "2026-12-09T03:00:00.000Z",
    "end": "2026-12-10T03:00:00.000Z"
  },
  "workflow_version": 7
}"#;

/// `Ex2`: what `serde_json::to_string_pretty` writes for `detail()`.
pub const EX2: &str = r#"{
  "run": {
    "space": "team",
    "workflow": "portal-export",
    "run_id": "2026-12-10T03-00-02Z_k7f2",
    "status": "cancelled",
    "started_at": "2026-12-10T03:00:02.417Z",
    "ended_at": "2026-12-10T03:07:11.000Z",
    "cancel_requested": true,
    "trigger": {
      "kind": "schedule",
      "scheduled_for": "2026-12-10T03:00:00.000Z"
    },
    "started_by": {
      "kind": "daemon"
    },
    "interval": {
      "start": "2026-12-09T03:00:00.000Z",
      "end": "2026-12-10T03:00:00.000Z"
    },
    "workflow_version": 7
  },
  "workflow_hash": "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
  "run_attempt": 1,
  "params": {
    "full_refresh": false,
    "limit": 250,
    "region": "eu"
  },
  "overridden": [
    "limit",
    "region"
  ],
  "vars": {
    "BUCKET": "exports",
    "PORTAL_API_URL": "https://portal.example/api"
  },
  "requests": [
    {
      "kind": "cancel",
      "by": {
        "kind": "user",
        "name": "alice"
      },
      "at": "2026-12-10T03:06:10.000Z"
    }
  ],
  "steps": [
    {
      "step": "fetch",
      "needs": [],
      "status": "failed",
      "invocation": {
        "command": "uv run fetch.py",
        "workdir": "/srv/pero/apps/tasks/portal",
        "machine": "etl-1",
        "env": {
          "PATH": "/usr/local/bin:/usr/bin:/bin",
          "PERO_RUN_ID": "2026-12-10T03-00-02Z_k7f2"
        }
      },
      "attempts": [
        {
          "number": 1,
          "started_at": "2026-12-10T03:00:03.000Z",
          "ended_at": "2026-12-10T03:07:10.500Z",
          "signal": 15,
          "reason": "stopped",
          "process": {
            "pid": 4242,
            "start": "linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8412345"
          }
        }
      ]
    },
    {
      "step": "load",
      "needs": [
        "fetch"
      ],
      "status": "not_run",
      "not_run": {
        "kind": "cancelled"
      },
      "attempts": []
    },
    {
      "step": "report",
      "needs": [
        "load"
      ],
      "status": "waiting",
      "attempts": []
    },
    {
      "step": "archive",
      "needs": [],
      "status": "success",
      "attempts": []
    },
    {
      "step": "always.0",
      "needs": [],
      "status": "success",
      "attempts": []
    }
  ]
}"#;

/// `Ex3`, a `RunStartRequest` with three parameters.
pub const EX3: &str = r#"{"space":"team","workflow":"portal-export","params":{"full_refresh":true,"limit":250,"region":"eu"}}"#;

/// `Ex4`, a `RunStartRequest` with no parameters.
pub const EX4: &str = r#"{"space":"team","workflow":"portal-export"}"#;

/// `Ex5`, a `RunRerunRequest` from the step `load`.
pub const EX5: &str = r#"{"space":"team","workflow":"portal-export","run_id":"2026-12-10T03-00-02Z_k7f2","from_step":"load"}"#;

/// `Ex6`, one text for four types: a `RunResumeRequest`, a `RunCancelRequest`, a
/// `RunShowRequest` and a `RunRef`.
pub const EX6: &str =
    r#"{"space":"team","workflow":"portal-export","run_id":"2026-12-10T03-00-02Z_k7f2"}"#;

/// The first text of `Ex7`: the default `RunListRequest`.
pub const EX7_DEFAULT: &str = "{}";

/// The second text of `Ex7`: a `RunListRequest` with every member.
pub const EX7_FULL: &str = r#"{"space":"team","workflow":"portal-export","active":true,"limit":20,"after":{"space":"team","workflow":"portal-export","run_id":"2026-12-10T03-00-02Z_k7f2"}}"#;

/// The first text of `Ex8`: a `RunListResponse` with no runs and no `next`.
pub const EX8_EMPTY: &str = r#"{"runs":[]}"#;

/// The first text of `Ex9`: a `RunLogRequest` with the required members only.
pub const EX9_PLAIN: &str = r#"{"space":"team","workflow":"portal-export","run_id":"2026-12-10T03-00-02Z_k7f2","step":"fetch"}"#;

/// The second text of `Ex9`: a `RunLogRequest` with every member.
pub const EX9_FULL: &str = r#"{"space":"team","workflow":"portal-export","run_id":"2026-12-10T03-00-02Z_k7f2","step":"fetch","attempt":2,"after":"4096","search":"ERROR","limit":100,"max_bytes":65536}"#;

/// `Ex10`: what `serde_json::to_string_pretty` writes for a `RunLogResponse` with two
/// entries.
pub const EX10: &str = r#"{
  "attempt": 2,
  "entries": [
    {
      "position": "45",
      "entry": {
        "kind": "gap",
        "at": "2026-12-10T03:07:40.000Z",
        "bytes": 1048576,
        "lines": 9000
      }
    },
    {
      "position": "1048621",
      "entry": {
        "kind": "line",
        "at": "2026-12-10T03:00:03.120Z",
        "stream": "err",
        "continued": false,
        "text": "ERROR portal answered 503"
      }
    }
  ],
  "next": "1048676",
  "more": false,
  "ended": true
}"#;

/// `Ex11`, an `ErrorBody` with the code `NotFound`.
pub const EX11: &str = r#"{"error":{"code":"not_found","message":"the workflow portal-export does not exist in the space team"}}"#;

/// The message of the error of `Ex11`.
pub const EX11_MESSAGE: &str = "the workflow portal-export does not exist in the space team";

/// The text that `serde_json::to_string` writes for `Ex1`.
pub fn ex1_compact() -> String {
    compact(EX1)
}

/// The second text of `Ex8`: the summary of `Ex1` and, as `next`, the `RunRef` of `Ex6`.
pub fn ex8_full_text() -> String {
    format!(r#"{{"runs":[{}],"next":{EX6}}}"#, ex1_compact())
}

/// The text of `Ex12`: the `RunResponse` whose `run` is the summary of `Ex1`.
pub fn ex12_text() -> String {
    format!(r#"{{"run":{}}}"#, ex1_compact())
}

fn team() -> SpaceName {
    space("team")
}

fn portal_export() -> WorkflowName {
    workflow("portal-export")
}

/// The value of `Ex3`.
pub fn ex3() -> RunStartRequest {
    RunStartRequest {
        space: team(),
        workflow: portal_export(),
        params: BTreeMap::from([
            (param("full_refresh"), ParamValue::Bool(true)),
            (param("limit"), ParamValue::Number(Number::from(250_u64))),
            (param("region"), ParamValue::String("eu".to_string())),
        ]),
    }
}

/// The value of `Ex4`.
pub fn ex4() -> RunStartRequest {
    RunStartRequest {
        space: team(),
        workflow: portal_export(),
        params: BTreeMap::new(),
    }
}

/// The value of `Ex5`.
pub fn ex5() -> RunRerunRequest {
    RunRerunRequest {
        space: team(),
        workflow: portal_export(),
        run_id: rid(RUN),
        from_step: step_id("load"),
    }
}

/// The value of `Ex6` as a `RunResumeRequest`.
pub fn ex6_resume() -> RunResumeRequest {
    RunResumeRequest {
        space: team(),
        workflow: portal_export(),
        run_id: rid(RUN),
    }
}

/// The value of `Ex6` as a `RunCancelRequest`.
pub fn ex6_cancel() -> RunCancelRequest {
    RunCancelRequest {
        space: team(),
        workflow: portal_export(),
        run_id: rid(RUN),
    }
}

/// The value of `Ex6` as a `RunShowRequest`.
pub fn ex6_show() -> RunShowRequest {
    RunShowRequest {
        space: team(),
        workflow: portal_export(),
        run_id: rid(RUN),
    }
}

/// The value of `Ex6` as a `RunRef`: the address of the run of the examples.
pub fn ex6_ref() -> RunRef {
    RunRef {
        space: team(),
        workflow: portal_export(),
        run_id: rid(RUN),
    }
}

/// The second value of `Ex7`.
pub fn ex7_full() -> RunListRequest {
    RunListRequest {
        space: Some(team()),
        workflow: Some(portal_export()),
        active: Some(true),
        limit: std::num::NonZeroU32::new(20),
        after: Some(ex6_ref()),
    }
}

/// The first value of `Ex8`.
pub fn ex8_empty() -> RunListResponse {
    RunListResponse {
        runs: Vec::new(),
        next: None,
    }
}

/// The second value of `Ex8`.
pub fn ex8_full() -> RunListResponse {
    RunListResponse {
        runs: vec![summary()],
        next: Some(ex6_ref()),
    }
}

/// The first value of `Ex9`.
pub fn ex9_plain() -> RunLogRequest {
    RunLogRequest {
        space: team(),
        workflow: portal_export(),
        run_id: rid(RUN),
        step: step_key("fetch"),
        attempt: None,
        after: None,
        search: None,
        limit: None,
        max_bytes: None,
    }
}

/// The second value of `Ex9`.
pub fn ex9_full() -> RunLogRequest {
    RunLogRequest {
        attempt: Some(2),
        after: Some(pos(4096)),
        search: Some("ERROR".to_string()),
        limit: std::num::NonZeroU32::new(100),
        max_bytes: std::num::NonZeroU32::new(65_536),
        ..ex9_plain()
    }
}

/// The note of `Ex10`.
pub fn ex10_note() -> LogEntry {
    LogEntry::Gap(LogGap {
        at: ts("2026-12-10T03:07:40.000Z"),
        bytes: 1_048_576,
        lines: 9000,
    })
}

/// The line of `Ex10`.
pub fn ex10_line() -> LogEntry {
    LogEntry::Line(LogLine {
        at: ts("2026-12-10T03:00:03.120Z"),
        stream: LogStream::Err,
        continued: false,
        text: "ERROR portal answered 503".to_string(),
    })
}

/// The value of `Ex10`.
pub fn ex10() -> RunLogResponse {
    RunLogResponse {
        attempt: 2,
        entries: vec![
            LogItem {
                position: pos(45),
                entry: ex10_note(),
            },
            LogItem {
                position: pos(1_048_621),
                entry: ex10_line(),
            },
        ],
        next: pos(1_048_676),
        more: false,
        ended: true,
    }
}

/// The error of `Ex11`.
pub fn ex11_error() -> ApiError {
    ApiError::new(ErrorCode::NotFound, EX11_MESSAGE)
}

/// The value of `Ex12`.
pub fn ex12() -> RunResponse {
    RunResponse { run: summary() }
}

// ---------------------------------------------------------------------------------------
// The commands that the tests define
// ---------------------------------------------------------------------------------------

/// `Probe` of the test cases: a command that the tests define, to show that the functions
/// of the module are generic.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Probe {
    /// The space the probe is about.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub space: Option<SpaceName>,
    /// A number; 7 is refused by `validate`.
    pub n: u32,
}

impl Command for Probe {
    type Response = ProbeAnswer;

    const NAME: &'static str = "probe";
    const READ_ONLY: bool = true;
    const LEVEL: AccessLevel = AccessLevel::Administrator;

    fn space(&self) -> Option<&SpaceName> {
        self.space.as_ref()
    }

    fn validate(&self) -> Result<(), ApiError> {
        if self.n == 7 {
            Err(ApiError::new(ErrorCode::BadRequest, "seven"))
        } else {
            Ok(())
        }
    }
}

/// The answer of `Probe`. Writing it fails when `fail` is true.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProbeAnswer {
    /// Whether writing the answer fails.
    pub fail: bool,
}

impl Serialize for ProbeAnswer {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if self.fail {
            return Err(serde::ser::Error::custom("the probe answer is not written"));
        }
        let mut answer = serializer.serialize_struct("ProbeAnswer", 1)?;
        answer.serialize_field("fail", &self.fail)?;
        answer.end()
    }
}

/// `Plain` of the test cases: a command with no members and no `validate` of its own.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Plain {}

impl Command for Plain {
    type Response = ProbeAnswer;

    const NAME: &'static str = "plain";
    const READ_ONLY: bool = false;
    const LEVEL: AccessLevel = AccessLevel::Reader;

    fn space(&self) -> Option<&SpaceName> {
        None
    }
}
