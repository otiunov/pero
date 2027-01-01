//! Which reasons are retried: the cases 6 to 9 (specification, RT2, RT9, DL3, DL4 and 5.7).

use pero_contracts::state::{
    Attempt, Exit, FailureReason, RunStatus, StepResult, StepStatus, StopCause,
};
use pero_engine::DETAIL_NO_RESULT;

use crate::kit::{
    WAIT2, after_first_launches, closed, end_attempt, end_attempt_with, failed_with,
    launched_again, launches_of, pending, result_of, state_of, succeeded, waits, write_named,
    write_result_of,
};
use crate::support::{
    Fixture, assert_status, at, ended, exited, names, rid_ref, run_state, start, started, waiting,
};

/// One row of case 6: attempt 1 of `a` ends at T0 + 5 s with `result`, and the step must
/// wait for its retry with `expected` as its attempt 1.
async fn a_retried_reason(row: &str, result: StepResult, expected: Attempt) {
    let fx = Fixture::new(WAIT2).await;

    let run = started(&fx.engine(), start()).await;
    fx.launched("a").await;
    end_attempt_with(&fx, "a", 1, 5, &result);
    pending(&fx, 1).await;
    fx.clock.set(at(35));
    launched_again(&fx, "a", 2).await;
    end_attempt(&fx, "a", 2, 40, exited(0));
    fx.launched("b").await;
    fx.end("b", 41, exited(0));
    assert_status(ended(run).await, RunStatus::Success);

    let after = after_first_launches(&fx, &["a"]);
    assert_eq!(
        after.first().map(String::as_str),
        Some("a waiting_for_retry"),
        "the row {row}: {after:?}"
    );
    assert_eq!(
        write_named(&fx, "a waiting_for_retry"),
        waits(&fx, "a", 35, vec![expected.clone()]),
        "the row {row}"
    );
    assert_eq!(fx.count("b not_run"), 0, "the row {row}");
    // In the last state of `a`, attempt 1 is as it was written first.
    assert_eq!(
        fx.stored_step("a").await,
        state_of(
            &fx,
            "a",
            StepStatus::Success,
            None,
            vec![expected, succeeded(2, 35, 40)],
        ),
        "the row {row}"
    );
}

#[tokio::test(flavor = "local")]
async fn case_06_the_reasons_that_are_retried() {
    a_retried_reason(
        "exited, code 3",
        result_of("a", 1, 5, exited(3)),
        failed_with(1, 0, 5, 3),
    )
    .await;
    a_retried_reason(
        "signaled, signal 9",
        result_of("a", 1, 5, Exit::Signaled { signal: 9 }),
        Attempt {
            signal: Some(9),
            reason: Some(FailureReason::Signal),
            ..closed(1, 0, 5)
        },
    )
    .await;
    a_retried_reason(
        "exited, code 0, after the timeout",
        StepResult {
            stop: Some(StopCause::Timeout),
            ..result_of("a", 1, 5, exited(0))
        },
        Attempt {
            exit_code: Some(0),
            reason: Some(FailureReason::Timeout),
            ..closed(1, 0, 5)
        },
    )
    .await;
    a_retried_reason(
        "signaled, signal 15, after the timeout",
        StepResult {
            stop: Some(StopCause::Timeout),
            ..result_of("a", 1, 5, Exit::Signaled { signal: 15 })
        },
        Attempt {
            signal: Some(15),
            reason: Some(FailureReason::Timeout),
            ..closed(1, 0, 5)
        },
    )
    .await;
    let error = "no such shell";
    a_retried_reason(
        "not_started",
        result_of(
            "a",
            1,
            5,
            Exit::NotStarted {
                error: error.to_owned(),
            },
        ),
        Attempt {
            reason: Some(FailureReason::StartFailed),
            detail: Some(error.to_owned()),
            ..closed(1, 0, 5)
        },
    )
    .await;
}

/// The second form of case 6, from finding G1 of design review 2, added at step 2a by a
/// ruling of the main session: the wait counts from the `ended_at` that the result names and
/// not from the moment at which the end is recorded (DL3, DL4). In every other case of this
/// target the clock of the engine shows that `ended_at` when the wait of the attempt ends;
/// here it is two seconds ahead.
#[tokio::test(flavor = "local")]
async fn case_06_the_wait_counts_from_the_end_that_the_result_names() {
    let fx = Fixture::new(WAIT2).await;

    let run = started(&fx.engine(), start()).await;
    fx.launched("a").await;
    write_result_of(&fx, "a", 1, &result_of("a", 1, 5, exited(1)));
    fx.end_without("a", 7);
    pending(&fx, 1).await;

    assert_eq!(fx.clock.next_deadline(), Some(at(35)));
    assert_eq!(fx.clock.pending_sleeps(), 1);
    let a1 = failed_with(1, 0, 5, 1);
    assert_eq!(
        write_named(&fx, "a waiting_for_retry"),
        waits(&fx, "a", 35, vec![a1.clone()])
    );
    assert_eq!(fx.stored_step("a").await, waits(&fx, "a", 35, vec![a1]));

    fx.clock.set(at(35));
    launched_again(&fx, "a", 2).await;
    end_attempt(&fx, "a", 2, 40, exited(0));
    fx.launched("b").await;
    fx.end("b", 41, exited(0));
    assert_status(ended(run).await, RunStatus::Success);
}

/// One result of case 7: attempt 1 of `a` ends at T0 + 5 s after a stop request, and the
/// step must fail with `expected` as its one attempt.
async fn a_stopped_attempt(form: &str, exit: Exit, expected: Attempt) {
    let fx = Fixture::new(WAIT2).await;

    let run = started(&fx.engine(), start()).await;
    fx.launched("a").await;
    let result = StepResult {
        stop: Some(StopCause::Requested),
        ..result_of("a", 1, 5, exit)
    };
    end_attempt_with(&fx, "a", 1, 5, &result);
    let answer = ended(run).await;

    assert_status(answer, RunStatus::Failed);
    fx.settle().await;
    assert_eq!(
        after_first_launches(&fx, &["a"]),
        names(&["a failed", "b not_run", "run failed"]),
        "{form}"
    );
    assert_eq!(
        fx.stored_step("a").await,
        state_of(&fx, "a", StepStatus::Failed, None, vec![expected]),
        "{form}"
    );
    assert_eq!(launches_of(&fx, "a").len(), 1, "{form}");
    assert_eq!(fx.clock.pending_sleeps(), 0, "{form}");
}

#[tokio::test(flavor = "local")]
async fn case_07_a_stopped_attempt_is_not_retried() {
    a_stopped_attempt(
        "exited, code 0, after a stop request",
        exited(0),
        Attempt {
            exit_code: Some(0),
            reason: Some(FailureReason::Stopped),
            ..closed(1, 0, 5)
        },
    )
    .await;
    a_stopped_attempt(
        "signaled, signal 15, after a stop request",
        Exit::Signaled { signal: 15 },
        Attempt {
            signal: Some(15),
            reason: Some(FailureReason::Stopped),
            ..closed(1, 0, 5)
        },
    )
    .await;
}

/// The attempt number `n` that is lost because its wrapper left no result.
fn lost(n: u32, started: u64, ended: u64) -> Attempt {
    Attempt {
        reason: Some(FailureReason::Lost),
        detail: Some(DETAIL_NO_RESULT.to_owned()),
        ..closed(n, started, ended)
    }
}

#[tokio::test(flavor = "local")]
async fn case_08_a_lost_attempt_is_not_retried() {
    let fx = Fixture::new(WAIT2).await;

    let run = started(&fx.engine(), start()).await;
    fx.launched("a").await;
    fx.end_without("a", 5);
    let answer = ended(run).await;

    assert_status(answer, RunStatus::NeedsAttention);
    fx.settle().await;
    assert_eq!(
        after_first_launches(&fx, &["a"]),
        names(&["a lost", "run needs_attention"])
    );
    assert_eq!(
        fx.stored_step("a").await,
        state_of(&fx, "a", StepStatus::Lost, None, vec![lost(1, 0, 5)])
    );
    assert_eq!(fx.stored_step("b").await, waiting("b"));
    assert_eq!(
        fx.stored_run(&rid_ref()).await,
        run_state(RunStatus::NeedsAttention, None)
    );
    assert_eq!(launches_of(&fx, "a").len(), 1);
    assert_eq!(fx.clock.pending_sleeps(), 0);
}

#[tokio::test(flavor = "local")]
async fn case_09_a_later_attempt_that_is_lost() {
    let fx = Fixture::new(WAIT2).await;

    let run = started(&fx.engine(), start()).await;
    fx.launched("a").await;
    end_attempt(&fx, "a", 1, 5, exited(1));
    pending(&fx, 1).await;
    fx.clock.set(at(35));
    launched_again(&fx, "a", 2).await;
    // The result file of attempt 1 is still there and says `exited`, code 1. Attempt 2
    // leaves none.
    fx.end_without("a", 40);
    let answer = ended(run).await;

    assert_status(answer, RunStatus::NeedsAttention);
    fx.settle().await;
    let all = fx.names();
    assert_eq!(
        all[all.len().saturating_sub(2)..],
        names(&["a lost", "run needs_attention"]),
        "{all:?}"
    );
    let a1 = failed_with(1, 0, 5, 1);
    assert_eq!(
        write_named(&fx, "a waiting_for_retry"),
        waits(&fx, "a", 35, vec![a1.clone()])
    );
    assert_eq!(DETAIL_NO_RESULT, "the process is gone and left no result");
    assert_eq!(
        fx.stored_step("a").await,
        state_of(&fx, "a", StepStatus::Lost, None, vec![a1, lost(2, 35, 40)])
    );
    assert_eq!(launches_of(&fx, "a").len(), 2);
    assert_eq!(fx.stored_step("b").await, waiting("b"));
}
