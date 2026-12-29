# 017-platform-group-members: notes

## Design, iteration 1 (2026-12-29)

Written: `spec.md`, `test-cases.md`, this file, and the section `## 017-platform-group-members` of `docs/open-questions.md`. No code of the task and no test was written into the tree.

Read: `tasks/120-wrapper-run/spec.md` (whole; sections 6, 9, 10.2, 11 and 13 with most care), its `design-review-1.md` (F1) and `design-review-2.md` (F18); `tasks/014-platform/spec.md` and `test-cases.md`; the code of `crates/pero-platform`; the acceptance harness (`tests/acceptance/src/wait.rs`, `tests/platform/support.rs`); the concept (“Goal”, “Steps”, “Reliability”, “Process tracking”, “Resources and concurrency”, “Platforms”); `docs/later.md` for containers; the `libc` crate 0.2.192 and the header `libproc.h` of the SDK for the declarations; the source of the library function `proc_listpgrppids` (`libsyscall/wrappers/libproc/libproc.c` of the published XNU source).

### The decisions in short

- One function, `process_group_has_members(group: Pid) -> Result<bool, ProcessGroupError>`. It only reads; no signal, signal 0 included.
- A look is “list, examine what is new, list again while an examined process turns out to be gone”, at most 16 lists, written once for both systems.
- macOS: `proc_listpgrppids`, then `proc_pidinfo` with `PROC_PIDT_SHORTBSDINFO` for each id; `errno` is cleared before the list call, through `__error`.
- Linux: `/proc/self` once, then the folder `/proc` and `/proc/<id>/stat` (state, process group, number of threads).
- No new dependency; two new foreign functions, both on macOS.
- The tests send no signal at all; children end when a pipe ends.
- No split.

### The prototype

A scratch crate, not a workspace member, under `target/design-017/proto/` with its own target folder `target/design-017/target/`. It kept the safety rules of the task: it looked only at groups it had started and at its own group; the only signals were one stop signal for a child it held, after the system had confirmed that the id was its child, and `Child::kill` of `std` for children it held; every child ended by itself within seconds. The cases of `test-cases.md` were then run without any signal.

Machine: macOS 27.3.1, arm64, Rust 1.101.0, release build for the measurements, about 690 to 740 processes, under load from other sessions.

Commands, from the worktree:

```
(cd target/design-017/proto && CARGO_TARGET_DIR=../target perl -e 'alarm shift; exec @ARGV' 540 cargo build --offline --release > ../out/build.txt 2>&1)
perl -e 'alarm shift; exec @ARGV' <seconds> target/design-017/target/release/design017 <mode> > target/design-017/out/<file>.txt 2>&1
(cd target/design-017/proto && CARGO_TARGET_DIR=../target perl -e 'alarm shift; exec @ARGV' 540 cargo test --offline --test cases --no-run > ../out/cases-build.txt 2>&1)
perl -e 'alarm shift; exec @ARGV' 150 target/design-017/target/debug/build/design017/<hash>/out/cases-<hash> > target/design-017/out/cases-<n>.txt 2>&1
```

The modes: `measure`, `timing`, `chain`, `execloop`, `spawnchain`, `shchain`, `paused`, `probe`, `join`, `fake <folder>`. The outputs are the files of `target/design-017/out/`.

### Measured on macOS

`measure` (three runs, `measure-1.txt` to `measure-3.txt`):

| Question | Result |
| --- | --- |
| What does `proc_listpgrppids` return | The number of ids: 1 for one process, 5 for five. `proc_listpids` with `PROC_PGRP_ONLY` returns bytes (4 for one) |
| The sizes | `proc_bsdshortinfo` 64 bytes, `proc_bsdinfo` 136 |
| A buffer that is too small | Five processes: 1 entry gives 1, 2 gives 2, 4 gives 4, 5 gives 5, 6 gives 5, 16 gives 5. A full buffer cannot be told from a cut list. Entries that are not written stay 0 |
| No buffer at all (a null pointer) | 702 to 710 with about 690 processes: a bound for all processes, not the size of the group |
| The order of the list | Newest first and the leader last for five running processes; the running leader first with 69 ended members. No order to rely on |
| An ended leader that is not collected | Listed. `proc_pidinfo` answers `ESRCH`, for the short and for the long flavor. The status `SZOMB` was never seen. After `wait`: the list returns 0 with `errno` 0 |
| The ended, held leader and a member that runs (`sh -c 'sleep 6 & echo $!'`) | The list is `[member, leader]`; the member has the parent 1, the group of the leader and the status 2. The look answers yes. After the member ended: `[leader]`, no after two lists |
| The id 2147483647 | The list returns 0, `errno` 0; no after one list |
| The own group | Listed, holds the prototype; yes |
| A stopped child | Status 4 (`SSTOP`), listed; yes |
| A program whose first thread has ended (`pthread_exit` in the first thread, another thread runs) | One thread left, status 2, listed; yes. `ps -M` shows one line |
| A process that left the group (started by the leader into a group of its own) | The old group lists only the ended leader: no. The one that left has the parent 1 and leads its own group: yes |
| A process of another user | The short flavor is given for process 1 (uid 0) and for 260 processes of other users, none refused; the long flavor is refused for process 1 (`EPERM`). A foreign process inside a group of the prototype could not be made: that needs a second user |

`errno-1.txt` (`cargo test --offline --test errno`): a list call with a buffer of no bytes returns 0 with `errno` 12; for an id that nobody has it returns 0 with `errno` 0; for the own group 4 with `errno` 0. With the source of the library this is the reason for MA1: a failure and an empty group both return 0.

`cases-5.txt`: for the id of a running process that leads no group the list returns 0 with `errno` 0.

`join-1.txt`: a process started with `process_group(G)` into the group of an ended, held leader was accepted (its group is G), and the look turned from no to yes. A group of 70: 64 entries give 64, 128 give 70.

`timing-2.txt` (`timing-1.txt` agrees within 10 percent):

| Look | Time |
| --- | --- |
| A group with one running member | 22.3 microseconds |
| The ended, held leader alone (two lists) | 42.2 |
| The ended leader and 40 members | 23.6 |
| One list of every process of the machine | 22.5 |
| The Linux shape on macOS: every process listed and each examined, about 730 | 1.24 milliseconds; of 2000 looks 1992 took two lists, 8 took three, none was unsettled |

The stress runs. A look is counted as a miss when it answers “no” and a later look answers “yes”. “One list” is a look that lists once and examines; “second list” is a look that lists again after a process that was gone.

| Run | File | One list | Second list |
| --- | --- | --- | --- |
| A chain of 5000 processes, each starts the next and ends | `chain-1.txt` | 0 misses of 54 690 and of 50 466 looks | 0 of 52 423 and of 50 327 |
| The same with 10 000 | `chain-2.txt` | 0 of 109 960 and of 105 603 | 0 of 112 423 and of 119 062 |
| A program that replaces itself 1500 times | `execloop-1.txt` | 0 of 330 456 and of 310 986 | 0 of 329 870 and of 315 213 |
| A chain of 1500 started programs | `spawnchain-1.txt` | 0 of 281 650 and of 284 704 | 0 of 300 578 and of 286 134 |
| A shell chain of 300, the one of case 10, 1.2 seconds | `shchain-1.txt` | 0 of 50 438 and of 51 643 | 0 of 50 097 and of 48 872 |
| The chain of 5000 with a pause of 300 microseconds after every list | `paused-1.txt`, `paused-3.txt` | **19 of 38, 18 of 42, 23 of 38, 20 of 44** | 0 of 119, 112, 158, 159; 26 to 68 of these were unsettled |
| The same with a pause of 100 microseconds | `paused-2.txt`, `paused-4.txt` | **19 of 307, 18 of 180, 22 of 504, 21 of 203** | 0 of 6058, 2798, 7773, 3555; none unsettled |
| A chain of 1000 started programs with a pause of 2 milliseconds | `paused-5.txt` | **89 of 163, 92 of 234** | 0 of 970 and of 792; none unsettled |

In every row the first number is for the list of the group and the second for the list of every process, which is the shape of the Linux pass. So without a pause one list never missed on this machine; with a pause, which stands for a look that is interrupted and for a pass that takes milliseconds, it missed about half the time, and a second list closed that. The rule changed once between the runs: up to `paused-2.txt` a look listed again whenever a list brought an id that it had not examined; from `measure-3.txt` on it is the rule of B4. For the list of a group the two are the same. The runs of the final rule are `chain-2.txt`, `shchain-1.txt` and `paused-3.txt` to `paused-5.txt`: 330 454 looks without a pause and 13 407 with one, no miss.

`probe-2.txt`: does the group list ever hold an id that cannot be described yet and is described as running later, a process in the making? Chain of 10 000: 101 230 lists, 10 001 ids that were not described at some look, 0 of them described later. Chain of 2000 started programs: 409 429 lists, 0. A program that replaces itself 1500 times: 324 140 lists, 0. Every described process had the status 2. So `ESRCH` for a listed id never meant “not yet”.

`py-1.txt`: `python3 -c` (3.12.9) with a thread and `ctypes.CDLL(None).pthread_exit(None)` in the first thread keeps running with one thread and ends when that thread ends. This is the helper of case 11.

`report-test.txt`: a line written with `eprintln!` in a passing test is not shown; a line written with `write_all` on `std::io::stderr().lock()` is. This is the reason for `report` in the test cases.

`helper-1.txt`: a helper test started with `--exact <name> --nocapture --test-threads=1` prints its line after the text of the test harness on the same line (`test <name> ... leaver=97559`). Case 7 reads it accordingly; the first run of the cases failed on exactly this, a fault of the test code.

### The test cases, tried

`target/design-017/proto/tests/cases.rs` holds cases 3 to 13 of `test-cases.md` as tests against the prototype, with no signal of any kind. Results: `cases-2.txt` to `cases-8.txt` with `sh`, `cases-dash-1.txt` to `cases-dash-5.txt` with `PROTO_SH=/bin/dash`. Every run after the fix above passed: 1.4 to 1.5 seconds with `sh`, 0.7 to 0.8 with `dash`. Case 10 gave 22 800 to 24 200 times yes, never unsettled, then only no. After every run `pgrep -fl pero-017` found nothing.

Not as in the test cases: the prototype waits for the end of a process with its own call of `proc_pidinfo`, where the acceptance tests use `process_start`; it has no lock around the start of a process (Y5), and none of 13 runs with parallel tests needed one; case 9 in its final form and case 13 ran only in the last three runs with `sh` and the last two with `dash`.

### The Linux reading, on macOS

`fake-1.txt`: the reading of the prototype over a folder of 2000 fake process folders, on macOS. Twelve stat lines were classified as expected; nobody in the group gave no after one list; an ended one in the group gave no after two; `Z` with two threads gave yes. One look over the 2000 folders took 36 milliseconds on APFS, which says nothing about `/proc`.

`clippy-linux.txt`: `cargo clippy --offline --target x86_64-unknown-linux-gnu` on the prototype exits with 0, so the Linux branch type-checks and lints on the Mac.

Decided after the prototype and not tried in it: the check of `/proc/self` (LX1; the prototype asked that the own id is listed, which a foreign `/proc` can satisfy by chance); a negative group as gone (LX5, rule 1; the prototype has it as outside); the three fields parsed for every line (LX4; the prototype reads the number of threads only for `Z`).

### Not measured

Linux: nothing ran. Docker is off on this machine and no session runs on Linux. Every statement of the specification about Linux comes from `proc(5)` and from reading the source of the kernel; section 13 of the specification lists each with the case that checks it first on the pull request check. In short: the fields and the states; `Z` with one thread for an ended process and with two or more for an ended first thread; the group -1 for a process that is being removed; the ascending order of the folder read; `hidepid`; that a process may join the group of an ended, held leader; the cost; `python3` with `pthread_exit`.

macOS: a process of another user inside a group of the caller; a sandbox that forbids listing. Both are from reading.

### Findings on other tasks

- 014, section 9, “Notes for the developer”: “A process that has ended and is not collected is reported with `pbi_status == SZOMB`.” Corrected in iteration 2, after finding F3 of design review 1: the answer depends on the argument `arg` of `proc_pidinfo`. With `arg` 0, which is what this prototype passed and what `process_start` of 014 passes, the answer is `ESRCH`, for both flavors; that is what was measured here. With an `arg` that is not 0 the system describes the process with the status `SZOMB`; the design reviewer measured that with `arg` 1. So the note of 014 is true for a call with an `arg` other than 0, and it does not describe the call that 014 makes. No merged code is wrong: `sys/macos.rs` of 014 passes 0, answers `Ok(None)` for `ESRCH` and keeps the branch for `SZOMB`. It is a remark on a note, P3, and needs no task.

### Processes

At the end of the session, each of these printed nothing and exited with 1: `pgrep -fl design017`, `pgrep -fl pero-017`, `pgrep -fl "cases-"`, `pgrep -fl "chain.sh"`, `pgrep -fl "errno-"`, `pgrep -fl "report-"`, `pgrep -fl "python3 -c import ctypes"`. No process of the prototype is left. Nothing was signalled from the shell at any time.

### Left behind

Nothing in the source tree. Under the worktree, ignored by git, removable only with `cargo clean` in the worktree or by hand:

- `target/design-017/`, 68 MB: `proto/` (the prototype and `tests/`), `target/` (its build output), `out/` (the outputs named above), `chain.sh`, and `fake/` with 2000 small folders.

In the system temp directory, 13 folders with one small file each, written by case 10 of the prototype tests, which does not remove them:

- `/var/folders/mz/nygtq4y91z9c06h2r53k5rkr0000gp/T/proto-017-chain-<process id>/chain.sh`

Neither can be removed with a command this session may run.

## Design, iteration 2 (2026-12-29)

Read first: `design-review-1.md`, whole. Changed: `spec.md`, `test-cases.md`, this file and the section `## 017-platform-group-members` of `docs/open-questions.md`. The review was not edited. No code of the task and no test was written into the tree.

### No signal in this iteration

Nothing that this iteration ran sent a signal, by any call: no `send_signal`, no `libc::kill`, no `Child::kill`, no command. The modes `measure`, `timing` and `join` of the prototype were not run. From the shell nothing was signalled either; `kill`, `pkill` and `killall` were not used, not with signal 0.

### How the measurements of iteration 1 that used a signal were made

Three modes of the prototype signalled children of their own in iteration 1. The code is still in the scratch crate and is not run again (Y9 of the specification names the modes).

| Mode | The signal | What it was for |
| --- | --- | --- |
| `measure` | One stop signal, a raw `libc::kill(pid, SIGSTOP)` in `proto/src/mac.rs` (`stop_my_child`, line 240), for a `sleep 8` that the prototype had started in its own group and held, sent by the positive id of that child after `proc_pidinfo` had answered that the parent of the id was the prototype. Then `Child::kill` of `std` for the same child (`src/main.rs`, line 231), and `wait` | The row “Stopped by a stop signal” of the macOS table: listed, status 4 (`SSTOP`), the look answers yes |
| `timing` | `Child::kill` for a `sleep 10` that the prototype held (`src/main.rs`, line 392), after the measurement, to end it early | Nothing of the measurement: the times of C1 were taken before it, on children that ran |
| `join` | `Child::kill` for a `sleep 4` that the prototype had started into the group of its own ended, held leader (`src/main.rs`, line 572), to end it early | Nothing of the measurement: that the join is accepted was seen before it |

These calls went beyond rule X8 of 120, which the specification keeps and which lets an experiment signal its own child only through `pero_platform::send_signal`: a raw `kill` has none of the refusals of `send_signal`. Each id came from `Child::id` of a child the prototype held, none was computed, and nothing else was reached. It was still the wrong means, and Y9 now forbids every signal in every session of this task.

What rests on these measurements, and how it stands now:

- **The stopped member on macOS** rests on the one stop signal of `measure` and on nothing else. It stands as recorded (`measure-1.txt` to `measure-3.txt`) and is not measured again. The design does not depend on its exact form: MA3 takes every status but `SZOMB` for a member, so a stopped process has no branch of its own.
- **The times of C1** were taken by `timing` without a signal; the signal only shortened the run. They stand as recorded and were not taken again.
- **The join into the group of an ended, held leader** and **the list buffer that grows from 64 to 128 entries** were seen again in this iteration without any signal, by cases 12 and 9 in all five runs of the test target `cases`.

### What was run in iteration 2

Only the two test targets of the prototype that name no signal (`grep -c "kill\|SIGSTOP\|signal(" proto/tests/cases.rs proto/tests/rule.rs` gives 0 for both), and the lint of one scratch crate. From the worktree:

```
(cd target/design-017/proto && CARGO_TARGET_DIR=../target perl -e 'alarm shift; exec @ARGV' 540 cargo test --offline --test cases --test rule --no-run > ../out/it2-build.txt 2>&1)
perl -e 'alarm shift; exec @ARGV' 120 target/design-017/target/debug/build/design017/003b66d86689e9be/out/rule-003b66d86689e9be > target/design-017/out/it2-rule-<n>.txt 2>&1
perl -e 'alarm shift; exec @ARGV' 150 target/design-017/target/debug/build/design017/6c661b1c149d65b0/out/cases-6c661b1c149d65b0 > target/design-017/out/it2-cases-<n>.txt 2>&1
PROTO_SH=/bin/dash perl -e 'alarm shift; exec @ARGV' 150 <the same binary> > target/design-017/out/it2-cases-dash-<n>.txt 2>&1
(cd target/design-017/constassert && CARGO_TARGET_DIR=../target perl -e 'alarm shift; exec @ARGV' 540 cargo clippy --offline --all-targets -- -D warnings > ../out/it2-constassert.txt 2>&1)
```

The prototype was changed first, in three places, all under `target/design-017/proto/`:

- `src/settle.rs`: the rule of B1 to B5 as the specification has it now. An id that was found gone is examined again in every later round whose list still holds it, only an id that is gone at its first examination asks for another round, and an id that was found outside is skipped from then on (finding F14).
- `tests/rule.rs`, new: the unit cases 15 to 22 and 48 to 50 as scripted lists and examinations.
- `tests/cases.rs`: cases 3 to 13 in the form `test-cases.md` now gives them: one lock around every start (Y5), a thread that reads the lines of a child and a wait for a line through the watchdog (F9), `ended` before every `wait` (F9), case 8 fails without `ps`, case 11 asserts its witness and `try_wait` (F2, the macOS half). One test that is no case was added: the chain of case 10 under a look that pauses for 2 milliseconds after every list, once with one list and once with the rule.

Results:

| Run | File | Result |
| --- | --- | --- |
| `rule` | `it2-rule-1.txt`, `it2-rule-2.txt` | 11 passed, then 12 passed with the second half of case 49. The counts of lists and the order of the examinations are those of `test-cases.md` |
| `cases` with `sh`, three runs | `it2-cases-1.txt` to `it2-cases-3.txt` | 13 passed each (11 cases, the helper of case 7 and the paused measurement), in 2.75, 2.90 and 3.26 seconds. Case 10: 26 418, 27 000 and 30 729 times yes, never unsettled, then only no |
| `cases` with `/bin/dash`, two runs | `it2-cases-dash-1.txt`, `it2-cases-dash-2.txt` | 13 passed each, in 1.76 and 2.10 seconds. Case 10: 16 554 and 17 557 times yes, never unsettled, then only no |
| The paused look, in the same five runs | The same files | One list: 204 of 556, 212 of 565, 207 of 627, 205 of 340 and 205 of 412 looks missed a member. The rule: 0 of 201, 259, 319, 77 and 118, with 0, 0, 0, 1 and 4 unsettled |
| The lint of a compile-time assertion | `it2-constassert.txt` | `const _: () = assert!(STATUS_ENDED == libc::SZOMB);` passes `cargo clippy -- -D warnings` on the pinned toolchain with the lints `panic`, `unwrap_used` and `expect_used` denied, exit 0. This is the assertion of R3 |

No run printed a line “did not run”: the machine has `python3`, and the join of case 12 was accepted. After each run `pgrep -fl pero-017` printed nothing.

The rule had three forms during the design, and the numbers of D5 add them up:

| Form | Runs | Looks without a pause | Looks with a pause | Misses |
| --- | --- | --- | --- | --- |
| 1. Another list whenever a list brought an id that was not examined yet | Iteration 1, up to `paused-2.txt` | 1 334 545 | 9 087 | 0 |
| 2. Another list when an examined id was gone; every id examined once | Iteration 1, from `measure-3.txt`: `chain-2.txt`, `shchain-1.txt`, `paused-3.txt` to `paused-5.txt` | 330 454 | 13 407 | 0 |
| 3. As 2, and an id that was gone is examined again; only the first time asks for another list (B1 to B5 as they stand) | Iteration 2: case 10 and the paused look of the five runs above | 118 258 | 974 | 0 |

Together 1 783 257 looks without a pause and 23 468 with one. The one-list look, for comparison, missed in about half of its paused looks in every run.

### Design review 1, finding by finding

- **F1 (P2), resolved.** Y9 now says that code run while working on this task, in any session and for any purpose, sends no signal by any means, and names `send_signal`, `libc::kill`, `killpg`, `raise`, `Child::kill` and commands; its children end on a pipe or by themselves within a bound of at most 30 seconds; the stopped state stands as measured and is not measured again; the three modes of the prototype that signal are named so that nobody runs them. No door stays open: a session that believes it needs a signal stops and writes the reason down. Brought in line with it: the opening of section 6, which now says that this task is stricter than X8 of 120 and that the stricter rule holds; Y1 (it names `libc::kill` and `Child::start_kill` too); D13; A7; the sentence under the macOS table; “No real-process test for a stopped member” in section 7; the safety summary of `test-cases.md`; A6 and A7 in `docs/open-questions.md`. The section above says how the signals of iteration 1 were sent.
- **F2 (P2), resolved.** Section 7 of the specification: “A case that cannot run fails”, with what each case needs, and “Two cases may report and pass”. Case 8 fails on both systems when `ps` cannot be started or prints no number. Case 11 on Linux fails in all four situations of the finding and never reports: `python3` cannot be started; no line `ready`; the stat file cannot be read; `try_wait` gives a status. On macOS it reports in the first two only, because a Mac has `python3` only with the developer tools; from the witness on it asserts. The text of case 11 no longer contradicts itself: `try_wait()` must be `Ok(None)` on both systems, and a status is a failure. The Linux runner needs `python3` with `ctypes` and `ps`; `/bin/dash` is not needed, every script runs under `sh`. A missing program is a failed case with a message that names it (`case 8 needs the program ps, …`, `case 11 needs python3 with ctypes on Linux: …`). Followed: section 9; section 13 (the row of case 11, the row of the helper, and a new row for the image of the runner, which is from knowledge and not checked); cases 36, 44 and 46; “What only one system can check”. Case 12 keeps its report, as the finding says.
- **F3 (P3), taken.** MA3 says that `arg` is 0 by decision, as `process_start` has it, and why that gives `ESRCH`. K1 and the note for the developer name the cause and say that nobody changes the argument without measuring again. The note on 014 in section 10, and the sentence under “Findings on other tasks” above, now say what is true: the answer depends on the argument, the note of 014 is true for an `arg` other than 0, and no merged code is wrong. The review calls it the fourth argument, counting as the system call does; in the library call `proc_pidinfo(pid, flavor, arg, buffer, buffersize)` it is the third, so the specification says “the argument `arg`”.
- **F4 (P3), taken.** The last row of MA3 is total: every return value that is not the size and not a failure with `ESRCH` or `EPERM` is `Err(Os { .. })`, below the size or above it. Unit case 29 has four rows for it, (g) to (j). The pure function of R3 takes the return value and the size too.
- **F5 (P3), taken.** LX3 names the kinds and the numbers: `NotFound`, or `ESRCH` from the open or the read, is gone; `PermissionDenied`, which covers `EPERM` of `hidepid=1` and `EACCES` of a file mode, is outside. Case 25 (d) says what it does as root, in the words of 014 (“Not root”: the part is left out when `current_uid()` is 0), and that it can only produce `EACCES`. Case 39 has `EPERM` and the open by name.
- **F6 (P3), taken.** N6 says that the timing is what makes the case narrow, names the second condition (the member has to be collected within the window, so it is not the held leader but an orphan or a child whose parent waits at once; the double fork is the shape) and says where a lower id is ordinary and where it is rare. The reasoning of section 10 (b) is written for any order of the read, and only its last step uses the ascending order. Section 13 says that only the words “a lower id” rest on the order. A8 in `docs/open-questions.md` has the same description.
- **F7 (P3), taken.** A8 is no entry for the person any more: the section of `docs/open-questions.md` says so in its first lines and hands the entry to the design of 122, and A8 of section 12 says that it is no assumption of this task. The proposal moved from section 5 to the notes for 122 in section 10, with the reason why it is safe against a reused id (120 D2; N9) and with the sentence for macOS as a second part: look again after the kill at the end of the grace and repeat the kill while the look says yes, a bounded number of times; a kill after `Ok(false)` does nothing on macOS.
- **F8 (P3), taken into the test case.** Case 10 asks for a comment at the assertion that names N6 and says how to read a failure on each system. The assertion stays.
- **F9 (P3), taken into the test cases,** so that the test author need not read the review. (a) The conventions define `lines`, `next_line` and `over`: a thread reads the lines of a child, and the test waits for a line with `wait_for`. Cases 5, 7, 10 and 11 use them, and no test makes a blocking read. (b) `child.wait()` only after `ended`: the conventions say it, case 6 has `ended(p)`, case 10 has `ended(G)`, and case 11 has `empty(G)` and `ended(G)`. Y7 states both. Tried in the five runs above.
- **F10 (P3), taken, with the second way of the finding and the first for the rest.** The code of this task that decides anything gets files of its own: `src/sys/group_proc.rs` for the Linux reading and `src/sys/group_list.rs` for the two macOS helpers, next to `src/group.rs` (section 8, R5). `src/sys/procfs.rs` of 014 is not touched. Y8 says that a mutation run is given these three files as files and the new functions of `src/sys/mod.rs`, `src/sys/macos.rs` and `src/sys/linux.rs` by name, and never one of those three files, `src/sys/` or the crate as a whole. Acceptance case 14 checks that the two new files exist and hold neither `unsafe_code` nor `libc::kill`. The Linux reading did not go into `procfs.rs`, although that file holds no signal: it holds `read_process_start`, on which the liveness check of 120 rests before it signals, so that file is no place for a mutation run either.
- **F11 (P3), taken.** Case 43 writes the times down as information; the 20 seconds are gone.
- **F12 (P3), taken.** N1 says which errors pass by themselves (`Unsettled`) and which come back at every call (`Read`, `Malformed`, `Foreign`, `Os`), and what a wrapper would do with each. N8 says that every wrapper that is stopping a step pays the cost, so that the cost of a second is the number of such steps times the number of processes. Section 10 points 122 to both.
- **F13 (P3), taken.** W2 says that L2 of 014 is widened for the one block of `__error`, and the row of the table in section 9 and case 38 say the same. R3 asks for an assertion at compile time in `src/sys/macos.rs` that the number for an ended process in `group_list.rs` equals `libc::SZOMB`; that such an assertion passes the lint was tried (above).
- **F14 (P3, optional), adopted.** B1, B3, B4, B5 and B8 changed: an id that was found gone is examined again in every later round whose list still holds it; a member ends the call whenever it is found; only an id that is gone at its first examination asks for another round; an id that was gone and is outside later is outside from then on; an id that was found outside is still examined once. The price is one read per ended, held process per round. Unit cases 18 to 21 have the new counts, and cases 48 to 50 are new. K4 is rewritten, and K8 names the third case of the finding, the program that one of its later threads replaces, as from the reviewer’s memory and not run. The reasoning of section 10 (b) was gone through again with the new rule; what it leaves out is named at its end.

### Not measured, as before

Nothing ran on Linux. New in this iteration and unverified: that the image of the Linux runner has `python3` with `ctypes` and `ps` (from knowledge of the image), and K8 (from the reviewer’s memory of the kernel source). The first Linux run of case 11 is the pull request check, where it now fails instead of reporting when its helper does not behave as on macOS.

### Processes

At the end of the iteration each of these printed nothing and exited with 1: `pgrep -fl design017`, `pgrep -fl pero-017`, `pgrep -fl "cases-"`, `pgrep -fl "rule-"`, `pgrep -fl "chain.sh"`, `pgrep -fl "paused.sh"`, `pgrep -fl constassert017`, `pgrep -fl "python3 -c import ctypes"`, `pgrep -fl platform_group_members`. No process of this iteration is left, and nothing was signalled at any time.

### Left behind

Nothing in the source tree. Under the worktree, ignored by git:

- `target/design-017/`, now 79 MB: as before, with the changed prototype, the new outputs `out/it2-*.txt` and the scratch crate `constassert/`.
- `target/dr1-017/`, the scratch of the design reviewer.

`cargo clean` in the worktree removes both.

In the system temp directory there are now 21 folders `/var/folders/mz/nygtq4y91z9c06h2r53k5rkr0000gp/T/proto-017-chain-<process id>/`: 13 from iteration 1, 3 from the runs of the design reviewer and 5 from this iteration. Each holds a small `chain.sh`, and the five new ones a `paused.sh` too. They can only be deleted with `rm` and stay in place for the person.
