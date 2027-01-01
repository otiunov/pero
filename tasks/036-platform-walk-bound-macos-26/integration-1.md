Verdict: approved

# 036-platform-walk-bound-macos-26: integration 1

Integration tests of the local task branch at 9d3ec76, on main 07828a7 (the current main: no update with main was needed). Code review 1 approved this head. Every case ran in the task worktree or in a container that mounted it read-only. Every output went to a file under `target/it1-036/out/`.

## Findings

None. No test failed and no test was rerun, on the Mac or on Linux. No case answered `Changed` outside the cases 23 and 24, which allow it (C5; 028 H3). Nothing is flaky.

## The frozen tests

- `git diff --stat main -- tests/acceptance` (case 31): two files, `tests/acceptance/tests/platform_walk/support/swap.rs` (211 lines changed) and `tests/acceptance/tests/platform_walk/swapped.rs` (97), 279 insertions and 29 deletions. These are the two files that `notes.md` lists for step 2a, and there is no other.
- `git diff --exit-code 4ce89be HEAD -- tests/acceptance`: exit 0, no output. The two files have not changed since the freeze.
- `git diff --stat main...HEAD`: 13 files. Besides the two frozen files: `crates/pero-platform/src/sys/mod.rs`, `crates/pero-platform/src/walk.rs`, `docs/open-questions.md`, the two amended files of 028 and the task folder. No manifest, no lock file.

## On the Mac

macOS 27.3.1, build 26C91, 12 processors, an ordinary user. Other sessions were running builds and containers at the same time.

| # | Command | Result |
| --- | --- | --- |
| 30 | `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone, first | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 46 filtered out` |
| 30 | `scripts/check.sh`, whole, once | Exit 0, `==> all checks passed`. 86 `test result:` lines, all `ok`. 4252 tests passed and 0 failed, summed over those lines. Inside it: `pero-platform` `ok. 124 passed`, `platform_walk` `ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 79.49s` with `0 times Changed` in the cases 23 and 24 and 4 to 9 waits of the swapper |
| 32 | `cargo doc -p pero-platform --no-deps` with `RUSTDOCFLAGS=-D warnings` | No warning. The worktree's own build folder held a current result and answered at once. So the command also ran into a new scratch build folder, `target/it1-036/doc/`, where `Documenting pero-platform` ran and ended with `Finished`, with no warning |
| 33 | `cargo test -p pero-platform --lib -- --nocapture` | `test result: ok. 124 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 25.76s`. Both new tests passed: `sys::tests::calls_without_an_answer_are_paid_by_replacements` and `sys::tests::a_run_of_holds_without_an_answer_is_counted_and_fails_nothing`. So did the cases 85 to 89 |
| 34 | `cargo test -p pero-acceptance --test platform_walk -- --nocapture`, run 1 | `test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 117.50s` |
| 34 | The same, run 2 | `test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 189.11s` |
| 34 | The same, run 3 | `test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 132.14s` |

### Case 33: the premise lines on the Mac, word for word

```
pero-platform: system macos, version 27.3.1, build 26C91, 12 processors
pero-platform: premise 1 (the question about an entry): 4 of 4 rounds passed; 1000000 calls, 11308 moves, 1000000 times a symbolic link, 0 times no answer, at most 0 in a row; the runs by their length: none
pero-platform: premise 2 (one hold of a link): 4 of 4 rounds passed; 400000 holds, 49915 moves, 200374 times the text a, 199626 times the text b; no answer: 0 times the open, 0 times the handle about itself, 0 times the text, 0 times the flags, at most 0 holds in a row; the runs by their length: none
pero-platform: premise 3 (a link that is held): 20000 replacements, 0 new links with the held number, 0 changes of the held link, 0 times no answer for its text
pero-platform: premise 4 (a file whose name is replaced): 4 of 4 rounds passed; 400000 calls, 49357 moves; the question: 400000 times a regular file, 0 times no answer, at most 0 in a row, the runs by their length: none; the open: 199868 times the file x, 200132 times the file yy, 0 times no answer, at most 0 in a row, the runs by their length: none
```

The lines of the premises 1, 2 and 4 have the form of 7.3 of `spec.md` and end with the runs, which are `none` on macOS 27. The lines printed inside `scripts/check.sh` had the same form, every count of no answer 0 (premise 2 there: 50313 moves).

### Case 34: the lines of the swap cases on the Mac, run 1, word for word

The temporary folder of the system line is left out.

```
platform_walk: the system: macos, version 27.3.1, build 26C91; processors 12; the folder of a round <temporary folder>
platform_walk: case 20: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 48478 moves, 49897 times the mode 0600, the size 2 and the bytes r1, 50103 times the mode 0644, the size 9 and the bytes r2-longer; the swapper waited 5 times for a call to return
platform_walk: case 21: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 47835 moves, 50053 times Bytes(x), 49947 times Bytes(y); the swapper waited 3 times for a call to return
platform_walk: case 22: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 62009 moves, 50150 times Bytes(r1a), 49850 times Bytes(r2b); the swapper waited 5 times for a call to return
platform_walk: case 23: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 84812 moves, 49816 times Bytes(r1a), 50115 times Bytes(r2b), 69 times Changed; the swapper waited 60 times for a call to return
platform_walk: case 24: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 84987 moves, 49737 times Bytes(r1a), 50263 times Bytes(r2b), 0 times Changed; the swapper waited 240 times for a call to return
platform_walk: case 25: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 83594 moves, 50026 times Bytes(sa), 49974 times Bytes(sb); the swapper waited 221 times for a call to return
platform_walk: case 26: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 19347 moves, 47976 times Bytes(file), 52024 times Bytes(two)
platform_walk: case 27: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 17059 moves, 49923 times Bytes(r1), 50077 times Bytes(r2)
platform_walk: case 28: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 36535 moves, 49820 times an Ok with is_folder() whose path() is <c>/r1/app, 50180 times an Ok with is_folder() whose path() is <c>/r2/app; the swapper waited 5 times for a call to return
```

Case 29 writes no line. The runner printed `test swapped::case_29_a_swapper_with_a_limit_makes_eight_moves_and_waits_for_a_call ... ok` in all three runs. The other lines were those of main: the cases 13 and 14 `did not run` without their variables, and case 10 `did not check: a walked path that is not UTF-8`.

The three runs, with the moves, the waits of the swapper in brackets and, for the cases 23 and 24, the count of `Changed`:

| Case | Run 1 | Run 2 | Run 3 |
| --- | --- | --- | --- |
| 20 | 48 478 (5) | 108 361 (22) | 50 457 (12) |
| 21 | 47 835 (3) | 53 389 (28) | 50 814 (2) |
| 22 | 62 009 (5) | 69 111 (81) | 62 724 (4) |
| 23 | 84 812 (60), 69 times `Changed` | 90 775 (45), 30 times `Changed` | 87 822 (86), 22 times `Changed` |
| 24 | 84 987 (240), 0 times `Changed` | 82 631 (5), 0 times `Changed` | 81 802 (29), 0 times `Changed` |
| 25 | 83 594 (221) | 82 295 (6) | 81 646 (373) |
| 26 | 19 347 | 18 784 | 21 007 |
| 27 | 17 059 | 12 564 (128 331 calls) | 12 388 (119 868 calls) |
| 28 | 36 535 (5) | 36 515 (5) | 34 934 (325) |

In every run the lines have the form of C6. The cases 20 to 25 and 28 end with the waits of the swapper, and in the cases 23 and 24 the waits stand behind the part about `Changed`. The paced cases 26 and 27 have no part about waits. Case 23 answered `Changed` 69, 30 and 22 times, which the case allows. In `scripts/check.sh` it answered 0 times, while the developer saw 35 and the acceptance test author saw 4, 3 and 1 on this Mac. The brief of the main session says that under load the count can reach some hundreds, and that main's own files do the same. The waits reached 373, below the thousand the brief names for load. No other swap case answered `Changed`.

## On Linux (case 35 and the whole workspace)

`docker run --rm --name pero-linux-it1-036`, image `ubuntu:26.04`, kernel 7.0.12-linuxkit, 12 processors, rustc 1.101.0. Root installed `build-essential curl tzdata python3 procps util-linux` and created the user `tester` (uid 1001). Every command ran as that user, under `timeout`, with `--locked --offline`. Volumes: `pero-linux-cargo` at `/cargo`, `pero-linux-ext4` at `/e`, with `TMPDIR=/e/it1-036/tmp` (the system line of `platform_walk` says `type ext4, source /dev/vda1`), and `pero-linux-target-137` at `/tgt`, with `CARGO_TARGET_DIR=/tgt/u036/t`. `--tmpfs /t:exec,mode=1777`. The worktree at 9d3ec76 was mounted read-only at `/src`, with the dashboard pages that the Mac check had just built in `crates/pero-dashboard/pages/dist/`. This is the first run of the final tree on Linux.

| Command | Result |
| --- | --- |
| `cargo test -p pero-platform --lib -- --nocapture` | `test result: ok. 121 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.31s`: the 119 that main has on Linux and the two new ones |
| `cargo test -p pero-acceptance --test platform_walk -- --nocapture` | `test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 45.68s`. Case 29 passed with its limited swapper |
| `cargo test --workspace --no-fail-fast` | Exit 0. 86 `test result:` lines, all `ok`. 4249 tests passed and 0 failed, summed over those lines: the 4252 of the Mac less the three unit tests of `pero-platform` that run only on macOS (124 against 121). Inside it, `pero-platform` `ok. 121 passed` and `platform_walk` `ok. 25 passed`, with lines of the same form as below |
| `cargo clippy --workspace --all-targets -- -D warnings` | Exit 0, no warning, `Finished` |

The temporary folder was empty after the runs.

### The premise lines on Linux, word for word

```
pero-platform: system linux, version 7.0.12-linuxkit, build -, 12 processors
pero-platform: premise 1 (the question about an entry): 4 of 4 rounds passed; 1000000 calls, 61203 moves, 1000000 times a symbolic link, 0 times no answer, at most 0 in a row; the runs by their length: none
pero-platform: premise 2 (one hold of a link): 4 of 4 rounds passed; 400000 holds, 273993 moves, 200033 times the text a, 199967 times the text b; no answer: 0 times the open, 0 times the handle about itself, 0 times the text, 0 times the flags, at most 0 holds in a row; the runs by their length: none
pero-platform: premise 3 (a link that is held): 20000 replacements, 0 new links with the held number, 0 changes of the held link, 0 times no answer for its text
pero-platform: premise 4 (a file whose name is replaced): 4 of 4 rounds passed; 400000 calls, 52411 moves; the question: 400000 times a regular file, 0 times no answer, at most 0 in a row, the runs by their length: none; the open: 208722 times the file x, 191278 times the file yy, 0 times no answer, at most 0 in a row, the runs by their length: none
```

### The lines of the swap cases on Linux, on ext4, word for word

The folder of the system line is left out.

```
platform_walk: the system: linux, kernel 7.0.12-linuxkit; processors 12; the folder of a round <temporary folder>; its mount /e, type ext4, source /dev/vda1, options rw,relatime
platform_walk: case 20: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 939687 moves, 202000 times the mode 0600, the size 2 and the bytes r1, 198000 times the mode 0644, the size 9 and the bytes r2-longer
platform_walk: case 21: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 912236 moves, 201248 times Bytes(x), 198752 times Bytes(y)
platform_walk: case 22: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 1264745 moves, 202290 times Bytes(r1a), 197710 times Bytes(r2b)
platform_walk: case 23 did not run: the volume of the temporary folder tells case apart
platform_walk: case 24 did not run: no second path to the temporary folder
platform_walk: case 25: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 1556620 moves, 198814 times Bytes(sa), 201186 times Bytes(sb)
platform_walk: case 26: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 107231 moves, 113316 times Bytes(file), 286684 times Bytes(two)
platform_walk: case 27: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 137742 moves, 202922 times Bytes(r1), 197078 times Bytes(r2)
platform_walk: case 28: 20 of 20 rounds passed; the numbers of the reader: 400000 calls returned, 755985 moves, 200720 times an Ok with is_folder() whose path() is <c>/r1/app, 199280 times an Ok with is_folder() whose path() is <c>/r2/app
```

No line on Linux has a part about waits: there the swapper of the cases 20 to 22, 25 and 28 never pauses (C4, C6). The runner printed `test swapped::case_29_a_swapper_with_a_limit_makes_eight_moves_and_waits_for_a_call ... ok` in both Linux runs of the target. The other lines were those of main on Linux: the cases 9, 11, 13 and 14 `did not run`.

## What was not run

- Anything on macOS 26 (cases 41 and 42: the publish session does those, spec section 12).
- `scripts/check.sh` inside the container. There, the dashboard build with bun and formatting did not run; the workspace ran with `cargo test` and the linter with `cargo clippy`, one command at a time from a script.
- `platform_walk` on tmpfs on Linux: case 35 names ext4.
- The seeded faults and the stand-in (cases 26 and 27): they are the code reviewer's.
- The binary by hand. The task changes only test code, comments and documents in `pero-platform`, and nothing it does can be reached through `pero`.

## How the commands were run

- One simple command per call. Every `cargo` command on the Mac named the worktree with `--manifest-path`, so nothing was written in the main checkout.
- `ls -d ~/.pero`, at the start and at the end: the folder does not exist. `df -h /System/Volumes/Data`: 46 GiB free at the start and 44 GiB before the container run.
- The container ran twice, with `docker run --rm` and the name `pero-linux-it1-036`: once for the tests and once for `cargo clean` of `/tgt/u036/t`, which removed 21949 files, 10.8 GiB. The scripts are `target/it1-036/it1-036-linux.sh` and `target/it1-036/it1-036-linux-user.sh`; neither deletes anything except through `cargo clean`.
- After the runs `pgrep -fl "pero wrapper|pero daemon|platform_walk"` showed nothing. `docker ps -a` showed no container of this session; the container of another session was left alone.
- No command was refused. Nothing was pushed, no pull request was opened, and no workflow was started.

## Leftovers

All under `target/`, which git ignores, or on the volumes of the loop. They can only be removed with `rm`, so they stay:

- `target/it1-036/out/`: the outputs of the runs.
- `target/it1-036/it1-036-linux.sh` and `target/it1-036/it1-036-linux-user.sh`.
- `target/it1-036/doc/`: the scratch documentation build folder of case 32, emptied with `cargo clean` (568 files, 81 MiB).
- `crates/pero-dashboard/pages/dist/` and `target/debug/`: the output of the check in the worktree. It is ignored by git and not cleared, because `cargo clean` of the worktree would also remove the scratch folders of the other sessions of this task.
- On the volume `pero-linux-ext4`: the empty folder `it1-036/tmp`.
- On the volume `pero-linux-target-137`: the folder `u036`, whose build folder `t` was removed by `cargo clean`.
