Verdict: approved

# 019-contracts-step-log-state: code review 1

Reviewed at 9ca65ee, eight commits on main 29ab853 (`main` and `origin/main` are the same commit): the whole of `git diff origin/main...HEAD`, 24 files. Read for it: `spec.md` (approved in design review 2), `test-cases.md`, both design reviews, `notes.md` (“Acceptance tests” and “Development 1”), `CLAUDE.md` (“Contracts”, “Serialization”, “JSON Schema”, “Errors”, the design rules and the code rules), the concept (“State files”, “Workflow definition”, “Process tracking”), `crates/pero-contracts/src/state/` (`step.rs`, `mod.rs`, `file.rs`, `text.rs`), the four literal sites outside the contracts crate, and every file of the new acceptance target.

No P0, P1 or P2 finding. Three P3 findings, none of them in product code. The code is section 4 of the specification, line for line; the twelve texts of 012 are those of section 8, byte for byte; `scripts/check.sh` is green; every fault that could be seeded in the two changed files of the contracts crate is caught by a named test, except a changed comment, which the test cases give to the reviewer.

`spec.md` and `test-cases.md` are unchanged since their approval (`git diff 9e7a5f7 HEAD` on the two files is empty), and `git diff --exit-code f044311 HEAD -- tests/acceptance` is empty: the developer changed no frozen file.

## What was run

All in the task worktree, on macOS; every command under a time limit, long output in files under `target/cr1-019/`. No signal was sent, nothing ran as root, no network (`--offline` for every build of mine).

| # | What | Result |
| --- | --- | --- |
| 1 | `scripts/check.sh` on the clean tree at 9ca65ee (`check-1.out`). Nothing was rebuilt: the build output of the developer was current | Exit 0. 2 623 tests passed, 0 failed, 0 ignored, in 57 result lines |
| 2 | `scripts/check.sh` again on the clean tree, after the fault runs had touched `step.rs` and `mod.rs` (`check-2.out`). `pero-contracts` and everything that depends on it was linted, built and tested anew | Exit 0. The same 2 623 passed, 0 failed, 0 ignored. `contracts_step_log_state` 20, `contracts_state` 50, `skeleton` 43, `state_runs` 76, the unit tests of `pero-contracts` 162, of `pero-wrapper` 90 |
| 3 | `cargo clippy --workspace --all-targets --locked --offline --target x86_64-unknown-linux-gnu -- -D warnings` (`clippy-linux.out`) | Exit 0 |
| 4 | Section 4 against `step.rs`, by script (`section4.py`, `section4.out`) | Equal, line for line; point 1 below |
| 5 | Section 8 applied to the 012 specification of main by a script of my own (`apply012.py`, `apply012.out`), and `cmp` with the file of the branch | Byte for byte equal; point 2 below |
| 6 | The commands of cases 35 to 39 | As expected; point 3 below |
| 7 | A probe in two phases (`probe/`, `probe-write-main.out`, `probe-read-branch.out`): documents and schemas written by the real type of main, read by the real type of the branch | 87 checks, 0 failed; points 1 and 5 below |
| 8 | 22 seeded faults, one at a time (`faults.py`, `faults/summary.txt`, three output files and the diff of each fault in `faults/`) | 21 caught by a named test, 1 by reading only; point 7 below |

After each run of the check, which starts real `pero` processes in the `skeleton` target, `pgrep` found no `pero` process; at the end `ps -axo pid,command` lists no `pero` binary and no process of this worktree. The tree was clean before and after every step (`git status --porcelain` empty); at the end no file differs from 9ca65ee except this review.

## Findings

No finding of level P0, P1 or P2.

### C1 (P3). The record of the check counts three tests as result lines

`tasks/019-contracts-step-log-state/notes.md`, line 387 (“60 test results”); `CLAUDE.md`, “Process” (the developer leaves what was done in `notes.md`).

A run of `scripts/check.sh` prints 57 lines that begin with `test result: ok.`. A search for `^test result:` finds 60, because the target `config_sources` has a module named `result` and three of its tests print as `test result::case_3…`. The number of tests, 2 623, is right, and so are the four counts per target.

What would resolve it: nothing is needed for this task. A later note counts with `^test result: ok\.`.

### C2 (P3). The unit test of the member twice asserts an error, not `Invalid`, and has `null` only in the first place

`crates/pero-contracts/src/state/step.rs`, lines 505 to 513; specification, statement R4 (“`Invalid` … for a document that has the member twice, also when one of the two is `null`”).

The test `a_step_result_with_the_log_stop_twice_is_not_read` checks `is_err()`. The acceptance case 14 holds the variant and the kind, so nothing is unheld; and both tests give `null` only as the first of the two. The probe held all four orders (the text twice, `null` then the text, the text then `null`, `null` twice), each in three positions: `Invalid`, with the source `duplicate field `log_stop``, twelve times.

What would resolve it: optional. Match `Err(ReadError::Invalid { kind: "step result", .. })` and add `"write_failed"` then `null` to the loop, whenever the file is next opened. Not in this task: the test is beyond the cases of `test-cases.md` and holds what it was written for (point 7, the fault “a member twice is accepted”).

### C3 (P3). Row 16 of the test cases says four inputs, and the frozen test has eight

`tasks/019-contracts-step-log-state/test-cases.md`, line 65 (“`Invalid` four times”); `tests/acceptance/tests/contracts_step_log_state/reading.rs`, lines 133 to 150; `notes.md`, “What the tests hold to, and where one goes beyond its case”.

The test stays within the specification (ruling in point 6). What differs is the row, which no longer says what the frozen test does; the difference is recorded in `notes.md` only.

What would resolve it: nothing for the developer. If `test-cases.md` is opened again through a specification review, row 16 names the four inputs on E4.

## The points of this review

### 1. Section 4 against the code

Held by script and by the probe, not by eye.

- **The enum.** Lines 238 to 244 of `step.rs` are the first seven lines of the block of section 4: the comment, `#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]`, `#[serde(rename_all = "snake_case")]`, `pub enum LogStopCause`, the comment of the variant and `WriteFailed,`. It stands directly after `StopCause` and its `enum_text!`, and line 246 is `enum_text!(LogStopCause { WriteFailed => "write_failed" });`, the call that section 4 names.
- **The member.** Lines 248 to 276, with the comments of the eight other members left out, are the second block of section 4, line for line: the four comment lines (the longest has 93 columns), `#[serde(default, skip_serializing_if = "Option::is_none")]` and `pub log_stop: Option<LogStopCause>,`, declared last. The fields in order: `format`, `run_id`, `step`, `attempt`, `started_at`, `ended_at`, `exit`, `stop`, `log_stop`.
- **Nothing else.** Every line of main’s `step.rs` is still in the file, in order; 58 lines were added and none removed. `mod.rs` adds the one name to the re-export of `step` (two lines, because the formatter rewraps the list). `src/lib.rs`, `src/state/file.rs`, `src/state/text.rs` and the manifest are not in the diff, and the `pub use` lines of `lib.rs` name no type of `state`.
- **How it reads and writes**, measured with the real type (probe, part D):

| Input | Answer |
| --- | --- |
| No member (E4, C10 to C12, X1 without it) | `log_stop` is `None` |
| `"log_stop": null` | `None`; the value equals that of E4 |
| `"log_stop": "write_failed"`, in any place, indented or on one line | `Some(WriteFailed)` |
| Thirteen other strings, among them `disk_full`, three other cases, three other spellings, a space before and after, the two texts of `StopCause`, `capped` and the empty string | `Invalid`, source “unknown variant …, expected `write_failed`” |
| `5`, `0`, `1.5`, `true`, `false`, `["write_failed"]`, `[]` | `Invalid` |
| A member named `log`, `log_stopped`, `logStop`, `log_stop_cause`, and also `Log_stop`, `LOG_STOP`, `log-stop`, `logstop` and `log_stop` with a space, each added to X1 and to E4 | `Invalid`, source “unknown field …”, eighteen times |
| The member twice, in the four orders of the text and `null`, each in three positions | `Invalid`, source “duplicate field `log_stop`”, twelve times |
| `"format": 2` with the member, and `{"format":2,"log_stop":5}` | `Unsupported` |
| 100 000 brackets in the place of the string; the 288 prefixes of X1 | `Invalid`; 288 errors |
| A value with `None` | The text `log_stop` is in no output of `to_json`, `serde_json::to_string` and `serde_json::to_value` |
| The values of X1 and X2 | The four texts of section 6, byte for byte; the text of X1 has 289 bytes |

- **The schemas against section 10.** `properties.log_stop` and `$defs.LogStopCause` of the generated schema equal the two blocks of section 10 as JSON values. With those two taken out, the schema of `StepResult` equals the schema that main generates, as a JSON value and as a text. `schema_for!(LogStopCause)` is the second block with a `title`. `required` holds the seven names; `properties` holds nine.
- **Outside the contract, noted only.** An object in the place of the string, `{"write_failed": null}`, reads as `Some(WriteFailed)`, while the schema refuses it. V2 puts that outside the contract, as F15 of 012 does for the seven enums, and no test uses one.

### 2. The texts of T1 to T12

By diff. `apply012.py` is my own script: it takes the nineteen fenced blocks of section 8, checks that every old text and every anchor line occurs exactly once in the 012 specification of main, at the line that section 8 names (3, 42, 43, 53, 89, 454, 470, 472, 617, 662, 1071, 1082), applies the twelve edits and writes the result. `cmp` of that file with `tasks/012-contracts-state/spec.md` of the branch: no difference, the same SHA-256 (762f6992…). 29 lines added, 7 removed, 5 of the added empty; `git diff -U0` has 11 hunks. No hunk lies in section 7 of 012, and `tasks/012-contracts-state/test-cases.md` is not in the diff. The developer’s script was not used.

### 3. The cases of kind R and C

| Case | Result |
| --- | --- |
| 24 | Holds. Two files of the contracts crate. The enum has exactly one variant. Nothing of `state` is re-exported from the crate root; `mod.rs` re-exports the one new name. The derives, the attribute, the place and the three comments are those of section 4 (point 1) |
| 25 | Holds. No other type changed: the diff of `step.rs` only adds lines, and the schemas of twenty other types equal those of main (the eight other state documents, `Attempt`, `Exit`, `StopCause`, `StepStatus`, `FailureReason`, `Invocation`, `NotRunReason`, `ProcessRef`, and `RunDetail`, `StepView`, `RunSummary`, `RunLogResponse` of the API) |
| 26 | Holds. The comments say present when the wrapper gave the log up, with the cause, and absent otherwise and without a log. None names a file, the cap or a later feature, and none says that anything checks the member |
| 27 | Holds. Four hunks outside the contracts crate, each the one line `log_stop: None,` directly after the `stop` line of a complete literal: `crates/pero-wrapper/src/command.rs` 215, `src/tests/real.rs` 52, `src/tests/listeners.rs` 60, `crates/pero/src/engine.rs` 288. `command.rs` does not name `LogStopCause` |
| 28 | Holds, by diff (point 2) |
| 29 | Holds. The new folder and the seven lines of section 9.1; the output of case 36 is one removed and seven added lines, as the row says |
| 30 | Holds, and measured: the schema differs by the property and the definition only (point 1) |
| 31 | Holds, and measured with the real type of main (point 5): `Invalid` with the source “unknown field `log_stop`”. No second version and no code that reads one. No folder `tasks/300-assembly/` on the branch |
| 32 | Holds. One complete literal (`examples.rs`, in `step_result`). No object for `log_stop`, no `match` on `LogStopCause`, no assertion about `Attempt` or an API type |
| 33 | Exit 0, twice |
| 34 | The four targets pass inside both runs of the check: 20, 50, 43, 76 |
| 35 | The filter prints nothing; the count is 4, and the search finds four complete literals outside the contracts crate |
| 36 | `-    ["stop"]`, `+    ["stop", "log_stop"]` and six times `+        log_stop: None,` |
| 37 | 11; 29 and 7; exit 0 |
| 38 | Only the files of section 11, the task folder and the section of `docs/open-questions.md`; exit 0. The only specification of another task in the diff is that of 012 |
| 39 | `git cat-file -e` exits with 128 for `main`, for `origin/main` and for `HEAD`: “path 'tasks/300-assembly/spec.md' does not exist” |

**Case 39, what follows if it does not fail** (design review 2, finding F9). Then task 300-assembly is merged, and by T2 the sentence of S2 of 012 holds without exception: an added member raises the version of the step result. This task could not be merged as designed. It would be a P1 finding against statement F2, and the task would go back to design for version 2, the way that section 7 describes under “If the person refuses”. Today it fails, so 019 is inside the window. This review cannot see a main that moves later: the session that publishes the task repeats the command on `HEAD` after it has updated the branch with main, and the main session repeats it before the merge.

### 4. Nobody reads or sets the member

`grep` for `log_stop`, `LogStopCause` and `write_failed` over `crates/` and `tests/`: outside the contracts crate the only hits in `crates/` are the four lines `log_stop: None,`; no file that is not Rust names any of the three. Under `tests/acceptance/` outside the new target the hits are the seven lines of section 9.1. No code outside the contracts crate matches on `LogStopCause`; the only `match` is the one that `enum_text!` generates for `as_str`. The stub engine (`crates/pero/src/engine.rs`, `end_attempt`) reads the run, the step, the attempt number, the end time and the exit of a result, and passes over `log_stop`. So M6 holds: the wrapper writes `None` on every path, and nothing reads the member.

### 5. Compatibility

The probe has two phases, so that the documents are written by the real code of main and not by a stand-in. In phase 1, `step.rs` and `mod.rs` of main were put into the tree for one build (`git diff --quiet main -- crates/pero-contracts` exited with 0 then, so the crate was main’s crate), `write_main` ran, and the two files were restored with `git checkout --`; `git status --porcelain` was empty afterwards. In phase 2, `read_branch` was built against the branch.

- **1 485 step results written by main** (five step keys, three attempt numbers, three pairs of times, eleven exits among them the smallest and the largest code and a text with quotes, a backslash, a line feed and a control character, and the three values of `stop`): each reads on the branch with `log_stop` `None`, as the same value (the `Debug` text of main plus `, log_stop: None`), and is written back byte for byte, by `to_json` and by `serde_json::to_string`.
- **E4 and C10 to C12**, from the frozen file `contracts_state/texts.rs`, which is not in the diff: read with `None`, and written back as the same bytes.
- **The other direction** (statement F3): the reader of main answers `Invalid`, “unknown field `log_stop`, expected one of `format`, `run_id`, `step`, `attempt`, `started_at`, `ended_at`, `exit`, `stop`”, for X1 and X2 in every shape and for X1 with `null`; `Unsupported` for X1 with format 2; and it reads X1 without the member.

### 6. Case 16 of the frozen target

**It stays within the specification.** Statement R6 is about `StepResult::from_json` and is not limited to a document: “a member that the type does not have gives `Invalid`, also one whose name is near”. E4 is an example that the specification names, and a near name beside no `log_stop` is the plainer of the two readings of the statement. The four more inputs assert nothing that the specification does not state, and they add no behaviour. They are also needed: with the fault “`log_stopped` reads as another name of the member” seeded in the real code, case 16 fails by its input on E4, and no other test of the workspace fails (point 7). Finding C3 is about the row of `test-cases.md`, not about the test.

That no fault was seeded by the author for an accepted duplicate, for deep input and for an `as_str` that is not `const`: the first and the third were seeded here in the real code, and both are held twice, by the acceptance case and by a unit test (point 7). The second cannot be seeded in the two files of this task: the reader is `from_json` of `file.rs`, which is main’s and not in the diff, and case 17 holds it.

### 7. Seeded faults

One at a time, by `faults.py`: the tree is checked clean, one file is changed by text replacements that must each match exactly once, three commands run (`cargo test -p pero-contracts --lib`; `cargo test -p pero-acceptance --test contracts_step_log_state`; the same for `contracts_state`), the file is restored with `git checkout -- <file>`, and `git status --porcelain` is checked empty. It was empty after each of the 22. A run without a fault before, between and after passes 162, 20 and 50.

“U21”, “U22” and “U23” are the unit tests of cases 21 to 23 (`the_plain_enums_have_their_texts`, `a_step_result_leaves_out_the_stop_cause`, `the_schemas_are_closed_and_inline_the_step_key`); “U twice” is `a_step_result_with_the_log_stop_twice_is_not_read`. Numbers are cases of the new target; “012:” are cases of `contracts_state`.

| # | Fault | File | Unit tests that fail | Acceptance tests that fail |
| --- | --- | --- | --- | --- |
| 1 | The JSON text of the value is `log_write_failed` | `step.rs` | U21, U22, U twice | 4, 7, 8, 12, 19, 20 |
| 2 | `as_str` and `Display` give `write-failed` | `step.rs` | U21 | 3, 4 |
| 3 | `as_str` is not a `const fn` | `step.rs` | The test build does not compile, at the `const TEXT` of U21 | The target does not compile, at case 3 |
| 4 | The enum has a second variant, `Capped` | `step.rs` | U21 (the length of `ALL`) | 5, 13, 19, 20 |
| 5 | The cause also reads from `WRITE_FAILED` | `step.rs` | None | 5, 13 |
| 6 | The enum has no `Hash` | `step.rs` | None | The target does not compile, at case 3 |
| 7 | `mod.rs` does not re-export `LogStopCause` | `mod.rs` | None | The target does not compile: the import of case 1 |
| 8 | An absent member is written, as `null` | `step.rs` | U22 | 6; 012: 4, 6 |
| 9 | The member is never written | `step.rs` | U22 | 7, 8 |
| 10 | The member is declared before `stop` | `step.rs` | U22 | 7, 8 |
| 11 | A document without the member does not read | `step.rs` | U22 | 10; 012: 10, 11, 19 |
| 12 | `null` is refused | `step.rs` | None | 11 |
| 13 | `log_stopped` reads as another name of the member | `step.rs` | None | 16, by its input on E4 |
| 14 | The step result no longer refuses unknown members | `step.rs` | None | 16, 18, 19; 012: 16, 44 |
| 15 | A member that occurs twice is accepted, the last one counts | `step.rs` | U twice | 14 |
| 16 | `KIND` is `result` | `step.rs` | `a_step_state_is_written_in_the_declared_order_and_reads_back` | 2, 9, 13, 14, 15, 16, 17; 012: 2 |
| 17 | `FORMAT` is version 2 | `step.rs` | U22 | 2, 6, 7, 8, 9, 15; 012: 2, 4, 5, 9, 10, 12 |
| 18 | The schema has no property `log_stop` | `step.rs` | U23 | 18, 19; 012: 44 |
| 19 | The schema lists `log_stop` as required | `step.rs` | U23 | 18, 19; 012: 44 |
| 20 | The schema refuses `null` for the member | `step.rs` | None | 19 |
| 21 | The schema accepts any string for the member | `step.rs` | None | 19 |
| 22 | The comment of the member has one more word | `step.rs` | None | None. Case 24 gives it to the reviewer; `section4.py` holds it here |

What the developer said holds: the unit tests catch an accepted duplicate (15) and an `as_str` that is not `const` (3). Eight faults fail no unit test and are caught by acceptance tests alone (5, 6, 7, 12, 13, 14, 20, 21). That is no finding: `test-cases.md` asks for the unit cases 21 to 23, they are there, and the target runs in `scripts/check.sh`.

**Statement by statement.** “A” is a case of the new target, “U” a unit test of `step.rs`, “012:” a frozen case of `contracts_state`; “reading” is this review, with the measurement that backs it.

| Statement | Held by |
| --- | --- |
| I1 | A1 (the names resolve; fault 7). One variant: U21 and A5, A13, A19, A20 (fault 4). Nothing re-exported from the crate root: reading, `lib.rs` is not in the diff |
| I2 | A1 (the field is public and set). Declared last: A7, A8, U22 (fault 10). The other fields as on main: reading, the diff of `step.rs` only adds lines |
| I3 | A3 (fault 6) |
| I4 | Reading, case 25; the probe: twenty schemas equal those of main |
| V1 | A3, A4, U21 (faults 1, 2, 3) |
| V2 | A5 (faults 4, 5) |
| W1 | A6, U22, 012: 4 and 6 (fault 8); the probe: 1 485 documents |
| W2 | A7, U22 (faults 1, 9, 10) |
| W3 | A8, A9 (faults 1, 9, 10, 16, 17) |
| R1 | A10, U22, 012: 10, 11, 19 (fault 11); the probe |
| R2 | A11, and no other test (fault 12) |
| R3 | A12 (fault 1) |
| R4 | Another value: A13 (faults 4, 5). Twice: A14 and U twice (fault 15) |
| R5 | A15 (faults 16, 17) |
| R6 | A16 (faults 13, 14); 012: 16 for a member named `extra`. A name read as an alias is held by the four inputs on E4 alone |
| R7 | A17. No fault can be seeded in the files of this task; the reader is `file.rs` of main |
| S1 | A18, U23, 012: 44 (faults 14, 18, 19) |
| S2 | A19 (faults 1, 4, 14, 18, 19, 20, 21) |
| S3 | A20 (faults 1, 4) |
| S4 | Reading, case 30; measured by the probe. No test, as the test cases say |
| M1 to M5 | Reading, case 26. The type checks none; the tests are those of 123 |
| M6 | Reading, case 27 and point 4. Two unit tests of `pero-wrapper` compare the whole result with a literal that has `log_stop: None` (`tests/real.rs` 43, `tests/listeners.rs` 49); no fault was seeded outside the contracts crate |
| M7, L1, L2 | None: they say what is not known and what is not built |
| F1 | A2, A9, A15; 012: 2 (faults 16, 17). `file.rs` is not in the diff |
| F2 | Reading, case 28 (T2 by diff) and the command of case 39 |
| F3 | Reading, case 31; measured with the real type of main (point 5). No test: the branch no longer holds that build |
| Q1, Q2 | By diff, point 2 and case 37 |
| K1, K5 | The file names of the diff, case 38 |
| K2 | Case 35 |
| K3 | Case 36, and the freeze diff against f044311, which is empty |
| K4 | `scripts/check.sh`, twice |

No statement is without a holder, so there is no gap for a developer to close.

### 8. What closes the findings

Nothing blocks. C1, C2 and C3 are for the backlog, and each says under its heading what would resolve it. None asks for a change of this branch.

## The rules of `CLAUDE.md`

- **Contracts.** The member is an `Option` that is left out when empty; the value is a lower-case `snake_case` string; `StepResult` keeps `deny_unknown_fields`; the crate does no input or output and gains no dependency. The format is carried in `format` and stays 1, as decision D6 of the specification has it, which is with the person as assumption A2.
- **JSON Schema.** Generated with `schemars`; none is written by hand and none is stored.
- **Errors.** No new error type; no `unwrap`, `expect` or `panic` outside tests; no `unsafe`.
- **Every state file has one writer; secret values.** Nothing writes a file here. The member is an enum and holds no free text, so it cannot carry a secret.
- **Tests.** The unit tests and the new target are pure: no clock, no sleep, no network, no file.
- **Ownership.** The four lines outside the contracts crate are those that K2 allows, and no frozen file differs from f044311. No manifest and no lock file changed.

## What did not run

- Nothing ran on Linux. The linter was built for the Linux target; no test ran there. The change has no code that depends on the system.
- No fault was seeded outside `step.rs` and `mod.rs` of the contracts crate, so M6 is held by reading. No fault for deep input (point 6).
- The trial merges with main and with the branch of 122 were not repeated; the main session ran them. The search of section 9.4 was repeated with `git grep` on the six other task branches: 25 hits each, and 26 on 122, whose one more is a function signature in its new target. None has a new complete literal.

## Notes

### For the main session

- Case 39 is to be repeated on `HEAD` by the session that publishes, after it has updated the branch with main, and before the merge (point 3).
- Whoever updates the branch with main repeats the search of section 9.4. Today no branch has a new complete `StepResult` literal.
- `notes.md` lists, under “Left under `target/`” of the design and of the acceptance step, the folders `target/design1-019/`, `target/design2-019/`, `target/dr1-019/`, `target/dr2-019/` and `target/acc-019/`. They are no longer in the worktree: `target/` held only `debug/`, `dev1-019/`, `tmp/` and `x86_64-unknown-linux-gnu/` when this review began.

### For 123-wrapper-log-cap

- The literal to change is `crates/pero-wrapper/src/command.rs`, line 215, in the function `result`. The two unit tests named under M6 compare the whole result and will need the member where a test makes an append fail.
- R2 is held by one test only, and the alias reading of R6 by four inputs of one test. If 123 or a later contracts task changes how the member is read, those are the two places that would notice.

## Left under `target/`

Untracked and ignored by git; nothing was removed, because that needs `rm`. Nothing was written outside the worktree.

- `target/cr1-019/`, 631 MiB, of which 628 MiB are the build output of the probe in `probe/target/`:
  - the two runs of the check: `check-1.out`, `check-1.exit`, `check-2.out`, `check-2.exit`, `status-before-check.txt`, `status-before-check-2.txt`, and `clippy-linux.out`;
  - section 4: `section4.py`, `section4.out`, `step-main.rs`;
  - section 8: `apply012.py`, `apply012.out`, `012-spec-main.md`, `012-spec-expected.md`;
  - the probe: `blocks.py`, `section6-blocks.json`, `section10-blocks.json`, `probe/` (`Cargo.toml`, a copy of `Cargo.lock`, `src/write_main.rs`, `src/read_branch.rs`, `target/`), `main-written.json`, `phase1-status-before.txt`, `probe-build-branch.out`, `probe-build-branch-2.out`, `probe-build-main.out`, `probe-write-main.out`, `probe-read-branch.out`;
  - the faults: `faults.py`, `faults-full.out`, `faults-second.out`, and `faults/` with `summary.txt`, the diff of each fault and three output files per run;
  - the search on the branches: `grep94-main.txt`, `grep94-other.txt`.
- Build output of the workspace in `target/debug/` and `target/x86_64-unknown-linux-gnu/`, and the dashboard’s `crates/pero-dashboard/ui/node_modules/` and `dist/`, which the check writes and git ignores.
- No process is left: `pgrep` and `ps` found no `pero` process after the last run.
