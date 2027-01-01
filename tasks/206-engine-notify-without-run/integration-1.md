Verdict: approved

# 206-engine-notify-without-run: integration tests, iteration 1

Tested head: `0b5a633` on the local task branch. `git fetch origin` showed `origin/main` still at `1133b0d`. That commit is already merged into the branch (`6fa3b6c`), so nothing was merged.

## Findings

None. Every command below passed on macOS and on Linux. No test failed, so no test needed a rerun and none is flaky. No failure comes from merged code.

## The order of running (TN9, ruling part C, command case 48)

On both systems the order was the same:

1. `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first.
2. `cargo test -p pero-engine --lib`, then `cargo test -p pero-acceptance --test engine_notice`. Both were green at their first run.
3. Only after that, anything that starts a real wrapper, including the whole check.

Each real-wrapper run had a limit of at least ten minutes (900 s on the Mac and in the container) and none was interrupted. After every such run, `pgrep -fl "pero wrapper"` found nothing.

## macOS (the worktree, `--locked`, each command under `timeout`)

| Command | Result | Output file under `target/it1-206/` |
| --- | --- | --- |
| `ops_wire_prune case_67`, alone | 1 passed | `mac-01-case67.log` |
| `cargo test -p pero-engine --lib` | 124 passed | `mac-02-engine-lib.log` |
| `--test engine_notice` | 56 passed | `mac-03-notice-1.log` |
| `--test engine_notice_real --test engine_core_real --test engine_retries_real --test engine_hooks_real --test engine_adopt_real` (limit 900 s) | 2, 8, 2, 3, 3 passed | `mac-04-real-1.log` |
| `scripts/check.sh` (limit 2700 s) | exit 0, "all checks passed"; 101 test programs, 4919 passed, 0 failed, 0 ignored | `mac-05-check.log` |
| `engine_notice`, 5 more runs | 56 passed each time | `mac-06-notice-2.log` to `-6.log` |
| the five real targets again, once | 3, 8, 3, 2, 2 passed | `mac-07-real-2.log` |
| `engine_notice_real`, 2 more runs alone | 2 passed each time | `mac-07-real-3.log`, `-4.log` |
| `engine_core`, `engine_retries`, `engine_hooks`, `engine_adopt`, `engine_check` | 72, 27, 64, 117, 48 passed | `mac-08-older.log` |

Totals on the Mac, counting the runs inside the whole check:

- `engine_notice` ran 7 times and passed 7 times (56 of 56 each).
- `engine_notice_real` ran 5 times and passed 5 times (2 of 2 each).

The repeats ran from the script `mac-repeat.sh`, and its summary is in `mac-repeat.log`.

## Linux (container, `ubuntu:26.04`, kernel `7.0.12-linuxkit` aarch64, 12 processors, `rustc 1.101.0`, Bun 1.5.0)

Setup:

- The container was `docker run --rm --init --name pero-linux-it1-206 --memory 10g`, with the volumes `pero-linux-cargo` at `/cargo` and `pero-linux-target-137` at `/tgt`, `--tmpfs /t:exec,mode=1777`, and the worktree read-only at `/src`. The whole `docker run` was under `timeout 7200`.
- Root installed `build-essential curl tzdata python3 unzip procps` and created the user `tester` (1001). Everything else ran as that user.
- `scripts/check.sh` writes the dashboard files, so the source was copied with `tar` to `/t/src` in the tmpfs. The Mac `target`, `node_modules` and the dashboard `dist` were left out of the copy.
- The build folder was `/tgt/u206i/t`, and it was empty at the start. Every cargo command had `--locked --offline` and its own `timeout`.
- The scripts are `linux/outer.sh` and `linux/inner.sh`, and the log is `linux/run-1.log`.

| Command | Result |
| --- | --- |
| `bun install --frozen-lockfile` and `bun run check` in the dashboard (needed before the Rust build, which embeds the files) | exit 0 |
| `ops_wire_prune case_67`, alone, before any other test | 1 passed |
| `cargo test -p pero-engine --lib` | 124 passed |
| `--test engine_notice` | 56 passed |
| `scripts/check.sh` (limit 3600 s): dashboard, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, build, `cargo test --workspace --locked --no-fail-fast` | exit 0, "all checks passed"; 101 test programs, 4916 passed, 0 failed, 0 ignored |
| 3 rounds of `engine_notice` and then `engine_notice_real` | 56 and 2 passed in every round |

The Linux check has 3 tests fewer than the Mac check. The only program whose count differs is the unit tests of `pero_platform` (157 on the Mac, 154 on Linux), which have tests for one operating system only. That crate is not part of this task.

Totals on Linux:

- `engine_notice` ran 5 times and passed 5 times.
- `engine_notice_real` ran 4 times and passed 4 times.
- After every round and after the check, `pgrep -fl "pero wrapper"` found nothing, and `pgrep -fl pero` at the end found nothing.
- The home folder of `tester` had no `.pero` at the start or at the end.
- The runner ended with `failed 0` and `runner exit 0`.
- `cargo clean` of `/tgt/u206i/t` removed 3803 files (10.3 GiB).

This is the first run of the whole workspace on Linux for this task.

## Command cases of `test-cases.md`

| Case | Result |
| --- | --- |
| 45 `cargo test -p pero-engine --lib` | passed: 124 on the Mac, 124 on Linux |
| 46 `--test engine_notice` | passed: 56 every run, 7 runs on the Mac, 5 on Linux |
| 47 `engine_core`, `engine_retries`, `engine_hooks` | passed (72, 27, 64), and also inside both whole checks. `git diff --exit-code origin/main -- <the six frozen older engine folders>` exits 0 |
| 48 the four real targets (plus `engine_adopt_real`), limit at least 10 minutes, not interrupted | passed on the Mac (2 full runs). `engine_notice_real` passed on both systems. No wrapper was left |
| 49 `scripts/check.sh` | passed on the Mac and on Linux |
| 50 `git diff --exit-code origin/main -- crates/pero-engine/Cargo.toml Cargo.lock Cargo.toml` | exits 0. `git diff --stat origin/main -- crates` names only `crates/pero-engine/src/{lib.rs,notice.rs,tests/mod.rs,tests/notice.rs,tests/support.rs}` |

None of these searches found lines from main that are not of this task, so nothing needed to be attributed to another commit.

## The freeze

- `git diff --exit-code 7b59430 HEAD -- tests/acceptance/tests/engine_notice tests/acceptance/tests/engine_notice_real` exits 0.
- `git diff --name-status origin/main...HEAD -- tests/acceptance/` names exactly eleven added files. Nine are in `engine_notice/` (`call.rs`, `end.rs`, `environment.rs`, `kit.rs`, `main.rs`, `start.rs`, `task.rs`, `told.rs`, `values.rs`) and two are in `engine_notice_real/` (`commands.rs`, `main.rs`). These are the files that `notes.md` lists.
- A search of the two folders for `pero_exe`, `get_program`, `get_envs`, `current_exe`, `adopt` and `with_checker` finds nothing.

## Secrets

No saved output contains the text `not-real`: a search of every file under `target/it1-206/`, the Linux log included, found none. No log line shows a value that a test marks as secret.

## Not run, and why

- **The lightness budget was not measured for this task.** `Engine::notify_failed` is not yet called from the binary; tasks 222 and 300 will call it. Whatever the workspace already tests ran inside both whole checks, and this task adds no measurement.
- **No case was tried by hand through the built binary.** No command or API reaches the method yet, and the brief forbids starting `pero` by hand.
- **The older real targets on Linux.** `engine_core_real`, `engine_retries_real`, `engine_hooks_real` and `engine_adopt_real` did not run outside the whole check there. They did run inside it.

## Left on disk

Nothing is left that only `rm` could remove, apart from the scratch listed here. All of it is under `target/it1-206/` in the worktree, which git ignores:

- the logs listed above
- `mac-repeat.sh` and `mac-repeat.log`
- `linux/outer.sh`, `linux/inner.sh` and `linux/run-1.log`

Other items:

- The worktree's own build output in `target` was not cleaned, as the brief says.
- In the volume `pero-linux-target-137`, the empty folder `/tgt/u206i` stays. Its build folder was cleared with `cargo clean`.
- No container is left, and no volume or image was created.
- `~/.pero` did not exist at the start or at the end.

## Rules and slips

- Nothing was pushed and no pull request was opened. No `rm`, `kill` or `docker` removal command was run. No command was refused.
- The container used the network for `apt-get` and the Bun installer. Every cargo command was offline.
- Slip: in `mac-repeat.sh` the `== exit` lines of the helper were written into the per-run logs rather than into `mac-repeat.log`. The results in the summary come from the `test result` lines of those logs.
