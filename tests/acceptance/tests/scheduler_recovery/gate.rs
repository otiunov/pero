//! Section 5 of the test cases, the gate: the cases 18 to 25.
//!
//! R is the run `RID` of the fixture: the helpers that end an attempt that was found are tied
//! to it, so the run with an open attempt is always R. "In both orders" is made by giving the
//! other run the newer id N (`SECOND`) or the older id O (`run_w(6)`): the recovery adopts in
//! the order of the ids.

use pero_contracts::api::RunRef;
use pero_contracts::state::{RunStatus, StepStatus};

use crate::adopt_kit::{Kit, Liveness, p1};
use crate::cancel_kit::Rig;
use crate::own::{
    DB1, TWO, TWO_DB, assert_busy, found_ends, launched, launches, load, pool_load, run_w,
    run_written, second, seed_queued, seed_ready, status_of, steps_of,
};
use crate::stage::{self, entries, report};
use crate::support::{ONE, names, rid_ref, statuses};

/// `body` accepted on the rig, and R found running with an open attempt that is alive.
async fn found_running_and_alive(body: &str) -> Rig {
    let rig = Rig::accepted(body).await;
    rig.launcher.alive(&p1());
    rig.seed(body, RunStatus::Running, &[rig.open_with("a", &p1())])
        .await;
    rig
}

/// The cases 18 and 19: a run that was found queued does not overtake R, which was found
/// running. `expected` is the report.
async fn a_queued_run_does_not_overtake(queued: &RunRef, expected: &[(&RunRef, &str)]) {
    let r = rid_ref();
    let rig = found_running_and_alive(ONE).await;
    seed_queued(&rig, ONE, queued).await;
    let stage = stage::on_rig(&rig, 8).await;

    let recovery = stage.recover().await;

    assert!(!stage.is_open(), "is_open() at the return");
    assert!(stage.is_released(), "is_released() at the return");
    assert_busy("reserve at the return", &stage.limits, 1);
    assert_eq!(report(&recovery), entries(expected), "{recovery:?}");

    rig.fx.settle().await;
    assert!(stage.is_open(), "is_open() after the settling");
    assert_eq!(status_of(&rig.fx, queued).await, RunStatus::Queued);
    assert_eq!(launches(&rig.fx), launched(&[]), "nothing is launched");

    found_ends(&rig).await;
    run_written(&rig.fx, "success", 1).await;
    assert_eq!(status_of(&rig.fx, &r).await, RunStatus::Success);

    rig.launched_in(&queued.run_id, "a").await;
    assert_eq!(status_of(&rig.fx, queued).await, RunStatus::Running);
    assert_eq!(launches(&rig.fx), launched(&[(queued, "a")]));
}

/// Case 18: a run that was found queued does not overtake a run of the same workflow that was
/// found running; the queued run has the newer id.
#[tokio::test(flavor = "local")]
async fn case_18_a_queued_run_does_not_overtake_a_run_that_was_found_running() {
    let (r, n) = (rid_ref(), second());
    a_queued_run_does_not_overtake(&n, &[(&r, "Driven as running"), (&n, "Driven as queued")])
        .await;
}

/// Case 19: the same with the queued run as the older one.
#[tokio::test(flavor = "local")]
async fn case_19_the_same_with_the_queued_run_as_the_older_one() {
    let (r, o) = (rid_ref(), run_w(6));
    a_queued_run_does_not_overtake(&o, &[(&o, "Driven as queued"), (&r, "Driven as running")])
        .await;
}

/// The cases 20 and 21: a step that is ready waits while the attempt that was found running
/// in R holds the only place of the global limit.
async fn a_ready_step_waits_for_the_only_place(ready: &RunRef) {
    let rig = found_running_and_alive(TWO).await;
    seed_ready(&rig, TWO, ready).await;
    let stage = stage::on_rig(&rig, 1).await;

    let recovery = stage.recover().await;

    assert!(!stage.is_open(), "is_open() at the return");
    assert_eq!(recovery.runs.len(), 2, "{recovery:?}");

    rig.fx.settle().await;
    assert!(stage.is_open(), "is_open() after the settling");
    assert_eq!(stage.limits.steps(), load(1, 1, 1));
    assert_eq!(launches(&rig.fx), launched(&[]), "nothing is launched");
    assert_eq!(
        steps_of(&rig.fx, ready).await,
        statuses(&[("a", StepStatus::Waiting)])
    );

    found_ends(&rig).await;
    rig.launched_in(&ready.run_id, "a").await;
    assert_eq!(launches(&rig.fx), launched(&[(ready, "a")]));
}

/// Case 20: a ready step waits for the only place of the global limit; its run has the newer
/// id.
#[tokio::test(flavor = "local")]
async fn case_20_a_ready_step_waits_for_the_only_place_of_the_global_limit() {
    a_ready_step_waits_for_the_only_place(&second()).await;
}

/// Case 21: the same with the run of the ready step as the older one.
#[tokio::test(flavor = "local")]
async fn case_21_the_same_with_the_run_of_the_ready_step_as_the_older_one() {
    a_ready_step_waits_for_the_only_place(&run_w(6)).await;
}

/// The cases 22 and 23, on the kit: a step that is ready waits while the attempt that was
/// found running in R holds the only place of the pool `db`.
async fn a_ready_step_waits_for_the_place_of_its_pool(ready: &RunRef) {
    let kit = Kit::with_space_file(DB1);
    kit.fx.accept(TWO_DB, None).await;
    kit.launcher.script(&p1(), Liveness::Alive);
    kit.seed(TWO_DB, RunStatus::Running, &[kit.open_with("a", &p1())])
        .await;
    seed_ready(&kit, TWO_DB, ready).await;
    let stage = stage::on_kit(&kit, 8).await;

    stage.recover().await;

    assert!(!stage.is_open(), "is_open() at the return");

    kit.fx.settle().await;
    assert!(stage.is_open(), "is_open() after the settling");
    assert_eq!(pool_load(&stage.limits, "demo", "db"), load(1, 1, 1));
    assert_eq!(stage.limits.steps(), load(8, 1, 1));
    assert_eq!(launches(&kit.fx), launched(&[]), "nothing is launched");

    found_ends(&kit).await;
    kit.fx.seen("start a").await;
    kit.fx.settle().await;
    assert_eq!(launches(&kit.fx), launched(&[(ready, "a")]));
    assert_eq!(pool_load(&stage.limits, "demo", "db"), load(1, 1, 0));
}

/// Case 22: a ready step waits for the only place of its pool; its run has the newer id.
#[tokio::test(flavor = "local")]
async fn case_22_a_ready_step_waits_for_the_only_place_of_its_pool() {
    a_ready_step_waits_for_the_place_of_its_pool(&second()).await;
}

/// Case 23: the same with the run of the ready step as the older one.
#[tokio::test(flavor = "local")]
async fn case_23_the_same_with_the_run_of_the_ready_step_as_the_older_one() {
    a_ready_step_waits_for_the_place_of_its_pool(&run_w(6)).await;
}

/// Case 24: of two runs that were found running, each with a step that is ready, the step of
/// the run with the older id gets the one place.
#[tokio::test(flavor = "local")]
async fn case_24_of_two_ready_steps_the_one_of_the_older_run_is_started() {
    let (o, n) = (run_w(6), second());
    let rig = Rig::accepted(TWO).await;
    seed_ready(&rig, TWO, &n).await;
    seed_ready(&rig, TWO, &o).await;
    let stage = stage::on_rig(&rig, 1).await;

    let recovery = stage.recover().await;
    rig.launched_in(&o.run_id, "a").await;
    rig.fx.settle().await;

    assert_eq!(
        report(&recovery),
        entries(&[(&o, "Driven as running"), (&n, "Driven as running")]),
        "{recovery:?}"
    );
    assert_eq!(launches(&rig.fx), launched(&[(&o, "a")]));
    assert_eq!(stage.limits.steps(), load(1, 1, 1));
}

/// Case 25: a run that was found in needs attention is adopted, rests, and keeps the place of
/// its workflow.
#[tokio::test(flavor = "local")]
async fn case_25_a_run_found_in_needs_attention_rests_and_keeps_its_place() {
    let r = rid_ref();
    let rig = Rig::accepted(ONE).await;
    rig.seed(ONE, RunStatus::NeedsAttention, &[rig.lost("a", 5)])
        .await;
    let stage = stage::on_rig(&rig, 8).await;

    let recovery = stage.recover().await;

    assert!(!stage.is_open(), "is_open() at the return");
    assert_eq!(
        report(&recovery),
        entries(&[(&r, "Driven as needs_attention")]),
        "{recovery:?}"
    );

    rig.fx.settle().await;
    assert!(stage.is_open(), "is_open() after the settling");
    assert_eq!(status_of(&rig.fx, &r).await, RunStatus::NeedsAttention);
    assert_eq!(launches(&rig.fx), launched(&[]), "nothing is launched");
    assert_eq!(
        stage.events_since(&rig.fx),
        names(&[]),
        "no event was recorded"
    );
    assert_busy(
        "reserve beside the run that rests in needs attention",
        &stage.limits,
        1,
    );
}
