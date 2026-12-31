//! Acceptance tests of task 221-apply-versions, written from
//! `tasks/221-apply-versions/spec.md` and `test-cases.md` (design iteration 2): the daemon's
//! side of `workflow_apply` and of `workflow_delete`, `apply_workflow` and `delete_workflow`
//! of the crate `pero-preflight`, with `TargetSpace` and the two error types.
//!
//! The number in a test name is the number of the test case it covers. Every case of kind A
//! has one test: the cases 1 to 50, 53 to 67, 69 to 99 and 110, 97 cases. A case with
//! several parts or several starts is one test that walks them and names the failing part
//! in its message. Case 65 is the one exception, with two tests, 98 in all: its part (a)
//! needs a runtime of its own with a held blocking pool, and its part (b) the runtime of
//! every other case.
//!
//! The rules of the test cases hold for every module:
//!
//! - The tests call `pero-preflight` in process. No test starts `pero` or any other
//!   process, sends a signal, opens a network connection, sleeps, reads the system time or
//!   reads the environment of its process. Time comes from `pero_contracts::ManualClock`,
//!   or from `COUNT` of `support`, which counts the calls of `now` over such a clock.
//! - Every test works in a `tempfile::tempdir()` of its own, `TMP`, whose path is resolved
//!   once. `APPS` is the empty folder `TMP/apps`, and `DATA` is `TMP/data`, which the test
//!   does not create. The paths outside `TMP` that a function under test is asked about are
//!   the two folders of the `PATH` of `DEV`, `/usr/bin` and `/bin`, and `/nonexistent-221`
//!   (case 42); nothing is created outside `TMP`. `/x`, `/d`, `/srv/src` and the home
//!   folders of the cases are texts that nothing looks at.
//! - A call *changes nothing* when `pero_acceptance::tree(DATA)` is equal before and after
//!   it, and for a `DATA` that does not exist, when it still does not exist.
//! - `REC` of `support` is the recording store: it notes the name of the method of every
//!   call, with the poll number, and passes the call on to the `FileStore`. A removal or a
//!   read that fails is made by `REC` with a failing method and never by the file system, so
//!   no expected value is what a system call answers to one user and not to another. Every
//!   case runs the same for every user, and none has a condition under which it does not
//!   run.
//! - Where a case speaks of polls it makes or counts them itself (`Rec::counted`,
//!   `support::poll_by_hand`, `support::polled`). A case compares what `test-cases.md`
//!   compares, that the calls of one action have one poll number, and never the number that
//!   a run shows.
//! - The cases 43 to 45 and 65 (a) build a runtime of their own with a blocking pool of one
//!   thread (`support::own_runtime`) and hold that thread with a closure that waits on a
//!   channel of the case (`support::hold_pool`). Every other async case is
//!   `#[tokio::test(flavor = "local")]`.
//! - The test target installs one listener of the `log` facade, once, with the level
//!   `Trace` (`support::listen`). The records of a case are those that were written on the
//!   thread of the case or whose text holds `TMP`.
//! - The two programs that the cases name are never started: `only-here-221` is a file that
//!   case 49 creates with the mode `0o755`, and `not-here-221` is in no folder of
//!   `/usr/bin:/bin`. `echo` is a word of the shell, which layer 2 never looks up.
//! - The text that the system or a JSON reader writes as the cause of an error is never
//!   compared.

mod accepted;
mod check;
mod damaged;
mod delete;
mod errors;
mod front;
mod leftovers;
mod log_records;
mod store_calls;
mod support;
mod surface;
