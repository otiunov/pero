//! Acceptance tests of task 142-config-system-space, written from
//! `tasks/142-config-system-space/spec.md` and `test-cases.md` and from the four readings of
//! section 4 of `design-review-1.md`: the built-in system space as a `Space` of `Spaces`,
//! which the daemon adds with `Spaces::add_system` to the value that `Spaces::load` returned.
//!
//! The number in a test name is the number of the test case it covers. The acceptance cases
//! are 1 to 37, each with one test; the cases 38 to 51 are unit tests of the crate
//! `pero-config`, points of the code review and commands of a session. A case with parts
//! (a), (b) and so on is one test.
//!
//! Three kinds of cases:
//!
//! - In the test process, with `pero-config` and the contracts alone: the cases 1 to 27
//!   (`surface`, `addition`, `refusals`, `reserved`). Every file lies in a
//!   `tempfile::TempDir` of the test.
//! - In the test process, with the merged parts that read a space: the secret provider
//!   (`secrets`, the cases 28 and 29), the access map of `pero-access` (`access`, the cases
//!   30 to 32), and apply and the preflight check of `pero-preflight` with the values of
//!   `pero-ops` (`preflight`, the cases 33 to 35). No process is started.
//! - With the run engine (`engine`, with the fixture in `fixture`): case 36 starts nothing,
//!   and case 37 is the one case with a real `pero wrapper`, which the launcher of a
//!   `pero_acceptance::Sandbox` starts.
//!
//! The rules of the specification, section 9, as this target keeps them:
//!
//! - T1. Every file of a test lies in a temporary folder that the test made. A path that is
//!   not below such a folder is a text that no test opens and that the cases themselves
//!   name: `/opt/pero/bin/pero` as the value of a variable, `/elsewhere/apps` as an apps
//!   root, `/s/team.env` as a secrets file that no call asks about, and `/abs` as the
//!   working directory of a command that is stored and never started.
//! - T2. No test needs the network, a real secret or real time. A secret is a name only,
//!   such as `CHAT_TOKEN`; no test writes a secrets file.
//! - T3. A test that gives a load or an addition a zone other than `UTC` and expects it to
//!   exist calls `support::require_the_zone_database` first, which fails with a message of
//!   its own when the machine does not have the zone.
//! - T4. No file of this target builds a command or takes the path of the binary under
//!   test. The one process of the target is the `pero wrapper` of case 37, started through
//!   `pero_acceptance::launcher`. The program of its step is a shell script of the test in
//!   the folder of the sandbox, never the `pero` binary, and no case runs the cleanup.
//! - T5. The engine has a `ManualClock` that stands still, and the wrapper reads the clock
//!   file of the sandbox, which no case moves. The script of case 37 ends by itself, so the
//!   wrapper ends with it; every wait goes through `pero_acceptance::within`, whose
//!   watchdog only ends a failing test. No test sleeps, reads the system time or sends a
//!   signal.
//! - T7. Nothing is deleted by a command or a script: a temporary folder is removed by the
//!   value that made it.

mod access;
mod addition;
mod engine;
mod fixture;
mod preflight;
mod refusals;
mod reserved;
mod secrets;
mod support;
mod surface;
