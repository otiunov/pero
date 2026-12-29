//! Acceptance tests of task 131-config-spaces, written from `tasks/131-config-spaces/spec.md`
//! and `test-cases.md`: the five settings that the main file gives to all spaces, the space
//! files, the set of spaces, the parents and the values of a space, in the crate
//! `pero-config`.
//!
//! The number in a test name is the number of the test case it covers. Every case of kind A
//! has one test: the cases 1 to 25, 27 to 72 and 79.
//!
//! The rules of the test cases hold for every module:
//!
//! - The tests call `pero-config` in process. None starts `pero`.
//! - The environment is a value. No test reads or changes the environment or the current
//!   directory of its process: tests run in parallel.
//! - Every file that a test writes is in a `tempfile::tempdir()`. The folders that the
//!   values name, such as `/x/apps`, `/srv/repos/prod` and `/run/pero`, do not exist, and
//!   nothing looks at them.
//! - No real time. No test sleeps or reads the time. Case 79 waits for a thread of its own
//!   through `wait_for` of the harness, whose watchdog only ends a failing test.
//! - No test names `/dev/zero`, `/dev/random` or a terminal, and no test opens a named pipe
//!   of case 79 or writes to it. The device of the tests is `/dev/null`, and the largest
//!   file that a test writes has 1 048 577 bytes.
//! - No test sends a signal, and no test uses the network: the socket of case 79 is a Unix
//!   socket in a temporary folder that nothing connects to.
//! - The zones. A zone that exists is `UTC`, `Europe/Berlin` or `America/New_York`: the last
//!   two are in every time zone database, and a test that gives one of them to
//!   `Spaces::load` first asks for the database with `require_the_zone_database`, so that a
//!   machine without it fails with a message that says so. A zone that does not exist is one
//!   of the four that the cases name: `Mars/Olympus`, `Europe/Berlin` followed by a space,
//!   `+02:00` and `Etc/Unknown`. No test gives a zone in other letters than its own, such as
//!   `europe/berlin`, to `Spaces::load`, and no test looks at an offset or a rule of a zone.
//! - No test creates two entries of one folder whose names differ only by upper and lower
//!   case, and none expects such names to be one entry or two: the volume of macOS ignores
//!   the case of a name, and the one of Linux does not.
//! - A test names the variant of an error that it expects and treats every other result as
//!   a failure with a wildcard arm. No test matches an error enum of the crate exhaustively,
//!   and no test counts the rows of `SETTINGS`: a variant, a key or a row that a later task
//!   adds breaks none of them.
//! - As names that are no setting the tests use only those that the note “Every later task
//!   of this crate” in section 10 of the specification lists.
//! - A text that is expected to give `ConfigError::File` has exactly one fault of the
//!   reader.

mod file_text;
mod file_values;
mod files_folder;
mod general;
mod main_file;
mod parents;
mod paths;
mod spaces_root;
mod support;
mod surface;
mod values;
