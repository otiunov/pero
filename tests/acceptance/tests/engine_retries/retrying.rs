//! A failed attempt and its retry: the cases 1 to 5 and 14 (specification, 5.1 to 5.3).

use pero_acceptance::{t0, within};
use pero_contracts::state::{
    AcceptedThrough, Actor, FailureReason, NotRunReason, RunStatus, StepState, StepStatus,
};
use pero_contracts::{Clock, Duration};
use pero_state::{NewVersion, WorkflowStore};

use crate::kit::{
    RETRY2, RETRY3, SIDE, after_first_launches, at_launches, att, end_attempt, failed_with,
    launched_again, launches_of, open_attempt, pending, state_of, succeeded, waits, write_named,
    writes_named,
};
use crate::support::{
    CHAIN, Fixture, assert_status, at, demo, ended, ending, exited, joined, names, rid_ref,
    run_state, start, started, statuses, step_id, step_state, w,
};

#[tokio::test(flavor = "local")]
async fn case_01_a_failed_attempt_is_retried_after_its_delay() {
    let fx = Fixture::new(RETRY3).await;

    let run = started(&fx.engine(), start()).await;
    fx.launched("a").await;
    end_attempt(&fx, "a", 1, 5, exited(1));
    pending(&fx, 1).await;
    let first_deadline = fx.clock.next_deadline();

    // One second before the retry is due: nothing follows, and the sleep is still there.
    fx.clock.set(at(34));
    fx.settle().await;
    assert_eq!(
        fx.names(),
        names(&[
            "create",
            "run running",
            "a running",
            "start a",
            "a running",
            "a waiting_for_retry",
        ])
    );
    assert_eq!(fx.clock.pending_sleeps(), 1);

    fx.clock.set(at(35));
    launched_again(&fx, "a", 2).await;
    end_attempt(&fx, "a", 2, 40, exited(1));
    pending(&fx, 1).await;
    let second_deadline = fx.clock.next_deadline();

    fx.clock.set(at(100));
    launched_again(&fx, "a", 3).await;
    end_attempt(&fx, "a", 3, 103, exited(0));
    fx.launched("b").await;
    fx.end("b", 104, exited(0));
    assert_status(ended(run).await, RunStatus::Success);

    assert_eq!(
        fx.names(),
        names(&[
            "create",
            "run running",
            "a running",
            "start a",
            "a running",
            "a waiting_for_retry",
            "a running",
            "start a",
            "a running",
            "a waiting_for_retry",
            "a running",
            "start a",
            "a running",
            "a success",
            "b running",
            "start b",
            "b running",
            "b success",
            "run success",
        ])
    );
    // The second wait is 30 s × 2: from T0 + 40 s to T0 + 100 s.
    assert_eq!(first_deadline, Some(at(35)));
    assert_eq!(second_deadline, Some(at(100)));
    assert_eq!(fx.clock.pending_sleeps(), 0);

    // The documents. A1 and A2 are the two failed attempts.
    let a1 = failed_with(1, 0, 5, 1);
    let a2 = failed_with(2, 35, 40, 1);
    let writes = fx.step_writes("a");
    assert_eq!(writes.len(), 9, "the writes of a: {:?}", fx.names());
    let third_running = state_of(
        &fx,
        "a",
        StepStatus::Running,
        None,
        vec![a1.clone(), open_attempt(2, 35)],
    );
    assert_eq!(writes[2], waits(&fx, "a", 35, vec![a1.clone()]));
    assert_eq!(writes[3], third_running);
    assert_eq!(
        writes[5],
        waits(&fx, "a", 100, vec![a1.clone(), a2.clone()])
    );
    assert_eq!(
        writes[8],
        state_of(
            &fx,
            "a",
            StepStatus::Success,
            None,
            vec![a1, a2, succeeded(3, 100, 103)],
        )
    );
    assert_eq!(fx.stored_step("a").await, writes[8]);

    // The three launches of `a` differ in the number and in the two files of the attempt.
    let launches = launches_of(&fx, "a");
    assert_eq!(launches.len(), 3);
    for (launch, n) in launches.iter().zip(1_u32..) {
        let files = att(&fx, "a", n);
        assert_eq!(launch.attempt, n);
        assert_eq!(launch.result_file, files.result_file, "attempt {n}");
        assert_eq!(launch.log_file, files.log_file, "attempt {n}");
        assert_eq!(launch.command, "echo a", "attempt {n}");
        assert_eq!(launch.workdir, format!("{}/apps", fx.root), "attempt {n}");
        assert_eq!(launch.env, fx.env("a"), "attempt {n}");
        assert_eq!(launch.timeout, Some(Duration::from_secs(60)), "attempt {n}");
        assert_eq!(launch.grace, Duration::from_secs(60), "attempt {n}");
        assert_eq!(launch.mask, Vec::<String>::new(), "attempt {n}");
    }
    assert_ne!(att(&fx, "a", 1).result_file, att(&fx, "a", 2).result_file);
    assert_ne!(att(&fx, "a", 1).log_file, att(&fx, "a", 2).log_file);

    // At the second call the store held the third `a running`, and the output folder was
    // there.
    let calls = at_launches(&fx, "a");
    assert_eq!(calls.len(), 3);
    let (held, output_dir) = &calls[1];
    assert_eq!(*held, Some(third_running));
    assert!(
        *output_dir,
        "the output folder of a was no folder at the second call of the launcher"
    );
}

#[tokio::test(flavor = "local")]
async fn case_02_the_last_failure_is_final() {
    let fx = Fixture::new(RETRY3).await;

    let run = started(&fx.engine(), start()).await;
    fx.launched("a").await;
    end_attempt(&fx, "a", 1, 5, exited(1));
    pending(&fx, 1).await;
    fx.clock.set(at(35));
    launched_again(&fx, "a", 2).await;
    end_attempt(&fx, "a", 2, 40, exited(2));
    pending(&fx, 1).await;
    fx.clock.set(at(100));
    launched_again(&fx, "a", 3).await;
    end_attempt(&fx, "a", 3, 105, exited(3));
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
            "a running",
            "a waiting_for_retry",
            "a running",
            "start a",
            "a running",
            "a waiting_for_retry",
            "a running",
            "start a",
            "a running",
            "a failed",
            "b not_run",
            "run failed",
        ])
    );
    // One `b not_run`, and no write of `b` before it.
    assert_eq!(fx.count("b not_run"), 1);
    assert_eq!(fx.step_writes("b").len(), 1);

    let a1 = failed_with(1, 0, 5, 1);
    let a2 = failed_with(2, 35, 40, 2);
    let a3 = failed_with(3, 100, 105, 3);
    let failed = write_named(&fx, "a failed");
    assert_eq!(
        failed,
        state_of(
            &fx,
            "a",
            StepStatus::Failed,
            None,
            vec![a1.clone(), a2.clone(), a3],
        )
    );
    assert_eq!(fx.stored_step("a").await, failed);
    // The first two attempts are what the two writes `a waiting_for_retry` held.
    assert_eq!(
        writes_named(&fx, "a waiting_for_retry"),
        vec![
            waits(&fx, "a", 35, vec![a1.clone()]),
            waits(&fx, "a", 100, vec![a1, a2]),
        ]
    );
    assert_eq!(
        fx.stored_step("b").await,
        StepState {
            not_run: Some(NotRunReason::StepFailed { step: step_id("a") }),
            ..step_state("b", StepStatus::NotRun)
        }
    );
    assert_eq!(
        fx.stored_run(&rid_ref()).await,
        run_state(RunStatus::Failed, Some(at(105)))
    );
    assert_eq!(fx.clock.pending_sleeps(), 0);
    assert_eq!(launches_of(&fx, "a").len(), 3);
}

#[tokio::test(flavor = "local")]
async fn case_03_a_step_without_retries_fails_at_once() {
    let fx = Fixture::new(CHAIN).await;

    let run = started(&fx.engine(), start()).await;
    fx.launched("a").await;
    let after_the_launch = fx.clock.pending_sleeps();
    fx.end("a", 5, exited(1));
    fx.seen("a failed").await;
    let after_a_failed = fx.clock.pending_sleeps();
    let answer = ended(run).await;
    let after_the_end = fx.clock.pending_sleeps();

    assert_status(answer, RunStatus::Failed);
    fx.settle().await;
    assert_eq!(
        after_first_launches(&fx, &["a"]),
        names(&["a failed", "b not_run", "c not_run", "run failed"])
    );
    assert_eq!(fx.count("a waiting_for_retry"), 0);
    let failed = write_named(&fx, "a failed");
    assert_eq!(failed.retry_at, None);
    assert_eq!(failed.attempts, vec![failed_with(1, 0, 5, 1)]);
    assert_eq!(
        (after_the_launch, after_a_failed, after_the_end),
        (0, 0, 0),
        "the pending sleeps of the clock after the launch, after `a failed` and after end()"
    );
    assert_eq!(fx.launched_steps(), names(&["a"]));
}

#[tokio::test(flavor = "local")]
async fn case_04_a_delay_of_zero() {
    let fx = Fixture::new(RETRY2).await;

    let run = started(&fx.engine(), start()).await;
    fx.launched("a").await;
    end_attempt(&fx, "a", 1, 5, exited(1));
    // The test does not move the clock for the wait: the retry is due when the attempt has
    // ended.
    launched_again(&fx, "a", 2).await;
    assert_eq!(fx.clock.now(), at(5));
    end_attempt(&fx, "a", 2, 6, exited(0));
    fx.launched("b").await;
    fx.end("b", 7, exited(0));
    assert_status(ended(run).await, RunStatus::Success);

    assert_eq!(
        fx.names(),
        names(&[
            "create",
            "run running",
            "a running",
            "start a",
            "a running",
            "a waiting_for_retry",
            "a running",
            "start a",
            "a running",
            "a success",
            "b running",
            "start b",
            "b running",
            "b success",
            "run success",
        ])
    );
    let a1 = failed_with(1, 0, 5, 1);
    let waiting = write_named(&fx, "a waiting_for_retry");
    assert_eq!(waiting, waits(&fx, "a", 5, vec![a1.clone()]));
    assert_eq!(waiting.retry_at, waiting.attempts[0].ended_at);
    assert_eq!(
        fx.stored_step("a").await,
        state_of(
            &fx,
            "a",
            StepStatus::Success,
            None,
            vec![a1, succeeded(2, 5, 6)],
        )
    );
}

#[tokio::test(flavor = "local")]
async fn case_05_a_run_is_not_finished_while_a_step_waits() {
    let fx = Fixture::new(SIDE).await;

    let run = started(&fx.engine(), start()).await;
    let end = ending(run);
    fx.launched("a").await;
    fx.launched("b").await;
    end_attempt(&fx, "a", 1, 5, exited(1));
    fx.seen("a waiting_for_retry").await;
    fx.end("b", 6, exited(0));
    fx.seen("b success").await;

    // Nothing follows `b success`: `a` waits, and the run is not finished.
    fx.settle().await;
    assert_eq!(
        fx.names().last().map(String::as_str),
        Some("b success"),
        "{:?}",
        fx.names()
    );
    assert_eq!(
        fx.stored_run(&rid_ref()).await,
        run_state(RunStatus::Running, None)
    );
    assert_eq!(
        fx.stored_statuses().await,
        statuses(&[
            ("a", StepStatus::WaitingForRetry),
            ("b", StepStatus::Success),
        ])
    );
    assert_eq!(fx.active().await, vec![rid_ref()]);
    assert!(
        !end.is_finished(),
        "end() answered while a step waits for its retry"
    );

    fx.clock.set(at(35));
    launched_again(&fx, "a", 2).await;
    end_attempt(&fx, "a", 2, 40, exited(0));
    assert_status(joined(end).await, RunStatus::Success);

    assert_eq!(
        fx.run_writes(),
        vec![
            run_state(RunStatus::Running, None),
            run_state(RunStatus::Success, Some(at(40))),
        ]
    );
    assert_eq!(
        fx.names().last().map(String::as_str),
        Some("run success"),
        "{:?}",
        fx.names()
    );
    assert_eq!(fx.count("b not_run"), 0);
}

/// The whole workflow text of case 14: the retries of `a` come from `defaults`, and `b`
/// sets its own.
const DEFAULTS: &str = "format: 1\nname: w\ndefaults: {timeout: 1m, retries: {attempts: 2, delay: 10s}}\nsteps:\n  - {id: a, run: echo a}\n  - {id: b, run: echo b, retries: {attempts: 1}}\n";

#[tokio::test(flavor = "local")]
async fn case_14_the_settings_of_a_step_come_from_defaults_too() {
    // `Fixture::accept` puts `HEAD` before its text, so the whole text of the case is
    // accepted through the `FileStore` of the fixture, with the other values of the fixture.
    let fx = Fixture::bare();
    let new = NewVersion {
        space: demo(),
        workflow: w(),
        yaml: DEFAULTS.to_owned(),
        accepted_at: t0(),
        accepted_by: Actor::Daemon,
        through: AcceptedThrough::Reload,
        source_root: None,
        source_file: None,
    };
    let accepted = within(
        "the acceptance of the workflow",
        fx.files.accept_workflow(&new, None),
    )
    .await;
    match accepted {
        Ok(acceptance) => assert_eq!(acceptance.accepted.version, 1),
        Err(error) => panic!("the store refuses the workflow of the case: {error:?}"),
    }

    let run = started(&fx.engine(), start()).await;
    fx.launched("a").await;
    fx.launched("b").await;
    end_attempt(&fx, "a", 1, 5, exited(1));
    fx.seen("a waiting_for_retry").await;
    fx.end("b", 6, exited(1));
    fx.seen("b failed").await;
    fx.clock.set(at(15));
    launched_again(&fx, "a", 2).await;
    end_attempt(&fx, "a", 2, 20, exited(1));
    let answer = ended(run).await;

    assert_status(answer, RunStatus::Failed);
    fx.settle().await;
    assert_eq!(
        after_first_launches(&fx, &["a", "b"]),
        names(&[
            "a waiting_for_retry",
            "b failed",
            "a running",
            "start a",
            "a running",
            "a failed",
            "run failed",
        ])
    );
    let a1 = failed_with(1, 0, 5, 1);
    assert_eq!(
        write_named(&fx, "a waiting_for_retry"),
        waits(&fx, "a", 15, vec![a1.clone()])
    );
    assert_eq!(
        fx.stored_step("a").await,
        state_of(
            &fx,
            "a",
            StepStatus::Failed,
            None,
            vec![a1, failed_with(2, 15, 20, 1)],
        )
    );
    // `b` has one attempt and never waits.
    let b = fx.stored_step("b").await;
    assert_eq!(b.status, StepStatus::Failed);
    assert_eq!(b.retry_at, None);
    assert_eq!(b.attempts.len(), 1);
    assert_eq!(b.attempts[0].reason, Some(FailureReason::ExitCode));
    assert_eq!(fx.count("b waiting_for_retry"), 0);
    assert_eq!(launches_of(&fx, "b").len(), 1);
    assert_eq!(launches_of(&fx, "a").len(), 2);
}
