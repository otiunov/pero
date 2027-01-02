# 303-daemon-run-queries: notes

## Design, iteration 1

Written on main at 57ee0d5, on macOS. The result is `spec.md` and `test-cases.md` of this folder and the section `303-daemon-run-queries` of `docs/open-questions.md`.

### The design in short

- The code is one new module of the crate `pero-api`, `pero_api::queries`, with one public type, `RunQueries<S, N, Z>`, which implements `pero_contracts::api::Handle` for `RunListRequest`, `RunShowRequest` and `RunLogRequest` over a state store, an authenticator and an authorizer (specification, D1, D2 and section 4). `pero-api` gets the dependency `pero-state`; nothing else in the workspace changes.
- 303 owns the three queries, their access check and everything that table 12.1 of 151 sends to “300” about them. The four changing commands are 304's, the wiring is 300's, a run through a socket with a real wrapper is 301's. The texts for those three rows are in section 13 of the specification, for the design reviewer to confirm.
- No split, no contracts task, no change of a frozen acceptance file, no new package.
- Eight assumptions, A1 to A8; A1 (the crate) and A6 (the records of the daemon's log) are for the person.
- 66 cases: 57 acceptance, 3 unit, 5 code review, 1 integration.

### What was read

The task line and the notes that the main session left in `target/main-session/`; `docs/concept.md` (the build plan and the investigation commands); the specifications of 151 (D17, A12, table 12.1), 158 (with its code review 1), 021 (section 12), 110, 112, 113 (section 12), 114, 123 (CV8), 013 (B1 to B20), 140 (section 14), 150 and 152 as far as they name 300 or 303; the code of the seam in `pero-contracts`, of the stub and the server in `pero-api`, of the interfaces and errors in `pero-state`, and of `pero-access`; the support files of the acceptance targets `state_logs`, `state_history`, `api_stub_log` and `apply_versions`.

### What was run

Everything below ran in a scratch copy of the tree under `target/design1-303/tree/`, made with `git checkout-index`, with its own build folder, offline, on macOS. No tracked file was edited for it, and the build folder was cleared with `cargo clean` after each use.

- The prototype module compiled; `cargo clippy -p pero-api --lib --offline -- -D warnings` passed.
- `Cargo.lock` of the copy differs from the tracked one by one added line, `"pero-state",` in the dependency list of `pero-api`.
- Probe 1 (`cargo test -p pero-api --test proto --offline`): the stub and the value compared over 29 715 requests outside a runtime and 1 122 on a local runtime; three logs followed to their ends on both sides. All passed.
- Probe 2 (`cargo test -p pero-api --test proto2 --offline`): the scripted store, the scripted authenticator, the recording authorizer and the listener; the file-store states and the scripted samples that section 16 of the specification lists. All passed, and the values that `test-cases.md` states were read from its output. The first build of this probe failed to compile by two mistakes of the probe itself (a missing import and a move out of a reference), which were corrected in the scratch file.

Not run: `scripts/check.sh`, the acceptance crate, anything on Linux, the `pero` binary, Docker.

### Checks of the session

- `ls -d ~/.pero` at the start and at the end: the folder does not exist.
- Free disk before each build: above 130 GB.
- No command was refused by the permission check.

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` as approved by design review 1, after the task branch was updated with main (the merge commit 9645203, main at bffecbd). No code of the task exists, and none was read. The designer's prototype under `target/design1-303/` was not read.

### Files

New, all in `tests/acceptance/tests/daemon_run_queries/`: `main.rs`, `support.rs`, `general.rs`, `caller.rs`, `list.rs`, `show.rs`, `log.rs`, `twin.rs`, `records.rs`, `runtime.rs`.

Changed: none. No existing file under `tests/acceptance/` changed and `tests/acceptance/Cargo.toml` has no new line: `cargo metadata` names the target `daemon_run_queries` once, found by its folder. The target takes no support file of another target: no `#[path]`, no `include!`, no copy. Of the library of the acceptance crate it uses `pero_acceptance::tree` alone.

The target cannot build on the branch until `pero_api::queries::RunQueries` and the dependency of `pero-api` on `pero-state` exist.

### The tests by case

66 test functions for the 57 acceptance cases.

| Case | Module | Test functions |
| --- | --- | --- |
| 1 | `general` | `case_1_the_surface` |
| 2 | `general` | `case_2_nothing_is_written_and_nothing_is_created` |
| 3 | `general` | `case_3_nothing_is_kept` |
| 4 | `general` | `case_4_only_six_methods_of_the_store` |
| 5 | `general` | `case_5_ready_at_the_first_poll_outside_a_runtime` |
| 6 | `caller` | `case_6_validate_comes_first` |
| 7 | `caller` | `case_7_a_user_id_without_a_user` |
| 8 | `caller` | `case_8_a_space_that_the_caller_does_not_see` |
| 9 | `caller` | `case_9_every_level_may_read` |
| 10 | `caller` | `case_10_a_forbidden_of_the_authorizer_is_passed_on` |
| 11 | `caller` | `case_11_a_lookup_that_fails_is_logged` (a), `case_11_a_lookup_that_fails_is_logged_with_its_cause_on_a_runtime` (b) |
| 12 | `caller` | `case_12_one_admit_with_the_arguments_of_the_request` |
| 13 | `list` | `case_13_the_query` |
| 14 | `list` | `case_14_one_call_also_for_no_space` |
| 15 | `list` | `case_15_the_page_is_sent_as_it_is` |
| 16 | `list` | `case_16_the_spaces_of_the_caller` |
| 17 | `list` | `case_17_a_walk` |
| 18 | `list` | `case_18_the_filters` |
| 19 | `list` | `case_19_a_run_that_cannot_be_listed_is_left_out_and_logged` |
| 20 | `list` | `case_20_the_count_and_the_first_of_the_unlisted` |
| 21 | `list` | `case_21_entries_that_are_no_part_of_the_layout` |
| 22 | `list` | `case_22_a_cut_page_and_the_order_of_the_three_records` (a to c), `case_22_a_cut_page_over_files` (d) |
| 23 | `list` | `case_23_the_list_cannot_be_read` (the first two rows and the file store), `case_23_the_list_cannot_be_read_on_a_runtime` (the row of the worker) |
| 24 | `list` | `case_24_a_healthy_page_writes_no_record` |
| 25 | `show` | `case_25_the_view_of_a_run` |
| 26 | `show` | `case_26_no_such_run` |
| 27 | `show` | `case_27_the_reads_in_order` |
| 28 | `show` | `case_28_a_run_that_is_removed_while_it_is_read` |
| 29 | `show` | `case_29_a_run_that_is_there_and_cannot_be_read` |
| 30 | `show` | `case_30_the_same_over_files` |
| 31 | `show` | `case_31_the_first_read_fails` |
| 32 | `show` | `case_32_the_second_read_fails` |
| 33 | `show` | `case_33_a_run_that_is_not_finished_and_a_view_without_any_step_state` |
| 34 | `log` | `case_34_the_request_as_it_came_one_call_the_answer_unchanged` |
| 35 | `log` | `case_35_the_end_of_a_log_a_search_and_the_attempts` |
| 36 | `log` | `case_36_following_a_log` |
| 37 | `log` | `case_37_what_is_not_found_and_what_is_invalid` |
| 38 | `log` | `case_38_the_same_over_files` |
| 39 | `log` | `case_39_a_log_that_cannot_be_read` (a, six rows), `case_39_a_log_that_cannot_be_read_on_a_runtime` (a, the row of the worker), `case_39_a_log_that_cannot_be_read_over_files` (b) |
| 40 | `log` | `case_40_a_cut_read_that_goes_on_from_a_position_is_sent` |
| 41 | `log` | `case_41_a_cut_read_from_the_end` |
| 42 | `log` | `case_42_the_largest_number` |
| 43 | `log` | `case_43_an_answer_that_does_not_go_on` |
| 44 | `log` | `case_44_an_attempt_that_a_signal_ended` |
| 45 | `log` | `case_45_one_attempt_number_twice` |
| 46 | `log` | `case_46_damaged_lines` |
| 47 | `log` | `case_47_the_search_text_is_in_no_record_and_no_message` (21 rows), `case_47_the_search_text_is_in_no_record_and_no_message_on_a_runtime` (the row of the worker), `case_47_the_search_text_is_in_no_message_over_files` |
| 48 | `log` | `case_48_the_limits_the_size_of_the_json_and_the_text_of_a_line` |
| 49 | `twin` | `case_49_the_lists_are_alike` |
| 50 | `twin` | `case_50_the_views_are_alike` |
| 51 | `twin` | `case_51_the_logs_are_alike` |
| 52 | `twin` | `case_52_two_walks_are_alike` |
| 53 | `records` | `case_53_the_order_of_the_records_of_one_read` |
| 54 | `records` | `case_54_an_everyday_answer_writes_no_record` |
| 55 | `records` | `case_55_the_form_of_a_message_with_the_longest_names` |
| 56 | `records` | `case_56_the_codes`, `case_56_the_codes_on_a_runtime` (the errors that hold a `JoinError`) |
| 57 | `runtime` | `case_57_on_a_runtime_over_both_scenes` (a), `case_57_on_a_runtime_the_stub_and_the_value_answer_alike` (b) |

Cases 58 to 66 are not acceptance cases and have no test here.

### How the tests were checked

The interface does not exist, so the tests ran against a stand-in of the author's own, written from the specification alone as `crates/pero-api/src/queries.rs` of an exported copy of the tree under `target/acc-303/tree/`, with its own build folder, offline. The stand-in is not committed and is not meant for the developer.

macOS (aarch64, rustc 1.101.0), in the scratch tree:

- The premise, `cargo test -p pero-acceptance --test ops_wire_prune case_67 --offline --locked`, alone and first: passed.
- `cargo test -p pero-acceptance --test daemon_run_queries --offline --locked`: the first run failed 10 of 66 by two mistakes of the tests (below); after them five runs passed, 66 of 66 each, one of them with `-- --test-threads=1`.
- `cargo clippy -p pero-acceptance --all-targets --offline --locked -- -D warnings`: clean. `cargo fmt -p pero-acceptance --check` in the worktree: clean.
- The neighbours, unchanged, with the stand-in in the tree: `access` 56, `api_stub_log` 42, `api_stub_runs` 40, `state_history` 62, `state_logs` 67, all passed.

Linux (one container, `ubuntu:26.04`, kernel 7.0.12, aarch64, 12 processors, rustc 1.101.0, an ordinary user, the scratch tree read-only, offline and locked): the premise passed; the new target passed three times, 66 of 66 each, and a fourth time with `-- --test-threads=1`. One container run was enough. The fourth run is more than was asked.

The time of the target (design review 1, P3-13), debug build, the test program alone: 0.73 to 0.75 seconds on macOS and 1.29 seconds on one thread; 0.39 to 0.40 seconds on Linux and 0.64 seconds on one thread. The three grids of cases 49 to 51 and case 57 (b) make 2 × (29 715 + 1 122) calls in that time. No grid needs thinning.

The two mistakes of the first run:

- `checked` refused M8, which begins with a number. See “Beyond the case texts”, item 1.
- A helper that takes some rows of a table dropped the scripted stores of the other rows with their staged results, and the net of 2.5 (every queue is empty at the end) fired. The rows that a case does not take are now thrown away explicitly.

### The fault matrix

Faults were seeded in the stand-in one at a time, through an environment variable, and the whole target ran under each: 101 faults, one gross and 100 narrow. The matrix is the scratch file `target/acc-303/fault-matrix.md`.

- The gross fault (every command answers `internal`) fails 65 of the 66 tests; the one that passes, case 1, fails under a fault of `Debug`.
- 97 faults are caught. Every one of the 66 tests fails under at least one narrow fault.
- The access faults are all caught: a command that does not admit the caller (one fault for each command); a caller of another space that is let through (one for each command); a list without a space that takes every space of the store; a view that reads the store before it admits the caller; `forbidden` in the place of `not_found` for a space that is not visible; and `run_log` telling a caller without access that a run does not exist (case 8).
- One fault is equivalent: a list of one space that uses the whole scope and the space. By the contract of `Authorizer::check` the scope for a named space holds exactly that space.
- Three faults survive. None is carried by a case, so no assertion was added. They are rules for a unit test of the developer or for the code review:
  1. L1: a `limit` above 500 that is sent to the store as it came and not as `effective_limit()`. No case has a limit above 500.
  2. R5.6: the entries of a log answer sorted by their positions. The staged answer of case 34 (b), `[e4@131, e1@140]`, is out of the order of time and in the order of positions, so a sort by time is caught and a sort by position is not.
  3. R5.3 before R5.4: the third row of case 42 (`after: 5`, `[] next 18446744073709551615 more`) does not break R5.4, so the tests cannot tell which check comes first. A unit test needs an answer that breaks both, for example an entry at the largest number with a `next` below `after`.
- Not seedable: in case 27 the two staged run states are equal, so the tests cannot tell whether the view is built from the first or from the second (S2).

### The choices for the inexact places

Design review 1, P3-8, and what else the texts leave open:

- 2.1, damage: the one byte `{` is written over the file.
- Case 11 (a): the list of the three commands is the list of the space `team`.
- Case 15 (e): `foreign.first` is set, to `/staged/runs/team/portal-export/notes.txt`.
- Case 25: the `log_stop` of the attempt is `WriteFailed`. The step that reuses a run has the status `success`, as the case says (P3-7 is left for the next change).
- Case 41: the staged answers have `next` 45 times the number of their entries and `more` false.
- Case 42: the staged answers have the attempt number 1.
- Case 47, over `LOGS`: the state is that of case 38 (`LOGS` and its two step states), because the rows of case 38 give their codes only there.
- `TWIN`: the running run has the workflow version 3, is started by the schedule and its lines are `out`; the lines of attempt 2 of the finished runs are at the start of the run.
- Case 51: the order of the grid is the nesting of the case's list: run, step, attempt, `after`, `search`, `limit`, `max_bytes`. Case 57 (b) takes every seventh request from the first on: 804 requests, and 312 + 6 + 804 = 1 122, the number of the designer's probe.
- Case 55: M7 and M8 with the attempt 4294967295; M10 with the attempt 7 of case 41.
- Case 57 (a): the walk of case 17 is made over both scenes, where `r(0)` is `running`; the expected summaries are those of that state. The oracle comparison of case 35 is made too. “No record” of those cases is not asserted again.
- Case 54: the codes alone are asserted inside the one `heard`; the messages are those of the named cases.

### Beyond the case texts

Every assertion or wait of the target that goes beyond what a case or section 2 of the test cases says. Item 1 differs from the letter of 2.7 and needs a ruling; items 2 to 8 add to the texts.

1. **`checked` accepts a digit as the first character of a message.** 2.7 says “the message starts with a lower-case letter”. M8 of section 6 of the specification is `<after> is not a position of the log of …` and begins with a decimal number, and cases 37, 38, 47 and 55 state that message whole; case 54 meets it too. A `checked` by the letter fails every value that follows section 6. The helper asserts: the first character is a lower-case letter or an ASCII digit. It rests on G7 (“starts in lower case”: no upper-case letter begins a message) and on M8. This is weaker than the letter of 2.7.
2. **The listener writes a record of its own.** Each `heard` begins with one `trace` record with a target of the test, looks for it in what the listener kept, and fails the case when it is not there. That record is never counted as a record of a case. It rests on 2.6 (“no record” means at every level) and on 11.5 of the specification: it proves that the listener hears the lowest level.
3. **The calls of a scripted read, in cases that name none.** In every row over a `Script` of cases 39 (a), 40, 42, 43, 46 (a) to (c), 47 and 53 the test asserts that the calls are exactly one `ReadLog` whose request equals the request of the caller, followed by the calls that the row names. Case 39 says only that `run_state` is not called, and the others name no calls. It rests on R1 and R6, and on 2.5: one read is staged, every queue is empty at the end, and a call without a staged result fails the test.
4. **The answer of a scripted list, in cases that name only records or calls.** Case 14 (every row: the answer is the page without runs that was staged), cases 20, 21 (a), 22 (b) and 22 (c) (the answer is the `answer` of the staged page). It rests on L3.
5. **Case 38, the request after the table.** `LOAD` without an attempt, after the last `put_step`, is asserted to write no record. The case says “no record in any row”, and this request stands below the table. It rests on W10.
6. **Case 52, two guards of the walk.** A walk fails when it has 64 answers and has not ended (the longest log of the scene is six answers long), and an error answer inside a walk fails the case. The case names neither. They rest on R5.6 and on the rule that a test never waits: a walk that does not end would not return.
7. **Case 55, the codes.** Beside each of its seven messages the test asserts the code of the answer as the row of section 6 has it (M1, M4, M5 and M7 `not_found`, M8 `invalid`, M2 and M10 `internal`). The case names the messages alone. It rests on section 6.
8. **Assertions about the fixtures themselves.** The number of rows of a table (cases 8, 37, 39, 41, 47, 49 to 51, 54 and the fifteen runs of `TWIN`), the 35 bytes of a line of case 48, the version 41 of the context of case 27, the literal texts of M2 in case 29 and of M9 in case 39 against the helpers that build them, and the code `bad_request` of `validate()` in case 6. They hold what the case texts state about their own data, and no fault of the value can reach them.

Waits: none. No test sleeps, polls, reads a clock or sets a timer. The tests on a runtime await `handle` and, when a scene is built, the calls of the store.

### Specification against brief

- **The watchdog.** The brief of the step asks that a case which waits for a blocking thread does so under the watchdog of the harness. Section 1 of the test cases says that no test reads a clock or sleeps, and that a case on a runtime awaits `handle`. The test cases won: case 57 awaits the file store on a local runtime without `pero_acceptance::within`. The consequence: a value or a store that never answers on a runtime makes those tests hang and not fail. Wrapping the two functions of case 57 in `within` would be a test change.
- **2.7 against M8**: inside the approved documents; item 1 above.
- **The premise in the worktree.** The brief asks for `ops_wire_prune case_67` before the first run of the acceptance crate on the worktree. The acceptance crate was never run there: only `cargo fmt` and `cargo metadata` were, because the new target cannot build before development. The premise ran in the scratch tree, on macOS and on Linux.
- **The manifest**: brief and test cases agree, and `cargo metadata` confirms it: no line.
- Nothing else differs. Nothing was added to `docs/open-questions.md`: the step met no question that the concept leaves open.

### Checks of the session

- `ls -d ~/.pero` at the start and at the end: the folder does not exist. In the container the home of the user had none either.
- Free disk before the builds and before the container: above 130 GB.
- No command was refused by the permission check.
- The scratch build folder on macOS and the build folder `u303a` in the volume of the container were cleared with `cargo clean`.

## Development 1

Development, iteration 1, on the task branch at 1bc4cd4 (main bffecbd; `git fetch` showed no newer main, so nothing was merged). The designer's prototype, the reviewer's scratch and everything below `target/acc-303/` were not read.

### What was built

- `crates/pero-api/src/queries.rs` (480 lines, new): the module `pero_api::queries` with the one public type `RunQueries<S, N, Z>`, its `new`, `Clone` and `Debug` without bounds, and the three `impl Handle<…>` blocks with exactly the bounds of section 4. Each command calls `validate`, then `pero_access::admit` once, then the store (G6, C1). The private parts: the error `Unread` of the reads of a view (D14), the function `view_parts` (S2), `log_page` (L4), `checked_read` (R5), and the texts of sections 6 and 7.
- `crates/pero-api/src/lib.rs`: the line `pub mod queries;` and one sentence in the documentation of the crate.
- `crates/pero-api/Cargo.toml`: the one line `pero-state = { workspace = true }`.
- `Cargo.lock`: the one line `"pero-state",` in the dependency list of `pero-api`.
- `crates/pero-api/src/tests.rs`: the one line `mod queries;`. `crates/pero-api/src/tests/queries.rs` (635 lines, new): the unit tests.

Nothing else changed: no file of `stub`, `server`, `cli`, `client` or `mcp`, no other crate, nothing under `tests/acceptance/`, nothing in `docs/`.

### Departures from the specification

None in behaviour or in the surface. Three things a reviewer should know:

- Four private helpers of the module (`chain`, `at`, `cut_page`, `damaged_lines`) are `pub(crate)`, because the unit tests of case 60 live in `src/tests/queries.rs` and not inside the module. The module still exports one name from the crate (case 62).
- The module has 480 lines, where section 12 expected about 350. The difference is documentation comments and the match of R2 that names every variant.
- The unit tests assert records with the shared listener `captured` of `src/tests.rs`, which hears `debug` and above. No unit test asserts "no record" (specification, 11.5): those cases are the acceptance target's.

### The minor findings of design review 1, where they are a matter for the code

- P3-6 (W12): the module builds no record from a value of a parameter, of a variable or of a log. A record holds the members of the address, numbers of the store's answer, a path that the store named (`foreign.first`), and the chain of an error. What a chain of the store quotes is the store's.
- G7, R8: no message is built from a `path` member or from the text of an error of the store, and the search text is in no message and no record. Messages use the members of the request and the numbers `attempt` and `after`.
- P3-14: M8 is written to the letter of section 6 and begins with the position.
- R2 (case 61): the match on `ReadLogError` names every variant and has no arm for the rest.
- The other findings (P3-1 to P3-5, P3-7 to P3-13, P3-15 to P3-19 as case texts) ask nothing of the code.

### The unit tests

In `crates/pero-api/src/tests/queries.rs`, nine tests, over a scripted store of the file:

| Test | Case or rule |
| --- | --- |
| `the_module_names_no_file_no_runtime_and_no_writing_method_of_the_store` | case 58 (G3, G4, D1) |
| `no_client_and_no_file_of_the_stub_names_the_module_or_the_store` | case 59 (D1) |
| `a_chain_is_the_error_and_every_cause_in_turn` | case 60: the chain with no source, one and two |
| `the_texts_of_an_address_of_a_cut_page_and_of_damaged_lines` | case 60: `AT`, W5 without `next`, W8 without `first` |
| `a_limit_above_the_largest_asks_the_store_for_the_largest` | L1 (ruling, P3-16): the limits 501 and 4294967295 ask the store for 500 |
| `the_entries_of_a_log_answer_are_never_sorted` | R5.6 (ruling, P3-17): `[@140, @131]` is sent as it came, without and with `after` |
| `the_largest_number_is_checked_before_progress` | R5.3 before R5.4 (ruling, P3-18): `after: 5`, an entry at the largest number, `next` 4: W7 with the words of R5.3 |
| `an_answer_that_only_goes_back_has_the_words_of_progress` | R5.4 alone, the counterpart of the test above |
| `the_view_of_a_run_has_the_run_state_of_the_first_read` | S4 (ruling, P3-19): `running` first, `success` second, the view is of the first |

### The runs

macOS (aarch64, rustc 1.101.0), in the worktree, every command with a time limit, the output below `target/dev1-303/`:

- The premise, `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked`, alone and first: 1 passed.
- `cargo test -p pero-api --lib --locked`: 152 passed.
- `cargo test -p pero-acceptance --test daemon_run_queries --locked`: 66 of 66, four times, the first run included; one of them with `-- --test-threads=1`. The test program took 0.83 to 0.99 seconds, 1.38 on one thread. Nothing hung.
- The frozen neighbours: `api_stub_runs` 40, `api_stub_log` 42, `state_history` 62, `state_logs` 67, `access` 56, `cli` 54, `cli_run_changes` 43, all passed.
- `scripts/check.sh` on the committed code: exit 0, "all checks passed".

Linux (one container, `ubuntu:26.04`, kernel 7.0.12, aarch64, 12 processors, rustc 1.101.0, the user id 1001, the source read-only, locked and offline, the build folder `u303d` of the volume `pero-linux-target-137`):

- The premise: 1 passed. `cargo clippy --workspace --all-targets --locked -- -D warnings`: clean. `cargo test -p pero-api --lib`: 152 passed. `daemon_run_queries`: 66 of 66, three times, 0.42 seconds each.
- `cargo clean` removed the build folder.

The freeze: `git diff --exit-code c5c72f1 HEAD -- tests/acceptance/tests/daemon_run_queries` is empty, and no other file under `tests/acceptance/` changed.

### Questions about a frozen test

None. Every test passed at the first run against the specification as written.

### Checks of the session

- `ls -d ~/.pero` at the start and at the end: the folder does not exist; the home of the user in the container had none either.
- Free disk: 126 GB before the builds, 113 GB before the container.
- No command was refused by the permission check.

## Development 2

Development, iteration 2, after code review 1 (`code-review-1.md`, changes requested). No finding was on the product code, and `crates/pero-api/src/queries.rs` is unchanged. The one file changed is `crates/pero-api/src/tests/queries.rs`, by nine tests and their helpers. The frozen acceptance tests, `spec.md` and `test-cases.md` are untouched. The reviewer's scratch under `target/cr1-303/` was not read. The branch was merged with main at e30dee5 (211-scheduler-limits) before the final runs; the merge was clean.

### What closes which finding

New doubles of the test file: `Counting`, an authenticator that records every call, and `Turns`, an authorizer that gives staged answers in turn, records the space of every call and fails the test on a call that nothing is staged for. The scripted store fails the test on a call that nothing is staged for, so "the store is not called" is held by staging the reads of the first call alone.

| Finding | Fault of the review | The test that fails with it |
| --- | --- | --- |
| P1-1 | 174, `run_show` | `p1_1_run_show_checks_the_caller_again_at_every_call` |
| P1-1 | 174, `run_log` | `p1_1_run_log_checks_the_caller_again_at_every_call` |
| P1-1 | 175 | `p1_1_run_list_of_a_space_checks_the_caller_again_at_every_call` |
| P1-1 | 177 | `p1_1_run_list_without_a_space_takes_the_spaces_of_each_call` |
| P2-1 | 119 | `p2_1_a_log_answer_above_its_limit_is_sent_as_it_is` |
| P2-1 | 172 | `p2_1_two_entries_at_one_position_are_sent_as_they_are` |
| P2-1 | 170 | `p2_1_a_page_above_its_limit_is_sent_as_it_is` |
| P2-1 | 183 | `p2_1_a_named_space_is_the_scope_whatever_the_authorizer_answers` |

The three tests of a named space (show, log, list of `team`) have an authorizer that admits the first call and answers `NotVisible` for the second, by the same caller for the same space: the second answer is `not_found` with `no space team is visible to the caller`, both interfaces were asked once for each call, and the store was asked for the first call alone. The list without a space gets three scopes in turn (`team` and `ops`, `ops`, none), and the three queries have the spaces of their own call.

The P3 findings:

- P3-1, closed: the search of case 58 now reads `src/queries.rs` and every `.rs` file below `src/queries/`, both when both are there (`module_source`). It reads more than the words of the case and never less.
- P3-2, closed by a test of its own, so that the list of case 58 stays that of its case text: `p3_2_the_module_names_nothing_that_keeps_a_value_between_two_calls` refuses `static`, `thread_local!`, `Cell` (and so `RefCell`), `Mutex`, `RwLock`, `OnceLock`, `LazyLock` and `Atomic` in the module.
- P3-3, left: it asks for a change of four case texts, which is the designer's.
- P3-4, left as the review accepts it: the four helpers stay `pub(crate)`; no other module names them. Moving them to a private module is for the task that first needs them elsewhere (the note for 304 in the review).

No product behaviour changed for any finding.

### The seeded faults

Seeded by the developer in a scratch copy of the committed tree (`target/dev2-303/tree`, exported with `git checkout-index`, its own build folder, `--locked --offline`), never in the worktree. The scratch module holds the faults behind one environment variable, and what a faulty value remembers is in a scratch file outside the module, so that the two searches of the source pass in the scratch copy. Run: `cargo test -p pero-api --lib`, once without a fault and once with each.

| Fault | Result | The tests that fail |
| --- | --- | --- |
| none | 161 passed | |
| gross: no caller is admitted, every command answers `internal` | 148 passed, 13 failed | the thirteen tests of the file that call the value |
| 174 | 159 passed, 2 failed | the two `p1_1` tests of `run_show` and `run_log` |
| 175 | 160 passed, 1 failed | `p1_1_run_list_of_a_space_…` |
| 177 | 160 passed, 1 failed | `p1_1_run_list_without_a_space_…` |
| 119 | 160 passed, 1 failed | `p2_1_a_log_answer_above_its_limit_…` |
| 172 | 160 passed, 1 failed | `p2_1_two_entries_at_one_position_…` |
| 170 | 160 passed, 1 failed | `p2_1_a_page_above_its_limit_…` |
| 183 | 160 passed, 1 failed | `p2_1_a_named_space_is_the_scope_…` |

The seeds are the developer's reading of the one sentence that the review gives for each fault; they are not the reviewer's seeds, which were not read.

### The runs, on the merged tree

macOS, in the worktree, output below `target/dev2-303/`:

- The premise, `ops_wire_prune case_67`, alone and first: 1 passed.
- `cargo test -p pero-api --lib --locked`: 161 passed (152 and the nine new tests).
- `cargo test -p pero-acceptance --test daemon_run_queries --locked`: 66 of 66, once.
- `scripts/check.sh`, whole, on the committed tests and the merged tree: exit 0, "all checks passed".
- The freeze command is empty.

### What was not verified

- Nothing ran on Linux in this iteration: the change is test code without anything that differs by system, and GitHub's check will run it.
- The seven neighbour targets were not run alone; they ran inside `scripts/check.sh`.
- The new tests were not run against the reviewer's own seeds.
- The first sentences of the test file still describe the tests of development 1 alone; the new tests carry their finding in their names and comments.

### Slips of the developer

- In both iterations several logs were searched with `grep` or `tail` where the rule asks for the Read tool.

### Checks of the session

- `ls -d ~/.pero` at the start and at the end: the folder does not exist.
- Free disk: 107 GB before the whole check.
- No command was refused by the permission check.

## Development 3

Development, iteration 3, after code review 2 (`code-review-2.md`, changes requested, on the tests only). The one code file changed is `crates/pero-api/src/tests/queries.rs`: no test was added, the module still has eighteen and the crate 161. `crates/pero-api/src/queries.rs`, the frozen acceptance tests, `spec.md` and `test-cases.md` are untouched. The reviewer's scratch under `target/cr1-303/` and `target/cr2-303/` was not read. Main did not move (e30dee5), so nothing was merged.

### What closes which finding

- P1-2, the three edits the review names. In the three tests of a named space the authorizer now answers three times: admitted, `NotVisible`, admitted again, and the third call must be answered from the store (the view with another status, the log, a page of three runs), with both interfaces asked once more. The first admission is above reader in two of them: administrator in `run_show`, member in `run_log`; the list of a space keeps reader. The list without a space has a fourth call whose scope is wider again (`team` and `ops`, `ops`, none, `team`), so a space that an earlier answer did not hold must be in the query.
- P2-2, five rows in the existing tests: a log answer of 1001 entries for a request without a limit, from the end and from a position; three entries for `max_bytes: 1`; an entry below `after` beside one at it; a page of 501 runs for a request without a limit; a page that holds one run twice.
- P3-5 and P3-6, closed where a row was cheap: an answer above its limit with `more`, one from a cut read with `after`, one of a search; a page above its limit without a space and with a workflow; the named space as the scope for three more answers of the authorizer, each without and with a workflow.
- P3-7, left: a value kept in a channel, or in another module of the crate, is outside what a search of the source of the module can name. Seed 260 below shows it: the scratch module holds a channel and both searches pass. The tests of behaviour are what holds the rule.
- P3-8, closed: the head comment of the test file names the tests of all three iterations, and the count in "Development 2" above is corrected from eleven to nine.

### The seeded faults

Seeded by the developer in a scratch copy of the committed tree at a580b01 (`target/dev3-303/tree`, exported with `git checkout-index`, its own build folder, `--locked --offline`), never in the worktree. The faults are behind one environment variable; what a faulty value remembers is in a scratch file outside the module, but for 260, whose channel is a field of the value itself. Run: `cargo test -p pero-api --lib queries` (the eighteen tests of the module), once without a fault and once with each.

| Fault | As seeded | The tests that fail |
| --- | --- | --- |
| none | | none, 18 passed |
| gross | no caller is admitted | thirteen, the tests that call the value |
| 200 | a refusal is remembered by the value, for the command, the caller and the space | the three `p1_1` tests of a named space (show, log, list of a space) |
| 204 | the same, remembered by the thread | the same three |
| 260 | the same, remembered in a channel that the value holds | the same three |
| 211 | a list without a space leaves out a space that an earlier answer did not hold | `p1_1_run_list_without_a_space_takes_the_spaces_of_each_call` |
| 215 | from the third call for a named space on, the outcome of the call before | the same three `p1_1` tests, and `p2_1_a_named_space_is_the_scope_…` |
| 216 | a caller admitted above reader is not checked again | `p1_1_run_show_…` and `p1_1_run_log_…` |
| 221 | the entries cut to 1000 | `p2_1_a_log_answer_above_its_limit_is_sent_as_it_is` |
| 225 | the entries counted again against `max_bytes` | the same |
| 232 | with `after`, the entries below it dropped | `p2_1_two_entries_at_one_position_are_sent_as_they_are` |
| 240 | the runs cut to 500 | `p2_1_a_page_above_its_limit_is_sent_as_it_is` |
| 244 | a run that is there twice sent once | the same |
| 220, 226, 227, 233 (P3-5) | the entries cut to 200 without a limit; to the limit with `more`, on a cut read, on a search | `p2_1_a_log_answer_above_its_limit_…` |
| 241, 243, 249 (P3-5) | the runs cut to 50 without a limit; to the limit without a space, with a workflow | `p2_1_a_page_above_its_limit_…` |
| 252, 254, 255, 256 (P3-6) | the scope of a named space taken from the first or the last space of the answer, or only where the answer holds it | `p2_1_a_named_space_is_the_scope_…` |

Every one of the eleven blocking seeds and of the eleven minor ones fails at least one test; each was its own run.

### The runs

macOS, in the worktree, on the committed tests, output below `target/dev3-303/`:

- The premise, `ops_wire_prune case_67`, alone and first: 1 passed.
- `cargo test -p pero-api --lib --locked`: 161 passed.
- `cargo test -p pero-acceptance --test daemon_run_queries --locked`: 66 of 66, once.
- `scripts/check.sh`, whole: exit 0, "all checks passed".
- The freeze command is empty.

### What was not verified

- The seeds are the developer's reading of the sentences of the review, not the reviewer's seeds. Where several seeds fail one test, only the name of the test was read, not the row at which it failed.
- Nothing ran on Linux in this iteration; the change is test code without anything that differs by system.
- The neighbour targets ran only inside `scripts/check.sh`, and the target of the task ran once.

### Slips of the developer

- None known in this iteration; the logs were read with the Read tool.

### Checks of the session

- `ls -d ~/.pero` at the start and at the end: the folder does not exist.
- Free disk: 98 GB before the whole check.
- No command was refused by the permission check.

## Publish

Attempt 1, after code review 3 (approved) and integration 1 (approved), on the head `8ea8286`.

- `git fetch origin`: `origin/main` is `e30dee5` and is an ancestor of the head, so nothing was merged and no cargo command was run. The last whole check on this head is the one of integration 1, green on macOS and in a Linux container.
- The tree was clean, the branch 16 commits ahead of `origin/main`.
- The freeze: `git diff --exit-code c5c72f1 HEAD -- tests/acceptance/tests/daemon_run_queries` is empty.
- `git diff --name-only origin/main HEAD -- tests/acceptance` lists only the ten files of `tests/acceptance/tests/daemon_run_queries/`: `caller.rs`, `general.rs`, `list.rs`, `log.rs`, `main.rs`, `records.rs`, `runtime.rs`, `show.rs`, `support.rs`, `twin.rs`.
- The diff against `origin/main` was written to `target/publish-303/diff-main.patch` and its added lines were searched. No added line holds a path below a home folder of a user, in either of the two forms searched for. The at sign is in 61 added lines, and none is an address or an account name: 59 are log positions written as `e1@0` in the test cases, the reviews, the notes and the tests, one is the binding `error @ (…)` in `crates/pero-api/src/queries.rs`, and one is the pattern of the macro `items!` in the tests.
- `ls -d ~/.pero` at the start: the folder does not exist.
- No command was refused by the permission check.

## Leftovers

Of the publish step, all below `target/publish-303/`, which git ignores: `diff-main.patch` and `pr-body.txt`.

Of development 3, all below `target/dev3-303/`, which git ignores: the exported tree `tree/` with the scratch module and `crates/pero-api/src/fault.rs`, and the logs `lib-queries-0.log`, `premise.log`, `lib.log`, `target-1.log`, `check.log`, `f-none.log`, `f-gross.log` and the twenty-two `f-<number>.log`. The scratch build folder `target/dev3-303/build` was cleared with `cargo clean`.

Of development 2, all below `target/dev2-303/`, which git ignores: the exported tree `tree/` with the scratch module and `crates/pero-api/src/fault.rs`, and the logs `premise.log`, `lib-1.log`, `acc-1.log`, `check-1.log`, `f-none.log`, `f-gross.log` and the seven `f-<number>.log`. The scratch build folder `target/dev2-303/build` was cleared with `cargo clean`.

Of development 1, all below `target/dev1-303/`, which git ignores: the script `linux.sh` and the logs `premise.log`, `lib-1.log`, `acc-1.log` to `acc-3.log`, `acc-4-one-thread.log`, the seven `n-*.log`, `check-1.log` and `linux-1.log`. The build folder `u303d` of the Docker volume is gone.

Of the acceptance tests step, all below `target/acc-303/`, which git ignores:

- `target/acc-303/tree/`: the exported copy of the tree with the stand-in (`crates/pero-api/src/queries.rs`, the three changed lines in `crates/pero-api/Cargo.toml`, `crates/pero-api/src/lib.rs` and `Cargo.lock`) and a copy of the test folder.
- `target/acc-303/faults/`: the output of the fault runs.
- `target/acc-303/linux/`: the two scripts of the container and `out/run.log`.
- `target/acc-303/fault-matrix.md`, `target/acc-303/metadata.json` and the logs `premise.log`, `build-1.log`, `run-1.log` to `run-4.log`, `run-5-one-thread.log`, `run-6.log`, `clippy-1.log`, `clippy-2.log`, `standin-clippy-1.log`, `neighbours-1.log`.
- In the Docker volume `pero-linux-target-137`: the empty folder `u303a`.

Of the design step. What only `rm` could remove, all below `target/`, which git ignores:

- `target/design1-303/tree/`: the exported copy of the tree with the prototype files (`crates/pero-api/src/queries.rs`, `crates/pero-api/tests/proto.rs`, `crates/pero-api/tests/proto2.rs`, and the three changed lines in `crates/pero-api/Cargo.toml`, `crates/pero-api/src/lib.rs` and `Cargo.lock`).
- `target/design1-303/proto-1.log`, `target/design1-303/proto-2.log`, `target/design1-303/proto-3.log`, `target/design1-303/proto-clippy.log`: the output of the prototype runs.

The build folder of the prototype, `target/design1-303/build/`, is gone: `cargo clean` removed it.
