//! The cases 37 to 43: a lost step in a run that this daemon started.
//!
//! In these cases the workflow is accepted, the run is started with `start_run`, and the
//! launcher of the kit gives every attempt the process Q.

use pero_contracts::state::{FailureReason, RunStatus, StepStatus};
use pero_engine::{AdoptError, retry_delay};

use crate::kit::{
    Kit, Liveness, PAIR_SAFE, SAFE, SAFE2, SAFE3, adopt_of, lost_attempt, q, start_run,
    with_process,
};
use crate::support::{CHAIN, ONE, assert_status, at, ended, names, waiting, workflow_of};

/// The kit with this workflow accepted, whose launcher gives every attempt the process Q.
async fn accepted(body: &str) -> Kit {
    let kit = Kit::accepted(body).await;
    kit.launcher.give_q();
    kit
}

/// The reasons of the attempts of a state.
fn reasons(kit_state: &pero_contracts::state::StepState) -> Vec<Option<FailureReason>> {
    kit_state
        .attempts
        .iter()
        .map(|attempt| attempt.reason)
        .collect()
}

// ------------------------------------------------------------------ case 37

#[tokio::test(flavor = "local")]
async fn case_37_a_lost_step_that_is_safe_to_restart_is_started_again() {
    let kit = accepted(SAFE).await;
    let engine = kit.engine();

    let run = start_run(&engine).await;
    kit.ends_without("a", 5).await;
    kit.ends("a", 9, 0).await;
    kit.ends("b", 10, 0).await;
    assert_status(ended(run).await, RunStatus::Success);

    assert_eq!(
        kit.fx.names(),
        names(&[
            "create",
            "run running",
            "a running",
            "start a",
            "a running",
            "a waiting_for_retry",
            "a running",
            "start a",
            "a running",
            "a success",
            "b running",
            "start b",
            "b running",
            "b success",
            "run success",
        ])
    );
    let waits = kit.one_written("a waiting_for_retry");
    assert_eq!(waits.retry_at, Some(at(5)));
    assert_eq!(
        waits.attempts,
        vec![with_process(lost_attempt(1, 0, 5), &q())]
    );

    let launches = kit.launches("a");
    let [first, second] = launches.as_slice() else {
        panic!("the launcher was not called twice for a: {launches:?}");
    };
    assert_eq!((first.attempt, second.attempt), (1, 2));
    assert_eq!(first.result_file, kit.att("a", 1).result_file);
    assert_eq!(first.log_file, kit.att("a", 1).log_file);
    assert_eq!(second.result_file, kit.att("a", 2).result_file);
    assert_eq!(second.log_file, kit.att("a", 2).log_file);

    let a = kit.stored("a").await;
    assert_eq!(a.retry_at, None);
    let [_, again] = a.attempts.as_slice() else {
        panic!("a has not two attempts: {a:?}");
    };
    assert_eq!(again.started_at, at(5));
    assert_eq!(kit.launcher.all_questions(), 0);
}

// ------------------------------------------------------------------ case 38

/// The two forms of case 38: the second wait ends with no result, with an error of the wait
/// or without one.
async fn a_second_loss_in_a_row(with_error: bool) {
    let kit = accepted(SAFE).await;
    let engine = kit.engine();

    let run = start_run(&engine).await;
    kit.ends_without("a", 5).await;
    if with_error {
        kit.ends_with_error("a", 9).await;
    } else {
        kit.ends_without("a", 9).await;
    }
    assert_status(ended(run).await, RunStatus::NeedsAttention);

    kit.fx.settle().await;
    assert_eq!(
        kit.names_after("start a", 2),
        names(&["a running", "a lost", "run needs_attention"])
    );
    let a = kit.stored("a").await;
    assert_eq!(a.status, StepStatus::Lost);
    assert_eq!(a.retry_at, None);
    assert_eq!(
        reasons(&a),
        vec![Some(FailureReason::Lost), Some(FailureReason::Lost)]
    );
    let ends: Vec<_> = a.attempts.iter().map(|attempt| attempt.ended_at).collect();
    assert_eq!(ends, vec![Some(at(5)), Some(at(9))]);
    assert_eq!(kit.stored("b").await, waiting("b"));
    assert_eq!(kit.fx.launches().len(), 2);
    if with_error {
        assert_eq!(kit.launcher.all_questions(), 0);
    }
}

#[tokio::test(flavor = "local")]
async fn case_38_a_second_loss_in_a_row_needs_attention() {
    a_second_loss_in_a_row(false).await;
}

#[tokio::test(flavor = "local")]
async fn case_38_a_second_loss_after_a_wait_that_failed_is_not_asked_about() {
    a_second_loss_in_a_row(true).await;
}

// ------------------------------------------------------------------ case 39

#[tokio::test(flavor = "local")]
async fn case_39_a_lost_attempt_uses_up_the_retries() {
    let kit = accepted(SAFE2).await;
    let engine = kit.engine();

    let run = start_run(&engine).await;
    kit.ends_without("a", 5).await;
    kit.ends("a", 9, 1).await;
    assert_status(ended(run).await, RunStatus::Failed);

    let failed = kit.one_written("a failed");
    assert_eq!(failed.attempts.len(), 2);
    assert_eq!(failed.retry_at, None);
    assert_eq!(kit.fx.launches().len(), 2);
}

#[tokio::test(flavor = "local")]
async fn case_39_a_failure_after_a_restart_is_retried_while_attempts_are_left() {
    let kit = accepted(SAFE3).await;
    let engine = kit.engine();

    let run = start_run(&engine).await;
    kit.ends_without("a", 5).await;
    kit.ends("a", 9, 1).await;
    kit.fx.seen_times("a waiting_for_retry", 2).await;

    // The delay of the settings of the step after its second attempt.
    let workflow = workflow_of(SAFE3);
    let Some(step) = workflow.steps.first() else {
        panic!("SAFE3 has no step");
    };
    let settings = workflow.step_settings(step);
    let delay = retry_delay(settings.delay, settings.backoff, 2);
    let Some(retry_at) = at(9).checked_add(delay) else {
        panic!("the moment of the retry is no timestamp");
    };
    let written = kit.written("a waiting_for_retry");
    let [_, second] = written.as_slice() else {
        panic!("a waiting_for_retry was not written twice: {written:?}");
    };
    assert_eq!(second.retry_at, Some(retry_at));

    kit.looked().await;
    kit.fx.clock.set(retry_at);
    kit.ends_after("a", 2, 0).await;
    assert_status(ended(run).await, RunStatus::Success);
    assert_eq!(kit.fx.launches().len(), 3);
}

// ------------------------------------------------------------------ case 40

#[tokio::test(flavor = "local")]
async fn case_40_a_wait_that_failed_and_a_wrapper_that_is_gone() {
    let kit = accepted(SAFE).await;
    kit.launcher.script(&q(), Liveness::Gone);
    let engine = kit.engine();

    let run = start_run(&engine).await;
    kit.ends_with_error("a", 5).await;
    // The second attempt of `a`, and then `b`, end with code 0.
    kit.ends_after("a", 1, 0).await;
    kit.ends_after("b", 1, 0).await;
    assert_status(ended(run).await, RunStatus::Success);

    assert_eq!(kit.fx.count("a waiting_for_retry"), 1);
    assert_eq!(kit.launches("a").len(), 2);
    assert_eq!(kit.fx.count("run needs_attention"), 0);
    assert_eq!(kit.launcher.questions(&q()), 1);
}

/// The rows of case 40 in which the wrapper may still run: the step is lost.
async fn a_wait_that_failed_without_the_answer_gone(liveness: Option<Liveness>) -> Kit {
    let kit = Kit::accepted(SAFE).await;
    match liveness {
        Some(liveness) => {
            kit.launcher.give_q();
            kit.launcher.script(&q(), liveness);
        }
        // The launcher gives no process.
        None => kit.fx.launcher.without_process(),
    }
    let engine = kit.engine();

    let run = start_run(&engine).await;
    kit.ends_with_error("a", 5).await;
    assert_status(ended(run).await, RunStatus::NeedsAttention);

    kit.fx.settle().await;
    // A launch that gives a process is followed by a second `a running`, which records it
    // (200 A6); a launch that gives none is not.
    let running = if liveness.is_some() { 2 } else { 1 };
    assert_eq!(
        kit.write_names_after("a running", running),
        names(&["a lost", "run needs_attention"])
    );
    assert_eq!(kit.fx.launches().len(), 1);
    kit
}

#[tokio::test(flavor = "local")]
async fn case_40_a_wait_that_failed_and_a_wrapper_that_lives() {
    let kit = a_wait_that_failed_without_the_answer_gone(Some(Liveness::Alive)).await;
    assert_eq!(kit.launcher.questions(&q()), 1);
}

#[tokio::test(flavor = "local")]
async fn case_40_a_wait_that_failed_and_a_wrapper_that_cannot_be_asked() {
    let kit = a_wait_that_failed_without_the_answer_gone(Some(Liveness::Unknown)).await;
    assert_eq!(kit.launcher.questions(&q()), 1);
}

#[tokio::test(flavor = "local")]
async fn case_40_a_wait_that_failed_and_an_attempt_without_a_process() {
    let kit = a_wait_that_failed_without_the_answer_gone(None).await;
    assert_eq!(kit.launcher.all_questions(), 0);
}

// ------------------------------------------------------------------ case 41

/// The two forms of case 41: the wait of `a` ends with no result, with an error of the wait
/// or without one.
async fn a_step_that_is_not_safe_to_restart(with_error: bool) {
    let kit = accepted(CHAIN).await;
    kit.launcher.script(&q(), Liveness::Gone);
    let engine = kit.engine();

    let run = start_run(&engine).await;
    if with_error {
        kit.ends_with_error("a", 5).await;
    } else {
        kit.ends_without("a", 5).await;
    }
    assert_status(ended(run).await, RunStatus::NeedsAttention);

    kit.fx.settle().await;
    assert_eq!(
        kit.names_after("start a", 1),
        names(&["a running", "a lost", "run needs_attention"])
    );
    assert_eq!(kit.stored("b").await, waiting("b"));
    assert_eq!(kit.stored("c").await, waiting("c"));
    assert_eq!(kit.launcher.all_questions(), 0);
}

#[tokio::test(flavor = "local")]
async fn case_41_a_step_that_is_not_safe_is_not_asked_about_after_a_failed_wait() {
    a_step_that_is_not_safe_to_restart(true).await;
}

#[tokio::test(flavor = "local")]
async fn case_41_a_step_that_is_not_safe_is_not_asked_about_after_a_wait() {
    a_step_that_is_not_safe_to_restart(false).await;
}

// ------------------------------------------------------------------ case 42

#[tokio::test(flavor = "local")]
async fn case_42_a_safe_step_that_is_lost_in_a_run_that_needs_attention() {
    let kit = accepted(PAIR_SAFE).await;
    let engine = kit.engine();

    let run = start_run(&engine).await;
    kit.launched("a").await;
    kit.launched("b").await;
    kit.ends_without("a", 5).await;
    kit.fx.seen("run needs_attention").await;
    kit.ends_without("b", 6).await;
    assert_status(ended(run).await, RunStatus::NeedsAttention);

    kit.fx.settle().await;
    assert_eq!(
        kit.write_names_after("b running", 2),
        names(&["a lost", "run needs_attention", "b waiting_for_retry"])
    );
    let b = kit.stored("b").await;
    assert_eq!(b.retry_at, Some(at(6)));
    assert_eq!(reasons(&b), vec![Some(FailureReason::Lost)]);
    assert_eq!(kit.fx.launches().len(), 2);
    assert_eq!(kit.fx.clock.pending_sleeps(), 0);
}

// ------------------------------------------------------------------ case 43

#[tokio::test(flavor = "local")]
async fn case_43_a_run_at_rest_keeps_its_run_permit() {
    let kit = accepted(ONE).await;
    let gate = kit.gate_at_once();
    let engine = kit.engine_gated(&gate);

    let run = start_run(&engine).await;
    let address = run.run_ref();
    kit.ends_without("a", 5).await;
    assert_status(ended(run).await, RunStatus::NeedsAttention);
    kit.fx.settle().await;
    assert_eq!(kit.fx.count("drop a"), 1);
    assert_eq!(kit.fx.count("drop run"), 0);

    let answer = adopt_of(&engine, &address).await;
    assert!(matches!(answer, Err(AdoptError::Held { .. })), "{answer:?}");

    // The engine of the test is its only copy that is left.
    drop(engine);
    kit.fx.settle().await;
    assert_eq!(kit.fx.count("drop run"), 1);
    assert_eq!(kit.fx.names().last().map(String::as_str), Some("drop run"));
}
