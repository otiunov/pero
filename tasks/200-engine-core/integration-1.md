Verdict: approved

# 200-engine-core: integration, iteration 1

No finding. The branch, after main was merged in, passes `scripts/check.sh` on macOS. On Linux the whole workspace passes, and so do the unit tests of `pero-engine` and both frozen targets, each run several times. No process was left behind, and the frozen acceptance files have not changed.

## The branch

- The task branch was at `e65a8fd` (code review 2, approved) and held main `723da82`. `git fetch origin` and `git merge origin/main` brought in main `f0ba9cf` (030, the reload contract, and 028, the link walk in `pero-platform`). The merge was clean, with no conflict; `docs/open-questions.md` merged automatically. The merge commit is `d4e58ae`, and every run below tested it.
- Outside `tasks/` and `tests/`, the branch changes only `Cargo.lock` (13 lines), `crates/pero-engine/` (Cargo.toml and `src/`) and `docs/open-questions.md`, compared with `origin/main`.
- No crate depends on `pero-engine` yet. The binary does not use the engine, so no case can be run by hand through `pero`. The real path, the engine driving real `pero wrapper` processes, is what `engine_core_real` covers.

## What was run

### Before anything else

| Command | Result |
| --- | --- |
| `ls -d ~/.pero` | It does not exist |
| `df -h /System/Volumes/Data` | 89 GiB free |
| `pgrep -fl "pero wrapper\|pero daemon"` | Nothing |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first | 1 passed (`source::case_67_the_crate_of_the_binary_calls_the_cleanup_once_behind_its_gate`) |

### macOS 27.3.1 (Apple M4 Pro, 12 processors, APFS), in the worktree

| Command | Result |
| --- | --- |
| `scripts/check.sh`, whole, once, time limit 90 minutes | Exit 0, `==> all checks passed`. 84 lines start with `test result: `: 4189 passed, 0 failed, 0 ignored. No line starts with `did not run` |
| In that run: unit tests of `pero-engine` | `test result: ok. 44 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.58s` |
| In that run: `engine_core` | `test result: ok. 72 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.33s` |
| In that run: `engine_core_real` | `test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.77s` |
| `cargo test -p pero-acceptance --test engine_core_real -- --test-threads=1`, three runs one after the other, time limit 15 minutes each, none interrupted | 8 passed each time (0.55 s, 0.68 s, 0.82 s) |
| `cargo test -p pero-acceptance --test engine_core_real`, default number of threads, two runs | 8 passed each time (0.42 s, 0.41 s) |
| `pgrep -fl "pero wrapper\|pero daemon"`, after the check and after each of the five runs | Nothing each time (exit 1) |
| `cargo test -p pero-acceptance --test engine_core`, three runs | 72 passed each time |
| Case 86: `cargo test -p pero-acceptance --test engine_core --test engine_core_real` | 72 passed and 8 passed; 0 lines start with `did not run`; `pgrep` found nothing afterwards |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Exit 0; no `warning` or `error` line |

`engine_core_real` holds with the default number of threads, which is how the check runs it: it passed in the check, in two runs of its own and in case 86.

Case 87 (five runs in a row, one at a time) is covered by the three single-thread runs and the two default-thread runs: all green.

### Linux, in a container

`docker run --rm --name pero-linux-it1-200`, image `ubuntu:26.04`, one run. The container's root installed `build-essential curl tzdata python3 procps` and created the user `tester` (uid 1001). Every test ran as that user, under `timeout`. Mounts: the volume `pero-linux-cargo` at `/cargo`, `pero-linux-ext4` at `/e` (ext4, and `TMPDIR` was a folder in it), `pero-linux-target-137` at `/tgt` (`CARGO_TARGET_DIR=/tgt/u200/t`), `--tmpfs /t:exec,mode=1777`, and the worktree read-only at `/src`, with the dashboard pages built there by the Mac check beforehand. Kernel `7.0.12-linuxkit aarch64`, 12 processors, `rustc 1.101.0`.

| Command | Result |
| --- | --- |
| `cargo test -p pero-engine --lib --locked` | 44 passed |
| `cargo build --workspace --locked` | Exit 0 |
| `cargo test -p pero-acceptance --test engine_core --locked`, three runs | 72 passed each time |
| `cargo test -p pero-acceptance --test engine_core_real --locked -- --test-threads=1`, three runs | 8 passed each time (0.14 s, 0.37 s, 0.37 s) |
| The same with the default number of threads, once with `TMPDIR` on ext4 and once on tmpfs | 8 passed each time |
| `pgrep -fl "pero wrapper\|pero daemon"`, after each of the five runs | Nothing each time (exit 1) |
| Case 86, both targets in one command | 72 passed and 8 passed; 0 lines start with `did not run` |
| `cargo test --workspace --locked --no-fail-fast` | Exit 0. 84 lines start with `test result: `: 4186 passed, 0 failed. The unit tests of `pero-engine` 44, `engine_core` 72, `engine_core_real` 8. 0 lines start with `did not run`; `pgrep` found nothing afterwards |
| `cargo clean` | `Removed 21289 files, 10.8GiB total`; `/tgt/u200` is empty |

Linux has 3 tests fewer than the Mac (4186 against 4189). They are all in the unit tests of `pero-platform`, which number 112 on Linux and 115 on the Mac, because some tests exist on one system only. This matches 028's integration 2.

How the container differs from the Linux host of the pull request check (GitHub `ubuntu-latest`):

- The processor architecture is aarch64 under the Docker Desktop kernel `linuxkit`. The host is x86_64; for x86_64, only the linter ran (from the Mac, above).
- There are 12 processors, against the hosted runner's 4. A test that depends on load or timing sees a faster machine here.
- Here the test files lived on an ext4 volume, plus one run on tmpfs. The worktree was a read-only `fakeowner` bind mount from the Mac. On the host the checkout and `/tmp` are on the runner's own disk, and the checkout can be written to.
- The user here was a fresh ordinary user without sudo. On the host it is the runner user, which has passwordless sudo.
- Here the tests ran one target at a time from a script. The host runs `scripts/check.sh` whole, including the dashboard build with bun, which did not run in the container.

### The freeze

- `git diff --exit-code 7bb55029dbf13c6593a02d7f6d5a0d7db47c1565 HEAD --` restricted to the nineteen files of the task (`tests/acceptance/Cargo.toml`, `src/lib.rs`, `src/wait.rs`, `src/daemon.rs`, `src/within.rs`, and the fourteen files of `tests/engine_core/` and `tests/engine_core_real/`) exits 0 with no output. The freeze commit holds the same fourteen target files, by name.
- `git diff --name-status origin/main HEAD -- tests/acceptance/` lists exactly those nineteen files: `M` for `Cargo.toml`, `src/daemon.rs`, `src/lib.rs` and `src/wait.rs`, and `A` for the other fifteen. No other file under `tests/acceptance/` differs from main.

### At the end

- `ls -d ~/.pero`: it does not exist.
- `pgrep -fl "pero wrapper|pero daemon"`: nothing.

## Lightness budget

This task does not have to prove it, and nothing seen here bears against it:

- No `pero wrapper` or `pero daemon` process was left behind after any of the eleven runs of `engine_core_real` across the two systems, or after the check and the workspace run.
- The run task waits in `src/pending.rs` through wakers: each future is polled again only after its own waker has flagged it, and there is no loop that polls without an event.
- Memory over the repeated runs was not measured. Each test program finished in under one second, with no growth in run time across the repeats.

## Flaky

None. No test failed in any run.

## Failure in merged code

None.

## Not run

- No case through the `pero` binary by hand: no crate uses the engine yet.
- No run on an x86_64 Linux machine and none on the GitHub host. The pull request check will be the first.
- No memory or CPU measurement of the engine.
- The command cases 86 to 90 ran as above. The reading cases (83 to 85, 98) belong to the code reviewer and were not repeated.

## Leftovers

- `target/it1-200/` in the worktree, ignored by git: the two container scripts, the log of the container run, and the logs of every Mac run. Only `rm` would remove it.
- The empty folder `it1-200` on the volume `pero-linux-ext4`, and the folder `u200` on `pero-linux-target-137`, emptied with `cargo clean`.
- No container, image or volume was created that remains.
