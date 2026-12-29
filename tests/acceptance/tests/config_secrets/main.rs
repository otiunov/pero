//! Acceptance tests of task 132-config-secrets, written from `tasks/132-config-secrets/spec.md`
//! and `test-cases.md`: the key `secrets_file` of a space file, the format of a secrets
//! file, the interface `SecretProvider` with its env-file implementation, the inheritance of
//! secrets from the parent space, and the rule that no value leaves the crate, in the crate
//! `pero-config`.
//!
//! The number in a test name is the number of the test case it covers. Every case of kind A
//! has one test: the cases 1 to 64. A case with several rows is one test that walks its rows
//! and names the failing row in its message.
//!
//! The rules of the test cases hold for every module:
//!
//! - The tests call `pero-config` in process. None starts `pero`, and there is no runtime:
//!   every call of the provider is one poll of its future, through `ready`.
//! - Every value of a secret is plainly made up, such as `made-up-1`. No test reads a file
//!   that it did not write itself in its own `tempfile::tempdir()`; the paths that a value
//!   names outside it, such as `/x/data` and `/etc/pero/secrets/prod.env`, do not exist, and
//!   nothing looks at them.
//! - The environment is a value. No test reads or changes the environment or the current
//!   directory of its process: tests run in parallel.
//! - No test depends on the mode mask of its process: every secrets file, and every folder
//!   whose mode a test relies on, gets its mode from the test, which reads it back. A
//!   temporary folder on a volume that does not keep modes fails with a message that says
//!   so.
//! - Only case 29 depends on who runs the tests: as the user id 0 it ends without a check,
//!   and writes a line to the standard error that says so.
//! - No real time. No test sleeps or reads the time. Case 24 waits for a thread of its own
//!   through `wait_for` of the harness, whose watchdog only ends a failing test.
//! - No test names `/dev/zero`, `/dev/random` or a terminal, and no test opens the named
//!   pipe of case 24 or writes to it. The device of the tests is `/dev/null`, and the
//!   largest file that a test writes has 1 048 577 bytes.
//! - No test sends a signal, and no test uses the network: the socket of case 23 is a Unix
//!   socket in a temporary folder that nothing connects to.
//! - A test names the variant of an error that it expects and treats every other result as
//!   a failure with a wildcard arm. No test matches an error enum of the crate exhaustively,
//!   and no test counts the rows of `SETTINGS`.
//! - The message that the system gives as the cause of an error is never compared: only the
//!   variant, the space, the path and, where a case says so, `kind()` of the cause.
//! - As names that are no setting the tests use `secret_file` and `SECRETS_FILE` in a space
//!   file, `secrets_file` in the main file, and the variable `PERO_DAEMON_SECRETS_FILE`.
//! - Case 62 installs the one logger of this test process.

mod key;
mod leaks;
mod provider;
mod reading;
mod support;
mod surface;
mod text;
