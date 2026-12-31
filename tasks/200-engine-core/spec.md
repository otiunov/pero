# 200-engine-core: the run engine executes one run

Design iteration 2. Crate: `pero-engine`.

Iteration 2 closes design review 1; `notes.md` says how each of its fourteen findings was closed. Section 4 is as in iteration 1 with one addition, the variant `StepStartError::NoTimeout`. The task depends on `032-contracts-run-source-root` from step 2a on (section 11.2).

The board line: “Run engine. Executes one run: step order from dependencies, steps through the wrapper, the explicit environment with parameters, variables, secrets and the context file, working directory resolution, state transitions, "not run" after a failure, cancel.”

This task is the head of the chain 200 → 201 → 202 → 203 → 210 to 212 → 303, 304 → 300. What it freezes is the interface of `pero-engine` and the documents that one run writes. Section 8 says where each later task adds to it.

T0 in this document is `2026-12-25T03:00:00.000Z`, the value of `pero_acceptance::t0()`.

## 1. Scope

**Split.** Cancel leaves this task and becomes `204-engine-cancel` (section 11.1), which the board has taken as a row. Everything else of the board line stays. Section 7 fixes what cancel does, as decisions that bind 204, so that the question is answered here and built there.

In scope:

- The public interface of `pero-engine`: the engine value, how a run is started and how its end is observed, the two seams that the caller fills (the launcher of the wrapper and the gate of the limits), the functions that build the environment of a step, and the error types.
- The creation of a run from the accepted copy of a workflow: the check of the copy, the parameters, the run id, the run state, the run context and the first state of every step.
- The life of one run: steps in the order that the dependencies allow, steps without a dependency between them at the same time, the start and the end of one attempt of a step, “not run” after a failure, a lost attempt with the status “needs attention”, and the finished states `success` and `failed`.
- The start of an attempt: the working directory, the output folder, the secrets, the environment, and the hand-over to the wrapper with the log file and the values to mask.
- The rule of 024: the engine copies `StepResult::log_stop` into the attempt.
- What the engine does when a state write fails, when the wrapper cannot be started, and when a result is missing or cannot be read.

Out of scope, each with the task that owns it:

- Cancel of a run: `204-engine-cancel` (section 11.1).
- Retries, the delay and the multiplier, the result check, the reason `check_failed`: 201. Until then a step has one attempt, whatever its `retries` say.
- Hooks and notifications: 202. The engine of this task starts no hook command and no notification command.
- Rerun from a step, reuse of outputs, `safe_to_restart`, resume, lost steps found after a restart, the adoption of a run that an earlier daemon started: 203 and 212.
- The global limit, the pools and the parallel runs of one workflow: 211, through the gate of section 4.3. This task ships the gate that admits everything.
- The daemon's run commands and their answers: 303 and 304. The assembly: 300. This task changes nothing in `crates/pero`; the stub engine there stays until 300.
- Any change of a contract type. The member that holds the source root of a run is the task `032-contracts-run-source-root`; this design is written against it, as iteration 1 was written against 024, and section 11.2 says what it needs of it.

## 2. Decisions

| # | Decision | Follows from |
| --- | --- | --- |
| D1 | The engine is one value, generic over the store, the secrets provider, the launcher and the gate. It holds them as `Rc`, is cloned freely, and keeps no global state. Every run is one task started with `tokio::task::spawn_local`. | `CLAUDE.md`, “Async runtime”, “Interfaces that wait”, “Clock” |
| D2 | The launcher of the wrapper is a trait of this crate, `StepLauncher`, implemented here for `pero_wrapper::Launcher`. A test gives a stand-in. | `pero_wrapper::StepStart` has no getters, so a stand-in could not read what the engine hands over; `CLAUDE.md`, “Tests and time” |
| D3 | A run starts from the accepted copy in the store and never from the space folder. The engine checks the bytes of the copy with `pero_workflow::check_bytes` at every start and takes the workflow of that check. A copy that does not pass is a typed error. | `CLAUDE.md`, design rule on accepted copies; 101 design review 1, finding 6 |
| D4 | The run id is built from the clock at the moment of `create_run`, with the entropy that the caller passes. An id that is taken is tried again with the next entropy, at most `RUN_ID_TRIES` times. | `CLAUDE.md`, “Randomness”; 113 design review 2 (a run id comes from the clock at `create_run`); 110 `CreateRunError::IdTaken` |
| D5 | The daemon is the one writer of the run state and of the step states, through the store. The wrapper is the one writer of the result and of the log. The engine writes the step state with the open attempt before it calls the launcher. | `CLAUDE.md`, design rule on one writer; 110 section 12; 112 N10 |
| D6 | An attempt ends when its wrapper process has ended. The engine then reads the result once. A result that reads decides the state; no result, or one that does not read, makes the attempt lost. The exit status of the wrapper process itself decides nothing. | Concept, “Restart and recovery” (a result file exists: the step finished; no file and the process is dead: the step is lost); 120 section 10 |
| D7 | The engine records the reason of every failed attempt, because the contract reads an ended attempt without a reason as a success. 201 adds `check_failed` and the retry decision. | 012 `Attempt::reason`; concept, “State files” |
| D8 | After a failed step, every step that needs it, directly or through other steps, and has not started becomes `not_run` with the failed step as the reason. Steps that do not depend on it go on, and running attempts are not stopped. | Concept, “State files” (“Not run means an earlier step failed, and the reason is recorded”). Assumption A8 |
| D9 | A lost attempt makes its step `lost` and the run `needs_attention` at once. The engine then starts nothing more for the run, records the attempts that still run, and stops driving the run. | Concept, “State files” (needs attention), “Restart and recovery”. Assumption A9 |
| D10 | The environment of a step is built from nothing: `PATH` from the settings, the `PERO_` variables, the space variables and the secrets of the step. The engine reads no environment variable of its own process. | Concept, “Steps” (“A step's environment is built explicitly”); `CLAUDE.md`, design rule on steps |
| D11 | The variables of the space are taken once, when the run is created, into the run context; every step of the run gets them from there. | 012 `RunContext::vars` (“as the run started”). Assumption A4 |
| D12 | A secret reaches a step as an environment variable with the name of the secret. A secret named `PATH` or starting with `PERO_` cannot be passed: the step does not start. | Concept, “Secrets”; 132 D13 and A13; 220 section 10. Assumption A2 |
| D13 | `PERO_INPUTS_DIR` is the folder that holds one folder per step of the run; the output of the step `x` is `$PERO_INPUTS_DIR/x/output`. | Concept, “Parameters, context and variables” (“Folder with the results of earlier steps”); 110 section 12. Assumption A1 |
| D14 | The engine creates the output folder of a step, not the store. | 110 G5 and section 12; 110 design review 1, finding 11 |
| D15 | The working directory is looked up at every start of an attempt, on a blocking thread, with `pero_config::resolve_workdir`. A refusal is a start failure of that attempt. The engine never repeats a lookup. | `CLAUDE.md`, design rule on steps; 134 section 10; 137 (the lookup blocks its thread; a refusal after two attempts is left to the step's retries); 220 section 10 |
| D16 | A run keeps the source root that its workflow record had when the run was created, for all its steps. The engine writes it into the document of the run that 032 gives the member to, and reads it from that document; the run task has no copy of its own. | 016 design review 2, finding 4; design review 1, finding 2. Assumption A7 |
| D17 | The engine sets no timer of its own. It passes the timeout and the grace of a step to the wrapper, which enforces them. | Concept, “Steps” (timeouts, stopping); 120 |
| D18 | Limits are a seam: a `Gate` admits a run and each attempt. This task ships `Unlimited`. | Concept, “Resources and concurrency”; build plan, row “Scheduler”; board row 211 |
| D19 | A state write that fails is treated as a crash of the run task at that point: nothing more is started, running attempts are still recorded if the store lets them, no finished state is written, and the caller gets the first error. | `CLAUDE.md`, “Errors”; 110 K1 to K5. Assumption A10 |
| D20 | Errors are typed, with the cause boxed: an error value of this crate is at most 128 bytes. | `CLAUDE.md`, “Errors”; the lint `clippy::result_large_err`, which the prototype hit (section 15) |
| D21 | Texts go into state files as they are. Every text that the engine builds from an error, for `Attempt::detail` and for the log of the daemon, is one line in which each control character is replaced by U+FFFD. | 221 design review 1, finding 5; 101 design review 1, finding 9; 012 `Attempt::detail` (“One line”) |
| D22 | `Attempt::log_stop` is copied from the result in the write that records the end of the attempt, and it decides nothing. | 024, sections 4 and 13, E1 to E6 |
| D23 | A step whose settings give no timeout does not start. A workflow that passed R3 always gives one; the check keeps the concept's “required” true whatever workflow value the engine is handed. | Concept, “Steps” (the timeout is required); 101 W5; design review 1, finding 14 |
| D24 | The seam for a run that must be skipped is R9: the caller decides before `start_run`, and binds what it reserved to the run before the gate is asked. `Gate` gets no method that refuses. | 013, row `run_start` and B6; design review 1, finding 6 |
| D25 | The window of K1 is not closed by a launcher in two phases. It is made safe by a rule for the daemon that finds such an attempt (section 6, RC1). | Design review 1, finding 3; the ruling of the main session |

## 3. The parts

```
 caller (304, 210; a test)            pero-engine                        other crates
 ───────────────────────────          ─────────────────────────────      ─────────────────────────────
 Engine::start_run(RunStart) ───────▶ check the copy, parameters   ───▶  WorkflowStore::accepted_workflow
                                      run id, documents            ───▶  RunStore::create_run
 StartedRun ◀───────────────────────  spawn_local(run task)
                                        Gate::run                  ───▶  211 (Unlimited here)
                                        per ready step:
                                          Gate::step
                                          resolve_workdir          ───▶  pero-config, on a blocking thread
                                          SecretProvider::fetch    ───▶  pero-config
                                          write_step_state         ───▶  pero-state
                                          StepLauncher::start      ───▶  pero-wrapper ──▶ sh -c <run>
                                          StartedAttempt::wait
                                          RunStore::step_result    ◀───  the wrapper wrote it
                                          write_step_state
 StartedRun::end() ◀────────────────    write_run_state (finished)
```

## 4. Interface

Everything below is exported from the root of the crate; the crate has no public module. `Debug` is derived unless the text says otherwise. Documentation comments carry the meaning of an item; the developer keeps them.

### 4.1 Types of other crates that appear

`pero_contracts::{Duration, Interval, RunId, SharedClock, SpaceName, Timestamp, WorkflowName}`, `pero_contracts::api::{RunRef, RunSummary}`, `pero_contracts::state::{Actor, ProcessRef, RunContext, RunStatus, StepKey}`, `pero_contracts::workflow::{ParamName, ParamValue, ParamValueError, PoolName, SecretName, Workflow}`, `pero_config::{SecretProvider, SecretsError, Spaces, WorkdirError}`, `pero_state::{CreateRunError, ReadWorkflowError, RunFiles, RunStore, StepFiles, WorkflowStore, WriteStateError}`, `pero_workflow::FileError`, `pero_wrapper::{StartError, StopError, StopRequest, WaitError}`.

### 4.2 The launcher seam

```rust
/// One attempt of one command of a run, as the engine hands it to the launcher.
/// `Debug` shows `run_id`, `step`, `attempt`, `workdir`, the names of `env` and the number
/// of values in `mask`. It shows no value of `env`, no value of `mask` and not `command`.
#[non_exhaustive]
#[derive(Clone)]
pub struct StepLaunch {
    pub run_id: RunId,
    pub step: StepKey,
    /// `Attempt::number`.
    pub attempt: u32,
    /// The text for `sh -c`.
    pub command: String,
    /// The resolved working directory, an absolute path.
    pub workdir: String,
    /// The whole environment of the command, the secrets of the step included.
    pub env: BTreeMap<String, String>,
    pub timeout: Option<Duration>,
    pub grace: Duration,
    /// Where the wrapper writes the step result: `AttemptFiles::result_file`.
    pub result_file: String,
    /// Where the wrapper writes the log: `AttemptFiles::log_file`.
    pub log_file: String,
    /// The values that the wrapper masks in the log: the secret values of this attempt.
    pub mask: Vec<String>,
}

/// Asks the wrapper of one started attempt to stop its command. Nothing in this task calls it.
pub type StopFn = Box<dyn Fn() -> Result<StopRequest, StopError>>;

/// Starts attempts.
pub trait StepLauncher {
    type Started: StartedAttempt;
    /// Starts the wrapper for one attempt. Returns when the wrapper process has the attempt.
    async fn start(&self, launch: StepLaunch) -> Result<Self::Started, StartError>;
}

/// A started attempt.
pub trait StartedAttempt {
    /// The wrapper process, for `Attempt::process`.
    fn process(&self) -> Option<&ProcessRef>;
    /// A handle that asks the wrapper to stop the command.
    fn stopper(&self) -> StopFn;
    /// Completes when the wrapper process has ended.
    async fn wait(self) -> Result<std::process::ExitStatus, WaitError>;
}

impl StepLauncher for pero_wrapper::Launcher { type Started = pero_wrapper::StartedStep; /* … */ }
impl StartedAttempt for pero_wrapper::StartedStep { /* … */ }
```

- P1. `<pero_wrapper::Launcher as StepLauncher>::start(launch)` calls `pero_wrapper::Launcher::start` with `StepStart::new(run_id, step, attempt, command, workdir, result_file).env(env).grace(grace).log_file(log_file).mask(mask)`, and with `.timeout(t)` when `timeout` is `Some(t)`. It never calls `log_cap` (123). The engine of this task hands over no `StepLaunch` whose `timeout` is `None`: a step without a timeout does not start (A2, D23). The member stays an `Option`, as the interface was reviewed.
- P2. The implementation for `StartedStep` forwards `process` and `wait`, and its `stopper()` returns a closure that calls `request_stop` of `StartedStep::stopper()`.
- P3. `StepLaunch` is `#[non_exhaustive]`, so a later task can add a member without breaking a stand-in. Code outside the crate reads its members and cannot build one.

### 4.3 The gate seam

```rust
/// Admits runs and attempts: the place of the limits and pools.
pub trait Gate {
    /// Held from the admission of a run until its run task ends.
    type RunPermit: 'static;
    /// Held from the admission of an attempt until its end is recorded.
    type StepPermit: 'static;
    /// Completes when the run may leave the status `queued`.
    async fn run(&self, run: &RunRef, workflow: &Workflow) -> Self::RunPermit;
    /// Completes when an attempt of this command may start. `pool` is the pool of a step.
    async fn step(&self, run: &RunRef, step: &StepKey, pool: Option<&PoolName>) -> Self::StepPermit;
}

/// The gate that admits everything at once. Both permits are `()`.
#[derive(Debug, Clone, Copy, Default)]
pub struct Unlimited;
impl Gate for Unlimited { type RunPermit = (); type StepPermit = (); /* … */ }
```

A future of a gate must hold nothing when it is dropped before it completes: the engine drops requests (G5).

### 4.4 The engine

```rust
/// What the engine needs of the machine.
#[derive(Debug, Clone)]
pub struct EngineSettings { /* private */ }
impl EngineSettings {
    /// `path` is the `PATH` of every step (`pero_config::Config::path()`), `machine` the host name.
    pub fn new(path: impl Into<String>, machine: impl Into<String>) -> EngineSettings;
}

/// The start of one run.
#[derive(Debug, Clone)]
pub struct RunStart { /* private */ }
impl RunStart {
    /// A run that a caller starts: `Trigger::Manual`.
    pub fn manual(space: SpaceName, workflow: WorkflowName, started_by: Actor, interval: Interval, entropy: u32) -> RunStart;
    /// A run of the schedule: `Trigger::Schedule { scheduled_for }`, started by `Actor::Daemon`.
    pub fn scheduled(space: SpaceName, workflow: WorkflowName, scheduled_for: Timestamp, interval: Interval, entropy: u32) -> RunStart;
    /// The parameter values that the caller gave. The last call wins.
    pub fn params(self, params: BTreeMap<ParamName, ParamValue>) -> RunStart;
}

/// A run that the engine created and drives. Dropping it changes nothing: the run goes on.
#[derive(Debug)]
pub struct StartedRun { /* private */ }
impl StartedRun {
    /// The run as it was created: status `queued`.
    pub fn summary(&self) -> &RunSummary;
    /// `summary().run_ref()`.
    pub fn run_ref(&self) -> RunRef;
    /// Completes when the engine has stopped driving the run, with the status it left.
    pub async fn end(self) -> Result<RunStatus, RunError>;
}

/// The run engine. A clone is the same engine.
pub struct Engine<S, P, L, G = Unlimited> { /* private */ }
impl<S, P, L, G> Clone for Engine<S, P, L, G> { /* … */ }

impl<S, P, L> Engine<S, P, L, Unlimited>
where S: RunStore + WorkflowStore + 'static, P: SecretProvider + 'static, L: StepLauncher + 'static
{
    pub fn new(store: Rc<S>, spaces: Rc<Spaces>, secrets: Rc<P>, launcher: Rc<L>,
               clock: SharedClock, settings: EngineSettings) -> Engine<S, P, L, Unlimited>;
}

impl<S, P, L, G> Engine<S, P, L, G>
where S: RunStore + WorkflowStore + 'static, P: SecretProvider + 'static, L: StepLauncher + 'static, G: Gate + 'static
{
    /// The same engine with another gate.
    pub fn with_gate<G2: Gate + 'static>(self, gate: Rc<G2>) -> Engine<S, P, L, G2>;
    /// Creates a run and starts driving it. Must be called on the local runtime.
    pub async fn start_run(&self, start: RunStart) -> Result<StartedRun, StartRunError>;
}

/// How many run ids `start_run` tries.
pub const RUN_ID_TRIES: u32 = 16;
```

### 4.5 The environment

```rust
/// The part of the environment of a command that needs no run: `PATH`, and `PERO_VAR_<KEY>`
/// for every entry of `vars`.
pub fn base_environment(path: &str, vars: &BTreeMap<String, String>) -> BTreeMap<String, String>;

/// The environment of a command of a run, without its secrets: `base_environment` with the
/// variables of the context, and the variables of the run (V1).
pub fn step_environment(path: &str, context: &RunContext, run: &RunFiles, step: &StepFiles) -> BTreeMap<String, String>;

/// The text of a parameter value in `PERO_PARAM_<NAME>`: a JSON string as it is, without
/// quotes; every other value as its compact JSON text.
pub fn param_text(value: &serde_json::Value) -> String;

/// Whether a secret of this name would take the place of a variable that Pero sets:
/// the name is `PATH` or starts with `PERO_`.
pub fn is_reserved(name: &str) -> bool;

/// An error and its causes in one line: the `Display` texts from the outermost to the
/// innermost, joined with `": "`, with every character for which `char::is_control` holds
/// replaced by U+FFFD.
pub fn error_line(error: &(dyn std::error::Error + 'static)) -> String;
```

### 4.6 Errors

```rust
/// Why a run was not started.
#[derive(Debug, thiserror::Error)]
pub enum StartRunError {
    #[error("the space {space} is not known")]
    UnknownSpace { space: SpaceName },
    #[error("the workflow {workflow} has no accepted version in the space {space}")]
    NoWorkflow { space: SpaceName, workflow: WorkflowName },
    #[error("cannot read the accepted workflow {workflow} of the space {space}")]
    ReadWorkflow { space: SpaceName, workflow: WorkflowName, #[source] source: Box<ReadWorkflowError> },
    #[error("the accepted copy of the workflow {workflow} of the space {space}, version {version}, is not valid")]
    Workflow { space: SpaceName, workflow: WorkflowName, version: u32, #[source] source: Box<FileError> },
    #[error("the workflow {workflow} has no parameter {name}")]
    UnknownParam { workflow: WorkflowName, name: ParamName },
    #[error("the value of the parameter {name} of the workflow {workflow} is refused")]
    ParamValue { workflow: WorkflowName, name: ParamName, #[source] source: Box<ParamValueError> },
    #[error("the value of the parameter {name} of the workflow {workflow} holds a NUL character")]
    ParamNul { workflow: WorkflowName, name: ParamName },
    #[error("cannot create a run of the workflow {workflow} of the space {space}")]
    Create { space: SpaceName, workflow: WorkflowName, #[source] source: Box<CreateRunError> },
    #[error("no free run id for the workflow {workflow} of the space {space} after {tried} tries")]
    IdsTaken { space: SpaceName, workflow: WorkflowName, tried: u32 },
}

/// Why the engine stopped driving a run before it had a finished status.
#[derive(Debug, thiserror::Error)]
pub enum RunError {
    #[error("cannot write the state of the run {}", .run.run_id)]
    WriteRunState { run: RunRef, #[source] source: Box<WriteStateError> },
    #[error("cannot write the state of the step {step} of the run {}", .run.run_id)]
    WriteStepState { run: RunRef, step: StepKey, #[source] source: Box<WriteStateError> },
    #[error("the run {} has a step that waits and nothing that could start it", .run.run_id)]
    Stuck { run: RunRef },
    #[error("the task of the run {} ended without an answer", .run.run_id)]
    Gone { run: RunRef },
}

/// Why an attempt could not be started. `error_line` of it is the `detail` of the attempt.
#[derive(Debug, thiserror::Error)]
pub enum StepStartError {
    #[error("the step {step} has no timeout")]
    NoTimeout { step: StepKey },
    #[error("the secret {name} has a reserved name and cannot be passed to a step")]
    ReservedSecret { name: SecretName },
    #[error("cannot find the working directory")]
    Workdir(#[source] Box<WorkdirError>),
    #[error("the lookup of the working directory did not finish")]
    WorkdirLookup,
    #[error("cannot create the output folder {path}")]
    OutputDir { path: String, #[source] source: std::io::Error },
    #[error("cannot fetch the secrets")]
    Secrets(#[source] Box<SecretsError>),
    #[error("cannot start the wrapper")]
    Launch(#[source] Box<StartError>),
}
```

No message holds a secret value. `ParamValueError` names the refused value of a parameter; a parameter value is not a secret (it is in the context file).

`StepStartError::NoTimeout` is the one item that iteration 2 adds to this section (design review 1, finding 14). A later task may add a variant to any of the three enums (section 8, rule 4), so a frozen test never matches one of them exhaustively: it uses `matches!` or `let … else`.

Two fixed texts of `Attempt::detail`:

```rust
/// The detail of an attempt whose wrapper ended and left no result.
pub const DETAIL_NO_RESULT: &str = "the process is gone and left no result";
/// The beginning of the detail of an attempt whose result cannot be read; the line of the
/// error follows.
pub const DETAIL_BAD_RESULT: &str = "the step result cannot be used: ";
```

## 5. Behaviour

“The engine writes X” means one call of `RunStore::write_run_state` or `RunStore::write_step_state` with the whole document. Every document gets its member `format` from the constant of its type (012).

### 5.1 Starting a run

`start_run(start)` does this, in this order, and returns at the first failure:

- R1. It looks the space up in its `Spaces`. An unknown space is `StartRunError::UnknownSpace`.
- R2. It reads `WorkflowStore::accepted_workflow(space, workflow)`. `Ok(None)` is `NoWorkflow`; an error is `ReadWorkflow` with that error.
- R3. It checks the bytes of the copy with `pero_workflow::check_bytes`. A failure is `Workflow` with the version of the record and the error of the check. The `Workflow` value of this check is the workflow of the run, and it has the guarantees W1 to W7 of 101. The bytes that were checked are the bytes of `NewRun::workflow`, and the hash of the check is `RunContext::workflow_hash`.
- R4. It checks the parameters. Every name that the caller gave and the workflow does not declare is an error: `UnknownParam` with the first such name in the order of the map. Then, for every declared parameter in the order of the names, a value that the caller gave must pass `ParamDef::check_value`, else `ParamValue` with that error; and a text value must not hold the character U+0000, else `ParamNul`.
- R5. It builds the run context: `run_id`, `space` and `workflow` of the run; `workflow_version` from the record; `workflow_hash` as R3 says; `trigger`, `started_by` and `interval` from the `RunStart`; `started_at` as R7 says; `run_attempt` 1; `params` with one entry for every declared parameter, which is the JSON value of the given value or of the default; `overridden` with the names that the caller gave; `vars` with every entry of `Space::vars()` of the space. It sets the member `source_root` of 032, in the document that 032 gives it to (the run context or the run state of R6), to `record.source_root` of the copy that R2 read: `Some(text)` with the text unchanged, `None` for a record without a source root (R11).
- R6. It builds the run state: status `queued`, `started_at` as R7 says, no `ended_at`, no request. It builds one step state for every step of the workflow, in the order of the file: `StepKey::Step(id)`, status `waiting`, no attempt, nothing else. It builds none for a hook or a notification command.
- R7. It reads the clock, builds the id `RunId::new(now, entropy)` and calls `RunStore::create_run`. `now` is `started_at` of the state and of the context. When the store answers `CreateRunError::IdTaken`, it tries again: it reads the clock again and uses `entropy.wrapping_add(k)` at the try `k`, counted from 0. After `RUN_ID_TRIES` tries the error is `IdsTaken { tried: RUN_ID_TRIES }`. Any other error of `create_run` is `Create`.
- R8. It starts the run task with `tokio::task::spawn_local` and returns a `StartedRun` whose `summary()` is `RunSummary::new` of the state and the context that were created.
- R9. When `start_run` returns `Ok`, the only writes that the store was asked for are the calls of `create_run`, of which the last succeeded. The run task has done nothing yet: no gate, no provider and no launcher has been called.
- R10. A `start_run` that fails before R7 has written nothing. It calls no gate, no provider and no launcher, and it looks up no working directory.
- R11. The source root of the run is the value of the member `source_root` in the run's own document, as `create_run` wrote it (R5). It is written once, with the run, and the engine never changes it: if 032 places the member in the run state, every later write of the run state by the engine (O1, L1, F2) carries the value unchanged. The run task reads the source root from the document value that it holds for the run, and holds it in no other place. For a run that exists the engine never reads the workflow record again, so a record that changes or is removed changes nothing for the run. Section 11.2 says what this asks of 032.

### 5.2 The run task

- O1. The run task first awaits `Gate::run(run, workflow)`. While it waits, the run state stays `queued`. When the permit is there, the engine writes the run state with the status `running`.
- O2. A step is *ready* when its state is `waiting` and every step of its `needs` has the status `success`.
- O3. For every ready step the engine asks `Gate::step(run, key, pool)` once, with the pool of the step. Steps that became ready by the same event are asked for in the order of the workflow file. The events are the admission of the run and the recorded end of an attempt.
- O4. While a request to the gate is pending, the engine goes on: it handles other permits and the ends of attempts. A step that waits for its permit holds back no other step.
- O5. When the permit of a step is there, the engine runs the start sequence of that step (5.3). Start sequences of one run never overlap: from the first action of one to its last write, the engine does nothing else for the run. Steps whose permits are there at the same moment start in the order of the workflow file; with `Unlimited` these are the steps that became ready by the same event.
- O6. The engine does not wait for one attempt to end before it starts another step that is ready. Two steps without a dependency path between them run at the same time.
- O7. When the wrapper of an attempt has ended, the engine runs the end sequence (5.7), then marks what is not run (5.8) or enters needs attention (5.9), then asks for the steps that are ready now.
- O8. When no attempt runs, no request to the gate is pending and no step is ready, the run task finishes the run (5.10), unless the run needs attention (L5) or is broken (Z1).
- O9. The order of steps is computed without recursion, so a chain of `pero_workflow::MAX_STEPS` steps does not exhaust the stack.

### 5.3 The start of an attempt

The number of the attempt is the number of attempts in the step state plus 1; in this task it is always 1.

- A1. The engine reads the clock: `t`, the `started_at` of the attempt.
- A2. It makes five checks in this order. The first that fails ends the sequence with A7:
  1. The step has a timeout: `timeout` of `Workflow::step_settings(step)` is `Some`. If not, the error is `StepStartError::NoTimeout` with the key of the step. A workflow that passed R3 always gives one (101 W5), so no acceptance case reaches this error; it is there so that no command starts without a timeout, whatever workflow value the engine is handed (D23).
  2. No secret of the step has a reserved name (S4).
  3. The working directory is found (5.5).
  4. The output folder exists (A3).
  5. The secrets are fetched (S1 to S3).
- A3. The output folder is `StepFiles::output_dir` of the command. The engine creates it with `std::fs::create_dir`. When the system answers that it exists, the engine asks `std::fs::symlink_metadata`: a folder is accepted as it is; anything else, a symbolic link to a folder included, is the error `StepStartError::OutputDir` with the path and the error of `create_dir`. Every other error of `create_dir` is `StepStartError::OutputDir` as well. It never creates a parent: the step folder exists since `create_run`.
- A4. It builds the environment (5.4), the `Invocation { command: step.run, workdir, machine, env }`, where `env` is the environment without the secrets, and the `StepLaunch`: `command` is `step.run` byte for byte, `workdir` the answer of the lookup, `timeout` (always `Some`, by the first check of A2) and `grace` from `Workflow::step_settings(step)`, `result_file` and `log_file` from `RunStore::attempt_files(run, key, number)`, `mask` as S3 says.
- A5. It writes the step state: status `running`, `invocation` as built, and the new attempt `{ number, started_at: t }` at the end of `attempts`. This write comes before the launcher is called.
- A6. It calls `StepLauncher::start(launch)`.
  - On an error it writes the step state: status `failed`, and in the attempt `ended_at: t`, `reason: start_failed` and as `detail` the `error_line` of the `StepStartError::Launch` that holds the error. The `invocation` of A5 stays. Then 5.8.
  - On success, when `StartedAttempt::process()` is `Some`, it writes the step state again with that value as `process` of the attempt. When it is `None` it writes nothing. Then the attempt runs: the engine awaits `StartedAttempt::wait` while it goes on with the run.
- A7. A check of A2 that fails makes the attempt a start failure: the engine writes the step state with the status `failed` and the new attempt `{ number, started_at: t, ended_at: t, reason: start_failed, detail: error_line(&error) }`, where `error` is the `StepStartError` of the check. `invocation` is left as it was, which in this task is absent: also when the working directory was found and a later check failed, because an invocation is written only by the write that opens a launch (A5). The launcher is not called, and no state with the status `running` is written for the attempt. Then 5.8.
- A8. The permit of the step is dropped after the last write of A6 for a start that failed, after the write of A7, and otherwise after the end of the attempt is written (E6).

### 5.4 The environment

- V1. `step_environment(path, context, run, step)` returns exactly these variables:

  | Variable | Value |
  | --- | --- |
  | `PATH` | `path`, also when it is the empty text |
  | `PERO_RUN_ID` | the text of `context.run_id` |
  | `PERO_OUTPUT_DIR` | `step.output_dir` |
  | `PERO_INPUTS_DIR` | `run.steps_dir` |
  | `PERO_INTERVAL_START` | the text of `context.interval.start()`, as `Timestamp` writes it |
  | `PERO_INTERVAL_END` | the text of `context.interval.end()` |
  | `PERO_CONTEXT_FILE` | `run.context_file` |
  | `PERO_VAR_<KEY>` | one for every entry of `context.vars`: the value as it is |
  | `PERO_PARAM_<NAME>` | one for every entry of `context.params`: `<NAME>` is the name in ASCII upper case, the value is `param_text` of the entry |

- V2. `base_environment(path, vars)` returns `PATH` and the `PERO_VAR_` variables of V1, and nothing else.
- V3. `param_text`: `"eu"` gives `eu`; `"a b\"c"` gives `a b"c`; `3` gives `3`; `2.5` gives `2.5`; `true` gives `true`; `null` gives `null`.
- V4. The environment of an attempt is `step_environment(settings.path, context, run_files, step_files)` and one more variable for every secret of the step (S2). `StepLaunch::env` is that map. `Invocation::env` is the map without the secrets.
- V5. Nothing else is in the environment. The engine reads no variable of its own process, so no variable of the daemon reaches a step through it; `PERO_TEST_CLOCK` and the `PERO_DAEMON_` variables are among those that do not. A step does not learn the number of its attempt. The resolved working directory is in no variable.
- V6. The context file is written once, by the store in `create_run`, with the bytes of `RunContext::to_json()`. The engine never writes it again.

### 5.5 The working directory

- W1. At every start of an attempt the engine calls `pero_config::resolve_workdir(step.workdir, apps_roots, source_root)` on a blocking thread (`tokio::task::spawn_blocking`). It never calls it on the thread of the runtime (137).
- W2. `source_root` is the source root of the run, read as R11 says from the run's own document: the same value for every step of the run, whatever becomes of the workflow record after the run was created. An absent member is `None`: the workflow has no source root, and a working directory that starts with `./` is refused by the lookup with `WorkdirError::NoSourceRoot` (W5).
- W3. `apps_roots` is `Space::apps_roots()` of the space of the run.
- W4. The path that the lookup returns is `Invocation::workdir` and `StepLaunch::workdir`, unchanged.
- W5. Every refusal of the lookup is a start failure with `StepStartError::Workdir(error)`. The refusal of 137 for a link that was replaced during both attempts, `WorkdirError::Read`, is one of them. The engine does not repeat a lookup. A blocking task that did not return is `StepStartError::WorkdirLookup`.

### 5.6 Secrets

- S1. For a step without secrets the provider is not called.
- S2. Otherwise the engine calls `SecretProvider::fetch(space, &step.secrets)` once per attempt, as the last check of A2. Every entry of the answer becomes one variable: the name of the secret, with the value of `SecretValue::expose()`. An error is a start failure with `StepStartError::Secrets(error)`.
- S3. `StepLaunch::mask` holds the values of the answer, in the order of its keys, and no other value.
- S4. A step that names a secret for which `is_reserved` holds does not start: `StepStartError::ReservedSecret` with the first such name in the order of the step's list. The provider is not called.
- S5. A secret value is in `StepLaunch::env` and `StepLaunch::mask` and nowhere else. The engine gives the `StepLaunch` to the launcher and keeps no copy of a value. No value is in a state document, in `Attempt::detail`, in a line of the log of the daemon, in the text of an error or in the `Debug` text of a `StepLaunch`.

### 5.7 The end of an attempt

- E1. An attempt ends when `StartedAttempt::wait` returns. An error of the wait is logged at the level `warn` and is otherwise the same as `Ok`: the result decides. After such an error the wrapper process may still live. With a result that is harmless: the result is the last thing a wrapper writes. Without one the attempt is `lost` (E4) while its wrapper may live, and this task then starts nothing and finishes nothing for the run (L2, L5). For the tasks that do: before 203 starts such a step again and before 204 writes `cancelled` for its run, `pero_wrapper::wrapper_is_alive` of the attempt's `process` decides whether the wrapper is gone.
- E2. The engine then calls `RunStore::step_result(run, key, number)` once.
- E3. `Ok(Some(result))` is a *usable result*. The attempt gets `ended_at: result.ended_at` and, by the kind of `result.exit`:

  | `exit` | `exit_code` | `signal` | `detail` | Reason by the exit |
  | --- | --- | --- | --- | --- |
  | `exited`, code 0 | 0 | absent | absent | none |
  | `exited`, another code | the code | absent | absent | `exit_code` |
  | `signaled` | absent | the signal | absent | `signal` |
  | `not_started` | absent | absent | `error`, with every control character replaced by U+FFFD | `start_failed` |

  The reason of the attempt is `timeout` when `result.stop` is `timeout`, `stopped` when it is `requested`, and otherwise the reason by the exit. The step is `success` when the attempt has no reason, and `failed` otherwise. So a command that exits with 0 after the wrapper stopped it at its timeout is `failed` with `exit_code: 0` and the reason `timeout`.
- E4. `Ok(None)` and every error of `step_result` mean *no usable result*: the attempt is lost. It gets `ended_at` from the clock at that moment, `reason: lost`, no exit code and no signal. Its `detail` is `DETAIL_NO_RESULT` for `Ok(None)`, and `DETAIL_BAD_RESULT` followed by `error_line` of the error otherwise. The step is `lost`.
- E5. `Attempt::log_stop` is set as 5.11 says.
- E6. The engine writes the step state once with all of this, then drops the permit of the step. `invocation` and `process` stay as they were.
- E7. An attempt is written as ended only after its wrapper process has ended, so its log can no longer grow (112 N9).

### 5.8 Not run

- N1. When a step has become `failed`, by A6, A7 or E3, every step that needs it, directly or through other steps, and whose state is `waiting` becomes `not_run`, with `not_run: { kind: step_failed, step: <the failed step> }`. The engine writes these states in the order of the workflow file, right after the write of the failed step: before any other write of the run and before any start sequence.
- N2. A step that is `not_run` is not written again: of two failed steps that it needs, it names the one that failed first.
- N3. A `not_run` step has no attempt and no invocation, and the gate is never asked for it.
- N4. Steps that do not depend on the failed step go on, and no running attempt is stopped.

### 5.9 A lost attempt

- L1. When a step has become `lost`, the engine writes the run state with the status `needs_attention`, without `ended_at`, right after the write of the step. A second lost step does not write the run state again.
- L2. From then on no start sequence begins for the run, and every pending request to the gate is dropped. Steps that are `waiting` stay `waiting`; the steps that need the lost step are not marked.
- L3. Attempts that run are recorded as 5.7 and 5.8 say when they end.
- L4. The engine does not read `safe_to_restart`: in this task every lost attempt is treated as not safe to restart.
- L5. When no attempt runs any more, the run task ends: `StartedRun::end()` returns `Ok(RunStatus::NeedsAttention)`. The marker of the run stays, and the store still owns the run.

### 5.10 The end of a run

- F1. In the state of O8 every step is `success`, `failed` or `not_run`. The run is `failed` when a step is `failed`, and `success` otherwise.
- F2. The engine reads the clock and writes the run state with that status and that `ended_at`. It is the last write of the run. The store removes the marker (110 W4).
- F3. `StartedRun::end()` then returns `Ok` with that status, and the run permit is dropped when the run task ends.
- F4. When the finished state is written, no wrapper that has an attempt of the run can still write (113): every attempt that a wrapper got has ended with a result (E3), and a run with an attempt that has none is not finished (L5). Two processes can outlive that write for a moment, and neither writes anything of the run: after `StartError::Handover` (A6) the wrapper process that did not get its attempt, which has no document of the run and ends by itself; and after an error of the wait (E1) a wrapper that has already written its result.

### 5.11 The log stop of an attempt (024)

- T1 (024 E1). When the engine records the end of an attempt from a usable result, it copies `StepResult::log_stop` into `Attempt::log_stop`, in the same write that sets `ended_at`.
- T2 (024 E2). An attempt without a usable result has no `log_stop`: a lost attempt, and a start failure of A6 or A7.
- T3 (024 E3). The member is written in the one write that records the end of an attempt, and an attempt that already has `ended_at` is never written again for it. In this task that holds by construction: the result of an attempt is read once (E2). A later attempt of a step (201) does not touch the member of an earlier one. The statement binds 203 as written: an attempt that was recorded as lost stays without the member when a result appears later, and an open attempt whose result is found by a later daemon gets the member in the write that records its end.
- T4 (024 E4). The member decides nothing. The status of the step and of the run, `reason`, `detail`, `exit_code`, `signal` and what is marked as not run are the same with it and without it. It is never mentioned in `detail`.
- T5 (024 E5). The same holds for a hook or a notification command (202), which ends through the same sequence.
- T6. A result that does not read, for example one with a member that this build does not know, is no usable result (E4).

### 5.12 The gate

- G1. `Gate::run` is called once per run, after `create_run` and before any other write.
- G2. `Gate::step` is called once per attempt, before the start sequence, with `step.pool`.
- G3. A step permit is dropped as A8 says.
- G4. The run permit is dropped when the run task ends. For a finished run (F3) and for a broken run (Z1) that is a statement of this task. For a run that needs attention (L5) it is only what the code of this task does, and no case holds it: what such a run keeps of the limits is the open question A18, which 203 and 211 answer.
- G5. When the run needs attention or is broken, the engine drops every request that is still pending and makes no new one.
- G6. `Unlimited` completes both requests at the first poll.

### 5.13 Failures of the engine itself

- Z1. A write of a run state or of a step state that fails *breaks* the run:
  1. No start sequence begins any more, and pending requests to the gate are dropped. A start sequence in which the write of A5 failed does not call the launcher.
  2. Attempts that run are awaited, and for each the engine still tries the one write of E6. It does nothing else for the run: no step is marked as not run, the run state is not written again.
  3. The first error is logged once at the level `error`, with `error_line`. Later errors are logged at the level `warn`.
  4. When no attempt runs any more, `StartedRun::end()` returns `Err` with the first error: `RunError::WriteRunState` or `RunError::WriteStepState`. That is also the answer when a step of the run is lost. The marker stays.
- Z2. The engine does not repeat a write. A failure of the write of F2 is Z1 as well: `end()` returns `Err(RunError::WriteRunState)`.
- Z3. A wrapper that cannot be started is A6. A result that is missing or does not read is E4.
- Z4. A run in which a step is `waiting`, nothing runs, nothing is pending and nothing is ready, without a lost step, cannot arise from a workflow with the guarantees of R3. If it does, the run is broken with `RunError::Stuck`, as Z1 says.
- Z5. `RunError::Gone` is the answer of `end()` when the run task ended without giving one: it panicked, or the runtime was dropped.
- Z6. The engine has no shutdown. When the runtime is dropped, the run tasks are dropped with it; a dropped `StartedAttempt` signals nothing, so the wrappers and their commands go on (concept, “Restart and recovery”).

### 5.14 The log of the daemon

- I1. The engine logs through the `log` facade: at `info` the creation and the end of a run, at `warn` a lost attempt and an error of a wait, at `error` a broken run.
- I2. A line names a run by space, workflow and run id, and a command by its step key. It holds no command text, no value of an environment variable, no value of a parameter and no secret. Every text that comes from an error goes through `error_line`.

### 5.15 Discipline of the code

- Y1. The crate names no `pero_platform::send_signal`, no `Signal`, no `std::process::Command`, no `Launcher::new`, no `log_cap` and no function of `std::env`.
- Y2. In this task nothing calls `StartedAttempt::stopper` or a `StopFn`.
- Y3. The engine touches the file system in two places only: the output folder (A3), and the lookup of `pero-config` (W1). Everything else goes through the store.
- Y4. Time comes from the clock that the engine was built with. The engine awaits no sleep.
- Y5. The engine holds a secret value only between the answer of the provider and the call of the launcher.
- Y6. An engine that drives no run has no task, no timer and no thread, and holds nothing but the values it was built with (lightness budget). What it holds for a run, the workflow, the context and the step states, is freed when the run task ends. Nothing that a later step or a later daemon needs goes with it: every such value is in a document of the run, the source root included (R11).

## 6. The writes of one run

One run with a step that succeeds writes, in this order:

| # | Writer | What |
| --- | --- | --- |
| 1 | Store, in `create_run` | The marker, `workflow.yaml`, `context.json`, the step states, `run.json` last (110) |
| 2 | Engine | Run state `running` |
| 3 | Engine | Step state `running` with `invocation` and the open attempt |
| 4 | Wrapper | The log of the attempt, while the command runs |
| 5 | Engine | Step state with `process` |
| 6 | Wrapper | The result of the attempt, then the wrapper ends |
| 7 | Engine | Step state with the end of the attempt |
| 8 | Engine | Step states `not_run`, after a failure |
| 9 | Engine | Run state `needs_attention`, after a lost attempt; or the finished run state |

Every write is a whole document through a temporary file and a rename, which is the store's and the wrapper's doing. What a daemon that died between two writes leaves behind, and what a later daemon can conclude from it; the recovery itself is 203 and 212:

| The daemon died | On disk | What can be concluded |
| --- | --- | --- |
| Inside 1 | A state of 110 K1 to K5 | `take_run` answers `Leftover`, or the run is complete and `queued` |
| After 1 | Run `queued`, all steps `waiting` | Nothing was started |
| After 2 | Run `running`, all steps `waiting` | Nothing was started |
| After 3, before the write of 5 | An open attempt without `process` | A result file settles it. Without one the attempt may never have had a wrapper, or may have one that the state does not name: the rule RC1 below says when it is lost |
| After 5 | An open attempt with `process` | The liveness check of the process and the result file settle it |
| After 6 | An open attempt and its result file | The end can be recorded from the result, with `log_stop` (T3) |
| After 7 of a failed step | Steps `waiting` that need a failed step | They are `not_run`: N1 can be applied again |
| After 7 of a lost step, before the run state of 9 | Run `running` with a step `lost` | The run needs attention: L1 can be applied again |
| After the last step state | Run `running`, no step `waiting`, `running` or `lost` | The run can be finished: F1 can be applied again |
| After 9 | A finished run | The store removed the marker, or its removal can be repeated (110 W5) |

**RC1. The rule for an open attempt without a process and without a result.** It binds 203, which builds the engine's side of adoption, and 212, which starts it; this task builds no recovery and only fixes the rule, so that the window of K1 needs no change of the launcher (D25).

- The state arises in two ways: a daemon died between the write of 3 and the write of 5, or the launcher gave no process (A6, “When it is `None` it writes nothing”) and the daemon died while the attempt ran. So a recovery needs the rule whatever becomes of K1.
- A daemon that finds such an attempt does not treat it as lost at once. The attempt is lost only when no result has appeared after the timeout of the step, its grace and `pero_wrapper::LOG_DRAIN` have passed, one after the other, on the clock of the daemon that found it, counted from the start of that daemon. Until then the attempt stays open, nothing of its step is started, and the run is neither finished nor put into needs attention because of it.
- Why this is safe: a wrapper that has the attempt got it from the daemon that died, so before the daemon that found it started, and starts its command at once. It stops the command at the timeout, kills its group at the end of the grace at the latest (122 GN4) and writes its result at most `LOG_DRAIN` after that (121 H3). A wrapper that never got the attempt writes none. The price is a late verdict for one attempt after a crash that fell into a window of a few milliseconds.
- A result that appears within that time ends the attempt as 5.7 says, with `log_stop` (T3).

## 7. Cancel and stop: decisions that bind 204

This task builds none of this.

- C1. `cancel` records a `RunRequest` of the kind `cancel` in `RunState::requests`, with who and when, and returns. The run is stopped afterwards. A second cancel of a run that already has a cancel request records nothing new. A run that does not exist and a run that is finished are typed errors.
- C2. From the request on, no start sequence begins and pending requests to the gate are dropped. A run that still waits at `Gate::run` leaves the wait.
- C3. For every attempt that runs, the engine calls the `StopFn` of `StartedAttempt::stopper()` once. The termination signal, the grace and the kill of the process group are the wrapper's (120, 122). The engine sends no signal and sets no timer.
- C4. A stopped attempt ends through 5.7: its result carries `stop: requested`, so its reason is `stopped` and its step is `failed`. An attempt that ended by itself before the stop took effect keeps the state of its result.
- C5. A wrapper that ended without a result after a stop request started no command (120 section 10): 204 decides its state, and it is not `lost`.
- C6. Every step that has not started becomes `not_run` with `NotRunReason::Cancelled`.
- C7. When no wrapper of the run is alive, the run state is written as `cancelled`, as the last write. A run with a cancel request never ends as `success` or `failed`.
- C8. A run that needs attention can be cancelled: its lost step stays `lost`. Before the run state `cancelled` is written, `pero_wrapper::wrapper_is_alive` of the `process` of every lost attempt says whether a wrapper of the run still lives (E1, C7).
- C9. The cancel request is recorded without waiting for the run task. A start sequence that waits, for a lookup on a slow drive or for a provider, holds its run task (O5, K7), and `cancel` answers all the same, with its effect recorded (013 B6). The engine is the writer of the run state in both places, on one thread; 204 keeps the request from being overwritten by a later write of the run task.
- C10. A run whose state holds a cancel request and that a later daemon adopts is cancelled: the adoption of 203 reads `RunState::requests`.
- C11. 201, 202 and 203 each say in their own specification how C2 and C3 apply to the wait they add: the delay before a retry, a hook that runs, a run that waits for its resume.

## 8. Seams and what other tasks get

**How a later task adds to the engine.** The acceptance tests of this task are frozen, and their stand-ins implement `RunStore`, `WorkflowStore`, `SecretProvider`, `StepLauncher`, `StartedAttempt` and `Gate` (9.3). So that they still compile after every later task, 201 to 204 and 211 keep four rules:

1. No bound of `S`, `P`, `L` or `G` gets wider. A new collaborator, such as the history of 114 that 202 needs for “recovered”, is a new type parameter of `Engine` after `G`, with a default type that does nothing, set by a method `with_…` as `G` is set by `with_gate`. `Engine::new` keeps its signature.
2. `StepLauncher`, `StartedAttempt` and `Gate` get only methods with a body, and no new associated type. What 203 needs for an attempt it has no child handle for, and what 211 needs for a run it admits again, is added in that form or outside the three traits.
3. `StepLaunch` is `#[non_exhaustive]`, and `RunStart`, `EngineSettings` and `StartedRun` have private members: members, constructors and methods may be added.
4. An error enum may get a variant (`CLAUDE.md`, “Errors”); the frozen tests match none of them exhaustively (4.6).

The rules follow from how defaulted type parameters and provided methods work in Rust; they were not compiled for this design (U8).

**201.** The retry decision sits between E6 and 5.8: where this task makes a failed attempt a failed step, 201 may make the step `waiting_for_retry` and start the next attempt, whose number A1 to A8 already take from the state. The result check sits between E2 and E3, on a result with the exit code 0. A start failure is an attempt with a number, and the working directory is looked up anew at every attempt (W1), so a retry after the refusal of 137 asks again; whether `start_failed` uses up a retry is 201's decision, and the design of 137 expects that it does. 201 decides what becomes of the output folder between two attempts (A3 accepts a folder that exists). 201 adds members to no type of this task except, where needed, to `StepLaunch`. The wait before a retry is a sleep of the clock inside the run task; C11 for what a cancel does to it.

**202.** Hooks and notifications start between the last step state and the write of F2, and on entering needs attention between the step state and the write of L1. A hook command goes through the start sequence and the end sequence with its own `StepKey`; A3 then needs its step folder, which the first `write_step_state` creates (110 W8), so 202 writes the state first or creates the folder. The variables that only a hook gets are added to `step_environment`'s result by 202. Whether a hook or a notification command may run without a timeout is 202's to say; `StepLaunch::timeout` is an `Option` for that reason only. The notification of the gate on reload is a command without a run (concept, “Notifications”; 134, section 10, point 4): 202 offers 222 a start of such a command, with `base_environment` for its environment. “Recovered” needs the history of 114: rule 1 above. C11 for a hook that runs.

**203.** Reuse and rerun add a constructor to `RunStart` and change R5 and R6 for a rerun; O2 then also accepts `reused`. `safe_to_restart` replaces L4. Resume and the engine's side of the adoption of a run after a restart are new methods of `Engine`, which 212 calls from `pero-scheduler`; the board row of 203 should name that side. What they find:

- The documents of the run hold everything a later step needs: the workflow is the copy of the run, the parameters and the variables are in the context, the working directory of a started step is in its invocation, and the source root is the member of 032 (R11). 203 reads the source root there and never from the current record. Which root a rerun gets, that of the old run or that of the record, is 203's decision; the member is written by `create_run` either way.
- T3 and the table of section 6 for an attempt that was open, and the rule RC1 for one without a process and without a result.
- An attempt that is `lost` may still have a wrapper (E1): `pero_wrapper::wrapper_is_alive` decides before the step is started again.
- Under A1 a step reads the output of the step `x` at `$PERO_INPUTS_DIR/x/output`, a folder of its own run. For a step that a rerun reuses, that folder is in the old run. 203 makes it reachable under that path in the new run, or the steps after a rerun find nothing; choice (b) of the open question A1 would not have this point.
- What a run that needs attention keeps of the limits: the open question A18, with 211.
- C11 for a run that waits for its resume.

**204.** `Engine::cancel`, as section 7 says; C8 to C11 are the notes that design review 1 added (findings 10 and 13). It adds a private list of the runs that the engine drives; no signature of this task changes.

**211.** It implements `Gate`. `Gate::run` is asked for a run that is already created and `queued`: a run that must be skipped is never created, so the skip of `on_overlap` and the answer `conflict` (013, row `run_start`: “No run is created”) are decided before `start_run` is called. **R9 is the seam for that** (D24). When `start_run` returns, the gate has not been asked: the run task was started with `spawn_local` and is first polled when the task of the caller gives way to the runtime, which it can do only at an `await`. So a caller that reserved a place for the run before `start_run` binds the reservation to `StartedRun::run_ref()` before its next `await`, and the gate finds it when the run asks. The caller reads `max_runs` and `on_overlap` from a reading of its own, which may be another version of the workflow than the one the run gets when a version is accepted between the two readings; 211 says what it does with that. The alternative, a method of `Gate` that `start_run` calls between R3 and R7 with the checked workflow and that may refuse, was weighed and not taken: both callers, the schedule of 210 and the command of 304, hold the policy and decide before they create anything; the refusal would put a decision of the scheduler into the errors of the engine; and under rule 2 such a method can still be added with a body, and a variant of `StartRunError` with it, if the design of 211 wants one reading. What a run that needs attention holds is the open question A18.

**223.** A probe without a run builds its environment with `base_environment` and adds the secrets as S2 says; `is_reserved` is the rule for their names. Nothing refuses a reserved secret name when a workflow is accepted, so today such a workflow fails at its first run (S4). 223 depends on this task and is the task that adds the check to the preflight, with `is_reserved`, so that `pero check`, the gate on reload and `pero apply` find the name first; S4 stays as the last line.

**304.** It calls `start_run` and answers with `StartedRun::summary()`. It maps `UnknownSpace` and `NoWorkflow` to `not_found`, `UnknownParam`, `ParamValue` and `ParamNul` to `invalid`, and the rest to `internal`. It takes the entropy from `getrandom` and the interval from the scheduler's rules. The run context is the record of who started a run (111 D14); the engine writes no audit event. For `conflict` it uses the seam of R9, as 211 says. Cancel is 204, on which 304 depends.

**300.** It builds one `Engine` from `Rc<FileStore>`, `Rc<Spaces>`, the provider of 132, `Rc<pero_wrapper::Launcher>`, the clock and `EngineSettings::new(config.path(), host_name())`, sets the gate of 211, and removes the stub. The frozen tests of 020 read `PATH` and `PERO_RUN_ID` from `invocation.env`, a working directory in the apps root, the host name, attempt 1 with a process, and an environment without `PERO_TEST_CLOCK`, `PERO_DAEMON_` and the canary; all of that holds (V1, V5, A4, A6).

## 9. How it is tested

### 9.1 Two targets

- `tests/acceptance/tests/engine_core/`: the engine in the test process, with a `FileStore` in a temporary folder, a `ManualClock`, and stand-ins for the launcher, the provider and the gate. It starts no process. It never names `pero_acceptance::launcher`, `pero_exe`, `Sandbox` or `pero_wrapper::Launcher`.
- `tests/acceptance/tests/engine_core_real/`: the engine in the test process with `pero_acceptance::launcher(&sandbox)`, so every attempt is a real `pero wrapper`. The clock of the engine is a `ManualClock`; the clock of the wrappers is the clock file of the sandbox.

Every test is `#[tokio::test(flavor = "local")]`.

### 9.2 The harness

One new file, `tests/acceptance/src/within.rs`, and two lines in `lib.rs` (`mod within;` and `pub use within::{poll_until, within};`):

```rust
/// Awaits `future`. Panics with `what` when `WATCHDOG` has passed.
pub async fn within<T>(what: &str, future: impl Future<Output = T>) -> T;
/// Calls `probe` until it returns `Some`, and lets the runtime of the test work for
/// `POLL_PAUSE` between two calls. Panics with `what` when `WATCHDOG` has passed.
pub async fn poll_until<T>(what: &str, probe: impl FnMut() -> Option<T>) -> T;
```

- H1. Both are the watchdog of the harness in its form for a test whose product code runs on the thread of the test: the blocking `wait_for` would stop the engine. They use `tokio::time::timeout` and `tokio::time::sleep` under `#[allow(clippy::disallowed_methods)]` with a written reason, as `wait_for` does. The panic text of both is the text of `wait_for`.
- H2. A test of `engine_core` awaits only through `within`, and never calls `poll_until`: nothing in it depends on real time, and the watchdog only ends a test that hangs.
- H3. A test of `engine_core_real` waits for an event of a real process with `poll_until`, and for a future with `within`.
- H4. `tests/acceptance/Cargo.toml` gets `pero-engine` under `[dev-dependencies]` and the feature `time` of `tokio` under `[dependencies]`.
- H5. `within.rs` defines no time of its own: it uses `WATCHDOG` and `POLL_PAUSE` of `wait.rs`. The `allow` of `clippy::disallowed_methods` stands on the two functions of `within.rs` and nowhere else that this task adds: no file of the two targets carries an `allow` of that lint, and no test of them reads real time, sleeps or sets a timer in another way.
- H6. This task is the next one whose acceptance test author changes the harness (120, section 10.1, the last point; 121 and 122 passed it on). Four texts of the harness are out of date: two since 120, and two because `within.rs` is a second place that uses real time. The author corrects exactly these four. Each is a comment or the `reason` text of an `allow`; no line of code changes with them. The line numbers are those of main `40cd2fb`. A name that is shown as code inside a quoted text below stands between single backticks in the file, as such names do in the texts of today.

  1. `src/wait.rs`, line 1, the module comment. Today: “The one wait of the harness (H1).” After: “The blocking wait of the harness (H1). Its form for a test whose product code runs on the thread of the test is in ``within.rs``.”
  2. `src/wait.rs`, the `reason` of the `allow` on `wait_for`. Today it begins “this is the watchdog of the acceptance test harness: the one place of the harness and of the tests that reads real time and sleeps”. After, it begins “this is the watchdog of the acceptance test harness in its blocking form: with ``within.rs`` it is the only place of the harness and of the tests that reads real time and sleeps”. The rest of the sentence stays.
  3. `src/lib.rs`, line 13, the first rule of the crate comment. Today: “Start ``pero`` only through [``Sandbox``], and wait only through [``wait_for``].” After: “Start ``pero`` only through [``Sandbox``], and ``pero wrapper`` also through [``launcher``]. Wait only through [``wait_for``] and [``wait_wrapper``], or, in a test whose product code runs on the thread of the test, through [``within``] and [``poll_until``].”, wrapped as the file wraps its comments.
  4. `src/daemon.rs`, line 119, the comment in the `Drop` of `Daemon`. Today: “The group of a held daemon is the daemon and the wrappers it started, never a step.” After: “The group of a held daemon is the daemon alone (120): never a wrapper, never a step.”

- H7. **What the acceptance test author may add or change under `tests/acceptance/`:**
  - the new file `src/within.rs`;
  - in `src/lib.rs`, the two lines `mod within;` and `pub use within::{poll_until, within};`, and the text 3 of H6;
  - in `src/wait.rs` the texts 1 and 2 of H6, and in `src/daemon.rs` the text 4;
  - in `Cargo.toml`, `pero-engine` under `[dev-dependencies]` and the feature `time` in the `tokio` entry under `[dependencies]`;
  - the two new targets, the folders `tests/engine_core/` and `tests/engine_core_real/`, each with its own `main.rs` and `support.rs` and the modules that its `main.rs` declares.

  Nothing else under `tests/acceptance/` changes: no other harness file, no existing target, no other entry of the manifest.

### 9.3 The stand-ins of `engine_core`

They live in `tests/acceptance/tests/engine_core/support.rs`. All of them append to one list of events, so a test can assert the order of everything that happened.

- A store that wraps `Rc<FileStore>`, implements `RunStore` and `WorkflowStore` by passing every call on, records every call of `create_run`, `write_run_state` and `write_step_state` with its document, and can be told to fail one chosen write with `WriteStateError::NotOwned`, one `create_run` with `CreateRunError::ContextMismatch`, or one `accepted_workflow` with `ReadWorkflowError::CopyMissing { path }`, without passing it on.
- A launcher that records every `StepLaunch`, with what the store holds for that step at the moment of the call. By the script of the test it refuses a step with `StartError::Spawn`, and it gives a started attempt with the process `ProcessRef { pid: 2147483647, start: "stand-in" }` or with none. The attempt ends when the test says so: with a result that the stand-in writes to `StepLaunch::result_file` as the wrapper would, with given bytes in that file, or with no file. Its `StopFn` records the call and returns `Ok(StopRequest::NotSent)`.
- A provider that records every `fetch` and answers from a table, or with `SecretsError::UnknownSpace`.
- A gate that records every request and whose permits and pending futures record their drop. It has two modes: it grants a permit when the test says so, or it grants every request at once. The second mode is for a case that must show that the gate was *not* asked or that a permit was dropped, where `Unlimited` would show nothing.

Every secret value of a test is plainly made up and holds the text `not-real`.

### 9.4 Real processes

- Q1. The rules X1 to X11 of 120 hold for both targets, with one reading for this task: a test of `engine_core_real` starts a wrapper only through an engine whose launcher is `pero_acceptance::launcher(&sandbox)`, and the product code of the engine awaits `StartedStep::wait`. The test itself awaits only through `within` and `poll_until`, so a wrapper that hangs ends one test on the watchdog and not the test binary (120 X10 names `wait_wrapper` for the same purpose).
- Q2. No test of this task makes the product send a signal except the wrapper's own stop of a command at its timeout (120 X3 a), in one case. The engine never calls a stop handle (Y2).
- Q3. Every command of a test step ends by itself within 30 seconds (120 X5). The one long command is `exec sleep 25`.
- Q4. In the timeout case the test waits for the file that the command writes, sets the clock of the sandbox to T0 + 60 s, and then, while it waits for the end of the run, moves that clock forward by `pero_wrapper::GROUP_POLL` at every poll. It asserts nothing about how many moves were needed. The step of that case has the default grace of 60 s, so the kill of the group cannot follow the termination signal before 60 polls have passed, which is 300 ms of real time; and the case accepts the signal that the result names, 15 or 9, so that a machine that is slower than that fails nothing (design review 1, finding 8).
- Q5. After a run of `engine_core_real`, `pgrep -fl "pero wrapper"` finds nothing that the session started (120 X9).
- Q6. A tree with unfinished code of this crate runs `cargo test -p pero-engine --lib` and `cargo test -p pero-acceptance --test engine_core` only: neither starts a process. `engine_core_real`, `cargo test --workspace` and `scripts/check.sh` wait until those are green.
- Q7. A session never interrupts a running `engine_core_real` binary, and a time limit around a command that runs it is ten minutes at least (122 XG7): the timeout case passes through a state in which a wrapper waits for a poll on a clock that only the test moves, and a test binary that is cut off there leaves a wrapper that never ends. Every watchdog of the target ends its test by itself within `WATCHDOG`. After a run that was cut off all the same, the session looks for leftovers with `pgrep -fl "pero wrapper"` before anything else, signals nothing and reports what it finds.

### 9.5 Unit tests

The developer's tests in `pero-engine` cover what the acceptance tests cannot reach from outside: the order of steps on long chains, the table of E3 in full, the texts of the errors, the retry of a run id with a clock that moves, the lines of the log, and the start failure of a step without a timeout, for which the test hands the start sequence a `Workflow` value that was read without the check of `pero-workflow`.

## 10. Files and dependencies

The task owns `crates/pero-engine`: `Cargo.toml` and everything under `src/`. It changes no other crate. Under `tests/acceptance/` the acceptance test author adds and changes exactly what H7 lists, and nothing else.

Dependencies of `pero-engine`, all from `[workspace.dependencies]`:

| Crate | Why |
| --- | --- |
| `pero-contracts` | The state documents, the workflow, the clock |
| `pero-state` | `RunStore`, `WorkflowStore`, the places of a run |
| `pero-workflow` | `check_bytes` |
| `pero-config` | `Spaces`, `SecretProvider`, `resolve_workdir` |
| `pero-wrapper` | `Launcher`, `StartedStep`, the error types of the seam |
| `tokio`, features `rt` and `sync` | `spawn_local`, `spawn_blocking`, the answer of a run task |
| `serde_json` | The parameter values of the context |
| `thiserror` | The error types |
| `log` | The log of the daemon |

The two features of `tokio` are what the design needs, not a closed list in one point: the developer may add `macros` under `[dependencies]` when the run task waits with `tokio::select!`, as the product code of `pero-api`, `pero-dashboard`, `pero-wrapper` and `pero` does. The run task can also be written without it, with a `tokio::task::JoinSet` of local tasks and a channel of `sync`. No other feature is added: `time`, `process`, `fs`, `net`, `io-util`, `signal`, `rt-multi-thread` and `full` stay off, because the engine takes its time from the clock (Y4) and starts no process itself (Y1).

Development only: `tempfile`, and `tokio` with `macros`. No crate outside the workspace list is added.

## 11. Split, and the contract task this one waits for

### 11.1 Split

Estimated size of this task without cancel: about 1 100 lines of product code, 600 of unit tests and 2 000 of acceptance tests. That is one pull request with one subject, the life of a run without a stop. With cancel it would be about 1 500 lines of product code and a second subject with its own safety rules, since cancel is the only place where the engine makes the product signal a process.

**Split**

| Id | Scope | Depends on |
| --- | --- | --- |
| `204-engine-cancel` | `Engine::cancel`: the cancel request in the run state, the stop of running attempts through the stop handle, `not_run` with the reason `cancelled`, the run status `cancelled`, a queued run and a run that needs attention, a second cancel. Crate `pero-engine`. | 203 |

204 depends on 203 so that cancel is designed once over everything a run can be in: a retry wait (201), a hook that runs (202), needs attention (203). It is off the path to the scheduler: only 304 needs it, so **304 gets 204 in its “Depends on”**. A second cut, the adapter for the real wrapper with the target `engine_core_real`, was considered and not taken: it is 30 lines of product code, and without it nothing shows that the engine drives a real wrapper. If a code reviewer finds the task too large all the same, that is the cut to take: the target `engine_core_real` with P1 to P3 and section 9.4. The gate is not a cut: it fixes the shape of the run task and the order of the events.

The board has taken the split: `204-engine-cancel` is a row, and 304 depends on it.

### 11.2 What this task needs of 032: a note for its designer

`032-contracts-run-source-root` is a board task, and this task depends on it from step 2a on: the acceptance tests and the code are written after 032 is merged. This design is written against the member that 032 will define, as iteration 1 was written against 024. Everything that 200 needs of it is here, in one place.

| | What 200 needs |
| --- | --- |
| The member | `source_root`, an `Option<String>` that is left out of the document when it is absent (`CLAUDE.md`, “Contracts”, “Paths”). No base type: it is a path as text |
| The value | `pero_contracts::state::AcceptedWorkflow::source_root` of the record that the run was created from, text unchanged. The member accepts every text that the record accepts, control and format characters included (221 design review 1, finding 5): the engine copies and does not judge |
| Absent | The record had no source root when the run was created, as the record of a built-in definition has none. A working directory that starts with `./` is then refused (`WorkdirError::NoSourceRoot`). Absent never means “look at the current record” |
| Written | Once, by the engine, as a part of what it hands to `RunStore::create_run` (R5). So the member lies in a document that `create_run` writes: the run context or the run state |
| Never changes | Not when the record changes, gets a new version or is removed (016 design review 2, finding 4); not at resume or adoption. A rerun is a new run with a document of its own; which root it gets is 203's decision |
| Read by | The engine, at every start of an attempt, for `resolve_workdir` (W2); 203 and 212 through the store, for a run that is resumed or adopted, in the same daemon or a later one |
| May a step see it | Yes. 200 needs neither that a step sees it nor that it does not. The value is no secret: `Invocation::workdir` of a step with a `./` working directory already shows it. 200 puts it into no environment variable (V5) |
| Not needed | A change of `format`, a change of `NewRun` or of a store method, a member in `RunSummary` or in an API answer. Whether 032 makes any of these is 032's to say |

**Which document.** Both places fit R5, R11 and W2 as they are worded, and the designer of 032 decides. 200 prefers the **run context**, for three reasons. It is written once and never again, which is what “as the run started” means for `workflow_version`, `workflow_hash` and `vars` in the same document; R11 then holds by construction. The run task already holds the context for the environment of every step (V4), so it reads the root from a value it has. And the run state has several writes and, with 204 and 203, more than one place that writes it (O1, L1, F2, the cancel request, the resume): each would have to carry the member unchanged, and one that builds the state anew would drop it. The price of the context is that the member is in the file a step reads, which is harmless as the table says.

**What follows for the tests of this task.** The cases that show a whole run context or run state give its JSON for a workflow without a source root, where the member is absent, so those texts are the same whichever document 032 chooses. The cases 35, 37, 51 and 96 read the member from the document that 032 names, and case 36 finds it absent there. If 032 changes a `format` number, a test takes the number from the constant of the type (`test-cases.md`, the fixture).

Every literal of the document that gets the member needs it, as 019 needed `log_stop` in every `StepResult`. On main `40cd2fb` such literals are in `crates/pero` (`backend.rs`, `engine.rs`, the tests), in the stub of `crates/pero-api` and in the tests of `pero-contracts`, `pero-state` and `pero-api`. That is 032's work and none of this task's. What the stub engine of `crates/pero` writes into the member until 300 removes the stub is 032's to say as well.

## 12. Answers to the notes of the board

- **016 design review 2, finding 4: the source root of a run under way.** A run keeps the source root that its record had at creation, for every step, whatever becomes of the record (D16, R5, R11, W2). The value is written with the run, into the member that `032-contracts-run-source-root` adds, and read from there; the memory of the run task is not its only place, because a run that needs attention has no run task any more (L5, Y6) and a resumed or adopted run must find the root in a document. A contract change is needed, and it is 032; section 11.2 says what this task needs of it.
- **019: every `StepResult` literal needs `log_stop`.** The engine builds no `StepResult`; the stand-in of 9.3 does, and names the member.
- **221 design review 1, finding 5: control and format characters in a source root.** The resolved path goes into `Invocation::workdir` as it is, because it is the path the command runs in; JSON escapes its control characters in the file. The source root itself is copied unchanged into the member of 032 (R5), where JSON escapes it the same way. Neither is in an environment variable (V5). An error text that names it reaches `detail` and the log through `error_line` (D21). Format characters such as U+202E are not replaced (limit K4).
- **Limits and pools.** This task holds none. The board row 211 covers the global limit, the pools and the parallel runs of one workflow; it fills the `Gate` of 4.3, and the skip of a run goes through the seam of R9 (section 8, “211”). Nothing of the concept's “Resources and concurrency” for the first version is without a task. One question of it is open: what a run that needs attention keeps (A18).
- **What neither this task nor a named row covered** (design review 1, point 11), each with where it goes now: the engine's side of the adoption after a restart is 203's (section 8, “203”); the check of reserved secret names at acceptance is 223's (section 8, “223”); the start of a command without a run, for the notification of the gate on reload, is what 202 offers to 222 (section 8, “202”).
- **024, K2 and E6: the tests that the engine copies `log_stop`.** Statements T1 to T6, acceptance cases 52 to 55.
- **137: the refusal of the lookup.** W5: a start failure with the text of the refusal in `detail`; the engine repeats nothing. Until 201 no step is retried for any reason, so such a step fails its run. The assembly comes after 201.

## 13. Known limits

- K1. Between the return of the launcher and the write of `process` (A6) the state names no process for a wrapper that runs. A daemon that dies there leaves an open attempt without a process and, for a while, without a result. The limit is accepted, and the rule RC1 of section 6 makes it safe: such an attempt is lost only after its timeout, its grace and the log drain have passed since the start of the daemon that found it, so no command is started a second time while the first may run. The rule binds 203 and 212. The window is not closed by a launcher that names the process before it hands the attempt over: that would be a launch in two phases, which changes `StepLauncher`, the stand-in launcher and the frozen order `a running`, `start a`, `a running` of the cases 14, 15, 17, 43, 44 and 56 (D25). If the person wants the window closed all the same, that is a task of `pero-wrapper` before step 2a of this task, not after.
- K2. A failed state write is not repeated (Z2). The run stays as it is on disk until a later daemon reads its marker.
- K3. Until 201 a step has one attempt, and until 202 a failed run starts no hook and sends no notification.
- K4. `error_line` replaces control characters only. A format character in a path can still change how a terminal or a page shows a `detail`.
- K5. A start failure of A7 leaves the step without `invocation`, whichever of the five checks failed: also when the working directory was found and the output folder or the secrets failed afterwards. The attempt never came to a launch, and this task writes an invocation only in the write that opens one (A5); for the check of the working directory itself the contract has no invocation without a working directory. So the resolved path of such an attempt is in no document, and its `detail` names what failed.
- K6. The engine holds the `Spaces` it was built with. A change of the configuration takes effect when the daemon is restarted (131 section 10).
- K7. A start sequence that waits holds its whole run (O5): while a lookup on a slow drive or a provider waits, the ends of other attempts of that run are recorded later, and nothing else of the run moves. `StepStartError::WorkdirLookup` is a blocking task that did not return, not a time limit; this task sets none (D17). Other runs are not held. C9 says what that means for cancel.

## 14. Assumptions

Each is also in `docs/open-questions.md` under `## 200-engine-core`. **For the person** marks those that change what a user sees.

- A1. `PERO_INPUTS_DIR` is the steps folder of the run; the output of the step `x` is `$PERO_INPUTS_DIR/x/output` (D13). After a rerun, a step that was reused has that folder in the old run, and 203 must make it reachable under the same path (section 8, “203”). **For the person.**
- A2. A secret is passed under its own name, and a step with a secret named `PATH` or `PERO_…` does not start (D12). **For the person.**
- A3. `PERO_PARAM_<NAME>` holds a text as it is and a number or a boolean as JSON writes it (V3). A number is written as the context holds it, and a number that the workflow or the caller wrote with an exponent or a fraction is a floating-point number there: `1e3` arrives as `1000.0`, `0.10` as `0.1`, while `1000` arrives as `1000`. A script that reads the variable sees that text. **For the person.**
- A4. The space variables of a run are those of the moment it was created; every step gets all of them (D11).
- A5. A step does not learn the number of its attempt (V5).
- A6. The engine creates the output folder and refuses a link in its place (D14, A3).
- A7. A run keeps the source root of its creation, written with the run into the member of 032 and read from there (D16, R5, R11). The task waits for 032 from step 2a on.
- A8. After a failure the steps that do not depend on the failed step go on (D8). **For the person.**
- A9. A lost attempt puts the run into needs attention at once; nothing new starts and running attempts finish (D9). **For the person.**
- A10. A failed state write breaks the run without a finished state (D19). After it, a full disk for one cause, the run is driven by nobody until the daemon is restarted: its steps that run are still recorded if the store lets them, nothing new starts, and the run stays `running` on disk with its marker. **For the person.**
- A11. The accepted copy is checked again at every start (D3).
- A12. One attempt per step until 201; the reasons other than `check_failed` are written by this task (D7).
- A13. Steps that are ready together start in the order of the file (O3, O5).
- A14. A start failure has `ended_at` equal to `started_at` and, before a launch, no invocation (A7, K5).
- A15. Cancel is the task 204, after 203 (section 11.1). **For the person.**
- A16. The limits are 211's, behind `Gate` (D18).
- A17. An error of the wait for a wrapper is treated as its end (E1); where a later task acts on that, `wrapper_is_alive` decides.
- A18. What a run that needs attention keeps of the limits is not decided by the concept. With `max_runs: 1` and `on_overlap: skip`, the defaults, a place that is freed lets the next scheduled run of the workflow start beside a run in an unknown state; a place that is kept holds the schedule of that workflow until a person resumes or cancels. The assumption is the cautious answer: such a run still counts as a run of its workflow, and holds no place of a pool or of the global limit, because it runs no step. This task builds and freezes neither answer: its run task ends at L5 and the permit goes with it (G4), which `Unlimited` does not show. 203 and 211 build the answer. **For the person.**
- A19. A step whose settings give no timeout does not start (D23). No accepted workflow has such a step.
- A20. The window of K1 is made safe by the rule RC1 and not by a change of the wrapper (D25), by the ruling of the main session on design review 1, finding 3. **For the person:** the other choice is a task of `pero-wrapper` before step 2a.

## 15. Unverified

A prototype of the interface was built in a scratch copy on macOS (`notes.md`): the items of section 4 without `base_environment`, `param_text`, `ParamNul`, `Stuck`, the two constants of 4.6 and the bounds `'static` on the permits; `start_run`; and a run loop that asks the gate in line. One test drove a run of four steps on one thread with a `ManualClock`, a stand-in launcher, a real `FileStore` and a test provider, through a failure with “not run” to the finished state. The crate passed `cargo clippy -- -D warnings` after the causes of the errors were boxed (D20).

Not verified:

- U1. A gate with pending requests (O4, G5): the prototype awaited each permit in line.
- U2. A store that fails a write (Z1) and the stand-ins of 9.3.
- U3. `within` and `poll_until` (9.2), and the feature `time` of `tokio` in the acceptance crate.
- U4. The engine with a real wrapper (`engine_core_real`), on either system; nothing of this design ran on Linux.
- U5. The member `Attempt::log_stop` is on main since `3499369`; the prototype did not name it.
- U6. The reading of 120 X10 in Q1: allowed by design review 1, under Q1 to Q7.
- U7. A second place of the harness that uses real time (H1): allowed by design review 1, under H5.
- U8. The four rules of section 8 for later tasks (a defaulted type parameter, methods with a body): reasoned from the language, not compiled.
- U9. The member of 032 does not exist yet: R5, R11 and W2 are written against section 11.2, and nothing was built with it.
- U10. `StepStartError::NoTimeout` and the first check of A2 were not prototyped.

Verified in iteration 2 by a run in a scratch copy of main `40cd2fb` (`notes.md`): every workflow text of `test-cases.md` passes `pero_workflow::check_bytes`, and the texts that a case expects to fail do fail, with the message the case names; `Workflow::step_settings` gives the timeout and the grace that case 16 expects; the texts of numbers in A3 are what `serde_json` writes for the values that the workflow reader gives.
