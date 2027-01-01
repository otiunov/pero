//! Acceptance tests of task 205-engine-result-check, written from
//! `tasks/205-engine-result-check/spec.md` and `test-cases.md`: the run engine has the result
//! of a step judged against its schema at the end of an attempt that exited with 0, through a
//! checker that it is given, and `check_result` is the function that judges.
//!
//! The number in a test name is the number of the test case it covers. This target holds the
//! cases 1 to 42 and the case 67, which was added in the second design iteration and kept
//! its number. A case with a second form has a test for each form (8, 11, 14, 25), and case
//! 31 has one test for its rows and one for the six rows whose document is deep. The rows of
//! a table are driven by one test, which names the row in what it says when it fails. The
//! cases with a real check process are those of task 213 and are not here.
//!
//! **What runs here.** The engine runs in the test process, on the thread of the test, with
//! the stand-ins of task 200: the module `support` is the frozen file
//! `tests/acceptance/tests/engine_core/support.rs`, taken in unchanged (specification, TC3).
//! What that file lacks is in `kit`: the stand-ins for the checker and the counting clock
//! (TC4), the engines of the cases (TC5), the end of an attempt after the first one and the
//! end of an entry of a close. This target starts no process.
//!
//! **Time.** A test awaits only through `pero_acceptance::within`, directly or through a
//! function of `support` or `kit` that does, and never through the polling helper of the
//! harness (TC1). Nothing depends on real time: the engine takes its time from the
//! `ManualClock` that the test moves, and before a test moves it, the test has awaited what
//! the case names before the move, an event of the list or a pending sleep of the clock
//! (TC6). `Fixture::settle` only gives a wrong engine room to do what a case says must not
//! happen.
//!
//! **The values that may still change.** The two bounds on the size, the time limit of a
//! check and the text of a check that ran out of its time are taken from the constants of
//! the specification wherever a test uses them; their values are written out once, in case
//! 40, and the two sizes once more in case 30.
//!
//! **Errors.** No test matches an error enum of the engine exhaustively, and `CheckError` is
//! matched in the same way.

mod function;
mod judging;
mod kit;
mod scripted;
mod small;
#[path = "../engine_core/support.rs"]
#[allow(dead_code)]
mod support;
