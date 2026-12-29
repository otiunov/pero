Verdict: approved

# 131-config-spaces: integration, iteration 1

Run on 2026-12-29 between 01:22 and 01:24 UTC, in the task worktree on the local branch `task/131-config-spaces` at e856b5f. The machine is macOS 27.3 with the pinned toolchain. Every command had a time limit (`timeout`) and none reached it. The outputs are in `target/integration-131-1/` in the worktree.

## Base

`git fetch origin`: `origin/main` is 657cad7, the base of the branch, so main has not moved and nothing was merged. `git status --porcelain` printed nothing before the runs.

## What was run

| Command | Result | Wall time | Log |
| --- | --- | --- | --- |
| `scripts/check.sh` (case 76) | exit 0, "all checks passed"; 40 test binaries, 1016 passed, 0 failed, 0 ignored | 5 s (the build was already in `target/` at this commit; every test ran) | `check.log` |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | exit 0, no warning | under 1 s, cached | `clippy-linux.log` |
| `cargo build --workspace --locked` | exit 0 | under 1 s, cached | `build.log` |
| `git diff --exit-code main -- tests/acceptance/tests/config_main` (case 77) | empty, exit 0 | | `case77-78.log` |
| `git diff --name-only main...HEAD` (case 78) | 28 paths, every one allowed by section 9 of the specification | | `case77-78.log` |
| `git diff main...HEAD -- Cargo.lock` (case 78) | only the line `"jiff",` in the dependency list of `pero-config`; no new `[[package]]` | | `case77-78.log` |
| `cargo tree -p pero-config -e normal --depth 1` (case 78) | `jiff`, `pero-contracts`, `serde`, `thiserror`, `toml` | | `case77-78.log` |
| `cargo tree -p pero-config -e normal`, searched for `tokio` (case 78) | 0 matches | | `case77-78.log` |
| `cargo test -p pero-acceptance --test config_spaces`, 4 times | 72 passed each time (0.07 to 0.08 s) | | `spaces-1.log` to `spaces-4.log` |
| the same with `-- --test-threads=1` | 72 passed (0.23 s) | | `spaces-5-serial.log` |
| `cargo test -p pero-acceptance --test config_main`, 3 times | 62 passed each time | | `main-1.log` to `main-3.log` |
| `cargo test -p pero-config`, 3 times | 31 passed each time, plus 0 doc tests | | `unit-1.log` to `unit-3.log` |
| `cargo test -p pero-acceptance --test skeleton`, 2 times | 43 passed each time | | `skeleton-1.log`, `skeleton-2.log` |
| `config_spaces` and `config_main` in a hostile environment, see below | 72 passed and 62 passed | 1 s each | `hostile-config_spaces.log`, `hostile-config_main.log` |

### Hostile environment

The two test binaries were started directly, from `tests/acceptance/` as cargo does, so that a changed `HOME` could not affect cargo or rustup. Their environment had these extra or changed values:

- `HOME` set to `target/integration-131-1/hostile-home`, an empty folder. It was still empty after the run.
- `PERO_CONFIG=/nonexistent/pero.toml`
- `PERO_DAEMON_SPACES_ROOT=relative/nonsense`, `PERO_DAEMON_APPS_ROOT=/dev/null/apps`, `PERO_DAEMON_DATA_ROOT` set to the empty text, `PERO_DAEMON_SOCKET` set to `/x`, a tab and `y`
- `PERO_DAEMON_TIMEZONE=Mars/Olympus`, `PERO_DAEMON_SCHEDULES_ON=yes`, `PERO_DAEMON_LOG_LEVEL=loud`, `PERO_DAEMON_MAX_STEPS=abc`, `PERO_DAEMON_VARS=x`, `PERO_DAEMON_BOGUS=1`
- `TZ=Pacific/Kiritimati`, `XDG_CONFIG_HOME=/nonexistent`

Result: `config_spaces` 72 passed, 0 failed, and `config_main` 62 passed, 0 failed. The tests do not depend on the process environment.

### Commands with a running daemon

None. As `test-cases.md` says, no case is of kind I: nothing calls `Spaces::load` from the binary before task 300, so the binary cannot exercise this task's behaviour. The skeleton (43 tests) passes and shows the merged parts still work together.

## Freeze

- `git diff --exit-code 32140905e0831bb2e209a85885f0457485da693a HEAD -- tests/acceptance/`: empty, exit 0. Main was not merged, so there is no other difference.
- `git diff --name-status origin/main...HEAD -- tests/acceptance/`: twelve added files, all in `tests/acceptance/tests/config_spaces/`: `file_text.rs`, `file_values.rs`, `files_folder.rs`, `general.rs`, `main.rs`, `main_file.rs`, `parents.rs`, `paths.rs`, `spaces_root.rs`, `support.rs`, `surface.rs` and `values.rs`. This is exactly the list in `notes.md`. No other file under `tests/acceptance/` is changed.

## Failures

None. No command failed.

## Findings

None. The six P3 findings of `code-review-1.md` stay open for the backlog.

## Failure in merged code

None.

## Flaky

None. Every run of every target passed on the first try.

## Not covered: Linux

Everything above ran on macOS only. Nothing of this task has run on Linux; for Linux the code was only linted (`--target x86_64-unknown-linux-gnu`). The first Linux run will be the pull request check, `check (ubuntu-latest)`. These parts could fail there:

- **Cases 34, 39, 40, 62, 63 and 70.** They give `Europe/Berlin` or `America/New_York` to `Spaces::load`, which asks `jiff` and so the zoneinfo database of the runner. Without the `tzdata` package these cases fail with the message of `require_the_zone_database` in `support.rs`.
- **Lines 773 to 786 of `crates/pero-config/src/spaces.rs`**, the second half of unit case 73. It creates a folder whose name is not UTF-8 (`x` and the byte `0xff`). macOS refuses that name, so the test returns at line 771 here. On Linux it runs to the end for the first time. From reading the code:
  - The three roots are given and the socket defaults to `/x/data/pero.sock`, so the load needs neither `HOME` nor a socket variable.
  - The temporary folder does not overlap `/x/data`.
  - With no main file there is no folder of space files.
  So the expected outcome (no space, and one `IgnoredFolder` with `<root>/x\u{fffd}` and `InvalidName`) should hold, but it has not been seen.
- **Kinds of system errors.** The kinds that cases 27, 31 (d) and 57 compare (`NotADirectory` and `NotFound`) are expected to be the same on Linux. So are the named pipe, the socket and the `/dev/null` link of case 79. None of this has been seen on Linux.

## Leftovers

- No process: 30 seconds after the last run, `pgrep -fl "config_spaces-|config_main-|pero_config-"`, `pgrep -fl "pero daemon"` and `pgrep -fl "pero wrapper"` found nothing (each exit 1). No process was signalled.
- No folder in the system temp directory (`$TMPDIR`) comes from these runs. Three folders `.tmpRvxOJy`, `.tmpB5gEsp` and `.tmpUxxlss` are there, but they were made between 01:02 and 01:08 UTC, before the first run of this session at 01:22 UTC. Each holds only a file `s.sock`, which no test of this task makes. They belong to other sessions and were left alone.
- `target/integration-131-1/` in the worktree holds the logs and the empty folder `hostile-home`. It is ignored by git, and `cargo clean` removes it.
- No `rm` was run.
