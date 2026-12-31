# 027-harness-exe-callers: `pero_exe()` gives the path of the binary to the harness only

Design pass 1, iteration 1. The task owns the acceptance harness, the crate `pero-acceptance` in `tests/acceptance/`. It changes no product code. Line numbers are those of main `dcafbb5`, the commit the branch was made from; main `723da82` has the same three harness files, byte for byte.

## 1. Scope

**The line of the board.** `pero_exe()` of the acceptance harness gets `#[track_caller]` and a fixed list of caller files in `tests/acceptance/src/exe.rs`, so that a test file outside the list cannot get the path of the binary and start it outside the harness (way (b) of finding F17, design review 2 of 233). The design repeats the search for callers on main and on every local branch, reads what 231 needs of the binary, the folder for the `PATH` of a step, and sets it inside `Sandbox`, not as a returned value. Steps 1, 2 and 2a, then a code review of the harness change and the integration run; no step 3. 231 waits for it.

**Why.** `pero prune` deletes. A `pero` process that a test starts on a `Command` of its own inherits the environment of the test, `HOME` included, and with the built-in defaults it works on `.pero/data` in the home folder of whoever runs the tests (230, D27 and OT8; 233, WT1, fifth way). Until now only a rule held that. This task makes the one function that hands out the path of the binary refuse a test file.

**In scope.**

- The guard in `tests/acceptance/src/exe.rs` (section 4.1, statements G1 to G8).
- One method of `Sandbox` that puts the folder of the binary in front of the `PATH` of the steps of a daemon (section 4.2, P1 to P4), for 231.
- One comment of `tests/acceptance/src/prune.rs`, which says today that no code refuses a path from `pero_exe()` (section 5).
- The tests of both: unit tests in the library and one new target, `tests/acceptance/tests/harness_exe_callers/` (`test-cases.md`).
- The process of this task, which has no developer step (section 10).

**Out of scope.**

- Every other way to the path of the binary. Section 9 names each and says why it stays.
- A change of `Sandbox::command`, of `HeldChild`, of `is_cleanup` or of any file under `tests/acceptance/tests/` that exists today.
- Product code: nothing under `crates/` changes.
- The documents of 020 and of 233: they are not amended (D10).
- The design of 231. This task gives it one method and the rules of section 12.

## 2. What is there today

`pero_exe()` is `pub`, exported from `lib.rs` (line 37), and returns the path to whoever calls it:

```rust
/// The path of the `pero` executable of this workspace, built on the first call.
pub fn pero_exe() -> &'static Path {
    static EXECUTABLE: OnceLock<PathBuf> = OnceLock::new();
    EXECUTABLE.get_or_init(build_pero)
}
```

The callers, on main `dcafbb5` and `723da82` and on every local task branch of 2026-12-31 (section 11): `src/sandbox.rs` line 195 (`Sandbox::command`), `src/wrapper.rs` line 35 (`launcher`), `src/prune.rs` line 606 (`PruneCall::run`), and the frozen test file `tests/skeleton/harness.rs` of 020 in its cases 37 and 39. No other source file of the repository names the function.

## 3. Decisions

- **D1. The path is held by the file of the caller, at run time.** `pero_exe()` carries `#[track_caller]` and panics unless `std::panic::Location::caller().file()` names a file of a list written in `exe.rs`. This is the mechanism that the board names and that design review 2 of 233 proposed (F17, resolution (b); 233 `spec.md`, section 11). It is exact, reads no source file at run time, and fails only the test that asks. Reference: `CLAUDE.md`, “Tests” (the harness is frozen, a change goes through specification review); 230, OT8; 233, WT1.
- **D2. The rule is exact, not “ends with”.** The proposal in 233 said “the file of its caller ends with one of a list”. A test target can bring a file into its build under any path below its own folder with `#[path]`, so a file `tests/<target>/tests/acceptance/src/sandbox.rs` ends with a listed text; the prototype did that (section 7, row 13). The rule of G2 compares the whole text.
- **D3. The folder of the crate is taken from `file!()` of `exe.rs`.** The compiler names source files relative to the root of the workspace when the workspace builds the crate, and by absolute paths when the crate is built from outside it (section 8). `file!()` in `exe.rs` and `Location::caller().file()` are spelled alike in one build, so the text in front of `src/exe.rs` is the folder of the crate in the spelling of that build, and the list holds only paths below that folder. Nothing is hard-coded about where the workspace lies, `CARGO_MANIFEST_DIR` is not used, and a spelling that the rule does not know refuses every call (G7).
- **D4. The list** is the four files that call the function today: `src/prune.rs`, `src/sandbox.rs`, `src/wrapper.rs`, `tests/skeleton/harness.rs`. `src/exe.rs` is not on it, because a call through a function pointer is reported as a call from that file (section 7, row 7). `src/lib.rs` only exports the name and is not on it.
- **D5. One test file stays on the list** (assumption A5): `tests/skeleton/harness.rs` is the frozen test of the harness itself, H3 and H5 of 020. Taking it off would mean rewriting its cases 37 and 39, a change of a frozen test of 020 that this task does not need.
- **D6. The refusal is a panic with a fixed beginning** that names the file and the line of the call and the right way (G4). A failure of a harness function is a panic that names what failed (`lib.rs`, line 20); the acceptance crate is test code, where a panic is allowed (`tests/acceptance/Cargo.toml`, `[lints.rust]`).
- **D7. Not `pub(crate)`.** Making the function private to the library would stop a test file at compile time and need no list. It was weighed and not taken: it changes the frozen test file `tests/skeleton/harness.rs` and the interface of 020 (section 5.8 there lists `pub fn pero_exe()`), its message, “function `pero_exe` is private”, does not name the rule, and the board names the other mechanism. It leaves the same ways open (section 9). It is put to the person in section 15.
- **D8. What 231 needs is set inside `Sandbox`** (assumption A1): `Sandbox::command_with_pero_on_path` returns the command of the sandbox with the folder of the binary in front of the `PATH` of the steps. No function returns the folder or the path. `Sandbox::command` does not change, because case 37 of 020 compares its seven variables. The method lives in `src/sandbox.rs`, which is on the list already, so the list does not grow. Reference: design review 3 of 233, F33: “A function that returns the folder as a value hands the path of the binary to a test file again, by another door”; concept, “Environments”: a step gets `PATH` from the configuration.
- **D9. The folder comes first in that `PATH`,** so that a step runs the binary under test and not a `pero` that is installed in `/usr/bin` of the machine.
- **D10. No earlier specification is amended** (assumption A4). This specification says what changes in them: H3 of 020 gains the condition of G2; section 5.8 of 020 gains the method of P1; the fifth way of WT1 of 233 is narrowed by the comment of section 5. 233 changed `child.rs` of 020 in the same way, without an amendment of 020.
- **D11. The guard is for the slip, not for intent.** After this task a test still has several ways to a path of the binary (section 9). None of them is the function that the harness offers for the purpose, each takes code written against a stated rule, and each is found by reading. The specification claims no more.
- **D12. The process** is the one of the board (section 10). Reference: `CLAUDE.md`, “Tests”: “A change that went through specification review is made by the acceptance test author”; design review 3 of 233, F33; 026 and 034 as precedents.
- **D13. No new dependency, no change of a manifest, no change of `lib.rs`.** The lightness budget is not touched: nothing of the product changes.

## 4. The interface

### 4.1 `tests/acceptance/src/exe.rs`

```rust
/// The files that may call `pero_exe`, each by its path below the folder of this crate.
const CALLERS: [&str; 4] = [
    "src/prune.rs",
    "src/sandbox.rs",
    "src/wrapper.rs",
    "tests/skeleton/harness.rs",
];

/// This file, by its path below the folder of this crate.
const THIS_FILE: &str = "src/exe.rs";

/// How the panic of a refused call begins.
const REFUSAL: &str = "pero_exe() gives the path of the pero executable to the harness only: ";

/// The path of the `pero` executable of this workspace, built on the first call.
#[track_caller]
pub fn pero_exe() -> &'static std::path::Path;

/// Whether a call from the file `file` is a call from one of `CALLERS`, when the compiler
/// names this file `own`.
fn is_caller(own: &str, file: &str) -> bool;
```

The three constants and `is_caller` are private to the module; the unit tests of the module use them. `pero_exe` stays exported as `pero_acceptance::pero_exe`.

**The message of a refused call**, character for character, with `<file>` the text of `Location::caller().file()` and `<line>` the number of `Location::caller().line()` in decimal:

```text
pero_exe() gives the path of the pero executable to the harness only: <file>:<line> is not one of its callers; a test starts pero through Sandbox, and pero prune through PruneSandbox
```

The value of the panic is a `String`. A test outside the library writes the two fixed parts out; they are part of this interface:

- the beginning: `pero_exe() gives the path of the pero executable to the harness only: ` (it ends with a colon and one space);
- the end: ` is not one of its callers; a test starts pero through Sandbox, and pero prune through PruneSandbox` (it begins with one space).

### 4.2 `tests/acceptance/src/sandbox.rs`

```rust
impl Sandbox {
    /// `command(args)` with the folder of the `pero` executable in front of the `PATH` of the
    /// steps: `PERO_DAEMON_PATH` is that folder, a colon and `STEP_PATH`.
    pub fn command_with_pero_on_path(&self, args: &[&str]) -> std::process::Command;
}
```

Its panic, when the folder cannot stand in a `PATH`:

```text
the folder of the pero executable cannot stand in a PATH: it is empty, is not valid UTF-8 or holds a colon
```

Nothing else of the public interface of the library changes. There are no exit codes, file formats or error types in this task: the harness reports by panics.

## 5. The change of the frozen files

The acceptance test author makes the change, after the review of this specification. Three files of the library change; two were frozen by 020 and one by 233.

**What binds.** The whole change of harness code is one unified diff against main `dcafbb5`, `frozen-change.diff` in this folder. `git apply --check tasks/027-harness-exe-callers/frozen-change.diff` passes from the root of the worktree, and it is the text with which the runs of section 13 were made. It adds 80 lines and removes 6: `exe.rs` 55 and 1, `prune.rs` 7 and 5, `sandbox.rs` 18 and 0. The author applies it, or writes the same; an author who departs from it in an added line says so in `notes.md`. The unit tests, which the author adds below the last line of `exe.rs` and of `sandbox.rs`, and the new target are bound by `test-cases.md` and are not in the diff.

| Change | File, lines at `dcafbb5` | What | Why |
| --- | --- | --- | --- |
| exe-1 | `src/exe.rs`, 1 | The first line of the module comment gets a second line: “and giving its path to the harness only (027-harness-exe-callers, G1 to G8)” | The header of the module |
| exe-2 | `src/exe.rs`, new after 3 | `use std::panic::Location;` | G2 |
| exe-3 | `src/exe.rs`, new after 9 | The constants `CALLERS`, `THIS_FILE` and `REFUSAL` with their comments, 20 lines | G3, G4 |
| exe-4 | `src/exe.rs`, new after 10 | Four lines more in the comment of `pero_exe`, and the attribute `#[track_caller]` | G1 |
| exe-5 | `src/exe.rs`, new after 11 | The check: nine lines and an empty line, in front of the two lines of the function that are there today | G2, G4, G5 |
| exe-6 | `src/exe.rs`, new after 15 | The function `is_caller` with its comment, 17 lines | G2, G7 |
| prune-1 | `src/prune.rs`, 34 to 38 | The fifth way of WT1 in the module comment, five lines, becomes seven: `pero_exe()` gives the path only to the files of its list; a path that a test takes from `Command::get_program`, from `std::env::current_exe()` or writes out is still refused by no code | The comment says today that no code refuses a path from `pero_exe()` (A3) |
| sandbox-1 | `src/sandbox.rs`, new after 208 | The method `command_with_pero_on_path`, 17 lines and an empty line, between `command` and `run` | P1, P2 |

**Why the specification review can approve each.**

- `src/exe.rs` (020, unchanged since). Lines 12 to 78, which are the stored path, the build and the reading of its messages, are untouched. The signature and the export are as before. Every caller that exists is on the list, so no test of main changes its result: the whole acceptance crate passed with the change in the scratch copy of the design, 53 test programs (section 13). What changes for later tasks is that a call from a new file panics; that is the purpose.
- `src/sandbox.rs` (020, unchanged since). Only an added method. `Sandbox::command` and every other function are untouched, and the frozen cases 14, 15 and 37 of 020 still compare the `PATH` and the seven variables of the plain command.
- `src/prune.rs` (233). Comment lines only, in the module comment; no line of code, and no test of 233 reads the comment. Lines 90 and 606, where the file imports and calls `pero_exe()`, are untouched.

`src/lib.rs`, `src/child.rs`, `src/wrapper.rs`, `tests/skeleton/harness.rs` and `tests/acceptance/Cargo.toml` do not change.

## 6. Statements

### The guard

- **G1.** `pero_exe` keeps its name, its place and its signature, `pub fn pero_exe() -> &'static std::path::Path`, exported from `lib.rs` as before, and carries `#[track_caller]`.
- **G2. The rule.** Let `own` be the text that `file!()` gives in `src/exe.rs`, and `file` the text of `std::panic::Location::caller().file()` of a call. The call is **allowed** when `own` ends with `src/exe.rs` and `file` is equal, byte for byte, to the rest of `own` in front of that ending followed by one entry of the list of G3. Every other call is **refused**. Nothing is normalized: a path with `.` or `..`, with two slashes, with a backslash or with a slash at its end, a relative spelling in a build that names files by absolute paths and the reverse, and a file with the name of a listed file in any other folder are not allowed. The rule reads no file and no environment variable.
- **G3. The list** has exactly these four entries, in this order, which is the order of their bytes: `src/prune.rs`, `src/sandbox.rs`, `src/wrapper.rs`, `tests/skeleton/harness.rs`. `src/exe.rs` and `src/lib.rs` are not on it. Every entry names a file below the folder of the crate that holds the text `pero_exe()`.
- **G4. A refused call panics** with a `String` that is exactly the message of section 4.1.
- **G5. The check comes first, on every call.** A refused call builds nothing, starts no process, and neither reads nor sets the stored path. A call that is refused is refused again after the binary was built by an allowed call, and a refusal changes nothing for the calls after it.
- **G6. An allowed call does what H3 of 020 says,** unchanged: the first one builds the binary once for the process, and every one returns the same path.
- **G7. The rule fails closed.** When `own` does not end with `src/exe.rs`, every call is refused, those of the listed files too, and every test that starts `pero` fails with the message.
- **G8. The files of the list keep the path to themselves.** No function of a listed file carries `#[track_caller]`: such a function would hand the place of its file on the list to its own caller (section 7, row 11), and no listed file holds the text `track_caller`. Inside a listed file the function is called directly, as `pero_exe()`, and never handed on as a value (row 8). No listed file has a public function, a macro or a public value that gives the path or the folder of the binary to its caller as a path or a text: `sandbox.rs` gives `Command`s, `wrapper.rs` a `Launcher`, `prune.rs` starts the process itself, and `tests/skeleton/harness.rs` is a test file with no public item. A file comes onto the list only through the specification review of a task.

### The `PATH` of the steps

- **P1.** `command_with_pero_on_path(args)` returns a command that is not started and equals `self.command(args)` in its program, its arguments, its working directory, which is not set, and its environment, which is cleared and holds the same seven names, with one difference: the value of `PERO_DAEMON_PATH` is `<folder>:/usr/bin:/bin`, where `<folder>` is the parent folder of the path that `pero_exe()` gives and `/usr/bin:/bin` is `STEP_PATH`.
- **P2.** It panics with the message of section 4.2 when the path has no parent folder, or when that folder is empty, is not valid UTF-8 or holds a colon. It starts nothing, with or without the panic.
- **P3. End to end.** A daemon started with `spawn_daemon_with(command_with_pero_on_path(&["daemon"]))` gives its steps the `PATH` of P1: the step state holds it in `invocation.env`, and a step whose command names `pero` by the name alone runs the executable of that folder.
- **P4.** The method returns a `Command` and nothing else. No public function of the library returns the folder of the binary as a path or a text, and none but `pero_exe()` returns its path so.

### What does not change

- **K1.** `Sandbox::command` sets the seven variables it sets today, with `PERO_DAEMON_PATH` equal to `STEP_PATH`; `STEP_PATH` is `/usr/bin:/bin`. No other function of the library changes.
- **K2.** Of `src/prune.rs` only the lines 34 to 38 change, and they are comment lines.
- **K3.** Every test of the acceptance crate that passes on main passes with the change, by its name, and none is removed. The new tests are those of `test-cases.md`.
- **K4.** `scripts/check.sh` passes.

### The work

- **W1.** The task changes these files and no other: the three files of section 5; the new files `tests/acceptance/tests/harness_exe_callers/main.rs` and `support.rs`; this task folder; and the section `## 027-harness-exe-callers` of `docs/open-questions.md`, which the design wrote. Nothing under `crates/`, `scripts/` or `.github/` changes, and neither do `Cargo.toml`, `Cargo.lock`, the manifests of the crates, `clippy.toml` or `CLAUDE.md`.
- **W2.** The lines of harness code are those of `frozen-change.diff`: on the finished branch `git apply --check --reverse tasks/027-harness-exe-callers/frozen-change.diff` passes from the root of the worktree, or `notes.md` names every added line that differs and why.
- **W3.** The acceptance test author runs the whole acceptance crate before the change and after it and compares the results by the names of the tests (K3).
- **W4.** On a tree on which the whole check has not run yet, the first command is `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone; `scripts/check.sh` comes after it (233, “What anybody may run”).
- **W5.** The search of section 11 is repeated by the acceptance test author on the day of the change, and by the publish session on the branch after it was updated with main. A caller that is not on the list is reported to the main session and not put on the list.
- **W6.** Nobody starts the `pero` binary by hand in this task, with any arguments. The binary runs only inside tests of the harness.

## 7. What `Location::caller()` names

Every row was run, on macOS 27.3 (arm64) with the pinned toolchain 1.101.0. “Small” is a throwaway workspace of two crates with the guard of section 4.1 and a list of two files; “copy” is a scratch copy of this workspace with `frozen-change.diff` applied. `notes.md` has the commands and the logs.

| # | The call | The file that is named | Outcome | Run in |
| --- | --- | --- | --- | --- |
| 1 | Written in a test file | That file | Refused | Small, copy |
| 2 | In a closure of a test file, also the closure handed to `catch_unwind` | That file | Refused | Small, copy |
| 3 | Through a plain function of a support file of the target | The support file | Refused | Small, copy |
| 4 | Through a function with `#[track_caller]` of a support file | The file that calls that function | Refused | Small, copy |
| 5 | Through a `macro_rules!` macro, defined in the test file, in a support file or in a listed file of the library | The file that uses the macro | Refused | Small, copy |
| 6 | Through the export of `lib.rs`, a renamed import or the full path | The file of the call | Refused | Small, copy |
| 7 | Through a function pointer, `let f: fn() -> _ = pero_exe; f()` | `src/exe.rs` of the crate, at the line of the function | Refused, because `src/exe.rs` is not on the list | Small, copy |
| 8 | The function handed as a value: `catch_unwind(pero_exe)`, `thread::spawn(pero_exe)`, a `Box<dyn Fn>` | A file of the standard library, `…/library/core/src/ops/function.rs`, by an absolute path of the toolchain of the machine | Refused | Small, copy |
| 9 | From a test target or a unit test of another crate of the workspace | That file, below the folder of its crate | Refused | Small |
| 10 | From a plain function of a listed file, which is what a test reaches through `Sandbox::command` | The listed file | Allowed | Small, copy |
| 11 | From a function with `#[track_caller]` of a listed file | The caller of that function | Refused; hence G8 | Small |
| 12 | From a listed test file, and from the unit tests inside a listed file | That file | Allowed | Small, copy |
| 13 | From a copy of a listed file that a target takes in with `#[path]`: below a mirror folder, below the whole spelled path repeated under the target, and by a path with `..` | The path as it is written, not normalized: `<target>/mirror/src/<file>`, `<target>/<folder of the crate>/src/<file>`, `<target>/../../src/<file>` | Refused. The second ends with a listed text and would pass a rule “ends with” | Small |
| 14 | From a file taken in with `include!`, by a relative or an absolute path | The included file, by its own path | Refused | Small |
| 15 | From a documentation test in a listed file | A temporary file of rustdoc | Refused | Small |
| 16 | From the unit tests inside `src/exe.rs` | `src/exe.rs` | Refused | Small, copy |
| 17 | A listed test file that a second target takes in with `#[path]` by a path without `..` | The listed file, in its listed spelling | Allowed: it is that file, and it hands out what its text hands out (G8) | Small |

The rows 7 and 8 are what the compiler of today does with a function that carries the attribute and is not called by its name; the tests hold only that such a call is refused, not which file it names.

## 8. How a file is spelled

| Where | The spelling | How it is known |
| --- | --- | --- |
| macOS, the workspace builds the crate | Relative to the root of the workspace, with `/`: `tests/acceptance/src/exe.rs`, `tests/acceptance/tests/harness_exe_callers/main.rs` | Run in the copy |
| The same, with Cargo started in a folder below the root or with `--manifest-path` from elsewhere | The same | Run in the small workspace |
| The crate as a path dependency of a package outside the workspace | Absolute, for `file!()` and for the caller alike; the rule holds | Run in the small workspace |
| Linux, in a container | Relative to the root of the workspace: `panicked at tests/acceptance/tests/api_server/protocol.rs:351:5` | Read in `tasks/230-ops-prune/integration-1.md`; not run by this design |
| The runner of GitHub | Not seen in any log of the repository | Not read and not run. The rule does not depend on it (D3); a spelling it does not know refuses every call (G7), which is a red check and never an open door |

Pero is built on Linux and macOS only, so the separator is `/`; a spelling with a backslash is no caller (G2).

## 9. Other ways to a path of the binary

| The way | After this task |
| --- | --- |
| `pero_exe()` in a file that is not on the list, in every form of section 7 | **Closed**, at run time (G2) |
| `env!("CARGO_BIN_EXE_pero")` in a target of the acceptance crate | **Closed by Cargo**: the variable exists only for the tests of the package that owns the binary (020, D12). The line did not compile in the copy: “environment variable `CARGO_BIN_EXE_pero` not defined at compile time”. For the tests of the package `pero`, case 67 of 233 fails when a file below `crates/pero` holds the text |
| `Command::get_program()` of a command that `Sandbox::command` or `command_with_pero_on_path` built; `get_envs()` of the second; `{:?}` of such a command or of the `Launcher` of `launcher()` | Not closed. `std::process::Command` shows what it was built from, and `pero_wrapper::Launcher` derives `Debug`. Closing it needs a type of the harness in the place of `Command`, a change of H5 to H7 of 020 and of the three frozen test files that take a `Command` from the sandbox today (`tests/skeleton/harness.rs`, `tests/skeleton/binary.rs`, `tests/api_server/socket_file.rs`); no task is proposed (section 15) |
| The step state of a run of a daemon that has `pero` on its `PATH`, or a file that such a step writes | Not closed, and it cannot be: a step sees its `PATH` and the state records it (P3) |
| `std::env::current_exe()` of the test and a walk to `target/debug/pero` | Not closed. Two targets use the call today to start their own test program again (`tests/platform/support.rs`, `tests/platform_group_members/leaver.rs`), and the daemon itself needs it, so the linter cannot forbid the method for the workspace |
| A path that is written out, such as `CARGO_MANIFEST_DIR` and `../../target/debug/pero`, or a build that the test runs itself | Not closed |
| `Command::new("pero")`, the name alone | Not closed. It finds no binary of the workspace, but on a machine where `pero` is installed on the `PATH` of the session it finds that one. A rule for 232 and 301 (section 12) |
| `/usr/bin/env <path> prune` or `/bin/sh -c …` handed to `Sandbox::run` (T1 of `tasks/233-ops-wire-prune/test-change-1.md`) | Not closed. `is_cleanup` looks at the file name of the program, as WG2 of 233 says and its frozen case 71 holds. Such a command needs a path of the binary, by one of the rows above, or the name alone |
| The variable `CARGO` of the test process names the program that builds (T4 of the same file) | No way to the path, and unchanged. A test cannot set a variable of its own process: `std::env::set_var` is `unsafe` in this edition and the crate forbids `unsafe`. Whatever the build names is started by the harness with the environment of a sandbox |

Each open row takes code that is written against the rule of the library, “Start `pero` only through `Sandbox`”, and of WT1 of 233. Each is found by reading: a `Command::new` in a test file whose program is not a system tool, a `get_program`, a `current_exe`.

## 10. The process of this task

The task has no product code, so it has no step 3. The files it changes are the acceptance test author’s to change (`CLAUDE.md`, “Tests”).

| Step | Role | What it does here |
| --- | --- | --- |
| 1 | Designer | `spec.md`, `test-cases.md`, `frozen-change.diff`, `notes.md`, the section of `docs/open-questions.md` |
| 2 | Design reviewer | Reads `spec.md` and `test-cases.md`, and reads `frozen-change.diff` against the harness files, as the reviewer of 233 read the harness in `test-change-1.md`. This is the specification review that `CLAUDE.md` asks for a change of frozen files: an approved design approves the change of section 5 and no other |
| 2a | Acceptance test author | Applies `frozen-change.diff`; writes the unit tests in `exe.rs` and `sandbox.rs` and the new target from `test-cases.md`; makes the runs of W3 and W4 and the search of W5; lists the tests and the results in `notes.md`. The author reads the harness: it is the code under change, and there is no implementation to keep away from |
| — | Main session | Records the freeze (below) |
| 3 | — | None |
| 4 | Code reviewer | Reviews the local diff between main and the branch against this specification: the harness lines against `frozen-change.diff` (W2), the tests against `test-cases.md`, and the reading cases. Writes `code-review-N.md` with a verdict line |
| 5 | Integration tester | Runs the cases of kind C: case 67 alone and first, the check, the targets on Linux in a container. Writes `integration-N.md` with a verdict line |
| Publish | A developer session with the one job to publish | As in `CLAUDE.md`, “Push once per task”. It changes no file. It repeats the search of W5 after the update with main |
| 6 | Main session | Checks the freeze and merges |

**Findings after step 2a.** A finding of the code reviewer or of the integration tester that needs a change under `tests/acceptance/` and stays inside this specification goes to the acceptance test author, and the round counts toward the five iterations of code review. A finding that needs another harness line than `frozen-change.diff` has, another list or another statement is a change of the specification: the task goes back to design, which is its one return.

**The freeze.** When step 2a ends, and again after every later change by the author, the main session records on the board the head commit of the branch and these five files: `tests/acceptance/src/exe.rs`, `tests/acceptance/src/sandbox.rs`, `tests/acceptance/src/prune.rs`, `tests/acceptance/tests/harness_exe_callers/main.rs` and `tests/acceptance/tests/harness_exe_callers/support.rs`. Before the merge it runs `git diff --exit-code <commit> HEAD --` with the five files and confirms that the branch changes no other file under `tests/acceptance/` compared with main. From the merge on, this record is the freeze of the three library files; the records of 020 and 233 keep their other files.

## 11. The callers, by branch, and the tasks in work

`git grep -n pero_exe <ref> -- tests/acceptance crates scripts`, run on 2026-12-31:

| Ref | Commit | Where the name stands |
| --- | --- | --- |
| main | `dcafbb5` | `src/exe.rs` 11 (the function); `src/lib.rs` 37 (the export); `src/prune.rs` 35 (a comment), 90 (the import), 606; `src/sandbox.rs` 17 (the import), 195; `src/wrapper.rs` 24 (the import), 35; `tests/skeleton/harness.rs` 13 (the import), 160, 318, 319 |
| main | `723da82` | The same; in `tests/skeleton/harness.rs` the lines are 13, 160, 319, 320, because 032 added one line to that file |
| `task/028-platform-link-walk` | `5dbc296` | As main `723da82` |
| `task/030-contracts-reload-open-points` | `6eb0bd2` | As main `dcafbb5` |
| `task/200-engine-core` | `d7dca52` | As main `723da82` |
| `task/159-api-stub-run-changes` | `dcafbb5` | As main `dcafbb5`; the branch has no commit of its own |

`task/032-contracts-run-source-root` was merged during the design and is main `723da82`. No ref names the function under `crates/` or `scripts/`. Work that is not committed in another worktree was not looked at.

So the callers are four files on every ref, and they are the list. No branch changes `src/exe.rs`, `src/sandbox.rs` or `src/prune.rs`, so the change of section 5 merges into each without a conflict; a line that moves inside `tests/skeleton/harness.rs` changes nothing, because the list holds files and no lines.

**What a task in work does when this one is merged.** Nothing, as long as none of its test files calls `pero_exe()`; today none does. It gets the change with its next update from main, at the latest in its publish session, whose local check runs every target. A test file that calls the function then fails with the message of G4. Its task starts `pero` through `Sandbox` and `pero prune` through `PruneSandbox`; if it needs the path itself, it asks for an entry of the list through its own specification review, and the acceptance test author of that task changes `exe.rs`.

## 12. Notes for other tasks

**231-ops-system-space.**

- A test of yours does not get the path of the binary. A daemon whose steps must find `pero` is started with `sb.spawn_daemon_with(sb.command_with_pero_on_path(&["daemon"]))`, and the workflow names `pero` by the name alone. 230 says in its notes for you that the command of the built-in workflow has the path of the daemon’s own executable in front and that the `PATH` of steps need not hold `pero`; if you build it that way, you need the method only for a workflow of a test, such as the one that sets `PERO_TEST_CLOCK` in its command (230, section 12, last note for you).
- A step of a workflow of a test that names `pero` runs inside a `Sandbox`: its daemon is a daemon of the sandbox, and the step has no `HOME` and only the variables that the workflow and its space name (233, WT1, sixth way). So the workflow of a test names no `HOME`, no `PERO_CONFIG`, no `PERO_DAEMON_` variable and no path outside the sandbox, in its command, in its `env` or in the variables of its space. A bare `pero prune` in such a step ends with `NoHome`, and `pero prune --step` cleans the root that `PERO_VAR_PRUNE_DATA_ROOT` names.
- The folder of the binary can be read off the command, off the step state and off what a step writes. Compare it if a case needs to; never hand it to a `Command` of your own.
- If your design needs something else of the binary, it asks for it through your specification review (W5, section 11).

**232-ops-install, 300-assembly, 301-failure-and-budget-tests.** Bound by the guard like every task: no test file calls `pero_exe()`. A test never starts `pero` by the name alone: on a machine where `pero install` has run, the name finds the installed binary with the environment of the session (section 9). 301 starts `pero prune --step` in a run of `system/prune` through a daemon of a sandbox, as the notes for 231 say.

**162-dashboard-wire-ui.** Not blocked and not changed: it starts the binary through the harness.

**Every task.** The module comment of `src/prune.rs` is the text of the rules WT1 to WT3 for every test; after this task its fifth way says what `pero_exe()` refuses and what no code refuses.

## 13. How it is tested

`test-cases.md` has the cases. By kind:

- **H, unit tests of the harness library,** written by the acceptance test author in `src/exe.rs` and `src/sandbox.rs`: the rule over a table, the spelling of this build, the list, the refusal of a call from `exe.rs`, and the command of P1.
- **A, acceptance tests,** the new target `harness_exe_callers`: a call from a test file is refused in every form a slip takes, with the exact message; the harness still serves the same file; a step finds `pero` by its name. The cases of the refusal start no process.
- **C, commands:** case 67 alone and first, the library tests, the targets that go through each listed file, the whole crate before and after, the check, the search, and the targets on Linux.
- **R, reading:** the order of the check, the files of the list, the comment, and that no test of this task uses a path of the binary.

**What the design ran,** in a scratch copy of the tree at `dcafbb5` with `frozen-change.diff` applied and throwaway tests added (`notes.md` has the commands and the logs). macOS 27.3, arm64, an ordinary user, toolchain 1.101.0:

- First and alone, `cargo test -p pero-acceptance --test ops_wire_prune case_67`: 1 passed.
- `cargo test -p pero-acceptance --lib`: 15 passed, the 8 of main and 7 throwaway tests of the guard and of the method.
- A throwaway target with 12 cases: all passed. A direct call named `tests/acceptance/tests/harness_exe_callers/main.rs` and its line; the plain wrapper named `…/support.rs`; the function pointer named `tests/acceptance/src/exe.rs:38`; the function as a value named `…/library/core/src/ops/function.rs:250`. With `command_with_pero_on_path`, a step `command -v pero > where.txt && pero --version > version.txt` succeeded, `where.txt` held the first entry of the recorded `PATH` followed by `/pero`, and `version.txt` held what `sb.pero(&["--version"])` printed. Under the plain daemon the same step ended with the exit code 1 and an empty `where.txt`.
- `cargo test -p pero-acceptance --no-fail-fast`: 53 test programs, all passed, among them `skeleton` with 43 tests, whose cases 37 and 39 call the function from the listed test file.
- `cargo clippy -p pero-acceptance --all-targets -- -D warnings`: ended with 0; the closure `|| pero_exe()` is not reported as a needless closure. `cargo fmt --all -- --check` reported only lines of the throwaway tests.
- The order of G5: the unit tests of the refusal, started with the variable `CARGO` naming a program that does not exist, passed; the unit test of an allowed call failed in the same run with “cannot run /nonexistent/cargo to build the pero executable”. So a refused call does not reach the build.
- `env!("CARGO_BIN_EXE_pero")` in a target of the acceptance crate did not compile.

## 14. Files, the crate, dependencies, split

The task owns the crate `pero-acceptance`.

| Who | Changes |
| --- | --- |
| The design | `spec.md`, `test-cases.md`, `frozen-change.diff` and `notes.md` in this folder; the section `## 027-harness-exe-callers` of `docs/open-questions.md` |
| The acceptance test author | `tests/acceptance/src/exe.rs`, `src/sandbox.rs` and `src/prune.rs`, by section 5, and the unit tests below the last line of the first two; the new files `tests/acceptance/tests/harness_exe_callers/main.rs` and `support.rs`; the list of the tests in `notes.md` |
| The code reviewer, the integration tester | `code-review-N.md`, `integration-N.md` |
| The publish session | Nothing in the tree |

No new dependency. No change in another crate is needed, so no task is listed for one. The task depends on 233, which is merged. No split: 80 lines of harness code in three files, eight unit tests and one target of ten cases fit one pull request.

## 15. Known limits, assumptions, and what is for the person

**Limits.**

- The guard closes one of the ways of section 9, the one that the harness itself offers (D11).
- It is a check at run time: a test file that calls the function compiles, and fails when it runs. Every check runs every target, so it fails in the first check.
- The rows 7 and 8 of section 7 rest on what the compiler of the pinned toolchain does. The tests hold that such a call is refused and not which file is named, so a toolchain that names the calling file for a function pointer breaks no test and opens nothing.
- A listed file that hands its place on, by `#[track_caller]` or by a public function that returns the path, opens the guard. G8 forbids it, a unit test searches the four files for the word `track_caller`, and the rest is found by reading.
- The method of P1 makes the folder of the binary visible to every step of such a daemon and in the state it writes.
- Nothing was run on Linux or on the runner of GitHub by this design (section 8).

**Assumptions.** They are also in `docs/open-questions.md`, section `## 027-harness-exe-callers`.

- **A1.** 231 needs `pero` on the `PATH` of a step of a daemon of a test, and the harness gives it by one method of `Sandbox` in this task (D8). The design of 231 is not written; an unused method costs 18 lines.
- **A2.** The rule compares the whole text of the caller’s file, against the folder that `file!()` of `exe.rs` gives, and not its ending as the proposal of 233 said (D2, D3).
- **A3.** The comment of `src/prune.rs`, a frozen file of 233, is brought up to date in this task; no line of its code changes.
- **A4.** The specifications of 020 and 233 are not amended (D10).
- **A5.** One test file is on the list, `tests/skeleton/harness.rs` (D5).
- **A6.** The acceptance test author makes the change of the harness and writes its tests, the code reviewer reviews both, findings go back to the author, and the rounds count toward the five of code review (section 10). `CLAUDE.md` names the developer as the one who answers a code review; this task has none.

**For the person.**

1. **Whether the task should exist.** It costs about 80 lines in three frozen harness files, eight unit tests and one small target, one round of design, review, authoring, code review and integration, and from then on a task whose test needs the path must ask for a list entry through its review. It buys that the one function the harness offers for the path refuses a test file with a message that names the right way, so the plainest slip in the target of 231, where the path of the binary and the word `prune` meet, fails its own test and starts nothing; it does not stop a test that takes the path another way (section 9).
2. **`pub(crate)` in its place** (D7). It refuses at compile time and needs no list and no unit tests of a rule, at the price of rewriting the cases 37 and 39 of the frozen test file of 020 as unit tests of the library and of changing the interface that 020 states.
3. **The method for 231 now, or later.** The proposal in 233 left “the folder of the binary for the `PATH` of a step” to the specification review of the task that needs it; the board asks this design to set it inside `Sandbox`. If it should wait for 231, the change `sandbox-1`, the statements P1 to P4 and the cases 8, 18 and 33 are struck and nothing else changes.
4. **`Command::get_program`.** Closing it is a task of its own: a type of the harness in the place of `std::process::Command`, with changes in frozen test files of 020 and 150. The design does not propose it.

## 16. Not verified

- Nothing ran on Linux, in a container or on the runner of GitHub. The spelling on Linux is read from an integration log of 230.
- The design ran its own throwaway tests, not those of the acceptance test author.
- The panic of P2 was not run: no build of this workspace puts the binary into a folder with a colon.
- The claim that no test of main changes its result rests on one run of the whole acceptance crate after the change, in which everything passed, and not on a comparison of two runs; W3 is that comparison.
