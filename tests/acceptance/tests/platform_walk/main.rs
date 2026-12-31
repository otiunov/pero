//! Acceptance tests of task 028-platform-link-walk, written from
//! `tasks/028-platform-link-walk/spec.md` and `test-cases.md`: `open_walked` and `walk_path`
//! of the crate `pero-platform` resolve the symbolic links of a path themselves, each through
//! a handle on the link, and never ask the system to follow one. A call is at most two
//! attempts. While a link on the path is replaced by a rename, a call answers for the old
//! target or for the new one, and never for a file that the path named at no moment.
//!
//! The number in a test name is the number of the test case it covers. Every case of kind A
//! has one test: the fixed cases 1 to 15 and the swap cases 20 to 28. A case with several
//! parts is one test that walks its parts and names the failing part in its message. The
//! other cases are unit tests of the crate, points of the code review, commands of the
//! integration tester and the checks on the pull request.
//!
//! - `at_rest`: the cases 1, 2, 6 and 12, paths that nobody changes during a call, and that
//!   nothing is kept from one call to the next.
//! - `bounds`: the cases 3 and 4, the 40 links of one walk, a circle, and the paths that are
//!   refused before or without a walk.
//! - `kinds`: the cases 5 and 15, what is not a regular file, the messages and the bounds of
//!   the types.
//! - `permissions`: the cases 7, 8, 9, 13 and 14, a folder that may not be searched, a sticky
//!   folder that every user may write, a link that may not be read, a link of another user,
//!   and a mount with `nosymfollow`.
//! - `texts`: the cases 10 and 11, a link text that is not UTF-8 and the empty text.
//! - `swapped`: the cases 20 to 28, calls while an entry of the path is replaced.
//!
//! The rules T1 to T5 of the specification (section 7) hold for every module:
//!
//! - The tests call `pero_platform::open_walked` and `pero_platform::walk_path` in process,
//!   on temporary folders that they make themselves, without a clock, without a runtime and
//!   without the network. None starts `pero`; of the harness they use one function,
//!   `wait_for`.
//! - Every test works in a new `tempfile::tempdir()`, and every part and every round that
//!   says “new” has one of its own. Outside it, case 5 names `/dev/null`, case 6 names `/`,
//!   case 24 on macOS builds a second path of its own folder below `/System/Volumes/Data`,
//!   case 13 reads the folder that `PERO_TEST_FOREIGN_LINKS` names, and case 14 works in a new
//!   folder of its own below the folder that `PERO_TEST_NOSYMFOLLOW` names, which it removes
//!   itself. On Linux the cases 14 and 24 and the support of the swap cases read
//!   `/proc/self/mountinfo`. For one line of its output the support reads once in a run
//!   `/proc/sys/kernel/osrelease` on Linux and
//!   `/System/Library/CoreServices/SystemVersion.plist` on macOS; no verdict depends on that
//!   line.
//! - No value in a test is a secret.
//! - No test sleeps, reads the time or asserts how long something took. A test waits only
//!   with `pero_acceptance::wait_for`, whose watchdog only ends a failing test (T1).
//! - The processes that a test starts are `mkfifo` in case 5 and `chmod` in case 9 on macOS,
//!   through `std::process::Command`; each must succeed. No test opens a named pipe, and no
//!   test sends a signal.
//! - Both systems run every case. What depends on the system is asked of
//!   `pero_platform::Platform::current()`: the number of rounds of a swap case, the line of
//!   the system, the candidates for a second path of a folder, and that case 9 has nothing to
//!   show on Linux. The acceptance crate has no `cfg(target_os)` and no `unsafe` (T2).
//! - A case that cannot show its behaviour where it runs writes
//!   `platform_walk: case N did not run: <reason>` directly to `std::io::stderr()`, with
//!   `writeln!` and not with `eprintln!`, and returns. A case that can show a part writes
//!   `platform_walk: case N did not check: <what>` in the same way and goes on. The reasons
//!   are those that the rows of `test-cases.md` name, and no other (T3): the cases 9, 11, 13,
//!   14, 23 and 24 may not run, and case 10 may not check a part.
//! - A swap case, 20 to 28, names its allowed answers, and any other answer fails it at once,
//!   with the answer and the number of the call. **Such a failure names an answer: it is
//!   never flaky and is never run again** (T4). No swap case passes by counting nothing: a
//!   round ends only on its floors and when the swap was seen. The cases 20 to 22, 25 and 28
//!   allow two answers and no refusal; the cases 23 and 24 allow `Changed` as a third answer;
//!   the cases 26 and 27 have a paced swapper and allow two answers (T5). The swap cases take
//!   turns: one lock lets one of them run at a time. Each writes one line of numbers directly
//!   to standard error, also when it passes, and the one that runs first writes the line of
//!   the system (`support::swap`).
//! - A case that depends on who runs it gives its verdict for an ordinary user. Where it
//!   finds that it cannot check what it is for, it writes one line directly to
//!   `std::io::stderr()`, `platform_walk: case N, run as the user id 0, did not check:
//!   <what>`, and then checks what its row names for that user: the cases 7 and 9.
//! - Two variables of the environment are read, each by one case alone:
//!   `PERO_TEST_FOREIGN_LINKS` by case 13 and `PERO_TEST_NOSYMFOLLOW` by case 14. A variable
//!   that is set to the empty text counts as not set. With its variable set, case 14 must
//!   run: it fails when the variable does not name what it promises, and never writes that it
//!   did not run (T7). No test changes the environment or the current directory of its
//!   process.
//! - A test that takes a permission away keeps the result, gives the mode back through a
//!   guard that also runs when the test fails, and only then checks the result.
//! - A test names the variant of an error that it expects and treats every other result as a
//!   failure with a wildcard arm; no test matches an error enum of the crate exhaustively. Of
//!   the source of an `Io` it compares `kind()`, never the text of the system. In every error
//!   that a case expects, the field `path` is checked to be the text that the call was given,
//!   byte for byte.
//! - Case 10 follows finding F20 of `design-review-2.md`: in its branch “the file could not
//!   be made”, a test's own read that fails with the kind `InvalidInput` makes `Changed` the
//!   expected answer of both calls (specification, G1, point 12).

mod at_rest;
mod bounds;
mod kinds;
mod permissions;
mod support;
mod swapped;
mod texts;
