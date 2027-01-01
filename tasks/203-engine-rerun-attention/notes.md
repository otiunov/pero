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

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` after design review 2, before any code of this task exists. The branch was first updated with main 2cc2ba2; the merge was clean.

### Files

Two new targets, found by the acceptance crate from `tests/<name>/main.rs`; its manifest has no new line. No existing file under `tests/acceptance/` is changed, and nothing in `tests/acceptance/src/`. The files of this task are twelve: nine in `engine_adopt/` and three in `engine_adopt_real/`. The module `support` of each target is no file of its own: it is the frozen file of `engine_core` and of `engine_core_real`, taken in unchanged with `#[path]` (TA2; see “For the specification review”, 1).

| File | What it holds |
| --- | --- |
| `tests/acceptance/tests/engine_adopt/main.rs` | The modules of the target; `support` is `../engine_core/support.rs` |
| `tests/acceptance/tests/engine_adopt/kit.rs` | What the cases of this task need beside `support`: the workflows, the seeding of TA3, the launcher with `is_alive` and its script, the gate that records `run_again` and `step_again`, the recording history, the waits of TA6 |
| `tests/acceptance/tests/engine_adopt/adopting.rs` | Cases 1 to 9 |
| `tests/acceptance/tests/engine_adopt/take_up.rs` | Cases 10 to 21 |
| `tests/acceptance/tests/engine_adopt/time_rule.rs` | Cases 22 to 25 |
| `tests/acceptance/tests/engine_adopt/closes.rs` | Cases 26 to 36 |
| `tests/acceptance/tests/engine_adopt/lost.rs` | Cases 37 to 43 |
| `tests/acceptance/tests/engine_adopt/functions.rs` | Cases 44 and 45 |
| `tests/acceptance/tests/engine_adopt/later.rs` | Cases 69 to 75 |
| `tests/acceptance/tests/engine_adopt_real/main.rs` | The modules of the target; `support` is `../engine_core_real/support.rs` |
| `tests/acceptance/tests/engine_adopt_real/kit.rs` | The seeding with a real wrapper, through `pero_acceptance::launcher`, and the bounded commands |
| `tests/acceptance/tests/engine_adopt_real/cases.rs` | Cases 46 to 48 |

`engine_adopt` has 117 tests for 52 cases (1 to 45 and 69 to 75). `engine_adopt_real` has 3 tests for 3 cases (46 to 48). A case with several rows or forms is one test per row or form.

### The tests

`engine_adopt`, module `adopting`:

| Case | Tests |
| --- | --- |
| 1 | `case_01_a_run_that_never_existed_is_not_active`, `case_01_a_finished_run_without_a_marker_is_not_active` |
| 2 | `case_02_a_marker_that_a_creation_left` |
| 3 | `case_03_a_run_found_as_success_with_its_marker`, `case_03_a_run_found_as_failed_with_its_marker`, `case_03_a_run_found_as_cancelled_with_its_marker`, `case_03_a_refused_write_of_the_finished_state` |
| 4 | `case_04_a_run_that_the_engine_drives_is_held`, `case_04_a_run_that_the_engine_started_is_held`, `case_04_a_run_that_broke_is_adopted_again` |
| 5 | `case_05_a_space_that_is_not_configured`, `case_05_a_finished_run_of_a_space_that_is_not_configured` |
| 6 | `case_06_a_run_state_that_does_not_read`, `case_06_a_run_without_a_context`, `case_06_a_context_that_does_not_read`, `case_06_a_run_without_its_workflow_copy`, `case_06_a_workflow_copy_that_does_not_pass_the_check`, `case_06_a_step_state_that_does_not_read`, `case_06_a_step_without_a_state`, `case_06_a_running_step_without_an_attempt`, `case_06_a_waiting_step_with_an_open_attempt`, `case_06_the_first_state_in_the_order_of_the_file_is_named`, `case_06_an_entry_that_succeeded_with_an_open_attempt`, `case_06_a_run_that_lost_its_state_after_the_store_took_it` |
| 7 | `case_07_a_run_with_a_cancel_request_is_not_adopted` |
| 8 | `case_08_adopt_writes_and_asks_nothing_and_the_run_task_does` |
| 9 | `case_09_the_documents_of_the_run_are_its_source` |

Module `take_up`:

| Case | Tests |
| --- | --- |
| 10 | `case_10_a_run_that_was_created_and_not_admitted` |
| 11 | `case_11_a_run_that_was_admitted_under_a_gate_without_the_new_methods`, `case_11_a_run_that_was_admitted_under_the_gate_of_the_kit` |
| 12 | `case_12_an_open_attempt_whose_result_is_there`, `case_12_a_result_that_failed_is_retried`, `case_12_a_result_that_failed_fails_the_run`, `case_12_a_result_that_does_not_read` |
| 13 | `case_13_a_wrapper_that_still_runs_is_waited_for` |
| 14 | `case_14_a_wrapper_that_is_gone` |
| 15 | `case_15_a_wrapper_that_is_gone_and_a_step_that_is_safe_to_restart` |
| 16 | `case_16_a_result_that_arrives_while_the_wrapper_is_asked_about` |
| 17 | `case_17_a_chain_behind_a_failed_step`, `case_17_a_step_that_is_already_not_run`, `case_17_a_failed_step_beside_an_open_attempt`, `case_17_a_step_that_needs_two_failed_steps` |
| 18 | `case_18_a_safe_step_that_was_recorded_as_lost_stays_lost`, `case_18_needs_attention_is_written_before_the_watch`, `case_18_a_lost_step_that_a_daemon_did_not_get_to_answer` |
| 19 | `case_19_a_retry_in_a_run_that_needs_attention`, `case_19_a_retry_without_a_time`, `case_19_a_retry_whose_time_has_passed`, `case_19_a_retry_that_is_not_due_yet` |
| 20 | `case_20_two_open_attempts_under_a_gate_by_hand`, `case_20_two_open_attempts_under_a_gate_at_once` |
| 21 | `case_21_a_reused_step_and_a_state_that_the_workflow_does_not_know` |

Module `time_rule`:

| Case | Tests |
| --- | --- |
| 22 | `case_22_an_attempt_without_a_process_is_lost_after_its_time_and_not_before`, `case_22_a_result_that_arrives_within_the_time`, `case_22_a_safe_step_is_not_restarted_on_the_time_alone` |
| 23 | `case_23_the_time_of_a_step_with_the_default_times`, `case_23_the_time_of_a_step_with_its_own_times`, `case_23_the_time_of_an_entry_with_its_own_timeout`, `case_23_the_time_of_an_entry_with_the_timeout_of_the_defaults`, `case_23_the_time_of_a_default_command_of_the_space` |
| 24 | `case_24_a_clock_that_jumps_does_not_shorten_the_time` |
| 25 | `case_25_a_process_that_can_never_be_asked`, `case_25_a_process_that_is_gone_when_it_can_be_asked`, `case_25_a_look_that_finds_the_process_alive_does_not_set_the_count_back`, `case_25_the_count_begins_at_the_first_look_that_cannot_ask`, `case_25_a_safe_step_is_not_restarted_after_its_wrapper_was_seen_alive` |

Module `closes`:

| Case | Tests |
| --- | --- |
| 26 | `case_26_an_entry_that_did_not_start` |
| 27 | `case_27_a_finish_close_that_had_not_begun` |
| 28 | `case_28_a_finish_close_between_two_entries` |
| 29 | `case_29_an_open_attempt_of_an_entry_whose_result_is_there`, `case_29_an_open_attempt_of_an_entry_whose_wrapper_is_gone` |
| 30 | `case_30_a_failure_after_a_failure_is_not_reported`, `case_30_a_failure_after_a_success_is_reported`, `case_30_a_success_after_a_failure_is_reported` |
| 31 | `case_31_a_list_whose_first_command_has_run`, `case_31_a_notification_that_had_its_first_state`, `case_31_a_notification_of_an_attention_close_that_had_its_first_state` |
| 32 | `case_32_a_run_that_is_found_at_rest_in_needs_attention`, `case_32_a_run_at_rest_is_not_decided_again` |
| 33 | `case_33_the_hook_and_the_notification_of_an_attention_close`, `case_33_the_hook_of_an_attention_close_after_a_failure`, `case_33_the_hook_of_an_attention_close_that_had_its_first_state` |
| 34 | `case_34_an_attention_close_after_an_attempt_that_this_daemon_saw_end`, `case_34_an_attention_close_after_a_watch_and_an_earlier_failure` |
| 35 | `case_35_a_lost_entry_whose_wrapper_is_gone`, `case_35_a_lost_entry_whose_wrapper_is_seen_to_end`, `case_35_a_lost_entry_whose_process_cannot_be_asked`, `case_35_a_lost_entry_without_a_process`, `case_35_a_lost_entry_of_a_run_that_needs_attention_is_not_settled` |
| 36 | `case_36_a_default_command_that_has_run`, `case_36_an_open_attempt_of_a_default_command_with_a_process`, `case_36_an_open_attempt_of_a_default_command_without_a_process` |

Module `lost`:

| Case | Tests |
| --- | --- |
| 37 | `case_37_a_lost_step_that_is_safe_to_restart_is_started_again` |
| 38 | `case_38_a_second_loss_in_a_row_needs_attention`, `case_38_a_second_loss_after_a_wait_that_failed_is_not_asked_about` |
| 39 | `case_39_a_lost_attempt_uses_up_the_retries`, `case_39_a_failure_after_a_restart_is_retried_while_attempts_are_left` |
| 40 | `case_40_a_wait_that_failed_and_a_wrapper_that_is_gone`, `case_40_a_wait_that_failed_and_a_wrapper_that_lives`, `case_40_a_wait_that_failed_and_a_wrapper_that_cannot_be_asked`, `case_40_a_wait_that_failed_and_an_attempt_without_a_process` |
| 41 | `case_41_a_step_that_is_not_safe_is_not_asked_about_after_a_failed_wait`, `case_41_a_step_that_is_not_safe_is_not_asked_about_after_a_wait` |
| 42 | `case_42_a_safe_step_that_is_lost_in_a_run_that_needs_attention` |
| 43 | `case_43_a_run_at_rest_keeps_its_run_permit` |

Module `functions` (plain tests, no engine):

| Case | Tests |
| --- | --- |
| 44 | `case_44_restart_after_loss` |
| 45 | `case_45_lost_after_and_waits_until_lost_and_the_constants` |

Module `later` (the cases that iteration 2 of the design added):

| Case | Tests |
| --- | --- |
| 69 | `case_69_a_refused_read_beside_a_wrapper_that_lives`, `case_69_a_refused_read_and_an_attempt_without_a_process`, `case_69_a_refused_read_and_a_wrapper_that_is_gone` |
| 70 | `case_70_a_second_loss_in_a_row_found_after_a_restart` |
| 71 | `case_71_a_step_that_waits_for_its_restart_is_started`, `case_71_a_restart_that_is_lost_as_well_needs_attention` |
| 72 | `case_72_a_result_that_does_not_read_for_a_step_that_is_safe_to_restart` |
| 73 | `case_73_a_safe_step_that_is_lost_in_a_run_that_broke` |
| 74 | `case_74_a_result_that_arrives_after_a_wait_that_failed` |
| 75 | `case_75_an_adopted_run_takes_its_secrets_from_the_daemon_that_adopts` |

`engine_adopt_real`, module `cases`:

| Case | Tests |
| --- | --- |
| 46 | `case_46_a_result_that_was_written_while_no_daemon_watched` |
| 47 | `case_47_a_wrapper_that_still_runs_when_the_run_is_adopted` |
| 48 | `case_48_a_wrapper_that_is_gone_and_a_restart_with_a_real_wrapper` |

### How the waits are written (TA6)

The kit has three functions and the tests use no other way to move time. `looked()` is one `wait_for_pending(1)`: the engine has registered its next wait, so its last look is made. `waits_pass(n)` is n times `wait_for_pending(1)` followed by `advance(WATCH_POLL)`, and it does not end with a look. A test calls `looked()` (or `looked_and_settled()`, which also lets the tasks run out) after the waits and before it changes a file or a script and before it compares, and never after the wait whose look ends the watch: there it awaits the event or `end()`. Every await goes through `within` (TA1), directly or through the frozen support. No test sleeps or polls.

### Assertions beyond the words of a case

These are the places I know of where a test asserts more than the text of its case says. Each names the statement it rests on.

| Case | The assertion | Statement |
| --- | --- | --- |
| 12, second row | Attempt 1 of the written `a waiting_for_retry` still holds the process P1 | 200 E6 (“`invocation` and `process` stay as they were”), which holds for a watched attempt through WA7; the start of the row seeds `open(P1)`. (The first version of these notes named 200 T3, which is about `log_stop`; the ruling of design review 2 corrected it.) |
| 23, rows 1 and 2 | `end()` is `Ok(NeedsAttention)`; the case says “the run needs attention” | LS4, 200 L5 |
| 23, rows 3 to 5 | `end()` is `Ok`, and the last event is `run success`, `run success` and `run failed`; the case says “the finished state of the run” | CT8 with 200 F1: the verdict follows the steps, `a` succeeded in the rows 3 and 4 and failed in the row 5 |
| 24 | `end()` is `Ok(NeedsAttention)`; the case names `end()` in the action and the event `run needs_attention` | LS4, 200 L5 |
| 25, rows 1 to 4 | `end()` is `Ok(NeedsAttention)`; the rows name only the writes | LS4, 200 L5 |
| 40, rows 2 to 4 | The writes after the last `a running` are exactly `a lost`, `run needs_attention`. The last `a running` is the second one where the launcher gives a process and the first one where it gives none | LS2, LS4; 200 A6 for the number of `a running` |
| 69, second and third form | `end()` is `Ok`; the forms name `end()` in the action and no answer. The test asserts no more than `Ok`, and needs the await to see the events | LS4, 200 L5 |

Two places are a way of checking words of the case and not more than them: in case 3 “no state of an entry” is checked as “the stored step states are exactly the state of `a`”, and in case 20 “`drop a` follows `a success`” is checked by the order of the two events, not by their being neighbours.

Case 10 asserts less than a reader may expect: of the run writes it compares only the first, `run running`, which is the seeded state with the status changed, so its `started_at` is T0 as the case says (200 O1), and not the `ended_at` of `run success`.

### For the specification review

1. **`#[path]` or a copy: ruled.** TA2 says that `support` is the frozen file of `engine_core`, “taken in unchanged with `#[path]`, as `engine_hooks` does”. The main session's instructions for this step said to use no `#[path]` into another target, so commit d2acc2b held two copies, `engine_adopt/support.rs` and `engine_adopt_real/support.rs`, identical to their originals. Design review 2 ruled for TA2 as written (“Ruling on the acceptance tests of step 2a”, A), and the main session withdrew its sentence. The change is made in a second commit and is exactly the one of the ruling: each `main.rs` has the attribute line (`#[path = "../engine_core/support.rs"]` and `#[path = "../engine_core_real/support.rs"]`) and the reworded sentence of its comment, and the two copies are removed with `git rm`. No test and no kit changed. The kit keeps its own recording history, which the ruling lets stand.
2. Nothing was left out: every acceptance case of `test-cases.md` has its tests, and I found no row that is wrong for an engine that follows the specification.
3. One order has no acceptance case: AD6 before AD7 and AD8. Case 7 seeds a cancel request beside documents that are good, so an engine that checks the request only after the step states passes it (the fault `cancel_late` below). A unit test of the developer should hold it: a run with a cancel request and without a context answers `CancelRequested`. Ruled in design review 2 as N6 (P3): no case is owed, the developer adds that unit test.

### The stand-in, and what was read for it

The tests cannot compile in the worktree until the developer adds the interface. To run them I made a scratch copy of the tree in `target/acc-203/tree/` (untracked) and wrote a stand-in for the interface of section 4 there, from the specification alone: a new `crates/pero-engine/src/adopt.rs`, and changes in `launch.rs`, `gate.rs`, `error.rs`, `lib.rs`, `engine.rs`, `run.rs` and `run/close.rs`. For that I read these merged files of `crates/pero-engine/src/`, which are code of 200, 201 and 202 and not of this task: `lib.rs`, `engine.rs`, `run.rs`, `run/close.rs`, `pending.rs`, `attempt.rs`, `retry.rs`, `notify.rs`, `launch.rs`, `gate.rs`, `error.rs`. No expected value of a test comes from them: every one is from a case text or a statement named above. The stand-in is not product code and is not committed.

### What was run

All against the stand-in, in the scratch copy, with the build folder `target/acc-203/t`, every run under `timeout`.

- **Mac** (macOS 27, arm64): `cargo test -p pero-acceptance --test ops_wire_prune case_67` alone first: 1 passed. `engine_adopt`: the first run had 116 of 117 (the fourth row of case 40 expected two `a running` where a launcher without a process writes one, 200 A6; the test was corrected), then three runs with 117 of 117. `engine_adopt_real`: three runs, 3 of 3 each. `cargo fmt -p pero-acceptance --check` and `cargo clippy -p pero-acceptance --all-targets -- -D warnings` are clean on the scratch copy. After the runs `pgrep -fl "pero wrapper"` finds nothing.
- **Linux**: one container `pero-linux-acc-203` (`docker run --rm --init`, `ubuntu:26.04`, kernel `7.0.12-linuxkit aarch64`, 12 processors, `rustc 1.101.0`), the scratch copy read-only at `/src`, the build in `/tgt/u203a/t` of the volume `pero-linux-target-137`, the temporary folders on the tmpfs `/t`, the build and the tests as the user `tester` (1001), with `--locked --offline` under `timeout`. `ops_wire_prune case_67` alone first: 1 passed. Then three rounds of both targets: `engine_adopt` 117 of 117 and `engine_adopt_real` 3 of 3 in each. Three of the faults ran there as well (`time_certain`, `storage_result`, `restart_twice`) and are caught by the same tests as on the Mac. After every round and at the end no `pero` process was left, and the home of the tester has no `.pero`. The output is `target/acc-203/logs/linux-1.log`, the scripts `target/acc-203/tree/acc-203-linux/outer.sh` and `inner.sh`; neither deletes anything but the build folder, with `cargo clean`.
- **After the change to `#[path]`** (the ruling of design review 2), on the Mac, the scratch copy built anew: `ops_wire_prune case_67` alone first, 1 passed; then both targets once, `engine_adopt` 117 of 117 and `engine_adopt_real` 3 of 3; `cargo fmt -p pero-acceptance --check` clean in the scratch copy and in the worktree, where the copies are gone; `cargo clippy -p pero-acceptance --all-targets -- -D warnings` clean in the scratch copy; no `pero wrapper` process left. Not run again: the faults and Linux, because no test and no kit changed.
- **The search of task 027**: `git grep -n --untracked -E 'pero_exe|get_program|get_envs|current_exe'` over the two new folders finds nothing.
- **Not run**: `scripts/check.sh` as a whole, which cannot pass before the interface exists; the tests in the worktree itself, for the same reason.

### Faults

The stand-in has 45 switches, each one fault, chosen by an environment variable that only the stand-in reads. Each ran once on the Mac against both targets. **44 of 45 are caught; 1 survives.** Several are caught by the watchdog and not by a comparison, because the faulty engine never reaches the event the test awaits; such a run takes 60 or 120 s.

The faults the design reviews care about:

| Fault | Caught by |
| --- | --- |
| A loss by the time rule counted as certain, so a safe step is restarted (`time_certain`) | Case 22, third form; case 25, the form with SAFE |
| A storage error at a look taken as a result (`storage_result`) | Case 69, all three forms |
| The look made one wait early (`look_early`) | 13 tests: cases 22, 23 (all rows), 24, 25, 35 and 69 |
| The look made one wait late (`look_late`) | The same 13 tests |
| A safe step restarted twice in a row (`restart_twice`) | Cases 38, 70, 71 |
| A restart bounded by `retries.attempts` (`bounded_attempts`) | Cases 15, 37, 38, 40, 42, 72, 73, and case 48 with a real wrapper |
| A run with a cancel request adopted (`adopt_cancel`) | Case 7 |
| A run at rest in needs attention decided again (`decide_again`) | Case 32, both forms; case 35, the form of a run that needs attention |
| A held run dropped from the list (`drop_held`) | Cases 14, 32, 43 |
| The result not read again after the answer gone, after a wait that failed (`no_reread`) | Case 74 |
| The same in a watch (`no_reread_watch`) | Cases 16 and 69 |

The other faults, all caught: a step lost without waiting its time; the space looked up before the finished state; a finished run driven; a finished run written with a new `ended_at`; the run kept in the list after an error of `adopt`; the accepted record used in the place of the documents of the run; the check of AD8 skipped; `adopt` asking the gate itself; the time rule as one sleep for the sum; the process asked before the result is read; a live answer setting the count back; an unknown liveness taken as gone; another pace than `WATCH_POLL`; a reused step not counted as met; `run` in the place of `run_again`; `step` in the place of `step_again`; `running` written again at the take-up; TU2 skipped; TU3 skipped; the watch begun before the permit; a lost entry not settled; a retry started in a run that needs attention; an entry timed with the wrong timeout; a step that is not safe asked about; a failed wait counted as a certain loss; the restart rule counted over the run and not over the attempts in a row; a safe step never restarted; a restart that waits the retry delay; an entry that is not due run again; the look-back made for a list that has fired; a resting run giving its run permit back; `always` run at an attention close; an attention close that this run task brought not decided.

The survivor:

| Fault | Why it survives | Who should hold it |
| --- | --- | --- |
| The cancel request checked after the reads of AD7 and AD8 (`cancel_late`) | Case 7 has good documents, so the order does not show | A unit test of the developer (see “For the specification review”, 3) |

### Left on disk

- `target/acc-203/` in the worktree, untracked and ignored: `tree/` (the scratch copy with the stand-in and the two container scripts in `tree/acc-203-linux/`), `tree.tar`, `logs/`, and `t/`, the build folder, emptied with `cargo clean`; 62 MB in all. I cannot remove the rest without `rm`; the person deletes it by hand.
- Docker: the empty folder `/tgt/u203a` in the volume `pero-linux-target-137` (its build folder `t` was removed with `cargo clean`, 2.4 GiB). No container is left: the one run was `docker run --rm`. No new volume and no new image.
- The scratch copy still holds the two `support.rs` copies of d2acc2b in its test folders; with `#[path]` nothing compiles them, and I cannot remove them without `rm`.
- `~/.pero` does not exist, at the start and at the end, in both sessions of this step.

### Slips of the rules

- Twice a command was typed in a form the rules of this step forbid, both without effect on a tracked file: a `python3` heredoc that edited a file of the scratch copy, and a `cd <folder> && python3` heredoc that did nothing.
- Several searches printed long output to the terminal where the rules ask for a file, and one typed command on the Mac used a pipe (`sort` and `uniq -c`, into a file).
- A few read-only commands ended with a non-zero exit code for a file that did not exist (`wc`, `which`, two `grep`).
- The four fault runs that were started at the same time ran one after the other, because `cargo` holds the lock of the build folder; no more than one test program ran at a time on the Mac.

## Development 1

Development, iteration 1, on the branch at 0d69635 (main 2cc2ba2 merged). The code is commit 518ae6c. Only `crates/pero-engine/src/` changed: no file under `tests/acceptance/`, no other crate, no `Cargo.toml`, no `Cargo.lock`, no contract.

Not read: nothing under `target/design*-203/`, `target/dr1-203/`, `target/dr2-203/` or `target/acc-203/`.

### What was built, file by file

| File | What |
| --- | --- |
| `gate.rs` | `Gate::run_again` and `Gate::step_again`, with the bodies of 4.3 |
| `launch.rs` | `StepLauncher::is_alive`, with the body of 4.2; the one place that names `wrapper_is_alive` |
| `error.rs` | `AdoptError`, as 4.6 has it, every cause boxed |
| `watch.rs` (new) | `WATCH_POLL`, `LOST_ROOM`, `lost_after`, `waits_until_lost`, `restart_after_loss`; `finds_result` (WA1); `WatchEnd` with `is_certain` (LS1); `TimeRule`, the count of WA4 and WA5; `Watch`, the loop of a watch (WA1 to WA3, WA12) and of the settling of a lost entry (CT6) |
| `held.rs` (new) | The private list of RG1 to RG5: `HeldRuns`, and `Hold`, the place of one run, which leaves the list when it is dropped unless the run was put to rest with its run permit (kept as `Box<dyn Any>`, RG4) |
| `adopt.rs` (new) | `Adoption` and `Engine::adopt` (AD1 to AD13, in the order of 5.1); `first_unusable`, the check of AD8; `sorted`, which gives the run task the step states in the order of the file and the entry states in the order of their keys |
| `engine.rs` | The field `held`; `Engine::spawn`, which starts a run task and keeps the run permit of a run that ends at rest; `start_run` notes its run in the list; `with_gate` and `with_history` give an engine with an empty list, and say so (RG6) |
| `run.rs` | `drive` asks `run` for a queued run and `run_again` otherwise (TU1) and hands the run permit back to its caller; `take_up` (TU2 to TU7); `Graph::new` counts the needs from the step states, with `reused` as met (TU8); `watch`, `settle`, `end_watched`; `end_attempt` takes how the end was learnt and decides the certainty (LS1), with the one question and the second read after a wait that failed; `restarts_after_loss` and `restart_lost` (LS2, LS3, LS5); `finish` reads `reused` as an end |
| `run/close.rs` | `run_list` passes over an entry that is not due (CT1, CT2); the notification is not decided again for a list that has fired (CT3) and for a run found at rest (CT5); `end_entry` is also the end of a watched entry (CT8) |
| `run/tests.rs` (new) | Unit cases 52 and 53, and TU8 |
| `tests/mod.rs` | The bench module is `pub(crate)`, so that the unit tests next to the code can use it |
| `lib.rs` | The new exports and the crate documentation |

### Where the specification was read one way of two

1. **TU3, the order of the writes.** “In the order of the workflow file” is read within one failed step: for every failed step in the order of the file, the steps that need it in the order of the file, as 200 N1 writes them. With two failed steps whose dependents interleave in the file, the writes are not globally in the order of the file. No case has such a workflow.
2. **TU3 and 200 N1.** The take-up marks a step that is `waiting` and has no attempt, as TU3 words it. `step_failed` (200 N1) is unchanged and looks at the status alone; no state of this task is `waiting` with an attempt.
3. **CT1 to CT5 hold for every close, not only for one of an adopted run.** 5.5 says “in the run task of an adopted run”, and “a run that `start_run` started closes as 202 says, unchanged”. The code has one rule for both, because for a started run it gives what 202 gives: its entries have no state when its one close begins, so every entry is due and no list has fired; and its attention close is always brought by its own run task, which wrote `needs_attention`. The frozen targets of 202 pass unchanged.
4. **CT3, “an entry of that list has a state”.** Read as: a state whose key names the list, whatever its index. The other reading, only an index that today's list has, differs only for states beyond the end of today's list with none before them, which no daemon leaves, because entries run from the index 0.
5. **CT5, “recorded the end of an attempt of the run”.** Read as an attempt of a step or of an entry, also one that a watch ended.
6. **WA6, “read at that moment”.** The times of an entry are taken when its watch or its settling is set up, at the take-up. The `Spaces` value of an engine does not change while it lives, so every moment gives the same list.
7. **TU4 in a run that starts nothing more.** Open attempts are watched in every run, also in one that needs attention and in one that broke at its first write: an attempt that runs is never left alone (WA11). TU5, TU6 and TU7 are skipped for a run that is broken as for one that needs attention; TU5 names only needs attention, and a broken run finishes nothing either.
8. **TU2 after TU1.** A run found `queued` with a lost step, which no daemon leaves, is written `running` and then `needs_attention`.
9. **LS1, third clause, an unknown answer.** When `is_alive` answers an error after a wait that failed, the loss is not certain, and the error is logged at `warn`, as WA12 does for a watch. The settling of a lost entry logs an unknown liveness in the same way.
10. **AL1.** The line for an adoption is written by `adopt`, at AD9, with the status of the run state it read.
11. **RG1 for `start_run`.** The run is noted when its run task is started. If the list already held that address, which cannot be because the store has just created the run, the run is driven without an entry and its permit is dropped at the end.
12. **AD8, entries.** Only entries that have a state are checked; a state whose key names no command of the workflow is checked like any other, and a missing entry state is never a refusal.
13. **The watch of a key without a time.** A step key always has the timeout of its settings; an entry key that names no command of the workflow or of today's list has none, and WA5 ends its watch at the first blind look.

### Departures

None from the specification. Three things a reviewer may want to know:

- `AdoptError::Take` has no unit test (N4): the store of the unit bench passes `take_run` on to the `FileStore` and cannot refuse it, and a stand-in store of its own would need every method of `RunStore` and `WorkflowStore`. It stays with the reading case 59; the test of the texts below builds the value.
- The count “each once” of AD10 is held by reading, as case 57 says: `adopt` is one straight sequence with one call of each read.
- `docs/open-questions.md` is unchanged: every point above is a reading of the specification, not a question that the concept leaves open.

### Unit tests added

All call a function and compare its answer, but for the one of N6, which awaits `adopt` alone; `adopt` waits for nothing but the store. None waits on the bench for an event of a run task (10.4, case 61).

| Case | Test | File |
| --- | --- | --- |
| 49 | `case_49_lost_after_and_waits_until_lost_at_their_edges` | `watch.rs` |
| 50 | `case_50_restart_after_loss_for_every_input` (85 lists of attempts, both flags) | `watch.rs` |
| 53a | `case_53a_what_a_look_found` | `watch.rs` |
| WA4 | `the_time_rule_counts_the_waits_from_the_first_blind_look` | `watch.rs` |
| WA5 | `a_blind_look_without_a_time_ends_the_watch_not_known` | `watch.rs` |
| LS1 | `only_a_result_and_a_wrapper_that_is_gone_make_a_loss_certain` | `watch.rs` |
| 51 | `case_51_the_three_refusals`, `case_51_the_first_in_the_order_of_the_file_and_then_of_the_keys`, `case_51_a_state_of_a_step_that_the_workflow_does_not_have` | `adopt.rs` |
| AD8, TU4 | `the_states_are_sorted_by_the_file_and_the_entries_by_their_keys` | `adopt.rs` |
| 59 | `the_texts_of_the_adopt_errors_name_the_run` | `adopt.rs` |
| N6 | `a_run_with_a_cancel_request_and_no_context_answers_cancel_requested` | `adopt.rs` |
| 52 | `case_52_a_chain_behind_a_failed_step_is_marked_in_the_order_of_the_file`, `case_52_a_step_names_the_first_of_two_failed_steps_and_is_marked_once`, `case_52_a_step_that_is_marked_or_has_an_attempt_is_left_as_it_is` | `run/tests.rs` |
| TU8 | `a_need_is_met_by_success_and_by_reused` | `run/tests.rs` |
| 53 | `case_53_an_entry_is_due_without_a_state_and_without_an_attempt`, `case_53_a_list_has_fired_when_an_entry_of_it_has_a_state` | `run/tests.rs` |
| TU4 | `only_the_last_attempt_of_a_state_can_be_open` | `run/tests.rs` |
| RG1, RG2, RG5 | `a_run_is_held_once_and_leaves_the_list_with_its_hold` | `held.rs` |
| RG3, RG4 | `a_run_that_rests_keeps_its_permit_until_the_list_is_dropped` | `held.rs` |

The unit tests of the crate are 98, of which 21 are new.

### Acceptance test defects

None found. Both new targets passed at their first run against this code.

### What was run

Every run had a time limit (`timeout`), and its output went to a file under `target/dev1-203/`.

**Mac** (macOS 27, arm64), in the worktree:

- `cargo test -p pero-acceptance --test ops_wire_prune case_67` alone, before anything of the acceptance crate: 1 passed.
- `cargo test -p pero-engine --lib`: 98 passed on the committed code (an earlier run had one failure, a wrong expectation of my own test for case 49, which was corrected).
- `cargo test -p pero-acceptance --test engine_adopt`: 117 of 117 in the first run, and in three more runs on the committed code.
- `cargo test -p pero-acceptance --test engine_adopt_real`: 3 of 3 in the first run, and in three more runs on the committed code. No `pero wrapper` process was left after them.
- `scripts/check.sh` on the committed code 518ae6c: exit code 0, “all checks passed”; 97 test programs, 4739 tests passed, none failed (`check-2.log`). A first run, before the unit test of the texts was added, had 97 programs and 4738 tests.
- `git diff --stat 0d69635 HEAD -- tests/acceptance Cargo.lock` shows nothing.

**Linux**, one container `pero-linux-dev1-203` (`docker run --rm --init`, `ubuntu:26.04`, kernel `7.0.12-linuxkit aarch64`, `rustc 1.101.0`), on the committed code: the worktree read-only at `/src`, `pero-linux-cargo` at `/cargo`, `pero-linux-target-137` at `/tgt` with the build in `/tgt/u203d/t`, a tmpfs at `/t` for the temporary folders. The root of the container installed a C linker with apt and made the user `tester` (1001); everything else ran as that user, with `--locked --offline`, each command under `timeout`:

- `cargo fmt --all -- --check`: clean.
- `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`: clean.
- `ops_wire_prune case_67` alone: 1 passed.
- `cargo test -p pero-engine --lib`: 98 passed.
- Three rounds of `engine_adopt` (117 of 117 each) and `engine_adopt_real` (3 of 3 each). After every round no `pero` process was left, and the home of the user has no `.pero` at the start and at the end.
- The run ended with `runner exit 0`. The log is `target/dev1-203/linux/run-1.log`, the scripts `docker.sh`, `outer.sh` and `inner.sh` beside it.

**Not run:** the whole workspace test on Linux (only the lint, the unit tests of `pero-engine` and the two new targets ran there); the six frozen engine targets on Linux (they ran on the Mac, inside `scripts/check.sh`); no fault was seeded into the code; no `pero` binary was started by hand.

### Left on disk

- `target/dev1-203/` in the worktree, ignored by git: the logs and, in `linux/`, the three scripts and the log of the container. It can only be removed with `rm`, or goes with the worktree.
- The build output of the worktree's own `target`, which was not cleaned.
- Docker: the empty folder `/tgt/u203d` in the volume `pero-linux-target-137`; its build folder `t` was removed with `cargo clean`. No container is left (`--rm`), and no new volume or image.
- `~/.pero` does not exist, at the start and at the end.

### Slips of the rules

- Four searches printed long output to the terminal where the rules ask for a file (two `grep` over the store and the task notes, and the first two listings of lint errors).
- One `awk` program that summed the counts of a check log held a `;` inside the quoted program.
- One `grep` named two files that do not exist and ended with an error; nothing followed from it.

## Publish

Publish, attempt 1. No code and no test changed in this step.

### What is pushed

The branch `task/203-engine-rerun-attention`, once and without force: the commit that holds this section, directly on top of f04a64a (integration 1 approved). That commit changes this file only. The pull request is opened against main after the push.

### Main

`git fetch origin` found `origin/main` still at c011f59, which is an ancestor of the head: the branch already holds it through the merge commit 4b72bd9. Nothing was merged in this step.

### What ran, and where

Nothing was built or tested in this step, because the tree is the one that integration 1 tested. Its runs, from `integration-1.md`:

- The Mac (macOS 27, arm64), in the worktree: `scripts/check.sh` exit 0, “all checks passed”, 98 test programs, 4787 tests, none failed.
- Linux, in a container (`ubuntu:26.04`, aarch64): the whole of `scripts/check.sh`, exit 0, 98 test programs, 4784 tests, none failed.
- Nothing of this task ran on x86-64 before the check of the pull request.

### Confirmed before the push

- The tree is clean.
- `git diff --exit-code 0d69635 HEAD -- tests/acceptance/tests/engine_adopt tests/acceptance/tests/engine_adopt_real` is empty.
- `git diff --name-only origin/main...HEAD -- tests/acceptance/` names the twelve files of `engine_adopt/` and `engine_adopt_real/` and no other.
- A search of the difference `origin/main...HEAD` for a user name, a home folder, a machine path and the sign of an address finds nothing.
- No pull request of this branch exists, open or closed.
- `~/.pero` does not exist.

### Left on disk

`target/publish-203/` in the worktree, ignored by git: the body of the pull request and the output of the watch. It goes with the worktree.
