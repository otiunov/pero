//! Unit tests of the four commands of the stub engine that change a run, task
//! 159-api-stub-run-changes: its cases 43 to 50, which hold what the stub only shows and what
//! the frozen acceptance tests leave open. The cases 40 and 41 are in `stub.rs`, case 42 is in
//! `stub_runs.rs`, and case 51 is case 59 of 151, unchanged in `stub.rs`.
//!
//! They wait for nothing (UT2): a command is polled once and must be complete. No test uses a
//! socket, a file or a runtime, and none calls a helper that waits.

use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, Waker};

use pero_contracts::api::{
    AccessLevel, Caller, ErrorCode, Handle, ManagedBy, RunCancelRequest, RunRef, RunRerunRequest,
    RunResponse, RunResumeRequest, RunStartRequest, RunSummary, command_path, encode_error, route,
};
use pero_contracts::state::{AcceptedWorkflow, RunRequestKind, RunStatus};
use pero_contracts::workflow::{ParamValue, VarName};
use pero_contracts::{
    Clock, ContentHash, Duration, Interval, ManualClock, RunId, Sleep, SpaceName, StepId,
    Timestamp, WorkflowName,
};
use serde_json::{Value, json};

use super::{err, t0};
use crate::server::{Commands, Dispatch};
use crate::stub::{RUN_ID_TRIES, RunSeed, Seed, Stub};

const ALICE: u32 = 1001;
const BOB: u32 = 1002;
const CAROL: u32 = 1003;
const ERIN: u32 = 1005;
/// A user id that no seed of these tests has.
const NOBODY: u32 = 1999;

/// A workflow with a parameter of the type `bool` and one of the type `choice`, two steps and
/// a schedule. It is only seeded, which reads it with `parse` and looks no time zone up.
const YML: &str = "format: 1\nname: portal-export\nparams:\n  full_refresh:\n    type: bool\n    default: false\n  region:\n    type: choice\n    choices: [eu, us]\n    default: eu\nschedule:\n  cron: \"0 3 * * *\"\ndefaults:\n  timeout: 10m\nsteps:\n  - id: fetch\n    run: uv run fetch.py\n  - id: load\n    needs: [fetch]\n    run: uv run load.py\n";

/// A workflow without a parameter and with the default limit: one run, `skip`.
const YM2: &str = "format: 1\nname: adhoc-report\nsteps:\n  - id: report\n    run: uv run report.py\n    timeout: 5m\n";

/// An older text of the same workflow, whose one step the accepted version does not have.
const YM2P: &str = "format: 1\nname: adhoc-report\nsteps:\n  - id: publish\n    run: uv run publish.py\n    timeout: 5m\n";

/// A workflow with a parameter of the type `number` and one of the type `string`.
const YT: &str = "format: 1\nname: typed\nparams:\n  count:\n    type: number\n    default: 10\n  label:\n    type: string\n    default: \"plain\"\nsteps:\n  - id: only\n    run: echo\n    timeout: 1m\n";

/// A workflow with two runs at once and a queue: three places.
const YW: &str = "format: 1\nname: wide\nconcurrency: {max_runs: 2, on_overlap: queue}\nsteps:\n  - id: only\n    run: echo\n    timeout: 1m\n";

/// A text that reads and that layer 1 of a check refuses: its schedule never fires.
const NEVER: &str = "format: 1\nname: never\nschedule:\n  cron: \"0 0 30 2 *\"\nsteps:\n  - id: only\n    run: echo\n    timeout: 1m\n";

fn space(name: &str) -> SpaceName {
    SpaceName::new(name).unwrap()
}

fn workflow(name: &str) -> WorkflowName {
    WorkflowName::new(name).unwrap()
}

fn step(id: &str) -> StepId {
    StepId::new(id).unwrap()
}

fn ts(text: &str) -> Timestamp {
    text.parse().unwrap()
}

/// `t0()` and `n` seconds.
fn t(seconds: u64) -> Timestamp {
    t0().saturating_add(Duration::from_secs(seconds))
}

/// The interval of every seeded run of these tests.
fn old() -> Interval {
    Interval::new(
        ts("2026-12-04T00:00:00.000Z"),
        ts("2026-12-05T00:00:00.000Z"),
    )
    .unwrap()
}

fn addr(space_name: &str, workflow_name: &str, run_id: &str) -> RunRef {
    RunRef {
        space: space(space_name),
        workflow: workflow(workflow_name),
        run_id: run_id.parse().unwrap(),
    }
}

/// The address of a workflow of `sandbox` at the run id of the clock `t0()` and this entropy.
fn at_entropy(workflow_name: &str, entropy: u32) -> RunRef {
    RunRef {
        space: space("sandbox"),
        workflow: workflow(workflow_name),
        run_id: RunId::new(t0(), entropy),
    }
}

/// The record of a workflow whose accepted copy has this text.
fn record(
    space_name: &str,
    name: &str,
    version: u32,
    yaml: &str,
    root: Option<&str>,
) -> AcceptedWorkflow {
    let root = root
        .map(|root| format!(r#","source_root":"{root}""#))
        .unwrap_or_default();
    serde_json::from_str(&format!(
        r#"{{"format":1,"space":"{space_name}","workflow":"{name}","version":{version},"hash":"{}","accepted_at":"2026-12-08T14:00:00.000Z","accepted_by":{{"kind":"user","name":"bob"}},"through":"apply"{root}}}"#,
        ContentHash::of(yaml.as_bytes())
    ))
    .unwrap()
}

/// Two spaces, a parent and its child, four users and four workflows: `alice` is a member of
/// `team` and has no level in `sandbox`; `bob` is a reader of `team` and a member of
/// `sandbox`; `carol` is an administrator; `erin` is a reader of `sandbox`. The record of
/// `adhoc-report` has a source root.
fn base() -> Seed {
    let (team, sandbox) = (space("team"), space("sandbox"));
    Seed::new()
        .user(ALICE, "alice")
        .user(BOB, "bob")
        .user(CAROL, "carol")
        .user(ERIN, "erin")
        .administrator("carol")
        .space(&team, ManagedBy::Folder)
        .grant(&team, "alice", AccessLevel::Member)
        .grant(&team, "bob", AccessLevel::Reader)
        .var(&team, VarName::new("BUCKET").unwrap(), "exports")
        .space(&sandbox, ManagedBy::Api)
        .parent(&sandbox, &team)
        .grant(&sandbox, "bob", AccessLevel::Member)
        .grant(&sandbox, "erin", AccessLevel::Reader)
        .var(&sandbox, VarName::new("NOTE").unwrap(), "")
        .workflow(record("team", "portal-export", 7, YML, None), YML)
        .workflow(
            record("sandbox", "adhoc-report", 3, YM2, Some("/home/bob/reports")),
            YM2,
        )
        .workflow(record("sandbox", "typed", 1, YT, None), YT)
        .workflow(record("sandbox", "wide", 1, YW, None), YW)
}

/// A seeded run of a workflow of `sandbox` with this status, started by `bob`: the run
/// number `k` of its workflow. A finished one has an end.
fn seeded(workflow_name: &str, yaml: &str, k: u32, status: RunStatus) -> RunSeed {
    let address = addr(
        "sandbox",
        workflow_name,
        &format!("2026-12-20T00-00-0{k}Z_unit"),
    );
    let run = RunSeed::new(&address, 1, yaml, status, old()).manual("bob");
    if status.is_finished() {
        run.ended_at(ts("2026-12-20T01:00:00.000Z"))
    } else {
        run
    }
}

/// The run that a start of `bob` creates in `sandbox` at this address and this moment, for a
/// workflow without parameters: built through the builders, with the variables of the space.
fn created(address: &RunRef, version: u32, yaml: &str, now: Timestamp) -> RunSeed {
    RunSeed::new(
        address,
        version,
        yaml,
        RunStatus::Queued,
        Interval::new(now, now).unwrap(),
    )
    .manual("bob")
    .started_at(now)
    .var("BUCKET", "exports")
    .var("NOTE", "")
}

fn start(seed: Seed) -> Stub {
    Stub::new(seed, Arc::new(ManualClock::new(t0()))).unwrap()
}

/// A stub with a clock that the test moves.
fn started(seed: Seed) -> (Stub, ManualClock) {
    let clock = ManualClock::new(t0());
    let stub = Stub::new(seed, Arc::new(clock.clone())).unwrap();
    (stub, clock)
}

/// The value of a future that must be complete at its first poll (CG4).
fn at_once<F: Future>(what: &str, future: F) -> F::Output {
    let future = pin!(future);
    match future.poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("{what} waits"),
    }
}

/// The answer of a command through the dispatch, at the first poll.
fn call(stub: &Stub, uid: u32, name: &str, body: &Value) -> (u16, Vec<u8>) {
    let info = route("POST", &command_path(name)).unwrap();
    let commands = Commands::new(stub.clone());
    let caller = Caller::Local { uid };
    let body = body.to_string();
    at_once(name, commands.dispatch(info, &caller, body.as_bytes()))
}

fn start_run(
    stub: &Stub,
    uid: u32,
    space_name: &str,
    name: &str,
    params: &Value,
) -> (u16, Vec<u8>) {
    let body = json!({"space": space_name, "workflow": name, "params": params});
    call(stub, uid, "run_start", &body)
}

fn rerun(stub: &Stub, uid: u32, base: &RunRef, from_step: &str) -> (u16, Vec<u8>) {
    let mut body = serde_json::to_value(base).unwrap();
    body["from_step"] = json!(from_step);
    call(stub, uid, "run_rerun", &body)
}

fn resume(stub: &Stub, uid: u32, address: &RunRef) -> (u16, Vec<u8>) {
    call(
        stub,
        uid,
        "run_resume",
        &serde_json::to_value(address).unwrap(),
    )
}

fn cancel(stub: &Stub, uid: u32, address: &RunRef) -> (u16, Vec<u8>) {
    call(
        stub,
        uid,
        "run_cancel",
        &serde_json::to_value(address).unwrap(),
    )
}

/// The body of an answer that must have the status 200, as a JSON value.
fn ok((status, bytes): (u16, Vec<u8>)) -> Value {
    assert_eq!(status, 200, "{}", String::from_utf8_lossy(&bytes));
    serde_json::from_slice(&bytes).unwrap()
}

/// The address of the run of an answer of one of the four commands.
fn address_of(answer: &Value) -> RunRef {
    let summary: RunSummary = serde_json::from_value(answer["run"].clone()).unwrap();
    RunRef {
        space: summary.space,
        workflow: summary.workflow,
        run_id: summary.run_id,
    }
}

/// The run that the state holds at the address of an answer.
fn recorded(stub: &Stub, answer: &Value) -> RunSeed {
    stub.snapshot()
        .run_seed(&address_of(answer))
        .unwrap()
        .clone()
}

/// The answer that a typed call must give for a run of the state: its summary.
fn summary_of(stub: &Stub, address: &RunRef) -> RunResponse {
    let snapshot = stub.snapshot();
    let run = snapshot.run_seed(address).unwrap();
    RunResponse {
        run: RunSummary::new(run.state(), run.context()),
    }
}

/// Case 43 (CG2, CG4): a body that is no request is refused by the server before the stub is
/// asked, whoever calls; and the four commands answer typed requests at the first poll, a
/// success with the summary of the run of the state and an error with the code that the
/// dispatch answers.
#[test]
fn a_body_that_is_no_request_is_refused_and_a_typed_request_is_answered_at_the_first_poll() {
    let failed = seeded("adhoc-report", YM2, 0, RunStatus::Failed);
    let busy = seeded("wide", YW, 1, RunStatus::Running);
    let lost = seeded("wide", YW, 2, RunStatus::NeedsAttention);
    let seed = base()
        .run(failed.clone())
        .run(busy.clone())
        .run(lost.clone());
    let stub = start(seed.clone());
    for name in ["run_start", "run_rerun", "run_resume", "run_cancel"] {
        let expected = err(
            ErrorCode::BadRequest,
            &format!("the request of {name} is not valid: expected a JSON object"),
        );
        assert_eq!(expected.0, 400);
        assert_eq!(call(&stub, ALICE, name, &json!([])), expected, "{name}");
        assert_eq!(call(&stub, NOBODY, name, &json!([])), expected, "{name}");
    }
    assert_eq!(stub.snapshot(), seed);

    let bob = Caller::Local { uid: BOB };
    let start_of = |name: &str| RunStartRequest {
        space: space("sandbox"),
        workflow: workflow(name),
        params: BTreeMap::new(),
    };
    let rerun_of = |base: &RunRef, from_step: &str| RunRerunRequest {
        space: base.space.clone(),
        workflow: base.workflow.clone(),
        run_id: base.run_id.clone(),
        from_step: step(from_step),
    };
    let resume_of = |run: &RunRef| RunResumeRequest {
        space: run.space.clone(),
        workflow: run.workflow.clone(),
        run_id: run.run_id.clone(),
    };
    let cancel_of = |run: &RunRef| RunCancelRequest {
        space: run.space.clone(),
        workflow: run.workflow.clone(),
        run_id: run.run_id.clone(),
    };

    let answer = at_once("run_start", stub.handle(&bob, start_of("typed"))).unwrap();
    assert_eq!(answer.run.run_id, RunId::new(t0(), 0));
    assert_eq!(answer, summary_of(&stub, &at_entropy("typed", 0)));

    let request = rerun_of(&failed.run_ref(), "report");
    let answer = at_once("run_rerun", stub.handle(&bob, request)).unwrap();
    assert_eq!(answer.run.run_id, RunId::new(t0(), 1));
    assert_eq!(answer, summary_of(&stub, &at_entropy("adhoc-report", 1)));

    let request = resume_of(&lost.run_ref());
    let answer = at_once("run_resume", stub.handle(&bob, request)).unwrap();
    assert_eq!(answer, summary_of(&stub, &lost.run_ref()));
    assert_eq!(answer.run.status, RunStatus::NeedsAttention);

    let request = cancel_of(&busy.run_ref());
    let answer = at_once("run_cancel", stub.handle(&bob, request)).unwrap();
    assert_eq!(answer, summary_of(&stub, &busy.run_ref()));
    assert!(answer.run.cancel_requested);

    // An error of a typed call is the error that the dispatch encodes for the same request.
    let before = stub.snapshot();
    let error = at_once("run_start", stub.handle(&bob, start_of("ghost"))).unwrap_err();
    assert_eq!(error.code, ErrorCode::NotFound);
    assert_eq!(
        encode_error(&error),
        start_run(&stub, BOB, "sandbox", "ghost", &json!({}))
    );
    let request = rerun_of(&failed.run_ref(), "ghost");
    let error = at_once("run_rerun", stub.handle(&bob, request)).unwrap_err();
    assert_eq!(error.code, ErrorCode::Invalid);
    assert_eq!(
        encode_error(&error),
        rerun(&stub, BOB, &failed.run_ref(), "ghost")
    );
    let request = resume_of(&busy.run_ref());
    let error = at_once("run_resume", stub.handle(&bob, request)).unwrap_err();
    assert_eq!(error.code, ErrorCode::Conflict);
    assert_eq!(encode_error(&error), resume(&stub, BOB, &busy.run_ref()));
    let request = cancel_of(&failed.run_ref());
    let error = at_once("run_cancel", stub.handle(&bob, request)).unwrap_err();
    assert_eq!(error.code, ErrorCode::Conflict);
    assert_eq!(encode_error(&error), cancel(&stub, BOB, &failed.run_ref()));
    assert_eq!(stub.snapshot(), before);
}

/// 154, S2, which the cases 38 and 39 rest on: a later name for a user id takes the place of
/// the earlier one, and the later name is what a command records.
#[test]
fn the_later_name_of_a_user_id_is_the_caller_that_a_command_records() {
    let seed = base()
        .user(BOB, "me")
        .grant(&space("sandbox"), "me", AccessLevel::Member);
    let stub = start(seed);
    let answer = ok(start_run(&stub, BOB, "sandbox", "typed", &json!({})));
    assert_eq!(
        answer["run"]["started_by"],
        json!({"kind": "user", "name": "me"})
    );
}

/// A clock that counts how often the time is read, and that no code may ask to wait.
struct Counting {
    time: ManualClock,
    reads: AtomicUsize,
}

impl Clock for Counting {
    fn now(&self) -> Timestamp {
        self.reads.fetch_add(1, Ordering::SeqCst);
        self.time.now()
    }

    fn sleep_until(&self, _deadline: Timestamp) -> Sleep {
        panic!("the clock is asked to wait")
    }

    fn sleep(&self, _duration: Duration) -> Sleep {
        panic!("the clock is asked to wait")
    }
}

/// Case 44 (CG5): a command that records reads the clock once, a start that is answered
/// `internal` reads it once, and a call that is refused and a second cancel read it never.
#[test]
fn a_command_reads_the_clock_once_when_it_records_and_never_when_it_is_refused() {
    use RunStatus::{Cancelled, Failed, NeedsAttention, Queued, Running, Success};

    let failed = seeded("adhoc-report", YM2, 0, Failed);
    // Six runs of `wide`, one in every status: its three places are taken.
    let six: Vec<RunSeed> = [Queued, Running, NeedsAttention, Success, Failed, Cancelled]
        .into_iter()
        .zip(0..)
        .map(|(status, k)| seeded("wide", YW, k, status))
        .collect();
    let none = addr("sandbox", "wide", "2026-12-10T00-00-00Z_none");
    let dead = addr("sandbox", "wide", "2026-12-20T00-00-09Z_dead");
    let mut seed = base().run(failed.clone()).unusable_run(&dead);
    for run in &six {
        seed = seed.run(run.clone());
    }
    // Every address that a start of `typed` tries is taken.
    for entropy in 0..RUN_ID_TRIES {
        seed = seed.unusable_run(&at_entropy("typed", entropy));
    }
    let clock = Arc::new(Counting {
        time: ManualClock::new(t0()),
        reads: AtomicUsize::new(0),
    });
    let stub = Stub::new(seed.clone(), clock.clone()).unwrap();
    let reads = || clock.reads.load(Ordering::SeqCst);
    let empty = json!({});

    // The callers.
    let typed = json!({"space": "sandbox", "workflow": "typed"});
    assert_eq!(call(&stub, NOBODY, "run_start", &typed).0, 401);
    assert_eq!(call(&stub, ALICE, "run_start", &typed).0, 404);
    assert_eq!(call(&stub, ERIN, "run_start", &typed).0, 403);
    assert_eq!(rerun(&stub, ALICE, &failed.run_ref(), "report").0, 404);
    assert_eq!(rerun(&stub, ERIN, &failed.run_ref(), "report").0, 403);
    assert_eq!(resume(&stub, ERIN, &six[2].run_ref()).0, 403);
    assert_eq!(resume(&stub, NOBODY, &six[2].run_ref()).0, 401);
    assert_eq!(cancel(&stub, NOBODY, &six[1].run_ref()).0, 401);
    assert_eq!(cancel(&stub, ERIN, &six[1].run_ref()).0, 403);
    // A start.
    assert_eq!(start_run(&stub, BOB, "sandbox", "ghost", &empty).0, 404);
    let ghost = json!({"ghost": true});
    assert_eq!(start_run(&stub, BOB, "sandbox", "typed", &ghost).0, 422);
    let text = json!({"count": "250"});
    assert_eq!(start_run(&stub, BOB, "sandbox", "typed", &text).0, 422);
    assert_eq!(start_run(&stub, BOB, "sandbox", "wide", &empty).0, 409);
    // A rerun.
    let unknown = addr("sandbox", "ghost", "2026-12-10T00-00-00Z_none");
    assert_eq!(rerun(&stub, BOB, &unknown, "only").0, 404);
    assert_eq!(rerun(&stub, BOB, &none, "only").0, 404);
    assert_eq!(rerun(&stub, BOB, &dead, "only").0, 404);
    assert_eq!(rerun(&stub, BOB, &failed.run_ref(), "ghost").0, 422);
    assert_eq!(rerun(&stub, BOB, &six[1].run_ref(), "only").0, 409);
    assert_eq!(rerun(&stub, BOB, &six[3].run_ref(), "only").0, 409);
    // A resume and a cancel.
    for k in [0, 1, 3, 4, 5] {
        assert_eq!(resume(&stub, BOB, &six[k].run_ref()).0, 409, "{k}");
    }
    for k in [3, 4, 5] {
        assert_eq!(cancel(&stub, BOB, &six[k].run_ref()).0, 409, "{k}");
    }
    for address in [&none, &dead] {
        assert_eq!(resume(&stub, BOB, address).0, 404);
        assert_eq!(cancel(&stub, BOB, address).0, 404);
    }
    assert_eq!(reads(), 0, "a refused call reads no time");
    assert_eq!(stub.snapshot(), seed);

    // A start that finds no free address has read the clock for the ids that it tried.
    assert_eq!(start_run(&stub, BOB, "sandbox", "typed", &empty).0, 500);
    assert_eq!(reads(), 1);
    assert_eq!(stub.snapshot(), seed);

    assert_eq!(
        start_run(&stub, ALICE, "team", "portal-export", &empty).0,
        200
    );
    assert_eq!(reads(), 2);
    assert_eq!(rerun(&stub, BOB, &failed.run_ref(), "report").0, 200);
    assert_eq!(reads(), 3);
    assert_eq!(resume(&stub, BOB, &six[2].run_ref()).0, 200);
    assert_eq!(reads(), 4);
    assert_eq!(cancel(&stub, BOB, &six[1].run_ref()).0, 200);
    assert_eq!(reads(), 5);
    // A second cancel records nothing and reads no time.
    assert_eq!(cancel(&stub, CAROL, &six[1].run_ref()).0, 200);
    assert_eq!(cancel(&stub, BOB, &six[1].run_ref()).0, 200);
    assert_eq!(reads(), 5, "a second cancel reads no time");
}

/// Case 45 (LM1): the limit on parallel runs is a count of the runs of the workflow that are
/// not finished, a run that needs attention among them; with `queue` there is one place
/// more; an unusable address is no run; and a rerun meets the same limit.
#[test]
fn the_limit_counts_every_unfinished_run_of_the_workflow_by_its_status() {
    use RunStatus::{NeedsAttention, Queued, Running};

    let table: [(u32, &str, &[RunStatus], u16); 10] = [
        (1, "skip", &[Queued], 409),
        (1, "skip", &[NeedsAttention], 409),
        (1, "queue", &[Running], 200),
        (1, "queue", &[Queued], 200),
        (1, "queue", &[Running, NeedsAttention], 409),
        (2, "skip", &[Queued], 200),
        (2, "skip", &[Queued, NeedsAttention], 409),
        (3, "skip", &[Running, Running], 200),
        (2, "queue", &[NeedsAttention, NeedsAttention], 200),
        (2, "queue", &[Queued, Queued, Queued], 409),
    ];
    let refused = err(
        ErrorCode::Conflict,
        "the limit on parallel runs of the workflow lim refuses a new run",
    );
    let dead = addr("sandbox", "lim", "2026-12-20T00-00-09Z_dead");
    for (max_runs, on_overlap, statuses, expected) in table {
        let text = format!(
            "format: 1\nname: lim\nconcurrency: {{max_runs: {max_runs}, on_overlap: {on_overlap}}}\nsteps:\n  - id: only\n    run: echo\n    timeout: 1m\n"
        );
        for marked in [false, true] {
            let row = format!("{max_runs} {on_overlap} {statuses:?} marked {marked}");
            let mut seed = base().workflow(record("sandbox", "lim", 1, &text, None), &text);
            for (status, k) in statuses.iter().zip(0..) {
                seed = seed.run(seeded("lim", &text, k, *status));
            }
            if marked {
                seed = seed.unusable_run(&dead);
            }
            let judge = |stub: &Stub, seed: &Seed, answer: (u16, Vec<u8>), what: &str| {
                if expected == 409 {
                    assert_eq!(answer, refused, "{what} {row}");
                    assert_eq!(stub.snapshot(), *seed, "{what} {row}");
                } else {
                    assert_eq!(answer.0, 200, "{what} {row}");
                }
            };

            let stub = start(seed.clone());
            let answer = start_run(&stub, BOB, "sandbox", "lim", &json!({}));
            judge(&stub, &seed, answer, "a start");

            // The same seed with a finished run beside it, which takes no place and is
            // the base of a rerun.
            let finished = seeded("lim", &text, 8, RunStatus::Success);
            let seed = seed.run(finished.clone());
            let stub = start(seed.clone());
            let answer = rerun(&stub, BOB, &finished.run_ref(), "only");
            judge(&stub, &seed, answer, "a rerun");
        }
    }
}

/// Case 46 (5.5): the twelve messages that the stub writes for the four commands, as
/// literals, one request for each.
#[test]
fn the_messages_of_the_four_commands_are_those_of_the_stub() {
    let failed = seeded("adhoc-report", YM2, 0, RunStatus::Failed);
    let busy = seeded("adhoc-report", YM2, 1, RunStatus::Running);
    let last = seeded("adhoc-report", YM2, 2, RunStatus::Success).rerun(
        "bob",
        &failed.run_ref().run_id,
        &step("report"),
        u32::MAX,
    );
    let none = addr("sandbox", "wide", "2026-12-10T00-00-00Z_none");
    let dead = addr("sandbox", "wide", "2026-12-20T00-00-09Z_dead");
    let seed = base()
        .run(failed.clone())
        .run(busy.clone())
        .run(last.clone())
        .unusable_run(&dead);
    let stub = start(seed.clone());
    let empty = json!({});

    // M1.
    let m1 = err(
        ErrorCode::NotFound,
        "the workflow ghost has no accepted version in the space sandbox",
    );
    assert_eq!(start_run(&stub, BOB, "sandbox", "ghost", &empty), m1);
    let unknown = addr("sandbox", "ghost", "2026-12-10T00-00-00Z_none");
    assert_eq!(rerun(&stub, BOB, &unknown, "only"), m1);

    // M2, for the three commands that name a run and for the unusable address.
    let m2 = err(
        ErrorCode::NotFound,
        "the workflow wide of the space sandbox has no run 2026-12-10T00-00-00Z_none",
    );
    assert_eq!(rerun(&stub, BOB, &none, "only"), m2);
    assert_eq!(resume(&stub, BOB, &none), m2);
    assert_eq!(cancel(&stub, BOB, &none), m2);
    let m2 = err(
        ErrorCode::NotFound,
        "the workflow wide of the space sandbox has no run 2026-12-20T00-00-09Z_dead",
    );
    assert_eq!(rerun(&stub, BOB, &dead, "only"), m2);
    assert_eq!(resume(&stub, BOB, &dead), m2);
    assert_eq!(cancel(&stub, BOB, &dead), m2);

    // M3, M4 and M5.
    assert_eq!(
        start_run(&stub, BOB, "sandbox", "typed", &json!({"ghost": true})),
        err(
            ErrorCode::Invalid,
            "the workflow typed has no parameter ghost"
        )
    );
    assert_eq!(
        start_run(&stub, BOB, "sandbox", "typed", &json!({"count": "250"})),
        err(
            ErrorCode::Invalid,
            "the value of the parameter count of the workflow typed is refused: the value \"250\" does not match the parameter type number"
        )
    );
    assert_eq!(
        start_run(
            &stub,
            ALICE,
            "team",
            "portal-export",
            &json!({"region": "mars"})
        ),
        err(
            ErrorCode::Invalid,
            "the value of the parameter region of the workflow portal-export is refused: the value \"mars\" is not one of the choices [\"eu\",\"us\"]"
        )
    );
    assert_eq!(
        start_run(&stub, BOB, "sandbox", "typed", &json!({"label": "a\0b"})),
        err(
            ErrorCode::Invalid,
            "the value of the parameter label of the workflow typed holds a NUL character"
        )
    );

    // M6.
    assert_eq!(
        rerun(&stub, BOB, &failed.run_ref(), "ghost"),
        err(
            ErrorCode::Invalid,
            "the workflow adhoc-report has no step ghost"
        )
    );

    // M7, for a start and for a rerun.
    let m7 = err(
        ErrorCode::Conflict,
        "the limit on parallel runs of the workflow adhoc-report refuses a new run",
    );
    assert_eq!(start_run(&stub, BOB, "sandbox", "adhoc-report", &empty), m7);
    assert_eq!(rerun(&stub, BOB, &failed.run_ref(), "report"), m7);

    // M8 and M9.
    assert_eq!(
        rerun(&stub, BOB, &busy.run_ref(), "report"),
        err(
            ErrorCode::Conflict,
            "the run 2026-12-20T00-00-01Z_unit of the workflow adhoc-report is not finished and cannot be the base of a rerun"
        )
    );
    assert_eq!(
        rerun(&stub, BOB, &last.run_ref(), "report"),
        err(
            ErrorCode::Conflict,
            "the run 2026-12-20T00-00-02Z_unit of the workflow adhoc-report has the largest run attempt and cannot be the base of a rerun"
        )
    );

    // M10 and M11.
    assert_eq!(
        resume(&stub, BOB, &busy.run_ref()),
        err(
            ErrorCode::Conflict,
            "the run 2026-12-20T00-00-01Z_unit of the workflow adhoc-report does not need attention and cannot be resumed"
        )
    );
    assert_eq!(
        cancel(&stub, BOB, &failed.run_ref()),
        err(
            ErrorCode::Conflict,
            "the run 2026-12-20T00-00-00Z_unit of the workflow adhoc-report is finished and cannot be cancelled"
        )
    );
    assert_eq!(stub.snapshot(), seed);

    // M12, with the number that the constant gives.
    let mut full = base();
    for entropy in 0..RUN_ID_TRIES {
        full = full.unusable_run(&at_entropy("adhoc-report", entropy));
    }
    let stub = start(full.clone());
    let m12 = err(
        ErrorCode::Internal,
        &format!(
            "no free run id for the workflow adhoc-report of the space sandbox after {RUN_ID_TRIES} tries"
        ),
    );
    assert_eq!(m12.0, 500);
    assert_eq!(
        start_run(&stub, BOB, "sandbox", "adhoc-report", &empty),
        m12
    );
    assert_eq!(stub.snapshot(), full);
}

/// The parameters and the names that were given, of the context of the run of an answer.
fn params_of(stub: &Stub, answer: &Value) -> (BTreeMap<String, Value>, BTreeSet<String>) {
    let run = recorded(stub, answer);
    let context = run.context();
    (context.params.clone(), context.overridden.clone())
}

/// Case 47 (ST3, ST4): which of several faults of one request is named, the NUL character in
/// a text value, and two values that are accepted as they were sent.
#[test]
fn the_faults_of_the_parameters_of_one_request_are_named_in_their_order() {
    let seed = base();
    let stub = start(seed.clone());
    let typed = |params: Value| start_run(&stub, BOB, "sandbox", "typed", &params);
    let invalid = |message: &str| err(ErrorCode::Invalid, message);
    let count = "the value of the parameter count of the workflow typed is refused: the value \"x\" does not match the parameter type number";

    // The least name that is not declared, before every value.
    assert_eq!(
        typed(json!({"zeta": 1, "alpha": 1, "count": "x"})),
        invalid("the workflow typed has no parameter alpha")
    );
    // Then the declared parameters in the order of their names.
    assert_eq!(typed(json!({"label": 5, "count": "x"})), invalid(count));
    assert_eq!(
        typed(json!({"label": "a\0b", "count": "x"})),
        invalid(count)
    );
    assert_eq!(
        typed(json!({"count": 1, "label": 5})),
        invalid(
            "the value of the parameter label of the workflow typed is refused: the value 5 does not match the parameter type string"
        )
    );
    // A text value that the definition accepts and that holds a NUL character.
    assert_eq!(
        typed(json!({"label": "a\0b"})),
        invalid("the value of the parameter label of the workflow typed holds a NUL character")
    );
    assert_eq!(
        typed(json!({"count": 1, "label": "\0"})),
        invalid("the value of the parameter label of the workflow typed holds a NUL character")
    );

    // The same order for the parameters of `portal-export`.
    let portal = |params: Value| start_run(&stub, ALICE, "team", "portal-export", &params);
    assert_eq!(
        portal(json!({"region": "mars", "full_refresh": "yes"})),
        invalid(
            "the value of the parameter full_refresh of the workflow portal-export is refused: the value \"yes\" does not match the parameter type bool"
        )
    );
    // A NUL character in a text that is no choice is the refusal of the definition.
    assert_eq!(
        portal(json!({"region": "e\0u"})),
        invalid(
            "the value of the parameter region of the workflow portal-export is refused: the value \"e\\u0000u\" is not one of the choices [\"eu\",\"us\"]"
        )
    );
    assert_eq!(stub.snapshot(), seed);

    // An empty text and a number with a fraction are values like any other.
    let answer = ok(typed(json!({"label": ""})));
    let (params, overridden) = params_of(&stub, &answer);
    assert_eq!(
        params,
        BTreeMap::from([
            ("count".to_owned(), json!(10)),
            ("label".to_owned(), json!(""))
        ])
    );
    assert_eq!(overridden, BTreeSet::from(["label".to_owned()]));

    let stub = start(base());
    let answer = ok(start_run(
        &stub,
        BOB,
        "sandbox",
        "typed",
        &json!({"count": 2.5}),
    ));
    let (params, overridden) = params_of(&stub, &answer);
    assert_eq!(
        params,
        BTreeMap::from([
            ("count".to_owned(), json!(2.5)),
            ("label".to_owned(), json!("plain"))
        ])
    );
    assert_eq!(overridden, BTreeSet::from(["count".to_owned()]));
}

/// Case 48 (RR5, RR8, RR4, RR1, ST8, ST10): which runs are the base of a rerun, what a rerun
/// takes from its base and what from the accepted version, and what a created run does not
/// have.
#[test]
fn a_rerun_takes_a_finished_base_and_the_defaults_of_the_accepted_version() {
    use RunStatus::{Cancelled, NeedsAttention, Queued, Running, Success};

    let not_finished = |base: &RunRef| {
        err(
            ErrorCode::Conflict,
            &format!(
                "the run {} of the workflow {} is not finished and cannot be the base of a rerun",
                base.run_id, base.workflow
            ),
        )
    };

    // A base that is not finished, in a workflow that has places left and in one that is
    // full: the base is looked at before the limit.
    for status in [Queued, NeedsAttention, Running] {
        for name in ["wide", "adhoc-report"] {
            let text = if name == "wide" { YW } else { YM2 };
            let from_step = if name == "wide" { "only" } else { "report" };
            let base_run = seeded(name, text, 0, status);
            let seed = base().run(base_run.clone());
            let stub = start(seed.clone());
            assert_eq!(
                rerun(&stub, BOB, &base_run.run_ref(), from_step),
                not_finished(&base_run.run_ref()),
                "{status:?} {name}"
            );
            assert_eq!(stub.snapshot(), seed);
        }
    }

    // A finished base without an end is a base all the same.
    for status in [Cancelled, Success] {
        let address = addr("sandbox", "adhoc-report", "2026-12-20T00-00-00Z_unit");
        let base_run = RunSeed::new(&address, 1, YM2, status, old()).manual("bob");
        assert_eq!(base_run.state().ended_at, None);
        let stub = start(base().run(base_run));
        let answer = ok(rerun(&stub, BOB, &address, "report"));
        assert_eq!(recorded(&stub, &answer).context().run_attempt, 2);
    }

    // The largest run attempt has no next one; the one before it has.
    let failed = seeded("adhoc-report", YM2, 0, RunStatus::Failed);
    let attempt = |run_attempt: u32| {
        seeded("adhoc-report", YM2, 1, Success).rerun(
            "bob",
            &failed.run_ref().run_id,
            &step("report"),
            run_attempt,
        )
    };
    let last = attempt(u32::MAX);
    let seed = base().run(last.clone());
    let stub = start(seed.clone());
    assert_eq!(
        rerun(&stub, BOB, &last.run_ref(), "report"),
        err(
            ErrorCode::Conflict,
            "the run 2026-12-20T00-00-01Z_unit of the workflow adhoc-report has the largest run attempt and cannot be the base of a rerun"
        )
    );
    assert_eq!(stub.snapshot(), seed);
    let stub = start(base().run(attempt(u32::MAX - 1)));
    let answer = ok(rerun(&stub, BOB, &last.run_ref(), "report"));
    assert_eq!(recorded(&stub, &answer).context().run_attempt, u32::MAX);

    // The parameters are the defaults of the accepted version, whatever the base had, and
    // the interval and the variables are those of the base and of the space.
    let given = RunSeed::new(
        &addr("team", "portal-export", "2026-12-24T09-30-00Z_b0b0"),
        7,
        YML,
        RunStatus::Failed,
        old(),
    )
    .manual("alice")
    .ended_at(ts("2026-12-24T09:41:30.000Z"))
    .default_param("full_refresh", ParamValue::Bool(false))
    .given_param("region", ParamValue::String("us".to_owned()))
    .var("BUCKET", "elsewhere");
    let stub = start(base().run(given.clone()));
    let answer = ok(rerun(&stub, ALICE, &given.run_ref(), "load"));
    let (params, overridden) = params_of(&stub, &answer);
    assert_eq!(
        params,
        BTreeMap::from([
            ("full_refresh".to_owned(), json!(false)),
            ("region".to_owned(), json!("eu"))
        ])
    );
    assert_eq!(overridden, BTreeSet::new());
    let new = recorded(&stub, &answer);
    assert_eq!(new.context().interval, old());
    assert_eq!(new.context().run_attempt, 2);
    assert_eq!(
        new.context().vars,
        BTreeMap::from([("BUCKET".to_owned(), "exports".to_owned())])
    );
    assert_eq!(new.context().source_root, None);
    assert!(new.step_states().is_empty());
    assert_eq!(stub.snapshot().run_seed(&given.run_ref()), Some(&given));

    // A step that the accepted version has and the copy of the base has not is accepted,
    // and the new run has the accepted text. Its record has a source root, and the context
    // of the new run has none.
    let older = RunSeed::new(
        &addr("sandbox", "adhoc-report", "2026-12-06T00-00-00Z_twos"),
        2,
        YM2P,
        Success,
        old(),
    )
    .manual("bob")
    .ended_at(ts("2026-12-06T00:05:00.000Z"));
    let seed = base().run(older.clone());
    assert!(
        seed.accepted_workflow(&space("sandbox"), &workflow("adhoc-report"))
            .unwrap()
            .source_root
            .is_some()
    );
    let stub = start(seed.clone());
    let answer = ok(rerun(&stub, BOB, &older.run_ref(), "report"));
    let new = recorded(&stub, &answer);
    assert_eq!(new.yaml(), YM2);
    assert_eq!(new.context().workflow_version, 3);
    assert_eq!(new.context().source_root, None);
    assert!(new.step_states().is_empty());
    let expected = RunSeed::new(&at_entropy("adhoc-report", 0), 3, YM2, Queued, old())
        .rerun("bob", &older.run_ref().run_id, &step("report"), 2)
        .var("BUCKET", "exports")
        .var("NOTE", "");
    assert_eq!(stub.snapshot(), seed.run(expected).entropy(1));

    // A started run has neither a source root nor a state of a step.
    let seed = base();
    let stub = start(seed.clone());
    let answer = ok(start_run(&stub, BOB, "sandbox", "adhoc-report", &json!({})));
    let new = recorded(&stub, &answer);
    assert_eq!(new.context().source_root, None);
    assert!(new.step_states().is_empty());
    let expected = created(&at_entropy("adhoc-report", 0), 3, YM2, t0());
    assert_eq!(new, expected);
    assert_eq!(stub.snapshot(), seed.run(expected).entropy(1));

    // A request without a record and without a run is answered for the workflow.
    let unknown = addr("sandbox", "ghost", "2026-12-10T00-00-00Z_none");
    assert_eq!(
        rerun(&stub, BOB, &unknown, "only"),
        err(
            ErrorCode::NotFound,
            "the workflow ghost has no accepted version in the space sandbox"
        )
    );

    // A seeded text that layer 1 of a check refuses starts like any other.
    assert!(
        !pero_workflow::check_bytes(NEVER.as_bytes())
            .findings()
            .is_empty()
    );
    let seed = base().workflow(record("sandbox", "never", 1, NEVER, None), NEVER);
    let stub = start(seed.clone());
    let answer = ok(start_run(&stub, BOB, "sandbox", "never", &json!({})));
    let expected = created(&at_entropy("never", 0), 1, NEVER, t0());
    assert_eq!(recorded(&stub, &answer), expected);
    assert_eq!(stub.snapshot(), seed.run(expected).entropy(1));
}

/// Case 49 (ID1 to ID4): the entropy wraps at its largest value, counts past the addresses
/// that are taken, and stays when no address is free.
#[test]
fn the_entropy_wraps_and_counts_past_the_addresses_that_are_taken() {
    assert_eq!(RUN_ID_TRIES, 16);
    let empty = json!({});

    // The largest entropy, then 0: it wraps and does not stop.
    let seed = base().entropy(u32::MAX);
    let stub = start(seed.clone());
    let answer = ok(start_run(&stub, BOB, "sandbox", "wide", &empty));
    assert_eq!(answer["run"]["run_id"], json!("2026-12-25T03-00-00Z_41z3"));
    let first = created(&at_entropy("wide", u32::MAX), 1, YW, t0());
    let seed = seed.run(first).entropy(0);
    assert_eq!(stub.snapshot(), seed);
    let answer = ok(start_run(&stub, BOB, "sandbox", "wide", &empty));
    assert_eq!(answer["run"]["run_id"], json!("2026-12-25T03-00-00Z_0000"));
    let second = created(&at_entropy("wide", 0), 1, YW, t0());
    assert_eq!(stub.snapshot(), seed.run(second).entropy(1));

    // A wrap inside one search: the last two ids are taken, and the third try is 0.
    let seed = base()
        .entropy(u32::MAX - 1)
        .unusable_run(&at_entropy("wide", u32::MAX - 1))
        .unusable_run(&at_entropy("wide", u32::MAX));
    let stub = start(seed.clone());
    let answer = ok(start_run(&stub, BOB, "sandbox", "wide", &empty));
    assert_eq!(answer["run"]["run_id"], json!("2026-12-25T03-00-00Z_0000"));
    let new = created(&at_entropy("wide", 0), 1, YW, t0());
    assert_eq!(stub.snapshot(), seed.run(new).entropy(1));

    // A mark, a run and a mark at the first three ids, and a mark of another workflow and
    // one of another space at the fourth, which take nothing.
    let taken = RunSeed::new(&at_entropy("wide", 1), 1, YW, RunStatus::Success, old())
        .manual("bob")
        .ended_at(t0());
    let elsewhere = RunRef {
        space: space("team"),
        ..at_entropy("wide", 3)
    };
    let seed = base()
        .unusable_run(&at_entropy("wide", 0))
        .run(taken)
        .unusable_run(&at_entropy("wide", 2))
        .unusable_run(&at_entropy("typed", 3))
        .unusable_run(&elsewhere);
    let stub = start(seed.clone());
    let answer = ok(start_run(&stub, BOB, "sandbox", "wide", &empty));
    assert_eq!(answer["run"]["run_id"], json!("2026-12-25T03-00-00Z_0003"));
    let new = created(&at_entropy("wide", 3), 1, YW, t0());
    assert_eq!(stub.snapshot(), seed.run(new).entropy(4));

    // No free address: `internal`, and the entropy is as before. One address less is free.
    let mut full = base().entropy(7);
    for tried in 0..RUN_ID_TRIES {
        full = full.unusable_run(&at_entropy("wide", 7 + tried));
    }
    let stub = start(full.clone());
    assert_eq!(start_run(&stub, BOB, "sandbox", "wide", &empty).0, 500);
    assert_eq!(stub.snapshot(), full);

    let mut nearly = base().entropy(7);
    for tried in 0..RUN_ID_TRIES - 1 {
        nearly = nearly.unusable_run(&at_entropy("wide", 7 + tried));
    }
    let stub = start(nearly.clone());
    let answer = ok(start_run(&stub, BOB, "sandbox", "wide", &empty));
    let last = at_entropy("wide", 7 + RUN_ID_TRIES - 1);
    assert_eq!(address_of(&answer), last);
    let new = created(&last, 1, YW, t0());
    assert_eq!(stub.snapshot(), nearly.run(new).entropy(7 + RUN_ID_TRIES));
}

/// Case 50 (RE4, CA1, CA5): a second resume is recorded as the first was; a finished run
/// that has a cancel request is a conflict; and a second cancel, by another caller at
/// another time, is answered with success and records nothing.
#[test]
fn a_second_resume_is_recorded_and_a_second_cancel_is_not() {
    let busy = seeded("wide", YW, 1, RunStatus::Running);
    let lost = seeded("wide", YW, 2, RunStatus::NeedsAttention);
    let gone = seeded("wide", YW, 5, RunStatus::Cancelled).request(
        RunRequestKind::Cancel,
        "bob",
        ts("2026-12-20T00:30:00.000Z"),
    );
    let seed = base().run(busy.clone()).run(lost.clone()).run(gone.clone());
    let (stub, clock) = started(seed.clone());

    clock.set(t(7));
    let first = ok(resume(&stub, BOB, &lost.run_ref()));
    clock.set(t(11));
    let second = ok(resume(&stub, CAROL, &lost.run_ref()));
    assert_eq!(first, second);
    assert_eq!(first["run"]["status"], json!("needs_attention"));
    let resumed = lost
        .clone()
        .request(RunRequestKind::Resume, "bob", t(7))
        .request(RunRequestKind::Resume, "carol", t(11));
    assert_eq!(stub.snapshot(), seed.clone().run(resumed.clone()));

    // The finished run comes before the request that it has.
    assert_eq!(
        cancel(&stub, BOB, &gone.run_ref()),
        err(
            ErrorCode::Conflict,
            "the run 2026-12-20T00-00-05Z_unit of the workflow wide is finished and cannot be cancelled"
        )
    );

    clock.set(t(20));
    let first = ok(cancel(&stub, BOB, &busy.run_ref()));
    assert_eq!(first["run"]["cancel_requested"], json!(true));
    assert_eq!(first["run"]["status"], json!("running"));
    let cancelled = busy.clone().request(RunRequestKind::Cancel, "bob", t(20));
    let after = seed.run(resumed).run(cancelled);
    assert_eq!(stub.snapshot(), after);
    clock.set(t(30));
    assert_eq!(ok(cancel(&stub, CAROL, &busy.run_ref())), first);
    assert_eq!(ok(cancel(&stub, BOB, &busy.run_ref())), first);
    assert_eq!(stub.snapshot(), after);
}
