Verdict: approved

# Design review 2 of 201-engine-retries-check

Reviewed: `spec.md`, `test-cases.md` and `for-205.md` of design iteration 2 (commit `1826a33`), with `notes.md`, “Design, iteration 2”, and the section `## 201-engine-retries-check` of `docs/open-questions.md`, against `design-review-1.md`, `docs/concept.md`, `CLAUDE.md`, `tasks/200-engine-core/spec.md`, the merged code of `crates/pero-engine/src/` and the frozen tests of 200.

The design is cut to retries, as review 1 ruled. No P0, P1 or P2 finding is open. Three P3 findings go to the backlog.

## The findings of review 1

- **F1 (P0) and F2 (P2): closed for this task by the split.** 201 has no statement, no case, no public item and no dependency of the result check: `spec.md` and `test-cases.md` name `check_result`, `jsonschema`, CK and CR only to say that they are not in this task or where they point to `for-205.md`, and `CheckError`, `MAX_CHECK_BYTES` and `open_walked` not at all. Both findings stand at the top of `for-205.md`, in full, with the two ways, and the row 205 of the board carries them. They are open for 205, not for 201.
- **F3, F7, F9:** left with the check; `for-205.md`, part 2, lists each.
- **F4:** A1 names the consequence and has the choice (d); K12 says it. **F5:** K6 and A7 carry the example of the concept; A7 has the choice (c). **F6:** section 7 has two lists, binding and proposed; D21 and A16 agree. **F8:** K5 quotes the comment and names the contracts backlog. **F10:** K4 says it, and U5 is closed.

## Findings

None at P0, P1 or P2.

### P3, for the backlog

- **G1. No frozen case can fail for “the wait counts from the `ended_at` of the result”.** *Statements:* DL3 (“for an attempt that ended with a result, `ended_at` is `StepResult::ended_at`”), DL4, last clause (“not the time that passes between the end of the attempt and the write that records it”), A5. In every acceptance case the clock of the engine shows the `ended_at` of the result when the end is recorded: the fixture sets both to T0 + s s, and in case 27 both clocks show T0. Shown by a seeded fault: a prototype that computes `retry_at` from `Clock::now()` passes all of the cases 1 to 27. What holds the statement today is the unit case 28 (“from a step state and the settings alone”) and the code review against RT5; neither is frozen. *What would resolve it:* one test in which the result has `ended_at` T0 + 5 s and the clock shows T0 + 7 s when the wait ends, with WAIT2; expected `retry_at` T0 + 35 s and a pending sleep with that deadline. It is built from the public items of the frozen file (a result of the helper `result("a", 5, …)`, then `end_without("a", 7)`); I ran it: it passes against the prototype and fails against the seeded fault with T0 + 37 s. DL3 is exact, so such a test is written from the approved specification. See “For the board”.
- **G2. “Then” between two ends is an await, and three cases depend on it without saying so.** *Cases:* 15 (“attempt 1 of `b` ends …, then attempt 1 of `a` ends”, with “of which that of `b` is the first”), 21 (“the wait of `b` ends with no result …; then attempt 1 of `a` ends”), 24 (“`b` ends with code 0 …; then attempt 1 of `a` ends”). The fixture text says what a test awaits before it moves the clock, and says nothing for two ends in a row. No statement of 200 or of this task gives the order of two ends that reach the run task in the same poll; the merged code takes them in the order in which the waits were added, which is `a` before `b`. A test that ends both without an await between them would get `a waiting_for_retry` first in case 15, and `a waiting_for_retry` before `run needs_attention` in case 21, against the texts; in case 24 it would pass without testing HL2. That much is read from `pending.rs` and `run.rs`, not run. With the await (the event `b waiting_for_retry`; `run needs_attention`; the failed write `b success`) all three cases hold, and that is run. *What would resolve it:* one sentence in the fixture text; until then the note for the acceptance test author below.
- **G3. The pattern of command case 46 reads every line of the two folders, not the workflow texts alone.** *Statement:* TH11. A comment or a Rust member that ends in `check:`, `always:` or `notify:` is found too. The fault is on the safe side: the integration tester sees a line to read, and no workflow key passes unseen. The prototype targets of this review give no match.

## The five points

1. **The split is made as ruled.** Nothing of the check is left in 201 (above), and nothing of retries went into `for-205.md`: a whole-line comparison of design 1 with design 2 plus `for-205.md` leaves only lines that were reworded or renumbered. “Letter for letter” is true: the diff of `spec.md` between `9c01fc1` and `1826a33` has no changed line in RT1, RT3 to RT9, DL1 to DL3, WT1 to WT9, HL1 to HL4, GT1 to GT3 and LG1, and the diff of `test-cases.md` has none in the bodies of the cases 1 to 24 except the one sentence added to case 6. What was reworded (RT2, DL4, FR1, LG2, DS1, DS3, CN3, CN4, CN7, TH3, TH4, TH8) changes no meaning for retries.

2. **NC1 and NC2: stated clearly; the engine should neither refuse nor warn; the guard belongs where the binary is assembled, as a test.** Ruling below.

3. **The two differences from the board rows: the designer is right in both.** Ruling below.

4. **No new P0, P1 or P2 in the rewritten texts.** D22, D23, NC1, NC2, TH11, K13, A19 and section 8, “205”, agree with each other, with RT2, DL3, HL2 and WT9, and with 200 K3 and A12. Section 6, first row of the second table, which review 1 found wrong by F1, holds now: the write carries the decision of RT4 alone. `for-205.md` is a sound start for 205: F1 and F2 with the measurements and the two ways on top; the other findings and what the review confirmed; what 201 leaves (the place between 200 E2 and E3, no retry rule to add, the frozen tests that stand); how to read the old text; and the old text complete. It reaches main with the pull request of 201, before 205 starts.

5. **The test cases.** Every behaviour statement has a case: RT1 to RT9, DL1 to DL4, WT1 to WT9, HL1 to HL4, NC1, NC2, FR1, GT1 to GT3, LG1, LG2, DS1 to DS4; the numbers and kinds add up (25 + 2 + 6 + 5 + 8 = 46). The acceptance cases use the public interface only, no case waits for real time or depends on a permission, and I found no case that contradicts itself or its workflow. **The cases that nobody had run carry no risk for the acceptance test author:** I wrote all of the cases 1 to 27 from their texts against the two frozen support files of 200, taken in with `#[path]` and unchanged, and every one passes against a retries-only prototype (“What was built and run”). Each case can fail, with the one exception of G1: five seeded faults were each caught by the cases that name them.

## Ruling on point 2: a step with a `check`, until 205

- **It is stated so that it cannot be overlooked in the design:** NC1 and NC2 (5.5), D22, K13, A19, section 8 under “205” and “300”, the row `check_failed` of 5.7, `docs/open-questions.md` (A19 and the note for the rows 205 and 300), and the top of `for-205.md`.
- **It is not a finding against the concept** (“If the check fails, the step counts as failed”). It is what main does today (200 K3 and A12; the merged engine reads no `check`), and no `pero` binary holds the engine: only `tests/acceptance` depends on `pero-engine`, and 300, which assembles it, has 205 among its dependencies on the board.
- **The engine should not refuse such a workflow.** A refusal is product behaviour with a new error or a false reason, with cases of its own, which 205 would remove again; nobody can reach it before 300; and 200 did not refuse a workflow with `retries`, hooks or `check` either.
- **The engine should not warn.** The line would be written by a library that no binary links, and a case would then pin a line that 205 deletes.
- **Keeping the case out of the frozen tests is right.** A frozen case that pins “succeeds unchecked” would freeze a behaviour that is wrong in the product and would force a test change on 205. Unit case 33 and reading case 38 hold NC1 and NC2 and change with 205; TH11 and command case 46 keep the frozen targets free of `check`, hooks, `notify` and `safe_to_restart`.
- **What is missing is a guard that is checked and not only assumed.** Today the one thing between NC1 and a shipped daemon is a dependency on the board. See “For the board”, row 300: one end-to-end run whose `check` fails. With it an assembly without 205 cannot be green, whatever the board reads by then.

## Ruling on point 3: the board rows

- **(a) CN5 is not binding on 204: confirmed.** Review 1 listed it among the binding rules; that was too wide. CN5 says that a check which runs when the request comes is not interrupted and that its answer stands. That is true of a check on a thread and not of a check in a process of its own, which F1 names as the second way. 200 C11 gives the duty to the task that adds a wait, and the wait of a check is added by 205. So in row 204 the binding rules are CN1, CN2 and CN7; CN3, CN4 and CN6 are proposals; and CN5 moves to row 205.
- **(b) Row 300 keeps its dependency on 205: confirmed.** It is what review 1 ruled and what the board has. It gets one addition, below.

## For the board

- **201:** design approved at iteration 2. It goes to step 2a.
- **Row 204:** CN1, CN2 and CN7 of the 201 specification (section 7) bind; CN3, CN4 and CN6 are proposals that the design of 204 confirms or changes. CN5 is struck from this row.
- **Row 205:** it replaces NC1 and NC2 of 201, with unit case 33 and reading case 38, and adds as section 8, “205”, of the 201 specification says. It says what a cancel does with a check that is under way (200 C11); CN5 in `for-205.md` is the text for a check that cannot be interrupted. Whichever of 204 and 205 is designed second reads the other.
- **Row 300:** it keeps its dependency on 205. Its end-to-end tests hold one run of a workflow whose step exits with 0 and has a `check` that fails, and expect the step `failed` with the reason `check_failed`. The note of review 1 on the lightness tests stands.
- **Step 2a, G1:** the main session decides whether the acceptance test author adds the test of G1 to `engine_retries`, under case 6, whose checks name DL4. It needs no design round. If not, the finding goes to row 203, where an end that is recorded late is the rule.
- **Step 2a, notes for the acceptance test author,** from the prototype; none is a finding against the design except where G2 is named:
  - In the cases 15, 21 and 24 the test awaits the event that the first end brings before it ends the second attempt: `b waiting_for_retry`, `run needs_attention`, and the write `b success`, which the recording store lists although it fails (G2).
  - The frozen file `engine_core/support.rs` passes on neither `StateFile` nor `t0`: the new target imports both.
  - Case 14: `Fixture::accept` puts `HEAD` before its text, so the whole text of the case is accepted through `fixture.files` with a `NewVersion` that has the values of the fixture, starting from `Fixture::bare()`.
  - Case 23: `fail_write` fails the next write of that name, so it is set after the event `a waiting_for_retry`.
  - Cases 26 and 27: `stored_result` and `log_texts` of the frozen file `engine_core_real/support.rs` serve attempt 1 only. The result of attempt n is `step_result` of the store with n, and its log is `read_log` with a `RunLogRequest` whose `attempt` is n; both are public.
  - Case 27: the probe of `poll_until` cannot await, and the reads of the store do. `StateDocs::read` of the data root of the sandbox gives the step state without an await. Before the test reads the pending sleep of the engine's clock it may await `wait_for_pending(1)` through `within` (TH5).
  - `cargo clippy` gives no warning for the two new targets in this form, with `#[allow(dead_code)]` on the `mod` line.
- **Backlog:** G1 if it is not closed at step 2a, G2 (one sentence in the fixture text of a later design that builds on these cases), G3.
- **A hint for every session that builds a scratch copy and runs a real-wrapper target:** `--target-dir` alone is not enough. The harness builds `pero` with a cargo command of its own, which follows only `CARGO_TARGET_DIR`; without it that build lands in `target/` of the scratch copy. See “Leftovers”.

## For the person

Unchanged from review 1 for the retry half, as the designer marks them: A1 (which reasons are retried), A4 (no largest delay and no largest number of attempts), A6 (a waiting step holds no place of a pool), A7 (the output folder is kept between attempts) and A16 (what a cancel does with a waiting step). The questions of the result check went to 205.

## Also checked

- The assumptions A1 to A8, A15, A16 and A19 are in `docs/open-questions.md` under `## 201-engine-retries-check`; none contradicts the concept. The entries of the check left for `for-205.md`, and the section says so.
- Nothing of the second or third wave is built. The task stays inside `pero-engine` and two new test folders, adds no dependency, and fits one pull request: the prototype adds 64 lines to `run.rs`, 2 to `lib.rs` and a file of 20 lines, and removes none.
- Since the branch was cut, main has changed nothing in `crates/pero-engine`, `pero-contracts`, `pero-state`, `pero-wrapper`, `pero-config`, the acceptance harness and its manifest, the two frozen engine targets, the root manifest or the lock file.
- `Timestamp::MAX` is `9998-12-31T23:59:59.999Z`, as case 16 says. The unit tests of 200 already install a recording logger, so unit case 31 needs no dependency.
- The wording of case 19 (“after `run needs_attention` the events hold `drop ask a`”) is that of the frozen case 58 of 200.

## What was built and run

All on macOS, in a scratch copy of the tracked tree at `1826a33` under `target/dr2-201/` of the task worktree, with one build folder of its own; nothing in the worktree's own files, nothing in the main checkout.

The prototype is that of review 1 without the check: the decision of RT4 inside the one write of the end, the wait as a droppable request around `Clock::sleep_until(retry_at)`, the request of a due retry in the order of the file, `retry_at` cleared at 200 A5, and `retry_delay` in a file of its own. No manifest changed, and no type parameter, bound, trait or member of 200.

| Command, for the scratch copy | Result |
| --- | --- |
| `cargo test -p pero-acceptance --test engine_retries` | 26 passed: the cases 1 to 25, case 15 in its two forms |
| `cargo test -p pero-acceptance --test engine_retries_real` | 2 passed: the cases 26 and 27 |
| `cargo test -p pero-acceptance --test engine_core --test engine_core_real` | 72 and 8 passed, the frozen files unchanged |
| `cargo test -p pero-engine --lib` | 44 passed |
| `cargo clippy -p pero-acceptance --test engine_retries --test engine_retries_real` | No warning |
| The search of command case 46 over the two prototype folders | No match |
| `pgrep -fl "pero wrapper"` after the runs | Nothing |

Seeded faults, each alone in the scratch copy and taken out again; the last run without a fault passed.

| Seeded fault | Cases that failed |
| --- | --- |
| `retry_at` counted from the clock of the engine | None of the cases 1 to 27 (G1). The extra test of G1 fails |
| `retry_at` not cleared at 200 A5 | 1 |
| The due retries not put in the order of the file | 15, in its form with the recording gate. The form with `Unlimited` passes: the permits of one poll are put in order by 200 O5 |
| `stopped` retried | 7 |
| A wait started in a run that needs attention | 21 |
| One attempt too many | 2, 3, 10, 12, 14 |

This closes U8 of the specification for a prototype on macOS. Not run: anything on Linux; `scripts/check.sh`; the whole acceptance crate. The tests are my reading of the cases, and the prototype is one engine that meets them; the acceptance test author and the developer write their own.

## Leftovers

- `target/dr2-201/` in the task worktree, ignored by git: the scratch copy `ws/` with the prototype and its two test targets, the design files of iteration 1 and three diffs, a copy of the board for reading, and eleven small output files. Its build output was cleared with `cargo clean`.
- **A correction to review 1.** Its hand-back and its note in `notes.md` said that both build folders were cleared. A third was left: `target/dr1-201/ws/target`, about 0.8 GiB, made by the build of `pero` that the harness starts for a real-wrapper target. It was found and cleared with `cargo clean` in this iteration. `target/dr1-201/` now holds sources and five output files only.
- Both folders can only be removed by hand.
