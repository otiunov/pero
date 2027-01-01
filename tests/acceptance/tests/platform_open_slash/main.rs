//! Acceptance tests of task 035-platform-open-slash-macos-26, written from
//! `tasks/035-platform-open-slash-macos-26/spec.md` and `test-cases.md`: a path that asks for
//! a folder gets no file from `pero_platform::open_regular`, whatever the system answers for
//! it (specification, F2 to F10 and Q1 to Q12).
//!
//! A path asks for a folder when its bytes end with `/`, or when its last part is `.` or `..`.
//! On one release of macOS the system was seen to open the regular file behind a symbolic link
//! for such a path, with `LastLink::Refuse` too. The function judges such a path by its text,
//! so the answers of this target hold on a system that refuses the path itself and on one that
//! does not.
//!
//! The number in a test name is the number of the test case it covers. The six cases of kind
//! A have one test each (Q6); the other cases of the task are unit tests of the crate, points
//! of the code review, commands and runs.
//!
//! - `premise`, case 1: what the system itself answers. **It tests the system, not the
//!   product, judges no answer and is there for its lines.**
//! - `fixed`, cases 2 to 5: the fixed rows, on entries that nobody changes.
//! - `staged`, case 6: the function under the three stagings, with the count of who refused.
//!
//! What a run writes, directly to `std::io::stderr()`, which the test runner does not hold
//! back for a passing test: one line of the cases 1 and 6 for every staging that ended, six
//! lines in a run that passes (Q11). `<s>` is `plain`, `mode` or `name`, `<n>` is the number
//! of rounds, and `<first>` is empty when no question counted “anything else”:
//!
//! ```text
//! platform_open_slash: case 1, staging <s>: <n> rounds; metadata(l/): <a> NotADirectory, <b> a regular file, <c> anything else; symlink_metadata(l/): <a> NotADirectory, <b> a regular file, <c> anything else; File::open(l/): <a> NotADirectory, <b> a regular file, <c> anything else; metadata(ls): <a> NotADirectory, <b> a regular file, <c> anything else; symlink_metadata(l/.): <a> NotADirectory, <b> a regular file, <c> anything else<first>
//! platform_open_slash: case 6, staging <s>: <n> rounds; open(l/, R): <x> refused by the system, <y> refused by the function; open(l/, F): <x> refused by the system, <y> refused by the function; open(l/., R): <x> refused by the system, <y> refused by the function
//! ```
//!
//! Otherwise `<first>` is `; the first of anything else: <question> gave <answer>`, where
//! `<question>` is written as in the line and `<answer>` is `the error kind <kind>`, with the
//! kind as `Debug` writes it, or `an entry that is not a regular file`. The lines of the two
//! cases come mixed when the test runner runs them beside each other.
//!
//! The rules of the specification that hold for every module:
//!
//! - The target uses `std`, `tempfile` and `pero_platform`, and nothing else. It has no
//!   `cfg(target_os)` and no `unsafe`, starts no process and no thread, uses no network and no
//!   clock, reads no environment variable, never sleeps and waits for nothing. Both systems
//!   run every case, and no case expects different things of Linux and of macOS (Q1, Q8).
//! - Every case makes its entries in folders of `tempfile::tempdir()`, which remove
//!   themselves. Outside them a case names `/dev/null`, `/`, `.` and `..`, through the
//!   function under test, and reads no byte of any of them. No case changes the current
//!   folder of the process. Case 3 takes the rights of a folder away and gives them back
//!   before it judges an answer, through a guard that also runs when the test fails (Q2).
//! - A path is given to the function as the case writes it, byte for byte: `t/<rest>` is the
//!   path of the temporary folder, a `/` and `rest`, joined as bytes, so that a `/` or a `.`
//!   at the end reaches the function. A path in an error is compared with the path that was
//!   given by its bytes, never with `==` of two paths (Q3).
//! - Of an `Io` a case compares the path and `source.kind()`, never the text of the system
//!   and never a number. It asks `source.raw_os_error()` for one thing: to tell an error of
//!   the system, which has a number, from the error that the function makes, which has none;
//!   and when there is no number, the text of the source must be exactly `the path asks for a
//!   folder and the entry is not a folder` (Q4).
//! - A case that cannot make what it needs fails with a message that names what is missing: a
//!   link that cannot be made, a mode that the volume does not keep. No case passes without
//!   its check. A failure of a case names the call and the answer; in the cases 1 and 6 also
//!   the staging and the round. **Such a failure names an answer: it is never flaky and is
//!   never run again to make it pass** (Q5).
//! - The cases 1 and 6 run the three stagings one after the other, in the order `plain`,
//!   `mode`, `name`, with 200 rounds each, on both systems. The number of rounds is a constant
//!   of the target, and nothing changes it. Both cases start with `plain`, so that with two
//!   test threads or more their folders come and go beside each other (Q7, Q8).
//!
//! On a system that refuses such a path itself, the cases 2 and 6 pass with and without the
//! rule of the function: there the system refuses before the function could. What holds the
//! rule on such a system is the unit cases of the crate and the stand-in of the code review
//! (specification, sections 9 and 16).

mod fixed;
mod premise;
mod staged;
mod stagings;
mod support;

#[test]
fn case_1_what_the_system_answers_for_a_slash_behind_a_link_to_a_regular_file() {
    premise::case();
}

#[test]
fn case_2_what_is_not_a_folder_and_is_asked_for_as_a_folder_is_not_a_directory() {
    fixed::case_2();
}

#[test]
fn case_3_a_folder_that_is_asked_for_as_a_folder_is_a_folder() {
    fixed::case_3();
}

#[test]
fn case_4_nothing_behind_the_name_stays_not_found() {
    fixed::case_4();
}

#[test]
fn case_5_names_with_dots_that_do_not_ask_for_a_folder_are_opened() {
    fixed::case_5();
}

#[test]
fn case_6_a_path_that_asks_for_a_folder_gets_no_file_under_the_three_stagings() {
    staged::case();
}
