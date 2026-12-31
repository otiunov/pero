//! The blocking wait of the harness (H1). Its form for a test whose product code runs on the
//! thread of the test is in `within.rs`.

use std::time::{Duration, Instant};

/// How long a wait may take before it ends a failing test.
pub const WATCHDOG: Duration = Duration::from_secs(60);
/// The pause between two polls of a wait.
pub const POLL_PAUSE: Duration = Duration::from_millis(5);

/// Calls `probe` until it returns `Some` and returns the value; pauses `POLL_PAUSE` between
/// two calls; panics with `what` when `WATCHDOG` has passed.
///
/// `probe` is called at least once, and the first `Some` is returned.
#[allow(
    clippy::disallowed_methods,
    reason = "this is the watchdog of the acceptance test harness in its blocking form: with `within.rs` it is the only place of the harness and of the tests that reads real time and sleeps, and it only ends a failing test and pauses between two polls of an event of a real process"
)]
pub fn wait_for<T>(what: &str, mut probe: impl FnMut() -> Option<T>) -> T {
    let started = Instant::now();
    loop {
        if let Some(value) = probe() {
            return value;
        }
        if started.elapsed() >= WATCHDOG {
            panic!(
                "the watchdog of {} seconds has passed while waiting for {what}",
                WATCHDOG.as_secs()
            );
        }
        std::thread::sleep(POLL_PAUSE);
    }
}
