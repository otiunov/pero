//! The cases 29 to 35: a run that is found with the request.

use pero_contracts::api::RunRef;
use pero_contracts::state::{FailureReason, RunState, RunStatus, StepState, StepStatus};
use pero_engine::{AdoptError, Adoption};

use crate::adopt_kit::{exit_attempt, lost_attempt, new_run, p1, remove_file};
use crate::hooks_kit::HOOKS;
use crate::kit::{
    Rig, adopt_of, adopted, assert_cancelled, assert_ended, ended, reqs, requested, the_attempt,
};
use crate::support::{CHAIN, ONE, PAR, at, names, rid_ref, run_state, space};

// ------------------------------------------------------------------ case 29

#[tokio::test(flavor = "local")]
async fn case_29_the_run_of_the_withdrawn_case_7_of_203() {
    let rig = Rig::bare();
    rig.seed_requested(ONE, RunStatus::Running, &[rig.open_with("a", &p1())], &[50])
        .await;
    rig.launcher.alive(&p1());
    let engine = rig.engine();

    let run = rig.driven_at(&engine, 100).await;
    assert_eq!(run.summary().status, RunStatus::Running);
    assert!(run.summary().cancel_requested);

    rig.looked_and_settled().await;
    assert_eq!(rig.records(), names(&["request_stop P1"]));
    // No run state was written by the adoption.
    assert_eq!(rig.fx.run_writes(), Vec::<RunState>::new());

    rig.stop_result("a", 101);
    rig.waits_pass(1).await;

    // No second request.
    rig.ends_cancelled(run, &[50]).await;
    let a = rig.one_written("a failed");
    assert_eq!(the_attempt(&a).reason, Some(FailureReason::Stopped));
}

// ------------------------------------------------------------------ case 30

#[tokio::test(flavor = "local")]
async fn case_30_steps_that_wait_for_a_retry() {
    let rig = Rig::bare();
    let a = StepState {
        retry_at: Some(at(600)),
        ..rig.state(
            "a",
            StepStatus::WaitingForRetry,
            vec![exit_attempt(1, 0, 5, 1)],
        )
    };
    let b = StepState {
        retry_at: Some(at(5)),
        ..rig.state(
            "b",
            StepStatus::WaitingForRetry,
            vec![lost_attempt(1, 0, 3)],
        )
    };
    rig.seed_requested(PAR, RunStatus::Running, &[a.clone(), b.clone()], &[50])
        .await;
    let engine = rig.engine();

    let run = rig.driven_at(&engine, 100).await;
    assert_ended(ended(run).await, RunStatus::Cancelled);

    rig.fx.settle().await;
    assert_eq!(
        rig.fx.names(),
        names(&["a failed", "b failed", "c not_run", "run cancelled"])
    );
    for seeded in [&a, &b] {
        let stored = rig.stored(&seeded.step.to_string()).await;
        assert_eq!(stored.status, StepStatus::Failed);
        assert_eq!(stored.retry_at, None);
        assert_eq!(stored.attempts, seeded.attempts);
    }
    let b = rig.stored("b").await;
    assert_eq!(the_attempt(&b).reason, Some(FailureReason::Lost));
    assert_eq!(rig.fx.launched_steps(), names(&[]));
    assert_eq!(rig.sleeps(), 0);
}

// ------------------------------------------------------------------ case 31

#[tokio::test(flavor = "local")]
async fn case_31_a_run_that_is_queued() {
    let rig = Rig::bare();
    rig.seed_requested(CHAIN, RunStatus::Queued, &[], &[50])
        .await;
    let engine = rig.engine().with_gate(rig.gate_by_hand());

    let run = rig.driven_at(&engine, 100).await;

    rig.ends_cancelled_at(run, 100, &[50]).await;
    rig.fx.settle().await;
    // No `ask run`, no `ask a`, no `run running` and no `drop run`.
    assert_eq!(
        rig.fx.names(),
        names(&["a not_run", "b not_run", "c not_run", "run cancelled"])
    );
}

// ------------------------------------------------------------------ case 32

/// The address of the run `RID` of `other/w`.
pub fn other_ref() -> RunRef {
    RunRef {
        space: space("other"),
        ..rid_ref()
    }
}

/// Seeded: HOOKS in the space `other`, which the configuration of the fixture does not have;
/// the run state `running` with these requests; then these step states.
pub async fn a_run_of_another_space(rig: &Rig, states: &[StepState], requests: &[u64]) {
    let mut new = new_run(HOOKS);
    new.state.space = space("other");
    new.context.space = space("other");
    let running = requested(
        RunState {
            space: space("other"),
            ..run_state(RunStatus::Running, None)
        },
        requests,
    );
    rig.seed_with(&new, states, &[running]).await;
}

#[tokio::test(flavor = "local")]
async fn case_32_a_run_of_a_space_that_is_not_configured() {
    let rig = Rig::bare();
    a_run_of_another_space(&rig, &[rig.success("a", 5)], &[50]).await;
    let engine = rig.engine();

    let run = adopted(adopt_of(&engine, &other_ref()).await);
    assert_ended(ended(run).await, RunStatus::Cancelled);

    rig.fx.settle().await;
    assert_eq!(rig.fx.names(), names(&["run cancelled"]));
    assert_eq!(rig.entries_of(&other_ref()).await, names(&[]));
    assert_eq!(rig.fx.launched_steps(), names(&[]));
}

#[tokio::test(flavor = "local")]
async fn case_32_a_run_of_a_space_that_is_not_configured_without_the_request() {
    let rig = Rig::bare();
    a_run_of_another_space(&rig, &[rig.success("a", 5)], &[]).await;
    let engine = rig.engine();

    let answer = adopt_of(&engine, &other_ref()).await;

    assert!(
        matches!(answer, Err(AdoptError::UnknownSpace { .. })),
        "{answer:?}"
    );
}

// ------------------------------------------------------------------ case 33

#[tokio::test(flavor = "local")]
async fn case_33_a_failed_step_whose_dependents_were_not_marked() {
    let rig = Rig::bare();
    rig.seed_requested(
        crate::kit::FAILB,
        RunStatus::Running,
        &[rig.failed("a", 5), rig.success("c", 5)],
        &[50],
    )
    .await;
    let engine = rig.engine();

    let run = adopted(adopt_of(&engine, &rid_ref()).await);
    assert_ended(ended(run).await, RunStatus::Cancelled);

    rig.fx.settle().await;
    assert_eq!(
        rig.fx.names(),
        names(&["b not_run", "d not_run", "run cancelled"])
    );
    // `b` is `cancelled`, and is not `step_failed`.
    assert_cancelled(&rig.stored("b").await);
    assert_cancelled(&rig.stored("d").await);
}

// ------------------------------------------------------------------ case 34

#[tokio::test(flavor = "local")]
async fn case_34_a_run_whose_step_state_cannot_be_taken_up() {
    let rig = Rig::bare();
    let states = rig.unusable();
    rig.seed_requested(PAR, RunStatus::Running, &states, &[50])
        .await;
    let engine = rig.engine();

    let answer = rig.adopt_at(&engine, 100).await;

    match answer {
        Ok(Adoption::Finished(status)) => assert_eq!(status, RunStatus::Cancelled),
        other => panic!("adopt did not answer Ok(Finished): {other:?}"),
    }
    rig.fx.settle().await;
    assert_eq!(
        rig.records(),
        names(&["request_stop P1", "request_stop P2"])
    );
    assert_eq!(rig.fx.names(), names(&["run cancelled"]));
    let written = rig.last_run_write();
    assert_eq!(written.ended_at, Some(at(100)));
    assert_eq!(written.requests, reqs(&[50]));
    assert_eq!(rig.fx.stored_steps(&rid_ref()).await, states);
    assert_eq!(rig.fx.active().await, Vec::<RunRef>::new());
    assert_eq!(rig.launcher.all_questions(), 0);
}

#[tokio::test(flavor = "local")]
async fn case_34_a_run_whose_step_state_cannot_be_taken_up_without_the_request() {
    let rig = Rig::bare();
    rig.seed(PAR, RunStatus::Running, &rig.unusable()).await;
    let engine = rig.engine();

    let answer = rig.adopt_at(&engine, 100).await;

    assert!(
        matches!(answer, Err(AdoptError::StepState { .. })),
        "{answer:?}"
    );
    assert_eq!(rig.stop_requests(), names(&[]));
    assert_eq!(rig.fx.active().await, vec![rid_ref()]);
}

// ------------------------------------------------------------------ case 35

#[tokio::test(flavor = "local")]
async fn case_35_a_lost_step() {
    let rig = Rig::bare();
    // `P1` is gone.
    let lost = rig.lost_with("a", 5, &p1());
    rig.seed_requested(
        CHAIN,
        RunStatus::Running,
        std::slice::from_ref(&lost),
        &[50],
    )
    .await;
    let engine = rig.engine();

    let run = adopted(adopt_of(&engine, &rid_ref()).await);
    assert_ended(ended(run).await, RunStatus::Cancelled);

    rig.fx.settle().await;
    assert_eq!(rig.records(), names(&["request_stop P1"]));
    // No event `run needs_attention`, and `a` is not written.
    assert_eq!(
        rig.fx.names(),
        names(&["b not_run", "c not_run", "run cancelled"])
    );
    assert_eq!(rig.stored("a").await, lost);
}

#[tokio::test(flavor = "local")]
async fn case_35_a_run_without_its_context() {
    let rig = Rig::bare();
    rig.seed_requested(ONE, RunStatus::Running, &[], &[50])
        .await;
    remove_file(&rig.fx.run_files().context_file);
    let engine = rig.engine();

    let answer = adopt_of(&engine, &rid_ref()).await;

    assert!(
        matches!(answer, Err(AdoptError::NoContext { .. })),
        "{answer:?}"
    );
    assert_eq!(rig.fx.names(), names(&[]));
    assert_eq!(rig.fx.active().await, vec![rid_ref()]);
}
