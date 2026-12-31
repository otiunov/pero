//! The watchdog of the harness in its form for a test whose product code runs on the thread
//! of the test (task 200-engine-core, its specification, section 9.2 and the statements H1
//! to H5).
//!
//! The blocking [`wait_for`](crate::wait_for) holds its thread until its probe answers. A test
//! that runs product code on its own thread, as a test of the run engine does, would stop
//! that code with it. These two functions wait and let the runtime of the test work.
//!
//! Rules for every task that uses it:
//!
//! - Both functions take their times from `wait.rs`: this file defines none.
//! - [`within`] only ends a test that hangs: a test whose product code takes its time from a
//!   clock that the test moves depends on nothing that this function measures.
//! - [`poll_until`] is for an event of a real process, as `wait_for` is: a file that a command
//!   writes, a process that ends.
//! - Neither function sends a signal.

use std::future::Future;

use crate::wait::{POLL_PAUSE, WATCHDOG};

/// The message of a watchdog that has passed: the text of `wait_for`.
fn passed(what: &str) -> String {
    format!(
        "the watchdog of {} seconds has passed while waiting for {what}",
        WATCHDOG.as_secs()
    )
}

/// Awaits `future`. Panics with `what` when `WATCHDOG` has passed.
#[allow(
    clippy::disallowed_methods,
    reason = "this is the watchdog of the acceptance test harness in its form for a test whose product code runs on the thread of the test: it sets one timer of real time, which only ends a test that hangs"
)]
pub async fn within<T>(what: &str, future: impl Future<Output = T>) -> T {
    match tokio::time::timeout(WATCHDOG, future).await {
        Ok(value) => value,
        Err(_) => panic!("{}", passed(what)),
    }
}

/// Calls `probe` until it returns `Some`, and lets the runtime of the test work for
/// `POLL_PAUSE` between two calls. Panics with `what` when `WATCHDOG` has passed.
///
/// `probe` is called at least once, and the first `Some` is returned.
#[allow(
    clippy::disallowed_methods,
    reason = "this is the watchdog of the acceptance test harness in its form for a test whose product code runs on the thread of the test: it sets one timer of real time, which only ends a failing test, and sleeps between two polls of an event of a real process"
)]
pub async fn poll_until<T>(what: &str, mut probe: impl FnMut() -> Option<T>) -> T {
    let polls = async {
        loop {
            if let Some(value) = probe() {
                return value;
            }
            tokio::time::sleep(POLL_PAUSE).await;
        }
    };
    match tokio::time::timeout(WATCHDOG, polls).await {
        Ok(value) => value,
        Err(_) => panic!("{}", passed(what)),
    }
}
