//! The cases 35 to 39: the hooks of a resumed run.

use pero_contracts::state::{RunStatus, StepState, StepStatus};

use crate::adopt_kit::HOOKS;
use crate::cancel_kit::{Cancelling, Rig, Wait, asked, assert_ended, ended};
use crate::kit::{
    FAIL2, Mark, end_answers, events_since, last_launch, launched_again, mark, rests_after_loss,
    resume_at, resumed, rsm, run_ends, told_last,
};
use crate::support::names;

/// The start of the cases 35, 37 and 39, on a rig with HOOKS accepted: the run rests after
/// the loss of `a` at T0 + 5 s; `on_failure.0` was launched, told `needs_attention`, and
/// ended with code 0 at T0 + 6 s. The answer is the engine, the stored state of
/// `on_failure.0` and the moment before a resume.
async fn hooks_at_rest(rig: &Rig) -> (Cancelling, StepState, Mark) {
    let engine = rig.engine();
    rests_after_loss(rig, &engine, "a", 5, &["on_failure.0"]).await;
    assert_eq!(rig.told("on_failure.0").as_deref(), Some("needs_attention"));
    let entry = rig.stored("on_failure.0").await;
    assert_eq!(entry.attempts.len(), 1);
    (engine, entry, mark(rig))
}

// ------------------------------------------------------------------ case 35

#[tokio::test(flavor = "local")]
async fn case_35_on_failure_runs_once_more_in_the_finish_close() {
    let rig = Rig::accepted(HOOKS).await;
    let (engine, entry, before) = hooks_at_rest(&rig).await;
    let first_launch = last_launch(&rig, "on_failure.0");

    let run = resumed(resume_at(&rig, &engine, 10).await);
    launched_again(&rig, "a", 2).await;
    rig.ends("a", 20, 1);
    launched_again(&rig, "on_failure.0", 2).await;

    let second_launch = last_launch(&rig, "on_failure.0");
    assert_eq!(second_launch.attempt, 2);
    assert_eq!(second_launch.env, rig.henv("on_failure.0", "failed", "a"));
    assert_ne!(second_launch.result_file, first_launch.result_file);
    let stored = rig.stored("on_failure.0").await;
    let [first, second] = stored.attempts.as_slice() else {
        panic!("on_failure.0 has not two attempts: {stored:?}");
    };
    assert_eq!(*first, entry.attempts[0]);
    assert_eq!(second.number, 2);

    rig.ends("on_failure.0", 21, 0);
    rig.launched("always.0").await;
    assert_eq!(
        last_launch(&rig, "always.0").env,
        rig.henv("always.0", "failed", "a")
    );
    rig.ends("always.0", 22, 0);

    run_ends(&rig, run, RunStatus::Failed, Some(22), None).await;
    assert_eq!(
        events_since(&rig, before),
        names(&[
            "a waiting_for_retry",
            "run running",
            "a running",
            "start a",
            "a running",
            "a failed",
            "on_failure.0 running",
            "start on_failure.0",
            "on_failure.0 running",
            "on_failure.0 success",
            "always.0 waiting",
            "always.0 running",
            "start always.0",
            "always.0 running",
            "always.0 success",
            "run failed",
        ])
    );
    assert_eq!(rig.fx.count("on_failure.0 waiting"), 1);
    assert_eq!(rig.stored("always.0").await.attempts.len(), 1);
}

// ------------------------------------------------------------------ case 36

#[tokio::test(flavor = "local")]
async fn case_36_a_second_attention_close_and_a_third_attempt() {
    let rig = Rig::accepted(HOOKS).await;
    let (engine, _, _) = hooks_at_rest(&rig).await;
    let run = resumed(resume_at(&rig, &engine, 10).await);
    launched_again(&rig, "a", 2).await;

    rig.ends_without("a", 20, Wait::Exit0);
    launched_again(&rig, "on_failure.0", 2).await;
    assert_eq!(last_launch(&rig, "on_failure.0").attempt, 2);
    assert_eq!(
        told_last(&rig, "on_failure.0").as_deref(),
        Some("needs_attention")
    );
    rig.ends("on_failure.0", 21, 0);
    assert_ended(ended(run).await, RunStatus::NeedsAttention);
    rig.fx.settle().await;
    assert_eq!(rig.stored_opt("always.0").await, None);

    let run = resumed(resume_at(&rig, &engine, 30).await);
    launched_again(&rig, "a", 3).await;
    assert_eq!(last_launch(&rig, "a").attempt, 3);
    rig.ends("a", 40, 1);
    launched_again(&rig, "on_failure.0", 3).await;
    assert_eq!(last_launch(&rig, "on_failure.0").attempt, 3);
    assert_eq!(told_last(&rig, "on_failure.0").as_deref(), Some("failed"));
    rig.ends("on_failure.0", 41, 0);
    rig.launched("always.0").await;
    rig.ends("always.0", 42, 0);

    run_ends(
        &rig,
        run,
        RunStatus::Failed,
        None,
        Some(&[rsm(10), rsm(30)]),
    )
    .await;
    assert_eq!(rig.stored("on_failure.0").await.attempts.len(), 3);
    assert_eq!(rig.stored("always.0").await.attempts.len(), 1);
}

// ------------------------------------------------------------------ case 37

#[tokio::test(flavor = "local")]
async fn case_37_a_resumed_run_that_succeeds() {
    let rig = Rig::accepted(HOOKS).await;
    let (engine, _, before) = hooks_at_rest(&rig).await;

    let run = resumed(resume_at(&rig, &engine, 10).await);
    launched_again(&rig, "a", 2).await;
    rig.ends("a", 20, 0);
    rig.launched("on_success.0").await;
    assert_eq!(
        last_launch(&rig, "on_success.0").env,
        rig.henv("on_success.0", "success", "")
    );
    rig.ends("on_success.0", 21, 0);
    rig.launched("always.0").await;
    rig.ends("always.0", 22, 0);

    end_answers(&rig, run, RunStatus::Success).await;
    assert_eq!(
        events_since(&rig, before),
        names(&[
            "a waiting_for_retry",
            "run running",
            "a running",
            "start a",
            "a running",
            "a success",
            "on_success.0 waiting",
            "on_success.0 running",
            "start on_success.0",
            "on_success.0 running",
            "on_success.0 success",
            "always.0 waiting",
            "always.0 running",
            "start always.0",
            "always.0 running",
            "always.0 success",
            "run success",
        ])
    );
    // `on_failure.0` was launched once in the whole case.
    assert_eq!(rig.launches("on_failure.0").len(), 1);
    assert_eq!(rig.stored("on_failure.0").await.attempts.len(), 1);
}

// ------------------------------------------------------------------ case 38

#[tokio::test(flavor = "local")]
async fn case_38_two_entries_in_their_order_and_one_of_them_fails() {
    let rig = Rig::accepted(FAIL2).await;
    let engine = rig.engine();
    rests_after_loss(&rig, &engine, "a", 5, &["on_failure.0", "on_failure.1"]).await;
    let before = mark(&rig);

    let run = resumed(resume_at(&rig, &engine, 10).await);
    launched_again(&rig, "a", 2).await;
    rig.ends("a", 20, 1);
    launched_again(&rig, "on_failure.0", 2).await;
    rig.fx.settle().await;
    // `on_failure.1` was launched once so far.
    assert_eq!(rig.launches("on_failure.1").len(), 1);

    rig.ends("on_failure.0", 21, 1);
    launched_again(&rig, "on_failure.1", 2).await;
    rig.ends("on_failure.1", 22, 0);
    rig.launched("always.0").await;
    rig.ends("always.0", 23, 0);

    end_answers(&rig, run, RunStatus::Failed).await;
    assert_eq!(
        events_since(&rig, before),
        names(&[
            "a waiting_for_retry",
            "run running",
            "a running",
            "start a",
            "a running",
            "a failed",
            "on_failure.0 running",
            "start on_failure.0",
            "on_failure.0 running",
            "on_failure.0 failed",
            "on_failure.1 running",
            "start on_failure.1",
            "on_failure.1 running",
            "on_failure.1 success",
            "always.0 waiting",
            "always.0 running",
            "start always.0",
            "always.0 running",
            "always.0 success",
            "run failed",
        ])
    );
    let first = rig.stored("on_failure.0").await;
    assert_eq!(first.status, StepStatus::Failed);
    assert_eq!(first.attempts.len(), 2);
    // It was not launched a third time.
    assert_eq!(rig.launches("on_failure.0").len(), 2);
    assert_eq!(rig.stored("on_failure.1").await.attempts.len(), 2);
}

// ------------------------------------------------------------------ case 39

#[tokio::test(flavor = "local")]
async fn case_39_the_cancel_close_of_a_resumed_run() {
    let rig = Rig::accepted(HOOKS).await;
    let (engine, _, _) = hooks_at_rest(&rig).await;

    let run = resumed(resume_at(&rig, &engine, 10).await);
    launched_again(&rig, "a", 2).await;
    asked(rig.cancel_at(&engine, 20).await);
    rig.stopped("a", 25).await;
    rig.launched("always.0").await;
    assert_eq!(
        last_launch(&rig, "always.0").env,
        rig.henv("always.0", "cancelled", "a")
    );
    rig.ends("always.0", 30, 0);

    end_answers(&rig, run, RunStatus::Cancelled).await;
    // `on_failure.0` was launched once in the whole case.
    assert_eq!(rig.launches("on_failure.0").len(), 1);
    assert_eq!(rig.stored("on_failure.0").await.attempts.len(), 1);
}
