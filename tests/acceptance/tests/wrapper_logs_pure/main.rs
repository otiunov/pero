//! Acceptance tests of task 121-wrapper-logs that start no process, written from
//! `tasks/121-wrapper-logs/spec.md` and `test-cases.md`: the mask of secret values
//! (`Mask`, `MaskStream`), the encoder that turns the output of a command into the entries of
//! its log (`LogEncoder`), the log file (`LogFile`), and what `Debug` shows of a step.
//!
//! The number in a test name is the number of the test case it covers: the cases 1 to 45 and
//! 130 to 133 of kind A. The cases with a real wrapper, 51 to 74 and 134, are the target
//! `wrapper_logs`.
//!
//! **No process (specification, XL2).** Nothing here starts a process, builds the `pero`
//! executable or names a function of the harness that does: this target uses nothing of the
//! harness at all. So it is one of the two test commands that may be run on a tree with
//! unfinished code:
//!
//! ```text
//! cargo test -p pero-acceptance --test wrapper_logs_pure
//! ```
//!
//! **What a test expects** it computes with code of its own, in `support`, written from the
//! definitions M2, M5 and M6 and from V1 to V4 in the plainest way: a flag per byte,
//! `String::from_utf8_lossy`, a split at line feeds. The lines that the encoder appends are
//! read with `LogEntry::decode` of the contracts.
//!
//! **Generated inputs** come from the xorshift generator of `support`, started with the seed
//! that the case names, with its draws in a fixed order: every run tests the same inputs. No
//! test reads the time or the randomness of the system.
//!
//! **No real secret (XL9).** Every value to mask is made up: it holds the text `not-real` or
//! is a short text of letters.
//!
//! The files of the file cases live in a temporary folder that the test removes itself.

mod encoder;
mod encoder_generated;
mod file;
mod mask;
mod step;
mod support;
