//! Acceptance tests of task 018-platform-mode-nofollow, written from
//! `tasks/018-platform-mode-nofollow/spec.md` and `test-cases.md`: the function
//! `pero_platform::set_socket_mode`, which sets the mode of a socket file and of nothing else
//! and never follows a symbolic link at the last component of its path, and its error
//! `pero_platform::SocketModeError`.
//!
//! The number in a test name is the number of the test case it covers. Every case of kind A
//! has one test: the cases 1 to 26 and 50. A case with several parts is one test that walks
//! its parts and names the failing part in its message. The other cases are unit tests of the
//! crate, points of the code review, commands of the integration tester and the pull request
//! check.
//!
//! The rules T1 to T12 of the specification (section 7) hold for every module:
//!
//! - No file of another target is changed, and the manifest of the acceptance crate is not
//!   changed either: Cargo finds the target by its folder (T1).
//! - Every test works in a new temporary folder of its own and changes no mode outside it.
//!   Outside it one case gives one path to the function under test: `/dev/null`, asked for the
//!   mode that it has (case 13), so that no answer could change it. The cases 22 and 25 only
//!   read source text of the crate. Case 26 reads the working directory and does not change
//!   it; no test of the target may, because all tests of a target share it (T2).
//! - The folder of a test has a short path, because the path of a socket is limited to about
//!   104 bytes: `support::temp` takes `tempfile::tempdir()` and, when its path is longer than
//!   80 bytes, a folder in `/tmp`, and fails when that is too long as well. The path is used
//!   as it is and is not made canonical (T3).
//! - No test sleeps, reads the time, sets a timeout of its own or asserts how long something
//!   took. The call of case 12, on a named pipe, and the reader of a swap run on a thread that
//!   is never joined, and the test waits with `pero_acceptance::wait_for`, whose watchdog
//!   only ends a failing test (T4).
//! - Both systems run every case with the same expectation. The three exceptions are the
//!   number of the error in case 20, which the test learns from the system; a third answer
//!   that a swap allows on macOS, and that case 50 waits for there; and the number of rounds
//!   of a swap. The acceptance crate has no `cfg(target_os)` and no `unsafe`; a test that
//!   must know the system asks `pero_platform::Platform::current()` (T5).
//! - A case that cannot establish what it needs fails with a message that names what is
//!   missing: a socket that cannot be bound, `mkfifo` that cannot be run, a volume that does
//!   not keep a mode (every mode is read back after it was set), a `/dev/null` that is no
//!   device. None is skipped, and none asks which kind of volume its folder is on. The cases
//!   6 and 19 give one verdict only for an ordinary user, which is every user id but 0. As
//!   the user id 0 such a case writes one line directly to `std::io::stderr()`,
//!   `platform_mode: case N, run as the user id 0, did not check: <what>`, and asserts
//!   nothing about that one answer. No test needs the user id 0 or a second user (T6).
//! - A test that takes a permission from a folder keeps the result of the call, gives the
//!   mode back through a guard that also runs when the test fails, and only then checks the
//!   result (T7).
//! - The only process that a test starts is the command `mkfifo`, which ends at once (T8).
//! - A test names the variant it expects and treats every other result as a failure. The
//!   path of an error is compared byte for byte with the path that was given. Of an `Io` the
//!   kind of the source is compared, never the text of the system; case 20 compares the
//!   number of the system with one that the test learned from the system itself.
//!
//! The cases 23, 24 and 50 give a name to one of two entries in turn while they call; their
//! round is in `support::swap` (T9 to T12). They catch a fault by number, so a wrong function
//! fails them now and then and not always. Each of them checks every answer and looks at the
//! file `v` after every call, on both systems: no case passes by counting (T12). A failure
//! that names an answer, a mode of the file `v` or a mode of the socket is a fault of the
//! function or a wrong expectation of the case: a finding, never a flaky test, and it is not
//! rerun. The one failure that may be rerun once, and is recorded, is a watchdog whose output
//! shows that a floor was not reached and that none of the counts which the round waits for
//! is zero (T11); the output of a failing round says which of these it is.

mod interface;
mod kinds;
mod links;
mod mode_bits;
mod relative;
mod socket;
mod source;
mod support;
mod swapped;
