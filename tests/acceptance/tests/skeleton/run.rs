//! Cases 12 to 19: the end-to-end run, the step and the wrapper (specification, C1, C2, E2,
//! E7, R1, R2, R5, W1, W3 to W5, W8).

use std::path::PathBuf;

use pero_acceptance::{Daemon, Output, STEP_PATH, Sandbox, t0, tree, wait_for};
use pero_contracts::state::{Actor, Exit, FailureReason, RunState, RunStatus, StepStatus, Trigger};
use pero_contracts::{ContentHash, RunId};
use pero_platform::host_name;

use crate::support::{is_one_line, me, read, sandbox_with, workflow_text};

/// The start of cases 12 to 14: `hello` written, with the daemon, `pero run demo hello`
/// done and the run finished.
struct HelloRun {
    // Lives to the end of the test and is stopped by its `Drop`, before the sandbox goes.
    _daemon: Daemon,
    sb: Sandbox,
    /// The path of the workflow file that `write_workflow` wrote.
    workflow_file: PathBuf,
    out: Output,
    id: RunId,
    state: RunState,
}

fn hello_run() -> HelloRun {
    let sb = Sandbox::new();
    let workflow_file = sb.write_workflow("demo", "hello", &workflow_text("hello"));
    let daemon = sb.start_daemon();

    let out = sb.pero(&["run", "demo", "hello"]);
    let id = match out.stdout.trim_end().parse::<RunId>() {
        Ok(id) => id,
        Err(error) => panic!("pero run printed no run id: {error}: {out:?}"),
    };
    let state = sb.wait_finished(&id);

    HelloRun {
        _daemon: daemon,
        sb,
        workflow_file,
        out,
        id,
        state,
    }
}

/// The start of cases 15 to 19: the workflow written, with the daemon, the run started with
/// `run_start` and finished.
fn finished_run(workflow: &str) -> (Sandbox, Daemon, RunId, RunState) {
    let sb = sandbox_with(&[workflow]);
    let daemon = sb.start_daemon();
    let id = sb.run_start("demo", workflow);
    let state = sb.wait_finished(&id);
    (sb, daemon, id, state)
}

/// The number that a file of the apps root holds.
fn number_in(sb: &Sandbox, name: &str) -> u32 {
    let text = read(sb.apps_root(), name);
    match text.trim().parse() {
        Ok(number) => number,
        Err(error) => panic!("{name} holds {text:?}, which is no number: {error}"),
    }
}

#[test]
fn case_12_run_prints_the_run_id_and_the_run_ends_in_success() {
    let run = hello_run();
    let (out, id, state) = (&run.out, &run.id, &run.state);

    assert_eq!(out.code, Some(0), "{out:?}");
    assert_eq!(out.stderr, "", "{out:?}");
    assert!(is_one_line(&out.stdout), "{out:?}");
    let line = out.stdout.strip_suffix('\n').unwrap();
    assert_eq!(line.parse::<RunId>().unwrap(), *id);
    assert!(line.starts_with("2026-12-25T03-00-00Z_"), "{line}");
    assert_eq!(id.start(), t0());

    assert_eq!(state.run_id, *id);
    assert_eq!(state.space.as_str(), "demo");
    assert_eq!(state.workflow.as_str(), "hello");
    assert_eq!(state.status, RunStatus::Success);
    assert_eq!(state.started_at, t0());
    assert_eq!(state.ended_at, Some(t0()));
    assert!(state.requests.is_empty(), "{state:?}");
}

#[test]
fn case_13_the_context_of_the_run_says_what_it_was_started_with() {
    let run = hello_run();

    let state = run.sb.state();
    let context = state.context(&run.id).unwrap();

    assert_eq!(context.run_id, run.id);
    assert_eq!(context.space.as_str(), "demo");
    assert_eq!(context.workflow.as_str(), "hello");
    assert_eq!(context.workflow_version, 1);
    let bytes = std::fs::read(&run.workflow_file).unwrap();
    assert_eq!(context.workflow_hash, ContentHash::of(&bytes));
    assert_eq!(context.trigger, Trigger::Manual);
    assert_eq!(context.started_by, Actor::User { name: me() });
    assert_eq!(context.started_at, t0());
    assert_eq!(context.run_attempt, 1);
    assert!(context.params.is_empty(), "{context:?}");
    assert!(context.overridden.is_empty(), "{context:?}");
    assert!(context.vars.is_empty(), "{context:?}");
    // The interval is not compared.
}

#[test]
fn case_14_the_step_ran_through_the_wrapper_and_left_its_state_and_its_result() {
    let run = hello_run();
    let sb = &run.sb;
    let id = &run.id;

    let s = sb.state();

    let step = s.step(id, "hello").unwrap();
    assert_eq!(step.status, StepStatus::Success);
    assert_eq!(step.not_run, None);
    assert_eq!(step.reused_from, None);
    assert_eq!(step.retry_at, None);
    assert_eq!(step.attempts.len(), 1, "{step:?}");
    let attempt = &step.attempts[0];
    assert_eq!(attempt.number, 1);
    assert_eq!(attempt.started_at, t0());
    assert_eq!(attempt.ended_at, Some(t0()));
    assert_eq!(attempt.exit_code, Some(0));
    assert_eq!(attempt.signal, None);
    assert_eq!(attempt.reason, None);
    assert_eq!(attempt.detail, None);
    let process = attempt.process.as_ref().unwrap();
    assert!(process.pid > 0);

    let invocation = step.invocation.as_ref().unwrap();
    assert_eq!(invocation.command, "echo hello > hello.txt");
    assert_eq!(
        std::fs::canonicalize(&invocation.workdir).unwrap(),
        sb.apps_root()
    );
    assert_eq!(invocation.machine, host_name().unwrap());
    assert_eq!(
        invocation.env.get("PATH").map(String::as_str),
        Some(STEP_PATH)
    );
    assert_eq!(
        invocation.env.get("PERO_RUN_ID").map(String::as_str),
        Some(id.as_str())
    );

    let result = s.result(id, "hello", 1).unwrap();
    assert_eq!(result.run_id, *id);
    assert_eq!(result.attempt, 1);
    assert_eq!(result.started_at, t0());
    assert_eq!(result.ended_at, t0());
    assert_eq!(result.exit, Exit::Exited { code: 0 });
    assert_eq!(result.stop, None);

    assert_eq!(read(sb.apps_root(), "hello.txt"), "hello\n");

    // The daemon keeps the bytes of the workflow file that the run started from.
    let bytes = std::fs::read(&run.workflow_file).unwrap();
    let data = tree(sb.data_root());
    assert!(
        data.values()
            .any(|entry| entry.as_deref() == Some(&bytes[..])),
        "{:?}",
        data.keys().collect::<Vec<_>>()
    );

    // A finished run has no active run marker.
    wait_for("the run to have no active run marker", || {
        let markers = sb.state().markers;
        markers
            .iter()
            .all(|marker| marker.run_id != *id)
            .then_some(())
    });
}

#[test]
fn case_15_a_step_gets_its_own_environment_and_nothing_of_the_daemon() {
    let (sb, _daemon, id, state) = finished_run("env");

    assert_eq!(state.status, RunStatus::Success);
    let env = read(sb.apps_root(), "env.txt");
    let lines: Vec<&str> = env.lines().collect();
    assert!(lines.contains(&"PATH=/usr/bin:/bin"), "{lines:?}");
    assert!(
        lines.contains(&format!("PERO_RUN_ID={id}").as_str()),
        "{lines:?}"
    );
    for hidden in [
        "PERO_TEST_CLOCK=",
        "PERO_DAEMON_",
        "PERO_ACCEPTANCE_CANARY=",
    ] {
        assert!(
            !lines.iter().any(|line| line.starts_with(hidden)),
            "{hidden}: {lines:?}"
        );
    }
}

#[test]
fn case_16_a_step_is_not_in_the_process_group_of_the_daemon() {
    let (sb, daemon, _id, state) = finished_run("ps");

    assert_eq!(state.status, RunStatus::Success);
    // The daemon leads its own process group, so its id is the id of that group.
    assert_ne!(number_in(&sb, "pgid.txt"), daemon.pid());
}

#[test]
fn case_17_the_parent_of_the_shell_of_a_step_is_the_wrapper() {
    let (sb, _daemon, _id, state) = finished_run("ps");

    assert_eq!(state.status, RunStatus::Success);
    let parent = read(sb.apps_root(), "parent.txt");
    assert!(parent.contains("pero wrapper"), "{parent:?}");
}

#[test]
fn case_18_the_process_of_an_attempt_is_the_wrapper_process() {
    let (sb, _daemon, id, state) = finished_run("ps");

    assert_eq!(state.status, RunStatus::Success);
    let s = sb.state();
    let step = s.step(&id, "who").unwrap();
    let process = step.attempts[0].process.as_ref().unwrap();
    assert_eq!(number_in(&sb, "ppid.txt"), process.pid);
}

#[test]
fn case_19_a_step_that_exits_with_3_fails_its_run() {
    let sb = sandbox_with(&["fail"]);
    let _daemon = sb.start_daemon();

    let out = sb.pero(&["run", "demo", "fail"]);
    let id = match out.stdout.trim_end().parse::<RunId>() {
        Ok(id) => id,
        Err(error) => panic!("pero run printed no run id: {error}: {out:?}"),
    };
    let state = sb.wait_finished(&id);

    // The command does not wait for the run.
    assert_eq!(out.code, Some(0), "{out:?}");
    assert_eq!(state.status, RunStatus::Failed);
    assert_eq!(state.ended_at, Some(t0()));

    let s = sb.state();
    let step = s.step(&id, "boom").unwrap();
    assert_eq!(step.status, StepStatus::Failed);
    assert_eq!(step.attempts.len(), 1, "{step:?}");
    let attempt = &step.attempts[0];
    assert_eq!(attempt.exit_code, Some(3));
    assert_eq!(attempt.reason, Some(FailureReason::ExitCode));
    assert_eq!(attempt.signal, None);
    assert_eq!(attempt.ended_at, Some(t0()));

    let result = s.result(&id, "boom", 1).unwrap();
    assert_eq!(result.exit, Exit::Exited { code: 3 });
}
