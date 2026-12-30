//! Acceptance tests of task 220-preflight-layers, written from
//! `tasks/220-preflight-layers/spec.md` and `test-cases.md` (design iteration 2): layer 2 of
//! the preflight check, `check_environment`, and the report of layers 1 and 2 for the bytes
//! of one workflow file, `check_file`, in the crate `pero-preflight`.
//!
//! The number in a test name is the number of the test case it covers. Every case of kind A
//! has one test: the cases 1 to 100 and 113 to 117, 105 tests. A case with several parts is
//! one test that walks its parts and names the failing part in its message.
//!
//! The rules of the test cases hold for every module:
//!
//! - The tests call `pero-preflight` in process, on temporary folders that they make
//!   themselves, without a clock, without a runtime and without the network. None starts
//!   `pero`, and none starts a process except `mkfifo`, which ends at once (cases 62 and 80).
//!   Case 117 starts one thread and joins it.
//! - `t` is the path of a new `tempfile::tempdir()`, as a text, used as it is and not made
//!   canonical. `support::Scene` makes it with the five empty folders `OWN`, `MAIN`, `SRC`,
//!   `BIN` and `BIN2` and with `ENV`, and fails with a line that says so when `t` is not made
//!   of plain characters or is too long for the expected texts.
//! - A text reaches the function under test exactly as the case gives it: a workflow is read
//!   from a text of the case with `pero_workflow::check_bytes`, and “`W` with `run` = …” sets
//!   the field of the workflow that was read.
//! - An expected text is written as `test-cases.md` writes it, with `<t>` for the case
//!   folder, and a list of findings or of commands is compared in full and in its order.
//! - Every answer of every test goes through the helper of “Every answer”
//!   (`support::every_message`): `Scene::check`, `support::check` and `Scene::check_file`
//!   call it. The last of its four checks is left out for the third pair of case 75 and for
//!   case 113, and nowhere else. Every finding of every answer of `check_environment` must
//!   have the layer `environment`.
//! - No test reads or changes the environment or the current directory of its process, and
//!   none reads a clock, sleeps or waits for time to pass. The programs that the tests write
//!   are never started: case 67 writes one that would leave a file behind, and looks for it.
//! - The cases 62 and 80 run the call under test in a thread of their own and wait for its
//!   result through `wait_for` of the harness, whose watchdog only ends a failing test.
//!   Nothing ever opens a named pipe: not a test, and not a correct `pero-preflight`.
//! - A test that takes a permission away from a folder keeps the result of the call under
//!   test, gives the mode back and only then checks the result. The mode is held by a guard
//!   that also gives it back when the test fails in between, so the temporary folder can
//!   always be removed.
//! - The cases 31, 47 and 64 need a user whom permissions stop. Each asks first
//!   (`support::permissions_stop_this_user`): as the user id 0 it writes one line directly to
//!   `std::io::stderr()`, `preflight_layers: case N did not run: the user is not stopped by
//!   permissions`, and ends as passed; its verdict comes from a run as an ordinary user. For
//!   any other user whom permissions do not stop the test fails.
//! - Nothing is created outside the temporary folder of a test. The paths outside it that a
//!   function under test is asked about are `/bin/sh`, `/usr` and `/nonexistent-220/tool`
//!   (cases 60, 61 and 99, the last with the roots `/` and `/bin`). Other absolute paths of
//!   the cases, such as `/etc/passwd`, are texts that are refused before the file system is
//!   asked, or values that nothing looks at.
//! - The text that the system writes as the cause of an error is never compared.

mod bare_words;
mod commands;
mod general;
mod names;
mod order;
mod passing;
mod probe;
mod program_words;
mod report;
mod result_check;
mod slash_words;
mod support;
mod surface;
mod workdirs;
