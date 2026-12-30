Verdict: approved

# 123-wrapper-log-cap: integration 1

Integration tester, iteration 1, in the worktree `.worktrees/123-wrapper-log-cap` on the local branch `task/123-wrapper-log-cap`, head ebfbbfa, clean tree. The branch holds main 462ada2, and main has not moved. Every command had a time limit of at least 30 minutes (the container 150 minutes, inside it 30 minutes a command). Output is in files under `target/it1-123/` (macOS) and `target/it1-123/linux/` (Linux). The order of XC3 was kept on both systems: the three commands that start no process first, then anything that starts a wrapper. The first run of each target that starts a wrapper ran alone.

## Findings

None. No test failed on macOS or on Linux, nothing was flaky, and nothing failed in merged code.

## What ran on macOS

| What | Result | Runs |
| --- | --- | --- |
| Case 70, command 60: `cargo test -p pero-wrapper --lib -- --skip real::`, `--test wrapper_logs_pure`, `--test wrapper_log_cap_pure` | 126, 49 and 22 passed | 1 |
| Case 70, command 61: `cargo test -p pero-wrapper` | 137 passed (and a doc-test line with 0) | 1 |
| Case 70, command 62: `--test wrapper_log_cap` | 7 passed | 1, alone |
| Case 70, command 63: `--test wrapper_logs`, `wrapper_run`, `wrapper_grace_group`, `state_logs`, `skeleton` | 25, 22, 5, 67 and 43 passed | 1 each |
| Case 71: `cargo test -p pero-acceptance --test wrapper_log_cap` ten times in a row | ten times 7 passed, 2.3 to 2.7 s each | 10 |
| Case 72, command 65 | exit 0, no output | 1 |
| Case 73, `scripts/check.sh` | green, “all checks passed”, 95 s. **3 176 tests** passed, the sum of **66** lines `test result: ok. N passed`; no `FAILED`. The same as development 2 and code review 2 (3 176 in 66); main has 3 132 | 1 |
| Skeleton alone and the frozen wrapper targets: `skeleton`, `wrapper_run`, `wrapper_logs`, `wrapper_logs_pure`, `wrapper_grace_group` | 43, 22, 25, 49 and 5 passed each time | 3 each |
| Load, `target/it1-123/load.sh`: six rounds of the test programs of the two new targets run at once; rounds 1 and 5 four copies of `wrapper_log_cap`, round 2 four copies of `wrapper_log_cap_pure`, rounds 3, 4 and 6 four copies of each together (eight programs at once, never more than four of the target that starts processes) | 20 copies of `wrapper_log_cap`, each 7 passed (2.4 to 3.9 s); 16 copies of `wrapper_log_cap_pure`, each 22 passed (14.6 to 15.5 s, against 8.4 s alone), case 20 with its 52 MiB included. The machine had a load average of about 7 from other sessions besides | 36 programs |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | clean, no warning | 1 |
| `cargo build --release -p pero` | built; `target/release/pero` is **5 848 480 bytes** (macOS, arm64) | 1 |

Tests passed on macOS outside the check: 197 (command 60) + 137 + 7 + 162 (command 63) + 70 (case 71) + 432 (three times the five targets) + 140 + 352 (load) = 1 497, in 71 runs of a test program; with the check, 4 673.

The freeze:

- `git diff --exit-code bb90e50 HEAD -- tests/acceptance/`: exit 0, no output.
- `git diff --name-status main...HEAD -- tests/acceptance/`: exactly 14 added files, the 5 of `tests/acceptance/tests/wrapper_log_cap/` (`capped.rs`, `given_up.rs`, `main.rs`, `support.rs`, `uncapped.rs`) and the 9 of `tests/acceptance/tests/wrapper_log_cap_pure/` (`creation.rs`, `failures.rs`, `followers.rs`, `generated.rs`, `main.rs`, `replacement.rs`, `step.rs`, `support.rs`, `under_a_cap.rs`), the files listed in `notes.md`. No other file under `tests/acceptance/` changes.

## What ran on Linux

In a container: `docker run --rm --name pero-linux-123-it1`, image `ubuntu:26.04` (aarch64, kernel 7.0.12-linuxkit, 12 processors), `timeout 9000` inside, the worktree read-only at `/src`, `target/it1-123/linux/` at `/out`, the volumes `pero-linux-target-123` at `/build` (the build folder), `pero-linux-cargo` at `/cargo` (cargo and rustc 1.101.0, the pinned toolchain) and `pero-linux-ext4` at `/e`, and a tmpfs of 2 GiB at `/t`. `build-essential`, `procps` and `util-linux` installed with apt. The tests ran as the ordinary user `pero` (uid 1001) through `runuser`. `TMPDIR` was `/t/it1-123` (tmpfs) or `/e/it1-123` (ext4) for the two new targets, and `/home/pero/tmp` (overlay, inside the container) for the others; never a folder of the Mac. Script: `target/it1-123/linux/run.sh`; log: `target/it1-123/linux/run.log`. The Mac ran no test while the container ran. The container ended by itself with exit 0 and was removed by `--rm`.

| What | TMPDIR | Result | Runs |
| --- | --- | --- | --- |
| `cargo test -p pero-wrapper --lib --locked -- --skip real::` | overlay | 126 passed | 3 |
| `--test wrapper_logs_pure` | overlay | 49 passed | 3 |
| `--test wrapper_log_cap_pure` | tmpfs | 22 passed (7.8 s) | 3 |
| `--test wrapper_log_cap_pure` | ext4 | 22 passed (7.9 to 10.0 s) | 3 |
| `cargo test -p pero-wrapper --locked` (with `real::`) | overlay | 137 passed | 3 |
| `--test wrapper_log_cap` | tmpfs | 7 passed (1.8 s) | 3 |
| `--test wrapper_log_cap` | ext4 | 7 passed (1.8 s) | 3 |
| `--test wrapper_logs` | overlay | 25 passed | 3 |
| `--test wrapper_run` | overlay | 22 passed | 3 |
| `--test wrapper_grace_group` | overlay | 5 passed | 3 |

Tests passed on Linux: 1 266, in 30 runs, none failed. The three test folders were empty at the end.

## Looks for leftovers (XC7, case 64)

`pgrep -fl` for `pero wrapper`, `pero daemon`, `pero_wrapper-`, `wrapper_log_cap`, `wrapper_logs-`, `wrapper_run-`, `wrapper_grace_group-` and `skeleton-`, with `pgrep -P` for every process found, before anything ran, after every command that starts a wrapper, after every load round, 30 seconds after command 63 and after the check, and after the container; inside the container the same looks after every run and 30 seconds after the last.

- Nothing that this session started was ever left, on macOS or in the container.
- Twice the looks found processes of **another worktree**, `.worktrees/230-ops-prune`, which another session was testing at the same time: after the frozen `wrapper_logs` runs seven `…/230-ops-prune/target/debug/pero daemon` (ids 2382, 2403 to 2405, 2409 to 2411), and after load round 1 one `…/230-ops-prune/target/debug/build/pero-wrapper/…/pero_wrapper-ddba39c3befb935e` (id 3322). Their paths are not in this worktree; the next look found none of them. Not a finding of this task; nothing was signalled.

## Flaky

None.

## Failure in merged code

None.

## What did not run

- The behaviour by hand through a daemon (a workflow whose step writes more than the cap): no daemon was started by hand. The cap is reached only through the wrapper, and the real-wrapper cases 30 to 36 run it through the real `pero wrapper` under the harness.
- Linux on x86_64: the container is aarch64, as Docker on this Mac gives it; the x86_64 Linux build was covered by the linter only. The required check on GitHub runs on x86_64 Linux.
- `state_logs` and `skeleton` in the container: not in the list of the main session (both ran on macOS, alone and in the check).

## Leftovers

- Processes: none.
- Containers: none (`pero-linux-123-it1` was removed by `--rm`).
- Volumes: `pero-linux-target-123` (the build of the container, from code review 1, used again here), and the empty folder `/it1-123` in the volume `pero-linux-ext4`. This session may not remove either.
- Files: the scratch folder `target/it1-123/` in this worktree, ignored by git: the outputs above and the scripts `run.sh`, `looks.sh`, `load.sh` and `linux/run.sh`. `target/release/pero` stays. Nothing of it can be removed without `rm`, which this session does not run.
