//! Acceptance tests of task 135-config-secrets-open, written from
//! `tasks/135-config-secrets-open/spec.md` and `test-cases.md`: the function
//! `pero_platform::open_regular`, an open for reading that never waits and hands out only a
//! regular file, with its mode, its owner and its size taken from the opened handle, and its
//! types `OpenedFile`, `LastLink`, `EntryKind` and `OpenError`.
//!
//! The number in a test name is the number of the test case it covers. Every case of kind A
//! has one test: the cases 1 to 26, 43 and 44. A case with several parts is one test that walks
//! its parts and names the failing part in its message. The other cases are unit tests of the
//! crate, points of the code review, commands of the integration tester and the pull request
//! check. Two tests more are the cases 58 and 59 of
//! `tasks/026-platform-open-swap-answer/test-cases.md`: they give built values to the support
//! of the swap cases, do not call the function under test and open nothing. One more is case
//! 61 of `tasks/034-platform-open-macos-26/test-cases.md`: it gives built values to the judge
//! of the answer of macOS, does not call the function under test, and asks the system only
//! for two errors in a temporary folder.
//!
//! The rules T1 to T7 of the specification (section 7) hold for every module:
//!
//! - Every test works in a new `tempfile::tempdir()`, whose path is used as it is, and
//!   creates nothing outside it. Outside it a test opens `/dev/null` (the cases 13 and 16)
//!   and `/bin/sh` (case 6) for reading, through the function under test, and reads no byte
//!   of either. No test names `/dev/zero`, `/dev/random`, a terminal or a file of a user, and
//!   no path comes from an argument, from the environment or from the current directory.
//!   Case 26 only reads the source text of the crate. On Linux the support of the swap cases
//!   reads, once in a run of the target, what the system says of itself in
//!   `/proc/sys/kernel/osrelease` and `/proc/self/mountinfo`, and resolves the links in the
//!   path of one folder of a round, for one line of its output; no verdict depends on that
//!   line (T1).
//! - No test opens a named pipe itself or writes to one. A named pipe is made with the
//!   command `mkfifo`, which ends at once; no other process is started, and no test sends a
//!   signal (T2).
//! - No test sleeps, reads the time or asserts how long something took. A call whose path
//!   names or may name a named pipe runs on a thread that is never joined, and the test waits
//!   through `pero_acceptance::wait_for`, whose watchdog only ends a failing test: the calls
//!   on a pipe in the cases 10, 11 and 16 through `support::threaded`, and the reader of the
//!   swap in the cases 24, 25, 43 and 44 (T3).
//! - Both systems run every case, and no case expects different things of them, with one
//!   exception that the tasks 026 and 034 made: the cases 24 and 25 allow one answer more on
//!   Linux and another one more on macOS, and a swap case is more rounds on Linux. The
//!   acceptance crate has no `cfg(target_os)` and no `unsafe`; a test that must know the
//!   system asks `pero_platform::Platform::current()` (T4).
//! - A case that cannot establish what it needs fails with a message that names what is
//!   missing: `mkfifo` that cannot be run, a volume that does not keep a mode (every mode is
//!   read back after it was set), a `/bin/sh` that does not belong to the user 0, a hard link
//!   that cannot be made. The cases 6, 11, 12 (b), 22 and 23 give their verdict only for an
//!   ordinary user, which is every user id but 0. As the user id 0 such a case writes one
//!   line directly to `std::io::stderr()`, `platform_open: case N, run as the user id 0, did
//!   not check: <what>`, and then checks what its row names for that user; it does not end
//!   early. A user id 0 without the usual rights of that user fails the cases 22 and 23 (T5).
//! - A test that takes a permission away keeps the result, gives the mode back through a
//!   guard that also runs when the test fails, and only then checks the result (T6).
//! - A test names the variant it expects and treats every other result as a failure. Of an
//!   `Io` it compares the path, byte for byte, and `source.kind()`, never the text of the
//!   system; the cases 18 and 43 compare the number of the system with one that the test
//!   learned from the system itself (T7).
//!
//! The cases 24, 25, 43 and 44 give a name to one of two entries in turn while they call; their
//! round is in `support::swap`, with what is written there on the word of design review 2.
//! They catch a fault by number, so a wrong function fails them now and then and not always:
//! a failure that names an answer is a fault of the function, or a wrong expectation of the
//! case, and never a flaky test. Only a failure by the watchdog whose output shows all
//! numbers still rising may be rerun.

mod interface;
mod kinds;
mod links;
mod refused;
mod regular;
mod source;
mod support;
mod swapped;
