//! Acceptance tests of task 114-state-history, written from
//! `tasks/114-state-history/spec.md` and `test-cases.md`: the interface for the run list,
//! `pero_state::HistoryStore`, and its implementation for `pero_state::FileStore`.
//!
//! The number in a test name is the number of the test case it covers. The cases of kind A
//! are 1 to 7, 9 to 40, 44 to 52, 55 to 62, 65, 76 to 78 and 80; the others are unit tests of
//! the crate, commands of the integration tester and points of the code review. Every case
//! has one test; case 2 has two, because one half of it runs outside a runtime and the other
//! on one.
//!
//! The rules of the test cases hold for every module:
//!
//! - The tests call `pero-state` in process. No test starts a process, uses a `Sandbox`,
//!   sends a signal, reads a clock, sleeps or opens a network connection. Every time in a
//!   document is a value that the test wrote down, and nothing of this task reads a time.
//! - Every test works in a `tempfile::tempdir()` of its own, whose path is resolved once, and
//!   builds its stores over the folder `data` in it, which does not exist when the test starts.
//! - A call of `list_runs` outside a runtime goes through `support::ready`, which polls the
//!   future once and fails the test when it is not ready (HG3). The second test of case 2 and
//!   the cases 76 to 78 run under `#[tokio::test(flavor = "local")]` and await the call,
//!   which is the wait for an event of the test's own process.
//! - A state is built through `RunStore` where the store can make it, and by hand, with
//!   `std::fs`, where only a crash, a person or a second process can leave it. No test changes
//!   permissions, so every test behaves the same for root. The links are symbolic links,
//!   which Linux and macOS both have; no test needs a name or a mode that one of the two
//!   refuses.
//! - Where the operating system or the reader of a document names the cause of a failure, a
//!   test compares the variant and the path of the error and never the text or the kind of
//!   the cause.
//! - A page is compared as a whole, through `support::shown`: the addresses of its runs,
//!   `next`, `cut`, the unlisted entries with their reasons and paths, and `foreign`.

mod active;
mod cut;
mod foreign;
mod interface;
mod messages;
mod paging;
mod scenes;
mod spaces;
mod summary;
mod support;
mod thread;
mod unlisted;
mod writers;
