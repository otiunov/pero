Verdict: approved

# 201-engine-retries-check: integration, iteration 1

No finding. At head `9675e62` (code review 1 approved), which holds main `07828a7` by a merge, `scripts/check.sh` is green on macOS, and the whole workspace and the linter pass on Linux. The unit tests of `pero-engine` and the four engine targets passed in every run on both systems. No test failed, so nothing was rerun. No process was left behind, and the frozen acceptance files have not changed.

## The branch

- Head `9675e62`, main `07828a7`. No update with main was made; the tree was clean before and after the runs, apart from this report.
- No crate depends on `pero-engine` yet, so no case can be run by hand through the `pero` binary. The real path, the engine driving real `pero wrapper` processes, is what `engine_retries_real` and `engine_core_real` cover.
- `test-cases.md` gives the integration tester the command cases 39 to 46. They were run here as well (below), although the code reviewer had run them.

## What was run

### Before anything else

| Command | Result |
| --- | --- |
| `ls -d ~/.pero` | It does not exist |
| `df -h /System/Volumes/Data` | 84 GiB free (the same before the check and before the container run) |
| `pgrep -fl` for `pero wrapper` or `pero daemon` | Nothing (exit 1) |
| `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67`, alone and first | 1 passed (`source::case_67_the_crate_of_the_binary_calls_the_cleanup_once_behind_its_gate`) |

### macOS 27.3.1, in the worktree

| Command | Result |
| --- | --- |
| `scripts/check.sh`, whole, once, time limit 2 hours (case 43) | Exit 0, `==> all checks passed`. 88 lines start with `test result: `: 4293 passed, 0 failed, 0 ignored |
| In that run: unit tests of `pero-engine`, `engine_core`, `engine_core_real`, `engine_retries`, `engine_retries_real`, `skeleton` | 59, 72, 8, 27, 2 and 43 passed |
| `cargo test -p pero-acceptance --locked --test engine_retries`, five runs, the fifth with `--test-threads=1` (case 39) | 27 passed each time |
| `cargo test -p pero-acceptance --locked --test engine_retries_real`, five runs one after the other, three with `--test-threads=1` and two with the default threads, time limit 15 minutes each, none interrupted (case 40) | 2 passed each time (0.41 s to 0.52 s) |
| `cargo test -p pero-acceptance --locked --test engine_core`, two runs (case 41) | 72 passed each time |
| `cargo test -p pero-acceptance --locked --test engine_core_real`, two runs, one with the default threads and one with `--test-threads=1` (case 41) | 8 passed each time |
| `cargo test -p pero-engine --locked`, three runs, the third with `--test-threads=1` | 59 passed each time (and 0 doc tests) |
| `cargo test -p pero-acceptance --locked --test skeleton`, the end-to-end skeleton | 43 passed |
| `pgrep -fl` for `pero wrapper` or `pero daemon`, after the check and after each run of a real-wrapper target and of the skeleton | Nothing each time (exit 1) |

The check printed five lines that start with or contain `did not run`, all in targets of other tasks and all known on macOS: `config_sources` case 26, `platform_walk` cases 13 and 14, a unit test of `pero-config`, and case 43 (f) of another target (names that are not UTF-8, and folders named by environment variables that are not set). No engine target printed such a line (case 39).

### Linux, in a container

`docker run --rm --name pero-linux-it1-201`, image `ubuntu:26.04`, one run. Kernel `7.0.12-linuxkit aarch64`, 12 processors, `rustc 1.101.0`. The container's root installed `build-essential curl tzdata python3 procps` and created the user `tester` (uid 1001); every command ran as that user, under `timeout`. Volumes: `pero-linux-cargo` at `/cargo`, `pero-linux-ext4` at `/e` (ext4; `TMPDIR=/e/it1-201/tmp`), `pero-linux-target-137` at `/tgt` (`CARGO_TARGET_DIR=/tgt/u201/t`), `--tmpfs /t:exec,mode=1777` for one run. The worktree was mounted read-only at `/src`, with the dashboard pages that the Mac check had just built in `crates/pero-dashboard/pages/dist/`. All cargo commands used `--locked --offline`.

| Command | Result |
| --- | --- |
| `cargo test --workspace --no-fail-fast` | Exit 0. 88 lines start with `test result: `: 4290 passed, 0 failed, 0 ignored. In it: unit tests of `pero-engine` 59, `engine_core` 72, `engine_core_real` 8, `engine_retries` 27, `engine_retries_real` 2, `skeleton` 43 |
| `pgrep -fl` for `pero wrapper` or `pero daemon` after it | Nothing (exit 1) |
| `cargo clippy --workspace --all-targets -- -D warnings` | Exit 0; no `warning` or `error` line |
| `cargo test -p pero-engine` | 59 passed |
| `cargo test -p pero-acceptance --test engine_retries -- --test-threads=1` | 27 passed |
| `cargo test -p pero-acceptance --test engine_retries_real`, once with `--test-threads=1` and once with the default threads on ext4, once with the default threads and `TMPDIR` on tmpfs | 2 passed each time; `pgrep` found nothing after each |
| `cargo clean` | `Removed 23365 files, 11.5GiB total`; `/tgt/u201` is empty |

Linux has 3 tests fewer than the Mac (4290 against 4293). They are all in the unit tests of `pero-platform`, 119 on Linux and 122 on the Mac, because some tests exist on one system only. The `did not run` lines on Linux are all in `platform_walk` (cases 9, 11, 13, 14, 23, 24) and one unit test of `pero-config`, none in an engine target.

How the container differs from the host of the pull request check (GitHub `ubuntu-latest`): the processor is aarch64 under the Docker Desktop kernel, not x86_64; 12 processors against 4; the temporary folders were on an ext4 volume and once on tmpfs; the worktree was a read-only bind mount; the user had no sudo; the dashboard build with bun and the format check did not run in the container.

### The freeze and the change of the branch

| Command | Result |
| --- | --- |
| `git diff --exit-code 66ab84a HEAD -- tests/acceptance` | Exit 0, no output |
| `git diff --name-status main...HEAD -- tests/acceptance` | Exactly the eleven files listed in `notes.md`, all `A`: nine in `tests/acceptance/tests/engine_retries/`, two in `tests/acceptance/tests/engine_retries_real/`. No other file under `tests/acceptance/` differs from main |
| Case 41: `git diff --exit-code main...HEAD -- tests/acceptance/src tests/acceptance/Cargo.toml tests/acceptance/tests/engine_core tests/acceptance/tests/engine_core_real` | Exit 0, no output |
| Case 42: `git diff --exit-code main...HEAD -- Cargo.lock Cargo.toml crates/pero-engine/Cargo.toml` | Exit 0, no output |
| Case 44: `git diff --stat main...HEAD` | 27 files: 8 below `crates/pero-engine/src/`, 11 below the two new targets, 7 in `tasks/201-engine-retries-check/` and `docs/open-questions.md`. Nothing else |
| Case 46: `grep -rn -E` of the six keys in the two new targets | Nothing found |

### At the end

- `ls -d ~/.pero`: it does not exist (case 45).
- `pgrep -fl "pero wrapper|pero daemon"`: nothing.

## Lightness budget and steps that survive a restart

This task does not have to prove either, and nothing seen here bears against them. The task adds no dependency (case 42). No `pero wrapper` or `pero daemon` process was left after any of the fifteen runs of a real-wrapper target on the two systems, or after the check and the workspace run. Memory and idle CPU were not measured.

## Flaky

None. No test failed in any run.

## Failure in merged code

None.

## Not run

- No case through the `pero` binary by hand: no crate uses the engine yet.
- No run on an x86_64 Linux machine, no `scripts/check.sh` inside the container (the bun build and the format check ran on the Mac only), and nothing on GitHub.
- No memory or CPU measurement.
- The reading cases 34 to 38 and the unit cases 28 to 33 belong to the code reviewer and the developer and were not repeated; the unit tests ran as part of the runs above.

## Leftovers

Nothing was removed with `rm`.

- `target/it1-201/` in the worktree, ignored by git: the two container scripts `linux-root.sh` and `linux-user.sh`, and `out/` with the logs of every run on the Mac and of the container run. Only `rm` would remove it.
- The worktree's own `target/` holds the build output of the Mac runs; it was not cleared, as instructed.
- In the shared Docker volumes: the folder `it1-201` with an empty `tmp` in `pero-linux-ext4`, and the folder `u201` in `pero-linux-target-137`, emptied with `cargo clean`.
- No container, image or volume was created that remains.
