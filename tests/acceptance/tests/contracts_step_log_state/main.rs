//! Acceptance tests of task 019-contracts-step-log-state, written from
//! `tasks/019-contracts-step-log-state/spec.md` and `test-cases.md`: the member `log_stop` of
//! the step result and the enum `LogStopCause`.
//!
//! The number in a test name is the number of the test case it covers. The tests need no
//! async runtime, no clock and no files.
//!
//! Three rules of the test cases hold for every module:
//!
//! - The target has one complete `StepResult` struct literal, in `examples.rs`. Every value
//!   is built through it, so a later member of the type changes one line here.
//! - No test has a `match` on `LogStopCause`: a value is compared with `==`, so a second
//!   cause changes no line here.
//! - No test gives an object in the place of the string of `log_stop` (statement V2).

mod examples;
mod reading;
mod schemas;
mod skeleton;
mod support;
mod values;
mod writing;
