//! Retries: the decision from a step state and the settings alone, the growth of the wait
//! at the engine, the result that is read once, a retry that comes due while the run
//! halts, the line of the log, the order of retries that are due together, and a step with
//! a `check`.
//!
//! The numbers in the names are the unit cases of `test-cases.md` of the task.

use std::num::NonZeroU32;

use pero_contracts::state::{FailureReason, RunStatus, StateFile, StepState, StepStatus};
use pero_contracts::workflow::StepSettings;
use pero_contracts::{Duration, RunId, Timestamp};
use pero_state::RunStore;

use super::broken::{RECORDER, record_the_log};
use super::support::{Bench, TOKEN_VALUE, at, demo, interval, key, names, rid, start, t0, w};
use crate::attempt::{open, record_lost, record_start_failure};
use crate::retry::retry_at;
use crate::{RunError, RunStart, retry_delay};

// ---------------------------------------------------------------------- the decision

fn settings(attempts: u32, delay: u64, backoff: u32) -> StepSettings {
    StepSettings {
        timeout: Some(Duration::from_secs(60)),
        attempts: NonZeroU32::new(attempts).unwrap(),
        delay: Duration::from_secs(delay),
        backoff: NonZeroU32::new(backoff).unwrap(),
        grace: Duration::from_secs(60),
        safe_to_restart: false,
    }
}

/// A step state whose attempts all started at T0 and ended with these reasons at these
/// seconds after T0. The status is the one that the start of the last attempt left.
fn state_with(ends: &[(FailureReason, u64)]) -> StepState {
    let attempts = ends
        .iter()
        .zip(1..)
        .map(|((reason, secs), number)| {
            let mut attempt = open(number, t0());
            attempt.ended_at = Some(at(*secs));
            attempt.reason = Some(*reason);
            attempt
        })
        .collect();
    StepState {
        format: StepState::FORMAT,
        run_id: rid().run_id,
        step: key("a"),
        status: StepStatus::Running,
        not_run: None,
        reused_from: None,
        retry_at: None,
        invocation: None,
        attempts,
    }
}

const RETRIED: [FailureReason; 5] = [
    FailureReason::ExitCode,
    FailureReason::Signal,
    FailureReason::Timeout,
    FailureReason::CheckFailed,
    FailureReason::StartFailed,
];

/// Case 28 (RT2, RT3, RT4, RT9): every reason, with an attempt left and without one.
/// `check_failed` is among the retried reasons although no run of this task produces it.
#[test]
fn case_28_every_reason_with_an_attempt_left_and_without_one() {
    let not_retried = [FailureReason::Lost, FailureReason::Stopped];
    for reason in RETRIED.into_iter().chain(not_retried) {
        // Every reason of the contract is in one of the two lists.
        let retried = match reason {
            FailureReason::ExitCode
            | FailureReason::Signal
            | FailureReason::Timeout
            | FailureReason::CheckFailed
            | FailureReason::StartFailed => true,
            FailureReason::Lost | FailureReason::Stopped => false,
        };
        assert_eq!(retried, RETRIED.contains(&reason), "{reason}");
        let state = state_with(&[(reason, 5)]);

        let left = retry_at(&state, &settings(2, 30, 2));
        assert_eq!(
            left,
            retried.then(|| at(35)),
            "{reason} with an attempt left"
        );
        let many = retry_at(&state, &settings(u32::MAX, 30, 2));
        assert_eq!(many, retried.then(|| at(35)), "{reason} with many left");
        let none = retry_at(&state, &settings(1, 30, 2));
        assert_eq!(none, None, "{reason} without an attempt left");
    }
}

/// Case 28 (RT3, DL3): every attempt in the state counts, a start failure included, and
/// the wait grows with the number of the attempt that ended.
#[test]
fn case_28_earlier_start_failures_use_up_the_attempts() {
    let state = state_with(&[
        (FailureReason::StartFailed, 0),
        (FailureReason::StartFailed, 30),
        (FailureReason::ExitCode, 100),
    ]);
    assert_eq!(retry_at(&state, &settings(3, 30, 2)), None);
    assert_eq!(retry_at(&state, &settings(2, 30, 2)), None);
    // The third attempt ended: 30 s × 2 × 2 after its end.
    assert_eq!(retry_at(&state, &settings(4, 30, 2)), Some(at(220)));
    assert_eq!(retry_at(&state, &settings(4, 30, 1)), Some(at(130)));
    assert_eq!(retry_at(&state, &settings(4, 0, 9)), Some(at(100)));
}

/// Case 28 (RT5, DL3, DL4): the moment counts from the end that the attempt names, for a
/// start failure from its start, and it stops at `Timestamp::MAX`. The decision takes no
/// clock and no run: the step state and the settings are all it is given.
#[test]
fn case_28_the_moment_counts_from_the_end_of_the_attempt() {
    let mut state = state_with(&[(FailureReason::ExitCode, 5)]);
    // The attempt started at T0; its start does not enter.
    assert_eq!(state.attempts[0].started_at, t0());
    assert_eq!(retry_at(&state, &settings(2, 30, 1)), Some(at(35)));

    let mut refused = open(2, at(40));
    record_start_failure(&mut refused, "why".to_owned());
    state.attempts.push(refused);
    assert_eq!(retry_at(&state, &settings(3, 30, 2)), Some(at(100)));

    let far = settings(3, u64::MAX, 1);
    assert_eq!(retry_at(&state, &far), Some(Timestamp::MAX));

    // A lost attempt that is recorded through the engine's own function is not retried.
    let mut lost = open(3, at(100));
    record_lost(&mut lost, at(101), "gone".to_owned());
    state.attempts.push(lost);
    assert_eq!(retry_at(&state, &settings(9, 30, 2)), None);
}

/// RT4: nothing is decided for a step without an attempt, and for an attempt that has
/// not ended or has no reason.
#[test]
fn a_state_without_an_ended_failed_attempt_is_not_retried() {
    let mut state = state_with(&[]);
    assert_eq!(retry_at(&state, &settings(3, 30, 2)), None);
    state.attempts.push(open(1, t0()));
    assert_eq!(retry_at(&state, &settings(3, 30, 2)), None);
    state.attempts[0].ended_at = Some(at(5));
    state.attempts[0].exit_code = Some(0);
    assert_eq!(retry_at(&state, &settings(3, 30, 2)), None);
}

/// DL1, DL2: the table of the specification.
#[test]
fn the_delay_is_a_power_and_stops_at_the_largest_number() {
    let rows: [(u64, u32, u32, u64); 12] = [
        (30, 2, 1, 30),
        (30, 2, 2, 60),
        (30, 2, 3, 120),
        (30, 2, 0, 30),
        (30, 1, 1_000, 30),
        (0, u32::MAX, u32::MAX, 0),
        (1, 2, 64, 9_223_372_036_854_775_808),
        (1, 2, 65, u64::MAX),
        (1, u32::MAX, 3, 18_446_744_065_119_617_025),
        (1, u32::MAX, 4, u64::MAX),
        (u64::MAX, 2, 2, u64::MAX),
        (3, 3, u32::MAX, u64::MAX),
    ];
    for (delay, backoff, ended, secs) in rows {
        assert_eq!(
            retry_delay(
                Duration::from_secs(delay),
                NonZeroU32::new(backoff).unwrap(),
                ended
            ),
            Duration::from_secs(secs),
            "{delay} s, multiplier {backoff}, after attempt {ended}"
        );
    }
}

// ---------------------------------------------------------------------- the engine

/// Case 28, at the engine (DL1, DL3): four attempts with a delay of 30 s and the
/// multiplier 2 wait 30 s, 60 s and 120 s. A delay that grows by a fixed step would give
/// 90 s for the third wait: the first two waits cannot tell the two rules apart.
#[tokio::test(flavor = "local")]
async fn case_28_the_third_wait_of_a_run_is_a_power_of_the_multiplier() {
    let bench = Bench::new(
        "steps:\n  - {id: a, run: echo a, retries: {attempts: 4, delay: 30s, backoff: 2}}\n",
    )
    .await;
    let run = bench.engine().start_run(start()).await.unwrap();

    // Each attempt ends 5 s after it started; the waits are 30 s, 60 s and 120 s.
    let mut now = 0;
    for (number, wait) in [(1, 30), (2, 60), (3, 120)] {
        bench.events.seen_times("a running", 2 * number).await;
        now += 5;
        bench.clock.set(at(now));
        bench.launcher.end("a", 1);
        bench.events.seen_times("a waiting_for_retry", number).await;

        let state = bench.step("a").await;
        assert_eq!(state.status, StepStatus::WaitingForRetry);
        assert_eq!(
            state.retry_at,
            Some(at(now + wait)),
            "after attempt {number}"
        );
        assert_eq!(bench.clock.pending_sleeps(), 1);
        assert_eq!(bench.clock.next_deadline(), Some(at(now + wait)));
        now += wait;
        bench.clock.set(at(now));
    }
    assert_eq!(now, 225);

    bench.events.seen_times("a running", 8).await;
    bench.launcher.end("a", 1);
    assert_eq!(run.end().await.unwrap(), RunStatus::Failed);
    let state = bench.step("a").await;
    assert_eq!(state.status, StepStatus::Failed);
    assert_eq!(state.retry_at, None);
    assert_eq!(state.attempts.len(), 4);
    let launches = bench.launcher.launches.borrow();
    let numbers: Vec<u32> = launches.iter().map(|launch| launch.attempt).collect();
    assert_eq!(numbers, [1, 2, 3, 4]);
    assert_eq!(bench.clock.pending_sleeps(), 0);
}

/// Case 29 (200 E2): the result of an attempt is read once, for an attempt that is
/// retried, for one that succeeds and for one that fails for good; and a later attempt
/// reads the result of its own number.
#[tokio::test(flavor = "local")]
async fn case_29_the_result_of_every_attempt_is_read_once() {
    let bench = Bench::new(
        "steps:\n  - {id: a, run: echo a, retries: {attempts: 2}}\n  - {id: b, run: echo b}\n",
    )
    .await;
    let run = bench.engine().start_run(start()).await.unwrap();
    bench.events.seen_times("b running", 2).await;

    bench.launcher.end("a", 1);
    // The delay is zero, so the second attempt starts without a move of the clock.
    bench.events.seen_times("a running", 4).await;
    bench.launcher.end("b", 0);
    bench.events.seen("b success").await;
    bench.launcher.end("a", 1);
    assert_eq!(run.end().await.unwrap(), RunStatus::Failed);

    assert_eq!(
        *bench.store.results_read.borrow(),
        names(&["a 1", "b 1", "a 2"])
    );
    assert_eq!(bench.events.count("a waiting_for_retry"), 1);
    assert_eq!(bench.events.count("a failed"), 1);
}

/// Case 30 (HL4, 200 Z1), the twin of the third test of `halted.rs` for a broken run: the
/// permit of `b` is granted in the same turn in which the end of `a` arrives, and the
/// store refuses the write of that end. `b` does not start and its permit is given back.
///
/// No statement of 200 or of 201 gives the order in which an end and a permit that reach
/// the run task in the same poll are taken. The engine takes the ends first, and this test
/// pins that: with the permit first, `b` would have started before the run broke.
#[tokio::test(flavor = "local")]
async fn case_30_a_permit_that_comes_with_an_end_whose_write_is_refused_starts_nothing() {
    let bench = Bench::new("steps:\n  - {id: a, run: echo a}\n  - {id: b, run: echo b}\n").await;
    bench.launcher.at_once("b");
    bench.store.refuse("a success");
    let gate = bench.gate();
    let run = bench.gated(&gate).start_run(start()).await.unwrap();
    gate.grant("run");
    gate.grant("a");
    bench.events.seen_times("a running", 2).await;
    assert_eq!(bench.events.count("ask b"), 1);

    // Nothing is polled between the end of `a` and the grant for `b`.
    bench.launcher.end("a", 0);
    gate.grant("b");
    let error = run.end().await.unwrap_err();

    assert!(matches!(error, RunError::WriteStepState { step, .. } if step == key("a")));
    assert_eq!(
        bench.events.after("a success"),
        names(&["drop a", "drop b", "drop run"])
    );
    assert_eq!(bench.launcher.launched(), ["a"]);
    let b = bench.step("b").await;
    assert_eq!(b.status, StepStatus::Waiting);
    assert!(b.attempts.is_empty());
}

/// What the two tests below share: `a` waits for its retry, which is due at T0 + 35 s,
/// while `b` runs. The gate has a second permit for `a` ready, and a second attempt of `a`
/// would end at once, so a retry that is wrongly asked for ends the run and fails the
/// comparison instead of leaving the test waiting.
const BESIDE: &str = "steps:\n  - {id: a, run: echo a, retries: {attempts: 2, delay: 30s}}\n  - {id: b, run: echo b}\n";

async fn a_waits_while_b_runs(bench: &Bench) -> crate::StartedRun {
    let gate = bench.gate();
    let run = bench.gated(&gate).start_run(start()).await.unwrap();
    for what in ["run", "a", "b"] {
        gate.grant(what);
    }
    bench.events.seen_times("b running", 2).await;
    bench.clock.set(at(5));
    bench.launcher.end("a", 1);
    bench.events.seen("drop a").await;
    assert_eq!(bench.clock.next_deadline(), Some(at(35)));
    gate.grant("a");
    bench.launcher.at_once("a");
    run
}

async fn a_still_waits(bench: &Bench) {
    assert_eq!(bench.events.count("ask a"), 1);
    assert_eq!(bench.launcher.launched(), ["a", "b"]);
    let a = bench.step("a").await;
    assert_eq!(a.status, StepStatus::WaitingForRetry);
    assert_eq!(a.retry_at, Some(at(35)));
    assert_eq!(a.attempts.len(), 1);
}

/// Case 30 (HL1, HL4, 200 Z1): the retry of `a` comes due in the same poll in which the
/// end of `b` arrives, and the store refuses the write of that end. The gate is not asked
/// for `a` again, and `a` stays `waiting_for_retry`.
///
/// No statement gives the order in which an end and a due retry of the same poll are
/// taken. The engine takes the ends first, and this test pins that: with the retry first,
/// the gate would have been asked before the run broke, and the request dropped afterwards.
#[tokio::test(flavor = "local")]
async fn case_30_a_retry_that_is_due_with_an_end_whose_write_is_refused_is_not_asked_for() {
    let bench = Bench::new(BESIDE).await;
    bench.store.refuse("b success");
    let run = a_waits_while_b_runs(&bench).await;

    // Nothing is polled between the move of the clock and the end of `b`.
    bench.clock.set(at(35));
    bench.launcher.end("b", 0);
    let error = run.end().await.unwrap_err();

    assert!(matches!(error, RunError::WriteStepState { step, .. } if step == key("b")));
    assert_eq!(
        bench.events.after("b success"),
        names(&["drop b", "drop run"])
    );
    a_still_waits(&bench).await;
}

/// Case 30 (HL1, 200 L2): the same with an attempt of `b` that is lost in that poll. The
/// order of the end and the due retry is pinned as in the test above.
#[tokio::test(flavor = "local")]
async fn case_30_a_retry_that_is_due_with_the_end_of_a_lost_attempt_is_not_asked_for() {
    let bench = Bench::new(BESIDE).await;
    let run = a_waits_while_b_runs(&bench).await;

    bench.clock.set(at(35));
    bench.launcher.end_without("b");
    assert_eq!(run.end().await.unwrap(), RunStatus::NeedsAttention);

    assert_eq!(
        bench.events.after("b lost"),
        names(&["drop b", "run needs_attention", "drop run"])
    );
    a_still_waits(&bench).await;
}

/// HL1: a wait that has not completed is dropped with its sleep when the run breaks, and
/// a later move of the clock brings nothing.
#[tokio::test(flavor = "local")]
async fn a_wait_is_dropped_with_its_sleep_when_the_run_breaks() {
    let bench = Bench::new(BESIDE).await;
    bench.store.refuse("b success");
    let run = a_waits_while_b_runs(&bench).await;
    assert_eq!(bench.clock.pending_sleeps(), 1);

    bench.launcher.end("b", 0);
    assert!(run.end().await.is_err());
    assert_eq!(bench.clock.pending_sleeps(), 0);
    bench.clock.set(at(35));
    for _ in 0..32 {
        tokio::task::yield_now().await;
    }
    a_still_waits(&bench).await;
}

/// Case 31 (LG1, LG2, 200 I2): one line at `info` for every write of `waiting_for_retry`,
/// with the run, the step, the number of the attempt, its reason and `retry_at`, and with
/// no detail, no command text and no secret value.
#[tokio::test(flavor = "local")]
async fn case_31_every_write_of_waiting_for_retry_is_logged_once() {
    record_the_log();
    let bench = Bench::new(
        "steps:\n  - {id: a, run: echo hidden-command, secrets: [TOKEN], retries: {attempts: 3, delay: 30s, backoff: 2}}\n  - {id: b, run: echo hidden-command, workdir: missing-201, retries: {attempts: 2, delay: 10s}}\n",
    )
    .await;
    // An entropy that no other test uses: the lines of this run are found by its id.
    let by = pero_contracts::state::Actor::Daemon;
    let run = bench
        .engine()
        .start_run(RunStart::manual(demo(), w(), by, interval(), 201))
        .await
        .unwrap();
    let id = RunId::new(t0(), 201).to_string();
    let run_ref = run.run_ref().clone();
    assert_eq!(run_ref.run_id.to_string(), id);

    // `b` has no working directory: its first attempt fails at T0 and is due at T0 + 10 s.
    bench.events.seen("b waiting_for_retry").await;
    bench.events.seen_times("a running", 2).await;
    bench.clock.set(at(5));
    bench.launcher.end("a", 1);
    bench.events.seen("a waiting_for_retry").await;
    bench.clock.set(at(35));
    bench.events.seen("b failed").await;
    bench.events.seen_times("a running", 4).await;
    bench.clock.set(at(40));
    bench.launcher.end("a", 1);
    bench.events.seen_times("a waiting_for_retry", 2).await;
    bench.clock.set(at(100));
    bench.events.seen_times("a running", 6).await;
    bench.launcher.end("a", 0);
    assert_eq!(run.end().await.unwrap(), RunStatus::Failed);
    assert_eq!(bench.events.count("b waiting_for_retry"), 1);

    let b = bench
        .files
        .step_state(&run_ref, &key("b"))
        .await
        .unwrap()
        .unwrap();
    let details: Vec<String> = b
        .attempts
        .iter()
        .map(|attempt| attempt.detail.clone().unwrap())
        .collect();
    assert_eq!(details.len(), 2);
    assert!(details[0].contains("missing-201"), "{details:?}");

    let lines = RECORDER.lines_of(&id);
    for (_, line) in &lines {
        assert!(!line.contains(TOKEN_VALUE), "{line}");
        assert!(!line.contains("hidden-command"), "{line}");
        assert!(!line.contains("missing-201"), "{line}");
        assert!(!line.contains(&details[0]), "{line}");
        assert!(!line.chars().any(char::is_control), "{line:?}");
    }
    let info: Vec<&str> = lines
        .iter()
        .filter(|(level, _)| *level == log::Level::Info)
        .map(|(_, line)| line.as_str())
        .collect();
    let head = format!("run {id} of the workflow w in the space demo");
    assert_eq!(
        info[1..],
        [
            format!(
                "{head}, step b, attempt 1: ended with the reason start_failed, the next attempt is due at 2026-12-25T03:00:10.000Z"
            ),
            format!(
                "{head}, step a, attempt 1: ended with the reason exit_code, the next attempt is due at 2026-12-25T03:00:35.000Z"
            ),
            format!(
                "{head}, step a, attempt 2: ended with the reason exit_code, the next attempt is due at 2026-12-25T03:01:40.000Z"
            ),
            format!("{head}: ended as failed"),
        ]
    );
    assert!(info[0].ends_with("created from version 1"), "{info:?}");
    // The attempts that failed for good are not logged as retries, at any level.
    let retries = lines
        .iter()
        .filter(|(_, line)| line.contains("the next attempt is due"))
        .count();
    assert_eq!(retries, 3);
}

/// Case 32 (WT3): three steps whose waits complete by one move of the clock are asked for
/// and started in the order of the file, whatever the order in which their attempts ended.
#[tokio::test(flavor = "local")]
async fn case_32_retries_that_are_due_together_go_in_the_order_of_the_file() {
    let bench = Bench::new(
        "steps:\n  - {id: a, run: echo a, retries: {attempts: 2, delay: 30s}}\n  - {id: b, run: echo b, retries: {attempts: 2, delay: 30s}}\n  - {id: c, run: echo c, retries: {attempts: 2, delay: 30s}}\n",
    )
    .await;
    let gate = bench.gate();
    let run = bench.gated(&gate).start_run(start()).await.unwrap();
    for what in ["run", "a", "b", "c"] {
        gate.grant(what);
    }
    bench.events.seen_times("c running", 2).await;

    // The attempts end in the order c, a, b, so the waits are held in that order.
    for (step, secs) in [("c", 5), ("a", 6), ("b", 7)] {
        bench.clock.set(at(secs));
        bench.launcher.end(step, 1);
        bench.events.seen(&format!("drop {step}")).await;
    }
    assert_eq!(bench.clock.pending_sleeps(), 3);
    assert_eq!(bench.step("c").await.retry_at, Some(at(35)));
    assert_eq!(bench.step("b").await.retry_at, Some(at(37)));

    for what in ["c", "b", "a"] {
        gate.grant(what);
    }
    bench.clock.set(at(40));
    bench.events.seen_times("c running", 4).await;
    assert_eq!(
        bench.events.after("drop b"),
        names(&[
            "ask a",
            "ask b",
            "ask c",
            "a running",
            "start a",
            "a running",
            "b running",
            "start b",
            "b running",
            "c running",
            "start c",
            "c running",
        ])
    );

    for step in ["a", "b", "c"] {
        bench.launcher.end(step, 0);
    }
    assert_eq!(run.end().await.unwrap(), RunStatus::Success);
    let launches = bench.launcher.launches.borrow();
    let order: Vec<String> = launches
        .iter()
        .map(|launch| format!("{} {}", launch.step, launch.attempt))
        .collect();
    assert_eq!(order, names(&["a 1", "b 1", "c 1", "a 2", "b 2", "c 2"]));
}

/// The workflow of case 44 of 205: neither file of the `check` exists.
const CHECKED: &str = "steps:\n  - {id: a, run: echo a, check: {file: result.json, schema: schema.json}, retries: {attempts: 2, delay: 30s}}\n";

/// Case 44 of 205, in the place of case 33 of 201 (CK13, CK1, 201 RT2): an engine without
/// a checker fails the check of an attempt that exits with 0, with a reason that says so,
/// and the reason is retried like any other.
///
/// The test compares at the write `a waiting_for_retry` and does not await the end of the
/// run: the step waits for its retry on a clock that nobody moves.
#[tokio::test(flavor = "local")]
async fn case_44_an_engine_without_a_checker_fails_the_check_and_the_step_is_retried() {
    let bench = Bench::new(CHECKED).await;
    let _run = bench.engine().start_run(start()).await.unwrap();
    bench.events.seen_times("a running", 2).await;
    bench.clock.set(at(5));
    bench.launcher.end("a", 0);
    bench.events.seen("a waiting_for_retry").await;

    let state = bench.step("a").await;
    assert_eq!(state.status, StepStatus::WaitingForRetry);
    assert_eq!(state.retry_at, Some(at(35)));
    assert_eq!(state.attempts.len(), 1);
    assert_eq!(state.attempts[0].ended_at, Some(at(5)));
    assert_eq!(state.attempts[0].exit_code, Some(0));
    assert_eq!(state.attempts[0].signal, None);
    assert_eq!(state.attempts[0].reason, Some(FailureReason::CheckFailed));
    assert_eq!(
        state.attempts[0].detail.as_deref(),
        Some("the result check could not be made: this engine has no result checker")
    );
    // The sleep of the check is gone: the one that is left is the wait for the retry.
    assert_eq!(bench.clock.pending_sleeps(), 1);
    assert_eq!(bench.clock.next_deadline(), Some(at(35)));
    assert_eq!(bench.launcher.launched(), ["a"]);
}

/// Case 44 of 205 (CK1): the same start with the code 1. No check is due for an attempt
/// that failed anyway: the reason is that of the exit, and there is no `detail`.
#[tokio::test(flavor = "local")]
async fn case_44_an_attempt_that_failed_anyway_is_not_checked() {
    let bench = Bench::new(CHECKED).await;
    let _run = bench.engine().start_run(start()).await.unwrap();
    bench.events.seen_times("a running", 2).await;
    bench.clock.set(at(5));
    bench.launcher.end("a", 1);
    bench.events.seen("a waiting_for_retry").await;

    let state = bench.step("a").await;
    assert_eq!(state.status, StepStatus::WaitingForRetry);
    assert_eq!(state.retry_at, Some(at(35)));
    assert_eq!(state.attempts.len(), 1);
    assert_eq!(state.attempts[0].exit_code, Some(1));
    assert_eq!(state.attempts[0].reason, Some(FailureReason::ExitCode));
    assert_eq!(state.attempts[0].detail, None);
}
