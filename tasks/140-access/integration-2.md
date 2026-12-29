Verdict: approved

# 140-access: integration tests, iteration 2

Run on macOS (Darwin, user id 502), in the task worktree, on the local branch `task/140-access` at 35820f9, tree clean. This round checks that the task still integrates after main ffcec34 (132-config-secrets) was merged into the branch (merge commit 94f100f). Every command ran under a time limit, long output went to `target/it2-140/`, and no run reached its limit.

## Findings

None. No test failed, and nothing was flaky.

## The branch and main

- `git fetch -q origin`: exit code 0. `origin/main` is ffcec34.
- `git merge-base --is-ancestor origin/main HEAD`: exit code 0. Main ffcec34 is in the branch and has not moved since, so no merge was made and nothing conflicted.
- `git diff --quiet 25d878e HEAD -- crates/pero-access`: exit code 0. The crate is the one that iteration 1 tested, so its probe was not rebuilt.

## What was run

| # | Command | Result |
| --- | --- | --- |
| 1 | `scripts/check.sh` | Exit code 0, “==> all checks passed”. 46 result lines: 1 640 passed, 0 failed, 0 ignored. That is 1 572 of main, 12 unit tests of `pero-access` and 56 of the target `access` (`check.log`). The log has no `Compiling` or `Checking` line: Cargo found the existing build of this tree up to date, and the tests themselves ran |
| 2 | `cargo build --workspace --locked` | Exit code 0 (`build.log`) |
| 2 | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Exit code 0, no warning (`clippy-linux.log`) |
| 3 | `cargo test -p pero-acceptance --locked --test access` | 56 passed (`test-access.log`) |
| 3 | `cargo test -p pero-acceptance --locked --test config_secrets` | 64 passed, the tests that came with main (`test-config_secrets.log`) |
| 3 | `cargo test -p pero-acceptance --locked --test skeleton` | 43 passed (`test-skeleton.log`) |
| 4 | The built binary of `access` (`target/debug/build/pero-acceptance/4ec426dfd495e2b8/out/access-4ec426dfd495e2b8`) five times, each under `perl -e 'alarm shift; exec @ARGV' 300` | 5 of 5 passed, 56 tests each, 0.01 to 0.02 s a run (`repeat-access.log`) |
| 4 | The built unit test binary of `pero-access` (`target/debug/build/pero-access/704de4bce70a1c7e/out/pero_access-704de4bce70a1c7e`) ten times, each under an alarm of 300 s | 10 of 10 passed, 12 tests each, 0.00 s a run (`repeat-unit.log`) |
| I 24–26 | `cargo test -p pero-acceptance --locked --test access real_system -- --nocapture` | 3 passed: `case_24_…`, `case_25_…`, `case_26_…` (`kind-i.log`). They also ran in rows 1, 3 and 4 |
| C 57 | `scripts/check.sh` | Exit code 0 (row 1) |
| C 58 | `cargo tree -p pero-access --edges normal --depth 1 --locked` | Four lines: `pero-contracts`, `pero-platform`, `thiserror v2.0.24`, `tokio v1.55.1` (`case-58.log`) |
| C 59 | `grep -l 'pero-access' crates/*/Cargo.toml tests/acceptance/Cargo.toml` | `crates/pero-access/Cargo.toml` and `tests/acceptance/Cargo.toml` only |
| C 60 | `git diff --stat origin/main...HEAD`, `git diff origin/main...HEAD -- Cargo.lock` | 33 files, 6 288 lines added, none removed. Outside `crates/pero-access/`, `tasks/140-access/` and `tests/acceptance/tests/access/` only `Cargo.lock`, `docs/open-questions.md` and `tests/acceptance/Cargo.toml`, all paths of spec section 13. `Cargo.lock`: `"pero-access",` added in the entry of `pero-acceptance` and the list `pero-contracts`, `pero-platform`, `thiserror`, `tokio` in the entry of `pero-access`; nothing else. With main's `"log",` now in that entry, the line stands between `"log",` and `"pero-api",`, not right after `"jsonschema",`. That is the order the last sentence of spec section 13 asks for when both tasks add a line there, and code review 3 confirmed it is the order Cargo writes. Not a finding |
| C 61 | `grep -rnE 'unsafe\|cfg\(target_os\|libc::\|log::\|println!\|eprintln!\|dbg!\|thread::spawn\|tokio::time\|SystemTime\|Instant\|std::fs\|std::env\|std::net\|std::process' crates/pero-access/src` | No line (grep exit code 1) |
| C 62 | `cargo clippy -p pero-access --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Exit code 0, no warning (`case-62.log`) |
| C 66 | `cargo clippy -p pero-acceptance --test access --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Exit code 0, no warning (`case-66.log`) |
| C 63 | The built binary of `access` twenty more times in a row, each under an alarm of 300 s | 20 of 20 passed, 56 tests each (`case-63.log`) |
| 6 | `git diff --exit-code 8af5a85e9bec2097890a5268380aac86bffb815c HEAD -- tests/acceptance/tests/access/` | Empty, exit code 0 |
| 6 | `git diff --name-status origin/main...HEAD -- tests/acceptance/` | `M tests/acceptance/Cargo.toml`, and `A` for the 13 files of `tests/acceptance/tests/access/` (`answers.rs`, `check_all.rs`, `check_space.rs`, `command.rs`, `identity.rs`, `kept.rs`, `main.rs`, `mapping.rs`, `real_system.rs`, `support.rs`, `surface.rs`, `waiting.rs`, `who.rs`). Nothing else. These are the files that `notes.md` lists |
| 6 | `git diff origin/main -- tests/acceptance/Cargo.toml` | One added line, `pero-access = { workspace = true }`, between `log` and `pero-config`; nothing else |

After the runs, `pgrep -fl 'pero_access-|access-4ec426df'`, narrowed to this worktree, found no process.

## Flaky

None.

## Failure in merged code

None. The 64 tests of `config_secrets` and the 43 tests of `skeleton` pass on the merged tree.

## Not run

- The integration probe of iteration 1: `crates/pero-access` has not changed since (see above), and the main session said it need not be rebuilt.
- A build from nothing in a scratch target folder: the check, the build and the linter were answered from the existing build of this tree, which Cargo's fingerprints found up to date. Code review 3 made a build from nothing of this same tree, and it passed.
- Linux: nothing of this task has run there yet. The linter passes for `x86_64-unknown-linux-gnu`. The check of the pull request will be the first Linux run.
- As the user id 0, and with a directory service: neither is possible on this machine.

## Left behind

No `rm` was run and nothing was deleted in any other way. No signal was sent, nothing was pushed, and no process is left. Under `/Users/otiun/Projects/20k_experiment/pero/.worktrees/140-access/target/it2-140/`, which git ignores and `cargo clean` removes: `check.log`, `check.start`, `check.end`, `check.exit`, `build.log`, `clippy-linux.log`, `test-access.log`, `test-config_secrets.log`, `test-skeleton.log`, `kind-i.log`, `repeat-access.log`, `repeat-unit.log`, `case-58.log`, `case-62.log`, `case-63.log`, `case-66.log`.
