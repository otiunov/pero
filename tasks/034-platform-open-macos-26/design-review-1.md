Verdict: approved

# 034-platform-open-macos-26: design review 1

Reviewed: `spec.md`, `test-cases.md`, `frozen-change.diff`, `notes.md` and the section `## 034-platform-open-macos-26` of `docs/open-questions.md`, at the head of the task branch, commit 74fac49, on main 76c2cb5.

No finding of the levels P0, P1 or P2 is open. Eight findings of the level P3 are listed for the backlog; none blocks. Three of them, 1, 2 and 8, concern what the main session does when the task is published, and can be taken into the words that it gives the publish session without a design round.

The review walked `open_regular` and its one product caller, read the log of the failed step of run 52986044610 (the copy that the main session saved), applied `frozen-change.diff` and the comment of section 6 in a scratch copy, and ran the changed target there on macOS 27 as designed and with six seeded faults. Nothing ran on macOS 26: no machine of the loop has it. What that leaves open is said under “Not run”.

## Findings

### P0, P1, P2

None.

### P3

1. **P3. A run that was cut off counts as a run that ran on any failure in its log.** `spec.md`, section 11, V2 point 5, with V4 and V7; `CLAUDE.md`, “Push once per task” and “Tests” (`check-macos` is a signal). When 034 is published before 139, `config_links` and `config_open` are red on its branch by V7, and Cargo runs them in front of `platform_open`, because the targets of the acceptance crate run in the order of their names. A run cut off between them “shows a failure”, so it is reported as a run that ran and is never started again, and V4 then has neither its condition nor one of the reasons it lists for “no run showed the target”. Resolved by wording the point “a failure of `platform_open`, or its `test result` line”; every other cut-off run showed nothing and is started again within the three starts.

2. **P3. V5 has no row for another test of the target, and its fourth row does not say whether the task is closed.** `spec.md`, section 11, V4 and V5; `CLAUDE.md`, “Merge”. A failure of one of the cases 1 to 23, 26, 58 or 59 on the runner fails V4 and has no row; they passed in run 52986044610, so such a failure would be news and should be a finding with its message, no merge. The row for a count of 0 merges and notes the board; it should say that the task is then closed with that note, as every merged task is, so that nobody keeps it open by the tenth row.

3. **P3. Before the runner, nothing runs an answer (d) through the judges of the two cases, the counts and the line.** `test-cases.md`, “What these two cases cannot do” and case 63 (“Reading is all that holds the index on a machine where the answer does not come”); `spec.md`, D6 and S4; `CLAUDE.md`, “Push once per task”: a task is pushed once, after it has passed everything locally. The system of the loop cannot be made to give the answer, but a scratch copy with a seeded `open_regular` gives it on any Mac in minutes. This review ran that (below, seed `link7`): with the diff as written the cases 24 and 25 pass and count (d) in the fourth place of the line of S8. That result holds for `frozen-change.diff` applied unchanged. Resolved by a case of kind C for the integration tester, to be run when the author departed from the diff in an added line: in a scratch copy under `target/`, a function that answers `Io` with the path as given and a numbered error of the kind `InvalidInput` for a followed link, one call in seven; the two cases pass on macOS with a count of (d) above 0.

4. **P3. Three amended texts name a release that a later run can prove wrong.** `spec.md`, 9.1 (b) and (g) (“and never on macOS 27”) and 9.2 (g) (“not on macOS 27”), against D9 (“No text names a release that a later run could prove wrong”) and P4, which expects that a count above 0 on another system may be reported; `CLAUDE.md`, “Tests”: the amended texts are the specification that the frozen cases are written from. The comment of section 6 has the wording that holds, “on one release of macOS and not on the next”; or the texts say “not in the runs of the loop on macOS 27 until the design of 034”.

5. **P3. 9.1 (d) keeps “a correct function cannot fail these cases, on any machine and under any load”.** `spec.md`, 9.1 (d), against 3.3 (“Whether that system gives other answers in these cases” is unknown) and the fifth row of V5; `CLAUDE.md`, “Tests”, as in finding 4. Two runs have shown the sentence wrong, and the amendment repeats it with one answer more while section 11 plans for the next. The rule that the sentence carries, that a failure which names an answer is a finding and is never run again, stands without the promise; “no other answer is known” says what is true.

6. **P3. The row of case 44 in `tasks/135-config-secrets-open/test-cases.md` is not amended.** `spec.md`, 9.2, against S3 and the change swapped-6 of section 7; `CLAUDE.md`, “Tests”, as in finding 4. The row ends “so the third answer of the cases 24 and 25 is not allowed (case of 026)”, while the frozen comment of the case and 9.2 (c) and (h) will say that neither the third nor the fourth is. One more amendment, or a word in 9.2 (a) that the row is a record of 026.

7. **P3. “A named refusal” holds for the function, not for a read inside G3 of 136.** `spec.md`, section 5 (the row on the decision), 3.6, section 15 point 5, and the last entry of the section in `docs/open-questions.md`; `CLAUDE.md`, “Source of truth”: a recorded assumption contradicts nothing that is decided. `tasks/136-config-open/spec.md`, G3, which carries the decision of the person: a read gives the file of the old target or of the new one, “or the refusal that the same read gives for that target when nothing moves”. `Invalid argument (os error 22)` is the refusal of neither target at rest, so for a read of `pero-config` inside G3 it is none of the three answers; that is why 139 takes the two cases of `config_open` that ended so as a fault and changes no frozen line. Nothing that this design builds rests on the wider reading (ruling 2), so only the words are at stake: the point for the person and the entry should say “for `open_regular`, and for a layout outside G3”.

8. **P3. The line of case 3 of `config_link_premise` is not read before the push.** `spec.md`, 3.3 (the fourth unknown), 3.4 and V1; `CLAUDE.md`, “Push once per task”; `tasks/139-config-links-macos-26/spec.md`, Q3 (in the worktree of 139). The failing run stopped case 24 at its 11th call and case 25 at its 868th, so what that system answers behind the first (d) is not known. When 139 is published first, its run on the runner counts, for a question that the system answers through a link under replacement, `InvalidInput`, `NotFound` and “anything else” in 800 000 calls. A count above 0 in one of the last two predicts the fifth row of V5 before the one push of 034 is spent. It is another layout (a link above the last part, a question and not an open), so it predicts and does not decide. Resolved by one point in V1: when such a run exists, the main session reads that line first.

## Rulings on the eight points

### 1. The cause

Sound, with its limits said where they are.

- `open_regular` builds `OpenError::Io` in two places and no third: after an open that failed, when the one question about the path failed or named a regular file, with the error of the open (P1 of 3.1); and when the question to the opened handle failed (P2). The reader of the swap puts an error of reading the bytes into the answer `File`, not into an `Io`, so the `Io` of the two failures is the function’s.
- The source has a number, so the system made it. Checked in the sources of the pinned toolchain: the errors that `std` makes itself for a path with a NUL byte and for a wrong set of open options have the kind `InvalidInput` and no number, the function always sets `read(true)`, and `std` gives the kind `InvalidInput` to the one number `EINVAL`.
- P1 is the only way that reads as possible, for both cases. P2 would be the system refusing to describe an open handle of a regular file or a pipe that nobody changes; ruled out by reading, as the specification says, not by a run. In case 24 every such open becomes the `Io`, because both links lead to regular files; in case 25 the question meets the pipe about half of the time and the call is then the allowed answer (b), which explains 11 calls against 868 and makes the count of (d) there a lower bound. The remedy does not depend on P1 against P2: the widening allows the shape that was seen, whichever of the two made it.
- The table of 3.5 agrees with the code and with the log: `Follow` with a link replaced by a link at the last part, seen; `Follow` on the file itself, 40 000 calls of case 44 without it; `Refuse` on a file and a link in turn, 182 540 calls of case 43 without it; a replaced link above the last part, read and not staged.
- **The 182 540 calls are not enough by themselves** to say what a product caller can meet. They are one run on one runner, and they cover one layout, the last part of the path, which is the one that G5 of 136 names. They say nothing of a replaced link above the last part, where by the reading either mode can get the answer. What the product caller can meet rests on three things together: the reading (an open that refuses a link reads no text of it); a walked path that holds no link; and the run of 139 on the runner, which is the first measurement of the second. The specification claims no more than that (3.5, 3.6, section 12 point 2).

### 2. Remedy (a) against the decision of 2026-12-30

**The widened answer concerns only a mode that no product code calls.** `LastLink::Follow` has no product caller; the only product caller, `open_step` of `pero-config`, calls with `Refuse` on a walked path. Remedy (a) does not make main green by widening a test over a fault of the product.

A real fault does stand in merged code, and it is not this task’s: on main the walk of 136 reads a failed question for the text of a link as “no link” (136 X3), so a replaced link can stay in the walked path, the system follows it in the open, and a read of a secrets file or of a workflow file inside G3 can end as `SecretsError::Read` or `WorkflowFileError::Read` with `Invalid argument (os error 22)` and no second attempt. That contradicts G3 of 136. It is in the crate `pero-config`, it is the subject of 139, whose design is approved, and 034 neither closes nor worsens it. 034 must not close it and needs no new task for it. V6 says rightly that main is green on macOS only with both tasks.

After 139 the answer can reach `open_step` only through the first known limit of section 14 of 136: a part of the walked path that was a folder when the walk asked, gives way to a link, and that link is replaced again within the one read. 136 excludes that layout from G3. There the read is a typed error that names the file, with no second attempt; whether the walk opens again is A2 of 028 and the move of 138. So **(a) leaves no P1 against 136 that this task has to close or name**.

Is the answer “a named refusal”? For the function, yes, in the sense of 135 and 026: nothing is handed out, the error is typed and names the path. For a read inside G3 it would not be one of the three answers (finding 7). The design builds nothing on the wider reading.

### 3. The frozen change

`git apply --check` passes on the worktree; the diff adds 141 lines and removes 15 (`main.rs` 8 and 4, `support/swap.rs` 4 and 2, `swapped.rs` 129 and 9), and every line number of the table of section 7 agrees with the files at the head. Every line was read.

- **(d) is as narrow as the rules of the target allow.** Only the judges of the cases 24 and 25 call `invalid_on_macos`, each in its last branch, with the index 3; it answers only where `Platform::current()` is `Macos`, only for `Io`, only for the path `t/p` byte for byte (`same_path`, so `t/p/` is another path), only for the kind `InvalidInput` with a number. A narrower judge would need the release of macOS, which the acceptance crate cannot ask, or a bound on the share of (d), which would make a case depend on the load.
- **No number in a test is right.** T7 of 135 has a test compare the path and the kind; case 18 of 135 learns its number from the system. Since `std` gives the kind `InvalidInput` to `EINVAL` alone, “the kind and a number” is the same set of answers as “the number 22”, without the number.
- **Seeded faults** (table below). A function that answers so *always* fails 25 of 31 tests; the cases 24 and 25 then fail by their floors, which need (a) and (b) once each, after the 60 seconds of the watchdog. A function that answers so *for a regular file that is never replaced* fails case 44 at its fourth call and six cases without a swap. *On Linux* the judge answers `None`, by reading and by case 61, which the designer’s run on ext4 shows passed. The three near shapes (no number, another number, another path) fail both cases within seven calls.
- **What can pass now that failed before:** on macOS only, a function that would itself make a numbered `EINVAL`, now and then, for a followed link at the last part. Seed `link7` shows it passes the two cases. The specification names this (section 14). It is held from the other side: `src/open.rs` may hold no choice by system (frozen case 26), so the same code runs on Linux, where the cases stay strict and the check of every pull request runs them; case 44 is strict on both systems; and nothing in the function reads or makes an error number (E2 of 135). Accepted.
- **Case 61 tests `invalid_on_macos` honestly**: built answers, the two numbers learned from the system, the six near shapes, both systems. It takes its expectation from the same `Platform::current()` as the judge, as its twin, case 58, does; the acceptance crate has no other way to know the system (S7). It does not test that the judges call the function with the index 3 nor that the fourth text is the right one; that is reading case 63, and finding 3.

### 4. The 24 amendments

A program of this review counted every old text and every anchor of section 9 in its file at the head: 8 in the specification of 135, 9 in its test cases, 4 in the specification of 026 and 3 in its test cases, each exactly once. With all of them applied in memory, each new text stands once. Two things an applier must know, both said in the specification: in 9.1 (b) the old sentence is kept behind the new ones, and in 9.1 (g) the anchor is followed on its line by the marks of 026 and 136, behind which the new point goes.

The new texts agree with 135 and 026 and with the log: the 11th and the 868th call, the 182 540 and the 40 000 calls, the run number. The sentence of 9.1 (g) on the two reads of `pero-config` holds in both orders of merge, because it ends “only where the system still follows a link for it”, which is the fault of main. Three points of wording are the findings 4, 5 and 6. Nothing else is promised that does not hold.

### 5. No unit case

Acceptable under remedy (a), and a seam is not warranted. The function has no branch on the kind or the number of an error, so a stand-in that answers `InvalidInput` would run the same lines as the cases 20 to 23 of 135 run with three other errors; a seam would change the shape that 135 binds (R3 to R5) to test nothing new. A seam would be owed under remedy (b), which adds a loop.

What holds the comment and the mapping before the runner: the cases 20 to 23 (an error of the open is passed on with the path as given); the frozen case 26 (no `unsafe`, no `target_os`, no `libc::` in the file, in a comment either); the frozen case 25 of `platform_mode` (the ten lines of the third limit stand); reading case 64 (only the three places of section 6 changed); and `cargo doc` with warnings as errors for the link to `LastLink`. All of these passed in the scratch copy of this review. The new text of the comment itself is held by reading only, as the texts of 026 were.

### 6. Verification and the order with 139

Section 11 can be carried out as written, and it agrees with `CLAUDE.md`: `check-macos` gates nothing, so a merge condition of “the Linux check is green and one run that ran shows `platform_open` with 31 passed” is stricter than the process asks, and a red `config_links` or `config_open` in that run, while 139 is not merged, rightly holds nothing.

- **One run at a time** is held three times: V2 point 2 (no start while a run is not completed, no start between 10:30 and 12:00 UTC), V7 (the main session starts no run between a push and its publish report), and “Publish one task at a time” of `CLAUDE.md`. The session cancels and reruns nothing.
- **What the second of the two publishes must show:** its branch holds both fixes, so all three targets are expected to pass. For 034 as the second, V4 still asks only for `platform_open`; a failure of a target of 139 there is a finding for the merged 139 and a top-priority fix task of its own, not a reason to hold 034. V6 is the statement that counts for the red main: a run on main that passes as a whole.
- **What follows each outcome** is the table of V5; its two gaps are the findings 1 and 2.
- **“(d) came 0 times on the runner”** is a pass for the merge: the target is green there, and where the answer does not come the widened cases allow nothing that they did not allow before. It is not a showing of the fix. In the failing run the answer came at the 11th and at the 868th call, so 0 in 80 000 calls on the same system would itself be news: the label has moved to another image, or the answer depends on the host. The row says the right thing (merge, note the board, read the next nightly runs); the release that V3 reports tells which of the two it was.

### 7. What 028 takes

The correction of 028 is right. Its M18 says of `platform_open` “with no walk and no link on the path: its cases 24 and 25, in which a name is replaced by a rename, a regular file by a regular file and a regular file by a named pipe”, and its D18 and H7 build on that. The frozen cases stage something else: in both, the name `t/p` is a symbolic link that is replaced by another symbolic link, to two files in case 24 and to a pipe and a file in case 25, and the reader calls with `Follow`. The case in which the name is the file itself, case 44, met no such answer in 40 000 calls of the same run.

028 takes from 034: the interface unchanged, no new variant of `OpenError`; that the answer was seen only for a followed link at the last part, so its A2, the second open around `open_regular` with `Refuse` on a walked path, guards a layout that is expected by reading only, and its texts should say so; lines 175 to 187 of the comment untouched, with the fourth limit below them; the target at 31 tests; and that its V4, which calls `platform_open` red on the runner “by `open_regular`”, holds only until 034 is merged. Section 12 says all of this.

### 8. The points for the person

None needs a decision before development.

1. *The remedy.* (a) can go ahead: it is a comment, a widening of two cases and texts, and neither (b) nor (c) is harder to take afterwards, since (b) contains (a) and (c) removes the two cases.
2. *`LastLink::Follow`.* With 028, later.
3. *Which releases of macOS Pero supports.* Not before development, but it has a date: when GitHub moves `macos-latest` to macOS 27, nothing in the loop runs macOS 26 any more, and the label should then name the release if Pero must run on it.
4. *The starts of `check-macos`.* At the prompt, when the task is published.
5. *“A named refusal”.* No decision is needed for this task (ruling 2); the wording is finding 7.

## Recommendation among the three remedies

**(a) now.** It is the smallest change that is true to what was seen: the system refused one call, the function passed the refusal on as its specification says, and the frozen expectation was wrong for that system, as it was for Linux in 026. No product code calls the mode that is widened, and the fault of the product on main is closed by 139.

**Not (b).** A second open inside the function is built against a cause that nobody here can reproduce; `EINVAL` has other causes that the function cannot tell from this one; it breaks “one open” (O8 of 135) and needs a seam; it does not exclude the refusal, so the widening of (a) is needed all the same; and 028 already opens again around the function, which would then be sixteen times sixteen.

**(c) as a decision of its own, with 028 and 138, not as this fix.** For it: the mode has no product caller, both widened answers of the target exist only for it, and without it the target would have no widened case and the function one argument less. Against it now: it changes a merged interface and, by the designer’s count, 67 lines of seven frozen files in a fix for a red main, and it does not remove the limit, which stays for `Refuse` through a replaced link above the last part. This review did not count those lines.

## What was run

A scratch copy of the head, made with `git archive`, in `target/dr1-034/ws/` of the worktree; `frozen-change.diff` applied with `patch -p1`, the comment of section 6 applied by hand. macOS 27.3 on arm64, an ordinary user, rustc 1.101.0. Every run is `cargo test --locked --offline -p pero-acceptance --test platform_open -- --nocapture`.

| State | Result | Case 24 | Case 25 | Other |
| --- | --- | --- | --- | --- |
| As designed, run 1 | 31 passed, 2.76 s | 40 000 calls, 7 345 moves, (c) 0, (d) 0 | 40 000 calls, 7 307 moves, 0 and 0 | Case 43: 417 024 calls. Case 44: 40 000 calls |
| As designed, run 2 | 31 passed, 2.95 s | 40 000 calls, 7 714 moves, 0 and 0 | 40 000 calls, 7 774 moves, 0 and 0 | Case 43: 410 785 calls. Case 44: 40 000 calls |

The seeded faults are a function at the head of `open_regular`, in the scratch copy only and removed again, chosen by an environment variable:

| Seed | What the function does wrong | Result | Cases 24 and 25 | Other |
| --- | --- | --- | --- | --- |
| `link7` | A numbered `EINVAL` with the path as given, for a followed link at the last part, one call in seven | 30 passed, 1 failed | **Pass**, with (d) 5 834 and 5 594 times in the fourth place of the line | The cases 43 and 44 pass. Case 16 failed, met by a seventh call |
| `link7made` | The same, the error made with `io::Error::new`, so without a number | 29 passed, 2 failed | Fail at the calls 3 and 4, each naming the answer | |
| `link7missing` | The same, with the number of a missing entry | 29 passed, 2 failed | Fail at the calls 3 and 7 | |
| `link7path` | The same as `link7`, with the path `t/p/` | 29 passed, 2 failed | Fail at the calls 3 and 4 | |
| `follow7` | A numbered `EINVAL` for every seventh call with `Follow`, whatever the entry | 24 passed, 7 failed | Pass, with (d) 5 821 and 5 606 times | Case 44 fails at call 4; the cases 4, 5, 7, 10, 16 and 21 fail |
| `always` | A numbered `EINVAL` for every call | 6 passed, 25 failed, 60 s | Fail by the watchdog: every call is (d), end condition 3 is not met | The cases 43 and 44 fail at call 1. Passed: 1, 2, 26, 58, 59, 61 |

On the designed state, with the seed removed and the file compared with the head (only the three places of section 6 differ):

- `cargo fmt --all -- --check`: exit 0.
- `cargo test --locked --offline -p pero-acceptance --test platform_mode case_25`: 1 passed.
- `cargo clippy --locked --offline -p pero-acceptance --test platform_open -- -D warnings`: exit 0.
- `RUSTDOCFLAGS="-D warnings" cargo doc --locked --offline -p pero-platform --no-deps`: exit 0.

Read, not run: `crates/pero-platform/src/open.rs` and `sys/mod.rs`; `crates/pero-config/src/links.rs` (the walk, the look, `open_step` and the two attempts); the frozen target `platform_open` in full and case 25 of `platform_mode`; the specifications and test cases of 135 and 026 where the amendments touch them, and section 5 and section 14 of 136; in the worktree of 139 its specification and its design review 2, in the worktree of 028 the statements M18, D18, H7, A2 and V4; the designer’s output of the run on Linux in `target/design1-034/`; and in the sources of the pinned toolchain the mapping of error numbers to kinds and the errors that `std` makes itself.

## Not run

- Nothing on macOS 26. Whether the widened cases pass there, how often (d) comes and whether another answer comes behind it is first known from the run of section 11.
- Nothing on Linux by this review. The Linux branch of the judge is an early return that case 61 asserts, and the designer’s run on ext4 (31 passed, (c) 8 and 5 times, (d) 0) was read. No ruling needed a container.
- `scripts/check.sh`, the tests of the workspace, the lint for the Linux target, and the 20 runs in a row of case 66.
- The sources of macOS were not read again; the reading of 139 (its F5) is taken as it stands.
- The 24 amendments were counted and applied in memory, not written to the four files.

## Leftovers

Nothing of these can be removed without `rm`; the build output of the scratch copy was cleared with `cargo clean` (10 826 files, 1.4 GiB). All of it is ignored by git and goes with the worktree:

- `target/dr1-034/` in the worktree: `ws.tar`, the scratch copy `ws/` with the diff and the comment applied, `check9.py`, and eleven output files of the runs.

No container was started, so nothing was left on a volume.

`ls -d ~/.pero` at the start and at the end of the session: no such folder, both times.
