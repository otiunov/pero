//! Acceptance tests of task 152-cli, written from `tasks/152-cli/spec.md` and `test-cases.md`:
//! the first slice of the CLI in `pero-api`, the module `pero_api::cli`, with the commands
//! `status`, `reload`, `secrets` and `vars`, the option `--json` of every client command, the
//! check of the version of the daemon and the text that is safe for a terminal.
//!
//! The number in a test name is the number of the test case it covers. Every case of kind A
//! has one test: the cases 1 to 52. The cases 53 to 57 (kind U), 58 to 61 (kind R), 62 to 64
//! (kind C) and 65 to 67 (kind F) are not here. One test has no number: the case that finding
//! P3-3 of design review 1 gives for the second request of a reload (`version`).
//!
//! How the commands run (specification, section 7):
//!
//! - `status`, `reload`, `secrets` and `vars` run in the test process: a test calls the
//!   function of `pero_api::cli` with a `Client` on the socket of a `Sandbox` and a writer of
//!   its own, inside `within` of the harness, on a runtime of the flavor `local`. Arguments
//!   are parsed by a wrapper of this target, a `clap::Parser` that flattens the argument type.
//! - `pero run` runs as a process, through `Sandbox::pero` and nothing else (`run`). No file
//!   of this target names the executable, builds a process command of its own or starts
//!   `pero` by its name.
//! - What answers is a server of the harness in the test process, `Served`, with the stub
//!   engine or with `Canned`, a `Dispatch` of this target that answers with a status and a
//!   body of the case and records every request.
//!
//! What a test of this target may check:
//!
//! - A text that a command writes for a person is the interface of the task and is compared
//!   byte for byte.
//! - No text that only the model of the stub gives is compared. A message of an error of the
//!   stub is never a literal: it is the message that the same server gives to the same request
//!   (`support::On::msg`). A message that the case itself seeded, such as the finding of an
//!   unreadable path, is compared whole (155, F3).
//! - No test rests on what 159 (design review 1, F2), 151, 155, 156 or 158 name as the stub's
//!   own: not the status in an answer of a start, not a second start, not the interval of a
//!   run, not the entry of a folder that a seed does not state. Every folder-managed space
//!   that a test reloads has its folder stated in the seed. The two defaults of the seed that
//!   case 7 shows are taken from the answer of the same request (design review 1, P3-5).
//!
//! The rules of the test cases hold for every module:
//!
//! - No test starts a daemon. The only process that a test starts is `pero run`, in the cases
//!   47 to 52, and no test sends a signal.
//! - No test uses the network. The only socket is the Unix socket of a `Sandbox`, in its
//!   temporary folder.
//! - No test sleeps and none measures time: no command of this slice waits. The waits are
//!   those of `Served`, of `Sandbox::run`, of `http_request` and of `within`, which have the
//!   watchdog of the harness. The process of the cases 47 to 52 gets its clock file from the
//!   sandbox, as every process of the harness does.
//! - No test depends on the user that runs it: a seed names the user id of the test itself,
//!   whatever it is.
//! - The stub reads and writes no file; every path of a seed or of a body is a text.
//! - Every name of a secret is made up, and no test has a value of a secret.
//! - Every case runs wherever the target is built, on Linux and on macOS, as any user. None is
//!   skipped by a condition, and none is ignored.
//! - No file of another target is included: the helpers are in `support`.

mod arguments;
mod reload_canned;
mod reload_empty;
mod reload_stub;
mod run;
mod secrets_vars;
mod status;
mod support;
mod version;
