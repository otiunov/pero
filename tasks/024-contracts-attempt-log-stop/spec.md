# 024-contracts-attempt-log-stop: specification

Design pass 1, iteration 1. Every number, text and list below that is called measured was measured on a prototype of the change, built on main 040a26c; `notes.md` has the commands.

## 1. Scope

The line of the board: “Proposed by the 019 design (A4): no API answer carries `StepResult` (`run_show` is built from `state::Attempt`), so after 019 and 123 a client still cannot see that the wrapper gave a log up. This task carries the member to where a client sees it. A contracts task, by the contracts owner; best merged before the designs of 200, 152, 153 and 161.”

**The background in three sentences.** 019 gave the step result, which the wrapper writes, the optional member `log_stop`, and 123 made the wrapper set it when a write to the log of an attempt failed. The daemon copies a step result into an attempt of the step state, and `run_show` answers with the attempts. The attempt has no place for the member, so the engine of 200 could not record it and no client could show it.

**What this task builds.**

- One optional member of `pero_contracts::state::Attempt`: `log_stop: Option<LogStopCause>`, declared last. Through `StepView::attempts` it is in the answer of `run_show` without a change of an API type.
- The one line `log_stop: None,` in every complete literal of `Attempt` in the workspace: eight in four crates, seven in frozen acceptance files, and one line of an expected value in case 45 of 012 (sections 9 and 11).
- One setter of the stub of `pero-api`, `AttemptSeed::log_stop`, so that the tests of 152, 153 and 161 can show an attempt whose log was given up (decision D10).
- Five places of the specification of 012 and two of 013 (section 8).
- The rule by which the engine copies the member, written for 200 and not built here (section 13).

**Out of scope.**

- **Engine code.** 200 copies the member. The stub engine of `crates/pero/src/engine.rs` gets the line that the compiler asks for and nothing else (decision D8).
- **Every other type of the contracts.** `RunLogResponse`, `StepView`, `RunDetail`, `RunSummary`, `StepResult` and `LogStopCause` stay as they are (decision D4).
- **What a client prints.** 152, 153 and 161; section 14 has the notes.
- **A second cause.** The cap of 123 is no value of the member (019, decision D5).
- **A new format version.** The step state stays at version 1 (decision D5, section 7).
- **The notes of other tasks for a contracts task that passes by:** the two wordings for B31 and B32 of 016 and the question on Q13 of 016 (decision D12, section 12).
- **A member for GA3 of 122** (019, assumption A8).

## 2. Decisions

| # | Topic | Choice | Follows from |
| --- | --- | --- | --- |
| D1 | Where a client sees the fact | In the attempt. `state::Attempt` gets the member, the daemon writes it into the step state, and `run_show` shows it in `steps[i].attempts[j]` | Concept “Investigation commands” (“Show a run: … for each step, all attempts with times and the failure reason”) and “State files” (“Step state keeps a list of attempts”); 013, D12 and A8 (the views hold `Attempt` as it is); 019, section 3 and A4. Assumption A1 |
| D2 | Name, type and form | `log_stop: Option<LogStopCause>`: the name, the type and the text `write_failed` of the member of the step result. It is left out when it is `None`, and `null` reads as absent | `CLAUDE.md`, “Contracts” (a field that may be absent is an `Option` that is left out when empty); 019, D1 to D4. One word in the run folder and in the answer |
| D3 | Place in the type | Declared last, after `process`, so it is written as the last member of its attempt | 012, S4 (members in a fixed order): a value without the member gives the bytes it gave before, and no member moves |
| D4 | Nothing else of the contracts changes | No API type changes. `RunLogResponse` does not repeat the fact | 019, design review 1 (the advice to keep to `Attempt`); 013, D12. Reasons below |
| D5 | Format version | The step state stays at version 1 | 012, S2 as 019 reworded it: this task is merged before 300-assembly, the member is optional, and every step state written before it reads as the same value. Section 7. Assumption A2 |
| D6 | Builds that do not know the member | A build from before this task answers `ReadError::Invalid` for a step state that holds the member, and a client from before it `ResponseError::Malformed` for an answer of `run_show` that holds it. No rule is added | `CLAUDE.md`, “Serialization” (unknown fields are rejected); 012, S3 with the parenthesis of 019; 013, N4 and A16. Section 7. Assumption A3 |
| D7 | Who sets the member | Only the daemon, only by copying `StepResult::log_stop` of the usable result of that attempt, when it records the end of the attempt. 200 builds it | Concept “State files” (the daemon writes the step state, the wrapper the step result); 019, M1 to M5 and section 13. Section 13. Assumption A4 |
| D8 | The stub engine | `crates/pero/src/engine.rs` gets `log_stop: None,` in its one literal and does not copy the member | `CLAUDE.md`, “Roles and the loop” (work inside the crate your task owns); 300 replaces the stub engine with the engine of 200. Assumption A5 |
| D9 | The lines outside the contracts crate | One line per complete literal of `Attempt`, by the developer in `crates/` and by the acceptance test author in frozen files, and one line of an expected value of case 45 of 012 | 012, S6 (public fields and no constructors); the workspace does not build without them. Sections 9 and 11. Assumption A6 |
| D10 | The stub of `pero-api` | `AttemptSeed` gets the setter `log_stop(cause)`, in this pull request | 151, D2 (“one function for every member”), its section 5.7 and its note for 024 in section 12. Reasons below. Assumption A7 |
| D11 | The texts of 012 and 013 | 012 holds the member in place, with a pointer paragraph and a mark at each place. B20 of 013 gets one parenthesis | As 019 did it for 012 and 021 for 013. Section 8. Assumption A8 |
| D12 | The notes of other tasks | Not taken; they stay with 022 or 025 | Section 12. Assumption A9 |

**Why `RunLogResponse` stays as it is (D4).**

1. **The two answers join without it.** `RunLogResponse::attempt` is the number of the attempt whose log was read, and the answer of `run_show` has that attempt with the member. A client joins them by the step and the number.
2. **The fact is known once and late.** The wrapper writes the result when the command has ended. A client that follows a log gets many answers of `run_log`, none of which could hold the member before the last one. One `run_show` after the answer with `ended` true says it (section 14).
3. **One place for one fact.** The step state is where the daemon records how an attempt ended, and the answer of `run_show` is built from it. A second answer that repeats the fact is a second code path that has to agree with the first, in the daemon and in the stub.
4. **The cost.** A member of `RunLogResponse` is a change of a type of 013, of what the store of 112 hands to the backend, of the stub of 158, and of every frozen case that compares an answer of `run_log`. A member of `Attempt` changes one expected value (section 9).

**Why the setter of the stub is part of this pull request (D10).** The line in `AttemptSeed::new` is asked for by the compiler; the setter is not, so it needs a reason.

1. **A merged statement stays true.** 151, D2: the three builders “have private fields and one function for every member”. With the member and without the setter, `AttemptSeed` could not state a member that `Attempt` has, and D2 would be untrue on main until another task is merged.
2. **151 handed it to this task.** Its section 12, “024”: “If you add a member to `Attempt`, the stub builds an `Attempt` in one place: add the member there and a setter to `AttemptSeed`.” Its section 5.7 lets a later task add functions to the builders.
3. **The file is touched anyway,** by the line that the compiler asks for, and the setter is seven lines beside it.
4. **A task of its own would cost a whole loop** in a crate where tasks already wait for each other, and 152, 153 and 161, which are designed after this task, could not test what they show.

200 does not need the setter. If it ever had to go, it and cases 33 to 39 of `test-cases.md` leave as a block and nothing else of this specification changes.

## 3. Who writes the member, who reads it, and what a client sees

| Step | Who | What | Task |
| --- | --- | --- | --- |
| 1 | The wrapper | Gives the log of the attempt up when a write to it fails, and writes `"log_stop": "write_failed"` into the step result | 019 (the member), 123 (sets it) |
| 2 | The daemon | Reads the step result when the wrapper has ended | 120, 200 |
| 3 | The daemon | Records the end of the attempt in the step state and copies the member into the attempt | 024 (the place), 200 (the copy, section 13) |
| 4 | The daemon | Answers `run_show` with `RunDetail::new(state, context, &definition, step_states)`, which passes every attempt through as it is | 013 (unchanged), 151 (the stub), 303 and 304 (the real commands) |
| 5 | A client | Reads `steps[i].attempts[j].log_stop` and says with the attempt and with its log that the log is incomplete | 152, 153, 161 |

**What exists after which merge.**

- After 019 and 123, today: the fact is in the result file and in one `warn` line of the daemon’s log. No answer of the API has it (121, LIM13 as 123 reworded it).
- After this task: the step state and the answer of `run_show` have a place for it. No build of `pero` fills it, because the binary still has the stub engine (D8). The stub of `pero-api` can show it to a client under test.
- After 200: the engine of `pero-engine` copies it. The binary still has the stub engine.
- After 300: the binary has the engine of 200. From then on an attempt that ended with a step result and has no member is an attempt whose wrapper did not give the log up.

## 4. Interface

### 4.1 `pero_contracts::state::Attempt`

The type after this task, in `crates/pero-contracts/src/state/step.rs`. Only the last member and its comment are new; the derives, `deny_unknown_fields`, the eight other members, their comments, their attributes and their order stay.

```rust
/// One attempt to run the command.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Attempt {
    /// 1 for the first attempt of the step in this run, then 2, 3 and so on.
    pub number: u32,
    /// When the daemon started the attempt.
    pub started_at: Timestamp,
    /// When the attempt ended; for a lost attempt, when the daemon found it lost.
    /// Absent while the attempt runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended_at: Option<Timestamp>,
    /// The exit code, when the command exited.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit_code: Option<i32>,
    /// The number of the signal, when a signal ended the command.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signal: Option<i32>,
    /// Why the attempt failed. Absent while it runs and when it succeeded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<FailureReason>,
    /// One line that says more about the failure, for example which check failed or why the
    /// command could not be started. Never a secret value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// The process the daemon started for the attempt. It stays after the attempt ended.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub process: Option<ProcessRef>,
    /// Present when the wrapper gave up the log of the attempt, with the cause: the log stops
    /// before the end of the output, and the rest of the output is in no log. The daemon
    /// copies it from `StepResult::log_stop` when it records the end of the attempt. Absent
    /// while the attempt runs, for an attempt that ended without a step result, and when the
    /// wrapper did not give the log up.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub log_stop: Option<LogStopCause>,
}
```

`LogStopCause` is the enum of 019, unchanged: one variant, `WriteFailed`, written `write_failed`; `Debug, Clone, Copy, PartialEq, Eq, Hash`; `as_str` and `Display`. It is already exported from `pero_contracts::state`, so `src/state/mod.rs` and `src/lib.rs` do not change.

No other item of `pero-contracts` changes: no type, no function, no constant, no export. `StepState`, `StepView`, `RunDetail` and `RunDetail::new` change in no line of source; they carry the member because they hold `Attempt`.

### 4.2 `pero_api::stub::AttemptSeed`

One function is added to the builder of 151, in `crates/pero-api/src/stub/runs.rs`, after `process`:

```rust
impl AttemptSeed {
    /// Why the wrapper gave up the log of the attempt. The log of the seed stays as it is.
    #[must_use]
    pub fn log_stop(self, cause: LogStopCause) -> AttemptSeed;
}
```

It takes `pero_contracts::state::LogStopCause` and returns the seed, as the other setters of the builder do. Nothing else of the stub changes: no other function, no check of a seed, no `SeedError`, no answer for a seed that does not call the function.

### 4.3 The JSON of an attempt

Without the member, as before this task (A0 of section 6):

```json
{"number":1,"started_at":"2026-12-10T03:00:03.000Z","ended_at":"2026-12-10T03:00:35.250Z","exit_code":2,"reason":"exit_code","process":{"pid":4242,"start":"linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8412345"}}
```

With the member (A1):

```json
{"number":1,"started_at":"2026-12-10T03:00:03.000Z","ended_at":"2026-12-10T03:00:35.250Z","exit_code":2,"reason":"exit_code","process":{"pid":4242,"start":"linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8412345"},"log_stop":"write_failed"}
```

### 4.4 Errors and exit codes

No error type and no exit code is added or changed. A step state that does not read gives the `ReadError` of 012, and an answer that does not read the `ResponseError` of 013.

## 5. Behaviour

Each statement is checked by the cases of `test-cases.md` that name it. A0, A1, A2, E3, Y1, Y2, D0, D1, D2 and L are the values and texts of section 6.

### Interface

- I1. `Attempt` has the public member `log_stop` of the type `Option<LogStopCause>`. A struct literal of `Attempt` names nine members, and `log_stop` is the last one declared.
- I2. `AttemptSeed::log_stop(self, cause: LogStopCause) -> AttemptSeed` exists and is public.

### Writing

- W1. A value whose attempts all have `log_stop` `None` is written with the bytes it had before this task: the member is left out. `to_json` of E3 gives the text of E3 in 012, and no example of 012 changes.
- W2. An attempt with `log_stop` `Some(LogStopCause::WriteFailed)` is written with the member `"log_stop":"write_failed"`, and it is the last member of the attempt: after `process` when the attempt has one, and otherwise after the last member that it has. So the text of A1 is the text of A0 with `,"log_stop":"write_failed"` before the closing brace.
- W3. `StepState::to_json` of Y1 gives exactly the 743 bytes of section 6, and `serde_json::to_string` of Y1 and of Y2 the two lines there.
- W4. `to_json` of a step state whose `format` is not 1 answers `WriteError::WrongFormat { kind: "step state", found, expected: 1 }`, with and without the member.

### Reading

- R1. A step state or an attempt without the member reads with `log_stop` `None`. So every step state that was written before this task reads as the value it read as before: `from_json` of the text of E3 gives E3.
- R2. `"log_stop": null` reads as `None`.
- R3. `"log_stop": "write_failed"` reads as `Some(LogStopCause::WriteFailed)`, wherever the member stands among the members of its attempt, and in a text with line feeds or with carriage returns and line feeds.
- R4. Any other value of the member is an error: `StepState::from_json` answers `ReadError::Invalid { kind: "step state", .. }` with a source, and reading the attempt alone with `serde_json` fails. The sixteen values of the test cases are: `"disk_full"`, `"Write_failed"`, `"WRITE_FAILED"`, `"write failed"`, `"write_failed "`, `"timeout"`, `"requested"`, `"capped"`, `""`, `5`, `0`, `1.5`, `true`, `false`, `["write_failed"]` and `[]`.
- R5. The member twice in one attempt is `ReadError::Invalid`, also when the first of the two is `null`.
- R6. A member of an attempt that the type does not have stays an error, also one with a name near the new one: `log`, `log_stopped`, `logStop`, `log_stop_cause`. The member `log_stop` beside `attempts`, in the step state itself, is unknown there: `ReadError::Invalid`.
- R7. The format is read first, as before (012, S3): a step state with `"format": 2` answers `ReadError::Unsupported { kind: "step state", source: FormatVersionError::Unsupported { found: 2, newest: 1 } }`, whatever the member holds, and one with `"format": 0` answers `ReadError::Invalid`.
- R8. Reading hostile bytes returns an error and does not panic: each of the 742 prefixes of the text of Y1 that are shorter than the text without its final line feed, and the text of Y1 with the value of the member replaced by 100 000 opening and 100 000 closing brackets.
- R9. Round trips, both ways. For Y1, Y2 and E3, `from_json` of what `to_json` gives is the value. For the text of Y1, `to_json` of what `from_json` gives is the text. For the lines of A1, A2, Y1 and Y2, the same with `serde_json::from_str` and `serde_json::to_string`.
- R10. The type checks no rule across members (012, D4): an attempt with the member and without `ended_at` is read and written like any other value.

### Schemas

- S1. `schemars::schema_for!(Attempt)` gives a root with `"type": "object"` and `"additionalProperties": false`, a `required` list that holds exactly `number` and `started_at`, and `properties` whose names are exactly `number`, `started_at`, `ended_at`, `exit_code`, `signal`, `reason`, `detail`, `process` and `log_stop`.
- S2. What the schemas admit for the member is what the reader admits. A validator built from the schema of `StepState` accepts Y1, Y2, E3, Y1 without the member and Y1 with `null` for it; it refuses Y1 with each of the sixteen values of R4, Y1 with each of the four names of R6 added to its attempt, and Y1 without `started_at` in its attempt. A validator built from the schema of `Attempt` accepts A1 and A2 and refuses A1 with `"capped"` for the member.
- S3. In the schema of `StepState` and in the schema of `RunDetail`, `$defs.Attempt` has the `required` list and the `properties` names of S1.
- S4. Of the seven run commands (`run_list`, `run_show`, `run_log`, `run_start`, `run_rerun`, `run_resume`, `run_cancel`), no request schema names `log_stop`, and only the answer schema of `run_show` does. That answer schema, `CommandInfo::response_schema` of `run_show`, equals `schema_for!(RunDetail)`.

The shape of `properties.log_stop` (section 10) and every `description` are not contract (012, S5).

### Meaning

These bind whoever writes a step state. The types do not check them (012, S6), and 200 owns their tests (section 13).

- M1. The member says that the wrapper gave the log of this attempt up, with the cause, exactly as `StepResult::log_stop` says it (019, M1 to M5): the log file of the attempt ends before the end of the output, and the rest of the output is in no log.
- M2. The daemon sets it only by copying `StepResult::log_stop` of the usable step result of that attempt, in the write that records the end of the attempt.
- M3. It is absent while the attempt runs, for an attempt that ended without a usable step result, and when the wrapper did not give the log up.
- M4. It changes nothing else: not the status of the step, not `reason` or `detail`, not a retry, not the status of the run, not a hook and not a notification. An attempt whose log was given up can succeed.
- M5. Until 300-assembly is merged, no build of `pero` sets the member (D8), so in a step state of such a build absence says nothing about the log.

### Format

- F1. `StepState::FORMAT` is `FormatVersion::V1` and `StepState::KIND` is `"step state"`, as before. No constant of the eight other documents changes.
- F2. This task uses what S2 of 012 lets a contracts task do before 300-assembly is merged: it adds an optional member to version 1 of the step state, and every step state written before the addition still reads, as the same value (R1). Main does not hold `tasks/300-assembly/spec.md` (checked at 666bd27).
- F3. A build from before this task reads every step state that has no member in any attempt, because its bytes are those that the older build writes (W1). For one that has the member in an attempt, also as `null`, its `StepState::from_json` answers `ReadError::Invalid`, the answer for an unknown field (012, S3, the parenthesis of 019). Measured with the types of main; section 7.
- F4. A client from before this task reads every answer of `run_show` that has no member, and answers `ResponseError::Malformed { command: "run_show", status: 200, .. }` for one that has it (013, N4). A client with this task reads every answer of an older daemon. Measured; section 7.

### The answer of `run_show`

- V1. `RunDetail::new` passes each attempt of a step state through unchanged, so the member of an attempt of the step state is `steps[i].attempts[j].log_stop` of the answer. No line of `crates/pero-contracts/src/api/` changes.
- V2. In the JSON of the answer the member is the last member of its attempt. For the seed of section 6 the answer of `run_show` is exactly D1, and for the same seed without the call of the setter exactly D0, which is D1 without the text `,"log_stop":"write_failed"`.
- V3. `decode_response::<RunShowRequest>(STATUS_OK, D1)` gives a `RunDetail` whose `steps[0].attempts[0].log_stop` is `Some(LogStopCause::WriteFailed)`, and `encode_response::<RunShowRequest>` of that value gives `(200, D1)`. D1 with `null` for the member reads as the value of D0. D1 with `"capped"` for the member, and D1 with the member renamed to `log_stopped`, give `ResponseError::Malformed { command: "run_show", status: 200, .. }`.
- V4. No answer of `run_log` holds the member, and an answer of `run_log` for an attempt is the same bytes whether the attempt has the member or not.

### The stub

- B1. `AttemptSeed::new(number, started_at)` holds an attempt with `log_stop` `None` (151, RS5: “with every other member absent”).
- B2. `log_stop(cause)` sets the member of the attempt to `Some(cause)` and changes nothing else of the seed: no other member, and not the log that 158 keeps beside the attempt. Called twice with the same cause, it is as called once.
- B3. Equality is that of 151, RS6 and 158, LS3: two `AttemptSeed`s that differ only in the member are not equal, and the order of the call among the calls of other setters does not matter.
- B4. The stub checks nothing about the member: `Stub::new` accepts it also for an attempt that has not ended, and `run_show` answers with it (V2; D2 of section 6). `run_log` answers as it does without it (V4).

### The texts of 012 and 013

- Q1. `tasks/012-contracts-state/spec.md` holds the five texts T1 to T5 of section 8, and `tasks/013-contracts-api/spec.md` the two texts T6 and T7. Nothing else of the two files changes, and no other specification is edited.

### Workspace

- K1. Outside `crates/pero-contracts/src/state/step.rs` and the setter of 4.2, the product code and the unit tests of the workspace change by the lines of section 11 and by nothing else: one line `log_stop: None,` per complete literal of `Attempt`, directly after the line of its `process` member, with its indentation.
- K2. `crates/pero/src/engine.rs` reads `log_stop` of no step result and sets `log_stop` of no attempt to anything but `None` (D8).
- K3. No `Cargo.toml` and no `Cargo.lock` changes. No dependency is added, removed or changed.
- K4. `scripts/check.sh` passes.

## 6. Examples

**A0, A1.** The attempt of E3 of 012, without and with the member. The two lines stand in 4.3. As a value, A1 is `number` 1, `started_at` `2026-12-10T03:00:03.000Z`, `ended_at` `2026-12-10T03:00:35.250Z`, `exit_code` 2, no `signal`, `reason` `FailureReason::ExitCode`, no `detail`, `process` with `pid` 4242 and `start` `linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8412345`, and `log_stop` `Some(LogStopCause::WriteFailed)`. A0 is A1 with `log_stop` `None`.

**A2.** An attempt without a process, whose command exited with 0 and whose log was given up: `number` 3, `started_at` `2026-12-10T03:30:00.000Z`, `ended_at` `2026-12-10T03:30:04.000Z`, `exit_code` 0, `log_stop` `Some(LogStopCause::WriteFailed)`, every other member absent.

```json
{"number":3,"started_at":"2026-12-10T03:30:00.000Z","ended_at":"2026-12-10T03:30:04.000Z","exit_code":0,"log_stop":"write_failed"}
```

**E3.** The step state of example E3 of 012, section 6, unchanged: the run `2026-12-10T03-00-02Z_k7f2`, the step `fetch`, the status `waiting_for_retry`, `retry_at` `2026-12-10T03:01:05.250Z`, the invocation below, and the one attempt A0. Its text has 709 bytes with the final line feed:

```json
{
  "format": 1,
  "run_id": "2026-12-10T03-00-02Z_k7f2",
  "step": "fetch",
  "status": "waiting_for_retry",
  "retry_at": "2026-12-10T03:01:05.250Z",
  "invocation": {
    "command": "uv run fetch.py",
    "workdir": "/srv/pero/apps/tasks/portal",
    "machine": "etl-1",
    "env": {
      "PATH": "/usr/local/bin:/usr/bin:/bin",
      "PERO_RUN_ID": "2026-12-10T03-00-02Z_k7f2"
    }
  },
  "attempts": [
    {
      "number": 1,
      "started_at": "2026-12-10T03:00:03.000Z",
      "ended_at": "2026-12-10T03:00:35.250Z",
      "exit_code": 2,
      "reason": "exit_code",
      "process": {
        "pid": 4242,
        "start": "linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8412345"
      }
    }
  ]
}
```

**Y1.** E3 with the attempt A1 in the place of A0. Its text, as `to_json` gives it, has 743 bytes with the final line feed: the text of E3 with a comma after the closing brace of `process` and one more line.

```json
{
  "format": 1,
  "run_id": "2026-12-10T03-00-02Z_k7f2",
  "step": "fetch",
  "status": "waiting_for_retry",
  "retry_at": "2026-12-10T03:01:05.250Z",
  "invocation": {
    "command": "uv run fetch.py",
    "workdir": "/srv/pero/apps/tasks/portal",
    "machine": "etl-1",
    "env": {
      "PATH": "/usr/local/bin:/usr/bin:/bin",
      "PERO_RUN_ID": "2026-12-10T03-00-02Z_k7f2"
    }
  },
  "attempts": [
    {
      "number": 1,
      "started_at": "2026-12-10T03:00:03.000Z",
      "ended_at": "2026-12-10T03:00:35.250Z",
      "exit_code": 2,
      "reason": "exit_code",
      "process": {
        "pid": 4242,
        "start": "linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8412345"
      },
      "log_stop": "write_failed"
    }
  ]
}
```

Y1 in one line, as `serde_json::to_string` gives it:

```json
{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"fetch","status":"waiting_for_retry","retry_at":"2026-12-10T03:01:05.250Z","invocation":{"command":"uv run fetch.py","workdir":"/srv/pero/apps/tasks/portal","machine":"etl-1","env":{"PATH":"/usr/local/bin:/usr/bin:/bin","PERO_RUN_ID":"2026-12-10T03-00-02Z_k7f2"}},"attempts":[{"number":1,"started_at":"2026-12-10T03:00:03.000Z","ended_at":"2026-12-10T03:00:35.250Z","exit_code":2,"reason":"exit_code","process":{"pid":4242,"start":"linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8412345"},"log_stop":"write_failed"}]}
```

**Y2.** A step that succeeded at its second attempt, after a first attempt that ran into the timeout and whose log was given up. It shows that the member belongs to one attempt and says nothing about the status of the step. The run `2026-12-10T03-00-02Z_k7f2`, the step `publish`, the status `success`, no `retry_at`; the invocation has the command `uv run publish.py`, the working directory `/srv/pero/apps/tasks/portal`, the machine `etl-1` and no variable. Attempt 1: `started_at` `2026-12-10T03:12:00.000Z`, `ended_at` `2026-12-10T03:23:00.500Z`, `signal` 9, `reason` `FailureReason::Timeout`, `detail` `the timeout of 10m passed`, the process 5003 with the start `linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8484051`, and the member. Attempt 2: `started_at` `2026-12-10T03:23:10.000Z`, `ended_at` `2026-12-10T03:24:00.000Z`, `exit_code` 0, the process 5010 with the start `linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8551051`, and no member.

```json
{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"publish","status":"success","invocation":{"command":"uv run publish.py","workdir":"/srv/pero/apps/tasks/portal","machine":"etl-1","env":{}},"attempts":[{"number":1,"started_at":"2026-12-10T03:12:00.000Z","ended_at":"2026-12-10T03:23:00.500Z","signal":9,"reason":"timeout","detail":"the timeout of 10m passed","process":{"pid":5003,"start":"linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8484051"},"log_stop":"write_failed"},{"number":2,"started_at":"2026-12-10T03:23:10.000Z","ended_at":"2026-12-10T03:24:00.000Z","exit_code":0,"process":{"pid":5010,"start":"linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8551051"}}]}
```

**The seed of D1 and D0.** A stub of `pero-api`, built with the functions of 154, 151 and 158 and the setter of 4.2:

- the user 1001 with the name `alice`; the space `team`, managed by its folder; `alice` is a reader of `team`;
- the clock is a `ManualClock` at `2026-12-25T03:00:00Z`;
- one run, `RunSeed::new` with the address `team`, `log-demo`, `2026-12-05T00-00-00Z_0000`, the version 1, the copy below, the status `RunStatus::Success` and the interval from `2026-12-04T00:00:00Z` to `2026-12-05T00:00:00Z`, then `ended_at` `2026-12-05T00:02:00Z`;
- the copy of the workflow, 75 bytes, as a Rust string: `"format: 1\nname: log-demo\nsteps:\n  - id: only\n    run: echo\n    timeout: 1m\n"`;
- one step, `StepSeed::new` with the key of the step `only` and `StepStatus::Success`;
- one attempt, `AttemptSeed::new(1, 2026-12-05T00:00:01Z)`, then `ended_at` `2026-12-05T00:01:59Z`, `exit_code(0)`, `line(2026-12-05T00:00:02Z, LogStream::Out, "first")`, `line(2026-12-05T00:00:03Z, LogStream::Err, "second")`, and for D1 `log_stop(LogStopCause::WriteFailed)`.

The caller is `Caller::Local { uid: 1001 }`. The request of `run_show` is `{"space":"team","workflow":"log-demo","run_id":"2026-12-05T00-00-00Z_0000"}`.

**D1.** The answer of `run_show`, status 200, 769 bytes:

```json
{"run":{"space":"team","workflow":"log-demo","run_id":"2026-12-05T00-00-00Z_0000","status":"success","started_at":"2026-12-05T00:00:00.000Z","ended_at":"2026-12-05T00:02:00.000Z","cancel_requested":false,"trigger":{"kind":"schedule","scheduled_for":"2026-12-05T00:00:00.000Z"},"started_by":{"kind":"daemon"},"interval":{"start":"2026-12-04T00:00:00.000Z","end":"2026-12-05T00:00:00.000Z"},"workflow_version":1},"workflow_hash":"sha256:90ee4e243b88840c2fd674457c8325c8cb991532586a2b83679db8770b7d2721","run_attempt":1,"params":{},"overridden":[],"vars":{},"requests":[],"steps":[{"step":"only","needs":[],"status":"success","attempts":[{"number":1,"started_at":"2026-12-05T00:00:01.000Z","ended_at":"2026-12-05T00:01:59.000Z","exit_code":0,"log_stop":"write_failed"}]}]}
```

**D0.** The answer for the same seed without the call of `log_stop`: D1 without the text `,"log_stop":"write_failed"`, 743 bytes.

**L.** The answer of `run_log` for the request `{"space":"team","workflow":"log-demo","run_id":"2026-12-05T00-00-00Z_0000","step":"only"}`, status 200, the same for both seeds:

```json
{"attempt":1,"entries":[{"position":"0","entry":{"kind":"line","at":"2026-12-05T00:00:02.000Z","stream":"out","continued":false,"text":"first"}},{"position":"35","entry":{"kind":"line","at":"2026-12-05T00:00:03.000Z","stream":"err","continued":false,"text":"second"}}],"next":"71","more":false,"ended":true}
```

A client that has L and D1 knows: the log file of attempt 1 of `only` holds two lines and is complete as a file (`ended` true, `more` false), and the wrapper gave it up, so the output of the command may have gone on after `second`.

**D2.** The stub checks nothing about the member. The seed of D1 with three differences: the run has the status `RunStatus::Running` and no `ended_at`; the step has `StepStatus::Running`; and the attempt is `AttemptSeed::new(1, 2026-12-05T00:00:01Z).log_stop(LogStopCause::WriteFailed)` and nothing else. `Stub::new` accepts it, and the answer of `run_show`, status 200, is:

```json
{"run":{"space":"team","workflow":"log-demo","run_id":"2026-12-05T00-00-00Z_0000","status":"running","started_at":"2026-12-05T00:00:00.000Z","cancel_requested":false,"trigger":{"kind":"schedule","scheduled_for":"2026-12-05T00:00:00.000Z"},"started_by":{"kind":"daemon"},"interval":{"start":"2026-12-04T00:00:00.000Z","end":"2026-12-05T00:00:00.000Z"},"workflow_version":1},"workflow_hash":"sha256:90ee4e243b88840c2fd674457c8325c8cb991532586a2b83679db8770b7d2721","run_attempt":1,"params":{},"overridden":[],"vars":{},"requests":[],"steps":[{"step":"only","needs":[],"status":"running","attempts":[{"number":1,"started_at":"2026-12-05T00:00:01.000Z","log_stop":"write_failed"}]}]}
```

No daemon writes such a step state (M3). The example shows only that neither the type nor the stub refuses it (R10, B4).

## 7. The format version, and builds that meet

**The step state stays at version 1.** S2 of 012, as 019 reworded it: “A contracts task that is merged before 300-assembly may add an optional member, a variant or an enum text to version 1 of any of the nine kinds of document, when every document written before the addition still reads, as the same value; it says so in its specification”. This specification says so:

- the task is merged before 300-assembly, which depends on it through 200, 201, 202 and 203, and main holds no `tasks/300-assembly/spec.md` (F2);
- the member is optional;
- every step state written before the task reads as the same value (R1), and a value without the member is written with the bytes of before (W1).

The reasons for version 1 are those of 019, section 7, and they hold for the step state as they did for the step result. One is stronger here: the daemon reads a step state and writes it again, so a version 2 would need the decision that 012 does not have, which `format` a value carries that was read from a file of version 1.

**What meets what.** Measured with the types of main 040a26c on the texts that the prototype wrote (`notes.md`):

| The reader | The document | The result |
| --- | --- | --- |
| A build with this task, `StepState::from_json` | Any step state written before the task | The value, with `log_stop` `None` in every attempt (R1) |
| A build with this task, a client of `run_show` | An answer of a daemon from before the task | The answer; it never has the member |
| A build from before this task, `StepState::from_json` | A step state with no member in any attempt | The value: the bytes are those that the older build writes (W1) |
| A build from before this task, `StepState::from_json` | A step state with the member in an attempt, also as `null` | `ReadError::Invalid`: “the step state is not valid: unknown field `log_stop`, expected one of `number`, `started_at`, `ended_at`, `exit_code`, `signal`, `reason`, `detail`, `process`” |
| A client from before this task | An answer of `run_show` without the member | The answer |
| A client from before this task | An answer of `run_show` with the member | `ResponseError::Malformed { command: "run_show", status: 200, .. }`, with the same text of `serde_json` |

**How the two losing rows come about, and why they get no rule.**

- **Nothing writes the member before 300-assembly.** Only the daemon writes a step state, and the daemon of every build before 300 has the stub engine, which never sets the member (D8, M5). So a step state or an answer with the member comes from a build with 300 or later, or from the stub of `pero-api` in a test.
- **The step state.** The losing row needs a data root that a build with 300 wrote and a daemon from before this task that reads it: a rollback from an assembled Pero to a development build that has the stub engine and runs no step for a user. Such a daemon cannot read the step state of a run that has such an attempt, neither to show it nor to go on with it after a restart.
- **The answer.** A client and a daemon of different builds meet after the binary is replaced and before the daemon is restarted (013, the note for 152, and A16). The losing row needs a daemon with 300 and a client from before this task, and then only a run with an attempt whose log was given up fails to show; the CLI says that the daemon may be of another version (013, the note for 152).
- **A rule cannot help.** A rule of the contracts does not reach a build that is already built, and the one rule that would, passing over unknown members, is what `CLAUDE.md` forbids. 019, section 13 already asks 300, 301 and 232 that the instructions for an upgrade and a rollback say what to do; nothing is added to that note.

**If the person refuses version 1** (assumption A2 of 019, which covers this task): a contracts task raises `StepState::FORMAT` to version 2 with the changes that 019, section 7 lists for the step result. The member, its name, its place and its meaning stay as they are here.

## 8. The changed texts of 012 and 013

Seven places. The developer makes these edits after the design is approved. Line numbers are those of main 040a26c, and main 666bd27 has the two files unchanged. Every old text below, and every line after which something is added, occurs exactly once in its file. The new text holds from the merge of 024.

**T1. 012, the pointer.** A new paragraph directly under the paragraph of line 5 (“Task 019-contracts-step-log-state added to this specification, …”), with an empty line before and after it:

```text
Task 024-contracts-attempt-log-stop added to this specification, without a change of an existing member, of an example or of a format version: the member `log_stop` of `Attempt` (S8, the code block of section 5.5 and the line under it, and D1). It is an addition that S2 lets a contracts task make to version 1 of the step state before task 300-assembly is merged. The old and the new text of each stand in section 8 of `tasks/024-contracts-attempt-log-stop/spec.md`. This file holds the new text, and it holds from the merge of 024.
```

**T2. 012, decision S8** (line 50). Old:

```text
| S8 | An attempt | Number, start time, end time, exit code, failure reason, as the concept lists them; and the signal that ended the command, one line of detail, the process | Concept “State files”, “Process tracking”. Assumption A4 |
```

New:

```text
| S8 | An attempt | Number, start time, end time, exit code, failure reason, as the concept lists them; and the signal that ended the command, one line of detail, the process, and, when the wrapper gave up the log of the attempt, why (text of 024: this last clause) | Concept “State files”, “Process tracking”. Assumption A4, and for the log assumption A1 of 024 |
```

**T3. 012, the code block of section 5.5.** Directly after line 411, `    pub process: Option<ProcessRef>,`, and before the closing brace of `Attempt`, six lines:

```text
    /// Present when the wrapper gave up the log of the attempt, with the cause: the log stops
    /// before the end of the output, and the rest of the output is in no log. The daemon
    /// copies it from `StepResult::log_stop` when it records the end of the attempt. Absent
    /// while the attempt runs, for an attempt that ended without a step result, and when the
    /// wrapper did not give the log up.
    pub log_stop: Option<LogStopCause>,
```

**T4. 012, the line under that code block** (line 492). Old:

```text
The enum `LogStopCause` and the member `log_stop` of `StepResult` are of 019.
```

New:

```text
The enum `LogStopCause` and the member `log_stop` of `StepResult` are of 019. The member `log_stop` of `Attempt` is of 024.
```

**T5. 012, statement D1, the row of `Attempt`** (line 693). Old:

```text
| `Attempt` | `number`, `started_at` | `ended_at`, `exit_code`, `signal`, `reason`, `detail`, `process` |
```

New:

```text
| `Attempt` | `number`, `started_at` | `ended_at`, `exit_code`, `signal`, `reason`, `detail`, `process`, `log_stop` (of 024) |
```

S2 of the schemas of 012 (“`properties` whose names are exactly the required and the optional members of D1 … for `RunRequest`, `Invocation`, `Attempt` and `ProcessRef`”) needs no edit: with T5 it says what S1 of this specification says.

**T6. 013, the pointer.** A new paragraph directly under the paragraph of line 5 (“Task 021-contracts-run-list-next reworded statements of this specification, …”), with an empty line before and after it:

```text
Task 024-contracts-attempt-log-stop gave `Attempt` of 012 the optional member `log_stop`, which the answer of `run_show` carries in `StepView::attempts` (D12 and assumption A8: the views hold the member types of the state documents as they are). No type that this specification defines changes, and no request. B20 got one parenthesis on what a client may conclude from the whole log of an attempt that has the member. The old and the new text stand in section 8 of `tasks/024-contracts-attempt-log-stop/spec.md`. This file holds the new text, and it holds from the merge of 024.
```

**T7. 013, statement B20** (line 951). Old:

```text
- B20. `run_log` never waits for output. A client follows a log by asking again, and has the whole log when an answer has `ended` true and `more` false.
```

New:

```text
- B20. `run_log` never waits for output. A client follows a log by asking again, and has the whole log when an answer has `ended` true and `more` false. (Text of 024: the whole log is the log file as the wrapper wrote it. When the attempt of the answer has the member `log_stop` in the answer of `run_show`, the wrapper gave the log up: the log ends before the end of the output, and the rest of the output is in no log. A client says so with the log and does not show the end of such a log as the end of the output. No answer of `run_log` carries the member; the two answers are joined by the step and the number of the attempt.)
```

B20 stays true as it stood (019, assumption A7): it is a statement about the log file. The parenthesis adds what the file cannot say.

**Texts that become true and are not edited.** 121, D15, LIM13 and A13, as 123 reworded them, say that a client of the API cannot tell such a log from a complete one “until 024-contracts-attempt-log-stop is merged and the engine copies the member into the step state”. They name both conditions, so they stay correct after this merge and after that of 200, and no task edits them.

## 9. The frozen acceptance tests

### 9.1 What changes

Eight lines in seven frozen files of six closed tasks. The acceptance test author of this task makes them, with the new target, as changes that this specification review approves. Line numbers are those of main 040a26c; main 666bd27 has the seven files unchanged.

| # | File | Task | Where | Old | New |
| --- | --- | --- | --- | --- | --- |
| 1 | `tests/acceptance/tests/contracts_state/examples.rs` | 012 | In `e3_filled()`, the literal that begins at line 391, after line 399, `            process: Some(process(4242, "8412345")),` | Nothing | `            log_stop: None,` |
| 2 | The same | 012 | In `attempt()`, the literal that begins at line 583, after line 591, `        process: None,` | Nothing | `        log_stop: None,` |
| 3 | `tests/acceptance/tests/contracts_state/schemas.rs` | 012 | In case 45, the list of optional members of `Attempt`, after line 102, `            "process",` | Nothing | `            "log_stop",` |
| 4 | `tests/acceptance/tests/state_runs/step_state.rs` | 110 | In case 43, the literal that begins at line 22, after line 30, `        process: None,` | Nothing | `        log_stop: None,` |
| 5 | `tests/acceptance/tests/state_logs/support.rs` | 112 | In `att()`, the literal that begins at line 330, after line 338, `        process: None,` | Nothing | `        log_stop: None,` |
| 6 | `tests/acceptance/tests/state_prune/support.rs` | 113 | In `attempted()`, the literal that begins at line 862, after line 870, `            process: None,` | Nothing | `            log_stop: None,` |
| 7 | `tests/acceptance/tests/ops_prune/support.rs` | 230 | In `attempted()`, the literal that begins at line 1644, after line 1652, `            process: None,` | Nothing | `            log_stop: None,` |
| 8 | `tests/acceptance/tests/ops_wire_prune/support.rs` | 233 | In `attempted()`, the literal that begins at line 293, after line 301, `            process: None,` | Nothing | `            log_stop: None,` |

Each added line has the indentation of the `process` line above it: twelve spaces in lines 1, 3, 6, 7 and 8, eight spaces in lines 2, 4 and 5. `cargo fmt --check` accepts the eight lines as they stand here (measured).

**One expected value of a frozen case changes, with line 3.** Case 45 of 012 (“the schema of a struct inside a document is a closed object”) compares the names in `properties` of the schema of `Attempt`, as a set, with the required and the optional members that the test lists. With line 3 it expects the property `log_stop`. The change is right: case 45 tests D1 and S2 of 012, and T5 amends D1. After the line, the call of the case for `Attempt` reads:

```rust
    is_a_closed_object(
        &schema::<Attempt>(),
        &["number", "started_at"],
        &[
            "ended_at",
            "exit_code",
            "signal",
            "reason",
            "detail",
            "process",
            "log_stop",
        ],
    );
```

Lines 1, 2 and 4 to 8 change no expected value: they build the values that the cases built before, and those values are written with the bytes of before (W1).

### 9.2 Why none can be avoided

- Lines 1, 2 and 4 to 8. Rust refuses a struct literal that does not name every field, and 012 gives the documents no constructor and no default (decision S6). These seven are all the complete `Attempt` literals under `tests/acceptance/`. Any member of `Attempt`, whatever its name and type, breaks them.
- Line 3. Case 45 compares the names in `properties` of the generated schema with its list. A member that is in the type is in the schema.

A design that changes no frozen line records the fact outside `Attempt`: a member of `StepState` beside `attempts`, or a member of `StepView`. Neither was taken. The fact belongs to one attempt, and a step can have several; a member of `StepState` would be a list or a map of attempt numbers that repeats what the attempts already key; a member of `StepView` would need a second source in the daemon, because the view is built from the step state.

### 9.3 What does not change, and how it was measured

The prototype was built on main 040a26c: the member, and `log_stop: None,` at every site that the compiler named. `cargo test --workspace --locked --no-fail-fast` then ran 3 577 tests: 3 576 passed and one failed, case 45 of 012. With line 3 the target `contracts_state` passes with its 50 tests. So:

1. **The compiler names fifteen sites,** and no other: the eight of section 11 in `crates/` and the seven of 9.1.
2. **One frozen test fails,** and line 3 is its whole change.
3. **Every other frozen target passes unchanged,** among them those that hold an attempt or an answer with attempts: `contracts_api` (85 tests), `contracts_step_log_state` (20), `api_stub_runs` (40), `api_stub_log` (42), `state_runs` (76), `state_logs` (67), `state_prune` (73), `ops_prune` (93), `ops_wire_prune` (47), `skeleton` (43) and `dashboard_ui` (49). The texts of 012 (E3, C8, C9, C20) and the answers that 013, 151 and 158 compare hold no member, and a value without it is written as before (W1).
4. **No frozen test stores a schema** or compares a description; case 45 is the only one that lists the properties of `Attempt`.
5. **The unit tests** of `pero-contracts` (162), `pero-api` (91), `pero-state` (138), `pero-wrapper` (146) and `pero` (33) pass with the lines of section 11.

Not all complete literals of the file `contracts_state/examples.rs` break: of its seven hits for `Attempt {`, one is a signature and four are literals with `..attempt(…)`, which a new field does not break. 019, section 12 counted six complete literals there; two is the measured number.

### 9.4 A site that appears later

The lists of 9.1 and of section 11 are those of main 040a26c. The search is `grep -rnE "(^|[^A-Za-z])Attempt \{" crates tests --include="*.rs"`. At 040a26c and at main 666bd27 it has 33 hits in 13 files: the fifteen complete literals; nine literals with `..`; the declaration of the type; five function signatures; and three hits in `crates/pero-config/src/links.rs`, which are a private type of that crate with the same name and not the type of the contracts. The branch of 137, which works in that file, has the same thirty hits outside it and no new site.

This specification approves the same change for every complete literal of `pero_contracts::state::Attempt`, wherever it appears before the merge: one added line `log_stop: None,` directly after the line of the `process` member, with its indentation. The acceptance test author repeats the search at the freeze, and whoever updates the task branch with main repeats it. A new site in `crates/` gets the line from the developer (K1). A new site in a frozen file gets it from the acceptance test author, and the main session records the new commit; it is no new finding against this design. The compiler is the last word: a literal that the search misses fails with a missing field.

### 9.5 For the freeze check of the main session

The files under `tests/acceptance/` that this task adds or changes are: every file of the new folder `tests/acceptance/tests/contracts_attempt_log_stop/`, and the seven files of 9.1. `tests/acceptance/Cargo.toml` and `Cargo.lock` do not change: Cargo finds the new target by its folder, and the crate already lists `pero-contracts`, `pero-api`, `pero-workflow`, `serde`, `serde_json`, `schemars` and `jsonschema` (the prototype of the target built without a change of the manifest).

Between the acceptance step and the development the whole acceptance crate does not compile on this branch, because the seven literals name a field that does not exist yet. That is the usual state of a contracts task before its code (019, section 9.5).

## 10. The published schemas

**What changes.** The schema that `schemars` generates for `Attempt` gains the property `log_stop` and the definition `LogStopCause`; measured, they are:

```json
{"anyOf":[{"$ref":"#/$defs/LogStopCause"},{"type":"null"}],"description":"Present when the wrapper gave up the log of the attempt, with the cause: the log stops\nbefore the end of the output, and the rest of the output is in no log. The daemon\ncopies it from `StepResult::log_stop` when it records the end of the attempt. Absent\nwhile the attempt runs, for an attempt that ended without a step result, and when the\nwrapper did not give the log up."}
```

```json
{"description":"Why the wrapper gave up the log of an attempt.","oneOf":[{"const":"write_failed","description":"A write to the log failed, for example on a full disk.","type":"string"}]}
```

With those two set aside, the schema of `Attempt` generated from the new type equals, as a JSON value, the schema that main generates, and so do the schemas of `StepState` and of `RunDetail`, where the two additions stand in `$defs.Attempt.properties` and in `$defs` (measured against the schemas of main 040a26c). The shapes are shown for the reviewer; S1 to S4 say what is contract.

**What Pero publishes.** `CLAUDE.md`, “JSON Schema”, names it: the workflow format and the inputs of API and MCP commands. `Attempt` is in neither, and no request schema names the member (S4). The answer schema of `run_show`, which `CommandInfo::response_schema` generates, gains the member by itself. No schema is stored in the repository, and none is written by hand.

## 11. Ownership, files and dependencies

The task owns the step state contract. It may touch these files and no other. Line numbers are those of main 040a26c.

| File | Who | What |
| --- | --- | --- |
| `crates/pero-contracts/src/state/step.rs` | Developer | The member with its comment and its attribute, after line 166; in the unit tests of the file, `log_stop: None,` in the one complete literal, after line 317 (`                }),`, the end of its `process` member); the cases of kind U |
| `crates/pero-api/src/stub/runs.rs` | Developer | `log_stop: None,` in the literal of `AttemptSeed::new`, after line 51; `LogStopCause` in the import of `pero_contracts::state`; the setter of 4.2 after the function `process`, which ends at line 100 |
| `crates/pero-api/src/tests/stub_runs.rs` | Developer | The cases of kind U for the setter |
| `crates/pero-state/src/file/logs/tests.rs` | Developer | The line, in the literal of `att()`, after line 110 |
| `crates/pero-state/src/file/prune/tests.rs` | Developer | The line, in the literal that begins at line 396, after line 404 |
| `crates/pero/src/engine.rs` | Developer | The line twice: in the literal of the stub engine that begins at line 90, after line 98, which is product code; and in `started()` of its unit tests, after line 274 |
| `crates/pero/src/tests.rs` | Developer | The line twice: after line 722, `            process: None,`, and after line 766, `            process: Some(process),` |
| `tasks/012-contracts-state/spec.md` | Developer | T1 to T5 of section 8 |
| `tasks/013-contracts-api/spec.md` | Developer | T6 and T7 of section 8 |
| `tests/acceptance/tests/contracts_attempt_log_stop/**` | Acceptance test author | The new target |
| The seven files of section 9.1 | Acceptance test author | The eight lines |
| `tasks/024-contracts-attempt-log-stop/**`, and the section `## 024-contracts-attempt-log-stop` of `docs/open-questions.md` | Every role, its own files | |

**What must be in this pull request for the workspace to build, and what needs nothing.**

| Crate | Changes | Why |
| --- | --- | --- |
| `pero-contracts` | The member | The task |
| `pero-api` | One line of product code in the stub, and the setter | The line: the compiler. The setter: decision D10 |
| `pero-state` | Two lines, both in unit tests | The compiler |
| `pero` | Four lines: one of product code in the stub engine, three in unit tests | The compiler. The crate `pero` is otherwise untouched, and case 67 of 233, which reads its source, passes with the four lines (measured) |
| `pero-acceptance` | The eight frozen lines and the new target | The compiler and case 45; this task’s tests |
| `pero-wrapper`, `pero-workflow`, `pero-config`, `pero-access`, `pero-platform`, `pero-ops`, `pero-preflight`, `pero-engine`, `pero-scheduler`, `pero-dashboard` | Nothing | None builds an `Attempt` of the contracts (the search of section 9.4). The wrapper writes step results, not step states |
| `crates/pero-dashboard/ui/` | Nothing | Its sources are `App.tsx` and `main.tsx`, which hold no type of a run |

The lines outside `crates/pero-contracts/` are in crates that this task does not own. They are allowed because the workspace does not build without them, and they are held to K1: one line per literal and nothing else. The setter is the one exception, with its reasons in section 2.

Not touched: every `Cargo.toml`, `Cargo.lock`, `CLAUDE.md`, `src/lib.rs`, `src/state/mod.rs` and `src/api/` of the contracts crate, `crates/pero-wrapper/`, the specifications of 015, 016, 019, 110, 112, 113, 121, 123, 151 and 158, and the test cases of 012 and 013.

**Dependencies.** None is added, removed or changed. No technical decision of `CLAUDE.md` is touched.

**The size.** Small: seven lines of product code in the contracts crate, eight in the stub, eight single lines at the literals of four crates, unit tests in two files, seven places of two specifications, one new acceptance target and eight frozen lines. One pull request.

**The order of the work.** The acceptance test author writes the new target and makes the eight lines. The developer adds the member, the lines of K1, the setter and the unit tests, makes the edits of section 8, runs `scripts/check.sh` and writes in `notes.md` what was done. The comment lines of the member stay as 4.1 gives them; the longest has 94 columns, and `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings` accept the prototype (measured).

## 12. Split, and what is left to other tasks

**No split.** The task is one short pull request. What 200 needs of it is the member of `Attempt`, with the lines that the compiler asks for; the setter of the stub and the texts of section 8 are for 152, 153 and 161, and ride along because they are a few lines (section 2).

**No new task is proposed.** What follows is already on the board: 200 copies the member (section 13), and 152, 153 and 161 show it (section 14).

**The notes that earlier reviews passed to a contracts task that passes by.** They come from section 12 of `tasks/221-apply-versions/spec.md`, “Needed in a contract”. 221 was merged into main (5d6634d) while this design ran; this branch is from 040a26c and does not hold its folder. None of the three is taken:

1. **016, B31: `previous` is also absent when a damaged record was replaced.** It is not only a wording of a document. 111, section 12 has the same remark for the comments of `AcceptedWorkflow::version` and of `ApplyOutcome::Created`, which are source of two contract types and the `description` of their schemas. The sentence of B31 and the two comments say one thing and belong in one change.
2. **016, B32: a delete of a workflow with a damaged record answers `internal` although the workflow is removed.** One sentence, and by itself it is a wording change. It is left with the first, so that the notes of 221 are read against 016 once, by a task whose worktree holds the folder of 221 and whose reviewer can check the sentence against DM3 of 221 there.
3. **016, Q13: should a source root follow the rule of a configured root.** This is no wording: it is a question for the person and, if the answer is yes, a new clause of `WorkflowApplyRequest::validate` with its tests.

They stay with the next contracts task that touches 016, 022 or 025. Nothing waits for them: 221 is merged and behaves as its own specification says.

## 13. The rule for 200

This task builds no engine code. 200-engine-core takes these statements into its own specification and tests them; they follow from M1 to M4.

- E1. **The copy.** When the engine records the end of an attempt from a usable step result, it sets `Attempt::log_stop` to `StepResult::log_stop` of that result, as it is, in the same write of the step state that sets `ended_at`. A result is usable when it reads as a step result and names this run, this step and this attempt (120, and `end_attempt` of the stub engine today).
- E2. **No result, no member.** An attempt that ends without a usable result keeps `log_stop` `None`: a lost attempt (no result file, a result that does not read, a result for another attempt), and an attempt whose wrapper could not be started.
- E3. **Once.** The member is set at no other time and is never changed afterwards. A later attempt of the step does not touch the member of an earlier one. If a later task, such as 203 or 212, records the end of an attempt from a result that it found afterwards, E1 holds for that write.
- E4. **Nothing else.** The member decides nothing: not the status of the step, not `reason`, not a retry, not the status of the run, not a hook and not a notification. It is never written into `detail`, which is the line of a failure, while an attempt whose log was given up can succeed (019, M4).
- E5. **Every command.** The same holds for a command of a hook or of a notification, which has the same step state and step result as a step (012, S14).
- E6. **The tests that 200 owes.** A result with the member gives an attempt with it, and the same step status and run status as the same result without it; a result without the member gives an attempt without it; a lost attempt has none; and for a step state with the member, `RunDetail::new` gives a view whose attempt has it.

**What `run_show` then shows.** The attempt with `"log_stop":"write_failed"` as its last member, as D1 of section 6 shows it, through `RunDetail::new` and with no change of the code that answers the command.

## 14. Notes for other tasks

### 200-engine-core

- Section 13 is the rule. The place of the copy in the stub engine of today is `end_attempt` of `crates/pero/src/engine.rs`, in the arm of a usable result; this task leaves that function as it is.
- A step result with a member that the build does not know does not read and counts as no result (019, F3).

### 152-cli, 153-mcp, 161-dashboard-pages

- **Where.** `RunDetail::steps[i].attempts[j].log_stop`, an `Option<LogStopCause>`; in JSON the last member of the attempt, `"log_stop":"write_failed"`, absent otherwise. `run_list` has no attempts and never shows it.
- **What to say.** With the attempt and with its log, in words such as “the log is incomplete: a write to the log failed”, so that a person or an agent does not read the end of such a log as the end of the output (B20 of 013 with T7).
- **When it is known.** Only after the attempt has ended. A client that follows a log asks `run_show` once after the answer of `run_log` with `ended` true, and says it then. The two answers are joined by the step and by `RunLogResponse::attempt`.
- **It says nothing about success.** A step whose log was given up can succeed (Y2 of section 6).
- **How to test it.** `AttemptSeed::log_stop(LogStopCause::WriteFailed)` on a seed of the stub; the seed of section 6 is one. A seed that does not call it never shows the member.
- **The cause.** Product code may `match` on `LogStopCause`, so that a second cause breaks the build where it must be handled; print the cause with `as_str()` where no sentence is written for it.
- **161.** The dashboard has no type of a run yet. Its type of an attempt gets an optional member `log_stop` whose only text is `write_failed`.
- **Builds.** Answers are read strictly and client and daemon come from the same build (013, A16); section 7 has what an older client does.

### 151, 158, 303, 304 and the stub

Nothing changes. `run_show` passes `Attempt` through, and `run_log` reads the log and holds no member (V4). The statements of 151 and 158 about `AttemptSeed` hold as they stand, read with B1 to B3.

### `pero-state` (110, 112, 113, 114)

Nothing changes. The store writes and returns a step state whole.

### 300-assembly, 301 and 232-ops-install

Nothing beyond the note of 019, section 13. From the merge of 300 on, the binary sets the member (M5), and an addition to a state document raises its format version (012, S2).

### The acceptance test author

- The eight lines are exactly those of section 9.1. Record line 3 in `notes.md` as what it is: the expected set of optional members of case 45 of 012 for `Attempt`.
- Repeat the search of section 9.4 at the freeze. The compiler is the last word.
- The crate does not compile until development (section 9.5). The scratch probe of the design, with every expected value of `test-cases.md` as an assertion that passed on the prototype, is in `target/design1-024/ws/tests/acceptance/tests/probe_024/main.rs`, as long as the scratch folder is there. It is scratch and not a test to copy file by file: write the target from the test cases.
- Copy the texts from section 6. The text of Y1 has 743 bytes with its line feed, so case 19 has 742 prefixes.
- Keep to one complete literal of `Attempt` in one helper, and build the stub only through the builders.
- Do not `match` on `LogStopCause` in the frozen target; compare with `==`. A second cause may be added before 300-assembly is merged (012, S2) and would break a `match` that names every variant, and a wildcard arm does not pass the linter while the enum has one variant.
- No case needs a file, a folder, a clock that moves or a process.

### The main session

- The freeze of this task covers every file of `tests/acceptance/tests/contracts_attempt_log_stop/` and seven files of closed tasks (section 9.5): `contracts_state/examples.rs` and `contracts_state/schemas.rs` (012; two lines and the expected value of case 45), `state_runs/step_state.rs` (110), `state_logs/support.rs` (112), `state_prune/support.rs` (113), `ops_prune/support.rs` (230) and `ops_wire_prune/support.rs` (233), one line each. The seven files reach main with 024, so the new freeze commit of those six tasks for these files is the commit of the acceptance step of 024.
- A session in flight that writes a new complete `Attempt` literal before 024 is merged will need the line of 9.4 when it meets 024. Today no branch has one (137 was searched).
- 200 may start its design when this design is approved, if the main session wants to save time: sections 4 and 13 are all it reads of this task. Its development needs the merge.
- The three notes of 221, section 12 stay on the list for 022 or 025 (section 12).
- `docs/open-questions.md`: the section of this task stands directly after the section of 019, which it continues, and not at the end of the file, so that it merges with the sections that main gained at the end since the branch was created (221, 155).
- For the person: A2 and A10.

## 15. Assumptions

Each is recorded in `docs/open-questions.md` under `## 024-contracts-attempt-log-stop`. A2 and A10 are for the person.

- A1. A client sees the fact as the member `log_stop` of the attempt, in the answer of `run_show`, with the name, the type and the one text of the member of the step result. No other answer carries it, and `RunLogResponse` does not change (decisions D1 to D4). The concept lists what an attempt shows (“all attempts with times and the failure reason”) and says nothing of a log that could not be written.
- A2. **For the person, with A2 of 019.** The step state stays at format version 1, by the sentence that 019 put into S2 of 012 and that the person has still to confirm. This is its second use. If the person refuses it, the step state becomes version 2 with the step result (section 7).
- A3. A build from before this task does not read a step state or an answer of `run_show` that holds the member, and no rule is added for that. Before 300-assembly no build writes the member, so the pair needs an assembled Pero on one side and a development build on the other (decision D6, section 7).
- A4. The daemon sets the member only by copying it from the usable step result when it records the end of the attempt; an attempt without a usable result has none; the member decides nothing else (decision D7, M1 to M4, section 13). 200 builds and tests it.
- A5. The stub engine of the binary does not copy the member. Until 300-assembly replaces it, no build of `pero` sets the member, and absence says nothing (decision D8, M5).
- A6. The lines `log_stop: None,` outside the contracts crate and in frozen files of 012, 110, 112, 113, 230 and 233 are part of this task, and so is one line of an expected value: the set of optional members that case 45 of 012 expects for `Attempt` (decision D9, section 9).
- A7. The setter `AttemptSeed::log_stop` of the stub of `pero-api` is part of this task, although the compiler does not ask for it (decision D10).
- A8. 012 gets five marked places and 013 two; B20 of 013 keeps its sentence and gains a parenthesis; no rule of 013 changes (decision D11, section 8).
- A9. The two wordings for 016 and the question on Q13 of 016 from 221, section 12 are left to 022 or 025 (decision D12, section 12).
- A10. **For the person: what is lost if this task is struck** (A4 of 019). `Attempt` then stays as it is, and the fact that a log was given up stays in two places: the result file in the run folder, which the daemon and a reader of the data root see, and one `warn` line in the daemon’s log. No command of the API shows it. The CLI, the MCP tools and the dashboard present a log that stops in the middle as they present a complete one, and an agent that investigates a run through MCP, which is how the concept expects agents to work, reads the end of such a log as the end of the output; LIM13 of 121 then holds for good. The engine of 200 reads the member and has nowhere to put it. Nothing else is lost: steps run, logs are written as far as they can be, and the result file keeps the fact. The case is rare: it needs a write to a log to fail and the write of the result in the same folder to succeed.

**Not verified.**

- `scripts/check.sh` was not run on the prototype: its parts were, apart from the build of the dashboard (`cargo check --workspace --all-targets`, `cargo test --workspace`, `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`), on macOS only. No Linux run.
- The prototype is from main 040a26c. Main is 666bd27 now; it was searched for sites (section 9.4) and compared in the files of section 11 and of 9.1, which are unchanged, but the prototype was not rebuilt on it.
- The acceptance cases are written as assertions of a scratch probe that passed on the prototype, not as the target. The unit cases were not written.
- The edits of section 8 were not applied to a copy. Each old text and each line that an edit names was counted to occur once.
