//! Acceptance tests of task 100-workflow-parse, written from `tasks/100-workflow-parse/spec.md`
//! and `test-cases.md`: the reader of a workflow file, `pero_workflow::parse_bytes` and
//! `pero_workflow::parse`.
//!
//! The number in a test name is the number of the test case it covers. The cases of kind A are
//! 1 to 197. Case 154 is left out on purpose (design review 1, finding 3): it would freeze the
//! mapping form of an enum, which belongs to the contract types.
//!
//! The rules of the test cases hold for every module:
//!
//! - The tests call `pero-workflow` in process, on byte strings that the test source holds or
//!   builds. No test starts a process, reads a clock, sleeps, opens a file or a network
//!   connection, or uses the harness of 020. No test measures time.
//! - A fault is compared in full: the value of the `ParseError` with `assert_eq!`, `place()`
//!   and the `Display` text. Every fault of every case also goes through
//!   `support::check_fault`, which holds the message rules M2 to M5 and the form of M1.
//! - Three kinds of text belong to the library and are never compared: the `message` of a
//!   `Syntax` fault, what follows `not valid here: `, and the message for a whole number that
//!   is too large for a `default`. For these a test compares the variant and the place and
//!   checks that the message is not empty.
//! - `support011` is the support module of the 011 tests, included by path for its document
//!   sets. That file is frozen and is only read.

mod bounds;
mod encoding;
mod fields;
mod format_version;
mod general;
mod messages;
mod order;
mod skeleton;
mod support;
#[allow(dead_code, unused_imports)]
#[path = "../contracts_workflow/support.rs"]
mod support011;
mod values;
mod yaml;
