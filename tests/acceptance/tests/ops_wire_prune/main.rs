//! Acceptance tests of task 233-ops-wire-prune, written from `tasks/233-ops-wire-prune/spec.md`
//! and `test-cases.md`: the command `pero prune` in the `pero` binary, the global option
//! `--config`, where the settings of a cleanup come from, its output and its exit codes, and
//! the helper `pero_acceptance::PruneSandbox`, which is the one way a test starts the command.
//!
//! The number in a test name is the number of the test case it covers. The cases of kind A
//! are 1 to 37 and 58 to 67, each with one test; the cases 69 to 73 are unit tests of the
//! library of the acceptance crate, in `tests/acceptance/src/prune.rs`; the others are unit
//! tests of the crate `pero`, commands of a session and points of the code review. A case
//! with variants “on a fresh start for each” is one test that makes a new sandbox for every
//! variant.
//!
//! These tests let the product remove and trim files. Section 6 of the specification,
//! “Removal safety”, is binding for every module:
//!
//! - WT1. Every process of this target is started by `PruneSandbox`, and by nothing else: no
//!   file of the target builds a command, starts a process or a thread, or takes the path of
//!   the binary. The helper refuses a call before it starts anything unless nothing below its
//!   temporary folder is a link, every text of the call is a plain word or a path of that
//!   folder, and the call names the data root of its mode inside the folder.
//! - WT2. Every case compares the whole standard output, the whole standard error and the
//!   exit code, and ends every call with `Pruned::unchanged` or `Pruned::changed`, which look
//!   at everything below the temporary folder. The one call whose output is not compared is
//!   the second call of case 65, which is there to be looked at and nothing more; case 1
//!   compares the output of that command line.
//! - WT3. Every case that expects a refusal of the product or a wrong usage starts from a
//!   data root that the rules of the call would change, so that a process that cleaned
//!   anyway is seen in the tree.
//! - WT4. No test names a real path. A data root that the product refuses is a path of the
//!   temporary folder at which nothing is, or at which a file is; a home folder is a folder
//!   of the temporary folder. The one text that is not below a temporary folder of its test
//!   is `/nonexistent-pero-233`, in the cases 35, 37 and 64, which expect the helper to
//!   refuse it; nothing is at that path. A link is made only in the cases 58 and 64, which
//!   expect the helper to refuse it; a link that leads out of the sandbox leads into
//!   `support::Out`, a second temporary folder of the same test. One part of case 58 binds a
//!   socket below the temporary folder, to which nothing connects. A configuration file is
//!   created by `write_config` alone; the files that the cases 37, 58, 63 and 64 write by
//!   hand are there to be refused by the helper.
//! - WT5. No test starts the command with a root left to its built-in default: the helper
//!   refuses such a call, and the cases without `HOME` name the data root.
//! - WT6. No test calls the cleanup in its own process, sets or reads a variable of its own
//!   process, sends a signal, sleeps, reads a clock or changes a mode. The time of every
//!   process is the test clock file of the sandbox. While a call of the helper runs, nothing
//!   of the test writes below the temporary folder.
//! - WT8. A case that cannot run where it must run fails there and says why: every case as
//!   the user 0, because `PruneSandbox::new` refuses; case 32 on a file system that does not
//!   report the blocks of a synced file; part (e) of case 58 when the two temporary folders
//!   are not on one file system; part (i) of case 58 where the socket cannot be bound.
//! - WT9. Nothing is deleted by a command or a script: a temporary folder is removed by the
//!   `TempDir` that made it.
//!
//! How the tests are built:
//!
//! - The runs of a data root are made through `pero_state::FileStore`, and by hand only what
//!   the store cannot make. One function, `support::make_root`, makes every data root.
//! - The numbers of a report that the file system gives are written `<n>` and `<b>` in an
//!   expected line: one or more digits, the same number wherever the same letter stands.
//! - Case 34 says on standard error, directly, which of its two reports it compared.

mod command_line;
mod failures;
mod helper;
mod refusals;
mod report;
mod settings;
mod source;
mod step;
mod support;
