//! The cases 14 to 25: runs that are not resumed. In every case the test gives the runtime
//! 32 turns after the answer before it compares the list.

use pero_contracts::ContentHash;
use pero_contracts::api::RunRef;
use pero_contracts::state::{RunState, RunStatus, StepStatus};
use pero_engine::{AdoptError, Adoption, ResumeError, StartedRun};

use crate::adopt_kit::{HOOKS, key_of, new_run, p1, p2, q, remove_file, write_file};
use crate::cancel_kit::{
    Cancelling, Rig, Wait, adopt_of, adopted, asked, assert_ended, ended, requested, start_run,
};
use crate::kit::{
    end_answers, events_since, launched_again, mark, read_file, refusal, rests_after_loss,
    resume_at, resume_of, resumed, rsm, run_ends,
};
use crate::support::{CHAIN, Event, HEAD, ONE, PAR, at, names, rid_ref, run_state, space};

/// The status of an answer that the case expects to be `Err(NotWaiting { status, .. })`.
fn not_waiting(answer: Result<StartedRun, ResumeError>) -> RunStatus {
    match refusal(answer) {
        ResumeError::NotWaiting { status, .. } => status,
        other => panic!("resume did not answer Err(NotWaiting): {other:?}"),
    }
}

/// The address of the run `RID` of `other/w`.
pub fn other_ref() -> RunRef {
    RunRef {
        space: space("other"),
        ..rid_ref()
    }
}

/// Seeded as case 5 of 203: the documents of a run of ONE with the space `other`, which the
/// configuration of the fixture does not have, in the run state and in the context; then
/// `a: lost(5, P1)`; then this run state, with the space `other`.
pub async fn a_run_of_another_space(rig: &Rig, state: RunState) {
    let mut new = new_run(ONE);
    new.state.space = space("other");
    new.context.space = space("other");
    let written = RunState {
        space: space("other"),
        ..state
    };
    rig.seed_with(&new, &[rig.lost_with("a", 5, &p1())], &[written])
        .await;
}

// ------------------------------------------------------------------ case 14

#[tokio::test(flavor = "local")]
async fn case_14_a_a_run_that_runs() {
    let rig = Rig::accepted(CHAIN).await;
    let engine = rig.engine();
    let _run = start_run(&engine).await;
    rig.launched("a").await;
    let events = rig.fx.names();

    let answer = resume_at(&rig, &engine, 3).await;
    rig.fx.settle().await;

    assert_eq!(not_waiting(answer), RunStatus::Running);
    assert_eq!(rig.fx.names(), events);
}

#[tokio::test(flavor = "local")]
async fn case_14_b_a_run_that_is_queued() {
    let rig = Rig::accepted(CHAIN).await;
    let engine = rig.engine().with_gate(rig.gate_by_hand());
    let _run = start_run(&engine).await;
    rig.fx.seen("ask run").await;
    let events = rig.fx.names();

    let answer = resume_at(&rig, &engine, 3).await;
    rig.fx.settle().await;

    assert_eq!(not_waiting(answer), RunStatus::Queued);
    assert_eq!(rig.fx.names(), events);
}

#[tokio::test(flavor = "local")]
async fn case_14_c_a_run_that_reads_running_on_disk() {
    let rig = Rig::bare();
    rig.seed(CHAIN, RunStatus::Running, &[rig.lost_with("a", 5, &p1())])
        .await;
    let engine = rig.engine();

    let answer = resume_at(&rig, &engine, 100).await;
    rig.fx.settle().await;

    assert_eq!(not_waiting(answer), RunStatus::Running);
    assert_eq!(rig.fx.names(), names(&[]));
    assert_eq!(rig.launcher.all_questions(), 0);

    let run = adopted(rig.adopt_at(&engine, 101).await);
    assert_ended(ended(run).await, RunStatus::NeedsAttention);
}

// ------------------------------------------------------------------ case 15

/// `resume` at T0 + 50 s of a run that is finished: `Err(NotWaiting)` with this status, no
/// event was added, and the stored state is unchanged.
async fn a_finished_run_is_not_resumed(rig: &Rig, engine: &Cancelling, status: RunStatus) {
    let stored = rig.fx.stored_run(&rid_ref()).await;
    let steps = rig.fx.stored_steps(&rid_ref()).await;
    let events = rig.fx.names();

    let answer = resume_at(rig, engine, 50).await;
    rig.fx.settle().await;

    assert_eq!(not_waiting(answer), status);
    assert_eq!(rig.fx.names(), events);
    assert_eq!(rig.fx.stored_run(&rid_ref()).await, stored);
    assert_eq!(rig.fx.stored_steps(&rid_ref()).await, steps);
}

#[tokio::test(flavor = "local")]
async fn case_15_a_a_run_that_succeeded() {
    let rig = Rig::accepted(ONE).await;
    let engine = rig.engine();
    let run = start_run(&engine).await;
    rig.launched("a").await;
    rig.ends("a", 5, 0);
    assert_ended(ended(run).await, RunStatus::Success);

    a_finished_run_is_not_resumed(&rig, &engine, RunStatus::Success).await;
}

#[tokio::test(flavor = "local")]
async fn case_15_b_a_run_that_failed() {
    let rig = Rig::accepted(CHAIN).await;
    let engine = rig.engine();
    let run = start_run(&engine).await;
    rig.launched("a").await;
    rig.ends("a", 5, 1);
    assert_ended(ended(run).await, RunStatus::Failed);

    a_finished_run_is_not_resumed(&rig, &engine, RunStatus::Failed).await;
}

#[tokio::test(flavor = "local")]
async fn case_15_c_a_run_that_was_cancelled() {
    let rig = Rig::accepted(CHAIN).await;
    let engine = rig.engine();
    let run = start_run(&engine).await;
    rig.launched("a").await;
    asked(rig.cancel_at(&engine, 10).await);
    rig.stopped("a", 20).await;
    rig.ends_cancelled(run, &[10]).await;

    a_finished_run_is_not_resumed(&rig, &engine, RunStatus::Cancelled).await;
}

// ------------------------------------------------------------------ case 16

#[tokio::test(flavor = "local")]
async fn case_16_a_a_run_that_is_not_known() {
    let rig = Rig::bare();
    let engine = rig.engine();

    for call in 1..=2 {
        let answer = resume_at(&rig, &engine, 10).await;
        assert!(
            matches!(answer, Err(ResumeError::NotFound { .. })),
            "the answer {call} is {answer:?}"
        );
    }
    rig.fx.settle().await;
    assert_eq!(rig.fx.names(), names(&[]));
}

#[tokio::test(flavor = "local")]
async fn case_16_b_a_marker_that_a_creation_left() {
    let rig = Rig::bare();
    // As case 6 of 204: the marker is there without a run.
    rig.seed(ONE, RunStatus::Queued, &[]).await;
    remove_file(&rig.run_json(&rid_ref()));
    assert_eq!(rig.fx.active().await, vec![rid_ref()]);
    let engine = rig.engine();

    let answer = resume_of(&engine, &rid_ref()).await;
    rig.fx.settle().await;

    assert!(
        matches!(answer, Err(ResumeError::NotFound { .. })),
        "{answer:?}"
    );
    // The store removes such a marker when it is asked to take the run.
    assert_eq!(rig.fx.active().await, Vec::<RunRef>::new());
}

// ------------------------------------------------------------------ case 17

#[tokio::test(flavor = "local")]
async fn case_17_during_the_attention_close() {
    let rig = Rig::accepted(HOOKS).await;
    let engine = rig.engine();
    let run = start_run(&engine).await;
    rig.launched("a").await;
    rig.ends_without("a", 5, Wait::Exit0);
    rig.launched("on_failure.0").await;
    let events = rig.fx.names();

    let answer = resume_at(&rig, &engine, 6).await;
    rig.fx.settle().await;

    assert!(
        matches!(answer, Err(ResumeError::NotAtRest { .. })),
        "{answer:?}"
    );
    assert_eq!(rig.fx.names(), events);
    assert_eq!(rig.launcher.all_questions(), 0);
    assert_eq!(rig.fx.stored_run(&rid_ref()).await.requests, Vec::new());

    rig.ends("on_failure.0", 7, 0);
    assert_ended(ended(run).await, RunStatus::NeedsAttention);

    resumed(resume_at(&rig, &engine, 8).await);
    launched_again(&rig, "a", 2).await;
}

// ------------------------------------------------------------------ case 18

#[tokio::test(flavor = "local")]
async fn case_18_while_another_step_still_runs() {
    let rig = Rig::accepted(PAR).await;
    let engine = rig.engine().with_gate(rig.gate_at_once());
    let run = start_run(&engine).await;
    rig.launched("a").await;
    rig.launched("b").await;
    rig.launched("c").await;
    rig.ends_without("a", 5, Wait::Exit0);
    rig.fx.seen("run needs_attention").await;
    let events = rig.fx.names();

    let answer = resume_at(&rig, &engine, 6).await;
    rig.fx.settle().await;

    assert!(
        matches!(answer, Err(ResumeError::NotAtRest { .. })),
        "{answer:?}"
    );
    assert_eq!(rig.fx.names(), events);
    assert_eq!(rig.launcher.all_questions(), 0);

    rig.ends("b", 7, 0);
    rig.ends("c", 8, 0);
    assert_ended(ended(run).await, RunStatus::NeedsAttention);
    rig.fx.settle().await;
    let before = mark(&rig);

    let run = resumed(resume_at(&rig, &engine, 10).await);
    launched_again(&rig, "a", 2).await;
    rig.ends("a", 20, 0);

    end_answers(&rig, run, RunStatus::Success).await;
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
            "run success",
            "drop run",
        ])
    );
    assert_eq!(rig.fx.count("ask run"), 1);
}

// ------------------------------------------------------------------ case 19

/// Fails unless the answer is `Ok(Adoption::Finished(failed))`.
fn assert_finished_failed(answer: Result<Adoption, AdoptError>) {
    match answer {
        Ok(Adoption::Finished(status)) => assert_eq!(status, RunStatus::Failed),
        other => panic!("adopt did not answer Ok(Finished): {other:?}"),
    }
}

#[tokio::test(flavor = "local")]
async fn case_19_a_a_finished_run_that_kept_its_marker() {
    let rig = Rig::bare();
    rig.seed(CHAIN, RunStatus::Running, &[rig.failed("a", 5)])
        .await;
    rig.replace_run_json(&run_state(RunStatus::Failed, Some(at(9))));
    assert_eq!(rig.fx.active().await, vec![rid_ref()]);
    let engine = rig.engine();

    let answer = resume_at(&rig, &engine, 100).await;
    rig.fx.settle().await;

    assert_eq!(not_waiting(answer), RunStatus::Failed);
    assert_eq!(rig.fx.names(), names(&[]));
    assert_eq!(rig.fx.active().await, vec![rid_ref()]);

    assert_finished_failed(adopt_of(&engine, &rid_ref()).await);
    assert_eq!(rig.fx.names(), names(&["run failed"]));
    assert_eq!(rig.fx.active().await, Vec::<RunRef>::new());
}

#[tokio::test(flavor = "local")]
async fn case_19_b_a_resting_run_whose_state_was_replaced_by_a_finished_one() {
    let rig = Rig::accepted(CHAIN).await;
    let engine = rig.engine().with_gate(rig.gate_at_once());
    rests_after_loss(&rig, &engine, "a", 5, &[]).await;
    rig.replace_run_json(&run_state(RunStatus::Failed, Some(at(9))));
    let before = mark(&rig);

    let answer = resume_at(&rig, &engine, 10).await;
    rig.fx.settle().await;

    assert_eq!(not_waiting(answer), RunStatus::Failed);
    // The one event that was added: the permit of a run that is finished is not kept.
    assert_eq!(events_since(&rig, before), names(&["drop run"]));
    assert_eq!(rig.fx.active().await, vec![rid_ref()]);

    // Not `Err(Held)`.
    assert_finished_failed(adopt_of(&engine, &rid_ref()).await);
}

// ------------------------------------------------------------------ case 20

/// Seeded: CHAIN; the run `failed`, so that the seeding store removed the marker;
/// `a: lost(5, P1)`; then `run.json` replaced by the bytes of this state.
async fn needs_attention_without_a_marker(rig: &Rig, replaced: &RunState) {
    rig.seed_with(
        &new_run(CHAIN),
        &[rig.lost_with("a", 5, &p1())],
        &[run_state(RunStatus::Failed, Some(at(9)))],
    )
    .await;
    assert_eq!(rig.fx.active().await, Vec::<RunRef>::new());
    rig.replace_run_json(replaced);
}

#[tokio::test(flavor = "local")]
async fn case_20_a_a_run_that_needs_attention_and_has_no_marker() {
    let rig = Rig::bare();
    needs_attention_without_a_marker(&rig, &run_state(RunStatus::NeedsAttention, None)).await;
    let engine = rig.engine();

    let answer = resume_at(&rig, &engine, 100).await;
    rig.fx.settle().await;

    assert!(
        matches!(answer, Err(ResumeError::NotActive { .. })),
        "{answer:?}"
    );
    assert_eq!(rig.fx.names(), names(&[]));
    assert_eq!(rig.launcher.all_questions(), 0);
    assert_eq!(rig.fx.active().await, Vec::<RunRef>::new());
}

#[tokio::test(flavor = "local")]
async fn case_20_b_the_cancel_request_comes_before_the_marker() {
    let rig = Rig::bare();
    let state = requested(run_state(RunStatus::NeedsAttention, None), &[7]);
    needs_attention_without_a_marker(&rig, &state).await;
    let engine = rig.engine();

    let answer = resume_at(&rig, &engine, 100).await;
    rig.fx.settle().await;

    assert!(
        matches!(answer, Err(ResumeError::CancelRequested { .. })),
        "{answer:?}"
    );
    assert_eq!(rig.fx.names(), names(&[]));
    assert_eq!(rig.launcher.all_questions(), 0);
    assert_eq!(rig.fx.active().await, Vec::<RunRef>::new());
}

// ------------------------------------------------------------------ case 21

#[tokio::test(flavor = "local")]
async fn case_21_a_space_that_is_not_configured() {
    let rig = Rig::bare();
    a_run_of_another_space(&rig, run_state(RunStatus::NeedsAttention, None)).await;
    let engine = rig.engine();

    rig.fx.clock.set(at(100));
    for call in 1..=2 {
        let answer = resume_of(&engine, &other_ref()).await;
        assert!(
            matches!(answer, Err(ResumeError::UnknownSpace { .. })),
            "the answer {call} is {answer:?}"
        );
    }
    rig.fx.settle().await;
    assert_eq!(rig.fx.names(), names(&[]));
    assert_eq!(rig.launcher.all_questions(), 0);
    assert_eq!(rig.fx.active().await, vec![other_ref()]);
}

// ------------------------------------------------------------------ case 22

/// `resume` at T0 + 100 s of a run whose documents cannot be taken up: the answer is an
/// error that `expected` accepts, the list of events is empty, no question was asked, and
/// `active_runs` is `[RID]`.
async fn refused_for_its_documents(
    rig: &Rig,
    engine: &Cancelling,
    expected: impl Fn(&ResumeError) -> bool,
) {
    let error = refusal(resume_at(rig, engine, 100).await);
    rig.fx.settle().await;
    assert!(expected(&error), "{error:?}");
    assert_eq!(rig.fx.names(), names(&[]));
    assert_eq!(rig.launcher.all_questions(), 0);
    assert_eq!(rig.fx.active().await, vec![rid_ref()]);
}

/// Seeded: ONE; the run `needs_attention`; `a: lost(5, P1)`.
async fn one_lost_step(rig: &Rig) {
    rig.seed(
        ONE,
        RunStatus::NeedsAttention,
        &[rig.lost_with("a", 5, &p1())],
    )
    .await;
}

#[tokio::test(flavor = "local")]
async fn case_22_a_a_run_without_its_context_and_then_without_its_run_state() {
    let rig = Rig::bare();
    one_lost_step(&rig).await;
    remove_file(&rig.fx.run_files().context_file);
    let engine = rig.engine();

    refused_for_its_documents(&rig, &engine, |error| {
        matches!(error, ResumeError::NoContext { .. })
    })
    .await;

    remove_file(&rig.run_json(&rid_ref()));
    refused_for_its_documents(&rig, &engine, |error| {
        matches!(error, ResumeError::NoRunState { .. })
    })
    .await;
    // Not `Held`: the run is not in the list.
    let answer = adopt_of(&engine, &rid_ref()).await;
    assert!(
        matches!(answer, Err(AdoptError::NoRunState { .. })),
        "{answer:?}"
    );
    assert_eq!(rig.fx.active().await, vec![rid_ref()]);
}

#[tokio::test(flavor = "local")]
async fn case_22_b_a_run_state_that_does_not_read() {
    let rig = Rig::bare();
    one_lost_step(&rig).await;
    write_file(&rig.run_json(&rid_ref()), b"");
    let engine = rig.engine();

    refused_for_its_documents(&rig, &engine, |error| {
        matches!(error, ResumeError::Read { .. })
    })
    .await;
}

#[tokio::test(flavor = "local")]
async fn case_22_c_a_workflow_copy_that_does_not_pass_the_check() {
    let rig = Rig::bare();
    // As case 6 of 203: the bytes `HEAD` + `steps: 7` with their hash in the context, and no
    // step state.
    let bytes = format!("{HEAD}steps: 7\n").into_bytes();
    let mut new = new_run(ONE);
    new.context.workflow_hash = ContentHash::of(&bytes);
    new.workflow = bytes;
    new.steps = Vec::new();
    rig.seed_with(&new, &[], &[run_state(RunStatus::NeedsAttention, None)])
        .await;
    let engine = rig.engine();

    refused_for_its_documents(&rig, &engine, |error| {
        matches!(error, ResumeError::Workflow { .. })
    })
    .await;
}

#[tokio::test(flavor = "local")]
async fn case_22_d_a_step_state_that_cannot_be_taken_up() {
    let rig = Rig::bare();
    // The states of 204 case 46: `a: open(P1)`, `b` with the status `running` and no
    // attempt, `c: lost(5, P2)`.
    rig.seed(PAR, RunStatus::NeedsAttention, &rig.unusable())
        .await;
    let engine = rig.engine();

    refused_for_its_documents(
        &rig,
        &engine,
        |error| matches!(error, ResumeError::StepState { step, .. } if *step == key_of("b")),
    )
    .await;
}

#[tokio::test(flavor = "local")]
async fn case_22_e_a_step_state_that_does_not_read() {
    let rig = Rig::bare();
    one_lost_step(&rig).await;
    write_file(&rig.state_file("a"), b"");
    let engine = rig.engine();

    refused_for_its_documents(&rig, &engine, |error| {
        matches!(error, ResumeError::Read { .. })
    })
    .await;
}

// ------------------------------------------------------------------ case 23

#[tokio::test(flavor = "local")]
async fn case_23_a_run_that_rested_rests_again_after_a_refusal() {
    let rig = Rig::accepted(CHAIN).await;
    let engine = rig.engine().with_gate(rig.gate_at_once());
    rests_after_loss(&rig, &engine, "a", 5, &[]).await;
    let events = rig.fx.names();
    let questions = rig.launcher.all_questions();

    // (i) The context file is removed, its bytes kept.
    let context_file = rig.fx.run_files().context_file;
    let context_bytes = read_file(&context_file);
    remove_file(&context_file);
    let first = resume_at(&rig, &engine, 10).await;
    rig.fx.settle().await;
    assert!(
        matches!(first, Err(ResumeError::NoContext { .. })),
        "{first:?}"
    );
    let held = adopt_of(&engine, &rid_ref()).await;
    assert!(matches!(held, Err(AdoptError::Held { .. })), "{held:?}");
    write_file(&context_file, &context_bytes);

    // (ii) The workflow copy is replaced: the store finds that it has not the hash of the
    // context.
    let copy = rig.workflow_copy();
    let copy_bytes = read_file(&copy);
    write_file(&copy, format!("{HEAD}steps: 7\n").as_bytes());
    let second = resume_at(&rig, &engine, 11).await;
    rig.fx.settle().await;
    assert!(
        matches!(second, Err(ResumeError::Read { .. })),
        "{second:?}"
    );
    write_file(&copy, &copy_bytes);

    // (iii) The state of `b` is replaced by an empty file.
    let state_file = rig.state_file("b");
    let state_bytes = read_file(&state_file);
    write_file(&state_file, b"");
    let third = resume_at(&rig, &engine, 12).await;
    rig.fx.settle().await;
    assert!(matches!(third, Err(ResumeError::Read { .. })), "{third:?}");
    write_file(&state_file, &state_bytes);

    // After the three: no event was added, so no `drop run`, and no question was asked.
    assert_eq!(rig.fx.names(), events);
    assert_eq!(rig.fx.count("drop run"), 0);
    assert_eq!(rig.launcher.all_questions(), questions);
    assert_eq!(questions, 0);

    // (iv)
    let run = resumed(resume_at(&rig, &engine, 20).await);
    launched_again(&rig, "a", 2).await;
    rig.ends("a", 30, 0);
    rig.launched("b").await;
    rig.ends("b", 31, 0);
    rig.launched("c").await;
    rig.ends("c", 32, 0);

    run_ends(&rig, run, RunStatus::Success, None, Some(&[rsm(20)])).await;
    assert_eq!(rig.fx.count("ask run"), 1);
    assert_eq!(rig.fx.count("drop run"), 1);
}

// ------------------------------------------------------------------ case 24

#[tokio::test(flavor = "local")]
async fn case_24_the_store_refuses_the_write_of_the_run_state() {
    let rig = Rig::accepted(CHAIN).await;
    let engine = rig.engine().with_gate(rig.gate_at_once());
    rests_after_loss(&rig, &engine, "a", 5, &[]).await;
    rig.fx.store.fail_write("run running");
    let before = mark(&rig);

    let answer = resume_at(&rig, &engine, 10).await;
    rig.fx.settle().await;

    assert!(
        matches!(answer, Err(ResumeError::Write { .. })),
        "{answer:?}"
    );
    // The write of `a` and the refused write of the run state, and nothing follows.
    assert_eq!(
        events_since(&rig, before),
        names(&["a waiting_for_retry", "run running"])
    );
    let refused: Vec<bool> = rig.fx.events().iter().map(Event::failed).collect();
    assert_eq!(refused.iter().filter(|failed| **failed).count(), 1);
    assert_eq!(refused.last(), Some(&true));
    assert_eq!(rig.launches("a").len(), 1);
    let stored = rig.fx.stored_run(&rid_ref()).await;
    assert_eq!(stored.status, RunStatus::NeedsAttention);
    assert_eq!(stored.requests, Vec::new());
    let a = rig.stored("a").await;
    assert_eq!(a.status, StepStatus::WaitingForRetry);
    assert_eq!(a.retry_at, Some(at(5)));
    assert_eq!(rig.fx.count("drop run"), 0);
    let held = adopt_of(&engine, &rid_ref()).await;
    assert!(matches!(held, Err(AdoptError::Held { .. })), "{held:?}");
    let before = mark(&rig);

    let answer = resume_at(&rig, &engine, 20).await;
    let first = events_since(&rig, before).into_iter().next();
    let run = resumed(answer);
    assert_eq!(first.as_deref(), Some("run running"));
    launched_again(&rig, "a", 2).await;
    assert_eq!(rig.fx.count("a waiting_for_retry"), 1);
    assert_eq!(rig.launcher.questions(&q()), 1);

    rig.ends("a", 30, 0);
    rig.launched("b").await;
    rig.ends("b", 31, 0);
    rig.launched("c").await;
    rig.ends("c", 32, 0);

    run_ends(&rig, run, RunStatus::Success, None, Some(&[rsm(20)])).await;
    assert_eq!(rig.fx.count("ask run"), 1);
    assert_eq!(rig.fx.count("drop run"), 1);
}

// ------------------------------------------------------------------ case 25

#[tokio::test(flavor = "local")]
async fn case_25_the_store_refuses_the_write_of_a_step_state() {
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
    rig.fx.store.fail_write("b waiting_for_retry");

    let answer = resume_at(&rig, &engine, 100).await;
    rig.fx.settle().await;

    assert!(
        matches!(answer, Err(ResumeError::Write { .. })),
        "{answer:?}"
    );
    // No `run running` and no `ask run`.
    assert_eq!(
        rig.fx.names(),
        names(&["a waiting_for_retry", "b waiting_for_retry"])
    );
    let refused: Vec<bool> = rig.fx.events().iter().map(Event::failed).collect();
    assert_eq!(refused, vec![false, true]);
    assert_eq!(rig.stored("a").await.status, StepStatus::WaitingForRetry);
    assert_eq!(rig.stored("b").await.status, StepStatus::Lost);
    let stored = rig.fx.stored_run(&rid_ref()).await;
    assert_eq!(stored.status, RunStatus::NeedsAttention);
    assert_eq!(stored.requests, Vec::new());
    assert_eq!(rig.fx.active().await, vec![rid_ref()]);
    let before = mark(&rig);

    let answer = resume_at(&rig, &engine, 110).await;
    let first_two: Vec<String> = events_since(&rig, before).into_iter().take(2).collect();
    let run = resumed(answer);
    launched_again(&rig, "a", 1).await;
    launched_again(&rig, "b", 1).await;

    assert_eq!(first_two, names(&["b waiting_for_retry", "run running"]));
    assert_eq!(rig.launcher.questions(&p1()), 1);
    assert_eq!(rig.launcher.questions(&p2()), 2);
    // The refused write of `b` is the only other one of that name; `a` was written once.
    assert_eq!(rig.fx.count("a waiting_for_retry"), 1);

    rig.ends("a", 120, 0);
    rig.ends("b", 121, 0);

    run_ends(&rig, run, RunStatus::Success, None, Some(&[rsm(110)])).await;
}
