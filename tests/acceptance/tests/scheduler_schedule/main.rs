//! Acceptance tests of task 210-scheduler-schedule, written from
//! `tasks/210-scheduler-schedule/spec.md` and `test-cases.md`: the schedule of the daemon,
//! `pero_scheduler::Scheduler`, and the interval of a manual run,
//! `pero_scheduler::manual_interval`.
//!
//! The number in a test name is the number of the test case it covers. A case with several
//! forms has one test for every form, so that a failure names it.
//!
//! **What runs here.** Everything runs in the test process, on the thread of the test. The
//! bench of the test cases is in `support`: the `FileStore` of `pero-state` in a temporary
//! folder, a wrapper around it that records the calls and fails the ones a case names
//! (**FS**), a starter that records what it is asked to start (**REC**), an entropy source
//! that counts its calls, and the spaces, read with `pero-config` from configuration files in
//! the same temporary folder. A workflow is accepted through `WorkflowStore::accept_workflow`
//! with the text of the case. The scheduler is given FS and nothing else of the store; the
//! test reads and writes through the `FileStore` itself, so the record of FS holds the calls
//! of the code under test only. This target starts no process.
//!
//! **The seam with the spaces.** The schedule default and the zone of a workflow come from
//! `Space::schedules_on()` and `Space::timezone()` of the spaces that the scheduler is given.
//! The bench gives every space its own two values in its space file and leaves the main file
//! empty, so a scheduler that took either value from the configuration of the daemon would
//! fail the cases with the spaces `waw` and `quiet`; case 3 turns it round, with the setting
//! of the daemon off and the system space on.
//!
//! **Time.** A test awaits only through `pero_acceptance::within`, directly or through a
//! function of `support` that does. Nothing depends on real time: the scheduler takes its
//! time from the `ManualClock` that the test moves. The cases that drive `Scheduler::run`
//! wait for a pending sleep of that clock or for a call of REC. Where a case says that
//! something does not happen while a task could still run, the test gives the runtime some
//! turns with `support::let_run` and compares.
//!
//! **Errors.** `LoadError` has one variant and is matched by it. No other error enum is
//! matched exhaustively.

mod changes;
mod crash;
mod engine;
mod failures;
mod fire;
mod manual;
mod start;
mod support;
mod timer;
mod which;
