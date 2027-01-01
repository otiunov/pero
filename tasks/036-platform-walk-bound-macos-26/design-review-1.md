Verdict: approved

# 036-platform-walk-bound-macos-26: design review 1

Reviewed: `spec.md`, `test-cases.md`, `notes.md` and `frozen-change.diff` of design iteration 1, at a53be87 on main 07828a7, with the section `## 036-platform-walk-bound-macos-26` of `docs/open-questions.md`. Read against `CLAUDE.md`, `docs/concept.md`, the code of `crates/pero-platform/src/walk.rs` and `src/sys/mod.rs`, the frozen target `tests/acceptance/tests/platform_walk/` in full, the specification, the test cases and code review 2 of 028, section 13 of the specification of 035 with its design review, `.github/workflows/check-macos.yml`, and the three logs of the runs 53032967790, 53044055998 and 53061345296.

This review is also the specification review of `frozen-change.diff` (`CLAUDE.md`, “Tests”). **Every hunk may be applied as it is written** (ruling 3).

No P0, P1 or P2 finding is open. Nine P3 findings follow; none blocks. Where a P3 leaves an outcome of section 12 without a row, ruling 4 says how it is read, so that nobody has to interpret.

The concept says nothing about symbolic links or about a release of macOS (“Linux and macOS are supported”). So the references below are to `CLAUDE.md` and to the specifications that the design amends.

## Findings

### P0, P1, P2

None.

### P3

1. **P3. The rule of D5 holds S6 as a sum over a case, not call by call.** `spec.md`, D5, P3, P4 and S6; 10.1 (g) to (j). S6 says that every call without an answer has a replacement of its own. `paid` compares two totals when both threads have ended. On macOS 26 the holds without a text were 0.69 to 0.72 of the moves, so a run of case 86 could lose about 17 000 holds more without any replacement before the rule fails (58 239 against 40 003, 59 217 against 41 994). A system on which a replacement now and then costs several holds passes it. The swap cases with the limit catch such a system only when a call refuses, which takes thirty-two lost holds out of nine replacements at most. An exact rule exists and needs no time: the second thread counts a move when it begins it and when it has made it; the case reads the second count before every call and the first after every call without an answer; a run of `n` calls without an answer then needs `n` to be at most the moves begun when the run ended less the moves made when it started. Every replacement that can have met the run lies between those two reads, so under S6 it never fails, whatever a scheduler does. Not blocking: the rule of D5 never fails wrongly, it can fail (ruling 2), the lines print the runs by their length from this task on, and section 15 says that S6 can only be broken and not shown. For the backlog, as a task of its own (“For the board”). This review did not build the exact rule.
2. **P3. V5 has no row for a failure of a named test that names no answer.** `spec.md`, section 12, V4, V5 and point 5 of V2 (“A run that ran is never started again, whatever it shows”); `CLAUDE.md`, “Tests” (a failure that passes on a rerun is flaky and is rerun once). A swap case that the watchdog ends, or a case 85, 86 or 88 whose second thread failed in a move, fails V4 and has no row; and the sentence of V2 leaves no place for the one rerun of `CLAUDE.md`. Resolved by the rows of ruling 4. The same gap was finding 1 of the design review of 035 and finding 2 of that of 034.
3. **P3. V7 names case 86 only.** `spec.md`, V7, against E8 and D6. Until the merge the swapper of the cases 20 to 22, 25 and 28 on main never pauses, so a nightly run on main can fail one of them with `Changed` by the same race. By 028 T5 as it stands on main that is “a finding with a name”, and it would open a task. Resolved by a row of ruling 4.
4. **P3. Section 12 says that a start of `check-macos` waits for the person.** `spec.md`, section 12, “What is on record”, points 3 and 5 of V2, V4 (“a start was refused”), section 16, point 3 for the person; `CLAUDE.md`, “Push once per task”, which asks the approval for the push. Finding 3 of the design review of 035 recorded that the command has run without a prompt in this loop. No row depends on the sentence: the session issues the command once for a start either way.
5. **P3. The header of `tests/acceptance/tests/platform_walk/main.rs` stays at “the cases 20 to 28”.** `spec.md`, C8, which binds the change to two files. After the change the module `swapped` holds case 29 as well, and the header of the target names the swap cases and that module with the old range. Not for the acceptance test author to change; it rides with the next change of that target.
6. **P3. `moves_at_each_wait` does not wait for its swapper when one of its assertions fails.** `frozen-change.diff`, the hunk at line 751 of `support/swap.rs`; the comment in `round` of that file (“the guard stops the swapper before the folder is removed, whatever fails”). `StopOnDrop` sets the flag, the thread is not joined, and the folder of the test is removed while the swapper may be in a move, whose error then nobody reads. It happens only in a test that has already failed with its own message. Nothing to change now.
7. **P3. The end order of P4 is held by a reading only.** `test-cases.md`, case 23; `spec.md`, P4. That a case writes its line before it fails, and that `paid` is given the moves after the stop, is read by the code reviewer and run by nobody. Part (c) of case 27 runs a case 86 that fails by `paid`: the reviewer notes there that the line of the case stands in front of the failure. The branches of P6 for a handle that is asked once more (no answer, another number, another error) have no built answer either, as on main.
8. **P3. The number by which the swap cases catch the faults of 028 T6 on macOS was not measured under the limit, and T6 is not amended.** `spec.md`, sections 15 and 17; 028 T6. On the Mac of the loop the limit was reached 3 to 12 times in 100 000 calls and the counts of moves were those of main (“What was run”), so nothing suggests that a number moved. No action.
9. **P3. Three texts of 028 go stale and are in neither list of section 10.** `tasks/028-platform-link-walk/spec.md`, section 14, the point “macOS 26, and every macOS but 27” (“Nothing of this design ran there … until it ran, the walk is not known to hold there”); `tasks/028-platform-link-walk/test-cases.md`, the heading “**The swap** (the cases 20 to 28)”; and the new paragraph of 10.1 (k), which stands after a table inside a list item, so its indent is the developer’s. The pointer paragraphs of 10.1 (a) and 10.2 (a) cover the first two. No action.

## Rulings on the eight points

### 1. Product or test

**A fault of the test and of S6 of 028. The walk is right and its code does not change.** Read in `walk.rs` (`hold`, `question`, `open`, `call`, `second_attempt`, `refusal`, `step`, `record`) and in `hold_link` of `sys/mod.rs` at main 07828a7:

- *At sixteen holds in a row without a text* in one step, the attempt is out of date and `call` walks once more from the path as given. The caller sees nothing of it. Fifteen in a row and then an answer cost nothing but the holds.
- *At thirty-two,* sixteen in one step of each of the two attempts, the answer is `WalkError::Changed` with the path as given and without a handle. There is no third attempt.
- *A wrong file is never opened.* A hold without an answer adds nothing to the walked path and opens nothing; an attempt that is out of date hands out nothing; and when a hold answers, its text is of the one handle that was opened (028 H4). Unit case 89 of 028, part (h), holds the count of thirty-two and is not changed.
- *Nothing in the product calls the walk today.* `pero-config` reads through its own walk.

No change of the product is asked, at any level:

- *A larger bound.* No fact asks for one, and none removes the race. In a stand-in of this review, in which every lost hold has a replacement of its own by construction, case 86 as main has it lost its first sixteen holds with 31 moves when the reader was slowed, and failed with the very text of run 53061345296. A bound is a price for an entry that gives no answer at rest (028 N2), and that price would rise for nothing that was seen.
- *Asking the path again, a third attempt.* The same race, one attempt later.
- *A refusal with another name.* `Changed` already says that the path was changing and is the one variant on which a caller may try again (028 N5). It is the right answer for a link that was replaced thirty-two times during one call.
- *Holds without a count while the handle proves a replacement.* It gives up the bound of a call. It is rightly left to the person (section 16, point 2).

### 2. The new rule of case 86

**It is a statement about the system, it can fail, and it is true in every run that exists. It is looser than S6 (finding 1).**

- *It can fail.* A system that gives no answer to a call that no replacement met, or on which replacements cost more calls than there are replacements, fails it. The design ran such a system: 200 000 holds without an answer against 25 521 moves. The rule reads the moves after the second thread has ended (P4), so no move that met a call can be missing from the count, and under S6 the rule cannot fail by a race: the holds follow one another, and one rename falls into the window of one hold at most.
- *macOS 26, counted from the three logs by this review:*

  | Run | Holds | Moves | Holds without a text | Share of the moves | Longest run |
  | --- | --- | --- | --- | --- | --- |
  | 53032967790 | 400 000 | 58 239 | 40 003 | 0.687 | 14 |
  | 53044055998 | 400 000 | 59 217 | 41 994 | 0.709 | 9 |
  | 53061345296 | 212 533 | 31 443 | 22 567 | 0.718 | 16, and the failure |

  In all 104 564 of 148 899, which is 0.702. Nothing else gave no answer in premise 2, and the premises 1 and 4 counted 0. Premise 3 counted 20 000 of 20 000 in each run.
- *macOS 27 and Linux:* every count of no answer is 0 (“What was run”: 0 of 400 000 holds with 49 591 moves on macOS 27, 0 of 400 000 with 266 141 moves on Linux), so the rule holds there with nothing to compare.
- *Does it still hold what the walk needs?* In part. What the walk needs is that one replacement costs one hold at most. The rule holds that on the average of a case. Unit case 53 of 028 holds for certain, a thousand times in every run, that a hold which is made after a finished replacement answers; it passed in all three runs on macOS 26. The swap cases with the limit hold that no replacement costs so many holds that a call refuses: in a stand-in of this review in which one lost hold in a thousand is followed by 31 more, the changed case 20 failed with `Changed` at call 4 620, after 2 376 moves. What lies between, a replacement that costs two or three holds now and then, is held by nothing but the printed runs. That is finding 1.

### 3. The change of the frozen tests

**Approved as written, every hunk.** The diff applies to main 07828a7 (`git apply --check` passes, and the branch changes no file under `tests/`, `crates/` or `scripts/` and no manifest). In a scratch copy of main it added 279 lines and removed 29, 193 and 18 in 20 hunks of `support/swap.rs` and 86 and 11 in 4 hunks of `swapped.rs`, as section 9 says. Formatting and the linter for the target are clean.

`support/swap.rs`, by the first line of the hunk in the old file:

| Hunk | Ruling |
| --- | --- |
| 28 | Apply. The text of the header is true: nine moves for one call, and sixteen replacements during each attempt are what `Changed` takes |
| 48 | Apply. The words of C6 |
| 91 | Apply. `MOVES_A_CALL` is 8 |
| 172 | Apply. `Pace` and `Limit`. `Limit::allows` is the rule of C2: another count of calls starts the moves at 0, a smaller count too |
| 219 | Apply. `Plan::pace` in the place of `Plan::paced` |
| 234, 243, 251 | Apply. The count of waits, the constructor and the reader of the count |
| 297 | Apply. `waits_text` gives its words for `Pace::Limited` alone |
| 329, 360 | Apply. The pace is taken from the plan before the round, so a case that passed no round still writes the part about the waits, with 0 |
| 471, 503, 511 | Apply. The report of a failed round has the waits in front of the floors |
| 571, 589 | Apply. The limit is asked before the steps of a move and told after the count of moves. A wait is counted once and ends on another count of calls or on the stop flag |
| 675, 683, 704 | Apply. They follow from the hunks above |
| 751 | Apply. `StopOnDrop` and `moves_at_each_wait`; finding 6 is about a path of a test that has already failed |

`swapped.rs`:

| Hunk | Ruling |
| --- | --- |
| 1 | Apply. The header and the imports |
| 47 | Apply. `not_paced` asks `Pace::not_paced_on(Platform::current())`. This line is the whole change of the cases 20 to 25 and 28 |
| 68 | Apply. `paced` gives `Pace::Paced`; the cases 26 and 27 do what they did |
| 361 | Apply. Case 29 |

No hunk touches an allowed answer, a floor, an end of the reader, the lock or the watchdog. The removed lines are the old forms of lines that a hunk replaces.

*Is the “nine” exact?* Yes. The reader adds to the count of calls when a call has returned and before it makes the next. While one call is on its way the swapper sees one count, under which it makes eight moves, and it may have been allowed one move more under the count before, whose rename lands after the call began. Every case that is not paced has sides made with `Side::link`, so a move is one rename of the one name: nine moves are nine replacements of the link. Under S6 that is nine holds without a text at most in a call, fewer than the sixteen of one step.

*Is eight justified?* Any limit up to fourteen keeps the argument, and the target does not build with more (`MOVES_A_CALL + 1 < 16`). Eight is far above what a call met on the runner, 0.7 to 1.3 moves on the average of the cases 20 to 22, 25 and 28, and it was reached 3 to 12 times in 100 000 calls on the Mac of the loop. It is a sound choice and needs no other.

*Does the limit weaken the cases 20 to 25 and 28 on macOS?* Not in what they catch. Every call still meets replacements: the floors of 20 000 calls and 2 000 moves stand, and the counts of moves with the limit were those without it (“What was run”). What the cases give up on macOS is one sentence: “no refusal, however many replacements one call sees”. From this task on they say it for nine replacements in a call, which is H2 as 10.1 (d) narrows it. The cases 23 and 24, which in practice run on macOS alone, get the limit too and still allow `Changed`; two replacements in each attempt, which is what their `Changed` takes, stay within it.

*Is the limit held?* By case 29, on both systems, with built counts and with a real swapper that has no reader: exactly 8, 16, 24, 32 and 40 moves at its five waits. Two seeded faults of this review failed it at once (“What was run”).

*Is it needed?* Yes. Under the stand-in with a slowed reader, case 20 as main has it failed with `Changed` at call 1, after 89 moves. With the diff it passed: 100 000 calls, 798 811 moves, 99 821 waits of the swapper, and no `Changed`.

*Is Linux unchanged in fact?* Yes. In a container the target gave `ok. 24 passed` as main has it and `ok. 25 passed` with the diff; no line of a swap case has the part about waits; the counts of moves are within two per cent of main’s.

*It is a change of what the tests mean, and the person should know it.* It is in “For the person”.

### 4. The merge condition and V5

**Usable, with the rows below. The merge on the Linux check alone is accepted.**

V3 brings every line that V4 and V5 read, word for word, and V4 names its tests. Section 12 says in its own words what one run can show: “One passing run therefore shows nothing by itself: the unchanged test passes two times in three.” The arithmetic holds: two thirds to the eighth power is 0.039, and 0.9 to the twenty-ninth is 0.047. What stands in for a count of runs is right: the unit test of P8 gives the rule sixteen, seventeen and forty holds in a row on every machine, and a run on the runner whose own line says `at most K holds in a row` with `K` of 16 or more and `ok` has shown the change against the very answer.

*The merge on the Linux check when no run showed the tests.* Accepted, and it is the better order for a top-priority fix. `check-macos` gates nothing (`CLAUDE.md`, “Tests”). No line of the product changes. Every changed test runs on Linux in the required check and on the Mac of the loop. What only macOS 26 can answer, a nightly run after the merge answers as well as a run at publish does. And every night without the merge draws again for a red main, about one time in three. The three rows of V5 that say “No merge” come, after such a merge, as its last row: a new top-priority task with the lines.

The table of V5 is read with these additions, which close the findings 2 to 4:

| Outcome | What follows |
| --- | --- |
| In the run at publish, a case 20 to 29 of `platform_walk` was ended by the watchdog and names no answer | As the design reviews of 034 and 035 read it. With the numbers of its report still rising: reported, and for the merge it is “no run showed the tests”. With numbers that stand while the swapper waits: no merge, and a finding, P1, against C3, to design, with the output |
| In the run at publish, case 85, 86 or 88 failed because its second thread failed in a move, or by another failure that names no answer of the system | Reported with its line. For the merge it is “no run showed the tests”. A second such failure in a nightly run is a task of its own |
| A test of the two rows above failed and a start is left of the three | The publish session makes no further start by itself (V2, point 5). The main session may ask for one start more, which is the one rerun of `CLAUDE.md`, “Tests”; a run that then meets V4 merges, and the flaky test is recorded as a task |
| Until the merge: a nightly run on main fails a case 20, 21, 22, 25 or 28 of `platform_walk` with `Changed` | As V7: the fault that D6 repairs, with the swapper of main that never pauses. No new task; the lines of that run go to the board |
| The start of the workflow | The session issues `gh workflow run` once for a start, as point 3 of V2 says. Where the command runs without a prompt, nothing waits and nothing else changes |

A task that was merged on the Linux check and is still open on the board is not a running task: its branch and worktree are removed as after any merge, and it does not count toward the limit of three.

### 5. What 033 and 138 are told

**Clear enough to bind them.** Section 13 says what they may rely on and, in its point 3, what they may not: “no `Changed` for one link under one walked path, however often it is replaced” does not hold on macOS 26. It names what a caller does: it may try again on `Changed` and on nothing else. For the person the same stands in section 15, first point, in section 16, point 2, and in `docs/open-questions.md`. One thing is said only in section 3, point 6, and belongs beside them: none of the readers of today tries again by itself, so a read that meets such a storm of replacements is refused once and is read again at the next reload, periodic check or start of a step. “For the person” has it in plain words, and “For the board” asks the designs of 033 and 138 to say which of the two their callers do.

### 6. The amendments

**Each text may be changed as it is written.** Every old text of 10.1 (a) to (l) stands exactly once in `tasks/028-platform-link-walk/spec.md` at main 07828a7, and those of 10.2 in `test-cases.md`; the four old texts of 7.2 stand once each in `walk.rs`, and K3 points “below” to the list in which K1 stands.

- *S6 as restated* is not contradicted by anything that macOS 26 has answered: every hold without a text in three runs can have had a replacement of its own, and a held handle lost its text in every one of 60 000 replacements. It cannot be shown to hold, and the specification says so.
- *H2 as narrowed* follows from the code: fewer than sixteen replacements during an attempt cannot lose sixteen holds in one step.
- *N5, T5, the three rows of T9 and the paragraph after them, the note of V5 and the point of section 14* say what the changed tests and section 12 do.
- *K1 to K4* name no release, as D9 asks, and K4 says rightly that under a replacement a caller may try again later.

Finding 9 lists what stays stale.

### 7. The size

**One pull request, read in one session. No split.** About 150 lines of test code in two files of the crate, fifteen lines of comment, 279 lines added to two frozen files, and twenty marked texts in two documents. No line of the product, no new dependency, no manifest.

A smaller change exists: the unit cases alone would end the failure of case 86. It is not the better one.

- With S6 restated and H2 as it is, the specification of 028 would promise what the design knows to be false on macOS 26. With H2 narrowed and the swap cases as they are, five frozen cases would be stricter than the specification on one system, which is the very fault that this task repairs in case 86.
- The race that fails case 86 can fail those five cases in a nightly run. That would be a second top-priority task for the same cause.
- The second half is written, applies, and was run by this review on both systems. A split now would cost a design round to cut the documents apart and would save no reading.

### 8. The test cases

**Sufficient.** Every statement of section 8 has a case: W1 to W3 by the cases 19 and 20; S6 by 15 to 17 and 27; P1 to P9 by 10 to 17, 22, 23 and 33; C1 to C8 by 1 to 7, 25, 31, 34 and 35; K1 to K5 by 21 and 32; AM1 and AM2 by 24; section 12 by 40 to 42. Each can fail, and the seeded faults of case 26 say how; this review ran fault (d) and one of its own. The counts of the cases 33 and 35 agree with main: 122 unit tests on macOS and 119 on Linux today. The expectations of the cases 2, 10, 11, 12 and 13 were checked by hand against the rules of C2, P2, P3 and P8.

No test depends on how long something takes. Case 29 waits for its own thread with the watchdog and notes numbers that are exact by construction. Part (b) of case 27 depends on the machine and says so: it is an experiment of the reviewer, and 20 000 turns sufficed on the Mac of the loop for this review too. A failure that names an answer is never run again (the rule at the head of `test-cases.md`, and case 34).

## What binds

### The acceptance test author

- Applies `frozen-change.diff` from the root of the repository as it is, and changes no other file under `tests/acceptance/`: not `main.rs` (finding 5), not `support.rs`.
- The two files are then those of main 07828a7 with the diff applied, byte for byte (C8). No eighth case, no other limit, no other wording of a line.
- The target needs nothing of the developer: it gave `ok. 25 passed` on both systems in this review.

### The developer

- The code of 7.3 with its names, signatures and texts; the four comments of 7.2 word for word; section 10 word for word, with its marks and the two pointer paragraphs.
- No line of `crates/pero-platform/src/` outside documentation comments and `#[cfg(test)]` code (W1). No file under `tests/acceptance/`.
- The stand-in and the slowed reader are never committed.

### The code reviewer, the integration tester and the publish

- The code reviewer runs the cases 26 and 27 in a scratch copy under `target/`, and notes in part (c) of case 27 that the line of the case stands in front of its failure (finding 7).
- The integration tester puts the lines of the cases 33 to 35 into `integration-N.md` (V1).
- The publish session follows V2 and V3; the main session reads the run by V5 with the rows of ruling 4.

## For the board

- **The freeze record.** After step 2a the files `tests/acceptance/tests/platform_walk/swapped.rs` and `tests/acceptance/tests/platform_walk/support/swap.rs` are recorded for 036 with the head commit of the task branch after the commit of the acceptance test author. Before the merge: `git diff --exit-code <that commit> HEAD` for the two files, and `git diff --stat main -- tests/acceptance` names these two files and no other. The other files of the target keep the record of 028; for the two, the record of 036 takes the place of that of 028 from the merge on.
- **The rows of 033 and 138** get the four points of section 13, and from the report of V3 the line of the system, the four premise lines and the nine lines of the swap cases. One thing more: the design of each says what its caller does on `Changed`, try again or pass the refusal on, and a test of theirs that runs a swapper without a pause against the walk on macOS allows `Changed` or gives the swapper a limit.
- **The run at publish and the nightly runs** are read by V5 with the five rows of ruling 4. A task that was merged on the Linux check and waits for a nightly run does not count as running.
- **A new row, ordinary priority:** the exact rule of finding 1 for the unit cases 85, 86 and 88, in `pero-platform`, after 036 is merged and after the first line of the runner with the runs by their length is on the board. When a nightly run after the merge fails a case 20 to 22 or 25 to 28 with `Changed`, the top-priority task of the last row of V5 takes this rule in, because it is what says whether S6 broke.
- **No row:** the findings 5 to 9; `config_link_premise`, case 1, of 139, whose rule is of the kind that failed here and stood at 2 and 3 against its bound of 16 (section 13); and the seam for `hold_link` of section 13, which waits for the word of the person.

## For the person

- **What failed was a test, not the product.** On macOS 26 a link that is replaced while the walk holds it gives no text, and the walk asks again. The test failed when that happened sixteen times in a row, which is the outcome of a race between its own two threads. The walk itself walks once more at sixteen and refuses at thirty-two. It never opens a wrong file. Its code does not change.
- **One promise of the product gets narrower on macOS 26.** A read of a path whose link is replaced thirty-two times or more during that one read can be refused with “the path was changing” (`Changed`). A link that is replaced once, as a deploy does, never is, and neither is one that is replaced fewer than sixteen times. Nothing tries again by itself today: such a read is refused once and is made again at the next reload, periodic check or start of a step. Whether a caller tries again at once is for the tasks 033 and 138.
- **The frozen tests get gentler on macOS, and only there.** Their second thread now makes at most eight replacements while one read is on its way; on Linux it still never pauses. On the Mac of the loop the limit was reached 3 to 12 times in 100 000 reads, so the tests do there what they did. What they no longer say on macOS is “no refusal, however many replacements one read sees”.
- **The repaired test is looser than the sentence it stands for.** It fails when more holds were lost than replacements were made, over a whole run. A sharper check is proposed as an ordinary task.
- **One run on the runner cannot tell the fix from its absence,** because the old test passes two runs in three. The fix holds by a unit test that runs on every machine. If GitHub gives no runner, the task is merged on the Linux check and the next nightly run is read.
- **Still open for you** (section 16): which releases of macOS Pero supports; whether a refusal under a replacer that never pauses is accepted on macOS 26; and a machine with macOS 26 would settle in an hour what three log lines can only suggest.

## What was run

Everything ran in one scratch copy of main 07828a7 under `target/dr1-036/` of the task worktree, which git ignores, with a build folder of its own. **Neither system is macOS 26.**

On the Mac of the loop, macOS 27.3.1, build 26C91, 12 processors, an ordinary user:

- `platform_walk` as main has it: `ok. 24 passed`. With the diff: `ok. 25 passed`, `cargo fmt --all -- --check` clean, and `cargo clippy -p pero-acceptance --test platform_walk -- -D warnings` clean.
- The unit tests of `pero-platform` as main has them: `ok. 122 passed`; every count of no answer in the four premise lines is 0.
- Two seeded faults of the support, each alone and taken back: without the line `limit.moved();` case 29 failed at once with `case 29: the swapper has made 50 moves before its wait number 1, and its limit allows 8`; with a swapper that has no limit before the first call returned, with 54 moves in the same text.
- A stand-in of this review for macOS 26, switched by the environment and never committed: in `hold_link`, a handle whose link has no name left after the text was read gives nothing. With it the unit tests as main has them passed (122), and premise 2 counted 38 736 holds without a text with 51 014 moves, at most 1 in a row. With a reader that spins 20 000 turns after its open, case 86 as main has it failed at `round 1, call 16: premise 2: sixteen holds in a row gave nothing`, with 16 holds and 31 moves.
- Case 20 under that stand-in with the slowed reader: as main has it, `Changed` at call 1 after 89 moves; with the diff, passed, with 100 000 calls, 798 811 moves and 99 821 waits of the swapper.
- Case 20 with the diff under a stand-in in which one lost hold in a thousand is followed by 31 holds that give nothing: `Changed` at call 4 620, after 2 376 moves and 1 wait.

On Linux, `ubuntu:26.04` in a container, kernel 7.0.12-linuxkit, 12 processors, rustc 1.101.0, an ordinary user, the copy read-only, the temporary folders on ext4:

- `platform_walk` as main has it: `ok. 24 passed`. With the diff: `ok. 25 passed`; case 29 passed with its limited swapper; no line of a swap case has the part about waits.
- The unit tests of `pero-platform` as main has them: `ok. 119 passed`; every count of no answer is 0.

The moves that the line of each swap case counted, and in brackets the waits of the swapper:

| Case | macOS 27, main | macOS 27, with the diff | Linux, main | Linux, with the diff |
| --- | --- | --- | --- | --- |
| 20 | 48 212 | 50 389 (3) | 922 010 | 930 257 |
| 21 | 47 839 | 48 525 (12) | 911 446 | 920 610 |
| 22 | 62 927 | 62 778 (5) | 1 298 632 | 1 320 856 |
| 23 | 85 577 | 87 060 (11) | did not run | did not run |
| 24 | 79 832 | 79 473 (5) | did not run | did not run |
| 25 | 80 618 | 80 317 (4) | 1 580 313 | 1 598 676 |
| 26 | 22 036 | 22 353 | 123 545 | 121 053 |
| 27 | 17 086 | 17 168 | 142 423 | 142 618 |
| 28 | 36 521 | 36 353 (4) | 786 333 | 790 578 |

The cases 23 and 24 answered `Changed` 0 times in both runs on macOS 27.

Read, not run: the three logs, from which the table of ruling 2 and the numbers of section 2 were counted again; the arithmetic of section 4 and of section 12; every old text of 7.2 and of section 10 in its file.

## Not verified by this review

- Nothing ran on macOS 26. What the changed cases print there, and how often the limited swapper waits there, is first known from the run of section 12.
- The prototype of 7.3 was not built by this review: the rule of D5, the new lines and the two new unit tests were read, and the numbers of the design for them were not run again. That the rule of D5 passes the stand-in with the rare runs of 32 is arithmetic on its counts, not a run.
- The exact rule of finding 1 was not built.
- The parts (a), (b), (c), (e) and (f) of case 26 and part (c) of case 27 were not run; (e) and (f) follow from two lines of the diff.
- `scripts/check.sh` as a whole and `cargo doc` with the new comments were not run, and the amendments were not applied.
- On Linux only the target `platform_walk` and the unit tests of `pero-platform` ran, on ext4.

## Leftovers

Nothing in the tree; `git status` is clean apart from this file. In the scratch folder `target/dr1-036/` of the worktree, which git ignores: the archive `main.tar`; the copy `copy/`, with the diff applied, the stand-in of this review in `crates/pero-platform/src/sys/mod.rs` and the two scripts of the container run, its build folder cleaned with `cargo clean`; and the outputs of the runs in `out/`. On the volumes of the loop: the empty folder `dr1-036/tmp` on `pero-linux-ext4`, and the folder `u036` on `pero-linux-target-137`, cleaned with `cargo clean`. No container is left.
