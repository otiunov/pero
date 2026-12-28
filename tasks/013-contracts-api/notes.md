# Notes: 013-contracts-api

## Design, iteration 1

- The task is split: see “Split” in section 11 of `spec.md`. This task keeps the frame of the API and the run group. The workflow and the daemon groups are proposed as `016-contracts-api-workflows-daemon`, and that section lists the changes the board needs.
- The developer of this task changes two files outside the crate, exactly as section 3 of `spec.md` says: the root `Cargo.toml` (the feature `float_roundtrip` of `serde_json`) and two sentences in “Technical decisions” of `CLAUDE.md`. The designer changed neither file.
- Every value that `spec.md` and `test-cases.md` state was checked against a throwaway implementation of the whole interface, built against the contracts crate of this branch, on the pinned toolchain and without the network.
- The branch starts from main at b67fbc8. Main is now at d9aaac2, with 014 merged. That merge changes no line this design reads or changes: in the root `Cargo.toml` it adds the lines of `libc` and `pero-platform`, in `CLAUDE.md` one row of the crate table, in `tests/acceptance/Cargo.toml` three dependencies, and in `docs/open-questions.md` a section between those of 002 and 015. The section this task adds to `docs/open-questions.md` is at the end of the file; checked on scratch copies with `git merge-file`, the two changes merge without a conflict.
- The work was paused once on request of the person and then resumed; commit f6f03f4 is the state at the pause.

## Leftovers

- `target/design-013/` in this worktree: the sources of the prototype, about 140 KB (`Cargo.toml`, `Cargo.lock`, `src/`, `tests/`). Iteration 2 changed `src/lib.rs`, `Cargo.toml` and `Cargo.lock` there and added `tests/iter2.rs`. Its build output was cleared with `cargo clean` after each iteration. The folder lies inside the ignored `target/` folder and is kept for the design review; `cargo clean` at the root of the worktree removes it.
- `target/review-013/` in this worktree: the probes of design review 1, which build on the prototype by path. Iteration 2 did not touch them.
- `/private/tmp/claude-502/s/192299795534/scratchpad/`: scratch files of the design session in the system temp directory (`spec-part1.md`, `spec-part2.md`, `proto-out.txt`, `proto-out2.txt`, `dump/`, `merge-check/`). Only `rm` can delete them, so they stay in place.

## Design, iteration 2

After `design-review-1.md`: changes requested, with one P2 and seventeen P3 findings. The P2 is closed. Of the P3 findings, sixteen were taken, each as a change of wording or a note, and one is left. No decision that the review confirmed was reopened: the split into 013 and 016, the dependency changes, the engine-side access check, `not_found` for a hidden space, the log limits and `float_roundtrip` are as they were.

| Finding | Level | What was done |
| --- | --- | --- |
| 1. The sentence for “Contracts” in `CLAUDE.md` | P2 | Changed. Section 3: the insertion is now a passage of eight sentences that speaks of fields and their types and not of kinds of documents. It names two forms of a list, a set or a map, the optional and the required one, says what missing, empty and `null` give in each, says which form is for what, names `steps` of a workflow as a required list, and says that a type keeps its forms wherever it is used. Section 3 also holds the table of every member it was checked against. The third form is gone: `active` of `RunListRequest` is an `Option<bool>` (section 5.8), with the new function `active_only()`. Changed with it: D18, the “Derives” list, R7, Q1 to Q3, Q6, K4, B9, `Ex7` (wording only, the text is the same), A15 here and in `docs/open-questions.md`, X4, X5, and cases 58, 63, 80, 83 and 93 |
| 2. “A number is kept as it was written” | P3 | Changed: Q4 says what is kept, the value and the difference between a whole number and one with a fraction, and what is not, the spelling. Case 59 has an eleventh body for it |
| 3. The exact messages of P4 and P5 | P3 | Changed: P4 says that the message is what `ApiError::new` makes of the text, with the target that is cut; P5 says why its text is never cut. Cases 6 and 7 each have one more input |
| 4. No general rule for a command whose `space()` is `None` | P3 | Notes only: the comment of `Command::LEVEL` (section 5.2), the note for 140 (the access crate also gives the spaces of an identity) and the note for 016, which writes the rule |
| 5. Nothing keeps one implementation of `Handle<C>` from leaving out the check | P3 | Notes only: one clause in D7; the notes for 020 (what the backend of the skeleton does before 140 exists), 150 (a test that every entry of `COMMANDS` has an arm) and 300 (one guard, and the walk over `COMMANDS`); the rows of S1 to S6 and of B1 to B3 in the coverage table |
| 6. `ApiError` departs from the letter of the “Errors” decision | P3 | Changed: one clause in A3, here and in `docs/open-questions.md`, so that the person sees it. No sentence is added to “Errors” in `CLAUDE.md`; that is for the person to ask for |
| 7. C4 freezes the number of run commands | P3 | Changed: C4 and case 11 keep only “the first seven entries are these, in this order” |
| 8. The run views share the member types of the state documents | P3 | Changed: A8 says so, as a choice made knowingly, here and in `docs/open-questions.md` |
| 9. No rule for a log that cannot be read | P3 | Changed: B13 says that a header that cannot be read is `internal`, by B7; B19 says that it is a promise about the lines that decode; the note for 112 passes on the rest. What a damaged line gives stays with 112, where 015 put it |
| 10. B6 cannot hold for `internal` | P3 | Changed: B6 excludes `internal` and says what a client does after it |
| 11. Rules of section 7 that are not recorded as assumptions | P3 | Changed: the new assumptions A20 (the order of the checks), A21 (a second cancel) and A22 (the attempt of a log request, and a missing log file), in section 12 and in `docs/open-questions.md`, with references in B5, B12, B13 and the row of `run_cancel`. No rule changed |
| 12. A client and a daemon of different builds | P3 | Notes only: for 152 and for 016 |
| 13. The names `Command` and `Handle` | P3 | Left, and the names are kept. A crate that also uses `std::process::Command`, `tokio::process::Command` or `clap::Command` refers to the trait by its path, `api::Command`; the crates that implement or call it (the server, the access check, the assembly) seldom name the others. Backlog, if a later task finds the clash costly: a rename is a contracts task |
| 14. What one page of the run list costs | P3 | Note only: for 110 and 111 |
| 15. Three small wordings | P3 | Changed: B2 (the message is true of a hidden space and of a missing one; also A3, D6 as it was, and the note for 140), B17 (the tail with a search stops when the budget is full) and Q5 (`attempt` reads 0, as 012 does, and B12 answers it) |
| 16. Tasks that will keep rules of 016 and do not depend on it | P3 | Note only: for 016, which names 111, 131 and 132 |
| 17. Two notes of the second design review of 015 | P3 | Notes only: the three tests in the note for 112, and a new note for 151 to 153 about bytes that the mask holds back |
| 18. The edit of `CLAUDE.md` is made by a developer session | P3 | Changed: one paragraph at the start of section 3. For the main session: name the two insertions of section 3 to the person when the task is published |

Numbers. No statement, case or assumption changed its number, and no case was added or removed. New: the assumptions A20, A21 and A22. Changed in the interface: `RunListRequest::active` is an `Option<bool>` and no longer a `bool`; `RunListRequest::active_only()` is new. Cases changed: 6, 7, 11, 58, 59, 63, 80, 83 and 93; the coverage rows of E3, S1 to S6, B1 to B3 and B12 to B20.

How the new values were checked. The prototype in `target/design-013/` has the changed `active`, and `tests/iter2.rs` there has eight tests; with the 22 of iteration 1 all 30 pass, offline and with a time limit. They show:

- For every struct with a `serde` form of 011, 012, 015 and of this specification, 42 types: each member read missing, as `null` and, for a list, a set or a map, empty, and written back. Every member has one of four forms: required; an `Option`; a list or a map in the optional form; one in the required form. The members are those of the table in section 3: 11 in the optional form and 7 in the required form in the merged types, and 40 `Option` members, which is every member with a `serde` default in the crate.
- In YAML, with `serde-saphyr`: `null` for `description`, `schedule` and `notify` reads as absent; `null` for `vars`, `params`, `on_success` and `always` is an error; a workflow without `steps` and one with `steps:` and nothing after it are errors; `steps: []` reads and is written as `"steps":[]`.
- A type of its own that holds `ParamDef` in a map, as an answer of 016 will: `choices` stays left out inside it.
- `active`: `{}`, `{"active":null}`, `{"active":false}` and `{"active":true}` read and are written as cases 58 and 63 say; the schema has `"type": ["boolean","null"]` with a description; the values of case 80 are valid or not as it says.
- Numbers: `1e3`, `1.50` and `-0` are written back as `1000.0`, `1.5` and `-0.0`, and `18446744073709551616` as `1.8446744073709552e+19`.
- `route`: the text for `/v1/` and 200 characters U+10FFFF has 630 characters and the message 512, ending with `\u{`; the message for a method of 40 such characters has 213.

Seen on the way, not changed. Section 5.3 of the 011 specification says that every `Vec<_>` field carries `default` and `skip_serializing_if`, while its statements R4 and S2 and the code make `steps` a required list, which the code writes also when it is empty. The passage for `CLAUDE.md` names `steps`, so nothing depends on that sentence; it is a wording matter for the backlog of 011.

For the main session. The board needs nothing new from this iteration: the row of 016 and the dependency changes of iteration 1 are already there. The notes of section 11 that are new or longer are those for 020, 140, 150, 152, 151 to 153, 110 and 111, 112, 300 and 016.

No new leftover: nothing was written outside `target/design-013/` and the files of the task.

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` of design iteration 2 (approved in `design-review-2.md`). 85 test functions, one for each of the 85 cases of kind A: 1, 3 to 84, 90 and 91. No acceptance case is without a test. Cases 2, 85, 86 and 87 (kind R), 88 (kind U) and 89, 92, 93 and 94 (kind C) are not acceptance tests.

`tests/acceptance/Cargo.toml`, `Cargo.lock` and `tests/acceptance/src/lib.rs` are not changed, and no other folder of `tests/acceptance/tests/` is touched. The tests need no async runtime: `block_on` in `support.rs` polls a future once with `std::task::Waker::noop()`. They read no clock, never sleep and use no network. Only cases 90 and 91 read files: the root `Cargo.toml` and `CLAUDE.md`, found from `CARGO_MANIFEST_DIR`.

### Files

All new, all under `tests/acceptance/tests/contracts_api/`; this is the list for the freeze:

- `tests/acceptance/tests/contracts_api/main.rs`
- `tests/acceptance/tests/contracts_api/support.rs`
- `tests/acceptance/tests/contracts_api/skeleton.rs`
- `tests/acceptance/tests/contracts_api/protocol.rs`
- `tests/acceptance/tests/contracts_api/commands.rs`
- `tests/acceptance/tests/contracts_api/errors.rs`
- `tests/acceptance/tests/contracts_api/decode.rs`
- `tests/acceptance/tests/contracts_api/answers.rs`
- `tests/acceptance/tests/contracts_api/caller.rs`
- `tests/acceptance/tests/contracts_api/backend.rs`
- `tests/acceptance/tests/contracts_api/views.rs`
- `tests/acceptance/tests/contracts_api/requests.rs`
- `tests/acceptance/tests/contracts_api/log.rs`
- `tests/acceptance/tests/contracts_api/schemas.rs`
- `tests/acceptance/tests/contracts_api/general.rs`
- `tests/acceptance/tests/contracts_api/workspace.rs`

`main.rs` names the modules. `support.rs` holds no test: the conventions of `test-cases.md` (`ts`, `rid`, `pos`, `line`, `gap`, `decode`, `block_on`, `serve`, “fails with”), the inputs and the examples of section 8 as texts and as values, the commands `Probe` and `Plain` with the answer `ProbeAnswer`, and the changes of an example text (`set`, `without`, `with_member` for a change “in the text”).

### Tests and cases

The number in a test name is the number of its case.

| File | Test | Case |
| --- | --- | --- |
| `skeleton.rs` | `case_01_the_module_exports_its_names_and_its_constants` | 1 |
| `protocol.rs` | `case_03_the_path_of_a_command_is_the_prefix_and_the_name` | 3 |
| `protocol.rs` | `case_04_post_to_the_path_of_a_command_finds_the_command` | 4 |
| `protocol.rs` | `case_05_a_target_that_is_not_the_path_of_a_command_is_an_unknown_command` | 5 |
| `protocol.rs` | `case_06_the_message_of_an_unknown_command_holds_the_start_of_the_target` | 6 |
| `protocol.rs` | `case_07_another_method_than_post_is_not_allowed` | 7 |
| `commands.rs` | `case_08_the_seven_requests_are_the_commands_of_the_table` | 8 |
| `commands.rs` | `case_09_a_request_names_its_space` | 9 |
| `commands.rs` | `case_10_the_entry_of_a_command_holds_its_constants_and_its_schemas` | 10 |
| `commands.rs` | `case_11_the_table_starts_with_the_seven_run_commands` | 11 |
| `commands.rs` | `case_12_every_entry_of_the_table_has_a_name_of_its_own_and_is_found_by_it` | 12 |
| `commands.rs` | `case_13_a_text_that_is_not_a_name_finds_no_command` | 13 |
| `commands.rs` | `case_14_a_request_without_rules_of_its_own_is_valid` | 14 |
| `errors.rs` | `case_15_the_eleven_codes_have_their_texts_and_their_statuses` | 15 |
| `errors.rs` | `case_16_reading_a_code_accepts_exactly_the_eleven_texts` | 16 |
| `errors.rs` | `case_17_a_new_error_keeps_at_most_512_characters_of_its_message` | 17 |
| `errors.rs` | `case_18_an_error_body_is_written_and_read_strictly` | 18 |
| `errors.rs` | `case_19_the_error_types_are_plain_data` | 19 |
| `decode.rs` | `case_20_a_body_of_more_than_the_limit_is_too_large` | 20 |
| `decode.rs` | `case_21_a_body_of_exactly_the_limit_is_read` | 21 |
| `decode.rs` | `case_22_an_empty_body_is_read_as_an_empty_object` | 22 |
| `decode.rs` | `case_23_a_body_that_is_not_an_object_is_a_bad_request` | 23 |
| `decode.rs` | `case_24_what_serde_json_refuses_is_a_bad_request_with_its_text` | 24 |
| `decode.rs` | `case_25_a_value_that_its_type_refuses_is_named_with_the_text_of_the_typed_error` | 25 |
| `decode.rs` | `case_26_the_error_of_validate_is_returned_unchanged` | 26 |
| `decode.rs` | `case_27_the_checks_are_made_in_order_and_the_first_failure_is_returned` | 27 |
| `decode.rs` | `case_28_reading_accepts_what_is_valid_and_not_canonical` | 28 |
| `decode.rs` | `case_29_no_message_of_decode_request_has_more_than_512_characters` | 29 |
| `decode.rs` | `case_30_decode_request_never_panics_on_a_damaged_body` | 30 |
| `answers.rs` | `case_31_an_error_is_written_with_the_status_of_its_code` | 31 |
| `answers.rs` | `case_32_an_answer_is_written_as_a_success_or_as_its_error` | 32 |
| `answers.rs` | `case_33_an_answer_that_cannot_be_written_is_an_internal_error` | 33 |
| `answers.rs` | `case_34_a_success_is_read_as_the_answer_of_the_command` | 34 |
| `answers.rs` | `case_35_any_other_status_is_read_as_an_error_body` | 35 |
| `answers.rs` | `case_36_what_is_written_reads_back` | 36 |
| `answers.rs` | `case_37_a_response_error_writes_its_message_and_names_its_source` | 37 |
| `caller.rs` | `case_38_the_three_levels_have_their_texts_and_their_order` | 38 |
| `caller.rs` | `case_39_two_local_callers_are_equal_when_their_user_id_is` | 39 |
| `backend.rs` | `case_40_a_type_that_handles_the_seven_run_commands_is_a_run_backend` | 40 |
| `backend.rs` | `case_41_a_backend_need_not_be_send_or_sync` | 41 |
| `backend.rs` | `case_42_a_backend_for_one_command_is_served_without_the_others` | 42 |
| `backend.rs` | `case_43_a_whole_request_is_routed_read_handled_and_answered` | 43 |
| `views.rs` | `case_44_run_addresses_order_newest_first` | 44 |
| `views.rs` | `case_45_a_summary_takes_its_members_from_the_state_and_the_context` | 45 |
| `views.rs` | `case_46_cancel_requested_follows_the_requests_and_the_context_is_not_compared` | 46 |
| `views.rs` | `case_47_the_address_of_a_summary_names_its_run` | 47 |
| `views.rs` | `case_48_a_detail_holds_the_run_and_its_steps_in_the_order_of_the_workflow` | 48 |
| `views.rs` | `case_49_a_step_without_a_state_is_waiting` | 49 |
| `views.rs` | `case_50_the_other_states_follow_the_steps_in_the_order_of_their_keys` | 50 |
| `views.rs` | `case_51_of_two_states_with_one_key_the_later_one_is_used` | 51 |
| `views.rs` | `case_52_the_run_id_of_a_step_state_is_not_looked_at` | 52 |
| `views.rs` | `case_53_the_views_and_the_answers_are_written_as_the_examples` | 53 |
| `views.rs` | `case_54_the_views_and_the_answers_are_read_strictly` | 54 |
| `views.rs` | `case_55_the_start_of_a_process_is_any_text_and_is_kept_as_it_is` | 55 |
| `views.rs` | `case_56_an_empty_list_set_or_map_of_an_answer_is_written` | 56 |
| `requests.rs` | `case_57_the_requests_are_written_and_read_as_the_examples` | 57 |
| `requests.rs` | `case_58_null_is_left_out_for_an_option_and_refused_for_params` | 58 |
| `requests.rs` | `case_59_params_holds_scalars_by_parameter_name` | 59 |
| `requests.rs` | `case_60_the_limits_are_whole_numbers_from_1_and_the_attempt_from_0` | 60 |
| `requests.rs` | `case_61_a_list_request_with_a_workflow_needs_a_space` | 61 |
| `requests.rs` | `case_62_decode_request_returns_the_error_of_the_list_request` | 62 |
| `requests.rs` | `case_63_the_effective_limit_and_active_only` | 63 |
| `requests.rs` | `case_64_a_log_request_with_a_position_needs_an_attempt_and_a_search_is_not_empty` | 64 |
| `requests.rs` | `case_65_a_log_request_names_a_step_key_and_a_rerun_request_a_step_id` | 65 |
| `requests.rs` | `case_66_a_request_rejects_a_member_that_its_table_does_not_list` | 66 |
| `requests.rs` | `case_67_a_request_without_a_required_member_is_refused` | 67 |
| `log.rs` | `case_68_the_bytes_of_an_entry_are_those_that_encode_appends` | 68 |
| `log.rs` | `case_69_the_bytes_of_an_entry_that_encode_refuses_follow_the_same_formula` | 69 |
| `log.rs` | `case_70_a_budget_starts_empty_with_the_limits_of_the_request` | 70 |
| `log.rs` | `case_71_a_budget_takes_no_more_entries_than_its_limit` | 71 |
| `log.rs` | `case_72_an_entry_that_fills_the_bytes_exactly_is_taken` | 72 |
| `log.rs` | `case_73_the_first_entry_is_taken_even_when_it_is_larger_than_the_bytes` | 73 |
| `log.rs` | `case_74_after_a_refusal_a_budget_takes_nothing_more` | 74 |
| `log.rs` | `case_75_a_log_item_is_a_position_and_an_entry` | 75 |
| `log.rs` | `case_76_the_largest_answer_stays_within_six_times_its_bytes` | 76 |
| `log.rs` | `case_77_every_answer_stays_within_the_bound_of_its_budget` | 77 |
| `schemas.rs` | `case_78_the_schema_of_a_request_is_a_closed_object_with_descriptions` | 78 |
| `schemas.rs` | `case_79_the_schemas_carry_the_bounds_and_the_members_that_need_another` | 79 |
| `schemas.rs` | `case_80_the_schema_of_a_request_accepts_the_examples_and_refuses_what_the_reader_refuses` | 80 |
| `schemas.rs` | `case_81_the_schema_is_wider_than_the_reader_in_the_cases_of_k5` | 81 |
| `schemas.rs` | `case_82_the_schemas_of_the_answers_are_closed_objects_and_accept_the_examples` | 82 |
| `general.rs` | `case_83_the_types_have_the_traits_of_the_specification` | 83 |
| `general.rs` | `case_84_no_function_panics_whatever_it_is_given` | 84 |
| `workspace.rs` | `case_90_serde_json_is_built_with_float_roundtrip_in_the_whole_workspace` | 90 |
| `workspace.rs` | `case_91_claude_md_records_the_feature` | 91 |

### How a case was read where its text leaves a choice

No case contradicts the specification, and none could not be checked as written. These are the places where the test author chose, each time within what a statement of section 6 says:

- `Plain` (conventions of `test-cases.md`): the text gives its name and says that it has no members and no `validate`. The tests give it the answer type `ProbeAnswer`, `READ_ONLY` false and `LEVEL` `Reader`; no expectation depends on these three.
- Cases 5 and 7 compare the whole message for every target and every method, not only for the ones the case spells out: P4 and P5 give the text of the message for any input.
- Case 18 also reads the changed `error` object alone as an `ApiError` (E4 speaks of both types).
- Case 37 calls `source()` of the two `Api` errors and asserts nothing about it: N7 states the source only for `Malformed`.
- Case 41 is a test of its own. Next to the run of case 40 it holds a compile-time check that the `Stub` is neither `Send` nor `Sync`, so that the case cannot pass with a stub that happens to be both.
- Case 44 also compares every pair with the order of the table of section 8, which V1 defines.
- Cases 54, 67 and 80 remove every required member of the type, one at a time.
- Case 82 checks the example texts, read as JSON values, against the schemas, not values written by the module.
- Cases 78 and 79 read `description`, `minimum`, `maximum` and `minLength` at the property itself and follow no reference, as K1 and K2 word them.
- The compact text of `Ex1`, which `Ex8` and `Ex12` are built from, is the pretty text of the specification with the white space between its tokens removed (`compact` in `support.rs`).
- No test depends on `float_roundtrip`: every number with a fraction in a request (`3.0`, `-2.5`, `1e3`, `1.50`, `-0`) is exact in binary. Cases 90 and 91 look at the two files, as they say.

### How it was checked

In the task worktree, every command with a time limit:

- `cargo fmt --all -- --check`: passes.
- `cargo build --workspace --locked`: passes.
- `cargo test --workspace --locked --exclude pero-acceptance`: passes (131 unit tests of `pero-contracts`).
- `cargo test -p pero-acceptance --locked --test contracts_foundation --test contracts_workflow --test contracts_state --test contracts_step_log`: passes, with 92, 74, 50 and 57 tests.
- `cargo test --workspace --locked --no-run` and `cargo clippy --workspace --all-targets --locked -- -D warnings`: both fail, and only in the test target `contracts_api`: 15 errors, 14 of them `E0432` (unresolved imports from `pero_contracts::api`, one per file that imports from it) and one `E0220` that follows from them. That is the expected state before development: `src/api/mod.rs` is still its one line. So the steps “rust: linter” and “rust: tests” of `scripts/check.sh` are red until the module exists; the steps before them are not affected. The dashboard steps of `scripts/check.sh` were not run: the task touches nothing they look at.
- After development, cases 90 and 91 pass only when the developer has made the two edits of section 3 (the root `Cargo.toml` and `CLAUDE.md`); today neither file holds `float_roundtrip`.

Because frozen tests that do not compile cost a whole round, the tests were also compiled, linted and run once in a scratch workspace, `target/accept-013/`: a copy of `crates/pero-contracts` with a throwaway stand-in for `src/api/mod.rs` that the test author wrote from `spec.md` alone, and a manifest that builds the test files of this task by path, offline, with the lock file of the repository. There all 85 tests pass and `cargo clippy -p pero-acceptance --all-targets -- -D warnings` is clean. 33 deliberate faults were then put into the stand-in one at a time (a limit off by one, a rule left out, a `deny_unknown_fields` removed, and so on, in `scratch/mutate.py` there), and every one made at least one test fail. This shows that the tests compile, are free of lint findings and notice faults. It does not show that the specification is right, and the stand-in is not the implementation: **the developer does not read or copy `target/accept-013/`**. The prototypes of the designer and of the reviewers (`target/design-013/`, `target/review-013/`, `target/review2-013/`) were not opened, built or used.

### Leftovers

- `target/accept-013/` in this worktree, about 400 KB of sources: the scratch workspace described above (`Cargo.toml`, `Cargo.lock`, `CLAUDE.md`, `clippy.toml`, `crates/pero-contracts/`, `tests/acceptance/`, `scratch/mutate.py`). Its build output was cleared with `cargo clean --manifest-path target/accept-013/Cargo.toml`. It lies inside the ignored `target/` folder; `cargo clean` at the root of the worktree removes it together with the three prototype folders. The main session may want to run that before development starts, so that no stand-in lies next to the developer’s work.
- Nothing was written outside the worktree.

## Development, iteration 1

### What was done

The code of sections 4 and 5 of the specification, in `crates/pero-contracts/src/api/`:

| File | Holds |
| --- | --- |
| `mod.rs` | The module documentation (the protocol of section 5.1, what the server does with a request, the order of the checks of a backend, the meaning of each error code, the run commands in short), the private submodules and the re-exports. Every public name is reached as `pero_contracts::api::<Name>` |
| `error.rs` | `MAX_MESSAGE_CHARS`, `ErrorCode`, `ApiError`, `ErrorBody`, `ResponseError` |
| `access.rs` | `Caller`, `AccessLevel` |
| `command.rs` | `API_PREFIX`, `API_METHOD`, `STATUS_OK`, `MAX_REQUEST_BYTES`, `Command`, `CommandInfo`, `COMMANDS`, `command`, `command_path`, `route` |
| `codec.rs` | `decode_request`, `encode_response`, `encode_error`, `decode_response` |
| `backend.rs` | `Handle<C>`, `RunBackend` with its blanket implementation |
| `run.rs` | `RunRef`, `RunSummary`, `StepView`, `RunDetail` |
| `requests.rs` | The six requests of start, rerun, resume, cancel, list and show, `RunResponse`, `RunListResponse`, the two list limits |
| `log.rs` | `RunLogRequest`, `LogItem`, `RunLogResponse`, `log_entry_bytes`, `LogBudget`, the four log limits |
| `tests.rs` | 12 unit tests |

The two changes outside the folder, as section 3 writes them:

- Root `Cargo.toml`: the feature list of `serde_json` in `[workspace.dependencies]` is now `["std", "float_roundtrip"]`. `Cargo.lock` is unchanged.
- `CLAUDE.md`, “Technical decisions”: the one sentence in “Serialization” after “with `serde_json`.”, and the passage of eight sentences in “Contracts” after “so that files come out in a stable order.”, each word for word with one space before and after. Nothing else in the file changed; the edit was not refused.

Not touched: `crates/pero-contracts/Cargo.toml`, `crates/pero-contracts/src/lib.rs`, the other folders of the crate, `Cargo.lock`, everything under `tests/acceptance/`.

### How some points of the specification were implemented

- `params` of `RunStartRequest` is read by a private function (`deserialize_with`), because the derived reader of a map keeps the last value of a name that occurs twice, and statement Q4 asks for the error `the parameter NAME occurs twice`. It refuses `null`, like every reader of a map.
- The only `schemars` attributes are the three kinds of decision D19, all in the form `#[schemars(extend(...))]` that 011 already uses: `"maximum" = u32::MAX` on `limit`, `max_bytes` and `attempt`; `"minLength" = 1` on `search`; `"dependentRequired"` on `RunListRequest` and `RunLogRequest`.
- `RunDetail::new`: when the workflow lists the same step id twice (reading a workflow allows it, 011 statement R14), both views get the state of that key. Statement V5 says “one view for every step of `workflow.steps`”, with the state “when `steps` holds a state with that key”.
- `encode_error` cannot fail for any `ApiError`, but the code has no `unwrap`: for a `serde_json` error it would return the status 500 and a fixed body that reads as an `ErrorBody` with the code `internal`. No input reaches that branch.
- The message of N3 is `the answer of NAME could not be written: ` followed by the text of the `serde_json` error; the statement fixes only its start.
- Documentation comments were added where section 5 gives none and the lint or statement X6 wants one: the member `uid` of `Caller::Local`, the member `source` of `ResponseError::Malformed`, each variant of `ErrorCode` (the “Meaning” column of the table of section 5.3), and the method `Handle::handle`. The comment of `COMMANDS` says “the table of the specification” where section 5.2 says “the table below”.

### Deviations from the specification

None. No frozen acceptance test contradicts the specification: all 85 pass without a workaround.

### The kind U case

| Case | Unit test | File |
| --- | --- | --- |
| 88 (statement X3) | `api::tests::case_88_a_float_reads_back_as_written` | `crates/pero-contracts/src/api/tests.rs` |

It reads the body of case 88 with `decode_request::<RunStartRequest>` and compares `serde_json::to_string` of the request with the body. It was also run once with the feature taken out of the root `Cargo.toml`: it then fails with `{"a":902233.914176318,"b":0.102}`, as the case says. The line was restored; `git diff main...HEAD -- Cargo.toml` shows the one line of section 3.

The other unit tests cover the same statements as the acceptance tests from inside the crate (texts of the enums, the cut of a message, `route`, the table, the order of the checks of `decode_request`, `params`, the answers, the views, the bytes of an entry, the budget, the three schema keywords).

### How the command and reviewer cases can be checked

- Case 89 (C): `cargo test -p pero-contracts --lib -- case_88_` lists `api::tests::case_88_a_float_reads_back_as_written ... ok`, and `cargo tree -p pero-contracts -e features -i serde_json` holds `serde_json feature "float_roundtrip"`. Both were run.
- Case 92 (C): `scripts/check.sh` ends with “all checks passed”.
- Case 93 (C): `git diff main...HEAD -- Cargo.toml CLAUDE.md`: one line removed and one added in `Cargo.toml`, two and two in `CLAUDE.md`. `git diff --word-diff main...HEAD -- CLAUDE.md` shows the two insertions alone.
- Case 94 (C): `git diff --name-only main...HEAD`.
- Case 2 and 85 (R): `grep -rn "unwrap\|expect\|panic\|println\|unsafe\|tokio\|std::fs\|std::env\|std::time" crates/pero-contracts/src/api/ --include='*.rs' --exclude=tests.rs` finds only `unwrap_or` in `command.rs` and `log.rs`, which are not `unwrap`.
- Case 86 (R): `grep -rn "schemars(" crates/pero-contracts/src/api/` lists seven attributes, all `extend` with one of the three keywords; `grep -rn -B1 "pub struct" crates/pero-contracts/src/api/` shows `deny_unknown_fields` on every struct with a JSON form (all but `CommandInfo` and `LogBudget`).
- Case 87 (R): `RUSTDOCFLAGS="-D warnings" cargo doc -p pero-contracts --no-deps` passes; the wording of the request types and their members is copied from section 5.8 and 5.9.

### How it was checked

Each with its output under `target/013/` in the worktree:

- `scripts/check.sh` (`check.log`): all checks passed; 501 tests in 32 test binaries, none failed. Among them 143 unit tests of `pero-contracts` (131 before, 12 new) and the 85 tests of `contracts_api`.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` (`clippy-linux.log`): passes.
- `cargo build --workspace --locked` (`build.log`): passes.
- `git diff --exit-code 6d4a04b HEAD -- tests/acceptance/` and `git diff --exit-code 6d4a04b HEAD -- Cargo.lock`: both print nothing.

### Leftovers

- `target/013/` in this worktree: the three log files above. `cargo clean` removes them with the build output.
- `/tmp/x`: an empty directory, created by mistake by the first shell command of this session, outside the worktree. It could only be removed with `rm`, so it stays.

## Code review, iteration 1

The review is `code-review-1.md`: approved, with five P3 findings for the backlog.

### Leftovers

- `target/code-review-1/` in this worktree, about 2.6 MB: the logs of the checks, the results of the 169 mutants (`mutants.jsonl`, `mutant-table.md`), `probe.log`, and the scratch copy of the sources in `mw/`, in which the mutants were made. The build output of the scratch copy was removed with `cargo clean --manifest-path target/code-review-1/mw/Cargo.toml`. The folder lies inside the ignored `target/` folder; `cargo clean` at the root of the worktree removes it.
- `/private/tmp/claude-502/s/192299795534/scratchpad/cr1/`, in the system temp directory, outside the worktree: six Python scripts (`claude_md_check.py`, `doc_check.py`, `mutants.py`, `mutant_table.py`, `finish_review.py`, `last_words.py`), the probe test `probe_cr1.rs` and a `__pycache__` folder. They could only be removed with `rm`, so they stay.
- Nothing tracked was changed by the review: no mutant was made in the worktree itself.

## Publish, attempt 1

- Merge: `git merge origin/main` (d9aaac2, with the merged 014-platform) into the task branch at 4bbf283 was clean, no conflict. The merge commit is 5c9e60a.
- The three shared files hold both sides once: the root `Cargo.toml` (`serde_json` with `float_roundtrip` from this task, `pero-platform` and `libc` from 014), `CLAUDE.md` (the insertions of this task in “Serialization” and “Contracts”, the `pero-platform` row from 014) and `docs/open-questions.md` (the sections `014-platform` and `013-contracts-api`, each once, each with a blank line before its heading).
- Seen, not changed: in `docs/open-questions.md` the headings `015-contracts-log`, `012-contracts-state` and `011-contracts-workflow` have no blank line before them. That is the state of main at d9aaac2, not a result of this merge.
- `scripts/check.sh`: green, 596 tests passed in 35 test binaries, none failed, none ignored. The output is in `target/publish-013/check.log`.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: green.
- `cargo build --workspace --locked`: green. `Cargo.lock` did not change; the work tree was clean after the builds.
- Frozen acceptance tests: no difference to 6d4a04b in `tests/acceptance/tests/contracts_api/`, and against main the branch adds exactly the 16 files of that folder under `tests/acceptance/`.
- Leftovers: none in the source tree. The logs are under `target/publish-013/`, which `cargo clean` removes.
