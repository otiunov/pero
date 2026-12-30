Verdict: approved

# 220-preflight-layers: integration tests, iteration 1

Run on the local branch `task/220-preflight-layers` at the head 85b9b42, in the task worktree. The branch holds main 18f3b9d (merge 58a6401), so the tree tested is the merged tree. macOS (Darwin 27.3), an ordinary user. Every command ran under a time limit (`perl -e 'alarm shift; exec @ARGV' <s> ...`); the logs are under `target/it1-220/` of the worktree.

## Findings

None. No test failed, nothing was flaky, and no failure came from merged code.

## What ran

| # | Command | Result | Log |
| --- | --- | --- | --- |
| 1 | `scripts/check.sh` on the clean tree | Green, exit 0. Every step passed: dashboard install, dashboard check, formatting, linter, build, tests. **2 992 tests passed, 0 failed, 0 ignored**, in 62 test runs (47 test binaries and 15 doc-test runs) | `check1.log` |
| 2 | `cargo test -p pero-acceptance --locked --test preflight_layers` | 105 passed | `acc1.log` |
| 3 | `cargo test -p pero-acceptance --locked --test skeleton` (the end-to-end skeleton) | 43 passed | `skeleton1.log` |
| 4 | `cargo test -p pero-preflight --locked` | 21 unit tests passed; 0 doc-tests | `unit1.log` |
| 5 | The built test binary of `preflight_layers`, six times in a row, each under a 300 s alarm | 105 passed in each run | `seq1.log` to `seq6.log` |
| 6 | The same binary, four copies at once, three rounds, each copy under a 300 s alarm | 105 passed in all twelve runs | `par1-1.log` to `par3-4.log` |
| 7 | `cargo build --workspace --release --locked` | Builds, exit 0. `target/release/pero` is 5 827 280 bytes | `release.log` |
| 8 | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Clean, exit 0 | `clippy-linux.log` |
| 9 | `git diff --exit-code 05a9446 HEAD -- tests/acceptance/` | Prints nothing: the freeze holds | |
| 10 | `git diff main...HEAD --stat` (local main is 18f3b9d) | Under `tests/acceptance/` only the files listed in `notes.md`, “Files to freeze”: one line of `Cargo.toml` and the 15 new files of `tests/preflight_layers/`. Outside them, `Cargo.lock` (7 lines), the four files of `crates/pero-preflight/src`, its manifest, `docs/open-questions.md` and the task folder | |

### Counts per target in the check

- `preflight_layers` (new): 105 passed.
- `pero-preflight` unit tests (new): 21 passed; its doc-tests: 0.
- `platform_open` (merged code of 135): 27 passed. It did not fail on this macOS run.
- `skeleton`: 43 passed.

Every target ran: each of the 62 runs reported a result line, and every crate of the workspace has its unit-test run in the log. Two lines say that a part of a merged case did not run on macOS, as on main: `config_sources: case 26 did not run: the file system refuses a name that is not UTF-8 (part a, on Macos)` and the same for one unit test of `pero-config`. They are not of this task.

### The cases that change a folder's mode (31, 47, 64)

They ran in every run: no log of the check, of the single run or of the eighteen repeated runs holds a “did not run” line, and the three tests passed each time. They gave their modes back: the system temp directory (`$TMPDIR`) had 343 entries before the repeated runs and 343 after, and `diff` of the two listings is empty. Nothing was removed.

## The cases of `test-cases.md` for the tester

| Case | Kind | Result |
| --- | --- | --- |
| 102 | C | `grep -rnE "std::(process\|env\|net\|thread)\|async fn\|tokio\|read_dir\|File::\|OpenOptions" crates/pero-preflight/src` prints no line at all (exit 1). Passes |
| 105 | C | `cargo tree -p pero-preflight -e normal --depth 1` prints the crate and exactly `pero-config`, `pero-contracts`, `pero-workflow`. Passes |
| 106 | C | `scripts/check.sh` passes (row 1 above) |
| I | I | `test-cases.md` names none: nothing calls these functions from the binary before 221, 222 and 300 |

Beyond the cases, a read-only grep of the crate's code outside its test module finds file system calls only through `fs::metadata` (two places) and `pero_config::resolve_workdir`, and no process start, `unsafe` or `cfg(target_os)`.

## What did not run

- No case by hand through the built binary: `pero` does not depend on `pero-preflight` (`cargo tree -p pero -i pero-preflight` finds no path), so the check cannot be reached through the binary or a daemon. For the same reason the release binary is the same code as on main; its size on main could not be read without a checkout (no release build of main is on this machine), so only this branch's size is given.
- Nothing on Linux beyond the lint for the Linux target. The Linux clippy finished from Cargo's cache in 0.33 s; Cargo replays the stored diagnostics, and none were stored.
- The permission cases as the user id 0, and a network volume.

## Flaky

None. The harness race of `pero_exe()` did not show.

## Leftovers

Nothing in the source tree; the only tracked change is this file. Logs under `target/it1-220/`, ignored by git. `pgrep -fl "preflight_layers|skeleton-|pero wrapper|pero daemon|mkfifo"` finds no process after the runs.
