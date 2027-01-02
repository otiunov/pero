# 207-engine-rerun-reuse: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, this file, and the section `## 207-engine-rerun-reuse` of `docs/open-questions.md`.

### What was read

- `docs/concept.md` (whole); `CLAUDE.md`.
- The specifications of 200, 203 and 159 (whole); of 013, 110, 111, 113 and 202 (the statements that this task cites).
- The code of `pero-engine` on main `5f5a608`: `engine.rs`, `run.rs`, `attempt.rs`, `error.rs`, `launch.rs`, `lib.rs`, the start of `adopt.rs`; of `pero-state`: the store trait, the layout, the file operations and the reading of step states; the contract types of a run, a step state and the rerun request.
- The frozen files `tests/acceptance/tests/engine_core/support.rs`, `engine_adopt/kit.rs`, `engine_adopt/main.rs`, `engine_core_real/support.rs` (the fixture) and the item list of `engine_adopt_real/kit.rs`.
- The specification of 204 in its own worktree, read only; it is not approved.
- Not read: anything of 205 and 206.

### The decisions, in short

- `Engine::rerun(Rerun) -> Result<StartedRun, RerunError>`; `Rerun::new(base, from_step, started_by, entropy)`.
- The base is a finished run of the same space and workflow; a run that is gone is not found.
- A step runs again when it is the chosen one, has no usable result, or needs a step that runs again; the rest is reused, and `reused_from` names the run that holds the output.
- The new run: the current accepted version, the interval of the base, its run attempt plus 1, the trigger `rerun`, the overrides of the base where the current version takes them, the source root and the variables of the moment.
- One symbolic link per reused step, made by the run task; a step whose reused input cannot be opened fails at its start.
- `adopt` is unchanged; every run task makes the missing links.

### The finding of the probe

The first run of the frozen targets against the prototype failed in one case: `engine_adopt`, `take_up::case_21_a_reused_step_and_a_state_that_the_workflow_does_not_know`, at the wait for the launch of `b`. The case seeds a reused step whose run does not exist. That is the check LK3 at work, and it is why `spec.md` has its section 7. With one more statement in the case, which creates the output folder of that run, all 117 cases of the target pass.

### What was run

All on macOS, in the scratch copy `target/design1-207/copy/` (the tracked files of main `5f5a608`, exported with `git checkout-index`), built into `target/design1-207/build/` through `CARGO_TARGET_DIR`. The prototype: a new `rerun.rs`, and changes of `engine.rs`, `error.rs`, `attempt.rs`, `run.rs` and `lib.rs` of the copy; two new test targets in the copy.

| Run | Result |
| --- | --- |
| `cargo build -p pero-engine` | built |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first | 1 passed |
| `--test engine_rerun` (the probe target, five cases) | 5 passed, after one fix of the probe's own code |
| `--test engine_core --test engine_retries --test engine_hooks --test engine_adopt`, first run | `engine_adopt`: 116 passed, 1 failed (case 21, by the watchdog of 60 seconds); the other three did not start, because cargo stops at the first failing target |
| The same four and `engine_rerun`, with the changed case 21 and `--no-fail-fast` | 117, 72, 64, 27 and 5 passed |
| `cargo test -p pero-engine --lib`, under a limit of five minutes | 99 passed; `RerunError` is 104 bytes |
| `--test engine_rerun_real` (one case), under a limit of ten minutes | 1 passed |
| `--test engine_core_real --test engine_retries_real`, then `--test engine_hooks_real --test engine_adopt_real`, each call under a limit of ten minutes | 8, 2, 3 and 3 passed |
| `cargo clippy -p pero-engine --lib -- -D warnings` | clean |
| `cargo clean` with the scratch build folder | 3.0 GiB removed |

Not run: anything on Linux, no container; `cargo clippy` for the tests; the whole acceptance crate; `scripts/check.sh`. Nothing was run in the worktree's own `target` or in the main checkout.

### Slips

- One shell call early in the session held two `&&` and started in the main checkout: it counted the lines of the two design files of 204 and listed that folder. It read only and changed nothing. Every later call kept to `cd <folder> && <one command>`.
- The first prototype edits of the scratch copy were made by one Python script passed to the shell, not with the file tools. They touched only files under `target/design1-207/copy/`. Every later edit used the file tools.
- No command was refused.

### Left on disk

Nothing of this can be removed without `rm`, so it stays, all under `target/design1-207/` of the task worktree, which git ignores:

- `copy/`: the scratch copy of the tracked tree with the prototype.
- `build/`: the scratch build folder, emptied by `cargo clean`.
- The outputs of the runs: `build1.txt`, `case67.txt`, `rerun1.txt`, `rerun2.txt`, `frozen-inproc.txt`, `frozen-inproc2.txt`, `unit.txt`, `rerun-real.txt`, `frozen-real1.txt`, `frozen-real2.txt`, `clippy.txt`.

The folder `.pero` in the home folder did not exist at the start of the session and does not exist at its end.

## Design iteration 2

After `design-review-1.md`: one P2 (F1) and seven P3 (F2 to F8). Before any edit, `origin/main` (`1133b0d`, with 205) was fetched and merged into the task branch with a merge commit, `96367b3`. 206 was not on main.

### How each finding was answered

| Finding | Level | Answer |
| --- | --- | --- |
| F1, the shape of `Engine` after 205 | P2 | Closed. Section 4 prints the block with six parameters and the bound `C: ResultChecker + 'static`. The new statements RC1 to RC4 (5.8) say what the result check means for a rerun, and decision D18 names them. Section 8 is rewritten for a main that holds 205. The counts are four places of the file system (LK8, section 6, the `lib.rs` row of section 10, entry A10) and nine frozen engine targets (sections 7, 8, 16, TR9). TR4 says that the alias of the kit of 203 means `NoChecker` and how the engine with a gate, a history and a checker is built. Case 59 and the unit case U13 are new. The probe built the six-parameter shape beside the nine frozen targets, and case 59 passes in it |
| F2, the form of the frozen change | P3 | Closed. The eight lines, the line numbers of main `1133b0d` and the four checks stand in `spec.md` section 7, in `test-cases.md` and in the entry of `docs/open-questions.md`. The probe applied the eight lines: 8 added and 0 removed, the format check reports nothing for the file, the linter of `engine_adopt` passes, 117 tests pass |
| F3, KL9 and `overridden` | P3 | Closed. KL9 no longer sends the person to `run_start`: it says that no command runs the interval again until a version takes the value, and what `overridden` means in a rerun. Entry A3 says both |
| F4, RR6 and the shared output | P3 | Closed. RR6 is worded on the engine and the store. KL10 is new: the output of a reused step is shared and not protected from the commands. Entry A10 has the line. Case 2 now compares the tree outside the new run before the call and after the end, which gives NR6 its case. A real probe case shows a command changing a file of the origin through the link; it is no acceptance case, because a frozen test would turn the limit into a promise |
| F5, what LK3 accepts | P3 | Closed by the stricter rule. LK3 reads the link first: the place is accepted only when it is a link whose text is the output folder of the origin and the folder opens. A folder, a file or a link with another text is refused; the new variant `StepStartError::ReusedLink` carries the text that was found. Case 45 changed (a folder at the place now fails the step), case 65 is new (a link with another text), case 50 stays (the right link made beforehand). KL5 and KL8 are reworded, U6 and U11 widened. The probe shows all four outcomes |
| F6, the rows of 110 and 113 | P3 | Closed. Section 6 has the row of the layout table of 110 and the second point of 113 PK5. KL1 and LK7 say what a finished rerun keeps when its origin is removed. Section 9 has the paragraph for `116-state-links` |
| F7, parts without a case | P3 | Closed. Case 60: the order of BA6 and that no later step is asked about. Case 61: step 9 of RR1 before step 10. Case 62: LK3 after the output folder and before the secrets. Case 63: a daemon that died between the links. Case 64 and the new sentence of LK1: a `reused` state whose key is no step of the workflow gets no link. Case 37: a dropped name that was in `overridden`. Case 2: NR6. Case 10: the text of `NoWorkflow`. The probe ran the cases 2 and 59 to 65, and 45 |
| F8, the order of the test runs | P3 | Closed. TR9 names the targets in the test process that run first and the real ones that run only after them, as a command of its own under a limit of at least ten minutes, never interrupted, with `pgrep -fl "pero wrapper"` afterwards |

No P3 finding stays open. The entries for the person were widened as the review asked: A1 (the dead end of the strict rule), A2 (a rerun can start a step that had succeeded), A3 (F3), A5 (the odd `recovered`), A7 (the warning reaches only the log), A8 (choice (b) would reopen 113 A10).

Section 9: the six paragraphs of iteration 1 are unchanged; the paragraphs for 116 and for 204 are new, in the words of the review. The counts: 48 statements (44 and RC1 to RC4), 65 acceptance cases (64 in `engine_rerun`, 1 in `engine_rerun_real`), 13 unit cases.

### Read and not read

Read of 205 on main: `engine.rs`, `checker.rs`, the frozen kit of `engine_check`, and the statements CK1 to CK3, CK13, CR3 and DC1 of its specification. Of the second iteration of the 204 design only that the statements HO7, GU3, RS3, KL5 and KL9 still stand; its text was not read again. Nothing of 206.

### What was run

All on macOS, with `--locked --offline`, in the scratch copy `target/design2-207/copy/` (the tracked files of the task branch after the merge, exported with `git checkout-index`), built into `target/design2-207/build/` through `CARGO_TARGET_DIR`. The prototype: a new `rerun.rs` with the creation of the run inside it, and changes of `error.rs`, `run.rs` and `lib.rs` of the copy; two new test targets; the eight lines of the ruling in `take_up.rs` of the copy. Every edit of the copy was made with the file tools.

| Run | Result |
| --- | --- |
| `cargo clippy -p pero-engine --lib -- -D warnings` | clean, after one fix of the prototype (a missing import) |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first | 1 passed |
| `--test engine_rerun`, first with ten cases, then with fifteen | 10 passed; 15 passed |
| `--no-fail-fast --test engine_core --test engine_retries --test engine_hooks --test engine_adopt --test engine_check`, under a limit of ten minutes | 72, 27, 64, 117 and 48 passed |
| `cargo fmt --all -- --check` | reports only the prototype files of the copy (`error.rs`, `lib.rs`, the probe target); nothing for `take_up.rs` |
| `cargo clippy -p pero-acceptance --test engine_adopt --test engine_rerun --test engine_rerun_real -- -D warnings` | clean |
| `cargo test -p pero-engine --lib`, under a limit of ten minutes | 114 passed: the 113 of main and one that bounds `RerunError` at 128 bytes |
| `--no-fail-fast --test engine_core_real --test engine_retries_real --test engine_adopt_real --test engine_hooks_real --test engine_rerun_real`, after the targets in the test process were green, one command under a limit of ten minutes, not interrupted | 8, 2, 3, 3 and 2 passed; `pgrep -fl "pero wrapper"` listed nothing afterwards |
| `git diff --no-index --numstat` of `take_up.rs` of the worktree against the copy | 8 added, 0 removed |
| `cargo clean` with the scratch build folder | 3.3 GiB removed; the folder `build/` is gone |

Not run: anything on Linux, no container; the whole acceptance crate; `scripts/check.sh`. Nothing was run in the worktree's own `target` or in the main checkout.

### Slips

None in this iteration. No command was refused. Two searches ended with an error of the search tool itself (a pattern that was too wide) and were run again with a plain pattern.

### Left on disk

Nothing of this can be removed without `rm`, so it stays, under `target/` of the task worktree, which git ignores:

- `target/design2-207/copy/`: the scratch copy of the tracked tree with the prototype of iteration 2.
- `target/design2-207/`: the outputs of the runs, `clippy-lib.txt`, `build-tests.txt`, `case67.txt`, `rerun.txt`, `rerun2.txt`, `frozen-inproc.txt`, `fmt.txt`, `clippy-tests.txt`, `clippy-tests2.txt`, `unit.txt`, `build-real.txt`, `real.txt`.
- `target/design1-207/`: what iteration 1 left, as listed above.
- `target/dr1-207/` is not of the designer: the design review left it.

The folder `.pero` in the home folder did not exist at the start of iteration 2 and does not exist at its end.

## Acceptance tests

Step 2a, by the acceptance test author, from `spec.md` and `test-cases.md` as design review 2 approved them (`c755ac2`). No implementation of this task was read: not the prototypes of the designer under `target/design1-207/` and `target/design2-207/`, and not the probes of the design reviewer under `target/dr1-207/` and `target/dr2-207/`. Read: the task folder (`spec.md`, `test-cases.md`, `design-review-2.md`, these notes), the four frozen files that the new targets take in, the `main.rs` files and parts of the cases of the frozen engine targets, the contracts, the store interface of `pero-state`, and, to write the stand-in below, the merged sources of `pero-engine` (`engine.rs`, `run.rs`, `attempt.rs`, `error.rs`, `lib.rs`, a part of `adopt.rs`). `design-review-1.md` was not read; the form of its ruling was taken from section 7 of the specification and from `test-cases.md`, which both carry it.

The branch was first updated from main: `git merge --no-ff origin/main` made the merge commit `417c197` (main `d379afc`, which holds 206), without a conflict.

### Files

Added, the in-process target `engine_rerun` (75 tests for the 64 cases 1 to 57 and 59 to 65; 73 before the ruling of the design reviewer, which added two, see “After the ruling of the design reviewer”):

- `tests/acceptance/tests/engine_rerun/main.rs`: the description of the target and the modules. It takes in three frozen files with `#[path]` and `#[allow(dead_code)]`, unchanged and never as a copy: `../engine_core/support.rs` as `support`, `../engine_adopt/kit.rs` as `kit`, `../engine_check/kit.rs` as `check_kit`.
- `tests/acceptance/tests/engine_rerun/rig.rs`: what the three frozen files lack (no test): the bodies `PARAMS2`, `PARAMS3`, `ONLY_AB` and `NEEDS_SECRET`; the base of TR2 (`Base`, `base`, `base_id`); the call of TR3 (`rerun_of`, `rerun`, `refused`, `refused_and_nothing_written`), generic over the gate, the history and the checker; the documents of a rerun that an earlier daemon left (`rerun_context`, `rerun_on_disk`); the looks at the place of an output (`out`, `out_new`, `link_text`, `nothing_at`, `folder_at`, `assert_link`); `assert_steps`; `head_lk3` and `start_failure`.
- `tests/acceptance/tests/engine_rerun/call.rs`: 8 tests.
- `tests/acceptance/tests/engine_rerun/refusals.rs`: 18 tests.
- `tests/acceptance/tests/engine_rerun/alive.rs`: 9 tests.
- `tests/acceptance/tests/engine_rerun/reuse.rs`: 11 tests.
- `tests/acceptance/tests/engine_rerun/params.rs`: 5 tests.
- `tests/acceptance/tests/engine_rerun/output.rs`: 12 tests.
- `tests/acceptance/tests/engine_rerun/restart.rs`: 5 tests.
- `tests/acceptance/tests/engine_rerun/closes.rs`: 4 tests.
- `tests/acceptance/tests/engine_rerun/more.rs`: 3 tests.

Added, the target with a real wrapper `engine_rerun_real` (1 test for case 58):

- `tests/acceptance/tests/engine_rerun_real/main.rs`: the description and the modules; `../engine_core_real/support.rs` is taken in as `support`, in the same way.
- `tests/acceptance/tests/engine_rerun_real/reads.rs`: 1 test.

Changed, one frozen file, by the ruling of design review 1 that review 2 confirmed (specification, section 7):

- `tests/acceptance/tests/engine_adopt/take_up.rs`: the eight lines of the ruling in `case_21_a_reused_step_and_a_state_that_the_workflow_does_not_know`, between the `.await;` of line 791 and `let engine = kit.engine();`, as the formatter writes them. No import line and nothing else changed.

`tests/acceptance/Cargo.toml` is not changed. The manifest has no `[[test]]` entry for any target: Cargo finds a target by its folder `tests/<name>/main.rs`, and the earlier engine targets are registered in no other way. No dependency was added.

None of the names `pero_exe`, `get_program`, `get_envs` and `current_exe` stands in a new file (searched).

### The tests and the cases

One test per case and per form. A case with several forms: 14, 20, 31, 36 and 43 have two tests each, 15, 18 and 25 three each; case 61 is one test (decision D9). That is 64 cases and 11 further forms, 75 tests. Form (c) of case 25 and the second form of case 36 are not in `test-cases.md`: their text is part B of the ruling on the acceptance tests in `design-review-2.md`.

`call.rs`:

| Test | Case |
| --- | --- |
| `case_01_a_rerun_is_created` | 1 |
| `case_02_the_rerun_runs_to_its_end_and_writes_nothing_outside_its_folder` | 2 |
| `case_03_the_interval_and_the_run_attempt_of_the_base` | 3 |
| `case_04_a_rerun_from_the_first_step_reuses_nothing` | 4 |
| `case_05_a_rerun_from_the_last_step_reuses_the_others` | 5 |
| `case_06_a_run_id_that_is_taken` | 6 |
| `case_07_the_store_refuses_the_creation` | 7 |
| `case_08_two_reruns_of_one_base` | 8 |

`refusals.rs`:

| Test | Case |
| --- | --- |
| `case_09_a_run_of_a_space_that_is_not_known` | 9 |
| `case_10_no_accepted_version` | 10 |
| `case_11_an_accepted_workflow_that_does_not_read` | 11 |
| `case_12_a_run_that_never_was` | 12 |
| `case_13_a_run_that_the_cleanup_has_moved_aside` | 13 |
| `case_14_a_step_that_the_workflow_does_not_have` | 14, the base of case 1 |
| `case_14_a_step_that_the_workflow_does_not_have_and_a_base_that_runs` | 14, the base with the status `running` |
| `case_15_a_base_that_is_queued` | 15, `queued` |
| `case_15_a_base_that_is_running` | 15, `running` |
| `case_15_a_base_that_needs_attention` | 15, `needs_attention` |
| `case_16_a_cancelled_run_is_a_base` | 16 |
| `case_17_a_base_without_a_context` | 17 |
| `case_18_a_run_state_of_the_base_that_does_not_read` | 18, the run state |
| `case_18_a_context_of_the_base_that_does_not_read` | 18, the context |
| `case_18_a_step_state_of_the_base_that_does_not_read` | 18, the state of `a` |
| `case_19_a_base_with_the_largest_run_attempt` | 19 |
| `case_20_no_run_is_answered_before_no_step` | 20 (a) |
| `case_20_not_finished_is_answered_before_the_largest_run_attempt` | 20 (b) |

`alive.rs`:

| Test | Case |
| --- | --- |
| `case_21_a_wrapper_that_lives_refuses_the_rerun` | 21 |
| `case_22_a_wrapper_that_is_gone_does_not_refuse` | 22 |
| `case_23_a_wrapper_that_is_unknown_does_not_refuse` | 23 |
| `case_24_a_lost_attempt_whose_wrapper_lives_refuses_the_rerun` | 24 |
| `case_25_a_state_that_is_no_step_of_the_current_version_is_not_asked_about` | 25 (a) |
| `case_25_an_attempt_that_ended_with_an_exit_code_is_not_asked_about` | 25 (b) |
| `case_25_an_earlier_attempt_that_was_lost_is_not_asked_about` | 25 (c), of the ruling |
| `case_60_of_two_living_wrappers_the_first_in_the_file_is_named` | 60 |
| `case_61_a_living_wrapper_is_answered_before_a_refused_value` | 61, (a) and then (b) with the same engine |

`reuse.rs`:

| Test | Case |
| --- | --- |
| `case_26_a_failed_step_beside_the_chosen_one_runs_again` | 26 |
| `case_27_a_step_beside_the_chosen_one_is_reused` | 27 |
| `case_28_a_diamond_from_its_failed_side` | 28 |
| `case_29_a_failed_step_before_the_chosen_one_runs_again` | 29 |
| `case_30_a_lost_step_and_a_reused_state_without_an_origin_run_again` | 30 |
| `case_31_an_output_folder_that_is_gone_is_no_result` | 31 (a) |
| `case_31_a_symbolic_link_at_the_place_of_the_output_is_no_result` | 31 (b) |
| `case_32_a_rerun_of_a_rerun_names_the_run_that_holds_the_output` | 32 |
| `case_33_an_origin_that_is_gone_makes_the_step_run_again` | 33 |
| `case_34_the_steps_and_the_needs_are_those_of_the_current_version` | 34 |
| `case_35_a_state_of_a_step_that_the_current_version_dropped` | 35 |

`params.rs`:

| Test | Case |
| --- | --- |
| `case_36_a_value_that_the_caller_gave_the_base_is_carried` | 36 |
| `case_36_a_carried_value_that_equals_the_current_default_stays_overridden` | 36, the second form, of the ruling |
| `case_37_the_defaults_are_the_current_ones_and_a_dropped_name_is_dropped` | 37 |
| `case_38_a_carried_value_that_the_current_version_refuses` | 38 |
| `case_39_the_version_the_hash_the_copy_and_the_source_root_of_the_moment` | 39 |

`output.rs`:

| Test | Case |
| --- | --- |
| `case_40_the_link_and_the_file_behind_it` | 40 |
| `case_41_an_origin_that_was_removed_fails_the_step_that_needs_it` | 41 |
| `case_42_the_check_is_made_for_the_steps_that_a_step_names_itself` | 42 |
| `case_43_the_second_needed_step_cannot_be_reached` | 43 (a) |
| `case_43_neither_needed_step_can_be_reached` | 43 (b) |
| `case_44_an_adopted_run_whose_origin_does_not_exist` | 44 |
| `case_45_a_folder_at_the_place_of_the_link_is_left_and_is_not_read` | 45 |
| `case_65_a_link_with_another_text_is_left_and_is_not_read` | 65 |
| `case_46_a_step_that_names_no_step_and_an_entry_are_not_checked` | 46 |
| `case_47_the_cleanup_removes_the_link_and_leaves_the_folder_it_names` | 47 |
| `case_48_a_rerun_under_a_gate_asks_for_nothing_of_a_reused_step` | 48 |
| `case_62_the_check_stands_after_the_output_folder_and_before_the_secrets` | 62 |

`restart.rs`:

| Test | Case |
| --- | --- |
| `case_49_a_queued_rerun_without_a_link_is_adopted_and_gets_it` | 49 |
| `case_50_a_link_of_an_earlier_take_up_stays` | 50 |
| `case_51_a_rerun_that_needs_attention_gets_its_link_at_the_take_up` | 51 |
| `case_63_one_link_of_two_was_made_before_the_daemon_died` | 63 |
| `case_64_a_reused_state_that_is_no_step_of_the_workflow_gets_no_link` | 64 |

`closes.rs`:

| Test | Case |
| --- | --- |
| `case_52_a_rerun_that_succeeds_right_after_the_failure_reports_the_recovery` | 52 |
| `case_53_a_success_of_a_later_run_in_between_and_nothing_is_reported` | 53 |
| `case_54_a_rerun_that_fails_after_a_success_reports_the_failure` | 54 |
| `case_55_the_hooks_of_a_rerun_get_the_environment_of_the_new_run` | 55 |

`more.rs`:

| Test | Case |
| --- | --- |
| `case_56_the_workflow_copy_and_the_end_of_the_base_are_not_looked_at` | 56 |
| `case_57_the_engine_holds_the_new_run_from_its_creation` | 57 |
| `case_59_a_rerun_on_an_engine_with_a_gate_a_history_and_a_checker` | 59 |

`engine_rerun_real/reads.rs`:

| Test | Case |
| --- | --- |
| `case_58_a_real_command_reads_a_file_of_a_reused_step` | 58 |

No case for the known limit KL10 and none with a cancel. No test sleeps or uses the polling helper; every await goes through `pero_acceptance::within`, directly or through a function of the frozen files or of `rig` that does (TR1). No network, temporary folders only, and the one secret value is the made-up one of the frozen support file.

### What could not be written as the case gives it

One point, and it needs a word of the design reviewer only if the reading below is not the intended one.

- **Case 1, “The summary: … run attempt 2”.** `RunSummary` (contract 013, `crates/pero-contracts/src/api/run.rs`) has no field for the run attempt, so the summary cannot show it. The test checks everything the summary has against `RunSummary::new` of the expected state and context (NR7), and checks the run attempt 2 on the stored context of the new run (NR3), which is the document that `RunSummary::new` was given. Nothing else of any case was left out or bent.

### Assertions beyond the words of the cases

Each with the statement it rests on. “Whole” means a comparison of the whole value with `assert_eq!`.

- **E1. The step states of the new run are compared whole, and as the exact list of the stored step states** (`assert_steps`; cases 1, 4, 5, 16, 22, 23, 26 to 35, 56). A case names the status and `reused_from`; the test also asks that a `waiting` state has nothing else, that a `reused` state has no attempt, no `invocation`, no `not_run` and no `retry_at`, and that the run has no state of another key. Rests on NR2 (“status `waiting` and nothing else”; “status `reused`, `reused_from` with its origin, no attempt, no `invocation`, no `not_run`, no `retry_at`. No state is built for an entry”) and on RU6.
- **E2. Case 1: the stored run state and the stored context are compared whole**, and the summary whole with `RunSummary::new` of those two. The case names the status, the run attempt, the trigger, the interval and the actor. The whole values add: `started_at` T0, no `ended_at`, no request (NR1); version 1, the hash of the accepted copy, no source root, no variable of the space (NR5); no parameter and nothing overridden (NR4, for a workflow without parameters); the summary as NR7 words it.
- **E3. Case 6: the list of events is exactly two `create`, the first refused and the second not.** The case names the id and the three states. Rests on RR3 (“the only writes that the store was asked for are the calls of `create_run`, of which the last succeeded”) and RR4. The test also asks that the run has exactly three step states (NR2).
- **E4. Case 7: the fields of `RerunError::Create` (`demo`, `w`) and its source `CreateRunError::ContextMismatch`.** Section 4 gives the fields; the source is what `RecStore::fail_create` of the frozen support file answers, and the frozen case of `engine_core` for `StartRunError::Create` asserts the same. “The launcher was not called” is asserted as: the list of events is the one refused `create` (a start would stand in it) and `KitLauncher::all_questions()` is 0 (RR5).
- **E5. Case 8: the first of the two ids is `RID`.** Rests on TR3. The trigger of both contexts is compared whole, so it also names the step `b` (NR3).
- **E6. The address of the base in a refusal, where the case names the variant alone**: `run == B(60)` in `NoRun` (13, 20a), `NoContext` (17), `NotFinished` (15, 20b), `LastAttempt` (19), `StepAlive` (24, 61a); the fields `demo` and `w` of `ReadWorkflow` (11); the status `running` in `NotFinished` of 20b. Rests on section 4: “In every variant `run` is the address of the base”, and the fields of each variant.
- **E7. Case 23: P1 was asked once.** The case says “`Ok`, as case 22”, and case 22 says it. Rests on BA6 (“asks `StepLauncher::is_alive(process)` once … An error goes on as well”).
- **E8. Case 24: nothing was written, and no gate was asked.** The case names the answer alone. Rests on RR5.
- **E9. Case 38: no gate was asked** (the call is made on an engine with the recording gate, and the list of events is empty). The case says “Nothing was written”. Rests on RR5.
- **E10. The run ends `failed` in the cases 43 and 62 (the case names the end in 62 and the state of the step in 43), and the failed step has exactly one attempt in the cases 43 and 44.** Rests on LK3 (“The attempt ends as 200 says for a failed check of a start … 201 decides about a retry as for every start failure”): the bodies `JOIN` and `CHAIN` give the step no retry, so the step is `failed` after one attempt, and a run with a failed step is `failed` (200).
- **E11. Case 48: after the grant of the run the list of events is compared whole** (`create`, `ask run`, `grant`, `run running`, `ask b`), and at that moment `OUT(RID, a)` and `OUT(RID, c)` are the links of LK1, with their texts. The case names the two events that follow the grant and that `ask a` and `ask c` never stand in the list. Rests on NR8 and on LK1 (“after the write of 200 O1 … and before anything else of the take-up”: the request for `b` is of the take-up, so the links are there when `ask b` is).
- **E12. The text of a link, where the case says that the place “is a link” or that “the link … is there”**: `OUT(B(60), x)` in the cases 51 and 64 (and 49 through “the link of case 40”, which names the text), and `OUT(RID, a)` as the text of the link of case 58. Rests on LK1 (“The text of the link is the path that the store gives, unchanged”).
- **E13. Case 50: the text of the link is compared twice**, at the launch of `b` and after the end of the run. Rests on LK2.
- **E14. Case 59: the stored state of `a` is compared whole** with the `reused` state of case 1. The case says “`a` is `reused` from `B(60)`”. Rests on NR2 and NR8 (“no reused step is ever written again”).
- **E15. Two checks of a start, not of the engine:** case 33 asks that nothing is at the folder of `B(120)` before the call; case 56 asks that the stored run state of the base has no `ended_at` before the call; case 63 asks that nothing is at `OUT(RID, b)` before the adoption; case 6 asks that the seeded finished run has the address `RID`. They show that the start of the case is what the case says.
- **E16. The cases 42 and 44: `OUT(RID, a)` is the link of LK1, with its text, although nothing is at its target.** Case 42 asks it after the end of the run, with the text `OUT(B(60), a)`; case 44 asks it after the adoption has failed `b`, with the text `OUT(2026-12-24T03-00-00Z_0007, a)`. The cases name the folder that is gone and what becomes of the steps, not the link. Rests on LK1 (“It is made whatever is at the target, also nothing”) and LK7. Added after the seeded fault 85 (no link when nothing is at the target) had passed every test.
- **E17. Case 29: the trigger of the stored context is `rerun` of `B(60)` from the step `c`.** The case names the plan alone (“All three `waiting`”). Rests on NR3 (“`trigger` is `Trigger::Rerun { based_on, from_step }` with the id of the base and the step of the call”). In case 29 the step of the call is not the first step of the file that runs again, and the cases whose trigger a test compares (1 and 8) have no such step. Added after the seeded fault 96 (the trigger names the first step that runs again) had passed every test.

Nothing else is asserted beyond the words of a case. In particular no test compares the words of the system in a `detail`: the head `HEAD_LK3` and the `: ` after it are the words of `test-cases.md`, and case 65 compares a `detail` that holds no word of the system, whole.

### Decisions

Each with what it rests on.

- **D1. No line of the manifest.** The brief asks to register the targets “exactly as the earlier engine targets are”: they are registered by their folder alone, so nothing is added to `tests/acceptance/Cargo.toml`.
- **D2. A call that a case expects to be refused is made on `kit.engine_gated(&kit.gate_at_once())`**, so that “no gate was asked” (the line above the refusals, and RR5) can be seen: a request to the recording gate stands in the list of events, which the test compares with the empty list. TR4 gives `Kit::engine()` “unless the case names a gate”; the refusals name the gate in the line that stands above them. The frozen case 13 of `engine_core` does the same for `start_run`. Calls that a case expects to succeed use `Kit::engine()`, except the cases 48 and 59, which name their engine. Case 16 stands in the part of the refusals and is an accepted call: the line above that part is not applied to it.
- **D3. “Nothing was written”** is: the tree of the data root before the call, the call, `Fixture::settle` (32 turns of the runtime, so that a run task that was started by mistake would show), then the list of events is empty and the tree is the one from before (`rig::refused_and_nothing_written`). “`is_alive` was never asked” is `KitLauncher::all_questions() == 0`.
- **D4. The seeded states of a base are those of the frozen kit**: `kit.success(x, 1)`, `kit.failed(x, 1)`, `kit.lost(x, 1)`, `kit.open_with(x, P)`, `kit.lost_with(x, 1, P)`, whose attempt times are those of the kit (they begin at T0, after the start of the base). No statement of this task reads the time of an attempt of the base. `c: not_run` has the reason `step_failed` with the failed step of the case in a failed base, and `cancelled` in a cancelled base (contract 012). A base that is `queued` gets no second write of the run state, as `Kit::seed` does for a queued run; every other status is one write after the creation (TR2).
- **D5. The context of a base** is that of the frozen support file for its body, with the id and the `started_at` of `B(s)`; a case changes what it names. For the bases of `PARAMS` the three values are written out (`region` `us`, `limit` 3, `full` false, and in case 37 `full` true), with `overridden` as the case says.
- **D6. Case 6: the finished run with the id `RID`** is the earlier run `P(0, success)` of the frozen kit (`Kit::earlier(CHAIN, 0, RunStatus::Success)`), whose id is `RunId::new(T0, 7)`.
- **D7. The cases with an adoption that name no time** (50, 51, 63, 64) adopt at T0 + 100 s, as the cases 44 and 49 do, and their steps end at T0 + 101 s and T0 + 102 s. The seeded rerun (TR2, 203 TA3) gets its `reused` states in the documents of the creation, as `create_run` was given them (NR2), the state `zz` of case 64 too; `b: lost` of case 51 is `kit.lost("b", 5)`, one more step state after the creation.
- **D8. Case 44** seeds what the frozen case 21 of `engine_adopt` seeded before its change, without the state `zz` of that case, which case 64 has.
- **D9. Case 61 is one test**: (b) is made “with the same engine” after (a), so the two calls cannot be two tests. “P1 was asked about once for each call” is the count 1 after (a) and 2 after (b).
- **D10. “The link is the one the test made”** (50, 63) and “The link is still the one the test made” (65) are the text of the link, read with `std::fs::read_link` (TR6). A link that was replaced by one with the same text cannot be told from it this way.
- **D11. “No entry of a notification has a state”** (53) and “no entry of `on_failure` has a state” (55) are asked of the entries that the bodies have: `notify_recovered.0` and `notify_failed.0` of `NOTE`, `on_failure.0` of `CHAINH`.
- **D12. Case 62 gives the provider a value for `TOKEN`** (the made-up value of the frozen support file), so that a `fetch` would succeed and the absence of `fetch` in the list of events is the order of LK3 and not a provider that fails.
- **D13. Case 42: “`c` is launched”** is exactly one launch of `c`. Case 46: exactly one launch of `b` and one of `always.0`.
- **D14. Case 58** names the actor as `Actor::User { name: "alice" }`, because the frozen support file of the real target has no `alice()`; the entropy is 7, and the clock is set through `Real::clock`.

### What was run

On this branch the two new targets do not build before development, so they ran against a stand-in. The scratch copy `target/acc-207/copy/` is an export of the tree of this branch; the change of the engine was written into its `crates/pero-engine/src/` from the specification alone (`rerun.rs` new; `error.rs`, `engine.rs`, `lib.rs` and `run.rs` changed) and was built into a folder of its own, `target/acc-207/build/`, through `CARGO_TARGET_DIR`. The stand-in builds every case, so no case is “not shown”. Nothing of the stand-in is committed, and it is not the code of the task. Every command had `--locked --offline` and every test run a time limit.

On the Mac, in the scratch copy with the stand-in, in this order:

| Command | Result |
| --- | --- |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67`, first and alone | 1 passed |
| `cargo test -p pero-acceptance --test engine_rerun` | 73 passed, in every run without a fault, with the 73 tests that the design reviewer ruled on. With the two tests of the ruling, which are the tests as they are committed: 75 passed (“After the ruling of the design reviewer”) |
| `cargo test -p pero-acceptance --test engine_adopt`, with the eight lines | 117 passed |
| the five other frozen in-process engine targets | `engine_check` 48, `engine_core` 72, `engine_hooks` 64, `engine_notice` 56, `engine_retries` 27: all passed |
| `cargo test -p pero-acceptance --test engine_rerun_real`, after the in-process targets were green, as a command of its own under a limit just below ten minutes (570 s and 590 s, the longest the tool allows), not interrupted | 1 passed, in each of its three runs; `pgrep -fl "pero wrapper"` found nothing after each |
| `cargo clippy -p pero-acceptance --all-targets -- -D warnings` | exit 0, no warning |
| `cargo fmt --all -- --check` | passes |

The last round of this table ran on the last state of the copy, which holds the tests exactly as they are committed (the two trees of `tests/acceptance` were compared and do not differ): `case_67` alone, then `engine_rerun`, then `engine_adopt` and the five other frozen in-process targets, then the real target, then the linter and the format check.

On the Mac, in the worktree itself, with the merged engine and without the stand-in (the frozen change; the new targets do not build there and were not asked for):

| Command | Result |
| --- | --- |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67`, first and alone | 1 passed |
| `cargo test -p pero-acceptance --test engine_adopt` | 117 passed, as many as on main |
| `cargo clippy -p pero-acceptance --test engine_adopt -- -D warnings` | exit 0 |
| `cargo fmt --all -- --check` | passes, on the tree as committed |
| `git diff --numstat origin/main -- tests/acceptance/tests/engine_adopt/take_up.rs` | `8 0` |
| `git diff --stat origin/main -- tests/acceptance/` | `engine_adopt/take_up.rs` with 8 lines and the 13 files of the two new folders; nothing else |

These six were made twice, the second time on the tree of the commit that holds the tests.

On Linux, in a container of the image `ubuntu:26.04` (aarch64, the pinned toolchain from the volume of the loop), the scratch copy mounted read-only, the build in a folder of its own in the volume, the tests as an ordinary user with their temporary folders on a tmpfs. The setup of the container installs a linker with `apt-get`, which uses the network; no test does. Two runs:

| Command | Result |
| --- | --- |
| `ops_wire_prune case_67`, first and alone, in both runs | 1 passed |
| `engine_rerun` | run 1: 73 passed, twice on the tmpfs and once with the temporary folders on ext4; the known faults 1, 16, 60, 68 and 69 failed the same tests as on the Mac. Run 2, with the tests as they are committed: 73 passed |
| `engine_adopt`, with the eight lines (run 1) | 117 passed |
| `engine_rerun_real`, after the in-process target, a command of its own | run 1: 1 passed on the tmpfs and 1 passed on ext4; run 2: 1 passed. `pgrep -fl "pero wrapper"` found nothing after each |
| `cargo fmt --all -- --check` | passes in both runs |
| `cargo clippy -p pero-acceptance --all-targets -- -D warnings` | run 1 failed on one line of the fault switches of the stand-in (a `clone` of a `Copy` value), before it reached the tests; that line was corrected in the copy. Run 2: exit 0 |

So the links of reused outputs behave on Linux as on the Mac, on a tmpfs and on ext4, in the harness and with a real wrapper.

### The faults

Seeded in the stand-in, against `engine_rerun` only; no fault was seeded against the real target. The stand-in reads the number of one fault from an environment variable, so one build serves every fault run: the test program is started once for each fault, under a time limit. The run without a fault passed before and after (73 passed). The known fault 1 was shown to fail first. The table is the last series, which ran every fault once more against the tests as they are committed. A test is named by its case.

79 faults seeded. With the 73 tests that the design reviewer ruled on: 74 caught, 5 survivors. With the 75 tests as they are committed: 76 caught, 3 survivors (S1 to S3, which stay with the unit cases). The two tables show the series with the 73 tests, and the rows of the faults 94 and 98 also what the two added tests do.

In `rerun` (the statements RR, BA, RU and NR):

| Fault seeded in the stand-in | Cases that fail |
| --- | --- |
| 1. no step of the base has a usable result (the known fault) | 1, 2, 5, 16, 22, 23, 27, 28, 32, 34, 35, 40, 41, 42, 43 (both), 45, 46, 47, 48, 55, 56, 57, 59, 62, 65 |
| 2. a space that is not known is answered as `NoRun` | 9 |
| 3. no accepted version is answered as `NoRun` | 10 |
| 4. the run state of the base is read before the accepted workflow, so `NoRun` is answered before `NoWorkflow` | none: **survivor S1** |
| 5. `NoStep` is answered before the run state is read | 20 (a) |
| 6. `NotFinished` is answered before `NoStep` | 14 (the base that runs) |
| 7. `LastAttempt` is answered before `NotFinished` | 20 (b) |
| 8. a base that needs attention is accepted | 15 (`needs_attention`) |
| 9. a cancelled base is refused | 16, 21, 22, 23, 24, 25 (a), 60, 61 |
| 10. a base without a context is answered as `NoRun` | 17 |
| 11. the largest run attempt is not refused | 19 |
| 12. step states that do not read count as no states | 18 (the state of `a`) |
| 13. a run state that does not read is answered as `NoRun` | 18 (the run state) |
| 14. every step has a usable result with the base as its origin, whatever its state says | 21, 22, 23, 26, 29, 30, 31 (both), 32, 33 |
| 15. a `success` state is a usable result without a look at the folder | 31 (both) |
| 16. the look of RU1 follows a symbolic link | 31 (b) |
| 17. a `reused` state has the base as its origin | 32 |
| 18. a `reused` state without `reused_from` has the base as its origin | none: **survivor S2** |
| 19. the third rule of RU3 is applied once, over the plan as it stood before the pass | 4 |
| 20. `from_step` is reused when it has a usable result | 4, 5, 34, 35, 42, 54 |
| 21. the third rule of RU3 is applied in one pass, in the order of the file | none: **survivor S3** |
| 22. BA6 asks about every state of the base that is not a reused step, the states that are no step of the current version included | 25 (a) |
| 23. an attempt that ended with another reason is asked about | 25 (b) |
| 24. a lost attempt is not asked about | 24 |
| 25. an error of `is_alive` refuses the call | 23 |
| 26. the later steps are asked about after a wrapper that lives | 60 |
| 27. `StepAlive` names `from_step` | 21 |
| 28. the parameters are checked before the wrappers | 61 |
| 29. `is_alive` is asked twice | 21, 22, 23, 60, 61 |
| 31. no value of the base is carried | 36, 37, 38, 61 |
| 32. a value of the base is carried whether or not its name is in `overridden` | 36, 37 |
| 33. a carried value that is refused becomes the default | 38, 61 |
| 34. a name that the current version dropped stays in `params` | 37 |
| 35. `overridden` is that of the base | 37 |
| 36. the run attempt is always 2 | 3, 32 |
| 37. the interval runs from the start of the base to the call | 1, 3 |
| 38. the trigger is `manual` | 1, 8, 29 |
| 39. `started_by` is the daemon | 1 |
| 40. the version and the hash are those of the base | 25 (a), 34, 35, 37, 39 |
| 41. the source root is that of the base | 39 |
| 42. a reused state keeps the attempts and the `invocation` of the base | 1, 2, 5, 16, 22, 23, 27, 28, 32, 34, 35, 56, 59 |
| 43. the next try of an id has the same entropy | 6 |
| 44. `rerun` makes the links itself, before it answers | 1, 40, 45, 48, 65 |
| 45. the new run is not put into the list of the engine | 57 |
| 46. `rerun` writes the run state of the base | 1, 2, 6, 48 |
| 47. a base without `ended_at` is not finished | 56 |
| 48. the workflow copy of the base is read and must pass the check | 56 |
| 49. a creation that the store refuses is answered as `IdsTaken` | 7 |
| 50. the summary is built from the context of the base | 1 |
| 51. a `reused` state with `reused_from` is a usable result without a look at the folder | 33 |
| 82. the look of RU1 is made in the folder of the base and not of the origin | 32 |
| 93. `NotFinished` always names the status `running` | 15 (`queued` and `needs_attention`) |
| 94. a carried name is put into `overridden` only when its value differs from the current default | none of the 73 (**survivor S4**); since the ruling 36 (the second form) |
| 96. the trigger names the first step of the file that runs again | 29 |
| 98. BA6 looks at the first attempt that has a process and is open or lost, not at the last attempt | none of the 73 (**survivor S5**); since the ruling 25 (c) |

In the run task (the statements LK and NR8):

| Fault seeded in the stand-in | Cases that fail |
| --- | --- |
| 60. no link is made | 2, 32, 40, 42, 43 (a), 44, 47, 48, 49, 51, 55, 57, 63, 64 |
| 61. the links are made before the gate is asked for the run | 48 |
| 62. the text of the link ends with a slash | 2, 32, 40, 42, 43 (a), 44, 47, 48, 49, 51, 55, 57, 63, 64 |
| 63. the right link is put over a link that is already there | 65 |
| 64. no link is made at an adoption | 44, 51, 63, 64 |
| 65. no link is made at the take-up of a run that needs attention | 51 |
| 66. the check of LK3 is left out | 41, 43 (both), 44, 45, 62, 65 |
| 67. the check does not read the link, it only opens the folder | 45, 65 |
| 68. a link with another text is accepted | 65 |
| 69. the check does not open the folder behind the link | 41, 43 (both), 44, 62 |
| 70. only the first needed step is checked | 43 (a) |
| 71. the needed steps are checked in the reverse order | 43 (b) |
| 72. the check is also made for what the needed steps need in turn | 42 |
| 73. an entry of a close is checked, for every step of the workflow | 46 |
| 74. the check is made before the output folder of the step | 62 |
| 75. the check is made after the secrets | 62 |
| 76. an error of `read_link` is answered as `ReusedLink` | 45 |
| 77. `ReusedLink` names the expected text as the one that was found | 65 |
| 78. the error names the path of the target and not the place | 41, 43 (both), 44, 45, 62, 65 |
| 79. every reused state is written again after `running` | 2, 48 |
| 80. the gate is asked for the reused steps | 48 |
| 81. a link is made for every `reused` state of the store, also for one that is no step of the workflow | 64 |
| 85. no link is made when nothing is at its target | 42, 44 |
| 90. a link is made only for a reused step that a step which runs names | 32, 42, 48, 64 |

Every fault run ended with the exit code of a failed test or with success; none ran into its time limit.

The faults 85 and 96 had passed every test in their first series. They are caught by the assertions E16 and E17, which were added for them, and the table shows the series after that.

The five survivors of the 73 tests, each with what was proposed for it. None of them is closed by an assertion that a statement gives to an existing case, so nothing was added for them before the ruling. The design reviewer then ruled: S1 to S3 stay with the unit cases U12, U1 and U2 of the developer, and S4 and S5 are closed by one added test each.

- **S1 (fault 4), RR1 and RR2.** When the workflow has no accepted version and the run does not exist either, `NoRun` is answered in place of `NoWorkflow`. Case 10 has a base, so the two answers do not meet in it. The unit case U12 (the counting store: the four reads in their order, none after a refusal) covers it: this fault reads the run state before the accepted workflow. So a unit test of the developer is owed and is already in `test-cases.md`; it was not run here. A further form of case 10 with no run `B(60)` would show it in the acceptance tests too; it is not owed.
- **S2 (fault 18), RU2.** Case 30 has the state of `b` as `reused` without `reused_from`, and TR2 makes an output folder only for a `success` state, so nothing stands at `OUT(B(60), b)`: a stand-in that takes the base as the origin of such a state finds no folder there and lets `b` run again all the same. The unit case U1 (the table with and without `reused_from`, with and without a folder) covers it and is in `test-cases.md`. A further form of case 30 would close it in the acceptance tests: the same base with a folder at `OUT(B(60), b)`, `rerun(B, c)`, and `b` is `waiting`.
- **S3 (fault 21), RU3.** One pass in the order of the file gives the same plan as the fixed point whenever every step stands after the steps it needs, and every body of the frozen files is written so. The unit case U2 is exactly this and is in `test-cases.md`. An acceptance form would need a body of its own with a step before a step it needs; it is not proposed.
- **S4 (fault 94), NR4.** No case carries a value that equals the current default. Proposed: a further form of case 36, in which the context of the base has `limit` 3 and `overridden` with `limit`, and the new context has `overridden` with `limit` alone; or a row of U4. **Closed by the ruling:** the test `case_36_a_carried_value_that_equals_the_current_default_stays_overridden` fails under fault 94.
- **S5 (fault 98), BA6 (“the last attempt of its state”).** No case has a state with more than one attempt. Proposed: a further form of case 25, (c): the state of `b` has two attempts, the first `lost` with the process P1 and the last ended with an exit code; P1 is alive; `rerun(B, b)` answers `Ok` and P1 was asked 0 times. Or a unit test of the developer. **Closed by the ruling:** the test `case_25_an_earlier_attempt_that_was_lost_is_not_asked_about` fails under fault 98.

### Not run

- `scripts/check.sh` and the whole of `cargo test --workspace`: on the branch the two new targets do not build before development. In the scratch copy only the targets named above ran.
- The frozen targets with a real wrapper other than the new one (`engine_core_real`, `engine_adopt_real`, `engine_notice_real` and the others), and the unit tests of the crates: not against the stand-in.
- The thirteen unit cases U1 to U13 are the developer’s.
- No fault was seeded against `engine_rerun_real`, by the rule of the task.
- On Linux the five other frozen in-process engine targets did not run against the stand-in; `engine_adopt` did.
- Nothing was pushed and no pull request was opened.

### Slips and refused commands

No command was refused.

- The first version of four new files was not formatted; `cargo fmt --all -- --check` showed it, and they were formatted before anything was shown.
- `engine_rerun_real/reads.rs` did not compile at first (a temporary that was dropped while borrowed). The linter over all targets found it before the real target ran.
- Waiting: while a background run was still going, a second waiting command was started several times against the note of the tool, and the summary file of the fault runs was looked at a few times while the series ran. All of them ended by themselves; nothing was stopped.
- Some searches were wider than needed, and one named a file that does not exist.
- An entry of the list of assertions (E17) first described the plan of case 29 wrongly; it was corrected before the commit.

### Left on disk

In the worktree, under `target/acc-207/` (ignored by git; nothing there can be removed without `rm`):

- `copy/`: the scratch copy with the stand-in, and `copy/acc207/` with the scripts of the container runs.
- `build/`: the build folder of the scratch copy, emptied with `cargo clean` at the end of the step (18340 files, 3.0 GiB removed) and again after the runs for the ruling (8663 files, 1.7 GiB removed).
- `faults.sh`, `wait-lines.sh`, the folder `faults/` with one log per fault, the summaries `faults-known.txt`, `faults-all.txt`, `faults-batch2.txt`, `faults-batch3.txt`, `faults-final.txt` and `faults-ruling.txt`, and the logs of the runs (`run-*.log`, `clippy-*.log`, `wt-*.log`, `linux-run-1.log`, `linux-run-2.log`).

The build output of the worktree’s own `target/` grew by the runs in the worktree and was not cleaned, as the task asks.

In the volumes of the loop: the empty folders `u207a` in the build volume (`/tgt/u207a`) and in the ext4 volume (`/e/u207a`); their contents were removed with `cargo clean` and by the tests themselves. No container of this step is left, and `pgrep -fl "pero wrapper"` found nothing at the end.

The folder `.pero` in the home folder did not exist at the start of this step and does not exist at its end.

### The pause and the two commits

The person paused the loop before this step was closed, and resumed it later. At the pause the work was committed as `e1320c2`, “WIP, not frozen: …”. That commit already holds every file under `tests/acceptance/` in the form that the design reviewer then ruled on: between the pause and the ruling no test file changed, only these notes. What was still open at the pause was run after it, on the Mac: the linter over all targets and the real target on the last state of the scratch copy, and once more the checks of the frozen change on the tree of the commit; they are in “What was run”. No container ran after the pause. The commit that closes the step, `3c8647d`, follows `e1320c2` and changes this file alone, so the files of the two new folders and `engine_adopt/take_up.rs` are the same in both.

### After the ruling of the design reviewer

The design reviewer ruled on `3c8647d` in the section “Ruling on the acceptance tests of step 2a” of `design-review-2.md` (commit `507c9cd`): changes requested. The point on case 1, E1 to E17, D1 to D14 and the eight lines of `take_up.rs` stand; S1 to S3 stay with the unit cases U12, U1 and U2; two tests are added for S4 and S5. Exactly that change was made, and nothing else:

- `tests/acceptance/tests/engine_rerun/alive.rs`: the new test `case_25_an_earlier_attempt_that_was_lost_is_not_asked_about`, form (c) of case 25 as part B of the ruling gives it (BA6). The `use` line of the kit comes back with one more name, `lost_attempt`. No other line changed.
- `tests/acceptance/tests/engine_rerun/params.rs`: the new test `case_36_a_carried_value_that_equals_the_current_default_stays_overridden`, the second form of case 36 as part B gives it (NR4). No existing line changed.
- `tests/acceptance/tests/engine_rerun/main.rs`: the sentence of the head that counts the forms, three `//!` lines; no line of code.
- No existing test changed or was renamed, and no other file under `tests/acceptance/` changed. `engine_adopt/take_up.rs` is as in `3c8647d`. Nothing under `crates/` differs from main.

Both forms could be written as the ruling gives them; nothing was chosen. One thing beyond its words: each of the two tests has a doc comment of two lines that says where the text of its form stands.

`engine_rerun` now has 75 tests, and `engine_rerun_real` 1, for the same 65 cases.

What ran for this change, on the Mac only, in the scratch copy with the stand-in, which holds the tests exactly as they are committed (the two trees of `tests/acceptance` were compared and do not differ), from an empty build folder, with `--locked --offline` and a time limit on every test run, all in the test process:

| Command | Result |
| --- | --- |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67`, first and alone | 1 passed |
| `cargo test -p pero-acceptance --test engine_rerun` | 75 passed, the two new tests among them |
| the same with fault 94 | 74 passed, 1 failed: `case_36_a_carried_value_that_equals_the_current_default_stays_overridden` |
| the same with fault 98 | 74 passed, 1 failed: `case_25_an_earlier_attempt_that_was_lost_is_not_asked_about` |
| the same with no fault, after the two | 75 passed |
| `cargo clippy -p pero-acceptance --all-targets -- -D warnings` | exit 0, no warning |
| `cargo fmt --all -- --check`, in the scratch copy and in the worktree | passes |

So all 75 tests pass against the stand-in with the tests as they are committed, fault 94 now fails the new test of case 36 and fault 98 the new test of case 25, and the linter and the format check of the acceptance crate pass. Of the 79 faults 76 are now caught; the three that are left are S1 to S3.

A fault of the stand-in is switched on by an environment variable of the test process, so the sources of the stand-in were not touched for the two fault runs: their checksums before and after are the same.

Not run for this change: `engine_rerun_real` and the other engine targets (no file of them changed, and the ruling asks for none); anything on Linux (the ruling asks for none, and no container was started); the other 77 faults again. The two new tests have run on no Linux system.

No slip that I know of in this round, and no command was refused. At its end `pgrep -fl "pero wrapper"` found nothing, and the folder `.pero` in the home folder does not exist.

## Development 1

The branch was first updated with main `a2f0d1e` (tasks 204 and 153) by an ordinary merge commit, `5f741c8`; the merge was clean. The code of the task is one commit on top of it, `6ddb848`. Everything is in `crates/pero-engine/src/`; no file under `tests/acceptance/` was touched, no dependency was added and `Cargo.lock` is unchanged. `Engine` has no new member, so `notify_failed` and `bare` of the notice tests are as 204 left them. No open question was added.

### Files

| File | Lines added / removed | What |
| --- | --- | --- |
| `rerun.rs` (new) | 374 / 0 | `Rerun`, `Engine::rerun`, `plan_reuse`, `rerun_params` |
| `engine.rs` | 220 changed | the creation of a run shared by `start_run` and `rerun`: `create_run`, `Creation`, `NotCreated`; the read of the accepted version (`accepted`, `NotAccepted`) and of the space variables (`vars_of`) |
| `error.rs` | 160 changed | `RerunError` with its 14 variants; `StepStartError::ReusedOutput` and `ReusedLink` |
| `run.rs` | 84 changed | LK1 in `Driver::run` (`link_reused`, `origin_of`), LK3 in `prepare`, `Command.needs` |
| `attempt.rs` | 56 changed | `is_output_folder`, `link_reused_output`, `check_reused_output` |
| `lib.rs` | 25 changed | the module, the exports, the text of the crate |
| `run/close.rs` | 1 / 0 | `needs: &[]` in the command of an entry |
| `tests/mod.rs` | 1 / 0 | the module of the unit tests |
| `tests/rerun.rs` (new) | 1333 / 0 | 20 unit tests |

In all 9 files, 2181 lines added and 73 removed.

### Unit cases

All of U1 to U13 of `test-cases.md` are written, and the case of finding F10. U1 is one table of 72 rows plus the row of a step with no state; it holds the row the ruling names, a state `reused` without `reused_from` with a folder at the place of that step in the base, and the step runs again. U2 is as written. U12 uses a bench with no accepted version and no run: the answer is `NoWorkflow` and the only read is that of the accepted workflow; a second test shows that no read follows a refusal. U6, U8 and U13 are each more than one test. F10 has two tests: a run taken up as running with the cancel request gets its links before the first `always` entry starts, and a rerun cancelled while queued gets none.

### Readings, for the code reviewer to rule on

1. **Where LK1 stands after 204.** The specification names `run_admitted` in `run.rs`. After 204 the links are made in `Driver::run`, directly before `take_up()`, under the condition that the write of `running` was not refused (`broken.is_none()`). That one place also stands before a take-up with the cancel request, which is the part of LK1 and F10 that falls to the second of 204 and 207 to land. A run that is cancelled while queued returns before this place and gets no link.
2. **`run/close.rs`.** Section 12 does not list it. It got one line, because `Command` has a new field `needs` and the command of an entry is built there.
3. **More shared in `engine.rs` than the creation.** Besides `create_run`, the read of the accepted version and the read of the space variables are shared by `start_run` and `rerun` (`accepted`, `vars_of`), so that both answer alike. `json_value` became `pub(crate)`.
4. **The looks of `plan_reuse`.** The look at the folder (RU1) is made for every step whose state allows reuse, before the closure over `needs`. So a step that runs again only because a step it needs runs again may have been looked at. RU5 allows it; the look is never made for `from_step` or for a state that cannot be reused, which U3 shows.
5. **NR4.** A carried value is checked with `check_value` only. The specification names no other check for it, so the check for a NUL byte that a value given to `start_run` gets is not made.
6. **U6, “a missing parent is only logged”.** The helper returns the error and the run task logs it at warn level. One test shows the helper, another shows the run with the log line.
7. **Where the unit tests live.** In `src/tests/rerun.rs`, next to the other unit tests of the engine; `plan_reuse` and `rerun_params` are `pub(crate)` for them.
8. **Size.** The product code is about 570 lines and the unit tests 1333, both above the estimate of section 10. The table of U1 is most of the difference.
9. **`engine_adopt` has 116 tests**, one fewer than before 204, as design review 2 foresaw.

No departure from the specification that I know of, and no acceptance test defect.

### What ran

On the Mac, in the worktree, with `--locked` and a time limit on every run:

| Command | Result |
| --- | --- |
| `cargo clippy -p pero-engine --all-targets -- -D warnings` | exit 0 (after one type alias and six lints in the tests were fixed) |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67`, first and alone | 1 passed |
| `cargo test -p pero-engine --lib` | 166 passed (146 of main and the 20 new) |
| `engine_rerun` | 75 passed |
| `engine_adopt`, `engine_cancel`, `engine_check`, `engine_core`, `engine_hooks`, `engine_notice`, `engine_retries` | 116, 109, 48, 72, 64, 56, 27 passed |
| `engine_rerun_real`, then `engine_cancel_real`, `engine_core_real`, `engine_retries_real`, `engine_hooks_real`, `engine_adopt_real`, `engine_notice_real`, each alone under 600 s, none interrupted | 1, 3, 8, 2, 3, 3, 2 passed; `pgrep -fl "pero wrapper"` found nothing after each |
| `scripts/check.sh`, once | exit 0, “all checks passed”, 106 test programs, none failed |
| the freeze check against `00b9097` | silent |

On Linux, one container `pero-linux-dev1-207` (`ubuntu:26.04`, arm64, Rust 1.101.0, started with `--rm --init`, the source read-only, the tests as an ordinary user, with `--locked --offline`):

| Command | Result |
| --- | --- |
| `ops_wire_prune case_67`, first and alone | 1 passed |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 |
| `cargo test -p pero-engine --lib` | 166 passed |
| `engine_rerun`, `engine_adopt`, `engine_cancel` | 75, 116, 109 passed |
| `engine_rerun_real`, alone under 600 s | 1 passed; `pgrep` found nothing |
| `cargo clean` of the folder of this step | 9538 files removed |

Not run: on Linux the whole check and the other real-wrapper targets; no fault was seeded anywhere. `design-review-1.md` was read in part only, and of task 204 only what the start message of this step says about it.

No command was refused. The folder `.pero` in the home folder did not exist at the start and does not exist at the end.

### Left on disk

- `target/dev1-207/` in the worktree: the logs of the runs above and three scripts of the Linux run under `linux/`. Ignored by git; it can only be removed with `rm`.
- The build output in `target/` of the worktree has grown.
- In the Docker volume `pero-linux-target-137` the folder `u207d`, emptied by `cargo clean`. No container is left; no volume and no image was made.

## Publish

Attempt 1, by a developer session whose only job was to publish. No code and no test changed.

- **Main had not moved.** After `git fetch origin`, `origin/main` is `a2f0d1e`, which is already an ancestor of the branch (the merge `5f741c8` of development 1). Nothing was merged.
- **Nothing was run with cargo and no container was started**, because integration 1 ran the whole check on this very tree (`eedabcf`; the two commits after it change files of the task folder only): green on the Mac (106 test programs, 5253 tests) and on Linux (106 test programs, 5250 tests).
- **Checked before the push**, each with one command, at the head `a410fc2`:
  - the tree is clean;
  - the freeze holds: `git diff --exit-code 00b9097 HEAD` over the two new folders and `engine_adopt/take_up.rs` is silent;
  - `git diff --name-only origin/main HEAD -- tests/acceptance` names the eleven files of `engine_rerun/`, the two of `engine_rerun_real/` and `engine_adopt/take_up.rs`, and nothing else;
  - no changed line of the diff against `origin/main` holds a path of a home folder, the user name of the machine or an `@` (so no email address); the same search finds a word that is known to be in the diff;
  - the home folder has no `.pero`;
  - no pull request is open in the repository.
- No command was refused.
- Left on disk: the folder `target/publish-207/` in the worktree with the body of the pull request, ignored by git.

The push, the pull request and the result of the check on GitHub follow this commit and are in the report to the main session, not in this file.
