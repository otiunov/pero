//! Acceptance tests of task 110-state-runs, written from `tasks/110-state-runs/spec.md` and
//! `test-cases.md`: the interface for the state of runs, `pero_state::RunStore`, and its file
//! implementation, `pero_state::FileStore`.
//!
//! The number in a test name is the number of the test case it covers. The cases of kind A
//! are 1 to 5, 9 to 31, 34 to 49, 51 to 75 and 77 to 83; the others are unit tests of the
//! crate, commands of the integration tester and points of the code review.
//!
//! The rules of the test cases hold for every module:
//!
//! - The tests call `pero-state` in process. No test starts a process, uses a `Sandbox`,
//!   sends a signal, reads a clock, sleeps or opens a network connection. Every time in a
//!   document is a value that the test wrote down.
//! - Every test works in a `tempfile::tempdir()` of its own, whose path is resolved once, and
//!   builds its stores over the folder `data` in it, which does not exist when the test starts.
//! - Every call of a waiting method goes through `support::ready`, which polls the future
//!   once and fails the test when it is not ready. Only case 4 runs on a runtime.
//! - A state that the store never produces is built by hand, with `std::fs`. No test changes
//!   permissions, so every test behaves the same for root.
//! - Where the operating system names the cause of a failure, a test compares the variant and
//!   the path of the error and never the text or the kind of the cause.

mod active;
mod creating;
mod data_root;
mod places;
mod reading;
mod run_state;
mod skeleton;
mod step_state;
mod support;
mod taking;
