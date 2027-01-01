//! Acceptance tests of task 201-engine-retries-check with a real wrapper, written from
//! `tasks/201-engine-retries-check/spec.md` and `test-cases.md`: the cases 26 and 27. The
//! engine runs in the test process, and every attempt is a real `pero wrapper` that the
//! launcher of the sandbox starts. The cases 1 to 25 are the target `engine_retries`.
//!
//! The number in a test name is the number of the test case it covers. The module `support`
//! is the frozen file `tests/acceptance/tests/engine_core_real/support.rs`, taken in unchanged
//! (specification, TH3). Its helpers for a result and for a log serve attempt 1 only, so
//! `retries` reads the result and the log of a later attempt through the store itself.
//!
//! **Process safety.** The rules of the target `engine_core_real` hold here (specification,
//! TH9; 200 Q1 to Q7):
//!
//! - A test starts a wrapper only through an engine whose launcher is
//!   `pero_acceptance::launcher(&sandbox)`, and awaits only through `within` and
//!   `poll_until`, so a wrapper that hangs ends one test on the watchdog and not the test
//!   binary.
//! - No test sends a signal, and none makes the product send one.
//! - Every command of a test step ends by itself at once: no command sleeps.
//! - When a case fails, nothing is signalled. A wrapper that hangs stays, is found with
//!   `pgrep -fl "pero wrapper"` and is ended by a person.
//! - These tests build the `pero` executable from the tree and start it. A tree with
//!   unfinished code of the crate `pero-engine` does not run them (TH10).
//! - Give a command that runs this test binary a time limit of ten minutes at least, and do
//!   not interrupt it while it runs.
//!
//! **Time.** The clock of the engine is a `ManualClock` at T0; the clock of the wrappers is
//! the clock file of the sandbox, which shows T0 until a test moves it. No test sleeps, reads
//! real time or asserts how long something took. `poll_until` waits for a state that a real
//! process brings, and its watchdog only ends a failing test (TH1, TH5).
//!
//! **The workflows.** No workflow text of this target has a result check, a hook, a
//! notification or the restart setting of a step (TH11), and no line of these files spells
//! one of those keys with its colon.

mod retries;
#[path = "../engine_core_real/support.rs"]
#[allow(dead_code)]
mod support;
