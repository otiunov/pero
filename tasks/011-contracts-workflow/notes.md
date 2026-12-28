# 011-contracts-workflow: notes

## Design, pass 1, iteration 1

Written: `spec.md`, `test-cases.md`, and the assumptions A1 to A23 in `docs/open-questions.md` under `## 011-contracts-workflow`.

How the values were checked. A throwaway implementation of the interface of `spec.md`, section 5, lives outside the tracked tree, in `target/design-probe-011/probe/` of the task worktree: a package of its own with a path dependency on `crates/pero-contracts` and the library versions of `Cargo.lock`. It is a design aid, not a draft of the code: the acceptance test author and the developer work from `spec.md` and `test-cases.md`.

- `src/lib.rs`: the interface, about 730 lines. It passes `cargo clippy` with the workspace deny list and the workspace `clippy.toml`.
- `tests/final.rs`: cases 3 to 75 of `test-cases.md`; the number in a test name is the case number. 46 tests pass.
- `tests/doc_sets.rs`: reads `spec.md` and `test-cases.md` themselves and checks the text as written there: the example of section 3.2, the named documents, the four document sets, the tables of cases 35, 36, 42 and 43, the lists of cases 38 and 44, the JSON texts of case 46, and how every inline document of the case tables reads. 5 tests pass.
- `tests/extra.rs`: the generated schema printed in full, the edge cases of S12, the ASCII table of case 76, and how the default parser options read `yes`, `no`, `0x10` and similar spellings.
- `tests/cases.rs`, `tests/explore.rs`: earlier explorations of `serde-saphyr`, `schemars` and `jsonschema`.

To run it again: `cd target/design-probe-011/probe && cargo test --offline`, then `cargo clean` in that folder.

Facts found on the way that the specification relies on:

- With `serde-saphyr` 3.2.0 and default options a `String` field takes any scalar that is not null as its text, a derived struct does not read from a YAML sequence, and a typed error is wrapped: `error.without_snippet()` gives `serde_saphyr::Error::SerdeUnknownField { field, expected, location }`.
- With the same options `yes`, `no`, `on`, `off`, `y` and `n` are booleans, also when the document is read into a `serde_json::Value`; `0x10`, `1_000`, `010` and `.5` are numbers. This is why the valid set uses `run: ./y.sh` and not `run: y`.
- `#[schemars(extend("maximum" = …))]` adds the keyword next to the generated ones, also on a field of type `Option<NonZeroU32>`.
- `jsonschema` 0.67.0 with default features off validates draft 2020-12 with local `$ref`s, and its patterns do not match a name with a line feed at the end, as the types do not.

## For the main session

- Types that 012 and 013 may take by path once this task is merged, without a change here: `pero_contracts::workflow::{ParamName, ParamValue, PoolName, SecretName, VarName}`, and `Hook` for the default notifications of a space.
- Shared files: the developer moves the `serde_json` line in `crates/pero-contracts/Cargo.toml` (010 rule K3; 012 may make the same edit), the acceptance test author adds `jsonschema = { workspace = true }` to `tests/acceptance/Cargo.toml`, and both change `Cargo.lock`. `src/lib.rs` is not touched.
- No new task. One open point for the board: no task serves the workflow schema to users yet (assumption A3).

## Scratch files

- `target/design-probe-011/` in the task worktree, ignored by git. Its build output, about 900 MB, was removed with `cargo clean` in `target/design-probe-011/probe`; the sources that remain are about 230 KB. The next `cargo clean` in the worktree removes them with the rest of `target/`. Nothing was written to the system temp directory, and nothing is left that needs `rm`.

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` at commit e39f040, without any code of `crates/pero-contracts/src/workflow/`. Nothing in the specification was missing for a test, and no case had to be written in a way that depends on how `serde_json` reads floating-point numbers with 15 to 17 digits (design review 1, finding 2): the only fractions in the tests are 0.5, 3.0, -2.25 and 1.5.

Files added or changed under `tests/acceptance/`; these are the files to freeze:

- `tests/acceptance/Cargo.toml` (changed): the one line `jsonschema = { workspace = true }` under `[dev-dependencies]`, between `jiff` and `pero-contracts` (specification, section 7).
- `tests/acceptance/tests/contracts_workflow/main.rs` (added): the module list of the one test target, `contracts_workflow`.
- `tests/acceptance/tests/contracts_workflow/support.rs` (added): helpers, no tests. It holds the conventions of `test-cases.md`: `MIN`, `MINV`, `T`, `S`, `EXAMPLE`, the named documents and the four document sets.
- `tests/acceptance/tests/contracts_workflow/skeleton.rs` (added)
- `tests/acceptance/tests/contracts_workflow/names.rs` (added)
- `tests/acceptance/tests/contracts_workflow/params.rs` (added)
- `tests/acceptance/tests/contracts_workflow/reading.rs` (added)
- `tests/acceptance/tests/contracts_workflow/scalars.rs` (added)
- `tests/acceptance/tests/contracts_workflow/settings.rs` (added)
- `tests/acceptance/tests/contracts_workflow/later.rs` (added)
- `tests/acceptance/tests/contracts_workflow/json_form.rs` (added)
- `tests/acceptance/tests/contracts_workflow/schema.rs` (added)
- `tests/acceptance/tests/contracts_workflow/no_panic.rs` (added)

Outside `tests/acceptance/`, the same commit changes `Cargo.lock`: it is what Cargo wrote for the new line, resolved offline. It gains 52 packages, `jsonschema` 0.67.0 and what it needs, and the second version of `syn` that comes with them; `serde_json` stays at 1.0.157. Every version equals the one the design was checked with, except `tokio`, which is 1.55.1 here and 1.55.0 in the lock of the design probe; it is never compiled for Linux or macOS through this line. No file of `tests/acceptance/tests/contracts_foundation/` and nothing in `tests/acceptance/src/` is touched; with the new lock file `cargo test --offline --locked -p pero-acceptance --test contracts_foundation` passes, 92 tests.

Run the new tests with `cargo test -p pero-acceptance --test contracts_workflow`. The target does not compile until the developer has built the interface of section 5 of the specification.

How the tests were checked before the freeze. The designer's probe in `target/design-probe-011/probe` was used as a black box: a scratch workspace under `target/acceptance-probe-011/` re-exports its `workflow` module as `pero_contracts::workflow` and builds the test target from the files above. I did not read the sources or the tests of the probe, only its manifest, its lock file and the one line that declares its module. Against it the 74 tests compile and pass, `cargo clippy --all-targets -- -D warnings` with the workspace `clippy.toml` is clean for the test target, and `cargo fmt --all -- --check` passes. A scratch test also printed the error of every document that must fail, and each fails for the reason its case names. Every expected value comes from `test-cases.md`; none was taken from the probe.

Where a test checks slightly more than its case words, always from a statement of the specification:

- Case 12 runs `new` and `parse` for both `VarName` and `SecretName` (N4).
- Case 54 also checks the ids of the four steps, and case 56 that document 4 has no schedule.
- Case 75 also checks that `new` and `parse` agree for every input (N1, N3, N4) and that `check_value` accepts the input as the one choice (P6).

The tests, 74 in all. The number in a test name is the number of the test case it covers. Every case of kind A is covered: 1 and 3 to 75.

| File | Test | Case |
| --- | --- | --- |
| `skeleton.rs` | `skeleton::case_01_every_item_is_reached_through_the_workflow_module` | 1 |
| | `skeleton::case_03_every_type_is_a_value_that_threads_may_share` | 3 |
| `names.rs` | `names::case_04_a_pool_name_follows_the_base_name_rule_and_keeps_its_text` | 4 |
| | `names::case_05_a_pool_name_fails_with_a_name_error_that_says_pool_name` | 5 |
| | `names::case_06_a_parameter_name_accepts_lower_case_digits_and_underscores` | 6 |
| | `names::case_07_a_parameter_name_checks_empty_then_length_in_characters` | 7 |
| | `names::case_08_a_parameter_name_reports_the_first_character_that_breaks_the_rule` | 8 |
| | `names::case_09_the_messages_of_a_parameter_name_error` | 9 |
| | `names::case_10_variable_and_secret_names_accept_upper_case_digits_and_underscores` | 10 |
| | `names::case_11_variable_and_secret_names_check_empty_then_length_and_say_what_they_are` | 11 |
| | `names::case_12_variable_and_secret_names_report_the_first_character_that_breaks_the_rule` | 12 |
| | `names::case_13_the_messages_of_a_variable_or_secret_name_error` | 13 |
| | `names::case_14_a_name_gives_its_text_back_and_orders_as_text` | 14 |
| | `names::case_15_json_writes_and_reads_one_checked_string` | 15 |
| | `names::case_16_a_name_works_as_a_map_key_in_json_and_yaml` | 16 |
| | `names::case_17_the_schema_of_a_name_is_a_string_with_its_pattern` | 17 |
| `params.rs` | `params::case_18_a_parameter_type_is_written_in_four_ways_and_no_other` | 18 |
| | `params::case_19_a_value_is_written_as_a_json_scalar_and_reads_back_equal` | 19 |
| | `params::case_20_values_are_equal_when_kind_and_content_are` | 20 |
| | `params::case_21_json_rejects_null_lists_and_maps_as_a_value` | 21 |
| | `params::case_22_yaml_plain_scalars_read_as_booleans_numbers_and_text` | 22 |
| | `params::case_23_yaml_quoted_scalars_always_read_as_text` | 23 |
| | `params::case_24_yaml_rejects_null_lists_maps_and_numbers_out_of_range` | 24 |
| | `params::case_25_a_floating_point_number_must_be_finite` | 25 |
| | `params::case_26_a_value_reads_from_every_kind_of_number_a_reader_delivers` | 26 |
| | `params::case_27_check_value_accepts_a_value_of_the_kind_of_the_type` | 27 |
| | `params::case_28_check_value_rejects_a_value_of_another_kind` | 28 |
| | `params::case_29_check_value_rejects_text_that_is_not_one_of_the_choices` | 29 |
| | `params::case_30_the_messages_of_a_parameter_value_error` | 30 |
| | `params::case_31_the_schema_of_a_value_is_a_string_a_number_or_a_boolean` | 31 |
| | `params::case_32_a_parameter_reads_its_four_fields_and_any_scalar_as_its_default` | 32 |
| `reading.rs` | `reading::case_33_the_smallest_document_reads_with_every_other_field_absent` | 33 |
| | `reading::case_34_the_example_reads_and_every_field_holds_what_the_file_says` | 34 |
| | `reading::case_35_an_unknown_field_fails_in_each_of_the_ten_file_types` | 35 |
| | `reading::case_36_a_missing_required_field_fails_and_is_named` | 36 |
| | `reading::case_37_null_means_absent_for_an_optional_scalar_or_block` | 37 |
| | `reading::case_38_an_empty_list_or_map_reads_as_empty_and_null_or_a_scalar_in_its_place_fails` | 38 |
| | `reading::case_39_only_format_1_reads` | 39 |
| | `reading::case_40_max_runs_attempts_and_backoff_read_a_whole_number_from_1` | 40 |
| | `reading::case_41_an_enum_field_reads_its_values_in_lower_case_only` | 41 |
| | `reading::case_42_a_duration_field_reads_the_text_form_of_a_duration` | 42 |
| | `reading::case_43_a_name_that_breaks_its_rule_fails_with_the_text_of_the_typed_error` | 43 |
| | `reading::case_44_a_value_of_the_wrong_shape_fails` | 44 |
| | `reading::case_45_a_document_whose_root_is_not_a_mapping_fails` | 45 |
| | `reading::case_46_json_reads_a_workflow_with_the_differences_of_json` | 46 |
| | `reading::case_47_reading_leaves_the_checks_of_other_tasks_undone` | 47 |
| `scalars.rs` | `scalars::case_48_a_text_field_holds_a_plain_scalar_exactly_as_written` | 48 |
| | `scalars::case_49_every_text_field_takes_a_number_or_a_boolean_as_its_text` | 49 |
| | `scalars::case_50_null_is_not_text_and_a_quoted_null_is` | 50 |
| | `scalars::case_51_a_block_scalar_is_text_with_the_line_breaks_of_yaml` | 51 |
| | `scalars::case_52_a_boolean_field_reads_true_and_false_and_no_text` | 52 |
| `settings.rs` | `settings::case_53_the_smallest_workflow_has_the_built_in_defaults` | 53 |
| | `settings::case_54_the_example_resolves_each_setting_from_the_step_then_the_defaults` | 54 |
| | `settings::case_55_step_settings_resolve_field_by_field_and_a_set_value_wins` | 55 |
| | `settings::case_56_the_settings_of_the_workflow_fall_back_to_the_built_in_defaults` | 56 |
| | `settings::case_57_a_hook_timeout_is_its_own_then_the_default_then_none` | 57 |
| | `settings::case_58_step_settings_work_for_a_step_that_is_not_in_the_workflow` | 58 |
| `later.rs` | `later::case_59_the_table_holds_the_ten_later_wave_fields_in_order` | 59 |
| | `later::case_60_no_first_version_field_and_no_other_spelling_is_in_the_table` | 60 |
| | `later::case_61_a_later_wave_field_at_its_place_fails_the_types_and_the_schema` | 61 |
| | `later::case_62_the_steps_of_the_draft_that_use_later_wave_fields_fail` | 62 |
| `json_form.rs` | `json_form::case_63_a_workflow_is_written_in_field_order_without_what_is_absent_or_empty` | 63 |
| | `json_form::case_64_the_json_form_reads_back_to_an_equal_workflow` | 64 |
| | `json_form::case_65_an_enum_value_is_written_and_read_in_lower_case` | 65 |
| `schema.rs` | `schema::case_66_the_schema_is_what_schemars_generates_for_a_workflow` | 66 |
| | `schema::case_67_the_root_describes_an_object_with_the_thirteen_fields` | 67 |
| | `schema::case_68_the_bounds_the_definitions_and_the_enum_values` | 68 |
| | `schema::case_69_every_file_type_is_closed_and_every_property_is_described` | 69 |
| | `schema::case_70_the_root_and_every_definition_are_described` | 70 |
| | `schema::case_71_every_reference_is_local_and_the_only_url_names_the_draft` | 71 |
| | `schema::case_72_every_valid_document_reads_and_passes_the_schema_as_does_its_json_form` | 72 |
| | `schema::case_73_every_invalid_document_fails_to_read_and_fails_the_schema` | 73 |
| | `schema::case_74_the_known_differences_between_the_types_and_the_schema` | 74 |
| `no_panic.rs` | `no_panic::case_75_hostile_text_returns_from_every_function_and_never_reads_as_a_workflow` | 75 |

Scratch files of this step, all under `target/` of the task worktree, which git ignores:

- `target/acceptance-probe-011/`, about 60 KB: the scratch workspace (three manifests, a copy of `Cargo.lock`, `clippy.toml` and `rust-toolchain.toml`, a two-line wrapper crate and the scratch test `acceptance/tests/dump.rs`). Its build output, 732 MB, was removed with `cargo clean` in that folder.
- `target/acc-011-metadata.err`, `target/acc-011-ws.txt`, `target/acc-011-probe.txt`: the output of `cargo metadata` and two lists of package versions, a few KB.
- Build output of the run of `contracts_foundation`, in `target/debug`.

The next `cargo clean` in the worktree removes all of them with the rest of `target/`. Nothing was written to the system temp directory, and nothing is left that needs `rm`.

## Development, iteration 1

Built: the interface of `spec.md`, section 5, in `crates/pero-contracts/src/workflow/`, with the file layout of section 4.

- `mod.rs`: the module documentation, five private submodules and one `pub use` of every item.
- `names.rs`: `PoolName`, `ParamName`, `VarName`, `SecretName`, `ParamNameError`, `EnvNameError`. One macro defines the four types; `PoolName` checks with `crate::check_name("pool name", …)`, the other three with one shared shape check (empty, then length in characters, then the first offending character).
- `params.rs`: `ParamType`, `ParamValue` with hand-written `Serialize`, `Deserialize` (`deserialize_any`, no buffering) and `JsonSchema`, `ParamValueError`, `ParamDef` with `check_value`.
- `definition.rs`: `Workflow` and its blocks, `StepSettings`, `WORKFLOW_FORMAT`, `DEFAULT_GRACE` and the functions of “Effective settings”. `format` is read through `deserialize_format`, which applies `check_supported(WORKFLOW_FORMAT)`. The bounds of S3 and S9 come from `#[schemars(extend("maximum" = …))]`.
- `later.rs`: `LaterPlace`, `LaterField`, `LATER_FIELDS`, `later_field`.
- `schema.rs`: `workflow_schema`, which is `schemars::schema_for!(Workflow)`.
- `crates/pero-contracts/Cargo.toml`: the one move of section 7, `serde_json = { workspace = true }` from `[dev-dependencies]` to `[dependencies]`, with no feature. Cargo wrote no change to `Cargo.lock`: `serde_json` was already a normal dependency of the crate through `schemars`.

No other file was touched: not `src/lib.rs`, not the base files, nothing under `tests/acceptance/`. No `flatten`, `untagged` or `tag` attribute is used.

Unit tests are next to the code, in each of the five files. None depends on the `float_roundtrip` feature of `serde_json`: the only fractions are 0.5, 1.5 and 3.0.

For the reviewer:

- A number that fits neither `i64` nor `u64` has no `serde::de::Unexpected` variant, so `ParamValue` rejects it with a custom message of the same form, `invalid value: integer `N`, expected a parameter value: …` (P3).
- The messages of `ParamValueError` write JSON text through a small `Display` helper. `serde_json::to_string` cannot fail for a string, a number, a boolean or a list of strings; should it ever, the helper writes the debug form and never returns an error, so `to_string()` cannot panic (G3).
- The schema descriptions are the documentation comments of the file types, their fields, the enums and the enum values, written from the tables of section 3 (S6).

Result of `scripts/check.sh`: green. Acceptance target `contracts_workflow`: 74 passed. `contracts_foundation`: 92 passed. Unit tests of `pero-contracts`: 79 passed.

Acceptance test defects: none found.

Scratch files: `target/check-011-dev1.log` in the task worktree, the output of the check. The next `cargo clean` removes it with the rest of `target/`. Nothing is left that needs `rm`.

## Development, iteration 2

Read: `code-review-1.md` (one P2, three P3).

Finding 1 (P2), closed: the unit test of case 76 is added, `the_ascii_table_of_the_four_name_types` in `crates/pero-contracts/src/workflow/names.rs`. It runs the four name types over the ASCII codes 0 to 127, each character alone and after a valid first character (`a`, or `A` for `VarName` and `SecretName`), and compares with alphabets that are written out in the test and do not use the checks of the code. For a rejected text it also asserts the `InvalidCharacter` error with that character and the position 0 or 1, and per type the number of accepted characters (36 and 38 for `PoolName`, 26 and 37 for the three others). No code outside the test module changed.

Mutants: the test checks every one of the 128 codes in second place, so each of the reviewer's mutants A to D, which admit extra ASCII characters after the first one, changes an asserted result. Mutant A (`$` admitted after the first character) was run and fails the test at `ParamName: "a$"`; the code was then restored (`git diff` shows only the added test). B, C and D were not run.

Cases of kind U in `test-cases.md`: the 81 rows were counted by kind, 74 A, 3 C, 3 R and 1 U. The only case of kind U is 76, so no other unit test is missing.

Findings 2, 3 and 4 (P3): left for the backlog. None is a one-line change in the code touched here: 2 and 3 are in `definition.rs`, 4 is in `params.rs`.

Not touched: `src/lib.rs`, the manifests, `Cargo.lock`, anything under `tests/acceptance/`. The new test uses no number with a fraction.

Result of `scripts/check.sh`: green, exit code 0. Unit tests of `pero-contracts`: 80 passed. Acceptance target `contracts_workflow`: 74 passed. `contracts_foundation`: 92 passed.

Acceptance test defects: none found.

Scratch files: `target/check-011-dev2.log` in the task worktree, the output of the check. The next `cargo clean` removes it with the rest of `target/`. Nothing is left that needs `rm`.

## Code review, iteration 2

The review is `code-review-2.md`. Only the leftovers are recorded here.

Scratch files under `target/` of the task worktree: `target/code-review-2-011/`, `target/check-011-review2.log` and three files named `target/review2-*.txt`. The next `cargo clean` removes them with the rest of `target/`.

Left in place, removable only with `rm` or by the system when it clears its temp directory: `/private/tmp/claude-502/s/192299795534/scratchpad/kinds.txt`, 81 short lines, the count of the test cases by kind. It is outside the repository.

## Publish, attempt 1

Before the push: `git fetch origin`, then `git merge origin/main` with origin/main at 5e4c55b, the commit the branch started from: “Already up to date”, no merge commit. `scripts/check.sh` on 151aa33: green, exit code 0. This section is the only change after that check, and it touches no code and no test.

Scratch files: the output of the check is outside the repository, in the scratchpad of the session (`check-011.log`). It is removable only with `rm` or by the system when it clears its temp directory.
