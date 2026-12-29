//! Acceptance tests of task 112-state-logs, written from `tasks/112-state-logs/spec.md` and
//! `test-cases.md`: the interface for step logs, `pero_state::LogStore`, and its
//! implementation for `pero_state::FileStore`.
//!
//! The number in a test name is the number of the test case it covers. The cases of kind A
//! are 1 to 66; the others are unit tests of the crate, points of the code review and
//! commands of the integration tester. Every case has one test; case 26 has two, because its
//! part (d), the named pipe, makes its calls on a thread of its own. A case with several
//! requests is a table, and the message of a failure names the case and the request.
//!
//! Three things are in the tests on the word of design review 2, section 4: case 26 (d) is
//! written so that a store that opened the pipe fails the test and does not hang the target;
//! case 24 has a row (g); and case 48 has one more request, the note under a search text
//! that no line can hold.
//!
//! The rules of the test cases hold for every module:
//!
//! - The tests call `pero-state` in process. No test starts `pero`, uses a `Sandbox`, sends
//!   a signal, reads a clock, sleeps or opens a network connection. Every time in a document
//!   or in a log is a value that the test wrote down, and nothing of this task reads a time.
//!   The one process that a test starts is the command `mkfifo`, which ends at once, and the
//!   one wait is `pero_acceptance::wait_for` in case 26 (d), for the thread of the test's own
//!   process, with the watchdog that only ends a failing test.
//! - Every test works in a `tempfile::tempdir()` of its own, whose path is resolved once, and
//!   builds its stores over the folder `data` in it, which does not exist when the test starts.
//! - A call of `read_log` outside a runtime goes through `support::ready`, which polls the
//!   future once and fails the test when it is not ready (TH1). Case 65 runs under
//!   `#[tokio::test(flavor = "local")]` and awaits the call.
//! - A run and its step states are made through `RunStore`. A log is written by hand, with
//!   `std::fs`, at `AttemptFiles::log_file`, from the encoders of
//!   `pero_contracts::step_log`; case 51 writes it with `LogFile` and `LogEncoder` of
//!   `pero-wrapper`. No test changes permissions, so every test behaves the same for root.
//!   The links are symbolic links and the pipe is made with `mkfifo`, which Linux and macOS
//!   both have: no case runs on one system only.
//! - Every read through `Scene::read` compares everything below the temporary folder before
//!   and after the call (GA5). The reads of the cases 58 to 62, whose files have 64 MiB and
//!   more, leave that out.
//! - A result is compared as a whole `LogRead`: the entries with their positions, `next`,
//!   `more`, the attempt, `ended`, `cut` and `damaged`. An error is compared by its variant
//!   and its members; where the operating system or the reader of a document names the
//!   cause, the cause is never compared.

mod attempt;
mod damaged;
mod file;
mod forward;
mod general;
mod interface;
mod scan;
mod search;
mod support;
mod tail;
