# 111-state-workflows: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, and the section `## 111-state-workflows` of `docs/open-questions.md`.

What was checked, and what was not:

- Nothing was built and no check was run for this design: no prototype, no `cargo` command, no `scripts/check.sh`. The design changes no code.
- The only command besides reading was `shasum -a 256` over the two example texts `Y1` and `Y2` of the specification (section 8), for the two hashes that the examples and the test cases quote.
- The storage facts that the statements rely on were not probed again. They are the ones that the frozen acceptance tests of 110 already fix on both systems: a read below a plain file and a read of a folder are a `StorageError::Read`, a listing of a plain file is a `ListFolder`, a look below a plain file is an `Inspect`, and a write onto a folder is a `Write`.
- The JSON texts of the examples E1, E3 and E4 were written by hand from the form that `StateFile::to_json` gives (pretty JSON with two spaces and one line feed at the end, the members in the order of the type). The cases 9 and 46 compare them with what the store writes, so a slip in an example shows there and is a finding against the specification, not against the code.
- The sizes of the three new error enums were counted from the fields, not measured (decision D21): about 104 bytes at most, the size of `WriteStateError`, below the 128 bytes at which the linter refuses an error of a plain function. If the linter reports one of them all the same, that is a finding for the design, because boxing a field changes what the frozen tests compile against. It is not answered with a lint attribute (CT4).

The split: the listing of the run history is not designed here. Section 12 of the specification suggests `114-state-history` and records, as advice, what this design would have decided for it.

## Design, iteration 2

Started from `design-review-1.md` (changes requested: two P2, eight P3). Changed: `spec.md`, `test-cases.md`, this file, and the section `## 111-state-workflows` of `docs/open-questions.md`. No code, no test and no contract was changed.

### How each finding was resolved

1. **P2, a record or a tombstone that is not a document is a dead end. Closed.** New decision D23, new statement group DM1 to DM7, assumption A13.
   - *Damaged* is defined narrowly: the file is there and reading it gives `ReadError::Invalid` (empty, cut short, not JSON, of another kind). A newer format, a whole record of another place and a refused read are not damaged and stay refused (DM1, DM6).
   - `accept_workflow` without a base version succeeds over a damaged record and beside a damaged tombstone. The number is taken from what survives, as the review asked: the greatest version among the readable tombstone, the copy names in the folder and the readable audit records (the *surviving count*, DM2 to DM4). With a base version the call is refused with `Document`, because the base cannot be compared (AC2).
   - `remove_workflow` removes a damaged record too. The tombstone is now always the bytes that were read from `accepted.json`, so a damaged record leaves a damaged tombstone, and the audit record of the removal carries the count for the accept that follows (RM2, DM5).
   - Both answers say that it happened, for the log of the daemon: `Acceptance` has the new member `damaged: Option<String>`, and `remove_workflow` returns the new enum `Removal` with `Absent`, `Removed(record)` and `RemovedDamaged { path, version }`.
   - The version count does not fall back as long as a copy name, a readable audit record or a readable tombstone names the last version (DM7, case 70, which repeats the reviewer’s probe: the versions are now 1, 2, 3). It can leave a number out.
   - No fall back to an earlier copy, as the review said. Not changed: a tombstone that is *missing* still lets the count start at 1. The count is looked for elsewhere only when a file says that there was one, which keeps CR1, CR2 and CR5, and with them the cases 29 and 57 for a first accept that was interrupted, as the review confirmed them. CR8 says what is still not given back.
   - Also changed for it: D11, A6, AC1, AC2, AC3, AC6, AC9, RM1, RM4, AU5, CR8, the new CR9, E7, the notes for 221, 222 and 300, and the cases 22 and 23.
2. **P2, the one rule of D9 keeps a stored resume over an explicit delete. Closed, with a question for the person.** New decision D24, new statements SD6 and SD7, assumption A14, A5 revised.
   - Two new operations, `remove_paused_state` and `remove_last_interval`. Each removes one document, whether or not the workflow exists, answers `Ok(())` when there is none, and writes no audit record. `remove_workflow` itself still keeps both documents.
   - So the store makes both answers possible. Whether `pero delete` forgets a pause, a resume and the last interval is not decided silently: it is a question for the person in `docs/open-questions.md`, with the assumption that the delete command forgets both and the reload keeps both (A5). The note for 221 says how: the two removals after `remove_workflow` has answered, never before it, and also when the answer is `Removal::Absent`.
   - Two operations and not an argument of the removal, because each is one file operation with one outcome, so no call both removes the workflow and fails; and 210 can use the second one alone.
   - Also changed for it: D9, D17, GN10, GN12, RM5, SD5, AU4, E6, the notes for 150, 210 and 221, the layout table, and the cases 4 and 36 to 38. New cases 72 to 74.
3. **P3, a file that returns gets a new number for the same bytes. Closed.** D8 says so and why it is the harmless direction. Section 12, “Contracts”, has a remark for the contracts owner on the doc comments of `AcceptedWorkflow::version` and `ApplyOutcome::Created`. No contract is changed here.
4. **P3, the trail cannot tell three things apart. Closed as a statement, left as a fact.** CR6 names the three kinds of record and says that the event has no member for the source root. Section 12 has a remark for the contracts owner, and the note for the person on the audit trail says it too. The store cannot change it: the event type is a contract.
5. **P3, the failure of the write of `accepted.json` can be provoked from outside. Closed.** Section 9 is corrected, and the new acceptance cases 75 and 76 cover AC8, AU6 and RM3 with a folder at the temporary name of the write. The unit cases 31 and 34 stay for what cannot be provoked from outside.
6. **P3, one look that fails takes the names of the whole space. Closed.** `workflow_names` now lists the name when the look at its `accepted.json` fails, so `ListFolder` is its only error (RD3, RD4). New unit case 78, which reaches the failed look with the switch of L4.
7. **P3, “exists” has two meanings at the edges. Closed.** GN5 states the rule for a link that leads nowhere at `accepted.json`, method by method, and the new case 77 checks it. The note for 150 has the second half: pause and resume read `accepted_workflow` first and write nothing for a workflow whose record cannot be read.
8. **P3, the note for 222 says two things. Closed.** The note now says one: the healing call is made by the reload command, for every workflow file of the space, and not by the periodic check, which stays at one read per file. Whether the check also heals a workflow that a read has reported is 222’s decision.
9. **P3, the note for 210 leaves out how the scheduler learns of a return. Closed.** The note says it: an accept with no `previous` for a name that has a last interval, handed on by 221 and 222; the time between the accept and the new last interval is 210’s to cover; and `remove_last_interval` is there to start afresh.
10. **P3, what a name that never returns leaves. Closed.** CR4 no longer names a cleanup by a removal, which cannot happen (RM1). The note for 113 lists the copy that no record names and the temporary files.

### What changed in the two files

- Decisions: D8, D9, D11 and D17 revised; D23 and D24 new. Assumptions: A5 and A6 revised; A13 and A14 new.
- Interface: `Acceptance` has one more member, `remove_workflow` returns `Removal`, and the trait has twelve methods, two of them new. No variant, no field and no message of the three error enums changed; only the doc comment of `ChangeWorkflowError::Document` is narrower.
- Statements, new: DM1 to DM7, SD6, SD7, CR9. Changed: GN5, GN10, GN12, AC1, AC2, AC3, AC6, AC9, RM1 to RM5, RD3, RD4, SD5, AU4, AU5, CR4, CR6, CR8, LY4, and the rows of the layout table for `removed.json`, `paused.json` and `last-interval.json`.
- Examples: E5 and E6 name the new answers, and E7 is rewritten for the damaged record. E1 to E4 and their JSON texts are untouched.
- Section 12: the notes for 113, 150, 210, 221, 222 and 300 and the note “221 and 222” are rewritten; “Contracts” has five remarks and still asks for no contracts task.
- Test cases: 79, of which 61 are acceptance cases (A), 10 unit cases (U), 4 commands for the integration tester (C) and 4 points for the code reviewer (R). The numbers 1 to 67 are kept.
  - Changed: 1 and 2 (twelve methods, `Removal`); 4 (the two removals create nothing); 22 (the seven contents with a base version, and the three that are not damaged without one and through the removal); 23 (a damaged tombstone is counted past, one of a newer format or of another place is refused); 36, 37, 38 and 40 (the answers are `Removal` values); 64, 65 and 66 (what the code reviewer reads).
  - New: 68 to 71 (A) and 79 (U) for a damaged record or tombstone; 72 to 74 (A) for the removal of the two small documents; 75 and 76 (A) for a write that fails alone; 77 (A) for the link; 78 (U) for a look that fails.
  - Every statement has a case and every case names a statement; a script over the two files confirmed it.

### What was built and run, and what was not

Built, as scratch code outside the source tree and never committed:

- `target/design-111-2/proto/`, a copy of the reviewer’s prototype `target/review-111/proto/` (the package name is still `review-111-proto`). It depends on the real `pero-contracts`, `pero-platform` and `pero-state` of this worktree by path. `src/lib.rs` was changed to the interface and the behaviour of this iteration: `Acceptance::damaged`, `Removal`, the surviving count, the removal that writes the bytes it read, `remove_paused_state`, `remove_last_interval`, and `workflow_names` that lists a name when the look fails. `tests/probe.rs` holds the reviewer’s probes, adapted to the new answers, and new ones. The reviewer’s own folder `target/review-111/` was not changed.

Run, on macOS, offline, in that prototype only:

- `cargo check --offline --manifest-path target/design-111-2/proto/Cargo.toml`: it compiles. The only warnings are those of `async_fn_in_trait`, which the workspace allows.
- `cargo test --offline --manifest-path target/design-111-2/proto/Cargo.toml`, last run after the last change of the probes: 31 passed, 0 failed, 1 ignored (the timing probe of the review, not run again).
  - The reviewer’s probes still pass with the new answer types: the JSON texts of E1, E3 and E4 byte for byte against the real contract types, the messages of section 5.3, and the expected values of the cases they covered in review 1.
  - The probes of the cases 22 and 23 were rewritten for the new behaviour, and probes were added for the new acceptance cases. Together they assert the expected values of these cases: an accept over each of the four damaged contents, with the bytes of every file and the reads after it (case 68); the surviving count source by source, with what gives no number, the overflow and the failed listing (case 69); no fall back, in the three starts of case 70; a removal over a damaged record and the return after it (case 71); the two removals, the scenario of finding 2 with `ScheduleStatus::new` of the real contracts, and their three failures (cases 72 to 74); a folder at the temporary name of the record and of the audit record, for an accept and for a removal (cases 75 and 76); the link (case 77); the seven contents of case 22, with a base version and without one, and the tombstones of case 23; E7 on the tree of E2, with the two messages of the refused call.
  - Two details differ between a probe and its case and change no expected value: the third start of case 70 is probed with the accept at `T(3)` where the case says `T(4)`, and the second removal of case 71 with `T(4)` where the case repeats `T(3)`.
- `cargo clippy --offline --manifest-path target/design-111-2/proto/Cargo.toml`, for the host and once more with `--target x86_64-unknown-linux-gnu`: `result_large_err` is reported for one function only, the control function of the review that returns `CreateRunError` (136 bytes), and for no function that returns one of the three enums of this task. The size probe prints 88 bytes for each of the three, 80 for `StorageError` and 120 for `WriteStateError`, on macOS on ARM. Both runs were repeated on the final state of the prototype.
- Afterwards `cargo clean --offline --manifest-path target/design-111-2/proto/Cargo.toml`, which removed the build output of the prototype.

Not run:

- `scripts/check.sh` and every `cargo` command of the workspace itself. The design changes no code of the workspace.
- Anything on Linux. The run of clippy for the Linux target only checks the code for that target; no test ran there. For case 74 this means: that the removal of a folder fails is fixed on both systems by case 40 of 110, which uses the same helper; that a removal below a plain file fails, and does not read as “nothing there”, was probed on macOS only. On Linux it rests on the same system error, “not a directory”, that the frozen tests of 110 fix for a read and for a look below a plain file.

Worked out by hand only:

- The unit cases 78 and 79, and the other U cases as before: the prototype has no failure switch. Case 79 was walked step by step against DM3, DM5, AC7, AC8, RM2 and RM3. Three of the states that it passes through were built by hand in the probes and behave as the case says: a copy `v3.yaml` left beside the damaged record (the next accept takes the version 4), an empty tombstone beside the damaged record, and that with the audit record of a removal that did not happen.
- The file operations of the row of the cost table for the damaged path (2 listings, 1 read of the tombstone, 1 read per audit record): counted from DM2, not measured.
- The reviewer cases 64 to 67: they are read in the code that does not exist yet.

### For the person and for the board

- For the person, in `docs/open-questions.md`: the new question whether `pero delete` forgets the pause, the resume and the last interval (assumption: it does, and the reload does not); the note on the flush, rewritten, with the reviewer’s point that the earlier copy is removed in the same call; the note on the audit trail, with the three kinds of record that read alike.
- For the board: nothing new. The lines of design review 1, section 5, hold, and the specification says so above its own table. The task is still one pull request.
- For the contracts owner: the five remarks of section 12, “Contracts”. None is needed for this task.

## Leftovers

Three scratch files of iteration 1 in the system temporary directory, which only `rm` could remove; they hold the example texts and nothing else:

- `/private/tmp/claude-502/s/192299795534/scratchpad/p111/y1.yaml`
- `/private/tmp/claude-502/s/192299795534/scratchpad/p111/y2.yaml`
- `/private/tmp/claude-502/s/192299795534/scratchpad/p111/empty.yaml`

Four scratch files of iteration 2 under the ignored `target/` of the worktree, which only `rm`, or a `cargo clean` of the whole worktree, could remove. They may serve design review 2, like the reviewer’s own in `target/review-111/`:

- `target/design-111-2/proto/Cargo.toml`
- `target/design-111-2/proto/Cargo.lock`
- `target/design-111-2/proto/src/lib.rs`
- `target/design-111-2/proto/tests/probe.rs`

Nothing is running. Nothing in the worktree was written outside `tasks/111-state-workflows/`, the section of `docs/open-questions.md` and these scratch files.

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` at commit b4b8120 (design review 2, approved), after `origin/main` (657cad7) was merged into the task branch as a commit of its own, 177cf48. `crates/pero-state/src` was not read as a guide to behaviour. Nothing in the specification was missing for a test, and no two statements disagreed: there is no open question, and `docs/open-questions.md` is unchanged.

### Files to freeze

Added under `tests/acceptance/`, all in the one new test target `state_workflows`:

- `tests/acceptance/tests/state_workflows/main.rs`: the module list and the rules of the tests.
- `tests/acceptance/tests/state_workflows/support.rs`: the conventions of `test-cases.md` as helpers (`Tmp` with `TMP`, `ROOT`, `store()`, `tree()`, `DIR`, `ACCEPTED`, `COPY(n)`, `REMOVED`, `PAUSED`, `LAST` and `AUDIT(n)`; `ready`; `Y1` to `Y3`, `t`, `alice`, `bob`, `apply`, `reload`, `rec`, `acc`, `del`, `paused`, `last`, `json`; the states `V1`, `V2` and `EMPTY`), an `Expected` tree, and `Said`, which names an error by its variant, its path and the kind of its cause. No tests.
- `tests/acceptance/tests/state_workflows/scenes.rs`: the calls that more than one case starts from (cases 8, 10, 36 and 45). No tests.
- `tests/acceptance/tests/state_workflows/interface.rs`: cases 1 to 9.
- `tests/acceptance/tests/state_workflows/accepting.rs`: cases 10 to 28.
- `tests/acceptance/tests/state_workflows/removing.rs`: cases 36 to 39.
- `tests/acceptance/tests/state_workflows/reading.rs`: cases 41 to 44.
- `tests/acceptance/tests/state_workflows/small_documents.rs`: cases 45 to 51 and 72 to 74.
- `tests/acceptance/tests/state_workflows/audit.rs`: cases 52 to 55.
- `tests/acceptance/tests/state_workflows/crash.rs`: cases 56 to 59 and 75 to 77.
- `tests/acceptance/tests/state_workflows/damaged.rs`: cases 68 to 71.

Nothing else under `tests/acceptance/` changed: `tests/acceptance/Cargo.toml` needed no line, as section 10 of the specification says, nothing in `tests/acceptance/src/` changed, and no test file of another task. `Cargo.lock` is unchanged.

Run them with `cargo test -p pero-acceptance --test state_workflows`.

### Until the crate is built

`scripts/check.sh` is red on this branch from this commit until development: the target `state_workflows` does not compile, because `pero_state` does not export the names of section 5 yet. `cargo check --offline -p pero-acceptance --test state_workflows` gives ten errors, all `E0432`, unresolved imports of `WorkflowStore`, `NewVersion`, `Acceptance`, `Removal`, `AcceptedCopy`, `AuditTrail`, `ReadWorkflowError`, `ChangeWorkflowError` and `WriteWorkflowError`, and no other error. The target `state_runs` of 110 still compiles, and `cargo fmt --all --check` is clean.

### The tests

95 tests for the 61 cases of kind A (1 to 28, 36 to 39, 41 to 59, 68 to 77). The number in a test name is the number of its case, and a letter after it is the part of the case. A case with several states that each need a root of their own has one test for each state.

| Case | File | Test |
| --- | --- | --- |
| 1 | `interface.rs` | `case_01_a_shared_store_of_both_interfaces_is_used_through_generics_on_the_local_runtime` |
| 1 | `interface.rs` | `case_01_the_values_have_the_public_members_of_section_5_1` |
| 2 | `interface.rs` | `case_02_every_future_of_the_file_store_is_ready_at_its_first_poll` |
| 3 | `interface.rs` | `case_03_every_error_prints_the_text_of_section_5_3_and_keeps_its_cause` |
| 4 | `interface.rs` | `case_04_nothing_is_read_from_and_nothing_is_created_in_a_data_root_that_does_not_exist` |
| 5 | `interface.rs` | `case_05_the_store_works_the_same_when_runs_and_active_are_plain_files` |
| 6 | `interface.rs` | `case_06_nothing_below_runs_or_active_is_touched_by_an_accept_or_a_removal` |
| 7 | `interface.rs` | `case_07_a_second_store_over_the_same_root_reads_and_continues_what_the_first_wrote` |
| 8 | `interface.rs` | `case_08_the_first_accept_writes_the_copy_the_audit_record_and_the_record` |
| 9 | `interface.rs` | `case_09_the_record_and_the_audit_record_are_the_json_texts_of_example_e1` |
| 10 | `accepting.rs` | `case_10_a_new_version_replaces_the_record_and_removes_the_older_copy` |
| 11 | `accepting.rs` | `case_11_the_same_file_from_the_same_source_writes_nothing` |
| 12 | `accepting.rs` | `case_12_the_same_file_from_another_clone_changes_the_source_root_alone` |
| 13 | `accepting.rs` | `case_13_the_same_file_without_a_source_root_takes_the_root_away` |
| 14 | `accepting.rs` | `case_14_a_record_follows_its_file_and_an_apply_leaves_the_file_of_the_record_alone` |
| 15 | `accepting.rs` | `case_15_only_the_accepted_hash_counts_and_an_earlier_text_is_a_new_version` |
| 16 | `accepting.rs` | `case_16_a_base_version_is_compared_with_the_accepted_version_before_anything_else` |
| 17 | `accepting.rs` | `case_17_every_base_version_conflicts_for_a_workflow_that_does_not_exist` |
| 18 | `accepting.rs` | `case_18_every_workflow_has_its_own_record_copy_and_audit_records` |
| 19 | `accepting.rs` | `case_19_the_text_the_times_and_the_source_are_stored_as_given` |
| 20 | `accepting.rs` | `case_20_the_greatest_version_has_no_next_one_and_still_follows_its_source` |
| 20 | `accepting.rs` | `case_20_a_tombstone_of_the_greatest_version_leaves_no_next_one` |
| 21 | `accepting.rs` | `case_21_a_full_audit_trail_refuses_the_first_accept_before_anything_is_written` |
| 21 | `accepting.rs` | `case_21_a_full_audit_trail_refuses_every_change_that_needs_a_record` |
| 22 | `accepting.rs` | `case_22_a_record_that_cannot_be_used_refuses_a_base_version_and_what_is_not_damaged_refuses_every_change` |
| 23 | `accepting.rs` | `case_23_a_tombstone_of_a_newer_format_or_of_another_place_refuses_the_accept` |
| 23 | `accepting.rs` | `case_23_an_accept_counts_past_a_damaged_tombstone_and_says_so` |
| 23 | `accepting.rs` | `case_23_without_a_tombstone_the_count_starts_again` |
| 23 | `accepting.rs` | `case_23_dm6_a_tombstone_that_the_system_refuses_to_read_refuses_the_accept` |
| 24 | `accepting.rs` | `case_24_a_tombstone_is_not_read_while_the_workflow_exists` |
| 25 | `accepting.rs` | `case_25_accepting_the_same_text_writes_a_missing_or_a_cut_copy_anew` |
| 25 | `accepting.rs` | `case_25_a_folder_in_place_of_the_copy_fails_the_read_and_the_accept` |
| 26 | `accepting.rs` | `case_26_a_plain_file_in_place_of_the_folder_workflows_fails_every_call` |
| 26 | `accepting.rs` | `case_26_a_plain_file_in_place_of_the_folder_of_the_workflow_fails_every_call_for_it` |
| 27a | `accepting.rs` | `case_27a_a_folder_in_place_of_the_new_copy_fails_the_accept_before_its_audit_record` |
| 27b | `accepting.rs` | `case_27b_a_plain_file_in_place_of_the_audit_folder_fails_every_change_before_it_writes` |
| 27c | `accepting.rs` | `case_27c_a_folder_in_place_of_the_tombstone_fails_the_removal` |
| 27d | `accepting.rs` | `case_27d_a_folder_with_the_name_of_an_audit_record_counts_for_the_next_number` |
| 28 | `accepting.rs` | `case_28_a_cleanup_removes_regular_files_with_a_copy_name_and_nothing_else` |
| 36 | `removing.rs` | `case_36_a_removal_keeps_the_record_as_the_tombstone_and_leaves_the_small_documents` |
| 36 | `removing.rs` | `case_36_rm2_the_tombstone_holds_the_bytes_of_the_record_in_whatever_spelling_they_had` |
| 37 | `removing.rs` | `case_37_removing_a_workflow_that_does_not_exist_changes_nothing` |
| 38 | `removing.rs` | `case_38_the_version_count_goes_on_when_the_name_returns` |
| 39 | `removing.rs` | `case_39_the_version_of_a_removed_workflow_is_no_base_version` |
| 41 | `reading.rs` | `case_41_the_copy_is_checked_against_the_record_at_every_read` |
| 42 | `reading.rs` | `case_42_a_copy_with_the_hash_of_its_record_that_is_not_text_is_refused` |
| 42 | `reading.rs` | `case_42_the_hash_of_a_copy_is_checked_before_its_text` |
| 43 | `reading.rs` | `case_43_a_record_that_cannot_be_used_is_an_error_of_both_reads_and_its_workflow_is_listed` |
| 44 | `reading.rs` | `case_44_the_names_of_a_space_are_its_folders_with_something_at_accepted_json` |
| 45 | `small_documents.rs` | `case_45_a_write_replaces_the_whole_document_and_changes_only_its_file` |
| 46 | `small_documents.rs` | `case_46_the_paused_state_is_the_json_text_of_example_e4` |
| 47 | `small_documents.rs` | `case_47_a_write_for_a_workflow_that_does_not_exist_is_refused_and_creates_nothing` |
| 48 | `small_documents.rs` | `case_48_a_document_that_cannot_be_written_is_refused_before_the_workflow_is_looked_for` |
| 49 | `small_documents.rs` | `case_49_a_paused_state_that_cannot_be_used_is_an_error_of_its_own_read_alone` |
| 49 | `small_documents.rs` | `case_49_a_last_interval_that_cannot_be_used_is_an_error_of_its_own_read_alone` |
| 50 | `small_documents.rs` | `case_50_an_accept_leaves_the_paused_state_and_the_last_interval_alone` |
| 51 | `small_documents.rs` | `case_51_a_workflow_with_a_damaged_record_exists_for_the_write_of_a_paused_state` |
| 52 | `audit.rs` | `case_52_one_audit_record_for_every_write_and_every_removal_of_the_record_and_for_nothing_else` |
| 53 | `audit.rs` | `case_53_the_next_number_follows_the_greatest_record_name_and_other_names_are_ignored` |
| 54 | `audit.rs` | `case_54_a_record_that_cannot_be_used_is_returned_beside_the_others_and_hides_none` |
| 55a | `audit.rs` | `case_55a_a_missing_audit_folder_is_an_empty_trail_and_the_next_accept_starts_it_again` |
| 55b | `audit.rs` | `case_55b_a_plain_file_in_place_of_the_audit_folder_fails_the_trail` |
| 56 | `crash.rs` | `case_56_a_temporary_file_of_an_interrupted_write_is_ignored_and_replaced_by_the_next_write` |
| 57a | `crash.rs` | `case_57a_a_copy_without_a_record_is_no_workflow_and_the_first_accept_writes_over_it` |
| 57b | `crash.rs` | `case_57b_the_same_call_after_a_death_takes_the_same_version_and_the_next_audit_number` |
| 58 | `crash.rs` | `case_58_an_older_copy_that_a_cleanup_left_is_removed_by_the_next_new_version` |
| 59a | `crash.rs` | `case_59a_a_tombstone_beside_a_record_that_can_be_read_is_not_read` |
| 59b | `crash.rs` | `case_59b_a_copy_that_a_removal_left_is_removed_when_the_name_returns` |
| 68 | `damaged.rs` | `case_68_an_accept_without_a_base_version_replaces_a_record_of_no_bytes` |
| 68 | `damaged.rs` | `case_68_an_accept_without_a_base_version_replaces_a_record_that_was_cut_short` |
| 68 | `damaged.rs` | `case_68_an_accept_without_a_base_version_replaces_a_record_without_members` |
| 68 | `damaged.rs` | `case_68_an_accept_without_a_base_version_replaces_a_document_of_another_kind` |
| 69a | `damaged.rs` | `case_69a_nothing_survives_and_the_count_starts_at_1` |
| 69b | `damaged.rs` | `case_69b_the_copy_names_count_whatever_kind_of_entry_has_them` |
| 69c | `damaged.rs` | `case_69c_the_audit_records_of_the_trail_count_and_what_cannot_be_used_gives_no_number` |
| 69d | `damaged.rs` | `case_69d_a_tombstone_of_the_workflow_counts` |
| 69e | `damaged.rs` | `case_69e_a_tombstone_of_another_workflow_gives_no_number` |
| 69e | `damaged.rs` | `case_69e_a_tombstone_of_a_newer_format_gives_no_number` |
| 69e | `damaged.rs` | `case_69e_a_folder_in_place_of_the_tombstone_gives_no_number` |
| 69e | `damaged.rs` | `case_69e_a_tombstone_of_one_byte_gives_no_number` |
| 69f | `damaged.rs` | `case_69f_a_copy_name_of_the_greatest_version_leaves_no_next_one` |
| 69g | `damaged.rs` | `case_69g_a_listing_that_fails_fails_the_count_and_the_accept` |
| 70a | `damaged.rs` | `case_70a_the_count_does_not_fall_back_over_a_damaged_record` |
| 70b | `damaged.rs` | `case_70b_an_old_tombstone_beside_a_damaged_record_does_not_set_the_count_back` |
| 70c | `damaged.rs` | `case_70c_a_copy_that_an_interrupted_accept_left_counts_and_its_number_is_left_out` |
| 71a | `damaged.rs` | `case_71a_a_removal_removes_a_record_of_no_bytes_and_keeps_the_count_in_its_audit_record` |
| 71b | `damaged.rs` | `case_71b_a_removal_removes_a_record_that_was_cut_short_and_keeps_its_bytes_as_the_tombstone` |
| 71c | `damaged.rs` | `case_71c_a_removal_over_a_damaged_record_of_which_nothing_survives_names_the_version_0` |
| 72 | `small_documents.rs` | `case_72_each_of_the_two_documents_is_removed_by_its_own_method_and_by_no_other` |
| 73 | `small_documents.rs` | `case_73_the_two_documents_of_a_removed_workflow_can_be_removed_so_that_the_name_starts_afresh` |
| 74 | `small_documents.rs` | `case_74_a_removal_that_the_system_refuses_is_an_error_and_changes_nothing` |
| 75 | `crash.rs` | `case_75_when_the_write_of_the_record_fails_its_audit_record_is_removed_again` |
| 76a | `crash.rs` | `case_76a_when_the_write_of_the_audit_record_fails_the_accept_leaves_the_workflow_as_it_was` |
| 76b | `crash.rs` | `case_76b_when_the_write_of_the_audit_record_fails_the_removal_leaves_the_workflow_as_it_was` |
| 77 | `crash.rs` | `case_77_a_link_that_leads_nowhere_at_the_path_of_the_record` |

The tests use no clock: every time in a document is a value that the test wrote down, `T(n)`. Only the first test of case 1 runs on a runtime, `#[tokio::test(flavor = "local")]`; every other call goes through `ready`, which polls the future once with a waker that does nothing.

What the tests assume about the user that runs them: nothing beyond what the frozen tests of 110 assume. No test changes a file mode. A read that the system refuses is a folder where a file must be; a listing that it refuses is a plain file where a folder must be; a write that it refuses is a folder at the path, or, for one write alone, a folder at the temporary name `.` + name + `.tmp` (cases 75 and 76); a removal that it refuses is a folder at the path (case 74). These refuse the superuser too. Case 77 makes one symbolic link with `std::os::unix::fs::symlink`.

### Where a test asserts more than the text of its case

Each of these follows from a statement of the specification and holds on both stand-ins. None changes an expected value of a case.

From finding 14 of design review 2:

- Case 8 compares the whole answer, with `damaged: None` (AC9). So does every test that compares the answer of an accept as a whole, outside the calls of DM3 and DM4: `damaged` is `None` there (AC9, DM7: `damaged` is `Some` in the answers of DM3 and DM4 and in no other).
- `case_23_dm6_a_tombstone_that_the_system_refuses_to_read_refuses_the_accept` is a test of its own: for a workflow that does not exist and a folder at `REMOVED`, an accept without a base version gives `Storage(StorageError::Read { path: REMOVED, .. })` and changes nothing (AC6, RD1, DM6), and the same accept with a base version is a `Conflict` with `found: None` (AC2, DM4: the tombstone is not read).
- `case_23_a_tombstone_of_a_newer_format_or_of_another_place_refuses_the_accept` also sends the accept with a base version: `Conflict`, and nothing is changed (AC2, DM4). So “for such a tombstone” of DM6 is held without a base version only.
- `case_36_rm2_the_tombstone_holds_the_bytes_of_the_record_in_whatever_spelling_they_had`: `ACCEPTED` of `V2` is written by hand as the same document on one line (`serde_json::to_vec`); the removal answers `Removed(rec_v2)`, `REMOVED` holds those bytes and not the pretty text, and the next accept takes the version 3 (RM2, RM6).

Others:

- Case 1 also checks, in a second test, the public members and the bounds of the values of section 5.1 by building and taking apart every one of them. Case 3 builds every variant of the three new error enums by hand, compares the message of the cause where a variant has one, and checks `From<StorageError>` for each of the three (section 5.3).
- Case 5 also runs the same calls over a root without the two plain files and compares what is below `workflows` (GN9).
- The helper `unchanged` compares the whole of `tree()` around a call that the specification says changes nothing, also where the case names only what must still be there or must not appear: every refused call (AC2, AC8, AU3, RM1, RM3, DM2, DM6, SD1, SD6) and every read (GN8), among them in the cases 11, 12, 16, 20 to 23, 25 to 27, 37, 39, 43, 44, 47, 49, 54, 55, 69, 72 to 75 and 77. Cases 75 and 76 compare the whole tree after the failed call with the tree before plus what the case names (`COPY(2)`; the tombstone): no temporary file and no audit record is left (AC8, RM3; 014, AW).
- Wherever a case names `Document`, the test also compares the kind of the `ReadError` (`Invalid` or `Unsupported`) and the `kind` that `Invalid` carries, `accepted workflow`, `paused state`, `last interval` or `audit record` (DM1, RD1, SD4, AU7, and `StateFile::KIND` of the contracts). It never compares a reason.
- `refusal` in `support.rs` asserts, for every `Storage` and `Document` error it names, that the error has a cause (section 5.3). It never looks at the cause.
- Case 43 also compares the messages of `Document` and of `Misplaced` for every content of the case (section 5.3).
- Where a case leaves an argument of a call open, the test takes a value of the conventions: the time and the caller of a removal that the case only names (`T(1)` or `T(2)`, by Bob, in the cases 6 and 25 to 28), and the two small documents of case 52, `paused(true, 2, alice)` and `last(0, 1)`. No expected value of a case depends on the choice.

Nothing from the note for 221 and nothing from the findings 11, 13, 15 and 16 of design review 2 is asserted.

### How the tests were checked without the implementation

A stand-in under `target/standin-111/` of this worktree, with a workspace of its own and not committed: a package `pero-state-standin` whose library is named `pero_state`, which exports everything of the real `crates/pero-state` (`FileStore`, `RunStore` and `StorageError` of 110, by path) and adds the interface of 111 from a prototype; and a package whose one test target is `tests/acceptance/tests/state_workflows/main.rs` by path, with the lints and the dependencies of `tests/acceptance/Cargo.toml`. Two prototypes served, each read against sections 5 to 7 of the specification: the reviewer’s (`target/review-111-2/proto/src/lib.rs`), which is the baseline, and the designer’s (`target/design-111-2/proto/src/lib.rs`). In both, the only changes were the crate path of the real store and a public re-export of `FileStore` and `StorageError`. All of it on macOS, with the pinned toolchain, offline:

- `cargo check --offline -p standin-accept --tests`: compiles without a warning.
- `cargo clippy --offline -p standin-accept --all-targets -- -D warnings`, with `clippy.toml` of the workspace (`CLIPPY_CONF_DIR`), for the host and with `--target x86_64-unknown-linux-gnu`: no warning in the tests. The prototype itself is under `#![allow(clippy::all)]`; it is no deliverable.
- `cargo test --offline -p standin-accept --test state_workflows` against the reviewer’s prototype: 95 passed, three runs, one of them with `--test-threads=1`. A run takes 0.1 to 0.4 s.
- The same against the designer’s prototype: 95 passed, two runs. The two prototypes were written apart, and no test tells them apart.
- `cargo fmt --all --check` in the real workspace: clean.
- 145 deliberate faults, each put alone into the baseline by `target/standin-111/faults.py`; the verdicts and the names of the failing tests are in `target/standin-111/out/faults.log`. 142 make at least one test fail, and the tests that fail are those of the statement that the fault breaks. Among them: the base version not compared, or compared after a folder is made (16, 17); a base version over a damaged record or beside a damaged tombstone answered wrongly (22, 23); the hash of an earlier version taken as the same file (15); the caller or the time of a call written into the record of the same file (11 to 14); the record written before its audit record (76a) and the audit record left when the record cannot be written (75); the audit record of a removal written before the tombstone (27c, 76b); the tombstone encoded again (36, by the added test alone); the count started again after a removal (38) or over a damaged record (68 to 70); each of the three sources of the surviving count left out (69b, 69c, 69d); a tombstone or an audit record of another workflow counted (69c, 69e); a cleanup that removes a folder, a temporary file or nothing (28, 69b); the hash of the copy not checked, or checked after its text (41, 42); a folder without a record listed, or a look that follows a link (44, 77); a small document written for a workflow that does not exist, or the workflow looked for before the document is encoded (47, 48); a removal of one small document that removes the other (72); a record kept in memory (7, 19); a write without the temporary file (56, 75 to 77); a future that is not ready at its first poll (2 and most others); every message of section 5.3 (3).
- The three faults that no test catches:
  - `v0.yaml` taken as a copy name: not a fault of the stand-in, because the rule against a leading zero refuses the name already (LY2).
  - A failed listing of `DIR/audit` taken as empty by the surviving count (DM2): the next step, the next audit number, lists the same folder and returns the same `ListFolder` before anything is written (AU2, case 69g). The two differ only when a damaged record, a plain file at `DIR/audit` and a copy name of the version 4294967295 meet, where one gives `ListFolder` and the other `VersionOverflow`. No case names that state, and no test was added for it.
  - The audit record of a removal left in place when the removal of `accepted.json` fails (RM3, step 4): a file that can be read and not removed cannot be made by hand without a file mode. It is case 40, of kind U, and a point of case 66.
- Every case of kind A fails for at least one fault. One test fails for none: `case_01_the_values_have_the_public_members_of_section_5_1`, which the compiler checks.

Nothing ran on Linux; the tests were only linted for that target. No test compares a text or a kind of error that the system chooses. The committed tree was not compiled with the new target, for the reason given under “Until the crate is built”.

### For the developer

- The tests are frozen. They use the names and signatures of section 5 exactly, build `NewVersion`, `Acceptance`, `AcceptedCopy` and `AuditTrail` from all their public members, and match every variant of `StorageError`, `ReadWorkflowError`, `ChangeWorkflowError` and `WriteWorkflowError` without a wildcard arm (`Refusal` in `support.rs`), so a member or a variant more or less does not compile.
- The paths in errors and in `damaged` are compared as text below a root that the test resolved with `canonicalize()`. The store must not resolve the root itself.
- The tests build a state by hand with `std::fs` and read the files back as bytes, so the texts of the documents are those of `StateFile::to_json`, and the copy holds the bytes of the call.

### Leftover

- `target/standin-111/` in the task worktree, under the ignored `target/` folder: `Cargo.toml`, `Cargo.lock` (a copy of the root one, extended by Cargo), `baseline.lib.rs`, `designer.lib.rs`, `faults.py`, `pero-state/Cargo.toml`, `pero-state/src/lib.rs`, `accept/Cargo.toml`, `accept/src/lib.rs`, `out/faults.log` and `out/notes-section.md`, about 350 KB. Its build output, 1.0 GiB, was removed with `cargo clean --manifest-path target/standin-111/Cargo.toml`. The files go away with the next `cargo clean` of the worktree or with the worktree itself; no `rm` was run. `target/design-111-2/` and `target/review-111-2/` were read and left as they were.

No process was left running: this step started only `cargo`, `python3` for the fault script and the test executables, which ended by themselves; no run hit its time limit, and `pgrep -fl state_workflows` found nothing after the last one. No test starts a process or sends a signal.

## Development, iteration 1

Started at 5cfc7af. First `git fetch origin` and `git merge origin/main` (353f3be, task 120) as a commit of its own, 49b74e9; the merge was clean.

### What was built

All in `crates/pero-state/src`; `Cargo.toml` and `Cargo.lock` are unchanged, and nothing outside the crate and this task folder was touched.

- `workflow_store.rs` (new): the trait `WorkflowStore` with its twelve methods and the values `NewVersion`, `Acceptance`, `Removal`, `AcceptedCopy` and `AuditTrail`, as section 5 gives them.
- `error.rs`: the three enums `ReadWorkflowError`, `ChangeWorkflowError` and `WriteWorkflowError` with the variants, fields and messages of section 5.3. Nothing of 110 changed in the file but the import line.
- `lib.rs`: the re-exports and the crate documentation of section 4.
- `file/layout.rs`: the paths of section 6 (`kept_space_dir`, `kept_dir`, `accepted_record`, `accepted_copy`, `tombstone`, `paused_state`, `last_interval`, `audit_dir`, `audit_record`) and the names of LY2 and LY3 (`copy_name`, `version_of_copy_name`, `audit_name`, `number_of_audit_name`, `workflow_of_folder_name`). No other module builds a path.
- `file/workflows.rs` (new): `impl WorkflowStore for FileStore`. Every file operation goes through the helpers of `file/io.rs`, which did not change; `FileStore` has no new member.
- `file.rs`: one line, `mod workflows;`.

How the order is kept, for the reviewer of case 66:

- `accept`: the read of the record (AC1); the base version (AC2), before the hash and before anything else; then the same file (`accept_same_file`: AC4, AC5) or the base of the number (AC6), the overflow check and the bytes of both documents; then the steps 1 to 6 of AC7, one statement each, with the step numbers in comments.
- `remove`: the read (RM1), the surviving count only for a damaged record, the bytes of the audit record, then the steps 1 to 5 of RM2. The tombstone is written from the bytes that `read_for_change` returned, never from a document that was encoded again.
- `change_with_audit` is the one place that writes an audit record and then makes the change (the write or the removal of `accepted.json`); when the change fails it removes that record and reports the failure of the change (AC8, RM3, AU6).
- `surviving_count` is called from three places only: a damaged record in an accept without a base version, a damaged tombstone in an accept, a damaged record in a removal. It lists, reads and changes nothing. When the caller has just found the tombstone damaged, it does not read it again, so the cost is that of the table of section 2.
- What is removed, and how the path is made: `accepted.json` in a removal; an audit record by the call that wrote it; `paused.json` and `last-interval.json` by their own methods; and in a cleanup (`clean_copies`) every entry of the folder of the workflow that is a regular file and has a copy name. The path of a copy that is removed is built by the layout from the space name, the workflow name and the number that the name parsed to, not from the listed name; a copy name has one spelling, so it is the same file. No folder is removed, and nothing is removed recursively.

### Unit tests and their cases

| Case | File | Test |
| --- | --- | --- |
| 29 | `file/workflows/tests.rs` | `case_29_a_first_accept_that_dies_at_any_operation_leaves_no_workflow_and_can_be_repeated` |
| 30 | `file/workflows/tests.rs` | `case_30_a_new_version_that_dies_at_any_operation_leaves_the_earlier_pair_or_the_new_one` |
| 31 | `file/workflows/tests.rs` | `case_31_when_the_write_of_the_record_fails_alone_its_audit_record_is_removed_again` |
| 32 | `file/workflows/tests.rs` | `case_32_the_failure_of_the_record_is_reported_when_the_audit_record_cannot_be_removed` |
| 33 | `file/workflows/tests.rs` | `case_33_a_failure_of_the_cleanup_is_not_reported_and_the_next_cleanup_makes_up_for_it` |
| 34 | `file/workflows/tests.rs` | `case_34_a_record_that_takes_another_source_is_the_earlier_one_or_the_new_one` |
| 35 | `file/layout.rs` | `case_35_a_copy_name_and_a_record_name_have_one_spelling_and_read_back_as_their_number`, `case_35_every_path_of_a_workflow_is_the_root_one_slash_and_its_row` |
| 40 | `file/workflows/tests.rs` | `case_40_a_removal_that_dies_at_any_operation_leaves_the_workflow_or_removes_it` |
| 78 | `file/workflows/tests.rs` | `case_78_a_look_that_fails_lists_the_name_and_only_the_listing_fails_the_names` |
| 79 | `file/workflows/tests.rs` | `case_79a_an_accept_over_a_damaged_record_that_dies_leaves_the_record_damaged_or_replaced`, `case_79b_a_removal_over_a_damaged_record_that_dies_leaves_it_damaged_or_removes_it` |

The walks (29, 30, 34, 40, 79) set the switch of L4 to fail from the n-th operation on, for every n up to one past the last operation of the call, and compare for each n the variant and the path of the error with a written list of the operations in the order of AC7 and RM2. So a change of the order fails them, not only a change of the outcome. In case 79 a failed read of the tombstone or of an audit record inside the surviving count is, by DM2, no error of the call; the test expects the error of the next operation that does fail the call.

Beyond the cases, for what must not be removed:

- `a_cleanup_removes_the_regular_copies_of_its_own_workflow_and_nothing_else`: beside the copies there are names that are no copy names, a folder and a symbolic link with a copy name (the link leads outside the data root), files named `v1.yaml` in the audit folder, in the folders above, in another workflow, in another space and below `runs`, a tombstone of another workflow, and the two small documents. After the cleanup of an accept and of a removal, the whole tree is compared: exactly the older copies, and then the record and the copy, are gone.
- `a_failed_change_removes_the_audit_record_that_it_wrote_and_no_other`.
- `the_removal_of_a_small_document_removes_that_one_file_and_follows_no_link`: also a link at the path (the link goes, its target stays) and a folder with a file at the path (refused, unchanged).
- `a_removal_of_a_workflow_that_does_not_exist_removes_no_copy_and_no_document`.
- `making_a_store_reads_nothing_and_the_workflow_store_owns_no_run`.
- `the_errors_of_the_workflow_store_stay_below_the_size_that_the_linter_refuses`.

The helpers of these tests (`Tmp`, `ready`, the conventions of `test-cases.md`) are their own; `file/tests.rs` of 110 is unchanged.

### Departures from the specification

None. No acceptance test defect was found. No dependency and no lint attribute was added: the only one in the crate is the `expect` of 110 on the creation of a run, and the source holds neither of the two texts of case 81 of 010.

### What was run

On macOS, on the finished tree, each with a time limit and its output under `target/dev-111/`:

| Command | Result | Output |
| --- | --- | --- |
| `cargo test -p pero-state --locked` | 30 passed (12 of 110, 18 new) | `unit.txt` |
| `cargo test -p pero-acceptance --test state_workflows --locked` | 95 passed | `accept-state_workflows.txt` |
| `cargo test -p pero-acceptance --test state_runs --locked` | 76 passed | `accept-state_runs.txt` |
| `cargo test -p pero-acceptance --test skeleton --locked` | 43 passed | `accept-skeleton.txt` |
| `scripts/check.sh` | all checks passed; 1114 tests passed, 0 failed | `check.txt` |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | clean | `clippy-linux.txt` |
| `cargo build --workspace --locked` | built | `build.txt` |

No run hit its limit or a watchdog; `pgrep -fl` for `state_workflows-`, `pero_state-`, `pero wrapper` and `pero daemon` found nothing afterwards.

`origin/main` moved again while this iteration ran, to 3c43189 (task 131). The branch holds 353f3be; the publishing step merges the rest. Compared with the newer main, `Cargo.lock` differs by one line of `pero-config` that 131 added; this task changed nothing in it.

### Not verified, and what may differ on Linux

Nothing of this task ran on Linux; the code was only linted for that target.

- The kind of the system error differs for a folder in the place of a file: removing a folder as a file is “operation not permitted” on macOS and “is a directory” on Linux. The store and the tests look only at the variant and the path of the `StorageError`, never at the kind. Reading a folder as a file, and anything below a plain file, give the same kinds on both and are fixed by the frozen tests of 110.
- A rename over a folder, and a folder at the temporary name of a write, are refused by `write_atomic` on both systems (014); the frozen cases 27, 75 and 76 rely on it and ran on macOS only.
- The order of the entries of a folder differs. The store sorts what it returns (`workflow_names`, the trail), takes a greatest number where it counts, and removes copies in the order of the listing, where the order changes no outcome. In the unit tests that fail one operation of a cleanup alone (33) there is one copy to remove, so no test depends on the order.
- The unit test of the error sizes assumes a 64-bit system.

### Leftovers

- `target/dev-111/`, the outputs named above, under the ignored `target/`; they go with the next `cargo clean`.
- Nothing is running, and nothing was written outside `crates/pero-state/src`, this file and `target/`.

## Integration tests, iteration 1

Verdict approved, in `integration-1.md`. `origin/main` (3c43189) was merged first, cleanly, as `88ed261`; the freeze checks hold on the merged tree, and `git diff origin/main -- Cargo.lock tests/acceptance/Cargo.toml tests/acceptance/src` is now empty (case 60). `scripts/check.sh` passed with 1 198 tests; the repeated runs of `state_workflows` (5 x 95), `state_runs` (3 x 76), `pero-state` (3 x 30, and once in release) and `skeleton` (43) all passed; the lint for Linux really compiled `pero-state`. A scratch probe outside the workspace drove the run store and the workflow store together on one data root, with a removal and two restarts: the run folder and the active marker stayed byte for byte, and the new stores read what the specification says. No finding.

### Leftovers

- `target/it1-111/` of this worktree (logs and the probe crate with its build output) and two probe data roots in the system temp folder, `/private/var/folders/mz/nygtq4y91z9c06h2r53k5rkr0000gp/T/it1-111-probe.WC3PfjpApA` and `/private/var/folders/mz/nygtq4y91z9c06h2r53k5rkr0000gp/T/it1-111-probe.A4lzq8oI9X`. Nothing is running.

## Publish

`origin/main` (3ec8fac, with tasks 150-api-server and 100-workflow-parse) was merged into the branch cleanly, as `a7b3033`. No code and no test was changed in this step.

### Local runs on the merged tree

On macOS, each with a time limit and its output under `target/publish-111/`:

| Command | Result | Output |
| --- | --- | --- |
| `scripts/check.sh` | all checks passed; 1489 tests passed, 0 failed, 0 ignored, in 44 test results | `check.txt` |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | clean | `clippy-linux.txt` |
| `cargo build --workspace --locked` | built | `build.txt` |

No run hit its limit. `git status --porcelain` was empty after the runs, so the lock file did not change, and `pgrep -fl pero` found no leftover process.

### Freeze checks

- `git diff --exit-code 5cfc7afa8b1f1ac7439dbc7bd6d7a0bc2f31c50e HEAD -- tests/acceptance/tests/state_workflows/` shows nothing (exit 0).
- `git diff --name-status origin/main...HEAD -- tests/acceptance/` lists only the eleven added files of `tests/acceptance/tests/state_workflows/`.
- `git diff origin/main -- Cargo.lock tests/acceptance/Cargo.toml tests/acceptance/src` is empty.

### Leftovers

- `target/publish-111/` of this worktree (`check.txt`, `clippy-linux.txt`, `build.txt`), under the ignored `target/`; it goes with the next `cargo clean`.
