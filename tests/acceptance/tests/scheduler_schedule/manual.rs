//! Section 7 of the test cases: the interval of a manual run.

use std::path::Path;

use pero_acceptance::{tree, within};
use pero_contracts::{Interval, Timestamp};
use pero_scheduler::{ManualIntervalError, manual_interval};

use crate::support::{
    Bench, D, MARS, NO_SCHEDULE, NOT_A_WORKFLOW, OFF, StoreCall, i, space, span, t, ts, workflow,
};

/// The moment of most cases of this section.
fn ten() -> Timestamp {
    ts("2026-12-25T10:00:00.000Z")
}

/// `manual_interval` over FS and the spaces of the bench.
async fn manual(
    bench: &Bench,
    space_name: &str,
    name: &str,
    now: Timestamp,
) -> Result<Interval, ManualIntervalError> {
    within(
        "the interval of a manual run",
        manual_interval(
            &*bench.fs,
            &bench.spaces,
            &space(space_name),
            &workflow(name),
            now,
        ),
    )
    .await
}

/// `manual_interval`, which the case expects to answer an interval.
async fn interval_of(bench: &Bench, space_name: &str, name: &str, now: Timestamp) -> Interval {
    match manual(bench, space_name, name, now).await {
        Ok(interval) => interval,
        Err(error) => {
            panic!("manual_interval for {space_name}/{name} at {now} answered {error:?}")
        }
    }
}

/// Case 40: the interval that ends at the latest fire time at or before the moment.
#[tokio::test(flavor = "local")]
async fn case_40_the_interval_ends_at_the_latest_fire_time() {
    let bench = Bench::new(ten());
    bench.accept("team", "daily", D).await;

    assert_eq!(interval_of(&bench, "team", "daily", ten()).await, i(24, 25));
    assert_eq!(interval_of(&bench, "team", "daily", t(25)).await, i(24, 25));
    assert_eq!(
        interval_of(&bench, "team", "daily", ts("2026-12-25T02:59:59.999Z")).await,
        i(23, 24)
    );
}

/// Case 41: the zone of the space, over the switch to summer time.
#[tokio::test(flavor = "local")]
async fn case_41_the_interval_follows_the_zone_of_the_space() {
    let bench = Bench::new(ts("2024-03-31T12:00:00.000Z"));
    bench.accept("waw", "local", D).await;

    assert_eq!(
        interval_of(&bench, "waw", "local", ts("2024-03-31T12:00:00.000Z")).await,
        span("2024-03-30T02:00:00.000Z", "2024-03-31T01:00:00.000Z")
    );
}

/// Case 42: switched off, paused, and a space whose schedules are off.
#[tokio::test(flavor = "local")]
async fn case_42_off_paused_and_a_quiet_space_change_nothing() {
    let bench = Bench::new(ten());
    bench.accept("team", "off", OFF).await;
    bench.accept("team", "paused", D).await;
    bench.pause("team", "paused", true).await;
    bench.accept("quiet", "plain", D).await;

    for (space_name, name) in [("team", "off"), ("team", "paused"), ("quiet", "plain")] {
        assert_eq!(
            interval_of(&bench, space_name, name, ten()).await,
            i(24, 25),
            "the interval of {space_name}/{name}"
        );
    }
}

/// Case 43: a workflow without a schedule.
#[tokio::test(flavor = "local")]
async fn case_43_no_schedule_gives_the_empty_interval_at_the_moment() {
    let bench = Bench::new(ten());
    bench.accept("team", "none", NO_SCHEDULE).await;

    let interval = interval_of(&bench, "team", "none", ten()).await;

    assert_eq!(
        interval,
        span("2026-12-25T10:00:00.000Z", "2026-12-25T10:00:00.000Z")
    );
    assert!(interval.is_empty());
}

/// The start of case 44.
async fn case_44() -> Bench {
    let bench = Bench::new(ten());
    bench.accept("team", "daily", D).await;
    bench.accept("team", "mars", MARS).await;
    bench.accept_text("team", "broken", NOT_A_WORKFLOW).await;
    assert!(
        pero_workflow::parse(NOT_A_WORKFLOW).is_err(),
        "the text of team/broken is no workflow"
    );
    bench
}

/// Case 44, the space that the daemon does not have.
#[tokio::test(flavor = "local")]
async fn case_44_unknown_space() {
    let bench = case_44().await;

    match manual(&bench, "nowhere", "daily", ten()).await {
        Err(ManualIntervalError::UnknownSpace { space: named }) => {
            assert_eq!(named, space("nowhere"));
        }
        other => panic!("expected UnknownSpace, got {other:?}"),
    }
}

/// Case 44, the workflow that has no accepted version.
#[tokio::test(flavor = "local")]
async fn case_44_no_workflow() {
    let bench = case_44().await;

    match manual(&bench, "team", "absent", ten()).await {
        Err(ManualIntervalError::NoWorkflow {
            space: in_space,
            workflow: named,
        }) => {
            assert_eq!(in_space, space("team"));
            assert_eq!(named, workflow("absent"));
        }
        other => panic!("expected NoWorkflow, got {other:?}"),
    }
}

/// Case 44, the accepted copy that is no workflow.
#[tokio::test(flavor = "local")]
async fn case_44_parse() {
    let bench = case_44().await;

    match manual(&bench, "team", "broken", ten()).await {
        Err(ManualIntervalError::Parse {
            space: in_space,
            workflow: named,
            ..
        }) => {
            assert_eq!(in_space, space("team"));
            assert_eq!(named, workflow("broken"));
        }
        other => panic!("expected Parse, got {other:?}"),
    }
}

/// Case 44, the zone that the system does not know.
#[tokio::test(flavor = "local")]
async fn case_44_schedule() {
    let bench = case_44().await;

    match manual(&bench, "team", "mars", ten()).await {
        Err(ManualIntervalError::Schedule {
            space: in_space,
            workflow: named,
            ..
        }) => {
            assert_eq!(in_space, space("team"));
            assert_eq!(named, workflow("mars"));
        }
        other => panic!("expected Schedule, got {other:?}"),
    }
}

/// Case 44, the accepted copy that cannot be read.
#[tokio::test(flavor = "local")]
async fn case_44_read() {
    let bench = case_44().await;
    bench.fs.fail("accepted_workflow");

    match manual(&bench, "team", "daily", ten()).await {
        Err(ManualIntervalError::Read {
            space: in_space,
            workflow: named,
            ..
        }) => {
            assert_eq!(in_space, space("team"));
            assert_eq!(named, workflow("daily"));
        }
        other => panic!("expected Read, got {other:?}"),
    }
}

/// Case 45: one read of the accepted copy, and nothing else.
#[tokio::test(flavor = "local")]
async fn case_45_one_read_and_no_write() {
    let bench = Bench::new(ten());
    bench.accept("team", "daily", D).await;
    bench.pause("team", "daily", true).await;
    bench.put_file("team", "daily", i(20, 21)).await;
    let data_root = bench.data_root();
    let before = tree(Path::new(&data_root));

    let interval = interval_of(&bench, "team", "daily", ten()).await;

    assert_eq!(interval, i(24, 25));
    assert_eq!(
        bench.fs.since(0),
        [StoreCall {
            name: "accepted_workflow",
            target: "team/daily".to_owned(),
        }]
    );
    assert_eq!(tree(Path::new(&data_root)), before);
}
