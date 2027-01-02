//! Acceptance tests of task 303-daemon-run-queries, written from
//! `tasks/303-daemon-run-queries/spec.md` and `test-cases.md`: the run queries of the daemon,
//! `pero_api::queries::RunQueries`, which serve `run_list`, `run_show` and `run_log` over a
//! state store, an authenticator and an authorizer.
//!
//! The number in a test name is the number of the test case it covers. The cases of kind A
//! are 1 to 57; the others are unit tests of the crate, points of the code review and a
//! command of the integration tester. A case that needs an error of a runtime has a second
//! function, whose name ends with `on_a_runtime`. A case with several requests is a table,
//! and the message of a failure names the row.
//!
//! The rules of the test cases hold for every module:
//!
//! - The tests call the value in process, through `Handle::handle`. No test starts a
//!   process, opens a socket, reads a clock, sleeps or uses the network. The value takes no
//!   clock; the stub of the cases 49 to 52 and 57 gets a `ManualClock` that no case moves.
//! - The target takes no file of another target. Every helper is in `support.rs` of this
//!   folder; the library of the acceptance crate gives `pero_acceptance::tree` and nothing
//!   else.
//! - A file-store case works in a `tempfile::tempdir()` of its own, whose path is resolved
//!   once, over the folder `data` in it, which does not exist when the test starts. Runs are
//!   made through `RunStore` of the one store value of the case; a log is written by hand at
//!   `AttemptFiles::log_file` with the encoders of `pero_contracts::step_log`; damage is
//!   made by hand with `std::fs`.
//! - A scripted-store case stages what the store returns and compares the calls that the
//!   value made. A call that nothing was staged for fails the test, and so does every method
//!   of the store that the specification does not give the value (G3).
//! - A plain test calls `handle` through `support::ready`, which polls the future once and
//!   fails the test when it is not ready (G5). A test on a runtime is
//!   `#[tokio::test(flavor = "local")]` and awaits; it waits for nothing but the answer.
//! - Every error answer of the value goes through `support::checked` (G7, G8), and the
//!   records of a call are those that the one listener of the target heard on the thread of
//!   the case, at every level.

mod caller;
mod general;
mod list;
mod log;
mod records;
mod runtime;
mod show;
mod support;
mod twin;
