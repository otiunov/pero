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

## Design 3

Design iteration 3, on `design-review-2.md`: changes requested, one P2 and seven P3. It is the last iteration that the limit allows, so the change is words only. No line of `frozen-change.diff` changed, section 6 of the specification is the committed text byte for byte, and no test of the target was run again. Every number is kept. Added: the first place of section 5, the amendments 8.1 (m) and (n), and section 14.

### The findings of design review 2, one line each

| Finding | What was done | Where |
| --- | --- | --- |
| 1 (P2). Two sentences still say that an `Ok` is never affected | Both amended, each with an old and a new text. Then every file that speaks of `open_regular` was searched for the same claim; the list is below | Specification, section 5, the first place; 8.1 (m); D10; F2; cases 46 and 48 |
| 2 (P3). C1 of 135 says “the one that the path named at the open” | Closed with finding 1: C1 says “the one that the system opened for the path” | 8.1 (n); the pointer paragraph 8.1 (a) |
| 3 (P3). Case 59 does not hold the longest mount point against the last matching line | Left for the backlog: one more line in the built text of case 59 is a line of code in the diff | Section 14 |
| 4 (P3). The row of 9.3 for another file system asks too much | Closed: the row is for any type other than ext4, whether or not (c) came | 9.3 |
| 5 (P3). “Replaced” should be “replaced or removed” in the condition on the operator | Closed. The condition names both everywhere it is stated, and the two texts that describe the mechanism say, in their half that is read from the sources, that a link which is removed is given up in the same way. The lines of the sources were read for it: `fs/namei.c`, `vfs_unlink`, line 5491; `fs/dcache.c`, `d_delete`, lines 2517 to 2536. The step between them, `d_delete_notify`, is in a header that is not in the worktree and was not read | D10; section 5, the third limit; 8.1 (g), (h), (i); section 10; section 13, A9 and point 2 for the person; scope; `docs/open-questions.md` |
| 6 (P3). How the judges call `folder_on_linux` is held by reading alone | The words of case 49 name the two checks. A test of it needs a seam in the judges, which is code of the diff: left for the backlog | Case 49; section 14 |
| 7 (P3). The pointer paragraph of 8.2 (a) does not name the paragraph of 8.2 (e) | Closed | 8.2 (a) |
| 8 (P3). Three layouts in which the line of the system names another mount | Left for the backlog and said in the specification: matching them changes `mount_of`, and naming what `available_parallelism()` reads changes the header of `main.rs`, both lines of the diff | Section 14 |

### The pairs of old and new text that iteration 3 added

1. **Section 5, the first place**: `crates/pero-platform/src/open.rs`, lines 160 to 162 at 18f3b9d. Old: “… and with `Refuse` a link can then be an `Io`; a file that is handed out is never affected.” New: “… can then be an `Io`. A file that is handed out is always the file that the system opened, with the values and the bytes of that one file. For a symbolic link on the path that is replaced during the call, the third limit below applies on Linux, to the error and to the file that is opened.” Line 160 is quoted unchanged; two lines become four.
2. **8.1 (m)**: `tasks/135-config-secrets-open/spec.md`, line 335, the point of section 12 on the kind in an error. “No `Ok` is affected.” becomes “An `Ok` is always the file that the system opened, with the values and the bytes of that one file (V4). For a symbolic link on the path that is replaced during the call, the next point applies on Linux, to the error and to the file that is opened.”, with its mark.
3. **8.1 (n)**: the same file, line 228, C1. “the one that the path named at the open” becomes “the one that the system opened for the path”, and one sentence at the end says when that is the file that the path names (K1) and where to read what the system can open otherwise (K5, section 12), with its mark.

New texts that changed in words, with their old texts as they were: the third limit of section 5 (“a link that is removed does the same”; “replacing or removing no link”); the pointer paragraph 8.1 (a) (C1 and the point of section 12 named); 8.1 (g) (“replaced or removed”, and one sentence on CS2 of the draft); 8.1 (h) and (i) (“replaced or removed”; in (i) also “as a link that is removed is too”); the pointer paragraph 8.2 (a) (the paragraph of (e) named).

### The search for the withdrawn claim

The claim: an `Ok`, or a file that is handed out, is never affected, or never touched, when the path changes during the call; and the same in other words, such as “the file that the path named”, “the one before or the one after”, “never a grant”, “cannot fail”.

**Where.** `git grep -l open_regular` names 21 tracked files, and all of them were searched: `crates/pero-platform/src/lib.rs` and `open.rs`; `docs/open-questions.md`; the eight documents of `tasks/135-config-secrets-open/`; the four frozen files `interface.rs`, `main.rs`, `support.rs` and `support/swap.rs` of `tests/acceptance/tests/platform_open/`; and the six files of this folder. Searched beside them: every other source of `crates/pero-platform/src/` and of `crates/pero-config/src/`, and the six other frozen files of the target. The frozen target was searched as it will stand after the diff: a copy of the ten files at 18f3b9d with `frozen-change.diff` applied by `patch` in `target/design3-026/patched/`, whose three changed files are equal, by `cmp`, to the ones that the runs of iteration 2 used.

**With which words.** `affected`, `touched`, `grant`, `handed out`, `hands out`, `very file`, `whatever the path`, `wrong file`, `another file`, `other file`, `same file`, `one and the same`, `either entry`, `the path named`, `named at`, `before or the one after`, `during the call`, `while it is`, `replaced`, `no window`, `cannot fail`, `correct function`, `never an`, `never a`, `at every moment`, `one step`, `of the handle`, `from the handle`, `behind the link`, `no error`. Every hit was read in its sentence. The specification of 135, its test cases and the three headers of the changed frozen files were also read from the first line to the last, not only at the hits. The outputs are in `target/design3-026/out/hits-*.txt`.

**Every hit, and what was done.** “Amended” means an old and a new text in the specification; “true” means that the sentence stands as it is, with the reason. Lines are those at 18f3b9d unless the row says otherwise.

`crates/pero-platform/src/open.rs`:

| Lines | The sentence | What was done |
| --- | --- | --- |
| 160 to 162 | “… a file that is handed out is never affected.” | **Amended in iteration 3**: section 5, the first place |
| 164 to 172 | “Two limits:” and the two points | Amended since iteration 1: section 5, the second place, the third limit |
| 1 | “An open for reading that never waits and hands out only a regular file.” | True: it says what kind of entry is handed out (D3 and O5 of 135), not which file |
| 3 to 5 | “… the kind, the mode, the owner and the size are those of the very file that is read afterwards, whatever the path comes to name meanwhile.” | True: V4 of 135. The values and the bytes are of one handle. It does not say that the handle is the file that the path names |
| 84 to 86 | “They are those of the very file that `OpenedFile::into_file` reads, whatever the path names later” | True: V4 and V5 of 135, for the same reason |
| 153 to 155 | “… only a regular file is handed out, with its mode, its owner and its size from that answer.” | True: O5 of 135 |
| 137 and 142 | “The path names something that is not a regular file.”, “What the path names.” | Not the claim: they are about the kind in an error and say nothing of an `Ok`. They are the short form of K2 of 135, and the comment of the function says where an error is of another entry or, on Linux, of none (the lines 160 to 162 and the third limit). Left as they are |
| 248 and 269 | The comments of the unit tests 27 and 28: “the values and the bytes are those of the handle, not of the path”, “the kind is that of the handle, not of the path” | True |

Other sources of the two crates:

| File and lines | The sentence | What was done |
| --- | --- | --- |
| `crates/pero-platform/src/lib.rs`, 10 and 11 | “an open for reading that never waits and hands out only a regular file” | True, as line 1 of `open.rs` |
| `crates/pero-platform/src/sys/mod.rs`, 147 to 151 | The documentation of `open_flags` | Not the claim: it is about the flags |
| The other sources of `pero-platform` | | No sentence about `open_regular` |
| `crates/pero-config/src/` | | No source names `open_regular`, `OpenedFile` or `LastLink`: 136 is not built. `secrets.rs`, 219 to 221 (“what the path names at the open is not looked at again”), and `sources.rs`, 254, speak of the reads of 132 and 134 as they are merged, a look and then an open; section 10 of the specification has the note on them |

`tasks/135-config-secrets-open/spec.md`:

| Line | The sentence | What was done |
| --- | --- | --- |
| 335 | Section 12: “… No `Ok` is affected.” | **Amended in iteration 3**: 8.1 (m) |
| 228 | C1: “… the one that the path named at the open.” | **Amended in iteration 3**: 8.1 (n) |
| 179 | K5: “An `Ok` is never touched by any of this (V4, L2).” | Amended in iteration 2: 8.1 (b) |
| 243 | Section 7, point 3: “A correct function cannot fail these cases, on any machine and under any load” | Amended in iteration 1: 8.1 (d), “Apart from that answer” |
| 367 | Section 14, the row of `rename(2)`: “a lookup of the name never fails meanwhile” | Amended in iteration 1: 8.1 (j) |
| 315, 320 | The notes for 136 and for 115 | Amended in iteration 2: 8.1 (g) and (h) |
| 184 | L2: “no `OpenedFile` is ever what such a link leads to, whatever the path names at that moment” | True, also by the sources of Linux: with `Refuse` the text of a link at the last part is never read. `fs/namei.c`, `step_into_slowpath`, lines 2105 to 2107, does not pick such a link, and `may_open`, lines 4226 to 4228, answers it with `ELOOP`. Links above the last part are L3, and for those the third instance of K5 holds |
| 192, 193 | V4 and V5: “the values of the very file that `into_file()` reads, whatever the path names during or after the call” | True: of the handle. K5 as amended names V4 for exactly this |
| 155 to 174 | K1, with the row “A link to a regular file … `Ok`, with the values and the bytes of that file” | True: K1 is headed “when nothing changes the path during the call” |
| 44 | D2: “With the open first there is no window: one handle is asked and read.” | True: the window is the one between a look and the read. C1 as amended says the same of the checks and the read |
| 45, 147, 150 | D3, O5, O8: only a regular file is handed out; no `OpenedFile` comes from the question of O7 | True |
| 48 | D6: “Its answer can only turn one refusal into another.” | True: the question after a failed open gives no file, whatever the system answers |
| 13 | Scope: “hands out only a regular file, with its mode, its owner and its size taken from the opened handle” | True |
| 241, 242, 245 | Section 7, points 1 and 2 and the paragraph after point 3 | True: point 1 is after the call has returned, point 2 is `look`, and the paragraph says what holds `Refuse`, which is L2 |
| 310, 318, 321 | Section 10 and the notes for 115 (first sentence) and for 232 and 302 | True: none says which file is opened. The condition on the operator is in the new point of section 12 (8.1 (i)) |
| 75 and 124 | The interface: “What a path names when it is not a regular file”, “The path names something that is not a regular file” | Not the claim: the kind in an error, as the lines 137 and 142 of `open.rs` |

`tasks/135-config-secrets-open/test-cases.md`:

| Line | The sentence | What was done |
| --- | --- | --- |
| 46 | “The swap”: “at every moment to one of the two” | Amended in iteration 1: 8.2 (d) |
| 104 | “These three cases cannot fail for a correct function” | Amended in iteration 1: 8.2 (e) |
| 108, 109 | The cases 24 and 25: “No error …” | Amended in iteration 1: 8.2 (f) and (g). “No `Ok` with the mode of one file and the size or the bytes of the other” stays and is true: V4 |
| 175, 180, 197 | Coverage of K5, V4 and C1 | Amended: 8.2 (k) |
| 110 | Case 43: “Never an `Ok` with the mode, the size or the bytes of `x`, the file behind the link” | True: L2, as above |
| 69, 122, 123, 130 | The cases 7, 27, 28 and 30 | True: after the call has returned, and of the handle |
| 177 | Coverage of L2 | True |

`tasks/135-config-secrets-open/draft-136.md`:

| Line | The sentence | What was done |
| --- | --- | --- |
| 75 | CS2: “Which file that is, when the path is changed during the call, is not fixed: the one before or the one after.” | **Not true as it stands, and not amended.** It is the claim in other words. The file is a draft and no specification: by its header, lines 3 to 9, nothing in it is approved, it binds nobody, it is not kept up to date, and where it and the specification of 135 disagree, the specification is right. So the sentence is named where it binds: in the note for 136 of the specification of 135 (8.1 (g), a sentence added in iteration 3) and in section 10 of this specification, which say that 136 does not take it over as it stands |
| 198 to 200 | The draft cases 105 to 107: “Every answer is one of two” | Named in 8.1 (g) and in section 10 since iteration 2: on Linux they can meet the answer that was seen |
| 163 to 165 | 10.8: a user who may write the folder cannot make the daemon wait, cannot make it read a file that it did not check, cannot give it a file of their own | True: they rest on the open that does not wait and on the one handle |
| 24, 31 | The notes of design review 1 of 135 for the designer of 136 | Not the claim |

The other documents of 135 are history and stay: `design-review-1.md`, lines 73 and 78 (“the target is not touched”; “It reopens no window”), and `design-review-2.md`, line 39 (its finding 4, “‘Cannot fail’ is said without its limit”), are the only hits. `notes.md`, `code-review-1.md` and `integration-1.md` have none of the wordings `never affected`, `not affected`, `never touched`, `never a grant`, `cannot fail`, `no window`.

The frozen target `tests/acceptance/tests/platform_open/`, as it will stand after the diff. **No comment of a frozen file must change, so the diff does not change.**

| File and lines after the diff | The sentence | What was done |
| --- | --- | --- |
| `swapped.rs`, 5 to 8 (the same lines at 18f3b9d) | “A correct function gives no answer that is not allowed, on any machine and under any load: the entries are never changed, only the name moves, and a rename is one step.” | True as it will stand. It is about the answers that a case allows, and the paragraph that the diff puts under it, lines 10 to 14, says which answer is allowed since 026 and that it is not of the function. It says nothing of an `Ok` |
| `swapped.rs`, 51 to 53 (20 to 22 at 18f3b9d, one sentence added by the diff) | Case 24: “no error, and no `Ok` with the mode of one file and the size or the bytes of the other. On Linux the answer (c) is allowed as well.” | True: V4 |
| `swapped.rs`, 138 to 142 (95 to 99 at 18f3b9d) | Case 43: “Never an `Ok` with the mode, the size or the bytes of `x`, the file behind the link” | True: L2 |
| `swapped.rs`, 193 to 196 (added by the diff) | Case 44: “Every answer is the mode, the size and the bytes of one and the same file. No error on either system” | True: no link is followed |
| `support/swap.rs`, 8 to 14 (8 to 10 at 18f3b9d, changed by the diff) | “… so the name is one of the two at every moment. The entries themselves are never changed. What the system opens through a symbolic link that is being replaced is another matter …” | Already amended by the diff (swap-2) |
| `main.rs`, 3 and 4 (the same at 18f3b9d) | “hands out only a regular file, with its mode, its owner and its size taken from the opened handle” | True |
| `regular.rs`, 95 and 96, 141 and 142 (unchanged file) | Case 7: “The values and the bytes stay those of the file that was opened.” Case 8: “stay the values of the open” | True: after the call has returned |
| `kinds.rs`, 34 and 52 (unchanged file) | “the handle gives it” | Not the claim |
| The test names `case_24_…_give_the_values_and_the_bytes_of_one_file`, `case_43_…_never_give_the_file_behind_the_link` | | True: V4 and L2 |

`docs/open-questions.md`:

| Line | The sentence | What was done |
| --- | --- | --- |
| 769, the section of 135, A13 | “A correct function cannot fail them.” | Not rewritten: the section is the record of 135, and this task writes only its own section (W1). A3 of the section of 026, line 811, now says that the answer of Linux is the one exception to that sentence |
| 757 and 759, the section of 135, A1 and A3 | “asks the opened handle what it is”; “The answer can only turn one refusal into another.” | True |
| 817, the section of 026, A9 | “K5 of 135 no longer says that an `Ok` is never touched …” | Amended in iteration 3: it names the three other texts, and the condition says “replaced or removed” |
| 810, 811, 821, the section of 026 | A2 (“nothing is handed out”, of the answer that was seen), A3, and the second entry for the person | A2 is true. A3 and the entry were amended in words: the sentence on A13, and “replaced or removed” |
| 770 to 773, the section of 135, its four entries for the person | The owner check, the entry that is opened for a moment, what the daemon does not check, `LastLink::Refuse` | Not the claim; true |
| 22 other lines before line 753 | | Words of the search (`swap`, `grant`, `touched`, `wrong file`) in the sections of other tasks: the flush, the listing, the logs of 112, access, the cleanup. None speaks of `open_regular` |

This folder:

| File and lines | What they are | What was done |
| --- | --- | --- |
| `spec.md`, 5, 154, 171, 173, 585 | The top, D10, the lead of section 5, F2: they name the claim as withdrawn | Written or amended in iteration 3 |
| `spec.md`, 177 and 178, 642, 666, 768, 782, 886 | Old texts, quoted for the developer | They must stand as they are |
| `spec.md`, 185 and 186, 648, 672, 708, 726, 774, 788, 892 | New texts | 185, 708, 726, 774 and 788 are of iteration 3 or changed in it |
| `spec.md`, 14, 120, 220, 1092 | The top, 3.5, the third limit, A9: “nothing is handed out” of the answer that was seen, and an `Ok` of another file as read from the sources | True: the position of D10 |
| `spec.md`, 143, 161, 586 | D2 (“no file is handed out, so no wrong grant follows from it”), the agreement with the concept, F3 | True: each is about the refusal `NotRegular` with `Folder`. The next lines, 144 and 162, say what the sources add for a link above the last part |
| `spec.md`, 1058 | Section 10, on CS2 of the draft | Written in iteration 3 |
| `test-cases.md`, 61, 69, 71 | The cases 45, 46 and 48 | 45 is true (a folder handle). 46 and 48 were amended in iteration 3: they now ask the reviewer for the absence of the claim |
| `frozen-change.diff` | | Unchanged; its added lines are the lines of the frozen files listed above |
| `design-review-1.md`, `design-review-2.md`, and “Design 1” and “Design 2” above | | History; not changed |

### What was run

All on this Mac (Darwin 27.3, arm64), as an ordinary user, in `target/design3-026/`, every command under a time limit. Nothing on Linux, nothing as the user 0, no network, no process signalled.

- `target/design3-026/check3.py`, the last run in `out/check3-run2.txt`: every code block of the sections 5, 8.1 and 8.2 was counted in its file as `git show 18f3b9d:<file>` gives it. Section 5: 2 old texts, each exactly once, and 2 new texts. 8.1: 12 old texts, each exactly once, and 14 new texts, which are the places (a) to (n). 8.2: 17 old texts, each exactly once, and 20 new texts; the words of case 39, which are in no block, stand once. An old text that stood twice or a new text that already stood in the file would have failed the script.
- The two pairs of section 5 applied to `open.rs` (`out/open-with-new-comment.rs`, `out/open-comment.diff`): 15 added and 3 removed lines, which is what section 5, section 12 and case 46 state; all 18 are lines of a documentation comment; the longest added line has 94 characters, as the longest line of the file today; none holds `unsafe`, `target_os` or `libc::`; the file no longer holds `never affected`.
- That file in a stand-in crate, `target/design3-026/doc-check/`, with the lints of the workspace in its manifest, the `clippy.toml` of the worktree, the toolchain of the worktree (1.101.0) and a stub of the two functions of `src/sys/` that `open.rs` uses: `cargo clippy --offline --all-targets -- -D warnings` ended with 0 for this host and for `--target x86_64-unknown-linux-gnu`; `cargo doc --offline --no-deps --document-private-items` with `RUSTDOCFLAGS="-D warnings"` ended with 0, so the links of the comment resolve; `rustfmt --edition 2024 --check` ended with 0; `cargo test --offline` passed the three unit tests of the file, the cases 27 and 28 of 135 among them. Iteration 2 had checked the comment with `rustfmt` alone.
- The specification of 135 with the pairs of 8.1 applied and the two new points added: `never touched`, `affected` and `named at the open` stand three times, each inside a mark “(Text of 026: …)” that quotes the old words.
- `git apply --check tasks/026-platform-open-swap-answer/frozen-change.diff`: exit 0. `git apply --numstat`: 15 and 7, 205 and 20, 220 and 11. `git diff --quiet HEAD -- tasks/026-platform-open-swap-answer/frozen-change.diff`: the file is the committed one. Section 6 of the specification is equal to the committed text (`check3.py`). `git diff --quiet 18f3b9d -- tests crates`: no file under `tests/` or `crates/` differs from main.
- Not run: the target `platform_open`, because nothing that it is built from changed; `scripts/check.sh`; anything on Linux.

### For the next roles, beside those of Design 2

- **The developer** changes the comment of `open_regular` in the two places of section 5 and the specification of 135 in the fourteen places (a) to (n) of 8.1. The point of section 12 that (m) changes is the one after which (i) puts its new point. `python3 target/design3-026/check3.py <worktree>` counts the old texts and shows the diff of `open.rs` that the two pairs give.
- **The code reviewer**: the cases 46 and 48 now ask for the absence of the claim, not only for the new texts.
- **The design reviewer**: the list above is meant to be checked and not searched again; each row names its line.

### Scratch and leftovers

- `target/design3-026/`, 88 MB, ignored by git: `check3.py`; `orig/` and `patched/` (the ten frozen files at 18f3b9d, and the same with the diff applied); `doc-check/` (the stand-in crate with its build output); `open-18f3b9d.rs`; `out/` (the outputs); an empty `tmp/`. Outside the build output of the stand-in it is 55 files. Left in place; it goes with the worktree.
- `target/design1-026/` (290 MB) and `target/design2-026/` (427 MB) are unchanged. `target/dr1-026/` (441 MB), `target/dr2-026/` (457 MB) and `target/evidence-026/` (1.2 MB) were only read.
- Processes: after the last command, `pgrep -fl "design3-026|doc-check"` printed nothing. Nothing was killed, and no `rm` was run.

## Acceptance tests

Step 2a. This is no new set of tests: it is the change of frozen tests of 135 that design review 3 approved, made by the acceptance test author. Before it the branch stood at b205a74, on main 18f3b9d.

### The files

`git apply tasks/026-platform-open-swap-answer/frozen-change.diff` from the root of the worktree, exit 0, and nothing edited after it. So there is no departure from the diff in any line, added or removed.

| File | Added | Removed |
| --- | --- | --- |
| `tests/acceptance/tests/platform_open/main.rs` | 15 | 7 |
| `tests/acceptance/tests/platform_open/support/swap.rs` | 205 | 20 |
| `tests/acceptance/tests/platform_open/swapped.rs` | 220 | 11 |

`git diff --numstat` names these three files with these counts and no other file. Under `tests/acceptance/` nothing else differs from the head or from main: not `Cargo.toml`, not `src/`, not another target, and not the seven other files of `platform_open`.

### The comparison with section 6

By a script, `target/acc-026/compare.py`, with its output in `target/acc-026/compare-3.txt`: **221 checks, none failed.** The script compares the working tree with the head, so it was run before these notes were written and before the commit: `compare-4.txt` is the same run after the notes, and its one failing check names this file as a fourth changed file. After the commit the counts are those of `git diff --numstat b205a74 HEAD -- tests/acceptance`. The script takes every old and new text from `spec.md` itself (the 21 fenced blocks of section 6 and the inline texts of the 29 rows), the old files from `git show HEAD:<file>`, and the new files from the working tree. What it holds:

- The three files and their counts, against the head and against main.
- The hunks of `frozen-change.diff`, applied in memory to the files at main, give the files of the working tree line for line.
- Every line that the approved diff removes has a number that a row of section 6 lists. The lines of main that no row lists (53 of the 60 of `main.rs`, 455 of the 477 of `swap.rs`, 98 of the 143 of `swapped.rs`) all stand in the new files, in their order; this check does not depend on how a diff pairs equal lines.
- Every old text of section 6 stood where its row says, exactly once, and is gone. Every literal new text stands exactly once, did not stand at main, and stands in the place of its old text or at the place its row names (before the line `//! Nothing here sleeps …`, after `CALLS_FLOOR`, after line 8, after the constant `Y`).
- The bodies of `round_of_case_24`, `round_of_case_25` and `round_of_case_43` are the old bodies of the three tests with exactly the edits of swapped-5 to swapped-8, and the three tests are one call of `rounds` each. The plan, the answers and the judge of case 43 are unchanged. Case 44 holds every line of the plan of swapped-9, and its judge is the judge of case 24 as it is at main. `folder_on_linux(seen, name, 2)` is called twice, in the cases 24 and 25, and `FOLDER_ON_LINUX` is the third text of both lists.
- The signatures of swap-10, the two formats of 6.2, the two `write_all`, the built answers of case 58, and the five expected lines of case 59, each taken from the table of swapped-11.
- No added line of code holds `sleep`, `Instant`, `SystemTime`, `Duration`, `elapsed`, `unsafe`, `cfg(target_os`, `unwrap`, `expect(`, `eprintln!`, `println!`, `dbg!`, `todo!`, `unimplemented!`, `unreachable!`, `Command` or a removal of a file. The cases 58 and 59 call neither `open_regular` nor a function of `std::fs`.

**The diff and section 6 agree.** Three things that the script showed and that are no disagreement, written down so that nobody has to find them again:

1. *The comments in the interface block of swap-10.* That block is a sketch of the interface and not a literal text: `Counts` stands in it as `{ /* private: … */ }` and the functions end with `;`. Its signatures stand in the file as written, with `io::Result` and `PathBuf` for `std::io::Result` and `std::path::PathBuf`, which the imports make the same types. Three of its four comments are worded otherwise in the diff: that of `rounds_of_a_case` is the first half sentence only (“The rounds of a case on the system that runs the tests.”); that of `rounds` writes ``[`rounds_of_a_case`]`` and ``[`round`]`` as links; that of `system_line` has one sentence more (“A part that could not be read is written as `not read:` and its error.”). Section 6, “What binds”, binds what is added by the interface and the behaviour and names the diff as the text, so I took the diff. If the main session reads the block as a literal text, this is the one place where the two differ.
2. *How the diff writes swapped-8.* The row says that line 142, `);`, becomes `)`. The approved diff marks neither line 142 nor the lines 101 and 102 as removed: it pairs the old `    );` and `}` of the lines 142 and 143 with the last two lines of the new file and writes the `    )` and `}` that end `round_of_case_43` as added lines. The file that results is the one the row describes, and the comparison of the bodies holds it. A diff that git makes of the tree pairs a few equal lines otherwise again (`target/acc-026/diff-vs-frozen.txt`); the counts are the same.
3. *Rows that name more lines than change.* swap-2 names the lines 6 to 10 and two of them, 7 and 8, are the same in the old and the new text; swapped-3 names the empty line 11; the rows swapped-5 to swapped-8 name the lines between which the new function begins. All of these lines are kept, as the texts of the rows say.

### The tests of the target, by case

30 tests, one for each case of kind A. Unchanged, in files that this task does not touch: the cases 1 and 2 (`interface.rs`), 3 to 9 (`regular.rs`), 10 to 14 (`kinds.rs`), 15 to 19 (`links.rs`), 20 to 23 (`refused.rs`) and 26 (`source.rs`), 24 tests. In `swapped.rs`:

| Case | Test | What changed |
| --- | --- | --- |
| 24 | `case_24_two_files_under_one_name_give_the_values_and_the_bytes_of_one_file` | Rounds; on Linux the answer (c) is allowed |
| 25 | `case_25_a_file_and_a_named_pipe_under_one_name_never_hold_the_call` | Rounds; on Linux the answer (c) is allowed |
| 43 | `case_43_a_file_and_a_link_under_one_name_never_give_the_file_behind_the_link` | Rounds only |
| 44 | `case_44_two_files_themselves_under_one_name_give_one_file_and_no_error` | New |
| 58 | `case_58_the_third_answer_is_one_shape_and_is_allowed_on_linux_only` | New |
| 59 | `case_59_the_line_of_the_system_names_the_mount_that_holds_the_folder` | New |

`support/swap.rs` holds what the four swap cases share: `rounds`, `rounds_of_a_case`, `Counts`, the guard that writes the line of a case, `write_the_system`, `system_line` and `mount_of`. `main.rs` changed in its header alone.

### Read as the author

I read the three files whole after the change, with `support.rs` and `pero_acceptance::wait_for` beside them. **I found no fault that has to go back through specification review.** What I looked for and found right:

- The judges of the cases 24 and 25 call `folder_on_linux` as their last branch with the index 2, and (c) is the third text of their answers, so `numbers.answers[2]` exists. The reader still ends by its floors only when (a) and (b) were both seen; (c) does not count for that. The judges of the cases 43 and 44 have no such branch.
- `folder_on_linux` answers `None` before it looks at anything where the system is not Linux; on Linux it takes `NotRegular`, `Folder` and a path that is `t/p` byte for byte, and nothing else.
- `rounds` stops at the first round that fails, because that round panics. The guard `Passed` then writes the sum of the rounds before it, after the lines of the failing round, and writes nothing when no round passed. Its `drop` has nothing that can panic.
- `round` calls `write_the_system` and then `other.put(&name)`, both before the numbers, the swapper and the reader exist. In case 44 every move puts the other of two files under the name, so a `rename` never meets two links of one file, which Linux would leave as they are.
- `write_the_system` returns before any read where the system is not Linux. Its flag is asked and set in one step. Nothing in it can fail a test, and no test reads the line.
- `mount_of` against proc(5): the fifth and the sixth field, everything up to the first `-`, then three fields; a line without them is passed over; `Path::starts_with` compares whole parts; `>=` lets the later of two mounts at one place win.
- Every expected text of case 59 is the one of the table of swapped-11, and the built text of the mounts has seven lines. Every message of the cases 58 and 59 begins with `case 58:` or `case 59:` and says which check failed.
- Nothing sleeps, reads the time or asserts a duration. No path comes from an argument, the environment or the current directory; the two paths under `/proc` are constants and are read only on Linux.

Four remarks, none of which asks for a change:

1. *The words of the convention in `test-cases.md`.* It says that the line of the system is written “before the first round of the run starts its swapper”. S12 says “before the swapper of that round is started”, and the code does that. The swap cases run side by side, so a round of another case, which finds the flag set and returns at once, can start its swapper before the line is out. No verdict and no count depends on it; it is a matter of the words of the convention (P3).
2. *Case 58 on macOS.* There only its first check can fail: the function has returned `None` before it looks at the answer, so the checks (2) to (5) hold whatever the rest of the function says. That is what `test-cases.md` says under “What only one system can check”, and it is not a case that did not run: the case states what each system must answer and checks it on the system of the run. No line `did not run` belongs here.
3. *The three findings that section 14 keeps* (case 59 does not hold the longest mount point against the last matching line; the index of the judges is held by reading alone; three layouts in which the line of the system names another mount) are as the reviews describe them. I add nothing to them.
4. *A message on macOS.* If (c) ever came on macOS, the failing round would write “Allowed are: …; (c) on Linux only: NotRegular(Folder) with the path t/p”. The text of the answer carries the words “on Linux only”, so the message stays true.

I staged no wrong form of the function or of the support, in the worktree or in a scratch copy. That the cases fail a wrong function and a wrong support rests on what the design and design review 2 staged (“Design 2” above; `design-review-2.md`, “The frozen change”).

### What ran

All on this Mac (macOS 27.3.1, arm64, 12 processors, the user id 502, Rust 1.101.0), with other sessions building and testing beside it (load average 5 to 14). Every command under a time limit, the outputs in `target/acc-026/`. Nothing on Linux, nothing as the user 0, no network, no process signalled.

- **The build**: `cargo test -p pero-acceptance --test platform_open --no-run --locked`, exit 0, no warning (`build-1.txt`).
- **The test binary**, `target/debug/build/pero-acceptance/ce308899e287c12a/out/platform_open-ce308899e287c12a`, each run under `perl -e 'alarm shift; exec @ARGV' 300`, without `--nocapture`: one run, then ten in a row, then three rounds of four copies at once. **23 runs, 23 times `30 passed; 0 failed`**, every exit 0; 2.76 to 2.87 s a run alone and 12.7 to 15.8 s with four at once. No run met its alarm or the watchdog.
- **The lines of numbers** (`runs/*.err`, read by a script): every run wrote exactly four lines to standard error and nothing else, one for each of the cases 24, 25, 43 and 44, each with `2 of 2 rounds passed`. **No run wrote a line that begins with `platform_open: the system`.** The lines of the cases 24 and 25 end with `0 times (c) on Linux only: NotRegular(Folder) with the path t/p` in all 23 runs, and the line of case 44 names two answers. In sum, 184 rounds: case 24, 920 000 calls and 175 833 moves, 459 965 times (a) and 460 035 times (b); case 25, 920 000 calls and 174 768 moves, 459 652 and 460 348; case 44, 920 000 calls and 72 652 moves, 457 888 and 462 112; case 43, 10 764 796 calls and 92 232 moves, 164 750 times (a), 10 586 919 times (b) and 13 127 times its own (c). No answer that is not allowed came.
- `cargo fmt --all -- --check`: exit 0, no output.
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: exit 0.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0. The target is installed, so the exception of case 83 of 014 does not apply.
- `scripts/check.sh` on the tree with the change: exit 0, `all checks passed`; 64 test results, **2 869 passed, 0 failed**, which is the 2 866 of main and the three new tests. In it `platform_open` ended with `30 passed; 0 failed`, with its four lines and no line of the system (`check-1.txt`).

The lines of one run, the first of the ten (`runs/seq-01.err`), whole:

```text
platform_open: case 24: 2 of 2 rounds passed; the numbers of the reader: 40000 calls returned, 7249 moves, 20036 times (a) Ok(0600, me, 10) whose file gives ten bytes x, 19964 times (b) Ok(0640, me, 20) whose file gives twenty bytes y, 0 times (c) on Linux only: NotRegular(Folder) with the path t/p
platform_open: case 25: 2 of 2 rounds passed; the numbers of the reader: 40000 calls returned, 7291 moves, 20017 times (a) Ok(0600, me, 10) whose file gives ten bytes x, 19983 times (b) NotRegular(NamedPipe) with the path t/p, 0 times (c) on Linux only: NotRegular(Folder) with the path t/p
platform_open: case 44: 2 of 2 rounds passed; the numbers of the reader: 40000 calls returned, 2465 moves, 20087 times (a) Ok(0600, me, 10) whose file gives ten bytes x, 19913 times (b) Ok(0640, me, 20) whose file gives twenty bytes y
platform_open: case 43: 2 of 2 rounds passed; the numbers of the reader: 404799 calls returned, 4018 moves, 6956 times (a) Ok(0640, me, 20) whose file gives twenty bytes y: the name was the file, 397127 times (b) NotRegular(Link) with the path t/p: the name was the link, 716 times (c) Io with the path t/p whose source has the number of a link in a circle
```

### What did not run

**The branch for Linux did not run in this step, in any form.** Nothing here runs Linux, and I built no stand-in that answers `Linux`. So these have not run in the place of the target, and the first three have never run with a real kernel behind them:

- the third answer of the cases 24 and 25, which only Linux can give, and the branch of `folder_on_linux` that allows it;
- the 20 rounds of a swap case;
- `write_the_system` past its first line: the two reads under `/proc`, the `canonicalize`, and the one write of the line of the system;
- case 44 as a strict case on Linux: that it gets no third answer there.

What holds each until the one Linux run of the pull request:

- *It compiles for Linux.* The acceptance crate has no `cfg`, so both branches are compiled on both systems, and the lint for `x86_64-unknown-linux-gnu` is clean.
- *The judge.* Case 58 runs the branch of `folder_on_linux` for Linux in every run on Linux, whether or not the system gives the answer. How the two judges call it is held by reading, here and in case 49.
- *The rounds.* `rounds_of_a_case` is one `match` on two constants; the loop that walks from one round to the next ran here 2 times in every case. The reading of the cases 47 and 51 holds the rest, and the words `20 of 20 rounds passed` in the log of the Linux run show it (case 56).
- *The line of the system.* Its text is held on both systems by case 59. The function that reads and writes is held by the reading of case 60 and by the one line in the log of the Linux run. A read that fails is written as its error and fails nothing.
- *Runs of the Linux branch on this Mac by others,* through a stand-in of `pero_platform` that answers `Linux` and calls the real `open_regular`, with this very text of the diff: the design, 3 of 3 runs with `20 of 20 rounds passed` and one line of the system (“Design 2” above); design review 2, 2 of 2 runs, and the answer forced, which the cases 24 and 25 then counted as (c) and passed (`design-review-2.md`). I did not repeat them.
- *The Linux run itself* is case 56, the check of the pull request, and section 9.3 of the specification says for each thing it can show what follows. A failure there that names an answer is not rerun (case 57).

Also not run: the 20 runs of case 52 through `cargo test`, which are the integration tester’s; anything as the user 0.

### Scratch and leftovers

- `target/acc-026/`, 0.6 MB, ignored by git: `compare.py` and its three outputs; the three files as they were at main (`old-*.rs`); `diff-vs-frozen.txt`; the outputs of the build, of the formatter, of the two lints and of `scripts/check.sh`; `runs/` with the standard output and the standard error of the 23 runs and their exits. Left in place; it goes with the worktree.
- The test binary and `scripts/check.sh` ran with the temporary folder of the system, as the check always does, because case 14 needs a short path for its socket. The tests removed their folders: after the runs no folder `.tmp*` there is younger than the start of this step.
- The build output of the worktree in `target/` grew by the builds above; `cargo clean` was not run. The scratch of the design and of the three reviews under `target/` was not touched.
- Processes: after the runs and after the check, `pgrep -fl "platform_open|scripts/check.sh"` printed nothing. Nothing was killed, and no `rm` was run.

## Development 1

Development, iteration 1, on the head 7cb68e3 (main 18f3b9d). No line of code was changed, no test was touched and nothing was added to a manifest. There was no departure from the specification.

### The files

| File | Added | Removed | What |
| --- | --- | --- | --- |
| `crates/pero-platform/src/open.rs` | 15 | 3 | The two places of section 5, in the documentation comment of `open_regular` |
| `tasks/135-config-secrets-open/spec.md` | 15 | 12 | Section 8.1, (a) to (n): twelve lines replaced; the pointer paragraph with its empty line, and the new point of (i), inserted |
| `tasks/135-config-secrets-open/test-cases.md` | 22 | 18 | Section 8.2, (a) to (m): eighteen lines replaced; the pointer paragraph with its empty line, the new point of (d) and the row of case 44, inserted |

`draft-136.md` is not amended, as the specification says. This file got this section.

### How the texts were applied and compared

Not by hand. Three scripts in `target/dev1-026/` take the texts from the code blocks of the sections 5, 8.1 and 8.2 of `spec.md` as it is at 7cb68e3 (4, 26 and 37 blocks), so no text was typed again; only the one pair of 8.2 (i), which the specification gives in a sentence, and the anchors of the five insertions stand in `texts.py`.

- `apply.py` first counted, in each file at 7cb68e3: every old text, and every anchor of an insertion, stands exactly once, and no new text was there already (`apply-check.txt`, 37 lines, all `1` and `0`). Only then it wrote.
- `verify.py` (`verify.txt`) compared afterwards, in three ways. Every new text stands exactly once in its file. Every old text is gone; in three places, 8.1 (g), (h) and (k), the old text is still found once, because the new text begins with it and only adds sentences. And the way back: with every new text put back to its old one and every inserted text taken out, each of the three files is the file of 7cb68e3 byte for byte, so no other line differs (F1, M1, M2). Result: `all texts are those of the specification`.
- Where an insertion stands: the pointer paragraph of 8.1 (a) under the line `Design iteration 2.` and that of 8.2 (a) under the paragraph that begins `Design iteration 2. The statement numbers refer to`, each with an empty line before and after; the point of 8.1 (i) as the line directly after the point on the kind in an error, which (m) changed; the point of 8.2 (d) directly after the point “Whenever the case fails”; the row of case 44 directly after the row of case 43.

### That nothing else changed

- `open.rs`: all 18 changed lines begin with `///`; with every comment line taken out, the file is the same before and after; the longest added line has 94 characters; no added line holds `unsafe`, `target_os` or `libc::`; “never affected” and “never touched” stand nowhere in the file.
- The specification of 135: `never touched`, `is affected` and “the one that the path named at the open” are found only inside the marks “(Text of 026: …)” of K5 (line 181), of the point of section 12 (line 337) and of C1 (line 230), which quote the old words (case 48).
- `git diff --exit-code 7cb68e3 -- tests/ Cargo.toml Cargo.lock '*.toml'` prints nothing; under `crates/` only `open.rs` differs. The freeze check `git diff --exit-code 7cb68e3 HEAD -- tests/acceptance/` prints nothing.

### What ran

On this Mac, with a check of another task (151) running beside it; every command under a time limit, the outputs in `target/dev1-026/`.

- **Case 53**, `scripts/check.sh` on the tree with the change: exit 0, `all checks passed`; 61 test results, **2 869 passed, 0 failed**. In it `platform_open` ended with `30 passed; 0 failed`, and the unit tests of `pero-platform` with `74 passed; 0 failed` (`check-1.txt`). The target wrote its four lines of numbers, each with `2 of 2 rounds passed`, the cases 24 and 25 with `0 times (c)`, and no line of the system.
- **Case 45**, `cargo test -p pero-platform --locked`: 74 passed, among them `open::tests::look_refuses_a_folder_handle_when_the_path_names_a_regular_file`, unchanged (`unit-platform.txt`).
- `cargo doc -p pero-platform --no-deps --locked`, and the same with `RUSTDOCFLAGS="-D warnings"`: exit 0 both, no warning (`doc-1.txt`, `doc-2.txt`). The link [`EntryKind::Folder`] of the new text resolves.
- **Case 54**, `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0, no warning (`clippy-linux.txt`).
- **Case 52**, `cargo test -p pero-acceptance --test platform_open --locked`, 20 times in a row: 20 of 20 runs `30 passed; 0 failed`, every exit 0 (`runs/`, `rest.exit`). Every run wrote exactly the four lines of the cases 24, 25, 43 and 44, each with `2 of 2 rounds passed`; the lines of the cases 24 and 25 end with `0 times (c) on Linux only: NotRegular(Folder) with the path t/p` in all runs, the line of case 44 names two answers, and no run wrote a line that begins with `platform_open: the system`. In sum, 160 rounds: 800 000 calls each in the cases 24, 25 and 44, with 146 297, 146 729 and 47 724 moves; case 43, 8 515 268 calls and 80 286 moves. No answer that is not allowed came, and no run met its limit or the watchdog. The integration tester runs this case again in its own step.
- **Case 55**: `git diff --stat main...HEAD` and the names of the working tree against main list only files of W1; the second command, with every folder and file under `tests/acceptance/tests/` other than `platform_open`, exit 0 and no output (`case55.txt`).

### What did not run

The branch for Linux, in any form: nothing here runs Linux, and I built no stand-in. The third answer, the 20 rounds, the line of the system and case 44 as a strict case on Linux wait for the one Linux run of the pull request (the cases 56 and 57, which belong to the publish). Only the lint for `x86_64-unknown-linux-gnu` looked at the Linux side. Nothing ran as the user 0.

### Scratch and leftovers

- `target/dev1-026/`, ignored by git: `texts.py`, `apply.py`, `verify.py`, `run-rest.sh` and the outputs named above, with `runs/` (20 pairs of files). Left in place; it goes with the worktree. `cargo clean` was not run, and the scratch of the earlier steps under `target/` was not touched; `cargo doc` added `target/doc/`.
- Processes: after the last command no process of this worktree was left. The processes that `pgrep` showed belong to the check of the worktree of 151, another session. Nothing was killed, and no `rm` was run.

## Publish

Attempt 1, by the developer session that publishes. No code and no test was changed.

### The head that is pushed

The commit that adds this section, on `task/026-platform-open-swap-answer`; its parent is 9569274 (integration 1). It is the last commit of the task before the push, and it changes this file alone, so everything below ran on the tree of 9569274. A commit cannot name its own hash: the report of the publish names it.

### Step 1: main

`git fetch origin`: `origin/main` is 18f3b9d, which the branch already holds (`git merge-base --is-ancestor origin/main HEAD`). No merge was needed and none was made.

### Step 2: the check, on this Mac

Outputs in `target/publish-026/` (`check.out`, `check.err`, `clippy-linux.txt`, `build.txt`).

- `scripts/check.sh`: exit 0, `all checks passed`; 64 lines of test results, **2 869 passed, 0 failed**. The target `platform_open` ended with `30 passed; 0 failed` in 3.27 s.
- The lines of `platform_open` on standard error: exactly four, for the cases 24, 25, 43 and 44, each with `2 of 2 rounds passed`, and no line of the system, as on macOS. Case 24: 40 000 calls, 7 590 moves, 20 023 times (a), 19 977 times (b), 0 times (c). Case 25: 40 000 calls, 7 556 moves, 19 836 times (a), 20 164 times (b), 0 times (c). Case 43: 461 166 calls, 4 008 moves, 5 905 times (a), 454 557 times (b), 704 times (c). Case 44: 40 000 calls, 2 636 moves, 19 936 times (a), 20 064 times (b).
- No swap case failed, so nothing named an answer and nothing was rerun.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0, no warning.
- `cargo build --workspace --locked`: exit 0.

### Step 3: the freeze

- `git diff --exit-code 7cb68e3 HEAD -- tests/acceptance/`: no output, exit 0.
- `git diff --name-status origin/main...HEAD -- tests/acceptance/`: exactly three files, all modified: `tests/acceptance/tests/platform_open/main.rs` (15 added, 7 removed), `support/swap.rs` (205 added, 20 removed) and `swapped.rs` (220 added, 11 removed).
- No commit of the branch has a `Co-Authored-By` line, and the task had no pull request before this publish.

### The Linux run

The check of the pull request is the first Linux run of the change. Its five lines of `platform_open`, the counts of (c) in the cases 24 and 25 and its result go into the report of the publish and onto the board, not into this file: nothing is committed after the push (statement P2, as amended; test case 56).

### Scratch and leftovers

- `target/publish-026/`, ignored by git: the outputs named above, and after the push the body of the pull request and the log of the Linux check. Left in place; it goes with the worktree.
- Nothing was killed, no `rm` was run, and `cargo clean` was not run.
