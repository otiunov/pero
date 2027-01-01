//! Acceptance tests of task 201-engine-retries-check, written from
//! `tasks/201-engine-retries-check/spec.md` and `test-cases.md`: the run engine retries a
//! failed attempt of a step after its delay, as long as the step has an attempt left.
//!
//! The number in a test name is the number of the test case it covers. This target holds the
//! cases 1 to 25. Case 15 has two tests, one for each gate that the case names. Case 6 has
//! two as well: the rows of its table, and a second form in which the end of the attempt is
//! recorded two seconds after the moment that its result names (design review 2, finding G1,
//! added at step 2a by a ruling of the main session). The cases 26 and 27, with a real
//! wrapper, are the target `engine_retries_real`.
//!
//! **What runs here.** The engine runs in the test process, on the thread of the test, with
//! the stand-ins of task 200: the module `support` is the frozen file
//! `tests/acceptance/tests/engine_core/support.rs`, taken in unchanged (specification, TH3).
//! What that file lacks for an attempt after the first one is in `kit`. This target starts no
//! process.
//!
//! **Time.** A test awaits only through `pero_acceptance::within`, directly or through a
//! function of `support` or `kit` that does, and never through the polling helper of the
//! harness (TH1). Nothing depends on real time: the engine takes its time from the
//! `ManualClock` that the test moves, and before a test moves it, the test has awaited what
//! the case names before the move, an event of the list or a pending sleep of the clock
//! (TH5). Two ends of attempts in a row are two moves of the clock, so a test awaits the
//! event that the first end brings before it writes the second (design review 2, finding
//! G2). `Fixture::settle` only gives a wrong engine room to do what a case says must not
//! happen (TH6).
//!
//! **Errors.** No test matches an error enum of the engine exhaustively.
//!
//! **The workflows.** No workflow text of this target has a result check, a hook, a
//! notification or the restart setting of a step (TH11), and no line of these files spells
//! one of those keys with its colon: command case 46 of the task searches every line.

mod delay;
mod gate;
mod halted;
mod kit;
mod next_attempt;
mod reasons;
mod retrying;
mod start_failures;
#[path = "../engine_core/support.rs"]
#[allow(dead_code)]
mod support;
