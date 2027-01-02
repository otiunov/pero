//! The unit cases of the resume (task 208): what the acceptance tests cannot reach from
//! outside. Each test names its case of `tasks/208-engine-resume/test-cases.md`; case 59
//! stands next to the rule (`run/tests.rs`). Three tests are there because the acceptance
//! test author asked for them (`notes.md` of the task): the calls of the store at every
//! refusal (fault F30), an adoption of a half-done resume that starts nothing (the second
//! half of fault F40), and the dropped call (fault F19, which is case 52).
//!
//! The store of the bench gives way where a test holds a call, so a test can stand between
//! two store calls of the engine. A test lets the other tasks of the runtime run with
//! `turns`, which waits for no time.

use std::rc::Rc;

use pero_contracts::api::RunRef;
use pero_contracts::state::{
    Actor, ProcessRef, RunRequest, RunRequestKind, RunState, RunStatus, StateFile, StepState,
    StepStatus,
};
use pero_contracts::{ContentHash, RunId, SpaceName};
use pero_state::{
    FileStore, ListRunsError, NewRun, ReadStateError, RunPage, RunQuery, RunScope, RunStore,
    StorageError, Take, UnlistedRun, UnlistedRunError, WriteStateError,
};

use super::broken::{RECORDER, record_the_log};
use super::closing::{ScriptHistory, cut_page, page, summary};
use super::support::{
    Alive, Bench, Gated, HEAD, TestGate, at, context_of, demo, key, names, rid, run_of, start, t0,
    w,
};
use crate::attempt::{open, record_lost};
use crate::held::Found;
use crate::notify::{LookAhead, look_ahead};
use crate::resume::written_back;
use crate::{
    AdoptError, Adoption, Cancel, CheckRequest, CheckVerdict, DETAIL_NO_RESULT, NOTIFY_LOOK_BACK,
    ResultChecker, ResumeError,
};

/// One step.
const ONE: &str = "steps:\n  - {id: a, run: echo a}\n";
/// Two steps that need nothing.
const PAIR: &str = "steps:\n  - {id: a, run: echo a}\n  - {id: b, run: echo b}\n";
/// One step and a step that needs it.
const CHAIN: &str = "steps:\n  - {id: a, run: echo a}\n  - {id: b, run: echo b, needs: [a]}\n";
/// One step and one command for each event of the notification.
const NOTE: &str = "steps:\n  - {id: a, run: echo a}\nnotify:\n  failed:\n    - {run: echo nf}\n  recovered:\n    - {run: echo nr}\n";

/// A later run of the workflow than the run of the tests, and a still later one.
const LATER_1: &str = "2026-12-25T04-00-00Z_0007";
const LATER_2: &str = "2026-12-25T05-00-00Z_0007";
/// An earlier run of the workflow.
const EARLIER: &str = "2026-12-25T02-00-00Z_0007";

fn bob() -> Actor {
    Actor::User {
        name: "bob".to_owned(),
    }
}

/// The request that a resume by `by` at T0 + `secs` seconds records.
fn resumed(by: Actor, secs: u64) -> RunRequest {
    RunRequest {
        kind: RunRequestKind::Resume,
        by,
        at: at(secs),
    }
}

/// Lets every task of the runtime that can run do so, several times over. No time passes.
async fn turns() {
    for _ in 0..32 {
        tokio::task::yield_now().await;
    }
}

fn step(run: &RunRef, id: &str, status: StepStatus) -> StepState {
    StepState {
        format: StepState::FORMAT,
        run_id: run.run_id.clone(),
        step: key(id),
        status,
        not_run: None,
        reused_from: None,
        retry_at: None,
        invocation: None,
        attempts: Vec::new(),
    }
}

/// A step whose one attempt was lost at T0 + `secs` seconds, with a process of this id.
fn lost(run: &RunRef, id: &str, secs: u64, pid: u32) -> StepState {
    let mut state = step(run, id, StepStatus::Lost);
    let mut attempt = open(1, t0());
    record_lost(&mut attempt, at(secs), DETAIL_NO_RESULT.to_owned());
    attempt.process = Some(ProcessRef {
        pid,
        start: "stand-in".to_owned(),
    });
    state.attempts.push(attempt);
    state
}

/// A run as an earlier daemon left it: created and written through a store value of its
/// own, which is dropped, so the store of the bench does not own the run. `text` is its
/// workflow copy. A finished status takes the marker away, as the store does.
async fn seed(
    bench: &Bench,
    run: &RunRef,
    text: &str,
    status: RunStatus,
    requests: Vec<RunRequest>,
    steps: Vec<StepState>,
) {
    let mut state = RunState {
        format: RunState::FORMAT,
        run_id: run.run_id.clone(),
        space: run.space.clone(),
        workflow: run.workflow.clone(),
        status: RunStatus::Queued,
        started_at: t0(),
        ended_at: None,
        requests: Vec::new(),
    };
    let mut context = context_of(run);
    context.workflow_hash = ContentHash::of(text.as_bytes());
    let seeding = FileStore::new(format!("{}/data", bench.root)).unwrap();
    let new = NewRun {
        state: state.clone(),
        context,
        workflow: text.as_bytes().to_vec(),
        steps: steps
            .iter()
            .map(|state| step(run, &state.step.to_string(), StepStatus::Waiting))
            .collect(),
    };
    seeding.create_run(&new).await.unwrap();
    for state in &steps {
        seeding.write_step_state(run, state).await.unwrap();
    }
    state.status = status;
    state.requests = requests;
    if matches!(
        status,
        RunStatus::Success | RunStatus::Failed | RunStatus::Cancelled
    ) {
        state.ended_at = Some(at(9));
    }
    seeding.write_run_state(&state).await.unwrap();
}

/// The run of the tests as it needs attention on disk, with `a` of `ONE` lost.
async fn seed_lost(bench: &Bench) {
    let text = format!("{HEAD}{ONE}");
    let steps = vec![lost(&rid(), "a", 5, 2_000_000_208)];
    seed(
        bench,
        &rid(),
        &text,
        RunStatus::NeedsAttention,
        Vec::new(),
        steps,
    )
    .await;
}

/// Starts the run of the tests on an engine with the gate of the bench, loses `a` at
/// T0 + 5 s and waits until the run rests. The wrapper of the lost attempt is gone.
async fn rests(bench: &Bench, gate: &Rc<TestGate>, engine: &Gated) {
    let run = engine.start_run(start()).await.unwrap();
    gate.grant("run");
    gate.grant("a");
    bench.events.seen_times("a running", 2).await;
    bench.clock.set(at(5));
    bench.launcher.end_without("a");
    assert_eq!(run.end().await.unwrap(), RunStatus::NeedsAttention);
    assert!(matches!(engine.held.find(&rid()), Found::Resting));
    bench.launcher.alive(Alive::No);
    bench.store.all.borrow_mut().clear();
}

async fn requests(bench: &Bench, run: &RunRef) -> Vec<RunRequest> {
    bench.files.run_state(run).await.unwrap().unwrap().requests
}

// ---------------------------------------------------------------------- a call that is dropped

/// Case 52 (DR1, decision D10; fault F19): a call that was polled and is held in its read
/// of the context is dropped. The run stays in the list and keeps its run permit; when the
/// read is released, the writes are made, the run is driven and the gate is asked for `a`.
#[tokio::test(flavor = "local")]
async fn case_52_a_call_that_is_dropped_runs_to_its_end() {
    let bench = Bench::new(ONE).await;
    let gate = bench.gate();
    let engine = bench.gated(&gate);
    rests(&bench, &gate, &engine).await;
    bench.store.hold("run_context");
    bench.clock.set(at(10));

    let call = {
        let engine = engine.clone();
        tokio::task::spawn_local(async move { engine.resume(&rid(), bob()).await })
    };
    bench.events.seen("hold run_context").await;
    // The future of the call is dropped here: the task that awaited it is ended.
    call.abort();
    assert!(call.await.unwrap_err().is_cancelled());
    turns().await;

    assert!(matches!(engine.held.find(&rid()), Found::TakingUp));
    assert_eq!(bench.events.count("drop run"), 0);
    assert_eq!(
        bench.events.after("run needs_attention"),
        names(&["hold run_context"])
    );

    bench.store.release("run_context");
    bench.events.seen_times("ask a", 2).await;
    assert_eq!(
        bench.events.after("run needs_attention"),
        names(&[
            "hold run_context",
            "a waiting_for_retry",
            "run running",
            "ask a",
        ])
    );
    assert!(matches!(engine.held.find(&rid()), Found::Driven(_)));
    assert_eq!(requests(&bench, &rid()).await, [resumed(bob(), 10)]);
    assert_eq!(bench.events.count("ask run"), 1);

    // The run that nobody holds a handle of goes on to its end.
    gate.grant("a");
    bench.events.seen_times("a running", 4).await;
    bench.launcher.end("a", 0);
    bench.events.seen("run success").await;
    turns().await;
    assert_eq!(bench.events.count("drop run"), 1);
    assert!(!engine.held.holds(&rid()));
}

/// Case 52, second form (DR1, RE7): a dropped call that is refused lets the run rest
/// again, with its permit.
#[tokio::test(flavor = "local")]
async fn case_52_a_dropped_call_that_is_refused_lets_the_run_rest_again() {
    let bench = Bench::new(ONE).await;
    let gate = bench.gate();
    let engine = bench.gated(&gate);
    rests(&bench, &gate, &engine).await;
    bench.launcher.alive(Alive::Yes);
    bench.store.hold("run_context");

    let call = {
        let engine = engine.clone();
        tokio::task::spawn_local(async move { engine.resume(&rid(), bob()).await })
    };
    bench.events.seen("hold run_context").await;
    call.abort();
    assert!(call.await.unwrap_err().is_cancelled());
    bench.store.release("run_context");
    turns().await;

    assert!(matches!(engine.held.find(&rid()), Found::Resting));
    assert_eq!(bench.events.count("drop run"), 0);
    assert_eq!(
        bench.events.after("run needs_attention"),
        names(&["hold run_context"])
    );
    assert_eq!(bench.launcher.questions.borrow().len(), 1);
}

/// Case 52, last form (DR2): a future of `resume` that was never polled did nothing.
#[tokio::test(flavor = "local")]
async fn case_52_a_call_that_was_never_polled_did_nothing() {
    let bench = Bench::new(ONE).await;
    let gate = bench.gate();
    let engine = bench.gated(&gate);
    rests(&bench, &gate, &engine).await;
    let before = bench.events.names();

    let run = rid();
    let call = engine.resume(&run, bob());
    drop(call);
    turns().await;

    assert!(bench.store.all.borrow().is_empty());
    assert!(bench.launcher.questions.borrow().is_empty());
    assert_eq!(bench.events.names(), before);
    assert!(matches!(engine.held.find(&rid()), Found::Resting));
}

// ---------------------------------------------------------------------- calls that meet

/// Case 53 (a) (RE2, RC5): the first resume is held in a read, and the second does not
/// answer. When the first has answered `Ok`, the second answers `NotWaiting` with
/// `running`, and the state holds one request.
#[tokio::test(flavor = "local")]
async fn case_53_a_of_two_resumes_at_once_the_second_finds_the_run_running() {
    let bench = Bench::new(ONE).await;
    let gate = bench.gate();
    let engine = bench.gated(&gate);
    rests(&bench, &gate, &engine).await;
    bench.store.hold("run_context");
    bench.clock.set(at(10));
    let first = {
        let engine = engine.clone();
        tokio::task::spawn_local(async move { engine.resume(&rid(), bob()).await })
    };
    bench.events.seen("hold run_context").await;

    let second = {
        let engine = engine.clone();
        tokio::task::spawn_local(async move { engine.resume(&rid(), Actor::Daemon).await })
    };
    turns().await;
    assert!(!first.is_finished());
    assert!(!second.is_finished());

    bench.store.release("run_context");
    let first = first.await.unwrap().unwrap();
    assert_eq!(first.summary().status, RunStatus::Running);
    let second = second.await.unwrap();
    assert!(
        matches!(
            &second,
            Err(ResumeError::NotWaiting { run, status: RunStatus::Running }) if *run == rid()
        ),
        "{second:?}"
    );
    assert_eq!(requests(&bench, &rid()).await, [resumed(bob(), 10)]);
    // The second call read nothing: the run was taken once.
    let all = bench.store.all.borrow();
    let takes = all.iter().filter(|call| *call == "take_run").count();
    assert_eq!(takes, 1, "{all:?}");
    let reads = all.iter().filter(|call| *call == "run_state").count();
    assert_eq!(reads, 1, "{all:?}");
}

/// Case 53 (b) (RE2, RC5, assumption A13): the store refuses the write of the run state of
/// the first resume, which answers `Write`. The second takes the run up itself and answers
/// `Ok`; it answers no error for the moment at which it found the run being taken up.
#[tokio::test(flavor = "local")]
async fn case_53_b_the_second_resume_takes_the_run_up_after_a_first_that_was_refused() {
    let bench = Bench::new(ONE).await;
    let gate = bench.gate();
    let engine = bench.gated(&gate);
    rests(&bench, &gate, &engine).await;
    bench.store.hold("run_context");
    bench.store.refuse("run running");
    bench.clock.set(at(10));
    let first = {
        let engine = engine.clone();
        tokio::task::spawn_local(async move { engine.resume(&rid(), bob()).await })
    };
    bench.events.seen("hold run_context").await;

    let second = {
        let engine = engine.clone();
        tokio::task::spawn_local(async move { engine.resume(&rid(), Actor::Daemon).await })
    };
    turns().await;
    assert!(!second.is_finished());

    bench.store.release("run_context");
    let first = first.await.unwrap();
    assert!(
        matches!(&first, Err(ResumeError::Write { run, .. }) if *run == rid()),
        "{first:?}"
    );
    let second = second.await.unwrap().unwrap();
    assert_eq!(second.summary().status, RunStatus::Running);
    assert_eq!(requests(&bench, &rid()).await, [resumed(Actor::Daemon, 10)]);
    // The step was written back once, by the first call, and asked about once.
    assert_eq!(bench.events.count("a waiting_for_retry"), 1);
    assert_eq!(bench.launcher.questions.borrow().len(), 1);
    assert_eq!(bench.events.count("drop run"), 0);
    assert_eq!(bench.events.count("ask run"), 1);
}

/// Case 54 (a) (RE2, RC2, 204 CA4): a `cancel` arrives while a `resume` is held in a read,
/// and does not answer. When the resume has answered `Ok`, the cancel answers `Requested`
/// with the status `running`; the step that was written back becomes `failed`, and no step
/// permit is asked for.
#[tokio::test(flavor = "local")]
async fn case_54_a_cancel_that_arrives_during_a_resume_is_recorded_after_it() {
    let bench = Bench::new(ONE).await;
    let gate = bench.gate();
    let engine = bench.gated(&gate);
    rests(&bench, &gate, &engine).await;
    bench.store.hold("run_context");
    bench.clock.set(at(10));
    let resuming = {
        let engine = engine.clone();
        tokio::task::spawn_local(async move { engine.resume(&rid(), bob()).await })
    };
    bench.events.seen("hold run_context").await;

    let cancelling = {
        let engine = engine.clone();
        tokio::task::spawn_local(async move { engine.cancel(&rid(), Actor::Daemon).await })
    };
    turns().await;
    assert!(!resuming.is_finished());
    assert!(!cancelling.is_finished());

    bench.store.release("run_context");
    let run = resuming.await.unwrap().unwrap();
    assert!(!run.summary().cancel_requested);
    let answer = cancelling.await.unwrap().unwrap();
    let Cancel::Requested(summary) = &answer else {
        panic!("{answer:?}");
    };
    assert_eq!(summary.status, RunStatus::Running);
    assert!(summary.cancel_requested);
    assert_eq!(run.end().await.unwrap(), RunStatus::Cancelled);

    assert_eq!(
        bench.events.after("run needs_attention"),
        names(&[
            "hold run_context",
            "a waiting_for_retry",
            "run running",
            "run running",
            "a failed",
            "run cancelled",
            "drop run",
        ])
    );
    let a = bench.step("a").await;
    assert_eq!(a.status, StepStatus::Failed);
    assert_eq!(a.retry_at, None);
    assert_eq!(a.attempts.len(), 1);
    let kinds: Vec<RunRequestKind> = requests(&bench, &rid())
        .await
        .iter()
        .map(|request| request.kind)
        .collect();
    assert_eq!(kinds, [RunRequestKind::Resume, RunRequestKind::Cancel]);
    // D14: the old attempt was asked about once, by the resume, and never asked to stop.
    assert_eq!(bench.launcher.questions.borrow().len(), 1);
}

/// Case 54 (b) (RE2, RC3): a `resume` arrives while a `cancel` that takes a resting run up
/// is held in a read, and does not answer. When the cancel has answered, the resume
/// answers `CancelRequested`, and `a` stays `lost`.
#[tokio::test(flavor = "local")]
async fn case_54_b_resume_that_arrives_during_a_cancel_answers_cancel_requested() {
    let bench = Bench::new(ONE).await;
    let gate = bench.gate();
    let engine = bench.gated(&gate);
    rests(&bench, &gate, &engine).await;
    bench.store.hold("run_context");
    let cancelling = {
        let engine = engine.clone();
        tokio::task::spawn_local(async move { engine.cancel(&rid(), Actor::Daemon).await })
    };
    bench.events.seen("hold run_context").await;

    let resuming = {
        let engine = engine.clone();
        tokio::task::spawn_local(async move { engine.resume(&rid(), bob()).await })
    };
    turns().await;
    assert!(!resuming.is_finished());
    assert!(!cancelling.is_finished());

    bench.store.release("run_context");
    let answer = cancelling.await.unwrap().unwrap();
    let Cancel::Driven(started) = answer else {
        panic!("{answer:?}");
    };
    let refused = resuming.await.unwrap();
    assert!(
        matches!(&refused, Err(ResumeError::CancelRequested { run }) if *run == rid()),
        "{refused:?}"
    );
    assert_eq!(started.end().await.unwrap(), RunStatus::Cancelled);
    assert_eq!(bench.step("a").await.status, StepStatus::Lost);
    assert_eq!(bench.events.count("a waiting_for_retry"), 0);
    let recorded = requests(&bench, &rid()).await;
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].kind, RunRequestKind::Cancel);

    // RC3: afterwards the answer is `NotWaiting` with `cancelled`.
    let after = engine.resume(&rid(), bob()).await;
    assert!(
        matches!(
            &after,
            Err(ResumeError::NotWaiting {
                status: RunStatus::Cancelled,
                ..
            })
        ),
        "{after:?}"
    );
}

/// Case 55 (a) (RE2, RC6, RC7): an `adopt` of a run that needs attention on disk is held
/// in a read, and a `resume` does not answer. The resume is answered by what the adoption
/// left: `NotAtRest` while the adopted run task has not come to rest, and `Ok` when the run
/// rests.
#[tokio::test(flavor = "local")]
async fn case_55_a_resume_waits_for_an_adopt_and_is_answered_by_what_it_left() {
    let bench = Bench::new(ONE).await;
    seed_lost(&bench).await;
    bench.launcher.alive(Alive::No);
    let engine = bench.engine();
    bench.store.hold("run_state");
    let adopting = {
        let engine = engine.clone();
        tokio::task::spawn_local(async move { engine.adopt(&rid()).await })
    };
    bench.events.seen("hold run_state").await;

    let call = {
        let engine = engine.clone();
        tokio::task::spawn_local(async move { engine.resume(&rid(), bob()).await })
    };
    turns().await;
    assert!(!call.is_finished());
    assert!(!adopting.is_finished());
    assert_eq!(
        *bench.store.calls.borrow(),
        names(&["take_run", "run_state"])
    );

    bench.store.release("run_state");
    let adopted = adopting.await.unwrap();
    let Ok(Adoption::Driven(started)) = adopted else {
        panic!("{adopted:?}");
    };
    // The call looked at the list when the adoption had answered: the run task of the
    // adoption had not had a turn, so the run was driven and not at rest.
    let answer = call.await.unwrap();
    assert!(
        matches!(&answer, Err(ResumeError::NotAtRest { run }) if *run == rid()),
        "{answer:?}"
    );
    // The call read nothing and wrote nothing: the run was taken once.
    assert_eq!(bench.store.calls.borrow().len(), 5);
    assert_eq!(bench.events.names(), names(&["hold run_state"]));

    assert_eq!(started.end().await.unwrap(), RunStatus::NeedsAttention);
    bench.clock.set(at(10));
    let run = engine.resume(&rid(), bob()).await.unwrap();
    assert_eq!(run.summary().status, RunStatus::Running);
    bench.events.seen_times("a running", 2).await;
    bench.launcher.end("a", 0);
    assert_eq!(run.end().await.unwrap(), RunStatus::Success);
    assert_eq!(requests(&bench, &rid()).await, [resumed(bob(), 10)]);
}

/// Case 55 (b) (RE2, RC7): the `adopt` that is under way ends with an error. The `resume`
/// that waited takes the run up itself and is answered by its own take-up.
#[tokio::test(flavor = "local")]
async fn case_55_b_resume_takes_the_run_up_after_an_adopt_that_failed() {
    let bench = Bench::new(ONE).await;
    seed_lost(&bench).await;
    bench.launcher.alive(Alive::No);
    let engine = bench.engine();
    bench.clock.set(at(10));
    bench.store.hold("run_state");
    bench.store.fail("step_states");
    let adopting = {
        let engine = engine.clone();
        tokio::task::spawn_local(async move { engine.adopt(&rid()).await })
    };
    bench.events.seen("hold run_state").await;

    let call = {
        let engine = engine.clone();
        tokio::task::spawn_local(async move { engine.resume(&rid(), bob()).await })
    };
    turns().await;
    assert!(!call.is_finished());

    bench.store.release("run_state");
    let adopted = adopting.await.unwrap();
    assert!(
        matches!(&adopted, Err(AdoptError::Read { run, .. }) if *run == rid()),
        "{adopted:?}"
    );
    let run = call.await.unwrap().unwrap();
    assert_eq!(run.summary().status, RunStatus::Running);
    assert_eq!(bench.store.calls.borrow().len(), 10);
    bench.events.seen_times("a running", 2).await;
    bench.launcher.end("a", 0);
    assert_eq!(run.end().await.unwrap(), RunStatus::Success);
}

/// Case 56 (a) (RE3, RC6, RC8, 204 RQ3): the write `needs_attention` of a run task is
/// under way. A `resume` does not answer until it has ended, asks the store for nothing,
/// and then answers `NotAtRest`.
#[tokio::test(flavor = "local")]
async fn case_56_a_resume_during_the_write_needs_attention_answers_not_at_rest() {
    let bench = Bench::new(ONE).await;
    let engine = bench.engine();
    bench.store.hold("run needs_attention");
    let run = engine.start_run(start()).await.unwrap();
    bench.events.seen_times("a running", 2).await;
    bench.launcher.end_without("a");
    bench.events.seen("hold run needs_attention").await;
    bench.store.all.borrow_mut().clear();

    let call = {
        let engine = engine.clone();
        tokio::task::spawn_local(async move { engine.resume(&rid(), bob()).await })
    };
    turns().await;
    assert!(!call.is_finished());
    assert!(bench.store.all.borrow().is_empty());

    bench.store.release("run needs_attention");
    let answer = call.await.unwrap();
    assert!(
        matches!(&answer, Err(ResumeError::NotAtRest { run }) if *run == rid()),
        "{answer:?}"
    );
    assert_eq!(run.end().await.unwrap(), RunStatus::NeedsAttention);
    assert!(bench.store.all.borrow().is_empty());
    assert!(requests(&bench, &rid()).await.is_empty());
    assert_eq!(bench.step("a").await.status, StepStatus::Lost);
    assert!(matches!(engine.held.find(&rid()), Found::Resting));
}

/// Case 56 (b) (RE3, 204 RQ5): the finished write `failed` of a run task is under way. A
/// `resume` reads nothing while it is, and answers `NotWaiting` with `failed` when it has
/// ended: it never reads a state that is not on disk.
#[tokio::test(flavor = "local")]
async fn case_56_b_resume_during_the_finished_write_answers_not_waiting() {
    let bench = Bench::new(ONE).await;
    let engine = bench.engine();
    bench.store.hold("run failed");
    let run = engine.start_run(start()).await.unwrap();
    bench.events.seen_times("a running", 2).await;
    bench.launcher.end("a", 1);
    bench.events.seen("hold run failed").await;
    bench.store.all.borrow_mut().clear();

    let call = {
        let engine = engine.clone();
        tokio::task::spawn_local(async move { engine.resume(&rid(), bob()).await })
    };
    turns().await;
    assert!(!call.is_finished());
    assert!(bench.store.all.borrow().is_empty());

    bench.store.release("run failed");
    let answer = call.await.unwrap();
    assert!(
        matches!(
            &answer,
            Err(ResumeError::NotWaiting { run, status: RunStatus::Failed }) if *run == rid()
        ),
        "{answer:?}"
    );
    assert_eq!(run.end().await.unwrap(), RunStatus::Failed);
    assert_eq!(*bench.store.all.borrow(), names(&["take_run", "run_state"]));
    assert_eq!(bench.events.count("run failed"), 1);
    assert!(!engine.held.holds(&rid()));
}

// ---------------------------------------------------------------------- the calls of the store

/// Case 57 (RE6, RE8, WR4): a `resume` of a run that is not in the list asks `take_run`,
/// `run_state`, `run_context`, `workflow_copy` and `step_states` once each, in this order,
/// then writes each lost step in the order of the file, then the run state, and reads no
/// workflow record. Nothing is read after the first write.
#[tokio::test(flavor = "local")]
async fn case_57_the_store_calls_of_a_resume_of_a_run_that_is_not_in_the_list() {
    let bench = Bench::new(PAIR).await;
    let text = format!("{HEAD}{PAIR}");
    // The states reach the store in another order than the file.
    let steps = vec![
        lost(&rid(), "b", 6, 2_000_000_002),
        lost(&rid(), "a", 5, 2_000_000_001),
    ];
    seed(
        &bench,
        &rid(),
        &text,
        RunStatus::NeedsAttention,
        Vec::new(),
        steps,
    )
    .await;
    bench.launcher.alive(Alive::No);
    let gate = bench.gate();
    let engine = bench.gated(&gate);
    bench.clock.set(at(100));

    let run = engine.resume(&rid(), bob()).await.unwrap();

    // The run task waits for its run permit, and has asked the store for nothing.
    assert_eq!(
        *bench.store.all.borrow(),
        names(&[
            "take_run",
            "run_state",
            "run_context",
            "workflow_copy",
            "step_states",
            "write_step_state a waiting_for_retry",
            "write_step_state b waiting_for_retry",
            "write_run_state running",
        ])
    );
    assert_eq!(
        *bench.launcher.questions.borrow(),
        [2_000_000_001, 2_000_000_002]
    );
    assert_eq!(bench.step("a").await.retry_at, Some(at(5)));
    assert_eq!(bench.step("b").await.retry_at, Some(at(6)));
    assert_eq!(requests(&bench, &rid()).await, [resumed(bob(), 100)]);
    assert!(matches!(engine.held.find(&rid()), Found::Driven(_)));

    bench.launcher.auto(&[]);
    gate.grant("run");
    gate.grant("a");
    gate.grant("b");
    assert_eq!(run.end().await.unwrap(), RunStatus::Success);
    assert_eq!(bench.events.count("ask run"), 1);
    assert_eq!(bench.step("a").await.attempts.len(), 2);
    assert_eq!(bench.step("b").await.attempts.len(), 2);
    // No workflow record was read, by the call or by the run task.
    let all = bench.store.all.borrow();
    assert!(
        !all.iter().any(|call| call.starts_with("accepted")),
        "{all:?}"
    );
    assert!(
        !bench
            .store
            .calls
            .borrow()
            .iter()
            .any(|call| call.starts_with("accepted"))
    );
}

/// Case 57 (RE6, RE8): a `resume` of a resting run asks the store for the same, and a
/// `resume` of a driven run asks it for nothing.
#[tokio::test(flavor = "local")]
async fn case_57_the_store_calls_of_a_resume_of_a_resting_and_of_a_driven_run() {
    let bench = Bench::new(ONE).await;
    let gate = bench.gate();
    let engine = bench.gated(&gate);
    rests(&bench, &gate, &engine).await;
    let accepted = bench
        .store
        .calls
        .borrow()
        .iter()
        .filter(|call| call.starts_with("accepted"))
        .count();
    bench.store.calls.borrow_mut().clear();

    let run = engine.resume(&rid(), bob()).await.unwrap();
    bench.events.seen_times("ask a", 2).await;

    assert_eq!(
        *bench.store.all.borrow(),
        names(&[
            "take_run",
            "run_state",
            "run_context",
            "workflow_copy",
            "step_states",
            "write_step_state a waiting_for_retry",
            "write_run_state running",
        ])
    );
    // The start of the run read the workflow record; the resume read none.
    assert!(accepted > 0);
    assert_eq!(bench.store.calls.borrow().len(), 5);

    // The run is driven now: a further call asks the store for nothing.
    bench.store.all.borrow_mut().clear();
    let second = engine.resume(&rid(), bob()).await;
    assert!(
        matches!(
            &second,
            Err(ResumeError::NotWaiting {
                status: RunStatus::Running,
                ..
            })
        ),
        "{second:?}"
    );
    assert!(bench.store.all.borrow().is_empty());
    assert_eq!(bench.launcher.questions.borrow().len(), 1);

    gate.grant("a");
    bench.events.seen_times("a running", 4).await;
    bench.launcher.end("a", 0);
    assert_eq!(run.end().await.unwrap(), RunStatus::Success);
}

/// One refused `resume` on a new engine of the bench: the error, and every call that the
/// store got for it. Nothing was written, and the engine does not hold the run.
async fn refused(bench: &Bench, run: &RunRef) -> (ResumeError, Vec<String>) {
    let engine = bench.engine();
    bench.store.all.borrow_mut().clear();
    let before = bench.events.names();
    let sleeps = bench.clock.pending_sleeps();
    let answer = engine.resume(run, bob()).await;
    turns().await;
    let Err(error) = answer else {
        panic!("{answer:?}");
    };
    assert_eq!(bench.events.names(), before, "{error}");
    assert!(!engine.held.holds(run), "{error}");
    assert_eq!(bench.clock.pending_sleeps(), sleeps, "{error}");
    assert!(bench.launcher.launched().is_empty(), "{error}");
    let calls = bench.store.all.borrow().clone();
    (error, calls)
}

/// Asked by the acceptance test author (fault F30; RE6, RE7, RE8, decision D11): every
/// call of the store that a refused `resume` makes, for each refusal of RE6. None of them
/// is a write, so nothing removes a marker: the marker of a run that had one is there
/// afterwards, and the stored run state is as it was.
#[tokio::test(flavor = "local")]
async fn f30_the_store_calls_of_every_refusal() {
    let text = format!("{HEAD}{ONE}");
    let two = names(&["take_run", "run_state"]);
    let three = names(&["take_run", "run_state", "run_context"]);
    let four = names(&["take_run", "run_state", "run_context", "workflow_copy"]);
    let five = names(&[
        "take_run",
        "run_state",
        "run_context",
        "workflow_copy",
        "step_states",
    ]);
    let cancel = || RunRequest {
        kind: RunRequestKind::Cancel,
        by: Actor::Daemon,
        at: at(7),
    };
    let lost_a = || vec![lost(&rid(), "a", 5, 2_000_000_208)];
    let needs_attention = RunStatus::NeedsAttention;

    // RE6.1: the store cannot take the run.
    let bench = Bench::new(ONE).await;
    seed_lost(&bench).await;
    bench.store.fail("take_run");
    let (error, calls) = refused(&bench, &rid()).await;
    assert!(matches!(error, ResumeError::Take { .. }), "{error:?}");
    assert_eq!(calls, names(&["take_run"]));
    assert_eq!(bench.files_active().await, [rid()]);

    // RE6.2: a run that is not known.
    let bench = Bench::new(ONE).await;
    let (error, calls) = refused(&bench, &rid()).await;
    assert!(matches!(error, ResumeError::NotFound { .. }), "{error:?}");
    assert_eq!(calls, two);

    // RE6.2: the run state does not read.
    let bench = Bench::new(ONE).await;
    seed_lost(&bench).await;
    bench.store.fail("run_state");
    let (error, calls) = refused(&bench, &rid()).await;
    assert!(matches!(error, ResumeError::Read { .. }), "{error:?}");
    assert_eq!(calls, two);
    assert_eq!(bench.files_active().await, [rid()]);

    // RE6.3: a run that does not need attention, with its marker.
    let bench = Bench::new(ONE).await;
    seed(
        &bench,
        &rid(),
        &text,
        RunStatus::Running,
        Vec::new(),
        lost_a(),
    )
    .await;
    let stored = bench.run().await;
    let (error, calls) = refused(&bench, &rid()).await;
    assert!(
        matches!(
            error,
            ResumeError::NotWaiting {
                status: RunStatus::Running,
                ..
            }
        ),
        "{error:?}"
    );
    assert_eq!(calls, two);
    assert_eq!(bench.files_active().await, [rid()]);
    assert_eq!(bench.run().await, stored);

    // RE6.4: a cancel request, whatever the wrapper of the lost attempt does.
    let bench = Bench::new(ONE).await;
    seed(
        &bench,
        &rid(),
        &text,
        needs_attention,
        vec![cancel()],
        lost_a(),
    )
    .await;
    bench.launcher.alive(Alive::Yes);
    let stored = bench.run().await;
    let (error, calls) = refused(&bench, &rid()).await;
    assert!(
        matches!(error, ResumeError::CancelRequested { .. }),
        "{error:?}"
    );
    assert_eq!(calls, two);
    assert!(bench.launcher.questions.borrow().is_empty());
    assert_eq!(bench.files_active().await, [rid()]);
    assert_eq!(bench.run().await, stored);

    // RE6.5: a state that needs attention and no marker. The state is written here as no
    // store would write it.
    let bench = Bench::new(ONE).await;
    seed(
        &bench,
        &rid(),
        &text,
        RunStatus::Failed,
        Vec::new(),
        lost_a(),
    )
    .await;
    let mut state = bench.run().await;
    state.status = needs_attention;
    state.ended_at = None;
    let file = format!("{}/run.json", bench.files.run_files(&rid()).dir);
    std::fs::write(&file, state.to_json().unwrap()).unwrap();
    let (error, calls) = refused(&bench, &rid()).await;
    assert!(matches!(error, ResumeError::NotActive { .. }), "{error:?}");
    assert_eq!(calls, two);
    assert!(bench.files_active().await.is_empty());
    assert_eq!(bench.run().await, state);

    // RE6.6: a space that is not configured.
    let bench = Bench::new(ONE).await;
    let other = RunRef {
        space: SpaceName::new("other").unwrap(),
        ..rid()
    };
    let steps = vec![lost(&other, "a", 5, 2_000_000_208)];
    seed(&bench, &other, &text, needs_attention, Vec::new(), steps).await;
    let (error, calls) = refused(&bench, &other).await;
    assert!(
        matches!(&error, ResumeError::UnknownSpace { run } if *run == other),
        "{error:?}"
    );
    assert_eq!(calls, two);
    assert_eq!(bench.files_active().await, [other]);

    // RE6.7: no context, and a context that does not read.
    let bench = Bench::new(ONE).await;
    seed_lost(&bench).await;
    let context_file = bench.files.run_files(&rid()).context_file;
    let context = std::fs::read(&context_file).unwrap();
    std::fs::remove_file(&context_file).unwrap();
    let (error, calls) = refused(&bench, &rid()).await;
    assert!(matches!(error, ResumeError::NoContext { .. }), "{error:?}");
    assert_eq!(calls, three);
    std::fs::write(&context_file, context).unwrap();
    bench.store.fail("run_context");
    let (error, calls) = refused(&bench, &rid()).await;
    assert!(matches!(error, ResumeError::Read { .. }), "{error:?}");
    assert_eq!(calls, three);

    // RE6.8: a workflow copy that does not read; one that does not pass the check; step
    // states that do not read; a step state that cannot be taken up.
    bench.store.fail("workflow_copy");
    let (error, calls) = refused(&bench, &rid()).await;
    assert!(matches!(error, ResumeError::Read { .. }), "{error:?}");
    assert_eq!(calls, four);
    bench.store.fail("step_states");
    let (error, calls) = refused(&bench, &rid()).await;
    assert!(matches!(error, ResumeError::Read { .. }), "{error:?}");
    assert_eq!(calls, five);
    assert_eq!(bench.files_active().await, [rid()]);

    let bench = Bench::new(ONE).await;
    seed(
        &bench,
        &rid(),
        "steps: [",
        needs_attention,
        Vec::new(),
        lost_a(),
    )
    .await;
    let (error, calls) = refused(&bench, &rid()).await;
    assert!(matches!(error, ResumeError::Workflow { .. }), "{error:?}");
    assert_eq!(calls, four);
    assert_eq!(bench.files_active().await, [rid()]);

    let bench = Bench::new(ONE).await;
    let steps = vec![step(&rid(), "a", StepStatus::Running)];
    seed(&bench, &rid(), &text, needs_attention, Vec::new(), steps).await;
    let (error, calls) = refused(&bench, &rid()).await;
    assert!(
        matches!(&error, ResumeError::StepState { step, .. } if *step == key("a")),
        "{error:?}"
    );
    assert_eq!(calls, five);
    assert_eq!(bench.files_active().await, [rid()]);

    // RE6.9: the wrapper of the lost attempt lives.
    let bench = Bench::new(ONE).await;
    seed_lost(&bench).await;
    bench.launcher.alive(Alive::Yes);
    let stored = (bench.run().await, bench.step("a").await);
    let (error, calls) = refused(&bench, &rid()).await;
    assert!(
        matches!(&error, ResumeError::StepAlive { step, .. } if step.as_str() == "a"),
        "{error:?}"
    );
    assert_eq!(calls, five);
    assert_eq!(*bench.launcher.questions.borrow(), [2_000_000_208]);
    assert_eq!(bench.files_active().await, [rid()]);
    assert_eq!((bench.run().await, bench.step("a").await), stored);
}

/// Case 58 (RE6.1, RE6.2, RE6.7, RE6.8, RE7): a store that refuses `take_run` gives
/// `Take`, a store that fails a read gives `Read`, and after each the run that rested
/// rests again with its run permit, and is resumed afterwards.
#[tokio::test(flavor = "local")]
async fn case_58_a_resting_run_rests_again_after_take_and_read() {
    let bench = Bench::new(ONE).await;
    let gate = bench.gate();
    let engine = bench.gated(&gate);
    rests(&bench, &gate, &engine).await;
    let before = bench.events.names();

    bench.store.fail("take_run");
    let answer = engine.resume(&rid(), bob()).await;
    assert!(
        matches!(&answer, Err(ResumeError::Take { run, .. }) if *run == rid()),
        "{answer:?}"
    );
    assert!(matches!(engine.held.find(&rid()), Found::Resting));
    assert_eq!(*bench.store.all.borrow(), names(&["take_run"]));

    for read in ["run_state", "run_context", "workflow_copy", "step_states"] {
        bench.store.fail(read);
        let answer = engine.resume(&rid(), bob()).await;
        assert!(
            matches!(&answer, Err(ResumeError::Read { run, .. }) if *run == rid()),
            "{read}: {answer:?}"
        );
        assert!(matches!(engine.held.find(&rid()), Found::Resting), "{read}");
        let adopted = engine.adopt(&rid()).await;
        assert!(
            matches!(adopted, Err(AdoptError::Held { .. })),
            "{read}: {adopted:?}"
        );
    }
    // Nothing was written, no permit was given back, and nothing was asked.
    assert_eq!(bench.events.names(), before);
    assert!(bench.launcher.questions.borrow().is_empty());

    let run = engine.resume(&rid(), bob()).await.unwrap();
    gate.grant("a");
    bench.events.seen_times("a running", 4).await;
    bench.launcher.end("a", 0);
    assert_eq!(run.end().await.unwrap(), RunStatus::Success);
    assert_eq!(bench.events.count("ask run"), 1);
    assert_eq!(bench.events.count("drop run"), 1);
}

/// Case 58, the form added in design 2 (RE7): a store that loses a run that it holds,
/// which the file store never does. `resume` answers `NotFound`, the run has left the
/// list, and its run permit was dropped once. The same when `take_run` answers `Leftover`.
#[tokio::test(flavor = "local")]
async fn case_58_a_resting_run_that_the_store_lost_leaves_the_list() {
    for answer in [Take::NotActive, Take::Leftover] {
        let bench = Bench::new(ONE).await;
        let gate = bench.gate();
        let engine = bench.gated(&gate);
        rests(&bench, &gate, &engine).await;
        let before = bench.events.names();
        bench.store.lose(answer);

        let refused = engine.resume(&rid(), bob()).await;

        assert!(
            matches!(&refused, Err(ResumeError::NotFound { run }) if *run == rid()),
            "{answer:?}: {refused:?}"
        );
        assert!(!engine.held.holds(&rid()), "{answer:?}");
        let mut expected = before;
        expected.push("drop run".to_owned());
        assert_eq!(bench.events.names(), expected, "{answer:?}");
        let adopted = engine.adopt(&rid()).await;
        assert!(
            !matches!(adopted, Err(AdoptError::Held { .. })),
            "{answer:?}: {adopted:?}"
        );
        assert_eq!(bench.events.count("drop run"), 1, "{answer:?}");
    }
}

// ---------------------------------------------------------------------- the writes

/// WR1: the state that a resume writes for a lost step is the step waiting for its
/// restart from the end of its lost attempt, with everything else as it was.
#[test]
fn a_lost_step_is_written_back_with_the_end_of_its_last_attempt() {
    let mut state = lost(&rid(), "a", 5, 41);
    let mut second = open(2, at(30));
    record_lost(&mut second, at(40), DETAIL_NO_RESULT.to_owned());
    state.attempts.push(second);

    let back = written_back(&state);

    assert_eq!(back.status, StepStatus::WaitingForRetry);
    assert_eq!(back.retry_at, Some(at(40)));
    let mut expected = state.clone();
    expected.status = StepStatus::WaitingForRetry;
    expected.retry_at = Some(at(40));
    assert_eq!(back, expected);
}

/// Asked by the acceptance test author (the second half of fault F40; GP1, 203 TU6,
/// TU9): an adoption of a run that needs attention and has a step that a resume wrote back
/// launches nothing and writes nothing, and the run rests.
#[tokio::test(flavor = "local")]
async fn f40_an_adoption_of_a_half_done_resume_starts_nothing() {
    let bench = Bench::new(CHAIN).await;
    let text = format!("{HEAD}{CHAIN}");
    let back = written_back(&lost(&rid(), "a", 5, 2_000_000_208));
    let steps = vec![back.clone(), step(&rid(), "b", StepStatus::Waiting)];
    seed(
        &bench,
        &rid(),
        &text,
        RunStatus::NeedsAttention,
        Vec::new(),
        steps,
    )
    .await;
    bench.launcher.alive(Alive::Yes);
    // A start would not hang the test: it would show in the launches.
    bench.launcher.auto(&[]);
    let gate = bench.gate();
    let engine = bench.gated(&gate);
    gate.grant("run");
    bench.clock.set(at(100));

    let adopted = engine.adopt(&rid()).await.unwrap();
    let Adoption::Driven(started) = adopted else {
        panic!("{adopted:?}");
    };
    assert_eq!(started.end().await.unwrap(), RunStatus::NeedsAttention);
    turns().await;

    assert!(bench.launcher.launched().is_empty());
    assert_eq!(bench.events.names(), names(&["ask run"]));
    assert_eq!(bench.step("a").await, back);
    assert_eq!(bench.step("b").await.status, StepStatus::Waiting);
    assert!(bench.launcher.questions.borrow().is_empty());
    assert_eq!(bench.clock.pending_sleeps(), 0);
    assert!(matches!(engine.held.find(&rid()), Found::Resting));
    let stored = bench.run().await;
    assert_eq!(stored.status, RunStatus::NeedsAttention);
    assert!(stored.requests.is_empty());
}

// ---------------------------------------------------------------------- the look ahead

fn not_a_folder() -> ListRunsError {
    ListRunsError::NotAFolder {
        path: "/data/runs\nx".to_owned(),
    }
}

/// A page that names the address `unlisted` as one it could not list.
fn with_unlisted(unlisted: &str, page: RunPage) -> RunPage {
    RunPage {
        unlisted: vec![UnlistedRun {
            run: run_of(unlisted),
            error: UnlistedRunError::NoRunState {
                path: "/data/runs/state.json".to_owned(),
            },
        }],
        ..page
    }
}

/// Case 60 (NT5): the four rules, and what every query asks for.
#[tokio::test(flavor = "local")]
async fn case_60_the_four_rules_of_the_look_ahead() {
    let this = rid().run_id.to_string();

    // Rule 1: the newest run of the workflow is this run.
    let history = ScriptHistory::new(vec![Ok(page(
        vec![summary(&this, RunStatus::Running)],
        Some(&this),
    ))]);
    let found = look_ahead(history.as_ref(), &rid()).await;
    assert!(matches!(found, LookAhead::Recovered), "{found:?}");
    assert_eq!(
        *history.queries.borrow(),
        [RunQuery {
            scope: RunScope::Workflow {
                space: demo(),
                workflow: w(),
            },
            active_only: false,
            after: None,
            limit: 1,
        }]
    );

    // Rule 1: the page holds a run that comes after this run in the list, whatever it says.
    let history = ScriptHistory::new(vec![Ok(page(
        vec![summary(EARLIER, RunStatus::Failed)],
        Some(EARLIER),
    ))]);
    let found = look_ahead(history.as_ref(), &rid()).await;
    assert!(matches!(found, LookAhead::Recovered), "{found:?}");
    assert_eq!(history.queries.borrow().len(), 1);

    // Rule 2: a later run that has spoken.
    for status in [
        RunStatus::Success,
        RunStatus::Failed,
        RunStatus::NeedsAttention,
    ] {
        let history = ScriptHistory::new(vec![Ok(page(
            vec![summary(LATER_1, status)],
            Some(LATER_1),
        ))]);
        let found = look_ahead(history.as_ref(), &rid()).await;
        assert!(
            matches!(&found, LookAhead::Spoken(later) if *later == run_of(LATER_1)),
            "{status}: {found:?}"
        );
        assert_eq!(history.queries.borrow().len(), 1);
    }

    // Rule 4, and then rule 1: later runs that say nothing are passed over, each with a
    // query of its own that follows `next`.
    let history = ScriptHistory::new(vec![
        Ok(page(
            vec![summary(LATER_2, RunStatus::Cancelled)],
            Some(LATER_2),
        )),
        Ok(page(
            vec![summary(LATER_1, RunStatus::Queued)],
            Some(LATER_1),
        )),
        Ok(page(vec![summary(&this, RunStatus::Running)], Some(&this))),
    ]);
    let found = look_ahead(history.as_ref(), &rid()).await;
    assert!(matches!(found, LookAhead::Recovered), "{found:?}");
    assert_eq!(
        history.afters(),
        [None, Some(run_of(LATER_2)), Some(run_of(LATER_1))]
    );
    for query in history.queries.borrow().iter() {
        assert_eq!(query.limit, 1);
        assert!(!query.active_only);
        assert_eq!(
            query.scope,
            RunScope::Workflow {
                space: demo(),
                workflow: w(),
            }
        );
    }

    // Rule 4, and then rule 2: a later run that runs, and behind it one that failed.
    let history = ScriptHistory::new(vec![
        Ok(page(
            vec![summary(LATER_2, RunStatus::Running)],
            Some(LATER_2),
        )),
        Ok(page(
            vec![summary(LATER_1, RunStatus::Failed)],
            Some(LATER_1),
        )),
    ]);
    let found = look_ahead(history.as_ref(), &rid()).await;
    assert!(
        matches!(&found, LookAhead::Spoken(later) if *later == run_of(LATER_1)),
        "{found:?}"
    );
    assert_eq!(history.queries.borrow().len(), 2);

    // Rule 3: the list is over, with and without a run on its last page.
    let history = ScriptHistory::new(Vec::new());
    let found = look_ahead(history.as_ref(), &rid()).await;
    assert!(matches!(found, LookAhead::Recovered), "{found:?}");
    assert_eq!(history.queries.borrow().len(), 1);
    let history = ScriptHistory::new(vec![Ok(page(
        vec![summary(LATER_1, RunStatus::Cancelled)],
        None,
    ))]);
    let found = look_ahead(history.as_ref(), &rid()).await;
    assert!(matches!(found, LookAhead::Recovered), "{found:?}");
    assert_eq!(history.queries.borrow().len(), 1);

    // Rule 3: a `next` that does not come before this run: this run itself, or an
    // earlier one.
    for next in [this.as_str(), EARLIER] {
        let history = ScriptHistory::new(vec![Ok(page(Vec::new(), Some(next)))]);
        let found = look_ahead(history.as_ref(), &rid()).await;
        assert!(matches!(found, LookAhead::Recovered), "{next}: {found:?}");
        assert_eq!(history.queries.borrow().len(), 1);
    }

    // Rule 4: an empty page with a `next` that comes before this run is followed.
    let history = ScriptHistory::new(vec![
        Ok(page(Vec::new(), Some(LATER_1))),
        Ok(page(vec![summary(&this, RunStatus::Running)], Some(&this))),
    ]);
    let found = look_ahead(history.as_ref(), &rid()).await;
    assert!(matches!(found, LookAhead::Recovered), "{found:?}");
    assert_eq!(history.afters(), [None, Some(run_of(LATER_1))]);
}

/// Case 60 (NT5): the bound, an error, a page that was cut and an address that is not
/// listed.
#[tokio::test(flavor = "local")]
async fn case_60_the_look_ahead_at_its_bound_at_an_error_and_at_pages_that_are_not_whole() {
    let this = rid().run_id.to_string();
    assert_eq!(NOTIFY_LOOK_BACK, 16);

    // `NOTIFY_LOOK_BACK` queries that decide nothing: no seventeenth is made.
    let pages = (0..17)
        .map(|_| {
            Ok(page(
                vec![summary(LATER_1, RunStatus::Cancelled)],
                Some(LATER_1),
            ))
        })
        .collect();
    let history = ScriptHistory::new(pages);
    let found = look_ahead(history.as_ref(), &rid()).await;
    assert!(matches!(found, LookAhead::Bound), "{found:?}");
    assert_eq!(history.queries.borrow().len(), 16);

    // An error ends it, also after pages that were passed over; no call follows it.
    let history = ScriptHistory::new(vec![
        Ok(page(Vec::new(), Some(LATER_1))),
        Err(not_a_folder()),
        Ok(page(vec![summary(&this, RunStatus::Running)], None)),
    ]);
    let found = look_ahead(history.as_ref(), &rid()).await;
    assert!(
        matches!(found, LookAhead::Failed(ListRunsError::NotAFolder { .. })),
        "{found:?}"
    );
    assert_eq!(history.queries.borrow().len(), 2);

    // A page that was cut, without a run, is followed through its `next` and is one query.
    let history = ScriptHistory::new(vec![
        Ok(cut_page(LATER_1)),
        Ok(page(vec![summary(&this, RunStatus::Running)], Some(&this))),
    ]);
    let found = look_ahead(history.as_ref(), &rid()).await;
    assert!(matches!(found, LookAhead::Recovered), "{found:?}");
    assert_eq!(history.afters(), [None, Some(run_of(LATER_1))]);

    // Sixteen such pages decide nothing.
    let history = ScriptHistory::new((0..17).map(|_| Ok(cut_page(LATER_1))).collect());
    let found = look_ahead(history.as_ref(), &rid()).await;
    assert!(matches!(found, LookAhead::Bound), "{found:?}");
    assert_eq!(history.queries.borrow().len(), 16);

    // A page that was cut and holds a later run that has spoken: rule 2.
    let history = ScriptHistory::new(vec![Ok(RunPage {
        cut: true,
        ..page(vec![summary(LATER_1, RunStatus::Success)], Some(LATER_1))
    })]);
    let found = look_ahead(history.as_ref(), &rid()).await;
    assert!(matches!(found, LookAhead::Spoken(_)), "{found:?}");

    // A page that names a later address as not listed and whose first run is this run:
    // rule 1. The unlisted address is read nowhere.
    let history = ScriptHistory::new(vec![Ok(with_unlisted(
        LATER_1,
        page(vec![summary(&this, RunStatus::Running)], Some(&this)),
    ))]);
    let found = look_ahead(history.as_ref(), &rid()).await;
    assert!(matches!(found, LookAhead::Recovered), "{found:?}");
    assert_eq!(history.queries.borrow().len(), 1);

    // A page without a run that names a later address as not listed is followed.
    let history = ScriptHistory::new(vec![
        Ok(with_unlisted(LATER_1, page(Vec::new(), Some(LATER_1)))),
        Ok(page(vec![summary(&this, RunStatus::Running)], Some(&this))),
    ]);
    let found = look_ahead(history.as_ref(), &rid()).await;
    assert!(matches!(found, LookAhead::Recovered), "{found:?}");
    assert_eq!(history.queries.borrow().len(), 2);
}

fn lines_at(id: &str, level: log::Level) -> Vec<String> {
    RECORDER
        .lines_of(id)
        .into_iter()
        .filter(|(found, _)| *found == level)
        .map(|(_, line)| line)
        .collect()
}

/// A run of `NOTE` that an earlier daemon left running after one resume, with `a` waiting:
/// the run task of its adoption has R = 1. The answer is its address and its id.
async fn seed_resumed(bench: &Bench, entropy: u32) -> (RunRef, String) {
    let id = RunId::new(t0(), entropy).to_string();
    let run = run_of(&id);
    let text = format!("{HEAD}{NOTE}");
    let steps = vec![step(&run, "a", StepStatus::Waiting)];
    let requests = vec![resumed(bob(), 10)];
    seed(bench, &run, &text, RunStatus::Running, requests, steps).await;
    (run, id)
}

/// Case 60 (NT3 to NT5, AU3): the close of a run task with R above 0. A later run that
/// has spoken keeps `recovered` back and logs one `info` line; the bound and an error of
/// the history fire nothing and log one `warn` line each; otherwise `recovered` fires. A
/// close that says `failing` asks the history nothing and fires nothing.
#[tokio::test(flavor = "local")]
async fn case_60_the_close_of_a_resumed_run_and_its_log() {
    record_the_log();
    let later = |status| Ok(page(vec![summary(LATER_1, status)], Some(LATER_1)));

    // Rule 2.
    let bench = Bench::new(NOTE).await;
    bench.launcher.auto(&[]);
    let (run, id) = seed_resumed(&bench, 2081).await;
    let history = ScriptHistory::new(vec![later(RunStatus::Failed)]);
    let engine = bench.engine().with_history(Rc::clone(&history));
    let Adoption::Driven(started) = engine.adopt(&run).await.unwrap() else {
        panic!("not driven");
    };
    assert_eq!(started.end().await.unwrap(), RunStatus::Success);
    assert_eq!(bench.launcher.launched(), names(&["a"]));
    assert_eq!(history.queries.borrow().len(), 1);
    let head = format!("run {id} of the workflow w in the space demo");
    let info = lines_at(&id, log::Level::Info);
    assert!(
        info.contains(&format!(
            "{head}: the later run {LATER_1} has an outcome, the notification of the recovery does not fire"
        )),
        "{info:?}"
    );
    assert!(!info.iter().any(|line| line.contains("fires")), "{info:?}");
    assert!(lines_at(&id, log::Level::Warn).is_empty());

    // The bound.
    let bench = Bench::new(NOTE).await;
    bench.launcher.auto(&[]);
    let (run, id) = seed_resumed(&bench, 2082).await;
    let history = ScriptHistory::new((0..17).map(|_| later(RunStatus::Cancelled)).collect());
    let engine = bench.engine().with_history(Rc::clone(&history));
    let Adoption::Driven(started) = engine.adopt(&run).await.unwrap() else {
        panic!("not driven");
    };
    assert_eq!(started.end().await.unwrap(), RunStatus::Success);
    assert_eq!(bench.launcher.launched(), names(&["a"]));
    assert_eq!(history.queries.borrow().len(), 16);
    assert_eq!(
        lines_at(&id, log::Level::Warn),
        [format!(
            "run {id} of the workflow w in the space demo: more than 16 pages of the run history hold later runs without an outcome, the notification of the recovery does not fire"
        )]
    );

    // An error of the history.
    let bench = Bench::new(NOTE).await;
    bench.launcher.auto(&[]);
    let (run, id) = seed_resumed(&bench, 2083).await;
    let history = ScriptHistory::new(vec![Err(not_a_folder())]);
    let engine = bench.engine().with_history(Rc::clone(&history));
    let Adoption::Driven(started) = engine.adopt(&run).await.unwrap() else {
        panic!("not driven");
    };
    assert_eq!(started.end().await.unwrap(), RunStatus::Success);
    assert_eq!(bench.launcher.launched(), names(&["a"]));
    assert_eq!(
        lines_at(&id, log::Level::Warn),
        [format!(
            "run {id} of the workflow w in the space demo: cannot read the run history, the notification of the recovery does not fire: the entry /data/runs\u{fffd}x is not a folder"
        )]
    );

    // No later run: `recovered` fires, with one line.
    let bench = Bench::new(NOTE).await;
    bench.launcher.auto(&[]);
    let (run, id) = seed_resumed(&bench, 2084).await;
    let history = ScriptHistory::new(vec![Ok(page(
        vec![summary(&id, RunStatus::Running)],
        Some(&id),
    ))]);
    let engine = bench.engine().with_history(Rc::clone(&history));
    let Adoption::Driven(started) = engine.adopt(&run).await.unwrap() else {
        panic!("not driven");
    };
    assert_eq!(started.end().await.unwrap(), RunStatus::Success);
    assert_eq!(
        bench.launcher.launched(),
        names(&["a", "notify_recovered.0"])
    );
    assert_eq!(history.queries.borrow().len(), 1);
    let info = lines_at(&id, log::Level::Info);
    assert!(
        info.contains(&format!(
            "run {id} of the workflow w in the space demo: the notification notify_recovered fires with 1 commands"
        )),
        "{info:?}"
    );
    assert!(lines_at(&id, log::Level::Warn).is_empty());

    // NT4: a resumed run that fails says nothing new, and the history is not asked.
    let bench = Bench::new(NOTE).await;
    bench.launcher.auto(&[("a", 1)]);
    let (run, id) = seed_resumed(&bench, 2085).await;
    let history = ScriptHistory::new(Vec::new());
    let engine = bench.engine().with_history(Rc::clone(&history));
    let Adoption::Driven(started) = engine.adopt(&run).await.unwrap() else {
        panic!("not driven");
    };
    assert_eq!(started.end().await.unwrap(), RunStatus::Failed);
    assert_eq!(bench.launcher.launched(), names(&["a"]));
    assert!(history.queries.borrow().is_empty());
    let info = lines_at(&id, log::Level::Info);
    assert!(!info.iter().any(|line| line.contains("fires")), "{info:?}");
}

// ---------------------------------------------------------------------- the texts and the log

/// Case 61 (section 4.3): the texts of every variant of `ResumeError`.
#[test]
fn case_61_the_texts_of_the_resume_errors() {
    let run = rid();
    let refused = || StorageError::Read {
        path: "markers".to_owned(),
        source: std::io::Error::other("refused"),
    };
    let invalid = pero_workflow::check_bytes(b"steps: [").result.unwrap_err();
    let id = "2026-12-25T03-00-00Z_0007";
    let table = [
        (
            ResumeError::NotFound { run: run.clone() },
            format!("the run {id} is not known"),
        ),
        (
            ResumeError::NotWaiting {
                run: run.clone(),
                status: RunStatus::Running,
            },
            format!("the run {id} has the status running and does not need attention"),
        ),
        (
            ResumeError::CancelRequested { run: run.clone() },
            format!("the run {id} has a cancel request and cannot be resumed"),
        ),
        (
            ResumeError::NotAtRest { run: run.clone() },
            format!("the run {id} needs attention and is not at rest yet"),
        ),
        (
            ResumeError::StepAlive {
                run: run.clone(),
                step: key("a").as_step().unwrap().clone(),
            },
            format!("the wrapper of the lost step a of the run {id} still runs"),
        ),
        (
            ResumeError::NotActive { run: run.clone() },
            format!("the run {id} needs attention and has no marker"),
        ),
        (
            ResumeError::Take {
                run: run.clone(),
                source: Box::new(refused()),
            },
            format!("cannot take the run {id}"),
        ),
        (
            ResumeError::UnknownSpace { run: run.clone() },
            format!("the space demo of the run {id} is not known"),
        ),
        (
            ResumeError::Read {
                run: run.clone(),
                source: Box::new(ReadStateError::Storage(refused())),
            },
            format!("cannot read the documents of the run {id}"),
        ),
        (
            ResumeError::NoRunState { run: run.clone() },
            format!("the run {id} has no run state"),
        ),
        (
            ResumeError::NoContext { run: run.clone() },
            format!("the run {id} has no run context"),
        ),
        (
            ResumeError::Workflow {
                run: run.clone(),
                source: Box::new(invalid),
            },
            format!("the workflow copy of the run {id} is not valid"),
        ),
        (
            ResumeError::StepState {
                run: run.clone(),
                step: key("on_failure.0"),
            },
            format!("the state of the step on_failure.0 of the run {id} cannot be taken up"),
        ),
        (
            ResumeError::Write {
                run: run.clone(),
                source: Box::new(WriteStateError::NotOwned { run: run.clone() }),
            },
            format!("cannot write the states of the run {id}"),
        ),
        (
            ResumeError::Gone { run: run.clone() },
            format!("the resume of the run {id} ended without an answer"),
        ),
    ];
    for (error, expected) in &table {
        let text = error.to_string();
        assert_eq!(text, *expected);
        assert!(text.starts_with(char::is_lowercase), "{text}");
        assert!(!text.ends_with('.'), "{text}");
    }
    // The causes are kept, and the value stays small because each of them is boxed.
    for index in [6, 8, 11, 13] {
        assert!(std::error::Error::source(&table[index].0).is_some());
    }
    for index in [0, 1, 2, 3, 4, 5, 7, 9, 10, 12, 14] {
        assert!(std::error::Error::source(&table[index].0).is_none());
    }
    assert!(
        size_of::<ResumeError>() <= 128,
        "{}",
        size_of::<ResumeError>()
    );
}

/// Case 62 (AU2, AU3, AU4, WD2): one `info` line for a request that is recorded, with the
/// run, the workflow, the space and who resumed, and none for a refused call; one `warn`
/// line for an error of the question, with the run, the step and the number of the
/// attempt; a name with a line feed is written in one line.
#[tokio::test(flavor = "local")]
async fn case_62_the_log_of_a_resume() {
    record_the_log();
    let bench = Bench::new(ONE).await;
    let id = RunId::new(t0(), 2086).to_string();
    let run = run_of(&id);
    let text = format!("{HEAD}{ONE}");
    let steps = vec![lost(&run, "a", 5, 2_000_000_086)];
    seed(
        &bench,
        &run,
        &text,
        RunStatus::NeedsAttention,
        Vec::new(),
        steps,
    )
    .await;
    let engine = bench.engine();
    let head = format!("run {id} of the workflow w in the space demo");
    let recorded = |id: &str| -> Vec<String> {
        lines_at(id, log::Level::Info)
            .into_iter()
            .filter(|line| line.contains("resumed by"))
            .collect()
    };
    let unusual = Actor::User {
        name: "bob\nthe second line".to_owned(),
    };

    // A refused call logs nothing.
    bench.clock.set(at(10));
    bench.launcher.alive(Alive::Yes);
    let refused = engine.resume(&run, unusual.clone()).await;
    assert!(
        matches!(refused, Err(ResumeError::StepAlive { .. })),
        "{refused:?}"
    );
    assert!(RECORDER.lines_of(&id).is_empty());

    // An error of the question is logged, and the step starts again.
    bench.launcher.alive(Alive::Unknown);
    let started = engine.resume(&run, unusual).await.unwrap();
    assert_eq!(
        recorded(&id),
        [format!(
            "{head}: resumed by the user bob\u{fffd}the second line"
        )]
    );
    let warnings = lines_at(&id, log::Level::Warn);
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(
        warnings[0].starts_with(&format!(
            "{head}, step a, attempt 1: cannot ask whether the wrapper of the lost attempt still runs, the step starts again on the word of the caller: "
        )),
        "{warnings:?}"
    );

    // A further call, which is refused, logs nothing more; neither does a resume by the
    // daemon of a run that runs.
    let again = engine.resume(&run, Actor::Daemon).await;
    assert!(
        matches!(again, Err(ResumeError::NotWaiting { .. })),
        "{again:?}"
    );
    assert_eq!(recorded(&id).len(), 1);

    bench.events.seen_times("a running", 2).await;
    bench.launcher.end("a", 0);
    assert_eq!(started.end().await.unwrap(), RunStatus::Success);
    for (_, line) in RECORDER.lines_of(&id) {
        assert!(line.starts_with(&head), "{line}");
        assert!(!line.chars().any(char::is_control), "{line:?}");
    }
    assert_eq!(recorded(&id).len(), 1);
    assert_eq!(lines_at(&id, log::Level::Warn).len(), 1);
}

/// Case 62 (AU2): the line names the daemon when the daemon resumed.
#[tokio::test(flavor = "local")]
async fn case_62_the_log_names_the_daemon() {
    record_the_log();
    let bench = Bench::new(ONE).await;
    let id = RunId::new(t0(), 2087).to_string();
    let run = run_of(&id);
    let text = format!("{HEAD}{ONE}");
    let steps = vec![lost(&run, "a", 5, 2_000_000_087)];
    let status = RunStatus::NeedsAttention;
    seed(&bench, &run, &text, status, Vec::new(), steps).await;
    bench.launcher.alive(Alive::No);
    bench.launcher.auto(&[]);
    bench.clock.set(at(10));

    let started = bench.engine().resume(&run, Actor::Daemon).await.unwrap();

    assert_eq!(started.end().await.unwrap(), RunStatus::Success);
    let info = lines_at(&id, log::Level::Info);
    assert!(
        info.contains(&format!(
            "run {id} of the workflow w in the space demo: resumed by the daemon"
        )),
        "{info:?}"
    );
    assert!(lines_at(&id, log::Level::Warn).is_empty());
}

// ---------------------------------------------------------------------- the engine of the daemon

/// A checker that is not the default one.
struct PassingChecker;

impl ResultChecker for PassingChecker {
    type Error = std::convert::Infallible;

    async fn check(&self, _request: &CheckRequest) -> Result<CheckVerdict, Self::Error> {
        Ok(CheckVerdict::Passed)
    }
}

/// Case 63 (DC1, section 4.2): an engine on which `with_gate`, `with_history` and
/// `with_checker` were called, each with a type that is not the default, has `resume`; the
/// call answers `NotFound` for a run that is not known.
#[tokio::test(flavor = "local")]
async fn case_63_resume_on_the_engine_of_the_daemon() {
    let bench = Bench::new(ONE).await;
    let gate = bench.gate();
    let engine = bench
        .engine()
        .with_gate(Rc::clone(&gate))
        .with_history(ScriptHistory::new(Vec::new()))
        .with_checker(Rc::new(PassingChecker));

    let answer = engine.resume(&rid(), bob()).await;

    assert!(
        matches!(&answer, Err(ResumeError::NotFound { run }) if *run == rid()),
        "{answer:?}"
    );
    assert!(bench.events.names().is_empty());
    assert!(!engine.held.holds(&rid()));
    // No call sleeps.
    assert_eq!(bench.clock.pending_sleeps(), 0);
}
