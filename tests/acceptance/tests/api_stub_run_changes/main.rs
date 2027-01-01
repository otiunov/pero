//! Acceptance tests of task 159-api-stub-run-changes, written from
//! `tasks/159-api-stub-run-changes/spec.md` and `test-cases.md`: the four commands of the stub
//! engine of `pero-api` that change a run, `run_start`, `run_rerun`, `run_resume` and
//! `run_cancel`, with the function `Seed::entropy` and the constant `RUN_ID_TRIES` of the
//! module `pero_api::stub`.
//!
//! The number in a test name is the number of the test case it covers. Every case of kind A
//! has one test: the cases 1 to 39. One more test, `rerun::finding_f6_…`, has no case number:
//! it holds the assertion that design review 1 allows beside case 20, a rerun of a cancelled
//! run that has ended (its finding F6; specification, RR6). The cases 40 to 51 (kind U), 52
//! to 55 (kind C), 56 to 58 (kind R) and 59 (kind I) are not here.
//!
//! What a test of this target may check is FS1 to FS4 of the specification. In short:
//!
//! - Only statements tagged *frozen* or *default* are checked, and nothing that only the model
//!   of the stub gives. So no test sends a NUL character in a parameter value; none sends two
//!   faulty parameters at once; none compares the parameters of a rerun, and the reruns that
//!   are compared whole are of a workflow without parameters; none starts or reruns a workflow
//!   that has, in its seed, a run that needs attention; none reruns a run that is `queued` or
//!   needs attention; none resumes a run twice; and none names a request for which two checks
//!   with one code fail at once.
//! - A message that the stub writes is checked for its form and for the one value that the
//!   case names (`support::assert_not_found_naming`, `assert_conflict_naming`,
//!   `assert_invalid_naming`), and never compared with a text. The message of an answer
//!   `internal` is checked for its form alone (`support::assert_internal`). The messages of
//!   the callers are those of `pero_access` (140) and are compared whole.
//! - No test writes the value of `RUN_ID_TRIES`. A seed that fills the addresses of a start is
//!   built from the constant (`support::tries`, case 11).
//! - No test gives a stub a run of the list that ends 151, RS10.
//! - Two answers of the stub are compared with each other only in case 35, where 154, V4 says
//!   that they are equal.
//! - Where a test checks what an answer holds, it compares the whole body, read as JSON, with
//!   a text of `values`. Where a case gives a status and no text, the status alone is
//!   asserted. What was recorded is compared with a value that `seeds` builds through the
//!   builders of 151.
//! - An error of a request that does not read is compared with what `decode_request` returns
//!   for the same body in the test (`support::refused`), and never with a text.
//!
//! The rules of the test cases hold for every module:
//!
//! - No test starts a process: `pero` is never started, and no test sends a signal.
//! - No test uses the network. The only socket is the Unix socket of a `Sandbox`, in its
//!   temporary folder, in the cases 38 and 39 (`socket`).
//! - No test sleeps and none measures time. Time is a `ManualClock` that the test owns and
//!   moves. The cases 1 to 37 wait for nothing: `support::now` polls the future of a call once
//!   and fails when it is pending (CG4), so none of them has a runtime and none can hang. The
//!   cases 38 and 39 wait only inside `Served::start`, `Served::stop` and `http_request`,
//!   which have the watchdog of the harness. No test sets a time limit of its own.
//! - No test depends on the user that runs it. The cases 1 to 37 name their callers by user
//!   ids of the seed. The cases 38 and 39 seed the user id of the test itself, whatever it
//!   is, the user id 0 included.
//! - No test writes or reads a file. A `Sandbox` is made in the cases 38 and 39 only for its
//!   temporary folder and the path of its socket.
//! - No test depends on the time zone database of the machine.
//! - Every seed is built through the functions of the seed and of the builders, never as a
//!   literal of a state document. The records and the paused state of 154 are read from the
//!   JSON texts of `values`. No test has a value of a secret, and no test walks a list.
//! - A case that cannot run fails: no test is skipped by a condition, and none is ignored.
//!
//! The helpers and the values of 154, of 156 and of 151 that this target needs are written
//! again in `support`, `seeds` and `values`: no file of another target is included.

mod callers;
mod cancel;
mod every;
mod ids;
mod limit;
mod rerun;
mod resume;
mod seed;
mod seeds;
mod socket;
mod start;
mod start_errors;
mod support;
mod values;
