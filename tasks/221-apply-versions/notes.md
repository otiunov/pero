# 221-apply-versions: notes

## Design, iteration 1

### What was read

`CLAUDE.md`, `.claude/agents/designer.md`, `docs/concept.md` (whole), and the specifications this task builds on: 220 (whole; sections 12, 13 and the note for 221), 016 (B21 to B43, sections 7 and 11), 013 (B1 to B7), 111 (whole; sections 6, 7, 12), 156 (5.4 and the statements tagged `[shown]`), 140 (section 14), 134 and 101 (their notes for 221), 014 (B8, AW11), 150 (N3, Z4, A5), 131 (D21, D22, the reserved name, and the note for 221 and 222 in its section 10), 012 (its note for 221 and 222). Code: `crates/pero-preflight/src`, the workflow store of `pero-state` and its errors, `pero-access` (`Admitted`, `Identity`, `Scope`), the API types of the three commands in `pero-contracts`, `pero-config` (`Space`, `Config`, `SecretProvider`), the clock. The board was read for the neighbours of this task (152, 157, 222, 223, 231, 300, 303, 304) and for the free ids.

### The prototype

A throwaway crate with a workspace of its own, outside the workspace members: `target/design1-221/proto/`. It holds the interface of section 5.2 of the specification, built against the real `pero-access`, `pero-config`, `pero-contracts`, `pero-preflight` and `pero-state`, and 18 scenes in `tests/scenes.rs` and `tests/more.rs`. Every root of a scene is a temporary folder below `target/design1-221/tmp/`; no `pero` process was started. The outputs are beside it: `proto-scenes.txt`, `proto-scene11.txt`, `proto-scene12.txt`, `proto-more.txt`, `proto-more-j.txt`.

What it showed, and where the two documents quote it:

- The interface compiles, and `cargo clippy` with the lint set of the workspace passes. It failed once: with `source: StorageError` in the two `Leftover` variants both error types were 128 bytes, and `clippy::result_large_err` fires at 128. With `Box<StorageError>` both are 88 bytes. This is statement ER6 and case 28.
- Every expected value of `test-cases.md` of kind A comes from a run of a scene, with these exceptions, which follow from statements of 111 and were not run: the apply with a base version over a record of a newer format (case 78, second action; 111 DM6), and that the workflow is as it was after `AuditFull` (case 81; 111 RM3 and AC8).
- The call lists of section 6 (ST3, DL2) were recorded with a store that wraps the `FileStore`.
- The check runs on the blocking pool: with the one thread of a pool of one held, an apply stays pending over 200 polls, makes no store call and leaves no data root; a dropped apply leaves none either; and the time of the record is the time after the gate (cases 43 to 45).
- One step: a second future in the same `join!` sees the state before the first store call and after the last, and nothing between (cases 65 and 89).
- The examples E1 to E5 of the specification are the JSON that scene 12 printed.

What it does not show:

- **Linux.** The design ran on macOS only. The cases 73, 74 and 95 to 97 rest on the system refusing to remove a folder with the call that removes a file. macOS answers “Operation not permitted”; Linux answers `EISDIR` for `unlink` of a folder. Both are errors that `FileStore` returns as `StorageError::Remove` (`crates/pero-state/src/file/io.rs`: only “not found” is taken as success), and the cases compare the variant and the path, not the cause. Not run on Linux by the design.
- A volume that hangs and a crash of the machine: section 7 and D17 of the specification argue from 220 T3 and from 014 AW11; nothing was run.

### The eight notes of the main session

1. *No removals on `Removal::Absent`; nothing awaited between the three calls of a delete.* D9, DL2, DL3; cases 85, 86, 88, 89; reading case 68.
2. *A paused state left for a name without a record.* The design does the opposite of the stub: an apply that creates a workflow removes the leftovers first (D10, ST3, PS1; cases 65, 69, 70, 77). A1, for the person. A removal by the reload keeps both, and an accept by the reload does not clear (note for 222).
3. *A workflow file cut short can still parse.* This task reads no workflow file and no accepted copy from disk: the text and its hash come from the request. Readers of the copy go through `accepted_workflow`, which compares the hash at every read, and an apply of the accepted text writes a cut or missing copy anew (D18, section 7; case 82).
4. *A machine crash after an accept.* D19 and section 7: the design assumes that the text can be applied again from where it came from; no flush and no second copy. A10, for the person.
5. *No bound on checks in flight.* Passed on, with three reasons, to a proposed task `224-preflight-check-bound` (D17, section 12). A5, for the person. What this task does guarantee: a check that hangs has written nothing and holds nothing but its thread and its connection (CK3; cases 43, 45).
6. *Control characters and the stack.* `check_file` runs only inside `spawn_blocking`, with the default stack (D5, CK2; case 43, reading case 51). The crate logs one line, with names and a path of the store, and never a text of a request (D16, LG1, LG2; cases 50, 75, 99, reading case 100).
7. *Sources behind a replaced link.* The functions open nothing below a source root or a spaces root; the only questions to the file system are those of `check_file` (kind and mode of paths). No reader is designed, and nothing is needed from 136 (D18).
8. *What is handed to 152, 222, 300 and the others.* Section 13 of the specification.

### Where the design departs from earlier advice

- 111, section 12, advised the two removals also on `Removal::Absent`. Not taken (note 1 of the main session; 013 B6). The gap this leaves, a delete in which the daemon died, is closed by D10.
- 111, section 12, advised that a delete reads `accepted_record` first and refuses a damaged record without removing. Not taken: D13, A3, for the person.
- The stub of 156 answers `conflict` when there is no next version and lets a created workflow adopt a leftover pause. Section 9 of the specification lists the differences; `163-api-stub-apply-align` is proposed to bring the stub in line.

### For the design review

The points that carry the most weight, in the designer’s view:

- D10 with ST3: the clear before the accept, only without a base version and only when `accepted_record` answers `Ok(None)`, and the claim that every error after the clear is `internal` (D12, ER3; case 80).
- D13 and DM3: a delete that removes and then answers `internal`.
- D17: no bound, and whether the three reasons hold.
- D2 and FR1: a second look at the admission inside the functions, against 140’s “do not decide who may do what”.
- D3: `TargetSpace` as a new owned type beside `CheckEnvironment`, because of the blocking thread and the system space.
- D11 and A14: “one step” resting on 111 GN3.

### Leftovers

Nothing in the source tree. Everything the design wrote besides the four documents is below `target/design1-221/`, which git ignores: the prototype, its build output in `proto-target/`, the outputs of its runs, extracts of other specifications (`refs-*.txt`, `board*.txt`) and the empty folder `tmp/`. `cargo clean` removes all of it with the rest of `target/`; nothing needs `rm`.

## Design review 1

The review is `design-review-1.md`. This section only records what the review left behind and could not remove with the commands of “Cleanup”.

### Leftovers

- Docker, from the Linux runs of the review: the volume `pero-linux-target-221` (the build output of the reviewer's probe), and the folder `/e/dr1-221` with an empty folder `tmp` in the volume `pero-linux-ext4`. No container is left: every run was `docker run --rm`.
- `target/dr1-221/` in the task worktree, which git ignores: the sources of the probe and the logs, 272 KiB. `cargo clean` removes it with the rest of `target/`; nothing needs `rm`.

## Answers to design review 1

Design iteration 2. The review ruled that the design stands: the three departures from earlier advice are right, “one step” holds with the `FileStore`, the task is one pull request, 163 goes to the board and 224 does not. So no decision changed. What changed is the test cases, some wording, one small public method, and one question that is passed on.

### The findings

1. **P2, the cases 65 and 89 depended on scheduling and did not see the fault they are there for.** Both are rewritten without a watcher and without a second future. `REC` notes with every call the number of the poll of the command's future during which the call was made; the case counts the polls itself, through `counted` (`test-cases.md`, “The poll number”). Case 65 (a): on the runtime of the cases 43 to 45, with the pool held, the apply is polled 50 times, the gate opens, and the four store calls of a create over leftovers have one poll number, greater than 50. Case 65 (b): on the ordinary runtime, a create over leftovers, a replace, an unchanged apply that changes the root and an apply with a base version each have one poll number. Case 89: a delete is polled once by hand and is complete, with its three calls at the poll number 1, and the same for a delete of nothing. The specification says what the cases check: ST4 (all the store calls of an apply fall into one poll of its future), DL2 (a delete awaits nothing but its store calls, so with a `FileStore` its future is complete at its first poll) and D11. The table “Which statement is held by which case” gives ST4 to 65, 68 and 89; the cases 64 and 90 stay and hold GN6 only, as the review said. The runs are below.
2. **P3, a check that leaves out the pools, the `PATH` or the default notifications.** Taken. Case 49 has three more parts: (c) a text that names a pool of the space and starts with a program that only a folder of the space's `path` holds answers `created`, and two findings in `DEV`; (d) and (e) a default command of the space, in `notify_failed` and in `notify_recovered`, whose program is not found refuses the file with a finding at `notify_failed.0` or `notify_recovered.0`. With the fault seeded (a check built with no pools, an empty `path` and no default command) each of the three parts fails.
3. **P3, A1 and the one pause that is forgotten without a delete.** Taken. One passage in A1 (specification, section 14, and `docs/open-questions.md`) and one note for 302 (section 13): a folder-managed space that is changed to `api` while the file of a paused workflow is missing.
4. **P3, the way out before the path in `DamagedRecord`.** Taken. The text is now `the record of the workflow <workflow> is damaged, and a base version cannot be compared with it: an apply without a base version replaces the file <path>` (specification 5.2 and 5.3, with a sentence on the order; the cases 15 and 76). Case 27 has a second value: with a path of 5,000 letters the cut message still holds the way out.
5. **P3, a source root with control characters.** Decided: this task refuses no source root that `validate()` of the contract accepts, and passes the question on. New: decision D22 and assumption A17, for the person (specification, sections 2 and 14; `docs/open-questions.md`); the question for 016 Q13 in section 12, “Needed in a contract”; and in section 13 one note each for 152 and 153, for 161 (the dashboard pages) and for 200, and one more sentence in note 7 for 300. No frozen case holds that such a root is accepted, so a contract that later refuses it changes no test of this task.
6. **P3, X1 of 220.** Taken, and G4 with it. Section 3 of the specification says that X1 of 220 (“and nothing else”) and G4 of 220 (“the crate writes no log”) end with this task, what holds from now on, and that no frozen test holds either; WS1 and section 10 point there.
7. **P3, a failed delete that removed the workflow.** Taken. `DeleteError::removed(&self) -> bool`, `true` for `Damaged` and `Leftover` (specification 5.2, statement ER7; note 3 for 300 and the note for 231 use it). The cases 20 to 25 check it for every value built by hand, and the cases 85, 94, 95, 97 and 98 for errors of real calls.
8. **P3, DM4 and a tombstone that cannot be used.** Taken as a statement of its own, DM5, with a sentence in D14, and the new case 110: a tombstone of a newer format with both leftovers by hand; an apply with a base version answers `conflict` and a delete `not_found`, and neither changes anything; an apply without a base version answers `internal` with the path of the tombstone, and both leftovers are gone.
9. **P3, case 4 took its configuration from another test target.** Taken. The configuration `LAB` stands in `test-cases.md` with its two files, its four variables and the value that `TargetSpace::of` must give; each of the eight members differs from its empty value and from the default. Case 5 uses it too.
10. **P3, “as any user, root included”.** The five cases no longer rest on the system: the removal that fails is made by `REC` with a failing method (`remove_paused_state`, `remove_last_interval`, also both), which answers `StorageError::Remove` with a path of its own. So there is no user for whom they cannot hold, and no case needs a condition or a `did not run`. The head of `test-cases.md` now says what the cases rest on and what was tried: an ordinary user, nobody as the user id 0. What is no longer frozen here is that the `FileStore` answers `StorageError::Remove` when the system refuses a removal; that is a statement of 111, and it was run in the old form by the design on macOS and by the review on Linux.

Section 12: 163 stays, with the dependency as the review wrote it (221 merged; 152 and 153 do not wait). 224 is no longer in the table of the split; it stands under “A proposal for the person, not a task”.

### What was run

A second throwaway crate, `target/design2-221/proto/`: the library of iteration 1 with the new text, `removed()` and six faults behind features, and `tests/steps.rs` with nine scenes. Every root of a scene is a temporary folder below `target/design2-221/tmp/`; no `pero` process was started. macOS, 12 processors, an ordinary user, a debug build; every program ran under an alarm. The outputs are in `target/design2-221/runs2/`.

- **The rewritten cases under load, without a fault.** The four scenes of the cases 65 (a), 65 (b) and 89 (once outside a runtime and once, as the document writes it, inside the local runtime of an async case), 500 rounds each, with 0, 16 and 48 threads that spin: in every one of the 6,000 rounds the expected outcome, and no other.
- **The faults, seeded again.** One `tokio::task::yield_now().await` at each of five places, 300 rounds each with 0 and with 16 spinning threads. In every round the case that is there for the fault fails:

  | The yield | Case 65 (a) | Case 65 (b) | Case 89 |
  | --- | --- | --- | --- |
  | Between `accepted_record` and the removals of an apply (the review's first) | fails | fails for the create | |
  | Between the removals and `accept_workflow` (the review's second) | fails | fails for the create, the replace and the unchanged apply | |
  | Between `remove_workflow` and the removals of a delete (the review's third) | | | pending after one poll, one call made |
  | Between the two removals, in an apply and in a delete | fails | fails for the create | pending, two calls made |
  | Before the first store call of a delete | | | pending, no call made |

  A cell without a text: the fault is not in the code that the case runs, and the case passes.
- **The new parts.** Case 49 (c) to (e), with and without the fault of finding 2; the cases 73, 74 and 95 to 97 with the failing methods; case 110 in the order of the document; the text of the cases 15 and 76 and the cut of case 27; `removed()` of the seven variants; the configuration `LAB` with the value of case 4 and the comparison of case 5; both error types are still 88 bytes. Every expected value of the changed cases comes from these runs.

Not run: Linux, the user id 0, a release build. On Linux the review ran the forms of iteration 1. The rewritten cases take one thing from the system that the old ones did not, the mode of a file that case 49 makes, and they no longer take the answer of the system to the removal of a folder; nothing in them is known to differ between the two systems, and that is a reading, not a run.

### Leftovers

`target/design2-221/` in the task worktree, which git ignores: the sources of the prototype (`proto/`), the outputs of the builds and runs (`runs2/` and the text files beside it), and the empty folder `tmp/`; 392 KiB. The build output of the prototype was cleared with `cargo clean` for that crate. The rest goes with `cargo clean` in the worktree or with the worktree; nothing needs `rm`. `target/design1-221/` is as it was.

## Design review 2

The review is `design-review-2.md`. This section only records what the review left behind and could not remove with the commands of “Cleanup”.

### Leftovers

- Docker, from the two Linux runs of the review: the folder `/tgt/dr2` in the volume `pero-linux-target-221` (the build output of the reviewer's probe), and the folder `/e/dr2-221` with an empty folder `tmp` in the volume `pero-linux-ext4`. No container is left: every run was `docker run --rm`.
- `target/dr2-221/` in the task worktree, which git ignores: the sources of the probe, the logs and the two container scripts, 492 KiB. The build output of the probe on macOS was cleared with `cargo clean` for that crate. `cargo clean` removes the rest with the rest of `target/`; nothing needs `rm`. `target/dr1-221/` of review 1 is as it was.

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` of design iteration 2 (design review 2, approved). The implementation code of `crates/pero-preflight/src` was not read, and neither were the prototypes of the design and of the reviews under `target/`. Before the tests were written the branch was updated with main (the merge commit 2a44496).

### The files

The task adds twelve files under `tests/acceptance/`, all new, all in `tests/acceptance/tests/apply_versions/`, and changes no other file there: no line in `tests/acceptance/Cargo.toml` (the target is found by its `main.rs`; every dependency it uses is already listed), nothing in `tests/acceptance/src/`.

| File | Holds |
| --- | --- |
| `tests/acceptance/tests/apply_versions/main.rs` | The rules of the target and the list of its modules |
| `tests/acceptance/tests/apply_versions/support.rs` | The names of `test-cases.md`: the texts and their hashes, `TMP` with `DEV`, `DEV_FOLDER`, `TEAM` and `TEAM_FOLDER`, the callers, `NAMES`, `COUNT`, `REC` with the poll numbers and the failing methods, the polls by hand, the runtime with a held blocking pool, the log listener, the starts |
| `tests/acceptance/tests/apply_versions/surface.rs` | Cases 1 to 6 |
| `tests/acceptance/tests/apply_versions/errors.rs` | Cases 7 to 28 |
| `tests/acceptance/tests/apply_versions/accepted.rs` | Cases 29 to 42 |
| `tests/acceptance/tests/apply_versions/check.rs` | Cases 43 to 50 |
| `tests/acceptance/tests/apply_versions/front.rs` | Cases 53 to 59 |
| `tests/acceptance/tests/apply_versions/store_calls.rs` | Cases 60 to 67 |
| `tests/acceptance/tests/apply_versions/leftovers.rs` | Cases 69 to 74 |
| `tests/acceptance/tests/apply_versions/damaged.rs` | Cases 75 to 82 and 110 |
| `tests/acceptance/tests/apply_versions/delete.rs` | Cases 83 to 98 |
| `tests/acceptance/tests/apply_versions/log_records.rs` | Case 99 |

### The tests

98 tests for the 97 cases of kind A (1 to 50, 53 to 67, 69 to 99, 110). No case is left out. The name of a test starts with `case_<n>_`, and `<n>` is the case it covers; a case with several parts or starts is one test that walks them and names the failing part in its message. Case 65 is the one case with two tests, because the document puts its two parts on two runtimes: (a) on the runtime of the cases 43 to 45, (b) on the runtime of every other case. The cases 51, 52, 68 and 100 to 103 are by reading and the cases 104 to 109 are unit cases; none of them is here.

- `surface`: `case_1_every_name_is_imported_from_the_crate_root`, `case_2_the_functions_ask_nothing_of_the_store_and_the_provider_but_the_traits`, `case_3_a_call_with_an_rc_of_the_store_runs_in_a_local_task`, `case_4_of_takes_the_eight_values_of_a_space_from_the_configuration`, `case_5_environment_is_the_environment_that_the_configuration_gives`, `case_6_the_system_space_is_served_through_a_value_built_by_hand`.
- `errors`: `case_7_apply_not_admitted`, `case_8_apply_other_space`, `case_9_apply_request_has_the_text_and_the_kind_of_its_inner_error`, `case_10_apply_folder_managed`, `case_11_apply_worker_keeps_the_join_error_as_its_source`, `case_12_apply_refused_writes_the_message_of_the_refusal`, `case_13_apply_refused_for_a_report_without_findings`, `case_14_apply_leftover_keeps_the_error_of_the_removal_as_its_source`, `case_15_apply_damaged_record_names_the_way_out_before_the_path`, `case_16_apply_store_conflict_is_a_conflict`, `case_17_apply_store_version_overflow_is_internal`, `case_18_apply_store_audit_full_is_internal`, `case_19_apply_store_storage_has_the_text_and_the_source_of_its_inner_error`, `case_20_delete_not_admitted_and_other_space`, `case_21_delete_folder_managed`, `case_22_delete_not_found`, `case_23_delete_damaged_says_that_the_workflow_was_removed`, `case_24_delete_leftover_says_that_the_workflow_was_removed`, `case_25_delete_store_is_internal_for_every_inner_error`, `case_26_every_text_starts_in_lower_case_and_has_no_full_stop_at_its_end`, `case_27_a_cut_message_loses_the_end_of_the_path_and_keeps_what_the_caller_must_know`, `case_28_both_error_types_are_smaller_than_128_bytes`.
- `accepted`: `case_29_a_first_apply_creates_the_version_1`, `case_30_after_an_apply_the_store_holds_the_record_and_the_text`, `case_31_the_accepted_text_from_the_same_root_changes_nothing`, `case_32_the_accepted_text_from_another_root_changes_the_root_alone`, `case_33_the_accepted_text_without_a_root_takes_the_root_away`, `case_34_another_text_with_the_right_base_version_replaces_the_version`, `case_35_another_text_without_a_base_version_replaces_the_version`, `case_36_a_text_that_was_accepted_before_gets_a_new_version`, `case_37_the_workflow_of_an_apply_is_the_name_of_the_file`, `case_38_a_record_that_the_reload_wrote_is_a_record_like_every_other`, `case_39_the_text_is_stored_byte_for_byte`, `case_40_a_text_of_the_greatest_size_is_accepted_and_two_more_bytes_are_refused`, `case_41_the_definition_is_the_workflow_that_the_check_gives_for_the_text`, `case_42_the_source_root_is_recorded_as_written_and_used_by_the_check`.
- `check`: `case_43_the_check_runs_on_the_blocking_pool_and_nothing_is_done_before_it_returns`, `case_44_the_time_of_an_acceptance_is_read_when_the_check_has_returned`, `case_45_a_call_that_is_dropped_while_it_waits_has_changed_nothing`, `case_46_a_text_that_is_no_yaml_is_refused_before_the_store_and_the_clock`, `case_47_a_file_with_a_fault_is_invalid_whatever_the_base_version_is`, `case_48_the_names_of_the_secrets_are_read_once_and_go_into_the_check`, `case_49_the_check_uses_every_value_of_the_space_it_is_given`, `case_50_an_empty_text_and_a_text_with_a_nul_character_are_refused_without_a_panic`.
- `front`: `case_53_a_folder_managed_space_is_answered_before_anything_is_looked_at`, `case_54_a_caller_without_the_level_of_the_command_in_the_space_is_not_admitted`, `case_55_the_values_of_another_space_are_refused`, `case_56_a_source_root_that_is_no_absolute_path_is_a_bad_request`, `case_57_the_checks_in_front_are_made_in_their_order`, `case_58_of_the_caller_only_the_actor_is_used`, `case_59_the_clock_is_read_once_in_a_call_that_reaches_its_store_calls`.
- `store_calls`: `case_60_the_store_calls_of_an_apply_are_those_of_st3_and_no_others`, `case_61_a_base_version_that_is_not_the_accepted_one_is_a_conflict`, `case_62_every_base_version_conflicts_for_a_workflow_that_does_not_exist`, `case_63_the_accepted_text_with_the_accepted_version_as_its_base_is_unchanged`, `case_64_of_two_applies_with_the_same_base_version_exactly_one_is_accepted`, `case_65_a_the_store_calls_of_a_create_fall_into_one_poll_after_the_check`, `case_65_b_the_store_calls_of_every_kind_of_apply_fall_into_one_poll`, `case_66_an_error_of_the_accept_is_returned_as_it_is_after_the_leftovers_are_gone`, `case_67_an_error_of_the_look_at_the_record_only_keeps_the_leftovers`.
- `leftovers`: `case_69_an_apply_that_creates_a_workflow_forgets_the_leftovers_of_its_name`, `case_70_a_name_that_was_deleted_starts_afresh`, `case_71_an_apply_for_a_workflow_that_exists_keeps_its_pause_and_its_last_interval`, `case_72_an_apply_that_conflicts_or_is_refused_keeps_the_leftovers`, `case_73_a_paused_state_that_cannot_be_removed_stops_the_apply`, `case_74_a_last_interval_that_cannot_be_removed_stops_the_apply`.
- `damaged`: `case_75_an_apply_without_a_base_version_replaces_a_damaged_record`, `case_76_an_apply_with_a_base_version_is_refused_over_a_damaged_record`, `case_77_an_apply_gets_past_a_damaged_tombstone_and_forgets_the_leftovers`, `case_78_a_record_of_a_newer_format_is_neither_accepted_over_nor_removed`, `case_79_a_version_without_a_next_one_is_internal`, `case_80_the_error_that_follows_a_removal_of_leftovers_is_internal`, `case_81_an_audit_trail_without_a_next_number_is_internal`, `case_82_an_apply_of_the_accepted_text_writes_a_cut_or_missing_copy_anew`, `case_110_a_tombstone_of_a_newer_format_under_a_name_without_a_workflow`.
- `delete`: `case_83_a_delete_removes_the_workflow_and_forgets_its_pause_and_its_last_interval`, `case_84_a_delete_touches_the_files_of_its_workflow_and_nothing_else`, `case_85_a_delete_of_a_workflow_that_does_not_exist_is_not_found`, `case_86_a_delete_that_is_not_found_keeps_the_leftovers_of_the_name`, `case_87_a_second_delete_is_not_found_and_the_next_apply_counts_on`, `case_88_a_delete_makes_both_removals_also_when_there_is_nothing_to_forget`, `case_89_a_delete_is_complete_at_its_first_poll`, `case_90_of_two_deletes_at_once_one_removes_and_the_other_finds_nothing`, `case_91_a_delete_in_a_folder_managed_space_is_a_conflict`, `case_92_a_delete_outside_the_admission_or_with_the_values_of_another_space`, `case_93_the_checks_in_front_of_a_delete_are_made_in_their_order`, `case_94_a_delete_removes_a_workflow_whose_record_is_damaged_and_says_so`, `case_95_a_paused_state_that_cannot_be_removed_does_not_stop_the_second_removal`, `case_96_the_first_removal_that_failed_is_the_one_that_is_reported`, `case_97_a_leftover_is_reported_before_a_damaged_record`, `case_98_an_error_of_the_removal_leaves_the_workflow_and_its_leftovers`.
- `log_records`: `case_99_no_everyday_call_writes_a_log_record`.

### How the tests keep the rules

- Everything runs in process. No test starts `pero` or any other process, sleeps, reads the system time, reads the environment of the machine, uses the network or is marked `#[ignore]`. Time comes from `pero_contracts::ManualClock`, also below `COUNT`, whose two sleeps panic. Every folder is below a `tempfile::tempdir()` of the test.
- No case has a condition under which it does not run, so none writes `did not run`: the removals that fail (cases 73, 74, 95 to 97) and the reads that fail are made by `REC`, never by the file system, and the two programs that case 49 names are never started.
- The cases 65 and 89 compare what the document compares: the store calls of one apply have one poll number, in 65 (a) a number greater than the 50 polls that the case made itself, and a delete that the case polls once by hand is complete, with its calls at the poll number 1 (the case made that one poll). No test holds a number that a run showed.
- The async cases are `#[tokio::test(flavor = "local")]`. The cases 43 to 45 and 65 (a) build a `LocalRuntime` of their own with one blocking thread and hold that thread through a channel of the case; the runtime is left with `shutdown_background`.

### Readings

Places where the test had to choose how to write what the document says. None changes an expected result.

- `NAMES` notes the space of every call of `names`, and the cases that count its calls compare the list of spaces, so a call for another space than `request.space` fails them (CK1).
- Case 5 compares the `secrets` of the environment built from an `Err` by the address of the error, since `SecretsError` has no `PartialEq`; TS2 says that the reference is passed on.
- Case 11: the `JoinError` is that of a local task that waits for ever and is aborted by the case.
- The `api` of a `Refused` is taken by building the variant again from its two fields, because `ApiError::from` takes the error by value and `ApplyError` is not `Clone`.
- Case 84 names the member of the space `team` `tom`; the document gives the caller no name.
- Case 65 as two tests, as said above.

### The state of the build

The target cannot compile until the developer has written the interface of section 5.2: `pero_preflight` has no `TargetSpace`, `Applied`, `ApplyError`, `DeleteError`, `apply_workflow` or `delete_workflow` yet. The specification names no way to keep the target out of the build, so the committed tree is red in one place, as it was after step 2a of 220 and of 230:

```
$ cargo clippy --workspace --all-targets --locked --offline --keep-going -- -D warnings
error[E0432]: unresolved imports `pero_preflight::Applied`, `pero_preflight::ApplyError`, `pero_preflight::DeleteError`, `pero_preflight::TargetSpace`, `pero_preflight::apply_workflow`, `pero_preflight::delete_workflow`
…
error[E0425]: cannot find type `Applied` in crate `pero_preflight`
error: could not compile `pero-acceptance` (test "apply_versions") due to 11 previous errors
```

Twelve lines start with `error`: ten `E0432` for the imports of the new names in the modules, one `E0425`, and the line that names the unit. No line starts with `warning`. With `--keep-going` every other unit of the workspace compiles without a warning. `scripts/check.sh` passes the dashboard steps and `cargo fmt --all -- --check`, and stops at “rust: linter” with the same twelve lines and the exit code 101. `Cargo.lock` is unchanged.

### What was run

The tests were run against a stand-in for the two functions, written from the specification alone: a workspace of its own in `target/acc-221/model/`, outside the workspace members. Its crate `pero-preflight` (version 0.0.221) passes on the public items of the real crate, which is the code of 220, and adds the items of section 5.2. Its package `pero-acceptance` has the committed `main.rs` as its test target and the committed `tests/acceptance/src/state.rs` as its `tree`, so what was built and run is the committed files. One sentence of the module comment of `main.rs` was written after the repeated runs and the Linux runs; the committed files were built and run once more on macOS after it, 98 of 98. No committed file names the model.

- **The linter.** In the model workspace, with the `clippy.toml` and the lint table of the real workspace: `cargo clippy -p pero-acceptance@0.0.221 --tests -- -D warnings` is clean. In the real workspace `cargo fmt --all -- --check` is clean.
- **macOS**, 12 processors, an ordinary user, a debug build, the program under an alarm of 300 seconds, `TMPDIR` set to `target/acc-221/tmp`: 98 of 98 pass. Repeated: 200 runs one after the other, 4 programs at once for 60 runs each, and 150 runs beside 16 busy loops; every run passes. `target/acc-221/tmp` is empty after every run.
- **Linux**, `ubuntu:26.04` in Docker (`docker run --rm`, the worktree mounted read-only, the build in `/tgt/acc` of the volume `pero-linux-target-221`), Rust 1.101.0, the user `pero`, `TMPDIR` on a `tmpfs`: 98 of 98 pass; 200 runs on 12 processors all pass; on 2 processors (`--cpuset-cpus 0-1`) 100 runs pass, and 100 more beside 8 busy loops. `/t` is empty afterwards.
- **Seeded faults.** The model has switches, one fault each, that a variable of the environment turns on (the model reads it; the tests read nothing). 93 faults were seeded one at a time on macOS, and 91 make at least one test fail. They cover: the checks in front and their order, for both functions; the request check; the check in place of the blocking pool; the time read before the check; the names of the secrets read twice, not at all, for the wrong space, or their error swallowed; each of the eight members of `TargetSpace` and of the environment left out; every field of the new version; the look at the record with and without a base version; the clear in every wrong condition and order; a `yield_now` at every place between two store calls of an apply and of a delete, and before the first call of a delete; the two removals of a delete left out, swapped, or stopped at the first failure; which error is reported; the code and the text of every variant; `removed()`; the log record missing, written at another level, or joined by a second record. The faults that touch the polls (the check in place, and the yields) were seeded again on Linux, on 12 processors and on 2 with busy loops: the same cases fail there.

  The two faults that no test sees:

  1. A `yield_now` after `accept_workflow` has answered and before the function returns. This is finding 1 of design review 2: ST4 speaks of the store calls, and nothing is called after the last one. Reading case 68 holds it.
  2. A log record at the level `warn` from a delete that removed a workflow with a damaged record. Case 99 holds “no record” for the everyday calls only; LG2 for a delete that answers `Damaged` or `Leftover`, and for an apply that answers `Leftover`, is held by reading case 100 alone.

### For the designer

Open points that change no expected result; no case was found that cannot be typed, cannot fail or contradicts the specification.

- P3. LG2 has no case of kind A for the calls that fail after they changed something: a delete that answers `Damaged` or `Leftover`, an apply that answers `Leftover` (the second fault above). One line in the cases 73, 94 and 95, “no log record”, would hold it; today it is reading case 100.
- P3. The same point as finding 1 of design review 2, seen from the tests: an await after the last store call of an apply is invisible to case 65 (the first fault above).

### For the developer

- The tests use the interface exactly as 5.2 writes it, derives included: `TargetSpace` and `Applied` are cloned, compared and printed (`Debug`, `Clone`, `PartialEq`, `Eq`); both error types are printed and read through `std::error::Error` (`source()`), and nothing clones or compares them; `ApiError: From<ApplyError>` and `From<DeleteError>` take the error by value. `apply_workflow` is called with a `FileStore`, an `Rc<FileStore>` inside `spawn_local`, and with a store type of the tests, so nothing but `WorkflowStore` and `SecretProvider` may be asked of the two type parameters, and the futures need not be `Send`.
- Await nothing after `accept_workflow` has answered (finding 1 of design review 2); no test sees it.
- The provider of the tests panics in `fetch`, and the clock of the cases that count panics in both sleeps.
- The listener of the target expects exactly one record for an apply over a damaged file, at the level `Warn`, with the text of LG1 (cases 75 and 77), and none for the calls of the cases 50, 76, 78 and 99.
- Unit cases that the tests leave to the crate, as `test-cases.md` says: `code()` of `Store(Misplaced)` and `Store(Encode)` (105), an `Acceptance` with `previous` and `damaged` both set (107), `Removal::Absent` from a double (108), ST6 (109), with 104 and 106; and by reading, the worker that fails (52), the awaits of an apply (68) and LG2 (100).

### Leftovers

Nothing in the source tree; no process is left; every container ran with `docker run --rm`.

- `target/acc-221/` in the task worktree, which git ignores, about 715 MiB: `build/` (about 710 MiB, the build output of the model workspace on macOS), `model/` and `model-linux/` (the stand-in, with the paths of macOS and of the container), `out/` (the logs of the builds and runs, 1.5 MiB), `linux-out/` (the two container scripts and their logs) and the empty folder `tmp/`. `cargo clean` was not run, as the main session asked; `cargo clean` in the worktree removes all of it with the rest of `target/`, and nothing needs `rm`.
- Docker: the folder `/tgt/acc` in the volume `pero-linux-target-221`, the build output of the model workspace on Linux.
- `scripts/check.sh` wrote its usual ignored folders: `crates/pero-dashboard/ui/node_modules` and the dashboard build in `crates/pero-dashboard/pages/dist`.

## Development 1

Development, iteration 1, from `spec.md` of design iteration 2 and the frozen tests at 5b2d116.

### What was built

| File | Lines | Holds |
| --- | --- | --- |
| `crates/pero-preflight/src/apply.rs` | 548, new | `TargetSpace` with `of` and `environment`, `Applied`, `ApplyError` and `DeleteError` with `code()`, `DeleteError::removed()`, the two conversions to `ApiError`, `apply_workflow`, `delete_workflow`, and two private helpers (`refusal_text`, `admits`) |
| `crates/pero-preflight/src/apply/tests.rs` | 767, new | The unit cases 104 to 109 and one test of LG2 (below): 8 tests |
| `crates/pero-preflight/src/lib.rs` | 185 (was 170) | The module, the re-export of the six names, and one paragraph of module documentation on the two commands |
| `crates/pero-preflight/Cargo.toml` | 25 (was 18) | `log`, `pero-access`, `pero-state`, `thiserror`, `tokio` with `rt`; for tests `tokio` with `macros` and `rt`. All with `workspace = true` |
| `Cargo.lock` | | Five new edges of `pero-preflight` (`log`, `pero-access`, `pero-state`, `thiserror`, `tokio`); no new package |

Nothing else changed: no file under `tests/acceptance/`, no other crate, no contract, no document but this section. The crate keeps no public module, no function has a lint attribute, and the code has no `std::fs`, no `static` outside the tests, and one call of a `log` macro.

### How the functions end (finding 1 of design review 2, case 68)

- `apply_workflow`: the awaits are, in order, `secrets.names`, the `JoinHandle` of the `spawn_blocking` closure, and then only store calls: `accepted_record`, `remove_paused_state`, `remove_last_interval` (the three only as ST3 says) and `accept_workflow`. The answer of `accept_workflow` is bound to a variable, and a comment in capitals marks that await as the last of the function. Everything after it is plain code up to the return: the `match` that maps the answer (ST6), `WorkflowApplyResponse::new`, the one `log::warn!` of LG1, which does not wait, and `Ok(Applied { .. })`. There is no second store call, no yield and no other `.await` below that line. `clock.now()` is read once, after the check has returned and directly before the first store call.
- `delete_workflow`: the only awaits are the three store calls. The checks in front are comparisons of values; after `remove_last_interval` the function only builds its answer.

### Departures from the specification

None in behaviour or in the interface. Three choices that the specification leaves open:

- The doc comments of the members of the error variants, which 5.2 leaves out, were written. The doc comment of `FolderManaged` says what it means in words where 5.2 writes “016 B24”.
- CK5/CK6: `check_file` gives the workflow exactly when layer 1 found nothing. The code refuses when the report has a finding, and then takes the workflow with `let Some(..) else`; the `else` branch, which cannot be reached with `check_file` of 220, returns `Refused` with the report as it is and no panic. It is the one place where a report without findings could reach `Refused`, and 5.2 gives that value its text.
- The summary of the main session and the specification do not differ anywhere that I found.

### Section 12 and `..` in a source root

Read as written, with D22: `apply_workflow` adds no rule of its own to `request.validate()` (FR3). A source root is checked by the contract alone (it starts with `/`) and is recorded as it is written, `..`, control characters and a trailing `/` included; the function never logs it and puts it into no message. The frozen case 42 (d) holds `/a/../b/` as accepted and recorded. The sentence of section 12, “if the contract gets the rule, `apply_workflow` follows it without a change”, is true of the code: the function calls `validate()` and returns its error. As note 2 of design review 2 says, it is not true of the frozen tests for the `..` half: a contract that refuses `..` would change case 42 (d). Nothing was built for that; it is a note for whoever takes the question of 016 Q13.

### Unit tests

- 104 (two tests, one per command), 105, 106, 107, 108, 109, as `test-cases.md` writes them. 107 also compares the `NewVersion` that the store was given (ST2).
- One more, for the gap that the acceptance author named: `a_call_that_fails_after_it_changed_something_writes_no_log_record` holds LG2 for a delete that answers `Damaged`, a delete that answers `Leftover` and an apply that answers `Leftover`. No behaviour was changed for it. The unit tests install one listener of the `log` facade and read the records of their own thread.

### What was run

macOS, 12 processors, an ordinary user, debug builds. Logs in `target/dev1-221/logs/`.

- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first: 1 passed.
- `cargo test -p pero-preflight`: 29 passed (21 of 220, 8 new).
- The target `apply_versions`: 98 of 98. On the final source: five runs in a row and four copies of the test program at once, each 98 of 98. Before the last edit, which changed no behaviour (a dead `match` arm of the delete removed, the time read bound to a name): five runs of `cargo test` in a row and four copies at once, each 98 of 98. No run failed at any point; the cases 65 and 89 never named a count.
- `scripts/check.sh` on the final source: `==> all checks passed`, exit 0; 74 test programs, 3,683 tests passed, 0 failed, 0 ignored. It includes `apply_versions` (98), `preflight_layers`, the other frozen targets and `skeleton`.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` on the final source: clean, exit 0.

### What did not run

- No test on Linux: the task brief asks for the lint only, and the acceptance author ran the same tests on Linux against a model. No Docker container was started.
- Nothing as the user id 0; no release build; no `pero` binary was started by hand.
- A first run of `scripts/check.sh` (also green) overlapped the last edit and is not counted; the run reported above started after it.

### Leftovers

- `target/dev1-221/logs/` in the task worktree, ignored by git: the logs of the runs above, a few hundred KiB. It goes with `cargo clean` or with the worktree. Nothing was removed with `rm`, and nothing is in the source tree.
- The build output of the worktree under `target/` grew by the debug and the `x86_64-unknown-linux-gnu` lint builds.
- `scripts/check.sh` wrote its usual ignored folders: `crates/pero-dashboard/ui/node_modules` and `crates/pero-dashboard/pages/dist`.
- No process, no container and no Docker volume content of this session.

## Code review 1

The review is `code-review-1.md`. This section only records what the review left behind and could not remove with the commands of “Cleanup”.

### Leftovers

- `target/cr1-221/` in the task worktree, which git ignores, 3.1 MiB: the scratch workspace of the seeded faults (`ws/`: its manifests, a copy of `crates/pero-preflight` and of `crates/pero-state` with the committed text, a stand-in package for the test target `apply_versions`, and the probe test `ws/acc/tests/probe.rs`), `faults/run_faults.py`, `rep.sh`, `linux/run.sh`, and the logs in `logs/` and `linux-out/`. The build output of the scratch workspace was cleared with `cargo clean` run inside it. The rest goes with `cargo clean` in the worktree or with the worktree; nothing needs `rm`.
- Docker, from the two Linux runs of the review: the folder `/tgt/cr1` in the volume `pero-linux-target-221`, the build output of the two test commands. No container is left: both runs were `docker run --rm`.
- The build output of the worktree under `target/` grew by the debug build, the lint build for Linux and `target/doc`; `scripts/check.sh` wrote its usual ignored folders.

## Publish

Attempt 1, on the head 34a6dc3, before the one push of the task. No code and no test was changed.

- `git status --porcelain` was empty. `git fetch origin`, then `git merge origin/main --no-edit`: “Already up to date” (main is 040a26c and is already in the branch).
- `cargo test -p pero-acceptance --test ops_wire_prune case_67` alone, before every other test command: 1 passed.
- `scripts/check.sh`: “all checks passed”. Its log has 74 `test result: ok.` lines with 3683 tests passed, 0 failed and 0 ignored. The target `apply_versions`: 98 passed, 0 failed.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: clean.
- `cargo build --workspace --locked`: finished.
- The freeze: `git diff --exit-code 5b2d116 HEAD -- tests/acceptance/` exits 0, and `git diff --name-status origin/main...HEAD -- tests/acceptance/` lists exactly the twelve files of `tests/acceptance/tests/apply_versions/`, all added.
- In the section “Acceptance tests” the word “eleven” was corrected to “twelve”, as its own table lists twelve files.
- `ls -d ~/.pero` at the start: no such folder.

### Leftovers

- `target/publish-221/` in the task worktree, which git ignores: the logs of this step and the text of the pull request. It goes with `cargo clean` in the worktree or with the worktree; nothing needs `rm`.
