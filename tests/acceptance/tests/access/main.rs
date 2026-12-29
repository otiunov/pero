//! Acceptance tests of task 140-access, written from `tasks/140-access/spec.md` and
//! `test-cases.md`: the identity of a caller, the authentication interface with its
//! local-user implementation, the mapping of users and groups to spaces and levels, the one
//! check function, and the way of a command through both, in the crate `pero-access`.
//!
//! The number in a test name is the number of the test case it covers. Every case of kind A
//! has one test: the cases 1 to 23, 27 to 52, 54, 55, 64 and 65. So has every case of kind I,
//! the cases 24 to 26, in the module `real_system`. Case 53 is withdrawn and has no test. The
//! cases 56 (kind U), 57 to 63 and 66 (kind C) are not here.
//!
//! The rules of the test cases hold for every module; where the module `real_system` is the
//! exception, the rule says so:
//!
//! - The tests call `pero-access` in process. None starts `pero`, none reads or writes a
//!   file, and none uses the network.
//! - Other users and groups are values. Outside `real_system` no test looks a user up in the
//!   system: every `LocalUsers` is built with `with_lookup` and the user database of the
//!   test, `support::Users`. The user ids 0, 501, 1001 and the others are plain numbers. So
//!   none of these tests depends on the user that runs it, on its groups, on the user id 0 of
//!   the machine or on a directory service.
//! - The three tests of `real_system` ask the user database of the machine, read-only, and
//!   read every expected value from `pero_platform::user_by_uid` at run time, so they hold on
//!   every machine and as any user.
//! - Time is a `ManualClock` that starts at `T0`. No test sleeps or reads the time, and none
//!   depends on how long a lookup takes.
//! - A test that awaits a `LocalUsers` is `#[tokio::test(flavor = "local")]`. A test of the
//!   map, of the check, or of `admit` with an authenticator that does not wait has no
//!   runtime: it polls the future once, with `support::now`, and fails when it is pending.
//! - A lookup is a real thread, and that is the one event of the real world here. The cases
//!   19 to 22 wait for it in two places, both for an event and never for time, and both
//!   through `pero_acceptance::wait_for`, whose watchdog only ends a failing test: a lookup
//!   that is held at the gate of `support::Users` waits for its message, and
//!   `support::Started::next` waits, on a blocking thread, for a lookup to reach the gate. An
//!   implementation that runs the lookup on the thread that called `authenticate` fails these
//!   cases when the watchdog has passed, and does not hang them.
//! - A test names the variant of an error that it expects and treats every other result as a
//!   failure with a wildcard arm. No test matches an error enum of the crate exhaustively.
//!   Of the `source` of `LookupStopped` a test checks only whether there is one and, for a
//!   panic, that `is_panic()` is true.

mod answers;
mod check_all;
mod check_space;
mod command;
mod identity;
mod kept;
mod mapping;
mod real_system;
mod support;
mod surface;
mod waiting;
mod who;
