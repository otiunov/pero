//! The cases 96 to 100: refused writes, and a run that rested.

use pero_contracts::api::RunRef;
use pero_contracts::state::{RunStatus, StepStatus};
use pero_engine::{AdoptError, Adoption, CancelError, RunError};

use crate::adopt_kit::{q, quartet, remove_file};
use crate::hooks_kit::HOOKS;
use crate::kit::{
    Rig, adopt_of, asked, assert_stopped, cancel_of, driven, ended, given_up, reqs, requested,
    start_run,
};
use crate::resting::a_run_that_rests;
use crate::support::{CHAIN, Event, PAR, at, names, rid_ref};

/// The names of the writes that the list of the fixture holds from this place on.
fn writes_from(rig: &Rig, place: usize) -> Vec<String> {
    rig.fx
        .events()
        .iter()
        .skip(place)
        .filter(|event| event.is_write())
        .map(Event::name)
        .collect()
}

/// How many writes of a step state the list of the fixture holds.
fn step_writes(rig: &Rig) -> usize {
    rig.fx
        .events()
        .iter()
        .filter(|event| matches!(event, Event::Step { .. }))
        .count()
}

// ------------------------------------------------------------------ case 96

#[tokio::test(flavor = "local")]
async fn case_96_the_store_refuses_a_mark() {
    let rig = Rig::accepted(CHAIN).await;
    let engine = rig.engine().with_gate(rig.gate_at_once());
    let run = start_run(&engine).await;
    rig.launched("a").await;
    rig.fx.store.fail_write("b not_run");

    asked(rig.cancel_at(&engine, 10).await);
    rig.stopped("a", 20).await;

    let answer = ended(run).await;
    assert!(
        matches!(answer, Err(RunError::WriteStepState { .. })),
        "{answer:?}"
    );
    rig.fx.settle().await;
    // After the refused write of `b` there is no write of `c`.
    assert_eq!(rig.writes("c").len(), 0, "{:?}", rig.fx.names());
    // `a failed` is written all the same.
    assert_stopped(&rig.one_written("a failed"), 20, Some(q()));
    assert_eq!(rig.fx.count("run cancelled"), 0);
    assert_eq!(rig.stored("b").await.status, StepStatus::Waiting);
    assert_eq!(rig.stored("c").await.status, StepStatus::Waiting);
    assert_eq!(rig.fx.active().await, vec![rid_ref()]);
    let place = rig.fx.events().len();

    let again = driven(rig.cancel_at(&engine, 30).await);

    rig.ends_cancelled(again, &[10]).await;
    assert_eq!(
        writes_from(&rig, place),
        names(&["b not_run", "c not_run", "run cancelled"])
    );
}

// ------------------------------------------------------------------ case 97

#[tokio::test(flavor = "local")]
async fn case_97_a_run_that_rested_is_given_up() {
    let rig = Rig::accepted(CHAIN).await;
    let engine = a_run_that_rests(&rig).await;
    rig.launcher.alive(&q());
    remove_file(&rig.workflow_copy());
    let resting = rig.last_run_write();
    let (questions, written) = (rig.launcher.all_questions(), step_writes(&rig));

    let answer = rig.cancel_at(&engine, 10).await;

    // `is_alive` was not asked by the call.
    assert_eq!(rig.launcher.all_questions(), questions);
    let summary = given_up(answer);
    assert_eq!(summary.status, RunStatus::Cancelled);
    assert_eq!(summary.ended_at, Some(at(10)));
    assert!(summary.cancel_requested);
    rig.fx.settle().await;
    assert_eq!(
        rig.merged_after("run needs_attention", 1),
        names(&[
            "run needs_attention",
            "request_stop Q",
            "run cancelled",
            "drop run",
        ])
    );
    // The state of the second `run needs_attention` holds the request.
    let runs = rig.fx.run_writes();
    assert_eq!(
        runs.iter().rev().nth(1),
        Some(&requested(resting, &[10])),
        "{runs:?}"
    );
    assert_eq!(rig.fx.count("ask run"), 1);
    // No step state was written.
    assert_eq!(step_writes(&rig), written);
    assert_eq!(rig.stored("a").await.status, StepStatus::Lost);
    assert_eq!(rig.stored("b").await.status, StepStatus::Waiting);
    assert_eq!(rig.stored("c").await.status, StepStatus::Waiting);
    assert_eq!(rig.fx.active().await, Vec::<RunRef>::new());

    let then = adopt_of(&engine, &rid_ref()).await;
    assert!(matches!(then, Ok(Adoption::NotActive)), "{then:?}");
    match cancel_of(&engine, &rid_ref()).await {
        Err(CancelError::Finished { status, .. }) => assert_eq!(status, RunStatus::Cancelled),
        other => panic!("the second cancel did not answer Err(Finished): {other:?}"),
    }
}

// ------------------------------------------------------------------ case 98

#[tokio::test(flavor = "local")]
async fn case_98_a_refused_request_lets_a_run_that_rested_rest_again() {
    let rig = Rig::accepted(CHAIN).await;
    let engine = a_run_that_rests(&rig).await;
    rig.fx.store.fail_write("run needs_attention");

    let first = rig.cancel_at(&engine, 10).await;

    assert!(matches!(first, Err(CancelError::Write { .. })), "{first:?}");
    rig.fx.settle().await;
    assert_eq!(rig.fx.stored_run(&rid_ref()).await.requests, reqs(&[]));
    assert_eq!(rig.fx.count("drop run"), 0);
    assert_eq!(rig.stop_requests(), names(&[]));
    let held = adopt_of(&engine, &rid_ref()).await;
    assert!(matches!(held, Err(AdoptError::Held { .. })), "{held:?}");

    // `Q` is gone.
    let again = driven(rig.cancel_at(&engine, 20).await);

    rig.ends_cancelled(again, &[20]).await;
    rig.fx.settle().await;
    assert_eq!(rig.fx.count("ask run"), 1);
    assert_eq!(rig.fx.count("drop run"), 1);
}

#[tokio::test(flavor = "local")]
async fn case_98_a_refused_give_up_lets_a_run_that_rested_rest_again() {
    let rig = Rig::accepted(CHAIN).await;
    let engine = a_run_that_rests(&rig).await;
    remove_file(&rig.workflow_copy());
    rig.fx.store.fail_write("run cancelled");

    let first = rig.cancel_at(&engine, 10).await;

    assert!(matches!(first, Err(CancelError::Write { .. })), "{first:?}");
    rig.fx.settle().await;
    assert_eq!(rig.recorded("request_stop Q"), 1);
    let stored = rig.fx.stored_run(&rid_ref()).await;
    assert_eq!(stored.status, RunStatus::NeedsAttention);
    assert_eq!(stored.requests, reqs(&[10]));
    assert_eq!(rig.fx.count("drop run"), 0);
    assert_eq!(rig.fx.active().await, vec![rid_ref()]);
    let held = adopt_of(&engine, &rid_ref()).await;
    assert!(matches!(held, Err(AdoptError::Held { .. })), "{held:?}");

    given_up(rig.cancel_at(&engine, 20).await);

    rig.fx.settle().await;
    assert_eq!(rig.fx.stored_run(&rid_ref()).await.requests, reqs(&[10]));
    assert_eq!(rig.recorded("request_stop Q"), 2);
    // `drop run` follows `run cancelled`, once.
    let events = rig.fx.names();
    assert_eq!(
        events
            .iter()
            .rev()
            .take(2)
            .rev()
            .cloned()
            .collect::<Vec<_>>(),
        names(&["run cancelled", "drop run"]),
        "{events:?}"
    );
    assert_eq!(rig.fx.count("drop run"), 1);
}

// ------------------------------------------------------------------ case 99

#[tokio::test(flavor = "local")]
async fn case_99_adopt_gives_a_run_up_and_the_write_is_refused() {
    let rig = Rig::bare();
    let states = rig.unusable();
    rig.seed_requested(PAR, RunStatus::Running, &states, &[50])
        .await;
    rig.fx.store.fail_write("run cancelled");
    let engine = rig.engine();

    let first = rig.adopt_at(&engine, 100).await;

    assert!(matches!(first, Err(AdoptError::Write { .. })), "{first:?}");
    rig.fx.settle().await;
    assert_eq!(
        rig.records(),
        names(&["request_stop P1", "request_stop P2"])
    );
    let stored = rig.fx.stored_run(&rid_ref()).await;
    assert_eq!(stored.status, RunStatus::Running);
    assert_eq!(stored.requests, reqs(&[50]));
    assert_eq!(step_writes(&rig), 0);
    assert_eq!(rig.fx.active().await, vec![rid_ref()]);

    // The run was not left in the list.
    let second = rig.adopt_at(&engine, 110).await;

    match second {
        Ok(Adoption::Finished(status)) => assert_eq!(status, RunStatus::Cancelled),
        other => panic!("the second adopt did not answer Ok(Finished): {other:?}"),
    }
    // The two stop requests were made once more.
    assert_eq!(
        rig.records(),
        names(&[
            "request_stop P1",
            "request_stop P2",
            "request_stop P1",
            "request_stop P2",
        ])
    );
    assert_eq!(rig.fx.active().await, Vec::<RunRef>::new());
}

// ------------------------------------------------------------------ case 100

#[tokio::test(flavor = "local")]
async fn case_100_the_store_refuses_a_write_in_the_cancel_close() {
    let rig = Rig::accepted(HOOKS).await;
    let engine = rig.engine();
    let run = start_run(&engine).await;
    rig.launched("a").await;
    asked(rig.cancel_at(&engine, 10).await);
    rig.fx.store.fail_write("always.0 waiting");
    rig.stopped("a", 20).await;

    let answer = ended(run).await;
    assert!(
        matches!(answer, Err(RunError::WriteStepState { .. })),
        "{answer:?}"
    );
    rig.fx.settle().await;
    assert_eq!(rig.fx.count("a failed"), 1);
    // After the refused write there is no launch of `always.0` and no `run cancelled`.
    assert_eq!(rig.fx.launched_steps(), names(&["a"]));
    assert_eq!(rig.fx.count("run cancelled"), 0);
    assert_eq!(rig.stored_opt("always.0").await, None);
    assert_eq!(rig.fx.active().await, vec![rid_ref()]);
    let place = rig.fx.names().len();

    let again = driven(rig.cancel_at(&engine, 30).await);
    rig.launched("always.0").await;

    assert_eq!(rig.fx.names().split_off(place), quartet("always.0"));
    assert_eq!(
        rig.launch("always.0").env,
        rig.henv("always.0", "cancelled", "a")
    );
    rig.ends("always.0", 40, 0);

    // `again.end()` answers `Ok(Cancelled)`.
    rig.ends_cancelled_at(again, 40, &[10]).await;
}
