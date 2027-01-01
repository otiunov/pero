# 203-engine-rerun-attention: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, this file, and the section `## 203-engine-rerun-attention` of `docs/open-questions.md`. The tree is main `1b86457`.

### What the design decides, in short

- **The row is split** (spec, section 9). 203 keeps the engine's side of the adoption of a run after a restart, lost steps with `safe_to_restart`, and the list of runs that the engine holds. Rerun from a step is proposed as `207-engine-rerun-reuse`, resume as `208-engine-resume`. The critical path stays 203, 204, 212.
- **One new method of the engine**, `Engine::adopt(&RunRef) -> Result<Adoption, AdoptError>`; three trait methods with a body (`StepLauncher::is_alive`, `Gate::run_again`, `Gate::step_again`); three functions and two constants (`lost_after`, `waits_until_lost`, `restart_after_loss`, `WATCH_POLL`, `LOST_ROOM`); one new error enum. No contract changes, no new dependency, no new type parameter.
- **No frozen test changes.** There is no `frozen-change.diff`.

### Where the design does not follow the words of the row

One point, and the design reviewer may rule it the other way (spec D6, A10, K3).

The row asks that the rule RC1 “measures its time with one sleep of the clock for the sum … not by comparing two readings of `now` (a clock step or a suspend would end it early)”. The finding behind it (200 design review 2, finding 1) took the sleeps of the clock to be timers that do not follow the wall clock. Reading `crates/pero-platform/src/clock.rs` showed otherwise: a sleep of `SystemClock` is a deadline on the wall clock, read again at least every 30 seconds, so that it “notices a step of the system clock and a machine that was suspended”. With that clock, one sleep for the sum is itself ended early by a clock that is set forward. The design keeps the aim and changes the means: the time is counted in the waits of two seconds that the watch makes anyway. Case 24 of `test-cases.md` holds the property on the test clock.

What no design inside the engine can close is in K3: the wrapper holds its timeout as a moment on the wall clock, so a system clock that was set back while no daemon ran makes the wrapper's timeout later than the engine counts. The assumption A4 gives the person the cheap way out (a loss by the time rule never leads to a restart by the daemon).

### The notes of the row and of 202 code review 1

Spec, section 13, answers each. Of the two branches of `crates/pero-engine/src/run/close.rs` that 202 code review 1 found without a test: the start of an entry that already has a state is held by the cases 26, 31 and 33; an attempt of an entry with a number above 1 cannot be reached by this task either and passes to 208.

### For the design reviewer: where a ruling may be wanted

- The split, and whether 208 should be designed before or after 204 (spec, section 9).
- D6 and A10, above.
- A4: whether a loss by the time rule may lead to a restart by the daemon.
- CT5 and K4: a run found at rest in needs attention is not decided again, at the price of a notification that can be lost in one window.
- WA5 and K5: a command of yesterday's default list that today's list does not have is recorded as lost at once when its process cannot be asked.
- RG4: the run permit of a run at rest is held by the engine (200 A18, answer (a)); with answer (b) RG4 and TU1 change.

### For the acceptance test author

- The target `engine_adopt` takes the frozen `tests/acceptance/tests/engine_core/support.rs` in with `#[path]`, and may take `tests/acceptance/tests/engine_hooks/kit.rs` in the same way; both stay unchanged (TA2).
- The kit needs a launcher of its own (TA5) and a gate of its own (TA5a): the frozen recording gate cannot tell `run_again` from `run`, because it overrides neither.
- Read in the code, not run: a second `FileStore` over the same data root owns nothing, so `take_run` answers `Taken` for a seeded run; `create_run` checks the hash of the workflow bytes and does not read them, so a run can be created from bytes that no check accepts (case 6); the state file of a run is `run.json` in its folder, as the frozen cases 79, 81 and 82 of `state_runs` use it.
- Taken from 202 and not read again: that the first write of the state of an entry makes its folder.
- Every number of waits in the cases is also the answer of `pero_engine::waits_until_lost`; a test takes it from there and compares it with the number of the case.

### For the main session

- The two proposed rows are in the specification, section 9, and in `docs/open-questions.md`, each as one line.
- What 203 leaves to 204, 205, 206, 211, 212, 304 and 300 is in the specification, section 8, one line each.
- The unit bench of `pero-engine` still has no wait that gives up (202 code review 1, finding 5). This design adds no unit case that waits. A watchdog for the bench needs real time and so a ruling on `CLAUDE.md`, “Clock”; it is proposed as a small task of its own.
- Questions for the person, with their defaults: A2 to A6 of the specification, section 15.

### What was run, and what was not

- Run: `ls -d ~/.pero` at the start and at the end (it does not exist); `git status` and `git log` of the worktree; searches in the tracked files of the worktree. Nothing else.
- Not run: no build, no test, no prototype, no container, nothing on Linux. `df` was not needed, because nothing was built.
- Verified by reading, and listed in the specification, section 16: the ownership of the file store, the clocks, the wrapper's timeout, the order of the futures of a run task, the frozen cases that touch the run permit.
- Verified by nobody: that the three trait methods with a body compile against every frozen stand-in (reasoned from the language); the three real cases; everything K3 says about a real system clock; the sizes of section 9.

### Left on disk

Nothing beside the committed files. No scratch folder was created under `target/design1-203/`, and no build folder.

### Slips of the rules

Two small ones, with no effect.

- One search named a file that does not exist (`crates/pero-wrapper/src/run.rs`) and ended with an error of the search tool; nothing followed from it.
- One `git diff --output=…` named a scratch file directly under `target/` and not under `target/design1-203/`. The worktree has no `target` folder, so git refused and nothing was written. The command was not repeated in another form.

## Design 2

Design iteration 2, after `design-review-1.md` (verdict: changes requested; three P2 findings, eight P3). Changed: `spec.md`, `test-cases.md`, this file, and the section `## 203-engine-rerun-attention` of `docs/open-questions.md`. Where this section and the notes of iteration 1 above differ, this section holds.

What the review confirmed is unchanged: the interface of section 4, the split, and the count of completed waits for RC1. No statement lost its number, and the cases 1 to 68 keep theirs: the new cases are 69 to 75, a statement that moved kept its number (AD3), and there is no assumption A18, so that none is mistaken for the open question A18 of 200.

### The P2 findings

**F1. A loss by the time rule counted as certain.** Resolved as the review says: the choice (b) of A4 is the default.

- `spec.md`, LS1: written as three numbered clauses. The second is new: a loss whose watch ended because the time is up is never certain. The closing sentence names what is certain (a wait that answered `Ok`; a failed wait with the answer “gone”; a watch that ended by the answer “gone” or by a look that found a result) and what is not.
- D8: one sentence added (a loss inferred from the time that has passed is not certain); the decision is as it was.
- K1: names the time rule beside the failed wait, and what that costs. K3: reworded under a new heading, “The time rule can record a loss too early”: what remains is a `lost` record that can be early, never a second command; the third way of the review (a wrapper seen alive at one look and not askable at the next, WA4) is a bullet of its own. WA4 itself is unchanged.
- Section 6: the row of the table is split in two (“the wrapper gone”; “a process that cannot be asked, the time up”). Section 13: the answer on RC1 says it.
- A4, in `spec.md` and in `docs/open-questions.md`: the default is turned, with the reasons; it stays a question for the person. What the other answer changes is said in both places: the second clause of LS1, and the two forms of the cases 22 and 25 below. In `docs/open-questions.md` the choices keep the letters of iteration 1, so (b) is now “as assumed”.
- `test-cases.md`: the third form of case 22 is now `a lost`, `run needs_attention`, with nothing launched. Case 25 has one more form, the third row with SAFE, which is the third way of the review. Case 58a (reading) asks that such a loss reaches `restart_after_loss` with `certain` false.

**F2. A look that answers a storage error ended the watch.** Resolved as the review says.

- `spec.md`, WA1: a look *finds a result* for `Ok(Some)`, `ReadStateError::Document` and `ReadStateError::Misplaced`; every other answer, `ReadStateError::Storage` among them, is a look *without a result*. WA2 and WA4 are worded with that term. WA7: at the read after the watch, 200 E4 holds unchanged. WA12 and AL2: the refusal is logged once for an attempt. LS1: certain “because a look found a result”.
- Section 6 has a row for it; section 12 a row for 200 E4; K12 is the limit it leaves (a storage that refuses for the whole watch); A20 is the assumption, also in `docs/open-questions.md`. TA4 says how a test makes such a result: an empty directory at the result path, which the frozen case 59 of `state_runs` already holds to be a failure of the storage.
- `test-cases.md`: case 69, in three forms. The first is the case the review asks for, with a safe step, so that a wrong engine is seen to start a second command. The second lets the time rule decide (no process). The third holds that the process is still asked after a refused look. Case 53a (unit) and case 58a (reading).

**F3. “A wait of the watch passes” left the look unmade.** Resolved in the fixture and in the rows.

- `test-cases.md`, the fixture: the entry says that the look after a wait is made only when the test awaits again, and counts the looks from 0. A new entry, “The engine has looked”, is one more `wait_for_pending(k)`, with three rules: before a change of anything that a look reads; before a comparison while a watch goes on; and never where the look ends the watch, where the test awaits the expected event or `end()`. `spec.md`, TA6, says the same.
- Every row with a wait was read again against it, not only the seven of the review. The numbers of all of them stand as the review found them; what changed is that the order is now written into the rows:
  - Case 4, first form; case 8, steps 4 and 5; case 34; case 47: already awaited `wait_for_pending(1)` before the change. Unchanged.
  - Case 13: “the engine has looked” after the adoption and after the 70 waits; the count of 71 questions is explained by the looks 0 to 70.
  - Case 17, fourth row; case 18, third form: “the engine has looked” before the result is written.
  - Case 22: first and third form before the last wait; second form before the result is written, with `ended_at` of the run added (T0 + 122 s).
  - Case 23, every row; case 24: “the engine has looked” before the last wait.
  - Case 25, all four rows: the order is written, and each expectation names the look at which it happens.
  - Case 35, rows 1, 3 and 4; case 36, row 2: the same; row 4 of case 35 and row 2 of case 36 got the number of questions, and row 2 of case 36 its `ended_at`.
  - The cases without a wait of a watch (1 to 3, 5 to 7, 9 to 12, 14 to 16, 19 to 21, 26 to 33, 37 to 46, 48) were read as well: none of them lets a wait of a watch pass, so nothing in them depends on the order. The first row of case 19 waits for a retry, not for a watch, and sets the clock itself.

### The P3 findings

Taken:

- **F4.** K11 (a wrapper that is gone is not a command that is gone), the assumption A19 for the person, in both files, and a line in section 8 for the main session.
- **F5.** LS1, third clause: after a failed wait and the answer “gone” the result is read once more, and that read decides. Section 12 has the row for 200 E2. Case 74.
- **F6.** WA6 and D14: the timeout of every entry is `workflow.hook_timeout(hook)`, as its start uses it. A11 in `docs/open-questions.md`.
- **F7.** K4 and A6 say that the window lasts as long as the first notification command waits for a place.
- **F8.** Case 70 (LS2 across a restart), case 71 (TU6 for what LS3 writes), case 72 (a result that does not read, for a safe step), case 73 (LS5 in a broken run), case 75 (AD12, the secrets), and three rows of case 6 (`Read` for the context, the workflow copy and a step state). Case 57 says that the count “each once” of AD10 is held by reading alone.
- **F9.** All five points. D3 and A13 name the one write of AD5. AD8 says that a state of a step the workflow does not have is not checked, not watched and never written. AD3 stands behind AD5, with its number kept, so a finished run of a space that is not configured loses its marker: case 5, second form; K8; A17; case 57. RG6 asks for the documentation of `with_gate` and `with_history` (case 60). RG4 has the note for the developer on the permit held without its type.

Left:

- **F8, `AdoptError::Take`:** no acceptance case. The frozen recording store cannot fail a `take_run`, and making the file store fail it would rest on how it is built. It stays with the reading case 59 and with a unit test if the bench of the developer has a store that can refuse.
- **F10 and F11:** nothing to design here; the rows of 204, 211 and 212 carry them. Section 8 of the specification now repeats the texts of the review for those rows, and K8 says what a refused run is left with.

### The board

Section 8 and section 9 of the specification follow the texts of design review 1: the lines of 204, 211 and 212 are its texts; 304 has its addition; the rows 207 and 208 stand as it words them, so 208 depends on 203 and on 204, and 304 waits for 207 and 208. The unit bench is named as the row `209-engine-unit-bench-bound` in sections 8, 9 and 10.4 and in `docs/open-questions.md`.

### Where I do not follow the review

Nowhere: no P2 is left open, and nothing of the review was refused. Three small things go beyond its words, for the reviewer to check:

- WA1 also sends the two variants of `ReadStateError` for the workflow copy to “without a result”. `step_result` never answers them; the rule is that only what says “the file is there” ends a watch.
- K12 records what F2 leaves: under a storage that refuses for a whole watch, an attempt that ended is recorded as lost once its wrapper is gone.
- The review says that D8 can be left as it is. It got one sentence, which changes nothing of the decision.

### For the acceptance test author, in addition

- “The engine has looked” is part of the kit: one more `wait_for_pending(k)`. The function that lets n waits pass does not end with it, because the last look of a case often ends the watch.
- A result that the storage refuses is an empty directory at `AttemptFiles::result_file`; the test creates the attempt folder first and removes the directory with `std::fs::remove_dir` before it writes a result.
- The names `state.json` and `workflow.yaml` are those that the frozen files of `state_runs` already use (TA3).
- Case 75 uses the frozen workflow `SECRET` of `engine_core/support.rs` and values of its own, which hold `not-real`.

### What was run in iteration 2, and what was not

- Run: `ls -d ~/.pero` at the start and at the end (it does not exist); `git status`, `git log` and `git diff` of the worktree; searches and reads in the tracked files of the worktree.
- Not run: no build, no test, no prototype, no container, nothing on Linux; `df` was not needed.
- Verified by reading for this iteration: `ReadStateError` and the read of a document in the file store; the frozen case 59 of `state_runs`; `Workflow::hook_timeout`; the frozen workflows `DIAMOND` and `SECRET`; the recording store, which records a failed write and cannot fail a read or a take; 200 Z1 and 201 HL2 for case 73.
- Verified by nobody: the new cases and the reworded rows were worked by hand and did not run. That a read of a directory answers a failure of the storage is held by a frozen test, not by a run of mine.
- The probe of the reviewer in `target/dr1-203/` was not read and not written.

### Left on disk, and slips

Nothing of mine is left on disk beside the committed files; no scratch folder was created under `target/design2-203/`. No slip of the rules in this iteration.
