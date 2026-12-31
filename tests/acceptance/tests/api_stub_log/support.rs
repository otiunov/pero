//! Helpers shared by the test modules of this task: the conventions of `test-cases.md`. Those
//! of 154, of 156 and of 151 are written again here, as the specification asks (D14): no file
//! of another target is included.
//!
//! What a helper of this file never does (specification, FS2 to FS4): compare a message of
//! 5.6 with a text, write the value of `RUN_LOG_SLACK`, take a position from an answer of the
//! stub, or compare two answers of the stub with each other.

use std::error::Error;
use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Waker};

use pero_api::server::{Commands, Dispatch};
use pero_api::stub::{RUN_LOG_SLACK, RunSeed, Seed, SeedError, SeedLogError, Stub};
use pero_contracts::api::{
    ApiError, Caller, Command, ErrorBody, ErrorCode, LogBudget, RunLogRequest, RunLogResponse,
    RunRef, command_path, decode_request, decode_response, encode_error, log_entry_bytes, route,
};
use pero_contracts::state::{AcceptedWorkflow, PausedState, StepKey};
use pero_contracts::step_log::LogEncodeError;
use pero_contracts::{Interval, ManualClock, RunId, SpaceName, StepId, Timestamp, WorkflowName};
use serde::Serialize;
use serde_json::Value;

use crate::seeds::Entry;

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

/// The statuses of an answer of `run_log`: the command has no other (specification, 5.7). In
/// particular none is 403, 409, 500 or 503.
pub const STATUSES: [u16; 6] = [200, 400, 401, 404, 413, 422];

/// `S` of the test cases: `RUN_LOG_SLACK` as a number. No test writes its value.
pub fn slack() -> u64 {
    u64::from(RUN_LOG_SLACK)
}

/// A number of the test cases as a count of entries.
#[track_caller]
pub fn count(number: u64) -> usize {
    match usize::try_from(number) {
        Ok(count) => count,
        Err(error) => panic!("{number} is no count of entries: {error}"),
    }
}

/// A count of entries as a number of the test cases.
#[track_caller]
pub fn number(count: usize) -> u64 {
    match u64::try_from(count) {
        Ok(number) => number,
        Err(error) => panic!("{count} is no number of a position: {error}"),
    }
}

/// `ts(text)` of the test cases.
#[track_caller]
pub fn ts(text: &str) -> Timestamp {
    match text.parse() {
        Ok(moment) => moment,
        Err(error) => panic!("{text} is no timestamp: {error}"),
    }
}

/// A time `hh:mm:ss.mmm` of the test cases: that time of 2026-12-10, as its text.
pub fn day_time(time: &str) -> String {
    format!("2026-12-10T{time}Z")
}

/// A time `hh:mm:ss.mmm` of the test cases: `ts("2026-12-10Thh:mm:ss.mmmZ")`.
#[track_caller]
pub fn at(time: &str) -> Timestamp {
    ts(&day_time(time))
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

/// `addr(space, workflow, run_id)` of the test cases, with the run id as its text.
#[track_caller]
pub fn addr(space_name: &str, workflow_name: &str, run_id: &str) -> RunRef {
    RunRef {
        space: space(space_name),
        workflow: workflow(workflow_name),
        run_id: id(run_id),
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

/// `record(text)` of the test cases: the record of an accepted workflow that a JSON text holds.
#[track_caller]
pub fn record(text: &str) -> AcceptedWorkflow {
    match serde_json::from_str(text) {
        Ok(record) => record,
        Err(error) => panic!("{text} is no record of an accepted workflow: {error}"),
    }
}

/// `paused(text)` of the test cases: the paused state that a JSON text holds.
#[track_caller]
pub fn paused(text: &str) -> PausedState {
    match serde_json::from_str(text) {
        Ok(state) => state,
        Err(error) => panic!("{text} is no paused state: {error}"),
    }
}

/// The body `{"space":…,"workflow":…}` of `workflow_resume` and of `workflow_delete`.
pub fn named_body(space_name: &str, name: &str) -> String {
    format!(r#"{{"space":"{space_name}","workflow":"{name}"}}"#)
}

// ---------------------------------------------------------------------------------------
// The members of a request of `run_log`
// ---------------------------------------------------------------------------------------

/// The search text of a request.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Search {
    /// A text, which `serde_json` writes into the body.
    Text(String),
    /// The JSON text that is sent, with its quotes, as the test cases give it.
    Sent(String),
}

/// The members that a case names after the address and the step of `log(uid, a, step; …)`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Members {
    attempt: Option<u32>,
    after: Option<u64>,
    search: Option<Search>,
    limit: Option<u32>,
    max_bytes: Option<u32>,
}

/// No member: `log(uid, a, step)`.
pub fn m() -> Members {
    Members::default()
}

impl Members {
    /// `attempt n`.
    pub fn attempt(mut self, number: u32) -> Members {
        self.attempt = Some(number);
        self
    }

    /// `after p`, sent as a text of digits.
    pub fn after(mut self, position: u64) -> Members {
        self.after = Some(position);
        self
    }

    /// `search "…"`: a text that `serde_json` writes.
    pub fn search(mut self, text: &str) -> Members {
        self.search = Some(Search::Text(text.to_owned()));
        self
    }

    /// `search t`, with `t` the JSON text that is sent, with its quotes and its escapes.
    #[track_caller]
    pub fn search_sent(mut self, json_text: &str) -> Members {
        assert!(
            matches!(json(json_text), Value::String(_)),
            "{json_text} is no JSON text of a string"
        );
        self.search = Some(Search::Sent(json_text.to_owned()));
        self
    }

    /// `limit n`.
    pub fn limit(mut self, entries: u32) -> Members {
        self.limit = Some(entries);
        self
    }

    /// `max_bytes n`.
    pub fn max_bytes(mut self, bytes: u32) -> Members {
        self.max_bytes = Some(bytes);
        self
    }

    /// The members as the test cases write them, for a failure message.
    pub fn show(&self) -> String {
        let mut parts = Vec::new();
        if let Some(attempt) = self.attempt {
            parts.push(format!("attempt {attempt}"));
        }
        if let Some(after) = self.after {
            parts.push(format!("after {after}"));
        }
        match &self.search {
            Some(Search::Text(text)) => parts.push(format!("search {text:?}")),
            Some(Search::Sent(text)) => parts.push(format!("search {text}")),
            None => {}
        }
        if let Some(limit) = self.limit {
            parts.push(format!("limit {limit}"));
        }
        if let Some(max_bytes) = self.max_bytes {
            parts.push(format!("max_bytes {max_bytes}"));
        }
        if parts.is_empty() {
            "no member".to_owned()
        } else {
            parts.join(", ")
        }
    }
}

/// The body of `log(uid, a, step; members)`: `{"space":…,"workflow":…,"run_id":…,"step":…}` of
/// the address and the step key, and after them the members, in this order: `attempt` as a
/// number, `after` as a text of digits, `search` as a text that `serde_json` wrote, `limit` and
/// `max_bytes` as numbers.
pub fn log_body(address: &RunRef, step_key: &str, members: &Members) -> String {
    let mut body = format!(
        r#"{{"space":"{}","workflow":"{}","run_id":"{}","step":"{step_key}""#,
        address.space, address.workflow, address.run_id
    );
    if let Some(attempt) = members.attempt {
        body.push_str(&format!(r#","attempt":{attempt}"#));
    }
    if let Some(after) = members.after {
        body.push_str(&format!(r#","after":"{after}""#));
    }
    match &members.search {
        Some(Search::Text(text)) => {
            body.push_str(&format!(r#","search":{}"#, Value::from(text.as_str())));
        }
        Some(Search::Sent(text)) => body.push_str(&format!(r#","search":{text}"#)),
        None => {}
    }
    if let Some(limit) = members.limit {
        body.push_str(&format!(r#","limit":{limit}"#));
    }
    if let Some(max_bytes) = members.max_bytes {
        body.push_str(&format!(r#","max_bytes":{max_bytes}"#));
    }
    body.push('}');
    body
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
/// cases 1 to 40 wait for nothing (LG4), so a pending future is a failure and no test can
/// hang.
#[track_caller]
pub fn now<F: Future>(what: &str, future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    match future.as_mut().poll(&mut context) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("{what} was not complete at its first poll (LG4)"),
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

/// The answer of `run_log` as its type. The answer must have the status 200.
#[track_caller]
pub fn read(what: &str, answer: &Answer) -> RunLogResponse {
    assert_eq!(answer.0, 200, "{what}: the answer is {}", show(answer));
    match decode_response::<RunLogRequest>(answer.0, &answer.1) {
        Ok(response) => response,
        Err(error) => panic!(
            "{what}: the answer is no answer of run_log: {error}: {}",
            show(answer)
        ),
    }
}

/// What `log` of the test cases holds of every answer of `run_log`. The status is one of 200,
/// 400, 401, 404, 413 and 422 (specification, 5.7). And an answer with the status 200 keeps
/// the limits of its request (LT2), with `budget = LogBudget::of(&request)` and `bytes` the
/// sum of `log_entry_bytes` of its entries: it has at most `budget.limit()` entries; `bytes`
/// is at most `budget.max_bytes()`, or the answer has one entry; and the body has at most
/// `6 × bytes + 128` bytes.
#[track_caller]
pub fn checked(what: &str, body: &str, answer: Answer) -> Answer {
    assert!(
        STATUSES.contains(&answer.0),
        "{what}: run_log has no answer with this status (5.7): {}",
        show(&answer)
    );
    if answer.0 != 200 {
        return answer;
    }
    let request = match decode_request::<RunLogRequest>(body.as_bytes()) {
        Ok(request) => request,
        Err(error) => panic!(
            "{what}: the status is 200 for a body that is no request of run_log ({}): {}",
            error.message,
            show(&answer)
        ),
    };
    let budget = LogBudget::of(&request);
    let response = read(what, &answer);
    let entries = number(response.entries.len());
    assert!(
        entries <= u64::from(budget.limit()),
        "{what}: the answer has {entries} entries, and its request allows {} (LT2): {}",
        budget.limit(),
        show(&answer)
    );
    let bytes: u64 = response
        .entries
        .iter()
        .map(|item| log_entry_bytes(&item.entry))
        .sum();
    assert!(
        bytes <= u64::from(budget.max_bytes()) || entries == 1,
        "{what}: the {entries} entries of the answer have {bytes} bytes, and its request allows {} (LT2)",
        budget.max_bytes()
    );
    let bound = bytes.saturating_mul(6).saturating_add(128);
    assert!(
        number(answer.1.len()) <= bound,
        "{what}: the body has {} bytes, more than the {bound} that {bytes} bytes of entries allow (LT2)",
        answer.1.len()
    );
    answer
}

/// `log(uid, a, step; members)` of the test cases, on this stub.
#[track_caller]
pub fn log_on(
    stub: &Stub,
    uid: u32,
    address: &RunRef,
    step_key: &str,
    members: &Members,
) -> Answer {
    sent_on(stub, uid, &log_body(address, step_key, members))
}

/// `call(uid, "run_log", body)` with what `log` holds of every answer.
#[track_caller]
pub fn sent_on(stub: &Stub, uid: u32, body: &str) -> Answer {
    checked(
        &format!(
            "run_log with the body {:?} by the user id {uid}",
            shorten(body)
        ),
        body,
        call_on(stub, uid, "run_log", body),
    )
}

/// The error of a seed, with its causes, joined by `: `.
pub fn chain(error: &dyn Error) -> String {
    let mut text = error.to_string();
    let mut source = error.source();
    while let Some(cause) = source {
        text.push_str(": ");
        text.push_str(&cause.to_string());
        source = cause.source();
    }
    text
}

/// The clock of `start(seed)`: `ManualClock::new(ts("2026-12-25T03:00:00.000Z"))`.
pub fn clock() -> ManualClock {
    ManualClock::new(ts("2026-12-25T03:00:00.000Z"))
}

/// `Stub::new(seed, clock)` with a clock of its own.
pub fn new_stub(seed: Seed) -> Result<Stub, SeedError> {
    Stub::new(seed, Arc::new(clock()))
}

/// `start(seed)` of the test cases.
pub struct Started {
    /// The clock of the stub; no case moves it.
    pub clock: ManualClock,
    pub stub: Stub,
    /// The seed that the stub was started from.
    pub seed: Seed,
}

/// `start(seed)` of the test cases: a clock and a stub of this seed, which must be accepted.
#[track_caller]
pub fn start(seed: Seed) -> Started {
    let clock = clock();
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

    /// `log(uid, a, step; members)` of the test cases.
    #[track_caller]
    pub fn log(&self, uid: u32, address: &RunRef, step_key: &str, members: Members) -> Answer {
        log_on(&self.stub, uid, address, step_key, &members)
    }

    /// `call(uid, "run_log", body)` for a body that a case writes out, with what `log` holds
    /// of every answer.
    #[track_caller]
    pub fn sent(&self, uid: u32, body: &str) -> Answer {
        sent_on(&self.stub, uid, body)
    }

    /// `log(uid, a, step; members)` for each row, with the outcome that the row expects.
    #[track_caller]
    pub fn rows(&self, uid: u32, address: &RunRef, step_key: &str, rows: Vec<(Members, Outcome)>) {
        for (members, outcome) in rows {
            let what = format!(
                "log({uid}, {}, {step_key}; {})",
                short(address),
                members.show()
            );
            assert_outcome(&what, &self.log(uid, address, step_key, members), &outcome);
        }
    }

    /// `follow(uid, a, step, n; members)` of the test cases: `log(uid, a, step; attempt n,
    /// after 0, members)`, and then the same request with `after` set to the `next` of the
    /// answer before, as long as that answer has `more` true.
    ///
    /// It fails when an answer is not 200; when a `next` is below the `after` that was sent;
    /// when `more` is true and `next` is not above that `after`; and when it has sent more
    /// than `entries + 1` requests, where `entries` is the number of entries of the log (LF5).
    /// So a stub that never ends a walk fails the test and does not hang it.
    #[track_caller]
    pub fn follow(
        &self,
        uid: u32,
        address: &RunRef,
        step_key: &str,
        attempt: u32,
        members: Members,
        entries: usize,
    ) -> Vec<RunLogResponse> {
        assert!(
            members.attempt.is_none() && members.after.is_none(),
            "follow sets attempt and after itself: {}",
            members.show()
        );
        let shown = members.show();
        let bound = entries + 1;
        let mut answers = Vec::new();
        let mut after = 0;
        loop {
            assert!(
                answers.len() < bound,
                "the walk of {} with {shown} has not ended after {bound} requests, and its log has {entries} entries (LF5)",
                short(address)
            );
            let request = members.clone().attempt(attempt).after(after);
            let what = format!(
                "the request number {} of the walk of {}: {}",
                answers.len() + 1,
                short(address),
                request.show()
            );
            let response = read(&what, &self.log(uid, address, step_key, request));
            let next = response.next.get();
            assert!(
                next >= after,
                "{what}: the next {next} is below the after that was sent (LF5)"
            );
            assert!(
                !response.more || next > after,
                "{what}: more is true and the next {next} is not above the after that was sent (LF3)"
            );
            let more = response.more;
            answers.push(response);
            if !more {
                break;
            }
            after = next;
        }
        answers
    }

    /// `stub.set_run(run)`, which must be `Ok(())`, with what LS7 says of it: afterwards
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

// ---------------------------------------------------------------------------------------
// A refused seed
// ---------------------------------------------------------------------------------------

/// “Refused with `c`” of the test cases, as far as every case shares it: the result of
/// `Stub::new` or of `set_run` is `Err(SeedError::RunLog { space, workflow, run_id, source })`
/// with the three names of this address, and `std::error::Error::source()` of the error is
/// present with the text of `source`. `source()` of the cause is present for `Entry`, where it
/// is the `LogEncodeError`, and absent for `SecondNote` and for `End` (5.3). It returns the
/// cause, which the case compares.
#[track_caller]
pub fn refused_log<T>(what: &str, result: Result<T, SeedError>, address: &RunRef) -> SeedLogError {
    let error = match result {
        Ok(_) => panic!("{what}: the log is accepted"),
        Err(error) => error,
    };
    let cause = match &error {
        SeedError::RunLog {
            space: found_space,
            workflow: found_workflow,
            run_id: found_run_id,
            source,
        } => {
            assert_eq!(
                (found_space, found_workflow, found_run_id),
                (&address.space, &address.workflow, &address.run_id),
                "{what}: the error names another run: {}",
                chain(&error)
            );
            let cause: &SeedLogError = source;
            cause.clone()
        }
        other => panic!("{what}: not RunLog: {}", chain(other)),
    };
    let Some(reported) = error.source() else {
        panic!("{what}: the error has no source(): {error}");
    };
    assert_eq!(
        reported.to_string(),
        cause.to_string(),
        "{what}: source() of the error is not its member source"
    );
    // The cause of the cause: the error of `encode` for `Entry`, and nothing for the others.
    match &cause {
        SeedLogError::Entry { source, .. } => {
            let Some(deeper) = cause.source() else {
                panic!("{what}: the cause has no source(): {cause}");
            };
            assert_eq!(
                deeper.downcast_ref::<LogEncodeError>(),
                Some(source),
                "{what}: source() of the cause is not the error of encode"
            );
        }
        other => assert!(
            other.source().is_none(),
            "{what}: the cause has a source(): {other:?}"
        ),
    }
    cause
}

/// “Refused with `c`” of the test cases, for a cause that the case names whole:
/// `*source == c`.
#[track_caller]
pub fn assert_refused_with<T>(
    what: &str,
    result: Result<T, SeedError>,
    address: &RunRef,
    cause: &SeedLogError,
) {
    let found = refused_log(what, result, address);
    assert!(
        &found == cause,
        "{what}:\n  refused with {found:?}\n  expected     {cause:?}"
    );
}

/// `Stub::new`, with a clock of its own, accepts this seed.
#[track_caller]
pub fn assert_accepted(what: &str, seed: Seed) {
    if let Err(error) = new_stub(seed) {
        panic!("{what} is refused: {}", chain(&error));
    }
}

// ---------------------------------------------------------------------------------------
// Expected answers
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

/// A value of a builder, written as JSON, equals the value of this text of the test cases.
#[track_caller]
pub fn assert_doc<T: Serialize + ?Sized>(what: &str, value: &T, text: &str) {
    let (found, expected) = (doc(value), json(text));
    assert!(
        found == expected,
        "{what}:\n  the value is {found}\n  expected     {expected}"
    );
}

/// An entry of an answer with its position: `e1@0` of the test cases.
pub type Item = (Entry, u64);

/// `[e1@0, e2@45]` of the test cases: the entries of `seeds`, each with its position as a
/// number of `test-cases.md`.
macro_rules! items {
    ($($entry:ident @ $position:expr),* $(,)?) => {
        vec![$(($crate::seeds::$entry(), $position)),*]
    };
}
pub(crate) use items;

/// `{"position":"<p>","entry":J(x)}`: an entry of an answer, as JSON.
pub fn item_json(item: &Item) -> Value {
    let mut object = serde_json::Map::new();
    object.insert("position".to_owned(), Value::from(item.1.to_string()));
    object.insert("entry".to_owned(), item.0.j());
    Value::Object(object)
}

/// The entries of an answer, as JSON.
pub fn items_json(items: &[Item]) -> Vec<Value> {
    items.iter().map(item_json).collect()
}

/// “→ `[e1@0, e2@45]`, next 97, more” of the test cases: the body of an answer with the
/// status 200, as the case writes it.
#[derive(Debug, Clone)]
pub struct Expected {
    attempt: u32,
    items: Vec<Item>,
    next: u64,
    more: bool,
    ended: bool,
}

/// “→ `[…]`, next `n`, no more”: `attempt` is 1 and `ended` is false unless the case says
/// “attempt 2” or “ended”.
pub fn got(items: Vec<Item>, next: u64) -> Expected {
    Expected {
        attempt: 1,
        items,
        next,
        more: false,
        ended: false,
    }
}

impl Expected {
    /// “more”.
    pub fn more(mut self) -> Expected {
        self.more = true;
        self
    }

    /// “ended”.
    pub fn ended(mut self) -> Expected {
        self.ended = true;
        self
    }

    /// “attempt `n`”.
    pub fn attempt(mut self, number: u32) -> Expected {
        self.attempt = number;
        self
    }

    /// `{"attempt":…,"entries":[{"position":"…","entry":J(…)},…],"next":"…","more":…,"ended":…}`.
    pub fn json(&self) -> Value {
        let mut object = serde_json::Map::new();
        object.insert("attempt".to_owned(), Value::from(self.attempt));
        object.insert("entries".to_owned(), Value::Array(items_json(&self.items)));
        object.insert("next".to_owned(), Value::from(self.next.to_string()));
        object.insert("more".to_owned(), Value::from(self.more));
        object.insert("ended".to_owned(), Value::from(self.ended));
        Value::Object(object)
    }

    /// The answer as the test cases write it, for a failure message.
    pub fn show(&self) -> String {
        let entries: Vec<String> = self
            .items
            .iter()
            .map(|(entry, position)| format!("{}@{position}", entry.name))
            .collect();
        format!(
            "[{}], next {}, {}, attempt {}{}",
            shorten(&entries.join(", ")),
            self.next,
            if self.more { "more" } else { "no more" },
            self.attempt,
            if self.ended { ", ended" } else { "" }
        )
    }
}

/// What a row of a table of the test cases expects of an answer.
#[derive(Debug, Clone)]
pub enum Outcome {
    /// The status 200 and this body, compared as JSON.
    Entries(Expected),
    /// “→ not found naming `v`”.
    NotFound(String),
    /// “→ invalid naming `v`”.
    Invalid(String),
    /// Exactly this status and these bytes: `no_user`, `no_space` or `refused`.
    Is(Answer),
}

impl From<Expected> for Outcome {
    fn from(expected: Expected) -> Outcome {
        Outcome::Entries(expected)
    }
}

/// “→ `[…]`, next `n`, no more” as the outcome of a row.
pub fn ok(items: Vec<Item>, next: u64) -> Outcome {
    got(items, next).into()
}

/// “→ not found naming `v`” as the outcome of a row.
pub fn not_found(value: impl Into<String>) -> Outcome {
    Outcome::NotFound(value.into())
}

/// “→ invalid naming the digits of `p`” as the outcome of a row.
pub fn invalid(position: u64) -> Outcome {
    Outcome::Invalid(position.to_string())
}

/// The answer is what the row expects.
#[track_caller]
pub fn assert_outcome(what: &str, answer: &Answer, outcome: &Outcome) {
    match outcome {
        Outcome::Entries(expected) => assert_log(what, answer, expected),
        Outcome::NotFound(value) => assert_not_found_naming(what, answer, value),
        Outcome::Invalid(value) => assert_invalid_naming(what, answer, value),
        Outcome::Is(expected) => assert_is(what, answer, expected),
    }
}

/// The answer is exactly this pair: the status and the bytes.
#[track_caller]
pub fn assert_is(what: &str, answer: &Answer, expected: &Answer) {
    assert!(
        answer == expected,
        "{what}:\n  the answer is {}\n  expected      {}",
        show(answer),
        show(expected)
    );
}

/// “→ 200 exactly `X`” of the test cases: the status 200 and the bytes of the text.
#[track_caller]
pub fn assert_exactly(what: &str, answer: &Answer, body: &str) {
    assert_is(what, answer, &(200, body.as_bytes().to_vec()));
}

/// The body of an answer with the status 200, read as JSON.
#[track_caller]
pub fn ok_json(what: &str, answer: &Answer) -> Value {
    assert_eq!(answer.0, 200, "{what}: the answer is {}", show(answer));
    match serde_json::from_slice(&answer.1) {
        Ok(value) => value,
        Err(error) => panic!("{what}: the body is no JSON: {error}: {}", show(answer)),
    }
}

/// “→ `[e1@0, e2@45]`, next 97, more” of the test cases: the status is 200, and the body, read
/// as JSON, equals the value that the case writes (FS4).
#[track_caller]
pub fn assert_log(what: &str, answer: &Answer, expected: &Expected) {
    let found = ok_json(what, answer);
    assert!(
        found == expected.json(),
        "{what}:\n  the answer is {}\n  expected      200 {}",
        show(answer),
        expected.show()
    );
}

/// The entries of the answers of a walk, joined, are these, each once and in order, and the
/// last answer has this `next`.
#[track_caller]
pub fn assert_walk(what: &str, answers: &[RunLogResponse], items: &[Item], next: u64) {
    let found: Vec<Value> = answers
        .iter()
        .flat_map(|answer| answer.entries.iter().map(doc))
        .collect();
    let expected = items_json(items);
    assert!(
        found == expected,
        "{what}:\n  the walk gave {}\n  expected      {}",
        shorten(&Value::Array(found.clone()).to_string()),
        shorten(&Value::Array(expected.clone()).to_string())
    );
    let Some(last) = answers.last() else {
        panic!("{what}: the walk has no answer");
    };
    assert!(!last.more, "{what}: the last answer of the walk has more");
    assert_eq!(
        last.next.get(),
        next,
        "{what}: the next of the last answer of the walk"
    );
}

// ---------------------------------------------------------------------------------------
// The message of an error of the stub: the form, and what it names (FS3)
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

/// The error that an answer holds: the body reads as an `ErrorBody`, and the status is not
/// 200.
#[track_caller]
pub fn error_of(what: &str, answer: &Answer) -> ApiError {
    assert_ne!(answer.0, 200, "{what}: the answer is {}", show(answer));
    match serde_json::from_slice::<ErrorBody>(&answer.1) {
        Ok(body) => body.error,
        Err(error) => panic!("{what}: the body is no error: {error}: {}", show(answer)),
    }
}

/// The answer has this status and this code, `form` holds for its message, and the message
/// contains the text. The message is compared with no text and with no other answer.
#[track_caller]
fn assert_error_naming(what: &str, answer: &Answer, status: u16, code: ErrorCode, value: &str) {
    assert_eq!(answer.0, status, "{what}: the answer is {}", show(answer));
    let error = error_of(what, answer);
    assert_eq!(error.code, code, "{what}: the answer is {}", show(answer));
    assert!(
        form(&error.message),
        "{what}: the message has not the form of a message of an error (013, 5.3): {}",
        show(answer)
    );
    assert!(
        error.message.contains(value),
        "{what}: the message does not name {value}: {}",
        show(answer)
    );
}

/// “→ not found naming `v`” of the test cases: the status is 404, the body reads as an
/// `ErrorBody` whose code is `not_found`, `form` holds for the message, and the message
/// contains the text.
#[track_caller]
pub fn assert_not_found_naming(what: &str, answer: &Answer, value: &str) {
    assert_error_naming(what, answer, 404, ErrorCode::NotFound, value);
}

/// “→ invalid naming `v`” of the test cases: the same with the status 422 and the code
/// `invalid`.
#[track_caller]
pub fn assert_invalid_naming(what: &str, answer: &Answer, value: &str) {
    assert_error_naming(what, answer, 422, ErrorCode::Invalid, value);
}
