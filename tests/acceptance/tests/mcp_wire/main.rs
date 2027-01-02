//! Acceptance tests of task 175-mcp-wire, written from `tasks/175-mcp-wire/spec.md` and
//! `test-cases.md`: the command `pero mcp` in the binary, what it does as a process, and that
//! its standard output holds nothing but the lines of the protocol.
//!
//! The number in a test name is the number of the test case it covers. Every case of kind A
//! has its tests: the cases 1 to 18. The cases 14 and 15 have two forms each and one test for
//! each form, so the target has 20 tests. The cases 19 to 27 are unit tests of the harness
//! file `tests/acceptance/src/conversation.rs`, the cases 28 to 33 unit tests of the crate
//! `pero`, and the cases 34 to 49 are reading and command cases; none of them is here.
//!
//! **What runs here.** A real `pero mcp` process of the build. A test writes its standard
//! input and reads its standard output line by line while it runs, through `Conversation` of
//! the harness. What answers on the socket is a server of the harness in the test process,
//! `Served`, with the stub engine or with a `Canned`; a thread of the case (case 14, form a);
//! a `pero daemon` process of the build (case 18); or nothing at all.
//!
//! **The helpers.** The module `mcp_support` is the frozen file
//! `tests/acceptance/tests/mcp/support.rs` of task 153, taken in unchanged with `#[path]` and
//! never copied: the messages of a client and of the bridge, the texts of its specification,
//! `Canned`, and `On` with `nobody`, `canned` and `stub`. Its helpers that call the bridge in
//! the test process are not used here. The module `support` holds what this task adds: the
//! texts of its specification, the seed `BASE` and the text `HELLO`, which the target `mcp`
//! keeps in a file of cases, and the conventions `say`, `hear`, `ONLY`, `QUIET`, `LINE1`,
//! `NO_CLOCK`, `CANNOT`, `FAILS` and `RESULT`.
//!
//! The rules of the test cases hold for every module:
//!
//! - Every process is started through the harness, with a command that the sandbox of the
//!   case built: `Sandbox::pero`, `Sandbox::run`, `run_closed_stdout`, `Conversation::start`,
//!   `Conversation::start_unread` or `Sandbox::start_daemon`. A case gives such a command at
//!   most one more variable. No file of this target names the executable, and none builds a
//!   process command of its own.
//! - No test starts `pero prune`, and no argument list has `prune` as its first argument that
//!   does not begin with `-`.
//! - No test sends a signal. In the two forms of case 14 the harness hands the termination
//!   signal to its sender, for the one `pero mcp` process that the case started and that the
//!   harness still holds (`Conversation::terminate`).
//! - Time comes from the clock file of the sandbox. No test moves it, none sleeps and none
//!   measures time. A test waits only inside the functions of the harness and through
//!   `wait_for`, whose watchdog only ends a failing test. The one other wait is that of the
//!   thread of case 14 on a channel whose other end the test holds: it ends when the test
//!   lets go, and also when the test ends with a failure.
//! - What stands in for the daemon reads a request whole before it does anything else:
//!   `Served` and a `pero daemon` process do, and the thread of case 14 reads the head up to
//!   the empty line and then the body of the length that the head names.
//! - No network. The only sockets are Unix sockets at the socket path of a `Sandbox`, in its
//!   temporary folder, which the sandbox removes.
//! - A message is read with `serde_json` and compared as a value, never as bytes: the order
//!   of the members of an object is free. A cause that the system words is never compared: a
//!   case compares the start of a text. A text that only the stub engine or the skeleton
//!   gives is never a literal: the case asks the server itself (`On::direct`).
//! - Every case that talks to a `pero mcp` process ends it with `end` and checks `ONLY`: the
//!   whole standard output of the process is exactly the lines that the case heard while the
//!   process ran, each followed by one line feed, and each of them is one JSON object whose
//!   `jsonrpc` is `2.0`. Where the row of a case names another standard output, the row wins
//!   (design review 1, P3-5).
//! - No process and no thread is left behind: a conversation is ended by its test, a daemon
//!   with `terminate`, a `Served` with `stop`, and the thread of case 14 is joined. When a
//!   test fails, the drop of a conversation and of a daemon ends its process.
//! - No test depends on the user that runs it: a seed names the user id of the test itself.
//!   None is skipped by a condition, and none is ignored. Every test runs on Linux and on
//!   macOS.
//! - Every name of a secret is made up, and no test has a value of a secret.

mod ends;
mod help;
mod lines;
#[path = "../mcp/support.rs"]
#[allow(dead_code)]
mod mcp_support;
mod process;
mod support;
mod talks;
