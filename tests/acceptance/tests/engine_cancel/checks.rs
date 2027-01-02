//! The cases 88 to 91: a cancel and a result check. The checker is the scripted checker of
//! the frozen check kit, so no file of a check exists.

use std::rc::Rc;

use pero_contracts::state::{FailureReason, RunStatus, StepState, StepStatus};
use pero_engine::{CheckError, CheckFailure, CheckVerdict, DETAIL_CHECK_TIMED_OUT, StartedRun};

use crate::adopt_kit::q;
use crate::check_kit::{CHK, CHK2, CHKPAR, CHKR, Instruction, Scripted, held, limit_after};
use crate::kit::{
    Cancelling, Rig, asked, assert_cancelled, assert_stopped, start_run, the_attempt,
};
use crate::support::names;

/// `FAILED` of the test cases. Its paths are made up.
fn failed_verdict() -> CheckVerdict {
    CheckVerdict::Failed(CheckFailure::of(&CheckError::Mismatch {
        file: "/x/r.json".to_owned(),
        schema: "/x/s.json".to_owned(),
    }))
}

/// The engine of the kit with the scripted checker.
type Checking = Cancelling<pero_engine::Unlimited, pero_engine::NoHistory, Scripted>;

/// `W` with the checker, which holds this many checks; `a` is launched.
async fn with_the_checker(body: &str, holds: usize) -> (Rig, Rc<Scripted>, Checking, StartedRun) {
    let rig = Rig::accepted(body).await;
    let instructions = (0..holds).map(|_| Instruction::Hold).collect();
    let checker = Scripted::new(&rig.fx, instructions);
    let engine = rig.engine().with_checker(Rc::clone(&checker));
    let run = start_run(&engine).await;
    rig.launched("a").await;
    (rig, checker, engine, run)
}

// ------------------------------------------------------------------ case 88

#[tokio::test(flavor = "local")]
async fn case_88_a_request_while_a_check_is_held() {
    let rig = Rig::accepted(CHKPAR).await;
    let checker = Scripted::new(&rig.fx, vec![Instruction::Hold]);
    // None of the six type parameters of this engine is at its default.
    let engine = rig
        .engine()
        .with_gate(rig.gate_at_once())
        .with_history(Rc::clone(&rig.history))
        .with_checker(Rc::clone(&checker));
    let run = start_run(&engine).await;
    rig.launched("a").await;
    rig.launched("b").await;
    rig.ends("a", 5, 0);
    held(&rig.fx, &checker).await;
    let before = rig.merged().len();

    // The check is still held when the call answers.
    asked(rig.cancel_at(&engine, 10).await);
    rig.fx.settle().await;

    // Nothing follows `run running`: no `stop`, no write of `a` or of `b`.
    assert_eq!(rig.merged().split_off(before), names(&["run running"]));
    assert_eq!(checker.drops(), Vec::<Vec<String>>::new());

    checker.answer(CheckVerdict::Passed);
    rig.record_seen("stop b").await;

    // `a success`, and after it one `stop b`.
    assert!(
        rig.merged_index("a success") < rig.merged_index("stop b"),
        "{:?}",
        rig.merged()
    );

    rig.stopped("b", 20).await;

    rig.ends_cancelled_at(run, 20, &[10]).await;
    assert_eq!(rig.recorded("stop b"), 1);
    let b = rig.stored("b").await;
    assert_eq!(b.status, StepStatus::Failed);
    assert_stopped(&b, 20, Some(q()));
    assert_eq!(checker.requests().len(), 1);
}

// ------------------------------------------------------------------ case 89

#[tokio::test(flavor = "local")]
async fn case_89_a_check_that_passes_after_the_request() {
    let (rig, checker, engine, run) = with_the_checker(CHK, 1).await;
    rig.ends("a", 5, 0);
    held(&rig.fx, &checker).await;

    asked(rig.cancel_at(&engine, 10).await);
    checker.answer(CheckVerdict::Passed);

    rig.ends_cancelled(run, &[10]).await;
    rig.fx.settle().await;
    assert_eq!(
        rig.merged_after("run running", 2),
        names(&["a success", "b not_run", "run cancelled"])
    );
    assert_cancelled(&rig.stored("b").await);
    assert_eq!(rig.fx.launched_steps(), names(&["a"]));
    assert!(
        !rig.run_statuses_written().contains(&RunStatus::Success),
        "{:?}",
        rig.fx.names()
    );
}

#[tokio::test(flavor = "local")]
async fn case_89_a_check_that_fails_for_an_attempt_that_ended_after_the_request() {
    let (rig, checker, engine, run) = with_the_checker(CHK, 1).await;

    asked(rig.cancel_at(&engine, 10).await);
    rig.record_seen("stop a").await;
    rig.ends("a", 20, 0);
    held(&rig.fx, &checker).await;
    checker.answer(failed_verdict());

    rig.ends_cancelled(run, &[10]).await;
    let a = rig.stored("a").await;
    assert_eq!(a.status, StepStatus::Failed);
    assert_eq!(the_attempt(&a).reason, Some(FailureReason::CheckFailed));
    assert_eq!(a.retry_at, None);
    assert_eq!(rig.fx.count("a success"), 0);
    assert_cancelled(&rig.stored("b").await);
}

#[tokio::test(flavor = "local")]
async fn case_89_an_attempt_that_the_cancel_stopped_is_not_checked() {
    let (rig, checker, engine, run) = with_the_checker(CHK, 0).await;

    asked(rig.cancel_at(&engine, 10).await);
    rig.stopped("a", 20).await;

    rig.ends_cancelled(run, &[10]).await;
    assert_eq!(checker.requests().len(), 0);
    let a = rig.stored("a").await;
    assert_eq!(a.status, StepStatus::Failed);
    assert_stopped(&a, 20, Some(q()));
}

// ------------------------------------------------------------------ case 90

/// The start of case 90: CHKR; `a` is launched; `a` ends with code 0 at T0 + 5 s and its
/// check is held; `cancel` at T0 + 10 s.
async fn a_held_check_with_retries_left() -> (Rig, Rc<Scripted>, StartedRun) {
    let (rig, checker, engine, run) = with_the_checker(CHKR, 1).await;
    rig.ends("a", 5, 0);
    held(&rig.fx, &checker).await;
    asked(rig.cancel_at(&engine, 10).await);
    (rig, checker, run)
}

/// What both forms of case 90 expect of `a`, whose state is given back.
fn a_failed_check_brings_no_retry(rig: &Rig) -> StepState {
    // `a` is written `failed` once.
    let a = rig.one_written("a failed");
    assert_eq!(the_attempt(&a).reason, Some(FailureReason::CheckFailed));
    assert_eq!(a.retry_at, None);
    assert_eq!(rig.fx.count("a waiting_for_retry"), 0);
    assert_eq!(rig.fx.clock.pending_sleeps(), 0);
    assert_eq!(rig.launches("a").len(), 1);
    a
}

#[tokio::test(flavor = "local")]
async fn case_90_a_check_that_fails_after_the_request_with_retries_left() {
    let (rig, checker, run) = a_held_check_with_retries_left().await;

    checker.answer(failed_verdict());

    rig.ends_cancelled(run, &[10]).await;
    a_failed_check_brings_no_retry(&rig);
}

#[tokio::test(flavor = "local")]
async fn case_90_a_check_that_runs_out_of_its_time_after_the_request() {
    let (rig, _checker, run) = a_held_check_with_retries_left().await;

    // The check gets no answer, and the clock is set to its time limit.
    rig.fx.clock.set(limit_after(5));

    rig.ends_cancelled_at(run, 15, &[10]).await;
    let a = a_failed_check_brings_no_retry(&rig);
    assert_eq!(
        the_attempt(&a).detail.as_deref(),
        Some(DETAIL_CHECK_TIMED_OUT)
    );
}

// ------------------------------------------------------------------ case 91

#[tokio::test(flavor = "local")]
async fn case_91_two_attempts_that_have_ended_are_checked_one_after_the_other() {
    let (rig, checker, engine, run) = with_the_checker(CHK2, 2).await;
    rig.launched("b").await;
    rig.ends("a", 5, 0);
    held(&rig.fx, &checker).await;
    rig.ends("b", 6, 0);
    let before = rig.merged().len();

    asked(rig.cancel_at(&engine, 10).await);
    rig.fx.settle().await;

    assert_eq!(checker.requests().len(), 1);
    assert_eq!(rig.merged().split_off(before), names(&["run running"]));

    checker.answer(CheckVerdict::Passed);
    rig.fx.seen("a success").await;
    held(&rig.fx, &checker).await;
    rig.fx.settle().await;

    assert_eq!(checker.requests().len(), 2);
    assert_eq!(rig.recorded("stop b"), 1);
    assert!(
        rig.merged_index("a success") < rig.merged_index("stop b"),
        "{:?}",
        rig.merged()
    );
    assert_eq!(rig.fx.count("run cancelled"), 0);

    checker.answer(CheckVerdict::Passed);

    rig.ends_cancelled(run, &[10]).await;
    assert!(
        rig.merged_index("stop b") < rig.merged_index("b success"),
        "{:?}",
        rig.merged()
    );
    assert_eq!(rig.stored("b").await.status, StepStatus::Success);
    assert_eq!(checker.drops(), Vec::<Vec<String>>::new());
}
