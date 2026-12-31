//! Acceptance tests of task 030-contracts-reload-open-points, written from
//! `tasks/030-contracts-reload-open-points/spec.md` and `test-cases.md`: `file` of a
//! `pero_contracts::api::ReloadedFile` as an optional member, which only the `removed` entry
//! of a workflow whose record names no file lacks, and the order in which
//! `DaemonReloadResponse::new` holds an entry without a file and a text that starts with
//! another text.
//!
//! The number in a test name is the number of the test case it covers. Every case of kind A
//! has one test: the cases 1 to 18. The cases 19 to 21 (kind U), 22 to 34 (kind R) and 35 to
//! 44 (kind C) are not here, and neither are the cases 222 to 241 (kind B): those are cases
//! for a backend, which the tasks 165 and 222 write as tests.
//!
//! The rules of the test cases and of the specification (section 14) hold for every module:
//!
//! - An entry is built in one helper, `support::entry`, with one complete `ReloadedFile`
//!   struct literal, so that a later member breaks one line. The one other place with
//!   complete literals is case 1, which is about the struct expression itself.
//! - Every text is copied from the sections 4.3 and 6 of the specification, byte for byte,
//!   into `values`.
//! - Every case calls pure functions of `pero-contracts`, `serde_json`, `schemars` and
//!   `jsonschema`. No test sleeps, takes time from the system, reads the environment, uses
//!   the network, needs a file or a folder, moves a clock, starts a process or needs an
//!   async runtime.
//! - So every case runs on every machine: none has a condition under which it does not run,
//!   none is skipped, none is ignored, and none passes by counting: each compares values.
//!
//! The helpers that this target shares with the target of 016 are written again in
//! `support`: no file of another target is included.

mod frame;
mod member;
mod order;
mod schemas;
mod support;
mod values;
