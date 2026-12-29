//! Unit tests of the helper that hands work to a blocking thread.

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};
use std::thread::{self, ThreadId};

use super::super::io::{Fault, Io};
use super::off_thread;

fn work(_: &Io) -> (ThreadId, u32) {
    (thread::current().id(), 114)
}

/// Case 75, on a runtime: the work leaves the calling thread.
#[tokio::test(flavor = "local")]
async fn case_75_on_a_runtime_the_work_runs_on_another_thread() {
    let (id, value) = off_thread(&Io::default(), work).await.unwrap();
    assert_ne!(id, thread::current().id());
    assert_eq!(value, 114);
}

/// Case 75, outside a runtime: the work runs in place and the future does not wait.
#[test]
fn case_75_outside_a_runtime_the_work_runs_in_place() {
    let io = Io::default();
    let future = pin!(off_thread(&io, work));
    let Poll::Ready(result) = future.poll(&mut Context::from_waker(Waker::noop())) else {
        panic!("the future is not ready at its first poll");
    };
    let (id, value) = result.unwrap();
    assert_eq!(id, thread::current().id());
    assert_eq!(value, 114);
}

/// Outside a runtime the work gets the file operations of the caller, so the failure
/// switch and its count reach it; on a runtime it gets a value of its own.
#[test]
fn outside_a_runtime_the_work_uses_the_file_operations_of_the_caller() {
    let io = Io::default();
    io.set_fault(None);
    let future = pin!(off_thread(&io, |io: &Io| io.inspect("/").map(|_| ())));
    let Poll::Ready(result) = future.poll(&mut Context::from_waker(Waker::noop())) else {
        panic!("the future is not ready at its first poll");
    };
    result.unwrap().unwrap();
    assert_eq!(io.calls(), 1);
}

#[tokio::test(flavor = "local")]
async fn on_a_runtime_the_work_uses_file_operations_of_its_own() {
    let io = Io::default();
    io.set_fault(Some(Fault::From(1)));
    let result = off_thread(&io, |io: &Io| io.inspect("/").map(|_| ())).await;
    result.unwrap().unwrap();
    assert_eq!(io.calls(), 0);
}

/// HT4: a task that panicked is an error, not a panic of the caller.
#[tokio::test(flavor = "local")]
async fn a_task_that_panics_is_an_error() {
    let result = off_thread(&Io::default(), |_: &Io| -> u32 { panic!("boom") }).await;
    assert!(result.unwrap_err().is_panic());
}
