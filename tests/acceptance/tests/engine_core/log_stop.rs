//! The log stop of an attempt: the cases 52 to 55 (specification, 5.11; task
//! 024-contracts-attempt-log-stop).

use std::path::Path;

use pero_contracts::api::RunDetail;
use pero_contracts::state::{Attempt, LogStopCause, RunStatus, StateFile, StepResult, StepStatus};

use crate::one_run::a_failed_step_and_what_is_not_run;
use crate::start_failures::start_failure;
use crate::support::{
    CHAIN, Fixture, ONE, ONE_RUN, assert_status, at, attempt, ended, ended_attempt, exited, holds,
    names, one_step_run, process, result, rid_ref, run_state, start, started, wd, workflow_of,
};

/// Fails when the JSON text of the stored state of `a` has a member `log_stop`, or when a
/// file of the step holds that name.
async fn assert_no_log_stop(fx: &Fixture) {
    let state = fx.stored_step("a").await;
    let json = state.to_json().expect("the state can be written");
    assert!(
        !holds(&json, b"log_stop"),
        "the state of a has a member log_stop: {}",
        String::from_utf8_lossy(&json)
    );
    for (name, content) in pero_acceptance::tree(Path::new(&fx.step_files("a").dir)) {
        if let Some(bytes) = content {
            assert!(!holds(&bytes, b"log_stop"), "the file {name} of the step a");
        }
    }
}

#[tokio::test(flavor = "local")]
async fn case_52_a_result_with_the_member() {
    let fx = Fixture::new(ONE).await;

    let run = started(&fx.engine(), start()).await;
    fx.seen("start a").await;
    fx.end_with(
        "a",
        5,
        &StepResult {
            log_stop: Some(LogStopCause::WriteFailed),
            ..result("a", 5, exited(0))
        },
    );
    let answer = ended(run).await;

    assert_status(answer, RunStatus::Success);
    assert_eq!(fx.names(), names(&ONE_RUN));
    let success = fx.with_attempt(
        "a",
        StepStatus::Success,
        Attempt {
            exit_code: Some(0),
            log_stop: Some(LogStopCause::WriteFailed),
            ..ended_attempt(5)
        },
    );
    assert_eq!(
        fx.step_writes("a"),
        vec![
            fx.with_attempt("a", StepStatus::Running, attempt()),
            fx.with_attempt(
                "a",
                StepStatus::Running,
                Attempt {
                    process: Some(process()),
                    ..attempt()
                }
            ),
            success.clone(),
        ]
    );
    assert_eq!(fx.stored_step("a").await, success);
    let run_state_now = fx.stored_run(&rid_ref()).await;
    assert_eq!(run_state_now, run_state(RunStatus::Success, Some(at(5))));

    let detail = RunDetail::new(
        &run_state_now,
        &fx.stored_context(&rid_ref()).await,
        &workflow_of(ONE),
        fx.stored_steps(&rid_ref()).await,
    );
    assert_eq!(detail.steps.len(), 1);
    assert_eq!(detail.steps[0].attempts.len(), 1);
    assert_eq!(
        detail.steps[0].attempts[0].log_stop,
        Some(LogStopCause::WriteFailed)
    );
}

#[tokio::test(flavor = "local")]
async fn case_53_a_failed_attempt_with_the_member() {
    a_failed_step_and_what_is_not_run(Some(LogStopCause::WriteFailed)).await;
}

#[tokio::test(flavor = "local")]
async fn case_54_a_result_without_the_member() {
    let fx = Fixture::new(ONE).await;

    let answer = one_step_run(&fx, &fx.engine()).await;

    assert_status(answer, RunStatus::Success);
    assert_no_log_stop(&fx).await;
}

#[tokio::test(flavor = "local")]
async fn case_55_a_lost_attempt_has_no_log_stop_and_a_late_result_changes_nothing() {
    // The scene of case 28.
    let fx = Fixture::new(CHAIN).await;
    let run = started(&fx.engine(), start()).await;
    fx.launched("a").await;
    fx.end_without("a", 5);
    assert_status(ended(run).await, RunStatus::NeedsAttention);

    assert_no_log_stop(&fx).await;

    // A whole result that appears afterwards: no event follows, the state is unchanged (T3).
    fx.settle().await;
    let events = fx.names();
    let state = fx.stored_step("a").await;
    fx.write_late_result(
        "a",
        &StepResult {
            log_stop: Some(LogStopCause::WriteFailed),
            ..result("a", 5, exited(0))
        },
    );
    fx.settle().await;
    assert_eq!(fx.names(), events);
    assert_eq!(fx.stored_step("a").await, state);
    assert_eq!(state.status, StepStatus::Lost);
    assert_eq!(state.attempts.last().and_then(|a| a.log_stop), None);
}

#[tokio::test(flavor = "local")]
async fn case_55_a_start_failure_has_no_log_stop() {
    // The scene of case 33.
    let fx = Fixture::new(&wd("nope")).await;
    let run = started(&fx.engine(), start()).await;
    assert_status(ended(run).await, RunStatus::Failed);

    assert_eq!(fx.stored_step("a").await.status, StepStatus::Failed);
    assert_no_log_stop(&fx).await;
}

#[tokio::test(flavor = "local")]
async fn case_55_a_refused_launch_has_no_log_stop() {
    // The scene of case 43.
    let fx = Fixture::new(CHAIN).await;
    fx.launcher.refuse("a");
    let run = started(&fx.engine(), start()).await;
    assert_status(ended(run).await, RunStatus::Failed);

    let detail =
        "cannot start the wrapper: cannot start the wrapper /nonexistent/pero: no such program";
    assert_eq!(
        fx.stored_step("a").await,
        fx.with_attempt("a", StepStatus::Failed, start_failure(detail))
    );
    assert_no_log_stop(&fx).await;
}
