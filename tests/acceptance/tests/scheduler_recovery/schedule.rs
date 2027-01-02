//! Section 6 of the test cases, the schedule: the cases 26 to 36 and 45.
//!
//! The workflow is the hourly workflow with the step of `ONE`, unless the case names another,
//! and the gate is gate(8) everywhere. T0 is a fire time; `fire(h)` is T0 + h hours.

use std::rc::Rc;

use pero_contracts::Timestamp;
use pero_contracts::api::RunRef;
use pero_contracts::state::{RunStatus, Trigger};

use crate::adopt_kit::{p1, write_file};
use crate::cancel_kit::Rig;
use crate::own::{QUEUE1, fire, found_ends, launched, launches, run_written, status_of};
use crate::stage::{
    self, entries, file_end, file_ends_at, hourly, hours_before, report, scheduled_new_run,
    seed_marker, seed_scheduled,
};
use crate::support::{ONE, at, rid_ref, run_state};

/// T0 + 5 min.
fn five_past() -> Timestamp {
    at(300)
}

/// T0 + 1 h + 5 min.
fn five_past_the_next_hour() -> Timestamp {
    at(3900)
}

/// The hourly workflow `body` accepted on the rig, the file that ends at `file_end`, and the
/// clock at `now`.
async fn hourly_rig(body: &str, file_end: Timestamp, now: Timestamp) -> Rig {
    let rig = Rig::accepted(body).await;
    file_ends_at(&rig.fx, file_end).await;
    rig.fx.clock.set(now);
    rig
}

/// R, a scheduled run for T0, found running with an open attempt of `a` whose process is
/// `P1`. What is known of the process is said by the case.
async fn found_running(rig: &Rig, body: &str) {
    seed_scheduled(rig, body, &[rig.open_with("a", &p1())]).await;
}

/// The trigger of a run of the schedule for this fire time.
fn scheduled_for(fire_time: Timestamp) -> Trigger {
    Trigger::Schedule {
        scheduled_for: fire_time,
    }
}

/// The trigger in the stored context of a run.
async fn trigger_of(rig: &Rig, run: &RunRef) -> Trigger {
    rig.fx.stored_context(run).await.trigger
}

/// Case 26: no turn starts a run before the recovery has answered; the turn after it starts
/// the fire time that was missed.
#[tokio::test(flavor = "local")]
async fn case_26_no_turn_starts_a_run_before_the_recovery() {
    let body = hourly(ONE);
    let rig = hourly_rig(&body, hours_before(1), five_past()).await;
    let stage = stage::on_rig(&rig, 8).await;

    assert_eq!(stage.turn().await, None, "the turn before the recovery");
    assert_eq!(rig.fx.count("create"), 0, "no run was created");

    let recovery = stage.recover().await;
    assert_eq!(report(&recovery), entries(&[]), "{recovery:?}");

    assert_eq!(stage.turn().await, Some(fire(1)), "the second turn");
    let run = stage::the_active_run(&rig.fx).await;
    assert_eq!(trigger_of(&rig, &run).await, scheduled_for(at(0)));
}

/// Case 27: a loop of the schedule that was spawned before the recovery does nothing until
/// the recovery has answered.
#[tokio::test(flavor = "local")]
async fn case_27_a_loop_that_was_spawned_before_does_nothing_until_the_recovery() {
    let body = hourly(ONE);
    let rig = hourly_rig(&body, hours_before(1), five_past()).await;
    let stage = stage::on_rig(&rig, 8).await;
    let task = stage.spawn_run();
    rig.fx.settle().await;

    assert_eq!(
        rig.fx.count("create"),
        0,
        "no run was created before the recovery"
    );

    stage.recover().await;
    rig.fx.seen("start a").await;
    rig.fx.settle().await;

    assert_eq!(rig.fx.count("create"), 1, "one run was created");
    assert_eq!(stage::active(&rig.fx).await.len(), 1, "one run is active");

    task.abort();
}

/// Case 28: a scheduled run whose last interval file was not written and whose attempt still
/// runs is not started a second time.
#[tokio::test(flavor = "local")]
async fn case_28_a_scheduled_run_that_still_runs_is_not_started_again() {
    let r = rid_ref();
    let body = hourly(ONE);
    let rig = hourly_rig(&body, hours_before(1), five_past()).await;
    rig.launcher.alive(&p1());
    found_running(&rig, &body).await;
    let stage = stage::on_rig(&rig, 8).await;

    assert_eq!(file_end(&rig.fx).await, Some(at(0)), "after the load");

    stage.recover().await;

    assert_eq!(stage.turn().await, Some(fire(1)), "the turn");
    assert_eq!(stage::active(&rig.fx).await, stage::runs(&[&r]));
    assert_eq!(rig.fx.count("create"), 0, "no run was created");
}

/// Case 29: the same when the attempt ended while the daemon was down.
#[tokio::test(flavor = "local")]
async fn case_29_a_scheduled_run_whose_attempt_ended_is_not_started_again() {
    let body = hourly(ONE);
    let rig = hourly_rig(&body, hours_before(1), five_past()).await;
    found_running(&rig, &body).await;
    rig.res("a", 1, 5, 0);
    let stage = stage::on_rig(&rig, 8).await;

    stage.recover().await;
    run_written(&rig.fx, "success", 1).await;

    assert_eq!(stage.turn().await, Some(fire(1)), "the turn");
    assert_eq!(stage::active(&rig.fx).await, stage::runs(&[]));
    assert_eq!(launches(&rig.fx), launched(&[]), "nothing was launched");
    assert_eq!(rig.fx.count("create"), 0, "no run was created");
}

/// Case 30: the same when the wrapper is gone and left no result.
#[tokio::test(flavor = "local")]
async fn case_30_a_scheduled_run_whose_process_is_gone_is_not_started_again() {
    let r = rid_ref();
    let body = hourly(ONE);
    let rig = hourly_rig(&body, hours_before(1), five_past()).await;
    rig.launcher.gone(&p1());
    found_running(&rig, &body).await;
    let stage = stage::on_rig(&rig, 8).await;

    stage.recover().await;
    run_written(&rig.fx, "needs_attention", 1).await;

    assert_eq!(stage.turn().await, Some(fire(1)), "the turn");
    assert_eq!(stage::active(&rig.fx).await, stage::runs(&[&r]));
    assert_eq!(status_of(&rig.fx, &r).await, RunStatus::NeedsAttention);
    assert_eq!(launches(&rig.fx), launched(&[]), "nothing was launched");
    assert_eq!(rig.fx.count("create"), 0, "no run was created");
}

/// Case 31: the same when the run had finished and kept its marker.
#[tokio::test(flavor = "local")]
async fn case_31_a_scheduled_run_that_finished_with_its_marker_is_not_started_again() {
    let r = rid_ref();
    let body = hourly(ONE);
    let rig = hourly_rig(&body, hours_before(1), five_past()).await;
    seed_scheduled(&rig, &body, &[rig.success("a", 5)]).await;
    rig.replace_run_json(&run_state(RunStatus::Success, Some(at(9))));
    let stage = stage::on_rig(&rig, 8).await;

    assert_eq!(file_end(&rig.fx).await, Some(at(0)), "after the load");

    let recovery = stage.recover().await;
    assert_eq!(
        report(&recovery),
        entries(&[(&r, "Finished(success)")]),
        "{recovery:?}"
    );

    assert_eq!(stage.turn().await, Some(fire(1)), "the turn");
    assert_eq!(stage::active(&rig.fx).await, stage::runs(&[]));
    assert_eq!(rig.fx.count("create"), 0, "no run was created");
}

/// Case 32: a marker whose creation was interrupted is a leftover, and the turn after the
/// recovery starts one run for its fire time.
#[tokio::test(flavor = "local")]
async fn case_32_a_marker_without_a_run_is_a_leftover_and_its_fire_time_is_started() {
    let r = rid_ref();
    let body = hourly(ONE);
    let rig = hourly_rig(&body, hours_before(1), five_past()).await;
    seed_marker(&rig, &scheduled_new_run(&body)).await;
    let stage = stage::on_rig(&rig, 8).await;

    assert_eq!(
        file_end(&rig.fx).await,
        Some(hours_before(1)),
        "after the load"
    );

    let recovery = stage.recover().await;
    assert_eq!(
        report(&recovery),
        entries(&[(&r, "Leftover")]),
        "{recovery:?}"
    );

    assert_eq!(stage.turn().await, Some(fire(1)), "the turn");
    let run = stage::the_active_run(&rig.fx).await;
    assert_ne!(run, r, "the active run is not R");
    assert_eq!(trigger_of(&rig, &run).await, scheduled_for(at(0)));
    assert_eq!(file_end(&rig.fx).await, Some(at(0)), "after the turn");
}

/// Case 33: a scheduled run whose run state does not read keeps its marker, and no run is
/// started for its fire time.
#[tokio::test(flavor = "local")]
async fn case_33_a_scheduled_run_whose_run_state_does_not_read() {
    let r = rid_ref();
    let body = hourly(ONE);
    let rig = hourly_rig(&body, hours_before(1), five_past()).await;
    rig.launcher.alive(&p1());
    found_running(&rig, &body).await;
    write_file(&rig.run_json(&r), b"");
    let stage = stage::on_rig(&rig, 8).await;

    let recovery = stage.recover().await;
    assert_eq!(
        report(&recovery),
        entries(&[(&r, "Failed(AdoptError::Read)")]),
        "{recovery:?}"
    );

    assert_eq!(stage.turn().await, Some(fire(1)), "the turn");
    assert_eq!(stage::active(&rig.fx).await, stage::runs(&[&r]));
    assert_eq!(rig.fx.count("create"), 0, "no run was created");
}

/// Case 34: a fire time that passed while the daemon was down is decided against what the
/// recovery found, also when the turn comes before any run task was polled: `skip` skips it
/// and the fire time is settled.
#[tokio::test(flavor = "local")]
async fn case_34_a_missed_fire_time_is_skipped_beside_a_run_that_was_found_running() {
    let r = rid_ref();
    let body = hourly(ONE);
    let rig = hourly_rig(&body, at(0), five_past_the_next_hour()).await;
    rig.launcher.alive(&p1());
    found_running(&rig, &body).await;
    let stage = stage::on_rig(&rig, 8).await;

    stage.recover().await;
    let next = stage.turn().await;

    assert_eq!(next, Some(fire(2)), "the turn");
    assert_eq!(stage::active(&rig.fx).await, stage::runs(&[&r]));
    assert_eq!(
        file_end(&rig.fx).await,
        Some(fire(1)),
        "the fire time is settled"
    );
}

/// Case 35: with `on_overlap: queue` the fire time that was missed creates one run, which
/// stays queued until the run that was found has ended.
#[tokio::test(flavor = "local")]
async fn case_35_a_missed_fire_time_is_queued_behind_a_run_that_was_found_running() {
    let r = rid_ref();
    let body = hourly(QUEUE1);
    let rig = hourly_rig(&body, at(0), five_past_the_next_hour()).await;
    rig.launcher.alive(&p1());
    found_running(&rig, &body).await;
    let stage = stage::on_rig(&rig, 8).await;

    stage.recover().await;
    let next = stage.turn().await;
    rig.fx.settle().await;

    assert_eq!(next, Some(fire(2)), "the turn");
    let active = stage::active(&rig.fx).await;
    assert_eq!(active.len(), 2, "two runs are active: {active:?}");
    let Some(new) = active.iter().find(|run| **run != r) else {
        panic!("no new run is active beside R: {active:?}");
    };
    assert_eq!(status_of(&rig.fx, new).await, RunStatus::Queued);
    assert_eq!(launches(&rig.fx), launched(&[]), "nothing is launched");
    assert_eq!(file_end(&rig.fx).await, Some(fire(1)), "after the turn");

    found_ends(&rig).await;
    rig.launched_in(&new.run_id, "a").await;
    assert_eq!(status_of(&rig.fx, new).await, RunStatus::Running);
}

/// Case 36: when the run that was found has ended before the turn, one run is started for the
/// fire time that was missed.
#[tokio::test(flavor = "local")]
async fn case_36_a_missed_fire_time_is_started_when_the_found_run_has_ended() {
    let body = hourly(ONE);
    let rig = hourly_rig(&body, at(0), five_past_the_next_hour()).await;
    found_running(&rig, &body).await;
    rig.res("a", 1, 5, 0);
    let stage = stage::on_rig(&rig, 8).await;

    stage.recover().await;
    run_written(&rig.fx, "success", 1).await;

    assert_eq!(stage.turn().await, Some(fire(2)), "the turn");
    let run = stage::the_active_run(&rig.fx).await;
    assert_eq!(trigger_of(&rig, &run).await, scheduled_for(fire(1)));
}

/// Case 45: the loop of the schedule, spawned after the recovery has returned, takes its
/// first turn after the first poll of the run task of the run that was adopted: over the
/// file history, which is not asked, the fire time that was missed is started.
#[tokio::test(flavor = "local")]
async fn case_45_the_loop_spawned_after_the_recovery_starts_the_missed_fire_time() {
    let r = rid_ref();
    let body = hourly(ONE);
    let rig = hourly_rig(&body, at(0), five_past_the_next_hour()).await;
    found_running(&rig, &body).await;
    rig.res("a", 1, 5, 0);
    let engine = rig.engine().with_history(Rc::clone(&rig.history));
    let stage = stage::over(&rig.fx, engine, 8).await;

    stage.recover().await;
    let task = stage.spawn_run();
    rig.fx.seen("start a").await;
    rig.fx.settle().await;

    assert_eq!(rig.fx.count("create"), 1, "one run was created");
    assert_eq!(rig.history.asked(), 0, "the history was not asked");
    assert_eq!(status_of(&rig.fx, &r).await, RunStatus::Success);
    let run = stage::the_active_run(&rig.fx).await;
    assert_ne!(run, r, "the active run is not R");
    assert_eq!(trigger_of(&rig, &run).await, scheduled_for(fire(1)));
    assert_eq!(launches(&rig.fx), launched(&[(&run, "a")]));
    assert!(stage.is_open(), "is_open()");

    task.abort();
}
