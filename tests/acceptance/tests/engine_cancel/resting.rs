//! The cases 38 to 42: a run that rests in needs attention.

use pero_contracts::state::RunStatus;
use pero_engine::{AdoptError, CancelError};

use crate::adopt_kit::{n_waits, q, remove_file, write_file};
use crate::kit::{
    Cancelling, Rig, Wait, adopt_of, asked, assert_ended, cancel_of, driven, ended, reqs,
    requested, start_run,
};
use crate::support::{CHAIN, RecGate, names, rid_ref};

/// The start of the cases 38 to 42, on a rig with CHAIN accepted: the gate at once; `a` is
/// launched; the wait of `a` ends with the exit status 0 and no result at T0 + 5 s; `end()`
/// answered `Ok(NeedsAttention)`.
pub async fn a_run_that_rests(rig: &Rig) -> Cancelling<RecGate> {
    let engine = rig.engine().with_gate(rig.gate_at_once());
    let run = start_run(&engine).await;
    rig.launched("a").await;
    rig.ends_without("a", 5, Wait::Exit0);
    assert_ended(ended(run).await, RunStatus::NeedsAttention);
    rig.fx.settle().await;
    engine
}

// ------------------------------------------------------------------ case 38

#[tokio::test(flavor = "local")]
async fn case_38_the_run_is_driven_again_and_cancelled() {
    let rig = Rig::accepted(CHAIN).await;
    let engine = a_run_that_rests(&rig).await;
    // `Q` is gone.
    let resting = rig.last_run_write();
    let a = rig.stored("a").await;
    let (events, reads) = (rig.fx.names().len(), rig.fx.store.record_reads());
    let writes_of_a = rig.writes("a").len();

    let answer = rig.cancel_at(&engine, 10).await;

    // What the lists hold when `cancel` answers: nothing is awaited before they are read.
    let added = rig.fx.names().split_off(events);
    let records = rig.records();
    let again = driven(answer);
    assert_eq!(added, names(&["run needs_attention"]));
    assert_eq!(records, names(&[]));
    assert_eq!(rig.fx.store.record_reads(), reads);
    assert_eq!(rig.last_run_write(), requested(resting, &[10]));
    assert_eq!(again.summary().status, RunStatus::NeedsAttention);
    assert!(again.summary().cancel_requested);

    assert_ended(ended(again).await, RunStatus::Cancelled);
    rig.fx.settle().await;
    assert_eq!(
        rig.merged_after("run needs_attention", 1),
        names(&[
            "run needs_attention",
            "request_stop Q",
            "b not_run",
            "c not_run",
            "run cancelled",
            "drop run",
        ])
    );
    // One `ask run` in the whole list, and no `drop run` before the last event.
    assert_eq!(rig.fx.count("ask run"), 1);
    assert_eq!(rig.fx.count("drop run"), 1);
    // `a` is not written and stays `lost`.
    assert_eq!(rig.writes("a").len(), writes_of_a);
    assert_eq!(rig.stored("a").await, a);
}

// ------------------------------------------------------------------ case 39

#[tokio::test(flavor = "local")]
async fn case_39_the_wrapper_of_the_lost_attempt_still_runs() {
    let rig = Rig::accepted(CHAIN).await;
    let engine = a_run_that_rests(&rig).await;
    rig.launcher.alive(&q());

    let again = driven(rig.cancel_at(&engine, 10).await);
    rig.fx.seen("c not_run").await;
    rig.looked_and_settled().await;

    assert_eq!(rig.fx.clock.pending_sleeps(), 1);
    assert_eq!(rig.fx.count("run cancelled"), 0);
    assert_eq!(rig.launcher.questions(&q()), 1);

    // The engine has looked; `Q` is gone; a wait of the watch passes.
    rig.launcher.gone(&q());
    rig.waits_pass(1).await;

    rig.ends_cancelled(again, &[10]).await;
    assert_eq!(rig.recorded("request_stop Q"), 1);
}

// ------------------------------------------------------------------ case 40

#[tokio::test(flavor = "local")]
async fn case_40_the_lost_attempt_has_no_process() {
    let rig = Rig::accepted(CHAIN).await;
    rig.launcher.without_process();
    let engine = a_run_that_rests(&rig).await;

    let again = driven(rig.cancel_at(&engine, 10).await);
    rig.waits_pass(n_waits() - 1).await;
    rig.looked_and_settled().await;

    assert_eq!(rig.stop_requests(), names(&[]));
    assert_eq!(rig.fx.count("run cancelled"), 0);

    rig.waits_pass(1).await;
    rig.ends_cancelled(again, &[10]).await;
}

// ------------------------------------------------------------------ case 41

#[tokio::test(flavor = "local")]
async fn case_41_after_an_error_the_run_rests_again() {
    let rig = Rig::accepted(CHAIN).await;
    let engine = a_run_that_rests(&rig).await;
    let context_file = rig.fx.run_files().context_file;
    let bytes = match std::fs::read(&context_file) {
        Ok(bytes) => bytes,
        Err(error) => panic!("cannot read {context_file}: {error}"),
    };
    remove_file(&context_file);
    let events = rig.fx.names();

    let first = cancel_of(&engine, &rid_ref()).await;

    assert!(
        matches!(first, Err(CancelError::NoContext { .. })),
        "{first:?}"
    );
    rig.fx.settle().await;
    // No event, and so no `drop run`.
    assert_eq!(rig.fx.names(), events);
    let held = adopt_of(&engine, &rid_ref()).await;
    assert!(matches!(held, Err(AdoptError::Held { .. })), "{held:?}");

    // The file is written back, and `Q` is gone.
    write_file(&context_file, &bytes);
    let again = driven(cancel_of(&engine, &rid_ref()).await);

    // The clock showed T0 + 5 s when the request was recorded.
    rig.ends_cancelled(again, &[5]).await;
}

// ------------------------------------------------------------------ case 42

#[tokio::test(flavor = "local")]
async fn case_42_a_second_call_while_the_run_task_of_the_first_one_works() {
    let rig = Rig::accepted(CHAIN).await;
    let engine = a_run_that_rests(&rig).await;
    rig.launcher.alive(&q());

    let again = driven(rig.cancel_at(&engine, 10).await);
    // The turn of the first call is made, so that nothing of it is taken for an event of the
    // second call.
    rig.fx.seen("c not_run").await;
    rig.looked_and_settled().await;
    let (events, records) = (rig.fx.names(), rig.records());

    asked(rig.cancel_at(&engine, 20).await);

    assert_eq!(rig.fx.names(), events);
    rig.fx.settle().await;
    assert_eq!(rig.fx.names(), events);
    assert_eq!(rig.records(), records);
    assert_eq!(rig.fx.stored_run(&rid_ref()).await.requests, reqs(&[10]));
    let held = adopt_of(&engine, &rid_ref()).await;
    assert!(matches!(held, Err(AdoptError::Held { .. })), "{held:?}");

    // `Q` is gone, and a wait of the watch passes.
    rig.launcher.gone(&q());
    rig.waits_pass(1).await;

    rig.ends_cancelled(again, &[10]).await;
}
