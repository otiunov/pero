# 015-contracts-log: notes

## Design, pass 1, iteration 1

Written: `spec.md`, `test-cases.md`, and the section `## 015-contracts-log` of `docs/open-questions.md` with the assumptions A1 to A12.

The three points that the main session asked this design to settle:

| Point | Decision | In `spec.md` |
| --- | --- | --- |
| Where the code lives | A new module `pero_contracts::step_log`, in the folder `crates/pero-contracts/src/step_log/`. `src/lib.rs` gets four lines: `pub mod step_log;` and three lines of documentation | L1, sections 3 and 4 |
| Does 013 depend on this task | Yes. The answers of the log commands carry entries with their parts, as `LogEntry`, and the position as `LogPosition` | L2, section 10 |
| Which task defines a position in a log | This one: `LogPosition`, the number of bytes of the lines of output written before that point, whether or not they are still in the file; `LogMap` turns it into an offset | L3, sections 5.1, 5.4 and 5.8 |

Change that the board needs: `013-contracts-api` gets 015 in “Depends on”. 112 and 121 already depend on 015. No new task is proposed.

What goes beyond the literal board line, “the format of a step log line”, each as an assumption:

- The file has a header line with the format version (A3).
- The note that stands for a dropped middle, and the place of it in the header (A7).
- The position in a log and the arithmetic between positions and offsets (A8).
- The JSON form and the schema of an entry, because 013 carries entries in API answers (A9).
- A longest entry of 16 384 bytes of text, with a mark for the continuation of a longer line (A5).

Shared files: only `crates/pero-contracts/src/lib.rs` changes, by four added lines. `crates/pero-contracts/Cargo.toml`, the root `Cargo.toml`, `Cargo.lock` and `tests/acceptance/Cargo.toml` stay as they are; the module does not need `serde_json` outside tests. Checked in the worktrees of 011 and 012, read-only: neither branch changes `src/lib.rs`.

### How the behaviour was checked

Every statement of section 6 of the specification and every case of kind A or U in `test-cases.md` was run against a throwaway implementation of the whole interface, on the pinned toolchain, offline. `tests/cases.rs` of that package has one test per case, with the number of the case in its name: 59 tests, for the cases 1 and 3 to 60. All pass. The examples E1 to E4 and C1 to C3 in `spec.md` were compared with the constants of those tests, byte for byte, by a script; the two lines that end with a space are the lines of e6 in E3 and E4, and they are meant to.

The linter passes on the throwaway library with the lint levels of the workspace (`unwrap_used`, `expect_used`, `panic` and the others denied) and the `clippy.toml` of the repository, so the interface can be built within the code rules.

What the checks found, all recorded in the specification:

- `serde`’s derived readers accept an entry, a line and a note given as a list of the members in order, and a stream given as an object with one member (statement J6: not part of the contract).
- A documentation comment on the variants of `LogStream` changes the shape of its schema to a `oneOf` list with `const` (statement K2 allows both shapes).
- `Timestamp` does not read the second 60, and with that every line that `decode` accepts has exactly one byte form (statement R2). Checked by changing every byte of four lines and of two headers to every value: 2708 changed lines and 48 changed headers were still accepted, and each encodes back to itself.
- The schema of `LogPosition` is written in place also inside an `Option`, as `"type": ["string", "null"]` with the pattern.
- `cargo test … -- case_57_ case_58_ case_59_ case_60_` runs the tests that match any of the four filters, which is what case 61 relies on.

### Scratch files

The throwaway implementation is the package in `target/design-015/` of this worktree: `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `clippy.toml`, `src/lib.rs`, `src/experiment.rs` (an abandoned experiment that is not compiled) and the tests `tests/cases.rs`, `tests/explore.rs`, `tests/more.rs`, `tests/schemas.rs` and `tests/lists.rs`. `target/` is ignored by git, so nothing of it is in a commit. It is not a leftover that needs `rm`: `cargo clean` at the root of the worktree removes `target/` with everything in it. Its own build output was removed with `cargo clean` inside that folder.

To run it again: `cargo test --offline` in `target/design-015/`.

## Design, iteration 2

Answers `design-review-1.md` (changes requested: two P2, five P3). Changed: `spec.md`, `test-cases.md`, and `docs/open-questions.md`, which got the assumptions A13 and A14. The format, the types and the functions are as the review found them.

### The findings, one by one

| Finding | Level | What was done | Where |
| --- | --- | --- | --- |
| 1. How a log file changes over time is advice, not part of the contract | P2 | Resolved. New statement F7, next to F6, with the rules of the writer over time: the header is the first thing in the file (F7.1); a file changes only by bytes appended at its end or by a new file that takes its place as a whole, and no byte in a file is ever changed or removed (F7.2); an entry that was cut short can only be completed (F7.3); the replacement is written whole under another name and gets the name of the log by one rename, the new file keeps F6 and F5 holds between the two (F7.4); nothing but the writer changes a log, and a log is removed only as a whole file (F7.5). New statement F8 says what that gives a reader and what the reader’s own part is: one handle for one request (F8.1), only a position is carried from one version to a later one (F8.2), and what a follower gets (F8.3). The sentence for 112 now follows from F8.1. New assumption A13: a log is not a state file of the concept’s table; the rule “writes go through a temporary file and a rename” is knowingly not applied to an append, with the reason; F4, F7.1 and F7.2 stand in for “a half-written file never exists”; the drop of the middle is the one write that follows the rule. New decision L18 | `spec.md`: section 2 (L18), section 6 (F7, F8), section 7 (one sentence: E1 to E4 as versions), section 10 (the notes for 112, 121 and 230 point to the statements), section 11 (A13). `docs/open-questions.md`: A13 |
| 2. Nothing in the contract keeps a secret from being split between two entries | P2 | Resolved. New rule F6.8. Who: the writer of the file, which is the wrapper. How: it masks the output of each stream as one run of bytes, before it cuts it into lines and into entries, never one entry at a time; while the last bytes it has read may be the beginning of a secret value it puts them into no entry. Bounded memory: what it holds back is always fewer bytes than the longest secret value has. The rule names the four borders that must not let a secret through: inside an entry, the cut between two entries of a line, a line feed inside a secret value, and two reads from the command. L8 is corrected: of a line that does not end the wrapper holds one entry and, in front of the cut, what the mask holds back. New decision L19 and new assumption A14. The advice for 121 became a pointer to F6.8, with the four tests that 121 owes to it | `spec.md`: section 2 (L8, L19), section 6 (F6.8), section 10 (121; 151 to 153 and 161), section 11 (A14). `docs/open-questions.md`: A14 |
| 3. A file whose header is not written yet | P3 | Resolved, because F7.1 has to say what the first write is anyway. It cost two sentences there and one clause each in sections 5.1 and 5.9: until the line feed of the header is in the file, the file has no line feed and fewer than `MAX_HEADER_LEN` bytes, and it is a log without entries whose end is the position 0. `LogHeader::decode`, H4 and the steps of section 5.9 are unchanged: the procedure is for a file that has its header. No function is involved, so there is no test case | `spec.md`: F7.1, sections 5.1 and 5.9 (first paragraph), section 10 (112) |
| 4. The comment of `continued` is narrower than the format | P3 | Resolved, in two documentation comments: `LogLine` is “one line that the command wrote, or one part of such a line”, and `continued` says that the two entries are parts of one line of output and leaves other reasons for ending an entry early to the writer. The note for 121 names the case of a line written out early and says that F6.8 still holds then | `spec.md`: section 5.5, section 10 (121) |
| 5. `offset_of` for a note of 0 bytes | P3 | Resolved by the second of the two ways the review offers, which needs no test: for a note of 0 bytes, which `encode` refuses and no file holds, which of the two offsets `offset_of` returns for `p = a` is not part of the contract; G1 holds | `spec.md`: M2 |
| 6. Four consequences that the notes for 013, 112 and 161 leave out | P3 | Carried into section 10, from where the main session passes them on: the limit of one answer counts bytes (013, 112); a note has a position below the one the follower sent, and the position alone is no key for an entry (013; 151 to 153 and 161); how much one follower missed is exact in bytes (013); a search does not find a text across the cut between two entries (013, 112) | `spec.md`: section 10 |
| 7. The table of section 8 will be out of date | P3 | Resolved: the table and section 3 say that this task does not touch the `serde_json` line, wherever it stands, and does not move it back once 011 or 012 is merged | `spec.md`: sections 3 and 8 |

No P3 is left for the backlog. The main session asked that a P3 be resolved only where it costs a sentence and opens no new question: findings 4, 5 and 7 are a sentence or two each, finding 3 is settled inside the statement that finding 1 needs anyway, and finding 6 is notes for other tasks.

For the main session: the board change is the one of iteration 1, `013-contracts-api` gets 015 in “Depends on”. The notes to pass on are in section 10 of the specification, for 013, 112, 121, 151 to 153, 161, 230, and for the tasks that name files (110, 112, 120, 200). For 121 two of them are rules and not advice: F6.8 and F7. For 112 one is: F8.1.

### Did a type, a function or a test case change

The review expects that none does. Checked statement by statement:

- No type, no signature, no constant, no error and no behaviour of any function changed. Two documentation comments were reworded (finding 4).
- F6.8 cannot be checked through this module: it masks nothing and knows no secret value. No case; the tests belong to 121.
- F7 is about what the writer does to a file over time. No function of the module opens or changes a file. No case.
- F8.1, one handle for one request, is the reader’s part and needs a file. No case here; it is for 112.
- F8.2 and F8.3 can be checked through the public interface, with the procedure of section 5.9 run over E1 to E4 as versions of one log. So they got cases: **68 for F8.2 and 67 for F8.3, both of kind A**. Before, cases 41 to 44 checked the pieces, but no case gave the position that one version returned to a later version.
- X3 now asks that the module documentation gives the rules of F6, F7 and F8.1 in short, so that the rules are in the contracts crate and not only in this folder. **Case 62, of kind R, got one sentence** for it.
- The sentence in M2 (finding 5) takes something out of the contract, and F7.1 (finding 3) involves no function. No case.

No existing case of kind A, U or C changed, and no number moved. The file now has 68 cases: 57 of kind A, 4 of kind U, 4 of kind C and 3 of kind R.

### How the new statements were checked

A new test file of the throwaway implementation, `target/design-015/tests/iteration2.rs`, with four tests. The implementation itself, `src/lib.rs`, was not changed.

- Cases 67 and 68 as they are written in `test-cases.md`. Both pass.
- F8.2 and F8.3 on 60 logs of 4 000 entries each, written by a writer that keeps F6 and F7 and drops the middle more than 200 times in all; some drops take entries from the head, and some take the whole tail. Six followers read each log at different rates, some reads ending in a half-written entry. Every run is checked against the three points of F8.3: the position does not go back; the lines returned are exactly the lines from the position given up to the position returned that are not in the dropped part of that version; the note is returned exactly when a line is left out, and a note that comes again has larger numbers. Positions taken from earlier versions are accepted by later ones. It passes.
- One thing the simulation showed, which is within the format and for 121 to know: a drop may take the entry that was just appended, and then even a follower that reads after every entry gets a note.

All 71 tests of the package pass with `cargo test --offline` in `target/design-015/`; the 59 of `tests/cases.rs` are unchanged. The simulation takes about half a minute.

### Scratch files

Added under `target/design-015/`: `tests/iteration2.rs` and `scratch/section10.py`, a helper that replaced the notes of section 10. `target/` is ignored by git, so neither is in a commit, and `cargo clean` at the root of the worktree removes both. The build output of the package was removed again with `cargo clean` inside that folder. Nothing needs `rm`.

## Design review 2

Written: `design-review-2.md`. Verdict: approved; three P3 findings for the backlog.

### Scratch files

Added under `target/review-015/`, next to the probe of review 1: `tests/handles.rs` and `tests/masking.rs`, and an empty folder `tmp/`, in which the handle probe creates and removes its files. `target/` is ignored by git, so nothing of it is in a commit, and `cargo clean` at the root of the worktree removes all of it. The build output of `target/review-015/` and of `target/design-015/` was removed with `cargo clean` inside them.

To run the probes again: `cargo test --offline` in `target/review-015/`.

### Leftover that needs `rm`

- `/var/folders/mz/nygtq4y91z9c06h2r53k5rkr0000gp/T/pero-review-015-58845-handles-6`: a folder in the system temp directory that holds one file, `step.log`, of 10 bytes. The first run of the handle probe created it and then failed on a mistake in the probe itself, before it removed the folder. None of the commands of “Cleanup” in `CLAUDE.md` removes it, so it stays; the system clears that directory in time. The probe now works under `target/review-015/tmp/` and removes its folders also when a test fails.

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` as they stand at 9a170e3 (design approved at iteration 2). No implementation code was read: not `target/design-015/`, not `target/review-015/`.

One new test target, `contracts_step_log`, with 57 tests: one for each of the 57 cases of kind A. No other file under `tests/acceptance/` changed. `tests/acceptance/Cargo.toml` lists no targets, so Cargo finds the folder by itself and the manifest is untouched; no manifest and not `Cargo.lock` changed, and no dependency was missing.

### Files

All new, all under `tests/acceptance/tests/contracts_step_log/`:

| File | Holds |
| --- | --- |
| `main.rs` | The module list of the target |
| `support.rs` | The conventions of `test-cases.md` (`ts`, `pos`, `line`, `gap`, `P`, `N`), the examples of section 7 of the specification (e1 to e7, g3, g4, E1 to E4, C1 to C3) and `read_after`, the procedure of section 5.9. No tests |
| `skeleton.rs` | Case 1 |
| `stream.rs` | Cases 3 and 4 |
| `position.rs` | Cases 5 to 8 |
| `encode.rs` | Cases 9 to 17 |
| `decode.rs` | Cases 18 to 28 |
| `header.rs` | Cases 29 to 34 |
| `map.rs` | Cases 35 to 39 |
| `files.rs` | Cases 40 to 44, 67 and 68 |
| `json.rs` | Cases 45 to 49 |
| `schemas.rs` | Cases 50 to 54 |
| `general.rs` | Cases 55 and 56 |

### Tests

The number in a test name is the number of its case; each test covers exactly that case.

| Case | Test |
| --- | --- |
| 1 | `skeleton::case_01_the_module_exports_its_names_and_its_constants` |
| 3 | `stream::case_03_a_stream_has_one_text_everywhere` |
| 4 | `stream::case_04_json_reads_only_the_two_texts` |
| 5 | `position::case_05_a_position_holds_its_number_orders_by_it_and_prints_it` |
| 6 | `position::case_06_from_str_accepts_what_display_writes` |
| 7 | `position::case_07_from_str_rejects_every_other_text` |
| 8 | `position::case_08_json_writes_and_reads_a_string_of_digits` |
| 9 | `encode::case_09_encode_line_writes_the_line_and_one_line_feed` |
| 10 | `encode::case_10_a_continued_entry_has_a_plus_sign_after_the_marker` |
| 11 | `encode::case_11_writing_appends_and_a_header_with_three_lines_is_the_file_e1` |
| 12 | `encode::case_12_every_text_without_a_line_feed_is_written_as_it_is` |
| 13 | `encode::case_13_a_long_text_and_a_line_feed_are_refused_and_nothing_is_written` |
| 14 | `encode::case_14_the_time_is_always_written_with_milliseconds` |
| 15 | `encode::case_15_an_entry_is_encoded_as_its_line_and_a_note_with_its_two_numbers` |
| 16 | `encode::case_16_a_note_for_nothing_is_refused_and_nothing_is_written` |
| 17 | `encode::case_17_an_encode_error_prints_its_text` |
| 18 | `decode::case_18_decode_reads_lines_of_both_streams_and_notes` |
| 19 | `decode::case_19_an_entry_and_its_line_give_each_other_back` |
| 20 | `decode::case_20_the_text_of_a_line_is_kept_as_it_is` |
| 21 | `decode::case_21_a_line_longer_than_the_longest_entry_is_rejected` |
| 22 | `decode::case_22_a_line_feed_in_the_line_is_rejected_with_its_place` |
| 23 | `decode::case_23_bytes_that_are_not_utf8_are_rejected_with_the_valid_length` |
| 24 | `decode::case_24_a_wrong_prefix_is_rejected_with_its_first_29_characters` |
| 25 | `decode::case_25_decode_checks_in_the_order_of_the_specification` |
| 26 | `decode::case_26_decode_reads_a_note_with_its_two_numbers` |
| 27 | `decode::case_27_a_malformed_note_is_rejected_with_its_first_64_characters` |
| 28 | `decode::case_28_a_decode_error_prints_its_text` |
| 29 | `header::case_29_encode_writes_the_header_line` |
| 30 | `header::case_30_decode_reads_the_header_and_its_length` |
| 31 | `header::case_31_a_newer_format_is_unsupported_whatever_follows_the_version` |
| 32 | `header::case_32_everything_that_is_not_a_header_is_malformed` |
| 33 | `header::case_33_a_malformed_header_is_reported_with_its_first_line_cut_to_36_bytes` |
| 34 | `header::case_34_a_header_error_prints_its_text_and_names_its_source` |
| 35 | `map::case_35_without_a_note_the_header_length_is_the_whole_difference` |
| 36 | `map::case_36_with_a_note_the_dropped_middle_maps_to_the_note` |
| 37 | `map::case_37_the_length_of_the_note_follows_from_its_two_numbers_only` |
| 38 | `map::case_38_sums_saturate_and_differences_stop_at_zero` |
| 39 | `map::case_39_the_two_functions_undo_each_other_and_never_decrease` |
| 40 | `files::case_40_a_file_is_its_header_followed_by_its_entries` |
| 41 | `files::case_41_reading_e1_from_a_position_and_past_a_half_written_entry` |
| 42 | `files::case_42_reading_e2_and_e3_from_every_kind_of_position` |
| 43 | `files::case_43_reading_e4_and_files_that_end_or_begin_with_the_note` |
| 44 | `files::case_44_dropping_the_middle_changes_no_position` |
| 45 | `json::case_45_an_entry_is_written_with_kind_first_and_reads_back` |
| 46 | `json::case_46_reading_accepts_any_order_white_space_and_a_time_without_fraction` |
| 47 | `json::case_47_reading_rejects_what_is_missing_unknown_or_of_the_wrong_type` |
| 48 | `json::case_48_json_applies_none_of_the_checks_of_encode` |
| 49 | `json::case_49_a_line_and_a_note_on_their_own_have_no_kind` |
| 50 | `schemas::case_50_the_schema_of_a_position_is_a_string_with_a_pattern_written_in_place` |
| 51 | `schemas::case_51_the_schema_of_a_stream_allows_exactly_the_two_texts` |
| 52 | `schemas::case_52_the_schema_of_an_entry_is_one_of_a_line_and_a_note` |
| 53 | `schemas::case_53_the_schemas_of_a_line_and_of_a_note_are_closed_objects` |
| 54 | `schemas::case_54_the_types_with_a_json_form_have_a_schema` |
| 55 | `general::case_55_no_function_panics_whatever_it_is_given` |
| 56 | `general::case_56_the_types_have_the_traits_of_the_specification` |
| 67 | `files::case_67_a_follower_gets_every_line_once_and_a_note_when_lines_are_missing` |
| 68 | `files::case_68_a_position_of_an_earlier_version_is_good_in_every_later_one` |

Not acceptance tests, and not written here: cases 57 to 60 (kind U, the developer writes them next to the code), 61 and 64 to 66 (kind C, the integration tester), 2, 62 and 63 (kind R, the code reviewer).

### What the developer must add before the tests compile

Today the target fails with one kind of error only, `unresolved import pero_contracts::step_log`, once per test file. It compiles when:

- `crates/pero-contracts/src/lib.rs` has the line `pub mod step_log;` (section 3 of the specification);
- `pero_contracts::step_log` exports, under exactly these names: the constants `LOG_FORMAT`, `LINE_PREFIX_LEN`, `MAX_TEXT_LEN`, `MAX_LINE_LEN`, `MAX_HEADER_LEN`, `MAX_GAP_LEN`; the types `LogStream`, `LogPosition`, `LogPositionError`, `LogLine`, `LogGap`, `LogEntry`, `LogEncodeError`, `LogDecodeError`, `LogHeader`, `LogHeaderError`, `LogMap`; and the function `encode_line`;
- the items have the signatures, the public fields, the variants and the traits of section 5 of the specification. The tests build `LogLine`, `LogGap` and `LogHeader` as struct literals, name every variant and every field of the four error enums, call `LogStream::as_str`, `LogPosition::{START, new, get}`, `LogEntry::{encode, decode}`, `LogHeader::{encode, decode}` and `LogMap::{without_gap, with_gap, offset_of, position_of}`, and use `Display`, `FromStr`, `Default`, `Serialize`, `Deserialize` and `JsonSchema` where the “Derives” list gives them. Case 1 binds `encode_line` to the function pointer type `fn(&mut Vec<u8>, Timestamp, LogStream, bool, &str) -> Result<(), LogEncodeError>`.

Until then `cargo test --workspace` and `scripts/check.sh` are red on this branch, which is expected. The rest of the workspace loads: `cargo metadata` and `cargo fmt --all -- --check` pass, and `cargo test -p pero-acceptance --test contracts_foundation` builds and passes (92 tests).

### Choices that the cases leave to the test, and what was not added

- `read_after` (section 5.9) asserts what step 3 of the procedure promises, in every case that reads a file: the offset at which reading starts is not beyond the end of the file and is the length of the header or follows a line feed. Every file and every position of the cases keeps F6 and F3, so this adds no case; case 68 checks the same thing by its own wording.
- Case 24 checks the table against itself as well: each `start` is the first 29 characters of its line. Case 47 first reads C1 and C3 after the same round trip through a `serde_json::Value` that makes the 54 texts, so that a failure there cannot come from the way the texts are made. Cases 44 and 68 count what they looked at (how often each entry was seen; 52 calls), so that neither can pass by looking at nothing.
- Case 67, “no line of output is in two answers”: checked as “the positions of the lines of a follower, over all its answers, only grow”.
- Case 52 follows a `$ref` into `$defs` for a property, as the section “Schemas” of `test-cases.md` says, and not for the two entries of the `oneOf` list, which statement K3 gives as object schemas in place. `minimum` is compared as a number, so `0` and `0.0` both pass.
- Case 55 and the P3 finding 1 of design review 2 (no case gives `LogMap` a note of 0 bytes or 0 lines): **not covered by these tests.** Case 55 names its sizes exactly, 1, 86, `u64::MAX - 1` and `u64::MAX`, and no other case of kind A leaves a free choice of the numbers of a note that is given to `LogMap`. The test is written as the case states it. The finding stays where the review left it: the code reviewer reads `with_gap` for a note with a zero, or a test change goes through specification review.
- Nothing in the specification was too inexact to write a test from, and no question went to `docs/open-questions.md`.

### How the tests were checked

The module does not exist yet, so the tests were compiled and run against a stand-in for `step_log` that the test author wrote from the specification alone, in a scratch workspace under `target/acceptance-015/`. It is not the implementation of the task, was written without reading `target/design-015/` or `target/review-015/`, and is in no commit.

- All 57 tests pass against the stand-in, and `cargo clippy --all-targets -- -D warnings` is clean for the test target, with the `clippy.toml` and the toolchain of the repository.
- 23 deliberate faults were put into the stand-in one at a time (the length of the note off by one, `+` accepted after `gap`, unknown members accepted, version 2 answered as malformed, leading zeros accepted, a wrapping sum, the checks of `encode_line` in the other order, and others). Each made at least one test fail. Two more changes of the script `mutate.py` were no faults and no test failed for them: one changed nothing by mistake, and one took away the check of the shape of the time, after which `Timestamp` still refused the same lines.

The tests use no files, no network, no clock and no async runtime.

### Scratch files

`target/acceptance-015/` in this worktree: `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `clippy.toml`, `mutate.py`, `acceptance/` (a manifest whose test target points at `tests/acceptance/tests/contracts_step_log/main.rs`, and an empty `src/lib.rs`) and `contracts/` (a copy of `crates/pero-contracts/src` with the stand-in `src/step_log/mod.rs`). `target/` is ignored by git. The build output of the scratch workspace was removed with `cargo clean` inside it; the sources stay until `cargo clean` at the root of the worktree removes `target/`. Nothing needs `rm`.

To run it again: `cargo test --offline --test contracts_step_log` in `target/acceptance-015/`.

## Development, iteration 1

Implemented `pero_contracts::step_log` as sections 3 to 6 of the specification say, from the specification only: the throwaway packages under `target/` were not read, and `cargo clean` removed them before the work began.

### Files

| File | Holds |
| --- | --- |
| `crates/pero-contracts/src/lib.rs` | The four added lines of section 3 |
| `src/step_log/mod.rs` | The module documentation (the file format, positions, the rules of F6, F7 and F8.1 in short, the reading procedure), the six constants, the re-exports, and two private helpers: `parse_number` and `append` |
| `src/step_log/position.rs` | `LogPosition`, `LogPositionError` |
| `src/step_log/entry.rs` | `LogStream`, `LogLine`, `LogGap`, `LogEntry`, `encode_line`, `LogEncodeError`, `LogDecodeError` |
| `src/step_log/header.rs` | `LogHeader`, `LogHeaderError` |
| `src/step_log/map.rs` | `LogMap` |
| `src/step_log/tests.rs` | The unit tests |

No manifest and not `Cargo.lock` changed. Nothing under `tests/acceptance/` changed: `git diff --exit-code 5c1774f HEAD -- tests/acceptance/` is empty.

### Kind U cases and their unit tests

All in `crates/pero-contracts/src/step_log/tests.rs`, reached as `step_log::tests::<name>`:

| Case | Unit test |
| --- | --- |
| 57 | `case_57_the_map_counts_the_digits_of_a_note_as_encode_writes_them` |
| 58 | `case_58_every_beginning_of_a_line_and_of_a_header_is_read_as_what_it_is` |
| 59 | `case_59_a_changed_byte_of_the_prefix_is_reported_and_one_of_the_text_is_kept` |
| 60 | `case_60_whatever_decode_accepts_encodes_back_to_the_same_bytes` |

Case 61: `cargo test -p pero-contracts --lib -- case_57_ case_58_ case_59_ case_60_` succeeds and lists the four tests above as passed, all under `step_log`.

Unit tests beyond the listed cases: `a_map_takes_a_note_of_zero_bytes_or_zero_lines` (design review 2, finding 1), `the_constants_agree_with_what_encode_writes`, `a_number_has_one_text`, `an_error_leaves_the_output_as_it_was`, `a_newer_header_is_unsupported_whatever_follows_its_version`, `a_position_is_a_string_of_digits_in_json`.

### Design review 2, finding 1

`LogMap::with_gap` counts the digits of the two numbers by repeated division, with one digit for 0, and not with `ilog10`; no arithmetic in `map.rs` can panic. The unit test `a_map_takes_a_note_of_zero_bytes_or_zero_lines` builds maps with notes of 0 bytes and of 0 lines and calls both functions, also at the extremes of `header_len` and of the position.

### Results

- `scripts/check.sh`: ends with “all checks passed”, exit code 0. The Rust tests: 207 passed, 0 failed, among them the 57 of `contracts_step_log` and the 10 unit tests of `step_log`.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: finished without a warning, exit code 0.
- Acceptance test defects: none found.

### For the reviewer

Decisions where the specification is silent:

- `LogMap` keeps of a note its position, its `bytes` and the length of its line. So two maps whose notes differ in `lines` but have the same number of digits there are equal. M3 asks only that the time plays no part and that a map with a note differs from one without.
- For a note of 0 bytes, `offset_of` of the position of the note gives the offset of the note (the first row of M2). M2 leaves that open.
- Where `a + d` does not fit in a `u64`, the sum saturates, as M4 says for every sum, and the rows of M2 are applied to the saturated value.
- The four functions of `LogMap` are not `const`: `usize` is turned into `u64` with `u64::try_from`, which is not `const`. Section 5.8 allows `const` and does not ask for it.
- `encode_line` formats the time through `Display` of `Timestamp` into the caller's `Vec`, with no allocation of its own, through a small `fmt::Write` adapter (`append` in `mod.rs`). The adapter cannot fail and `Display` of a timestamp, a marker and a number does not fail, so the `fmt::Result` is dropped, with a comment at that place. The checks of W3 and W7 run before the first byte is appended.
- `LogHeader::decode` reports a version that is 0, has a leading zero or is above 4294967295 as `Malformed`, and a version above 1 as `Unsupported` as soon as a space or a line feed follows it (H3).
- The fields of the error enums have documentation comments of their own, taken from the comments on the variants in section 5.

### Scratch files

`target/check-015.log`, the output of `scripts/check.sh`. `target/` is ignored by git, and `cargo clean` removes it. Nothing needs `rm`.

## Code review 1

Written: `code-review-1.md`. Verdict: approved; one P3 finding for the backlog, about two sentences that the module documentation leaves out.

### Scratch files

`target/review-015/` in this worktree: `check.log`, `probe-output.txt` and the package `probe/`, which compares the module with a second decoder and runs the reading procedure of section 5.9 over files of a writer that keeps F6 and F7. `target/` is ignored by git, so nothing of it is in a commit. The build output of the probe was removed with `cargo clean` inside it; the sources go with a `cargo clean` at the root of the worktree. Nothing needs `rm`.

To run the probe again: `cargo test --offline --release` in `target/review-015/probe/`.

## Publish, attempt 1

- Merge: `git merge origin/main` (b2a704e, with the merged tasks 011 and 012) into 506bbdb was clean, merge commit 4747351. `crates/pero-contracts/src/lib.rs` holds every side's lines once: the modules `api`, `state`, `step_log` and `workflow`, and the paragraph on `step_log`.
- `scripts/check.sh` after the merge: “all checks passed”, exit code 0.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: no warning, exit code 0.
- Frozen acceptance tests: no difference from 5c1774f in `tests/acceptance/tests/contracts_step_log/`, and against main the branch adds exactly those 13 files under `tests/acceptance/`.
- No code and no test was changed in this step.

### Scratch files

`target/publish-015/` in this worktree: `check.log` and `clippy-linux.log`. `target/` is ignored by git, and `cargo clean` removes it. Nothing needs `rm`.
