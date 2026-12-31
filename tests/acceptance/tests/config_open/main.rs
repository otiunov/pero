//! Acceptance tests of task 136-config-open, written from `tasks/136-config-open/spec.md` and
//! `test-cases.md`: the two reads of the crate `pero-config` that open a file, the private
//! read of a secrets file behind `EnvFileSecrets` and `WorkflowFile::read`. Both resolve the
//! symbolic links of their path themselves and never ask the system to follow one, open the
//! file with `pero_platform::open_regular`, and take the kind, the owner, the mode, the size
//! and the bytes from that one opened file; a secrets file must belong to the user that the
//! daemon runs as (`SecretsError::ForeignOwner`).
//!
//! The number in a test name is the number of the test case it covers. Every case of kind A
//! has one test: the cases 1 to 18, 20 to 23 and 30 to 38. A case with several parts is one
//! test that walks its parts and names the failing part in its message. The other cases are
//! unit tests of the crate, points of the code review, commands of the integration tester and
//! the pull request check.
//!
//! The rules T1 to T7 of the specification (section 6) hold for every module:
//!
//! - The tests call `pero-config` in process, on temporary folders that they make
//!   themselves, without a clock, without a runtime and without the network. None starts
//!   `pero`; of the harness they use one function, `wait_for`. Every call of the provider is
//!   one poll of its future, through `support::ready` (S7).
//! - Every test works in a new `tempfile::tempdir()`, and every part and every round that
//!   says “new” has one of its own. Outside it a test names `/bin/sh` and `/dev/null`: it
//!   gives them to the functions under test, and it asks `std` for the owner, the mode and
//!   the bytes of `/bin/sh` to know what to expect. On Linux the support of the swap cases
//!   reads, once in a run of the target, `/proc/sys/kernel/osrelease` and
//!   `/proc/self/mountinfo` for one line of its output; no verdict depends on that line (T1).
//! - No value is a real secret: every one is plainly made up, such as `made-up-one`.
//! - No test sleeps, reads the time or asserts how long something took. A call whose path
//!   names or may name a named pipe runs on a thread that is never joined, and the test waits
//!   with `pero_acceptance::wait_for`, whose watchdog only ends a failing test (T1, T2).
//! - The only processes that a test starts are `mkfifo`, which ends at once, and, in case 17
//!   on macOS, `chmod`. A named pipe is opened by a test in two cases only, 8 and 15, by
//!   threads that wait for a reader and by the control at the end of the case
//!   (`support::pipe`). No test sends a signal.
//! - Both systems run every case, and no case expects different answers of them. Two things
//!   depend on the system, as `pero_platform::Platform::current()` names it: the number of
//!   rounds of a swap case, and one command of case 17. The acceptance crate has no
//!   `cfg(target_os)` and no `unsafe` (T3).
//! - A swap case, 20 to 23 and 30 to 38, names two answers, and any other answer fails it at
//!   once, with the answer and the number of the call. **Such a failure names an answer: it
//!   is never flaky and is never run again.** The swap cases take turns: one lock lets one of
//!   them run at a time. Each writes one line of numbers directly to standard error, also
//!   when it passes (T4; `support::swap`).
//! - A case that depends on who runs it gives its verdict for an ordinary user. As the user
//!   id 0 it writes one line directly to `std::io::stderr()`, `config_open: case N, run as
//!   the user id 0, did not check: <what>`, and then checks what its row names for that user
//!   (T7): the cases 2, 3, 4, 6, 17 and 18.
//! - A case that cannot establish what it needs fails with a message that names what is
//!   missing: `mkfifo` or `chmod` that cannot be run, a volume that does not keep a mode
//!   (every mode is read back after it was set), a `/bin/sh` without a permission for others,
//!   a link on macOS that an ordinary user can still read after its mode was taken away. One
//!   case may end as passed without a verdict, and only by the rule of its convention: a pipe
//!   case, 8 or 15, whose witness pipe was opened by another program writes `config_open:
//!   case N did not run: …` directly to `std::io::stderr()`.
//! - A test that takes a permission away keeps the result, gives the mode back through a
//!   guard that also runs when the test fails, and only then checks the result.
//! - A test names the variant of an error that it expects and treats every other result as a
//!   failure with a wildcard arm; no test matches an error enum of the crate exhaustively. Of
//!   the source of a `Read` it compares `kind()`, and the text only for the errors that the
//!   crate builds itself (specification, section 4).
//! - No test reads or changes the environment or the current directory of its process.

mod owner;
mod refusals;
mod secrets;
mod support;
mod swapped;
mod workflow;
