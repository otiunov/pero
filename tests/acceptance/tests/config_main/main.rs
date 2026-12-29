//! Acceptance tests of task 130-config-main, written from `tasks/130-config-main/spec.md` and
//! `test-cases.md`: the main configuration file, the built-in defaults, the `PERO_DAEMON_`
//! overrides and the checks of the values, in the crate `pero-config`.
//!
//! The number in a test name is the number of the test case it covers. Every case of kind A
//! has one test: the cases 1 to 55 and 68 to 74.
//!
//! The rules of the test cases hold for every module:
//!
//! - The tests call `pero-config` in process. None starts `pero`.
//! - The environment is a value. No test reads the environment of its process, and no test
//!   changes the environment or the current directory of its process: tests run in parallel.
//!   Case 18 reads the current directory, to build a relative path.
//! - Every file that a test writes is in a `tempfile::tempdir()`. The folders that the values
//!   of the settings name, such as `/x/spaces` and `/srv/pero`, do not exist, and nothing
//!   looks at them.
//! - No real time. No test sleeps or reads the time. Case 72 waits for a thread of its own
//!   through `wait_for` of the harness, whose watchdog only ends a failing test.
//! - No test names `/dev/zero`, `/dev/random`, `/dev/stdin` or a terminal as the main file,
//!   and no test opens the named pipe of case 72 or writes to it. The device of the tests is
//!   `/dev/null`, and the largest file that a test writes has 1 048 577 bytes.
//! - No test sends a signal, and no test uses the network: the socket of case 71 is a Unix
//!   socket in a temporary folder that nothing connects to.
//! - A test names the variant of an error that it expects and treats every other result as
//!   a failure with a wildcard arm. No test matches an error enum of the crate exhaustively,
//!   and no test counts the rows of `SETTINGS`: a variant or a row that a later task adds
//!   breaks none of them.
//! - As names that are no setting the tests use only those that the note “Every later task
//!   of this crate” in section 10 of the specification lists.

mod client;
mod defaults;
mod file_faults;
mod file_values;
mod general;
mod iteration2;
mod main_file;
mod order;
mod roots;
mod support;
mod surface;
mod variables;
mod which_file;
