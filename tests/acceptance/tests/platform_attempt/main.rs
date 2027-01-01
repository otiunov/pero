//! Acceptance tests of task 033-platform-link-attempt, written from
//! `tasks/033-platform-link-attempt/spec.md` and `test-cases.md`: `pero_platform::WalkAttempt`
//! is one attempt to read many paths so that they are answered as they were together at one
//! moment. It walks texts and the entries of folders, reads every symbolic link itself, keeps a
//! record of each link, and says at its end whether every link that it read is still the link
//! under its walked path. An attempt that does not hold gives nothing.
//!
//! The number in a test name is the number of the test case it covers. Every case of kind A
//! has one test: the fixed cases 1 to 14 and the swap cases 20 to 26. A case with several
//! parts is one test that walks its parts and names the failing part in its message. The
//! other cases are unit tests of the crate, points of the code review, commands of the
//! integration tester and the run at the publish of the task.
//!
//! - `at_rest`: the cases 1 and 2, a walk of a text and what it gives, the texts that are
//!   refused and the errors that are answers.
//! - `places`: the cases 3, 4 and 14, the entry of a folder at a place, the count of links
//!   below a place, and a place of another attempt.
//! - `folders`: the cases 5 and 6, the listing of a folder and whether it may be entered.
//! - `end_check`: the cases 7 and 8, the end check of links that are held and of a link that
//!   is not.
//! - `two_paths`: the cases 9, 10 and 13, one link under two spellings and under a second path
//!   of its folder, among the first forty links of an attempt and after them.
//! - `bounds`: the cases 11 and 12, the bound of an attempt and ten thousand links in one.
//! - `swapped`: the cases 20 to 26, attempts while links are replaced.
//!
//! The rules T1 to T9 of the specification (section 7) hold for every module:
//!
//! - The tests call `pero_platform::WalkAttempt` in process, on temporary folders that they
//!   make themselves, without a clock, without a runtime and without the network. None starts
//!   `pero` or any other process; of the harness they use one function, `wait_for` (T1).
//! - Every test works in a new `tempfile::tempdir()`, and every part and every round that says
//!   “new” has one of its own. Outside it, the cases 1, 3 and 6 name `/`, and the cases 10, 13,
//!   23 and 26 on macOS build a second path of their own folder below `/System/Volumes/Data`.
//!   On Linux the same four cases and the support of the swap cases read
//!   `/proc/self/mountinfo`. For one line of its output the support reads once in a run
//!   `/proc/sys/kernel/osrelease` on Linux and
//!   `/System/Library/CoreServices/SystemVersion.plist` on macOS; no verdict depends on that
//!   line.
//! - No value in a test is a secret.
//! - No test sleeps, reads the time or asserts how long something took. A test waits only with
//!   `pero_acceptance::wait_for`, whose watchdog only ends a failing test (T1).
//! - Both systems run every case. What depends on the system is asked of
//!   `pero_platform::Platform::current()`: the number of rounds of a swap case, the line of
//!   the system, the candidates for a second path of a folder. The target has no
//!   `cfg(target_os)` and no `unsafe` (T2).
//! - A case that cannot show its behaviour where it runs writes
//!   `platform_attempt: case N did not run: <reason>` directly to `std::io::stderr()`, with
//!   `writeln!` and not with `eprintln!`, and returns. A case that can show a part writes
//!   `platform_attempt: case N did not check: <what>` in the same way and goes on. The reasons
//!   are those that the rows of `test-cases.md` name, and no other (T3): the cases 9, 10, 13,
//!   22, 23 and 26 may not run, and the cases 5, 6, 13, 25 and 26 may not check a part.
//! - A swap case, 20 to 26, names its allowed answers, and any other answer fails it at once,
//!   with the answer and the number of the call. **Such a failure names an answer: it is never
//!   flaky and is never run again** (T4). A call of the reader is one attempt, made and ended
//!   inside the call, and its verdict is one of the allowed answers when the attempt held, out
//!   of date, or not allowed (T6). Out of date is allowed in every swap case in any number; in
//!   case 24 two calls in a row that are out of date are not allowed. The swappers are the two
//!   of T5 and no other: in bursts of 1 001 moves in the cases 20 to 23, 25 and 26, and paced
//!   in case 24 alone, where every link of the call is held. The swap cases take turns under
//!   one lock. Each writes one line of numbers directly to standard error, also when it
//!   passes, and the one that runs first writes the line of the system (`support::swap`, T7).
//! - A test names the variant of an error that it expects and treats every other result as a
//!   failure with a wildcard arm; no test matches `AttemptError` exhaustively. Of the source
//!   of an `Io` it compares `kind()`, never the text of the system. In every error that a case
//!   expects, the field `path` is checked to be what the call asked, byte for byte: the text
//!   given to `walk`, the walked path of the place with the name added for `entry`, and the
//!   walked path of the place for `list` and `enter`; of `NotAName` the fields `folder` and
//!   `name`, and of `OtherAttempt` the field `place` (T8).
//! - A test that takes a permission away keeps the result, gives the mode back through a guard
//!   that also runs when the test fails, and only then checks the result. A case that depends
//!   on who runs it gives its verdict for an ordinary user, and as the user id 0 it writes
//!   `platform_attempt: case N, run as the user id 0, did not check: <what>`: the cases 5
//!   and 6 (T9).
//! - No test changes the environment or the current directory of its process, and none reads a
//!   variable of the environment.
//! - No case steps aside for a volume whose links count 0 while they are at rest (G4 of the
//!   specification): there the cases 4, 8, 12 and 13 fail and name `OutOfDate`, and the rounds
//!   of the cases 25 and 26 are ended by the watchdog. No volume that was run is such a one.

mod at_rest;
mod bounds;
mod end_check;
mod folders;
mod places;
mod support;
mod swapped;
mod two_paths;
