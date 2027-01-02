//! The cases 92 to 95: the entries that a take-up finds. Every run is seeded with the run
//! state `running` and the requests `[REQ(50)]` unless the case says otherwise, and `adopt`
//! is called at T0 + 100 s and answers `Ok(Adoption::Driven(run))`.

use std::rc::Rc;

use pero_contracts::state::{FailureReason, RunStatus, StepState};
use pero_engine::StartedRun;

use crate::adopt_kit::{entry_waiting, p1, p2, quartet};
use crate::hooks_kit::{ALL, HOOKS, TWO};
use crate::kit::{
    Cancelling, OK2, Rig, asked, assert_ended, assert_entry_waiting, ended, the_attempt,
};
use crate::support::names;

/// Seeded: `W`; the run state `running` with the requests `[REQ(50)]`; then these states.
/// `adopt` at T0 + 100 s answered `Ok(Adoption::Driven(run))`.
async fn taken_up_with_the_request(
    rig: &Rig,
    body: &str,
    states: &[StepState],
) -> (Cancelling, StartedRun) {
    rig.seed_requested(body, RunStatus::Running, states, &[50])
        .await;
    let engine = rig.engine();
    let run = rig.driven_at(&engine, 100).await;
    (engine, run)
}

// ------------------------------------------------------------------ case 92

/// The step states of case 92, with this state of `always.0`.
fn a_finish_close_with(rig: &Rig, entry: StepState) -> Vec<StepState> {
    vec![rig.success("a", 5), rig.success("on_success.0", 6), entry]
}

#[tokio::test(flavor = "local")]
async fn case_92_an_always_entry_with_an_open_attempt() {
    let rig = Rig::bare();
    let states = a_finish_close_with(&rig, rig.open_with("always.0", &p1()));
    rig.launcher.alive(&p1());
    let (_engine, run) = taken_up_with_the_request(&rig, HOOKS, &states).await;

    rig.looked_and_settled().await;
    // Three waits of the watch pass, with the engine looking after each.
    for _ in 0..3 {
        rig.waits_pass(1).await;
        rig.looked_and_settled().await;
    }

    // No `request_stop` and no `stop` at any time; nothing was written.
    assert_eq!(rig.merged(), names(&[]));

    rig.res("always.0", 1, 120, 0);
    rig.waits_pass(1).await;

    rig.ends_cancelled(run, &[50]).await;
    let entry = rig.one_written("always.0 success");
    assert_eq!(entry.invocation, Some(rig.seeded()));
    assert_eq!(rig.fx.launched_steps(), names(&[]));
    assert_eq!(rig.records(), names(&[]));
    assert_eq!(rig.stored_opt("on_failure.0").await, None);
}

#[tokio::test(flavor = "local")]
async fn case_92_an_always_entry_that_is_lost() {
    let rig = Rig::bare();
    let lost = rig.lost_with("always.0", 7, &p1());
    let states = a_finish_close_with(&rig, lost.clone());
    rig.launcher.alive(&p1());
    let (_engine, run) = taken_up_with_the_request(&rig, HOOKS, &states).await;

    rig.looked_and_settled().await;

    assert_eq!(rig.stop_requests(), names(&[]));
    assert_eq!(rig.launcher.questions(&p1()), 1);
    assert_eq!(rig.fx.clock.pending_sleeps(), 1);
    assert_eq!(rig.fx.count("run cancelled"), 0);

    // `P1` is gone, and a wait of the watch passes.
    rig.launcher.gone(&p1());
    rig.waits_pass(1).await;

    rig.ends_cancelled(run, &[50]).await;
    // `always.0` was not written and not launched, and stays `lost`.
    assert_eq!(rig.writes("always.0"), Vec::<StepState>::new());
    assert_eq!(rig.fx.launched_steps(), names(&[]));
    assert_eq!(rig.stored("always.0").await, lost);
    assert_eq!(rig.stop_requests(), names(&[]));
    assert_eq!(rig.stored_opt("on_failure.0").await, None);
}

#[tokio::test(flavor = "local")]
async fn case_92_an_always_entry_that_an_adoption_found_open_before_the_request() {
    let rig = Rig::bare();
    let states = a_finish_close_with(&rig, rig.open_with("always.0", &p1()));
    rig.seed(HOOKS, RunStatus::Running, &states).await;
    rig.launcher.alive(&p1());
    let engine = rig.engine();
    let run = rig.driven_at(&engine, 100).await;
    rig.looked().await;

    asked(rig.cancel_at(&engine, 110).await);
    rig.fx.settle().await;

    // No `request_stop` and no `stop`.
    assert_eq!(rig.records(), names(&[]));

    rig.res("always.0", 1, 120, 0);
    rig.waits_pass(1).await;

    rig.ends_cancelled(run, &[110]).await;
    assert_eq!(rig.fx.count("always.0 success"), 1);
    assert!(
        !rig.run_statuses_written().contains(&RunStatus::Success),
        "{:?}",
        rig.fx.names()
    );
    assert_eq!(rig.records(), names(&[]));
    assert_eq!(rig.stored_opt("on_failure.0").await, None);
}

// ------------------------------------------------------------------ case 93

#[tokio::test(flavor = "local")]
async fn case_93_an_always_entry_with_its_first_state_and_no_attempt() {
    let rig = Rig::bare();
    let states = [rig.failed("a", 5), entry_waiting("always.0")];
    let (_engine, run) = taken_up_with_the_request(&rig, HOOKS, &states).await;

    rig.launched("always.0").await;

    // The quartet without its first write: no second `always.0 waiting`.
    assert_eq!(
        rig.fx.names(),
        names(&["always.0 running", "start always.0", "always.0 running"])
    );
    let launch = rig.launch("always.0");
    assert_eq!(launch.env, rig.henv("always.0", "cancelled", "a"));
    assert_eq!(launch.attempt, 1);

    rig.ends("always.0", 110, 0);

    rig.ends_cancelled_at(run, 110, &[50]).await;
    assert_eq!(rig.stored_opt("on_failure.0").await, None);
    assert_eq!(rig.stored_opt("on_success.0").await, None);
}

// ------------------------------------------------------------------ case 94

#[tokio::test(flavor = "local")]
async fn case_94_an_always_entry_that_ended_and_one_without_a_state() {
    let rig = Rig::bare();
    let states = [rig.failed("a", 5), rig.success("always.0", 8)];
    let (_engine, run) = taken_up_with_the_request(&rig, TWO, &states).await;

    rig.launched("always.1").await;

    // `always.0` is not written and not launched.
    assert_eq!(rig.fx.names(), quartet("always.1"));
    assert_eq!(
        rig.launch("always.1").env,
        rig.henv("always.1", "cancelled", "a")
    );

    rig.ends("always.1", 110, 0);

    rig.ends_cancelled(run, &[50]).await;
    assert_eq!(rig.writes("always.0"), Vec::<StepState>::new());
    assert_eq!(rig.fx.launched_steps(), names(&["always.1"]));
    assert_eq!(rig.stored_opt("on_failure.0").await, None);
    assert_eq!(rig.stored_opt("on_failure.1").await, None);
}

// ------------------------------------------------------------------ case 95

#[tokio::test(flavor = "local")]
async fn case_95_an_entry_of_on_failure_with_its_first_state() {
    let rig = Rig::bare();
    let states = [rig.failed("a", 5), entry_waiting("on_failure.0")];
    let (_engine, run) = taken_up_with_the_request(&rig, HOOKS, &states).await;

    rig.launched("always.0").await;
    assert_eq!(rig.told("always.0").as_deref(), Some("cancelled"));
    rig.ends("always.0", 110, 0);

    rig.ends_cancelled(run, &[50]).await;
    // `on_failure.0` is not launched and not written.
    assert_eq!(rig.fx.launched_steps(), names(&["always.0"]));
    assert_eq!(rig.writes("on_failure.0"), Vec::<StepState>::new());
    assert_entry_waiting(&rig.stored("on_failure.0").await);
}

#[tokio::test(flavor = "local")]
async fn case_95_an_entry_of_notify_failed_with_its_first_state() {
    let rig = Rig::bare();
    let states = [
        rig.failed("a", 5),
        rig.success("on_failure.0", 6),
        rig.success("always.0", 7),
        entry_waiting("notify_failed.0"),
    ];
    rig.seed_requested(ALL, RunStatus::Running, &states, &[50])
        .await;
    let engine = rig.engine().with_history(Rc::clone(&rig.history));

    let run = rig.driven_at(&engine, 100).await;

    assert_ended(ended(run).await, RunStatus::Cancelled);
    rig.fx.settle().await;
    assert_eq!(rig.fx.names(), names(&["run cancelled"]));
    assert_eq!(rig.history.asked(), 0);
    assert_entry_waiting(&rig.stored("notify_failed.0").await);
}

#[tokio::test(flavor = "local")]
async fn case_95_an_entry_of_on_success_with_an_open_attempt() {
    let rig = Rig::bare();
    let states = [rig.success("a", 5), rig.open_with("on_success.0", &p2())];
    rig.launcher.alive(&p2());
    let (_engine, run) = taken_up_with_the_request(&rig, OK2, &states).await;

    rig.looked_and_settled().await;

    // `request_stop P2` once; nothing was written.
    assert_eq!(rig.merged(), names(&["request_stop P2"]));

    rig.stop_result("on_success.0", 101);
    rig.waits_pass(1).await;
    rig.launched("always.0").await;

    let entry = rig.one_written("on_success.0 failed");
    assert_eq!(the_attempt(&entry).reason, Some(FailureReason::Stopped));
    assert_eq!(rig.stored_opt("on_success.1").await, None);
    assert_eq!(
        rig.launch("always.0").env,
        rig.henv("always.0", "cancelled", "")
    );
    rig.ends("always.0", 110, 0);

    rig.ends_cancelled(run, &[50]).await;
    assert_eq!(rig.recorded("request_stop P2"), 1);
}

#[tokio::test(flavor = "local")]
async fn case_95_an_entry_of_on_failure_that_is_lost() {
    let rig = Rig::bare();
    let lost = rig.lost_with("on_failure.0", 6, &p2());
    let states = [rig.failed("a", 5), lost.clone()];
    rig.launcher.alive(&p2());
    let (_engine, run) = taken_up_with_the_request(&rig, HOOKS, &states).await;

    rig.looked_and_settled().await;

    assert_eq!(rig.records(), names(&["request_stop P2"]));
    assert_eq!(rig.launcher.questions(&p2()), 1);
    // `always.0` is not launched yet.
    assert_eq!(rig.fx.launched_steps(), names(&[]));

    // `P2` is gone, and a wait of the watch passes.
    rig.launcher.gone(&p2());
    rig.waits_pass(1).await;
    rig.launched("always.0").await;

    assert_eq!(rig.told("always.0").as_deref(), Some("cancelled"));
    rig.ends("always.0", 110, 0);

    rig.ends_cancelled(run, &[50]).await;
    // `on_failure.0` stays `lost`.
    assert_eq!(rig.stored("on_failure.0").await, lost);
    assert_eq!(rig.recorded("request_stop P2"), 1);
}
