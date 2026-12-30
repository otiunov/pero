//! Acceptance tests of task 123-wrapper-log-cap with a real wrapper, written from
//! `tasks/123-wrapper-log-cap/spec.md` and `test-cases.md`: the log of a step whose command
//! writes more than the cap keeps its head and its tail around one note, every version that
//! has the name of the log is whole, and a log that the wrapper gave up is named by the
//! member `log_stop` of the step result, while the command runs to its end.
//!
//! The number in a test name is the number of the test case it covers: the cases 30 to 36 of
//! kind A. The cases without a process, 1 to 22, are the target `wrapper_log_cap_pure`.
//!
//! **Process safety.** The product code under test sends signals to process groups. Section 6
//! of the 120 specification (X1 to X11), section 7 of the 121 specification (XL1 to XL11),
//! section 6 of the 122 specification (XG1 to XG11) and section 8 of the specification of
//! this task (XC1 to XC10) bind every module here, and a breach is a P0 finding:
//!
//! - **No case asks the product for a signal** (XC1). No test sends a signal itself, and no
//!   file of this target names a function or a program that sends one; the commands of the
//!   test steps contain none either. No step of this target is given a timeout or a grace,
//!   and no test makes a stop request: no test holds or asks for a `Stopper`. No test looks
//!   at a process or reads a process id.
//! - Every command of a test step is one of the commands of `test-cases.md`, in `support`,
//!   written exactly as given. Each ends by itself within 30 seconds, also when the test
//!   fails or the product does nothing, and leaves no process behind: every `sleep` runs in
//!   the foreground of its shell (XC4). The two commands with gates, BIG and GIVEUP, leave
//!   with the code 9 when their budget of 200 rounds of a tenth of a second is used up.
//! - **No write into a pipe that nobody reads can block** (XC5). No command writes more to
//!   one stream than an empty pipe takes without a reader, 65 536 bytes, unless the test has
//!   seen everything written before in the log. A log that drops its middle does not show
//!   every line, so a test sees a round by the end of the log, the position behind its last
//!   whole entry, which no drop moves back. For the log that is given up nothing more can be
//!   seen: GIVEUP then writes at most 11 290 bytes to each stream.
//! - **No wrapper of this target waits on the clock** (XC6): no step has a timeout, none is
//!   stopped, and no command leaves a process on a pipe. So every wrapper ends when its
//!   command has ended, on a clock that stands, and also when its test has failed.
//! - A wrapper is started only through `pero_acceptance::launcher`, and a test waits only
//!   with `wait_for` or with `pero_acceptance::wait_wrapper` (120 X10). No test starts
//!   another child.
//! - When a case fails, the wrapper and its step are not signalled: the command ends by
//!   itself, and a wrapper that works ends with it. A wrapper that hangs stays, is found with
//!   `pgrep -fl "pero wrapper"` and is ended by a person (XC7). So a session never interrupts
//!   a running test binary of this target (XC8).
//! - These tests build the `pero` executable from the tree and start it. On a tree that holds
//!   a mutant, a changed condition or unfinished code they are not run (XC3).
//! - Nothing here is a secret or looks like one (XC9).
//!
//! **Time.** No test sleeps, reads real time or asserts how long something took. The clock
//! file of the sandbox stands still between the moves of a test, and a test moves it only
//! while the command waits at a gate and all earlier output is in the log. So the time of
//! every entry, and with it the time of every note, is one the test set, and the bytes of a
//! final log are fixed, whatever the reads of the wrapper were. The watchdog of `wait_for`
//! only ends a failing test.
//!
//! **What a test expects** of a log it computes with code of its own, in `support`: the
//! reference of the conventions of cases 1 to 22, written anew in this target from CF2 to
//! CF4 of the specification. The numbers of the examples (767 entries, seven drops) are not
//! taken from the texts.
//!
//! **Files.** A test works in its sandbox, which is a temporary folder that is removed when
//! the test ends. The folder that case 31 puts at the temporary name of the log is made in
//! the attempt folder of that sandbox. No log of this target has more than 65 536 bytes.
//!
//! A test that uses the launcher runs on the one-thread runtime of Tokio, because
//! `Launcher::start` needs it. Between the start and `wait_wrapper` it calls the blocking
//! `wait_for`, which is sound: nothing else has to run on its thread in between.

mod capped;
mod given_up;
mod support;
mod uncapped;
