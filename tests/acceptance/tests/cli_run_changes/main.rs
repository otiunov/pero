//! Acceptance tests of task 167-cli-run-changes, written from
//! `tasks/167-cli-run-changes/spec.md` and `test-cases.md`: `pero run` with `--param`, and the
//! commands `pero rerun`, `pero resume` and `pero cancel`, in the module `pero_api::cli`.
//!
//! The number in a test name is the number of the test case it covers. Every case of kind A
//! has one test: the cases 1 to 38 and 61 to 65, 43 in all. The cases 39 to 43 (kind U), 44 to
//! 49 (kind R), 50 to 53 (kind C) and 54 to 60 and 66 to 70 (kind F) are not here.
//!
//! How the commands run (specification, section 7):
//!
//! - In the cases 1 to 38 a command is a function call in the test process: a test calls the
//!   function of `pero_api::cli` with a `Client` on the socket of a `Sandbox` and a writer of
//!   its own, inside `within` of the harness, on a runtime of the flavor `local`. Arguments are
//!   parsed by the wrapper of `support`, which is the grammar that the binary puts behind
//!   `pero <command>`. `pero rerun`, `pero resume` and `pero cancel` are only called this way:
//!   the binary has them from 172 on.
//! - The cases 61 to 65 start the binary, for `pero run --param`, through `Sandbox::pero` and
//!   nothing else (`binary`). No file of this target names the executable, builds a process
//!   command of its own or starts `pero` by its name.
//! - What answers is a server of the harness in the test process, `Served`, with the stub
//!   engine or with `Canned` of `support`, which answers with a status and a body of the case
//!   and records every request.
//!
//! The helpers of 152 are taken in unchanged with `#[path]`, never as a copy: the module
//! `support` is `tests/acceptance/tests/cli/support.rs`. What this target needs beyond it is
//! in `kit`.
//!
//! What a test of this target may check:
//!
//! - A text that a command writes for a person is the interface of the task and is compared
//!   byte for byte.
//! - No text that only the model of the stub gives is compared. A message of an error of the
//!   stub is never a literal: it is the message that the same server gives to the same request
//!   (`support::On::msg`).
//! - No test rests on what design review 1 of 159 (F2) and 152, section 11, name as the stub's
//!   own: not a second resume; not the status in an answer of a resume, of a cancel or of a
//!   start; not that a created run stays `queued`; not the parameters of a rerun; not the limit
//!   on parallel runs outside the states of 159, LM2; not a base of a rerun that is `queued` or
//!   needs attention; not a NUL in a value, and not which of two faulty parameters an answer
//!   names; not the texts of 159, section 5.5; not that nothing is recorded behind `internal`;
//!   not the interval of a started run; and not the value of `RUN_ID_TRIES`. So every test that
//!   sends a faulty parameter sends exactly one, the test of the limit has one seeded run that
//!   is `running` and no other unfinished run, the base of every accepted rerun is the finished
//!   run `DONE`, and behind `internal` a test asks the server nothing more.
//!
//! The rules of the test cases hold for every module:
//!
//! - No test starts a daemon. The only process that a test starts is `pero run`, in the cases
//!   61 to 65, and no test sends a signal.
//! - No test uses the network. The only socket is the Unix socket of a `Sandbox`, in its
//!   temporary folder.
//! - No test sleeps and none measures time: no command of this task waits. The waits are those
//!   of `Served`, of `Sandbox::run`, of `http_request` and of `within`, which have the watchdog
//!   of the harness. The process of the cases 61 to 65 gets its clock file from the sandbox, as
//!   every process of the harness does.
//! - No test depends on the user that runs it: a seed names the user id of the test itself,
//!   whatever it is, and no file of the target holds a user id.
//! - The stub reads and writes no file; every path of a seed or of a body is a text.
//! - No test has a value of a secret. The value `not-for-the-output` of case 33 is a made-up
//!   text of a parameter.
//! - Every case runs wherever the target is built, on Linux and on macOS, as any user. None is
//!   skipped by a condition, and none is ignored.

mod arguments;
mod binary;
mod canned;
mod failures;
mod kit;
mod rerun_stub;
mod resume_cancel_stub;
mod run_stub;
#[path = "../cli/support.rs"]
#[allow(dead_code)]
mod support;
