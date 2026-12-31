# 155-api-stub-reload: notes

## Design 1

Written: `spec.md`, `test-cases.md`, and the section `155-api-stub-reload` of `docs/open-questions.md` (A1 to A9, the proposed contracts task and what was not verified). No product code and no test.

### What was read

- 016: the contract of `daemon_reload`, the rules B21, B25 to B29, B31, B32 and B38 to B41 as 023 words them, the row of the command in its table, and the kind B cases 174 to 204 with their setting.
- 023: the kind B cases 205 to 221 with their setting, its notes for 155 and its design review 1 (findings 1 and 4, and the four cases that are each the only catcher of one fault).
- 150 (the split and its section 11), 154, 156, 151 and 158: the statements of the stub, what a later task may change, and their notes for 155.
- 131, its note for 221 and 222, for a record without a `source_file`.
- The code of `crates/pero-api/src/stub/`, the unit test of the source search in `crates/pero-api/src/tests/stub.rs`, the helpers of the acceptance target `api_stub_apply`, `pero_access::admit` with its access map, and the reload types of `pero-contracts`.

### The prototype

A scratch crate under `target/design1-155/proto/`, outside the workspace and not committed. It holds a model of B38 to B41 over the seed that the specification describes, the seed checks of SC2, and the cases as data. Layer 1 is `pero_workflow::check_bytes`; the rest of layer 2 is `workflow_check` of the stub of main, called in the process. It never starts the binary `pero`.

What it showed, in its last run (`target/design1-155/run-5.txt`: 57 cases, 0 problems):

- Every expected entry and every expected record of the 48 owed kind B cases and of the rows 52 to 57 equals what the model gives.
- For every row: the second reload, by `carol` at `T2`, answers exactly the `rejected` entries of the first and changes nothing; and an answer without a `rejected` entry goes with a folder and workflows that agree one to one. The rows without a `rejected` entry are those that `test-cases.md` lists in its cases 58 to 60.
- The ends of the kind B cases 196, 204, 217 and 218 are the starts that later cases name (S3, S4, S2, S2), and the end of case 215 is the start of row 52.
- The seed of every row passes the checks of SC2. The refusals and the accepted folders of the cases 76 to 80 give the variants that the cases name (`probe.txt`).
- The texts `N2`, `N3`, `N4`, `NP`, `R1`, `R2`, `E1` and `W(n)` pass layer 1 and `X` fails it; their sizes and hashes are in `texts.md` and `extra.txt`. In a space that lacks `NIGHTLY_BUCKET` or `REPORT_KEY` the stub of main gives the texts that name it one finding of the layer `environment`, and `N3` without a source root one finding for its working directory.
- `size_of::<SeedError>()` is 112 on main; `decode_request::<DaemonReloadRequest>` reads no body, `{}` and `{"space":null}` as a request without a space and refuses the other bodies of case 65 that were tried (`{"space":7}` and `{"spaces":"team"}` were not tried; the case compares with `decode_request` in the test, so it holds either way); the stub of main answers `daemon_reload` with `unavailable`; and `DaemonReloadResponse::new` puts `team` before `team-eu` and `…/portal` before `…/portal-eu/…` before `…/portal/…`.
- The reloads of the cases 67 to 70, 82 and 83 (`extra.txt`).

One correction came out of writing the cases, not out of a run: check 4 of SC2 counts only the names that follow the folder of the space. As first written, the path `/srv/pero/x.yaml` in a folder `/srv/pero` would have passed for a workflow file with the root `/srv`, above the folder. The specification, the model and case 78 hold the corrected rule.

### What was run, and what was not

- Run: five builds and five runs of the prototype, each with a time limit and its output in a file under `target/design1-155/`. Searches with `grep` over the frozen acceptance tests, whose results are in `spec.md`, section 10.
- Not run: `scripts/check.sh`, a build or a test of the workspace, anything on Linux, Docker, and the binary `pero` in any form. The task writes two documents; nothing of the product changed.
- Not verified by a run: the cases of the callers, 61 to 65. They follow 140, the code of `pero_access::admit` and the frozen cases of 156; the stub of main does not serve the command, so there was nothing to run them against.
- The task branch is one commit behind `origin/main`. The design did not update it; nothing that it read is known to have changed.

### For the design reviewer

- The seed states folders and never what the two layers say (`spec.md`, D1). This departs from the sketch in the split of 150, on purpose.
- Three seed rules go beyond the words of 016 and 023, and each is an assumption: no path at or below an unreadable path (A3), no folder `/` (A2), and no record without an absolute `source_file` next to a stated folder (A4, for the person).
- The default for a folder that is not stated (RL4, A5) is the one promise of this task to later tasks; acceptance cases 66 and 74 hold its form only.
- The table of `test-cases.md` was generated by the prototype (`rows.md`) and pasted in without a change by hand.

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` as design review 1 approved them, before development and without reading any code of the task. The branch was first updated with `origin/main` (040a26c), a clean merge.

### Files

All new, in one new test target, `tests/acceptance/tests/api_stub_reload/` (4 178 lines). No other file under `tests/acceptance/` changed: not `tests/acceptance/src/`, not `tests/acceptance/Cargo.toml`, not `Cargo.lock`, and no file of another target.

| File | What it holds |
| --- | --- |
| `main.rs` | The module list, and the rules of the target (F1 to F4, time, what a test never does) |
| `values.rs` | The texts `N2`, `N3`, `N4`, `NP`, `R1`, `R2`, `E1`, `X` and `W(n)` of `test-cases.md`, byte for byte |
| `support.rs` | The conventions: users, paths, times, `rec`, `FU`, `FS`, `start`, the calls, the expected errors, `form` |
| `expect.rs` | An expected entry and its comparison (`assert_files`), the words `kept`, `gone`, `moved`, `new` (`assert_words`), the form of the entry of an unstated folder |
| `seeds.rs` | The starts S1 to S9, `ROW`, `ACCESS` and the other seeds; a folder as a plan that is built forward or backward |
| `table.rs` | The table of the rows 1 to 57 and the runner of the six steps of a row |
| `rows.rs` | Cases 1 to 57, one test for a row |
| `more.rs` | Cases 58 to 60: the three more actions over the rows |
| `callers.rs` | Cases 61 to 65 |
| `folders.rs` | Cases 66 to 71 |
| `value.rs` | Cases 72 to 74 |
| `seed.rs` | Cases 75 to 82 |
| `socket.rs` | Case 83 |

### Tests

83 tests, one for every case of kind A, and none for another case. Each test name starts with `case_NN`, and a test of an owed case has `owed_KKK` after it. A row that fails names its row and its kind B case in the message, also when cases 58 to 60 walk it.

| Case | Kind B case | Test |
| --- | --- | --- |
| 1 | 174 | `rows::case_01_owed_174_an_unchanged_file_has_no_entry` |
| 2 | 175 | `rows::case_02_owed_175_a_changed_file_is_accepted_as_the_next_version` |
| 3 | 176 | `rows::case_03_owed_176_a_changed_file_that_fails_layer_2_is_rejected_and_changes_nothing` |
| 4 | 177 | `rows::case_04_owed_177_a_file_that_fails_layer_1_keeps_the_workflow_of_its_record` |
| 5 | 178 | `rows::case_05_owed_178_a_workflow_whose_file_is_gone_is_removed` |
| 6 | 179 | `rows::case_06_owed_179_two_files_of_one_source_that_name_one_workflow_are_both_rejected` |
| 7 | 180 | `rows::case_07_owed_180_the_file_of_the_record_has_no_priority_over_a_second_file` |
| 8 | 181 | `rows::case_08_owed_181_three_files_of_a_new_name_each_list_the_other_two_and_get_no_other_check` |
| 9 | 182 | `rows::case_09_owed_182_a_broken_file_names_no_workflow_and_is_no_second_file` |
| 10 | 183 | `rows::case_10_owed_183_a_renamed_file_keeps_its_version_and_the_record_follows_it` |
| 11 | 184 | `rows::case_11_owed_184_a_file_moved_to_another_source_keeps_its_version` |
| 12 | 185 | `rows::case_12_owed_185_a_moved_file_that_fails_layer_2_is_rejected_and_the_record_stays` |
| 13 | 186 | `rows::case_13_owed_186_another_file_with_other_bytes_is_the_next_version_and_nothing_is_removed` |
| 14 | 187 | `rows::case_14_owed_187_a_rejected_file_that_names_the_workflow_keeps_it` |
| 15 | 188 | `rows::case_15_owed_188_a_file_moved_and_broken_in_one_change_loses_its_workflow` |
| 16 | 189 | `rows::case_16_owed_189_two_files_name_a_workflow_whose_file_is_gone` |
| 17 | 190 | `rows::case_17_owed_190_a_changed_name_is_accepted_and_then_removed_under_one_path` |
| 18 | 191 | `rows::case_18_owed_191_a_changed_name_that_fails_layer_2_keeps_the_old_workflow` |
| 19 | 192 | `rows::case_19_owed_192_the_entry_of_a_broken_file_has_no_workflow_when_the_record_left_it` |
| 20 | 193 | `rows::case_20_owed_193_a_file_that_takes_the_name_of_another_workflow_is_rejected_with_it` |
| 21 | 194 | `rows::case_21_owed_194_two_files_that_changed_places_have_no_entry` |
| 22 | 195 | `rows::case_22_owed_195_the_one_entry_of_a_path_is_the_removed_one` |
| 23 | 196 | `rows::case_23_owed_196_a_kept_workflow_and_a_new_one_name_one_path` |
| 24 | 197 | `rows::case_24_owed_197_a_broken_file_that_two_records_name_has_no_workflow` |
| 25 | 198 | `rows::case_25_owed_198_two_workflows_of_one_path_are_removed_in_the_order_of_their_names` |
| 26 | 199 | `rows::case_26_owed_199_the_unchanged_file_keeps_its_workflow_and_the_other_is_removed` |
| 27 | 200 | `rows::case_27_owed_200_a_new_file_is_accepted_as_version_1` |
| 28 | 201 | `rows::case_28_owed_201_a_new_file_that_fails_layer_2_is_rejected_without_a_version` |
| 29 | 203 | `rows::case_29_owed_203_a_name_is_unique_within_one_space_only` |
| 30 | 204 (a) | `rows::case_30_owed_204_a_record_follows_its_file_to_the_path_of_a_kept_workflow` |
| 31 | 204 (b) | `rows::case_31_owed_204_a_broken_file_after_that_has_no_workflow` |
| 32 | 204 (c) | `rows::case_32_owed_204_the_unchanged_file_after_that_removes_the_kept_workflow` |
| 33 | 205 | `rows::case_33_owed_205_an_unreadable_file_of_a_record_keeps_its_workflow` |
| 34 | 206 | `rows::case_34_owed_206_an_unreadable_path_names_no_workflow` |
| 35 | 207 | `rows::case_35_owed_207_a_rejected_file_and_an_unreadable_path_both_carry_the_workflow` |
| 36 | 208 | `rows::case_36_owed_208_an_unreadable_path_beside_a_gone_file_keeps_nothing` |
| 37 | 209 | `rows::case_37_owed_209_an_unreadable_path_does_not_keep_a_file_beside_it_from_being_accepted` |
| 38 | 210 | `rows::case_38_owed_210_an_unreadable_path_that_two_records_name_has_no_workflow` |
| 39 | 211 | `rows::case_39_owed_211_an_unreadable_folder_keeps_the_workflow_read_from_below_it` |
| 40 | 212 | `rows::case_40_owed_212_an_unreadable_folder_is_listed_when_nothing_was_read_from_it` |
| 41 | 213 | `rows::case_41_owed_213_an_unreadable_folder_keeps_nothing_that_lies_elsewhere` |
| 42 | 214 | `rows::case_42_owed_214_a_path_that_only_starts_with_the_text_of_an_unreadable_root_is_not_below_it` |
| 43 | 215 | `rows::case_43_owed_215_a_file_elsewhere_is_accepted_for_a_workflow_of_an_unreadable_folder` |
| 44 | 216 | `rows::case_44_owed_216_a_record_follows_its_bytes_out_of_an_unreadable_folder` |
| 45 | 217, first | `rows::case_45_owed_217_one_unreadable_folder_keeps_every_workflow_read_from_below_it` |
| 46 | 217, second | `rows::case_46_owed_217_what_went_from_the_folder_is_removed_when_it_can_be_read_again` |
| 47 | 218, start 1 | `rows::case_47_owed_218_a_space_that_cannot_be_read_has_one_entry_and_keeps_its_workflows` |
| 48 | 218, start 2 | `rows::case_48_owed_218_an_empty_space_that_cannot_be_read_has_the_same_entry` |
| 49 | 218, start 3 | `rows::case_49_owed_218_a_record_outside_the_folder_is_kept_when_the_space_cannot_be_read` |
| 50 | 219 | `rows::case_50_owed_219_a_space_that_can_be_read_again_is_reloaded_as_if_nothing_had_been` |
| 51 | 220 | `rows::case_51_owed_220_a_space_that_cannot_be_read_does_not_keep_another_from_being_reloaded` |
| 52 | – | `rows::case_52_a_file_in_a_folder_that_can_be_read_again_makes_both_files_of_the_name_rejected` |
| 53 | – | `rows::case_53_both_orders_of_a_text_and_a_longer_text_that_starts_with_it_in_one_answer` |
| 54 | – | `rows::case_54_an_unchanged_file_is_not_checked_again_when_the_space_lacks_a_name_of_it` |
| 55 | – | `rows::case_55_a_record_with_the_same_file_and_another_root_follows_the_file` |
| 56 | – | `rows::case_56_a_record_with_another_root_stays_when_the_rest_of_layer_2_finds_something` |
| 57 | – | `rows::case_57_a_root_that_is_the_folder_of_the_space_itself` |
| 58 | 202 | `more::case_58_owed_202_the_opposite_order_a_second_reload_and_one_to_one_for_the_rows_of_016` |
| 59 | 221 | `more::case_59_owed_221_the_opposite_order_a_second_reload_and_one_to_one_for_the_rows_of_023` |
| 60 | – | `more::case_60_the_opposite_order_a_second_reload_and_one_to_one_for_the_other_rows` |
| 61 | – | `callers::case_61_a_caller_that_the_seed_does_not_have_is_unauthenticated_whatever_it_asks` |
| 62 | – | `callers::case_62_the_space_and_the_level_are_decided_before_anything_is_read` |
| 63 | – | `callers::case_63_an_api_managed_space_is_neither_read_nor_changed` |
| 64 | – | `callers::case_64_a_reload_is_about_the_spaces_of_its_caller_and_records_the_caller_and_the_time` |
| 65 | – | `callers::case_65_a_body_that_is_no_request_is_refused_and_three_bodies_read_as_one_request` |
| 66 | – | `folders::case_66_a_folder_managed_space_without_a_stated_folder_is_a_space_that_cannot_be_read` |
| 67 | – | `folders::case_67_a_folder_that_cannot_be_read_is_one_entry_and_nothing_of_it_is_looked_at` |
| 68 | – | `folders::case_68_a_file_of_any_bytes_is_accepted_by_the_seed_and_rejected_by_layer_1` |
| 69 | – | `folders::case_69_the_entry_of_a_file_stands_before_25_removed_entries_in_the_order_of_their_workflows` |
| 70 | – | `folders::case_70_a_reload_runs_two_layers_and_looks_at_no_probe` |
| 71 | – | `folders::case_71_a_folder_changes_no_answer_of_the_fourteen_other_commands` |
| 72 | – | `value::case_72_two_folders_are_equal_exactly_when_they_state_the_same` |
| 73 | – | `value::case_73_a_seed_and_a_snapshot_hold_the_folder_of_a_space` |
| 74 | – | `value::case_74_set_folder_puts_a_folder_in_place_and_runs_no_reload` |
| 75 | – | `seed::case_75_a_folder_for_a_space_that_is_not_managed_through_its_folder_is_refused` |
| 76 | – | `seed::case_76_the_path_of_a_folder_is_an_absolute_path_of_names_without_a_slash_at_its_end` |
| 77 | – | `seed::case_77_every_path_of_a_folder_is_the_folder_followed_by_names` |
| 78 | – | `seed::case_78_a_file_lies_in_the_pero_folder_of_a_source` |
| 79 | – | `seed::case_79_an_unreadable_path_and_a_folder_that_cannot_be_read_have_a_finding` |
| 80 | – | `seed::case_80_no_path_lies_below_an_unreadable_path` |
| 81 | – | `seed::case_81_a_record_of_a_space_with_a_folder_has_an_absolute_source_file` |
| 82 | – | `seed::case_82_the_steps_of_154_come_first_and_nothing_else_of_a_folder_is_checked` |
| 83 | – | `socket::case_83_the_reload_is_served_by_the_real_server_and_sees_a_folder_put_in_place` |

The 48 owed cases: 174 to 201, 203, 204 (three rows) and 205 to 220 (217 two rows, 218 three rows) are the rows 1 to 51; 202 is case 58, which walks the 31 rows of 016 and asserts that number; 221 is case 59, which walks the 18 rows of 023; case 60 walks the 8 other rows (29 and 51 to 57). No case of kind A is left out.

### The owed rows against the contract

Each of the rows 1 to 51 was read once more against its kind B case in 016 or 023 while it was written. No row disagrees with its case. Row 34 writes the two paths of its folder in the other order than case 206 does, which is no difference: a folder is a value without an order (FO4), and cases 58 to 60 build every folder in both orders.

The table of `table.rs` was then compared with the table of `test-cases.md` by a script (`target/acc-155/check_table.py`), which writes each markdown row in the words of the Rust table: 57 rows, none differs. The eight texts of `values.rs` were generated from `test-cases.md` by `target/acc-155/gen_values.py`, which checks the sizes and the hashes that the document states.

### How F1 to F4 are kept

- No text of `spec.md`, 5.3 or 5.4 is a literal of the target. An error of a seed is matched by its variant and its members, never by its text.
- A finding `F` is compared with the findings of the report of `workflow_check` of the same stub, taken right before the reload, for the same space, the text of the file and the root of the file; the case also asserts that the report ran the layers `file` and `environment`, that each message has the form, and that one names the variable or the secret that the space lacks. `also(…)` findings are compared by layer and step, and by `form(m, v)` with the name of the workflow and the path of the other file. `L1` is `pero_workflow::check_bytes(bytes).findings()` in the test. `FU` and `FS` are the seeded messages, compared whole.
- The entry of a folder that is not stated (cases 66 and 74) is checked by its form only: `rejected`, an absolute `file` without a `/` at its end, no workflow, no version, at least one finding, each of the layer `file` without a step and with a message of the form.
- After a reload that changed nothing and after an error the whole snapshot is compared with the snapshot before. After a change the state is read through `accepted_workflow`, `workflow_yaml`, `folder_seed`, `workflow_show` and `workflow_list`. No test compares a whole snapshot after a removal, a version after a return, or a paused state after a removal.
- The texts of `pero_access` for a caller, a space and a level (140) and the one text of 154, W5 are compared whole, as the frozen tests of 154 and 156 do.
- Time is a `ManualClock`; cases 1 to 82 poll each future once with a waker that does nothing, so no test can wait. Case 83 uses `Served` and `http_request` of the harness and a `Sandbox` for its socket; it is the only test with a file. No test reads the environment, sleeps, is ignored or is skipped under a condition.

### Where a case left a choice

- **“Unchanged” for one space of a row of two spaces (rows 29 and 51).** `test-cases.md` defines “Unchanged” as “`stub.snapshot()` equals the snapshot that the case took right before the reload”, and in both rows the other space, `team-eu`, gets a new workflow, so the whole snapshot cannot be equal. The tests read it as F4 reads a state after a change: every workflow of the start of `team` is `kept` (its record and its accepted copy as before), `list(bob, team)` names exactly those, and the folder of `team` is as given (step 6). For row 29 the start of `team` is empty, so that is an empty list. A point for the designer; nothing of a contract depends on it.
- **The value of `NIGHTLY_BUCKET` in `team-eu` and in `ACCESS`.** The cases give the value `nightly-exports` for `team` of `ROW` only. The tests use the same value wherever a case says “an own variable `NIGHTLY_BUCKET`” without one. No expectation holds the value.
- **Cases 58 to 60 stop at the first row that fails**, as an assertion does; the message names the row, its kind B case and the order in which its folders were built.
- **Case 72** compares two folders with `==` and `!=` in one direction; the comparison in both directions that was first written is what `clippy::eq_op` refuses.

### The state before the code

- `cargo fmt --all -- --check`: clean (`target/acc-155/logs/fmt-check-2.log`).
- `cargo clippy -p pero-acceptance --test api_stub_reload --locked -- -D warnings`: does not compile, as expected, with 42 errors and no warning (`target/acc-155/logs/clippy-before-2.log`). Every error is a name that this task adds, and there is no other:
  - 6 × `E0432`, unresolved import `pero_api::stub::FolderSeed` (`folders.rs`, `seed.rs`, `seeds.rs`, `socket.rs`, `support.rs`, `value.rs`);
  - 8 × `E0599`, no variant of `pero_api::stub::SeedError`: `NotFolderManaged`, `FolderPath` (twice), `FolderEntry`, `NoWorkflowFile`, `NoFinding`, `BelowUnreadable`, `NoSourceFile`;
  - 15 × `E0599`, no method `folder` of `pero_api::stub::Seed`; 6 × no method `folder_seed` of it; 7 × no method `set_folder` of `pero_api::stub::Stub`.
- The other targets of the acceptance crate were not built or run: no file of theirs changed.

### The stand-in

To check the tests beyond that, the acceptance test author wrote a stand-in of the new interface. It is the author's own, written from the specification alone, never committed, and no product code: a scratch workspace under `target/acc-155/standin/` with two crates.

- `api`, with the library name `pero_api`: its `server` is the real module, and its `stub` wraps the real stub of main through its public interface. It keeps the folders beside the real stub, passes the eighteen other commands on, and computes the reload itself: the caller and the levels from `daemon_status` of the real stub, layer 1 with `pero_workflow::check_bytes`, the rest of layer 2 with `workflow_check` of the real stub, and a changed record by making a new real stub from a changed seed. Its `SeedError` has texts of its own, on purpose not those of 5.3.
- `tests`: builds `tests/acceptance/tests/api_stub_reload/main.rs` in place, by its path, against that crate and the real `pero-acceptance`.

It was built offline with a copy of the lock file of the repository, into `target/acc-155/standin-target/`. What the runs showed:

- All 83 tests pass, in four runs in a row with the same list of names (`standin-run-3.log` to `standin-run-6.log`).
- `cargo clippy … -- -D warnings` on the test target against the stand-in, with the `clippy.toml` of the repository: clean (`standin-clippy-2.log`). Its first run found three lints in the tests, which the state before the code cannot show because the target does not compile there: `unnecessary_to_owned` in `table.rs` and `eq_op` twice in `value.rs`. They were fixed before the freeze.
- Two variations of what is *shown* pass, as F2 asks: other wordings of the finding of step 2 and of the entry of an unstated folder (`alt-texts`), and another folder in the place of `SPACES_ROOT` (`alt-root`). The texts of `SeedError` differ from 5.3 in every run.
- 75 faults were put into the stand-in, one run each, switched by an environment variable that only the stand-in reads (`faults-a.log` to `faults-d.log`, and one `fault-<name>.log` each). 72 are caught. Among them the four faults that 023 names with their only catchers: the `/` of “below” (row 42, and row 53), a file beside an unreadable path (row 37), the workflow of an unreadable path taken from the records before the reload (rows 34 and 19), and a path beside that keeps something (rows 36 and 15). A sort that puts a longer text before a text that it starts with fails the rows 29, 42, 51 and 53. The other faults are about: the seven checks of a seed, each skipped; `set_folder` unchecked, for any space, or putting a refused folder; the equality of two folders; a later call that does not replace; the layer and the order of the seeded messages; layer 2 skipped or run without a root; step 2 (the file of the record let through, the file itself among the findings, the order, a second check); step 3 (an unchanged file listed or stamped again, a moved file as a new version, not followed, not checked, stamped again, the old source kept, no next version, `through`); step 4 (no removal, every form of keeping too much or too little, the `file`, the version and the order of the `removed` entries); the workflow and the version of a rejected entry; the caller, the time, the level, the spaces of the command, an API-managed space listed or refused; a space that cannot be read answered with an error, with silence, with one entry for each record, as an empty folder, or read on; an unstated folder as an empty one, without a finding or with a relative path; a reload that forgets the unreadable paths of its folder; a probe that rejects a file; and the order of the answer.

Three faults are **not caught**, each because no case of kind A can see it. None is a weakness that the tests could close without a new case:

1. *The rest of layer 2 gets the root of the record and not the root of the file* (`l2-record-root`). This is finding 1 (P3) of design review 1: every case that accepts `N3` starts from a record that already has the root of the file.
2. *A reload that accepts a file drops the paused states of the space* (`clears-paused`). RL15 is tagged frozen for “never changes … a paused state”, and no case of kind A seeds or sets a paused state before a reload: case 71 pauses as its last call, and case 88, a unit case, is about a removal.
3. *The entry of a folder marked with `cannot_be_read` has the default path of the space as `file`, not the path of the folder* (`cannot-read-file-default`). RL5 says “`file` is the path of the folder”, and every case that reloads such a folder (rows 47 to 51, case 67) states the folder at `S`, which is the text `SPACES_ROOT` + `/team` of RL4.

### For the designer

Nothing blocks development. Four points, none of them a disagreement between a row and the contract:

- “Unchanged” for one space of the rows 29 and 51 cannot be the whole-snapshot comparison that the convention defines (above).
- The paused state of RL15 has no acceptance case (fault 2 above). One row with a paused state in its start, in a row that accepts a file, would hold it.
- The `file` of RL5 is not told from the default of RL4 (fault 3 above). One case with the folder of a space at another path than `SPACES_ROOT/<space>` would hold it.
- The root of the file against the root of the record: design review 1, finding 1, already in the backlog.

### What was run, and what was not

- Run, each with a time limit and its output in a file under `target/acc-155/logs/`: `cargo fmt --all` and `cargo fmt --all -- --check` in the worktree; `cargo clippy -p pero-acceptance --test api_stub_reload --locked -- -D warnings` in the worktree, twice; in the scratch workspace one build, six runs of the test target without a fault, 77 runs with one switch each (one test program at a time), two runs of `cargo clippy`, and `cargo clean`; the two scripts over `test-cases.md`.
- Not run: `scripts/check.sh`, any other target of the workspace, anything on Linux, Docker, and the binary `pero` in any form.

## Development 1

Development, iteration 1. All of it is in the crate `pero-api`; nothing else changed, `Cargo.lock` and every file under `tests/acceptance/` among it.

### What was built

| File | Lines | What |
| --- | --- | --- |
| `crates/pero-api/src/stub/folder.rs` (new) | 214 | `FolderSeed` with `new`, `file`, `unreadable`, `cannot_be_read`; the seven checks of SC2 for one folder; `lies_below` and `root_of` |
| `crates/pero-api/src/stub/reload.rs` (new) | 371 | `Handle<DaemonReloadRequest>`: RL1 to RL17. `State::reload` decides on the entries and the changes of one space without changing anything; `State::change` makes one change |
| `crates/pero-api/src/stub/mod.rs` | 1278 (+150) | `SPACES_ROOT`, the folder of a space in `SpaceSeed`, `Seed::folder`, `Seed::folder_seed`, the seven variants of `SeedError`, `Seed::check_folders` after the eight steps, `Stub::set_folder`, `daemon_reload` out of `not_served!`, the doc comment (UT6) |
| `crates/pero-api/src/stub/check.rs` | 275 (+17) | `State::check` split in two: `layer_1(bytes)`, the one call of `check_bytes`, and `State::layer_2(space, definition, source_root)`. `State::check` keeps its signature and calls both, so the check, the apply and the reload share them |
| `crates/pero-api/src/lib.rs` | 20 | The doc comment only |
| `crates/pero-api/src/tests/stub.rs` | 1964 (+72) | UT1, UT2, UT4 (cases 92 to 94) |
| `crates/pero-api/src/tests/stub_reload.rs` (new) | 902 | Cases 84 to 91 and three more tests, 11 tests |
| `crates/pero-api/src/tests.rs` | 845 (+1) | The `mod` line |

`change.rs` is not touched: the reload has its own change of a record that follows a file, because the one of the apply sets the root alone.

How the reload is put together: one `self.admit(caller, &request).await?`, then one `self.inner.clock.now()`, then the lock. For every folder-managed space of the scope, `State::reload` reads the state and returns a plan; the answer is built from all plans before the first change, and the changes go through `State::put` and `State::remove` of 156 and one assignment of `source_file` and `source_root`. Layer 1 runs once for a file; the rest of layer 2 is `State::layer_2` with the root of the file.

### Departures from the specification

None in behaviour. Three points a reviewer should know:

- **The text of `NoFinding`** (design review 1, finding 4, P3) is the text of `spec.md`, 5.3 as written, also for a folder marked with `cannot_be_read`. No frozen test binds a text; the finding stays in the backlog.
- **The third text of 5.4** (no next version) stands once in `reload.rs` and, as before, once in `change.rs` as the text of the refusal of an apply. Section 10 allows a change of `change.rs` only for a shared function that makes a record follow its file, so the two are not merged. Case 102 (“every text of 5.4 is written once”) holds for the code of the reload.
- **A record without a `source_file` in step 4.** Check 7 of SC2 excludes it for every state that a seed or `set_folder` can make. The types still allow it, and no `expect` is allowed, so the code leaves such a workflow alone instead of removing it without a `file` for its entry. It cannot be reached through the interface.

Where the summary of the main session and the specification differ: nowhere that was found.

### The three unit tests for the faults that no frozen case sees

All in `crates/pero-api/src/tests/stub_reload.rs`. The specification settles each of the three (RL8 and RL10; RL15; RL5), so nothing was decided here.

| Fault | Test | How it holds |
| --- | --- | --- |
| 1. The rest of layer 2 gets the root of the record | `the_rest_of_layer_2_gets_the_root_of_the_file_and_not_the_root_of_the_record` | `N3` has a finding exactly when no root is passed. A record with the bytes and the path of the file and without a `source_root` follows its file (step 3 (b)); a record without a root and other bytes, and no record at all, give an accepted file (step 3 (c)) |
| 2. An accepting reload drops paused states | `a_reload_that_accepts_a_file_keeps_every_paused_state` | Three paused states (of the accepted workflow, of one whose record follows its file, of a name without a record) are in the snapshot after the reload, and `workflow_show` shows the new version as paused |
| 3. The entry of a `cannot_be_read` folder has the default path | `a_folder_that_cannot_be_read_is_listed_under_its_own_path` | The folder of `team` is at `/mnt/clones/team-workflows`, which is not `SPACES_ROOT/team`; the answer is compared whole |

Each was checked once against its fault: the three faults were put into `reload.rs` together, the run failed exactly these three tests and case 88 (`target/dev1-155/logs/unit-faults.log`), and the faults were taken out again.

The unit cases: 84 `a_folder_that_is_not_stated_has_the_default_path_and_one_finding`; 85 `a_file_of_a_name_that_several_files_have_lists_the_others`; 86 `the_rest_of_layer_2_is_the_check_of_the_stub_with_a_source_root`; 87 `a_file_whose_workflow_has_no_next_version_is_rejected`; 88 `a_removal_keeps_the_paused_state_and_the_count_of_versions`; 89 `a_removal_keeps_the_runs_of_the_workflow`; 90 `the_checks_of_a_folder_are_made_in_their_order`; 91 `an_admitted_reload_reads_the_clock_once`; 92 to 94 are the changed tests of `stub.rs`.

### The source-search test

`the_source_of_the_stub_names_nothing_that_reads_beyond_its_state_and_its_clock` changed in the two places of UT2 and in its comments: the list of files gained `folder.rs` and `reload.rs`, and `.now()` and `clock.now()` are counted 3. Every other number and every forbidden word is as on main: `check_bytes(` once and in `check.rs`, `parse(` twice, `.await` one more than the served commands. The list of the served commands has fifteen entries now, so the count of `self.admit(caller, &request).await?` is 15 by itself. The test of the size of `SeedError` is unchanged, and the exact size in `the_messages_of_a_refused_log` still says 112.

### Commands and results

All on this Mac, each with a time limit, logs under `target/dev1-155/logs/`.

- `cargo test -p pero-api --locked`: 102 passed, 0 failed (`unit-1.log`); 11 of them in `stub_reload`.
- `cargo clippy -p pero-api --all-targets --locked -- -D warnings`: clean.
- `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67`, alone and before the first check: 1 passed.
- `scripts/check.sh`: “all checks passed”, exit 0 (`check-1.log`): 74 test programs, 3 671 tests passed, 0 failed. In it: `api_stub_reload` 83, `api_stub` 59, `api_stub_apply` 38, `api_stub_runs` 40, `api_stub_log` 42, `api_server` 48, `dashboard_ui` 49, `skeleton` 43.
- `cargo test -p pero-acceptance --locked --test api_stub_reload`, four runs besides the check (`reload-1.log` to `reload-4.log`): 83 passed each time, with the same list of tests in the last three, which were compared.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: clean (`clippy-linux.log`).
- `size_of::<SeedError>()` is 112.
- `git status`: only the eight files of the table and this file.

Not run: anything on Linux beyond the lint, Docker, the binary `pero` by hand, and the checks 96, 97 and 98 of `test-cases.md` as commands (`nm` on the binary among them).

A note on how the work was done: several early shell calls of this session joined commands with `&&` and edited files through a script, against the rule of one simple command per call. Nothing was refused and nothing was deleted; the later calls kept the rule.

### Leftovers of development 1

Under `target/dev1-155/logs/` in the task worktree, ignored by git, text only: `build-1.log`, `unit-1.log`, `unit-faults.log`, `clippy-api.log`, `clippy-linux.log`, `prune-case-67.log`, `check-1.log`, `reload-1.log` to `reload-4.log`. The build output is the `target/` of the worktree itself. Nothing was written outside the worktree.

## Publish

Publish, attempt 1, by a developer session whose only job was to publish. No code and no test was changed.

- The work tree was clean. `git fetch origin`, then `git merge origin/main --no-edit` brought main `5d6634d` (task 221) into the branch without a conflict; `docs/open-questions.md` merged by itself. The merge commit is `70f055c`.
- `cargo test -p pero-acceptance --test ops_wire_prune case_67` alone, before any other test: 1 passed.
- `scripts/check.sh` on the merged tree, on macOS: green, exit code 0, “all checks passed”. 75 lines `test result: ok.`, 3777 tests passed, 0 failed, 0 ignored. The target `api_stub_reload`: 83 passed, 0 failed.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: clean.
- `cargo build --workspace --locked`: clean.
- Freeze: `git diff --exit-code 7930be0 HEAD -- tests/acceptance/tests/api_stub_reload/` exits 0. `git diff --name-status origin/main...HEAD -- tests/acceptance/` lists exactly the 13 files of `tests/acceptance/tests/api_stub_reload/`, all added.
- `~/.pero` did not exist at the start.

Leftovers of the publish, under `target/publish-155/` in the task worktree, ignored by git, text only: `case67.log`, `check.log`, `clippy-linux.log`, `build.log`, `pr-body.txt`, and the log of the GitHub job.

## Leftovers

Scratch of the acceptance step, all under `target/acc-155/` in the task worktree, which git ignores. The build output of the stand-in (`target/acc-155/standin-target/`) was removed with `cargo clean` (909.1 MiB, `logs/standin-clean.log`). What is left is text, 1.8 MiB in all, and can be deleted by hand:

- `standin/` (`Cargo.toml`, `Cargo.lock`, `api/Cargo.toml`, `api/src/lib.rs`, `api/src/stub.rs`, `tests/Cargo.toml`, `tests/src/lib.rs`);
- `gen_values.py`, `check_table.py`, `run_faults.sh`;
- `logs/` (95 files: the two runs of the state before the code, the formatting runs, the builds and runs of the stand-in, and one log for every fault).

Nothing was written outside that folder, the new test target and this file.

Scratch of the design, all under `target/design1-155/` in the task worktree, which git ignores. The build output of the prototype was removed with `cargo clean` (637.6 MiB, `clean.log`). What is left is text, 240 KiB in all, and can be deleted by hand:

- `proto/` (`Cargo.toml`, `Cargo.lock`, `src/main.rs`);
- `build-1.log` to `build-5.log`, `run-1.txt` to `run-5.txt`, `clean.log`;
- `rows.md`, `texts.md`, `probe.txt`, `extra.txt`;
- `tc-head.md` and `tc-tail.md`, the two halves from which `test-cases.md` was put together.

Nothing was written outside that folder and the three documents of the task.
