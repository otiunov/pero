//! Acceptance tests of task 117-state-probe-files, written from
//! `tasks/117-state-probe-files/spec.md` and `test-cases.md`: the place in the data root for
//! a command that belongs to no run, `pero_state::CommandStore`, and its implementation for
//! `pero_state::FileStore`.
//!
//! The number in a test name is the number of the test case it covers. The cases of kind A
//! are 1 to 12, 14 to 33, 36 to 42 and 44 to 46; the others are unit tests of the crate,
//! points of the code review and commands of the integration tester. Every case has one
//! test, but for the cases that the test cases themselves divide into several tests, whose
//! tests carry the letter of their part: 3, 10, 11, 15, 16, 20, 22, 30, 31 and 32 (two each),
//! 9, 17, 23 and 40 (three each), 8 and 24 (four each).
//!
//! These tests let the product remove files. The rules of section 6 of the specification,
//! RT1 to RT6, hold for every module:
//!
//! - Every store is built by `support::Tmp` over the folder `data` of a temporary folder that
//!   the same test made with `tempfile::tempdir()`, after the canonical path of the folder
//!   that holds the data root was compared with the canonical path of that temporary folder.
//!   The first test of case 10 reaches its data root through a link, and checks that the link
//!   leads to a folder directly in the temporary folder. The cases 44 and 45 build their
//!   store over exactly the data root of their own `pero_acceptance::Sandbox`, which keeps
//!   its temporary folder to itself: there the check is that the folder above the data root
//!   is the folder above the apps root of that sandbox.
//! - No path comes from an argument, an environment variable or the working directory.
//! - A link “beside the data root” leads into `support::Out`, a second temporary folder of
//!   the same test. Its picture, every path with its kind, the bytes of a file and the text
//!   of a link, is taken before the call and compared after it.
//! - No test sends a signal, reads a clock, sleeps or opens a network connection. The cases
//!   44 and 45 start `pero wrapper` through the launcher of the harness, with a command that
//!   ends by itself at once, and wait for it with the wait of the harness; no other case
//!   starts a process.
//! - The one test that changes a mode so that the store is refused, case 33, changes it on a
//!   folder inside its own temporary folder and holds a guard that sets the mode back when it
//!   is dropped, also when the test fails. Run as the user root the case fails; nothing of
//!   this loop runs as root.
//! - Nothing is deleted by a command or a script: “by hand” is `std::fs` on a path below the
//!   temporary folder of the test, and a temporary folder is removed by the `TempDir` that
//!   made it.
//!
//! How the tests call and compare:
//!
//! - A call of a store method outside a runtime goes through `support::ready`, which polls
//!   the future once and fails the test when it is not ready. Case 2 runs under
//!   `#[tokio::test(flavor = "local")]`; its calls “through `ready`” of all five methods are
//!   made on a thread of the test that no runtime has entered (`support::outside_runtime`),
//!   because the read of a log is ready at its first poll only outside a runtime.
//! - “Unchanged” and “exactly X is gone” compare `pero_acceptance::tree` of the temporary
//!   folder before and after, and beside it a look with `symlink_metadata` at every entry:
//!   its kind, its permission bits and the text of a link, which `tree` does not tell apart.
//! - Where the operating system or `serde_json` names the cause of a failure, a test compares
//!   the variant and the paths of the error and never the text or the kind of the cause.

mod creating;
mod interface;
mod logs;
mod neighbours;
mod removing;
mod result;
mod support;
mod sweeping;
mod wrapper;
