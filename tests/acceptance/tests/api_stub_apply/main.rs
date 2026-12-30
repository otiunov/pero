//! Acceptance tests of task 156-api-stub-apply, written from
//! `tasks/156-api-stub-apply/spec.md` and `test-cases.md`: `workflow_check`, `workflow_apply`
//! and `workflow_delete` of the stub engine of `pero-api`, the module `pero_api::stub`, with
//! the function `Seed::probe_exit` that the task adds to the seed.
//!
//! The number in a test name is the number of the test case it covers. Every case of kind A
//! has one test: the cases 1 to 38. The cases 39 to 52 (kind U), 53 to 57 (kind C), 58 to 61
//! (kind R) and 62 (kind I) are not here.
//!
//! What a test of this target may check is F1 to F4 of the specification. In short:
//!
//! - Only statements tagged *frozen* are checked. A statement tagged *shown* is the model of
//!   the stub, which 220, 221, 134 or 111 decides, and unit tests of the crate hold it.
//! - No text of the specification, 5.4 stands here as a literal for one of the three commands.
//!   A message of a finding of the layers `environment` and `probe`, the message of a
//!   `conflict` and the message of a delete that is answered `not_found` are checked for their
//!   form and for the value that they name (`support::form`), and never compared with a text.
//!   `support::no_workflow` holds the one text of 5.4 that 154, W5 fixes, and it is used for
//!   `workflow_show`, `workflow_pause` and `workflow_resume` only, never for a delete.
//! - Two answers of the stub are compared with each other only where a rule says that they are
//!   equal: two reports of the same text against the same state of the space (016, B26: the
//!   cases 7 and 10); the error of an apply and `refusal()` of the report of the check for the
//!   same space, text and source root (016, B29: the cases 9, 21 and 22); a stub and the stub
//!   made from its snapshot (154, V4: case 36); and an answer of a command of 154 before and
//!   after a command that changes nothing it reads (case 28). Case 11 relates the findings of
//!   a check to the names that three commands of 154 answer, by 016, B37, B42 and B43.
//! - A finding of the layer `file` is compared with what `pero_workflow::check_bytes` returns
//!   in the test for the same bytes, never with a text.
//! - A `workdir` is checked for being present or absent and for how it starts, never whole.
//! - The findings of layer 2 are not counted for one name or one command, and their order
//!   within one command is not looked at: which keys have findings, and the order of the keys.
//! - No test looks at the version of a workflow that returns after a delete, or at a paused
//!   state after a delete. `APPS_ROOT` and `Seed::removed` cannot be named here.
//! - After a command that changed the state, a test reads the record, the text and the paused
//!   state through the readers of the snapshot and through the commands of 154. After an
//!   error, after a `workflow_check` and after an apply that changed nothing, it compares the
//!   whole snapshot.
//!
//! The rules of the test cases hold for every module:
//!
//! - No test starts a process: `pero` is never started, no probe is run, and no test sends a
//!   signal.
//! - No test uses the network. The only socket is the Unix socket of a `Sandbox`, in its
//!   temporary folder, in the cases 37 and 38 (`socket`).
//! - No test sleeps and none measures time. Time is a `ManualClock` that the test owns and
//!   moves. The cases 1 to 36 wait for nothing: `support::now` polls the future of a call once
//!   and fails when it is pending (GE4), so none of them has a runtime and none can hang. The
//!   cases 37 and 38 wait only inside `Served::start`, `Served::stop` and `http_request`, which
//!   have the watchdog of the harness.
//! - No test depends on the user that runs it. The cases 1 to 36 name their callers by user
//!   ids of the seed; the user ids 1001 to 1006, 1999 and 0 are plain numbers. The cases 37 and
//!   38 seed the user id of the test itself, whatever it is, the user id 0 included.
//! - No test writes or reads a file, and none looks for a folder: the paths in a request, such
//!   as `/home/bob/portal`, are texts. A `Sandbox` is made in the cases 37 and 38 only for its
//!   temporary folder and the path of its socket.
//! - No test depends on the time zone database of the machine (GE6). No text that a case
//!   expects to pass layer 1 names a zone. `NOZONE` names one that no system has; the stub and
//!   the test look it up in one process and are compared with each other, never with a text.
//! - Every seed is built through the functions of the seed, never as a literal. The records
//!   and the paused states are read from the JSON texts of `values`.
//! - Every name of a secret is made up, and no test has a value of a secret.
//! - No file of another target is included: the helpers and the values of 154 that these cases
//!   need are written again in `support` and `values`.

mod apply;
mod callers;
mod check;
mod delete;
mod socket;
mod support;
mod value;
mod values;
