//! Acceptance tests of task 203-engine-rerun-attention with a real wrapper, written from
//! `tasks/203-engine-rerun-attention/spec.md` and `test-cases.md`: the cases 46 to 48. The
//! engine runs in the test process; a wrapper is a real `pero wrapper` that the launcher of
//! the sandbox starts. The cases 1 to 45 and 69 to 75 are the target `engine_adopt`.
//!
//! The number in a test name is the number of the test case it covers.
//!
//! **What runs here.** The module `support` is the frozen file
//! `tests/acceptance/tests/engine_core_real/support.rs`, taken in unchanged with `#[path]`
//! (TA2, and the convention of the frozen `_real` targets of the engine). What it
//! lacks is in `kit`: the seeding of a run as an earlier daemon left it, through a
//! `FileStore` of its own over the data root of the sandbox (specification, TA3), and the
//! start of a wrapper that no engine started.
//!
//! **Process safety (TA11, TA12).**
//!
//! - A wrapper is started only through `pero_acceptance::launcher(&sandbox)`: by the test
//!   itself, for an attempt that "an earlier daemon" started, and by the engine, whose
//!   launcher is that launcher. The test awaits the end of a wrapper that it started only
//!   through `pero_acceptance::wait_wrapper`.
//! - No test sends a signal, and none makes the product send one.
//! - Every command of a test step ends by itself within a bound that the command holds. The
//!   one command that waits, in case 47, waits for a file, counts its turns and gives up
//!   after 600 of them. No case relies on a timeout: a wrapper under the stopped clock of the
//!   sandbox never reaches one.
//! - When a case fails, nothing is signalled: the command ends by itself, and a wrapper that
//!   works ends with it.
//! - These tests build the `pero` executable from the tree and start it.
//!
//! **Time (TA13).** The clock of the engine is a `ManualClock` at T0; the clock of the
//! wrappers is the clock file of the sandbox. No test sleeps or reads real time. A test
//! awaits only through `pero_acceptance::within` and `wait_wrapper`, whose watchdogs only end
//! a failing test, and it moves the clock of the engine only after the wrapper has ended.

mod cases;
mod kit;
#[path = "../engine_core_real/support.rs"]
#[allow(dead_code)]
mod support;
