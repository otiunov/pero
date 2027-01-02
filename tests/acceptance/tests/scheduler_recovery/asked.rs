//! Section 7 of the test cases, what 204 and 208 ask of the recovery: the cases 37 to 44.
//!
//! R is the run `RID` of the fixture, and R′ is its address with the space `other`, which is
//! not configured. A cancel request is `REQ(50)` of the cancel kit: by `alice`, at T0 + 50 s.

use pero_acceptance::within;
use pero_contracts::state::{
    RunRequest, RunRequestKind, RunState, RunStatus, StepState, StepStatus,
};

use crate::adopt_kit::{HOOKS, lost_attempt, new_run, p1};
use crate::cancel_kit::{FAILB, Rig};
use crate::own::{launched, launches, run_written, status_of};
use crate::stage::{self, entries, other_ref, report, seed_other};
use crate::support::{ONE, alice, at, names, rid_ref, run_state};

/// The step state of the cases 38 and 39: `a` as `waiting_for_retry`, with `retry_at` at
/// T0 + 5 s and one lost attempt.
fn a_waits_for_its_retry(rig: &Rig) -> StepState {
    StepState {
        retry_at: Some(at(5)),
        ..rig.state(
            "a",
            StepStatus::WaitingForRetry,
            vec![lost_attempt(1, 0, 5)],
        )
    }
}

/// Case 37: a run that was found in needs attention rests behind the open gate, and a resume
/// starts its step again.
#[tokio::test(flavor = "local")]
async fn case_37_a_run_found_in_needs_attention_is_resumed() {
    let r = rid_ref();
    let rig = Rig::accepted(ONE).await;
    rig.seed(ONE, RunStatus::NeedsAttention, &[rig.lost("a", 5)])
        .await;
    rig.launcher.gone(&p1());
    rig.fx.clock.set(at(100));
    let stage = stage::on_rig(&rig, 8).await;

    stage.recover().await;
    rig.fx.settle().await;
    assert!(stage.is_open(), "is_open() after the settling");

    let resume = stage.starter.engine().resume(&r, alice());
    let resumed = match within("the answer of resume", resume).await {
        Ok(resumed) => resumed,
        Err(error) => panic!("the resume answered with an error: {error:?}"),
    };

    rig.launched("a").await;
    assert_eq!(status_of(&rig.fx, &r).await, RunStatus::Running);
    assert_eq!(rig.stored("a").await.status, StepStatus::Running);
    drop(resumed);
}

/// Case 38: a run that was found in needs attention with a step that waits for its retry
/// keeps both, also when the retry is long due.
#[tokio::test(flavor = "local")]
async fn case_38_a_retry_that_is_due_is_not_taken_in_needs_attention() {
    let r = rid_ref();
    let rig = Rig::accepted(ONE).await;
    rig.seed(
        ONE,
        RunStatus::NeedsAttention,
        &[a_waits_for_its_retry(&rig)],
    )
    .await;
    rig.fx.clock.set(at(100));
    let stage = stage::on_rig(&rig, 8).await;

    stage.recover().await;
    rig.fx.settle().await;

    assert!(stage.is_open(), "is_open() after the settling");
    assert_eq!(status_of(&rig.fx, &r).await, RunStatus::NeedsAttention);
    assert_eq!(
        rig.stored("a").await.status,
        StepStatus::WaitingForRetry,
        "the step a"
    );
    assert_eq!(launches(&rig.fx), launched(&[]), "nothing is launched");
}

/// Case 39: a run that was found running with a resume request takes the retry that is due.
#[tokio::test(flavor = "local")]
async fn case_39_a_run_found_with_a_resume_request_takes_its_retry() {
    let r = rid_ref();
    let rig = Rig::accepted(ONE).await;
    let running = RunState {
        requests: vec![RunRequest {
            kind: RunRequestKind::Resume,
            by: alice(),
            at: at(50),
        }],
        ..run_state(RunStatus::Running, None)
    };
    rig.seed_with(&new_run(ONE), &[a_waits_for_its_retry(&rig)], &[running])
        .await;
    rig.fx.clock.set(at(100));
    let stage = stage::on_rig(&rig, 8).await;

    stage.recover().await;
    rig.launched("a").await;

    assert_eq!(launches(&rig.fx), launched(&[(&r, "a")]));
    assert_eq!(status_of(&rig.fx, &r).await, RunStatus::Running);
}

/// Case 40: a run that was found running with a cancel request and an attempt that is alive:
/// the process is asked to stop, and the run ends as cancelled.
#[tokio::test(flavor = "local")]
async fn case_40_a_cancel_request_stops_the_attempt_that_was_found_alive() {
    let r = rid_ref();
    let rig = Rig::accepted(ONE).await;
    rig.launcher.alive(&p1());
    rig.seed_requested(ONE, RunStatus::Running, &[rig.open_with("a", &p1())], &[50])
        .await;
    let stage = stage::on_rig(&rig, 8).await;

    let recovery = stage.recover().await;
    rig.fx.settle().await;

    let [entry] = recovery.runs.as_slice() else {
        panic!("the report has not one entry: {recovery:?}");
    };
    assert_eq!(entry.run, r);
    assert!(
        stage::driven(entry).cancel_requested,
        "cancel_requested of the summary: {recovery:?}"
    );
    assert_eq!(rig.stop_requests(), names(&["request_stop P1"]));

    rig.stop_result("a", 101);
    rig.launcher.gone(&p1());
    rig.waits_pass(1).await;
    run_written(&rig.fx, "cancelled", 1).await;

    assert_eq!(status_of(&rig.fx, &r).await, RunStatus::Cancelled);
    assert!(stage.is_open(), "is_open()");
}

/// Case 41: a run that was found queued with a cancel request ends as cancelled without a
/// launch.
#[tokio::test(flavor = "local")]
async fn case_41_a_queued_run_with_a_cancel_request_ends_as_cancelled() {
    let r = rid_ref();
    let rig = Rig::accepted(ONE).await;
    rig.seed_requested(ONE, RunStatus::Queued, &[], &[50]).await;
    let stage = stage::on_rig(&rig, 8).await;

    let recovery = stage.recover().await;

    assert_eq!(
        report(&recovery),
        entries(&[(&r, "Driven as queued")]),
        "{recovery:?}"
    );
    assert!(stage.is_open(), "is_open() at the return");

    run_written(&rig.fx, "cancelled", 1).await;

    assert_eq!(launches(&rig.fx), launched(&[]), "nothing is launched");
    assert_eq!(stage::active(&rig.fx).await, stage::runs(&[]));
}

/// Case 42: a run with a cancel request in a space that is not configured is closed without
/// its hooks.
#[tokio::test(flavor = "local")]
async fn case_42_a_cancel_request_in_a_space_that_is_not_configured() {
    let other = other_ref();
    let rig = Rig::accepted(ONE).await;
    seed_other(&rig, HOOKS, &[rig.success("a", 5)], &[50]).await;
    let stage = stage::on_rig(&rig, 8).await;

    let recovery = stage.recover().await;
    run_written(&rig.fx, "cancelled", 1).await;

    assert_eq!(
        report(&recovery),
        entries(&[(&other, "Driven as running")]),
        "{recovery:?}"
    );
    assert_eq!(stage::active(&rig.fx).await, stage::runs(&[]));
    assert_eq!(launches(&rig.fx), launched(&[]), "nothing was launched");
    assert!(stage.is_open(), "is_open()");
}

/// Case 43: a run with a cancel request whose step states cannot be taken up is finished as
/// cancelled by the adoption itself.
#[tokio::test(flavor = "local")]
async fn case_43_a_cancel_request_beside_step_states_that_cannot_be_taken_up() {
    let r = rid_ref();
    let rig = Rig::accepted(FAILB).await;
    rig.seed_requested(FAILB, RunStatus::Running, &rig.unusable(), &[50])
        .await;
    let stage = stage::on_rig(&rig, 8).await;

    let recovery = stage.recover().await;

    assert_eq!(
        report(&recovery),
        entries(&[(&r, "Finished(cancelled)")]),
        "{recovery:?}"
    );
    assert!(stage.is_open(), "is_open() at the return");
    assert_eq!(stage::active(&rig.fx).await, stage::runs(&[]));
}

/// Case 44: a run that was found with a cancel request while its `always` command runs: the
/// command is not stopped, and the run ends as cancelled when it has ended.
#[tokio::test(flavor = "local")]
async fn case_44_an_always_command_that_was_found_running_is_not_stopped() {
    let r = rid_ref();
    let rig = Rig::accepted(HOOKS).await;
    rig.launcher.alive(&p1());
    rig.seed_requested(
        HOOKS,
        RunStatus::Running,
        &[
            rig.success("a", 5),
            rig.success("on_success.0", 8),
            rig.open_with("always.0", &p1()),
        ],
        &[50],
    )
    .await;
    rig.fx.clock.set(at(100));
    let stage = stage::on_rig(&rig, 8).await;

    stage.recover().await;
    rig.looked_and_settled().await;
    rig.waits_pass(1).await;
    rig.looked_and_settled().await;

    assert_eq!(rig.stop_requests(), names(&[]), "no stop request");
    assert_eq!(status_of(&rig.fx, &r).await, RunStatus::Running);

    rig.res("always.0", 1, 120, 0);
    rig.waits_pass(1).await;
    run_written(&rig.fx, "cancelled", 1).await;

    assert_eq!(status_of(&rig.fx, &r).await, RunStatus::Cancelled);
    assert_eq!(rig.stop_requests(), names(&[]), "still no stop request");
}
