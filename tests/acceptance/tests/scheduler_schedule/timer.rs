//! Section 10 of the test cases, the part about the one timer: the cases 65 to 67, which
//! drive `Scheduler::run`, and the cases 77 and 78 about turns that do not overlap.

use pero_acceptance::within;
use tokio::task::JoinHandle;

use crate::support::{
    Bench, D, H, Session, case_1_released, i, joined, let_run, noon_24, pending, t, ts,
};

/// Waits until the clock has a pending sleep, lets the tasks run, and answers with the
/// number of the pending sleeps and the earliest deadline.
async fn the_sleep(bench: &Bench) -> (usize, Option<pero_contracts::Timestamp>) {
    pending(&bench.clock, 1).await;
    let_run().await;
    (bench.clock.pending_sleeps(), bench.clock.next_deadline())
}

/// Case 65: a hundred workflows and one sleep.
#[tokio::test(flavor = "local")]
async fn case_65_a_hundred_workflows_hold_one_sleep() {
    let bench = Bench::new(noon_24());
    let mut names = Vec::new();
    for index in 0..100_u32 {
        let name = format!("w{index:03}");
        let lines = format!(
            "schedule: {{cron: \"{} {} * * *\"}}\n",
            index % 60,
            3 + index / 60
        );
        bench.accept("team", &name, &lines).await;
        names.push(format!("team/{name}"));
    }
    let session = bench.load().await;
    let _run = session.spawn_run();

    // (a) The scheduler is held.
    let_run().await;
    assert_eq!(
        bench.clock.pending_sleeps(),
        0,
        "(a) a held scheduler sleeps"
    );
    assert_eq!(session.rec.count(), 0, "(a)");

    // (b) Released: one sleep, for the earliest fire time.
    session.scheduler.release();
    assert_eq!(the_sleep(&bench).await, (1, Some(t(25))), "(b)");
    assert_eq!(session.rec.count(), 0, "(b)");
    assert_eq!(session.scheduler.scheduled(), 100, "(b)");

    // (c) The first fire time.
    bench.set(t(25));
    assert_eq!(
        the_sleep(&bench).await,
        (1, Some(ts("2026-12-25T03:01:00.000Z"))),
        "(c)"
    );
    let of: Vec<String> = session.rec.calls().iter().map(|call| call.of()).collect();
    assert_eq!(of, ["team/w000"], "(c)");

    // (d) Every fire time of the day has passed.
    bench.set(ts("2026-12-25T05:00:00.000Z"));
    assert_eq!(the_sleep(&bench).await, (1, Some(t(26))), "(d)");
    let mut of: Vec<String> = session.rec.calls().iter().map(|call| call.of()).collect();
    of.sort_unstable();
    assert_eq!(of, names, "(d) one call for each workflow");
}

/// Case 66, which case 67 goes on from: a change wakes `run`, which then sleeps until the
/// fire time of the new workflow.
async fn case_66() -> (Bench, Session, JoinHandle<()>) {
    let bench = Bench::new(noon_24());
    let session = bench.released().await;
    let run = session.spawn_run();
    let_run().await;
    assert_eq!(bench.clock.pending_sleeps(), 0, "before the change");

    bench.accept("team", "new", D).await;
    session.changed("team", "new");

    assert_eq!(
        the_sleep(&bench).await,
        (1, Some(t(25))),
        "after the change"
    );
    (bench, session, run)
}

/// Case 66: `changed` wakes `run`.
#[tokio::test(flavor = "local")]
async fn case_66_changed_wakes_run() {
    case_66().await;
}

/// Case 67: the task of `run` is dropped, and the scheduler can be used again.
#[tokio::test(flavor = "local")]
async fn case_67_a_dropped_run_leaves_no_sleep_and_a_usable_scheduler() {
    let (bench, session, run) = case_66().await;

    run.abort();
    match within("the end of the aborted task of run", run).await {
        Err(error) if error.is_cancelled() => {}
        other => panic!("the task of run did not end as an aborted task: {other:?}"),
    }
    assert_eq!(bench.clock.pending_sleeps(), 0, "after the abort");

    let turned = bench.turn_at(&session, t(25)).await;
    assert_eq!(turned.one().due.scheduled_for, t(25));
}

/// Case 77: a turn that finds a turn in flight waits for it and then makes its own.
#[tokio::test(flavor = "local")]
async fn case_77_a_second_turn_waits_for_the_turn_in_flight() {
    let (bench, session) = case_1_released().await;
    session.rec.wait();
    bench.set(t(25));

    let turn_a = session.spawn_turn();
    session.rec.called(1).await;
    let seen = bench.fs.seen();
    bench.pause("team", "daily", true).await;
    session.changed("team", "daily");
    let turn_b = session.spawn_turn();
    let_run().await;

    assert!(!turn_b.is_finished(), "turn B completed while turn A waits");
    assert_eq!(
        bench.fs.since(seen),
        [],
        "the scheduler called the store while the starter waits"
    );
    assert_eq!(bench.file("team", "daily").await, Some(i(23, 24)));

    session.rec.let_go();
    assert_eq!(joined("turn A", turn_a).await, Some(t(26)));
    assert_eq!(joined("turn B", turn_b).await, None);
    assert_eq!(session.scheduler.scheduled(), 0);
    assert_eq!(bench.file("team", "daily").await, None);
}

/// Case 78: a change that is told while a turn is in flight is taken up by the next turn,
/// without a wait in between.
#[tokio::test(flavor = "local")]
async fn case_78_a_change_during_a_turn_is_taken_up_by_the_next() {
    let (bench, session) = case_1_released().await;
    let _run = session.spawn_run();
    pending(&bench.clock, 1).await;
    session.rec.wait();

    bench.set(t(25));
    session.rec.called(1).await;
    bench.accept("team", "hourly", H).await;
    session.changed("team", "hourly");
    session.rec.let_go();
    let (_, deadline) = the_sleep(&bench).await;

    let of: Vec<String> = session.rec.calls().iter().map(|call| call.of()).collect();
    assert_eq!(of, ["team/daily"]);
    assert_eq!(session.scheduler.scheduled(), 2);
    assert_eq!(deadline, Some(ts("2026-12-25T04:00:00.000Z")));
}
