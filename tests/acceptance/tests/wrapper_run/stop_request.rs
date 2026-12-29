//! Cases 17 to 20: the stop request (specification, R1 to R3, R5, Q1, Q3, L1 to L3, S2 to S4,
//! E2, section 4.5, WH2).
//!
//! What a test asks the product to signal here is the wrapper of a step that the test itself
//! started and still holds (X3): every request is made before the `StartedStep` is given to
//! `wait_wrapper`. Cases 17, 19 and 20 ask through a `Stopper` of that step. Case 18 is the
//! one place that calls the public `pero_wrapper::request_stop`, with the unchanged value of
//! `StartedStep::process()`; after the end of the wrapper that value is only looked up.
//! No test builds or changes a `ProcessRef`.

use std::os::unix::process::ExitStatusExt;

use pero_acceptance::{t0, wait_wrapper};
use pero_contracts::state::{Exit, ProcessRef, StopCause};
use pero_wrapper::{StopRequest, wrapper_is_alive};

use crate::support::{EARLY, LauncherCase, SLEEP, STUBBORN, secs, t0_plus, wrapper_ends_with_0};

#[tokio::test(flavor = "local")]
async fn case_17_a_request_through_the_stopper_stops_the_command() {
    let case = LauncherCase::new();

    let started = case.start(case.step(SLEEP).timeout(secs(60))).await;
    let stopper = started.stopper();
    case.wait_for_file("ready.txt");
    let request = stopper.request_stop();
    assert!(matches!(request, Ok(StopRequest::Sent)), "{request:?}");
    let result = case.result();

    assert_eq!(result.exit, Exit::Signaled { signal: 15 });
    assert_eq!(result.stop, Some(StopCause::Requested));
    assert_eq!(result.ended_at, t0());

    wrapper_ends_with_0(started).await;
}

#[tokio::test(flavor = "local")]
async fn case_18_a_request_through_the_process_of_the_step_stops_the_command() {
    let case = LauncherCase::new();

    let started = case.start(case.step(SLEEP)).await;
    // The value of `StartedStep::process()`, cloned and never changed.
    let p: ProcessRef = match started.process() {
        Some(process) => process.clone(),
        None => panic!("StartedStep::process() is None"),
    };
    case.wait_for_file("ready.txt");
    let alive_before = wrapper_is_alive(&p);
    assert!(matches!(alive_before, Ok(true)), "{alive_before:?}");
    // The step is still held: `started` is given to `wait_wrapper` only below.
    let request = pero_wrapper::request_stop(&p);
    assert!(matches!(request, Ok(StopRequest::Sent)), "{request:?}");
    let result = case.result();

    assert_eq!(result.exit, Exit::Signaled { signal: 15 });
    assert_eq!(result.stop, Some(StopCause::Requested));

    wrapper_ends_with_0(started).await;

    // Only a look: nothing is asked to stop any more.
    let alive_after = wrapper_is_alive(&p);
    assert!(matches!(alive_after, Ok(false)), "{alive_after:?}");
}

#[tokio::test(flavor = "local")]
async fn case_19_a_requested_stop_kills_a_command_that_ignores_the_signal_after_the_grace() {
    let case = LauncherCase::new();

    // The grace `10s` and no timeout.
    let started = case.start(case.step(STUBBORN).grace(secs(10))).await;
    case.wait_for_file("ready.txt");
    let request = started.stopper().request_stop();
    assert!(matches!(request, Ok(StopRequest::Sent)), "{request:?}");
    // The command has seen the termination signal and goes on.
    case.wait_for_file("term.txt");
    case.move_clock(10);
    let result = case.result();

    assert_eq!(result.exit, Exit::Signaled { signal: 9 });
    assert_eq!(result.stop, Some(StopCause::Requested));
    assert_eq!(result.ended_at, t0_plus(10));

    wrapper_ends_with_0(started).await;
}

#[tokio::test(flavor = "local")]
async fn case_20_a_request_right_after_the_start_stops_the_command_or_ends_the_wrapper() {
    let case = LauncherCase::new();

    let started = case.start(case.step(EARLY)).await;
    // At once: the request races with the start of the wrapper.
    let request = started.stopper().request_stop();
    assert!(matches!(request, Ok(StopRequest::Sent)), "{request:?}");
    // The wait is the `wait_for` inside `wait_wrapper`: a wrapper that neither ends nor
    // writes a result fails the case on the watchdog.
    let status = wait_wrapper(started).await;

    match (status.code(), status.signal()) {
        // (i) The wrapper was listening: it started the command, or was about to, and stopped
        // it.
        (Some(0), _) => {
            assert!(case.result_file.exists(), "{status:?}");
            let result = case.result();
            assert_eq!(result.exit, Exit::Signaled { signal: 15 });
            assert_eq!(result.stop, Some(StopCause::Requested));
        }
        // (ii) The request came before the wrapper could listen: it started no command and
        // wrote nothing.
        (None, Some(15)) => {
            assert!(!case.result_file.exists(), "{status:?}");
            assert!(!case.work.join("started.txt").exists(), "{status:?}");
        }
        // Any third outcome fails.
        _ => panic!("the wrapper ended with {status:?}, which is neither of the two outcomes"),
    }
}
