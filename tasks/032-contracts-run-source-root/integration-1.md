Verdict: approved

# 032-contracts-run-source-root: integration 1

Tested: the task branch at `c2ca2ae` (code head `2063a48`) on main `40cd2fb`, equal to `origin/main`. Everything ran in the task worktree; outputs are in `target/it1-032/` and the Linux outputs in `target/it1-032/out/`.

## Findings

None. Nothing failed, nothing was flaky, and no failure in merged code was seen.

## What ran on macOS (macOS 27, this machine)

| Step | Command | Output | Result |
| --- | --- | --- | --- |
| 1 | `ls -d ~/.pero` | | No such folder |
| 2 | `df -h /System/Volumes/Data` | | 92 GiB free |
| 3 | `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first | `case67-mac.out` | 1 passed, 0 failed, 46 filtered out |
| 4 | `scripts/check.sh`, whole | `check-mac.out` | Exit 0, “all checks passed”. 106 test result lines: 3 965 passed, 0 failed, 0 ignored, the count the developer and the code reviewer gave |
| 5 | `cargo test -p pero-acceptance --locked --test contracts_run_source_root --test contracts_state --test skeleton --test state_runs`, three times | `rerun-1.out`, `rerun-2.out`, `rerun-3.out` | Exit 0 each time: 33, 50, 43 and 76 passed, 0 failed, 0 ignored, in each round |
| 6 | `git diff --exit-code 386978b HEAD -- tests/acceptance/` | | Exit 0: the frozen acceptance tests are unchanged |
| 7 | `git diff --name-status origin/main...HEAD -- tests/acceptance/` | | 21 files: the 12 added files of `tests/acceptance/tests/contracts_run_source_root/` and the 9 modified files that `notes.md` lists (`contracts_state/examples.rs`, `skeleton/harness.rs`, and `support.rs` of `state_runs`, `state_logs`, `state_prune`, `state_history`, `state_commands`, `ops_prune`, `ops_wire_prune`). No other file under `tests/acceptance/` |

## What ran on Linux (one Docker container)

`docker run --rm --name pero-linux-it1-032`, image `ubuntu:26.04` (kernel 7.0.12-linuxkit, 12 processors), toolchain 1.101.0 from the volume `pero-linux-cargo`, build in `/tgt/032` of the volume `pero-linux-target`, the worktree mounted read-only, the test temporary folder on a tmpfs, the tests run as the ordinary user `pero` (uid 1001) under `timeout`. Script: `target/it1-032/run-linux.sh`. `df -h /System/Volumes/Data` just before: 90 GiB free. The container ran from 13:56:41 to 14:00:31 UTC and ended by itself with exit 0.

| Step | Command | Output | Result |
| --- | --- | --- | --- |
| 1 | `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67`, alone and first | `l-01-guard.log` | 1 passed, 0 failed, 46 filtered out |
| 2 | `cargo fmt --all -- --check` | `l-02-fmt.log` | Exit 0, no output |
| 3 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | `l-03-clippy.log` | Exit 0, no warning |
| 4 | `cargo test --workspace --locked --no-fail-fast` | `l-04-test.log` | Exit 0. 106 test result lines: 3 959 passed, 0 failed, 0 ignored, the expected Linux count (six fewer unit tests of `pero-platform` than on macOS). `contracts_run_source_root` 33, `contracts_state` 50, `skeleton` 43, `state_runs` 76 |

The script's error search over `l-04-test.log` printed six lines; all are passing test names of the form `error::tests::… ... ok` that match the pattern `error:`, not errors.

## By hand

Nothing. The task adds an optional member of the run context that no build of `pero` sets until 300-assembly is merged (statements M6 and K2 of the specification), so the binary shows no behaviour of this task. The behaviour through the store (P1 to P3) is covered by the cases 30 to 33 of the acceptance target, which passed on both systems.

## What did not run

- The dashboard build on Linux: it is part of `scripts/check.sh`, which ran whole on macOS only; on Linux the three Rust commands above ran.
- No GitHub workflow was started.
- No swap test of `config_links` failed, so the rule for task 137 and 139 did not come into play.

## End state

- `ls -d ~/.pero` at the start and at the end: no such folder.
- `pgrep -fl "pero daemon|pero wrapper"` at the end: no process.
- No container of this session is left running.

## Leftovers

Inside the git-ignored `target/` of the worktree: `target/it1-032/` (the outputs above and `run-linux.sh`) and the build output of the check. In the Docker volume `pero-linux-target`: the build folder `/tgt/032`. Nothing was written elsewhere.
