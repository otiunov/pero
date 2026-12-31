//! Acceptance tests of task 200-engine-core, written from `tasks/200-engine-core/spec.md` and
//! `test-cases.md`: the run engine creates a run from the accepted copy of a workflow and
//! drives it, with the steps in the order that the dependencies allow, through the launcher
//! of the wrapper and the gate of the limits.
//!
//! The number in a test name is the number of the test case it covers. This target holds the
//! cases 1 to 64 and 91 to 96. The cases 65 to 72, with a real wrapper, are the target
//! `engine_core_real`; the others are unit tests of the crate `pero-engine`, points of the
//! code review and commands of the integration tester.
//!
//! **What runs here.** The engine runs in the test process, on the thread of the test, with a
//! `FileStore` in a temporary folder, a `ManualClock` and the stand-ins of `support`: a store
//! that records, a launcher, a secrets provider and a gate (specification, section 9.3). This
//! target starts no process: it uses none of the helpers of the harness that start one, and
//! neither the path of the `pero` program nor the launcher of the crate `pero-wrapper`.
//!
//! **Time.** A test awaits only through `pero_acceptance::within`, directly or through a
//! function of `support` that does, and never through the polling helper of the harness
//! (H2). Nothing depends on real time: the engine takes its time from the clock that the test
//! moves, and the watchdog of `within` only ends a test that hangs. A test waits for an event
//! of the list, never for a number of turns of the runtime; `Fixture::settle` only gives a
//! wrong engine room to do what a case says must not happen, and no expectation depends on
//! it.
//!
//! **Errors.** No test matches an error enum of the engine exhaustively: a later task may add
//! a variant (specification, 4.6).
//!
//! **The stop handle.** Nothing in this task calls a `StopFn` (Y2): the fixture fails a test
//! at its end when the list of events holds such a call.

mod attempt_end;
mod broken;
mod creating;
mod environment;
mod gate;
mod log_stop;
mod one_run;
mod start_failures;
mod support;
