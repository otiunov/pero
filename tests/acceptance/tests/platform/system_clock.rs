//! Cases 7 to 12: the system clock (specification, SC1 to SC6).
//!
//! “Poll” is one call of `poll` with a waker that counts its wake-ups. The cases that have to
//! wait run under Tokio's paused timer, which moves only when the test advances it.

use std::fs;
use std::task::Poll;
use std::time::{Duration as StdDuration, UNIX_EPOCH};

use pero_contracts::{Clock, Duration, Timestamp};
use pero_platform::SystemClock;

use crate::support::{WakeCounter, advance, poll_once, ts};

fn std_secs(seconds: u64) -> StdDuration {
    StdDuration::from_secs(seconds)
}

#[test]
fn case_07_now_is_the_wall_clock_of_the_system() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("written");
    let clock = SystemClock::new();

    let before = clock.now();
    fs::write(&path, b"x").unwrap();
    let changed = fs::metadata(&path).unwrap().modified().unwrap();
    let after = clock.now();

    let m = i64::try_from(changed.duration_since(UNIX_EPOCH).unwrap().as_millis()).unwrap();
    assert!(
        before.as_unix_millis() - 2000 <= m,
        "the clock said {before} before a file was written at {m} ms"
    );
    assert!(
        m <= after.as_unix_millis() + 2000,
        "the clock said {after} after a file was written at {m} ms"
    );
}

// A plain test: no runtime, so a poll that touched a timer would panic.
#[test]
fn case_08_a_sleep_that_is_due_completes_at_its_first_poll_without_a_runtime() {
    let clock = SystemClock::new();
    let waker = WakeCounter::new();

    let mut at_the_epoch = clock.sleep_until(Timestamp::UNIX_EPOCH);
    assert_eq!(poll_once(at_the_epoch.as_mut(), &waker), Poll::Ready(()));

    let mut in_the_past = clock.sleep_until(ts("2026-12-01T00:00:00Z"));
    assert_eq!(poll_once(in_the_past.as_mut(), &waker), Poll::Ready(()));

    let mut no_time = clock.sleep(Duration::ZERO);
    assert_eq!(poll_once(no_time.as_mut(), &waker), Poll::Ready(()));

    assert_eq!(waker.count(), 0);
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn case_09_a_pending_sleep_is_woken_once_in_every_longest_timer_wait() {
    let clock = SystemClock::new();
    let waker = WakeCounter::new();
    let almost = SystemClock::MAX_TIMER_WAIT - std_secs(1);
    let mut sleep = clock.sleep_until(Timestamp::MAX);

    assert_eq!(poll_once(sleep.as_mut(), &waker), Poll::Pending);
    assert_eq!(waker.count(), 0);

    advance(almost).await;
    assert_eq!(waker.count(), 0);
    advance(std_secs(2)).await;
    assert_eq!(waker.count(), 1);

    assert_eq!(poll_once(sleep.as_mut(), &waker), Poll::Pending);

    advance(almost).await;
    assert_eq!(waker.count(), 1);
    advance(std_secs(2)).await;
    assert_eq!(waker.count(), 2);

    assert_eq!(poll_once(sleep.as_mut(), &waker), Poll::Pending);
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn case_10_a_pending_timer_is_kept_and_the_waker_of_the_latest_poll_is_woken() {
    let clock = SystemClock::new();
    let a = WakeCounter::new();
    let b = WakeCounter::new();
    let mut sleep = clock.sleep_until(Timestamp::MAX);

    assert_eq!(poll_once(sleep.as_mut(), &a), Poll::Pending);
    advance(std_secs(20)).await;
    assert_eq!(poll_once(sleep.as_mut(), &b), Poll::Pending);

    // 29 seconds after the first poll: its timer is kept and was not set again.
    advance(std_secs(9)).await;
    assert_eq!(a.count(), 0);
    assert_eq!(b.count(), 0);

    advance(std_secs(2)).await;
    assert_eq!(a.count(), 0);
    assert_eq!(b.count(), 1);
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn case_11_the_timer_is_set_for_the_time_that_is_left() {
    let clock = SystemClock::new();
    let waker = WakeCounter::new();
    let mut sleep = clock.sleep(Duration::from_secs(10));

    assert_eq!(poll_once(sleep.as_mut(), &waker), Poll::Pending);
    assert_eq!(waker.count(), 0);

    // Not 30 seconds: the timer was set for the 10 seconds that were left.
    advance(std_secs(11)).await;
    assert!(waker.count() >= 1);
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn case_12_the_largest_duration_and_the_latest_deadline_do_not_panic() {
    let clock = SystemClock::new();
    let waker = WakeCounter::new();

    let mut longest = clock.sleep(Duration::from_secs(u64::MAX));
    assert_eq!(poll_once(longest.as_mut(), &waker), Poll::Pending);

    let mut latest = clock.sleep_until(Timestamp::MAX);
    assert_eq!(poll_once(latest.as_mut(), &waker), Poll::Pending);
}
