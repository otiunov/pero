//! The cases 32 to 34: a daemon that died in a resume, or after it.

use pero_contracts::state::{Attempt, RunStatus, StepState, StepStatus};
use pero_engine::StartedRun;

use crate::adopt_kit::{HOOKS, exit_attempt, lost_attempt, new_run, p1};
use crate::cancel_kit::{Cancelling, Rig, assert_ended, ended};
use crate::kit::{
    back, end_answers, events_since, last_launch, launched_again, mark, resume_at, resumed, rsm,
    run_ends, told_last, with_requests,
};
use crate::support::{CHAIN, names, run_state};

// ------------------------------------------------------------------ case 32

#[tokio::test(flavor = "local")]
async fn case_32_before_the_write_of_the_run_state() {
    let rig = Rig::bare();
    rig.seed(
        CHAIN,
        RunStatus::NeedsAttention,
        &[back(&rig, "a", 5, &p1())],
    )
    .await;
    let engine = rig.engine().with_gate(rig.gate_at_once());

    let found = rig.driven_at(&engine, 100).await;
    assert_ended(ended(found).await, RunStatus::NeedsAttention);
    rig.fx.settle().await;
    // Nothing of `a` was started.
    assert_eq!(rig.fx.names(), names(&["ask run", "grant"]));
    let before = mark(&rig);

    let run = resumed(resume_at(&rig, &engine, 110).await);
    launched_again(&rig, "a", 1).await;
    rig.fx.settle().await;

    // No `a waiting_for_retry`, and no question was asked.
    assert_eq!(
        events_since(&rig, before),
        names(&[
            "run running",
            "ask a",
            "grant",
            "a running",
            "start a",
            "a running",
        ])
    );
    assert_eq!(rig.launcher.all_questions(), 0);
    assert_eq!(last_launch(&rig, "a").attempt, 2);

    rig.ends("a", 120, 0);
    rig.launched("b").await;
    rig.ends("b", 121, 0);
    rig.launched("c").await;
    rig.ends("c", 122, 0);

    run_ends(&rig, run, RunStatus::Success, None, Some(&[rsm(110)])).await;
}

// ------------------------------------------------------------------ case 33

#[tokio::test(flavor = "local")]
async fn case_33_after_the_write_of_the_run_state() {
    let rig = Rig::bare();
    rig.seed_with(
        &new_run(CHAIN),
        &[back(&rig, "a", 5, &p1())],
        &[with_requests(
            run_state(RunStatus::Running, None),
            &[rsm(10)],
        )],
    )
    .await;
    let engine = rig.engine().with_gate(rig.gate_at_once());

    let run = rig.driven_at(&engine, 100).await;
    launched_again(&rig, "a", 1).await;
    rig.fx.settle().await;

    assert_eq!(
        rig.fx.names(),
        names(&[
            "ask run",
            "grant",
            "ask a",
            "grant",
            "a running",
            "start a",
            "a running",
        ])
    );
    assert_eq!(last_launch(&rig, "a").attempt, 2);
    assert_eq!(rig.launcher.all_questions(), 0);

    rig.ends("a", 110, 0);
    rig.launched("b").await;
    rig.ends("b", 111, 0);
    rig.launched("c").await;
    rig.ends("c", 112, 0);

    // Nothing of the resume was done again: the requests are those that were seeded.
    run_ends(&rig, run, RunStatus::Success, None, Some(&[rsm(10)])).await;
}

// ------------------------------------------------------------------ case 34

/// `a` with the status `failed` and two attempts, the first lost at T0 + 5 s and the second
/// ended with code 1 at T0 + 20 s.
fn a_failed_after_a_loss(rig: &Rig) -> StepState {
    rig.state(
        "a",
        StepStatus::Failed,
        vec![lost_attempt(1, 0, 5), exit_attempt(2, 10, 20, 1)],
    )
}

/// `a` with the status `lost` and two lost attempts, which ended at T0 + 5 s and at
/// T0 + 20 s.
fn a_lost_twice(rig: &Rig) -> StepState {
    rig.state(
        "a",
        StepStatus::Lost,
        vec![lost_attempt(1, 0, 5), lost_attempt(2, 10, 20)],
    )
}

/// `on_failure.0` with the status `success` and these attempts.
fn on_failure(rig: &Rig, attempts: Vec<Attempt>) -> StepState {
    rig.state("on_failure.0", StepStatus::Success, attempts)
}

/// Seeded: HOOKS; this run status with the requests `[RSM(10)]`; these states. Then `adopt`
/// at T0 + 100 s, which answers `Driven`.
async fn adopted_after_a_resume(
    rig: &Rig,
    status: RunStatus,
    states: &[StepState],
) -> (Cancelling, StartedRun) {
    rig.seed_with(
        &new_run(HOOKS),
        states,
        &[with_requests(run_state(status, None), &[rsm(10)])],
    )
    .await;
    let engine = rig.engine();
    let run = rig.driven_at(&engine, 100).await;
    (engine, run)
}

#[tokio::test(flavor = "local")]
async fn case_34_a_an_entry_that_ran_after_the_resume_is_not_due() {
    let rig = Rig::bare();
    let entry = on_failure(
        &rig,
        vec![exit_attempt(1, 5, 6, 0), exit_attempt(2, 20, 21, 0)],
    );
    let (_engine, run) = adopted_after_a_resume(
        &rig,
        RunStatus::Running,
        &[a_failed_after_a_loss(&rig), entry],
    )
    .await;

    rig.launched("always.0").await;
    assert_eq!(rig.told("always.0").as_deref(), Some("failed"));
    rig.ends("always.0", 110, 0);

    run_ends(&rig, run, RunStatus::Failed, None, None).await;
    assert_eq!(rig.launches("on_failure.0").len(), 0);
}

#[tokio::test(flavor = "local")]
async fn case_34_b_an_entry_that_has_not_run_after_the_resume_is_due() {
    let rig = Rig::bare();
    let entry = on_failure(&rig, vec![exit_attempt(1, 5, 6, 0)]);
    let (_engine, run) = adopted_after_a_resume(
        &rig,
        RunStatus::Running,
        &[a_failed_after_a_loss(&rig), entry],
    )
    .await;

    rig.launched("on_failure.0").await;
    assert_eq!(last_launch(&rig, "on_failure.0").attempt, 2);
    assert_eq!(rig.told("on_failure.0").as_deref(), Some("failed"));
    rig.ends("on_failure.0", 110, 0);
    rig.launched("always.0").await;
    rig.ends("always.0", 111, 0);

    run_ends(&rig, run, RunStatus::Failed, None, None).await;
}

#[tokio::test(flavor = "local")]
async fn case_34_c_the_count_is_not_applied_to_always() {
    let rig = Rig::bare();
    let entry = on_failure(
        &rig,
        vec![exit_attempt(1, 5, 6, 0), exit_attempt(2, 20, 21, 0)],
    );
    let always = rig.state(
        "always.0",
        StepStatus::Success,
        vec![exit_attempt(1, 21, 22, 0)],
    );
    let (_engine, run) = adopted_after_a_resume(
        &rig,
        RunStatus::Running,
        &[a_failed_after_a_loss(&rig), entry, always],
    )
    .await;

    end_answers(&rig, run, RunStatus::Failed).await;
    // Nothing is launched; the one event is `run failed`.
    assert_eq!(rig.fx.names(), names(&["run failed"]));
}

#[tokio::test(flavor = "local")]
async fn case_34_d_the_attention_close_of_an_adoption_after_a_resume() {
    let rig = Rig::bare();
    let entry = on_failure(&rig, vec![exit_attempt(1, 5, 6, 0)]);
    let (_engine, run) = adopted_after_a_resume(
        &rig,
        RunStatus::NeedsAttention,
        &[a_lost_twice(&rig), entry],
    )
    .await;

    rig.launched("on_failure.0").await;
    assert_eq!(last_launch(&rig, "on_failure.0").attempt, 2);
    assert_eq!(
        told_last(&rig, "on_failure.0").as_deref(),
        Some("needs_attention")
    );
    rig.ends("on_failure.0", 110, 0);

    assert_ended(ended(run).await, RunStatus::NeedsAttention);
    rig.fx.settle().await;
    assert_eq!(rig.fx.count("on_failure.0 waiting"), 0);
}

#[tokio::test(flavor = "local")]
async fn case_34_e_nothing_is_due_in_that_attention_close() {
    let rig = Rig::bare();
    let entry = on_failure(
        &rig,
        vec![exit_attempt(1, 5, 6, 0), exit_attempt(2, 20, 21, 0)],
    );
    let (_engine, run) = adopted_after_a_resume(
        &rig,
        RunStatus::NeedsAttention,
        &[a_lost_twice(&rig), entry],
    )
    .await;

    assert_ended(ended(run).await, RunStatus::NeedsAttention);
    rig.fx.settle().await;
    // Nothing is launched and no event is added.
    assert_eq!(rig.fx.names(), names(&[]));
}
