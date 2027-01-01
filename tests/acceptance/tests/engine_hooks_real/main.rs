//! Acceptance tests of task 202-engine-hooks-notify with a real wrapper, written from
//! `tasks/202-engine-hooks-notify/spec.md` and `test-cases.md`: the cases 29 to 31. The engine
//! runs in the test process, and every attempt, of a step, of a hook and of a notification,
//! is a real `pero wrapper` that the launcher of the sandbox starts. The cases 1 to 28 are
//! the target `engine_hooks`.
//!
//! The number in a test name is the number of the test case it covers. The module `support`
//! is the frozen file `tests/acceptance/tests/engine_core_real/support.rs`, taken in unchanged
//! (specification, TK3). Its helpers that start a run or read a state, a result or a log
//! build an engine without a history and a key of a step, so `kit` has its own, from the
//! public members of `Real` (design review 1).
//!
//! **Process safety.** The rules of the target `engine_core_real` hold here (specification,
//! TK9; 200 Q1 to Q7):
//!
//! - A test starts a wrapper only through an engine whose launcher is
//!   `pero_acceptance::launcher(&sandbox)`, and awaits only through `within`, so a wrapper
//!   that hangs ends one test on the watchdog and not the test binary.
//! - No test sends a signal, and none makes the product send one.
//! - Every command of a test ends by itself at once: no command sleeps.
//! - When a case fails, nothing is signalled. A wrapper that hangs stays, is found with
//!   `pgrep -fl "pero wrapper"` and is ended by a person.
//! - These tests build the `pero` executable from the tree and start it. A tree with
//!   unfinished code of the crate `pero-engine` does not run them (TK10).
//! - Give a command that runs this test binary a time limit of ten minutes at least, and do
//!   not interrupt it while it runs.
//!
//! **Time.** The clock of the engine is a `ManualClock` at T0; the clock of the wrappers is
//! the clock file of the sandbox, which shows T0 until a test moves it. Case 31 moves both
//! before each later run, the clock of the wrappers first and then that of the engine, so
//! that no attempt ends before it starts (design review 1, finding F11). No test sleeps,
//! reads real time or asserts how long something took.
//!
//! **The workflows.** No workflow text of this target has a result check or the restart
//! setting of a step, and no case resumes, adopts or cancels a run (TK11). The secret value
//! is made up and holds the text `not-real` (TK8).

mod commands;
mod kit;
#[path = "../engine_core_real/support.rs"]
#[allow(dead_code)]
mod support;
