//! Acceptance tests of task 153-mcp, written from `tasks/153-mcp/spec.md` and `test-cases.md`:
//! the `pero mcp` bridge in `pero-api`, the module `pero_api::mcp`, which serves the commands
//! of the daemon to an agent as tools of the Model Context Protocol, one JSON object on a
//! line, in both eras of the protocol.
//!
//! The number in a test name is the number of the test case it covers. Every case of kind A
//! has its tests: the cases 1 to 67. A case with several forms has one test for each form, and
//! the name says which. The cases of kind U, R, C and F are not here. One test is not a case
//! of the list: the form that finding F9 of design review 1 gives for case 47 (`call`).
//!
//! How the bridge runs (specification, 5.1; test cases, “Conventions”):
//!
//! - In the test process: a test calls `pero_api::mcp::mcp` with a `Client` on the socket of a
//!   `Sandbox`, a reader that holds the input in memory and a writer of the target that keeps
//!   every call of `write` and of `flush`, inside `within` of the harness, on a runtime of the
//!   flavor `local`. The task does not wire the command into the binary, so no test starts a
//!   process.
//! - What answers is a server of the harness in the test process, `Served`, with the stub
//!   engine or with `Canned`, a `Dispatch` of this target that answers with a status and a
//!   body of the case and records every request. Many cases have nothing on the socket.
//!
//! What a test of this target may check:
//!
//! - Every text of section 5 of the specification is the interface of the task and is
//!   compared whole: the errors of 5.2, the results of 5.3, `INSTRUCTIONS`, `NOTE` and `LARGE`.
//! - A text that `serde_json` or the operating system words is never a literal: the sentence
//!   of an answer that does not read is computed as the specification builds it
//!   (`support::unread`), and the sentence of a request without an answer is compared by how
//!   it starts.
//! - No two messages are compared as bytes. A message is read with `serde_json` and compared
//!   as a value, so the order of the members of an object is free (5.2).
//! - No text that only the model of the stub gives is compared. What the bridge passes on is
//!   compared with what the same server answers to the same request of the test itself
//!   (`support::On::direct`). No test rests on what 159 (design review 1, F2), 151, 155, 156
//!   or 158 name as the stub's own.
//! - Every test checks that every write of the bridge is clean (`support::clean`).
//!
//! The rules of the test cases hold for every module:
//!
//! - No test starts a process and none starts a daemon. No test names the executable or builds
//!   a process command. No test sends a signal.
//! - No test uses the network. The only sockets are Unix sockets of a `Sandbox`, in its
//!   temporary folder.
//! - No test sleeps and none measures time: the bridge waits for nothing. The waits are those
//!   of `Served`, of `wait_for` in case 62, of `http_request` and of `within`, which have the
//!   watchdog of the harness.
//! - The bridge reads its input on the thread of the test, and the watchdog of `within`
//!   cannot end a read that blocks. So no reader of a test blocks: every reader answers at
//!   once, from memory.
//! - No test depends on the user that runs it: a seed names the user id of the test itself,
//!   whatever it is.
//! - The stub reads and writes no file; every path of a seed or of a body is a text.
//! - Every name of a secret is made up, and no test has a value of a secret.
//! - Every case runs wherever the target is built, on Linux and on macOS, as any user. None is
//!   skipped by a condition, and none is ignored.
//! - No file of another target is included: the helpers are in `support`.

mod arguments;
mod call;
mod errors;
mod legacy;
mod lines;
mod modern;
mod no_answer;
mod shape;
mod stub;
mod support;
mod version;
