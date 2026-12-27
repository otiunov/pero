//! Acceptance tests of task 010-contracts-foundation, written from
//! `tasks/010-contracts-foundation/spec.md` and `test-cases.md`.
//!
//! The number in a test name is the number of the test case it covers. The
//! tests need no async runtime: a future is polled by hand, with a waker that
//! counts its wake-ups.

mod clock;
mod content_hash;
mod duration;
mod format_version;
mod interval;
mod names;
mod no_panic;
mod run_id;
mod skeleton;
mod support;
mod timestamp;
mod workspace;
