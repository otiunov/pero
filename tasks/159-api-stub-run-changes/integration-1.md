Verdict: approved

# Integration 1 of 159-api-stub-run-changes

Tested: the merge commit `37251db`, the task branch at `314e74e` (code review 1 approved) with `origin/main` at `630e6e6` (200-engine-core) merged into it locally, without a rebase. The merge was clean.

No finding. Nothing failed, on macOS or on Linux, so there is no failure output to quote. Nothing was flaky.

## The merge and `docs/open-questions.md`

- `git merge --no-edit origin/main`: “Merge made by the 'ort' strategy”, one file auto-merged, `docs/open-questions.md`, with no conflict.
- Against the common base `f0ba9cf`, the branch adds 25 lines to the file (the section `## 159-api-stub-run-changes`) and main adds 28 (the section `## 200-engine-core`). The merged file differs from the branch side by exactly the 28 lines of main and from the main side by exactly the 25 lines of the branch, all additions. So neither section is lost or changed.
- Every `## ` heading of the merged file appears once. `200-engine-core` stands where main put it, after `155-api-stub-reload`, and `159-api-stub-run-changes` is the last section. Nothing is doubled.

## What was run, on macOS

All in the task worktree, on the merged tree. Logs are in `target/it1-159/`.

| Command | Result |
| --- | --- |
| `ls -d ~/.pero`, at the start | no such directory |
| `df -h /System/Volumes/Data`, before the build | 61 GiB free (58 GiB before the container run) |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first | 1 passed, 0 failed |
| `scripts/check.sh`, whole, once | exit code 0, `==> all checks passed`; 85 `test result:` lines, every one `ok`; 4236 passed, 0 failed, 0 ignored |
| `cargo test -p pero-acceptance --test api_stub_run_changes`, five runs (the fifth with `--test-threads=1`) | 40 passed, 0 failed each time; the sorted lists of test names of the five runs are the same |
| `cargo test -p pero-api` | 112 passed, 0 failed (doc tests: 0) |
| `cargo test -p pero-acceptance --no-fail-fast` with `--test` `api_stub`, `api_stub_apply`, `api_stub_log`, `api_stub_reload`, `api_stub_runs`, `contracts_run_source_root`, `contracts_attempt_log_stop`, `dashboard_ui`, `skeleton` | 59, 38, 42, 83, 40, 33, 39, 49 and 43 passed; 0 failed |

Inside `scripts/check.sh` the same targets gave the same numbers, and the two acceptance targets that the merge brings, `engine_core` (72) and `engine_core_real` (8), passed with the rest.

Which targets use the stub: a search of `tests/acceptance` and `crates` for `pero_api::stub`, `Stub::new` and `Seed::new` names the nine targets above and `api_stub_run_changes`, and in `crates` only `pero-api` itself. `contracts_api` matches only by a `Stub` type of its own and does not use `pero_api::stub`. The targets that the merged main brings, `engine_core` and `engine_core_real`, do not name `pero_api` at all. The binary `pero` uses `pero_api::server`, `cli` and `client` and not the stub. `skeleton` and `dashboard_ui` were run because they go through `pero-api`.

The checks of `test-cases.md` that are commands (cases 52 to 55), on the merged tree:

- 52: `scripts/check.sh` passes (above).
- 53: the long `git diff --stat origin/main...HEAD -- …` of the case prints nothing. `git diff origin/main...HEAD -- crates/pero-api/src/tests.rs` adds one line, `mod stub_run_changes;`, and removes none. The whole diff against main touches `crates/pero-api/src` (product: `lib.rs` and `stub/` `list.rs`, `mod.rs`, `request.rs`, `runs.rs`, `start.rs`; tests: `tests.rs` and `tests/` `stub.rs`, `stub_run_changes.rs`, `stub_runs.rs`), `docs/open-questions.md`, the task folder and the fifteen new acceptance files, and nothing else.
- 54: the pattern over `tests/acceptance/tests/api_stub_run_changes` prints no line and exits with 1. The control over `crates/pero-api/src/stub/` gives 15 lines. `RUN_ID_TRIES` is named in 5 files of the target.
- 55: `not_served\|does not serve` over `crates/pero-api/src` prints nothing and exits with 1. The access messages over `crates/pero-api/src/stub/` print nothing and exit with 1, and over `crates/pero-access/src/` match in 3 files. `nm target/debug/pero` holds 0 symbols with `pero_api4stub` (and 3382 with `pero_api`, the control).

Case 59 (kind I) is covered by the rows above: the check, three runs and more of the target with the same list, the named stub targets, `dashboard_ui`, and `skeleton` with the lightness budget tests in it. Their frozen files are unchanged: this branch changes no file under `tests/acceptance/` outside the new target.

## End to end through the socket

No case of this step asks for a daemon. The four commands go through a real Unix socket in acceptance cases 38 and 39 (`socket.rs`). There the harness serves the stub with `Served::start` on the socket of a `Sandbox` in a temporary folder, as the peer user of the connection. Both passed in every run above, on macOS and on Linux. The binary `pero` does not contain the stub (check 55), so no daemon started by the harness serves these commands from it, and none was started by hand.

## What was run, on Linux

In a container `pero-linux-it1-159` from `ubuntu:26.04`, started with `docker run --rm`. The worktree was mounted read-only as `/src`, `CARGO_TARGET_DIR=/tgt/u159/t`, `TMPDIR` on the ext4 volume, and the tests ran as an ordinary user (uid 1001) under `timeout 5400`. The scripts are `target/it1-159/linux.sh` and `linux-user.sh`. The result lines, word for word; the build lines and the line of each single test are left out, and so are the fourteen empty doc-test results of part 6 (each `0 passed; 0 failed`):

```
system: Linux 7.0.12-linuxkit aarch64, 12 processors
user: 1001, rustc 1.101.0 (4fe83d837 2026-12-22), cargo 1.101.0 (6b5fa4792 2026-12-16)
== 1. the unit tests of pero-api
test result: ok. 112 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.72s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
exit code of 1: 0
== 2. the acceptance target api_stub_run_changes
test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
exit code of 2: 0
== 3. the other targets that use the stub
test result: ok. 59 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 38 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
test result: ok. 42 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.51s
test result: ok. 83 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.16s
test result: ok. 39 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 33 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 49 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
test result: ok. 43 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 8.05s
exit code of 3: 0
== 4. formatting
exit code of 4: 0
== 5. linter
exit code of 5: 0
== 6. the whole workspace
test result: ok. 33 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.82s
test result: ok. 56 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.20s
test result: ok. 59 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
test result: ok. 38 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
test result: ok. 42 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.54s
test result: ok. 83 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s
test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s
test result: ok. 98 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s
test result: ok. 42 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.16s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.90s
test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 79.37s
test result: ok. 62 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.25s
test result: ok. 31 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 105.53s
test result: ok. 64 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.12s
test result: ok. 60 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.23s
test result: ok. 72 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s
test result: ok. 85 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
test result: ok. 64 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.18s
test result: ok. 39 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 92 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 33 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 50 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 57 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 74 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 49 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s
test result: ok. 72 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.13s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s
test result: ok. 93 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.48s
test result: ok. 47 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.26s
test result: ok. 64 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.11s
test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.64s
test result: ok. 27 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.48s
test result: ok. 31 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.00s
test result: ok. 24 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 48.54s
test result: ok. 105 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.13s
test result: ok. 43 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s
test result: ok. 66 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.13s
test result: ok. 62 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.37s
test result: ok. 67 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.41s
test result: ok. 73 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.27s
test result: ok. 76 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s
test result: ok. 95 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s
test result: ok. 195 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 196 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.15s
test result: ok. 161 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.43s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.27s
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.83s
test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.26s
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.73s
test result: ok. 49 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.79s
test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.08s
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 112 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.74s
test result: ok. 128 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.18s
test result: ok. 171 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 38 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
test result: ok. 44 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.95s
test result: ok. 58 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 112 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.25s
test result: ok. 29 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 151 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.63s
test result: ok. 64 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.85s
test result: ok. 146 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 22.54s
exit code of 6: 0
== 7. the build folder is cleared
     Removed 24356 files, 12.5GiB total
exit code of 7: 0
```

The nine results of part 3 are, in this order, `api_stub`, `api_stub_apply`, `api_stub_log`, `api_stub_reload`, `api_stub_runs`, `contracts_attempt_log_stop`, `contracts_run_source_root`, `dashboard_ui` and `skeleton`. Part 6 has 85 result lines, the same number as the check on the Mac, with 4233 passed and 0 failed. It has one count that differs from the Mac: the unit tests of `pero-platform` have 112 on Linux and 115 on macOS. That is the platform module's own tests for each system, which this task does not touch. Every other count matches the Mac run program by program.

## The freeze

- `git diff --exit-code 228982f1f1322a4497fb55b518dd8ec66ee2b4a0 HEAD -- tests/acceptance/tests/api_stub_run_changes/` exits with 0.
- `git diff --name-status origin/main...HEAD -- tests/acceptance/` lists exactly the fifteen files of `tests/acceptance/tests/api_stub_run_changes/` as added (`callers.rs`, `cancel.rs`, `every.rs`, `ids.rs`, `limit.rs`, `main.rs`, `rerun.rs`, `resume.rs`, `seed.rs`, `seeds.rs`, `socket.rs`, `start.rs`, `start_errors.rs`, `support.rs`, `values.rs`) and nothing else. These are the files that `notes.md` lists.

## What was not run, and how the container differs from GitHub

- The dashboard part of `scripts/check.sh` (`bun install`, `bun run check`) did not run on Linux: the container has no bun, and the worktree is mounted read-only. The Rust build in the container embedded the pages that the Mac check had just built. The rest of the check ran there: formatting, linter, and the tests of the whole workspace. `cargo build --workspace` was not run as a separate step, because the linter and the tests build everything.
- No separate linter run for a Linux target from the Mac: the role file does not ask for one, and the linter ran natively on Linux inside the container (part 5, clean).
- The container is not the GitHub host. It runs a `linuxkit` kernel on aarch64 under Docker Desktop, while `ubuntu-latest` is x86_64 on a full kernel with its own Ubuntu release. The image here is `ubuntu:26.04`. Temporary folders were on an ext4 volume, the tests ran as uid 1001 and not as the runner user, and the machine was shared with another session's build. Under that load two targets were slow on Linux (20 tests in 79 s and 31 tests in 105 s), and both passed.
- No daemon was started by hand, and `pero prune` was never started.

## Leftovers

- `pgrep -fl "pero wrapper|pero daemon"` after the runs: no process (exit 1). `ls -d ~/.pero` at the start and at the end: no such directory.
- `target/it1-159/` in the task worktree holds the logs, `nm.txt`, `linux-summary.txt` and the two container scripts. It is ignored by git, and `cargo clean` in the worktree removes it.
- On the volume `pero-linux-target-137`: the folder `/tgt/u159`, empty after `cargo clean`. On the volume `pero-linux-ext4`: the empty folder `/e/it1-159`. Removing either needs `rm`, so both are left.
- The build output of the Mac runs is in `target/` of the worktree, as for the earlier steps.
