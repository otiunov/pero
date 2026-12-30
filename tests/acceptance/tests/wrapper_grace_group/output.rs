//! Case 4: what a member of the group writes while the wrapper waits for it reaches the log
//! (specification, GC1, GC2, GW6, GE3; 121 O3, H5).
//!
//! The timeout is `1m` and the grace `10s`. The only thing that is signalled here is the step
//! that the test itself started, by its own wrapper (120 X3 a). The id that the command
//! writes into `shell.txt` is only looked up.

use pero_acceptance::t0;
use pero_contracts::state::{Exit, StopCause};

use crate::support::{Case, LINGERLOG, OUT, checked, line, secs, t0_plus, wrapper_ends_with_0};

#[tokio::test(flavor = "local")]
async fn case_4_what_a_member_writes_while_the_wrapper_waits_for_it_reaches_the_log() {
    let case = Case::new();

    let step = case.with_log_file(case.step_with_limits(LINGERLOG));
    let started = case.start(step).await;
    checked(&case, &started, || {
        case.wait_for_file("ready.txt");
        let shell = case.process_of("shell.txt");
        // The line of the shell is in the file before the clock is moved, so its time is T0.
        let log = case.wait_for_log_lines(1);
        assert_eq!(log, [line(t0(), OUT, false, "before")]);
        // The deadline passes: the wrapper sends the termination signal at T0 + 60 s.
        case.move_clock(secs(60));
        shell.wait_ended();
        // The child writes its line after the shell has ended, while the wrapper waits for
        // it: the line has the time of its read, T0 + 60 s.
        case.write_file("ping.txt");
        let log = case.wait_for_log_lines(2);
        assert_eq!(log.len(), 2, "{log:?}");
        assert_eq!(log[1], line(t0_plus(60), OUT, false, "alive"));
        case.no_result_yet();
        // The grace passes.
        case.move_clock(secs(10));
        let result = case.result();

        assert_eq!(result.exit, Exit::Signaled { signal: 15 });
        assert_eq!(result.stop, Some(StopCause::Timeout));
        assert_eq!(result.ended_at, t0_plus(70));
    });

    // The clock is not moved again: the forced end of the group ended every process that held
    // the pipes, so the capture ended with its pipes and not with its bound.
    wrapper_ends_with_0(started).await;

    // The child was ended before it could write `survived`.
    assert_eq!(
        case.final_log(),
        [
            line(t0(), OUT, false, "before"),
            line(t0_plus(60), OUT, false, "alive"),
        ]
    );
}
