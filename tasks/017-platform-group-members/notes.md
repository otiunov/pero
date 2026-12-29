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

## Acceptance tests (step 2a, 2026-12-29)

Written from `spec.md` and `test-cases.md` of design iteration 2 and from the two design reviews, on top of the merge of main 2ffd336 into the task branch (commit 699dde7). No implementation code of this task was read: none exists. Of the merged `crates/pero-platform` only `src/lib.rs`, the head of `src/process.rs` (`Pid`) and `src/os.rs` (`Platform`) were read, and the crate was searched once for the texts of case 14.

### Files

All new, all under `tests/acceptance/tests/platform_group_members/`. No other file under `tests/acceptance/` changed: no manifest, no harness file, no file of another target. Cargo finds the target by its folder.

| File | Holds |
| --- | --- |
| `main.rs` | The rules of the target and the list of the modules |
| `support.rs` | The conventions of `test-cases.md`: `HUGE`, `pid`, `start` and `output` with the one lock (Y5), `script`, `waiter`, `let_go`, `ended`, `look`, `empty`, `lines`, `next_line`, `over`, `report`, `workspace_root`; and four small wrappers: `must_start` (a `start` that must succeed), `collect` (`Child::wait`), `expect_look` (one `look` and its expected answer), `pid_of` and `group_number` |
| `interface.rs` | Cases 1 and 2 |
| `groups.rs` | Cases 3, 4, 5, 6, 8, 9, 12 and 13 |
| `leaver.rs` | Case 7 and its helper |
| `chain.rs` | Case 10 |
| `threads.rs` | Case 11 |
| `source.rs` | Case 14 |

### Tests

15 tests: one for each of the 14 cases of kind A, and the helper of case 7.

| Test | Case |
| --- | --- |
| `interface::case_01_the_function_and_its_error_are_reached_from_the_crate_root` | 1 |
| `interface::case_02_the_texts_and_the_sources_of_the_five_errors` | 2 |
| `groups::case_03_an_id_that_no_group_has_gives_no` | 3 |
| `groups::case_04_a_leader_that_runs_then_has_ended_and_is_held_then_is_collected` | 4 |
| `groups::case_05_the_ended_held_leader_with_a_member_that_runs_gives_yes` | 5 |
| `groups::case_06_a_running_process_whose_id_names_no_group_gives_no` | 6 |
| `leaver::case_07_a_process_that_left_the_group_is_no_member` | 7 |
| `leaver::helper_of_case_07_starts_a_process_in_a_group_of_its_own` | No case: the leader that case 7 starts from the test executable. It does nothing unless `PERO_017_LEAVE` is set |
| `groups::case_08_the_test_process_is_a_member_of_its_own_group` | 8 |
| `groups::case_09_a_group_of_seventy_in_which_all_but_one_have_ended_and_are_held` | 9 |
| `chain::case_10_no_look_misses_a_member_of_a_chain_of_short_processes` | 10 |
| `threads::case_11_a_program_whose_first_thread_has_ended_is_a_member` | 11 |
| `groups::case_12_a_process_that_joins_the_group_of_an_ended_held_leader_counts` | 12 |
| `groups::case_13_looks_from_four_threads_at_once_agree` | 13 |
| `source::case_14_the_source_of_the_crate_names_one_call_that_signals` | 14 |

### The state of the branch

The target does not build until `pero_platform::process_group_has_members` and `ProcessGroupError` exist, so `scripts/check.sh` is red on the branch until development ends. That is expected. Checked:

- `cargo build --workspace --locked`: exit 0.
- `cargo fmt --all -- --check`: exit 0.
- `cargo build -p pero-acceptance --test platform_group_members --locked`: exit 101 with one kind of error and no other, three times `E0432`, unresolved imports `pero_platform::ProcessGroupError` and `pero_platform::process_group_has_members` (in `chain.rs`, `interface.rs` and `support.rs`). So the manifest of the acceptance crate finds the target as it is.

### How the tests were checked

Against a stand-in, written from the specification alone, in a scratch workspace under `target/acc-017/ws/`: a copy of the sources of `crates/pero-platform` with the stand-in added (`src/group.rs`, `src/sys/group_list.rs`, `src/sys/group_proc.rs`, `src/sys/standin_macos.rs`, and lines appended to `src/lib.rs` and `src/sys/mod.rs`), and a scratch package `pero-acceptance` whose library is the real `tests/acceptance/src/wait.rs` and whose test target is the real `tests/acceptance/tests/platform_group_members/main.rs`, both by path. Its target folders are `target/acc-017/target/` and `target/acc-017/target-fake/`. Nothing of it is in `crates/`, and nothing of it is committed. The macOS calls of the stand-in are the three of section 9 of the specification, with the declarations of `libc` and the buffer rules of MA1 and MA3; they only read.

Machine: macOS 27.3.1, arm64, Rust 1.101.0, under load from other sessions. Every run was the built test binary under an alarm, as the main session asked, with its output in a file:

```
(cd target/acc-017/ws && CARGO_TARGET_DIR=../target perl -e 'alarm shift; exec @ARGV' 540 cargo test --offline -p pero-acceptance --test platform_group_members --no-run > ../out/build-<n>.txt 2>&1)
perl -e 'alarm shift; exec @ARGV' 300 target/acc-017/target/debug/build/pero-acceptance/<hash>/out/platform_group_members-<hash> > target/acc-017/out/run-<label>.txt 2>&1
```

`target/acc-017/run.sh <label> [fault] [folder of programs]` does the second line and the looks for leftovers.

| What | Result |
| --- | --- |
| The faithful stand-in, 17 runs (`run-1.txt`, `run-faithful-*.txt`, `run-ten-*.txt`, `run-final-*.txt`) | 15 passed each time, in 1.5 to 1.8 seconds. No line “did not run” |
| The same with `/bin/dash` as `sh` (a folder that holds only `sh` → `/bin/dash`, `ps` and `python3` in the place of `PATH`), 2 runs | 15 passed, in 0.7 to 0.8 seconds |
| Case 10, alone with `--nocapture` | 27 600 to 30 800 times `Ok(true)`, never `Unsettled`, then 101 times `Ok(false)`; with dash 14 600 times `Ok(true)` |
| The lint of the target: `cargo clippy --offline -p pero-acceptance --all-targets -- -D warnings` in the scratch workspace, with the `clippy.toml` of the workspace, for macOS and with `--target x86_64-unknown-linux-gnu` | Exit 0 both times. So the test code, the Linux witness of case 11 included, type-checks and lints for Linux |

Paths that a passing run does not take, each tried once by replacing `PATH` with a scratch folder of programs:

| Run | Result |
| --- | --- |
| No `python3` (macOS) | 15 passed, and standard error holds `platform_group_members: case 11 did not run: python3 cannot be started: No such file or directory (os error 2)` |
| A `python3` that writes to its standard error and ends with 3 (macOS) | 15 passed, and `platform_group_members: case 11 did not run: python3 ended without the line ready` |
| A `python3` that prints `ready` and ends at once | Case 11 fails: `case 11: the helper ended as a whole when its first thread ended; the helper has ended: exit status: 0; the standard error of the helper: "…"` |
| No `ps` | Case 8 fails: `case 8 needs the program ps, which could not be started: No such file or directory (os error 2)`. Case 11 fails: `case 11 needs the program ps: …` |
| The Linux branch of case 11 on the Mac: a second scratch build in which `Platform::current()` of the stand-in answers Linux | Without `python3`: `case 11 needs python3 with ctypes on Linux: python3 could not be started: …`. With the `python3` that ends with 3: `case 11 needs python3 with ctypes on Linux: the helper ended without the line ready; the helper has ended: exit status: 3; the standard error of the helper: "pero-017 scratch: no module named ctypes\n"`. With the real `python3`: `case 11: /proc/<G>/stat cannot be read: No such file or directory (os error 2); …`, which is right on a Mac |

### Seeded faults

Twelve faults of behaviour, each switched on in the stand-in by an environment variable, one run each (`target/acc-017/out/faults-summary.txt`):

| Fault | Caught by |
| --- | --- |
| An ended process that is not collected counts as a member (`ESRCH` is a member) | Cases 4, 5, 7, 9, 10, 11, 12, 13 |
| Only the process with the id of the group is looked at, which is “wait for the shell alone” | Cases 5, 9, 12 |
| The first answer for a group is remembered (against G4) | Cases 4, 5, 7, 9, 10, 11, 12, 13 |
| An empty answer of the list call is taken for a failure | Cases 3, 4, 5, 6, 7, 9, 10, 13 |
| Only a child of the caller counts | Cases 5, 7 |
| A look takes one list and never a second (against B4) | **Not caught** |
| An id that was found gone is not examined again (the rule of design iteration 1) | **Not caught** |
| An error is answered with `Ok(false)` (against A3) | **Not caught** |
| A process that was listed for the group and is described with another group counts (MA3, third row) | **Not caught** |
| A full list buffer is taken for the whole list (against MA1) | **Not caught** |
| The size of the list buffer is passed in entries and not in bytes | **Not caught** |
| The calling process does not count (against M6) | **Not caught** |

One fault of text, by a feature of the scratch crate: the message of `Os` repeats its source. Caught by case 2.

Six faults of the source text, each written into the scratch copy and taken out again: one of the six forbidden names in a file that no module names; a second `libc::kill` in a comment; `unsafe_code` in `src/group.rs`; `target_os` in `src/group.rs`; `unsafe_code` in `src/sys/group_list.rs`; `src/sys/group_list.rs` missing. Case 14 caught all six.

So 12 of 19 seeded faults are caught. The seven that are not, with what covers each:

1. **One list.** On macOS a look with one list missed no member of the chain of case 10 without a pause, as the design measured (D5). The acceptance tests cannot pause the product. Covered by unit cases 19 and 20.
2. **No second examination of an id that was gone.** Only a race shows it (K4, K8). Covered by unit case 48.
3. **An error answered with “no”.** No acceptance case can make the system fail, and macOS never answered `Unsettled` here. Covered by unit cases 21, 22, 24, 28 (f) and (g), 29 (f) to (j) and 30 for the parts that decide. What no unit case reaches is the glue in `src/sys/macos.rs` and `src/sys/linux.rs`, which “only calls and converts” (R5): that an `Os` error of a real call arrives as `Err` is review case 39.
4. **A process listed for G and described with another group.** Needs a process that leaves the group between the list and its description. Covered by unit case 29 (c). The fault that the main session named, “a process that left the group is counted”, could not be seeded in a form that bites on macOS: the list of the system holds only processes of G, the process of case 7 is started directly into its own group, and its parent is the first process of the system once the leader has ended, so no reading that uses the calls of the specification can count it. What case 7 does catch is in the table: a stale answer, an ended leader that counts, and a reading that counts only children of the caller. On Linux the same case would catch a reading of the wrong field of `stat` (the parent or the session in the place of the group); that could not be run here, and unit case 23 (e) covers it.
5. **A cut list, and 6. the buffer size in entries.** No black-box test can see either on this system. Measured with the stand-in in case 9 (b): of the 70 entries the one running member is the first, before the 69 ended ones, for both choices that were tried, the member started first and the member started last (`target/acc-017/out/case9-list.txt`, `case9-list-2.txt`); in (a), with 70 running, the leader is the last entry. So macOS lists the processes that run before the ended ones, and a list cut at 64 or at 16 entries still holds every member that could change the answer. This agrees with my memory of the source of the system, which walks the list of all processes and then the list of the ended ones; that was not read again. Case 9 still checks that a group above 64 gives no error and the right answers. The growth itself is unit case 31; that the size passed to the real call is in bytes is review case 38 only. **For the developer:** no unit test can reach the real call (Y6), so this stays with the reviewer.
7. **The caller left out.** Case 8 looks at the group of the test process, which under `cargo test` and under a shell also holds `cargo` or the shell, so the answer is `Ok(true)` without the caller. **A concrete unit case for the developer**, in `src/sys/group_proc.rs`: the folder of unit case 28 (a), `self` linked to `7` and `7/stat` of the group 7, and the whole Linux look for the group `pid(7)` with `own` = `pid(7)` gives `Ok(true)`. On macOS nothing in the reading knows the id of the caller, so the fault has no place there. Closing the gap at the level of acceptance would need a change of `test-cases.md` (a copy of the test executable, started in a group of its own, that looks at its own group and prints the answer); it is not proposed here, because the unit case is enough.

### Written in another form than `test-cases.md`

Nothing that a case asserts was left out or weakened. The differences:

- **Case 11, on the word of design review 2, F16.** The standard error of the helper goes to the file `helper-stderr.txt` in the temporary folder of the case and not to `/dev/null`. Every failure before the look appends the content of that file to its message, and the exit status of the helper where `try_wait` gives one. While the Linux witness waits, its probe prints the content of `/proc/<G>/stat` with `println!` whenever it changes; the macOS witness prints the output of `ps -M` whenever the number of threads changes. A guard prints the file also when the test fails where no message of the case can carry it, on the watchdog of a wait. The message of assertion (a) begins with `the look of case 11 (a)` and not with `case 11`. On the macOS path that reports “ended without the line ready”, the content of the file is also printed with `println!`, which a passing run hides.
- **Case 11.** `try_wait()` that gives `Err` is a failure too (`case 11: the helper cannot be asked whether it has ended: …`); the case names only `Ok(None)` and `Ok(Some(status))`.
- **Case 10, on the word of design review 1, F8.** The comment at the assertion names N5 and N6 and says how to read a failure on each system. The test also prints the three counts with `println!`, which shows only for a failing test or with `--nocapture`. It does not assert that `Ok(true)` was seen during the chain: the case does not ask for it.
- **Case 2.** In addition it asserts that the source of `Read` and of `Os` is the cause that was given (its text is `cause`), which follows from `#[source]` in section 3.
- **Case 8.** A number from `ps` that is no `Pid` (0, or above 2 147 483 647) fails with the same message as an output that is no number. The output is shown in the debug form, in quotes.
- **Case 9.** “Keep one member aside”: the member that was started last.
- **Case 13.** The threads give back the first wrong answer as text, and the test asserts after it has joined all four; the assertions are those of the case.
- **`report`.** A line that cannot be written to standard error fails the test: a case must not pass unseen.
- **`look`, `ended`, `empty`.** As in the conventions. `expect_look(group, expected, what)` is a `look` whose answer must be `Ok(expected)`; its message begins with `what`.
- **The helper of case 7** carries `#[allow(clippy::zombie_processes)]` with a written reason: it is the case that this process ends without collecting the one it started.

### What did not run on this Mac

- **Everything of Linux**, as for every session of this task: the real `/proc` behind cases 3 to 13, and the Linux witness of case 11 (the read of `/proc/<G>/stat`, the state `Z`). The code of that witness was compiled and linted for Linux, and its failure path was seen once through the scratch build that answers Linux. Its first real run is the pull request check.
- **No case reported “did not run”** in any run with the programs of this machine: `python3` (3.12.9) is there, and the join of case 12 was accepted every time. Where a case does not run, it says so only in the two ways of section 7 of the specification: case 12 on both systems and case 11 on macOS write `platform_group_members: case <n> did not run: <reason>` to standard error with `write_all`, and pass; every other case, and case 11 on Linux, fails with a message that names what is missing.
- **The refusal of the join in case 12** was not seen: this system accepts the join.

### Looking for leftovers

The patterns, for every session that runs this target (Y11):

```
pgrep -fl pero-017
pgrep -fl platform_group_members
pgrep -fl "/out/pero_platform-"
```

The first finds every process that a test starts: `sh -c … pero-017-leader`, `pero-017-member`, `pero-017-plain`, `pero-017-leaver`, the links of the chain (`sh <folder>/chain.sh <n> sh pero-017-chain`) and the helper of case 11 (`python3 -c … pero-017-threads`). The second finds the test binary, `target/debug/build/pero-acceptance/<hash>/out/platform_group_members-<hash>`, and the copy of it that case 7 starts with `--exact leaver::helper_of_case_07_…`. The third finds the unit test binary of the crate. Other sessions build on the same machine: a line counts as one's own when it holds the path of this worktree or a `pero-017-` name, which no other task uses.

In this session the first two looks ran after every run, and all three at the end: each printed nothing. No process was left, also after the two runs in which eight tests failed, cases 10 and 11 among them on the watchdog of 60 seconds.

### No signal

Nothing that this session ran sent a signal by any means: no test, no helper, the stand-in, no command. The stand-in calls `proc_listpgrppids`, `proc_pidinfo` and `__error` and nothing else of the system; the copy of the crate keeps the one call of 014 that signals, which no test of this target reaches. The ids that reached the stand-in were those of Y3: groups of children that a test started, the group of the test process, the id that the helper of case 7 printed, and 2 147 483 647. The modes `measure`, `timing` and `join` of the prototype of the design were not run; nothing of the prototype was run at all. `kill`, `pkill` and `killall` were not used in the shell. The alarm of `perl -e 'alarm shift; exec @ARGV'` never fired: every run ended by itself.

### Left behind

Nothing in the source tree. Under the worktree, ignored by git, 646 MB:

- `target/acc-017/`: `ws/` (the scratch workspace with the stand-in), `target/` and `target-fake/` (its build output), `out/` (the outputs named above), `run.sh`, and five folders `bin-*` with links to `sh`, `dash`, `ps` and `python3` and two small scripts that stand for a `python3` that fails.

`cargo clean` in the worktree removes it. No file was left in the system temp directory: every test works in a `tempfile::tempdir()`, and no run was ended from outside.

## Development, iteration 1 (2026-12-29)

Read first: `spec.md` and `test-cases.md` whole, both design reviews, this file, section 6 of `tasks/120-wrapper-run/spec.md`, the rules L1 to L6 and W5 of `tasks/014-platform/spec.md`, the merged code of `crates/pero-platform`, and the frozen `source.rs` of the new target for the texts of case 14. Main 76ec104 was merged into the branch first (commit 6f554e2, clean).

### What was built

| File | Holds |
| --- | --- |
| `src/group.rs`, new | `ProcessGroupError`; `process_group_has_members`; the three classes `Membership`; the constant 16; `look`, the rule of B1 to B7 over a list and an examination that it is given; `look_at_group`, which maps “not settled” to `Unsettled` and tells the list whether it is the first of the look. 20 unit tests: cases 15 to 22 and 48 to 50, and five more |
| `src/sys/group_list.rs`, new | The macOS helpers over plain values: `STATUS_ENDED` (5), `list_buffer_bytes`, `ListBuffer`, `ListCall`, `after_list` (MA1), `list_ids` (the growth of the buffer and MA2), `class_of` (MA3). 8 unit tests: cases 29 to 31 and five more |
| `src/sys/group_proc.rs`, new | The Linux reading over a folder and an own id: `list_round`, `check_own_view` (LX1), `list_processes` (LX2), `examine_process` (LX3), `class_of_stat` (LX4, LX5). 11 unit tests: cases 23 to 28 and four more |
| `src/lib.rs` | `mod group`, the re-export of the two names, one clause in the crate documentation |
| `src/sys/mod.rs` | One `use`, the two module declarations with their conditions, and the two safe functions `list_group` and `examine_group_process`, which call the module of the system. No existing line changed; `kill` and `kill_argument` are untouched |
| `src/sys/macos.rs` | `list_group`, `list_call`, `examine_group_process`, and `const _: () = assert!(group_list::STATUS_ENDED == libc::SZOMB);` |
| `src/sys/linux.rs` | `list_group` and `examine_group_process` over `Path::new("/proc")` and `Pid::current()` |
| `docs/open-questions.md` | Three assumptions of this iteration (D1 to D3) at the end of the section of this task, and the empty line before the next heading |

Not touched: `src/signal.rs`, `src/process.rs`, `src/sys/procfs.rs`, every manifest, `Cargo.lock`, every other crate, everything under `tests/acceptance/`.

### The `unsafe` blocks

Four new blocks, all in `src/sys/macos.rs`, each directly under `#[allow(unsafe_code)]` with a `// SAFETY:` comment. The three new files hold none.

| Block | Reason in one line |
| --- | --- |
| `*libc::__error() = 0` in `list_call` | The call returns the address of the `errno` of the calling thread; one `c_int`, 0, is written through it at once and the pointer is not kept. The one block that W2 widens L2 for |
| `libc::proc_listpgrppids(group, pointer, bytes)` in `list_call` | The pointer and the size describe the one zeroed buffer of 32-bit entries of the `ListBuffer`, which outlives the call; the size is its length in bytes |
| `libc::proc_pidinfo(raw, PROC_PIDT_SHORTBSDINFO, 0, …, size)` in `examine_group_process` | The pointer and the size describe one zeroed local `proc_bsdshortinfo` that outlives the call; `arg` is 0 |
| `info.assume_init()` in `examine_group_process` | Reached only when the return value equals the size of the structure; the memory was zeroed and every bit pattern is valid |

Every foreign item comes from `libc` 0.2.192; nothing is declared by hand. `errno` is read after each call with `std::io::Error::last_os_error()`, on the same thread; between the clearing, the list call and that read there is no other statement: the buffer, its pointer and its length in bytes are taken before the clearing.

The buffer size. The unit is fixed at one place, `list_buffer_bytes(entries)` in `group_list.rs` (entries times `size_of::<i32>()`, checked, as the `i32` that the call takes). `ListBuffer` is made only by `ListBuffer::zeroed` in that file, which stores that number next to the entries; its fields are private, and `entries_mut` gives a slice, which cannot change the length. `macos.rs` passes `buffer.bytes()` and computes no size itself. `after_list` gives `Done(n)` only for an n below the number of entries, and `list_ids` reads with `.iter().take(n)`.

### Where the specification was read one way among several

1. **“Once in a call” for `/proc/self` (LX1), with two stateless functions of the system (section 8).** The list is told whether it is the first of the look: `look_at_group` passes the flag, `group_proc::list_round` checks the own view when it is set, the macOS list ignores it. So `src/sys/mod.rs` still gains exactly two functions, and the decision “first or not” is in `group_proc.rs`, under a unit test. The sketch of section 8, which is not binding, has `check_own_view` as a third function for the module; here it is private to `group_proc.rs`. Assumption D1 in `docs/open-questions.md`.
2. **A name with leading zeros (LX2)** is an id, as the statement reads. Assumption D2.
3. **A failure with `errno` 0 (MA1, MA3)** is `Err(Os)` with the error built from the number 0. Assumption D3.
4. **“The whole Linux look” of case 28** is `look_at_group` of `group.rs` with the two functions of `group_proc.rs` over the folder, which is exactly what `linux.rs` wires with `/proc` and `Pid::current()`.
5. **`AfterList::Larger` carries the next number of entries**, and `TooLarge` is decided by `after_list` from the number of entries it is given, so the whole of MA1 is one pure function.
6. **`class_of` and `list_ids` return `io::Result`**, the source of the later `Os`; `macos.rs` only wraps it with the group. The sketch has `Option<i32>` for the error.
7. **`errno` is read after every description**, also when the structure was written; `class_of` looks at it only when the return value is 0 or less (unit case 29 has a stale `errno` with a written description).
8. **`Membership::Outside` carries `#[allow(dead_code, reason = …)]` in `src/group.rs`**: on macOS outside tests nothing builds the variant, because the list holds only processes of the group (K4). The file may not hold a `cfg` by system (L1), so the `allow` holds on both systems. It is not the text that case 14 forbids there.
9. **An id that one list holds twice** is examined twice in that round and asks for another round once (a unit test says so). The specification does not name the case; neither system gives such a list.
10. **Case 25 (d) as root** writes `pero-platform: unit case 25 (d) did not run: the tests run as root` to `std::io::stderr()` with `write_all` and goes on with the other parts.

### The seven gaps of the acceptance tests

Each was tried as a fault written by hand into one of the three new files (Y8: only those files, `git diff --stat` empty for `src/signal.rs` and `src/sys/mod.rs` before the run, the tree restored with `git checkout` after each; only the unit tests whose name holds `group` were run on a changed tree, and none of them signals). The script is `target/dev1-017/mutants.py`, its output `target/dev1-017/mutants-1.txt`: 21 faults, 21 caught.

| Gap | Fault | Unit tests that fail |
| --- | --- | --- |
| 1. One list | A gone process asks for no other round | 14, among them cases 18, 19, 20, 21 |
| 2. No second examination of a gone id | An id found gone is skipped | 10, among them cases 18, 19, 20, 48 |
| 3. An error answered “no” | Six forms: `Unsettled`, a failed list, a failed examination, a malformed stat file, an error of the description, a failed list call taken for an empty list | Cases 21; 22 and 28; 22 and 28; 24 and 28; 29; 30 and 31 |
| 4. Listed for G, described with another group, counts | `class_of` answers member | Case 29 (c) |
| 5. A cut list | A full buffer is taken for the whole list | Cases 30 (e), 31 (b), and `a_full_buffer_is_never_taken_for_the_whole_list` |
| 6. The buffer size in entries | `list_buffer_bytes` gives the number of entries | 6 tests: `the_length_of_the_list_buffer_is_counted_in_bytes`, `a_list_buffer_is_zeroed_and_knows_its_length_in_bytes`, and every scripted fill, which checks that the bytes are four for an entry |
| 7. The caller left out | The Linux list drops the own id | `the_calling_process_is_a_member_of_its_own_group`: the folder of case 28 (a), the look for the group `pid(7)` with `own` = `pid(7)` gives `Ok(true)`, derived from M6 and LX2 (nothing leaves the own id out) |

What stays with the reviewer for gaps 5 and 6 (case 38): that `macos.rs` passes `buffer.bytes()` and the pointer of the same `ListBuffer` to the real call. No unit test reaches the call (Y6). Further faults that were tried and caught: an ended process as a member on macOS, `Z` with one thread as a member, the group -1 as outside, the own view checked at every list or never, `EPERM` as gone, a denied permission as gone, 15 lists, an outside id examined again.

### Runs

Machine: macOS 27.3, arm64, the pinned toolchain. Every test binary was started under `perl -e 'alarm shift; exec @ARGV' <seconds>`; the alarm never fired. Outputs are under `target/dev1-017/`.

| Run | Result |
| --- | --- |
| Unit tests of `pero-platform`, the whole binary, on the committed tree (`unit-all-2.txt`) | 70 passed: the 31 of 014 and 39 new |
| `platform_group_members`, first run against the real code (`acc-run-1.txt`) | 15 passed, 1.48 s. No frozen test had to be questioned |
| The same, five times (`acc-five-1.txt` to `-5.txt`) | 15 passed each, 1.46 to 1.55 s; no line “did not run”; nothing left after any run |
| The same with `/bin/dash` as `sh` (`PATH` = a folder with `sh` → `/bin/dash`, `ps`, `python3`; `acc-dash-2.txt`) | 15 passed, 0.76 s, no line “did not run”. A first try linked the `python3` shim of pyenv, a script that needs the full `PATH`; case 11 then reported `did not run: python3 ended without the line ready` and passed, as section 7 lets it on macOS (`acc-dash.err`) |
| Case 10 alone with `--nocapture` | `Ok(true)` 23 000 times, `Unsettled` 0 times, then `Ok(false)` 101 times |
| The frozen target of 014, `--test platform` (`acc-platform.txt`) | 64 passed |
| `--test skeleton` (`acc-skeleton.txt`) | 43 passed |
| Case 42: `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Exit 0, twice: before the commit of the code and after `scripts/check.sh` (`clippy-linux-1.txt`, `clippy-linux-2.txt`) |
| `scripts/check.sh` (`check-1.txt`) | Exit 0, “all checks passed”: 2 242 tests passed, 0 failed, which is the 2 188 of main with the 39 unit tests and the 15 acceptance tests of this task. Its two lines “did not run” are of 134-config-sources (a file name that is not UTF-8 on macOS), none of this task |
| `cargo build --workspace --locked` | Exit 0 (`build.txt`) |

`wrapper_run` was not started on its own; it ran inside `scripts/check.sh`, on the committed tree.

The looks of Y11 after every run of a target that starts children, as one command, `pgrep -fl 'pero-017|platform_group_members|/out/pero_platform-'`: nothing each time, and nothing at the end.

### What did not run on this Mac

- Everything of Linux against a real `/proc`: `linux.rs` (two functions of one line each) and the Linux witness of acceptance case 11. The Linux branch was compiled and linted for `x86_64-unknown-linux-gnu`; the first real run is the pull request check.
- No unit case is for one system only: all 39 ran here, and they run on Linux by the same code. The one part that can be left out is case 25 (d), as root, and it says so on standard error (reading 10 above). It ran here.
- No acceptance case reported “did not run” with the programs of this machine.

### Frozen tests

No frozen test contradicts the specification as far as these runs show: all 15 passed at the first run. `git diff --exit-code a8573764d837d6c3902ba03e297b67e5891f3949 HEAD -- tests/acceptance/tests/platform_group_members` is empty, and `git diff --name-status origin/main...HEAD -- tests/acceptance/` lists only the 8 files of the target.

### No signal

Nothing that this session wrote or ran for this task sends a signal: the product code only reads, the unit tests start no process, and no command in the shell signalled (`kill`, `pkill`, `killall` were not used; processes were looked at with `pgrep -fl`). The prototype of the design was not built or run. Two things that the main session asked for run code of earlier tasks that signals children of its own, on the committed tree with `src/signal.rs`, `kill` and `kill_argument` unchanged: the frozen acceptance target `platform` of 014, and `scripts/check.sh`, which runs it and the wrapper targets of 120.

### Left behind

Nothing in the source tree. Under the worktree, ignored by git, removable with `cargo clean`: `target/dev1-017/` with the outputs named above, `mutants.py`, and the folder `bin-dash/` with three symbolic links. Nothing in the system temp directory.

## Publish

Attempt 1, on macOS, after code review 1 and integration 1 were approved.

- The head before this section was 51f6c3e. `origin/main` was 76ec104 after `git fetch`, and the branch already held it, so no merge of main was needed.
- `scripts/check.sh`: exit 0, “all checks passed”, 2 242 tests passed, 0 failed, 0 ignored. The frozen target `platform_group_members` passed with its 15 tests. The two lines “did not run” are of 134-config-sources (a file name that is not UTF-8 on macOS), none of this task.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0.
- `cargo build --workspace --locked`: exit 0.
- Freeze: `git diff --exit-code a8573764d837d6c3902ba03e297b67e5891f3949 HEAD -- tests/acceptance/tests/platform_group_members` is empty, and `git diff --name-status origin/main...HEAD -- tests/acceptance/` lists only the 8 files of that folder.
- This session changed no code and no test and sent no signal. The commit of this section is the one that is pushed.
- Left behind, ignored by git and removable with `cargo clean`: `target/publish-017/` with the outputs of the commands above and, after the push, the log of the GitHub check.
