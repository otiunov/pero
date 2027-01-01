//! Acceptance tests of task 203-engine-rerun-attention, written from
//! `tasks/203-engine-rerun-attention/spec.md` and `test-cases.md`: the engine's side of the
//! adoption of a run after a restart (`Engine::adopt`), lost steps with `safe_to_restart`,
//! and the runs that the engine holds.
//!
//! The number in a test name is the number of the test case it covers. This target holds the
//! cases 1 to 45 and 69 to 75. A case with several forms or with a table has one test for
//! every form or row, so that a failure names it. The cases 46 to 48, with a real wrapper,
//! are the target `engine_adopt_real`.
//!
//! **What runs here.** The engine runs in the test process, on the thread of the test, with
//! the stand-ins of task 200 and a `ManualClock`. The module `support` is the frozen file
//! `tests/acceptance/tests/engine_core/support.rs`, taken in unchanged with `#[path]`
//! (TA2). What it lacks is in `kit`: the seeding of a run as an earlier daemon left it
//! (specification, TA3), the launcher around the one of the fixture, which ends every wait
//! with or without an error and answers `is_alive` from a script (TA5), the gate that notes
//! `run_again` and `step_again` (TA5a), and the recording history (TA8). This target starts
//! no process.
//!
//! **Time.** A test awaits only through `pero_acceptance::within`, directly or through a
//! function of `support` or `kit` that does, and never through the polling helper of the
//! harness (TA1). No test sleeps, and nothing depends on real time: the engine takes its
//! time from the `ManualClock` that the test moves.
//!
//! **The looks of a watch (TA6).** After a wait of the watch has passed, the run task has
//! not run yet: the look that follows the wait is made only when the test awaits again. So
//! a test awaits `Kit::looked` before it changes anything that a look reads and before it
//! compares what was written or counted while a watch goes on, and where the look after the
//! last wait ends the watch it awaits an event or `end()` and never `looked`.
//!
//! **"Nothing follows" (TA7).** The test waits for the last event that the case expects,
//! gives the runtime 32 turns with `Fixture::settle` and compares the list of events.
//!
//! **Errors.** No test matches an error enum of the engine exhaustively.
//!
//! **The workflows.** No workflow of this target has a `check`, and no case resumes, reruns
//! or cancels a run (TA10). Every secret value is made up and holds the text `not-real`
//! (TA9).

mod adopting;
mod closes;
mod functions;
mod kit;
mod later;
mod lost;
#[path = "../engine_core/support.rs"]
#[allow(dead_code)]
mod support;
mod take_up;
mod time_rule;
