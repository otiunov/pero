//! Acceptance tests of task 154-api-stub, written from `tasks/154-api-stub/spec.md` and
//! `test-cases.md`: the stub engine of `pero-api`, the module `pero_api::stub`. The seed with
//! its functions and its check, the stub as a value, the way of a caller through
//! authentication and authorization, and the eight commands that the task serves:
//! `workflow_list`, `workflow_show`, `workflow_schema`, `workflow_pause`, `workflow_resume`,
//! `daemon_status`, `secret_names` and `space_vars`.
//!
//! The number in a test name is the number of the test case it covers. Every case of kind A
//! has one test: the cases 1 to 59. The cases 60 to 65 (kind U), 66 to 73 (kind C) and 74
//! (kind I) are not here. Case 17 has one more pair of a caller and a space than
//! `test-cases.md` lists, `carol` and `nowhere`: design review 1, finding 5.
//!
//! The rules of the test cases hold for every module:
//!
//! - No test starts a process: `pero` is never started, and no test sends a signal.
//! - No test uses the network. The only socket is the Unix socket of a `Sandbox`, in its
//!   temporary folder, in the cases 56 to 59 (`socket`).
//! - No test sleeps and none measures time. Time is a `ManualClock` that the test owns and
//!   moves. The cases 1 to 55 wait for nothing: `support::now` polls the future of a call
//!   once and fails when it is pending (G5), so none of them has a runtime and none can hang.
//!   The cases 56 to 59 wait only inside `Served::start`, `Served::stop` and `http_request`,
//!   which have the watchdog of the harness.
//! - No test depends on the user that runs it. The cases 1 to 55 name their callers by user
//!   ids of the seed; the user ids 1001 to 1006, 1999 and 0 are plain numbers. The cases 56 to
//!   59 seed the user id of the test itself, whatever it is, the user id 0 included.
//! - No test writes a file. A `Sandbox` is made in the cases 56 to 59 only for its temporary
//!   folder and the path of its socket.
//! - Every seed is built through the functions of the seed, never as a literal. The records
//!   and the paused states are read from the JSON texts of `values`.
//! - Every name of a secret is made up, and no test has a value of a secret.
//! - A test names the variant of `SeedError` that it expects and treats every other result as
//!   a failure with a wildcard arm. No test matches the enum exhaustively.
//! - No test walks `COMMANDS`, counts commands or calls one of the eleven commands that this
//!   task leaves unserved: the tasks 151, 155 and 156 change their answers. A test that goes
//!   over “the eight commands” goes over `support::SERVED`, which names them.
//! - Every test ends with the assertion on the state of the stub: “unchanged” is
//!   `stub.snapshot() == seed`, with the seed that the stub was started from, and a test of a
//!   pause or a resume compares the snapshot with the seed that has the recorded state.

mod callers;
mod daemon;
mod pause;
mod seed;
mod socket;
mod support;
mod value;
mod values;
mod workflows;
