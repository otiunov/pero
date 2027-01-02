//! The cases 43 to 49: a run that nothing drives.

use pero_contracts::api::RunRef;
use pero_contracts::state::{FailureReason, RunStatus, StepState};
use pero_engine::{Adoption, CancelError, RunError, StartedRun};

use crate::adopt_kit::{p1, p2, remove_file, write_file};
use crate::found::{a_run_of_another_space, other_ref};
use crate::hooks_kit::HOOKS;
use crate::kit::{
    Cancelling, Rig, adopt_of, asked, assert_cancelled, assert_ended, cancel_of, driven, ended,
    given_up, reqs, requested, start_run, the_attempt,
};
use crate::support::{ONE, PAR, RecGate, at, names, rid_ref, run_state};

/// The start of the cases 43 and 44: PAR with the gate at once; the store is told to fail
/// the write `c running`, so the start of `c` breaks the run; `a` and `b` are launched, and
/// the refused write was made.
async fn a_run_that_the_start_of_c_broke() -> (Rig, Cancelling<RecGate>, StartedRun) {
    let rig = Rig::accepted(PAR).await;
    rig.fx.store.fail_write("c running");
    let engine = rig.engine().with_gate(rig.gate_at_once());
    let run = start_run(&engine).await;
    rig.launched("a").await;
    rig.launched("b").await;
    rig.fx.seen("c running").await;
    (rig, engine, run)
}

// ------------------------------------------------------------------ case 43

#[tokio::test(flavor = "local")]
async fn case_43_a_run_that_was_broken_and_whose_run_task_has_ended() {
    let (rig, engine, run) = a_run_that_the_start_of_c_broke().await;
    rig.ends("a", 5, 0);
    rig.ends("b", 6, 0);
    let answer = ended(run).await;
    assert!(
        matches!(answer, Err(RunError::WriteStepState { .. })),
        "{answer:?}"
    );
    rig.fx.settle().await;
    assert_eq!(rig.fx.active().await, vec![rid_ref()]);
    assert_eq!(rig.fx.count("ask run"), 1);

    let again = driven(rig.cancel_at(&engine, 30).await);

    assert_eq!(again.summary().status, RunStatus::Running);
    assert_ended(ended(again).await, RunStatus::Cancelled);
    rig.fx.settle().await;
    // A second `ask run` follows the call: `run_again` of the recording gate.
    assert_eq!(rig.fx.count("ask run"), 2);
    assert_cancelled(&rig.stored("c").await);
}

// ------------------------------------------------------------------ case 44

#[tokio::test(flavor = "local")]
async fn case_44_a_run_that_is_broken_and_still_has_a_run_task() {
    let (rig, engine, run) = a_run_that_the_start_of_c_broke().await;
    let writes_of_c = rig.writes("c").len();

    asked(rig.cancel_at(&engine, 10).await);
    rig.stopped("a", 20).await;
    rig.stopped("b", 20).await;

    let answer = ended(run).await;
    assert!(
        matches!(answer, Err(RunError::WriteStepState { .. })),
        "{answer:?}"
    );
    rig.fx.settle().await;
    assert_eq!(rig.stops(), names(&["stop a", "stop b"]));
    // No mark: no write of `c` follows the one that the store refused.
    assert_eq!(rig.writes("c").len(), writes_of_c, "{:?}", rig.fx.names());
    for step in ["a", "b"] {
        let failed = rig.one_written(&format!("{step} failed"));
        assert_eq!(the_attempt(&failed).reason, Some(FailureReason::Stopped));
    }
    assert_eq!(rig.fx.count("run cancelled"), 0);
    assert_eq!(rig.fx.active().await, vec![rid_ref()]);

    let again = driven(rig.cancel_at(&engine, 30).await);

    rig.ends_cancelled(again, &[10]).await;
    assert_cancelled(&rig.stored("c").await);
}

// ------------------------------------------------------------------ case 45

#[tokio::test(flavor = "local")]
async fn case_45_the_store_refuses_the_last_write() {
    let rig = Rig::accepted(ONE).await;
    let engine = rig.engine();
    let run = start_run(&engine).await;
    rig.launched("a").await;
    asked(rig.cancel_at(&engine, 10).await);
    rig.fx.store.fail_write("run cancelled");
    rig.stopped("a", 20).await;

    let answer = ended(run).await;
    assert!(
        matches!(answer, Err(RunError::WriteRunState { .. })),
        "{answer:?}"
    );
    let stored = rig.fx.stored_run(&rid_ref()).await;
    assert_eq!(stored.status, RunStatus::Running);
    assert_eq!(stored.requests, reqs(&[10]));
    assert_eq!(rig.fx.active().await, vec![rid_ref()]);

    // `Ok(Driven)`, and not `Err(Finished)`.
    let again = driven(rig.cancel_at(&engine, 30).await);
    assert_ended(ended(again).await, RunStatus::Cancelled);
}

// ------------------------------------------------------------------ case 46

#[tokio::test(flavor = "local")]
async fn case_46_a_run_that_is_given_up() {
    let rig = Rig::bare();
    let states = rig.unusable();
    rig.seed(PAR, RunStatus::Running, &states).await;
    let engine = rig.engine().with_gate(rig.gate_by_hand());
    let reads = rig.fx.store.record_reads();

    let summary = given_up(rig.cancel_at(&engine, 100).await);

    assert_eq!(summary.status, RunStatus::Cancelled);
    assert_eq!(summary.ended_at, Some(at(100)));
    assert!(summary.cancel_requested);
    rig.fx.settle().await;
    // So there is no `ask run`.
    assert_eq!(
        rig.merged(),
        names(&[
            "run running",
            "request_stop P1",
            "request_stop P2",
            "run cancelled",
        ])
    );
    let requesting = requested(run_state(RunStatus::Running, None), &[100]);
    assert_eq!(rig.fx.run_writes().first(), Some(&requesting));
    assert_eq!(rig.fx.stored_steps(&rid_ref()).await, states);
    assert_eq!(rig.fx.active().await, Vec::<RunRef>::new());
    assert_eq!(rig.launcher.all_questions(), 0);
    assert_eq!(rig.fx.store.record_reads(), reads);
    let then = adopt_of(&engine, &rid_ref()).await;
    assert!(matches!(then, Ok(Adoption::NotActive)), "{then:?}");
}

// ------------------------------------------------------------------ case 47

/// `cancel` of the seeded run `RID`, which the case expects to be given up: the answer is
/// `Ok(GivenUp)`, the kit recorded these stop requests, and `run cancelled` was written.
async fn a_seeded_run_is_given_up(rig: &Rig, stop_requests: &[&str]) {
    let engine = rig.engine();

    given_up(cancel_of(&engine, &rid_ref()).await);

    rig.fx.settle().await;
    assert_eq!(rig.records(), names(stop_requests));
    assert_eq!(rig.fx.count("run cancelled"), 1, "{:?}", rig.fx.names());
}

/// The step states of case 47 (a): those of case 46 with every state valid.
fn states_that_can_be_taken_up(rig: &Rig) -> Vec<StepState> {
    vec![rig.open_with("a", &p1()), rig.lost_with("c", 5, &p2())]
}

/// The step states of the forms of case 47 that design review 2 added (N3, for GU2): HOOKS
/// with `a: success(5)`, `on_success.0: success(6)` and `always.0: open(P1)`.
fn states_with_an_open_always_entry(rig: &Rig) -> Vec<StepState> {
    vec![
        rig.success("a", 5),
        rig.success("on_success.0", 6),
        rig.open_with("always.0", &p1()),
    ]
}

#[tokio::test(flavor = "local")]
async fn case_47_given_up_for_its_workflow_copy() {
    let rig = Rig::bare();
    let states = states_that_can_be_taken_up(&rig);
    rig.seed(PAR, RunStatus::Running, &states).await;
    remove_file(&rig.workflow_copy());

    a_seeded_run_is_given_up(&rig, &["request_stop P1", "request_stop P2"]).await;
}

#[tokio::test(flavor = "local")]
async fn case_47_a_stop_request_that_answers_an_error_does_not_end_the_others() {
    let rig = Rig::bare();
    let states = states_that_can_be_taken_up(&rig);
    rig.seed(PAR, RunStatus::Running, &states).await;
    remove_file(&rig.workflow_copy());
    rig.launcher.fail_request(&p1());

    a_seeded_run_is_given_up(&rig, &["request_stop P1", "request_stop P2"]).await;
}

#[tokio::test(flavor = "local")]
async fn case_47_given_up_for_states_that_do_not_read() {
    let rig = Rig::bare();
    rig.seed(ONE, RunStatus::Running, &[rig.open_with("a", &p1())])
        .await;
    write_file(&rig.state_file("a"), b"");

    a_seeded_run_is_given_up(&rig, &[]).await;
}

#[tokio::test(flavor = "local")]
async fn case_47_given_up_with_an_open_always_entry() {
    let rig = Rig::bare();
    let states = states_with_an_open_always_entry(&rig);
    rig.seed(HOOKS, RunStatus::Running, &states).await;
    remove_file(&rig.workflow_copy());

    // The state of the entry of `always` is passed over.
    a_seeded_run_is_given_up(&rig, &[]).await;
}

#[tokio::test(flavor = "local")]
async fn case_47_adopt_gives_up_a_run_with_an_open_always_entry() {
    let rig = Rig::bare();
    let states = states_with_an_open_always_entry(&rig);
    rig.seed_requested(HOOKS, RunStatus::Running, &states, &[50])
        .await;
    remove_file(&rig.workflow_copy());
    let engine = rig.engine();

    let answer = adopt_of(&engine, &rid_ref()).await;

    match answer {
        Ok(Adoption::Finished(status)) => assert_eq!(status, RunStatus::Cancelled),
        other => panic!("adopt did not answer Ok(Finished): {other:?}"),
    }
    rig.fx.settle().await;
    assert_eq!(rig.stop_requests(), names(&[]));
}

// ------------------------------------------------------------------ case 48

#[tokio::test(flavor = "local")]
async fn case_48_the_store_refuses_the_write_of_a_run_that_is_given_up() {
    let rig = Rig::bare();
    rig.seed(PAR, RunStatus::Running, &rig.unusable()).await;
    rig.fx.store.fail_write("run cancelled");
    let engine = rig.engine();

    let first = rig.cancel_at(&engine, 100).await;

    assert!(matches!(first, Err(CancelError::Write { .. })), "{first:?}");
    let stored = rig.fx.stored_run(&rid_ref()).await;
    assert_eq!(stored.status, RunStatus::Running);
    assert_eq!(stored.requests, reqs(&[100]));
    assert_eq!(rig.fx.active().await, vec![rid_ref()]);

    given_up(rig.cancel_at(&engine, 110).await);

    assert_eq!(rig.fx.stored_run(&rid_ref()).await.requests, reqs(&[100]));
}

// ------------------------------------------------------------------ case 49

#[tokio::test(flavor = "local")]
async fn case_49_a_run_of_a_space_that_is_not_configured_without_the_request() {
    let rig = Rig::bare();
    a_run_of_another_space(&rig, &[], &[]).await;
    let engine = rig.engine();
    rig.fx.clock.set(at(100));

    let again = driven(cancel_of(&engine, &other_ref()).await);

    assert_ended(ended(again).await, RunStatus::Cancelled);
    rig.fx.settle().await;
    assert_eq!(
        rig.fx.names(),
        names(&["run running", "a not_run", "run cancelled"])
    );
    // The state of `run running` holds the request.
    let Some(first) = rig.fx.run_writes().into_iter().next() else {
        panic!("no write of the run state in {:?}", rig.fx.names());
    };
    assert_eq!(first.requests, reqs(&[100]));
    assert_eq!(rig.entries_of(&other_ref()).await, names(&[]));
    assert_eq!(rig.fx.launched_steps(), names(&[]));
}
