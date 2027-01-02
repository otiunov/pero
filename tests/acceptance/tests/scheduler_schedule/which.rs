//! Section 3 of the test cases: which workflows are on the schedule, and the first look.

use pero_config::SYSTEM_SPACE;

use crate::support::{
    Bench, D, NO_SCHEDULE, OFF, WAW, case_1, i, noon_24, span, t, ts, wf, workflow,
    zone_and_default,
};

/// Case 1: one workflow with a daily schedule, no paused state and no file.
#[tokio::test(flavor = "local")]
async fn case_1_load_makes_the_entry_and_writes_the_file() {
    let (bench, session) = case_1().await;

    assert_eq!(session.scheduler.scheduled(), 1);
    assert_eq!(session.next_fire_of("team", "daily"), Some(t(25)));
    assert_eq!(session.scheduler.next_fire(), Some(t(25)));
    assert_eq!(bench.file("team", "daily").await, Some(i(23, 24)));
    assert_eq!(session.rec.count(), 0, "load starts no run");
    assert!(!session.scheduler.is_released());
}

/// Case 2: the six rows of S6.
#[tokio::test(flavor = "local")]
async fn case_2_only_active_schedules_get_an_entry_and_a_file() {
    let bench = Bench::new(noon_24());
    bench.accept("team", "none", NO_SCHEDULE).await;
    bench.accept("team", "off", OFF).await;
    bench.pause("team", "off", false).await;
    bench.accept("team", "paused", D).await;
    bench.pause("team", "paused", true).await;
    bench.accept("quiet", "resumed", D).await;
    bench.pause("quiet", "resumed", false).await;
    bench.accept("team", "plain", D).await;
    bench.accept("quiet", "plain", D).await;
    // The texts are workflows: a name such as `off` or `none` is read as a name.
    for (name, lines) in [("none", NO_SCHEDULE), ("off", OFF)] {
        if let Err(error) = pero_workflow::parse(&wf(name, lines)) {
            panic!("the text of the workflow {name} does not parse: {error:?}");
        }
    }

    let session = bench.load().await;

    assert_eq!(session.scheduler.scheduled(), 2);
    assert_eq!(session.next_fire_of("quiet", "resumed"), Some(t(25)));
    assert_eq!(session.next_fire_of("team", "plain"), Some(t(25)));
    for (space_name, name) in [
        ("team", "none"),
        ("team", "off"),
        ("team", "paused"),
        ("quiet", "plain"),
    ] {
        assert_eq!(
            session.next_fire_of(space_name, name),
            None,
            "{space_name}/{name} is not on the schedule"
        );
        assert_eq!(
            bench.file(space_name, name).await,
            None,
            "{space_name}/{name} has no file"
        );
    }
    assert!(bench.file("quiet", "resumed").await.is_some());
    assert!(bench.file("team", "plain").await.is_some());
}

/// Case 3: the system space is on the schedule also when the setting of the daemon is off.
#[tokio::test(flavor = "local")]
async fn case_3_the_system_space_fires_with_the_daemon_setting_off() {
    let bench = Bench::with_system_space(noon_24());
    let mut names: Vec<&str> = bench
        .spaces
        .all()
        .iter()
        .map(|found| found.name().as_str())
        .collect();
    names.sort_unstable();
    assert_eq!(names, [SYSTEM_SPACE, "team"], "the spaces of the case");
    assert_eq!(
        zone_and_default(&bench.spaces, "team"),
        ("UTC".to_owned(), false),
        "team inherits the setting of the daemon"
    );
    assert!(
        zone_and_default(&bench.spaces, SYSTEM_SPACE).1,
        "the schedules of the system space are on"
    );
    bench
        .accept(SYSTEM_SPACE, "prune", "schedule: {cron: \"30 4 * * *\"}\n")
        .await;
    bench.accept("team", "plain", D).await;

    let session = bench.load().await;
    assert_eq!(session.scheduler.scheduled(), 1);
    session.scheduler.release();
    let turned = bench
        .turn_at(&session, ts("2026-12-25T04:30:00.000Z"))
        .await;

    let call = turned.one();
    assert_eq!(call.due.space.as_str(), SYSTEM_SPACE);
    assert_eq!(call.due.workflow, workflow("prune"));
    assert_eq!(call.due.scheduled_for, ts("2026-12-25T04:30:00.000Z"));
    assert_eq!(
        call.due.interval,
        span("2026-12-24T04:30:00.000Z", "2026-12-25T04:30:00.000Z")
    );
    assert_eq!(session.rec.count(), 1, "no call for team/plain");
}

/// Case 4: the zone of the schedule, or else the zone of the space.
#[tokio::test(flavor = "local")]
async fn case_4_the_zone_is_that_of_the_schedule_or_of_the_space() {
    let bench = Bench::new(ts("2024-03-29T12:00:00.000Z"));
    bench.accept("waw", "local", D).await;
    bench.accept("team", "named", WAW).await;
    bench.accept("team", "utc", D).await;

    let session = bench.load().await;

    assert_eq!(
        session.next_fire_of("waw", "local"),
        Some(ts("2024-03-30T02:00:00.000Z"))
    );
    assert_eq!(
        session.next_fire_of("team", "named"),
        Some(ts("2024-03-30T02:00:00.000Z"))
    );
    assert_eq!(
        session.next_fire_of("team", "utc"),
        Some(ts("2024-03-30T03:00:00.000Z"))
    );
}
