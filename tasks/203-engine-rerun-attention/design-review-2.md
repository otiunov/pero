Verdict: approved

# 203-engine-rerun-attention: design review 2

Reviewed: design iteration 2, commit `5feaab1`, as the change since design review 1 (`ece14ce`): `spec.md`, `test-cases.md`, `notes.md` and the section `## 203-engine-rerun-attention` of `docs/open-questions.md`. The change was read in full, and every reworded row and every new case was worked by hand against the fixture as it now reads.

No P0, P1 or P2 finding is open. The three P2 findings of review 1 are closed, and the change opened nothing at those levels. Five P3 notes go to the backlog. **Nothing has to change before the acceptance tests are written.**

## The findings of review 1

### P2: all three are closed

**F1, a loss by the time rule counted as certain: closed.**

- `spec.md`: LS1, second clause (“such a loss is never certain”) and its closing sentence; D8, one sentence; K1; K3 under its new heading; section 6, the two rows “the wrapper gone” and “a process that cannot be asked, the time up”; section 13, the answer on RC1; A4 in section 15.
- `docs/open-questions.md`: A4 with the default (b), the letters of iteration 1 kept, and what the other answer costs.
- `test-cases.md`: the third form of case 22 (SAFE, no process: look 63 at T0 + 226 s, `a lost`, `run needs_attention`, nothing launched); the added form of case 25 (SAFE, the third row: look 71 at T0 + 242 s, the same events); the reading case 58a.

**F2, a look that answers a storage error ended the watch: closed.**

- `spec.md`: WA1 (a look finds a result for `Ok(Some(_))`, `ReadStateError::Document` and `ReadStateError::Misplaced`; every other answer is a look without a result), WA2 and WA4 worded with that term, WA7 (200 E4 unchanged at the read after the watch), WA12 and AL2 (logged once for an attempt), section 6 and section 12 (a row each), K12, A20, TA4.
- `test-cases.md`: case 69 in three forms, the unit case 53a, the reading case 58a.
- Checked in the code: `read` of `crates/pero-state/src/file/io.rs` answers `Ok(None)` only for a path that is not there and a `StorageError` for every other failure of the read, so an empty directory at the result path is a refusal of the storage on both systems; the frozen case 59 of `state_runs` holds the same for a folder in the place of a document.

**F3, “a wait of the watch passes” left the look unmade: closed.**

- `test-cases.md`, the fixture: the entries “A wait of the watch passes” (looks counted from 0; the look after a wait is made only when the test awaits again) and “The engine has looked” with its three rules. `spec.md`, TA6, says the same.
- Worked by hand against the new fixture, all right:

  | Case | What the hand count gives |
  | --- | --- |
  | 13 | Looks 0 to 70 ask P1, 71 questions; the result is found at look 71; `a` ends at T0 + 239 s, the run at T0 + 242 s |
  | 17, fourth row; 18, third form | The engine has looked before the result is written; the result is seen one wait later |
  | 22 | First form T0 + 226 s; second form look 11, T0 + 122 s; third form T0 + 226 s, no restart |
  | 23, every row; 24 | The look before the last wait leaves the watch running; case 24 ends at T0 + 3824 s |
  | 25 | Row 1: T0 + 226 s, N + 1 questions. Row 2: T0 + 112 s. Row 3: T0 + 242 s. Row 4: look 71 + N, T0 + 368 s. The form with SAFE: as row 3 |
  | 35, rows 1, 3, 4; 36, row 2 | The numbers of questions and T0 + 108 s stand |
  | 69 | Form 1: 6 questions at the looks 0 to 5, the result found at look 6. Form 2: T0 + 226 s. Form 3: T0 + 100 s, 1 question |

- The rows with a wait that the designer did not touch were checked as well and are right as they stand: case 4 (first form), case 8 (steps 4 and 5), case 34 (both forms), case 47. No other case lets a wait of a watch pass; the first row of case 19 waits for a retry and sets the clock itself.

### P3

- F4: taken. K11, A19 (for the person), a line in section 8.
- F5: taken. LS1, third clause; section 12, the row of 200 E2; case 74.
- F6: taken. WA6, D14, A11.
- F7: taken. K4, A6.
- F8: taken but for `AdoptError::Take` and the count “each once” of AD10, which stay with the reading cases 59 and 57 (N4 below).
- F9: taken, all five points.
- F10, F11: nothing to design in 203; the rows of 204, 211 and 212 carry them.

## New findings

None at P0, P1 or P2.

### P3, for the backlog

- **N1. D8 is narrower than LS1.** D8 says “Certain means that the wrapper is known to be gone”. LS1, its closing sentence, and A4 also count a watch that ended because a look found a result that then does not read (case 72). LS1 is the statement and the cases follow it; D8 should add “or has written its result”. (`spec.md` D8, LS1; concept, “Process tracking”: “A result file exists: the step finished”.)
- **N2. K12 does not name the restart.** Under a storage that refuses for a whole watch, an attempt that ended is recorded as lost when its wrapper is gone, and that loss is certain: a step that is safe to restart is then run a second time (LS3). It runs after the first command has ended, not beside it, which is what `safe_to_restart` allows. K12 should say so. (`spec.md` K12, LS1, LS3, WA7.)
- **N3. A run of a removed space does not always answer `UnknownSpace`.** With AD4 and AD5 before AD3, such a run answers `NoRunState` or `Read` when its run state is missing or does not read. No case holds this and K8 does not say it. Nothing goes wrong: the marker stays either way. The designer of 212 should not take `UnknownSpace` for the only sign of a removed space. (`spec.md` AD3 to AD5, K8; cases 5 and 57.)
- **N4. Statements without an acceptance case.** `AdoptError::Take` (AD2) and the count “each once” of AD10 are held by reading only, because the frozen recording store can refuse neither a take nor a read. The developer's unit bench should hold `Take` if its store can refuse. (Review 1, F8.)
- **N5. A step that is recorded as lost can still have a living wrapper.** That is K1 (a wait that failed without an answer) and K3 (an early record of the time rule). Since F1 the daemon starts nothing for it, so the decision has moved to the resume of 208 and to the cancel of 204. The note for 208 in section 9 says it, and the notes bind nobody; two additions to the rows are in “For the board”.

## The six points of the main session

### 1. F1, F2 and F3

Closed, with the places above.

### 2. What the change opened

**Two commands of one step.** After iteration 2 the daemon starts a step that is safe to restart again on four ways, and on no other:

1. The wait of this engine answered `Ok` and no usable result is there (200 E4).
2. The wait failed, `is_alive` answers `Ok(false)`, and the read that follows finds no usable result (LS1, third clause).
3. A watch ended because `is_alive` answers `Ok(false)`, and the read of WA7 finds no usable result.
4. A watch ended because a look found a file at the result path, and the read of WA7 cannot use it.

On the ways 1 to 3 the wrapper is dead, which is the concept's condition (“No file and the process is dead”). On way 4 the file is there, and the wrapper writes it as its last act (200 E1; the rule of one writer), so its command has ended; the concept reads such a file as “the step finished”. So every restart follows a certain loss in the sense of the concept. A loss by the time rule, a loss of which nothing is known (WA5), a wait that failed without the answer “gone” and a look that the storage refused never lead to a restart.

What is left is only what the design records:

- **K11** is the one way on which the daemon itself starts a second command beside a first: a wrapper that was killed and left its command running. It applies to the ways 1 to 3. It is the concept as written and a question for the person (A19).
- **K3**, as reworded, no longer leads to a second command: what remains is a `lost` record that can be early.
- **K12** leads to a second run of a command that has ended, not to two at once (N2).

Two ways lie outside this task: a resume by a person of a step whose `lost` record is early (208; N5), and a file at the result path that the wrapper did not write, which breaks the rule of one writer.

**AD3 behind AD5.** The order is now AD1, AD2, AD4, AD5, AD3, AD6 to AD9. The first form of case 5 is unchanged, the second form is new and right, and K8, A17 and the reading case 57 follow. No other statement or case changes. The one side effect is N3.

### 3. The three things beyond the words of review 1

All three are acceptable.

- WA1 sends the two variants of `ReadStateError` for the workflow copy to “without a result”. `step_result` never answers them, and the side they fall on keeps the watch, which is the safe one.
- K12 is an honest limit of F2 and opens no second command beside a living wrapper (N2 for its wording).
- The sentence added to D8 agrees with F1 (N1 for the rest of D8).

### 4. The new cases

Cases 69 to 75 can each be written from the specification and the fixture alone, and each was worked by hand:

- 70: attempt 2 is lost at T0 + 100 s, the attempt before it is lost, so `a lost` and `run needs_attention`; 1 question.
- 71: `retry_at` lies in the past, so no sleep is pending; attempt 2 starts at T0 + 100 s. Second form: a second loss in a row, no restart, `is_alive` never asked.
- 72: look 0 finds the file and ends the watch without a question; `a waiting_for_retry` with `retry_at` T0 + 100 s, then attempt 2.
- 73: PAIR_SAFE has `a` not safe and `b` safe; the refused write `a lost` breaks the run, and `b waiting_for_retry` is written with no wait, as in case 42.
- 74: the one question of Q writes the result and answers gone; the read after it ends `a` as a success at T0 + 4 s.
- 75: `SECRET` of the frozen support file; the provider is asked once, for `a`.
- The three added rows of case 6 answer `Read`; the second form of case 5 answers `Finished(Success)`, because the write of the file store needs no configured space.

Every one of them runs in the test process under `pero_acceptance::within`, none waits for real time, and each ends on an event or on `end()`. None can only hang: where an engine breaks the rule, a case fails either by a comparison or by the watchdog of the harness. Cases 53a and 58a are a unit case and a reading case; they call a function or read the code and wait for nothing.

### 5. Sections 8 and 9 against the row texts

The lines of 204, 211 and 212 in section 8 and the rows 207 and 208 in section 9 hold the texts of review 1 word for word: each of the five texts was searched in `spec.md` as one fixed string and found once. The line of 304 has the addition of review 1; the lines of 205, 206 and 300 are those of iteration 1, which review 1 took as they stand. The two lines that section 8 adds “beside the rows” (the wall clock in the wrapper's timeout, K3; the group of the command, K11) are entries for the person and ask for no row. Section 9 says “304 waits for 204, 207 and 208”: that names no new dependency of 203's making; I did not read the board.

### 6. The entries for the person

The list of review 1 stands. See “For the person”.

## For the board

No row has to change for this approval, and no dependency changes. Two additions carry what F1 moved out of 203 (N5); each is one line.

**Row 208. Add:**

“From 203 design review 2: a step that 203 recorded as lost by the time rule, or whose state holds no process, cannot be asked about through `StepLauncher::is_alive`; its `lost` record can be early and its first command may still run (203 K3, and the note for 208 in section 9 of the 203 specification), so 208 says on whose word such a step starts again.”

**Row 204. Add:**

“From 203 design review 2: a step that 203 recorded as lost can still have a living wrapper (a wait that failed without an answer, 203 K1; an early record of the time rule, 203 K3), and a run that rests in needs attention can hold such a step; 204 says whether a cancel asks the recorded process of a lost attempt to stop before the cancelled state is written.”

## For the person

The nine entries of review 1 stand, and the board entry can be kept. None blocks development. What moved:

- Entry 3 (A4): the default of review 1, (b), is now the one that is designed. The other answer takes the second clause out of LS1 and turns the third form of case 22 and the last form of case 25 back into a restart.
- Entry 6 (`safe_to_restart` and a killed wrapper) now has a number: A19, with the limit K11.
- Entry 7 (the runs of a removed space, A17) is now marked for the person in both files; a run that is found finished loses its marker all the same.
- The entries 1, 2, 4, 5, 8 and 9 are unchanged. Entry 1 (A2) is still the one worth an answer before 211 is designed.

`docs/open-questions.md` marks seven entries for the person (A2, A3, A4, A5, A6, A17, A19); the entries 8 (the wall clock in the wrapper's timeout) and 9 (the unit bench, row `209-engine-unit-bench-bound`) are in section 8 of the specification. No assumption contradicts the concept.

## What was checked, and what was not

Run:

- `ls -d ~/.pero` at the start and at the end: it does not exist.
- `git log`, `git status` and `git diff` in the worktree of the task; the diffs were written to a scratch folder and read there.
- Searches in the tracked files, and the fixed-string search of point 5.
- Main has moved by one commit since the design (`2cc2ba2`, task 142, in `pero-config`). It removes nothing from that crate but comment lines and adds the space `system`; its specification says that no existing item changes. AD3 and case 5 do not depend on it.

Not run: no build, no test, no container, nothing on Linux, no `pero` binary; `df` was not needed. The probe of review 1 (ruling 5) was not repeated: section 4 of the specification, the interface, has no change in iteration 2.

Verified by reading only: the read of a document in the file store and `ReadStateError` (F2, TA4); the frozen support file of `engine_core` for the cases 73 and 75; the frozen files of `state_runs` for the names of TA3; every number in the table of F3 and in point 4.

Verified by nobody:

- The new cases and the reworded rows were worked by hand twice, by the designer and by me. None ran (U7).
- What a real system clock that is set forward or back, or a suspended machine, does to the time rule (U6). Since F1 no command is started on it.
- The three real-wrapper cases (U4) and the sizes of section 9 (U5), as in review 1.

## Left on disk

In the worktree of the task, under `target/`, which git ignores:

- `target/dr1-203/`: as review 1 left it, and one word diff of the specification that this review wrote there.
- `target/dr2-203/`: four diffs and five one-line text files of this review.

They can only be removed with `rm`, so they stay for the person, or go with the worktree. This review changed no tracked file but itself, so they are recorded here and not in `notes.md`.

## Ruling on the acceptance tests of step 2a
Ruling: changes requested

Ruled on: the tests of commit `d2acc2b`, the targets `engine_adopt` and `engine_adopt_real`. The verdict of this review, its first line, is unchanged: the design stays approved.

One change is asked, and it touches no test: the two `support.rs` copies go and the frozen originals are taken in with `#[path]`, as TA2 says. Every assertion of B stands. **After the change of A the tests stand and can be recorded as frozen. I need not see them again**; what the main session checks with git is at the end of A.

### A. `#[path]`, not a copy

The tests follow TA2 as written.

- TA2 of the approved specification says it in words: the module `support` is the frozen file `tests/acceptance/tests/engine_core/support.rs`, “taken in unchanged with `#[path]`, as `engine_hooks` does”. The acceptance tests are written from the approved specification, and no decision of anyone changed that statement.
- It is the convention of the repository. `engine_retries` and `engine_hooks` take in `../engine_core/support.rs`, and `engine_retries_real` and `engine_hooks_real` take in `../engine_core_real/support.rs`, each with `#[path]`. TA2 names only `engine_adopt`; for `engine_adopt_real` the same holds by that convention and for the same reason.
- A copy of a frozen file that can drift from its original is not acceptable here. The test cases define their fixture as “the fixture of `engine_core`”. A copy is a second frozen file of 1713 lines (and one of 400) that holds the stand-ins of the engine's seams; a reviewed change of the original, for example for a new method of a seam, would then have to be made and reviewed in three places, and a copy that was forgotten would still compile and would no longer be the fixture that the cases name.
- Nothing stands in the way: both copies are identical to their originals (`cmp` finds no difference, run by me as well), and neither original declares a submodule or names an item of its own target, so it can be taken in from another folder as the four targets above already do.
- The kit's own recording history stands. TA2 says that `engine_hooks/kit.rs` “may” be taken in; it does not have to be. The history of the kit does what 202 TK6 asks where a case counts the queries, and keeps the events at a query, which case 33 needs and the frozen kit of 202 does not have.

**The changes asked of the author, exactly:**

1. `tests/acceptance/tests/engine_adopt/main.rs`: the line `#[path = "../engine_core/support.rs"]` above `#[allow(dead_code)]` of `mod support;`, as `engine_hooks/main.rs` has it; and the sentence of the module comment that calls `support` “a copy, byte for byte” says that it is that frozen file, taken in unchanged (TA2).
2. `tests/acceptance/tests/engine_adopt_real/main.rs`: the same with `#[path = "../engine_core_real/support.rs"]`, and the same sentence of its comment.
3. `git rm` of `tests/acceptance/tests/engine_adopt/support.rs` and `tests/acceptance/tests/engine_adopt_real/support.rs`.
4. No other file under `tests/acceptance/` changes: no test, no kit.
5. Both targets run once more against the stand-in of the author, on the Mac, with the format check and the linter of the acceptance crate as before.
6. `notes.md`: the table of files, point 1 of “For the specification review”, and the sentence on case 10 (see B, last row).

**What the main session checks, with git alone:** the diff from `d2acc2b` under `tests/acceptance/` names exactly four paths, the two `main.rs` changed and the two `support.rs` deleted; and the diff of each `main.rs` is the one attribute line and the one sentence of the comment. The frozen files of 203 are then twelve: nine in `engine_adopt/` and three in `engine_adopt_real/`.

### B. The assertions beyond the words of a case

Every one is given by a statement, so an engine that follows the specification passes it. None has to go.

| Case | The assertion | Given by | Ruling |
| --- | --- | --- | --- |
| 12, second row | Attempt 1 of the written `a waiting_for_retry` keeps the process P1 | 200 E6: “`invocation` and `process` stay as they were”, which holds for a watched attempt through WA7 (the end sequence of 200 5.7 from E2, one write). The author cites 200 T3, which is about `log_stop`; the statement is E6 | Stands |
| 23, rows 1 and 2 | `end()` is `Ok(NeedsAttention)` | LS1 second clause and LS4; 200 L1 and L5; 202 CL2 and CL8 (neither workflow has an entry) | Stands |
| 23, rows 3 to 5 | `end()` is `Ok`; the last event is `run success`, `run success`, `run failed` | CT8 (a watched entry is written `lost`, the close goes on and ends with the finished state); 202 CE7 (a lost entry changes neither the verdict nor the status); 202 CL1 with 200 F1 (the verdict follows the steps); 200 F3 | Stands |
| 24; 25, rows 1 to 4 | `end()` is `Ok(NeedsAttention)` | LS4 (the step of ONE is not safe to restart, so also the certain loss of row 2 of case 25 is `lost`); 200 L1, L5 | Stands |
| 40, rows 2 to 4 | The writes after the last `a running` are exactly `a lost`, `run needs_attention` | LS1 third clause, LS2, LS4; 200 L1 (the run state follows the step at once), L2 (nothing starts), L5; 202 CL8 (SAFE has no entry and the fixture no default command). The number of `a running`: 200 A5 and A6 | Stands |
| 69, second and third form | `end()` is `Ok` | LS4, 200 L5, which give `Ok(NeedsAttention)`; the test asserts less | Stands |
| 10 | Only the first run write is compared | Every word of the case is asserted. The test compares `run running` with the seeded state with the status changed, so `started_at` is T0, as the case says and 200 O1 gives. The sentence of `notes.md` that says “T0 + 100 s” is a slip of the notes, not of the test | Stands; the notes are corrected |

**What I read.** Every line of the twelve files that are not copies: in `engine_adopt/`, `main.rs`, `kit.rs`, `adopting.rs`, `take_up.rs`, `time_rule.rs`, `closes.rs`, `lost.rs`, `functions.rs` and `later.rs`; in `engine_adopt_real/`, `main.rs`, `kit.rs` and `cases.rs`; about 5150 lines, each test against the text of its case. The two `support.rs` were not read again: they are their originals.

**Further assertions of this kind that the author did not list.** All are given, and none has to go:

- A whole document is compared where the case names one member of it: `run running` in case 10 (200 O1); the one run write of the cases 12 (first row), 13, 22 (second form) and 27 (the exact list of events and 200 F2); the whole attempt 1 in case 12, second row (the table of 200 E3, E6, T2).
- An exact count where the case says that an event is there: one `drop a` in case 43 (200 A8), one `drop run` in case 20 (200 F3), one `a waiting_for_retry` in the first row of case 40 (LS3).
- `pending_sleeps()` is 0 right after `adopt`, before the test awaits, in the cases 14, 19, 35, 36, 69 and 71: the cases say “at any moment the test looks”, and `adopt` creates no sleep (AD10, D3).
- The cases 42 and 73 await `run needs_attention` and `a lost` between the two ends. That fixes the order that the action of the case gives and asserts an event that the case expects (200 O7, L1).
- Every test that ends an attempt first waits until the engine awaits `StartedAttempt::wait` of it (`Kit::launched`). 200 A6 gives it: after the write of the process “the engine awaits `StartedAttempt::wait`”.

I found no test that asserts something the specification does not give, and no row whose test differs from its case.

### The account of the author

Nothing in it changes the approval.

- It found no row of `test-cases.md` wrong for an engine that follows the specification. That agrees with the hand count of this review.
- **The fault that survives** (the cancel request checked after the reads of AD7 and AD8): a unit test of the developer is enough, and no case is owed. Whichever error such a run answers, the marker stays, nothing is written and the run is not held (AD11); only the variant differs, which 212 logs. AD6 lives only until 204 replaces it, and a frozen case on its order would be one more frozen test for 204 to change through a specification review. This is **N6 (P3)**: the developer adds a unit test, a run with a cancel request and without a context answers `CancelRequested`, and the code reviewer reads `adopt` for the order of 5.1, as the reading case 57 does for AD5 before AD3.

### What was run for this ruling, and what was not

- Run: `ls -d ~/.pero` at the start and at the end (it does not exist); `git log`, `git status` and `git diff --stat`; `cmp` of the two copies with their originals; searches and reads of tracked files.
- Not run: no build and no test. My scratch copy of design review 1 holds only the probe of the three trait methods, and has no `Engine::adopt`, so the new targets cannot compile against it; I wrote no engine and did not run the stand-in of the author again. The ruling on B rests on reading each test against its case and the statements; the runs (117 of 117 and 3 of 3, three times on the Mac and three times on Linux, and the 45 faults) are those of the author, as `notes.md` reports them.
- Nothing new is left on disk by this ruling.
