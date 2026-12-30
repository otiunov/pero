//! One trace for a scripted stop: the reads of the clock, the looks, the collections, the
//! signals and the log lines of the sequence, in the order in which they happened.
//!
//! The trace belongs to the thread of the test. A test of this crate runs on a thread of
//! its own, and with `#[tokio::test(flavor = "local")]` the sequence under test runs on
//! that same thread, so what one test notes is never seen by another, whatever runs next to
//! it and in whatever order. The `log` facade has one logger for the whole process: the one
//! of these tests is installed once and only passes each line to the trace of the thread
//! that wrote it. A thread whose test did not start a trace keeps nothing.

use std::cell::RefCell;
use std::sync::Once;

use log::{LevelFilter, Log, Metadata, Record};
use pero_contracts::{Clock, ManualClock, Sleep, Timestamp};

thread_local! {
    static TRACE: RefCell<Option<Vec<String>>> = const { RefCell::new(None) };
}

struct Lines;

impl Log for Lines {
    fn enabled(&self, _metadata: &Metadata<'_>) -> bool {
        true
    }

    fn log(&self, record: &Record<'_>) {
        if record.target().starts_with("pero_wrapper") {
            note(format!("log {}: {}", record.level(), record.args()));
        }
    }

    fn flush(&self) {}
}

/// Starts the trace of this thread, empty. Called first in a test that reads it.
///
/// The logger installed here must stay the only one of this test binary: a second
/// installation anywhere in the unit tests of the crate would make this one fail, or that
/// one, by the order in which the tests happen to run. A test module that needs the lines
/// of the wrapper reads them from this trace.
pub(super) fn start() {
    static INSTALL: Once = Once::new();
    INSTALL.call_once(|| {
        log::set_logger(&Lines).unwrap();
        log::set_max_level(LevelFilter::Trace);
    });
    TRACE.with(|trace| *trace.borrow_mut() = Some(Vec::new()));
}

/// Notes one event, when the test of this thread keeps a trace.
pub(super) fn note(event: impl Into<String>) {
    TRACE.with(|trace| {
        if let Some(trace) = trace.borrow_mut().as_mut() {
            trace.push(event.into());
        }
    });
}

/// What was noted since the start or the last call, in its order; the trace is empty
/// afterwards.
pub(super) fn take() -> Vec<String> {
    TRACE.with(|trace| {
        trace
            .borrow_mut()
            .as_mut()
            .map(std::mem::take)
            .unwrap_or_default()
    })
}

/// The event of a read of the clock.
pub(super) const NOW: &str = "now";

/// The event of a sleep on the clock until `deadline`.
pub(super) fn sleep(deadline: Timestamp) -> String {
    format!("sleep {deadline}")
}

/// The clock that the sequence under test gets: a `ManualClock` that notes every read and
/// every sleep that the sequence asks of it. The test and the scripted shell read the
/// `ManualClock` itself, so their reads are not noted.
pub(super) struct NotingClock(pub(super) ManualClock);

impl Clock for NotingClock {
    fn now(&self) -> Timestamp {
        note(NOW);
        self.0.now()
    }

    fn sleep_until(&self, deadline: Timestamp) -> Sleep {
        note(sleep(deadline));
        self.0.sleep_until(deadline)
    }
}
