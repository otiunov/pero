//! Acceptance test of task 207-engine-rerun-reuse with a real wrapper, written from
//! `tasks/207-engine-rerun-reuse/spec.md` and `test-cases.md`: case 58, the one thing of the
//! task that needs a real command, which reads a file of a reused step through
//! `PERO_INPUTS_DIR`. The engine runs in the test process, and every attempt is a real
//! `pero wrapper` that the launcher of the sandbox starts. The cases 1 to 57 and 59 to 65
//! are the target `engine_rerun`.
//!
//! The number in a test name is the number of the test case it covers. The module `support`
//! is the frozen file `tests/acceptance/tests/engine_core_real/support.rs`, taken in unchanged
//! with `#[path]`, never as a copy (specification, 11.1).
//!
//! **Process safety.** The rules of the target `engine_core_real` hold here (specification,
//! 11.3; 200 Q1 to Q7):
//!
//! - A test starts a wrapper only through an engine whose launcher is
//!   `pero_acceptance::launcher(&sandbox)`, and awaits only through `within`, so a wrapper
//!   that hangs ends one test on the watchdog and not the test binary.
//! - No test sends a signal, and none makes the product send one.
//! - Every command of the test ends by itself at once: no command sleeps.
//! - When the case fails, nothing is signalled. A wrapper that hangs stays, is found with
//!   `pgrep -fl "pero wrapper"` and is ended by a person.
//! - The test builds the `pero` executable from the tree and starts it. A tree with
//!   unfinished code of the crate `pero-engine` does not run it, and this target is run only
//!   when the target `engine_rerun` is green on that tree (TR9).
//! - Give a command that runs this test binary a time limit of ten minutes at least, and do
//!   not interrupt it while it runs.
//!
//! **Time.** The clock of the engine is a `ManualClock`, which the test moves once, by one
//! second, between the end of the base and the call of `rerun`, so that the new run gets
//! another id. The clock of the wrappers is the clock file of the sandbox, which shows T0.
//! The test does not sleep, reads no real time and asserts no time.
//!
//! **What is not here.** The known limit KL10, a command that writes through the link of a
//! reused step, has no case: a frozen test would turn a limit into a promise.

mod reads;
#[path = "../engine_core_real/support.rs"]
#[allow(dead_code)]
mod support;
