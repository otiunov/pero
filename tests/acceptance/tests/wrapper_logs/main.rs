//! Acceptance tests of task 121-wrapper-logs with a real wrapper, written from
//! `tasks/121-wrapper-logs/spec.md` and `test-cases.md`: the wrapper takes the standard output
//! and the standard error of the command of a step through two pipes and writes them to the
//! log file of the attempt, with the time of the clock and the stream marker on every entry,
//! and with the secret values masked.
//!
//! The number in a test name is the number of the test case it covers: the cases 51 to 74
//! and 134 of kind A. The cases without a process, 1 to 45 and 130 to 133, are the target
//! `wrapper_logs_pure`.
//!
//! **Process safety.** The product code under test sends signals to process groups. Section 6
//! of the 120 specification (X1 to X11) and section 7 of the 121 specification (XL1 to XL11)
//! bind every module here, and a breach is a P0 finding:
//!
//! - No test sends a signal itself: none calls `pero_platform::send_signal`, and no test and
//!   no command of a test step runs `kill`, `pkill` or `killall` (120 X2). No test looks at a
//!   process or reads a process id.
//! - A test asks the product to signal only what the test itself started and still holds
//!   (120 X3): in cases 63 to 65 it lets a wrapper stop the step that the test started, and
//!   in cases 66 and 69 it calls `Stopper::request_stop` on a stopper of a `StartedStep` that
//!   it started and has not yet given to `wait_wrapper`. Nothing else is stopped.
//! - Every command of a test step is one of the commands of `test-cases.md`, in `support`,
//!   written exactly as given. Each ends by itself within 30 seconds, also when the test
//!   fails or the product does nothing, and so does everything that a command leaves behind
//!   (XL3). That holds with a wrapper that reads nothing too: no command writes more to one
//!   stream than an empty pipe takes without a reader, 65 536 bytes, unless the test has seen
//!   everything written before in the log. The command BIG writes its rounds of at most
//!   11 490 bytes only after the test has seen the round before in the log file, and leaves
//!   with the code 9 when its budget of 200 rounds of a tenth of a second is used up.
//! - A process that a command leaves behind (cases 67 and 68) is never signalled and never
//!   looked at; it ends by itself.
//! - A wrapper is started only through `pero_acceptance::launcher`, and a test waits only
//!   with `wait_for` or with `pero_acceptance::wait_wrapper` (120 X10). One test starts one
//!   other child itself: case 134 runs `/bin/sh -c` with its own test command, which ends at
//!   once, writes one file, starts nothing and signals nothing, and collects it with
//!   `std::process::Command::status` (XL11).
//! - No case stops a step in which a process outlives the shell (XL5), and no case writes
//!   more than 1 MiB into a log (XL6): the largest log is that of case 58, 274 651 bytes.
//! - When a case fails, the wrapper and its step are not signalled: the command ends by
//!   itself, and a wrapper that works ends with it. A wrapper that hangs stays, is found with
//!   `pgrep -fl "pero wrapper"` and is ended by a person (XL7).
//! - These tests build the `pero` executable from the tree and start it. On a tree that holds
//!   a mutant, a changed condition or unfinished code they are not run (XL2, 120 X7).
//! - Every value to mask is made up and holds the text `not-real`, or is a short word (XL9).
//!
//! **Time.** No test sleeps, reads real time or asserts how long something took. The clock
//! file of the sandbox stands still between the moves of a test, so every time in a log and
//! in a result is a time the test set. The watchdog of `wait_for` only ends a failing test.
//!
//! **The log** is read as section 8.3 of the specification says, in `support::read_log`. A
//! look at a log file that does not exist yet counts as no lines, and “wait until the log has
//! n lines” keeps waiting.
//!
//! A test that uses the launcher runs on the one-thread runtime of Tokio, because
//! `Launcher::start` needs it. Between the start and `wait_wrapper` it calls the blocking
//! `wait_for`, which is sound: nothing else has to run on its thread in between.

mod capture;
mod failures;
mod stop;
mod support;
