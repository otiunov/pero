//! Section 6 of the test cases: the start of the daemon. Also case 79.

use std::rc::Rc;

use pero_scheduler::LoadError;

use crate::support::{
    Bench, D, D15, Entropy, G, Rec, Session, TEAM_OFF_FILE, case_1, i, noon_24, space, span, t, ts,
};

/// Case 28: a scheduler that is held does nothing, and `release` lets it go.
#[tokio::test(flavor = "local")]
async fn case_28_a_held_scheduler_starts_nothing_until_release() {
    let bench = Bench::new(ts("2026-12-25T03:05:00.000Z"));
    bench.accept("team", "daily", D).await;
    bench.put_file("team", "daily", i(23, 24)).await;
    let session = bench.load().await;

    let seen = bench.fs.seen();
    let first = session.turned().await;
    session.changed("team", "daily");
    let second = session.turned().await;
    assert_eq!(first.answer, None);
    assert_eq!(first.calls, []);
    assert_eq!(second.answer, None);
    assert_eq!(second.calls, []);
    assert_eq!(
        bench.fs.since(seen),
        [],
        "the store saw no call from before the first turn to after the second"
    );

    assert!(!session.scheduler.is_released());
    session.scheduler.release();
    assert!(session.scheduler.is_released());
    session.scheduler.release();
    assert!(session.scheduler.is_released());

    let third = session.turned().await;
    assert_eq!(third.one().due.scheduled_for, t(25));
}

/// Case 29: after a long stop only the most recent missed run starts.
#[tokio::test(flavor = "local")]
async fn case_29_only_the_most_recent_missed_run_starts() {
    let bench = Bench::new(ts("2026-12-27T10:00:00.000Z"));
    bench.accept("team", "daily", D).await;
    bench.put_file("team", "daily", i(23, 24)).await;

    let session = bench.released().await;
    let turned = session.turned().await;

    let call = turned.one();
    assert_eq!(call.due.scheduled_for, t(27));
    assert_eq!(call.due.interval, i(26, 27));
    assert_eq!(session.rec.count(), 1);
    assert_eq!(bench.file("team", "daily").await, Some(i(26, 27)));
    assert_eq!(turned.answer, Some(t(28)));
}

/// Case 30: the file that a first `load` wrote is the mark of the next start.
#[tokio::test(flavor = "local")]
async fn case_30_the_file_of_a_first_load_is_the_mark_of_the_next() {
    let (bench, first) = case_1().await;
    assert_eq!(bench.file("team", "daily").await, Some(i(23, 24)));
    drop(first);
    bench.set(ts("2026-12-25T10:00:00.000Z"));

    let session = bench.released().await;
    let turned = session.turned().await;

    let call = turned.one();
    assert_eq!(call.due.scheduled_for, t(25));
    assert_eq!(call.due.interval, i(24, 25));
}

/// Case 31: a file that cannot be read is handled as a missing file.
#[tokio::test(flavor = "local")]
async fn case_31_a_file_that_cannot_be_read_is_replaced() {
    let bench = Bench::new(ts("2026-12-27T10:00:00.000Z"));
    bench.accept("team", "daily", D).await;
    bench.put_file("team", "daily", i(23, 24)).await;
    bench.fs.fail("last_interval");

    let session = bench.released().await;
    let turned = session.turned().await;

    assert_eq!(turned.calls, []);
    assert_eq!(session.rec.count(), 0);
    assert_eq!(bench.file("team", "daily").await, Some(i(26, 27)));
    assert_eq!(session.next_fire_of("team", "daily"), Some(t(28)));
}

/// The start of case 32 and what it expects: a paused workflow with a file.
async fn case_32() -> (Bench, Session) {
    let bench = Bench::new(ts("2026-12-27T10:00:00.000Z"));
    bench.accept("team", "paused", D).await;
    let written = bench.pause("team", "paused", true).await;
    bench.put_file("team", "paused", i(20, 21)).await;

    let session = bench.released().await;
    let turned = session.turned().await;

    assert_eq!(session.scheduler.scheduled(), 0);
    assert_eq!(bench.file("team", "paused").await, None);
    assert_eq!(turned.calls, []);
    assert_eq!(session.rec.count(), 0);
    assert_eq!(bench.paused_state("team", "paused").await, Some(written));
    (bench, session)
}

/// Case 32: a paused workflow has no entry and loses its file.
#[tokio::test(flavor = "local")]
async fn case_32_a_paused_workflow_loses_its_file_at_load() {
    case_32().await;
}

/// Case 33: a resume starts nothing for the time before.
#[tokio::test(flavor = "local")]
async fn case_33_a_resume_after_load_starts_nothing_for_the_past() {
    let (bench, session) = case_32().await;

    bench.pause("team", "paused", false).await;
    session.changed("team", "paused");
    let turned = session.turned().await;

    assert_eq!(turned.calls, []);
    assert_eq!(bench.file("team", "paused").await, Some(i(26, 27)));
    assert_eq!(session.next_fire_of("team", "paused"), Some(t(28)));
}

/// Case 34: the mark is the end of the file also when the schedule has changed since.
#[tokio::test(flavor = "local")]
async fn case_34_the_mark_of_the_file_is_used_with_the_new_schedule() {
    let bench = Bench::new(ts("2026-12-24T18:00:00.000Z"));
    bench.accept("team", "daily", D).await;
    bench.put_file("team", "daily", i(23, 24)).await;
    bench.accept("team", "daily", D15).await;

    let session = bench.released().await;
    let turned = session.turned().await;

    let call = turned.one();
    assert_eq!(call.due.scheduled_for, ts("2026-12-24T15:00:00.000Z"));
    assert_eq!(
        call.due.interval,
        span("2026-12-23T15:00:00.000Z", "2026-12-24T15:00:00.000Z")
    );
}

/// Case 35: a missed fire time inside a gap is a fire time like any other.
#[tokio::test(flavor = "local")]
async fn case_35_a_missed_fire_time_in_a_gap_starts() {
    let bench = Bench::new(ts("2024-03-31T12:00:00.000Z"));
    bench.accept("waw", "gap", G).await;
    bench
        .put_file(
            "waw",
            "gap",
            span("2024-03-29T01:30:00.000Z", "2024-03-30T01:30:00.000Z"),
        )
        .await;

    let session = bench.released().await;
    let turned = session.turned().await;

    let call = turned.one();
    assert_eq!(call.due.scheduled_for, ts("2024-03-31T01:00:00.000Z"));
    assert_eq!(
        call.due.interval,
        span("2024-03-30T01:30:00.000Z", "2024-03-31T01:00:00.000Z")
    );
}

/// Case 36: without the list of the active runs there is no scheduler.
#[tokio::test(flavor = "local")]
async fn case_36_load_fails_when_the_active_runs_cannot_be_listed() {
    let bench = Bench::new(noon_24());
    bench.accept("team", "daily", D).await;
    bench.fs.fail("active_runs");

    let loaded = bench
        .try_load(&bench.spaces, &Rc::new(Rec::default()), &Entropy::default())
        .await;

    match loaded {
        Err(LoadError::ActiveRuns(_)) => {}
        Ok(_) => panic!("Scheduler::load answered Ok although active_runs fails"),
    }
}

/// Case 37: a space whose workflows cannot be listed does not stop the others.
#[tokio::test(flavor = "local")]
async fn case_37_a_space_that_cannot_be_listed_leaves_the_others() {
    let bench = Bench::new(noon_24());
    bench.accept("team", "daily", D).await;
    bench.put_file("team", "daily", i(20, 21)).await;
    bench.accept("waw", "local", D).await;
    bench.fs.fail_for("workflow_names", "team");

    let session = bench.load().await;
    assert_eq!(session.scheduler.scheduled(), 1);
    session.scheduler.release();
    let turned = bench
        .turn_at(&session, ts("2026-12-25T02:00:00.000Z"))
        .await;

    assert_eq!(session.scheduler.scheduled(), 1);
    assert_eq!(bench.file("team", "daily").await, Some(i(20, 21)));
    assert_eq!(turned.one().of(), "waw/local");
    assert_eq!(session.rec.count(), 1);
}

/// Case 38: a file that ends in the future is trusted.
#[tokio::test(flavor = "local")]
async fn case_38_a_file_that_ends_in_the_future_is_the_mark() {
    let bench = Bench::new(noon_24());
    bench.accept("team", "daily", D).await;
    let future = span("2027-01-01T03:00:00.000Z", "2027-01-02T03:00:00.000Z");
    bench.put_file("team", "daily", future).await;

    let session = bench.released().await;
    let turned = bench.turn_at(&session, t(25)).await;

    assert_eq!(turned.calls, []);
    assert_eq!(session.rec.count(), 0);
    assert_eq!(
        session.next_fire_of("team", "daily"),
        Some(ts("2027-01-03T03:00:00.000Z"))
    );
    assert_eq!(bench.file("team", "daily").await, Some(future));
}

/// Case 39: a space whose schedules were off owes nothing when they are switched on.
#[tokio::test(flavor = "local")]
async fn case_39_a_space_switched_on_owes_nothing_for_the_past() {
    let bench = Bench::new(ts("2026-12-27T10:00:00.000Z"));
    bench.accept("team", "daily", D).await;
    bench.put_file("team", "daily", i(23, 24)).await;
    let off = bench.other_spaces("conf-off", "", &[("team", TEAM_OFF_FILE)]);
    match off.get(&space("team")) {
        Some(team) => assert!(!team.schedules_on(), "the first spaces have team off"),
        None => panic!("the first spaces have no space team"),
    }

    let first = bench.load_with(&off).await;
    assert_eq!(bench.file("team", "daily").await, None);

    let second = bench.load().await;
    assert_eq!(bench.file("team", "daily").await, Some(i(26, 27)));
    second.scheduler.release();
    let turned = second.turned().await;

    assert_eq!(turned.calls, []);
    assert_eq!(second.rec.count(), 0);
    assert_eq!(first.rec.count(), 0);
}

/// Case 79: a change that is told to a held scheduler is taken up after `release`.
#[tokio::test(flavor = "local")]
async fn case_79_a_change_told_while_held_is_taken_up_after_release() {
    let bench = Bench::new(noon_24());
    let session = bench.load().await;

    bench.accept("team", "new", D).await;
    session.changed("team", "new");
    let first = session.turned().await;
    assert_eq!(first.answer, None);
    assert_eq!(session.scheduler.scheduled(), 0);

    session.scheduler.release();
    let second = session.turned().await;
    assert_eq!(second.answer, Some(t(25)));
    assert_eq!(session.scheduler.scheduled(), 1);
    assert_eq!(bench.file("team", "new").await, Some(i(23, 24)));
    assert_eq!(session.rec.count(), 0);
}
