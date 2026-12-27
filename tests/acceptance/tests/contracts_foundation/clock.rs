//! Cases 59 to 69: the clock interface and the manual clock (specification, C1 to C3
//! and M1 to M8).
//!
//! “Poll” is one call of `poll` with a waker that counts its wake-ups.

use std::pin::pin;
use std::sync::Arc;
use std::task::Poll;

use pero_contracts::{Clock, ManualClock, SharedClock, Sleep, Timestamp};

use crate::support::{WakeCounter, after, before, poll_once, secs, t0, ts};

#[test]
fn case_59_time_moves_only_when_the_test_moves_it() {
    let clock = ManualClock::new(t0());
    assert_eq!(clock.now(), t0());
    assert_eq!(clock.now(), t0());

    clock.set(ts("2026-12-25T04:00:00Z"));
    assert_eq!(clock.now(), ts("2026-12-25T04:00:00Z"));

    // Time may go back.
    clock.set(t0());
    assert_eq!(clock.now(), t0());

    clock.advance(secs(90));
    assert_eq!(clock.now(), ts("2026-12-25T03:01:30Z"));

    clock.advance(secs(u64::MAX));
    assert_eq!(clock.now(), Timestamp::MAX);
}

#[test]
fn case_60_clones_share_one_time_and_one_set_of_sleeps() {
    let clock = ManualClock::new(t0());
    let a = clock.clone();
    let b = clock.clone();

    a.advance(secs(5));
    assert_eq!(b.now(), after(t0(), 5));
    assert_eq!(clock.now(), after(t0(), 5));

    let _sleep = a.sleep_until(after(t0(), 10));
    assert_eq!(b.pending_sleeps(), 1);
    assert_eq!(clock.pending_sleeps(), 1);
}

#[test]
fn case_61_a_sleep_is_woken_and_completes_when_the_time_reaches_its_deadline() {
    let clock = ManualClock::new(t0());
    let waker = WakeCounter::new();
    let mut sleep = clock.sleep_until(after(t0(), 600));

    assert_eq!(poll_once(sleep.as_mut(), &waker), Poll::Pending);

    clock.advance(secs(599));
    assert_eq!(waker.count(), 0);
    assert_eq!(poll_once(sleep.as_mut(), &waker), Poll::Pending);

    clock.advance(secs(1));
    assert!(waker.count() >= 1);
    assert_eq!(poll_once(sleep.as_mut(), &waker), Poll::Ready(()));
}

#[test]
fn case_62_a_sleep_with_a_deadline_that_is_not_later_than_now_completes_at_once() {
    let clock = ManualClock::new(t0());
    let waker = WakeCounter::new();
    let mut at_now = clock.sleep_until(t0());
    let mut in_the_past = clock.sleep_until(before(t0(), 1));

    assert_eq!(clock.pending_sleeps(), 0);

    assert_eq!(poll_once(at_now.as_mut(), &waker), Poll::Ready(()));
    assert_eq!(poll_once(in_the_past.as_mut(), &waker), Poll::Ready(()));
}

#[test]
fn case_63_sleep_fixes_its_deadline_when_it_is_called() {
    let clock = ManualClock::new(t0());
    let _sleep = clock.sleep(secs(10));

    clock.advance(secs(5));

    assert_eq!(clock.next_deadline(), Some(after(t0(), 10)));
}

#[test]
fn case_64_pending_sleeps_count_from_creation_until_the_deadline_or_the_drop() {
    let clock = ManualClock::new(t0());
    let s1 = clock.sleep_until(after(t0(), 10));
    let _s2 = clock.sleep_until(after(t0(), 5));

    assert_eq!(clock.pending_sleeps(), 2);
    assert_eq!(clock.next_deadline(), Some(after(t0(), 5)));

    clock.advance(secs(5));
    assert_eq!(clock.pending_sleeps(), 1);
    assert_eq!(clock.next_deadline(), Some(after(t0(), 10)));

    drop(s1);
    assert_eq!(clock.pending_sleeps(), 0);
    assert_eq!(clock.next_deadline(), None);
}

#[test]
fn case_65_a_completed_sleep_does_not_count_again_when_the_time_goes_back() {
    let clock = ManualClock::new(t0());
    let waker = WakeCounter::new();
    let mut sleep = clock.sleep_until(after(t0(), 10));
    assert_eq!(poll_once(sleep.as_mut(), &waker), Poll::Pending);

    clock.advance(secs(10));
    assert_eq!(poll_once(sleep.as_mut(), &waker), Poll::Ready(()));
    assert_eq!(clock.pending_sleeps(), 0);

    // The completed sleep is still held here, but it is no longer alive.
    clock.set(t0());
    assert_eq!(clock.pending_sleeps(), 0);
    assert_eq!(clock.next_deadline(), None);
}

#[test]
fn case_66_a_sleep_that_did_not_complete_is_pending_again_when_the_time_goes_back() {
    let clock = ManualClock::new(t0());
    let waker = WakeCounter::new();
    let mut sleep = clock.sleep_until(after(t0(), 10));
    assert_eq!(poll_once(sleep.as_mut(), &waker), Poll::Pending);

    clock.advance(secs(10));
    assert_eq!(clock.pending_sleeps(), 0);

    // No poll in between: the sleep is still alive.
    clock.set(t0());
    assert_eq!(clock.pending_sleeps(), 1);
    assert_eq!(poll_once(sleep.as_mut(), &waker), Poll::Pending);

    clock.set(Timestamp::MAX);
    assert_eq!(poll_once(sleep.as_mut(), &waker), Poll::Ready(()));
}

#[test]
fn case_67_wait_for_pending_completes_once_enough_sleeps_are_pending() {
    let clock = ManualClock::new(t0());
    let waker = WakeCounter::new();

    let mut none_needed = pin!(clock.wait_for_pending(0));
    assert_eq!(poll_once(none_needed.as_mut(), &waker), Poll::Ready(()));

    let mut waiting = pin!(clock.wait_for_pending(1));
    assert_eq!(poll_once(waiting.as_mut(), &waker), Poll::Pending);
    assert_eq!(waker.count(), 0);

    let _sleep = clock.sleep(secs(1));
    assert!(waker.count() >= 1);
    assert_eq!(poll_once(waiting.as_mut(), &waker), Poll::Ready(()));

    let mut already_there = pin!(clock.wait_for_pending(1));
    assert_eq!(poll_once(already_there.as_mut(), &waker), Poll::Ready(()));
}

#[test]
fn case_68_an_arc_of_a_clock_is_a_clock() {
    fn takes<C: Clock>(clock: C) -> Timestamp {
        clock.now()
    }

    let clock = ManualClock::new(t0());
    let shared: SharedClock = Arc::new(clock.clone());
    assert_eq!(shared.now(), t0());

    clock.advance(secs(1));
    assert_eq!(shared.now(), after(t0(), 1));

    let _sleep = shared.sleep(secs(10));
    assert_eq!(clock.next_deadline(), Some(after(t0(), 11)));

    assert_eq!(takes(Arc::new(clock.clone())), after(t0(), 1));
    assert_eq!(takes(shared), after(t0(), 1));
}

#[test]
fn case_69_the_manual_clock_is_send_and_sync_and_its_sleeps_are_send() {
    fn send<T: Send>(_: &T) {}
    fn sync<T: Sync>(_: &T) {}

    let clock = ManualClock::new(t0());
    send(&clock);
    sync(&clock);

    let until: Sleep = clock.sleep_until(after(t0(), 1));
    send(&until);
    let relative: Sleep = clock.sleep(secs(1));
    send(&relative);

    let clone = clock.clone();
    assert_eq!(clone.now(), t0());
}
