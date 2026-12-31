//! Cases 33 to 39: the setter `AttemptSeed::log_stop` of the stub of `pero-api`, and the
//! answers of a stub for an attempt with the member (specification, I2, B1 to B4, V1, V2 and
//! V4, and the seed of section 6).
//!
//! These seven cases call the setter of section 4.2. If the setter ever leaves this task, they
//! leave with it.
//!
//! Every seed is built through the functions of the seed and of the builders of 154, 151 and
//! 158, never as a literal of a state document. An answer is compared with a text of the
//! specification, byte for byte.

use std::sync::Arc;

use pero_api::stub::{AttemptSeed, RunSeed, Seed, SeedError, StepSeed, Stub};
use pero_contracts::api::{
    AccessLevel, ManagedBy, RunDetail, RunRef, RunShowRequest, STATUS_OK, decode_response,
    encode_response,
};
use pero_contracts::state::{LogStopCause, RunStatus, StepStatus};
use pero_contracts::step_log::LogStream;
use pero_contracts::{Interval, ManualClock, SpaceName, StepId, Timestamp, WorkflowName};

use crate::support::{ALICE, assert_exactly, call, replaced, show, ts};
use crate::values::{COPY, D1, D2, L, LOG, MEMBER_WITH_COMMA, SHOW};

/// The space of the seed.
fn team() -> SpaceName {
    SpaceName::new("team").unwrap()
}

/// The address of the run of the seed.
fn address() -> RunRef {
    RunRef {
        space: team(),
        workflow: WorkflowName::new("log-demo").unwrap(),
        run_id: "2026-12-05T00-00-00Z_0000".parse().unwrap(),
    }
}

/// The interval of the run of the seed.
fn interval() -> Interval {
    Interval::new(ts("2026-12-04T00:00:00Z"), ts("2026-12-05T00:00:00Z")).unwrap()
}

/// `t` of the test cases: when the attempt of the seed started.
fn t() -> Timestamp {
    ts("2026-12-05T00:00:01Z")
}

/// The attempt of the seed, without the call of `log_stop`.
fn attempt_without() -> AttemptSeed {
    AttemptSeed::new(1, t())
        .ended_at(ts("2026-12-05T00:01:59Z"))
        .exit_code(0)
        .line(ts("2026-12-05T00:00:02Z"), LogStream::Out, "first")
        .line(ts("2026-12-05T00:00:03Z"), LogStream::Err, "second")
}

/// The attempt of the seed, with the call of `log_stop`, as D1 has it.
fn attempt_with() -> AttemptSeed {
    attempt_without().log_stop(LogStopCause::WriteFailed)
}

/// The step `only` with this status and this attempt.
fn only(status: StepStatus, attempt: AttemptSeed) -> StepSeed {
    StepSeed::new(StepId::new("only").unwrap(), status).attempt(attempt)
}

/// The run of the seed with this attempt: it succeeded and has ended.
fn run_of(attempt: AttemptSeed) -> RunSeed {
    RunSeed::new(&address(), 1, COPY, RunStatus::Success, interval())
        .ended_at(ts("2026-12-05T00:02:00Z"))
        .step(only(StepStatus::Success, attempt))
}

/// The run of the seed of D2: the run and the step are running, and the attempt has no end
/// and the member.
fn run_of_d2() -> RunSeed {
    RunSeed::new(&address(), 1, COPY, RunStatus::Running, interval()).step(only(
        StepStatus::Running,
        AttemptSeed::new(1, t()).log_stop(LogStopCause::WriteFailed),
    ))
}

/// `Stub::new` of the seed of section 6 with this run: the user 1001 with the name `alice`,
/// the space `team`, managed by its folder, `alice` a reader of `team`, and a `ManualClock`
/// at `2026-12-25T03:00:00Z`, which no case moves.
fn new_stub(run: RunSeed) -> Result<Stub, SeedError> {
    let seed = Seed::new()
        .user(ALICE, "alice")
        .space(&team(), ManagedBy::Folder)
        .grant(&team(), "alice", AccessLevel::Reader)
        .run(run);
    Stub::new(
        seed,
        Arc::new(ManualClock::new(ts("2026-12-25T03:00:00Z"))),
    )
}

/// “The stub with the member” and “the stub without the member” of the test cases: a stub of
/// this run, which must be accepted.
#[track_caller]
fn stub_of(run: RunSeed) -> Stub {
    match new_stub(run) {
        Ok(stub) => stub,
        Err(error) => panic!("the seed is refused: {error:?}"),
    }
}

/// D0: D1 without the text `,"log_stop":"write_failed"`.
fn d0() -> String {
    replaced(D1, MEMBER_WITH_COMMA, "")
}

#[test]
fn case_33_the_setter_sets_the_member_of_the_attempt_and_nothing_else() {
    assert_eq!(COPY.len(), 75, "the copy of the workflow of the seed");

    let with = run_of(attempt_with()).step_states();
    let without = run_of(attempt_without()).step_states();
    assert_eq!(with.len(), 1);
    assert_eq!(without.len(), 1);
    assert_eq!(with[0].attempts.len(), 1);
    assert_eq!(without[0].attempts.len(), 1);

    assert_eq!(
        with[0].attempts[0].log_stop,
        Some(LogStopCause::WriteFailed)
    );
    assert_eq!(without[0].attempts[0].log_stop, None);

    let mut cleared = with[0].clone();
    cleared.attempts[0].log_stop = None;
    assert_eq!(cleared, without[0]);
}

/// The case holds that the setter leaves the log of the seed as it is, and that the log has
/// two entries. It does not compare the two entries with the lines of the seed (design
/// review 1, finding 4); case 38 holds them, as the answer L of `run_log`.
#[test]
fn case_34_the_setter_leaves_the_log_of_the_seed_as_it_is() {
    let with = attempt_with();
    let without = attempt_without();
    assert_eq!(with.log(), without.log());
    assert_eq!(with.log().map(<[_]>::len), Some(2));
    assert_eq!(without.log().map(<[_]>::len), Some(2));
}

#[test]
fn case_35_equality_takes_the_member_in() {
    assert_ne!(attempt_with(), attempt_without());
    assert_eq!(attempt_with(), attempt_with());

    // The order of the call among the calls of other setters does not matter.
    assert_eq!(
        AttemptSeed::new(1, t())
            .log_stop(LogStopCause::WriteFailed)
            .exit_code(0),
        AttemptSeed::new(1, t())
            .exit_code(0)
            .log_stop(LogStopCause::WriteFailed)
    );

    // Called twice with the same cause, it is as called once.
    assert_eq!(
        AttemptSeed::new(1, t())
            .log_stop(LogStopCause::WriteFailed)
            .log_stop(LogStopCause::WriteFailed),
        AttemptSeed::new(1, t()).log_stop(LogStopCause::WriteFailed)
    );
}

#[test]
fn case_36_run_show_answers_with_the_member() {
    let run = run_of(attempt_with());
    let stub = stub_of(run.clone());

    let answer = call(&stub, "run_show", SHOW);
    assert_exactly("run_show of the stub with the member", &answer, D1);

    // The same bytes as the functions of the contract give for the documents of the seed.
    let definition = match pero_workflow::parse(COPY) {
        Ok(definition) => definition,
        Err(error) => panic!("the copy of the seed does not read: {error:?}"),
    };
    let (_, expected) = encode_response::<RunShowRequest>(&Ok(RunDetail::new(
        run.state(),
        run.context(),
        &definition,
        run.step_states(),
    )));
    assert!(
        answer.1 == expected,
        "the answer is not what RunDetail::new gives:\n  the answer is {}\n  expected      {}",
        show(&answer),
        String::from_utf8_lossy(&expected)
    );
}

#[test]
fn case_37_run_show_answers_without_the_member_as_before() {
    let d0 = d0();
    assert_eq!(d0.len(), 743, "D0 of the specification");

    let stub = stub_of(run_of(attempt_without()));
    let answer = call(&stub, "run_show", SHOW);
    assert_exactly("run_show of the stub without the member", &answer, &d0);
}

#[test]
fn case_38_run_log_answers_the_same_with_and_without_the_member() {
    assert!(!L.contains("log_stop"), "L of the specification");

    let with = call(&stub_of(run_of(attempt_with())), "run_log", LOG);
    assert_exactly("run_log of the stub with the member", &with, L);

    let without = call(&stub_of(run_of(attempt_without())), "run_log", LOG);
    assert_exactly("run_log of the stub without the member", &without, L);

    assert_eq!(with, without);
}

/// The case freezes what the stub does with a seed that no daemon writes: an attempt that has
/// not ended and has the member (design review 1, finding 6; statement B4).
#[test]
fn case_39_the_stub_checks_nothing_about_the_member() {
    let stub = match new_stub(run_of_d2()) {
        Ok(stub) => stub,
        Err(error) => panic!("Stub::new refuses the seed of D2: {error:?}"),
    };

    let answer = call(&stub, "run_show", SHOW);
    assert_exactly("run_show of the stub of D2", &answer, D2);

    let detail = match decode_response::<RunShowRequest>(STATUS_OK, &answer.1) {
        Ok(detail) => detail,
        Err(error) => panic!("the answer was not read: {error:?}: {}", show(&answer)),
    };
    assert_eq!(detail.steps[0].attempts[0].ended_at, None);
    assert_eq!(
        detail.steps[0].attempts[0].log_stop,
        Some(LogStopCause::WriteFailed)
    );
}
