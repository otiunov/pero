//! The cases 1 to 10: the call and its answers.

use pero_contracts::api::{RunRef, RunSummary};
use pero_contracts::state::RunStatus;
use pero_engine::{AdoptError, CancelError, Gate, StartedRun};

use crate::adopt_kit::{remove_file, write_file};
use crate::kit::{
    Cancelling, Rig, SEC1, TOKEN_204, adopt_of, asked, assert_ended, cancel_of, ended, reqs,
    requested, start_run,
};
use crate::steps::a_chain_that_is_cancelled;
use crate::support::{CHAIN, ONE, RecGate, at, context, names, rid_ref, run_state};

/// The start of the cases 1 and 2: CHAIN; `a` is launched.
async fn a_chain_that_runs() -> (Rig, Cancelling, StartedRun) {
    let rig = Rig::accepted(CHAIN).await;
    let engine = rig.engine();
    let run = start_run(&engine).await;
    rig.launched("a").await;
    (rig, engine, run)
}

// ------------------------------------------------------------------ case 1

#[tokio::test(flavor = "local")]
async fn case_01_a_run_that_runs() {
    let (rig, engine, _run) = a_chain_that_runs().await;
    let reads = rig.fx.store.record_reads();
    let launched = rig.fx.names().len();

    let answer = rig.cancel_at(&engine, 10).await;

    // What the lists hold when `cancel` answers: nothing is awaited before they are read.
    let added = rig.fx.names().split_off(launched);
    let records = rig.records();
    let summary = asked(answer);
    let state = requested(run_state(RunStatus::Running, None), &[10]);
    assert_eq!(summary, RunSummary::new(&state, &context(CHAIN)));
    assert_eq!(summary.status, RunStatus::Running);
    assert!(summary.cancel_requested);
    assert_eq!(added, names(&["run running"]));
    assert_eq!(rig.last_run_write(), state);
    assert_eq!(records, names(&[]));
    assert_eq!(rig.fx.store.record_reads(), reads);
    assert_eq!(rig.fx.stored_run(&rid_ref()).await, state);
}

// ------------------------------------------------------------------ case 2

#[tokio::test(flavor = "local")]
async fn case_02_a_second_cancel() {
    let (rig, engine, _run) = a_chain_that_runs().await;
    let first = asked(rig.cancel_at(&engine, 10).await);
    // The turn of the first request is made, so that nothing of it is taken for an event of
    // the second call.
    rig.record_seen("stop a").await;
    rig.fx.seen("c not_run").await;
    rig.fx.settle().await;
    let (events, records) = (rig.fx.names(), rig.records());

    let second = asked(rig.cancel_at(&engine, 30).await);

    assert_eq!(rig.fx.names(), events);
    assert_eq!(second, first);
    rig.fx.settle().await;
    assert_eq!(rig.fx.names(), events);
    assert_eq!(rig.records(), records);
    assert_eq!(rig.fx.stored_run(&rid_ref()).await.requests, reqs(&[10]));
}

// ------------------------------------------------------------------ case 3

#[tokio::test(flavor = "local")]
async fn case_03_a_run_that_is_not_known() {
    let rig = Rig::bare();
    let engine = rig.engine();
    let before = rig.fx.data_tree();

    for call in 1..=2 {
        let answer = rig.cancel_at(&engine, 10).await;
        assert!(
            matches!(answer, Err(CancelError::NotFound { .. })),
            "the answer {call} is {answer:?}"
        );
    }

    rig.fx.settle().await;
    assert_eq!(rig.fx.names(), names(&[]));
    assert_eq!(rig.fx.data_tree(), before);
}

// ------------------------------------------------------------------ case 4

/// `cancel` of the run `RID`, which is finished with this status: the answer is
/// `Err(Finished)` with it, no event is added, and the stored state is unchanged.
async fn a_finished_run_is_refused<G: Gate + 'static>(
    rig: &Rig,
    engine: &Cancelling<G>,
    status: RunStatus,
) {
    rig.fx.settle().await;
    let events = rig.fx.names();
    let stored = rig.fx.stored_run(&rid_ref()).await;

    let answer = cancel_of(engine, &rid_ref()).await;

    match answer {
        Err(CancelError::Finished { status: found, .. }) => assert_eq!(found, status),
        other => panic!("cancel did not answer Err(Finished): {other:?}"),
    }
    assert_eq!(rig.fx.names(), events);
    assert_eq!(rig.fx.stored_run(&rid_ref()).await, stored);
}

#[tokio::test(flavor = "local")]
async fn case_04_a_run_that_ended_as_success_is_finished() {
    let rig = Rig::accepted(ONE).await;
    let engine = rig.engine();
    let run = start_run(&engine).await;
    rig.launched("a").await;
    rig.ends("a", 5, 0);
    assert_ended(ended(run).await, RunStatus::Success);

    a_finished_run_is_refused(&rig, &engine, RunStatus::Success).await;
}

#[tokio::test(flavor = "local")]
async fn case_04_a_run_that_ended_as_cancelled_is_finished() {
    let rig = Rig::accepted(CHAIN).await;
    let engine = rig.engine().with_gate(rig.gate_at_once());
    a_chain_that_is_cancelled(&rig, &engine, &engine).await;

    a_finished_run_is_refused(&rig, &engine, RunStatus::Cancelled).await;
}

// ------------------------------------------------------------------ case 5

#[tokio::test(flavor = "local")]
async fn case_05_a_run_that_is_finished_and_still_has_its_marker() {
    let rig = Rig::bare();
    rig.seed(ONE, RunStatus::Running, &[rig.success("a", 5)])
        .await;
    let finished = run_state(RunStatus::Success, Some(at(5)));
    rig.replace_run_json(&finished);
    assert_eq!(rig.fx.active().await, vec![rid_ref()]);
    let engine = rig.engine();

    let answer = cancel_of(&engine, &rid_ref()).await;

    match answer {
        Err(CancelError::Finished { status, .. }) => assert_eq!(status, RunStatus::Success),
        other => panic!("cancel did not answer Err(Finished): {other:?}"),
    }
    assert_eq!(rig.fx.names(), names(&["run success"]));
    assert_eq!(rig.fx.run_writes(), vec![finished]);
    assert_eq!(rig.fx.active().await, Vec::<RunRef>::new());
}

// ------------------------------------------------------------------ case 6

#[tokio::test(flavor = "local")]
async fn case_06_a_marker_that_a_creation_left() {
    let rig = Rig::bare();
    rig.seed(ONE, RunStatus::Queued, &[]).await;
    remove_file(&rig.run_json(&rid_ref()));
    assert_eq!(rig.fx.active().await, vec![rid_ref()]);
    let engine = rig.engine();

    let answer = cancel_of(&engine, &rid_ref()).await;

    assert!(
        matches!(answer, Err(CancelError::NotFound { .. })),
        "{answer:?}"
    );
    assert_eq!(rig.fx.active().await, Vec::<RunRef>::new());
}

// ------------------------------------------------------------------ case 7

#[tokio::test(flavor = "local")]
async fn case_07_a_run_without_its_context_and_then_without_its_run_state() {
    let rig = Rig::bare();
    rig.seed(ONE, RunStatus::Running, &[]).await;
    remove_file(&rig.fx.run_files().context_file);
    let engine = rig.engine();

    let first = cancel_of(&engine, &rid_ref()).await;
    assert!(
        matches!(first, Err(CancelError::NoContext { .. })),
        "{first:?}"
    );
    assert_eq!(rig.fx.active().await, vec![rid_ref()]);

    remove_file(&rig.run_json(&rid_ref()));
    let second = cancel_of(&engine, &rid_ref()).await;
    assert!(
        matches!(second, Err(CancelError::NoRunState { .. })),
        "{second:?}"
    );
    assert_eq!(rig.fx.active().await, vec![rid_ref()]);
    assert_eq!(rig.fx.names(), names(&[]));

    // The engine does not hold the run after the errors.
    let third = adopt_of(&engine, &rid_ref()).await;
    assert!(
        matches!(third, Err(AdoptError::NoRunState { .. })),
        "{third:?}"
    );
}

// ------------------------------------------------------------------ case 8

#[tokio::test(flavor = "local")]
async fn case_08_a_run_state_that_does_not_read() {
    let rig = Rig::bare();
    rig.seed(ONE, RunStatus::Running, &[]).await;
    write_file(&rig.run_json(&rid_ref()), b"");
    let engine = rig.engine();

    let answer = cancel_of(&engine, &rid_ref()).await;

    assert!(
        matches!(answer, Err(CancelError::Read { .. })),
        "{answer:?}"
    );
    assert_eq!(rig.fx.names(), names(&[]));
    assert_eq!(rig.fx.active().await, vec![rid_ref()]);
}

// ------------------------------------------------------------------ case 9

#[tokio::test(flavor = "local")]
async fn case_09_the_store_refuses_the_write_of_the_request() {
    let rig = Rig::accepted(ONE).await;
    let engine = rig.engine();
    let run = start_run(&engine).await;
    rig.launched("a").await;
    rig.fx.store.fail_write("run running");

    let answer = rig.cancel_at(&engine, 10).await;
    assert!(
        matches!(answer, Err(CancelError::Write { .. })),
        "{answer:?}"
    );

    rig.ends("a", 20, 0);
    assert_ended(ended(run).await, RunStatus::Success);
    assert_eq!(rig.recorded("stop a"), 0);
    let stored = rig.fx.stored_run(&rid_ref()).await;
    assert_eq!(stored.status, RunStatus::Success);
    assert_eq!(stored.requests, reqs(&[]));
}

// ------------------------------------------------------------------ case 10

/// The start of the cases 10 and 15: SEC1 with the gate at once and the secret `TOKEN`, or
/// a provider that is told to refuse; the provider of the kit holds its next `fetch`; the
/// run is started and the event `fetch` was seen.
pub async fn a_start_that_waits_for_its_secrets(
    refusing: bool,
) -> (Rig, Cancelling<RecGate>, StartedRun) {
    let rig = Rig::accepted(SEC1).await;
    if refusing {
        rig.fx.provider.refuse();
    } else {
        rig.fx.provider.set(&[("TOKEN", TOKEN_204)]);
    }
    rig.provider.hold_next_fetch();
    let engine = rig.engine().with_gate(rig.gate_at_once());
    let run = start_run(&engine).await;
    rig.fx.seen("fetch").await;
    (rig, engine, run)
}

#[tokio::test(flavor = "local")]
async fn case_10_cancel_answers_while_a_start_sequence_waits() {
    let (rig, engine, _run) = a_start_that_waits_for_its_secrets(false).await;

    // The fetch is still held when the call answers.
    asked(rig.cancel_at(&engine, 10).await);

    assert_eq!(rig.fx.stored_run(&rid_ref()).await.requests, reqs(&[10]));
    rig.fx.settle().await;
    assert_eq!(rig.fx.names_after("fetch"), names(&["run running"]));
    assert_eq!(rig.records(), names(&[]));
}
