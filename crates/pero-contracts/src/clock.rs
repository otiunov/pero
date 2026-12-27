//! The clock: the one source of time and of waiting, and the clock that tests use.
//!
//! The system clock lives in the platform module. This file needs only `std`.

use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::{Context, Poll, Waker};

use crate::time::{Duration, Timestamp};

/// The future that a clock returns for a wait.
pub type Sleep = Pin<Box<dyn Future<Output = ()> + Send + 'static>>;

/// The one source of time and of waiting.
pub trait Clock: Send + Sync + 'static {
    /// The current time.
    fn now(&self) -> Timestamp;

    /// Completes once `now()` has reached `deadline`.
    fn sleep_until(&self, deadline: Timestamp) -> Sleep;

    /// Completes once `duration` has passed, counted from the call.
    fn sleep(&self, duration: Duration) -> Sleep {
        self.sleep_until(self.now().saturating_add(duration))
    }
}

/// How code holds the clock.
pub type SharedClock = Arc<dyn Clock>;

impl<C: Clock + ?Sized> Clock for Arc<C> {
    fn now(&self) -> Timestamp {
        (**self).now()
    }

    fn sleep_until(&self, deadline: Timestamp) -> Sleep {
        (**self).sleep_until(deadline)
    }

    fn sleep(&self, duration: Duration) -> Sleep {
        (**self).sleep(duration)
    }
}

/// The clock for tests: time moves only when the test moves it.
///
/// Clones share one time and one set of sleeps.
#[derive(Debug, Clone)]
pub struct ManualClock {
    state: Arc<Mutex<ManualState>>,
}

/// What the clones of one manual clock and its sleeps share.
#[derive(Debug)]
struct ManualState {
    now: Timestamp,
    next_id: u64,
    /// The alive sleeps, by id.
    sleeps: BTreeMap<u64, AliveSleep>,
    /// The wakers of `wait_for_pending` calls that are still waiting.
    watchers: Vec<Waker>,
}

/// A sleep that was created and has neither completed nor been dropped.
#[derive(Debug)]
struct AliveSleep {
    deadline: Timestamp,
    /// The waker of the last poll.
    waker: Option<Waker>,
}

impl ManualState {
    fn pending(&self) -> impl Iterator<Item = &AliveSleep> {
        self.sleeps
            .values()
            .filter(|sleep| sleep.deadline > self.now)
    }
}

/// Locks the state. A panic in another holder cannot leave it half-changed in a way that
/// matters here, so a poisoned lock is used as it is.
fn lock(state: &Mutex<ManualState>) -> MutexGuard<'_, ManualState> {
    state.lock().unwrap_or_else(PoisonError::into_inner)
}

impl ManualClock {
    /// A clock that shows `start` until it is moved.
    pub fn new(start: Timestamp) -> ManualClock {
        ManualClock {
            state: Arc::new(Mutex::new(ManualState {
                now: start,
                next_id: 0,
                sleeps: BTreeMap::new(),
                watchers: Vec::new(),
            })),
        }
    }

    /// Sets the time, forwards or backwards, and wakes the sleeps whose deadline it reaches.
    pub fn set(&self, now: Timestamp) {
        let wakers: Vec<Waker> = {
            let mut state = lock(&self.state);
            state.now = now;
            // Going back can make a sleep pending again, so the watchers look again too.
            let mut wakers = std::mem::take(&mut state.watchers);
            wakers.extend(
                state
                    .sleeps
                    .values()
                    .filter(|sleep| sleep.deadline <= now)
                    .filter_map(|sleep| sleep.waker.clone()),
            );
            wakers
        };
        // Outside the lock: a waker may call back into the clock.
        for waker in wakers {
            waker.wake();
        }
    }

    /// Moves the time forward by `by`, at most to [`Timestamp::MAX`].
    pub fn advance(&self, by: Duration) {
        let now = lock(&self.state).now;
        self.set(now.saturating_add(by));
    }

    /// The number of alive sleeps whose deadline is later than the current time.
    pub fn pending_sleeps(&self) -> usize {
        lock(&self.state).pending().count()
    }

    /// The earliest deadline of the pending sleeps.
    pub fn next_deadline(&self) -> Option<Timestamp> {
        lock(&self.state)
            .pending()
            .map(|sleep| sleep.deadline)
            .min()
    }

    /// Completes once at least `count` sleeps are pending.
    pub async fn wait_for_pending(&self, count: usize) {
        std::future::poll_fn(|context| {
            let mut state = lock(&self.state);
            if state.pending().count() >= count {
                Poll::Ready(())
            } else {
                state.watchers.push(context.waker().clone());
                Poll::Pending
            }
        })
        .await;
    }
}

impl Clock for ManualClock {
    fn now(&self) -> Timestamp {
        lock(&self.state).now
    }

    fn sleep_until(&self, deadline: Timestamp) -> Sleep {
        let (id, watchers) = {
            let mut state = lock(&self.state);
            if deadline <= state.now {
                // Reached already: the sleep never counts, also when the time goes back.
                (None, Vec::new())
            } else {
                let id = state.next_id;
                state.next_id = state.next_id.wrapping_add(1);
                state.sleeps.insert(
                    id,
                    AliveSleep {
                        deadline,
                        waker: None,
                    },
                );
                (Some(id), std::mem::take(&mut state.watchers))
            }
        };
        for watcher in watchers {
            watcher.wake();
        }
        Box::pin(ManualSleep {
            state: Arc::clone(&self.state),
            id,
        })
    }
}

/// A sleep of a manual clock. It is alive while `id` is set.
struct ManualSleep {
    state: Arc<Mutex<ManualState>>,
    id: Option<u64>,
}

impl Future for ManualSleep {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<()> {
        let Some(id) = self.id else {
            return Poll::Ready(());
        };
        let mut state = lock(&self.state);
        let now = state.now;
        match state.sleeps.get_mut(&id) {
            Some(sleep) if sleep.deadline > now => {
                sleep.waker = Some(context.waker().clone());
                Poll::Pending
            }
            _ => {
                state.sleeps.remove(&id);
                drop(state);
                self.id = None;
                Poll::Ready(())
            }
        }
    }
}

impl Drop for ManualSleep {
    fn drop(&mut self) {
        if let Some(id) = self.id {
            lock(&self.state).sleeps.remove(&id);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::pin::pin;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::task::Wake;

    use super::*;

    struct Counter(AtomicUsize);

    impl Wake for Counter {
        fn wake(self: Arc<Self>) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    fn counter() -> Arc<Counter> {
        Arc::new(Counter(AtomicUsize::new(0)))
    }

    fn poll<F: Future + ?Sized>(future: Pin<&mut F>, counter: &Arc<Counter>) -> Poll<F::Output> {
        let waker = Waker::from(Arc::clone(counter));
        future.poll(&mut Context::from_waker(&waker))
    }

    fn woken(counter: &Counter) -> usize {
        counter.0.load(Ordering::SeqCst)
    }

    fn t0() -> Timestamp {
        "2026-12-25T03:00:00Z".parse().unwrap()
    }

    fn after(seconds: u64) -> Timestamp {
        t0().checked_add(Duration::from_secs(seconds)).unwrap()
    }

    #[test]
    fn time_moves_only_when_it_is_moved() {
        let clock = ManualClock::new(t0());
        assert_eq!(clock.now(), t0());
        clock.advance(Duration::from_secs(90));
        assert_eq!(clock.now(), after(90));
        clock.set(t0());
        assert_eq!(clock.now(), t0());
        clock.advance(Duration::from_secs(u64::MAX));
        assert_eq!(clock.now(), Timestamp::MAX);
    }

    #[test]
    fn a_sleep_is_woken_when_the_time_reaches_its_deadline() {
        let clock = ManualClock::new(t0());
        let wakes = counter();
        let mut sleep = clock.sleep_until(after(10));
        assert_eq!(poll(sleep.as_mut(), &wakes), Poll::Pending);

        clock.advance(Duration::from_secs(9));
        assert_eq!(woken(&wakes), 0);
        assert_eq!(poll(sleep.as_mut(), &wakes), Poll::Pending);

        clock.advance(Duration::from_secs(1));
        assert_eq!(woken(&wakes), 1);
        assert_eq!(poll(sleep.as_mut(), &wakes), Poll::Ready(()));
        assert_eq!(poll(sleep.as_mut(), &wakes), Poll::Ready(()));
    }

    // Test case 70.
    #[test]
    fn every_sleep_that_is_due_is_woken() {
        let clock = ManualClock::new(t0());
        let wakes = [counter(), counter(), counter()];
        let mut sleeps = [
            clock.sleep_until(after(10)),
            clock.sleep_until(after(10)),
            clock.sleep_until(after(10)),
        ];
        for (sleep, wakes) in sleeps.iter_mut().zip(&wakes) {
            assert_eq!(poll(sleep.as_mut(), wakes), Poll::Pending);
        }

        clock.advance(Duration::from_secs(10));
        for wakes in &wakes {
            assert_eq!(woken(wakes), 1);
        }
    }

    // Test case 71.
    #[test]
    fn the_waker_of_the_last_poll_is_woken() {
        let clock = ManualClock::new(t0());
        let first = counter();
        let second = counter();
        let mut sleep = clock.sleep_until(after(10));
        assert_eq!(poll(sleep.as_mut(), &first), Poll::Pending);
        assert_eq!(poll(sleep.as_mut(), &second), Poll::Pending);

        clock.advance(Duration::from_secs(10));
        assert_eq!(woken(&second), 1);
        assert_eq!(woken(&first), 0);
    }

    // Test case 72.
    #[test]
    fn a_sleep_is_not_woken_before_its_deadline() {
        let clock = ManualClock::new(t0());
        let wakes = counter();
        let mut sleep = clock.sleep_until(after(10));
        assert_eq!(poll(sleep.as_mut(), &wakes), Poll::Pending);

        clock.advance(Duration::from_secs(9));
        assert_eq!(woken(&wakes), 0);

        let just_before = Timestamp::from_unix_millis(after(10).as_unix_millis() - 1).unwrap();
        clock.set(just_before);
        assert_eq!(woken(&wakes), 0);
        assert_eq!(clock.pending_sleeps(), 1);
        assert_eq!(poll(sleep.as_mut(), &wakes), Poll::Pending);

        clock.set(after(10));
        assert_eq!(woken(&wakes), 1);
    }

    #[test]
    fn a_set_through_another_clone_wakes_the_sleep() {
        let clock = ManualClock::new(t0());
        let other = clock.clone();
        let wakes = counter();
        let mut sleep = clock.sleep(Duration::from_secs(10));
        assert_eq!(poll(sleep.as_mut(), &wakes), Poll::Pending);
        assert_eq!(other.pending_sleeps(), 1);

        other.set(after(10));
        assert_eq!(woken(&wakes), 1);
        assert_eq!(poll(sleep.as_mut(), &wakes), Poll::Ready(()));
    }

    #[test]
    fn a_reached_deadline_never_counts() {
        let clock = ManualClock::new(after(10));
        let wakes = counter();
        let mut sleep = clock.sleep_until(after(10));
        let mut earlier = clock.sleep_until(after(5));
        assert_eq!(clock.pending_sleeps(), 0);

        clock.set(t0());
        assert_eq!(clock.pending_sleeps(), 0);
        assert_eq!(clock.next_deadline(), None);
        assert_eq!(poll(sleep.as_mut(), &wakes), Poll::Ready(()));
        assert_eq!(poll(earlier.as_mut(), &wakes), Poll::Ready(()));
    }

    #[test]
    fn pending_sleeps_follow_the_time_and_the_drop() {
        let clock = ManualClock::new(t0());
        let wakes = counter();
        let mut first = clock.sleep_until(after(10));
        let second = clock.sleep_until(after(5));
        assert_eq!(clock.pending_sleeps(), 2);
        assert_eq!(clock.next_deadline(), Some(after(5)));

        clock.advance(Duration::from_secs(5));
        assert_eq!(clock.pending_sleeps(), 1);
        assert_eq!(clock.next_deadline(), Some(after(10)));

        // The second sleep was not polled, so it is alive and pending again.
        clock.set(t0());
        assert_eq!(clock.pending_sleeps(), 2);
        drop(second);
        assert_eq!(clock.pending_sleeps(), 1);

        clock.set(after(10));
        assert_eq!(poll(first.as_mut(), &wakes), Poll::Ready(()));
        clock.set(t0());
        assert_eq!(clock.pending_sleeps(), 0);
    }

    #[test]
    fn sleep_fixes_the_deadline_at_the_call() {
        let clock = ManualClock::new(t0());
        let _sleep = clock.sleep(Duration::from_secs(10));
        clock.advance(Duration::from_secs(5));
        assert_eq!(clock.next_deadline(), Some(after(10)));
    }

    #[test]
    fn wait_for_pending_is_woken_by_a_new_sleep() {
        let clock = ManualClock::new(t0());
        let wakes = counter();
        let mut none = pin!(clock.wait_for_pending(0));
        assert_eq!(poll(none.as_mut(), &wakes), Poll::Ready(()));

        let mut two = pin!(clock.wait_for_pending(2));
        assert_eq!(poll(two.as_mut(), &wakes), Poll::Pending);
        let _first = clock.sleep(Duration::from_secs(1));
        assert_eq!(woken(&wakes), 1);
        assert_eq!(poll(two.as_mut(), &wakes), Poll::Pending);
        let _second = clock.sleep(Duration::from_secs(2));
        assert_eq!(woken(&wakes), 2);
        assert_eq!(poll(two.as_mut(), &wakes), Poll::Ready(()));
    }

    #[test]
    fn an_arc_of_a_clock_is_a_clock() {
        fn now_of<C: Clock>(clock: C) -> Timestamp {
            clock.now()
        }
        fn send_and_sync<T: Send + Sync>(_: &T) {}

        let clock = ManualClock::new(t0());
        let shared: SharedClock = Arc::new(clock.clone());
        send_and_sync(&clock);
        send_and_sync(&shared);
        clock.advance(Duration::from_secs(1));
        let _sleep = shared.sleep(Duration::from_secs(10));
        assert_eq!(clock.next_deadline(), Some(after(11)));
        assert_eq!(now_of(Arc::clone(&shared)), after(1));
        assert_eq!(now_of(Arc::new(clock)), after(1));
    }
}
