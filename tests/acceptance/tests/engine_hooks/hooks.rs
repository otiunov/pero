//! The hooks of a run that ends: the cases 1 to 4 and 11 (specification, 5.1 to 5.3).

use std::path::Path;

use pero_acceptance::within;
use pero_contracts::Duration;
use pero_contracts::state::{Attempt, FailureReason, RunStatus, StepStatus};
use pero_engine::DETAIL_NO_RESULT;

use crate::kit::{
    Bench, CHAINH, HOOKS, RETRY, TWO, invocation, one_attempt, open_attempt, sequence, started,
    state_of,
};
use crate::support::{assert_status, at, ended, exited, process, rid, rid_ref, run_state, start};

#[tokio::test(flavor = "local")]
async fn case_01_a_run_that_succeeds_runs_on_success_then_always() {
    let b = Bench::new(HOOKS).await;

    let run = started(&b.engine(), start()).await;
    b.launched_now("a").await;
    b.end("a", 5, exited(0));
    b.launched_now("on_success.0").await;
    b.end("on_success.0", 6, exited(0));
    b.launched_now("always.0").await;
    b.end("always.0", 7, exited(0));
    let answer = ended(run).await;

    assert_status(answer, RunStatus::Success);
    assert_eq!(
        b.fx.names(),
        sequence(&[
            "create",
            "run running",
            "a running",
            "start a",
            "a running",
            "a success",
            "*on_success.0",
            "on_success.0 success",
            "*always.0",
            "always.0 success",
            "run success",
        ])
    );

    // The four writes of `on_success.0`.
    let k = "on_success.0";
    let env = b.henv(k, "success", "");
    let with = |status: StepStatus, attempt: Attempt| pero_contracts::state::StepState {
        invocation: Some(invocation("echo ok", &b.apps(), env.clone())),
        attempts: vec![attempt],
        ..state_of(k, status)
    };
    let first_running = with(StepStatus::Running, open_attempt(5));
    assert_eq!(
        b.writes(k),
        vec![
            state_of(k, StepStatus::Waiting),
            first_running.clone(),
            with(
                StepStatus::Running,
                Attempt {
                    process: Some(process()),
                    ..open_attempt(5)
                }
            ),
            with(
                StepStatus::Success,
                Attempt {
                    ended_at: Some(at(6)),
                    exit_code: Some(0),
                    process: Some(process()),
                    ..open_attempt(5)
                }
            ),
        ]
    );
    assert_eq!(b.stored(k).await.retry_at, None);

    // What the launcher got for `on_success.0`, and what was there at that call.
    let launch = b.launch(k);
    let files = b.att(k, 1);
    assert_eq!(launch.run_id, rid());
    assert_eq!(launch.attempt, 1);
    assert_eq!(launch.command, "echo ok");
    assert_eq!(launch.workdir, b.apps());
    assert_eq!(launch.env, env);
    assert_eq!(launch.timeout, Some(Duration::from_secs(60)));
    assert_eq!(launch.grace, Duration::from_secs(60));
    assert_eq!(launch.result_file, files.result_file);
    assert_eq!(launch.log_file, files.log_file);
    assert_eq!(launch.mask, Vec::<String>::new());
    let (held, output_dir) = b.at_launch(k);
    assert_eq!(held, Some(first_running));
    assert!(
        output_dir,
        "the output folder of {k} was no folder when the launcher was called"
    );
    assert!(Path::new(&b.out(k)).is_dir());

    // The launch of `always.0`.
    let always = b.launch("always.0");
    let files = b.att("always.0", 1);
    assert_eq!(always.command, "echo end");
    assert_eq!(always.env, b.henv("always.0", "success", ""));
    assert_eq!(always.result_file, files.result_file);
    assert_eq!(always.log_file, files.log_file);
    assert_eq!(always.attempt, 1);
    assert_eq!(
        one_attempt(&b.stored("always.0").await).started_at,
        at(6),
        "always.0 starts when on_success.0 has ended"
    );

    // The finished state is the last write, and it reads the clock after the close.
    assert_eq!(
        b.fx.run_writes(),
        vec![
            run_state(RunStatus::Running, None),
            run_state(RunStatus::Success, Some(at(7))),
        ]
    );
    b.fx.settle().await;
    assert_eq!(b.fx.names().last().map(String::as_str), Some("run success"));

    // The hook of the other verdict has nothing.
    b.assert_never_started("on_failure.0").await;
    assert_eq!(b.fx.active().await, vec![]);
}

#[tokio::test(flavor = "local")]
async fn case_02_a_run_that_fails_runs_on_failure_then_always_after_the_steps_are_marked() {
    let b = Bench::new(CHAINH).await;

    let run = started(&b.engine(), start()).await;
    b.launched_now("a").await;
    b.end("a", 5, exited(1));
    b.launched_now("on_failure.0").await;
    b.end("on_failure.0", 6, exited(0));
    b.launched_now("always.0").await;
    b.end("always.0", 7, exited(0));
    let answer = ended(run).await;

    assert_status(answer, RunStatus::Failed);
    assert_eq!(
        b.after("start a"),
        sequence(&[
            "a running",
            "a failed",
            "b not_run",
            "*on_failure.0",
            "on_failure.0 success",
            "*always.0",
            "always.0 success",
            "run failed",
        ])
    );
    let on_failure = b.launch("on_failure.0");
    assert_eq!(on_failure.command, "echo bad");
    assert_eq!(on_failure.env, b.henv("on_failure.0", "failed", "a"));
    assert_eq!(b.launch("always.0").env, b.henv("always.0", "failed", "a"));
}

#[tokio::test(flavor = "local")]
async fn case_02_second_form_a_failed_run_does_not_run_on_success() {
    let b = Bench::new(HOOKS).await;

    let run = started(&b.engine(), start()).await;
    b.launched_now("a").await;
    b.end("a", 5, exited(1));
    b.launched_now("on_failure.0").await;
    b.end("on_failure.0", 6, exited(0));
    b.launched_now("always.0").await;
    b.end("always.0", 7, exited(0));
    let answer = ended(run).await;

    assert_status(answer, RunStatus::Failed);
    assert_eq!(b.launched_entries(), ["on_failure.0", "always.0"]);
    b.assert_never_started("on_success.0").await;
}

#[tokio::test(flavor = "local")]
async fn case_03_entries_are_independent_and_keep_their_order() {
    let b = Bench::new(TWO).await;
    b.fx.launcher.refuse("on_failure.1");

    let run = started(&b.engine(), start()).await;
    b.launched_now("a").await;
    b.end("a", 5, exited(1));
    b.launched_now("on_failure.0").await;
    b.end("on_failure.0", 6, exited(3));
    // The launch of `on_failure.1` is refused; the engine goes on by itself.
    b.launched_now("always.0").await;
    b.end_without("always.0", 7);
    b.launched_now("always.1").await;
    b.end("always.1", 8, exited(0));
    let answer = ended(run).await;

    assert_status(answer, RunStatus::Failed);
    assert_eq!(
        b.after("a failed"),
        sequence(&[
            "*on_failure.0",
            "on_failure.0 failed",
            "on_failure.1 waiting",
            "on_failure.1 running",
            "start on_failure.1",
            "on_failure.1 failed",
            "*always.0",
            "always.0 lost",
            "*always.1",
            "always.1 success",
            "run failed",
        ])
    );

    let first = b.stored("on_failure.0").await;
    assert_eq!(first.status, StepStatus::Failed);
    assert_eq!(
        *one_attempt(&first),
        Attempt {
            ended_at: Some(at(6)),
            exit_code: Some(3),
            reason: Some(FailureReason::ExitCode),
            process: Some(process()),
            ..open_attempt(5)
        }
    );

    let refused = b.stored("on_failure.1").await;
    assert_eq!(refused.status, StepStatus::Failed);
    let attempt = one_attempt(&refused);
    assert_eq!(attempt.reason, Some(FailureReason::StartFailed));
    assert_eq!(attempt.started_at, at(6));
    assert_eq!(attempt.ended_at, Some(at(6)));
    assert_eq!(attempt.process, None);
    assert!(
        attempt
            .detail
            .as_deref()
            .is_some_and(|detail| !detail.is_empty()),
        "{attempt:?}"
    );
    assert_eq!(
        refused.invocation,
        Some(invocation(
            "echo f1",
            &b.apps(),
            b.henv("on_failure.1", "failed", "a")
        )),
        "the invocation of the running write stays"
    );

    let lost = b.stored("always.0").await;
    assert_eq!(lost.status, StepStatus::Lost);
    assert_eq!(
        *one_attempt(&lost),
        Attempt {
            ended_at: Some(at(7)),
            reason: Some(FailureReason::Lost),
            detail: Some(DETAIL_NO_RESULT.to_owned()),
            process: Some(process()),
            ..open_attempt(6)
        }
    );

    let last = b.stored("always.1").await;
    assert_eq!(last.status, StepStatus::Success);
    assert_eq!(
        *one_attempt(&last),
        Attempt {
            ended_at: Some(at(8)),
            exit_code: Some(0),
            process: Some(process()),
            ..open_attempt(7)
        }
    );

    // No entry is retried, none is marked, and a lost hook is no lost step.
    for k in ["on_failure.0", "on_failure.1", "always.0", "always.1"] {
        for state in b.writes(k) {
            assert_eq!(state.retry_at, None, "{k}: {state:?}");
            assert_eq!(state.not_run, None, "{k}: {state:?}");
        }
    }
    for name in b.entry_events() {
        assert!(
            !name.ends_with(" waiting_for_retry") && !name.ends_with(" not_run"),
            "{name}"
        );
    }
    assert_eq!(
        b.fx.run_writes(),
        vec![
            run_state(RunStatus::Running, None),
            run_state(RunStatus::Failed, Some(at(8))),
        ]
    );
    assert_eq!(
        b.launched_entries(),
        ["on_failure.0", "on_failure.1", "always.0", "always.1"]
    );
    assert_eq!(b.fx.active().await, vec![]);
}

#[tokio::test(flavor = "local")]
async fn case_04_a_hook_that_fails_does_not_change_a_run_that_succeeded() {
    let b = Bench::new(HOOKS).await;

    let run = started(&b.engine(), start()).await;
    b.launched_now("a").await;
    b.end("a", 5, exited(0));
    b.launched_now("on_success.0").await;
    b.end("on_success.0", 6, exited(1));
    b.launched_now("always.0").await;
    b.end("always.0", 7, exited(0));
    let answer = ended(run).await;

    assert_status(answer, RunStatus::Success);
    b.fx.settle().await;
    assert_eq!(b.fx.names().last().map(String::as_str), Some("run success"));
    assert_eq!(b.fx.stored_run(&rid_ref()).await.status, RunStatus::Success);
    let hook = b.stored("on_success.0").await;
    assert_eq!(hook.status, StepStatus::Failed);
    assert_eq!(one_attempt(&hook).reason, Some(FailureReason::ExitCode));
    assert_eq!(one_attempt(&hook).exit_code, Some(1));
    assert_eq!(b.launch("always.0").env, b.henv("always.0", "success", ""));
    assert_eq!(b.launched_entries(), ["on_success.0", "always.0"]);
    b.assert_never_started("on_failure.0").await;
}

#[tokio::test(flavor = "local")]
async fn case_11_the_hooks_wait_for_the_last_attempt_of_a_step_that_is_retried() {
    let b = Bench::new(RETRY).await;

    let run = started(&b.engine(), start()).await;
    b.launched_now("a").await;
    b.end("a", 5, exited(1));
    within(
        "one pending sleep of the clock",
        b.fx.clock.wait_for_pending(1),
    )
    .await;

    // While the step waits for its retry, nothing follows.
    b.fx.settle().await;
    assert_eq!(
        b.fx.names().last().map(String::as_str),
        Some("a waiting_for_retry")
    );
    assert_eq!(b.entry_events(), Vec::<String>::new());

    b.fx.clock.set(at(35));
    b.fx.seen_times("a running", 4).await;
    b.end("a", 40, exited(1));
    b.launched_now("on_failure.0").await;
    b.end("on_failure.0", 41, exited(0));
    b.launched_now("always.0").await;
    b.end("always.0", 42, exited(0));
    let answer = ended(run).await;

    assert_status(answer, RunStatus::Failed);
    let names = b.fx.names();
    let failed = b.fx.index("a failed");
    for name in &names[..failed] {
        assert!(
            !b.entry_events().contains(name),
            "an event of an entry before `a failed`: {name}"
        );
    }
    assert_eq!(
        b.after("a failed"),
        sequence(&[
            "*on_failure.0",
            "on_failure.0 success",
            "*always.0",
            "always.0 success",
            "run failed",
        ])
    );
    assert_eq!(b.launched_entries(), ["on_failure.0", "always.0"]);
    assert_eq!(
        one_attempt(&b.stored("on_failure.0").await).started_at,
        at(40)
    );
}
