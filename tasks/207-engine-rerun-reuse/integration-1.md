Verdict: approved

# 207-engine-rerun-reuse: integration tests, iteration 1

Tested head: `eedabcf` on the local branch `task/207-engine-rerun-reuse`. That is the code `6ddb848` on the merge `5f741c8` of main `a2f0d1e`, with code review 1 approved. Main is still `a2f0d1e`, so the branch is up to date with main.

## Findings

None.

- Every command below passed on macOS and on Linux, each on its first run.
- No test failed, so nothing was rerun and nothing is flaky. The known flaky dashboard test (`dashboard_ui`, `time_limits::case_41_…`) and its twin in `api_server` (case 51) passed in both whole checks.
- No failure comes from merged code.

## Order of the runs

On both systems:

1. `cargo test -p pero-acceptance --test ops_wire_prune case_67` ran alone, before any other test program. It passed.
2. `cargo test -p pero-engine --lib` ran next, then the eight in-process engine targets.
3. Only after those were green did the seven real-wrapper targets run. Each ran as its own command under a limit of 600 s, and none was interrupted. After each one, `pgrep -fl "pero wrapper"` found nothing.
4. Then the ten rounds of `engine_rerun` ran, and then `scripts/check.sh`.

Every cargo command ran with `--locked` and under `timeout`, and wrote its output to a file. In the container the commands also had `--offline` and `CARGO_NET_OFFLINE=true`. No fault was seeded.

## macOS (the worktree)

| Command | Result |
| --- | --- |
| `ops_wire_prune case_67`, alone and first | 1 passed |
| `cargo test -p pero-engine --lib` | 166 passed |
| `engine_rerun`, `engine_adopt`, `engine_cancel`, `engine_core`, `engine_retries`, `engine_hooks`, `engine_check`, `engine_notice`, in one command with `--no-fail-fast` | 75, 116, 109, 72, 27, 64, 48, 56 passed |
| `engine_rerun_real`, `engine_cancel_real`, `engine_core_real`, `engine_retries_real`, `engine_hooks_real`, `engine_adopt_real`, `engine_notice_real`, one command each, limit 600 s | 1, 3, 8, 2, 3, 3, 2 passed; `pgrep` found nothing after each |
| `engine_rerun`, ten more rounds, one cargo command per round | 75 passed in every round |
| `scripts/check.sh` (limit 3000 s) | exit 0, `all checks passed`; 106 test programs (92 test binaries and 14 doc-test runs), 5253 passed, 0 failed, 0 ignored |

## Linux (container)

The container was `pero-linux-int1-207`, running `ubuntu:26.04` on kernel `7.0.12-linuxkit` aarch64 with 12 processors, `rustc 1.101.0` and Bun 1.5.0.

Setup:

- It was started with `docker run --rm --init --memory 12g` under an outer `timeout`.
- The volumes were `pero-linux-cargo` at `/cargo`, `pero-linux-ext4` at `/e` (mounted, not used), and `pero-linux-target-137` at `/tgt`. The build went to `/tgt/u207i/t`.
- `--tmpfs /t:exec,mode=1777` held the temporary folders.
- The worktree was mounted read-only at `/src`. `scripts/check.sh` writes the dashboard build into the tree, so the tree was copied to `/t/src`, leaving out `target`, `node_modules` and the dashboard `dist`. Every run below used that copy.
- Root installed `build-essential curl tzdata python3 unzip procps ca-certificates` and created the user `tester` (1001). Everything else ran as that user, including the Bun install (the version of `crates/pero-dashboard/ui/.bun-version`).
- The dashboard was built in the copy before the first cargo command.

| Command | Result |
| --- | --- |
| `ops_wire_prune case_67`, alone and first | 1 passed |
| `cargo test -p pero-engine --lib` | 166 passed |
| the eight in-process engine targets, one command each | 75, 116, 109, 72, 27, 64, 48, 56 passed |
| the seven real-wrapper targets, one command each, limit 600 s | 1, 3, 8, 2, 3, 3, 2 passed; `pgrep -fl "pero wrapper"` found nothing after each |
| `engine_rerun`, ten more rounds, one command per round | 75 passed in every round |
| `scripts/check.sh` (limit 5400 s): dashboard install and `bun run check`, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, build, `cargo test --workspace --locked --no-fail-fast` | exit 0, `all checks passed`; 106 test programs, 5250 passed, 0 failed, 0 ignored |

This is the first run of the whole workspace on Linux at this commit. It is also the first time the six real-wrapper targets other than `engine_rerun_real` ran one by one on Linux with this change.

The Linux check has 3 tests fewer than the Mac check. The only difference is the unit tests of `pero-platform`: 154 on Linux and 157 on the Mac, because some of its tests are for one operating system only. This task does not touch that crate.

At the end of the container run:

- `pgrep -fl "pero wrapper"` found nothing after the check.
- The home folder of `tester` had no `.pero` at the start or at the end.
- `cargo clean` of `/tgt/u207i/t` removed 31289 files (19.8 GiB).
- The runner ended with `failed 0` and `runner exit 0`.

## Repeated runs: the two tests of the ruling

`engine_rerun` ran 12 times on each system: once on its own, ten rounds, and once inside the whole check. All 75 tests passed in all 24 runs. That includes the two tests that the ruling in `design-review-2.md` added:

- `alive::case_25_an_earlier_attempt_that_was_lost_is_not_asked_about`: form (c) of case 25
- `params::case_36_a_carried_value_that_equals_the_current_default_stays_overridden`: the second form of case 36

These are their first runs on Linux.

`engine_rerun_real` ran twice on each system, once on its own and once inside the whole check. It passed every time.

## Cases of `test-cases.md` for integration

`test-cases.md` gives no case to integration by hand. Its cases are acceptance tests (1 to 65), unit tests (U1 to U13) and the frozen change of `engine_adopt` case 21. All of them ran, inside the targets above and the unit tests of `pero-engine`.

No case was tried through the binary:

- The binary does not serve `RunRerunRequest` yet. It is in the `not_served!` list of `crates/pero/src/backend.rs`, so no command reaches `Engine::rerun`. Task 304 wires it.
- The brief also forbids starting `pero` by hand.

## The freeze

- `git diff --exit-code 00b9097 HEAD -- tests/acceptance/tests/engine_rerun tests/acceptance/tests/engine_rerun_real tests/acceptance/tests/engine_adopt/take_up.rs` exits 0.
- `git diff main...HEAD --stat -- tests/acceptance/` shows exactly the 14 files that `notes.md` lists:
  - `engine_adopt/take_up.rs`, with 8 lines added
  - the 11 files of `engine_rerun/`
  - the 2 files of `engine_rerun_real/`
- Outside the task folder and `docs/open-questions.md`, the branch changes only the nine files under `crates/pero-engine/src/`. No manifest and no `Cargo.lock` changed.

## Not run, and why

- **No case through the binary**, for the reasons above.
- **No seeded faults.** Seeding faults is not the integration tester's job.
- **The lightness budget** was measured only by the tests the workspace already has, inside both whole checks. This task adds no measurement.

## Secrets

No saved output contains the made-up secret text of the test support files.

## Left on disk

- `target/int1-207/` in the worktree, which git ignores:
  - the logs in `logs/`
  - `mac-repeat.sh`
  - `linux/outer.sh`, `linux/inner.sh`, `linux/tests.sh` and `linux/run-1.log`
- In the volume `pero-linux-target-137`, the folder `/tgt/u207i`. Its build output was removed with `cargo clean`, and only `rm` removes the folder itself.
- The worktree's own `target/` grew from the Mac runs and was not cleaned.
- No container is left, and no volume or image was created.
- `~/.pero` did not exist at the start or at the end.

## Rules and slips

- Nothing was pushed. No `rm`, `kill` or docker removal command was run. No command was refused.
- The container used the network for `apt-get`, the Bun installer and `bun install`, as earlier container runs did. Every cargo command was offline.
- The Mac runs and the container overlapped in time. No more than two test programs ran at once.
- Slips:
  - Some logs were read with `grep`, `awk` and once with `cat` through the shell, not with the file tools. The container log is larger than the file tool reads at once.
  - One watch on the two logs used `tail` piped into `grep`. It was stopped after both checks ended.
