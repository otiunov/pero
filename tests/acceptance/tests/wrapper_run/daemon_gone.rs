//! Cases 21 and 22: the wrapper without its daemon (specification, N1, P1).
//!
//! Nothing of the product is asked to stop anything here. The daemon is ended by the harness,
//! which signals only the daemon it holds (020-skeleton, H8 and H9); the wrapper and its step
//! must live on, and the step ends when the test writes `go.txt`.
//!
//! A timeout cannot be tested through a daemon yet: the engine of 020-skeleton passes none.

use pero_acceptance::{Daemon, Sandbox};
use pero_contracts::RunId;
use pero_contracts::state::Exit;

use crate::support::{daemon_result, gate, wait_for_file, workflow_text, write_go};

/// The start of both cases: the workflow `gate` with the step `wait`, which runs GATE(0), a
/// daemon, a run, and the command ready.
fn gate_run() -> (Sandbox, Daemon, RunId) {
    let sb = Sandbox::new();
    sb.write_workflow("demo", "gate", &workflow_text("gate", "wait", &gate(0)));
    let daemon = sb.start_daemon();
    let id = sb.run_start("demo", "gate");
    wait_for_file(sb.apps_root(), "ready.txt");
    (sb, daemon, id)
}

#[test]
fn case_21_the_step_ends_and_its_result_is_written_after_the_daemon_was_terminated() {
    let (sb, daemon, id) = gate_run();

    let out = daemon.terminate();
    write_go(sb.apps_root());
    let result = daemon_result(&sb, &id, "wait");

    assert_eq!(out.code, Some(0), "{out:?}");
    assert_eq!(result.exit, Exit::Exited { code: 0 });
    assert_eq!(result.stop, None);
}

#[test]
fn case_22_the_wrapper_outlives_the_kill_of_the_process_group_of_the_daemon() {
    let (sb, daemon, id) = gate_run();

    // The daemon is held, so its drop kills its process group (020-skeleton, H9). A wrapper
    // in that group would be killed with it and would write nothing.
    drop(daemon);
    write_go(sb.apps_root());
    let result = daemon_result(&sb, &id, "wait");

    assert_eq!(result.exit, Exit::Exited { code: 0 });
    assert_eq!(result.stop, None);
}
