//! The cases 11 to 25: the steps of a run that is cancelled.

use pero_contracts::state::{FailureReason, NotRunReason, RunStatus, StepStatus};
use pero_engine::DETAIL_NO_RESULT;

use crate::adopt_kit::{n_waits, q};
use crate::answers::a_start_that_waits_for_its_secrets;
use crate::kit::{
    Cancelling, FAILB, RETRY3, Rig, SAFE, Wait, asked, assert_cancelled, assert_early,
    assert_ended, assert_stopped, ended, start_run, the_attempt,
};
use crate::support::{CHAIN, JOIN, ONE, PAR, RecGate, names, step_id};

// ------------------------------------------------------------------ case 11

/// The run of case 11, from its start to its end: CHAIN with the gate at once, started
/// through `starter`; `a` is launched; `cancel` at T0 + 10 s through `canceller`; the turn
/// was made; `a` is stopped at T0 + 20 s. What case 11 expects is asserted.
pub async fn a_chain_that_is_cancelled(
    rig: &Rig,
    starter: &Cancelling<RecGate>,
    canceller: &Cancelling<RecGate>,
) {
    let run = start_run(starter).await;
    rig.launched("a").await;

    asked(rig.cancel_at(canceller, 10).await);
    rig.stopped("a", 20).await;

    rig.ends_cancelled_at(run, 20, &[10]).await;
    rig.fx.settle().await;
    assert_eq!(
        rig.merged_after("a running", 2),
        names(&[
            "run running",
            "stop a",
            "b not_run",
            "c not_run",
            "a failed",
            "drop a",
            "run cancelled",
            "drop run",
        ])
    );
    let a = rig.stored("a").await;
    assert_eq!(a.status, StepStatus::Failed);
    assert_stopped(&a, 20, Some(q()));
    assert_eq!(a.retry_at, None);
    assert_cancelled(&rig.stored("b").await);
    assert_cancelled(&rig.stored("c").await);
    // One `stop a`, and no `request_stop`.
    assert_eq!(rig.records(), names(&["stop a"]));
    assert_eq!(rig.fx.count("ask b"), 0);
    assert_eq!(rig.fx.count("ask c"), 0);
}

#[tokio::test(flavor = "local")]
async fn case_11_a_step_that_runs_and_the_steps_after_it() {
    let rig = Rig::accepted(CHAIN).await;
    let engine = rig.engine().with_gate(rig.gate_at_once());
    a_chain_that_is_cancelled(&rig, &engine, &engine).await;
}

// ------------------------------------------------------------------ case 12

#[tokio::test(flavor = "local")]
async fn case_12_a_step_that_ended_by_itself_after_the_stop() {
    let rig = Rig::accepted(CHAIN).await;
    let engine = rig.engine();
    let run = start_run(&engine).await;
    rig.launched("a").await;

    asked(rig.cancel_at(&engine, 10).await);
    rig.record_seen("stop a").await;
    rig.ends("a", 20, 0);

    rig.ends_cancelled_at(run, 20, &[10]).await;
    assert_eq!(rig.stored("a").await.status, StepStatus::Success);
    assert_cancelled(&rig.stored("b").await);
    assert_cancelled(&rig.stored("c").await);
    assert_eq!(rig.fx.launched_steps(), names(&["a"]));
    assert!(
        !rig.run_statuses_written().contains(&RunStatus::Success),
        "{:?}",
        rig.fx.names()
    );
}

// ------------------------------------------------------------------ case 13

#[tokio::test(flavor = "local")]
async fn case_13_two_steps_that_run() {
    let rig = Rig::accepted(JOIN).await;
    let engine = rig.engine();
    let run = start_run(&engine).await;
    rig.launched("a").await;
    rig.launched("b").await;

    asked(rig.cancel_at(&engine, 10).await);
    rig.stopped("b", 20).await;
    rig.fx.seen("b failed").await;
    rig.fx.settle().await;

    assert_eq!(rig.fx.count("run cancelled"), 0);
    assert_eq!(rig.fx.launched_steps(), names(&["a", "b"]));
    let after = rig.merged_after("run running", 2);
    assert_eq!(
        after.iter().take(3).cloned().collect::<Vec<_>>(),
        names(&["stop a", "stop b", "c not_run"]),
        "{after:?}"
    );

    rig.stopped("a", 30).await;
    rig.ends_cancelled_at(run, 30, &[10]).await;
    assert_eq!(rig.fx.launched_steps(), names(&["a", "b"]));
    // Each of the two has one stop: the turn was made once.
    assert_eq!(rig.stops(), names(&["stop a", "stop b"]));
}

// ------------------------------------------------------------------ case 14

#[tokio::test(flavor = "local")]
async fn case_14_a_step_that_waits_for_its_permit() {
    let rig = Rig::accepted(PAR).await;
    let gate = rig.gate_by_hand();
    let engine = rig.engine().with_gate(gate.clone());
    let run = start_run(&engine).await;
    gate.grant("run");
    gate.grant("a");
    rig.launched("a").await;
    rig.fx.seen("ask b").await;
    rig.fx.seen("ask c").await;

    asked(rig.cancel_at(&engine, 10).await);
    rig.stopped("a", 20).await;

    rig.ends_cancelled(run, &[10]).await;
    rig.fx.settle().await;
    let stop = rig.merged_index("stop a");
    assert!(rig.merged_index("drop ask b") < stop, "{:?}", rig.merged());
    assert!(rig.merged_index("drop ask c") < stop, "{:?}", rig.merged());
    assert_cancelled(&rig.stored("b").await);
    assert_cancelled(&rig.stored("c").await);
    assert_eq!(rig.fx.launched_steps(), names(&["a"]));
    // No `grant` follows the cancel.
    let after = rig.names_after("run running", 2);
    assert!(!after.contains(&"grant".to_owned()), "{after:?}");
}

// ------------------------------------------------------------------ case 15

/// Case 15, from the start of case 10: the fetch is released after the request.
async fn a_start_sequence_before_its_open_attempt(refusing: bool) {
    let (rig, engine, run) = a_start_that_waits_for_its_secrets(refusing).await;
    asked(rig.cancel_at(&engine, 10).await);

    rig.provider.release_fetch();

    rig.ends_cancelled_at(run, 10, &[10]).await;
    rig.fx.settle().await;
    assert_eq!(
        rig.fx.names_after("fetch"),
        names(&[
            "run running",
            "drop a",
            "a not_run",
            "b not_run",
            "run cancelled",
            "drop run",
        ])
    );
    assert_eq!(rig.fx.count("a running"), 0);
    assert_eq!(rig.fx.count("start a"), 0);
    // `a` has no attempt, and so none with the reason `start_failed`.
    assert_cancelled(&rig.stored("a").await);
    assert_cancelled(&rig.stored("b").await);
}

#[tokio::test(flavor = "local")]
async fn case_15_a_start_sequence_before_its_open_attempt() {
    a_start_sequence_before_its_open_attempt(false).await;
}

#[tokio::test(flavor = "local")]
async fn case_15_a_start_sequence_whose_lookup_fails() {
    a_start_sequence_before_its_open_attempt(true).await;
}

// ------------------------------------------------------------------ case 16

#[tokio::test(flavor = "local")]
async fn case_16_a_start_sequence_after_its_open_attempt() {
    let rig = Rig::accepted(ONE).await;
    rig.launcher.hold_start("a");
    let engine = rig.engine();
    let run = start_run(&engine).await;
    rig.fx.seen("start a").await;

    asked(rig.cancel_at(&engine, 10).await);
    rig.fx.settle().await;
    // While the start is held, nothing follows `run running`.
    assert_eq!(rig.merged_after("start a", 1), names(&["run running"]));

    rig.launcher.release_start("a");
    rig.record_seen("stop a").await;
    rig.ends_without("a", 20, Wait::Signal(15));

    assert_ended(ended(run).await, RunStatus::Cancelled);
    assert_eq!(
        rig.merged_after("start a", 1),
        names(&[
            "run running",
            "a running",
            "stop a",
            "a failed",
            "run cancelled",
        ])
    );
    let writes = rig.writes("a");
    let Some(second) = writes.get(1) else {
        panic!("`a` was not written twice as running: {writes:?}");
    };
    assert_eq!(the_attempt(second).process, Some(q()));
    let a = rig.stored("a").await;
    assert_eq!(a.status, StepStatus::Failed);
    // `EARLY(20)`: no `exit_code`, no `signal` and no `log_stop`.
    assert_early(&a, 20);
}

// ------------------------------------------------------------------ cases 17 and 22

/// `W`; `a` is launched; `cancel` at T0 + 10 s; the turn was made; at T0 + 20 s the wait of
/// `a` ends with this answer and no result. What case 17 expects is asserted.
async fn a_wrapper_that_ended_without_a_result(body: &str, answer: Wait) -> Rig {
    let rig = Rig::accepted(body).await;
    let engine = rig.engine();
    let run = start_run(&engine).await;
    rig.launched("a").await;
    asked(rig.cancel_at(&engine, 10).await);
    rig.record_seen("stop a").await;

    rig.ends_without("a", 20, answer);

    rig.ends_cancelled_at(run, 20, &[10]).await;
    let a = rig.stored("a").await;
    assert_eq!(a.status, StepStatus::Lost);
    let attempt = the_attempt(&a);
    assert_eq!(attempt.reason, Some(FailureReason::Lost));
    assert_eq!(attempt.detail.as_deref(), Some(DETAIL_NO_RESULT));
    assert!(
        !rig.run_statuses_written()
            .contains(&RunStatus::NeedsAttention),
        "{:?}",
        rig.fx.names()
    );
    assert_eq!(rig.launcher.questions(&q()), 0);
    assert_eq!(rig.sleeps(), 0);
    rig
}

#[tokio::test(flavor = "local")]
async fn case_17_a_wrapper_that_ended_with_the_exit_status_0_and_no_result() {
    a_wrapper_that_ended_without_a_result(ONE, Wait::Exit0).await;
}

#[tokio::test(flavor = "local")]
async fn case_17_a_wrapper_that_the_signal_9_ended_with_no_result() {
    a_wrapper_that_ended_without_a_result(ONE, Wait::Signal(9)).await;
}

#[tokio::test(flavor = "local")]
async fn case_17_a_step_that_is_safe_to_restart_is_not_started_again() {
    let rig = a_wrapper_that_ended_without_a_result(SAFE, Wait::Exit0).await;
    assert_eq!(rig.fx.count("a waiting_for_retry"), 0);
    assert_eq!(rig.launches("a").len(), 1);
    assert_cancelled(&rig.stored("b").await);
}

#[tokio::test(flavor = "local")]
async fn case_22_a_lost_attempt_does_not_bring_the_run_to_need_attention() {
    let rig = a_wrapper_that_ended_without_a_result(CHAIN, Wait::Exit0).await;
    assert_cancelled(&rig.stored("b").await);
    assert_cancelled(&rig.stored("c").await);
}

// ------------------------------------------------------------------ case 18

#[tokio::test(flavor = "local")]
async fn case_18_a_step_that_waits_for_its_retry() {
    let rig = Rig::accepted(RETRY3).await;
    let engine = rig.engine();
    let run = start_run(&engine).await;
    rig.launched("a").await;
    rig.ends("a", 5, 1);
    rig.fx.seen("a waiting_for_retry").await;
    rig.looked().await;
    assert_eq!(rig.fx.clock.pending_sleeps(), 1);
    let waiting = rig.one_written("a waiting_for_retry");

    asked(rig.cancel_at(&engine, 10).await);

    assert_ended(ended(run).await, RunStatus::Cancelled);
    rig.fx.settle().await;
    assert_eq!(
        rig.fx.names_after("a waiting_for_retry"),
        names(&["run running", "a failed", "b not_run", "run cancelled"])
    );
    let a = rig.stored("a").await;
    assert_eq!(a.status, StepStatus::Failed);
    assert_eq!(a.retry_at, None);
    assert_eq!(a.attempts.len(), 1);
    assert_eq!(a.attempts, waiting.attempts);
    assert_cancelled(&rig.stored("b").await);
    assert_eq!(rig.fx.clock.pending_sleeps(), 0);
    // No `stop` and no launch follow.
    assert_eq!(rig.records(), names(&[]));
    assert_eq!(rig.fx.launched_steps(), names(&["a"]));
}

// ------------------------------------------------------------------ case 19

#[tokio::test(flavor = "local")]
async fn case_19_an_attempt_that_fails_after_the_request_with_retries_left() {
    let rig = Rig::accepted(RETRY3).await;
    let engine = rig.engine();
    let run = start_run(&engine).await;
    rig.launched("a").await;

    asked(rig.cancel_at(&engine, 10).await);
    rig.record_seen("stop a").await;
    rig.ends("a", 20, 1);

    rig.ends_cancelled(run, &[10]).await;
    // `a` is written `failed` once.
    assert_eq!(rig.one_written("a failed").retry_at, None);
    assert_eq!(rig.fx.count("a waiting_for_retry"), 0);
    assert_eq!(rig.fx.clock.pending_sleeps(), 0);
}

// ------------------------------------------------------------------ case 20

#[tokio::test(flavor = "local")]
async fn case_20_an_attempt_that_ends_before_the_turn() {
    let rig = Rig::accepted(RETRY3).await;
    let engine = rig.engine();
    let run = start_run(&engine).await;
    rig.launched("a").await;

    let answer = rig.cancel_at(&engine, 10).await;
    // Nothing is awaited between the answer of `cancel` and the end of the attempt.
    rig.ends("a", 10, 1);
    asked(answer);

    rig.ends_cancelled(run, &[10]).await;
    let a = rig.stored("a").await;
    assert_eq!(a.status, StepStatus::Failed);
    assert_eq!(a.retry_at, None);
    assert_eq!(rig.fx.count("a waiting_for_retry"), 0);
    assert_cancelled(&rig.stored("b").await);
}

// ------------------------------------------------------------------ case 21

#[tokio::test(flavor = "local")]
async fn case_21_a_step_that_failed_before_the_request() {
    let rig = Rig::accepted(FAILB).await;
    let engine = rig.engine();
    let run = start_run(&engine).await;
    rig.launched("a").await;
    rig.launched("c").await;
    rig.ends("a", 5, 1);
    rig.fx.seen("b not_run").await;
    let b = rig.stored("b").await;
    assert_eq!(
        b.not_run,
        Some(NotRunReason::StepFailed { step: step_id("a") })
    );

    asked(rig.cancel_at(&engine, 10).await);
    rig.stopped("c", 20).await;

    rig.ends_cancelled(run, &[10]).await;
    // `b` is not written again and keeps `step_failed`.
    assert_eq!(rig.fx.count("b not_run"), 1);
    assert_eq!(rig.stored("b").await, b);
    // `d` is `cancelled`, and is not `step_failed`.
    assert_cancelled(&rig.stored("d").await);
}

// ------------------------------------------------------------------ case 23

#[tokio::test(flavor = "local")]
async fn case_23_a_lost_attempt_of_a_step_that_is_safe_to_restart() {
    let rig = Rig::accepted(SAFE).await;
    let engine = rig.engine();
    let run = start_run(&engine).await;
    rig.launched("a").await;
    asked(rig.cancel_at(&engine, 10).await);
    rig.record_seen("stop a").await;

    // `Q` is gone.
    rig.ends_without("a", 20, Wait::Error);

    rig.ends_cancelled_at(run, 20, &[10]).await;
    assert_eq!(rig.stored("a").await.status, StepStatus::Lost);
    assert_eq!(rig.fx.count("a waiting_for_retry"), 0);
    assert_eq!(rig.launches("a").len(), 1);
    // No `request_stop Q`, because the `StopFn` of the attempt was called.
    assert_eq!(rig.stop_requests(), names(&[]));
    // The one look of the settle.
    assert_eq!(rig.launcher.questions(&q()), 1);
    assert_cancelled(&rig.stored("b").await);
}

// ------------------------------------------------------------------ case 24

#[tokio::test(flavor = "local")]
async fn case_24_a_loss_after_a_wait_that_failed_is_settled() {
    let rig = Rig::accepted(ONE).await;
    rig.launcher.alive(&q());
    let engine = rig.engine();
    let run = start_run(&engine).await;
    rig.launched("a").await;
    asked(rig.cancel_at(&engine, 10).await);
    rig.record_seen("stop a").await;
    assert_eq!(rig.recorded("stop a"), 1);

    rig.ends_without("a", 20, Wait::Error);
    rig.fx.seen("a lost").await;
    rig.looked_and_settled().await;

    assert_eq!(rig.stop_requests(), names(&[]));
    assert_eq!(rig.fx.clock.pending_sleeps(), 1);
    assert_eq!(rig.fx.count("run cancelled"), 0);

    // The engine has looked; `Q` is gone; a wait of the watch passes.
    rig.launcher.gone(&q());
    rig.waits_pass(1).await;

    rig.ends_cancelled(run, &[10]).await;
    // Nothing was written for `a` after `a lost`.
    assert_eq!(
        rig.write_names_after("a lost", 1),
        names(&["run cancelled"])
    );
}

#[tokio::test(flavor = "local")]
async fn case_24_a_loss_after_a_wait_that_failed_before_the_turn() {
    let rig = Rig::accepted(ONE).await;
    // `Q` is gone.
    let engine = rig.engine();
    let run = start_run(&engine).await;
    rig.launched("a").await;

    let answer = rig.cancel_at(&engine, 10).await;
    // Nothing is awaited between the answer of `cancel` and the end of the wait.
    rig.ends_without("a", 10, Wait::Error);
    asked(answer);

    rig.ends_cancelled(run, &[10]).await;
    assert_eq!(rig.fx.count("a lost"), 1);
    assert_eq!(rig.stored("a").await.status, StepStatus::Lost);
    // Exactly one of `stop a` and `request_stop Q` was recorded, once.
    assert_eq!(rig.records().len(), 1, "{:?}", rig.records());
    assert_eq!(rig.recorded("stop a") + rig.recorded("request_stop Q"), 1);
}

// ------------------------------------------------------------------ case 25

#[tokio::test(flavor = "local")]
async fn case_25_a_loss_that_cannot_be_asked_about() {
    let rig = Rig::accepted(ONE).await;
    rig.launcher.without_process();
    let engine = rig.engine();
    let run = start_run(&engine).await;
    rig.launched("a").await;
    asked(rig.cancel_at(&engine, 10).await);
    rig.record_seen("stop a").await;
    rig.ends_without("a", 10, Wait::Error);

    rig.waits_pass(n_waits() - 1).await;
    rig.looked_and_settled().await;
    assert_eq!(rig.fx.count("run cancelled"), 0);

    rig.waits_pass(1).await;
    rig.ends_cancelled(run, &[10]).await;
}
