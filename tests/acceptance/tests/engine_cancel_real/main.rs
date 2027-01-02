//! Acceptance tests of task 204-engine-cancel with a real wrapper, written from
//! `tasks/204-engine-cancel/spec.md` and `test-cases.md`: the cases 64 to 66. The engine runs
//! in the test process; a wrapper is a real `pero wrapper` that the launcher of the sandbox
//! starts. The cases 1 to 63 and 88 to 104 are the target `engine_cancel`.
//!
//! The number in a test name is the number of the test case it covers.
//!
//! **What runs here.** The module `support` is the frozen file
//! `tests/acceptance/tests/engine_core_real/support.rs`, and the module `seeding` is the
//! frozen file `tests/acceptance/tests/engine_adopt_real/kit.rs` (specification, 13.1 and
//! TX6), both taken in unchanged with `#[path]` and never copied.
//!
//! **Process safety (TX1 to TX5).**
//!
//! - A wrapper is started only through `pero_acceptance::launcher(&sandbox)`: by the engine,
//!   whose launcher is that launcher (cases 64 and 65), and by the test itself, for an attempt
//!   that "an earlier daemon" started (case 66). The test awaits the end of a wrapper that it
//!   started only through `pero_acceptance::wait_wrapper`.
//! - No test sends a signal. The one process that the product is asked to signal in a case is
//!   the wrapper of an attempt that the test caused to start through the launcher of the
//!   sandbox and that is still held: by the run task of the engine of the test (cases 64 and
//!   65), or by the test, which holds its `StartedStep` until `wait_wrapper` (case 66). No
//!   state names a made-up process, and no case gives a run up.
//! - Every command of a test step ends by itself within 30 seconds, also when the test fails
//!   and nothing stops it: a loop counts its turns.
//! - These tests build the `pero` executable from the tree and start it.
//!
//! **Time (TX1, TX4).** The clock of the engine is a `ManualClock` at T0; the clock of the
//! wrappers is the clock file of the sandbox. No test sleeps or reads real time. A test waits
//! for a state that a real process brings with `poll_until`, and for a future with `within`;
//! the watchdogs only end a failing test. The grace of a command passes only when the test
//! moves the clock of the sandbox, which it does at every poll that finds the run
//! unfinished; nothing is asserted about how many moves that takes.

mod cases;
#[path = "../engine_adopt_real/kit.rs"]
#[allow(dead_code)]
mod seeding;
#[path = "../engine_core_real/support.rs"]
#[allow(dead_code)]
mod support;
