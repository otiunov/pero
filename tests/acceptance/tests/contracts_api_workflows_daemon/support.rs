//! Helpers shared by the test modules of this task: the conventions of `test-cases.md`, the
//! inputs of section 8 of the specification as values, and the changes of an example text.
//! The texts themselves are in `examples.rs`.

use std::any::type_name;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Debug;
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use jsonschema::Validator;
use pero_contracts::api::{
    AcceptedVersion, AccessLevel, ApiError, Caller, CheckFinding, CheckLayer, CheckReport, Command,
    DaemonStatus, ErrorCode, Handle, ManagedBy, ReloadOutcome, ReloadedFile, SecretNamesResponse,
    SpaceStatus, SpaceVarsResponse, StepLoad, WorkflowSummary, decode_request, encode_response,
};
use pero_contracts::state::{AcceptedThrough, AcceptedWorkflow, Actor, PausedState, StepKey};
use pero_contracts::workflow::{PoolName, Schedule, SecretName, VarName, Workflow};
use pero_contracts::{ContentHash, SpaceName, Timestamp, WorkflowName};
use schemars::JsonSchema;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::examples::{AA, AS, AW, PP, PR, V1, V2, WF, WF2, WF3};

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

/// `sp("…")` of the test cases: the space with this name.
pub fn sp(name: &str) -> SpaceName {
    match name.parse::<SpaceName>() {
        Ok(space) => space,
        Err(error) => panic!("{name:?} is not a space name: {error}"),
    }
}

/// `wn("…")` of the test cases: the workflow name with this text.
pub fn wn(name: &str) -> WorkflowName {
    match name.parse::<WorkflowName>() {
        Ok(workflow) => workflow,
        Err(error) => panic!("{name:?} is not a workflow name: {error}"),
    }
}

/// `key("…")` of the test cases: the step key with this text.
pub fn key(text: &str) -> StepKey {
    match text.parse::<StepKey>() {
        Ok(key) => key,
        Err(error) => panic!("{text:?} is not a step key: {error}"),
    }
}

/// The pool name with this text.
pub fn pool(name: &str) -> PoolName {
    match name.parse::<PoolName>() {
        Ok(pool) => pool,
        Err(error) => panic!("{name:?} is not a pool name: {error}"),
    }
}

/// The secret name with this text.
pub fn secret(name: &str) -> SecretName {
    match name.parse::<SecretName>() {
        Ok(secret) => secret,
        Err(error) => panic!("{name:?} is not a secret name: {error}"),
    }
}

/// The variable name with this text.
pub fn var(name: &str) -> VarName {
    match name.parse::<VarName>() {
        Ok(var) => var,
        Err(error) => panic!("{name:?} is not a variable name: {error}"),
    }
}

/// The user with this name, as an `Actor`.
pub fn user(name: &str) -> Actor {
    Actor::User {
        name: name.to_string(),
    }
}

/// `sched(enabled)` of the test cases.
pub fn sched(enabled: Option<bool>) -> Schedule {
    Schedule {
        cron: "0 3 * * *".to_string(),
        timezone: None,
        enabled,
    }
}

/// `wf()` of the test cases: `WF`, read from its JSON text.
pub fn wf() -> Workflow {
    read(WF)
}

/// `wf2()` of the test cases: `WF2`, read from its JSON text.
pub fn wf2() -> Workflow {
    read(WF2)
}

/// `wf3()` of the test cases: `WF3`, read from its JSON text.
pub fn wf3() -> Workflow {
    read(WF3)
}

/// `aw()` of the test cases: the record `AW`.
pub fn aw() -> AcceptedWorkflow {
    read(AW)
}

/// `aa()` of the test cases: the record `AA`.
pub fn aa() -> AcceptedWorkflow {
    read(AA)
}

/// `asys()` of the test cases: the record `AS`.
pub fn asys() -> AcceptedWorkflow {
    read(AS)
}

/// `pp()` of the test cases: the paused state `PP`.
pub fn pp() -> PausedState {
    read(PP)
}

/// `pr()` of the test cases: the paused state `PR`.
pub fn pr() -> PausedState {
    read(PR)
}

/// `v1()` of the test cases: `V1`, read as an `AcceptedVersion`.
pub fn v1() -> AcceptedVersion {
    read(V1)
}

/// `v2()` of the test cases: `V2`, read as an `AcceptedVersion`.
pub fn v2() -> AcceptedVersion {
    read(V2)
}

/// `v3()` of the test cases: the view of `AA`.
pub fn v3() -> AcceptedVersion {
    AcceptedVersion::new(&aa())
}

/// `summary_of(space, workflow, version)` of the test cases: the summary of `AA` with these
/// three values, with `WF2` as its definition.
pub fn summary_of(space: &str, workflow: &str, version: u32) -> WorkflowSummary {
    let mut record = aa();
    record.space = sp(space);
    record.workflow = wn(workflow);
    record.version = version;
    WorkflowSummary::new(&record, &wf2(), None, true)
}

/// `ver(n, bytes, root)` of the test cases.
pub fn ver(version: u32, bytes: &[u8], root: Option<&str>) -> AcceptedVersion {
    AcceptedVersion {
        version,
        hash: ContentHash::of(bytes),
        accepted_at: ts("2026-12-08T16:40:00.000Z"),
        accepted_by: Actor::Daemon,
        through: AcceptedThrough::Apply,
        source_root: root.map(str::to_string),
        source_file: None,
    }
}

/// `space_status(name)` of the test cases.
pub fn space_status(name: &str) -> SpaceStatus {
    SpaceStatus {
        space: sp(name),
        level: AccessLevel::Reader,
        managed_by: ManagedBy::Folder,
        parent: None,
        timezone: "UTC".to_string(),
        schedules_on: true,
        pools: BTreeMap::new(),
    }
}

/// `reloaded(space, file, version)` of the test cases.
pub fn reloaded(space: &str, file: &str, version: u32) -> ReloadedFile {
    ReloadedFile {
        space: sp(space),
        file: Some(file.to_string()),
        workflow: None,
        outcome: ReloadOutcome::Accepted,
        version: Some(version),
        findings: vec![],
    }
}

/// `finding(layer, step, message)` of the test cases.
pub fn finding(layer: CheckLayer, step: Option<&str>, message: &str) -> CheckFinding {
    CheckFinding {
        layer,
        step: step.map(key),
        message: message.to_string(),
    }
}

/// `report(findings)` of the test cases.
pub fn report(findings: Vec<CheckFinding>) -> CheckReport {
    CheckReport {
        layers: vec![],
        findings,
        commands: vec![],
    }
}

/// `decode::<C>(text)` of the test cases.
pub fn decode<C: Command>(text: &str) -> Result<C, ApiError> {
    decode_request::<C>(text.as_bytes())
}

/// “The request prefix” of the command with this name (specification, section 6).
pub fn prefix(name: &str) -> String {
    format!("the request of {name} is not valid: ")
}

/// The status of a code, by the table of section 5.3 of the specification of 013.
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

/// `decode_request::<C>` of the body fails with `BadRequest`, and the message starts with
/// the request prefix of the command. Returns the message.
pub fn bad_request<C: Command + Debug>(body: impl AsRef<[u8]>) -> String {
    let body = body.as_ref();
    let error = fails_with(decode_request::<C>(body), ErrorCode::BadRequest);
    assert_eq!(error.status(), 400);
    assert!(
        error.message.starts_with(&prefix(C::NAME)),
        "{:?} does not start with the request prefix of {}",
        error.message,
        C::NAME
    );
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

/// `serve` of the test cases: the function of section 5.6 of the specification of 013.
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
// Values of the examples that several modules use
// ---------------------------------------------------------------------------------------

/// The second value of `Ex22`: the status for a caller who has a level in no space.
pub fn ex22_empty() -> DaemonStatus {
    let steps = StepLoad {
        limit: 8,
        running: 0,
        waiting: 0,
    };
    DaemonStatus::new("0.1.0", steps, vec![])
}

/// The first value of `Ex24`: the secret names of `team`, built from `S3_KEY` and then
/// `PORTAL_TOKEN`.
pub fn ex24_secrets() -> SecretNamesResponse {
    let mut secrets = BTreeSet::new();
    secrets.insert(secret("S3_KEY"));
    secrets.insert(secret("PORTAL_TOKEN"));
    SecretNamesResponse {
        space: sp("team"),
        secrets,
    }
}

/// The third value of `Ex24`: the variables of `team`, built from `PORTAL_API_URL` and then
/// `BUCKET`.
pub fn ex24_vars() -> SpaceVarsResponse {
    let mut vars = BTreeMap::new();
    vars.insert(
        var("PORTAL_API_URL"),
        "https://portal.example/api".to_string(),
    );
    vars.insert(var("BUCKET"), "exports".to_string());
    SpaceVarsResponse {
        space: sp("team"),
        vars,
    }
}

// ---------------------------------------------------------------------------------------
// The long lists of cases 170 to 172
// ---------------------------------------------------------------------------------------

/// `CYCLE` of the test cases.
pub const CYCLE: [&str; 4] = ["d", "b", "a", "c"];

/// The 60 entries of a long list as they are given: entry `i` has the key `CYCLE[i % 4]`
/// and the number `100 - i`.
pub fn long_input() -> Vec<(&'static str, u32)> {
    (0..60u32)
        .map(|index| (CYCLE[(index % 4) as usize], 100 - index))
        .collect()
}

/// “The long order” of the test cases, written out and not computed by a sort: the 15
/// entries of `a` with the numbers 98, 94 and so on down to 42, then those of `b` from 99
/// down to 43, those of `c` from 97 down to 41, and those of `d` from 100 down to 44.
pub fn long_order() -> Vec<(&'static str, u32)> {
    let mut order = Vec::with_capacity(60);
    for (key, first) in [("a", 98u32), ("b", 99), ("c", 97), ("d", 100)] {
        for step in 0..15u32 {
            order.push((key, first - 4 * step));
        }
    }
    order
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

/// The value as a `serde_json::Value`.
pub fn value_of<T: Serialize>(value: &T) -> Value {
    match serde_json::to_value(value) {
        Ok(value) => value,
        Err(error) => panic!("a {} has no JSON value: {error}", type_name::<T>()),
    }
}

/// The schema that `schemars::schema_for!(T)` gives, as a JSON value.
pub fn schema_of<T: JsonSchema>() -> Value {
    value_of(&schemars::schema_for!(T))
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

/// The document is valid against the schema that the validator was made of.
pub fn is_valid(validator: &Validator, document: &str) {
    let document = value(document);
    let errors: Vec<String> = validator
        .iter_errors(&document)
        .map(|error| error.to_string())
        .collect();
    assert!(errors.is_empty(), "{document} is not valid: {errors:?}");
    assert!(validator.is_valid(&document), "{document}");
}

/// The document is not valid against the schema that the validator was made of.
pub fn is_not_valid(validator: &Validator, document: &str) {
    let document = value(document);
    assert!(!validator.is_valid(&document), "{document} is valid");
}

// ---------------------------------------------------------------------------------------
// Changes of an example text
// ---------------------------------------------------------------------------------------

/// “`Ex22` with `member` set to …”: the text read as a `serde_json::Value`, with the member at
/// `path` set, written with `serde_json::to_string`. The example need not have the member.
pub fn set(text: &str, path: &str, new: Value) -> String {
    let mut root = value(text);
    let (object, name) = member(&mut root, path);
    object.insert(name.to_string(), new);
    written(&root)
}

/// “`Ex22` without `member`”: the text read as a `serde_json::Value`, with the member at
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

/// The elements of the list at `name` of an example text, each read as a `T`.
pub fn elements<T: DeserializeOwned>(text: &str, name: &str) -> Vec<T> {
    let root = value(text);
    let Some(items) = root.get(name).and_then(Value::as_array) else {
        panic!("the example has no list {name}: {text}");
    };
    items
        .iter()
        .map(|item| match serde_json::from_value::<T>(item.clone()) {
            Ok(element) => element,
            Err(error) => panic!("{item} was not read as {}: {error}", type_name::<T>()),
        })
        .collect()
}
