# 019-contracts-step-log-state: specification

Design pass 1, iteration 1.

This is a contracts task. It adds one optional member and one small enum to the step result of `pero-contracts`, and it edits eleven places of `tasks/012-contracts-state/spec.md`, the approved specification of a closed task. This task is the specification review for that edit and for seven lines of frozen acceptance tests of other tasks. The texts are given exactly, so that the developer and the acceptance test author copy them and the reviewers compare them.

## 1. Scope

The board line: “Recommended by 121 design review 1, finding F3: an optional member of `StepResult` that the wrapper sets when it gave up writing the log after a failed append, so that a client of the API can tell a log that stops in the middle from a complete one. A contracts task, by the contracts owner.” It depends on 012, which is merged. 123-wrapper-log-cap waits for it, and through 123 the assembly task 300.

In scope:

| Item | Where | What |
| --- | --- | --- |
| The enum | `pero_contracts::state::LogStopCause` | New. One variant, `WriteFailed`, written `write_failed` |
| The member | `pero_contracts::state::StepResult::log_stop` | New. `Option<LogStopCause>`, left out when empty, declared last |
| The meaning | Section 5, statements M1 to M7 | When the wrapper sets the member, what its absence means, what a reader may conclude |
| The format version | Section 7; S2 of 012 | The step result stays at version 1. One sentence of S2 says why that is allowed before the first release |
| The texts of 012 | Section 8 | Eleven places of `tasks/012-contracts-state/spec.md`, each marked as text of 019 |
| The lines that keep the workspace building | Sections 9 and 11 | `log_stop: None,` in every complete `StepResult` literal: four outside the contracts crate, six in frozen acceptance files, and one list line of a frozen file |

Out of scope:

- **Setting the member.** `pero-wrapper` writes `None` on every path after this task, also after a failed append. 123 sets it (statement M6; section 13).
- **Showing the member to a client of the API.** No answer of the API carries the step result (section 3). `Attempt`, `StepState`, `StepView`, `RunDetail` and `RunLogResponse` are not changed, and no word of `tasks/013-contracts-api/spec.md` is. Section 12 proposes the task that closes this.
- **The size cap of a log.** A log with a dropped middle is not a log that was given up, and it gets no member here (decision D5).
- **A member that says the process group had to be killed after the grace** (question GA3 of 122). It is not added; section 13 says what it would cost.
- A new format version, a reader for two versions, a constructor or a default for `StepResult` (012, decision S6).
- The store, the engine, the commands and the stub of `pero-api`.

## 2. Decisions

A decision that the concept does not cover is an assumption: it has a number from section 14 and an entry in `docs/open-questions.md`. Every byte and every result of a read or of a validation that this specification states was measured with a throwaway copy of the type on top of the real crate (`notes.md`).

| # | Decision | Choice | Follows from |
| --- | --- | --- | --- |
| D1 | Where the fact is recorded | In the step result, as the board line says. The wrapper is the only process that sees a write to the log fail, and the step result is the one file it writes | `CLAUDE.md`, “Design rules” (every state file has exactly one writer; the wrapper writes the step result); 121, D15 and section 11.2 |
| D2 | The form of the member | `log_stop: Option<LogStopCause>`, left out when empty: the form of `stop: Option<StopCause>` beside it. Not a flag: the contract rules have one form for a member that may be absent, an `Option`, and a `bool` that is left out when false would be a second one. Not a struct with a number of bytes: the wrapper does not know how much of a failed write the system took (121, G4), and the log itself shows where it ends. Not the text of the system’s error: the daemon’s log has it (121, J3), and a free text in a state file is one more place to keep free of secrets | `CLAUDE.md`, “Contracts” (an `Option` that is left out when empty; enum values are lower-case `snake_case` strings). Assumption A1 |
| D3 | The value | One cause, `write_failed`. It covers every failure of something the wrapper had to do to the file to write the log, after the log was created | 121, J3 and G4. Assumption A1 |
| D4 | When it is set, and what absence means | Present exactly when the wrapper gave the log up: it stopped writing the log of the attempt before the end of the capture. Absent in every other case, also for an attempt without a log and for a log that could not be created, where `exit` already says so | 121, J1, J3, J4 and H5. Assumption A1 |
| D5 | The cap of 123 | Not a value of this member, and no member of its own. A log with a dropped middle goes on to the end of the output and says itself what was dropped: the header names the note and the note has the numbers (015, H1 and F6), and the API gives the note as an entry (013, B17 and B19). `log_stop` is about a log that holds nothing after some point. If the cap’s own replacement of the file fails and 123 then gives the log up, that is `write_failed`; 123 decides which failures end the log. A later wish to repeat “a middle was dropped” in the result would be another optional member, through a contracts task, not a text of `LogStopCause` | 121, section 11.1 (“the header of the log already says whether it has a note, so the member need not repeat that”); 015, F6 and F7.4. Assumption A3 |
| D6 | The format version | `StepResult::FORMAT` stays `FormatVersion::V1`. By the letter of S2 of 012 a new member raises the version; one marked sentence in S2 says that version 1 is the format of the first release of Pero, and that until then a contracts task may add to it. Section 7 has the reasons and the other choice with its cost | Concept, “Workflow definition” (a format version, “so a newer daemon can read older files”): a build with this task reads every older step result. Assumption A2, **for the person** |
| D7 | An older build and a newer file | A build from before this task answers `ReadError::Invalid` for a result that has the member, and by 120 that counts as no result. No rule is added: such a pair exists only between two development builds (section 7) | 120, section 10 (“A result that cannot be read, or that a newer wrapper wrote, counts as no result”); `CLAUDE.md`, “One binary and the wrapper”. Assumption A5 |
| D8 | Where a client sees it | With this task: in the result file, which only the daemon and a reader of the run folder see. No API answer carries `StepResult` or a part of it. The task that brings the member to a client is proposed in section 12 and is not part of this one | 013, D12 (an answer shows views, “not the state documents themselves”) and sections 5.7 and 5.9 (the types of `run_show` and `run_log`); concept, “API and MCP” (reading run folders directly is fine). Assumption A4, **for the person** |
| D9 | No word of 013 changes | B13 to B20 and the wording of 021 are statements about the log file and stay true: “the whole log” of B20 is the log as it was written. That such a log is not all of the output is what `log_stop` says, in the step result | 013, B19 and B20; 021, sections 4.1 and 4.2. Assumption A7 |
| D10 | The lines outside the contracts crate | A new field breaks every complete struct literal of `StepResult`. This task adds `log_stop: None,` to each: four in `pero-wrapper` and `pero`, and six in frozen acceptance files of 012, 020 and 110. They cannot be tasks of their own, because main would not build in between. The wrapper goes on writing what it writes today | `CLAUDE.md`, “Tests” (it must build and pass after every task; a frozen test changes through specification review). Assumption A6 |
| D11 | The marks in 012 | 012 holds the new text in place: one pointer line under its “Design pass” line, and a short mark at each changed place; the code block of section 5.5 carries no mark, so one line under the block names what is of 019. The new text holds from the merge of 019 | The form that 021 used for 013 (021, decision D10 and section 6). Assumption A9 |
| D12 | The acceptance tests | A new target, `contracts_step_log_state`, for the new member, and seven lines in three frozen files of other tasks (section 9). No frozen case changes what it expects | `CLAUDE.md`, “Tests” |
| D13 | Dependencies | None is added, removed or changed | Lightness budget |

## 3. Who writes the member, who reads it, and what a client sees

**The writer.** The wrapper writes the step result, once per attempt, after the capture has ended and the log file is closed (120, E5; 121, H5). Nothing else writes it.

**The readers, at main 29ab853.**

| Reader | How | What it does with the result |
| --- | --- | --- |
| `pero-state`, `RunStore::step_result` (110, Q3 and Q7) | `StepResult::from_json`, then it compares the run, the step and the attempt with the address | Returns the value whole. It gains the member without a change |
| The run engine (200; today the stub in `crates/pero/src/engine.rs`) | Through the store | Fills `Attempt` of the step state from it: the end time, the exit code or the signal, and the failure reason. A result that does not read makes the attempt lost |
| The acceptance harness and the wrapper tests | `StepResult::from_json` | Compare single members |
| A person or an agent that reads the run folder | The file itself | Sees `"log_stop": "write_failed"` |

**The API.** No answer carries `StepResult` or a part of it. `run_show` answers `RunDetail`, built by `RunDetail::new(state, context, workflow, step_states)`: a step is shown as `StepView`, whose attempts are `state::Attempt` of the step state, which the daemon writes. `run_log` answers `RunLogResponse { attempt, entries, next, more, ended }`, which the store builds from the step state and the log file. The stub of `pero-api` (154, and 156 on its branch) answers the seven run commands with `unavailable` and holds no step of a run.

So with this task and 123 merged, the fact is on disk and reaches the daemon, and **a client of the API still cannot see it**. The purpose of the board line needs one more contracts step, a member of `Attempt` that the daemon copies from the result; section 12 proposes it as `024-contracts-attempt-log-stop` and says why it is not done here.

**What a reader of the result may conclude.** A “build of 123” is one that holds 123, the task that sets the member.

| The attempt | The result | What is known about the log |
| --- | --- | --- |
| Is running | None yet | It grows. Nothing is known about its end |
| Has a result with `log_stop` | `"log_stop": "write_failed"` | The wrapper gave the log up. The log holds the header, whole entries and at most the beginning of one (121, G9). It ends before the output does, and the rest of the output is in no log. The member does not say where in the output that is: it is where the log ends |
| Has a result without `log_stop`, written by a build of 123 or later | No member | The wrapper did not give the log up: it wrote what 121 has it write, to the end of the capture. A dropped middle is named by the log’s own note |
| Has a result without `log_stop`, written by a build from before 123 | No member | Nothing: such a wrapper never sets the member (statement M6) |
| Is lost | None | The log ends wherever the wrapper died, perhaps inside an entry (121, G9). The failure reason `lost` of the attempt says so |

Absence never promises that every byte a process of the step wrote is in the log. 121 has limits of its own that are no giving up: the bound of the capture after the shell has ended, the bytes that the mask holds back, and a line that is cut off (121, H3 and its limits LIM3, LIM6 and LIM11).

## 4. Interface

Everything is public and lives in `pero_contracts::state`. Nothing is re-exported from the crate root.

New, in `crates/pero-contracts/src/state/step.rs`, directly after `StopCause` and its `enum_text!`:

```rust
/// Why the wrapper gave up the log of an attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum LogStopCause {
    /// A write to the log failed, for example on a full disk.
    WriteFailed,
}

impl LogStopCause {
    pub const fn as_str(self) -> &'static str;
}
impl std::fmt::Display for LogStopCause;
```

`as_str` and `Display` come from the macro `enum_text!` of `src/state/text.rs`, as for the seven enums of 012: `enum_text!(LogStopCause { WriteFailed => "write_failed" });`. The macro also gives `as_str` its comment.

Changed: `StepResult` gets one field, declared last. Every other line of the type is as on main.

```rust
/// What the wrapper reports about one attempt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StepResult {
    pub format: FormatVersion,
    pub run_id: RunId,
    pub step: StepKey,
    pub attempt: u32,
    pub started_at: Timestamp,
    pub ended_at: Timestamp,
    pub exit: Exit,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop: Option<StopCause>,
    /// Present when the wrapper gave up the log of the attempt, with the cause: from then on
    /// it wrote nothing more to the log, so the log stops before the end of the output and
    /// the rest of the output is in no log. Absent when the wrapper did not give the log up,
    /// and when the attempt has no log.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub log_stop: Option<LogStopCause>,
}
```

The three documentation comments above (of the enum, of its variant and of the member) are the texts of the source, word for word and line for line; the comments of the other members are those of main and are left out here. `state_file!(StepResult, "step result");` stays as it is, so `KIND` is `step result` and `FORMAT` is `FormatVersion::V1`.

`src/state/mod.rs` adds `LogStopCause` to the names it re-exports from `step`. `src/lib.rs` is not changed.

There is no new error type, no new function besides `as_str`, no exit code and no file format besides the one member.

## 5. Behaviour

“Reading” a type means `serde_json::from_str` or `from_slice` for that type; “writing” means `serde_json::to_string`. `from_json` and `to_json` are the functions of `StateFile` (012, section 5.1). E4, C10, C11 and C12 are the step result examples of 012, section 7; X1 and X2 are the examples of section 6 below. `Invalid` and `Unsupported` are the two variants of `ReadError`, with `kind` equal to `step result`.

### Interface

- I1. `pero_contracts::state::LogStopCause` is a public enum without members, with exactly one variant, `WriteFailed`. Nothing of it is re-exported from the crate root.
- I2. `StepResult` has the public field `log_stop: Option<LogStopCause>`, declared last, directly after `stop`. Its other fields, their order, their types and their attributes, its derives, `KIND` and `FORMAT` are as on main.
- I3. `LogStopCause` is `Debug + Clone + Copy + PartialEq + Eq + std::hash::Hash + Send + Sync + serde::Serialize + serde::de::DeserializeOwned + schemars::JsonSchema`. `StepResult` keeps the bounds that P2 of 012 gives it.
- I4. No other type of `pero-contracts` changes: not `Attempt`, not `StepState`, no type of `api`, `workflow` or `step_log`, and no base type.

### Values

- V1. `LogStopCause::WriteFailed` is written as the JSON string `"write_failed"`. `as_str()` returns `write_failed`, `Display` writes the same text, and `as_str` is a `const fn`.
- V2. `LogStopCause` reads from exactly the string `write_failed`. Any other string is rejected: another case (`"Write_failed"`, `"WRITE_FAILED"`, `"WriteFailed"`), another spelling (`"write failed"`, `"write-failed"`, `"writefailed"`), a space before or after the text, a text of `StopCause` (`"timeout"`, `"requested"`), an unknown text (`"capped"`), the empty string. A number, a boolean, `null` and a list are rejected. An object in the place of the string is not part of the contract, as F15 of 012 says, and no test uses one.

### Writing

- W1. A step result whose `log_stop` is `None` is written without the member, by `to_json` and by `serde_json::to_string`. Its bytes are the bytes that main writes for the same value: E4, C10, C11 and C12 of 012 are unchanged, and D2 and D3 of 012 hold for them as before.
- W2. A step result whose `log_stop` is `Some(LogStopCause::WriteFailed)` is written with `log_stop` as the last member of the document, with the value `"write_failed"`: after `stop` when `stop` has a value, and after `exit` otherwise. X1 and X2 show the exact bytes.
- W3. F2 to F6 of 012 hold for a step result with the member: the layout of `to_json`, equal values give equal bytes, `from_json(&v.to_json()?)` equals `v`, and the JSON value of `to_json` equals `serde_json::to_value(&v)`. `to_json` of a step result whose `format` is not version 1 returns `Err(WriteError::WrongFormat { kind: "step result", found, expected: 1 })` whatever `log_stop` holds.

### Reading

These are about `StepResult::from_json`.

- R1. A document without the member reads with `log_stop` equal to `None`. So every step result that was written before this task reads as the value it read as before.
- R2. A document with `"log_stop": null` reads with `log_stop` equal to `None` (012, F10).
- R3. A document with `"log_stop": "write_failed"` reads with `Some(LogStopCause::WriteFailed)`, wherever the member stands among the members (012, F11).
- R4. `Invalid` for a `log_stop` that is any other string (V2), a number, a boolean or a list, and for a document that has the member twice, also when one of the two is `null`.
- R5. The order of F7 of 012 holds. A document whose `format` is newer than 1 gives `Unsupported`, with `source` equal to `FormatVersionError::Unsupported { found, newest: 1 }`, whatever `log_stop` holds; a `format` that is no format version gives `Invalid`.
- R6. Reading is as strict as before: a member that the type does not have gives `Invalid`, also one whose name is near: `log`, `log_stopped`, `logStop`, `log_stop_cause`.
- R7. P1 of 012 holds: `from_json` returns for any bytes and does not panic. Every prefix of X1 that is shorter than X1 without its final line feed gives an error, and so does a `log_stop` whose value is nested 100 000 levels deep.

### Schemas

- S1. `schemars::schema_for!(StepResult)` gives a root with `"type": "object"` and `"additionalProperties": false`; a `required` list that holds exactly `format`, `run_id`, `step`, `attempt`, `started_at`, `ended_at` and `exit`, as on main; and `properties` whose names are exactly those seven, `stop` and `log_stop`.
- S2. That schema, used with `jsonschema::validator_for`, accepts and refuses what the reader does, for these documents. Valid: X1, X2, E4, C10, C11, C12, X1 without `log_stop`, and X1 with `log_stop` set to `null`. Not valid: X1 with `log_stop` set to another string, a number, a boolean or a list (the inputs of R4 that are one JSON value), X1 with one of the members of R6, and X1 without `exit`.
- S3. `schemars::schema_for!(LogStopCause)` names exactly the text `write_failed`, in one of the two shapes that S4 of 012 allows; the shape is not part of the contract. It accepts the string `write_failed` and refuses another string, `null` and a number.
- S4. Apart from the property `log_stop` and the definition `LogStopCause`, the schema of `StepResult` is that of main, keyword for keyword. The schema of no other type changes (section 10).

### Meaning

M1 to M7 say what the writer does and what the member means. The type checks none of it (012, decision S6): a `StepResult` with any `exit` and any `log_stop` is written and read like any other value. M1 to M5 are what 123 owes; nothing in the code of this task sets the member (M6).

- M1. The wrapper writes `log_stop` with the value `write_failed` exactly when it gave up the log of the attempt: after the log file was created, something that the wrapper had to do to the file in order to write the log failed, and from then on the wrapper wrote nothing more to the log of this attempt. In the wrapper of 121 the one such failure is a failed `LogFile::append` (121, J3). 123 may add failures of the replacement of the file (015, F7.4), when it gives the log up after one.
- M2. With the member present, the log file is as 121 leaves it after J3: the header, whole entries, and at most the beginning of one entry (121, G9), which a reader does not take as an entry (015, F4). What the command wrote from the failed write on is in no log (121, J4).
- M3. The member is absent in every other case: when the wrapper wrote the log to the end of the capture (121, H1); when the step has no log file; when the log file could not be created, where `exit` is `not_started` and its `error` says so (121, J1); and when the command could not be started. A log with a dropped middle is not given up (decision D5): the member is absent, whatever the log dropped.
- M4. The member changes nothing else of the result. `exit`, `stop`, `started_at` and `ended_at` are what they would be without the failure (121, J4), so a step whose log was given up can succeed.
- M5. The member is written with the result, once, after the capture has ended and the log file is closed (121, H5). For an attempt that has a result, present or absent is final, and the log does not change afterwards.
- M6. **Interim (123).** After this task no code sets the member. `pero-wrapper` writes `log_stop: None` on every path, also after a failed append, and J5 of 121 holds as it stands until 123 is merged. Absence in a result that a build from before 123 wrote says nothing about the log.
- M7. An attempt without a result has no member to read: a lost attempt (120, K-L5) leaves a log that ends wherever the wrapper died.

Known limits, none of them new:

- L1. The member says what the wrapper saw. A failure that the system reports only later, for a write that it took, leaves no mark: the wrapper flushes nothing (121, G10).
- L2. With this task alone no client of the API sees the member (section 3; section 12).

### Format

- F1. `StepResult::FORMAT` is `FormatVersion::V1` and `StepResult::KIND` is `step result`, as on main. The constants of the other eight documents are unchanged, and `src/state/file.rs` is not touched: there is one version and one reader.
- F2. S2 of 012 holds as section 8 rewords it: until the first release of Pero a contracts task may add an optional member, a variant or an enum text to version 1 of a kind, when a document written before the addition still reads, as the same value; R1 is that condition for this task.
- F3. A build of Pero from before this task reads a step result without the member as before, and answers `ReadError::Invalid`, with a source that names the unknown field `log_stop`, for one that has it. It never reads such a file as a result with other content.

### The texts of 012

Q1 and Q2 are statements; T1 to T11 are the eleven places of section 8.

- Q1. `tasks/012-contracts-state/spec.md` holds the eleven new texts of section 8 at their places, character for character; the six lines that they replace are gone; no other line of the file differs from main. `git diff -U0` shows eleven hunks, with six removed and twenty-eight added lines, of which five are empty.
- Q2. `tasks/012-contracts-state/test-cases.md` and the examples of section 7 of 012 are not changed. D2, D3, F1 and S2 of 012 hold as they are worded, with D1 as section 8 amends it.

### Workspace

- K1. In `crates/pero-contracts/` the task changes `src/state/step.rs` and `src/state/mod.rs` and no other file.
- K2. In `crates/` outside `crates/pero-contracts/` the diff between main and the task branch holds only added lines that read `log_stop: None,`, one for each complete `StepResult` literal, directly after the line of its `stop` member: four at main 29ab853 (section 11). No other line of another crate is added, removed or changed.
- K3. Under `tests/acceptance/` the diff holds the new folder `tests/acceptance/tests/contracts_step_log_state/` and the seven lines of section 9, and nothing else.
- K4. `scripts/check.sh` passes.
- K5. No `Cargo.toml`, `Cargo.lock`, `CLAUDE.md`, `docs/concept.md`, `docs/later.md`, and no specification of a task other than 012, differs from main.

## 6. Examples

X1 is the value of E4 of 012 with `log_stop` set: attempt 2 of the step `fetch`, ended by signal 15 after the timeout, and the wrapper gave the log up. `to_json` gives exactly these bytes, with one line feed after the closing brace and nothing behind it:

```json
{
  "format": 1,
  "run_id": "2026-12-10T03-00-02Z_k7f2",
  "step": "fetch",
  "attempt": 2,
  "started_at": "2026-12-10T03:01:05.300Z",
  "ended_at": "2026-12-10T03:11:06.000Z",
  "exit": {
    "kind": "signaled",
    "signal": 15
  },
  "stop": "timeout",
  "log_stop": "write_failed"
}
```

As a Rust value: `format: FormatVersion::V1`, `run_id` `2026-12-10T03-00-02Z_k7f2`, `step` the key `fetch`, `attempt: 2`, `started_at` `2026-12-10T03:01:05.300Z`, `ended_at` `2026-12-10T03:11:06Z`, `exit: Exit::Signaled { signal: 15 }`, `stop: Some(StopCause::Timeout)`, `log_stop: Some(LogStopCause::WriteFailed)`.

X1 on one line, what `serde_json::to_string` gives for it:

```json
{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"fetch","attempt":2,"started_at":"2026-12-10T03:01:05.300Z","ended_at":"2026-12-10T03:11:06.000Z","exit":{"kind":"signaled","signal":15},"stop":"timeout","log_stop":"write_failed"}
```

X2 is the value of C10 of 012 with `log_stop` set: a command that exited with 0, whose log was given up. It has no `stop`, so `log_stop` follows `exit`. `serde_json::to_string` gives:

```json
{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"fetch","attempt":1,"started_at":"2026-12-10T03:01:05.300Z","ended_at":"2026-12-10T03:11:06.000Z","exit":{"kind":"exited","code":0},"log_stop":"write_failed"}
```

and `to_json` gives, again with one line feed at the end:

```json
{
  "format": 1,
  "run_id": "2026-12-10T03-00-02Z_k7f2",
  "step": "fetch",
  "attempt": 1,
  "started_at": "2026-12-10T03:01:05.300Z",
  "ended_at": "2026-12-10T03:11:06.000Z",
  "exit": {
    "kind": "exited",
    "code": 0
  },
  "log_stop": "write_failed"
}
```

X1 with its members in the opposite order, which reads as the value of X1 (R3):

```json
{"log_stop":"write_failed","stop":"timeout","exit":{"signal":15,"kind":"signaled"},"ended_at":"2026-12-10T03:11:06Z","started_at":"2026-12-10T03:01:05.300Z","attempt":2,"step":"fetch","run_id":"2026-12-10T03-00-02Z_k7f2","format":1}
```

## 7. The format version

**What 012 says.** Decision S2: “A kind gets a new version when a member, a variant or an enum text is added.” Section 10: the later waves raise the version, “and `from_json` then reads the older version and returns the newest type”. By that letter this task would make the step result version 2.

**What this task does.** The step result stays at version 1, and S2 gets one marked sentence (section 8, T2): version 1 of a kind is the format that the first release of Pero writes; until that release a contracts task may add an optional member, a variant or an enum text to it, and says so in its specification; from the first release on, S2 holds without exception.

**Why.**

1. **The purpose of the format version is kept.** The concept wants it “so a newer daemon can read older files”. A build with this task reads every step result that was ever written (R1).
2. **Nothing has been released.** No task of the board has produced a Pero that a user runs; the assembly (300) and the installation (232) are not built. The only files of the old shape are in data roots of development builds.
3. **The other choice builds what nobody can use.** With version 2, `from_json` needs a second reader for version 1, for files that no released Pero wrote, and the first release would ship a step result of version 2 beside eight documents of version 1.
4. **It would rewrite frozen cases of 012 for nothing.** Version 2 changes what cases 2, 4, 5, 6, 9, 11 and 12 of 012 expect for the step result: `FORMAT` (`skeleton.rs`), `format: FormatVersion::V1` in four values (`examples.rs`), `"format": 1` in the texts of E4 and C10 to C12 (`texts.rs`), and the two loops over the nine documents that expect `newest: 1` and `expected: 1` (`reading.rs`, `writing.rs`). This task changes seven lines and no expectation (section 9).

**An older build and a newer file.** The wrapper is the same executable as the daemon, started by the path that the daemon read at its own start (`CLAUDE.md`, “One binary and the wrapper”). Steps survive a restart of the daemon, so the two can be of different builds:

| The daemon | The wrapper | The result | What the daemon reads |
| --- | --- | --- | --- |
| With 019 | From before 019, still running after a restart of the daemon | Never has the member | The result, with `log_stop` `None` (R1) |
| From before 019, still running while the file at its path was replaced | With 123, started after the replacement | Has the member only when the wrapper gave the log up | `ReadError::Invalid` for such a result (F3). 120 counts that as no result, and the engine makes the attempt lost, as the stub in `crates/pero/src/engine.rs` does today. Every other result reads |
| Either | Of the same build | Either | The result |

The second row is the only one that loses anything, and it needs a daemon of a development build from before this task, a binary of a later development build put in its place without a restart, and a failed write to a log. With version 2 the same daemon would answer `Unsupported` instead of `Invalid`, and 120 treats the two alike. So no rule is added here. After the first release S2 and S3 of 012 hold as written, and a newer file gives `Unsupported`.

**If the person refuses** (assumption A2): a contracts task raises `StepResult::FORMAT` to version 2, teaches `from_json` to read version 1, takes the sentence of 019 out of S2, and changes the frozen cases of point 4 through its own specification review. The member, its name, its value and its meaning stay as they are here, and 123 needs no change beyond `format: StepResult::FORMAT`, which it already writes.

## 8. The changed texts of 012

Eleven places of `tasks/012-contracts-state/spec.md`. The developer makes these edits after the design is approved. Line numbers are those of main 29ab853. Every old text below, and every line after which something is added, occurs exactly once in the file. The edits were applied to a copy and counted (`notes.md`): eleven hunks with `git diff -U0`, six removed lines, twenty-eight added lines of which five are empty.

**The marks.** A reader of 012 sees what this task changed in three ways: the pointer line (T1); a parenthesis at each changed place that names 019 (T2, T3, T4, T8, T9, T10, T11); and, because a comment in a code block is the text of the source and carries no mark, one line under the block of section 5.5 (T7).

**From when.** The new text holds from the merge of 019. Until then the old text holds. Nothing is built on either in between: 123 starts its design after 019 is merged.

**T1. The pointer line.** A new paragraph directly under line 3 (“Design pass 1, iteration 2. What changed after design review 1 is listed in `notes.md`.”), with an empty line before and after it:

```text
Task 019-contracts-step-log-state added to this specification, without a change of an existing member, of an example or of a format version: the enum `LogStopCause` and the member `log_stop` of `StepResult` (S13, the derives and the code block of section 5.5, V1, D1 and assumption A1), and one sentence each in S2 and in the note for 120 in section 10, on the format version before the first release of Pero. The old and the new text of each stand in section 8 of `tasks/019-contracts-step-log-state/spec.md`. This file holds the new text, and it holds from the merge of 019.
```

**T2. Decision S2** (line 42), the cell “Choice”. Old:

```text
One constant per kind of document, `StateFile::FORMAT`, all `FormatVersion::V1` now. A kind gets a new version when a member, a variant or an enum text is added
```

New:

```text
One constant per kind of document, `StateFile::FORMAT`, all `FormatVersion::V1` now. A kind gets a new version when a member, a variant or an enum text is added. (Text of 019: version 1 of a kind is the format that the first release of Pero writes. Until that release, a contracts task may add an optional member, a variant or an enum text to version 1 of a kind and says so in its specification, as 019 does for `log_stop`; a document written before the addition still reads, as the same value. From the first release on, the sentence before this parenthesis holds without exception.)
```

**T3. Decision S13** (line 53), the cells “Choice” and “Follows from”. Old:

```text
Which attempt of which step, the start and end time, how the command ended (exit code, signal, or it could not be started), and why the wrapper stopped it (timeout or a stop request). No measurements | Concept “Process tracking” (exit code and time), “Reliability” (stopping), build plan (the wrapper enforces the timeout). Assumption A1 |
```

New:

```text
Which attempt of which step, the start and end time, how the command ended (exit code, signal, or it could not be started), why the wrapper stopped it (timeout or a stop request), and, when the wrapper gave up the log of the attempt, why (text of 019: this last clause). No measurements | Concept “Process tracking” (exit code and time), “Reliability” (stopping), build plan (the wrapper enforces the timeout). Assumption A1, and for the log assumption A1 of 019 |
```

**T4. The derives** (line 89, section 5). Old:

```text
- The seven enums without members (`RunStatus`, `RunRequestKind`, `StepStatus`, `FailureReason`, `StopCause`, `AcceptedThrough`, `CommandList`) also: `Copy, Hash`.
```

New:

```text
- The seven enums without members (`RunStatus`, `RunRequestKind`, `StepStatus`, `FailureReason`, `StopCause`, `AcceptedThrough`, `CommandList`) also: `Copy, Hash`. So does `LogStopCause`, an eighth enum without members (text of 019).
```

**T5. The enum, in the code block of section 5.5.** Directly after the line `impl std::fmt::Display for StopCause;` (line 454), these eleven lines are added, the first of them empty:

```rust

/// Why the wrapper gave up the log of an attempt.
pub enum LogStopCause {
    /// A write to the log failed, for example on a full disk.
    WriteFailed,
}

impl LogStopCause {
    pub const fn as_str(self) -> &'static str;
}
impl std::fmt::Display for LogStopCause;
```

**T6. The member, in the same block.** Directly after the line `    pub stop: Option<StopCause>,` (line 470), these five lines are added, each indented by four spaces:

```rust
    /// Present when the wrapper gave up the log of the attempt, with the cause: from then on
    /// it wrote nothing more to the log, so the log stops before the end of the output and
    /// the rest of the output is in no log. Absent when the wrapper did not give the log up,
    /// and when the attempt has no log.
    pub log_stop: Option<LogStopCause>,
```

**T7. The line under the block.** A new paragraph between the end of the code block of section 5.5 (line 472) and the heading “### 5.6 Workflow”, with an empty line before and after it:

```text
The enum `LogStopCause` and the member `log_stop` of `StepResult` are of 019.
```

**T8. Statement V1.** A new paragraph between the table of V1 (its last row is the one of `CommandList`, line 617) and “- V2.”, with an empty line before and after it:

```text
`LogStopCause` is an eighth enum without members, with one variant and its text: `WriteFailed` `write_failed`. V1, V2 and S4 hold for it as for the seven. (Text of 019.)
```

The first sentence of V1 (“The seven enums without members …”) and the table stay as they are, so the frozen cases 29, 30 and 47 of 012, which name “the seven enums of V1”, read as before.

**T9. Statement D1** (line 662), the row of `StepResult`. Old:

```text
| `StepResult` | `format`, `run_id`, `step`, `attempt`, `started_at`, `ended_at`, `exit` | `stop` |
```

New:

```text
| `StepResult` | `format`, `run_id`, `step`, `attempt`, `started_at`, `ended_at`, `exit` | `stop`, `log_stop` (of 019) |
```

**T10. The note for 120** (line 1071, section 10). Old:

```text
- 120: writes `StepResult`. A daemon that reads a result written by a newer `pero wrapper`, after the binary was replaced on disk, gets `ReadError::Unsupported`; the wrapper task decides what the step becomes then.
```

New:

```text
- 120: writes `StepResult`. A daemon that reads a result written by a newer `pero wrapper`, after the binary was replaced on disk, gets `ReadError::Unsupported`; the wrapper task decides what the step becomes then. (Text of 019: between two builds from before the first release of Pero it can be `ReadError::Invalid` instead, for a result with a member that the older build does not know, see S2. 120 counts both as no result.)
```

**T11. Assumption A1** (line 1082, section 11). Old:

```text
- A1. The wrapper’s result file is the `StepResult` document: the run, the step key, the attempt number, the start and end time, how the command ended, and why the wrapper stopped it. It has no measurements.
```

New:

```text
- A1. The wrapper’s result file is the `StepResult` document: the run, the step key, the attempt number, the start and end time, how the command ended, and why the wrapper stopped it. It has no measurements. (019 added why the wrapper gave up the log of the attempt.)
```

**Not changed in 012**, and still right: F3 (members are written in the order of declaration, so `log_stop` is last), F10 and F11, S2 of its schemas (which names “the optional members of D1”), the sentence of section 10 on the later waves (they come after the first release), the examples, and `test-cases.md`. The section `## 012-contracts-state` of `docs/open-questions.md` is a record of that design and is not edited.

## 9. The frozen acceptance tests

### 9.1 What changes

Seven lines in three frozen files of three closed tasks. The acceptance test author of this task makes them, with the new target, as changes that this specification review approves. Line numbers are those of main 29ab853.

| # | File | Task | Where | Old | New |
| --- | --- | --- | --- | --- | --- |
| 1 | `tests/acceptance/tests/contracts_state/examples.rs` | 012 | Line 110, the list of optional members in `document!(StepResult, …)` | `    ["stop"]` | `    ["stop", "log_stop"]` |
| 2 | The same | 012 | In `e4()`, after line 414, `        stop: Some(StopCause::Timeout),` | Nothing | `        log_stop: None,` |
| 3 | The same | 012 | In `c10()`, after line 659, `        stop: None,` | Nothing | `        log_stop: None,` |
| 4 | The same | 012 | In `c11()`, after line 675, `        stop: None,` | Nothing | `        log_stop: None,` |
| 5 | The same | 012 | In `c12()`, after line 692, `        stop: Some(StopCause::Requested),` | Nothing | `        log_stop: None,` |
| 6 | `tests/acceptance/tests/skeleton/harness.rs` | 020 | In the literal that begins at line 243, after line 251, `        stop: None,` | Nothing | `        log_stop: None,` |
| 7 | `tests/acceptance/tests/state_runs/support.rs` | 110 | In `result()`, after line 258, `        stop: None,` | Nothing | `        log_stop: None,` |

Each added line is indented by eight spaces, as the `stop` line above it. No expected value of any frozen case changes: lines 2 to 7 build the values that the cases built before, and line 1 follows T9, through which case 44 of 012 (“the names in `properties`, as a set, are the required and the optional members of D1”) now expects the property `log_stop`.

### 9.2 Why none can be avoided

- Lines 2 to 7. Rust refuses a struct literal that does not name every field, and 012 gives the documents no constructor and no default (decision S6). These six are all the complete `StepResult` literals under `tests/acceptance/`. Any member of `StepResult`, whatever its name and type, breaks them.
- Line 1. Case 44 of 012 compares the names in `properties` of the generated schema with that list. A member that is in the type is in the schema.

The one design that changes no frozen line records the fact outside `StepResult`: a second file that the wrapper writes beside the result. It was not taken: the board line asks for a member, a second file is a tenth kind of document with a name, a place and a reader of its own in `pero-state`, and two files of one attempt can disagree when the wrapper dies between the two writes.

### 9.3 What does not change, and how it was checked

Searched at main 29ab853; `notes.md` has the commands.

1. **Every file under `tests/acceptance/` that names `StepResult`.** Ten files in `tests/acceptance/tests/` and one of the harness, `tests/acceptance/src/state.rs`. Besides the three of 9.1: `contracts_state/general.rs`, `schemas.rs`, `skeleton.rs`, `strictness.rs` and `texts.rs` use the type through the examples and through explicit lists; `strictness.rs` line 185 builds `StepResult { stop: None, ..e4() }`, which a new field does not break; `wrapper_run/support.rs`, `wrapper_logs/support.rs` and the harness read results with `StepResult::from_json` and compare single members.
2. **The bytes.** `texts.rs` of `contracts_state` holds E4 and C10 to C12; a value without the member is written as before (W1), so cases 4, 5, 6, 10 and 11 of 012 pass unchanged.
3. **The format.** Case 2 of 012 expects `FormatVersion::V1` for the nine documents, case 9 `expected: 1` and case 12 `newest: 1`, each in a loop over the nine; all hold (F1).
4. **The strict reading.** Cases 16 to 19 of 012 add a member `extra`, remove required members by the list `REQUIRED`, which does not change, and set `stop` to `null`; all hold.
5. **The enums.** Cases 29, 30, 47 and 51 of 012 name the seven enums by an explicit list in the test; an eighth enum does not enter them.
6. **The schemas.** No test stores a schema text and none compares a description (021, section 8, point 2). Case 46 of 012 reads `properties.step` of the schema of `StepResult`, which is unchanged.
7. **The wrapper.** The frozen targets `wrapper_run`, `wrapper_logs` and `wrapper_logs_pure` (120, 121) start the real wrapper and read its results. The wrapper writes `log_stop: None` (M6), so every result file has the bytes it has today. No frozen case makes an append fail: J3, J4 and J5 of 121 are covered by its case 87, a unit test of `pero-wrapper`.
8. **The store.** `state_runs` writes and reads results through `support.rs` (line 7 of 9.1); `state_history`, `state_logs` and `state_workflows` name no step result.
9. **The API.** No file of `contracts_api`, `contracts_api_workflows_daemon`, `contracts_step_log`, `api_stub` or `api_server` names `StepResult`, and no API type holds it (section 3).
10. **The branches in flight.** The branches of 113, 122, 135, 156 and 160 were searched for complete `StepResult` literals: they hold the sites of main and no new one.

### 9.4 A site that appears later

The lists of 9.1 and of section 11 are those of main 29ab853. The search is `grep -rn "StepResult {" tests crates --include="*.rs"`; a hit is a site when it opens a struct literal that names every field, and not when it is a function signature, the declaration of the type, or a literal with `..`.

This specification approves the same change for every such site, wherever it appears before the merge: one added line `log_stop: None,` directly after the line of the `stop` member, with its indentation. The acceptance test author repeats the search at the freeze, and whoever updates the task branch with main repeats it. A new site in `crates/` gets the line from the developer (K2). A new site in a frozen file gets it from the acceptance test author, and the main session records the new commit; it is no new finding against this design.

### 9.5 For the freeze check of the main session

The files under `tests/acceptance/` that this task adds or changes are: every file of the new folder `tests/acceptance/tests/contracts_step_log_state/`, and the three files of 9.1. `tests/acceptance/Cargo.toml` and `Cargo.lock` do not change: Cargo finds the new target by its folder, and the crate already lists `pero-contracts`, `serde`, `serde_json`, `schemars` and `jsonschema`.

Between the acceptance step and the development the whole acceptance crate does not compile on this branch, because the six literals name a field that does not exist yet. That is the usual state of a contracts task before its code, here for every target of the crate and not only for the new one.

## 10. The published schemas

**What changes.** The schema that `schemars` generates for `StepResult` gains the property `log_stop` and the definition `LogStopCause`; measured, they are:

```json
{"anyOf":[{"$ref":"#/$defs/LogStopCause"},{"type":"null"}],"description":"Present when the wrapper gave up the log of the attempt, with the cause: from then on\nit wrote nothing more to the log, so the log stops before the end of the output and\nthe rest of the output is in no log. Absent when the wrapper did not give the log up,\nand when the attempt has no log."}
```

```json
{"description":"Why the wrapper gave up the log of an attempt.","oneOf":[{"const":"write_failed","description":"A write to the log failed, for example on a full disk.","type":"string"}]}
```

With those two set aside, the schema generated from the new type equals, as a JSON value, the schema that main generates (S4). `LogStopCause` has a schema of its own, of the shape of the second block with a `title`. The shapes are shown for the reviewer; S1 to S3 say what is contract, and S5 of 012 leaves `title`, `description` and `$defs` out of it.

**Nothing that Pero publishes changes.** `CLAUDE.md`, “JSON Schema”, names what is published: the workflow format and the inputs of API and MCP commands. `StepResult` is in neither, and no API type holds it. No schema is stored in the repository.

## 11. Ownership, files and dependencies

The task owns the step result contract. It may touch these files and no other.

| File | Who | What |
| --- | --- | --- |
| `crates/pero-contracts/src/state/step.rs` | Developer | The enum, its `enum_text!`, the member with its comment; in the unit tests of the file, `log_stop: None,` in the one complete literal (line 442) and the cases of kind U |
| `crates/pero-contracts/src/state/mod.rs` | Developer | `LogStopCause` among the names re-exported from `step` |
| `crates/pero-wrapper/src/command.rs` | Developer | One line, `log_stop: None,`, in the literal of the function that builds the result (line 206) |
| `crates/pero-wrapper/src/tests/real.rs` | Developer | The same line, in the literal at line 43 |
| `crates/pero-wrapper/src/tests/listeners.rs` | Developer | The same line, in the literal at line 49 |
| `crates/pero/src/engine.rs` | Developer | The same line, in the literal of its unit tests at line 279 |
| `tasks/012-contracts-state/spec.md` | Developer | The eleven places of section 8 |
| `tests/acceptance/tests/contracts_step_log_state/**` | Acceptance test author | The new target |
| The three files of section 9.1 | Acceptance test author | The seven lines |
| `tasks/019-contracts-step-log-state/**`, and the section `## 019-contracts-step-log-state` of `docs/open-questions.md` | Every role, its own files | |

The four lines outside `crates/pero-contracts/` are in crates that this task does not own. They are allowed because the workspace does not build without them, and they are held to K2: one line per literal and nothing else. In `command.rs` the line keeps the wrapper writing the results it writes today (M6).

Not touched: every `Cargo.toml`, `Cargo.lock`, `CLAUDE.md`, `src/lib.rs` and `src/state/file.rs` of the contracts crate, `crates/pero-state/`, `crates/pero-api/`, the specifications of 013, 015, 110, 112, 120 and 121, and `tasks/012-contracts-state/test-cases.md`.

**Dependencies.** None is added, removed or changed. No technical decision of `CLAUDE.md` is touched.

**The size.** Small: about twenty lines of product code in one file, four single lines in two other crates, unit tests in the same file, eleven places of one specification, one new acceptance target and seven frozen lines. One pull request.

**The order of the work.** The acceptance test author writes the new target and makes the seven lines. The developer adds the enum and the member, the re-export, the lines of K2 and the unit tests, makes the edits of section 8, runs `scripts/check.sh` and writes in `notes.md` what was done. `cargo fmt` does not rewrap comments in this workspace; the comment lines stay as section 4 gives them, the longest has 93 columns.

## 12. Split and proposed task

This task stays one pull request. One task is proposed. It is a proposal: the main session decides whether it goes on the board and with which dependencies, and the design of that task decides what it holds.

| Id suggestion | Proposed scope | Depends on | Needed by |
| --- | --- | --- | --- |
| `024-contracts-attempt-log-stop` | The member `log_stop: Option<LogStopCause>` of `state::Attempt`, which the daemon copies from the step result when it records the end of an attempt, so that `run_show` shows it to a client through `StepView::attempts` without a change of an API type; one sentence beside B20 of 013 on what a client may conclude from “the whole log” of such an attempt; and the decision whether the answer of `run_log` repeats the fact | 019 | 200 (copies it), 152, 153 and 161 (show it); 151 passes it through |

**Why it is needed.** Section 3: without it the member of this task stops at the daemon, and the purpose of the board line, that a client of the API can tell such a log from a complete one, is not reached.

**Why it is not part of this task.**

1. **The board line and what waits.** The line asks for a member of `StepResult`. 123 and through it 300 wait for exactly that, and for nothing of `Attempt`.
2. **Other questions, in another specification.** What the daemon copies and when, what `run_show` shows, whether `run_log` says it too, and a sentence of 013: those are decisions about the step state and the API contract, which the engine and the client tasks read. They deserve a review that is not held up by, and does not hold up, the member that 123 needs.
3. **The frozen tests.** A member of `Attempt` breaks every complete `Attempt` literal: at least eight in three frozen files today (`contracts_state/examples.rs` six, `state_logs/support.rs` and `state_runs/step_state.rs` one each, counted by their `process` member), the list of members in case 45 of 012, and one in the frozen tests of 113, which is in development. This task touches no file of a task in flight.
4. **It gets no cheaper by waiting, so it should come soon.** Every task that builds an attempt in a test adds a literal. The best moment is before the designs of 200, 152, 153 and 161; 151 needs nothing from it.

By the sentence that this task adds to S2 of 012, that member needs no new format version of the step state before the first release.

## 13. Notes for other tasks

### 123-wrapper-log-cap

- Set `log_stop: Some(LogStopCause::WriteFailed)` in the result when the wrapper gave the log up, as M1 to M5 say: on the path of a failed append (121, J3) and, if 123 gives the log up after a failure of its replacement file, on that path too. Everything else of the result stays as J4 of 121 has it.
- J5 of 121 says that no failure of the log is written into the step result other than by J1. 123 rewords it in its own specification, as a change of a merged statement of its crate; no frozen case of 121 asserts it (section 9.3, point 7).
- The cap needs nothing of the contracts: a log with a dropped middle has no `log_stop` (decision D5).
- Its tests owe: a result with the member after a failed write and a log as G9 of 121 describes; a result without the member for a capped log; the same `exit`, `stop` and times with and without the failure.
- From the merge of 123 on, absence means that the wrapper did not give the log up (section 3). 300 depends on 123, so no released Pero has the interim of M6.

### 200-engine-core

- Read `log_stop` with the rest of the usable result. With this task alone the step state has no place for it: do nothing with it, and do not write it into `Attempt::detail`, which is the line of a failure, while a step whose log was given up can succeed (M4). The wrapper’s `warn` line is in the daemon’s log (121, J3).
- Once 024 is merged: copy the member into the attempt when the end of the attempt is recorded.
- A result that does not read counts as no result (120), also one with a member that this build does not know (F3). The stub engine already does that.

### 151-api-runs, 152-cli, 153-mcp, 161-dashboard-pages

- 151: nothing changes. `run_show` is built from step states and `run_log` from the store; neither reads the step result for its answer.
- 152, 153 and 161: nothing to show until 024 is merged. After it, show the fact with the attempt and with its log, in words such as “the log is incomplete: a write to the log failed”, so that a person or an agent does not read the end of such a log as the end of the output.

### The stub of `pero-api` (154, 156)

It answers the seven run commands with `unavailable` and holds no step of a run, so it has nothing to do with the member, and it is not changed here. When 151 adds runs to its seed, and once 024 is merged, a seed should be able to lead to an attempt that carries the mark, so that 152, 153 and 161 are tested against it; a healthy seed never produces one.

### 300-assembly, 301 and 232-ops-install

Daemon and wrapper are one executable, and a running daemon starts wrappers from the file at its path. Replacing that file without a restart of the daemon puts a newer wrapper under an older daemon (section 7). After the first release the format version covers it: the daemon answers `Unsupported` and the attempt is lost. The instructions for an upgrade should say: replace the binary, then restart the daemon; running steps survive the restart. No rule of the contracts is needed.

### 122-wrapper-grace-group, question GA3

GA3 asks the person whether the step result should also say that the process group had to be killed after the grace. This task does not add it. If the person wants it, the shape of this task takes it as one more optional member beside `stop` and `log_stop`, through a contracts task: before the first release it needs no new format version (S2 of 012 as reworded here), every older result still reads, and it costs what this task costs, the same six frozen literal lines and the list line of 9.1 once more.

### `pero-state` (110, 112, 113, 114)

Nothing changes. The store returns the step result whole.

### The main session

- Section 12 proposes `024-contracts-attempt-log-stop`.
- The freeze of this task covers three files of closed tasks (section 9.5).
- A session in flight that writes a new complete `StepResult` literal before 019 is merged will need the line of 9.4 when it meets 019.

## 14. Assumptions

Each is recorded in `docs/open-questions.md` under `## 019-contracts-step-log-state`. A2 and A4 are for the person.

- A1. The fact is one optional member of the step result, `log_stop`, with one cause, `write_failed`. The wrapper sets it exactly when it gave the log up, and it is absent otherwise, also when there is no log (decisions D1 to D4). The concept says nothing of a log that cannot be written.
- A2. **For the person.** The step result stays at format version 1, and S2 of 012 says that version 1 is the format of the first release, to which a contracts task may add until then (decision D6; section 7). The other choice is version 2 with a reader for version 1 and seven frozen cases of 012 rewritten.
- A3. The cap of 123 is no value of the member and needs no member (decision D5).
- A4. **For the person.** With this task and 123, a client of the API still cannot see the fact, because no answer carries the step result. `024-contracts-attempt-log-stop` is proposed for it (decision D8; section 12). Until it is merged and the engine copies the member, limit LIM13 of 121 holds for a client of the API, though no longer for a reader of the run folder.
- A5. A build from before this task answers `Invalid` for a result with the member, and no rule is added for that (decision D7).
- A6. The lines `log_stop: None,` outside the contracts crate and in frozen files of other tasks are part of this task (decision D10; sections 9 and 11).
- A7. No word of 013 changes (decision D9).
- A8. The member for GA3 of 122 is not added; section 13 says what it would cost.
- A9. The form of the marks in 012, and that the new text holds from the merge of 019 (decision D11).

Already with the person and not asked again: A11 and A13 of 121 (a log that cannot be written any more is given up and the step goes on; the step result says nothing about it until 019 and 123). If the person answers A11 with “stop the step”, the member still says why the log ends early.

**Not verified.** The design changed no file under `crates/` or `tests/` and built nothing in the workspace. The measurements were made with a copy of `StepResult` that has the new member, in a scratch crate on top of the real `pero-contracts`: the real `StateFile` functions and base types, but not the macros `state_file!` and `enum_text!`, so `as_str` and `Display` of the new enum were not run; they are the macro that the seven enums use. The seven frozen lines were not applied, and the acceptance crate was not compiled with them. `scripts/check.sh` was not run, because nothing it checks was changed.
