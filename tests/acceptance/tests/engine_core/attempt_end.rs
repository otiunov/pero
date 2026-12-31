//! How an attempt ends, and a lost attempt: the cases 22 to 32 and 94 (specification, 5.7
//! and 5.9).

use pero_acceptance::within;
use pero_contracts::state::{
    Attempt, Exit, FailureReason, NotRunReason, RunStatus, StateFile, StepResult, StepState,
    StepStatus, StopCause,
};
use pero_engine::{DETAIL_BAD_RESULT, DETAIL_NO_RESULT, error_line};
use pero_state::RunStore;

use crate::support::{
    CHAIN, DIAMOND, FORK, Fixture, ONE, assert_status, ended, ended_attempt, ending, exited,
    joined, key, names, result, rid_ref, run_state, start, started, statuses, step_id, step_state,
    waiting,
};

/// The cases 22 to 27: ONE, `a` ends at T0 + 5 s with this result. The attempt must be the
/// one named, the step `failed` and the run `failed`.
async fn a_failed_attempt(result: StepResult, expected: Attempt) {
    let fx = Fixture::new(ONE).await;

    let run = started(&fx.engine(), start()).await;
    fx.seen("start a").await;
    fx.end_with("a", 5, &result);
    let answer = ended(run).await;

    assert_status(answer, RunStatus::Failed);
    assert_eq!(
        fx.stored_step("a").await,
        fx.with_attempt("a", StepStatus::Failed, expected)
    );
    assert_eq!(fx.stored_run(&rid_ref()).await.status, RunStatus::Failed);
}

#[tokio::test(flavor = "local")]
async fn case_22_a_signal() {
    a_failed_attempt(
        result("a", 5, Exit::Signaled { signal: 9 }),
        Attempt {
            signal: Some(9),
            reason: Some(FailureReason::Signal),
            ..ended_attempt(5)
        },
    )
    .await;
}

#[tokio::test(flavor = "local")]
async fn case_23_a_command_that_was_not_started() {
    let error = "No such file or directory (os error 2)";
    a_failed_attempt(
        result(
            "a",
            5,
            Exit::NotStarted {
                error: error.to_owned(),
            },
        ),
        Attempt {
            reason: Some(FailureReason::StartFailed),
            detail: Some(error.to_owned()),
            ..ended_attempt(5)
        },
    )
    .await;
}

#[tokio::test(flavor = "local")]
async fn case_24_an_error_text_with_a_line_feed() {
    a_failed_attempt(
        result(
            "a",
            5,
            Exit::NotStarted {
                error: "bad\nline".to_owned(),
            },
        ),
        Attempt {
            reason: Some(FailureReason::StartFailed),
            detail: Some("bad\u{fffd}line".to_owned()),
            ..ended_attempt(5)
        },
    )
    .await;
}

#[tokio::test(flavor = "local")]
async fn case_25_the_code_0_after_a_timeout() {
    a_failed_attempt(
        StepResult {
            stop: Some(StopCause::Timeout),
            ..result("a", 5, exited(0))
        },
        Attempt {
            exit_code: Some(0),
            reason: Some(FailureReason::Timeout),
            ..ended_attempt(5)
        },
    )
    .await;
}

#[tokio::test(flavor = "local")]
async fn case_26_a_signal_after_a_stop_request() {
    a_failed_attempt(
        StepResult {
            stop: Some(StopCause::Requested),
            ..result("a", 5, Exit::Signaled { signal: 15 })
        },
        Attempt {
            signal: Some(15),
            reason: Some(FailureReason::Stopped),
            ..ended_attempt(5)
        },
    )
    .await;
}

#[tokio::test(flavor = "local")]
async fn case_27_another_code_after_a_timeout() {
    a_failed_attempt(
        StepResult {
            stop: Some(StopCause::Timeout),
            ..result("a", 5, exited(7))
        },
        Attempt {
            exit_code: Some(7),
            reason: Some(FailureReason::Timeout),
            ..ended_attempt(5)
        },
    )
    .await;
}

/// The attempt of a step that ended at T0 + `secs` and is lost, with this detail.
fn lost_attempt(secs: u64, detail: &str) -> Attempt {
    Attempt {
        reason: Some(FailureReason::Lost),
        detail: Some(detail.to_owned()),
        ..ended_attempt(secs)
    }
}

#[tokio::test(flavor = "local")]
async fn case_28_the_wrapper_ends_without_a_result() {
    let fx = Fixture::new(CHAIN).await;

    let run = started(&fx.engine(), start()).await;
    fx.launched("a").await;
    fx.end_without("a", 5);
    let answer = ended(run).await;

    assert_status(answer, RunStatus::NeedsAttention);
    fx.settle().await;
    assert_eq!(
        fx.names(),
        names(&[
            "create",
            "run running",
            "a running",
            "start a",
            "a running",
            "a lost",
            "run needs_attention",
        ])
    );
    assert_eq!(DETAIL_NO_RESULT, "the process is gone and left no result");
    assert_eq!(
        fx.stored_step("a").await,
        fx.with_attempt("a", StepStatus::Lost, lost_attempt(5, DETAIL_NO_RESULT))
    );
    assert_eq!(
        fx.stored_run(&rid_ref()).await,
        run_state(RunStatus::NeedsAttention, None)
    );
    assert_eq!(fx.stored_step("b").await, waiting("b"));
    assert_eq!(fx.stored_step("c").await, waiting("c"));
    assert_eq!(fx.active().await, vec![rid_ref()]);
    assert_eq!(fx.launched_steps(), names(&["a"]));
}

#[tokio::test(flavor = "local")]
async fn case_29_a_lost_attempt_while_another_runs() {
    let fx = Fixture::new(DIAMOND).await;

    let run = started(&fx.engine(), start()).await;
    fx.launched("c").await;
    fx.end_without("a", 5);
    fx.seen("run needs_attention").await;

    assert_eq!(
        fx.stored_run(&rid_ref()).await.status,
        RunStatus::NeedsAttention
    );
    assert_eq!(fx.stored_step("c").await.status, StepStatus::Running);

    // `end()` answers only after `c success`.
    let end = ending(run);
    fx.settle().await;
    assert!(
        !end.is_finished(),
        "end() answered while the attempt of c still ran"
    );
    fx.end("c", 9, exited(0));
    assert_status(joined(end).await, RunStatus::NeedsAttention);

    fx.settle().await;
    assert_eq!(
        fx.names(),
        names(&[
            "create",
            "run running",
            "a running",
            "start a",
            "a running",
            "c running",
            "start c",
            "c running",
            "a lost",
            "run needs_attention",
            "c success",
        ])
    );
    assert_eq!(
        fx.stored_statuses().await,
        statuses(&[
            ("a", StepStatus::Lost),
            ("b", StepStatus::Waiting),
            ("c", StepStatus::Success),
            ("d", StepStatus::Waiting),
        ])
    );
    assert_eq!(fx.launched_steps(), names(&["a", "c"]));
}

/// The cases 30 and 31: ONE, the result file of `a` holds these bytes when the wait ends at
/// T0 + 5 s. The attempt is lost, with the error that the store gives for the result.
async fn a_result_that_cannot_be_used(bytes: &[u8]) {
    let fx = Fixture::new(ONE).await;

    let run = started(&fx.engine(), start()).await;
    fx.launched("a").await;
    fx.end_bytes("a", 5, bytes);
    let answer = ended(run).await;

    assert_status(answer, RunStatus::NeedsAttention);
    let (run, step) = (rid_ref(), key("a"));
    let read = fx.store.step_result(&run, &step, 1);
    let error = match within("the result of the attempt", read).await {
        Ok(result) => panic!("the store reads the result of the case: {result:?}"),
        Err(error) => error,
    };
    assert_eq!(DETAIL_BAD_RESULT, "the step result cannot be used: ");
    let detail = format!("{DETAIL_BAD_RESULT}{}", error_line(&error));
    assert_eq!(
        fx.stored_step("a").await,
        fx.with_attempt("a", StepStatus::Lost, lost_attempt(5, &detail))
    );
    assert_eq!(
        fx.stored_run(&rid_ref()).await,
        run_state(RunStatus::NeedsAttention, None)
    );
}

#[tokio::test(flavor = "local")]
async fn case_30_a_result_that_does_not_read() {
    a_result_that_cannot_be_used(b"{\"format\":1,").await;
}

#[tokio::test(flavor = "local")]
async fn case_31_a_result_of_another_attempt() {
    let other = StepResult {
        attempt: 2,
        ..result("a", 5, exited(0))
    };
    let bytes = other.to_json().expect("the result can be written");
    a_result_that_cannot_be_used(&bytes).await;
}

#[tokio::test(flavor = "local")]
async fn case_32_a_result_with_a_member_that_is_not_known() {
    let fx = Fixture::new(ONE).await;
    let mut json = serde_json::to_value(result("a", 5, exited(0))).expect("a result is JSON");
    json["later"] = serde_json::Value::Bool(true);
    let bytes = serde_json::to_vec(&json).expect("the JSON value can be written");

    let run = started(&fx.engine(), start()).await;
    fx.launched("a").await;
    fx.end_bytes("a", 5, &bytes);
    let answer = ended(run).await;

    assert_status(answer, RunStatus::NeedsAttention);
    let state = fx.stored_step("a").await;
    assert_eq!(state.status, StepStatus::Lost);
    assert_eq!(state.attempts.len(), 1);
    assert_eq!(state.attempts[0].reason, Some(FailureReason::Lost));
    assert_eq!(state.attempts[0].exit_code, None);
}

#[tokio::test(flavor = "local")]
async fn case_94_an_attempt_that_fails_after_the_run_needs_attention_marks_what_needs_it() {
    let fx = Fixture::new(FORK).await;

    let run = started(&fx.engine(), start()).await;
    fx.launched("b").await;
    fx.end_without("a", 5);
    fx.seen("run needs_attention").await;

    // `end()` answers only after `c not_run`.
    let end = ending(run);
    fx.settle().await;
    assert!(
        !end.is_finished(),
        "end() answered while the attempt of b still ran"
    );
    fx.end("b", 9, exited(1));
    assert_status(joined(end).await, RunStatus::NeedsAttention);

    fx.settle().await;
    assert_eq!(
        fx.names(),
        names(&[
            "create",
            "run running",
            "a running",
            "start a",
            "a running",
            "b running",
            "start b",
            "b running",
            "a lost",
            "run needs_attention",
            "b failed",
            "c not_run",
        ])
    );
    assert_eq!(
        fx.stored_step("c").await,
        StepState {
            not_run: Some(NotRunReason::StepFailed { step: step_id("b") }),
            ..step_state("c", StepStatus::NotRun)
        }
    );
    assert_eq!(
        fx.stored_run(&rid_ref()).await,
        run_state(RunStatus::NeedsAttention, None)
    );
    assert_eq!(fx.count("run needs_attention"), 1);
    assert_eq!(fx.launched_steps(), names(&["a", "b"]));
}
