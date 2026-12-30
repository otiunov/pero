//! Acceptance tests of task 151-api-runs, written from `tasks/151-api-runs/spec.md` and
//! `test-cases.md`: the runs of the seed of the stub engine of `pero-api`, the module
//! `pero_api::stub`, with the builders `RunSeed`, `StepSeed` and `AttemptSeed`, the functions
//! `Seed::run`, `Seed::unusable_run`, `Seed::run_seed` and `Stub::set_run`, the constant
//! `RUN_LIST_SLACK`, and the commands `run_list` and `run_show`.
//!
//! The number in a test name is the number of the test case it covers. Every case of kind A
//! has one test: the cases 1 to 39 and 58, forty in all. Case 58 stands with the cases of
//! `run_list`, in `scope`. The cases 40 to 47 (kind U), 48 to 52 (kind C), 53 to 56 (kind R)
//! and 57 (kind I) are not here.
//!
//! What a test of this target may check is FS1 to FS4 of the specification. In short:
//!
//! - Only statements tagged *frozen* are checked, and nothing that only the model of the stub
//!   gives.
//! - The message of a `run_show` that is answered `not_found` for a run is checked for its
//!   form and for the run id that it names (`support::assert_not_found_naming`), and never
//!   compared with a text.
//! - No test writes the value of `RUN_LIST_SLACK`. A seed that is meant to lead to a cut
//!   answer, or to stay clear of one, is built from the constant (`support::slack`).
//! - No test gives a stub a run of the list that ends RS10 of the specification. The builders
//!   are called with other values in the cases 1 to 6, which give the result to no stub.
//! - No test calls `set_run` between two answers of a walk.
//! - Two answers of the stub are compared with each other only where a rule says that they are
//!   equal: a stub and the stub made from its snapshot (154, V4: case 11), and a command of
//!   154 or of 156 from the stub of a seed and from the stub of the same seed with runs (RG6:
//!   case 14). An answer of `run_list` or of `run_show` before and after something that
//!   changes nothing it reads is compared with the same text of `values` both times.
//! - Where a test checks what a view holds, it compares the answer with a JSON text of
//!   `values`, whole. A test that is about which runs an answer holds compares the addresses
//!   alone.
//! - An error of a request that does not read is compared with what `decode_request` returns
//!   for the same body in the test (`support::refused`), and never with a text.
//!
//! The rules of the test cases hold for every module:
//!
//! - No test starts a process: `pero` is never started, and no test sends a signal.
//! - No test uses the network. The only socket is the Unix socket of a `Sandbox`, in its
//!   temporary folder, in the cases 38 and 39 (`socket`).
//! - No test sleeps and none measures time. Time is a `ManualClock` that the test owns, and no
//!   case moves it but case 33. The cases 1 to 37 and 58 wait for nothing: `support::now`
//!   polls the future of a call once and fails when it is pending (RG4), so none of them has
//!   a runtime and none can hang. The cases 38 and 39 wait only inside `Served::start`,
//!   `Served::stop` and `http_request`, which have the watchdog of the harness.
//! - Every walk is bounded: `Started::walk` fails when it would send more requests than the
//!   scope of its request has addresses, plus one (RL8).
//! - No test depends on the user that runs it. The cases 1 to 37 and 58 name their callers by
//!   user ids of the seed. The cases 38 and 39 seed the user id of the test itself, whatever
//!   it is, the user id 0 included.
//! - No test writes or reads a file. A `Sandbox` is made in the cases 38 and 39 only for its
//!   temporary folder and the path of its socket.
//! - No test depends on the time zone database of the machine.
//! - Every seed is built through the functions of the seed and of the builders, never as a
//!   literal of a state document. The records and the paused states of 154 are read from the
//!   JSON texts of `values`. No test has a value of a secret.
//! - A case that cannot run fails: no test is skipped by a condition, and none is ignored.
//!
//! The helpers and the values of 154 and of 156 that this target needs are written again in
//! `support` and `values`: no file of another target is included.

mod builders;
mod callers;
mod cut;
mod list;
mod scope;
mod seed;
mod seeds;
mod show;
mod socket;
mod support;
mod value;
mod values;
