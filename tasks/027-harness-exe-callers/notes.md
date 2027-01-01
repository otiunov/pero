# 027-harness-exe-callers: notes

## Design pass 1, iteration 1 (2026-12-31)

Written: `spec.md`, `test-cases.md`, `frozen-change.diff`, this file, and the section `## 027-harness-exe-callers` of `docs/open-questions.md`. No file under `crates/`, `tests/` or `scripts/` was changed. The branch was made from main `dcafbb5`; during the design 032 was merged and main became `723da82`, which has the same three harness files.

### What was read

- `CLAUDE.md`, `.claude/agents/designer.md`, `docs/open-questions.md`, and of `docs/concept.md` the sections “Cleanup and retention” and “Environments”.
- `tasks/233-ops-wire-prune/` whole: the specification, the three design reviews (F17 in review 2, F33 in review 3), `test-change-1.md` (T1, T4) and the notes.
- `tasks/230-ops-prune/spec.md`, section 12 with its notes for 231, 232, 300 and 301; `tasks/020-skeleton/spec.md`, section 5.8, H3, H5 and D12; `tasks/034-platform-open-macos-26/` for the form of a change of frozen files.
- The harness: `tests/acceptance/src/exe.rs`, `lib.rs`, `sandbox.rs`, `wrapper.rs`, `child.rs`, the head of `prune.rs`; `tests/acceptance/tests/skeleton/harness.rs`, `run.rs` and `support.rs`; `tests/acceptance/Cargo.toml`, the root `Cargo.toml`, `scripts/check.sh`.
- The board, from the branch `board`, read only: the rows of 027, 231, 232, 300, 301 and 162.
- Only read, not run: the spelling of a file name on Linux, from `tasks/230-ops-prune/integration-1.md` (`panicked at tests/acceptance/tests/api_server/protocol.rs:351:5`). No log of the repository quotes a file name from the runner of GitHub.

### The searches

`git grep -n pero_exe <ref> -- tests/acceptance crates scripts`, for main `dcafbb5` and `723da82` and for the branches `task/028-platform-link-walk` (`5dbc296`), `task/030-contracts-reload-open-points` (`6eb0bd2`), `task/200-engine-core` (`d7dca52`) and `task/159-api-stub-run-changes` (`dcafbb5`). The result is the table of section 11 of the specification: the same six files on every ref, four of them callers. `task/032-contracts-run-source-root` was searched at `1ea50ee` before it was merged, with the same result. Uncommitted work of other worktrees was not looked at.

On main, for the other ways of section 9: `std::env::current_exe` stands in `tests/platform/support.rs` and `tests/platform_group_members/leaver.rs`, where a test starts its own test program again; `get_program` in `tests/skeleton/harness.rs`, `tests/platform_group_members/support.rs`, `src/child.rs` and `src/prune.rs`; `CARGO_BIN_EXE` in no code of the acceptance crate; a `Command` from `Sandbox::command` or `spawn_daemon_with` in three test files, `tests/skeleton/harness.rs`, `tests/skeleton/binary.rs` and `tests/api_server/socket_file.rs`. `track_caller` stands in many support files of targets and in no file of `tests/acceptance/src/` and of `tests/acceptance/tests/skeleton/`.

### What was run

Everything ran on macOS 27.3 (arm64) as an ordinary user, with the pinned toolchain 1.101.0, below `target/design1-027/` of the worktree, which git ignores. The logs are in `target/design1-027/logs/`. The `pero` binary was never started by hand; it ran only inside tests of the harness, in the scratch copy. Nothing ran on Linux, in a container or on GitHub.

**The small workspace,** `target/design1-027/tiny/`: two crates, `deep/guard` with the guard of section 4.1 of the specification and a list of two files, and `user`, a second crate that calls it. It gave the rows of section 7.

| Log | What ran | Result |
| --- | --- | --- |
| `tiny-1.log` | The first build | A compile error of the prototype itself, a macro that was not in scope; fixed |
| `tiny-2.log` | The tests of both crates | 5 passed. The rows 1 to 14 and 16 of section 7 |
| `tiny-doc-1.log` | The documentation test of a listed file | The file that is named is a temporary file of rustdoc; refused. The test is written to fail and print what it saw |
| `outside-1.log` | A package with a workspace of its own that takes `guard` by its path | `file!()` and the caller are absolute; a call through the listed file is allowed, one from the package refused |
| `tiny-cwd-1.log`, `tiny-manifest-1.log` | The test target, started in the folder of the crate, and with `--manifest-path` from another folder | The same relative spelling as from the root |
| `tiny-single-1.log` | A target of one file that takes the listed test file of another target in with `#[path]` | The listed spelling, allowed; a call of the target itself refused. Row 17 |

**The scratch copy,** `target/design1-027/ws/`: `git archive` of `dcafbb5` into `target/design1-027/ws.tar`, unpacked. The three harness files were changed as `frozen-change.diff` says, and throwaway tests were added: a module `tests` at the end of `src/exe.rs` (six tests) and of `src/sandbox.rs` (one), and a target `tests/harness_exe_callers/` with twelve cases. They are not the tests of the acceptance test author.

| Log | Command, in the copy | Result |
| --- | --- | --- |
| `ws-case67-1.log` | `cargo test --offline -p pero-acceptance --test ops_wire_prune case_67`, first and alone | 1 passed |
| `ws-lib-1.log`, `ws-lib-3.log` | `cargo test --offline -p pero-acceptance --lib` | 15 passed: the 8 of main and 7 throwaway. `file!()` of `exe.rs` is `tests/acceptance/src/exe.rs` |
| `ws-callers-1.log` | `cargo test --offline -p pero-acceptance --test harness_exe_callers -- --nocapture --test-threads=1` | 12 passed. The messages of every form of call are in the log |
| `ws-skeleton-1.log` | `cargo test --offline -p pero-acceptance --test skeleton` | 43 passed, with the cases 37 and 39 |
| `ws-all-1.log` | `cargo test --offline -p pero-acceptance --no-fail-fast` | 53 test programs, 2959 tests passed, none failed, none ignored |
| `ws-three-2.log` | The library, the throwaway target and `skeleton` again, after the last change of the diff | 15, 12 and 43 passed |
| `ws-clippy-1.log` | `cargo clippy --offline -p pero-acceptance --all-targets -- -D warnings` | Ended with 0 |
| `ws-fmt-1.log` | `cargo fmt --all -- --check` | Ended with 1, and names only lines of the throwaway tests; no line of the diff |
| `ws-nobuild-1.log` | The test program of the library, started directly with `CARGO=/nonexistent/cargo` and the filter `exe::tests` | 6 passed: a refused call does not reach the build |
| `ws-nobuild-2.log` | The same with the filter `sandbox::tests` | Failed, as expected, with “cannot run /nonexistent/cargo to build the pero executable”: the variable had its effect, and an allowed call builds |
| `ws-binexe-1.log` | A target of one file with `env!("CARGO_BIN_EXE_pero")`, built with `--no-run` | Did not compile: “environment variable `CARGO_BIN_EXE_pero` not defined at compile time”. The file was emptied afterwards |

What the throwaway target showed for the method of P1: with `command_with_pero_on_path`, the step `command -v pero > where.txt && pero --version > version.txt` succeeded, `where.txt` held the first entry of the recorded `PATH` followed by `/pero`, and `version.txt` held the output of `sb.pero(&["--version"])`. Under the plain daemon the same step ended with the exit code 1, the run failed, and `where.txt` was empty. The second is not a case of `test-cases.md`: a machine with an installed `pero` in `/usr/bin` would answer otherwise.

**The diff.** `frozen-change.diff` was written from the changed copy. `git apply --check` passes in the worktree. Applied to three untouched files unpacked from `ws.tar` (`target/design1-027/apply2/`), the result differs from the files of the copy only by the two throwaway modules of tests (`apply2-exe.diff`, `apply2-sandbox.diff`; `prune.rs` is equal). `git apply --numstat`: 55 and 1, 7 and 5, 18 and 0.

**Not run.** The panic of P2. The tests of `test-cases.md` as the author will write them. Anything on Linux.

### Checks of the session

- `ls -d ~/.pero` at the start and at the end, after the last test run and the cleanup: no such file or directory, both times.
- `df -h /System/Volumes/Data` before the builds: 58 GiB and later 62 GiB free.
- No `rm`, no push, no pull request, no workflow started; no branch switched; no other worktree touched.

### For the acceptance test author

- Apply the diff with `git apply tasks/027-harness-exe-callers/frozen-change.diff` from the root of the worktree. Before anything else on the tree run case 19 alone.
- `catch_unwind(|| pero_exe())` and `catch_unwind(pero_exe)` are two different cases: the first names the file of the closure, the second a file of the standard library. `test-cases.md` says which form each case uses.
- The value of the panic is a `String`.
- The four files of the list must not hold the word `track_caller`, the unit tests that you add to `sandbox.rs` included.
- The whole acceptance crate took a few minutes here; give it a generous time limit.

### For the main session

- The branch is behind main by the merge of 032. The three harness files are the same on both, so the diff applies after an update.
- The freeze of this task names five files, three of which are frozen files of 020 and 233 (specification, section 10).
- 231 gets its answer in section 12 of the specification.

### Leftovers

Scratch below `target/design1-027/` in the worktree, ignored by git; it goes with the worktree. `cargo clean` was run in the scratch copy and in the two small workspaces, so no build output is left. What only `rm` could remove, and was left:

- `target/design1-027/ws.tar` and `target/design1-027/ws/`, the scratch copy with its throwaway tests;
- `target/design1-027/tiny/` and `target/design1-027/outside/`, the small workspaces;
- `target/design1-027/apply/` and `target/design1-027/apply2/`, three files each;
- `target/design1-027/logs/`, the logs above, the scratch diffs, an empty `board.md` and a copy of the board, `board-2.md`.

## Design review 1

`design-review-1.md`: changes requested. Two P2 (F1, the function private to the library in the place of the list; F2, the method for the `PATH` of a step goes to 231) and six P3 (F3 to F8). No hunk of `frozen-change.diff` is applied on that verdict. The review has what it ran, a section for the board and one for the person.

### Leftovers of design review 1

The build output of the reviewer’s scratch copy was cleared with `cargo clean`. What only `rm` could remove was left, about 52 MB below `target/dr1-027/` of the worktree, ignored by git; it goes with the worktree:

- `target/dr1-027/ws.tar` and `target/dr1-027/ws/`, a scratch copy of main `f0ba9cf` in the form of F1, with a throwaway target `tests/acceptance/tests/dr1_probe/`;
- `target/dr1-027/main-harness.rs`, one file of main, for a count of lines;
- `target/dr1-027/logs/`, fifteen logs.

## Design pass 1, iteration 2 (2027-01-01)

Written anew: `spec.md`, `test-cases.md` and `frozen-change.diff`; this section; and the section `## 027-harness-exe-callers` of `docs/open-questions.md`. The sections above are the record of iteration 1 and of its review and are left as they were; what they say of the list, of the method and of the three files is no longer the design. No file under `crates/`, `tests/` or `scripts/` was changed. The branch was not updated with main: the design is judged against main `630e6e6`, and the diff is written against it.

### Answers to design review 1

- **F1 (P2), the list at run time:** resolved. `pero_exe` is `pub(crate)` and `lib.rs` no longer exports it; one assertion of case 37 and the whole of case 39 of 020 move word for word into unit tests in `src/exe.rs`; one `compile_fail` documentation test holds that the name is not public (specification, D1 to D5, G1 to G5, M1 to M5, sections 5 and 8; test cases 1 to 3).
- **F2 (P2), the method for the `PATH` of a step:** resolved. `sandbox-1`, P1 to P4, D8, D9, A1 and the cases 8, 18 and 33 of design 1 are out; the text is kept as a proposal in section 12, with the advice of the review for 231.
- **F3 (P3), the head says more than D11:** taken. The title and the first lines say what the task holds, the function, and what it does not, the path (specification, head and D8).
- **F4 (P3), section 11 was stale:** taken. Searched again on main `630e6e6` and on the three open branches.
- **F5 (P3), the one return to design:** taken. Another line under `tests/acceptance/` goes through a specification review of that line, in a `test-change-N.md`, and does not use the return up (section 10).
- **F6 (P3), nobody shows that the tests can fail:** taken. The code reviewer seeds two faults in a scratch copy (section 10; test cases 17 and 18). The design ran both.
- **F7 (P3), the copy of `exe.rs`:** taken. Section 9 has the row: not closed. As two lines it does not build, which is a side effect of where the moved tests stand; with three lines more it returns the path (run).
- **F8 (P3), only for the list:** it falls with the list. Of its three points one is taken all the same: the run on Linux in a container is a duty of the integration tester, without “if the session has no container” (test case 14).

What differs from the scratch form of the reviewer, which the review calls evidence and not a text to copy: the two moved tests stand in `src/exe.rs` and not in `src/sandbox.rs`, so `sandbox.rs` is not touched and the freeze names four files (D3, A7); the header of the test file is reworded, because “Cases 33 to 41” would be untrue; the line of the documentation test is the import that a test file writes; and the comment of `src/prune.rs` is part of the diff.

### What was read

- `design-review-1.md`, whole, and the section that the review added to this file.
- The form of F1 in the reviewer’s scratch copy, `target/dr1-027/ws/`, by a comparison with the files of main; nothing was written there.
- On main `630e6e6`: `tests/acceptance/src/exe.rs`, `lib.rs`, the head of `prune.rs`, `tests/acceptance/tests/skeleton/harness.rs`, `tests/acceptance/Cargo.toml`; the list of the public functions of the library.
- Of 020: the rows 37 and 39 of `test-cases.md`, H3 and H5 and the note “All tasks that use the harness” of `spec.md`, the lines of `notes.md` on the two cases. Of 233: WT1 and the proposed task in section 11 of its specification.

### The searches

`git grep -n pero_exe <ref> -- tests/acceptance crates scripts` for `main` (`630e6e6`), `task/035-platform-open-slash-macos-26` (`d49b35f`), `task/159-api-stub-run-changes` (`d7d6957`) and `task/201-engine-retries-check` (`630e6e6`): the same thirteen lines on each, in `src/exe.rs`, `src/lib.rs`, `src/prune.rs`, `src/sandbox.rs`, `src/wrapper.rs` and `tests/skeleton/harness.rs` (specification, section 11). `git diff --stat main <branch> -- tests/acceptance`: 035 adds the six files of one target, 159 the fifteen files of one target, and neither changes another file. `git diff --stat dcafbb5 main` for the harness: `lib.rs`, `daemon.rs`, `wait.rs`, the new `within.rs`, the manifest, and one line of `tests/skeleton/harness.rs`. Uncommitted work of other worktrees was not looked at.

While the design was written, 159 was merged, and `origin/main` became `3746d9f`. Against `630e6e6` it adds the fifteen files of the target `api_stub_run_changes`, the same that the branch had, and changes no other file of the acceptance crate; outside the library the name still stands only in `tests/skeleton/harness.rs`, in the lines 13, 160, 319 and 320. So the four files of the diff are the same on `3746d9f`, and the diff applies there as on `630e6e6`. The numbers of names in test case 9 and the number of test programs are those of `630e6e6`; a tree with `3746d9f` has one target more.

On main, for section 9: `get_program`, `get_envs`, `current_exe` and `CARGO_BIN_EXE` stand where iteration 1 found them; a `Command` from the sandbox is taken in the same three test files; and of all `Command::new` in test files, line 329 of `tests/skeleton/harness.rs` is the one that is built on a path of the binary.

### What was run

Everything ran on macOS 27.3 (arm64) as an ordinary user, with the pinned toolchain 1.101.0, below `target/design2-027/` of the worktree, which git ignores. The scratch copy is `target/design2-027/ws/`, a `git archive` of main `630e6e6` unpacked from `target/design2-027/ws.tar`, with its own build folder. The logs are in `target/design2-027/logs/`. Each command was `cargo … --offline --locked -p pero-acceptance …`, started in the scratch copy. The `pero` binary was never started by hand; it ran only inside tests of the harness, in the scratch copy. Nothing ran on Linux, in a container or on GitHub.

| Log | Command, in the copy | Result |
| --- | --- | --- |
| `before-list.log` | Before any change: `cargo test -p pero-acceptance -- --list` | 3095 names in 57 test programs; the library 8, `skeleton` 43, no documentation test |
| `case67-1.log` | With the change: `cargo test -p pero-acceptance --test ops_wire_prune case_67`, first and alone | 1 passed |
| `lib-1.log` | `cargo test -p pero-acceptance --lib` | 10 passed, with `exe::tests::case_37_…` and `exe::tests::case_39_…` |
| `doc-1.log` | `cargo test -p pero-acceptance --doc` | 1 passed: `tests/acceptance/src/exe.rs - exe::pero_exe (line 17) - compile fail` |
| `skeleton-1.log`, `wrapper-run-1.log`, `ops-wire-prune-1.log` | The three targets | 42, 22 and 47 passed |
| `clippy-1.log`, `fmt-1.log` | `cargo clippy -p pero-acceptance --all-targets -- -D warnings`; `cargo fmt --all -- --check` | Both ended with 0 |
| `after-list.log` | `cargo test -p pero-acceptance -- --list` | 3097 names in 57 test programs. Against the list of before, sorted: one name gone, `harness::case_39_the_executable_is_built_once_and_runs`, and three new, the two unit tests and the documentation test |
| `probe-names-1.log` | A throwaway target `tests/d2_names/` with the four lines of section 7, built with `--no-run` | Not built: E0432, E0425, E0603 and E0425, as the table of section 7 says |
| `probe-path-copy-1.log` | The same target with `#[path = "../../src/exe.rs"] mod exe;` and one test | Not built: `error[E0432]: unresolved import crate::sandbox`, from the unit tests of the copy |
| `probe-path-copy-2.log` | The same with a module `sandbox` that exports `pero_acceptance::Sandbox`; only the one test of the target, which asks the copy for the path and starts nothing | 1 passed: the copy returns an absolute path of a file named `pero` |
| `doc-2-seeded.log` | The function `pub` and exported again; `--doc` | Failed: “Test compiled successfully, but it’s marked `compile_fail`.” |
| `doc-3-pub-not-exported.log` | The function `pub`, not exported; `--doc` | 1 passed |
| `doc-4-exported-not-pub.log` | The function `pub(crate)`, exported; `--doc` | The library did not build: E0364 |
| `whole-1.log` | The seeded changes taken out and the throwaway target emptied: `cargo test -p pero-acceptance --no-fail-fast` | 58 test programs ended well, 3097 tests passed, none failed, none ignored. The 58th program is the emptied throwaway target, with no test |
| `lib-2-final.log`, `doc-5-final.log`, `skeleton-2-final.log`, `clippy-2-final.log`, `fmt-2-final.log` | After two comments of the diff were reworded: the library, the documentation test, `skeleton`, the linter, the formatter | 10, 1 and 42 passed; both ended with 0 |
| `clean-1.log` | `cargo clean` | 4.4 GiB removed |

**The diff.** `frozen-change.diff` was written with the file tool from a `diff -u` of the four files. The file tool does not keep a line that holds one space, so a context line that is empty in the source is an empty line in the diff, where `diff` writes a space; `git apply` reads both. `git apply --directory=target/design2-027/apply2` of the final diff on the four files of main, unpacked from `ws.tar`: every hunk applied cleanly, and `diff -r` between the result and the scratch copy shows nothing. `git apply --numstat`: 47 and 1, 0 and 1, 6 and 4, 7 and 24. `git apply --check` in the worktree, on the branch as made from `dcafbb5`: passes, with the hunk of `lib.rs` three lines higher and the last hunk of the test file one line higher.

**Not run.** `scripts/check.sh` as a whole; the whole acceptance crate before the change, of which only the names were listed; anything on Linux; anything on the branch as it stands but `git apply --check`.

### Checks of the session

- `ls -d ~/.pero` at the start, after case 67, after the whole run and at the end: no such file or directory, each time.
- `df -h /System/Volumes/Data` before the first build: 47 GiB free.
- No `rm`, no push, no pull request, no workflow started; no branch switched; no other worktree touched; nothing written into `target/dr1-027/`.

### For the acceptance test author

- The diff holds the tests. Apply it with `git apply tasks/027-harness-exe-callers/frozen-change.diff` from the root of the worktree and write no other line under `tests/acceptance/`.
- The order: case 4 alone; the whole crate into a file, before the diff; the diff; the whole crate into a second file; then the other commands.
- The whole acceptance crate took a few minutes here on a loaded machine; give it a generous time limit.

### For the main session

- The branch is behind main by the merges of 032, 030, 028 and 200. The diff applies either way. The counts of the test cases 5 to 8 are the same on the branch as it stands; only the two numbers of names in case 9 are those of a tree with main `630e6e6`.
- The freeze of this task names four files, all of them frozen files of 020 and 233: `tests/acceptance/src/exe.rs`, `src/lib.rs`, `src/prune.rs` and `tests/acceptance/tests/skeleton/harness.rs`. The library file that takes the moved tests is `src/exe.rs`, so there is no fifth.
- Test case 16 is yours.
- The design of 231 needs nothing from this task; its acceptance tests wait for the merge (specification, section 12).

### Leftovers of iteration 2

Scratch below `target/design2-027/` in the worktree, ignored by git, about 55 MB; it goes with the worktree. `cargo clean` was run in the scratch copy, so no build output is left. What only `rm` could remove, and was left:

- `target/design2-027/ws.tar` and `target/design2-027/ws/`, the scratch copy of main `630e6e6` with the diff applied and the emptied throwaway target `tests/acceptance/tests/d2_names/`;
- `target/design2-027/pristine/`, the harness files of main, untouched;
- `target/design2-027/apply/` and `target/design2-027/apply2/`, the harness files of main with the diff applied, the first with its text before two comments were reworded and the second with the final text;
- `target/design2-027/logs/`, the logs above, the lists of names, and four pieces of a `diff -u` with their sum, which have the text before the rewording.

The leftovers of iteration 1 below `target/design1-027/` are as that section lists them.

## Design review 2

`design-review-2.md`: approved. F1 and F2 of review 1 are resolved and F3 to F8 taken. Three P3 findings for the backlog (F9 to F11); none asks for a change of `frozen-change.diff`. The seven hunks of the diff as they stand at `9cb1c89` may be applied by the acceptance test author, and no other line under `tests/acceptance/`. The review has the ruling on each hunk, what it ran, a section for the board and one for the person.

For the acceptance test author: the instructions that hold are in `test-cases.md`, “Notes for the acceptance test author”, and in the section “Design pass 1, iteration 2” above. The sections of iteration 1 are a record (F11).

### Leftovers of design review 2

The build output of the reviewer’s scratch copy was cleared with `cargo clean`. What only `rm` could remove was left, about 62 MB below `target/dr2-027/` of the worktree, ignored by git; it goes with the worktree:

- `target/dr2-027/ws.tar` and `target/dr2-027/ws/`, a scratch copy of main `3746d9f` with the diff applied and an emptied throwaway target `tests/acceptance/tests/dr2_probe/`;
- `target/dr2-027/base.tar`, the four harness files of the branch;
- `target/dr2-027/pristine/`, `target/dr2-027/applied/` and `target/dr2-027/merge/`, the harness files of main untouched, with the diff applied, and the files of a three-way trial;
- `target/dr2-027/logs/`, fourteen logs, one of them `moved.log` of 8.6 MB, which is of no use.

## Acceptance tests

Step 2a, 2027-01-01. The acceptance test author applied `frozen-change.diff` as design review 2 approved it and wrote no other line under `tests/acceptance/`. The task has no step 3.

### What was done

- The branch was updated with main `07828a7` by a local merge, commit `be4848a`; the merge was clean. After it the branch differed from main in nothing under `tests/acceptance/`, `crates/`, `scripts/` and the manifests.
- `frozen-change.diff` is the reviewed one: its git object at `9cb1c89` and at the head is `819ca4a52a38`.
- `git apply --check tasks/027-harness-exe-callers/frozen-change.diff` on the merged tree: passed. `git apply` placed the four files cleanly, with no offset reported.
- The four files are committed in one commit, `af685bb`. That commit is the freeze of this task.
- `git diff --numstat origin/main -- tests/acceptance` names four files and no other: `src/exe.rs` 47 and 1, `src/lib.rs` 0 and 1, `src/prune.rs` 6 and 4, `tests/skeleton/harness.rs` 7 and 24. `git apply --check --reverse` of the diff passes. No manifest changed.

### The files

| File | Frozen by | What changed |
| --- | --- | --- |
| `tests/acceptance/src/exe.rs` | 020 | `pero_exe` is `pub(crate)`; nine comment lines with the documentation test; the module `tests` with the two moved tests |
| `tests/acceptance/src/lib.rs` | 020 | The line `pub use exe::pero_exe;` left |
| `tests/acceptance/src/prune.rs` | 233 | Four comment lines of the fifth way of WT1 became six; no line of code |
| `tests/acceptance/tests/skeleton/harness.rs` | 020 | The header; `use std::process::Command;` and the name `pero_exe` left the imports; the assertion of case 37 on the program left; case 39 left |

### The tests

| Test case | Test | Where |
| --- | --- | --- |
| 1 | `exe::tests::case_37_a_command_of_the_sandbox_has_the_executable_as_its_program` | Unit test of the library, `tests/acceptance/src/exe.rs` |
| 2 | `exe::tests::case_39_the_executable_is_built_once_and_runs` | Unit test of the library, `tests/acceptance/src/exe.rs` |
| 3 | `tests/acceptance/src/exe.rs - exe::pero_exe (line 17) - compile fail` | Documentation test of the library |

The two unit tests carry the numbers of their cases of 020. `harness::case_39_the_executable_is_built_once_and_runs` is gone from the target `skeleton`; `harness::case_37_a_sandbox_has_its_paths_its_clock_and_its_environment` is still there, without its one moved line.

### The search (test case 12, W5)

On the branch at `af685bb`:

- `git grep -n pero_exe HEAD -- tests/acceptance/tests crates scripts`: nothing.
- `git grep -n pero_exe HEAD -- tests/acceptance/src`: `exe.rs` 18, 20, 90, 103, 109 and 110; `prune.rs` 36, 92 and 608; `sandbox.rs` 17 and 195; `wrapper.rs` 24 and 35. No other file. These are the lines that test case 12 expects.
- `git grep -n -e pero_exe -e get_program -e get_envs -e current_exe HEAD -- tests/acceptance/tests`: four lines, each read, none of them a way to the path of the `pero` binary that this task left open by mistake:
  - `tests/platform/support.rs` 172 and `tests/platform_group_members/leaver.rs` 56: `std::env::current_exe()` of the test program, which starts itself again to run one helper test. The specification names both in section 9.
  - `tests/platform_group_members/support.rs` 58: `command.get_program()` in the message of a panic, for a command that the target built itself; it is no command of a sandbox.
  - `tests/skeleton/harness.rs` 164: `get_envs()` of case 37, which compares the seven variables of a command of the sandbox, as before.

On the refs that do not have this task, `git grep -n pero_exe <ref> -- tests/acceptance/tests crates scripts` for `main` (`07828a7`), `task/036-platform-walk-bound-macos-26` (`d420bbc`), `task/037-platform-mode-slash-macos-26` (`a91f126`), `task/201-engine-retries-check` (`04cfc11`) and `task/231-ops-system-space` (`89da1bb`): on each the lines 13, 160, 319 and 320 of `tests/skeleton/harness.rs` and no other file. None of the four branches changes a file of `tests/acceptance/src/`, of `tests/acceptance/tests/skeleton/` or the manifest of the crate against main. Work that is not committed in the other worktrees was not looked at.

So no test file of main names the function after the diff, and nothing is reported to the main session.

### What was run

macOS 27.3 on arm64, an ordinary user, the pinned toolchain. Everything ran in the worktree of the task, with its own build folder; each `cargo` command was given `--offline --locked` and the manifest of the worktree. The logs are below `target/acc-027/logs/`, which git ignores. The `pero` binary was never started by hand; it ran only inside tests of the harness.

| Log | Command | Result |
| --- | --- | --- |
| `case67-before.log` | On the merged tree, before the diff, first and alone: `cargo test -p pero-acceptance --test ops_wire_prune case_67` | 1 passed |
| `whole-before.log` | Before the diff: `cargo test -p pero-acceptance --no-fail-fast` | 59 programs ended well (58 test programs and the documentation tests, which had no test); 3141 passed, none failed, none ignored |
| `case67-after.log` | With the diff, first and alone: the command of case 4 | 1 passed |
| `lib-after.log` | `cargo test -p pero-acceptance --lib` | 10 passed: the eight of main and the two of `exe::tests` |
| `doc-after.log` | `cargo test -p pero-acceptance --doc` | 1 passed: `tests/acceptance/src/exe.rs - exe::pero_exe (line 17) - compile fail` |
| `skeleton-after.log` | `cargo test -p pero-acceptance --test skeleton` | 42 passed; case 37 is among them and no name holds `case_39` |
| `wrapper-run-after.log`, `ops-wire-prune-after.log` | `--test wrapper_run`, then `--test ops_wire_prune` | 22 and 47 passed |
| `whole-after.log` | With the diff: `cargo test -p pero-acceptance --no-fail-fast` | 59 programs ended well; 3143 passed, none failed, none ignored |
| `clippy-after.log` | `cargo clippy -p pero-acceptance --all-targets -- -D warnings` | Ended with 0, no warning |
| `fmt-after.log` | `cargo fmt --all -- --check` | Ended with 0, no output |
| `check-after.log` | `scripts/check.sh`, after case 67 | Green, “all checks passed”: 86 test programs, 4251 tests passed, none failed, none ignored |

**The comparison by names (test case 9, W3).** `names-before.sorted.txt` and `names-after.sorted.txt` hold the lines of the two whole runs that begin with `test ` and end with `... ok`, `... FAILED` or `... ignored`, sorted. No line names a failure. The second list is the first without `test harness::case_39_the_executable_is_built_once_and_runs ... ok` and with the three lines of the test cases 1 to 3. The numbers are 3141 and 3143 on this base, which has the targets of 159 and 035 that the tree of the design did not have; the four differences are those of K3.

One line more differs between the two files, and it is a matter of the log and not of a test: in `whole-after.log`, line 1792, `test daemon_log::case_113_a_log_that_cannot_be_opened_is_one_failure_and_the_cleanup_goes_on ... ok` is followed on the same line by a line that another test of that program wrote to standard error, so the pattern with `ok` at the end of the line does not take it, and the sorted list has 3142 lines. The test passed: the line says `ok`, and its program reports the same number of passed tests in both runs. No test was run again.

The formatter and the linter asked for no other line.

### What was not run

- Nothing on Linux, in a container or on GitHub. Test case 14 is the integration tester’s, test case 15 the publish session’s.
- The seeded faults of the test cases 17 and 18: they are the code reviewer’s.
- Test case 10 with `main...HEAD` as the code reviewer runs it; the same two checks ran here against `origin/main`, which is main.
- Test case 16 is the main session’s.

### Checks of the session

- `ls -d ~/.pero` at the start, after the first run of case 67, after the whole run before the diff, after the targets with the diff and after the whole check: no such file or directory, each time.
- `df -h /System/Volumes/Data`: 58 GiB free before the first build, 51 GiB before the whole check.
- `pgrep -fl` for `pero wrapper` and `pero daemon` at the start, after the whole runs and at the end: nothing.
- No `rm`, no `kill`, no push, no pull request, no workflow started; no branch switched; no other worktree touched; nothing written into the scratch folders of the design and of its reviews.

### Leftovers of step 2a

- `target/acc-027/logs/`, 2 MB: the logs and the four lists of names above. Ignored by git; it goes with the worktree.
- `target/debug/`, about 7.2 GB: the build output of the worktree, which the code review and the integration run use again. It was not cleared: `cargo clean` would take the scratch folders of the other sessions below `target/` with it.
- `crates/pero-dashboard/ui/node_modules/` and `crates/pero-dashboard/pages/dist/`, written by `scripts/check.sh`; ignored by git.

## Publish

Attempt 1, 2027-01-01. The publish session changed no code and no test.

### What was merged

The branch at `0017f4e`, which held main `07828a7`, was updated with main `cb0f7a7` by a local merge, commit `f51c4c5`. The merge was clean; git merged `docs/open-questions.md` by itself. Main brought 037 and 036 in `pero-platform` and 201 in `pero-engine`, with the new acceptance targets `platform_mode_slash`, `engine_retries` and `engine_retries_real` and two changed files of `platform_walk`.

### What ran

macOS 27.3 on arm64, an ordinary user, the pinned toolchain, in the worktree of the task, on the merged tree. The logs are below `target/publish-027/`, which git ignores.

| Log | Command | Result |
| --- | --- | --- |
| `case67.log` | First and alone: `cargo test -p pero-acceptance --test ops_wire_prune case_67` | 1 passed, 46 filtered out |
| `check.log` | `scripts/check.sh`, whole | Ended with 0, “all checks passed”: 89 test programs, 4310 tests passed, none failed, none ignored. The targets that main gained build against the changed harness and pass. The two unit tests of `exe::tests` and the documentation test passed. The swap cases 23 and 24 of `platform_walk`: 5 of 5 rounds each, 0 times `Changed` |
| `clippy-linux.log` | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Ended with 0, no warning |

### What was confirmed before the push

- The tree is clean.
- `git diff --exit-code af685bb HEAD` for the four frozen files: exit 0. `git diff --stat origin/main...HEAD -- tests/acceptance` names the four files and no other, 60 added and 30 removed lines.
- The search of W5, `git grep -n "pero_exe" -- tests/acceptance crates`, on the merged tree: 13 lines, all in `tests/acceptance/src/`: `exe.rs` 18, 20, 90, 103, 109 and 110; `prune.rs` 36, 92 and 608; `sandbox.rs` 17 and 195; `wrapper.rs` 24 and 35. They are the lines that step 2a found. Nothing under `tests/acceptance/tests/` and nothing under `crates/`. None of the 33 files that main changed under `tests/acceptance/` and `crates/` since `07828a7` names the function.
- The added lines of `git diff origin/main...HEAD` hold no machine path, no account name and no address. The only `@` are the seven hunk headers inside `frozen-change.diff`.
- `ls -d ~/.pero` before the runs and after them: no such file or directory. `df -h /System/Volumes/Data`: 87 GiB free before the check, 82 GiB after it.

No `rm`, no `kill`, no `cargo clean`, no Docker, no workflow started; no branch switched; no other worktree touched. The `pero` binary was never started by hand.

### Leftovers of the publish

`target/publish-027/` in the worktree, ignored by git: the logs above, the branch diff that was searched, and the text of the pull request. It goes with the worktree.
