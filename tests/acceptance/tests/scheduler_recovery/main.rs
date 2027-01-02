//! Acceptance tests of task 212-scheduler-recovery, written from
//! `tasks/212-scheduler-recovery/spec.md` and `test-cases.md`: the recovery at the start of
//! the daemon, `pero_scheduler::Scheduler::recover`, with its report and its error.
//!
//! The number in a test name is the number of the test case it covers: one test for every
//! acceptance case, 1 to 46.
//!
//! **What runs here.** Everything runs in the test process, on the thread of the test. No
//! case starts a process, and none waits for real time. Every case builds on disk what an
//! earlier daemon left, with the kits of the tasks 203 and 204, then builds a daemon at its
//! start (`stage`): a held gate, the merged engine behind `LimitedStarts`, and a scheduler
//! that `Scheduler::load` read over the store of the case. So every case runs the real `load`,
//! the real `adopt`, the real gate and, where it makes a turn, the real schedule.
//!
//! - The cases on the rig of task 204 (all but the five below) have the engine of the rig,
//!   whose history is `NoHistory`. Case 45 alone gives that engine the recording history of
//!   the kit of task 203, which passes every query on to the file store.
//! - The cases 22 and 23 stand on the kit of task 203, which has a constructor with a space
//!   file; its engine has the file store as its history.
//! - The cases 3, 4 and 46 stand on the bench of task 210, whose store can fail a call and add
//!   an address; the engine over it has a provider without secrets and a launcher that starts
//!   nothing.
//!
//! **The frozen files.** `support`, `adopt_kit`, `cancel_kit`, `bench` and `own` are the
//! support files of the tasks 200, 203, 204, 210 and 211. Each is taken in unchanged with
//! `#[path]` and is never copied; the module names are fixed by the files themselves. What
//! they lack is in `stage`.
//!
//! **Time.** A test awaits only through `pero_acceptance::within`, directly or through a
//! function of the frozen files or of `stage` that does. The clock is the `ManualClock` of
//! the fixture.
//!
//! **At the return.** What a case reads "at the return" it reads after `recover` has
//! answered, before anything else is awaited: over the file store no task is polled inside
//! `recover`, so these readings are taken before the first poll of any run task.
//!
//! **Settled, and what is waited for.** A settling bounds only what is reached on the thread
//! of the runtime. So a case reads the gate, stored states and "nothing is launched" after a
//! settling, and waits for a launch, or for a state that is written after one, by its event
//! under the watchdog.

mod asked;
mod call;
mod failed;
mod found;
mod gate;
mod schedule;
mod stage;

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

#[path = "../scheduler_limits/own.rs"]
#[allow(dead_code)]
mod own;
