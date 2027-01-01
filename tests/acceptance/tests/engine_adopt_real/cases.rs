//! The cases 46 to 48.

use std::fs;

use pero_acceptance::{wait_wrapper, within};
use pero_contracts::api::RunRef;
use pero_contracts::state::{FailureReason, RunStatus, StepStatus};
use pero_engine::{DETAIL_NO_RESULT, WATCH_POLL};

use crate::kit::{
    AGAIN, ONE, Seeding, WAITS_FOR_GO, adopted, att, create_folder, ended, path_only,
    start_wrapper, utf8, waiting_workflow,
};
use crate::support::Real;

/// Fails unless the run ended with `Ok(Success)`.
fn assert_success(answer: Result<RunStatus, pero_engine::RunError>) {
    match answer {
        Ok(status) => assert_eq!(status, RunStatus::Success, "the status that end() answered"),
        Err(error) => panic!("end() answered with an error: {error:?}"),
    }
}

/// Seeds the run of `body` and starts a wrapper for the attempt 1 of `a` as case 46 says:
/// the run and the output folder of `a` are created, the wrapper gets this command, the
/// environment `ENV(a)` and the files of `ATT(a, 1)`, and the seeding store then writes `a`
/// as `running` with the process of that wrapper, and the run as `running`.
async fn a_wrapper_of_an_earlier_daemon(
    real: &Real,
    body: &str,
    command: &str,
) -> (pero_wrapper::StartedStep, pero_contracts::state::ProcessRef) {
    let seeding = Seeding::create(real, body).await;
    create_folder(&real.step_files("a").output_dir);
    let files = att(real, 1);
    let (started, process) = start_wrapper(
        real,
        command,
        real.env("a"),
        &files.result_file,
        &files.log_file,
    )
    .await;
    seeding.running_with(real, command, &process).await;
    (started, process)
}

#[tokio::test(flavor = "local")]
async fn case_46_a_result_that_was_written_while_no_daemon_watched() {
    let real = Real::new(ONE).await;
    let (started, process) = a_wrapper_of_an_earlier_daemon(&real, ONE, "echo a").await;
    wait_wrapper(started).await;
    let engine = real.engine();

    let run = adopted(&engine).await;
    assert_success(ended(run).await);
    assert_eq!(real.clock.pending_sleeps(), 0);

    let a = real.stored_step("a").await;
    assert_eq!(a.status, StepStatus::Success);
    let [attempt] = a.attempts.as_slice() else {
        panic!("a has not one attempt: {a:?}");
    };
    assert_eq!(attempt.exit_code, Some(0));
    assert_eq!(attempt.process, Some(process));
    let result = real.stored_result("a").await;
    assert_eq!(attempt.ended_at, Some(result.ended_at));
    assert_eq!(attempt.log_stop, result.log_stop);
    assert_eq!(real.active().await, Vec::<RunRef>::new());
}

#[tokio::test(flavor = "local")]
async fn case_47_a_wrapper_that_still_runs_when_the_run_is_adopted() {
    let body = waiting_workflow();
    let real = Real::new(&body).await;
    let (started, _) = a_wrapper_of_an_earlier_daemon(&real, &body, WAITS_FOR_GO).await;
    let seeded = real.stored_step("a").await;
    let engine = real.engine();

    let run = adopted(&engine).await;
    within(
        "the look of the watch and its next wait",
        real.clock.wait_for_pending(1),
    )
    .await;
    // The real liveness check answered that the wrapper lives.
    let a = real.stored_step("a").await;
    assert_eq!(a.status, StepStatus::Running);
    assert_eq!(a, seeded);

    let go = format!("{}/go", real.step_files("a").output_dir);
    if let Err(error) = fs::write(&go, b"") {
        panic!("cannot create the file {go}: {error}");
    }
    wait_wrapper(started).await;
    real.clock.advance(WATCH_POLL);
    assert_success(ended(run).await);

    let a = real.stored_step("a").await;
    assert_eq!(a.status, StepStatus::Success);
    let [attempt] = a.attempts.as_slice() else {
        panic!("a has not one attempt: {a:?}");
    };
    assert_eq!(attempt.exit_code, Some(0));
}

#[tokio::test(flavor = "local")]
async fn case_48_a_wrapper_that_is_gone_and_a_restart_with_a_real_wrapper() {
    let real = Real::new(AGAIN).await;
    // A wrapper outside the run, whose process reference names a process that has ended.
    let Some(root) = real.sandbox.apps_root().parent() else {
        panic!("the apps root of the sandbox has no parent");
    };
    let scratch = utf8(&root.join("scratch"));
    create_folder(&scratch);
    let (started, process) = start_wrapper(
        &real,
        "true",
        path_only(),
        &format!("{scratch}/result.json"),
        &format!("{scratch}/log"),
    )
    .await;
    wait_wrapper(started).await;

    let seeding = Seeding::create(&real, AGAIN).await;
    seeding
        .running_with(&real, "echo again > \"$PERO_OUTPUT_DIR/out\"", &process)
        .await;
    let engine = real.engine();

    let run = adopted(&engine).await;
    assert_success(ended(run).await);

    let a = real.stored_step("a").await;
    let [first, second] = a.attempts.as_slice() else {
        panic!("a has not two attempts: {a:?}");
    };
    assert_eq!(first.reason, Some(FailureReason::Lost));
    assert_eq!(first.detail.as_deref(), Some(DETAIL_NO_RESULT));
    assert_eq!(second.exit_code, Some(0));
    assert!(second.process.is_some(), "{second:?}");
    assert_ne!(second.process, first.process);
    assert_eq!(real.output("a", "out"), b"again\n".to_vec());
    assert_eq!(real.active().await, Vec::<RunRef>::new());
}
