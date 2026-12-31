//! One run: the cases 14 to 21, and the started run of the cases 63 and 64 (specification,
//! 5.2, 5.3, 5.7, 5.8 and 5.10).

use std::fs;

use pero_config::resolve_workdir;
use pero_contracts::Duration;
use pero_contracts::state::{
    Attempt, FailureReason, LogStopCause, NotRunReason, RunStatus, StateFile, StepResult,
    StepState, StepStatus,
};

use crate::support::{
    CHAIN, DIAMOND, Event, Fixture, JOIN, LIMITS, ONE, ONE_RUN, PAR, assert_status, at, attempt,
    context, ended, ended_attempt, exited, key, names, one_step_run, process, result, rid, rid_ref,
    run_of, run_state, start, start_with, started, statuses, step_id, step_state,
};

/// The state of a step that was not run because the step `failed` failed.
fn not_run(x: &str, failed: &str) -> StepState {
    StepState {
        not_run: Some(NotRunReason::StepFailed {
            step: step_id(failed),
        }),
        ..step_state(x, StepStatus::NotRun)
    }
}

#[tokio::test(flavor = "local")]
async fn case_14_one_step_that_succeeds() {
    let fx = Fixture::new(ONE).await;

    let answer = one_step_run(&fx, &fx.engine()).await;

    assert_status(answer, RunStatus::Success);
    assert_eq!(fx.names(), names(&ONE_RUN));
    assert_eq!(
        fx.step_writes("a"),
        vec![
            fx.with_attempt("a", StepStatus::Running, attempt()),
            fx.with_attempt(
                "a",
                StepStatus::Running,
                Attempt {
                    process: Some(process()),
                    ..attempt()
                }
            ),
            fx.with_attempt(
                "a",
                StepStatus::Success,
                Attempt {
                    exit_code: Some(0),
                    ..ended_attempt(5)
                }
            ),
        ]
    );
    assert_eq!(
        fx.run_writes(),
        vec![
            run_state(RunStatus::Running, None),
            run_state(RunStatus::Success, Some(at(5))),
        ]
    );
    assert_eq!(fx.active().await, vec![]);
    let file = fs::read(fx.run_files().context_file).expect("the context file is there");
    assert_eq!(
        file,
        context(ONE).to_json().expect("the context can be written")
    );
}

#[tokio::test(flavor = "local")]
async fn case_15_what_the_launcher_gets() {
    let fx = Fixture::new(ONE).await;

    let _run = started(&fx.engine(), start()).await;
    fx.seen("start a").await;

    let launch = fx.launch("a");
    let apps = format!("{}/apps", fx.root);
    let files = fx.attempt_files("a");
    assert_eq!(launch.run_id, rid());
    assert_eq!(launch.step, key("a"));
    assert_eq!(launch.attempt, 1);
    assert_eq!(launch.command, "echo a");
    assert_eq!(launch.workdir, apps);
    assert_eq!(
        resolve_workdir(None, &fx.apps_roots(), None).ok(),
        Some(apps)
    );
    assert_eq!(launch.env, fx.env("a"));
    assert_eq!(launch.timeout, Some(Duration::from_secs(60)));
    assert_eq!(launch.grace, Duration::from_secs(60));
    assert_eq!(launch.result_file, files.result_file);
    assert_eq!(launch.log_file, files.log_file);
    assert_eq!(launch.mask, Vec::<String>::new());

    let (held, output_dir) = fx.at_launch("a");
    assert_eq!(
        held,
        Some(fx.with_attempt("a", StepStatus::Running, attempt()))
    );
    assert!(
        output_dir,
        "the output folder of a was no folder when the launcher was called"
    );
}

#[tokio::test(flavor = "local")]
async fn case_16_the_timeout_and_the_grace_of_a_step() {
    let fx = Fixture::new(LIMITS).await;

    let _run = started(&fx.engine(), start()).await;
    fx.seen("start b").await;

    let a = fx.launch("a");
    assert_eq!(a.timeout, Some(Duration::from_secs(300)));
    assert_eq!(a.grace, Duration::from_secs(10));
    let b = fx.launch("b");
    assert_eq!(b.timeout, Some(Duration::from_secs(60)));
    assert_eq!(b.grace, Duration::from_secs(60));
}

#[tokio::test(flavor = "local")]
async fn case_17_steps_without_a_dependency_run_together_in_the_order_of_the_file() {
    let fx = Fixture::new(PAR).await;

    let run = started(&fx.engine(), start()).await;
    fx.launched("c").await;

    assert_eq!(
        fx.names(),
        names(&[
            "create",
            "run running",
            "a running",
            "start a",
            "a running",
            "b running",
            "start b",
            "b running",
            "c running",
            "start c",
            "c running",
        ])
    );

    fx.end("c", 5, exited(0));
    fx.seen("c success").await;
    fx.end("a", 6, exited(0));
    fx.seen("a success").await;
    fx.end("b", 7, exited(0));
    assert_status(ended(run).await, RunStatus::Success);
}

#[tokio::test(flavor = "local")]
async fn case_18_a_step_starts_when_what_it_needs_has_succeeded() {
    let fx = Fixture::new(DIAMOND).await;

    let run = started(&fx.engine(), start()).await;
    fx.launched("c").await;
    assert_eq!(fx.launched_steps(), names(&["a", "c"]));

    // After the end of `c` no launch follows: `d` needs `b` as well.
    fx.end("c", 5, exited(0));
    fx.seen("c success").await;
    fx.settle().await;
    assert_eq!(fx.launched_steps(), names(&["a", "c"]));

    // After the end of `a` the launch of `b` follows, and nothing else.
    fx.end("a", 6, exited(0));
    fx.launched("b").await;
    fx.settle().await;
    assert_eq!(fx.launched_steps(), names(&["a", "c", "b"]));

    // After the end of `b` the launch of `d`.
    fx.end("b", 7, exited(0));
    fx.launched("d").await;
    fx.end("d", 8, exited(0));
    assert_status(ended(run).await, RunStatus::Success);

    assert_eq!(fx.launched_steps(), names(&["a", "c", "b", "d"]));
    assert!(fx.index("a success") < fx.index("b running"));
    assert!(fx.index("b success") < fx.index("d running"));
    assert!(fx.index("c success") < fx.index("d running"));
}

/// The cases 19 and 53: DIAMOND, `a` fails with the code 3 while `c` runs. The result of `a`
/// has this `log_stop`, which changes nothing but the member of the attempt (T4).
pub async fn a_failed_step_and_what_is_not_run(log_stop: Option<LogStopCause>) {
    let fx = Fixture::new(DIAMOND).await;

    let run = started(&fx.engine(), start()).await;
    fx.launched("c").await;
    fx.end_with(
        "a",
        5,
        &StepResult {
            log_stop,
            ..result("a", 5, exited(3))
        },
    );
    fx.seen("d not_run").await;
    fx.end("c", 6, exited(0));
    let answer = ended(run).await;

    assert_status(answer, RunStatus::Failed);
    assert_eq!(
        fx.names(),
        names(&[
            "create",
            "run running",
            "a running",
            "start a",
            "a running",
            "c running",
            "start c",
            "c running",
            "a failed",
            "b not_run",
            "d not_run",
            "c success",
            "run failed",
        ])
    );
    assert_eq!(
        fx.stored_step("a").await,
        fx.with_attempt(
            "a",
            StepStatus::Failed,
            Attempt {
                exit_code: Some(3),
                reason: Some(FailureReason::ExitCode),
                log_stop,
                ..ended_attempt(5)
            }
        )
    );
    assert_eq!(fx.stored_step("b").await, not_run("b", "a"));
    assert_eq!(fx.stored_step("d").await, not_run("d", "a"));
    assert_eq!(
        fx.stored_run(&rid_ref()).await,
        run_state(RunStatus::Failed, Some(at(6)))
    );
    assert_eq!(fx.launched_steps(), names(&["a", "c"]));
    assert_eq!(fx.active().await, vec![]);
}

#[tokio::test(flavor = "local")]
async fn case_19_a_failed_step_and_what_is_not_run() {
    a_failed_step_and_what_is_not_run(None).await;
}

#[tokio::test(flavor = "local")]
async fn case_20_not_run_through_other_steps() {
    let fx = Fixture::new(CHAIN).await;

    let run = started(&fx.engine(), start()).await;
    fx.seen("start a").await;
    fx.end("a", 5, exited(1));
    let answer = ended(run).await;

    assert_status(answer, RunStatus::Failed);
    assert_eq!(fx.stored_step("b").await, not_run("b", "a"));
    assert_eq!(fx.stored_step("c").await, not_run("c", "a"));
    assert_eq!(fx.launched_steps(), names(&["a"]));
}

#[tokio::test(flavor = "local")]
async fn case_21_two_failed_steps() {
    let fx = Fixture::new(JOIN).await;

    let run = started(&fx.engine(), start()).await;
    fx.launched("b").await;
    fx.end("a", 5, exited(1));
    fx.seen("c not_run").await;
    fx.end("b", 6, exited(1));
    let answer = ended(run).await;

    assert_status(answer, RunStatus::Failed);
    assert_eq!(fx.count("c not_run"), 1);
    assert_eq!(fx.index("c not_run"), fx.index("a failed") + 1);
    assert_eq!(fx.names_after("b failed"), names(&["run failed"]));
    assert_eq!(fx.stored_step("c").await, not_run("c", "a"));
}

#[tokio::test(flavor = "local")]
async fn case_63_a_started_run_that_is_dropped_goes_on() {
    let fx = Fixture::new(ONE).await;

    let run = started(&fx.engine(), start()).await;
    drop(run);
    fx.seen("start a").await;
    fx.end("a", 5, exited(0));
    fx.seen("run success").await;

    assert_eq!(fx.names(), names(&ONE_RUN));
}

#[tokio::test(flavor = "local")]
async fn case_64_two_runs_of_one_engine() {
    let fx = Fixture::new(ONE).await;
    let engine = fx.engine();
    let clone = engine.clone();

    let first = started(&engine, start()).await;
    let second = started(&clone, start_with(9)).await;
    let runs = [
        run_of("2026-12-25T03-00-00Z_0007"),
        run_of("2026-12-25T03-00-00Z_0009"),
    ];
    assert_eq!(first.run_ref(), runs[0]);
    assert_eq!(second.run_ref(), runs[1]);

    fx.seen_times("start a", 2).await;
    fx.clock.set(at(5));
    for run in &runs {
        let ended = StepResult {
            run_id: run.run_id.clone(),
            ..result("a", 5, exited(0))
        };
        fx.end_of(&run.run_id, "a", &ended);
    }
    assert_status(ended(first).await, RunStatus::Success);
    assert_status(ended(second).await, RunStatus::Success);

    for run in &runs {
        assert_eq!(fx.stored_run(run).await.status, RunStatus::Success);
        let stored = fx.stored_steps(run).await;
        assert_eq!(
            stored
                .iter()
                .map(|state| (state.step.to_string(), state.status))
                .collect::<Vec<_>>(),
            statuses(&[("a", StepStatus::Success)])
        );

        // Every write of a step names the run it belongs to.
        let written: Vec<StepStatus> = fx
            .events()
            .into_iter()
            .filter_map(|event| match event {
                Event::Step {
                    run: named, state, ..
                } if named == *run => {
                    assert_eq!(state.run_id, run.run_id);
                    Some(state.status)
                }
                _ => None,
            })
            .collect();
        assert_eq!(
            written,
            vec![
                StepStatus::Running,
                StepStatus::Running,
                StepStatus::Success
            ]
        );
    }
    for event in fx.events() {
        if let Event::Step { run, state, .. } = event {
            assert_eq!(state.run_id, run.run_id);
        }
    }
}
