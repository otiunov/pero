//! Section 4 of the test cases: a fire time. Also case 70 (two schedulers in one process)
//! and case 81 (the start of the range of the timetable).

use std::num::NonZeroU32;

use pero_acceptance::within;
use pero_contracts::workflow::OnOverlap;
use pero_contracts::{Interval, Timestamp};
use pero_scheduler::{DueRun, manual_interval};

use crate::support::{
    Bench, D, G, H, Start, case_1_released, i, noon_24, space, span, t, ts, workflow,
};

/// The moments of a case with the switch of the clocks, and what the turn at each is to do:
/// `None` for no call, or the interval of its one call.
async fn turns_in_warsaw(
    lines: &str,
    name: &str,
    start: &str,
    turns: &[(&str, Option<(&str, &str)>)],
) -> Vec<Option<Start>> {
    let bench = Bench::new(ts(start));
    bench.accept("waw", name, lines).await;
    let session = bench.released().await;
    let mut calls = Vec::new();
    for (now, expected) in turns {
        let turned = bench.turn_at(&session, ts(now)).await;
        match expected {
            None => {
                assert_eq!(turned.calls, [], "no call in the turn at {now}");
                calls.push(None);
            }
            Some((from, to)) => {
                let call = turned.one();
                assert_eq!(
                    call.due.interval,
                    span(from, to),
                    "the interval of the call at {now}"
                );
                calls.push(Some(call.clone()));
            }
        }
    }
    calls
}

/// Case 6: two fire times, one after the other.
#[tokio::test(flavor = "local")]
async fn case_6_a_fire_time_starts_one_run_and_writes_the_file() {
    let (bench, session) = case_1_released().await;

    let first = bench.turn_at(&session, t(25)).await;
    assert_eq!(
        first.calls,
        [Start {
            due: DueRun {
                space: space("team"),
                workflow: workflow("daily"),
                scheduled_for: t(25),
                interval: i(24, 25),
                max_runs: NonZeroU32::MIN,
                on_overlap: OnOverlap::Skip,
            },
            entropy: 7,
        }]
    );
    assert_eq!(bench.file("team", "daily").await, Some(i(24, 25)));
    assert_eq!(first.answer, Some(t(26)));

    let second = bench.turn_at(&session, t(26)).await;
    let call = second.one();
    assert_eq!(call.due.scheduled_for, t(26));
    assert_eq!(call.due.interval, i(25, 26));
    assert_eq!(call.entropy, 8);
    assert_eq!(bench.file("team", "daily").await, Some(i(25, 26)));
    assert_eq!(second.answer, Some(t(27)));
}

/// Case 7: one millisecond before the fire time.
#[tokio::test(flavor = "local")]
async fn case_7_nothing_starts_before_the_fire_time() {
    let (bench, session) = case_1_released().await;

    let turned = bench
        .turn_at(&session, ts("2026-12-25T02:59:59.999Z"))
        .await;

    assert_eq!(turned.calls, []);
    assert_eq!(turned.answer, Some(t(25)));
    assert_eq!(bench.file("team", "daily").await, Some(i(23, 24)));
    assert_eq!(session.entropy.calls(), 0);
}

/// Case 8: a fire time that was handled is not handled again.
#[tokio::test(flavor = "local")]
async fn case_8_a_handled_fire_time_is_not_started_again() {
    let (bench, session) = case_1_released().await;
    let first = bench.turn_at(&session, t(25)).await;
    assert_eq!(first.calls.len(), 1, "the first turn of case 6");

    let again = session.turned().await;
    assert_eq!(again.calls, []);
    assert_eq!(again.answer, Some(t(26)));

    let later = bench
        .turn_at(&session, ts("2026-12-25T20:00:00.000Z"))
        .await;
    assert_eq!(later.calls, []);
    assert_eq!(later.answer, Some(t(26)));
}

/// Case 9: the switch to summer time, with a daily schedule at 03:00 in Warsaw.
#[tokio::test(flavor = "local")]
async fn case_9_the_run_of_the_switch_to_summer_time_covers_23_hours() {
    let calls = turns_in_warsaw(
        D,
        "local",
        "2024-03-29T12:00:00.000Z",
        &[
            (
                "2024-03-30T02:00:00.000Z",
                Some(("2024-03-29T02:00:00.000Z", "2024-03-30T02:00:00.000Z")),
            ),
            ("2024-03-31T00:00:00.000Z", None),
            (
                "2024-03-31T01:00:00.000Z",
                Some(("2024-03-30T02:00:00.000Z", "2024-03-31T01:00:00.000Z")),
            ),
            (
                "2024-04-01T01:00:00.000Z",
                Some(("2024-03-31T01:00:00.000Z", "2024-04-01T01:00:00.000Z")),
            ),
        ],
    )
    .await;

    for call in calls.iter().flatten() {
        assert_eq!(
            call.due.scheduled_for,
            call.due.interval.end(),
            "scheduled_for is the end of the interval"
        );
    }
}

/// Case 10: the switch to winter time, with the same schedule.
#[tokio::test(flavor = "local")]
async fn case_10_the_run_of_the_switch_to_winter_time_covers_25_hours() {
    turns_in_warsaw(
        D,
        "local",
        "2024-10-25T12:00:00.000Z",
        &[
            (
                "2024-10-26T01:00:00.000Z",
                Some(("2024-10-25T01:00:00.000Z", "2024-10-26T01:00:00.000Z")),
            ),
            ("2024-10-27T01:00:00.000Z", None),
            (
                "2024-10-27T02:00:00.000Z",
                Some(("2024-10-26T01:00:00.000Z", "2024-10-27T02:00:00.000Z")),
            ),
            (
                "2024-10-28T02:00:00.000Z",
                Some(("2024-10-27T02:00:00.000Z", "2024-10-28T02:00:00.000Z")),
            ),
        ],
    )
    .await;
}

/// Case 11: a local time that does not exist fires once, at the moment of the switch.
#[tokio::test(flavor = "local")]
async fn case_11_a_local_time_in_the_gap_fires_once() {
    let bench = Bench::new(ts("2024-03-29T12:00:00.000Z"));
    bench.accept("waw", "gap", G).await;
    let session = bench.released().await;

    let first = bench
        .turn_at(&session, ts("2024-03-30T01:30:00.000Z"))
        .await;
    assert_eq!(first.calls.len(), 1, "a call in the first turn");

    let second = bench
        .turn_at(&session, ts("2024-03-31T00:30:00.000Z"))
        .await;
    assert_eq!(second.calls, [], "no call in the second turn");

    let third = bench
        .turn_at(&session, ts("2024-03-31T01:00:00.000Z"))
        .await;
    let call = third.one();
    assert_eq!(call.due.scheduled_for, ts("2024-03-31T01:00:00.000Z"));
    assert_eq!(
        call.due.interval,
        span("2024-03-30T01:30:00.000Z", "2024-03-31T01:00:00.000Z")
    );

    let fourth = bench
        .turn_at(&session, ts("2024-03-31T01:30:00.000Z"))
        .await;
    assert_eq!(fourth.calls, [], "no call in the fourth turn");

    let fifth = bench
        .turn_at(&session, ts("2024-04-01T00:30:00.000Z"))
        .await;
    assert_eq!(
        fifth.one().due.interval,
        span("2024-03-31T01:00:00.000Z", "2024-04-01T00:30:00.000Z")
    );
}

/// Case 12: a local time that comes twice fires once, the first time.
#[tokio::test(flavor = "local")]
async fn case_12_a_local_time_that_comes_twice_fires_once() {
    let bench = Bench::new(ts("2024-10-25T12:00:00.000Z"));
    bench.accept("waw", "gap", G).await;
    let session = bench.released().await;

    let first = bench
        .turn_at(&session, ts("2024-10-26T00:30:00.000Z"))
        .await;
    assert_eq!(first.calls.len(), 1, "a call in the first turn");

    let second = bench
        .turn_at(&session, ts("2024-10-27T00:30:00.000Z"))
        .await;
    assert_eq!(
        second.one().due.interval,
        span("2024-10-26T00:30:00.000Z", "2024-10-27T00:30:00.000Z")
    );

    let third = bench
        .turn_at(&session, ts("2024-10-27T01:30:00.000Z"))
        .await;
    assert_eq!(third.calls, [], "no call in the third turn");

    let fourth = bench
        .turn_at(&session, ts("2024-10-28T01:30:00.000Z"))
        .await;
    assert_eq!(
        fourth.one().due.interval,
        span("2024-10-27T00:30:00.000Z", "2024-10-28T01:30:00.000Z")
    );
}

/// Case 13: three workflows that are due in one turn.
#[tokio::test(flavor = "local")]
async fn case_13_due_runs_start_in_the_order_of_the_names() {
    let bench = Bench::new(ts("2026-12-24T12:30:00.000Z"));
    bench.accept("team", "b", H).await;
    bench.accept("team", "a", H).await;
    bench.accept("waw", "a", H).await;
    let session = bench.released().await;

    let turned = bench
        .turn_at(&session, ts("2026-12-24T13:00:00.000Z"))
        .await;

    let order: Vec<(String, u32)> = turned
        .calls
        .iter()
        .map(|call| (call.of(), call.entropy))
        .collect();
    assert_eq!(
        order,
        [
            ("team/a".to_owned(), 7),
            ("team/b".to_owned(), 8),
            ("waw/a".to_owned(), 9),
        ]
    );
    for call in &turned.calls {
        assert_eq!(
            call.due.interval,
            span("2026-12-24T12:00:00.000Z", "2026-12-24T13:00:00.000Z"),
            "the interval of {}",
            call.of()
        );
    }
    assert_eq!(turned.answer, Some(ts("2026-12-24T14:00:00.000Z")));
}

/// Case 14: the clock has moved past several fire times.
#[tokio::test(flavor = "local")]
async fn case_14_only_the_latest_of_several_fire_times_starts() {
    let (bench, session) = case_1_released().await;

    let turned = bench
        .turn_at(&session, ts("2026-12-30T10:00:00.000Z"))
        .await;

    let call = turned.one();
    assert_eq!(call.due.scheduled_for, t(30));
    assert_eq!(call.due.interval, i(29, 30));
    assert_eq!(bench.file("team", "daily").await, Some(i(29, 30)));
    assert_eq!(turned.answer, Some(t(31)));
}

/// Case 15: the clock steps backwards and comes again to a fire time that was handled.
#[tokio::test(flavor = "local")]
async fn case_15_a_clock_that_steps_back_starts_nothing_twice() {
    let (bench, session) = case_1_released().await;
    let first = bench.turn_at(&session, t(25)).await;
    assert_eq!(first.calls.len(), 1, "the first turn of case 6");

    let back = bench.turn_at(&session, noon_24()).await;
    assert_eq!(back.calls, []);
    assert_eq!(back.answer, Some(t(26)));

    let again = bench.turn_at(&session, t(25)).await;
    assert_eq!(again.calls, []);
    assert_eq!(again.answer, Some(t(26)));

    let next = bench.turn_at(&session, t(26)).await;
    let call = next.one();
    assert_eq!(call.due.scheduled_for, t(26));
    assert_eq!(call.due.interval, i(25, 26));
    assert_eq!(call.entropy, 8);
    assert_eq!(
        session.entropy.calls(),
        2,
        "the source was called twice in all"
    );
}

/// Case 70: two schedulers in one process, each over its own store.
#[tokio::test(flavor = "local")]
async fn case_70_two_schedulers_do_not_affect_each_other() {
    let (first_bench, first) = case_1_released().await;
    let (second_bench, second) = case_1_released().await;

    first_bench.set(t(25));
    let first_turn = first.turned().await;
    let second_turn = second.turned().await;

    assert_eq!(first_turn.calls.len(), 1, "one call in the first REC");
    assert_eq!(first.rec.count(), 1);
    assert_eq!(second_turn.calls, [], "no call in the second REC");
    assert_eq!(second.rec.count(), 0);
    assert_eq!(second_bench.file("team", "daily").await, Some(i(23, 24)));
}

/// `manual_interval` for `team/daily` of a bench, which must answer an interval.
async fn manual_of_daily(bench: &Bench, now: Timestamp) -> Interval {
    let answer = within(
        "the interval of a manual run",
        manual_interval(
            &*bench.fs,
            &bench.spaces,
            &space("team"),
            &workflow("daily"),
            now,
        ),
    )
    .await;
    match answer {
        Ok(interval) => interval,
        Err(error) => panic!("manual_interval at {now} answered with an error: {error:?}"),
    }
}

/// Case 81: at the start of the range of the timetable the first fire time has no interval.
#[tokio::test(flavor = "local")]
async fn case_81_the_first_fire_time_of_the_range_starts_nothing() {
    let bench = Bench::new(ts("1970-01-01T00:00:00.000Z"));
    bench.accept("team", "daily", D).await;

    let session = bench.load().await;
    assert_eq!(session.scheduler.scheduled(), 1);
    assert_eq!(bench.file("team", "daily").await, None);
    // Design review 2, finding 18.
    assert_eq!(
        session.next_fire_of("team", "daily"),
        Some(ts("1970-01-01T03:00:00.000Z"))
    );
    assert_eq!(
        session.scheduler.next_fire(),
        Some(ts("1970-01-01T03:00:00.000Z"))
    );
    session.scheduler.release();

    let first = bench
        .turn_at(&session, ts("1970-01-01T03:00:00.000Z"))
        .await;
    assert_eq!(first.calls, []);
    // Design review 2, finding 18.
    assert_eq!(first.answer, Some(ts("1970-01-02T03:00:00.000Z")));
    assert_eq!(bench.file("team", "daily").await, None);

    let second = bench
        .turn_at(&session, ts("1970-01-02T03:00:00.000Z"))
        .await;
    let day = span("1970-01-01T03:00:00.000Z", "1970-01-02T03:00:00.000Z");
    assert_eq!(second.one().due.interval, day);
    // Design review 2, finding 18.
    assert_eq!(second.answer, Some(ts("1970-01-03T03:00:00.000Z")));
    assert_eq!(bench.file("team", "daily").await, Some(day));

    for now in ["1970-01-01T01:00:00.000Z", "1970-01-01T03:00:00.000Z"] {
        let interval = manual_of_daily(&bench, ts(now)).await;
        assert_eq!(interval, span(now, now), "manual_interval at {now}");
        assert!(interval.is_empty());
    }
}
