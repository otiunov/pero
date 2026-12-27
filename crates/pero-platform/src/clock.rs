//! The two clocks of a real process: the clock of the operating system, and the test clock
//! that reads its time from a file.
//!
//! This file is the one place of the crate that reads the system time and uses the Tokio
//! timer, in the three functions that say so.

use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::{Arc, Mutex, PoisonError};
use std::task::{Context, Poll};
use std::time::SystemTime;

use pero_contracts::{Clock, SharedClock, Sleep, Timestamp, TimestampError};

/// The name of the environment variable that names the test clock file.
pub const TEST_CLOCK_ENV: &str = "PERO_TEST_CLOCK";

/// The clock of the operating system.
///
/// The time is the UTC wall clock of the system, in whole milliseconds. A sleep completes at
/// the first poll at which that time has reached the deadline; while it waits, it reads the
/// time again at least every [`SystemClock::MAX_TIMER_WAIT`], so it notices a step of the
/// system clock and a machine that was suspended.
///
/// Precondition: a sleep that has to wait must be polled on a Tokio runtime with the timer
/// enabled; elsewhere Tokio panics. A sleep that is due completes anywhere.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl SystemClock {
    /// The longest time a sleep waits before it reads the system time again.
    pub const MAX_TIMER_WAIT: std::time::Duration = std::time::Duration::from_secs(30);

    /// The clock of the operating system.
    pub const fn new() -> SystemClock {
        SystemClock
    }
}

impl Clock for SystemClock {
    fn now(&self) -> Timestamp {
        system_now()
    }

    fn sleep_until(&self, deadline: Timestamp) -> Sleep {
        Box::pin(WaitUntil::new(
            deadline,
            system_now,
            TimerWait::TimeLeft {
                longest: SystemClock::MAX_TIMER_WAIT,
            },
        ))
    }
}

/// The time of the operating system.
#[allow(
    clippy::disallowed_methods,
    reason = "this is the system clock: the one place of the workspace that reads the time of the operating system, which every other piece of code takes from the clock"
)]
fn system_now() -> Timestamp {
    timestamp_of(SystemTime::now())
}

/// A system time as a timestamp: whole milliseconds since 1970, with what is below a
/// millisecond cut off. A time before 1970 gives the earliest timestamp, and one after the
/// latest timestamp gives the latest.
fn timestamp_of(time: SystemTime) -> Timestamp {
    let Ok(since_epoch) = time.duration_since(SystemTime::UNIX_EPOCH) else {
        return Timestamp::UNIX_EPOCH;
    };
    i64::try_from(since_epoch.as_millis())
        .ok()
        .and_then(|millis| Timestamp::from_unix_millis(millis).ok())
        .unwrap_or(Timestamp::MAX)
}

/// The test clock: the time is what the file says.
///
/// The file holds one timestamp, with ASCII whitespace allowed around it. It is read at every
/// call of `now` and at every poll of a sleep. When it cannot be read at that moment, or does
/// not hold a timestamp, the time is the one of the last read that succeeded, by this clock or
/// by a clone of it. Real time alone never completes a sleep: a pending sleep only looks at
/// the file again every [`FileClock::POLL_INTERVAL`].
///
/// Precondition: a sleep that has to wait must be polled on a Tokio runtime with the timer
/// enabled; elsewhere Tokio panics. A sleep that is due completes anywhere.
#[derive(Debug, Clone)]
pub struct FileClock {
    path: Arc<PathBuf>,
    /// The time of the last read that succeeded, shared by the clones.
    last: Arc<Mutex<Timestamp>>,
}

impl FileClock {
    /// How long a pending sleep waits, in real time, before it reads the file again.
    pub const POLL_INTERVAL: std::time::Duration = std::time::Duration::from_millis(10);

    /// Reads the file once and fails if it does not hold a timestamp.
    pub fn open(path: impl Into<PathBuf>) -> Result<FileClock, ClockError> {
        let path = path.into();
        let first = read_clock_file(&path)?;
        Ok(FileClock {
            path: Arc::new(path),
            last: Arc::new(Mutex::new(first)),
        })
    }
}

impl Clock for FileClock {
    fn now(&self) -> Timestamp {
        let read = read_clock_file(&self.path);
        // The lock guards one plain value, so a poisoned lock is used as it is.
        let mut last = self.last.lock().unwrap_or_else(PoisonError::into_inner);
        if let Ok(time) = read {
            *last = time;
        }
        *last
    }

    fn sleep_until(&self, deadline: Timestamp) -> Sleep {
        let clock = self.clone();
        Box::pin(WaitUntil::new(
            deadline,
            move || clock.now(),
            TimerWait::Fixed(FileClock::POLL_INTERVAL),
        ))
    }
}

/// The timestamp that the test clock file holds.
fn read_clock_file(path: &Path) -> Result<Timestamp, ClockError> {
    let content = std::fs::read_to_string(path).map_err(|source| ClockError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    content
        .trim_matches(|character: char| character.is_ascii_whitespace())
        .parse::<Timestamp>()
        .map_err(|source| ClockError::Malformed {
            path: path.to_path_buf(),
            source,
        })
}

/// The clock of this process: the test clock when `PERO_TEST_CLOCK` is set, else the system clock.
///
/// The environment is read at every call. When the variable is set, to any value, the result
/// is what [`FileClock::open`] gives for that value, the clock or its error: there is no
/// fallback to the system clock, so a test that names a wrong file fails at once.
pub fn clock_from_env() -> Result<SharedClock, ClockError> {
    match std::env::var_os(TEST_CLOCK_ENV) {
        Some(path) => Ok(Arc::new(FileClock::open(PathBuf::from(path))?)),
        None => Ok(Arc::new(SystemClock::new())),
    }
}

/// Why the test clock could not be opened.
#[derive(Debug, thiserror::Error)]
pub enum ClockError {
    /// The file could not be read.
    #[error("cannot read the test clock file {}", path.display())]
    Read {
        /// The path that was given.
        path: PathBuf,
        /// The answer of the system.
        #[source]
        source: std::io::Error,
    },
    /// The file does not hold a timestamp.
    #[error("the test clock file {} does not hold a timestamp", path.display())]
    Malformed {
        /// The path that was given.
        path: PathBuf,
        /// The error of the timestamp parser, for the content without the whitespace around it.
        #[source]
        source: TimestampError,
    },
}

/// For how long a pending sleep sets its timer.
#[derive(Debug, Clone, Copy)]
enum TimerWait {
    /// For the time that is left until the deadline, but for no more than `longest`.
    TimeLeft { longest: std::time::Duration },
    /// Always for this long.
    Fixed(std::time::Duration),
}

/// The waiting loop of both clocks: a sleep that completes at the first poll at which the
/// time source has reached the deadline.
///
/// It holds its deadline, its time source and its timer, and nothing else: it starts no task
/// and no thread, so dropping it leaves nothing behind.
struct WaitUntil<N> {
    deadline: Timestamp,
    /// The time source, asked at every poll.
    now: N,
    wait: TimerWait,
    /// The timer that wakes the sleep to look at the time again; set only while it waits.
    timer: Option<Pin<Box<tokio::time::Sleep>>>,
}

impl<N> WaitUntil<N>
where
    N: Fn() -> Timestamp + Send + Unpin + 'static,
{
    fn new(deadline: Timestamp, now: N, wait: TimerWait) -> WaitUntil<N> {
        WaitUntil {
            deadline,
            now,
            wait,
            timer: None,
        }
    }
}

/// A new Tokio timer.
#[allow(
    clippy::disallowed_methods,
    reason = "this is the timer behind the sleeps of the two clocks: every other piece of code waits with the clock"
)]
fn new_timer(wait: std::time::Duration) -> Pin<Box<tokio::time::Sleep>> {
    Box::pin(tokio::time::sleep(wait))
}

impl<N> Future for WaitUntil<N>
where
    N: Fn() -> Timestamp + Send + Unpin + 'static,
{
    type Output = ();

    fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<()> {
        let this = self.get_mut();

        // The time is read first, at every poll, and no timer is touched when the sleep is
        // due: such a poll needs no runtime.
        let now = (this.now)();
        if now >= this.deadline {
            this.timer = None;
            return Poll::Ready(());
        }

        // A timer that is still pending is kept as it is; polling it hands it the waker of
        // this poll, so the waker of the latest poll is the one that is woken.
        if let Some(timer) = this.timer.as_mut()
            && timer.as_mut().poll(context).is_pending()
        {
            return Poll::Pending;
        }

        // No timer is pending: set one.
        let wait = match this.wait {
            TimerWait::TimeLeft { longest } => {
                // The deadline is later than `now`, so the difference is positive.
                let left = u64::try_from(this.deadline.millis_since(now)).unwrap_or(0);
                std::time::Duration::from_millis(left).min(longest)
            }
            TimerWait::Fixed(wait) => wait,
        };
        let mut timer = new_timer(wait);
        if timer.as_mut().poll(context).is_ready() {
            // The timer fired at once: ask to be polled again and look at the time then.
            this.timer = None;
            context.waker().wake_by_ref();
        } else {
            this.timer = Some(timer);
        }
        Poll::Pending
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::task::{Wake, Waker};
    use std::time::Duration as StdDuration;

    use pero_contracts::{Duration, ManualClock};

    use super::*;

    fn ts(text: &str) -> Timestamp {
        text.parse().unwrap()
    }

    fn t0() -> Timestamp {
        ts("2026-12-25T03:00:00Z")
    }

    /// A waker that counts its wake-ups.
    #[derive(Default)]
    struct Count(AtomicUsize);

    impl Wake for Count {
        fn wake(self: Arc<Self>) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    impl Count {
        fn woken(&self) -> usize {
            self.0.load(Ordering::SeqCst)
        }
    }

    /// The waiting loop with a time source that the test sets, and the longest wait of the
    /// system clock.
    fn waiting_loop(source: &ManualClock, deadline: Timestamp) -> Sleep {
        let source = source.clone();
        Box::pin(WaitUntil::new(
            deadline,
            move || source.now(),
            TimerWait::TimeLeft {
                longest: StdDuration::from_secs(30),
            },
        ))
    }

    fn poll(sleep: &mut Sleep, count: &Arc<Count>) -> Poll<()> {
        let waker = Waker::from(Arc::clone(count));
        sleep.as_mut().poll(&mut Context::from_waker(&waker))
    }

    async fn advance(seconds: u64) {
        tokio::time::advance(StdDuration::from_secs(seconds)).await;
    }

    // Test case 13.
    #[tokio::test(flavor = "local", start_paused = true)]
    async fn case_13_the_time_is_read_at_every_poll_and_a_jump_is_noticed_within_the_longest_wait()
    {
        let deadline = t0().saturating_add(Duration::from_secs(100));

        // (a) A poll after the time has reached the deadline completes without any timer.
        let source = ManualClock::new(t0());
        let count = Arc::new(Count::default());
        let mut sleep = waiting_loop(&source, deadline);
        assert_eq!(poll(&mut sleep, &count), Poll::Pending);
        source.set(deadline);
        assert_eq!(poll(&mut sleep, &count), Poll::Ready(()));

        // (b) Without a poll the sleep is woken when its timer of 30 seconds fires.
        let source = ManualClock::new(t0());
        let count = Arc::new(Count::default());
        let mut sleep = waiting_loop(&source, deadline);
        assert_eq!(poll(&mut sleep, &count), Poll::Pending);
        source.set(deadline);
        advance(29).await;
        assert_eq!(count.woken(), 0);
        advance(2).await;
        assert_eq!(count.woken(), 1);
        assert_eq!(poll(&mut sleep, &count), Poll::Ready(()));
    }

    // Test case 14.
    #[tokio::test(flavor = "local", start_paused = true)]
    async fn case_14_a_clock_that_is_set_back_keeps_the_sleep_waiting() {
        let deadline = t0().saturating_add(Duration::from_secs(10));
        let source = ManualClock::new(t0());
        let count = Arc::new(Count::default());
        let mut sleep = waiting_loop(&source, deadline);

        assert_eq!(poll(&mut sleep, &count), Poll::Pending);
        source.set(t0().saturating_sub(Duration::from_secs(3600)));
        advance(11).await;
        assert_eq!(poll(&mut sleep, &count), Poll::Pending);
        advance(31).await;
        assert_eq!(poll(&mut sleep, &count), Poll::Pending);
        source.set(deadline);
        advance(31).await;
        assert_eq!(poll(&mut sleep, &count), Poll::Ready(()));
    }

    // Test case 15.
    #[tokio::test(flavor = "local", start_paused = true)]
    async fn case_15_the_timer_is_set_for_the_time_that_is_left() {
        let deadline = t0().saturating_add(Duration::from_secs(10));
        let source = ManualClock::new(t0());
        let count = Arc::new(Count::default());
        let mut sleep = waiting_loop(&source, deadline);

        assert_eq!(poll(&mut sleep, &count), Poll::Pending);
        advance(9).await;
        assert_eq!(count.woken(), 0);
        source.set(deadline);
        advance(2).await;
        assert_eq!(count.woken(), 1);
        assert_eq!(poll(&mut sleep, &count), Poll::Ready(()));
    }

    // Test case 16.
    #[test]
    fn case_16_a_system_time_becomes_a_timestamp_within_the_range() {
        let epoch = SystemTime::UNIX_EPOCH;
        assert_eq!(
            timestamp_of(epoch - StdDuration::from_secs(1)),
            Timestamp::UNIX_EPOCH
        );
        assert_eq!(timestamp_of(epoch), Timestamp::UNIX_EPOCH);
        assert_eq!(
            timestamp_of(epoch + StdDuration::from_micros(1_999)),
            Timestamp::from_unix_millis(1).unwrap()
        );
        let t0_millis = u64::try_from(t0().as_unix_millis()).unwrap();
        assert_eq!(
            timestamp_of(epoch + StdDuration::from_millis(t0_millis)),
            t0()
        );
        assert_eq!(
            timestamp_of(epoch + StdDuration::from_secs(400_000_000_000)),
            Timestamp::MAX
        );
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn a_fixed_wait_does_not_depend_on_the_time_that_is_left() {
        let source = ManualClock::new(t0());
        let handle = source.clone();
        let count = Arc::new(Count::default());
        let mut sleep: Sleep = Box::pin(WaitUntil::new(
            t0().saturating_add(Duration::from_secs(3600)),
            move || handle.now(),
            TimerWait::Fixed(StdDuration::from_millis(10)),
        ));

        assert_eq!(poll(&mut sleep, &count), Poll::Pending);
        tokio::time::advance(StdDuration::from_millis(9)).await;
        assert_eq!(count.woken(), 0);
        tokio::time::advance(StdDuration::from_millis(2)).await;
        assert_eq!(count.woken(), 1);
        // The timer has fired and the time has not moved: a new timer is set.
        assert_eq!(poll(&mut sleep, &count), Poll::Pending);
        tokio::time::advance(StdDuration::from_millis(11)).await;
        assert_eq!(count.woken(), 2);
    }

    #[test]
    fn the_test_clock_reads_its_file_and_keeps_the_last_time() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("clock");
        std::fs::write(&path, " \t2026-12-25T03:00:00Z\r\n").unwrap();
        let clock = FileClock::open(&path).unwrap();
        let clone = clock.clone();
        assert_eq!(clock.now(), t0());

        std::fs::write(&path, "2026-12-25T04:00:00.250Z").unwrap();
        assert_eq!(clock.now(), ts("2026-12-25T04:00:00.250Z"));
        std::fs::write(&path, "soon").unwrap();
        assert_eq!(clone.now(), ts("2026-12-25T04:00:00.250Z"));
        std::fs::remove_file(&path).unwrap();
        assert_eq!(clock.now(), ts("2026-12-25T04:00:00.250Z"));
    }

    #[test]
    fn open_fails_for_a_file_that_cannot_be_read_or_holds_no_timestamp() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("missing");
        match FileClock::open(&missing) {
            Err(ClockError::Read { path, .. }) => assert_eq!(path, missing),
            other => panic!("{other:?}"),
        }

        let bad = dir.path().join("bad");
        std::fs::write(&bad, " 2026-12-25T03:00:00Zx \n").unwrap();
        match FileClock::open(&bad) {
            Err(ClockError::Malformed { path, source }) => {
                assert_eq!(path, bad);
                assert_eq!(
                    source,
                    TimestampError::Malformed {
                        value: "2026-12-25T03:00:00Zx".to_owned()
                    }
                );
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_sleep_that_is_due_completes_at_its_first_poll_without_a_runtime() {
        let count = Arc::new(Count::default());
        let clock = SystemClock::new();
        let mut sleep = clock.sleep_until(Timestamp::UNIX_EPOCH);
        assert_eq!(poll(&mut sleep, &count), Poll::Ready(()));
        assert_eq!(count.woken(), 0);
    }
}
