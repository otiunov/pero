Verdict: approved

# Integration 1 of 203-engine-rerun-attention

The tree tested is the merge commit `4b72bd9`. It merges main `c011f59` (task 033, `pero-platform` only) into the branch head `2320f5c`, where code review 1 was approved. The merge was clean: an ordinary merge commit with no conflict. Git merged `docs/open-questions.md` by itself. Every run below used this tree, so the publish needs no second check on the same main.

## Findings

No P0, P1, P2 or P3 finding. Nothing failed, and no time limit ended any run: on the Mac, in the Linux container, or in a single test program.

- Flaky: none. No rerun was needed.
- Failure in merged code: none.
- The known flaky cases passed in both runs of the whole check. These are `api_server` case 51 (`time_limits::case_51_…`, row 174 of the board) and the swap cases 25 and 26 of `platform_attempt`.

## What was run

### The Mac (macOS 27, arm64), in the worktree's own `target`

Every run had a time limit (`timeout`), and its output went to a file in `target/it1-203/`.

| Run | Result | Output |
| --- | --- | --- |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first | 1 passed | `mac-case67.log` |
| `scripts/check.sh` (limit 3600 s) | exit 0, `==> all checks passed`; 98 test programs, 4787 tests passed, 0 failed | `mac-check.log` |
| `engine_adopt`, 5 more runs (runs 2 to 6; run 1 was inside the check) | 117 of 117 in each | `mac-engine_adopt-2.log` to `-6.log` |
| `engine_adopt_real`, 5 more runs | 3 of 3 in each | `mac-engine_adopt_real-2.log` to `-6.log` |
| `engine_core`, `engine_core_real`, `engine_retries`, `engine_retries_real`, `engine_hooks`, `engine_hooks_real`, once each after the check | 72, 8, 27, 2, 64, 3 passed | `mac-engine_core.log` and the others |
| `cargo test -p pero-engine --lib` (case 66, limit 900 s) | 98 passed | `mac-engine-lib.log` |

The repeated runs ran one test program at a time from the script `mac-repeat.sh`, which deletes nothing. Its exit codes are in `mac-repeat.log`.

`pgrep -fl "pero wrapper"` ran after each of the runs 2 to 6 with a real wrapper, at the end of the script and once more by hand. Each time it found nothing (exit 1, empty files `mac-pgrep-*.txt`).

### Linux, container `pero-linux-it1-203`

**Setup**

- `docker run --rm --init`, image `ubuntu:26.04`, kernel `7.0.12-linuxkit` aarch64, 12 processors, rustc 1.101.0.
- Volumes: `pero-linux-cargo` at `/cargo`, and `pero-linux-target-137` at `/tgt` with the one build folder `/tgt/u203i/t`.
- `--tmpfs /t:exec,mode=1777`, with the worktree read-only at `/src`.
- The root of the container installed `ca-certificates build-essential curl tzdata python3 unzip procps` and made the user `tester` (uid 1001). `unzip` is needed by the Bun installer; `procps` provides `pgrep`.
- The check writes the dashboard build into the tree, and `/src` is read-only. So the tracked files of the merge commit were copied to `/t/src`: 1734 files, listed in `linux/tracked.txt` with `git ls-files`. The SHA-256 of the 26 source files of `pero-engine` were the same in `/src` and in the copy.
- Bun 1.5.0, the version in `crates/pero-dashboard/ui/.bun-version`, was installed into the tester's home. That install and the `bun install` inside the check were the only network connections. Cargo ran with `CARGO_NET_OFFLINE=true` and `--locked`.
- Time limits:
  - `timeout 12000` around `docker run`.
  - `timeout 11500` for the root script.
  - `timeout 11000` for the user's script.
  - A limit on each command: 7200 s for the check, 900 s for each test target.

**Runs, all as `tester`**

| Run | Result |
| --- | --- |
| `ops_wire_prune case_67`, alone and first | 1 passed |
| `scripts/check.sh`, the whole check with the dashboard built first | exit 0, `==> all checks passed`; 98 test programs, 4784 tests passed, 0 failed |
| `engine_adopt`, 3 more rounds | 117 of 117 in each |
| `engine_adopt_real`, 3 more rounds | 3 of 3 in each |
| The six older engine targets, once each after the check | 72, 8, 27, 2, 64, 3 passed |

- The unit tests of `pero-engine` passed inside the check on Linux: 98.
- Linux has 3 fewer tests than the Mac, in the unit tests of `pero-platform`: 154 against 157. That difference comes from the platform, as in integration 1 of 033.
- In the check, `platform_attempt` and `platform_walk` wrote the same `did not run` lines for a tmpfs as integration 1 of 033 records. Every swap case passed.
- Load average inside the container: at most 3.44 during the check, about 2 during the rounds.

**Processes and the home folder**

- `pgrep -fl pero` found nothing after each round, after the older targets, and at the end of the container (exit 1 each time).
- The tester's home held no `.pero` at the start or at the end.
- `cargo clean` emptied the build folder (14.2 GiB).

**Files**

- `linux/run-1.log` holds the container's whole output.
- The scripts are `linux/docker.sh`, `linux/outer.sh` and `linux/inner.sh`, with `linux/tracked.txt`. No script deletes anything except the build folder, with `cargo clean`.

### The freeze and the rows of `test-cases.md`

- Case 62: `scripts/check.sh` exit 0, on the Mac and on Linux.
- Case 63: `git diff --exit-code origin/main -- tests/acceptance/src` and the six older engine targets show nothing. Each of the six passed on its own on both systems.
- Case 64: `engine_adopt` passed 6 times on the Mac and 4 times on Linux.
- Case 65: `engine_adopt_real` passed 6 times on the Mac and 4 times on Linux, and no `pero` process was left after any run.
- Case 66: `pero-engine --lib` passed under a time limit, 98 tests.
- Case 67: cases 64 to 66 passed on Linux as well.
- Case 68: `git diff --exit-code origin/main -- Cargo.lock` shows nothing.
- The frozen tests of step 2a are unchanged: `git diff --exit-code 0d69635 HEAD -- tests/acceptance/tests/engine_adopt tests/acceptance/tests/engine_adopt_real` is empty after the merge.
- Against main, `git diff origin/main...HEAD --stat -- tests/acceptance` names exactly the twelve files that `notes.md` lists: nine in `engine_adopt/` and three in `engine_adopt_real/`, 5153 insertions. No other file under `tests/acceptance/` changed.
- Outside the task folder and those twelve files, the branch changes only `crates/pero-engine/src/` and `docs/open-questions.md`.

### What was not run

- No case was tried by hand through the built binary. This task adds no command and no daemon behaviour that the binary reaches yet: the adoption is wired in by 212. The loop also forbids starting `pero` by hand.
- No fault was seeded. The code review covered that.
- The reading cases 49 to 61 are for review, not for this step.

## Left on disk

- `target/it1-203/` in the worktree, ignored by git: the logs and scripts named above. It can be removed only with `rm`, or it goes with the worktree.
- The worktree's own `target` holds the Mac build and was not cleaned, as instructed.
- In the volume `pero-linux-target-137`: the empty folder `/tgt/u203i`. Its build folder `t` was emptied with `cargo clean`.
- `--rm` removed the container. No new volume and no new image.
- `~/.pero` did not exist at the start or at the end.
- Free disk was 53 GiB at the start, 51 GiB before the container run, and 87 GiB at the end. Other sessions also write to this disk.
