//! Acceptance tests of task 032-contracts-run-source-root, written from
//! `tasks/032-contracts-run-source-root/spec.md` and `test-cases.md`: the optional member
//! `source_root` of `pero_contracts::state::RunContext`, the source root that a run started
//! with, declared last and left out when it is absent.
//!
//! The number in a test name is the number of the test case it covers. Every case of kind A
//! has one test: the cases 1 to 33. The cases 34 to 42 (kind C), 43 to 45 (kind U) and 46 to
//! 50 (kind R) are not here.
//!
//! The rules of the test cases and of the specification (section 14) hold for every module:
//!
//! - The target has one complete `RunContext` struct literal, in `examples::e1`. Every other
//!   context is built from it with `..`, and the stub is built only through its builders.
//! - Every text is copied from sections 4.2 and 6 of the specification and from “Values and
//!   texts” of the test cases, byte for byte, into `values`. A text that the specification
//!   describes by a rule is put together from those in `built`, never from what the code
//!   writes.
//! - No source file holds the raw character U+202E: T3 and the member of X3 are written with
//!   the escapes of section 6.
//! - Where a case names a number of bytes, it also compares the bytes: no case passes by
//!   counting.
//! - No case compares the message of an error: the specification fixes none.
//! - No test sleeps, takes time from the system, uses the network, moves a clock or starts a
//!   process. The cases 30 to 33 use one temporary folder each, made with
//!   `tempfile::tempdir()`; no other case needs a file or a folder. A future of the store is
//!   polled once (`support::ready`): a future that is not ready at its first poll fails the
//!   test, so none waits and none can hang.
//! - A case that cannot run fails: no test is skipped by a condition, and none is ignored.
//!
//! The helpers that this target shares with other targets are written again in `support`: no
//! file of another target is included.

mod answers;
mod built;
mod examples;
mod interface;
mod reading;
mod schemas;
mod store;
mod stub;
mod support;
mod values;
mod writing;
