# 030-contracts-reload-open-points: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, this file, and the section `## 030-contracts-reload-open-points` at the end of `docs/open-questions.md`. No file under `crates/` or `tests/` of the worktree was changed.

The branch point is main 12fe303. While the design ran, 024 was merged (main 3499369). The branch was not updated, as the main session asked. `git diff --stat HEAD main` over every path that the design names printed nothing: the folders of 016, 023, 155 and 131, the two acceptance folders, `crates/pero-contracts/src/api` and `crates/pero-api/src/stub`. So every line number of the specification holds on main 3499369. No amendment touches the specification of 013, which 024 changed.

### What was measured

All of it in a scratch copy of the worktree, `target/design1-030/ws`, on macOS. The crate `pero` of the copy was never changed (`diff -rq` against the worktree printed nothing), and the guard case `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67` passed there before the first change and again before the run of the whole workspace.

1. **The type change alone.** `cargo check --workspace --all-targets --locked --keep-going` fails at seven lines of `crates/`: `crates/pero-contracts/src/api/workflow_daemon_tests.rs` 57 and 558, and `crates/pero-api/src/stub/reload.rs` 84, 248, 279, 295 and 313.
2. **With those seven lines** it fails at 22 places, all in two acceptance targets: `api_stub_reload/expect.rs` (185, and 267 twice) and `contracts_api_workflows_daemon` (`daemon.rs` 191, 219, 266, 366, 374, 386, 398; `long_lists.rs` 117 to 120, 127, 151, 156, 165, 169, 184; `skeleton.rs` 236; `support.rs` 199).
3. **With the 23 lines that the compiler asks for**, `api_stub_reload` passes with 83 tests, and `contracts_api_workflows_daemon` has 62 passed and 2 failed: case 139 (`forms.rs`) and case 158 (`schemas.rs`). With the three lines of those two files, 64 pass.
4. `cargo test -p pero-contracts -p pero-api --locked --no-fail-fast`: 162 and 102 unit tests pass.
5. `cargo fmt --all --check` accepts the frozen lines and the source lines as the specification gives them; `cargo clippy --workspace --all-targets --locked -- -D warnings` ends with 0.
6. `cargo test --workspace --locked --no-fail-fast`: 77 test programs, 3 817 tests, none failed, none ignored (the count holds the eleven tests that the probe had then).
7. **The probe** `target/design1-030/ws/tests/acceptance/tests/probe_030/main.rs` holds the expected values of the cases 1 to 18 and of the unit case 20 as assertions: 13 tests, all passed on the final text of `daemon.rs` (`probe-2.log`). It printed the generated schemas: `required` of `ReloadedFile` is `space`, `outcome`, `findings`, and the property `file` has the type `["string","null"]`.
8. **Faults in `DaemonReloadResponse::new`.** Eight wrong versions of the function, one at a time, through a switch that was removed afterwards (a copy is `daemon-with-faults.rs.txt`). Each made the probe fail: entries without a file last (the order case, `Ex28`, the long list); a sort that is not stable (the long list alone); the workflow as a third key (the order case, the long list); the files compared as paths (the order case alone); the file before the space (the order case, `Ex28`); longer files first (the order case alone); no sort and the space as the only key (all three).
9. **The numbers of the commands of kind C**: `git diff --no-index --numstat` between the worktree and the copy gave 19 and 9 for `daemon.rs`, 13 and 9 for `mod.rs`, 5 and 5 for `stub/reload.rs`, and for the frozen files 13 and 7, 2 and 2, 15 and 12, 1 and 1, 1 and 1, 1 and 1, 2 and 2 (`numstat.txt`). No new line of the two contract files is longer than 93 columns, and no line of them is longer than 100.
10. **The old texts.** `check_old_texts.py` reads the specification and looks for every text that it quotes as “Old” in the file that it names: 16 texts, all found character for character (`old-texts.out`). The old texts that stand inside a sentence (`AM15`, `AM20`, `AM23`, `AM26` to `AM29`) were looked up with `grep`.
11. **The model of the rules.** `model.py` is B38 to B41 with the amendments, one small Python file with the cases as a table. It ran 19 cases of 016 and 023 as a check of itself (174, 175, 177, 178, 183, 188, 190, 191, 195, 196, 198, 205, 208, 211, 213, 214, 215, 216, 220) and the new cases 222 and 224 to 240, each in both orders of reading, with the second reload of case 241 after every reload, and with the check that folders and workflows agree after an answer without a `rejected` entry: no failure (`model-R2.out`). Under the rule “remove whenever no file names the workflow” the cases 228, 229, 234 and 236 fail (`model-R1.out`); under “keep only while an unreadable path exists” the cases 228, 234 and 236 fail (`model-note9.out`).
12. **The search for sites**: `git grep -nE "ReloadedFile \{" -- crates tests` has 18 hits in 7 files at 12fe303 and at main 3499369.

### What was not run

- `scripts/check.sh`, and any build or test in the worktree itself.
- Anything on Linux.
- The kind B cases against a backend: no backend of the reload exists but the stub of 155, which refuses the states of the cases 224 to 236. They were run against the model only. The model is not the 20 000 random folders of the review of 023: it runs the listed cases.
- The check of the dashboard project (`bun run check`): nothing of it is touched.

### A mistake of this session

The first command of the session that built something, `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67`, was started without a `cd` into the scratch copy, so it compiled and ran in the main checkout, `/Users/otiun/Projects/20k_experiment/pero`. It ran one test, which passed, started no `pero` binary by hand, and changed no tracked file: `git status --short` of the main checkout printed nothing afterwards. It left build output in the `target` folder of the main checkout. Every later command began with `cd` into the scratch copy or the worktree.

`ls -d ~/.pero` at the start and at the end of the session: the folder does not exist.

### Leftovers

- `target/design1-030/` in the task worktree, 25 MB after `cargo clean` in its copy `ws`: the copy of the sources with the prototype (`ws/`), the probe, `model.py`, `check_old_texts.py`, the logs and the two diffs of the frozen files. Git ignores it. It goes with the worktree.
- `/Users/otiun/Projects/20k_experiment/pero/target`, 1.1 GB: build output in the main checkout, from the mistake above or older. Not removed: the main checkout is not this session’s to change, and it is not known whether the folder was there before. `cargo clean` in the main checkout removes it.

## Acceptance tests

Step 2a, on the task branch after the merge of main 40cd2fb (the merge is 02a916a, a commit of its own, without a conflict). The commit that holds this section holds the tests and is the freeze.

**The acceptance crate does not compile on this branch until development.** The new target and 23 of the changed frozen lines ask for `file: Option<String>`, which `crates/pero-contracts` of the branch does not have yet (specification, section 10.5). Nothing under `crates/` of the worktree was changed in this step.

### Files added

The new target `tests/acceptance/tests/contracts_reload_open_points/`, seven files, 851 lines. Cargo finds the target by its folder, as it finds its neighbours, so `tests/acceptance/Cargo.toml` and `Cargo.lock` did not change.

| File | Lines | Holds |
| --- | --- | --- |
| `main.rs` | 35 | The module list and the rules of the target |
| `values.rs` | 68 | `T1`, `T1N`, `T2`, `T3`, `T4` of section 4.3 and `Ex28` (pretty and compact) and `Ex29` of section 6 of the specification |
| `support.rs` | 247 | The conventions of the test cases (`sp`, `wn`, `entry`, `removed`, `rej`) and the helpers for reading, writing, changing a text and the schemas. The one complete `ReloadedFile` literal of the helpers is in `entry` |
| `member.rs` | 163 | Cases 1 to 8 |
| `order.rs` | 163 | Cases 9 to 11, with `OL` and the long list |
| `frame.rs` | 112 | Cases 12 to 15 |
| `schemas.rs` | 63 | Cases 16 to 18 |

### The tests

One test per acceptance case of `test-cases.md`, 18 tests. The name starts with `case_`, the number of the case and `_`, as case 36 asks.

| Case | Test | Module | Statements |
| --- | --- | --- | --- |
| 1 | `case_1_an_entry_is_built_with_and_without_a_file` | `member` | I1, I2, I3 |
| 2 | `case_2_an_entry_without_a_file_is_written_without_the_member` | `member` | W1 |
| 3 | `case_3_an_entry_with_a_file_is_written_with_the_file_as_its_second_member` | `member` | W2 |
| 4 | `case_4_a_text_without_the_member_and_one_with_null_read_as_an_entry_without_a_file` | `member` | R1, W1 |
| 5 | `case_5_a_file_that_is_a_text_is_kept_as_it_is_also_the_empty_text` | `member` | R2, W3, I2 |
| 6 | `case_6_a_file_that_is_no_text_is_rejected` | `member` | R3 |
| 7 | `case_7_every_other_member_reads_as_before` | `member` | R4 |
| 8 | `case_8_the_type_checks_no_rule_between_its_members` | `member` | R5 |
| 9 | `case_9_a_text_stands_before_a_longer_text_that_starts_with_it` | `order` | O1, O2, O3 |
| 10 | `case_10_entries_of_one_space_without_a_file_keep_the_order_they_were_given_in` | `order` | O4 |
| 11 | `case_11_a_long_list_keeps_the_order_of_its_entries_without_a_file` | `order` | O2, O4 |
| 12 | `case_12_the_answer_after_a_change_of_the_management_mode_is_written_as_shown` | `frame` | E1, W1, W2, O1, O2 |
| 13 | `case_13_the_answer_passes_the_frame_of_a_response` | `frame` | E2 |
| 14 | `case_14_a_file_that_is_a_number_is_no_answer` | `frame` | E3 |
| 15 | `case_15_the_answer_for_a_file_without_a_next_version_number_reads_and_is_written_back` | `frame` | E4 |
| 16 | `case_16_the_schema_of_an_entry_does_not_require_the_file` | `schemas` | S1 |
| 17 | `case_17_the_schema_of_an_entry_admits_what_the_reader_admits` | `schemas` | S2 |
| 18 | `case_18_the_schema_of_the_answer_admits_the_examples` | `schemas` | S3 |

The cases 19 to 44 (kinds U, R and C) and 222 to 241 (kind B, for a backend) have no test here.

What a test holds beyond the words of its row, each from a statement of the specification:

- Case 1 has the three complete struct expressions that the case asks for. For I3 it also builds `DaemonReloadRequest { space: Some(sp("team")) }`, takes `DaemonReloadResponse::new` as a `fn(Vec<ReloadedFile>) -> DaemonReloadResponse`, and holds that the answer of one entry holds that entry.
- Case 6 first reads `T2` itself, so that what is rejected is the value of the member.
- Case 7 compares the two values that read with the whole entry too (`workflow` absent, `version` absent), not only with the one member.
- The cases 9 and 10 compare the triples of space, file and workflow as the rows write them, and the whole entries by their numbers in `OL` (`OE` is 7, 10, 6, 5, 3, 8, 2, 4, 11, 9, 1).
- Case 11 writes the 24 workflows out as the row lists them and computes the given list by the formula of section 6; the first and the last two given entries are checked before the call.
- Case 14 holds that the changed text differs, is still JSON and has the number 7 at `files[3].file`.

Every text of `values.rs` stands in `spec.md` byte for byte, the eleven rows of `OL` are the eleven entries of `ol()`, and the 24 workflows are those of case 11 and of the formula: checked by the scratch script `target/acc-030/check_texts.py` (its three `MISS` lines are paths that the documents write inside a JSON text or a Rust expression and not between backticks; `EX28` and case 1 hold them).

### Files changed

The 26 lines in seven frozen files of 016 and 155, exactly as section 10.1 of the specification gives them: every old line stood at its line number with its text on the merged tree, and every new line is the text of the specification. `git diff --numstat origin/main -- tests/acceptance`, for the existing files:

| File | Added | Removed |
| --- | --- | --- |
| `tests/acceptance/tests/api_stub_reload/expect.rs` (155) | 2 | 2 |
| `tests/acceptance/tests/contracts_api_workflows_daemon/daemon.rs` (016) | 13 | 7 |
| `tests/acceptance/tests/contracts_api_workflows_daemon/forms.rs` (016) | 2 | 2 |
| `tests/acceptance/tests/contracts_api_workflows_daemon/long_lists.rs` (016) | 15 | 12 |
| `tests/acceptance/tests/contracts_api_workflows_daemon/schemas.rs` (016) | 1 | 1 |
| `tests/acceptance/tests/contracts_api_workflows_daemon/skeleton.rs` (016) | 1 | 1 |
| `tests/acceptance/tests/contracts_api_workflows_daemon/support.rs` (016) | 1 | 1 |

Together 35 added and 26 removed. No other existing file under `tests/acceptance/` changed.

**Two expected values of frozen cases changed, and no more** (specification, section 10.1, and the note for this role in section 14):

- Case 139 of 016 (`forms.rs`, lines 78 and 82): the required members of `ReloadedFile` are `space`, `outcome`, `findings`, without `file`, and the count of required members of the table of J1 is 51, not 52.
- Case 158 of 016 (`schemas.rs`, line 378): the `required` list of the schema of `ReloadedFile` is `space`, `outcome`, `findings`, without `file`.

Nothing of section 10.1 failed to match, and the compiler named no frozen line outside its list.

**The search of section 10.4**, repeated on the merged tree: `git grep -nE "ReloadedFile \{" -- crates tests` has the 18 hits in 7 files of the specification. The new target adds 7 hits in 2 files: the three literals of case 1 in `member.rs`, and in `support.rs` the literal of `entry` and three signatures.

### Verified

In the scratch copy `target/acc-030/ws/` of the worktree (the sources without `target/` and `.git`, copied with `rsync`), with a stand-in for the type change in its `crates/`, written from section 4.1 of the specification. The stand-in is eight lines in three files and nothing else (`target/acc-030/07-standin.diff`): in `pero-contracts/src/api/daemon.rs` the member as `pub file: Option<String>` with `#[serde(default, skip_serializing_if = "Option::is_none")]`; the two lines of `workflow_daemon_tests.rs` (57 and 558); and `Some(…)` at the five lines of `pero-api/src/stub/reload.rs` (84, 248, 279, 295, 313). The comments of sections 4.1 and 4.2 are not in the stand-in. The crate `pero` of the copy was never changed. No command of this step built or ran anything in the worktree itself or in the main checkout; every `cargo` command began with `cd` into the copy and used `--locked`, on macOS, with its output in a file under `target/acc-030/`.

- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first, before the stand-in: 1 passed (`01-guard.log`).
- `cargo test -p pero-acceptance --test contracts_reload_open_points`: 18 passed, 0 failed, 0 ignored, no compiler warning.
- The two changed targets: `contracts_api_workflows_daemon` 64 passed, `api_stub_reload` 83 passed, 0 failed, 0 ignored (`04-three-targets.log`).
- `cargo test --workspace --locked --no-fail-fast`: 79 result lines, 63 of them with tests, 3 947 passed, 0 failed, 0 ignored (`05-workspace.log`). That is the 3 949 of design review 1 without the 20 tests of its probe and with the 18 of the new target.
- `cargo fmt --all -- --check`: the first run asked for five changes of layout, all in `member.rs`, `order.rs` and `schemas.rs` of the new target and none in a frozen file; they were made by hand in the worktree, and the second run ended with 0.
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: no warning (`06-clippy.log`).
- `diff -r` of the `tests` folders of the worktree and of the copy printed nothing after the last change and again after the last run: the stand-in was tested with exactly the files of this commit.

### The seeded faults

One fault at a time in the stand-in, each behind a feature of `pero-contracts` that only the scratch copy has (`target/acc-030/08-standin-with-faults.diff`), then the new target and the two changed targets (`f-*.log`). With every switch off the three targets pass with 18, 64 and 83, before the first fault and after the last. `cargo fmt` and `cargo clippy` ran on the stand-in before the switches were added.

| # | Fault in the stand-in | Cases of the new target that failed | Frozen cases that failed |
| --- | --- | --- | --- |
| 1 | An absent file is written as `"file":null` | 2, 4, 8, 12, 13 | none |
| 2 | An absent file is written as `"file":""` | 2, 4, 8, 12, 13 | none |
| 3 | The empty text is left out like an absent file | 5 | none |
| 4 | `file` is required on reading | 4, 5, 7, 8, 12, 13 | none |
| 5 | `null` is refused on reading | 4 | none |
| 6 | The empty text reads as an absent file | 5 | none |
| 7 | A file that is no text is accepted on reading | 6, 14 | none |
| 8 | The member is the first of the declaration | 3, 5, 12, 13, 15 | 016: 138, 140, 143, 173 |
| 9 | The member is the third, after `workflow` | 3, 5, 12, 13, 15 | 016: 138, 140, 173 |
| 10 | The member is the last | 3, 5, 12, 13, 15 | 016: 138, 140, 143, 173 |
| 11 | An unknown member is accepted | 7, 16, 17 | 016: 141, 158 |
| 12 | The schema requires `file`, as a string | 16, 17, 18 | 016: 158 |
| 13 | The schema has `file` of the type string only, not required | 17 | none |
| 14 | The schema admits any value as `file` | 17 | none |
| 15 | `new`: entries without a file last | 9, 10, 11, 12, 13 | none |
| 16 | `new`: a sort that is not stable | 11 | 016: 172 |
| 17 | `new`: the workflow as a third key | 9, 11 | 016: 173; 155: 17, 58 |
| 18 | `new`: the files compared as paths | 9, 10 | 016: 137 |
| 19 | `new`: the file before the space | 9, 10, 12, 13 | 016: 137; 155: 29, 53, 60 |
| 20 | `new`: of a file and a longer one that starts with it, the longer first | 9, 10 | 155: 42, 53, 59, 60 |
| 21 | `new`: no sort | 9, 10, 11, 12, 13 | 016: 137, 138, 172, 173; 155: 09, 23, 41, 58, 59, 67, 73 |
| 22 | `new`: the space as the only key | 9, 10, 11, 12, 13 | as in row 21 |
| 23 | `new`: of a space and a longer one that starts with it, the longer first | 9, 10 | 155: 29, 51, 53, 60, 82 |
| 24 | `new`: entries without a file ordered by a key of their own (the version, falling) | 10, 11, 12, 13 | none |
| 25 | `new`: an entry without a file compared as the empty text (design review 1, F3 (a)) | none | none |
| 26 | `new`: the spaces compared without their `-` (design review 1, F3 (b)) | none | none |

26 faults, 24 caught, 2 survivors. Every fault that the main session listed for this step is in the rows 1, 2, 4, 5, 8 to 13 and 15.

Cases that alone catch a fault, so they must not be dropped or weakened: case 4 (row 5), case 5 (rows 3 and 6), case 17 (rows 13 and 14), and, among the cases of the new target, case 11 (row 16). The rows 1 to 7, 13 to 15 and 24 are caught by the new target only: no frozen test of 016 or 155 holds them.

**The two survivors are the two faults of design review 1, finding F3, and no approved case can hold them.** Row 25 needs an entry with the empty text as its file beside an entry without a file in one space; row 26 needs two spaces such as `team-eu` and `teamb`. The lists of the cases 9 to 12 are fixed by the specification (`OL`, the long list, `Ex28`), and none has either pair; case 1 has the three values but, by its row, does not give them to `new`. A test for either would be a case that the specification does not have, so none was added. They are for the developer’s unit tests: one entry more in the list of the unit case 20 for each, as F3 proposes, for example `rej("team", "")` beside the two entries without a file, and an entry of a space `teamb`.

### Not run

- Nothing was built or run in the worktree itself: the acceptance crate does not compile there until development.
- `scripts/check.sh` as a whole; its Rust parts were run one by one in the scratch copy, as listed above. `bun run check` of the dashboard: nothing of it is touched.
- Anything on Linux.
- The unit tests of `pero-contracts` and `pero-api` with a fault switched on: only the three acceptance targets were run per fault.
- No case of the new target has a condition under which it does not run, so none writes `did not run`: all 18 ran.

`ls -d ~/.pero` at the start and at the end of the step: the folder does not exist. No `pero` binary was started by hand. `git status --porcelain` of the main checkout printed nothing at the end.

### Leftovers

Nothing in the tracked tree and nothing in the main checkout. No `rm` was run, so this stays, under the git-ignored `target/` of the task worktree:

- `target/acc-030/`, 25 MB after `cargo clean` in its copy `ws` (which removed 25.1 GiB of build output): the copy of the sources with the stand-in and its fault switches (`ws/`), the two diffs of the stand-in, `check_texts.py`, `sum_results.py` and the logs `01-…` to `06-…`, `f00-none.log`, `f99-none.log` and `f-*.log`. It goes with the worktree.
- The output files of two background commands in the session’s temporary folder under `/private/tmp/claude-502/`.
