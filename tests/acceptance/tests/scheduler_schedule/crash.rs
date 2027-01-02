//! Section 5 of the test cases: what a crash leaves. Also the cases 75 and 76.
//!
//! Every case starts with `team/daily` (D) accepted and a first scheduler that is gone. The
//! tests build on disk what that scheduler and its crash leave, and call `load` on a new
//! scheduler (specification, section 7).

use pero_contracts::RunId;
use pero_contracts::state::Trigger;

use crate::support::{Bench, D, Session, alice, case_1_released, i, run_ref, run_target, t, ts};

/// The clock of most cases of this section: five minutes after the fire time `T(25)`.
fn five_past() -> pero_contracts::Timestamp {
    ts("2026-12-25T03:05:00.000Z")
}

/// `team/daily` (D) accepted, with this file, at this clock.
async fn daily_with_file(now: pero_contracts::Timestamp, from: u32, to: u32) -> Bench {
    let bench = Bench::new(now);
    bench.accept("team", "daily", D).await;
    bench.put_file("team", "daily", i(from, to)).await;
    bench
}

/// What case 17 expects of a new scheduler after `load`, and of its first turn after
/// `release`.
async fn as_case_17(bench: &Bench, session: &Session) {
    assert_eq!(session.next_fire_of("team", "daily"), Some(t(25)));
    assert_eq!(session.rec.count(), 0, "no call after load");
    assert_eq!(bench.file("team", "daily").await, Some(i(23, 24)));

    session.scheduler.release();
    let turned = session.turned().await;

    let call = turned.one();
    assert_eq!(call.due.scheduled_for, t(25));
    assert_eq!(call.due.interval, i(24, 25));
    assert_eq!(bench.file("team", "daily").await, Some(i(24, 25)));
}

/// Case 17 (K1): the file ends before the fire time, and there is no run.
#[tokio::test(flavor = "local")]
async fn case_17_a_missed_fire_time_starts_once_after_release() {
    let bench = daily_with_file(five_past(), 23, 24).await;

    let session = bench.load().await;

    as_case_17(&bench, &session).await;
}

/// Case 18 (K2): a marker whose run has no folder.
#[tokio::test(flavor = "local")]
async fn case_18_a_marker_without_a_run_counts_for_nothing() {
    let bench = daily_with_file(five_past(), 23, 24).await;
    let address = run_ref("team", "daily", RunId::new(t(25), 7));
    bench.fs.add_active(address.clone());

    let session = bench.load().await;

    assert_eq!(bench.fs.targets_of("run_state"), [run_target(&address)]);
    assert_eq!(bench.fs.count_of("run_context"), 0);
    as_case_17(&bench, &session).await;
    assert_eq!(bench.fs.targets_of("run_state"), [run_target(&address)]);
    assert_eq!(bench.fs.count_of("run_context"), 0);
}

/// Case 19 (K3): the run of the fire time exists, and the file was not written.
#[tokio::test(flavor = "local")]
async fn case_19_an_active_scheduled_run_settles_its_fire_time() {
    let bench = daily_with_file(five_past(), 23, 24).await;
    bench.x(25).await;

    let session = bench.load().await;
    assert_eq!(bench.file("team", "daily").await, Some(i(24, 25)));
    assert_eq!(session.next_fire_of("team", "daily"), Some(t(26)));

    session.scheduler.release();
    let turned = session.turned().await;
    assert_eq!(turned.calls, []);
    assert_eq!(turned.answer, Some(t(26)));
}

/// Case 20 (K3): as case 19, and a later fire time has passed as well.
#[tokio::test(flavor = "local")]
async fn case_20_a_later_missed_fire_time_still_starts() {
    let bench = daily_with_file(ts("2026-12-27T10:00:00.000Z"), 23, 24).await;
    bench.x(25).await;

    let session = bench.load().await;
    assert_eq!(bench.file("team", "daily").await, Some(i(24, 25)));

    session.scheduler.release();
    let turned = session.turned().await;
    let call = turned.one();
    assert_eq!(call.due.scheduled_for, t(27));
    assert_eq!(call.due.interval, i(26, 27));
}

/// Case 21 (K4): the file is written, so no run is read.
#[tokio::test(flavor = "local")]
async fn case_21_a_workflow_that_is_not_behind_has_no_run_read() {
    let bench = daily_with_file(five_past(), 24, 25).await;
    bench.x(25).await;

    let session = bench.load().await;
    session.scheduler.release();
    let turned = session.turned().await;

    assert_eq!(turned.calls, []);
    assert_eq!(session.rec.count(), 0);
    assert_eq!(bench.fs.count_of("run_state"), 0);
    assert_eq!(bench.fs.count_of("run_context"), 0);
    assert_eq!(bench.fs.count_of("active_runs"), 1);
}

/// Case 22: a manual run and a run of another workflow raise no mark.
#[tokio::test(flavor = "local")]
async fn case_22_a_manual_run_and_another_workflow_settle_nothing() {
    let bench = daily_with_file(five_past(), 23, 24).await;
    bench
        .active_run(
            "team",
            "daily",
            five_past(),
            Trigger::Manual,
            alice(),
            i(24, 25),
        )
        .await;
    bench.accept("team", "other", D).await;
    bench.put_file("team", "other", i(24, 25)).await;
    bench.scheduled_run("team", "other", 25).await;

    let session = bench.load().await;
    session.scheduler.release();
    let turned = session.turned().await;

    let call = turned.one();
    assert_eq!(call.of(), "team/daily");
    assert_eq!(call.due.scheduled_for, t(25));
    assert_eq!(session.rec.count(), 1, "no call for team/other");
}

/// Case 23: of two active scheduled runs the later one gives the mark and the file.
#[tokio::test(flavor = "local")]
async fn case_23_the_latest_active_scheduled_run_gives_the_file() {
    let bench = daily_with_file(five_past(), 22, 23).await;
    bench.x(24).await;
    bench.x(25).await;

    let session = bench.load().await;

    assert_eq!(bench.file("team", "daily").await, Some(i(24, 25)));
    assert_eq!(session.next_fire_of("team", "daily"), Some(t(26)));
}

/// Case 23, second form (the ruling at the end of design review 2, "The one change"): the
/// run with the later run id has the earlier fire time, so the store lists it first, and
/// the latest fire time still gives the mark and the file (S20).
#[tokio::test(flavor = "local")]
async fn case_23_the_latest_fire_time_counts_whatever_the_order_of_the_run_ids() {
    let bench = daily_with_file(five_past(), 22, 23).await;
    let x = bench.x(25).await;
    let later_id = bench
        .active_run(
            "team",
            "daily",
            ts("2026-12-25T03:04:00.000Z"),
            Trigger::Schedule {
                scheduled_for: t(24),
            },
            pero_contracts::state::Actor::Daemon,
            i(23, 24),
        )
        .await;
    let listed: Vec<String> = bench.active_runs().await.iter().map(run_target).collect();
    assert_eq!(
        listed,
        [run_target(&later_id), run_target(&x)],
        "the premise: the store lists the run with the later run id first"
    );

    let session = bench.load().await;

    assert_eq!(bench.file("team", "daily").await, Some(i(24, 25)));
    assert_eq!(session.next_fire_of("team", "daily"), Some(t(26)));
}

/// Case 24: only the runs of a workflow that is behind are read.
#[tokio::test(flavor = "local")]
async fn case_24_only_the_runs_of_a_workflow_that_is_behind_are_read() {
    let bench = daily_with_file(five_past(), 23, 24).await;
    bench.accept("team", "current", D).await;
    bench.put_file("team", "current", i(24, 25)).await;
    bench.scheduled_run("team", "current", 25).await;
    bench.accept("team", "paused", D).await;
    bench.pause("team", "paused", true).await;
    bench.put_file("team", "paused", i(23, 24)).await;
    bench.scheduled_run("team", "paused", 25).await;
    let x = bench.x(25).await;

    let _session = bench.load().await;

    assert_eq!(bench.fs.count_of("active_runs"), 1);
    assert_eq!(bench.fs.targets_of("run_state"), [run_target(&x)]);
    assert_eq!(bench.fs.targets_of("run_context"), [run_target(&x)]);
}

/// Case 25: a run that exists and whose context cannot be read raises no mark.
#[tokio::test(flavor = "local")]
async fn case_25_a_context_that_cannot_be_read_settles_nothing() {
    let bench = daily_with_file(five_past(), 23, 24).await;
    bench.x(25).await;
    bench.fs.fail("run_context");

    let session = bench.load().await;

    as_case_17(&bench, &session).await;
}

/// Case 26: the write of the file fails once and is tried again in the next turn.
#[tokio::test(flavor = "local")]
async fn case_26_a_failed_write_of_the_file_is_tried_again() {
    let (bench, session) = case_1_released().await;
    bench.fs.fail_next("write_last_interval");

    let first = bench.turn_at(&session, t(25)).await;
    assert_eq!(first.calls.len(), 1, "one call in the first turn");
    assert_eq!(bench.file("team", "daily").await, Some(i(23, 24)));
    assert_eq!(first.answer, Some(t(26)));

    let second = session.turned().await;
    assert_eq!(second.calls, []);
    assert_eq!(bench.file("team", "daily").await, Some(i(24, 25)));
}

/// Case 27: a later write of the file replaces the one that failed.
#[tokio::test(flavor = "local")]
async fn case_27_a_later_write_replaces_the_one_that_failed() {
    let (bench, session) = case_1_released().await;
    bench.fs.fail("write_last_interval");

    let first = bench.turn_at(&session, t(25)).await;
    assert_eq!(first.calls.len(), 1, "one call in the first turn");

    bench.fs.lift("write_last_interval");
    let second = bench.turn_at(&session, t(26)).await;
    assert_eq!(second.calls.len(), 1, "one call in the second turn");
    assert_eq!(bench.file("team", "daily").await, Some(i(25, 26)));
}

/// Case 75 (K2): the marker and the folder are there, the run state is not.
#[tokio::test(flavor = "local")]
async fn case_75_a_run_without_a_run_state_counts_for_nothing() {
    let bench = daily_with_file(five_past(), 23, 24).await;
    let x = bench.x(25).await;
    bench.fs.no_run_state(&x);

    let session = bench.load().await;
    assert_eq!(bench.file("team", "daily").await, Some(i(23, 24)));
    assert_eq!(session.next_fire_of("team", "daily"), Some(t(25)));
    assert_eq!(bench.fs.count_of("run_state"), 1);
    assert_eq!(bench.fs.count_of("run_context"), 0);

    session.scheduler.release();
    let turned = session.turned().await;
    let call = turned.one();
    assert_eq!(call.due.scheduled_for, t(25));
    assert_eq!(call.due.interval, i(24, 25));
}

/// Case 76: a run state that cannot be read is the state of a run that exists.
#[tokio::test(flavor = "local")]
async fn case_76_a_run_state_that_cannot_be_read_is_a_run_that_exists() {
    let bench = daily_with_file(five_past(), 23, 24).await;
    let x = bench.x(25).await;
    bench.fs.fail_for("run_state", &run_target(&x));

    let session = bench.load().await;
    assert_eq!(bench.file("team", "daily").await, Some(i(24, 25)));
    assert_eq!(session.next_fire_of("team", "daily"), Some(t(26)));
    assert_eq!(bench.fs.count_of("run_context"), 1);

    session.scheduler.release();
    let turned = session.turned().await;
    assert_eq!(turned.calls, []);
}
