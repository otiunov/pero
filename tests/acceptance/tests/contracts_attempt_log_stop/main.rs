//! Acceptance tests of task 024-contracts-attempt-log-stop, written from
//! `tasks/024-contracts-attempt-log-stop/spec.md` and `test-cases.md`: the member `log_stop`
//! of `pero_contracts::state::Attempt`, which the answer of `run_show` carries in
//! `steps[i].attempts[j]`, and the setter `AttemptSeed::log_stop` of the stub of `pero-api`.
//!
//! The number in a test name is the number of the test case it covers. Every case of kind A
//! has one test: the cases 1 to 39. The cases 40 to 47 (kind C), 48 to 52 (kind U) and 53 to
//! 59 (kind R) are not here.
//!
//! The rules of the test cases and of the specification (section 14) hold for every module:
//!
//! - The target has one complete `Attempt` struct literal, in `examples::a1`. Every other
//!   attempt is built from it with `..`, and the stub is built only through the builders.
//! - No test has a `match` on `LogStopCause`: a value is compared with `==`, so a second
//!   cause changes no line here.
//! - No test gives an object in the place of the text of `log_stop` (design review 1,
//!   finding 1).
//! - Every text is copied from section 6 of the specification, byte for byte, into `values`.
//! - No test sleeps, takes time from the system, uses the network, needs a file or a folder,
//!   moves a clock or starts a process. The stub has a `ManualClock` that no test moves. A
//!   command of a stub is polled once (`support::call`): a future that is not complete at its
//!   first poll fails the test, so none waits and none can hang.
//! - A case that cannot run fails: no test is skipped by a condition, and none is ignored.
//!
//! The helpers that this target shares with the targets of 019, 151 and 158 are written
//! again in `support`: no file of another target is included.

mod examples;
mod interface;
mod old_reader;
mod reading;
mod schemas;
mod show;
mod stub;
mod support;
mod values;
mod writing;
