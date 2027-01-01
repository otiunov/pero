//! Acceptance tests of task 206-engine-notify-without-run, written from
//! `tasks/206-engine-notify-without-run/spec.md` and `test-cases.md`: the default `failed`
//! notification of a space for something that is no run, `Engine::notify_failed`.
//!
//! The number in a test name is the number of the test case it covers. This target holds the
//! cases 1 to 26. A case with several forms or with a table has one test for every form or
//! row, so that a failure names it. The cases 27 and 28, with a real wrapper, are the target
//! `engine_notice_real`.
//!
//! **What runs here.** The engine runs in the test process, on the thread of the test. The
//! module `support` is the frozen file `tests/acceptance/tests/engine_core/support.rs`, taken
//! in unchanged (specification, TN3). What that file lacks for a command without a run is in
//! `kit` (TN4): the engine over the `FileStore` of the fixture, which is what gives it
//! `notify_failed`, a launcher around the frozen one whose waits end when the test says so,
//! and a history that counts its calls. The recording store of the fixture is not used, so
//! the list of events holds the launches (`start K`) and the calls of the provider (`fetch`)
//! and no write: what a case says of the disk the test reads from the disk. This target
//! starts no process.
//!
//! **Two defaults that the person may still change** are written once, in `told`, which the
//! target `engine_notice_real` takes in as well: the name of the variable that carries the
//! text (A2), and that the variables of a run are absent while `PERO_WORKFLOW` is always set
//! (A3).
//!
//! **Time.** A test awaits only through `pero_acceptance::within`, directly or through a
//! function of `support` or `kit` that does, and never through the polling helper of the
//! harness (TN1). Nothing depends on real time: the engine takes its time from the
//! `ManualClock` that the test moves, and before a test ends a command it has awaited the
//! launch of that command (TN5). Where a case says that something does not happen, the test
//! waits for the last event that the case expects, gives the runtime 32 turns with
//! `Fixture::settle` and compares (TN6).
//!
//! **Errors.** No test matches an error enum of the engine exhaustively (TN11).
//!
//! **Values.** Every secret value is made up and holds the text `not-real` (TN7). An engine
//! of a case is built with `Engine::new`, and in case 4 with `with_gate` and `with_history`
//! after it (TN10).

mod call;
mod end;
mod environment;
mod kit;
mod start;
#[path = "../engine_core/support.rs"]
#[allow(dead_code)]
mod support;
mod task;
mod told;
mod values;
