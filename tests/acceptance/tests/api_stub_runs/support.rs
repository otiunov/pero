//! Helpers shared by the test modules of this task: the conventions of `test-cases.md`. Those
//! of 154 and of 156 are written again here, as the specification asks (D14): no file of
//! another target is included.
//!
//! What a helper of this file never does (specification, FS2 and FS3): compare the message of
//! a `run_show` that is answered `not_found` for a run with a text, or write the value of
//! `RUN_LIST_SLACK`.

use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Waker};

use pero_acceptance::t0;
use pero_api::server::{Commands, Dispatch};
use pero_api::stub::{RUN_LIST_SLACK, RunSeed, Seed, SeedError, Stub};
use pero_contracts::api::{
    ApiError, Caller, Command, ErrorBody, ErrorCode, RunListRequest, RunListResponse, RunRef,
    StepLoad, command_path, decode_request, decode_response, encode_error, route,
};
use pero_contracts::state::{AcceptedWorkflow, PausedState, StepKey};
use pero_contracts::workflow::{PoolName, SecretName, VarName};
use pero_contracts::{
    Duration, Interval, ManualClock, RunId, SpaceName, StepId, Timestamp, WorkflowName,
};
use serde::Serialize;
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

/// The five users of `BASE`, by user id.
pub const CALLERS: [u32; 5] = [ALICE, BOB, CAROL, DAVE, ERIN];

/// The statuses of an answer of `run_list` and of `run_show`: the two commands have no other
/// (specification, 5.6). In particular none is 403, 409, 422, 500 or 503.
pub const STATUSES: [u16; 5] = [200, 400, 401, 404, 413];

/// Whether this user has a level in this space, by the table of the levels of `BASE` in the
/// section “Seeds” of the test cases. `HIST` has two of these users, with levels that the
/// same table gives: `alice` in `team`, and `carol`, the administrator, everywhere.
pub fn sees(uid: u32, space_name: &str) -> bool {
    match uid {
        ALICE => space_name == "team",
        BOB => matches!(space_name, "team" | "sandbox" | "archive"),
        CAROL => true,
        ERIN => space_name == "sandbox",
        _ => false,
    }
}

/// `S` of the test cases: `RUN_LIST_SLACK` as a number. No test writes its value.
pub fn slack() -> usize {
    match usize::try_from(RUN_LIST_SLACK) {
        Ok(slack) => slack,
        Err(error) => panic!("RUN_LIST_SLACK does not fit a usize: {error}"),
    }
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

/// `id(text)` of the test cases.
#[track_caller]
pub fn id(text: &str) -> RunId {
    match text.parse() {
        Ok(run_id) => run_id,
        Err(error) => panic!("{text} is no run id: {error}"),
    }
}

/// `key(text)` of the test cases.
#[track_caller]
pub fn key(text: &str) -> StepKey {
    match text.parse() {
        Ok(key) => key,
        Err(error) => panic!("{text} is no step key: {error}"),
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

/// `ref(a)` of the test cases: the JSON object `{"space":…,"workflow":…,"run_id":…}`, as text.
pub fn ref_of(address: &RunRef) -> String {
    format!(
        r#"{{"space":"{}","workflow":"{}","run_id":"{}"}}"#,
        address.space, address.workflow, address.run_id
    )
}

/// An address as a short text, for a failure message.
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

/// The paused state that a pause or a resume of 154 records (154, W7), at `T(at)`.
pub fn recorded(space_name: &str, name: &str, is_paused: bool, at: u64, by: &str) -> PausedState {
    paused(&format!(
        r#"{{"format":1,"space":"{space_name}","workflow":"{name}","paused":{is_paused},"changed_at":"{}","changed_by":{{"kind":"user","name":"{by}"}}}}"#,
        t(at)
    ))
}

// ---------------------------------------------------------------------------------------
// A seed with its addresses
// ---------------------------------------------------------------------------------------

/// A seed and, beside it, the addresses that the helpers of this target gave it, the unusable
/// ones among them: a `Seed` lists no addresses, and `walk` needs their number for its bound.
/// A seed that a test built without these helpers has no list, and no walk is made on it.
#[derive(Debug, Clone)]
pub struct Listed {
    pub seed: Seed,
    /// Every address of a run or of a mark of the seed, each once.
    pub addresses: Option<Vec<RunRef>>,
}

/// A seed whose addresses are not listed.
impl From<Seed> for Listed {
    fn from(seed: Seed) -> Listed {
        Listed {
            seed,
            addresses: None,
        }
    }
}

impl Listed {
    /// A seed that has no run and no unusable address yet.
    pub fn without_runs(seed: Seed) -> Listed {
        Listed {
            seed,
            addresses: Some(Vec::new()),
        }
    }

    fn note(&mut self, address: RunRef) {
        let Some(addresses) = self.addresses.as_mut() else {
            panic!("the addresses of this seed are not listed");
        };
        if !addresses.contains(&address) {
            addresses.push(address);
        }
    }

    /// `.run(run)` of the seed.
    pub fn run(mut self, run: RunSeed) -> Listed {
        self.note(run.run_ref());
        self.seed = self.seed.run(run);
        self
    }

    /// `.unusable_run(&address)` of the seed.
    pub fn unusable_run(mut self, address: &RunRef) -> Listed {
        self.note(address.clone());
        self.seed = self.seed.unusable_run(address);
        self
    }
}

// ---------------------------------------------------------------------------------------
// A stub and the calls of it
// ---------------------------------------------------------------------------------------

/// The status and the body of an answer.
pub type Answer = (u16, Vec<u8>);

/// The first characters of a text, for a failure message: a body can have a megabyte.
pub fn shorten(text: &str) -> String {
    const SHOWN: usize = 2_000;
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
/// cases 1 to 37 and 58 wait for nothing (RG4), so a pending future is a failure and no test
/// can hang.
#[track_caller]
pub fn now<F: Future>(what: &str, future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    match future.as_mut().poll(&mut context) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("{what} was not complete at its first poll (RG4)"),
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

/// The answer of `run_list` or of `run_show`, which has one of the statuses of `STATUSES`.
#[track_caller]
pub fn checked(what: &str, answer: Answer) -> Answer {
    assert!(
        STATUSES.contains(&answer.0),
        "{what}: the two commands have no answer with this status (5.6): {}",
        show(&answer)
    );
    answer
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

/// `Stub::new`, with a clock of its own at `T(0)`, accepts this seed.
#[track_caller]
pub fn assert_accepted(what: &str, seed: Seed) {
    if let Err(error) = Stub::new(seed, Arc::new(ManualClock::new(t(0)))) {
        panic!("{what} is refused: {}", chain(&error));
    }
}

/// The error with which `Stub::new`, with a clock of its own at `T(0)`, refuses this seed.
#[track_caller]
pub fn refused_seed(seed: Seed) -> SeedError {
    match Stub::new(seed, Arc::new(ManualClock::new(t(0)))) {
        Ok(_) => panic!("the seed is accepted"),
        Err(error) => error,
    }
}

/// The body `{"space":…,"workflow":…}` of `workflow_delete`, `workflow_show`, `workflow_pause`
/// and `workflow_resume`.
pub fn named_body(space_name: &str, name: &str) -> String {
    let mut body = Map::new();
    body.insert("space".to_owned(), Value::from(space_name));
    body.insert("workflow".to_owned(), Value::from(name));
    Value::Object(body).to_string()
}

/// `start(seed)` of the test cases.
pub struct Started {
    /// The clock of the stub; no case moves it but case 33.
    pub clock: ManualClock,
    pub stub: Stub,
    /// The seed that the stub was started from.
    pub seed: Seed,
    /// The addresses of that seed, when the helpers of this target built it.
    pub addresses: Option<Vec<RunRef>>,
}

/// `start(seed)` of the test cases: a clock at `T(0)` and a stub of this seed, which must be
/// accepted.
#[track_caller]
pub fn start(seed: impl Into<Listed>) -> Started {
    let Listed { seed, addresses } = seed.into();
    let clock = ManualClock::new(t(0));
    let stub = match Stub::new(seed.clone(), Arc::new(clock.clone())) {
        Ok(stub) => stub,
        Err(error) => panic!("the seed is refused: {}", chain(&error)),
    };
    Started {
        clock,
        stub,
        seed,
        addresses,
    }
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

    /// `list(uid, body)` of the test cases. It fails when the status of the answer is none of
    /// 200, 400, 401, 404 and 413.
    #[track_caller]
    pub fn list(&self, uid: u32, body: &str) -> Answer {
        list_on(&self.stub, uid, body)
    }

    /// `show(uid, a)` of the test cases, with the same check of the status.
    #[track_caller]
    pub fn show(&self, uid: u32, address: &RunRef) -> Answer {
        show_on(&self.stub, uid, address)
    }

    /// `walk(uid, body)` of the test cases: `list(uid, body)`, and then the same body with the
    /// member `after` set to the `next` of the answer before, until an answer has no `next`.
    ///
    /// It fails when an answer is not 200, and when the walk has not ended after `n + 1`
    /// requests, where `n` is the number of addresses of the seed that are in the scope of the
    /// request (RL2 and RL8): those whose space is the `space` of the body or, without one, a
    /// space in which the caller has a level, and whose workflow is the `workflow` of the body
    /// when it names one. So a stub that never ends a walk fails the test and does not hang it.
    #[track_caller]
    pub fn walk(&self, uid: u32, body: &str) -> Vec<Answer> {
        let Some(addresses) = self.addresses.as_ref() else {
            panic!("the addresses of this seed are not listed, so a walk on it has no bound");
        };
        let Value::Object(mut request) = json(body) else {
            panic!("the body {body} of a walk is no JSON object");
        };
        let text_of = |member: &str| match request.get(member) {
            None => None,
            Some(Value::String(text)) => Some(text.clone()),
            Some(other) => panic!("the member {member} of the body {body} is no text: {other}"),
        };
        let (of_space, of_workflow) = (text_of("space"), text_of("workflow"));
        assert!(
            !request.contains_key("after"),
            "a walk starts without the member after: {body}"
        );
        let in_scope = addresses
            .iter()
            .filter(|address| match &of_space {
                Some(name) => address.space.as_str() == name,
                None => sees(uid, address.space.as_str()),
            })
            .filter(|address| {
                of_workflow
                    .as_ref()
                    .is_none_or(|name| address.workflow.as_str() == name)
            })
            .count();
        let bound = in_scope + 1;

        let mut answers = Vec::new();
        let mut sent = body.to_owned();
        loop {
            assert!(
                answers.len() < bound,
                "the walk of {body} by the user id {uid} has not ended after {bound} requests, and its scope has {in_scope} addresses (RL8)"
            );
            let what = format!(
                "the request number {} of the walk of {body} by the user id {uid}, {sent}",
                answers.len() + 1
            );
            let answer = self.list(uid, &sent);
            let page = page(&what, &answer);
            answers.push(answer);
            let Some(next) = page.next else {
                break;
            };
            request.insert("after".to_owned(), json(&ref_of(&next)));
            sent = Value::Object(request.clone()).to_string();
        }
        answers
    }

    /// `stub.set_run(run)`, which must be `Ok(())`, with what RV2 says of it: afterwards
    /// `snapshot()` equals the snapshot before the call with `.run(run)` applied to it.
    #[track_caller]
    pub fn set_run(&self, run: RunSeed) {
        let before = self.snapshot();
        match self.stub.set_run(run.clone()) {
            Ok(()) => {}
            Err(error) => panic!(
                "set_run refuses the run {}: {}",
                short(&run.run_ref()),
                chain(&error)
            ),
        }
        self.assert_state(&before.run(run));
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

    /// `resume(uid, space, workflow)` of the test cases.
    #[track_caller]
    pub fn resume(&self, uid: u32, space_name: &str, name: &str) -> Answer {
        self.call(uid, "workflow_resume", &named_body(space_name, name))
    }

    /// `wshow(uid, space, workflow)` of the test cases.
    #[track_caller]
    pub fn wshow(&self, uid: u32, space_name: &str, name: &str) -> Answer {
        self.call(uid, "workflow_show", &named_body(space_name, name))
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
}

/// `list(uid, body)` of the test cases, on this stub.
#[track_caller]
pub fn list_on(stub: &Stub, uid: u32, body: &str) -> Answer {
    checked(
        &format!("run_list with the body {body:?} by the user id {uid}"),
        call_on(stub, uid, "run_list", body),
    )
}

/// `show(uid, a)` of the test cases, on this stub.
#[track_caller]
pub fn show_on(stub: &Stub, uid: u32, address: &RunRef) -> Answer {
    checked(
        &format!("run_show of {} by the user id {uid}", short(address)),
        call_on(stub, uid, "run_show", &ref_of(address)),
    )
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

/// `refused(C, body)` of the test cases: `encode_error` of the error with which
/// `decode_request::<C>` refuses the body in the test, which must have this status. A body
/// that reads is a failure: the case means the body to be refused.
#[track_caller]
pub fn refused<C: Command>(body: &str, status: u16) -> Answer {
    let error = match decode_request::<C>(body.as_bytes()) {
        Ok(_) => panic!(
            "the body {:?} reads as a request of {}, and the case needs one that is refused",
            shorten(body),
            C::NAME
        ),
        Err(error) => error,
    };
    let answer = encode_error(&error);
    assert_eq!(
        answer.0,
        status,
        "the refusal of the body {:?} as a request of {}: {}",
        shorten(body),
        C::NAME,
        show(&answer)
    );
    answer
}

/// The JSON value of a text of the test.
#[track_caller]
pub fn json(text: &str) -> Value {
    match serde_json::from_str(text) {
        Ok(value) => value,
        Err(error) => panic!("{text} is no JSON: {error}"),
    }
}

/// `json(x)` of the test cases: `serde_json::to_value(x).unwrap()`.
#[track_caller]
pub fn doc<T: Serialize + ?Sized>(value: &T) -> Value {
    match serde_json::to_value(value) {
        Ok(value) => value,
        Err(error) => panic!("the value is not written as JSON: {error}"),
    }
}

/// A document of a builder, written as JSON, equals the value of this text of “Values”.
#[track_caller]
pub fn assert_doc<T: Serialize + ?Sized>(what: &str, value: &T, text: &str) {
    let (found, expected) = (doc(value), json(text));
    assert!(
        found == expected,
        "{what}:\n  the document is {found}\n  expected        {expected}"
    );
}

/// `{"runs":[…]}` with these summaries and, when there is one, with `"next":ref(next)`: the
/// text of an answer of `run_list`.
pub fn runs_of(summaries: &[&str], next: Option<&RunRef>) -> String {
    match next {
        Some(next) => format!(
            r#"{{"runs":[{}],"next":{}}}"#,
            summaries.join(","),
            ref_of(next)
        ),
        None => format!(r#"{{"runs":[{}]}}"#, summaries.join(",")),
    }
}

/// `{"runs":[]}`: the bytes of an answer of `run_list` that holds no run and ends the list.
pub const NO_RUNS: &str = r#"{"runs":[]}"#;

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

// ---------------------------------------------------------------------------------------
// The addresses of an answer of `run_list`
// ---------------------------------------------------------------------------------------

/// What an answer of `run_list` holds, as far as a case about “which runs” looks: the
/// addresses of its runs, in its order, and its `next`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    /// `addrs(answer)` of the test cases.
    pub runs: Vec<RunRef>,
    /// The member `next`; `None` when the body has no such member.
    pub next: Option<RunRef>,
}

/// The page that a case expects: “runs `[a, b]`, next `c`”, or “no next”.
pub fn page_of(runs: &[RunRef], next: Option<&RunRef>) -> Page {
    Page {
        runs: runs.to_vec(),
        next: next.cloned(),
    }
}

/// The page of an answer: the status is 200, the body reads as `RunListResponse`, and “no
/// next” means that the body has no member `next`, so a `next` that is `null` is a failure.
#[track_caller]
pub fn page(what: &str, got: &Answer) -> Page {
    let value = ok_json(what, got);
    let response: RunListResponse = match decode_response::<RunListRequest>(got.0, &got.1) {
        Ok(response) => response,
        Err(error) => panic!("{what}: the answer is no run list: {error}: {}", show(got)),
    };
    assert_eq!(
        value.get("next").is_some(),
        response.next.is_some(),
        "{what}: an answer without a next has no member next: {}",
        show(got)
    );
    Page {
        runs: response.runs.iter().map(|run| run.run_ref()).collect(),
        next: response.next,
    }
}

/// A page as a short text, for a failure message.
pub fn show_page(page: &Page) -> String {
    let runs: Vec<String> = page.runs.iter().map(short).collect();
    match &page.next {
        Some(next) => format!("runs [{}], next {}", runs.join(", "), short(next)),
        None => format!("runs [{}], no next", runs.join(", ")),
    }
}

/// “→ runs `[a, b]`, next `c`” and “→ runs `[a, b]`, no next” of the test cases.
#[track_caller]
pub fn assert_page(what: &str, got: &Answer, runs: &[RunRef], next: Option<&RunRef>) {
    let (found, expected) = (page(what, got), page_of(runs, next));
    assert!(
        found == expected,
        "{what}:\n  the answer has {}\n  expected       {}",
        show_page(&found),
        show_page(&expected)
    );
}

/// The answers of a walk are these pages, one after the other, and no more.
#[track_caller]
pub fn assert_walk(what: &str, answers: &[Answer], expected: &[Page]) {
    let found: Vec<Page> = answers
        .iter()
        .enumerate()
        .map(|(number, answer)| page(&format!("{what}, answer {}", number + 1), answer))
        .collect();
    let lines = |pages: &[Page]| -> String {
        pages
            .iter()
            .map(|page| format!("\n    {}", show_page(page)))
            .collect()
    };
    assert!(
        found == expected,
        "{what}:\n  the walk has{}\n  expected{}",
        lines(&found),
        lines(expected)
    );
}

// ---------------------------------------------------------------------------------------
// The message of a run that is not found: the form, and what it names (FS3)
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

/// “→ not found naming `v`” of the test cases: the status is 404, the body reads as an
/// `ErrorBody` whose code is `not_found`, `form` holds for the message, and the message
/// contains the text. The message is compared with no text and with no other answer.
#[track_caller]
pub fn assert_not_found_naming(what: &str, got: &Answer, value: &str) {
    assert_eq!(got.0, 404, "{what}: the answer is {}", show(got));
    let body: ErrorBody = match serde_json::from_slice(&got.1) {
        Ok(body) => body,
        Err(error) => panic!("{what}: the body is no error: {error}: {}", show(got)),
    };
    assert_eq!(
        body.error.code,
        ErrorCode::NotFound,
        "{what}: the answer is {}",
        show(got)
    );
    assert!(
        form(&body.error.message),
        "{what}: the message has not the form of a message of an error (013, 5.3): {}",
        show(got)
    );
    assert!(
        body.error.message.contains(value),
        "{what}: the message does not name {value}: {}",
        show(got)
    );
}
