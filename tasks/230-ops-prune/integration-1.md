Verdict: approved

# 230-ops-prune: integration 1

Integration iteration 1, 2026-12-30, on the local branch `task/230-ops-prune` at `df59bd0`, tree clean, in the task's worktree. The branch is based on `462ada2`; `main` is at `6f11752` (123-wrapper-log-cap, one commit ahead). `git merge-tree --write-tree HEAD main` merges without a conflict; the only file both sides change is `docs/open-questions.md`. The merged tree was not built here: the publish session updates the branch with main and runs the check again, as “Push once per task” in `CLAUDE.md` says.

No finding. No test failed on the code of the branch. Nothing was flaky.

## Removal safety

`pero prune` was never started. The binary does not contain the command yet (233), so nothing was called against a real path. Only the existing tests ran, and each keeps its roots inside its own `TempDir` (OT1 to OT8 of section 6 of the specification). Every run below had `TMPDIR` set to a folder made for this iteration. After every run that folder was empty, so the tests left nothing behind. No run showed anything looked at, removed or trimmed outside a test's temporary folder. Nothing ran as root on the Mac. In the container the tests ran as the ordinary user `pero` (uid 1001).

## What ran

| # | What | Where | Result |
| --- | --- | --- | --- |
| 1 | `scripts/check.sh` (case 90) | macOS | Green, `exit=0`. All 7 steps ran (dashboard install, dashboard check, fmt, clippy, build, tests, “all checks passed”). 65 lines `test result: ok. N passed`, 3 283 tests in sum. Of 80 `test result` lines, 15 are `ok. 0 passed`, for doc tests and empty targets. No `FAILED` |
| 2 | Case 91: target `ops_prune` | macOS, inside the check | `ok. 93 passed` |
| 3 | Case 92: unit tests of `pero-ops` | macOS, inside the check | `ok. 58 passed` |
| 4 | Cases 93, 94, 95, 96: the greps and diffs of `test-cases.md` | worktree | All as expected (see below) |
| 5 | `ops_prune` and `pero-ops` unit tests, 10 times each, one after another | macOS, `TMPDIR=target/it1-230/tmp-seq` | 10/10 `ok. 93 passed`, 10/10 `ok. 58 passed`; the folder was empty afterwards |
| 6 | The same under load: 8 rounds, each with 4 copies of each binary at once (8 processes), load average up to 16, with a Linux container building at the same time | macOS, `TMPDIR=target/it1-230/tmp-load` | 32/32 `ok. 93 passed`, 32/32 `ok. 58 passed`, every exit 0; the folder was empty afterwards |
| 7 | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | macOS | `exit=0`, no warning, no error |
| 8 | `pero-ops` unit tests and `ops_prune`, 3 times each with `TMPDIR` on tmpfs (`/t/run-N`) | Linux, `ubuntu:26.04`, kernel 7.0.12-linuxkit, user `pero` | 3/3 `ok. 58 passed`, 3/3 `ok. 93 passed`; nothing left in the folders |
| 9 | The same, 3 times each with `TMPDIR` on ext4 (`/e/it1-230/20261230T201137-run-N`, volume `pero-linux-ext4`) | Linux, as above | 3/3 `ok. 58 passed`, 3/3 `ok. 93 passed`; nothing left in the folders |
| 10 | `cargo test --workspace --locked --no-fail-fast`, once, `TMPDIR` on tmpfs | Linux, as above, with `curl`, `tzdata` and `python3` installed | `exit 0`. 65 lines `test result: ok. N passed`, 3 283 tests in sum, the same number as on macOS. No `FAILED` |
| 11 | Freeze: `git diff --exit-code 84b8cd3 HEAD -- tests/acceptance/` | worktree | Prints nothing, exit 0 |
| 12 | `git diff --stat origin/main...HEAD -- tests/acceptance/` (`origin/main` = `main` = `6f11752`) | worktree | Only the nine files of `tests/acceptance/tests/ops_prune/` (5 506 lines) and one line of `tests/acceptance/Cargo.toml`, `pero-ops = { workspace = true }`. This matches the list in `notes.md` and OX3 |

The `ALIAS` helper picked the expected form on each system. On macOS it used the first form: its stderr line names `/System/Volumes/Data/...` for `home` and `parent`. On Linux it used the link form: `alias-1`, “unit case 114”.

### Cases of kind C (90 to 96)

All seven ran.

- 90, 91, 92: rows 1 to 3 above.
- 93: the first grep finds matches only under `src/prune/tests/`, which is test code (`#[cfg(test)] mod tests;` in `src/prune.rs`). The second grep finds, outside test code, only `OpenOptions`, `set_len` and `write_all_at` in `src/prune/daemon_log.rs`.
- 94: one match, in a doc comment of `src/prune/settings.rs:60` (“The binary calls it with `std::env::vars_os()`.”). It is not code: `from_step` takes the variables as an argument.
- 95: the stat names only files allowed by section 11 of the specification (`crates/pero-ops/...`, the frozen acceptance files, `tests/acceptance/Cargo.toml`). `Cargo.lock` adds no `[[package]]` entry. It adds only the dependency list of `pero-ops` and `"pero-ops"` in the dependencies of `pero-acceptance`.
- 96: `FileStore` appears only in `src/prune.rs`. `RunStore`, `WorkflowStore`, `HistoryStore` and `LogStore` have no match.

### End-to-end skeleton and lightness budget

- The skeleton target `tests/skeleton` ran in `scripts/check.sh` on macOS, `ok. 43 passed`, and in the workspace run on Linux.
- No lightness budget test exists in the tree yet. A search of `crates/` and `tests/` for such tests (memory, idle CPU, start time) found none, so none could run. This is not a finding against this task: the budget tests belong to the tasks that build the daemon.

## Failures of the environment, not of the code

Two earlier workspace runs on Linux failed. Every failure in them came from a package that my container lacked, and the code of the branch played no part. The run in row 10 had the packages installed and passed completely. Outputs are kept under `target/it1-230/linux/`.

- First run (`whole.out`), without `curl`. Command: `cargo test --workspace --locked`, which stopped at the first failing target.
  ```
  test protocol::case_37_the_api_can_be_called_with_curl ... FAILED
  thread 'protocol::case_37_the_api_can_be_called_with_curl' panicked at tests/acceptance/tests/api_server/protocol.rs:351:5:
  this test needs /usr/bin/curl, which Linux and macOS both have
  test result: FAILED. 47 passed; 1 failed; ...
  ```
- Second run (`whole2.out`), with `curl` but without `tzdata` and `python3`. Command: `cargo test --workspace --locked --no-fail-fast`.
  ```
  error: test failed, to rerun pass `-p pero-acceptance --test config_spaces`
  error: test failed, to rerun pass `-p pero-acceptance --test platform_group_members`
  error: test failed, to rerun pass `-p pero-acceptance --test workflow_cron`
  error: test failed, to rerun pass `-p pero-workflow --lib`
  error: 4 targets failed
  ```
  Every panic either names the missing time zone database, for example:
  ```
  Zone::named refused the time zone "Europe/Kyiv": the time zone "Europe/Kyiv" cannot be looked up, because the system has no time zone database: only UTC is known ... on Linux install the package tzdata
  ```
  or the missing interpreter:
  ```
  case 11 needs python3 with ctypes on Linux: python3 could not be started: No such file or directory (os error 2)
  ```

## What did not run

- Step 3 of the role, the main cases by hand through the built binary, did not run. `pero prune` is not in the binary (233), and the briefing forbids starting it. The process cases are handed to 233 and 301 in section 12 of the specification.
- Nothing ran as user 0 or as a second user, there were no two cleanups as two processes, and nothing ran under launchd or systemd. The specification gives these to 233 and 301.
- No test on Linux under load. The load runs (row 6) were on macOS only.
- The merged tree of this branch and `main` (`6f11752`) was not built or tested. That happens in the publish step.

## Leftovers

- `target/it1-230/` in this worktree, ignored by git: the logs of every run above, the scripts `linux/run.sh` and `linux/whole.sh`, and the empty folders `tmp-seq/` and `tmp-load/`. `cargo clean` removes them, or the removal of the worktree does.
- Three empty folders in the Docker volume `pero-linux-ext4`: `it1-230/20261230T201137-run-1`, `-run-2` and `-run-3`, below the folder `it1-230`. They were the `TMPDIR` of the ext4 runs, and the tests left nothing in them. No session may run `rm`, so they stay. They are also recorded in `notes.md`.
- The Docker volume `pero-linux-target-230` (from code review 1) now also holds the build of the whole workspace for Linux.
- No container is left (`docker ps --filter name=pero-linux-230` lists none), and nothing I started still runs. No source or test file was changed.
