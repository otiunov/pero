//! Cases 1 to 5: the process groups and the command (specification, P1 to P3, C2, E1, E4,
//! E5, section 4.5, WH2).
//!
//! Nothing is stopped here: every command ends at once by itself, no case sets a timeout and
//! none sends a stop request. The numbers that the command WHO writes are only compared.

use pero_acceptance::{Sandbox, t0};
use pero_contracts::state::Exit;

use crate::support::{
    LauncherCase, NOISY, STDIN, WHO, number_in, read, workflow_text, wrapper_ends_with_0,
};

#[tokio::test(flavor = "local")]
async fn case_01_the_wrapper_and_the_shell_each_lead_a_process_group_of_their_own() {
    let case = LauncherCase::new();

    let started = case.start(case.step(WHO)).await;
    let result = case.result();

    assert_eq!(result.exit, Exit::Exited { code: 0 });
    assert_eq!(result.stop, None);

    // P3: the process of the started step is the wrapper process, the parent of the shell.
    let wrapper = started.process().map(|process| process.pid);
    assert!(wrapper.is_some(), "StartedStep::process() is None");
    let wpid = number_in(&case.work, "wpid.txt");
    assert_eq!(Some(wpid), wrapper);
    // P1: the wrapper process leads its own process group.
    let wpgid = number_in(&case.work, "wpgid.txt");
    assert_eq!(wpgid, wpid);
    // P2: the group of the step is not the group of the wrapper.
    let pgid = number_in(&case.work, "pgid.txt");
    assert_ne!(pgid, wpgid);

    wrapper_ends_with_0(started).await;
}

#[test]
fn case_02_under_a_daemon_the_daemon_the_wrapper_and_the_step_are_three_groups() {
    let sb = Sandbox::new();
    sb.write_workflow("demo", "who", &workflow_text("who", "who", WHO));
    let daemon = sb.start_daemon();

    let id = sb.run_start("demo", "who");
    sb.wait_finished(&id);

    let apps = sb.apps_root();
    let wpid = number_in(apps, "wpid.txt");
    let wpgid = number_in(apps, "wpgid.txt");
    let wppid = number_in(apps, "wppid.txt");
    let pgid = number_in(apps, "pgid.txt");
    // The daemon leads its own process group, so its id is the id of that group. The number
    // of `Daemon::pid` is only compared.
    assert_eq!(wpgid, wpid);
    assert_ne!(wpgid, daemon.pid());
    assert_eq!(wppid, daemon.pid());
    assert_ne!(pgid, wpgid);
    assert_ne!(pgid, daemon.pid());
}

#[tokio::test(flavor = "local")]
async fn case_03_the_standard_input_of_the_command_is_at_its_end() {
    let case = LauncherCase::new();

    let started = case.start(case.step(STDIN)).await;
    let result = case.result();

    assert_eq!(result.exit, Exit::Exited { code: 0 });
    assert_eq!(read(&case.work, "stdin.txt"), "eof\n");

    wrapper_ends_with_0(started).await;
}

#[test]
fn case_04_the_output_of_the_command_does_not_reach_the_output_of_the_daemon() {
    let sb = Sandbox::new();
    sb.write_workflow("demo", "noisy", &workflow_text("noisy", "talk", NOISY));
    let daemon = sb.start_daemon();

    let id = sb.run_start("demo", "noisy");
    sb.wait_finished(&id);
    let out = daemon.terminate();

    assert!(sb.apps_root().join("done.txt").exists());
    for mark in ["OUT-120-MARK", "ERR-120-MARK"] {
        assert!(!out.stdout.contains(mark), "{mark}: {out:?}");
        assert!(!out.stderr.contains(mark), "{mark}: {out:?}");
    }
}

#[tokio::test(flavor = "local")]
async fn case_05_a_command_that_exits_with_3_gives_that_code_and_no_stop() {
    let case = LauncherCase::new();

    let started = case.start(case.step("exit 3")).await;
    let result = case.result();

    // The run id, the step, the attempt, the format and `started_at` are checked by `result`.
    assert_eq!(result.exit, Exit::Exited { code: 3 });
    assert_eq!(result.stop, None);
    assert_eq!(result.ended_at, t0());

    // The result file is written, so the process ends with the code 0 whatever the command did.
    wrapper_ends_with_0(started).await;
}
