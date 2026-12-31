Verdict: approved

# 024-contracts-attempt-log-stop: code review 1

Reviewed: the branch `task/024-contracts-attempt-log-stop` at 153e54e against main 666bd27, as the local diff `git diff origin/main...HEAD` (the merge base is 666bd27). No P0, P1 or P2 finding. Four P3 findings for the backlog, in the section “Findings”; none asks for a change in this task.

Nothing was taken on the word of the notes. `scripts/check.sh` and the lint for the Linux target were run in the worktree, and 25 faults were seeded one at a time in a scratch copy of the branch and run against the unit tests and the acceptance targets. “Measured” below means measured there; the section “What was run” has the commands.

## Findings

All P3.

1. **P3. One assertion of a new unit test examines a constant and no code.** `crates/pero-contracts/src/state/step.rs`, line 361, `assert!(!STATE.contains("log_stop"))`, under the comment “Without the member the text is that of before”; against `test-cases.md`, cases 48 and 49 (W1). `STATE` is a text of the test, so no fault of the code can fail the line. W1 is held all the same: by the older test `a_step_state_is_written_in_the_declared_order_and_reads_back` of the same file (fault m02 below fails it) and by the acceptance cases 3, 4, 7, 21 and 37. For the backlog: drop the line, or assert on what `serde_json::to_string(&state())` gives.
2. **P3. No unit test of `pero-contracts` holds the schema of the new member.** `crates/pero-contracts/src/state/step.rs`, the test `the_schemas_are_closed_and_inline_the_step_key` (line 589), against S1 of the specification. Measured: with `#[schemars(skip)]` on the member all 164 unit tests of the crate pass; only the acceptance layer fails (cases 23 to 26, 30 and 31, and case 45 of 012). The same test asserts `properties.log_stop` for `StepResult` and not for `Attempt`. It is no departure: `test-cases.md` asks for no unit case of the schema (cases 48 to 52). For the backlog: one assertion beside the one of `StepResult`.
3. **P3. K2 is held by reading alone.** `crates/pero/src/engine.rs`, `end_attempt` (line 160), against K2 and D8 of the specification. Measured: with `attempt.log_stop = result.log_stop;` in the arm of a usable result, case 67 of 233, the 33 unit tests of the crate `pero` and the 43 tests of the target `skeleton` all pass. This is as designed: K2 has the reading case 55 and no other, K1 forbids the developer a test in the crate `pero`, and the stub engine leaves with 300. Read here, K2 holds (section 2). Nothing to change in this task; 200 owes the tests of E6, and until they exist no test in the workspace tells a copying engine from one that does not copy.
4. **P3. An object in the place of the text, carried over from design review 1, finding 1.** `crates/pero-contracts/src/state/step.rs`, line 173, against R4 and the first sentence of S2 of the specification, read with F15 of 012 and V2 of 019. Measured on the branch: `"log_stop":{"write_failed":null}` reads as `Some(WriteFailed)` through `serde_json::from_str::<Attempt>` and through `StepState::from_json`, and the schemas of `Attempt` and of `StepState` refuse it; every other object that was tried is an error for both (`{"write_failed":[]}`, `{"write_failed":{}}`, `{"write_failed":"x"}`, `{"capped":null}`, `{}`). No test of any layer gives an object: a reader that reads every object as no member passes everything (fault m07c). No text that this branch adds claims more than R4 and S2 already do: the comment of the member, the two unit tests, the texts T1 to T7 and the notes of the development say nothing about an object. It is no fault of the code, which derives the reader as 4.1 asks. The finding stays open as the design review left it, for the wording of R4.

## 1. The specification against the code

**The member (section 4.1, I1).** The type `Attempt` of `crates/pero-contracts/src/state/step.rs`, lines 139 to 174, is the code block of section 4.1 line for line, 36 lines, compared with `diff`: the name `log_stop`, the type `Option<LogStopCause>`, declared last after `process`, the five comment lines word for word, and `#[serde(default, skip_serializing_if = "Option::is_none")]`. The derives, `deny_unknown_fields` and the eight other members are unchanged. The longest line has 94 columns. No other item of `pero-contracts` changes: the diff of the crate is this one file, and `src/api/`, `src/lib.rs` and `src/state/mod.rs` are untouched.

**The setter (section 4.2, I2).** `crates/pero-api/src/stub/runs.rs`, lines 103 to 108: the comment, `#[must_use]`, `pub fn log_stop(mut self, cause: LogStopCause) -> AttemptSeed`, after `process`. Its body sets `self.attempt.log_stop = Some(cause)` and returns the seed. No check of a seed, no `SeedError`, no change of an answer.

**Statement by statement.** Every statement that code can hold has a passing test, and the faults of section 4 show that the tests are not empty.

| Statements | Held by | Result |
| --- | --- | --- |
| I1, I2 | The source; acceptance cases 1 and 33 | Hold |
| W1 to W4 | Cases 3 to 8; the unit tests of `step.rs` | Hold. The JSON with the member ends `…},"log_stop":"write_failed"}`, and without it is the bytes of before |
| R1 to R10 | Cases 9 to 22; the unit tests | Hold. `null` reads as `None`; another text, a number, a list, the member twice and the four near names are errors; R4 is read with finding 4 |
| S1 to S4 | Cases 23 to 26, 30, 31; case 45 of 012 | Hold. The shapes of `properties.log_stop` and of `$defs.LogStopCause` are those of section 10 (printed by a probe and compared by eye) |
| M1 to M5 | They bind the writer of a step state; 200 owns their tests | No code here sets the member from a result (section 2) |
| F1 | Case 2 | Holds |
| F2 | Section 9 below | The window is open |
| F3, F4 | Case 27; statements of the documents about a build from before 024 | Not code of this branch |
| V1 to V4 | Cases 28 to 32 and 36 to 38 | Hold. No line of `crates/pero-contracts/src/api/` changes |
| B1 to B4 | Cases 33 to 39; the three unit tests of `stub_runs.rs` | Hold (section 3) |
| Q1 | Section 5 below | Holds |
| K1 to K4 | Sections 2, 7 and 8 below | Hold |
| E1 to E6 | For 200 | Not built here, as the specification says |

**The reading cases 53 to 59 of `test-cases.md`,** which are this review's: all hold. Case 59: the diff has no file outside the table of section 11 of the specification: seven files under `crates/`, the section of the task in `docs/open-questions.md`, the two specifications, the task folder, the eleven files of the new target and seven frozen files with eight added lines and no removed line. No stored schema, no generated file, no `Cargo.toml`, no `Cargo.lock`, nothing of `crates/pero-dashboard/` or `crates/pero-wrapper/`.

## 2. The six one-line sites, and K2

Each is exactly one added line `log_stop: None,` directly after the line of the `process` member, with its indentation, and the file changes in nothing else:

| File | Line | Kind |
| --- | --- | --- |
| `crates/pero-state/src/file/logs/tests.rs` | 111 | Unit test, `att()` |
| `crates/pero-state/src/file/prune/tests.rs` | 405 | Unit test, `attempted()` |
| `crates/pero/src/engine.rs` | 99 | **Product code** of the stub engine, the literal of `run_step` |
| `crates/pero/src/engine.rs` | 276 | Unit test, `started()` |
| `crates/pero/src/tests.rs` | 723 | Unit test |
| `crates/pero/src/tests.rs` | 768 | Unit test |

**K2 holds.** The product literal of `engine.rs` writes `None`. `end_attempt` (lines 160 to 219) is unchanged and names `log_stop` nowhere: it reads `ended_at` and `exit` of the result and nothing else. The third `log_stop` of the file, line 290, is the member of a `StepResult` literal in a unit test, from 019.

**No code of the workspace writes the member with a value, outside tests and the stub of `pero-api`.** `grep -rn log_stop crates`: the only assignment of a value to `Attempt::log_stop` in product code is `crates/pero-api/src/stub/runs.rs`, line 106. `crates/pero-wrapper/src/command.rs`, line 252, sets `StepResult::log_stop`, the member of 019 that 123 fills. `crates/pero/src/backend.rs` writes a step state with `attempts: Vec::new()`. The search of section 9.4 of the specification has no complete literal of `pero_contracts::state::Attempt` without the line; the three hits in `crates/pero-config/src/links.rs` are the private type of that crate.

## 3. The setter of the stub

It stays in this pull request by the ruling of design review 1, section 4; the launch of this review says that the person confirmed the ruling on 2026-12-31. The code is the one assignment.

**The gap that the acceptance step recorded is closed by the developer’s unit test, and that was measured.** `the_setter_of_the_log_stop_changes_no_other_member_of_the_seed` fails for a setter that also clears `detail`, `signal`, `reason`, `exit_code` or `process`, that empties the log or removes it, and for five more faults (rows s01 to s12 of the table below: it fails in all twelve). For `detail`, `signal`, `reason` and `process`, and for a log that the setter creates where there was none, it is the unit layer alone that fails: the 39 acceptance cases pass, as the acceptance author said they would for `detail`.

## 4. Seeded faults

One fault at a time in the scratch copy `target/cr1-024/ws/` (a `git archive` of 153e54e), then the tests, then the pristine file back. After the series the copy was compared with the worktree (`diff -rq` of `crates` and of `tests`: the probe target and nothing else), and the whole set passed again on the restored copy.

**Layers.** Unit: `cargo test -p pero-contracts` (164 tests) and `cargo test -p pero-api` (105). Acceptance, new: `contracts_attempt_log_stop` (39). Acceptance, frozen targets of merged tasks: `contracts_state` (50), `contracts_api` (85), `contracts_step_log_state` (20), `api_stub_runs` (40), `api_stub_log` (42), `state_runs` (76), `state_logs` (67). A number is the number of an acceptance case. The unit tests are named: **U1** `an_attempt_writes_the_log_stop_last_and_reads_it_back`, **U2** `the_log_stop_of_an_attempt_is_read_strictly`, **U3** `the_setter_of_the_log_stop_sets_the_member_after_the_other_calls`, **U4** `the_setter_of_the_log_stop_changes_no_other_member_of_the_seed`, **U5** `equality_of_a_seed_of_an_attempt_takes_the_log_stop_in`; **O1** `a_step_state_is_written_in_the_declared_order_and_reads_back`, **O2** `a_step_state_is_read_strictly_at_every_level` and **O3** `a_key_that_occurs_twice_in_env_keeps_the_last_value` are tests of `step.rs` from before this task.

**The member** (`crates/pero-contracts/src/state/step.rs`). No unit test of `pero-api` failed for any of them.

| # | Fault | Unit | New target | Frozen targets |
| --- | --- | --- | --- | --- |
| m01 | The member is never written (`skip_serializing`) | U1, U2 | 4, 5, 6, 7, 21, 22, 28, 36, 39 | None |
| m02 | Written as `null` when absent: `skip_serializing_if` taken away (the two faults of the launch are one change) | O1 | 3, 4, 7, 21, 37 | `contracts_state` 4, 6, 7; `contracts_api` 53, 55; `api_stub_runs` 4, 5, 12, 31 to 35, 39; `api_stub_log` 1 |
| m03 | `null` is read as an error | U2 | 11, 27, 29 | None |
| m04 | Declared first | U1 | 4, 5, 6, 7, 21, 22, 28, 36, 39 | None |
| m05 | Declared before `process` | U1 | 4, 6, 7, 21 | None |
| m06 | Left out of the schema (`schemars(skip)`) | **None** | 23, 24, 25, 26, 30, 31 | `contracts_state` 45 |
| m07a | Another text (`"capped"`) is read as `None` | U2 | 14, 29 | None |
| m07b | A number is read as `None` | U2 | 14 | None |
| m07c | An object is read as `None` | **None** | **None** | **None** |
| m08 | A second spelling is accepted (`alias = "log_stopped"`) | U2 | 16, 29 | None |
| m09 | `deny_unknown_fields` lost on `Attempt` | O2, U2 | 16, 23, 24, 26, 29, 30 | `contracts_state` 17, 45 |
| m10 | Added by this review: the member is required on reading (R1) | O1, O3 | 9, 10, 12, 21, 29 | `contracts_api`, 10 cases; `contracts_state`, 7; `state_logs`, 63 of 67; `state_runs` 43 |

**The setter** (`crates/pero-api/src/stub/runs.rs`). `api_stub_runs` and `api_stub_log` passed for all of them; they do not call the setter.

| # | Fault: the setter sets the member and … | Unit | New target |
| --- | --- | --- | --- |
| s01 | clears `detail` | U4, U5 | **None** |
| s02 | clears `signal` | U4, U5 | **None** |
| s03 | clears `reason` | U4, U5 | **None** |
| s04 | clears `exit_code` | U3, U4, U5 | 33, 35, 36 |
| s05 | clears `process` | U4, U5 | **None** |
| s06 | empties the log | U3, U4, U5 | 34, 38 |
| s07 | removes the log | U3, U4, U5 | 34, 38 |
| s08 | does not set the member at all | U3, U4, U5 | 33, 35, 36, 39 |
| s09 | clears `ended_at` | U3, U4, U5 | 33, 36, 38 |
| s10 | states a `detail` where there was none | U3, U4 | 33, 36, 39 |
| s11 | creates a log where there was none | U4 | **None** |
| s12 | ends an attempt that has not ended | U4 | 39 |

**The stub engine** (`crates/pero/src/engine.rs`), the one fault that the rule of the loop allows in the crate `pero`.

| # | Fault | Case 67 of 233 | Unit, `pero` (33) | `skeleton` (43), new target (39) |
| --- | --- | --- | --- | --- |
| e01 | `end_attempt` copies `result.log_stop` into the attempt | Passed | **None failed** | **None failed** |

**Survivors.**

- **At every layer: m07c and e01.** Findings 4 and 3. Both are known and by design: an object is outside what the contract promises, and K2 is a reading case.
- **Caught by the unit layer alone: s01, s02, s03, s05, s11.** The seed of section 6 states none of these members and has a log, so the frozen cases cannot see them. The developer’s test U4 does.
- **Caught by the acceptance layer alone: m06.** Finding 2.
- **What the two new unit tests of `step.rs` do not hold by themselves:** W1 and R1 for a text without the member (m02, m10). The older tests O1 and O3 hold them, which is case 48 of `test-cases.md`.

## 5. The texts of 012 and 013

The branch differs from main in the two files by exactly the seven places T1 to T7, and by nothing else. Every added and every removed line was compared, as a whole line, with section 8 of the 024 specification (`grep -Fx`): each is there, the old texts as “Old”, the new ones as “New”.

- `tasks/012-contracts-state/spec.md`: 11 lines added, 3 removed. T1 (the pointer paragraph and its empty line, under the paragraph of 019), T2 (S8), T3 (six lines after `pub process: Option<ProcessRef>,` in the code block of 5.5), T4 (the line under the block), T5 (the row of `Attempt` in D1).
- `tasks/013-contracts-api/spec.md`: 3 lines added, 1 removed. T6 (the pointer paragraph and its empty line, under the paragraph of 021), T7 (B20).

Together 14 lines added and 4 removed (`git diff --numstat`). The launch of this review says 16 added; the count is 14, and the content is exact. No other specification and no test-cases file is edited.

## 6. Compatibility

- **A build with 024 reads every older step state as the same value.** The frozen examples of 012 pass unchanged in `contracts_state` (50 tests), and case 43 of 110 in `state_runs` (76). A probe read the text of E3, found `log_stop` `None` in every attempt, and wrote the same bytes back. Fault m10, a member that must be present, fails 88 tests in six test programs, so the statement is well held.
- **A build from before 024** refusing a document with the member (F3, F4, section 7 of the specification) is a statement of the documents. This branch has no code for it and needs none; case 27 keeps the decision visible with a struct of the test.

## 7. Code rules

- No `unwrap`, `expect` or `panic` outside tests: the product code of the change is the member, one literal line in `pero-api`, the setter and one literal line in `pero`.
- “Contracts” and “Serialization” of `CLAUDE.md`: the member is an `Option` that is left out when empty and for which `null` reads as absent; its name is `snake_case` and its one text a lower-case `snake_case` string; `deny_unknown_fields` stays on `Attempt` (fault m09 shows that tests hold it); no list, set or map is added, so no question of form arises; the type is the enum of 019 and not a bare string.
- `pero-contracts` does no input or output and gains no dependency. Nothing prints. The schema is generated.
- No manifest and no lock changes: `git diff --name-only origin/main...HEAD -- Cargo.lock Cargo.toml 'crates/*/Cargo.toml' tests/acceptance/Cargo.toml` prints nothing.
- The unit tests are in memory: no file, no network, no clock that moves, no process.
- The frozen acceptance tests are untouched by the developer: `git diff --exit-code e91f48f HEAD -- tests/acceptance/` exits 0. The eight lines in seven frozen files of merged tasks are those of section 9.1 of the specification, each approved in design review 1.
- Not touched, as the specification asks: `CLAUDE.md`, `docs/concept.md`, `docs/later.md`, `docs/kickoff.md`, `.claude/`, `scripts/`, `crates/pero-wrapper/`, `crates/pero-dashboard/`.

## 8. The check

- `scripts/check.sh` in the worktree, on macOS: exit 0, “all checks passed”; 76 lines `test result: ok.`, 3 821 tests passed, 0 failed, 0 ignored. The developer’s numbers hold.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0.
- No Linux container was started, and I see no reason for one: the change has no code that depends on the platform, no file access and no process.

## 9. The window of format version 1

`git cat-file -e origin/main:tasks/300-assembly/spec.md` fails with exit 128, “path 'tasks/300-assembly/spec.md' does not exist in 'origin/main'”, at the start of this review and again at its end; the same command on `HEAD` fails the same way. The local `main` and `origin/main` are both 666bd27; nothing was fetched. So 300-assembly is not merged, and the addition to version 1 of the step state is inside S2 of 012 as 019 reworded it (F2). The main session repeats the command before the merge (design review 1, finding 2).

## What was run

On macOS. In the worktree, with output under `target/cr1-024/out/`:

- `ls -d ~/.pero`: does not exist at the start and at the end.
- `cargo test --locked -p pero-acceptance --test ops_wire_prune case_67`, alone and before everything else: 1 passed.
- `df -h /System/Volumes/Data`: 163 GiB free.
- `scripts/check.sh` and the lint for the Linux target, as section 8 says.
- `git status --porcelain` after the check: empty.

In the scratch copy `target/cr1-024/ws/`, with `--locked`:

- Case 67 of 233, alone and first: 1 passed. Once more before the tests of the engine fault: 1 passed.
- The baseline without a fault, before the series and after it: 164 and 105 unit tests, and 39, 50, 85, 20, 40, 42, 76 and 67 acceptance tests, all passed both times.
- The 25 faults of section 4, each against the layers named there.
- A probe target of two tests, in the scratch copy only: the readings and the schema answers of finding 4, the two schema shapes of section 10, and E3 read and written back.

Two small scripts compared the type with section 4.1 and the texts of 012 and 013 with section 8. No `pero` binary was started by hand; the crate `pero` of the scratch copy differed from the branch only during fault e01, by one line of `engine.rs`.

## What did not run

- Anything on Linux, apart from the lint for the Linux target.
- `cargo test --workspace` in the scratch copy: the faults ran against the named targets, not against the whole workspace.
- A build from before 024 against a document with the member (F3, F4): measured by the design and by design review 1, not repeated.
- The integration step: cases 40 to 47 of `test-cases.md` are the integration tester’s. This review ran 40 and 44 to 47 as part of its own work, and 41 to 43 ran inside `scripts/check.sh`; that does not stand in for the integration step.

## Leftovers

`target/cr1-024/` in the worktree, 46 MB after `cargo clean` in the scratch copy (4.6 GiB removed). It is ignored by git and goes with the worktree: `ws.tar` and `ws/` (the scratch copy with the probe target `tests/acceptance/tests/probe_cr1/`), `pristine/` (three files), `variants/` (the fault fragments), `faults.txt`, the scripts `run-fault.sh`, `batch.sh`, `check-texts.sh` and `check-type.sh`, and `out/` (the output files; `batch.out` is the series). The scratch of the earlier sessions (`target/acc-024/`, `target/dr1-024/`, `target/design1-024/`, `target/dev1-024/`) was not changed. The build output of the worktree’s own `target/` was left in place. Nothing was written outside `target/cr1-024/` and this file.
