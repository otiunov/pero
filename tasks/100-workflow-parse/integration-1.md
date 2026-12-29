Verdict: approved

# Integration 1 of 100-workflow-parse

Tested: the local branch `task/100-workflow-parse` at 80d058d, which holds main 657cad7, in the task worktree, on macOS (arm64), with the toolchain of `rust-toolchain.toml` (rustc 1.101.0). Every command ran with a time limit (`timeout`), and its full output is under `target/integration-100-1/` of the worktree. No run hit its limit, and no test failed.

## Main

`git fetch origin`: origin/main is still 657cad7, so nothing was merged. `git status --porcelain` was empty before the runs and after them.

## What was run

| # | Command | Result | Time (wall) | Output |
| --- | --- | --- | --- | --- |
| 1 | `scripts/check.sh` | exit 0, “all checks passed”: dashboard install and check, `cargo fmt --check`, clippy `-D warnings`, `cargo build --locked`, `cargo test --workspace --locked`; 40 test results, 1,143 passed, 0 failed, 0 ignored. Among them `workflow_parse` 196, `skeleton` 43, `contracts_workflow` 74, `pero-workflow` unit tests 16 | 6.5 s (the build was up to date) | `check.log` |
| 2 | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | exit 0, no warning | 0.3 s (up to date) | `clippy-linux.log` |
| 3 | `cargo build --workspace --locked` | exit 0 | 0.2 s (up to date) | `build.log` |
| 4 | `cargo test --locked -p pero-acceptance --test workflow_parse`, four times | 196 passed, 0 failed, each time | 1.9 s each | `wp-1.log` to `wp-4.log` |
| 5 | the same with `-- --test-threads=1` | 196 passed, 0 failed | 3.0 s | `wp-5-single.log` |
| 6 | `cargo test --locked -p pero-workflow`, three times | 16 passed, 0 failed, each time | 0.1 to 0.2 s | `unit-1.log` to `unit-3.log` |
| 7 | `cargo test --locked -p pero-acceptance --test skeleton`, three times | 43 passed, 0 failed, each time | 3.6, 3.6, 0.6 s | `skel-1.log` to `skel-3.log` |
| 8 | `cargo test --locked -p pero-acceptance --test contracts_workflow` | 74 passed, 0 failed | 1.6 s | `cw.log` |
| 9 | `cargo test --locked -p pero-acceptance --test workflow_parse --release` | 196 passed, 0 failed | 24.2 s with the release build | `wp-release.log` |
| 10 | `cargo test --locked -p pero-workflow --release` | 16 passed, 0 failed | 9.8 s with the release build | `unit-release.log` |

Case 198 of `test-cases.md` (kind I, S1 and S2): row 1 is green, the 43 skeleton tests pass, `crates/pero` builds and its 19 unit tests pass, and `git diff main...HEAD -- crates/pero` is empty.

Code review 1, finding 10 (the stack differs between debug and release): both builds pass all 196 acceptance tests and all 16 unit tests on the default test threads. No frozen test nests a key deeply, so these runs do not exercise the 1 MiB debug-build case that the finding describes. Cases 84 to 86 (255 and 300 levels of flow and block nesting) pass in both builds.

## End to end through the binary

I added nothing beyond the skeleton tests, and I started no `pero` process myself. Through the acceptance harness, the 43 skeleton tests start the real daemon. That daemon reads its workflow with `pero_workflow::parse` (`crates/pero/src/backend.rs:160`). It runs the workflow `hello` and refuses the workflow `bad`, which has the unknown field `color` (`tests/acceptance/tests/skeleton/protocol.rs:181`). Both paths pass with the new reader in all three runs and in `scripts/check.sh`.

## Freeze

Output in `freeze.log`.

- `git diff --exit-code b67314938359b6e53c42c4201171b488121509ca HEAD -- tests/acceptance/tests/workflow_parse/`: empty, exit 0.
- `git diff b67314938359b6e53c42c4201171b488121509ca HEAD -- tests/acceptance/Cargo.toml Cargo.lock`: empty. No merge of main took place.
- `git diff --name-status origin/main...HEAD -- tests/acceptance/`: `M tests/acceptance/Cargo.toml` and `A` for the 12 files of `tests/acceptance/tests/workflow_parse/`, nothing else. Compared with main, the only change in `tests/acceptance/Cargo.toml` is the line `pero-workflow = { workspace = true }`, and the only change in `Cargo.lock` is the line `"pero-workflow",` of `pero-acceptance`, as spec section 8 says.
- `git diff --stat main...HEAD`: all files stay within spec section 12: `crates/pero-workflow/src/{error,lib,read}.rs`, `tasks/100-workflow-parse/**`, the section `## 100-workflow-parse` of `docs/open-questions.md`, and the acceptance files and lines above.

## Findings

No P0, P1 or P2 finding.

1. **P3. The new section of `docs/open-questions.md` leaves no blank line before the next heading.** Line 254 (`- **For the person:** …`) is followed directly by line 255, `## 130-config-main`. The heading still renders, but the file elsewhere separates sections by a blank line. Reference: spec section 12 (this task owns only its own section of the file), so whoever next edits the file can fix it.

## Flaky

None. Every run passed the first time.

## Failure in merged code

None.

## Leftovers

At 22:43:41Z, 30 seconds after the last run, nothing was left running. `pgrep -fl "pero daemon"`, `pgrep -fl "pero wrapper"` and `pgrep -fl "workflow_parse-|pero_workflow-|skeleton-|contracts_workflow-"` found nothing. No `.tmp*` folder newer than the start of the runs exists in `$TMPDIR` or in `/tmp`. The outputs of the runs are under `target/integration-100-1/`, which git ignores and `cargo clean` removes. The release build output is in `target/release/`. Nothing needs `rm`.

## Not verified: Linux

Everything above ran on macOS only. For Linux, only the linter ran, for the target `x86_64-unknown-linux-gnu`. The first Linux run will be the pull request check `check (ubuntu-latest)`. What it could break:

- **The stack in a debug build** (code review 1, finding 10). On macOS arm64, a key nested 254 deep needs 1,024 to 1,152 KiB of stack in debug. Debug frames on x86_64 can be larger. Test threads get 2 MiB on both systems, and no frozen test holds such a file, so the risk is low. The deep-nesting cases 84 to 86 are the ones to watch if anything fails.
- **Different output text.** The `Debug` escaping that the message rule Q rests on comes from the pinned toolchain, and the libraries come from `Cargo.lock` (`serde-saphyr` 3.2.0, `granit-parser` 3.1.1). Both are the same on Linux, so I expect identical texts. The reader has no `cfg`, no file, no clock and no thread.
- **The skeleton tests**, which start a real daemon and wrapper. They already pass on Linux on main, and this task does not change `crates/pero`.
