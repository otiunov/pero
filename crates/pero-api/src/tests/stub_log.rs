//! Unit tests of `run_log` of the stub engine, task 158-api-stub-run-log: its cases 46 to 51,
//! which hold what the stub only shows (the messages, the logs that a later task may refuse,
//! a typed request that `validate` would refuse, the value of the slack) and what no
//! acceptance case can hold (no read of the clock, no record of the log, the first poll of a
//! typed request). The cases 43, 44 and 45 are in `stub.rs`.
//!
//! They wait for nothing (LU2): a command is polled once and must be complete. No test uses a
//! socket, a file or a runtime, and none calls a helper that waits.

use std::future::Future;
use std::num::NonZeroU32;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Waker};

use log::Level;
use pero_contracts::api::{
    AccessLevel, ApiError, Caller, ErrorCode, Handle, LogItem, ManagedBy, RunLogRequest,
    RunLogResponse, RunRef, command_path, route,
};
use pero_contracts::state::{FailureReason, RunStatus, StepKey, StepStatus};
use pero_contracts::step_log::{LogEncodeError, LogEntry, LogPosition, LogStream};
use pero_contracts::{Clock, Interval, ManualClock, Sleep, SpaceName, Timestamp, WorkflowName};
use serde_json::{Value, json};

use super::{captured, err, t0};
use crate::server::{Commands, Dispatch};
use crate::stub::{
    AttemptSeed, RUN_LOG_SLACK, RunSeed, Seed, SeedError, SeedLogError, StepSeed, Stub,
};

const ALICE: u32 = 1001;

/// The copy of every run: the steps `fetch`, `transform` and `load`, and one hook.
const YL: &str = "format: 1\nname: portal-export\ndefaults:\n  timeout: 10m\nsteps:\n  - id: fetch\n    run: uv run fetch.py\n  - id: transform\n    needs: [fetch]\n    run: uv run transform.py\n  - id: load\n    needs: [transform]\n    run: uv run load.py\non_failure:\n  - run: ./quarantine_files.sh\n";

/// The run id of `ro()` and of `rs()`, and the one of `rr()`.
const RO_ID: &str = "2026-12-10T03-00-00Z_k7f2";
const RR_ID: &str = "2026-12-10T04-00-00Z_r2r2";

fn space(name: &str) -> SpaceName {
    SpaceName::new(name).unwrap()
}

fn workflow(name: &str) -> WorkflowName {
    WorkflowName::new(name).unwrap()
}

fn ts(text: &str) -> Timestamp {
    text.parse().unwrap()
}

/// A time of the day of the runs.
fn at(time: &str) -> Timestamp {
    ts(&format!("2026-12-10T{time}Z"))
}

fn key(text: &str) -> StepKey {
    text.parse().unwrap()
}

fn addr(space_name: &str, run_id: &str) -> RunRef {
    RunRef {
        space: space(space_name),
        workflow: workflow("portal-export"),
        run_id: run_id.parse().unwrap(),
    }
}

/// The run of `one`.
fn ro() -> RunRef {
    addr("team", RO_ID)
}

/// A rerun, in `steps()`.
fn rr() -> RunRef {
    addr("team", RR_ID)
}

/// A run of `sandbox` with the run id of `ro()`.
fn rs() -> RunRef {
    addr("sandbox", RO_ID)
}

/// An address that no seed has, and one that `steps()` seeds as unusable.
fn none() -> RunRef {
    addr("team", "2026-12-07T03-00-00Z_none")
}

fn dead() -> RunRef {
    addr("team", "2026-12-08T03-00-00Z_dead")
}

fn day() -> Interval {
    Interval::new(
        ts("2026-12-09T03:00:00.000Z"),
        ts("2026-12-10T03:00:00.000Z"),
    )
    .unwrap()
}

/// `alice` is a member of `team` and sees nothing of `sandbox`.
fn users() -> Seed {
    let (team, sandbox) = (space("team"), space("sandbox"));
    Seed::new()
        .user(ALICE, "alice")
        .user(1003, "carol")
        .administrator("carol")
        .space(&team, ManagedBy::Folder)
        .space(&sandbox, ManagedBy::Api)
        .grant(&team, "alice", AccessLevel::Member)
}

/// The attempt `A` of the test cases, without an entry.
fn a() -> AttemptSeed {
    AttemptSeed::new(1, at("03:00:02.000"))
}

fn done(attempt: AttemptSeed) -> AttemptSeed {
    attempt.ended_at(at("03:00:07.000")).exit_code(0)
}

/// The run of `ro()` with this attempt of `fetch`, which has not ended.
fn run_of(attempt: AttemptSeed) -> RunSeed {
    RunSeed::new(&ro(), 7, YL, RunStatus::Running, day())
        .manual("alice")
        .step(StepSeed::new(key("fetch"), StepStatus::Running).attempt(attempt))
}

fn one(attempt: AttemptSeed) -> Seed {
    users().run(run_of(attempt))
}

/// The entries of 015, section 7, by their names in the test cases.
fn e1(attempt: AttemptSeed) -> AttemptSeed {
    attempt.line(at("03:00:02.500"), LogStream::Out, "fetching page 1")
}

fn e2(attempt: AttemptSeed) -> AttemptSeed {
    attempt.line(at("03:00:02.731"), LogStream::Err, "warning: slow response")
}

fn e3(attempt: AttemptSeed) -> AttemptSeed {
    attempt.line(at("03:00:03.004"), LogStream::Out, "done")
}

fn e4(attempt: AttemptSeed) -> AttemptSeed {
    attempt.line(at("03:00:04.000"), LogStream::Out, "fetching page 2")
}

fn e5(attempt: AttemptSeed) -> AttemptSeed {
    attempt.continued(at("03:00:04.250"), LogStream::Out, " (retry)")
}

/// The log `E2`: five entries at the positions 0, 45, 97, 131 and 176, and the end 214.
fn log_e2(attempt: AttemptSeed) -> AttemptSeed {
    e5(e4(e3(e2(e1(attempt)))))
}

/// The entry `q`, 34 bytes, `count` times, and then the entry `n`, 36 bytes.
fn ticks_and_needle(count: usize) -> AttemptSeed {
    let mut attempt = a();
    for _ in 0..count {
        attempt = attempt.line(at("03:00:02.000"), LogStream::Out, "tick");
    }
    attempt.line(at("03:00:02.000"), LogStream::Out, "needle")
}

/// The seed `STEPS` of the test cases: a rerun whose step `fetch` is reused and whose step
/// `transform` is at its second attempt, a run of `sandbox`, and an unusable address.
fn steps() -> Seed {
    let rerun = RunSeed::new(&rr(), 7, YL, RunStatus::Running, day())
        .step(StepSeed::new(key("fetch"), StepStatus::Reused).reused_from(&ro().run_id))
        .step(
            StepSeed::new(key("transform"), StepStatus::Running)
                .attempt(
                    AttemptSeed::new(1, at("04:00:01.000"))
                        .ended_at(at("04:00:03.000"))
                        .exit_code(3)
                        .reason(FailureReason::ExitCode)
                        .line(at("04:00:01.200"), LogStream::Out, "transform started")
                        .line(
                            at("04:00:02.900"),
                            LogStream::Err,
                            "error: connection reset",
                        ),
                )
                .attempt(AttemptSeed::new(2, at("04:01:03.000")).line(
                    at("04:01:03.100"),
                    LogStream::Out,
                    "transform started",
                )),
        );
    let hidden = RunSeed::new(&rs(), 1, YL, RunStatus::Running, day()).step(
        StepSeed::new(key("fetch"), StepStatus::Running).attempt(a().line(
            at("03:00:02.500"),
            LogStream::Out,
            "sandbox run",
        )),
    );
    users().run(rerun).run(hidden).unusable_run(&dead())
}

fn start(seed: Seed) -> Stub {
    Stub::new(seed, Arc::new(ManualClock::new(t0()))).unwrap()
}

/// The value of a future that must be complete at its first poll (LG4).
fn at_once<F: Future>(what: &str, future: F) -> F::Output {
    let future = pin!(future);
    match future.poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("{what} waits"),
    }
}

/// The body of a request of `run_log`: the address, the step and the other members.
fn body(run: &RunRef, step: &str, members: Value) -> String {
    let mut body = json!({
        "space": run.space,
        "workflow": run.workflow,
        "run_id": run.run_id,
        "step": step,
    });
    if let (Value::Object(body), Value::Object(members)) = (&mut body, members) {
        body.extend(members);
    }
    body.to_string()
}

/// The answer of `run_log` through the dispatch, at the first poll.
fn log(stub: &Stub, run: &RunRef, step: &str, members: Value) -> (u16, Vec<u8>) {
    let info = route("POST", &command_path("run_log")).unwrap();
    let commands = Commands::new(stub.clone());
    let caller = Caller::Local { uid: ALICE };
    let body = body(run, step, members);
    at_once("run_log", commands.dispatch(info, &caller, body.as_bytes()))
}

/// The answer of `run_log`, which must be 200, as a JSON value.
fn answer(stub: &Stub, run: &RunRef, step: &str, members: Value) -> Value {
    let (status, bytes) = log(stub, run, step, members);
    assert_eq!(status, 200, "{}", String::from_utf8_lossy(&bytes));
    serde_json::from_slice(&bytes).unwrap()
}

/// A typed request for the log of a step, with no other member.
fn typed(run: &RunRef, step: &str) -> RunLogRequest {
    RunLogRequest {
        space: run.space.clone(),
        workflow: run.workflow.clone(),
        run_id: run.run_id.clone(),
        step: key(step),
        attempt: None,
        after: None,
        search: None,
        limit: None,
        max_bytes: None,
    }
}

/// The answer of a typed request through `Handle::handle`, at the first poll.
fn handle(stub: &Stub, request: RunLogRequest) -> Result<RunLogResponse, ApiError> {
    let caller = Caller::Local { uid: ALICE };
    at_once("run_log", stub.handle(&caller, request))
}

/// The entries of an answer with their positions, as JSON: the expected `entries`.
fn items(entries: &[LogEntry], positions: &[u64]) -> Value {
    assert_eq!(entries.len(), positions.len());
    let items: Vec<LogItem> = entries
        .iter()
        .zip(positions)
        .map(|(entry, position)| LogItem {
            position: LogPosition::new(*position),
            entry: entry.clone(),
        })
        .collect();
    serde_json::to_value(items).unwrap()
}

/// Case 46 (5.6, D10): the five messages that the stub writes for `run_log`, the message of
/// 151 for an address without a run, and the text of the access crate for a space that the
/// caller does not see.
#[test]
fn the_messages_of_the_command_are_those_of_the_stub() {
    let stub = start(steps());
    let not_found = |message: &str| err(ErrorCode::NotFound, message);

    assert_eq!(
        log(&stub, &rr(), "load", json!({})),
        not_found("the step load of the run 2026-12-10T04-00-00Z_r2r2 has no state")
    );
    assert_eq!(
        log(&stub, &rr(), "transform", json!({"attempt": 3})),
        not_found("the step transform of the run 2026-12-10T04-00-00Z_r2r2 has no attempt 3")
    );
    // The reused step has a state and no attempt, and `reused_from` is not followed.
    assert_eq!(
        log(&stub, &rr(), "fetch", json!({})),
        not_found("the step fetch of the run 2026-12-10T04-00-00Z_r2r2 has no attempt")
    );
    assert_eq!(
        log(
            &stub,
            &rr(),
            "transform",
            json!({"attempt": 1, "after": "7"})
        ),
        err(
            ErrorCode::Invalid,
            "7 is not a position of the log of the attempt 1 of the step transform of the run 2026-12-10T04-00-00Z_r2r2"
        )
    );
    // An address that the seed does not have, and an unusable one: the message of 151, 5.5.
    assert_eq!(
        log(&stub, &none(), "fetch", json!({})),
        not_found(
            "the workflow portal-export of the space team has no run 2026-12-07T03-00-00Z_none"
        )
    );
    assert_eq!(
        log(&stub, &dead(), "fetch", json!({})),
        not_found(
            "the workflow portal-export of the space team has no run 2026-12-08T03-00-00Z_dead"
        )
    );
    // The space comes first, with the text of 140, for a run that exists there.
    assert_eq!(
        log(&stub, &rs(), "fetch", json!({})),
        not_found("no space sandbox is visible to the caller")
    );
    assert_eq!(stub.snapshot(), steps());

    // The missing log of an attempt that has ended, also with a position and a search.
    let seed = users().run(run_of(done(e1(a()).without_log())));
    let stub = start(seed.clone());
    let missing = not_found(
        "the attempt 1 of the step fetch of the run 2026-12-10T03-00-00Z_k7f2 has ended and has no log",
    );
    assert_eq!(log(&stub, &ro(), "fetch", json!({})), missing);
    assert_eq!(
        log(
            &stub,
            &ro(),
            "fetch",
            json!({"attempt": 1, "after": "5", "search": "page"})
        ),
        missing
    );
    assert_eq!(stub.snapshot(), seed);
}

/// Case 47 (LS5): logs that no wrapper writes today are accepted and answered as stated. The
/// first three stand under the promise of 5.8; the two last are of the list that a later
/// task may refuse.
#[test]
fn a_log_that_no_wrapper_would_write_is_accepted_and_answered_as_stated() {
    // Two lines whose times go back.
    let back = e1(e3(a()));
    let stub = start(one(back.clone()));
    assert_eq!(
        answer(&stub, &ro(), "fetch", json!({})),
        json!({
            "attempt": 1,
            "entries": items(back.log().unwrap(), &[0, 34]),
            "next": "79",
            "more": false,
            "ended": false,
        })
    );

    // A line before the start of its attempt.
    let early = a().line(at("03:00:01.000"), LogStream::Out, "early");
    let stub = start(one(early.clone()));
    assert_eq!(
        answer(&stub, &ro(), "fetch", json!({})),
        json!({
            "attempt": 1,
            "entries": items(early.log().unwrap(), &[0]),
            "next": "35",
            "more": false,
            "ended": false,
        })
    );

    // A log of a command of a notification.
    let copy = format!("{YL}notify:\n  failed:\n    - run: ./notify_slack.sh\n");
    let told = done(a()).line(at("03:00:06.500"), LogStream::Out, "told the channel");
    let run = RunSeed::new(&ro(), 7, copy, RunStatus::Failed, day())
        .step(StepSeed::new(key("notify_failed.0"), StepStatus::Success).attempt(told.clone()));
    let stub = start(users().run(run));
    assert_eq!(
        answer(&stub, &ro(), "notify_failed.0", json!({})),
        json!({
            "attempt": 1,
            "entries": items(told.log().unwrap(), &[0]),
            "next": "46",
            "more": false,
            "ended": true,
        })
    );

    // Of the list of LS5: an entry with `continued` that nothing precedes.
    let alone = e5(a());
    let stub = start(one(alone.clone()));
    assert_eq!(
        answer(&stub, &ro(), "fetch", json!({})),
        json!({
            "attempt": 1,
            "entries": items(alone.log().unwrap(), &[0]),
            "next": "38",
            "more": false,
            "ended": false,
        })
    );

    // Of the list of LS5: a note of 1 byte in 2 lines. The entry after it has the position 46.
    let thin = e4(e1(a()).gap(at("03:00:05.100"), 1, 2));
    let stub = start(one(thin.clone()));
    assert_eq!(
        answer(&stub, &ro(), "fetch", json!({})),
        json!({
            "attempt": 1,
            "entries": items(thin.log().unwrap(), &[0, 45, 46]),
            "next": "91",
            "more": false,
            "ended": false,
        })
    );
    // The one position inside that dropped middle does not exist: 46 is the next entry.
    assert_eq!(
        answer(&stub, &ro(), "fetch", json!({"attempt": 1, "after": "46"})),
        json!({
            "attempt": 1,
            "entries": items(&thin.log().unwrap()[2..], &[46]),
            "next": "91",
            "more": false,
            "ended": false,
        })
    );
}

/// A clock that no code may read.
struct NoClock;

impl Clock for NoClock {
    fn now(&self) -> Timestamp {
        panic!("the clock is read")
    }

    fn sleep_until(&self, _deadline: Timestamp) -> Sleep {
        panic!("the clock is asked to wait")
    }

    fn sleep(&self, _duration: pero_contracts::Duration) -> Sleep {
        panic!("the clock is asked to wait")
    }
}

/// Case 48 (LG5, D9): the check of a log, `set_run` and every kind of answer of `run_log`
/// complete with a clock that panics when it is read, and write no record to the log.
#[test]
fn the_log_of_the_stub_reads_no_clock_and_writes_no_record() {
    captured::start();
    let slack = usize::try_from(RUN_LOG_SLACK).unwrap();
    let seed = steps().run(run_of(log_e2(a())));
    let stub = Stub::new(seed.clone(), Arc::new(NoClock)).unwrap();
    assert_eq!(stub.snapshot(), seed);

    // A tail, a forward read that ends, and one that a limit refuses.
    let tail = answer(&stub, &ro(), "fetch", json!({}));
    assert_eq!(
        (&tail["next"], &tail["more"]),
        (&json!("214"), &json!(false))
    );
    let ends = answer(&stub, &ro(), "fetch", json!({"attempt": 1, "after": "97"}));
    assert_eq!(
        (&ends["next"], &ends["more"]),
        (&json!("214"), &json!(false))
    );
    let refused = answer(
        &stub,
        &ro(),
        "fetch",
        json!({"attempt": 1, "after": "0", "limit": 2}),
    );
    assert_eq!(
        (&refused["next"], &refused["more"]),
        (&json!("97"), &json!(true))
    );

    // `set_run`, accepted: a log that a search of the limit 1 is cut for.
    stub.set_run(run_of(ticks_and_needle(slack + 2))).unwrap();
    let cut = answer(
        &stub,
        &ro(),
        "fetch",
        json!({"attempt": 1, "after": "0", "search": "needle", "limit": 1}),
    );
    assert_eq!(cut["entries"], json!([]));
    assert_eq!(cut["more"], json!(true));

    // `set_run`, refused by step 8: nothing changes.
    let before = stub.snapshot();
    let second = e1(a())
        .gap(at("03:00:05.100"), 86, 2)
        .gap(at("03:00:06.100"), 45, 1);
    match stub.set_run(run_of(second)) {
        Err(SeedError::RunLog { source, .. }) => assert_eq!(
            *source,
            SeedLogError::SecondNote {
                step: key("fetch"),
                attempt: 1,
                index: 2,
            }
        ),
        other => panic!("the log is not refused as a second note: {other:?}"),
    }
    assert_eq!(stub.snapshot(), before);

    // A `not_found` of each of the four kinds, and an `invalid`.
    stub.set_run(run_of(done(a().without_log()))).unwrap();
    for (run, step, members, status) in [
        (none(), "fetch", json!({}), 404),
        (rr(), "load", json!({}), 404),
        (rr(), "transform", json!({"attempt": 3}), 404),
        (ro(), "fetch", json!({}), 404),
        (rr(), "transform", json!({"attempt": 1, "after": "7"}), 422),
    ] {
        assert_eq!(log(&stub, &run, step, members).0, status, "{step}");
    }

    // A seed whose log step 8 refuses, with the same clock.
    let bad = a().line(at("03:00:03.000"), LogStream::Out, "two\nlines");
    match Stub::new(one(bad), Arc::new(NoClock)) {
        Err(SeedError::RunLog { source, .. }) => assert_eq!(
            *source,
            SeedLogError::Entry {
                step: key("fetch"),
                attempt: 1,
                index: 0,
                source: LogEncodeError::LineFeed { index: 3 },
            }
        ),
        other => panic!("the log is not refused for its entry: {other:?}"),
    }

    for level in [
        Level::Error,
        Level::Warn,
        Level::Info,
        Level::Debug,
        Level::Trace,
    ] {
        assert_eq!(captured::at(level), Vec::<String>::new(), "{level}");
    }
}

/// Case 49 (5.1, LF2, D6): the value of the slack, which no acceptance case writes, and the
/// window for the largest limit, without an overflow.
#[test]
fn the_slack_is_two_and_the_window_of_the_largest_limit_does_not_overflow() {
    assert_eq!(RUN_LOG_SLACK, 2);
    let search = |stub: &Stub, limit: u32| {
        log(
            stub,
            &ro(),
            "fetch",
            json!({"attempt": 1, "after": "0", "search": "needle", "limit": limit}),
        )
    };
    let needle = |count: usize| ticks_and_needle(count).log().unwrap()[count..].to_vec();

    // The window of the limit 1 is 4: four lines are passed over, and the fifth is left.
    let stub = start(one(ticks_and_needle(4)));
    let (status, bytes) = search(&stub, 1);
    assert_eq!(status, 200);
    assert_eq!(
        String::from_utf8(bytes).unwrap(),
        r#"{"attempt":1,"entries":[],"next":"136","more":true,"ended":false}"#
    );
    // One line less, and the search comes to the line that it looks for.
    let stub = start(one(ticks_and_needle(3)));
    let (status, bytes) = search(&stub, 1);
    assert_eq!(status, 200);
    assert_eq!(
        serde_json::from_slice::<Value>(&bytes).unwrap(),
        json!({
            "attempt": 1,
            "entries": items(&needle(3), &[102]),
            "next": "138",
            "more": false,
            "ended": false,
        })
    );

    // The largest limit of a request is read as 1000, so the window is 1003.
    let stub = start(one(ticks_and_needle(1003)));
    let (status, bytes) = search(&stub, u32::MAX);
    assert_eq!(status, 200);
    assert_eq!(
        serde_json::from_slice::<Value>(&bytes).unwrap(),
        json!({"attempt": 1, "entries": [], "next": "34102", "more": true, "ended": false})
    );
    let stub = start(one(ticks_and_needle(1002)));
    let (status, bytes) = search(&stub, u32::MAX);
    assert_eq!(status, 200);
    assert_eq!(
        serde_json::from_slice::<Value>(&bytes).unwrap(),
        json!({
            "attempt": 1,
            "entries": items(&needle(1002), &[34068]),
            "next": "34104",
            "more": false,
            "ended": false,
        })
    );
}

/// Case 50 (LW1, D11): a typed request that `validate` would refuse is read as the store
/// reads it. `after` without `attempt` is a position of the log of the latest attempt, and
/// an empty search is no search: it does not find nothing, and it is not cut as a search is.
#[test]
fn a_typed_request_that_validate_refuses_is_read_as_the_store_reads_it() {
    let stub = start(steps());

    // The end of the log of the second attempt of `transform` is 47; the first ends at 100.
    let at_end = RunLogRequest {
        after: Some(LogPosition::new(47)),
        ..typed(&rr(), "transform")
    };
    assert_eq!(
        handle(&stub, at_end),
        Ok(RunLogResponse {
            attempt: 2,
            entries: Vec::new(),
            next: LogPosition::new(47),
            more: false,
            ended: false,
        })
    );
    let beyond = RunLogRequest {
        after: Some(LogPosition::new(100)),
        ..typed(&rr(), "transform")
    };
    assert_eq!(handle(&stub, beyond).unwrap_err().code, ErrorCode::Invalid);

    // An empty search, in a tail and in a forward read: the answer of the request without it.
    let tail = RunLogRequest {
        attempt: Some(1),
        ..typed(&rr(), "transform")
    };
    let plain = handle(&stub, tail.clone()).unwrap();
    assert_eq!(plain.entries.len(), 2);
    let empty = RunLogRequest {
        search: Some(String::new()),
        ..tail.clone()
    };
    assert_eq!(handle(&stub, empty), Ok(plain));

    let forward = RunLogRequest {
        after: Some(LogPosition::START),
        ..tail
    };
    let plain = handle(&stub, forward.clone()).unwrap();
    assert_eq!(plain.entries.len(), 2);
    assert!(!plain.more);
    let empty = RunLogRequest {
        search: Some(String::new()),
        ..forward
    };
    assert_eq!(handle(&stub, empty), Ok(plain));

    // Through the dispatch the same two requests are no requests of the command.
    assert_eq!(
        log(&stub, &rr(), "transform", json!({"after": "47"})).0,
        400
    );
    assert_eq!(log(&stub, &rr(), "transform", json!({"search": ""})).0, 400);
    assert_eq!(stub.snapshot(), steps());

    // An empty search over a log that a search would be cut for is not cut: every line is
    // offered, so the limit ends the answer, at the entry after the last one that was taken.
    let slack = usize::try_from(RUN_LOG_SLACK).unwrap();
    let stub = start(one(ticks_and_needle(slack + 2)));
    let request = RunLogRequest {
        attempt: Some(1),
        after: Some(LogPosition::START),
        limit: NonZeroU32::new(1),
        ..typed(&ro(), "fetch")
    };
    let plain = handle(&stub, request.clone()).unwrap();
    assert_eq!(plain.entries.len(), 1);
    assert_eq!((plain.next, plain.more), (LogPosition::new(34), true));
    let empty = RunLogRequest {
        search: Some(String::new()),
        ..request
    };
    assert_eq!(handle(&stub, empty), Ok(plain));
}

/// Case 51 (LG4; 154, G5): a typed request is complete at its first poll, with the entries
/// of the seed and their positions, and so is one that is refused.
#[test]
fn a_typed_request_is_answered_at_the_first_poll() {
    let attempt = log_e2(a());
    let stub = start(one(attempt.clone()));
    let entries = attempt
        .log()
        .unwrap()
        .iter()
        .zip([0, 45, 97, 131, 176])
        .map(|(entry, position)| LogItem {
            position: LogPosition::new(position),
            entry: entry.clone(),
        })
        .collect();
    assert_eq!(
        handle(&stub, typed(&ro(), "fetch")),
        Ok(RunLogResponse {
            attempt: 1,
            entries,
            next: LogPosition::new(214),
            more: false,
            ended: false,
        })
    );
    assert_eq!(
        handle(&stub, typed(&none(), "fetch")).unwrap_err().code,
        ErrorCode::NotFound
    );
    assert_eq!(stub.snapshot(), one(attempt));
}
