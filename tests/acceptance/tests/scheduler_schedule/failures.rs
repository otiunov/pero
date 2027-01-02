//! Section 9 of the test cases: failures.

use crate::support::{
    Bench, D, H, MARS, NOT_A_WORKFLOW, Session, case_1_released, i, noon_24, span, t, ts,
};

/// The first turn of case 57: the start of `team/daily` fails at `T(25)`.
async fn case_57_first_turn() -> (Bench, Session) {
    let (bench, session) = case_1_released().await;
    session.rec.fail("team", "daily");

    let first = bench.turn_at(&session, t(25)).await;

    assert_eq!(first.calls.len(), 1, "one call in the first turn");
    assert_eq!(bench.file("team", "daily").await, Some(i(23, 24)));
    assert_eq!(first.answer, Some(t(26)));
    (bench, session)
}

/// Case 57: a failed start is not tried again in the same process.
#[tokio::test(flavor = "local")]
async fn case_57_a_failed_start_is_not_tried_again() {
    let (bench, session) = case_57_first_turn().await;

    let second = session.turned().await;
    assert_eq!(second.calls, []);

    session.rec.well("team", "daily");
    let third = bench.turn_at(&session, t(26)).await;
    assert_eq!(third.one().due.scheduled_for, t(26));
    assert_eq!(bench.file("team", "daily").await, Some(i(25, 26)));
}

/// Case 58: after a restart the fire time whose start failed is started once.
#[tokio::test(flavor = "local")]
async fn case_58_a_failed_start_is_tried_once_after_a_restart() {
    let (bench, first) = case_57_first_turn().await;
    drop(first);
    bench.set(ts("2026-12-25T09:00:00.000Z"));

    let session = bench.released().await;
    let turned = session.turned().await;

    let call = turned.one();
    assert_eq!(call.due.scheduled_for, t(25));
    assert_eq!(call.due.interval, i(24, 25));
}

/// Case 59: a skipped fire time is settled like a started one.
#[tokio::test(flavor = "local")]
async fn case_59_a_skipped_fire_time_is_settled() {
    let (bench, first) = case_1_released().await;
    first.rec.skip("team", "daily");

    let turned = bench.turn_at(&first, t(25)).await;
    assert_eq!(turned.calls.len(), 1, "one call in the first turn");
    assert_eq!(bench.file("team", "daily").await, Some(i(24, 25)));
    drop(first);

    bench.set(ts("2026-12-25T09:00:00.000Z"));
    let second = bench.released().await;
    let turned = second.turned().await;
    assert_eq!(turned.calls, []);
    assert_eq!(second.rec.count(), 0);
}

/// Case 60: a failed start and a copy that cannot be read leave the other workflows alone.
#[tokio::test(flavor = "local")]
async fn case_60_a_failure_for_one_workflow_leaves_the_others() {
    let bench = Bench::new(ts("2026-12-24T12:30:00.000Z"));
    for name in ["a", "b", "c", "d"] {
        bench.accept("team", name, H).await;
    }
    let session = bench.released().await;
    session.rec.fail("team", "a");
    bench.fs.fail_for("accepted_workflow", "team/c");

    session.changed("team", "c");
    session.changed("team", "d");
    let turned = bench
        .turn_at(&session, ts("2026-12-24T13:00:00.000Z"))
        .await;

    let of: Vec<String> = turned.calls.iter().map(|call| call.of()).collect();
    assert_eq!(of, ["team/a", "team/b", "team/d"]);
    let before = noon_24();
    let after = ts("2026-12-24T13:00:00.000Z");
    for (name, end) in [("a", before), ("b", after), ("c", before), ("d", after)] {
        match bench.file("team", name).await {
            Some(interval) => assert_eq!(interval.end(), end, "the file of team/{name}"),
            None => panic!("team/{name} has no file"),
        }
    }
    assert_eq!(session.scheduler.scheduled(), 3);
}

/// Case 61: workflows that cannot be scheduled have no entry, and the others are loaded.
#[tokio::test(flavor = "local")]
async fn case_61_workflows_that_cannot_be_scheduled_have_no_entry() {
    let bench = Bench::new(noon_24());
    bench.accept("team", "mars", MARS).await;
    bench.put_file("team", "mars", i(20, 21)).await;
    bench
        .accept("team", "never", "schedule: {cron: \"0 0 30 2 *\"}\n")
        .await;
    bench.accept_text("team", "broken", NOT_A_WORKFLOW).await;
    bench.accept("team", "daily", D).await;

    let session = bench.load().await;
    assert_eq!(session.scheduler.scheduled(), 1);
    session.scheduler.release();
    let turned = bench.turn_at(&session, t(25)).await;

    assert_eq!(session.scheduler.scheduled(), 1);
    assert_eq!(turned.one().of(), "team/daily");
    assert_eq!(session.rec.count(), 1);
    assert_eq!(bench.file("team", "mars").await, Some(i(20, 21)));
    assert_eq!(bench.file("team", "never").await, None);
    assert_eq!(bench.file("team", "broken").await, None);
}

/// Case 62: the last fire time of the range of the timetable.
#[tokio::test(flavor = "local")]
async fn case_62_an_entry_without_a_next_fire_time_asks_for_nothing() {
    let bench = Bench::new(ts("3999-06-01T00:00:00.000Z"));
    bench
        .accept("team", "last", "schedule: {cron: \"0 0 1 1 *\"}\n")
        .await;
    let session = bench.released().await;
    assert_eq!(
        session.next_fire_of("team", "last"),
        Some(ts("4000-01-01T00:00:00.000Z"))
    );

    let turned = bench
        .turn_at(&session, ts("4000-01-01T00:00:00.000Z"))
        .await;

    assert_eq!(
        turned.one().due.interval,
        span("3999-01-01T00:00:00.000Z", "4000-01-01T00:00:00.000Z")
    );
    assert_eq!(turned.answer, None);
    assert_eq!(session.next_fire_of("team", "last"), None);
    assert_eq!(session.scheduler.scheduled(), 1);
}
