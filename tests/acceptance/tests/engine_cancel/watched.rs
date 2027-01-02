//! The cases 26 to 28: attempts that are watched.

use pero_contracts::state::{FailureReason, RunStatus};
use pero_engine::StartedRun;

use crate::adopt_kit::p1;
use crate::kit::{Cancelling, Rig, adopt_of, adopted, asked, cancel_of, start_run, the_attempt};
use crate::support::{CHAIN, ONE, names, rid_ref};

/// The start of the cases 26 and 28: Seeded: CHAIN; run `running`; `a: open(P1)`. `P1` is
/// alive. `adopt` at T0 + 100 s; the engine has looked.
async fn a_watched_attempt_with_a_process() -> (Rig, Cancelling, StartedRun) {
    let rig = Rig::bare();
    rig.seed(CHAIN, RunStatus::Running, &[rig.open_with("a", &p1())])
        .await;
    rig.launcher.alive(&p1());
    let engine = rig.engine();
    let run = rig.driven_at(&engine, 100).await;
    rig.looked().await;
    (rig, engine, run)
}

// ------------------------------------------------------------------ case 26

#[tokio::test(flavor = "local")]
async fn case_26_a_watched_attempt_with_a_process() {
    let (rig, engine, run) = a_watched_attempt_with_a_process().await;

    asked(rig.cancel_at(&engine, 110).await);
    rig.fx.seen("c not_run").await;
    rig.looked_and_settled().await;

    // The adoption wrote nothing, so these are the events after it.
    assert_eq!(
        rig.merged(),
        names(&["run running", "request_stop P1", "b not_run", "c not_run"])
    );
    assert_eq!(rig.stops(), names(&[]));
    assert_eq!(rig.fx.clock.pending_sleeps(), 1);

    rig.stop_result("a", 111);
    rig.waits_pass(1).await;

    rig.ends_cancelled(run, &[110]).await;
    let a = rig.one_written("a failed");
    assert_eq!(the_attempt(&a).reason, Some(FailureReason::Stopped));
    assert_eq!(a.invocation, Some(rig.seeded()));
    assert_eq!(rig.recorded("request_stop P1"), 1);
}

// ------------------------------------------------------------------ case 27

#[tokio::test(flavor = "local")]
async fn case_27_a_watched_attempt_without_a_process() {
    let rig = Rig::bare();
    rig.seed(ONE, RunStatus::Running, &[rig.open("a")]).await;
    let engine = rig.engine();
    let run = adopted(adopt_of(&engine, &rid_ref()).await);
    rig.looked().await;

    asked(cancel_of(&engine, &rid_ref()).await);
    rig.looked_and_settled().await;

    // No `stop` and no `request_stop`; the watch goes on.
    assert_eq!(rig.records(), names(&[]));
    assert_eq!(rig.fx.clock.pending_sleeps(), 1);
    assert_eq!(rig.fx.count("run cancelled"), 0);

    rig.res("a", 1, 120, 0);
    rig.waits_pass(1).await;

    // The clock showed T0 when the request was recorded.
    rig.ends_cancelled(run, &[0]).await;
    assert_eq!(rig.fx.count("a success"), 1);
}

// ------------------------------------------------------------------ case 28

#[tokio::test(flavor = "local")]
async fn case_28_a_stop_request_that_answers_an_error() {
    let (rig, engine, run) = a_watched_attempt_with_a_process().await;
    rig.launcher.fail_request(&p1());

    asked(cancel_of(&engine, &rid_ref()).await);
    // Three waits of the watch pass, with the engine looking after each.
    for _ in 0..3 {
        rig.waits_pass(1).await;
        rig.looked_and_settled().await;
    }

    assert_eq!(rig.recorded("request_stop P1"), 1);
    assert_eq!(rig.fx.count("run cancelled"), 0);

    rig.stop_result("a", 111);
    rig.waits_pass(1).await;

    // The clock showed T0 + 100 s when the request was recorded.
    rig.ends_cancelled(run, &[100]).await;
}

#[tokio::test(flavor = "local")]
async fn case_28_a_stop_fn_that_answers_an_error() {
    let rig = Rig::accepted(ONE).await;
    rig.launcher.fail_stop("a");
    let engine = rig.engine();
    let run = start_run(&engine).await;
    rig.launched("a").await;

    asked(rig.cancel_at(&engine, 10).await);
    rig.record_seen("stop a").await;
    rig.fx.settle().await;
    asked(rig.cancel_at(&engine, 15).await);
    rig.fx.settle().await;

    // `stop a` was recorded once, there is no `request_stop`, nothing was written for `a`,
    // and no `run cancelled` follows.
    assert_eq!(
        rig.merged_after("a running", 2),
        names(&["run running", "stop a"])
    );

    rig.ends("a", 20, 0);
    rig.ends_cancelled(run, &[10]).await;
    assert_eq!(rig.fx.count("a success"), 1);
}
