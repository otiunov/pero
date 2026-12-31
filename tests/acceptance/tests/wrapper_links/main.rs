//! Acceptance tests of task 124-wrapper-links with a real wrapper, written from
//! `tasks/124-wrapper-links/spec.md` and `test-cases.md`: the wrapper never writes through a
//! link in the attempt folder. The temporary file of its log and the temporary file of its
//! step result are always files that the wrapper creates itself; what has one of the two
//! temporary names and is no folder is removed as a name and never opened; a folder there
//! fails the call and stays; and the names of the log and of the result are given by a
//! rename, which replaces a link and never follows it.
//!
//! The number in a test name is the number of the test case it covers: the cases 20 to 28 of
//! kind A. The cases 20 and 21 have one test for each entry that they stage, with the letter
//! of the entry behind the number: 16 tests. The cases without a `pero` process, 1 to 17,
//! are the target `wrapper_links_pure`.
//!
//! **Process safety.** The product code under test sends signals to process groups. Section 6
//! of the 120 specification (X1 to X11), section 7 of the 121 specification (XL1 to XL11),
//! section 6 of the 122 specification (XG1 to XG11), section 8 of the 123 specification (XC1
//! to XC10) and section 8 of the specification of this task (XN1 to XN13) bind every module
//! here, and a breach is a P0 finding:
//!
//! - **No case asks the product for a signal** (XN1). No test sends a signal itself, and no
//!   file of this target names a function or a program that sends one; the commands of the
//!   test steps contain none either. No step of this target is given a timeout or a grace,
//!   and no test makes a stop request: no test holds or asks for a `Stopper`. No test looks
//!   at a process or reads a process id.
//! - Every command of a test step is one of the five commands of `test-cases.md`, in
//!   `support`, written exactly as given. Each ends by itself, at once, also when the test
//!   fails or the product does nothing, and leaves no process behind: none has a `sleep`, a
//!   gate or a wait (XN4). Two are one or two calls of `echo`; three start `ln` twice and
//!   then run a loop of 2 000 rounds that only prints.
//! - **No write into a pipe that nobody reads can block** (XN5). The most that a command
//!   writes to one stream is 20 000 bytes, to standard output; an empty pipe takes 65 536.
//! - **No wrapper of this target waits on the clock** (XN6): no step has a timeout, none is
//!   stopped, and no command leaves a process on a pipe. So every wrapper ends when its
//!   command has ended, on a clock that stands, and also when its test has failed.
//! - **No named pipe, no socket and no device** is put into the attempt folder of a wrapper,
//!   by a test or by a command (XN7): a wrapper at fault would wait in an open for ever, and
//!   nothing ends a wrapper that hangs. The one case of this task with a named pipe is case
//!   6, in the target without a `pero` process.
//! - A wrapper is started only through `pero_acceptance::launcher`, and a test waits only
//!   with `pero_acceptance::wait_wrapper` (120 X10). No test starts another child.
//! - When a case fails, the wrapper and its step are not signalled: the command ends by
//!   itself, and a wrapper that works ends with it. A wrapper that hangs stays, is found
//!   with `pgrep -fl "pero wrapper"` and is ended by a person (XN10). So a session never
//!   interrupts a running test binary of this target (XN11).
//! - These tests build the `pero` executable from the tree and start it. On a tree that holds
//!   a mutant, a changed condition or unfinished code they are not run (XN3).
//! - Nothing here is a secret or looks like one.
//!
//! **Every link leads into a folder of the test (XN9).** A case makes the folders `work`,
//! `attempt` and `outside` below the apps root of a sandbox of its own. Every link, whether
//! the test stages it or the command of the step makes it, is at a name in `attempt` and
//! leads into `outside`, a dangling one to a free name there. The test takes a picture of
//! `outside` at its start, every entry with its kind, its bytes and its number of names, and
//! compares it at its end: that is how a case shows that nothing outside the attempt folder
//! was written. No test needs root or a second user, and none changes the mode of a folder.
//!
//! **A look before every read (XN8).** The test waits for the end of the wrapper process
//! first and looks at the files afterwards. It never waits for the result file by its name:
//! in some cases the test itself has put a link at that name. Where a case expects a regular
//! file at a name, the test first looks at the name without following a link and fails when
//! the name holds anything else; only then does it read.
//!
//! **A case that cannot stage what it needs fails** with a message that says so. A command
//! that cannot make its links leaves with the code 7, which fails its case. No case ends as
//! passed without having run.
//!
//! **Time.** No test sleeps, reads real time or asserts how long something took. The clock
//! file of the sandbox is never moved: it stands at T0, so the time of every entry of a log
//! is T0 and the bytes of every log are fixed. The watchdog of the harness only ends a
//! failing test.
//!
//! **Files.** A test works in its sandbox, which is a temporary folder that is removed when
//! the test ends. Every case keeps less than 1 MiB in it (XN13).
//!
//! A test that uses the launcher runs on the one-thread runtime of Tokio, because
//! `Launcher::start` needs it. Between the start and the end it calls the blocking wait of
//! the harness inside `wait_wrapper`, which is sound: nothing else has to run on its thread
//! in between.

mod failures;
mod planted;
mod staged;
mod support;
