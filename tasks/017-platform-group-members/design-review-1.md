Verdict: changes requested

# 017-platform-group-members: design review 1

Reviewed: `spec.md`, `test-cases.md`, `notes.md` and the section `## 017-platform-group-members` of `docs/open-questions.md` at commit 0a71243, against `docs/concept.md`, `CLAUDE.md`, 120 (sections 6 and 10.2, D2, S6, S9, S10, K-L1, K-L8, K-L10, finding F1 of its design review 1 and F18 of its design review 2), 014 (its specification, the merged code of `crates/pero-platform` and its frozen tests) and finding 2 of code review 1 of 114.

The design is sound where a mistake would cost most. The three foreign calls are declared as the system header and `libc` 0.2.192 have them, the buffer rule cannot overrun, a failure never becomes “no”, both gaps of F18 are closed, and the reasoning for Linux holds. There is no P0 and no P1 finding.

Two P2 findings are open, and each is resolved by a few sentences: one rule of the safety section is wider than the rule of 120 that the same section keeps (F1), and on Linux the one case that checks a program whose first thread has ended passes when it could not run (F2). Twelve P3 findings follow (F3 to F14).

What was run for this review, all of it without a signal:

- A scratch crate, `target/dr1-017/probe` (`dr1probe`), not a workspace member, which names no function that signals and looks only at groups whose leader it started and at its own process. Its children end when a pipe ends. Mode `decl` checks the sizes, the size rules of both calls and what the system answers for ended processes. Mode `execloop 3000` describes and lists one process of its own while that process replaces its program 3 000 times.
- The designer’s binary `target/design-017/target/release/design017`, only in the modes that send no signal: `chain 5000`, `paused _chain 5000 100` and `paused _chain 5000 300`.
- The designer’s test binary of acceptance cases 3 to 13 (`target/design-017/proto/tests/cases.rs`, read first: it holds no signal), three times.

Not run: the modes `measure`, `timing` and `join` of the prototype, because they signal children (F1). The outputs are under `target/dr1-017/out/`.

## Findings

### F1 (P2). Y9 lets an experiment signal by any means; X8 of 120, which the same section keeps, does not

Where: `spec.md` section 6, Y9, against the opening of that section (“Section 6 of `tasks/120-wrapper-run/spec.md` (X1 to X11) holds here too”) and against D13 and Y1. Rule: 120 section 6, X8: an experiment “signals only a child that this code started itself, with `process_group(0)`, and has not collected, through `pero_platform::send_signal`”, and a breach is P0; CLAUDE.md, “Platform module”: the system is called in one guarded place.

Y9 says: “If it signals at all, then only a child that it started and holds, by the id that the system gave back for that child.” It leaves out the means. So it reads as leave for a raw `kill` in scratch code, which has none of the refusals of `send_signal`, and it stands next to a sentence that keeps X8, which forbids exactly that. A later role cannot tell which of the two binds it.

The prototype shows the wider reading in use. Read: `target/design-017/proto/src/mac.rs:240` calls `libc::kill(pid as libc::pid_t, libc::SIGSTOP)`, and `src/main.rs` calls `Child::kill` at lines 231, 392 and 572 (the modes `measure`, `timing` and `join`). This was done with care, `notes.md` says so openly, and nothing was harmed. But a slip in such a call is the accident that section 6 is there to prevent, and no role that follows needs a signal: this review ran its probes and the designer’s cases without one, and the stopped state is already measured.

Resolve: Y9 says that code run while working on this task sends no signal by any means (no `send_signal`, no `libc::kill`, no `Child::kill`, no command), that its children end on a pipe or by themselves within a stated bound, and that the stopped state stands as the designer measured it and is not measured again. It names the three modes of the prototype that signal, so that nobody reruns them. If a door is to stay open, then with the words of X8 and nothing wider.

### F2 (P2). On Linux, cases 8 and 11 pass when they could not run

Where: `spec.md` section 7 (“A case that cannot run says so … and passes”, and the sentence before it, “none passes on the other system without having run”), section 9 (“the case reports when it is missing”), section 13, rows 3 and 10; test cases 8, 11, 36, 44 and 46. Rule: CLAUDE.md, “Tests”: `check (ubuntu-latest)` is the one required check, and for this task it is the only run of the Linux reading at all; 120, section 10.2 and K-L8, which ask this task for M5; the lesson of 114 (code review 1, finding 2): a case that passes with a line “did not run” leaves a green check that is no verdict.

Read: on Linux case 11 writes a line and passes in four situations: `python3` cannot be started, the first line is not `ready`, the stat file cannot be read, and `try_wait` gives a status. `scripts/check.sh` runs `cargo test --workspace --locked`, so the line is in the log of the job, but the job is green. Case 46 only asks that the line be “reported as such”, and the main session moves by the green check.

Why this is more than a detail here:

- Case 11 is the only check on a real system of M5, of rule 4 of LX5 and of field 20. Cases 4, 5 and 9 are satisfied by any reading that gives less than 2 for an ended process, for example the fields on either side of field 20, which are 0.
- K-L8 is a limit of Linux only. On macOS the state is an ordinary running process, so the Linux witness is the half of the case that matters.
- The helper was tried on macOS only (section 13, last row). Whether `python3` on Linux keeps running after `pthread_exit` in its first thread is not known, and the case is written to pass if it does not.
- The text of case 11 contradicts itself: “then `leader.try_wait()` must be `Ok(None)`”, and two sentences later “`try_wait` gives a status: `report`”. The acceptance test author cannot tell whether a status is a failure.

Resolve: where `Platform::current()` is Linux, case 11 fails in each of the four situations and never reports, as 114 resolved the same point. The designer says which of “must be `Ok(None)`” and “report” holds on macOS. Case 8 fails on both systems when `ps` cannot be started or prints no number: every machine of this loop has `ps`, so it needs no report. Case 12 keeps its report, because N10 is a statement of what may not be relied on. Section 7, section 13 and cases 36, 44 and 46 follow. That the image of the Linux runner has `python3` and `ps` is from knowledge of that image and was not checked here.

### F3 (P3). The cause of `ESRCH` is the fourth argument, and the note on 014 should say so

Where: MA3, K1, the note for the developer in section 8, and “014-platform” in section 10.

Measured with `dr1probe decl` on macOS 27.3.1, for six ended, uncollected processes of a group the probe started: with the fourth argument 0, `proc_pidinfo` returns 0 with `ESRCH`, in both flavors; with the fourth argument 1 it describes each process with the status 5 (`SZOMB`) and its group, in both flavors; after collection it answers `ESRCH` either way. Read in the public source of the kernel: ended processes are searched only when that argument is not 0. So “the status `SZOMB` was never seen” (K1) follows from the argument 0 and not from a change of the system, and the note of 014’s developer is true for an argument that is not 0.

Resolve: MA3 says that the argument is 0 by decision, as `process_start` has it; K1 and the note name the cause, so that nobody later passes 1 without measuring again. The merged code of 014 is right as it is: `sys/macos.rs` passes 0, answers `Ok(None)` for `ESRCH` and keeps the `SZOMB` branch (lines 38 to 68). No fix task is needed.

### F4 (P3). MA3 does not say what a return value above the size is

Where: MA3, last row, and unit case 29. The rows cover w equal to the size, w ≤ 0, and 0 < w < the size. A w above the size is in no row. Measured: the call returns 64 for the sizes 64, 65 and 128 and writes exactly 64 bytes, and returns 0 with `ENOMEM` for 0, 1 and 63, so with the size 64 the case does not arise. The rule should still be total: any other w is `Err(Os { .. })`. Unit case 29 has no row for a short or a long return value; they are unit rows for the developer, not acceptance cases.

### F5 (P3). LX3 should name the errors

Where: LX3; unit case 25 (d); review case 39. “Permission is denied” has to cover two error numbers. Read in `fs/proc/base.c`: under `hidepid=1` the folder of a foreign process answers `EPERM`, while a file mode answers `EACCES`. `std` maps both to `ErrorKind::PermissionDenied`; LX3 should say that this kind, or both numbers, is meant. Unit case 25 (d) can only produce `EACCES`, so the other half belongs to case 39 by name. Likewise “the read reports `ESRCH`”: the open can report it too, when the process is gone at the permission check. Case 25 (d) says “Not root” and not what the case does as root; the runner and the Mac of this loop are not root, so this is a matter of wording.

### F6 (P3). N6 and A8 describe the narrow case too loosely

Where: N6, section 10 (b), section 13 row 5, and A8 in `docs/open-questions.md`. The proof of section 10 (b) is sound; I followed it step by step. Three points of its description:

- “A child has a lower id than its parent only after the id counter has wrapped around” is true and reads as rare. On a host whose largest id is 32 768 it is the ordinary state of any parent that has lived through one wrap. It is rare where the largest id is 4 194 304.
- A condition is missing: the member has to be collected within the window, and the leader that the caller holds cannot be that member. In practice it is an orphan that init or a subreaper collects, or a child whose parent waits at once. A program that starts a child and ends at once, the double fork, is the shape that does it.
- The narrowness does not rest on the ascending order. Without it the same reasoning still confines the case to one read of the folder: the child was started after the read had passed its place, and the parent was collected before the read reached the place of the parent. Only the words “lower id” rest on the order. So section 13 (“N6 rests on it”) claims more than is needed. The order itself I read in the source of the kernel (`next_tgid` walks with `find_ge_pid`).

What makes the case narrow is the timing, a fraction of one pass out of a look per second. N6 should say that, and name the second condition.

### F7 (P3). A8 is a decision of 122, and the proposal lacks one sentence for macOS

Where: A8; the proposal at the end of section 5. The concept’s sequence ends with “then kills the whole group”. A kill of the group before the shell is collected is that step, and all it gives up is the grace of a process that the look missed. So this is no question that the person has to answer: 122 decides it in its design, and the main session should hand A8 to the designer of 122. The proposal is safe against a reused id: while the wrapper holds the ended shell, the id G can be given to no other process and no other group (120 D2; N9).

One sentence is missing. “Together this closes K-L10 of 120 on both systems” holds on macOS only if 122 looks again after the kill that it sends at the end of the grace, and repeats the kill while the look says yes, a bounded number of times. A kill after `Ok(false)` does nothing on macOS, where the look is exact. The proposal should say so.

### F8 (P3). Case 10 asserts on Linux what N6 does not promise

Where: test case 10, “No `Ok(true)` comes after the first `Ok(false)`”; N5, N6. On macOS the assertion is exact. On Linux it holds outside the case of N6, and the links of the chain are orphans that init collects at once, which is the shape of F6. It needs the id counter to wrap within the 300 links, during a look. That cannot happen on a fresh runner whose largest id is 4 194 304; on a host with 32 768 I estimate it below one run in 300. The case should say this, so that a failure there is read rightly.

The acceptance test author takes this up on the word of the review: a comment at the assertion that names N6. The assertion stays as it is.

### F9 (P3). Two places where a test can wait without the watchdog

Where: test cases 5, 7 and 11 (“Read the first line of the output”), case 6, and Y7.

- (a) A blocking read of a line is no `wait_for`, and Y7 names “a line that a child prints” as an event to wait for through it. In case 5 the member holds the writing end of the output and waits for the test, so a leader that prints nothing leaves both waiting for ever. The one fault of the designer’s test code was also in the reading of a child’s line, in case 7 (`spec.md`, section 7, “Tried”).
- (b) Case 6 collects with `child.wait()` without `ended(p)` before it. It is the only case that does.

The acceptance test author takes both up on the word of the review. For (a): one helper of the support module reads the lines of a child on a thread, as case 10 does, and the test waits for the line with `wait_for`; a test that fails drops its handles, which ends the thread. For (b): `ended(p)` before `child.wait()` in case 6.

### F10 (P3). Y8 names no way to keep a mutation run away from `kill`

Where: Y8; section 8, the row of `src/sys/mod.rs`. Y8 forbids every test on a tree in which `kill` or `kill_argument` are changed, and allows a mutation run on “the new functions of `src/sys/`”. Section 8 puts the new helpers into `src/sys/mod.rs`, the file that holds those two functions. A tool that selects by file would change them, and the tests of 014 would then signal with a changed argument.

Resolve: Y8 says that such a run is given `src/group.rs`, `src/sys/procfs.rs` and the new functions by name, and never `src/sys/mod.rs` or `src/sys/` as a whole. Or the new helpers get a file of their own: the frozen case 77 of 014 only asks that the four files of `src/sys/` exist (read in `tests/acceptance/tests/platform/workspace.rs`).

### F11 (P3). Case 43 passes on a duration

Where: test case 43, “no run reports more than 20 seconds”. Rule: CLAUDE.md, “Tests and time”: nothing depends on how long something takes. The machine of this loop is under load from other sessions. A test that ended on its watchdog is already a failed run, so the bound adds no verdict. Resolve: the times are written down as information. If the case stays as it is, the integration tester reads the 20 seconds as information, on the word of the review.

### F12 (P3). Two things that 122 should be told

Where: N1, N8, K7.

- N1 does not say which errors pass by themselves. `Unsettled` does: ask again at the next look. `Read`, `Foreign` and `Os` from a system that cannot answer come back at every call (K7), so 122 logs once and keeps its fallback for the rest of the stop.
- N8 gives the cost of one look. On Linux it is paid by every wrapper that is stopping a step, so when many steps are stopped at once the cost per second is the number of steps times the number of processes. That is still far from the idle budget, but 122 chooses its interval with it.

### F13 (P3). Two small points of the rules for `unsafe`

Where: W2, section 9, R3; 014 L2.

- L2 of 014 reads: “Every `unsafe` block makes one foreign call, or reads what one foreign call has just filled in.” The block of `__error` makes one call and writes through the pointer that the call returned, which is neither. Section 9 gives the reason and case 38 allows it; W2 should say that L2 is widened for this one block.
- By R3 the classification uses no item that `libc` has only for macOS, so the status of an ended process is a number written by hand. A constant assertion in `src/sys/macos.rs` that it equals `libc::SZOMB` keeps the two from drifting.

### F14 (P3, optional). An id that was once gone is never looked at again

Where: B1, K4, rule 1 of LX5. An id is examined once in a call, so a process that was classed gone is not looked at again, although a later list may still hold its id. “Gone” can be wrong for an id that lives on in the case of K4, for a process that left G and came back (N10), and on Linux in one more case that the limits do not name: by reading, a reader of `stat` that holds the old first thread of a program at the instant another of its threads replaces the program finds no signal state and writes the group -1, while the id lives on with the new program. This is from memory of `fs/exec.c` and `kernel/exit.c`, was not read again here and was not run. All three are remote.

One more examination of a gone id that a later list still holds would close all three: a member ends the call, and gone again asks for no further round. The price is one read per ended, held process per round, and unit cases 18, 20 and 21 count examinations and would change. The designer decides; naming the third case under K4 is the least.

## The points the main session asked about

1. **The unsafe code: sound.** `Cargo.lock` has `libc` 0.2.192. That version exports `proc_listpgrppids`, `proc_pidinfo`, `proc_bsdshortinfo`, `PROC_PIDT_SHORTBSDINFO` (13), `SZOMB` (5) and `__error` for macOS, so no feature and no declaration by hand is needed. The declarations of section 9 agree with `libproc.h`, `sys/proc_info.h` and `sys/errno.h` of the SDK of this Mac (`/Library/Developer/CommandLineTools/SDKs/MacOSX.sdk`), argument for argument and field for field. The last field of the structure is private padding, so the value is built zeroed, as 014 does. Measured: the size is 64; `proc_pidinfo` writes exactly 64 bytes or nothing. For a group of six, `proc_listpgrppids` with 0 to 64 bytes offered, in a buffer filled with a marker, never wrote beyond the size offered, returned the number of ids and not of bytes (1 for 4 to 7 bytes, 6 for 24 and more), and returned 0 with `ENOMEM` below 4 bytes. With a null buffer it returned 668, a bound for all processes. For the id 2 147 483 647 it returned 0 with `errno` 0. Read in the source: the kernel caps the entries by the size in bytes divided by 4, and the library divides the bytes written by 4. A full buffer is asked again at twice the size, each call is a new snapshot, and no count of an earlier call sizes a later read, so a group that grows between two calls is covered. The largest buffer is 524 288 bytes and fits a `c_int`. `errno` is consulted only when the list call returns 0; a signal handler that ran in between could at worst turn an empty list into an error, never an error into “empty”. Each reason of the table in section 9 holds. See F4 and F13.
2. **The id that reaches the system.** `Pid::new` takes 1 to 2 147 483 647, so 0 and a negative number cannot reach `proc_listpgrppids`, and on Linux G is only compared and never becomes part of a path. For group 1 both readings answer as for any other group: by reading, `Ok(true)` while the first process of the system leads its group, which is the truth and misleads no caller. Group 1 was not probed, by the safety rule. D2 is right to leave the refusal of 1 with `send_signal`.
3. **Who is a member.** M1 to M8 agree with section 10.2 of 120 and end K-L8 for the wait (M5). F18 (a) is closed by cases 5 and 9, and (b) by B4 with unit cases 18 to 20 and case 10. On macOS an ended, uncollected process, the leader included, is listed and answers `ESRCH`, which is gone; it cannot be counted as a member. A live member cannot be classed gone: read, the list is taken under one lock together with the step that makes a new process visible, and measured, 10 334 642 descriptions and 413 378 lists of a process during 3 000 program replacements never failed and never missed it. `EPERM` as a member is right: the search for the process comes before the permission check, so `EPERM` means that the process has not ended. A `sudo` or set-user-id child therefore keeps the wrapper waiting, as 120 asks; on Linux its `stat` is readable by everyone unless `hidepid` is set, and then K5 holds.
4. **`Unsettled`.** A healthy busy group answers `Ok(true)`: the first member ends the call (B3), and a member that lives through the look is on the first list. `Unsettled` needs 16 rounds in a row that each find a newly gone process and no member, so it comes when the true answer is “no” or the group is a chain of very short processes. The rule ends: at most 16 lists, each id examined once. Measured with the designer’s binary: without a pause 0 misses and 0 unsettled in 53 765 and 51 613 looks with the second list, and none with one list either; with 100 µs after every list 20 misses in 246 and in 357 looks with one list and none in 6 709 and 5 404 with the second list; with 300 µs 21 of 33 and 20 of 49 against 0 of 175 and 0 of 113, with 57 and 54 unsettled. What 122 does on `Unsettled` is F12.
5. **Linux, by reading; nothing ran.** Read in `fs/proc/array.c` (v6.12): after the `)` the state is the first field, the process group the third and the number of threads the eighteenth, which are fields 3, 5 and 20; the group starts at -1 and the threads at 0 and are set only when the signal state can be locked; the state is `Z` for an ended process and `X` for one being removed. Read in `fs/proc/base.c`: the folder is walked in ascending order of the ids; a process that is gone gives `ENOENT` at the lookup and `ESRCH` at the open or the read; `hidepid=2` hides the entry and `hidepid=1` answers `EPERM` (F5). A first thread that has ended while others run shows `Z` with two threads or more; that is from knowledge of the kernel and not read again here. A process id namespace is handled by LX1. The cost is one small read per process of the machine and is paid by the wrapper during a stop, never by the daemon. The proof of section 10 is sound, and the case is narrow (F6). On A8 see F7.
6. **The Linux branch on a Mac.** No case runs on Linux only. Every unit test runs on both systems over text, over plain values or over a folder that the test builds, and the real `/proc` is behind the same acceptance cases 3 to 13 on the runner. Only the last few lines of `src/sys/linux.rs` cannot run on the Mac. Three cases can report “did not run”: 8, 11 and 12. On Linux two of them should fail (F2). No case needs `/bin/dash`; `sh` of the runner is `dash`, which the designer tried on macOS.
7. **`cfg(target_os)`.** Both branches stay under `src/sys/`. `procfs.rs` and the macOS helpers are compiled for the tests of the other system, and case 42 lints the Linux build on the Mac; the designer’s output shows the prototype clean for `x86_64-unknown-linux-gnu`. Other crates get one function and one error type whose variants exist on both systems, so their code compiles the same on both.
8. **The tests with real processes.** Every child waits on a pipe of the test or ends at once, the chain is bounded at 300 links, and nothing needs a signal. The three reruns passed in 1.47 to 1.49 seconds with no line “did not run” and no process left. No acceptance case passes on a duration; case 43 does (F11). Two waits lack the watchdog (F9). A stopped member without a real process is enough: both readings class every state but the ended ones as a member, so there is no branch of its own to exercise, and unit cases 23, 28 and 29 name the state. The three patterns of Y11 match the real build layout and nothing else of this worktree. The acceptance target needs no change of the harness or of a manifest: `pero-platform` and `tempfile` are dependencies of the acceptance crate, `wait_for` is exported, and Cargo finds the target by its folder.
9. **What 122 may rely on.** N1 to N12 are enough to design 122 from, with the additions of F7 and F12.
10. **Errors, budget, scope.** `ProcessGroupError` follows the “Errors” decision in every point. No dependency is added. Nothing runs in the daemon (C4). Nothing of containers or of the later waves is built. The task stays in its crate and fits one pull request. Frozen case 77 of 014 keeps passing with a `src/group.rs` that holds neither `unsafe_code` nor `target_os`. The count of case 14 holds today: `libc::kill` occurs once, in `src/sys/mod.rs`, and none of the six forbidden words occurs.
11. **The note on 014.** No merged code is wrong (F3). It is a correction of a note, P3, and needs no fix task.

## For the person

Nothing here waits for the person. A8 is for the design of 122 (F7); my word is to take the proposal. The assumptions A1 to A7 are recorded and none contradicts the concept.

## Unverified in this review

- Everything on Linux. Nothing ran there; what is said about it comes from the source of the kernel and from knowledge, as marked.
- Group 1, a process of another user in a group, and a sandbox (K7).
- The cost of C1. It was not measured again, because the machine was under load.
- The lint for the other system. The designer’s output was read; there is no product code to lint yet.
- The lock of Y5, which the designer did not try either.

## Scratch and processes

- `target/dr1-017/` holds the probe, its own target folder and the outputs. `cargo clean` removes it together with `target/design-017/`.
- The three reruns of the designer’s test binary each left one folder with a small `chain.sh` in the system temp directory: `/var/folders/mz/nygtq4y91z9c06h2r53k5rkr0000gp/T/proto-017-chain-66395`, `proto-017-chain-67796` and `proto-017-chain-69188`. With the designer’s thirteen there are sixteen. They can only be deleted with `rm` and stay in place for the person.
- At the end `pgrep -fl` printed nothing for each of `dr1probe`, `pero-dr1`, `design017`, `pero-017`, `cases-`, `chain.sh` and `platform_group_members`. No process of this review is left, and nothing was signalled at any time, from a probe or from the shell.
