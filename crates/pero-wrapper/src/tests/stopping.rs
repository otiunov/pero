//! Stopping from the daemon's end, with a recorder: cases 53 to 56, 23 and 24, and the case
//! that design review 2 added (F15).
//!
//! The launcher of these tests is built with a recorder and never with `Launcher::new`, so
//! nothing is sent. W is the process id of a stand-in script, a child that the test started
//! through the launcher and holds while it asks. No test asks for a stop of a real id after
//! `wait` or after a drop: what a stopper does then is tested over the fixed id.

use std::error::Error;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::pin;
use std::sync::Arc;
use std::task::Poll;

use pero_platform::Pid;

use crate::launcher::Held;
use crate::{Launcher, StartedStep, StopError, StopRequest, Stopper};

use super::support::{Answer, Folders, P, Recorder, terminate_process};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

/// Starts a stand-in script through a launcher that holds the recorder.
async fn start(folders: &Folders, script: &str, recorder: &Recorder) -> StartedStep {
    let test_clock = folders.out.join("clock").into_os_string();
    Launcher::with_sender(fixture(script), Some(test_clock), recorder.sender())
        .start(folders.step("exit 0"))
        .await
        .unwrap()
}

/// Case 53 (Q1, Q3).
#[tokio::test(flavor = "local")]
async fn a_stopper_and_its_clone_send_the_termination_signal_to_the_held_wrapper() {
    let folders = Folders::new();
    let recorder = Recorder::new();
    let started = start(&folders, "record-wrapper.sh", &recorder).await;
    let w = started.process().unwrap().pid;

    let stopper = started.stopper();
    assert_eq!(stopper.request_stop().unwrap(), StopRequest::Sent);
    assert_eq!(stopper.clone().request_stop().unwrap(), StopRequest::Sent);
    assert_eq!(
        recorder.records(),
        [terminate_process(w), terminate_process(w)]
    );

    // Nothing was sent: the stand-in ends with its own code.
    let status = started.wait().await.unwrap();
    assert_eq!(status.code(), Some(7));
}

/// Case 54 (Q2, Q6). `request_stop` is not called after the wait: the id is free.
#[tokio::test(flavor = "local")]
async fn a_wait_that_returns_ends_the_held_state() {
    let folders = Folders::new();
    let recorder = Recorder::new();
    let started = start(&folders, "record-wrapper.sh", &recorder).await;
    let w = started.process().unwrap().pid;
    let stopper = started.stopper();
    assert_eq!(stopper.held().pid(), Some(Pid::new(w).unwrap()));

    started.wait().await.unwrap();
    assert_eq!(stopper.held().pid(), None);
    assert!(recorder.records().is_empty());
}

/// Waits until the stand-in that `started` holds has ended by itself: it ends as soon as it
/// has read its input, which the launcher has closed. While the `StartedStep` is held the
/// stand-in is not collected, so its id stays its own, and the system says "not running"
/// for it from its end on. The look only reads; nothing is sent.
fn ended_by_itself(started: &StartedStep) {
    let pid = Pid::new(started.process().unwrap().pid).unwrap();
    while pero_platform::process_start(pid).unwrap().is_some() {
        std::thread::yield_now();
    }
}

/// Case 55 (Q2). `request_stop` is not called afterwards. Each stand-in has ended before its
/// `StartedStep` goes, so nothing of the test runs on when its folders are removed.
#[tokio::test(flavor = "local")]
async fn a_drop_and_a_cancelled_wait_end_the_held_state() {
    let first = Folders::new();
    let recorder = Recorder::new();
    let started = start(&first, "record-wrapper.sh", &recorder).await;
    let stopper = started.stopper();
    ended_by_itself(&started);
    // An ended wrapper that is not collected is still held.
    assert!(stopper.held().pid().is_some());
    drop(started);
    assert_eq!(stopper.held().pid(), None);

    let second = Folders::new();
    let started = start(&second, "record-wrapper.sh", &recorder).await;
    let stopper = started.stopper();
    ended_by_itself(&started);
    assert!(stopper.held().pid().is_some());
    // The future of the wait is made and dropped before it is polled.
    let wait = started.wait();
    assert!(stopper.held().pid().is_some());
    drop(wait);
    assert_eq!(stopper.held().pid(), None);

    assert!(recorder.records().is_empty());
    // Both stand-ins wrote their last file before they ended.
    for folders in [&first, &second] {
        assert!(folders.out.join("stdin.txt").is_file());
    }
}

/// Case 56 (Q3, 4.3).
#[tokio::test(flavor = "local")]
async fn the_answers_of_the_system_become_the_answers_of_the_request() {
    let folders = Folders::new();
    let recorder = Recorder::new().then(&[Answer::NoSuchProcess, Answer::Error]);
    let started = start(&folders, "record-wrapper.sh", &recorder).await;
    let w = started.process().unwrap().pid;
    let stopper = started.stopper();

    assert_eq!(stopper.request_stop().unwrap(), StopRequest::NotSent);
    let error = stopper.request_stop().unwrap_err();
    match &error {
        StopError::Signal { pid, .. } => assert_eq!(*pid, w),
        other => panic!("expected Signal, found {other:?}"),
    }
    assert_eq!(
        error.to_string(),
        format!("cannot ask the wrapper process {w} to stop")
    );
    assert!(error.source().is_some());
    assert_eq!(
        recorder.records(),
        [terminate_process(w), terminate_process(w)]
    );

    assert_eq!(started.wait().await.unwrap().code(), Some(7));
}

/// Design review 2, F15 (Q2, Q3, Q6): a stop request made while `wait` is pending is sent.
/// A `wait` that kept the lock of the held state across its await would block here.
#[tokio::test(flavor = "local")]
async fn a_stop_request_is_sent_while_the_wait_is_pending() {
    let folders = Folders::new();
    let recorder = Recorder::new();
    // This stand-in ends only when `go.txt` exists, and by itself after 200 rounds.
    let started = start(&folders, "gate-wrapper.sh", &recorder).await;
    let w = started.process().unwrap().pid;
    let stopper = started.stopper();

    let mut wait = pin!(started.wait());
    let first = std::future::poll_fn(|context| Poll::Ready(wait.as_mut().poll(context))).await;
    assert!(first.is_pending());

    assert_eq!(stopper.request_stop().unwrap(), StopRequest::Sent);
    assert_eq!(recorder.records(), [terminate_process(w)]);
    assert_eq!(stopper.held().pid(), Some(Pid::new(w).unwrap()));

    std::fs::write(folders.out.join("go.txt"), "go\n").unwrap();
    let status = wait.await.unwrap();
    assert_eq!(status.code(), Some(7));
    assert_eq!(stopper.held().pid(), None);
    assert_eq!(recorder.records(), [terminate_process(w)]);
}

/// Case 23 (Q2, Q4, Q5, X4): no process is started.
#[test]
fn a_stopper_sends_nothing_once_the_step_is_no_longer_held() {
    let recorder = Recorder::new();
    let held = Arc::new(Held::new(Some(P), recorder.sender()));
    let stopper = Stopper::over(Arc::clone(&held));

    assert_eq!(stopper.request_stop().unwrap(), StopRequest::Sent);
    assert_eq!(recorder.records(), [terminate_process(P)]);

    // What `wait` and the drop of a `StartedStep` call.
    held.end();
    assert_eq!(stopper.request_stop().unwrap(), StopRequest::NotSent);
    assert_eq!(
        stopper.clone().request_stop().unwrap(),
        StopRequest::NotSent
    );
    assert_eq!(recorder.records(), [terminate_process(P)]);
}

/// Case 24 (Q4, K3, X4): no process is started.
#[test]
fn a_stopper_sends_nothing_for_a_wrapper_without_a_usable_id() {
    for spawned in [None, Some(0), Some(2_147_483_648)] {
        let recorder = Recorder::new();
        let stopper = Stopper::over(Arc::new(Held::new(spawned, recorder.sender())));
        assert_eq!(stopper.request_stop().unwrap(), StopRequest::NotSent);
        assert!(recorder.records().is_empty());
    }
}
