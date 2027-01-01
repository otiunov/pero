//! Acceptance tests of task 231-ops-system-space, written from
//! `tasks/231-ops-system-space/spec.md` and `test-cases.md`: the built-in cleanup workflow of
//! the system space, what the daemon gives that space (`system_vars`, `system_notify`), and
//! the one call that writes the definition when the workflow is missing and the preflight
//! check passes (`ensure_built_in`).
//!
//! The number in a test name is the number of the test case it covers. The acceptance cases
//! are 1 to 31 and 51 to 60, each with one test; the cases 32 to 50, 61 and 62 are unit
//! tests of the crate `pero-ops`, points of the code review and commands of a session. A case
//! with variants “a new one for each” is one test that makes a new temporary folder for every
//! variant.
//!
//! Three kinds of cases:
//!
//! - In the test process, no process started: the cases 1 to 24 and 51 to 59 (`definition`,
//!   `vars`, `store`, `refused`). The store is a `pero_state::FileStore` over a folder of a
//!   `tempfile::TempDir`, and the check is a closure of the test or the real
//!   `pero_preflight::check_file`.
//! - With a real wrapper: the cases 25 to 29 (`wrapper`, with the fixture in `fixture`). The
//!   engine runs in the test process, and the one attempt of the step is a real
//!   `pero wrapper` that the launcher of a `pero_acceptance::Sandbox` starts. The program
//!   that the step starts is a shell script of the test, never the `pero` binary: no case of
//!   this target runs the cleanup as a step (specification, T4).
//! - With a real `pero prune --step`: the cases 30, 31 and 60 (`step`). The command is
//!   started by `pero_acceptance::PruneSandbox` and by nothing else, over a data root that
//!   the test made as an empty folder, and every call ends with `Pruned::unchanged`.
//!
//! The rules of the specification, section 11, as this target keeps them:
//!
//! - T1. Every file of a test lies in a temporary folder that the test made. A path that is
//!   not below such a folder is a text that no test opens: `/nonexistent-231`, a `PATH` at
//!   which nothing is; the executables that `system_vars` is given in the cases 8 to 13, 51
//!   and 52, such as `/opt/pero`; and the values `/bin/false` and `/` of the main file of
//!   the cases 12, 13, 52 and 60, which belong to keys that the system space does not take.
//! - T2. No file of this target builds a command or takes the path of the binary under
//!   test. The executable that `system_vars` is given is a path of the test at which a
//!   script of the test is, or at which nothing is.
//! - T6. No test sleeps, reads the system time or asserts how long something took. The
//!   in-process cases take their time from constants; the engine of the cases 25 to 29 has
//!   a `ManualClock` that stands still, and the wrapper reads the clock file of the
//!   sandbox, which case 29 moves. `within` and `poll_until` of the harness wait for an
//!   event of a real process, and their watchdog only ends a failing test.
//! - The rules X1 to X11 of task 120-wrapper-run hold for the cases 25 to 29 as the target
//!   `engine_core_real` reads them: no test sends a signal, every program of a test ends by
//!   itself within 30 seconds, and a wrapper is awaited only through `within` and
//!   `poll_until`. **Never interrupt this test binary while it runs**, and give a command
//!   that runs it a time limit of ten minutes at least: case 29 passes through a state in
//!   which a wrapper waits for a poll on a clock that only the test moves.
//! - T7. Nothing is deleted by a command or a script: a temporary folder is removed by the
//!   `TempDir` that made it.

mod definition;
mod fixture;
mod refused;
mod step;
mod store;
mod support;
mod vars;
mod wrapper;
