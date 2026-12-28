//! Acceptance tests of task 020-skeleton, written from `tasks/020-skeleton/spec.md` and
//! `test-cases.md`: the binary `pero`, the daemon on its socket, one run of one step through
//! the wrapper, and the harness of `pero_acceptance` itself.
//!
//! The number in a test name is the number of the test case it covers. Cases 44 to 46 are
//! unit tests of the harness and live in `tests/acceptance/src/daemon.rs`.
//!
//! The safety rules of the test cases hold for every module:
//!
//! - No test, and no command of a test workflow, sends a signal. No test calls
//!   `pero_platform::send_signal` or `Child::kill`, and no test passes the number of
//!   `Daemon::pid` to anything that signals: it is only compared and looked up.
//! - `pero` is started only through `Sandbox`, and a test waits only through `wait_for` of
//!   the harness or a function of the harness that uses it. No test sleeps, reads real time
//!   or asserts how long something took: every time that is compared comes from the test
//!   clock of the sandbox.
//! - Every command of a test workflow ends by itself at once, and a test that starts a run
//!   waits for it with `wait_finished` before it ends.
//! - No test sends a request body of more than `MAX_REQUEST_BYTES + 1` bytes.
//! - A test reads state through the types of `pero_contracts::state`, with `StateDocs`, and
//!   never through a path below the data root.
//! - Every file that a test writes is in a temporary folder, and a socket of a test is at the
//!   socket path of a `Sandbox`, which is short enough for both systems.

mod binary;
mod daemon;
mod harness;
mod protocol;
mod run;
mod support;
