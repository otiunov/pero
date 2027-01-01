//! Acceptance tests of task 202-engine-hooks-notify, written from
//! `tasks/202-engine-hooks-notify/spec.md` and `test-cases.md`: the close of a run. The run
//! engine runs the three hooks of a workflow and the notifications of a run, one command at a
//! time, and silences a notification by what the run before said.
//!
//! The number in a test name is the number of the test case it covers. This target holds the
//! cases 1 to 28. A case with several forms or with a table has one test for every form or
//! row, so that a failure names it. The cases 29 to 31, with a real wrapper, are the target
//! `engine_hooks_real`.
//!
//! **What runs here.** The engine runs in the test process, on the thread of the test, with
//! the stand-ins of task 200: the module `support` is the frozen file
//! `tests/acceptance/tests/engine_core/support.rs`, taken in unchanged (specification, TK3).
//! What that file lacks for a command of a hook or of a notification is in `kit`: a launcher
//! around the frozen one that can end the wait of every key in every run (design review 1,
//! finding F2), the recording history (TK6), the engine with a history, and the earlier runs
//! (TK5). This target starts no process.
//!
//! **Time.** A test awaits only through `pero_acceptance::within`, directly or through a
//! function of `support` or `kit` that does, and never through the polling helper of the
//! harness (TK1). Nothing depends on real time: the engine takes its time from the
//! `ManualClock` that the test moves, and before a test ends an attempt it has awaited the
//! launch of that attempt. Where a case says that something does not happen, the test waits
//! for the last event that the case expects, gives the runtime 32 turns with
//! `Fixture::settle` and compares (TK7).
//!
//! **Errors.** No test matches an error enum of the engine exhaustively.
//!
//! **The workflows.** No workflow text of this target has a result check or the restart
//! setting of a step, and no case resumes, adopts or cancels a run (TK11). Every secret value
//! is made up and holds the text `not-real` (TK8).

mod attention;
mod broken;
mod defaults;
mod entries;
mod functions;
mod gate;
mod history;
mod hooks;
mod kit;
mod notify;
#[path = "../engine_core/support.rs"]
#[allow(dead_code)]
mod support;
