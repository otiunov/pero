//! Acceptance tests of task 134-config-sources, written from
//! `tasks/134-config-sources/spec.md` and `test-cases.md`: the scan of the sources and the
//! workflow files of a space folder (`scan_space`, `SpaceScan`, `WorkflowFile`, `FileStamp`),
//! the read of one workflow file, and the lookup of a working directory by the apps root
//! search order (`resolve_workdir`), in the crate `pero-config`.
//!
//! The number in a test name is the number of the test case it covers. Every case of kind A
//! has one test: the cases 1 to 60. A case with several parts is one test that walks its
//! parts and names the failing part in its message.
//!
//! Four things are written on the word of design review 1 and not as `test-cases.md` has
//! them:
//!
//! - Case 19 (d) has no folder `S/d`, and nothing is checked about a `pero` link of a
//!   subfolder that leads nowhere, in either direction (finding 2).
//! - Case 18 has a part (d), one folder that a link shows as two sources; case 25 (a) has one
//!   more entry, a link that leads nowhere with a line feed in its name; case 26 has a second
//!   part, a source whose name is not UTF-8 (finding 9).
//! - Case 26 fails when the file system refuses a name that is not UTF-8 and
//!   `pero_platform::Platform::current()` is Linux. Only on another system does it say that
//!   it did not run (finding 10 (a)).
//! - The cases 20, 21 and 57 and the second part of case 28 pass themselves over only when
//!   a folder of the mode `0o000` can be listed and `pero_platform::current_uid()` is 0. For
//!   any other user such a listing fails the test (finding 10 (b)).
//!
//! The rules of the test cases hold for every module:
//!
//! - The tests call `pero-config` in process, on temporary folders that they make
//!   themselves, without a clock, without a runtime and without the network. None starts
//!   `pero`. The one process that a test starts is the command `mkfifo`, which ends at once.
//! - `t` is the path of a new `tempfile::tempdir()`, as a text, used as it is and not made
//!   canonical; `S` is `<t>/space`.
//! - No test reads or changes the environment or the current directory of its process, and
//!   none reads a clock, sleeps or waits for time to pass. A file date is set with
//!   `File::set_modified` to a moment built from `std::time::UNIX_EPOCH`, and no case rests
//!   on the date that the file system gives a new file.
//! - The cases 23 and 42 run the call under test in a thread of their own and wait for its
//!   result through `wait_for` of the harness, whose watchdog only ends a failing test.
//!   Nothing ever opens a named pipe: not a test, and not a correct `pero-config`.
//! - A test that takes a permission away keeps the result of the call under test, gives the
//!   mode back and only then checks the result. The mode is held by a guard that also gives
//!   it back when the test fails in between, so the temporary folder can always be removed.
//! - A case that cannot run where it is says so with one line, written directly to
//!   `std::io::stderr()`, which the test runner does not hold back: `config_sources: case N
//!   did not run: <reason>`. Case 38 has a line of its own form for its last part.
//! - A test names the variant of an error that it expects and treats every other result as a
//!   failure with a wildcard arm. No test matches an error enum of the crate exhaustively.
//! - Of the cause of an error only `kind()` is compared, where a case names it. The text
//!   that the system writes is never compared, and neither is the kind for a link that leads
//!   in a circle.
//! - The largest file that a test writes has 262 145 bytes. The cases 29 and 30 create about
//!   10 000 empty files each. No test names `/dev/zero`, `/dev/random` or a terminal, and no
//!   test scans or looks up below a folder that it did not make, except for texts that name
//!   nothing.

mod files;
mod folder;
mod limit;
mod reading;
mod result;
mod sources;
mod stamps;
mod support;
mod surface;
mod volumes;
mod workdir;
