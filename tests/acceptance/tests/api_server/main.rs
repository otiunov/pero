//! Acceptance tests of task 150-api-server, written from `tasks/150-api-server/spec.md` and
//! `test-cases.md`: the socket file of the daemon, one request on the socket, the limits of
//! the server and its stop.
//!
//! The number in a test name is the number of the test case it covers. Cases 1 to 37 start
//! `pero daemon` through `Sandbox` (`socket_file`, `protocol`, `daemon_limits`). Cases 40 to
//! 57 serve a dispatch of the test in the test process, through `Served`, and start no `pero`
//! (`stop`, `commands`, `time_limits`).
//!
//! The safety rules of the test cases hold for every module:
//!
//! - No test sends a signal, and no test passes a process id to anything that signals. A
//!   daemon ends by `Daemon::terminate`, by `Daemon::wait_exit` or when its `Daemon` is
//!   dropped.
//! - `pero` is started only through `Sandbox`. Case 37 starts `/usr/bin/curl` through
//!   `Sandbox::run`, against the socket of the sandbox; nothing goes to the network.
//! - A test waits only through `wait_for`, through a function of the harness that uses it, or
//!   through a blocking read or write of a connection that has the timeouts of `WATCHDOG`.
//!   No test sleeps and none measures time. Time is the test clock of the sandbox (cases 1 to
//!   37) or a `ManualClock` of the test (cases 40 to 57), and a time limit of the server is
//!   seen by moving that clock.
//! - No test sends a request body of more than `MAX_REQUEST_BYTES + 1` bytes.
//! - An assertion that something has not happened is made only at a moment at which the
//!   specification says it cannot have happened yet, never after a wait that is meant to give
//!   it time.
//! - No test depends on the user that runs it: every connection is a connection of that
//!   user, and a case that needs another user is a unit case of the developer.
//! - Every file that a test writes or removes is in the temporary folder of a `Sandbox`, and
//!   a socket of a test is at the socket path of a `Sandbox`, which is short enough for both
//!   systems.

mod commands;
mod daemon_limits;
mod protocol;
mod socket_file;
mod stop;
mod support;
mod time_limits;
