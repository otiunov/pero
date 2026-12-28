//! Acceptance tests of task 015-contracts-log, written from
//! `tasks/015-contracts-log/spec.md` and `test-cases.md`.
//!
//! The number in a test name is the number of the test case it covers. The
//! tests need no async runtime, no clock and no files: the module under test
//! works on bytes in memory.

mod decode;
mod encode;
mod files;
mod general;
mod header;
mod json;
mod map;
mod position;
mod schemas;
mod skeleton;
mod stream;
mod support;
