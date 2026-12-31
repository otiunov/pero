//! Acceptance tests of task 200-engine-core with a real wrapper, written from
//! `tasks/200-engine-core/spec.md` and `test-cases.md`: the cases 65 to 72. The engine runs in
//! the test process, and every attempt is a real `pero wrapper` that the launcher of the
//! sandbox starts. The cases 1 to 64 and 91 to 96 are the target `engine_core`.
//!
//! The number in a test name is the number of the test case it covers.
//!
//! **Process safety.** The rules X1 to X11 of task 120-wrapper-run hold here, as the
//! specification of this task reads them (section 9.4, Q1 to Q7):
//!
//! - A test starts a wrapper only through an engine whose launcher is
//!   `pero_acceptance::launcher(&sandbox)`. The product code of the engine awaits
//!   `StartedStep::wait`; the test itself awaits only through `within` and `poll_until`, so a
//!   wrapper that hangs ends one test on the watchdog and not the test binary (Q1).
//! - No test sends a signal, and none makes the product send one except the wrapper's own
//!   stop of a command at its timeout, in case 72. The engine never calls a stop handle (Q2).
//! - Every command of a test step ends by itself within 30 seconds: the one long command is
//!   `exec sleep 25` (Q3).
//! - When a case fails, nothing is signalled: the command ends by itself, and a wrapper that
//!   works ends with it. A wrapper that hangs stays, is found with `pgrep -fl "pero wrapper"`
//!   and is ended by a person (Q5).
//! - These tests build the `pero` executable from the tree and start it. A tree with
//!   unfinished code of the crate `pero-engine` does not run them (Q6).
//! - **Never interrupt this test binary while it runs**, and give a command that runs it a
//!   time limit of ten minutes at least: case 72 passes through a state in which a wrapper
//!   waits for a poll on a clock that only the test moves, and a binary that is cut off there
//!   leaves a wrapper that never ends (Q7).
//!
//! **Time.** The clock of the engine is a `ManualClock` at T0; the clock of the wrappers is
//! the clock file of the sandbox. No test sleeps, reads real time or asserts how long
//! something took. `poll_until` waits for an event of a real process, a file that a command
//! wrote or the end of the run, and its watchdog only ends a failing test.

mod commands;
mod support;
mod timeout;
