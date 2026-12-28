# 012-contracts-state: notes

## Design, pass 1, iteration 1

Written: `spec.md`, `test-cases.md`, and the section `## 012-contracts-state` of `docs/open-questions.md` with the assumptions A1 to A20.

What goes beyond the literal board line, each as an assumption:

- A command of a hook or of a notification gets a step state and a step result like a step, under a key such as `on_failure.0` (`StepKey`, assumption A9).
- The run state lists the accepted cancel and resume requests, with who and when (A14).
- The accepted workflow record also says through what the workflow was accepted and which file it was read from (A18).

Values that stay plain because their type belongs to a task that is not merged, or to no task yet:

- `RunContext::params`: the values are `serde_json::Value` and the names plain strings, until 011 defines a type for a parameter value.
- `Invocation::command` is the text of the command, and `CommandList` names the hooks and the notification events on the state side; neither uses a type of 011.
- `ProcessRef::start` is an opaque `String` (a `u64` in iteration 1): 014 decides the form of the text, and this crate does not check it.
- `Actor::User::name` is the name of the identity as a plain string; the access tasks decide what an identity is called.
- The workflow version is a plain `u32`.

Proposed new task, in `spec.md`, section 10: `015-contracts-log`, the format of a step log line, which the wrapper writes and the state store reads.

### How the behaviour was checked

Every statement of section 6 and every case of kind A or U in `test-cases.md` was run against a throwaway implementation of the whole interface, on the pinned toolchain, offline. The check reads the examples E1 to E9 and C1 to C20 out of `spec.md` itself, so the texts in the specification are the texts that the implementation wrote.

Three things the checks found, all recorded in the specification:

- `serde`’s derive ignores extra members next to the tag of a variant without members, also with `deny_unknown_fields` (section 8, first note; statements F9 and V5).
- A derived reader of the format version also accepts a list, so `[2]` would be reported as a newer format (section 8, second note; statement F8).
- A documentation comment on a variant of an enum without members changes the shape of its JSON Schema (section 8, third note; statement S4 allows both shapes).

### Scratch files

The throwaway implementation is the package in `target/design-012/` of this worktree: `src/lib.rs` and the tests in `tests/`, of which `tests/cases.rs` follows the numbers of `test-cases.md`. `target/` is ignored by git, so nothing of it is in a commit. It is not a leftover that needs `rm`: `cargo clean` at the root of the worktree removes `target/` with everything in it. Its own build output was removed with `cargo clean` inside that folder.

To run it again: `cargo test --offline` in `target/design-012/`.

## Design, pass 1, iteration 2

After `design-review-1.md`: changes requested, with one P2 and seven P3 findings. The main session confirmed the resolution of the P2 and decided two points: this task turns on no feature of a dependency, and `015-contracts-log` stays a separate proposed task whose own design decides where its code lives, whether 013 depends on it and which task defines a position in a log.

Changed: `spec.md`, `test-cases.md`, and the section `## 012-contracts-state` of `docs/open-questions.md`.

### How each finding was resolved

| Finding | Level | Resolution |
| --- | --- | --- |
| 1. The step state cannot hold the process start that the platform module produces | P2 | Resolved, as the review and the main session say. `ProcessRef::start` is a plain `String`: the text that the platform module gives, kept as it is. The contract does not repeat the pattern of 014 and checks nothing in the text. `pid` stays a `u32`. Changed in `spec.md`: decision S12; the “Derives” list (`ProcessRef` keeps `Hash` and is no longer `Copy`); `ProcessRef` in section 5.5; statement V6, which loses the range of `start`; the new statement V7, which says what `start` reads and rejects, a number included; one sentence in S2 on the schema of `start`; the examples E3, C8, C9 and C20 and one sentence before them; the notes for 014 and for 120 and 212 in section 10, the second with the sentence on the conversions back that can fail; assumption A8, in section 11 and in `docs/open-questions.md`. Changed in `test-cases.md`: case 21 (a `start` given as a number or as `null`, a `pid` given as a string, inside a document), case 22 (the range of `start` is gone), case 45 (the schema of `start`), case 51 (`ProcessRef` is `Hash` and not `Copy`), the new case 57 for V7, and the coverage table. The other case numbers are unchanged |
| 2. The exception of F6 depends on which crates are in the build | P3 | Left for the backlog, by decision of the main session: no feature of `serde_json` is turned on here, and the exception of F6 stays as it is. Still open: A11 in `docs/open-questions.md` gives as the reason that `serde_json` is built without `float_roundtrip`, which holds for `pero-contracts` built alone and not for a build that holds `jsonschema` |
| 3. The note for 011 promises more than holds | P3 | Resolved in the note for 011, section 10, which this iteration changes anyway: it now gives the condition on numbers, and says that a typed value reads less than F12 and that acceptance case 26 then changes through a specification review. F12 itself is unchanged |
| 4. A run does not record the source root it started with | P3 | Recorded as a question at the end of the section in `docs/open-questions.md`, with the assumption “not decided here; 200 and 221 decide it”. No member was added |
| 5. A notification sent by the gate on reload has no run | P3 | Left for the backlog. It needs A20 in two files and the note for 222 |
| 6. Small gaps in the statements, (a) to (d) | P3 | Left for the backlog. They are clauses in F7, F9, F13, V5 and S3, statements that this iteration does not otherwise change, and (a) and (b) would each need a test case |
| 7. `format` has one valid value and every writer fills it in by hand | P3 | Resolved with one note at the head of the notes for existing tasks, section 10: fill `format` from `<Type>::FORMAT`, never with a literal |
| 8. The proposed task 015 does not say where its code lives | P3 | Resolved by the decision of the main session. Section 10 now calls the task a proposal only, and lists as not decided here: where its code lives, whether 013 depends on it, and which task defines a position in a log. The function pair is gone from the proposed scope, and the dependencies read “010 at least” |

### How the behaviour was checked

The throwaway implementation in `target/design-012/` was changed to the text form and run again, offline, on the pinned toolchain: 57 tests pass, 43 of them in `tests/cases.rs`, which follows the case numbers and reads E1 to E9 and C1 to C20 out of `spec.md`. So the four changed examples are the bytes the implementation writes. Checked for the new statements: a derived `String` member reads the empty string, a text with spaces at both ends and a letter outside ASCII, and 1000 characters, and writes each back unchanged; it rejects a number, a boolean, `null`, a list and an object; `schemars` gives the member `"type": "string"` and no `pattern`, `minLength` or `maxLength`.

### Scratch files

As in iteration 1: the package in `target/design-012/`, ignored by git, removed with everything else in `target/` by `cargo clean` at the root of the worktree. Its own build output was removed again with `cargo clean` inside that folder. `target/review-012-1/` belongs to the design reviewer and was not touched. Nothing needs `rm`.

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` at commit 05f864c. One new test target, the folder `tests/acceptance/tests/contracts_state/`. No other file under `tests/acceptance/` is changed: `tests/acceptance/Cargo.toml`, `tests/acceptance/src/lib.rs` and the tests of 010 are as on main, and `Cargo.lock` is untouched.

The tests cannot compile on this branch until the developer has built the interface of section 5 in `crates/pero-contracts/src/state/`.

### Files added

All under `tests/acceptance/tests/contracts_state/`:

| File | Holds |
| --- | --- |
| `main.rs` | The module list of the test target |
| `texts.rs` | The texts of E1 to E9 and C1 to C20, copied from section 7 of `spec.md` by a script, so they are the bytes of the specification |
| `examples.rs` | The values of E1 to E9 and C1 to C20 as struct literals; the trait `Document`, which gives each of the nine documents its example and its members of D1; the macros that run a check for every document and for every example |
| `support.rs` | Helpers: `ts`, `version`; `read`, `invalid`, `invalid_source`, `unsupported`, `rejected`; `edit`, `set`, `without` and `replaced`, which change an example as the conventions of `test-cases.md` say |
| `skeleton.rs` | Cases 1 and 2 |
| `writing.rs` | Cases 4 to 10 |
| `reading.rs` | Cases 11 to 15 |
| `strictness.rs` | Cases 16 to 24 and 26 to 28 |
| `values.rs` | Cases 29 to 33 and 57, and the tables of the seven plain enums with their texts |
| `step_key.rs` | Cases 34 to 43 |
| `schemas.rs` | Cases 44 to 49 |
| `general.rs` | Cases 50 and 51 |

### Tests and the cases they cover

Every case of kind A has exactly one test, 50 in all. The number in the name of a test is the number of its case. Cases 3, 52, 53, 55 and 56 are of kind R, case 54 of kind C and case 25 of kind U; they have no acceptance test.

| Case | Test |
| --- | --- |
| 1 | `skeleton::case_01_the_state_module_exports_the_names_of_the_specification` |
| 2 | `skeleton::case_02_the_nine_documents_have_their_kind_and_format_version_1` |
| 4 | `writing::case_04_to_json_gives_exactly_the_bytes_of_the_example` |
| 5 | `writing::case_05_the_written_text_has_the_layout` |
| 6 | `writing::case_06_serde_json_writes_the_members_in_the_declared_order` |
| 7 | `writing::case_07_maps_and_sets_are_written_in_key_order_whatever_the_insertion_order` |
| 8 | `writing::case_08_equal_values_give_equal_bytes` |
| 9 | `writing::case_09_to_json_refuses_a_value_with_another_format_version` |
| 10 | `writing::case_10_a_written_document_reads_back_equal` |
| 11 | `reading::case_11_from_json_gives_the_value_of_the_example` |
| 12 | `reading::case_12_a_newer_format_is_reported_before_the_content_is_read` |
| 13 | `reading::case_13_bytes_that_are_not_a_document_with_a_format_version_are_invalid` |
| 14 | `reading::case_14_the_checks_run_in_the_order_of_the_specification` |
| 15 | `reading::case_15_reading_accepts_what_is_valid_and_not_canonical` |
| 16 | `strictness::case_16_an_unknown_member_of_the_document_is_rejected` |
| 17 | `strictness::case_17_an_unknown_member_inside_the_document_is_rejected` |
| 18 | `strictness::case_18_a_missing_required_member_is_rejected` |
| 19 | `strictness::case_19_an_optional_member_reads_as_no_value_when_missing_and_when_null` |
| 20 | `strictness::case_20_a_list_or_a_map_must_be_there_also_when_empty` |
| 21 | `strictness::case_21_a_value_of_the_wrong_json_type_is_rejected` |
| 22 | `strictness::case_22_numbers_are_read_within_the_range_of_their_type` |
| 23 | `strictness::case_23_a_value_that_its_base_type_rejects_is_reported_with_the_text_of_that_error` |
| 24 | `strictness::case_24_a_member_of_a_struct_that_occurs_twice_is_rejected` |
| 26 | `strictness::case_26_a_parameter_value_is_any_json_value_and_is_kept_as_it_is` |
| 27 | `strictness::case_27_deep_nesting_and_numbers_out_of_range_give_an_error_and_no_overflow` |
| 28 | `strictness::case_28_the_types_check_no_rule_across_members` |
| 29 | `values::case_29_a_plain_enum_is_written_as_its_text` |
| 30 | `values::case_30_a_plain_enum_reads_from_exactly_its_texts` |
| 31 | `values::case_31_a_run_is_finished_with_success_failed_and_cancelled` |
| 32 | `values::case_32_an_enum_with_a_tag_is_written_as_an_object_with_kind_first` |
| 33 | `values::case_33_an_enum_with_a_tag_reads_exactly_the_members_of_its_variant` |
| 57 | `values::case_57_the_start_of_a_process_is_any_text_and_is_kept_as_it_is` |
| 34 | `step_key::case_34_a_text_without_a_dot_is_a_step` |
| 35 | `step_key::case_35_a_list_a_dot_and_a_position_is_an_entry` |
| 36 | `step_key::case_36_a_text_without_a_dot_that_is_no_step_id_gives_the_name_error` |
| 37 | `step_key::case_37_a_text_with_a_dot_that_is_no_entry_is_malformed` |
| 38 | `step_key::case_38_the_errors_print_as_the_specification_says` |
| 39 | `step_key::case_39_a_key_converts_from_a_step_id_and_parses_back_from_its_text` |
| 40 | `step_key::case_40_steps_order_before_entries_and_entries_by_list_and_position` |
| 41 | `step_key::case_41_json_writes_and_reads_one_checked_string` |
| 42 | `step_key::case_42_a_key_works_as_a_map_key_in_the_order_of_the_keys` |
| 43 | `step_key::case_43_parsing_hostile_text_returns_an_error_and_does_not_panic` |
| 44 | `schemas::case_44_the_schema_of_a_document_is_a_closed_object_with_the_members_of_d1` |
| 45 | `schemas::case_45_the_schema_of_a_struct_inside_a_document_is_a_closed_object` |
| 46 | `schemas::case_46_the_schema_of_a_step_key_is_a_string_with_the_pattern_and_is_inlined` |
| 47 | `schemas::case_47_the_schema_of_a_plain_enum_names_exactly_its_texts` |
| 48 | `schemas::case_48_the_schema_of_an_enum_with_a_tag_has_one_closed_object_per_variant` |
| 49 | `schemas::case_49_every_type_of_the_module_has_a_schema` |
| 50 | `general::case_50_reading_hostile_bytes_returns_an_error_and_does_not_panic` |
| 51 | `general::case_51_the_types_have_the_traits_of_the_specification` |

### How the cases were read

Nothing in the specification was missing for a test. Three readings, none of which adds or drops a check:

- Case 47. A schema without `oneOf` is checked like one entry: `type` is `string`, it has an `enum` or a `const`, and the strings of both are collected. S4 expects an `enum` there; the test does not reject a `const`.
- Case 50. “Every prefix” is every prefix in bytes. The texts of E1 to E9 are ASCII, so that is the same as in characters.
- Cases 44 and 12. The numbers 1 and 4294967295 of a schema are compared as `f64`, as the tests of 010 do; both are exact.

No test depends on how a floating-point number with 15 to 17 significant digits reads back. The only fraction in a test is the `0.5` of case 26 and the `1.0` and `1.5` that must be rejected; `0.5` is exact in binary and reads the same with and without the `float_roundtrip` feature of `serde_json`. No test depends on the order of members in a `serde_json::Value` either.

### How the tests were checked

The acceptance crate does not build on this branch yet, so the tests were built and run in a scratch workspace, against the designer’s throwaway implementation in `target/design-012/`, which I linked as a library and did not read: a small crate there re-exports the crate root of `pero-contracts` and puts the prototype in place of `state`, and the test target is the folder of this task by path. On the pinned toolchain, offline: the 50 tests pass, and `cargo clippy --all-targets -- -D warnings` with the `clippy.toml` of the workspace is clean. `cargo fmt --all -- --check` passes in the worktree.

That shows that the tests compile against an interface written from section 5 and that they agree with the behaviour the designer checked. It does not replace the run against the real crate, which is the developer’s.

### Scratch files

- `target/accept-012/` in this worktree: the scratch workspace (`Cargo.toml`, `Cargo.lock`, `clippy.toml`, `rust-toolchain.toml`, `shim/`, `run/`). Its build output was removed with `cargo clean` inside that folder. `target/` is ignored by git, and `cargo clean` at the root of the worktree removes the folder with the rest of `target/`.
- The script that copied the examples out of `spec.md`, and two files it wrote, are in the temporary directory of the session, outside the repository.

Nothing needs `rm`.

## Development, iteration 1

Built the interface of `spec.md`, section 5, in `crates/pero-contracts/src/state/`, with unit tests next to the code.

| File | Holds |
| --- | --- |
| `mod.rs` | The module documentation, the private submodules and the re-exports |
| `file.rs` | `StateFile` with the provided `to_json` and `from_json`, `ReadError`, `WriteError`, the reader of the format version, and the macro that implements `StateFile` for a document |
| `text.rs` | The macro that gives a plain enum `as_str` and `Display`, and the test helper that compares those texts with the JSON texts |
| `who.rs` | `Actor`, `Trigger` |
| `step_key.rs` | `CommandList`, `StepKey`, `StepKeyError` |
| `run.rs` | `RunStatus`, `RunRequestKind`, `RunRequest`, `RunState`, `RunContext`, `ActiveRunMarker` |
| `step.rs` | `StepStatus`, `FailureReason`, `NotRunReason`, `ProcessRef`, `Invocation`, `Attempt`, `StepState`, `Exit`, `StopCause`, `StepResult` |
| `workflow.rs` | `LastInterval`, `PausedState`, `AcceptedThrough`, `AcceptedWorkflow`, `AuditEvent`, `AuditRecord` |

Outside the folder, the one edit of section 3: in `crates/pero-contracts/Cargo.toml` the line `serde_json = { workspace = true }` moved from `[dev-dependencies]` to `[dependencies]`, with no feature. `Cargo.lock` did not change. Nothing else was touched: not `src/lib.rs`, not the base files, not the root `Cargo.toml`, nothing under `tests/acceptance/`.

### What the reviewer should know

- `from_json`, step 1 and 2 of F7. A private reader (`FormatProbe`, a `DeserializeSeed`) accepts a JSON object only, puts the first member `format` into a slot as soon as it is read and skips the other members with `serde::de::IgnoredAny`. Corrected in iteration 2, after finding 1 of `code-review-1.md`: this bullet first said that a newer format gives `Unsupported` also when the rest of the document does not parse, and that acceptance case 27 needs that. Both were wrong. The reader now fails with `Invalid` whenever the bytes are not one JSON document, before the versions are compared, and case 27 gives `Unsupported` because skipping a value as `IgnoredAny` has no depth limit. With the member `format` twice, the first one decides step 2, and a readable version then fails the strict read as a duplicate member (F15 leaves this open).
- A document is parsed twice, once for the format version and once strictly. State files are small, and the first pass builds nothing.
- The three enums with a tag that have a variant without members (`Actor`, `Trigger`, `NotRunReason`) derive `Serialize` and `JsonSchema` and read through a private copy whose variants all have braces, with a hand-written `Deserialize` that converts. This is the first developer note of section 8, without `#[serde(from = "…")]`, so `schemars` sees only the public enum. `Exit` and `AuditEvent` have no such variant and derive `Deserialize`.
- No open question was needed: nothing was decided beyond the specification.
- No unit test depends on how a floating-point number reads back; no fraction appears in a unit test except `1.0` and `1.5`, which must be rejected.

### Result

`scripts/check.sh` passes: 86 unit tests in `pero-contracts` (38 of them new, in `state`), the 50 acceptance tests of `contracts_state` and the 92 of `contracts_foundation`. No acceptance test defect was found.

### Scratch files

`target/check-012.log`, the output of the check, inside `target/`, which git ignores and `cargo clean` removes. Nothing needs `rm`.

## Development, iteration 2

After `code-review-1.md`: changes requested, with one P1, one P2 and four P3 findings. Changed: `file.rs`, `run.rs` and `step.rs` in `crates/pero-contracts/src/state/`, and this file. Nothing outside `src/state/` was touched, and nothing under `tests/acceptance/`.

### How each finding was closed

| Finding | Level | Resolution |
| --- | --- | --- |
| 1. A newer format is reported for bytes that are not a JSON document | P1 | Closed. `from_json` in `file.rs` now follows the order of F7: the first pass and the check for bytes after the document return their error as `Invalid` before the format version is compared with `FORMAT`. The reader of the format version no longer writes into a slot that survives an error; it returns the version when the whole object was read. The documentation comment of `from_json`, the comments inside it and the comment on `FormatProbe` say this now, and the first bullet of “Development, iteration 1”, “What the reviewer should know”, is corrected in place. New unit test `a_newer_format_does_not_hide_bytes_that_are_not_one_json_document` in `file.rs`: the eight inputs of the table in the review, plus `{"format":2}]`, `{"format":2,`, a broken member after format 1 and after 4294967295, and a byte order mark before `{"format":2}`, each `Invalid`; and a whole document with format 2 and white space on both sides, `Unsupported` |
| 2. The unit test of case 25 is missing | P2 | Closed. `a_key_that_occurs_twice_in_a_map_keeps_the_last_value` in `run.rs` reads a `RunContext` with `"params":{"a":1,"a":2}` and `"vars":{"X":"1","X":"2"}` and expects `a` → 2 and `X` → `"2"`, one entry each. `a_key_that_occurs_twice_in_env_keeps_the_last_value` in `step.rs` does the same for `env`, which F13 names and case 25 does not |
| 3. Bytes that are not UTF-8 inside a skipped string of a newer document | P3 | Left for the backlog |
| 4. The errors of three enums name a private type | P3 | Left for the backlog |
| 5. Comments on variants state rules of the life cycle | P3 | Left for the backlog |
| 6. Nothing keeps the public enum and its private copy in step | P3 | Left for the backlog |

### What the reviewer should know

- Acceptance case 27 still passes, as the review predicted: with format 2 and 100 000 nested lists the first pass returns `Ok`, so step 2 answers `Unsupported`. No acceptance test defect was found.
- The member `format` twice: unchanged and still pinned by no test, because F15 leaves it open. The first one decides step 2; a second one that is no format version fails step 1.

### Result

`scripts/check.sh` passes: 89 unit tests in `pero-contracts` (41 of them in `state`, 3 new), the 50 acceptance tests of `contracts_state` and the 92 of `contracts_foundation`. `git diff --exit-code 8b3f2f8 HEAD -- tests/acceptance/` shows no difference.

### Scratch files

`target/check-012.log`, the output of the check, replaced by this run. `target/review-012/` belongs to the code reviewer and was not touched. Nothing needs `rm`.

## Integration tests, iteration 2

Written: `integration-2.md`, verdict approved. `scripts/check.sh`, the 50 acceptance tests of `contracts_state` alone, and the Linux clippy pass in the worktree; the frozen acceptance tests are unchanged since 8b3f2f8. A scratch copy of this branch with `task/011-contracts-workflow` (151aa33) merged in merges cleanly and passes `scripts/check.sh` and the Linux clippy.

### Scratch files and leftovers

- `target/integration-012-check.log` and `target/integration-012-clippy-linux.log` in this worktree, inside `target/`, which git ignores and `cargo clean` removes.
- Leftover that needs `rm`: the scratch clone `/private/tmp/claude-502/s/192299795534/scratchpad/integration-012-merge`, in the system temp directory. Its Cargo build output was removed with `cargo clean`; the clone itself, with the `node_modules` and dashboard build of its `crates/pero-dashboard/ui/`, stays. Next to it, in the same scratchpad folder, are its two logs, `integration-012-merge-check.log` and `integration-012-merge-clippy-linux.log`.

## Publish, attempt 1

- Head before the merge: `399b074`. `origin/main` after `git fetch origin`: `4fe2eb6` (holds the merged task 011-contracts-workflow).
- `git merge origin/main`: clean, no conflict. Merge commit: `8128a65`.
- `scripts/check.sh` on the merge commit: green ("all checks passed"). Output in `target/publish-012/check.log`.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: green. Output in `target/publish-012/clippy-linux.log`.
- Frozen acceptance tests: `git diff --exit-code 8b3f2f8 HEAD -- tests/acceptance/tests/contracts_state/` prints nothing, and against `origin/main` the branch adds exactly the 12 files in `tests/acceptance/tests/contracts_state/` and changes nothing else under `tests/acceptance/`.
- No code and no tests were changed in this step. No leftovers outside `target/`.
