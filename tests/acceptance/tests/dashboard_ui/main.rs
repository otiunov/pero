//! Acceptance tests of task 160-dashboard-ui-command, written from
//! `tasks/160-dashboard-ui-command/spec.md` and `test-cases.md`: `pero ui` of the crate
//! `pero-dashboard`. The link with its key that works once, the checks of `Host`, `Origin`
//! and the key, the embedded pages, the forwarding of the read-only commands to the socket
//! of the daemon, the limits, the stop and the log.
//!
//! The number in a test name is the number of the test case it covers. Every case of kind A
//! has one test: the cases 1 to 49. The cases 60 to 71 (kind U), 80 to 87 (kind C), 90 to 97
//! (kind R) and 98 and 99 (kind I) are not here.
//!
//! The rules of the test cases hold for every module:
//!
//! - No test starts a process and no test sends a signal. Every case runs
//!   `pero_dashboard::ui` in the test process, through `ServedUi` of the harness; `pero` is
//!   never started.
//! - No test uses the network beyond the loopback address. A test opens TCP connections only
//!   to `127.0.0.1`, given as an address so that no name is looked up, and only to a port
//!   that the system gave to a listener of the same test. Every `ui` is started with the port
//!   0, except in the cases 2 and 3, which name a port that the system has just given to a
//!   listener of the test. No test uses a fixed port.
//! - No case depends on winning a port, and none but case 2 repeats anything. Case 2 lets go
//!   of a port that the system gave it and names it to `ui`; a try that lost the port to
//!   another program is seen by the bind error of `ui` and repeated with a new port, and
//!   twenty lost tries in a row fail the case.
//! - The stand-in for the daemon is on the Unix socket of a `Sandbox`, in its temporary
//!   folder: `Served` of the harness with a dispatch of the test, or a listener of the test.
//! - No test sleeps and none measures time. Time is a `ManualClock` of the test, and a time
//!   limit of the server is seen by moving that clock. A test waits only through `wait_for`,
//!   through a function of the harness that uses it, or through a blocking read or write of a
//!   connection that has the timeouts of `WATCHDOG`.
//! - An assertion that something has not happened is made only at a moment at which the
//!   specification says it cannot happen any more, never after a wait that is meant to give
//!   it time.
//! - No case is skipped, and none ends early as passed. No case needs the built pages: the
//!   cases 19, 20 and 47 assert the state of the pages that they find, the built pages or the
//!   one page that stands in for them, and each state has statements of its own.
//! - No test sends a request body of more than `MAX_REQUEST_BYTES + 1` bytes. The largest
//!   answer is 16 777 216 bytes, in case 41.
//! - Every key is made from the entropy `E(n)` of its case, so no two cases share a key, and
//!   no test has a secret.
//!
//! The log: this file holds the one logger of the test process. It keeps every record in
//! memory, at the level `trace`; `support::Ui::start` installs it before the first `ui`
//! starts. A case looks only for texts that hold a value of its own, such as the port of its
//! `ui`; case 47 also looks for the one text that no `ui` logs while the pages are built.

use std::sync::{Mutex, MutexGuard, Once, PoisonError};

mod added;
mod forward;
mod gate_host_origin;
mod gate_key;
mod no_request;
mod pages;
mod start;
mod stop_and_log;
mod support;
mod time_limits;

/// One record of the log: its level and its text.
pub type Record = (log::Level, String);

/// The logger of the test process: it keeps the level and the text of every record.
struct Listener {
    records: Mutex<Vec<Record>>,
}

impl Listener {
    fn lock(&self) -> MutexGuard<'_, Vec<Record>> {
        self.records.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl log::Log for Listener {
    fn enabled(&self, _metadata: &log::Metadata<'_>) -> bool {
        true
    }

    fn log(&self, record: &log::Record<'_>) {
        self.lock()
            .push((record.level(), record.args().to_string()));
    }

    fn flush(&self) {}
}

static LISTENER: Listener = Listener {
    records: Mutex::new(Vec::new()),
};
static INSTALL: Once = Once::new();

/// Installs the one logger of the test process, once, at the level `trace`.
pub fn listen() {
    INSTALL.call_once(|| {
        if let Err(error) = log::set_logger(&LISTENER) {
            panic!("the test process has a logger already, and this target needs its own: {error}");
        }
        log::set_max_level(log::LevelFilter::Trace);
    });
}

/// `logs` of the test cases: every record that the process has logged so far.
pub fn logs() -> Vec<Record> {
    listen();
    LISTENER.lock().clone()
}
