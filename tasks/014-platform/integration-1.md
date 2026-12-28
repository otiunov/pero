Verdict: approved

# 014-platform: integration tests, iteration 1

Run on 2026-12-28 in the task worktree, on the local branch `task/014-platform` at 3f7d274 (code review 1 approved), with main at 5e4c55b. The working tree was clean. macOS on Apple silicon, the pinned toolchain. The logs of this run are in `target/integration-014-b/` of the worktree.

## Before running

The crate's `send_signal` ends in the system call `kill`, and acceptance case 50 calls it for process 1 and for group 1. Before running anything I read the code on the branch: `send_signal` refuses a target whose id is at most 1 before anything else (`signal::is_protected`), and `sys::kill` refuses again, through `kill_argument`, which gives no number for an id below 2, and through a check that the number is not in -1 to 1. So SG3 holds, and the tests could run as they are. I wrote no probe of my own and signalled no process.

## What ran

| # | Command | Result | Log |
| --- | --- | --- | --- |
| Case 80 | `scripts/check.sh` | Exit 0, `all checks passed`. Dashboard install and check, formatting, clippy, build, tests. Acceptance: `contracts_foundation` 92 passed, `platform` 64 passed. Unit tests: `pero-platform` 31 passed, `pero-contracts` 48 passed. Every other target has 0 tests | `check.log` |
| | `cargo test -p pero-acceptance --test platform`, alone | Exit 0, 64 passed, 0 failed, finished in 0.37 s | `platform-alone.log` |
| Case 81 | `cargo build --workspace --locked 2>&1 \| grep -c "unused"` | Prints `0` | `build.log` |
| Case 82 | `cargo test -p pero-acceptance --test platform`, ten times in a row | All ten exit 0 with 64 passed. `finished in` per run: 0.35, 0.37, 0.35, 0.39, 0.37, 0.36, 0.39, 0.40, 0.37, 0.36 s. No run was slow, so none was repeated. After the runs no `sleep 30` or test helper of mine was still running (`ps -U <uid>`) | `case82-run1.log` to `case82-run10.log` |
| Case 83, W5 | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | See the line below | `linux-lint.log` |
| Freeze | `git diff --exit-code 22cb969 HEAD -- tests/acceptance/` | Exit 0, empty | `freeze.log` |
| Freeze | `git diff main...HEAD --stat` | Under `tests/acceptance/` it changes exactly the 13 files listed under “Files to freeze” in `notes.md`: `Cargo.toml` and the 12 files of `tests/platform/`. No other file under `tests/acceptance/` changed | `diffstat.log` |

Lint for x86_64-unknown-linux-gnu: exit 0, no warnings.

No Linux test can run on this Mac. The Linux branch was only type-checked and linted, by case 83. It first runs on the GitHub Actions Linux runner when the task is published. That covers the Linux halves of cases 37, 41, 51, 52, 55 and 56 and the real `/proc` behind cases 36 to 40, as listed under “What only one system can check” in `test-cases.md`.

## By hand

Nothing here could be exercised by hand through the built binary. The task changes no crate other than `pero-platform`, and no merged part uses it yet. There is also no end-to-end skeleton yet (task 020 builds it). The main cases of `test-cases.md` that can run on this machine are the 64 acceptance tests and the cases of kind C above. The failure cases the specification names (SG3, SG5, SG6, PS5 to PS7, AW6 to AW9, FC2, CE3) are covered by those acceptance tests, and all of them passed.

## Trial merge

Fact from the main session, not my own result: the main session has already done the trial merge next to 011 and 012 itself (the only conflict is in `Cargo.lock`, and it is handled when 011 is merged).

## Findings

None.

## Flaky

None. No test failed in any run.

## Failure in merged code

None. The acceptance tests of the merged task 010 (`contracts_foundation`, 92) and the unit tests of `pero-contracts` (48) pass on this branch.

## The earlier, stopped session

The logs it left in `target/integration-014/` agree with mine: `scripts/check.sh` passed, the Linux lint finished without a warning, the platform target passed alone, and its ten case 82 runs each passed 64 tests in 0.35 to 0.40 s. I did not use them for the verdict.

## Scratch files

- `target/integration-014-b/` in the worktree: the logs of this run. They go with the next `cargo clean`.
- Nothing was written outside `target/`, and nothing was deleted.
