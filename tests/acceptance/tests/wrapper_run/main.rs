//! Acceptance tests of task 120-wrapper-run, written from `tasks/120-wrapper-run/spec.md` and
//! `test-cases.md`: the wrapper runs the command of a step in its own process group, enforces
//! the timeout with the termination signal, the wait and the kill of the group, and stops the
//! command on a request.
//!
//! The number in a test name is the number of the test case it covers. The cases of kind A
//! are 1 to 22; the others are unit tests of the crate `pero-wrapper`, points of the code
//! review and commands of the developer and of the integration tester.
//!
//! **Process safety.** The product code under test sends signals to process groups. Section 6
//! of the specification (X1 to X11) binds every module here, and a breach is a P0 finding:
//!
//! - No test sends a signal itself: none calls `pero_platform::send_signal`, and no test and
//!   no command of a test step runs `kill`, `pkill` or `killall` (X2).
//! - A test asks the product to signal only what the test itself started and still holds
//!   (X3): it lets a wrapper stop the step that the test started; it calls
//!   `Stopper::request_stop` on a stopper of a `StartedStep` that it started and has not yet
//!   given to `wait_wrapper`; and it calls the public `pero_wrapper::request_stop` only with
//!   the unchanged value of `StartedStep::process()` of such a step (case 18, the one place).
//!   No test builds or changes a `ProcessRef`.
//! - A process id that a test reads from a file (`child.txt`, `shell.txt`, `wpid.txt` and the
//!   like) is only compared, or looked up with `pero_platform::process_start` and
//!   `process_is_alive`. It is never signalled and never given to the product (X1).
//! - Every command of a test step ends by itself within 30 seconds, also when the test fails
//!   or the product does nothing: no `sleep` longer than 25, and the one loop, in GATE, gives
//!   up after 200 rounds (X5). The commands are those of `test-cases.md`, in `support`.
//! - A `pero` process is started only through `Sandbox` or through `pero_acceptance::launcher`,
//!   and a test waits only with `wait_for` or a function of the harness that uses it. No test
//!   awaits `StartedStep::wait`: `pero_acceptance::wait_wrapper` does that, after `wait_for`
//!   has seen that the wrapper process has ended (X10).
//! - When a case fails, the wrapper and its step are not signalled: the command ends by
//!   itself, and a wrapper that works ends with it. A wrapper that hangs stays, is found with
//!   `pgrep -fl "pero wrapper"` and is ended by a person (X9).
//! - These tests build the `pero` executable from the tree and start it. On a tree that holds
//!   a mutant, a changed condition or unfinished code of sections 5.5, 5.7 and 5.8 they are
//!   not run (X7).
//!
//! **Time.** No test sleeps, reads real time or asserts how long something took. A timeout
//! and a grace pass because the test moves the clock file of its sandbox; the watchdog of
//! `wait_for` only ends a failing test. The clock is moved only where a case says so, so every
//! time that is compared is a time the test set.
//!
//! **The interim.** No test asserts the interim of decision D4, the wait after the
//! termination signal that covers only the shell. Case 14, the one case in which a process
//! outlives its shell during a stop, asserts only what holds with and without it.
//!
//! A test that uses the launcher runs on the one-thread runtime of Tokio, because
//! `Launcher::start` needs it. Between the start and `wait_wrapper` it calls the blocking
//! `wait_for`, which is sound: nothing else has to run on its thread in between.

mod daemon_gone;
mod groups;
mod stop_request;
mod support;
mod time;
mod timeout;
