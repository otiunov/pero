//! Acceptance tests of task 133-config-access, written from `tasks/133-config-access/spec.md`
//! and `test-cases.md`: the key `administrators` of the main file, the key `access` of a
//! space file, the type `AccessSubject`, the three new variants of `ValueError`, and what the
//! mapping of 140 makes of the data, in the crate `pero-config`.
//!
//! The number in a test name is the number of the test case it covers. Every case of kind A
//! has one test, the cases 1 to 41, and so has the one case of kind I, case 42, in the module
//! `system`. A case that is a list of rows is one test that walks the rows and names the
//! case and the row when it fails. The test of case 24 has a second part that design review
//! 1 added (its finding F1): a parent gets nothing from its child. The cases 43 (kind U), 44
//! to 47 (kind R) and 48 to 55 (kind C) are not here.
//!
//! The rules of the test cases hold for every module; where the module `system` is the
//! exception, the rule says so:
//!
//! - The tests call `pero-config` in process, through its public items only. None starts
//!   `pero`. The cases 37 to 39 and 42 also call the public items of `pero-access`, to show
//!   that the data of this task builds the mapping of 140.
//! - The environment is a value. No test reads or changes the environment or the current
//!   directory of its process: tests run in parallel.
//! - Every file that a test writes is in a `tempfile::tempdir()`, which removes itself. The
//!   folders that the values name, such as `/x/data` and `/etc/pero/secrets/prod.env`, do not
//!   exist, and nothing looks at them.
//! - No real time, no clock, no network and no signal. No test sleeps or reads the time, and
//!   none needs root.
//! - Users and groups are texts. Outside `system` no test looks a user or a group up in the
//!   system: `root`, `staff`, `carol` and the others are texts of a file and names of
//!   identities that a test builds, so none of these tests depends on the user that runs it.
//!   The one test of `system` asks the user database of the machine, read-only, for the user
//!   that runs it, and reads every expected value at run time: no name of a machine stands in
//!   a file of this target. It fails, and is not skipped, on a machine whose user database
//!   has no entry for that user.
//! - The only zone that a test names is `UTC`.
//! - Where a row of the test cases fixes only the line of a `ConfigError::File`, or only the
//!   variant, the test compares no column and no message (130 F3).
//! - A test names the variant of an error that it expects and treats every other result as a
//!   failure with a wildcard arm. No test matches an error enum of the crate exhaustively,
//!   and no test counts the rows of `SETTINGS`: a variant or a row that a later task adds
//!   breaks none of them. Case 41 walks the rows and asks of each that its variable refuses
//!   the character U+0001.
//! - As names that are no key, no level and no variable the tests use only those that the
//!   note “135 and every later task of this crate” in section 10 of the specification lists.

mod access;
mod administrators;
mod general;
mod mapping;
mod support;
mod surface;
mod system;
