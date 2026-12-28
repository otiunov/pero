//! Acceptance tests of task 016-contracts-api-workflows-daemon, written from
//! `tasks/016-contracts-api-workflows-daemon/spec.md` and `test-cases.md`.
//!
//! The number in a test name is the number of the test case it covers. The tests need no
//! async runtime, no clock and no file: the module under test works on values and bytes in
//! memory, and a future of a test backend is polled once.
//!
//! The cases of kind B, 174 to 204, have no test here: they are cases for a backend, which
//! tasks 150 and 222 write as tests.

mod answers;
mod backend;
mod check;
mod commands;
mod daemon;
mod examples;
mod forms;
mod general;
mod long_lists;
mod requests;
mod schemas;
mod skeleton;
mod support;
mod views;
