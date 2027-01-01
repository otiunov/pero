//! Unit tests of the runs of the stub engine, task 151-api-runs: its cases 43 to 47, which
//! hold what the stub only shows, and three tests for the wrong stubs that design review 2,
//! finding 6, found no frozen case for. The cases 40, 41, 42 and 59 are in `stub.rs`.
//!
//! They wait for nothing (RU2): a command is polled once and must be complete. No test uses a
//! socket, a file or a runtime, and none calls a helper that waits.

use std::future::Future;
use std::num::NonZeroU32;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Waker};

use pero_contracts::api::{
    AccessLevel, Caller, ErrorCode, Handle, ManagedBy, RunDetail, RunListRequest, RunListResponse,
    RunRef, RunShowRequest, RunSummary, command_path, route,
};
use pero_contracts::state::{
    Attempt, FailureReason, LogStopCause, NotRunReason, RunStatus, StepKey, StepStatus,
};
use pero_contracts::step_log::LogStream;
use pero_contracts::workflow::ParamValue;
use pero_contracts::{
    Clock, Interval, ManualClock, RunId, Sleep, SpaceName, StepId, Timestamp, WorkflowName,
};
use serde_json::{Value, json};

use super::{err, t0};
use crate::server::{Commands, Dispatch};
use crate::stub::{AttemptSeed, RUN_LIST_SLACK, RunSeed, Seed, SeedError, StepSeed, Stub};

const ALICE: u32 = 1001;
const BOB: u32 = 1002;
const CAROL: u32 = 1003;

/// A text that does not read as a workflow file: `timout` is no member of a step.
const UNREAD: &str = "format: 1\nname: portal-export\nsteps:\n  - id: fetch\n    run: uv run fetch.py\n    timout: 5m\n";

fn space(name: &str) -> SpaceName {
    SpaceName::new(name).unwrap()
}

fn workflow(name: &str) -> WorkflowName {
    WorkflowName::new(name).unwrap()
}

fn ts(text: &str) -> Timestamp {
    text.parse().unwrap()
}

/// A workflow file of this name with the two steps `fetch` and `load` and one hook.
fn yaml(name: &str) -> String {
    format!(
        "format: 1\nname: {name}\ndefaults:\n  timeout: 10m\nsteps:\n  - id: fetch\n    run: uv run fetch.py\n  - id: load\n    needs: [fetch]\n    run: uv run load.py\non_failure:\n  - run: ./quarantine_files.sh\n"
    )
}

fn day() -> Interval {
    Interval::new(
        ts("2026-12-01T00:00:00.000Z"),
        ts("2026-12-02T00:00:00.000Z"),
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

/// The address number `k` of a line of addresses of one workflow: the run id is `k` seconds
/// before one o'clock, so `item(k + 1)` follows `item(k)` in the list order.
fn item_of(space_name: &str, workflow_name: &str, k: u32) -> RunRef {
    let seconds = 3600_u32.checked_sub(k).unwrap();
    let start = ts(&format!(
        "2026-12-01T{:02}:{:02}:{:02}.000Z",
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60
    ));
    RunRef {
        space: space(space_name),
        workflow: workflow(workflow_name),
        run_id: RunId::new(start, 0),
    }
}

fn item(k: u32) -> RunRef {
    item_of("team", "portal-export", k)
}

/// A sound run at an address, with this status, started by `alice`.
fn run_at(address: &RunRef, status: RunStatus) -> RunSeed {
    let seeded = RunSeed::new(address, 1, yaml(address.workflow.as_str()), status, day());
    let seeded = seeded.manual("alice");
    if status.is_finished() {
        seeded.ended_at(address.run_id.start())
    } else {
        seeded
    }
}

/// Three spaces and three users: `alice` sees `team`; `bob` sees `team`, `sandbox` and
/// `archive`; `carol` is an administrator. `ghost` is not defined.
fn spaces() -> Seed {
    let (team, sandbox, archive) = (space("team"), space("sandbox"), space("archive"));
    Seed::new()
        .user(ALICE, "alice")
        .user(BOB, "bob")
        .user(CAROL, "carol")
        .administrator("carol")
        .space(&team, ManagedBy::Folder)
        .grant(&team, "alice", AccessLevel::Member)
        .grant(&team, "bob", AccessLevel::Reader)
        .space(&sandbox, ManagedBy::Api)
        .grant(&sandbox, "bob", AccessLevel::Member)
        .space(&archive, ManagedBy::Folder)
        .grant(&archive, "bob", AccessLevel::Reader)
}

/// A line of addresses of `portal-export` in `team`: for the mark number `k` of the text, `u`
/// is an unusable address at `item(k)`, `r` a finished run and `a` a run that is running.
fn line(marks: &str) -> Seed {
    let mut seed = spaces();
    for (k, mark) in marks.chars().enumerate() {
        let address = item(u32::try_from(k).unwrap());
        seed = match mark {
            'u' => seed.unusable_run(&address),
            'r' => seed.run(run_at(&address, RunStatus::Success)),
            'a' => seed.run(run_at(&address, RunStatus::Running)),
            other => panic!("no mark {other}"),
        };
    }
    seed
}

fn start(seed: Seed) -> Stub {
    Stub::new(seed, Arc::new(ManualClock::new(t0()))).unwrap()
}

/// The value of a future that must be complete at its first poll (RG4).
fn at_once<F: Future>(what: &str, future: F) -> F::Output {
    let future = pin!(future);
    match future.poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("{what} waits"),
    }
}

/// The answer of a command through the dispatch, at the first poll.
fn call(stub: &Stub, uid: u32, name: &str, body: &str) -> (u16, Vec<u8>) {
    let info = route("POST", &command_path(name)).unwrap();
    let commands = Commands::new(stub.clone());
    let caller = Caller::Local { uid };
    at_once(name, commands.dispatch(info, &caller, body.as_bytes()))
}

/// The answer of `run_list`, which must be 200, as a JSON value.
fn list(stub: &Stub, uid: u32, body: &Value) -> Value {
    let (status, bytes) = call(stub, uid, "run_list", &body.to_string());
    assert_eq!(status, 200, "{}", String::from_utf8_lossy(&bytes));
    serde_json::from_slice(&bytes).unwrap()
}

/// The addresses of the runs of an answer of `run_list`, and its `next`.
fn page(answer: &Value) -> (Vec<RunRef>, Option<RunRef>) {
    let response: RunListResponse = serde_json::from_value(answer.clone()).unwrap();
    let runs = response
        .runs
        .into_iter()
        .map(|summary| RunRef {
            space: summary.space,
            workflow: summary.workflow,
            run_id: summary.run_id,
        })
        .collect();
    (runs, response.next)
}

fn show(stub: &Stub, uid: u32, address: &RunRef) -> (u16, Vec<u8>) {
    let body = serde_json::to_string(address).unwrap();
    call(stub, uid, "run_show", &body)
}

/// Case 43 (5.5, RH3, D11): the one message that the stub writes for a run, for an address
/// that the seed does not have and for an unusable one; a space that the caller does not see
/// is answered with the text of the access crate.
#[test]
fn an_address_without_a_run_is_not_found_with_the_message_of_the_stub() {
    let none = addr("team", "portal-export", "2026-12-10T00-00-00Z_none");
    let dead = addr("team", "portal-export", "2026-12-20T00-00-00Z_dead");
    let hidden = addr("sandbox", "portal-export", "2026-12-10T00-00-00Z_none");
    let seed = spaces()
        .run(run_at(&item(0), RunStatus::Queued))
        .run(run_at(
            &item_of("sandbox", "portal-export", 0),
            RunStatus::Queued,
        ))
        .unusable_run(&dead);
    let stub = start(seed.clone());

    assert_eq!(
        show(&stub, ALICE, &none),
        err(
            ErrorCode::NotFound,
            "the workflow portal-export of the space team has no run 2026-12-10T00-00-00Z_none"
        )
    );
    assert_eq!(
        show(&stub, ALICE, &dead),
        err(
            ErrorCode::NotFound,
            "the workflow portal-export of the space team has no run 2026-12-20T00-00-00Z_dead"
        )
    );
    // The run id of a run of another workflow and of another space names no run either.
    let other = RunRef {
        workflow: workflow("adhoc-report"),
        ..item(0)
    };
    assert_eq!(show(&stub, ALICE, &other).0, 404);
    assert_eq!(show(&stub, ALICE, &item(0)).0, 200);
    // The space comes before the run, for a run that exists there and for one that does not.
    let no_space = err(
        ErrorCode::NotFound,
        "no space sandbox is visible to the caller",
    );
    assert_eq!(show(&stub, ALICE, &hidden), no_space);
    assert_eq!(
        show(&stub, ALICE, &item_of("sandbox", "portal-export", 0)),
        no_space
    );
    assert_eq!(stub.snapshot(), seed);
}

/// Case 44 (RS10, the list that a later task may refuse): what no daemon would write is
/// accepted today and shown as it stands.
#[test]
fn a_run_that_no_daemon_would_write_is_accepted_and_shown() {
    let fetch = StepId::new("fetch").unwrap();
    let begun = ts("2026-12-01T01:00:05.000Z");
    let runs = [
        // A finished run without `ended_at`.
        RunSeed::new(
            &item(0),
            1,
            yaml("portal-export"),
            RunStatus::Success,
            day(),
        ),
        // An unfinished run with one.
        RunSeed::new(
            &item(1),
            1,
            yaml("portal-export"),
            RunStatus::Running,
            day(),
        )
        .ended_at(begun),
        // A `started_at` an hour after the run id.
        run_at(&item(2), RunStatus::Queued).started_at(ts("2026-12-01T01:59:58.000Z")),
        // A state for a step and for a command of a hook that the copy does not have.
        run_at(&item(3), RunStatus::Running)
            .step(StepSeed::new(
                StepId::new("ghost").unwrap(),
                StepStatus::Running,
            ))
            .step(StepSeed::new(
                "on_failure.7".parse::<StepKey>().unwrap(),
                StepStatus::Success,
            )),
        // Attempts numbered 2, 2 and 1.
        run_at(&item(4), RunStatus::Running).step(
            StepSeed::new(fetch.clone(), StepStatus::Running)
                .attempt(AttemptSeed::new(2, begun))
                .attempt(AttemptSeed::new(2, begun))
                .attempt(AttemptSeed::new(1, begun)),
        ),
        // Members beside a status that does not go with them.
        run_at(&item(5), RunStatus::Running)
            .step(StepSeed::new(fetch.clone(), StepStatus::Success).retry_at(begun))
            .step(
                StepSeed::new(StepId::new("load").unwrap(), StepStatus::Failed)
                    .reused_from(&item(0).run_id),
            )
            .step(
                StepSeed::new(
                    "on_failure.0".parse::<StepKey>().unwrap(),
                    StepStatus::Running,
                )
                .not_run(NotRunReason::Cancelled),
            ),
        // A parameter that the copy does not declare.
        run_at(&item(6), RunStatus::Queued).given_param("ghost", ParamValue::Bool(true)),
        // A rerun with the run attempt 1.
        run_at(&item(7), RunStatus::Queued).rerun("alice", &item(0).run_id, &fetch, 1),
        // A step that succeeded and whose one attempt ended with the exit code 3.
        run_at(&item(8), RunStatus::Running).step(
            StepSeed::new(fetch.clone(), StepStatus::Success)
                .attempt(AttemptSeed::new(1, begun).ended_at(begun).exit_code(3)),
        ),
    ];
    let seed = runs
        .iter()
        .fold(spaces(), |seed, run| seed.run(run.clone()));
    let stub = start(seed.clone());
    let mut answers = Vec::new();
    for run in &runs {
        let (status, bytes) = show(&stub, ALICE, &run.run_ref());
        assert_eq!(status, 200, "{}", String::from_utf8_lossy(&bytes));
        let expected = RunDetail::new(
            run.state(),
            run.context(),
            &pero_workflow::parse(run.yaml()).unwrap(),
            run.step_states(),
        );
        let shown: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(shown, serde_json::to_value(&expected).unwrap());
        answers.push(shown);
    }
    // What the comment of a run states, read from the JSON of its answer and compared with
    // literals (159, UT5): the comparison above builds its expected value from the same
    // builders, so a builder that derives a member passes it.
    // The unfinished run with an `ended_at` is still `running`, and has that end.
    assert_eq!(answers[1]["run"]["status"], json!("running"));
    assert_eq!(
        answers[1]["run"]["ended_at"],
        json!("2026-12-01T01:00:05.000Z")
    );
    // The finished run without one has none.
    assert_eq!(answers[0]["run"]["status"], json!("success"));
    assert_eq!(answers[0]["run"].get("ended_at"), None);
    // The rerun has the run attempt that was stated, not a larger one.
    assert_eq!(answers[7]["run_attempt"], json!(1));
    assert_eq!(answers[7]["run"]["trigger"]["kind"], json!("rerun"));
    assert_eq!(
        answers[7]["run"]["trigger"]["based_on"],
        json!("2026-12-01T01-00-00Z_0000")
    );
    // The step has the status that was stated, not one that its attempt would give.
    let step = &answers[8]["steps"][0];
    assert_eq!(step["step"], json!("fetch"));
    assert_eq!(step["status"], json!("success"));
    assert_eq!(step["attempts"][0]["exit_code"], json!(3));
    assert_eq!(step["attempts"].as_array().map(Vec::len), Some(1));
    // `set_run` accepts each of them as well, at an address that holds a run already.
    for run in &runs {
        stub.set_run(run.clone()).unwrap();
    }
    assert_eq!(stub.snapshot(), seed);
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

/// Case 45 (RV5, RG5, D10): nothing of this task reads the clock.
#[test]
fn the_runs_of_the_stub_never_read_the_clock() {
    let marks = format!("r{}rr", "u".repeat(RUN_LIST_SLACK as usize + 1));
    let seed = line(&marks);
    let stub = Stub::new(seed.clone(), Arc::new(NoClock)).unwrap();
    assert_eq!(stub.snapshot(), seed);

    // An end, a full and a cut answer.
    let (runs, next) = page(&list(&stub, ALICE, &json!({})));
    assert_eq!((runs.len(), next), (3, None));
    let (runs, next) = page(&list(
        &stub,
        ALICE,
        &json!({"limit": 1, "after": item(RUN_LIST_SLACK + 1)}),
    ));
    assert_eq!(runs, [item(RUN_LIST_SLACK + 2)]);
    assert_eq!(next, Some(item(RUN_LIST_SLACK + 2)));
    let (runs, next) = page(&list(&stub, ALICE, &json!({"limit": 1})));
    assert_eq!(runs, [item(0)]);
    assert_eq!(next, Some(item(RUN_LIST_SLACK + 1)));

    assert_eq!(show(&stub, ALICE, &item(0)).0, 200);
    assert_eq!(show(&stub, ALICE, &item(1)).0, 404);

    // Accepted, and refused by each of the three checks.
    stub.set_run(run_at(&item(1), RunStatus::Running)).unwrap();
    let ghost = item_of("ghost", "portal-export", 0);
    assert!(matches!(
        stub.set_run(run_at(&ghost, RunStatus::Queued)),
        Err(SeedError::NoSpace { .. })
    ));
    assert!(matches!(
        stub.set_run(RunSeed::new(&item(0), 1, UNREAD, RunStatus::Queued, day())),
        Err(SeedError::RunCopy { .. })
    ));
    assert!(matches!(
        stub.set_run(RunSeed::new(
            &item(0),
            1,
            yaml("adhoc-report"),
            RunStatus::Queued,
            day()
        )),
        Err(SeedError::RunName { .. })
    ));
    assert_eq!(
        stub.snapshot(),
        seed.run(run_at(&item(1), RunStatus::Running))
    );
}

/// Case 46 (5.1, RL6, D7): the value of the constant, the smallest cut answer with that
/// value, and the largest window.
#[test]
fn the_slack_is_two_and_the_largest_window_does_not_overflow() {
    assert_eq!(RUN_LIST_SLACK, 2);

    let stub = start(line("uuuur"));
    let (status, bytes) = call(&stub, ALICE, "run_list", r#"{"limit":1}"#);
    let expected = format!(
        r#"{{"runs":[],"next":{}}}"#,
        serde_json::to_string(&item(3)).unwrap()
    );
    assert_eq!((status, String::from_utf8(bytes).unwrap()), (200, expected));

    // Five hundred runs and three unusable addresses after them are the window of the largest
    // limit exactly: an end. One address more is a cut, at the last address of the window.
    let three = format!("{}uuu", "r".repeat(500));
    let four = format!("{}uuuu", "r".repeat(500));
    for limit in [json!(500), json!(501), json!(4_294_967_295_u32)] {
        let stub = start(line(&three));
        let (runs, next) = page(&list(&stub, ALICE, &json!({"limit": limit})));
        assert_eq!((runs.len(), next), (500, None), "{limit}");

        let stub = start(line(&four));
        let (runs, next) = page(&list(&stub, ALICE, &json!({"limit": limit})));
        assert_eq!((runs.len(), next), (500, Some(item(502))), "{limit}");
        assert_eq!(runs.first(), Some(&item(0)));
        assert_eq!(runs.last(), Some(&item(499)));
        // The walk ends with an answer that holds no run.
        let (runs, next) = page(&list(
            &stub,
            ALICE,
            &json!({"limit": limit, "after": item(502)}),
        ));
        assert_eq!((runs, next), (Vec::new(), None), "{limit}");
    }
}

/// Case 47 (RG4; 154, G5): the two commands through `Handle::handle`, with typed requests, at
/// the first poll.
#[test]
fn the_two_commands_answer_typed_requests_at_the_first_poll() {
    let fetch = StepId::new("fetch").unwrap();
    let begun = ts("2026-12-01T01:00:01.000Z");
    let newer = run_at(&item(0), RunStatus::Running)
        .given_param("region", ParamValue::String("us".to_owned()))
        .var("BUCKET", "exports")
        .step(
            StepSeed::new(fetch, StepStatus::Running)
                .invocation(
                    "uv run fetch.py",
                    "/srv/pero/apps",
                    "local",
                    &[("PERO_RUN_ATTEMPT", "1")],
                )
                .attempt(AttemptSeed::new(1, begun).process(4242, "start-1")),
        );
    let older = run_at(&item(1), RunStatus::Success);
    let stub = start(spaces().run(older.clone()).run(newer.clone()));
    let alice = Caller::Local { uid: ALICE };

    let listed = at_once("run_list", stub.handle(&alice, RunListRequest::default())).unwrap();
    assert_eq!(
        listed,
        RunListResponse {
            runs: vec![
                RunSummary::new(newer.state(), newer.context()),
                RunSummary::new(older.state(), older.context()),
            ],
            next: None,
        }
    );
    let first = RunListRequest {
        limit: NonZeroU32::new(1),
        ..RunListRequest::default()
    };
    let listed = at_once("run_list", stub.handle(&alice, first)).unwrap();
    assert_eq!(
        listed,
        RunListResponse {
            runs: vec![RunSummary::new(newer.state(), newer.context())],
            next: Some(item(0)),
        }
    );

    let request = |address: RunRef| RunShowRequest {
        space: address.space,
        workflow: address.workflow,
        run_id: address.run_id,
    };
    let shown = at_once("run_show", stub.handle(&alice, request(item(0)))).unwrap();
    assert_eq!(
        shown,
        RunDetail::new(
            newer.state(),
            newer.context(),
            &pero_workflow::parse(newer.yaml()).unwrap(),
            newer.step_states(),
        )
    );
    let error = at_once("run_show", stub.handle(&alice, request(item(2)))).unwrap_err();
    assert_eq!(error.code, ErrorCode::NotFound);
}

/// More addresses than any window of a request with the limit 1 holds, all outside the scope
/// of the request that a test sends. Their run ids are later than those of `item`, so in the
/// list order they stand before every address of the scope.
fn noise(space_name: &str, workflow_name: &str) -> Vec<RunRef> {
    (0..RUN_LIST_SLACK + 3)
        .map(|k| {
            let start = ts(&format!("2026-12-02T00:00:{k:02}.000Z"));
            RunRef {
                space: space(space_name),
                workflow: workflow(workflow_name),
                run_id: RunId::new(start, 0),
            }
        })
        .collect()
}

/// The answers of a seed with addresses outside the scope are those of the seed without
/// them: one run and no `next` for every request, since the scope holds one run.
fn assert_no_part(clean: &Seed, noisy: &Seed, uid: u32, requests: &[Value]) {
    let (clean, noisy) = (start(clean.clone()), start(noisy.clone()));
    for request in requests {
        let expected = list(&clean, uid, request);
        assert_eq!(page(&expected), (vec![item(0)], None), "{request}");
        assert_eq!(list(&noisy, uid, request), expected, "{request}");
    }
}

/// Design review 2, finding 6, the first stub: for a request that names a workflow, the
/// unusable addresses of that workflow name in another space of the caller are no candidates
/// (RL10), with `active` and without it.
#[test]
fn unusable_addresses_of_the_named_workflow_in_another_space_have_no_part() {
    let clean = spaces().run(run_at(&item(0), RunStatus::Running));
    let noisy = noise("sandbox", "portal-export")
        .iter()
        .chain(&noise("archive", "portal-export"))
        .fold(clean.clone(), |seed, address| seed.unusable_run(address));
    let named = json!({"space": "team", "workflow": "portal-export", "limit": 1});
    let active = json!({"space": "team", "workflow": "portal-export", "limit": 1, "active": true});
    // `bob` sees the three spaces and `carol` every space, so only the request narrows.
    assert_no_part(&clean, &noisy, BOB, &[named.clone(), active.clone()]);
    assert_no_part(&clean, &noisy, CAROL, &[named, active]);
}

/// Design review 2, finding 6, the second stub: the runs and the unusable addresses of
/// another workflow of the space that the request names are not examined and do not count
/// toward the window (RL10), with `active` and without it, at any value of the slack: the
/// seed is built from the constant.
#[test]
fn the_addresses_of_another_workflow_of_the_named_space_do_not_count_toward_the_window() {
    let clean = spaces().run(run_at(&item(0), RunStatus::Running));
    let requests = [
        json!({"space": "team", "workflow": "portal-export", "limit": 1}),
        json!({"space": "team", "workflow": "portal-export", "limit": 1, "active": true}),
    ];

    let runs = noise("team", "old-import")
        .iter()
        .fold(clean.clone(), |seed, address| {
            seed.run(run_at(address, RunStatus::Running))
        });
    assert_no_part(&clean, &runs, ALICE, &requests);

    let marks = noise("team", "old-import")
        .iter()
        .fold(clean.clone(), |seed, address| seed.unusable_run(address));
    assert_no_part(&clean, &marks, ALICE, &requests);

    // With a second run in the scope the answer is full, and its `next` is of the scope.
    let two = clean.run(run_at(&item(1), RunStatus::Running));
    let noisy = noise("team", "old-import")
        .iter()
        .fold(two, |seed, address| {
            seed.run(run_at(address, RunStatus::Running))
        });
    let stub = start(noisy);
    for request in &requests {
        let (runs, next) = page(&list(&stub, ALICE, request));
        assert_eq!((runs, next), (vec![item(0)], Some(item(0))), "{request}");
    }
}

/// Design review 2, finding 6, the third stub: with `active` true and a space named, with a
/// workflow and without one, the unusable addresses of the other spaces of the caller are no
/// candidates (RL10); and without a space they are, for the caller who sees them.
#[test]
fn with_active_the_unusable_addresses_of_the_other_spaces_of_the_caller_have_no_part() {
    let clean = spaces().run(run_at(&item(0), RunStatus::Running));
    let noisy = noise("sandbox", "portal-export")
        .iter()
        .chain(&noise("archive", "adhoc-report"))
        .fold(clean.clone(), |seed, address| seed.unusable_run(address));
    let requests = [
        json!({"space": "team", "limit": 1, "active": true}),
        json!({"space": "team", "limit": 1}),
        json!({"space": "team", "workflow": "portal-export", "limit": 1, "active": true}),
    ];
    assert_no_part(&clean, &noisy, BOB, &requests);
    assert_no_part(&clean, &noisy, CAROL, &requests);
    // `alice` sees `team` alone: without a space her answers are those of the clean seed.
    assert_no_part(
        &clean,
        &noisy,
        ALICE,
        &[json!({"limit": 1}), json!({"limit": 1, "active": true})],
    );

    // The control, so that the seed is one that can cut an answer: without a space the
    // unusable addresses are in the scope of `bob`, and his first answer is cut by them.
    let stub = start(noisy);
    for request in [json!({"limit": 1}), json!({"limit": 1, "active": true})] {
        let (runs, next) = page(&list(&stub, BOB, &request));
        assert_eq!(runs, Vec::new(), "{request}");
        let next = next.unwrap();
        assert_ne!(next.space, space("team"), "{request}");
    }
}

/// The attempt that a seed of an attempt holds, read as a test outside the crate reads it:
/// through the step state of a run.
fn attempt_of(seeded: &AttemptSeed) -> Attempt {
    let fetch = StepId::new("fetch").unwrap();
    let run = run_at(&item(0), RunStatus::Running)
        .step(StepSeed::new(fetch, StepStatus::Running).attempt(seeded.clone()));
    let mut states = run.step_states();
    assert_eq!(states.len(), 1);
    let mut attempts = states.remove(0).attempts;
    assert_eq!(attempts.len(), 1);
    attempts.remove(0)
}

/// A seed of an attempt in which every member that a setter can state is stated, with a log of
/// two entries, and without the member `log_stop`.
fn full_attempt() -> AttemptSeed {
    AttemptSeed::new(2, ts("2026-12-05T00:00:01.000Z"))
        .ended_at(ts("2026-12-05T00:01:59.000Z"))
        .exit_code(3)
        .signal(15)
        .reason(FailureReason::CheckFailed)
        .detail("the result check failed")
        .process(4242, "start-1")
        .line(ts("2026-12-05T00:00:02.000Z"), LogStream::Out, "first")
        .line(ts("2026-12-05T00:00:03.000Z"), LogStream::Err, "second")
}

/// Task 024-contracts-attempt-log-stop, case 51 (B1, B2): a new seed has no member; the setter
/// sets it and leaves the members that the seed of the specification states, and its log.
#[test]
fn the_setter_of_the_log_stop_sets_the_member_after_the_other_calls() {
    let begun = ts("2026-12-05T00:00:01.000Z");
    assert_eq!(attempt_of(&AttemptSeed::new(1, begun)).log_stop, None);

    let before = AttemptSeed::new(1, begun)
        .ended_at(ts("2026-12-05T00:01:59.000Z"))
        .exit_code(0)
        .line(ts("2026-12-05T00:00:02.000Z"), LogStream::Out, "first");
    let after = before.clone().log_stop(LogStopCause::WriteFailed);
    assert_eq!(attempt_of(&before).log_stop, None);
    assert_eq!(
        attempt_of(&after),
        Attempt {
            log_stop: Some(LogStopCause::WriteFailed),
            ..attempt_of(&before)
        }
    );
    assert_eq!(after.log(), before.log());
    assert_eq!(after.log().map(<[_]>::len), Some(1));
}

/// Task 024, B2, which no frozen case holds for a member that the seed of the specification
/// does not state: the setter changes no other member of the attempt, neither one that is
/// stated nor one that is absent, and not the log, also when there is none.
#[test]
fn the_setter_of_the_log_stop_changes_no_other_member_of_the_seed() {
    let before = attempt_of(&full_attempt());
    assert_eq!(before.exit_code, Some(3));
    assert_eq!(before.signal, Some(15));
    assert_eq!(before.reason, Some(FailureReason::CheckFailed));
    assert_eq!(before.detail.as_deref(), Some("the result check failed"));
    assert!(before.process.is_some());
    assert!(before.ended_at.is_some());
    assert_eq!(before.log_stop, None);

    let set = full_attempt().log_stop(LogStopCause::WriteFailed);
    let after = attempt_of(&set);
    assert_eq!(after.number, before.number);
    assert_eq!(after.started_at, before.started_at);
    assert_eq!(after.ended_at, before.ended_at);
    assert_eq!(after.exit_code, before.exit_code);
    assert_eq!(after.signal, before.signal);
    assert_eq!(after.reason, before.reason);
    assert_eq!(after.detail, before.detail);
    assert_eq!(after.process, before.process);
    assert_eq!(after.log_stop, Some(LogStopCause::WriteFailed));
    assert_eq!(set.log(), full_attempt().log());
    assert_eq!(set.log().map(<[_]>::len), Some(2));

    // A member that is absent stays absent.
    let bare = AttemptSeed::new(1, t0());
    let after = attempt_of(&bare.clone().log_stop(LogStopCause::WriteFailed));
    assert_eq!(
        after,
        Attempt {
            log_stop: Some(LogStopCause::WriteFailed),
            ..attempt_of(&bare)
        }
    );
    assert_eq!(
        (after.ended_at, after.exit_code, after.signal, after.reason),
        (None, None, None, None)
    );
    assert_eq!((after.detail, after.process), (None, None));

    // A log that is not there is not created, and an empty one stays empty.
    let none = full_attempt()
        .without_log()
        .log_stop(LogStopCause::WriteFailed);
    assert_eq!(none.log(), None);
    let empty = bare.log_stop(LogStopCause::WriteFailed);
    assert_eq!(empty.log().map(<[_]>::len), Some(0));
}

/// Task 024, case 52 (B3, and B2 for the second call): two seeds that differ only in the call
/// are not equal, and the place of the call among the other calls does not matter.
#[test]
fn equality_of_a_seed_of_an_attempt_takes_the_log_stop_in() {
    let with = full_attempt().log_stop(LogStopCause::WriteFailed);
    assert_ne!(with, full_attempt());
    assert_eq!(with, with.clone());
    assert_eq!(with.clone().log_stop(LogStopCause::WriteFailed), with);

    let begun = ts("2026-12-05T00:00:01.000Z");
    let first = AttemptSeed::new(2, begun)
        .log_stop(LogStopCause::WriteFailed)
        .process(4242, "start-1")
        .detail("the result check failed")
        .reason(FailureReason::CheckFailed)
        .signal(15)
        .exit_code(3)
        .ended_at(ts("2026-12-05T00:01:59.000Z"))
        .line(ts("2026-12-05T00:00:02.000Z"), LogStream::Out, "first")
        .line(ts("2026-12-05T00:00:03.000Z"), LogStream::Err, "second");
    assert_eq!(first, with);

    let without = AttemptSeed::new(2, begun)
        .line(ts("2026-12-05T00:00:02.000Z"), LogStream::Out, "first")
        .process(4242, "start-1")
        .exit_code(3)
        .ended_at(ts("2026-12-05T00:01:59.000Z"))
        .signal(15)
        .detail("the result check failed")
        .reason(FailureReason::CheckFailed)
        .line(ts("2026-12-05T00:00:03.000Z"), LogStream::Err, "second");
    assert_eq!(without, full_attempt());
    assert_ne!(without, with);
}
