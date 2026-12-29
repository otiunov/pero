Verdict: approved

# Integration 2 of 100-workflow-parse

Tested: the local branch `task/100-workflow-parse` after merging main 3c43189 (131-config-spaces) into 6ee252e, in the task worktree, on macOS (arm64), with the toolchain of `rust-toolchain.toml`. Every command ran under `timeout`, its output went to a file under `target/it2-100/` of the worktree, and none hit its limit. No test failed.

## The merge

`git fetch origin`: `origin/main` is 3c43189. `git merge --no-edit origin/main` merged without a conflict and made the merge commit cfc5783 (parents 6ee252e and 3c43189). Git merged `Cargo.lock` and `docs/open-questions.md` by itself. `git grep` finds no conflict marker in the head. In `docs/open-questions.md` the merge removed no line of this branch (`git diff 6ee252e HEAD` has no removed line), the section `## 100-workflow-parse` stands at line 236, and the section of 131 follows at the end (line 320).

## Freeze checks, on the merged tree

Output in `freeze.log`. Every check reads as the main session expects it to.

| Check | Result |
| --- | --- |
| `git diff --exit-code b67314938359b6e53c42c4201171b488121509ca HEAD -- tests/acceptance/tests/workflow_parse/` | empty, exit 0 |
| `git diff --name-status origin/main...HEAD -- tests/acceptance/` | `M tests/acceptance/Cargo.toml` and `A` for the twelve files of `tests/acceptance/tests/workflow_parse/`, nothing else. The two-dot form lists the same, now that the branch holds main |
| `git diff origin/main -- Cargo.lock` | one added line, `"pero-workflow",`, in the dependency list of `pero-acceptance`, between `"pero-state",` and `"pero-wrapper",` |
| `git diff origin/main -- tests/acceptance/Cargo.toml` | one added line, `pero-workflow = { workspace = true }`, at line 24, under `[dev-dependencies]` (which starts at line 19) |
| `git diff --exit-code ae181a0 HEAD -- crates/pero-workflow` | empty, exit 0 |
| `git diff --stat origin/main HEAD` | 25 files, all within spec section 12: `Cargo.lock`, `crates/pero-workflow/src/{error,lib,read}.rs`, `docs/open-questions.md` (19 lines, the section of this task), the task folder, `tests/acceptance/Cargo.toml` and the twelve files of `workflow_parse` |

## What was run

| # | Command | Result | Output |
| --- | --- | --- | --- |
| 1 | `scripts/check.sh` (06:58:38Z to 06:59:11Z) | exit 0, “all checks passed”: 42 test results, 1,296 passed, 0 failed, 0 ignored. Among them `workflow_parse` 196, `skeleton` 43, `config_spaces` 72, `contracts_foundation` 92, `pero-workflow` unit tests 16 | `check.log`, `check.exit`, `check.start` |
| 2 | `cargo build --workspace --locked` | exit 0; `git status --porcelain` empty afterwards | `build.log`, `build.exit`, `status-after-build.txt` |
| 3 | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | exit 0, no warning | `clippy-linux.log`, `clippy-linux.exit` |
| 4 | `cargo test --locked -p pero-acceptance --test workflow_parse`, three times | 196 passed, 0 failed, each time | `wp-1.log` to `wp-3.log` |
| 5 | `cargo test --locked -p pero-workflow`, three times | 16 passed, 0 failed, each time (and 0 doc tests) | `unit-1.log` to `unit-3.log` |
| 6 | `cargo test --locked -p pero-acceptance --test skeleton` | 43 passed, 0 failed | `skel-1.log` |
| 7 | `cargo build --release -p pero --locked` | exit 0, 9.7 s | `release.log`, `release.exit` |
| 8 | `cargo test --locked -p pero-acceptance --test contracts_foundation case_81` | `workspace::case_81_only_the_platform_crate_may_name_unsafe_code_and_target_os` ok | `case81.log` |

Exit codes of 4 to 6 are in `tests.exit`. Compared with code review 2 (41 test results, 1,212 passed), the check now has one more test binary, `config_spaces` with 72 tests, and 12 more unit tests of `pero-config`: 1,212 + 84 = 1,296. No test binary of this task lost a test.

## Does 131 meet this task

No. Outside `crates/pero-config`, its task folder and `tests/acceptance/tests/config_spaces/`, task 131 changed only two files: one line of `Cargo.lock` (`"jiff",` in the dependency list of `pero-config`, which names `jiff = { workspace = true }` with no feature, so the feature set of the workspace stays the same) and its own section of `docs/open-questions.md`. `git diff --stat 353f3be 3c43189` is empty for the root `Cargo.toml` with the workspace lints, `clippy.toml`, `rust-toolchain.toml`, `scripts/`, `.github/`, `tests/acceptance/Cargo.toml`, the harness `tests/acceptance/src/`, `crates/pero`, `crates/pero-contracts` and `crates/pero-workflow`, so the reader is linted and built as before, and `crates/pero`, which calls `pero_workflow::parse`, is unchanged. `pero-config` does not depend on `serde-saphyr` or `pero-workflow`; the only users of `serde-saphyr` are still `pero-contracts` and `pero-workflow`. For frozen case 81 of 010, `grep -rlE 'unsafe_code|target_os' crates/*/src` finds nothing outside `crates/pero-platform/`, and the case passes alone (run 8) and inside the check. The manifest `tests/acceptance/Cargo.toml` is shared, but 131 did not change it, and the line of this task merged without a conflict.

## Findings

None in this iteration. The P3 finding of integration 1 (no blank line before the heading after the section of this task in `docs/open-questions.md`) is unchanged; the ten P3 findings of code review 1 stay in the backlog.

## Flaky

None. Every run passed the first time.

## Failure in merged code

None.

## Not verified

Nothing ran on Linux; only the linter ran for the target `x86_64-unknown-linux-gnu`. The first Linux run is the pull request check `check (ubuntu-latest)`. The Linux risks named in integration 1 are the same.

## Leftovers

No run hit its time limit. After the last run, `pgrep -fl pero` found no process of this worktree; the matches belonged to other sessions in other worktrees, and I left them alone. I sent no signal.

Scratch files, ignored by git, all directly in `/Users/otiun/Projects/20k_experiment/pero/.worktrees/100-workflow-parse/target/it2-100/`: `freeze.log`, `check.log`, `check.exit`, `check.start`, `build.log`, `build.exit`, `status-after-build.txt`, `clippy-linux.log`, `clippy-linux.exit`, `wp-1.log`, `wp-2.log`, `wp-3.log`, `unit-1.log`, `unit-2.log`, `unit-3.log`, `skel-1.log`, `tests.exit`, `release.log`, `release.exit`, `release.start`, `case81.log`. The folder goes with `cargo clean` in the worktree or with the worktree. The release build is in `target/release/`. Nothing needs `rm`.
