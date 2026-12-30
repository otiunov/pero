# 026-platform-open-swap-answer: notes

## Design 1

Design, iteration 1. It was paused by the person on 2026-12-30 with a draft (commit 0a91359) and finished after the resume. The result is `spec.md`, `test-cases.md`, `frozen-change.diff` and the section `## 026-platform-open-swap-answer` of `docs/open-questions.md`. No file under `crates/` or `tests/` and no file of another task’s folder was changed by the design.

### The verdict in short

A wrong expectation on Linux, not a fault of the function. The cause is not established: the verdict rests on reading and elimination, not on a reproduction (specification, section 3). The function does not change. The frozen cases 24 and 25 allow one answer more on Linux, a new strict case 44 moves two files by hard links, every swap case is 20 rounds on Linux and 2 on macOS, and every case prints its numbers in every run.

### What was read

`CLAUDE.md`; the role file; all of `tasks/135-config-secrets-open/` (the specification, the test cases, both design reviews, the code review, the integration report, the notes, `draft-136.md`); `crates/pero-platform/src/open.rs`, `src/sys/mod.rs`, `src/os.rs`, `src/lib.rs`; the frozen target `tests/acceptance/tests/platform_open/` with `support/swap.rs`; `tests/acceptance/src/wait.rs`; `.github/workflows/check.yml` and `scripts/check.sh`; how 021 marked 013 and 019 marked 012; the concept, “Secrets”; the three logs in `target/evidence-026/`.

### The runner, from the three logs

Settled from the groups at the top of each log; the table is in section 2 of the specification. “Runner Image Provisioner” is `Hosted Compute Agent`, Version 20261207.648, in all three. “Runner Image” is Image `ubuntu-26.04`, Version 20261214.36.1, in all three. So the number that the task message gave as the version of the image is the version of the provisioner. The operating system is Ubuntu 26.04.1 LTS and the runner version 2.338.2 in all three. The failing run 52703623407 ran in Azure, westus; the passing run 52702606265 in AWS, us-east-1; the passing run 52698762829 in Azure, westus3. No log prints the kernel, the file system of `/tmp` or the number of processors; a search of the three logs for a kernel version, `nproc`, `tmpfs`, `ext4` and mount lines found nothing. The toolchain line names `x86_64-unknown-linux-gnu`.

### What was run

All on this Mac (Darwin 27.3, arm64, 12 processors, an ordinary user, load average between 2.5 and 25). Every program ran under `perl -e 'alarm shift; exec @ARGV' <seconds>`, with `TMPDIR` set to `target/design1-026/tmp`, and long output went to files in `target/design1-026/out/`. Nothing ran on Linux, nothing as the user 0, nothing used the network, no container tool was started, and no process was signalled.

The scratch workspace `target/design1-026/ws/` holds a stand-in crate with the library name `pero_platform`, whose `open_regular` calls the real crate or, when the environment variable `P026_FAULT` is set, a wrong shape of it (for `Follow` only):

- `look_nowait_look`: an open that does not wait, a look at the handle, then the values from a second look at the path.
- `look_wait_look`: the same with an open that may wait.
- `look_wait_handle`: an open that may wait, values from the handle.
- `nowait_path`: an open that does not wait, values from the path only.

and a stand-in acceptance crate whose test target is the frozen `platform_open`, changed by `target/design1-026/apply.py` from a byte copy of the files at 18f3b9d. `frozen-change.diff` in this folder is `diff -u` between that copy and the changed files, with the paths of the repository in its headers.

Results:

- The unchanged target in the scratch build: the three swap cases passed, 1.07 s.
- A first layout, rejected: the cases 24 and 25 by hard links, a new case by links, 10 rounds each. It passed, but took 11.32 s, 11.28 s, 6.86 s and 4.71 s for the four cases alone and 16.27 s together; and `look_nowait_look` was caught by the hard-link form of case 24 at the calls 19 to 630, by the hard-link form of case 25 at the calls 14 to 8 294 and once only at call 48 871, by the link case at the calls 11 to 72.
- The final layout, `frozen-change.diff`: the build gave no warning; `cargo clippy --offline -p pero-acceptance --all-targets -- -D warnings` with the `clippy.toml` of the worktree and `rustfmt --edition 2024 --check` both ended with 0, also after the last change of the diff (the comment of `Plan::moves_floor`).
- The final layout with the real function, each case alone, 2 rounds: case 24 in 0.90 s (40 000 calls, 6 883 moves, 0 times (c)); case 25 in 0.95 s; case 43 in 1.36 s; case 44 in 1.37 s (40 000 calls, 2 450 moves). The four together, 30 times: 30 of 30 passed (240 rounds), mostly 2.94 to 3.10 s, the slowest 4.18 s.
- The whole target in the scratch layout, 5 times, 2.96 to 3.00 s: the four swap cases and 22 other tests passed every time. Two tests fail there for reasons of the scratch layout and are unchanged files: case 14, because the path of its socket under `target/design1-026/tmp` is longer than a socket path may be, and case 26, because it reads the source of the crate by a path from the real acceptance crate. The lines of one run:

  ```text
  platform_open: case 24: 2 of 2 rounds passed; the numbers of the reader: 40000 calls returned, 9026 moves, 20027 times (a) Ok(0600, me, 10) whose file gives ten bytes x, 19973 times (b) Ok(0640, me, 20) whose file gives twenty bytes y, 0 times (c) on Linux only: NotRegular(Folder) with the path t/p
  platform_open: case 25: 2 of 2 rounds passed; the numbers of the reader: 40000 calls returned, 9126 moves, 19988 times (a) Ok(0600, me, 10) whose file gives ten bytes x, 20012 times (b) NotRegular(NamedPipe) with the path t/p, 0 times (c) on Linux only: NotRegular(Folder) with the path t/p
  platform_open: case 43: 2 of 2 rounds passed; the numbers of the reader: 342260 calls returned, 4006 moves, 5255 times (a) Ok(0640, me, 20) whose file gives twenty bytes y: the name was the file, 336353 times (b) NotRegular(Link) with the path t/p: the name was the link, 652 times (c) Io with the path t/p whose source has the number of a link in a circle
  platform_open: case 44: 2 of 2 rounds passed; the numbers of the reader: 40000 calls returned, 3043 moves, 20046 times (a) Ok(0600, me, 10) whose file gives ten bytes x, 19954 times (b) Ok(0640, me, 20) whose file gives twenty bytes y
  ```

- The final layout against the wrong shapes, 10 runs each unless said, every failure in the first round:
  - `look_nowait_look` against case 44: failed by an answer at the calls 36 to 909.
  - `nowait_path`: against 44 at the calls 14 to 48, against 24 at 5 to 26, against 25 at 9 to 29.
  - `look_wait_look`: against 44 at the calls 32 to 340, against 24 at 6 to 91; against 25, 2 runs, both ended by the watchdog after 60.01 and 60.03 s, the reader held in the open of the pipe.
  - `look_wait_handle`: against 24 and against 44, 2 runs each, passed, as it must, because its values are of the handle; against 25, 2 runs, both ended by the watchdog after 60.01 s.
- `git apply --check tasks/026-platform-open-swap-answer/frozen-change.diff` from the root of the worktree: exit 0. Nothing was applied.
- `target/design1-026/check-texts.py` counts, for every code block of the specification, how often its text stands in the file it speaks of. Every old text of sections 5, 6 and 8 stands exactly once in its file at 18f3b9d, and every new text of section 6 stands exactly once in the changed copy.

Not run: `scripts/check.sh`; the changed target in its real place, since no frozen file was changed; the wrong shapes under a staged heavy load; anything on Linux.

### For the next roles (iteration 1; replaced by “For the next roles” of Design 2 below)

- **The acceptance test author** changes the three files of section 6 and no other. `git apply tasks/026-platform-open-swap-answer/frozen-change.diff` from the root of the worktree gives exactly the text that was measured; a departure in an added line is recorded here.
- **The developer** changes the documentation comment of `open_regular` (section 5) and the two documents of 135 (section 8), character for character. `check-texts.py` shows how the texts of section 8 can be checked against the files.
- **The developer session that publishes** copies the four lines of the Linux run into this file and into its report, with the number of times (c) came, and the lines on the kernel and the file system if the check prints them (case 56). A red check by a swap case is read against the table of section 9.3 and is not rerun to make it pass (case 57).
- **The main session**: the three files are frozen files of 135; after step 2a their recorded commit is that of 026. The step that prints the runner (section 13, point 2) is its own to add, and is most useful before the publish of this task.

### Scratch and leftovers

- `target/design1-026/`, 290 MB, ignored by git: the scratch workspace with its own build output, `apply.py`, `check-texts.py`, `run-faults.sh`, `orig-platform_open/` (the byte copy of the frozen target at 18f3b9d), `out/` (the outputs of every build and run, the two summaries of the wrong shapes, the diff) and the empty `tmp/`. Left in place, as the task asks; nothing in it has to be removed with `rm`, and it goes with the worktree.
- `target/evidence-026/`, 1.2 MB: the three logs, only read.
- Processes: after the last run, `pgrep -fl "platform_open|run-faults|design1-026"` printed nothing. Nothing was killed.

## Design 2

Design, iteration 2 of at most 3, on `design-review-1.md` (changes requested: no P0, no P1, three P2, nine P3). The result is the changed `spec.md`, `test-cases.md` and `frozen-change.diff`, this section, and the section `## 026-platform-open-swap-answer` of `docs/open-questions.md`. No file under `crates/` or `tests/` and no file of another task’s folder was changed by the design. The numbers of the statements and cases of iteration 1 are kept; new are D10 to D12, S11 to S14, P4, the cases 58 to 60, the changes main-4, main-5, swapped-10 and swapped-11, the amendments 8.1 (k) and (l) and 8.2 (m), and the assumptions A9 to A11.

### The findings, one line each

1. **P2, the texts said more than was seen.** Closed. Every text now keeps apart what was seen (a link at the last part of the path that is replaced: `NotRegular` with `Folder`, nothing handed out) and what is read from the sources of Linux and was not seen (a replaced link above the last part: `Io` with `NotFound`, another refusal, or an `Ok` of the file of that name under the folder of the link or under `/`). Where: the new decision D10; section 5 (the third limit of the comment, now ten lines); 8.1 (b) K5, which names three instances and no longer says that an `Ok` is never touched; 8.1 (g) the note for 136, which says both and leaves to 136 what its callers do with `NotFound` in a reload; 8.1 (h) the note for 115, which names the condition and does not state it as a fact; 8.1 (i) the new point of section 12 of 135; section 10, where the advice for 232 and 302 is a condition on the operator; 3.4, now marked as read from the sources, with files and lines, and with what is not verified; 3.5 and the points for the person, where the wrong file is the rest of the path under another folder and no longer “the target path, cut short”; “Agreement” in section 4.
2. **P2, the facts of the runner were left to CI.** Closed. The swap support prints them itself (D11, S12, S13): on Linux, once in a run of the target, one line directly to standard error with the kernel release, the processors and the mount that holds the folder of a round, with its mount point, type, source and options; `std` only, no `cfg`, no new dependency, no change of CI; a failed read is written as its error and fails nothing. Where: section 6 (main-5, swap-3, swap-6, swap-10, swap-12) and `frozen-change.diff`; T1 of 135 (8.1 (k)) and its short form (8.2 (m)) and the header of `main.rs` get one sentence each; case 56 expects the line, case 59 tests its text on both systems, case 60 reads the function. The last sentence of W1 and the old point 2 of section 13 are gone; section 1, 3.6, 6.4 and 9.2 follow.
3. **P2, P2 and case 56 asked for a commit after the push.** Closed. The four lines of the cases, the count of (c) and the line of the system go into the report of the publishing session, and the main session records them on the board; `notes.md` is not named, and P2 says that nothing is committed after the push. Where: P2, the first two rows of 9.3, 9.4, section 11, the cases 56 and 57.
4. **P3, the Linux branch of `folder_on_linux` held by reading alone.** Closed in the frozen change: case 58 gives the judge built answers (the answer (c), the five other kinds, four other paths, an `Io`, an `Ok`) and expects `Some(2)` on Linux and `None` on macOS for the first, `None` for the rest (D12, swapped-10).
5. **P3, the answer (c) has no bound.** Closed in words, not in a test: statement P4, a row of 9.3 and a point of 9.4 make a count above one in a thousand calls of a case a finding; 6.4 says why a cap in a test was not taken (the rate is unknown and may be a property of the host).
6. **P3, the line of a case written in pieces.** Closed in the frozen change: the line is built whole with its line feed and written with one `write_all` (D6, S11, swap-10, case 51).
7. **P3, no row for a round that fails in its own setup.** Closed: a row of 9.3 (not rerun, a finding against the test support, with the error and the line of the system), named in P3 and in case 57; one more row for a failing case 58 or 59.
8. **P3, the 99.8 % rested on an equal chance.** Closed in words: 9.2 says that 20 is a number of the budget (2 to 4 s on the runner), that 40 rounds meet (c) about 57 times at the rate of the failing run and maybe never on a quiet host; the figures 99.8 % and 95 % are gone, here and in `docs/open-questions.md`.
9. **P3, “the system was seen to open a folder”.** Closed: seen is the answer. Section 5, 8.1 (b), (i) and (j), swap-2 and swapped-2 say “was seen to be answered as a folder” or name the answer; “the next call is right” is gone from every text.
10. **P3, a weak reason in D2.** Closed: the sentence on the second open for a real folder is gone; the rejection now ends with what it does not do for a link above the last part.
11. **P3, “The three cases” in “Load” of 135.** Closed: amendment 8.1 (l), named in the pointer paragraph of 8.1 (a); case 48 counts twelve places.
12. **P3, the notes for 136 are on this branch only.** The main session’s, and on the board already. Section 10 says it in the note for 136, so that the next reader of the specification finds it.

### What was read in addition

`design-review-1.md` in full. The kernel sources that the review left in `target/dr1-026/kernel-v7.0/` (Linux v7.0; read only, nothing changed there): in `fs_namei.c` `pick_link` (lines 2004 to 2084), `link_path_walk` (from 2575), `open_last_lookups` (from 4541), `try_to_unlazy` (930 to 957) and `complete_walk` (from 1045), `legitimize_links` (882 to 897); in `fs_ext4_inode.c` `ext4_evict_inode` (255 to 263); in `fs_ext4_namei.c` `ext4_symlink` (from 3354); in `fs_dcache.c` `dentry_unlink_inode` (450); in `mm_shmem.c` `shmem_symlink` (from 4104). They say what the review says; section 3.4 cites them. Of the files of the runner image in `target/dr1-026/runner-image/`, the two places that 3.4 names: line 8 of `readme.md` (the kernel versions) and lines 115 to 118 of `configure-environment.sh` (`systemctl mask tmp.mount`, with its comment). The concept, “Access to spaces”, for the sentence on developers who share a daemon. The board, read only, for what 232 and 302 are.

### What was run

All on this Mac (Darwin 27.3, arm64, 12 processors, an ordinary user, load average between 4 and 31). Every program ran under `perl -e 'alarm shift; exec @ARGV' <seconds>`, with `TMPDIR` set to `target/design2-026/tmp`, and long output went to files in `target/design2-026/out/`. Nothing ran on Linux, nothing as the user 0, nothing used the network, no container tool was started, and no process was signalled.

The scratch workspace `target/design2-026/ws/` is that of iteration 1 with one addition: its stand-in of `pero_platform` has a copy of `Platform` whose `current()` answers `Linux` or `Macos` when the environment variable `P026_PLATFORM` says so, and what the real crate answers otherwise. `target/design2-026/apply.py` makes the changed target from a byte copy of the frozen files at 18f3b9d (taken with `git show`, compared with `cmp`); `frozen-change.diff` in this folder is `diff -u` between that copy and the changed files, with the paths of the repository in its headers.

With the text of `frozen-change.diff` as it is committed (`run-final.sh`, summary in `out/final-summary.txt`):

- The build gave no warning. `cargo clippy --offline -p pero-acceptance --all-targets -- -D warnings` with the `clippy.toml` of the worktree ended with 0 for this host and with `--target x86_64-unknown-linux-gnu`. `rustfmt --edition 2024 --check` of the target ended with 0; no line of the three files is longer than 100.
- The whole target, 3 runs, 3.01 to 3.17 s: 28 passed and 2 failed each time. The two are case 14 (its socket path under the scratch folder is too long) and case 26 (it reads the crate source by a path of the real acceptance crate): the scratch layout, unchanged files, as in iteration 1. Four lines of the cases with `2 of 2 rounds passed`, no line of the system.
- The four swap cases with the cases 58 and 59 (`swapped::`), the real answer of `Platform`, 20 runs: 20 of 20 passed with 6 tests, 2.98 to 3.73 s; each run four lines of the cases, (c) 0 times, no line of the system.
- The same six tests on the branch for Linux (`P026_PLATFORM=linux`), 3 runs: 3 of 3 passed, 31.9 to 36.3 s; each run four lines with `20 of 20 rounds passed`, (c) 0 times, and exactly one line of the system. Neither text of `/proc` exists on macOS, so the line shows the wording of a failed read: `platform_open: the system: kernel not read: No such file or directory (os error 2); processors 12; the folder of a round <worktree>/target/design2-026/tmp/.tmpB6PkBO; its mount not read: No such file or directory (os error 2)`.
- Wrong shapes of the function, 3 runs each, every failure in the first round: `look_nowait_look` against case 24 at the calls 9 to 94, against 44 at 1 to 501; `nowait_path` against 24 at 5 to 6, against 25 at 8 to 67, against 44 at 19 to 33; `look_wait_handle` against 24 and against 44 passed, as it must.
- `git apply --check tasks/026-platform-open-swap-answer/frozen-change.diff` from the root of the worktree: exit 0, nothing applied. `git apply --numstat`: `main.rs` 15 added and 7 removed, `support/swap.rs` 205 and 20, `swapped.rs` 220 and 11; 440 and 38 in all.
- `target/design2-026/check-texts.py`: every old text of sections 5, 6 and 8 stands exactly once in its file at 18f3b9d, and every literal new text of section 6 exactly once in the changed copy.

Before the last three sentences of comments were reworded (the header of `main.rs` and of `swapped.rs`; no line of code changed after it):

- Six wrong forms of the test support, staged one at a time by `target/design2-026/mutate.py` in the scratch copy and run against the cases 58 and 59 on both branches: a judge without the question to `Platform` failed case 58 on the branch for macOS (`case 58: the answer (c)`); a judge that takes a folder above `t/p`, and one that takes any kind, failed it on the branch for Linux (`a folder with the path /t`, `a named pipe`); a choice of the first of two mounts, a comparison of the mount point by letters, and a release with its line feed failed case 59 on both branches. `apply.py` put the proposed text back, and the build after it is the one of the runs above.
- 10 runs of `swapped::` on the branch for macOS and 3 on the branch for Linux passed in the same way (3.0 to 3.8 s; 36 to 38 s).

A slip, recorded: one loop passed the shape and the case as one word, so 21 runs ended at once with `P026_FAULT: unknown shape` and say nothing. Their outputs are the files `out/fault-<shape> <case>--N.txt`; the runs were repeated correctly (`out/shape-*` and `out/final-shape-*`).

Not run: `scripts/check.sh`; the changed target in its real place, since no frozen file was changed; anything on Linux, so the two reads of `/proc` have never run with a real kernel behind them; the shapes that wait in the open of a pipe (iteration 1 ran them; nothing they meet changed).

**How the macOS run shows what the line does, and what holds the branch for Linux.** On macOS the line is not written: 23 of 23 runs with the real `Platform` hold no line that begins with `platform_open: the system`. With the stand-in answering `Linux` the same binary writes it exactly once a run, and with both texts missing it writes their errors and no test fails. The text of the line, with the choice of the mount, is tested on both systems by case 59; the judge of the third answer by case 58, whose first check differs by system; the function that reads and writes, `write_the_system`, by the reading of case 60, by the lint for `x86_64-unknown-linux-gnu`, and by the line in the log of the one Linux run (case 56).

### For the next roles

- **The acceptance test author** changes the three files of section 6 and no other. `git apply tasks/026-platform-open-swap-answer/frozen-change.diff` from the root of the worktree gives exactly the text that was run; a departure in an added line is recorded here. The target then has 30 tests.
- **The developer** changes the documentation comment of `open_regular` (section 5) and the two documents of 135 (section 8), character for character. `check-texts.py` shows how the texts of section 8 can be checked against the files.
- **The developer session that publishes** copies the five lines of the Linux run, four of the cases and one of the system, into its report, with the number of times (c) came, and writes nothing into this file and commits nothing after the push (P2, case 56). A red check by a test of the target is read against the table of section 9.3 and is not rerun to make it pass (case 57).
- **The main session** records the five lines on the board. The three files are frozen files of 135; after step 2a their recorded commit is that of 026. A designer of 136 who starts before the merge is given this specification (finding 12).

### Scratch and leftovers

- `target/design2-026/`, 427 MB, ignored by git: the scratch workspace with its own build output, `apply.py`, `mutate.py`, `check-texts.py`, `run-final.sh`, `orig-platform_open/` (the byte copy of the frozen target at 18f3b9d), `out/` (139 files: the outputs of every build and run, the diff, and the 21 outputs of the slip above) and the empty `tmp/`. Left in place; it goes with the worktree.
- `target/design1-026/`, 290 MB: the scratch of iteration 1, unchanged in this iteration.
- `target/dr1-026/`, 441 MB: the scratch of design review 1, only read. `target/evidence-026/`, 1.2 MB: the three logs, only read.
- Processes: after the last run, `pgrep -fl "platform_open|run-final|design2-026"` printed nothing. Nothing was killed.
