//! Acceptance tests of task 124-wrapper-links that start no `pero` process, written from
//! `tasks/124-wrapper-links/spec.md` and `test-cases.md`: the log file (`LogFile`) never
//! writes through a link in the attempt folder. Its temporary file is always a file that the
//! call creates itself; what has the temporary name and is no folder is removed as a name
//! and never opened; a folder there fails the call and stays; and the name of the log is
//! given by a rename, which replaces a link and never follows it.
//!
//! The number in a test name is the number of the test case it covers: the cases 1 to 17 of
//! kind A. A case with parts has one test for each part, with the letter of the part or the
//! letter of the entry that it stages behind the number: 22 tests. The cases with a real
//! wrapper, 20 to 28, are the target `wrapper_links`.
//!
//! **No `pero` process (specification, XN1 to XN3).** Nothing here builds or starts the
//! `pero` executable or names a function of the harness that does: this target uses nothing
//! of the harness at all. No test sends a signal, and none asks the product for one. So this
//! target is one of the four test commands that may be run on a tree with unfinished code:
//!
//! ```text
//! cargo test -p pero-acceptance --test wrapper_links_pure
//! ```
//!
//! **The one process (XN7).** Case 6 runs the command `mkfifo` to its end, with its standard
//! input from `/dev/null`: the acceptance crate has no `unsafe` and cannot make a named pipe
//! itself. Nothing else is started, and `std::process` is named for that command alone.
//!
//! **Nothing can wait (XN7).** Case 6 is the one case with a named pipe. Its test opens the
//! pipe itself for reading and writing before the code under test runs and holds that handle
//! to its end, so an open of the pipe by a product at fault returns at once; the code under
//! test is a creation, which writes the 11 bytes of a header at most; and the test never
//! reads from the pipe. No case puts a pipe in front of a drop.
//!
//! **Every link leads into a folder of the test (XN9).** A case makes two folders in a
//! temporary folder of its own, `attempt` and `outside`. Every link that it stages is at a
//! name in `attempt` and leads into `outside`, a dangling one to a free name there. The test
//! takes a picture of `outside` at its start, every entry with its kind, its bytes and its
//! number of names, and compares it at its end: that is how a case shows that nothing
//! outside the attempt folder was written. No test needs root or a second user, and the one
//! mode that a test changes is that of a file of its own, in case 1 (b).
//!
//! **A look before every read (XN8).** Where a case expects a regular file at a name, the
//! test first looks at the name without following a link and fails when the name holds
//! anything else; only then does it read.
//!
//! **A case that cannot stage what it needs fails** with a message that says so: a link, a
//! hard link or a named pipe that cannot be made is never a reason to leave a case out, and
//! no case ends as passed without having run.
//!
//! **What a test expects** is fixed by `test-cases.md`: `BEFORE` and `AFTER`, the file of
//! case 6 of 123 in front of and behind its first drop, and the file of case 7 of 123. The
//! tests build these bytes with the encoders of the contracts and check their lengths.
//!
//! **Time.** No test sleeps, reads a clock or asserts how long something took.
//!
//! **Files.** Every case, and every part of a case, has a temporary folder of its own, which
//! is removed when the test ends, and keeps less than 1 MiB in it (XN13).

mod creation;
mod drop;
mod support;
