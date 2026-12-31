//! Acceptance tests of task 158-api-stub-run-log, written from
//! `tasks/158-api-stub-run-log/spec.md` and `test-cases.md`: the log of a seeded attempt of
//! the stub engine of `pero-api`, the module `pero_api::stub`, with the functions
//! `AttemptSeed::line`, `continued`, `gap`, `without_log` and `log`, the variant
//! `SeedError::RunLog` with the error `SeedLogError` behind it, the constant `RUN_LOG_SLACK`,
//! and the command `run_log`.
//!
//! The number in a test name is the number of the test case it covers. Every case of kind A
//! has one test: the cases 1 to 42. The cases 43 to 51 (kind U), 52 to 56 (kind C), 57 to 60
//! (kind R) and 61 (kind I) are not here.
//!
//! What a test of this target may check is FS1 to FS4 of the specification. In short:
//!
//! - Only statements tagged *frozen* are checked, and nothing that only the model of the stub
//!   gives. The cases rest on the one statement tagged *default*: `Stub::new` and `set_run`
//!   refuse no log of these seeds for anything but step 8 of the check.
//! - A message of the stub is checked for its form and for the one value that the case names
//!   (`support::assert_not_found_naming`, `support::assert_invalid_naming`), and never
//!   compared with a text. The value stands nowhere else in the message that the
//!   specification gives for the request.
//! - No test writes the value of `RUN_LOG_SLACK`. A log that is meant to lead to a cut answer
//!   is built from the constant (`support::slack`, the cases 22 to 25). Every other request
//!   that sends `after` together with `search` sends no `limit` for a log of at most 200
//!   entries, or a `limit` that is at least the number of entries of its log.
//! - No test gives a stub a log of the list that ends LS5 of the specification. The builders
//!   are called with other values in the cases 1 to 3, which give the result to no stub. A
//!   log that a case expects to be refused (the cases 4, 5 and 7) has its one fault.
//! - Where a test calls `set_run` between two answers of a walk, the new log is a later
//!   version of the one before it (the cases 26, 28, 30 and 42). Case 7, which is no walk,
//!   replaces a log by a shorter one.
//! - Two answers of the stub are compared with each other nowhere. An answer of a stub and of
//!   the stub made from its snapshot, and an answer before and after something that changes
//!   nothing it reads, are compared with the same value of the test cases both times.
//! - An answer with the status 200 is compared whole, as JSON, with a value of the test
//!   cases: the entries by their JSON texts `J`, each with its position as a number of that
//!   file. No position is taken from an answer of the stub or computed from
//!   `AttemptSeed::log()`. The two exceptions: the formulas of the cases 21 to 25, and case
//!   13, which holds the positions against `LogMap`.
//! - An error of a request that does not read is compared with what `decode_request` returns
//!   for the same body in the test (`support::refused`), and never with a text.
//!
//! The rules of the test cases hold for every module:
//!
//! - No test starts a process: `pero` is never started, and no test sends a signal.
//! - No test uses the network. The only socket is the Unix socket of a `Sandbox`, in its
//!   temporary folder, in the cases 41 and 42 (`socket`).
//! - No test sleeps and none measures time. Time is a `ManualClock` that the test owns, and no
//!   case moves it: no answer of `run_log` depends on it. The cases 1 to 40 wait for nothing:
//!   `support::now` polls the future of a call once and fails when it is pending (LG4), so
//!   none of them has a runtime and none can hang. A log grows only when the test calls
//!   `set_run`, on its own thread. The cases 41 and 42 wait only inside `Served::start`,
//!   `Served::stop` and `http_request`, which have the watchdog of the harness. No test sets
//!   a time limit of its own.
//! - Every walk is bounded: `Started::follow` fails when it would send more requests than the
//!   log has entries, plus one (LF5).
//! - No test depends on the user that runs it. The cases 7 to 40 name their callers by user
//!   ids of the seed. The cases 41 and 42 seed the user id of the test itself, whatever it
//!   is, the user id 0 included.
//! - No test writes or reads a file. A `Sandbox` is made in the cases 41 and 42 only for its
//!   temporary folder and the path of its socket.
//! - No test depends on the time zone database of the machine: the copy `YL` names no zone.
//! - Every seed is built through the functions of the seed and of the builders, never as a
//!   literal of a state document or of an entry. The two records and the paused state of
//!   case 38 are read from the JSON texts of `values`. No test has a value of a secret, and
//!   no log holds one.
//! - A case that cannot run fails: no test is skipped by a condition, and none is ignored.
//!
//! The helpers and the values of 154, of 156 and of 151 that this target needs are written
//! again in `support`, `seeds` and `values`: no file of another target is included.

mod answer;
mod attempts;
mod builders;
mod callers;
mod codes;
mod cut;
mod follow;
mod limits;
mod search;
mod seed;
mod seeds;
mod socket;
mod support;
mod value;
mod values;
