//! Acceptance tests of task 137-config-scan-links, written from
//! `tasks/137-config-scan-links/spec.md` and `test-cases.md`: `scan_space` and
//! `resolve_workdir` of the crate `pero-config` read the symbolic links on their way
//! themselves and never ask the system to follow one. One call is at most two attempts; an
//! attempt has one text for every link and asks every link again at its end; a call whose two
//! attempts were both out of date is refused with a text of its own. While a link on the way
//! is replaced by a rename, a call gives the old state, the new state or that refusal, and
//! never a third thing.
//!
//! The number in a test name is the number of the test case it covers. Every case of kind A
//! has one test: the fixed cases 1 to 9 and the swap cases 20 to 30. A case with several
//! parts is one test that walks its parts and names the failing part in its message. The
//! other cases are unit tests of the crate, points of the code review, commands of the
//! integration tester and the pull request check.
//!
//! - `on_the_way`: the cases 1 and 4, links on the way of a scan and of a lookup, and that
//!   nothing is kept from one call to the next.
//! - `bounds`: the cases 2, 3 and 9, the 40 links of one way, links in a circle, and the
//!   10 000 links of one attempt.
//! - `permissions`: the cases 5 to 8, a sticky folder that every user may write, a link that
//!   may not be read, and folders that are closed.
//! - `swapped_scan`: the cases 20 to 26, a scan while a link on its way is replaced.
//! - `swapped_lookup`: the cases 27 to 29, a lookup while a link on its way is replaced.
//! - `swapped_secrets`: case 30, the secrets read of 136 while its link leads in turn to a
//!   file of the user and to a file of another user.
//!
//! The rules T1 to T9 of the specification (section 6) hold for every module:
//!
//! - The tests call `pero-config` in process, on temporary folders that they make
//!   themselves, without a clock, without a runtime and without the network. None starts
//!   `pero`; of the harness they use one function, `wait_for`.
//! - Every test works in a new `tempfile::tempdir()`, and every part and every round that
//!   says “new” has one of its own. Outside it, case 30 names `/bin/sh`: it gives it to the
//!   function under test as the target of a link, and it asks `std` for its owner and its
//!   mode to know what to expect. On Linux the support of the swap cases reads, once in a run
//!   of the target, `/proc/sys/kernel/osrelease` and `/proc/self/mountinfo` for one line of
//!   its output; no verdict depends on that line (T1).
//! - No value is a real secret: the one secret value of case 30 is plainly made up,
//!   `made-up-one`.
//! - No test sleeps, reads the time or asserts how long something took. A test waits only
//!   with `pero_acceptance::wait_for`, whose watchdog only ends a failing test (T1).
//! - The only process that a test starts is `chmod`, in case 6 on macOS. No test makes a
//!   named pipe, and no test sends a signal.
//! - Both systems run every case. Two things depend on the system, as
//!   `pero_platform::Platform::current()` names it: the number of rounds of a swap case, and
//!   the one command of case 6. The acceptance crate has no `cfg(target_os)` and no `unsafe`
//!   (T2).
//! - A swap case, 20 to 30, names its allowed answers, and any other answer fails it at once,
//!   with the answer and the number of the call. **Such a failure names an answer: it is
//!   never flaky and is never run again** (T3). No swap case passes by counting nothing: a
//!   round ends only on its floors and when the swap was seen (T4). The bound for an answer
//!   that is not allowed is zero (T5). A paced case, 25, 26 or 29, does not allow the refusal
//!   (T6). The swap cases take turns: one lock lets one of them run at a time (T8). Each
//!   writes one line of numbers directly to standard error, also when it passes
//!   (`support::swap`).
//! - A case that depends on who runs it gives its verdict for an ordinary user. Where it
//!   finds that it cannot check what it is for, it writes one line directly to
//!   `std::io::stderr()`, `config_links: case N, run as the user id 0, did not check: <what>`,
//!   and then checks what its row names for that user (T9): the cases 6, 7, 8 and 30.
//! - A case that cannot establish what it needs fails with a message that names what is
//!   missing: `chmod` that cannot be run, a volume that does not keep a mode (every mode is
//!   read back after it was set), a `/bin/sh` without a permission for others, a link on
//!   macOS that an ordinary user can still read after its mode was taken away.
//! - A test that takes a permission away keeps the result, gives the mode back through a
//!   guard that also runs when the test fails, and only then checks the result.
//! - A test names the variant of an error that it expects and treats every other result as a
//!   failure with a wildcard arm; no test matches an error enum of the crate exhaustively. Of
//!   the source of a `Read` it compares `kind()`, and the text only for the errors that the
//!   crate builds itself (specification, section 4.3).
//! - No test reads or changes the environment or the current directory of its process.

mod bounds;
mod on_the_way;
mod permissions;
mod support;
mod swapped_lookup;
mod swapped_scan;
mod swapped_secrets;
