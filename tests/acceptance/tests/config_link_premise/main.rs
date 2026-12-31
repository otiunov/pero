//! Acceptance tests of task 139-config-links-macos-26, written from
//! `tasks/139-config-links-macos-26/spec.md` and `test-cases.md`: the premise target
//! (specification, Q1 to Q7, D8 and T3).
//!
//! **These tests test the system, not the product.** They call no function of `pero-config`.
//! The change of the task rests on three behaviours of a system for a symbolic link that is
//! being replaced by a rename (specification, B1 to B3 and K9), which nothing on the machines
//! of the loop shows; this target asks the system itself, on whatever machine runs the check,
//! and writes what it counted:
//!
//! - `the_text`, case 1: `std::fs::read_link` for a name that is a link at every moment gives
//!   one of the two texts, or fails with `InvalidInput` and gives none; after a question
//!   without a text the entry is still called a link, and the text comes within sixteen
//!   questions.
//! - `the_entry`, case 2: `std::fs::symlink_metadata` calls such a name a symbolic link at
//!   every moment.
//! - `through_the_link`, case 3: what `std::fs::symlink_metadata` answers for a path that
//!   leads through such a link. The case judges no answer and is there for its line.
//!
//! The number in a test name is the number of the test case it covers. The three cases of
//! kind A have one test each, with the name that section 5 of the specification gives it; the
//! other cases of the task are unit tests of the crate, points of the code review, commands
//! and runs.
//!
//! What a run writes, directly to `std::io::stderr()`, which the test runner does not hold
//! back for a passing test (Q5, Q6):
//!
//! ```text
//! config_link_premise: system <name>, version <version>, build <build>, <n> processors
//! config_link_premise: case 1: <rounds> of 4 rounds passed; <calls> calls, <moves> moves, <one> times the text one, <two> times the text two, <unanswered> questions without a text, at most <run> of them in one call
//! config_link_premise: case 2: <rounds> of 4 rounds passed; <calls> calls, <moves> moves, <links> times a symbolic link; the text after it: <one> times one, <two> times two, <unanswered> times none, <other> times anything else
//! config_link_premise: case 3: <rounds> of 4 rounds passed; <calls> calls, <moves> moves, <size1> times the file of 1 byte, <size2> times the file of 2 bytes, <invalid> times InvalidInput, <missing> times NotFound, <other> times anything else<first>
//! ```
//!
//! The lines of the cases come in the order in which the test runner started them. The name
//! of the target sorts in front of `config_links` and `config_open`, the targets whose swap
//! cases rest on the same behaviours.
//!
//! The rules of the specification that hold for every module:
//!
//! - The target uses `std`, `tempfile`, `pero_acceptance::wait_for` and
//!   `pero_platform::Platform::current()`, and nothing else (section 5).
//! - It has no `cfg(target_os)` and no `unsafe`, starts no process, uses no network and no
//!   clock, and never sleeps. It waits only with `pero_acceptance::wait_for`, whose watchdog
//!   only ends a failing test. Outside its temporary folders it reads one file, for the line
//!   of the system, and no verdict depends on that line (Q6, Q7, T5).
//! - Every round works in a new `tempfile::tempdir()`, which it removes itself.
//! - A case is 4 rounds on both systems. A round ends when the reader has made 200 000 calls,
//!   the swapper 2 000 moves, and the reader has seen both texts in the cases 1 and 2, both
//!   sizes in case 3. The swapper is not paced. The cases take turns, one at a time (Q4).
//! - **No case passes by counting.** A round in which the swap was not seen is ended by the
//!   watchdog and fails; a case that cannot make its entries fails. No case has a way to pass
//!   without having asked the system under a swap that it saw, on either system, so no case
//!   needs a line that says that it did not run.
//! - The cases 1 and 2 judge every answer when it comes. One that is not allowed fails the
//!   case with a message that names the answer, the round and the call. **Such a failure
//!   names an answer: it is never flaky and is never run again** (Q5, T4).
//! - The line of a case has the sums over the rounds that ran, so a round that failed is in
//!   it: the longest run of questions without a text is in the line of a case 1 that failed
//!   by it (specification, V5).

mod support;
mod the_entry;
mod the_text;
mod through_the_link;

use support::rounds;

#[test]
fn case_1_a_link_that_is_replaced_gives_one_of_its_texts_within_sixteen_questions() {
    rounds(the_text::case(), the_text::plan);
}

#[test]
fn case_2_a_link_that_is_replaced_is_called_a_link_at_every_moment() {
    rounds(the_entry::case(), the_entry::plan);
}

#[test]
fn case_3_what_the_system_answers_when_it_follows_a_link_that_is_replaced() {
    rounds(through_the_link::case(), through_the_link::plan);
}
