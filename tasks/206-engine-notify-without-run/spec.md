# 206-engine-notify-without-run: specification

Design iteration 1. Crate: `pero-engine`. The task adds one method to the engine: it runs the default `failed` notification of a space for something that is no run.

A statement of another specification is cited with its task number: “200 E4” is the statement E4 of `tasks/200-engine-core/spec.md`, “117 U6” one of `tasks/117-state-probe-files/spec.md`, “202 NR3” one of section 9 of `tasks/202-engine-hooks-notify/spec.md`. The statements of this file have two letters that begin with X, and the test rules begin with TN, so that no number of this file is a number of another.

## 1. Scope

The row of the board:

> Split from 202 by its design, confirmed by 202 design review 1. The default failed notification of a space for something that is no run: one method of `Engine`, in an `impl` block of its own whose store also is a `CommandStore` (117), with `base_environment`; nothing is kept, and there is no gate and no history. Its callers are the gate on reload (222) and the refused built-in definition at the start of the daemon (300; 231, section 7). Its input is section 9 of `tasks/202-engine-hooks-notify/spec.md`: NR1 to NR10 are fixed there; its designer settles the names, the signature, the name of the variable that carries the text, and whether the variables of a run are set to the empty text. It adds to the engine without wider bounds in the existing `impl` blocks and without new required trait methods, so the frozen stand-ins of 200, 201 and 202 stand (200 design review 1, finding 5; the shape was compiled beside the frozen targets in the reviewer's scratch copy). From 202 design review 1 (F13): its design says how every command of the list gets a place of its own from one entropy value. From 203 design review 1 (the line of section 8 of the 203 specification): nothing of this task concerns it; a command without a run has no marker, so no adoption finds one that a daemon left running, and 206 says what becomes of it.

**In scope.**

- The method `Engine::notify_failed`, its input `Notice`, its answer `NoticeReport` and its errors (section 4).
- The function `notice_environment`, which builds the environment of such a command (4.3, 5.5).
- One place of `CommandStore` for every command, with an id of its own (5.4), and its removal on every path (5.8).
- What becomes of a command that a daemon left running (section 6), how the `impl` block reads beside the tasks 203 and 205 (section 7), and what binds the two callers (section 8).

**Out of scope.**

- The callers. When the gate on reload notifies, what its text says and what it reports once only is 222. The call for a refused built-in definition is 300.
- The `recovered` notification, the `notify` block of a workflow, the look into the run history and every notification of a run: 202, merged.
- Keeping the output of such a command, a marker for it, a second notification after a restart: not built (sections 6 and 12).
- A deadline of the engine's own for a wrapper that does not end (section 12).
- Anything of the second or the third wave. The `stalled` event, which the concept places in the second wave (“Notifications”), is not built; the name of the new variable leaves room for it (D5).

## 2. What this design rests on

- **202, section 9.** NR1 to NR10 are the fixed input. The design keeps the names that section proposes (`notify_failed`, `Notice`, `NoticeReport`, `NoticeError`), so the rows of 222 and 300, which already point there, stay true. One statement is read more widely than its letter: NR10 (D4).
- **117.** `pero_state::CommandStore` with `create_command`, `command_result`, `command_log`, `remove_command` and `sweep_commands`; the rules U1 to U7 for a caller; section 9 for a death and a restart; section 10 for `pero prune`. `FileStore` implements the trait.
- **200 and 202, merged.** The start of an attempt (200 A1 to A7), its end (200 E1 to E4), the secrets (200 S1 to S5), the lookup of the working directory (200 W1 to W5), and the four rules for adding to the engine (200, section 8). The functions that this task uses are in the crate already: `base_environment`, `error_line`, `is_reserved`, and inside the crate the helpers that open an attempt and record its end.
- **The merged engine.** `Engine<S, P, L, G = Unlimited, H = NoHistory>` has no bound on the struct. `Engine::new` asks `S: RunStore + WorkflowStore + 'static`, `P: SecretProvider + 'static`, `L: StepLauncher + 'static`; the main `impl` block asks `G: Gate + 'static` and `H: HistoryStore + 'static` in addition.
- **Two tasks in work on their own branches**, not on main and not read by this design: 203 (`Engine::adopt`, three trait methods with default bodies) and 205 (a sixth type parameter `C = NoChecker` with `Engine::with_checker`). Section 7.
- **The frozen acceptance targets** `engine_core`, `engine_retries`, `engine_hooks` and their three `_real` targets. Their stand-in store `RecStore` is a `RunStore` and a `WorkflowStore` and no `CommandStore`.

## 3. Decisions

- **D1. One method, with the names of 202.** `Engine::notify_failed(&self, notice: Notice) -> Result<NoticeReport, NoticeError>`, an `async fn` (202, section 9; the board row: “one method of `Engine`”).
- **D2. What the caller passes.** The space, one line of text, one entropy value, and where it knows them the workflow name and the source root (202 NR1, NR3). It passes no time: the engine reads its own clock when it is about to start a command (117 U1; `CLAUDE.md`, “Clock”: code receives the clock when it is constructed).
- **D3. What it gets back.** One `NoticeCommand` for every command of the list, in its order: the key, and how it ended as a `pero_contracts::state::Attempt`, the value that a run would have written for the same end (202 NR8). So the end of such a command is read with the rules that 200 E3 and E4 give for every other command, and the helpers of the crate are used and not copied. The value is not written anywhere.
- **D4. Two errors of the call.** `UnknownSpace` (202 NR10), and `Gone` for a task that ended without an answer, as `RunError::Gone` is for a run (200 Z5). NR10 calls the unknown space “the one error of the call”. The work runs in a task (202 NR7), and a task that panicked or was dropped with its runtime has no report to give; a report with fewer entries than commands would show a loss as an answer. So NR10 is read as: the one error that an input can cause. Assumption A1.
- **D5. The text arrives as `PERO_MESSAGE`.** The name says what a script does with the value, and it is not tied to the gate: it would serve a later notification without a run, such as the `stalled` event of the second wave for a workflow that did not start (concept, “Notifications”). A notification of a run does not get the variable: the environment of 202 is frozen (202 CV1). Assumption A2, for the person.
- **D6. The variables of a run are absent, not empty.** Three reasons. An empty path is a hazard where an unset one is an error: under `set -u` a script that builds `"$PERO_RUN_DIR/x"` stops, and with the empty text it would work on `/x`. The environment says what the daemon knows (concept, “Environments”: “A step’s environment is built explicitly”), and there is no run: the empty text of `PERO_FAILED_STEP` means a run in which no step failed, which is another thing. And one script can still serve both kinds with one idiom, `${PERO_RUN_ID:-}` or `${PERO_MESSAGE:-}`. `PERO_WORKFLOW` is the exception that 202 NR5 fixed: it is always set, and empty when the caller gave no name. Assumption A3, for the person.
- **D7. The text is made one line and is cut at 4096 bytes.** Control characters become U+FFFD, as in `error_line`, so no line feed and no U+0000 reaches the environment and no text is an error of the call. The cut is there because the text goes into the environment of every command: a text that the system refuses there would make every command of the list fail to start, at the one moment a person is to be told. 4096 bytes are far below what Linux and macOS take for one variable. Assumption A4.
- **D8. Every id of one call is different.** The call counts the ids it makes; the id number n is made from the clock and `entropy + n` (202 design review 1, F13; 117 U1). One id for the whole list would be enough while every place is removed first, and not when a removal failed or when a wrapper was not seen to end: its wrapper could then write its result into the place of the next command (117, section 9). A taken id gives the next one, at most 16 for one command, as `start_run` does for a run (200 R7).
- **D9. The place is the fourth check of a start, and the secrets stay last.** The order of 200 A2 with the place where the output folder is: timeout, reserved name, working directory, place, secrets. So a command that is refused early makes no place, and a secret value is held only between the provider and the launcher (200 Y5).
- **D10. The result is read once and decides; the key and the attempt are compared.** 200 E1 to E4. The store compares only the id (117 CR2), so the engine compares the key and the attempt (117 U4): a result of another command is no usable result.
- **D11. The place is removed on every path, once.** 117 U4 to U6. A removal that fails is one line at `warn`; the answer for the command is not changed by it, because the command ended as it ended.
- **D12. One command at a time, and a failure stops nothing.** 202 NR6; concept, “Notifications”: “Entries are independent: if one fails, the others still run”.
- **D13. The work runs in one task; the engine sets no timer.** 202 NR7, 117 U6. A command is bounded by its own timeout and the grace, which the wrapper enforces (`CLAUDE.md`, design rules: “Every step runs through the wrapper, in its own process group”); the engine awaits and blocks nothing. A caller that must not wait starts the call in a task of its own.
- **D14. Nothing is kept and nothing is asked.** No run, no marker, no state document, no history, no gate, no silencing (202 NR8, NR9). The engine does not read the output of a command: `command_log` is never called (202 NR8: “no log”). Section 12.
- **D15. The daemon log names a failed command with its detail.** 202 NR8 asks for a line at `warn`. 202 CI3 keeps the detail of an attempt out of the log because it is in the state of the run; here nothing is kept, and a caller that did not wait reads no report, so the line is the only trace. A detail holds no secret value (200 S5) and is one line.
- **D16. The bound of the new `impl` block is what the method uses.** `S: CommandStore + 'static`, `P: SecretProvider + 'static`, `L: StepLauncher + 'static`, and nothing for the gate and the history, which it does not touch. An engine exists only through `Engine::new`, whose store is a `RunStore` and a `WorkflowStore`, so the store of every engine that has the method “also is a `CommandStore`”, as the row says, without the block saying the other two again. The block names every type parameter of `Engine`, and the method takes the engine apart with a pattern that names every member: section 7.
- **D17. All new code is in new files.** `crates/pero-engine/src/notice.rs`, and in `lib.rs` one `mod` line, the exports and a paragraph of the crate text. No existing `impl` block, trait, type or error enum is touched: what this task needs beyond `StepStartError` has an enum of its own (`NoticeCommandError`). So no bound gets wider and no trait gets a method (200, section 8, rules 1 and 2), and the branches of 203 and 205 meet this task in `lib.rs` only.
- **D18. A command that a daemon left running is left to its wrapper and to the sweep.** Section 6; 117, section 9 and CA2.
- **D19. The answer types can grow.** `NoticeReport` and `NoticeCommand` are `#[non_exhaustive]` with public members and a `new`, so a later member breaks no frozen test and a stand-in of a caller can still build one (200, section 8, rule 3). `Notice` has private members and is built with `new` and two setters.
- **D20. Two acceptance targets.** `engine_notice` in the test process, and `engine_notice_real` with a real wrapper (section 9).

## 4. Interface

### 4.1 Types of other crates that appear

`pero_contracts::{RunId, SpaceName, WorkflowName}`; `pero_contracts::state::{Attempt, CommandList, FailureReason, StepKey}`; `pero_contracts::workflow::{DEFAULT_GRACE, Hook}`; `pero_config::{SecretProvider, Space, Spaces}` and `pero_config::resolve_workdir`; `pero_state::{CommandError, CommandFiles, CommandStore}`; `pero_wrapper::{StartError, WaitError}`.

### 4.2 The new items

All of them are exported from the root of `pero_engine`.

```rust
/// How many command ids one command of a notice tries.
pub const NOTICE_ID_TRIES: u32 = 16;

/// The largest number of bytes of the text in `PERO_MESSAGE`.
pub const NOTICE_TEXT_MAX: usize = 4096;

/// Something that is no run and that a space is to be told of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice { /* private */ }

impl Notice {
    /// `space` is the space whose default `failed` commands run. `text` says what happened;
    /// the caller makes it, and it holds no secret value. `entropy` is a fresh random value
    /// (`getrandom`), from which the ids of the places are made.
    pub fn new(space: SpaceName, text: impl Into<String>, entropy: u32) -> Notice;

    /// The workflow that the notice is about. Without it `PERO_WORKFLOW` is the empty text.
    /// The last call wins.
    pub fn workflow(self, workflow: WorkflowName) -> Notice;

    /// The source root for a command whose working directory starts with `./`. Without it
    /// such a command does not start. The last call wins.
    pub fn source_root(self, root: impl Into<String>) -> Notice;
}

/// What became of the commands of one notice.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoticeReport {
    /// One entry for every command of the list, in the order of the list.
    pub commands: Vec<NoticeCommand>,
}

impl NoticeReport {
    pub fn new(commands: Vec<NoticeCommand>) -> NoticeReport;
}

/// How one command of a notice ended.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoticeCommand {
    /// `StepKey::Entry { list: CommandList::NotifyFailed, index }`.
    pub key: StepKey,
    /// The one attempt of the command, as a run would have recorded it. It is written nowhere.
    pub attempt: Attempt,
}

impl NoticeCommand {
    pub fn new(key: StepKey, attempt: Attempt) -> NoticeCommand;

    /// Whether the attempt has no reason.
    pub fn succeeded(&self) -> bool;
}

/// The environment of a command of a notice, without its secrets (5.5).
pub fn notice_environment(
    path: &str,
    vars: &BTreeMap<String, String>,
    space: &SpaceName,
    workflow: Option<&WorkflowName>,
    text: &str,
) -> BTreeMap<String, String>;

impl<S, P, L, G, H> Engine<S, P, L, G, H>
where
    S: CommandStore + 'static,
    P: SecretProvider + 'static,
    L: StepLauncher + 'static,
{
    /// Runs the default `failed` commands of a space for something that is no run, one at a
    /// time, and answers when the last of them has ended. Must be called on the local runtime.
    ///
    /// Nothing is kept: no run, no state and no output. A caller that must not wait starts
    /// the call in a task of its own; a call that is dropped after its first poll still runs
    /// every command to its end.
    pub async fn notify_failed(&self, notice: Notice) -> Result<NoticeReport, NoticeError>;
}
```

The bounds are exactly these three. Section 7 says how the first line of the block reads when 205 is merged first.

### 4.3 Errors

```rust
/// Why a notice gave no report.
#[derive(Debug, thiserror::Error)]
pub enum NoticeError {
    /// The configuration has no space of this name. Nothing ran.
    #[error("the space {space} is not known")]
    UnknownSpace { space: SpaceName },
    /// The task of the notice ended without an answer: it panicked, or the runtime was dropped.
    #[error("the task of the notification of the space {space} ended without an answer")]
    Gone { space: SpaceName },
}

/// What can go wrong with one command of a notice beyond what a command of a run knows
/// (`StepStartError`). It is never returned: `error_line` of it is in the `detail` of the
/// attempt.
#[derive(Debug, thiserror::Error)]
pub enum NoticeCommandError {
    /// The store made no place for the command.
    #[error("cannot make the place of the command")]
    Place(#[source] Box<CommandError>),
    /// Every command id that was tried is taken.
    #[error("no free command id after {tried} tries")]
    IdsTaken { tried: u32 },
    /// The result in the place names another command or another attempt.
    #[error("the result is of the command {step}, attempt {attempt}")]
    ForeignResult { step: StepKey, attempt: u32 },
}
```

The enums are not `#[non_exhaustive]` (`CLAUDE.md`, “Errors”). No message holds a secret value. `StepStartError`, `DETAIL_NO_RESULT` and `DETAIL_BAD_RESULT` are used as they are; this task adds no variant to an existing enum.

## 5. Behaviour

*The notice* is the argument of a call. *The list* is `Space::notify_failed()` of its space. *A command* is one entry of the list, a `Hook`; its *key* is `StepKey::Entry { list: CommandList::NotifyFailed, index }` with its position in the list, from 0. *The place* of a command is the folder that `CommandStore::create_command` made for it, and its *id* the `RunId` of that call. `t` is a moment read from the clock of the engine.

### 5.1 The call

- XC1. `notify_failed` looks the space of the notice up in the `Spaces` of the engine. An unknown space is `Err(NoticeError::UnknownSpace { space })` with that name. Nothing else has happened then: no call of the store, of the provider or of the launcher, no task and no line of the log.
- XC2. The list is read once, at the call, through `Space::notify_failed()`. No `notify` block of a workflow is read and the store is not asked for a workflow: a workflow that the store does not know, or knows in another version, changes nothing (202 NR2).
- XC3. An empty list is `Ok` with a report without a command. Nothing else has happened: no call of the store, of the provider or of the launcher, and no line of the log. The folder `commands` is not made.
- XC4. Otherwise the commands run as 5.2 to 5.8 say, and the answer is `Ok(report)`: `report.commands` holds one `NoticeCommand` for every command of the list, in the order of the list, each with the key of its command.
- XC5. `Err(NoticeError::Gone { space })` is the answer when the task of XT1 ended without giving one.
- XC6. The call checks neither the text nor the workflow name nor the source root. The text is made fit by XV1; the source root goes to the lookup unchanged.
- XC7. A future of `notify_failed` that is never polled does nothing.

### 5.2 The list

- XL1. The commands run one at a time, in the order of the list. A command starts only when the command before it has ended and the removal of its place has returned (XR1).
- XL2. Whatever the end of a command was, the next command starts (202 NR6).
- XL3. Every command has one attempt, with the number 1. Nothing is retried.

### 5.3 The start of one command

- XA1. The engine reads the clock: `t`, the `started_at` of the attempt.
- XA2. It makes five checks in this order. The first that fails ends the command with XA6:
  1. The command has a timeout: `hook.timeout` is `Some`. If not, the error is `StepStartError::NoTimeout` with the key. No loaded space has such a command (131 K6, and 142 for the system space), so no acceptance case reaches this; it is there so that no command starts without a timeout (117 U3).
  2. No secret of the command has a reserved name (XS4).
  3. The working directory is found: `pero_config::resolve_workdir(hook.workdir, apps_roots, source_root)` on a blocking thread (`tokio::task::spawn_blocking`), with `Space::apps_roots()` of the space and the source root of the notice, `None` when the caller gave none. A refusal is `StepStartError::Workdir(error)`; a blocking task that did not return is `StepStartError::WorkdirLookup`. The lookup is not repeated.
  4. The place is made (5.4).
  5. The secrets are fetched (5.6).
- XA3. It builds the `StepLaunch`: `run_id` is the id of the place; `step` the key; `attempt` 1; `command` is `hook.run` byte for byte; `workdir` the answer of the lookup, unchanged; `env` as 5.5 and 5.6 say; `timeout` is `Some` of the timeout of the command; `grace` is `DEFAULT_GRACE`; `result_file` and `log_file` are those of the `CommandFiles` of the place; `mask` as XS3 says.
- XA4. It calls `StepLauncher::start(launch)` once. An error is a start failure with `StepStartError::Launch` that holds it (XA6).
- XA5. On success the attempt gets `process` from `StartedAttempt::process()`, which may be absent, and the engine awaits `StartedAttempt::wait`. Then 5.7.
- XA6. A start failure: the attempt is `{ number: 1, started_at: t, ended_at: t, reason: start_failed, detail: error_line(&error) }` and nothing else, where `error` is the `StepStartError` or the `NoticeCommandError` of the step that failed. After a failed check the launcher is not called. A place that was made is removed (XR1).

### 5.4 The place and its id

- XP1. One call counts the ids that it makes, from 0, over all its commands. The id number n is `RunId::new(now, entropy.wrapping_add(n))`, where `now` is the clock read for that id and `entropy` the value of the notice.
- XP2. For a command that passed the first three checks the engine makes the next id and calls `CommandStore::create_command(&id)`.
  - `Ok(files)`: that is the place of the command.
  - `Err(CommandError::IdTaken { .. })`: the next id, and the call again. After `NOTICE_ID_TRIES` ids for one command the error is `NoticeCommandError::IdsTaken { tried: NOTICE_ID_TRIES }`.
  - Any other error: `NoticeCommandError::Place(error)`, at once and without a further id.
- XP3. So no two ids that one call makes are equal, and no command gets the place of an earlier command of its call, also when the removal of that place failed or the wrapper of that command was not seen to end.
- XP4. A command that fails one of the first three checks makes no id and no place. In a call in which every earlier command came to its place with its first id, the command with the index i has the id number i.
- XP5. The paths of a place go into the `StepLaunch` and nowhere else: not into the environment of the command (117 U2). The detail of a failed command may name one, inside the text of an error of the store (XB5).

### 5.5 The environment

- XV1. `notice_environment(path, vars, space, workflow, text)` returns `base_environment(path, vars)` (200 V2: `PATH`, and `PERO_VAR_<KEY>` for every entry of `vars`) and exactly these four variables more:

  | Variable | Value |
  | --- | --- |
  | `PERO_SPACE` | the text of `space` |
  | `PERO_WORKFLOW` | the text of `workflow`, or the empty text for `None` |
  | `PERO_EVENT` | `notify_failed`, the text of `CommandList::NotifyFailed` |
  | `PERO_MESSAGE` | the line of `text` |

  The line of a text is the text with every character for which `char::is_control` holds replaced by U+FFFD. When that has more than `NOTICE_TEXT_MAX` bytes in UTF-8, the value is its longest beginning that ends between two characters and has at most `NOTICE_TEXT_MAX` − 3 bytes, followed by `...`. The empty text gives the empty value.
- XV2. The engine calls it once for a call, with `settings.path`, every entry of `Space::vars()` of the space (the text of the key and the value), the space of the notice, its workflow and its text.
- XV3. `StepLaunch::env` of a command is that map and one variable for every secret of the command (XS2). Nothing else is in it. In particular none of the variables of a run is a key of the map: `PERO_RUN_ID`, `PERO_RUN_DIR`, `PERO_RUN_STATUS`, `PERO_FAILED_STEP`, `PERO_OUTPUT_DIR`, `PERO_INPUTS_DIR`, `PERO_INTERVAL_START`, `PERO_INTERVAL_END`, `PERO_CONTEXT_FILE`, and no `PERO_PARAM_` variable. No variable of the daemon and no path of the place is in it (200 V5).

### 5.6 Secrets

- XS1. For a command without secrets the provider is not called.
- XS2. Otherwise the engine calls `SecretProvider::fetch(space, &hook.secrets)` once, with the space of the notice, as the last check and so after the place is made. Every entry of the answer becomes one variable: the name of the secret, with the value of `SecretValue::expose()`. An error is a start failure with `StepStartError::Secrets(error)`.
- XS3. `StepLaunch::mask` holds the values of the answer, in the order of its keys, and no other value.
- XS4. A command that names a secret for which `is_reserved` holds does not start: `StepStartError::ReservedSecret` with the first such name in the order of the command's list. The provider is not called.
- XS5. A secret value is in `StepLaunch::env` and `StepLaunch::mask` and nowhere else: not in the report, not in a `detail`, not in a line of the log, not in the text of an error and not in a `Debug` text. The engine holds a value only between the answer of the provider and the call of the launcher.
- XS6. The text of the notice is not treated as a secret: it is in the environment of every command and in no mask. That it holds no secret value is the caller's part (202 NR1).

### 5.7 The end of a command

- XE1. A command ends when `StartedAttempt::wait` returns. An error of the wait is logged (XI3) and is otherwise the same as `Ok`: the result decides (200 E1).
- XE2. The engine then calls `CommandStore::command_result(&id)` once. It never calls `command_log`.
- XE3. `Ok(Some(result))` whose `step` is the key of the command and whose `attempt` is 1 is a *usable result*. The attempt is filled as 200 E3 says: `ended_at` is `result.ended_at`; the exit code, the signal and, for `not_started`, the detail come from `result.exit`; the reason is `timeout` when `result.stop` is `timeout`, `stopped` when it is `requested`, and otherwise the reason by the exit; `log_stop` is that of the result.
- XE4. Everything else is *no usable result*, and the command is lost: the attempt gets `ended_at` from the clock at that moment, `reason: lost`, no exit code and no signal. Its `detail` is
  - `DETAIL_NO_RESULT` for `Ok(None)`;
  - `DETAIL_BAD_RESULT` followed by `error_line` of the error for an `Err` of the store;
  - `DETAIL_BAD_RESULT` followed by `error_line` of `NoticeCommandError::ForeignResult { step, attempt }`, with the key and the attempt that the result names, for a result of another key or another attempt.
- XE5. Nothing else follows from an end. In particular a command without a usable result whose wait failed is lost like any other, its place is removed, and the list goes on: nothing here is finished that a wrapper could still write into (202 CU1 is about the finished state of a run; 117, section 9, for a place that is removed under a wrapper).
- XE6. `NoticeCommand::succeeded()` is `true` exactly when `attempt.reason` is `None`.

### 5.8 The removal of a place

- XR1. For every place that a call made, the engine calls `CommandStore::remove_command(&id)` exactly once: after the read of XE2, or after the start failure of the secrets or of the launcher. It calls it on every path.
- XR2. `Ok` with either value: nothing more. `Err`: one line of the log (XI4); the call is not repeated, the attempt and the report are as they were, and the list goes on. The place then stays until the next start of the daemon (117 U5).
- XR3. When `notify_failed` answers `Ok`, the store owns no place of that call, except one whose removal failed.

### 5.9 Nothing is kept

- XN1. For a notice the engine calls no method of `RunStore`, of `WorkflowStore`, of `HistoryStore` and of `Gate`. So there is no run, no marker, no state document, no look into the history and no permit.
- XN2. Of `CommandStore` it calls `create_command`, `command_result` and `remove_command`, and never `command_log` or `sweep_commands`.
- XN3. After a call whose removals succeeded, the data root holds what it held before and the folder `commands`, which holds nothing of this call.
- XN4. The engine remembers nothing of a call. A second call with an equal notice runs the list again (202 NR9).

### 5.10 The task and time

- XT1. At its first poll, after XC1 to XC3, `notify_failed` starts one task with `tokio::task::spawn_local`. That task does everything of 5.2 to 5.8, and `notify_failed` awaits its answer.
- XT2. A future of `notify_failed` that is dropped after that poll changes nothing: every command of the list still runs, and every place is still removed (117 U6).
- XT3. The engine sets no timer and awaits no sleep for a notice, and it calls no `StartedAttempt::stopper` and no `StopFn`. What bounds a command is its timeout and the grace, which the wrapper enforces.
- XT4. Nothing of a notice blocks the thread of the runtime: the lookup runs on a blocking thread, the three store methods are those that do a few small file operations in place (117 CT1), and the start and the wait are awaited.
- XT5. Several calls may be under way at once. Each has its own task and its own count of ids; when two of them make the same id, the second gets `IdTaken` and takes its next one (XP2).
- XT6. When the runtime is dropped, the task is dropped with it; a dropped `StartedAttempt` signals nothing (200 Z6). Section 6 says what is left.

### 5.11 The log of the daemon

- XI1. At `info`, one line for a call whose list is not empty: the space, the workflow when the notice names one, and the number of commands.
- XI2. At `warn`, one line for every command whose attempt has a reason: the space, the workflow when the notice names one, the key, the reason, and the `detail` when the attempt has one.
- XI3. At `warn`, one line for an error of a wait: the space, the key, and `error_line` of the error.
- XI4. At `warn`, one line for a removal that failed: the space, the id of the place, and `error_line` of the error.
- XI5. No line holds the text of a command, a value of a variable, the text of the notice or a secret value. Every text that comes from an error goes through `error_line`.

### 5.12 Discipline of the code

- XD1. The code of this task touches the file system in one way only, the lookup of `pero-config` on its blocking thread. Everything else goes through the store. It creates no folder and no file itself.
- XD2. 200 Y1 holds: no `pero_platform::send_signal`, no `std::process::Command`, no function of `std::env`.
- XD3. Time comes from the clock of the engine.
- XD4. An engine with no notice under way holds nothing more than before this task (200 Y6). What a call holds, the list, the environment and the count of ids, is freed when its task ends.
- XD5. No existing `impl` block, trait, public type, public signature or error enum of the crate changes. `Engine::new` keeps its signature and its bounds.
- XD6. The `impl` block of `notify_failed` names every type parameter of `Engine`, and the method takes the engine apart with a struct pattern that names every member of `Engine` and has no `..` (section 7).

## 6. A command that a daemon left running

This task builds nothing for it. What follows is what the merged parts do, stated here because the board asks 206 to say it.

- XO1. A notice has no marker. `Engine::adopt` of 203 starts from the markers of the active runs, so it never finds such a command, and nothing of the next daemon knows of it.
- XO2. The command goes on, in its own process group, under its wrapper, which enforces the timeout and the grace that the engine gave it. So it ends by itself, at the latest when the timeout and the grace have passed. No command starts without a timeout (XA2).
- XO3. The commands of the list after it never start: the task of the notice ended with the daemon.
- XO4. At the next start the sweep of 117 U8, which 300 calls, removes the place, under the wrapper when it still runs. The wrapper then goes on writing into the log file that it holds open, which has no name any more, and its later attempt to write the result fails; nothing is made at the old path (117, section 9).
- XO5. Nobody reads the result, and the engine sends nothing again: it remembers no notice (XN4). Whether the next daemon tells the same thing once more is the caller's: 222 for a file that is still rejected after the restart. A person can so be told twice of one rejection, once by each daemon process; that is 117 CA2, which is already with the person.
- XO6. `pero prune` does nothing with `commands` and never did (117, section 10 and CA10). This task changes nothing there and opens no task of `pero-ops`.
- XO7. What can stay on disk is bounded: one place for every call that was under way at the stop, because the commands of one call run one at a time, each with a log under the cap of 123, until the next start.

## 7. The shape in the code, and the tasks 203 and 205

On this branch, which is main at `2cc2ba2`:

```rust
impl<S, P, L, G, H> Engine<S, P, L, G, H>
where
    S: CommandStore + 'static,
    P: SecretProvider + 'static,
    L: StepLauncher + 'static,
{
    pub async fn notify_failed(&self, notice: Notice) -> Result<NoticeReport, NoticeError> {
        // Every member is named and there is no `..`: a task that gives the engine one more
        // collaborator does not compile until it has been here, and it then adds the type
        // parameter of that collaborator to this `impl` block.
        let Engine { store, spaces, secrets, launcher, gate: _, history: _, clock, settings } = self;
        /* … */
    }
}
```

The body moves clones of the members that it uses into its task and not the engine itself, so the task needs no bound on `G` and `H`.

- **203 merged first.** The block reads as above. 203 adds a method in another block and three trait methods with default bodies; it adds no type parameter. A stand-in of a test that implements such a trait takes the default bodies.
- **205 merged first.** The block reads `impl<S, P, L, G, H, C> Engine<S, P, L, G, H, C>` with the same three bounds and none on `C`, and the pattern names the member of the checker. The developer of 206 writes it so when main has 205 at the time of the development, or at the update before the publishing.
- **206 merged first, then 205.** The developer of 205 adds `C` to this block and the new member to the pattern.

**Why the pattern.** `Engine` has defaults for its later type parameters, so a block that still reads `impl<S, P, L, G, H> Engine<S, P, L, G, H>` after 205 compiles: it then means the engine with the default checker, and the engine of the daemon, which has another one, has no `notify_failed`. The text of the two branches would not conflict, and no frozen test could name `with_checker`. The pattern turns that into a compile error in the engine crate itself, at the place where the comment says what to do, in whichever order the two are merged. The unit case 33 of `test-cases.md` is the second guard: it calls `notify_failed` on an engine on which every `with_…` method that main has was called.

**What was compiled** (a probe in a scratch copy, `notes.md`): the block with exactly these bounds beside the six frozen engine targets, unchanged; an engine built with `with_gate` and `with_history` calling the method; and a simulated sixth parameter with a member: the five-parameter block then fails with `E0027` at the pattern, with the pattern alone repaired it compiles and an engine with another checker has no such method (`E0599`), and with six parameters everything compiles and the frozen targets pass.

**The frozen stand-ins.** `RecStore` of `engine_core` is no `CommandStore`. An engine over it compiles as before and has no `notify_failed`; nothing asks it for one. The new target uses the `FileStore` of the fixture as the store of its engine (TN4).

## 8. What binds the callers: 222 and 300

- XB1. **The store.** `notify_failed` exists on an engine whose store is a `CommandStore`. In the daemon that is the one `FileStore` (117 U9), the same value that swept at the start (117 U8). A call that comes before that sweep is safe as well: a sweep leaves the places that its value owns (117 CS4).
- XB2. **The notice.** One call for one thing to tell. The text is one line that the caller makes, without a secret value; the engine replaces control characters and cuts at 4096 bytes. The entropy is a fresh `getrandom` value for every call.
- XB3. **Waiting.** The call answers when the last command has ended, which can take the sum of the timeouts and graces of the list. A caller that answers an API call, or that starts the daemon, does not await it there: it starts the call in a task of its own. Dropping the call after its first poll does not stop the commands.
- XB4. **Nothing is remembered.** The engine does not silence and keeps nothing across a restart. That a state that lasts is told once and not at every check is 222's to build, and so is what happens after a restart (XO5).
- XB5. **What a person sees.** The engine logs a command that failed. The caller writes its text and what it wants of the report to the daemon log (202 NR8; 220, section 13, for 222: the rejection goes to the daemon log too). A `detail` may name a path of the data root, so the report goes to the daemon log and into no answer of the API (117 U2).
- XB6. **The answers.** `Err(UnknownSpace)`: nothing ran. `Err(Gone)`: how far the list came is not known. `Ok`: one entry for every command; `succeeded()` tells whether it ended well.
- XB7. **222.** The space is that of the rejected file; `.workflow(name)` when the file gave a name that is a `WorkflowName`; `.source_root(root)` with the root of the rejected file (134, section 10, point 4), so that a `./` working directory of a default command is found in that clone. The `notify` block of the rejected file is never read (XC2).
- XB8. **300.** For a refused built-in definition (231, section 7): the system space, which must be in the `Spaces` of the engine, else the answer is `UnknownSpace`; no source root, so a default command with a `./` working directory does not start; a default command that names a secret does not start either, because the system space has none (231 D18).

**The words for the board**, each one line:

- Row 222: 206 gives `Engine::notify_failed(Notice)` (206 spec, sections 4, 5 and 8): one call for every rejected file, with the space of the file, one line of text without a secret value (the engine cuts it at 4096 bytes and hands it to the commands as `PERO_MESSAGE`), a fresh `getrandom` value as the entropy, the workflow name where the file gave a valid one, and the root of the rejected file as the source root; the call answers only when every default command has ended, so the answer of a reload never awaits it and it runs in a task of its own; the engine keeps nothing, silences nothing and remembers nothing across a restart, so 222 decides what is told once, and writes the rejection and the report to the daemon log and into no answer of the API.
- Row 300: 206: the engine is built over the one `FileStore` of the daemon, which is what gives it `Engine::notify_failed` (206 spec, section 8); for a refused built-in definition (231, section 7) call it once with the system space, one line of text, a fresh `getrandom` value and no source root, in a task of its own so that the start does not wait for the commands, and write the report to the daemon log; the sweep of 117 U8 stays as it is and is what removes the place of a command that a stopped daemon left running; the gate of 222 gets the same engine.
- Row 205, proposed: if 206 is merged first, add the parameter `C`, without a bound, to the `impl` block of `notify_failed` in `crates/pero-engine/src/notice.rs` and the new member to the pattern in it, which does not compile until then, and add `with_checker` to the unit test that calls `notify_failed` on an engine with every collaborator replaced (206 spec, section 7).
- Row 203, proposed: nothing of 206 concerns 203; a command without a run has no marker and is never adopted, and what becomes of one that a daemon left running is section 6 of the 206 spec.

## 9. How it is tested

### 9.1 Two targets

- `tests/acceptance/tests/engine_notice/`: the engine in the test process, with the stand-ins of 200 9.3 for the provider and the launcher, a `ManualClock`, and the `FileStore` of the fixture as the store. The pure function of 4.2 is called directly. It starts no process.
- `tests/acceptance/tests/engine_notice_real/`: the engine in the test process with `pero_acceptance::launcher(&sandbox)`, as `engine_core_real` has it.

Every test is `#[tokio::test(flavor = "local")]`, or a plain `#[test]` for a case that awaits nothing.

### 9.2 The harness

- TN1. 200 H2 and H3 hold: a test of `engine_notice` awaits only through `within` and never calls `poll_until`; a test of `engine_notice_real` awaits a future with `within`.
- TN2. **What the acceptance test author may add under `tests/acceptance/`:** the two folders of 9.1, each with its `main.rs` and the modules that it declares. Nothing else changes: no file of the harness in `src/`, no entry of `Cargo.toml`, no file of another target.
- TN3. The module `support` of `engine_notice` is the frozen file `tests/acceptance/tests/engine_core/support.rs`, taken in unchanged with `#[path]` and with `#[allow(dead_code)]` on that one `mod` line, as `engine_retries` and `engine_hooks` do. The module `support` of `engine_notice_real` is `tests/acceptance/tests/engine_core_real/support.rs`, taken in the same way.
- TN4. What the frozen file lacks is in a module of the new target, built from the public members of `Fixture` (`root`, `files`, `spaces`, `provider`, `launcher`, `clock`, `Fixture::settings()`):
  - **The engine.** `Engine::new` over `fixture.files`, so that its store is a `CommandStore`, with `fixture.provider` and the launcher below. `fixture.store`, the recording store, is not used: it is no `CommandStore`. So the list of events of the fixture holds the launches (`start K`) and the calls of the provider (`fetch`), and no write; what a case says of the disk it reads from the disk.
  - **The launcher.** A stand-in around `fixture.launcher`: its `start` passes the launch on, so that the frozen launcher records `start K` and refuses by name, and its `wait` ends when the test says so, for the id of the command, with `Ok` or with `Err(WaitError::Wait { .. })`, whose members are public. The frozen launcher cannot end a wait outside its one run (202 design review 1, F2). For a command that is no run it records that the store held no state and that no output folder was there; the probe of this design ran that path.
  - **A recording history** for case 4: `HistoryStore::list_runs` passes on to the `FileStore` and counts its calls.
- TN5. “The command `K` ends with E at T0 + s s” means: the test writes the result `{ format, run_id: the id of the launch, step: K, attempt: 1, started_at, ended_at: T0 + s s, exit: E }` to `result_file` of the `StepLaunch` of `K`, as the wrapper would, with one rename; sets the clock to T0 + s s; and ends the wait of `K` with `Ok`. Before a test ends a command it has awaited its launch.
- TN6. No test waits for real time, and where a case says that something does not happen, the test waits for the last event that the case expects, gives the runtime 32 turns and compares (201 TH6).
- TN7. Every secret value of a test is made up and holds the text `not-real`. No case depends on a permission that root ignores.
- TN8. 200 Q1 to Q7 hold for `engine_notice_real`. Every command of a case ends by itself at once; no command sleeps, and the product sends no signal. A command shows what it saw by writing a file into its working directory, because the log of its place is gone when the call answers. The two cases assert no time.
- TN9. A tree with unfinished code of this crate runs `cargo test -p pero-engine --lib` and `cargo test -p pero-acceptance --test engine_notice` only (200 Q6).
- TN10. No case names anything of 203 or 205: no `adopt`, no `with_checker`. An engine of a case is built with `Engine::new`, and in case 4 with `with_gate` and `with_history` after it.
- TN11. A test never matches an error enum of the engine exhaustively (200, 4.6).

### 9.3 Unit tests

The developer's tests in `pero-engine` cover what the acceptance tests cannot reach from outside: `NoTimeout`, which no loaded space gives; that the result is read once and the place removed once, and that `command_log` and `sweep_commands` are never called, with a recording `CommandStore`; a removal that fails; an error of `create_command` that is not `IdTaken`; `Gone`; the lines of 5.11; and the engine with every collaborator replaced (section 7). A unit test that pins an order which no statement gives says so in a comment.

## 10. Files and dependencies

The task owns `crates/pero-engine`. It may touch:

- `crates/pero-engine/src/notice.rs`, new: everything of section 4.
- `crates/pero-engine/src/lib.rs`: the line `mod notice;`, the exports of 4.2 and 4.3, and the text at the head of the crate, which today says that the engine touches the file system in two places and names what the crate does not do yet.
- `crates/pero-engine/src/tests/`: a new module for the unit tests with its line in `mod.rs`, and stand-ins of its own. `support.rs` there may get additions.

It changes no other file of the crate (XD5) and no other crate. The helpers that it uses, `open`, `record_result`, `record_lost`, `record_start_failure` and `one_line`, are visible inside the crate already.

**No dependency is added.** `crates/pero-engine/Cargo.toml` and `Cargo.lock` stay as main has them: `pero-state`, `pero-config`, `pero-wrapper`, `log`, `thiserror` and `tokio` with `rt` are there.

Under `tests/acceptance/` the acceptance test author adds exactly what TN2 lists.

## 11. Size, split, and for the board

**Size.** About 300 lines of product code in one new file, 350 of unit tests and 900 of acceptance tests. It is one pull request.

### Split

None.

**For the board.** The four lines of section 8. The row of 206 itself needs no change.

## 12. Known limits

- **The output of a command is read by nobody.** The engine does not call `command_log` (202 NR8). Of a default command that fails for a rejected file, the daemon log has the reason and the detail, such as an exit code, and not what the command printed. With a run the log of a notification is kept in the run folder. Reading the last line of a failed command would be one call on a blocking thread and one more member of `NoticeCommand`. Assumption A5, for the person.
- **A wrapper that never ends holds its task and its place** until the daemon stops. The engine has no deadline of its own (XT3); the same is true of a hook of a run (202 CD2), and nothing in the first version watches a wrapper.
- **A command that is cut off by a stop of the daemon is not repeated**, and a rejection can be told twice across a restart (XO5).
- **The text is cut at 4096 bytes** (D7). What was cut is in the daemon log, where the caller writes it.
- **A script under `set -u` that was written for the notification of a run** and reads `$PERO_RUN_ID` without a default stops when it meets a notice (D6). The failure is in the daemon log (XI2).
- **Two calls that make the same id** cost the second one try (XT5). An id that a wrapper of an earlier daemon still uses is the accepted limit of 117, section 9.

## 13. Assumptions

They are in `docs/open-questions.md` under the heading of this task, with the choices.

- A1. `NoticeError::Gone` is a second error of the call, beside the one that 202 NR10 names (D4).
- A2, for the person. The text arrives as `PERO_MESSAGE`, and only in a notification without a run (D5).
- A3, for the person. The variables of a run are absent from the environment of such a command, and `PERO_WORKFLOW` is empty when there is no workflow (D6).
- A4, for the person. The text is made one line and cut at 4096 bytes (D7).
- A5, for the person. Nobody reads what such a command printed (D14, section 12).
- A6, for the person. A command that a stopped daemon left running ends under its own timeout, its result is read by nobody, and the engine does not send again (section 6). It repeats 117 CA2 for the part of the engine.
- A7. Every id of one call is different: the clock and `entropy + n`, with at most 16 ids for one command (D8).
- A8. The place is made after the working directory is found and before the secrets are fetched (D9).
- A9. A result in the place that names another command or another attempt is no usable result (D10).
- A10. The daemon log names a failed command with its detail (D15).
- A11. The bound of the new `impl` block is `CommandStore` alone for the store, and the block has no bound for the gate and the history (D16).
- A12. The engine has no deadline of its own for a wrapper that does not end (D13).

## 14. Verified and not verified

**Verified by a probe** in a scratch copy of the tree (`notes.md` has the commands), on macOS:

- V1. The `impl` block of section 7 type-checks in `pero-engine`, and `cargo clippy -p pero-engine -- -D warnings` passes with a prototype of the whole method behind it.
- V2. Beside it the six frozen engine targets compile unchanged, and the three that start no process pass: `engine_core` 72, `engine_retries` 27, `engine_hooks` 64.
- V3. A new target with the frozen `support` file taken in by `#[path]`, the `FileStore` of the fixture as the store and a launcher around the frozen one compiles and ran 20 tests against the prototype. They showed: the frozen launcher records a launch for an id that is no run; two commands get the ids number 0 and 1 and each its own place; the environment is the map of XV1; the place of a command is gone before the next one starts; a call that is dropped after its first launch still runs the rest and removes the places; a taken id gives the next one; a wait that fails without a result gives a lost command and the list goes on; an unknown space and an empty list touch nothing; after a call the data root holds the empty folder `commands` and nothing else that is new.
- V3a. Those tests carry the expectations of the cases 1 to 4, 7, 10, 12 to 23, 25 and 26 of `test-cases.md` and parts of the cases 5, 9 and 11, with the space files of that document as the loaders of main read them. In particular they showed what rests on other crates: a regular file at `commands` and a result that is no JSON or names another id are errors of the store with the texts that the cases expect; the configuration takes a default command whose secrets have reserved names; the recording gate and a workflow with a `notify` block of its own change nothing; sixteen taken ids give the id with the entropy 23; two calls at once get the ids number 0 and 1.
- V4. The three orders of section 7 for a sixth type parameter, with the two compile errors named there.

**Not verified.**

- N1. The probe tests were written for the probe, against a prototype and not the product: they are shorter than the cases, and the cases 6, 8 and 24, the rows a to c and g of case 9, the second form of the cases 3 and 11 and the recording history of case 4 were not run at all.
- N2. Nothing ran with a real wrapper: the cases 27 and 28 rest on 117 (its cases 44 and 45 run a wrapper in a place) and on the specifications of the wrapper. The three frozen `_real` targets were compiled beside the prototype and not run (200 Q6).
- N3. Nothing ran on Linux.
- N4. The branches of 203 and 205 were not read. Section 7 rests on what the main session said of them: three trait methods with default bodies and `Engine::adopt` for 203, a sixth type parameter `C = NoChecker` with `Engine::with_checker` for 205.
- N5. The unit cases and the texts of the log lines were not built.
