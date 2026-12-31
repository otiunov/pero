# 024-contracts-attempt-log-stop: notes

## Design 1

Design pass 1, iteration 1, on the task branch at main 040a26c. Written: `spec.md`, `test-cases.md`, this file, and the section `## 024-contracts-attempt-log-stop` of `docs/open-questions.md`. No file under `crates/` or `tests/` of the worktree was changed.

### What was read

The specifications, test cases and design reviews that the task names: 019 (with its design review 1), 123, 012, 113, 151, 158, 013 and 016; the notes of 221, section 12, from the branch of 221 (`git show`, saved to the scratch folder); the concept sections “Investigation commands”, “State files”, “Process tracking”, “Logs” and “Workflow definition”; the contract sources `state/step.rs`, `api/run.rs`, `api/log.rs` and `api/codec.rs`; the stub `crates/pero-api/src/stub/runs.rs`; the stub engine `crates/pero/src/engine.rs`; and every file that names `Attempt`.

### The prototype

All of it is under `target/design1-024/` of the worktree, which git ignores.

1. `git archive HEAD` of the task branch into `ws.tar`, unpacked into `ws/`: the workspace of main 040a26c.
2. In `ws/crates/pero-contracts/src/state/step.rs`: the member of section 4.1 of the specification.
3. `cargo check --workspace --all-targets --locked --keep-going`, repeated until it passed (`check-1.out` to `check-4.out`). The compiler named fifteen sites, and each got the line `log_stop: None,`: the eight of section 11 and the seven of section 9.1 of the specification.
4. In `ws/crates/pero-api/src/stub/runs.rs`: the setter of section 4.2.
5. `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone (`case67.out`): 1 passed.
6. `cargo test --workspace --locked --no-fail-fast` (`test-1.out`): 3 576 passed, 1 failed, 0 ignored. The one failure is `contracts_state::schemas::case_45_the_schema_of_a_struct_inside_a_document_is_a_closed_object`.
7. One line in `ws/tests/acceptance/tests/contracts_state/schemas.rs`, line 3 of section 9.1; then `cargo test -p pero-acceptance --test contracts_state` (`case45.out`): 50 passed.
8. `cargo fmt --all --check` (`fmt.out`): it would change only the scratch probe. `cargo clippy --workspace --all-targets --locked -- -D warnings` (`clippy.out`): no warning.
9. `diff -ru` of `crates` and of `tests` between the worktree and `ws/` (`diff-crates.out`, `diff-tests.out`): the lines of the specification and nothing else.

**A departure from the launch rules, for the main session.** The rule says to keep the crate `pero` of a scratch copy unchanged. The copy differs from main in that crate by four added lines, `log_stop: None,`, two in `src/engine.rs` and two in `src/tests.rs`, because the workspace does not compile without them. Nothing else of the crate was touched, no `pero` binary was started by hand, and case 67 of 233 was run alone and passed after the four lines and before the run of the whole workspace.

### The probes

- `ws/tests/acceptance/tests/probe_024/main.rs`: a scratch test target of the acceptance crate of the copy, six tests, all passed (`probe-new-1.out` to `probe-new-3.out`). Every expected value of the cases of kind A is an assertion there or a text that it printed: the texts of A0, A1, A2, Y1, Y2, D0, D1, D2 and L, the readings, the errors, the schemas and the stub. It wrote its texts to `out/`.
- `probe-old/`: a small program with its own workspace and a path dependency on `crates/pero-contracts` of the worktree, so on the types of main. It wrote the schemas of main for `Attempt`, `StepState` and `RunDetail` to `out/`, against which the probe above compared the new ones, and it read the texts of the prototype with the types of main (`probe-old-2.out`):
  - `StepState::from_json` of Y1, of its line, of Y2 and of Y1 with `null`: `the step state is not valid: unknown field `log_stop`, expected one of `number`, `started_at`, `ended_at`, `exit_code`, `signal`, `reason`, `detail`, `process``;
  - of E3 and of Y1 without the member: read;
  - `serde_json::from_str::<Attempt>` of A1 and of A0 with `null`: the same error; of A0: read;
  - `decode_response::<RunShowRequest>` of D1: `ResponseError::Malformed { command: "run_show", status: 200, .. }`; of D0: read.

### Searches

- `git grep -n -E "(^|[^A-Za-z])Attempt \{" <commit> -- crates tests`, at 040a26c, at main 5d6634d and 666bd27, and on the branch of 137: 33 hits in 13 files on the three commits of main; the branch of 137 has the same hits outside `crates/pero-config/src/links.rs`.
- `git cat-file -e main:tasks/300-assembly/spec.md`, at 040a26c, 5d6634d and 666bd27: fails, so 300-assembly is not merged.
- `git diff --stat 040a26c main` over the files of sections 9.1 and 11 of the specification and the specifications of 012 and 013: none of them changed. Main changed `docs/open-questions.md` at its end (221, 155), which is why the section of this task stands after the section of 019.
- Each old text of section 8 of the specification, and each line that an edit there names, occurs once in its file (`grep -c`).

### Not run

- `scripts/check.sh` as a whole, because of its dashboard part; its Rust parts were run one by one, as listed above.
- Anything on Linux.
- The prototype on a main newer than 040a26c.

## Acceptance tests

Step 2a, on the task branch after the merge of main 666bd27 (the merge is b4bf4d2, a commit of its own). The commit that holds this section holds the tests in their final form and is the freeze; the commit before it, 15eb776, is a save from a pause and is not.

### Files added

The new target `tests/acceptance/tests/contracts_attempt_log_stop/`, eleven files. Cargo finds the target by its folder, so `tests/acceptance/Cargo.toml` did not change:

| File | Holds |
| --- | --- |
| `main.rs` | The module list and the rules of the target |
| `values.rs` | The texts of sections 4.3 and 6 of the specification and of “Values and texts” of the test cases |
| `examples.rs` | The values A0, A1, A2, E3, Y1, Y2 and the sixteen values; the one complete `Attempt` literal, in `a1` |
| `support.rs` | The helpers |
| `interface.rs` | Cases 1 and 2 |
| `writing.rs` | Cases 3 to 8 |
| `reading.rs` | Cases 9 to 22 |
| `schemas.rs` | Cases 23 to 26 |
| `old_reader.rs` | Case 27 |
| `show.rs` | Cases 28 to 32 |
| `stub.rs` | Cases 33 to 39 |

### The tests

One test per acceptance case of `test-cases.md`, 39 tests. The number in the name is the number of the case.

| Case | Test | Module |
| --- | --- | --- |
| 1 | `case_01_an_attempt_has_the_member_log_stop` | `interface` |
| 2 | `case_02_the_step_state_keeps_its_format_and_its_kind` | `interface` |
| 3 | `case_03_a_step_state_without_the_member_is_written_as_before` | `writing` |
| 4 | `case_04_the_member_is_written_last_in_an_attempt_with_a_process` | `writing` |
| 5 | `case_05_the_member_is_written_last_in_an_attempt_without_a_process` | `writing` |
| 6 | `case_06_a_step_state_with_the_member_is_written_as_the_text_of_y1` | `writing` |
| 7 | `case_07_the_one_line_form_of_y1_and_of_y2` | `writing` |
| 8 | `case_08_a_step_state_of_another_format_is_not_written` | `writing` |
| 9 | `case_09_a_step_state_from_before_the_member_reads_as_before` | `reading` |
| 10 | `case_10_a_step_state_without_the_member_reads_with_none` | `reading` |
| 11 | `case_11_null_reads_as_no_member` | `reading` |
| 12 | `case_12_the_member_reads_in_every_layout_of_the_text` | `reading` |
| 13 | `case_13_the_member_reads_wherever_it_stands_in_its_attempt` | `reading` |
| 14 | `case_14_another_value_of_the_member_is_an_error` | `reading` |
| 15 | `case_15_the_member_twice_is_invalid` | `reading` |
| 16 | `case_16_a_member_with_a_near_name_is_invalid` | `reading` |
| 17 | `case_17_the_member_beside_attempts_is_invalid` | `reading` |
| 18 | `case_18_the_format_is_read_before_the_member` | `reading` |
| 19 | `case_19_reading_returns_for_every_cut_text` | `reading` |
| 20 | `case_20_reading_returns_for_a_deep_value_of_the_member` | `reading` |
| 21 | `case_21_round_trips_both_ways` | `reading` |
| 22 | `case_22_the_type_checks_no_rule_across_members` | `reading` |
| 23 | `case_23_the_schema_of_an_attempt_has_the_property` | `schemas` |
| 24 | `case_24_the_schema_of_the_step_state_admits_what_the_reader_admits` | `schemas` |
| 25 | `case_25_the_schema_of_an_attempt_admits_what_the_reader_admits` | `schemas` |
| 26 | `case_26_the_schemas_of_the_step_state_and_of_the_answer_hold_the_attempt` | `schemas` |
| 27 | `case_27_a_strict_reader_without_the_member_refuses_a_document_that_has_it` | `old_reader` |
| 28 | `case_28_a_client_reads_the_member_and_writes_it_back` | `show` |
| 29 | `case_29_a_client_reads_an_answer_without_the_member_and_refuses_another_value` | `show` |
| 30 | `case_30_the_answer_schema_of_run_show_is_the_schema_of_the_answer` | `show` |
| 31 | `case_31_of_the_run_commands_only_the_answer_of_run_show_names_the_member` | `show` |
| 32 | `case_32_the_member_is_the_last_of_its_attempt_in_d1` | `show` |
| 33 | `case_33_the_setter_sets_the_member_of_the_attempt_and_nothing_else` | `stub` |
| 34 | `case_34_the_setter_leaves_the_log_of_the_seed_as_it_is` | `stub` |
| 35 | `case_35_equality_takes_the_member_in` | `stub` |
| 36 | `case_36_run_show_answers_with_the_member` | `stub` |
| 37 | `case_37_run_show_answers_without_the_member_as_before` | `stub` |
| 38 | `case_38_run_log_answers_the_same_with_and_without_the_member` | `stub` |
| 39 | `case_39_the_stub_checks_nothing_about_the_member` | `stub` |

The cases 40 to 59 are not acceptance cases (kinds C, U and R) and have no test here.

### Files changed

The eight lines in seven frozen files of merged tasks, exactly as section 9.1 of the specification and section 3 of design review 1 give them: `contracts_state/examples.rs` (two lines), `contracts_state/schemas.rs` (one line: the expected set of optional members of case 45 of 012 for `Attempt` gains `log_stop`), `state_runs/step_state.rs`, `state_logs/support.rs`, `state_prune/support.rs`, `ops_prune/support.rs` and `ops_wire_prune/support.rs` (one line each). `git diff origin/main -- tests/acceptance/` shows, in existing files, these eight added lines and no removed line. Every line number of the design review fitted at 666bd27. The search of section 9.4 has 33 hits in 13 files on the merged tree, and no ninth site.

### Verified

In the scratch copy `target/acc-024/ws/`: `git archive` of b4bf4d2, with a throwaway model of the change in its `crates/` (the member of section 4.1, `log_stop: None,` at the eight literal sites, the setter of section 4.2 with its import) and the acceptance tests of the worktree copied in. The model is not in the worktree's own `crates/`; `diff -ru` of the two `crates` folders shows the model and nothing else, and the crate `pero` differs by four lines `log_stop: None,`.

Every command ran with `--manifest-path` of the scratch copy and `--locked`, on macOS, with its output in a file under `target/acc-024/out/`. `diff -ru` of the `tests` folders of the worktree and of the copy was empty before the runs and after them, so the model was tested with exactly the files of this commit.

- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and before any other test of a round, three times: 1 passed.
- `cargo test -p pero-acceptance --test contracts_attempt_log_stop`: 39 passed, 0 failed, no compiler warning.
- `cargo test -p pero-acceptance --no-fail-fast`, the whole acceptance crate: 52 targets, 2 850 passed, 0 failed, 0 ignored. Among them `contracts_state` 50 (with case 45 of 012), `state_runs` 76, `state_logs` 67, `state_prune` 73, `ops_prune` 93, `ops_wire_prune` 47 and the new target 39.
- `cargo test --workspace --no-fail-fast`: 3 816 passed, 0 failed, 0 ignored. That is the 3 777 tests that design review 1 counted on main, plus the 39 of the new target.
- `cargo fmt --all --check` in the worktree: it asked for two changes of layout, in `stub.rs` and in `support.rs` of the new target; they were made by hand, and the second run exited with 0.
- `cargo clippy --workspace --all-targets --locked -- -D warnings` in the scratch copy: no warning.

### The model faults

One fault at a time in the model, then the new target and `contracts_state`, then the model put back. After the last one the two `crates` folders differed by the model only, and the new target passed again with 39 and `contracts_state` with 50.

| Fault in the model | Cases of the new target that failed | In `contracts_state` |
| --- | --- | --- |
| The member is never written (`skip_serializing`), so it is written as if it were `None` | 4, 5, 6, 7, 21, 22, 28, 36, 39 | Not run |
| The member is left out of the schema (`schemars(skip)`) | 23, 24, 25, 26, 30, 31 | Case 45 |
| `null` is read as an error | 11, 27, 29 | None |
| The member is declared first | 4, 5, 6, 7, 21, 22, 28, 36, 39 | None |
| The member is declared before `process` and not after it | 4, 6, 7, 21 | None |
| The member is written as `null` when it is absent (no `skip_serializing_if`) | 3, 4, 7, 21, 37 | Cases 4, 6 and 7 |
| Another value of the member is read as no member, not refused | 14, 29 | None |
| The setter of the stub does nothing | 33, 35, 36, 39 | Not run |
| The setter sets the member and empties the log of the seed | 34, 38 | Not run |
| The setter sets the member and clears `exit_code` | 33, 35, 36 | Not run |
| The setter sets the member and clears `detail` | **None: all 39 passed** | Not run |

What no acceptance case catches:

- **A setter that changes a member the seed does not have.** The seed of section 6 of the specification sets `ended_at` and `exit_code` only, so a setter that also clears `signal`, `reason`, `detail` or `process` passes cases 33, 35 and 36. The fault was tried with `detail` and nothing failed. Case 33 is written with the seed that the specification names; a stronger seed is a change of the specification. Section B2 of the specification holds the rule, and the code review can read the one line of the setter.
- An object in place of the text of the member, such as `{"write_failed":null}`, read as the member. The sixteen values of case 14 hold no object, as finding 1 of design review 1 asks. Not tried.
- The stub engine of the crate `pero` copying the member from the step result (K2 of the specification): a review case, 55, and no acceptance case.
- The `description` text of the member in the schema, and `#[must_use]` on the setter. Not tried.

Two things to know when reading the table:

- A fault of the reader does not fail the schema cases 24 and 25, although their names speak of the reader: as `test-cases.md` states them, they check the schema against stated documents and do not call the reader. The reader is held by the cases 11, 14 and 29, which caught both reader faults.
- The cases 1, 2, 8, 9, 10, 12, 13, 15, 16, 17, 18, 19, 20 and 32 failed for none of the faults above. No fault was tried against what they hold (a reader that takes the member twice, a near name, the member beside `attempts`, a cut text, another format), so the table says nothing about their strength. Case 32 examines a text of the specification and can fail for no fault of the code (see below).

### What did not run

- On the task branch itself, nothing: with the eight lines the acceptance crate does not compile until the developer adds the member, and `scripts/check.sh` is red until then. That is the expected state (specification, section 9.5). Every result above is from the scratch copy with the model.
- `scripts/check.sh` as a whole, also in the scratch copy: its Rust parts were run one by one, as listed, and its dashboard part was not run.
- Anything on Linux.
- No test of the new target writes `did not run`: all 39 run in the process of the test, with no file, no network and no time from the system.

### Notes on cases that the design review calls weak

Written as the specification states them, with a comment at the test:

- Case 32 examines the text D1 of the specification and no code; the cases 28, 36 and 37 hold that the code writes D1.
- Case 34 holds that the log is the same with and without the call and has two entries; it does not compare the entries. Case 38 holds them as the answer L.
- Case 27: three of its four parts read a struct of the test, `AttemptBefore`, and no product code.
- Case 39 freezes what the stub does with a seed that no daemon writes (finding 6).

Nothing in the specification was found that cannot be tested as written.

### What happened to the session

The disk of the machine filled while the target was being written; two files could not be written and no command could run. After space was freed, every file was checked and the two were written again. The person then paused the loop: the work was saved as 15eb776 and finished after the resume. The only changes to the tests between 15eb776 and the freeze are the two changes of layout that `cargo fmt` asked for.

## Development 1

Development, iteration 1, on the task branch at the freeze e91f48f (main 666bd27). No file under `tests/acceptance/` was changed.

### What was done, file by file

| File | Change |
| --- | --- |
| `crates/pero-contracts/src/state/step.rs` | The member `log_stop: Option<LogStopCause>` of `Attempt`, declared last, with the five comment lines and the attribute of section 4.1, word for word. In the unit tests: `log_stop: None,` in the literal of `state()`, a helper `given_up()` and two tests (below) |
| `crates/pero-api/src/stub/runs.rs` | `LogStopCause` in the import of `pero_contracts::state` (the import list was wrapped again by `cargo fmt`, so two lines changed); `log_stop: None,` in `AttemptSeed::new`; the setter `AttemptSeed::log_stop` of section 4.2 after `process` |
| `crates/pero-api/src/tests/stub_runs.rs` | `Attempt`, `FailureReason`, `LogStopCause` and `LogStream` in the imports; two helpers and three tests at the end of the file (below) |
| `crates/pero-state/src/file/logs/tests.rs` | One line `log_stop: None,` in `att()` |
| `crates/pero-state/src/file/prune/tests.rs` | One line |
| `crates/pero/src/engine.rs` | One line in the literal of the stub engine and one in `started()` of its unit tests. `end_attempt` is unchanged: the stub engine reads `log_stop` of no result (K2) |
| `crates/pero/src/tests.rs` | Two lines |
| `tasks/012-contracts-state/spec.md` | T1 to T5 of section 8, word for word |
| `tasks/013-contracts-api/spec.md` | T6 and T7 of section 8, word for word |

No `Cargo.toml` and no `Cargo.lock` changed, and no dependency. No stored schema exists in the repository, so none changed.

### The unit tests

In `pero-contracts`, `state::step::tests`:

- Case 48: the existing tests pass as they are with the line in `state()`.
- `an_attempt_writes_the_log_stop_last_and_reads_it_back` (case 49; W2, R3, W1): the text of an attempt with the member ends with the member after `process`, and after `detail` when it has no process; it reads back as the value; the constant `STATE` holds no `log_stop`.
- `the_log_stop_of_an_attempt_is_read_strictly` (case 50; R2, R4, R5, R6): `null` reads as `None` and changes no other member; `"capped"`, `5`, the member twice (also with `null` first) and `log_stopped` are rejected.

In `pero-api`, `tests::stub_runs`. They read the attempt of a seed as a test outside the crate does, through `RunSeed::step_states()`:

- `the_setter_of_the_log_stop_sets_the_member_after_the_other_calls` (case 51; B1, B2): a new seed has no member; after `ended_at`, `exit_code` and `line` the setter sets it, the attempt is otherwise the same value, and `log()` is the same.
- `the_setter_of_the_log_stop_changes_no_other_member_of_the_seed` (B2; the gap that the acceptance step recorded): on a seed that states `ended_at`, `exit_code`, `signal`, `reason`, `detail` and `process` and has a log of two entries, each of the eight other members is compared one by one before and after the call; on a bare seed every absent member stays absent; a seed `without_log` keeps no log and an empty log stays empty. A setter that clears or sets any of `detail`, `signal`, `reason`, `exit_code` or `process` fails it.
- `equality_of_a_seed_of_an_attempt_takes_the_log_stop_in` (case 52; B3): seeds that differ only in the call are not equal; a second call with the same cause changes nothing; the same calls in another order give an equal seed, with and without the member.

### Departures from the specification

None. One remark on K1: in `stub/runs.rs` the added name moved one name to the next line of the import, because `cargo fmt` wraps the list; that is the import that section 11 names.

Finding 2 of design review 1 (a case that runs the two `git cat-file` commands) is for the main session before the merge, by section 8 of the review; the specification asks nothing of the developer for it, and nothing was added.

### What was run

On macOS, in the worktree, output under `target/dev1-024/`. No `pero` binary was started by hand.

- `ls -d ~/.pero` at the start and at the end: does not exist, both times.
- `cargo test --locked -p pero-acceptance --test ops_wire_prune case_67`, alone and before everything else: 1 passed.
- `df -h /System/Volumes/Data` before the check: 167 GiB free.
- `scripts/check.sh` (`check.out`): exit 0, “all checks passed”; 76 lines `test result: ok.`, 3 821 tests passed, 0 failed, 0 ignored. That is the 3 816 of the acceptance step plus the five unit tests above.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0.
- `cargo test --locked -p pero-acceptance --test contracts_attempt_log_stop`, three times: 39 passed each time.
- Once each by name: `contracts_state` 50, `state_runs` 76, `state_logs` 67, `state_prune` 73, `ops_prune` 93, `ops_wire_prune` 47, `api_stub_runs` 40, `api_stub_log` 42; all passed.
- `git diff --exit-code e91f48f HEAD -- tests/acceptance/`: exit 0.

### What did not run

- Anything on Linux, apart from the lint for the Linux target.
- No seeded fault was tried against the new unit tests.

## Publish

Attempt 1. No product code and no test was changed.

- Merge: `origin/main` at `12fe303` (task 137) was merged into the branch head `92d3c37` without a conflict; the merge commit is `f826d33`. Git merged `docs/open-questions.md` by itself.
- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first: 1 passed.
- `scripts/check.sh` on macOS, in the merged tree: `all checks passed`, 77 lines `test result: ok.`, 3850 tests passed, 0 failed, 0 ignored. `contracts_attempt_log_stop`: 39 passed.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: clean.
- `cargo build --workspace --locked`: finished.
- The code that came with main (137, `crates/pero-config`) compiles with the new member of `Attempt`; nothing had to be reported.
- Freeze: `git diff --exit-code e91f48f HEAD` over the folder `contracts_attempt_log_stop/` and the seven changed files exits 0. `git diff --name-status origin/main...HEAD -- tests/acceptance/` lists exactly 18 files: 11 added in `contracts_attempt_log_stop/` and 7 changed.
- `tasks/300-assembly/spec.md` does not exist on main.
- The check of main itself, run 52947299107 for `12fe303`: completed, success.

The output files are under `target/publish-024/` of the worktree, not tracked.

## Leftovers

Under `target/publish-024/` of the worktree, from the publish step: the output files of the commands above and the body of the pull request, not tracked.

Under `target/dev1-024/` of the worktree, from development 1: the output files of the commands above, a few hundred kilobytes, not tracked. The build output of the worktree's own `target/` was left in place for the next roles.

Under `target/acc-024/` of the worktree, from the acceptance step, 45 MB, not tracked, and it goes with the worktree: `ws.tar` and `ws/` (the scratch copy with the model; its build output, 7.7 GiB, was removed with `cargo clean` at the end) and `out/` (24 output files). Nothing of the step was written outside that folder and the tracked files of its commits.

Under `target/design1-024/` of the worktree, about 42 MB after `cargo clean` in `ws/` and in `probe-old/`. Nothing of it is tracked, and it goes with the worktree:

- `ws.tar` and `ws/`, the scratch copy of the workspace with the prototype and the probe;
- `probe-old/` (`Cargo.toml`, `Cargo.lock`, `src/main.rs`);
- `out/`, the texts and the schemas that the probes wrote;
- `221-spec.md`, the specification of 221 as its branch had it;
- the output files `check-1.out` to `check-4.out`, `case67.out`, `test-1.out`, `case45.out`, `fmt.out`, `clippy.out`, `diff-crates.out`, `diff-tests.out`, `probe-old-1.out`, `probe-old-2.out`, `probe-new-1.out` to `probe-new-3.out`.

Nothing was written outside that folder and the four tracked files named at the top.
