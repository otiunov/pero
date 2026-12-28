Verdict: approved

# 014-platform: integration tests, iteration 2

Run on 2026-12-28 in the task worktree, on the local branch `task/014-platform` at 2c0e02f (code review 2 approved), with main at 4fe2eb6, which the branch already contains (merge 724d6ee). The working tree was clean. macOS on Apple silicon, the pinned toolchain. Every command ran under `timeout 600`. The logs are in `target/integration-014-2/` of the worktree.

## Before running

`git diff 1b969ce HEAD -- crates/pero-platform tests/acceptance/tests/platform` is empty: the code of the crate and the platform tests are the ones that integration 1 ran, including the double refusal of ids up to 1 in `send_signal` (SG3) that was read then. I ran only the code as committed. I wrote no probe and signalled no process.

## What ran

| # | Command | Result | Log |
| --- | --- | --- | --- |
| 1, case 80 | `scripts/check.sh` | Exit 0, `all checks passed`: dashboard install and check, formatting, clippy, build, tests. Acceptance: `contracts_foundation` 92 passed, `contracts_workflow` 74 passed, `platform` 64 passed (0.33 s). Unit tests: `pero-contracts` 80 passed, `pero-platform` 31 passed. Every other target has 0 tests | `check.log` |
| 2, case 83, W5 | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Exit 0, no warnings | `clippy-linux.log` |
| 3, case 81 | `cargo build --workspace --locked` | Exit 0; the log holds no line with `unused` | `build.log` |
| 4, case 82 | `cargo test -p pero-acceptance --locked --test platform`, ten times in a row | All ten exit 0 with 64 passed, 0 failed. `finished in` per run: 0.33, 0.34, 0.36, 0.33, 0.35, 0.32, 0.34, 0.33, 0.32, 0.35 s. No run was slow, so none was repeated. Afterwards no `sleep 30` or test executable was still running (`ps -A`) | `platform-1.log` to `platform-10.log` |

Lint for x86_64-unknown-linux-gnu: exit 0, no warnings.

As in iteration 1, no Linux test can run on this Mac. The Linux branch is type-checked and linted by case 83 only, and first runs on the GitHub Actions Linux runner when the task is published (the Linux halves of cases 37, 41, 51, 52, 55 and 56 and the real `/proc` behind cases 36 to 40).

## Frozen acceptance tests

- `git diff main...HEAD --stat -- tests/acceptance/` lists exactly the 13 files under “Files to freeze” in `notes.md`: `tests/acceptance/Cargo.toml` (3 lines) and the 12 files of `tests/acceptance/tests/platform/`. No other file under `tests/acceptance/` changed; `git diff main HEAD -- tests/acceptance/tests/contracts_foundation tests/acceptance/tests/contracts_workflow tests/acceptance/src` is empty.
- `git diff --exit-code 22cb969 HEAD -- tests/acceptance/tests/platform/` exits 0.
- `git diff 22cb969 HEAD -- tests/acceptance/Cargo.toml` is not empty: it shows one added line, `jsonschema = { workspace = true }`. That line comes from main (4fe2eb6, task 011) through the merge 724d6ee; against main the file differs only by the three lines of this task (`pero-platform`, `tempfile`, `tokio`). It is not a change by this task and not a finding. The main session may want to record a new freeze commit for `tests/acceptance/Cargo.toml`, because `git diff --exit-code 22cb969 HEAD -- tests/acceptance/Cargo.toml` will now exit 1. Log: `freeze.log`.

## By hand

Nothing could be exercised by hand through the built binary: the task changes only `pero-platform`, no merged part uses it yet, and the end-to-end skeleton does not exist yet (task 020). The failure cases the specification names (SG3, SG5, SG6, PS5 to PS7, AW6 to AW9, FC2, CE3) are covered by the acceptance tests, which all passed.

## Findings

None.

## Flaky

None. All ten runs of the platform tests passed on the first try.

## Failure in merged code

None.

## Leftovers

None. Everything this run wrote is under `target/integration-014-2/`, which is ignored by git and goes with the next `cargo clean`.
