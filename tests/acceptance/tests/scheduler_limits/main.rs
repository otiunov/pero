//! Acceptance tests of task 211-scheduler-limits, written from
//! `tasks/211-scheduler-limits/spec.md` and `test-cases.md`: the gate of the daemon,
//! `pero_scheduler::Limits`, with its reservation, and the starter of the schedule,
//! `pero_scheduler::LimitedStarts`.
//!
//! The number in a test name is the number of the test case it covers. A case with several
//! forms has one test for every form, so that a failure names it.
//!
//! **What runs here.** Everything runs in the test process, on the thread of the test. No
//! case starts a process, and none waits for real time.
//!
//! - The direct cases (1 to 41 and 87) call the gate alone: they build `Limits` over spaces
//!   that are read from configuration text, call the four methods of `pero_engine::Gate` with
//!   run references and workflows made by hand, poll the futures once with a waker that does
//!   nothing, drop permits, and read `steps()`, `pools_of()`, `is_open()` and the answers of
//!   `reserve`. No engine and no store take part.
//! - The cases with the engine (42 to 62, 69 to 73, 79 to 86, 88 to 90) run the merged engine
//!   on the stand-ins of the frozen support files: the fixture of task 200, the kit of task
//!   203 and the rig of task 204. The gate is the gate of the engine.
//! - The cases 74 to 78 adopt one run with the real engine, which is the only way to a
//!   `StartedRun` for `Limits::adopted`, and from then on await nothing, so no task is polled:
//!   the case itself makes the gate calls of that run, one by one.
//! - The cases 63 to 68 go through the real `pero_scheduler::Scheduler` on the bench of task
//!   210, with the engine over the store of the bench.
//!
//! **The frozen files.** `support`, `adopt_kit`, `cancel_kit` and `bench` are the support
//! files of the tasks 200, 203, 204 and 210. Each is taken in unchanged with `#[path]` and is
//! never copied; the module names are fixed by the files themselves. What they lack is in
//! `own`.
//!
//! **Time.** A test awaits only through `pero_acceptance::within`, directly or through a
//! function of the frozen files or of `own` that does. Where a case says that something does
//! not happen while a task could still run, the test lets the tasks settle and compares.
//!
//! **Permits.** A permit that a case goes on to count is bound to a name: a permit that is
//! not bound is dropped at the end of its statement and frees its place. A future that a case
//! drops before the end of its scope is boxed; every other one is pinned in place.

mod by_hand;
mod engine;
mod general;
mod held;
mod opening;
mod own;
mod pools;
mod reserve;
mod restart;
mod runs;
mod scheduler;
mod steps;

#[path = "../engine_core/support.rs"]
#[allow(dead_code)]
mod support;

#[path = "../engine_adopt/kit.rs"]
#[allow(dead_code)]
mod adopt_kit;

#[path = "../engine_cancel/kit.rs"]
#[allow(dead_code)]
mod cancel_kit;

#[path = "../scheduler_schedule/support.rs"]
#[allow(dead_code)]
mod bench;
