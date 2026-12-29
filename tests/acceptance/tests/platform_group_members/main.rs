//! Acceptance tests of task 017-platform-group-members, written from
//! `tasks/017-platform-group-members/spec.md` and `test-cases.md`: the function
//! `pero_platform::process_group_has_members`, which tells whether a process group still has a
//! member that has not ended, and its error type `ProcessGroupError`.
//!
//! The number in a test name is the number of the test case it covers. The cases of kind A are
//! 1 to 14; the others are unit tests of the crate, points of the code review and commands of
//! the integration tester. One test is no case: `leaver::helper_of_case_07_…` is the process
//! that case 7 starts from this executable, and it does nothing unless its marker variable is
//! set.
//!
//! **Process safety.** Section 6 of the specification (Y1 to Y11) binds every module here, and
//! a breach is a P0 finding:
//!
//! - No test sends a signal, by any means: none calls `pero_platform::send_signal`,
//!   `Child::kill` or `Child::start_kill`, and no test and no command of a test runs a program
//!   that signals (Y1). The function under test only reads.
//! - A test looks only at the group of a child that it started, at the group of the test
//!   process itself (case 8), at a group whose id one of its children printed (case 7), and at
//!   2 147 483 647 (Y3). Never group 1, and never an id that was computed.
//! - Everything a test starts ends by itself (Y4): every process waits for the end of a pipe
//!   whose only writing end the test holds, or ends at once. It ends when the test lets go of
//!   the pipe, and when the test process dies in any way. The one exception is the chain of
//!   case 10, which waits on no pipe and ends after 300 short processes. A test that fails
//!   drops its handles, which ends every pipe; it signals nothing and collects nothing.
//! - Every process is started through `support::start` or `support::output`, which hold one
//!   lock for the time of the start (Y5), so that no process inherits the writing end of a pipe
//!   that belongs to another test.
//! - A test waits only for an event, through `pero_acceptance::wait_for`, whose watchdog only
//!   ends a failing test (Y7): a line of a child, the end of its output, a process that
//!   `process_start` no longer shows as running, an answer of the function under test. No test
//!   sleeps, reads the time or asserts how long something took. A line of a child is read by a
//!   thread of `support` and never with a blocking read of a test, and `Child::wait` is called
//!   only after `support::ended` has returned for that child.
//! - Every process that a test starts carries a name that begins with `pero-017-` in its
//!   command line, except `ps` and the copy of this executable that case 7 starts. After a run,
//!   `pgrep -fl pero-017` and `pgrep -fl platform_group_members` find nothing (Y11). A process
//!   that is left is not signalled: a person ends it.
//!
//! **A case that cannot run fails.** A case that cannot establish what it needs fails with a
//! message that names what is missing (specification, section 7). Two cases may report and
//! pass, through `support::report`, which writes its line to standard error directly: case 12
//! on both systems, when the system refuses the join, and case 11 on macOS only, when `python3`
//! cannot be started or ends without its line.
//!
//! The acceptance crate uses no `cfg(target_os)` and no `unsafe`: case 11, the one case that
//! expects different things of the two systems, branches on `Platform::current()`.

mod chain;
mod groups;
mod interface;
mod leaver;
mod source;
mod support;
mod threads;
