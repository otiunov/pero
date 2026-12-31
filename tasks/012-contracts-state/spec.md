# 012-contracts-state: specification

Design pass 1, iteration 2. What changed after design review 1 is listed in `notes.md`.

Task 019-contracts-step-log-state added to this specification, without a change of an existing member, of an example or of a format version: the enum `LogStopCause` and the member `log_stop` of `StepResult` (S13, the derives and the code block of section 5.5, V1, D1 and assumption A1), and a parenthesis each in S2, in S3 and in the note for 120 in section 10, on what a contracts task may add to format version 1 of the nine kinds of document until task 300-assembly is merged. The old and the new text of each stand in section 8 of `tasks/019-contracts-step-log-state/spec.md`. This file holds the new text, and it holds from the merge of 019.

Task 024-contracts-attempt-log-stop added to this specification, without a change of an existing member, of an example or of a format version: the member `log_stop` of `Attempt` (S8, the code block of section 5.5 and the line under it, and D1). It is an addition that S2 lets a contracts task make to version 1 of the step state before task 300-assembly is merged. The old and the new text of each stand in section 8 of `tasks/024-contracts-attempt-log-stop/spec.md`. This file holds the new text, and it holds from the merge of 024.

Task 032-contracts-run-source-root added to this specification, without a change of an existing member, of an example or of a format version: the member `source_root` of `RunContext` (S15, the code block of section 5.4 and the line under it, and D1). It is an addition that S2 lets a contracts task make to version 1 of the run context before task 300-assembly is merged. The old and the new text of each stand in section 8 of `tasks/032-contracts-run-source-root/spec.md`. This file holds the new text, and it holds from the merge of 032.

## 1. Scope

Board line: “State file types: run state, step state with attempts, step result, run context, active run marker, last interval, paused state, accepted workflow record, audit record.”

This task adds to `pero-contracts`, in the folder `src/state/`, the types of what the state files hold, and the one pair of functions that turns such a type into the bytes of a file and back. It decides two open questions of the concept: “the format of the wrapper’s result file” and “the exact format of state files”.

Nine kinds of file, called documents below:

| Document | Type | Written by | When |
| --- | --- | --- | --- |
| Run state | `RunState` | Daemon | When the run is created and on every change of the run |
| Step state | `StepState` | Daemon | On every change of the step |
| Step result | `StepResult` | Wrapper | Once per attempt, when the command has ended or could not be started |
| Run context | `RunContext` | Daemon | Once, when the run is created; steps read it |
| Active run marker | `ActiveRunMarker` | Daemon | Once, when the run is created; removed when the run is finished |
| Last scheduled interval | `LastInterval` | Daemon | When the schedule of the workflow fires |
| Paused state | `PausedState` | Daemon | On pause and on resume of the workflow |
| Accepted workflow record | `AcceptedWorkflow` | Daemon | When a workflow is accepted |
| Audit record | `AuditRecord` | Daemon | Once per event |

Every document has exactly one writer (concept, “State files”).

Out of scope:

- The state store interface, the file names, the folder layout, the write through a temporary file and a rename, “take the run if nobody owns it”: tasks 110 to 112. This specification names no file and no folder.
- The workflow YAML types (011) and the API types (013).
- Everything of the later waves: measurements in the step result, the state of start and poll steps, the owner and the lease of a run, tokens as an identity, the `run_after` trigger, the archive. Section 10 says how the formats grow to take them.
- The format of a step log. Section 10 proposes a task for it.
- Rules that span several members of a document, such as “a finished run has an end time”. The types are plain data; see decision S6.

## 2. Decisions

A decision that the concept does not cover is an assumption: it has a number from section 11 and an entry in `docs/open-questions.md`. Every behaviour this specification states was checked against a throwaway implementation of the whole interface, on the pinned toolchain.

| # | Decision | Choice | Follows from |
| --- | --- | --- | --- |
| S1 | Shape of a state file | One JSON document per file, an object whose first member is `format` | Concept “Workflow definition” (format version); `CLAUDE.md` “Technical decisions”, “Serialization” and “Contracts”. Assumption A2 |
| S2 | Format version | One constant per kind of document, `StateFile::FORMAT`, all `FormatVersion::V1` now. A kind gets a new version when a member, a variant or an enum text is added. (Text of 019: the sentence before this parenthesis holds without exception from the merge of task 300-assembly into main on. A contracts task that is merged before 300-assembly may add an optional member, a variant or an enum text to version 1 of any of the nine kinds of document, when every document written before the addition still reads, as the same value; it says so in its specification, as 019 does for `log_stop` of the step result. Whether 300-assembly is merged is seen on main, which then holds the file `tasks/300-assembly/spec.md`.) | Concept “Workflow definition”: a newer daemon reads older files |
| S3 | Reading | One function for all kinds, `StateFile::from_json`. It reads the format version first and compares it with the newest one it knows, and only then reads the content. So a file of a newer Pero gives “this format is newer”, not “unknown field”. (Text of 019: except for what S2 lets a contracts task add to version 1 before 300-assembly is merged. For a document that holds such an addition, a build from before it answers `ReadError::Invalid`, the answer for an unknown field.) | Concept “Workflow definition”; `CLAUDE.md` “Design rules” (state files carry a format version) |
| S4 | Layout of the text | Indented JSON, one member per line, members in a fixed order, maps sorted, a line feed at the end. The same value always gives the same bytes | Concept “API and MCP”: reading run folders directly is fine, and agents and people do it. Assumption A2 |
| S5 | Strictness | Reading rejects an unknown member at every level, also next to the tag of a variant that has no members | `CLAUDE.md` “Technical decisions”, “Serialization” |
| S6 | Plain data | The types have public fields and no constructors. Each member is valid by its own type; rules across members are the meaning of the members, written in section 5, and the tasks that write the files keep them. The types do not check them | The engine and scheduler tasks decide the life cycle; a check here would decide it for them. Assumption A3 |
| S7 | Statuses | Exactly the two lists of the concept | Concept “State files” |
| S8 | An attempt | Number, start time, end time, exit code, failure reason, as the concept lists them; and the signal that ended the command, one line of detail, the process, and, when the wrapper gave up the log of the attempt, why (text of 024: this last clause) | Concept “State files”, “Process tracking”. Assumption A4, and for the log assumption A1 of 024 |
| S9 | Failure reasons | The four of the concept: `exit_code`, `timeout`, `check_failed`, `stopped`; and `signal`, `start_failed`, `lost` | Concept “State files”. Assumption A4 |
| S10 | Not run | The reason is the failed step, or the cancel of the run | Concept “State files” (“the reason is recorded”). Assumption A5 |
| S11 | What ran | The exact command, the resolved working directory, the machine and the non-secret variables are one member of the step state, `invocation`, and describe the latest attempt | Concept “Investigation commands”; `CLAUDE.md` “Design rules” (the resolved path is recorded in the step state). Assumption A7 |
| S12 | A process | The PID as a number, and the start of the process as text: the value that the platform module gives (014), kept as a plain string. It is text and not a number, because the 014 design puts a boot id into the value on Linux, which no 64-bit number holds without loss. This crate neither checks nor interprets the text; two values are only compared for equality. `pero-contracts` cannot use the type of `pero-platform`, which depends on it, and it does not repeat the rule of that type, so the form of the text stays the decision of 014 | Concept “Process tracking” (PID and process start time); `CLAUDE.md` “Technical decisions”, “Platform module”, and “Contracts” (a base type where there is one: for this value the crate has none). Assumption A8 |
| S13 | Step result | Which attempt of which step, the start and end time, how the command ended (exit code, signal, or it could not be started), why the wrapper stopped it (timeout or a stop request), and, when the wrapper gave up the log of the attempt, why (text of 019: this last clause). No measurements | Concept “Process tracking” (exit code and time), “Reliability” (stopping), build plan (the wrapper enforces the timeout). Assumption A1, and for the log assumption A1 of 019 |
| S14 | Hooks and notifications | A command of a hook or of a notification event has the same step state and step result as a step. Its key is the list and the position: `on_failure.0` | Concept “Workflow hooks” (“they are ordinary steps”), “Notifications” (“every hook and every notification event is a list of commands”). Assumption A9 |
| S15 | Run context | The members the concept lists, the space variables, and the source root that the run started with (text of 032: this last clause) | Concept “Parameters, context and variables”. For the source root assumption A1 of 032 |
| S16 | “Attempt number” of the run context | `run_attempt`: 1 for a run that is not a rerun, the old run’s number plus 1 for a rerun | Concept “Parameters, context and variables”, “Rerun from a step”. Assumption A10 |
| S17 | Parameter values | Plain JSON, `serde_json::Value`; the names are plain strings. 011 is not merged, so its types cannot be used | Task 010 specification, section 9, note for 012. Assumption A11 |
| S18 | Who and how | `Actor`: the daemon itself, or a user by the name of the identity. `Trigger`: the schedule with the scheduled time, a manual start, or a rerun with the old run and the step | Concept “Access” (audit), “Authentication and authorization providers”. Assumption A13 |
| S19 | Commands on a run | The run state lists the cancel and resume requests the daemon accepted, with who and when | Concept “State files” (needs attention: resume “on the caller’s responsibility”); a cancel must survive a restart. Assumption A14 |
| S20 | Owner of a run | Nothing on disk. With one daemon and no cluster mode, “take the run if nobody owns it” needs no member in a file | `CLAUDE.md` “Design rules” (state store; no other daemons). Assumption A15 |
| S21 | Paused state | The file says “paused” or “resumed”, with who and when; no file means the default of the space | Concept “Pausing a workflow”. Assumption A16 |
| S22 | Accepted workflow record | Version, hash, when, who, through what (apply, reload, built in), the source root, and the file it was read from | Concept “Workflow version”, “Spaces and sources”, “Preflight check” (gate on reload). Assumption A18 |
| S23 | Audit record | One event: a run was started, a workflow was accepted, a workflow was deleted; with who and when | Concept “Access” (audit). Assumption A19 |
| S24 | Schemas | Every type implements `schemars::JsonSchema`, so that 013 can use the types inside API answers | `CLAUDE.md` “Technical decisions”, “JSON Schema” |
| S25 | Text of the plain enums | Each enum without members has `as_str` and `Display`, equal to its JSON text, for the output of commands | `CLAUDE.md` “Technical decisions”, “Contracts” (enum values are lower-case `snake_case` strings) |
| S26 | Dependencies | No new crate. `serde_json` becomes a normal dependency of `pero-contracts` | Task 010 specification, rule K3 |

## 3. Changes outside the folder

One line, allowed by rule K3 of the 010 specification: in `crates/pero-contracts/Cargo.toml` the line `serde_json = { workspace = true }` moves from `[dev-dependencies]` to `[dependencies]`, in alphabetical order (after `serde`, before `sha2`). Nothing else in that file changes. Task 011 may make the same edit; the two then merge without a conflict.

`src/lib.rs`, the base files, the root `Cargo.toml` and `tests/acceptance/Cargo.toml` are not changed. `Cargo.lock` does not change either: it already lists `serde_json` for `pero-contracts`.

## 4. Layout and ownership

Task 012 owns `crates/pero-contracts/src/state/**`.

- `src/state/mod.rs` gets the module documentation, the submodules and the re-exports. How the code is split into files inside the folder is the developer’s choice; submodules are private.
- Every public name of section 5 is reached as `pero_contracts::state::<Name>`, for example `pero_contracts::state::RunState`. Nothing is re-exported from the crate root (rule K1).
- The module uses the base types of the crate root and nothing from `workflow` or `api`.

## 5. Interface

Everything below is public and lives in `pero_contracts::state`. The base types (`FormatVersion`, `RunId`, `StepId`, `WorkflowName`, `SpaceName`, `ContentHash`, `Timestamp`, `Interval`, `NameError`, `FormatVersionError`) are those of the crate root.

Derives:

- Every struct and every enum below, except the three error enums: `Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema`. `StepKey` implements the last three by hand.
- The seven enums without members (`RunStatus`, `RunRequestKind`, `StepStatus`, `FailureReason`, `StopCause`, `AcceptedThrough`, `CommandList`) also: `Copy, Hash`. So does `LogStopCause`, an eighth enum without members (text of 019).
- `ProcessRef` also: `Hash`. It is not `Copy`, because it holds a string.
- `CommandList` and `StepKey` also: `PartialOrd, Ord`; `StepKey` also `Hash`.

The comments in the code are the meaning of the members. The developer keeps them as documentation comments. A sentence that begins with “Present” or “Absent” says what the writer of the file does; the type does not check it (decision S6).

### 5.1 Files

```rust
/// One kind of state file: a JSON document with its format version in the member `format`.
pub trait StateFile: serde::Serialize + serde::de::DeserializeOwned {
    /// What the file is called in messages, for example `run state`.
    const KIND: &'static str;
    /// The newest format version of this kind of file: the one this build writes.
    /// This build reads it and every older one.
    const FORMAT: FormatVersion;
    /// The format version this value carries: its field `format`.
    fn format_version(&self) -> FormatVersion;
    /// The bytes of the file that holds this value.
    fn to_json(&self) -> Result<Vec<u8>, WriteError>;
    /// The value that the bytes of a file hold.
    fn from_json(bytes: &[u8]) -> Result<Self, ReadError>;
}

impl StateFile for RunState;
impl StateFile for StepState;
impl StateFile for StepResult;
impl StateFile for RunContext;
impl StateFile for ActiveRunMarker;
impl StateFile for LastInterval;
impl StateFile for PausedState;
impl StateFile for AcceptedWorkflow;
impl StateFile for AuditRecord;

#[derive(Debug, thiserror::Error)]
pub enum ReadError {
    /// The file has a format version newer than this build reads.
    #[error("the {kind} has a format that this version of Pero does not read")]
    Unsupported { kind: &'static str, #[source] source: FormatVersionError },
    /// The bytes are not a document of this kind.
    #[error("the {kind} is not valid")]
    Invalid { kind: &'static str, #[source] source: serde_json::Error },
}

#[derive(Debug, thiserror::Error)]
pub enum WriteError {
    /// The value does not carry the format version that this build writes.
    #[error("the {kind} has format version {found}, and this version of Pero writes {expected}")]
    WrongFormat { kind: &'static str, found: u32, expected: u32 },
    /// The value could not be written as JSON.
    #[error("the {kind} cannot be written as JSON")]
    Json { kind: &'static str, #[source] source: serde_json::Error },
}
```

`to_json` and `from_json` are written once, as provided functions of the trait; the nine implementations give only the two constants and `format_version`.

### 5.2 Who and how

```rust
/// Who did something.
pub enum Actor {
    /// The daemon itself: the schedule, the periodic check of the workflow folders, the
    /// built-in system workflows.
    Daemon,
    /// A caller of the API. `name` is the name of the identity that the authentication
    /// interface returned: in the first version the operating system user on the socket.
    User { name: String },
}

/// How a run was started.
pub enum Trigger {
    /// By the schedule. `scheduled_for` is the scheduled time, which is the end of the interval.
    Schedule { scheduled_for: Timestamp },
    /// By the start command of a caller.
    Manual,
    /// By the rerun command: based on the run `based_on`, from the step `from_step` on.
    Rerun { based_on: RunId, from_step: StepId },
}
```

### 5.3 Step key

```rust
/// A list of commands of a workflow that is not its list of steps: one of the three hooks,
/// or one of the two notification events of the first version.
pub enum CommandList {
    OnSuccess,
    OnFailure,
    Always,
    NotifyFailed,
    NotifyRecovered,
}

impl CommandList {
    pub const fn as_str(self) -> &'static str;
}
impl std::fmt::Display for CommandList;

/// Which command of a run a step state or a step result describes.
pub enum StepKey {
    /// A step of the workflow.
    Step(StepId),
    /// The command at position `index`, counted from 0, of a hook or of a notification event.
    /// For a notification the position is that in the list that ran: the default of the
    /// space extended or replaced by the workflow.
    Entry { list: CommandList, index: u32 },
}

impl StepKey {
    /// The step id, when the key names a step.
    pub fn as_step(&self) -> Option<&StepId>;
}

impl From<StepId> for StepKey;
impl std::str::FromStr for StepKey { type Err = StepKeyError; }
impl std::fmt::Display for StepKey;
impl serde::Serialize for StepKey;
impl<'de> serde::Deserialize<'de> for StepKey;
impl schemars::JsonSchema for StepKey;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum StepKeyError {
    /// The text has no dot and is not a step id.
    #[error(transparent)]
    Step(NameError),
    /// The text has a dot and is not a list, a dot and a position.
    #[error("step key {value:?} is malformed: expected a step id, or one of on_success, on_failure, always, notify_failed and notify_recovered followed by a dot and a position, such as on_failure.0")]
    Malformed { value: String },
}
```

### 5.4 Run

```rust
pub enum RunStatus {
    Queued,
    Running,
    NeedsAttention,
    Success,
    Failed,
    Cancelled,
}

impl RunStatus {
    pub const fn as_str(self) -> &'static str;
    /// Whether the run is over: `Success`, `Failed` or `Cancelled`.
    pub const fn is_finished(self) -> bool;
}
impl std::fmt::Display for RunStatus;

pub enum RunRequestKind {
    Cancel,
    Resume,
}

impl RunRequestKind {
    pub const fn as_str(self) -> &'static str;
}
impl std::fmt::Display for RunRequestKind;

/// A command on a run that the daemon accepted.
pub struct RunRequest {
    pub kind: RunRequestKind,
    /// Who sent the command.
    pub by: Actor,
    /// When the daemon accepted it.
    pub at: Timestamp,
}

/// The state of one run.
pub struct RunState {
    pub format: FormatVersion,
    pub run_id: RunId,
    pub space: SpaceName,
    pub workflow: WorkflowName,
    pub status: RunStatus,
    /// When the daemon created the run: the same moment as `RunContext::started_at`.
    /// `run_id.start()` is this moment cut to the second.
    pub started_at: Timestamp,
    /// When the run reached a finished status. Absent before that.
    pub ended_at: Option<Timestamp>,
    /// The cancel and resume commands the daemon accepted for this run, oldest first.
    /// A cancel request in a run that is not finished means that the run is being stopped.
    /// A resume request names who took the responsibility for running a lost step again.
    pub requests: Vec<RunRequest>,
}

/// What a run was started with. Written once; a step gets its path in `PERO_CONTEXT_FILE`.
pub struct RunContext {
    pub format: FormatVersion,
    pub run_id: RunId,
    pub space: SpaceName,
    pub workflow: WorkflowName,
    /// The version of the accepted workflow the run started from. The first version is 1.
    pub workflow_version: u32,
    /// The hash of that workflow file.
    pub workflow_hash: ContentHash,
    /// How the run was started, with the scheduled time of a scheduled run.
    pub trigger: Trigger,
    /// Who started it: the daemon for a scheduled run, the caller otherwise.
    pub started_by: Actor,
    /// The actual start time: when the daemon created the run.
    pub started_at: Timestamp,
    /// The interval the run covers. A rerun has the interval of the run it is based on.
    pub interval: Interval,
    /// 1 for a run that is not a rerun; for a rerun, the number of the run it is based on plus 1.
    pub run_attempt: u32,
    /// The value of every parameter of the workflow, by parameter name: the default, or the
    /// value the caller gave. Values are plain JSON.
    pub params: std::collections::BTreeMap<String, serde_json::Value>,
    /// The names of the parameters whose value the caller gave.
    pub overridden: std::collections::BTreeSet<String>,
    /// The variables of the space as the run started, by key, without the `PERO_VAR_` prefix:
    /// those of the daemon, of the parent space and of the space itself. Never a secret.
    pub vars: std::collections::BTreeMap<String, String>,
    /// The source root the run started with, as an absolute path: `source_root` of the
    /// accepted workflow record that the run was created from, with its text unchanged. A
    /// working directory that starts with `./` is relative to it, for every step of the run,
    /// whatever becomes of the record afterwards. Absent when that record had none: the run
    /// then has no source root, and the record of a later moment is never read in its place.
    pub source_root: Option<String>,
}

/// Marks a run that is not finished.
pub struct ActiveRunMarker {
    pub format: FormatVersion,
    pub space: SpaceName,
    pub workflow: WorkflowName,
    pub run_id: RunId,
}
```

The member `source_root` of `RunContext` is of 032.

### 5.5 Step

```rust
pub enum StepStatus {
    Waiting,
    Running,
    Success,
    Failed,
    /// The condition of the step was not met. Nothing in the first version sets it.
    Skipped,
    NotRun,
    WaitingForRetry,
    Lost,
    Reused,
}

impl StepStatus {
    pub const fn as_str(self) -> &'static str;
}
impl std::fmt::Display for StepStatus;

/// Why an attempt failed.
pub enum FailureReason {
    /// The command exited with a code other than 0.
    ExitCode,
    /// A signal ended the command, and neither the timeout nor a stop request sent it.
    Signal,
    /// The timeout of the step passed and the command was stopped.
    Timeout,
    /// The command exited with 0 and the result check failed.
    CheckFailed,
    /// The command was stopped on request: a cancel of the run.
    Stopped,
    /// The command could not be started.
    StartFailed,
    /// The process is gone and left no step result.
    Lost,
}

impl FailureReason {
    pub const fn as_str(self) -> &'static str;
}
impl std::fmt::Display for FailureReason;

/// Why a step has the status `NotRun`.
pub enum NotRunReason {
    /// A step that this step needs, directly or through other steps, failed. `step` is the
    /// step that failed.
    StepFailed { step: StepId },
    /// The run was cancelled before the step started.
    Cancelled,
}

/// A process that can be found again after a restart of the daemon.
pub struct ProcessRef {
    pub pid: u32,
    /// The start of the process as the platform module gives it, as text. It is opaque:
    /// the text is kept as it is and is not checked, and two values are only compared for
    /// equality, on the machine that wrote them.
    pub start: String,
}

/// What an attempt was started with.
pub struct Invocation {
    /// The exact command, as it is given to `sh`.
    pub command: String,
    /// The working directory the step resolved to, as an absolute path.
    pub workdir: String,
    /// The host name of the machine.
    pub machine: String,
    /// Every environment variable given to the command whose value is not a secret.
    pub env: std::collections::BTreeMap<String, String>,
}

/// One attempt to run the command.
pub struct Attempt {
    /// 1 for the first attempt of the step in this run, then 2, 3 and so on.
    pub number: u32,
    /// When the daemon started the attempt.
    pub started_at: Timestamp,
    /// When the attempt ended; for a lost attempt, when the daemon found it lost.
    /// Absent while the attempt runs.
    pub ended_at: Option<Timestamp>,
    /// The exit code, when the command exited.
    pub exit_code: Option<i32>,
    /// The number of the signal, when a signal ended the command.
    pub signal: Option<i32>,
    /// Why the attempt failed. Absent while it runs and when it succeeded.
    pub reason: Option<FailureReason>,
    /// One line that says more about the failure, for example which check failed or why the
    /// command could not be started. Never a secret value.
    pub detail: Option<String>,
    /// The process the daemon started for the attempt. It stays after the attempt ended.
    pub process: Option<ProcessRef>,
    /// Present when the wrapper gave up the log of the attempt, with the cause: the log stops
    /// before the end of the output, and the rest of the output is in no log. The daemon
    /// copies it from `StepResult::log_stop` when it records the end of the attempt. Absent
    /// while the attempt runs, for an attempt that ended without a step result, and when the
    /// wrapper did not give the log up.
    pub log_stop: Option<LogStopCause>,
}

/// The state of one command of a run: a step, or a command of a hook or of a notification.
pub struct StepState {
    pub format: FormatVersion,
    pub run_id: RunId,
    pub step: StepKey,
    pub status: StepStatus,
    /// Present with the status `NotRun`.
    pub not_run: Option<NotRunReason>,
    /// Present with the status `Reused`: the run whose step folder holds the output that
    /// this step reuses.
    pub reused_from: Option<RunId>,
    /// Present with the status `WaitingForRetry`: when the next attempt is due.
    pub retry_at: Option<Timestamp>,
    /// What the latest attempt was started with. Absent until the first attempt starts.
    pub invocation: Option<Invocation>,
    /// The attempts, oldest first. Only the last one can be without `ended_at`.
    /// For a command of a hook or of a notification, every start of the command within the
    /// run is one attempt.
    pub attempts: Vec<Attempt>,
}

/// How the command ended, as the wrapper saw it.
pub enum Exit {
    /// The command exited with this code.
    Exited { code: i32 },
    /// The signal with this number ended the command.
    Signaled { signal: i32 },
    /// The wrapper could not start the command. `error` says why, in one line.
    NotStarted { error: String },
}

/// Why the wrapper stopped the command.
pub enum StopCause {
    /// The timeout of the step passed.
    Timeout,
    /// The daemon asked the wrapper to stop the command.
    Requested,
}

impl StopCause {
    pub const fn as_str(self) -> &'static str;
}
impl std::fmt::Display for StopCause;

/// Why the wrapper gave up the log of an attempt.
pub enum LogStopCause {
    /// A write to the log failed, for example on a full disk.
    WriteFailed,
}

impl LogStopCause {
    pub const fn as_str(self) -> &'static str;
}
impl std::fmt::Display for LogStopCause;

/// What the wrapper reports about one attempt.
pub struct StepResult {
    pub format: FormatVersion,
    pub run_id: RunId,
    pub step: StepKey,
    /// The number of the attempt: `Attempt::number`.
    pub attempt: u32,
    /// When the wrapper started the command, or tried to.
    pub started_at: Timestamp,
    /// When the command had ended.
    pub ended_at: Timestamp,
    pub exit: Exit,
    /// Present when the wrapper stopped the command: it sent the termination signal and,
    /// after the wait, killed the process group. Absent when the command ended by itself.
    pub stop: Option<StopCause>,
    /// Present when the wrapper gave up the log of the attempt, with the cause: from then on
    /// it wrote nothing more to the log, so the log stops before the end of the output and
    /// the rest of the output is in no log. Absent when the wrapper did not give the log up,
    /// and when the attempt has no log.
    pub log_stop: Option<LogStopCause>,
}
```

The enum `LogStopCause` and the member `log_stop` of `StepResult` are of 019. The member `log_stop` of `Attempt` is of 024.

### 5.6 Workflow

```rust
/// The last interval that the schedule of a workflow produced.
pub struct LastInterval {
    pub format: FormatVersion,
    pub space: SpaceName,
    pub workflow: WorkflowName,
    /// Its end is the last scheduled time.
    pub interval: Interval,
}

/// The pause or the resume that a caller asked for. No file means: the default of the space.
pub struct PausedState {
    pub format: FormatVersion,
    pub space: SpaceName,
    pub workflow: WorkflowName,
    /// `true` after a pause, `false` after a resume.
    pub paused: bool,
    pub changed_at: Timestamp,
    pub changed_by: Actor,
}

/// Through what a workflow was accepted.
pub enum AcceptedThrough {
    /// `pero apply`.
    Apply,
    /// A reload of a folder-managed space: the reload command or the periodic check.
    Reload,
    /// The definition built into the binary, for the system space.
    BuiltIn,
}

impl AcceptedThrough {
    pub const fn as_str(self) -> &'static str;
}
impl std::fmt::Display for AcceptedThrough;

/// What the daemon keeps next to the accepted copy of a workflow.
pub struct AcceptedWorkflow {
    pub format: FormatVersion,
    pub space: SpaceName,
    pub workflow: WorkflowName,
    /// The workflow version: 1 for the first accepted file, one more for every accepted
    /// file with a new hash.
    pub version: u32,
    /// The hash of the accepted file.
    pub hash: ContentHash,
    pub accepted_at: Timestamp,
    /// The caller of `pero apply` or of the reload command; the daemon for the periodic
    /// check and for a built-in definition.
    pub accepted_by: Actor,
    pub through: AcceptedThrough,
    /// The root of the source the workflow came from, as an absolute path: the clone of a
    /// folder-managed space, or the clone path that `pero apply` sent. A working directory
    /// that starts with `./` is relative to it. Absent when there is none.
    pub source_root: Option<String>,
    /// The file the accepted copy was read from, as an absolute path. Present only when the
    /// workflow came from a file of a folder-managed space.
    pub source_file: Option<String>,
}

/// What happened.
pub enum AuditEvent {
    /// A run was started.
    RunStarted { run_id: RunId, trigger: Trigger },
    /// A workflow file was accepted as the version `version`.
    WorkflowAccepted { version: u32, hash: ContentHash, through: AcceptedThrough },
    /// A workflow was deleted. `version` is its last accepted version.
    WorkflowDeleted { version: u32 },
}

/// One entry of the audit trail of a workflow.
pub struct AuditRecord {
    pub format: FormatVersion,
    pub at: Timestamp,
    pub by: Actor,
    pub space: SpaceName,
    pub workflow: WorkflowName,
    pub event: AuditEvent,
}
```

## 6. Behaviour

“Reading” a type means `serde_json::from_str` or `from_slice` for that type; “writing” means `serde_json::to_string`. `from_json` and `to_json` are the functions of `StateFile`. E1 to E9 and C1 to C20 are the examples of section 7.

### Files

- F1. The nine documents implement `StateFile` with these constants, and `format_version()` returns the field `format`:

| Type | `KIND` | `FORMAT` |
| --- | --- | --- |
| `RunState` | `run state` | `FormatVersion::V1` |
| `StepState` | `step state` | `FormatVersion::V1` |
| `StepResult` | `step result` | `FormatVersion::V1` |
| `RunContext` | `run context` | `FormatVersion::V1` |
| `ActiveRunMarker` | `active run marker` | `FormatVersion::V1` |
| `LastInterval` | `last interval` | `FormatVersion::V1` |
| `PausedState` | `paused state` | `FormatVersion::V1` |
| `AcceptedWorkflow` | `accepted workflow` | `FormatVersion::V1` |
| `AuditRecord` | `audit record` | `FormatVersion::V1` |

- F2. `to_json` returns the document as JSON in UTF-8 with this layout and nothing else: every member of an object and every element of a list on a line of its own, indented by two spaces for each level; a name, a colon, one space, the value; an empty list as `[]` and an empty object as `{}`; lines end with a line feed only, no line ends with a space, and the last byte is the one line feed after the closing brace. There is no byte order mark. E1 to E9 show the exact bytes.
- F3. Members are written in the order in which section 5 declares the fields, so `format` is always first. A variant with a tag writes `kind` first. A member that is an `Option` without a value is not written. The entries of `params`, `vars` and `env` are written in ascending order of their keys, and the names in `overridden` in ascending order, compared byte by byte; the order in which they were inserted does not matter.
- F4. Equal values give equal bytes.
- F5. `to_json` of a value whose `format_version()` is not `FORMAT` returns `Err(WriteError::WrongFormat { kind, found, expected })` with `kind` equal to `KIND`, `found` the number the value carries and `expected` the number of `FORMAT`. Nothing is written.
- F6. For every value `v` that `to_json` accepts, `from_json(&v.to_json()?)` gives a value equal to `v`. Writing `v` gives the same members in the same order as `to_json`, without the layout: `serde_json::from_slice::<serde_json::Value>(&v.to_json()?)` equals `serde_json::to_value(&v)`. One exception to the equality: a number with a fraction inside `params` is read back as `serde_json` reads it, which can differ in the last binary digit.
- F7. `from_json` checks in this order and returns the first failure:
  1. The bytes are one JSON value, with nothing but white space before and after it, and that value is an object with a member `format` that holds a format version. Otherwise `Err(ReadError::Invalid { kind, source })`.
  2. That format version is not newer than `FORMAT`. Otherwise `Err(ReadError::Unsupported { kind, source: FormatVersionError::Unsupported { found, newest } })`, with `found` the number in the file and `newest` the number of `FORMAT`. The rest of the document is not looked at: it may hold anything.
  3. The object is a document of this kind, as F9 to F13 say. Otherwise `Err(ReadError::Invalid { kind, source })`.

  In every error `kind` equals `KIND`.
- F8. Step 1 fails, with `Invalid`, for: no bytes at all; bytes that are not UTF-8; text that is not JSON, such as `{`; a JSON value that is not an object: a list (also `[2]`), a string, a number, `true`, `null`; an object without `format`; `format` that is 0, negative, above 4294967295, a number with a fraction such as `1.0`, a string such as `"1"`, or `null`; a byte order mark before the document; anything but white space after the document.
- F9. Step 3 fails, with `Invalid`, for:
  - a member that the type does not have, in the document itself and in every object inside it, also next to the `kind` of a variant without members (`Actor::Daemon`, `Trigger::Manual`, `NotRunReason::Cancelled`);
  - a missing member whose type is not an `Option`, in the document and in every object inside it;
  - a list or a map that is missing or `null`: `requests`, `attempts`, `params`, `overridden`, `vars`, `env` are always written, also when empty, and reading requires them;
  - a member of a struct that occurs twice;
  - a value of the wrong JSON type where a string, a number, a boolean, a list or a map is expected: for example `"paused": "yes"`, `"workflow_version": "7"`, `"vars": {"X": 1}`, `"overridden": "a"`, `"status": 5`;
  - a whole number member with a fraction, a negative value where the type is unsigned, or a value that does not fit the type (V6);
  - a value that its base type rejects. The text of the error’s source then contains the `Display` text of the base type’s error;
  - a text that is not one of the texts of a plain enum (V2), a `kind` that is not one of the variants, a missing `kind` (V5).
- F10. A member that is an `Option` reads as “no value” when it is missing and when it is `null`.
- F11. Reading accepts what is valid and not canonical, and gives the same value: members in any order, `kind` at any place among the members of a variant, a timestamp without the fraction, any white space between the tokens, line ends with a carriage return.
- F12. A value in `params` may be any JSON value: a string, a number, a boolean, `null`, a list, an object. It is kept as it is.
- F13. Inside `params`, `vars` and `env`, a key that occurs twice keeps the last value. A JSON value nested deeper than `serde_json` reads, which stops near 128 levels counted from the document, gives `Invalid`, and so does a number that fits no `f64`, such as `1e400`.
- F14. `std::error::Error::source` of a `ReadError` is the `source` field, for both variants. The source of `WriteError::WrongFormat` is `None`. `Display` gives the texts of section 5.1: for example `the active run marker has a format that this version of Pero does not read`, `the active run marker is not valid`, `the active run marker has format version 2, and this version of Pero writes 1`.
- F15. Not part of the contract, and no test relies on it either way: what `serde`’s derived readers accept beyond the written form for a value inside a document (an object given as a list of its members in order, a plain enum given as an object with one member), and which of the two errors a document with the member `format` twice gives. Such a document is never read successfully.

### Values

- V1. The seven enums without members are written as one JSON string, and `as_str()` and `Display` give the same text:

| Enum | Variants and texts, in the order of declaration |
| --- | --- |
| `RunStatus` | `Queued` `queued`, `Running` `running`, `NeedsAttention` `needs_attention`, `Success` `success`, `Failed` `failed`, `Cancelled` `cancelled` |
| `RunRequestKind` | `Cancel` `cancel`, `Resume` `resume` |
| `StepStatus` | `Waiting` `waiting`, `Running` `running`, `Success` `success`, `Failed` `failed`, `Skipped` `skipped`, `NotRun` `not_run`, `WaitingForRetry` `waiting_for_retry`, `Lost` `lost`, `Reused` `reused` |
| `FailureReason` | `ExitCode` `exit_code`, `Signal` `signal`, `Timeout` `timeout`, `CheckFailed` `check_failed`, `Stopped` `stopped`, `StartFailed` `start_failed`, `Lost` `lost` |
| `StopCause` | `Timeout` `timeout`, `Requested` `requested` |
| `AcceptedThrough` | `Apply` `apply`, `Reload` `reload`, `BuiltIn` `built_in` |
| `CommandList` | `OnSuccess` `on_success`, `OnFailure` `on_failure`, `Always` `always`, `NotifyFailed` `notify_failed`, `NotifyRecovered` `notify_recovered` |

`LogStopCause` is an eighth enum without members, with one variant and its text: `WriteFailed` `write_failed`. V1, V2 and S4 hold for it as for the seven. (Text of 019.)

- V2. Such an enum reads from exactly these strings. Any other string is rejected: another case (`"Queued"`, `"QUEUED"`), another spelling (`"needs attention"`, `"needs-attention"`), an unknown text, the empty string. A number, a boolean, `null` and a list are rejected.
- V3. `RunStatus::is_finished()` is `true` for `Success`, `Failed` and `Cancelled`, and `false` for `Queued`, `Running` and `NeedsAttention`.
- V4. The five enums with a tag are written as an object: the member `kind` with the text of the variant, then the members of the variant in the order of declaration.

| Type | Value | Written |
| --- | --- | --- |
| `Actor` | `Daemon` | `{"kind":"daemon"}` |
| `Actor` | `User { name: "alice" }` | `{"kind":"user","name":"alice"}` |
| `Trigger` | `Schedule { scheduled_for: 2026-12-10T03:00:00Z }` | `{"kind":"schedule","scheduled_for":"2026-12-10T03:00:00.000Z"}` |
| `Trigger` | `Manual` | `{"kind":"manual"}` |
| `Trigger` | `Rerun { based_on: 2026-12-09T03-00-01Z_ab12, from_step: transform }` | `{"kind":"rerun","based_on":"2026-12-09T03-00-01Z_ab12","from_step":"transform"}` |
| `NotRunReason` | `StepFailed { step: fetch }` | `{"kind":"step_failed","step":"fetch"}` |
| `NotRunReason` | `Cancelled` | `{"kind":"cancelled"}` |
| `Exit` | `Exited { code: 0 }` | `{"kind":"exited","code":0}` |
| `Exit` | `Signaled { signal: 9 }` | `{"kind":"signaled","signal":9}` |
| `Exit` | `NotStarted { error: "No such file or directory (os error 2)" }` | `{"kind":"not_started","error":"No such file or directory (os error 2)"}` |
| `AuditEvent` | `RunStarted { run_id: 2026-12-10T03-00-02Z_k7f2, trigger: Manual }` | `{"kind":"run_started","run_id":"2026-12-10T03-00-02Z_k7f2","trigger":{"kind":"manual"}}` |
| `AuditEvent` | `WorkflowAccepted { version: 3, hash: ContentHash::of(b"abc"), through: Apply }` | `{"kind":"workflow_accepted","version":3,"hash":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","through":"apply"}` |
| `AuditEvent` | `WorkflowDeleted { version: 3 }` | `{"kind":"workflow_deleted","version":3}` |

- V5. Such an enum reads from an object with `kind` at any place and exactly the members of that variant. It rejects: an unknown `kind` (`{"kind":"token","name":"x"}` for `Actor`), a `kind` in another case (`"Daemon"`), a `kind` that is not a string, a missing `kind`, a missing member of the variant, a member the variant does not have (`{"kind":"daemon","name":"x"}`, `{"kind":"manual","scheduled_for":"2026-12-10T03:00:00Z"}`, `{"kind":"cancelled","step":"a"}`, `{"kind":"exited","code":0,"signal":9}`), a member of the wrong type, and a string, a number or `null` in place of the object. `Trigger::Rerun` rejects a `from_step` that is not a step id, such as `on_failure.0`.
- V6. Numbers. `u32` members (`workflow_version`, `run_attempt`, `version`, `number`, `attempt`, `pid`) read every whole number from 0 to 4294967295 and reject -1, 4294967296, `1.0` and `"7"`. `exit_code`, `signal`, `code` read every whole number from -2147483648 to 2147483647 and reject 2147483648 and `1.5`. The types do not reject 0 for a version or an attempt number.
- V7. The start of a process. `ProcessRef::start` reads a JSON string whatever its text is, and keeps the text as it is: no pattern and no length is checked and nothing is trimmed. So the empty string, a text with spaces at its ends and a text with characters outside ASCII are read, and the value is written back as the same string. It rejects everything that is not a string: a number such as `8412345`, a boolean, `null`, a list and an object. `start` is required (D1).

### Step key

- K1. The text of a step key is one of two forms. For `Step(id)`: the step id. For `Entry { list, index }`: the text of the list (V1), a dot, and the index in decimal without sign and without leading zeros. Examples: `fetch`, `on_failure.0`, `notify_recovered.12`, `always.4294967295`.
- K2. `Display` writes that text.
- K3. `FromStr` of a text without a dot applies the rule of `StepId` and gives `Ok(StepKey::Step(id))`, or `Err(StepKeyError::Step(error))` with the `NameError` that `StepId::new` gives, whose `what` is `step id`. So `always` and `on_failure` are steps with those ids, and the empty string gives `StepKeyError::Step(NameError::Empty { what: "step id" })`.
- K4. `FromStr` of a text with a dot gives `Ok(StepKey::Entry { list, index })` when the part before the first dot is one of the five list texts and the part after it is `0`, or one to ten ASCII digits that do not start with `0` and name a number up to 4294967295. Any other text with a dot gives `Err(StepKeyError::Malformed { value })` with `value` equal to the whole input: `on_failure.`, `on_failure.01`, `on_failure.00`, `on_failure.4294967296`, `on_failure.-1`, `on_failure.+1`, `on_failure.x`, `on_failure.1.2`, `on_failure. 1`, `on_failure.0` with a space at the end, `fetch.0`, `.0`, `a.b`, `ON_FAILURE.0`, `notify.failed.0`, `on_failure.１` with a full-width digit.
- K5. Parsing the `Display` text of a key gives back an equal key. `StepKey::from(id)` equals `StepKey::Step(id)`. `as_step()` is `Some(&id)` for `Step(id)` and `None` for an `Entry`.
- K6. Keys order like this: every `Step` before every `Entry`; steps as their ids order; entries by list in the order `on_success`, `on_failure`, `always`, `notify_failed`, `notify_recovered`, and within a list by index as a number, so `on_failure.2` is before `on_failure.10`.
- K7. A step key is written as one JSON string, its `Display` text, and reads only from a string, with the checks of K3 and K4. When a check fails, the message of the serde error contains the `Display` text of the `StepKeyError`. A number, a boolean, `null`, a list and a map are rejected. A step key works as a map key: a `BTreeMap<StepKey, T>` is written as a JSON object whose members are in the order of K6, and reads back equal; a key that breaks the rule fails the read.
- K8. The `Display` text of `StepKeyError::Step(error)` is that of `error`. The text of `Malformed` is the one in section 5.3, with the input in quotes as `{:?}` writes it.

### Documents

- D1. Members of the documents and of the structs inside them. A member is required when its type is not an `Option`.

| Type | Required members, in the order written | Optional members |
| --- | --- | --- |
| `RunState` | `format`, `run_id`, `space`, `workflow`, `status`, `started_at`, `requests` | `ended_at` |
| `StepState` | `format`, `run_id`, `step`, `status`, `attempts` | `not_run`, `reused_from`, `retry_at`, `invocation` |
| `StepResult` | `format`, `run_id`, `step`, `attempt`, `started_at`, `ended_at`, `exit` | `stop`, `log_stop` (of 019) |
| `RunContext` | `format`, `run_id`, `space`, `workflow`, `workflow_version`, `workflow_hash`, `trigger`, `started_by`, `started_at`, `interval`, `run_attempt`, `params`, `overridden`, `vars` | `source_root` (of 032) |
| `ActiveRunMarker` | `format`, `space`, `workflow`, `run_id` | none |
| `LastInterval` | `format`, `space`, `workflow`, `interval` | none |
| `PausedState` | `format`, `space`, `workflow`, `paused`, `changed_at`, `changed_by` | none |
| `AcceptedWorkflow` | `format`, `space`, `workflow`, `version`, `hash`, `accepted_at`, `accepted_by`, `through` | `source_root`, `source_file` |
| `AuditRecord` | `format`, `at`, `by`, `space`, `workflow`, `event` | none |
| `RunRequest` | `kind`, `by`, `at` | none |
| `Invocation` | `command`, `workdir`, `machine`, `env` | none |
| `Attempt` | `number`, `started_at` | `ended_at`, `exit_code`, `signal`, `reason`, `detail`, `process`, `log_stop` (of 024) |
| `ProcessRef` | `pid`, `start` | none |

- D2. For each of E1 to E9: `to_json` of the value that the example describes gives exactly the bytes of the example, and `from_json` of those bytes gives that value.
- D3. For each of C1 to C20: writing the value gives exactly the text of the example, and `from_json` of that text gives that value.
- D4. The types hold what their members can hold and check no rule across members: a `RunState` with the status `Success` and no `ended_at`, a `StepState` with the status `Waiting` and a `not_run` member, an `Attempt` with both `exit_code` and `signal` are written and read like any other value.

### Schemas

- S1. Every struct and enum of section 5 except the error enums implements `schemars::JsonSchema`.
- S2. `schemars::schema_for!` of each of the nine documents gives a root with `"type": "object"`, `"additionalProperties": false`, a `required` list that holds exactly the required members of D1, and `properties` whose names are exactly the required and the optional members of D1. `properties.format` holds `"type": "integer"`, `"minimum": 1`, `"maximum": 4294967295`. The same holds, without `format`, for `RunRequest`, `Invocation`, `Attempt` and `ProcessRef`. In the schema of `ProcessRef`, `properties.start` holds `"type": "string"` and none of `pattern`, `minLength` and `maxLength`: the schema is as plain as the reader (V7).
- S3. The schema of `StepKey` has `"type": "string"` and `"pattern": "^([a-z0-9][a-z0-9_-]{0,63}|(on_success|on_failure|always|notify_failed|notify_recovered)\\.(0|[1-9][0-9]{0,9}))$"` (the pattern as a JSON string; the regular expression has one backslash), and it is inlined where another schema uses it: `properties.step` of the schema of `StepState` holds these two keywords.
- S4. The schema of an enum without members names exactly the texts of V1. `schemars` gives it one of two shapes, depending on which variants have a documentation comment: a root with `"type": "string"` and an `enum` list; or a root with a `oneOf` list whose entries each have `"type": "string"` and an `enum` list or a `const`. Either way the strings of those `enum` lists and `const` members, taken together, are the texts of V1, each once; their order and the shape are not part of the contract. The schema of an enum with a tag has a `oneOf` list with one entry per variant, in the order of declaration; each entry has `"type": "object"`, `"additionalProperties": false`, `properties.kind` with `"const"` equal to the text of the variant, and a `required` list with `kind` and the members of the variant.
- S5. A schema may also carry `title`, `description`, `format` and `$defs`; no statement here is about them.

### General

- P1. No public function of the module panics, for any input: `from_json` for any bytes, `to_json` for any value, `FromStr` of `StepKey` for any text.
- P2. Every struct and enum of section 5 except the error enums is `Debug + Clone + PartialEq + Eq + Send + Sync`. The three error enums implement `std::error::Error + Send + Sync + 'static`.

### Workspace

- W1. `crates/pero-contracts/Cargo.toml` lists `serde_json = { workspace = true }` under `[dependencies]` and not under `[dev-dependencies]`, and is otherwise as on main.
- W2. `scripts/check.sh` passes.
- W3. Compared with main, the task branch changes, outside `tasks/` and `docs/open-questions.md`, only files under `crates/pero-contracts/src/state/`, the one line of W1, and the acceptance tests of this task.

## 7. Examples

The values use `2026-12-10T03-00-02Z_k7f2` as the run, `team` as the space, `portal-export` as the workflow and `ContentHash::of(b"abc")` as the hash, unless the text shows something else. A timestamp in an example is the `Timestamp` that its text parses to. The start of a process in an example has the form that the 014 design gives on Linux; the contract takes any text (V7).

Each of E1 to E9 is the whole output of `to_json`: the text below followed by one line feed.

E1, a `RunContext`. `params` holds `full_refresh` → `false`, `limit` → `250`, `region` → `"eu"`; `overridden` holds `limit` and `region`.

```json
{
  "format": 1,
  "run_id": "2026-12-10T03-00-02Z_k7f2",
  "space": "team",
  "workflow": "portal-export",
  "workflow_version": 7,
  "workflow_hash": "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
  "trigger": {
    "kind": "schedule",
    "scheduled_for": "2026-12-10T03:00:00.000Z"
  },
  "started_by": {
    "kind": "daemon"
  },
  "started_at": "2026-12-10T03:00:02.417Z",
  "interval": {
    "start": "2026-12-09T03:00:00.000Z",
    "end": "2026-12-10T03:00:00.000Z"
  },
  "run_attempt": 1,
  "params": {
    "full_refresh": false,
    "limit": 250,
    "region": "eu"
  },
  "overridden": [
    "limit",
    "region"
  ],
  "vars": {
    "BUCKET": "exports",
    "PORTAL_API_URL": "https://portal.example/api"
  }
}
```

E2, a `RunState`.

```json
{
  "format": 1,
  "run_id": "2026-12-10T03-00-02Z_k7f2",
  "space": "team",
  "workflow": "portal-export",
  "status": "cancelled",
  "started_at": "2026-12-10T03:00:02.417Z",
  "ended_at": "2026-12-10T03:07:11.000Z",
  "requests": [
    {
      "kind": "cancel",
      "by": {
        "kind": "user",
        "name": "alice"
      },
      "at": "2026-12-10T03:06:10.000Z"
    }
  ]
}
```

E3, a `StepState` with the key `StepKey::Step` of `fetch`. The one attempt has no `signal` and no `detail`; the state has no `not_run` and no `reused_from`.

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

E4, a `StepResult`.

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
  "stop": "timeout"
}
```

E5, an `ActiveRunMarker`.

```json
{
  "format": 1,
  "space": "team",
  "workflow": "portal-export",
  "run_id": "2026-12-10T03-00-02Z_k7f2"
}
```

E6, a `LastInterval`.

```json
{
  "format": 1,
  "space": "team",
  "workflow": "portal-export",
  "interval": {
    "start": "2026-12-09T03:00:00.000Z",
    "end": "2026-12-10T03:00:00.000Z"
  }
}
```

E7, a `PausedState`.

```json
{
  "format": 1,
  "space": "team",
  "workflow": "portal-export",
  "paused": true,
  "changed_at": "2026-12-10T09:30:00.000Z",
  "changed_by": {
    "kind": "user",
    "name": "alice"
  }
}
```

E8, an `AcceptedWorkflow`.

```json
{
  "format": 1,
  "space": "team",
  "workflow": "portal-export",
  "version": 7,
  "hash": "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
  "accepted_at": "2026-12-08T14:00:00.000Z",
  "accepted_by": {
    "kind": "daemon"
  },
  "through": "reload",
  "source_root": "/srv/pero/spaces/team/portal",
  "source_file": "/srv/pero/spaces/team/portal/pero/portal-export.yaml"
}
```

E9, an `AuditRecord`, in the space `sandbox`.

```json
{
  "format": 1,
  "at": "2026-12-08T14:00:00.000Z",
  "by": {
    "kind": "user",
    "name": "alice"
  },
  "space": "sandbox",
  "workflow": "portal-export",
  "event": {
    "kind": "workflow_accepted",
    "version": 3,
    "hash": "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
    "through": "apply"
  }
}
```

Each of C1 to C20 is one line: what `serde_json::to_string` gives for the value. An `Option` that the text does not show has no value.

C1, a `RunState` that is queued:

```json
{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","space":"team","workflow":"portal-export","status":"queued","started_at":"2026-12-10T03:00:02.417Z","requests":[]}
```

C2, a `RunContext` of a rerun, with no parameters and no variables:

```json
{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","space":"team","workflow":"portal-export","workflow_version":7,"workflow_hash":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","trigger":{"kind":"rerun","based_on":"2026-12-09T03-00-01Z_ab12","from_step":"transform"},"started_by":{"kind":"user","name":"alice"},"started_at":"2026-12-10T03:00:02.417Z","interval":{"start":"2026-12-09T03:00:00.000Z","end":"2026-12-10T03:00:00.000Z"},"run_attempt":2,"params":{},"overridden":[],"vars":{}}
```

C3, a `RunContext` of a manual run:

```json
{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","space":"team","workflow":"portal-export","workflow_version":7,"workflow_hash":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"alice"},"started_at":"2026-12-10T03:00:02.417Z","interval":{"start":"2026-12-09T03:00:00.000Z","end":"2026-12-10T03:00:00.000Z"},"run_attempt":1,"params":{},"overridden":[],"vars":{}}
```

C4, a `StepState` that waits:

```json
{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"publish","status":"waiting","attempts":[]}
```

C5, a `StepState` not run after a failed step:

```json
{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"publish","status":"not_run","not_run":{"kind":"step_failed","step":"fetch"},"attempts":[]}
```

C6, a `StepState` not run after a cancel:

```json
{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"publish","status":"not_run","not_run":{"kind":"cancelled"},"attempts":[]}
```

C7, a `StepState` that is reused:

```json
{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"publish","status":"reused","reused_from":"2026-12-09T03-00-01Z_ab12","attempts":[]}
```

C8, a `StepState` of the first command of the failure hook, `StepKey::Entry { list: CommandList::OnFailure, index: 0 }`, with a lost attempt and a successful one:

```json
{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"on_failure.0","status":"success","invocation":{"command":"./quarantine_files.sh","workdir":"/srv/pero/apps/hooks","machine":"etl-1","env":{}},"attempts":[{"number":1,"started_at":"2026-12-10T03:12:00.000Z","ended_at":"2026-12-10T03:15:00.000Z","reason":"lost","detail":"the process is gone and left no result","process":{"pid":5001,"start":"linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8484045"}},{"number":2,"started_at":"2026-12-10T03:15:01.000Z","ended_at":"2026-12-10T03:15:02.000Z","exit_code":0,"process":{"pid":5002,"start":"linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8502145"}}]}
```

C9, a `StepState` that runs:

```json
{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"publish","status":"running","invocation":{"command":"uv run publish.py","workdir":"/srv/pero/apps/tasks/portal","machine":"etl-1","env":{}},"attempts":[{"number":1,"started_at":"2026-12-10T03:12:00.000Z","process":{"pid":5003,"start":"linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8484051"}}]}
```

C10, a `StepResult` of a command that exited with 0:

```json
{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"fetch","attempt":1,"started_at":"2026-12-10T03:01:05.300Z","ended_at":"2026-12-10T03:11:06.000Z","exit":{"kind":"exited","code":0}}
```

C11, a `StepResult` of a command that could not be started:

```json
{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"fetch","attempt":1,"started_at":"2026-12-10T03:00:03.000Z","ended_at":"2026-12-10T03:00:03.000Z","exit":{"kind":"not_started","error":"No such file or directory (os error 2)"}}
```

C12, a `StepResult` of the second command of the failed notification, stopped on request:

```json
{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"notify_failed.1","attempt":1,"started_at":"2026-12-10T03:01:05.300Z","ended_at":"2026-12-10T03:11:06.000Z","exit":{"kind":"exited","code":143},"stop":"requested"}
```

C13, a `PausedState` after a resume:

```json
{"format":1,"space":"team","workflow":"portal-export","paused":false,"changed_at":"2026-12-10T09:30:00.000Z","changed_by":{"kind":"user","name":"alice"}}
```

C14, an `AcceptedWorkflow` of a built-in definition:

```json
{"format":1,"space":"system","workflow":"prune","version":1,"hash":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","accepted_at":"2026-12-08T14:00:00.000Z","accepted_by":{"kind":"daemon"},"through":"built_in"}
```

C15, an `AcceptedWorkflow` that was applied:

```json
{"format":1,"space":"team","workflow":"portal-export","version":7,"hash":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","accepted_at":"2026-12-08T14:00:00.000Z","accepted_by":{"kind":"user","name":"alice"},"through":"apply","source_root":"/home/alice/src/portal"}
```

C16, an `AuditRecord` of a scheduled run:

```json
{"format":1,"at":"2026-12-08T14:00:00.000Z","by":{"kind":"daemon"},"space":"sandbox","workflow":"portal-export","event":{"kind":"run_started","run_id":"2026-12-10T03-00-02Z_k7f2","trigger":{"kind":"schedule","scheduled_for":"2026-12-10T03:00:00.000Z"}}}
```

C17, an `AuditRecord` of a rerun:

```json
{"format":1,"at":"2026-12-08T14:00:00.000Z","by":{"kind":"user","name":"alice"},"space":"sandbox","workflow":"portal-export","event":{"kind":"run_started","run_id":"2026-12-10T03-00-02Z_k7f2","trigger":{"kind":"rerun","based_on":"2026-12-09T03-00-01Z_ab12","from_step":"transform"}}}
```

C18, an `AuditRecord` of a deleted workflow:

```json
{"format":1,"at":"2026-12-08T14:00:00.000Z","by":{"kind":"user","name":"alice"},"space":"sandbox","workflow":"portal-export","event":{"kind":"workflow_deleted","version":3}}
```

C19, a `RunState` that runs again after a resume:

```json
{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","space":"team","workflow":"portal-export","status":"running","started_at":"2026-12-10T03:00:02.417Z","requests":[{"kind":"resume","by":{"kind":"user","name":"alice"},"at":"2026-12-10T03:06:10.000Z"}]}
```

C20, a `StepState` that failed on its timeout: the one attempt was ended by a signal and has no `exit_code`:

```json
{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"publish","status":"failed","invocation":{"command":"uv run publish.py","workdir":"/srv/pero/apps/tasks/portal","machine":"etl-1","env":{}},"attempts":[{"number":1,"started_at":"2026-12-10T03:12:00.000Z","ended_at":"2026-12-10T03:23:00.500Z","signal":9,"reason":"timeout","detail":"the timeout of 10m passed","process":{"pid":5003,"start":"linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8484051"}}]}
```

## 8. Dependencies

No new crate enters the workspace.

| Dependency | Change | Reason |
| --- | --- | --- |
| `serde_json` | From `[dev-dependencies]` to `[dependencies]` of `pero-contracts` | `to_json` and `from_json` produce and read JSON, and `params` holds `serde_json::Value`. The crate is already in the tree of `pero-contracts`: `schemars` depends on it. Rule K3 of the 010 specification allows exactly this edit |

`serde`, `schemars` and `thiserror` are already dependencies of the crate. The module does no input or output and does not use Tokio.

Notes for the developer, not part of the contract:

- `serde`’s derive ignores extra members next to the tag of a variant without members, also with `deny_unknown_fields`. Checked: reading such an enum through a private copy whose variants all have braces, with `#[serde(from = "…")]`, gives the behaviour of V5, and `schemars` still writes the schema of S4 under the public name.
- A derived reader takes the format version from a list too, so `[2]` would give `Unsupported`. Checked: a reader for step 1 of F7 that accepts a map only, and skips the other members without building them, gives F8, and a document nested 100 000 levels deep in a skipped member does not overflow the stack.
- A documentation comment on a variant of an enum without members changes the shape of its schema: `schemars` then writes that variant as an entry of a `oneOf` list, with a `const`. S4 allows both shapes, so the comments stay on the variants.

## 9. Files this task may touch

- `crates/pero-contracts/src/state/**`
- `crates/pero-contracts/Cargo.toml`, only as section 3 says
- `docs/open-questions.md`, `tasks/012-contracts-state/**`

The acceptance test author adds one test target, the folder `tests/acceptance/tests/contracts_state/` with its `main.rs`, and changes no other file under `tests/acceptance/`: `tests/acceptance/Cargo.toml` already lists `pero-contracts`, `schemars`, `serde` and `serde_json`. The tests need no async runtime, no clock and no files.

## 10. Split and notes for other tasks

This task stays one pull request.

Proposed new task. It is a proposal only: the main session decides whether it goes on the board and with which dependencies, and the design of that task decides what it holds.

| Id suggestion | Proposed scope | Depends on | Needed by |
| --- | --- | --- | --- |
| `015-contracts-log` | The format of a step log file, which the wrapper writes (121) and the state store reads (112): a line with its timestamp and its stream marker, and the note that stands for a dropped middle. The two crates may depend on contracts only, so neither can define the format for the other | 010 at least | 112, 121 |

Not decided here, and left to the design of that task and to the main session:

- Where its code lives. Rules K1 to K4 of the 010 specification give folders of `pero-contracts` to 011, 012 and 013 only, and `src/lib.rs` is a base file that later tasks do not edit.
- Whether 013 depends on it. That turns on whether the answers of the log commands carry the lines with their parts or as text.
- Which task defines a position in a log, for “following from a position”.

How the formats take the later waves, without building them now: a new member, a new variant or a new enum text raises the format version of that kind of document, and `from_json` then reads the older version and returns the newest type. Measurements become members of `StepResult`, the remote job of a start and poll step a member of `StepState`, the owner and the lease members of `RunState` or `ActiveRunMarker`, a token a variant of `Actor`, `run_after` a variant of `Trigger`.

Notes for existing tasks:

- Every task that builds a document (110, 111, 120 and the engine tasks): fill the member `format` from the constant, as in `format: RunState::FORMAT`, and never with a literal, so that a later format version cannot be missed in one of the writers. `to_json` refuses every other version (F5).
- 011: nothing is needed from it. If it defines a type for a parameter value, a later contracts task may put it in place of `serde_json::Value` in `RunContext::params`. The JSON of a string and of a boolean does not change with that. The JSON of a number stays the same only if the type writes it as `serde_json::Number` does, so that the `250` of E1 does not become `250.0`. Such a type also reads fewer values than F12 does today, which takes `null`, lists and objects too; acceptance case 26 then changes through a specification review. `CommandList` names the hooks and the notification events on the state side and does not use the YAML types.
- 013: the types can be used inside API answers as they are; `Actor`, `Trigger` and `StepKey` are meant to be shared. A step key is one path segment or argument: `fetch`, `on_failure.0`.
- 014: nothing is needed from it. `ProcessRef::start` holds the text of the process start that the platform module gives, as it is, and `ProcessRef::pid` the number of the process id. This crate repeats neither the rule of that text nor the range of that id, so the form of the text can still change in 014 without a change here.
- 110: read and write the documents only with `from_json` and `to_json`. The step result belongs to one attempt, so its place on disk must tell attempts apart, or the reader checks `attempt`. No owner is stored: with one daemon, “take the run if nobody owns it” is answered in memory by the store, and a restarted daemon owns nothing yet.
- 111: decides whether a started run also gets an audit record, or whether the run context is its only record; the type allows both. A workflow without a paused state file follows the default of its space.
- 120: writes `StepResult`. A daemon that reads a result written by a newer `pero wrapper`, after the binary was replaced on disk, gets `ReadError::Unsupported`; the wrapper task decides what the step becomes then. (Text of 019: a daemon from before an addition that S2 allows to version 1 gets `ReadError::Invalid` instead, for a result that holds what was added; see S2 and S3. 120 counts both as no result.)
- 200 to 203: keep the meaning of the members in section 5. `invocation.env` and `detail` never hold a secret value. A command of a hook or of a notification gets one more attempt each time it is started within the run; the failure hook can start twice, on entering needs attention and at the end.
- 202: the concept’s list of what the data root holds has no file for “the workflow is failing”. The previous outcome that decides whether a notification fires comes from the run history.
- 210, 211: every run has an interval; what a run of a workflow without a schedule gets is theirs to decide (010, assumption A10). A scheduled run that `on_overlap: skip` drops leaves no state file of its own.
- 120, 212 and the engine tasks: `Attempt::process` is the process the daemon started, which is `pero wrapper`. The task that fills it writes the values of the platform module as they are: the number of the process id into `pid`, and the text of the process start, `to_string()`, into `start`. The task that reads it converts back, with `parse()` for the start. Both conversions back can fail, because the file admits more than the platform types do: a `pid` of 0 or above 2 147 483 647, and a `start` that is not the text of a process start. What a step with such a member becomes is theirs to decide.
- 221, 222: `source_file` lets the gate on reload tell “the file is still there and is broken” from “the file is gone”. Whether the version goes on counting after a delete and a new apply is theirs to decide; `AuditEvent::WorkflowDeleted` keeps the last version.

## 11. Assumptions

Each is recorded in `docs/open-questions.md` under `## 012-contracts-state`.

- A1. The wrapper’s result file is the `StepResult` document: the run, the step key, the attempt number, the start and end time, how the command ended, and why the wrapper stopped it. It has no measurements. (019 added why the wrapper gave up the log of the attempt.)
- A2. A state file is one JSON document in UTF-8, indented, with `format` first, members in a fixed order and a line feed at the end. It is read strictly, and the format version is checked before the content.
- A3. The types are plain data and check no rule across members; the tasks that write the files keep those rules.
- A4. Three failure reasons are added to the four of the concept: `signal`, `start_failed` and `lost`. An attempt also records the signal, one line of detail and the process.
- A5. A step that had not started when its run was cancelled gets the status `not_run` with the reason `cancelled`. After a failure the reason names the step that failed.
- A6. The status `skipped` is part of the format and nothing in the first version sets it.
- A7. The command, the working directory, the machine and the variables are recorded once per step and describe the latest attempt.
- A8. The start of a process is recorded as text, next to the PID as a number: the value that the platform module gives, kept as a plain string that this crate neither checks nor interprets, and compared only for equality. The process is the one the daemon started.
- A9. A command of a hook or of a notification event is recorded like a step, under a key made of the list and the position, such as `on_failure.0`. Each start within a run is one attempt.
- A10. The “attempt number” of the run context counts runs, not step attempts: 1 for a run that is not a rerun, one more for each rerun in a chain.
- A11. `params` holds the value every parameter had, and `overridden` the names the caller set. Values are plain JSON until the workflow types exist. A number with a fraction may differ in its last binary digit after a write and a read.
- A12. Every run has an interval, so the member is required.
- A13. Who is the daemon itself or a user by the name of the identity; how is the schedule, a manual start or a rerun. The scheduled time is part of the schedule trigger.
- A14. The run state lists the cancel and resume requests with who and when.
- A15. No owner and no lease are stored in the first version.
- A16. A paused state file holds an explicit pause or an explicit resume, with who and when; no file means the default of the space.
- A17. The last scheduled interval file holds the interval and nothing about the run.
- A18. The accepted workflow record also says through what the workflow was accepted and which file it was read from. On a reload the one who accepted is the caller of the reload command, or the daemon for the periodic check. The version is a plain number that starts at 1.
- A19. The audit record has three events: run started, workflow accepted, workflow deleted. A pause, a resume of the schedule, a cancel and a resume of a run are not audit events: the paused state and the run state name who did them.
- A20. Not defined by this task: the “manifest” of a step folder, the format of a log line, a file for the state of notifications, and a record of a scheduled run that was skipped.
