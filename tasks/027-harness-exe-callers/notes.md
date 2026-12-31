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
