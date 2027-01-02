Verdict: approved

# Integration tests 1 of 208-engine-resume

Tested: the local task branch after the merge of main, merge commit `f58fa73` (`git merge --no-edit origin/main`, main at `57ee0d5` with 167; clean, one file auto-merged: `docs/open-questions.md`). Below it: `7b67a5f` (code review 1, approved), `13713a2` (development 1), `8673eee`, `96f6c9a` (the frozen acceptance tests). Nothing was fetched and nothing was pushed. Nothing failed, on macOS or on Linux, so there are no findings and no failure output to quote.

## Findings

None. No P0 to P3 finding.

## Before the runs

- `git status --short`: clean, before and after the merge.
- The freeze: `git diff --exit-code 96f6c9a HEAD -- tests/acceptance/tests/engine_resume tests/acceptance/tests/engine_resume_real` after the merge is empty.
- `git diff origin/main HEAD --stat -- tests/acceptance crates Cargo.toml Cargo.lock` after the merge: under `tests/acceptance/` only the 14 files of `engine_resume/` and `engine_resume_real/`, which are the files that `notes.md` lists; under `crates/` only `crates/pero-engine/src/`; no manifest and no lock file.
- `pgrep -fl "pero wrapper"`: nothing. `ls -d ~/.pero`: no such folder.
- `df -h /System/Volumes/Data`: 113 GiB free at the start, 112 GiB before the whole build on the Mac, 130 GiB before the container. No other container ran when mine started.

## macOS

arm64, in the task worktree, always `--locked`, each command under an explicit `timeout`. Logs under `target/it1-208/`.

| # | Command | Result |
| --- | --- | --- |
| 1 | `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first | 1 passed, 0 failed, 46 filtered out |
| 2 | `cargo test -p pero-engine --lib` | 193 passed, 0 failed |
| 3 | In-process targets, one command each: `engine_resume`, `engine_core`, `engine_retries`, `engine_hooks`, `engine_adopt`, `engine_cancel`, `engine_check`, `engine_notice`, `engine_rerun` | 86, 72, 27, 64, 116, 109, 48, 56, 75 passed; 0 failed |
| 4 | Real-wrapper targets, each its own command under `timeout 600`, one at a time, none interrupted: `engine_resume_real`, `engine_core_real`, `engine_retries_real`, `engine_hooks_real`, `engine_adopt_real`, `engine_cancel_real`, `engine_notice_real`, `engine_rerun_real` | 2, 8, 2, 3, 3, 3, 2, 1 passed; 0 failed. `pgrep -fl "pero wrapper"` afterwards: nothing |
| 5 | `scripts/check.sh`, whole (`target/it1-208/check.log`) | exit 0, last line `==> all checks passed`. Dashboard install and check, `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo build --workspace --locked` all clean; `cargo test --workspace --locked --no-fail-fast`: 110 test programs ok, **5509 passed, 0 failed**, 0 ignored. Inside it: `pero-engine` unit 193, `engine_resume` 86, `engine_resume_real` 2, and every frozen engine target at the numbers of row 3 and 4 |
| 6 | `engine_resume` five more times, one command each | 86 passed, 0 failed, each time |
| 7 | `engine_resume_real` twice more, each its own command under `timeout 600` | 2 passed, 0 failed, each time. `pgrep -fl "pero wrapper"` afterwards: nothing |

So on the Mac `engine_resume` passed 7 times (86 of 86) and `engine_resume_real` 4 times (2 of 2).

## Linux

One container, `pero-linux-it1-208`: `docker run --rm --init` under an outer `timeout 7200`, image `ubuntu:26.04`, kernel 7.0.12-linuxkit aarch64, 12 processors, rustc 1.101.0, Bun 1.5.0 (the version of `crates/pero-dashboard/ui/.bun-version`). Volumes: `pero-linux-cargo` at `/cargo` (`CARGO_HOME`, `RUSTUP_HOME=/cargo/rustup`, `/cargo/bin` in `PATH`), `pero-linux-target-137` at `/tgt` with the build in `/tgt/u208i/t`; `--tmpfs /t:exec,mode=1777`; the worktree read-only at `/src`; `target/it1-208/linux/` at `/out` for the two scripts and the logs. None of `--privileged`, host network, `--cap-add`, `--security-opt`, `mount`, `unshare`; no new volume.

As root the container only ran `apt-get install -y build-essential curl tzdata python3 unzip procps ca-certificates`, installed Bun 1.5.0 to `/opt/bun`, made the user `tester` (uid 1001) and the folder `/tgt/u208i`. Everything else ran as uid 1001 with `CARGO_NET_OFFLINE=true`, in a copy of `/src` in `/t/src` made with `tar` (without `target`, `.git`, `node_modules`, `pages/dist`), because the dashboard check writes into the tree.

| # | Command | Result |
| --- | --- | --- |
| 1 | `ls -d ~/.pero` of the user | no such folder |
| 2 | `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked`, alone and first | 1 passed, 0 failed, 46 filtered out |
| 3 | `bash scripts/check.sh`, whole | exit 0, last line `==> all checks passed`. Dashboard install and check, formatting, the lint with `-D warnings` and the build clean; `cargo test --workspace --locked --no-fail-fast`: 110 test programs ok, **5506 passed, 0 failed**, 0 ignored |
| 4 | `pgrep -fl "pero wrapper"`, `pgrep -fl "pero daemon"` in the container after the check | nothing (exit 1 each) |
| 5 | `ls -d ~/.pero` of the user | no such folder |
| 6 | `cargo clean` of `/tgt/u208i/t` | exit 0, 27910 files, 17.0 GiB removed |

In the Linux check: `pero-engine` unit 193, `engine_resume` 86, `engine_resume_real` 2, and the frozen engine targets `engine_core` 72, `engine_retries` 27, `engine_hooks` 64, `engine_adopt` 116, `engine_cancel` 109, `engine_check` 48, `engine_notice` 56, `engine_rerun` 75, `engine_core_real` 8, `engine_retries_real` 2, `engine_hooks_real` 3, `engine_adopt_real` 3, `engine_cancel_real` 3, `engine_notice_real` 2, `engine_rerun_real` 1. The one difference to macOS is the unit tests of `pero-platform`, 154 on Linux and 157 on macOS: that crate compiles some tests for one system only, and this task does not touch it.

This is the first whole `scripts/check.sh` of this branch on Linux, and the first run of the frozen real-wrapper engine targets of 200 to 207 on Linux with this change. The container ended with exit code 0 and is gone.

## Flaky

None. Every test passed on its first run. The known flaky tests of merged code (`api_server` case 51, `dashboard_ui` `time_limits::case_41`) passed in both checks.

## Failure in merged code

None.

## By hand

Step 3 of the role, trying the cases through the built binary, was **not done**, and cannot be: `Engine::resume` is not reachable through the binary yet. The assembly answers `run_resume` with `unavailable` (`crates/pero/src/backend.rs`, the `not_served!` list); the API command is task 304 and the wiring task 300. The rules of this session also forbid starting the `pero` binary by hand. The real-wrapper cases 50 and 51 ran through the harness on both systems.

## What was not run

- The seeded faults; the acceptance test author and the code reviewer ran them, on macOS only.
- `engine_resume` and `engine_resume_real` repeated on Linux: each ran once there, inside the check.
- A release build; anything against a real `pero daemon` process.

## What nobody has verified

- Any seeded fault against a real-wrapper target, and any seeded fault on Linux.
- `resume` through the API, the CLI or MCP (304, 300).
- The check on GitHub Actions (`check (ubuntu-latest)`), which runs when the branch is published.

## Left on disk

Under the git-ignored `target/it1-208/` of the task worktree, which only `rm` could remove: the Mac logs (`case67.log`, `engine-lib.log`, one log per engine target, `engine_resume-1.log` to `engine_resume-6.log`, `engine_resume_real-1.log` to `-3.log`, `check.log`), `sum.py` (a small script that adds up the `test result` lines of a log), and `linux/` with `root.sh`, `user.sh`, `run.log`, `apt.log`, `bun.log`, `case67.log`, `check.log`, `clean.log`. The worktree's own build output in `target/` was not cleaned. In the volume `pero-linux-target-137` the empty folder `u208i` remains. No container and no process of this session is left.

## Refused commands and slips

- No command was refused.
- Slips: result lines of the logs were collected with `grep` and summed with `python3 -I target/it1-208/sum.py`, not read whole with the Read tool (the check logs are too large for one read). The container script copies the source with a `tar` pipe inside the container.
