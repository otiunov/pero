//! Helpers shared by the test modules of this task: the conventions and the seeds of
//! `test-cases.md`. The conventions of 154 are written again here, as the specification asks
//! (D12): no file of another target is included.
//!
//! What a helper of this file never does (specification, F2 and F3): compare a message of the
//! model with a text. A `conflict`, the `not_found` of a delete and a finding of the layers
//! `environment` and `probe` are checked for their code or their layer and for the form of the
//! message with the value that it names, and for nothing else.

use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Waker};

use pero_acceptance::t0;
use pero_api::server::{Commands, Dispatch};
use pero_api::stub::{Seed, Stub};
use pero_contracts::api::{
    AcceptedVersion, AccessLevel, ApiError, Caller, CheckFinding, CheckLayer, CheckReport,
    ErrorBody, ErrorCode, ManagedBy, StepLoad, WorkflowCheckRequest, command_path, decode_response,
    encode_error, route,
};
use pero_contracts::state::{AcceptedThrough, AcceptedWorkflow, Actor, PausedState};
use pero_contracts::workflow::{PoolName, SecretName, VarName};
use pero_contracts::{
    ContentHash, Duration, FormatVersion, ManualClock, SpaceName, StepId, Timestamp, WorkflowName,
};
use serde_json::{Map, Value};

use crate::values::{AA, AF, AS, AW, AX, FAULTS, PP, YM2, YM3, YML};

// ---------------------------------------------------------------------------------------
// Values of the conventions
// ---------------------------------------------------------------------------------------

/// The users of the test cases, by user id.
pub const ALICE: u32 = 1001;
pub const BOB: u32 = 1002;
pub const CAROL: u32 = 1003;
pub const DAVE: u32 = 1004;
pub const ERIN: u32 = 1005;
pub const FRANK: u32 = 1006;
/// A user id that no seed has.
pub const NOBODY: u32 = 1999;
/// The user id 0, which no seed has and which is not special for the stub.
pub const UID_ZERO: u32 = 0;

/// `ROOT` of the test cases: a source root. It is a text; no test looks for the folder.
pub const ROOT: &str = "/home/bob/portal";

/// The four spaces of `BASE` and `TWO`.
pub const BASE_SPACES: [&str; 4] = ["team", "sandbox", "archive", "system"];
/// The four spaces of `INHERIT`.
pub const INHERIT_SPACES: [&str; 4] = ["prod", "dev", "lab", "other"];

/// The workflows of `BASE`, each as its space and its name: the list of “the rest is as
/// seeded”. Every case that says so starts from `BASE`.
pub const BASE_WORKFLOWS: [(&str, &str); 3] = [
    ("team", "portal-export"),
    ("sandbox", "adhoc-report"),
    ("system", "prune"),
];

/// The layers of a report whose text fails layer 1.
pub const ONE_LAYER: [CheckLayer; 1] = [CheckLayer::File];
/// The layers of a report with a finding of layer 2, and of every report without probes.
pub const TWO_LAYERS: [CheckLayer; 2] = [CheckLayer::File, CheckLayer::Environment];
/// The layers of a report with probes whose text passes layer 2.
pub const THREE_LAYERS: [CheckLayer; 3] =
    [CheckLayer::File, CheckLayer::Environment, CheckLayer::Probe];

/// `T(n)` of the test cases: `t0()` plus `n` seconds.
pub fn t(seconds: u64) -> Timestamp {
    t0().checked_add(Duration::from_secs(seconds)).unwrap()
}

pub fn space(name: &str) -> SpaceName {
    SpaceName::new(name).unwrap()
}

pub fn workflow(name: &str) -> WorkflowName {
    WorkflowName::new(name).unwrap()
}

pub fn step(name: &str) -> StepId {
    StepId::new(name).unwrap()
}

pub fn var(name: &str) -> VarName {
    VarName::new(name).unwrap()
}

/// The name of a secret. Every name in these tests is made up, and no test has a value.
pub fn secret(name: &str) -> SecretName {
    SecretName::new(name).unwrap()
}

pub fn pool(name: &str) -> PoolName {
    PoolName::new(name).unwrap()
}

/// `load(a, b, c)` of the test cases of 154.
pub fn load(limit: u32, running: u32, waiting: u32) -> StepLoad {
    StepLoad {
        limit,
        running,
        waiting,
    }
}

/// The record of an accepted workflow that a JSON text holds.
#[track_caller]
pub fn record(text: &str) -> AcceptedWorkflow {
    match serde_json::from_str(text) {
        Ok(record) => record,
        Err(error) => panic!("{text} is no record of an accepted workflow: {error}"),
    }
}

/// The paused state that a JSON text holds.
#[track_caller]
pub fn paused(text: &str) -> PausedState {
    match serde_json::from_str(text) {
        Ok(state) => state,
        Err(error) => panic!("{text} is no paused state: {error}"),
    }
}

/// `H(text)` of the test cases.
pub fn hash(text: &str) -> ContentHash {
    ContentHash::of(text.as_bytes())
}

/// `rec(space, name, version, text, at, by, root)` of the test cases: the record of AP5.
pub fn rec(
    space_name: &str,
    name: &str,
    version: u32,
    text: &str,
    at: Timestamp,
    by: &str,
    root: Option<&str>,
) -> AcceptedWorkflow {
    AcceptedWorkflow {
        format: FormatVersion::V1,
        space: space(space_name),
        workflow: workflow(name),
        version,
        hash: hash(text),
        accepted_at: at,
        accepted_by: Actor::User {
            name: by.to_owned(),
        },
        through: AcceptedThrough::Apply,
        source_root: root.map(str::to_owned),
        source_file: None,
    }
}

/// `ver(record)` of the test cases: `AcceptedVersion::new(&record)`, written as JSON.
#[track_caller]
pub fn ver(record: &AcceptedWorkflow) -> Value {
    match serde_json::to_value(AcceptedVersion::new(record)) {
        Ok(value) => value,
        Err(error) => panic!("the version of a record is not written: {error}"),
    }
}

/// `BIG` of the test cases: `YM2`, then the character `#`, then the letter `a` as often as it
/// takes to make `pero_workflow::MAX_WORKFLOW_BYTES + 1` bytes.
pub fn big() -> String {
    let mut text = String::from(YM2);
    text.push('#');
    while text.len() < pero_workflow::MAX_WORKFLOW_BYTES + 1 {
        text.push('a');
    }
    assert_eq!(text.len(), pero_workflow::MAX_WORKFLOW_BYTES + 1);
    text
}

// ---------------------------------------------------------------------------------------
// Seeds
// ---------------------------------------------------------------------------------------

/// `BASE` of the test cases: the seed of that name of 154, call for call.
pub fn base() -> Seed {
    use AccessLevel::{Member, Reader};
    use ManagedBy::{Api, Folder};

    let (team, sandbox, archive, system) = (
        space("team"),
        space("sandbox"),
        space("archive"),
        space("system"),
    );
    Seed::new()
        .version("0.1.0")
        .steps(load(8, 3, 2))
        .user(ALICE, "alice")
        .user(BOB, "bob")
        .user(CAROL, "carol")
        .user(DAVE, "dave")
        .user(ERIN, "erin")
        .administrator("carol")
        .space(&team, Folder)
        .timezone(&team, "Europe/Warsaw")
        .grant(&team, "alice", Member)
        .grant(&team, "bob", Reader)
        .var(&team, var("PORTAL_API_URL"), "https://portal.example/api")
        .var(&team, var("BUCKET"), "exports")
        .secret(&team, secret("PORTAL_TOKEN"))
        .secret(&team, secret("S3_KEY"))
        .pool(&team, pool("browsers"), load(2, 2, 1))
        .pool(&team, pool("db"), load(4, 0, 0))
        .space(&sandbox, Api)
        .parent(&sandbox, &team)
        .schedules_on(&sandbox, false)
        .grant(&sandbox, "bob", Member)
        .grant(&sandbox, "erin", Reader)
        .var(&sandbox, var("BUCKET"), "scratch")
        .var(&sandbox, var("NOTE"), "")
        .secret(&sandbox, secret("REPORT_KEY"))
        .space(&archive, Folder)
        .grant(&archive, "bob", Member)
        .space(&system, Api)
        .workflow(record(AW), YML)
        .paused(paused(PP))
        .workflow(record(AA), YM2)
        .workflow(record(AS), YM3)
}

/// `INHERIT` of the test cases: the seed of that name of 154, call for call.
pub fn inherit() -> Seed {
    use ManagedBy::{Api, Folder};

    let (prod, dev, lab, other) = (space("prod"), space("dev"), space("lab"), space("other"));
    Seed::new()
        .version("2.0.0-rc.1")
        .user(CAROL, "carol")
        .administrator("carol")
        .user(FRANK, "frank")
        .daemon_var(var("REGION"), "eu")
        .daemon_var(var("BUCKET"), "default")
        .daemon_pool(pool("db"), load(4, 1, 0))
        .daemon_pool(pool("gpu"), load(1, 0, 2))
        .space(&prod, Folder)
        .timezone(&prod, "Europe/Warsaw")
        .schedules_on(&prod, false)
        .var(&prod, var("BUCKET"), "prod-bucket")
        .secret(&prod, secret("DB_PASSWORD"))
        .pool(&prod, pool("db"), load(2, 2, 3))
        .pool(&prod, pool("browsers"), load(3, 1, 0))
        .space(&dev, Api)
        .parent(&dev, &prod)
        .var(&dev, var("REGION"), "us")
        .secret(&dev, secret("DEV_TOKEN"))
        .pool(&dev, pool("browsers"), load(1, 0, 0))
        .grant(&dev, "frank", AccessLevel::Reader)
        .space(&lab, Api)
        .parent(&lab, &prod)
        .timezone(&lab, "America/New_York")
        .space(&other, Folder)
}

/// `TWO` of the test cases: a second workflow in `sandbox`, and a workflow in `system` with the
/// name of the one of `sandbox`.
pub fn two() -> Seed {
    base()
        .workflow(record(AF), FAULTS)
        .workflow(record(AX), YM2)
}

// ---------------------------------------------------------------------------------------
// A stub and the calls of it
// ---------------------------------------------------------------------------------------

/// The status and the body of an answer.
pub type Answer = (u16, Vec<u8>);

/// The first characters of a text, for a failure message: a body can have a megabyte.
pub fn shorten(text: &str) -> String {
    const SHOWN: usize = 400;
    match text.char_indices().nth(SHOWN) {
        Some((end, _)) => format!("{}… ({} bytes)", &text[..end], text.len()),
        None => text.to_owned(),
    }
}

/// An answer as a text, for a failure message.
pub fn show(answer: &Answer) -> String {
    format!(
        "{} {}",
        answer.0,
        shorten(&String::from_utf8_lossy(&answer.1))
    )
}

/// The value of a future that does not wait: one poll with a waker that does nothing. The
/// cases 1 to 36 wait for nothing (GE4), so a pending future is a failure and no test can hang.
#[track_caller]
pub fn now<F: Future>(what: &str, future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    match future.as_mut().poll(&mut context) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("{what} was not complete at its first poll (GE4)"),
    }
}

/// `call(uid, name, body)` of the test cases on this stub: `Commands::dispatch` in the test
/// process, polled once. A body is the JSON text that is sent, and `""` is no body.
#[track_caller]
pub fn call_on(stub: &Stub, uid: u32, name: &str, body: &str) -> Answer {
    let info = match route("POST", &command_path(name)) {
        Ok(info) => info,
        Err(error) => panic!("{name} is no command of the table: {error}"),
    };
    let commands = Commands::new(stub.clone());
    now(
        &format!(
            "the call of {name} with the body {:?} by the user id {uid}",
            shorten(body)
        ),
        commands.dispatch(info, &Caller::Local { uid }, body.as_bytes()),
    )
}

/// The error of a seed, with its causes, joined by `: `.
pub fn chain(error: &dyn std::error::Error) -> String {
    let mut text = error.to_string();
    let mut source = error.source();
    while let Some(cause) = source {
        text.push_str(": ");
        text.push_str(&cause.to_string());
        source = cause.source();
    }
    text
}

/// The body of `workflow_check` and of `workflow_apply`, written with `serde_json`, so that the
/// text of a file is escaped. A member that is `None` is left out.
pub fn file_body(space_name: &str, yaml: &str, root: Option<&str>, base: Option<u32>) -> String {
    let mut body = Map::new();
    body.insert("space".to_owned(), Value::from(space_name));
    body.insert("yaml".to_owned(), Value::from(yaml));
    if let Some(root) = root {
        body.insert("source_root".to_owned(), Value::from(root));
    }
    if let Some(base) = base {
        body.insert("base_version".to_owned(), Value::from(base));
    }
    Value::Object(body).to_string()
}

/// The body `{"space":…,"workflow":…}` of `workflow_delete`, `workflow_show`, `workflow_pause`
/// and `workflow_resume`.
pub fn named_body(space_name: &str, name: &str) -> String {
    let mut body = Map::new();
    body.insert("space".to_owned(), Value::from(space_name));
    body.insert("workflow".to_owned(), Value::from(name));
    Value::Object(body).to_string()
}

/// The body `{"space":…}` of `secret_names`, `space_vars` and of a `workflow_list` of one space.
pub fn space_body(space_name: &str) -> String {
    let mut body = Map::new();
    body.insert("space".to_owned(), Value::from(space_name));
    Value::Object(body).to_string()
}

/// `start(seed)` of the test cases.
pub struct Started {
    /// The clock of the stub; the test moves it.
    pub clock: ManualClock,
    pub stub: Stub,
    /// The seed that the stub was started from.
    pub seed: Seed,
}

/// `start(seed)` of the test cases: a clock at `T(0)` and a stub of this seed, which must be
/// accepted.
#[track_caller]
pub fn start(seed: Seed) -> Started {
    let clock = ManualClock::new(t(0));
    let stub = match Stub::new(seed.clone(), Arc::new(clock.clone())) {
        Ok(stub) => stub,
        Err(error) => panic!("the seed is refused: {}", chain(&error)),
    };
    Started { clock, stub, seed }
}

impl Started {
    /// `call(uid, name, body)` of the test cases.
    #[track_caller]
    pub fn call(&self, uid: u32, name: &str, body: &str) -> Answer {
        call_on(&self.stub, uid, name, body)
    }

    /// `at(n)` of the test cases: `clock.set(T(n))`.
    pub fn at(&self, seconds: u64) {
        self.clock.set(t(seconds));
    }

    /// `check(uid, space, yaml)` and `check(uid, space, yaml, root)` of the test cases.
    #[track_caller]
    pub fn check(&self, uid: u32, space_name: &str, yaml: &str, root: Option<&str>) -> Answer {
        self.call(
            uid,
            "workflow_check",
            &file_body(space_name, yaml, root, None),
        )
    }

    /// `apply(uid, space, yaml)` of the test cases, with `root=` and `base=`.
    #[track_caller]
    pub fn apply(
        &self,
        uid: u32,
        space_name: &str,
        yaml: &str,
        root: Option<&str>,
        base: Option<u32>,
    ) -> Answer {
        self.call(
            uid,
            "workflow_apply",
            &file_body(space_name, yaml, root, base),
        )
    }

    /// `delete(uid, space, workflow)` of the test cases.
    #[track_caller]
    pub fn delete(&self, uid: u32, space_name: &str, name: &str) -> Answer {
        self.call(uid, "workflow_delete", &named_body(space_name, name))
    }

    /// `show(uid, space, workflow)` of the test cases.
    #[track_caller]
    pub fn show(&self, uid: u32, space_name: &str, name: &str) -> Answer {
        self.call(uid, "workflow_show", &named_body(space_name, name))
    }

    /// `pause(uid, space, workflow)` of the test cases.
    #[track_caller]
    pub fn pause(&self, uid: u32, space_name: &str, name: &str) -> Answer {
        self.call(uid, "workflow_pause", &named_body(space_name, name))
    }

    /// `resume(uid, space, workflow)` of the test cases.
    #[track_caller]
    pub fn resume(&self, uid: u32, space_name: &str, name: &str) -> Answer {
        self.call(uid, "workflow_resume", &named_body(space_name, name))
    }

    /// `list(uid)` and `list(uid, space)` of the test cases.
    #[track_caller]
    pub fn list(&self, uid: u32, space_name: Option<&str>) -> Answer {
        match space_name {
            Some(name) => self.call(uid, "workflow_list", &space_body(name)),
            None => self.call(uid, "workflow_list", "{}"),
        }
    }

    /// The state of the stub now.
    pub fn snapshot(&self) -> Seed {
        self.stub.snapshot()
    }

    /// `accepted_workflow(space, workflow)` of the snapshot.
    pub fn accepted(&self, space_name: &str, name: &str) -> Option<AcceptedWorkflow> {
        self.snapshot()
            .accepted_workflow(&space(space_name), &workflow(name))
            .cloned()
    }

    /// `workflow_yaml(space, workflow)` of the snapshot.
    pub fn yaml(&self, space_name: &str, name: &str) -> Option<String> {
        self.snapshot()
            .workflow_yaml(&space(space_name), &workflow(name))
            .map(str::to_owned)
    }

    /// `paused_state(space, workflow)` of the snapshot.
    pub fn paused_state(&self, space_name: &str, name: &str) -> Option<PausedState> {
        self.snapshot()
            .paused_state(&space(space_name), &workflow(name))
            .cloned()
    }

    /// “Unchanged” of the test cases: `stub.snapshot() == seed`, with the seed that the stub
    /// was started from.
    #[track_caller]
    pub fn assert_unchanged(&self) {
        self.assert_state(&self.seed);
    }

    /// “As before” of the test cases: the snapshot equals the one that the case took before
    /// the call.
    #[track_caller]
    pub fn assert_state(&self, expected: &Seed) {
        assert!(
            &self.snapshot() == expected,
            "the state of the stub is not the expected one:\n  the state is {:?}\n  expected     {expected:?}",
            self.snapshot()
        );
    }

    /// “The rest is as seeded” of the test cases: for every workflow of this list other than
    /// the one of the command, the record, the text and the paused state of the snapshot equal
    /// those of the seed.
    #[track_caller]
    pub fn assert_rest_as_seeded(&self, seeded: &[(&str, &str)], command: (&str, &str)) {
        let now = self.snapshot();
        for &(space_name, name) in seeded {
            if (space_name, name) == command {
                continue;
            }
            let (s, w) = (space(space_name), workflow(name));
            assert!(
                self.seed.accepted_workflow(&s, &w).is_some(),
                "the seed has no workflow {name} in {space_name}: the list of the case is wrong"
            );
            assert_eq!(
                now.accepted_workflow(&s, &w),
                self.seed.accepted_workflow(&s, &w),
                "the record of {name} in {space_name}"
            );
            assert_eq!(
                now.workflow_yaml(&s, &w),
                self.seed.workflow_yaml(&s, &w),
                "the text of {name} in {space_name}"
            );
            assert_eq!(
                now.paused_state(&s, &w),
                self.seed.paused_state(&s, &w),
                "the paused state of {name} in {space_name}"
            );
        }
    }
}

// ---------------------------------------------------------------------------------------
// Expected answers that a contract fixes whole
// ---------------------------------------------------------------------------------------

/// `err(code, message)` of the test cases.
pub fn err(code: ErrorCode, message: impl Into<String>) -> Answer {
    encode_error(&ApiError::new(code, message))
}

/// `no_user(uid)` of the test cases: the text of `pero_access` (140), which the cases of 140
/// and of 154 hold whole.
pub fn no_user(uid: u32) -> Answer {
    err(
        ErrorCode::Unauthenticated,
        format!("no user has the user id {uid}"),
    )
}

/// `no_space(s)` of the test cases: the text of `pero_access`.
pub fn no_space(space_name: &str) -> Answer {
    err(
        ErrorCode::NotFound,
        format!("no space {space_name} is visible to the caller"),
    )
}

/// `low(command, s, level)` of the test cases: the text of `pero_access`.
pub fn low(command: &str, space_name: &str, level: &str) -> Answer {
    err(
        ErrorCode::Forbidden,
        format!(
            "{command} needs the level member in the space {space_name}, and the caller has the level {level}"
        ),
    )
}

/// `no_workflow(w, s)` of the test cases, which 154, W5 fixes for `workflow_show`,
/// `workflow_pause` and `workflow_resume`. It is never the expected answer of a delete: the
/// message of that one is the model's (DL2), and `assert_not_found_naming` checks it.
pub fn no_workflow(name: &str, space_name: &str) -> Answer {
    err(
        ErrorCode::NotFound,
        format!("the workflow {name} has no accepted version in the space {space_name}"),
    )
}

/// The JSON value of a text of the test.
#[track_caller]
pub fn json(text: &str) -> Value {
    match serde_json::from_str(text) {
        Ok(value) => value,
        Err(error) => panic!("{text} is no JSON: {error}"),
    }
}

/// The answer is exactly this pair: the status and the bytes.
#[track_caller]
pub fn assert_is(what: &str, got: &Answer, expected: &Answer) {
    assert!(
        got == expected,
        "{what}:\n  the answer is {}\n  expected      {}",
        show(got),
        show(expected)
    );
}

/// “→ 200 exactly `J`” of the test cases: the status 200 and the bytes of the text.
#[track_caller]
pub fn assert_exactly(what: &str, got: &Answer, body: &str) {
    assert_is(what, got, &(200, body.as_bytes().to_vec()));
}

/// The body of an answer with the status 200, read as JSON.
#[track_caller]
pub fn ok_json(what: &str, got: &Answer) -> Value {
    assert_eq!(got.0, 200, "{what}: the answer is {}", show(got));
    match serde_json::from_slice(&got.1) {
        Ok(value) => value,
        Err(error) => panic!("{what}: the body is no JSON: {error}: {}", show(got)),
    }
}

/// “→ 200 `J`” of the test cases: the status 200, and the body, read as JSON, equals the value.
#[track_caller]
pub fn assert_json(what: &str, got: &Answer, expected: &Value) {
    let found = ok_json(what, got);
    assert!(
        found == *expected,
        "{what}:\n  the answer is {}\n  expected      200 {expected}",
        show(got)
    );
}

/// The names of the workflows of an answer of `workflow_list`, in its order, each as its space
/// and its name.
#[track_caller]
pub fn listed(what: &str, got: &Answer) -> Vec<(String, String)> {
    let value = ok_json(what, got);
    let Some(workflows) = value["workflows"].as_array() else {
        panic!("{what}: the answer has no list of workflows: {}", show(got));
    };
    workflows
        .iter()
        .map(
            |summary| match (summary["space"].as_str(), summary["workflow"].as_str()) {
                (Some(space_name), Some(name)) => (space_name.to_owned(), name.to_owned()),
                _ => panic!("{what}: a summary has no space or no workflow: {summary}"),
            },
        )
        .collect()
}

// ---------------------------------------------------------------------------------------
// Messages of the model: the form, and what a message names (F3)
// ---------------------------------------------------------------------------------------

/// `form(m)` of the test cases: the message is not empty, its first character is not an
/// upper-case letter, it does not end with a full stop and it holds no line break.
pub fn form(message: &str) -> bool {
    let starts_low = message
        .chars()
        .next()
        .is_some_and(|first| !first.is_uppercase());
    starts_low && !message.ends_with('.') && !message.contains(['\n', '\r'])
}

/// `form(m, v)` of the test cases: `form(m)`, and the message contains the text `v`.
pub fn form_naming(message: &str, value: &str) -> bool {
    form(message) && message.contains(value)
}

/// The error that an answer with this status holds, with this code. Nothing is said about its
/// message.
#[track_caller]
fn error_of(what: &str, got: &Answer, status: u16, code: ErrorCode) -> ApiError {
    assert_eq!(got.0, status, "{what}: the answer is {}", show(got));
    let body: ErrorBody = match serde_json::from_slice(&got.1) {
        Ok(body) => body,
        Err(error) => panic!("{what}: the body is no error: {error}: {}", show(got)),
    };
    assert_eq!(body.error.code, code, "{what}: the answer is {}", show(got));
    body.error
}

/// `form(error.message, v)` holds for each of the values.
#[track_caller]
fn assert_names(what: &str, got: &Answer, error: &ApiError, values: &[&str]) {
    assert!(
        form(&error.message),
        "{what}: the message has not the form of a message of an error (013, 5.3): {}",
        show(got)
    );
    for value in values {
        assert!(
            error.message.contains(value),
            "{what}: the message does not name {value}: {}",
            show(got)
        );
    }
}

/// “→ conflict naming `v1`, `v2`” of the test cases: the status 409, the code `conflict`, and
/// a message of the form of the contract that holds each of the values. The answer is compared
/// with no text and with no other answer.
#[track_caller]
pub fn assert_conflict_naming(what: &str, got: &Answer, values: &[&str]) {
    let error = error_of(what, got, 409, ErrorCode::Conflict);
    assert_names(what, got, &error, values);
}

/// “→ not found naming `v`” of the test cases, which is used for a delete: the status 404, the
/// code `not_found`, and a message of the form of the contract that holds the value.
#[track_caller]
pub fn assert_not_found_naming(what: &str, got: &Answer, values: &[&str]) {
    let error = error_of(what, got, 404, ErrorCode::NotFound);
    assert_names(what, got, &error, values);
}

// ---------------------------------------------------------------------------------------
// Reports
// ---------------------------------------------------------------------------------------

/// “→ report `R`” of the test cases: the status is 200, and the body reads as a `CheckReport`.
#[track_caller]
pub fn report_of(what: &str, got: &Answer) -> CheckReport {
    assert_eq!(got.0, 200, "{what}: the answer is {}", show(got));
    match decode_response::<WorkflowCheckRequest>(got.0, &got.1) {
        Ok(report) => report,
        Err(error) => panic!("{what}: the answer is no report: {error}: {}", show(got)),
    }
}

/// `L1(yaml)` of the test cases: the report of a text that fails layer 1, computed in the test
/// with the function that the stub calls. A text that passes layer 1 is a failure here: a case
/// that uses `L1` means the text to have a finding.
#[track_caller]
pub fn l1(yaml: &str) -> CheckReport {
    let report = CheckReport {
        layers: ONE_LAYER.to_vec(),
        findings: pero_workflow::check_bytes(yaml.as_bytes()).findings(),
        commands: Vec::new(),
    };
    assert!(
        !report.findings.is_empty(),
        "the text {:?} passes layer 1, and the case needs one that fails it",
        shorten(yaml)
    );
    assert!(
        report
            .findings
            .iter()
            .all(|finding| finding.layer == CheckLayer::File)
    );
    report
}

/// `refusal(R)` of the test cases: `encode_error(&R.refusal().unwrap())`, the status 422 and a
/// body.
#[track_caller]
pub fn refusal(what: &str, report: &CheckReport) -> Answer {
    let Some(error) = report.refusal() else {
        panic!("{what}: the report has no finding, so it refuses nothing: {report:?}");
    };
    let answer = encode_error(&error);
    assert_eq!(answer.0, 422, "{what}");
    answer
}

/// `keys(R)` of the test cases: the texts of `step` of the entries of `R.commands`.
pub fn keys(report: &CheckReport) -> Vec<String> {
    report
        .commands
        .iter()
        .map(|command| command.step.to_string())
        .collect()
}

/// The text of `step` of a finding, or none.
pub fn step_of(finding: &CheckFinding) -> Option<String> {
    finding.step.as_ref().map(ToString::to_string)
}

/// `steps(R)` of the test cases: `step` of the findings of `R`, each a text or none, with
/// every run of equal neighbours written once. So nothing is said about how many findings one
/// command has.
pub fn steps(report: &CheckReport) -> Vec<Option<String>> {
    let mut all: Vec<Option<String>> = report.findings.iter().map(step_of).collect();
    all.dedup();
    all
}

/// A list of `steps`, as the test cases write it: `None` is a finding without a step.
pub fn steps_are(list: &[Option<&str>]) -> Vec<Option<String>> {
    list.iter().map(|step| step.map(str::to_owned)).collect()
}

/// The `workdir` of the entry of `commands` with this key; the report must have the entry.
#[track_caller]
pub fn workdir_of<'a>(report: &'a CheckReport, key: &str) -> Option<&'a str> {
    match report
        .commands
        .iter()
        .find(|command| command.step.to_string() == key)
    {
        Some(command) => command.workdir.as_deref(),
        None => panic!("the report has no command {key}: {report:?}"),
    }
}

/// The keys of the entries of `commands` that have no `workdir`.
pub fn without_workdir(report: &CheckReport) -> Vec<String> {
    report
        .commands
        .iter()
        .filter(|command| command.workdir.is_none())
        .map(|command| command.step.to_string())
        .collect()
}

/// Every finding of the report has this layer.
#[track_caller]
pub fn assert_every_layer(what: &str, report: &CheckReport, layer: CheckLayer) {
    for finding in &report.findings {
        assert_eq!(finding.layer, layer, "{what}: {finding:?}");
    }
}

/// `form(m, v)` holds for the message of one finding of the report that has this `step`, where
/// `None` is a finding without a step. The message is compared with no text (F3).
#[track_caller]
pub fn assert_finding_names(what: &str, report: &CheckReport, key: Option<&str>, value: &str) {
    let found = report
        .findings
        .iter()
        .any(|finding| step_of(finding).as_deref() == key && form_naming(&finding.message, value));
    assert!(
        found,
        "{what}: no finding with the step {key:?} has a message of the form of 016, B28 that names {value}: {:?}",
        report.findings
    );
}
