//! Helpers shared by the test modules of this task: the conventions and the seeds of
//! `test-cases.md`.

use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Waker};

use pero_acceptance::t0;
use pero_api::server::{Commands, Dispatch};
use pero_api::stub::{Seed, SeedError, Stub};
use pero_contracts::api::{
    AccessLevel, ApiError, Caller, ErrorCode, ManagedBy, StepLoad, command_path, encode_error,
    route,
};
use pero_contracts::state::{AcceptedWorkflow, PausedState};
use pero_contracts::workflow::{PoolName, SecretName, VarName};
use pero_contracts::{Duration, ManualClock, SpaceName, Timestamp, WorkflowName};
use serde_json::Value;

use crate::values::{AA, AAT, AS, AT, AW, PP, YM2, YM3, YM4, YML};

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
pub const ROOT: u32 = 0;

/// The five users of `BASE` and `MORE`, with their names.
pub const USERS: [(u32, &str); 5] = [
    (ALICE, "alice"),
    (BOB, "bob"),
    (CAROL, "carol"),
    (DAVE, "dave"),
    (ERIN, "erin"),
];

/// The four spaces of `BASE` and `MORE`.
pub const SPACES: [&str; 4] = ["team", "sandbox", "archive", "system"];

/// The table “The levels in `BASE`” of the test cases; `MORE` has the same levels.
pub fn base_level(uid: u32, space: &str) -> Option<AccessLevel> {
    match (uid, space) {
        (ALICE, "team") => Some(AccessLevel::Member),
        (BOB, "team") => Some(AccessLevel::Reader),
        (BOB, "sandbox" | "archive") => Some(AccessLevel::Member),
        (CAROL, "team" | "sandbox" | "archive" | "system") => Some(AccessLevel::Administrator),
        (ERIN, "sandbox") => Some(AccessLevel::Reader),
        _ => None,
    }
}

/// `R` of the test cases: the workflow `portal-export` of `team`.
pub const R: &str = r#"{"space":"team","workflow":"portal-export"}"#;
/// `A` of the test cases: the workflow `adhoc-report` of `sandbox`.
pub const A: &str = r#"{"space":"sandbox","workflow":"adhoc-report"}"#;
/// `P` of the test cases: the workflow `prune` of `system`.
pub const P: &str = r#"{"space":"system","workflow":"prune"}"#;

/// The eight commands that this task serves, in the order of `COMMANDS`, each with the request
/// of the table of case 14.
pub const SERVED: [(&str, &str); 8] = [
    ("workflow_list", "{}"),
    ("workflow_show", R),
    ("workflow_schema", "{}"),
    ("workflow_pause", R),
    ("workflow_resume", R),
    ("daemon_status", "{}"),
    ("secret_names", r#"{"space":"team"}"#),
    ("space_vars", r#"{"space":"team"}"#),
];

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

/// `load(a, b, c)` of the test cases.
pub fn load(limit: u32, running: u32, waiting: u32) -> StepLoad {
    StepLoad {
        limit,
        running,
        waiting,
    }
}

/// The record of an accepted workflow that a JSON text holds.
pub fn record(text: &str) -> AcceptedWorkflow {
    match serde_json::from_str(text) {
        Ok(record) => record,
        Err(error) => panic!("{text} is no record of an accepted workflow: {error}"),
    }
}

/// The paused state that a JSON text holds.
pub fn paused(text: &str) -> PausedState {
    match serde_json::from_str(text) {
        Ok(state) => state,
        Err(error) => panic!("{text} is no paused state: {error}"),
    }
}

/// The paused state that a pause or a resume of this task records (W7).
pub fn recorded(space: &str, workflow: &str, is_paused: bool, at: u64, by: &str) -> PausedState {
    paused(&format!(
        r#"{{"format":1,"space":"{space}","workflow":"{workflow}","paused":{is_paused},"changed_at":"{}","changed_by":{{"kind":"user","name":"{by}"}}}}"#,
        t(at)
    ))
}

// ---------------------------------------------------------------------------------------
// Seeds
// ---------------------------------------------------------------------------------------

/// One call of a function of the seed.
pub type SeedCall = fn(Seed) -> Seed;

/// The calls that build `BASE`, in the order of the test cases. No two of them have the same
/// key, so every order of them gives the same seed (S3).
pub fn base_calls() -> Vec<SeedCall> {
    use AccessLevel::{Member, Reader};
    use ManagedBy::{Api, Folder};

    let calls: &[SeedCall] = &[
        |s| s.version("0.1.0"),
        |s| s.steps(load(8, 3, 2)),
        |s| s.user(ALICE, "alice"),
        |s| s.user(BOB, "bob"),
        |s| s.user(CAROL, "carol"),
        |s| s.user(DAVE, "dave"),
        |s| s.user(ERIN, "erin"),
        |s| s.administrator("carol"),
        |s| s.space(&space("team"), Folder),
        |s| s.timezone(&space("team"), "Europe/Warsaw"),
        |s| s.grant(&space("team"), "alice", Member),
        |s| s.grant(&space("team"), "bob", Reader),
        |s| {
            s.var(
                &space("team"),
                var("PORTAL_API_URL"),
                "https://portal.example/api",
            )
        },
        |s| s.var(&space("team"), var("BUCKET"), "exports"),
        |s| s.secret(&space("team"), secret("PORTAL_TOKEN")),
        |s| s.secret(&space("team"), secret("S3_KEY")),
        |s| s.pool(&space("team"), pool("browsers"), load(2, 2, 1)),
        |s| s.pool(&space("team"), pool("db"), load(4, 0, 0)),
        |s| s.space(&space("sandbox"), Api),
        |s| s.parent(&space("sandbox"), &space("team")),
        |s| s.schedules_on(&space("sandbox"), false),
        |s| s.grant(&space("sandbox"), "bob", Member),
        |s| s.grant(&space("sandbox"), "erin", Reader),
        |s| s.var(&space("sandbox"), var("BUCKET"), "scratch"),
        |s| s.var(&space("sandbox"), var("NOTE"), ""),
        |s| s.secret(&space("sandbox"), secret("REPORT_KEY")),
        |s| s.space(&space("archive"), Folder),
        |s| s.grant(&space("archive"), "bob", Member),
        |s| s.space(&space("system"), Api),
        |s| s.workflow(record(AW), YML),
        |s| s.paused(paused(PP)),
        |s| s.workflow(record(AA), YM2),
        |s| s.workflow(record(AS), YM3),
    ];
    calls.to_vec()
}

/// `EMPTY` of the test cases.
pub fn empty() -> Seed {
    Seed::new()
}

/// `BASE` of the test cases.
pub fn base() -> Seed {
    base_calls()
        .into_iter()
        .fold(Seed::new(), |seed, call| call(seed))
}

/// `MORE` of the test cases: two more workflows in `team`, one of them with the name of the
/// workflow of `sandbox`.
pub fn more() -> Seed {
    base().workflow(record(AT), YM4).workflow(record(AAT), YM2)
}

/// `INHERIT` of the test cases.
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

/// `PLAIN` of the test cases.
pub fn plain() -> Seed {
    Seed::new()
        .user(CAROL, "carol")
        .administrator("carol")
        .space(&space("plain"), ManagedBy::Api)
}

/// The seed of the cases 1, 33 and 48 that has one user and nothing else.
pub fn only_dave() -> Seed {
    Seed::new().user(DAVE, "dave")
}

// ---------------------------------------------------------------------------------------
// A stub and the calls of it
// ---------------------------------------------------------------------------------------

/// The status and the body of an answer.
pub type Answer = (u16, Vec<u8>);

/// An answer as a text, for a failure message.
pub fn show(answer: &Answer) -> String {
    format!("{} {}", answer.0, String::from_utf8_lossy(&answer.1))
}

/// The value of a future that does not wait: one poll with a waker that does nothing. The
/// cases 1 to 55 wait for nothing (G5), so a pending future is a failure and no test can hang.
pub fn now<F: Future>(what: &str, future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    match future.as_mut().poll(&mut context) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("{what} was not complete at its first poll (G5)"),
    }
}

/// `call(uid, name, body)` of the test cases on this stub: `Commands::dispatch` in the test
/// process. A body is the JSON text that is sent, and `""` is no body.
pub fn call_on(stub: &Stub, uid: u32, name: &str, body: &str) -> Answer {
    let info = match route("POST", &command_path(name)) {
        Ok(info) => info,
        Err(error) => panic!("{name} is no command of the table: {error}"),
    };
    let commands = Commands::new(stub.clone());
    now(
        &format!("the call of {name} with the body {body:?} by the user id {uid}"),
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

/// `Stub::new` with a clock of its own at `T(0)`.
pub fn new_stub(seed: Seed) -> Result<Stub, SeedError> {
    Stub::new(seed, Arc::new(ManualClock::new(t(0))))
}

/// The error with which `Stub::new` refuses this seed.
#[track_caller]
pub fn refused(seed: Seed) -> SeedError {
    match new_stub(seed) {
        Ok(_) => panic!("the seed is accepted"),
        Err(error) => error,
    }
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
    pub fn call(&self, uid: u32, name: &str, body: &str) -> Answer {
        call_on(&self.stub, uid, name, body)
    }

    /// `clock.set(T(n))`.
    pub fn at(&self, seconds: u64) {
        self.clock.set(t(seconds));
    }

    /// “Unchanged” of the test cases: `stub.snapshot() == seed`, with the seed that the stub
    /// was started from.
    #[track_caller]
    pub fn assert_unchanged(&self) {
        self.assert_state(&self.seed);
    }

    /// The state of the stub is this seed.
    #[track_caller]
    pub fn assert_state(&self, expected: &Seed) {
        assert_eq!(
            &self.stub.snapshot(),
            expected,
            "the state of the stub is not the expected one"
        );
    }
}

// ---------------------------------------------------------------------------------------
// Expected answers
// ---------------------------------------------------------------------------------------

/// `err(code, message)` of the test cases.
pub fn err(code: ErrorCode, message: impl Into<String>) -> Answer {
    encode_error(&ApiError::new(code, message))
}

/// `no_user(uid)` of the test cases.
pub fn no_user(uid: u32) -> Answer {
    err(
        ErrorCode::Unauthenticated,
        format!("no user has the user id {uid}"),
    )
}

/// `no_space(s)` of the test cases.
pub fn no_space(space: &str) -> Answer {
    err(
        ErrorCode::NotFound,
        format!("no space {space} is visible to the caller"),
    )
}

/// `low(command, s, level)` of the test cases.
pub fn low(command: &str, space: &str, level: &str) -> Answer {
    err(
        ErrorCode::Forbidden,
        format!(
            "{command} needs the level member in the space {space}, and the caller has the level {level}"
        ),
    )
}

/// `no_workflow(w, s)` of the test cases.
pub fn no_workflow(workflow: &str, space: &str) -> Answer {
    err(
        ErrorCode::NotFound,
        format!("the workflow {workflow} has no accepted version in the space {space}"),
    )
}

/// The answer to a body that is no JSON object (case 16).
pub fn not_an_object(name: &str) -> Answer {
    err(
        ErrorCode::BadRequest,
        format!("the request of {name} is not valid: expected a JSON object"),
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

/// `{"workflows":[…]}` with these summaries, as the bytes of the answer of `workflow_list`.
pub fn list_of(summaries: &[&str]) -> String {
    format!(r#"{{"workflows":[{}]}}"#, summaries.join(","))
}

/// `X / sched` of the test cases: the summary with its member `schedule` replaced.
#[track_caller]
pub fn with_schedule(summary: &str, schedule: &str) -> Value {
    let mut value = json(summary);
    match value.get_mut("schedule") {
        Some(member) => *member = json(schedule),
        None => panic!("{summary} has no member schedule"),
    }
    value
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
