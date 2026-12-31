Verdict: approved

# 032-contracts-run-source-root: code review 1

Reviewed: the task branch at `2063a48` against main `40cd2fb`, as the local diff `git diff main...HEAD`: 36 files, 3 326 insertions, 3 deletions. Read with it: `spec.md`, `test-cases.md`, `design-review-1.md` and `notes.md` of the task, the specification of 012 on main and on the branch, the concept (“Spaces and sources”, “Parameters, context and variables”) and `CLAUDE.md`.

No P0, P1 or P2 finding. Two P3 findings for the backlog (section 9), and one note for the main session (section 10).

`scripts/check.sh` is green on macOS: exit status 0, 79 test programs, 3 965 tests passed, 0 failed, 0 ignored. The lint for the Linux target is clean. The frozen acceptance tests are unchanged since `386978b`.

## 1. The member

**As section 4.1 gives it, in every character.** The whole code block of section 4.1 (the comment of the type, the derives, `deny_unknown_fields`, the fifteen members with their comments) stands in `crates/pero-contracts/src/state/run.rs` exactly once, compared by a script and not by eye. So:

| Asked | Found |
| --- | --- |
| Place | Declared last, after `vars` (line 148) |
| Type | `Option<String>`, public; no base type (`CLAUDE.md`, “Paths”) |
| Attributes | `#[serde(default, skip_serializing_if = "Option::is_none")]`, the form of `RunState::ended_at` in the same file (`CLAUDE.md`, “Contracts”: an `Option` that is left out when empty) |
| Comment | The five lines of section 4.1 |
| Format version | `state_file!(RunContext, "run context")` is untouched; `FORMAT` is version 1 and `KIND` is `run context` (F1, case 2) |
| `deny_unknown_fields` | Still on the type; the six near names and the member inside `trigger` are refused (cases 19 and 20, and the third assertion of the unit case 45) |
| Nothing else in the crate | The diff of `crates/pero-contracts` is `src/state/run.rs` alone, 86 added lines and none removed: seven lines of the member, one line in `context()`, three unit tests. No line of `src/api/`, `src/lib.rs` or `src/state/mod.rs` (V2) |

**Absent and `null` both read as `None`** (R1, R2): cases 10 and 11 and the unit case 45 pass, and each fails under the fault that breaks it (section 7).

**A context without the member has the bytes of main’s type.** Measured with the real types, not only against the texts: one probe program was built twice, against `pero-contracts` of main `40cd2fb` and against the crate of the branch, and fed the texts of the specifications, taken from their fenced blocks.

| Text | Type of main | Type of the branch |
| --- | --- | --- |
| The text of E1 of 012, 753 bytes | Reads; `to_json` 753 bytes, one line 607 bytes | The same bytes, both |
| The line of C3, 449 bytes | Reads; `to_json` 546 bytes, one line 449 bytes | The same bytes, both |
| The text and the line of X1 (802, 652), the text and the line of X2 (589, 488) | `ReadError::Invalid`, kind `run context`, source “unknown field `source_root`, expected one of `format`, …, `vars`” | Reads, and is written back as the input |
| X2N, the member as `null`, 468 bytes | `ReadError::Invalid`, the same source | Reads as C3: 546 and 449 bytes |

That is W1, R1, R11 and both halves of F3.

**The generated schema** (S1, section 10). Of main: 14 properties, 14 required. Of the branch: 15 properties, 14 required, `additionalProperties` `false`. With the property `source_root` set aside the schema of the branch equals the schema of main as a JSON value, and the property equals the JSON of section 10: a description and `"type": ["string", "null"]`. No schema is stored in the repository.

## 2. The nine forced lines

**Each is forced, there are exactly nine, and no other line outside the contracts crate changed.**

- In a scratch copy with the nine lines taken out, `cargo check --workspace --all-targets --keep-going` fails with E0063, “missing field `source_root`”, at these sites and at no other, in two rounds because `pero` builds only when `pero-api` does: `pero-contracts/src/state/run.rs:176`; `pero-api/src/stub/runs.rs:311` and `src/tests.rs:533`; `pero-state/src/file/tests.rs:124`, `history/tests.rs:215`, `logs/tests.rs:77`, `prune/tests.rs:350`; `pero/src/backend.rs:245` and `src/tests.rs:202`. With the lines the workspace builds without a warning.
- The diff of `crates/pero-api`, `crates/pero-state` and `crates/pero` against main is eight changed lines, all of them an added `source_root: None,` (counted on the patch). Each stands directly after the `vars` line of its literal with its indentation: sixteen spaces in `stub/runs.rs`, twelve in `backend.rs` and in `run.rs`, eight in the six others (K1, section 11).
- **Both product sites write `None`:** `RunSeed::new` (`crates/pero-api/src/stub/runs.rs:328`) and the stub backend (`crates/pero/src/backend.rs:260`). No function was added to the stub (B1, D9). In `crates/pero` the text `source_root` stands in two lines only, so the crate reads the member of no record and of no context (K2).
- `pero-state` changes in four unit test files, one line each, and in no product code (K4).

## 3. The three unit tests

Each tests what its name says, and each fails under the faults that its name speaks of (section 7).

| Case | Test in `run.rs` | Fails under |
| --- | --- | --- |
| 43 | The unit tests of main, unchanged: the diff removes no line of the file. 167 tests pass, the 164 of main and three new | |
| 44 | `a_context_writes_the_source_root_last_and_reads_it_back` (line 309). It asserts more than the case asks: the text ends with the `vars` line, the member line and the brace; a context without the member is written without the name and reads back | The member declared before `vars`; never written; read and dropped; an absent member written as `null` or as the empty text |
| 45 | `a_context_reads_null_as_no_source_root_and_refuses_other_values_and_names` (line 331) | `null` refused; `null` read as the empty text; a number read as absent; the alias `sourceRoot` |
| Survivor 1 | `a_context_keeps_the_letter_case_of_the_source_root` (line 363) | The text written in lower case, in ASCII lower case only, and read in lower case |

**The test for the lower-case survivor does fail under that fault.** Seeded in the scratch copy: with the text written through `to_lowercase` the 33 cases of the acceptance target still pass, the 50 of `contracts_state` pass, and of the 167 unit tests one fails, this one, at its first assertion (`run.rs:369`, on the line that `serde_json::to_string` gives). The same holds for `to_ascii_lowercase` on writing and for lower case on reading. The test is one more than the unit cases of `test-cases.md`; it is in the file the task owns and checks W3 and R4, and it is no behaviour of the product.

The unit tests wait for nothing, use no network and no file.

## 4. Survivor 2, the stub backend

**Confirmed.** With `source_root: Some(space_dir.clone())` at `crates/pero/src/backend.rs:260` of the scratch copy, `cargo test -p pero` gives 32 passed and 1 failed: `a_run_is_recorded_before_the_answer_and_before_its_task_runs` (`crates/pero/src/tests.rs:619`). It compares every file of the data root with expected bytes, and for `context.json` these are `to_json` of the context of `at_creation`, which has `source_root: None` by the forced line. No new test was needed.

## 5. The amendments T1 to T5

**Exactly the five, and nothing else.** A script took the seven fenced texts of section 8, checked that each old text and each anchor stands in the 012 specification of main once and at the stated line (7, 59, 308, 318 to 320, 693), applied the five edits to the file of main and compared the result with the file of the branch: equal, byte for byte (72 299 bytes on main, 73 525 on the branch; ten lines added and two replaced).

- T1 is the pointer paragraph under the paragraph of 024, with an empty line on each side.
- T2 and T5 carry their marks, “(text of 032: this last clause)” and “(of 032)”.
- T3 is the five comment lines of section 4.1 and the member, inside the code block; its mark is T4, the line under the block.
- No other specification of a merged task changes: under `tasks/` the diff holds `012-contracts-state/spec.md` and the folder of 032 only.

## 6. The command cases and the reading cases

**Cases 34 to 42,** as the notes of development record them, and as found here:

| Case | Found |
| --- | --- |
| 34 | Run alone and first in the worktree: 1 passed, 0 failed, 46 filtered out |
| 35 | Inside the check: 33 passed, 0 failed, 0 ignored; one test for each case number from 1 to 33 |
| 36 | Inside the check: `contracts_state` 50 passed, with case 44 of 012 `ok` |
| 37 | Inside the check, 0 failed in each: `skeleton` 43, `state_runs` 76, `state_logs` 67, `state_prune` 73, `state_history` 62, `state_commands` 66, `ops_prune` 93, `ops_wire_prune` 47, `contracts_api` 85, `api_stub_runs` 40, `api_stub_log` 42; also `contracts_attempt_log_stop` 39 |
| 38 | `scripts/check.sh`: exit status 0, 3 965 passed. Unit tests: `pero-contracts` 167, `pero-api` 105, `pero-state` 151, `pero` 33 |
| 39 | The search of section 9.4: 53 hits, 12 in the new target and 41 outside it. Twenty complete literals, nineteen outside the new target; each names `source_root: None,` directly after its `vars` line with the same indentation (checked by a script). Five literals with `..`, one declaration, 27 signatures |
| 40 | No output |
| 41 | 21 files, 1 772 insertions, 1 deletion: the twelve files of the new folder and the nine files of section 9.1 |
| 42 | Both commands fail with status 128 |

The notes are right in every number. Cases 36 and 37 ran inside the check and not as commands of their own, by the developer and here; they are of kind C and the integration tester’s.

**Cases 46 to 50,** the reviewer’s:

| Case | Result |
| --- | --- |
| 46 | Passed: sections 1 and 3 above |
| 47 | Passed: section 2 above |
| 48 | Passed: section 5 above |
| 49 | Passed: the diff of the nine files is ten added lines `source_root: None,` and line 73 of `contracts_state/examples.rs`, `[]` to `["source_root"]`. `git diff --exit-code 386978b HEAD -- tests/acceptance/` exits 0, so development changed no file there |
| 50 | Passed: the 36 files are the nine of `crates/`, the 012 specification, the section of the task in `docs/open-questions.md`, the folder of the task, the twelve files of the new target and the nine frozen files. No manifest and no lock file (K3) |

## 7. Deliberate faults

Seeded in a scratch copy of the branch, never in a file of the worktree. The member has no code of its own, so a fault of the text is a pair of scratch functions behind `serialize_with` and `deserialize_with`, chosen at run time; with no fault chosen the 258 tests of the four programs below pass, schema cases included. Each run is the unit tests of `pero-contracts` (167), the acceptance targets `contracts_run_source_root` (33) and `contracts_state` (50) and the unit tests of the harness (8), unless the row says otherwise.

**28 faults: 22 are caught, 6 survive.** Five of the six are faults of taste (finding 1), and one changes nothing that can be observed.

Faults of the text, 18:

| Fault | Failed acceptance cases | Failed unit tests of `run.rs` |
| --- | --- | --- |
| Written in lower case (survivor 1 of the acceptance step) | None | The letter-case test |
| Written in ASCII lower case | None | The letter-case test |
| Read in lower case | None | The letter-case test |
| Written in upper case | 5, 6, 7, 13, 14, 24, 30, 31, 32 | The letter-case test, case 44 |
| **`//` written as `/`** | **None: survives** | **None** |
| **`//` read as `/`** | **None: survives** | **None** |
| **`/./` written as `/`** | **None: survives** | **None** |
| **A final line feed dropped on writing** | **None: survives** | **None** |
| **A text with a `..` segment refused on reading** | **None: survives** | **None** |
| The letter U+00EB written as two characters | 7, 24, 31 | None |
| The same on reading | 15, 24, 31 | None |
| Cut at the character U+0000 on writing | 8, 14 | None |
| An absent member written as the empty text | 3, 4, 24, 29, 33; of 012 the cases 4, 6, 7, 10, 26 | Case 44 and three tests of main |
| The empty text refused on reading | 14 | None |
| A tab read as a space | 15, 24, 31 | None |
| U+202E dropped on reading | 15, 24, 31 | None |
| A backslash read as a slash | 15, 24, 31 | None |
| `null` read as the empty text | 11 | Case 45 |

Faults that the acceptance step had seeded against its target, repeated here for the answer of the unit tests, 7:

| Fault | Failed acceptance cases | Failed unit tests of `run.rs` |
| --- | --- | --- |
| A value that is no string reads as absent | 16 | Case 45 |
| `null` refused | 11 | Case 45 |
| The member never written | 5, 6, 7, 8, 13, 14, 24, 30, 31, 32 | Case 44, the letter-case test |
| The member read and dropped | 12, 13, 14, 15, 22, 24, 30, 31, 32 | Case 44, the letter-case test |
| The member declared before `vars` | Not run | Case 44, the letter-case test |
| `skip_serializing_if` removed | Not run | Case 44, `an_empty_context_writes_empty_maps_inline` |
| `alias = "sourceRoot"` | Not run | Case 45 |

Faults of the declaration and outside the type, 3:

| Fault | Result |
| --- | --- |
| `default` removed from the attribute | **Survives**, and rightly: serde reads an absent `Option` as `None` without it, and the cases of the schema (25, 26, case 44 of 012) pass. The attribute is the text of section 4.1 and the form of `ended_at`; no finding |
| `RunDetail` gains the member and `RunDetail::new` copies it, run with `contracts_api` too | Cases 27 and 28 fail (S3, V1). The 85 cases of `contracts_api` pass |
| The stub backend of `pero` writes `Some` (survivor 2 of the acceptance step), run as `cargo test -p pero` | One unit test of `pero` fails (section 4) |

**Single cover.** Five of the 22 are caught by one test alone. The three lower-case faults are caught by the letter-case unit test and by no acceptance case: no text of the specification has an upper-case letter. The empty text refused on reading is caught by case 14 alone, and the fault of the stub backend by one unit test of `pero`.

## 8. Linux

Nothing of this task has run on Linux except the lint for the Linux target, which is clean here as it was for the acceptance step and for development.

The change has nothing that depends on the platform: one member with derived reading and writing, and nine literals. The four store cases of the new target use one temporary folder each, resolved with `canonicalize`, and no process, clock or socket. So **the whole workspace once on Linux is enough for integration**: `scripts/check.sh` there, with case 34 alone and first as `test-cases.md` asks. No case of this task needs a second run or a special setup.

## 9. Findings

1. **P3. Five faults that normalise the text as a path pass every test.** `crates/pero-contracts/src/state/run.rs:364`, the one text of the letter-case test, and the ten texts of R4 (`tests/acceptance/tests/contracts_run_source_root/examples.rs:118`, frozen). Against R4 (“nothing is trimmed and nothing is normalised”) and W3 (“nothing of it is changed”). No text of the specification or of a test holds `//`, `/./`, a `..` segment or a line feed at its end, so a writer or a reader that collapses, resolves or refuses them is not told apart from one that does not. The member has no code that could do it today. One text such as `/srv//pero/./a/../b` with a line feed at its end, in the unit test of line 363, would hold all five; it needs no change of a frozen file.
2. **P3. Two counts in `notes.md`, section “Acceptance tests”, are off.** Against `CLAUDE.md`, “Process” (the acceptance test author leaves a list of the tests in `notes.md`). (a) “four literals with `..`; seven signatures” in the new target: there are three literals with `..` (`examples.rs`, lines 63, 72 and 86) and eight signatures; the twelve hits are right. (b) “95 test programs” at step 8: that is the number of lines that begin with `test result:`, and 15 of them are tests of modules named `result`; the run had 80 test programs, the 79 of the workspace and the scratch probe. The numbers of tests are right.

## 10. For the main session

- **Not a finding against development:** `design-review-1.md`, line 130, names its scratch folder by an absolute path of the machine, with the account name in it. Main holds such paths in other task folders already. It goes to the pull request with the branch unless the person wants it changed.
- The trial merges of the branch with `task/030-contracts-reload-open-points` and with `task/028-platform-link-walk` are clean (`git merge-tree --write-tree`), and the search of section 9.4 has no new hit on either branch: 41 on 030, 39 on 028, which stands on an older main.

## 11. What was run, and what was not

All on macOS, with `--locked`. Nothing ran in the main checkout, no `pero` binary was started by hand, and nothing was pushed.

| Where | Command | Result |
| --- | --- | --- |
| Worktree | `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first | 1 passed |
| Worktree | `scripts/check.sh`, once | Exit 0; 79 test programs, 3 965 passed, 0 failed, 0 ignored |
| Worktree | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Exit 0, no warning |
| Scratch copy of the branch | The four test programs with no fault, twice | 258 passed each time |
| Scratch copy | 18 runs with a fault of the text, 4 with a repeated fault | Section 7 |
| Scratch copy | `cargo test -p pero-contracts --lib` with each of three declaration faults; the four programs with `default` removed; the same and `contracts_api` with the fault of `RunDetail`; `cargo test -p pero` with the fault of the stub backend | Section 7 |
| Scratch copy | `cargo check --workspace --all-targets --keep-going` without the nine lines, two rounds | Nine sites, E0063 |
| Scratch copy and a copy of `pero-contracts` of main | The probe program, once each | Section 1 |
| Both scratch folders | `cargo clean` | 3.1 GiB and 277 MiB removed |

Not run: anything on Linux but the lint; Docker; `scripts/check.sh` in the scratch copy; the cases 36 and 37 as commands of their own; the three repeated declaration faults against the acceptance target, which the acceptance step had run; the acceptance target `skeleton` under the fault of the stub backend, which the acceptance step found passing.

`ls -d ~/.pero` at the start and at the end: no such folder. `df -h /System/Volumes/Data`: 94 GiB free at the start, 91 GiB at the end.

## Leftovers

Inside the git-ignored `target/` of the worktree, in `target/cr1-032/`, 49 MB, for the person to delete; the build output of both scratch folders was removed with `cargo clean`:

- `ws.tar` and `ws/`: the scratch copy of the branch, with the scratch files `crates/pero-contracts/src/state/cr1_fault.rs` and `crates/pero-contracts/examples/cr1_probe.rs`, and with seven of the nine forced lines taken out by the last experiment. It is no model of anything.
- `old.tar` and `old/`: `pero-contracts` of main with the same probe.
- `texts/` and `out/`: the texts of the specifications and what the probes wrote.
- Seven scripts `*.py`, `cr1_probe.rs`, two patch files, the 012 specification of main, and 43 output files `*.out`.

The build output in `target/` of the worktree is that of the check. Nothing was written into the scratch folder of another session, and nothing outside the worktree.
