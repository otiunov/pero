Verdict: approved

# 034-platform-open-macos-26: integration 1

Integration iteration 1, on the head da2926e of the task branch (code review 1, approved), on main 76c2cb5; `git merge-base --is-ancestor origin/main HEAD` exits 0. Nothing failed, so there is no finding, no flaky test and no failure in merged code. Every scratch file is under `target/it1-034/` in the worktree.

## Before anything

- `ls -d ~/.pero`: no such folder.
- `df -h /System/Volumes/Data`: 103 GiB free at the start; 96, 80 and 78 GiB before the three container runs.

## macOS

macOS 27.3.1 (Darwin 27.3.0, arm64), an ordinary user, rustc 1.101.0, in the worktree.

1. `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first: `test result: ok. 1 passed; 0 failed; … 46 filtered out`.
2. `scripts/check.sh`, once, whole (case 67): exit 0, `==> all checks passed`.
   - **93 lines that begin `test result:`**, together 3 930 passed, 0 failed, 0 ignored; 16 of them are targets with no test (`ok. 0 passed`). The notes are right with 93. Finding 8 of code review 1 is not reproduced: the check outputs of the acceptance step (`target/acc-034/check-1.txt`), of development 1 (`target/dev1-034/check.txt`) and of code review 1 (`target/cr1-034/check.txt`) hold 93 such lines each, as this one does. 78 is not the count of any of them.
   - `platform_mode`: 27 passed, its case 25 (`source::case_25_the_comment_of_open_regular_holds_the_new_third_limit`) among them. `platform_open`: `ok. 31 passed; 0 failed`, its case 26 and case 61 among them.
   - The lines of the swap cases of `platform_open`, as printed:
     - case 24: `2 of 2 rounds passed; the numbers of the reader: 40000 calls returned, 6720 moves, 19946 times (a) Ok(0600, me, 10) whose file gives ten bytes x, 20054 times (b) Ok(0640, me, 20) whose file gives twenty bytes y, 0 times (c) on Linux only: NotRegular(Folder) with the path t/p, 0 times (d) on macOS only: Io with the path t/p whose source is an error of the system of the kind InvalidInput`
     - case 25: `2 of 2 rounds passed; the numbers of the reader: 40000 calls returned, 6855 moves, 19124 times (a) Ok(0600, me, 10) whose file gives ten bytes x, 20876 times (b) NotRegular(NamedPipe) with the path t/p, 0 times (c) on Linux only: NotRegular(Folder) with the path t/p, 0 times (d) on macOS only: Io with the path t/p whose source is an error of the system of the kind InvalidInput`
     - case 43: `2 of 2 rounds passed; the numbers of the reader: 294427 calls returned, 4009 moves, 6329 times (a) Ok(0640, me, 20) whose file gives twenty bytes y: the name was the file, 287478 times (b) NotRegular(Link) with the path t/p: the name was the link, 620 times (c) Io with the path t/p whose source has the number of a link in a circle`
     - case 44: `2 of 2 rounds passed; the numbers of the reader: 40000 calls returned, 3145 moves, 19846 times (a) Ok(0600, me, 10) whose file gives ten bytes x, 20154 times (b) Ok(0640, me, 20) whose file gives twenty bytes y`
3. Case 66: `cargo test -p pero-acceptance --test platform_open`, 20 times in a row, one command per run, each under `timeout 900`, the output of run N in `target/it1-034/open-NN.txt`. Every run: `test result: ok. 31 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`, and four lines of the swap cases with `2 of 2 rounds passed`; the lines of the cases 24 and 25 end with the counts of (c) and (d).

   | Run | Case 24: calls, moves, (a), (b), (c), (d) | Case 25: calls, moves, (a), (b), (c), (d) |
   | --- | --- | --- |
   | 1 | 40 965, 6 070, 20 773, 20 192, 0, 0 | 43 349, 6 002, 20 024, 23 325, 0, 0 |
   | 2 | 42 615, 6 007, 21 105, 21 510, 0, 0 | 44 610, 6 010, 21 681, 22 929, 0, 0 |
   | 3 | 44 528, 6 047, 22 694, 21 834, 0, 0 | 45 297, 6 026, 20 502, 24 795, 0, 0 |
   | 4 | 41 273, 6 143, 19 780, 21 493, 0, 0 | 43 069, 6 025, 19 722, 23 347, 0, 0 |
   | 5 | 41 644, 6 023, 20 488, 21 156, 0, 0 | 44 412, 6 028, 20 914, 23 498, 0, 0 |
   | 6 | 40 000, 6 211, 20 230, 19 770, 0, 0 | 42 303, 6 034, 19 626, 22 677, 0, 0 |
   | 7 | 41 470, 6 016, 20 952, 20 518, 0, 0 | 44 458, 6 037, 20 022, 24 436, 0, 0 |
   | 8 | 40 774, 6 038, 20 038, 20 736, 0, 0 | 43 781, 6 033, 20 361, 23 420, 0, 0 |
   | 9 | 41 211, 6 021, 20 741, 20 470, 0, 0 | 44 711, 6 029, 19 894, 24 817, 0, 0 |
   | 10 | 40 000, 6 514, 20 353, 19 647, 0, 0 | 40 287, 6 015, 19 198, 21 089, 0, 0 |
   | 11 | 40 969, 6 058, 20 452, 20 517, 0, 0 | 42 747, 6 017, 20 233, 22 514, 0, 0 |
   | 12 | 40 145, 6 135, 19 097, 21 048, 0, 0 | 41 346, 6 088, 18 564, 22 782, 0, 0 |
   | 13 | 41 618, 6 024, 20 247, 21 371, 0, 0 | 43 678, 6 019, 20 548, 23 130, 0, 0 |
   | 14 | 42 141, 6 111, 21 290, 20 851, 0, 0 | 42 700, 6 020, 20 166, 22 534, 0, 0 |
   | 15 | 41 095, 6 049, 20 269, 20 826, 0, 0 | 40 420, 6 018, 18 858, 21 562, 0, 0 |
   | 16 | 41 205, 6 024, 20 097, 21 108, 0, 0 | 43 073, 6 013, 20 982, 22 091, 0, 0 |
   | 17 | 41 610, 6 017, 21 517, 20 093, 0, 0 | 44 821, 6 025, 20 690, 24 131, 0, 0 |
   | 18 | 40 000, 6 764, 19 902, 20 098, 0, 0 | 40 000, 6 223, 19 540, 20 460, 0, 0 |
   | 19 | 40 000, 6 880, 20 314, 19 686, 0, 0 | 40 000, 6 150, 18 043, 21 957, 0, 0 |
   | 20 | 40 000, 6 348, 19 953, 20 047, 0, 0 | 40 000, 6 241, 18 922, 21 078, 0, 0 |

   On macOS 27.3.1 the answer (d) came 0 times in 823 263 calls of case 24 and 0 times in 855 062 calls of case 25 over the 20 runs, and 0 times in the check. The cases 43 (between 262 766 and 368 272 calls, 4 003 to 4 016 moves) and 44 (40 000 calls each) passed in every run.
4. Case 68: `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0, no warning.

## Linux, case 70

Three containers, each `docker run --rm` with a name that starts `pero-linux-it1-034`, image `ubuntu:26.04` on arm64, kernel 7.0.12-linuxkit, rustc 1.101.0. The worktree was mounted read-only as `/src`; the volumes `pero-linux-cargo` at `/cargo`, `pero-linux-ext4` at `/e` (own folder `/e/it1-034`) and `pero-linux-target-137` at `/tgt` (build folder `/tgt/u034/t`); a tmpfs at `/t` (`exec,mode=1777`). No other mount, flag or capability. The setup (`apt-get install -y build-essential curl tzdata python3`, the user) ran as the root of the container; the build and the tests as the ordinary user `pero` (id 1001), with `--locked --offline`, each command under `timeout`. The scripts are `target/it1-034/linux/run.sh` and `user.sh`, after the models of the acceptance step and of code review 1; the outputs are `target/it1-034/linux/full.txt`, `cpus2.txt` and `clean.txt`.

1. **First container, 12 processors.** `cargo clean` with `CARGO_TARGET_DIR=/tgt/u034/t` first: `Removed 3010 files, 1.1GiB total`, so nothing of a seeded build of an earlier step was left. Then, with `TMPDIR=/e/it1-034` on ext4:
   - `cargo test --workspace --locked --offline --no-fail-fast`: exit 0. 93 `test result:` lines, 3 924 passed, 0 failed, 0 ignored. In it `platform_open`: `ok. 31 passed; 0 failed`, and the line of the system `kernel 7.0.12-linuxkit; processors 12; the folder of a round /e/it1-034/.tmpAJ07LN; its mount /e, type ext4, source /dev/vda1, options rw,relatime and rw,discard`.
   - Then `cargo test --locked --offline -p pero-acceptance --test platform_open -- --nocapture` five times on ext4 (`TMPDIR=/e/it1-034`) and five times on tmpfs (`TMPDIR=/t`).
2. **Second container, `--cpus 2`** (the cgroup limit `200000 100000`; `nproc` and the line of the system say 2 processors): the same target once on ext4 and once on tmpfs.
3. **Third container**: `cargo clean` with `CARGO_TARGET_DIR=/tgt/u034/t`: `Removed 17826 files, 9.0GiB total`.

Every run of the target: `test result: ok. 31 passed; 0 failed`, four lines with `20 of 20 rounds passed`, case 61 passed.

| Run | Mount | Case 24: calls, moves, (c), (d) | Case 25: calls, moves, (c), (d) | Case 43: calls, (c) of 43 | Case 44: calls, moves |
| --- | --- | --- | --- | --- | --- |
| In the workspace run | ext4 | 400 000, 111 731, 0, 0 | 400 000, 107 621, 3, 0 | 400 000, 14 060 | 400 000, 205 793 |
| ext4-1 | ext4 | 400 549, 99 595, 2, 0 | 402 885, 89 703, 2, 0 | 400 000, 12 826 | 400 000, 185 131 |
| ext4-2 | ext4 | 400 000, 110 833, 3, 0 | 405 356, 91 017, 1, 0 | 401 486, 14 064 | 400 000, 182 843 |
| ext4-3 | ext4 | 400 000, 104 722, 5, 0 | 410 110, 89 378, 4, 0 | 400 000, 12 188 | 400 000, 183 301 |
| ext4-4 | ext4 | 426 163, 96 905, 2, 0 | 443 168, 92 420, 5, 0 | 423 874, 9 710 | 400 000, 190 500 |
| ext4-5 | ext4 | 459 223, 92 495, 4, 0 | 439 753, 94 265, 4, 0 | 485 443, 8 441 | 400 000, 211 115 |
| tmpfs-1 | tmpfs | 400 000, 290 338, 0, 0 | 400 000, 263 108, 0, 0 | 400 000, 23 491 | 400 000, 386 470 |
| tmpfs-2 | tmpfs | 400 000, 294 423, 0, 0 | 400 000, 255 780, 0, 0 | 400 000, 24 345 | 400 000, 381 562 |
| tmpfs-3 | tmpfs | 400 000, 296 936, 0, 0 | 400 000, 262 118, 0, 0 | 400 000, 26 081 | 400 000, 349 876 |
| tmpfs-4 | tmpfs | 400 000, 293 872, 0, 0 | 400 000, 253 879, 0, 0 | 401 012, 20 389 | 400 000, 367 245 |
| tmpfs-5 | tmpfs | 400 000, 316 765, 0, 0 | 400 000, 274 331, 0, 0 | 400 000, 25 962 | 400 000, 396 842 |
| cpus2-ext4 | ext4, 2 processors | 400 000, 103 924, 2, 0 | 404 286, 91 485, 2, 0 | 400 000, 18 295 | 400 000, 214 883 |
| cpus2-tmpfs | tmpfs, 2 processors | 400 000, 301 028, 0, 0 | 400 000, 276 252, 0, 0 | 400 000, 37 303 | 400 000, 397 600 |

The lines of the system: on ext4 `kernel 7.0.12-linuxkit; processors 12` (2 in the second container) `; … its mount /e, type ext4, source /dev/vda1, options rw,relatime and rw,discard`; on tmpfs `… its mount /t, type tmpfs, source tmpfs, options rw,nosuid,nodev,relatime and rw`.

On Linux the answer (d) came 0 times in every run, in about 5.3 million calls of each of the cases 24 and 25. The answer (c) of 026 came on ext4 only: 18 times in case 24 and 21 times in case 25 over the seven ext4 passes, never on tmpfs.

The Linux workspace has 3 924 tests and the macOS check 3 930; the difference of 6 was not looked into (most likely tests that are built for one system only); the branch changes no test outside `platform_open`, which has 31 tests on both systems. Both counts have 0 failed.

## The tree

- Freeze: `git diff --exit-code ebbf824 HEAD -- tests/acceptance/`: exit 0.
- `git diff --name-status origin/main...HEAD -- tests/acceptance/`: exactly `M tests/acceptance/tests/platform_open/main.rs`, `M tests/acceptance/tests/platform_open/support/swap.rs`, `M tests/acceptance/tests/platform_open/swapped.rs`, the three files that `notes.md` lists.
- Case 69: `git diff --stat origin/main...HEAD`: 15 files, which are the files of W1: the three frozen files, `crates/pero-platform/src/open.rs`, the four documents of section 9, the task folder, and `docs/open-questions.md`, in which only the section `## 034-platform-open-macos-26` was added.
- Trial merge with task 139: `git merge-tree --write-tree --name-only task/139-config-links-macos-26 HEAD` (139 at b5f9046): exit 0, the tree ebf554f5621977fc0fe57bbee3cb3927f705874d, no conflicted file. Nothing was merged.

## Not run

- Nothing on macOS 26: no machine of the loop has it, so the answer (d) never came here and the widened branch of the judges ran only through case 61. Whether the cases 24 and 25 pass where the fault was seen is first known from the run of `check-macos` on the pushed branch (case 72), which is the publish session's; no GitHub workflow was started, run again or cancelled.
- The cases of kind R (62 to 65) are the code reviewer's and were not repeated.

## Leftovers

Nothing of these can be removed without `rm`; all of it in the worktree is ignored by git and goes with the worktree:

- `target/it1-034/` in the worktree: `summary.py` (reads the outputs, writes nothing), `case67.txt`, `check.txt`, `open-01.txt` to `open-20.txt`, `clippy-linux.txt`, and `linux/` with `run.sh`, `user.sh`, `full.txt`, `cpus2.txt` and `clean.txt`.
- The build output of the worktree in `target/` stays for the publish.
- On the volume `pero-linux-ext4`: the empty folder `it1-034`.
- On the volume `pero-linux-target-137`: the folder `u034` with the two output files `linux-ext4.txt` and `linux-tmpfs.txt` of the acceptance step, not this step's. The build folder `u034/t` was cleared with `cargo clean`.

No container is left: the three were started with `--rm` and ended by themselves. No image, volume or other container was touched.

`ls -d ~/.pero` at the start and at the end of the session: no such folder, both times.
