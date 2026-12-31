# 027-harness-exe-callers: test cases

33 cases: 8 H, 10 A, 10 C, 5 R. The statements are those of `spec.md`, section 6.

**Kinds.**

- **H**: a unit test of the harness library, in a module `tests` below the last line of `tests/acceptance/src/exe.rs` (cases 1 to 7) or of `tests/acceptance/src/sandbox.rs` (case 8). The acceptance test author writes them; they are frozen with the file.
- **A**: an acceptance test, in the new target `tests/acceptance/tests/harness_exe_callers/`, with the files `main.rs` and `support.rs`. The acceptance test author writes them; they are frozen.
- **C**: a command, with what it must show. Who runs it is named in the case.
- **R**: a point that is read in review.

This task has no developer, so no case is left to a developer’s unit tests.

**No case starts the `pero` binary outside the harness.** The cases 1 to 7 and 9 to 16 start no process and build nothing. Case 8 and case 17 have the harness build the binary and start nothing. Case 18 starts a daemon and two commands through `Sandbox`. Nobody runs the binary by hand (W6).

## Conventions

- `REFUSAL` is the text `pero_exe() gives the path of the pero executable to the harness only: `, with one space at its end.
- `ADVICE` is the text ` is not one of its callers; a test starts pero through Sandbox, and pero prune through PruneSandbox`, with one space at its beginning.
- **The message of a call** is the value of its panic, taken with `std::panic::catch_unwind`, as a `String`. A call that returns, or a panic whose value is no `String`, fails the case.
- **The place of a message** is what stands between `REFUSAL` and `ADVICE`, split at its last colon into a file and a line. A message that does not begin with `REFUSAL` or does not end with `ADVICE` fails the case.
- **This file** is `file!()` of the file in which the test is written.
- **Between the markers**: the test takes `line!()` on a line of its own before the call and on a line of its own after it, and the line of the place is greater than the first and smaller than the second.
- **A closure and a value are different calls.** `catch_unwind(|| pero_exe())` is a call written in the file of the closure. `catch_unwind(pero_exe)` hands the function on as a value, and the place is then a file of the standard library (specification, section 7, rows 2 and 8). Each case says which form it uses.
- No case compares a path of this machine: not the folder of the workspace, not the folder of the toolchain. A file is compared with `file!()` or by its ending.
- The texts of the two fixed parts are written out in the target; the constants of `exe.rs` are private.

## H: unit tests of the library

| # | Kind | Starting state | Action | Expected | Statement |
| --- | --- | --- | --- | --- | --- |
| 1 | H | None | `is_caller(own, file)` for each row of table 1a | `true` for every row | G2, G3 |
| 2 | H | None | `is_caller(own, file)` for each row of table 2a | `false` for every row | G2, G7 |
| 3 | H | None | Take `file!()` in `exe.rs` | It ends with `src/exe.rs`. With `folder` its rest in front of that ending, `is_caller(file!(), folder + entry)` is `true` for each of the four entries, and `is_caller(file!(), file!())` is `false` | G2, G7 |
| 4 | H | None | Look at `CALLERS` and read the four files below `env!("CARGO_MANIFEST_DIR")` | The list is exactly `src/prune.rs`, `src/sandbox.rs`, `src/wrapper.rs`, `tests/skeleton/harness.rs`, in that order; sorting it changes nothing and no entry stands twice; it holds neither `src/exe.rs` nor `src/lib.rs`. Each of the four files can be read, holds the text `pero_exe()` and does not hold the text `track_caller` | G3, G8 |
| 5 | H | None | A test with `#[should_panic(expected = "pero_exe() gives the path of the pero executable to the harness only: ")]` whose body is `let _ = pero_exe();` | The test passes | G2, G4 |
| 6 | H | None | The message of `pero_exe()` called in a closure that is written in `exe.rs`, `catch_unwind(\|\| pero_exe())` | It is exactly `REFUSAL`, this file, a colon, a line between the markers, and `ADVICE` | G2, G4 |
| 7 | H | None | The message of the function called through a pointer, `let pointer: fn() -> &'static Path = pero_exe; catch_unwind(pointer)`, and of the function handed on as a value, `catch_unwind(pero_exe)` | Each begins with `REFUSAL` and ends with `ADVICE`. The file that is named is not compared | G2, G3 |
| 8 | H | `let sb = Sandbox::new()` | `let plain = sb.command(&["daemon", "x"]); let with = sb.command_with_pero_on_path(&["daemon", "x"]);`, neither started | Both have the same program, which is `pero_exe()`, the same two arguments and no working directory. Both have seven variables with the same names, none removed. Every value is the same in both, but for `PERO_DAEMON_PATH`: in `plain` it is `/usr/bin:/bin`, and in `with` it is the parent folder of `pero_exe()` as text, a colon and `/usr/bin:/bin`. That folder begins with `/` | P1, P4, K1 |

**Table 1a.** `REL` is `tests/acceptance/src/exe.rs`, and `ABS` is `/work/pero/tests/acceptance/src/exe.rs`.

| `own` | `file` |
| --- | --- |
| `REL` | `tests/acceptance/src/prune.rs` |
| `REL` | `tests/acceptance/src/sandbox.rs` |
| `REL` | `tests/acceptance/src/wrapper.rs` |
| `REL` | `tests/acceptance/tests/skeleton/harness.rs` |
| `ABS` | `/work/pero/tests/acceptance/src/prune.rs` |
| `ABS` | `/work/pero/tests/acceptance/src/sandbox.rs` |
| `ABS` | `/work/pero/tests/acceptance/src/wrapper.rs` |
| `ABS` | `/work/pero/tests/acceptance/tests/skeleton/harness.rs` |
| `src/exe.rs` | `src/sandbox.rs` |

**Table 2a.**

| `own` | `file` | What it is |
| --- | --- | --- |
| `REL` | `tests/acceptance/src/exe.rs` | The file of the function, which a function pointer reports |
| `REL` | `tests/acceptance/src/lib.rs` | The file that exports the name |
| `REL` | `tests/acceptance/src/child.rs` | Another file of the library |
| `REL` | `tests/acceptance/tests/skeleton/main.rs` | Another file of the target of the listed test file |
| `REL` | `tests/acceptance/tests/skeleton/run.rs` | The same |
| `REL` | `tests/acceptance/tests/ops_wire_prune/helper.rs` | A file of another target |
| `REL` | `crates/pero/src/sandbox.rs` | A file of that name in another crate |
| `REL` | `src/sandbox.rs` | An entry without the folder |
| `REL` | `/work/pero/tests/acceptance/src/sandbox.rs` | An absolute spelling in a build that spells relative |
| `ABS` | `tests/acceptance/src/sandbox.rs` | The reverse |
| `ABS` | `/work/other/tests/acceptance/src/sandbox.rs` | The same crate in another folder |
| `ABS` | `/work/pero/tests/acceptance/src/exe.rs` | The file of the function, absolute |
| `REL` | `tests/acceptance/tests/x/tests/acceptance/src/sandbox.rs` | A mirror of the whole path below a target; it ends with a listed text |
| `REL` | `tests/acceptance/tests/x/src/sandbox.rs` | A mirror below a target |
| `REL` | `tests/acceptance/tests/x/../../src/sandbox.rs` | A path with `..` |
| `REL` | `tests/acceptance/./src/sandbox.rs` | A path with `.` |
| `REL` | `tests/acceptance//src/sandbox.rs` | Two slashes |
| `REL` | `tests/acceptance/src/sandbox.rs/` | A slash at the end |
| `REL` | `tests\acceptance\src\sandbox.rs` | Backslashes |
| `REL` | `Tests/acceptance/src/sandbox.rs` | Another case of a letter |
| `REL` | `/rustc/0000/library/core/src/ops/function.rs` | A file of the standard library |
| `REL` | the empty text | Nothing |
| `tests/acceptance/src/other.rs` | `tests/acceptance/src/sandbox.rs` | `own` does not end with `src/exe.rs` |
| the empty text | `src/sandbox.rs` | The same |
| the empty text | the empty text | The same |

## A: the target `harness_exe_callers`

`support.rs` is a support file of the target and is not on the list. It holds three things and nothing that starts a process:

- `pub fn plain() -> &'static Path`, a function without an attribute whose body is `pero_exe()`;
- `#[track_caller] pub fn tracking() -> &'static Path`, whose body is `pero_exe()`;
- a `macro_rules!` macro without arguments that expands to `pero_acceptance::pero_exe()`, made visible to `main.rs`.

No case uses the value that `pero_exe()` returns: every call of it in this target is refused.

| # | Kind | Starting state | Action | Expected | Statement |
| --- | --- | --- | --- | --- | --- |
| 9 | A | None | The message of `pero_exe()` called in a closure written in `main.rs` | It is exactly `REFUSAL`, this file, a colon, a line between the markers, and `ADVICE`. This file ends with `tests/harness_exe_callers/main.rs` | G1, G2, G4 |
| 10 | A | None | A test with `#[should_panic(expected = "pero_exe() gives the path of the pero executable to the harness only: ")]` whose body is `let _ = pero_exe();` | The test passes | G2, G4 |
| 11 | A | None | The message of `support::plain()` | The file of its place ends with `tests/harness_exe_callers/support.rs` | G2 |
| 12 | A | None | The message of `support::tracking()` called in a closure written in `main.rs` | The file of its place is this file, and the line is between the markers | G2 |
| 13 | A | None | The message of the macro of `support.rs` used in a closure written in `main.rs` | The file of its place is this file | G2 |
| 14 | A | None | The message of the function under another name, `use pero_acceptance::pero_exe as other;` and `other()` in a closure, and by its full path, `pero_acceptance::pero_exe()` in a closure | The file of each place is this file | G1, G2 |
| 15 | A | None | The message of the function called through a pointer: `let pointer: fn() -> &'static Path = pero_exe;` and the pointer handed to `catch_unwind` | It begins with `REFUSAL` and ends with `ADVICE`. The file that is named is not compared | G2, G3 |
| 16 | A | None | The message of the function handed on as a value, three times: `catch_unwind(pero_exe)`; `std::thread::spawn(pero_exe).join()`, whose error is the value of the panic; and a `Box<dyn Fn() -> &'static Path>` made of the function, called inside `catch_unwind` | Each begins with `REFUSAL` and ends with `ADVICE`. The file that is named is not compared | G2 |
| 17 | A | `let sb = Sandbox::new()` | In this order: (1) the message of `pero_exe()` in a closure; (2) `sb.command(&["--version"])`, not started; (3) `launcher(&sb)`; (4) the message of `pero_exe()` in a closure again | (1) and (4): the file of the place is this file. (2) returns a command whose arguments are `["--version"]`, and (3) returns: the harness gives this file a command and a launcher, and the binary is built by then. (4) is refused after the build. Nothing is started | G5, G6 |
| 18 | A | `let sb = Sandbox::new()`; the workflow file `ver` below, written with `sb.write_workflow("demo", "ver", …)` | `let mut daemon = sb.spawn_daemon_with(sb.command_with_pero_on_path(&["daemon"])); daemon.wait_ready();` then `let id = sb.run_start("demo", "ver");` and `sb.wait_finished(&id)`; then `sb.pero(&["--version"])` | The run ends with `RunStatus::Success`. The step `ver` has one attempt with the exit code 0. Its `invocation.env` has a `PATH` that is a folder, a colon and `/usr/bin:/bin`; the folder begins with `/` and holds no colon. The file `where.txt` of the apps root is that folder, `/pero` and a line feed. `sb.pero(&["--version"])` ends with the code 0, and the file `version.txt` of the apps root is its standard output | P3, P1 |

The workflow file of case 18:

```yaml
format: 1
name: ver
steps:
  - id: ver
    run: command -v pero > where.txt && pero --version > version.txt
    timeout: 1m
```

That a step of the plain daemon gets `PATH=/usr/bin:/bin` is held by the frozen cases 14, 15 and 37 of 020, which do not change (K1). No case of this task expects that such a step finds no `pero`: on a machine with an installed `pero` in `/usr/bin` it would.

## C: commands

Each is run in the worktree of the task, as a user that is not root, with a time limit, and its output goes to a file.

| # | Kind | Who | Command | Expected | Statement |
| --- | --- | --- | --- | --- | --- |
| 19 | C | Everybody, as the first command on a tree on which the whole check has not run | `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone | 1 passed | W4 |
| 20 | C | Author, integration tester | `cargo test -p pero-acceptance --lib` | Every test passes: the eight of main (the cases 44 to 46 of 020 and 69 to 73 of 233) and the cases 1 to 8 | G1 to G8, P1, K3 |
| 21 | C | Author, integration tester | `cargo test -p pero-acceptance --test harness_exe_callers` | Every test passes: the cases 9 to 18 | G1 to G6, P3 |
| 22 | C | Author, integration tester | `cargo test -p pero-acceptance --test skeleton`, then `--test ops_wire_prune`, then `--test wrapper_run` | All pass with the tests they have on main; `skeleton` has 43, and its cases 37 and 39 call the function from the listed test file. The three targets go through `sandbox.rs`, `prune.rs` and `wrapper.rs` | G2, G6, K1, K3 |
| 23 | C | Author | Before the change of the harness and after it: `cargo test -p pero-acceptance --no-fail-fast`, each into a file. From each file take the lines that begin with `test ` and end with `... ok`, `... FAILED` or `... ignored`, and sort them | Every line of the first list stands in the second as often as in the first. The second has in addition exactly the tests of the cases 1 to 18. No line names a failure | K3, W3 |
| 24 | C | Code reviewer | `git apply --check --reverse tasks/027-harness-exe-callers/frozen-change.diff`, and `git diff --stat main...HEAD` | The first passes, or `notes.md` names every line that differs. The second names the files of W1 and no other | W1, W2 |
| 25 | C | Author on the day of the change; publish session after the update with main | `git grep -n pero_exe -- tests/acceptance crates scripts` on the branch, and with `main` and every local task branch as the ref | On the branch the name stands in `src/exe.rs`, `src/lib.rs`, the four files of the list and the two files of the new target, and nowhere else. On every other ref it stands in `src/exe.rs`, `src/lib.rs` and the four files of the list. Another file is reported to the main session and is not put on the list | G3, W5 |
| 26 | C | Author, integration tester, publish session | `scripts/check.sh`, after case 19 | Green | K4 |
| 27 | C | Integration tester | On Linux in a container, as an ordinary user, as the integration runs of 230 and 233 were made: the commands of the cases 19 to 22 | All pass. If the session has no container, it says so, and case 28 is the first run on Linux | G2, G7; specification, section 8 |
| 28 | C | Publish session | The check of the pull request on Linux | Green. A red library test or a red target `harness_exe_callers` there is a finding, reported with the message it printed, which names the spelling of the files on the runner | G7; specification, section 8 |

## R: reading

| # | Kind | What is read | Expected | Statement |
| --- | --- | --- | --- | --- |
| 29 | R | The body of `pero_exe()` | The check is its first statement, in front of the stored path. Nothing is read, built or started before it, and the function returns only behind it. The design saw this with a build program that does not exist (`notes.md`) | G5 |
| 30 | R | The four files of the list | No function carries `#[track_caller]`. `pero_exe` is called as `pero_exe()` and never handed on as a value. No public function, macro or public value gives the path or the folder of the binary to a caller as a path or a text | G8, P4 |
| 31 | R | The diff of the three library files against main | It is `frozen-change.diff` and the two modules of unit tests. In `prune.rs` only comment lines differ. `Sandbox::command`, `STEP_PATH` and `lib.rs` are untouched | K1, K2, W1 |
| 32 | R | The new target and the new unit tests | No `Command` is built on a path of the binary, and none is started outside `Sandbox`. No test reads a program or a variable off a command, but case 8, which is inside the library and starts nothing. Case 18 takes the folder from the step state only to compare two texts. Nothing sleeps, reads the time or uses the network; there is no `unsafe` and no `cfg(target_os)` | W6; `CLAUDE.md`, “Code rules” |
| 33 | R | `command_with_pero_on_path` | It panics with the message of section 4.2 of the specification when the parent folder of the path is missing or empty, is not valid UTF-8 or holds a colon, and sets nothing else than the one variable. No test can stage it | P2 |

## Coverage

| Statement | Cases |
| --- | --- |
| G1 | 9, 14, 20 |
| G2 | 1, 2, 3, 5 to 7, 9 to 16, 22, 27 |
| G3 | 1, 4, 7, 15, 25 |
| G4 | 5, 6, 9, 10 |
| G5 | 17, 29 |
| G6 | 17, 22 |
| G7 | 2, 3, 27, 28 |
| G8 | 4, 30 |
| P1 | 8, 18 |
| P2 | 33 |
| P3 | 18 |
| P4 | 8, 30 |
| K1 | 8, 22, 31 |
| K2 | 31 |
| K3 | 20, 22, 23 |
| K4 | 26 |
| W1 | 24, 31 |
| W2 | 24 |
| W3 | 23 |
| W4 | 19 |
| W5 | 25 |
| W6 | 32 |

## Notes for the acceptance test author

- The tests pass with `frozen-change.diff` applied and not without it: on main the cases 1 to 4, 8 and 18 do not compile, and the cases 5 to 7 and 9 to 17 fail, because the function returns.
- A refused call prints its panic to the standard error of the test program. That is expected; do not install a panic hook, which is one for the whole process.
- The linter of the pinned toolchain did not report `|| pero_exe()` as a needless closure in the run of the design. Should it, keep the closure and allow the lint on that line with a reason: the closure is the case.
- The module of unit tests in `sandbox.rs` is inside a listed file, so it may call `pero_exe()`; the one in `exe.rs` is not, and every call there is refused. Neither module may hold the word `track_caller`, nor may anything else in the four files (case 4).
- Test names carry the number of their case, as in the other targets.
