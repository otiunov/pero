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

The first command of the session that built something, `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67`, was started without a `cd` into the scratch copy, so it compiled and ran in the main checkout, the repository root that holds `.worktrees/`. It ran one test, which passed, started no `pero` binary by hand, and changed no tracked file: `git status --short` of the main checkout printed nothing afterwards. It left build output in the `target` folder of the main checkout. Every later command began with `cd` into the scratch copy or the worktree.

`ls -d ~/.pero` at the start and at the end of the session: the folder does not exist.

### Leftovers

- `target/design1-030/` in the task worktree, 25 MB after `cargo clean` in its copy `ws`: the copy of the sources with the prototype (`ws/`), the probe, `model.py`, `check_old_texts.py`, the logs and the two diffs of the frozen files. Git ignores it. It goes with the worktree.
- `target/` at the root of the main checkout (`../../target` from the task worktree), 1.1 GB: build output in the main checkout, from the mistake above or older. Not removed: the main checkout is not this session’s to change, and it is not known whether the folder was there before. `cargo clean` in the main checkout removes it.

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
- The output files of two background commands in the session’s temporary folder, outside the repository.

## Development 1

Development, iteration 1, on the task branch at the freeze commit `04d56f5`. No file under `tests/acceptance/`, no manifest, no `Cargo.lock` and nothing of `crates/pero` was changed.

### What was done

- **`crates/pero-contracts/src/api/daemon.rs`** (19 lines added, 9 removed, as the specification measured): `ReloadedFile::file` is `Option<String>` with `#[serde(default, skip_serializing_if = "Option::is_none")]`, still the second member; the comments of the type, of `space`, `file`, `workflow`, of `files`, of `new` and inside `new` are those of section 4.1, line for line. The line that sorts is the line of main.
- **`crates/pero-contracts/src/api/mod.rs`** (10 added, 6 removed): the two points on `daemon_reload`. See “Departure” below.
- **`crates/pero-contracts/src/api/workflow_daemon_tests.rs`** (142 added, 2 removed): the two lines of case 19 (57 and 558), three helpers (`rej`, `removed`, `keys`) and four tests:
  - `a_reload_answer_puts_an_entry_without_a_file_first_and_a_text_before_a_longer_one`: unit case 20, with the list and the expected order of its row.
  - `a_reload_answer_puts_an_entry_without_a_file_before_one_with_the_empty_text`: for F3 (a).
  - `a_reload_answer_compares_the_spaces_with_their_hyphens`: for F3 (b).
  - `an_entry_without_a_file_is_read_from_an_absent_member_and_from_null`: unit case 21.
- **`crates/pero-api/src/stub/reload.rs`** (5 added, 5 removed): `Some(…)` around the value of `file` at the lines 84, 248, 279, 295 and 313, and nothing else. `SeedError::NoSourceFile` stays.
- **The thirty amendments**, each as one edit of old text to new text with the file tools: AM1 to AM17 in the specification of 016, AM18 to AM21 in its test cases, AM22 and AM23 in the specification of 023, AM24 in its test cases, AM25 to AM29 in the specification of 155, AM30 in the specification of 131.
- **`docs/open-questions.md`**: one entry at the end of the section of this task, for the departure below.

### Departure from the specification: the lines of `mod.rs` (design review 1, F4)

Section 4.2 fixes the sixteen lines, and T2 and the reading case 23 ask for them line for line. Finding F4 of design review 1 asks for another wording of two sentences, and the main session asked for it in this iteration. The source has the wording of F4: “A workflow whose record names a file is removed exactly when no file of the space names it and the file of its record is neither a rejected path nor below one”, and “its workflow is removed when no file names it and the reload rejected in that space neither a file in the file layer nor a path that it could not read”. Nothing else of the text changed; the lines of the first point break at other places, none is longer than 93 columns. The second point is that of section 4.2, line for line.

What follows for the test cases: case 23 holds but for those lines; **case 40 will show `10 6` for `mod.rs`, not `13 9`** (three more lines came out equal to lines of main); `19 9` for `daemon.rs` and `5 5` for the stub are as the case says. `spec.md` was not edited. Recorded in `docs/open-questions.md` as an assumption.

### F5: the anchor of AM25

AM25 quotes the paragraph “that begins ‘016’ is …” with single quotation marks; line 5 of the specification of 155 begins with double ones, `“016” is`. The pointer paragraph was placed after line 5 of the file as it is, with an empty line before and after it.

### F3: the two faults, and the test that fails for each

Each fault was put into `DaemonReloadResponse::new` of the scratch copy `target/dev1-030/ws/` (the sources without `target/`, `.git` and `node_modules`, copied with `rsync`), one at a time, and `cargo test -p pero-contracts --locked --lib a_reload_answer` was run with the copy as its working directory. Nothing of the worktree’s own files held a fault.

| Fault | Test that fails | The other three tests of the filter | Log |
| --- | --- | --- | --- |
| (a) An entry without a file compared as the empty text (`a.file.as_deref().unwrap_or("")`) | `a_reload_answer_puts_an_entry_without_a_file_before_one_with_the_empty_text` | pass | `target/dev1-030/f3a-none-as-empty.log` |
| (b) The spaces compared without their `-` (`a.space.as_str().replace('-', "")`) | `a_reload_answer_compares_the_spaces_with_their_hyphens` | pass | `target/dev1-030/f3b-spaces-without-hyphen.log` |

Test (a) gives `rej("team", "")` and `removed("team", Some(""), "c", 3)` beside entries without a file, in two lists, with the empty text given before and after them. Test (b) has the spaces `team`, `team-a`, `team-eu` and `teamb`, with an entry without a file in two of them. The list of unit case 20 itself is as its row has it; the two tests stand beside it, so that the case reads as the test cases write it.

### Verified

All in the worktree, on macOS, each output in a file under `target/dev1-030/`.

- `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67`, alone and first: 1 passed (`01-guard.log`).
- `scripts/check.sh`: “all checks passed”, exit code 0; 3 951 tests passed, none failed, none ignored (`03-check.log`). That is the 3 947 of the acceptance step and the four new unit tests.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit code 0, no warning (`04-clippy-linux.log`).
- The three targets, three times each (`05-three-targets-run1.log` to `run3.log`): `contracts_reload_open_points` 18 passed, `contracts_api_workflows_daemon` 64 passed, `api_stub_reload` 83 passed, every time, none failed, none ignored.
- `git diff --exit-code 04d56f5 HEAD -- tests/acceptance/` after the commit: exit code 0.
- **The amendments:** `target/dev1-030/check_am.py` reads sections 7 and 8 of `spec.md`, takes every “New” and every “Old” text of AM1 to AM30 from there and looks for it in its file: 31 new texts, each found exactly once; 20 old texts, each gone, or (AM4, AM16, AM17, AM23) standing only as the unchanged beginning of its new text; 0 faults. The command of case 43 prints 15, 3, 2, 1, 5 and 1.
- `awk 'length($0) > 100'` over `daemon.rs` and `mod.rs` prints nothing.
- **The search of section 10.4**, `git grep -nE "ReloadedFile \{" -- crates tests`: 28 hits in 9 files. They are the 18 hits in 7 files of the specification, the 7 hits in 2 files of the new target, and 3 new hits in `workflow_daemon_tests.rs`: the signatures of `rej` and `removed` and the literal in `removed`, which names `file` as an `Option`. No site outside these.

### Not run

- Anything on Linux, but the linter for the Linux target.
- `bun run check` by hand (nothing of the dashboard is touched; `scripts/check.sh` ran what it runs).
- The acceptance targets with a fault seeded: only the unit tests of `pero-contracts` were run per fault.
- No `pero` binary was started by hand. `ls -d ~/.pero` at the start and at the end: the folder does not exist.

### Leftovers

Nothing in the tracked tree and nothing in the main checkout. No `rm` was run, so this stays under the git-ignored `target/` of the task worktree:

- `target/dev1-030/`: the scratch copy `ws/` (sources only, after `cargo clean` there, which removed 332.5 MiB; its `daemon.rs` still holds fault (b)), `check_am.py`, `sum_results.py` and the logs `01-…` to `05-…`, `f3a-…` and `f3b-…`.
- The build output of the worktree itself in `target/`, from the check.
- The output files of two background commands in the session’s temporary folder, outside the repository.

## Publish

Publish, attempt 1, on macOS. No code and no test was changed. The logs are under `target/publish-030/` of the worktree (git-ignored).

### Steps and results

| # | Command | Result |
| --- | --- | --- |
| 1 | `ls -d ~/.pero` | the folder does not exist |
| 1 | `df -h /System/Volumes/Data` | 58 GiB free |
| 2 | `git fetch origin`, then `git merge origin/main --no-edit` | clean, by the `ort` strategy, merge commit `f0476b3`; before it the branch was at `6eb0bd2`, 8 commits ahead of and 4 behind `origin/main` `723da82`. One file was merged from both sides, `docs/open-questions.md`, without a conflict |
| 3 | `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67`, alone and first | 1 passed, 46 filtered out (`01-guard.log`) |
| 4 | `scripts/check.sh`, whole, once | exit code 0, “all checks passed”. 81 lines that start with `test result: `, 65 of them with tests; 4 011 passed, 0 failed, 0 ignored. The target `contracts_reload_open_points` ran: 18 passed (`02-check.log`) |
| 5 | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | exit code 0, no warning (`03-clippy-linux.log`) |
| 6 | `git diff --exit-code 04d56f5 HEAD --` with the 14 frozen files | exit code 0, after the merge and again at the head with the commit of step 7 |
| 6 | `git diff --name-status origin/main...HEAD -- tests/acceptance/` | exactly the 14 files: `A` for the seven of `contracts_reload_open_points/`, `M` for `api_stub_reload/expect.rs` and the six of `contracts_api_workflows_daemon/` |
| 7 | Machine paths in the added lines of `git diff origin/main...HEAD` | five lines replaced, commit `783e03b`; see below |

### The two contracts tasks side by side

Main brought 032, which changed `crates/pero-contracts/src/state/run.rs`, added the target `contracts_run_source_root` and changed frozen files of earlier tasks. This task changes `crates/pero-contracts/src/api/daemon.rs`, `api/mod.rs` and `api/workflow_daemon_tests.rs`. No file of the contracts crate and no file under `tests/acceptance/` is changed by both.

- `git diff --stat HEAD^1 HEAD` of the merge, over `crates/pero-contracts/src/api`, `crates/pero-api/src/stub/reload.rs` and the three acceptance folders of this task: nothing. The merge left the files of this task as they were.
- `git diff --stat HEAD^2 HEAD` of the merge, over `crates/pero-contracts/src/state` and every acceptance folder that main changed: nothing. The files of 032 and of the other merged tasks are those of main.
- `git diff --name-status HEAD^2 HEAD` names 31 files, all of this task: the four source files, `docs/open-questions.md`, the amended documents of 016, 023, 131 and 155, the six files of the task folder and the 14 frozen files.

No frozen file of this task was changed by the merge of main.

### Machine paths (step 7)

The repository is public. In the added lines of the branch, five lines held a path of this machine: lines 35 and 42 of this file (the path of the main checkout, with the account name), lines 193 and 259 of this file and line 178 of `design-review-1.md` (the temporary folder of a session, which holds a user number). Each was replaced by words or by a path relative to the repository. Afterwards the search of the added lines for such paths and for the account name finds one line, the made-up fixture path `/home/alice/reports` of `test-cases.md`, which is not a path of this machine. The paths `/tgt/030`, `/src` and `/t` of `integration-1.md` are paths inside a container and stay.

### Notes

- The count of result lines is 81, not the 106 that `integration-1.md` names for the same script at `fcdd7f8`. The acceptance step counted 79 for the workspace; 81 is that and the two targets that main added (`config_link_premise`, `contracts_run_source_root`). The total 4 011 is the 3 951 of the task and 60 tests that main brought.
- The commit of step 7 was made while the check of step 4 was running. It changes two documents of the task folder and no file that the check reads.
- This section is the last commit before the push. The push, the pull request and the result of the Linux check are in the report to the main session, not here.

### Not run

- Anything on Linux, but the linter for the Linux target; the Linux check runs on GitHub after the push.
- The three targets of the task by themselves, beyond the one run of the whole check.
- `check-macos` and any other workflow. No `pero` binary was started by hand.

### Leftovers

Nothing in the tracked tree and nothing in the main checkout. No `rm` was run, so this stays under the git-ignored `target/` of the task worktree:

- `target/publish-030/`: the logs `01-…` to `03-…`, the two diffs `branch.diff` and `branch-after.diff`, and the body of the pull request.
- The build output of the worktree in `target/`, from the check and the linter.
- The output file of one background command in the session’s temporary folder, outside the repository.
