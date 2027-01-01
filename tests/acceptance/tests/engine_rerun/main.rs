//! Acceptance tests of task 207-engine-rerun-reuse, written from
//! `tasks/207-engine-rerun-reuse/spec.md` and `test-cases.md`: the rerun of a finished run from
//! a step (`Engine::rerun`), which steps are reused, the documents of the new run, the link
//! that makes the output of a reused step reachable, and the check of it at the start of a
//! step.
//!
//! The number in a test name is the number of the test case it covers. This target holds the
//! cases 1 to 57 and 59 to 65. A case with several forms has one test for every form, so that
//! a failure names it: the cases 14, 20, 31, 36 and 43 have two tests each, and the cases 15,
//! 18 and 25 three. Case 61 is one test, because its second call is made with the engine of
//! the first. Case 58, with a real wrapper, is the target `engine_rerun_real`.
//!
//! **What runs here.** The engine runs in the test process, on the thread of the test, with
//! the stand-ins of the tasks 200, 203 and 205 and a `ManualClock`. Three frozen files are
//! taken in unchanged with `#[path]`, never as a copy (specification, 11.1): the module
//! `support` is `tests/acceptance/tests/engine_core/support.rs`, the module `kit` is
//! `tests/acceptance/tests/engine_adopt/kit.rs`, and the module `check_kit`, for the one case
//! with a checker, is `tests/acceptance/tests/engine_check/kit.rs`. What the three lack is in
//! `rig`: the base of a rerun as an earlier run left it on disk (TR2), the call of `rerun`
//! (TR3), the documents of a rerun that an earlier daemon left, and the looks at the place of
//! the output of a reused step (TR6). This target starts no process.
//!
//! **Time.** A test awaits only through `pero_acceptance::within`, directly or through a
//! function of the three frozen files or of `rig` that does, and never through the polling
//! helper of the harness (TR1). No test sleeps, and nothing depends on real time: the engine
//! takes its time from the `ManualClock` of the fixture, which shows T0 at the call, so the
//! new run is `RID` (TR3).
//!
//! **"Nothing was written" and "nothing follows".** For a call that is refused, the test
//! takes the tree of the data root before the call, gives the runtime 32 turns with
//! `Fixture::settle` after the answer, and compares the list of events with the empty list
//! and the tree with the one from before. The engine of such a case has the recording gate
//! in the mode *at once*, so that a request to the gate would stand in the list.
//!
//! **After the call and before anything else.** When `rerun` answers, the run task of the new
//! run has done nothing (RR3). A case that changes the disk "after the call" does so before
//! the test awaits again, so what it puts at the place of a link stands there before the run
//! task makes its links.
//!
//! **Errors.** No test matches an error enum of the engine exhaustively. The words of the
//! system in the `detail` of an attempt are compared by no case: a test compares the head of
//! the `detail`, and case 65 the whole of a `detail` that holds no word of the system.
//!
//! **What is not here.** No case cancels a run, and no case writes through the link of a
//! reused step (the known limit KL10). Every secret value is made up and holds the text
//! `not-real`.

mod alive;
mod call;
#[path = "../engine_check/kit.rs"]
#[allow(dead_code)]
mod check_kit;
mod closes;
#[path = "../engine_adopt/kit.rs"]
#[allow(dead_code)]
mod kit;
mod more;
mod output;
mod params;
mod refusals;
mod restart;
mod reuse;
mod rig;
#[path = "../engine_core/support.rs"]
#[allow(dead_code)]
mod support;
