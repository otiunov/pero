//! Acceptance tests of task 101-workflow-validate, written from
//! `tasks/101-workflow-validate/spec.md` and `test-cases.md`: layer 1 validation of a workflow
//! that was read, `pero_workflow::validate`, and the file check, `pero_workflow::check_bytes`.
//!
//! The number in a test name is the number of the test case it covers. The cases of kind A are
//! 1 to 9, 12 to 54, 56 to 79, 81 to 150, 152 to 161 and 164: 157 cases, one test each. The
//! four tests of `review` are not numbered cases: they were added on the word of design
//! review 1, finding 1, and their names start with `review_1_finding_1_`.
//!
//! The rules of the test cases hold for every module:
//!
//! - The tests call `pero-workflow` in process, on texts that the test source holds or builds.
//!   No test starts a process, reads a clock, sleeps, opens a file or a network connection, or
//!   uses the harness of 020. No test measures time: that a large file ends at all is the test.
//! - A `Workflow` value comes from `pero_workflow::parse` on a text and never from a struct
//!   literal of a contract type.
//! - A list of faults is compared in full: the `Display` texts in order and, where the case
//!   gives them, the values with `assert_eq!`. No test matches on `ValidationError` without a
//!   `_` arm, and none counts its variants.
//! - No file whose list of faults is compared holds a `schedule` block: task 102 adds the
//!   faults of `schedule` later and changes no file of this folder (specification, X3).
//! - Every file goes through `support::faults_of` or `support::checked`. They call `validate`
//!   and `check_bytes` twice and compare the results (G1), hold what `check_bytes` says against
//!   the list of `validate` (F1 to F3), and hold every fault against the message rules
//!   (`support::check_fault`: M2 to M6, G4 and the key of the specification, section 4).

mod blank;
mod cycles;
mod file_check;
mod general;
mod lists;
mod names;
mod needs;
mod nul;
mod order;
mod params;
mod review;
mod steps;
mod support;
mod timeouts;
mod values;
