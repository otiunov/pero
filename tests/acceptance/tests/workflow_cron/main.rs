//! Acceptance tests of task 102-workflow-cron, written from
//! `tasks/102-workflow-cron/spec.md` and `test-cases.md`: the cron dialect
//! (`pero_workflow::CronExpr`), the time zone of a schedule (`Zone`), the fire times and the
//! intervals (`Timetable`), and the two faults of `schedule` in `pero_workflow::validate`.
//!
//! The number in a test name is the number of the test case it covers. The cases of kind A are
//! 1 to 195, one test each: 195 tests.
//!
//! The tables of the specification, section 6, are copied into the modules `table_6_1` to
//! `table_6_6`, row for row, in the order and with the labels of the specification (`UTC-1`,
//! `WAW-1`, `PT1`, `DOC-1`). Every expected value is a literal of those tables or of the test
//! cases; no test computes one. The only moments that a test builds are those the
//! specification tells it to build: the rows “a to b: each m minutes after the one before” of a
//! window, and a moment one millisecond beside a written one.
//!
//! The rules of the test cases hold for every module:
//!
//! - The tests call `pero-workflow` in process, on texts that the test source holds or builds.
//!   No test starts a process, reads a clock, the zone of the machine or `TZ`, sets a variable
//!   of the environment, sleeps, opens a file or a network connection, or uses the harness of
//!   020. No test measures time: that a search ends at all is shown by its result.
//! - A moment is written in the text form of `Timestamp` and read with `str::parse`.
//! - The time zone database is the one of the system, reached only through the product. Every
//!   zone of a test is made by `support::zone`; a zone that the machine lacks fails the test
//!   with a text that names the zone and the package `tzdata`. No test skips, returns early or
//!   prints when it passes. Every expected moment outside `UTC` lies before 2026.
//! - No test names a type of `jiff` or of `croner`.
//! - A `Schedule` and a `Workflow` come from `pero_workflow::parse` on a text and never from a
//!   struct literal of a contract type. No test matches on `ValidationError` without a `_` arm.
//! - Every error that a case meets goes through “the check of an error” (`support::check_*`:
//!   M3, M4 and G6), and every file of the cases 177 to 194 through “the check of both
//!   functions” (`support::faults_of`: `validate` and `check_bytes`).
//! - On the word of design review 1, no test is written from the general sentences of F10 and
//!   R7 (finding 1) or from Z6; their cases are rows of the tables.

mod dialect;
mod intervals;
mod points;
mod support;
mod table_6_1;
mod table_6_2;
mod table_6_3;
mod table_6_4;
mod table_6_5;
mod table_6_6;
mod timetables;
mod validation;
mod windows;
mod zones;
