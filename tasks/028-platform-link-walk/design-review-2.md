Verdict: approved

# Design review 2 of 028-platform-link-walk

Reviewed: design 2, commit `e0700c9`: `tasks/028-platform-link-walk/spec.md`, `test-cases.md`, `notes.md` (“Design 2”), the section `## 028-platform-link-walk` of `docs/open-questions.md`, and the probe record of iteration 2 in `tasks/028-platform-link-walk/probe/` (`src/`, `run2/`, `prototype2/`, `out2/`). Read against design review 1, the concept, `CLAUDE.md`, the design and design review 2 of 139, the design of 034 (its commit `74fac49`), the frozen source of the target `platform_open`, and the saved log of the run 52986044610 of `check-macos` on main `76c2cb5`.

No P0, P1 or P2 finding is open. F1, F2 and F3 of design review 1 are closed. Seven new findings, F17 to F23, all P3.

**What the approval covers.** The design as it stands: the hold of macOS through `freadlink`, on the floor macOS 13 (D20, A4; section 15, point 3: “Until you answer, the design stands on the floor”). It holds with the step for `nosymfollow` and without it. It does **not** cover Appendix A as a text to build from: by my runs the appendix does not keep what it says it keeps (F22). If the person chooses “no floor”, that choice costs one specification review before anybody builds it.

## The findings of design review 1

| Finding | Level | State | Where it is answered, and what I checked |
| --- | --- | --- | --- |
| F1 | P1 | Closed | W3 and W5: whether an entry is a link is asked with `std::fs::symlink_metadata`, and the walk never calls `std::fs::read_link`; “no failed question is ever read as no link”. W6, L1 and A2 with D18: `InvalidInput` is no answer, asked again in place at most 16 times, then the attempt is out of date; a hold that gave nothing is a new open by the name. S1 to S6 name what the walk needs of the system; unit cases 85 to 88 ask it on the machine that runs the tests, and unit case 89 holds the three loops by built answers. V1 to V5 make one run of `check-macos` on the pushed branch a condition of the merge. Section 2 has the table of systems. Every ruling that design review 2 of 139 made for 028 is taken. The probe has the walk of section 5 (`src/main.rs`, the reader `new2-open`), and I ran it: below |
| F2 | P2 | Closed, either way | T7: the switch `PERO_TEST_NOSYMFOLLOW`, under which acceptance case 14 and part (b) of unit case 54 must run and may not write `did not run`; part (a) of unit case 54 compares bits that are set, on `/proc/self`; case 80 has one row for each way; section 12, point 1, has the step. Without the step the gap is recorded in section 16, A11, case 80, a board row and the note for 232 and 302. Below, “Either way” |
| F3 | P2 | Closed | Section 6, “macOS before 13”, describes the failure that the built binary has (it starts, and dies with signal 11 at its first hold); A4 says that the floor is real only with the deployment target; section 12, point 2, names the task that 300 waits for; Appendix A is the other way (F22 on its state) |
| F4 | P3 | Taken | Section 14, D9, section 15, point 6, with the numbers; M23. Stays a point for the person |
| F5 | P3 | Open, as a stated limit | L4, step 2, has the two link counts. A hard link still gives a third file on Linux. Below, “F5” |
| F6 to F10 | P3 | Taken | H3a and N5; L1, end 2, and H7; N4, G1 point 11 and the note for 232 and 302; section 14; unit cases 44, 47 and 51, acceptance case 15 and reading 60 |
| F11 | P3 | Taken | Section 15, point 1, names the rest beyond the fortieth link. Stays a point for the person and for the design of 033 |
| F12 to F15 | P3 | Taken | The notes for 125 and 225 start with the premise and the limits; the paced swapper ends by the flag; case 72 is a condition of publishing (section 12, point 3); the sentence of section 8 promises nothing by itself |
| F16 | P3 | No change was asked | The record is now 712 KB, holds no path of a machine and no account name (searched), and lies outside the workspace |

## Findings

- **F17 (P3). The opening paragraph, M18, D18, the paragraph in front of S1, A2, H7, T6 (its second row), T9 (the row of case 88: “as in case 24 of `platform_open`”), V4, section 14 (“macOS 26”), A12, the row “macOS 26” of section 2; `notes.md`, “Design 2”; A12 in `docs/open-questions.md`. `CLAUDE.md`, “Source of truth” (what is not known is recorded as it is); 034, `spec.md`, section 12, point 2.** These places say that on the runner `open_regular` answered `InvalidInput` for “a regular file whose name is being replaced”, “a regular file by a regular file and a regular file by a named pipe”, “with no walk and no link on the path”. The frozen source says otherwise: in `tests/acceptance/tests/platform_open/swapped.rs` case 24 is `last_link: F` with `Entry::Link(y)` and `Entry::Link(x)`, case 25 is `last_link: F` with `Entry::Link(q)` and `Entry::Link(x)`, and `F` is `LastLink::Follow` (`support.rs`). What failed is the system following a link that is being replaced by a link (139 B2), a call that this walk never makes (W5; A2 calls with `LastLink::Refuse` and a path without a link). The same log has the calls that the walk does make: `platform_open: case 43: 2 of 2 rounds passed; the numbers of the reader: 182540 calls returned, 4045 moves, 3719 times (a) Ok(0640, me, 20) whose file gives twenty bytes y: the name was the file, 178312 times (b) NotRegular(Link) with the path t/p: the name was the link, 509 times (c) Io with the path t/p whose source has the number of a link in a circle` and `platform_open: case 44: 2 of 2 rounds passed; the numbers of the reader: 40000 calls returned, 2670 moves, 20529 times (a) Ok(0600, me, 10) whose file gives ten bytes x, 19471 times (b) Ok(0640, me, 20) whose file gives twenty bytes y`. So “macOS 26: Nothing” understates what is known: the run speaks for S5, and for S1 in part (the 178 312 answers “a link” are of the question about the entry after a refused open). No rule, bound or expected value depends on the wrong reading, because W6, L1 and A2 treat the answer alike wherever it comes from. Resolved by rewording these places at the next specification review of this task, whenever one comes; until then this finding is the reading, for the developer, the code reviewer and the designers of 033 and 138.
- **F18 (P3). A2 (“it is not designed when this is written”, “a variant of its own”), section 12, point 7, A15, V4 (“`platform_open` is red there”), section 8 (“the last three lines of the comment”), reading 63; 034, `spec.md`, sections 6 and 12.** 034 has a design now: `open_regular` and its types do not change, the comment gets a fourth limit directly below the three lines that section 8 replaces, “Three limits:” becomes “Four limits:”, and the frozen cases 24 and 25 allow the answer on macOS. So K4 and A2 stand as written, the variant that A2 provides for does not come, the three lines of section 8 are no longer the last lines of the comment once 034 is merged, and V4’s sentence about `platform_open` holds only until then. Resolved by the developer finding the three lines by their text after the update with main and leaving the fourth limit as 034 wrote it (K4); the words go with F17.
- **F19 (P3). Unit cases 85, 86 and 88; `test-cases.md`, the paragraph in front of the unit cases (“a round ends by its counts”); T9; `CLAUDE.md`, “Tests and time” (a watchdog that ends a failing test).** A round “goes on until the second thread has made at least 1 000 moves”, and nothing says what ends it when that thread has ended with an error of its own, a failed rename or a full disk. The case then spins until the job is cut off, and by V2 a run that was cut off “did not run”, so the three starts can be spent on it. A unit test of this crate may not read the time, so the end has to come from the thread: resolved by one sentence, that a round fails at once when the second thread has ended before its flag was set, with the error of that thread in the failure, as the swap cases of the acceptance target have it. Smaller, in 86 and 88: a round does not ask that both texts, or both files, were seen, as T4 asks of a swap case; a line whose second count is 0 says that the swap was not seen, and the code reviewer reads the line.
- **F20 (P3). Acceptance case 10, the branch “it could not be made”, against G1, point 12, and W6.** The row expects “an `Io` with the kind of the error that the test’s own `std::fs::read(<c>/l)` gives”. By G1, point 12, a volume that answers `InvalidInput` for a name that it cannot hold makes both calls answer `Changed`. On the two volumes that run the check the row is right as written: ext4 makes the file, and APFS answers “no such file” for such a name (asked here). Resolved by the acceptance test author taking G1, point 12, for that branch: when the test’s own read fails with the kind `InvalidInput`, the expected answer of both calls is `Changed`. No statement changes.
- **F21 (P3; for the main session and 138). The premise of section 5 (“and one clause more”); section 14, “What the premise of section 5 excludes”; A2; section 13, the note for 138, item 3, and the note for 232 and 302; 136, G3 and section 13, item 3 of the words for the operator.** The premise of the guarantee is wider than what the operator was told by 136: besides “a link is replaced by a rename of a new link” it now has “no exchange of two links, no second hard link to a link on the path, no move of a link from one name to another”. The clause is in section 5, section 14, A2 and the doc comment (reading 66), but the list of statements of 136 that 138 amends has neither G3’s premise nor item 3 of the words for the operator, and the note for 232 and 302 does not have it. Resolved by a third line for the board row of 138 (below, “For the main session”, point 6).
- **F22 (P3 for the design as it is built; a condition on Appendix A). Appendix A, AA4 (“On macOS 27 it won in every run”) and “The cases that change with it” (“The target `platform_walk` does not change”); section 15, point 3 (“the design is ready for both”); the first paragraph of the appendix (“the choice costs no design iteration”); T5, H2; acceptance cases 20, 21, 22, 25 and 28.** Measured here on macOS 27.3, APFS, with the reader of the appendix (`path2-open`), while other programs ran beside it: 188 237 of 1 000 000 holds without a text and up to **110 in a row**, where the bound is 16; and **11 `Changed` in 600 000 reads** in the layout of case 20, with no third file. A second run with less beside it: 200 830 of 1 000 000, at most 13 in a row. The hold through the handle, in the same minutes as that second run: none in 1 000 000. The designer’s M25 has at most 3 in a row on APFS, and 110 on tmpfs. So the way of the appendix keeps “never a third file” and loses “no `Changed`” (H2) on macOS under a swapper that never pauses, by the load of the machine; and five cases of the target forbid `Changed`, with “a failure that names an answer is never flaky”. Resolved by the person choosing the floor, or, for “no floor”, by one specification review of AA4, of H2 and T5 for macOS, and of those five rows before anybody builds the appendix; if step 2a is done by then it is a reviewed change of frozen tests. This approval is of the design that stands on the floor.
- **F23 (P3; for the person and the main session). Section 2, “Which system each statement was seen on”; section 14, “macOS 26, and every macOS but 27”; A4; V5, the row “another macOS than 26”; concept, “Platforms”.** With the floor at 13 the binary is announced for macOS 13, 14 and 15 too, and nothing in the loop runs one of them: the Mac is 27 and the runner 26. The design says so honestly. What is missing is a decision outside this task: whether `check-macos` names its systems, or the page of requirements says which versions were run. No change of this specification.

## What design 2 changed, and whether it opened anything

Nothing new at P2 or above.

**The question about the entry in the place of the text by a path (W3 to W5).** It costs the same one question for a part that is no link. It turns the one rule around that failed on macOS 26. The walk still gives the system no path with a link in it, so the answer that the run on main showed directly (the system following a replaced link, 139 B2) can reach W6 and A2 only through the first limit of 136, a folder that gave way to a link. The one call of this walk that the routine of macOS 26 may still reach is the text through the handle (S3), and L1 answers it with a new open by the name, as design review 2 of 139 asked. Seen here: 1 000 000 questions about a link under replacement on ext4 and on tmpfs, each answered “a symbolic link”; 1 000 000 holds on each and on APFS, each with one of the two texts.

**The bound of 16, and what a caller sees.** The bound can only turn a call into `Changed`; it cannot produce a third file, because no answer is never read as a property of an entry (unit case 89, in every part: “in no part is `cur` added to the walked path”). A caller sees `Changed` and nothing else for it, which N5 says, with the one cause that is no change of the path for certain. For an entry that answers `InvalidInput` at rest the word is wrong and trying again never helps; section 14 and G1, point 12, say so, none was met, and reading 66 should carry that sentence into the comment of `WalkError::Changed`. The price in questions is bounded (N2) and is paid only on a system that gives no answer.

**The premise cases 85 to 88.** They are honest under the rule for `did not run`: they run on every machine, they have no branch that skips, “no answer” is counted and fails nothing, and a failure names an answer or sixteen in a row. Their lines and the line of the system are what makes a log of the runner say which macOS answered what. They are unit tests and not frozen; the code reviewer holds them against `test-cases.md`. F19 is their one gap.

**The 63 cases.** Counted: 24 acceptance (1 to 15, 20 to 28), 23 unit (40 to 57, 85 to 89), 7 readings, 7 commands, 2 on GitHub. Every statement that is new in design 2 has its case: the gate (89, 61, 20 to 22), W6 (89 a to e), the hold that is made again (89 f to h), the link counts of L4 (44 h), the open that is made again (89 i to k), the path with a NUL byte (4, 89 l), the switch (14, 54, 80), the run on the runner (81), the flag of the check (76).

## F5: the hard link

It does not block. It is a regression against the walk of 136 only outside the premise, it is stated in section 14 and A2 with numbers, and it gives nobody a power that he had not.

What an operator with a hard link to a link meets, by the rules (L3, L4; read, not run, except the last line):

- *A link with a second name that nobody moves:* nothing. Trees that are made by hard links (`cp -al`, `rsync --link-dest`) hold such links. A link that the walk has not seen is compared with the kept links of its own folder only, and a kept link that still stands under its name is “two entries”; the same link under its second name is known by its number and gives the same text. No refusal and no wrong answer.
- *The link that is moved has a second name, and the path reaches it under two walked paths* (two spellings, two mounts): when it is replaced between the two crossings, the attempt is out of date and made again. A refusal only when that happens in both attempts.
- *A deploy that puts a hard link of another link of the same folder under a name of the path, or exchanges or moves links, while a read crosses both names:* the read can answer for a file that the path named at no moment. Under a swapper that never pauses I counted 77 of 2 000 000 reads on ext4 and 167 of 2 000 000 on tmpfs, none of 600 000 on APFS, and `Changed` in 7 of 100 reads on ext4, 1 of 100 on tmpfs and 1 of 10 000 on APFS. The walk of 136 gave none in 1 000 000 on ext4. The designer’s 40 and 67 are of the same order; “2 to 4 of 100 000” in A2 is to be read as an order, not a bound.

On Linux only the owner of a link can make a hard link to it while `fs.protected_hardlinks` is 1, and the owner of a link on the path can point it anywhere already. So the rest is a wrong answer for an operator’s own unusual deploy, not a hole. What it needs is the sentence for the operator: F21.

## The correction that 034 names

It is right (F17), and it is **not needed before the approval**. Step 2a depends on none of the wrong sentences: the acceptance target asks the two public functions, and unit case 88 is defined by its own row (a file by a file, with `LastLink::Refuse`), not by its comparison with case 24. No rule changes with the right reading: A2 stays a guard for an answer that was expected by reading in one layout and was not seen for the call that the walk makes; it costs nothing where the answer does not come. The words are corrected at the next specification review of the task. No session is to be started for them alone.

One line for the main session, about 034 and not a finding here: its D8 says that the layout “a replaced link above the last part” is asked of the system on every machine by the unit tests of 028. They do not ask it, and by W5 they should not: this walk never gives the system such a path. Unit case 88 asks `open_regular` with `Refuse` at the last part; the instrument for the system’s own following of a replaced link is the premise target of 139.

## Either way: the step for `nosymfollow`, and the floor

**The step.** With it: ruling 1 is run against a real mount on every pull request before the merge, and case 80 fails a log in which case 14 did not run. The three commands are sound for that runner as written: a tmpfs needs no device, `/mnt` holds no link, the folder that the test makes below the mount is its own (so L6 does not come into it), and `$GITHUB_ENV` reaches the step that runs the check. Without it: the design holds as a design, and what is unverified is recorded where each later reader will find it. The rule then rests on unit case 45, on part (a) of unit case 54, on reading 62, and on how the kernel is written: the flags of `fstatvfs` carry the option of the mount of the handle, and the option refuses a link where it would be followed, which an open that does not follow never reaches. If that reading were wrong about the bit, the walk would follow such a link as the merged walk does today; if it were wrong about the open, it would refuse with an `Io` where the system refuses too. Neither is worse than main. No P2 remains. I recommend the step. Without the word of the person the board row of section 12, point 1, must be one that 300 or the person meets, not a note.

The “third way” of T7, a volume of the container tool with the option, was never run by anybody, and the tool refused the option in the two other forms that the designer tried (M5). It should not be counted on.

**The floor.** With the floor: the design holds; the row for the deployment target makes it real (below, point 2). Without the floor: Appendix A is sound in what it answers and is not ready in what it promises (F22). So “the design holds either way without another design iteration” is true for the step, true for the floor, and not true for “no floor”, which costs one specification review. I recommend the floor: the hold through the handle gave no hold without a text in 1 000 000 here, and the way by the path rests on the question that failed on macOS 26.

## For the main session: the seven points of section 12

1. *The step in `.github/workflows/check.yml`.* Sound; above. It is merged before 028 is published. `check-macos.yml` gets nothing.
2. *The row `006-macos-deployment-target`.* Sound as written, and the id is free on the board as I read it. A setup task of the main session fits (`CLAUDE.md`: the workspace, the check command and CI): `MACOSX_DEPLOYMENT_TARGET = "13.0"` under `[env]` of a `.cargo/config.toml` at the root reaches every `rustc` that Cargo starts and is ignored on Linux; one line in `CLAUDE.md`, “Technical decisions”; a check on a Mac that the built binary announces 13.0. It depends on the answer of the person; 300, 232 and 302 wait for it; 028 does not. With “no floor” the row is not needed.
3. *Before the publish.* 005 is on main, so the flag comes with the update of the branch, and case 76 checks it. Case 72 as a condition of publishing: confirmed.
4. *The run of `check-macos`.* V2 to V5 are the procedure of 139, so there is one procedure for both. Two things to carry to the person. It is a condition that is stricter than `CLAUDE.md`, “Tests” (“a signal and gates nothing”), taken for this task on purpose. And the row “No run ran” leaves the task waiting, with 033, 138, 125, 225 and 300 behind it: the whole chain that closes the limit of 137 stands behind one run that needs a free runner and an approval at the prompt. Nobody measured what the nine swap cases with five rounds and the four premise cases add to that job, which is cut off after 30 minutes; in the run on main the targets `config_links` and `config_open` took 16 to 17 seconds each, so there is room, and the publish session should report the time of the step.
5. *The label of the runner.* Stands; F23 is the wider form of it.
6. *The lines for the board row of 138.* The two of section 12, point 6, are right. A third: “138 carries the premise of 028, section 5, into 136 G3 and into item 3 of the words for the operator: a link on a path is replaced by a new link that is renamed over its name; links are not exchanged, not moved from one name to another, and a link that is moved has no second hard link. A link with a second name that nobody moves is read as before (028, section 14; design review 2, F5 and F21)”. Section 13, items 7 and 8 of the note for 138, stand.
7. *The order with 034.* Step 2a of 028 can start now: its target is new, touches no file of 034 and depends on neither open decision of the person, with the one row of F20. Development waits for the merge of 034 and an update of the branch with main, which brings 005, 034 and what of 139 is merged by then. Before development starts, the line of premise case 2 of 139 from a run on the runner, if there is one, is the first direct evidence for S1 on macOS 26 and belongs on the board.

The row `033-platform-link-attempt` and the chain 028, 033, 138 that closes the limit of 137 are as design review 1 confirmed them. Nothing in design 2 changes the cut.

## What the acceptance test author and the developer cannot do from the text

- *The acceptance test author:* everything can be written from the specification and `test-cases.md`, with one row to read with a finding: case 10, second branch (F20). Cases 20, 21, 22, 25 and 28 forbid `Changed`; that is right for the design on the floor and is what F22 is about.
- *The developer:* builds the hold of macOS with `freadlink`, and by Appendix A only after a specification review (F22); a starting message that asks for the appendix without one is reported to the main session before anything is built. Reads M18, D18, A2 and H7 with F17. Gives the premise cases an end for a second thread that failed (F19). Finds the three lines of section 8 by their text after 034 (F18). Writes the loops of W6 and A2 and the check for a NUL byte new: neither the probe nor the prototype has them (section 16), and unit case 89 is their only guide.

## The seven rulings

1. *`nosymfollow` is honoured.* Met in the design (L2, H5). Verified on a real mount only with the step.
2. *One link by its device and file number.* Met inside the premise, measured again here with no third file in 11 200 000 reads. Outside the premise: F5.
3. *The text and the owner from one handle.* Met (L1, L6, H4). Appendix A would set it aside on macOS.
4. *The unreadable link on macOS.* Stays a named refusal, with the reason that design review 1 accepted. For the person.
5. *The link held open, and the bound.* For 033, by D17; section 13 says how 138 keeps E2, E4, L2 and E6 of 137 held.
6. *The comment of `open_regular`.* Section 8, with the fourth limit of 034 below it (F18).
7. *The published limit of 137.* Closed by 028, 033 and 138 together, with the rest beyond the fortieth link of an attempt that section 15, point 1, names. Nothing of it is closed in the daemon before 138.

## The assumptions, and what a person should see

None of A1 to A15 contradicts the concept, which names the two systems and says nothing about a path behind a link that moves. A15 is out of date (F18).

For the person, in this order:

- **A4, the floor macOS 13, or no floor.** The floor is ready. “No floor” is not: it costs a specification review, and on a loaded Mac it refused where the design promises no refusal (F22).
- **A11, the step for `nosymfollow`.** Without it the rule is merged without ever having met such a mount.
- **A14, the run on the macOS runner as a condition of the merge,** and the chain of five tasks behind it (point 4 above).
- **A2, the wider premise,** and what a hard link to a link still does on Linux (F5, F21).
- **A12, `InvalidInput` as no answer,** which rests on logs of one runner and on nothing that the loop could repeat.
- **macOS 13 to 15 and 26** are announced or supported and are run by nothing, or by a label that will move (F23).
- From design review 1, unchanged: the limit of two different links that are both replaced shows more often with this walk (F4; my numbers below); the rest beyond the fortieth link (F11); the unreadable link on macOS.

## What I ran

Scratch under `target/dr2-028/` of the worktree; a copy of the probe of iteration 2, built there on the Mac and inside one container. All swaps not paced unless said. “Third file” is an answer for a file that the path named at no moment.

**macOS 27.3, APFS, 12 processors, four programs at once.** The reader `new2-open`, the walk of design 2:

| Layout | Reads | Third files | `Changed` |
| --- | --- | --- | --- |
| A link above the file (H2) | 600 000 | 0 | 0 |
| One link under two spellings (H3) | 600 000 | 0 | 2 072 |
| Two different links, both replaced (the limit that stays) | 600 000 | 2 289 | 162 |
| A hard link of a kept link under the name (outside the premise) | 600 000 | 0 | 62 |

The hold through the handle: 1 000 000 holds, 245 403 moves, none without a text. Appendix A: the numbers of F22.

**Linux, one container `pero-linux-dr2-028-1`** (`docker run --rm`, `ubuntu:26.04`, the kernel 7.0.12-linuxkit, 12 processors, as an ordinary user, the existing volumes, no privilege and no mount of my own; it ended by itself). No mount with `nosymfollow` was in it.

| What | ext4 | tmpfs |
| --- | --- | --- |
| The question about an entry under replacement, 1 000 000 calls (S1) | “a link” every time | the same |
| One hold, 1 000 000 (S2, S3) | 522 541 and 477 459 of the two texts, none without a text | 501 566 and 498 434, none |
| A held link, 200 000 replacements (S4) | no new link with the held number, no change of the held one | the same |
| A file whose name is replaced, 1 000 000 calls (S5) | “a regular file” every time; 508 623 and 491 377 of the two files, no failure | 492 553 and 507 447, no failure |
| A link above the file; at the last part; crossed twice; two links with one at rest: 1 000 000 reads each | 0 third files, 0 `Changed`, in each | the same |
| One link under two mounts, 1 000 000 (H3) | 0 and 0 | not run |
| Two mounts and a second link, 1 000 000 (H3a) | 0 third files, 4 989 `Changed` | not run |
| Two different links, both replaced, 1 000 000 | 4 698 third files, 1 374 `Changed`; paced, 500 000: 0 and 0 | 14 409 and 162 718 |
| A hard link of a kept link under the name, 2 000 000 | 77 third files, 140 341 `Changed`; the walk of 136, 1 000 000: 0 and 0 | 167 and 25 371 |

Inside the premise, over all three file systems: 11 200 000 reads with the walk of design 2 and no third file; no refusal in the 8 600 000 of them that the specification promises none for. The numbers of the designer’s M19 to M24 are of the same order as mine in every layout that I repeated.

**Read, not run again:** the designer’s outputs in `probe/out2/`, among them the frozen targets `config_open` (31 passed), `config_links` (20) and `config_sources` (60) against the prototype on both systems.

**Asked of APFS:** a name that is no UTF-8 is “no such file” there (for F20).

## What I did not run

macOS 26, or any macOS but 27. A mount with `nosymfollow`: none can be had within the rules of the loop. overlayfs in this iteration. The prototype and the frozen targets against it. The unit cases, which do not exist yet. `walk_path` under a swap. A link with a second name at rest (F5, first line: by the rules). Anything as the user 0. `scripts/check.sh`: the design changes no code. No workflow of GitHub was started, rerun or cancelled.

## Leftovers

Nothing was removed with `rm`. `cargo clean` was run in the scratch copy on the Mac and, inside the container, on its target folder.

- In the worktree, ignored by git: `target/dr2-028/` (the copy of the probe without its build, two scripts, the outputs, eight small work folders), and `target/dr1-028/` of iteration 1.
- On the volume `pero-linux-ext4`: the folders `dr2-028` and `dr1-028`.
- On the volume `pero-linux-target-137`: the folder `u028`, empty but for the folder that `cargo clean` left, and the folder `028` with the build of iteration 1.
- No container of this review exists.
