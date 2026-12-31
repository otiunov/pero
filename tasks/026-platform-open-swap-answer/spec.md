# 026-platform-open-swap-answer: specification

Design iteration 3. Design review 1 asked for changes in twelve findings, and design review 2 in one; `notes.md`, “Design 2” and “Design 3”, says for each what changed and where. The numbers of the statements and of the test cases are kept; what is new has a new number or a new letter.

Task 136-config-open added a marked sentence in six places of section 10, which are in the notes on the condition, on `pero-config` as merged, for 136 and for 232 and 302, and to the assumption A9 and the points 1, 2 and 3 of section 13 of this specification, after the person had answered point 2 on 2026-12-30 and the design of 136 had run on Linux what section 3 read from the sources. Each added sentence is marked “(Text of 136: …)”, and the old and the new text stand in section 8 of `tasks/136-config-open/spec.md`. Nothing else changed: the sections 1 to 9 are the record of what 026 knew and did. The added sentences hold from the merge of 136.

Task 034-platform-open-macos-26 changed the statements S1, S2 and S5 of section 7 of this specification, after the cases 24 and 25 had failed on a runner with macOS 26 (run 52986044610 of the workflow `check-macos`) with an answer that this specification did not allow there. Each changed statement is marked “(Text of 034: …)”, and the old and the new text stand in section 9 of `tasks/034-platform-open-macos-26/spec.md`. Nothing else changed: the decisions, the other sections and the numbers that P1 and P2 name, 30 tests of the target among them, are the record of what 026 knew and did, and D3 says “macOS keeps the two answers of 135”, which held until 034. The changed statements hold from the merge of 034.

What iteration 3 changed: the claim that an `Ok`, a file that is handed out, is never affected when the path changes during the call stood in two sentences that iteration 2 did not amend. Both are amended now, and with them the clause of C1 of 135 that says the same in other words: a second pair of old and new text in section 5, and the amendments 8.1 (m) and (n). `notes.md`, “Design 3”, lists every sentence that was searched for the claim, with what was done with each. Section 6, `frozen-change.diff` and the runs of section 9 are those of iteration 2, unchanged.

**The cause is not established by a run.** Nothing in this loop runs Linux, and the logs of the failing run print neither the kernel nor the file system of `/tmp` nor the number of processors. This design rests on four things and says where each ends:

1. **Reading the function.** In `open_regular` the answer `Folder` can arise only where the system calls a handle or a path a directory (3.1). The test support never puts a directory at or behind the name (3.2).
2. **Elimination.** Of the three suspects, the function, the test support and the system, only the system is left. This is not a reproduction.
3. **The one failing run.** Both failures came in the two cases that follow a symbolic link while it is replaced.
4. **Reading the sources of Linux.** Design review 1 read the kernel sources at the tag v7.0 and at the master of that day, and they show a mechanism that gives this answer for this test and no other (3.4). The files are in the worktree, and the lines that 3.4 names were read again for this iteration. This is reading, not a run: nothing was reproduced, and the kernel that Ubuntu builds for the runner was not read.

Every text that this task writes into the contract of `open_regular` keeps two things apart (D10). **Seen**, in one run: the last part of the path is a symbolic link that is followed and is replaced during the call, and the call is `NotRegular` with `Folder`; nothing is handed out. **Read from the sources and not seen**: when the replaced link stands for a folder above the last part of the path, the call can be `Io` with `NotFound`, another refusal, or an `Ok` of another file, and the function cannot tell. The frozen expectation is widened by exactly the answer that was seen, and by nothing that the sources only predict.

Section 3.6 says what would prove or refute the inference on a Linux host, section 9.3 what happens when the next Linux run gives yet another answer, and section 13 what is for the person.

## 1. Scope

The task, as the main session gave it: a top-priority fix. The frozen acceptance tests of 135-config-secrets-open, target `platform_open`, failed in the Linux check of a pull request of another task: the swap cases 24 and 25 got `NotRegular { kind: Folder }` for a name under which no folder ever is. By the standing rule of 135 (design review 2, finding 4; `tests/acceptance/tests/platform_open/main.rs`, lines 46 to 51) such a failure is a fault of the function or a wrong expectation of the case, never a flaky test, and it is not rerun until it passes. This task says which of the two it is and fixes that one. Nothing else is published until it is merged.

In scope:

- The verdict on the cause, with what is known, inferred and unknown (section 3).
- A change of the frozen expectation of the cases 24 and 25, a new strict case 44, and rounds that make a rare answer visible in one run (section 6).
- One line that the swap support writes on Linux, once in a run of the target, with the facts that the logs lacked: the kernel, the processors, and the mount that holds the folder of a round (D11, section 6). Two small tests of the support, the cases 58 and 59 (D12).
- The documentation comment of `pero_platform::open_regular` (section 5).
- Amendments of the closed specification and test cases of 135, which hold from the merge of 026 (section 8).

Out of scope:

- Any change of the behaviour of `open_regular` (D2).
- The callers: 136-config-open, 115-state-log-open, and 018-platform-mode-nofollow. They get notes (section 10), no code.
- Any change of CI. The facts of the runner are printed by the test itself (D11), so `.github/workflows/check.yml` stays as it is.
- What a caller does when a symbolic link on the path of a secrets file or of a source is replaced or removed while the daemon runs. That is a decision of 136 and of the person (section 10; section 13).

## 2. What happened

Run 52703623407, attempt 1, of the job `check (ubuntu-latest)`, on a branch that changes neither `pero-platform` nor `tests/acceptance/tests/platform_open/`. From `target/evidence-026/linux-log-run-52703623407.txt`, lines 1582 to 1642:

- Case 24 (two regular files under one name, each by a symbolic link): `case 24: call 13330 of the reader gave an answer that is not allowed: NotRegular { path: "/tmp/.tmpo5TmBa/p", kind: Folder }`. The numbers of the reader: 13 330 calls returned, 4 379 moves, 6 196 times (a), 7 133 times (b).
- Case 25 (a regular file and a named pipe under one name, each by a symbolic link): `case 25: call 14897 of the reader gave an answer that is not allowed: NotRegular { path: "/tmp/.tmpnotOX7/p", kind: Folder }`. The numbers: 14 897 calls returned, 4 052 moves, 6 418 times (a), 8 478 times (b).
- Case 43 (`Refuse`; the file itself by a hard link, and a symbolic link, in turn) passed. The other 24 tests passed. `test result: FAILED. 25 passed; 2 failed`, finished in 0.17 s.

The main session reports six runs of the same job before it on the same day that passed `platform_open` with 27 of 27; the logs of two of them are in `target/evidence-026/`. On macOS the reviews of 135 made about 11 million calls and the two iterations of this design several hundred rounds more, and the answer never came.

What the three logs print about the runner, in the groups at the top of each log:

| | 52703623407, failed | 52702606265, passed | 52698762829, passed |
| --- | --- | --- | --- |
| “Current runner version” | 2.338.2 | 2.338.2 | 2.338.2 |
| “Runner Image Provisioner” | Hosted Compute Agent, Version 20261207.648 | the same | the same |
| “Cloud”, “Region” | Azure, westus | AWS, us-east-1 | Azure, westus3 |
| “Operating System” | Ubuntu 26.04.1 LTS | the same | the same |
| “Runner Image” | Image ubuntu-26.04, Version 20261214.36.1 | the same | the same |
| Toolchain | 1.101.0-x86_64-unknown-linux-gnu | the same | the same |
| clippy, build, test build | 9.89 s, 8.50 s, 44.71 s | 6.93 s, 6.59 s, 31.55 s | 9.67 s, 8.90 s, 38.58 s |
| `platform_group_members` | 1.68 s | 1.17 s | 1.21 s |
| `platform_open` | 0.17 s, ended by the two failures | 0.11 s | 0.12 s |

So the number 20261207.648 is the version of the provisioner, and the version of the image is 20261214.36.1; both are the same in all three runs. The three runs differ in the cloud and the region, and the failing runner was the slowest. **No log prints the kernel, the file system of `/tmp` or the number of processors.** The job has no container (`.github/workflows/check.yml`), and the temporary folders were under `/tmp`.

A passing `platform_open` takes 0.11 to 0.12 s with three swap cases side by side, so one round of 20 000 calls is about 0.1 s on these runners.

## 3. The cause: known, inferred, unknown

### 3.1 Where the answer can arise in the function

`crates/pero-platform/src/open.rs`, lines 173 to 231 at main 18f3b9d. `EntryKind::Folder` comes only from `EntryKind::of(file_type)` when `file_type.is_dir()`, and `not_regular` is called in two places:

- **Place A, the handle** (`look`, line 219). The open succeeded, the handle was asked (`file.metadata()`), and the system said that the handle is a directory. So the open of `t/p` opened a directory.
- **Place B, the one question about the path** (O7 of 135, line 188). The open failed, and `std::fs::metadata(t/p)`, which follows links, said that the path is a directory.

Both need the system to resolve `t/p` to a directory. A needs one wrong resolution. B needs a failed open, for a name that is a link to an entry that can be opened, and then a wrong resolution. The message of the test cannot tell the two apart; A is the simpler.

### 3.2 The three suspects

**The function.** It has no `cfg`: the same lines run on macOS, where the answer never came. It asks nothing about the path before the open, and after an open that succeeded it asks the handle only. To answer `Folder` it must have been told “directory” by the system, for the handle or for the path. Ruled out as the origin of the answer by reading; not ruled out by a run on Linux, because there is none.

**The test support** (`support/swap.rs`, `swapped.rs`, `support.rs`, read line by line):

- Nothing makes a directory at `t/p` or at `t/next`. The swapper makes a new symbolic link `t/next` whose body is a fixed absolute path, `t/x`, `t/y` or `t/q`, none of them a directory, and renames it over `t/p`. Nothing else writes into the folder of a round.
- The folder of a round is a new `tempfile::tempdir()`; that another test of the process gets the same random name in the same instant is not a serious possibility.
- A mix-up of descriptor numbers would need code that closes a descriptor it does not own. The acceptance crate has no `unsafe` (`unsafe_code = "forbid"`), and the function holds its handle in a `std::fs::File` from the open to the question.

Ruled out by reading.

**The system.** What is left: Linux resolved the name `t/p`, a symbolic link that a rename was replacing, to a directory.

### 3.3 Known

- The function answers `Folder` only when the system reports a directory, for the handle or for the path.
- The test never puts a directory at or behind the name.
- Both failing cases call with `Follow` on a name that is a symbolic link and is replaced by another symbolic link.
- Both failures came in one run, on the slowest of the three runners whose logs were read; the image, the provisioner and the toolchain were the same as in the passing runs.

### 3.4 Inferred, and read from the sources of Linux

Nothing in this section was seen in a run. The first three points are inferences; the fourth is what the sources of Linux say, with the files and the lines; the fifth is what of it is not verified.

- **That the answer is a wrong expectation on Linux and not a fault of the function.** By elimination (3.2).
- **That it needs a symbolic link that is followed.** Case 43 passed in the same run, and it never follows the link at the last part of the path (`O_NOFOLLOW`, and `symlink_metadata` after a failed open). This is weak by itself: one round of case 43 that passes says little when the answer came in 2 of 14 rounds that did follow a link. It is an inference from how a path is resolved, not from the count.
- **That it was place A.** By the sources, below: both wrong ends of the walk are folders that the open opens.
- **A mechanism, read from the sources of Linux.** Design review 1 fetched the sources at the tag v7.0 and at the master of that day (7.4) and found the same in both. The files of v7.0 are in the worktree, in `target/dr1-026/kernel-v7.0/` (ignored by git, the scratch of the review and no part of the task), and the lines named here were read again for this iteration. The line numbers are those of v7.0.
  1. `fs/namei.c`, `pick_link` (lines 2004 to 2084). The lockless path walk checks the directory entry of the link (line 2013), takes the text of the link with `res = READ_ONCE(inode->i_link)` (line 2055) and then reads it byte by byte, with no hold on the inode. A text that is empty ends at `all_done: // pure jump` (line 2081): no link is followed, and the walk stays where it stands, which is the folder that holds the link. A text that is `/` and then nothing has moved the walk to the root before it ends there.
  2. `fs/ext4/namei.c`, `ext4_symlink` (from line 3354): a link text of up to 59 bytes is kept in the inode itself, in `i_data`, and `i_link` points at it. `fs/ext4/inode.c`, `ext4_evict_inode` (lines 255 to 263): when the inode of such a link is given up, `memset(EXT4_I(inode)->i_data, 0, …)` erases the text, under the comment “Erase i_data so that it becomes a valid empty block map”. `fs/dcache.c`, `dentry_unlink_inode` (line 450): the inode of a link that a rename replaced is given up at once; only its memory is freed after the readers have left.
  3. So a reader that has checked the entry of the old link and is then delayed, by an interrupt or because the host took its processor away, can read a text that was erased meanwhile.
  4. A link at the last part of the path. With an empty text `pick_link` itself puts the link away (line 2082) and gives no link to follow; with a text that is erased after its first bytes were read, `open_last_lookups` puts it away before the last step (lines 4554 and 4622). Nothing checks the link after that: `try_to_unlazy` (lines 930 to 957) checks the links that are still held (`legitimize_links`, lines 882 to 897) and the place where the walk stands, which is a folder that exists. The open then succeeds on the folder that holds the link, or on the root. In the test the name `t/p` is the link, so the wrong ends are `t` and `/`. Both are folders, the function is told “directory” by the handle (place A), and `Folder` is the only wrong answer that this layout can give.
  5. A link that stands for a folder above the last part of the path. `link_path_walk` (from line 2575; the branch at line 2658) gets no link to follow and goes on with the rest of the path from where it stands. The rest of the path is then looked up under the folder that holds the link, or under `/`. No test of this task has that layout, and nothing of the kind was seen. What a caller would get is in 3.5.
  6. `mm/shmem.c`, `shmem_symlink` (from line 4104): tmpfs keeps the text of a link in memory of its own, which is freed only after the readers. On tmpfs the answer would not come.

  This fits what was seen: a folder and nothing else, only with `Follow`, rarely, on the slowest of the three runners, never on macOS.
- **What of it is not verified.** Nothing was reproduced. Ubuntu builds its kernel from 7.0 with patches of its own, which nobody read. By the files of the runner image that the review fetched (the readme and `configure-environment.sh` of `actions/runner-images` at the tag `ubuntu26/20261214.36`), the kernel of the image is `7.0.0-1024-azure`, on AWS `7.0.0-1021-aws`, and its build masks `tmp.mount` under the comment “Keep /tmp on the root disk like earlier images”; that the root disk is ext4 is usual for these images and is printed nowhere that was read. That the erasing runs from the front to the back is a reading of one `memset` of 60 bytes: with another order a text that is cut at the end of a name is thinkable, and a link at the last part would then be opened as a folder on the way to its target, which is a folder too. Whether the defect is known upstream was not looked up. The line of D11 prints the kernel and the file system in the one Linux run of this task.

### 3.5 Unknown

- The file system of `/tmp` on the runner and the kernel as Ubuntu builds it. The line of D11 prints both from the next Linux run on.
- Which folder was opened. By the sources, `t` or `/`.
- Whether the answer is a chance of every run or a property of the host that a run gets: both failures were in the same run.
- Whether `Folder` is the only wrong answer of the system. For the layout of the test it is, by the sources (3.4, point 4). For another layout it is not, by the same sources (3.4, point 5): when a link that stands for a folder above the last part of the path is replaced during the call, the rest of the path is looked up under the folder that holds the link, or under `/`. The call is then `Io` with `NotFound`, when nothing has that name there; another refusal, when what has that name is no regular file or may not be opened; or an `Ok` of the file that has that name there. None of this was seen, and no test of this task has the layout. `open_regular` could not tell: its values and its bytes are those of the file that the system opened (V4 of 135), and no open in user space excludes it other than by following no link at all. Iteration 1 described the wrong file as “the target path of the link, cut short”; that was wrong. Through a link at the last part only a folder is reached, never another file; the other file is the rest of the path under another folder.
- Whether the answer can come without any symbolic link on the path. By the sources it cannot: a hard link has no text to read, and the lockless walk checks the entry where it stands once more before the open (`try_to_unlazy`, line 943), which a rename over that entry fails. Case 44 watches it (D4).

### 3.6 What would prove or refute it on a Linux host

Each is minutes of work on a Linux machine, a virtual machine or a container; none can be done here.

| Check | Supports the inference | Refutes it |
| --- | --- | --- |
| The file system that holds the folder of a round on the runner: the line of D11, in every run on Linux | ext4 | tmpfs, or any file system that frees the text of a link only after the readers have left: then the mechanism of 3.4 is not the cause, and only the elimination of 3.2 stands |
| The round of case 24 many times on ext4 and on tmpfs of the same machine | `Folder` comes on ext4 and never on tmpfs | It comes on both, or on neither |
| The same round, with a second hard link kept to every link that is replaced, so that its inode is not given up | `Folder` no longer comes | It still comes |
| The same round, with link targets of 60 bytes and more, which ext4 keeps outside the inode | `Folder` no longer comes | No difference |
| A raw `open` and `fstat` in the reader, comparing a folder that was opened with `t` and `/` | The folder is one of the two | Another folder, or the open fails and a `stat` answers (place B) |
| The round of case 44, hard links only, many times | Never a third answer | A third answer: the answer needs no link, and D1 falls (9.3) |
| A link above the last part: `t/d/f` read while `t/d`, a link to a folder, is replaced by a link to another folder, with a file `t/f` in place | `Ok` of `t/f` comes now and then, and without `t/f` an `Io` with `NotFound` | Neither comes: then point 5 of 3.4 is read wrongly, and the texts of D10 say more than is true |
| The kernel sources of the runner: Ubuntu’s `7.0.0-1024-azure` | The lines of 3.4 are in it unchanged | A patch changes `pick_link` or `ext4_evict_inode` |

The first row needs no Linux machine and no change of CI: the swap support prints the kernel, the processors and the mount of the folder of a round in every run on Linux (D11), so the one Linux run of the publish answers it. The last row of iteration 1, the sources of Linux themselves, is done: design review 1 read them (3.4).

## 4. Decisions

- **D1. The verdict: a wrong expectation on Linux, not a fault of the function.** The specification of 135 listed, in section 14 (“Unverified”), what it expected of Linux without having run it, and one row says: “A symbolic link, and a hard link, can be renamed over another entry in one step, and a lookup of the name never fails meanwhile”, from `rename(2)`, first run by the cases 24, 25 and 43. Run 52703623407 showed that row wrong for a symbolic link that is followed while it is replaced. The same section says what follows: “A wrong expectation in a frozen test is then a change through specification review.” The verdict rests on 3.1 to 3.3. The sources of Linux support it (3.4) and do not show it, so it stays an assumption (A1) until a Linux host shows the cause.
- **D2. The behaviour of `open_regular` does not change.** What a caller sees stays as 135 has it: the values and the bytes are of the handle (V4), a named pipe does not hold the call (N1), the one question about the path only chooses an error (O7), and one call is one open (O8). `NotRegular` with `Folder` is a refusal: no file is handed out, so no wrong grant follows from it. Three changes were considered and rejected:
  - *Open again when the handle is a folder and the caller said `Follow`.* It breaks O8. It builds an unproven cause into the function. It lowers a chance and promises nothing: the second open can meet the same instant. And it does nothing for a replaced link above the last part of the path (3.5), where the answer need not be a folder at all.
  - *Compare the handle with a question about the path.* That is the question that a swap can turn into a wrong answer, which 135 removed (D2 of 135).
  - *Resolve links in user space.* A new feature, and a new place for the same race.
- **D3. The expectation is widened only as far as the system was seen to force it.** In the cases 24 and 25, and on Linux only, a third answer is allowed: `NotRegular` with `Folder` and the path `t/p`. It need not come. macOS keeps the two answers of 135. Case 43 is not widened. No answer that the mechanism of 3.4 only predicts is allowed.
- **D4. A new strict case 44.** Two regular files take the name in turn by hard links, the call is with `Follow`, and only the two answers of case 24 are allowed, on both systems. The name is the file itself and no symbolic link is followed, so what `rename(2)` promises is all the case needs. It does two things: it keeps a strict check of V4 and C1 of 135 on Linux, which the cases 24 and 25 no longer are for the one answer `Folder`; and it is the watch for “the answer comes without a link” (3.5).
- **D5. Every swap case is several rounds, by the system.** 20 on Linux and 2 on macOS, chosen by `pero_platform::Platform::current()`; each round has a temporary folder and a wait of its own. The number is a count of rounds, not a time, and nothing asserts how long a round takes (`CLAUDE.md`, “Tests and time”). Why by the system: the answer was seen only on Linux, and a round costs about 0.1 s there and 0.45 to 0.7 s on macOS, where `scripts/check.sh` runs in every iteration of every task. Why the acceptance crate may ask: `CLAUDE.md`, “Platform module” (other crates ask which system they run on and get a value, so both branches are compiled on both systems).
- **D6. Every run prints the numbers of each swap case.** One line per case on standard error, for a passing case too, so that the one Linux run of the publish and every later check say how often each answer came. The line is built whole and written with one write, so that no line of the test runner lands inside it in a log that joins both outputs.
- **D7. A round starts with `other` under the name in the way of the case** (`other.put(&name)`), so that a case of hard links starts with a hard link. For the cases 24, 25 and 43 nothing changes: their `other` is a symbolic link.
- **D8. The amendments of 135 hold from the merge of 026**, in the way 021 amended 013 and 019 amended 012: one pointer paragraph under the iteration line, the new text in place with a short mark, and statements here that the closed files hold exactly the new texts (section 8). The developer applies them; the designer writes no file of another task’s folder.
- **D9. No new unit test.** What the function answers when the system hands it a folder for a path that names a regular file is exactly the unit test of case 28 of 135, `look_refuses_a_folder_handle_when_the_path_names_a_regular_file` in `crates/pero-platform/src/open.rs`: `look` gets a handle of a folder whose path names a regular file by then, and answers `NotRegular` with `Folder`. That is the test double for place A, and it exists. Place B cannot be forced without a seam in the function, which D2 does not add; the acceptance case 12 (b) of 135 holds its mapping.
- **D10. Every text keeps apart what was seen and what was read.** The documentation comment (section 5), the amended texts of 135 (section 8) and the notes for other tasks (section 10) say two things and mark each. *Seen*: the last part of the path is a symbolic link that is followed and is replaced during the call; the answer is `NotRegular` with `Folder`; nothing is handed out. *Not seen, read from the sources of Linux*: a replaced link that stands for a folder above the last part can give `Io` with `NotFound`, another refusal, or an `Ok` of the file that has the rest of the path under the folder that holds the link or under `/`; the function reports the file that the system opened and cannot tell. No text says “never a grant” or “the next call is right” beyond the first case, and no text says of an `Ok`, or of a file that is handed out, that it is never touched or never affected when the path changes during the call. K5 of 135 no longer says it (8.1 (b)), and since iteration 3 neither do the three other places that said it: the comment of `open_regular` (section 5, the first place), the point of section 12 of 135 on the kind in an error (8.1 (m)), and C1 of 135, which called the file “the one that the path named at the open” (8.1 (n)). What stands in its place is the same in all four: an `Ok` is always the file that the system opened, with the values and the bytes of that one file (V4 of 135). What a caller needs follows as a condition on the operator and not as a promise of the function: no symbolic link on the path of a file that must not be misread is replaced or removed while the daemon runs; the file itself is replaced by a rename (section 10). “Or removed” is of iteration 3 (finding 5 of design review 2), and it is read from the sources and not seen: a link that is removed is given up as one that a rename replaces is. `fs/namei.c`, `vfs_unlink` (from line 5450), calls `d_delete_notify` (line 5491); `fs/dcache.c`, `d_delete` (lines 2517 to 2536), calls the same `dentry_unlink_inode` (line 2530) that 3.4 names. The step between the two, `d_delete_notify`, is in a header that is not among the files in the worktree and was not read; the comment above its call, at line 5486, speaks of `d_delete()`. Nothing was seen for a link that is removed, and no test removes one.
- **D11. The swap support prints the facts of the system itself.** On Linux, once in a run of the target, the first round writes one line directly to standard error: the release of the kernel (`/proc/sys/kernel/osrelease`), the processors (`std::thread::available_parallelism()`), and the mount that holds the folder of that round, with its mount point, its file system type, its source and its options (`/proc/self/mountinfo`). Only `std`, no `cfg`, no new dependency, no change of CI. A part that cannot be read is written as its error, and no verdict depends on the line. Why: whether the folder is on ext4 decides whether the mechanism of 3.4 can be the cause at all, and the kernel and the processors decide how the counts are read; this task gets one Linux run, and a second design pass must not start as blind as this one. Why on Linux only: the two texts exist only there, and the answer was seen only there. Why it may read outside its folder: the two texts are what the system says of itself, they are read with `std` and never through the function under test, and T1 of 135 and the header of `main.rs` say so in one sentence each (sections 6.1 and 8.1 (k)).
- **D12. Two tests of the support, the cases 58 and 59.** Neither calls the function under test or opens anything. Case 58 gives the judge of the third answer built answers, so the branch of `folder_on_linux` for Linux runs in every run on Linux, whether or not the system gives the answer; on macOS it holds that the answer is never allowed. Case 59 gives the line of D11 built texts, so the choice of the mount and the wording of a failed read are tested on both systems, although the line is written only on Linux. They are cases of this task, in the target `platform_open`, because that is where the support lives.

**Agreement with the rule of 135 and with the concept.**

- *The rule of 135.* The rule forbids calling such a failure flaky and rerunning it; it names two verdicts, and section 14 of 135 names the way for the second one, a change through specification review. This task takes that way. Design review 1 weighed whether the second verdict is the right one of the two (D1) and found that it is.
- *The concept, “Secrets”* (“an env file per space, separate from workflows, readable only by the daemon’s user”), and the purpose of 135, an open that a swap cannot turn into a wrong grant or into a daemon that waits. The answer that is allowed here breaks neither: it is a refusal, nothing is read, nothing is handed out, and the daemon is not held. What it costs is that a secrets file which is itself a symbolic link can be refused once, with a message that calls it a folder, in the instant in which that link is replaced.
- *What stays open for the concept* is not the answer that is allowed here but what the sources say of a link above the last part of the path (3.5): one read that misses the file, or meets another file. The function cannot see it and cannot guard against it without refusing every link on the path. Three things bound it, and none removes it: whoever can replace that link can point it at any file by intent, so the instant gives nobody a file they could not already name; the checks of the owner and of the mode in 136 are made on the handle, so they hold for whatever was opened; and the concept already says, in a known limitation of “Access to spaces”, that “developers who share one daemon therefore trust each other”. This task states the case exactly in every text (D10), hands it to 136, 232 and 302 as a condition on the operator (section 10), and lists the decision for the person (section 13).

## 5. The function

No behaviour, no signature and no type changes. In `crates/pero-platform/src/open.rs` only the documentation comment of `open_regular` changes, in two places. The line numbers are those at main 18f3b9d.

1. The sentence that ends the second paragraph of the comment, in the lines 161 and 162: two lines become four. This place is of iteration 3 (finding 1 of design review 2).
2. The list of limits: line 165 changes, and ten lines follow line 172.

So 15 lines are added and 3 are removed. Each old text below stands exactly once in the file, and no other comment of the file says of an `Ok`, or of a file that is handed out, that a path which changes cannot affect it (`notes.md`, “Design 3”, lists what was searched). The third limit keeps apart what was seen and what was read from the sources (D10); the first place says nothing of either and points to it.

**The first place.** The old sentence ends in “a file that is handed out is never affected”. That is the claim that D10 withdraws: by the sources of Linux the system can open another file through a link that is replaced (3.5), and the function hands out what the system opened. The new text keeps what is true, that the values and the bytes are those of the one file that was opened, and its last sentence only points to the third limit. Line 160 does not change; it is quoted so that the old text stands once in the file. Old, lines 160 to 162:

```text
/// the open. When the path comes to name another entry during the call, the kind of an error
/// may be that of either entry, and with `Refuse` a link can then be an `Io`; a file that is
/// handed out is never affected.
```

New:

```text
/// the open. When the path comes to name another entry during the call, the kind of an error
/// may be that of either entry, and with `Refuse` a link can then be an `Io`. A file that is
/// handed out is always the file that the system opened, with the values and the bytes of
/// that one file. For a symbolic link on the path that is replaced during the call, the
/// third limit below applies on Linux, to the error and to the file that is opened.
```

**The second place.** The third limit is new. Iteration 3 changed two things in its text: the words “a link that is removed does the same”, in the half that is read from the sources, and “replacing or removing no link” in its last sentence (finding 5 of design review 2; D10). Old, lines 164 to 172:

```text
/// The call checks no mode, no owner and no folder above the file, reads no byte and may be
/// called on the thread of the daemon. Two limits:
///
/// - It takes the time of the file system: finding the path, the open and one question. On a
///   volume that hangs, the call hangs with it.
/// - An entry that is not a regular file is opened for a moment, for reading and without
///   waiting, and closed at once. What the entry itself does at an open and at the last
///   close still happens: a writer that waited for a reader of a named pipe goes on, and a
///   device does what its driver does.
```

New:

```text
/// The call checks no mode, no owner and no folder above the file, reads no byte and may be
/// called on the thread of the daemon. Three limits:
///
/// - It takes the time of the file system: finding the path, the open and one question. On a
///   volume that hangs, the call hangs with it.
/// - An entry that is not a regular file is opened for a moment, for reading and without
///   waiting, and closed at once. What the entry itself does at an open and at the last
///   close still happens: a writer that waited for a reader of a named pipe goes on, and a
///   device does what its driver does.
/// - On Linux, a symbolic link on the path that is replaced by another during the call can
///   lead the system astray for that one call. Seen: when the last part of the path is such
///   a link and is followed, the call can be `NotRegular` with [`EntryKind::Folder`] although
///   the path names no folder before or after; nothing is handed out then. Not seen, and
///   read from the sources of Linux: a link that is removed does the same, and when such a
///   link stands for a folder above the last part, the system can look the rest of the path
///   up from the folder that holds the link or from `/`, and the call is then an `Io` of the
///   kind `NotFound`, another refusal, or an `Ok` of the file that has that name there. The
///   function cannot tell: it reports the file that the system opened. Replacing the file
///   itself by a rename, and replacing or removing no link on its path, meets none of this.
```

The new lines of both places hold none of the texts that the frozen case 26 of 135 searches the file for (`unsafe`, `target_os`, `libc::`), and none is longer than the longest line of the file today, 94 characters.

## 6. The frozen tests: what changes

Everything under `tests/acceptance/` is frozen. The changes below are approved by the design review of this task and made by the acceptance test author in step 2a; the main session then records the new commit of the three files. No other file under `tests/acceptance/` changes.

**What binds.** Every line of the three files that is changed or removed is listed here with its number at main 18f3b9d, its old text, its new text and the reason. What is added is bound by the interface and the behaviour written here and by the statements of section 7. The whole change also exists as one unified diff against 18f3b9d, `frozen-change.diff` in this folder: it applies with `git apply` from the root of the worktree (`git apply --check` passed), and it is the text with which the measurements of iteration 2 in section 9 were made. The author applies it, or writes the same; an author who departs from it in an added line says so in `notes.md`.

**What iteration 2 changed in it**, on the findings 2, 4, 6 and 9 of design review 1: the line of the system (main-5; in swap-3, swap-6, swap-10 and swap-12), the two tests of the support (main-4, swapped-3, swapped-10, swapped-11), the one write of the line of a case (swap-10), and the words “was seen to be answered as a folder” in place of “was seen to open a folder” (swap-2, swapped-2). The changes keep their numbers; main-4, main-5, swapped-10 and swapped-11 are new.

### 6.1 `tests/acceptance/tests/platform_open/main.rs`

| Change | Lines | Old | New | Why it cannot be avoided |
| --- | --- | --- | --- | --- |
| main-1 | 8 | `//! has one test: the cases 1 to 26 and 43. A case with several parts is one test that walks` | `//! has one test: the cases 1 to 26, 43 and 44. A case with several parts is one test that walks` | The header lists the cases of kind A, and case 44 is one |
| main-4 | 11 | `//! check.` | Three lines, below | The header says which tests the target holds. The cases 58 and 59 are tests of it and stand in no list of 135 |
| main-5 | 20 | `//!   Case 26 only reads the source text of the crate (T1).` | Five lines, below | The point states T1: what a test touches outside its folder. The line of D11 reads two texts of the system, so the rule says so where it is stated |
| main-2 | 28 to 30 | See below | See below | Line 28 lists the swap cases. Lines 29 and 30 state T4, “no case expects different things of them”, which D3 and D5 make false as it stands |
| main-3 | 46 | `//! The cases 24, 25 and 43 give a name to one of two entries in turn while they call; their` | `//! The cases 24, 25, 43 and 44 give a name to one of two entries in turn while they call; their` | As main-1 |

main-4, new:

```text
//! check. Two tests more are the cases 58 and 59 of
//! `tasks/026-platform-open-swap-answer/test-cases.md`: they give built values to the support
//! of the swap cases, do not call the function under test and open nothing.
```

main-5, new:

```text
//!   Case 26 only reads the source text of the crate. On Linux the support of the swap cases
//!   reads, once in a run of the target, what the system says of itself in
//!   `/proc/sys/kernel/osrelease` and `/proc/self/mountinfo`, and resolves the links in the
//!   path of one folder of a round, for one line of its output; no verdict depends on that
//!   line (T1).
```

main-2, old:

```text
//!   swap in the cases 24, 25 and 43 (T3).
//! - Both systems run every case and no case expects different things of them. The
//!   acceptance crate has no `cfg(target_os)` and no `unsafe` (T4).
```

main-2, new:

```text
//!   swap in the cases 24, 25, 43 and 44 (T3).
//! - Both systems run every case, and no case expects different things of them, with one
//!   exception that task 026 made: on Linux the cases 24 and 25 allow one answer more, and a
//!   swap case is more rounds there. The acceptance crate has no `cfg(target_os)` and no
//!   `unsafe`; a test that must know the system asks `pero_platform::Platform::current()` (T4).
```

The lines 46 to 51, which hold the standing rule, keep their words but for the list of cases in line 46.

### 6.2 `tests/acceptance/tests/platform_open/support/swap.rs`

| Change | Lines | What | Why it cannot be avoided |
| --- | --- | --- | --- |
| swap-1 | 1 | `cases 24, 25 and 43:` becomes `cases 24, 25, 43 and 44:` | The header names the cases of the module |
| swap-2 | 6 to 10 | The header says how a round starts and that the name “leads to one of the two at every moment”. New text below | Line 6 is false for case 44 (D7). Lines 9 and 10 are the expectation that the run showed wrong for a link, and a reader of the frozen file must find the reason for the third answer where the round is described |
| swap-3 | after 31 | A paragraph on the rounds and on the line of the system. Text below | The header describes a round; D5, D6 and D11 add what a case is and what a run writes |
| swap-4 | 43 | `use pero_platform::{LastLink, OpenError, open_regular};` becomes `use pero_platform::{LastLink, OpenError, Platform, open_regular};` | `rounds_of_a_case` and the line of the system ask the system (D5, D11) |
| swap-5 | 46 | `use super::{Answer, at, link};` becomes `use super::{Answer, at};` | After swap-12 nothing here calls `link`, and an unused import fails the linter |
| swap-6 | after 50 | Two constants of the rounds; two constants and one flag of the line of the system. Text below | D5, D11 |
| swap-7 | 55 to 56 | The documentation of `Entry::HardLink`. Text below | It says “Only `one` of case 43”, which case 44 makes false |
| swap-8 | 61 to 66 | Removed: `fn path(&self) -> &Path { match self { Entry::Link(path) \| Entry::HardLink(path) => path, } }` and the empty line after it | After swap-12 nothing calls it, and dead code fails the linter |
| swap-9 | 188 | `/// The floor of moves: 3 000 in the cases 24 and 25, 2 000 in case 43.` becomes `/// The floor of moves: 3 000 in the cases 24 and 25, 2 000 in case 43, 1 000 in case 44.` | The floor of case 44 |
| swap-10 | after 238 | New items: `Counts`, `rounds_of_a_case`, a private guard, `rounds`; `write_the_system`, `system_line` and a private `mount_of`. Interface below | D5, D6, D11 |
| swap-11 | 403 to 404 | `/// joined.` and `pub fn round(t: TempDir, plan: Plan) {` become `/// joined. A round that passed returns its numbers.` and `pub fn round(t: TempDir, plan: Plan) -> Counts {` | The numbers of a round that passed must reach the line of D6 |
| swap-12 | 420 to 421 | The start of a round. Text below | D7: `link(&name, other.path())` makes a symbolic link whatever the entry is, so case 44 would start with a link. D11: the round knows its folder, so it is the place that writes the line of the system |
| swap-13 | 475 | `(Outcome::Floors, Some(Ok(()))) => {}` becomes an arm that returns the `Counts` of the round. Text below | As swap-11 |

swap-2, old:

```text
//! - At the start `t/p` is a symbolic link to `other`.
//! - The swapper makes `t/next` and renames it over `t/p`, first for `one` and then for
//!   `other`, until a flag tells it to stop, and counts its moves. A rename puts the new entry
//!   in the place of the old one in one step, so the name leads to one of the two at every
//!   moment. The entries themselves are never changed.
```

swap-2, new:

```text
//! - At the start `t/p` is `other`, brought under the name as the case says: by a symbolic
//!   link, or by a hard link, so that the name is the entry itself.
//! - The swapper makes `t/next` and renames it over `t/p`, first for `one` and then for
//!   `other`, until a flag tells it to stop, and counts its moves. A rename puts the new entry
//!   in the place of the old one in one step, so the name is one of the two at every moment.
//!   The entries themselves are never changed. What the system opens through a symbolic link
//!   that is being replaced is another matter: on Linux such a call was seen to be answered
//!   as a folder (task 026). So the cases 24 and 25, which move two links, allow that answer
//!   on Linux, and case 44 moves two hard links and allows no third answer anywhere.
```

swap-3, inserted before the line `//! Nothing here sleeps or reads the time, and nothing asserts how long a round takes.`:

```text
//! A case is several rounds, one after the other, each in a temporary folder of its own and
//! with a wait of its own (task 026): [`rounds`] runs them and writes the numbers of the case
//! directly to standard error, so that the output of every run says how often each answer
//! came. On Linux, where one answer more is allowed, the first round of a run also writes one
//! line with what those numbers are read against: the kernel, the processors and the mount
//! that holds the folder of the round ([`system_line`]).
//!
```

swap-6, inserted after the constant `CALLS_FLOOR`:

```rust
/// The rounds of a case on Linux, where an answer that comes once in many thousand calls was
/// seen and one run of the check has to show it.
pub const ROUNDS_ON_LINUX: u64 = 20;

/// The rounds of a case on macOS: more than one, so that every run walks from one round to
/// the next.
pub const ROUNDS_ON_MACOS: u64 = 2;

/// The text of Linux with the release of the kernel.
const KERNEL_RELEASE: &str = "/proc/sys/kernel/osrelease";

/// The text of Linux with the mounts that this process sees (proc(5), `mountinfo`).
const MOUNTS: &str = "/proc/self/mountinfo";

/// Whether this run of the target has written the line of the system.
static SYSTEM_WRITTEN: AtomicBool = AtomicBool::new(false);
```

swap-7, old and new:

```text
    /// `t/next` is a new hard link of the entry, so that the name is the file itself. Only
    /// `one` of case 43.
```

```text
    /// `t/next` is a new hard link of the entry, so that the name is the file itself: `one`
    /// of case 43 and both entries of case 44.
```

swap-10, the interface of what is added between `enum Outcome` and `struct Round`:

```rust
/// The numbers of the rounds of a case that passed.
pub struct Counts { /* private: the case, its answers, the rounds, the calls, the moves,
                       and how often each allowed answer came, in the order of the answers */ }

/// The rounds of a case on the system that runs the tests: `ROUNDS_ON_LINUX` for
/// `Platform::Linux`, `ROUNDS_ON_MACOS` for `Platform::Macos`.
pub fn rounds_of_a_case() -> u64;

/// A case: `rounds_of_a_case()` rounds, one after the other. `one_round` makes the temporary
/// folder and the entries of the case and runs one `round` in them.
pub fn rounds(one_round: impl FnMut() -> Counts);

/// The line of the system, from what was read: the release of the kernel, the processors,
/// the folder of a round with its links resolved, and the text of `mountinfo`.
pub fn system_line(
    release: std::io::Result<String>,
    processors: std::io::Result<usize>,
    folder: std::io::Result<std::path::PathBuf>,
    mounts: std::io::Result<String>,
) -> String;
```

**The line of a case.** `rounds` keeps the sum of the `Counts` of the rounds that passed in a private guard. When the guard is dropped, which is when the case has ended and also while a later round fails, and at least one round has passed, it builds the line below with its line feed as one text and writes it with one `write_all` directly to `std::io::stderr()`, which the test runner does not hold back for a passing test; it ignores an error of the write:

```text
platform_open: case {N}: {P} of {R} rounds passed; the numbers of the reader: {C} calls returned, {M} moves, {K} times {answer}, {K} times {answer}
```

`N` is the number of the case, `P` the rounds that passed, `R` is `rounds_of_a_case()`, `C` and `M` are the sums of the calls and of the moves of those rounds, and there is one `{K} times {answer}` for each text of `Plan::answers`, in their order, joined by a comma and a space. When no round passed, nothing is written; the failing round writes its own lines, as before.

**The line of the system.** `system_line` returns this text and one line feed after it:

```text
platform_open: the system: kernel {K}; processors {P}; the folder of a round {F}; its mount {M}
```

1. `{K}` is `release` without the white space at its ends, `{P}` is the number, and `{F}` is the path as `Path::display` writes it. Each of the three that is an `Err` is written as `not read: {error}`, with the error as its `Display` writes it.
2. `{M}` is `not looked for` when `folder` is an `Err`, and `not read: {error}` when `folder` is an `Ok` and `mounts` is an `Err`.
3. Otherwise `{M}` is taken from the lines of `mounts`, which are those of `/proc/self/mountinfo` (proc(5)). The fields of a line are separated by one space. The fifth is the mount point and the sixth the mount options; after any number of optional fields comes a field that is `-`, and after it the file system type, the source and the options of the file system. A line without these fields is passed over.
4. The line that is chosen: of the lines whose mount point is the folder or a folder above it, compared part by part as `Path::starts_with` compares, the one with the longest mount point; of several of the same length, the last in the text, which is the mount that lies over the others. A mount point that only begins with the same letters, as `/t` and `/tmpfs` do for the folder `/tmp/a`, is not one. A mount point with a space or a backslash in its name, which the text writes as a number, is not matched.
5. For the chosen line `{M}` is `{mount point}, type {type}, source {source}, options {mount options} and {options of the file system}`. When no line is chosen, `{M}` is `not found`.

`write_the_system(folder: &Path)` is private. Where `Platform::current()` is `Linux`, and if no earlier call in this process has done so, it writes `system_line(std::fs::read_to_string("/proc/sys/kernel/osrelease"), std::thread::available_parallelism() as a number, folder.canonicalize(), std::fs::read_to_string("/proc/self/mountinfo"))` with one `write_all` directly to `std::io::stderr()` and ignores an error of the write. Where it is `Macos` it reads nothing and writes nothing. It cannot panic, and no test reads what it wrote. `round` calls it with the path of its temporary folder before it brings `other` under the name, so before the swapper and the reader of the round exist. The flag is one `AtomicBool` of the process, so the swap cases, which run side by side, write the line once between them.

swap-12, old and new:

```text
    // At the start the name is a symbolic link to `other`.
    link(&name, other.path());
```

```text
    write_the_system(t.path());
    // At the start the name is `other`, brought under it as the case says.
    if let Err(error) = other.put(&name) {
        panic!("case {case}: the start of the round: {error}");
    }
```

swap-13, new:

```text
        (Outcome::Floors, Some(Ok(()))) => Counts {
            case,
            answers,
            rounds: 1,
            calls: round.numbers.calls.load(Ordering::Relaxed),
            moves: round.numbers.moves.load(Ordering::Relaxed),
            times: (0..answers.len())
                .map(|index| round.numbers.count(index))
                .collect(),
        },
```

Nothing else of the file changes: the floors, the three ends of the reader, `Seen`, `Judge`, `Plan`, the guard `Round` with its report of a failing round, the swapper and the reader are as they are.

### 6.3 `tests/acceptance/tests/platform_open/swapped.rs`

| Change | Lines | What | Why it cannot be avoided |
| --- | --- | --- | --- |
| swapped-1 | 1 | `//! Cases 24, 25 and 43:` becomes `//! Cases 24, 25, 43 and 44:` | The header names the cases of the module |
| swapped-2 | after 8 | Two paragraphs: on the third answer, and on the cases 58 and 59. Text below | The header says “A correct function gives no answer that is not allowed”; a reader must find here which answer is allowed since 026 and why it is not the function’s, and that two tests of the module call no function under test |
| swapped-3 | 10 to 13 | The imports. Text below | `folder_on_linux` takes a `&Path` and a `&Seen` and asks `Platform`; the cases call `rounds` and return `Counts`; the cases 58 and 59 build an `io::Error` and a `PathBuf`, walk `KINDS` and call `system_line` |
| swapped-4 | after 18 | `FOLDER_ON_LINUX` and `folder_on_linux`. Text below | D3 |
| swapped-5 | 22 to 25 | Case 24: one sentence more in its comment, and the test function becomes `rounds(round_of_case_24);` with its old body in `fn round_of_case_24() -> Counts` | D5; the comment says “no error” |
| swapped-6 | 41 to 53 | Case 24: `FOLDER_ON_LINUX,` after line 41; line 43 `judge: Box::new(move \|seen, _name\| {` becomes `judge: Box::new(move \|seen, name\| {`; line 49 `None` becomes `folder_on_linux(seen, name, 2)`; line 53 `);` becomes `)` | D3: the judge is the frozen expectation that the run showed wrong; the last line returns the numbers |
| swapped-7 | 58 to 61, 77 to 92 | Case 25: one sentence more in its comment; the test function becomes `rounds(round_of_case_25);` with its old body in `fn round_of_case_25() -> Counts`; `FOLDER_ON_LINUX,` after line 77; line 88 `_ => None,` becomes `_ => folder_on_linux(seen, name, 2),`; line 92 `);` becomes `)` | As swapped-5 and swapped-6 |
| swapped-8 | 101 to 102, 142 | Case 43: the test function becomes `rounds(round_of_case_43);` with its old body in `fn round_of_case_43() -> Counts`; line 142 `);` becomes `)` | D5. Its plan, its answers and its judge are unchanged |
| swapped-9 | after 143 | Case 44. Plan below | D4 |
| swapped-10 | after case 44 | Case 58. Below | D12: the branch of `folder_on_linux` for Linux is otherwise run only when the rare answer comes |
| swapped-11 | after case 58 | Case 59. Below | D12: the line of D11 is written only on Linux, and its text is otherwise seen by nobody before the one Linux run |

swapped-2, inserted after line 8:

```text
//!
//! One answer is allowed since task 026 that is not of the function: on Linux, and only
//! there, the cases 24 and 25 allow `NotRegular` with `Folder`. In both the name is a symbolic
//! link that is replaced while it is followed, and on Linux such a call was seen to be
//! answered as a folder (K5). In case 44 the name is the file itself, by a hard link, and no
//! such answer is allowed on either system.
//!
//! The cases 58 and 59 are of task 026 as well. They do not call the function under test:
//! they give built values to the judge of that answer and to the line that the support
//! writes of the system.
```

swapped-3, old and new:

```text
use pero_platform::{EntryKind, OpenError};

use crate::support::swap::{Entry, Plan, round};
use crate::support::{F, R, at, file, me, number_of_a_circle, pipe, same_path, temp};
```

```text
use std::io;
use std::path::{Path, PathBuf};

use pero_platform::{EntryKind, OpenError, Platform};

use crate::support::swap::{Counts, Entry, Plan, Seen, round, rounds, system_line};
use crate::support::{F, KINDS, R, at, file, me, number_of_a_circle, pipe, same_path, temp};
```

swapped-4, inserted after the constant `Y`:

```rust
/// The third answer of the cases 24 and 25, as a text.
const FOLDER_ON_LINUX: &str = "(c) on Linux only: NotRegular(Folder) with the path t/p";

/// The third answer of the cases 24 and 25: on Linux, `NotRegular` with `Folder` and the path
/// `t/p`, which is then the answer with this index. On macOS it is not allowed.
fn folder_on_linux(seen: &Seen, name: &Path, index: usize) -> Option<usize> {
    if Platform::current() != Platform::Linux {
        return None;
    }
    match seen.refused() {
        Some(OpenError::NotRegular {
            path,
            kind: EntryKind::Folder,
        }) if same_path(path, name) => Some(index),
        _ => None,
    }
}
```

swapped-5 and swapped-7, the sentence added at the end of the comment of each of the two cases: `On Linux the answer (c) is allowed as well.`

swapped-9, the plan of case 44, in the test `case_44_two_files_themselves_under_one_name_give_one_file_and_no_error` and its `round_of_case_44`: `t/x` is `file(&x, &X, 0o600)`, `t/y` is `file(&y, &Y, 0o640)`, and

```rust
Plan {
    case: 44,
    last_link: F,
    one: Entry::HardLink(y),
    other: Entry::HardLink(x),
    moves_floor: 1_000,
    answers: &[
        "(a) Ok(0600, me, 10) whose file gives ten bytes x",
        "(b) Ok(0640, me, 20) whose file gives twenty bytes y",
    ],
    // The judge of case 24 as it is at 18f3b9d: (a), (b), and `None` for everything else.
}
```

The cases 24 and 25 keep `Entry::Link` for both entries and their floor of 3 000 moves. The floor of case 44 is 1 000, because every move needs a new hard link, which is slow to make on macOS (0.56 ms a move on APFS, measured).

swapped-10, case 58, the test `case_58_the_third_answer_is_one_shape_and_is_allowed_on_linux_only`. It makes no file and calls `folder_on_linux(&seen, Path::new("/t/p"), 2)` with answers that it builds:

| The built answer | Expected |
| --- | --- |
| `Seen::Refused(OpenError::NotRegular { path: "/t/p", kind: EntryKind::Folder })` | `Some(2)` where `Platform::current()` is `Linux`, `None` where it is `Macos` |
| The same with each of the five other kinds of `KINDS` | `None` |
| `NotRegular` with `Folder` and each of the paths `/t`, `/`, `/t/p/` and `/t/q` | `None` |
| `Seen::Refused(OpenError::Io { path: "/t/p", source })`, with a `source` that the test makes with `io::Error::other` | `None` |
| `Seen::File { mode: 0o600, owner: 0, size: 10, bytes: Ok(ten bytes x) }` | `None` |

Every expectation but the first is the same on both systems. A message of a failing check begins with `case 58:` and names the built answer.

swapped-11, case 59, the test `case_59_the_line_of_the_system_names_the_mount_that_holds_the_folder`. It reads nothing of the system and calls `system_line` with texts that it builds. The text of the mounts has seven lines: a mount of `proc` at `/proc`; the mount `/` of the type `ext4`, source `/dev/root`, options `rw,relatime` and `rw,discard,errors=remount-ro`; a `tmpfs` at `/t` and one at `/tmpfs`; two mounts at `/mnt`, first an `ext4` with two optional fields and then an `xfs`, source `/dev/sdc1`, options `rw,relatime` and `rw,attr2`, with no optional field; and a line that is no line of mounts. With the release `7.0.0-1024-azure` and a line feed, and 4 processors:

| Given | The returned line, after `platform_open: the system: kernel 7.0.0-1024-azure; processors 4; the folder of a round ` |
| --- | --- |
| The folder `/tmp/.tmpAbCdEf`, the mounts | `/tmp/.tmpAbCdEf; its mount /, type ext4, source /dev/root, options rw,relatime and rw,discard,errors=remount-ro` |
| The folder `/mnt/work/.tmpAbCdEf`, the mounts | `/mnt/work/.tmpAbCdEf; its mount /mnt, type xfs, source /dev/sdc1, options rw,relatime and rw,attr2` |
| The folder `/tmp/.tmpAbCdEf`, an empty text of mounts | `/tmp/.tmpAbCdEf; its mount not found` |
| The folder `/tmp/.tmpAbCdEf`, mounts that are `Err(io::Error::other("no mounts"))` | `/tmp/.tmpAbCdEf; its mount not read: no mounts` |

and with all of the release, the processors and the folder an `Err` made with `io::Error::other`, with the texts `no release`, `no count` and `no folder`, the whole line is `platform_open: the system: kernel not read: no release; processors not read: no count; the folder of a round not read: no folder; its mount not looked for`. Every returned text is compared whole, with its one line feed at the end. A message of a failing check begins with `case 59:`.

### 6.4 Why not otherwise

- **Not the cases 24 and 25 by hard links, with a new case for links.** Tried first and measured on macOS. A round of hard links is bound by its moves, and the wrong shape “open without waiting, look at the handle, then take the values from the path” was first caught by the hard-link form of case 25 only at call 48 871 in one of ten runs: it would pass one round of 20 000 calls. With links the same shape is caught within the first hundred calls. Two files by hard links (case 44) catch it within the first thousand.
- **Not a test that hides the answer**, for instance by keeping the inode of every replaced link alive. That would build the unchecked mechanism of 3.4 into a frozen test; if the mechanism is wrong, the one Linux run of the publish fails again.
- **Not the same number of rounds on both systems.** With 10 rounds the four cases took 16.3 s together on macOS, against 3.0 s with 2 rounds and 1.1 s today.
- **Not a step of CI for the facts of the runner.** Iteration 1 left them to a step of the check job, which is a file of the main session and would have had to change before the one Linux run of this task. The test prints them itself (D11).
- **Not the line of the system on macOS.** Neither text of `/proc` is there, so the line would hold two errors in every local run and say nothing. Case 59 runs the text of the line on both systems instead.
- **Not a cap on the count of (c) in a test.** How often the system gives the answer is unknown and may be a property of the host (3.5); a cap would turn an answer of the system into a failing test on some host. A function that answered `Folder` now and then for a followed link, on Linux only, would pass the cases 24 and 25; nothing in `open.rs` can do that, since the file has no choice by system, and case 44 fails it for a path without a link. Statement P4 and section 9.3 make a count far above that of the failing run a finding, by the eyes of the session that reads the lines.

## 7. Statements

After the task these hold.

The function:

- **F1.** `open_regular`, its types and its signature are those of 135. Of the files under `crates/`, only `crates/pero-platform/src/open.rs` differs from main 18f3b9d, and only by the lines of section 5, which are lines of a documentation comment.
- **F2.** The documentation comment of `open_regular` holds the two new texts of section 5, character for character. It no longer says that a file that is handed out is never affected.
- **F3.** When the system hands the function a handle of a folder for a path that names a regular file, the call is `NotRegular` with the path that was given and the kind `Folder`, the handle is closed, and nothing is handed out (O6 and V4 of 135). The unit test of case 28 of 135 holds this and is unchanged.

The swap cases:

- **S1.** Case 24. On macOS every answer is (a) `Ok(0o600, me, 10)` whose file gives ten bytes `x`, (b) `Ok(0o640, me, 20)` whose file gives twenty bytes `y`, or (d) `Io` with the path `t/p` whose source is an error of the system of the kind `InvalidInput`. On Linux every answer is (a), (b) or (c) `NotRegular` with the kind `Folder` and the path `t/p`. Neither (c) nor (d) need come. (Text of 034: the answer (d), which S3 of `tasks/034-platform-open-macos-26/spec.md` defines.)
- **S2.** Case 25. On macOS every answer is (a) the file of S1 (a), (b) `NotRegular` with `NamedPipe` and the path `t/p`, or the (d) of S1. On Linux every answer is (a), (b) or the (c) of S1. (Text of 034: the answer (d).) The reader of every round ends.
- **S3.** Case 43. Its entries, its answers and its floor of 2 000 moves are those of 135, on both systems.
- **S4.** Case 44. `t/x` and `t/y` are the files of case 24, each comes under the name `t/p` as a new hard link, the call is with `Follow`, and every answer is (a) or (b) of S1, on both systems. Its floor is 1 000 moves.
- **S5.** The answer (c) is that one shape and nothing wider: the variant `NotRegular`, the kind `Folder`, the path equal to `t/p` byte for byte. Every other answer that 135 did not allow fails its case on both systems, with the one exception of the answer (d) of S1 in the cases 24 and 25 on macOS, and (c) fails the cases 24 and 25 on macOS and the cases 43 and 44 everywhere. (Text of 034: the exception.)
- **S6.** A swap case is `rounds_of_a_case()` rounds, one after the other: 20 where `Platform::current()` is `Linux`, 2 where it is `Macos`. Each round makes its own temporary folder and its own entries and waits with its own call of `wait_for`. The first round that fails fails the test, and no later round runs.
- **S7.** A round ends as in 135: by the first answer that is not allowed; when the swapper has ended; or by its floors, which are at least 20 000 calls, at least the floor of moves of the case, and each of (a) and (b) seen at least once. A failing round writes the lines that it wrote before.
- **S8.** A swap case of which at least one round passed writes the line of a case (section 6.2) to standard error once, whether the test then passes or fails.
- **S9.** At the start of a round the name is `other`, brought under it by `Entry::put`: a symbolic link in the cases 24, 25 and 43, a hard link in case 44.
- **S10.** Nothing in the target sleeps, reads the time or asserts how long something took. The acceptance crate has no `cfg(target_os)` and no `unsafe`; the system is asked only through `pero_platform::Platform::current()`.
- **S11.** The line of a case is built whole, with its line feed, and written with one `write_all` directly to `std::io::stderr()`.
- **S12.** On Linux a run of the target in which at least one round of a swap case starts writes exactly one line that begins with `platform_open: the system: `, directly to `std::io::stderr()` and with one write, before the swapper of that round is started. On macOS no such line is written, and neither text of `/proc` is read. A part that cannot be read stands in the line as `not read:` and its error. No test fails, and none changes its verdict, by what the line holds or by an error of its write. Outside its temporary folders the target reads for this line `/proc/sys/kernel/osrelease` and `/proc/self/mountinfo`, with `std` and never through the function under test, and it resolves the links in the path of one temporary folder; T1 of 135 names both from the merge of 026 (8.1 (k)).
- **S13.** `system_line` returns the text that section 6.2 defines under “The line of the system”, points 1 to 5, on both systems.
- **S14.** The cases 58 and 59 do not call `open_regular`, make no file and read nothing of the system. Case 58 holds S5 for built answers, on the system that runs it; case 59 holds S13.

The texts of 135:

- **M1.** `tasks/135-config-secrets-open/spec.md` holds the pointer paragraph and the new texts of section 8.1, character for character, and no other line of it differs from main 18f3b9d.
- **M2.** `tasks/135-config-secrets-open/test-cases.md` holds the pointer paragraph and the new texts of section 8.2, character for character, and no other line of it differs from main 18f3b9d.
- **M3.** The new texts hold from the merge of 026. Until then the old texts hold; nothing is built on either in between (section 10).

Proof and publish:

- **P1.** On macOS the target `platform_open` passes with 30 tests, 20 times in a row, and every run prints the four lines of S8 with `2 of 2 rounds passed` and no line of S12.
- **P2.** In the check of the pull request on Linux the target passes with 30 tests and prints the four lines of S8 with `20 of 20 rounds passed` and the one line of S12. The developer session that publishes the task copies these five lines into its report, with the number of times (c) came in the cases 24 and 25, and the main session records them on the board. No file is changed and nothing is committed after the push for this: `notes.md` is not where the lines go.
- **P3.** A failure of a swap case that names an answer, in that run or in any later one, is a finding and is not rerun. Section 9.3 says for each answer what it means and what follows. A round that fails in its own setup names no answer; it is not rerun to make it pass either, and section 9.3 has its row.
- **P4.** A run in which (c) came more often than once in a thousand calls of a case passes its tests and is a finding all the same: that is more than ten times the rate of the failing run, which was one in about 14 000 calls. The session that reads the lines reports the count, and section 9.3 says what follows.

The workspace:

- **W1.** The task changes these files and no other: the three files of section 6; `crates/pero-platform/src/open.rs`; `tasks/135-config-secrets-open/spec.md` and `test-cases.md`; this task folder; and the section `## 026-platform-open-swap-answer` of `docs/open-questions.md`, which the design wrote. `Cargo.toml`, `Cargo.lock`, the manifests of the crates, `CLAUDE.md` and everything under `.github/` are unchanged.
- **W2.** `scripts/check.sh` passes, and the lint for the target of the other system passes (case 38 of 135). Every acceptance target other than `platform_open` is unchanged.

## 8. Amendments of 135

The developer makes these changes and no other in the two files. A code block holds exact text: a whole paragraph, list item or table row, which is one line of the file, or, where the words above the block say so, one or two sentences of such a line. “Old” is the text at main 18f3b9d, and every old text stands exactly once in its file (checked by a script of this design, `notes.md`). Typographic quotation marks are part of the texts.

**From when.** The new text holds from the merge of 026. Until then the old text holds. Nothing is built on either in between: no task that calls `open_regular` writes its acceptance tests before 026 is merged (section 10).

### 8.1 `tasks/135-config-secrets-open/spec.md`

**(a) The pointer paragraph.** A new paragraph directly under the line `Design iteration 2.` (line 3), with an empty line before and after it:

```text
Task 026-platform-open-swap-answer changed statements of this specification after the first failure of the target `platform_open` on Linux (run 52703623407 of the pull request check, the cases 24 and 25), without a change of the function, of a type or of a signature. Changed: K5; W5; C1; in section 7, point 3 of “From the handle”, the first paragraph of “What the count shows”, one sentence of “Load”, T1 and T4; in section 11, the notes for 136 and for 115; in section 12, the end of the point on the kind in an error and one new point after it; and the row of `rename(2)` in section 14. The old and the new text of each stand in section 8 of `tasks/026-platform-open-swap-answer/spec.md`. This file holds the new text, and it holds from the merge of 026.
```

Iteration 3 added C1 and the point on the kind in an error to this paragraph, for the amendments (n) and (m) below.

**(b) K5** (line 179). The new text names three instances and marks which were seen (D10). Old:

```text
- K5. When the path comes to name something else during the call, an error may be the one of the entry before or of the entry after, and for a failed open the kind in `NotRegular` may be that of an entry that was not the one the open met. One instance has a case (43): with `Refuse`, when the open meets a link and the question of O7 then meets a regular file, the call is `Io` with the error of the open. That is the error of the system for a link that may not be followed, and it has the number that the system gives for a link in a circle. An `Ok` is never touched by any of this (V4, L2).
```

New:

```text
- K5. When the path comes to name something else during the call, an error may be the one of the entry before or of the entry after, and for a failed open the kind in `NotRegular` may be that of an entry that was not the one the open met. One instance has a case (43): with `Refuse`, when the open meets a link and the question of O7 then meets a regular file, the call is `Io` with the error of the open. That is the error of the system for a link that may not be followed, and it has the number that the system gives for a link in a circle. A second instance has cases (24 and 25), and it is the answer of neither entry: on Linux, when the last part of the path is a symbolic link that is followed, and that link is replaced by another during the call, the call can be `NotRegular` with `Folder` although the path names no folder before or after. This was seen, in run 52703623407 of the pull request check, and nothing is handed out then. A third instance was not seen and has no case; it is read from the sources of Linux (026, section 3.4): when a symbolic link that stands for a folder above the last part of the path is replaced during the call, the system can look the rest of the path up from the folder that holds the link, or from `/`, and the call is then `Io` of the kind `NotFound`, another refusal, or an `Ok` of the file that has that name there. Where no symbolic link on the path is replaced during the call, an error is the one of the entry before or of the entry after (case 44). An `Ok` is always the file that the system opened, with the values and the bytes of that one file (V4, L2); which file that is through a link that is being replaced is the answer of the system, and the function cannot tell. (Text of 026: the second and the third instance, the sentence on a path without such a link, and the last sentence, which stands in the place of “An `Ok` is never touched by any of this (V4, L2).”)
```

**(c) W5** (line 222). Old:

```text
- W5. Every new public item has a documentation comment with the meaning of sections 4 and 5; that of `open_regular` names N3 and the first point of section 12, and that of `mode()` names H5.
```

New:

```text
- W5. Every new public item has a documentation comment with the meaning of sections 4 and 5; that of `open_regular` names N3, the first point of section 12 and the point of section 12 on a link that is replaced, and that of `mode()` names H5. (Text of 026: the point on a link that is replaced.)
```

**(d) Section 7, point 3 of “From the handle”** (line 243). Old:

```text
3. By number, through the interface: a thread gives the path to one of two entries in turn, while another calls again and again (the cases 24, 25 and 43, with the convention “The swap” of `test-cases.md`). The entries are two files in case 24, a file and a named pipe in case 25, and in case 43, which calls with `Refuse`, a file itself and a symbolic link to another file. Every answer must be one that the case allows. In case 24 that is the mode, the size and the bytes of one and the same file. In case 25 it is that file or `NamedPipe`, and every call returns. In case 43 it is the file itself, `Link` or the one `Io` of K5, and never an `Ok` of the file behind the link. A correct function cannot fail these cases, on any machine and under any load: the entries are never changed, only the name moves, and a rename is one step. A function that asks the path and then opens it, or opens it and then asks the path, fails them by number. The precedent is case 84 of 014, a writer that is ended at a moment nobody chose.
```

New:

```text
3. By number, through the interface: a thread gives the path to one of two entries in turn, while another calls again and again (the cases 24, 25, 43 and 44, with the convention “The swap” of `test-cases.md`). The entries are two files in case 24, a file and a named pipe in case 25, and in case 43, which calls with `Refuse`, a file itself and a symbolic link to another file. In the cases 24 and 25 each entry comes under the name by a symbolic link; in case 44 the entries are the two files of case 24, and each comes under the name itself, by a hard link. Every answer must be one that the case allows. In case 24 that is the mode, the size and the bytes of one and the same file. In case 25 it is that file or `NamedPipe`, and every call returns. In case 43 it is the file itself, `Link` or the one `Io` of K5, and never an `Ok` of the file behind the link. In case 44 it is the mode, the size and the bytes of one and the same file, and nothing else on either system. On Linux, and only there, the cases 24 and 25 allow one answer more, `NotRegular` with `Folder`: the second instance of K5, an answer of the system for a link that is replaced while it is followed, which need not come. Apart from that answer a correct function cannot fail these cases, on any machine and under any load: the entries are never changed, only the name moves, and a rename is one step. A function that asks the path and then opens it, or opens it and then asks the path, fails them by number. The precedent is case 84 of 014, a writer that is ended at a moment nobody chose. (Text of 026: case 44, how the entries of the cases 24 and 25 come under the name, the answer of Linux, and the words “Apart from that answer”.)
```

**(e) Section 7, “What the count shows”** (line 247). Only the first two sentences of the paragraph change; the rest of the paragraph, from “The probe of iteration 2 holds”, stays as it is. Old, the first two sentences:

```text
**What the count shows.** A round of a swap ends when the reader has made 20 000 calls, the name was moved 3 000 times and the reader has seen both entries; in case 43 the floor is 2 000 moves, because every second move needs a new hard link, which is slow to make. A round ends at once at the first answer that is not allowed.
```

New, in their place:

```text
**What the count shows.** A round of a swap ends when the reader has made 20 000 calls, the name was moved 3 000 times and the reader has seen both entries; in case 43 the floor is 2 000 moves, because every second move needs a new hard link, which is slow to make, and in case 44, where every move needs one, it is 1 000. A round ends at once at the first answer that is not allowed. A case is several such rounds, one after the other, each in a temporary folder of its own and with a wait of its own: 20 on Linux and 2 on macOS, as `pero_platform::Platform::current()` says; and a case writes the numbers of the rounds that passed in one line to standard error. On Linux the first round of a run of the target also writes one line with the kernel, the processors and the mount that holds its folder, against which those numbers are read. (Text of 026: the floor of case 44, the two clauses on the rounds and the sentence on the line of Linux. What follows, and the table, are of iteration 2 and of single rounds on macOS; what was measured with the rounds is in section 9 of the specification of 026.)
```

**(f) T4** (line 276). Old:

```text
- T4. Both systems run every case. The acceptance crate uses no `cfg(target_os)` and no `unsafe`. No case expects different things of Linux and of macOS.
```

New:

```text
- T4. Both systems run every case. The acceptance crate uses no `cfg(target_os)` and no `unsafe`. No case expects different things of Linux and of macOS, with one exception: on Linux the cases 24 and 25 allow the answer `NotRegular` with `Folder` (K5), and a swap case is 20 rounds there and 2 on macOS. A test that must know the system asks `pero_platform::Platform::current()`. (Text of 026: the exception and the last sentence.)
```

**(g) Section 11, the note for 136** (line 315). Old:

```text
- **136-config-open.** Section 10, and `draft-136.md` for its designer.
```

New:

```text
- **136-config-open.** Section 10, and `draft-136.md` for its designer. K5 names two things for a path with a symbolic link that is replaced while the daemon reads, on Linux, and 136 takes in both. Seen: when the secrets file or the workflow file is itself the link, a read with `Follow` can be answered `NotRegular` with `Folder`; nothing is handed out, and a caller reports the refusal and keeps nothing of it. Not seen, read from the sources of Linux: when the link stands for a folder above the file, as the `current` link of a deploy does, one read can be `Io` with `NotFound`, another refusal, or an `Ok` of the file of the same name under the folder that holds the link or under `/`; `open_regular` cannot tell, and the checks of the owner and of the mode hold for the file that was opened, whichever it is. What a caller does with a `NotFound` or a refusal that one reload gets, and whether a path may lead through a link that is replaced or removed while the daemon runs, is for 136 to decide; the condition that this specification can give is that no symbolic link on such a path is replaced or removed while the daemon runs (section 12; 026, section 10). The draft cases 105 to 107 move a link at the last part of the path under a reader and allow two answers: on Linux they can meet the answer that was seen, so 136 allows it there, as the cases 24 and 25 do, or moves the files themselves by hard links, as case 44 does. CS2 of the draft says of a path that is changed during the call that the file is “the one before or the one after”; by the third instance of K5 that need not hold through a link that is replaced, so 136 does not take that sentence over as it stands. (Text of 026: everything after the first sentence.)
```

**(h) Section 11, the note for 115, its second point** (line 320). Old:

```text
  - A link at the place of a log is not always `NotRegular` with `Link`. When the path is given to another entry during the call, a link can be `Io` with the error of the system for a link that may not be followed (K5, case 43). So 115 takes only an `Io` of the kind `NotFound` as “the log is missing”, and every other `Io` as an error.
```

New:

```text
  - A link at the place of a log is not always `NotRegular` with `Link`. When the path is given to another entry during the call, a link can be `Io` with the error of the system for a link that may not be followed (K5, case 43). So 115 takes only an `Io` of the kind `NotFound` as “the log is missing”, and every other `Io` as an error. The second instance of K5, a folder for a link that is replaced, cannot come from the place of the log itself, because `Refuse` never follows a link there. Links in the folders above are followed (L3), and for those the third instance of K5 holds: one read can then take a log that is there as missing, or meet another file. 115 rests on a condition that the function cannot check: no symbolic link on the path of the data root is replaced or removed while the daemon runs (section 12). (Text of 026: the last three sentences.)
```

**(i) Section 12, a new point** directly after the point that begins “**The kind in an error can be that of another entry**” (line 335):

```text
- **On Linux a symbolic link that is replaced during the call can lead the system astray for that call.** Two things, and only the first was seen. Seen (K5; the cases 24 and 25): when the last part of the path is a link that is followed and is replaced by another, the call can be `NotRegular` with `Folder` although the path names no folder before or after. It came twice in one run of the pull request check, in about 28 000 calls, and never on macOS. It is a refusal: nothing is handed out. Not seen, and read from the sources of Linux and not from a run (026, section 3.4): the system reads the text of a link while the link is given up, as a link that is removed is too; when the link stands for a folder above the last part of the path, the rest of the path is then looked up from the folder that holds the link, or from `/`, and the call is `Io` with `NotFound`, another refusal, or an `Ok` of the file that has that name there. The function cannot tell and cannot guard: C1 is about the file that the system opened, and only an open that follows no link at all would exclude it. Who replaces the file itself by a rename, and replaces or removes no link on its path, meets none of this (case 44). So the condition for a path that must not be misread is one on the operator: no symbolic link on it is replaced or removed while the daemon runs. (Text of 026.)
```

**(j) Section 14, the row of `rename(2)`** (line 367). Old:

```text
| A symbolic link, and a hard link, can be renamed over another entry in one step, and a lookup of the name never fails meanwhile | `rename(2)` | 24, 25, 43 |
```

New:

```text
| A symbolic link, and a hard link, can be renamed over another entry in one step, and a lookup of the name never fails meanwhile. (Text of 026: run 52703623407 showed this wrong for a symbolic link that is followed while it is replaced: the call was answered as a folder in the cases 24 and 25. The row stands for a link that is not followed and for a hard link.) | `rename(2)` | 24, 25, 43; for hard links alone, 44 |
```

**(k) Section 7, T1** (line 273). Old:

```text
- T1. Every test works in a new `tempfile::tempdir()`. Outside it a test opens `/dev/null` and `/bin/sh` for reading, through the function under test, and reads no byte of either. No test names `/dev/zero`, `/dev/random`, a terminal or any file of a user.
```

New:

```text
- T1. Every test works in a new `tempfile::tempdir()`. Outside it a test opens `/dev/null` and `/bin/sh` for reading, through the function under test, and reads no byte of either. No test names `/dev/zero`, `/dev/random`, a terminal or any file of a user. On Linux the support of the swap cases reads, once in a run of the target and with `std`, what the system says of itself in `/proc/sys/kernel/osrelease` and `/proc/self/mountinfo`, and resolves the links in the path of one folder of a round, for one line of its output; no verdict depends on that line. (Text of 026: the last sentence.)
```

**(l) Section 7, “Load”** (line 267). One sentence of the point changes; the rest of the point stays. Old:

```text
The three cases may run at the same time, as the test runner starts them; in one process a round then took 1.0 to 1.1 seconds.
```

New:

```text
The four cases may run at the same time, as the test runner starts them; with the three cases of iteration 2 in one process a round then took 1.0 to 1.1 seconds. (Text of 026: “four”, and the words on the three cases of iteration 2.)
```

**(m) Section 12, the point on the kind in an error** (line 335). Added in iteration 3, on finding 1 of design review 2. The point is the short form of K5, and its last sentence makes the claim that (b) took out of K5; the new point of (i) stands directly under it and says the opposite. Old:

```text
- **The kind in an error can be that of another entry** when the path changes during the call, and with `Refuse` a link can then be `Io` and not `NotRegular` (K5; case 43). No `Ok` is affected.
```

New:

```text
- **The kind in an error can be that of another entry** when the path changes during the call, and with `Refuse` a link can then be `Io` and not `NotRegular` (K5; case 43). An `Ok` is always the file that the system opened, with the values and the bytes of that one file (V4). For a symbolic link on the path that is replaced during the call, the next point applies on Linux, to the error and to the file that is opened. (Text of 026: the last two sentences, which stand in the place of “No `Ok` is affected.”)
```

The point still begins with the words by which (i) finds its place, and “the next point” is the point of (i). Its last sentence only points there: what was seen and what was read is marked in that point.

**(n) C1** (line 228). Added in iteration 3, on finding 2 of design review 2. What C1 is for holds: the checks and the read are of one file. Which file that is, is the file that the system opened, as (i) reads C1. Old:

```text
- C1. One file. Everything a caller learns from an `OpenedFile` and everything it reads from its file is of one and the same file: the one that the path named at the open. A caller that checks `mode()`, `owner()` or `size()` and then reads has checked the file that it reads, and not another. What the three values say about that file is of one moment (H4, H5): the size bounds no read, and the mode means something only together with the owner.
```

New:

```text
- C1. One file. Everything a caller learns from an `OpenedFile` and everything it reads from its file is of one and the same file: the one that the system opened for the path. A caller that checks `mode()`, `owner()` or `size()` and then reads has checked the file that it reads, and not another. What the three values say about that file is of one moment (H4, H5): the size bounds no read, and the mode means something only together with the owner. When nothing changes the path during the call, the file that the system opened is the one that the path names (K1); when a symbolic link on the path is replaced during the call, K5 and section 12 say what the system can open. (Text of 026: the words “the one that the system opened for the path”, which stand in the place of “the one that the path named at the open”, and the last sentence.)
```

### 8.2 `tasks/135-config-secrets-open/test-cases.md`

**(a) The pointer paragraph.** A new paragraph directly under the paragraph that begins `Design iteration 2. The statement numbers refer to` (line 3), with an empty line before and after it:

```text
Task 026-platform-open-swap-answer changed cases of this file after the first failure of the target `platform_open` on Linux: the sentence on the cases of kind A below, the short forms of T1 and of T4, the convention “The swap”, the paragraph under “A path that is given to another entry while it is opened”, the cases 24 and 25, a new case 44 of kind A, case 39, and the sections “What only one system can check”, “Coverage” and “Count”. The old and the new text of each stand in section 8 of `tasks/026-platform-open-swap-answer/spec.md`. This file holds the new text, and it holds from the merge of 026.
```

Iteration 3 added the paragraph of (e) to this list (finding 7 of design review 2).

**(b) The cases of kind A** (line 5). The third sentence of the paragraph. Old:

```text
Case 43 was added in iteration 2 and is of kind A, so the cases of kind A are 1 to 26 and 43.
```

New:

```text
Case 43 was added in iteration 2 and case 44 by 026, and both are of kind A, so the cases of kind A are 1 to 26, 43 and 44.
```

**(c) The short form of T4** (line 24). Old:

```text
- Both systems run every case; no case expects different things of them, and the acceptance crate has no `cfg(target_os)` and no `unsafe` (T4).
```

New:

```text
- Both systems run every case; no case expects different things of them, with the one exception of T4, which is of 026: the answer of Linux in the cases 24 and 25, and the number of rounds of a swap case. The acceptance crate has no `cfg(target_os)` and no `unsafe` (T4).
```

**(d) The convention “The swap”** (lines 44 to 52). The points that change, each old and new; the other points stay.

Line 44, old and new:

```text
- **The swap** of the cases 24, 25 and 43, between two entries `one` and `other` under the name `t/p`:
```

```text
- **The swap** of the cases 24, 25, 43 and 44, between two entries `one` and `other` under the name `t/p` (the text of 026 in this convention: case 44, how a round starts, the sentence on what the system opens through a link, and the point on the rounds):
```

Line 45, old and new:

```text
  - At the start `t/p` is a symbolic link to `other`.
```

```text
  - At the start `t/p` is `other`, brought under the name as the swapper brings it: by a symbolic link, and in case 44 by a hard link.
```

Line 46, old and new:

```text
  - The swapper is a thread that, until a flag tells it to stop, does these two steps in turn, first for `one` and then for `other`: it makes `t/next`, then `rename(t/next, t/p)`; after each rename it adds 1 to a counter, the moves. `t/next` is a new symbolic link to the entry, `symlink(entry, t/next)`. Only for `one` of case 43 it is a new hard link of the entry, `std::fs::hard_link(entry, t/next)`, so that the name is the file itself. So the name leads to `one` and to `other` in turn, and at every moment to one of the two: a rename puts the new entry in the place of the old one in one step. The name never goes from one hard link of a file to another hard link of the same file, which a rename leaves undone. When a step fails, the swapper ends and keeps the error.
```

```text
  - The swapper is a thread that, until a flag tells it to stop, does these two steps in turn, first for `one` and then for `other`: it makes `t/next`, then `rename(t/next, t/p)`; after each rename it adds 1 to a counter, the moves. `t/next` is a new symbolic link to the entry, `symlink(entry, t/next)`. For `one` of case 43 and for both entries of case 44 it is a new hard link of the entry, `std::fs::hard_link(entry, t/next)`, so that the name is the file itself. So the name is `one` and `other` in turn, and at every moment one of the two: a rename puts the new entry in the place of the old one in one step. What the system opens through a symbolic link in the instant in which it is replaced is another matter (specification, K5): that is why the cases 24 and 25 allow one answer more on Linux, and case 44 none. The name never goes from one hard link of a file to another hard link of the same file, which a rename leaves undone. When a step fails, the swapper ends and keeps the error.
```

Line 47, its first sentence, old and new:

```text
  - The reader is a thread that makes the call of the case again and again: `open(t/p, F)` in the cases 24 and 25, `open(t/p, R)` in case 43.
```

```text
  - The reader is a thread that makes the call of the case again and again: `open(t/p, F)` in the cases 24, 25 and 44, `open(t/p, R)` in case 43.
```

Line 48, its sentence on the floor, old and new:

```text
The floor is 3 000 moves in the cases 24 and 25, and 2 000 in case 43, where a hard link is slow to make.
```

```text
The floor is 3 000 moves in the cases 24 and 25, 2 000 in case 43, where a hard link is slow to make, and 1 000 in case 44, where every move needs one.
```

A new point directly after the point that begins “Whenever the case fails, its output names the numbers of the reader” (line 51):

```text
  - A case is `rounds_of_a_case()` rounds of this kind, one after the other: 20 on Linux and 2 on macOS, as `pero_platform::Platform::current()` says. Each round has a `t`, entries and a wait of its own, and the first round that fails fails the case. When the case ends, by passing or by a round that fails, and at least one round has passed, it writes one line directly to `std::io::stderr()`, with one write: `platform_open: case N: P of R rounds passed; the numbers of the reader: C calls returned, M moves, K times <answer>, …`, with the sums over the rounds that passed and one count for each allowed answer of the case. On Linux the first round of a run of the target writes one line more before it starts, `platform_open: the system: kernel …; processors …; the folder of a round …; its mount …`, from `/proc/sys/kernel/osrelease`, `std::thread::available_parallelism()` and `/proc/self/mountinfo`; what cannot be read is written as its error, and no verdict depends on the line.
```

**(e) The paragraph under “A path that is given to another entry while it is opened”** (line 104). Old:

```text
These three cases cannot fail for a correct function: the entries are never changed, only the name moves, and a rename is one step. What they catch is a matter of number (specification, section 7). Case 43 has its number because it was added in iteration 2.
```

New:

```text
These four cases cannot fail for a correct function, apart from the one answer of Linux that the cases 24 and 25 allow: the entries are never changed, only the name moves, and a rename is one step. What they catch is a matter of number (specification, section 7). Case 43 has its number because it was added in iteration 2, and case 44 because 026 added it.
```

**(f) Case 24** (line 108). Old:

```text
| 24 | `file(t/x, ten bytes x, 0o600)`; `file(t/y, twenty bytes y, 0o640)`; the swap between `one` = `t/y` and `other` = `t/x` | The reader of the swap, with `F` | Every answer is one of two: (a) `Ok(0o600, me, 10)` whose file gives ten bytes `x`, or (b) `Ok(0o640, me, 20)` whose file gives twenty bytes `y`. No error, and no `Ok` with the mode of one file and the size or the bytes of the other | V4, C1, O3 | A |
```

New:

```text
| 24 | `file(t/x, ten bytes x, 0o600)`; `file(t/y, twenty bytes y, 0o640)`; the swap between `one` = `t/y` and `other` = `t/x` | The reader of the swap, with `F` | Every answer is one of two: (a) `Ok(0o600, me, 10)` whose file gives ten bytes `x`, or (b) `Ok(0o640, me, 20)` whose file gives twenty bytes `y`. On Linux, and only there, a third answer is allowed and need not come: (c) `NotRegular(Folder)` with the path `t/p`, the answer of the system for a link that is replaced while it is followed (K5; text of 026). No other error, and no `Ok` with the mode of one file and the size or the bytes of the other | V4, C1, O3, K5 | A |
```

**(g) Case 25** (line 109). Old:

```text
| 25 | `file(t/x, ten bytes x, 0o600)`; `pipe(t/q)`; the swap between `one` = `t/q` and `other` = `t/x` | The reader of the swap, with `F` | Every answer is one of two: (a) `Ok(0o600, me, 10)` whose file gives ten bytes `x`, or (b) `NotRegular(NamedPipe)` with the path `t/p`. The reader ends: a call that waited in the open of the pipe would never return, and the watchdog ends the test | N1, O2, O3, O6, V4 | A |
```

New:

```text
| 25 | `file(t/x, ten bytes x, 0o600)`; `pipe(t/q)`; the swap between `one` = `t/q` and `other` = `t/x` | The reader of the swap, with `F` | Every answer is one of two: (a) `Ok(0o600, me, 10)` whose file gives ten bytes `x`, or (b) `NotRegular(NamedPipe)` with the path `t/p`. On Linux, and only there, a third answer is allowed and need not come: (c) `NotRegular(Folder)` with the path `t/p`, as in case 24 (K5; text of 026). The reader ends: a call that waited in the open of the pipe would never return, and the watchdog ends the test | N1, O2, O3, O6, V4, K5 | A |
```

**(h) Case 44.** A new row directly after the row of case 43 (line 110):

```text
| 44 | `file(t/x, ten bytes x, 0o600)`; `file(t/y, twenty bytes y, 0o640)`; the swap between `one` = `t/y` and `other` = `t/x`, each of which comes under the name as a hard link, so as the file itself | The reader of the swap, with `F` | Every answer is one of two, on both systems: (a) `Ok(0o600, me, 10)` whose file gives ten bytes `x`, or (b) `Ok(0o640, me, 20)` whose file gives twenty bytes `y`. No error, and no `Ok` with the mode of one file and the size or the bytes of the other. No symbolic link is followed, so the third answer of the cases 24 and 25 is not allowed (case of 026) | V4, C1, O3, K5 | A |
```

**(i) Case 39** (line 144). In its cell “Expected”, `A failure of case 24, 25 or 43 is reported` becomes `A failure of case 24, 25, 43 or 44 is reported`. The rest of the row stays.

**(j) “What only one system can check”** (line 156). Old:

```text
Nothing. Every case runs on both systems and expects the same of both (T4). What differs is who runs the tests: the cases 6, 11, 12 (b), 22 and 23 give their verdict for an ordinary user only, and say so when they are run as the user 0 (T5). Every run of this loop is a run of an ordinary user, on both systems.
```

New:

```text
One answer: (c) of the cases 24 and 25 is allowed on Linux only, so only a run on Linux can meet it, and it need not come (text of 026). Apart from it every case runs on both systems and expects the same of both (T4). What differs besides is the number of rounds of a swap case, 20 on Linux and 2 on macOS, the line of the system, which only Linux writes, and who runs the tests: the cases 6, 11, 12 (b), 22 and 23 give their verdict for an ordinary user only, and say so when they are run as the user 0 (T5). Every run of this loop is a run of an ordinary user, on both systems.
```

**(k) “Coverage”.** Four rows, each old and then new.

```text
| O3 | 24, 25 and 43 by number; 30 by reading |
```

```text
| O3 | 24, 25, 43 and 44 by number; 30 by reading |
```

```text
| K5 | 43 for the one instance that a test can meet; the rest is stated as a limit |
```

```text
| K5 | 43 for the instance with `Refuse`; 24 and 25 allow the answer of Linux for a link at the last part that is replaced, and 44 holds that a path without such a link gets no third answer (026); the third instance, a replaced link above the last part, was not seen and has no case; the rest is stated as a limit |
```

```text
| V4 | 6, 7, 24, 25, 27, 28, 30, 43 |
```

```text
| V4 | 6, 7, 24, 25, 27, 28, 30, 43, 44 |
```

```text
| C1, C2 | 7, 8, 24 |
```

```text
| C1, C2 | 7, 8, 24, 44 |
```

**(l) “Count”** (line 204). Old:

```text
43 cases: 27 of kind A (1 to 26 and 43), 3 of kind U (27 to 29), 7 of kind R (30 to 36), 5 of kind C (37 to 41), 1 of kind I (42).
```

New:

```text
44 cases: 28 of kind A (1 to 26, 43 and 44), 3 of kind U (27 to 29), 7 of kind R (30 to 36), 5 of kind C (37 to 41), 1 of kind I (42). Case 44 is of 026, whose own cases, from 45 on, are in `tasks/026-platform-open-swap-answer/test-cases.md`; two of those, 58 and 59, are tests of the target `platform_open` too, which so has 30 tests.
```

**(m) The short form of T1** (line 21). Old:

```text
- A test works in a new temporary folder. Outside it, it opens `/dev/null` and `/bin/sh` through the function under test and reads no byte of them (T1).
```

New:

```text
- A test works in a new temporary folder. Outside it, it opens `/dev/null` and `/bin/sh` through the function under test and reads no byte of them. On Linux the support of the swap cases reads two texts of the system about itself, once in a run, for one line of its output (T1; the last sentence is of 026).
```

## 9. How the fix is proven

### 9.1 On macOS, in this design

All on this Mac, in scratch workspaces under `target/design1-026/` (iteration 1) and `target/design2-026/` (iteration 2). Each builds the frozen target with the `frozen-change.diff` of its iteration applied, against a stand-in of `pero_platform` that calls the real `open_regular` or, on request, a wrong shape of it. The stand-in of iteration 2 can also be told to answer `Linux` or `Macos` to `Platform::current()`, so that the branch of the tests for Linux runs here. The numbers are in `notes.md`. What follows was run with the text of `frozen-change.diff` as it now stands, unless it says iteration 1.

- The changed target builds without a warning. It is clean under `cargo clippy --all-targets -- -D warnings` with the `clippy.toml` of the worktree, for this host and for `x86_64-unknown-linux-gnu`, and under `rustfmt --check`.
- With the real function and the real answer of `Platform`, the four swap cases and the cases 58 and 59 passed 20 of 20 runs side by side (160 rounds), in 3.0 to 3.7 s a run, and again in 3 of 3 runs of the whole target. Every run printed the four lines of the cases with `2 of 2 rounds passed`; the answer (c) was counted 0 times, as it must be on macOS, where it is not allowed; and no run printed a line of the system. In the scratch layout two other tests of the target cannot pass, for reasons of that layout alone: case 14, because the path of its socket under the scratch folder is longer than a socket path may be, and case 26, because it reads the source of the crate by a path from the real acceptance crate. Neither file is changed. The whole target in its place is case 52.
- **The branch for Linux, on this Mac.** With the stand-in answering `Linux`, the six tests passed 3 of 3 runs, in 32 to 36 s: every case printed `20 of 20 rounds passed`, case 58 took the branch that answers `Some(2)`, and each run printed exactly one line of the system. Neither text of `/proc` exists here, so that line shows what a failed read looks like and that nothing fails by it: `platform_open: the system: kernel not read: No such file or directory (os error 2); processors 12; the folder of a round <the scratch folder>/.tmpB6PkBO; its mount not read: No such file or directory (os error 2)`.
- **The two tests of the support fail a wrong support.** Six wrong forms were staged in the scratch copy, one at a time. A judge that allows the answer on macOS too fails case 58 on the branch for macOS. A judge that takes a folder above `t/p` for `t/p`, and one that takes any kind for `Folder`, fail it on the branch for Linux. A choice of the first of two mounts at one place, a comparison of the mount point by letters and not by parts, and a release that keeps its line feed fail case 59 on both branches.
- Wrong shapes of the function still fail, by an answer and in the first round. Iteration 1, ten runs each: a function that takes its values from a second look at the path, with or without a wait in the open, fails the cases 24 and 44; one that never asks the handle fails 24, 25 and 44; a shape that may wait in the open of a pipe fails case 25 by the watchdog; a shape that may wait but takes its values from the handle passes 24 and 44, as it must, since only case 25 can fail it. Iteration 2, three runs each with the text of the diff as it stands: the second look fails 24 at the calls 9 to 94 and 44 at the calls 1 to 501; the shape that never asks the handle fails 24, 25 and 44 at the calls 5 to 67; the shape whose values are of the handle passes 24 and 44.
- What macOS cannot show: the answer of Linux, its absence in case 44 there, and the two reads of `/proc` with what a real kernel puts into them. The branch of `folder_on_linux` for Linux is run here by case 58 through the stand-in, and on Linux by case 58 itself in every run. The text of the line of the system is held by case 59 on both systems; that the two paths, the flag and the one write are right is held by reading (case 60) and by the line in the log of the one Linux run (case 56).
- **Iteration 3** ran no test of the target again, because no line of `frozen-change.diff` changed: the file is the committed one, and `git apply --check` still passes against the tree. What it ran, in `target/design3-026/`, is for the two places of section 5 and for the texts of section 8. A script counted every old text of the sections 5 and 8 in its file at 18f3b9d: each stands exactly once. The two pairs of section 5 were applied to a copy of `open.rs`: 15 added and 3 removed lines, all of them lines of the comment, none longer than 94 characters. That copy, in a stand-in crate with the lints of the workspace and its `clippy.toml`, was clean under `cargo clippy --all-targets -- -D warnings` for this host and for `x86_64-unknown-linux-gnu`, under `rustfmt --check`, and under `cargo doc` with warnings as errors; its three unit tests passed, the double of place A among them (`notes.md`, “Design 3”).

### 9.2 In the one Linux run of the publish

- `platform_open` passes with 30 tests (P2).
- The four lines say `20 of 20 rounds passed` and how often (c) came in the cases 24 and 25. Case 44 has passed 20 strict rounds, and case 43 its 20.
- The line of the system names the kernel, the processors and the mount of the folder of a round, and so answers the first row of 3.6: on ext4 the mechanism of 3.4 can be the cause, on tmpfs it cannot.
- Case 58 has run the branch of the judge for Linux, whether or not the system gave the answer.

How a rare answer is made visible in one run, and what the number 20 is. It is a number of the budget and not of a chance: a round took about 0.1 s on these runners, so the four cases side by side grow to 2 to 4 s, in a job with a limit of 30 minutes, and each round keeps its own watchdog of 60 s. What it buys depends on something unknown (3.5). In the seven runs of that day the answer came in 2 of 14 rounds that follow a link, and both in one run, which speaks for a rate that depends on the host more than for an equal chance of every round. If the rate of the failing run holds, one answer in about 14 000 calls, the 40 rounds of the cases 24 and 25, which are at least 800 000 calls, meet (c) about 57 times. On a quiet host they may meet it never. So a run without (c) proves nothing, and a run with it proves that the answer recurs. For the same reason nothing is claimed about the chance with which the 20 strict rounds of case 44 would catch an answer that needs no link.

### 9.3 What follows from the next Linux run

This holds for the run of the publish and for every later check. By the standing rule, a failure that names an answer is never rerun to make it pass.

| The run shows | What it means | What follows |
| --- | --- | --- |
| 30 passed; (c) came in case 24 or 25; case 44 strict | The answer recurs and is not one fault of one host. Consistent with D1 | Merge. The five lines and the counts are in the report of the publishing session, and the main session records them on the board |
| 30 passed; (c) never came | Neither proof nor refutation (9.2) | Merge, with the five lines in the report and on the board in the same way. The lines of every later check are the watch |
| 30 passed; (c) came more often than once in a thousand calls of a case | More than ten times the rate of the failing run. The system on a busier host, or a function that answers `Folder` now and then for a followed link (P4) | Merge is not held by this alone. The count goes into the report as a finding, and the main session opens a task that reads it against the line of the system and against `open.rs` |
| The line of the system names, for the folder of a round, a file system of any type other than ext4, whether or not (c) came in that run | The failing run was on a runner of the same image, and the mechanism of 3.4 was read for ext4 alone. For tmpfs it cannot be the cause (3.4, point 6); for any other type nobody has read the sources. The elimination of 3.2 still stands, and so does the allowed answer, which was seen | Merge is not held by this. The main session opens a task that reads the sources of that file system, if it is not tmpfs, and then the texts of D10 again, because what they mark as read from the sources then has no ground for this runner |
| Case 44 fails with `Folder`, or with any third answer | The answer needs no symbolic link. The inference of 3.4 is refuted, `rename(2)` does not hold for a hard link either or the function is at fault, and D1 is open again. The state store and the log read, which replace regular files by a rename, are then exposed (section 10) | Not merged, not rerun. The task goes back to design with the output of the run as the finding; the notes of section 10 on merged code become findings of their own |
| Case 24 or 25 fails with an error other than (c), such as `Io` with `NotFound` or `NotRegular` with another kind | A second wrong answer of the system, or a fault of the function. Nothing here predicts it for the folder of a round | Not merged, not rerun. Back to design. The expectation is not widened again without a new verdict |
| A swap case fails with an `Ok` that is not (a) or (b): the mode of one file with the bytes of the other, or a file that is neither | V4 or C1 of 135 is broken. A P0 finding against the function until shown otherwise | Not merged, not rerun. Back to design and development |
| Case 43 fails with an answer that is none of its three | The inference that a link which is not followed is safe is refuted | As for case 44 |
| (c) on macOS, in a local run or in the nightly run | The answer is not allowed there: the case fails. Either the function, or a new behaviour of macOS | A finding; a top-priority fix task |
| A round fails in its own setup and names no answer: `the start of the round`, `the swapper ended with an error`, `the swapper ended before the reader`, a `mkfifo` that cannot be run, a link that cannot be made | The test support or the runner could not do what a round needs. The standing rule does not cover it, because no answer is named | Not rerun to make it pass. A finding against the test support, with the error text and the line of the system; back to design if the support is at fault |
| Case 58 or case 59 fails | The judge of the third answer, or the text of the line of the system, is not what section 6 says. Neither calls the function | A finding against the test support; back to the acceptance test author through design |
| A round ends by the watchdog and its output shows the calls stopped | A call was held: N1 of 135 is broken | A P0 finding against the function |
| A round ends by the watchdog and its output shows all numbers still rising | The machine was too slow for the floors; the one failure that 135 allows to be rerun | Rerun once, and recorded, as `CLAUDE.md` says of a flaky test |

### 9.4 Unproven after the merge, and who watches

- Unproven: the cause, which is read from sources and was not reproduced; that the answer needs a link that is followed (by inference, by the sources, and by 20 strict rounds a run); that `Folder` is the only wrong answer for a link at the last part; and everything that the sources say of a link above the last part (3.5), which no test of this task stages.
- The watch: every later run of the check prints the four lines of the cases and the line of the system. The developer session that publishes a task reads them when a check is red, and the main session records on the board the first run after the merge in which (c) is counted, because it settles the first row of 9.3. A failure that names an answer is a finding by the standing rule, with section 9.3 as the table of what it means.
- A bound for the answer that is allowed: (c) has no cap in a test (6.4). A count of more than one in a thousand calls of a case is a finding by P4, whoever reads the lines.

## 10. Notes for other tasks

Notes, not scope. Nothing here is built by this task. Every note keeps apart what was seen and what was read from the sources (D10).

- **The condition that follows for whoever runs a daemon.** No symbolic link on the path of a secrets file, of a source or of the data root is replaced or removed while the daemon runs; the file itself is replaced by a rename. Where that holds, nothing of K5’s second and third instance can come. It is a condition on the operator and not a promise of `open_regular`, which cannot check it. The usual layout that breaks it is a `current` link that a deploy moves from one release folder to the next, with the source or the secrets file below it. (Text of 136: the person decided on 2026-12-30 that this layout is supported for a secrets file and for a source. From the merge of 136 the condition is withdrawn for the read of a secrets file and for `WorkflowFile::read`, which read the links themselves (136, section 5). It stands for the data root, and for the scan of a space folder and the lookup of a working directory until the task that 136, section 12, splits off is merged.)
- **Merged code that reads a name which a rename replaces.** The state store and `write_atomic` replace regular files by a rename, and the log read of 112 reads a regular file that is appended to. No symbolic link is replaced, so what they rest on is the promise of `rename(2)` for the file itself, which case 44 now runs on Linux in every check. If case 44 ever gets a third answer, these are exposed (9.3). Design review 1 found no merged product code that replaces a symbolic link itself.
- **`pero-config` as merged: the secrets read of 132 and `WorkflowFile::read` of 134.** Both look at the path with links followed and then open it. What was seen for an open holds by the same sources for a look: when the last part of the path is a link that is replaced in that instant, either can meet a folder on Linux, which is a refusal of that one read. Not seen, by the sources: for a link above the last part, the look and the open can each miss the file or meet the file of the same name under the folder that holds the link or under `/`. A clone that a `git checkout` rewrites is not read atomically in any case, and the reload keeps the last valid version; a `NotFound` that one reload gets for a workflow that is there is what 136 has to look at. (Text of 136: both reads were changed by 136. What this note gives as “Not seen, by the sources” was seen in the probe of its design: on ext4 an open with links followed missed the file 75 times in 8 million calls and opened the file of the same name in the folder of the link 61 times in 8 million, and `std::fs::metadata` and `std::fs::read_dir` went astray in the same way; 136, section 2.)
- **136-config-open.** The interface of `open_regular` does not change, so the design of 136 may start before 026 is merged. Its acceptance tests (step 2a) are written only after the merge, because the texts of 135 they are written against change with it. Until the merge those texts, and these notes, are on no branch but this one: the main session gives this specification to a designer of 136 who starts earlier (finding 12 of design review 1; it is on the board). What its design must take in:
  - Seen: `NotRegular` with `Folder` for a secrets file or a workflow file that is itself a symbolic link can be the answer of Linux while that link is replaced. It is a refusal, nothing of it is kept, and whether the caller calls once more after it is its decision; the function does not (D2).
  - Not seen, by the sources: when a link that stands for a folder above the file is replaced, one read can be `Io` with `NotFound`, another refusal, or an `Ok` of the file of the same name under the folder that holds the link or under `/`. `open_regular` cannot tell. The owner check and the mode check of 136 are made on the handle, so they hold for whatever file the system opened; they do not say that it is the file that was meant. (Text of 136: seen since, on ext4, in the probe of the design of 136; its section 2, M5 to M7.)
  - So 136 decides two things, with the person where it wants to: what its callers do with a `NotFound` or a refusal that one reload gets for a file that is there (keeping the last valid version is what the concept says of a workflow; for a secrets file 136 has to say it), and whether a secrets file or a source may lie behind a link that is replaced or removed while the daemon runs, or whether the condition above is stated as a requirement. (Text of 136: decided. Such a link is supported, by the decision of the person. A read gives the file of the old target or of the new one, and a `NotFound` that comes from a target which was removed after the link was moved is looked at a second time inside the read; 136, D1, D5 and G1 to G6.)
  - Its draft swap cases 105 to 107 (`tasks/135-config-secrets-open/draft-136.md`) move a link at the last part of the path, `EF(prod)` or `pero/a.yaml`, under a reader and allow two answers. On Linux they can meet the answer that was seen. They allow it there, as the cases 24 and 25 do, or they move the files themselves by hard links, as case 44 does; a wrong shape is caught faster with links (6.4). A case that moves a link above the last part would stage the third instance of K5 and could not be strict on Linux. (Text of 136: that holds for a case against `open_regular` with `Follow`. The cases of 136 move such a link under the two reads of `pero-config`, which follow no link through the system, and are strict on both systems.)
  - One sentence of the draft makes the claim that D10 withdraws, in other words (iteration 3): CS2, line 75 of `draft-136.md`, ends “Which file that is, when the path is changed during the call, is not fixed: the one before or the one after.” By the third instance of K5 that need not hold through a link that is replaced. The draft is not amended: by its own header it is no specification, binds nobody and is not kept up to date, and where it and the specification of 135 disagree, the specification is right. The note for 136 in that specification names the sentence from the merge of 026 on (8.1 (g)), and 136 does not take it over as it stands. The rest of CS2 holds, and so do the three points of 10.8 of the draft on what a user who may write the folder cannot do: they rest on the open that does not wait and on the one handle, on which the checks of 136 are made.
- **232-ops-install and 302-readme.** What they write for the operator is the condition above, as a condition and not as advice: no symbolic link on the path of a secrets file, of a source or of the data root is replaced or removed while the daemon runs; a secrets file is replaced by a rename of the file itself. If the person decides that a `current` link must be supported (section 13), that is a new task for 136 or after it, not a sentence in a readme. (Text of 136: the person decided so, and 136 is that task for the two reads. What 232 and 302 write is in 136, section 13, and no longer the condition as this note has it.)
- **115-state-log-open.** With `Refuse` the link at the last part is never followed, so the answer that was seen cannot come from the place of the log. Links in the folders above are followed, and for those the third instance of K5 holds: 115 rests on the condition above for the path of the data root. The new sentences of 8.1 (h) say so, as a condition.
- **018-platform-mode-nofollow.** It opens nothing and follows no link at the last part. If it writes a test that replaces an entry under a call, it replaces the entry itself, by a hard link or a regular file, and not a link that is followed.
- **Every later task that tests a swap.** A name that is a followed symbolic link and is replaced by a rename can be answered as a folder on Linux. A strict test moves the entries themselves.
- **The main session.** The three files of section 6 are frozen files of 135; after step 2a of this task their recorded commit is that of 026. The five lines of the Linux run go on the board from the report of the publishing session (P2).

## 11. Files

| Who | Files |
| --- | --- |
| The acceptance test author, step 2a | `tests/acceptance/tests/platform_open/main.rs`, `support/swap.rs`, `swapped.rs`, with the changes of section 6; the list of the tests in `notes.md` |
| The developer, step 3 | `crates/pero-platform/src/open.rs`, the comment of section 5; `tasks/135-config-secrets-open/spec.md` and `test-cases.md`, the texts of section 8; `notes.md` |
| The developer session that publishes | No file. Its report holds the five lines of the Linux run (P2) |
| The design | `spec.md`, `test-cases.md`, `frozen-change.diff`, `notes.md` in this folder; the section `## 026-platform-open-swap-answer` of `docs/open-questions.md` |

The crate that the task owns is `pero-platform`. The acceptance target `platform_open` is the target of that crate’s open.

## 12. Dependencies and split

No new dependency: the acceptance crate already depends on `pero-platform` and on `tempfile`, and the line of the system uses `std` alone. No split: 440 added and 38 removed lines of test code (`main.rs` 15 and 7, `support/swap.rs` 205 and 20, `swapped.rs` 220 and 11), 15 added and 3 removed lines of a comment in the crate (4 and 2 in the sentence of the first place of section 5, 11 and 1 in the list of limits), and the texts of 135, in one pull request. Iteration 2 added 215 of the lines of test code: the line of the system with its test, and the test of the judge. Iteration 3 added no line of test code; it added the first place of section 5 and the amendments 8.1 (m) and (n).

## 13. Assumptions, and what is for the person

Each is also in `docs/open-questions.md`, under `## 026-platform-open-swap-answer`.

- A1. The answer `Folder` is an answer of Linux for a symbolic link at the last part of the path that is replaced while it is followed, and not a fault of the function (D1). By reading and elimination, and supported by the sources of Linux; not reproduced.
- A2. The function does not change; in particular it does not open a second time (D2).
- A3. The cases 24 and 25 allow the third answer on Linux only, and exactly that answer (D3).
- A4. A new strict case 44 moves two files by hard links (D4).
- A5. A swap case is 20 rounds on Linux and 2 on macOS, and prints its numbers in every run (D5, D6).
- A6. No new unit test: the unit test of case 28 of 135 is the double for a folder handle (D9).
- A7. The amendments of 135 hold from the merge of 026 (D8).
- A8. The design of 136 may start before the merge of 026; its acceptance tests may not (section 10).
- A9. What the sources of Linux say of a replaced link above the last part of the path is written into the texts as read and not seen, and no test stages it (D10). (Text of 136: seen since, on ext4, in the probe of the design of 136; its section 2, M5 to M7. The texts that said “not seen” carry a marked sentence each, and the condition on the operator is withdrawn for the two reads of `pero-config`; 136, section 8.) The condition on the operator follows from it and from A1. Since iteration 3 the condition names a link that is removed as well as one that is replaced, also as read and not seen; and the comment of `open_regular`, C1 of 135 and the point of section 12 of 135 on the kind in an error say of an `Ok` what K5 says: it is always the file that the system opened.
- A10. On Linux the swap support reads two texts of the system about itself and writes one line with the kernel, the processors and the mount of a folder of a round; T1 of 135 is amended by one sentence for it (D11).
- A11. Two tests of the test support, the cases 58 and 59, are cases of this task in the target of 135 (D12).

For the person:

1. **This looks like a defect of the kernel, worth a report upstream.** By the sources at v7.0 and at the master of the day of the review, ext4 erases the text of a short symbolic link when its inode is given up, while a lockless path walk may still read it. Nobody here looked whether it is known, and nobody reproduced it. A report needs a reproduction on a Linux host first (point 3). (Text of 136: reproduced by the probe of the design of 136, on the kernel 7.0.12 and ext4; its section 2 has the numbers and `notes.md` of 136 the program. Whether it is known upstream is still not looked up.)
2. **May a secrets file or a source lie behind a symbolic link that is replaced or removed while the daemon runs**, such as the `current` link of a deploy? By the sources, on Linux one read can then miss the file or meet another file of the same name, and `open_regular` cannot guard against it. This design answers with a condition on the operator (section 10). The other answer, to support such a layout, is a decision for 136, 232 and 302 and needs a design of its own. (Text of 136: answered by the person on 2026-12-30: such a layout is supported. The design is that of 136.)
3. **A Linux host still settles the cause in minutes**, and the prediction is now sharp: on ext4 the folder that is opened is `t` or `/`; on tmpfs, or with link targets of 60 bytes and more, the answer never comes; and the layout of 3.6 with a link above the last part shows whether the third instance of K5 is real. A Linux machine, a virtual machine or a running container tool would do. (Text of 136: run, in a container. On ext4 the folder that is opened is the folder of the link or `/`, as predicted, and on tmpfs and overlayfs the answer never came. With a link text of 91 bytes it came all the same, 5 times in 4 million calls, against the prediction. The third instance of K5 is real. 136, section 2.)
4. **No step in CI is needed any more.** The test prints the kernel, the processors and the mount itself (D11). Point 2 of iteration 1 is withdrawn.
5. **Whether the function should open again after a `Folder` answer through a link.** Rejected here (D2), and design review 1 agreed. It would make the refusal rarer, would not remove it, and does nothing for a link above the last part.

## 14. Backlog from design review 2

Design review 2 has seven minor findings, 2 to 8. Iteration 3 closed four of them, all in words of this specification and of the amendments of 135: finding 2 (C1 of 135; 8.1 (n)), finding 4 (the row of 9.3 for a file system other than ext4), finding 5 (“replaced or removed” in the condition on the operator; D10) and finding 7 (the pointer paragraph of 8.2 (a)). Three are left for the backlog, because closing each would change lines of code or of comments in `frozen-change.diff`, and with them the runs of section 9, in the last iteration that the design has. The review staged the wrong forms of the findings 3 and 6 and the first two layouts of finding 8, and found the text of the diff right as it stands.

- **Finding 3.** Case 59 does not hold “the longest mount point” against “the last line that holds the folder”, and not the split of a line at single spaces against a split at any white space: in its built text every longer mount point stands after the shorter one. One line of the built text before a shorter mount point that holds the same folder would hold the first.
- **Finding 6.** How the judges of the cases 24 and 25 call `folder_on_linux`, with the index 2, which is the place of the third text in their answers, is held by the reading of case 49 alone. A wrong index shows only when the rare answer comes. A test would need a seam in the judges. The words of case 49 name both checks since iteration 3.
- **Finding 8.** Three layouts in which the line of the system says something else than it seems to, without saying so: a mount point that holds the folder and has a space, a tab, a line feed or a backslash in its name is not matched (6.2, “The line of the system”, point 4), so the mount above it is named; a mount that a later mount on a folder above it hides is still the longest and is named; and `std::thread::available_parallelism()` reads what `std` reads for it, which S12, T1 of 135 and the header of `main.rs` do not count among the texts that are read. None applies to `/tmp` on the runner, the test runner itself calls the same function of `std` in every target, and no verdict depends on the line.
