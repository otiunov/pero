//! Cases 6 to 8: the times of the result and a deadline that is not reached (specification,
//! T1 to T3, T5, E1, S12).
//!
//! Nothing is stopped here. The command GATE ends when the test writes `go.txt`, and gives up
//! by itself after 200 rounds.

use pero_acceptance::t0;
use pero_contracts::state::Exit;

use crate::support::{LauncherCase, gate, secs, t0_plus, wrapper_ends_with_0};

#[tokio::test(flavor = "local")]
async fn case_06_the_two_times_of_the_result_are_read_from_the_clock() {
    let case = LauncherCase::new();

    let started = case.start(case.step(&gate(4))).await;
    case.wait_for_file("ready.txt");
    case.move_clock(5);
    case.write_go();
    let result = case.result();

    assert_eq!(result.exit, Exit::Exited { code: 4 });
    assert_eq!(result.stop, None);
    assert_eq!(result.started_at, t0());
    assert_eq!(result.ended_at, t0_plus(5));

    wrapper_ends_with_0(started).await;
}

#[tokio::test(flavor = "local")]
async fn case_07_a_second_before_the_deadline_nothing_is_stopped() {
    let case = LauncherCase::new();

    let started = case.start(case.step(&gate(0)).timeout(secs(60))).await;
    case.wait_for_file("ready.txt");
    case.move_clock(59);
    case.write_go();
    let result = case.result();

    assert_eq!(result.exit, Exit::Exited { code: 0 });
    assert_eq!(result.stop, None);
    assert_eq!(result.ended_at, t0_plus(59));

    wrapper_ends_with_0(started).await;
}

#[tokio::test(flavor = "local")]
async fn case_08_without_a_timeout_a_day_passes_and_nothing_is_stopped() {
    let case = LauncherCase::new();

    let started = case.start(case.step(&gate(0))).await;
    case.wait_for_file("ready.txt");
    case.move_clock(24 * 60 * 60);
    case.write_go();
    let result = case.result();

    assert_eq!(result.exit, Exit::Exited { code: 0 });
    assert_eq!(result.stop, None);

    wrapper_ends_with_0(started).await;
}
