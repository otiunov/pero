# 201-engine-retries-check: retries and the result check

Design iteration 1. Crate: `pero-engine`.

The board line: “Retries with delay and multiplier, failure reasons, the result check against a file and a schema.” With it, from design review 1 of 200: this task gets the retry decision after the end write, and the result check before the status and the reason `check_failed`; a refused working-directory lookup (137) is a start failure that the retries of this task then cover; and it adds to the engine without wider bounds on `S`, `P`, `L`, `G` and without new required trait methods, so that the frozen stand-ins of 200 stand.

The task is the second of the chain 200 → 201 → 202 → 203 → 204 → 212 → 304 → 300. It builds on `tasks/200-engine-core/spec.md`, which this file cites as “200”: “200 E6” is the statement E6 of that file, “200 section 8” its section 8. A statement of this file has two letters and a number (RT1, CK3). Section 5.11 lists every statement of 200 that this task changes.

T0 is `2026-12-25T03:00:00.000Z`, the value of `pero_acceptance::t0()`.

## 1. Scope

In scope:

- The retry decision at the end of every attempt of a step: which reasons are retried, how the attempts are counted, the status `waiting_for_retry` with `retry_at`, and the status `failed` when no attempt is left.
- The delay before a retry, from `delay` and `backoff` of the step, and the wait for it through the clock.
- The next attempt: a new pass through the start sequence of 200, with its number from the state.
- The result check: at the end of an attempt whose command exited with 0, the file that `check.file` names is judged against the JSON Schema that `check.schema` names; the reason `check_failed` and its `detail`.
- The table of the failure reasons after this task, each with the write that records it.
- What a run that needs attention or is broken does with a step that waits for its retry.
- How a cancel meets the wait and the check that this task adds: decisions that bind 204 (200 C11).
- Three public functions, one error type, two small enums and two constants (section 4).

Out of scope, each with the task that owns it:

- Cancel: 204. Section 7 fixes what it does with a retry wait; nothing of it is built here.
- Hooks and notifications: 202. A hook or notification command has no `retries` and no `check` (011 A17).
- `safe_to_restart`, rerun from a step, resume, and the adoption of a run after a restart: 203 and 212. This task fixes what they find on disk (section 6) and builds no recovery.
- The limits and the pools: 211. This task only says when the gate is asked (GT1 to GT3).
- Whether `pero check` judges a schema file before a run: not built (220 D17 leaves it to the first run).
- An environment variable with the number of the attempt: not built (200 A5 stays).
- Any change of a contract type, of `pero-wrapper`, `pero-state`, `pero-workflow`, `pero-platform`, `pero-preflight` or `crates/pero`: none is needed.

## 2. Decisions

| # | Decision | Follows from |
| --- | --- | --- |
| D1 | The retry decision is taken when the end of an attempt is recorded, and it is written in that same write: the step becomes `waiting_for_retry` with `retry_at`, or `failed`. No step is ever `failed` on disk and retried afterwards. | `CLAUDE.md`, design rule on one writer and whole documents; 012 `StepStatus::Failed` (“has no attempt left”) and `StepState::retry_at`; 200 section 8, “201” (“where this task makes a failed attempt a failed step, 201 may make the step `waiting_for_retry`”). Section 12 says how this reads “after the end write” |
| D2 | A failed attempt is retried when its reason is `exit_code`, `signal`, `timeout`, `check_failed` or `start_failed`. `lost` and `stopped` are never retried. | Concept, “Reliability” (retries name no reason that is left out; a failed check makes the step “failed”); 137 (a refused lookup is left to the retries of the step); 200 D9 and L1 to L5 (a lost attempt needs attention; `safe_to_restart` is 203's); 200 C4 (`stopped` is a cancel). Assumption A1 |
| D3 | The attempts of a step are counted in its step state. Every attempt counts, whatever its reason, a start failure included. | 011 A12 (“`retries.attempts` counts every attempt, the first included”); 200, 5.3 (the number comes from the state); 200 section 8 (“the design of 137 expects that it does”). Assumption A2 |
| D4 | The wait after the attempt number n is `delay` × `backoff`^(n − 1) seconds, in whole seconds, cut to `u64::MAX` seconds. There is no other bound and no random part. | 011, section 3.1 (`delay`: “The wait before the second attempt”; `backoff`: “The multiplier that grows the delay from one retry to the next”) and section 9, which leaves to 201 “how the delay grows from `delay` and `backoff`”; concept, YAML draft (`backoff: 2  # delay multiplier`). Assumptions A3, A4 |
| D5 | The next attempt is due at `retry_at` = the `ended_at` of the failed attempt plus the wait, at most `Timestamp::MAX`. The moment is recorded in the step state, and the engine waits with `Clock::sleep_until(retry_at)`. | 012 `StepState::retry_at` and its example E3 (30 s after the end of the attempt); `CLAUDE.md`, “Clock”, “Tests and time”. A daemon that finds the state waits for the rest and not for the whole delay. Assumption A5 |
| D6 | The gate is asked once per attempt. A step that waits for its retry holds no step permit and has no request pending; it asks again when its retry is due. The run keeps its run permit. | 200 G2, G3, A8 and 4.3 (“held from the admission of an attempt until its end is recorded”); 200 design review 1 (“`Gate::step` is asked per attempt, so a step that waits for its retry holds no place”). The concept does not say it: assumption A6 |
| D7 | A run that needs attention or is broken starts no retry: its pending waits are dropped as its pending requests are, and the step stays `waiting_for_retry` on disk. The decision of D1 does not look at the state of the run. | 200 L2, G5, Z1. Assumption A15 |
| D8 | Every attempt goes through the whole start sequence of 200: the working directory is looked up anew, the secrets are fetched anew, and the result file and the log are those of its number. A step does not learn the number. | 200 W1, S2, A4, V5 and A5; 110 D6; concept, “Logs” (“a retry does not overwrite the previous attempt”). Assumption A8 |
| D9 | The engine leaves the output folder of a step as it is between two attempts. | 200 A3 (a folder that exists is accepted); 200 section 8 (“201 decides what becomes of the output folder”). Assumption A7 |
| D10 | The result check is made by the engine, in the end sequence of an attempt. The wrapper does not make it. | Concept, build plan, row “Run engine” (“retries, result check”); 120, scope (“200 to 203: … the result check, retries”); 220 (“Reading the schema and checking a result against it: 201”). Assumption A9 |
| D11 | The check is made only for an attempt that would otherwise succeed: a usable result with the exit code 0 and no `stop`. | 012 `FailureReason::CheckFailed` (“The command exited with 0 and the result check failed”); 200 section 8 (“on a result with the exit code 0”) |
| D12 | Every fault of the check gives `check_failed`: a path that is refused, a file that is missing, unreadable or too large, a text that is no JSON, a schema that cannot be used, a result that does not match. There is one rule, and it is retried as D2 says. | Concept, “Reliability” (“the file exists and matches a schema. If the check fails, the step counts as failed”); 220, note for 201 (“A schema that cannot be read or is no JSON Schema is yours to report”). Assumption A14 |
| D13 | `check.file` is looked up under the output folder of the step and `check.schema` under the working directory that the attempt resolved to. Both texts are judged by the rules of 220 S1, and the path is built as 220 S3 builds it. | 011 A16; 220 D17, S1, S3 and its note for 201 (“so that the check and the run agree”) |
| D14 | Both files are opened with `pero_platform::open_walked`: symbolic links are followed, only a regular file is read, and a named pipe does not hold the call. | 220, note for 201 (the run opens the schema itself, with a bound, because the path can name something else by then); 028 and 137 (a path through a link that a deploy replaces); 139 and 034 (`open_regular` with `LastLink::Follow` has no caller in the product and may be removed). Assumption A11 |
| D15 | Each of the two files is read up to `MAX_CHECK_BYTES`, 262 144 bytes. A larger file fails the check. | Lightness budget: the parsed result took about eleven times its size in the prototype (section 15); 220, note for 201 (“with a bound on the size”). Assumption A10 |
| D16 | One check is one blocking task, awaited inside the end sequence. It earns the thread: it opens and reads two files, which may lie on a slow drive, and judging has no bound on its time (K1). On the thread of the runtime it would hold every run of the daemon and the API; on a blocking thread it holds its own run. | `CLAUDE.md`, “Async runtime” (work that blocks goes to `spawn_blocking`); 200 W1, the same form |
| D17 | Nothing is kept between two checks. The schema is read and the validator is built at every check. | 200 Y6; lightness budget; a schema that a deploy replaces takes effect at the next check |
| D18 | A schema is one file. The validator is built with a retriever that gives no document, so a reference to a URL or to another file makes the schema unusable, and no connection and no other file is ever opened. The one thing outside its file that a schema can name is a meta-schema that the library carries in itself. | `CLAUDE.md`, “JSON Schema” (“so that it never opens a network connection”); a feature that another crate turns on cannot change it. Assumption A12 |
| D19 | The `detail` of a failed check holds nothing that was read from the result file. It holds fixed texts, the two paths, the line and column of a syntax error, and the place of a keyword in the schema. It is cut at 1 024 characters. | `CLAUDE.md`, design rule on secrets; 012 `Attempt::detail` (“Never a secret value”); the prototype: the texts of the library hold values of the result, and its masked form still holds member names (section 15). Assumption A13 |
| D20 | No type, no bound and no trait of 200 changes: no member is added anywhere, not to `StepLaunch` either, and no variant is added to an error enum of 200. | 200 section 8, rules 1 to 4 |
| D21 | A cancel drops a retry wait, stops nothing for it, and makes the waiting step `failed` without a new attempt. | 200 C2, C3, C11. Section 7. Assumption A16 |

## 3. The parts

```
 the wrapper of attempt n ends
        │
 200 E2 │ RunStore::step_result(run, key, n)            read once
        ├── no usable result ─────────────────────────▶ lost            (200 E4, 5.9; never retried)
        │
        │ exited 0, no stop, the step has `check`
 CK     ├──────────▶ check_result(output_dir, workdir, check)           one blocking task
        │                 Err ─▶ reason check_failed, detail
 200 E3 │ the reason of the attempt
 RT     │ the decision: a retried reason and an attempt left?
 200 E6 │ ONE write: success │ failed │ waiting_for_retry + retry_at    then the permit is dropped
        │
        ├── failed ───────────────────────────────────▶ 200 5.8 (not run)
        └── waiting_for_retry ─▶ Clock::sleep_until(retry_at) ─▶ Gate::step ─▶ 200 5.3, attempt n + 1
```

## 4. Interface

Everything below is added to the root of the crate, next to the items of 200 section 4. `Debug` is derived unless the text says otherwise. Documentation comments carry the meaning of an item; the developer keeps them.

### 4.1 Types of other crates that appear

`pero_contracts::Duration`, `pero_contracts::workflow::ResultCheck`, `pero_platform::WalkError`, `std::num::NonZeroU32`.

### 4.2 The delay

```rust
/// The wait between the end of the attempt number `ended` of a step and its next attempt:
/// `delay` × `backoff`^(`ended` − 1) seconds, and `u64::MAX` seconds when the product is
/// larger. `ended` counts from 1; 0 is read as 1.
pub fn retry_delay(delay: Duration, backoff: NonZeroU32, ended: u32) -> Duration;
```

### 4.3 The result check

```rust
/// The most bytes that a result check reads of the result file, and of the schema file.
pub const MAX_CHECK_BYTES: u64 = 262_144;

/// The most characters of `error_line` that `check_detail` keeps.
pub const MAX_CHECK_DETAIL_CHARS: usize = 1_024;

/// One of the two files of a result check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckField {
    /// `check.file`: the result.
    File,
    /// `check.schema`: the schema.
    Schema,
}
impl CheckField {
    /// `check.file` or `check.schema`.
    pub fn name(self) -> &'static str;
    /// `result` or `schema`.
    pub fn what(self) -> &'static str;
}

/// Why a text is no JSON document. `Display`: `a syntax error`, `the text ends too early`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JsonFault {
    Syntax,
    Eof,
}
impl std::fmt::Display for JsonFault { /* … */ }

/// Why a result check failed. `check_detail` of it is the `detail` of the attempt.
/// No member holds anything that was read from the result file.
#[derive(Debug, thiserror::Error)]
pub enum CheckError {
    #[error("{} is empty", .field.name())]
    EmptyPath { field: CheckField },
    #[error("{} {text:?} holds a control character", .field.name())]
    ControlCharacter { field: CheckField, text: String },
    #[error("{} {text:?} is an absolute path", .field.name())]
    AbsolutePath { field: CheckField, text: String },
    #[error("{} {text:?} holds the path component \"..\"", .field.name())]
    ParentComponent { field: CheckField, text: String },
    #[error("cannot open the {} file", .field.what())]
    Open { field: CheckField, #[source] source: Box<WalkError> },
    #[error("cannot read the {} file {path}", .field.what())]
    Read { field: CheckField, path: String, #[source] source: std::io::Error },
    #[error("the {} file {path} is larger than {limit} bytes", .field.what())]
    TooLarge { field: CheckField, path: String, limit: u64 },
    #[error("the {} file {path} is not JSON: {fault} at line {line}, column {column}", .field.what())]
    NotJson { field: CheckField, path: String, fault: JsonFault, line: usize, column: usize },
    #[error("the schema file {path} is not a JSON Schema: see {at:?} in it")]
    NotSchema { path: String, at: String },
    #[error("the schema file {path} refers to a document, a part or a meta-schema that it does not hold")]
    SchemaReference { path: String },
    #[error("the result file {file} does not match the schema file {schema} at its keyword {keyword:?}")]
    Mismatch { file: String, schema: String, keyword: String },
    /// The blocking task of the check did not return. Only the engine gives this one.
    #[error("the result check did not finish")]
    Unfinished,
}

/// Judges the result of a step: the file that `check.file` names under `output_dir` against
/// the JSON Schema that `check.schema` names under `workdir`. It blocks: it reads two files,
/// parses them and judges. It keeps nothing.
pub fn check_result(output_dir: &str, workdir: &str, check: &ResultCheck) -> Result<(), CheckError>;

/// The `detail` of an attempt whose check failed: `error_line(error)`, cut after its first
/// `MAX_CHECK_DETAIL_CHARS` characters, with `...` added when it was cut.
pub fn check_detail(error: &CheckError) -> String;
```

`path`, `file` and `schema` of an error are the paths that were opened (CR3). `text` is the text of the workflow. `at` is a JSON pointer into the schema file. `keyword` is a JSON pointer into the document that holds the keyword: the schema file, or a meta-schema of the library when the schema refers to one (CR7). The empty text is the whole document. An error value is at most 128 bytes (200 D20).

### 4.4 What does not change

`Engine`, `Engine::new`, `with_gate`, `start_run`, `StartedRun`, `RunStart`, `EngineSettings`, `StepLaunch`, `StopFn`, the traits `StepLauncher`, `StartedAttempt` and `Gate`, `Unlimited`, the functions of 200 4.5, the three error enums of 200 4.6 with their variants, `DETAIL_NO_RESULT`, `DETAIL_BAD_RESULT` and `RUN_ID_TRIES` are as 200 has them. No type parameter is added to `Engine`.

## 5. Behaviour

“The engine writes X” is one call of `RunStore::write_step_state` or `RunStore::write_run_state` with the whole document, as in 200. The statements below are about a step of the workflow, a command whose key is `StepKey::Step`. *The settings* of a step are `Workflow::step_settings(step)` of the workflow of the run (011 E5).

### 5.1 The retry decision

- RT1. The decision is taken at the three places where 200 makes a step `failed` after an attempt: the write of 200 A6 after an error of the launcher, the write of 200 A7, and the write of 200 E6 for an attempt that has a reason. It is not taken for a lost attempt (RT9).
- RT2. A reason is *retried* when it is `exit_code`, `signal`, `timeout`, `check_failed` or `start_failed`. `lost` and `stopped` are not.
- RT3. A step *has an attempt left* when the number of attempts in its state, the attempt that has just ended included, is below `attempts` of its settings.
- RT4. When the reason of the ended attempt is retried and the step has an attempt left, that write has the status `waiting_for_retry` and `retry_at` as DL3 says. Otherwise it has the status `failed` and no `retry_at`. It is one write: the attempt with its end, the status and `retry_at` are in the same document.
- RT5. The decision uses the step state and the settings of the step, and nothing else: not the clock, not the other steps, and not whether the run needs attention or is broken (HL2).
- RT6. An attempt that has an `ended_at` is never changed: every later write of the step state carries it as it was written (200 T3).
- RT7. A step that is `waiting_for_retry` is not `failed`: nothing is marked as not run for it (200 N1), the steps that need it stay `waiting`, and the run is not finished (WT7).
- RT8. An attempt without a reason makes the step `success` at any number, and the steps that need it become ready (200 O2).
- RT9. A lost attempt makes the step `lost` and the run `needs_attention` as 200 5.9 says, at any number and whatever attempts are left. An attempt with the reason `stopped` makes the step `failed`, whatever attempts are left.

### 5.2 The delay

- DL1. `retry_delay(delay, backoff, ended)` is `delay` × `backoff`^(`ended` − 1) seconds as a whole number, and `u64::MAX` seconds when that number is larger than `u64::MAX`. `ended` 0 gives what 1 gives.
- DL2. So: a `delay` of zero gives zero for every `backoff` and every `ended`; a `backoff` of 1 gives `delay` for every `ended`; and the function answers for every input, also for `ended` = `u32::MAX`.

  | `delay` | `backoff` | `ended` | Answer in seconds |
  | --- | --- | --- | --- |
  | 30 | 2 | 1, 2, 3 | 30, 60, 120 |
  | 30 | 1 | 1 000 | 30 |
  | 0 | 4 294 967 295 | 4 294 967 295 | 0 |
  | 1 | 2 | 64, 65 | 9 223 372 036 854 775 808, `u64::MAX` |
  | 1 | 4 294 967 295 | 3, 4 | 18 446 744 065 119 617 025, `u64::MAX` |
  | `u64::MAX` | 1 | 9 | `u64::MAX` |
  | `u64::MAX` | 2 | 2 | `u64::MAX` |
  | 3 | 3 | 4 294 967 295 | `u64::MAX` |

- DL3. `retry_at` of RT4 is `ended_at.saturating_add(retry_delay(delay, backoff, n))`: `ended_at` and `n` are the end and the number of the attempt that has just ended, `delay` and `backoff` those of the settings. For an attempt that ended with a result, `ended_at` is `StepResult::ended_at` (200 E3); for a start failure of 200 A6 or A7 it is the `t` of 200 A1. A sum beyond `Timestamp::MAX` is `Timestamp::MAX`.
- DL4. The same rule holds after every retried reason. Nothing else enters: no bound of its own, no random part, and not the time that the check or the write took.

### 5.3 The wait and the next attempt

- WT1. After a write of RT4 with the status `waiting_for_retry` the permit of the step is dropped, as 200 A8 and E6 say. Then, in a run that neither needs attention nor is broken, the run task holds one wait for the step: `Clock::sleep_until(retry_at)`.
- WT2. While a step waits, the engine goes on with the run as 200 O4 says: it handles the permits and the ends of other steps, and the waits of other steps.
- WT3. When the wait has completed, in a run that neither needs attention nor is broken, the engine asks `Gate::step(run, key, pool)` for the step, once (200 G2), and with the permit it runs the start sequence of 200 5.3. Steps whose waits complete by the same move of the clock are asked for in the order of the workflow file, and 200 O5 holds for their start sequences.
- WT4. The start sequence is that of 200 with three additions. The number of the attempt is the number of attempts in the state plus 1. The write of 200 A5 has no `retry_at`. The write after an error of the launcher (200 A6) and the write of 200 A7 take their status and `retry_at` from RT4; `invocation` is left as it was, which after an attempt that came to a launch is the invocation of that earlier attempt (K5).
- WT5. So at every attempt: the working directory is looked up anew (200 W1) and the secrets are fetched anew (200 S2); the output folder is accepted as it is found, and the engine removes and changes nothing in it (200 A3); `StepLaunch::attempt` is the number, and `result_file` and `log_file` are `RunStore::attempt_files(run, key, number)`; the environment is built by the same rule (200 V4) and holds no variable that says the number.
- WT6. A step never has two of these at once: a wait, a request to the gate, an attempt that runs.
- WT7. The run is finished (200 5.10) when no attempt runs, no request to the gate is pending, no step is ready and no step waits for its retry. Until then the run state stays `running`, and the finished run state is still the last write of the run (110 A7).
- WT8. A delay of zero goes the same way: the step is written `waiting_for_retry` with `retry_at` equal to `ended_at`, and the wait completes as soon as the clock has reached that moment.
- WT9. The engine creates a sleep of the clock for a step that waits for its retry and for nothing else. A step that succeeds, is lost or has no attempt left creates none, so a run of a workflow without `retries` never holds one.

### 5.4 A run that needs attention or is broken

- HL1. When a run enters needs attention (200 L1) or breaks (200 Z1), every pending wait of WT1 is dropped, with the pending requests to the gate, the request of a retry that was due among them (200 L2, G5). Nothing is written for such a step: it stays `waiting_for_retry` with its `retry_at`.
- HL2. An attempt that ends in a run that needs attention or is broken is recorded with the same document as in any run (RT4, RT5): when its reason is retried and the step has an attempt left, the write has `waiting_for_retry` and `retry_at`. No wait is started for it. In a broken run this is the one write that 200 Z1.2 still tries.
- HL3. Such a run ends as 200 L5 and Z1.4 say, when no attempt runs any more. A step that waits for its retry does not hold the run task, and after its end no sleep of the run is alive.
- HL4. A write of RT4 that fails breaks the run (200 Z1): no wait is started. A write of 200 A5 for a later attempt that fails breaks the run, and the launcher is not called (200 Z1.1).

### 5.5 The result check in the end sequence

- CK1. At the end of an attempt, between 200 E2 and 200 E3, the engine makes the result check exactly when all of these hold: the step has a `check`; the result is usable (200 E3); `exit` is `exited` with the code 0; `stop` is absent. In every other case no check is made: the attempt gets what 200 E3 and E4 give it, and its `detail` is what 200 says.
- CK2. The check is one call of `check_result(output_dir, workdir, check)` on a blocking thread (`tokio::task::spawn_blocking`), never on the thread of the runtime. `output_dir` is `StepFiles::output_dir` of the step, `workdir` is `Invocation::workdir` in the state of the step, which is the working directory that this attempt resolved to, and `check` is the `check` of the step in the workflow of the run.
- CK3. `Ok(())` changes nothing: the attempt has no reason and the step is `success`. `Err(error)` gives the attempt the reason `check_failed` and the `detail` `check_detail(&error)`; `exit_code` stays 0, `ended_at` stays `StepResult::ended_at`, and `log_stop` is copied as 200 T1 says. Then RT1.
- CK4. A blocking task that did not return is `Err(CheckError::Unfinished)`.
- CK5. The check is made once per attempt, with the files as they are then. The result of the attempt is read once (200 E2), also when a check follows.
- CK6. From the read of the result to the write of 200 E6 the engine does nothing else for the run: the end sequence with its check is not interleaved with another sequence of the run (K1).
- CK7. The check is made in every run, also in one that needs attention or is broken: the one write of the end needs its answer.

### 5.6 `check_result`

- CR1. The function does these in this order and returns the first error: it judges the text of `check.file`, then the text of `check.schema` (CR2); it opens, bounds, reads and parses the result file (CR3 to CR6); it opens, bounds, reads and parses the schema file; it builds the validator (CR7); it judges the result (CR8).
- CR2. A text is judged by these rules, and the first that applies is the error, with `field`: it is empty (`EmptyPath`); it holds a character for which `char::is_control` is true (`ControlCharacter`); it starts with `/` (`AbsolutePath`); one of its parts between the `/` characters is `..` (`ParentComponent`). A part such as `a..b` or `...` is a name. These are the rules of 220 S1.
- CR3. *The rest* of a text is its parts between the `/` characters, without the empty parts and without the parts that are `.`, joined by `/`. *The path* of a file is its folder when the rest is empty, and otherwise the folder, a `/` unless the folder ends with one, and the rest. The folder is `output_dir` for `check.file` and `workdir` for `check.schema`. So `./out//result.json` under `/d/output` is `/d/output/out/result.json` (220, `rest` and `J`).
- CR4. A file is opened with `pero_platform::open_walked(path)`, and with nothing else. An error is `Open` with `field` and that error. So: nothing at the path is `WalkError::Io` with the kind `NotFound`; a folder, a named pipe, a socket or a device is `WalkError::NotRegular`; a symbolic link on the path, the last part included, is followed; a folder that does not start with `/` is `WalkError::NotAbsolute`.
- CR5. When `OpenedFile::size()` is above `MAX_CHECK_BYTES`, the error is `TooLarge` with the `limit` `MAX_CHECK_BYTES`, and nothing is read. Otherwise at most `MAX_CHECK_BYTES` + 1 bytes are read; when more than `MAX_CHECK_BYTES` came, the error is `TooLarge`; an error of the read is `Read`. A file of exactly `MAX_CHECK_BYTES` bytes is read whole.
- CR6. The bytes are parsed as one JSON document into a `serde_json::Value`. An error is `NotJson` with `line` and `column` of the error of `serde_json`, and with the fault `Eof` when `serde_json::Error::classify()` is `Category::Eof` and `Syntax` otherwise. So: an empty file is `Eof` at line 1, column 0; a byte order mark, text after the document, bytes that are no UTF-8, a number such as `1e999` and a document nested deeper than `serde_json` reads are `Syntax`. Every JSON value is a document, `null` and a number too. Of a member that an object names twice, the last is judged.
- CR7. The validator is built with `jsonschema::options().with_retriever(r).build(&schema)`, where `r` answers every request with an error and touches nothing. An error of the build whose kind is `ValidationErrorKind::Referencing` is `SchemaReference`. Every other error of the build is `NotSchema`, with `at` the text of `ValidationError::instance_path()` of that error. No other option of the library is set. So:
  1. a `$ref` to a URL of any scheme, to another file, or to a part that the file does not hold, and a `$schema` that the library does not know, are `SchemaReference`; no file and no connection is opened for them, also when the other file exists;
  2. a `$ref` to a part or an `$anchor` of the same file is followed, and a schema that refers to itself builds and judges without exhausting the stack;
  3. a schema without `$schema` is read as draft 2020-12; `true`, `false` and `{}` are schemas;
  4. a document that is no schema, such as `5` or `{"type": 5}`, is `NotSchema`, with `at` `""` and `"/type"`;
  5. the exception to the first point is the URL of a meta-schema that the library carries, such as `https://json-schema.org/draft/2020-12/schema`: a `$ref` to it is answered from the library's own copy, and nothing is opened for it either. The `keyword` of a mismatch below such a reference is a place in that meta-schema.
- CR8. The result is judged with `Validator::validate`. `Ok` is `Ok(())`. An error is `Mismatch`, with `keyword` the text of `ValidationError::schema_path()` of the error that the library returns.
- CR9. No `CheckError` holds a byte that was read from the result file, in no member and so neither in its `Display`, its `Debug`, `error_line` nor `check_detail`: no value and no name of a member. Of an error of the library the function reads the kind of a build error, its `instance_path()`, and the `schema_path()` of a validation error, and nothing else; it never takes a text of the library.
- CR10. The function keeps nothing. Every call opens both files and builds the validator anew; when it returns, both files are closed and the texts, the parsed documents and the validator are dropped.
- CR11. The function sets no time limit and never waits for a writer of a named pipe.
- CR12. `check_detail(error)` is `error_line(error)` when that has at most `MAX_CHECK_DETAIL_CHARS` characters; otherwise it is its first `MAX_CHECK_DETAIL_CHARS` characters followed by `...`.

### 5.7 The failure reasons

Every reason is written in the one write that records the end of its attempt, and is never changed afterwards (RT6).

| Reason | The attempt | Written by | Retried |
| --- | --- | --- | --- |
| `exit_code` | A usable result, `exited` with another code than 0, no `stop` | 200 E6 | Yes |
| `signal` | A usable result, `signaled`, no `stop` | 200 E6 | Yes |
| `timeout` | A usable result with `stop: timeout`, whatever `exit` says | 200 E6 | Yes |
| `stopped` | A usable result with `stop: requested`, whatever `exit` says | 200 E6 | No |
| `check_failed` | A usable result, `exited` with 0, no `stop`, and the check of CK1 failed | 200 E6 | Yes |
| `start_failed` | A check of 200 A2 failed; the launcher answered with an error; or a usable result with `not_started` | 200 A7; 200 A6; 200 E6 | Yes |
| `lost` | No usable result | 200 E6 | No |

- FR1. `check_failed` is the one reason that this task adds; the six others are written as 200 writes them.
- FR2. An attempt has `check_failed` only together with `exit_code: 0`, no `signal` and a `detail`.

### 5.8 The gate

- GT1. `Gate::step` is asked once per attempt: for a retry when its wait has completed (WT3), with the pool of the step, and not before.
- GT2. From the drop of the permit after the write of RT4 until that request, the step holds no step permit and has no request pending.
- GT3. The run permit is held through every wait, until the run task ends (200 G4).

### 5.9 The log of the daemon

- LG1. At the level `info` the engine logs one line for every write of RT4 with `waiting_for_retry`: the run as 200 I2 names it, the key of the step, the number of the attempt that ended, its reason and `retry_at`.
- LG2. That line holds no `detail`, and 200 I2 holds for it. The check logs nothing.

### 5.10 Discipline of the code

- DS1 (in the place of 200 Y3). The engine touches the file system in three places: the output folder (200 A3), the lookup of `pero-config` (200 W1), and the result check, which opens two files for reading through `pero_platform::open_walked` and through nothing else. Everything else goes through the store.
- DS2 (in the place of 200 Y4). Time comes from the clock that the engine was built with. The engine awaits one kind of sleep, `Clock::sleep_until(retry_at)` of WT1, and never calls `Clock::sleep`.
- DS3 (added to 200 Y6). For a step that waits for its retry a run task holds one sleep of the clock, and no permit of a step and no thread. Between two checks the engine holds no schema, no validator and no result.
- DS4. 200 Y1, Y2 and Y5 hold unchanged: nothing of this task calls a `StopFn`, sends a signal or holds a secret value.
- DS5. `jsonschema` is named only in the code of the check. A validator is built only as CR7 says: the free functions `jsonschema::validator_for`, `validate` and `is_valid`, and a build without `with_retriever`, are not used.

### 5.11 The statements of 200 that this task changes

| 200 | As 200 has it | With this task |
| --- | --- | --- |
| 5.3, its first line | The number of an attempt “is always 1” | The number of attempts in the state plus 1 (WT4) |
| A5 | Status `running`, the invocation, the new attempt | The same, and no `retry_at` (WT4) |
| A6 on an error, A7 | Status `failed`, then 5.8 | The status of RT4; 5.8 only after `failed` |
| E3 | `exited` with 0 has no reason | For a step with a `check`, CK1 to CK3 decide |
| E3, E6 | The step is `failed` when the attempt has a reason | The status of RT4 |
| O3 | The gate is asked after the admission of the run and after the recorded end of an attempt | And for a retry when its wait has completed (WT3) |
| O7 | After the end sequence: 5.8 or 5.9, then the ready steps | Or the wait of WT1 |
| O8, F1 | The run is finished when nothing runs, nothing is pending and nothing is ready | And no step waits for its retry (WT7) |
| L2, G5, Z1.1 | Pending requests are dropped | And pending waits (HL1) |
| Z4 | A run with a `waiting` step and nothing that could start it is `Stuck` | A pending wait is something that can start a step |
| Y3, Y4 | Two places of the file system; no sleep | DS1, DS2 |
| K3, A12 | One attempt per step until 201 | Closed for retries |

For a workflow without `retries` and without `check`, nothing of this table shows: `attempts` is 1, so RT4 always gives `failed`; no wait and no sleep is created (WT9); no check is made (CK1). Every write, every request to the gate and every launch is then what 200 says. No workflow of the frozen tests of 200 has `retries` or `check` (200 `test-cases.md`, “The workflows”), so those tests stand as they are.

## 6. The writes of one run, with a retry

The rows 1 to 6 are those of 200 section 6. For a step whose attempt n fails and is retried:

| # | Writer | What |
| --- | --- | --- |
| 7 | Engine | Step state with the end of attempt n, the status `waiting_for_retry` and `retry_at` |
| | | The wait: nothing is written |
| 3′ | Engine | Step state `running` without `retry_at`, with the invocation and the open attempt n + 1 |
| 4′ to 6′ | Wrapper, engine | As 4 to 6, in the files of attempt n + 1 |
| 7′ | Engine | Step state with the end of attempt n + 1: `success`, `failed`, `lost`, or again `waiting_for_retry` |

Every write is a whole document through the store, which writes a temporary file and renames it. The engine stays the one writer of the step state; the check only reads, and it reads files that the engine never writes.

What a daemon that died leaves behind, in addition to the table of 200. The recovery itself is 203 and 212.

| The daemon died | On disk | What can be concluded |
| --- | --- | --- |
| After 6 of an attempt of a step with a `check`, before 7 | An open attempt, its result file, and what the command left in the output folder | The end can be recorded as 5.5 says: the check is made then, from the output folder, `invocation.workdir` and the workflow of the run, and the decision of RT4 from the state. The verdict is that of the files at that later moment |
| After 7 | The step `waiting_for_retry`, with `retry_at` and n attempts | The next attempt has the number n + 1 and is due at `retry_at`. A daemon that finds the step waits with `sleep_until(retry_at)`: for the rest of the delay, or not at all when the moment has passed. No attempt is lost and none is added |
| Inside the start sequence of attempt n + 1, before 3′ | The same | The same. Nothing of the attempt is on disk |
| After 3′ | An open attempt with the number n + 1 | The rows “After 3” to “After 6” of 200, and RC1 |
| While a run that needs attention or is broken had a waiting step | The step `waiting_for_retry`; its `retry_at` may have passed | The retry is still due. When a run that is resumed or adopted takes it up is 203's to say |

## 7. Cancel: decisions that bind 204

This task builds none of this. It is how 200 C2 and C3 apply to the wait and to the check that this task adds (200 C11).

- CN1 (C2). From the cancel request on, no retry starts: every pending wait of WT1 is dropped, as a pending request to the gate is, and so is the request of a retry that was due.
- CN2 (C3). A step that waits for its retry has no wrapper and no `StopFn`: nothing is stopped for it, and no timer is set.
- CN3. Such a step has started, so 200 C6 is not for it. 204 writes it once: status `failed`, no `retry_at`, and its attempts unchanged. No attempt is added, and the reason of its last attempt stays. The steps that need it get 200 C6.
- CN4. An attempt that ends after the cancel request is recorded as 200 C4 says and is never retried. 204 makes the cancel request the one further input of the decision (RT5): with it, the write of RT4 has `failed`, whatever the reason and the attempts left.
- CN5. A check that runs when the request comes is not interrupted. The request is recorded at once (200 C9), and the run task acts on it when the check has returned. The answer of that check stands: a step whose check passed is `success` (200 C4).
- CN6. A run that is adopted with a cancel request (200 C10) and a step `waiting_for_retry` gets CN3.
- CN7. A step that waits for its retry has no wrapper alive, so it does not hold back the write of `cancelled` (200 C7).

## 8. What other tasks get

The four rules of 200 section 8 stay as they are; this task used none of their openings (D20).

**202.** A hook or notification command has no `retries` and no `check` (011 A17): its end sequence takes neither CK1 nor RT1, and each start of it is one attempt. The place of the hooks is unchanged: a run comes to the write of 200 F2 only when no step waits for its retry (WT7), so what fires at the end of a run fires once, after the last attempt of its last step, and nothing fires when a step becomes `waiting_for_retry`. On entering needs attention nothing changes (200 L1). 200 C11 for a hook that runs is 202's.

**203.** What it finds and may rely on:

- A step that is `waiting_for_retry` has its attempts and `retry_at` in the state; section 6 says what follows. The decision of RT4 and the moment of DL3 are functions of the step state and the settings in this crate.
- An open attempt whose result a later daemon finds is ended by 5.5 and 5.1: with the check, from what is on disk, and with the decision, in the one write that 200 T3 asks for.
- A lost attempt is never retried by this task. If `safe_to_restart` starts a lost step again, that is a new attempt by 200 5.3 with the next number, and RT3 then counts the lost attempt too; whether `retries.attempts` bounds such restarts is 203's to say.
- A rerun is a new run: its steps have no attempt, so a step that runs again has all its attempts.
- In a run that needed attention a step can be `waiting_for_retry` with a `retry_at` in the past (K10).

**204.** Section 7.

**211.** The gate is asked once per attempt (GT1). A step in its wait holds no place of a pool or of the global limit, and is neither “running” nor “ready and waiting” in the numbers of 016 A40 until its retry is due and it asks. The run holds its run permit through every wait: a run whose step waits for a day counts as a run of its workflow for that day (`max_runs`, `on_overlap`).

**210, 212.** A run with a waiting step is an active run: its marker stays until the finished state (WT7). After a restart 212 starts the adoption of 203, which finds section 6.

**220, 223.** Nothing changes. The run applies the text rules of 220 S1 again (CR2) and builds the path as 220 S3 does (CR3). Layer 2 asks with `std::fs::metadata`, and the run opens with `open_walked`; they differ in one case, a link of another user in a folder that every user may write (`WalkError::ForeignLink`), which the run refuses. Judging a schema at `pero check` is not built (220 D17).

**300.** Nothing is wired: `Engine::new` is unchanged, and there is no new collaborator. 300 is the first binary that links `pero-engine` and with it `jsonschema`, so its lightness budget tests are the first to measure that (K2).

**303, 304, 151 to 153, 161.** The views show `waiting_for_retry` with `retry_at`, and `check_failed` with its `detail`, as 013 defines them; the log of an earlier attempt is read by its number (112 AT2).

## 9. How it is tested

### 9.1 Two targets

- `tests/acceptance/tests/engine_retries/`: the engine in the test process with the stand-ins of 200 9.3 and a `ManualClock`, and `check_result`, `check_detail` and `retry_delay` called directly. It starts no process.
- `tests/acceptance/tests/engine_retries_real/`: the engine in the test process with `pero_acceptance::launcher(&sandbox)`, as `engine_core_real` has it.

Every test is `#[tokio::test(flavor = "local")]`, or a plain `#[test]` for a case that awaits nothing.

### 9.2 The harness

- TH1. 200 H2 and H3 hold for the two targets: a test of `engine_retries` awaits only through `within` and never calls `poll_until`; a test of `engine_retries_real` waits for a state that a real process brings with `poll_until`, and for a future with `within`.
- TH2. **What the acceptance test author may add under `tests/acceptance/`:** the two folders `tests/engine_retries/` and `tests/engine_retries_real/`, each with its `main.rs` and the modules that it declares. Nothing else changes: no file of the harness in `src/`, no entry of `Cargo.toml`, no file of another target.
- TH3. A target may take the frozen file `tests/engine_core/support.rs`, or `tests/engine_core_real/support.rs`, in as a module with `#[path]`, unchanged, with `#[allow(dead_code)]` on that one `mod` line; or it may have a file of its own. What those files lack is added in a module of the new target: they end attempt 1 only (TH4).
- TH4. “Attempt n of `x` ends with E at T0 + s s” means: the test writes the result `{ format, run_id: RID, step: x, attempt: n, started_at: the start of attempt n, ended_at: T0 + s s, exit: E }` to `attempt_files(x, n).result_file`, as the wrapper would, with one rename; sets the clock to T0 + s s; and ends the wait of `x`. A `stop` or a `log_stop` is in the result only when the case names it.
- TH5. No test waits for real time. A test moves the `ManualClock` of the engine, and before it does, it has waited for the event or the state that the case names. It may read `pending_sleeps()` and `next_deadline()` of that clock, and await its `wait_for_pending` through `within`. In `engine_retries_real` the wrappers take their time from the clock file of the sandbox, which the test moves as well where a case says so.
- TH6. Where a case says that something does not happen, the test waits for the last event that the case expects, gives the runtime 32 turns and compares, as the tests of 200 do.
- TH7. Every secret value of a test is made up and holds the text `not-real`.
- TH8. No case depends on a permission that root ignores. Where a case names the keyword at which a result does not match, its schema and its result differ in exactly that one keyword.
- TH9. 200 Q1 to Q7 hold for `engine_retries_real`. Every command of a case ends by itself at once; no command sleeps, and the product sends no signal.
- TH10. A tree with unfinished code of this crate runs `cargo test -p pero-engine --lib` and `cargo test -p pero-acceptance --test engine_retries` only (200 Q6).

### 9.3 Unit tests

The developer's tests in `pero-engine` cover what the acceptance tests cannot reach from outside: the decision of RT4 for every reason with and without an attempt left, from a step state alone; the two path rules of CR3; a blocking task that does not return (CK4); that the result of an attempt is read once (CK5); the line of LG1; and the order of WT3 with three steps. A unit test that pins an order which no statement of 200 or of this file gives says so in a comment (200 code review 2, finding 2).

## 10. Files and dependencies

The task owns `crates/pero-engine`: `Cargo.toml` and everything under `src/`. It changes no other crate. `Cargo.lock` gets two names in the entry of `pero-engine` and no new package: `jsonschema` is in it already, through the acceptance crate. Under `tests/acceptance/` the acceptance test author adds exactly what TH2 lists.

Dependencies that `pero-engine` gets, both from `[workspace.dependencies]`:

| Crate | Why |
| --- | --- |
| `jsonschema`, with no feature | The result check. `CLAUDE.md`, “JSON Schema”, names it for exactly this, with its default features off. This is its first use in a product crate; K2 has what it costs |
| `pero-platform` | `open_walked` and `WalkError` (D14) |

`serde_json`, `tokio` with `rt`, `thiserror` and `log` are there since 200 and keep their features. No crate outside the workspace list is added, and `referencing` is not named: the kind `ValidationErrorKind::Referencing` is matched without its content.

## 11. Size, and for the board

**Size.** About 600 lines of product code, 500 of unit tests and 1 600 of acceptance tests, in one crate: less than 200. The two halves meet in one place, the end sequence, where a failed check is one more retried reason. It is one pull request, and no split is proposed. If a code reviewer finds it too large all the same, the cut is the result check (5.5, 5.6, the check cases): it would be `205-engine-result-check`, after 201, and 300 would depend on it.

**For the board.**

- No new row and no contract task.
- Row 203: a step found `waiting_for_retry`; an open attempt that is ended with the check and the decision; whether `retries.attempts` bounds a restart by `safe_to_restart` (section 8).
- Row 204: section 7.
- Row 211: section 8, “211”.
- Row 300: the first lightness measurement with `jsonschema` in the binary (K2).

## 12. Answers to the notes that earlier tasks left

- **“The retry decision after the end write” (the board, from design review 1 of 200).** The decision follows the end of the attempt, which 200 E1 to E5 establish, and takes the place where 200 made the step `failed`. It is written with the end, in the one write of 200 E6, and not in a second write (D1). Two writes would put a step on disk as `failed` that is not failed, for every reader and for a daemon that dies between them.
- **“The result check before the status and the reason `check_failed`.”** CK1 to CK3: between 200 E2 and E3.
- **“A refused lookup (137) is a start failure that the retries then cover.”** RT1, RT2 and WT5: the attempt of 200 A7 uses up one attempt, the step waits its delay, and the next attempt looks the folder up anew.
- **“Without wider bounds and without new required methods” (finding 5 of that review).** D20 and 5.11. The task adds no collaborator and no seam method.
- **How a restart in the middle of a wait neither loses nor adds an attempt.** By three things together: the decision and `retry_at` are in one write with the end (RT4); the number of the next attempt is taken from the state (WT4); and the wait is `sleep_until` a recorded moment (WT1). Section 6 has the states. The adoption itself is 203's; here the documents and the two functions are tested.
- **110 A7: the finished run state is the last write of a run.** WT7: a run is not finished while a step waits, and no write follows 200 F2.
- **113: the finished state is written only when no wrapper of the run is alive.** Unchanged: a step that waits has no wrapper, and 200 E7 holds for every attempt.
- **220, the note for 201.** D13 and CR2, CR3 follow it. D14 departs from its wording in one point: the file is opened with `open_walked`, which 028 added after that note and which itself opens the walked path with `open_regular` and `LastLink::Refuse`. What the note asks for holds: the run opens the file itself, without waiting, as a regular file, with a bound.
- **The open P3 findings of 200 in code that this task changes.** Taken as unit cases: the twin of the third test of `halted.rs` for a write that is refused (code review 2, finding 1), and “the result is read once” (code review 1, point 6). Left: an attempt whose `process` write is refused (point 4), which this task does not change; and a unit test that waits for an event that never comes (point 9), because ending such a test needs a real-time watchdog, and `CLAUDE.md`, “Clock”, names the only places that may have one. Finding 2 of code review 2 is met by the last sentence of 9.3.
- **The cases 37 and 38 of 200.** No case here takes its workflow by a name that lacks what the case expects, and TH8 rules out the second form.
- **151, the run that was “written to look like yours”.** A step `waiting_for_retry` with `retry_at` inside a run that is `running` is what this task writes.

## 13. Known limits

- K1. The check has no time limit, and its end sequence holds the run as a start sequence does (200 K7). A schema can be written so that judging takes long: in the prototype a chain of twenty nested `anyOf` took 0.86 s for a result that does not match, and twice that for every level more. Such a schema holds its own run and one blocking thread; other runs go on. A cancel waits for it (CN5).
- K2. Measured in the prototype, on macOS: a check of a result of 256 KiB takes about 3 MiB for its time; the library keeps the meta-schemas it has built, about 3.4 MiB, for the life of the process after the first check; and a program with `jsonschema` is about 8 MB larger on disk than one without, before stripping. An idle daemon that has run no check pays none of the memory. No binary links `pero-engine` before 300.
- K3. The step state holds every attempt and is written whole at every write. Nothing bounds `retries.attempts` below 4 294 967 295, so a step with a very large number and a command that always fails grows its state file.
- K4. A delay that does not fit gives `retry_at` = `Timestamp::MAX`: the step waits until the run is cancelled.
- K5. After a start failure of a later attempt before its launch, `invocation` is that of an earlier attempt (WT4, 200 K5).
- K6. The check judges the output folder as it is when the attempt ends. A file that an earlier attempt left passes the check of a later one (D9).
- K7. A number of the result that is not a whole number of 64 bits is judged as a floating-point number, and of a member that is named twice the last counts (CR6).
- K8. The `detail` of a result that does not match names the keyword of the schema, not the place in the result (D19). When the keyword lies in a meta-schema of the library (CR7, point 5), the `detail` names the schema file and a place that is not in it.
- K9. What the keyword `format` asserts is what the library does by default for the draft of the schema.
- K10. In a run that needs attention or is broken, a step stays `waiting_for_retry` with a `retry_at` that passes, until 203 or 204 takes the run up.
- K11. A retry can start later than `retry_at`: it waits for its permit, and for a sequence of its run that is under way.
- K12. A start failure that cannot heal, such as a reserved secret name, is retried like every other and fails again.

## 14. Assumptions

Each is also in `docs/open-questions.md` under `## 201-engine-retries-check`. **For the person** marks those that change what a user sees.

- A1. Retried: `exit_code`, `signal`, `timeout`, `check_failed`, `start_failed`. Not retried: `lost`, `stopped` (D2). **For the person.**
- A2. Every attempt in the state counts against `attempts`, a start failure included (D3).
- A3. The wait after attempt n is `delay` × `backoff`^(n − 1) (D4).
- A4. There is no largest delay and no largest number of attempts (D4, K3, K4). **For the person.**
- A5. The wait counts from the end of the failed attempt and is the same after every retried reason (D5, DL4).
- A6. A step that waits for its retry holds no place of a pool or of the global limit; the run keeps its place (D6). **For the person.**
- A7. The output folder is kept between attempts (D9, K6). **For the person.**
- A8. A step does not learn the number of its attempt (D8; 200 A5).
- A9. The engine makes the check, in the process of the daemon (D10, K1, K2). **For the person.**
- A10. Each file of a check is read up to 262 144 bytes (D15). **For the person.**
- A11. Links are followed for both files, through `open_walked` (D14).
- A12. A schema is one file: a reference to a URL or to another file is refused, and only a meta-schema that the library carries can be named (D18). **For the person.**
- A13. The `detail` of a failed check names the keyword of the schema and nothing of the result (D19, K8). **For the person.**
- A14. Every fault of the check is `check_failed` and is retried like a failed command; a broken schema uses up the attempts (D12).
- A15. In a run that needs attention or is broken a step is still written `waiting_for_retry`, and its wait is dropped (D7, K10).
- A16. A cancel makes a waiting step `failed` without a new attempt (D21). It binds 204. **For the person.**
- A17. The check has no time limit (K1). **For the person.**
- A18. The result file is looked at before the schema file, so of two faults the one of the result is named (CR1).

## 15. Verified and unverified

Two scratch crates were built and run on macOS (`notes.md` has the commands and the output). Verified by them:

- `jsonschema` 0.67.0 with no feature and a retriever that refuses: every row of CR7, the reference to a meta-schema of the library included; the kinds of the errors, `instance_path()` and `schema_path()` for the schemas and results of the test cases, of which `notes.md` says which rows were run letter for letter; that `Display` holds values of the result and the masked form still holds member names; that a schema that refers to itself builds and judges at once; the times of K1; the memory and the size of K2; the default pattern engine on a pattern that backtracks.
- `serde_json` 1.0.157: the faults, lines and columns of CR6, and the depth at which it stops.
- The arithmetic of DL2.
- Every workflow text of `test-cases.md` passes `pero_workflow::check_bytes` of main `630e6e6`, with the settings that the cases expect; `Timestamp::saturating_add` with the delay of case 16; and the texts of the errors of `open_walked` that the cases name.

Not verified:

- U1. Nothing of this design was built into the engine: the wait inside the run task, the drop of a wait, and the order of WT3 are reasoned from the code of 200.
- U2. The new targets with the frozen support files taken in by `#[path]` (TH3) were not compiled. `Fixture::end_without`, the public members `store`, `clock`, `launcher`, `provider` and the events of that file are what the cases need; the author has the second way of TH3 if one is missing.
- U3. Nothing ran on Linux. The memory and the size of K2 are of one machine.
- U4. The lightness budget with `jsonschema` in the binary: first measured by 300.
- U5. A sleep of the system clock until `Timestamp::MAX` (K4).
- U6. What the keyword `format` asserts (K9), and which meta-schemas the library carries besides those of the drafts 4, 7 and 2020-12, which were tried.
- U7. `CheckError::Unfinished` and the size of the error values.
