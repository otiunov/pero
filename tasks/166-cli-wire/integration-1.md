Verdict: approved

# 166-cli-wire: integration 1

Tested: the local branch `task/166-cli-wire` at `95cb300` (code review 1 approved), which holds main `d9a292e`, the current main. I tested the branch as it is and merged nothing.

Nothing failed, on macOS or on Linux. No test was flaky in these runs, and no swap case named an answer beyond the ones it allows.

## Findings

None. No P0, P1, P2 or P3 finding. The four P3 findings of code review 1 stand as they were. This step adds nothing to them.

## The freeze

| Check | Result |
| --- | --- |
| `git diff --exit-code 3ddb371 HEAD -- tests/acceptance` | exit 0, empty |
| `git diff --stat origin/main...HEAD -- tests/acceptance` | only `tests/acceptance/src/lib.rs` (2 added lines), `tests/acceptance/src/piped.rs` (new) and the 8 new files of `tests/acceptance/tests/cli_wire/`. These are the files that `notes.md` lists (section "Acceptance tests", table "The files"), and nothing else |
| `git diff origin/main...HEAD -- tests/acceptance/src/lib.rs` | exactly `mod piped;` and `pub use piped::{run_closed_stdout, run_piped};` (PH6) |
| `git diff --exit-code main -- tests/acceptance/tests/skeleton tests/acceptance/tests/api_server tests/acceptance/tests/cli tests/acceptance/tests/ops_wire_prune tests/acceptance/tests/ops_system_space` (case 44) | exit 0, empty |
| `git grep -n -E 'pero_exe\|get_program\|get_envs\|current_exe' -- tests/acceptance/tests/cli_wire` (case 42) | nothing found |

Outside `tests/acceptance/`, the branch changes `crates/pero/src/main.rs`, `crates/pero/src/tests.rs`, `docs/open-questions.md` (the section of the design) and the files of `tasks/166-cli-wire/`. That matches WK1 and section 9 of the specification.

## macOS (this machine, macOS 27.3, arm64, the pinned toolchain)

| Command | Result |
| --- | --- |
| `ls -d ~/.pero` | the folder does not exist (at the start and at the end) |
| `df -h /System/Volumes/Data` | 67 GiB free at the start and before the container run |
| `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67`, alone and first | 1 passed |
| `scripts/check.sh` | exit 0, ends with `==> all checks passed`. The dashboard, formatting, linter and build steps were all green. 92 test programs (78 `Running`, 14 `Doc-tests`), 92 `test result` lines, **4463 passed, 0 failed, 0 ignored** |
| the same run: unit tests of `pero` / harness unit tests / `cli_wire` | 40 / 13 / 27, all passed |
| the same run: `skeleton`, `ops_wire_prune`, `api_server`, `cli`, `ops_system_space` | 42, 47, 48, 54, 41, all passed |
| the same run: swap cases 23 and 24 of `platform_walk` | case 23: 5 of 5 rounds passed, 0 times `Changed`. Case 24: 5 of 5 rounds passed, 0 times `Changed` |
| `cargo test -p pero-acceptance --locked --test cli_wire`, 4 runs | 27 passed, 0 failed, each time |
| the same with `-- --test-threads=1` | 27 passed, 0 failed |
| `cargo test -p pero-acceptance --locked --lib` (harness unit tests, cases 28 to 30 among them) | 13 passed, 0 failed |
| `cargo test -p pero --locked` (unit cases 31 to 37 among them) | 40 passed, 0 failed |
| `cargo test -p pero-acceptance --locked --test skeleton --test ops_wire_prune --test api_server --test cli --test ops_system_space` | 42, 47, 48, 54, 41, all passed |

Counting the check, `cli_wire` ran six times on macOS, once of them single-threaded: 27 of 27 every time.

## Linux (Docker, `ubuntu:26.04`, aarch64, kernel 7.0.12-linuxkit, 12 processors, rustc 1.101.0)

Container `pero-linux-it1-166`, started with `docker run --rm --init`. It had:

- the volume `pero-linux-cargo` at `/cargo`
- the volume `pero-linux-target-137` at `/tgt`, with the build folder `/tgt/u166i/t`
- `--tmpfs /t:exec,mode=1777`
- the worktree, read-only, at `/src`
- a time limit of 7200 s for the whole script and one for each step

As root, the script installed `build-essential curl tzdata python3 ca-certificates unzip procps` and made the user `pero` (uid 1001). It then copied the sources to `/t/u166i/src`, leaving out `target`, `.git`, `node_modules` and the built pages. Everything else ran as `pero` through `runuser`.

Bun 1.5.0, the version in `crates/pero-dashboard/ui/.bun-version`, ran `bun install --frozen-lockfile` and `bun run check` as `scripts/check.sh` does. Both exited 0, and `crates/pero-dashboard/pages/dist/index.html` was built before the Rust build.

The scripts are `target/it1-166/linux/root.sh` and `user.sh`, and the log is `target/it1-166/linux/run.log`.

| Command | Result |
| --- | --- |
| `ls -d /home/pero/.pero` before and after | not there (exit 2) both times |
| `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67`, alone and first | 1 passed |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0, no warning |
| `cargo test --workspace --locked --no-fail-fast` | exit 0. 92 test programs, 92 `test result` lines, **4460 passed, 0 failed, 0 ignored** |
| the same run: unit tests of `pero` / harness unit tests / `cli_wire` | 40 / 13 / 27, all passed |
| the same run: `skeleton`, `ops_wire_prune`, `api_server`, `cli`, `ops_system_space` | 42, 47, 48, 54, 41, all passed. `api_server` case 51 passed, so no rerun was needed |
| the same run: swap cases 23 and 24 of `platform_walk` | did not run, by their own rules: "the volume of the temporary folder tells case apart" and "no second path to the temporary folder". No other swap case failed or named an answer |
| `cargo test -p pero-acceptance --locked --test cli_wire`, 2 runs | 27 passed, 0 failed, each time |
| the same with `-- --test-threads=1` | 27 passed, 0 failed |
| processes of `pero` at the end | only the script's own `timeout`, `bash` and `ps` |
| `cargo clean` of `/tgt/u166i/t` | `Removed 23050 files, 11.7GiB total` |

The totals differ by 3 tests: 4463 on macOS and 4460 on Linux. The 3 are cases of other tasks that run on one system only. The integration of 231 saw the same difference. The target, the harness unit tests and the unit tests of this task have the same counts on both systems.

## Command cases of the integration tester

- **44.** Holds. Case 67 ran alone and first and passed. Then `skeleton` 42, `api_server` 48, `cli` 54, `ops_wire_prune` 47 and the fifth target `ops_system_space` 41 all passed, on macOS and on Linux. The diff of the frozen targets against main is empty.
- **46.** Green. Case 67 ran alone, then `scripts/check.sh` ended with "all checks passed" (4463 passed, 0 failed, 0 ignored).

## Failures

None.

## Flaky

None seen.

## Failure in merged code

None.

## Not run, and what only task 300 can show

- I started no `pero` process by hand, following the brief. The tests started every process, through `Sandbox`, `run_piped` or `run_closed_stdout`. The behaviour through the built binary (help, wrong usage, exit codes, the error line, pipes, a real `pero daemon`) is what `cli_wire` exercises. It ran 9 times in all, 27 of 27 each time.
- `scripts/check.sh` itself did not run on Linux. Its steps did, one by one: the dashboard (Bun), clippy, and the workspace build and tests. The formatter ran on macOS only. On Linux the target was built by `cargo test`, and `cargo build --workspace` was not run on its own.
- The seeded faults of command cases 47 to 50 belong to the code reviewer and were not repeated.
- A terminal as standard output (SO1) and the log levels `debug` and `trace` were not exercised.
- What only 300 can show is the list in section 8 of the specification, unchanged:
  1. Whether a real daemon names `pero_api::cli::VERSION`.
  2. `pero status` against a real daemon: the order of the spaces, pools in two spaces, levels and modes.
  3. An administrator's reload that changes nothing.
  4. The real answers of the four, and the code 1 of a reload that the real gate rejects.
  5. `--config` and `PERO_CONFIG` with the client commands (unit case 33 changes).
  6. Access through the real check.
  7. The standard error at `debug` and `trace`.
  8. Whether a closed pipe ends quietly (case 26).
- Also beyond the list, as the specification says: the raw records of the daemon's log, and a caller who is not the daemon's user, which needs a second account and stays with the person.

## Rules

- No command was refused. No push, no pull request, no GitHub workflow, no `rm`, no process stopped.
- No `pero` process of this step is left on the Mac (`pgrep -x pero` found none). The container removed itself (`docker ps -a` shows nothing of it).

## Left behind

- Under `target/it1-166/` in the worktree, which git ignores. Only `rm` removes them:
  - `case67.log`, `check.log`
  - `cli-wire-1.log` to `cli-wire-4.log`, `cli-wire-5-serial.log`
  - `harness-lib.log`, `pero-unit.log`, `frozen-five.log`
  - `linux/root.sh`, `linux/user.sh`, `linux/run.log`
- The worktree's own `target/debug/` holds the build of the check. It was not cleared, because the publish step uses it.
- In the Docker volume `pero-linux-target-137`, the folder `/tgt/u166i` is left, with its build folder `/tgt/u166i/t` cleared by `cargo clean`. The volume `pero-linux-cargo` was used as it was. The Bun install and the copy of the sources lived in the container's home folder and tmpfs and went with the container.
