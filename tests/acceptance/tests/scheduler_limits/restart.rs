//! Section 8 of the test cases, the cases of a restart: 53 to 62, and the case 86 of section
//! 11.5.
//!
//! R, the run that was found running with an open attempt, is the run `RID` of the fixture,
//! because the helpers that end an attempt that was found are tied to it; Q, the run that was
//! found queued beside it, has the id `SECOND`.

use pero_contracts::api::RunRef;
use pero_contracts::state::{RunStatus, StepStatus};
use pero_contracts::workflow::OnOverlap;

use crate::adopt_kit::{Kit, Liveness, p1};
use crate::cancel_kit::{self, Rig, assert_ended, cancel_of};
use crate::own::{
    DB1, TWO, TWO_DB, adopt_into, allowed, assert_busy, assert_queue_taken, found_ends, gate,
    kit_adopt_into, launched, launches, load, open_gate, pool_load, reserve_w, rig_engine,
    run_written, second, seed_queued, status_of, steps_of,
};
use crate::support::{ONE, rid_ref, statuses};

/// The start of case 53 on the rig: `body` accepted; Q seeded `queued`; R seeded `running`
/// with an open attempt of `a` whose process answers as alive.
async fn found_queued_and_running(body: &str) -> Rig {
    let rig = Rig::accepted(body).await;
    rig.launcher.alive(&p1());
    rig.seed(body, RunStatus::Running, &[rig.open_with("a", &p1())])
        .await;
    seed_queued(&rig, body, &second()).await;
    rig
}

/// The cases 53 and 54: the run that was found running holds the place, with the adoptions
/// in this order.
async fn the_found_run_holds_the_place(order: [RunRef; 2]) {
    let (q, r) = (second(), rid_ref());
    let rig = found_queued_and_running(ONE).await;
    let limits = gate(8, &rig.fx.spaces);
    let engine = rig_engine(&rig, &limits);

    for run in &order {
        adopt_into(&engine, &limits, run).await;
    }
    limits.release();
    assert!(!limits.is_open(), "right after release()");

    rig.fx.settle().await;
    assert!(limits.is_open(), "after the settling");
    assert_eq!(status_of(&rig.fx, &q).await, RunStatus::Queued);
    assert_eq!(launches(&rig.fx), launched(&[]), "nothing of Q is launched");

    found_ends(&rig).await;
    run_written(&rig.fx, "success", 1).await;
    assert_eq!(status_of(&rig.fx, &r).await, RunStatus::Success);
    rig.launched_in(&q.run_id, "a").await;
    assert_eq!(status_of(&rig.fx, &q).await, RunStatus::Running);
    assert_eq!(launches(&rig.fx), launched(&[(&q, "a")]));
}

/// Case 53: a restart, the run that was found running holds the place; Q is adopted first.
#[tokio::test(flavor = "local")]
async fn case_53_the_run_that_was_found_running_holds_the_place() {
    the_found_run_holds_the_place([second(), rid_ref()]).await;
}

/// Case 54: the same in the other order of the adoptions.
#[tokio::test(flavor = "local")]
async fn case_54_the_same_in_the_other_order_of_the_adoptions() {
    the_found_run_holds_the_place([rid_ref(), second()]).await;
}

/// Case 55: a restart, the attempt that was found running holds the place of the global
/// limit.
#[tokio::test(flavor = "local")]
async fn case_55_the_found_attempt_holds_the_place_of_the_global_limit() {
    let q = second();
    let rig = found_queued_and_running(TWO).await;
    let limits = gate(1, &rig.fx.spaces);
    let engine = rig_engine(&rig, &limits);

    adopt_into(&engine, &limits, &q).await;
    adopt_into(&engine, &limits, &rid_ref()).await;
    limits.release();
    rig.fx.settle().await;

    assert_eq!(status_of(&rig.fx, &q).await, RunStatus::Running);
    assert_eq!(
        launches(&rig.fx),
        launched(&[]),
        "the step of Q is not launched"
    );
    assert_eq!(
        steps_of(&rig.fx, &q).await,
        statuses(&[("a", StepStatus::Waiting)])
    );
    assert_eq!(limits.steps(), load(1, 1, 1));

    found_ends(&rig).await;
    rig.launched_in(&q.run_id, "a").await;
    assert_eq!(launches(&rig.fx), launched(&[(&q, "a")]));
}

/// Case 56: a restart, the attempt that was found running holds the place of its pool.
#[tokio::test(flavor = "local")]
async fn case_56_the_found_attempt_holds_the_place_of_its_pool() {
    let q = second();
    let kit = Kit::with_space_file(DB1);
    kit.fx.accept(TWO_DB, None).await;
    kit.launcher.script(&p1(), Liveness::Alive);
    kit.seed(TWO_DB, RunStatus::Running, &[kit.open_with("a", &p1())])
        .await;
    seed_queued(&kit, TWO_DB, &q).await;
    let limits = gate(8, &kit.fx.spaces);
    let engine = kit.engine_gated(&limits);

    kit_adopt_into(&engine, &limits, &q).await;
    kit_adopt_into(&engine, &limits, &rid_ref()).await;
    limits.release();
    kit.fx.settle().await;

    assert_eq!(
        launches(&kit.fx),
        launched(&[]),
        "the step of Q is not launched"
    );
    assert_eq!(pool_load(&limits, "demo", "db"), load(1, 1, 1));
    assert_eq!(limits.steps(), load(8, 1, 1));

    found_ends(&kit).await;
    kit.fx.seen("start a").await;
    kit.fx.settle().await;
    assert_eq!(launches(&kit.fx), launched(&[(&q, "a")]));
}

/// Case 57: `reserve` counts an adopted run before any task has run.
#[tokio::test(flavor = "local")]
async fn case_57_reserve_counts_an_adopted_run_before_any_task_has_run() {
    let rig = found_queued_and_running(ONE).await;
    let limits = gate(8, &rig.fx.spaces);
    let engine = rig_engine(&rig, &limits);

    adopt_into(&engine, &limits, &rid_ref()).await;
    assert_busy("reserve with Skip after the adoption of R", &limits, 1);

    adopt_into(&engine, &limits, &second()).await;
    assert_queue_taken("reserve with Queue after the adoption of Q", &limits, 1);
    let _third = allowed(
        "reserve with Queue and max_runs 2",
        reserve_w(&limits, 2, OnOverlap::Queue),
    );
}

/// Case 58: an `adopted` that comes late does not hold the gate.
#[tokio::test(flavor = "local")]
async fn case_58_an_adopted_that_comes_late_does_not_hold_the_gate() {
    let rig = Rig::accepted(ONE).await;
    rig.launcher.alive(&p1());
    rig.seed(ONE, RunStatus::Running, &[rig.open_with("a", &p1())])
        .await;
    let limits = gate(8, &rig.fx.spaces);
    let engine = rig_engine(&rig, &limits);

    let run = cancel_kit::adopted(cancel_kit::adopt_of(&engine, &rid_ref()).await);
    rig.fx.settle().await;
    limits.adopted(run);
    limits.release();

    assert!(limits.is_open(), "right after release()");
    assert_eq!(limits.steps(), load(8, 1, 0));
}

/// Case 59: a queued run with a cancel request is not counted.
#[tokio::test(flavor = "local")]
async fn case_59_a_queued_run_with_a_cancel_request_is_not_counted() {
    let rig = Rig::accepted(ONE).await;
    rig.seed_requested(ONE, RunStatus::Queued, &[], &[1]).await;
    let limits = gate(8, &rig.fx.spaces);
    let engine = rig_engine(&rig, &limits);

    let summary = adopt_into(&engine, &limits, &rid_ref()).await;
    assert!(summary.cancel_requested, "{summary:?}");

    let _free = allowed(
        "reserve with Skip beside a queued run with a cancel request",
        reserve_w(&limits, 1, OnOverlap::Skip),
    );
}

/// Case 60: an adopted queued run is counted, and then takes its place.
#[tokio::test(flavor = "local")]
async fn case_60_an_adopted_queued_run_is_counted_and_takes_its_place() {
    let rig = Rig::accepted(ONE).await;
    rig.seed(ONE, RunStatus::Queued, &[]).await;
    let limits = gate(8, &rig.fx.spaces);
    let engine = rig_engine(&rig, &limits);

    adopt_into(&engine, &limits, &rid_ref()).await;
    assert_busy("reserve with Skip after the adoption of Q", &limits, 1);

    limits.release();
    run_written(&rig.fx, "running", 1).await;
    assert_eq!(status_of(&rig.fx, &rid_ref()).await, RunStatus::Running);

    let _kept = allowed(
        "reserve with Queue while Q runs",
        reserve_w(&limits, 1, OnOverlap::Queue),
    );
    assert_queue_taken("the second reserve with Queue", &limits, 1);
}

/// Case 61: a run that is found in needs attention.
#[tokio::test(flavor = "local")]
async fn case_61_a_run_that_is_found_in_needs_attention() {
    let rig = Rig::accepted(ONE).await;
    rig.seed(ONE, RunStatus::NeedsAttention, &[rig.lost("a", 5)])
        .await;
    let limits = gate(8, &rig.fx.spaces);
    let engine = rig_engine(&rig, &limits);

    adopt_into(&engine, &limits, &rid_ref()).await;
    limits.release();
    assert!(!limits.is_open(), "right after release()");

    rig.fx.settle().await;
    assert!(limits.is_open(), "after the settling");
    assert_busy("reserve with Skip beside the resting run", &limits, 1);
}

/// Case 62: a cancel of a run that this engine never adopted.
#[tokio::test(flavor = "local")]
async fn case_62_a_cancel_of_a_run_that_this_engine_never_adopted() {
    let rig = Rig::accepted(ONE).await;
    rig.launcher.alive(&p1());
    rig.seed(ONE, RunStatus::Running, &[rig.open_with("a", &p1())])
        .await;
    let limits = open_gate(1, &rig.fx.spaces);
    let engine = rig_engine(&rig, &limits);

    let run = cancel_kit::driven(cancel_of(&engine, &rid_ref()).await);
    rig.fx.settle().await;
    assert_eq!(limits.steps(), load(1, 1, 0), "while the attempt is open");

    rig.stop_result("a", 5);
    rig.launcher.gone(&p1());
    rig.waits_pass(1).await;
    assert_ended(cancel_kit::ended(run).await, RunStatus::Cancelled);
    rig.fx.settle().await;
    assert_eq!(status_of(&rig.fx, &rid_ref()).await, RunStatus::Cancelled);
    assert_eq!(limits.steps(), load(1, 0, 0));

    let _free = allowed(
        "reserve with Skip after the cancel",
        reserve_w(&limits, 1, OnOverlap::Skip),
    );
}

/// Case 86: `adopted` on an open gate.
#[tokio::test(flavor = "local")]
async fn case_86_adopted_on_an_open_gate() {
    let rig = Rig::accepted(ONE).await;
    rig.launcher.alive(&p1());
    rig.seed(ONE, RunStatus::Running, &[rig.open_with("a", &p1())])
        .await;
    let limits = open_gate(1, &rig.fx.spaces);
    let engine = rig_engine(&rig, &limits);

    adopt_into(&engine, &limits, &rid_ref()).await;
    assert!(limits.is_open(), "right after adopted()");
    drop(allowed(
        "reserve with Skip before any task has run",
        reserve_w(&limits, 1, OnOverlap::Skip),
    ));

    rig.fx.settle().await;
    assert!(limits.is_open(), "after the settling");
    assert_eq!(limits.steps(), load(1, 1, 0));
    assert_busy("reserve with Skip after the settling", &limits, 1);
}
