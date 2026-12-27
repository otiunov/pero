# 010-contracts-foundation: notes

## Design, iteration 2: how the findings of design review 1 were resolved

The numbers are those of `design-review-1.md`. Both P2 findings are closed. Findings 4 and 5 are P3 and went in now, because they touch the rules the person gave after the first design: push once per task, and no `rm`. The other P3 findings stay for the backlog, except where the fix was one clause in a line that changed anyway.

| # | Level | Resolution | Where |
| --- | --- | --- | --- |
| 1 | P2 | Resolved. `async_fn_in_trait = "allow"` is added to `[workspace.lints.rust]`, with the reason in a comment: interfaces are used through generics on one thread, so no `Send` bound is wanted. The “Interfaces that wait” bullet of the `CLAUDE.md` block names the lint and says that a crate does not add an `allow` of its own. Decision D2 carries the same choice and reason. Test case 76 checks the key. | `spec.md` section 2 (D2), section 3.1, section 3.2 with a new note under the list; `test-cases.md` case 76 |
| 2 | P2 | Resolved. The “Clock” bullet names the lightness budget tests as the third place that may use the forbidden calls, so it agrees with the “Tests and time” bullet and with A2. Decision D13 lists the three places, and section 9 has a note for 301 on how its tests allow the calls. | `spec.md` section 2 (D13), section 3.1, section 9 |
| 3 | P3 | Backlog. `std::time::SystemTime::elapsed` is not added to `disallowed-methods`: it changes section 3.3, decision D13 and the count of paths in case 77. | - |
| 4 | P3 | Resolved now. Cases 2, 79 and 85 start from the local diff between main and the task branch, `git diff main...HEAD`. The description of kind R says that the reviewer reads that diff in the task worktree and that there is no pull request at that step. Case 82 starts from the task worktree. Neither file tells a role to push or to open a pull request. | `test-cases.md` kinds, cases 2, 79, 82, 85 |
| 5 | P3 | Resolved now. The probe of case 84 lives in `target/probe-clock` of the task worktree, or in the system temp directory, and nowhere else. The case ends with `cargo clean` in the probe folder; the folder is left in place and is not deleted with `rm`; a folder in the system temp directory is recorded under “Leftovers”. The description of kind C gives the same places for any scratch file. | `test-cases.md` kinds, case 84 |
| 6 | P3 | Backlog. Cases 75 and 78 stay acceptance tests; the note for 300 is unchanged. When 300 drops entries from `[workspace.dependencies]`, the change of case 75 goes through a test change review. | - |
| 7 | P3 | Backlog. G2 does not yet state how YAML plain scalars are read. | - |
| 8 | P3 | Backlog. G5 still says “exactly these keywords”; whether a published schema may carry a `description` is not decided. | - |
| 9 | P3 | Backlog. The edges of M5 and M7, and the sentence “every type is `Send + Sync`” that does not hold for `Sleep`. | - |
| 10 | P3 | Partly resolved, in two lines that were reworded for finding 4. Case 2 now also checks K4: the module order and the exact list of re-exports. Case 85 now also checks section 7: the manifest of `pero-contracts` holds exactly the listed dependencies, so no Tokio. Backlog: a case for M3 with a `set` through another clone that wakes a sleep, and a command case with `cargo tree -e features -i tokio`. | `test-cases.md` cases 2, 85, coverage table |
| 11 | P3 | Backlog. `unused_dependencies = "deny"` under `[workspace.lints.cargo]` is not added. | - |
| 12 | P3 | Backlog. No rows for `bytes` and `tempfile` in the decision table; the note on Tokio features still reads as a closed list. The binding text in the `CLAUDE.md` block forbids only `rt-multi-thread` and `full`. | - |
| 13 | P3 | Partly resolved, in the row of 014 that changed for the decision below. Its “Needed by” column now names 110 (the atomic write) and 200 (the host name), which already depend on 020. Backlog: the note for 120 on a replaced binary, and the note for 230 and 231 on the time that `pero prune` sees as a step. | `spec.md` section 9 |
| 14 | P3 | Backlog. No `checked_add_millis`; nothing in the first version needs it. | - |
| 15 | P3 | No change. A3, A4 and A7 are recorded in `docs/open-questions.md` for the person. The loose sentence in A3 about prefixes is left as it is. | - |

The open point of the review section “The split: 014-platform”, who owns the row for `pero-platform` in the crate table of `CLAUDE.md` and its entries in the root `Cargo.toml`: the main session decided that task 014 owns both. Section 9 of `spec.md` says so and adds that 014 changes nothing else in the two files, that the `members` list needs no change, and that 014 keeps the name `pero_platform::clock_from_env()`. The entry A1 in `docs/open-questions.md` carries the answer.

Checked again on the pinned toolchain 1.101.0, in a probe under `target/` of the task worktree:

- A workspace with the lint tables of section 3.2 and a public trait with one `async fn`: `cargo clippy --workspace --all-targets -- -D warnings` passes with `async_fn_in_trait = "allow"` and fails without it, with “use of `async fn` in public traits is discouraged as auto trait bounds cannot be specified”.
- Case 84 as now written, with the probe in a folder under `target/` of the worktree and `CLIPPY_CONF_DIR` set to a folder that holds the `clippy.toml` of section 3.3: clippy fails with “use of a disallowed method `std::time::SystemTime::now`” and the note “take the time from the clock”. `cargo clean` in the probe folder removes its build output.

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` at commit 516a900, without any code of the crate. Nothing in the specification was missing for a test.

Files added or changed under `tests/acceptance/`; these are the files to freeze:

- `tests/acceptance/Cargo.toml` (changed): the `[dev-dependencies]` of section 8 of the specification.
- `tests/acceptance/tests/contracts_foundation/main.rs` (added): the module list of the one test target, `contracts_foundation`.
- `tests/acceptance/tests/contracts_foundation/support.rs` (added): helpers, no tests.
- `tests/acceptance/tests/contracts_foundation/skeleton.rs` (added)
- `tests/acceptance/tests/contracts_foundation/format_version.rs` (added)
- `tests/acceptance/tests/contracts_foundation/names.rs` (added)
- `tests/acceptance/tests/contracts_foundation/run_id.rs` (added)
- `tests/acceptance/tests/contracts_foundation/content_hash.rs` (added)
- `tests/acceptance/tests/contracts_foundation/timestamp.rs` (added)
- `tests/acceptance/tests/contracts_foundation/duration.rs` (added)
- `tests/acceptance/tests/contracts_foundation/interval.rs` (added)
- `tests/acceptance/tests/contracts_foundation/clock.rs` (added)
- `tests/acceptance/tests/contracts_foundation/no_panic.rs` (added)
- `tests/acceptance/tests/contracts_foundation/workspace.rs` (added)

`tests/acceptance/src/lib.rs` is unchanged. The helpers need `pero-contracts`, which is a dev-dependency and so cannot be used from `src/`; they live in `support.rs` of the test target.

Run them with `cargo test -p pero-acceptance --test contracts_foundation`. The acceptance crate does not build until the developer has applied section 3.2 of the specification to the root `Cargo.toml` and updated `Cargo.lock`.

The tests, 92 in all. The number in a test name is the number of the test case it covers. Every case of kind A is covered: 1, 3 to 69, 73 to 78, 80 and 81.

| File | Test | Case |
| --- | --- | --- |
| `skeleton.rs` | `skeleton::case_01_the_crate_root_exports_the_base_types_and_the_modules` | 1 |
| `format_version.rs` | `format_version::case_03_new_rejects_zero_and_accepts_one_to_the_largest_number` | 3 |
| | `format_version::case_04_check_supported_accepts_up_to_the_newest_version` | 4 |
| | `format_version::case_05_versions_order_by_number_and_print_as_decimal` | 5 |
| | `format_version::case_06_json_writes_and_reads_an_integer` | 6 |
| | `format_version::case_07_json_rejects_everything_but_an_integer_from_one` | 7 |
| | `format_version::case_08_yaml_reads_a_plain_scalar_and_rejects_zero` | 8 |
| | `format_version::case_09_the_schema_is_an_integer_from_one` | 9 |
| `names.rs`, once in each of the modules `names::workflow_name`, `names::step_id` and `names::space_name` | `case_10_accepts_valid_names_and_keeps_the_text` | 10 |
| | `case_11_rejects_the_empty_name` | 11 |
| | `case_12_counts_the_length_in_characters_and_checks_it_first` | 12 |
| | `case_13_reports_the_first_character_that_breaks_the_rule` | 13 |
| | `case_15_gives_its_text_back_and_orders_as_text` | 15 |
| | `case_16_json_writes_and_reads_one_checked_string` | 16 |
| | `case_17_works_as_a_map_key_in_json_and_yaml` | 17 |
| | `case_18_the_schema_is_a_string_with_the_name_pattern` | 18 |
| `names.rs` | `names::case_14_check_name_uses_the_kind_of_name_it_is_given` | 14 |
| | `names::case_19_the_message_names_the_value_the_character_and_the_rule` | 19 |
| `run_id.rs` | `run_id::case_20_new_writes_the_start_time_without_colons_and_the_suffix` | 20 |
| | `run_id::case_21_the_suffix_is_the_entropy_in_base_36` | 21 |
| | `run_id::case_22_new_cuts_the_start_time_to_the_second` | 22 |
| | `run_id::case_23_new_works_at_both_ends_of_the_range` | 23 |
| | `run_id::case_24_parsing_gives_the_start_the_suffix_and_the_text_back` | 24 |
| | `run_id::case_25_parsing_rejects_every_other_shape` | 25 |
| | `run_id::case_26_parsing_rejects_a_start_time_that_does_not_exist_or_is_out_of_range` | 26 |
| | `run_id::case_27_run_ids_sort_by_start_time_and_then_by_suffix` | 27 |
| | `run_id::case_28_json_reads_and_writes_one_checked_string_also_as_a_map_key` | 28 |
| | `run_id::case_29_text_with_characters_of_several_bytes_is_rejected_without_a_panic` | 29 |
| `content_hash.rs` | `content_hash::case_30_of_is_the_sha_256_digest_of_the_bytes` | 30 |
| | `content_hash::case_31_equal_bytes_give_equal_hashes` | 31 |
| | `content_hash::case_32_parsing_accepts_only_the_canonical_form` | 32 |
| | `content_hash::case_33_json_writes_and_reads_one_checked_string` | 33 |
| `timestamp.rs` | `timestamp::case_34_parsing_reads_both_shapes_as_milliseconds_since_1970` | 34 |
| | `timestamp::case_35_display_always_writes_three_digits_of_milliseconds` | 35 |
| | `timestamp::case_36_from_unix_millis_accepts_only_the_range` | 36 |
| | `timestamp::case_37_parsing_rejects_every_other_shape` | 37 |
| | `timestamp::case_38_parsing_rejects_a_date_or_a_time_of_day_that_does_not_exist` | 38 |
| | `timestamp::case_39_29_february_exists_only_in_leap_years` | 39 |
| | `timestamp::case_40_parsing_rejects_a_time_out_of_range_after_the_date_check` | 40 |
| | `timestamp::case_41_adding_and_subtracting_a_duration_stays_in_the_range` | 41 |
| | `timestamp::case_42_millis_since_and_truncated_to_seconds` | 42 |
| | `timestamp::case_43_converts_to_and_from_a_jiff_timestamp` | 43 |
| | `timestamp::case_44_timestamps_order_by_time_and_debug_shows_the_text` | 44 |
| | `timestamp::case_45_json_writes_the_canonical_text_and_reads_both_shapes` | 45 |
| | `timestamp::case_46_the_schema_is_a_date_time_string_with_the_pattern` | 46 |
| `duration.rs` | `duration::case_47_parsing_reads_a_whole_number_and_one_unit` | 47 |
| | `duration::case_48_parsing_rejects_every_other_shape` | 48 |
| | `duration::case_49_parsing_rejects_more_seconds_than_fit` | 49 |
| | `duration::case_50_display_uses_the_largest_unit_that_divides_the_length` | 50 |
| | `duration::case_51_constants_order_and_the_standard_duration` | 51 |
| | `duration::case_52_json_and_yaml_read_and_write_one_checked_string` | 52 |
| | `duration::case_53_the_schema_is_a_string_with_the_duration_pattern` | 53 |
| `interval.rs` | `interval::case_54_new_accepts_a_start_that_is_not_after_the_end` | 54 |
| | `interval::case_55_the_start_belongs_to_the_interval_and_the_end_does_not` | 55 |
| | `interval::case_56_json_writes_start_and_end_as_timestamps` | 56 |
| | `interval::case_57_json_reads_exactly_start_and_end` | 57 |
| | `interval::case_58_the_schema_is_an_object_with_two_required_timestamps` | 58 |
| `clock.rs` | `clock::case_59_time_moves_only_when_the_test_moves_it` | 59 |
| | `clock::case_60_clones_share_one_time_and_one_set_of_sleeps` | 60 |
| | `clock::case_61_a_sleep_is_woken_and_completes_when_the_time_reaches_its_deadline` | 61 |
| | `clock::case_62_a_sleep_with_a_deadline_that_is_not_later_than_now_completes_at_once` | 62 |
| | `clock::case_63_sleep_fixes_its_deadline_when_it_is_called` | 63 |
| | `clock::case_64_pending_sleeps_count_from_creation_until_the_deadline_or_the_drop` | 64 |
| | `clock::case_65_a_completed_sleep_does_not_count_again_when_the_time_goes_back` | 65 |
| | `clock::case_66_a_sleep_that_did_not_complete_is_pending_again_when_the_time_goes_back` | 66 |
| | `clock::case_67_wait_for_pending_completes_once_enough_sleeps_are_pending` | 67 |
| | `clock::case_68_an_arc_of_a_clock_is_a_clock` | 68 |
| | `clock::case_69_the_manual_clock_is_send_and_sync_and_its_sleeps_are_send` | 69 |
| `no_panic.rs` | `no_panic::case_73_parsing_hostile_text_returns_an_error_and_does_not_panic` | 73 |
| | `no_panic::case_74_arithmetic_and_conversions_at_the_limits_return` | 74 |
| `workspace.rs` | `workspace::case_75_the_root_manifest_lists_the_shared_dependencies` | 75 |
| | `workspace::case_76_the_root_manifest_holds_the_workspace_lints` | 76 |
| | `workspace::case_77_clippy_toml_exempts_tests_and_forbids_time_outside_the_clock` | 77 |
| | `workspace::case_78_claude_md_has_the_technical_decisions_inside_the_code_rules` | 78 |
| | `workspace::case_80_no_manifest_turns_on_the_multi_thread_runtime` | 80 |
| | `workspace::case_81_only_the_platform_crate_may_name_unsafe_code_and_target_os` | 81 |

Where a test asserts more than the row of its case says, the extra comes from the statement that the case checks:

- G5, “exactly these keywords”: the schema tests (cases 9, 18, 28, 33, 46, 53, 58) compare the whole set of keywords at the root, next to `$schema`, so a `description` or a numeric `format` at the root fails them. Inside `properties.start` and `properties.end` of `Interval` only the three keywords of `Timestamp` are checked. Design review finding 8 is still open on this; if a published schema may carry more, these tests change through a test change review.
- G5, last sentence: the same tests assert `inline_schema()`, `true` for the eight types and `false` for `Interval`.
- G3: case 17 names `StepId`; the test runs for all three name types. Case 28 also finds the entry by `&str` and writes the map back.
- N3: cases 10 to 13 assert that `FromStr` gives the same result as `new`. N4 and R4: cases 15 and 24 also read the text through `borrow()`.
- R2: case 21 also checks the entropy 942_734, which gives `k7f2`.
- T10: case 74 also converts `jiff::Timestamp::MIN`, which is an error.
- W3: case 80 also reads the dependency tables under `[target.*]` and an entry that renames Tokio with `package = "tokio"`.
- `minimum` and `maximum` of `FormatVersion` are compared as numbers, so `1` and `1.0` both pass.

How the tests were checked, since the crate does not exist yet: in a scratch workspace under `target/` (see “Scratch files”) with the root `Cargo.toml`, the `clippy.toml` and the `CLAUDE.md` block of section 3, and a throwaway implementation of the interface that I wrote from the specification. There, on the pinned toolchain 1.101.0, the 92 tests compile and pass, `cargo clippy -p pero-acceptance --all-targets -- -D warnings` passes, `cargo build --workspace` prints no line with “unused”, and `rustfmt --edition 2024 --check` passes on the real files. Sixteen deliberate defects in the throwaway implementation, one at a time, each made at least one test fail. The throwaway implementation is not part of the repository and nobody reviewed it.

## Development, iteration 1

What was done, all from `spec.md`:

- Section 3.1: the block “Technical decisions” is inserted at the end of “Code rules” in `CLAUDE.md`, copied from the specification by a script, with one empty line before and after. Nothing else in the file changed.
- Section 3.2 and 3.3: the root `Cargo.toml` ends with the text of the specification and `clippy.toml` is replaced by it, both copied by the same script. `Cargo.lock` is updated by Cargo.
- Section 7: the two dependency sections in `crates/pero-contracts/Cargo.toml`.
- Section 4 and 5: `src/lib.rs`, `format.rs`, `ids.rs`, `hash.rs`, `time.rs`, `clock.rs` and the three placeholder files. The placeholders name the tasks as the board does: `011-contracts-workflow`, `012-contracts-state`, `013-contracts-api`.
- Unit tests next to the code: 45 tests in the five base files.

Result: `scripts/check.sh` passes in the worktree. The acceptance target `contracts_foundation` passes with 92 tests, and the build prints no warning. No pull request and no push: the task is pushed once, by the publish step.

For the reviewer:

- Three private helpers that more than one base file needs live in `time.rs` as `pub(crate)`: `deserialize_text` (a value read from one string through its `FromStr`), `string_schema` and `has_shape`. `ids.rs` and `hash.rs` import them from there. Section 4 lists the files of the crate, so no extra file was added for them.
- `RunId` holds only its text, so that `Hash`, `Eq` and `Ord` agree with `str`, as `Borrow<str>` requires. `start()` parses the text again; the fallback to `UNIX_EPOCH` there cannot be reached, because the text is checked when the id is made. The same holds for the fallback in `From<Timestamp> for jiff::Timestamp`.
- `Timestamp` uses `jiff` for the calendar: `jiff::civil::DateTime::new` decides whether a date exists, and the conversion through `TimeZone::UTC` gives the milliseconds. The year check (1970 to 9998) runs after the date check, so the order is T4, T5, T6.
- `JsonSchema` is implemented by hand for every base type, `Interval` included: a derive would add the documentation comment as `description`, and G5 allows exactly the listed keywords.
- `ManualClock`: a sleep created with a deadline that is not later than `now()` is not registered at all (M6, “never counts”). `set` keeps the waker of a sleep after waking it, so a sleep that is not polled in between is woken again by a later `set`. `set` also wakes the futures of `wait_for_pending`, because going back in time can make a sleep pending again. Wakers are called after the lock is released.
- A poisoned lock in `ManualClock` is used as it is; the state stays consistent, and no `unwrap` is needed.
- No new assumption was needed, so `docs/open-questions.md` is unchanged.

Acceptance test defects: none.

## Development, iteration 2

Answers `code-review-1.md`. Only tests were added; no code outside the test module of `clock.rs` changed.

| # | Level | Resolution | Where |
| --- | --- | --- | --- |
| 1 | P2 | Closed. Three unit tests, one for each case: `every_sleep_that_is_due_is_woken` (70: three sleeps with one deadline, each polled with its own counting waker, each woken once by `advance`), `the_waker_of_the_last_poll_is_woken` (71: waker 2 is woken; the test also asserts that waker 1 is not) and `a_sleep_is_not_woken_before_its_deadline` (72: `advance` by 9 s, then `set` to one millisecond before the deadline, the waker is not woken; the test then sets the deadline and sees one wake). | `crates/pero-contracts/src/clock.rs`, test module |
| 2 to 6 | P3 | Backlog, unchanged. None is a one-line change that the specification clearly supports: 2 and 4 need a decision in the specification, 3 changes the watcher list of `wait_for_pending`, 5 needs a file that section 4 does not list, 6 is a note for 011 and 100. | - |

The three mutants of the review were applied to `clock.rs` one at a time and then reverted, each with `cargo test -p pero-contracts --lib clock`: A (keep the waker of the first poll) fails case 71, B (wake only one due sleep) fails case 70, C (wake one millisecond early) fails case 72.

Result: `scripts/check.sh` passes in the worktree, with 48 unit tests in `pero-contracts` and the 92 acceptance tests. Nothing under `tests/acceptance/` changed. No push and no pull request.

Acceptance test defects: none.

## Scratch files

- Design, iteration 2: `target/design-probe-010/` in the task worktree, 36 KB after `cargo clean` in its two packages: the workspace `ws`, the package `probe-clock` and the folder `conf` with the proposed `clippy.toml`. `target/` is ignored by git, so nothing is in the source tree. It is not a leftover: the next `cargo clean` in the worktree removes it.

- Design review 2: `target/design-review-2/` in the task worktree, 52 KB after `cargo clean` in its two packages: the workspace `ws` (two small crates and the lint tables of section 3.2), the package `probe-clock` of case 84, the folder `conf` with the proposed `clippy.toml`, and the file `k4.rs`. It is not a leftover: the next `cargo clean` in the worktree removes it.

- Acceptance tests, step 2a: `target/acceptance-probe-010/` in the task worktree, 172 KB after `cargo clean` there: the scratch workspace described under “Acceptance tests”, with a copy of the acceptance crate, the root files of section 3 and the throwaway implementation in `crates/pero-contracts/src/lib.rs`. It is not a leftover: the next `cargo clean` in the worktree removes it.

- Code review 1: `target/code-review-1/` in the task worktree, 1.1 MB after `cargo clean` of its build output: the output of `scripts/check.sh`, two scripts, the output of `cargo metadata`, and the folder `ws`, an export of the branch with one probe test file. It is not a leftover: the next `cargo clean` in the worktree removes it.

- Code review 2: `target/code-review-2/` in the task worktree, 448 KB after `cargo clean` of its build output: the output of `scripts/check.sh`, two mutant scripts with their output, the output of the comparison script of review 1, and the folder `ws`, an export of the branch at ec15911 with one probe test file. It is not a leftover: the next `cargo clean` in the worktree removes it.

## Leftovers

Paths that could not be removed without `rm`. Nothing is in the source tree.

- Design review 1: `/private/tmp/claude-502/s/192299795534/scratchpad/dr1/` in the system temp directory, about 90 KB after `cargo clean`. It holds the probe workspace `ws` (three small crates, a copy of the proposed root `Cargo.toml` and `clippy.toml`) and two copies of that `Cargo.toml`. It was used to check the claims of the specification on the pinned toolchain.
- Development, iteration 1: `/var/folders/mz/nygtq4y91z9c06h2r53k5rkr0000gp/T/check-010.log` in the system temp directory, the output of one run of `scripts/check.sh`, about 20 KB.
