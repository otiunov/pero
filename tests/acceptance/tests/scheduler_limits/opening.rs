//! Section 11 of the test cases, with the engine: the opening after a restart (69 to 73), the
//! neighbours of the opening (79 to 83) and the run that opens with more than one open
//! attempt (89 and 90).
//!
//! R2, the run with the open attempt, is the run `RID` of the fixture; R1, the run that was
//! found running with its steps ready, has the id `SECOND`.

use pero_contracts::api::RunRef;
use pero_contracts::state::{RunStatus, StepStatus};
use pero_contracts::workflow::OnOverlap;
use pero_engine::Adoption;

use crate::adopt_kit::{Kit, Liveness, p1, p2};
use crate::cancel_kit::{FAILB, Rig, adopt_of, asked, cancel_of, given_up};
use crate::own::{
    DB1, PAR2, TWO, TWO_DB, adopt_into, allowed, assert_busy, found_ends, gate, kit_adopt_into,
    launched, launches, load, pool_load, reserve_w, rig_engine, run_written, second, seed_ready,
    status_of, steps_of,
};
use crate::support::{ONE, rid_ref, statuses};

/// The adoptions with R1, the run whose step is ready, first.
fn ready_first() -> [RunRef; 2] {
    [second(), rid_ref()]
}

/// The adoptions with R2, the run of the open attempt, first.
fn open_first() -> [RunRef; 2] {
    [rid_ref(), second()]
}

/// The start of case 69: the rig with `TWO` accepted; `p1()` alive; R2 seeded `running` with
/// an open attempt of `a`; R1 seeded as a run found running with a step that is ready.
async fn ready_beside_open() -> Rig {
    let rig = Rig::accepted(TWO).await;
    rig.launcher.alive(&p1());
    rig.seed(TWO, RunStatus::Running, &[rig.open_with("a", &p1())])
        .await;
    seed_ready(&rig, TWO, &second()).await;
    rig
}

/// The cases 69 and 70.
async fn a_ready_step_and_the_global_limit(order: [RunRef; 2]) {
    let r1 = second();
    let rig = ready_beside_open().await;
    let limits = gate(1, &rig.fx.spaces);
    let engine = rig_engine(&rig, &limits);

    for run in &order {
        let summary = adopt_into(&engine, &limits, run).await;
        assert_eq!(summary.status, RunStatus::Running, "{summary:?}");
    }
    limits.release();
    assert!(!limits.is_open(), "right after release()");

    rig.fx.settle().await;
    assert!(limits.is_open(), "after the settling");
    assert_eq!(limits.steps(), load(1, 1, 1));
    assert_eq!(launches(&rig.fx), launched(&[]), "nothing is launched");
    assert_eq!(
        steps_of(&rig.fx, &r1).await,
        statuses(&[("a", StepStatus::Waiting)])
    );

    found_ends(&rig).await;
    rig.launched_in(&r1.run_id, "a").await;
    assert_eq!(launches(&rig.fx), launched(&[(&r1, "a")]));
    assert_eq!(limits.steps(), load(1, 1, 0));
}

/// Case 69: a ready step of a run found running, the global limit, the ready run adopted
/// first.
#[tokio::test(flavor = "local")]
async fn case_69_a_ready_step_the_global_limit_the_ready_run_first() {
    a_ready_step_and_the_global_limit(ready_first()).await;
}

/// Case 70: the same with the run of the open attempt adopted first.
#[tokio::test(flavor = "local")]
async fn case_70_a_ready_step_the_global_limit_the_open_run_first() {
    a_ready_step_and_the_global_limit(open_first()).await;
}

/// The cases 71 and 72.
async fn a_ready_step_and_a_pool(order: [RunRef; 2]) {
    let r1 = second();
    let kit = Kit::with_space_file(DB1);
    kit.fx.accept(TWO_DB, None).await;
    kit.launcher.script(&p1(), Liveness::Alive);
    kit.seed(TWO_DB, RunStatus::Running, &[kit.open_with("a", &p1())])
        .await;
    seed_ready(&kit, TWO_DB, &r1).await;
    let limits = gate(8, &kit.fx.spaces);
    let engine = kit.engine_gated(&limits);

    for run in &order {
        kit_adopt_into(&engine, &limits, run).await;
    }
    limits.release();
    kit.fx.settle().await;

    assert!(limits.is_open(), "after the settling");
    assert_eq!(pool_load(&limits, "demo", "db"), load(1, 1, 1));
    assert_eq!(limits.steps(), load(8, 1, 1));
    assert_eq!(launches(&kit.fx), launched(&[]), "nothing is launched");

    found_ends(&kit).await;
    kit.fx.seen("start a").await;
    kit.fx.settle().await;
    assert_eq!(
        launches(&kit.fx),
        launched(&[(&r1, "a")]),
        "one launch, that of a of R1"
    );
    assert_eq!(pool_load(&limits, "demo", "db"), load(1, 1, 0));
    assert_eq!(limits.steps(), load(8, 1, 0));
}

/// Case 71: a ready step of a run found running, a pool, the ready run adopted first.
#[tokio::test(flavor = "local")]
async fn case_71_a_ready_step_a_pool_the_ready_run_first() {
    a_ready_step_and_a_pool(ready_first()).await;
}

/// Case 72: the same with the run of the open attempt adopted first.
#[tokio::test(flavor = "local")]
async fn case_72_a_ready_step_a_pool_the_open_run_first() {
    a_ready_step_and_a_pool(open_first()).await;
}

/// Case 73, one form: with a place free the step starts with no further event.
async fn with_a_place_free_the_step_starts(order: [RunRef; 2]) {
    let r1 = second();
    let rig = ready_beside_open().await;
    let limits = gate(2, &rig.fx.spaces);
    let engine = rig_engine(&rig, &limits);

    for run in &order {
        adopt_into(&engine, &limits, run).await;
    }
    limits.release();

    // No attempt ends and the clock is not moved: the wait below is all the case does.
    rig.launched_in(&r1.run_id, "a").await;
    assert_eq!(launches(&rig.fx), launched(&[(&r1, "a")]));
    assert_eq!(limits.steps(), load(2, 2, 0));
}

/// Case 73, with R1 adopted first: the wake of L52.
#[tokio::test(flavor = "local")]
async fn case_73_with_a_place_free_the_step_starts_the_ready_run_first() {
    with_a_place_free_the_step_starts(ready_first()).await;
}

/// Case 73, with R2 adopted first.
#[tokio::test(flavor = "local")]
async fn case_73_with_a_place_free_the_step_starts_the_open_run_first() {
    with_a_place_free_the_step_starts(open_first()).await;
}

/// Case 79: the first opening with no run to wait for.
#[tokio::test(flavor = "local")]
async fn case_79_the_first_opening_with_no_run_to_wait_for() {
    let rig = Rig::accepted(ONE).await;
    rig.seed(ONE, RunStatus::Queued, &[]).await;
    let limits = gate(8, &rig.fx.spaces);
    let engine = rig_engine(&rig, &limits);

    let summary = adopt_into(&engine, &limits, &rid_ref()).await;
    assert_eq!(summary.status, RunStatus::Queued, "{summary:?}");
    rig.fx.settle().await;
    assert!(!limits.is_open(), "held before release()");
    assert_eq!(status_of(&rig.fx, &rid_ref()).await, RunStatus::Queued);
    assert_eq!(launches(&rig.fx), launched(&[]), "nothing is launched");
    assert_busy("reserve with Skip beside the queued run", &limits, 1);

    limits.release();
    assert!(
        limits.is_open(),
        "right after release(), with no poll in between"
    );

    rig.launched("a").await;
    assert_eq!(status_of(&rig.fx, &rid_ref()).await, RunStatus::Running);
    assert_eq!(launches(&rig.fx), launched(&[(&rid_ref(), "a")]));
    assert_eq!(limits.steps(), load(8, 1, 0));
}

/// Case 80, one form: `release` comes while requests of adopted runs already wait.
async fn release_comes_while_requests_wait(order: [RunRef; 2]) {
    let r1 = second();
    let rig = ready_beside_open().await;
    let limits = gate(1, &rig.fx.spaces);
    let engine = rig_engine(&rig, &limits);

    for run in &order {
        adopt_into(&engine, &limits, run).await;
    }
    rig.fx.settle().await;
    assert!(!limits.is_open(), "held before release()");
    assert_eq!(limits.steps(), load(1, 1, 1));
    assert_eq!(launches(&rig.fx), launched(&[]), "nothing is launched");

    limits.release();
    assert!(limits.is_open(), "right after release()");
    rig.fx.settle().await;
    assert_eq!(limits.steps(), load(1, 1, 1));
    assert_eq!(
        launches(&rig.fx),
        launched(&[]),
        "still nothing is launched"
    );

    found_ends(&rig).await;
    rig.launched_in(&r1.run_id, "a").await;
    assert_eq!(launches(&rig.fx), launched(&[(&r1, "a")]));
    assert_eq!(limits.steps(), load(1, 1, 0));
}

/// Case 80, with R1 adopted first.
#[tokio::test(flavor = "local")]
async fn case_80_release_comes_while_requests_wait_the_ready_run_first() {
    release_comes_while_requests_wait(ready_first()).await;
}

/// Case 80, with R2 adopted first.
#[tokio::test(flavor = "local")]
async fn case_80_release_comes_while_requests_wait_the_open_run_first() {
    release_comes_while_requests_wait(open_first()).await;
}

/// Case 81: a cancel of an awaited run while the gate is held.
#[tokio::test(flavor = "local")]
async fn case_81_a_cancel_of_an_awaited_run_while_the_gate_is_held() {
    let (r1, r2) = (second(), rid_ref());
    let rig = ready_beside_open().await;
    let limits = gate(1, &rig.fx.spaces);
    let engine = rig_engine(&rig, &limits);
    adopt_into(&engine, &limits, &r1).await;
    adopt_into(&engine, &limits, &r2).await;

    asked(cancel_of(&engine, &r2).await);
    limits.release();
    rig.fx.settle().await;

    assert!(limits.is_open(), "after the settling");
    assert_eq!(limits.steps(), load(1, 1, 1));
    assert_eq!(launches(&rig.fx), launched(&[]), "nothing is launched");
    assert_eq!(rig.stop_requests(), vec!["request_stop P1".to_owned()]);

    rig.stop_result("a", 5);
    rig.launcher.gone(&p1());
    rig.waits_pass(1).await;
    rig.launched_in(&r1.run_id, "a").await;
    run_written(&rig.fx, "cancelled", 1).await;

    assert_eq!(launches(&rig.fx), launched(&[(&r1, "a")]));
    assert_eq!(status_of(&rig.fx, &r2).await, RunStatus::Cancelled);
    assert_eq!(limits.steps(), load(1, 1, 0));
}

/// Case 82: a run that `adopt` gives up is never awaited.
#[tokio::test(flavor = "local")]
async fn case_82_a_run_that_adopt_gives_up_is_never_awaited() {
    let rig = Rig::accepted(FAILB).await;
    rig.seed_requested(FAILB, RunStatus::Running, &rig.unusable(), &[1])
        .await;
    let limits = gate(8, &rig.fx.spaces);
    let engine = rig_engine(&rig, &limits);

    match adopt_of(&engine, &rid_ref()).await {
        Ok(Adoption::Finished(RunStatus::Cancelled)) => {}
        other => panic!("adopt did not answer Ok(Finished(cancelled)): {other:?}"),
    }
    limits.release();

    assert!(limits.is_open(), "right after release()");
    assert_eq!(limits.steps(), load(8, 0, 0));
    let _free = allowed(
        "reserve with Skip beside the run that was given up",
        reserve_w(&limits, 1, OnOverlap::Skip),
    );
}

/// Case 83: a cancel that gives a run up while the gate is held for another.
#[tokio::test(flavor = "local")]
async fn case_83_a_cancel_that_gives_a_run_up_while_the_gate_is_held() {
    let (r1, x) = (second(), rid_ref());
    let rig = Rig::accepted(FAILB).await;
    rig.seed(FAILB, RunStatus::Running, &rig.unusable()).await;
    seed_ready(&rig, FAILB, &r1).await;
    let limits = gate(8, &rig.fx.spaces);
    let engine = rig_engine(&rig, &limits);

    adopt_into(&engine, &limits, &r1).await;
    given_up(cancel_of(&engine, &x).await);
    assert!(!limits.is_open(), "the gate is still held");
    assert_eq!(limits.steps().running, 0, "nothing runs");

    limits.release();
    rig.fx.settle().await;

    assert!(limits.is_open(), "after the settling");
    assert_eq!(limits.steps(), load(8, 2, 0));
    // The two places are those of `a` and `c` of R1. A launch comes some time after its
    // place, so the case waits for the two.
    rig.launched_in(&r1.run_id, "a").await;
    rig.launched_in(&r1.run_id, "c").await;
    let mut seen = launches(&rig.fx);
    seen.sort();
    assert_eq!(seen, launched(&[(&r1, "a"), (&r1, "c")]));
    assert_eq!(status_of(&rig.fx, &x).await, RunStatus::Cancelled);
    assert_busy("reserve with max_runs 1: R1 holds one place", &limits, 1);
    let _free = allowed(
        "reserve with max_runs 2: X holds none",
        reserve_w(&limits, 2, OnOverlap::Skip),
    );
}

/// Case 89, one form: the run that opens has an attempt that ended while the daemon was
/// down.
async fn the_run_that_opens_has_an_attempt_that_ended(order: [RunRef; 2]) {
    let (r1, r2) = (second(), rid_ref());
    let rig = Rig::accepted(PAR2).await;
    rig.launcher.alive(&p2());
    rig.seed(
        PAR2,
        RunStatus::Running,
        &[rig.open_with("a", &p1()), rig.open_with("b", &p2())],
    )
    .await;
    rig.res("a", 1, 5, 0);
    seed_ready(&rig, PAR2, &r1).await;
    let limits = gate(1, &rig.fx.spaces);
    let engine = rig_engine(&rig, &limits);

    for run in &order {
        adopt_into(&engine, &limits, run).await;
    }
    limits.release();
    rig.fx.settle().await;

    assert!(limits.is_open(), "after the settling");
    assert_eq!(
        steps_of(&rig.fx, &r2).await,
        statuses(&[("a", StepStatus::Success), ("b", StepStatus::Running)])
    );
    assert_eq!(limits.steps(), load(1, 1, 2));
    assert_eq!(launches(&rig.fx), launched(&[]), "nothing is launched");

    rig.res("b", 1, 6, 0);
    rig.waits_pass(1).await;
    rig.launched_in(&r1.run_id, "a").await;
    assert_eq!(launches(&rig.fx), launched(&[(&r1, "a")]));
    assert_eq!(limits.steps(), load(1, 1, 1));
}

/// Case 89, with R1 adopted first.
#[tokio::test(flavor = "local")]
async fn case_89_the_run_that_opens_has_an_ended_attempt_the_ready_run_first() {
    the_run_that_opens_has_an_attempt_that_ended(ready_first()).await;
}

/// Case 89, with R2 adopted first.
#[tokio::test(flavor = "local")]
async fn case_89_the_run_that_opens_has_an_ended_attempt_the_open_run_first() {
    the_run_that_opens_has_an_attempt_that_ended(open_first()).await;
}

/// Case 90, one form: the run that opens has two open attempts, and the limit is two.
async fn the_run_that_opens_has_two_open_attempts(order: [RunRef; 2]) {
    let r1 = second();
    let rig = Rig::accepted(PAR2).await;
    rig.launcher.alive(&p1());
    rig.launcher.alive(&p2());
    rig.seed(
        PAR2,
        RunStatus::Running,
        &[rig.open_with("a", &p1()), rig.open_with("b", &p2())],
    )
    .await;
    seed_ready(&rig, PAR2, &r1).await;
    let limits = gate(2, &rig.fx.spaces);
    let engine = rig_engine(&rig, &limits);

    for run in &order {
        adopt_into(&engine, &limits, run).await;
    }
    limits.release();
    rig.fx.settle().await;

    assert!(limits.is_open(), "after the settling");
    assert_eq!(limits.steps(), load(2, 2, 2));
    assert_eq!(launches(&rig.fx), launched(&[]), "nothing is launched");

    found_ends(&rig).await;
    rig.launched_in(&r1.run_id, "a").await;
    assert_eq!(launches(&rig.fx), launched(&[(&r1, "a")]));
    assert_eq!(limits.steps(), load(2, 2, 1));
}

/// Case 90, with R1 adopted first.
#[tokio::test(flavor = "local")]
async fn case_90_the_run_that_opens_has_two_open_attempts_the_ready_run_first() {
    the_run_that_opens_has_two_open_attempts(ready_first()).await;
}

/// Case 90, with R2 adopted first.
#[tokio::test(flavor = "local")]
async fn case_90_the_run_that_opens_has_two_open_attempts_the_open_run_first() {
    the_run_that_opens_has_two_open_attempts(open_first()).await;
}
