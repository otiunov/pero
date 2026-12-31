Verdict: approved

# 030-contracts-reload-open-points: integration, iteration 1

Branch `task/030-contracts-reload-open-points` at `fcdd7f8` (code reviewed at `6064e3f`), which holds main `40cd2fb`, still `origin/main`. Everything ran in the task worktree. Logs are under `target/it1-030/` of the worktree (git-ignored).

## Findings

None. No test failed on macOS or on Linux, so nothing was rerun and nothing is flaky.

The count `10 6` for `mod.rs` in command case 40 of `test-cases.md`, against the `13 9` that section 4.2 of the specification predicts, is the wording departure of design-review finding F4 that code review 1 (point 1) ruled on. It is not recorded as a failure here.

## What ran on macOS

In this order:

| Command | Result |
| --- | --- |
| `ls -d ~/.pero` | does not exist |
| `df -h /System/Volumes/Data` | 121 GiB free |
| `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67`, alone and first | 1 passed (`01-guard.log`) |
| `scripts/check.sh`, whole | exit 0, “all checks passed”. 106 result lines, 3 951 passed, 0 failed, 0 ignored (`02-check.log`) |
| `cargo test -p pero-acceptance --locked --test contracts_reload_open_points --test contracts_api_workflows_daemon --test api_stub_reload`, three runs | every run 18, 64 and 83 passed, 0 failed, 0 ignored (`03-targets-run1.log` to `run3.log`) |
| `git diff --exit-code 04d56f5 HEAD --` the new folder `contracts_reload_open_points/` and the seven changed frozen files | exit 0: the freeze holds |
| `git diff --name-status origin/main...HEAD -- tests/acceptance/` | exactly 14 files: `A` for the seven files of `contracts_reload_open_points/`, `M` for `api_stub_reload/expect.rs` and the six files of `contracts_api_workflows_daemon/` (`daemon.rs`, `forms.rs`, `long_lists.rs`, `schemas.rs`, `skeleton.rs`, `support.rs`). That is the list in `notes.md`, and nothing else under `tests/acceptance/` |

`git diff --numstat origin/main...HEAD` also shows that the branch changes, outside the task folder and `docs/open-questions.md`, only the files of section 12 of the specification (X2). The stub diff is exactly the five `Some(…)` lines 84, 248, 279, 295 and 313 (X4). The counts: `daemon.rs` 19 9, `mod.rs` 10 6, `stub/reload.rs` 5 5, frozen files 2 2, 13 7, 2 2, 15 12, 1 1, 1 1, 1 1.

## What ran on Linux

One container, `pero-linux-it1-030-1`, image `ubuntu:26.04`, started with `docker run --rm`. It used the volumes `pero-linux-cargo` (toolchain 1.101.0) and `pero-linux-target` (build in `/tgt/030`), the worktree mounted read-only as `/src`, and a tmpfs `/t` as `TMPDIR`. The tests ran as an ordinary user (uid 1001) under `timeout`. Script: `target/it1-030/run-linux.sh`. Logs copied to `target/it1-030/out/`. Kernel `Linux 7.0.12-linuxkit`.

| Command | Result |
| --- | --- |
| `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67`, alone and first | 1 passed |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0, no warning |
| `cargo test --workspace --locked --no-fail-fast` | exit 0. 106 result lines, 3 945 passed, 0 failed, 0 ignored. `contracts_reload_open_points` 18, `contracts_api_workflows_daemon` 64, `api_stub_reload` 83, unit tests of `pero-platform` 79 |

3 945 is the expected Linux count: the 3 951 of macOS less the six macOS-only unit tests of `pero-platform` (85 on macOS, 79 on Linux).

## What did not run

- The main cases of `test-cases.md` by hand through the binary. This task changes a contract type and documents only. The binary of main answers `daemon_reload` with `unavailable`. The only backend is the stub of 155, inside tests. So no case can be exercised by hand. The kind B cases 222 to 241 have no backend yet (222, 165).
- The three targets were not repeated on Linux beyond the one workspace run.
- `bun run check` ran only inside `scripts/check.sh` on macOS, not in the container: the Linux run covers the Rust workspace only. The dashboard pages were embedded from the worktree's `pages/dist`, which the macOS check had built.

## Checks at the end

- `ls -d ~/.pero` at the start and at the end: the folder does not exist.
- `pgrep -fl "pero daemon|pero wrapper"`: nothing.
- The container ended on its own and is gone (it was started with `--rm`). No other container, image or volume was touched.

## Leftovers

Nothing in the tracked tree. No `rm` was run, so these stay:

- `target/it1-030/` in the worktree: the logs, `run-linux.sh` and `out/` with the Linux logs.
- The build output of the worktree in `target/`, from the check.
- `/tgt/030` in the Docker volume `pero-linux-target`: the Linux build folder of this run.
