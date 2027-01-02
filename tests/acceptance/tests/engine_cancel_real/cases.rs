//! The cases 64 to 66.

use std::path::Path;

use pero_acceptance::{poll_until, t0, wait_wrapper, within};
use pero_contracts::Duration;
use pero_contracts::api::RunRef;
use pero_contracts::state::{
    Actor, Attempt, Exit, FailureReason, RunRequest, RunRequestKind, RunState, RunStatus,
    StepStatus, StopCause,
};
use pero_engine::{Cancel, CancelError, RunError, StartedRun, WATCH_POLL};
use pero_state::RunStore;
use pero_wrapper::GROUP_POLL;
use tokio::task::JoinHandle;

use crate::seeding::{Seeding, adopted, att, create_folder, ended, start_wrapper};
use crate::support::{Real, RealEngine, rid_ref};

/// The workflow of case 64: the command ends by itself after 25 seconds.
const SLEEPS: &str =
    "steps:\n  - id: a\n    run: echo ready > \"$PERO_OUTPUT_DIR/ready.txt\"; exec sleep 25\n";

/// The workflow of case 65: the step has the grace 10 s, and its command ignores the
/// termination signal, counts its turns and ends by itself after 250 of them.
const IGNORES: &str = "steps:\n  - id: a\n    grace: 10s\n    run: trap '' TERM; echo ready > \"$PERO_OUTPUT_DIR/ready.txt\"; i=0; while [ \"$i\" -lt 250 ]; do i=$((i+1)); sleep 0.1; done\n";

/// The command of case 66: it writes `ready` into its output folder, counts its turns and
/// ends by itself after 250 of them.
const COUNTS: &str = "echo ready > \"$PERO_OUTPUT_DIR/ready\"; i=0; while [ \"$i\" -lt 250 ]; do i=$((i+1)); sleep 0.1; done";

/// The workflow of case 66: one step `a` with the command [`COUNTS`].
fn counting_workflow() -> String {
    format!("steps:\n  - id: a\n    run: {COUNTS}\n")
}

/// Who asks for the cancel. The user is made up.
fn by() -> Actor {
    Actor::User {
        name: "carol".to_owned(),
    }
}

/// `start_run` with the start of the fixture, on this engine, under `within`.
async fn started(engine: &RealEngine) -> StartedRun {
    match within("the answer of start_run", engine.start_run(Real::start())).await {
        Ok(run) => run,
        Err(error) => panic!("start_run failed: {error:?}"),
    }
}

/// `cancel` of the run `RID` under `within`.
async fn cancel(engine: &RealEngine) -> Result<Cancel, CancelError> {
    within("the answer of cancel", engine.cancel(&rid_ref(), by())).await
}

/// Fails unless the answer is `Ok(Cancel::Requested(_))`.
fn assert_requested(answer: Result<Cancel, CancelError>) {
    assert!(matches!(answer, Ok(Cancel::Requested(_))), "{answer:?}");
}

/// Waits until this file of the output folder of `a` is there.
async fn ready(real: &Real, name: &str) {
    let file = format!("{}/{name}", real.step_files("a").output_dir);
    poll_until("the file of the command that says it is ready", || {
        Path::new(&file).is_file().then_some(())
    })
    .await;
}

/// Waits for the end of the run. At every poll that finds the run unfinished, the clock of
/// the sandbox moves by `GROUP_POLL`.
async fn the_end(
    real: &Real,
    end: JoinHandle<Result<RunStatus, RunError>>,
) -> Result<RunStatus, RunError> {
    poll_until("the end of the run", || {
        if end.is_finished() {
            return Some(());
        }
        real.sandbox.clock().advance(GROUP_POLL);
        None
    })
    .await;
    match within("the answer of the task that awaits the end", end).await {
        Ok(answer) => answer,
        Err(error) => panic!("the task that awaits the end of the run failed: {error}"),
    }
}

/// Fails unless the run ended with `Ok(Cancelled)`.
fn assert_cancelled(answer: Result<RunStatus, RunError>) {
    match answer {
        Ok(status) => assert_eq!(
            status,
            RunStatus::Cancelled,
            "the status that end() answered"
        ),
        Err(error) => panic!("end() answered with an error: {error:?}"),
    }
}

/// The one attempt of `a`, which the case expects to be `failed`.
async fn the_attempt_of_the_failed_step(real: &Real) -> Attempt {
    let a = real.stored_step("a").await;
    assert_eq!(a.status, StepStatus::Failed);
    let [attempt] = a.attempts.as_slice() else {
        panic!("a has not one attempt: {a:?}");
    };
    attempt.clone()
}

/// The run state that the store holds.
async fn stored_run(real: &Real) -> RunState {
    let run = rid_ref();
    match within("the run state of the store", real.store.run_state(&run)).await {
        Ok(Some(state)) => state,
        other => panic!("the store has no state of the run: {other:?}"),
    }
}

// ------------------------------------------------------------------ case 64

#[tokio::test(flavor = "local")]
async fn case_64_the_stop_reaches_the_command() {
    let real = Real::new(SLEEPS).await;
    let engine = real.engine();
    let run = started(&engine).await;
    let end = tokio::task::spawn_local(run.end());
    ready(&real, "ready.txt").await;

    assert_requested(cancel(&engine).await);

    assert_cancelled(the_end(&real, end).await);
    let result = real.stored_result("a").await;
    assert_eq!(result.stop, Some(StopCause::Requested));
    // The signal is 15, or 9 on a machine so slow that the grace passed first.
    let signal = match result.exit {
        Exit::Signaled { signal } => signal,
        other => panic!("the result of the attempt names no signal: {other:?}"),
    };
    assert!(signal == 15 || signal == 9, "the signal {signal}");
    let attempt = the_attempt_of_the_failed_step(&real).await;
    assert_eq!(attempt.reason, Some(FailureReason::Stopped));
    assert_eq!(attempt.signal, Some(signal));
    assert_eq!(attempt.ended_at, Some(result.ended_at));
    let stored = stored_run(&real).await;
    assert_eq!(stored.status, RunStatus::Cancelled);
    // One request: the cancel by `by`, at the time of the engine clock, which stands at T0.
    let request = RunRequest {
        kind: RunRequestKind::Cancel,
        by: by(),
        at: t0(),
    };
    assert_eq!(stored.requests, vec![request]);
    assert_eq!(real.active().await, Vec::<RunRef>::new());
}

// ------------------------------------------------------------------ case 65

#[tokio::test(flavor = "local")]
async fn case_65_the_grace() {
    let real = Real::new(IGNORES).await;
    let engine = real.engine();
    let run = started(&engine).await;
    let end = tokio::task::spawn_local(run.end());
    ready(&real, "ready.txt").await;

    assert_requested(cancel(&engine).await);
    // The grace passes on the clock of the wrapper, which is the clock file of the sandbox.
    let Some(grace) = t0().checked_add(Duration::from_secs(10)) else {
        panic!("T0 + 10 s is no timestamp");
    };
    real.sandbox.clock().set(grace);

    assert_cancelled(the_end(&real, end).await);
    // The exit is not asserted: it is one by the signal 9, or one with a code when the
    // command ended by itself first.
    let result = real.stored_result("a").await;
    assert_eq!(result.stop, Some(StopCause::Requested));
    assert!(
        result.ended_at >= grace,
        "the attempt ended at {}, before the grace had passed",
        result.ended_at
    );
    let attempt = the_attempt_of_the_failed_step(&real).await;
    assert_eq!(attempt.reason, Some(FailureReason::Stopped));
}

// ------------------------------------------------------------------ case 66

#[tokio::test(flavor = "local")]
async fn case_66_a_watched_attempt_is_stopped_through_its_process() {
    let body = counting_workflow();
    let real = Real::new(&body).await;
    // The start of the frozen case 47 of `engine_adopt_real`: the run and the output folder
    // of `a` are created, the test starts the wrapper of the attempt 1 of `a` through the
    // launcher of the sandbox, and the seeding store writes `a` as `running` with the process
    // of that wrapper, and the run as `running`.
    let seeding = Seeding::create(&real, &body).await;
    create_folder(&real.step_files("a").output_dir);
    let files = att(&real, 1);
    let (wrapper, process) = start_wrapper(
        &real,
        COUNTS,
        real.env("a"),
        &files.result_file,
        &files.log_file,
    )
    .await;
    seeding.running_with(&real, COUNTS, &process).await;
    let engine = real.engine();
    let run = adopted(&engine).await;
    within(
        "the look of the watch and its next wait",
        real.clock.wait_for_pending(1),
    )
    .await;
    ready(&real, "ready").await;

    // The process that the product signals is the wrapper that the test started and holds.
    assert_requested(cancel(&engine).await);

    poll_until("the result file of the attempt", || {
        if Path::new(&files.result_file).is_file() {
            return Some(());
        }
        real.sandbox.clock().advance(GROUP_POLL);
        None
    })
    .await;
    // A wait of the watch passes on the clock of the engine.
    within(
        "the look of the watch and its next wait",
        real.clock.wait_for_pending(1),
    )
    .await;
    real.clock.advance(WATCH_POLL);

    assert_cancelled(ended(run).await);
    let result = real.stored_result("a").await;
    assert_eq!(result.stop, Some(StopCause::Requested));
    let attempt = the_attempt_of_the_failed_step(&real).await;
    assert_eq!(attempt.reason, Some(FailureReason::Stopped));
    wait_wrapper(wrapper).await;
}
