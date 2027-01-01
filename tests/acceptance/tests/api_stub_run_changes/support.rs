//! Helpers shared by the test modules of this task: the conventions of `test-cases.md`. Those
//! of 154 and of 151 are written again here, as the specification asks (D19): no file of
//! another target is included.
//!
//! What a helper of this file never does (specification, FS2 and FS3): compare a message of
//! the stub with a text, or write the value of `RUN_ID_TRIES`. The messages of the callers
//! are those of `pero_access` (140) and are compared whole.

use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Waker};

use pero_acceptance::t0;
use pero_api::server::{Commands, Dispatch};
use pero_api::stub::{RUN_ID_TRIES, RunSeed, Seed, Stub};
use pero_contracts::api::{
    ApiError, Caller, Command, ErrorBody, ErrorCode, RunRef, StepLoad, command_path,
    decode_request, encode_error, route,
};
use pero_contracts::state::{AcceptedWorkflow, PausedState};
use pero_contracts::workflow::{PoolName, SecretName, VarName};
use pero_contracts::{
    Duration, Interval, ManualClock, RunId, SpaceName, StepId, Timestamp, WorkflowName,
};
use serde_json::{Map, Value};

// ---------------------------------------------------------------------------------------
// Values of the conventions
// ---------------------------------------------------------------------------------------

/// The users of the test cases, by user id.
pub const ALICE: u32 = 1001;
pub const BOB: u32 = 1002;
pub const CAROL: u32 = 1003;
pub const DAVE: u32 = 1004;
pub const ERIN: u32 = 1005;
/// A user id that no seed has.
pub const NOBODY: u32 = 1999;
/// The user id 0, which no seed has and which is not special for the stub.
pub const UID_ZERO: u32 = 0;

/// `N` of the test cases: `RUN_ID_TRIES`. No test writes its value.
pub fn tries() -> u32 {
    RUN_ID_TRIES
}

/// `T(n)` of the test cases: `t0()` plus `n` seconds.
pub fn t(seconds: u64) -> Timestamp {
    t0().checked_add(Duration::from_secs(seconds)).unwrap()
}

/// `ts(text)` of the test cases.
#[track_caller]
pub fn ts(text: &str) -> Timestamp {
    match text.parse() {
        Ok(moment) => moment,
        Err(error) => panic!("{text} is no timestamp: {error}"),
    }
}

/// `iv(a, b)` of the test cases.
#[track_caller]
pub fn iv(start: &str, end: &str) -> Interval {
    match Interval::new(ts(start), ts(end)) {
        Ok(interval) => interval,
        Err(error) => panic!("{start} to {end} is no interval: {error}"),
    }
}

/// `at(t)` of the test cases: the empty interval at a moment.
#[track_caller]
pub fn at(moment: Timestamp) -> Interval {
    match Interval::new(moment, moment) {
        Ok(interval) => interval,
        Err(error) => panic!("{moment} to {moment} is no interval: {error}"),
    }
}

/// `id(text)` of the test cases.
#[track_caller]
pub fn id(text: &str) -> RunId {
    match text.parse() {
        Ok(run_id) => run_id,
        Err(error) => panic!("{text} is no run id: {error}"),
    }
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

/// `addr(space, workflow, run_id)` of the test cases, with the run id as its text.
#[track_caller]
pub fn addr(space_name: &str, workflow_name: &str, run_id: &str) -> RunRef {
    addr_of(space_name, workflow_name, id(run_id))
}

/// `addr(space, workflow, run_id)` of the test cases, with the run id as a value.
pub fn addr_of(space_name: &str, workflow_name: &str, run_id: RunId) -> RunRef {
    RunRef {
        space: space(space_name),
        workflow: workflow(workflow_name),
        run_id,
    }
}

/// An address as a short text, for a message of a failed assertion.
pub fn short(address: &RunRef) -> String {
    format!("{}/{}/{}", address.space, address.workflow, address.run_id)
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

// ---------------------------------------------------------------------------------------
// The bodies of the requests
// ---------------------------------------------------------------------------------------

/// `ref(a)` of the test cases: the JSON object `{"space":…,"workflow":…,"run_id":…}`, as text.
/// It is the body of `run_resume`, of `run_cancel` and of `run_show`.
pub fn ref_of(address: &RunRef) -> String {
    format!(
        r#"{{"space":"{}","workflow":"{}","run_id":"{}"}}"#,
        address.space, address.workflow, address.run_id
    )
}

/// The body `{"space":…,"workflow":…}`: of `run_start` without the member `params`, and of
/// `workflow_delete` and `workflow_pause`.
pub fn named_body(space_name: &str, name: &str) -> String {
    let mut body = Map::new();
    body.insert("space".to_owned(), Value::from(space_name));
    body.insert("workflow".to_owned(), Value::from(name));
    Value::Object(body).to_string()
}

/// The body of `run_start` with the member `"params":P`, where `P` is the JSON text that the
/// case writes. The text is put into the body as it stands.
pub fn start_body(space_name: &str, name: &str, params: &str) -> String {
    format!(r#"{{"space":"{space_name}","workflow":"{name}","params":{params}}}"#)
}

/// The body of `run_rerun`: `ref(a)` with the member `"from_step":"<step>"`.
pub fn rerun_body(address: &RunRef, from_step: &str) -> String {
    format!(
        r#"{{"space":"{}","workflow":"{}","run_id":"{}","from_step":"{from_step}"}}"#,
        address.space, address.workflow, address.run_id
    )
}

/// The body of `run_log`: `ref(a)` with the member `"step":"<step>"`.
pub fn log_body(address: &RunRef, step_key: &str) -> String {
    format!(
        r#"{{"space":"{}","workflow":"{}","run_id":"{}","step":"{step_key}"}}"#,
        address.space, address.workflow, address.run_id
    )
}

// ---------------------------------------------------------------------------------------
// A stub and the calls of it
// ---------------------------------------------------------------------------------------

/// The status and the body of an answer.
pub type Answer = (u16, Vec<u8>);

/// The first characters of a text, for a message of a failed assertion.
pub fn shorten(text: &str) -> String {
    const SHOWN: usize = 2_000;
    match text.char_indices().nth(SHOWN) {
        Some((end, _)) => format!("{}… ({} bytes)", &text[..end], text.len()),
        None => text.to_owned(),
    }
}

/// An answer as a text, for a message of a failed assertion.
pub fn show(answer: &Answer) -> String {
    format!(
        "{} {}",
        answer.0,
        shorten(&String::from_utf8_lossy(&answer.1))
    )
}

/// The value of a future that does not wait: one poll with a waker that does nothing. The
/// cases 1 to 37 wait for nothing (CG4), so a pending future is a failure and no test can
/// hang.
#[track_caller]
pub fn now<F: Future>(what: &str, future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    match future.as_mut().poll(&mut context) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("{what} was not complete at its first poll (CG4)"),
    }
}

/// `call(uid, name, body)` of the test cases on this stub: `Commands::dispatch` in the test
/// process, polled once. A body is the JSON text that is sent.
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

/// `Stub::new(seed, Arc::new(clock.clone()))`, which must be `Ok`.
#[track_caller]
pub fn stub_of(seed: Seed, clock: &ManualClock) -> Stub {
    match Stub::new(seed, Arc::new(clock.clone())) {
        Ok(stub) => stub,
        Err(error) => panic!("Stub::new did not accept the seed: {}", chain(&error)),
    }
}

/// `start(seed)` of the test cases.
pub struct Started {
    /// The clock of the stub, which the test moves.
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
    let stub = stub_of(seed.clone(), &clock);
    Started { clock, stub, seed }
}

impl Started {
    /// `call(uid, name, body)` of the test cases.
    #[track_caller]
    pub fn call(&self, uid: u32, name: &str, body: &str) -> Answer {
        call_on(&self.stub, uid, name, body)
    }

    /// `clock.set(T(n))`.
    pub fn at(&self, seconds: u64) {
        self.clock.set(t(seconds));
    }

    /// `run_start(uid, space, workflow)` of the test cases: a body without the member
    /// `params`.
    #[track_caller]
    pub fn run_start(&self, uid: u32, space_name: &str, name: &str) -> Answer {
        self.call(uid, "run_start", &named_body(space_name, name))
    }

    /// `run_start(uid, space, workflow, P)` of the test cases.
    #[track_caller]
    pub fn run_start_with(&self, uid: u32, space_name: &str, name: &str, params: &str) -> Answer {
        self.call(uid, "run_start", &start_body(space_name, name, params))
    }

    /// `run_rerun(uid, a, step)` of the test cases.
    #[track_caller]
    pub fn run_rerun(&self, uid: u32, address: &RunRef, from_step: &str) -> Answer {
        self.call(uid, "run_rerun", &rerun_body(address, from_step))
    }

    /// `run_resume(uid, a)` of the test cases.
    #[track_caller]
    pub fn run_resume(&self, uid: u32, address: &RunRef) -> Answer {
        self.call(uid, "run_resume", &ref_of(address))
    }

    /// `run_cancel(uid, a)` of the test cases.
    #[track_caller]
    pub fn run_cancel(&self, uid: u32, address: &RunRef) -> Answer {
        self.call(uid, "run_cancel", &ref_of(address))
    }

    /// `show(uid, a)` of the test cases.
    #[track_caller]
    pub fn show(&self, uid: u32, address: &RunRef) -> Answer {
        self.call(uid, "run_show", &ref_of(address))
    }

    /// `list(uid, body)` of the test cases.
    #[track_caller]
    pub fn list(&self, uid: u32, body: &str) -> Answer {
        self.call(uid, "run_list", body)
    }

    /// `apply(uid, space, yaml)` of the test cases, with the body written by `serde_json`, so
    /// that the text is escaped.
    #[track_caller]
    pub fn apply(&self, uid: u32, space_name: &str, yaml: &str) -> Answer {
        let mut body = Map::new();
        body.insert("space".to_owned(), Value::from(space_name));
        body.insert("yaml".to_owned(), Value::from(yaml));
        self.call(uid, "workflow_apply", &Value::Object(body).to_string())
    }

    /// `delete(uid, space, workflow)` of the test cases.
    #[track_caller]
    pub fn delete(&self, uid: u32, space_name: &str, name: &str) -> Answer {
        self.call(uid, "workflow_delete", &named_body(space_name, name))
    }

    /// `pause(uid, space, workflow)` of the test cases.
    #[track_caller]
    pub fn pause(&self, uid: u32, space_name: &str, name: &str) -> Answer {
        self.call(uid, "workflow_pause", &named_body(space_name, name))
    }

    /// `stub.set_run(run)`, which must be `Ok(())`.
    #[track_caller]
    pub fn set_run(&self, run: RunSeed) {
        let address = run.run_ref();
        if let Err(error) = self.stub.set_run(run) {
            panic!(
                "set_run did not accept the run {}: {}",
                short(&address),
                chain(&error)
            );
        }
    }

    /// The state of the stub now.
    pub fn snapshot(&self) -> Seed {
        self.stub.snapshot()
    }

    /// “Unchanged” of the test cases: `stub.snapshot() == seed`, with the seed that the stub
    /// was started from.
    #[track_caller]
    pub fn assert_unchanged(&self) {
        self.assert_state(&self.seed);
    }

    /// “As before” of the test cases, and every other statement about the whole state: the
    /// snapshot equals this seed.
    #[track_caller]
    pub fn assert_state(&self, expected: &Seed) {
        let found = self.snapshot();
        assert!(
            &found == expected,
            "the state of the stub is not the expected one:\n  the state is {}\n  expected     {}",
            shorten(&format!("{found:?}")),
            shorten(&format!("{expected:?}"))
        );
    }

    /// `stub.snapshot().run_seed(&a) == Some(&run)`: the run at this address is this one.
    #[track_caller]
    pub fn assert_run(&self, run: &RunSeed) {
        let address = run.run_ref();
        let snapshot = self.snapshot();
        let found = snapshot.run_seed(&address);
        assert!(
            found == Some(run),
            "the run {} of the state is not the expected one:\n  the run is {}\n  expected   {}",
            short(&address),
            shorten(&format!("{found:?}")),
            shorten(&format!("{run:?}"))
        );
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

/// `low(command, s)` of the test cases: the text of `pero_access` for a reader that calls a
/// command of the level `member`.
pub fn low(command: &str, space_name: &str) -> Answer {
    err(
        ErrorCode::Forbidden,
        format!(
            "{command} needs the level member in the space {space_name}, and the caller has the level reader"
        ),
    )
}

/// `refused(C, body)` of the test cases: `encode_error` of the error with which
/// `decode_request::<C>` turns the body down in the test, which must have the status 400. A
/// body that reads is a failure: the case means the body to be turned down.
#[track_caller]
pub fn refused<C: Command>(body: &str) -> Answer {
    let error = match decode_request::<C>(body.as_bytes()) {
        Ok(_) => panic!(
            "the body {:?} reads as a request of {}, and the case needs one that does not",
            shorten(body),
            C::NAME
        ),
        Err(error) => error,
    };
    let answer = encode_error(&error);
    assert_eq!(
        answer.0,
        400,
        "what decode_request says of the body {:?} as a request of {}: {}",
        shorten(body),
        C::NAME,
        show(&answer)
    );
    answer
}

/// The body reads as a request of the command: a case that sends it means it to reach the
/// stub.
#[track_caller]
pub fn assert_reads<C: Command>(body: &str) {
    if let Err(error) = decode_request::<C>(body.as_bytes()) {
        panic!(
            "the body {:?} does not read as a request of {}: {}",
            shorten(body),
            C::NAME,
            show(&encode_error(&error))
        );
    }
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

/// “→ the status 200” of the test cases, where a case names no text: the status alone.
#[track_caller]
pub fn assert_ok(what: &str, got: &Answer) {
    assert_eq!(got.0, 200, "{what}: the answer is {}", show(got));
}

/// The body of an answer with the status 200, read as JSON.
#[track_caller]
pub fn ok_json(what: &str, got: &Answer) -> Value {
    assert_ok(what, got);
    match serde_json::from_slice(&got.1) {
        Ok(value) => value,
        Err(error) => panic!("{what}: the body is no JSON: {error}: {}", show(got)),
    }
}

/// “→ 200 `J`” of the test cases: the status 200, and the body, read as JSON, equals the value
/// of the text.
#[track_caller]
pub fn assert_json(what: &str, got: &Answer, text: &str) {
    let (found, expected) = (ok_json(what, got), json(text));
    assert!(
        found == expected,
        "{what}:\n  the answer is {}\n  expected      200 {expected}",
        show(got)
    );
}

/// Two texts of the test are the same JSON value: a formula of “Values” gives the text that
/// the document writes in full.
#[track_caller]
pub fn assert_same_json(what: &str, text: &str, expected: &str) {
    let (found, expected) = (json(text), json(expected));
    assert!(
        found == expected,
        "{what}:\n  the text is {found}\n  expected    {expected}"
    );
}

// ---------------------------------------------------------------------------------------
// A message of the stub: the form, and what it names (FS3)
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

/// The error of an answer: the status is this one, the body reads as an `ErrorBody` whose
/// code is this one, and `form` holds for the message.
#[track_caller]
pub fn error_of(what: &str, got: &Answer, status: u16, code: ErrorCode) -> ApiError {
    assert_eq!(got.0, status, "{what}: the answer is {}", show(got));
    let body: ErrorBody = match serde_json::from_slice(&got.1) {
        Ok(body) => body,
        Err(error) => panic!("{what}: the body is no error: {error}: {}", show(got)),
    };
    assert_eq!(body.error.code, code, "{what}: the answer is {}", show(got));
    assert!(
        form(&body.error.message),
        "{what}: the message has not the form of a message of an error (013, 5.3): {}",
        show(got)
    );
    body.error
}

/// The error of an answer names this value: the message contains its text. The message is
/// compared with no text and with no other answer.
#[track_caller]
fn assert_naming(what: &str, got: &Answer, status: u16, code: ErrorCode, value: &str) {
    let error = error_of(what, got, status, code);
    assert!(
        error.message.contains(value),
        "{what}: the message does not name {value}: {}",
        show(got)
    );
}

/// “→ 404 naming `v`” of the test cases.
#[track_caller]
pub fn assert_not_found_naming(what: &str, got: &Answer, value: &str) {
    assert_naming(what, got, 404, ErrorCode::NotFound, value);
}

/// “→ 409 naming `v`” of the test cases.
#[track_caller]
pub fn assert_conflict_naming(what: &str, got: &Answer, value: &str) {
    assert_naming(what, got, 409, ErrorCode::Conflict, value);
}

/// “→ 422 naming `v`” of the test cases.
#[track_caller]
pub fn assert_invalid_naming(what: &str, got: &Answer, value: &str) {
    assert_naming(what, got, 422, ErrorCode::Invalid, value);
}

/// “→ the status 500, a body that reads as an `ErrorBody` with the code `internal`, and
/// `form(message)`” of the test cases. The message is checked for its form alone (FS3).
#[track_caller]
pub fn assert_internal(what: &str, got: &Answer) {
    error_of(what, got, 500, ErrorCode::Internal);
}
