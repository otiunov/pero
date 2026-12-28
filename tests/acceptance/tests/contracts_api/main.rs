//! Acceptance tests of task 013-contracts-api, written from
//! `tasks/013-contracts-api/spec.md` and `test-cases.md`.
//!
//! The number in a test name is the number of the test case it covers. The tests need no
//! async runtime and no clock: the module under test works on values and bytes in memory,
//! and a future of a test backend is polled once. Only cases 90 and 91 read files, two
//! files of the repository.

mod answers;
mod backend;
mod caller;
mod commands;
mod decode;
mod errors;
mod general;
mod log;
mod protocol;
mod requests;
mod schemas;
mod skeleton;
mod support;
mod views;
mod workspace;
