//! Section 8 of the test cases: changes while the daemon runs. Also case 80.
//!
//! Every case starts with a scheduler that is loaded and released.

use std::num::NonZeroU32;

use pero_contracts::workflow::OnOverlap;
use pero_scheduler::DueRun;

use crate::support::{
    Bench, D, D15, H, MARS, OFF, WAW, case_1_released, case_1_start, i, noon_24, space, span, t,
    ts, workflow,
};

/// Case 46: `changed` reads nothing, and two calls for one workflow are one.
#[tokio::test(flavor = "local")]
async fn case_46_changed_reads_nothing_and_two_calls_are_one() {
    let (bench, session) = case_1_released().await;

    let seen = bench.fs.seen();
    session.changed("team", "daily");
    session.changed("team", "daily");
    assert_eq!(
        bench.fs.since(seen),
        [],
        "the store saw no call between the calls of changed and the turn"
    );
    let turned = session.turned().await;

    assert_eq!(
        bench.fs.targets_since(seen, "accepted_workflow"),
        ["team/daily"],
        "the turn reads the accepted copy once"
    );
    assert_eq!(turned.calls, []);
    assert_eq!(bench.file("team", "daily").await, Some(i(23, 24)));
}

/// Case 47: `changed` for a space that the scheduler does not have.
#[tokio::test(flavor = "local")]
async fn case_47_changed_for_an_unknown_space_changes_nothing() {
    let (bench, session) = case_1_released().await;

    session.changed("nowhere", "daily");
    let turned = session.turned().await;

    assert_eq!(session.scheduler.scheduled(), 1);
    assert_eq!(bench.file("team", "daily").await, Some(i(23, 24)));
    assert_eq!(turned.calls, []);
}

/// Case 48: a workflow that is new gets its entry and its file and starts nothing.
#[tokio::test(flavor = "local")]
async fn case_48_a_new_workflow_gets_an_entry_and_owes_nothing() {
    let bench = Bench::new(noon_24());
    let session = bench.released().await;

    bench.accept("team", "new", D).await;
    session.changed("team", "new");
    let turned = session.turned().await;

    assert_eq!(session.scheduler.scheduled(), 1);
    assert_eq!(bench.file("team", "new").await, Some(i(23, 24)));
    assert_eq!(turned.calls, []);
    assert_eq!(turned.answer, Some(t(25)));
}

/// Case 49: a new version with the same schedule does not lose the fire time, and the run
/// takes its limits from the new version.
#[tokio::test(flavor = "local")]
async fn case_49_a_new_version_with_the_same_schedule_keeps_the_fire_time() {
    let (bench, session) = case_1_released().await;

    bench.set(t(25));
    let lines = format!("{D}concurrency: {{max_runs: 3, on_overlap: queue}}\n");
    bench.accept("team", "daily", &lines).await;
    session.changed("team", "daily");
    let turned = session.turned().await;

    let Some(three) = NonZeroU32::new(3) else {
        panic!("3 is not zero");
    };
    assert_eq!(
        turned.one().due,
        DueRun {
            space: space("team"),
            workflow: workflow("daily"),
            scheduled_for: t(25),
            interval: i(24, 25),
            max_runs: three,
            on_overlap: OnOverlap::Queue,
        }
    );
}

/// Case 50: another schedule raises the mark to the latest fire time that has passed.
#[tokio::test(flavor = "local")]
async fn case_50_another_schedule_raises_the_mark_and_starts_nothing() {
    let (bench, session) = case_1_released().await;

    bench.set(ts("2026-12-24T18:00:00.000Z"));
    bench.accept("team", "daily", D15).await;
    session.changed("team", "daily");
    let first = session.turned().await;
    assert_eq!(first.calls, []);
    assert_eq!(
        bench.file("team", "daily").await,
        Some(span("2026-12-23T15:00:00.000Z", "2026-12-24T15:00:00.000Z"))
    );
    assert_eq!(first.answer, Some(ts("2026-12-25T15:00:00.000Z")));

    let second = bench.turn_at(&session, t(25)).await;
    assert_eq!(second.calls, []);

    let third = bench
        .turn_at(&session, ts("2026-12-25T15:00:00.000Z"))
        .await;
    assert_eq!(
        third.one().due.interval,
        span("2026-12-24T15:00:00.000Z", "2026-12-25T15:00:00.000Z")
    );
}

/// Case 51: another schedule never moves the mark back.
#[tokio::test(flavor = "local")]
async fn case_51_another_schedule_never_moves_the_mark_back() {
    let bench = Bench::new(ts("2026-12-24T11:30:00.000Z"));
    bench.accept("team", "daily", H).await;
    let session = bench.released().await;
    let start = bench.turn_at(&session, noon_24()).await;
    assert_eq!(start.calls.len(), 1, "one call in the turn of the start");
    let hour = span("2026-12-24T11:00:00.000Z", "2026-12-24T12:00:00.000Z");

    bench.set(ts("2026-12-24T12:30:00.000Z"));
    bench.accept("team", "daily", D).await;
    session.changed("team", "daily");
    let first = session.turned().await;
    assert_eq!(first.calls, []);
    assert_eq!(bench.file("team", "daily").await, Some(hour));
    assert_eq!(first.answer, Some(t(25)));

    let second = bench.turn_at(&session, t(25)).await;
    let call = second.one();
    assert_eq!(call.due.scheduled_for, t(25));
    assert_eq!(call.due.interval, i(24, 25));
}

/// Case 52: a pause that is told before the turn stops the run of that turn.
#[tokio::test(flavor = "local")]
async fn case_52_a_pause_before_the_turn_stops_the_run_of_the_turn() {
    let (bench, session) = case_1_released().await;

    bench.set(t(25));
    bench.pause("team", "daily", true).await;
    session.changed("team", "daily");
    let turned = session.turned().await;

    assert_eq!(turned.calls, []);
    assert_eq!(session.scheduler.scheduled(), 0);
    assert_eq!(bench.file("team", "daily").await, None);
    assert_eq!(turned.answer, None);
}

/// Case 53: a resume starts nothing for the fire times that passed during the pause.
#[tokio::test(flavor = "local")]
async fn case_53_a_resume_starts_at_the_next_fire_time() {
    let (bench, session) = case_1_released().await;

    bench.pause("team", "daily", true).await;
    session.changed("team", "daily");
    session.turned().await;
    assert_eq!(bench.file("team", "daily").await, None);

    bench.set(ts("2026-12-26T12:00:00.000Z"));
    let written = bench.pause("team", "daily", false).await;
    session.changed("team", "daily");
    let second = session.turned().await;
    assert_eq!(second.calls, []);
    assert_eq!(bench.file("team", "daily").await, Some(i(25, 26)));

    let third = bench.turn_at(&session, t(27)).await;
    let call = third.one();
    assert_eq!(call.due.scheduled_for, t(27));
    assert_eq!(call.due.interval, i(26, 27));
    assert_eq!(bench.paused_state("team", "daily").await, Some(written));
}

/// Case 54: a workflow that is removed loses its entry and its file, and one that returns is
/// a new one.
#[tokio::test(flavor = "local")]
async fn case_54_a_removed_workflow_loses_its_file_and_returns_as_new() {
    let bench = case_1_start().await;
    let written = bench.pause("team", "daily", false).await;
    let session = bench.released().await;

    bench.remove("team", "daily").await;
    session.changed("team", "daily");
    session.turned().await;
    assert_eq!(session.scheduler.scheduled(), 0);
    assert_eq!(bench.file("team", "daily").await, None);
    assert_eq!(bench.paused_state("team", "daily").await, Some(written));

    bench.set(ts("2026-12-26T12:00:00.000Z"));
    bench.accept("team", "daily", D).await;
    session.changed("team", "daily");
    let second = session.turned().await;
    assert_eq!(session.scheduler.scheduled(), 1);
    assert_eq!(bench.file("team", "daily").await, Some(i(25, 26)));
    assert_eq!(second.calls, []);
    assert_eq!(session.rec.count(), 0);
}

/// Case 55: a schedule that is switched off and on again.
#[tokio::test(flavor = "local")]
async fn case_55_a_schedule_switched_off_and_on_owes_nothing() {
    let (bench, session) = case_1_released().await;

    bench.accept("team", "daily", OFF).await;
    session.changed("team", "daily");
    session.turned().await;
    assert_eq!(session.scheduler.scheduled(), 0);
    assert_eq!(bench.file("team", "daily").await, None);

    bench.set(ts("2026-12-26T12:00:00.000Z"));
    bench.accept("team", "daily", D).await;
    session.changed("team", "daily");
    let second = session.turned().await;
    assert_eq!(bench.file("team", "daily").await, Some(i(25, 26)));
    assert_eq!(second.calls, []);
    assert_eq!(session.rec.count(), 0);
}

/// Case 56: a version whose zone is unknown takes the entry and keeps the file.
#[tokio::test(flavor = "local")]
async fn case_56_an_unknown_zone_takes_the_entry_and_keeps_the_file() {
    let (bench, session) = case_1_released().await;

    bench.accept("team", "daily", MARS).await;
    session.changed("team", "daily");
    session.turned().await;
    assert_eq!(session.scheduler.scheduled(), 0);
    assert_eq!(bench.file("team", "daily").await, Some(i(23, 24)));

    let second = bench.turn_at(&session, t(25)).await;
    assert_eq!(second.calls, []);

    bench.accept("team", "daily", D).await;
    session.changed("team", "daily");
    let third = session.turned().await;
    assert_eq!(session.scheduler.scheduled(), 1);
    assert_eq!(bench.file("team", "daily").await, Some(i(24, 25)));
    assert_eq!(third.calls, []);
    assert_eq!(session.rec.count(), 0);
}

/// Case 80: a new version that differs in the zone only is another schedule.
#[tokio::test(flavor = "local")]
async fn case_80_a_change_of_the_zone_alone_is_another_schedule() {
    let (bench, session) = case_1_released().await;

    bench.set(ts("2026-12-25T02:30:00.000Z"));
    bench.accept("team", "daily", WAW).await;
    session.changed("team", "daily");
    let turned = session.turned().await;

    assert_eq!(turned.calls, []);
    assert_eq!(
        bench.file("team", "daily").await,
        Some(span("2026-12-24T02:00:00.000Z", "2026-12-25T02:00:00.000Z"))
    );
    assert_eq!(turned.answer, Some(ts("2026-12-26T02:00:00.000Z")));
}
