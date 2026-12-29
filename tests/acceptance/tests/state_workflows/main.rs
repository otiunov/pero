//! Acceptance tests of task 111-state-workflows, written from
//! `tasks/111-state-workflows/spec.md` and `test-cases.md`: the interface for what the daemon
//! keeps per workflow, `pero_state::WorkflowStore`, and its implementation for
//! `pero_state::FileStore`.
//!
//! The number in a test name is the number of the test case it covers; a letter after it is
//! the part of the case, and a test that covers one of several states of a case says which in
//! its name. The cases of kind A are 1 to 28, 36 to 39, 41 to 59 and 68 to 77; the others are
//! unit tests of the crate, commands of the integration tester and points of the code review.
//!
//! The rules of the test cases hold for every module:
//!
//! - The tests call `pero-state` in process. No test starts a process, uses a `Sandbox`,
//!   sends a signal, reads a clock, sleeps or opens a network connection. Every time in a
//!   document is a value that the test wrote down.
//! - Every test works in a `tempfile::tempdir()` of its own, whose path is resolved once, and
//!   builds its stores over the folder `data` in it, which does not exist when the test starts.
//! - Every call of a method of `WorkflowStore` goes through `support::ready`, which polls the
//!   future once and fails the test when it is not ready. Only case 1 runs on a runtime.
//! - A state that the store never produces is built by hand, with `std::fs`. No test changes
//!   permissions, so every test behaves the same for root. A storage failure is provoked by a
//!   file where a folder must be or a folder where a file must be, and one write alone by a
//!   folder at its temporary name.
//! - Where the operating system or the reader of a document names the cause of a failure, a
//!   test compares the variant and the path of the error and never the text or the kind of
//!   the cause.

mod accepting;
mod audit;
mod crash;
mod damaged;
mod interface;
mod reading;
mod removing;
mod scenes;
mod small_documents;
mod support;
