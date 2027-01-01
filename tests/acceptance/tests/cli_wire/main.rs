//! Acceptance tests of task 166-cli-wire, written from `tasks/166-cli-wire/spec.md` and
//! `test-cases.md`: the four client commands of 152 in the binary (`status`, `reload`,
//! `secrets`, `vars`), what they do as processes, and the error line of every command
//! through `pero_api::cli::safe_text`.
//!
//! The number in a test name is the number of the test case it covers. Every case of kind A
//! has one test: the cases 1 to 27. The cases 28 to 30 are unit tests of the harness file
//! `tests/acceptance/src/piped.rs`, the cases 31 to 37 unit tests of the crate `pero`, and the
//! cases 38 to 51 are reading and command cases; none of them is here.
//!
//! The rules of the test cases hold for every module:
//!
//! - Every `pero` process is started through the harness: `Sandbox::pero`, `Sandbox::run`,
//!   `Sandbox::start_daemon`, `run_piped` or `run_closed_stdout`, with a command that
//!   `Sandbox::command` built. No file of this target names the executable, and none builds a
//!   process command of its own.
//! - No test starts `pero prune`, and no argument list has `prune` as its first argument that
//!   does not begin with `-`.
//! - Time comes from the clock file of the sandbox. No test moves it, none sleeps and none
//!   measures time. The only waits are those of the harness (`Sandbox::run`, `Served`,
//!   `Daemon`, `wait_for`, `run_piped`, `run_closed_stdout`, `http_request`), whose watchdog
//!   only ends a failing test.
//! - No network. The only sockets are Unix sockets at the socket path of a `Sandbox`, in its
//!   temporary folder, which the sandbox removes.
//! - No test lets the order of two events decide its result where nothing but a pause orders
//!   them. What stands in for the daemon reads a request whole before it answers or closes:
//!   `Served` and a `pero daemon` process do, and the one thread of a test that does it, in
//!   case 14 (`failures`), reads the head up to the empty line and then the body of the length
//!   that the head names.
//! - No process and no thread is left behind: a daemon is ended by its test with `terminate`,
//!   a `Served` with `stop`, and the thread of case 14 is joined.
//! - No test depends on the user that runs it: a seed names the user id of the test itself.
//!   None is skipped by a condition, and none is ignored. Every test runs on Linux and on
//!   macOS.
//! - A text that only the model of the stub engine gives is not compared with a literal: a
//!   message of an error of the stub is `support::On::msg`, the message that the same server
//!   gives to the same request. A text that a command writes for a person is the interface of
//!   the task and is compared byte for byte, and so is a finding that the case itself seeded.
//! - Every name of a secret is made up, and no test has a value of a secret.
//! - No file of another target is included: the helpers are in `support`, which holds its own
//!   copy of the helpers of the target `cli` (152) that these cases use.

mod answers;
mod daemon;
mod error_line;
mod failures;
mod help;
mod pipe;
mod support;
