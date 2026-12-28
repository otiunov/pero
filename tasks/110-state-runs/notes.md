# 110-state-runs: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, and the section `## 110-state-runs` of `docs/open-questions.md` with the assumptions A1 to A13, one question for the main session (who puts the removal of run folders behind the state store interface) and one note for the person (what the missing flush to disk means for runs).

No split. Nothing is needed from a contracts task.

### Probes

A throwaway crate under `target/proto-110/` of the task worktree, with a workspace of its own: the whole interface of section 5 of the specification and a `FileStore` of 718 lines, built against `pero-contracts`, `pero-platform` and the harness `pero-acceptance` of this worktree. Run with the pinned toolchain on macOS on Apple silicon, with `cargo test --offline`; the library was also linted with the lints of the workspace (`cargo clippy --offline --lib -- -D warnings`). Nothing ran on Linux.

Twelve probe tests, all passing at the end:

| Probe | What it settled |
| --- | --- |
| `layout_and_bytes_of_a_new_run` | The exact tree and bytes after `create_run`; the frozen readers `StateDocs` and `tree` of 020 find the documents of this layout by content; the path methods; reads on a data root that does not exist create nothing |
| `id_taken_and_value_checks` | `IdTaken` changes nothing; the same id is free in another workflow; `steps` exists with no step; the message of every value check; nothing is written after a value or an encoding error |
| `ownership_and_the_marker` | A second store value gets `NotOwned`; `Taken` then `Owned`; `needs_attention` keeps the marker; a finished state removes the marker and the ownership; an unknown run is `NotActive` |
| `crash_windows` | A marker without `run.json` is a `Leftover` and is removed, and the id stays taken; a finished state with a marker is `Taken` and writing the state again removes the marker; an empty marker file is still a marker |
| `active_runs_order_and_foreign_entries` | The list order; temporary files, foreign names, folders and links in `active` are ignored |
| `reads_of_damaged_and_misplaced_documents` | Empty, cut and newer files give `Document`; a document of another run, step or attempt gives `Misplaced`; a folder in place of a file gives `Storage(Read)`; the copy check; what `step_states` ignores |
| `storage_failures` | The variants and paths when `runs` or `active` is a file, when the marker cannot be removed, and when the run folder is gone |
| `data_root_forms` | A relative root is refused; slashes at the end are dropped; the root `/` |
| `generic_use_on_the_local_runtime` | A function generic over `S: RunStore` with an `Rc<FileStore>` under `spawn_local` on `#[tokio::test(flavor = "local")]` |
| `more_probes` | Two store values and one id; a file in place of the run folder; the order “`active` before the run folder”, so that a failure there does not take the id; a marker that cannot be written leaves an empty run folder; `steps` is made again by `write_step_state`; a `run.json` that is a folder is still `Taken` |
| `last_probes` | `NotOwned` for a run that was never created creates nothing; a marker written by hand without a run folder; workflow bytes that are empty or no text; the order of step keys; stale temporary files; a marker whose content names another run; a damaged run state is repaired by a write; a step folder that is a file; the errors below a `runs` that is a file |
| `case_checks` | The expectations of test cases 3, 22, 23, 26, 49, 60 and 70 that the other probes had not run |

One finding of the probes changed the design: with the run folder created before the folder `active`, a failure to create `active` left an empty run folder that took the id. The order of N5 is the corrected one.

Two more tests of the prototype are not probes: `timing`, which gave the table of section 2 of the specification (release build, three runs), and `example_files`, which printed the files of section 8.

Not run: the unit cases of kind U (32, 33, 50, 84, 85, 86). The prototype has no failure switch; these cases follow from the order of the storage steps in its code.

### Leftover

- `target/proto-110/` in the task worktree: `Cargo.toml`, `Cargo.lock` (a copy of the root one), `src/lib.rs` and `tests/proto.rs`, 88 KB, under the ignored `target/` folder. Its own build output, 531 MiB, was removed with `cargo clean`. The four files go away with the next `cargo clean` of the worktree or with the worktree itself; no `rm` was run.

No process was left running: the probes started only `cargo` and their own test executables, which ended by themselves. No probe touched process liveness or sent a signal.

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` at commit 13ce961 (design review 1, approved). No code of `crates/pero-state` was read: the crate is empty. Nothing in the specification was missing for a test, and no two statements disagreed: there is no open question.

### Files to freeze

Added or changed under `tests/acceptance/`:

- `tests/acceptance/Cargo.toml` (changed): one line under `[dev-dependencies]`, `pero-state = { workspace = true }`, between `jsonschema` and `schemars`, and nothing else.
- `tests/acceptance/tests/state_runs/main.rs` (added): the module list of the one test target, `state_runs`, and the rules of the tests.
- `tests/acceptance/tests/state_runs/support.rs` (added): the conventions of `test-cases.md` as helpers (`Tmp` with `TMP`, `ROOT`, `store()`, `tree()`, `DIR` and `MARKER`; `ready`; `ts`, `run`, `r1`, `other`, `state`, `context`, `step`, `result`, `new_run`, `marker`, `chain`), and helpers that name an error. No tests.
- `tests/acceptance/tests/state_runs/skeleton.rs` (added): cases 1 to 5.
- `tests/acceptance/tests/state_runs/data_root.rs` (added): cases 9 to 11.
- `tests/acceptance/tests/state_runs/places.rs` (added): cases 12 and 13.
- `tests/acceptance/tests/state_runs/creating.rs` (added): cases 14 to 31.
- `tests/acceptance/tests/state_runs/run_state.rs` (added): cases 34 to 42.
- `tests/acceptance/tests/state_runs/step_state.rs` (added): cases 43 to 49.
- `tests/acceptance/tests/state_runs/reading.rs` (added): cases 51 to 68.
- `tests/acceptance/tests/state_runs/active.rs` (added): cases 69 to 75.
- `tests/acceptance/tests/state_runs/taking.rs` (added): cases 77 to 83.

Nothing in `tests/acceptance/src/` changed, and no test file of another task. Outside `tests/acceptance/`, `Cargo.lock` changed by one line, which Cargo wrote for the new dependency line (`cargo metadata --offline`, no `cargo update`): `"pero-state",` in the dependency list of the entry `pero-acceptance`. No package was added.

Run them with `cargo test -p pero-acceptance --test state_runs`.

### Until the crate is built

`scripts/check.sh` is red on this branch from this commit until development: the target `state_runs` does not compile, because `pero_state` exports nothing yet. `cargo check -p pero-acceptance --test state_runs` gives ten errors, all `E0432`, unresolved imports of the twelve names of section 5, and no other error. The workspace itself loads, and `cargo fmt --all -- --check` is clean.

### The tests

76 tests, one for every case of kind A. The number in a test name is the number of its case.

| Case | File | Test |
| --- | --- | --- |
| 1 | `skeleton.rs` | `case_01_every_name_of_section_5_is_imported_from_the_crate_root` |
| 2 | `skeleton.rs` | `case_02_the_types_have_the_bounds_and_the_public_fields_of_section_5` |
| 3 | `skeleton.rs` | `case_03_every_error_prints_the_text_of_section_5_4_and_keeps_its_cause` |
| 4 | `skeleton.rs` | `case_04_a_shared_store_is_used_through_generics_on_the_local_runtime` |
| 5 | `skeleton.rs` | `case_05_every_future_of_the_file_store_is_ready_at_its_first_poll` |
| 9 | `data_root.rs` | `case_09_a_root_that_is_not_absolute_is_refused_with_the_text_as_given` |
| 10 | `data_root.rs` | `case_10_the_root_loses_the_slashes_at_its_end_and_nothing_else` |
| 11 | `data_root.rs` | `case_11_a_store_over_a_root_that_does_not_exist_reads_nothing_and_creates_nothing` |
| 12 | `places.rs` | `case_12_the_places_are_the_paths_of_section_6_and_cost_no_input_or_output` |
| 13 | `places.rs` | `case_13_the_places_of_a_created_run_hold_what_the_store_writes_and_nothing_more` |
| 14 | `creating.rs` | `case_14_a_new_run_is_the_tree_of_section_6_with_its_marker_and_is_owned` |
| 15 | `creating.rs` | `case_15_the_frozen_reader_of_the_harness_finds_the_documents_of_a_new_run` |
| 16 | `creating.rs` | `case_16_a_run_without_steps_has_an_empty_steps_folder` |
| 17 | `creating.rs` | `case_17_the_step_states_are_listed_in_the_order_of_the_step_keys` |
| 18 | `creating.rs` | `case_18_a_finished_status_is_refused_and_every_other_status_is_accepted` |
| 19 | `creating.rs` | `case_19_a_context_of_another_run_is_refused` |
| 20 | `creating.rs` | `case_20_a_step_state_of_another_run_and_a_second_state_of_a_step_are_refused` |
| 21 | `creating.rs` | `case_21_workflow_bytes_with_another_hash_than_the_context_names_are_refused` |
| 22 | `creating.rs` | `case_22_a_document_of_another_format_is_refused_with_the_first_one_in_the_order_of_n3` |
| 23 | `creating.rs` | `case_23_the_values_are_checked_in_the_order_of_n2_and_n3` |
| 24 | `creating.rs` | `case_24_a_refused_new_run_changes_nothing_and_leaves_the_id_free` |
| 25 | `creating.rs` | `case_25_an_id_is_taken_for_the_store_that_created_the_run_and_for_a_new_store` |
| 26 | `creating.rs` | `case_26_a_file_with_the_name_of_the_run_folder_takes_the_id` |
| 27 | `creating.rs` | `case_27_an_id_is_taken_only_within_its_workflow` |
| 28 | `creating.rs` | `case_28_the_workflow_bytes_are_kept_exactly_whatever_they_are` |
| 29 | `creating.rs` | `case_29_a_file_in_place_of_the_runs_folder_fails_the_creation_and_changes_nothing` |
| 30 | `creating.rs` | `case_30_a_file_in_place_of_the_active_folder_fails_before_the_id_is_taken` |
| 31 | `creating.rs` | `case_31_a_marker_that_cannot_be_written_leaves_an_empty_run_folder_and_no_run` |
| 34 | `run_state.rs` | `case_34_a_state_that_is_not_finished_replaces_run_json_and_keeps_the_marker` |
| 35 | `run_state.rs` | `case_35_a_store_that_does_not_own_the_run_does_not_write_it_and_reads_it` |
| 36 | `run_state.rs` | `case_36_a_run_that_never_existed_is_not_owned_and_nothing_is_created` |
| 37 | `run_state.rs` | `case_37_a_state_of_another_format_is_refused_after_the_check_of_the_ownership` |
| 38 | `run_state.rs` | `case_38_a_finished_state_ends_the_run_removes_its_marker_and_the_run_stays_readable` |
| 39 | `run_state.rs` | `case_39_a_marker_that_is_already_gone_does_not_fail_the_finished_state` |
| 40 | `run_state.rs` | `case_40_a_marker_that_cannot_be_removed_keeps_the_run_owned_until_the_call_is_repeated` |
| 41 | `run_state.rs` | `case_41_no_write_creates_a_run_folder_that_is_gone` |
| 42 | `run_state.rs` | `case_42_a_folder_in_place_of_run_json_fails_the_write_and_stays` |
| 43 | `step_state.rs` | `case_43_a_step_state_replaces_state_json_and_nothing_else` |
| 44 | `step_state.rs` | `case_44_a_key_without_a_state_gets_its_folder_and_its_state` |
| 45 | `step_state.rs` | `case_45_a_step_state_of_another_run_is_refused_before_the_ownership_is_checked` |
| 46 | `step_state.rs` | `case_46_a_step_state_is_written_only_by_the_store_that_owns_the_run` |
| 47 | `step_state.rs` | `case_47_a_step_state_of_another_format_is_refused` |
| 48 | `step_state.rs` | `case_48_the_steps_folder_is_made_again_when_it_is_missing` |
| 49 | `step_state.rs` | `case_49_what_stands_in_the_way_of_a_step_state_fails_the_write_and_the_read` |
| 51 | `reading.rs` | `case_51_what_does_not_exist_reads_as_none_and_an_empty_list` |
| 52 | `reading.rs` | `case_52_every_store_over_the_root_reads_every_run_finished_or_not` |
| 53 | `reading.rs` | `case_53_a_run_state_that_cannot_be_used_is_an_error_and_never_none` |
| 54 | `reading.rs` | `case_54_a_context_a_step_state_and_a_step_result_that_cannot_be_used_are_errors` |
| 55 | `reading.rs` | `case_55_a_run_state_that_names_another_run_is_misplaced` |
| 56 | `reading.rs` | `case_56_a_run_context_that_names_another_run_is_misplaced` |
| 57 | `reading.rs` | `case_57_a_step_state_of_another_step_or_of_another_run_is_misplaced` |
| 58 | `reading.rs` | `case_58_a_step_result_of_another_attempt_step_or_run_is_misplaced` |
| 59 | `reading.rs` | `case_59_a_folder_in_place_of_a_document_is_a_failure_of_the_storage` |
| 60 | `reading.rs` | `case_60_a_file_above_the_documents_is_a_failure_of_the_storage_and_never_none` |
| 61 | `reading.rs` | `case_61_every_read_returns_what_the_file_holds_at_that_moment` |
| 62 | `reading.rs` | `case_62_the_workflow_copy_is_checked_against_the_hash_of_the_context` |
| 63 | `reading.rs` | `case_63_the_copy_is_that_of_the_run_the_context_names_with_the_hash_it_names` |
| 64 | `reading.rs` | `case_64_only_folders_named_by_a_step_key_that_hold_a_state_are_listed` |
| 65 | `reading.rs` | `case_65_the_first_step_state_that_cannot_be_read_ends_the_list` |
| 66 | `reading.rs` | `case_66_a_step_result_is_read_from_the_file_of_its_attempt_alone` |
| 67 | `reading.rs` | `case_67_the_smallest_and_the_largest_attempt_number_read_as_none` |
| 68 | `reading.rs` | `case_68_a_temporary_file_of_an_interrupted_write_is_not_read_and_is_replaced` |
| 69 | `active.rs` | `case_69_no_active_folder_and_an_empty_one_give_an_empty_list` |
| 70 | `active.rs` | `case_70_the_active_runs_come_in_the_order_of_the_run_list` |
| 71 | `active.rs` | `case_71_only_a_regular_file_with_the_name_of_a_marker_counts` |
| 72 | `active.rs` | `case_72_the_content_of_a_marker_is_not_read` |
| 73 | `active.rs` | `case_73_the_list_is_the_names_in_the_active_folder_and_nothing_below_runs_is_looked_at` |
| 74 | `active.rs` | `case_74_a_file_in_place_of_the_active_folder_fails_the_list` |
| 75 | `active.rs` | `case_75_a_finished_run_is_no_longer_listed` |
| 77 | `taking.rs` | `case_77_a_run_is_owned_by_its_creator_and_taken_once_by_a_new_store` |
| 78 | `taking.rs` | `case_78_a_finished_run_and_a_run_that_never_existed_are_not_active` |
| 79 | `taking.rs` | `case_79_a_marker_whose_run_has_no_run_json_is_a_leftover_and_is_removed` |
| 80 | `taking.rs` | `case_80_a_marker_without_a_run_folder_is_a_leftover_and_nothing_is_created` |
| 81 | `taking.rs` | `case_81_a_finished_state_with_a_marker_is_taken_and_ended_by_writing_the_state_again` |
| 82 | `taking.rs` | `case_82_a_run_with_a_damaged_run_state_is_taken_and_a_write_repairs_it` |
| 83 | `taking.rs` | `case_83_a_path_that_cannot_be_looked_at_fails_the_take_and_nothing_is_owned` |

Case 24 (“around every call that fails in the cases 18 to 23, nothing is changed”) is checked twice. The helper `refused` in `creating.rs` compares `tree()` around every refused `create_run` of the cases 18 to 23 and 25, and the test of case 24 sends all 19 refused values of those cases to one store, checks after each that `ROOT` does not exist, and then creates the right value of case 23 for the same address.

### Where a test asserts more than the text of its case

Each of these follows from a statement of the specification and holds on the stand-in. None changes an expected value of a case.

- Cases 31, 42 and 49 compare the whole tree after a failed write: it is the tree before (case 31: with the empty run folder added). The cases name only what must still be there. The rest follows from N7, W10, G5 and G6: every file is written with `write_atomic`, which leaves no temporary file behind when it fails (014, AW).
- Cases 29, 37, 38 (the second round of calls), 71, 73, 79 and 83 also compare the tree around calls that the specification says change nothing (W1, W7, G7, T1 and the doc comments of `Take`).
- Case 44 also checks that the write changed nothing but the new step folder and its state (W8).
- Case 2 also checks that the four answers of `Take` differ from each other and that `run_ref()` is the address of the state when the context names another run (N1).
- Case 3 also compares the message of the cause of every variant that has one: `cause`, the message of the `AtomicWriteError`, of the `WriteError` and of the `ReadError` that the test put in.
- Case 5 calls the ten methods through a function generic over `S: RunStore` (G2) and unwraps every result, which is `Ok` by W3, W8, Q1 and T3.
- Cases 18, 27, 30, 40, 48, 68 and 77 also read back a document that the call before wrote (N6, N9, W3, W8).
- Case 61 reads the run state and the step states once before it changes the files by hand, so that a store that kept a document in memory would be caught (G8).
- `storage_failure` in `support.rs` asserts, for every `StorageError` it names, that the error has a cause (section 5.4). It never looks at the cause.

### How the tests were checked without the implementation

A stand-in for `pero-state` under `target/standin-110/` of this worktree, with a workspace of its own: a package named `pero-state`, and a package whose one test target is `tests/acceptance/tests/state_runs/main.rs` by path, with the lints of `tests/acceptance/Cargo.toml`. The stand-in is the prototype of the designer (`target/proto-110/src/lib.rs`), read against sections 5 to 7 of the specification, with one change: its helper `run_ref_of` is private, so that the crate root exports exactly the names of section 5. It is not committed.

- `cargo clippy --offline --all-targets -- -D warnings`, with `clippy.toml` of the workspace: no warning.
- `cargo test --offline --test state_runs`: 76 passed, 6 runs in a row, one of them on one thread. A run takes 0.1 s.
- 70 deliberate faults, each put alone into the stand-in by `target/standin-110/faults.py`. 69 make at least one test fail, and the tests that fail are those of the statement that the fault breaks. Among them: the run folder made before `active` (26, 30); the marker kept after the finished state (4, 38, 40, 75, 78, 81, 82); the ownership kept after it (38 to 40, 78, 81); the ownership dropped before the marker is removed (40); a leftover marker not removed (79, 80); a folder or a link taken as a marker (31, 71); another order of the active runs (70 to 73, 75) or of the step states (17, 44); the hash not checked on create (21, 23, 24) or on read (62, 63); the order of the checks changed (22, 37, 45); a file that cannot be read given as `None` (49, 59, 60); an empty file given as `None` (53, 54, 82); a document kept in memory (61 and seven more); a write that creates a run folder (41); a write without the temporary file (68); a future that is not ready at its first poll (5 and fourteen more).
- The one fault that no test catches is not a fault: a folder in `steps` whose name starts with a dot is left out also by “a name that is no step key” (Q6), because no step key starts with a dot.
- Every case of kind A fails for at least one fault, except cases 1 and 2, which are checked by the compiler.

Nothing ran on Linux. No test compares a text or a kind of error that the system chooses.

### For the developer

- The tests are frozen. They use the names and signatures of section 5 exactly, build `NewRun`, `RunFiles`, `StepFiles` and `AttemptFiles` from all their public fields, and build every variant of the five error enums by hand (case 3), so a field or a variant more or less does not compile.
- Design review 1, finding 1: a file where the folder `active` must be gives `CreateFolder` before the run folder is made (case 30), and a file where a step folder must be gives `Write` with the path of `state.json` (case 49). One helper for “a folder that may exist” fails one of the two.
- The marker name and the paths are compared as text below a root that the test resolved with `canonicalize()`. The store must not resolve the root itself (F2).

### Leftover

- `target/standin-110/` in the task worktree, under the ignored `target/` folder: `Cargo.toml`, `Cargo.lock` (a copy of the root one), `baseline.lib.rs`, `faults.py`, `pero-state/Cargo.toml`, `pero-state/src/lib.rs`, `accept/Cargo.toml` and `accept/src/lib.rs`, 96 KB. Its build output, 697 MiB, was removed with `cargo clean --manifest-path target/standin-110/Cargo.toml`. The eight files go away with the next `cargo clean` of the worktree or with the worktree itself; no `rm` was run. `target/proto-110/` and `target/review-110/` were left as they were.

No process was left running: this step started only `cargo`, `python3` for the fault script and the test executables, which ended by themselves. No test starts a process or sends a signal.

## Development, iteration 1

### What was built

The crate `pero-state`, from the approved specification, with the names, signatures, errors and layout of its sections 5 and 6.

- `crates/pero-state/Cargo.toml`: the manifest of section 4.
- `src/lib.rs`: the crate documentation and the re-exports of the twelve names of section 5; no public module (L1).
- `src/store.rs`: `RunStore`, `NewRun`, `Take`, `RunFiles`, `StepFiles`, `AttemptFiles`.
- `src/error.rs`: `StorageError`, `CreateRunError`, `WriteStateError`, `ReadStateError`, `DataRootError`.
- `src/file.rs`: `FileStore` and its implementation of `RunStore`. Ownership is a set in the value, keyed by the marker name of the run, which is its address. A `BTreeSet`, not a `HashSet`, because the standard hash map seeds itself with randomness (G4).
- `src/file/layout.rs`: every path below the data root, the marker name and its reading (L3).
- `src/file/io.rs`: the seven file operations (create a folder with the folders above it, create one folder alone, write, remove, look at a path, read, list), each a method of `Io` (L4). No other module calls the file system.
- `src/file/tests.rs` and the test module of `layout.rs`: the unit tests.

The failure switch (L4; design review 1, finding 2) is two members of `Io` that exist only under `cfg(test)`, so it belongs to one store value and is off unless a test sets it on that value. Nothing is shared by the process, and the unit test `the_failure_switch_belongs_to_one_store_value` checks it. A build without `cfg(test)` holds no member, no function and no branch of the switch.

Design review 1, finding 1: the folder `active` is created with the folders above it, which fails with `CreateFolder` when a file has the name (case 30); the folder `steps` and a step folder are created alone and what already has the name is not looked at, so a file there fails the write of `state.json` with `Write` (case 49). The two are two different methods of `Io`: `create_folders` and `create_folder`.

Design review 1, finding 13: the two texts that case 81 of 010 looks for do not occur under `crates/pero-state/src`.

### For the code reviewer: the orders

- N5: `FileStore::create` in `src/file.rs`, the block after the comment “The storage (N5)”, numbered 1 to 4, and `write_new_run`, numbered 5 to 8. The marker is removed again only after a failure of `write_new_run`.
- W4 and W5: `FileStore::write_run`: the write of `run.json`, then the removal of the marker, then the end of the ownership.
- W7: `FileStore::write_step`: the run id, the ownership, the bytes. Unit test `a_step_state_of_another_format_is_not_owned_for_a_store_that_does_not_own_the_run`.
- N3: `FileStore::create`: the context, the step states as listed, the run state. Unit test `a_step_state_of_another_format_is_reported_before_the_run_state`.
- N2, a double fault in one element (design review 1, finding 9 c, which the specification leaves open): the run id is checked before the key, so such an element gives `StepMismatch`. Unit test `a_step_state_with_two_faults_is_reported_for_its_run_id`. This is the simplest reading of “an element whose `run_id` differs … an element with the key of an earlier element”, in the order of the sentence.

### Cases of kind U

| Case | Test | File |
| --- | --- | --- |
| 32 | `file::tests::case_32_a_creation_that_dies_at_any_operation_leaves_what_the_operations_before_it_made` | `src/file/tests.rs` |
| 33 | `file::tests::case_33_a_creation_that_fails_after_the_marker_removes_the_marker_again` | `src/file/tests.rs` |
| 50 | `file::tests::case_50_a_step_folder_without_a_state_is_left_out` | `src/file/tests.rs` |
| 84 | `file::tests::case_84_a_finished_state_that_dies_before_or_after_the_write_is_found_with_its_marker` | `src/file/tests.rs` |
| 85 | `file::tests::case_85_a_leftover_whose_marker_cannot_be_removed_stays_a_leftover` | `src/file/tests.rs` |
| 86 | `file::layout::tests::case_86_a_marker_name_is_at_most_160_bytes_and_reads_back_as_its_run_alone` | `src/file/layout.rs` |

Case 32 also proves the number of file operations of the call: with the switch set to fail from the call 13 on, the creation of a run with two steps succeeds, and from each of the calls 1 to 12 it fails with the variant and the path of that operation. Six more unit tests are not cases: the three orders above, the scope of the switch, and two of the layout.

### Departures from the specification

None in the interface, the layout or the behaviour.

One thing the specification does not mention and the reviewer should know: `clippy::result_large_err` fires for a plain function that returns `CreateRunError`, because the variant `HashMismatch` of section 5.4 holds a `RunRef` and two `ContentHash` values, 136 bytes, above the limit of 128. The variants are fixed by the specification and by frozen case 3, so the private function `FileStore::create` carries `#[expect(clippy::result_large_err, reason = …)]`; it is the only lint attribute in the crate. The lint does not fire for an `async fn`, so the trait is not touched. A later crate that returns `CreateRunError` from a function that is not `async` meets the same lint; whether to box a member of the variant is a question for a specification change, not decided here.

No acceptance test defect was found.

### Checks

Run on macOS with the pinned toolchain; the outputs are under `target/dev-110/`.

1. `scripts/check.sh`: exit 0, “all checks passed”, no line with a warning. 769 tests passed and none failed, among them 76 of `state_runs`, 43 of `skeleton` and 12 unit tests of `pero-state`.
2. `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0.
3. `cargo build --workspace --locked`: exit 0.
4. `cargo test -p pero-acceptance --locked --test state_runs`: 76 passed, three times, and once more with `-- --test-threads=1`.
5. `git diff --exit-code 9694bbe3aecbe4d75945bd42d1fbe6cf8c97607a HEAD -- tests/acceptance/` prints nothing. `Cargo.lock`: the entry `pero-state` gets its list of dependencies (`pero-contracts`, `pero-platform`, `tempfile`, `thiserror`), written by `cargo metadata --offline`; no package is new and no version changed. With the line of step 2a the diff against main is 7 added lines.
6. `cargo tree --locked -p pero-state --edges normal --depth 1` (case 88): exactly `pero-contracts`, `pero-platform`, `thiserror`.

Nothing ran on Linux; the Linux target was only linted.

### Leftover

- `target/dev-110/` in the task worktree, under the ignored `target/` folder: the outputs of the checks, a few hundred KB. `target/` also holds the build output of this step. Both go with `cargo clean` or with the worktree; no `rm` was run.

No process was left running.

## Code review, iteration 1

Written: `code-review-1.md`, at head `77c4741`. Verdict: approved. No P0, P1 or P2 finding; eleven P3 findings for the backlog.

- For the designer, at the next pass over the specification: findings 1 (the order inside one element of N2), 9 (the text of case 86) and 11 (a link at the path of a document).
- For a contracts task or the main session: finding 2 (the size of `CreateRunError` and the one `expect` of `clippy::result_large_err`).
- For the developer, as unit tests in the crate, with no change of a frozen file: findings 3 to 8, the seven deliberate faults that no test notices. Finding 10 is one doc comment in `src/file/io.rs`.

### Checks

Run on macOS with the pinned toolchain; the outputs are under `target/review-110-c1/`. Nothing ran on Linux; the Linux target was linted.

1. `scripts/check.sh`: exit 0. 769 Rust tests passed and none failed, among them 76 of `state_runs`, 43 of `skeleton` and 12 unit tests of `pero-state`.
2. `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0.
3. `cargo build --workspace --locked`: exit 0. `cargo test -p pero-state --locked`: 12 passed.
4. `git diff --exit-code 9694bbe3aecbe4d75945bd42d1fbe6cf8c97607a HEAD -- tests/acceptance/` prints nothing.
5. `cargo tree --locked -p pero-state --edges normal --depth 1`: exactly `pero-contracts`, `pero-platform`, `thiserror`. `Cargo.lock` against main: 7 added lines in the entries `pero-acceptance` and `pero-state`, no new package.
6. Deliberate faults, each put alone into a scratch copy of the sources of the crate under `target/review-110-c1/mutants/`, never into `crates/`, and run against the 12 unit tests and the 76 frozen acceptance tests: 148 faults, 139 fail a test (44 unit and acceptance tests, 81 only acceptance tests, 14 only unit tests), 2 do not compile, 7 pass unnoticed. The seven are listed in `code-review-1.md`, point 10. No fault starts a process or sends a signal.
7. A trial `git merge-tree --write-tree HEAD origin/main` against main at `74ca573` reports no conflict. It changes no branch and no file; nothing was merged.

### Leftover

- `target/review-110-c1/` in the task worktree, under the ignored `target/` folder, 3.8 MB: the outputs of the checks and the scratch workspace `mutants/` (manifests, a lock file, two copies of the sources of the crate, the fault script with its `__pycache__`, `results.json`, the run logs, one log per fault, a size probe). Its build output was removed with `cargo clean --manifest-path target/review-110-c1/mutants/Cargo.toml`.
- `target/doc/`, 2.8 MB: the documentation of `pero-state`, built for finding 10.

Both go with the next `cargo clean` of the worktree or with the worktree itself; no `rm` was run. No process was left running.

## Integration tests, iteration 1

Written: `integration-1.md`. Verdict: approved. The branch was merged with `origin/main` at `74ca573` (task 016) in merge commit `4408a04`, with no conflict. Then `scripts/check.sh` passed (851 Rust tests, 0 failed), the clippy run for the Linux target and the build passed, and `state_runs` passed 76 of 76 tests five times: twice alone, twice side by side, once on one thread. The `pero-state` unit tests, `skeleton` and the 016 tests `contracts_api_workflows_daemon` also passed. The frozen tests and the lock file are as recorded. No `.tmp` folder is left in the temp directory, and no `pero daemon` or `pero wrapper` process was left.

### Leftover

- `target/integration-110-1/` in the task worktree, under the ignored `target/` folder: the outputs of the commands. It goes with `cargo clean` or with the worktree. No `rm` was run.

## Publish, attempt 1

Checked on macOS before the one push; the outputs are under `target/publish-110/`.

- `git fetch origin`, then `git merge origin/main`: main is still `74ca573`, already merged in `4408a04`, so there was nothing to merge.
- `scripts/check.sh`: exit 0, 851 Rust tests passed and none failed, among them 76 of `state_runs`, 43 of `skeleton` and 12 unit tests of `pero-state`.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0.
- `cargo build --workspace --locked`: exit 0.
- Frozen acceptance tests: `git diff --exit-code 9694bbe HEAD -- tests/acceptance/tests/state_runs/` prints nothing. Against main the branch changes `tests/acceptance/Cargo.toml`, by the one added line `pero-state = { workspace = true }`, and adds the 11 files of `tests/acceptance/tests/state_runs/`, and nothing else under `tests/acceptance/`.
- The code of this task has not run on Linux yet: the check of the pull request is its first run there.

### Leftover

- `target/publish-110/` in the task worktree, under the ignored `target/` folder: the outputs of the commands. It goes with `cargo clean` or with the worktree. No `rm` was run.
