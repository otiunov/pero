//! Case 3: a second stop request during the wait for the group changes nothing
//! (specification, GR1, GR2, GW6, GE3, GD11; 120 Q3, Q5).
//!
//! What the test asks the product to signal is the wrapper of a step that the test itself
//! started and still holds (120 X3 b, XG2): both requests go through one `Stopper` of that
//! step, and both are made before the `StartedStep` is given to `wait_wrapper`. Nothing else
//! is asked to stop anything.

use pero_contracts::state::{Exit, StopCause};
use pero_wrapper::StopRequest;

use crate::support::{Case, LINGER, checked, secs, t0_plus, wrapper_ends_with_0};

#[tokio::test(flavor = "local")]
async fn case_3_a_second_stop_request_during_the_wait_for_the_group_changes_nothing() {
    let case = Case::new();

    // The grace `10s` and no timeout.
    let started = case.start(case.step(LINGER).grace(secs(10))).await;
    let stopper = started.stopper();
    checked(&case, &started, || {
        case.wait_for_file("ready.txt");
        let shell = case.process_of("shell.txt");
        let child = case.process_of("child.txt");
        // The clock is not moved: the stop begins at T0.
        let first = stopper.request_stop();
        assert!(matches!(first, Ok(StopRequest::Sent)), "{first:?}");
        shell.wait_ended();
        // The child answers after the shell has ended: the wrapper waits for it.
        case.write_file("ping1.txt");
        case.wait_for_file("pong1.txt");
        case.no_result_yet();
        let second = stopper.request_stop();
        assert!(matches!(second, Ok(StopRequest::Sent)), "{second:?}");
        // The child answers after the second request too: the request has neither ended the
        // group nor cut the wait short.
        case.write_file("ping2.txt");
        case.wait_for_file("pong2.txt");
        case.no_result_yet();
        // The grace passes, counted from the first request.
        case.move_clock(secs(10));
        let result = case.result();

        assert_eq!(result.exit, Exit::Signaled { signal: 15 });
        assert_eq!(result.stop, Some(StopCause::Requested));
        assert_eq!(result.ended_at, t0_plus(10));

        child.wait_ended();
        assert!(!case.work.join("survived.txt").exists());
    });

    wrapper_ends_with_0(started).await;
}
