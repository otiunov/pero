Verdict: approved

# 017-platform-group-members: design review 2

Reviewed: `spec.md`, `test-cases.md`, `notes.md` and the section `## 017-platform-group-members` of `docs/open-questions.md` at commit 7cd3512, as the difference to 038852e and as they now stand, against design review 1, `docs/concept.md`, `CLAUDE.md`, 120 (section 6 and section 10.2) and 014 (its rules L1 to L6 and its frozen case 77).

Both P2 findings of review 1 are closed, and so are its twelve P3 findings. No P0, P1 or P2 finding is open. Three new P3 findings follow (F15 to F17); one of them touches an acceptance case, and it says how the acceptance test author takes it up.

What was run for this review, all of it without a signal:

- A model of the rule of the look, `target/dr2-017/sim/sim.py`: pure computation that starts no process and reads nothing of the system. A random world of processes that start, end and are collected is interleaved with the steps of one look, 200 000 looks per line, for three rules: one list, the rule of iteration 1, and the rule of iteration 2. The numbers are in “The changed rule” below; the output is `target/dr2-017/out/sim-200000.txt`.
- The designer’s test target `rule` (read first; scripted lists only), once: 12 passed.
- The designer’s test target `cases` (read first: it names no signal and calls only the reading functions of the prototype), twice: 13 passed each time, in 2.65 and 2.80 seconds, with no line “did not run”. The paused look in those two runs: one list missed a member in 207 of 539 and 215 of 552 looks, the rule in 0 of 200 and 0 of 238. `pgrep -fl pero-017` printed nothing after each run.
- Two files of the kernel were read at v6.12, `fs/exec.c` and `kernel/exit.c`, for K8 and for case 11 (F17).

Not run: the modes `measure`, `timing` and `join` of the prototype, and anything on Linux.

## The findings of review 1

- **F1 (P2): closed.** Y9 forbids every signal, by any means, in every session of this task, and names `send_signal`, `libc::kill`, `killpg`, `raise`, `Child::kill`, commands and signal 0. The opening of section 6 says that this task is stricter than X8 of 120 and that the stricter rule holds. D13, Y1, A7, the note under the macOS table, section 7 and the safety summary of `test-cases.md` agree with it. Searched: no sentence of `spec.md` or `test-cases.md` lets a session signal. In `notes.md` one place of the record of iteration 1 is unmarked (F15, P3). The saved outputs agree with the designer’s report: no output of `measure`, `timing` or `join` is newer than iteration 1, and the release binary was not rebuilt.
- **F2 (P2): closed.** Case 8 fails on both systems without `ps`. Case 11 on Linux fails in all four situations and never reports; `try_wait()` must be `Ok(None)` on both systems, and a status is a failure, so the contradiction is gone. `report` is left at three places: case 12 on both systems, and twice in case 11 on macOS before its witness. Section 7, section 9, section 13 and cases 36, 44 and 46 follow. No acceptance case can pass on Linux without having asserted its look, except case 12 when the system refuses the join, which leaves nothing to check and is seen in the log (case 46).
- **F3 (P3): closed.** MA3, K1, the note for the developer and the note on 014 name `arg` 0 as the cause.
- **F4 (P3): closed.** The last row of MA3 is total; unit case 29 has rows (g) to (j).
- **F5 (P3): closed.** LX3 names the kinds and both error numbers; cases 25 (d) and 39 follow.
- **F6 (P3): closed.** N6 names the timing, the second condition and where a lower id is ordinary; section 13 no longer rests the case on the order.
- **F7 (P3): closed.** A8 is handed to the design of 122 in `docs/open-questions.md`; the proposal has its second part for macOS.
- **F8 (P3): closed.** Case 10 asks for the comment and keeps the assertion.
- **F9 (P3): closed.** `lines`, `next_line` and `over` in the conventions; `ended` before every `Child::wait`; Y7 states both.
- **F10 (P3): closed.** The deciding code has files of its own (`src/sys/group_proc.rs`, `src/sys/group_list.rs`, R5), Y8 says exactly what a mutation run may change, and case 14 checks the two files. Frozen case 77 of 014 allows more files under `src/sys/` (read).
- **F11 (P3): closed.** Case 43 writes the times down as information.
- **F12 (P3): closed.** N1 and N8 have both additions.
- **F13 (P3): closed.** W2, section 9 and case 38 widen L2 for the one block; R3 ties the number 5 to `libc::SZOMB`, and the designer’s lint run of such an assertion exits with 0 (read).
- **F14 (P3, optional): adopted.** Checked again as a new design in the next section.

## The changed rule of the look (B1 to B8)

Read as a new design, and held against the prototype (`target/design-017/proto/src/settle.rs`), which implements exactly B1 to B5.

- **It ends.** A round is one list and at most one examination per listed id, and there are at most 16 rounds.
- **It differs from the rule of iteration 1 in one way only.** An id asks for another list exactly when it is gone at its first examination, and under the old rule every examination was a first one, so both rules go on to another list in the same rounds. The new rule adds examinations of ids that were gone before. Such an examination can end the call with `Ok(true)`, which is then true, can move the id to “outside”, or can change nothing. So every “no” of the new rule is a “no” that the old rule gives for the same lists and the same first examinations, and the reasoning of section 10 (b) carries over; I went through it again with B4 as it stands. One step of it is worded too narrowly (F17).
- **`Unsettled` means what N12 says.** It needs 16 rounds that each find a process gone for the first time; that is unchanged. G6, D9, A4 and the `look` helper of the test cases agree.
- **No member is missed that the old rule saw, and an ended, uncollected leader is not counted.** The second examination uses the same classification as the first: `ESRCH` on macOS, `Z` with one thread on Linux. Cases 4, 9, 18 and 28 (b) hold it.
- **Cost.** One more read per ended, uncollected process of G per round, which C2 says. On macOS every listed id is examined in every round, which makes N5 stronger: every id of the last list was examined after that list.
- **The unit cases.** I derived the lists and the order of the examinations of cases 18 to 21 and 48 to 50 from B1 to B5 by hand; they agree with `test-cases.md` and with the designer’s 12 scripted checks.

The model, 200 000 looks per line, “wrong” meaning the answer “no” while a member was alive when the last list was complete:

| Model | One list | Rule of iteration 1 | Rule of iteration 2 |
| --- | --- | --- | --- |
| The list is one snapshot (macOS), ids rising | 26 231 wrong | 0 | 0 |
| The same, a child may get a lower id | 26 217 | 0 | 0 |
| The list is an ascending pass (Linux), ids rising | 30 479 | 0 | 0 |
| The same, a child may get a lower id | not run | 50, all with the shape of N6 | 59, all with the shape of N6 |
| Snapshot, and a live member is shown as gone at one examination in 20 (K8) | not run | 1 310 | 296 |
| Ascending pass, the same | not run | 491 | 102 |

“The shape of N6” is checked by the model itself: a process started a child after the pass had passed the place of the child, and was collected before the pass reached its own place. The last two rows show what F14 bought, and what is left there is what K8 names: gone at two examinations in a row, or wrongly gone and then really ended after starting a child. The model has small worlds, at most 14 processes. It does not give an id out twice, lets no process join or leave the group, and never reaches the bound of 16; the scripted cases cover the bound.

## The risk of case 11 on Linux

The designer names it rightly: the helper has run on macOS only, and on Linux the case must not skip. I judge it acceptable to freeze the case as it is, and give the rest the level P3 (F16).

- The other choice is a case that passes without having run, which hides the one real check of M5 on the only system where K-L8 exists. A red check is the better failure.
- What the helper relies on is documented behaviour of the C library: when the first thread calls `pthread_exit`, the other threads go on. Read in `kernel/exit.c` at v6.12: a first thread that has ended is not handed to its parent while another thread lives, and a thread leaves the count of threads only when it is released, so such a program shows two threads. That the `python3` of the runner takes this path was not run.
- A red check from the helper can be told from a red check from the product (case 46), and its repair is named in three places: a change of the case through specification review, never a skip.
- What is missing is information. The red check cannot be reproduced on the machine of this loop, and each further run on the runner is one more push that the person approves. So the first red run should say why (F16).

## New findings

### F15 (P3). The record of iteration 1 in `notes.md` still shows the modes that signal without a mark

Where: `notes.md`, “The prototype” of iteration 1: the sentence “It kept the safety rules of the task”, the run command with `<mode>`, and the line that lists the ten modes. Rule: Y9 of the specification.

Y9 and the section of iteration 2 name `measure`, `timing` and `join` and say that nobody runs them, so no rule is open. But a session that copies the command from the place where it stands finds no warning there, and the sentence above it is the one that iteration 2 corrects further down. Resolve: one mark at that list that points to Y9. Stronger: take the three modes out of the scratch crate, so that the binary under `target/design-017/` cannot signal. No test case is touched.

### F16 (P3). A red Linux check from the helper of case 11 would not say why

Where: test case 11 (“its standard error on `/dev/null`”; the messages of its failures), case 46, `spec.md` section 7 and section 13, last two rows. Rule: CLAUDE.md, “Push once per task”: every further run on the runner is one more push.

If the helper ends without its line `ready` on Linux, the message says so and no more: the reason was written by `python3` to its standard error, which the case discards. If the witness never shows `Z`, the watchdog of `wait_for` gives only its fixed text. Either way a second red run would be needed to learn the cause.

The acceptance test author takes this up on the word of the review, in four points. Nothing of what the case asserts changes.

1. The standard error of the helper of case 11 goes to a file in a `tempfile::tempdir()` of the case, and not to `/dev/null`. A file is no pipe, so nothing can wait on it (Y4, Y5).
2. Every failure of case 11 before the look appends the content of that file to its message, and the exit status where there is one.
3. While the Linux witness waits, its probe prints the content of `stat` with a print macro whenever the content changes. The harness shows such output only for a failing test (measured by the designer), so a failure on the watchdog shows what the system showed.
4. The message of the assertion (a) does not begin with `case 11`, for example `the look of case 11`, because case 46 tells the two kinds of red apart by that beginning.

### F17 (P3). Small inaccuracies

None changes a behaviour or a test.

- Section 10 (b): “Either P too was started during that read … or P existed before the read began and was collected before the read reached its place.” A third kind is left out: P was started during the read, before the read reached its place, and was collected before the read got there. The conclusion holds for it too, but the process with the shape of N6 is then some process of the chain and not always the first one, A. The model above checks the conclusion in this general form.
- Section 7: “On Linux, where the check runs, this has no exception” is followed by the paragraph that lets case 12 report on both systems. Meant is: for cases 8 and 11.
- C1: the second number, 39 to 42 microseconds for the ended, held leader, was measured with the rule of iteration 1. The rule now describes the leader twice. The difference is one call; the number cannot be taken again, because the mode `timing` signals.
- Section 8, the row of `src/sys/mod.rs`: “two safe functions … Nothing else”. LX1 asks for a check once in a call, before the first list, and the rule of the look knows no system (R1), so the check needs a third entry or a state in the list function. The row should say which.
- K8, and the fourth row of section 13, say “from the reviewer’s memory”. It is now read at v6.12: `fs/exec.c` moves the ids to the thread that replaces the program, marks the old first thread as dead and releases it after the lock is dropped; `kernel/exit.c` clears its signal state at the release; `fs/proc/array.c` leaves the group at -1 when that state cannot be locked (review 1). Not read: which thread the reader of `stat` holds at that instant. Nothing of it was run.

## The points the main session asked about

1. **F1 and F2 are closed.** No sentence of the specification or of the test cases lets a session send a signal; for `notes.md` see F15. No case passes on Linux without having run, with the one stated exception of case 12.
2. **The changed rule is sound**: it ends, `Unsettled` keeps its meaning, the proof holds with the exclusions it names, no member is missed that was seen before, and an ended, uncollected leader is not counted. See the section above.
3. **The risk of case 11 is acceptable; what is left is P3** (F16).
4. **Each P3 of review 1 is closed**, one line each above. New: F15, F16 and F17, all P3.

## Unverified in this review

- Everything on Linux, as before. Nothing ran there.
- That the image of the runner has `python3` with `ctypes` and `ps`, and that the helper of case 11 behaves there as on macOS.
- The lint for the other system and `scripts/check.sh`: there is no product code yet.
- The cost of C1 and C2, which were not measured again.

## Scratch and processes

- `target/dr2-017/` holds the model, the saved differences and the outputs; `target/dr1-017/` is as review 1 left it. `cargo clean` in the worktree removes both, together with `target/design-017/`.
- The two runs of the designer’s test target each left one folder with a small `chain.sh` and `paused.sh` in the system temp directory: `/var/folders/mz/nygtq4y91z9c06h2r53k5rkr0000gp/T/proto-017-chain-16601` and `proto-017-chain-18640`. There are now 23 such folders: 13 from design iteration 1, 3 from review 1, 5 from design iteration 2 and these 2. They can only be deleted with `rm` and stay in place for the person.
- At the end `pgrep -fl` printed nothing for each of `dr1probe`, `design017`, `pero-017`, `cases-`, `rule-`, `chain.sh`, `paused.sh`, `sim.py` and `platform_group_members`. No process of this review is left, and nothing was signalled at any time, from a program or from the shell.
