//! Acceptance tests of task 122-wrapper-grace-group, written from
//! `tasks/122-wrapper-grace-group/spec.md` and `test-cases.md`: the wait of the wrapper after
//! the termination signal covers every process of the group of its step, not the shell alone,
//! and the group is ended by force only when the grace has passed.
//!
//! The number in a test name is the number of the test case it covers: the cases 1 to 5 of
//! kind A. The others are unit tests of the crate `pero-wrapper`, points of the code review
//! and commands of the developer and of the integration tester. The filter `case_1` selects
//! case 1 and no other test, which command case 61 relies on. No case is skipped on either
//! system: each of the five runs on Linux and on macOS (specification, 7.4).
//!
//! **Process safety.** The product code under test sends signals to process groups. Section 6
//! of the 120 specification (X1 to X11), section 7 of the 121 specification (XL1 to XL11) and
//! section 6 of the specification of this task (XG1 to XG11) bind every module here, and a
//! breach is a P0 finding:
//!
//! - No test sends a signal itself, and no file of this target names a function or a program
//!   that sends one; the commands of the test steps contain none either (XG2).
//! - A test asks the product to signal only what the test itself started and still holds
//!   (120 X3): in cases 1, 2 and 4 it lets a wrapper stop the step that the test started, and
//!   in case 3 it asks twice through a `Stopper` of a `StartedStep` that it started and has
//!   not yet given to `wait_wrapper`. The stop function at the root of `pero-wrapper`, the one
//!   that takes a `ProcessRef`, is called nowhere, and no test builds or changes a
//!   `ProcessRef`.
//! - A process id that a test reads from a file (`shell.txt`, `child.txt`) is only looked up
//!   with `pero_platform::process_start` and `process_is_alive`. It is never given to
//!   anything that could signal (XG10).
//! - Every command of a test step is one of the three commands of `test-cases.md`, in
//!   `support`, written exactly as given. Each ends by itself after at most 200 rounds of a
//!   tenth of a second, 23 seconds as measured, whatever the wrapper does, and so does the
//!   process that it leaves when its shell dies (XG5).
//! - A wrapper is started only through `pero_acceptance::launcher`, and a test waits only
//!   with `wait_for` or with `pero_acceptance::wait_wrapper` (XG10).
//! - **A wrapper that waits for its group does not end by itself under a clock that stands**
//!   (XG7): it learns that the group is empty only at a poll on the clock. So every case that
//!   starts a wrapper runs everything between the start and `wait_wrapper` inside
//!   `support::checked`. When the checks of a case fail, `checked` moves the clock forward,
//!   look after look, until the wrapper process has ended, and only then lets the failure go
//!   on (TR1 to TR3). It moves the clock and reads the state of one process, and nothing else.
//! - What is still left: the wrapper of a test process that was ended from outside while its
//!   step waited, and a wrapper that hangs for a fault of its own. Neither is signalled; it
//!   is found with `pgrep -fl "pero wrapper"` and ended by a person (XG7, XG8). So a session
//!   never interrupts a running test binary of this target.
//! - These tests build the `pero` executable from the tree and start it. On a tree that holds
//!   a mutant, a changed condition or unfinished code they are not run (XG6).
//!
//! **Time.** No test sleeps, reads real time or asserts how long something took. The clock
//! file of the sandbox stands still between the moves of a test, so a wrapper that waits for
//! its group does not poll until the test moves the clock, and every time in a result and in
//! a log is a time the test set. A test learns what the processes of its step do from files
//! that the command writes. The watchdog of `wait_for` only ends a failing test.
//!
//! A test that uses the launcher runs on the one-thread runtime of Tokio, because
//! `Launcher::start` needs it. Between the start and `wait_wrapper` it calls the blocking
//! `wait_for`, which is sound: nothing else has to run on its thread in between.

mod output;
mod poll;
mod request;
mod support;
mod wait;
