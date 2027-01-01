//! Acceptance tests of task 206-engine-notify-without-run with a real wrapper, written from
//! `tasks/206-engine-notify-without-run/spec.md` and `test-cases.md`: the cases 27 and 28. The
//! engine runs in the test process, and every command of a notice is a real `pero wrapper`
//! that the launcher of the sandbox starts. The cases 1 to 26 are the target `engine_notice`.
//!
//! The number in a test name is the number of the test case it covers. The module `support`
//! is the frozen file `tests/acceptance/tests/engine_core_real/support.rs`, taken in unchanged
//! (specification, TN3): the engine of a case is `Real::engine()` of that file, whose store is
//! the `FileStore` of the sandbox, which is what gives it `notify_failed`. The module `told`
//! is the file of the target `engine_notice` that holds the two defaults which the person may
//! still change, the name of the variable that carries the text (A2) and the variables that a
//! command of a notice does not get (A3), so that they are written once for both targets.
//!
//! **Process safety.** The rules of the target `engine_core_real` hold here (specification,
//! TN8; 200 Q1 to Q7):
//!
//! - A test starts a wrapper only through an engine whose launcher is
//!   `pero_acceptance::launcher(&sandbox)`, and awaits only through `within`, so a wrapper
//!   that hangs ends one test on the watchdog and not the test binary.
//! - No test sends a signal, and none makes the product send one.
//! - Every command of a test ends by itself at once: no command sleeps.
//! - When a case fails, nothing is signalled. A wrapper that hangs stays, is found with
//!   `pgrep -fl "pero wrapper"` and is ended by a person.
//! - These tests build the `pero` executable from the tree and start it. A tree with
//!   unfinished code of the crate `pero-engine` does not run them (TN9).
//! - Give a command that runs this test binary a time limit of ten minutes at least, and do
//!   not interrupt it while it runs.
//!
//! **Time.** The clock of the engine is a `ManualClock` at T0; the clock of the wrappers is
//! the clock file of the sandbox, which shows T0. No test moves a clock, sleeps, reads real
//! time or asserts a time.
//!
//! **What a command shows.** The place of a command, with its log, is gone when the call
//! answers. So a command shows what it saw by writing a file into its working directory.
//! The secret value is made up and holds the text `not-real` (TN7).

mod commands;
#[path = "../engine_core_real/support.rs"]
#[allow(dead_code)]
mod support;
#[path = "../engine_notice/told.rs"]
mod told;
