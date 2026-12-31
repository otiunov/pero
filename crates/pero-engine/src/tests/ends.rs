//! How an attempt ends: the table of the results, the end time, an error of the wait, and
//! a second lost step.

use pero_contracts::state::{
    Exit, FailureReason, LogStopCause, RunStatus, StateFile, StepResult, StepStatus, StopCause,
};

use super::support::{Bench, at, key, names, rid, start, t0};
use crate::attempt::{open, record_lost, record_result, record_start_failure};
use crate::{DETAIL_NO_RESULT, RunError};

const ONE: &str = "steps:\n  - {id: a, run: echo a}\n";
const PAR: &str =
    "steps:\n  - {id: a, run: echo a}\n  - {id: b, run: echo b}\n  - {id: c, run: echo c}\n";

fn result(exit: Exit, stop: Option<StopCause>) -> StepResult {
    StepResult {
        format: StepResult::FORMAT,
        run_id: rid().run_id,
        step: key("a"),
        attempt: 1,
        started_at: t0(),
        ended_at: at(5),
        exit,
        stop,
        log_stop: None,
    }
}

/// E2: the result of an attempt is read once, also when the wait answered with an error
/// and when no result is there.
#[tokio::test(flavor = "local")]
async fn the_result_of_an_attempt_is_read_once() {
    let bench = Bench::new(PAR).await;
    bench.launcher.fail_wait("b");
    let run = bench.engine().start_run(start()).await.unwrap();
    bench.events.seen_times("c running", 2).await;
    bench.launcher.end("a", 0);
    bench.events.seen("a success").await;
    bench.launcher.end("b", 1);
    bench.events.seen("b failed").await;
    bench.launcher.end_without("c");
    assert_eq!(run.end().await.unwrap(), RunStatus::NeedsAttention);
    assert_eq!(
        *bench.store.results_read.borrow(),
        names(&["a 1", "b 1", "c 1"])
    );
}

/// Case 74 (E3): every exit with every value of `stop`.
#[test]
fn case_74_the_table_of_the_results() {
    // The exit, and what it writes: the code, the signal, the detail, the reason by the exit.
    let exits = [
        (Exit::Exited { code: 0 }, Some(0), None, None, None),
        (
            Exit::Exited { code: 3 },
            Some(3),
            None,
            None,
            Some(FailureReason::ExitCode),
        ),
        (
            Exit::Signaled { signal: 15 },
            None,
            Some(15),
            None,
            Some(FailureReason::Signal),
        ),
        (
            Exit::NotStarted {
                error: "no\tshell\nhere".to_owned(),
            },
            None,
            None,
            Some("no\u{fffd}shell\u{fffd}here"),
            Some(FailureReason::StartFailed),
        ),
    ];
    let stops = [
        (None, None),
        (Some(StopCause::Timeout), Some(FailureReason::Timeout)),
        (Some(StopCause::Requested), Some(FailureReason::Stopped)),
    ];
    for (exit, code, signal, detail, by_exit) in &exits {
        for (stop, by_stop) in stops {
            let mut attempt = open(1, t0());
            let status = record_result(&mut attempt, &result(exit.clone(), stop));
            let what = format!("{exit:?} with the stop {stop:?}");

            let reason = by_stop.or(*by_exit);
            assert_eq!(attempt.reason, reason, "{what}");
            let expected = if reason.is_none() {
                StepStatus::Success
            } else {
                StepStatus::Failed
            };
            assert_eq!(status, expected, "{what}");
            assert_eq!(attempt.exit_code, *code, "{what}");
            assert_eq!(attempt.signal, *signal, "{what}");
            assert_eq!(attempt.detail.as_deref(), *detail, "{what}");
            assert_eq!(attempt.ended_at, Some(at(5)), "{what}");
            assert_eq!(attempt.started_at, t0(), "{what}");
            assert_eq!(attempt.log_stop, None, "{what}");
            assert_eq!(attempt.process, None, "{what}");
        }
    }
}

/// T1, T4: the log stop is copied and decides nothing.
#[test]
fn the_log_stop_of_a_result_is_copied_and_decides_nothing() {
    for exit in [Exit::Exited { code: 0 }, Exit::Exited { code: 1 }] {
        let plain = result(exit, None);
        let given_up = StepResult {
            log_stop: Some(LogStopCause::WriteFailed),
            ..plain.clone()
        };
        let (mut first, mut second) = (open(1, t0()), open(1, t0()));
        let status = record_result(&mut first, &plain);
        assert_eq!(record_result(&mut second, &given_up), status);
        assert_eq!(second.log_stop, Some(LogStopCause::WriteFailed));
        second.log_stop = None;
        assert_eq!(first, second);
    }
}

/// E4, A7, T2: an attempt without a usable result has its reason and its detail, and no
/// code, no signal and no log stop.
#[test]
fn an_attempt_without_a_result_is_lost_or_a_start_failure() {
    let mut lost = open(1, t0());
    record_lost(&mut lost, at(9), DETAIL_NO_RESULT.to_owned());
    assert_eq!(lost.ended_at, Some(at(9)));
    assert_eq!(lost.reason, Some(FailureReason::Lost));
    assert_eq!(lost.detail.as_deref(), Some(DETAIL_NO_RESULT));

    let mut refused = open(2, at(3));
    record_start_failure(&mut refused, "why".to_owned());
    assert_eq!(refused.ended_at, Some(at(3)));
    assert_eq!(refused.reason, Some(FailureReason::StartFailed));
    assert_eq!(refused.detail.as_deref(), Some("why"));

    for attempt in [lost, refused] {
        assert_eq!(attempt.exit_code, None);
        assert_eq!(attempt.signal, None);
        assert_eq!(attempt.log_stop, None);
    }
}

/// E3: the end time of an attempt is that of its result, not that of the clock; the end
/// time of the run is that of the clock.
#[tokio::test(flavor = "local")]
async fn the_end_time_of_an_attempt_comes_from_the_result_and_not_from_the_clock() {
    let bench = Bench::new(ONE).await;
    let run = bench.engine().start_run(start()).await.unwrap();
    bench.events.seen_times("a running", 2).await;

    bench.clock.set(at(5));
    let result = bench.launcher.result("a", Exit::Exited { code: 0 });
    assert_eq!(result.ended_at, at(5));
    bench.clock.set(at(9));
    bench.launcher.end_with("a", &result);
    assert_eq!(run.end().await.unwrap(), RunStatus::Success);

    let attempt = bench.step("a").await.attempts.remove(0);
    assert_eq!(attempt.started_at, t0());
    assert_eq!(attempt.ended_at, Some(at(5)));
    assert_eq!(bench.run().await.ended_at, Some(at(9)));
}

/// Case 81 (E1): an error of the wait is the end of the attempt, and the result decides.
#[tokio::test(flavor = "local")]
async fn case_81_after_an_error_of_the_wait_the_result_decides() {
    let bench = Bench::new(ONE).await;
    bench.launcher.fail_wait("a");
    let run = bench.engine().start_run(start()).await.unwrap();
    bench.events.seen_times("a running", 2).await;
    bench.launcher.end("a", 0);
    assert_eq!(run.end().await.unwrap(), RunStatus::Success);
    let state = bench.step("a").await;
    assert_eq!(state.status, StepStatus::Success);
    assert_eq!(state.attempts[0].exit_code, Some(0));
    assert_eq!(state.attempts[0].reason, None);
    assert_eq!(state.attempts[0].detail, None);
}

/// Case 81 (E1, E4): an error of the wait and no result is a lost attempt.
#[tokio::test(flavor = "local")]
async fn case_81_after_an_error_of_the_wait_no_result_is_a_lost_attempt() {
    let bench = Bench::new(ONE).await;
    bench.launcher.fail_wait("a");
    let run = bench.engine().start_run(start()).await.unwrap();
    bench.events.seen_times("a running", 2).await;
    bench.clock.set(at(4));
    bench.launcher.end_without("a");
    assert_eq!(run.end().await.unwrap(), RunStatus::NeedsAttention);
    let state = bench.step("a").await;
    assert_eq!(state.status, StepStatus::Lost);
    assert_eq!(state.attempts[0].reason, Some(FailureReason::Lost));
    assert_eq!(state.attempts[0].detail.as_deref(), Some(DETAIL_NO_RESULT));
    assert_eq!(state.attempts[0].ended_at, Some(at(4)));
}

/// L1: a second lost step does not write the run state again.
#[tokio::test(flavor = "local")]
async fn a_second_lost_step_does_not_write_the_run_state_again() {
    let bench = Bench::new(PAR).await;
    let run = bench.engine().start_run(start()).await.unwrap();
    bench.events.seen_times("c running", 2).await;

    bench.launcher.end_without("a");
    bench.events.seen("run needs_attention").await;
    bench.launcher.end_without("b");
    bench.events.seen("b lost").await;
    bench.launcher.end("c", 0);
    assert_eq!(run.end().await.unwrap(), RunStatus::NeedsAttention);

    assert_eq!(
        bench.events.after("start c"),
        names(&[
            "c running",
            "a lost",
            "run needs_attention",
            "b lost",
            "c success"
        ])
    );
    assert_eq!(bench.events.count("run needs_attention"), 1);
    let state = bench.run().await;
    assert_eq!(state.status, RunStatus::NeedsAttention);
    assert_eq!(state.ended_at, None);
}

/// Z1, point 4: a lost step in a run whose write of the lost state failed is answered with
/// the error, not with `needs_attention`, and the run state is not written.
#[tokio::test(flavor = "local")]
async fn a_lost_step_whose_state_is_refused_breaks_the_run() {
    let bench = Bench::new(ONE).await;
    bench.store.refuse("a lost");
    let run = bench.engine().start_run(start()).await.unwrap();
    bench.events.seen_times("a running", 2).await;
    bench.launcher.end_without("a");
    let error = run.end().await.unwrap_err();
    assert!(matches!(error, RunError::WriteStepState { step, .. } if step == key("a")));
    assert_eq!(bench.events.names().last().unwrap(), "a lost");
    assert_eq!(bench.run().await.status, RunStatus::Running);
}
