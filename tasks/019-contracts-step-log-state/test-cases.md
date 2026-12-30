# 019-contracts-step-log-state: test cases

Design pass 1, iteration 2; what changed after design review 1 is listed in `notes.md`, section “Design 2”. The statement tags (I, V, W, R, S, M, F, Q, K) refer to `spec.md`, section 5. X1 and X2 are the examples of its section 6; E4, C10, C11 and C12 are the step result examples of `tasks/012-contracts-state/spec.md`, section 7.

Kinds, as in 012 and 021:

- **A**: acceptance test, written from the specification before the code, and frozen. The target is the new folder `tests/acceptance/tests/contracts_step_log_state/`, with its `main.rs`; how the cases are split into files is the author’s choice. No manifest and no lock line changes.
- **U**: unit test next to the code, written by the developer in `crates/pero-contracts/src/state/step.rs`.
- **R**: checked by the code reviewer by reading; no automated test. The reviewer reads the local diff between main and the task branch, `git diff main...HEAD` in the task worktree, and the files of that worktree. There is no pull request at that step.
- **C**: a command that the integration tester runs in the task worktree; it changes no tracked file.

There is no case of kind B: the member has no backend to answer for it. What its writer owes is M1 to M5, and those are cases of 123 (specification, section 13). There is no kind of its own for the integration tester either: in the merged contracts tasks its cases are the commands of kind C.

Every expected value of the cases of kind A was measured with the throwaway copy of the type that `notes.md` describes.

**The acceptance step is two things.** The author writes the new target, and makes the seven lines of section 9.1 of the specification in three frozen files of 012, 020 and 110, exactly as that table gives them. The author repeats the search of section 9.4 first; a complete `StepResult` literal that main has gained since gets the same line. At c022798 the search has 25 hits, of which 11 are complete literals; the compiler is the last word, because a literal that the search misses fails with a missing field as soon as the member exists. Under “Acceptance tests” in `notes.md` the author lists the files of the new folder and the three changed files, for the freeze check of the main session, and records line 1 of section 9.1 as what it is: the expected set of optional members of case 44 of 012 for `StepResult`.

Conventions for the tests:

- All names come from `pero_contracts::state`; the base types come from the crate root. `ts("…")` stands for `"…".parse::<Timestamp>().unwrap()`, and “version 2” for `FormatVersion::new(2).unwrap()`.
- **One literal.** The target holds exactly one complete `StepResult` struct literal, in one helper that takes what differs between the values. Every value of the cases is built through it, so a later member of `StepResult` changes one line of this target.
- “The value of X1” is the Rust value that section 6 describes. “The value of E4” is X1 with `log_stop: None`. “The value of C10” is the value of X2 with `log_stop: None`. The values of C11 and C12 are those that 012 describes, with `log_stop: None`: C11 is attempt 1 of `fetch`, started and ended at `2026-12-10T03:00:03Z`, `Exit::NotStarted { error: "No such file or directory (os error 2)" }`, no `stop`; C12 is attempt 1 of the key `notify_failed.1`, started at `2026-12-10T03:01:05.300Z`, ended at `2026-12-10T03:11:06Z`, `Exit::Exited { code: 143 }`, `stop: Some(StopCause::Requested)`.
- “The text of X1” is the indented example with the one line feed at the end; “X1 on one line”, “the text of X2” and “X2 indented” are the other three blocks of section 6. The texts of E4 (indented, with its line feed) and of C10, C11 and C12 (one line each) are copied from section 7 of 012 into the target.
- “X1 with …” and “X1 without …” mean: read the text of X1 as a `serde_json::Value`, set or remove the member, write it with `serde_json::to_vec`, and give the bytes to `StepResult::from_json`. Where a row says “in the text”, the change is made in the text itself, because a `Value` cannot hold it.
- “`Invalid`” means `Err(ReadError::Invalid { kind, .. })` with `kind` equal to `step result`, and “`Unsupported`” means `Err(ReadError::Unsupported { kind, source })` with that `kind`. Errors are matched with `matches!`, because `ReadError` has no `PartialEq`.
- “Valid” means that the validator which `jsonschema::validator_for` builds from the schema, taken as a `serde_json::Value`, accepts the document.
- No test gives an object in the place of the string of `log_stop` (specification, V2).
- No test has a `match` on `LogStopCause`; a value is compared with `==`. A second cause may be added before task 300-assembly is merged (specification, section 7) and would break a `match` that names every variant, and a wildcard arm does not pass the linter while the enum has one variant.
- The tests need no async runtime, no clock and no files.

## Skeleton

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 1 | The crate is built | A test file imports `LogStopCause`, `StepResult`, `StateFile`, `ReadError`, `WriteError`, `Exit`, `StopCause`, `StepKey` and `CommandList` from `pero_contracts::state`, and builds the value of X1 with a struct literal that names the nine fields in the order `format`, `run_id`, `step`, `attempt`, `started_at`, `ended_at`, `exit`, `stop`, `log_stop` | It compiles | I1, I2 | A |
| 2 | None | Read `StepResult::KIND` and `StepResult::FORMAT`; call `format_version()` on the value of X1 | `step result`; `FormatVersion::V1`; `FormatVersion::V1` | F1 | A |
| 3 | None | A generic function with the bounds `T: std::fmt::Debug + Clone + Copy + PartialEq + Eq + std::hash::Hash + Send + Sync + serde::Serialize + serde::de::DeserializeOwned + schemars::JsonSchema`, applied to `LogStopCause`; one with `T: std::fmt::Debug + Clone + PartialEq + Eq + Send + Sync + schemars::JsonSchema`, applied to `StepResult`; the item `const TEXT: &str = LogStopCause::WriteFailed.as_str();` | It compiles, and `TEXT` is `write_failed` | I3, V1 | A |

## Values

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 4 | `LogStopCause::WriteFailed` | `serde_json::to_string`, `as_str()` and `to_string()`; read the written text back | `"write_failed"` with the quotes; `write_failed` twice; `LogStopCause::WriteFailed` | V1 | A |
| 5 | None | Read `LogStopCause` from each of these twenty: `"Write_failed"`, `"WRITE_FAILED"`, `"WriteFailed"`, `"write failed"`, `"write-failed"`, `"writefailed"`, `"write_failed "` with a space at the end, `" write_failed"` with a space at the start, `"timeout"`, `"requested"`, `"capped"`, `""`, `5`, `0`, `1.5`, `true`, `false`, `null`, `["write_failed"]`, `[]` | Twenty errors | V2 | A |

## Writing

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 6 | The values of E4, C10, C11 and C12, each with `log_stop: None` | `to_json` of the value of E4; `serde_json::to_string` of the other three; look for the text `log_stop` in the four outputs and in `to_json` of the other three | Exactly the text of E4; exactly the texts of C10, C11 and C12; the text `log_stop` is in none of the seven | W1 | A |
| 7 | The values of X1 and X2 | `to_json` and `serde_json::to_string` of each | The text of X1 and X1 on one line; X2 indented and the text of X2; each byte for byte | W2 | A |
| 8 | The values of X1 and X2; a second value of X1 built separately, and a clone of it | For X1 and X2: `from_json(&v.to_json())`, and compare `serde_json::from_slice::<serde_json::Value>(&v.to_json())` with `serde_json::to_value(&v)`. `to_json` of the three values of X1. Look at the bytes of X1 as text | An equal value, and two equal JSON values, for both. Three equal byte strings. The text starts with `{`, a line feed and `  "format": 1,`, ends with `  "log_stop": "write_failed"`, a line feed, `}` and one line feed, and holds no carriage return and no tab | W3 | A |
| 9 | The value of X1 and the value of E4, each with `format` set to version 2 | `to_json` of each | `Err(WriteError::WrongFormat { kind: "step result", found: 2, expected: 1 })` twice | W3, F1 | A |

## Reading

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 10 | The texts of E4, C10, C11 and C12 | `from_json` of each; `from_json` of X1 without `log_stop` and of X2 without `log_stop` | The values of E4, C10, C11 and C12; then the values of E4 and of C10. `log_stop` is `None` in all six | R1 | A |
| 11 | The texts of X1 and X2 | `from_json` of X1 with `log_stop` set to `null`, and of X2 with `log_stop` set to `null` | The value of E4; the value of C10 | R2 | A |
| 12 | The four texts of section 6 and the text with the members in the opposite order | `from_json` of: the text of X1; X1 on one line; the text of X2; X2 indented; the opposite order; the text of X1 with every line feed replaced by a carriage return and a line feed | The value of X1, twice; the value of X2, twice; the value of X1, twice | R3 | A |
| 13 | The text of X1 | `from_json` of X1 with `log_stop` set to each of these sixteen: `"disk_full"`, `"Write_failed"`, `"WRITE_FAILED"`, `"write failed"`, `"write_failed "` with a space at the end, `"timeout"`, `"requested"`, `"capped"`, `""`, `5`, `0`, `1.5`, `true`, `false`, `["write_failed"]`, `[]` | `Invalid` sixteen times, and `std::error::Error::source` of each error is `Some` | R4 | A |
| 14 | The text of X1 | In the text, replace `"log_stop": "write_failed"` by `"log_stop": "write_failed", "log_stop": "write_failed"`; and, in another input, by `"log_stop": null, "log_stop": "write_failed"`. `from_json` of each | `Invalid` twice | R4 | A |
| 15 | The text of X1 | `from_json` of X1 with `format` set to 2; with `format` set to 4294967295; of the text `{"format":2,"log_stop":5}`; of X1 with `format` set to 0 | `Unsupported` with `source` equal to `FormatVersionError::Unsupported { found: 2, newest: 1 }`; the same with `found: 4294967295`; the same with `found: 2`; `Invalid` | R5, F1 | A |
| 16 | The text of X1 | `from_json` of X1 with a new member set to `"write_failed"`, the member named `log`, `log_stopped`, `logStop` and `log_stop_cause` in turn | `Invalid` four times | R6 | A |
| 17 | The text of X1 | `from_json` of every prefix of the text that is shorter than the text without its final line feed, 288 inputs; and of the text of X1 with, in the text, `"write_failed"` after `"log_stop": ` replaced by 100 000 times `[` and 100 000 times `]` | Every call returns. 288 errors; then `Invalid`. No call overflows the stack | R7 | A |

## Schemas

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 18 | None | `schemars::schema_for!(StepResult)`, as a JSON value | `type` is `object`; `additionalProperties` is `false`; `required`, as a set, is `format`, `run_id`, `step`, `attempt`, `started_at`, `ended_at`, `exit`; the names in `properties`, as a set, are those seven, `stop` and `log_stop` | S1 | A |
| 19 | The schema of case 18 | Ask whether each of these is valid: the texts of X1, X2, E4, C10, C11 and C12, each read as a JSON value; X1 without `log_stop`; X1 with `log_stop` set to `null`. Then X1 with `log_stop` set to each of the sixteen values of case 13; X1 with each of the four members of case 16; X1 without `exit` | Valid, eight times. Not valid, twenty-one times | S2 | A |
| 20 | None | `schemars::schema_for!(LogStopCause)`, as a JSON value. Collect the strings it names: when the root has a `oneOf` list, the strings of `enum` and of `const` of every entry; otherwise the strings of `enum` of the root. Ask whether `"write_failed"`, `"x"`, `null` and `5` are valid | The root, or every entry of `oneOf`, has `type` `string` and an `enum` or a `const`. The collected strings are `write_failed`, once. Valid; not valid three times | S3 | A |

## Unit tests

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 21 | The unit test of the texts of the plain enums in `step.rs` | Add `LogStopCause` to it: `assert_texts(LogStopCause::ALL, LogStopCause::as_str)`, and `ALL` has one element | The JSON text, `as_str` and `Display` agree, and the text reads back as the value | V1 | U |
| 22 | The unit test `a_step_result_leaves_out_the_stop_cause`, whose complete literal gets `log_stop: None,` | Keep its two checks. Add: `to_json` of that value with `stop: Some(StopCause::Requested)` and `log_stop: Some(LogStopCause::WriteFailed)`; `from_json` of the bytes | The JSON without the member is the text of main, unchanged. The new bytes end with `  },`, a line feed, `  "stop": "requested",`, a line feed, `  "log_stop": "write_failed"`, a line feed, `}` and a line feed. The value reads back equal | W1, W2 | U |
| 23 | The unit test of the schemas in `step.rs` | Add: the schema of `StepResult` has `properties.log_stop`, and its `required` list does not hold `log_stop` | Both hold | S1 | U |

## Read by the reviewer

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 24 | The local diff of `crates/pero-contracts/` | Read it | Two files, `src/state/step.rs` and `src/state/mod.rs`. The enum stands directly after `StopCause` and its `enum_text!`, with the derives and the `serde` attribute of section 4, and gets `as_str` and `Display` from `enum_text!`. The member is declared last, with `#[serde(default, skip_serializing_if = "Option::is_none")]`. The three documentation comments are those of section 4, word for word and line for line. `mod.rs` adds `LogStopCause` to the names re-exported from `step`. `src/lib.rs`, `src/state/file.rs`, `src/state/text.rs` and the manifest are not in the diff | I1, I2, K1, F1 | R |
| 25 | The same diff | Look for any other changed type | None: `Attempt`, `StepState`, `Exit`, `StopCause` and every other type of `state` are as on main, and no file of `src/api/`, `src/workflow/` or `src/step_log/` and no base file is in the diff | I4 | R |
| 26 | The three comments in `step.rs` | Hold them against M1 to M5 of the specification | They say that the member is present when the wrapper gave the log up, with the cause, and absent otherwise and when there is no log. No comment names a file or a folder of the data root, the cap, or a feature of a later wave, and none says that anything checks the member | M1, M2, M3, M4, M5 | R |
| 27 | The local diff of `crates/` outside `crates/pero-contracts/` | Read every hunk | Each hunk adds one line `log_stop: None,` directly after the line of the `stop` member of a complete `StepResult` literal: in `crates/pero-wrapper/src/command.rs`, `crates/pero-wrapper/src/tests/real.rs`, `crates/pero-wrapper/src/tests/listeners.rs` and `crates/pero/src/engine.rs`, and in every further literal that the search of section 9.4 finds. Nothing else changes. `command.rs` does not name `LogStopCause`: the wrapper sets nothing | K2, M6 | R |
| 28 | `tasks/012-contracts-state/spec.md` in the task worktree, and its local diff | Read the twelve places of section 8 of the specification | T1 to T12 stand at their places, character for character: the pointer line directly under line 3, with an empty line before and after it; the seven rows and items T2, T12, T3, T4, T9, T10 and T11 with their marks; the eleven lines of T5 and the five of T6 in the code block of section 5.5, T6 indented by four spaces; the line of T7 between the block and the heading of 5.6; the paragraph of T8 between the table of V1 and V2. T2 names the merge of task 300-assembly into main as the end of what it allows, the nine kinds of document, the condition “when every document written before the addition still reads, as the same value”, and the file `tasks/300-assembly/spec.md`. The first sentence of V1 and its table, the examples of section 7 and every other line are as on main. `tasks/012-contracts-state/test-cases.md` is not in the diff | Q1, Q2, F2 | R |
| 29 | The local diff of `tests/acceptance/` | Read it | The new folder `tests/acceptance/tests/contracts_step_log_state/`, and the seven lines of section 9.1 in `contracts_state/examples.rs`, `skeleton/harness.rs` and `state_runs/support.rs`: at line 110 of `examples.rs` one removed line `    ["stop"]` and one added line `    ["stop", "log_stop"]`, and six added lines `        log_stop: None,`, each directly after the `stop` line of its literal, with its indentation. Further lines only by section 9.4, for a literal that main gained. One expected value of a frozen case is changed, by the line of the list: the set of optional members that case 44 of 012 expects for `StepResult` gains `log_stop`, as T9 amends D1 of 012. The six literal lines change no expected value. `tests/acceptance/Cargo.toml` is not in the diff | K3 | R |
| 30 | The local diff of `step.rs` | Look at the comments and attributes of the members of `StepResult` other than `log_stop`, and of `Exit` and `StopCause` | None is changed. So the schema of `StepResult` differs from that of main by the property `log_stop` and the definition `LogStopCause` only, as the design measured (`notes.md`), and no schema of another type changes | S4 | R |
| 31 | The specification, section 7, and `notes.md` of the design | Read what a build from before this task does with X1, and what ends the window of S2 of 012 | The design measured the first with the type of main: `Invalid`, with a source that names the unknown field `log_stop`; E4 reads. The diff of this task adds no second version and no code that reads one. The window ends with the merge of task 300-assembly into main, an event that case 39 checks; the task branch holds no folder `tasks/300-assembly/` | F2, F3 | R |
| 32 | The new acceptance target | Read how it builds its values | One complete `StepResult` literal, in one helper. No test gives an object for `log_stop`. No test has a `match` on `LogStopCause`. No test asserts that `Attempt` or an API type lacks a member named `log_stop`, so that the task of section 12 changes no line of this target | Conventions above; specification, section 12 | R |

## Commands

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 33 | The task worktree, on the task branch | `scripts/check.sh` | It exits with 0 | K4 | C |
| 34 | The same | `cargo test -p pero-acceptance --test contracts_step_log_state --test contracts_state --test skeleton --test state_runs` | All four targets pass: the new one, and the three whose frozen files gained a line | K3, W1 | C |
| 35 | The same | `git diff -U0 main...HEAD -- crates ':!crates/pero-contracts' \| grep -E '^[+-]' \| grep -vE '^(\+\+\+\|---) ' \| grep -vE '^\+[[:space:]]+log_stop: None,$'`; then the same without the last `grep`, counted with `grep -c .` | The first prints nothing. The second prints 4, or the number of complete `StepResult` literals that `grep -rn "StepResult {" crates --include="*.rs"` finds outside `crates/pero-contracts/` when main has gained one | K2 | C |
| 36 | The same | `git diff -U0 main...HEAD -- tests/acceptance ':!tests/acceptance/tests/contracts_step_log_state' \| grep -E '^[+-]' \| grep -vE '^(\+\+\+\|---) '` | One line `-    ["stop"]`, one line `+    ["stop", "log_stop"]`, and six lines `+        log_stop: None,`; one more of the last for each literal that main gained in a frozen file | K3 | C |
| 37 | The same | `git diff -U0 main...HEAD -- tasks/012-contracts-state/spec.md \| grep -c '^@@'`; `git diff --numstat main...HEAD -- tasks/012-contracts-state/spec.md`; `git diff --quiet main...HEAD -- tasks/012-contracts-state/test-cases.md` | 11; 29 added and 7 removed lines; the last command exits with 0 | Q1, Q2 | C |
| 38 | The same | `git diff --stat main...HEAD`; `git diff --quiet main...HEAD -- Cargo.toml Cargo.lock 'crates/*/Cargo.toml' tests/acceptance/Cargo.toml CLAUDE.md docs/concept.md docs/later.md` | Only the files of section 11 of the specification; the second command exits with 0 | K1, K5 | C |
| 39 | The same | `git cat-file -e main:tasks/300-assembly/spec.md`; `git cat-file -e HEAD:tasks/300-assembly/spec.md` | Each exits with a status that is not 0, and git says that the path does not exist. So task 300-assembly is not merged, and 019 is merged inside the window that T2 gives S2 of 012 | F2 | C |

In the commands of cases 35, 36 and 37 a `\|` stands for the pipe or for the bar of the pattern; the table needs the backslash, the shell does not.

## Coverage

| Statements | Cases |
| --- | --- |
| I1, I2 | 1, 24 |
| I3 | 3 |
| I4 | 25 |
| V1 | 3, 4, 21 |
| V2 | 5 |
| W1 | 6, 22, 34 |
| W2 | 7, 22 |
| W3 | 8, 9 |
| R1, R2 | 10, 11 |
| R3 | 12 |
| R4 | 13, 14 |
| R5 | 15 |
| R6 | 16 |
| R7 | 17 |
| S1 | 18, 23 |
| S2, S3 | 19, 20 |
| S4 | 30 |
| M1 to M5 | 26. The type checks none of them; the tests of the writer are those of 123 |
| M6 | 27 |
| M7, L1, L2 | None: they say what is not known and what is not built |
| F1 | 2, 9, 15, 24 |
| F2 | 28, 31, 39 |
| F3 | 31 |
| Q1, Q2 | 28, 37 |
| K1, K5 | 24, 38 |
| K2 | 27, 35 |
| K3 | 29, 34, 36 |
| K4 | 33 |

## Counts

39 cases: 20 of kind A (1 to 20), 3 of kind U (21 to 23), 9 of kind R (24 to 32), 7 of kind C (33 to 39).
