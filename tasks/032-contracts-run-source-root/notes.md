# 032-contracts-run-source-root: notes

## Design, pass 1, iteration 1

Written by the designer session. Main was 40cd2fb, and the task branch stood at main.

### What was read

- The board line of the task, and the launch of the main session with its nine points.
- `/…/.worktrees/200-engine-core/tasks/200-engine-core/spec.md`, section 11.2 and the statements R5, R11, V4, V5, W1, W2; its `test-cases.md` (cases 35, 36, 37, 51, 96, 98); its `design-review-1.md` (finding 2) and `design-review-2.md` (approved, e8d493b: findings 2 and 7, section 4). Read only; nothing was changed there.
- `tasks/024-contracts-attempt-log-stop/` in full (the model: `spec.md`, `test-cases.md`, `design-review-1.md`, `notes.md`), and `tasks/019-contracts-step-log-state/spec.md` for S2.
- `tasks/012-contracts-state/spec.md` (S2, S3, S6, S15, S22, section 5.4, D1, F3, F10, F15, V7, the schema statements, E1, C1, C3), `tasks/013-contracts-api/spec.md` (V2, V4, B11), `tasks/110-state-runs/spec.md` (D3, N3, N6, N9, Q2, Q3), `tasks/151-api-runs/spec.md` (D2, section 5.7, RS1), `tasks/020-skeleton/spec.md` (D8).
- `docs/concept.md`: “Spaces and sources”, “Run folder”, “State files”, “Parameters, context and variables”, “Access to spaces”, “API and MCP”. `docs/later.md`, for compatibility only: the archive, the backup, “take over run”, run for a period, `run_after`.
- The code: `crates/pero-contracts/src/state/run.rs`, `crates/pero-state/src/store.rs`, `crates/pero/src/backend.rs`, `crates/pero-api/src/stub/runs.rs`, and the files that the search named.

### The prototype

A scratch copy of main 40cd2fb in `target/design1-032/ws` (`git archive` of main, unpacked there). Every `cargo` command ran with its working directory inside the copy, with a time limit and its output in a file of `target/design1-032/`. Nothing was built in the worktree itself or in the main checkout. `df -h /System/Volumes/Data` before each build of the whole workspace: 141, 135 and 130 GiB free.

| Step | Command | Output | Result |
| --- | --- | --- | --- |
| 1 | The member added to `RunContext`; `cargo check --workspace --all-targets --locked --keep-going` | `check-1.out` | Error E0063, `missing field source_root`, at 7 sites |
| 2 | One line at each; the same command | `check-2.out` | 12 more sites |
| 3 | One line at each; the same command | `check-3.out` | Exit 0. 19 sites in all: 9 in `crates/`, 10 under `tests/acceptance/tests/` |
| 4 | `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67`, alone and first | `case67.out` | 1 passed |
| 5 | `cargo test --workspace --locked --no-fail-fast` | `test-1.out` | 3 929 tests: 3 928 passed, 1 failed, `contracts_state::schemas::case_44_the_schema_of_a_document_is_a_closed_object_with_the_members_of_d1` |
| 6 | The line `["source_root"]` in `contracts_state/examples.rs`; `cargo test -p pero-acceptance --locked --test contracts_state` | `case44.out` | 50 passed |
| 7 | The scratch probe added (below); `cargo test --workspace --locked --no-fail-fast` | `test-2.out` | 3 935 passed, 0 failed (6 of them the probe) |
| 8 | `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings` | `fmt-3.out`, `clippy-3.out` | Exit 0 both. Earlier runs complained of the probe file only, and it was changed |
| 9 | The comment of the member in its final wording, and a seventh probe test; `cargo test --workspace --locked --no-fail-fast` | `test-3.out` | 3 936 passed, 0 failed (7 of them the probe) |
| 10 | `diff -ru` of `crates` and of `tests` between the worktree and the copy | `diff-crates.out`, `diff-tests.out` | Exactly the lines of sections 9.1 and 11 of `spec.md`, and the probe |
| 11 | More assertions in the probe (below); `cargo test -p pero-acceptance --locked --test probe_032` | `probe-4.out` to `probe-6.out` | 8 passed |
| 12 | `cargo clean` in `ws` and in `probe-old` | `clean-ws.out`, `clean-probe-old.out` | 6.0 GiB and 225 MiB removed |

The numbers of tests per target at step 5: `skeleton` 43, `contracts_state` 49 and the one failure, `state_runs` 76, `state_logs` 67, `state_prune` 73, `state_history` 62, `state_commands` 66, `ops_prune` 93, `ops_wire_prune` 47, `contracts_api` 85, `api_stub_runs` 40, `api_stub_log` 42, `contracts_attempt_log_stop` 39; unit tests of `pero-contracts` 164, `pero-api` 105, `pero-state` 151, `pero` 33.

The crate `pero` of the copy differs from main by two added lines, `source_root: None,` in `src/backend.rs` and in `src/tests.rs`.

### The scratch probe

`target/design1-032/ws/tests/acceptance/tests/probe_032/main.rs`: eight tests in which every expected value of a case of kind A is an assertion. It is scratch, not a test to copy.

- `texts`, `reading`, `schemas`, `answers`, `stub`: the cases 1 to 29.
- `store` and `store_as_the_cases_say`: the cases 30 to 33, against `pero_state::FileStore` in a temporary folder.
- `texts_of_the_documents`: reads `spec.md` and `test-cases.md` of this folder and asserts that the texts they give in full (the lines of C1, C3, X1, X2, D, the texts of X1 and of X2, the YAML, the member of X3A, the two Rust literals of section 6, the property of the schema, and X2N, X2W, X2F, X2M and X3A of the test cases) are the texts that the probe builds, and that neither file holds the raw character U+202E.

Measured there, and not contract: the messages of the reader. A number for the member gives “the run context is not valid: invalid type: integer `5`, expected a string at line 1 column 464”; a list, “invalid type: sequence, expected a string”; an object, “invalid type: map, expected a string”; the escape of a lone surrogate, “unexpected end of hex escape”; a byte that is not UTF-8, “invalid unicode code point”; the member twice, “duplicate field `source_root`”; a near name, “unknown field `sourceRoot`, expected one of `format`, …, `vars`, `source_root`”; the member in a run state, “the run state is not valid: unknown field `source_root`, expected one of `format`, `run_id`, `space`, `workflow`, `status`, `started_at`, `ended_at`, `requests`”.

Also measured, for case 29: the context of the seed is written in 481 bytes, after the nine builder functions in 500 bytes and after `rerun` in 507 bytes, each without `source_root`. The cases do not fix those lines; they are 151’s.

### The types of main

`target/design1-032/probe-old`: a scratch program with a workspace of its own that depends on `crates/pero-contracts` of the worktree by its path, which is the crate of main until development. `cargo run --offline` in that folder (`probe-old-1.out`) reads the texts that the probe wrote to `target/design1-032/out/`:

- the text and the line of X1, the text and the line of X2, the line of X3, and X2 with `null`: `ReadError::Invalid`, “the run context is not valid: unknown field `source_root`, expected one of `format`, `run_id`, `space`, `workflow`, `workflow_version`, `workflow_hash`, `trigger`, `started_by`, `started_at`, `interval`, `run_attempt`, `params`, `overridden`, `vars`”;
- the line of C3 and the text of E1 read; E1 is written back in the same 753 bytes;
- the schema of `RunContext` on main has 14 properties and 14 required members; the schema of the prototype with `source_root` set aside equals it;
- of the 19 commands, the same eight schemas name `source_root` as on the prototype.

After development that program builds against the new type and shows nothing any more.

### Searches

- `grep -rnE '(^|[^A-Za-z])RunContext \{' crates tests --include='*.rs'` at 40cd2fb: 41 hits in 21 files; none under `tests/acceptance/src/`. The same for `RunState`: 47 hits in 22 files.
- `git diff --stat 40cd2fb...<branch>` for `task/200-engine-core` (e8d493b), `task/030-contracts-reload-open-points` (04d56f5) and `task/028-platform-link-walk` (3499369, no commit of its own); for 030 also `git grep` of the search on the branch (41 hits) and its added lines (none names `RunContext`).
- `git cat-file -e main:tasks/300-assembly/spec.md` and the same on `HEAD`: both fail with status 128.
- Each old text and each line that an edit of section 8 names: counted once in `tasks/012-contracts-state/spec.md` (lines 7, 59, 308, 320 and 693).

### Alternatives that were weighed

- **The run state.** Rejected for the reasons of decision D1; the design review 2 of 200 agrees.
- **A document of its own in the run folder.** It would change no frozen line, and it is a tenth kind of state file, a store method and a layout file for one text.
- **A setter `RunSeed::source_root`.** Not forced by the compiler, asked for by no specification of `pero-api`, and invisible in every answer (decision D9).
- **A case with a struct of the test that stands for the older type,** as case 27 of 024. Left out: it tests no code of Pero (024 design review 1, finding 4). The older reader was measured with the real types of main instead.
- **A case that fixes which command schemas name `source_root`.** Left out: a task about another command may change that list. Case 27 holds to the run commands and to the two types of a run.

### What was not run

- `scripts/check.sh` as a whole, and the build of the dashboard. Its Rust parts ran on the prototype (steps 3, 8 and 9).
- Anything on Linux. Everything above is macOS.
- No `pero` binary was started by hand; the tests of the workspace start their own.
- The edits of section 8 were not applied to a copy of the specification of 012.
- No Docker.

`ls -d ~/.pero` at the start and at the end: no such folder.

### Leftovers

Scratch that `cargo clean` does not remove and that this session may not delete, all inside the git-ignored `target/` of the worktree, 48 MB together:

- `target/design1-032/ws.tar` and `target/design1-032/ws/`: the scratch copy of main with the prototype and the probe, without build output.
- `target/design1-032/probe-old/`: the scratch program, without build output.
- `target/design1-032/out/`: the texts that the probes wrote.
- `target/design1-032/*.out`: the outputs of the commands above.

They lie inside the worktree, and the main session decides on them with the worktree. Nothing was written outside `target/design1-032/`, the task folder and `docs/open-questions.md`.

## Acceptance tests

Written by the acceptance test author session (step 2a), from `spec.md` and `test-cases.md` as approved at c1b43fd. Main was 40cd2fb and `origin/main` had not moved, so nothing was merged. The implementation of the task was not read: the member is not there yet.

On the task branch the acceptance crate does not compile until development: every literal of `RunContext` in it names `source_root`, and the type has no such member yet. That is expected (section 9.5 of the specification). The tests were run against a stand-in, as “Verified” says.

### Files added

The new target `contracts_run_source_root`, twelve files in `tests/acceptance/tests/contracts_run_source_root/`, 1 761 lines. Cargo finds the target by its folder, so `tests/acceptance/Cargo.toml` is unchanged.

| File | Lines | What it holds |
| --- | --- | --- |
| `main.rs` | 43 | The description of the target and its modules |
| `values.rs` | 220 | The texts of the specification and of the test cases, byte for byte: E1, C1, the line of C3, X1, X2, the members of X3 and X3A, X2N, X2W, X2F, X2M, D, the YAML, T3, the names of the members and of the run commands |
| `examples.rs` | 131 | The values: one complete literal of `RunContext` with its fifteen members (`e1`), and X1, C3, X2, X3 built from it; the nine values and the ten texts of the cases 14 and 24 |
| `built.rs` | 37 | The texts that the cases put together from the texts above |
| `support.rs` | 276 | The helpers: reading and writing, the two errors, the schemas, the commands, a future polled once |
| `interface.rs` | 50 | Cases 1 and 2 |
| `writing.rs` | 151 | Cases 3 to 9 |
| `reading.rs` | 400 | Cases 10 to 24 |
| `schemas.rs` | 110 | Cases 25 to 27 |
| `answers.rs` | 57 | Case 28 |
| `stub.rs` | 81 | Case 29 |
| `store.rs` | 205 | Cases 30 to 33, in a temporary folder that the test makes and removes |

No file of the target holds the raw character U+202E; it is written as an escape.

### The tests

One test per case, 33 in all. None is ignored, and none writes `did not run`: every case runs wherever the workspace builds.

| Case | Test | Module |
| --- | --- | --- |
| 1 | `case_01_a_run_context_has_the_public_member_source_root` | `interface` |
| 2 | `case_02_the_format_and_the_kind_of_the_run_context_stay` | `interface` |
| 3 | `case_03_a_context_without_the_member_is_written_with_the_bytes_of_before` | `writing` |
| 4 | `case_04_the_line_and_the_text_of_c3_are_those_of_before` | `writing` |
| 5 | `case_05_the_member_of_x1_is_written_last_after_vars` | `writing` |
| 6 | `case_06_the_member_of_x2_is_written_last_after_vars` | `writing` |
| 7 | `case_07_a_text_with_control_characters_is_written_as_json_writes_a_string` | `writing` |
| 8 | `case_08_the_character_zero_is_written_as_its_escape` | `writing` |
| 9 | `case_09_to_json_refuses_another_format_also_with_the_member` | `writing` |
| 10 | `case_10_a_context_without_the_member_reads_with_none` | `reading` |
| 11 | `case_11_null_reads_as_no_member` | `reading` |
| 12 | `case_12_the_member_reads_in_every_layout_of_the_text` | `reading` |
| 13 | `case_13_the_member_reads_wherever_it_stands_and_is_written_last_again` | `reading` |
| 14 | `case_14_every_text_is_taken_as_it_is` | `reading` |
| 15 | `case_15_the_text_t3_reads_from_its_escapes_and_from_its_characters` | `reading` |
| 16 | `case_16_a_value_that_is_neither_a_string_nor_null_is_an_error` | `reading` |
| 17 | `case_17_a_string_that_is_no_text_is_an_error` | `reading` |
| 18 | `case_18_the_member_twice_is_invalid` | `reading` |
| 19 | `case_19_a_member_with_a_near_name_is_invalid` | `reading` |
| 20 | `case_20_the_member_has_one_place` | `reading` |
| 21 | `case_21_the_format_is_read_before_the_member` | `reading` |
| 22 | `case_22_reading_returns_for_every_cut_text` | `reading` |
| 23 | `case_23_reading_returns_for_a_deep_value_of_the_member` | `reading` |
| 24 | `case_24_round_trips_both_ways` | `reading` |
| 25 | `case_25_the_schema_of_the_run_context_has_the_property_and_does_not_require_it` | `schemas` |
| 26 | `case_26_the_schema_admits_for_the_member_what_the_reader_admits` | `schemas` |
| 27 | `case_27_no_other_schema_of_a_run_gains_the_name` | `schemas` |
| 28 | `case_28_the_views_and_the_answer_of_run_show_do_not_take_the_member` | `answers` |
| 29 | `case_29_the_context_of_a_seed_has_no_source_root` | `stub` |
| 30 | `case_30_the_store_writes_the_member_and_returns_it` | `store` |
| 31 | `case_31_the_store_carries_a_text_with_control_characters` | `store` |
| 32 | `case_32_a_later_store_reads_the_member_and_a_state_write_leaves_the_file` | `store` |
| 33 | `case_33_a_context_without_the_member_is_stored_with_the_bytes_of_before` | `store` |

The cases 30 to 33 state four statements of task 110 a second time, with the member; they bind `pero-state` to nothing new. Where a case gives no exact text of an error, the test compares the variant, the kind and that a source is there, and no text.

Left to the developer, the reviewers and the integration tester, because they are no acceptance tests: the command cases 34 to 42, the unit cases 43 to 45 and the reading cases 46 to 50.

### Files changed

Nine frozen files of merged tasks, with exactly the eleven lines of sections 9.1 and 11 of the specification: `git diff --stat` gives 9 files, 11 insertions and 1 deletion. Nothing else changed in any existing file under `tests/acceptance/`, and the compiler asked for no line that the specification does not list.

| File | Lines changed | What |
| --- | --- | --- |
| `tests/acceptance/tests/contracts_state/examples.rs` | 3 | Line 73, `[]` becomes `["source_root"]`: the expected set of optional members of case 44 of 012 for the run context. The line `source_root: None,` added in `e1_filled` and in `bare_context` |
| `tests/acceptance/tests/skeleton/harness.rs` | 1 | The line `source_root: None,` added |
| `tests/acceptance/tests/state_runs/support.rs` | 1 | The same |
| `tests/acceptance/tests/state_logs/support.rs` | 1 | The same |
| `tests/acceptance/tests/state_prune/support.rs` | 1 | The same |
| `tests/acceptance/tests/state_history/support.rs` | 1 | The same |
| `tests/acceptance/tests/state_commands/support.rs` | 1 | The same |
| `tests/acceptance/tests/ops_prune/support.rs` | 1 | The same |
| `tests/acceptance/tests/ops_wire_prune/support.rs` | 1 | The same |

The search of section 9.4, `grep -rnE '(^|[^A-Za-z])RunContext \{' crates tests --include='*.rs'`, in the worktree after the work: 53 hits, the 41 of the specification and 12 in the new target (one complete literal, in `examples.rs`; four literals with `..`; seven signatures). No other site.

### Verified

A scratch copy of the tracked tree at c1b43fd in `target/acc-032/ws` (`git archive` into `target/acc-032/ws.tar`, unpacked there), with the tests of the worktree copied in and a stand-in for the change: the member with the attributes of section 4.1 in `crates/pero-contracts/src/state/run.rs`, and the nine lines of section 11 in `crates/`. Every line number of section 11 fitted. Every `cargo` command ran with its working directory inside the copy, with a time limit and its output in a file of `target/acc-032/`. Nothing was built in the worktree itself or in the main checkout. `df -h /System/Volumes/Data` before the first build of the whole workspace: 124 GiB free. All on macOS.

| Step | Command | Output | Result |
| --- | --- | --- | --- |
| 1 | `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67`, alone and first | `case67.out` | 1 passed |
| 2 | `cargo test -p pero-acceptance --locked --test contracts_run_source_root` | `new-1.out` | 33 passed, 0 failed, 0 ignored, no warning |
| 3 | A scratch probe (below) | `probe-1.out` | The texts of `values.rs` are those of the documents |
| 4 | `cargo test --workspace --locked --no-fail-fast` | `ws-test-1.out` | 3 963 passed, 1 failed: the scratch probe counted 11 files of the target where there are 12. The probe was corrected |
| 5 | `cargo fmt --all -- --check` | `fmt-1.out`, `fmt-2.out` | One layout change in `reading.rs`, made by hand; then exit 0 |
| 6 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | `clippy-mac-1.out`, `clippy-mac-2.out` | One finding in `store.rs` (`cloned_ref_to_slice_refs`), corrected; then exit 0 |
| 7 | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | `clippy-linux-1.out` | Exit 0 |
| 8 | `cargo test --workspace --locked --no-fail-fast`, on the files as committed | `ws-test-2.out` | Exit 0. 95 test programs, 3 964 passed, 0 failed, 0 ignored: the 3 929 of main, the 33 of the new target and 2 of the scratch probe. Without the probe 3 962 |
| 9 | `diff -rq` of `tests` between the worktree and the copy, after the last run | | Only the folder of the scratch probe differs |
| 10 | `cargo clean` in `ws` | | 6.7 GiB removed |

The numbers of tests per target at step 8: `contracts_run_source_root` 33, `contracts_state` 50, `skeleton` 43, `state_runs` 76, `state_logs` 67, `state_prune` 73, `state_history` 62, `state_commands` 66, `ops_prune` 93, `ops_wire_prune` 47, `contracts_api` 85, `api_stub_runs` 40, `api_stub_log` 42, `contracts_attempt_log_stop` 39.

The scratch probe, `target/acc-032/ws/tests/acceptance/tests/probe_acc032/main.rs`, is no test to copy. It reads `spec.md` and `test-cases.md` of this folder and the specification of 012 and asserts that every text they give in full is the text in `values.rs`, with the lengths that the documents state, and that no file of the target holds the raw character U+202E.

### The model faults

Seeded in the scratch copy only, never in a file of the worktree. 32 faults; the tests of the new target catch 30, and 2 survive. Each run was `cargo test -p pero-acceptance --locked --no-fail-fast` with the new target and one target of a merged task beside it; with every switch off the new target passes its 33 tests again (`fault-final-base.out`).

Faults of the member itself, chosen at run time by a scratch file `fault032.rs` next to the stand-in:

| Fault | Failed cases of the new target |
| --- | --- |
| An absent member is written as `null` | 3, 4, 24, 29, 33 (and the cases 4, 6, 7 of 012) |
| The empty text is not written | 14 |
| The member is never written | 5, 6, 7, 8, 13, 14, 24, 30, 31, 32 |
| A final slash is dropped on writing | 14 |
| U+202E is dropped on writing | 7, 24, 31 |
| **The text is written in lower case** | **None: survives** |
| Any value is read as a text | 16 |
| A value that is no string reads as no member | 16 |
| A number reads as its text | 16 |
| A list of one string reads as that string | 16 |
| The text is trimmed on reading | 14 |
| The empty text reads as no member | 14 |
| The text `null` reads as no member | 14 |
| A relative text is an error | 14 |
| A text of more than 4 096 bytes is an error | 14 |
| A control character is an error | 14, 15, 24, 31 |
| A final slash is dropped on reading | 14 |
| `null` is an error | 11 |

Faults of the declaration, each an edit of the stand-in:

| Fault | Failed cases of the new target |
| --- | --- |
| The member is declared before `vars` | 5, 6, 7, 8, 13, 24, 30, 31, 32 |
| The member is declared first | 5, 6, 7, 8, 13, 24, 30, 31, 32 |
| `rename = "sourceRoot"` | 5 to 8, 11 to 15, 19, 22, 24, 25, 26, 30, 31, 32 (and case 44 of 012) |
| `alias = "sourceRoot"` | 19 |
| `deny_unknown_fields` taken from `RunContext` | 19, 25, 26 (and the cases 16 and 44 of 012) |
| `schemars(skip)` | 25, 26, 27 (and case 44 of 012) |
| The schema of a plain string, without `null` | 26 |
| The schema of any value | 26 |
| The schema requires the member | 26 |

Faults outside the type:

| Fault | Failed cases of the new target |
| --- | --- |
| `RunSeed::new` of the stub of `pero-api` gives the context a source root | 29 (and the cases 1, 3, 4 of `api_stub_runs`) |
| **The stub backend of the crate `pero` gives the context a source root** | **None: survives.** The target `skeleton` passes too, with its 43 tests |
| The store writes the context without the member | 30, 31, 32 |
| The store returns the context without the member | 30, 31, 32 |
| A write of the run state rewrites `context.json` without the member | 32 |

The two survivors:

- **Lower case on writing.** No text of the specification holds an upper-case letter, so nothing tells a writer that folds the case from one that does not. An eleventh text in case 14 would catch it; that is a change of the test cases and goes through specification review. No text was invented here.
- **The stub backend.** No acceptance case reads what the daemon’s stub backend writes into the context; it is the reading case 47 (K2), left to the reviewers.

Not tried: `source_root` as a member of `RunState` (the cases 20 and 27 are written for it; the compiler would ask for a line at every literal of `RunState`, and the search for those has 47 hits); an answer of the API that carries the member; a change of the format version.

Single cover, said plainly: nineteen of the faults are caught by one case alone, most of them by case 14, case 16 or case 26.

### What did not run

- Nothing on the task branch itself: the acceptance crate does not compile there until the developer adds the member.
- `scripts/check.sh` as a whole, and the build of the dashboard. Its Rust parts ran on the scratch copy (steps 5 to 8).
- No test on Linux; only the lint for the Linux target (step 7).
- No Docker. No `pero` binary was started by hand; the tests of the workspace start their own.
- The cases 34 to 50, which are no acceptance tests.

`ls -d ~/.pero` at the start and at the end: no such folder.

### Leftovers of the acceptance step

Scratch that `cargo clean` does not remove and that this session may not delete, all inside the git-ignored `target/` of the worktree, 48 MB together:

- `target/acc-032/ws.tar` and `target/acc-032/ws/`: the scratch copy with the stand-in, the scratch probe and the fault switches (`crates/pero-contracts/src/state/fault032.rs`, and the function `acc032_fault` in `crates/pero-state/src/file.rs`), without build output. The stand-in there is no model for the developer: it carries the switches.
- `target/acc-032/*.out`, `target/acc-032/faults-read.txt` and `target/acc-032/faults-compile.txt`: the outputs of the commands above.

Nothing was written outside `target/acc-032/`, `tests/acceptance/` and this file.

## Development 1

Development, iteration 1, by the developer session, which is the contracts owner session of this task. The branch stood at 386978b, the frozen acceptance tests, on main 40cd2fb. Everything ran in the task worktree, on macOS; the outputs are in `target/dev1-032/`.

### What was done

- `crates/pero-contracts/src/state/run.rs`: the member `source_root: Option<String>` of `RunContext`, declared last, with the comment and the attribute of section 4.1 of the specification, word for word. The line `source_root: None,` in the literal of `context()` of the unit tests. Three unit tests.
- The eight other lines of section 11, each `source_root: None,` directly after the `vars` line of its literal, with its indentation: `crates/pero-api/src/stub/runs.rs` and `crates/pero/src/backend.rs` (product code), `crates/pero-api/src/tests.rs`, `crates/pero-state/src/file/tests.rs`, `crates/pero-state/src/file/history/tests.rs`, `crates/pero-state/src/file/logs/tests.rs`, `crates/pero-state/src/file/prune/tests.rs` and `crates/pero/src/tests.rs`.
- `tasks/012-contracts-state/spec.md`: T1 to T5 of section 8, with the old and the new texts as the specification gives them.
- No manifest, no lock file, no file under `tests/acceptance/` and no other file changed.

No departure from the specification.

### The unit cases

| Case | Test in `run.rs` |
| --- | --- |
| 43 | The unit tests of main pass unchanged with the line in `context()`: 164 before, 167 with the three below |
| 44 | `a_context_writes_the_source_root_last_and_reads_it_back`; it also holds that a context without the member is written without the name and reads back |
| 45 | `a_context_reads_null_as_no_source_root_and_refuses_other_values_and_names` |
| Survivor 1 | `a_context_keeps_the_letter_case_of_the_source_root` |

### The two survivors of the model faults

1. **The text written in lower case.** Closed by the unit test `a_context_keeps_the_letter_case_of_the_source_root` in `pero-contracts`: a text with upper-case letters in ASCII and outside it (`/Users/Alice/Src/Portal-EXPORT/` and the letters U+00C4, U+00DF, U+03A9) is written unchanged by `serde_json::to_string` and by `to_json`, and both read back as the same text. The fault itself was not seeded: the member has no code of its own that could fold a text.
2. **The stub backend of the crate `pero` writes a source root.** No new test was needed: the unit test `a_run_is_recorded_before_the_answer_and_before_its_task_runs` of `crates/pero/src/tests.rs` (case 77 of 020) compares the bytes of `context.json` with `to_json` of the context of `at_creation`, which has `source_root: None` by the forced line. Checked once: with `source_root: Some(space_dir.clone())` in `backend.rs`, `cargo test -p pero` gave 32 passed and 1 failed, that test (`fault-stub.out`). The line was put back to `None` before anything else ran, and the committed file has the forced line only.

### The command cases

| Case | Command | Result |
| --- | --- | --- |
| 34 | `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first (`case67.out`) | 1 passed, 0 failed, 46 filtered out |
| 35 | `cargo test -p pero-acceptance --test contracts_run_source_root`, and with `-- --list` (`new.out`, `new-list.out`) | 33 passed, 0 failed, 0 ignored. The list has 33 tests, `case_01_…` to `case_33_…` |
| 36 | The target `contracts_state`, as a part of the check (`check-2.out`) | 50 passed, 0 failed, with `schemas::case_44_the_schema_of_a_document_is_a_closed_object_with_the_members_of_d1 ... ok`. The case has no clause for the number of main; 50 is the number of main 40cd2fb |
| 37 | The eleven targets, as a part of the check and not one by one | 0 failed in each: `skeleton` 43, `state_runs` 76, `state_logs` 67, `state_prune` 73, `state_history` 62, `state_commands` 66, `ops_prune` 93, `ops_wire_prune` 47, `contracts_api` 85, `api_stub_runs` 40, `api_stub_log` 42. Also `contracts_attempt_log_stop` 39 |
| 38 | `scripts/check.sh` (`check-2.out`) | Exit status 0, “all checks passed”. 3 965 tests passed, 0 failed, 0 ignored: the 3 962 of the acceptance step and the three new unit tests. Unit tests: `pero-contracts` 167, `pero-api` 105, `pero-state` 151, `pero` 33 |
| 39 | The search of section 9.4 (`search.out`) | 53 hits: 12 in the new target and the 41 of section 9.4. Outside the new target, the nineteen complete literals each have the line `source_root: None,` directly after their `vars` line; the two literals with `..` are in `state_runs/creating.rs` and `contracts_state/strictness.rs` |
| 40 | `git diff --stat main...HEAD -- '*.toml' Cargo.lock` | No output |
| 41 | `git diff --stat main...HEAD -- tests/acceptance` | The twelve files of the new folder and the nine files of section 9.1: 21 files, 1 772 insertions, 1 deletion, which are the 1 761 lines of the new target, ten added lines and one changed line |
| 42 | `git cat-file -e main:tasks/300-assembly/spec.md`, and the same on `HEAD` | Both fail with status 128 |

The first run of the check (`check-1.out`) stopped at the formatting of two of the new unit tests; `cargo fmt --all` changed `run.rs` only, and the second run is the one above.

Also run:

- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` (`clippy-linux.out`): exit 0.
- `git diff --exit-code 386978b HEAD -- tests/acceptance/` after the commit: exit 0.

### What was not run

- Nothing on Linux but the lint for the Linux target. No Docker.
- The cases 36 and 37 as commands of their own: their targets ran inside `scripts/check.sh`.
- The reading cases 46 to 50, which are the code reviewer’s.
- No `pero` binary was started by hand; the tests of the workspace start their own.
- The lower-case fault was not seeded (above).

`df -h /System/Volumes/Data` at the start: 99 GiB free. `ls -d ~/.pero` at the start and at the end: no such folder.

### Leftovers of development 1

Inside the git-ignored `target/` of the worktree, which this session may not delete: `target/dev1-032/`, nine output files, 444 KB. The build output in `target/` is that of the check. Nothing was written into `target/acc-032/`, `target/design1-032/` or `target/dr1-032/`, and nothing outside the worktree.

## Publish

Publish, attempt 1, by a developer session with that one job. No code and no test was changed. The branch stood at 175975a (integration 1, approved) on main 40cd2fb; `origin/main` was dcafbb5, three tasks further (005, 034 and 139). Everything ran in the task worktree, on macOS; the outputs are in `target/publish-032/`.

| Step | Command | Output | Result |
| --- | --- | --- | --- |
| 1 | `ls -d ~/.pero`; `df -h /System/Volumes/Data` | | No such folder; 63 GiB free |
| 2 | `git fetch origin`, then `git merge origin/main` | | Clean, the merge commit 1ea50ee; `docs/open-questions.md` merged by itself. 40 files of main came in |
| 3 | `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first | `case67.out` | 1 passed, 0 failed, 46 filtered out |
| 4 | `scripts/check.sh`, whole, once | `check.out` | Exit 0, “all checks passed”. 80 test result lines: 3 989 passed, 0 failed, 0 ignored. The target `contracts_run_source_root` ran. No test was rerun |
| 5 | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | `clippy-linux.out` | Exit 0 |
| 6 | The one line of `design-review-1.md`, “Leftovers”, that named the scratch folder by its absolute path on the machine of the loop now names it as `target/dr1-032/` in the task worktree; commit aa1dc19 | | The task folder holds no other such path. In the difference to main, the only lines left with a path of that form are the made-up test value `/Users/Alice/Src/Portal-EXPORT/` of the unit test in `crates/pero-contracts/src/state/run.rs` and its mention in this file |
| 7 | `git diff --exit-code 386978b HEAD --` with the folder `tests/acceptance/tests/contracts_run_source_root/` and the nine changed frozen files | | Exit 0 |
| 8 | `git diff --name-status origin/main...HEAD -- tests/acceptance/` | | 21 files: the 12 added and the 9 changed that “Acceptance tests” lists, and no other |

Not run in this step: anything on Linux but the lint of step 5 (integration 1 ran the tests in a container); no Docker; no GitHub workflow was started by hand.

This section is the last commit before the one push. The pull request and the result of the check on GitHub are in the report of the session, not here: nothing is committed after the push.

### Leftovers of the publish

Inside the git-ignored `target/` of the worktree: `target/publish-032/` (three output files and the text of the pull request) and the build output of the check.
