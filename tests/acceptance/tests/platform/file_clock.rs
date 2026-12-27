//! Cases 18 to 27: the test clock, which reads its time from a file (specification, FC1 to
//! FC7).
//!
//! “Replace” writes the new content to another name in the same folder and renames it over the
//! file. “Poll” is one call of `poll` with a waker that counts its wake-ups.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::task::Poll;
use std::time::Duration as StdDuration;

use pero_contracts::{Clock, Duration, TimestampError};
use pero_platform::{ClockError, FileClock};
use tempfile::TempDir;

use crate::support::{WakeCounter, advance, poll_once, replace_file, t0, ts};

/// A file `clock` with this content in a new temporary folder.
fn clock_file(content: impl AsRef<[u8]>) -> (TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("clock");
    fs::write(&path, content).unwrap();
    (dir, path)
}

/// The clock of the test cases: its file holds `T0`.
fn clock_at_t0() -> (TempDir, PathBuf, FileClock) {
    let (dir, path) = clock_file("2026-12-25T03:00:00Z");
    let clock = open(&path);
    (dir, path, clock)
}

fn open(path: &Path) -> FileClock {
    match FileClock::open(path) {
        Ok(clock) => clock,
        Err(error) => panic!("cannot open the test clock: {error}"),
    }
}

/// The error of `FileClock::open` for a path that must be refused.
fn refused(path: &Path) -> ClockError {
    match FileClock::open(path) {
        Ok(clock) => panic!("{} was opened as {clock:?}", path.display()),
        Err(error) => error,
    }
}

#[test]
fn case_18_now_is_what_the_file_says_at_every_call() {
    let (_dir, path) = clock_file("2026-12-25T03:00:00Z\n");
    let clock = open(&path);
    assert_eq!(clock.now(), t0());

    replace_file(&path, "2026-12-25T04:00:00.250Z");
    assert_eq!(clock.now(), ts("2026-12-25T04:00:00.250Z"));

    // Whitespace at both ends, and a time that is earlier than the one read before.
    replace_file(&path, " \t2026-12-25T02:00:00Z\r\n");
    assert_eq!(clock.now(), ts("2026-12-25T02:00:00Z"));

    replace_file(&path, "2026-12-25T05:00:00.000Z");
    assert_eq!(clock.now(), ts("2026-12-25T05:00:00Z"));
}

#[test]
fn case_19_a_file_that_cannot_be_read_keeps_the_last_time() {
    let (_dir, path, clock) = clock_at_t0();
    assert_eq!(clock.now(), t0());

    replace_file(&path, "soon");
    assert_eq!(clock.now(), t0());

    replace_file(&path, "");
    assert_eq!(clock.now(), t0());

    fs::remove_file(&path).unwrap();
    assert_eq!(clock.now(), t0());

    fs::write(&path, "2026-12-25T05:00:00Z").unwrap();
    assert_eq!(clock.now(), ts("2026-12-25T05:00:00Z"));
}

#[test]
fn case_20_clones_read_the_same_file_and_share_the_last_time() {
    let (_dir, path, a) = clock_at_t0();
    let b = a.clone();

    replace_file(&path, "2026-12-25T04:00:00Z");
    assert_eq!(a.now(), ts("2026-12-25T04:00:00Z"));

    // `b` never read that time itself.
    fs::remove_file(&path).unwrap();
    assert_eq!(b.now(), ts("2026-12-25T04:00:00Z"));

    fs::write(&path, "2026-12-25T05:00:00Z").unwrap();
    let c = open(&path);

    replace_file(&path, "2026-12-25T06:00:00Z");
    assert_eq!(a.now(), ts("2026-12-25T06:00:00Z"));

    fs::remove_file(&path).unwrap();
    // A clock of its own keeps its own last time.
    assert_eq!(c.now(), ts("2026-12-25T05:00:00Z"));
    assert_eq!(b.now(), ts("2026-12-25T06:00:00Z"));
}

#[test]
fn case_21_open_fails_for_a_file_that_cannot_be_read_or_holds_no_timestamp() {
    let dir = tempfile::tempdir().unwrap();
    let file = |name: &str, content: &[u8]| {
        let path = dir.path().join(name);
        fs::write(&path, content).unwrap();
        path
    };

    // (a) A path that does not exist.
    let missing = dir.path().join("missing");
    let error = refused(&missing);
    assert_eq!(
        error.to_string(),
        format!("cannot read the test clock file {}", missing.display())
    );
    match error {
        ClockError::Read { path, .. } => assert_eq!(path, missing),
        other => panic!("expected ClockError::Read, got {other:?}"),
    }

    // (b) The folder itself. (c) A file that is not UTF-8.
    let not_utf8 = file("not-utf8", &[0xff, 0xfe, 0x0a]);
    for given in [dir.path().to_path_buf(), not_utf8] {
        match refused(&given) {
            ClockError::Read { path, .. } => assert_eq!(path, given),
            other => panic!("expected ClockError::Read, got {other:?}"),
        }
    }

    // (d) A space in place of the `T`.
    let spaced = file("spaced", b"2026-12-25 03:00:00");
    let error = refused(&spaced);
    assert_eq!(
        error.to_string(),
        format!(
            "the test clock file {} does not hold a timestamp",
            spaced.display()
        )
    );
    assert!(error.source().is_some());
    match error {
        ClockError::Malformed { path, .. } => assert_eq!(path, spaced),
        other => panic!("expected ClockError::Malformed, got {other:?}"),
    }

    // (e) An empty file. (f) A lower-case `z`.
    let empty = file("empty", b"");
    let lower_case = file("lower-case", b"2026-12-25T03:00:00z");
    for given in [empty, lower_case] {
        match refused(&given) {
            ClockError::Malformed { path, .. } => assert_eq!(path, given),
            other => panic!("expected ClockError::Malformed, got {other:?}"),
        }
    }

    // (g) The source is the error of the parser for the content without the whitespace
    // around it.
    let trailing = file("trailing", b" 2026-12-25T03:00:00Zx \n");
    match refused(&trailing) {
        ClockError::Malformed { path, source } => {
            assert_eq!(path, trailing);
            assert_eq!(
                source,
                TimestampError::Malformed {
                    value: "2026-12-25T03:00:00Zx".to_owned(),
                }
            );
        }
        other => panic!("expected ClockError::Malformed, got {other:?}"),
    }
}

// A plain test: no runtime, so a poll that touched a timer would panic.
#[test]
fn case_22_a_sleep_that_is_due_completes_at_its_first_poll_without_a_runtime() {
    let (_dir, path, clock) = clock_at_t0();
    let waker = WakeCounter::new();

    let mut at_now = clock.sleep_until(t0());
    assert_eq!(poll_once(at_now.as_mut(), &waker), Poll::Ready(()));

    let mut in_the_past = clock.sleep_until(ts("2026-12-25T02:59:59Z"));
    assert_eq!(poll_once(in_the_past.as_mut(), &waker), Poll::Ready(()));

    let mut no_time = clock.sleep(Duration::ZERO);
    assert_eq!(poll_once(no_time.as_mut(), &waker), Poll::Ready(()));

    // The file is read at the poll and not when the sleep is created.
    let mut sleep = clock.sleep_until(ts("2026-12-25T03:00:10Z"));
    replace_file(&path, "2026-12-25T03:00:10Z");
    assert_eq!(poll_once(sleep.as_mut(), &waker), Poll::Ready(()));
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn case_23_real_time_alone_completes_nothing_and_the_file_is_read_at_every_poll() {
    let (_dir, path, clock) = clock_at_t0();
    let waker = WakeCounter::new();
    let mut sleep = clock.sleep_until(ts("2026-12-25T03:00:10Z"));

    assert_eq!(poll_once(sleep.as_mut(), &waker), Poll::Pending);

    advance(StdDuration::from_secs(3600)).await;
    assert_eq!(poll_once(sleep.as_mut(), &waker), Poll::Pending);

    replace_file(&path, "2026-12-25T03:00:09.999Z");
    assert_eq!(poll_once(sleep.as_mut(), &waker), Poll::Pending);

    // No advance: the poll reads the file itself.
    replace_file(&path, "2026-12-25T03:00:10Z");
    assert_eq!(poll_once(sleep.as_mut(), &waker), Poll::Ready(()));
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn case_24_a_pending_sleep_is_woken_within_two_poll_intervals() {
    let (_dir, path, clock) = clock_at_t0();
    let waker = WakeCounter::new();
    let mut sleep = clock.sleep_until(ts("2026-12-25T03:00:10Z"));

    assert_eq!(poll_once(sleep.as_mut(), &waker), Poll::Pending);
    assert_eq!(waker.count(), 0);

    advance(FileClock::POLL_INTERVAL * 2).await;
    assert!(waker.count() >= 1);

    assert_eq!(poll_once(sleep.as_mut(), &waker), Poll::Pending);
    let woken_before = waker.count();

    // The file changes and nobody polls: the timer of the sleep has to wake the waker.
    replace_file(&path, "2026-12-25T03:00:10Z");
    advance(FileClock::POLL_INTERVAL * 2).await;
    assert!(waker.count() > woken_before);

    assert_eq!(poll_once(sleep.as_mut(), &waker), Poll::Ready(()));
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn case_25_sleep_fixes_its_deadline_when_it_is_called() {
    let (_dir, path, clock) = clock_at_t0();
    let waker = WakeCounter::new();
    // Not polled yet: the deadline is `T0` plus 20 seconds.
    let mut sleep = clock.sleep(Duration::from_secs(20));

    replace_file(&path, "2026-12-25T03:00:10Z");
    assert_eq!(poll_once(sleep.as_mut(), &waker), Poll::Pending);

    replace_file(&path, "2026-12-25T03:00:19.999Z");
    assert_eq!(poll_once(sleep.as_mut(), &waker), Poll::Pending);

    replace_file(&path, "2026-12-25T03:00:20Z");
    assert_eq!(poll_once(sleep.as_mut(), &waker), Poll::Ready(()));
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn case_26_a_task_that_sleeps_finishes_once_the_file_shows_the_deadline() {
    let (_dir, path, clock) = clock_at_t0();
    let task = tokio::task::spawn_local(clock.sleep_until(ts("2026-12-25T03:00:10Z")));

    tokio::task::yield_now().await;
    assert!(!task.is_finished());

    advance(FileClock::POLL_INTERVAL * 5).await;
    tokio::task::yield_now().await;
    assert!(!task.is_finished());

    replace_file(&path, "2026-12-25T03:00:10Z");
    advance(FileClock::POLL_INTERVAL * 2).await;
    tokio::task::yield_now().await;
    // The test does not await the task: a sleep that is never woken fails here and does not
    // hang.
    assert!(task.is_finished());
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn case_27_the_largest_duration_does_not_panic() {
    let (_dir, path) = clock_file("9998-12-31T23:59:59.998Z");
    let clock = open(&path);
    let waker = WakeCounter::new();

    // The deadline is the latest timestamp, one millisecond after the time in the file.
    let mut first = clock.sleep(Duration::from_secs(u64::MAX));
    assert_eq!(poll_once(first.as_mut(), &waker), Poll::Pending);

    replace_file(&path, "9998-12-31T23:59:59.999Z");
    let mut second = clock.sleep(Duration::from_secs(u64::MAX));
    assert_eq!(poll_once(second.as_mut(), &waker), Poll::Ready(()));
}
