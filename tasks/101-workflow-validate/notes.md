# 101-workflow-validate: notes

## Design, iteration 1

### What was written

- `spec.md`: the scope and the table “who judges what”, 18 decisions, the interface (`validate`, `ValidationError` with 24 variants, `TextField`, `check_bytes`, `FileCheck`, `FileError`, three constants), the statements G, V, P, Z, S, N, Y, C, T, H, K, O, M, F, L, W and X, the documents and the examples, the notes for other tasks, 14 assumptions. No split.
- `test-cases.md`: 168 cases: 157 acceptance tests in process (kind A), 6 unit tests (U), 4 checks by reading or by a command (C), 1 check of the integration step (I).
- `docs/open-questions.md`, section `## 101-workflow-validate`: the assumptions A1 to A14, four of them marked for the person, and one point passed on to 151 and 200.

### How the board notes were settled

| Note of the board | Where it is settled |
| --- | --- |
| A NUL or another control character through an escape (100, design review 1, finding 5) | D10, D11, C3, C4, P3, P4, assumption A4: a NUL is refused in the seven texts, every other control character may stand |
| A bound for a value repeated in a finding (100, code review 1, finding 5) | D7, M3, M4, assumption A7: 64 characters through Q of 100. The reader’s 290 characters stay; section 10 of the specification proposes a contracts task of level P3 |
| First fault or all faults; one answer of layer 1 | D2, D16, O1 to O4, F2, F3, assumption A1 |
| No recursion; a limit on the number of steps (100, code review 1, finding 10) | D12, D13, G3, Y2, S2, H1, assumption A2 |
| The content hash; the version is not ours | D15, F1, section 1 |
| What a finding may quote; no secret value | D7, M3 |
| Room for 102 | Section 5.12 (X1 to X3), section 7, the note for 102 in section 10 |

### How the design was checked

Every expected result of the specification and of the test cases comes from a prototype of the designed interface that was built against the merged `pero-workflow` (the reader of 100) and `pero-contracts` of this worktree, at main 3423232, and run. Nothing is taken from memory. The prototype is scratch code, not production code and not a model for it: it prints, and its driver uses `unwrap`.

What was run, each under `perl -e 'alarm shift; exec @ARGV' <seconds>`, with the output in a file:

- `cargo build --offline --release` of the prototype, five times, each with exit 0.
- `probe101 cases`, three times after changes of the design; the last run is `cases-3.txt`. 163 documents shown in full and 29 generated ones in summary: every file of the test cases that goes through `validate`, with its faults as values, `Display` texts, messages and JSON. The driver asserts the message rules of the test cases on every fault it shows: 1,129 faults, none broke a rule, and the longest text has 346 characters.
- `probe101 check`, twice: `check_bytes` on three files, with the `Display` text and the source of the `FileError` and the findings as JSON.
- `probe101 measure all` and `probe101 measure deep`, once each: the times of section 9 of the specification, on workflows built by hand (a chain, a dense graph, a ring, 500 cycles with long walks, a complete graph, 130,000 `needs` entries, files at the size limit, a chain of 1,000,000 steps) and the sizes of `Step`, `Hook`, `Workflow` and `ValidationError`.
- `probe101 round4`, once: the files of section 6.3 and 6.4 of the specification with their hashes, and every start of `HELLO`, `FULL`, `ORDER` and `F("", "")` through `check_bytes` with the assertions of case 9 (2,205 starts, no panic).
- `probe101 round5`, once: cases 116, 159, 162, 163 and 164 and the text of an empty `Cycle`.
- `shasum -a 256` on the bytes of seven files, for the hashes of the examples; the hash of `HELLO` is equal to the one the prototype printed.
- After every run that could leave a process, `pgrep -fl probe101`: none was left.

What the prototype showed and the design then took:

- What the reader hands over: `default: .inf`, `.nan`, `1e400` and `~` are faults of reading and never reach validation; `+5` is the number 5, `0o17` the number 15, `3.0` stays `3.0`, `1.50` becomes `1.5`, `on` is a text, `TRUE` a boolean; `attempts: 0`, `max_runs: 0` and `timeout: 0` are faults of reading, `timeout: 0h` reads as zero. An entry of `choices` such as `1` or `true` arrives as a text.
- A file at the size limit holds 11,878 minimal steps or 131,030 `needs` entries, and checking either takes at most 50 ms, most of it reading. The cycle search needs no limit on the number of steps to be safe; the limit of D12 has other reasons.
- Two earlier forms of the design were dropped after the first run: a position of the NUL in the message (the escape in the file is not at that position, and the text became harder to specify), and a `Display` text without the key (an error that does not name its step).

What was not run:

- `scripts/check.sh`, `cargo test` and `cargo clippy` of the workspace: the design changes no code and no test.
- No acceptance test exists yet, so no case of `test-cases.md` was run as a test; the prototype stands in for them. The hand-built values of cases 140 to 151 were not all built in the prototype: their texts follow from M1 and M2, and the forms of the keys (`notify_failed.0`, `on_success.99`) were seen in the runs. The text of case 161 follows from F4 and case 133.
- Linux: everything ran on macOS, the design machine. Nothing in the design depends on the platform.
- No measurement of memory at run time; the sizes of section 9 are `size_of` values.

### Leftover

The prototype and its outputs are in `target/design-101/` of this worktree, about 700 KB in all:

- `target/design-101/probe/`: `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml` and `src/` with six files (`main.rs`, `validate.rs`, `cases.rs`, `measure.rs`, `round4.rs`, `round5.rs`).
- `target/design-101/`: `board.txt` (a read-only copy of the board, taken with `git show board:tasks/board.md`), `build-1.log` to `build-5.log`, `clean-1.log`, `cases-1.txt` to `cases-3.txt`, `check-1.txt`, `check-2.txt`, `measure-1.txt`, `measure-deep-1.txt`, `round4-1.txt`, `round5-1.txt`.

`target/` is ignored by git, so nothing of it is in a commit. The build output of the prototype, 115 MiB, was removed with `cargo clean` in its folder. The sources and the outputs cannot be removed without `rm`; they go away with `cargo clean` at the root of the worktree or when the worktree is removed.

To run the prototype again: `cd target/design-101/probe && cargo build --offline --release`, then `./target/release/probe101 <group>` with one of the groups `cases`, `check`, `measure [all|chain|dense|ring|pairs|complete|unknown|file|deep]`, `round4` and `round5`.

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` as approved in design review 1, before any code of the task exists. Not read: the code of `crates/pero-workflow`, and the prototypes under `target/design-101/` and `target/dr1-101/`. The reader of 100 was used only through its public names, which the frozen tests of 100 and the specification of 100 give.

### The branch

- `git merge origin/main` at 0e9756e, with the default message: clean, commit f1bd63a.
- The tests and this section are the commit after it.

### Files to freeze

Added, sixteen files of one new test target, `workflow_validate`:

- `tests/acceptance/tests/workflow_validate/main.rs`: the rules of the target and the list of its modules.
- `tests/acceptance/tests/workflow_validate/support.rs`: the documents of the specification, section 6.1 (`HELLO`, `FULL`, `ORDER`, `f`, `s`, `g`, `p`, `many`, `list`, `ring`, `unk`, `vars`), the short forms of the texts of `test-cases.md`, and the helpers `faults_of`, `assert_faults`, `assert_none`, `checked` and `check_fault`. No tests.
- `tests/acceptance/tests/workflow_validate/general.rs`: cases 1 to 9 and 164.
- `tests/acceptance/tests/workflow_validate/steps.rs`: cases 12 to 25.
- `tests/acceptance/tests/workflow_validate/needs.rs`: cases 26 to 34.
- `tests/acceptance/tests/workflow_validate/cycles.rs`: cases 35 to 54.
- `tests/acceptance/tests/workflow_validate/blank.rs`: cases 56 to 66.
- `tests/acceptance/tests/workflow_validate/timeouts.rs`: cases 67 to 79.
- `tests/acceptance/tests/workflow_validate/nul.rs`: cases 81 to 92.
- `tests/acceptance/tests/workflow_validate/names.rs`: cases 93 to 98.
- `tests/acceptance/tests/workflow_validate/params.rs`: cases 99 to 126.
- `tests/acceptance/tests/workflow_validate/lists.rs`: cases 127 to 130.
- `tests/acceptance/tests/workflow_validate/order.rs`: cases 131 to 139.
- `tests/acceptance/tests/workflow_validate/values.rs`: cases 140 to 150.
- `tests/acceptance/tests/workflow_validate/file_check.rs`: cases 152 to 161.
- `tests/acceptance/tests/workflow_validate/review.rs`: the four tests of design review 1, finding 1.

Nothing else changed. No existing file under `tests/acceptance/` is touched, `tests/acceptance/Cargo.toml` has no new line and `Cargo.lock` has none: the target uses `pero-workflow`, `pero-contracts` and `serde_json`, which the manifest already lists, and Cargo finds the folder by itself. The target has a `support.rs` of its own and includes no file of another target.

### State of the branch

The acceptance crate does not build on this branch until the developer adds `validate`, `check_bytes` and the types of the specification, section 4. That is the normal state after step 2a. `cargo check --locked --offline -p pero-acceptance --test workflow_validate` in the worktree fails with 14 errors, all of them `E0432`, unresolved imports of `pero_workflow` (`ValidationError`, `FileError`, `FileCheck`, `TextField`, `MAX_STEPS`, `MAX_LIST_COMMANDS`, `MAX_FAULTS`, `validate`, `check_bytes`), and with nothing else (`target/at-101/logs/real-check.log`). The one warning in that log, “method call on a diverging inference variable”, comes from a type that did not resolve and is not there against the stand-in.

### The tests

161 tests: 157, one for every case of kind A (the cases 1 to 9, 12 to 54, 56 to 79, 81 to 150, 152 to 161 and 164), and the four of design review 1. The number in a test name is the number of its case. No case of kind A is left out and none shares a test. A case with several files or values is one test that goes through its rows; the failing row is in the message of the failure.

#### `tests/acceptance/tests/workflow_validate/blank.rs`

- `case_056_an_empty_run`: case 56
- `case_057_a_run_of_blanks`: case 57
- `case_058_a_run_of_a_tab_and_a_line_break`: case 58
- `case_059_a_run_of_a_no_break_space`: case 59
- `case_060_a_run_that_is_an_empty_block_scalar`: case 60
- `case_061_a_zero_width_space_is_not_white_space`: case 61
- `case_062_a_run_that_is_only_a_comment_is_not_blank`: case 62
- `case_063_a_run_of_several_lines`: case 63
- `case_064_an_empty_run_of_a_hook_command`: case 64
- `case_065_an_empty_probe`: case 65
- `case_066_a_probe_of_blanks`: case 66

#### `tests/acceptance/tests/workflow_validate/cycles.rs`

- `case_035_two_steps_that_need_each_other`: case 35
- `case_036_a_cycle_of_three_follows_the_needs`: case 36
- `case_037_a_cycle_starts_with_its_first_step_in_the_file`: case 37
- `case_038_a_step_that_leads_into_a_cycle_is_not_part_of_it`: case 38
- `case_039_a_cycle_that_the_walk_meets_in_its_middle_is_turned`: case 39
- `case_040_a_walk_of_two_steps_into_a_cycle`: case 40
- `case_041_two_cycles_in_the_order_of_the_search`: case 41
- `case_042_a_second_loop_through_a_freed_step_is_not_reported`: case 42
- `case_043_the_walk_passes_a_free_step`: case 43
- `case_044_the_first_edge_decides_the_cycle`: case 44
- `case_045_a_cycle_of_four_shows_three_ids`: case 45
- `case_046_a_cycle_of_five_shows_three_ids`: case 46
- `case_047_a_cycle_stands_before_the_faults_of_its_steps`: case 47
- `case_048_the_steps_whose_needs_are_met_are_released_first`: case 48
- `case_049_three_cycles_that_hang_on_each_other`: case 49
- `case_050_a_step_of_a_found_cycle_is_free_for_the_next_walk`: case 50
- `case_051_two_cycles_behind_one_step`: case 51
- `case_052_a_ring_of_a_thousand_steps_is_one_cycle`: case 52
- `case_053_a_chain_of_a_thousand_steps_written_backwards_has_no_fault`: case 53
- `case_054_the_longest_ids_in_a_cycle`: case 54

#### `tests/acceptance/tests/workflow_validate/file_check.rs`

- `case_152_hello_through_the_file_check`: case 152
- `case_153_a_file_that_does_not_read_has_the_one_fault_of_reading`: case 153
- `case_154_a_file_that_reads_and_has_faults`: case 154
- `case_155_the_empty_byte_string`: case 155
- `case_156_a_byte_that_is_not_utf_8`: case 156
- `case_157_a_byte_order_mark_gives_another_hash_and_the_same_workflow`: case 157
- `case_158_a_file_over_the_size_limit`: case 158
- `case_159_a_file_that_does_not_read_is_not_validated`: case 159
- `case_160_a_fault_of_reading_becomes_a_file_error`: case 160
- `case_161_the_text_and_the_findings_of_101_faults`: case 161

#### `tests/acceptance/tests/workflow_validate/general.rs`

- `case_001_hello_has_no_fault`: case 1
- `case_002_full_has_no_fault`: case 2
- `case_003_small_workflows_without_a_fault`: case 3
- `case_004_the_shape_of_a_path_is_not_judged`: case 4
- `case_005_the_three_limits_have_their_values`: case 5
- `case_006_the_types_have_the_traits_of_the_interface`: case 6
- `case_007_no_fault_and_no_file_error_has_a_source`: case 7
- `case_008_the_same_argument_gives_an_equal_result_on_every_call`: case 8
- `case_009_every_start_of_a_document_gives_a_result_through_check_bytes`: case 9
- `case_164_the_fields_that_validation_does_not_judge`: case 164

#### `tests/acceptance/tests/workflow_validate/lists.rs`

- `case_127_the_commands_of_the_five_lists_in_their_order`: case 127
- `case_128_a_list_of_101_commands_is_one_fault_and_its_commands_are_not_judged`: case 128
- `case_129_a_list_of_100_commands_is_judged_command_by_command`: case 129
- `case_130_the_commands_of_one_list_by_position`: case 130

#### `tests/acceptance/tests/workflow_validate/names.rs`

- `case_093_a_secret_that_a_step_names_twice`: case 93
- `case_094_a_secret_is_reported_once_at_its_second_entry`: case 94
- `case_095_a_secret_that_a_hook_command_names_twice`: case 95
- `case_096_one_secret_in_several_commands_is_no_fault`: case 96
- `case_097_a_variable_that_vars_names_twice`: case 97
- `case_098_a_variable_is_reported_once_at_its_second_entry`: case 98

#### `tests/acceptance/tests/workflow_validate/needs.rs`

- `case_026_a_need_that_names_no_step`: case 26
- `case_027_a_step_that_needs_itself`: case 27
- `case_028_a_need_that_stands_twice`: case 28
- `case_029_the_needs_are_judged_in_the_order_written`: case 29
- `case_030_the_step_itself_twice`: case 30
- `case_031_three_needs_that_name_no_step`: case 31
- `case_032_two_needs_that_stand_twice`: case 32
- `case_033_the_name_of_a_list_is_no_step`: case 33
- `case_034_a_need_that_stands_87355_times_gives_two_faults`: case 34

#### `tests/acceptance/tests/workflow_validate/nul.rs`

- `case_081_a_nul_in_run`: case 81
- `case_082_a_nul_in_probe`: case 82
- `case_083_a_nul_in_workdir`: case 83
- `case_084_a_nul_in_both_paths_of_check`: case 84
- `case_085_a_nul_written_with_the_other_escapes`: case 85
- `case_086_a_text_that_is_only_a_nul_is_not_blank`: case 86
- `case_087_a_blank_and_a_nul_in_probe_are_not_blank`: case 87
- `case_088_a_nul_in_both_texts_of_a_hook_command`: case 88
- `case_089_a_nul_in_run_of_a_notification_command`: case 89
- `case_090_every_other_control_character_may_stand_in_the_texts_of_a_command`: case 90
- `case_091_a_nul_in_a_description_is_no_fault`: case 91
- `case_092_a_line_break_and_an_escape_character_in_a_default`: case 92

#### `tests/acceptance/tests/workflow_validate/order.rs`

- `case_131_the_faults_of_order`: case 131
- `case_132_a_hundred_faults_are_listed_without_a_cut`: case 132
- `case_133_the_entry_about_the_cut_stands_first_when_every_fault_is_about_a_command`: case 133
- `case_134_a_hundred_faults_of_both_groups_are_listed_without_a_cut`: case 134
- `case_135_the_entry_about_the_cut_stands_after_the_faults_about_no_command`: case 135
- `case_136_a_hundred_faults_about_no_command_are_listed_without_a_cut`: case 136
- `case_137_the_cut_leaves_no_room_for_the_fault_of_a_command`: case 137
- `case_138_the_cut_among_the_faults_about_no_command`: case 138
- `case_139_the_cut_among_the_faults_of_the_commands`: case 139

#### `tests/acceptance/tests/workflow_validate/params.rs`

- `case_099_a_text_as_the_default_of_a_bool`: case 99
- `case_100_what_is_no_boolean`: case 100
- `case_101_what_is_no_text`: case 101
- `case_102_what_is_no_number`: case 102
- `case_103_a_number_or_a_boolean_as_the_default_of_a_choice`: case 103
- `case_104_a_default_that_is_not_one_of_the_choices`: case 104
- `case_105_a_choice_without_choices`: case 105
- `case_106_a_choice_without_choices_and_with_a_number_as_default`: case 106
- `case_107_choices_on_another_type_than_choice`: case 107
- `case_108_the_choices_of_another_type_are_not_looked_at_further`: case 108
- `case_109_a_choice_that_stands_twice`: case 109
- `case_110_a_choice_is_reported_once_at_its_second_entry`: case 110
- `case_111_choices_that_differ_in_case_or_in_a_blank_are_different`: case 111
- `case_112_defaults_that_match_their_types`: case 112
- `case_113_the_parameters_are_judged_in_the_order_of_their_names`: case 113
- `case_114_a_long_default_is_cut_in_the_text_and_whole_in_the_value`: case 114
- `case_115_a_quote_a_line_break_and_a_backslash_in_a_default_are_escaped`: case 115
- `case_116_line_separators_and_control_characters_in_a_default_are_escaped`: case 116
- `case_117_a_long_choice_is_cut`: case 117
- `case_118_the_cut_counts_characters_and_not_bytes`: case 118
- `case_119_the_longest_name_and_a_default_of_quotes`: case 119
- `case_120_a_nul_in_a_default`: case 120
- `case_121_a_nul_in_a_default_of_the_wrong_type`: case 121
- `case_122_a_nul_in_choices`: case 122
- `case_123_a_nul_as_the_one_choice_and_as_the_default`: case 123
- `case_124_a_nul_in_the_choices_of_another_type`: case 124
- `case_125_a_nul_as_a_default_that_is_no_choice`: case 125
- `case_126_the_cut_hides_the_nul_and_the_message_still_names_it`: case 126

#### `tests/acceptance/tests/workflow_validate/review.rs`

- `review_1_finding_1_a_long_lists_stand_before_the_commands_in_the_order_of_o1`: design review 1, finding 1, case a
- `review_1_finding_1_b_above_the_limit_there_is_no_cycle_and_no_fault_of_a_need`: design review 1, finding 1, case b
- `review_1_finding_1_c_a_zero_default_stands_before_no_steps`: design review 1, finding 1, case c
- `review_1_finding_1_d_twelve_shared_ids_in_the_order_of_their_first_steps`: design review 1, finding 1, case d

#### `tests/acceptance/tests/workflow_validate/steps.rs`

- `case_012_a_workflow_without_steps`: case 12
- `case_013_without_steps_the_lists_are_still_judged`: case 13
- `case_014_a_thousand_steps_are_allowed`: case 14
- `case_015_one_step_more_than_the_limit`: case 15
- `case_016_above_the_limit_the_steps_are_not_judged_one_by_one`: case 16
- `case_017_nine_thousand_steps_give_one_fault`: case 17
- `case_018_a_workflow_at_every_limit_has_no_fault`: case 18
- `case_019_two_steps_with_one_id`: case 19
- `case_020_an_id_is_reported_once_with_the_number_of_its_steps`: case 20
- `case_021_the_ids_are_reported_in_the_order_of_their_first_steps`: case 21
- `case_022_a_need_of_a_shared_id_names_a_step`: case 22
- `case_023_a_shared_id_names_its_first_step_in_the_cycle_search`: case 23
- `case_024_the_second_step_of_a_shared_id_needs_itself`: case 24
- `case_025_the_steps_of_a_shared_id_are_judged_one_by_one`: case 25

#### `tests/acceptance/tests/workflow_validate/timeouts.rs`

- `case_067_a_step_without_a_timeout`: case 67
- `case_068_empty_defaults_set_no_timeout`: case 68
- `case_069_defaults_with_retries_only_set_no_timeout`: case 69
- `case_070_a_timeout_of_zero_in_every_unit`: case 70
- `case_071_a_zero_default_is_one_fault_and_none_of_the_step_that_uses_it`: case 71
- `case_072_a_zero_default_is_a_fault_also_when_no_command_uses_it`: case 72
- `case_073_a_zero_default_and_a_zero_timeout_of_a_step`: case 73
- `case_074_a_zero_timeout_of_a_step_whatever_the_default_is`: case 74
- `case_075_a_hook_command_without_a_timeout`: case 75
- `case_076_the_default_timeout_serves_every_command`: case 76
- `case_077_a_zero_timeout_of_a_hook_command`: case 77
- `case_078_the_timeouts_of_notification_commands`: case 78
- `case_079_the_steps_without_a_timeout_in_the_order_of_the_file`: case 79

#### `tests/acceptance/tests/workflow_validate/values.rs`

- `case_140_the_text_of_a_duplicate_variable`: case 140
- `case_141_the_texts_of_choices_that_are_not_allowed_and_of_no_choices`: case 141
- `case_142_the_texts_of_the_faults_that_quote_a_choice_or_a_default`: case 142
- `case_143_the_texts_of_a_default_of_the_wrong_type`: case 143
- `case_144_the_texts_of_the_faults_of_the_whole_workflow`: case 144
- `case_145_the_text_of_a_cycle_shows_at_most_three_ids`: case 145
- `case_146_the_text_of_too_many_commands_names_the_path_of_the_list`: case 146
- `case_147_the_faults_that_hold_a_step_id_have_the_key_of_that_step`: case 147
- `case_148_the_text_of_a_nul_character_names_the_field`: case 148
- `case_149_the_faults_that_hold_a_key_start_with_it`: case 149
- `case_150_a_text_field_has_its_name_as_text_and_as_display`: case 150

### The four tests of design review 1, finding 1

They are in `review.rs`, named `review_1_finding_1_a_…` to `_d_…`, and are no numbered cases of `test-cases.md`: they were added on the word of the review, which found that seven wrong implementations pass all 157 cases of kind A. Before writing them I derived each expected list from the specification, statement by statement, and then ran it against my own stand-in. All four agree with the specification as I read it; none was left out.

| Test | File | Expected | Derived from |
| --- | --- | --- | --- |
| a | `vars: [A, A]`, the one step `a` without a timeout, `always` with 101 commands, `on_success` with 101 commands, `on_failure` with the one command `{run: ""}` | DV(A), TMC(on_success), TMC(always), NT(a), BR(on_failure.0), NT(on_failure.0) | V1; O1 (the `TooManyCommands` faults last among the faults about no single command, in the order of the lists and not of the file); H1 (a long list is not judged, every other list is); T1; K2 (`run` before the timeout) |
| b | `G` of the 1,001 items `s0: s1 nope` and `s{i}: s{(i + 1) mod 1001}` for i from 1 to 1,000 | TMS(1001) | S2: no `Cycle` and no fault with the key of a step above the limit |
| c | `defaults: {timeout: 0s}` and `steps: []` | ZD, `the workflow has no steps` | O1: Z1 before S1 |
| d | `G(k, c, x, a, m, q, b, z, e, t, h, d, d, h, t, e, z, b, q, m, a, x, c, k)` | ID(k, 2), ID(c, 2), ID(x, 2), ID(a, 2), ID(m, 2), ID(q, 2), ID(b, 2), ID(z, 2), ID(e, 2), ID(t, 2), ID(h, 2), ID(d, 2) | S3: the order of the first step with each id |

None of the four files holds a `schedule` block, so none had to be left out for 102.

### Findings 2 and 3 of the review

- Finding 2 (the longest text that `validate` makes has 349 characters, not 346; the bound of 400 holds). No case of kind A depends on the wrong sentence. Case 54 asks for 339 and 346 characters for cycles of three and of four steps with ids of 64 characters, which is right as written, and the test compares exactly these. The bound that the message rules check on every fault is 400.
- Finding 3 (`FULL` is the `EXAMPLE` of 011 without its `schedule` block). `support::FULL` is the text of the specification, section 6.1, letter for letter. A script compared it with `EXAMPLE` of `tests/acceptance/tests/contracts_workflow/support.rs` after taking out the five lines of its `schedule` block: equal. The comment of the constant says “the `EXAMPLE` of 011”. Case 163, the one case the finding corrects, is of kind U and is not written here.

### How I read the cases

No case contradicts the specification and none was ambiguous enough to stop on. Where a test does a little more or reads a sentence in one of two ways, it is listed here.

- **The check of both functions and the message rules** are in `support::faults_of`, which every file of every case goes through. It also calls `validate` twice and `check_bytes` twice and compares the results, so G1 is checked on every file, as case 8 asks.
- **Case 8** is therefore two things: the helper above for every file of the other cases, and one test, `case_008_…`, that does the same for the documents of the specification, section 6 (`HELLO`, `FULL`, `ORDER`, `F("", "")`, `MANY(1000)`, `MANY(1001)`, the ring, the chain written backwards, a long list, a file with a cut) and for four byte strings that do not read or read with a byte order mark. A registry of every file of 157 cases in one test would only repeat the helper.
- **The message rules** compare `step()` with the key that the specification, section 4, gives each variant (`support::key_of`), beside the comparison of the text with the key, `: ` and `message()` that `test-cases.md` names. Without it a `step()` that is `None` together with a `message()` that holds the key would pass. The `match` has a `_` arm, which gives `None`, so a variant of 102 without a key breaks nothing.
- **Case 7** takes “every value of cases 140 to 149” as the 38 values that `values.rs` builds for these cases.
- **Case 9** also compares the workflow of an `Ok` with `parse_bytes` of the same start (F2), and checks the layer of every finding of an `Invalid`.
- **Cases 54, 70 and 105** compare the values too, where the case gives a value for the first file or only the texts: the `Cycle` values of case 54 follow from Y2, step 4.
- **Case 153** compares the finding as JSON with the whole object `{"layer": "file", "message": …}`, which is “the members `layer` and `message` and no `step`”.
- **Case 16**: the test checks that `MANY(1001)` holds `defaults: {timeout: 1m}\n` and `id: s7,` exactly once each before it replaces them, and that the result holds `id: s8,` twice.
- **Cases 17 and 34** check the lengths that the cases name, 241,939 and 262,142 bytes.
- **The texts** of cases 114 to 119 and 126 are written out as the cases give them (`k` 64 times and so on); the tests hold no copy of Q.
- **Struct literals.** No `Workflow`, `Step` or `Hook` is written as a literal, and no `CheckFinding`: the fields of a finding are compared one by one. The values of `ValidationError`, `FileError`, `StepKey::Entry` and `ParseError` that the cases name are written as the cases give them.
- **`schedule`.** No file of the target holds a `schedule` block. The word stands only in three comments.

### What was checked against a stand-in

To try the tests, a stand-in of the interface of section 4 was written from the specification alone, under `target/at-101/ws/standin/` (the package `pero-workflow-standin`): it re-exports the merged `pero-workflow`, so the reader is the real one of 100, and adds `validate`, `check_bytes` and the types. The test target was built against it in a scratch workspace, `target/at-101/ws/`, whose package `acc` has one `[[test]]` that points at `tests/acceptance/tests/workflow_validate/main.rs` of the worktree and depends on the stand-in under the name `pero-workflow`, with a copy of `Cargo.lock`. The source tree was never changed for it. All of it on macOS, offline, toolchain 1.101.0, every command with a time limit and its output in a file under `target/at-101/logs/`.

- **The stand-in:** 161 of 161 tests pass (`run-3.log`), in 1.2 s in a debug build. Ten runs in a row passed (`repeat.log`), and one run with `--test-threads=1` (`run-single-thread.log`). The first run had 23 failures, all from one mistake of the stand-in (the release of Y2 counted an edge twice and the walk stopped with an overflow); no test changed for it.
- **The texts of the specification:** `FULL` and `ORDER` of `support.rs` are equal to the two YAML blocks of the specification, compared by a script. The five hashes of section 6.4, the lengths 339 and 346, 241,939 and 262,142, and the 28 texts of section 6.2 came out of the stand-in as the specification gives them.
- **Formatting:** `cargo fmt --all -- --check` in the worktree: exit 0 (`fmt-2.log`, and again before the commit, `fmt-3.log`).
- **Linter:** `cargo clippy --offline -p at101-acc --all-targets --no-deps -- -D warnings` in the scratch workspace, with `CLIPPY_CONF_DIR` at the root of the worktree so that `clippy.toml` holds, and with `todo`, `unimplemented`, `unreachable`, `dbg_macro` and `disallowed_methods` denied in the scratch manifest: nothing found (`clippy-2.log`).
- **Not run:** `scripts/check.sh`, `cargo test --workspace` and `cargo clippy --workspace`, because the acceptance crate does not build before development; nothing on Linux.

### Seeded faults

160 faults, switched on one at a time by the environment variable `AT101_FAULT`, which only the stand-in reads; the same test binary ran once for each (`run-faults.sh`, the table is `target/at-101/faults-final/summary.tsv`, every run has its log beside it). **147 are caught, 13 are not.** No run hit its time limit.

- **The seven wrong implementations of finding 1** pass all 157 numbered tests and each fails exactly one test of the review: `TooManyCommands` among the faults of the commands (`h1_among_the_commands`), before every other fault (`h1_before_everything`), no list judged once one is too long (`h1_no_list_after_a_long_one`) and the five in another order (`h1_order_reversed`, `h1_order_always_first`) fail test a; the cycle search above the limit (`s2_cycles_above_the_limit`) and `needs` judged above the limit (`s2_needs_above_the_limit`) fail test b; `ZeroDefaultTimeout` after `NoSteps` (`o1_zero_default_after_the_steps`) fails test c. One more fault of mine, only the first long list reported (`h1_only_the_first_list`), is caught by test a alone. Test d is one of the four tests that failed for an order of the shared ids taken from a hash map (`s3_order_of_a_hash_map`; the others are cases 8, 20 and 21, of which 20 and 21 fail for it by chance, about one run in two each).
- **The two controls of the review** are caught by numbered cases: `TooManyFaults` put last (cases 133, 135, 139 and 161) and a cycle that is not turned to its first step (case 39).
- **What the faults cover:** the variables (every repeat, sorted); the parameters (the rules of P1 to P6 left out, narrowed or widened, P5 before P4, the order of the names, a NUL reported at every entry, P4 only for `string`); `defaults.timeout` (left out, only when used, its place); the steps (S1 left out, the limit off by one in both directions, the count, the ids judged above the limit, the count and the order of S3, an id that names its last step, steps of a shared id judged once); the needs (N1, N2 and N4 changed, two other orders); the cycle search (the last edge, the walk from the last step, the walk through a free step, the cycle with its tail, not turned, sorted, backwards, only the first cycle); blank texts (only empty, ASCII white space, a comment, a zero width space, a NUL); the NUL (left out for the texts of a list, for the probe, for each check path and for a choice; only at the start of a text; other control characters refused); the timeouts (each of T1 to T3, hooks or notifications without the rule); secrets; the five lists (the limit off by one, the count, a long list judged, the order of the lists, the key counted from 1); K1 and K2 (nine other orders); the cut (at 99 and 101, none, without the entry, the entry first or last, the commands first, one command less); the messages (a full stop, an upper-case start, the key left out or doubled, Q cut at 60 or not at all or without `...`, the cycle text with every id or with four or not closed, the hint, the path of a list, the name of a field); `step()`, `finding()` and `source()`; `check_bytes` (the hash without the byte order mark, of trimmed bytes or constant, a fault of reading replaced, an invalid file returned as `Ok`, only the first fault), `findings()` (none, another layer, a prefix, reversed, one only) and the text of `FileError` (four forms) and its source.
- **Not seeded**, because the stand-in would need another shape at compile time: the three constants (case 5) and a missing trait (case 6). Cases 5 and 6 are the only tests that no seeded fault makes fail.
- **The 13 that are not caught** are the twelve of the next section and one that is no fault.

### Gaps that the seeded faults showed, with a case for each

Twelve of the faults that no test catches are real: they break a statement of the specification and pass all 161 tests. They fall into three groups. Each is a gap of `test-cases.md` of the same kind as finding 1 of the review; I added no test for them, because the tests follow `test-cases.md` and the four cases of the review, and a further case goes through specification review. For each group there is a case with its expected list, derived from the specification and run against the stand-in and against the faults (`target/at-101/ws/acc/tests/proposed/main.rs`, `target/at-101/faults-proposed/summary.tsv`): the stand-in passes all three, and every one of the twelve faults fails one of them.

1. **O1, the place of `TooManyCommands`, and the order of the five** (8 faults: `h1_before_the_params`, `h1_before_zero_default`, `h1_before_the_step_count`, `h1_before_the_ids`, `h1_before_the_cycles`, `h1_on_failure_first`, `h1_order_notify_first`, `h1_recovered_before_failed`). Case a of the review fixes only that these faults stand after those of `vars` and before the commands, and that `on_success` stands before `always`. Proposed: `"format: 1\nname: w\nparams:\n  p: {type: bool, default: x}\ndefaults: {timeout: 0s}\nsteps:\n  - {id: a, run: echo, needs: [b]}\n  - {id: b, run: echo, needs: [a]}\n  - {id: b, run: echo}\nnotify:\n  recovered:\n"`, 101 lines `"    - {run: x}\n"`, `"  failed:\n"`, 101 such lines, then `"always:\n"`, `"on_failure:\n"` and `"on_success:\n"`, each with 101 lines `"  - {run: x}\n"`. Expected: WT(`the text "x"`, bool), ZD, ID(b, 2), CY(2, `a -> b -> a`), TMC(on_success), TMC(on_failure), TMC(always), TMC(notify.failed), TMC(notify.recovered).
2. **V1, P3 and C5, “in the order of these entries”** (3 faults: `v1_at_the_first_entry`, `p3_at_the_first_entry`, `c5_at_the_first_entry`). An implementation that reports the repeated names in the order of their first entries passes, because in cases 94, 98, 110 and 131 both orders are the same. Proposed: `F("vars: [A, B, B, A]\nparams:\n  p: {type: choice, choices: [a, b, b, a], default: a}\n", "    secrets: [S, T, T, S]\n")`. Expected: DV(B), DV(A), DC(`"b"`), DC(`"a"`), DS(a, T), DS(a, S).
3. **Y2, step 5, “the steps of the cycle become free”** (1 fault: `y_free_the_whole_walk`, which sets free the whole walk and not only the cycle). Proposed: `G(t: a u, a: b, b: a, u: t)`. Expected: CY(2, `a -> b -> a`), CY(2, `t -> u -> t`). The wrong implementation gives only the first.

The thirteenth, `k_nul_before_blank` (the `NulCharacter` of `run` before its `BlankRun`), is no fault: a text with a NUL is not blank (C3), so the two never stand together and the result is the same.

### What I left behind

Everything is under `target/at-101/` of the worktree, about 20 MB, which git ignores; nothing of it is in a commit, and the source tree holds nothing but the sixteen new files and this section. No process is left: `pgrep -fl 'workflow_validate-'` finds none. The files cannot be removed without `rm`; they go away with `cargo clean` at the root of the worktree or with the worktree.

- `ws/Cargo.toml`, `ws/Cargo.lock`, `ws/rust-toolchain.toml`, `ws/standin/Cargo.toml`, `ws/standin/src/lib.rs` (the stand-in with its seeded faults, switched on by the environment variable `AT101_FAULT`), `ws/acc/Cargo.toml`, `ws/acc/src/lib.rs`, `ws/acc/tests/proposed/main.rs` (the three proposed cases; scratch, not a frozen test).
- `faults.txt`, `faults-2.txt`, `faults-all.txt`, `faults-open.txt`: the names of the faults. `run-faults.sh`: runs the test binary once for each name; it deletes nothing.
- `faults-1/`, `faults-2/`, `faults-final/`, `faults-proposed/`: one log for every fault and a `summary.tsv` each.
- `logs/`: `build-1.log` to `build-5.log`, `run-1.log` to `run-3.log`, `repeat.log`, `run-single-thread.log`, `fmt-1.log` to `fmt-3.log`, `clippy-1.log`, `clippy-2.log`, `clippy-pedantic.log` (a look at the pedantic lints, which the workspace does not use), `real-check.log`, `proposed-base.log`, `faults-1.log`, `faults-2.log`, `faults-final.log`, `cargo-clean.log`.
- `notes-section.md`, `notes-section-2.md`, `test-list.md`: drafts of this section.
- The build output of the scratch workspace, `target/at-101/build/`, was removed with `cargo clean` there (`logs/cargo-clean.log`). To build it again: `CARGO_TARGET_DIR="$PWD/../build" cargo test --offline --test workflow_validate --no-run` in `target/at-101/ws/`, then start the binary that Cargo names.
- `cargo check` of the acceptance crate wrote its usual output into `target/debug/` of the worktree; it is the build folder that development uses anyway.

## Development, iteration 1

### The branch

- `git fetch -q origin` and `git merge origin/main` at 030dc41 (121-wrapper-logs): clean, merge commit 043d400.
- The code and this section are the commit after it.

### What was built

All of it in `crates/pero-workflow/src/`; `Cargo.toml` and `Cargo.lock` are unchanged and no other crate is touched. `crates/pero` keeps calling `parse`.

- `validate.rs` (new): `MAX_STEPS`, `MAX_LIST_COMMANDS`, `MAX_FAULTS` and `validate`. Two groups of faults are collected, those about no single command (O1) and those of the commands (O2), and `cut` joins them by O3 and O4. The rules: `judge_vars` (V1), `judge_param` (P1 to P6), Z1 in `validate`, `judge_steps` (S1 to S4, the edges, the cycles, the steps), `each_need` (N1 to N4 and Y1 in one place, used for the edges and for the faults), `find_cycles` and `release` (Y2 to Y4), `judge_step` (K1), `judge_command` (K2: what a step and an entry of a list share), the five lists in `validate` (H1).
- `fault.rs` (new): `ValidationError` with the 24 variants of the specification, `TextField`, `step()`, `message()`, `finding()`, and the functions V, H, C and L of M1. Q is `crate::error::quoted` of 100, used and not copied.
- `check.rs` (new): `check_bytes`, `FileCheck`, `FileError`, `From<ParseError>`.
- `lib.rs`: the two paragraphs on validation and the file check, and the exports of the specification, section 4.
- `docs/open-questions.md`, section of 101: three assumptions of development, A15 to A17.

No recursion (G3, case 11): no function of `validate.rs`, `fault.rs` or `check.rs` calls itself or another function that calls it back, and no closure does. The call graph is `validate` → `judge_vars`, `judge_param`, `judge_steps`, `judge_command`, `cut`; `judge_steps` → `each_need`, `find_cycles`, `judge_step`; `find_cycles` → `release`; `judge_step` → `each_need`, `judge_command`, `judge_nul`. The cycle search is Kahn's release with a list of freed steps, and a walk that is a loop over positions. Free steps stay free, so the first step that is not free and, for every step, its first edge to a step that is not free only move forward: the whole search is linear in the number of edges.

The key and the message are built in one place (case 166): the `#[error]` text of a keyed variant starts with `{step}: `, and `message()` takes the `Display` text of the key and `: ` off the start of the `Display` text of the fault.

### Where the specification was read one way among several

- **Y2, step 3, “after the release there always is one”.** The code may not panic and may not use `unreachable!`, so the branch for “no such edge” exists and ends the search without a further fault. It cannot be reached. Assumption A15 in `docs/open-questions.md`.
- **O5.** Each group keeps at most 101 faults. The steps and the entries of the lists are no longer judged once the group of the commands holds 101, and the cycle search stops once the group about no single command holds 101. The result is that of O3 and O4: with 101 faults in a group only its first 100 can be in the result, and that there are more than 100 is known. Assumption A16.
- **Maps.** `std::collections::HashMap` for the lookup of step ids and of repeated entries, as section 9 advises; no order is ever taken from a map (S3 goes over the steps in the order of the file and reads a count stored at the position of the first step). I read “maps are `BTreeMap`” of `CLAUDE.md` as a rule for contract types and files. Assumption A17.
- **`FileError::Read` has no `#[source]`.** `CLAUDE.md` says that the cause is kept as `#[source]`; G4 and A12 of the specification say that `source()` is `None` for every `FileError`, and frozen case 7 checks it. The specification wins; the `ParseError` is the field and its text is the text of the error (F4).
- **P6.** `default` of `DefaultNotAChoice` is the `value` of the `ParamValueError::NotAChoice` that `check_value` gave, which is the default.
- **The index of an entry of a list** is a `u32` in the contract. A list that is judged has at most 100 entries, so the conversion from the position cannot fail; the code writes `u32::MAX` in the branch that cannot be reached and does not panic.
- **K1, `run`:** `BlankRun` is looked at before the NUL of `run`. The two never stand together (C3: a text with a NUL is not blank), as the acceptance test author found for the seeded fault `k_nul_before_blank`.
- **A step that shares its id with an earlier step** is a step of the graph with its own edges, and no edge leads to it (S4, Y1). An entry of its `needs` that is its own id is `SelfNeed` and no edge, although the id names another step (case 24).

Nothing else was open: every statement of section 5 has one reading that the frozen tests agree with.

### Design review 1, findings 2, 3 and 10

- **Finding 2.** The unit test `the_longest_text_of_a_file_has_349_characters` (`validate.rs`) reads a ring of 1,000 steps with ids of 64 characters, which fits the size limit, and asserts 349 characters and the whole text. Difference from the specification, M4, second sentence, and from `test-cases.md`: 349, not 346. The bound of 400 holds. Case 151 gives 244 characters for the hand-built `NulInDefault`, as the review measured.
- **Finding 3.** Unit case 163 is `a_schedule_gives_no_fault_yet` (`validate.rs`). Difference from `test-cases.md`: the second half does not use “the `schedule` block of the concept”, whose `catchup` the reader refuses, but the block of `EXAMPLE` of 011 (`cron: "0 3 * * *"`, `timezone: Europe/Warsaw`, `enabled: true`) put back into `FULL` before `concurrency:`, which gives the `EXAMPLE` of 011. The test also asserts that the workflow read has a `schedule`, and adds a hand-built schedule with a NUL as its cron. `FULL` in the unit tests is a copy of the text of the specification, section 6.1.
- **Finding 10** is a question for the person; the code does what the specification says: three ids in a cycle message and no hint for `number`.

### The three gaps of the acceptance test author

Each expected list was derived from the specification before the test was run; all three agree with the lists in the section “Gaps that the seeded faults showed”, and all three passed on the first run. They are unit tests in `validate.rs`:

1. `too_many_commands_stand_last_among_the_faults_about_no_command`: the proposed file. P5 gives the parameter fault, Z1 the zero default, S3 `b` twice, Y2 the cycle `a -> b -> a` (the id `b` names the second step), then O1 gives the five `TooManyCommands` in the order `on_success`, `on_failure`, `always`, `notify.failed`, `notify.recovered`, although the file has them in the opposite order. No step has a fault of its own: the timeout is the zero default (T3). Nine faults.
2. `repeats_are_reported_in_the_order_of_their_second_entries`: the proposed file, `[A, B, B, A]` in `vars`, `choices` and `secrets`. The second entries are `B` at position 2 and `A` at position 3, so `B` is reported first in all three. I added the same for `needs` (N4), `G(a, b, c: a b b a)`.
3. `only_the_cycle_of_a_walk_is_set_free`: `G(t: a u, a: b, b: a, u: t)`. Nothing is released. The walk from `t` goes `t`, `a`, `b`, `a`: the cycle is `a`, `b`, and `t` stays not free. After the release `t` still has its edge to `u`, the walk `t`, `u`, `t` gives the second cycle.

### The other unit tests

40 unit tests in the crate, 24 of them new. Kind U of `test-cases.md`: case 10 (`a_million_steps_built_by_hand_give_one_fault`), case 55 (`a_thousand_steps_that_all_need_each_other_are_cut_at_a_hundred_cycles`; it compares all 100 cycles, `s{2i} -> s{2i+1}`), case 80 (`a_null_timeout_is_no_timeout`; the reader reads `timeout: ~` as absent today, and the test asserts that first), case 151 (`a_text_is_bounded_for_a_value_that_no_file_holds`, in `fault.rs`), case 162 (`an_empty_list_of_faults_has_a_text_and_no_finding`, in `check.rs`), case 163 (above). Beside them: a hand-built workflow above the step limit whose lists are still judged, a list of 1,000,000 hand-built commands, the cut, blank texts, a shared id in the cycle search, the texts of hand-built values (an entry key with the index `u32::MAX`, a step whose id is `needs`, a count of `usize::MAX`), and `check_bytes` on three files.

### Runs

On macOS, toolchain 1.101.0, debug builds, the output of each in `target/dev1-101/`.

| Run | Result |
| --- | --- |
| `cargo test -p pero-workflow --locked` | 40 passed, on the first build of the code (`unit-1.log`) |
| `cargo test -p pero-acceptance --locked --test workflow_validate` | 161 passed, on its first run against the real code; 1.22 s (`acc-workflow_validate-1.log`) |
| The same test binary twice more, under an alarm of 300 s | 161 passed each, 1.20 s and 1.21 s (`acc-workflow_validate-2.log`, `-3.log`). No test passed only sometimes |
| `--test workflow_parse` | 196 passed, unchanged |
| `--test skeleton` | 43 passed |
| `scripts/check.sh`, on the final tree | exit 0, “all checks passed”; 1,936 tests passed, 0 failed, 0 ignored: the 1,751 of main, 161 and 24 (`check-2.log`). A first run, `check-1.log`, was also green but a test file was edited while it ran, so it does not count |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | exit 0 (`clippy-linux.log`) |
| `cargo build --workspace --locked` | exit 0 (`build.log`) |
| `grep -rn 'unsafe_code\|target_os' crates/pero-workflow/src` | no line |

No frozen test failed, so there is no frozen test that I believe contradicts the specification.

Times of the largest cases: each is one run of the test binary with the name of one test, measured from outside with `/usr/bin/time -p`, in a debug build, with the start of the process and the helper of the acceptance tests (which reads and validates every file twice and runs `check_bytes` twice) included. They are not limits of a test.

| Case | Wall time |
| --- | --- |
| 14, `MANY(1000)`, a workflow at `MAX_STEPS` | 0.09 s |
| 18, every limit at once | 0.10 s |
| 17, `MANY(9000)` | 0.63 s |
| 34, 87,355 `needs` entries | 0.93 s |
| 52, the ring of 1,000 steps, the largest cycle | 0.13 s |
| 53, the chain of 1,000 steps written backwards, the longest chain | 0.13 s |
| 9, every start of four documents | 1.16 s |
| Unit: the ring of 1,000 steps with ids of 64 characters | 0.06 s |
| Unit, case 55: the complete graph of 1,000 steps (999,000 `needs` entries), with building the value | 1.40 s |
| Unit, case 10: 1,000,000 steps, with building the value | 0.60 s |

The design review measured 92 ms at worst in a release build for `validate` alone; the figures here are debug builds with reading and with the checks of the tests around them, so the two are not comparable one to one. No release build was measured.

### Not run

- Nothing on Linux beyond the linter for the Linux target; GitHub Actions runs at publishing.
- No release build and no measurement of `validate` alone.
- The 160 seeded faults of the acceptance test author were not run against this code; they live in the stand-in.

### Left behind

Under `target/dev1-101/` of the worktree, which git ignores: `unit-1.log`, `acc-workflow_validate-1.log` to `-3.log`, `acc-workflow_parse-1.log`, `acc-skeleton-1.log`, `time-case_*.log` (nine), `time-u-*.log` (four), `check-1.log`, `check-2.log`, `clippy-linux.log`, `build.log`. They cannot be removed without `rm`; they go away with `cargo clean` or with the worktree. No process is left: `pgrep -fl 'pero_workflow-|workflow_validate-'` shows no line with the path of this worktree. No run hit its time limit.

## Publish

- Main was merged locally before the push: `origin/main` at b0d8281 (114-state-history), merge commit 95fe055, no conflict.
- Checked head: 95fe055. `scripts/check.sh` passed whole on macOS: 2,032 tests passed, 0 failed, 0 ignored, of them 161 in the target `workflow_validate`. `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` and `cargo build --workspace --locked` passed.
- Freeze: `git diff --exit-code 33727723fd81ce36544ef4dc7f65db981dbcf13d HEAD -- tests/acceptance/tests/workflow_validate` is empty; against main the branch adds only the 16 files of `tests/acceptance/tests/workflow_validate/` under `tests/acceptance/`; no `Cargo.toml` and no `Cargo.lock` in the diff.
- Not run before the push: nothing on Linux beyond the linter for the Linux target. The check of the pull request in GitHub Actions is the first run of this code on Linux.
- Left behind under `target/publish-101/` of the worktree, which git ignores: `check.log`, `clippy-linux.log`, `build.log`, and the log of the GitHub Actions run. They go away with `cargo clean` or with the worktree.
