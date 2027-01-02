//! Acceptance tests of task 204-engine-cancel that run in the test process: the cases 1 to 63
//! and 88 to 104 of `tasks/204-engine-cancel/test-cases.md`, with the three further forms of
//! the cases 47, 55 and 57 that design review 2 gives in its finding N3.
//!
//! The engine runs on the thread of the test, on stand-ins: the recording store, the gate and
//! the fixture of the frozen support file of task 200, and around its launcher and its
//! provider the launcher and the provider of this target's kit. No case starts a process, and
//! no case reaches the bodies of `StepLauncher::is_alive` and `StepLauncher::request_stop` in
//! the trait: the launcher of the kit answers both from its script. The processes `P1`, `P2`
//! and `Q` are made up.
//!
//! The rules of the specification, section 13.2:
//!
//! - Every await goes through `pero_acceptance::within`, directly or through a function of the
//!   frozen files or of the kit (TC1). No test polls, and none sleeps.
//! - `support` is the frozen file of task 200, and `adopt_kit`, `hooks_kit` and `check_kit`
//!   are the frozen kits of the tasks 203, 202 and 205. Each is taken in unchanged with
//!   `#[path]` and is never copied. Their launchers and their engines are used in no case
//!   (TC2): the recording launcher fails the fixture at a stop.
//! - A stop is a record of the kit, not an event of the fixture, and a case reads both as one
//!   list (TC4).
//! - After `cancel` has answered, the run task has not acted yet (TC7).
//! - Every secret value is made up (TC11). No case resumes or reruns a run.

mod kit;

mod answers;
mod checks;
mod entries;
mod found;
mod gate;
mod hooks;
mod queued;
mod refused;
mod rest;
mod resting;
mod steps;
mod undriven;
mod watched;

#[path = "../engine_core/support.rs"]
#[allow(dead_code)]
mod support;

#[path = "../engine_adopt/kit.rs"]
#[allow(dead_code)]
mod adopt_kit;

#[path = "../engine_hooks/kit.rs"]
#[allow(dead_code)]
mod hooks_kit;

#[path = "../engine_check/kit.rs"]
#[allow(dead_code)]
mod check_kit;
