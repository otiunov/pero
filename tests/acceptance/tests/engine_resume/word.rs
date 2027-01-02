//! The cases 8 to 13: on whose word a lost step starts again.

use pero_contracts::state::{RunStatus, StepState, StepStatus};
use pero_engine::{AdoptError, ResumeError};

use crate::adopt_kit::{HOOKS, lost_attempt, p1, p2, q, with_process};
use crate::cancel_kit::{Rig, adopt_of};
use crate::kit::{
    asking_engine, back, events_since, last_launch, launched_again, mark, rests_after_loss,
    resume_at, resumed, rsm, run_ends,
};
use crate::support::{CHAIN, PAR, names, rid_ref, step_id};

/// Whether the answer is `Err(StepAlive)` with the run `RID` and the step `x`.
fn step_alive(answer: &Result<pero_engine::StartedRun, ResumeError>, x: &str) -> bool {
    matches!(
        answer,
        Err(ResumeError::StepAlive { run, step }) if *run == rid_ref() && *step == step_id(x)
    )
}

/// Seeded: PAR; the run `needs_attention`; `a: lost(5, P1)`, `b: lost(6, P2)`,
/// `c: success(4)`. The answer is the seeded state of `a`.
async fn two_lost_steps(rig: &Rig) -> StepState {
    let a = rig.lost_with("a", 5, &p1());
    rig.seed(
        PAR,
        RunStatus::NeedsAttention,
        &[a.clone(), rig.lost_with("b", 6, &p2()), rig.success("c", 4)],
    )
    .await;
    a
}

// ------------------------------------------------------------------ case 8

#[tokio::test(flavor = "local")]
async fn case_08_the_wrapper_of_the_lost_attempt_still_runs() {
    let rig = Rig::accepted(CHAIN).await;
    let engine = rig.engine().with_gate(rig.gate_at_once());
    let lost = rests_after_loss(&rig, &engine, "a", 5, &[]).await;
    rig.launcher.alive(&q());
    let events = rig.fx.names();

    let answer = resume_at(&rig, &engine, 10).await;
    rig.fx.settle().await;

    assert!(step_alive(&answer, "a"), "{answer:?}");
    // No event was added, and so no `drop run`.
    assert_eq!(rig.fx.names(), events);
    assert_eq!(rig.fx.count("drop run"), 0);
    let stored = rig.fx.stored_run(&rid_ref()).await;
    assert_eq!(stored.status, RunStatus::NeedsAttention);
    assert_eq!(stored.requests, Vec::new());
    assert_eq!(rig.stored("a").await, lost);
    assert_eq!(rig.launcher.questions(&q()), 1);
    let held = adopt_of(&engine, &rid_ref()).await;
    assert!(matches!(held, Err(AdoptError::Held { .. })), "{held:?}");

    rig.launcher.gone(&q());
    let run = resumed(resume_at(&rig, &engine, 20).await);
    launched_again(&rig, "a", 2).await;
    assert_eq!(rig.launcher.questions(&q()), 2);

    rig.ends("a", 30, 0);
    rig.launched("b").await;
    rig.ends("b", 31, 0);
    rig.launched("c").await;
    rig.ends("c", 32, 0);

    run_ends(&rig, run, RunStatus::Success, None, Some(&[rsm(20)])).await;
    assert_eq!(rig.fx.count("ask run"), 1);
    assert_eq!(rig.fx.count("drop run"), 1);
}

// ------------------------------------------------------------------ case 9

#[tokio::test(flavor = "local")]
async fn case_09_of_two_wrappers_that_live_the_first_in_the_file_is_named() {
    let rig = Rig::bare();
    let a = two_lost_steps(&rig).await;
    let engine = rig.engine().with_gate(rig.gate_at_once());

    // (i) `P2` is alive and `P1` is gone.
    rig.launcher.alive(&p2());
    let first = resume_at(&rig, &engine, 100).await;
    rig.fx.settle().await;
    assert!(step_alive(&first, "b"), "{first:?}");
    assert_eq!(rig.fx.names(), names(&[]));
    assert_eq!(rig.stored("a").await, a);
    assert_eq!(rig.launcher.questions(&p1()), 1);
    assert_eq!(rig.launcher.questions(&p2()), 1);

    // (ii) `P1` is alive as well.
    rig.launcher.alive(&p1());
    let second = resume_at(&rig, &engine, 101).await;
    rig.fx.settle().await;
    assert!(step_alive(&second, "a"), "{second:?}");
    assert_eq!(rig.launcher.questions(&p1()), 2);
    assert_eq!(rig.launcher.questions(&p2()), 1);
    assert_eq!(rig.fx.names(), names(&[]));
    assert_eq!(rig.fx.active().await, vec![rid_ref()]);

    // (iii) Both are gone.
    rig.launcher.gone(&p1());
    rig.launcher.gone(&p2());
    let third = resume_at(&rig, &engine, 102).await;
    // The writes of the call, read at the answer.
    let first_three: Vec<String> = rig.fx.names().into_iter().take(3).collect();
    resumed(third);
    assert_eq!(rig.launcher.questions(&p1()), 3);
    assert_eq!(rig.launcher.questions(&p2()), 2);
    assert_eq!(
        first_three,
        names(&["a waiting_for_retry", "b waiting_for_retry", "run running"])
    );
}

// ------------------------------------------------------------------ case 10

#[tokio::test(flavor = "local")]
async fn case_10_a_lost_attempt_without_a_process() {
    let rig = Rig::bare();
    rig.seed(CHAIN, RunStatus::NeedsAttention, &[rig.lost("a", 5)])
        .await;
    let engine = rig.engine();

    let run = resumed(resume_at(&rig, &engine, 100).await);
    launched_again(&rig, "a", 1).await;

    // The launcher was asked no question about any process.
    assert_eq!(rig.launcher.all_questions(), 0);
    assert_eq!(last_launch(&rig, "a").attempt, 2);

    rig.ends("a", 110, 0);
    rig.launched("b").await;
    rig.ends("b", 111, 0);
    rig.launched("c").await;
    rig.ends("c", 112, 0);

    run_ends(&rig, run, RunStatus::Success, None, None).await;
}

// ------------------------------------------------------------------ case 11

#[tokio::test(flavor = "local")]
async fn case_11_a_an_error_of_the_question_goes_on() {
    let rig = Rig::bare();
    two_lost_steps(&rig).await;
    // `P2` is gone. The asking launcher answers the error for `P1`.
    let (asking, engine) = asking_engine(&rig, &p1());

    let run = resumed(resume_at(&rig, &engine, 100).await);
    launched_again(&rig, "a", 1).await;
    launched_again(&rig, "b", 1).await;

    assert_eq!(asking.asked(), 1);
    // The step after the error was still asked about.
    assert_eq!(rig.launcher.questions(&p2()), 1);
    let first_three: Vec<String> = rig.fx.names().into_iter().take(3).collect();
    assert_eq!(
        first_three,
        names(&["a waiting_for_retry", "b waiting_for_retry", "run running"])
    );
    assert_eq!(last_launch(&rig, "a").attempt, 2);
    assert_eq!(last_launch(&rig, "b").attempt, 2);

    rig.ends("a", 110, 0);
    rig.ends("b", 111, 0);

    run_ends(&rig, run, RunStatus::Success, None, None).await;
}

#[tokio::test(flavor = "local")]
async fn case_11_b_a_wrapper_that_lives_after_an_error_of_the_question() {
    let rig = Rig::bare();
    two_lost_steps(&rig).await;
    rig.launcher.alive(&p2());
    let (_, engine) = asking_engine(&rig, &p1());

    let answer = resume_at(&rig, &engine, 100).await;
    rig.fx.settle().await;

    assert!(step_alive(&answer, "b"), "{answer:?}");
    assert_eq!(rig.fx.names(), names(&[]));
}

// ------------------------------------------------------------------ case 12

#[tokio::test(flavor = "local")]
async fn case_12_a_step_that_was_written_back_is_not_asked_about_again() {
    let rig = Rig::bare();
    rig.seed(
        PAR,
        RunStatus::NeedsAttention,
        &[
            back(&rig, "a", 5, &p1()),
            rig.lost_with("b", 6, &p2()),
            rig.success("c", 4),
        ],
    )
    .await;
    // `P1` is alive and `P2` is gone.
    rig.launcher.alive(&p1());
    let engine = rig.engine().with_gate(rig.gate_at_once());
    let before = mark(&rig);

    let answer = resume_at(&rig, &engine, 100).await;
    let first_two: Vec<String> = events_since(&rig, before).into_iter().take(2).collect();
    let run = resumed(answer);
    launched_again(&rig, "a", 1).await;
    launched_again(&rig, "b", 1).await;

    assert_eq!(rig.launcher.questions(&p1()), 0);
    assert_eq!(rig.launcher.questions(&p2()), 1);
    assert_eq!(first_two, names(&["b waiting_for_retry", "run running"]));
    assert_eq!(rig.fx.count("a waiting_for_retry"), 0);
    assert_eq!(last_launch(&rig, "a").attempt, 2);
    assert_eq!(last_launch(&rig, "b").attempt, 2);

    rig.ends("a", 110, 0);
    rig.ends("b", 111, 0);

    run_ends(&rig, run, RunStatus::Success, None, None).await;
}

// ------------------------------------------------------------------ case 13

#[tokio::test(flavor = "local")]
async fn case_13_a_lost_entry_is_left_to_the_run_task() {
    let rig = Rig::bare();
    let entry = rig.state(
        "on_failure.0",
        StepStatus::Lost,
        vec![with_process(lost_attempt(1, 5, 6), &p2())],
    );
    rig.seed(
        HOOKS,
        RunStatus::NeedsAttention,
        &[rig.lost_with("a", 5, &p1()), entry],
    )
    .await;
    // `P1` is gone and `P2` is alive.
    rig.launcher.alive(&p2());
    let engine = rig.engine();

    // `Ok`, not a refusal for the entry.
    let run = resumed(resume_at(&rig, &engine, 100).await);
    launched_again(&rig, "a", 1).await;
    rig.looked().await;

    assert_eq!(rig.writes("on_failure.0"), Vec::<StepState>::new());
    // One sleep is pending, the watch of the entry.
    assert_eq!(rig.fx.clock.pending_sleeps(), 1);

    rig.ends("a", 110, 1);
    rig.fx.settle().await;
    // `on_failure.0` was not launched, and the run has not ended.
    assert_eq!(rig.launches("on_failure.0").len(), 0);
    assert_eq!(rig.fx.count("run failed"), 0);

    // `P2` is gone, and a wait of the watch passes.
    rig.looked().await;
    rig.launcher.gone(&p2());
    rig.waits_pass(1).await;

    rig.launched("on_failure.0").await;
    assert_eq!(last_launch(&rig, "on_failure.0").attempt, 2);
    rig.ends("on_failure.0", 120, 0);
    rig.launched("always.0").await;
    rig.ends("always.0", 121, 0);

    run_ends(&rig, run, RunStatus::Failed, None, None).await;
}
