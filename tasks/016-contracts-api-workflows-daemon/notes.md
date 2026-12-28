# 016-contracts-api-workflows-daemon: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, and the section `## 016-contracts-api-workflows-daemon` of `docs/open-questions.md` (assumptions A23 to A45, seven questions passed on, one note for the person). No split. No change outside `crates/pero-contracts/src/api/` is specified, and no edit of `CLAUDE.md`.

### How the values were checked

Every value that the specification and the test cases state comes from a throwaway implementation of the whole interface, built on the pinned toolchain (rustc 1.101.0) in a scratch workspace under `target/design-016/`:

- `pero-contracts/`: a copy of the crate from main at `7e5a6b6` with the twelve commands added in `src/api/` (`check.rs`, `workflows.rs`, `daemon.rs`, and the edits of `mod.rs`, `command.rs` and `backend.rs`).
- `probe/tests/statements.rs`: 19 tests, one group for each letter of section 6 of the specification. All pass.
- `probe/tests/extra.rs`: 9 more tests for the values that only the test cases state (the size limit at its border, the two orders with members that must play no part, a backend of one group, odd input, the derives, single optional members, sets and maps). All pass.
- `probe/tests/examples.rs`: prints every text of section 8 and checks that each shown value is valid against the schema of its type and reads back equal. The texts of section 8 were copied into `spec.md` by a script from this output, not typed.
- The frozen acceptance tests of 013, compiled by path against the prototype with nineteen commands (`[[test]] frozen013` in `probe/Cargo.toml`): 83 of 85 pass. The two that fail, cases 90 and 91, read `Cargo.toml` and `CLAUDE.md` two folders above the crate, which the scratch workspace does not have; this task changes neither file.
- The unit tests of the crate, `cargo test -p pero-contracts --lib api::` on the copy: 11 pass and one fails, `api::tests::the_table_holds_the_seven_run_commands_in_order`, the test that section 4 of the specification changes (case 162).

Commands, all with a time limit and offline, run in `target/design-016/`:

```text
timeout 500 cargo test --offline -p probe --test statements
timeout 500 cargo test --offline -p probe --test extra
timeout 500 cargo test --offline -p probe --test examples print_examples -- --nocapture
timeout 500 cargo test --offline -p probe --test frozen013
timeout 500 cargo test --offline -p pero-contracts --lib api::
```

### The frozen acceptance tests of 013

No file under `tests/acceptance/tests/contracts_api/` fixes the number or the list of the commands: case 11 takes the first seven entries of `COMMANDS`, case 12 walks every entry, and case 13 asks for names that this task does not use. So none of them has to change, and the acceptance tests of this task go into a folder of their own (decision D49).

### For the main session

- Board: 111-state-workflows and 131-config-spaces get 016 in “Depends on” (section 11 of the specification, “Board”). Nothing else changes.
- Section 11 of the specification holds notes for 100, 101, 111, 131, 132, 140, 150, 152, 153, 160, 161, 210, 211, 220, 221, 222, 231 and 300.
- `docs/open-questions.md` has one entry marked “For the person”: what `workflow_check` with probes lets a member of a folder-managed space do.

### Leftovers

Nothing was deleted with `rm`. These scratch files stay in place:

- `target/design-016/` in the task worktree: the sources of the prototype, kept for the design review. It is ignored by git, and `cargo clean` at the root of the worktree removes it with the rest of `target/`. Its own build output was cleared with `cargo clean --manifest-path target/design-016/Cargo.toml`.
- `/private/tmp/claude-502/s/192299795534/scratchpad/` in the system temp directory: the three parts of the specification (`spec016-a.md`, `spec016-b.md`, `spec016-c.md`), the output of the prototype (`examples.txt`, `examples2.txt`, `examples3.txt`, `schemas.txt`) and the script that rendered `spec.md` (`tools/render016.py`).

## Design review, iteration 1

Written: `design-review-1.md`. Verdict: changes requested, with one P2 finding (the rules of the reload when files and workflow names are not one to one) and twelve P3 findings.

The review changed no tracked file other than this one and built nothing in the source tree. It ran the designer’s prototype in `target/design-016/` and added one test file to it.

### Leftovers

Nothing was deleted with `rm`. The build output of the prototype, which the review created again by running it, was cleared with `cargo clean --manifest-path target/design-016/Cargo.toml`; the sources of the prototype are as the designer left them. These scratch files stay in place:

- `target/design-016/probe/tests/review1.rs` in the task worktree: the probe of the review, inside the designer’s scratch folder. It is ignored by git, and `cargo clean` at the root of the worktree removes it with the rest of `target/`.
- `/private/tmp/claude-502/s/192299795534/scratchpad/dr1-016/` in the system temp directory: `stable.rs` and its binary `stable`, the probe of the sort order.
- `/private/tmp/claude-502/s/192299795534/scratchpad/dr1-016-proto.log` in the system temp directory: the output of the prototype’s tests.

## Design, iteration 2

Changed: `spec.md`, `test-cases.md` and the section `## 016-contracts-api-workflows-daemon` of `docs/open-questions.md`. All 13 findings of `design-review-1.md` were taken; none is left for the backlog. Nothing that the review confirmed was reopened: the scope, the levels, rule B21, the secrets, apply, the traits, the forms of the types, the reading of the concept on `workflow_check`, and one pull request without a split. No type and no signature changed.

### What was done for each finding

1. P2, the reload when files and names are not one to one: changed. Rules B38 to B41 of section 7 are written out again, as four steps: a file that fails layer 1 is rejected; several files that name one workflow are all rejected, in one source or in several, and the file the workflow was accepted from has no priority; a file with the accepted bytes at another path or root keeps its version and the record follows it; a workflow is removed exactly when no file names it and the file of its record was not rejected. B40 says which entries the answer has and in which order two entries of one file come. Also D43, the comment of `ReloadOutcome::Removed` and of `ReloadedFile::workflow`, the example `Ex27`, the assumptions A46 to A48, and the cases 173 (kind A) and 174 to 204 (kind B) of `test-cases.md`.
2. P3, `daemon_version` against M3: changed. M3 says that a list is not an object and that only a member of the object itself counts; cases 135 and 136 have the bodies that show it (`["0.1.0"]` among them).
3. P3, gaps in the cases: changed. Cases 127, 134 and 137 give the equal keys in an order that a tie-break would turn round; the new cases 170 to 172 are lists of 60 entries, which an unstable sort does not keep; case 151 has a show request with `version`, and Q15 names it. O1, M2 and M4 say “in a list of any length”.
4. P3, `Ex22` without the inherited pool: changed. `sandbox` lists `browsers` and `db`; the text was printed by the prototype again, and case 138 names it.
5. P3, two documentation comments: changed in section 5, `WorkflowListResponse::new` and `DaemonReloadResponse::new`.
6. P3, pools of the main file: changed. B36 and B37 name them; whether such a pool is one pool of the daemon or one for each space is passed on to 131 and 211 (A40, the notes for 131 and 211, a question in `docs/open-questions.md`).
7. P3, two questions passed on: changed, in the notes for 111, 221 and 222 and in `docs/open-questions.md`. The question on the paused state names the removal by the reload, the version count and 222, with the advice of the review; the question on an unchanged apply says that it changes the source root and so what runs.
8. P3, the board: changed. The paragraph “Board” of section 11 gives the rule and a table with a row for each of 100, 101, 111, 131 and 140; the notes for 100, 101 and 140 are complete by themselves.
9. P3, two notes for the clients: changed, in the notes for 152 (`pero reload` says when no space was reloaded) and 153 (the two conflicts of an apply, `managed_by` read first).
10. P3, a file that is not UTF-8: changed. Assumption A49, in section 12 and in `docs/open-questions.md`; B23 and the note for 100 refer to it.
11. P3, the request of `daemon_status`: changed. B35 promises that every build reads a body of zero bytes and `{}` as a request of the command; D31 says the same, and the coverage table points to case 147.
12. P3, A44: changed. It says what of the audit record the first version shows and what no command reads: who deleted a workflow, and who accepted the versions before the previous one.
13. P3, the note for the person: changed, in `docs/open-questions.md`. It says in full what a probe is and reaches; D28 and the note for 220 use the same words.

### Numbers

No decision, statement, rule, assumption, example or case has a new number. New: the assumptions A46 to A49, the example `Ex27`, the cases 170 to 204 and the kind B of `test-cases.md`. Changed in place: rules B23 and B35 to B41; statements O1, M2, M3, M4, M5, Q15 and K11; cases 127, 134 to 138, 151 and 158; assumptions A40, A41 and A44.

Kind B is new: a case for a backend, which no function of this module can run. The cases 174 to 204 are not tests of this task; 150 owes them for its stub and 222 for the daemon. The acceptance test author of 016 writes the cases of kind A only, which now include 170 to 173.

### How the values were checked

In the scratch workspace `target/design-016/`, on the pinned toolchain, each command with a time limit and offline:

- The prototype of `daemon_version` was written again with a reader that takes an object only, so that it keeps M3; the documentation comments that section 5 changed are changed in the prototype too.
- `probe/tests/iteration2.rs`, new, 7 tests, all pass. Part 1: the bodies of cases 135 and 136; the orders of cases 127, 134 and 137; the lists of 60 of cases 170 to 172, with the check that `sort_unstable_by`, `sort_unstable_by_key` and a sort with a tie-break by the number each give another order; the message of the show request of case 151; the two orders of case 173. Part 2: a model of B38 to B41 with the cases 174 to 201, 203 and 204, and on each of the cases 174 to 201 and 204 the three checks of case 202.
- `probe/tests/examples.rs` prints `Ex22` and `Ex27`; both texts in `spec.md` are that output, and each value is valid against the schema of its type and reads back equal.
- `statements` (19 tests), `extra` (11), `review1` (4) and `examples` pass. `frozen013` and the unit tests of the copied crate give what iteration 1 recorded: 83 of 85, and 11 of 12 with the one test that case 162 changes.

```text
timeout 580 cargo test --offline -p probe --test iteration2
timeout 580 cargo test --offline -p probe --test statements
timeout 580 cargo test --offline -p probe --test extra
timeout 580 cargo test --offline -p probe --test review1
timeout 580 cargo test --offline -p probe --test examples print_examples -- --nocapture
```

### For the main session

- Board, “Depends on”: 111-state-workflows and 131-config-spaces get 016, as iteration 1 asked. No other row changes.
- Board, “Notes to pass to later tasks”: when the design is approved, record the notes for 100-workflow-parse, 101-workflow-validate and 140-access; the text of each is its bullet in “Notes for existing tasks” of section 11. These three get no dependency on 016, and the table in “Board” of section 11 says why.
- The notes of section 11 for 111, 131, 150, 152, 153, 211, 220, 221 and 222 changed. 150 and 222 owe the cases 174 to 204 as tests.
- `docs/open-questions.md`: the entry “For the person” is reworded and states the reach of a probe in full. Two questions passed on are new (a pool of the main file, for 131 and 211; a space whose management mode changes, for 131), and three are reworded (the audit record of an unchanged apply, which now also asks 222 about a record that follows its file; what a removal keeps; the notification for a rejected file).

### Leftovers

Nothing was deleted with `rm`. The build output of the prototype was cleared with `cargo clean --manifest-path target/design-016/Cargo.toml`. These scratch files stay in place:

- `target/design-016/` in the task worktree, as before, with what this iteration added or changed in it: `probe/tests/iteration2.rs` (new), `probe/tests/examples.rs`, `pero-contracts/src/api/daemon.rs` and `pero-contracts/src/api/workflows.rs`. The folder is ignored by git, and `cargo clean` at the root of the worktree removes it with the rest of `target/`.
- `/private/tmp/claude-502/s/192299795534/scratchpad/d2-016/` in the system temp directory: `examples-i2.txt`, `ex22.json` and `ex27.json`, the output of the prototype.

## Design review, iteration 2

Written: `design-review-2.md`. Verdict: approved. The P2 finding of review 1 is closed and its twelve P3 findings are resolved. Seven new P3 findings are listed for the backlog, in the table at the end of the review.

The review changed no tracked file other than this one and its own, and built nothing in the source tree. It ran the designer’s prototype and model in `target/design-016/` and wrote the rules of the reload a second time as a model in Python, in the system temp directory.

### For the main session

- The note for the person on `workflow_check` is quoted in full in point 5 of the review; finding 6 proposes one clause for it.
- Finding 2 asks for one sentence on the board with the notes for 150 and 222: their designs list the cases 174 to 204 as acceptance tests of their own, and their design reviews check it.
- Finding 4 asks for a note for 200 and a question in `docs/open-questions.md`; findings 3 and 7 for a sentence in the notes for 222 and 150.

### Leftovers

Nothing was deleted with `rm`. The build output of the prototype, which the review created again by running it, was cleared with `cargo clean --manifest-path target/design-016/Cargo.toml`; the sources of the prototype are as the designer left them. These scratch files stay in place:

- `/private/tmp/claude-502/s/192299795534/scratchpad/dr2-016/` in the system temp directory: `model.py`, `sequences.py` and `partial.py` (the model of the reload and its runs), a `__pycache__` folder, and the texts `ex22-proto.json`, `ex22-spec.json`, `ex27-proto.json` and `ex27-spec.json`.
- In `/private/tmp/claude-502/s/192299795534/scratchpad/` in the system temp directory: `dr2-016-spec.diff`, `dr2-016-tc.diff`, `dr2-016-oq.diff`, `dr2-016-board.md`, `dr2-016-iter2.log` and `dr2-016-examples.log`.

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` of design iteration 2 (approved in `design-review-2.md`), without an implementation and without the prototypes of the designer and the reviewers. 64 test functions: one for each of the 63 cases of kind A (101, 103 to 160, 170 to 173), and one more, `cases_170_to_172_the_long_order_is_the_one_of_the_test_cases`, which checks the helper that builds the expected order of the three long lists. No case of kind A is without a test. Cases 102, 161, 168 and 169 (kind R), 162 (kind U), 163 to 167 (kind C) and 174 to 204 (kind B, the cases for a backend that tasks 150 and 222 turn into tests) have no test here.

`tests/acceptance/Cargo.toml`, `tests/acceptance/src/` and `Cargo.lock` are not changed, and no other folder of `tests/acceptance/tests/` is touched. The tests need no async runtime: `block_on` in `support.rs` polls a future once with `std::task::Waker::noop()`. They read no clock, never sleep, use no network and read or write no file. They hold no secret value: the secrets answer is built from names only.

No case contradicts the specification, and none had to be bent. One gap in the data of the cases is closed in the tests and described under “Additions to the cases”.

### Files

All new, all under `tests/acceptance/tests/contracts_api_workflows_daemon/`; this is the list for the freeze:

- `tests/acceptance/tests/contracts_api_workflows_daemon/main.rs`
- `tests/acceptance/tests/contracts_api_workflows_daemon/support.rs`
- `tests/acceptance/tests/contracts_api_workflows_daemon/examples.rs`
- `tests/acceptance/tests/contracts_api_workflows_daemon/skeleton.rs`
- `tests/acceptance/tests/contracts_api_workflows_daemon/commands.rs`
- `tests/acceptance/tests/contracts_api_workflows_daemon/backend.rs`
- `tests/acceptance/tests/contracts_api_workflows_daemon/views.rs`
- `tests/acceptance/tests/contracts_api_workflows_daemon/check.rs`
- `tests/acceptance/tests/contracts_api_workflows_daemon/answers.rs`
- `tests/acceptance/tests/contracts_api_workflows_daemon/daemon.rs`
- `tests/acceptance/tests/contracts_api_workflows_daemon/forms.rs`
- `tests/acceptance/tests/contracts_api_workflows_daemon/requests.rs`
- `tests/acceptance/tests/contracts_api_workflows_daemon/schemas.rs`
- `tests/acceptance/tests/contracts_api_workflows_daemon/general.rs`
- `tests/acceptance/tests/contracts_api_workflows_daemon/long_lists.rs`

`main.rs` names the modules. `support.rs` holds no test: the conventions of `test-cases.md` (`ts`, `sp`, `wn`, `key`, `sched`, `wf`, `aw`, `pp`, `v1`, `summary_of`, `ver`, `space_status`, `reloaded`, `finding`, `report`, `decode`, `block_on`, `serve`, “fails with”, `CYCLE` and the long order) and the helpers for JSON texts and schemas. `examples.rs` holds no test either: the inputs and the examples of section 8 as texts. It was written by a script from `spec.md`, so that every text is the one of the specification byte for byte, and then formatted with `cargo fmt`.

### Tests and cases

| Case | Test | File |
| --- | --- | --- |
| 101 | `case_101_the_module_exports_its_names_and_the_members_of_its_types` | `skeleton.rs` |
| 103 | `case_103_the_twelve_requests_are_the_commands_of_the_table` | `commands.rs` |
| 104 | `case_104_a_request_names_its_space_or_none` | `commands.rs` |
| 105 | `case_105_the_table_holds_the_twelve_commands_after_the_seven` | `commands.rs` |
| 106 | `case_106_the_read_only_commands_are_nine_readers_and_the_other_ten_need_a_member` | `commands.rs` |
| 107 | `case_107_a_name_finds_its_command_and_another_text_finds_none` | `commands.rs` |
| 108 | `case_108_a_request_without_rules_of_its_own_is_valid` | `commands.rs` |
| 109 | `case_109_a_type_that_handles_the_nineteen_commands_is_a_backend_of_each_group` | `backend.rs` |
| 110 | `case_110_a_backend_of_one_group_is_that_group_and_need_not_be_send_or_sync` | `backend.rs` |
| 111 | `case_111_a_request_of_each_group_is_read_handled_and_answered` | `backend.rs` |
| 112 | `case_112_the_answer_of_one_command_does_not_read_as_the_answer_of_another` | `backend.rs` |
| 113 | `case_113_an_accepted_version_is_the_record_without_its_address` | `views.rs` |
| 114 | `case_114_the_status_of_a_schedule_for_the_24_combinations` | `views.rs` |
| 115 | `case_115_the_statuses_of_ex14_are_written_as_shown` | `views.rs` |
| 116 | `case_116_a_summary_takes_each_member_from_one_document_and_compares_nothing` | `views.rs` |
| 117 | `case_117_a_detail_keeps_the_text_as_it_is` | `views.rs` |
| 118 | `case_118_the_summaries_of_ex15_are_written_as_shown` | `views.rs` |
| 119 | `case_119_the_details_of_ex16_are_written_as_shown` | `views.rs` |
| 120 | `case_120_the_inputs_agree_with_each_other` | `views.rs` |
| 121 | `case_121_the_three_layers_have_their_texts_and_their_order` | `check.rs` |
| 122 | `case_122_a_finding_is_shown_with_its_step_and_without_its_layer` | `check.rs` |
| 123 | `case_123_a_report_has_passed_exactly_when_it_has_no_finding` | `check.rs` |
| 124 | `case_124_a_refusal_names_the_first_finding_and_how_many_there_are` | `check.rs` |
| 125 | `case_125_a_refusal_is_cut_to_the_longest_message` | `check.rs` |
| 126 | `case_126_the_reports_of_ex19_are_written_as_shown` | `check.rs` |
| 127 | `case_127_a_workflow_list_is_ordered_by_space_and_then_by_name` | `answers.rs` |
| 128 | `case_128_a_workflow_list_holds_the_summaries_as_they_were_given` | `answers.rs` |
| 129 | `case_129_the_outcome_of_an_apply_follows_from_the_two_version_numbers` | `answers.rs` |
| 130 | `case_130_the_answers_of_apply_and_delete_are_written_as_shown` | `answers.rs` |
| 131 | `case_131_the_answer_of_the_workflow_schema_holds_the_schema_as_it_is_written` | `answers.rs` |
| 132 | `case_132_what_is_not_a_schema_answer_is_rejected` | `answers.rs` |
| 133 | `case_133_the_modes_and_the_outcomes_of_a_reload_have_their_texts` | `daemon.rs` |
| 134 | `case_134_the_status_holds_its_spaces_in_the_order_of_their_names` | `daemon.rs` |
| 135 | `case_135_the_version_is_read_from_a_body_without_the_rest` | `daemon.rs` |
| 136 | `case_136_a_body_that_names_no_version_gives_none` | `daemon.rs` |
| 137 | `case_137_a_reload_answer_is_ordered_by_space_and_then_by_file` | `daemon.rs` |
| 138 | `case_138_the_daemon_answers_of_the_examples_are_written_as_shown` | `daemon.rs` |
| 139 | `case_139_a_required_member_must_be_there` | `forms.rs` |
| 140 | `case_140_an_optional_member_may_be_null_or_absent_and_is_not_written` | `forms.rs` |
| 141 | `case_141_an_unknown_member_is_rejected` | `forms.rs` |
| 142 | `case_142_a_value_that_its_type_refuses_is_rejected` | `forms.rs` |
| 143 | `case_143_a_list_a_set_or_a_map_of_an_answer_is_never_missing_or_null` | `forms.rs` |
| 144 | `case_144_a_workflow_keeps_its_own_forms_inside_an_answer` | `forms.rs` |
| 145 | `case_145_reading_orders_nothing_and_derives_nothing` | `forms.rs` |
| 146 | `case_146_a_set_and_a_map_are_written_in_the_order_of_the_names` | `forms.rs` |
| 147 | `case_147_the_requests_of_ex17_are_written_as_shown_and_read_back` | `requests.rs` |
| 148 | `case_148_an_optional_member_may_be_null_and_the_file_is_any_text` | `requests.rs` |
| 149 | `case_149_a_source_root_starts_with_a_slash` | `requests.rs` |
| 150 | `case_150_a_base_version_is_a_whole_number_of_32_bits` | `requests.rs` |
| 151 | `case_151_a_member_that_the_request_does_not_have_is_rejected` | `requests.rs` |
| 152 | `case_152_a_request_with_a_workflow_file_is_limited_like_any_other` | `requests.rs` |
| 153 | `case_153_a_required_member_of_a_request_must_be_there` | `requests.rs` |
| 154 | `case_154_the_schema_of_a_request_is_a_closed_object_with_descriptions` | `schemas.rs` |
| 155 | `case_155_the_schemas_carry_the_pattern_of_a_root_and_the_bounds_of_a_version` | `schemas.rs` |
| 156 | `case_156_the_schema_of_a_request_accepts_the_examples_and_refuses_what_the_reader_refuses` | `schemas.rs` |
| 157 | `case_157_a_body_that_decodes_is_valid_and_one_case_is_wider` | `schemas.rs` |
| 158 | `case_158_the_schemas_of_the_answers_are_closed_objects_and_accept_the_examples` | `schemas.rs` |
| 159 | `case_159_no_function_panics_whatever_it_is_given` | `general.rs` |
| 160 | `case_160_the_types_have_the_traits_of_the_specification` | `general.rs` |
| 170 | `case_170_a_long_workflow_list_keeps_the_order_of_equal_keys` | `long_lists.rs` |
| 171 | `case_171_a_long_list_of_spaces_keeps_the_order_of_equal_names` | `long_lists.rs` |
| 172 | `case_172_a_long_reload_answer_keeps_the_order_of_equal_files` | `long_lists.rs` |
| 173 | `case_173_two_entries_of_one_file_keep_the_order_they_were_given_in` | `long_lists.rs` |
| 170 to 172, the helper | `cases_170_to_172_the_long_order_is_the_one_of_the_test_cases` | `long_lists.rs` |

### Additions to the cases

Each test does what its case says. Three things go beyond the text of a case, and each follows from the statement the case cites:

- Case 101 also fixes the signatures: it takes every function of section 5 as a function pointer of the type the specification gives, builds every struct with a struct expression that names all its members, names every enum variant, and asks in a generic function that is never called for `Handle` of all nineteen requests from a `Backend`. A member, a variant or a parameter that differs from the specification stops the target from compiling.
- Cases 127 and 134 have one more control for the tie-break. In the data of cases 127 and 170 the equal keys are always given with the version falling (8 before 2; 100, 96, 92 and so on), so a function that breaks a tie by the falling version passes both: the fault run below showed it. The test of case 127 therefore also gives two summaries of one space and workflow that differ in every other member, once in each order, and expects each order to be kept, as O1 says (“no other member breaks a tie”). The test of case 134 does the same with two entries of one space name, as M2 says. For the reload answer case 173 already gives both orders. This is a note for the designer of a later contracts task: an ordering case should give its equal keys in both orders.
- `cases_170_to_172_the_long_order_is_the_one_of_the_test_cases` compares the helper `long_order` with the numbers that the three cases write out (15 entries of each key; 98, 94 to 42; 99 to 43; 97 to 41; 100 to 44), so that the three long tests do not rest on an unchecked helper.

### How the tests were checked

The task’s own target cannot compile until development adds the names to `pero_contracts::api`. To avoid freezing tests that do not compile or that carry lint findings, a throwaway stand-in was used, as for the tests of 013:

- A scratch copy of the workspace in `target/at-016/` (the root manifest with the members `pero-contracts`, `pero-platform` and `tests/acceptance`, copies of those crates, of `Cargo.lock`, `clippy.toml` and `rust-toolchain.toml`, and a link from its `tests/acceptance/tests` to the real folder, so that the real test files are the ones compiled). In its `pero-contracts/src/api/` a stand-in for the new parts, `standin.rs`, with the three traits added to `backend.rs` and the twelve entries to `command.rs`. The stand-in was written by the test author from `spec.md` alone. It is not committed and is not a source for the developer.
- In `target/at-016/`: `cargo clippy --offline -p pero-acceptance --test contracts_api_workflows_daemon -- -D warnings` passes, and `cargo test --offline -p pero-acceptance --test contracts_api_workflows_daemon` gives `64 passed; 0 failed`.
- Deliberate faults, one at a time, each followed by the test command and by restoring the stand-in: 216 faults. 207 make at least one test fail (51 of them exactly one test), and the other 9 stop the tests from compiling: two members widened to 64 bits and seven changes of the three traits (a group without one of its commands, `Backend` without the run group, a `Send` or `Sync` bound, a missing general implementation). No fault passes. The faults cover: a view that drops, swaps or fixes a member, or a status computed from the wrong input (33); the three functions that order, with an unstable sort, a wrong key, a wrong key order, a tie-break by another member in both directions, no sort, merged entries, and names compared as numbers, as paths or without case (35); the check report and its refusal (9); the outcome of an apply (6); the rule and the message of `source_root`, the two schema additions, descriptions and required members of a request (16); `daemon_version` (7); every optional member written as `null` (16); every list, set and map allowed to be missing or left out when empty (20); every type without `deny_unknown_fields` (29); the name, `READ_ONLY`, `LEVEL`, `space()` and the table entry of commands (20); texts of enums, JSON names and member order (16); member types and trait shapes (9).
- The first run had one fault that passed, the tie-break by the falling version in `WorkflowListResponse::new`; the control described above closes it, and the whole run was repeated against the final tests.
- The tests `case_101`, `case_120`, `case_131`, `case_142`, `case_150`, `case_152`, `case_153` and `case_160` failed for no fault of the run. `case_101` and `case_160` check at compile time; `case_120` checks the inputs of section 8 against each other and not the module; `case_152` checks the size limit of 013 with the new requests; the others check behaviour that comes from `serde` and the base types (a value that its type refuses, a required member of a request, the schema held as a value), which the faults of the run did not reach. They passed against the stand-in, and that is all the run says about them.

In the task worktree itself, each command with a time limit and its output in `target/at-016/out/`:

- `cargo fmt --all -- --check` passes.
- `cargo build --workspace --locked` passes.
- `cargo test -p pero-acceptance --locked --test <target>` passes for the six existing targets: `contracts_foundation` 92, `contracts_workflow` 74, `contracts_state` 50, `contracts_step_log` 57, `contracts_api` 85, `platform` 64 tests.
- `cargo clippy --workspace --lib --bins --locked -- -D warnings` passes, and so does clippy with `-D warnings` on the library and the six existing test targets of `pero-acceptance`.

### What is red in `scripts/check.sh` now

Two steps, for one reason: the test target `contracts_api_workflows_daemon` does not compile, because `pero_contracts::api` does not have the names of this task yet.

- “rust: linter”, `cargo clippy --workspace --all-targets --locked -- -D warnings`: 13 errors, all `E0432` (unresolved imports from `pero_contracts::api`), all in `tests/acceptance/tests/contracts_api_workflows_daemon/`.
- “rust: tests”, `cargo test --workspace --locked`: the same target fails to compile.

“rust: formatting” and “rust: build” are green. Both red steps turn green when development adds the module; nothing else is red. The script itself was not run as a whole: its two dashboard steps would install `node_modules` into `crates/pero-dashboard/ui/` of this worktree, which is not there now, from the network, and only `rm` could remove it again. The four Rust steps were run one by one with the commands of the script. The dashboard is not touched by this task.

### Leftovers

Nothing was deleted with `rm`. The build output of the scratch workspace was cleared with `cargo clean` in `target/at-016/`. These scratch files stay in place:

- `target/at-016/` in the task worktree: the scratch workspace with the stand-in, the logs in `out/` (among them `mutants-final.log`, the result of every fault), and the symbolic link `target/at-016/tests/acceptance/tests`, which points at `tests/acceptance/tests` of this worktree. The folder is ignored by git. `cargo clean` at the root of the worktree removes it with the rest of `target/`; it removes the link itself and does not follow it.
- `/private/tmp/claude-502/s/192299795534/scratchpad/at-016/` in the system temp directory: `gen_examples.py`, which wrote `examples.rs` from `spec.md`, and `mutants.py`, which ran the faults.

## Development, iteration 1

### What was done

Everything of section 5 of `spec.md`, in `crates/pero-contracts/src/api/` only. No manifest, no `Cargo.lock`, no `CLAUDE.md`, no `lib.rs`, no other crate and no file under `tests/acceptance/` is changed.

New files, all private submodules whose public names are re-exported from `api`:

- `workflow.rs`: `AcceptedVersion`, `PauseChange`, `ScheduleStatus`, `WorkflowSummary`, `WorkflowDetail`; the requests and answers of list, show, the workflow schema, apply, delete, pause and resume; `ApplyOutcome`.
- `check.rs`: `CheckLayer`, `CheckFinding`, `CheckedCommand`, `CheckReport` with `passed` and `refusal`, `WorkflowCheckRequest`, and the private `check_source_root`, the one rule of Q13 that the check and the apply request share.
- `daemon.rs`: `ManagedBy`, `StepLoad`, `SpaceStatus`, `DaemonStatus`, `daemon_version`, `ReloadOutcome`, `ReloadedFile`, the requests and answers of status, reload, secret names and space variables.
- `workflow_daemon_tests.rs`: 19 unit tests of the new parts.

The four changes to what 013 wrote, as section 4 lists them and nothing else:

1. `command.rs`: twelve entries appended to `COMMANDS` after the seven, in the order of section 5.1.
2. `command.rs`: the comments of `READ_ONLY`, `LEVEL` and `COMMANDS`, word for word as in section 4 (the lines are wrapped at other places than in the specification).
3. `mod.rs`: the module documentation names 013 and 016 as owners; a part “The commands” with the table of the nineteen commands; rule B21 in the part on the order of the checks; the parts “The workflow commands” and “The daemon commands”.
4. `tests.rs`: the one line of case 162. `backend.rs` gets `WorkflowBackend`, `DaemonBackend` and `Backend`, each with its blanket implementation; `Handle` and `RunBackend` are untouched.

How the less obvious statements are kept:

- O1, M2, M4: the three `new` functions sort with `sort_by`, which is stable, on the keys of the statement alone.
- M3: `daemon_version` first asks for UTF-8, then reads with a visitor that takes an object only (a list is refused, also `["0.1.0"]`), reads `version` as a string, refuses it twice, passes over every other member with `IgnoredAny`, and then asks that only white space follows.
- Q13: `validate` of the check and the apply request, through `rule_broken` of 013, so the message has the request prefix.
- K8, D46: the only `schemars` attributes are `extend("pattern" = "^/")` on the two `source_root` members and `extend("maximum" = u32::MAX)` on `base_version`.
- J2: every list, set and map is a plain member without a `serde` default, so it is always written and a missing one or `null` fails the read.

### Deviations and things the reviewer should know

- No deviation from the specification in types, signatures, derives or behaviour.
- Design review 2, finding 5 (P3): closed. `ReloadedFile` and `ReloadOutcome` are answer types, and X11 asks only the request types and their members for the wording of section 5, and “the meaning that section 5 gives” for every other item. So a clause was added to each comment. `ReloadOutcome::Rejected` now reads “The file failed the check, or another file of the space names the same workflow: the daemon keeps the version it had accepted before, if the workflow has one.” `ReloadedFile` now reads “One workflow file that a reload found changed, new, broken or gone, or found to name a workflow that another file of the space names too, and what the reload did.” These two comments therefore differ from the code blocks of section 5.6 by that clause; every other comment of section 5 is kept as written.
- One edge of M3 that no case covers: `serde_json` refuses a document nested deeper than 128 levels, so `daemon_version` gives `None` for a body in which another member is nested deeper than that. Lifting the limit needs the feature `unbounded_depth` of `serde_json`, which is a manifest change and not this task's to make. No answer of this API nests that deep.
- The both-orders controls that the acceptance test author added to cases 127 and 134 ask no more than O1 and M2 say (“no other member breaks a tie”); they pass.
- No frozen acceptance test contradicts the specification. Nothing under “Acceptance test defects”.

### Kind U

| Case | Unit test | File |
| --- | --- | --- |
| 162 | `the_table_holds_the_seven_run_commands_in_order` | `crates/pero-contracts/src/api/tests.rs` |

Case 162 is the only case of kind U. The test differs from main in one line, `COMMANDS.iter().take(7).map(|info| info.name).collect()`. No other test of `tests.rs` is changed, removed or weakened. The 19 further unit tests in `workflow_daemon_tests.rs` belong to no case; they repeat, in a build of the crate alone, the main statements of F1 to F4, T1 to T4, O1 to O5, M1 to M4, J2, J5, Q11, Q13, Q15, K8, C9 and C10.

### How the command and reviewer cases can be checked

- Case 163: `cargo test -p pero-contracts --lib api::` lists `api::tests::the_table_holds_the_seven_run_commands_in_order ... ok`.
- Case 164: `cargo test -p pero-acceptance --test contracts_api`: 85 passed.
- Cases 165 and 167: `git diff --exit-code main...HEAD -- tests/acceptance/tests/contracts_api tests/acceptance/Cargo.toml` and `git diff --name-only main...HEAD`.
- Case 166: `scripts/check.sh`.
- Cases 168 and 169 (kind R): `git diff main...HEAD -- crates/pero-contracts/src/api/`. `grep -n schemars crates/pero-contracts/src/api/{workflow,check,daemon}.rs` shows the three `extend` attributes and nothing else written by hand.
- Cases 102 and 161 (kind R) are read from the same diff. Cases 174 to 204 (kind B) are not tests of this task.

### Results

Each run with its output under `target/dev-016/`:

- `scripts/check.sh`: “all checks passed”, 678 Rust tests passed and none failed. Of these: `pero-contracts` unit tests 161 (142 on main and 19 new), `contracts_api_workflows_daemon` 64, `contracts_api` 85, `contracts_foundation` 92, `contracts_workflow` 74, `contracts_state` 50, `contracts_step_log` 57, `platform` 64, `pero-platform` unit tests 31.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: passes.
- `cargo build --workspace --locked`: passes.
- `cargo test -p pero-contracts --locked`: 161 passed.
- `cargo doc -p pero-contracts --no-deps --locked`: no warning, so every link of the module documentation resolves.
- `git diff --exit-code 95c47189292850f417b1f75b85678a8b692e2f09 HEAD -- tests/acceptance/ Cargo.lock Cargo.toml CLAUDE.md`: prints nothing.

### Leftovers

Nothing was deleted with `rm`. These stay in place; all are ignored by git:

- `target/dev-016/` in the task worktree: the logs of the runs above. `cargo clean` removes it with the rest of `target/`.
- `crates/pero-dashboard/ui/node_modules/` and `crates/pero-dashboard/ui/dist/` in the task worktree: written by the two dashboard steps of `scripts/check.sh`, which the task asked to run as a whole. No listed command removes them; they go with the worktree, or by hand.

## Code review, iteration 1

The review is `code-review-1.md`: approved, with four P3 findings for the backlog. Finding 1 corrects two things in the section “Development, iteration 1” above: `daemon_version` has no limit of 128 levels for the members that it passes over, and `workflow_daemon_tests.rs` has 18 unit tests, next to 143 on main.

### Leftovers

Nothing was deleted with `rm`. These stay in place:

- `target/review-016/` in the task worktree, about 5 MB, ignored by git: the logs of the checks, the probe logs, the mutant results and three scratch copies of the sources (`mw/`, `mw2/`, `mw3/`) without build output. `cargo clean` at the root of the worktree removes it with the rest of `target/`.
- `/private/tmp/claude-502/s/192299795534/scratchpad/cr1-016/` in the system temp directory: `doccmp.py`, `mutants.py` and `table.py`, the scripts of the review. No listed command removes them; they go by hand or with the temp directory.
- `crates/pero-dashboard/ui/node_modules/` and `crates/pero-dashboard/ui/dist/` in the task worktree were written again by `scripts/check.sh`, as recorded under “Development, iteration 1”.

## Integration tests, iteration 1

The report is `integration-1.md`: approved. `origin/main` (`17cfe88`, with the skeleton of 020 and the CI change of #11) was merged into the task branch without conflict as the merge commit `7ba75ca`. On the merged branch `scripts/check.sh`, clippy for `x86_64-unknown-linux-gnu`, the build and every test pass. The targets `contracts_api_workflows_daemon` (64), `contracts_api` (85) and `skeleton` (43, plus 3 lib tests) each passed three times, and nothing was flaky. The frozen tests are unchanged since `95c4718`.

### Leftovers

Nothing was deleted with `rm`. `target/integration-016-1/` in the task worktree holds the output of every command and is ignored by git. `cargo clean` removes it with the rest of `target/`. No `pero daemon` or `pero wrapper` process was left running.

## Publish, attempt 1

`git fetch origin` showed `origin/main` still at `17cfe88`, which the branch already holds through the merge commit `7ba75ca`, so `git merge origin/main` had nothing to merge. On the head `6b4be92`:

- `scripts/check.sh`: all checks passed, 763 tests passed and none failed; the target `contracts_api_workflows_daemon` ran its 64 tests.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: no warning.
- `cargo build --workspace --locked`: passed.
- `git diff --exit-code 95c47189292850f417b1f75b85678a8b692e2f09 HEAD -- tests/acceptance/tests/contracts_api_workflows_daemon/` prints nothing, and against `origin/main` the branch adds exactly the 15 files of that folder under `tests/acceptance/`.

The branch is then pushed once, without force, and the pull request is opened against main.

### Leftovers

Nothing was deleted with `rm`. `target/publish-016/` in the task worktree holds the output of the commands above and is ignored by git; `cargo clean` removes it with the rest of `target/`.
