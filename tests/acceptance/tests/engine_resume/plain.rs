//! The cases 1 to 7: the plain resume.

use std::rc::Rc;

use pero_contracts::api::RunSummary;
use pero_contracts::state::{RunStatus, StepState, StepStatus};

use crate::adopt_kit::{RETRY_PAIR, RETRY1, p1, p2, q};
use crate::cancel_kit::{FAILB, Rig, Wait, adopted, assert_ended, ended, start_run, the_attempt};
use crate::kit::{
    documents_since, events_of, events_since, last_launch, launched_again, mark, read_file,
    rests_after_loss, resume_at, resumed, rsm, run_ends, run_write, step_write, with_requests,
    written_back,
};
use crate::support::{CHAIN, Event, PAR, at, context, names, rid_ref, run_state};

// ------------------------------------------------------------------ case 1

#[tokio::test(flavor = "local")]
async fn case_01_a_run_that_rests_is_resumed_and_ends() {
    let rig = Rig::accepted(CHAIN).await;
    let engine = rig.engine().with_gate(rig.gate_at_once());
    let lost = rests_after_loss(&rig, &engine, "a", 5, &[]).await;
    // `Q` is gone.
    let context_file = rig.fx.run_files().context_file;
    let context_bytes = read_file(&context_file);
    let reads = rig.fx.store.record_reads();
    let before = mark(&rig);

    let answer = resume_at(&rig, &engine, 10).await;

    // At the answer: the two writes of the call, read before anything is awaited.
    let at_the_answer = documents_since(&rig, before);
    let questions = rig.launcher.questions(&q());
    let record_reads = rig.fx.store.record_reads();
    let run = resumed(answer);

    let running = with_requests(run_state(RunStatus::Running, None), &[rsm(10)]);
    assert_eq!(*run.summary(), RunSummary::new(&running, &context(CHAIN)));
    assert_eq!(run.summary().status, RunStatus::Running);
    assert_eq!(run.summary().ended_at, None);
    assert!(!run.summary().cancel_requested);
    assert_eq!(run.run_ref(), rid_ref());

    let first_two: Vec<String> = at_the_answer.iter().take(2).map(Event::name).collect();
    assert_eq!(first_two, names(&["a waiting_for_retry", "run running"]));
    let written = step_write(&at_the_answer, 0);
    assert_eq!(written.status, StepStatus::WaitingForRetry);
    assert_eq!(written.retry_at, Some(at(5)));
    assert_eq!(written.attempts, lost.attempts);
    assert_eq!(written.invocation, lost.invocation);
    assert_eq!(written, written_back(&lost));
    assert_eq!(run_write(&at_the_answer, 1), running);
    assert_eq!(rig.fx.stored_run(&rid_ref()).await, running);
    // The workflow record was not read, and `Q` was asked about once.
    assert_eq!(record_reads, reads);
    assert_eq!(questions, 1);

    // `a` is launched again.
    launched_again(&rig, "a", 2).await;
    assert_eq!(last_launch(&rig, "a").attempt, 2);
    let a = rig.stored("a").await;
    assert_eq!(a.status, StepStatus::Running);
    assert_eq!(a.retry_at, None);
    let [first, second] = a.attempts.as_slice() else {
        panic!("a has not two attempts: {a:?}");
    };
    assert_eq!(first, the_attempt(&lost));
    assert_eq!(second.number, 2);

    rig.ends("a", 20, 0);
    rig.launched("b").await;
    rig.ends("b", 30, 0);
    rig.launched("c").await;
    rig.ends("c", 40, 0);

    run_ends(&rig, run, RunStatus::Success, Some(40), Some(&[rsm(10)])).await;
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
            "a success",
            "drop a",
            "ask b",
            "grant",
            "b running",
            "start b",
            "b running",
            "b success",
            "drop b",
            "ask c",
            "grant",
            "c running",
            "start c",
            "c running",
            "c success",
            "drop c",
            "run success",
            "drop run",
        ])
    );
    // The whole list of the case.
    assert_eq!(rig.fx.count("ask run"), 1);
    assert_eq!(rig.fx.count("drop run"), 1);
    // The context of the run was not written.
    assert_eq!(read_file(&context_file), context_bytes);
}

// ------------------------------------------------------------------ case 2

/// Seeded: PAR; the run `needs_attention`; `a: lost(5, P1)`, `b: success(4)`.
async fn a_run_of_par_on_disk(rig: &Rig) {
    rig.seed(
        PAR,
        RunStatus::NeedsAttention,
        &[rig.lost_with("a", 5, &p1()), rig.success("b", 4)],
    )
    .await;
}

#[tokio::test(flavor = "local")]
async fn case_02_a_a_run_that_the_engine_does_not_hold() {
    let rig = Rig::bare();
    a_run_of_par_on_disk(&rig).await;
    // `P1` is gone.
    let engine = rig.engine().with_gate(rig.gate_at_once());

    let run = resumed(resume_at(&rig, &engine, 100).await);
    launched_again(&rig, "a", 1).await;
    rig.launched("c").await;
    rig.fx.settle().await;

    let list = rig.fx.names();
    assert_eq!(
        list[..4],
        names(&["a waiting_for_retry", "run running", "ask run", "grant"])
    );
    // No order is compared between the events of `a` and those of `c` (UP4).
    assert_eq!(
        events_of(&list[4..], "a"),
        names(&["ask a", "a running", "start a", "a running"])
    );
    assert_eq!(
        events_of(&list[4..], "c"),
        names(&["ask c", "c running", "start c", "c running"])
    );
    assert_eq!(last_launch(&rig, "a").attempt, 2);
    assert_eq!(last_launch(&rig, "c").attempt, 1);
    // `b` was not written and not launched.
    assert_eq!(rig.writes("b"), Vec::<StepState>::new());
    assert_eq!(rig.launches("b").len(), 0);
    assert_eq!(rig.launcher.questions(&p1()), 1);

    rig.ends("a", 110, 0);
    rig.ends("c", 111, 0);

    run_ends(&rig, run, RunStatus::Success, None, Some(&[rsm(100)])).await;
    assert_eq!(rig.fx.count("ask run"), 1);
    assert_eq!(rig.fx.count("drop run"), 1);
}

#[tokio::test(flavor = "local")]
async fn case_02_b_the_answer_does_not_wait_for_the_run_permit() {
    let rig = Rig::bare();
    a_run_of_par_on_disk(&rig).await;
    let gate = rig.gate_by_hand();
    let engine = rig.engine().with_gate(Rc::clone(&gate));

    // The answer came while the request for the run permit was not granted.
    let run = resumed(resume_at(&rig, &engine, 100).await);
    rig.fx.seen("ask run").await;
    rig.fx.settle().await;

    assert_eq!(
        rig.fx.names(),
        names(&["a waiting_for_retry", "run running", "ask run"])
    );
    assert_eq!(
        rig.fx.stored_run(&rid_ref()).await,
        with_requests(run_state(RunStatus::Running, None), &[rsm(100)])
    );
    assert_eq!(rig.fx.launched_steps(), names(&[]));

    gate.grant("run");
    // In either order.
    rig.fx.seen("ask a").await;
    rig.fx.seen("ask c").await;

    gate.grant("a");
    gate.grant("c");
    rig.launched("a").await;
    rig.launched("c").await;
    rig.ends("a", 110, 0);
    rig.ends("c", 111, 0);

    run_ends(&rig, run, RunStatus::Success, None, None).await;
}

// ------------------------------------------------------------------ case 3

#[tokio::test(flavor = "local")]
async fn case_03_a_run_that_was_adopted_and_rests_is_resumed_on_a_clone() {
    let rig = Rig::bare();
    a_run_of_par_on_disk(&rig).await;
    let engine = rig.engine().with_gate(rig.gate_at_once());

    let found = adopted(rig.adopt_at(&engine, 90).await);
    assert_ended(ended(found).await, RunStatus::NeedsAttention);
    rig.fx.settle().await;
    assert_eq!(rig.fx.names(), names(&["ask run", "grant"]));
    let before = mark(&rig);

    let answer = resume_at(&rig, &engine.clone(), 100).await;

    let first_two: Vec<String> = events_since(&rig, before).into_iter().take(2).collect();
    let run = resumed(answer);
    assert_eq!(first_two, names(&["a waiting_for_retry", "run running"]));

    launched_again(&rig, "a", 1).await;
    rig.launched("c").await;
    rig.ends("a", 110, 0);
    rig.ends("c", 111, 0);

    run_ends(&rig, run, RunStatus::Success, None, None).await;
    // No `ask run` follows the resume: the whole list holds it once.
    assert_eq!(rig.fx.count("ask run"), 1);
    assert_eq!(rig.fx.count("drop run"), 1);
}

// ------------------------------------------------------------------ case 4

#[tokio::test(flavor = "local")]
async fn case_04_two_lost_steps_are_written_in_the_order_of_the_file() {
    let rig = Rig::bare();
    rig.seed(
        PAR,
        RunStatus::NeedsAttention,
        &[
            rig.lost_with("a", 5, &p1()),
            rig.lost_with("b", 6, &p2()),
            rig.success("c", 4),
        ],
    )
    .await;
    // `P1` and `P2` are gone.
    let engine = rig.engine().with_gate(rig.gate_at_once());

    let run = resumed(resume_at(&rig, &engine, 100).await);
    launched_again(&rig, "a", 1).await;
    launched_again(&rig, "b", 1).await;

    let events = rig.fx.events();
    let first_three: Vec<String> = events.iter().take(3).map(Event::name).collect();
    assert_eq!(
        first_three,
        names(&["a waiting_for_retry", "b waiting_for_retry", "run running"])
    );
    assert_eq!(step_write(&events, 0).retry_at, Some(at(5)));
    assert_eq!(step_write(&events, 1).retry_at, Some(at(6)));
    // `ask run` comes after them and before `ask a`, and `ask a` comes before `ask b`.
    assert!(rig.fx.index("ask run") > 2, "{:?}", rig.fx.names());
    assert!(rig.fx.index("ask run") < rig.fx.index("ask a"));
    assert!(rig.fx.index("ask a") < rig.fx.index("ask b"));
    assert_eq!(last_launch(&rig, "a").attempt, 2);
    assert_eq!(last_launch(&rig, "b").attempt, 2);
    assert_eq!(rig.writes("c"), Vec::<StepState>::new());
    assert_eq!(rig.launcher.questions(&p1()), 1);
    assert_eq!(rig.launcher.questions(&p2()), 1);

    rig.ends("a", 110, 0);
    rig.ends("b", 111, 0);

    run_ends(&rig, run, RunStatus::Success, None, Some(&[rsm(100)])).await;
}

// ------------------------------------------------------------------ case 5

#[tokio::test(flavor = "local")]
async fn case_05_a_step_that_waits_for_its_retry_after_a_failure_keeps_its_time() {
    let rig = Rig::accepted(RETRY_PAIR).await;
    let engine = rig.engine().with_gate(rig.gate_at_once());
    let run = start_run(&engine).await;
    rig.launched("a").await;
    rig.launched("b").await;
    rig.ends_without("b", 5, Wait::Exit0);
    rig.fx.seen("run needs_attention").await;
    rig.ends("a", 6, 1);
    assert_ended(ended(run).await, RunStatus::NeedsAttention);
    rig.fx.settle().await;
    // 201 HL1, HL2: `a` waits for its retry, and nothing sleeps for it while the run rests.
    let a = rig.stored("a").await;
    assert_eq!(a.status, StepStatus::WaitingForRetry);
    assert_eq!(a.retry_at, Some(at(36)));
    assert_eq!(rig.fx.clock.pending_sleeps(), 0);
    let before = mark(&rig);

    let run = resumed(resume_at(&rig, &engine, 10).await);
    launched_again(&rig, "b", 2).await;
    rig.fx.settle().await;

    // `a` was not written by the call and was not started.
    assert_eq!(
        events_since(&rig, before),
        names(&[
            "b waiting_for_retry",
            "run running",
            "ask b",
            "grant",
            "b running",
            "start b",
            "b running",
        ])
    );
    // One sleep is pending, the wait of `a`.
    assert_eq!(rig.fx.clock.pending_sleeps(), 1);
    assert_eq!(rig.stored("a").await.attempts.len(), 1);
    assert_eq!(rig.fx.count("a waiting_for_retry"), 1);

    rig.fx.clock.set(at(36));
    launched_again(&rig, "a", 2).await;
    assert_eq!(last_launch(&rig, "a").attempt, 2);

    rig.ends("a", 40, 0);
    rig.ends("b", 41, 0);

    run_ends(&rig, run, RunStatus::Success, None, None).await;
}

// ------------------------------------------------------------------ case 6

#[tokio::test(flavor = "local")]
async fn case_06_the_new_attempt_starts_whatever_the_budget_says() {
    let rig = Rig::accepted(RETRY1).await;
    let engine = rig.engine();
    let run = start_run(&engine).await;
    rig.launched("a").await;
    rig.ends("a", 5, 1);
    rig.fx.seen("a waiting_for_retry").await;
    rig.fx.clock.set(at(35));
    launched_again(&rig, "a", 2).await;
    rig.ends_without("a", 40, Wait::Exit0);
    assert_ended(ended(run).await, RunStatus::NeedsAttention);
    rig.fx.settle().await;
    let a = rig.stored("a").await;
    assert_eq!(a.status, StepStatus::Lost);
    assert_eq!(a.attempts.len(), 2);
    let before = mark(&rig);

    let run = resumed(resume_at(&rig, &engine, 50).await);
    launched_again(&rig, "a", 3).await;

    // The write of the resume, which is the second `a waiting_for_retry` of the case: its
    // `retry_at` is the end of the last attempt.
    let written = rig.written("a waiting_for_retry");
    let [_, of_the_resume] = written.as_slice() else {
        panic!("not two writes a waiting_for_retry: {:?}", rig.fx.names());
    };
    assert_eq!(of_the_resume.retry_at, Some(at(40)));
    assert_eq!(last_launch(&rig, "a").attempt, 3);
    assert_eq!(rig.stored("a").await.attempts.len(), 3);

    rig.ends("a", 60, 1);

    run_ends(&rig, run, RunStatus::Failed, None, None).await;
    assert_eq!(
        events_since(&rig, before),
        names(&[
            "a waiting_for_retry",
            "run running",
            "a running",
            "start a",
            "a running",
            "a failed",
            "run failed",
        ])
    );
    let a = rig.stored("a").await;
    assert_eq!(a.status, StepStatus::Failed);
    assert_eq!(a.attempts.len(), 3);
    assert_eq!(a.retry_at, None);
}

// ------------------------------------------------------------------ case 7

#[tokio::test(flavor = "local")]
async fn case_07_a_failed_step_beside_the_lost_one() {
    let rig = Rig::accepted(FAILB).await;
    let engine = rig.engine();
    let run = start_run(&engine).await;
    rig.launched("a").await;
    rig.launched("c").await;
    rig.ends("c", 4, 1);
    rig.fx.seen("d not_run").await;
    rig.ends_without("a", 5, Wait::Exit0);
    assert_ended(ended(run).await, RunStatus::NeedsAttention);
    rig.fx.settle().await;
    let before = mark(&rig);

    let run = resumed(resume_at(&rig, &engine, 10).await);
    launched_again(&rig, "a", 2).await;
    rig.ends("a", 20, 0);
    rig.launched("b").await;
    rig.ends("b", 30, 0);

    run_ends(&rig, run, RunStatus::Failed, None, None).await;
    assert_eq!(
        events_since(&rig, before),
        names(&[
            "a waiting_for_retry",
            "run running",
            "a running",
            "start a",
            "a running",
            "a success",
            "b running",
            "start b",
            "b running",
            "b success",
            "run failed",
        ])
    );
    let c = rig.stored("c").await;
    assert_eq!(c.status, StepStatus::Failed);
    assert_eq!(c.attempts.len(), 1);
    assert_eq!(rig.launches("c").len(), 1);
    assert_eq!(rig.stored("d").await.status, StepStatus::NotRun);
    assert_eq!(rig.launches("d").len(), 0);
}
