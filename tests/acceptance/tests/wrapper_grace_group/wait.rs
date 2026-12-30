//! Cases 1 and 2: the wait after the termination signal covers a child that outlives the
//! shell (specification, GW2 to GW4, GW6, GW8, GW10, GE1 to GE3, GD1, GD4).
//!
//! The timeout is `1m` and the grace `10s`. The only thing that is signalled here is the step
//! that the test itself started, by its own wrapper (120 X3 a). The two ids that a command
//! writes into `shell.txt` and `child.txt` are only looked up.
//!
//! In both cases the shell of the step dies of the termination signal at once, and its child
//! lives on. A file that the child writes after the shell has ended, on the request of the
//! test, shows that the child is alive; at that moment no result may exist.

use pero_contracts::state::{Exit, StopCause};
use pero_wrapper::GROUP_POLL;

use crate::support::{Case, FINISH, LINGER, checked, secs, t0_plus, wrapper_ends_with_0};

#[tokio::test(flavor = "local")]
async fn case_1_a_child_that_outlives_the_shell_is_waited_for_until_the_grace_has_passed() {
    let case = Case::new();

    let started = case.start(case.step_with_limits(LINGER)).await;
    checked(&case, &started, || {
        case.wait_for_file("ready.txt");
        let shell = case.process_of("shell.txt");
        let child = case.process_of("child.txt");
        // The deadline passes: the wrapper sends the termination signal at T0 + 60 s.
        case.move_clock(secs(60));
        shell.wait_ended();
        // The child answers after the shell has ended, so nothing has ended the group. A
        // wrapper that ends the group as soon as the shell has ended never gets this answer.
        case.write_file("ping1.txt");
        case.wait_for_file("pong1.txt");
        case.no_result_yet();
        // The grace passes.
        case.move_clock(secs(10));
        let result = case.result();

        assert_eq!(result.exit, Exit::Signaled { signal: 15 });
        assert_eq!(result.stop, Some(StopCause::Timeout));
        assert_eq!(result.ended_at, t0_plus(70));

        // A wrapper that waits for the child and never ends the group lets the child run to
        // the end of its loop, and the child then writes `survived.txt` before it ends.
        child.wait_ended();
        assert!(!case.work.join("survived.txt").exists());
    });

    wrapper_ends_with_0(started).await;
}

#[tokio::test(flavor = "local")]
async fn case_2_when_the_child_has_finished_its_work_the_stop_ends_one_poll_later() {
    let case = Case::new();

    let started = case.start(case.step_with_limits(FINISH)).await;
    checked(&case, &started, || {
        case.wait_for_file("ready.txt");
        let shell = case.process_of("shell.txt");
        let child = case.process_of("child.txt");
        // The deadline passes: the wrapper sends the termination signal at T0 + 60 s.
        case.move_clock(secs(60));
        shell.wait_ended();
        // The child has seen the termination signal and goes on with its work.
        case.wait_for_file("term.txt");
        case.no_result_yet();
        // The child saves its work and ends. Nothing tells the wrapper.
        case.write_file("go.txt");
        case.wait_for_file("saved.txt");
        child.wait_ended();
        // One poll, far from the end of the grace at T0 + 70 s.
        case.move_clock(GROUP_POLL);
        let result = case.result();

        assert_eq!(result.exit, Exit::Signaled { signal: 15 });
        assert_eq!(result.stop, Some(StopCause::Timeout));
        // Both hold. Nearly always the first look of the wrapper after the end of the shell
        // finds the child and sets the poll to T0 + 61 s. On a machine so slow that this look
        // comes only after the child has ended, it finds the group empty at T0 + 60 s.
        assert!(
            result.ended_at == t0_plus(60) || result.ended_at == t0_plus(61),
            "{result:?}"
        );

        assert_eq!(case.read_file("saved.txt"), "saved\n");
    });

    wrapper_ends_with_0(started).await;
}
