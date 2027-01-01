# 202-engine-hooks-notify: specification

Design iteration 1.

The board line: “The three hooks; notifications on failed and recovered with silencing, space defaults extended or replaced. From 200 design review 1: the hook point is before the finished write and on entering needs attention; it offers 222 a notification start without a run, with `base_environment` (the gate on reload notifies; 134, section 10, point 4); finding 5 holds for it too.”

Crate: `pero-engine`. The task builds on the run engine of 200 and the retries of 201, as main `e354354` has them. A statement of `tasks/200-engine-core/spec.md` is cited as “200 F2”, one of `tasks/201-engine-retries-check/spec.md` as “201 WT7”.

## 1. Scope

In scope:

- The three hooks of a workflow, `on_success`, `on_failure` and `always`: when they run, in which order, and how one command of them runs.
- The notifications of a run, `failed` and `recovered`: which change of state fires them, the silencing, the list that runs (the default commands of the space extended or replaced by the workflow), and where the state before comes from.
- The environment of a command of a hook or of a notification.
- What such a command leaves in the run folder, and what its failure does to the run.
- The interface and the decisions of the notification without a run, which 222 and 300 call. The code of it is the task 206 (section 9 and section 12).

Out of scope, each with its task:

- The code of the notification without a run: `206-engine-notify-without-run` (section 12, “Split”).
- `safe_to_restart`, resume, rerun from a step, and the engine's side of the adoption of a run after a restart: 203. This task says what a close leaves on disk and what 203 finds (sections 6 and 8).
- Cancel: 204. Section 7 says how 200 C2 and C3 apply to a command of a hook that runs, as 200 C11 asks.
- The limits and pools: 211. This task asks the gate of 200 for every command it starts.
- The stalled notification, the heartbeat and duration statistics: later waves. Nothing is built for them, and validation already rejects `notify.stalled` (101).
- The wiring in the daemon: 300.

## 2. What is merged and what this design rests on

- **Contracts.** `pero_contracts::workflow::{Workflow, Hook, Notify, NotifyMode}` with `Workflow::notify_mode()` and `Workflow::hook_timeout(&Hook)`; `pero_contracts::state::{StepKey::Entry { list, index }, CommandList}`, whose text is `on_failure.0` or `notify_failed.1`. 012 already words the state of such a command: every start of it within the run is one attempt. No contract changes for this task.
- **Validation (101).** Every entry of the five lists has a timeout of at least one second, its own or `defaults.timeout` (W5), and a list has at most 100 commands. A hook has no `retries`, no `pool` and no `grace` (011 A17).
- **Configuration (131 to 134).** `Space::notify_failed()` and `Space::notify_recovered()` are the default commands of a space, already resolved in the settings order; every default command has a timeout of its own (131 K6). `pero_config::resolve_workdir` finds a working directory; a default command that starts with `./` is relative to the source of the workflow (134 A21).
- **State store.** `RunStore::write_step_state` creates the step folder of a key that had no state (110 W8). The finished run state is the last write of a run (110 D9). `HistoryStore::list_runs` gives the runs of one workflow that follow an address, newest first (114). `CommandStore` is the place of a command without a run (117).
- **Engine (200, 201).** The run task, the start sequence and the end sequence of an attempt, the seams `StepLauncher` and `Gate`, and the four rules by which a later task adds to the engine (200, section 8).

The state store and the contracts lack nothing that this task needs. The task `025-contracts-notify-order`, which is still waiting, only words in the contracts the order that D13 takes; it is no dependency of this task.

## 3. Decisions

| # | Decision | Follows from |
| --- | --- | --- |
| D1 | **202 keeps the whole close of a run: the three hooks and the notifications of a run.** The notification without a run is the task 206. The two share nothing but the way one command is started: the notification without a run has another store interface (117), another life cycle (nothing is kept), other callers and no run, and it is off the path to 203. The notifications of a run stay here, because they are one more list of the same close, and 203 has to take the close up as a whole. Section 12 has the row and a second cut for the reviewer. | `CLAUDE.md`, “A task fits one pull request”; the board row; 231, section 7 |
| D2 | **A hook or a notification command is an attempt like that of a step.** It goes through the wrapper, in its own process group, with a timeout, the default grace, a log and a result in the run folder, and the masking of its secrets. The engine uses the start sequence and the end sequence of 200 with the key `StepKey::Entry`. | Concept, “Workflow hooks” (“They are ordinary steps with a command and a timeout that run at the end”); `CLAUDE.md` (“Every step runs through the wrapper”) |
| D3 | **The commands of a close run one at a time, in one fixed order:** the hook of the verdict (`on_success` or `on_failure`), then `always`, then the notification, and each list in the order of its entries. One sequence is simple to state, to test and to take up after a restart; hooks work on the data of the run and may build on each other; the notification comes last, so that the least time lies between the message and the finished state (K3). Assumption A2. | Concept (“run at the end”; “Every hook and every notification event is a list of commands”) |
| D4 | **A command of a close never changes the run.** The status of a run comes from its steps alone (200 F1). A command that fails, cannot start or is lost has that in its own state, and a line goes to the daemon log; the next command starts all the same. It is not retried, marks nothing as not run and never puts the run into needs attention. Assumption A4. | Concept, “Notifications” (“Entries are independent: if one fails, the others still run”); 012 (`RunStatus::Failed`: “a step failed”); 011 A17 (no `retries`) |
| D5 | **The finish close runs between the verdict and the finished write.** The finished run state stays the last write of the run, and the run keeps its marker until then. | 110 D9 and section 12; 200 F2; 200 design review 1 |
| D6 | **The attention close runs after the write of `needs_attention`, when no attempt of the run runs any more.** 200, section 8, places it “between the step state and the write of L1”. This design does not take that place, for three reasons. (1) A command that a person is told by may run for minutes: while it runs, the run would stand as `running` with a lost step, the person who reads the notification would find a run that cannot be resumed, and a daemon that dies there leaves that state for as long. With the status written first, what the notification says is what the store shows. (2) 200 L1 and its frozen cases keep “right after the write of the step”. (3) A close that runs while other attempts still run would be a second thing under way in the run task; at rest it is the same straight sequence as the finish close, and 203 has one state to take up. The price is K2: the hook and the notification wait for the attempts that still run. Assumption A6; the design reviewer may rule the other place. | Concept, “State files” (“Entering this status fires the failure hook”); 200 L1, L3, L5 |
| D7 | **The attention close runs `on_failure` and the notification, not `always`.** The run has not ended. When 203 resumes it, it ends with a finish close, which runs `on_failure` again if the run failed: the second attempt of those entries. | Concept (“Entering this status fires the failure hook”; hooks “run at the end”); 012 (“the failure hook can start twice, on entering needs attention and at the end”) |
| D8 | **An entry has a state only when it starts.** `create_run` writes none (200 R6), and the entries of a list that does not run never get one. Before its first start the engine writes the state `waiting` without an attempt: that write creates the step folder (110 W8), and the start sequence of 200 then runs as it is, with the output folder created below it. | 200, section 8, “202” (“202 writes the state first or creates the folder”); `CLAUDE.md` (“Only the daemon knows the file layout”: the store makes the folders of a run) |
| D9 | **Every entry has a timeout, and the default grace.** The timeout is `Workflow::hook_timeout`, which is the entry's own or `defaults.timeout`; a default command of a space always has its own. An entry without one does not start. A hook has no `grace` member, so the grace is `DEFAULT_GRACE`, one minute. | 200, section 8 (“Whether a hook … may run without a timeout is 202's to say”); 101 W5; 131 K6; 011 A17 |
| D10 | **The environment is that of a step and six more variables:** `PERO_SPACE`, `PERO_WORKFLOW`, `PERO_RUN_DIR`, `PERO_EVENT`, `PERO_RUN_STATUS` and `PERO_FAILED_STEP`. The concept names three of them in words. The other three are what a shared script cannot work without: the example of the concept uses one script for `failed` and for `recovered`, so the script must learn the event; a default command of the main file serves every space, and a workflow name is unique only within its space; and while a close runs, the run state on disk is not yet the verdict. An entry has an output folder of its own, like a step. Assumption A1. | Concept, “YAML format draft” (“Hooks also receive the workflow name, the failed step and the path to the run folder”); `CLAUDE.md` (“Values reach a step as environment variables with the `PERO_` prefix”) |
| D11 | **A run that fails or comes to need attention is *failing*; a run that succeeds is *ok*; every other run says nothing.** The `failed` notification fires when a run is failing and the newest earlier run of the workflow that says something was not failing, or there is none. `recovered` fires when a run is ok and that earlier run was failing. Nothing else fires. Needs attention counts as a failure: it is the state in which a person is needed most. Assumptions A5 and A7. | Concept, “Notifications” (“it fires on a state change, that is, on the first failure, then stays quiet, then fires once on recovery”); 200 A18 (“the notification on entering the status tells the person”) |
| D12 | **The state before comes from the run history of 114, read when it is needed.** No state file is added and nothing is kept in memory, so nobody writes it, a restart of the daemon changes nothing, and the answer can be derived again from the disk. The engine reads one page of one run per question, as 114 advises. The history is a new collaborator of the engine: a type parameter after `G` with the default `NoHistory`. | 012 (“The previous outcome that decides whether a notification fires comes from the run history”); 114, section 12; 200, section 8, rule 1; `CLAUDE.md` (“Every state file has exactly one writer”) |
| D13 | **The list of a notification is the commands of the workflow followed by the default commands of the space, or in the mode `replace` the commands of the workflow alone.** The key of a command is its place in that list. It is the order that 101 advises and that 220 already reports, so the key of a command in `pero check` and in a run agree and nobody has to reconcile them. | 101 A6 and section 10; 220 D7, K1; concept (“A workflow's notify block can extend that list or replace it”) |
| D14 | **The default commands are those of the space of the run, as the engine's `Spaces` holds them when the close runs.** The engine reads no configuration: `pero-config` has resolved the settings order. A default command runs in the space of the run: with its variables, its apps roots, its secrets, and for `./` the source root of the run. | `CLAUDE.md` (“Only notifications have a space default”; the settings order); 131 D13, Q10; 132 D22; 134 A21 |
| D15 | **A command of a close that left no result after its wait failed holds the finished state back.** Its wrapper may still live (200 E1), and the finished state must not be written while a wrapper of the run can write (200 F4, 113). The run is then broken like a run whose write was refused. A command without a result whose wrapper was seen to end is only lost (D4). | 200 E1, F4, Z1; 113 |
| D16 | **The gate is asked once for every start of an entry, without a pool.** A hook is “an ordinary step”, and the global limit counts concurrent steps; whether an entry takes a place of that limit is 211's to decide, behind the seam. Assumption A10. | 200 G2; concept, “Limits and pools” |
| D17 | **No secret value leaves the launch.** The rules of 200 S1 to S5 hold for an entry as they are. | `CLAUDE.md` (“Secret values never appear in YAML, state files, logs or the archive”) |
| D18 | **The public surface grows by the history parameter, four pure items for the decision and the list, one function for the environment and one error variant.** No bound of `S`, `P`, `L` or `G` gets wider, no seam trait gets a method, and `Engine::new` keeps its signature. | 200, section 8, rules 1, 2 and 4; 200 design review 1, finding 5 |
| D19 | **The notification without a run is one method of the engine for both callers**, in an `impl` block of its own whose store also is a `CommandStore`. Section 9 fixes its decisions; 206 builds it. | The board row; 134, section 10, point 4; 117 U1 to U7; 231, section 7 |

## 4. Interface

### 4.1 Types of other crates that appear

`pero_state::{HistoryStore, RunQuery, RunScope, RunPage, ListRunsError, RunFiles, StepFiles}`; `pero_contracts::workflow::{Workflow, Hook, NotifyMode}`; `pero_contracts::state::{CommandList, RunContext, RunStatus, StepKey}`; `pero_contracts::{StepId}`; `pero_contracts::api::RunRef`.

### 4.2 The engine

```rust
/// The run engine. A clone is the same engine.
pub struct Engine<S, P, L, G = Unlimited, H = NoHistory> { /* private */ }

impl<S, P, L, G, H> Clone for Engine<S, P, L, G, H> { /* … */ }

impl<S, P, L> Engine<S, P, L, Unlimited, NoHistory>
where
    S: RunStore + WorkflowStore + 'static,
    P: SecretProvider + 'static,
    L: StepLauncher + 'static,
{
    /// An engine with the gate that admits everything and the history that knows no run.
    pub fn new(
        store: Rc<S>,
        spaces: Rc<Spaces>,
        secrets: Rc<P>,
        launcher: Rc<L>,
        clock: SharedClock,
        settings: EngineSettings,
    ) -> Engine<S, P, L, Unlimited, NoHistory>;
}

impl<S, P, L, G, H> Engine<S, P, L, G, H>
where
    S: RunStore + WorkflowStore + 'static,
    P: SecretProvider + 'static,
    L: StepLauncher + 'static,
    G: Gate + 'static,
    H: HistoryStore + 'static,
{
    /// The same engine with another gate.
    pub fn with_gate<G2: Gate + 'static>(self, gate: Rc<G2>) -> Engine<S, P, L, G2, H>;

    /// The same engine with the run history that the notifications read.
    pub fn with_history<H2: HistoryStore + 'static>(self, history: Rc<H2>) -> Engine<S, P, L, G, H2>;

    /// As 200 has it.
    pub async fn start_run(&self, start: RunStart) -> Result<StartedRun, StartRunError>;
}
```

`Engine<S, P, L>` and `Engine<S, P, L, G>` name the same types as before, with `H` = `NoHistory`. `RunStart`, `StartedRun`, `EngineSettings`, `StepLaunch`, `StepLauncher`, `StartedAttempt`, `Gate`, `Unlimited`, `StartRunError` and `StepStartError` are unchanged.

### 4.3 The history that knows no run

```rust
/// The history that knows no run: every page is empty.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoHistory;

impl pero_state::HistoryStore for NoHistory {
    /// The empty page: no run, no `next`, not cut, nothing unlisted, nothing foreign.
    async fn list_runs(&self, query: &RunQuery) -> Result<RunPage, ListRunsError>;
}
```

### 4.4 The decision and the list

```rust
/// What a run says about its workflow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Health {
    /// The run succeeded.
    Ok,
    /// The run failed or needs attention.
    Failing,
}

impl Health {
    /// What a run with this status says, if it says anything.
    pub fn of(status: RunStatus) -> Option<Health>;
}

/// An event of the `notify` block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotifyEvent {
    Failed,
    Recovered,
}

impl NotifyEvent {
    /// `CommandList::NotifyFailed` or `CommandList::NotifyRecovered`.
    pub fn list(self) -> CommandList;
}

/// The event that fires when a run says `now` and the newest earlier run of its workflow
/// that says anything said `before`; `None` for `before` when there is no such run.
pub fn notify_event(before: Option<Health>, now: Health) -> Option<NotifyEvent>;

/// The commands of one event as they run: those of the workflow, and after them, unless
/// the workflow replaces the defaults, `defaults`, the default commands of the space.
pub fn notify_commands(workflow: &Workflow, event: NotifyEvent, defaults: &[Hook]) -> Vec<Hook>;

/// How many pages of the run history one look-back reads at most.
pub const NOTIFY_LOOK_BACK: u32 = 16;
```

### 4.5 The environment

```rust
/// The environment of a command of a hook or of a notification, without its secrets.
pub fn close_environment(
    path: &str,
    context: &RunContext,
    run: &RunFiles,
    entry: &StepFiles,
    list: CommandList,
    status: RunStatus,
    failed_step: Option<&StepId>,
) -> BTreeMap<String, String>;
```

`step_environment`, `base_environment`, `param_text`, `is_reserved` and `error_line` are unchanged.

### 4.6 Errors

`RunError` gets one variant (200, section 8, rule 4):

```rust
/// A command of a hook or of a notification left no result, and the wait for its wrapper
/// failed: the wrapper may still run, so the run is not finished.
#[error("the command {step} of the run {} left no result and its wrapper was not seen to end", .run.run_id)]
Unsettled {
    /// The run.
    run: RunRef,
    /// The command.
    step: StepKey,
},
```

No other error type changes. `StepStartError::NoTimeout { step }` carries the key of an entry when an entry has no timeout (CE5).

## 5. Behaviour

*An entry* is a command of one of the five lists of commands (`CommandList`), and its key is `StepKey::Entry { list, index }`. *A close* is the sequence in which the engine runs the entries that are due at one moment of a run. *The verdict* of a run is what 200 F1 gives: `failed` when a step is `failed`, `success` otherwise.

### 5.1 The close

- CL1. **The finish close.** In the state of 200 O8 and 201 WT7 (no attempt runs, no request to the gate is pending, no step is ready and none waits for its retry), in a run that neither needs attention nor is broken, the engine first takes the verdict (200 F1), then runs the finish close, then writes the finished state (200 F2). The write of F2 stays the last write of the run, and it reads the clock after the close: `ended_at` is the moment after the last entry.
- CL2. **The attention close.** In a run that needs attention, when no attempt runs any more (the state of 200 L5), the engine runs the attention close and then ends the run task with `Ok(RunStatus::NeedsAttention)`. The write of 200 L1 is not moved: it follows the write of the lost step at once, and the close comes after it, also when other attempts end in between (200 L3).
- CL3. **The lists of a finish close.** With the verdict `success`: `on_success`, then `always`, then the list of the notification that fires, if one fires (5.5). With the verdict `failed`: `on_failure`, then `always`, then the list of the notification that fires.
- CL4. **The lists of an attention close.** `on_failure`, then the list of the notification that fires. `always` does not run.
- CL5. A list runs in the order of its entries, from the index 0. Entries never overlap: an entry starts only when the end of the entry before it is written.
- CL6. While a close runs, the engine does nothing else for the run.
- CL7. A broken run (200 Z1) has no close. A write that fails inside a close breaks the run as 200 Z1 says: no further entry starts, the entry that runs is awaited and the write of its end is tried once, no finished state is written, and `end()` answers with the first error.
- CL8. A close in which no list has an entry shows nothing: no request to the gate, no write, no call of the history, no launch, no sleep. For a workflow without hooks whose notification lists are empty, every write, every request and every launch of a run is what 200 and 201 say.
- CL9. A finish close runs once for a run. An attention close runs once for a run task, whatever the number of lost steps.

### 5.2 One entry

- CE1. An entry has a state only when it starts. `create_run` gets no state for an entry (200 R6), and an entry of a list that does not run has no state, no folder and no attempt.
- CE2. The engine asks the gate for the entry (5.9) and awaits the permit.
- CE3. The number of the attempt is the number of attempts in the state of the entry plus 1. In this task it is always 1: an entry starts at most once in a run task.
- CE4. When the entry has no state in the run, the engine first writes one: the key, the status `waiting`, no attempt and nothing else. This write comes after the permit and before anything else of the start.
- CE5. Then the start sequence of 200 5.3 runs as for a step (200 A1 to A8), with these values in the place of those of a step:

  | Value | For an entry |
  | --- | --- |
  | The timeout | `workflow.hook_timeout(hook)`. `None` is the start failure `StepStartError::NoTimeout` with the key of the entry. No accepted workflow and no loaded space gives `None` (101 W5, 131 K6) |
  | The grace | `pero_contracts::workflow::DEFAULT_GRACE` |
  | The secrets | `hook.secrets`, with 200 S1 to S4: fetched in the space of the run, once per attempt, as the last check; a reserved name is a start failure |
  | The working directory | `pero_config::resolve_workdir(hook.workdir, apps_roots, source_root)` on a blocking thread, with the apps roots of the space of the run and the source root of the run (200 W1 to W5) |
  | The output folder | `StepFiles::output_dir` of the entry, created as 200 A3 says. Its parent exists since the write of CE4 |
  | The command | `hook.run`, byte for byte |
  | The environment | 5.3 |
  | The files | `RunStore::attempt_files(run, key, number)` |

  So a start that fails before the launch writes `failed` with an attempt that has the reason `start_failed`, and no `running` state (200 A7); a launch writes `running` with the invocation and the open attempt first (200 A5), and the process when the launcher names one (200 A6).
- CE6. The end of the attempt is the end sequence of 200 5.7 (E1 to E7) with `log_stop` as 200 5.11 says: the result is read once and decides. The entry is `success` when its attempt has no reason, `lost` when there is no usable result, and `failed` otherwise. The permit is dropped after that write, or after the last write of a start that failed (200 A8).
- CE7. Nothing else follows from the end of an entry. It is never written `waiting_for_retry` and never gets a `retry_at` (201 RT1 is for steps). No step and no entry is marked `not_run` (200 N1 is for steps). A lost entry does not put the run into needs attention, and 200 L1 is not applied. The verdict and the status of the run do not change.
- CE8. Whatever the end of an entry was, the next entry of the close starts. The two exceptions are a broken run (CL7) and CU1.

### 5.3 The environment

- CV1. `close_environment(path, context, run, entry, list, status, failed_step)` returns `step_environment(path, context, run, entry)` (200 V1) and exactly these six variables more:

  | Variable | Value |
  | --- | --- |
  | `PERO_SPACE` | the text of `context.space` |
  | `PERO_WORKFLOW` | the text of `context.workflow` |
  | `PERO_RUN_DIR` | `run.dir` |
  | `PERO_EVENT` | the text of `list` as a step key writes it: `on_success`, `on_failure`, `always`, `notify_failed` or `notify_recovered` |
  | `PERO_RUN_STATUS` | the text of `status` as the run state writes it |
  | `PERO_FAILED_STEP` | the text of `failed_step`, or the empty text for `None` |

  So `PERO_OUTPUT_DIR` is the output folder of the entry itself, and `PERO_INPUTS_DIR` the steps folder of the run, in which the output of the step `x` is `x/output` (200 A1).
- CV2. The engine calls it with `settings.path`, the context of the run, `RunStore::run_files(run)`, `RunStore::step_files(run, key)`, the list of the entry, and:
  - as `status`: the verdict in a finish close, `success` or `failed`; and `needs_attention` in an attention close;
  - as `failed_step`: the first step, in the order of the workflow file, whose status is `lost`; when no step is lost, the first whose status is `failed`; `None` when there is neither.
- CV3. `StepLaunch::env` of an entry is that map and one variable for every secret of the entry (200 S2). `Invocation::env` is the map without the secrets. Nothing else is in the environment (200 V5): an entry does not learn the number of its attempt, and no variable of the daemon reaches it.

### 5.4 An entry whose wrapper was not seen to end

- CU1. In a finish close, an entry that has no usable result (200 E4) after its wait answered with an error is written `lost`, and the run is then broken with `RunError::Unsettled { run, step }`, as 200 Z1 says: no further entry starts, no finished state is written, the marker stays, and `end()` answers with that error.
- CU2. In an attention close such an entry is written `lost` and the close goes on: nothing is finished there.
- CU3. An entry without a usable result whose wait answered `Ok` is written `lost` and is otherwise an entry like any other (CE7, CE8): its wrapper has ended, and the finished state is written.

### 5.5 When a notification fires

- NF1. What a run says *now*: `Health::Ok` in a finish close with the verdict `success`; `Health::Failing` in a finish close with the verdict `failed` and in an attention close.
- NF2. `Health::of`: `success` gives `Ok`; `failed` and `needs_attention` give `Failing`; `queued`, `running` and `cancelled` give `None`.
- NF3. The event that can fire is `Failed` when the run says `Failing`, and `Recovered` when it says `Ok`. Its list is NL1. When that list is empty, nothing fires and the history is not read.
- NF4. Otherwise the engine looks back (5.7) for *before*, and the event fires exactly when `notify_event(before, now)` names it:

  | `before` | `now` | `notify_event` |
  | --- | --- | --- |
  | `None` | `Failing` | `Some(Failed)` |
  | `Some(Ok)` | `Failing` | `Some(Failed)` |
  | `Some(Failing)` | `Failing` | `None` |
  | `Some(Failing)` | `Ok` | `Some(Recovered)` |
  | `Some(Ok)` | `Ok` | `None` |
  | `None` | `Ok` | `None` |

- NF5. The look-back is made once per close, when the last entry of the hooks of that close has ended, and not at all when NF3 gives an empty list.
- NF6. When the event fires, every entry of its list runs as 5.2 says, with the key `StepKey::Entry { list: event.list(), index }`, after the hooks of the close (CL3, CL4).
- NF7. The hooks are not silenced: CL3 and CL4 run them at every close, whatever the history says.

### 5.6 The list of a notification

- NL1. The list of an event is `notify_commands(workflow, event, defaults)`, where `defaults` is `Space::notify_failed()` for `Failed` and `Space::notify_recovered()` for `Recovered`, of the space of the run in the `Spaces` of the engine, read when the close runs.
- NL2. `notify_commands`: the commands of the workflow for the event are `notify.failed` or `notify.recovered` of its `notify` block, and none for a workflow without the block. With `workflow.notify_mode()` = `NotifyMode::Extend` the answer is those commands followed by `defaults`; with `NotifyMode::Replace` it is those commands alone.
- NL3. The index of an entry is its place in that answer, from 0. A command of the workflow so has the index that it has in the file.
- NL4. A default command of the space runs as every entry does (CE5): in the space of the run, with its own timeout, with a working directory that is looked up in the apps roots of that space or, for `./`, below the source root of the run, and with its secrets fetched in that space.
- NL5. The engine reads the default commands through `Space` only. It reads no configuration file and no setting.

### 5.7 The look-back

- HS1. The look-back asks the history of the engine, `HistoryStore::list_runs`, with the scope `RunScope::Workflow` of the space and the workflow of the run, `active_only: false`, `limit: 1`, and `after` = the address of the run itself at the first call.
- HS2. When the first run of the page has a `Health` (NF2), that is *before*, and the look-back ends.
- HS3. Otherwise, when the answer has a `next`, the engine asks again with `after` = that address; when it has none, *before* is `None`. A run that says nothing, a page without a run and a page that was cut are passed over in this way. A run that the page names as unlisted is passed over as well.
- HS4. After `NOTIFY_LOOK_BACK` calls without an answer, *before* is `None`.
- HS5. An error of a call makes *before* `None` and ends the look-back.
- HS6. With `NoHistory` *before* is always `None`: every failing close fires `Failed`, and `Recovered` never fires.

### 5.8 Secrets

- SC1. 200 S5 holds for an entry: a secret value is in `StepLaunch::env` and `StepLaunch::mask` and nowhere else. It is in no state document, no `Attempt::detail`, no line of the daemon log, no text of an error and not in the `Debug` text of the `StepLaunch`.
- SC2. 200 Y5 holds: the engine holds a secret value only between the answer of the provider and the call of the launcher.

### 5.9 The gate

- CG1. `Gate::step(run, key, None)` is asked once for every start of an entry, with the key of the entry and no pool, when the entry before it has ended (CL5) and not before. The permit is dropped as CE6 says.
- CG2. The run permit is held through the close, until the run task ends (200 G4).
- CG3. A run that needs attention drops its pending requests for steps and makes no new one for a step (200 G5); its attention close asks for its entries.

### 5.10 The log of the daemon

- CI1. At the level `warn` the engine logs one line for every attempt of an entry that ends with a reason: the run as 200 I2 names it, the key of the entry, the number of the attempt and the reason.
- CI2. At the level `info` it logs one line when a notification fires: the run, the event and the number of commands. At the level `warn` it logs one line when a look-back ends by HS4 or HS5, with `error_line` of the error for HS5.
- CI3. 200 I2 holds for every line: no command text, no value of a variable and no `detail`. A run that is broken by CU1 is logged as 200 Z1.3 says.

### 5.11 Discipline of the code

- CD1. 200 Y3 holds: the engine touches the file system in two places only, the output folder and the lookup of `pero-config`. Everything else goes through the store, the read of the history included.
- CD2. A close runs in the run task. The engine starts no task and no thread for it, sets no timer and awaits no sleep (201 DS2 holds); nothing of this task calls a `StopFn` (200 Y2).
- CD3. 200 Y6 holds: an engine that drives no run holds nothing but the values it was built with; the history is one more of them. The states of the entries of a close are freed with the run task.
- CD4. The engine reads the run history through `HistoryStore::list_runs` and in no other way, and keeps nothing of an answer beyond the look-back that asked.

### 5.12 The statements of 200 and 201 that this task changes

| Statement | As it is | With this task |
| --- | --- | --- |
| 200 O8 | The run task finishes the run when nothing runs, nothing is pending and nothing is ready | The finish close comes between the verdict and the finished write (CL1) |
| 200 F2 | The engine reads the clock and writes the finished state | After the close; it stays the last write (CL1) |
| 200 F4 | Every attempt that a wrapper got has ended with a result, and a run with an attempt that has none is not finished | And an entry without a result whose wrapper was seen to end does not hold the finished state back (CU3); one whose wait failed does (CU1) |
| 200 L2, G5 | A run that needs attention starts nothing and makes no request | Nothing of a step; its attention close starts its entries and asks for them (CL2, CG3) |
| 200 L5 | When no attempt runs any more, the run task ends | The attention close runs first (CL2) |
| 200 R6 | No state for a hook or a notification command at the creation | Unchanged; the first state of an entry is written at its first start (CE4) |
| 200 A2, A4 | The timeout and the grace of `Workflow::step_settings` | For an entry CE5 |
| 200 A3 | The step folder exists since `create_run` | For an entry since the write of CE4 |
| 200 E4, L1 | A lost attempt makes its step `lost` and the run `needs_attention` | For a step. An entry is `lost` and the run is unchanged (CE7) |
| 200 N1 | A failed step marks the steps that need it | For a step. An entry marks nothing (CE7) |
| 200 G2 | `Gate::step` once per attempt, with `step.pool` | For an entry without a pool (CG1) |
| 200 I1 | What is logged at which level | And CI1, CI2 |
| 200 Y6 | What a run task holds | And the states of the entries of its close (CD3) |
| 201 RT1 | A failed attempt is retried while the step has an attempt left | For a step. An entry is never retried (CE7) |

For a workflow without hooks in a space without default notifications, and for every workflow whose lists are empty, nothing of this table shows (CL8). No workflow of the frozen targets of 200 and 201 has a hook or a `notify` block, and the space of their fixture has no default notification (201 TH11), so those tests stand as they are.

## 6. The writes of one run, with a close

The rows 1 to 8 are those of 200 section 6. A run whose steps have ended then writes:

| # | Writer | What |
| --- | --- | --- |
| 9a | Engine | Run state `needs_attention`, after a lost attempt, as 200 has it. The close of that run follows when no attempt runs any more |
| 10 | Engine | For every entry of the close, one after the other: the state `waiting` (first start only), the state `running` with the invocation and the open attempt, the state with the process, the state with the end of the attempt |
| 11 | Wrapper | The log and the result of each of those attempts, in the step folder of the entry |
| 12 | Engine | The finished run state, after a finish close. It is the last write |

Every write is a whole document through the store, which writes a temporary file and renames it. The engine stays the one writer of the run state and of the step states; the wrapper writes the result and the log.

What a daemon that died leaves behind, in addition to the tables of 200 and 201. This task builds no recovery: the recovery is 203 and 212.

| The daemon died | On disk | What can be concluded |
| --- | --- | --- |
| Before the first write of a finish close | The run `running`, every step `success`, `failed` or `not_run`, no state of an entry | The verdict can be taken again (200 F1), and the whole close is due |
| Before the first write of an attention close | The run `needs_attention`, no state of an entry | The attention close is due, when no attempt of the run is open |
| After the `waiting` write of an entry | The entry `waiting` without an attempt | It did not start |
| After the `running` write of an entry | An open attempt, with or without a process, with or without a result | As for a step: the rows “After 3” to “After 6” of 200 section 6, and RC1. Its end is recorded without a retry and without needs attention (CE7) |
| Between two entries | The entries before are ended; those after have no state | The entries without a state in the lists of the close are due. Which notification list is due is decided again from the history (5.5) |
| After the last entry, before the finished state | The run `running`, every entry of the close ended | The finished state can be written |
| After CU1 | The run `running`, an entry `lost` | Before the finished state is written, `pero_wrapper::wrapper_is_alive` of the process of that attempt says whether its wrapper is gone |

With this task alone, a daemon that is restarted in the middle of a hook does nothing about it: the wrapper and its command run to their end and write their result (200 Z6), the run keeps its marker and the status it had on disk, no further entry starts, and nothing is finished until the adoption of 203 and 212 takes the run up.

## 7. Cancel: what binds 204, and what is proposed to it

This task builds none of this. 200 C11 asks it to say how 200 C2 and C3 apply to a hook that runs.

Binding:

- HC1 (C3). An entry that runs has a wrapper and a `StopFn`: a cancel stops it through that handle, once, as it stops the attempt of a step.
- HC2 (C2). From the cancel request on, no further entry starts, and a request to the gate for an entry is dropped.
- HC3 (C7, C8). The state `cancelled` is written only when the wrapper of the entry that ran has ended and its end is recorded; for an entry that is `lost`, `pero_wrapper::wrapper_is_alive` of its process decides, as for a lost step.

Proposed to 204, which confirms or changes them in its own design:

- HC4. A cancelled run has no verdict: it runs neither `on_success` nor `on_failure`, and no notification fires for it (NF2 gives it no `Health`, so it also changes nothing for the runs after it).
- HC5. Whether a cancelled run runs `always` is 204's to decide; if it does, those entries are the only close of that run, and they run before the write of `cancelled`.
- HC6. A cancel that comes while a finish close runs ends the run as `cancelled` (200 C7), whatever the verdict was.

## 8. What other tasks get

The four rules of 200 section 8 stay. This task uses rule 1 (the parameter `H`) and rule 4 (the variant `Unsettled`).

**203.** What it finds and may rely on:

- The close is one sequence that a run at rest enters. A run that 203 drives again, after a resume or an adoption, comes to the same two states, and the same close runs there. 203 adds no second way to run a hook.
- `safe_to_restart` decides whether a lost step leads to needs attention at all. Only a run that does enter the status has an attention close.
- A resumed run ends with a finish close. Its `on_failure` entries then get their next attempt, by CE3; the attempts of the attention close stay in the state.
- For the notification of a run that was in needs attention, *before* is `Failing` and no look-back is made: the run itself has already counted as a failure, whether or not its notification fired. So the end of a resumed run never fires `Failed`, and a success fires `Recovered`. This is proposed to 203 as the reading of NF4 for a resumed run; `notify_event` takes the value.
- Section 6 for what a daemon that died in a close leaves. An entry is due when it has no state; in the finish close of a resumed run an `on_failure` entry is due when none of its attempts started after the last resume request (`RunRequest::at`). An open attempt of an entry is settled like that of a step, with RC1, and ended by CE6 and CE7.
- After CU1, and for every `lost` attempt of an entry, `wrapper_is_alive` before the finished state is written (200 E1).
- The default commands of the space are those of the configuration of the daemon that runs the close (NL1), so a close that is taken up after a restart with another configuration may have another list, and a key then names another command than before the restart (K7).

**204.** Section 7.

**205.** Nothing changes for the result check: an entry has no `check`, and the close starts after the last step state, whichever task wrote it.

**206.** Section 9.

**211.** The gate is asked once for every start of an entry, with a `StepKey::Entry` and no pool (CG1). Whether such a request takes a place of the global limit is 211's to decide. A gate that makes an entry wait holds the run in its close, with its run permit (CG2), so the next run of the workflow waits or is skipped for that long. The attention close asks too (CG3); 200 A18 stands as it is.

**210, 212.** A run in its close is an active run: its marker stays until the finished state. After a restart 212 starts the adoption of 203.

**222.** It calls the method of section 9 once 206 is merged. Until then its design can rest on the decisions NR1 to NR10.

**223.** The preflight lists the notification commands in the order of NL2 already (220 K1). Nothing changes.

**300.** It builds the engine with `with_history(Rc::clone(&store))`, the one `FileStore` of the daemon. Without that call the engine has `NoHistory`, and every failed run notifies (HS6, K9). The system space needs nothing special: it is an ordinary `Space` (142) whose two lists are what the daemon gave it (231 D18), and the built-in workflow has no `notify` block, so a failed run of `system/prune` runs those commands once (NF4, NL2). For a refused built-in definition 300 may call the method of section 9 with the system space.

**303, 304, 151 to 153, 161.** The views show the state of an entry under its key, as 013 defines it; its log is read by the key and the number of the attempt (112).

## 9. The notification without a run (the task 206)

This section is the input of the task `206-engine-notify-without-run`. Its designer settles the names and the signature; the decisions NR1 to NR10 are fixed here, once, for its two callers: the gate on reload (222; concept, “When a workflow fails the check on reload, the daemon sends the space's default failed notification. The rejected file's own notify block is not used”) and the refusal of the built-in definition at the start of the daemon (300; 231, section 7).

The shape that this design proposes:

```rust
impl<S, P, L, G, H> Engine<S, P, L, G, H>
where
    S: RunStore + WorkflowStore + CommandStore + 'static,
    /* P, L, G, H as in 4.2 */
{
    /// Runs the default `failed` commands of a space for something that is no run.
    pub async fn notify_failed(&self, notice: Notice) -> Result<NoticeReport, NoticeError>;
}

/// What is reported: built with `Notice::new(space, text, entropy)`, then
/// `.workflow(name)` and `.source_root(root)` where the caller knows them.
pub struct Notice { /* private */ }
```

It is an `impl` block of its own, so the bound of `S` in 4.2 does not get wider and the stand-ins of the frozen tests need no `CommandStore`.

- NR1. The caller passes the space, one line of text that says what happened, and, where it knows them, the name of the workflow and the source root. For the gate on reload the source root is the root of the rejected file (134, section 10, point 4). The text holds no secret value; the caller makes it.
- NR2. The commands are `Space::notify_failed()` of that space and nothing else: no `notify` block of any workflow is read. An empty list is no error: nothing runs.
- NR3. Each command runs through the wrapper in a place of `CommandStore`, by the rules 117 U1 to U7: an id from the clock and the entropy of the caller, the key `StepKey::Entry { list: NotifyFailed, index }` with the index in the default list, the attempt 1.
- NR4. The timeout is the command's own, and a command without one does not start; the grace is `DEFAULT_GRACE`; the working directory is looked up with `resolve_workdir(hook.workdir, space.apps_roots(), source_root)` on a blocking thread; the secrets are fetched in that space, with 200 S1 to S5.
- NR5. The environment is `base_environment(settings.path, space.vars())` and, in addition, `PERO_SPACE`, `PERO_WORKFLOW` (the empty text when the caller gave none), `PERO_EVENT` = `notify_failed`, and one variable with the line of NR1. The variables that name a run are not set to a made-up value. The name of the new variable, and whether the run variables are set to the empty text so that one script can serve both kinds of notification under `set -u`, is 206's to decide.
- NR6. The commands run one at a time, in the order of the list, and the failure of one does not keep the next from starting.
- NR7. When a wrapper has ended, the engine reads the result once and removes the place, on every path; the work runs in a task of its own, so a caller that is dropped leaves no place behind (117 U6).
- NR8. Nothing is kept: no state document, no log. The answer names, for every command, its key and how it ended; the engine logs a failed command at `warn`. What a person sees of such a notification is what the caller writes to the daemon log (117 CA1).
- NR9. There is no gate and no history: nothing here is a run. The engine does not silence: 222 decides that a state that lasts is reported once and not at every check.
- NR10. An unknown space is the one error of the call. Everything that goes wrong with one command is in the answer.

## 10. How it is tested

### 10.1 Two targets

- `tests/acceptance/tests/engine_hooks/`: the engine in the test process with the stand-ins of 200 9.3, a `ManualClock`, and as the history the `FileStore` of the fixture or a recording stand-in around it. The pure functions of 4.4 and 4.5 are called directly. It starts no process.
- `tests/acceptance/tests/engine_hooks_real/`: the engine in the test process with `pero_acceptance::launcher(&sandbox)`, as `engine_core_real` has it, and the `FileStore` as the history.

Every test is `#[tokio::test(flavor = "local")]`, or a plain `#[test]` for a case that awaits nothing.

### 10.2 The harness

- TK1. 200 H2 and H3 hold: a test of `engine_hooks` awaits only through `within` and never calls `poll_until`; a test of `engine_hooks_real` waits for a state that a real process brings with `poll_until`, and for a future with `within`.
- TK2. **What the acceptance test author may add under `tests/acceptance/`:** the two folders `tests/engine_hooks/` and `tests/engine_hooks_real/`, each with its `main.rs` and the modules that it declares. Nothing else changes: no file of the harness in `src/`, no entry of `Cargo.toml`, no file of another target.
- TK3. A target may take the frozen file `tests/engine_core/support.rs`, or `tests/engine_core_real/support.rs`, in as a module with `#[path]`, unchanged, with `#[allow(dead_code)]` on that one `mod` line, as 201 TH3 allows; or it may have a file of its own. What the frozen files lack is added in a module of the new target:
  - Their helpers that take the name of a step (`key`, `launch`, `step_writes`, `end`, `end_with`, `stored_step`, `step_files`, `attempt_files` and the like) build a `StepKey::Step` and do not serve an entry. For an entry the new module reads `launches()` and `events()` of the fixture, which hold every launch and every write with its key, and asks the store with a `StepKey::Entry`. `Event::name()` and `end_without` take an entry as they are: the name of a write of an entry is its key and its status, such as `on_success.0 running`, and `end_without("on_success.0", s)` ends the wait of that entry.
  - `started`, `refused` and `one_step_run` of the frozen file take an engine without a history. The new module has its own for an engine with one.
  - `Fixture::with_space_file` gives the space `demo` a space file, and so its default notifications.
- TK4. “The entry `k` ends with E at T0 + s s” means: the test writes the result `{ format, run_id, step: k, attempt: n, started_at, ended_at: T0 + s s, exit: E }` to `result_file` of the `StepLaunch` of that entry, as the wrapper would, with one rename; sets the clock to T0 + s s; and ends the wait of `k`.
- TK5. “An earlier run P(s, X)” means: a run of `demo/w` whose id is that of T0 − s s with the entropy 7, created through the `FileStore` of the fixture with `create_run` (the documents of the run of the fixture with `run_id` and `started_at` changed), and then written once with `write_run_state` and the status X, with `ended_at` one second after its start when X is a finished status. No event of the fixture records it.
- TK6. The recording history is a stand-in of the new target: it implements `HistoryStore`, passes every call on to the `FileStore`, keeps every `RunQuery` it got, and can be told to answer the next call with `ListRunsError::NotAFolder`.
- TK7. No test waits for real time (201 TH5), and where a case says that something does not happen, the test waits for the last event that the case expects, gives the runtime 32 turns and compares (201 TH6).
- TK8. Every secret value of a test is made up and holds the text `not-real`. No case depends on a permission that root ignores.
- TK9. 200 Q1 to Q7 hold for `engine_hooks_real`. Every command of a case ends by itself at once; no command sleeps, and the product sends no signal.
- TK10. A tree with unfinished code of this crate runs `cargo test -p pero-engine --lib` and `cargo test -p pero-acceptance --test engine_hooks` only (200 Q6).
- TK11. No workflow of the two targets has a `check` or `safe_to_restart`: 205 and 203 change what such a workflow does, and these tests are frozen. No case resumes, adopts or cancels a run.

### 10.3 Unit tests

The developer's tests in `pero-engine` cover what the acceptance tests cannot reach from outside: CU1 and CU2, which need a wait that fails; `NoTimeout` for an entry, which needs a workflow that no check has seen; the pages of the look-back with a scripted history (a page that was cut, a page without a run, the end of the list); the choice of the failed step; the lines of CI1 and CI2; and that the result of an entry is read once. A unit test that pins an order which no statement gives says so in a comment.

## 11. Files and dependencies

The task owns `crates/pero-engine`: everything under `src/`. It changes no other crate.

**No dependency is added.** `crates/pero-engine/Cargo.toml` and `Cargo.lock` stay as main has them: `pero-state` already is a dependency, and `HistoryStore` is one of its traits.

Under `tests/acceptance/` the acceptance test author adds exactly what TK2 lists.

## 12. Size, split, and for the board

**Size.** About 550 lines of product code, 400 of unit tests and 1 500 of acceptance tests, in one crate: the close and one entry (about 300), the decision, the list and the look-back (about 150), the environment, the history parameter and the error (about 100). It is one pull request.

### Split

| Id | Scope | Crate | Depends on |
| --- | --- | --- | --- |
| `206-engine-notify-without-run` | The default `failed` notification of a space for something that is no run, by section 9 of this file: one method of `Engine`, in a place of `CommandStore`, with `base_environment`; for the gate on reload (222) and for the refused built-in definition (300) | `pero-engine` | 202, 117 (merged) |

With it, 222 depends on 206 where it now names 202, and 300 reaches 206 through 222.

**A second cut, not proposed.** If the design reviewer finds 202 too large, the cut is between the hooks (5.1 to 5.4, 5.9) and the notifications of a run (5.5 to 5.7 with the parameter `H`), as `207-engine-notify-runs`, depending on 202. It would touch the same sequence as 203, so it would have to merge before the development of 203 starts. That is the reason it is not proposed.

**For the board.**

- Row 203: section 8, “203”.
- Row 204: HC1 to HC3 bind; HC4 to HC6 are proposals (section 7).
- Row 211: section 8, “211”.
- Row 222: it depends on 206; NR1 to NR10.
- Row 300: `with_history` (section 8, “300”).
- Row 025: still a wording task of the contracts; nothing here waits for it.

## 13. Answers to the notes that earlier tasks left

- **200 design review 1: “the hook point is before the finished write”.** CL1: between the verdict and the write of 200 F2, which stays the last write.
- **200 design review 1 and 200, section 8: “on entering needs attention between the step state and the write of L1”.** CL2 and D6: after the write of L1, when no attempt runs any more. The deviation and its three reasons are in D6; A6 puts it before the person, and the design reviewer may rule the other place.
- **200 design review 1: “it offers 222 a notification start without a run, with `base_environment`”.** Section 9 fixes it; the task 206 builds it (D19).
- **200 design review 1, finding 5.** D18: the history is a type parameter after `G` with a default and `with_history`; no bound of `S`, `P`, `L` or `G` is wider; no seam trait gets a method; `Engine::new` keeps its signature. The prototype of this design type-checked the frozen targets `engine_core` and `engine_retries` against an engine with the fifth parameter (section 16).
- **200, section 8, “202”.** The state is written first (CE4). The variables that only a hook gets are added to the result of `step_environment` (CV1). No entry runs without a timeout (CE5). “Recovered” uses the history by rule 1 (D12). 200 C11: section 7.
- **201, section 8, “202”.** An entry has no retry (CE7); the close starts only when no step waits for its retry (CL1), so it fires once, after the last attempt of the last step, and nothing fires when a step becomes `waiting_for_retry`.
- **101, section 10, and its design review 1, finding 7: who reconciles the notification key if the space defaults come first.** Nobody has to: the commands of the workflow come first (D13, NL2, NL3), as 101 advised and as 220 D7 reports them. 025 words that order in the contracts.
- **110, section 12.** The finished run state is the last write; the states of the entries are written before it; the run keeps its marker through the close (CL1). The path of the run folder for hooks is `RunFiles::dir` (CV1).
- **114, section 12.** The run before is a page of one workflow with `after` = the address of the run and the limit 1 (HS1). The engine follows `next`, which covers a page that was cut, and passes over an unlisted run (HS3). It keeps nothing in memory and adds no file (D12).
- **The state before, as the launch of this design asked: where it comes from, who writes it, what a restart does.** From the run states that the history lists; no one writes anything for it; a restart changes nothing, and a close that is taken up again asks again (section 6).
- **134, section 10, point 4.** For a default notification of a space the source root is that of the run (NL4). For the notification of the gate on reload it is the root of the rejected file (NR1).
- **012.** “The previous outcome … comes from the run history”: D12. “The failure hook can start twice”: D7 and CE3.
- **117 U1 to U7.** NR3 and NR7.
- **231, sections 3, 5 and 7.** The system space gets only default commands that name no secret; that is decided in 231 and 142, and the engine treats the system space as every space (section 8, “300”). The notification for a refused built-in definition is the second caller of section 9.
- **For 203 and 204.** The status needs attention itself is 200's and, with `safe_to_restart`, 203's. This task has the close on entering it (CL2). What 203 and 204 get is in sections 7 and 8.

## 14. Known limits

- K1. While a close runs, the run is `running` on disk (or `needs_attention`), with its marker. A hook that runs for an hour keeps the run active for that hour, and the run keeps its place among the runs of its workflow.
- K2. The attention close waits for the attempts of the run that still run (D6). A step that runs for an hour beside a lost step delays the failure hook and the notification by that hour.
- K3. A notification command runs before the finished state is written. A command that itself reads the run finds it `running`, and with `max_runs: 1` a rerun that it asks for while it runs meets a run that is still active. A command that waits for the end of its own run waits until its timeout.
- K4. With several runs of one workflow at the same time (`max_runs` above 1), the order of the history is that of the run ids, which is the order of the starts. A run that started earlier and ends later is passed over while it runs, so a notification can be sent twice or left out.
- K5. The history is the run folders. When the cleanup has removed the runs of a workflow, the next failure notifies again, and a recovery after every failing run was removed is not reported.
- K6. A look-back that finds no run with a `Health` within `NOTIFY_LOOK_BACK` pages answers as if there were none (HS4): after a long row of cancelled runs a failure notifies, and a recovery does not.
- K7. The default commands are read when the close runs (NL1). A close of one run that is split by a restart with another configuration may give one key to two commands.
- K8. A failed hook shows in its own state and in the daemon log only. Nothing tells a person that a hook failed unless they look.
- K9. An engine that was built without `with_history` notifies at every failure and never reports a recovery (HS6).
- K10. After CU1 the run stays `running` with its marker and is driven by nobody until the daemon is restarted, as after a refused write (200 A10).
- K11. An entry whose wrapper was killed leaves no result and is `lost` (CU3); its command may still run when the finished state is written. It can write into its output folder and nowhere else in the run.

## 15. Assumptions

Each is also in `docs/open-questions.md` under `## 202-engine-hooks-notify`. **For the person** marks those that change what a user sees.

- A1. The six variables of a hook and their names (D10, CV1). The concept names three in words and gives no name. **For the person.**
- A2. The order of a close: the hook of the verdict, `always`, the notification; one command at a time (D3). **For the person.**
- A3. A run is finished only when its hooks and its notifications have ended; until then it is `running`, and `ended_at` is the moment after the last of them (CL1, K1, K3). **For the person.**
- A4. A hook or a notification command that fails changes nothing of the run (D4, K8). **For the person.**
- A5. Needs attention counts as a failure for the notifications: entering it fires `failed` when the workflow was not failing before; the later end of that run does not fire `failed` again, and a success after a resume fires `recovered` (D11; section 8, “203”). **For the person.**
- A6. On entering needs attention the failure hook and the notification run after the status is written and when no attempt of the run runs any more; `always` does not run there (D6, D7, K2). **For the person.**
- A7. The state before comes from the run history: every run of the workflow counts, whoever started it; a cancelled run is passed over; what the cleanup removed is forgotten (D12, K5). **For the person.**
- A8. Runs of one workflow that overlap are ordered by their start (K4). **For the person.**
- A9. One look-back reads at most 16 pages (HS4, K6).
- A10. The gate is asked for every entry, without a pool; whether an entry counts against the global limit is 211's (D16).
- A11. A hook has the default grace of one minute; the timeout of a default command is its own (D9).
- A12. An entry has a state only when it starts, and its first state is `waiting` (D8).
- A13. `PERO_FAILED_STEP` names the first lost step, else the first failed step, in the order of the file, else nothing (CV2).
- A14. The default commands of the space are read when the close runs, not when the run is created (D14, K7).
- A15. An entry without a result whose wait failed holds the finished state back; one whose wrapper was seen to end does not (D15).
- A16. In the mode `replace` a workflow replaces the default commands of both events, also of an event for which it names no command; `notify: {mode: replace}` so silences the defaults for that workflow (NL2; 220 K1).
- A17. The split: the notification without a run is the task 206 (D1, D19).

## 16. Verified and not verified

Verified, in a scratch copy of the tracked tree of main `e354354` (`notes.md` has the commands):

- The engine with a fifth type parameter `H = NoHistory` and `with_history` type-checks, with its own unit tests (`cargo check -p pero-engine --all-targets`), and the frozen targets `engine_core` and `engine_retries` type-check against it unchanged (`cargo check -p pero-acceptance --test engine_core --test engine_retries`). The 59 unit tests of `pero-engine` pass against it.
- A look-back of the form of HS1 to HS3 over a real `FileStore`: no run before the first run; `Failing` after a failed run, asked while the next run was active; a running run is passed over through `next`; `Ok` after a success.
- An earlier run that is seeded as TK5 says, the documents of a run with the id and the start changed, created through the `FileStore` with `create_run` and written once, is found by that look-back with one call when its status is `failed`, `needs_attention` or `success`; a `cancelled`, a `running` and a `queued` run are each passed over with one more call. One cancelled run with nothing before it took one call.
- The bound of HS4 with that look-back: fifteen cancelled runs before a failed one are answered `Failing` by the sixteenth call, and sixteen cancelled runs are answered with none after sixteen calls (case 26).
- The first `write_step_state` for the key `on_failure.0` creates the step folder, the output folder can then be created with one `create_dir`, and the files of the attempt lie below the step folder.
- Every workflow text and every space file of `test-cases.md` is read by `pero_workflow::check_bytes` and by `Config::load` with `Spaces::load` of main, with the modes and timeouts that the cases expect.

Not verified:

- U1. The close itself was not built: no case of `test-cases.md` was run as a test.
- U2. The frozen targets were type-checked, not run, against the prototype, and the targets with a real wrapper were neither built nor run.
- U3. The `impl` block of section 9 with the wider bound of `S` was not compiled; it is reasoned from the language.
- U4. Nothing ran on Linux.
- U5. How the wrapper writes a masked value in a log was not looked at; the real case asserts only that the value is absent.
- U6. That `Fixture::with_space_file` of the frozen support and `Real::with_space_file` take the space files of the cases was read, not run; the scratch test loaded the same texts through a folder layout of its own.
- U7. The earlier runs of TK5 were seeded in the bench of the unit tests, from the `NewRun` that the engine had built. That the helpers of the frozen support (`run_state`, `context`, `waiting`, `text`) give the acceptance test author the same documents was read, not run.
- U8. The number of calls of a look-back is what the `FileStore` of main answers today. The cases compare it only where an outcome rests on it (case 19, rows 1 to 13; cases 22, 25, 26 and 27).
