//! The cases 101 to 104: the gate, a launch that fails, and two losses.

use pero_contracts::state::{FailureReason, RunStatus, StepState, StepStatus};
use pero_engine::{DETAIL_NO_RESULT, RunError};

use crate::adopt_kit::{p1, q};
use crate::kit::{
    OK2, RETRY3, Rig, Wait, asked, assert_cancelled, driven, ended, start_run, the_attempt,
};
use crate::support::{ONE, names, rid_ref};

// ------------------------------------------------------------------ case 101

#[tokio::test(flavor = "local")]
async fn case_101_the_permits_of_a_take_up_by_hand() {
    let rig = Rig::bare();
    rig.seed_requested(ONE, RunStatus::Running, &[rig.open_with("a", &p1())], &[50])
        .await;
    rig.launcher.alive(&p1());
    let gate = rig.gate_by_hand();
    let engine = rig.engine().with_gate(gate.clone());

    let run = rig.driven_at(&engine, 100).await;
    rig.fx.seen("ask run").await;
    rig.fx.settle().await;

    // Nothing follows `ask run`: no `request_stop`, no `drop ask run`.
    assert_eq!(rig.merged(), names(&["ask run"]));

    gate.grant("run");
    rig.fx.seen("ask a").await;
    rig.fx.settle().await;

    // The stop request went out while `a` still waits at the gate.
    assert_eq!(rig.records(), names(&["request_stop P1"]));
    assert_eq!(rig.fx.count("drop ask a"), 0);
    assert_eq!(rig.fx.clock.pending_sleeps(), 0);
    assert_eq!(rig.fx.count("run cancelled"), 0);

    rig.stop_result("a", 101);
    rig.fx.settle().await;

    // Nothing was written for `a`, and no `run cancelled`.
    assert_eq!(rig.writes("a"), Vec::<StepState>::new());
    assert_eq!(rig.fx.count("run cancelled"), 0);

    gate.grant("a");

    rig.ends_cancelled(run, &[50]).await;
    rig.fx.settle().await;
    assert_eq!(
        rig.names_after("grant", 2),
        names(&["a failed", "drop a", "run cancelled", "drop run"])
    );
    let a = rig.one_written("a failed");
    assert_eq!(the_attempt(&a).reason, Some(FailureReason::Stopped));
    assert_eq!(rig.records(), names(&["request_stop P1"]));
}

/// A run that was seeded without the request is adopted with the gate by hand; `ask run`
/// was seen; `cancel` at T0 + 10 s; `run` is granted. The run ends cancelled with the
/// requests `[REQ(10)]`, no run state `needs_attention` was written and nothing was launched.
async fn a_request_while_the_run_task_waits_for_its_place_again(rig: &Rig) {
    let gate = rig.gate_by_hand();
    let engine = rig.engine().with_gate(gate.clone());

    let run = rig.driven_at(&engine, 8).await;
    rig.fx.seen("ask run").await;
    asked(rig.cancel_at(&engine, 10).await);
    gate.grant("run");

    rig.ends_cancelled(run, &[10]).await;
    rig.fx.settle().await;
    assert!(
        !rig.run_statuses_written()
            .contains(&RunStatus::NeedsAttention),
        "{:?}",
        rig.fx.names()
    );
    assert_eq!(rig.fx.launched_steps(), names(&[]));
}

#[tokio::test(flavor = "local")]
async fn case_101_a_request_before_the_take_up_of_a_run_with_a_failed_step() {
    let rig = Rig::bare();
    rig.seed(
        crate::kit::FAILB,
        RunStatus::Running,
        &[rig.failed("a", 5), rig.success("c", 5)],
    )
    .await;

    a_request_while_the_run_task_waits_for_its_place_again(&rig).await;

    // `b` is `cancelled`, and is not `step_failed`.
    assert_cancelled(&rig.stored("b").await);
    assert_cancelled(&rig.stored("d").await);
}

#[tokio::test(flavor = "local")]
async fn case_101_a_request_before_the_take_up_of_a_run_with_a_lost_step() {
    let rig = Rig::bare();
    // `P1` is gone.
    rig.seed(
        crate::support::CHAIN,
        RunStatus::Running,
        &[rig.lost_with("a", 5, &p1())],
    )
    .await;

    a_request_while_the_run_task_waits_for_its_place_again(&rig).await;

    assert_eq!(rig.stored("a").await.status, StepStatus::Lost);
    assert_cancelled(&rig.stored("b").await);
    assert_cancelled(&rig.stored("c").await);
}

// ------------------------------------------------------------------ case 102

#[tokio::test(flavor = "local")]
async fn case_102_a_launch_that_fails_after_the_request() {
    let rig = Rig::accepted(RETRY3).await;
    rig.launcher.hold_start("a");
    let engine = rig.engine();
    let run = start_run(&engine).await;
    rig.fx.seen("start a").await;

    asked(rig.cancel_at(&engine, 10).await);
    rig.fx.settle().await;
    // While the start is held nothing follows `run running`.
    assert_eq!(rig.merged_after("start a", 1), names(&["run running"]));

    rig.launcher.refuse_start("a");

    rig.ends_cancelled(run, &[10]).await;
    // `a` is written `failed` once.
    let a = rig.one_written("a failed");
    assert_eq!(the_attempt(&a).reason, Some(FailureReason::StartFailed));
    assert_eq!(a.retry_at, None);
    assert_eq!(rig.fx.count("a waiting_for_retry"), 0);
    assert_eq!(rig.fx.clock.pending_sleeps(), 0);
    assert_eq!(rig.recorded("stop a"), 0);
    // `b` is `cancelled`, and is not `step_failed`.
    assert_cancelled(&rig.stored("b").await);
}

// ------------------------------------------------------------------ case 103

#[tokio::test(flavor = "local")]
async fn case_103_an_entry_that_was_stopped_and_whose_wait_answers_an_error() {
    let rig = Rig::accepted(OK2).await;
    let engine = rig.engine();
    let run = start_run(&engine).await;
    rig.launched("a").await;
    rig.ends("a", 5, 0);
    rig.launched("on_success.0").await;
    rig.launcher.alive(&q());

    asked(rig.cancel_at(&engine, 10).await);
    rig.record_seen("stop on_success.0").await;
    rig.ends_without("on_success.0", 20, Wait::Error);

    let answer = ended(run).await;
    assert!(
        matches!(answer, Err(RunError::Unsettled { .. })),
        "{answer:?}"
    );
    rig.fx.settle().await;
    assert_eq!(rig.fx.count("on_success.0 lost"), 1, "{:?}", rig.fx.names());
    assert_eq!(rig.stop_requests(), names(&[]));
    assert_eq!(rig.stored_opt("always.0").await, None);
    assert_eq!(rig.fx.count("run cancelled"), 0);
    assert_eq!(rig.fx.clock.pending_sleeps(), 0);
    assert_eq!(rig.fx.active().await, vec![rid_ref()]);
    let lost = rig.stored("on_success.0").await;
    assert_eq!(lost.status, StepStatus::Lost);

    // `Q` is gone.
    rig.launcher.gone(&q());
    let again = driven(rig.cancel_at(&engine, 30).await);
    rig.launched("always.0").await;

    assert_eq!(rig.stop_requests(), names(&["request_stop Q"]));
    assert_eq!(rig.launcher.questions(&q()), 1);
    assert_eq!(
        rig.launch("always.0").env,
        rig.henv("always.0", "cancelled", "")
    );
    rig.ends("always.0", 40, 0);

    rig.ends_cancelled(again, &[10]).await;
    assert_eq!(rig.stored("on_success.0").await, lost);
    assert_eq!(rig.stored_opt("on_success.1").await, None);
}

// ------------------------------------------------------------------ case 104

#[tokio::test(flavor = "local")]
async fn case_104_a_watched_attempt_that_was_asked_to_stop_and_is_gone_without_a_result() {
    let rig = Rig::bare();
    rig.seed(ONE, RunStatus::Running, &[rig.open_with("a", &p1())])
        .await;
    rig.launcher.alive(&p1());
    let engine = rig.engine();
    let run = rig.driven_at(&engine, 100).await;
    rig.looked().await;

    asked(rig.cancel_at(&engine, 110).await);
    rig.record_seen("request_stop P1").await;
    rig.looked().await;
    // `P1` is gone, and a wait of the watch passes.
    rig.launcher.gone(&p1());
    rig.waits_pass(1).await;
    rig.fx.seen("a lost").await;
    rig.fx.settle().await;

    // No sleep is pending after the write.
    assert_eq!(rig.fx.clock.pending_sleeps(), 0);
    rig.ends_cancelled(run, &[110]).await;
    // `lost`, and not `stopped`.
    let a = rig.one_written("a lost");
    let attempt = the_attempt(&a);
    assert_eq!(attempt.reason, Some(FailureReason::Lost));
    assert_eq!(attempt.detail.as_deref(), Some(DETAIL_NO_RESULT));
    assert_eq!(rig.recorded("request_stop P1"), 1);
    assert!(
        !rig.run_statuses_written()
            .contains(&RunStatus::NeedsAttention),
        "{:?}",
        rig.fx.names()
    );
}
