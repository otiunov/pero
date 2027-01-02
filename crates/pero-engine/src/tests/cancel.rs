//! The unit cases of the cancel (task 204): what the acceptance tests cannot reach from
//! outside. Each test names its case of `tasks/204-engine-cancel/test-cases.md`; case 67
//! stands next to the list (`held.rs`) and case 75 next to `adopt`.
//!
//! The store of the bench gives way where a test holds a call, so a test can stand between
//! two store calls of the engine. A test lets the other tasks of the runtime run with
//! `turns`, which waits for no time.

use std::os::unix::process::ExitStatusExt;
use std::process::ExitStatus;
use std::rc::Rc;

use pero_contracts::api::{RunListResponse, RunRef, RunSummary};
use pero_contracts::state::{
    Actor, Exit, ProcessRef, RunRequest, RunRequestKind, RunState, RunStatus, StateFile,
    StepResult, StepState, StepStatus,
};
use pero_contracts::{ContentHash, Duration, RunId};
use pero_state::{
    FileStore, ForeignEntries, HistoryStore, ListRunsError, NewRun, ReadStateError, RunPage,
    RunQuery, RunStore, StorageError, WriteStateError,
};
use pero_wrapper::WaitError;

use super::broken::{RECORDER, record_the_log};
use super::support::{
    Bench, HEAD, at, context_of, demo, interval, key, names, rid, run_of, start, t0, w,
};
use crate::attempt::open;
use crate::run::{Loss, must_be_settled, stopped_early};
use crate::{
    AdoptError, Adoption, Cancel, CancelError, CheckRequest, CheckVerdict, DETAIL_STOPPED_EARLY,
    ResultChecker, RunError, RunStart,
};

/// One step.
const ONE: &str = "steps:\n  - {id: a, run: echo a}\n";

fn bob() -> Actor {
    Actor::User {
        name: "bob".to_owned(),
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

/// A run as an earlier daemon left it, with the status `running`: created and written
/// through a store value of its own, which is dropped, so the store of the bench does not
/// own the run. `workflow` are the bytes of its workflow copy.
async fn seed(bench: &Bench, run: &RunRef, workflow: &[u8], steps: Vec<StepState>) {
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
    context.workflow_hash = ContentHash::of(workflow);
    let seeding = FileStore::new(format!("{}/data", bench.root)).unwrap();
    let new = NewRun {
        state: state.clone(),
        context,
        workflow: workflow.to_vec(),
        steps: steps
            .iter()
            .map(|state| step(run, &state.step.to_string(), StepStatus::Waiting))
            .collect(),
    };
    seeding.create_run(&new).await.unwrap();
    for state in &steps {
        seeding.write_step_state(run, state).await.unwrap();
    }
    state.status = RunStatus::Running;
    seeding.write_run_state(&state).await.unwrap();
}

/// A run of `ONE` whose step waits, as an earlier daemon left it.
async fn seed_one(bench: &Bench) {
    let text = format!("{HEAD}{ONE}");
    let steps = vec![step(&rid(), "a", StepStatus::Waiting)];
    seed(bench, &rid(), text.as_bytes(), steps).await;
}

async fn requests(bench: &Bench, run: &RunRef) -> Vec<RunRequest> {
    bench.files.run_state(run).await.unwrap().unwrap().requests
}

// ---------------------------------------------------------------------- the request

/// RQ1 (design review 2): `cancel` called by another user than the one who started the
/// run records that caller in the request, with the time of the clock at the call, at the
/// end of the requests; the status stays, and the context still names who started the run.
#[tokio::test(flavor = "local")]
async fn rq1_a_cancel_by_another_user_records_that_caller() {
    let bench = Bench::new(ONE).await;
    let engine = bench.engine();
    let run = engine.start_run(start()).await.unwrap();
    bench.events.seen_times("a running", 2).await;
    bench.clock.advance(Duration::from_secs(30));

    let answer = engine.cancel(&rid(), bob()).await.unwrap();

    let Cancel::Requested(summary) = &answer else {
        panic!("{answer:?}");
    };
    let state = bench.run().await;
    assert_eq!(state.status, RunStatus::Running);
    assert_eq!(
        state.requests,
        [RunRequest {
            kind: RunRequestKind::Cancel,
            by: bob(),
            at: at(30),
        }]
    );
    let context = bench.context(&rid()).await;
    assert_eq!(
        context.started_by,
        Actor::User {
            name: "alice".to_owned()
        }
    );
    assert_eq!(*summary, RunSummary::new(&state, &context));
    assert_eq!(answer.summary(), summary);

    bench.launcher.end("a", 0);
    assert_eq!(run.end().await.unwrap(), RunStatus::Cancelled);
    assert_eq!(requests(&bench, &rid()).await, state.requests);
}

/// Case 68 (RQ3): two writes of the run state never overlap. A `cancel` that arrives
/// while a write of the run task is under way begins its write after that one has ended:
/// the store saw the two in that order, and the second holds the request.
#[tokio::test(flavor = "local")]
async fn case_68_two_writes_of_the_run_state_never_overlap() {
    let bench = Bench::new(ONE).await;
    let gate = bench.gate();
    let engine = bench.gated(&gate);
    bench.store.hold("run running");
    let run = engine.start_run(start()).await.unwrap();
    gate.grant("run");
    bench.events.seen("hold run running").await;

    let call = {
        let engine = engine.clone();
        tokio::task::spawn_local(async move { engine.cancel(&rid(), bob()).await })
    };
    turns().await;
    // The write of the run task is under way, and the `cancel` has begun none: a write
    // that began now would be held and would say so.
    assert!(!call.is_finished());
    assert_eq!(bench.events.count("hold run running"), 1);
    assert_eq!(bench.events.count("run running"), 0);
    assert!(requests(&bench, &rid()).await.is_empty());

    bench.store.release("run running");
    let answer = call.await.unwrap().unwrap();
    assert!(matches!(answer, Cancel::Requested(_)), "{answer:?}");
    assert_eq!(run.end().await.unwrap(), RunStatus::Cancelled);

    assert_eq!(
        bench.events.names(),
        names(&[
            "create",
            "ask run",
            "hold run running",
            // The write of the run task, and then the write of the `cancel`.
            "run running",
            "ask a",
            "run running",
            "a not_run",
            "run cancelled",
            "drop run",
        ])
    );
    let state = bench.run().await;
    assert_eq!(state.status, RunStatus::Cancelled);
    assert_eq!(state.requests.len(), 1);
    assert_eq!(state.requests[0].by, bob());
}

/// Case 69 (a) (RQ5, CA3): a `cancel` that arrives while the finished write `success` is
/// under way answers `Finished` with that status when the write has ended.
#[tokio::test(flavor = "local")]
async fn case_69_a_cancel_during_the_finished_write_answers_finished() {
    let bench = Bench::new(ONE).await;
    let engine = bench.engine();
    bench.store.hold("run success");
    let run = engine.start_run(start()).await.unwrap();
    bench.events.seen_times("a running", 2).await;
    bench.launcher.end("a", 0);
    bench.events.seen("hold run success").await;

    let call = {
        let engine = engine.clone();
        tokio::task::spawn_local(async move { engine.cancel(&rid(), bob()).await })
    };
    turns().await;
    assert!(!call.is_finished());

    bench.store.release("run success");
    let answer = call.await.unwrap();
    assert!(
        matches!(
            &answer,
            Err(CancelError::Finished { run, status: RunStatus::Success }) if *run == rid()
        ),
        "{answer:?}"
    );
    assert_eq!(run.end().await.unwrap(), RunStatus::Success);
    let state = bench.run().await;
    assert_eq!(state.status, RunStatus::Success);
    assert!(state.requests.is_empty());
    assert!(!engine.held.holds(&rid()));
    assert_eq!(bench.events.count("run success"), 1);
}

/// Case 69 (b) (RQ5, CA3): when the finished write is refused, the answer of a `cancel`
/// that waited for it is not `Finished`: the run is not in the list any more, the `cancel`
/// takes it up and cancels it.
#[tokio::test(flavor = "local")]
async fn case_69_b_cancel_after_a_refused_finished_write_does_not_answer_finished() {
    let bench = Bench::new(ONE).await;
    let engine = bench.engine();
    bench.store.hold("run success");
    bench.store.refuse("run success");
    let run = engine.start_run(start()).await.unwrap();
    bench.events.seen_times("a running", 2).await;
    bench.launcher.end("a", 0);
    bench.events.seen("hold run success").await;

    let call = {
        let engine = engine.clone();
        tokio::task::spawn_local(async move { engine.cancel(&rid(), bob()).await })
    };
    turns().await;
    assert!(!call.is_finished());

    bench.store.release("run success");
    let answer = call.await.unwrap();
    let Ok(Cancel::Driven(started)) = answer else {
        panic!("{answer:?}");
    };
    assert!(started.summary().cancel_requested);
    assert!(matches!(
        run.end().await,
        Err(RunError::WriteRunState { .. })
    ));
    assert_eq!(started.end().await.unwrap(), RunStatus::Cancelled);
    let state = bench.run().await;
    assert_eq!(state.status, RunStatus::Cancelled);
    assert_eq!(state.requests.len(), 1);
    assert_eq!(bench.step("a").await.status, StepStatus::Success);
    assert!(bench.files_active().await.is_empty());
}

/// Case 69 (c) (RQ5, RQ6): a `cancel` that is recorded before the last look of a run
/// that is about to rest keeps it from resting: the run task ends with `Ok(Cancelled)`.
#[tokio::test(flavor = "local")]
async fn case_69_c_cancel_before_the_last_look_keeps_the_run_from_resting() {
    let bench = Bench::new(ONE).await;
    let engine = bench.engine();
    bench.store.hold("run needs_attention");
    let run = engine.start_run(start()).await.unwrap();
    bench.events.seen_times("a running", 2).await;
    bench.launcher.end_without("a");
    bench.events.seen("hold run needs_attention").await;

    // The `cancel` waits for the write that is under way, and is next in the order of
    // the writes: it records the request before the run task takes its last look.
    let call = {
        let engine = engine.clone();
        tokio::task::spawn_local(async move { engine.cancel(&rid(), bob()).await })
    };
    turns().await;
    assert!(!call.is_finished());

    bench.store.release("run needs_attention");
    let answer = call.await.unwrap().unwrap();
    assert!(matches!(answer, Cancel::Requested(_)), "{answer:?}");
    assert_eq!(answer.summary().status, RunStatus::NeedsAttention);
    assert_eq!(run.end().await.unwrap(), RunStatus::Cancelled);

    assert_eq!(
        bench.events.after("a lost"),
        names(&[
            "hold run needs_attention",
            "run needs_attention",
            "run needs_attention",
            "run cancelled",
        ])
    );
    assert!(!engine.held.holds(&rid()));
    assert_eq!(bench.step("a").await.status, StepStatus::Lost);
    let state = bench.run().await;
    assert_eq!(state.status, RunStatus::Cancelled);
    assert_eq!(state.requests.len(), 1);
}

/// Case 70 (QR1): the gate answers in the same turn in which the run task finds the
/// request. The run permit is dropped at once, no `running` state is written, and the run
/// is cancelled as a queued run.
#[tokio::test(flavor = "local")]
async fn case_70_the_tie_at_the_gate_of_a_queued_run() {
    let bench = Bench::new(ONE).await;
    let gate = bench.gate();
    let engine = bench.gated(&gate);
    let run = engine.start_run(start()).await.unwrap();
    bench.events.seen("ask run").await;

    // Both before the run task runs again: the permit is there, and so is the request.
    gate.grant("run");
    let answer = engine.cancel(&rid(), bob()).await.unwrap();
    assert!(matches!(answer, Cancel::Requested(_)), "{answer:?}");
    assert_eq!(answer.summary().status, RunStatus::Queued);

    assert_eq!(run.end().await.unwrap(), RunStatus::Cancelled);
    assert_eq!(
        bench.events.names(),
        names(&[
            "create",
            "ask run",
            "run queued",
            "drop run",
            "a not_run",
            "run cancelled",
        ])
    );
    assert!(bench.launcher.launched().is_empty());
    assert_eq!(bench.step("a").await.status, StepStatus::NotRun);
}

// ---------------------------------------------------------------------- the two tables

/// Case 71 (EN4, EN8): only one row of the table gives `stopped` with
/// `DETAIL_STOPPED_EARLY`: the stop handle was called, the wait answered `Ok` by the
/// signal 15, and the read found no result.
#[test]
fn case_71_the_condition_of_an_attempt_that_was_stopped_early() {
    let result = StepResult {
        format: StepResult::FORMAT,
        run_id: rid().run_id,
        step: key("a"),
        attempt: 1,
        started_at: t0(),
        ended_at: t0(),
        exit: Exit::Signaled { signal: 15 },
        stop: None,
        log_stop: None,
    };
    let waits = || -> Vec<(&'static str, Option<Result<ExitStatus, WaitError>>)> {
        vec![
            ("the signal 15", Some(Ok(ExitStatus::from_raw(15)))),
            ("the signal 9", Some(Ok(ExitStatus::from_raw(9)))),
            ("the exit code 0", Some(Ok(ExitStatus::from_raw(0)))),
            ("the exit code 15", Some(Ok(ExitStatus::from_raw(15 << 8)))),
            (
                "an error",
                Some(Err(WaitError::Wait {
                    pid: 7,
                    source: std::io::Error::other("no wait"),
                })),
            ),
            ("no wait: a watched attempt", None),
        ]
    };
    let reads = || -> Vec<(&'static str, Result<Option<StepResult>, ReadStateError>)> {
        vec![
            ("no result", Ok(None)),
            ("a result", Ok(Some(result.clone()))),
            (
                "an error",
                Err(ReadStateError::Storage(StorageError::Read {
                    path: "result.json".to_owned(),
                    source: std::io::Error::other("no read"),
                })),
            ),
        ]
    };
    let mut rows = 0;
    for stop_called in [true, false] {
        for (wait_name, waited) in waits() {
            for (read_name, read) in reads() {
                let expected =
                    stop_called && wait_name == "the signal 15" && read_name == "no result";
                assert_eq!(
                    stopped_early(stop_called, waited.as_ref(), &read),
                    expected,
                    "stop called: {stop_called}, the wait: {wait_name}, the read: {read_name}"
                );
                rows += 1;
            }
        }
    }
    assert_eq!(rows, 36);
}

/// Case 72 (HO2): which losses must be settled. The run task knows that the wrapper has
/// ended for a loss that it recorded after a wait that answered `Ok`, at the end of a
/// watch, or after `is_alive` answered `Ok(false)`; it does not know it for a loss that
/// it found in the documents, and not for one that it recorded after a wait that failed.
#[test]
fn case_72_which_losses_must_be_settled() {
    let table = [
        (Loss::Found, true),
        (Loss::AfterWait, false),
        (Loss::AfterWatch, false),
        (Loss::AfterFailedWait, true),
        (Loss::Gone, false),
    ];
    for (loss, expected) in table {
        assert_eq!(must_be_settled(loss), expected, "{loss:?}");
    }
}

/// Case 73 (4.4, 4.5): the texts of every variant of `CancelError`, and of
/// `DETAIL_STOPPED_EARLY`.
#[test]
fn case_73_the_texts_of_the_cancel_errors() {
    let run = rid();
    let refused = || StorageError::Read {
        path: "markers".to_owned(),
        source: std::io::Error::other("refused"),
    };
    let id = "2026-12-25T03-00-00Z_0007";
    let table = [
        (
            CancelError::NotFound { run: run.clone() },
            format!("the run {id} is not known"),
        ),
        (
            CancelError::Finished {
                run: run.clone(),
                status: RunStatus::Failed,
            },
            format!("the run {id} is finished as failed and cannot be cancelled"),
        ),
        (
            CancelError::NotActive {
                run: run.clone(),
                status: RunStatus::NeedsAttention,
            },
            format!("the run {id} has the status needs_attention and no marker"),
        ),
        (
            CancelError::Take {
                run: run.clone(),
                source: Box::new(refused()),
            },
            format!("cannot take the run {id}"),
        ),
        (
            CancelError::Read {
                run: run.clone(),
                source: Box::new(ReadStateError::Storage(refused())),
            },
            format!("cannot read the documents of the run {id}"),
        ),
        (
            CancelError::NoRunState { run: run.clone() },
            format!("the run {id} has no run state"),
        ),
        (
            CancelError::NoContext { run: run.clone() },
            format!("the run {id} has no run context"),
        ),
        (
            CancelError::Write {
                run: run.clone(),
                source: Box::new(WriteStateError::NotOwned { run: run.clone() }),
            },
            format!("cannot write the state of the run {id}"),
        ),
    ];
    for (error, expected) in &table {
        let text = error.to_string();
        assert_eq!(text, *expected);
        assert!(text.starts_with(char::is_lowercase), "{text}");
        assert!(!text.ends_with('.'), "{text}");
    }
    // The causes are kept, and the value stays small because each of them is boxed.
    for index in [3, 4, 7] {
        assert!(std::error::Error::source(&table[index].0).is_some());
    }
    assert!(
        size_of::<CancelError>() <= 128,
        "{}",
        size_of::<CancelError>()
    );
    assert_eq!(
        DETAIL_STOPPED_EARLY,
        "the wrapper was stopped before it started the command"
    );
}

// ---------------------------------------------------------------------- the calls of the store

/// Case 74 (CA6.2): a run state with the status `running` and no marker answers
/// `NotActive`. Nothing is written, and the run is not in the list.
#[tokio::test(flavor = "local")]
async fn case_74_a_running_state_without_a_marker_answers_not_active() {
    let bench = Bench::new(ONE).await;
    bench.launcher.auto(&[]);
    let engine = bench.engine();
    let run = engine.start_run(start()).await.unwrap();
    assert_eq!(run.end().await.unwrap(), RunStatus::Success);
    assert!(bench.files_active().await.is_empty());
    // The state of a run that lost its marker: written here as no store would write it.
    let mut state = bench.run().await;
    state.status = RunStatus::Running;
    state.ended_at = None;
    let file = format!("{}/run.json", bench.files.run_files(&rid()).dir);
    std::fs::write(&file, state.to_json().unwrap()).unwrap();
    let writes = bench.events.names().len();

    let answer = engine.cancel(&rid(), bob()).await;

    assert!(
        matches!(
            &answer,
            Err(CancelError::NotActive { run, status: RunStatus::Running }) if *run == rid()
        ),
        "{answer:?}"
    );
    assert_eq!(bench.events.names().len(), writes);
    assert!(!engine.held.holds(&rid()));
    assert_eq!(bench.run().await, state);
}

/// Case 74 (CA6.1, CA7): a store that refuses `take_run` gives `Take`, nothing else is
/// asked of the store, and the run is not in the list afterwards.
#[tokio::test(flavor = "local")]
async fn case_74_a_refused_take_answers_take_and_leaves_the_list() {
    let bench = Bench::new(ONE).await;
    seed_one(&bench).await;
    let engine = bench.engine();
    bench.store.fail("take_run");

    let answer = engine.cancel(&rid(), bob()).await;

    assert!(
        matches!(&answer, Err(CancelError::Take { run, .. }) if *run == rid()),
        "{answer:?}"
    );
    assert_eq!(*bench.store.calls.borrow(), names(&["take_run"]));
    assert!(bench.events.names().is_empty());
    assert!(!engine.held.holds(&rid()));
    assert_eq!(bench.files_active().await, [rid()]);
    assert!(requests(&bench, &rid()).await.is_empty());
}

/// Case 74 (CA8): a `cancel` of a run that is not in the list asks `take_run`,
/// `run_state`, `run_context`, `workflow_copy` and `step_states` once each, in that order,
/// writes the run state once, and reads no workflow record.
#[tokio::test(flavor = "local")]
async fn case_74_the_store_calls_of_a_cancel_that_takes_a_run() {
    let bench = Bench::new(ONE).await;
    seed_one(&bench).await;
    let gate = bench.gate();
    let engine = bench.gated(&gate);

    let answer = engine.cancel(&rid(), bob()).await.unwrap();

    // At the answer: the run task has not run yet.
    assert_eq!(
        *bench.store.calls.borrow(),
        names(&[
            "take_run",
            "run_state",
            "run_context",
            "workflow_copy",
            "step_states",
        ])
    );
    assert_eq!(bench.events.names(), names(&["run running"]));
    assert!(bench.store.results_read.borrow().is_empty());
    let Cancel::Driven(started) = answer else {
        panic!("{answer:?}");
    };
    assert!(started.summary().cancel_requested);
    assert!(engine.held.holds(&rid()));

    gate.grant("run");
    assert_eq!(started.end().await.unwrap(), RunStatus::Cancelled);
    assert_eq!(bench.store.calls.borrow().len(), 5);
    assert_eq!(
        bench.events.names(),
        names(&[
            "run running",
            "ask run",
            "a not_run",
            "run cancelled",
            "drop run",
        ])
    );
}

/// Case 74 (CA2, CA8): a `cancel` of a driven run asks the store for one write and for
/// nothing else, and a second `cancel` asks for nothing at all and does not read the clock.
#[tokio::test(flavor = "local")]
async fn case_74_the_store_calls_of_a_cancel_of_a_driven_run() {
    let bench = Bench::new(ONE).await;
    let engine = bench.engine();
    let run = engine.start_run(start()).await.unwrap();
    bench.events.seen_times("a running", 2).await;
    bench.store.calls.borrow_mut().clear();
    let before = bench.events.names();

    let first = engine.cancel(&rid(), bob()).await.unwrap();

    assert!(matches!(first, Cancel::Requested(_)), "{first:?}");
    assert!(bench.store.calls.borrow().is_empty());
    let mut expected = before.clone();
    expected.push("run running".to_owned());
    assert_eq!(bench.events.names(), expected);

    bench.clock.advance(Duration::from_secs(5));
    let second = engine.cancel(&rid(), Actor::Daemon).await.unwrap();
    assert!(matches!(second, Cancel::Requested(_)), "{second:?}");
    assert_eq!(second.summary(), first.summary());
    assert!(bench.store.calls.borrow().is_empty());
    assert_eq!(bench.events.names(), expected);
    let recorded = requests(&bench, &rid()).await;
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].at, t0());

    bench.events.seen("stop a").await;
    bench.launcher.end("a", 0);
    assert_eq!(run.end().await.unwrap(), RunStatus::Cancelled);
    assert_eq!(bench.events.count("stop a"), 1);
}

// ---------------------------------------------------------------------- a broken run

/// MK3, first sentence (design review 2, section 2.5 of its ruling): a broken run in
/// which a step still waits gets no mark at a cancel. The step that runs is asked to stop
/// once, and no state of a waiting step is written before the run task ends with its
/// error.
#[tokio::test(flavor = "local")]
async fn mk3_a_broken_run_makes_the_stops_and_no_mark() {
    let bench = Bench::new(
        "steps:\n  - {id: a, run: echo a}\n  - {id: b, run: echo b, needs: [a]}\n  - {id: c, run: echo c}\n  - {id: d, run: echo d, needs: [c]}\n",
    )
    .await;
    bench.store.refuse("c running");
    let engine = bench.engine();
    let run = engine.start_run(start()).await.unwrap();
    bench.events.seen("c running").await;
    assert_eq!(bench.launcher.launched(), ["a"]);

    let answer = engine.cancel(&rid(), bob()).await.unwrap();
    assert!(matches!(answer, Cancel::Requested(_)), "{answer:?}");
    bench.events.seen("stop a").await;
    bench.launcher.end("a", 0);
    let error = run.end().await.unwrap_err();

    assert!(matches!(error, RunError::WriteStepState { step, .. } if step == key("c")));
    assert_eq!(
        bench.events.after("c running"),
        names(&["run running", "stop a", "a success"])
    );
    assert_eq!(bench.step("b").await.status, StepStatus::Waiting);
    assert_eq!(bench.step("c").await.status, StepStatus::Waiting);
    assert_eq!(bench.step("d").await.status, StepStatus::Waiting);
    let state = bench.run().await;
    assert_eq!(state.status, RunStatus::Running);
    assert_eq!(state.requests.len(), 1);
    assert_eq!(bench.files_active().await, [rid()]);
}

// ---------------------------------------------------------------------- the log

fn run_with(entropy: u32) -> (RunRef, String) {
    let id = RunId::new(t0(), entropy).to_string();
    (run_of(&id), id)
}

fn lines_at(id: &str, level: log::Level) -> Vec<String> {
    RECORDER
        .lines_of(id)
        .into_iter()
        .filter(|(found, _)| *found == level)
        .map(|(_, line)| line)
        .collect()
}

/// Case 76 (LG1, LG2, LG3): one `info` line for a request that is recorded and none for a
/// second call; a `warn` line for a stop request of a stop handle that failed; the line
/// of the end of the run names `cancelled`.
#[tokio::test(flavor = "local")]
async fn case_76_the_log_of_a_cancel_of_a_driven_run() {
    record_the_log();
    let bench = Bench::new(ONE).await;
    bench.launcher.fail_stops();
    let engine = bench.engine();
    let (run_ref, id) = run_with(2041);
    let run = engine
        .start_run(RunStart::manual(
            demo(),
            w(),
            Actor::Daemon,
            interval(),
            2041,
        ))
        .await
        .unwrap();
    assert_eq!(run.run_ref(), run_ref);
    bench.events.seen_times("a running", 2).await;

    engine.cancel(&run_ref, bob()).await.unwrap();
    engine.cancel(&run_ref, Actor::Daemon).await.unwrap();
    bench.events.seen("stop a").await;
    bench.launcher.end("a", 0);
    assert_eq!(run.end().await.unwrap(), RunStatus::Cancelled);

    let head = format!("run {id} of the workflow w in the space demo");
    let info = lines_at(&id, log::Level::Info);
    let asked: Vec<&String> = info
        .iter()
        .filter(|line| line.contains("the cancel was requested"))
        .collect();
    assert_eq!(
        asked,
        [&format!("{head}: the cancel was requested by the user bob")]
    );
    assert!(
        info.contains(&format!("{head}: ended as cancelled")),
        "{info:?}"
    );

    let warnings = lines_at(&id, log::Level::Warn);
    assert_eq!(
        warnings,
        [format!(
            "{head}, step a: the stop request failed: refusing to signal process 2147483647: it is not a wrapper"
        )]
    );
    for (_, line) in RECORDER.lines_of(&id) {
        assert!(!line.chars().any(char::is_control), "{line:?}");
    }
}

/// Case 76 (LG1, LG2): a run that is given up is logged at `warn`, with the reason, and so
/// is a stop request through a process that failed. The request of such a run is logged
/// once, and names the daemon when the daemon asked.
#[tokio::test(flavor = "local")]
async fn case_76_the_log_of_a_run_that_is_given_up() {
    record_the_log();
    let bench = Bench::new(ONE).await;
    bench.launcher.fail_stops();
    let (run, id) = run_with(2042);
    // A workflow copy that is no workflow, and a step whose attempt is open.
    let mut running = step(&run, "a", StepStatus::Running);
    let mut attempt = open(1, t0());
    attempt.process = Some(ProcessRef {
        pid: 2_000_000_001,
        start: "stand-in".to_owned(),
    });
    running.attempts.push(attempt);
    seed(&bench, &run, b"steps: [", vec![running.clone()]).await;
    let engine = bench.engine();

    let answer = engine.cancel(&run, Actor::Daemon).await.unwrap();

    let Cancel::GivenUp(summary) = &answer else {
        panic!("{answer:?}");
    };
    assert_eq!(summary.status, RunStatus::Cancelled);
    assert!(summary.cancel_requested);
    assert_eq!(
        bench.events.names(),
        names(&["run running", "request_stop 2000000001", "run cancelled"])
    );
    assert!(!engine.held.holds(&run));
    assert!(bench.files_active().await.is_empty());
    // No step state is written: the step stays as it was found.
    let found = bench.files.step_state(&run, &key("a")).await.unwrap();
    assert_eq!(found, Some(running));

    let head = format!("run {id} of the workflow w in the space demo");
    assert_eq!(
        lines_at(&id, log::Level::Info),
        [format!("{head}: the cancel was requested by the daemon")]
    );
    let warnings = lines_at(&id, log::Level::Warn);
    assert_eq!(warnings.len(), 2, "{warnings:?}");
    assert!(
        warnings[0].starts_with(&format!(
            "{head} is given up and written as cancelled: the workflow copy is not valid: "
        )),
        "{warnings:?}"
    );
    assert_eq!(
        warnings[1],
        format!(
            "{head}, step a: the stop request failed: refusing to signal process 2000000001: it is not a wrapper"
        )
    );
}

// ---------------------------------------------------------------------- the engine of the daemon

/// A history that is not the default one.
struct EmptyHistory;

impl HistoryStore for EmptyHistory {
    async fn list_runs(&self, _query: &RunQuery) -> Result<RunPage, ListRunsError> {
        Ok(RunPage {
            answer: RunListResponse {
                runs: Vec::new(),
                next: None,
            },
            cut: false,
            unlisted: Vec::new(),
            foreign: ForeignEntries::default(),
        })
    }
}

/// A checker that is not the default one.
struct PassingChecker;

impl ResultChecker for PassingChecker {
    type Error = std::convert::Infallible;

    async fn check(&self, _request: &CheckRequest) -> Result<CheckVerdict, Self::Error> {
        Ok(CheckVerdict::Passed)
    }
}

/// Case 105 (DC1, 4.3): an engine on which `with_gate`, `with_history` and `with_checker`
/// were called, each with a type that is not the default, has `cancel`; the call answers
/// `NotFound` for a run that is not known.
#[tokio::test(flavor = "local")]
async fn case_105_cancel_on_the_engine_of_the_daemon() {
    let bench = Bench::new(ONE).await;
    let gate = bench.gate();
    let engine = bench
        .engine()
        .with_gate(Rc::clone(&gate))
        .with_history(Rc::new(EmptyHistory))
        .with_checker(Rc::new(PassingChecker));

    let answer = engine.cancel(&rid(), bob()).await;

    assert!(
        matches!(&answer, Err(CancelError::NotFound { run }) if *run == rid()),
        "{answer:?}"
    );
    assert!(bench.events.names().is_empty());
    assert!(!engine.held.holds(&rid()));
}

// ---------------------------------------------------------------------- a run that is being taken up

/// Case 106 (a) (CA4): an `adopt` of a run is under way, held in a read. A `cancel` of
/// that run does not answer; when the `adopt` has answered `Driven`, the `cancel` answers
/// `Requested`, and the request was recorded once.
#[tokio::test(flavor = "local")]
async fn case_106_a_cancel_waits_for_an_adopt_that_is_under_way() {
    let bench = Bench::new(ONE).await;
    seed_one(&bench).await;
    let gate = bench.gate();
    let engine = bench.gated(&gate);
    bench.store.hold("run_state");
    let adopting = {
        let engine = engine.clone();
        tokio::task::spawn_local(async move { engine.adopt(&rid()).await })
    };
    bench.events.seen("hold run_state").await;

    let call = {
        let engine = engine.clone();
        tokio::task::spawn_local(async move { engine.cancel(&rid(), bob()).await })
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
    assert!(!started.summary().cancel_requested);
    let answer = call.await.unwrap().unwrap();
    assert!(matches!(answer, Cancel::Requested(_)), "{answer:?}");
    assert!(answer.summary().cancel_requested);
    // The `cancel` read nothing: the run was taken once.
    assert_eq!(bench.store.calls.borrow().len(), 5);

    gate.grant("run");
    assert_eq!(started.end().await.unwrap(), RunStatus::Cancelled);
    assert_eq!(requests(&bench, &rid()).await.len(), 1);
    assert_eq!(bench.events.count("run running"), 1);
}

/// Case 106 (b) (CA4): a `cancel` of a run that is not in the list is held in a read. A
/// second `cancel` does not answer; when the first has answered `Driven`, the second
/// answers `Requested`, and the state holds one request.
#[tokio::test(flavor = "local")]
async fn case_106_b_cancel_waits_for_a_cancel_that_is_taking_the_run_up() {
    let bench = Bench::new(ONE).await;
    seed_one(&bench).await;
    let gate = bench.gate();
    let engine = bench.gated(&gate);
    bench.store.hold("run_context");
    let first = {
        let engine = engine.clone();
        tokio::task::spawn_local(async move { engine.cancel(&rid(), bob()).await })
    };
    bench.events.seen("hold run_context").await;

    let second = {
        let engine = engine.clone();
        tokio::task::spawn_local(async move { engine.cancel(&rid(), Actor::Daemon).await })
    };
    turns().await;
    assert!(!first.is_finished());
    assert!(!second.is_finished());

    bench.store.release("run_context");
    let first = first.await.unwrap();
    let Ok(Cancel::Driven(started)) = first else {
        panic!("{first:?}");
    };
    let second = second.await.unwrap().unwrap();
    assert!(matches!(second, Cancel::Requested(_)), "{second:?}");
    assert_eq!(second.summary(), started.summary());
    assert_eq!(bench.store.calls.borrow().len(), 5);

    gate.grant("run");
    assert_eq!(started.end().await.unwrap(), RunStatus::Cancelled);
    let recorded = requests(&bench, &rid()).await;
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].by, bob());
}

/// Case 106 (c) (CA4, CA6): the `adopt` that is under way ends with an error. The `cancel`
/// that waited takes the run up itself and answers by CA6; it answers no error for the
/// moment at which it found the run being taken up.
#[tokio::test(flavor = "local")]
async fn case_106_c_cancel_takes_the_run_up_after_an_adopt_that_failed() {
    let bench = Bench::new(ONE).await;
    seed_one(&bench).await;
    let gate = bench.gate();
    let engine = bench.gated(&gate);
    bench.store.hold("run_state");
    bench.store.fail("step_states");
    let adopting = {
        let engine = engine.clone();
        tokio::task::spawn_local(async move { engine.adopt(&rid()).await })
    };
    bench.events.seen("hold run_state").await;

    let call = {
        let engine = engine.clone();
        tokio::task::spawn_local(async move { engine.cancel(&rid(), bob()).await })
    };
    turns().await;
    assert!(!call.is_finished());

    bench.store.release("run_state");
    let adopted = adopting.await.unwrap();
    assert!(
        matches!(&adopted, Err(AdoptError::Read { run, .. }) if *run == rid()),
        "{adopted:?}"
    );
    let answer = call.await.unwrap();
    let Ok(Cancel::Driven(started)) = answer else {
        panic!("{answer:?}");
    };
    assert!(started.summary().cancel_requested);

    gate.grant("run");
    assert_eq!(started.end().await.unwrap(), RunStatus::Cancelled);
    assert_eq!(requests(&bench, &rid()).await.len(), 1);
    assert!(bench.files_active().await.is_empty());
}
