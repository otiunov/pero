Verdict: approved

# Integration 1 of 211-scheduler-limits

Branch `task/211-scheduler-limits` at a8c5f0a, in the task worktree. `git fetch origin` showed that main had not moved: `origin/main` and local `main` are both bffecbd, which the branch holds, so nothing was merged. The tree was clean at the start and at the end, apart from this report.

## Findings

None. No test failed on macOS or on Linux, in any run. No test failed and then passed, so nothing is flaky.

## Freeze

- `git diff --exit-code 97e3eae HEAD -- tests/acceptance/tests/scheduler_limits` is empty, at the start and at the end.
- `git diff --stat main...HEAD -- tests/acceptance/` lists only the 13 new files of `tests/acceptance/tests/scheduler_limits/` that `notes.md` names. No other file under `tests/acceptance/` changes.
- Outside the task folder and `docs/open-questions.md`, product changes are only in `crates/pero-scheduler/`.

## macOS

Each line is one command, run in the order shown. Outputs are under `target/it1-211/`.

| # | Command | Result |
| --- | --- | --- |
| 1 | `ls -d ~/.pero`; `df -h /System/Volumes/Data` | absent; 112 GiB free |
| 2 | `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked`, alone, first | 1 passed |
| 3 | `cargo test -p pero-scheduler --lib --locked` | 38 passed |
| 4 | `cargo test -p pero-acceptance --test scheduler_limits --locked` | 96 passed |
| 4 | `cargo test -p pero-acceptance --test scheduler_schedule --locked` | 78 passed |
| 5 | `cargo test -p pero-engine --lib --locked` | 193 passed |
| 5 | in-process engine targets, at most four at a time: `engine_core`, `engine_retries`, `engine_hooks`, `engine_adopt`; then `engine_cancel`, `engine_check`, `engine_notice`, `engine_rerun`; then `engine_resume` | 72, 27, 64, 116; 109, 48, 56, 75; 86 passed |
| 5 | real-wrapper targets, each alone under `timeout 600`, none interrupted: `engine_core_real`, `engine_retries_real`, `engine_hooks_real`, `engine_adopt_real`, `engine_cancel_real`, `engine_notice_real`, `engine_rerun_real`, `engine_resume_real` | 8, 2, 3, 3, 3, 2, 1, 2 passed |
| 5 | `pgrep -fl "pero wrapper"` | nothing |
| 6 | `timeout 2400 scripts/check.sh` | exit 0, last line `==> all checks passed`; 112 test result lines (98 test programs and 14 doc-test runs), 5664 passed, 0 failed, 0 ignored |
| 7 | `scheduler_limits` four more times, then once with `-- --test-threads=1` | 96 passed each time |

## Linux (one container)

This is the first run of the whole check on Linux at this head.

- Container `pero-linux-it1-211`: `docker run --rm --init` under an outer `timeout 7200`, image `ubuntu:26.04`, kernel 7.0.12-linuxkit aarch64, 12 processors, rustc 1.101.0, Bun 1.5.0 (the version in `crates/pero-dashboard/ui/.bun-version`).
- Volumes: `pero-linux-cargo` at `/cargo`, and `pero-linux-target-137` at `/tgt` with `CARGO_TARGET_DIR=/tgt/u211i`.
- Other mounts: `--tmpfs /t:exec,mode=1777`; the worktree read-only at `/src`; `target/it1-211/linux/` at `/out` for the scripts and the logs.
- Free disk before the start: 110 GiB.
- As root, the container ran only three things: `apt-get install -y build-essential curl tzdata python3 unzip procps ca-certificates`, the Bun installer to `/opt/bun`, and the creation of the user `tester` (uid 1001) and the folder `/tgt/u211i`.
- Everything else ran as uid 1001 with `--locked --offline`, in a copy of `/src` at `/t/src`. The copy was made with `tar` and left out `target`, `.git`, `node_modules` and `pages/dist`, because the dashboard check writes into the tree.
- None of `--privileged`, host network, `--cap-add`, `--security-opt`, `mount`, `unshare` was used, and no volume was created.

| Command | Result |
| --- | --- |
| `ops_wire_prune case_67`, alone, first | 1 passed |
| `timeout 3600 scripts/check.sh` | exit 0, last line `==> all checks passed`; 112 test result lines (98 test programs and 14 doc-test runs), 5661 passed, 0 failed, 0 ignored |
| `scheduler_limits`, four more times | 96 passed each |
| `scheduler_limits -- --test-threads=1` | 96 passed |
| `pgrep -fl "pero wrapper"` | nothing; no `.pero` in the home folder at the start or at the end |
| `cargo clean` of `/tgt/u211i` | 28953 files, 17.9 GiB removed |

The Linux check counts 3 tests fewer than the Mac check. Earlier integration reports trace that difference to the unit tests of `pero-platform`, which are written for one operating system only. I did not check the counts per program this time.

## Repeats

`scheduler_limits` ran 7 times on each system, and passed 96 of 96 every time:

- once alone;
- four more times;
- once with one thread;
- once inside the whole check.

On Linux, where the acceptance test author once saw a race in these tests, no run failed.

## End state

- The freeze holds.
- `git status` is clean apart from this report.
- On the Mac, `pgrep -fl "pero wrapper"` and `pgrep -fl "pero daemon"` find nothing.
- `docker ps` shows no container of this session.
- `~/.pero` does not exist.
- No `pero` binary was started by hand, and nothing was pushed.

## Still unverified by anyone

- The check on x86_64 Linux. Every Linux run so far, this one included, was on aarch64. GitHub Actions runs it on x86_64 when the branch is published.
- The gate with real processes, through the daemon. The `pero` binary builds no `Limits` until 212 and the run commands of the daemon.
- `adopted` after a real restart of the daemon. It has been shown only in process.
- The lightness budget with the gate inside the daemon.

## How the commands were run

- No command was refused.
- One slip against the brief: I read the result lines of two logs with `grep` (`grep -n` on `lib.log` and `grep -c` on `engine-lib.log`) before I switched to the Read tool. Nothing was changed by it.
- The test counts of the check logs come from a small script of mine, `target/it1-211/sum.py`. It adds up the `test result` lines of a log.

## Leftovers

These are under the worktree's `target/it1-211/`, which git ignores, and only `rm` could remove them:

- the Mac logs: `ops-case67.log`, `lib.log`, `limits-1.log` to `limits-5.log`, `limits-6-single.log`, `schedule.log`, `engine-lib.log`, one log per engine target, `check.log`;
- `sum.py`;
- `linux/`, with `root.sh`, `user.sh`, `run.log`, `apt.log`, `bun.log`, `case67.log`, `check.log`, `limits-1.log` to `limits-4.log`, `limits-5-single.log` and `clean.log`;
- in the Docker volume `pero-linux-target-137`, the folder `u211i`, with what `cargo clean` leaves of it.

The worktree's own `target/` build output was not cleaned.
