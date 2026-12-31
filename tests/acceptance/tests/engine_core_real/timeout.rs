//! The timeout of a step with a real wrapper: case 72 (specification, D17 and Q2 to Q4).

use std::collections::BTreeMap;
use std::path::Path;

use pero_acceptance::{poll_until, t0, within};
use pero_contracts::Duration;
use pero_contracts::state::{FailureReason, RunStatus, StepStatus};
use pero_wrapper::GROUP_POLL;

use crate::support::Real;

#[tokio::test(flavor = "local")]
async fn case_72_the_timeout_of_a_step() {
    // The step has the timeout of `HEAD`, 1 minute, and the default grace, 60 s. Its command
    // ends by itself after 25 seconds, also when the test fails or the wrapper does nothing.
    let real = Real::new(
        "steps:\n  - id: a\n    run: echo ready > \"$PERO_OUTPUT_DIR/ready.txt\"; exec sleep 25\n",
    )
    .await;

    let run = real.started(BTreeMap::new()).await;
    let end = tokio::task::spawn_local(run.end());
    let ready = format!("{}/ready.txt", real.step_files("a").output_dir);
    poll_until("the file ready.txt of the command", || {
        Path::new(&ready).is_file().then_some(())
    })
    .await;

    // The timeout passes on the clock of the wrapper, which is the clock file of the
    // sandbox. Then the wrapper polls the group of the command on that clock, so the test
    // moves it at every poll that finds the run unfinished. How many moves that takes is
    // not asserted (Q4).
    let timeout = t0()
        .checked_add(Duration::from_secs(60))
        .expect("T0 + 60 s is a timestamp");
    real.sandbox.clock().set(timeout);
    poll_until("the end of the run", || {
        if end.is_finished() {
            return Some(());
        }
        real.sandbox.clock().advance(GROUP_POLL);
        None
    })
    .await;
    let answer = match within("the answer of the task that awaits the end", end).await {
        Ok(answer) => answer,
        Err(error) => panic!("the task that awaits the end of the run failed: {error}"),
    };

    match answer {
        Ok(status) => assert_eq!(status, RunStatus::Failed),
        Err(error) => panic!("end() answered with an error: {error:?}"),
    }
    let state = real.stored_step("a").await;
    assert_eq!(state.status, StepStatus::Failed);
    assert_eq!(state.attempts.len(), 1);
    let attempt = &state.attempts[0];
    let result = real.stored_result("a").await;
    assert_eq!(attempt.reason, Some(FailureReason::Timeout));
    assert_eq!(attempt.exit_code, None);
    // The signal is the one that the result names: 15, or 9 on a machine so slow that the
    // grace passed first.
    let signal = match result.exit {
        pero_contracts::state::Exit::Signaled { signal } => signal,
        other => panic!("the result of the attempt names no signal: {other:?}"),
    };
    assert!(signal == 15 || signal == 9, "the signal {signal}");
    assert_eq!(attempt.signal, Some(signal));
    assert_eq!(attempt.ended_at, Some(result.ended_at));
    assert!(
        result.ended_at >= timeout,
        "the attempt ended at {}, before the timeout",
        result.ended_at
    );
}
