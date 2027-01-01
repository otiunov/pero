# 201-engine-retries-check: notes

## Design, iteration 1

### What the design started from

- Main `630e6e6`, which holds the merged task 200. No product code and no test was written or changed.
- Read: the concept (steps, reliability, process tracking, logs, state files, resources, the build plan, the YAML draft); `CLAUDE.md`; `tasks/200-engine-core/` in full, above all section 8 of its specification, with its design reviews and code reviews; the code of `crates/pero-engine/src/`; the frozen targets `engine_core` and `engine_core_real` with both support files; the contracts for `Retries`, `StepSettings`, `ResultCheck`, `StepState`, `Attempt`, `FailureReason`, `StepResult`, `Duration`, `Timestamp` and the clocks; `pero-platform` (`open_walked`, `open_regular`, `WalkError`); `pero-state` (`step_result`, the files of an attempt); the note that 220 left for this task and its rules S1 and S3; the notes of 011, 012, 016, 110, 112, 113, 120, 137 and 151 that name 201.
- No frozen line of 200 must change. No workflow of the frozen targets has `retries` or `check`, none of their tests reads a sleep of the clock, and the stand-ins serve a second launch of the same step as they are: the launcher keys an open attempt by run and step and frees the place when the attempt ends; the store fails “the next write of this name”; the gate records every request.
- No contract task is needed. Every member that this task writes exists: `StepStatus::WaitingForRetry`, `StepState::retry_at`, `FailureReason::CheckFailed`, `Attempt::detail`.

### The two scratch crates

Both are in `target/design1-201/`, which git ignores, each with its own build folder. Every command was `cargo run --offline --manifest-path … --target-dir …` on that crate alone; nothing was built in the worktree itself, and no test of the workspace was run.

`proto/`: `jsonschema` 0.67 with default features off and `serde_json` 1.0.157 with `float_roundtrip`, the versions of the lock file of main. What it showed:

- **References.** With the retriever of the library and with a retriever that refuses everything alike: a `$ref` to an `https:`, `http:`, `file:` or `urn:` URL, to `other.json`, to a part that the document does not hold, a `$schema` that the library does not know, and an `$id` with a relative `$ref` all fail when the validator is built, with the kind `Referencing`. A `$ref` to a part or an `$anchor` of the same document builds. `true`, `false`, `{}`, and documents with `$schema` of the drafts 4, 7 and 2020-12 build.
- **Found while the test cases were written:** a `$ref` to the URL of a meta-schema that the library carries (`https://json-schema.org/draft/2020-12/schema`, `http://json-schema.org/draft-07/schema#`) builds and judges, without a call of the retriever. The `schema_path()` of a mismatch below it is a place in that meta-schema (`/properties/type/anyOf`). The specification says so in CR7, point 5, and K8.
- **Documents that are no schema** fail at the build with another kind, and `instance_path()` is the place in the schema document: the empty text for `5`, `"text"`, `null` and `[]`; `/type`, `/pattern`, `/properties/rows/minimum` for a keyword with a wrong value.
- **Schemas that refer to themselves** (`{"$ref":"#"}`, through `allOf`, `not`, `anyOf`, `if`, two definitions that name each other, `$dynamicRef`) build and judge in microseconds.
- **The texts of an error.** `Display` quotes values of the result (`"hunter2-not-real" is not of type "object"`). The masked form hides values and still shows member names (`Additional properties are not allowed ('hunter2-not-real' was unexpected)`). `schema_path()` is the place of the keyword in the schema, without the `$ref` steps: `/required`, `/additionalProperties`, `/$defs/row/properties/id/type`. So the `detail` takes the place of the keyword and no text of the library.
- **The pairs of schema and result that the test cases name** were run through the steps of CR6 to CR8, and the tables of the cases 26, 27, 33 and 37 to 48 hold what came out. A few rows were not run letter for letter: they differ from a pair that was run only in a text inside the result (`x` where the run had `tok-201-not-real`, and the other way round), in the type that a schema asks for (`array` in the cases 31 and 49, where the run had `object`), or in the file that a `file:` URL names.
- **`serde_json`.** An empty text is `Eof` at line 1, column 0; a text that is cut is `Eof`; text after the document, a byte order mark, bytes that are no UTF-8, `1e999` and 200 open arrays are `Syntax`, the last at column 128; of a member that is named twice the last is kept; a whole number of 30 digits reads as a floating-point number; a line feed after the document is accepted.
- **Time.** An ordinary check takes microseconds. Nested `anyOf` with the same reference twice doubles the time of `validate` per level for a result that does not match: 2.9 ms at 12 levels, 45 ms at 16, 0.86 s at 20. `is_valid` stays at microseconds, but gives no place of the fault. A pattern that backtracks, `^(a+)+$` on 40 letters, took 0.9 ms with the default pattern engine; the other engine of the library refuses look-arounds, so the default stays.
- **Depth.** A result nested 127 levels is judged on a stack of 2 MiB; a schema nested 120 levels builds on it.
- **Memory, resident, macOS on Apple silicon.** A process that does nothing: 2.1 MiB. After one small check: 5.9 MiB, and about 3.4 MiB of that stay for the life of the process. A result of 256 KiB: about 3 MiB more for the parsed value; 1 MiB: about 11 MiB; 8 MiB: about 86 MiB. So the bound of 262 144 bytes.
- **Size of the program, release build, not stripped:** 570 880 bytes with `serde_json` alone, 8 781 312 bytes with the smallest check.
- **The delay.** `checked_pow` and `checked_mul` answer at once for every input; the table of DL2 is what came out, except that the prototype answered `u64::MAX` for a delay of zero with a power that does not fit, which the specification defines as zero.

`texts/`: path dependencies on `pero-contracts`, `pero-platform` and `pero-workflow` of the worktree. What it showed:

- Every workflow text of `test-cases.md` passes `pero_workflow::check_bytes`, with the attempts, the delay and the multiplier that the cases expect, the text of case 14 with its own `defaults` included.
- `213503982334601d` is the largest delay in days that reads, 18 446 744 073 709 526 400 s, and T0 plus it, saturating, is `9998-12-31T23:59:59.999Z`.
- `open_walked`: nothing at the path and a link to nothing are `cannot walk the path <path>: No such file or directory (os error 2)`; a folder, and a link to a folder, are `<path> is a folder, not a regular file`; a link to a file opens; a link on the way opens, with a relative and with an absolute target; the names `...` and `a..b.json` open; a path that does not start with `/` is refused.

### How the open points were decided

The specification has the decisions in section 2, each with its source, and the assumptions in section 14; `docs/open-questions.md` has them with the choices, under `## 201-engine-retries-check`. Three that took the longest:

- **One write, not two.** The board says “the retry decision after the end write”. Two writes would put a step on disk as `failed` that is going to run again, for every reader of the state and for a daemon that dies between them. The decision is taken after the end is known and written with it (D1, section 12).
- **The engine checks, not the wrapper.** The concept and three earlier specifications put the check in the engine. The cost of the schema library in the daemon was measured and is in K2, and the other choices are laid before the person (A9).
- **`open_walked`, not `open_regular`.** The note of 220 names `open_regular`, which 135 had then. Since 028 the product opens a path that may run through a deploy link with `open_walked`, which itself ends in `open_regular` with a refused last link, and `LastLink::Follow` has no caller left in the product (D14).

### What is not verified

Section 15 of the specification has the list. In short: nothing was built into the engine; the new targets were not compiled; nothing ran on Linux; the lightness budget with `jsonschema` in the binary is first measured by 300.

### The test cases

80 cases: 52 acceptance in-process (36 through the engine, 16 on the three functions), 4 acceptance with a real wrapper, 9 unit, 8 reading, 7 command.

### The findings of 200 that were open in code this task changes

- Taken, as unit cases 60 and 61: the result of an attempt is read once (code review 1, point 6); the twin of the third test of `halted.rs` for a broken run (code review 2, finding 1), with the comment that finding 2 asks for.
- Left: an attempt whose `process` write is refused (code review 1, point 4), which this task does not touch; a unit test that waits for an event that never comes (point 9), which would need a watchdog on real time inside the crate.

### Leftovers

Nothing was removed with `rm`. Both build folders of the scratch crates were cleared with `cargo clean`.

- `target/design1-201/` in the worktree: the sources of the two scratch crates, their lock files and the output files of the runs. Ignored by git.
- One empty folder named `opens201.49bMx0` in the temporary folder of the session, outside the repository, made by mistake and never used; the hand-back names its path.

## Design review, iteration 1

The findings are in `design-review-1.md`.

### Leftovers

Nothing was removed with `rm`. Both build folders of the review's scratch builds were cleared with `cargo clean`.

- `target/dr1-201/` in the worktree, ignored by git: `proto/` (the sources and the lock file of the measurement crate), `ws/` (a scratch copy of the tracked tree with the prototype of point 2 of the review in `crates/pero-engine/` and `tests/acceptance/tests/engine_retries/main.rs`) and five small output files.

## Design, iteration 2

### What it did

- It follows `design-review-1.md` (`Verdict: changes requested`) and the split that the review made and the board now has: 201 keeps retries, and the result check is the task `205-engine-result-check`.
- `spec.md` and `test-cases.md` are cut to retries. Everything of the result check was moved, unchanged, into the new file `for-205.md`, which names F1 and F2 at its top and says what 201 leaves for 205.
- `docs/open-questions.md`, section `## 201-engine-retries-check`: the entries of the check left for `for-205.md`; A1, A7 and A16 were reworded; A19 is new.
- No statement of the retry half changed its meaning. No scratch build was made: the iteration adds no claim that a build would prove. The moved text was compared line by line with iteration 1 (`git show 9c01fc1:…` into a scratch file, then one `grep` of whole lines): every statement, row, case and entry in part 5 of `for-205.md` is a line of the old files. Three things were read: `crates/pero-platform/src/clock.rs` for F10, the code of `crates/pero-engine/src/` for what the merged engine does with a `check` (nothing), and the manifest of the reviewer's prototype, which differs from main by the two crates of the check and by nothing else.

### Answers to the findings of design review 1

- **F1 (P0).** Not resolved in this task, by the split: the check left 201, which has no code of a check and no `jsonschema` (NC1, NC2, D23), and `for-205.md` names F1 at its top with the two ways that the review gives.
- **F2 (P2).** The same: it left with the check. `for-205.md`, part 1, has what the review asks to be restated: the cost with both files measured, a bound for the schema file, and how many checks may be at their peak together.
- **F3.** CK6 left with the check; `for-205.md`, part 2, says that it needs a case. In what stayed, DS3 and DS4 had no case either: the reading cases 34 and 35 hold them now.
- **F4.** D12 and A14 left with the check, and `for-205.md` marks A14 for the person. RT2 keeps `check_failed`, so A1, which is for the person, and K12 now name the consequence, and the entry A1 of `docs/open-questions.md` has the choice (d).
- **F5.** A7 stays, because the output folder is kept by WT5. K6 and A7 carry the sentence that the review asks for, in the example of the concept, and the entry A7 of `docs/open-questions.md` has the choice (c). Case 30 moved to `for-205.md`.
- **F6.** Section 7 has two lists: CN1, CN2 and CN7 bind 204; CN3, CN4 and CN6 are proposals to it. D21 and A16 say the same. CN5, which the review lists among the binding ones, is about a check that runs: it went to `for-205.md`.
- **F7.** `CheckError::Unfinished` left with the check; `for-205.md`, part 2, lists the finding.
- **F8.** A note only: K5 quotes the comment of `StepState::invocation` and names the contracts backlog. No member changes.
- **F9.** It left with the check; `for-205.md`, part 2, lists the last row of case 44 and the second sentence of TH8.
- **F10.** U5 is closed by reading: the sleep of the system clock sets a timer for the time that is left, but for no more than `SystemClock::MAX_TIMER_WAIT`, 30 s, and then reads the time again. K4 says so.

### What changed in the statements

The ids of what stayed are those of iteration 1.

- Letter for letter as in iteration 1, checked by comparing the lines of the two versions: RT1, RT3 to RT9, DL1 to DL3, WT1 to WT9, HL1 to HL4, GT1 to GT3, LG1, DS2, DS4, TH1, TH2, TH5 to TH7, TH9, TH10, CN1, CN2, CN6, K3, K10, K11, A2 to A6, A8, A15, and the bodies of the cases 1 to 24 except the one sentence added to case 6.
- Reworded without a new meaning for retries: RT2 (a sentence on why `check_failed` is in the list before anything writes it); DL4 (it names the time between the end of an attempt and its write, where it named the check); LG2 and DS3 (without their sentence on the check); FR1 (the task adds no reason); DS1 (200 Y3 holds unchanged: two places, and no `check` is read); TH3 and TH4 (the two notes of the review for the acceptance test author); TH8 (its first sentence only); CN3, CN4 and CN7 (as the two lists of section 7 need them; CN3 and CN4 are proposals now); D21 and A16 (the same split); D1, D2, D6 and D20 (a source added); K4 (F10), K5 (F8), K6 and A7 (F5), K12 and A1 (F4); U3 (without its sentence on the check).
- Gone to `for-205.md`: D10 to D19, CK1 to CK7, CR1 to CR12, FR2, DS5, CN5, K1, K2, K7 to K9, A9 to A14, A17, A18, U4, U6, U7, and the sections 4.3, 5.5 and 5.6 as they were.
- New: D22, D23, NC1, NC2, TH11, K13, A19, U8, and the paragraph “205” of section 8.
- Closed: U1 and U2, by the build of the review; U5, by F10.

### The case numbers

46 cases: 25 acceptance in-process (24 through the engine and one on `retry_delay`), 2 acceptance with a real wrapper, 6 unit, 5 reading, 8 command.

| Iteration 1 | Now |
| --- | --- |
| 1 to 24 | 1 to 24, unchanged; case 6 got one sentence on `check_failed` |
| 25 to 51 | `for-205.md` |
| 52 | 25 |
| 53 | 26 |
| 54, 55 | `for-205.md` |
| 56 | 27 |
| 57 | 28 |
| 58, 59 | `for-205.md` |
| 60 | 29, without its two rows on the check; the old text is in `for-205.md` |
| 61 | 30 |
| 62 | 31, without its part on the check |
| 63 | 32 |
| 64, 65 | `for-205.md` |
| none | 33, new: a step with a `check` is not checked (NC1, NC2) |
| 66 | `for-205.md`; what it said of the file system is in 38 |
| 67 | 34, with DS3 |
| 68, 69 | `for-205.md` |
| 70 | 35, with D23 and DS4 |
| 71 | 36, without its part on `spawn_blocking`, which is in `for-205.md` |
| 72 | 37 |
| 73 | `for-205.md` |
| none | 38, new: no `check` is read, and nothing writes `check_failed` |
| 74, 75, 76 | 39, 40, 41 |
| 77 | 42, written anew: the task adds no dependency; the old text is in `for-205.md` |
| 78, 79, 80 | 43, 44, 45 |
| none | 46, new: no workflow text of the two targets has a `check`, a hook, `notify` or `safe_to_restart` (TH11) |

Two more changes to the command cases: 41, 42 and 44 compare with `main...HEAD`, the change of the branch since it left main, because main has moved since the branch was cut; and 44 no longer lists `Cargo.lock`.

### For the acceptance test author

From design review 1, point 2, which built a target of this form; neither is a finding.

- A new target takes the frozen support file of 200 in with `#[path = "../engine_core/support.rs"]` and `#[allow(dead_code)]` on that `mod` line, with no harness file and no manifest entry. The frozen file does not pass on the trait `pero_contracts::state::StateFile`: the new target imports it for `to_json`.
- “Attempt n of `x` ends” (TH4) is built from public items of that file. Its helpers `end`, `end_with` and `end_bytes` write to the result file of the first launch of a step, so they serve attempt 1 only. For attempt n: take the `StepLaunch` of `x` with `attempt == n` from `launches()`, build the result with `result(x, secs, exit)` and set its `attempt` to n, write it next to `result_file` and rename it onto that path, then call `end_without(x, secs)`, which sets the clock and ends the wait of whichever attempt of `x` is open.
- `launched(x)` waits for the second `x running`, the first launch. A later launch that follows attempts which all came to a launch is the `x running` number 2n, through `seen_times`; where an earlier attempt failed before its launch (the cases 10 to 12) the case text gives the list of events to count from.
- `at_launch(x)` answers for the first launch. What the store held and whether the output folder was there at a later call of the launcher (the cases 1 and 17) is in the members `held` and `output_dir` of the `Start` events of `events()`.
- No workflow of the two targets has a `check`, a hook, `notify` or `safe_to_restart` (TH11): the frozen tests of this task must stand when 205, 202 and 203 are merged.

### For a person

The assumptions of the retry half that change what a user sees: A1 (which reasons are retried; with 205 a failed check too, also for a fault of the schema file), A4 (no largest delay and no largest number of attempts), A6 (a step that waits holds no place of a pool), A7 (the output folder is kept, so a check of 205 can pass on a file of an earlier attempt) and A16 (a cancel drops the wait; that it makes the step `failed` is a proposal to 204).

### Leftovers

Nothing was removed with `rm`. No build was made, so there is no build output.

- `target/design2-201/` in the worktree, ignored by git: two text files. `old-all.md` is the specification, the test cases and the open questions of iteration 1 as `git show` gave them, and `spec-diff.txt` is the list of the lines of the new specification that are not in them. They were used to check that `for-205.md` holds the moved text letter for letter and that the statements listed above did not change.
- What iteration 1 and the review left is listed above and is still there.

## Design review, iteration 2

The findings are in `design-review-2.md`.

### Leftovers

Nothing was removed with `rm`.

- `target/dr2-201/` in the worktree, ignored by git: `ws/` (a scratch copy of the tracked tree at `1826a33` with the retries-only prototype in `crates/pero-engine/src/` and the two prototype targets `tests/acceptance/tests/engine_retries/main.rs` and `tests/acceptance/tests/engine_retries_real/main.rs`), the specification and the test cases of iteration 1 with three diffs, a copy of the board for reading, and eleven small output files. Its one build folder was cleared with `cargo clean`.
- **A correction to the note of iteration 1 above.** It says that both build folders of the review's scratch builds were cleared. A third was left: `target/dr1-201/ws/target`, about 0.8 GiB. The harness builds `pero` for a real-wrapper target with a cargo command of its own, which follows `CARGO_TARGET_DIR` and not the `--target-dir` of the command that started the test, so that build landed in `target/` of the scratch copy. It was found and cleared with `cargo clean` in iteration 2. `target/dr1-201/` now holds sources and five output files only.
- For a later session that runs `engine_core_real` or `engine_retries_real` in a scratch copy: set `CARGO_TARGET_DIR` for the command, and look for `target/` inside the copy afterwards.

## Acceptance tests

Step 2a. The tests were written from `spec.md` and `test-cases.md` as design review 2 approved them, after main was merged into the branch. They are frozen at the commit “Add the acceptance tests of 201-engine-retries-check”; the main session records its hash on the board.

### Files

Eleven new files, in two new targets. No existing file under `tests/acceptance/` changed: no harness file, no manifest entry, no frozen file of another task.

| File | Holds |
| --- | --- |
| `tests/acceptance/tests/engine_retries/main.rs` | The modules of the target; takes in `tests/acceptance/tests/engine_core/support.rs` with `#[path]` and `#[allow(dead_code)]` |
| `tests/acceptance/tests/engine_retries/kit.rs` | The workflow texts, and what the frozen support file lacks for an attempt after the first one |
| `tests/acceptance/tests/engine_retries/retrying.rs` | Cases 1 to 5 and 14 |
| `tests/acceptance/tests/engine_retries/reasons.rs` | Cases 6 to 9 |
| `tests/acceptance/tests/engine_retries/start_failures.rs` | Cases 10 to 12 |
| `tests/acceptance/tests/engine_retries/next_attempt.rs` | Cases 13, 15 and 17 |
| `tests/acceptance/tests/engine_retries/delay.rs` | Cases 16 and 25 |
| `tests/acceptance/tests/engine_retries/gate.rs` | Cases 18 and 19 |
| `tests/acceptance/tests/engine_retries/halted.rs` | Cases 20 to 24 |
| `tests/acceptance/tests/engine_retries_real/main.rs` | The module of the target; takes in `tests/acceptance/tests/engine_core_real/support.rs` the same way |
| `tests/acceptance/tests/engine_retries_real/retries.rs` | Cases 26 and 27 |

### Tests

The number in a test name is the number of its case. `engine_retries` has 27 tests for the 25 cases, `engine_retries_real` has 2 tests for its 2 cases.

| Case | Test |
| --- | --- |
| 1 | `retrying::case_01_a_failed_attempt_is_retried_after_its_delay` |
| 2 | `retrying::case_02_the_last_failure_is_final` |
| 3 | `retrying::case_03_a_step_without_retries_fails_at_once` |
| 4 | `retrying::case_04_a_delay_of_zero` |
| 5 | `retrying::case_05_a_run_is_not_finished_while_a_step_waits` |
| 6 | `reasons::case_06_the_reasons_that_are_retried`, all five rows in one test |
| 6, second form | `reasons::case_06_the_wait_counts_from_the_end_that_the_result_names` |
| 7 | `reasons::case_07_a_stopped_attempt_is_not_retried` |
| 8 | `reasons::case_08_a_lost_attempt_is_not_retried` |
| 9 | `reasons::case_09_a_later_attempt_that_is_lost` |
| 10 | `start_failures::case_10_a_launcher_that_refuses_every_start` |
| 11 | `start_failures::case_11_a_working_directory_that_appears_between_two_attempts` |
| 12 | `start_failures::case_12_start_failures_use_up_the_attempts` |
| 13 | `next_attempt::case_13_the_secrets_are_fetched_at_every_attempt` |
| 14 | `retrying::case_14_the_settings_of_a_step_come_from_defaults_too` |
| 15, the launches | `next_attempt::case_15_retries_that_are_due_together_start_in_the_order_of_the_file` |
| 15, the gate | `next_attempt::case_15_retries_that_are_due_together_ask_the_gate_in_the_order_of_the_file` |
| 16 | `delay::case_16_a_delay_that_does_not_fit` |
| 17 | `next_attempt::case_17_the_output_folder_is_kept_and_a_step_does_not_learn_its_attempt` |
| 18 | `gate::case_18_the_gate_is_asked_once_per_attempt` |
| 19 | `gate::case_19_a_retry_that_waits_for_its_permit_when_the_run_needs_attention` |
| 20 | `halted::case_20_a_wait_is_dropped_when_the_run_needs_attention` |
| 21 | `halted::case_21_an_attempt_that_fails_after_the_run_needs_attention` |
| 22 | `halted::case_22_the_store_refuses_the_write_of_the_decision` |
| 23 | `halted::case_23_the_store_refuses_the_first_state_of_the_next_attempt` |
| 24 | `halted::case_24_an_attempt_that_fails_in_a_broken_run` |
| 25 | `delay::case_25_retry_delay`, 17 rows |
| 26 | `retries::case_26_a_command_that_succeeds_at_its_third_attempt` |
| 27 | `retries::case_27_the_wait_between_two_attempts` |

**The second form of case 6 is there by a ruling of the main session on finding G1 of design review 2**, not by the text of `test-cases.md`: the result of attempt 1 names `ended_at` T0 + 5 s, the clock stands at T0 + 7 s when the wait ends, the workflow is WAIT2, and the test expects `retry_at` and the deadline of the sleep at T0 + 35 s. It is the only test of the target in which the two moments differ, so it is the only one that fails when `retry_at` is counted from the clock.

How the notes of design review 2 were followed: the cases 15, 21 and 24 await `b waiting_for_retry`, `run needs_attention` and the write `b success` before the second attempt ends; case 14 starts from `Fixture::bare()` and accepts the whole text with a `NewVersion`; case 23 sets `fail_write("a running")` only after the event `a waiting_for_retry`; the cases 26 and 27 read a later attempt with `step_result` and with `read_log` and `attempt: Some(n)`; case 27 reads the state with `StateDocs::read` inside `poll_until` and waits for the pending sleep with `wait_for_pending(1)` through `within`. No workflow text of the two targets has a `check`, a hook, `notify` or `safe_to_restart` (TH11): the search of command case 46 finds nothing.

### What ran, and where

Nothing was built in the worktree’s own `target/` folder or in the main checkout. Two scratch copies under `target/acc-201/`, each with a build folder of its own set through `CARGO_TARGET_DIR`:

- `ws/`: the branch with the reviewer’s prototype of the engine from `target/dr2-201/ws/crates/pero-engine/`, as a stand-in, and the two new targets. The reviewer’s test files were not copied.
- `branch/`: the branch as it is, with the engine of 200, and the two new targets.

On macOS, in `ws/`:

| What | Result |
| --- | --- |
| `engine_retries` | 27 passed, in six runs, one of them with one thread |
| `engine_retries_real` | 2 passed, in seven runs: five with one thread, two with the default threads |
| `engine_core`, unchanged | 72 passed |
| `engine_core_real`, unchanged, one thread | 8 passed |
| `ops_wire_prune case_67`, alone, before anything else of the crate | passed |
| `cargo clippy -p pero-acceptance --all-targets -- -D warnings` | clean, also on the committed files |
| `cargo fmt --all -- --check` | clean, also on the committed files |

On Linux, in a container (`ubuntu:26.04`, an ordinary user, `ws/` mounted read-only): `engine_retries` 27 passed and `engine_retries_real` 2 passed with one thread, once with the temporary folders on ext4 and once on tmpfs. That run was made before a last change of two comment lines in the two `main.rs` files; nothing else differs between what ran there and what is committed.

After every run with a real wrapper, on both systems, `pgrep -fl "pero wrapper|pero daemon"` found nothing. The folder `.pero` in the home directory did not exist at the start and does not exist at the end.

### On the branch, before development

In `branch/`, on macOS:

- `engine_retries` does not compile. There is exactly one error: `error[E0432]: unresolved import pero_engine::retry_delay`, at `tests/acceptance/tests/engine_retries/delay.rs:7:5`. So until `retry_delay` exists, neither `cargo test --workspace` nor `scripts/check.sh` can build the acceptance crate on this branch.
- `engine_retries_real` compiles, and both tests fail. Case 26 ends with `left: Failed`, `right: Success`. Case 27 ends on the watchdog: “the watchdog of 60 seconds has passed while waiting for the state waiting_for_retry of the step a”.
- The frozen targets of 200 compile and pass there: `engine_core` 72 passed, `engine_core_real` 8 passed.

### Seeded faults

Every fault was a small change of my own to the prototype in `ws/` only, switched on one at a time by an environment variable, and the prototype was put back afterwards: `diff -rq` against the reviewer’s copy shows no difference. The file with the switch was not kept.

**A disclosure.** To seed the faults I read parts of the prototype’s `run.rs` in my scratch copy: the loop of a run, the start and the end of an attempt, the decision and the end of a run. That is more than taking the prototype as a black box. It happened after all 29 tests were written and had passed, and no test was changed afterwards.

In the target `engine_retries`: 35 faults, 33 caught, 2 survived.

| Fault | Caught by the cases |
| --- | --- |
| The decision never retries | 23 tests: all but 3, 7, 8 and 25 |
| One attempt too many | 2, 3, 10, 12, 14 |
| One attempt too few | 23 tests |
| Never more than two attempts | 1, 2, 10 |
| The delay ignores the multiplier | 1, 2, 10 |
| The delay counts the attempt that starts, not the one that ended | 1, 2, 10 |
| A later attempt is numbered 1 again | 16 tests |
| `retry_at` from the clock | 6, second form only |
| `retry_at` from the start of the attempt | 13 tests |
| The sleep ends later than `retry_at` | 18 tests |
| No wait at all | 18 tests |
| `started_at` of the next attempt is `retry_at` | 18 |
| `retry_at` kept in the `running` write | 1, 4, 6, 9, 11, 18 |
| A waiting step keeps its step permit | 18, and 15 in its gate form |
| Retries that are due together asked without order | 15, gate form |
| Retries that are due together asked in reverse | 15, gate form |
| A halted run starts a retry | 21, 24 |
| The wait is kept after the store refused the write | 21, 22, 24 |
| The wait is not dropped when the run needs attention | 20 |
| The decision of a halted run is `failed` | 21, 24 |
| A step that waits is marked `not_run` at the end | 1, 2, 4, 6 in both forms, 9, 10, 23 |
| `stopped` is retried | 7 |
| `lost` is retried | 8, 9, 19, 20, 21 |
| `start_failed` is not retried | 6, 10, 11, 12 |
| `timeout` is not retried | 6 |
| `signal` is not retried | 6 |
| Start failures do not use up the attempts | 10, 12 |
| The invocation of the earlier attempt is cleared | 6, 10 |
| An earlier attempt is changed by a later one | 9 tests |
| The result of the first attempt is read again | 13 tests |
| The result file of the first attempt is handed to a later one | 12 tests |
| The log of the first attempt is named again | 1, 11 |
| The attempt number reaches the environment of the step | 1, 13, 17 |

Survived:

- **A retry that comes due in the same pass in which the run halts is still asked for.** No acceptance case fixes the order of the two inside one pass. It is unit case 30 of `test-cases.md`; the developer’s unit test for it should fail under this fault.
- **The engine computes a linear delay**, delay × (1 + (n − 1) × (backoff − 1)), in place of calling `retry_delay`. With a multiplier of 2 that is the same number for the first and the second ended attempt, and no acceptance case has a step with four attempts; case 25 tests the function alone. Asked of the developer: unit case 28 with a row for a third ended attempt, for example a delay of 30 s, a multiplier of 2 and four attempts, where the third wait must be 120 s and not 90 s.

In the target `engine_retries_real`, seven of the same faults, one at a time: never retries (26 and 27 fail), no wait (27), the sleep ends later (26, 27), the log of the first attempt (26), the result of the first attempt (26, 27). “One attempt too many” and “`retry_at` from the clock” pass there; both are caught in process.

Not seeded: an output folder that is emptied between two attempts, secrets or a working directory kept from the first attempt, and a run that is finished while a step waits as a fault of its own. The cases 5, 11, 13 and 17 assert them, but no fault showed that they fail.

### The prototype and the specification

No difference shows through an acceptance case: all 29 tests pass against the prototype. One thing seen in the lines read for the faults, outside any acceptance case: the prototype’s `run.rs` has one `log::info!` line only, at the end of a run, so the line that LG1 asks for at a `waiting_for_retry` write seems to be missing there. That is unit case 31, for the developer.

### For the developer

- `kit::write_result_of` asserts that the last launch of the step has the attempt number the test names and the result file of that attempt, before it writes the result with a temporary file and a rename. A test that fails there says that the engine launched another attempt than the case expects.
- State documents are compared whole, so a field that the specification leaves out must be absent, and the attempts before the last one must stay as they were written.
- The cases 1, 2, 4, 10 to 13 and 18 compare whole lists of events or of calls.
- `pending_sleeps() == 0` is expected wherever a wait must be gone: the engine has to drop the sleep itself, not only stop acting on it.
- The cases 16 and 17 leave the run unfinished on purpose.
- A wrong expectation mostly ends on the watchdog of 60 seconds, not on an assertion: the message names what the test waited for.

### Not run

The whole acceptance crate, `scripts/check.sh`, the linter over the whole workspace, and the linter and the format check on Linux. None of them can pass on this branch before development, and in the scratch copy they would test the prototype.

### Leftovers

Nothing was removed with `rm`. The three build folders (two on macOS, one in the container) were cleared with `cargo clean`, and no `target/` folder was left inside a scratch copy.

- `target/acc-201/` in the worktree, ignored by git: `ws/` and `branch/` (the two scratch copies, sources only; `ws/` also holds the two scripts of the container run, `acc201-linux-root.sh` and `acc201-linux-user.sh`), `head.tar` (the archive of the branch the copies were made from), `proto-run.rs` and `fault-switch-run.rs` (two copies of the prototype’s `run.rs` as the reviewer left it; the second is misnamed), and `out/` with the output files of the runs.
- In the shared Docker volumes: the empty folder `u201` in `pero-linux-target-137`, and the folder `acc-201` with an empty `tmp` in `pero-linux-ext4`.

## Development 1

Step 3, iteration 1. Built from `spec.md`; the reviewer's prototype was not read and nothing was copied from it.

### What was done

All in `crates/pero-engine/src/`. No manifest and no lock file changed, and no file under `tests/acceptance/`.

- `retry.rs`, new. `retry_delay`, the one new public item (4.2, DL1, DL2): a checked power and a checked product, no loop over the attempts. And `retry_at(state, settings)`, private to the crate: the decision of RT2 to RT5 and the moment of DL3 from a step state and the settings of the step alone. It answers with the moment of the next attempt, or with nothing when the step has failed for good. `check_failed` is among the retried reasons; `lost` and `stopped` are not.
- `run.rs`. The three places of RT1 (200 A6 on an error of the launcher, 200 A7, 200 E6 for an attempt with a reason) go through one function, `attempt_failed`: it takes the decision, puts the status and `retry_at` into the state, and writes once. After a write of `waiting_for_retry` the permit is dropped, the line of LG1 is logged, and, in a run that neither needs attention nor is broken, one `Clock::sleep_until(retry_at)` is put into the set of the run task as a wait (WT1). The write of 200 A5 clears `retry_at` (WT4). A wait that completes arrives as `Arrival::Due`; after the ends of that poll the due retries are asked for in the order of the file, unless the run halted (WT3, HL1).
- `pending.rs`. `wait` adds a future that `drop_requests` drops with the requests to the gate, so the sleep of a waiting step is dropped at the moment the run halts (HL1, HL3). No new type.
- `lib.rs`. The module, the export of `retry_delay`, and the text of the crate.
- WT7 and the row Z4 of 5.11 needed no code: the run task ends when its set is empty, and a wait is in the set.
- Nothing reads `check` of a step (NC1, DS1); nothing calls `Clock::sleep` (DS2); no item of 200 section 4 changed (D20).

Unit tests, in `tests/retries.rs` (15 new; the crate has 59, it had 44):

| Case | Tests |
| --- | --- |
| 28 | Three tests of the decision from a state and the settings: every reason with an attempt left, with many left and without one; earlier start failures that use up the attempts; the moment from the end that the attempt names, up to `Timestamp::MAX`. One test at the engine: four attempts, delay 30 s, multiplier 2, and the waits 30 s, 60 s and 120 s, read from the state and from the deadline of the sleep. Two more: a state without an ended failed attempt, and the table of DL2 |
| 29 | `a` is retried and fails for good while `b` succeeds: the results read are `a 1`, `b 1`, `a 2` |
| 30 | The twin of the third test of `halted.rs` with a refused write; a retry that comes due in the poll in which an end is refused; the same with a lost attempt. One more: a wait that has not completed is dropped with its sleep when the run breaks. Each of the first three says in a comment which order no statement gives |
| 31 | A run with a secret, a command text and a start failure whose detail names a folder: three lines at `info`, compared whole, and no line of the run holds the secret value, the command text or the detail |
| 32 | Three steps whose attempts end in the order c, a, b: after one move of the clock the gate is asked a, b, c and the starts follow in that order |
| 33 | A step with a `check` whose files do not exist: code 0 gives `success` with no reason, no detail, no wait and no sleep; code 1 gives `waiting_for_retry` with `exit_code` |

Two changes to the test bench of 200, both in `tests/`: `TestLauncher::launch` answers with the last launch of a step, not the first, so `end` and `result` serve the latest attempt (the same for a step with one attempt); and the recording logger of `broken.rs` is visible to the other test modules, with a function that gives the lines of one run.

### Departures from the specification

None in behaviour. Two things that the specification leaves open were decided and are in `docs/open-questions.md` under `## 201-engine-retries-check`, marked as assumptions of development:

1. The line of LG1 is written after the write of `waiting_for_retry` has passed, not when the store refuses it.
2. The order inside one poll of the run task: ends, then the due retries are asked for, then the permits start.

The wording of the line of LG1 is mine, since the specification names only what it holds: `run <id> of the workflow <w> in the space <s>, step <key>, attempt <n>: ended with the reason <reason>, the next attempt is due at <retry_at>`.

### What ran, and where

On macOS, in the worktree, at the commit of the code:

| What | Result |
| --- | --- |
| `cargo test -p pero-engine` | 59 passed, four runs, one with one thread |
| `engine_retries` | 27 passed, three runs, one with one thread |
| `engine_retries_real` | 2 passed: first each case alone, then three runs with one thread and two with the default threads |
| `engine_core`, `engine_core_real` | 72 and 8 passed |
| `ops_wire_prune case_67`, alone, before the whole check | passed |
| `scripts/check.sh` | green: “all checks passed”, 88 test programs, 4 293 tests passed, none failed, none ignored |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | clean |
| The same with `--target x86_64-unknown-linux-gnu` | clean |

On Linux, in one container (`ubuntu:26.04`, aarch64, an ordinary user, the worktree mounted read-only, the temporary folders on ext4): the unit tests of `pero-engine` 59 passed, `engine_retries` 27 passed, `engine_retries_real` 2 passed with one thread.

After the runs with a real wrapper, on both systems, `pgrep -fl "pero wrapper|pero daemon"` found nothing. The folder `.pero` in the home directory did not exist at the start and does not exist at the end.

### Seeded faults

Each alone, in the scratch copy `target/dev1-201/ws/` with a build folder of its own, and taken out again: `diff -rq` of the engine crate against the worktree shows no difference afterwards. Only the unit tests of `pero-engine` were run against them.

| Fault | Unit tests that failed |
| --- | --- |
| A retry that comes due in the pass in which the run halts is still asked for (the check for a halted run taken away before the request of the due retries) | Both tests of case 30 with a due retry: the gate was asked twice for `a` |
| A linear delay, `delay × (1 + (n − 1)(backoff − 1))`, inside the decision, with `retry_delay` itself left right | `case_28_the_third_wait_of_a_run_is_a_power_of_the_multiplier` (at the engine) and `case_28_earlier_start_failures_use_up_the_attempts` (at the decision) |

Nothing survived of the two. Not seeded: an output folder emptied between attempts, secrets or a working directory kept from the first attempt, and a run that finishes while a step waits. The acceptance cases 5, 11, 13 and 17 assert them; no unit test of mine covers them, and no fault of mine shows that those cases fail.

### For the reviewer

- In a halted run an attempt that fails is still written `waiting_for_retry` and logged, and no sleep is created for it (HL2).
- `Pending::wait` and `Pending::request` differ by name only: both are dropped by `drop_requests`. The name says what the future is.
- The sleep is created when the wait is added, before the run task polls it, so the clock holds it from the moment the write has passed.
- Unit case 31 compares the `info` lines of its run whole, so a task that adds an `info` line to a run with retries changes that test.

### Not run

The night workflow and anything on GitHub; `scripts/check.sh` on Linux (the container ran the three engine targets only); the x86-64 tests (the Linux lint ran for that target, the container is aarch64); the acceptance targets against the seeded faults.

### Leftovers

Nothing was removed with `rm`. The scratch build folder on macOS and the one in the container were cleared with `cargo clean`.

- `target/dev1-201/` in the worktree, ignored by git: `ws/` (the scratch copy, sources only), `head.tar` (the archive it was made from), `linux-root.sh` and `linux-user.sh` (the scripts of the container run), and `out/` with the output files of the runs.
- In the shared Docker volumes: the folder `u201` in `pero-linux-target-137`, empty after `cargo clean`, and the folder `dev1-201` with an empty `tmp` in `pero-linux-ext4`.

## Publish

Attempt 1. No code and no test changed.

### What was merged

`origin/main` at `2535fd8` (the tasks 037 and 036, both in `pero-platform` and its acceptance targets, with their documents) was merged into the branch at `294271c`, without a conflict, as the merge commit `ccce947`. `docs/open-questions.md` merged by itself.

### What ran, on macOS, in the worktree, at `ccce947`

| What | Result |
| --- | --- |
| `ls -d ~/.pero` | It does not exist |
| `df -h /System/Volumes/Data` | 91 GiB free before the check, 86 GiB before the Linux lint |
| `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67`, alone and first | 1 passed |
| `scripts/check.sh`, whole, once | Exit 0, “all checks passed”: 89 test programs, 4 308 tests passed, none failed, none ignored. In it `engine_core` 72, `engine_core_real` 8, `engine_retries` 27, `engine_retries_real` 2 |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Exit 0, no warning and no error line |

The swap case 23 of `platform_walk` answered `Changed` 3 times in 100 000 calls and passed, which the case allows; case 24 answered it 0 times. The lines “did not run” are the known ones on macOS: `config_sources` case 26, `platform_walk` cases 13 and 14, one unit test of `pero-config` and case 43 (f). No test was rerun.

### What was confirmed before the push

- The tree was clean after the merge and after the runs.
- `git diff --exit-code 66ab84a HEAD` over the two target folders exits 0. The freeze commit holds no file `engine_retries.rs` or `engine_retries_real.rs` next to them.
- `git diff --name-status origin/main...HEAD -- tests/acceptance` names the eleven files listed under “Acceptance tests” above, all added, and nothing else.
- The added lines of `git diff origin/main...HEAD` hold no machine path, no account name, no email address and no `@` at all.

### Leftovers

Nothing was removed with `rm`. `target/publish-201/` in the worktree, ignored by git, holds the logs of the runs, the diff that was searched and the text of the pull request. The build output in `target/` was not cleared.
