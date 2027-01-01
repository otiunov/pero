//! The delay: the cases 16 and 25 (specification, 4.2, DL1 to DL3).

use std::num::NonZeroU32;

use pero_contracts::state::{RunStatus, StepStatus};
use pero_contracts::{Duration, Timestamp};
use pero_engine::retry_delay;

use crate::kit::{FAR, end_attempt, failed_with, pending, state_of};
use crate::support::{Fixture, at, exited, rid_ref, run_state, start, started};

#[tokio::test(flavor = "local")]
async fn case_16_a_delay_that_does_not_fit() {
    let fx = Fixture::new(FAR).await;

    // The run is left as it is: the test does not await its end.
    let _run = started(&fx.engine(), start()).await;
    fx.launched("a").await;
    end_attempt(&fx, "a", 1, 5, exited(1));
    pending(&fx, 1).await;
    let deadline = fx.clock.next_deadline();
    let stored = fx.stored_step("a").await;

    fx.clock.set(at(1_000_000_000));
    fx.settle().await;

    assert_eq!(Timestamp::MAX.to_string(), "9998-12-31T23:59:59.999Z");
    assert_eq!(deadline, Some(Timestamp::MAX));
    assert_eq!(
        stored,
        state_of(
            &fx,
            "a",
            StepStatus::WaitingForRetry,
            Some(Timestamp::MAX),
            vec![failed_with(1, 0, 5, 1)],
        )
    );
    // Nothing follows the move: the step still waits.
    assert_eq!(
        fx.names().last().map(String::as_str),
        Some("a waiting_for_retry"),
        "{:?}",
        fx.names()
    );
    assert_eq!(
        fx.stored_run(&rid_ref()).await,
        run_state(RunStatus::Running, None)
    );
    assert_eq!(fx.clock.pending_sleeps(), 1);
    assert_eq!(fx.clock.next_deadline(), Some(Timestamp::MAX));
    assert_eq!(fx.count("start a"), 1);
}

/// The multiplier `b` of a row.
fn backoff(b: u32) -> NonZeroU32 {
    match NonZeroU32::new(b) {
        Some(backoff) => backoff,
        None => panic!("the multiplier of a row is 0"),
    }
}

#[test]
fn case_25_retry_delay() {
    const LARGEST: u32 = 4_294_967_295;
    assert_eq!(LARGEST, u32::MAX);
    // `d`, `b`, `n`, and the answer in seconds.
    let rows: [(u64, u32, u32, u64); 17] = [
        (30, 2, 1, 30),
        (30, 2, 2, 60),
        (30, 2, 3, 120),
        (30, 2, 0, 30),
        (30, 1, 1_000, 30),
        (0, 7, 5, 0),
        (0, LARGEST, LARGEST, 0),
        (1, 1, LARGEST, 1),
        (1, 2, 64, 9_223_372_036_854_775_808),
        (1, 2, 65, u64::MAX),
        (1, 2, 66, u64::MAX),
        (1, LARGEST, 2, 4_294_967_295),
        (1, LARGEST, 3, 18_446_744_065_119_617_025),
        (1, LARGEST, 4, u64::MAX),
        (u64::MAX, 1, 9, u64::MAX),
        (u64::MAX, 2, 2, u64::MAX),
        (3, 3, LARGEST, u64::MAX),
    ];
    for (d, b, n, seconds) in rows {
        assert_eq!(
            retry_delay(Duration::from_secs(d), backoff(b), n),
            Duration::from_secs(seconds),
            "retry_delay({d} s, {b}, {n})"
        );
    }
}
