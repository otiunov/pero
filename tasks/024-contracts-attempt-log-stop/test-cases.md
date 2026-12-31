# 024-contracts-attempt-log-stop: test cases

Design pass 1, iteration 1. The statements named under “Checks” are those of section 5 of `spec.md`.

## Kinds

- **A, acceptance.** Written by the acceptance test author from the specification alone, in the new target `tests/acceptance/tests/contracts_attempt_log_stop/`, and frozen. Every expected value of a case of kind A was an assertion of the design’s scratch probe and passed on the prototype (`notes.md`).
- **U, unit.** The developer’s, in `crates/pero-contracts/src/state/step.rs` and `crates/pero-api/src/tests/stub_runs.rs`.
- **R, reading.** The code reviewer reads the diff.
- **C, command.** The integration tester runs a command.

No case sleeps, uses the network, needs a file or a folder, moves a clock or starts a process.

## Values and texts

The values A0, A1, A2, E3, Y1 and Y2, the seed of the stub, and the texts of E3, Y1 (indented and in one line), Y2, D0, D1, D2 and L are in section 6 of `spec.md`, byte for byte. The lines of A0 and A1 are in its section 4.3. Three more texts are used here:

- **A1R,** the members of A1 in the opposite order, with the start time in its short form:

  ```json
  {"log_stop":"write_failed","process":{"start":"linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8412345","pid":4242},"reason":"exit_code","exit_code":2,"ended_at":"2026-12-10T03:00:35.250Z","started_at":"2026-12-10T03:00:03Z","number":1}
  ```

- **RUN,** an attempt that has not ended and has the member:

  ```json
  {"number":1,"started_at":"2026-12-10T03:00:03.000Z","log_stop":"write_failed"}
  ```

- **A0N,** A0 with `null` for the member:

  ```json
  {"number":1,"started_at":"2026-12-10T03:00:03.000Z","ended_at":"2026-12-10T03:00:35.250Z","exit_code":2,"reason":"exit_code","process":{"pid":4242,"start":"linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8412345"},"log_stop":null}
  ```

**Words.**

- “Y1 with X for the member” is the text of Y1 read as a JSON value, with `attempts[0].log_stop` set to X, written as bytes again. “Y1 without the member” has that member removed, and “Y1 with the member N” has one more member of the name N, with the value `"write_failed"`, in `attempts[0]`.
- **The sixteen values** are those of R4: `"disk_full"`, `"Write_failed"`, `"WRITE_FAILED"`, `"write failed"`, `"write_failed "`, `"timeout"`, `"requested"`, `"capped"`, `""`, `5`, `0`, `1.5`, `true`, `false`, `["write_failed"]`, `[]`.
- **The four names** are those of R6: `log`, `log_stopped`, `logStop`, `log_stop_cause`.
- **The nine names** are `number`, `started_at`, `ended_at`, `exit_code`, `signal`, `reason`, `detail`, `process`, `log_stop`.
- “The stub with the member” is `Stub::new` of the seed of section 6 with the call of `log_stop`, and “the stub without the member” the same seed without that call. A command is sent as the frozen targets of 151 do it: `route("POST", &command_path(name))`, then `Commands::new(stub.clone()).dispatch(info, &Caller::Local { uid: 1001 }, body)`, polled once.
- `SHOW` is the request `{"space":"team","workflow":"log-demo","run_id":"2026-12-05T00-00-00Z_0000"}` and `LOG` the request `{"space":"team","workflow":"log-demo","run_id":"2026-12-05T00-00-00Z_0000","step":"only"}`.

## The interface

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 1 | Nothing | Build A1 with one struct literal of `Attempt` that names the nine names; build A0 from it with `log_stop: None` and `..` | It compiles. `a1.log_stop == Some(LogStopCause::WriteFailed)`, `a0.log_stop == None`, and `a0 != a1` | I1 | A |
| 2 | Nothing | Read `StepState::FORMAT` and `StepState::KIND` | `FormatVersion::V1` and `"step state"` | F1 | A |

## Writing

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 3 | The value E3 | `to_json` | Exactly the text of E3, 709 bytes. It does not hold `log_stop` | W1 | A |
| 4 | A0 and A1 | `serde_json::to_string` of each | The two lines of section 4.3. The line of A1 ends with `"},"log_stop":"write_failed"}`, and without the text `,"log_stop":"write_failed"` it is the line of A0 | W1, W2 | A |
| 5 | A2 | `serde_json::to_string` | The line of A2. It ends with `"exit_code":0,"log_stop":"write_failed"}` | W2 | A |
| 6 | Y1 | `to_json` | Exactly the text of Y1, 743 bytes. It is the text of E3 in which `8412345"`, a line feed, six spaces, `}`, a line feed, four spaces, `}` is replaced by `8412345"`, a line feed, six spaces, `},`, a line feed, six spaces, `"log_stop": "write_failed"`, a line feed, four spaces, `}` | W2, W3 | A |
| 7 | Y1 and Y2 | `serde_json::to_string` of each | The line of Y1 and the line of Y2 | W3 | A |
| 8 | Y1 with `format` set to `FormatVersion::new(2)` | `to_json` | `Err(WriteError::WrongFormat { kind: "step state", found: 2, expected: 1 })` | W4 | A |

## Reading

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 9 | The text of E3 | `StepState::from_json` | The value E3; `attempts[0].log_stop` is `None` | R1 | A |
| 10 | Y1 without the member | `StepState::from_json` | The value E3 | R1 | A |
| 11 | Y1 with `null` for the member | `StepState::from_json` | The value E3 | R2 | A |
| 12 | The text of Y1; the line of Y1; the line of Y2; the text of Y1 with every line feed replaced by a carriage return and a line feed | `StepState::from_json` of each | Y1, Y1, Y2, Y1 | R3 | A |
| 13 | The text A1R | `serde_json::from_str::<Attempt>` | The value A1 | R3 | A |
| 14 | For each of the sixteen values X: Y1 with X for the member, and the line of A1 read as a JSON value with X for `log_stop` | `StepState::from_json` of the first; `serde_json::from_value::<Attempt>` of the second | Sixteen times `Err(ReadError::Invalid { kind: "step state", .. })` whose `source()` is `Some`, and sixteen errors | R4 | A |
| 15 | The text of Y1 in which `"log_stop": "write_failed"` is replaced by `"log_stop": "write_failed", "log_stop": "write_failed"`; and the same with `"log_stop": null, "log_stop": "write_failed"`. Each text holds `log_stop` twice | `StepState::from_json` of each | `Err(ReadError::Invalid { .. })` both times | R5 | A |
| 16 | For each of the four names N: Y1 with the member N, and the text of E3 with the member N in its attempt | `StepState::from_json` of each | Eight times `Err(ReadError::Invalid { kind: "step state", .. })` | R6 | A |
| 17 | The text of Y1 read as a JSON value, with one more member `"log_stop": "write_failed"` in the step state itself, beside `attempts` | `StepState::from_json` | `Err(ReadError::Invalid { .. })` | R6 | A |
| 18 | (a) Y1 with `format` set to 2; (b) the bytes `{"format":2,"attempts":[{"log_stop":5}]}`; (c) Y1 with `format` set to 0 | `StepState::from_json` of each | (a) `Err(ReadError::Unsupported { kind: "step state", source: FormatVersionError::Unsupported { found: 2, newest: 1 } })`; (b) `Err(ReadError::Unsupported { .. })`; (c) `Err(ReadError::Invalid { .. })` | R7 | A |
| 19 | The text of Y1 | For every length from 0 to 741, `StepState::from_json` of the first so many bytes; then of the first 742 bytes | 742 errors and no panic. The first 742 bytes, the text without its final line feed, read as Y1 | R8 | A |
| 20 | The text of Y1 in which `"log_stop": "write_failed"` is replaced by `"log_stop": `, 100 000 times `[` and 100 000 times `]` | `StepState::from_json` | `Err(ReadError::Invalid { .. })`; no panic and no overflow of the stack | R8 | A |
| 21 | Y1, Y2 and E3; the text of Y1; the lines of A1, A2, Y1 and Y2 | `from_json` of `to_json` of each value; `to_json` of `from_json` of the text; `serde_json::to_string` of `serde_json::from_str` of each line, as `Attempt` or as `StepState` | The value; the text; the line | R9 | A |
| 22 | The text RUN | `serde_json::from_str::<Attempt>`, then `serde_json::to_string` of the value | A value with `ended_at` `None` and `log_stop` `Some(LogStopCause::WriteFailed)`; the text RUN again | R10 | A |

## Schemas

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 23 | Nothing | `schemars::schema_for!(Attempt)`, as a JSON value | `type` is `"object"`; `additionalProperties` is `false`; `required`, as a set, is `number` and `started_at`; the names in `properties`, as a set, are the nine names | S1 | A |
| 24 | A validator built with `jsonschema::validator_for` from the schema of `StepState` | Validate each document | Valid: the text of Y1, the line of Y1, the line of Y2, the text of E3, Y1 without the member, Y1 with `null` for the member. Not valid: Y1 with each of the sixteen values for the member; Y1 with each of the four names; Y1 without `started_at` in `attempts[0]` | S2 | A |
| 25 | A validator built from the schema of `Attempt` | Validate A1 and A2 as JSON values, and A1 with `"capped"` for `log_stop` | Valid, valid, not valid | S2 | A |
| 26 | Nothing | `schema_for!(StepState)` and `schema_for!(RunDetail)`, as JSON values; read `$defs.Attempt` of each | In both: `type` is `"object"`, `additionalProperties` is `false`, `required` as a set is `number` and `started_at`, and the names in `properties` as a set are the nine names | S3 | A |

## A reader that does not know the member

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 27 | A struct of the test that stands for `Attempt` of a build from before this task: `#[derive(Deserialize)]`, `#[serde(deny_unknown_fields)]`, and the eight members `number: u32`, `started_at: Timestamp`, and with `#[serde(default)]` each `ended_at: Option<Timestamp>`, `exit_code: Option<i32>`, `signal: Option<i32>`, `reason: Option<FailureReason>`, `detail: Option<String>`, `process: Option<ProcessRef>` | `serde_json::from_str` of the line of A0, of the line of A1 and of A0N as that struct; `serde_json::from_str::<Attempt>` of A0N | A0 reads. A1 and A0N are errors whose text holds ``unknown field `log_stop` ``. As `Attempt`, A0N reads with `log_stop` `None` | F3, R2 | A |

The design measured the same with the types of main themselves, for the step state and for the answer of `run_show` (`spec.md`, section 7). The case keeps the decision visible in the tests: a strict reader without the member refuses a document that has it, also as `null`, and reads one that does not.

## The answer of `run_show`

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 28 | The bytes of D1 | `decode_response::<RunShowRequest>(STATUS_OK, D1)`; then `encode_response::<RunShowRequest>(&Ok(detail))` | `Ok(detail)` with one step, one attempt, and `detail.steps[0].attempts[0].log_stop == Some(LogStopCause::WriteFailed)`; then `(200, D1)`, the same bytes | V2, V3 | A |
| 29 | D0; D1 in which `"log_stop":"write_failed"` is replaced by `"log_stop":null`; by `"log_stop":"capped"`; by `"log_stopped":"write_failed"` | `decode_response::<RunShowRequest>(STATUS_OK, …)` of each | D0 reads, with `log_stop` `None`, and it is the value of case 28 with `log_stop` set to `None`. The text with `null` reads as the value of D0. The two others are `Err(ResponseError::Malformed { command: "run_show", status: 200, .. })` | V3 | A |
| 30 | `route("POST", &command_path("run_show"))` | `(info.response_schema)()` and `(info.request_schema)()`, as JSON; a validator built from the first | The first equals `schema_for!(RunDetail)` as a JSON value. Valid: D1, D0, D1 with `null`. Not valid: D1 with `"capped"`, D1 with the member renamed to `log_stopped`. The text of the request schema does not hold `log_stop` | S4, S2 | A |
| 31 | The route of each of `run_list`, `run_show`, `run_log`, `run_start`, `run_rerun`, `run_resume`, `run_cancel` | Write the request schema and the answer schema of each as text | No request schema holds `log_stop`. The answer schema of `run_show` holds it, and no other answer schema does | S4 | A |
| 32 | The bytes of D1, as text | Count the places where the text holds `log_stop`, and look at its end | It holds `log_stop` once, and it ends with `"exit_code":0,"log_stop":"write_failed"}]}]}`: the member is the last of its attempt | V2 | A |

## The stub

These seven cases call the setter of section 4.2. If the setter ever leaves this task, they leave with it.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 33 | The run of the seed of section 6, as a `RunSeed`, with and without the call of `log_stop` | `step_states()` of each | One step state each, with one attempt. With the call `attempts[0].log_stop == Some(LogStopCause::WriteFailed)`, without it `None`, and the first with `log_stop` set to `None` equals the second | I2, B1, B2 | A |
| 34 | The attempt of the seed, as an `AttemptSeed`, with and without the call | `log()` of each | Equal, and `Some` of two entries | B2 | A |
| 35 | `AttemptSeed` values | Compare with `==` | The attempt of the seed with the call differs from the one without it and equals itself. `AttemptSeed::new(1, t).log_stop(WriteFailed).exit_code(0)` equals `AttemptSeed::new(1, t).exit_code(0).log_stop(WriteFailed)`. `AttemptSeed::new(1, t).log_stop(WriteFailed).log_stop(WriteFailed)` equals `AttemptSeed::new(1, t).log_stop(WriteFailed)`. Here `t` is `2026-12-05T00:00:01Z` | B2, B3 | A |
| 36 | The stub with the member | `run_show` with `SHOW` | Status 200 and exactly the bytes of D1. They equal the body of `encode_response::<RunShowRequest>(&Ok(RunDetail::new(run.state(), run.context(), &definition, run.step_states())))`, where `run` is the `RunSeed` and `definition` is `pero_workflow::parse` of the copy | V1, V2, B4 | A |
| 37 | The stub without the member | `run_show` with `SHOW` | Status 200 and exactly the bytes of D0: D1 without the text `,"log_stop":"write_failed"` | V2, W1 | A |
| 38 | The stub with the member, and the stub without it | `run_log` with `LOG` on each | Status 200 both times, the same bytes, exactly L. L does not hold `log_stop` | V4, B4 | A |
| 39 | The seed of D2 (section 6): the run and the step are running, and the attempt has no end and the member | `Stub::new`; then `run_show` with `SHOW` | `Stub::new` is `Ok`. Status 200 and exactly the bytes of D2; read with `decode_response`, `steps[0].attempts[0].ended_at` is `None` and `log_stop` is `Some(LogStopCause::WriteFailed)` | B4, R10 | A |

## Commands

The integration tester runs them in the task worktree. The numbers of tests are those of main 040a26c; a target that gained tests on main since has more.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 40 | The task branch with the code | `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and before any command that runs the whole workspace | 1 passed. The crate `pero` differs from main by four added lines `log_stop: None,` and nothing else | K1, the rule of the loop for the crate `pero` | C |
| 41 | The same | `cargo test -p pero-acceptance --test contracts_attempt_log_stop` | Every test passes: one per case 1 to 39, or as `notes.md` of the acceptance step lists them | Every statement of kind A | C |
| 42 | The same | `cargo test -p pero-acceptance --test contracts_state` | 50 passed, among them `case_45_the_schema_of_a_struct_inside_a_document_is_a_closed_object` | S1, section 9.1 line 3 | C |
| 43 | The same | `cargo test -p pero-acceptance` for each of the targets `state_runs`, `state_logs`, `state_prune`, `ops_prune`, `ops_wire_prune` | All pass, with the numbers of tests that main has: 76, 67, 73, 93 and 47 | W1, section 9.1 | C |
| 44 | The same | `scripts/check.sh` | Exit 0 | K4 | C |
| 45 | The same | The search of section 9.4 of `spec.md`, over `crates` and `tests`; read each hit | Every complete literal of `pero_contracts::state::Attempt` has the line `log_stop: None,` or a value for `log_stop`. The hits in `crates/pero-config/src/links.rs` are another type | K1, section 9.4 | C |
| 46 | The same | `git diff --stat main...HEAD -- Cargo.toml Cargo.lock crates/*/Cargo.toml tests/acceptance/Cargo.toml` | No output | K3 | C |
| 47 | The same | `git diff --stat main...HEAD -- tests/acceptance` | The new files of `tests/acceptance/tests/contracts_attempt_log_stop/`, and seven changed files with eight added lines and no removed line: `contracts_state/examples.rs` (2), `contracts_state/schemas.rs` (1), `state_runs/step_state.rs` (1), `state_logs/support.rs` (1), `state_prune/support.rs` (1), `ops_prune/support.rs` (1), `ops_wire_prune/support.rs` (1) | Sections 9.1 and 9.5 | C |

## Unit

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 48 | The unit tests of `crates/pero-contracts/src/state/step.rs`, with `log_stop: None,` in the literal of `state()` | Run them as they are | They pass unchanged: the constant `STATE` still is what `state()` writes and reads | W1, R1 | U |
| 49 | An attempt with `log_stop: Some(LogStopCause::WriteFailed)` | Write it, read the text | The text ends with `"log_stop":"write_failed"}`, and it reads as the value | W2, R3 | U |
| 50 | Texts of an attempt | Read with `null` for the member; with `"capped"`; with `5`; with the member twice; with a member `log_stopped` | `None`; then four times rejected | R2, R4, R5, R6 | U |
| 51 | `AttemptSeed::new(1, t)` | Read the attempt it holds; call `log_stop(LogStopCause::WriteFailed)` after `ended_at`, `exit_code` and `line` | No member at first. Afterwards the member is set, the other members are as before, and `log()` is as before | B1, B2 | U |
| 52 | Two `AttemptSeed`s that differ only in the call of `log_stop` | Compare | Not equal; each equals a value built by the same calls in another order | B3 | U |

## Reading

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 53 | The diff of `crates/pero-contracts` against main | Read it | One file, `src/state/step.rs`. In product code: the five comment lines, the attribute and the member of section 4.1, as the last member of `Attempt`, and nothing else. In its unit tests: the line in the literal and the cases of kind U | I1, section 4.1 | R |
| 54 | The diff of `crates/pero-api` against main | Read it | In `src/stub/runs.rs`: `LogStopCause` in the import, the line in `AttemptSeed::new`, the setter of section 4.2 with its comment and `#[must_use]`. No check of a seed, no error, no change of an answer. In `src/tests/stub_runs.rs`: unit cases | I2, B4, section 4.2 | R |
| 55 | The diff of `crates/pero` and of `crates/pero-state` against main | Read it | Only the lines of section 11: four in `crates/pero`, two in `crates/pero-state`, each `log_stop: None,` directly after a `process` line. `engine.rs` reads `log_stop` of no result | K1, K2 | R |
| 56 | `tasks/012-contracts-state/spec.md` | Compare with main | Exactly T1 to T5 of section 8, word for word | Q1 | R |
| 57 | `tasks/013-contracts-api/spec.md` | Compare with main | Exactly T6 and T7 of section 8, word for word | Q1 | R |
| 58 | The frozen files of section 9.1 | Compare with main | Exactly the eight lines of the table, with their indentation; after line 3, case 45 of 012 reads as section 9.1 shows it | Section 9.1 | R |
| 59 | The whole diff against main | List its files | No file outside the table of section 11. No stored schema, no generated file, no `Cargo.toml`, no `Cargo.lock`, no file of `crates/pero-dashboard/` and none of `crates/pero-wrapper/` | K3, sections 10 and 11 | R |

## Coverage

| Statement | Cases |
| --- | --- |
| I1 | 1, 53 |
| I2 | 33, 54 |
| W1 | 3, 4, 37, 43, 48 |
| W2 | 4, 5, 6, 49 |
| W3 | 6, 7 |
| W4 | 8 |
| R1 | 9, 10, 48 |
| R2 | 11, 27, 50 |
| R3 | 12, 13, 49 |
| R4 | 14, 50 |
| R5 | 15, 50 |
| R6 | 16, 17, 50 |
| R7 | 18 |
| R8 | 19, 20 |
| R9 | 21 |
| R10 | 22, 39 |
| S1 | 23, 42 |
| S2 | 24, 25, 30 |
| S3 | 26 |
| S4 | 30, 31 |
| M1 to M5 | None here: they bind the writer of a step state, and 200 tests them (`spec.md`, section 13, E6) |
| F1 | 2 |
| F2 | By the specification itself (section 7) and the check of main that it records |
| F3 | 27, and measured by the design with the types of main |
| F4 | Measured by the design with the types of main (`spec.md`, section 7); a test of this workspace has no older client |
| V1 | 36 |
| V2 | 28, 32, 36, 37 |
| V3 | 28, 29 |
| V4 | 38 |
| B1 | 33, 51 |
| B2 | 33, 34, 35, 51 |
| B3 | 35, 52 |
| B4 | 36, 38, 39, 54 |
| Q1 | 56, 57 |
| K1 | 40, 45, 55 |
| K2 | 55 |
| K3 | 46, 59 |
| K4 | 44 |

What the launch of this design asked to be covered: round trips both ways (21); an old document read by the new type (9, 10, and every example of 012 in its frozen target, case 42); the new document refused by a type without the member (27, and section 7 of `spec.md`); `null` in place of the member (11, 27, 29); an unknown member (16, 17, 29); the schema (23 to 26, 30, 31, and case 45 of 012).

## Counts

| Kind | Cases | Number |
| --- | --- | --- |
| A | 1 to 39 | 39 |
| C | 40 to 47 | 8 |
| U | 48 to 52 | 5 |
| R | 53 to 59 | 7 |
| All | | 59 |
