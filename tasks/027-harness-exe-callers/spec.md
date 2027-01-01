# 027-harness-exe-callers: `pero_exe()` becomes private to the harness library

Design pass 1, iteration 2. It answers `design-review-1.md`; `notes.md`, “Answers to design review 1”, has one line for each finding. Against iteration 1 the mechanism is another one: the function is private to the library, where iteration 1 checked a list of caller files at run time (F1), and the method of `Sandbox` for the `PATH` of a step has left the task (F2). The task owns the acceptance harness, the crate `pero-acceptance` in `tests/acceptance/`, and changes no product code. Line numbers are those of main `630e6e6`.

**What the task holds.** The harness offers a test no function that returns the path of the `pero` binary: a test file that names `pero_exe` does not compile.

**What it does not hold.** The path itself. A test still reads it in one line off a command of the sandbox, and it has other ways; section 9 names each. The guard is for a slip and not for intent (D8).

## 1. Scope

**The line of the board,** as design review 1 changed it: `pero_exe()` of the acceptance harness becomes private to the library (`pub(crate)`, not exported), and the two assertions of 020 that name it move into the unit tests of the library. Steps 1, 2 and 2a, then a code review of the harness change and the integration run; no step 3. The acceptance tests of 231 wait for the merge.

**Why.** `pero prune` deletes. A `pero` process that a test starts on a `Command` of its own inherits the environment of the test, `HOME` included, and with the built-in defaults it works on `.pero/data` in the home folder of whoever runs the tests (230, D27 and OT8; 233, WT1, fifth way). Today `pero_exe()` is exported, so the plainest form of that slip is one call away: take the path, build a `Command`, start it. This task takes the function away from the tests.

**In scope.**

- `tests/acceptance/src/exe.rs`: the visibility of the function, its comment with one documentation test, and the two moved tests.
- `tests/acceptance/src/lib.rs`: one line leaves.
- `tests/acceptance/tests/skeleton/harness.rs`, the frozen test file of 020: one assertion of case 37 and the whole of case 39 leave, with two imports (section 8).
- `tests/acceptance/src/prune.rs`: the comment that says today that no code refuses a path from `pero_exe()`.
- The process of this task, which has no developer step (section 10).

**Out of scope.**

- Every other way to a path of the binary. Section 9 names each and says why it stays.
- A method of `Sandbox` for the `PATH` of a step. It belongs to 231; the text of design 1 is kept for it in section 12.
- `src/sandbox.rs`, `src/wrapper.rs`, `src/child.rs` and every other file under `tests/acceptance/`.
- Product code: nothing under `crates/` changes.
- The documents of 020 and of 233: they are not amended (D7).

## 2. What is there today

On main `630e6e6`, `pero_exe()` is `pub` in `src/exe.rs` (line 11) and exported from `src/lib.rs` (line 40):

```rust
/// The path of the `pero` executable of this workspace, built on the first call.
pub fn pero_exe() -> &'static Path {
    static EXECUTABLE: OnceLock<PathBuf> = OnceLock::new();
    EXECUTABLE.get_or_init(build_pero)
}
```

Inside the library three files call it: `src/sandbox.rs` in line 195 (`Sandbox::command`), `src/wrapper.rs` in line 35 (`launcher`) and `src/prune.rs` in line 606 (`PruneCall::run`). Each imports it as `crate::exe::pero_exe` and does not use the export.

Outside the library one file names it, on main and on every open branch (section 11): the frozen test file `tests/skeleton/harness.rs` of 020, in its import (line 13), in one assertion of case 37 (line 160) and in case 39 (lines 319 and 320). So the export has one user, and that user is two tests of the harness itself.

## 3. Decisions

- **D1. The function is private to the library.** It becomes `pub(crate)`, and `lib.rs` no longer exports it. A file outside the library that names it does not compile. Against the list of design 1 this is one changed and one removed line of code, it refuses when the test is built and not when it runs, and it changes nothing that runs for the tests that exist. Reference: design review 1, F1; `CLAUDE.md`, “Tests” (the harness is frozen, so the mechanism is chosen once and should be no larger than D8 needs); 230, OT8; 233, WT1.
- **D2. The two assertions of 020 that name the function move into unit tests of the library, word for word.** The one line of case 37 and the whole of case 39 cannot stay in a test file, because a test file can no longer name the function. This is a change of two frozen cases of 020, and the specification puts it to its review as that (section 8). Nothing that they assert is lost. The cases 44 to 46 of 020 and 69 to 73 of 233 are unit tests of the library already. Reference: `CLAUDE.md`, “Tests”: a frozen test changes through specification review; design review 1, F1 and point 2 of “What iteration 2 has to show”.
- **D3. The moved tests stand in `src/exe.rs`** (assumption A7). It is the file of the function that both of them test, and the task changes it anyway. So `src/sandbox.rs` is not touched, and the freeze names four files. Design review 1 left the file to the design; in the reviewer’s scratch copy the two tests stood in `src/sandbox.rs`.
- **D4. One documentation test with `compile_fail` holds that the name is not public** (G3). A test target cannot hold “this does not compile”: a target with such a line is not built. A documentation test can, without a new dependency, and `cargo test` runs the documentation tests of the library in every check. Its limits are in section 15.
- **D5. One line of `lib.rs` leaves, against the rule of 020 for that file.** The rule, in `lib.rs` itself and in section 10 of `tasks/020-skeleton/spec.md`: “A later task puts its helpers into a file of its own in this folder and touches this file only by the lines that declare and export that file.” The line `pub use exe::pero_exe;` exports a file of 020, not one of this task. The rule was written to keep tasks that run at the same time from changing the same frozen lines; this line is removed once, through this review, and no open branch touches it or a line next to it (section 11).
- **D6. The comment of `src/prune.rs` is brought up to date** (assumption A3). It is a frozen file of 233, and its module comment is the text of the rule WT1 for every test. It says today that no code refuses a path that “comes from `pero_exe()`”; after this task no test file can call that function.
- **D7. No earlier specification is amended** (assumption A4). This specification says what changes in them. Of 020: section 5.8 lists `pub fn pero_exe()` in the interface of the harness, and it leaves that interface; H3 and H5 stand as written, because they say what the function does and what `Sandbox::command` is built on, and both are held as before; in `test-cases.md` case 39 and one clause of case 37 are unit tests of the harness from now on, as the cases 44 to 46 are, and `notes.md` lists the test of case 39 under its old name. Of 233: the fifth way of WT1 is narrowed as the comment of section 5 says. 233 changed `child.rs` of 020 in the same way, without an amendment of 020.
- **D8. The guard is for the slip, not for intent** (D11 of design 1). After this task a test still has several ways to a path of the binary (section 9). None of them is a function that the harness offers for the purpose, each takes code written against a stated rule, and each is found by reading. The specification claims no more.
- **D9. The process** is the one of the board (section 10; assumption A6). Reference: `CLAUDE.md`, “Tests”: “A change that went through specification review is made by the acceptance test author”; design review 1, point 6; 026 and 034 as precedents for a change of frozen files, `tasks/233-ops-wire-prune/test-change-1.md` as the precedent for a design reviewer who reads harness lines against a specification.
- **D10. No new dependency, no change of a manifest, no new test target.** The lightness budget is not touched: nothing of the product changes.

## 4. The interface

### 4.1 `tests/acceptance/src/exe.rs`

```rust
/// The path of the `pero` executable of this workspace, built on the first call.
pub(crate) fn pero_exe() -> &'static std::path::Path;
```

The name, the place, the signature and the body are those of main; only the visibility changes. `src/lib.rs` keeps the line `mod exe;` and has no `pub use` of that module. The public interface of `pero_acceptance` is that of main without the one name `pero_exe`; nothing is added to it.

The comment of the function gains the reason and one documentation test. The test is this block, and the one line of code in it is part of this interface:

````text
/// ```compile_fail
/// use pero_acceptance::pero_exe;
/// ```
````

With the diff of section 5 applied to main `630e6e6`, the test program of the documentation tests names it `tests/acceptance/src/exe.rs - exe::pero_exe (line 17) - compile fail`.

### 4.2 The unit tests of `tests/acceptance/src/exe.rs`

The file ends with a module `tests` under `#[cfg(test)]` that holds two tests and nothing else:

```rust
#[test]
fn case_37_a_command_of_the_sandbox_has_the_executable_as_its_program();

#[test]
fn case_39_the_executable_is_built_once_and_runs();
```

The test program of the library names them `exe::tests::case_37_a_command_of_the_sandbox_has_the_executable_as_its_program` and `exe::tests::case_39_the_executable_is_built_once_and_runs`. Their bodies are in section 8.

There are no exit codes, file formats or error types in this task: the harness reports by panics, and the guard reports through the compiler.

## 5. The change of the frozen files

The acceptance test author makes the change, after the review of this specification. Four files change. Three were frozen by 020 and one by 233; two of the three were changed since by later tasks, each through its own acceptance test author (`src/lib.rs` by 120, 150, 160, 233 and 200; `tests/skeleton/harness.rs` by 019 and 032).

**What binds.** The whole change under `tests/acceptance/` is one unified diff against main `630e6e6`, `frozen-change.diff` in this folder, in the form of `tasks/034-platform-open-macos-26/frozen-change.diff`. It holds the tests of this task too, because the moved tests are fixed word for word and the documentation test is three lines of a comment. It adds 60 lines and removes 30: `src/exe.rs` 47 and 1, `src/lib.rs` 0 and 1, `src/prune.rs` 6 and 4, `tests/skeleton/harness.rs` 7 and 24. The author applies it and writes no other line under `tests/acceptance/` (W2).

Applied to the four files of main `630e6e6` in a scratch folder, `git apply` placed every hunk without an offset, and the result was byte for byte the tree with which the runs of section 13 were made. On the branch of the task as it stands, which was made from `dcafbb5`, `git apply --check` passes too, with the hunk of `lib.rs` three lines higher and the last hunk of the test file one line higher. A context line that is empty in the source file is an empty line in the diff; `git apply` reads it as such.

| Change | File, lines at `630e6e6` | What | Statement |
| --- | --- | --- | --- |
| exe-1 | `src/exe.rs`, 11 | `pub fn pero_exe()` becomes `pub(crate) fn pero_exe()` | G1 |
| exe-2 | `src/exe.rs`, new after 10 | Nine lines more in the comment of the function: an empty one, four that say why it is private and what a test uses in its place, an empty one, and the three lines of the documentation test | G3 |
| exe-3 | `src/exe.rs`, new after 78, the last line | An empty line and the module `tests`, 36 lines: a comment of three lines, the attribute, and the two moved tests with a comment of two lines and of one line | M3 |
| lib-1 | `src/lib.rs`, 40 | The line `pub use exe::pero_exe;` leaves | G1 |
| prune-1 | `src/prune.rs`, 34 to 37 | Four lines of the fifth way of WT1 in the module comment become six: the library gives a test no function for the path, because `pero_exe` is private to it; a path that a test takes from `Command::get_program`, from `std::env::current_exe()` or writes out is still refused by no code. Line 38 stays | K2 |
| harness-1 | `tests/skeleton/harness.rs`, 1 and 2 | The two lines of the header become five: the file holds the cases 33 to 38, 40, 41 and 43, and case 39 and the assertion of case 37 on the program of a command are unit tests in `tests/acceptance/src/exe.rs` | M4 |
| harness-2 | `tests/skeleton/harness.rs`, 9 | `use std::process::Command;` leaves | M4 |
| harness-3 | `tests/skeleton/harness.rs`, 13 and 14 | The name `pero_exe` leaves the list of the names imported from `pero_acceptance`; the two lines are broken anew, as `cargo fmt` breaks them | M4 |
| harness-4 | `tests/skeleton/harness.rs`, 160 | The assertion of case 37 on the program of the command leaves | M1 |
| harness-5 | `tests/skeleton/harness.rs`, 317 to 334 | Case 39 leaves: its attribute, the 16 lines of its function and the empty line behind it | M2 |

**Why the specification review can approve each file.**

- `src/exe.rs` (020, not changed since). The lines 12 to 78, which are the stored path, the build and the reading of its messages, are untouched, and so is the signature. What runs is what ran: only who may name the function changes. The added tests are the two of section 8.
- `src/lib.rs` (020). One export leaves, against the rule of 020 for that file (D5). The three callers inside the library do not use the export, and the one user outside is moved (D2). No line next to it is touched.
- `src/prune.rs` (233). Comment lines only, inside the module comment, and what they say is true after this task. No line of code changes; the lines 90 and 606, where the file imports and calls the function, are untouched. No merged test reads the comment.
- `tests/skeleton/harness.rs` (020). Two frozen cases change, and section 8 says line by line what leaves and where it stands afterwards. Every other test of the file is untouched.

## 6. Statements

### The guard

- **G1. The function is private to the library.** `tests/acceptance/src/exe.rs` declares it as `pub(crate) fn pero_exe() -> &'static Path`. `tests/acceptance/src/lib.rs` declares the module with `mod exe;` and has no `pub use` that names `exe` or `pero_exe`. No public item of the library has the name `pero_exe`.
- **G2. A file outside the library that names the function does not compile.** This holds for a test target of the acceptance crate, which is a crate of its own for the compiler, and in each form of naming it: the import `use pero_acceptance::pero_exe;`, the full path `pero_acceptance::pero_exe()`, the bare name behind `use pero_acceptance::*;`, and the path through the module, `pero_acceptance::exe::pero_exe()`. Section 7 has what the compiler of the pinned toolchain says to each; the wording of the compiler is not part of this statement.
- **G3. One documentation test holds G1.** The comment of `pero_exe` has one code block, marked `compile_fail`, whose one line is `use pero_acceptance::pero_exe;`. It is the only documentation test of the library. It passes on the tree of this task, and it fails on a tree in which the function is `pub` and `lib.rs` exports it.
- **G4. What the function does is unchanged** (H3 of 020). Its body and everything below it up to the module of tests are the lines 12 to 78 of main, untouched. The three calls inside the library, in `src/sandbox.rs`, `src/wrapper.rs` and `src/prune.rs`, are untouched.
- **G5. The library gives the path under no other name.** No public function, constant, macro or field of the library returns the path or the folder of the binary as a path or as a text: `Sandbox::command` gives a `Command`, `launcher` a `Launcher`, and `PruneCall::run` starts the process itself. That is so on main, and this task adds no public item. A public item that gave the path would be a change of a frozen harness file and would come only through the specification review of a task.

### The two cases of 020

- **M1.** Of case 37 of 020, the test `harness::case_37_a_sandbox_has_its_paths_its_clock_and_its_environment` of the target `skeleton`, exactly one line leaves: line 160, `assert_eq!(Path::new(command.get_program()), pero_exe());`. The test keeps its name and every other line.
- **M2.** Case 39 of 020, the test `harness::case_39_the_executable_is_built_once_and_runs` of the target `skeleton`, leaves the test file whole.
- **M3.** The module `tests` of `src/exe.rs` holds the two tests of section 4.2. The first has three statements: `let sb = Sandbox::new();`, `let command = sb.command(&["daemon"]);`, and the assertion of M1, character for character. The second has the name of case 39 and the 14 lines of its body, character for character but for four more spaces in front of each line that is not empty.
- **M4.** In the test file, `use std::process::Command;` leaves, because case 39 was its one user, and the name `pero_exe` leaves the list of imported names. `use std::path::Path;` stays; other cases use it. The header of the file says where case 39 and the assertion are. After the task no file under `tests/acceptance/tests/` holds the text `pero_exe`.
- **M5. The counts.** The target `skeleton` has 42 tests (43 on main). The library has 10 unit tests (8 on main). The library has 1 documentation test (none on main).

### What does not change

- **K1.** No other file under `tests/acceptance/` changes. `Sandbox::command` sets the seven variables it sets today, and `STEP_PATH` is `/usr/bin:/bin`.
- **K2.** Of `src/prune.rs` only the lines 34 to 37 change, and they are comment lines.
- **K3.** Every test of the acceptance crate that is on main is there afterwards, under the same name in the same test program, and passes, with one exception: `harness::case_39_the_executable_is_built_once_and_runs` of `skeleton` is `exe::tests::case_39_the_executable_is_built_once_and_runs` of the library. Exactly three names are new: that one, `exe::tests::case_37_a_command_of_the_sandbox_has_the_executable_as_its_program`, and the documentation test.
- **K4.** `scripts/check.sh` passes.

### The work

- **W1.** The task changes these files and no other: the four files of section 5; this task folder; and the section `## 027-harness-exe-callers` of `docs/open-questions.md`, which the design wrote. Nothing under `crates/`, `scripts/` or `.github/` changes, and neither do `Cargo.toml`, `Cargo.lock`, the manifests of the crates, `clippy.toml` or `CLAUDE.md`.
- **W2.** The lines under `tests/acceptance/` are those of `frozen-change.diff` and no other: on the finished branch `git apply --check --reverse tasks/027-harness-exe-callers/frozen-change.diff` passes from the root of the worktree, and `git diff --numstat main...HEAD -- tests/acceptance` gives the four files with the numbers of section 5. A line that has to differ goes through a specification review first (section 10).
- **W3.** The acceptance test author runs the whole acceptance crate before the change and after it and compares the results by the names of the tests (K3).
- **W4.** On a tree on which the whole check has not run yet, the first command is `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone; `scripts/check.sh` comes after it (233, “What anybody may run”).
- **W5.** The search of section 11 is repeated by the acceptance test author on the day of the change, and by the publish session on the branch after it was updated with main. A test file that names the function is reported to the main session: after the merge its target does not build, and its own task changes it.
- **W6.** Nobody starts the `pero` binary by hand in this task, with any arguments. The binary runs only inside tests of the harness.

## 7. What a test file meets

Run in a scratch copy of main `630e6e6` with the diff applied, on macOS 27.3 (arm64) with the pinned toolchain 1.101.0, in a throwaway target of the acceptance crate that was emptied afterwards. `notes.md` has the commands and the logs.

| The line in a test file | What the compiler says |
| --- | --- |
| `use pero_acceptance::pero_exe;` | `error[E0432]: unresolved import pero_acceptance::pero_exe`, “no `pero_exe` in the root” |
| `pero_acceptance::pero_exe()` | `error[E0425]: cannot find function pero_exe in crate pero_acceptance` |
| `use pero_acceptance::*;` and then `pero_exe()` | `error[E0425]: cannot find function pero_exe in this scope` |
| `pero_acceptance::exe::pero_exe()` | `error[E0603]: module exe is private`, with the note “function `pero_exe` is not publicly re-exported” |

No message names the rule. The comment of the function does, one step from the error, and so do the rule of `lib.rs`, “Start `pero` only through `Sandbox`”, and the module comment of `src/prune.rs`.

What the documentation test does when the tree is changed, each run in the same copy and taken out again:

| The tree | `cargo test -p pero-acceptance --doc` |
| --- | --- |
| As this task leaves it | 1 passed |
| The function `pub`, and `pub use exe::pero_exe;` back in `lib.rs` | The test fails: “Test compiled successfully, but it’s marked `compile_fail`.” |
| The function `pub`, not exported | 1 passed. The name is still out of reach, because the module `exe` is private; the test holds the export and not the keyword |
| The function `pub(crate)`, and the export back | The library does not build: `error[E0364]: pero_exe is only public within the crate, and cannot be re-exported outside` |

## 8. The two cases of 020 that move

This section is the change of frozen tests of 020 that the review of this specification rules on. Line numbers on the left are those of `tests/acceptance/tests/skeleton/harness.rs` on main `630e6e6`; on the right those of `tests/acceptance/src/exe.rs` with the diff applied.

**Case 37** (`tasks/020-skeleton/test-cases.md`, row 37; statements H4 and H5). The case looks at the paths, the clock and the command of a sandbox. One of its assertions names the function.

| In the test file | After the task |
| --- | --- |
| Line 140, `let sb = Sandbox::new();` | Stays, and is written once more in the unit test, line 101 |
| Line 159, `let command = sb.command(&["daemon"]);` | Stays, and is written once more in the unit test, line 102 |
| Line 160, `assert_eq!(Path::new(command.get_program()), pero_exe());` | Leaves the test file. Unit test `case_37_a_command_of_the_sandbox_has_the_executable_as_its_program`, line 103, character for character |
| Every other line of the case: the paths, the clock, the arguments, the seven variables, the drop | Stays, untouched |

So of H5, “`Sandbox::command(args)` is `pero_exe()` with the arguments, a cleared environment, and exactly these variables”, the program is held by the unit test and the arguments and the variables by the test file, as before.

**Case 39** (row 39; statement H3). The whole test moves.

| In the test file | After the task |
| --- | --- |
| Line 317, `#[test]`, and line 318, `fn case_39_the_executable_is_built_once_and_runs() {` | Lines 107 and 108, the same name |
| Lines 319 to 332, the body: `p` and `q`, the four assertions on them, the comment, and the run of `p` with `--version` through `Sandbox::run` with the assertion on its exit code | Lines 109 to 122, character for character, each line that is not empty with four more spaces in front |
| Line 333, `}`, and the empty line 334 | Line 123 |

What is different for case 39 as a unit test, and why nothing it asserts is lost:

- It runs in the test program of the library and no longer in that of `skeleton`. “Built once” is a statement about one process, and it is asserted inside one process as before.
- It calls the same function and runs the binary through the same `Sandbox::run`. The library has no code under `cfg(test)` but its modules of tests, so a unit test sees the harness that a test target sees.
- The `Command` on the path of the binary, line 329 of the test file, was the one `Command` in a test file of main that was built on that path. After the task it is built inside the library, as `Sandbox::command` builds its own.

**The imports and the header.** `use std::process::Command;` (line 9) had the one user of line 329 and leaves. The name `pero_exe` leaves the import of the lines 13 and 14. The header of the file, “Cases 33 to 41 and 43”, would be untrue, so it is reworded (change harness-1).

**The counts.** `skeleton`: 43 tests on main, 42 afterwards. The library: 8 unit tests on main, 10 afterwards. By name, over the whole acceptance crate of main `630e6e6`: 3095 tests before and 3097 afterwards, in 57 test programs both times; one name is gone and three are new (K3).

## 9. Other ways to a path of the binary

| The way | After this task |
| --- | --- |
| `pero_exe` named in a file outside the library, in each form of section 7 | **Closed**, when the file is built (G2) |
| `env!("CARGO_BIN_EXE_pero")` in a target of the acceptance crate | **Closed by Cargo**: the variable exists only for the tests of the package that owns the binary (020, D12). Design 1 ran it on `dcafbb5`: “environment variable `CARGO_BIN_EXE_pero` not defined at compile time”. For the tests of the package `pero`, case 67 of 233 fails when a file below `crates/pero` holds the text |
| `Command::get_program()` of a command that `Sandbox::command` built; `{:?}` of such a command or of the `Launcher` of `launcher()` | Not closed, in one line. `std::process::Command` shows what it was built from, and `pero_wrapper::Launcher` derives `Debug`. Closing it needs a type of the harness in the place of `Command`, a change of H5 to H7 of 020 and of the three frozen test files that take a `Command` from the sandbox (`tests/skeleton/harness.rs`, `tests/skeleton/binary.rs`, `tests/api_server/socket_file.rs`); no task is proposed (section 15) |
| A copy of `src/exe.rs` that a test target takes in, `#[path = "../../src/exe.rs"] mod exe;` | Not closed. As those two lines stand the target does not build, because the unit tests of the file import `crate::sandbox::Sandbox`; that is a side effect of D3 and no guard. With a module of that name added to the target, three lines, the copy built and `exe::pero_exe()` returned the path (run, section 13). Under the list of design 1 the copy refused a call from the file of the target |
| `std::env::current_exe()` of the test and a walk to `target/debug/pero` | Not closed. Two targets use the call today to start their own test program again (`tests/platform/support.rs`, `tests/platform_group_members/leaver.rs`), and the daemon itself needs it, so the linter cannot forbid the method for the workspace |
| A path that is written out, such as `CARGO_MANIFEST_DIR` and `../../target/debug/pero`, or a build that the test runs itself | Not closed |
| `Command::new("pero")`, the name alone | Not closed. It finds no binary of the workspace, but on a machine where `pero` is installed on the `PATH` of the session it finds that one. A rule for 232 and 301 (section 12) |
| `/usr/bin/env <path> prune` or `/bin/sh -c …` handed to `Sandbox::run` (T1 of `tasks/233-ops-wire-prune/test-change-1.md`) | Not closed. `is_cleanup` looks at the file name of the program, as WG2 of 233 says and its frozen case 71 holds. Such a command needs a path of the binary, by one of the rows above, or the name alone |
| The variable `CARGO` of the test process names the program that builds (T4 of the same file) | No way to the path, and unchanged. A test cannot set a variable of its own process: `std::env::set_var` is `unsafe` in this edition and the crate forbids `unsafe`. Whatever the build names is started by the harness with the environment of a sandbox |
| A new public function of the library that returns the path | Not there, and it cannot come by a slip: the files of the library are frozen, so it takes the specification review of a task (G5) |

Each open row takes code that is written against the rule of the library, “Start `pero` only through `Sandbox`”, and against WT1 of 233. Each is found by reading: a `Command::new` in a test file whose program is not a system tool, a `get_program`, a `get_envs`, a `current_exe`, a `#[path]` that leaves the folder of its target. After this task no test file of main builds a `Command` on a path of the binary.

## 10. The process of this task

The task has no product code, so it has no step 3. The files it changes are the acceptance test author’s to change (`CLAUDE.md`, “Tests”).

| Step | Role | What it does here, and what it is asked to check |
| --- | --- | --- |
| 1 | Designer | `spec.md`, `test-cases.md`, `frozen-change.diff`, `notes.md`, the section of `docs/open-questions.md` |
| 2 | Design reviewer | Reads `spec.md` and `test-cases.md`, and reads `frozen-change.diff` against the four files of main. This is the specification review that `CLAUDE.md` asks for a change of frozen files, and an approved design approves the change of the sections 5 and 8 and no other. It rules on three things by name: the line of `lib.rs` that leaves against the rule of 020 (D5), the two cases of 020 that move (section 8), and the comment of the frozen file of 233 (D6) |
| 2a | Acceptance test author | Applies `frozen-change.diff` and writes no other line under `tests/acceptance/` (W2); the tests of this task are in the diff. Runs case 67 alone and first (case 4), the whole acceptance crate before the change and after it and compares by the names of the tests (case 9), the library, the documentation test and the three targets (cases 5 to 8), the linter (case 11), the search (case 12) and the check (case 13). Lists the tests and the results in `notes.md`. The author reads the harness: it is the code under change, and there is no implementation to keep away from |
| — | Main session | Records the freeze (below) |
| 3 | — | None |
| 4 | Code reviewer | Reviews `git diff main...HEAD`: the lines under `tests/acceptance/` against `frozen-change.diff`, line for line, and that no other file there changed (case 10); the reading cases (19 to 25). **Seeds the faults** of the cases 17 and 18 in a scratch copy under `target/`, never in the tree of the worktree, to show that the documentation test can fail and that a test file that names the function is not built; in this task one role writes the harness lines and their tests, so nobody has seen the tests fail until then. Runs `scripts/check.sh`, after case 67. Writes `code-review-N.md` with a verdict line |
| 5 | Integration tester | Runs case 67 alone and first, the library tests, the documentation test, `skeleton`, `wrapper_run`, `ops_wire_prune` and `scripts/check.sh` on the Mac, and the same targets on Linux in a container as an ordinary user (case 14). Writes `integration-N.md` with a verdict line |
| Publish | A developer session with the one job to publish | As in `CLAUDE.md`, “Push once per task”. It changes no file. It repeats the search of W5 after the update with main and reports the check on Linux |
| 6 | Main session | Checks the freeze and merges |

**Findings after step 2a.** A finding of the code reviewer or of the integration tester that stays inside this specification goes to the acceptance test author, and the round counts toward the five iterations of code review. A finding that needs another line under `tests/acceptance/` than `frozen-change.diff` has is a change of a frozen file, and it goes through a specification review of that line: the author writes the line into `notes.md` as a diff, the design reviewer rules on it in a `test-change-N.md`, and the author applies what was approved. That does not use up the one return to design, which `CLAUDE.md` keeps for P0 and P1 findings that remain after five code reviews.

**The freeze.** When step 2a ends, and again after every later change by the author, the main session records on the board the head commit of the branch and these four files: `tests/acceptance/src/exe.rs`, `tests/acceptance/src/lib.rs`, `tests/acceptance/src/prune.rs` and `tests/acceptance/tests/skeleton/harness.rs`. The library file that takes the moved tests is the first of them (D3). Before the merge the main session runs `git diff --exit-code <commit> HEAD --` with the four files and confirms that the branch changes no other file under `tests/acceptance/` compared with main. From the merge on, this record is the freeze of the four files; the records of 020 and 233 keep their other files.

## 11. The callers, by branch, and the tasks in work

`git grep -n pero_exe <ref> -- tests/acceptance crates scripts`, run on 2027-01-01:

| Ref | Commit | Where the name stands |
| --- | --- | --- |
| main | `630e6e6` | `src/exe.rs` 11 (the function); `src/lib.rs` 40 (the export); `src/prune.rs` 35 (a comment), 90 (the import), 606; `src/sandbox.rs` 17 (the import), 195; `src/wrapper.rs` 24 (the import), 35; `tests/skeleton/harness.rs` 13 (the import), 160, 319, 320 |
| `task/035-platform-open-slash-macos-26` | `d49b35f` | As main |
| `task/159-api-stub-run-changes` | `d7d6957` | As main |
| `task/201-engine-retries-check` | `630e6e6` | As main; the branch has no commit of its own |

028, 030, 032 and 200 were merged since design 1 and are in main `630e6e6`; 200 moved the export from line 37 to line 40 of `lib.rs`. No ref names the function under `crates/` or `scripts/`. Work that is not committed in another worktree was not looked at.

159 was merged while this design was written, and `origin/main` became `3746d9f`. In the acceptance crate it differs from `630e6e6` by the target of 159 alone, so the four files of section 5 are the same there, the search gives the same lines, and the diff applies as it does to `630e6e6`. The whole-crate numbers of this specification are those of `630e6e6`; a tree with `3746d9f` has one test program more.

So on every ref the one file outside the library that names the function is `tests/skeleton/harness.rs`, which this task changes. Against main, 035 and 159 each add one target under `tests/acceptance/tests/` and change no other file of the acceptance crate, and 201 changes nothing yet. None of them touches one of the four files of section 5, so the change merges into each without a conflict.

**What a task in work does when this one is merged.** Nothing, as long as no test file of its own names `pero_exe`; today none does. It gets the change with its next update from main, at the latest in its publish session, whose local check builds every target. A test file that names the function is then not built, with the first message of section 7, before anything of that branch is pushed. Its task starts `pero` through `Sandbox` and `pero prune` through `PruneSandbox`; if its design needs something of the binary that the harness does not give, it asks for it through its own specification review, and its acceptance test author changes the harness.

## 12. Notes for other tasks

**231-ops-system-space.**

- Your design says how a step of a test finds the binary; this task gives nothing for it. 230 says in its notes for you that the command of the built-in workflow has the path of the daemon’s own executable in front and that “the `PATH` of steps need not hold `pero`”. If the daemon hands that path to the step itself, a test of yours needs nothing of the harness.
- If your design needs `pero` on the `PATH` of the steps of a daemon of a test, you add a method to `Sandbox` through your own specification review. The text of design 1 of this task is a proposal for it, approved by nobody:

  ```rust
  impl Sandbox {
      /// `command(args)` with the folder of the `pero` executable in front of the `PATH` of the
      /// steps: `PERO_DAEMON_PATH` is that folder, a colon and `STEP_PATH`.
      pub fn command_with_pero_on_path(&self, args: &[&str]) -> std::process::Command;
  }
  ```

  As proposed: the command equals `self.command(args)` but for the value of `PERO_DAEMON_PATH`, which is the parent folder of the binary, a colon and `/usr/bin:/bin`; the folder comes first, so that a step runs the binary under test and not a `pero` that is installed on the machine; the method panics with `the folder of the pero executable cannot stand in a PATH: it is empty, is not valid UTF-8 or holds a colon`; it returns a `Command` and nothing else, and `Sandbox::command` does not change, because case 37 of 020 compares its seven variables. Design 1 ran it on `dcafbb5`: under such a daemon a step `command -v pero > where.txt && pero --version > version.txt` succeeded and named the binary of that folder.
- What design review 1 (F2) says of that text: put the check of the folder into a private function that a unit test can call, because the refusal cannot be staged through the method; and know that the method is a second place where a test file reads the folder of the binary, off `get_envs()` of its command, and that the step state records the `PATH`.
- A test file of yours cannot name `pero_exe`. Do not take the path another way (section 9): never hand a path of the binary to a `Command` of your own.
- A step of a workflow of a test that names `pero` runs under a daemon of a `Sandbox`, and the step has no `HOME` and only the variables that the workflow and its space name (233, WT1, sixth way). So the workflow of a test names no `HOME`, no `PERO_CONFIG`, no `PERO_DAEMON_` variable and no path outside the sandbox.
- Your design can start now. Your acceptance tests are written after this task is merged.

**232-ops-install, 300-assembly, 301-failure-and-budget-tests.** No test file can name `pero_exe`. A test never starts `pero` by the name alone: on a machine where `pero install` has run, the name finds the installed binary with the environment of the session (section 9). 301 starts `pero prune --step` in a run of `system/prune` through a daemon of a sandbox.

**162-dashboard-wire-ui.** Not blocked and not changed: it starts the binary through the harness.

**Every task.** The module comment of `src/prune.rs` is the text of the rules WT1 to WT3 for every test; after this task its fifth way says what the library no longer gives and what no code refuses.

**The main session.** Design review 1 gives a search for the freeze check of 231, 232, 300 and 301: `git grep -n -E 'pero_exe|get_program|get_envs|current_exe' <branch> -- tests/acceptance/tests`, with every line that main does not have read by the main session or the code reviewer. After this task the first of the four words finds nothing under `tests/acceptance/tests/` on main (M4).

## 13. How it is tested

`test-cases.md` has the cases. By kind:

- **H, unit tests of the harness library:** the two moved tests, in `src/exe.rs`.
- **D, the documentation test:** the `compile_fail` block of G3.
- **C, commands:** case 67 alone and first, the library, the documentation test, the three targets that go through the files that call the function, the whole crate before and after by the names of the tests, the diff, the linter, the search, the check, and the targets on Linux.
- **S, seeded faults,** made by the code reviewer in a scratch copy: the function exported again, and a test file that names it.
- **R, reading:** the diff, the moved lines against the removed ones, what is left of case 37, the untouched body, the public items, the comment, and what the tests start.

The task adds no test target: a target cannot hold “this does not compile”, and everything else that the task asserts is asserted by the two tests that move.

**What the design ran,** in a scratch copy of main `630e6e6` with `frozen-change.diff` applied (`notes.md` has the commands and the logs). macOS 27.3, arm64, an ordinary user, toolchain 1.101.0:

- First and alone, `cargo test -p pero-acceptance --test ops_wire_prune case_67`: 1 passed.
- `cargo test -p pero-acceptance --lib`: 10 passed, the 8 of main and the two moved tests.
- `cargo test -p pero-acceptance --doc`: 1 passed; then the three changed trees of section 7.
- `cargo test -p pero-acceptance --test skeleton`: 42 passed, among them case 37 without its moved line. `--test wrapper_run`: 22 passed. `--test ops_wire_prune`: 47 passed.
- `cargo clippy -p pero-acceptance --all-targets -- -D warnings`: ended with 0, so every target builds, none names the function, and no import is left unused. `cargo fmt --all -- --check`: ended with 0.
- The names of all tests, with `cargo test -p pero-acceptance -- --list`, before the change and after it: 3095 and 3097, with exactly the four differences of K3.
- `cargo test -p pero-acceptance --no-fail-fast`, the whole acceptance crate: 3097 tests passed in 57 test programs; none failed and none was ignored. A 58th program was the emptied throwaway target of the design, with no test.
- The four lines of section 7 in a throwaway target: none compiled, with the messages of that table.
- The copy of `src/exe.rs` of section 9: not built as two lines; built with a module `sandbox` added, and its one test, which asked the copy for the path and started nothing, passed.
- `git apply` of the diff on the four files of main in a second scratch folder, and a comparison of the result with the tested copy: no difference.

Two comments of the diff were reworded after these runs, two lines in the comment of the function and one in the header of the test file; no line of code and no line of a test changed. On the final text the library (10), the documentation test (1, at line 17 as before), `skeleton` (42), the linter and the formatter ran again, and the diff was applied to the files of main once more and compared.

## 14. Files, the crate, dependencies, split

The task owns the crate `pero-acceptance`.

| Who | Changes |
| --- | --- |
| The design | `spec.md`, `test-cases.md`, `frozen-change.diff` and `notes.md` in this folder; the section `## 027-harness-exe-callers` of `docs/open-questions.md` |
| The acceptance test author | `tests/acceptance/src/exe.rs`, `src/lib.rs`, `src/prune.rs` and `tests/acceptance/tests/skeleton/harness.rs`, by the diff of section 5 and by nothing else; the list of the tests and the results in `notes.md` |
| The design reviewer, the code reviewer, the integration tester | `design-review-N.md`, `test-change-N.md` if one is needed, `code-review-N.md`, `integration-N.md` |
| The publish session | Nothing in the tree |

No new dependency. No change in another crate is needed, so no task is listed for one. The task depends on 233, which is merged. No split: 60 added and 30 removed lines in four files, of which 18 on either side are the lines of the two tests that move, fit one pull request.

## 15. Known limits, assumptions, and what is for the person

**Limits.**

- The guard closes one of the ways of section 9, the one that the harness itself offered (D8).
- A `compile_fail` test passes on any error of its one line. It would still pass if the crate had another name, or if the function were renamed and exported under the new name. The test is not bound to an error code: by the book of rustdoc only a nightly compiler checks a code that is written behind `compile_fail`, and the design did not try it. What holds it: the line is the import that a test file would write; the seeded fault of case 17 shows at the code review that it fails for the right reason; and a rename of the function is a change of a frozen file.
- The documentation test holds the export and not the keyword: with the function `pub` and not exported it passes, and rightly, because the name is then still out of reach (section 7).
- The two moved tests run with the library, `cargo test -p pero-acceptance --lib`, and no longer with `--test skeleton`. Every check runs both. Somebody who runs the target `skeleton` alone no longer runs case 39.
- No message of the compiler names the rule (section 7).
- Nothing was run on Linux or on the runner of GitHub by this design (section 16). Nothing in the change depends on the system.

**Assumptions.** They are also in `docs/open-questions.md`, section `## 027-harness-exe-callers`. The numbers A3, A4 and A6 are those of design 1; A1, A2 and A5 of design 1 are gone with its method and its list.

- **A3.** The comment of `src/prune.rs`, a frozen file of 233, is brought up to date in this task; no line of its code changes (D6).
- **A4.** The specifications of 020 and 233 are not amended (D7).
- **A6.** The acceptance test author makes the change of the harness, the code reviewer reviews it and seeds the faults, findings go back to the author, and the rounds count toward the five of code review (section 10). `CLAUDE.md` names the developer as the one who answers a code review; this task has none.
- **A7.** The two moved tests stand in `src/exe.rs` and not in `src/sandbox.rs` (D3).

**For the person.**

1. **Whether the task should exist.** In this form it costs one changed and one removed line of code, two tests of 020 that move from a test file into the library, one documentation test of three lines, a comment, and one round of design, review, authoring, code review and integration. It buys that a test file which names the one function the harness had for the path is not built, so the plainest slip in the targets that are still to be written (231, 232, 300, 301) stops before anything is started; it does not stop a test that takes the path another way (section 9).
2. **The alternative, the list of design 1.** `pero_exe()` stays public, carries `#[track_caller]` and panics at run time unless the file of its caller is on a list written in `exe.rs` (`eef1647` has that design). It would hold two things more: a copy of `src/exe.rs` that a target takes in with `#[path]` is refused even when it is made to build, and a new file of the library that wants the path needs an entry of the list, which is one more place where a review must say yes. It also tells the author the right way in its message. Its price is 55 lines of a rule that runs in front of every start of `pero`, a list to keep, 16 more frozen tests, and one new way for every target to fail at once; design review 1 ruled for the small form, and this design follows it. Your word for the list would bring design 1 back without its method for 231.
3. **The method for the `PATH` of a step.** Design review 1 ruled that it belongs to 231 (F2), and it is out of this task. Its text is kept in section 12.
4. **`Command::get_program`.** Closing it is a task of its own: a type of the harness in the place of `std::process::Command`, with changes in frozen test files of 020 and 150. Neither the design nor its review proposes it.

## 16. Not verified

- Nothing ran on Linux, in a container or on the runner of GitHub.
- `scripts/check.sh` as a whole was not run by the design. Of its steps, the linter ran for the acceptance crate and not for the workspace, the formatter for the workspace, and the tests for the acceptance crate; the checks of the dashboard did not run.
- The comparison of before and after is one of the names that the test programs list, and one whole run after the change. It is not a comparison of two whole runs; W3 is that.
- The tests ran on a copy of main `630e6e6`. On the branch of the task as it stands, made from `dcafbb5`, only `git apply --check` of the diff ran.
- The rows of section 9 were not run again but for the first and for the copy of `src/exe.rs`. `Command::get_program` and the `Debug` text of the `Launcher` were run by design review 1, and `CARGO_BIN_EXE_pero` by design 1.
