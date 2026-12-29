# 100-workflow-parse: notes

## Design, iteration 1

### What was written

- `spec.md`: the scope, the line between 100 and 101, the decisions, what the library does by itself, the interface, the statements G, O, E, Y, F, K, V, M, L and S, 83 examples, the notes for the developer and for other tasks, 14 assumptions. No split.
- `test-cases.md`: 205 cases: 197 acceptance tests in process, one check of the integration step, seven unit tests.
- `docs/open-questions.md`, section `## 100-workflow-parse`: the assumptions A1 to A14 and one note for the person.

### How the design was checked

Every result in the examples and in the test cases comes from a prototype of the staged reader that was run against `serde-saphyr` 3.2.0 and `granit-parser` 3.1.1, the versions of `Cargo.lock`. Nothing is taken from memory of the library. The prototype is scratch code, not production code and not a model for it: it has no tests, prints, and uses `unwrap`.

- The prototype read about 760 failing files and 200 good ones, besides the sets below. Every failing file gave one fault with the variant, the place and the text that the specification names; no `Display` text had more than 322 characters or a control character.
- The document sets of the 011 tests: the 17 documents of `VALID`, the 24 of `UNCHECKED` and the six named ones read and are equal to what `serde_saphyr::from_str` gives; the 63 of `INVALID` and the 10 of `LATER` fail, each of `LATER` with the entry of `LATER_FIELDS` at the same index.
- 42,503 inputs made from eight files, every start of each file and every byte of the short ones replaced or preceded by one of 27 bytes: no panic, the same result twice, and every text within the rules M3 to M5.
- Files at the size limit, each run with `timeout 10` and `/usr/bin/time -l`: the table of section 3 of the specification. The slowest took 43 ms and the largest peak was 9.9 MB.
- The library alone, with its default options, on a file of 1,601 bytes with nested aliases: a budget error after 0.14 s and a peak of 173 MB. This is the reason for decision D6.

### Leftover

The prototype is in `target/design-probe-100/probe/` of this worktree: `Cargo.toml`, `Cargo.lock` and `src/` with four files, about 150 KB in all. `target/` is ignored by git, so nothing of it is in a commit. Its build output was removed with `cargo clean`. The sources cannot be removed without `rm`; they go away with `cargo clean` at the root of the worktree or when the worktree is removed.

To run it again: `cd target/design-probe-100/probe && cargo build --offline --release`, then `./target/release/probe <group>` with one of the groups `examples`, `verify`, `extra`, `extra2`, `extra3`, `pipeline`, `misc`, `places`, `last`, `corpus`, `fuzz`, `alone` and `hostile2 <case>`.

Files in the scratchpad of the session, outside the repository, hold the outputs of those runs. They belong to the system temporary directory and need no action.

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` as approved in design review 1. The step was paused once by the person and resumed; the tests below are complete and are the ones to freeze.

### Files added or changed

Under `tests/acceptance/` and in `Cargo.lock`, compared with main (657cad7, merged into the branch as 72dfbcc before anything was written):

- `tests/acceptance/Cargo.toml`: one line under `[dev-dependencies]`, `pero-workflow = { workspace = true }`, after `pero-state`.
- `Cargo.lock`: one line, `"pero-workflow",`, in the dependency list of `pero-acceptance`.
- `tests/acceptance/tests/workflow_parse/main.rs`: the module list and the rules of the binary. It includes `tests/acceptance/tests/contracts_workflow/support.rs` by `#[path]` as `support011`, with `#[allow(dead_code, unused_imports)]`; that file is frozen and unchanged.
- `tests/acceptance/tests/workflow_parse/support.rs`: the files `HELLO`, `HEAD` and `W`, the lists of K1, Q and C of M3, the text of M1 (`display_of`), the message rules (`check_fault`) and the assertions.
- `tests/acceptance/tests/workflow_parse/general.rs`, `encoding.rs`, `order.rs`, `yaml.rs`, `format_version.rs`, `fields.rs`, `values.rs`, `messages.rs`, `bounds.rs`, `skeleton.rs`: the tests.

Nothing else under `tests/acceptance/` is touched, and no helper was added to `tests/acceptance/src/`.

### Tests and the cases they cover

196 tests, one for each case of kind A but case 154. The number in a test name is the number of its case; where a case names several files, the test reads them all.

#### `general.rs`

- `case_1_hello_reads_to_its_value`: case 1
- `case_2_the_documents_of_011_that_read_give_the_value_of_the_contract_types`: case 2
- `case_3_the_invalid_documents_of_011_fail_with_a_place`: case 3
- `case_4_the_later_documents_of_011_fail_with_their_later_field`: case 4
- `case_5_parse_is_parse_bytes_of_the_bytes_of_the_text`: case 5
- `case_6_the_same_bytes_give_an_equal_result_on_every_call`: case 6
- `case_7_every_start_of_a_file_and_every_replaced_byte_gives_a_result`: case 7
- `case_8_the_fault_and_the_place_have_the_traits_of_the_interface`: case 8
- `case_9_no_fault_has_a_source`: case 9
- `case_10_the_largest_workflow_file_has_262144_bytes`: case 10

#### `encoding.rs`

- `case_11_a_file_of_one_byte_more_than_the_limit_is_too_large`: case 11
- `case_12_the_size_is_judged_before_the_encoding`: case 12
- `case_13_a_file_of_exactly_the_limit_reads`: case 13
- `case_14_a_file_of_exactly_the_limit_that_is_not_utf8_is_not_too_large`: case 14
- `case_15_a_byte_that_is_not_utf8_fails_with_its_offset`: case 15
- `case_16_a_character_cut_off_at_the_end_fails_with_the_offset_of_its_first_byte`: case 16
- `case_17_the_encoding_is_judged_before_the_syntax`: case 17
- `case_18_utf16_and_utf32_after_a_byte_order_mark_are_not_utf8_at_offset_0`: case 18
- `case_19_utf32_with_the_high_byte_first_after_its_mark_is_not_utf8_at_offset_2`: case 19
- `case_20_utf16_and_utf32_without_a_mark_low_byte_first_fail_at_the_first_zero_byte`: case 20
- `case_21_utf16_and_utf32_without_a_mark_high_byte_first_fail_at_the_first_zero_byte`: case 21
- `case_22_the_byte_order_mark_of_utf8_at_the_start_is_skipped`: case 22
- `case_23_a_column_on_the_first_line_does_not_count_the_byte_order_mark`: case 23
- `case_24_a_key_after_the_byte_order_mark_stands_in_column_1`: case 24
- `case_25_a_byte_order_mark_inside_the_file_is_a_fault_of_the_syntax`: case 25
- `case_26_a_line_ends_at_cr_lf_and_at_a_cr_alone`: case 26
- `case_27_lines_are_counted_at_cr_lf_and_at_a_cr_alone`: case 27
- `case_28_a_file_need_not_end_with_a_line_break`: case 28

#### `order.rs`

- `case_29_a_fault_of_the_syntax_comes_before_an_unknown_field_above_it`: case 29
- `case_30_a_newer_format_comes_before_an_unknown_field_above_it`: case 30
- `case_31_a_tag_comes_before_a_newer_format`: case 31
- `case_32_a_node_with_a_tag_and_an_anchor_fails_with_the_tag`: case 32
- `case_33_an_alias_comes_before_a_quote_that_is_not_closed_below_it`: case 33
- `case_34_an_anchor_comes_before_a_tag_below_it`: case 34
- `case_35_an_anchor_comes_before_the_alias_to_it`: case 35
- `case_36_an_unknown_field_written_twice_is_an_unknown_field`: case 36
- `case_37_a_key_written_twice_fails_before_its_value_is_looked_at`: case 37
- `case_38_a_value_is_read_to_its_end_before_the_next_key`: case 38
- `case_39_an_unknown_field_fails_before_the_value_of_a_later_key`: case 39
- `case_40_a_missing_field_is_found_when_its_mapping_ends`: case 40
- `case_41_a_missing_field_comes_before_what_follows_its_mapping`: case 41
- `case_42_an_unknown_field_comes_before_a_missing_field_below_it`: case 42
- `case_43_a_fault_of_a_value_comes_before_a_missing_field_of_its_mapping`: case 43
- `case_44_of_several_missing_fields_of_the_workflow_the_first_is_reported`: case 44
- `case_45_of_several_missing_fields_of_a_step_the_first_is_reported`: case 45
- `case_46_of_several_missing_fields_of_a_check_the_first_is_reported`: case 46
- `case_47_of_several_missing_fields_of_a_parameter_the_first_is_reported`: case 47
- `case_48_a_file_has_one_fault_and_the_same_one_on_every_call`: case 48

#### `yaml.rs`

- `case_49_a_file_without_content_is_empty`: case 49
- `case_50_a_quote_that_is_not_closed_is_a_fault_of_the_syntax`: case 50
- `case_51_a_tab_as_indentation_is_a_fault_of_the_syntax`: case 51
- `case_52_a_line_indented_less_than_its_list_is_a_fault_of_the_syntax`: case 52
- `case_53_a_second_colon_in_a_plain_value_is_a_fault_of_the_syntax`: case 53
- `case_54_a_bracket_that_is_not_closed_is_a_fault_of_the_syntax`: case 54
- `case_55_a_control_character_in_a_plain_value_is_a_fault_of_the_syntax`: case 55
- `case_56_a_control_character_inside_quotes_and_in_a_comment_is_a_fault_of_the_syntax`: case 56
- `case_57_the_directive_yaml_2_0_is_a_fault_of_the_syntax`: case 57
- `case_58_a_value_that_starts_with_a_reserved_character_is_a_fault_of_the_syntax`: case 58
- `case_59_a_key_of_more_than_1024_characters_is_a_fault_of_the_syntax`: case 59
- `case_60_a_second_document_fails_where_it_starts`: case 60
- `case_61_a_second_document_after_the_end_marker_fails_at_its_first_line`: case 61
- `case_62_a_second_document_comes_before_an_unknown_field_of_the_first`: case 62
- `case_63_an_anchor_on_a_value_fails_at_its_ampersand`: case 63
- `case_64_an_anchor_on_a_mapping_on_a_key_and_on_a_list_fails`: case 64
- `case_65_an_ampersand_that_starts_a_value_fails_as_an_anchor`: case 65
- `case_66_an_alias_fails_at_its_star`: case 66
- `case_67_a_cron_expression_without_quotes_that_starts_with_a_star_fails_as_an_alias`: case 67
- `case_68_a_star_that_starts_a_value_fails_as_an_alias_whatever_follows`: case 68
- `case_69_a_tag_on_a_value_fails_with_the_tag_as_written`: case 69
- `case_70_a_tag_on_a_key_on_a_list_and_on_a_mapping_fails`: case 70
- `case_71_a_tag_that_the_parser_refuses_is_a_fault_of_the_syntax`: case 71
- `case_72_a_root_that_is_a_list_fails`: case 72
- `case_73_a_root_that_is_a_single_value_fails`: case 73
- `case_74_the_three_characters_inside_a_plain_value_are_characters_of_the_value`: case 74
- `case_75_the_three_characters_in_a_block_in_quotes_and_in_a_comment_are_no_faults`: case 75
- `case_76_directives_and_document_markers_change_nothing`: case 76
- `case_77_the_directive_yaml_1_1_does_not_make_yes_a_boolean`: case 77
- `case_78_flow_style_and_quoted_keys_read`: case 78
- `case_79_a_tab_after_a_colon_before_a_comment_and_inside_a_value_is_no_fault`: case 79
- `case_80_the_characters_85_2028_and_2029_end_no_line`: case 80
- `case_81_a_merge_key_in_a_step_fails`: case 81
- `case_82_a_merge_key_at_the_root_in_a_block_and_in_params_fails`: case 82
- `case_83_a_merge_key_in_quotes_is_an_ordinary_key`: case 83
- `case_84_a_value_nested_deeper_than_the_format_fails_where_it_leaves_the_format`: case 84
- `case_85_more_than_255_flow_collections_inside_each_other_are_a_fault_of_the_syntax`: case 85
- `case_86_more_than_255_block_collections_inside_each_other_are_a_fault_of_the_syntax`: case 86
- `case_87_a_deep_value_under_an_unknown_field_fails_as_the_unknown_field`: case 87

#### `format_version.rs`

- `case_88_a_root_without_format_fails_at_its_start`: case 88
- `case_89_only_a_key_format_of_the_root_counts`: case 89
- `case_90_the_place_of_a_missing_format_is_the_start_of_the_root_mapping`: case 90
- `case_91_a_plain_value_that_is_no_decimal_number_fails_with_its_text`: case 91
- `case_92_a_value_in_quotes_fails_whatever_its_text`: case 92
- `case_93_a_block_scalar_fails_at_the_first_character_of_its_text`: case 93
- `case_94_a_format_with_nothing_after_the_colon_fails_at_the_colon`: case 94
- `case_95_a_list_and_a_mapping_fail`: case 95
- `case_96_a_format_above_1_is_not_supported`: case 96
- `case_97_the_format_0_is_not_supported`: case 97
- `case_98_the_largest_number_of_a_format_is_not_supported`: case 98
- `case_99_format_1_passes_wherever_it_stands_with_blanks_and_with_a_comment`: case 99
- `case_100_a_key_format_in_quotes_counts`: case 100
- `case_101_a_format_inside_another_mapping_does_not_count`: case 101
- `case_102_a_second_format_after_format_1_is_a_duplicate_key_whatever_its_value`: case 102
- `case_103_the_first_format_decides_when_it_is_not_1`: case 103

#### `fields.rs`

- `case_104_an_unknown_field_of_the_workflow_fails_with_the_fields_of_the_workflow`: case 104
- `case_105_an_unknown_field_of_a_step_fails_with_the_fields_of_a_step`: case 105
- `case_106_an_unknown_field_of_schedule`: case 106
- `case_107_an_unknown_field_of_concurrency`: case 107
- `case_108_an_unknown_field_of_defaults`: case 108
- `case_109_an_unknown_field_of_retries`: case 109
- `case_110_an_unknown_field_of_check`: case 110
- `case_111_an_unknown_field_of_a_command`: case 111
- `case_112_an_unknown_field_of_notify`: case 112
- `case_113_an_unknown_field_of_a_parameter`: case 113
- `case_114_the_workflow_version_is_not_a_field`: case 114
- `case_115_a_later_field_of_a_step`: case 115
- `case_116_a_later_field_of_schedule`: case 116
- `case_117_a_later_field_of_the_workflow`: case 117
- `case_118_a_later_field_of_notify`: case 118
- `case_119_a_later_field_at_another_place_or_in_another_case_is_an_unknown_field`: case 119
- `case_120_a_later_field_of_a_step_in_a_command_is_an_unknown_field`: case 120
- `case_121_a_missing_name`: case 121
- `case_122_a_missing_run_of_a_step`: case 122
- `case_123_a_missing_cron_fails_at_the_brace_of_a_flow_mapping`: case 123
- `case_124_a_missing_run_of_a_command`: case 124
- `case_125_a_key_written_twice_fails_at_the_second_key_with_or_without_quotes`: case 125
- `case_126_a_key_of_a_step_written_twice`: case 126
- `case_127_a_parameter_name_written_twice`: case 127
- `case_128_a_key_that_looks_like_a_number_or_a_boolean_is_its_text`: case 128
- `case_129_a_null_key_fails_as_a_null_text`: case 129
- `case_130_a_key_that_is_a_list_or_a_mapping_fails`: case 130

#### `values.rs`

- `case_131_a_null_optional_scalar_or_block_is_absent`: case 131
- `case_132_every_optional_field_of_a_step_and_of_a_command_may_be_null`: case 132
- `case_133_a_null_field_inside_a_block_is_absent_and_the_block_stays`: case 133
- `case_134_a_null_required_text_fails`: case 134
- `case_135_a_required_text_with_nothing_after_the_colon_fails_at_the_colon`: case 135
- `case_136_a_null_item_of_a_list_of_texts_fails`: case 136
- `case_137_a_null_list_fails`: case 137
- `case_138_a_null_map_parameter_step_or_command_fails`: case 138
- `case_139_a_null_type_fails_as_a_word_that_is_not_allowed`: case 139
- `case_140_null_and_the_empty_text_in_quotes_are_text`: case 140
- `case_141_a_text_field_takes_every_scalar_as_its_text`: case 141
- `case_142_a_boolean_is_true_or_false_in_three_spellings`: case 142
- `case_143_another_scalar_is_not_a_boolean`: case 143
- `case_144_a_boolean_in_quotes_fails`: case 144
- `case_145_a_list_and_a_block_scalar_are_no_boolean`: case 145
- `case_146_a_whole_number_in_the_forms_that_the_library_takes`: case 146
- `case_147_another_scalar_is_not_a_whole_number`: case 147
- `case_148_a_whole_number_in_quotes_fails`: case 148
- `case_149_zero_fails_at_the_key`: case 149
- `case_150_max_runs_and_backoff_are_whole_numbers`: case 150
- `case_151_on_overlap_is_one_of_its_words_with_or_without_quotes`: case 151
- `case_152_another_scalar_is_not_a_word_of_on_overlap`: case 152
- `case_153_a_list_and_a_mapping_that_is_not_one_word_are_no_word`: case 153
- `case_155_mode_and_type_are_one_of_their_words`: case 155
- `case_156_a_duration_without_a_unit_fails_with_the_text_of_the_contracts`: case 156
- `case_157_a_name_that_breaks_its_rule_fails_with_the_text_of_the_contracts`: case 157
- `case_158_every_name_and_duration_fails_with_the_text_of_its_contract_type`: case 158
- `case_159_a_duration_in_quotes_and_a_timeout_of_zero_read`: case 159
- `case_160_a_scalar_or_a_mapping_where_a_list_is_expected_fails`: case 160
- `case_161_a_scalar_or_a_list_where_a_mapping_is_expected_fails`: case 161
- `case_162_a_list_or_a_mapping_where_a_single_value_is_expected_fails`: case 162
- `case_163_a_default_written_as_a_boolean_is_a_boolean`: case 163
- `case_164_a_default_written_as_a_whole_number_is_a_whole_number`: case 164
- `case_165_a_default_with_a_fraction_or_an_exponent_is_a_number_with_a_fraction`: case 165
- `case_166_every_other_default_is_text`: case 166
- `case_167_a_default_that_is_not_finite_fails`: case 167
- `case_168_a_default_that_is_null_or_a_list_fails_at_the_key`: case 168
- `case_169_a_default_that_is_a_mapping_fails_at_the_value`: case 169
- `case_170_a_whole_number_outside_the_range_of_a_default_fails`: case 170
- `case_171_a_fault_that_the_reader_has_no_words_for_keeps_the_text_of_the_library`: case 171
- `case_172_the_faults_of_validation_and_of_the_schedule_read`: case 172

#### `messages.rs`

- `case_173_the_text_of_every_variant`: case 173
- `case_174_the_place_of_every_variant`: case 174
- `case_175_a_place_is_written_as_a_line_and_a_column_and_is_ordered_so`: case 175
- `case_176_a_column_counts_characters_not_bytes`: case 176
- `case_177_a_tab_is_one_column`: case 177
- `case_178_a_key_outside_ascii_is_shown_as_it_is`: case 178
- `case_179_a_line_far_down_the_file_is_counted`: case 179
- `case_180_a_long_key_is_cut_to_64_characters_in_the_text_and_kept_whole_in_the_field`: case 180
- `case_181_the_cut_never_splits_an_escape`: case 181
- `case_182_a_line_break_and_a_quote_in_a_key_are_written_as_escapes`: case 182
- `case_183_a_message_of_the_contracts_is_cut_to_300_characters`: case 183
- `case_184_a_control_character_in_a_message_is_written_as_an_escape_before_the_cut`: case 184
- `case_185_a_long_value_and_a_long_tag_are_cut_in_the_text`: case 185

#### `bounds.rs`

- `case_186_collections_nested_up_to_the_size_limit_are_a_fault_of_the_syntax`: case 186
- `case_187_lines_indented_one_blank_more_each_are_a_fault_of_the_syntax`: case 187
- `case_188_one_long_key_and_one_quote_that_is_not_closed_are_faults_of_the_syntax`: case 188
- `case_189_one_long_value_and_a_file_of_comments_read`: case 189
- `case_190_as_many_steps_as_the_size_limit_holds_read`: case 190
- `case_191_seven_thousand_parameters_read`: case 191
- `case_192_a_document_marker_on_every_line_fails_at_the_second_document`: case 192
- `case_193_aliases_nested_thirty_levels_deep_fail_at_the_first_anchor`: case 193
- `case_194_a_name_as_long_as_the_size_limit_holds_fails_with_a_cut_message`: case 194

#### `skeleton.rs`

- `case_195_the_workflow_files_of_the_skeleton_read`: case 195
- `case_196_the_file_bad_of_the_skeleton_fails_with_its_unknown_field`: case 196
- `case_197_a_step_without_a_timeout_reads`: case 197

### Case left out

- **Case 154** (`on_overlap: {skip: ~}` and `{skip: }` read as `skip`) has no acceptance test, as design review 1, finding 3 asks and the main session confirmed: it would freeze the mapping form of an enum (A8), which the contracts owner is expected to close, and that fix would then need a change of frozen tests of 100. It is passed to the developer as a unit test inside `crates/pero-workflow`, or as no test, as 011 does for S12 row d. Ex77 of the specification is the same file and is not tested either. Cases 153 and 171, which assert faults of other mapping forms, stay as specified.

Nothing was written for what the specification does not state: block scalars where a whole number is expected, the forms `|-` and `>-`, an empty block scalar (finding 7) and the edges of V8 (finding 8). Case 145 is a case of kind A and is covered as written.

### Texts that are not compared

As section 8 and finding 11 say: the `message` of a `Syntax` fault (the variant, the place where the case gives one, and that the message is not empty), what follows `not valid here: ` (case 171) and the message of a whole number that is too large for a `default` (case 170: the variant, the place, not empty). The contract texts of V6 are not written down a second time either: the tests take them from `text.parse::<T>()` of the contract type and put them through C; only cases 156 and 157 also give the text, as their cases do.

### Where a test asserts more than the text of its case

Each of these follows from a statement of the specification and holds on the stand-in. None changes an expected value of a case.

- Every fault of every test goes through `check_fault`: the message rules of the test cases (M2 to M5) and, beyond them, that the `Display` text is the one that M1 gives for the fields of the fault. `display_of` and the place rule are matches that name every variant and every field of `ParseError`, so a variant or a field more or less does not compile.
- Cases 2, 3 and 4 also check the sizes of the document sets of 011 (17, 24, 63, 10). Case 7 also checks that its files give the 16,116 inputs that design review 1 counted, six of the seven files having at most 200 bytes.
- Where a case says “reads” and names one field, some tests compare more: the whole block (cases 133, 146, 150, 151), `HEAD` for the first two files of case 79 and the second of case 189, the absent timeout of case 197, the kind of a number (cases 164, 165).
- Where a case gives the variant and the place of an unknown field without its list, the test compares the whole fault with the list of K1 (cases 24, 27, 36, 39, 42, 59, 80, 87, 128, 176, 178, 179).
- Cases 177, 183, 184 and 194 compare the whole message, which V6 and M3 fix: C of the `Display` text of the contract error. Cases 180, 181, 182 and 185 compare the whole `Display` text, not only the part the case quotes.
- Case 190 checks that its two files hold more than 14,000 and 17,000 steps, and the tests of section 9 that their files are within the size limit: checks of the test's own files.

### How the tests were checked without the implementation

`parse_bytes`, `Place`, `MAX_WORKFLOW_BYTES` and the fifteen variants of `ParseError` do not exist in `crates/pero-workflow` yet. So the committed tree does not compile the test binary `workflow_parse` until development: `cargo check -p pero-acceptance --test workflow_parse` fails with missing names of `pero_workflow` only, and so do `cargo test --workspace` and `cargo clippy --workspace --all-targets`. `cargo build --workspace --locked` and `cargo fmt --all -- --check` pass on the committed tree, and the other test binaries of the crate compile (`contracts_workflow` and `skeleton` were checked).

A stand-in under `target/standin-100/` of this worktree, with a workspace of its own, never committed: a package named `pero-workflow`, and a package `accept` whose one test target is `tests/acceptance/tests/workflow_parse/main.rs` by path, with the lints of `tests/acceptance/Cargo.toml`, a copy of the root `clippy.toml` and a copy of the root `Cargo.lock` (`serde-saphyr` 3.2.0, `granit-parser` 3.1.1). The stand-in is the prototype of the designer (`target/design-probe-100/probe/src/pipeline.rs`), changed to the interface of section 5: `allowed` for `known`, no `TooDeep`, the derives of `Place`, `parse` added. Where a test and the stand-in could have disagreed, the specification decided; they did not disagree anywhere.

All on macOS (aarch64), with the toolchain of `rust-toolchain.toml`:

- `cargo test --offline --test workflow_parse`: 196 passed, 0 failed, on the first run and on five more, one of them with `--test-threads=1`. A run takes about 2 seconds in a debug build.
- `cargo clippy --offline -p accept --all-targets -- -D warnings`: no warning. The same with `--target x86_64-unknown-linux-gnu`: no warning. That clippy really looks at the test target was checked once with `-W clippy::pedantic`, which reports.
- `cargo fmt --all -- --check` at the root of the worktree: passes.
- Nothing was run on Linux; only the linter was run for the Linux target. The tests read no file, no clock and no environment, so nothing in them depends on the system.

Seeded faults: 102, each put alone into the stand-in by `target/standin-100/faults.py`, which rebuilds and runs the 196 tests for each.

- 95 make at least one test fail. Among them: the size limit off by one, the size judged after the encoding, a wrong offset of `NotUtf8`; an empty file reported as something else; a second document, an anchor or a tag ignored; a tag placed at its node or written without its `!`; a `*` or `&` without a name reported as a fault of the syntax; a column counted from 0; an empty `Syntax` message; `format` accepted in quotes, with a leading zero, inside another mapping, as the last of two, as any number, as `0`, or judged after the fields; a quoted key `format` not seen; the options of stage 5 one by one (`yes` as a boolean, underscores, leading zeros, duplicate keys, merge keys) and all at once; later-wave fields at any place or at none; the list of `allowed` sorted; a missing field placed at the root; every message of V1 to V9 reworded or swapped; Q cut at 63, 65 or 80 characters, never cut, cut by the characters of the value, or without its `...`; C cut at 299 or 301 characters or never; `place()` wrong for a variant; `Place` written or ordered differently; the `Display` text of each variant reworded; `parse` skipping stages.
- 1 does not compile, which is the catch: a field added to `InvalidValue` (a source), because the tests build every variant from all its fields.
- 6 pass all tests. None of them can be seen through the public interface with the files of the cases:
  - The event of an alias reported as `Anchor`: an alias to an anchor that exists always comes after that anchor, which fails first (O2); every other alias is reported through the error of the parser.
  - A `Syntax` message that is not put through C; C that does not escape control characters; C that keeps full stops at the end. No text of the parser, of the library or of a contract error that a file reaches holds a control character or ends with a full stop (design review 1, finding 10). These are the unit cases 201 and 203.
  - The `Display` text of `DuplicateKey` with the key uncut. A key that is written twice is a field name or a parameter name that was accepted once, so it has at most 64 characters and nothing to escape. Unit case 202 covers Q itself.
  - `parse` that trims its text before reading: no file of case 5 starts or ends with something that trimming changes the result of. G2 is checked on the files that case 5 names.
- One of the 95 was seeded twice: its first form, a `format` key counted at any depth, changed nothing in the stand-in because of how it pairs keys and values; the second form, which takes the `format: 1` of an inner mapping, fails case 101.

### For the developer

- The tests are frozen. They use the names of section 5 exactly: `pero_workflow::{parse, parse_bytes, MAX_WORKFLOW_BYTES, ParseError, Place}`, the fields `line` and `column`, and every variant with every field (`UnknownField { place, field, allowed }` with `allowed: Vec<&'static str>`; `LaterField` and `MissingField` with `&'static str`). A field or a variant more or less does not compile.
- `Place` needs `Ord` by line first and then column (case 175), and `ParseError` needs `Eq` (case 8).
- Case 154 is yours as a unit test, or as no test: see “Case left out”.
- The texts after `invalid YAML: ` and after `not valid here: ` are not compared, but both messages must not be empty.
- Case 7 reads 16,116 inputs and case 179 a file of 120,000 lines; the tests of section 9 read files of 262,144 bytes. The whole binary takes about 2 seconds on the stand-in in a debug build.

### Leftovers

All under `target/` of this worktree, ignored by git, never committed. They can only be removed with `rm`, with `cargo clean` at the root of the worktree, or with the worktree itself.

- `target/standin-100/`: `Cargo.toml`, `Cargo.lock`, `clippy.toml`, `pero-workflow/` (the stand-in), `accept/` (the package with the test target), `lib.orig.rs` (the stand-in without a fault), `faults.py`, `faults.out`, `faults.json`, `faults-part.json` (the seeded faults and their results) and `testlist.md` (the list above). Its build output was removed with `cargo clean`.
- The designer's and the reviewer's leftovers, `target/design-probe-100/` and `target/design-review-1-100/`, are unchanged.

Nothing is running: no build, no test run and no other process was left behind.

## Development, iteration 1

### What was built

The reader of workflow files in `crates/pero-workflow`, as section 5 and section 6 of the specification say. No dependency was added and `crates/pero-workflow/Cargo.toml` is unchanged; nothing outside `crates/pero-workflow/src/` and this file was touched.

- `src/lib.rs`: the crate documentation and the exports `parse`, `parse_bytes`, `MAX_WORKFLOW_BYTES`, `ParseError`, `Place`. The stub of 020 and its unit test are gone.
- `src/error.rs`: `Place`, `ParseError` with its fifteen variants, their `Display` texts through `thiserror` and `place()`; Q (`quoted`) and C (`clipped`) of M3. No variant has a source. The enum has 64 bytes at most (a unit test asserts it), far under what clippy's `result_large_err` allows, so the form of the specification is kept as it is.
- `src/read.rs`: the five stages.
  - Stages 1 and 2: the length, then `std::str::from_utf8`.
  - Stages 3 and 4: one pass over the events of `serde_saphyr::granit_parser::Parser`, with `emit_anchor_events` on and `emit_comments` off. It refuses a tag, an anchor, an alias and a second document, turns an error of the parser into `Syntax` (or into `Anchor` and `Alias` for the two kinds that section 10 names), notes the place of the root mapping and the value of the first root key `format`, and judges that value after the pass.
  - Stage 5: `serde_saphyr::from_str_with_options::<Workflow>` with the six options of section 6.7, and one function, `fault`, that turns an error of the library into a `ParseError` by the table of section 10.

Section 10 was followed as written; the prototype itself was no longer there (`target/` had been cleared), so the code was written from the specification and the sources of the two libraries.

### Unit tests and their cases

16 unit tests. In `src/read.rs`:

| Case | Test |
| --- | --- |
| 199 | `a_fault_for_which_the_library_names_no_place_has_the_place_of_the_root` |
| 200 | `a_duplicate_key_for_which_the_library_names_no_key_has_an_empty_key` |
| 201 | `a_fault_of_the_syntax_that_only_stage_5_sees_is_one_line_without_a_full_stop` |
| 204 | `every_error_of_the_library_has_its_fault`: one error of each row of the table of section 10, built by hand, the ten later-wave fields in and out of their place, and four errors that fall to V9 |
| 205 | `a_file_reads_to_its_workflow_and_an_unknown_field_fails`, which replaces the unit test of 020, case 67 |
| 154 | `the_mapping_form_of_a_word_reads_as_the_word`: `on_overlap: {skip: ~}` and `{skip: }`. A unit test, as design review 1, finding 3 asks, so the contracts owner can change it without touching frozen tests |

In `src/error.rs`:

| Case | Test |
| --- | --- |
| 202 | `a_value_in_quotes_is_cut_at_64_characters_and_never_inside_an_escape` |
| 203 | `a_text_that_is_taken_over_is_cut_at_300_characters_and_has_no_control_character` |

Beyond the cases: `a_fault_of_a_value_names_the_value_as_the_file_has_it`, `an_anchor_on_the_root_fails_as_an_anchor`, `a_format_version_is_written_in_decimal_digits`, `only_the_first_key_format_of_the_root_is_judged`, `the_size_is_judged_first_and_the_encoding_second` in `read.rs`; `a_place_is_written_as_a_line_and_a_column`, `the_text_of_an_unsupported_format_is_the_text_of_the_contract_error`, `the_fault_is_small_enough_to_be_returned_by_value` in `error.rs`.

The errors of the library can be built by hand only without a place (`Location::UNKNOWN` is the one public constructor of a location), so case 204 checks the variant and the message of each row with the place of the root; the places and “the value as written” are checked on real files by the acceptance tests and by `a_fault_of_a_value_names_the_value_as_the_file_has_it`.

### Departures from the specification

None from a statement of section 6. Four things a reviewer should know, each inside what the statements leave open:

- **Where stage 3 reports a root that is not a mapping, and an empty document (O2, Y1, Y7).** It reports them when it meets the root, not after the rest of the file was read: `- a` followed by an unclosed quote fails as “this one is a list”, and `---`, `---` and a workflow fails with `Empty`, as design review 1, finding 9 describes for the prototype. This is the reading of O2, “the first fault that it meets when it reads the file from its start”. Only `format` (stage 4) waits for the end of the pass, as O1 asks. One exception keeps Y4 true: the parser reports an anchor right after the event of its node, so the fault of a root waits for one more event, and `&a hello`, `&a [x]` and `&a` alone fail with `Anchor`, not with the fault of the root.
- **A message is never empty.** If the parser or the library gave a description that is empty after C, the message is `no description of the fault is known`. No file is known that reaches it; it keeps “the message must not be empty” of section 8 true for every input.
- **`NonFiniteFloat`** shows the value as the file has it (the span of the library), as V8 says, and falls back to the value that the library carries when the library names no place.
- **Stage 5 errors `MultipleDocuments` and `UnknownAnchor`** of the library become `SeveralDocuments` and `Alias`. Section 10 does not list them; stage 3 finds both first, so no file is known that reaches them.

### P3 findings of design review 1 that the code touches

- **Finding 6, second half** (the last arm over the `#[non_exhaustive]` events): closed. The pass names every kind of event it knows, and its last arm refuses anything else with `Syntax` and the message `an element of YAML that this version of Pero does not read`, so a kind that a later version of the parser adds cannot pass stage 3 unseen. `emit_comments` is set to off explicitly, so that a build in which another crate turns on the `comments` feature of the parser does not send comment events into that arm. The budgets of the library (`max_anchors`, `max_aliases`, `max_documents`, `reject_unsupported_tags`) were not set in stage 5: section 6.7 says “every other option is the default”.
- **Finding 7** (a block scalar where a boolean or a whole number is expected): not specified, and the code gives what the reviewer saw, with one difference for the empty block scalar: the message ends with `not ""` and not with nothing.
- **Finding 10** (C and Q escape different sets): left as specified. The frozen helper `c` of the acceptance tests is the narrow set, and unit case 203 defines it; widening it is a change of M3.
- Findings 1, 2, 3 (but for the unit test of case 154), 4, 5, 8, 9, 11 and 12 are about the specification, other tasks or the person; no code for them.

### Acceptance test defects

None found. All 196 frozen tests pass unchanged.

### What was run

All on macOS (aarch64), each with a time limit, on the tree of the commit:

| Command | Result |
| --- | --- |
| `cargo test -p pero-workflow --locked` | 16 passed, 0 failed |
| `cargo test -p pero-acceptance --test workflow_parse --locked` | 196 passed, 0 failed (on the first run of the code and on two more, one of them inside `scripts/check.sh`) |
| `cargo test -p pero-acceptance --test skeleton --locked` | 43 passed, 0 failed |
| `scripts/check.sh` | green: dashboard, formatting, linter, build, every test of the workspace |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | no warning |
| `cargo build --workspace --locked` | builds; `Cargo.lock` unchanged |

`git diff --exit-code b673149 HEAD -- tests/acceptance/ Cargo.lock` is checked after the commit; the final message of the session gives its result.

### Not verified, and Linux

Nothing ran on Linux; only the linter ran for the Linux target. The reader reads no file, no clock and no environment, uses no `cfg`, no thread and no float arithmetic of its own, and both libraries are pure Rust at the versions of `Cargo.lock`, so no difference is expected. What could differ in principle: the `Debug` form of a `str`, which Q is built on, depends on the Unicode tables of the Rust standard library, which `rust-toolchain.toml` pins for both systems; and the size of `ParseError`, asserted as at most 64 bytes, is the same on every 64-bit target but would be smaller, not larger, on a 32-bit one.

No fuzzing beyond the 16,116 inputs of acceptance case 7 was run on this code; the 1,500,000 mutated files of design review 1 were run on the prototype, not on it.

### Leftovers

- `target/check-100.log` in this worktree: the output of `scripts/check.sh`. Under `target/`, ignored by git; it goes with `cargo clean` or with the worktree.
- The build output under `target/` was left in place for the code review. The leftovers of the earlier steps under `target/` were already gone when this step started.

Nothing is running.

## Code review, iteration 1

Verdict: approved. `code-review-1.md` holds ten P3 findings and no P0, P1 or P2 finding. Nothing of the product, of the tests or of the specification was changed.

### What was run

On the unchanged tree at 5ac1720, on macOS (aarch64), each with a time limit that ends the program itself:

| Check | Result |
| --- | --- |
| The unit tests of `pero-workflow` | 16 passed |
| The acceptance binary `workflow_parse` | 196 passed |
| The acceptance binary `skeleton` | 43 passed |
| `scripts/check.sh` | green |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | no warning |
| `git diff --exit-code b673149 HEAD -- tests/acceptance/ Cargo.lock` | exit 0; under `tests/acceptance/` the branch differs from main only in `tests/workflow_parse/**` and in the one line of the manifest |
| 354 edge inputs, 8,000,000 mutated, generated and random inputs and 84 hostile shapes against the real crate | no panic and no broken rule; worst at the size limit 47.9 ms and 13.2 MB for one read; stack needed: 160 KiB in a release build, 1,152 KiB in a debug build |
| Mutation pass, 164 mutants in a scratch copy | 141 caught, 0 not compiling, 23 pass: 20 cannot be told apart by a file with these libraries and contracts, 3 are gaps of the tests (finding 6) |

### For the main session

- Findings 1, 2 and 3 are places where a statement of section 6 (E4, K5 with Y10, Y6) says more than the library does. The code follows the library. They are P3, as the same kind was in design review 1 (findings 7 to 9), and need a decision of the designer or the person: correct the statement or make the reader stricter in a later task.
- Finding 5 is for the contracts or a later task: a name or a duration that breaks its rule is repeated up to about 290 characters, which matters for a value pasted into `secrets`.
- Finding 6 names three unit tests for the backlog; finding 7 one line of `read.rs`.
- Finding 10: a key nested 64 levels makes the library recurse; a release build needs 160 KiB of stack and a debug build more than 1 MiB (of the 2 MiB of a default thread). Nothing fails today. A lower `max_depth` in stage 5 would bound it and needs a word in 6.7 of the specification.
- Nothing ran on Linux.

### Leftovers

`target/review-1-100/` in this worktree, about 1 MB, ignored by git: the probe crate `probe/`, the scratch workspace of the mutation pass `ws/`, `mutate.py`, `r76.py`, `mutants.jsonl` and the outputs of the runs. The build output of both scratch workspaces was removed with `cargo clean`. The folder goes with `cargo clean` in the worktree or with the worktree; only `rm` could remove it alone.

Nothing is running.

## Development, iteration 2

One finding, from the main session (P1, “Push once per task” and “Merge” of `CLAUDE.md`): after task 120-wrapper-run reached main (353f3be), the branch no longer merged with main. No product code, no test and no file under `tests/acceptance/` was changed by hand.

### The merge

`git merge origin/main` on ae181a0 gave the merge commit 3d28b66. One file conflicted, `Cargo.lock`, in the dependency list of the package `pero-acceptance`: this task had added `"pero-workflow",` and main `"pero-wrapper",` at the same place. Both lines are kept, `"pero-workflow",` before `"pero-wrapper",`, the alphabetical order Cargo writes. Nothing else of the lock was touched by hand. `tests/acceptance/Cargo.toml` and `docs/open-questions.md` merged by themselves.

Cargo agrees with the result: `cargo build --workspace --locked` passes and leaves `Cargo.lock` byte for byte as resolved, and `git diff origin/main -- Cargo.lock` is exactly one added line, `"pero-workflow",`.

### Freeze checks, at 3d28b66

- `git diff --exit-code b673149 HEAD -- tests/acceptance/tests/workflow_parse/`: empty, exit 0.
- `git diff b673149 HEAD -- tests/acceptance/Cargo.toml Cargo.lock` and `git diff 657cad7 origin/main -- tests/acceptance/Cargo.toml Cargo.lock` show the same three added lines: `"pero-wrapper",` in the list of `pero-acceptance` and `"log",` in the list of `pero-wrapper` in the lock, and `pero-wrapper = { workspace = true }` in the manifest. So these two files differ from the freeze commit only by what main changed in them.
- `git diff --name-status origin/main...HEAD -- tests/acceptance/` lists `M tests/acceptance/Cargo.toml` and the twelve added files of `tests/acceptance/tests/workflow_parse/`, nothing else. The two-dot form against origin/main lists the same.

### What was run

On the merged tree at 3d28b66, on macOS (aarch64), outputs under `target/dev-100-i2/`. `scripts/check.sh` and the Linux linter ran under `timeout 540`; the three test commands ran under the 600 s limit of the session’s shell only. None came near a limit.

| Command | Result |
| --- | --- |
| `cargo build --workspace --locked` | builds; `Cargo.lock` unchanged |
| `cargo test -p pero-workflow --locked` | 16 passed, 0 failed |
| `cargo test -p pero-acceptance --test workflow_parse --locked` | 196 passed, 0 failed |
| `cargo test -p pero-acceptance --test skeleton --locked` | 43 passed, 0 failed |
| `scripts/check.sh` | green, exit 0: 41 test result lines, 1,212 passed, 0 failed, 0 ignored; the wrapper tests of task 120 ran only here |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | no warning |

After `scripts/check.sh`, `pgrep -fl` for `pero wrapper`, `pero daemon` and `pero_wrapper-` found nothing. Nothing ran on Linux.

### Leftovers

`target/dev-100-i2/` in this worktree, ignored by git: the outputs of the runs and a copy of the resolved lock. It goes with `cargo clean` or with the worktree.

Nothing is running.

## Code review, iteration 2

Verdict: approved. `code-review-2.md` holds no new finding. It reviewed the merge alone (3d28b66 and 5c8ae49): the merge is a true merge of ae181a0 and 353f3be, its only hand resolution is the one line of `Cargo.lock`, the crate and the frozen tests are byte for byte what was approved, and task 120 touches nothing this task relies on. Nothing of the product, of the tests or of the specification was changed.

### What was run

On the unchanged tree at 5c8ae49, on macOS (aarch64), under `timeout`, outputs under `target/cr2-100/`:

| Check | Result |
| --- | --- |
| `scripts/check.sh`, twice, the second time after `cargo clean -p pero-workflow -p pero-acceptance` | green both times: 41 test results, 1,212 passed, 0 failed, 0 ignored |
| `cargo test -p pero-acceptance --test workflow_parse --locked` | 196 passed |
| `cargo test -p pero-workflow --locked` | 16 passed |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | no warning |
| `cargo build --workspace --locked`, `cargo metadata --locked`, and `cargo metadata --offline` without `--locked` | pass; `Cargo.lock` unchanged |
| The freeze checks against b673149 and main 353f3be | as the developer reports |

### For the main session

While the review ran, main moved from 353f3be to 3c43189 (131-config-spaces). The branch holds 353f3be. `git merge-tree --write-tree HEAD 3c43189` reports no conflict; the check on that merged tree was not run and belongs to the publish step. Checks written with `origin/main` now show the change of 131 beside that of this branch.

### Leftovers

`target/cr2-100/` in this worktree, 44 files and under 1 MB, ignored by git; `code-review-2.md` lists them. The folder goes with `cargo clean` or with the worktree; only `rm` could remove it alone. The trial merge left the unreferenced tree 5639f95 in the object store, which `git gc` drops.

Nothing is running.

## Integration, iteration 2

Verdict: approved. `integration-2.md` holds no new finding.

Main 3c43189 (131-config-spaces) was merged into the branch with `git merge --no-edit origin/main`, without a conflict: merge commit cfc5783. The freeze checks hold on the merged tree: the twelve files of `workflow_parse` are those of b673149, the branch changes under `tests/acceptance/` only `Cargo.toml` (one line, `pero-workflow = { workspace = true }`, under `[dev-dependencies]`) and adds the twelve frozen files, `Cargo.lock` differs from main by the one line `"pero-workflow",`, and `crates/pero-workflow` is byte for byte what ae181a0 holds.

On the merged tree, on macOS (aarch64), under `timeout`, outputs under `target/it2-100/`: `scripts/check.sh` green with 42 test results, 1,296 passed, 0 failed, 0 ignored; `cargo build --workspace --locked` with a clean tree afterwards; the Linux-target clippy without a warning; `workflow_parse` 196 passed three times; `pero-workflow` 16 passed three times; `skeleton` 43 passed; the release build of `pero`; and frozen case 81 of 010 alone. Task 131 changed nothing outside its crate, its tests and its task folder but one lock line under `pero-config` and its section of the open questions, so it does not meet this task.

### Leftovers

`target/it2-100/` in this worktree, 21 files, ignored by git; `integration-2.md` lists them. It goes with `cargo clean` or with the worktree.

Nothing is running.

## Publish

Main 7273b52 (150-api-server) was merged into the branch at 49e8695 with `git merge origin/main`, without a conflict: merge commit 1fe07b8. No code and no test was changed in this step.

On the merged tree, on macOS (aarch64), each under `timeout`, outputs under `target/publish-100/`:

| Run | Result |
| --- | --- |
| `scripts/check.sh` | green: 43 test results, 1,376 passed, 0 failed, 0 ignored; `workflow_parse` 196 passed |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | no warning |
| `cargo build --workspace --locked` | passes; `git status --porcelain` empty afterwards, `Cargo.lock` unchanged |

Freeze checks on the merged tree:

- `git diff --exit-code b67314938359b6e53c42c4201171b488121509ca HEAD -- tests/acceptance/tests/workflow_parse/` shows nothing.
- `git diff --name-status origin/main...HEAD -- tests/acceptance/` lists `tests/acceptance/Cargo.toml` as modified and the twelve files of `tests/acceptance/tests/workflow_parse/` as added, and nothing else.
- Against origin/main, `Cargo.lock` differs by the one added line `"pero-workflow",` and `tests/acceptance/Cargo.toml` by the one added line `pero-workflow = { workspace = true }` under `[dev-dependencies]`.
- `git diff ae181a0 HEAD -- crates/pero-workflow` is empty.

### Leftovers

`target/publish-100/` in this worktree, ignored by git: `check.log`, `clippy-linux.log`, `build.log`. It goes with `cargo clean` or with the worktree.

No run hit its time limit and nothing is running.
