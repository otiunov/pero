//! Acceptance tests of task 123-wrapper-log-cap that start no process, written from
//! `tasks/123-wrapper-log-cap/spec.md` and `test-cases.md`: the size cap of a step log. Past
//! its cap the log file (`LogFile`) keeps the head and the tail of the log and drops the
//! middle, with the note of the log format in the place of what was dropped; a step can be
//! given another cap (`StepStart::log_cap`).
//!
//! The number in a test name is the number of the test case it covers: the cases 1 to 22 of
//! kind A. The cases with a real wrapper, 30 to 36, are the target `wrapper_log_cap`.
//!
//! **No process (specification, XC1 to XC3).** Nothing here starts a process, builds the
//! `pero` executable or names a function of the harness that does: this target uses nothing
//! of the harness at all. No test sends a signal, and none asks the product for one: the one
//! step that a test builds, in case 22, is printed and never started. So this target is one
//! of the three test commands that may be run on a tree with unfinished code:
//!
//! ```text
//! cargo test -p pero-acceptance --test wrapper_log_cap_pure
//! ```
//!
//! **What a test expects** it computes with code of its own, in `support`: the reference,
//! written from CF2 to CF4 of the specification in the plainest way. It keeps every entry in
//! a list, decides for every entry by the length of the file whether the entry fits, and
//! builds the whole file anew from the list whenever a test compares. It does not look at
//! the product. A test also reads a file as section 5.9 of the 015 specification says
//! (`support::read_after`) and checks the positions against sums that it keeps itself, so a
//! fault of the reference and a fault of the product cannot hide each other.
//!
//! **Generated inputs** come from the xorshift generator of `support`, started with the seed
//! that the case names, with its draws in a fixed order: every run tests the same inputs. No
//! test reads the time or the randomness of the system.
//!
//! **Time.** No test sleeps, reads a clock or asserts how long something took. Case 10 runs a
//! second thread that reads the log again and again while the first one appends: it is by
//! number, not by time, and it is the one case whose result can depend on how two threads
//! were scheduled (its test says how such a run is told from a fault of the product).
//!
//! **Files.** Every log lives in a temporary folder that the test makes and that is removed
//! when the test ends. Case 20 writes about 52 MiB into its folder and needs about 80 MiB
//! there for a moment; every other case keeps less than 2 MiB (XC10). The one value that
//! looks like a secret, in case 22, is made up (XC9).

mod creation;
mod failures;
mod followers;
mod generated;
mod replacement;
mod step;
mod support;
mod under_a_cap;
