//! Acceptance tests of task 037-platform-mode-slash-macos-26, written from
//! `tasks/037-platform-mode-slash-macos-26/spec.md` and `test-cases.md`: a path that asks for
//! a folder changes no mode through `pero_platform::set_socket_mode`, whatever the system
//! answers for it, and `pero_platform::write_atomic` refuses such a path before anything is
//! made (specification, G1 to G12, N1 to N3 and Q1 to Q12).
//!
//! A path asks for a folder when its bytes end with `/`, or when its last part is `.` or `..`.
//! On one release of macOS the system was seen to answer a question about such a path behind
//! a symbolic link to a regular file with that file. Nothing of that kind was seen for a
//! socket or for a rename. The two functions judge such a path by its text, so the answers of
//! this target hold on a system that refuses the path itself and on one that does not.
//!
//! The number in a test name is the number of the test case it covers. The six cases of kind
//! A have one test each (Q6); the other cases of the task are unit tests of the crate, points
//! of the code review, commands and runs.
//!
//! - `premise`, case 1: what the system itself answers. **It tests the system, not the
//!   product, judges no answer and is there for its lines.**
//! - `fixed`, cases 2 to 4: the fixed rows of `set_socket_mode`, on entries that nobody
//!   changes.
//! - `staged`, case 5: `set_socket_mode` under the three stagings, with the count of who
//!   refused and the mode of the socket read after every call.
//! - `atomic`, case 6: `write_atomic`.
//!
//! What a run writes, directly to `std::io::stderr()`, which the test runner does not hold
//! back for a passing test: one line of the cases 1 and 5 for every staging that ended, six
//! lines in a run that passes (Q11). Every line begins with the name of the target and names
//! its case and its staging, so that it can be read alone in a log that holds the lines of
//! other targets. `<s>` is `plain`, `mode` or `name`, `<n>` is the number of rounds, and
//! `<first>` is empty when no question counted “anything else”:
//!
//! ```text
//! platform_mode_slash: case 1, staging <s>: <n> rounds; symlink_metadata(ls/): <a> NotADirectory, <b> a socket, <c> anything else; symlink_metadata(ls/.): <a> NotADirectory, <b> a socket, <c> anything else; symlink_metadata(s/): <a> NotADirectory, <b> a socket, <c> anything else; rename(n, lf/): <a> NotADirectory, <b> the file behind the link replaced, <c> the link replaced, <d> anything else<first>
//! platform_mode_slash: case 5, staging <s>: <n> rounds; call(ls/): <x> refused by the system, <y> refused by the function; call(ls/.): <x> refused by the system, <y> refused by the function; call(s/): <x> refused by the system, <y> refused by the function
//! ```
//!
//! Otherwise `<first>` is `; the first of anything else: <question> gave <answer>`, where
//! `<question>` is written as in the line and `<answer>` is `the error kind <kind>`, with the
//! kind as `Debug` writes it, or `an entry that is not a socket`, or for the rename `Ok with
//! neither replaced`. The lines of the two cases come mixed when the test runner runs them
//! beside each other. Every failure of the target begins with `platform_mode_slash: case <n>`
//! as well.
//!
//! The rules of the specification that hold for every module:
//!
//! - The target uses `std`, `tempfile` and `pero_platform`, and nothing else. It has no
//!   `cfg(target_os)` and no `unsafe`, starts no process and no thread, uses no network and no
//!   clock, reads no environment variable, never sleeps and waits for nothing. Both systems
//!   run every case, and no case expects different things of Linux and of macOS (Q1, Q8).
//! - Every case makes its entries in temporary folders that remove themselves. A temporary
//!   folder is `tempfile::tempdir()`; when its path has more than 80 bytes it is dropped and
//!   `tempfile::tempdir_in("/tmp")` is taken; when that path has more than 80 bytes too, the
//!   case fails with a message that names the length: a socket path has a limit of about 104
//!   bytes on macOS and 108 on Linux, and the longest path of a bind in the cases is the
//!   folder and 7 bytes, `/x/dd/s`. **No path outside such a folder is given to
//!   `set_socket_mode` or to `write_atomic`**, and no case names an entry outside its folders
//!   in any other call. No case changes the current folder of the process. Case 3 takes the
//!   rights of a folder away and gives them back before it judges an answer, through a guard
//!   that also runs when the test fails (Q2).
//! - A socket file is made by `std::os::unix::net::UnixListener::bind` with the listener
//!   dropped at once. Nothing listens on it afterwards and nothing ever connects to it.
//! - A path is given to a function as the case writes it, byte for byte: `t/<rest>` is the
//!   path of the temporary folder, a `/` and `rest`, joined as bytes, so that a `/` or a `.`
//!   at the end reaches the function. A path in an error is compared with the path that was
//!   given by its bytes, never with `==` of two paths (Q3).
//! - Of an `Io` a case compares the path and `source.kind()`, never the text of the system
//!   and never a number. It asks `source.raw_os_error()` for one thing: to tell an error of
//!   the system, which has a number, from the error that the function makes, which has none;
//!   and when there is no number, the text of the source must be exactly `the path asks for a
//!   folder and the entry is not a folder` (Q4).
//! - A case that cannot make what it needs fails with a message that names what is missing: a
//!   socket that cannot be bound, a link that cannot be made, a mode that the volume does not
//!   keep. No case passes without its check. A failure names the call and the answer; in the
//!   cases 1 and 5 also the staging and the round. **Such a failure names an answer: it is
//!   never flaky and is never run again to make it pass** (Q5).
//! - The cases 1 and 5 run the three stagings one after the other, in the order `plain`,
//!   `mode`, `name`, with 200 rounds each, on both systems. The number of rounds is a constant
//!   of the target, and nothing changes it (Q7, Q8).
//!
//! On a system that refuses such a path itself, the cases 2 and 5 pass with and without the
//! rule of `set_socket_mode`: there the system refuses when the function asks it. What holds
//! the rule on such a system is the unit cases of the crate and the stand-in of the code
//! review (specification, sections 9 and 16). Case 6 fails without the rule of `write_atomic`
//! on every machine.

mod atomic;
mod fixed;
mod premise;
mod staged;
mod stagings;
mod support;

#[test]
fn case_1_what_the_system_answers_for_a_slash_behind_a_link_to_a_socket_and_for_a_rename() {
    premise::case();
}

#[test]
fn case_2_what_is_not_a_folder_and_is_asked_for_as_a_folder_changes_no_mode() {
    fixed::case_2();
}

#[test]
fn case_3_a_folder_is_a_folder_nothing_is_not_found_and_the_mode_is_judged_first() {
    fixed::case_3();
}

#[test]
fn case_4_a_socket_whose_name_has_dots_gets_the_mode() {
    fixed::case_4();
}

#[test]
fn case_5_a_path_that_asks_for_a_folder_changes_no_mode_under_the_three_stagings() {
    staged::case();
}

#[test]
fn case_6_write_atomic_refuses_a_path_that_asks_for_a_folder_and_writes_names_with_dots() {
    atomic::case();
}
