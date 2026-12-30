Verdict: changes requested

# 151-api-runs: design review 1

Reviewed: `spec.md` and `test-cases.md` at 856bca3 (design 1), with `notes.md` and the section `151-api-runs` of `docs/open-questions.md`. Iteration 1 of at most 3, so there is no earlier finding to check.

Two P2 findings are open, and both are small to resolve: one case is missing, and one list of notes is incomplete. Nothing else stands in the way. The model of the list, the values and the split hold (below).

## Findings

### P2

**1. Unusable addresses outside the scope of a request: no case can fail.** `spec.md`, RL2 and RL6 (both *frozen*) and RC3; 013, B5 and B9; 016, B21; `CLAUDE.md`, “Design rules” (the daemon acts only within the spaces the caller has access to); the role check “the test cases cover every behaviour statement”.

RL6 takes as candidates “the unusable addresses of the scope”. No case of any kind has more than `S` unusable addresses outside the scope of a request, and a seed with `S` or fewer unusable addresses in all leads to the same answers whether they are counted or not. So a stub that keeps the scope for runs and forgets it for unusable addresses passes all 39 cases of kind A and unit case 46. I ran two such stubs against my reading of every list case (section “What was run”): one counts the unusable addresses of every space, the other those of every workflow of the space that the request names. Both survive, with the slack of today and with 0, 1, 3, 5 and 32: where a seed has an unusable address outside a scope, the case checks the walk rule alone, and a wrong cut keeps that rule.

What such a stub does: it cuts an answer for a caller because of addresses in a space where the caller has no level, and the `next` of that answer is one of those addresses. Measured on the seed named below, which has `S + 1` unusable addresses of `system` right after `XR`: `list(alice, {"limit":1})` answers runs `[XR]` with a `next` in `system`, where RL6 gives `next` `XR`. The clients are built against this double, and 013, B5 says that such a caller learns nothing of the space.

To resolve: one case more, or a part of case 28 or 29, on a seed with more than `S` unusable addresses (a) in a space where the caller has no level and (b) in another workflow of the space that the request names, each group between runs of the scope in the list order. For the request whose scope they lie outside, every answer is full or the end, and every `next` is the last run of its answer; for `carol` without a space the answer is cut. I checked one such seed with my model for the slack 1, 2 and 3: `RUNS`, `S + 1` unusable addresses of `system` after `XR`, and `S + 1` of `nightly-sync` of `team` between `PB` and `PA`. `list(alice, {"limit":1})` and `list(carol, {"space":"team","workflow":"portal-export","limit":1})` tell both wrong stubs from the right one. Two sentences would close it in the specification: in RC3 or RL6, that no `next` names an address outside the scope; and `walk` bounded by the addresses of the scope plus one, as RL8 says, where it is now bounded by those of the whole seed.

**2. The notes addressed to “151” are not all passed on.** `spec.md`, D17, section 12 (the note for the main session, and the notes for 158, 159 and 300) and A12; `docs/open-questions.md`, point 2 for the person (“the notes that four merged specifications address to 151”); `CLAUDE.md`, “Process” (sessions share no memory, so a note that no specification passes on is lost).

The decision itself is right (point 2 below). But section 12 is the only record of what moves away from this task, and it names 021 (151.1 to 151.4 and 151.6), 114 (section 12), 112 (N1 to N6) and 110 (section 12) and no other. A search of `spec.md`, `notes.md` and the open questions finds none of these, which merged specifications also address to “151”:

- **113, section 12, “151, 212 and the dashboard”.** A run can disappear between a page of the list and the request for it, and between two files of one request (`run_state` answers, then `workflow_copy` answers `CopyMissing`); all of it is “not found” and no fault. This is for the code that answers `run_show` and `run_log` from the store, so by A12 for 300. It matters, because 110, section 12, which the design does pass on, says that a `ReadStateError` is `internal`, and `CopyMissing` is a `ReadStateError`: whoever builds `run_show` needs both notes.
- **150, section 12, “151”, and A11 of 150.** The server limits no answer, so the command keeps an answer of `run_log` within its `LogBudget`, and no command waits for an event. With it comes the recommendation from 110, design review 1, finding 8: a list leaves a damaged entry out and the backend logs it, and `run_show` of a damaged run is `internal`. For 158 as far as the stub goes, and for 300. The row “150, section 12” of `notes.md` answers another matter, the bounded waits of the tests.
- **112, N7, “151 and 161”**, and the entry of 112 in the open questions that ends “For 151 the call is then `not_found` and not `invalid`”. A reused step has no attempt and its log is `not_found`; a missing log of an ended attempt is `not_found` before the position is looked at. For 158 and for 300. Section 12 stops at N6.
- **101, section 12 and its open question, “151 and 200”.** A parameter value given at the start can hold a NUL, `ParamDef::check_value` does not refuse it, and it must be refused before the environment is built. For 159, whose `run_start` checks the parameters; the note for 159 names `check_value` and not this. 200 stays named for the engine.
- **013, section 11, and 015, section 12, “151 to 153”.** Bytes that the mask holds back, and a text that may hold escape sequences. For 158, for its fixtures; the clients stay named.

To resolve: name each under 158, 159 or 300 in section 12, and correct “four merged specifications” in A12 and in the point for the person.

### P3

**3. A mark replaced by a run is checked only through its readers.** RS7 and RV2; cases 7 and 12, step 6. Both cases look at `run_seed` and `run_show` after the replacement and not at the whole value. A seed or a stub that keeps the mark beside the run passes. Add `BASE.unusable_run(&Q1).run(R_Q1) == BASE.run(R_Q1)` to case 7, and the equality of the snapshot with the one before with `.run(R_DEAD)` applied to case 12, step 6.

**4. Two checks pass when they did not run.** Cases 51 and 52 (kind C), for RC4, RG2 and FS2. A `grep` that “finds nothing” gives the same result for a path that is mistyped or moved. Case 50 shows the form to follow: it has a second count that must be above 0. State the exit status that is expected (1, not 2), or add a line that must be found.

**5. `set_run` and 154, V3.** `spec.md`, RV2 and section 10, point 2; 154, 5.6. That section keeps “`snapshot()` equals the seed as long as no command has changed the state”, and `set_run` is no command. The reading of the design is sound and no frozen test of 154 or 156 calls the function. Say it where a reader of 154 will meet it, for example in the doc comment of `Stub::snapshot`.

## The split (point 1)

**Agreed. The board lines may change as section 11 proposes:** the scope text of 151, the two new lines `158-api-stub-run-log` and `159-api-stub-run-changes`, each depending on 151, and 152 depending on `158, 159, 155`. 153, 155, 161 and 300 keep their lines. Neither finding above moves anything between the three tasks, so the change need not wait for iteration 2.

- **Size.** The measurements of section 11 are right: 1 354 lines of the stub, 1 687 of unit tests, and 2 734 plus 2 785 of acceptance tests for 154 and 156. 151 as designed has 39 cases of kind A, against 59 and 38 there, and fits one pull request. 158 is one command with a contract of its own. 159 is the largest of the three, with four commands and sixteen cells; its own design may split it again.
- **Dependencies.** The ids 158 and 159 are free. 152 is the only task that names 151 today. 158 and 159 need nothing of each other: a log of a run that a command created is a run without an attempt, which 013, B12 already answers.
- **Nothing falls between.** `run_list` and `run_show` are here; `run_log` with 013, B12 to B20 and the cut forward read of note 151.5 is 158’s; the four changing commands with 016, B31 to B33 for a new run, the clock and the entropy are 159’s. What does fall outside all three is the daemon’s side, which is point 2.
- **For the main session.** 158, 159 and 155 all edit the list of `not_served!` and the two lists of RU1; the second to merge updates its branch. When the lines of 158 and 159 are written, give them the notes of finding 2.

## The other points of the launch message

**2. A12: is this code 151’s?** No, and the design is right. 013, section 11 gives it to the assembly: “300: implements `Handle<C>` for every command by joining the access check, the state store and the engine”. 013 heads B9 to B20 with “the stub of 151”, and 154 names this task “the seven run commands of the stub”. The concept has the API part depend on the contracts alone and the assembly replace the stubs, and `pero-api` does not depend on `pero-state`. Whether 300 keeps the read side or a task of its own takes it stays the person’s decision. Not every note is passed on: finding 2.

**3. A8 on A2 of 114: safe to freeze?** Yes.
- The cut answers are in the contract that is merged: 021 reworded B11, and RL6 is the page of 114, HO3 and HO4, with another number.
- The cases build every seed from the constant. My model holds all of them for the slack 0, 1, 2, 3, 5 and 32.
- If the person refuses A2 of 114, the cost is bounded and named: cases 24 to 28 and parts of 23 and 29, through a specification review, and one small task. A client that handles a cut page stays correct against a daemon that never cuts.
- The dependency is recorded in A8, in the points for the person and at the end of `test-cases.md`.

**4. The values.** All 36 named texts of `test-cases.md` (33 JSON documents and 3 workflow texts) are byte for byte what my own program gives. It has builders of its own, written from RS1 to RS5 without the designer’s prototype, over the contract types of the branch head. So the caveat of the designer is answered: a second reading of the builder statements gives the same documents. The list model is confirmed by a model of my own, below.

**5. Can the cases fail?** 23 of 25 wrong stubs of the list are caught by cases of kind A. The two that survive are finding 1, and finding 3 is a smaller gap of the same kind. The “did not run” rule holds for kind A:
- No case has a skip path. Cases 38 and 39 seed the user id of the test itself, as cases 56 to 59 of 154 do, which run on the Linux check.
- `list` and `show` fail on any status outside the five of 5.6, so a stub that does not serve a command fails every case.
- `call` fails on a pending future, and `walk` is bounded.
- Case 57 asks for the same list of tests three times.

It does not hold for two checks of kind C: finding 4.

**6. Compatibility.**
- **019.** `git diff e03e266 main` changes `StepResult` and adds `LogStopCause` in the state contract. `RunState`, `RunContext`, `StepState`, `Attempt`, `Invocation` and `ProcessRef` are untouched, and no file under `crates/pero-api/`, `src/api/`, `pero-workflow` or `pero-access` changes. The design builds no `StepResult`. My program was built at the branch head, not at main (see “What did not run”).
- **155.** It shares `stub/mod.rs` and `tests/stub.rs`; RU3 takes the two written counts of `.await` out, so the two tasks no longer collide on a number.
- **157.** No shared file.
- **024.** One place builds an `Attempt`.

**7. Scope.** Nothing of the second or third wave. A1 to A13 are in `docs/open-questions.md` with the same numbers, and none contradicts the concept. No dependency is added, the task stays in `pero-api` and its own acceptance target, and no frozen line of 154 or 156 changes: the `grep` of section 10 finds nothing, as the design says. I added no entry to the open questions.

## What was run

All in the task worktree, each under a time limit, with output under `target/dr1-151/`.

- **The values.** A scratch crate of my own (`proto/`, 724 lines) with path dependencies on `pero-contracts` and `pero-workflow`. 140 checks, 0 failed:
  - the 36 named texts, byte for byte;
  - thirteen workflow texts read with `pero_workflow::parse` and have no finding of `check_bytes`, and each size and hash that `test-cases.md` states is right; `UNREAD` and `x` do not read;
  - the list order of the nine addresses of `RUNS`, and the run ids of `item(0)`, `item(1)`, `item(49)` and `item(499)`;
  - the 11 and 7 bad bodies of cases 15 and 38 are refused with 400, a body of `MAX_REQUEST_BYTES + 1` letters with 413, and 13 good bodies read with the limits 50, 1 and 500.
- **The list.** A model of my own in Python (`model/listmodel.py`), written from RL1 to RL9:
  - 101 expectations of cases 12, 15 to 30, 34, 35, 38 and 46 hold, for each of the slack values 2, 0, 1, 3, 5 and 32;
  - 013, B11, points 1 to 5 and the walk rule, by brute force: 9 841 lines of up to eight marks, limits 1 to 4, both modes, 747 952 single answers from every cursor, 0 problems;
  - 25 wrong stubs against the expectations: 23 caught by a case of kind A, 2 by none.
- **Finding 1** (`model/repair.py`, `model/scopecheck.py`):
  - the seed named there tells both surviving stubs from the right one, for the slack 1, 2 and 3; the walk rule holds over it for the five callers; of 74 `next` values of the right model none is outside the scope of its request;
  - over 436 seeds of `RUNS` with at most two unusable addresses anywhere, 130 800 walks of the two wrong stubs equal those of the right one, answer for answer, so with the slack of today `RUNS_U` and the seed of case 10 cannot show the fault;
  - the cases of kind A catch neither wrong stub for any of the six slack values.
- **By `git` and `grep`:** the search of section 10 over the two frozen targets (nothing); `git diff e03e266 main` (26 files, none in the folders that the design stands on); the measurements of section 11; the counts of the design (18 decisions, 48 statements, 39, 8, 5, 4 and 1 cases); every mention of “151” in the merged specifications and in the open questions, for finding 2; the board, read from the branch `board`.

## What did not run

- `scripts/check.sh`, a build of the workspace and every test target. The design changes no file under `crates/` or `tests/`.
- Nothing was built against main 18f3b9d: the branch stands on e03e266 and I was told not to merge. That the values hold there rests on the diff of point 6.
- The designer’s prototype: not run, and its source not read. Only its `Cargo.toml` was read.
- Nothing on Linux.

## Leftovers

`target/dr1-151/` in the task worktree, ignored by git, 748 KB in 30 entries: the Rust program and the three Python scripts with their output, and the text files of the searches. Its build output was cleared with `cargo clean --target-dir target/dr1-151/build` (341 MiB). `cargo clean` in the worktree clears the rest. The designer’s scratch under `target/design1-151/` was not touched. No process of this session is left (`pgrep -fl dr1-151` finds none).
