Verdict: approved

# Integration 1 of 202-engine-hooks-notify

Tested: the local branch `task/202-engine-hooks-notify` at `e12fe61` (code review 1 approved), after a local merge of `origin/main` `457c1e9` into it. The merge commit is `204a8d5`. Everything below ran on that merged tree.

## Findings

None. No test failed, on macOS or on Linux, and no run reached its time limit.

## The merge

| Command | Result |
| --- | --- |
| `git fetch origin` | `origin/main` is `457c1e9` (166-cli-wire, #70) |
| `git merge --no-edit origin/main` | Clean, `ort` strategy, one automatic merge of `docs/open-questions.md`; merge commit `204a8d5` |
| `git diff --exit-code a9bc4b4 HEAD -- tests/acceptance/tests/engine_hooks tests/acceptance/tests/engine_hooks_real` | Exit 0: the frozen tests are unchanged since the freeze |
| `git diff --stat origin/main...HEAD` | Under `tests/acceptance/` only the 14 files that `notes.md` lists (the two folders `engine_hooks/` and `engine_hooks_real/`). Otherwise `crates/pero-engine/src/`, the task folder and `docs/open-questions.md` |

The branch now holds main `457c1e9`, and the whole check below ran on that tree.

## macOS (the loop machine)

Free disk before the whole build: 61 GiB, and 59 GiB before the container run. The Mac was shared with other sessions' builds.

| # | Command | Result |
| --- | --- | --- |
| 1 | `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first | 1 passed |
| 2 | `timeout 5400 scripts/check.sh` | `==> all checks passed`, exit 0. Dashboard install and check, formatting, lint and build all passed. **94 test programs, 4548 tests passed, 0 failed, 0 ignored** |
| 3 | In that check: the unit tests of `pero-engine` / `engine_hooks` / `engine_hooks_real` / `engine_core` / `engine_retries` / `engine_core_real` / `engine_retries_real` | 77 / 64 / 3 / 72 / 27 / 8 / 2, all passed |
| 4 | In that check: `api_server` | 48 passed. `time_limits::case_51` passed, so no rerun was needed |
| 5 | In that check: the swap cases 23 and 24 of `platform_walk` | Both passed, 5 of 5 rounds each. Case 23 gave the answer `Changed` 24 times in 100000 calls; case 24 gave it 0 times. No swap case failed or named a wrong answer |
| 6 | `timeout 900 cargo test -p pero-acceptance --locked --test engine_hooks_real --test engine_core_real --test engine_retries_real` (case 46) | 3, 8 and 2 passed |
| 7 | `timeout 900 cargo test -p pero-acceptance --locked --test engine_hooks_real`, 4 more runs | 3 passed each time |
| 8 | `timeout 900 cargo test -p pero-acceptance --locked --test engine_hooks`, 5 runs | 64 passed each time |
| 9 | `timeout 1800 cargo test -p pero-engine --locked --lib` (case 43) | 77 passed |
| 10 | `pgrep -fl "pero wrapper"` after step 6 and after the last run; `pgrep -x pero` at the end | Nothing found, each time |

Counting the check, `engine_hooks` ran 6 times and `engine_hooks_real` 6 times on macOS (5 more runs each after the check), all green.

## Linux (Docker)

One container `pero-linux-it1-202`: `docker run --rm --init`, image `ubuntu:26.04`, kernel `7.0.12-linuxkit aarch64`, 12 processors, `rustc 1.101.0`. The volume `pero-linux-cargo` at `/cargo`, the volume `pero-linux-target-137` at `/tgt` with the build folder `/tgt/u202i/t`, `--tmpfs /t:exec,mode=1777`, the worktree read-only at `/src`. Time limits: 15000 s for the container script, 14000 s for the user part, and one per step (900 s for each rerun of the two new targets).

As root, the script installed `build-essential curl tzdata python3 ca-certificates unzip procps`, made the user `tester` (uid 1001), and copied the sources to `/t/u202i/src` without `target`, the git pointer, `node_modules` and the built pages. Everything else ran as `tester`. The scripts are `target/it1-202/linux/root.sh` and `user.sh`; the log is `target/it1-202/linux/run.log`.

| # | Command | Result |
| --- | --- | --- |
| 1 | `ls -d /home/tester/.pero`, before and after | Not there (exit 2) both times |
| 2 | `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67`, alone and first | 1 passed |
| 3 | Bun 1.5.0 (from `.bun-version`): `bun install --frozen-lockfile`, `bun run check` | Both exit 0; `crates/pero-dashboard/pages/dist/index.html` built before the Rust build |
| 4 | `cargo fmt --all -- --check` | Exit 0 |
| 5 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | Exit 0, no warning |
| 6 | `cargo build --workspace --locked` | Exit 0 |
| 7 | `cargo test --workspace --locked --no-fail-fast` | Exit 0. **94 test programs, 4545 passed, 0 failed, 0 ignored** |
| 8 | In that run: unit tests of `pero-engine` / `engine_hooks` / `engine_hooks_real` / `engine_core` / `engine_retries` / `engine_core_real` / `engine_retries_real` | 77 / 64 / 3 / 72 / 27 / 8 / 2, all passed |
| 9 | In that run: `api_server` | 48 passed, `time_limits::case_51` included |
| 10 | In that run: swap cases 23 and 24 of `platform_walk` | Did not run, by their own rules ("the volume of the temporary folder tells case apart", "no second path to the temporary folder"). The other 25 tests of the target passed |
| 11 | `timeout 900 cargo test -p pero-acceptance --locked --test engine_hooks`, then `... --test engine_hooks_real`, 3 rounds | 64 and 3 passed in every round |
| 12 | Processes named `pero` after each round and at the end | None; at the end only the script's own `docker-init`, `timeout`, `sh` and `ps` |
| 13 | `cargo clean` of `/tgt/u202i/t` | `Removed 24323 files, 12.5GiB total` |

The totals differ by 3 tests between the systems (4548 on macOS, 4545 on Linux): cases of other tasks that run on one system only, as the integrations of 231 and 166 saw. The engine targets and the engine unit tests have the same counts on both systems.

## The command cases of `test-cases.md`

- **43.** Holds: `cargo test -p pero-engine --lib`, 77 passed on macOS (in the check and once more) and on Linux.
- **44.** Holds: `engine_hooks`, 64 passed in every run, 6 on macOS and 4 on Linux.
- **45.** Holds: `engine_core` 72 and `engine_retries` 27 passed on both systems. `git diff --exit-code origin/main...HEAD -- tests/acceptance/tests/engine_core tests/acceptance/tests/engine_core_real tests/acceptance/tests/engine_retries tests/acceptance/tests/engine_retries_real tests/acceptance/src tests/acceptance/Cargo.toml` shows nothing (three dots, as design review 1 F1 asks).
- **46.** Holds: the three real-wrapper targets passed together under `timeout 900` and were never interrupted; `pgrep -fl "pero wrapper"` found nothing afterwards.
- **47.** Holds: `git diff --exit-code origin/main...HEAD -- crates/pero-engine/Cargo.toml Cargo.lock` shows nothing.
- **48.** Holds: `scripts/check.sh` passed on macOS; on Linux every step of it passed, run one by one.

The main cases of `test-cases.md` (1 to 31) are acceptance tests and ran as such. The behaviour of this task is not reachable through the built binary yet (the daemon gets the engine with `with_history` only in task 300, as code review 1 notes under "What only a later task can show"), so nothing was tried by hand through `pero`.

## Flaky

None. No test failed in any run, so nothing was rerun as a possible flake.

## Failure in merged code

None.

## Not run

- `scripts/check.sh` as one script on Linux: its steps ran one by one in the container, as listed above.
- Nothing through the `pero` binary by hand (see the command cases).

## What stays on disk

Nothing of it is tracked; it can only be removed with `rm`, so it stays for the person:

- `target/it1-202/`: the outputs `case67.txt`, `check.txt`, `real-1.txt` to `real-5.txt`, `hooks-1.txt` to `hooks-5.txt`, `unit.txt`, and `linux/root.sh`, `linux/user.sh`, `linux/run.log`.
- The build output of the worktree in `target/`, as the earlier steps left it, now rebuilt for the merged tree.
- In the Docker volume `pero-linux-target-137`: the empty folder `/tgt/u202i`, its build folder cleared by `cargo clean`. The volume `pero-linux-cargo` was used as it was. The sources and Bun lived in the container's tmpfs and home folder and went with it. No container is left.

## The rules of the loop

No slip is known. One merge commit and this report were committed, locally; nothing was pushed and no workflow was started. No `rm`, `kill` or deletion was run, no tracked file but this one was changed, and no `pero` process was started by hand. `~/.pero` did not exist at the start and does not exist at the end. No `pero wrapper` process is left on the Mac.
