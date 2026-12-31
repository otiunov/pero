# 117-state-probe-files: notes

## Design 1

Written: `spec.md`, `test-cases.md`, and the section `## 117-state-probe-files` of `docs/open-questions.md` (CA1 to CA10, of which CA1 to CA4 carry a point for the person).

What the design found before it decided:

- The traits of the state store live in `pero-state`, not in `pero-contracts`, and the new trait uses only contract types that exist. No contract change is needed and none is proposed.
- `pero prune` neither looks at nor removes an entry at the top of the data root other than `runs`, `active` and its own `daemon.log` (113, PN5; 230, ON6 and L2). So the new folder `commands` is invisible to it, and its size rule does not count it. No task of `pero-ops` is proposed.
- The wrapper needs a run id, a step key and an attempt for every command, and writes two files under the names it is given, each through a temporary name `.` + name + `.tmp` in the same folder (120, 124). So the id of a place is a `RunId`, and a place can hold four names.
- The private function that reads a step log takes a path (`src/file/logs.rs`, `read`), so the log of a place is read by the reader of 112 with a change of visibility alone.
- The specification of 230 names the task of the file that marks a data root `117-state-root-marker`. On the board that task is 118; 117 is this task. The specification says so in its section 1.

### The prototype

Not product code. `target/design1-117/proto.rs` in the worktree, which git ignores: one file that uses only the standard library, built with `rustc` 1.101.0. It makes its entries below one new folder and removes only what it made there, as the operation it measures. Run once on macOS (APFS) and once in a container on Linux, there on tmpfs, on ext4 and on overlayfs, as an ordinary user. The output of the macOS run:

```
1 mode: wide 755, private 700
2 folder at a folder: Err(AlreadyExists, os Some(17))
2 folder at a file: Err(AlreadyExists, os Some(17))
2 folder at a link to a folder: Err(AlreadyExists, os Some(17)), still link
2 folder at a link to nothing: Err(AlreadyExists, os Some(17)), still link, target nothing(NotFound)
3 rename onto free: Ok; from nothing(NotFound), to folder
3 rename onto an empty folder: Ok; from nothing(NotFound), to folder
3 rename onto a folder with a file: Err(DirectoryNotEmpty, os Some(66)); from folder, to folder
3 rename onto a file: Err(NotADirectory, os Some(20)); from folder, to file(1)
3 rename onto a link to a folder: Err(NotADirectory, os Some(20)); from folder, to link
3 rename onto a link to nothing: Err(NotADirectory, os Some(20)); from folder, to link
4 remove a tree with links: Ok; tree nothing(NotFound), out/keep.txt file(4)
5 remove a tree at a link: Ok; name nothing(NotFound), out folder, out/keep.txt file(4)
6 rename with a held file: Ok
6 write through the handle after the rename: Ok
6 a new file at the old path: Err(NotFound, os Some(2))
6 remove the parked tree: Ok
6 write through the handle after the removal: Ok
6 size through the handle: 15
6 rename of a file to the old path: Err(NotFound, os Some(2))
6 place nothing(NotFound), parked nothing(NotFound)
7 rename of a link: Ok; from nothing(NotFound), to link, out folder
8 folder below a link: Ok; out/made folder
```

The three Linux runs gave the same lines, with two differences that no statement rests on: the wide folder has the bits 775, and the number of the system for `DirectoryNotEmpty` is 39.

### Not run

- No product code was written and no test of the product was run: no `cargo build`, no `cargo test`, no `scripts/check.sh`.
- No wrapper was started. The acceptance cases 44 and 45, which start one, rest on the specifications of 120 to 124 and on reading the public interface of `pero-wrapper` and the harness (`tests/acceptance/src/wrapper.rs`).
- The row “while the wrapper runs” of section 9 of the specification was measured with a plain file handle in the prototype (point 6), not with a wrapper.
- The expected answers of the log cases (21 to 26) rest on reading `src/file/logs.rs`, `LogBudget::take` and `LogHeader::decode`; each of those cases also compares with the answer of `LogStore::read_log` for the same bytes.

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` (design review 1: approved) before any code of the task exists. The branch was first brought up to main `666bd27` by the merge commit `14cbdaf`.

The target `state_commands` does not compile until the developer adds the interface of section 5 to `pero-state`, so `scripts/check.sh` is red on the branch until then. That is expected.

### Files

All new, in `tests/acceptance/tests/state_commands/`; no other file under `tests/acceptance/` changed, the harness and `tests/acceptance/Cargo.toml` included (the neighbours `state_prune`, `state_logs` and `state_runs` have no manifest line either: Cargo finds the folder).

- `main.rs`: the rules of the target (RT1 to RT6) and the modules.
- `support.rs`: the support code of this target alone.
- `interface.rs`, `creating.rs`, `result.rs`, `logs.rs`, `removing.rs`, `sweeping.rs`, `wrapper.rs`, `neighbours.rs`: the tests.

66 tests for the 42 cases of kind A. A case that the test cases divide into several tests has one test for each part, with the letter of the part in its name.

### Tests by case

| Case | File | Tests |
| --- | --- | --- |
| 1 | `interface.rs` | `case_01_the_names_the_fields_the_ten_variants_and_the_texts` |
| 2 | `interface.rs` | `case_02_the_five_methods_through_the_bound_in_a_local_task_and_at_the_first_poll` |
| 3 | `interface.rs` | `case_03_a_without_a_data_root_a_sweep_answers_zeros_and_nothing_is_made`, `case_03_b_with_an_empty_data_root_a_sweep_answers_zeros_and_the_root_stays_empty` |
| 4 | `creating.rs` | `case_04_the_first_place_makes_the_root_and_commands_and_answers_the_three_paths` |
| 5 | `creating.rs` | `case_05_commands_and_the_place_are_private_and_the_root_has_the_mode_of_the_system` |
| 6 | `creating.rs` | `case_06_a_folder_commands_that_exists_keeps_its_mode` |
| 7 | `creating.rs` | `case_07_one_place_for_each_id_and_an_id_that_is_taken_is_refused` |
| 8 | `creating.rs` | `case_08_a_a_folder_at_the_name_of_the_place_is_id_taken`, `case_08_b_a_regular_file_at_the_name_of_the_place_is_id_taken`, `case_08_c_a_link_to_a_folder_at_the_name_of_the_place_is_id_taken_and_not_followed`, `case_08_d_a_link_to_nothing_at_the_name_of_the_place_is_id_taken_and_nothing_is_made` |
| 9 | `creating.rs` | `case_09_a_a_regular_file_at_commands_is_not_a_folder`, `case_09_b_a_link_to_a_folder_at_commands_is_not_a_folder_and_no_place_is_made_behind_it`, `case_09_c_a_link_to_nothing_at_commands_is_not_a_folder_and_nothing_is_made` |
| 10 | `creating.rs` | `case_10_a_a_data_root_behind_a_link_keeps_the_text_it_was_given`, `case_10_b_slashes_at_the_end_of_the_data_root_are_not_in_the_paths` |
| 11 | `creating.rs` | `case_11_a_an_id_is_free_again_after_its_place_was_removed`, `case_11_b_an_id_is_free_once_the_file_at_its_name_is_gone` |
| 12 | `creating.rs` | `case_12_no_method_touches_another_entry_of_the_data_root` |
| 14 | `result.rs` | `case_14_no_result_then_only_the_temporary_name_then_the_result` |
| 15 | `result.rs` | `case_15_a_one_brace_is_no_document`, `case_15_b_a_result_of_a_newer_format_is_no_document` |
| 16 | `result.rs` | `case_16_a_a_result_that_names_another_command_is_misplaced`, `case_16_b_the_step_key_and_the_attempt_of_a_result_are_not_compared` |
| 17 | `result.rs` | `case_17_a_a_folder_at_the_name_of_the_result_is_not_a_file`, `case_17_b_a_link_to_a_result_is_not_a_file_and_is_not_read`, `case_17_c_a_link_to_nothing_is_not_a_file` |
| 18 | `result.rs` | `case_18_a_link_at_the_name_of_an_owned_place_is_never_followed` |
| 19 | `result.rs` | `case_19_a_link_at_commands_is_never_followed_by_any_method` |
| 20 | `result.rs` | `case_20_a_a_place_that_was_removed_by_hand_reads_as_nothing_and_stays_owned_until_removed`, `case_20_b_without_commands_the_calls_answer_the_same_and_do_not_make_it_again` |
| 21 | `logs.rs` | `case_21_the_log_of_a_place_is_read_as_the_log_of_an_attempt_that_has_ended` |
| 22 | `logs.rs` | `case_22_a_the_limit_and_the_bytes_bound_the_end_of_the_log`, `case_22_b_the_last_five_of_two_thousand_lines` |
| 23 | `logs.rs` | `case_23_a_a_place_without_a_log_has_no_log`, `case_23_b_a_log_without_bytes_is_a_log_without_entries`, `case_23_c_the_temporary_name_of_the_log_is_never_read` |
| 24 | `logs.rs` | `case_24_a_a_folder_at_the_name_of_the_log_is_not_a_file`, `case_24_b_a_link_to_a_log_is_not_a_file_and_is_not_read`, `case_24_c_a_file_without_the_header_is_not_a_log`, `case_24_d_a_header_of_a_newer_format_is_unsupported` |
| 25 | `logs.rs` | `case_25_a_line_that_is_no_entry_is_counted_and_is_no_error` |
| 26 | `logs.rs` | `case_26_on_a_runtime_the_read_of_the_log_is_awaited_and_answers_the_same` |
| 27 | `removing.rs` | `case_27_a_removal_takes_exactly_its_place_and_ends_the_ownership` |
| 28 | `removing.rs` | `case_28_everything_in_the_place_goes_with_it_and_a_link_goes_as_a_link` |
| 29 | `removing.rs` | `case_29_an_empty_place_is_removed_and_commands_stays` |
| 30 | `removing.rs` | `case_30_a_a_parked_folder_of_an_earlier_removal_goes_with_the_place`, `case_30_b_a_place_that_was_parked_already_is_removed_from_its_parked_name` |
| 31 | `removing.rs` | `case_31_a_a_regular_file_at_the_parked_name_stops_the_removal_before_the_place`, `case_31_b_a_link_at_the_parked_name_is_never_followed_and_never_removed` |
| 32 | `removing.rs` | `case_32_a_a_place_that_the_value_did_not_make_is_not_its_own`, `case_32_b_a_second_value_does_not_own_the_place_of_the_first` |
| 33 | `removing.rs` | `case_33_a_rename_that_is_refused_leaves_the_place_and_the_removal_can_be_made_again` |
| 36 | `sweeping.rs` | `case_36_the_sweep_of_a_new_value_removes_what_an_earlier_value_left` |
| 37 | `sweeping.rs` | `case_37_a_sweep_leaves_the_places_of_its_own_value_and_removes_the_others` |
| 38 | `sweeping.rs` | `case_38_what_is_no_place_and_no_parked_folder_is_counted_and_left` |
| 39 | `sweeping.rs` | `case_39_a_leftover_place_goes_with_everything_in_it_and_a_link_goes_as_a_link` |
| 40 | `sweeping.rs` | `case_40_a_without_commands_a_sweep_answers_zeros_and_makes_nothing`, `case_40_b_a_regular_file_at_commands_ends_the_sweep`, `case_40_c_a_link_at_commands_ends_the_sweep_and_is_not_followed` |
| 41 | `sweeping.rs` | `case_41_a_second_sweep_removes_nothing_and_a_swept_id_is_free` |
| 42 | `sweeping.rs` | `case_42_a_removal_that_fails_is_counted_and_the_sweep_goes_on` |
| 44 | `wrapper.rs` | `case_44_a_wrapper_writes_its_result_and_its_log_into_the_place` |
| 45 | `wrapper.rs` | `case_45_a_command_that_fails_leaves_its_exit_code_and_its_standard_error` |
| 46 | `neighbours.rs` | `case_46_the_runs_and_the_places_do_not_see_each_other` |

### The findings of design review 1 that concern the tests

Each was followed as its resolution says.

- Finding 2: the row “while the wrapper runs” of section 9 has no case, and none was invented. A proposal for the designer, not a test: the harness can hold a command behind a file, as the frozen cases of 123 do, so a case could start a wrapper whose command waits for a file, let a second store value sweep, and release the command. What the specification states exactly for that moment is the sweep (`removed` 1, nothing at `DIR(c)` or `PARKED(c)`, `COMMANDS` an empty folder). What the wrapper does afterwards is given as “gives the log up or ends with a failure”, which is no exact expected value, so such a case could assert only that nothing appears at the old path.
- Finding 3 (case 46): `list_active` and `read_run_state` are `RunStore::active_runs` and `RunStore::run_state`. The run list that CN2 names is taken with `HistoryStore::list_runs`, beside the five answers of the case, and compared as its `Debug` text, because `RunPage` has no `PartialEq`.
- Finding 4 (cases 44 and 45): the store is opened over exactly the text of `sandbox.data_root()`, after the check that the folder above it is the folder above `sandbox.apps_root()` of the same sandbox, by path and by canonical path, and that the apps root exists.
- Finding 5 (“Unchanged”): `Tmp::seen` holds `pero_acceptance::tree` of `TMP` and, beside it, a look with `symlink_metadata` at every entry: its kind, its permission bits and the text of a link. “Unchanged” and “exactly X is gone” compare both. The cases 4, 18, 31 and 38 also look at the kind of the entries they name.
- Finding 6: the cases 44 and 45 assert no time. In both the wrapper must end with the status 0, also for `exit 3`.
- Finding 7: no test calls `remove_command` in a state that only a second process can make.

### Readings of the specification

Where a case leaves room, the test takes the reading below. None changes an expected value of `test-cases.md`.

- Case 1 also checks that `Document`, `Park` and `RemoveFolder` keep their cause (`source()` is `Some`), as section 5 marks them, and that `CommandFiles` is `Debug + Clone + PartialEq + Eq` and `CommandSweep` is `Debug`.
- Case 2: the call of `all` with a `FileStore` “through `ready`” is made on a thread that no runtime has entered (`support::outside_runtime`), because `command_log` is ready at its first poll only outside a runtime (CT2). The task and the four in-place methods run on the runtime of the test.
- Case 15 compares the variant of the `ReadError` too: `Invalid` for the one brace, `Unsupported` for the raised format (CR1, step 6). The raised format is made by replacing the member `"format": N` in the text of `RES(c(0))`; the test fails when the text has no such member.
- Case 33 first tries to write a file into the folder with the bits `0o500` and fails, with a message, when the write succeeds: there the case cannot run. A guard gives every folder with the bits `0o500` below `TMP` the bits `0o700` back when the test ends, also when it fails.
- Case 38: `OUT/place` is made for `c(5)`, the id whose name the link has.
- Cases 28 and 39: the entries are `.result.json.tmp`, `.output.log.tmp`, `sub/deep.txt`, `big.bin` (1 048 576 bytes), and the links `to-folder`, `to-file` and `to-nothing`.
- Case 45 is “as case 44”: it checks every field that case 44 names, with the exit code 3 and the stream `Err`.
- Case 46 first checks its start: `active_runs` is `r(1)` alone, `r(0)` has the status `Success`, and `old_runs` lists both runs. Without that the comparison of the answers could hold for empty answers. “Neither changes a path below `ROOT/runs`, `ROOT/active` or `ROOT/workflows`” is checked as: nothing in `TMP` outside `data/commands` changes.
- `twin` makes its run with the status `Success`, as `full` of the test cases of 113 does.
- The store value of the model below is a wrapper around the real `FileStore`, so the tests call the methods of the other traits in method syntax (`store.active_runs()`), which works for the product as well.

Nothing in the specification could not be tested as written, and no expected value was found wrong.

### How the tests were verified

There is no implementation, so the target was run against a throwaway model of the interface, written from sections 5 to 8 of the specification alone, in a scratch copy of the merged tree (`target/acc-117/ws`, from `git archive` of `14cbdaf`). The model is a package `standin-state` of the scratch copy that re-exports the real `pero-state` and wraps its `FileStore` with the ownership set; no file below `crates/` was read or changed for it, in the worktree or in the copy, and the crate `pero` of the copy is unchanged. `command_log` of the model answers through the real `LogStore::read_log` over the same bytes in a data root of its own.

- `cargo test -p pero-acceptance --test ops_wire_prune case_67` alone, first, in the unchanged scratch copy: 1 passed.
- macOS (APFS): `cargo test -p pero-acceptance --test state_commands` against the model: 66 passed. The test program again three times in a row and then four copies at the same time: 66 passed in each of the seven runs.
- `cargo fmt --all -- --check` in the worktree: clean. `cargo clippy -p pero-acceptance --test state_commands -- -D warnings` in the scratch copy, with the `clippy.toml` of the repository: clean.
- Linux, one container (`ubuntu:26.04`, as the ordinary user `pero`, built into `/tgt/acc` of the volume `pero-linux-target-117`): the test program twice in each of ext4 (`/e/acc-117`), tmpfs (`/t`) and overlayfs (`/tmp`): 66 passed in each of the six runs, no line `did not run`. Two faults of the model on ext4 failed the same tests as on macOS (`mode_place_default`: 5 and 6; `remove_no_parking`: 30 a, 30 b, 31 a, 31 b, 33, 42). `/tgt/acc` holds 2.0 GB.
- The cases 44 and 45 ran with the built binary and a real wrapper in every run, on macOS and on Linux.

### Faults of the model

83 faults, switched on one at a time by an environment variable that only the model reads; the whole target ran once for each on macOS. 81 fail at least one test, and every one of the 66 tests fails under at least one fault. A case number stands for all its tests unless a letter names the part.

| Fault | Failing cases |
| --- | --- |
| `commands` made with the mode of the system | 5 |
| A place made with the mode of the system | 5, 6 |
| The mode of an existing `commands` set to `0o700` | 6, 8 |
| `ROOT` made private | 5, 12 |
| A place made with the folders above it (`create_dir_all`) | 5, 6, 8, 11 b, 32 b |
| A link at `commands` followed by `create_command` | 9 b, 19 |
| No folder at `commands`: answered as `Storage` | 9, 19 |
| No folder at `commands`: replaced by a folder | 9, 19 |
| `IdTaken` answered as `Storage` | 8, 11 b, 32 b |
| `IdTaken` with the path of `commands` | 8, 11 b, 32 b |
| The value owns the id after `IdTaken` | 8, 11 b |
| The value does not own the id after `Ok` | 40 of the 66 tests |
| A file written into the new place | 4, 7, 11, 18, 41, 44, 45 |
| `result_file` with another name | 25 tests, 4 and 10 b among them |
| `dir` built from the text as given, two slashes | 26 tests, 4, 10 a and 10 b among them |
| `create_command` makes `ROOT/runs` | 4, 36 |
| `command_result` without the ownership check | 3, 8, 32 |
| `command_result` follows a link at `commands` | 19 |
| `command_result` follows a link at the place | 18 |
| `command_result` follows a link at the result | 17 b, 17 c |
| `command_result` makes `commands` | 20 b |
| A missing result is an error | 2, 14 |
| The temporary name of the result is read | 14 |
| No regular file at the result is `Ok(None)` | 17 |
| A document that cannot be read is `Ok(None)` | 15 |
| A newer format is `Ok(None)` | 15 b |
| No `Misplaced` | 16 a |
| `Misplaced` with the wrong `found` | 16 a |
| The step key and the attempt are compared | 16 b |
| `command_log` without the ownership check | 3, 32 |
| `command_log` follows a link at `commands` | 19 |
| `command_log` follows a link at the place | 18 |
| `command_log` follows a link at the log | 24 b |
| A missing log is an empty log | 2, 20, 23 a, 23 c, 36 |
| The temporary name of the log is read | 23 c |
| No regular file at the log is `NoLog` | 24 a, 24 b |
| No header is `NoLog` | 24 c |
| A newer header is `NotALog` | 24 d |
| The limit is ignored | 22 |
| `max_bytes` is ignored | 22 a |
| The first entries and not the last | 22 |
| `ended` is `false` | 21, 22, 23 b, 25, 26, 44, 45 |
| `damaged` is dropped | 25 |
| `remove_command` without the ownership check | 3, 20, 27, 32, 36 |
| `remove_command` follows a link at `commands` | 19 |
| `remove_command` follows a link at the place | 18 |
| `remove_command` removes what is no folder at the place | 18 |
| No `commands`: an error | 20 b |
| No place: an error | 20 a, 30 b, 36 |
| The parked name without the dot | 30, 31, 33, 42 |
| The place removed without parking | 30, 31, 33, 42 |
| The parked folder left after the rename | 16 tests, 27, 28, 29 and 37 among them |
| A parked folder that exists is ignored | 30, 31, 42 |
| A file at the parked name is removed | 31, 42 |
| A link at the parked name is followed | 31 b |
| The removal empties what a link in the place leads to | 28, 39 |
| A failed rename answered as `Storage` | 33 |
| `Park` with `from` and `to` exchanged | 33 |
| A failed removal ends the ownership | 31, 33 |
| A removal does not end the ownership | 11 a, 20 a, 27, 36 |
| An empty `commands` is removed with the place | 12, 20 a, 28, 29, 30, 31, 44, 45 |
| `remove_command` always answers `true` | 20 a, 36 |
| `remove_command` always answers `false` | 14 tests, 27, 28 and 29 among them |
| The sweep follows a link at `commands` | 19, 40 c |
| No folder at `commands`: a sweep of zeros | 19, 40 b, 40 c |
| The sweep makes `commands` | 3, 40 a |
| The sweep follows the links it lists | 18, 38 |
| The sweep removes a foreign file | 38 |
| The sweep takes a name by its shape, not as a `RunId` | 38 |
| The sweep removes an owned place | 37, 46 |
| The sweep leaves a parked folder | 37, 46 |
| `in_use` is not counted | 37, 46 |
| `foreign` is not counted | 18, 38, 42 |
| `removed` is always 0 | 36, 37, 39, 41, 42, 46 |
| No `first_failure` | 42 |
| The sweep stops at the first failure | 42 |
| The sweep ends the ownership | 12, 37 |
| The text of `NotOwned` changed | 1 |
| The text of `Park` changed | 1 |
| The text of `Log` wrapped | 1 |
| `Document` without its cause | 1 |

Two faults that no acceptance case catches, both as the test cases say:

- `create_command` for an id that the value owns answers `IdTaken` only because the folder exists (step 1 of CC1 left out). It shows only when the place of an owned id was removed by hand, which is unit case 48.
- The sweep leaves the parked folder of an id that the value owns and counts it in `in_use` (CS2, “whoever owns its id”). No case of any kind has a parked folder of an owned id in a sweep; a parked folder beside an owned place exists only inside `remove_command`, or after its failure (unit case 34, without a sweep).

Also outside what an acceptance test can see: whether `command_log` hands its file operations to a blocking thread on a runtime (reading case 55), and the counts and the order of the file operations (unit cases 13, 34, 43, 48 to 50).

### What did not run

- The target against the product: there is none yet.
- `scripts/check.sh` on the branch: its build fails on the new target until the interface exists.
- `cargo clippy --workspace --all-targets` in the scratch copy: with the model in place of `pero-state` the other targets of the acceptance crate do not all compile, so the linter ran on the new target alone.
- The faults on Linux, but for the two named above.
- No test ran as root, and no `pero` binary was started by hand.

## Leftovers

### Acceptance tests (step 2a)

Nothing in the source tree. What this session made and did not remove, because no session of the loop runs `rm`:

- `target/acc-117/` in the worktree, which git ignores: `src.tar` and `ws/` (the scratch copy of `14cbdaf` with the model in `ws/standin/`, a changed `ws/Cargo.toml` and `ws/tests/acceptance/Cargo.toml`, and a link `ws/tests/acceptance/tests/state_commands` to the target in the worktree; its build output was removed with `cargo clean`), the scripts `reps.sh`, `faults.sh`, `faults2.sh`, `lin.sh` and `docker.sh`, `out/` with the output of every run, and `lin/run.log`. It goes with the worktree.
- In the Docker volume `pero-linux-target-117`: the folder `/tgt/acc`, 2.0 GB, the Linux build of the scratch copy, with the outputs of the runs in `/tgt/acc/out-117`.
- In the Docker volume `pero-linux-ext4`: the empty folder `acc-117/`.
- The container `pero-linux-acc-117-1` was started with `--rm` and is gone.

### Design 1

Nothing in the source tree. What this session made and did not remove, because no session of the loop runs `rm`:

- `target/design1-117/` in the worktree `/Users/otiun/Projects/20k_experiment/pero/.worktrees/117-state-probe-files`: `proto.rs`, `proto-mac`, `linux.sh`, `out-mac.txt`, `out-linux.txt`, `rustc-mac.txt`, `docker-volumes.txt`, and `run-mac/` with what the prototype left of its entries. It goes with the worktree.
- The Docker volume `pero-linux-target-117`, made by this session: it holds `/tgt/design1-117/proto`, the Linux build of the prototype.
- In the Docker volume `pero-linux-ext4`: the folder `design1-117/`, with one folder `run-<number>` that the prototype left.
- The container `pero-linux-design1-117-a` was started with `--rm` and is gone.
