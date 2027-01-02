//! Acceptance tests of task 208-engine-resume with a real wrapper, written from
//! `tasks/208-engine-resume/spec.md` and `test-cases.md`: the cases 50 and 51. The engine
//! runs in the test process; a wrapper is a real `pero wrapper` that the launcher of the
//! sandbox starts. The cases 1 to 49 and 81 to 88 are the target `engine_resume`.
//!
//! The number in a test name is the number of the test case it covers.
//!
//! **What runs here (TX1).** The module `support` is the frozen file
//! `tests/acceptance/tests/engine_core_real/support.rs`, and the module `adopt_kit` is the
//! frozen file `tests/acceptance/tests/engine_adopt_real/kit.rs`, which gives the seeding of a
//! run as an earlier daemon left it and the start of a wrapper that no engine started. Both
//! are taken in unchanged with `#[path]`; neither is copied. What they lack is in `kit`: the
//! workflow of case 50, `resume` under the watchdog, and the lost step of case 51, which a
//! `FileStore` value of its own writes after the seeding of the frozen kit and which is
//! dropped before the engine is used.
//!
//! **Process safety (TX2, TX3; 203 TA11, TA12).**
//!
//! - A wrapper is started only through `pero_acceptance::launcher(&sandbox)`: by the test
//!   itself, for an attempt that "an earlier daemon" started, and by the engine, whose
//!   launcher is that launcher. The test awaits the end of a wrapper that it started only
//!   through `pero_acceptance::wait_wrapper`.
//! - No test sends a signal, and none makes the product send one: a resume signals nothing.
//!   The one process that the product asks about is a wrapper that the test itself started
//!   through the launcher of the sandbox.
//! - Every command of a test step ends by itself within 60 seconds, also when the test
//!   fails. The one command that waits, in case 51, waits for a file, counts its turns and
//!   gives up after 600 of them. No case relies on a timeout: a wrapper under the stopped
//!   clock of the sandbox never reaches one.
//! - These tests build the `pero` executable from the tree and start it.
//!
//! **Time (TX4).** The clock of the engine is a `ManualClock` at T0; the clock of the
//! wrappers is the clock file of the sandbox, at T0. No test sleeps or reads real time, and
//! none moves a clock. A test awaits only through `pero_acceptance::within` and
//! `wait_wrapper`, whose watchdogs only end a failing test.

mod cases;
mod kit;

#[path = "../engine_core_real/support.rs"]
#[allow(dead_code)]
mod support;

#[path = "../engine_adopt_real/kit.rs"]
#[allow(dead_code)]
mod adopt_kit;
