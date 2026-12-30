//! Acceptance tests of task 113-state-prune, written from `tasks/113-state-prune/spec.md` and
//! `test-cases.md`: the interface for the cleanup, `pero_state::PruneStore`, and its
//! implementation for `pero_state::FileStore`.
//!
//! The number in a test name is the number of the test case it covers. The cases of kind A
//! are 1 to 55, 85 and 86; the others are unit tests of the crate, commands of the
//! integration tester and points of the code review. Every case has one test, but for the
//! cases that the test cases themselves divide into several tests: 15 and 53 (two each), 22
//! and 32 (five each, on the same five start states), 23 (two), 44 (three) and 50 (four).
//! Their tests carry the letter of their part.
//!
//! These tests let the product remove files. The rules of section 6 of the specification,
//! T1 to T6, hold for every module:
//!
//! - Every test removes, and lets the product remove, only inside a temporary folder that
//!   the same test made with `tempfile::tempdir()`. Every store is built by `support::Tmp`
//!   over the folder `data` of that temporary folder, after `Tmp::store` has compared the
//!   canonical path of the folder that holds the data root with the canonical path of the
//!   temporary folder it holds.
//! - No path comes from an argument, an environment variable or the working directory, and
//!   none is built from a home folder, from the root of the file system, from the repository
//!   or from a build folder.
//! - A link “beside the data root” leads into `support::Out`, a second temporary folder of
//!   the same test. Its picture, every path with its kind, the bytes of a file and the text
//!   of a link, is taken before the call and compared after it.
//! - No test sends a signal, starts a process, reads a clock, sleeps or opens a network
//!   connection. Every time is an argument: the ages come from the `Timestamp` that a test
//!   passes and from the run ids in the names.
//! - The one test that changes a mode, case 36, changes it on a folder inside its own
//!   temporary folder and holds a guard that sets the mode back when it is dropped, also
//!   when the test fails. Run as the user root the case fails; nothing of this loop runs as
//!   root.
//! - Nothing is deleted by a command or a script: a temporary folder is removed by the
//!   `TempDir` that made it.
//!
//! How the tests call and compare:
//!
//! - A call of a store method outside a runtime goes through `support::ready`, which polls
//!   the future once and fails the test when it is not ready. The cases 2 and 55 run under
//!   `#[tokio::test(flavor = "local")]`; their calls “outside a runtime” are made on a thread
//!   of the test that no runtime has entered (`support::outside_runtime`), which is joined
//!   before the test goes on.
//! - A state is built through `RunStore` where the store can make it, and by hand, with
//!   `std::fs`, where only a crash, a person or a second process can leave it.
//! - “Unchanged” compares `pero_acceptance::tree` of the temporary folder before and after,
//!   and beside it the kind of every entry, the permission bits and the text of every link.
//! - Two weights are compared in `bytes` and `entries`. `on_disk` is compared by case 85
//!   alone, on files that the test synced; of every weight that a store method answers, the
//!   helpers assert that `on_disk` is a multiple of 512.
//! - Where the operating system names the cause of a failure, a test compares the variant and
//!   the paths of the error and never the text or the kind of the cause.

mod interface;
mod logs;
mod oldest;
mod removing;
mod scenes;
mod size;
mod standing;
mod support;
mod sweeping;
