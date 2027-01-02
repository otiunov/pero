//! The cases 50 and 51.

use std::fs;
use std::path::Path;

use pero_acceptance::wait_wrapper;
use pero_contracts::api::RunRef;
use pero_contracts::state::{FailureReason, RunRequestKind, RunStatus, StepStatus};
use pero_engine::{DETAIL_NO_RESULT, ResumeError, RunError, StartedRun};

use crate::adopt_kit::{
    Seeding, WAITS_FOR_GO, adopted, att, create_folder, ended, path_only, start_wrapper, utf8,
    waiting_workflow,
};
use crate::kit::{ONCE, WRITES_AGAIN, bob, recorded_as_lost, resume, stored_run};
use crate::support::{Real, rid_ref};

/// Fails unless `end()` answered `Ok(expected)`.
fn assert_ended(answer: Result<RunStatus, RunError>, expected: RunStatus) {
    match answer {
        Ok(status) => assert_eq!(status, expected, "the status that end() answered"),
        Err(error) => panic!("end() answered with an error: {error:?}"),
    }
}

/// The run of an answer of `resume` that the case expects to be `Ok(run)`.
fn resumed(answer: Result<StartedRun, ResumeError>) -> StartedRun {
    match answer {
        Ok(run) => run,
        Err(error) => panic!("resume did not answer Ok: {error:?}"),
    }
}

#[tokio::test(flavor = "local")]
async fn case_50_a_wrapper_that_is_gone_and_the_new_attempt_with_a_real_wrapper() {
    let real = Real::new(ONCE).await;
    // As the frozen case 48 of `engine_adopt_real`: a wrapper outside the run, whose process
    // reference names a process that has ended.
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

    let seeding = Seeding::create(&real, ONCE).await;
    seeding.running_with(&real, WRITES_AGAIN, &process).await;
    let engine = real.engine();

    let found = adopted(&engine).await;
    assert_ended(ended(found).await, RunStatus::NeedsAttention);
    assert_eq!(real.stored_step("a").await.status, StepStatus::Lost);

    // The liveness check of the real launcher answers that the wrapper is gone.
    let run = resumed(resume(&engine).await);
    assert_ended(ended(run).await, RunStatus::Success);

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
    let stored = stored_run(&real).await;
    assert_eq!(stored.status, RunStatus::Success);
    let [request] = stored.requests.as_slice() else {
        panic!("the run has not one request: {stored:?}");
    };
    assert_eq!(request.kind, RunRequestKind::Resume);
    assert_eq!(request.by, bob());
    assert_eq!(real.active().await, Vec::<RunRef>::new());
}

#[tokio::test(flavor = "local")]
async fn case_51_a_wrapper_that_lives_refuses_and_its_late_result_is_not_read() {
    let body = waiting_workflow();
    let real = Real::new(&body).await;
    // As the frozen case 47 of `engine_adopt_real`: a wrapper for the attempt 1 of `a`, with
    // the environment `ENV(a)` and the files of `ATT(a, 1)`, and `a` seeded open with the
    // process of that wrapper.
    let seeding = Seeding::create(&real, &body).await;
    create_folder(&real.step_files("a").output_dir);
    let files = att(&real, 1);
    let (started, process) = start_wrapper(
        &real,
        WAITS_FOR_GO,
        real.env("a"),
        &files.result_file,
        &files.log_file,
    )
    .await;
    seeding.running_with(&real, WAITS_FOR_GO, &process).await;
    // An earlier daemon recorded `a` as lost by the time rule, while its wrapper lives.
    let (lost, resting) = recorded_as_lost(&real).await;
    let engine = real.engine();

    let answer = resume(&engine).await;

    // The process that the product asked about is the wrapper that the test started and
    // holds.
    match answer {
        Err(ResumeError::StepAlive { step, .. }) => assert_eq!(step.as_str(), "a"),
        other => panic!("resume did not answer Err(StepAlive): {other:?}"),
    }
    assert_eq!(real.stored_step("a").await, lost);
    assert_eq!(stored_run(&real).await, resting);
    assert_eq!(real.active().await, vec![rid_ref()]);

    let go = format!("{}/go", real.step_files("a").output_dir);
    if let Err(error) = fs::write(&go, b"") {
        panic!("cannot create the file {go}: {error}");
    }
    wait_wrapper(started).await;
    assert!(
        Path::new(&files.result_file).is_file(),
        "no result file of the attempt 1 of a at {}",
        files.result_file
    );

    let run = resumed(resume(&engine).await);
    assert_ended(ended(run).await, RunStatus::Success);

    let a = real.stored_step("a").await;
    let [first, second] = a.attempts.as_slice() else {
        panic!("a has not two attempts: {a:?}");
    };
    // Still lost, although its result file says that the command ended with the code 0.
    assert_eq!(Some(first), lost.attempts.first());
    assert_eq!(first.reason, Some(FailureReason::Lost));
    assert_eq!(second.exit_code, Some(0));
    assert!(second.process.is_some(), "{second:?}");
    assert_ne!(second.process, first.process);
    let stored = stored_run(&real).await;
    assert_eq!(stored.status, RunStatus::Success);
    assert_eq!(stored.requests.len(), 1, "{stored:?}");
}
