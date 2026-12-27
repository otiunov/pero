//! Acceptance tests of task 014-platform, written from `tasks/014-platform/spec.md` and
//! `test-cases.md`.
//!
//! The number in a test name is the number of the test case it covers. Two tests are not test
//! cases but the helpers that cases 28 to 30 and case 84 start as a child process: their names
//! start with `helper_`, and they do nothing unless their marker variable is set.
//!
//! The rules of the test cases hold for every module:
//!
//! - No real time. A test never sleeps and never reads the system time; the current time comes
//!   from `SystemClock::new().now()`. A sleep of a clock is polled by hand, under Tokio's paused
//!   timer where it has to wait, and a test never awaits what the implementation would have to
//!   wake.
//! - A test waits only for an event of a process it started: its exit, a line of its output, the
//!   end of its output, or a state that it polls for in a bounded loop.
//! - The acceptance crate uses no `cfg(target_os)`: a case that expects different things on the
//!   two systems branches on `Platform::current()`.
//! - Every file that a test writes is in a `tempfile::tempdir()`.

mod atomic_write;
mod clock_from_env;
mod file_clock;
mod process;
mod signal;
mod skeleton;
mod support;
mod system;
mod system_clock;
mod users;
mod workspace;
