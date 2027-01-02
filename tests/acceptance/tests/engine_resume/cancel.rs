//! The cases 26 to 31: a cancel, and another resume.

use std::rc::Rc;

use pero_contracts::state::{FailureReason, RunStatus, StepStatus};
use pero_engine::{AdoptError, ResumeError, StartedRun};

use crate::adopt_kit::{p1, q};
use crate::cancel_kit::{
    Cancelling, Rig, Wait, adopt_of, asked, assert_cancelled, assert_ended, driven, ended, req,
    start_run, the_attempt,
};
use crate::kit::{
    Mark, documents_since, end_answers, events_since, launched_again, mark, merged_since,
    rests_after_loss, resume_at, resumed, rsm, run_ends, run_write, step_write,
};
use crate::support::{CHAIN, RecGate, at, names, rid_ref};

// ------------------------------------------------------------------ case 26

#[tokio::test(flavor = "local")]
async fn case_26_a_cancel_request_that_was_found_on_disk() {
    let rig = Rig::bare();
    rig.seed_requested(
        CHAIN,
        RunStatus::NeedsAttention,
        &[rig.lost_with("a", 5, &p1())],
        &[7],
    )
    .await;
    rig.launcher.alive(&p1());
    let engine = rig.engine();

    let answer = resume_at(&rig, &engine, 100).await;
    rig.fx.settle().await;

    // Not `StepAlive`.
    assert!(
        matches!(answer, Err(ResumeError::CancelRequested { .. })),
        "{answer:?}"
    );
    assert_eq!(rig.fx.names(), names(&[]));
    assert_eq!(rig.launcher.all_questions(), 0);
    assert_eq!(rig.fx.active().await, vec![rid_ref()]);
}

// ------------------------------------------------------------------ case 27

#[tokio::test(flavor = "local")]
async fn case_27_a_run_that_is_being_cancelled() {
    let rig = Rig::accepted(CHAIN).await;
    let engine = rig.engine();
    rests_after_loss(&rig, &engine, "a", 5, &[]).await;
    rig.launcher.alive(&q());
    let again = driven(rig.cancel_at(&engine, 10).await);
    rig.fx.seen("c not_run").await;
    // The run task of the cancel waits for `Q`.
    rig.looked_and_settled().await;
    let events = rig.fx.names();

    let answer = resume_at(&rig, &engine, 11).await;
    rig.fx.settle().await;

    assert!(
        matches!(answer, Err(ResumeError::CancelRequested { .. })),
        "{answer:?}"
    );
    assert_eq!(rig.fx.names(), events);

    // `Q` is gone, and a wait of the watch passes.
    rig.launcher.gone(&q());
    rig.waits_pass(1).await;
    assert_ended(ended(again).await, RunStatus::Cancelled);

    let answer = resume_at(&rig, &engine, 12).await;
    assert!(
        matches!(
            answer,
            Err(ResumeError::NotWaiting {
                status: RunStatus::Cancelled,
                ..
            })
        ),
        "{answer:?}"
    );
}

// ------------------------------------------------------------------ case 28

/// The start of the cases 28 and 81, on a rig with CHAIN accepted: the gate by hand; `run`
/// and `a` are granted; `a` is launched; the wait of `a` ends with the exit status 0 and no
/// result at T0 + 5 s; `end()` answered `Ok(NeedsAttention)`; 32 turns.
pub async fn rests_with_the_gate_by_hand(rig: &Rig) -> Cancelling<RecGate> {
    let gate = rig.gate_by_hand();
    let engine = rig.engine().with_gate(Rc::clone(&gate));
    gate.grant("run");
    gate.grant("a");
    let run = start_run(&engine).await;
    rig.launched("a").await;
    rig.ends_without("a", 5, Wait::Exit0);
    assert_ended(ended(run).await, RunStatus::NeedsAttention);
    rig.fx.settle().await;
    engine
}

/// The action of the cases 28 and 81 up to the cancel: `resume` at T0 + 10 s; the second
/// `ask a` was seen; 32 turns. The answer is `Ok(run)`, answered while the request for the
/// permit of `a` is not granted, and the events of the resume are `a waiting_for_retry`,
/// `run running`, `ask a`. The function answers the resumed run and the moment before the
/// call.
pub async fn resumed_before_its_step_starts(
    rig: &Rig,
    engine: &Cancelling<RecGate>,
) -> (StartedRun, Mark) {
    let before = mark(rig);
    let run = resumed(resume_at(rig, engine, 10).await);
    rig.fx.seen_times("ask a", 2).await;
    rig.fx.settle().await;
    assert_eq!(
        events_since(rig, before),
        names(&["a waiting_for_retry", "run running", "ask a"])
    );
    (run, before)
}

/// What the cases 28 and 81 expect of a cancel at T0 + 20 s of a run whose step `a` a resume
/// at T0 + 10 s wrote back and whose new attempt has not started: `Ok(Cancel::Requested(s))`
/// with the status `running` and `cancel_requested: true`; `run.end()` answers
/// `Ok(Cancelled)`; the events from the resume on; `a` is `failed` with no `retry_at` and its
/// one attempt, whose reason is `lost`; `b` and `c` are CANCELLED; the stored requests are
/// `[RSM(10), REQ(20)]`; no stop request and no stop.
pub async fn cancelled_before_its_step_starts(
    rig: &Rig,
    engine: &Cancelling<RecGate>,
    run: StartedRun,
    before: Mark,
) {
    let cancelling = mark(rig);
    let summary = asked(rig.cancel_at(engine, 20).await);
    assert_eq!(summary.status, RunStatus::Running);
    assert!(summary.cancel_requested);

    // No wait of the watch passes for the end of the run.
    end_answers(rig, run, RunStatus::Cancelled).await;
    assert_eq!(
        rig.fx.stored_run(&rid_ref()).await.requests,
        vec![rsm(10), req(20)]
    );
    assert_eq!(
        events_since(rig, before),
        names(&[
            "a waiting_for_retry",
            "run running",
            "ask a",
            "run running",
            "drop ask a",
            "a failed",
            "b not_run",
            "c not_run",
            "run cancelled",
            "drop run",
        ])
    );
    // The write of the cancel holds both requests.
    let of_the_cancel = run_write(&documents_since(rig, cancelling), 0);
    assert_eq!(of_the_cancel.status, RunStatus::Running);
    assert_eq!(of_the_cancel.requests, vec![rsm(10), req(20)]);

    let a = rig.stored("a").await;
    assert_eq!(a.status, StepStatus::Failed);
    assert_eq!(a.retry_at, None);
    assert_eq!(the_attempt(&a).reason, Some(FailureReason::Lost));
    assert_cancelled(&rig.stored("b").await);
    assert_cancelled(&rig.stored("c").await);
    assert_eq!(rig.fx.count("ask run"), 1);
    assert_eq!(rig.fx.count("drop run"), 1);
    assert_eq!(rig.stop_requests(), names(&[]));
    assert_eq!(rig.stops(), names(&[]));
}

#[tokio::test(flavor = "local")]
async fn case_28_a_cancel_before_the_step_of_the_resume_starts() {
    let rig = Rig::accepted(CHAIN).await;
    let engine = rests_with_the_gate_by_hand(&rig).await;
    let (run, before) = resumed_before_its_step_starts(&rig, &engine).await;

    cancelled_before_its_step_starts(&rig, &engine, run, before).await;

    // The one question is that of the resume.
    assert_eq!(rig.launcher.questions(&q()), 1);
}

// ------------------------------------------------------------------ case 29

#[tokio::test(flavor = "local")]
async fn case_29_a_cancel_while_the_new_attempt_runs() {
    let rig = Rig::accepted(CHAIN).await;
    let engine = rig.engine().with_gate(rig.gate_at_once());
    rests_after_loss(&rig, &engine, "a", 5, &[]).await;
    let before = mark(&rig);

    let run = resumed(resume_at(&rig, &engine, 10).await);
    launched_again(&rig, "a", 2).await;
    asked(rig.cancel_at(&engine, 20).await);
    rig.stopped("a", 25).await;

    end_answers(&rig, run, RunStatus::Cancelled).await;
    assert_eq!(
        rig.fx.stored_run(&rid_ref()).await.requests,
        vec![rsm(10), req(20)]
    );
    assert_eq!(
        merged_since(&rig, before),
        names(&[
            "a waiting_for_retry",
            "run running",
            "ask a",
            "grant",
            "a running",
            "start a",
            "a running",
            "run running",
            "stop a",
            "b not_run",
            "c not_run",
            "a failed",
            "drop a",
            "run cancelled",
            "drop run",
        ])
    );
    let a = rig.stored("a").await;
    assert_eq!(a.status, StepStatus::Failed);
    let [first, second] = a.attempts.as_slice() else {
        panic!("a has not two attempts: {a:?}");
    };
    assert_eq!(first.reason, Some(FailureReason::Lost));
    assert_eq!(second.reason, Some(FailureReason::Stopped));
    assert_cancelled(&rig.stored("b").await);
    assert_cancelled(&rig.stored("c").await);
}

// ------------------------------------------------------------------ case 30

/// The start of the cases 30 and 31, on a rig with CHAIN accepted: the gate at once; the run
/// rests after the loss of `a` at T0 + 5 s; `resume` at T0 + 10 s answered `Ok`; `a` is
/// launched again; 32 turns.
async fn resumed_once(rig: &Rig) -> (Cancelling<RecGate>, StartedRun) {
    let engine = rig.engine().with_gate(rig.gate_at_once());
    rests_after_loss(rig, &engine, "a", 5, &[]).await;
    let run = resumed(resume_at(rig, &engine, 10).await);
    launched_again(rig, "a", 2).await;
    rig.fx.settle().await;
    (engine, run)
}

#[tokio::test(flavor = "local")]
async fn case_30_a_second_resume() {
    let rig = Rig::accepted(CHAIN).await;
    let (engine, _run) = resumed_once(&rig).await;
    let events = rig.fx.names();

    let answer = resume_at(&rig, &engine.clone(), 15).await;
    let held = adopt_of(&engine, &rid_ref()).await;
    rig.fx.settle().await;

    assert!(
        matches!(
            answer,
            Err(ResumeError::NotWaiting {
                status: RunStatus::Running,
                ..
            })
        ),
        "{answer:?}"
    );
    assert!(matches!(held, Err(AdoptError::Held { .. })), "{held:?}");
    assert_eq!(rig.fx.names(), events);
    assert_eq!(rig.fx.stored_run(&rid_ref()).await.requests, vec![rsm(10)]);
    assert_eq!(rig.launcher.questions(&q()), 1);
}

// ------------------------------------------------------------------ case 31

#[tokio::test(flavor = "local")]
async fn case_31_a_second_loss_and_a_second_resume() {
    let rig = Rig::accepted(CHAIN).await;
    let (engine, run) = resumed_once(&rig).await;
    let launched = mark(&rig);

    rig.ends_without("a", 20, Wait::Exit0);
    assert_ended(ended(run).await, RunStatus::NeedsAttention);
    rig.fx.settle().await;

    // No `drop run`: the run rests again with its permit.
    assert_eq!(
        events_since(&rig, launched),
        names(&["a lost", "drop a", "run needs_attention"])
    );
    let a = rig.stored("a").await;
    assert_eq!(a.status, StepStatus::Lost);
    assert_eq!(a.attempts.len(), 2);
    let stored = rig.fx.stored_run(&rid_ref()).await;
    assert_eq!(stored.status, RunStatus::NeedsAttention);
    assert_eq!(stored.requests, vec![rsm(10)]);
    let held = adopt_of(&engine, &rid_ref()).await;
    assert!(matches!(held, Err(AdoptError::Held { .. })), "{held:?}");
    let before = mark(&rig);

    let run = resumed(resume_at(&rig, &engine, 30).await);
    launched_again(&rig, "a", 3).await;
    rig.fx.settle().await;

    let of_this_call = documents_since(&rig, before);
    assert_eq!(
        events_since(&rig, before),
        names(&[
            "a waiting_for_retry",
            "run running",
            "ask a",
            "grant",
            "a running",
            "start a",
            "a running",
        ])
    );
    assert_eq!(step_write(&of_this_call, 0).retry_at, Some(at(20)));
    assert_eq!(rig.launcher.questions(&q()), 2);
    assert_eq!(rig.stored("a").await.attempts.len(), 3);

    rig.ends("a", 40, 0);
    rig.launched("b").await;
    rig.ends("b", 41, 0);
    rig.launched("c").await;
    rig.ends("c", 42, 0);

    run_ends(
        &rig,
        run,
        RunStatus::Success,
        None,
        Some(&[rsm(10), rsm(30)]),
    )
    .await;
    assert_eq!(rig.fx.count("ask run"), 1);
    assert_eq!(rig.fx.count("drop run"), 1);
}
