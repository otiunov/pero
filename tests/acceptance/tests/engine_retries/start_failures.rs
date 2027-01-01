//! Attempts that do not start, and their retries: the cases 10 to 12 (specification, RT1,
//! RT3, WT4 and WT5).

use pero_config::resolve_workdir;
use pero_contracts::Timestamp;
use pero_contracts::state::{RunStatus, StepState, StepStatus};
use pero_engine::{StepStartError, error_line};

use crate::kit::{
    RETRY3, WDR, att, end_attempt, launches_of, start_failure, state_of, succeeded, waits,
    write_named, writes_named,
};
use crate::support::{
    Fixture, assert_status, at, ended, exited, names, start, started, step_state,
};

/// The `retry_at` of the write number `index` of the name `a waiting_for_retry`.
fn retry_at(fx: &Fixture, index: usize) -> Timestamp {
    let writes = writes_named(fx, "a waiting_for_retry");
    let Some(write) = writes.get(index) else {
        panic!(
            "no write a waiting_for_retry number {index}: {:?}",
            fx.names()
        );
    };
    match write.retry_at {
        Some(retry_at) => retry_at,
        None => panic!("the write a waiting_for_retry number {index} has no retry_at: {write:?}"),
    }
}

#[tokio::test(flavor = "local")]
async fn case_10_a_launcher_that_refuses_every_start() {
    let fx = Fixture::new(RETRY3).await;
    fx.launcher.refuse("a");

    let run = started(&fx.engine(), start()).await;
    // After each `a waiting_for_retry` the clock is moved to its `retry_at`.
    fx.seen("a waiting_for_retry").await;
    let first = retry_at(&fx, 0);
    fx.clock.set(first);
    fx.seen_times("a waiting_for_retry", 2).await;
    let second = retry_at(&fx, 1);
    fx.clock.set(second);
    let answer = ended(run).await;

    assert_status(answer, RunStatus::Failed);
    fx.settle().await;
    assert_eq!(
        fx.names(),
        names(&[
            "create",
            "run running",
            "a running",
            "start a",
            "a waiting_for_retry",
            "a running",
            "start a",
            "a waiting_for_retry",
            "a running",
            "start a",
            "a failed",
            "b not_run",
            "run failed",
        ])
    );
    // 30 s after the first attempt, which ended when it started, and 60 s after the second.
    assert_eq!((first, second), (at(30), at(90)));

    let detail =
        "cannot start the wrapper: cannot start the wrapper /nonexistent/pero: no such program";
    let a1 = start_failure(1, 0, detail);
    let a2 = start_failure(2, 30, detail);
    let a3 = start_failure(3, 90, detail);
    assert_eq!(
        writes_named(&fx, "a waiting_for_retry"),
        vec![
            waits(&fx, "a", 30, vec![a1.clone()]),
            waits(&fx, "a", 90, vec![a1.clone(), a2.clone()]),
        ]
    );
    let failed = state_of(&fx, "a", StepStatus::Failed, None, vec![a1, a2, a3]);
    assert_eq!(write_named(&fx, "a failed"), failed);
    assert_eq!(fx.stored_step("a").await, failed);
    let numbers: Vec<u32> = launches_of(&fx, "a")
        .iter()
        .map(|launch| launch.attempt)
        .collect();
    assert_eq!(numbers, vec![1, 2, 3]);
    assert_eq!(fx.clock.pending_sleeps(), 0);
}

/// The detail of the start failure of `WDR` while the folder `ROOT/apps/jobs` does not
/// exist: the line of the error that the lookup gives the test.
fn no_jobs_folder(fx: &Fixture) -> String {
    match resolve_workdir(Some("jobs"), &fx.apps_roots(), None) {
        Ok(found) => panic!("the lookup finds the working directory jobs: {found}"),
        Err(error) => error_line(&StepStartError::Workdir(Box::new(error))),
    }
}

#[tokio::test(flavor = "local")]
async fn case_11_a_working_directory_that_appears_between_two_attempts() {
    let fx = Fixture::new(WDR).await;
    let detail = no_jobs_folder(&fx);

    let run = started(&fx.engine(), start()).await;
    fx.seen("a waiting_for_retry").await;
    let jobs = fx.folder("apps/jobs");
    fx.clock.set(at(30));
    fx.launched("a").await;
    end_attempt(&fx, "a", 2, 33, exited(0));
    assert_status(ended(run).await, RunStatus::Success);

    assert_eq!(
        fx.names(),
        names(&[
            "create",
            "run running",
            "a waiting_for_retry",
            "a running",
            "start a",
            "a running",
            "a success",
            "run success",
        ])
    );
    // The first state of `a`: no invocation, and the attempt that ended when it started.
    let a1 = start_failure(1, 0, &detail);
    let writes = fx.step_writes("a");
    assert_eq!(
        writes[0],
        StepState {
            retry_at: Some(at(30)),
            attempts: vec![a1.clone()],
            ..step_state("a", StepStatus::WaitingForRetry)
        }
    );

    // The one launch is that of attempt 2, in the folder that the lookup finds now.
    assert_eq!(jobs, format!("{}/apps/jobs", fx.root));
    let launches = launches_of(&fx, "a");
    assert_eq!(launches.len(), 1);
    let files = att(&fx, "a", 2);
    assert_eq!(launches[0].attempt, 2);
    assert_eq!(launches[0].result_file, files.result_file);
    assert_eq!(launches[0].log_file, files.log_file);
    assert_eq!(launches[0].workdir, jobs);
    let invocation = fx.invocation("a", "echo a", &jobs);
    for state in &writes[1..] {
        assert_eq!(state.invocation, Some(invocation.clone()), "{state:?}");
        assert_eq!(state.retry_at, None, "{state:?}");
        assert_eq!(state.attempts.first(), Some(&a1), "{state:?}");
    }
    assert_eq!(
        fx.stored_step("a").await,
        StepState {
            invocation: Some(invocation),
            attempts: vec![a1, succeeded(2, 30, 33)],
            ..step_state("a", StepStatus::Success)
        }
    );
}

#[tokio::test(flavor = "local")]
async fn case_12_start_failures_use_up_the_attempts() {
    let fx = Fixture::new(WDR).await;
    let detail = no_jobs_folder(&fx);

    let run = started(&fx.engine(), start()).await;
    fx.seen("a waiting_for_retry").await;
    fx.clock.set(at(30));
    let answer = ended(run).await;

    assert_status(answer, RunStatus::Failed);
    fx.settle().await;
    assert_eq!(
        fx.names(),
        names(&[
            "create",
            "run running",
            "a waiting_for_retry",
            "a failed",
            "run failed",
        ])
    );
    let a1 = start_failure(1, 0, &detail);
    assert_eq!(
        write_named(&fx, "a waiting_for_retry"),
        StepState {
            retry_at: Some(at(30)),
            attempts: vec![a1.clone()],
            ..step_state("a", StepStatus::WaitingForRetry)
        }
    );
    // No invocation, no `retry_at`, and two attempts that ended when they started.
    assert_eq!(
        fx.stored_step("a").await,
        StepState {
            attempts: vec![a1, start_failure(2, 30, &detail)],
            ..step_state("a", StepStatus::Failed)
        }
    );
    assert_eq!(fx.launched_steps(), names(&[]));
    assert_eq!(fx.clock.pending_sleeps(), 0);
}
