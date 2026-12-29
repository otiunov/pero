//! Cases 9 to 16: the timeout and the stop sequence (specification, T2 to T5, S2 to S6, S12,
//! C3, E2, E7).
//!
//! The timeout is `1m` and the grace `10s` unless a case says otherwise. The only thing that
//! is signalled here is the step that the test itself started, by its own wrapper (X3 a).
//! Every command ends by itself within 25 seconds, also when its wrapper does nothing.
//!
//! No case asserts the interim of decision D4. In every case but 14 the group of the step is
//! empty when its shell has ended, or the grace passes while the shell still runs, and case
//! 14 asserts only what holds whether the wait covers the shell alone or the whole group.

use pero_acceptance::t0;
use pero_contracts::state::{Exit, StopCause};
use pero_wrapper::StepStart;

use crate::support::{
    BACKGROUND, LEFTOVER, LauncherCase, SLEEP, STUBBORN, TRAP, process_of, secs, t0_plus,
    wait_for_file, wrapper_ends_with_0,
};

/// The step of this command with the timeout `1m` and the grace `10s`.
fn step(case: &LauncherCase, command: &str) -> StepStart {
    case.step(command).timeout(secs(60)).grace(secs(10))
}

#[tokio::test(flavor = "local")]
async fn case_09_the_timeout_ends_a_command_with_the_termination_signal() {
    let case = LauncherCase::new();

    let started = case.start(step(&case, SLEEP)).await;
    case.wait_for_file("ready.txt");
    case.move_clock(60);
    let result = case.result();

    assert_eq!(result.exit, Exit::Signaled { signal: 15 });
    assert_eq!(result.stop, Some(StopCause::Timeout));
    assert_eq!(result.ended_at, t0_plus(60));

    wrapper_ends_with_0(started).await;
}

#[tokio::test(flavor = "local")]
async fn case_10_a_command_that_handles_the_signal_keeps_its_exit_code_and_is_stopped() {
    let case = LauncherCase::new();

    let started = case.start(step(&case, TRAP)).await;
    case.wait_for_file("ready.txt");
    case.move_clock(60);
    let result = case.result();

    assert_eq!(result.exit, Exit::Exited { code: 7 });
    assert_eq!(result.stop, Some(StopCause::Timeout));
    assert_eq!(result.ended_at, t0_plus(60));

    wrapper_ends_with_0(started).await;
}

#[tokio::test(flavor = "local")]
async fn case_11_a_command_that_ignores_the_signal_is_killed_when_the_grace_has_passed() {
    let case = LauncherCase::new();

    let started = case.start(step(&case, STUBBORN)).await;
    case.wait_for_file("ready.txt");
    case.move_clock(60);
    // The command has seen the termination signal and goes on.
    case.wait_for_file("term.txt");
    case.move_clock(10);
    let result = case.result();

    assert_eq!(result.exit, Exit::Signaled { signal: 9 });
    assert_eq!(result.stop, Some(StopCause::Timeout));
    assert_eq!(result.ended_at, t0_plus(70));

    wrapper_ends_with_0(started).await;
}

#[tokio::test(flavor = "local")]
async fn case_12_with_a_grace_of_0s_the_kill_follows_the_termination_signal_at_once() {
    let case = LauncherCase::new();

    let stubborn = case.step(STUBBORN).timeout(secs(60)).grace(secs(0));
    let started = case.start(stubborn).await;
    case.wait_for_file("ready.txt");
    case.move_clock(60);
    let result = case.result();

    assert_eq!(result.exit, Exit::Signaled { signal: 9 });
    assert_eq!(result.stop, Some(StopCause::Timeout));
    assert_eq!(result.ended_at, t0_plus(60));

    wrapper_ends_with_0(started).await;
}

#[tokio::test(flavor = "local")]
async fn case_13_the_grace_is_counted_from_the_termination_signal() {
    let case = LauncherCase::new();

    let started = case.start(step(&case, STUBBORN)).await;
    case.wait_for_file("ready.txt");
    // Far beyond the deadline: the signal is sent at T0 + 600 s.
    case.move_clock(600);
    case.wait_for_file("term.txt");
    case.move_clock(10);
    let result = case.result();

    // A wrapper that counts the grace from the deadline kills at once, at T0 + 600 s.
    assert_eq!(result.exit, Exit::Signaled { signal: 9 });
    assert_eq!(result.stop, Some(StopCause::Timeout));
    assert_eq!(result.ended_at, t0_plus(610));

    wrapper_ends_with_0(started).await;
}

#[tokio::test(flavor = "local")]
async fn case_14_after_a_stop_nothing_of_the_group_is_left() {
    let case = LauncherCase::new();

    let started = case.start(step(&case, LEFTOVER)).await;
    case.wait_for_file("ready.txt");
    // The two ids are read from files, so they are only looked up.
    let shell = process_of(&case.work, "shell.txt");
    let child = process_of(&case.work, "child.txt");
    case.move_clock(60);
    // The clock is moved the second time only after the shell has ended, so the kill at the
    // end of the grace never reaches a running shell.
    shell.wait_ended();
    case.move_clock(10);
    let result = case.result();

    assert_eq!(result.exit, Exit::Signaled { signal: 15 });
    assert_eq!(result.stop, Some(StopCause::Timeout));
    // Both hold: the child that outlives the shell is killed as soon as the shell has ended,
    // or when the grace has passed.
    assert!(
        result.ended_at == t0_plus(60) || result.ended_at == t0_plus(70),
        "{result:?}"
    );

    // A wrapper that does not kill what outlives the shell lets the child live to the end of
    // its `sleep`, and the child then writes `survived.txt` before it ends.
    child.wait_ended();
    assert!(!case.work.join("survived.txt").exists());

    wrapper_ends_with_0(started).await;
}

#[tokio::test(flavor = "local")]
async fn case_15_a_timeout_of_0s_stops_the_command_as_soon_as_it_is_started() {
    let case = LauncherCase::new();

    let at_once = case.step("exec sleep 25").timeout(secs(0)).grace(secs(10));
    let started = case.start(at_once).await;
    // The clock is not moved.
    let result = case.result();

    assert_eq!(result.exit, Exit::Signaled { signal: 15 });
    assert_eq!(result.stop, Some(StopCause::Timeout));
    assert_eq!(result.ended_at, t0());

    wrapper_ends_with_0(started).await;
}

#[tokio::test(flavor = "local")]
async fn case_16_what_a_command_leaves_behind_after_a_normal_end_is_not_signalled() {
    let case = LauncherCase::new();

    let started = case.start(step(&case, BACKGROUND)).await;
    let result = case.result();

    assert_eq!(result.exit, Exit::Exited { code: 0 });
    assert_eq!(result.stop, None);
    assert_eq!(result.ended_at, t0());

    // The process that the command left behind lives on and writes its file a second later.
    wait_for_file(&case.work, "survived.txt");

    wrapper_ends_with_0(started).await;
}
