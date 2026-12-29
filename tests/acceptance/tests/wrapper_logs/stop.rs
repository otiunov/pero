//! Cases 63 to 69: the capture next to the stop sequence, and processes that a command leaves
//! behind (specification, O3, O7, H1 to H6, D6, G6, sections 4.2 and 4.7; 120 R2, R3, R5, T3).
//!
//! The timeout is `1m` and the grace `10s` where a case names a timeout. The only thing that
//! is signalled here is the step that the test itself started, by its own wrapper: through
//! the timeout in cases 63 to 65, and through a `Stopper` of a `StartedStep` that the test
//! still holds in cases 66 and 69 (120 X3).
//!
//! No case stops a step in which a process outlives the shell (XL5): the commands that are
//! stopped are one process (63, 66, 69), wait for their child before the shell exits (64), or
//! run until the kill (65). The processes that SOON and HOLDER leave behind belong to steps
//! that nothing stops; they are never signalled and never looked at, and end by themselves
//! after 1 and 20 seconds.

use std::os::unix::process::ExitStatusExt;

use pero_acceptance::{t0, wait_for, wait_wrapper};
use pero_contracts::Duration;
use pero_contracts::state::{Exit, StopCause};
use pero_wrapper::{LOG_DRAIN, StepStart, StopRequest};

use crate::support::{
    Case, EARLY, HEADER, HOLDER, OUT, SLEEPLOG, SOON, STUBBORNLOG, TRAPLOG, line, secs, t0_plus,
    texts_of, wrapper_ends_with_0,
};

/// The step of this command with the timeout `1m` and the grace `10s`.
fn step_with_timeout(case: &Case, command: &str) -> StepStart {
    case.step(command).timeout(secs(60)).grace(secs(10))
}

#[tokio::test(flavor = "local")]
async fn case_063_the_timeout_stops_a_command_whose_output_is_captured() {
    let case = Case::new();

    let started = case.start(step_with_timeout(&case, SLEEPLOG)).await;
    case.wait_for_file("ready.txt");
    // The line is in the file before the clock is moved, so its time is T0.
    case.wait_for_log_lines(1);
    case.move_clock(60);
    let result = case.result();
    wrapper_ends_with_0(started).await;
    let log = case.final_log();

    assert_eq!(result.exit, Exit::Signaled { signal: 15 });
    assert_eq!(result.stop, Some(StopCause::Timeout));
    assert_eq!(result.ended_at, t0_plus(60));
    assert_eq!(log, [line(t0(), OUT, false, "before")]);
}

#[tokio::test(flavor = "local")]
async fn case_064_output_that_is_written_during_the_stop_is_captured() {
    let case = Case::new();

    let started = case.start(step_with_timeout(&case, TRAPLOG)).await;
    case.wait_for_file("ready.txt");
    case.move_clock(60);
    let result = case.result();
    wrapper_ends_with_0(started).await;
    let log = case.final_log();

    assert_eq!(result.exit, Exit::Exited { code: 7 });
    assert_eq!(result.stop, Some(StopCause::Timeout));
    assert_eq!(result.ended_at, t0_plus(60));
    // The command writes the line only after the termination signal, which the wrapper sends
    // at T0 + 60 s. The `err` lines are not asserted: a shell may report there the job that
    // its `wait` found ended by a signal.
    let out: Vec<_> = log.into_iter().filter(|line| line.1 == OUT).collect();
    assert_eq!(out, [line(t0_plus(60), OUT, false, "stopping")]);
}

#[tokio::test(flavor = "local")]
async fn case_065_after_the_kill_the_pipes_end_and_the_capture_with_them() {
    let case = Case::new();

    let started = case.start(step_with_timeout(&case, STUBBORNLOG)).await;
    case.wait_for_file("ready.txt");
    // The line is in the file before the clock is moved, so its time is T0.
    case.wait_for_log_lines(1);
    case.move_clock(60);
    // The command has seen the termination signal and goes on.
    case.wait_for_file("term.txt");
    case.move_clock(10);
    let result = case.result();
    // The wrapper ends although the clock is not moved again: after the kill the pipes end.
    wrapper_ends_with_0(started).await;
    let log = case.final_log();

    assert_eq!(result.exit, Exit::Signaled { signal: 9 });
    assert_eq!(result.stop, Some(StopCause::Timeout));
    assert_eq!(result.ended_at, t0_plus(70));
    assert_eq!(log, [line(t0(), OUT, false, "begin")]);
}

#[tokio::test(flavor = "local")]
async fn case_066_a_request_right_after_the_start_leaves_a_whole_log_or_none() {
    let case = Case::new();

    let started = case.start(case.step(EARLY)).await;
    // At once: the request races with the start of the wrapper.
    let request = started.stopper().request_stop();
    assert!(matches!(request, Ok(StopRequest::Sent)), "{request:?}");
    // The wait is the `wait_for` inside `wait_wrapper`: a wrapper that neither ends nor
    // writes a result fails the case on the watchdog.
    let status = wait_wrapper(started).await;

    let temporary = case.attempt.join(".attempt-1.log.tmp");
    match (status.code(), status.signal()) {
        // (i) The wrapper was listening: it created the log, started the command, or was
        // about to, and stopped it.
        (Some(0), _) => {
            assert!(case.result_file.exists(), "{status:?}");
            let result = case.result();
            assert_eq!(result.exit, Exit::Signaled { signal: 15 });
            assert_eq!(result.stop, Some(StopCause::Requested));
            assert!(case.final_log().is_empty());
            assert_eq!(case.log_bytes(), HEADER);
        }
        // (ii) The request came before the wrapper could listen: it started no command and
        // wrote nothing, the log file included.
        (None, Some(15)) => {
            assert!(!case.result_file.exists(), "{status:?}");
            assert!(!case.log_file.exists(), "{status:?}");
            assert!(!temporary.exists(), "{status:?}");
            assert!(!case.work.join("started.txt").exists(), "{status:?}");
        }
        // Any third outcome fails.
        _ => panic!("the wrapper ended with {status:?}, which is neither of the two outcomes"),
    }
}

#[tokio::test(flavor = "local")]
async fn case_067_the_capture_goes_on_until_the_pipes_end_and_the_end_time_does_not_wait() {
    let case = Case::new();

    let started = case.start(case.step(SOON)).await;
    // The clock is not moved.
    let result = case.result();
    wrapper_ends_with_0(started).await;
    let log = case.final_log();

    assert_eq!(result.exit, Exit::Exited { code: 0 });
    assert_eq!(result.stop, None);
    assert_eq!(result.ended_at, t0());
    let out: Vec<_> = log.into_iter().filter(|line| line.1 == OUT).collect();
    assert_eq!(
        out,
        [
            line(t0(), OUT, false, "first"),
            line(t0(), OUT, false, "late"),
        ]
    );
}

#[tokio::test(flavor = "local")]
async fn case_068_a_pipe_that_stays_open_is_read_for_the_drain_time_and_no_longer() {
    let case = Case::new();
    assert_eq!(LOG_DRAIN, Duration::from_secs(1));

    let started = case.start(case.step(HOLDER)).await;
    // What the command wrote before its end is in the file before the clock is moved.
    case.wait_for_log_lines(2);
    // The test cannot see the moment at which the shell is collected, so it moves the clock
    // at every look that does not find the result: the bound passes at the latest one move
    // after the collection.
    let what = format!(
        "the result file {}, with the clock moved by {LOG_DRAIN} at every look",
        case.result_file.display()
    );
    wait_for(&what, || {
        if case.result_file.exists() {
            Some(())
        } else {
            case.sb.clock().advance(LOG_DRAIN);
            None
        }
    });
    let result = case.result();
    wrapper_ends_with_0(started).await;
    let log = case.final_log();

    assert_eq!(result.exit, Exit::Exited { code: 0 });
    assert_eq!(result.stop, None);
    assert!(result.ended_at >= t0(), "{result:?}");
    // Exactly the two lines, both `out`: a wrapper that waits for the pipe without a bound
    // ends only with the process that the command left behind, and then `late` is in the log.
    assert_eq!(log.len(), 2, "{log:?}");
    assert_eq!(texts_of(&log, OUT), ["before", "done"]);
}

#[tokio::test(flavor = "local")]
async fn case_069_a_stop_request_stops_a_command_whose_output_is_captured() {
    let case = Case::new();

    let started = case.start(case.step(SLEEPLOG)).await;
    let stopper = started.stopper();
    case.wait_for_file("ready.txt");
    let request = stopper.request_stop();
    assert!(matches!(request, Ok(StopRequest::Sent)), "{request:?}");
    let result = case.result();
    wrapper_ends_with_0(started).await;
    let log = case.final_log();

    assert_eq!(result.exit, Exit::Signaled { signal: 15 });
    assert_eq!(result.stop, Some(StopCause::Requested));
    assert_eq!(result.ended_at, t0());
    assert_eq!(log, [line(t0(), OUT, false, "before")]);
}
