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

- 014, section 9, “Notes for the developer”: “A process that has ended and is not collected is reported with `pbi_status == SZOMB`.” Measured here: it is answered with `ESRCH`, for both flavors. The code of 014 handles both, so its behaviour is right; only the note is off. P3.

### Processes

At the end of the session, each of these printed nothing and exited with 1: `pgrep -fl design017`, `pgrep -fl pero-017`, `pgrep -fl "cases-"`, `pgrep -fl "chain.sh"`, `pgrep -fl "errno-"`, `pgrep -fl "report-"`, `pgrep -fl "python3 -c import ctypes"`. No process of the prototype is left. Nothing was signalled from the shell at any time.

### Left behind

Nothing in the source tree. Under the worktree, ignored by git, removable only with `cargo clean` in the worktree or by hand:

- `target/design-017/`, 68 MB: `proto/` (the prototype and `tests/`), `target/` (its build output), `out/` (the outputs named above), `chain.sh`, and `fake/` with 2000 small folders.

In the system temp directory, 13 folders with one small file each, written by case 10 of the prototype tests, which does not remove them:

- `/var/folders/mz/nygtq4y91z9c06h2r53k5rkr0000gp/T/proto-017-chain-<process id>/chain.sh`

Neither can be removed with a command this session may run.
