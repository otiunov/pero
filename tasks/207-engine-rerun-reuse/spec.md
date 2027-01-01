# 207-engine-rerun-reuse: specification

Design iteration 1.

## 1. Scope

The board row:

> Rerun from a step with reused steps: a new run of the current accepted version from an earlier run, with its interval, `run_attempt` + 1 and the trigger `rerun`; which steps are reused and get `reused_from`; the output of a reused step reachable under `PERO_INPUTS_DIR` of the new run (200 design review 1, finding 12; 110 and 113, notes for 203: nothing is copied, and the cleanup does not look at `reused_from`); which run can be the base and which parameter values and source root the new run gets (013, 032). Input: section 9 of the 203 specification, the notes for the designers of 207 and 208; 203 already reads `reused` as a need that is met (TU8) and does not check the output of a reused step at an adoption (K9). Depends on 203. 304 depends on it.

In scope, all in `pero-engine`:

- `Engine::rerun`: the one call that creates a rerun and starts its run task, with `Rerun` and `RerunError`.
- The rule for the base, the rule for reused steps, and the documents of the new run.
- The link that makes the output of a reused step reachable, and the check of it at the start of a step.

Out of scope:

- The API command `run_rerun`, its access check, its answer texts and the limit on parallel runs: 304 and 211. Section 9 has the words for their rows.
- Resume (208), cancel (204), the result check (205).
- Any change of a contract, of the store or of the cleanup. None is needed (section 12).
- Run for a period and comparing two runs (`docs/later.md`): nothing is built, and nothing here stands in their way: a rerun is one run of one interval.

## 2. Decisions

| # | Decision | Follows from |
| --- | --- | --- |
| D1 | A rerun is a method of its own, `Engine::rerun`, and not a constructor of `RunStart`: it reads an earlier run, and its refusals are others than those of a start and map to other API answers. 200 section 8 proposed a constructor; rule 2 of that section allows a new method. | 013 section 7, row `run_rerun`; 200 section 8 |
| D2 | The base is a finished run (`success`, `failed`, `cancelled`) of the same space and workflow. A run that is `queued`, `running` or `needs_attention` is refused. | Concept, “Rerun from a step”: “based on an old run”; 159 D8, RR5, RR6; 203 section 9, note for 207 |
| D3 | The new run is of the current accepted version, read and checked at the call as `start_run` does. The copy of the base is never read. Steps are matched by their id. | Concept: “The new run takes the current YAML version”; `CLAUDE.md`: runs start from the accepted copy |
| D4 | The reuse rule is the wider one of 203's note: the chosen step, every step without a usable result in the base, and every step that needs one of those run again; the rest is reused. Assumption A1. | Concept: “reruns the chosen step and all steps after it”; 203 section 9 |
| D5 | `reused_from` names the run whose folder holds the output: the base for a step that succeeded there, and the run that the base itself names for a step that the base reused. No chain of runs is ever followed. | Contract 012, `StepState::reused_from`; 203 section 9 |
| D6 | A result whose output folder is gone is no result: the step runs again. A run that is gone is no base. | 113 D22, A10 and its note for 203; assumption A2 |
| D7 | `run_attempt` is that of the base plus 1, the interval is that of the base, the trigger is `rerun` with the base and the step. | Contract 012, `RunContext::run_attempt`, `interval`, `Trigger::Rerun`; concept |
| D8 | Parameters: a value that the caller gave the base is carried when the current version still declares the parameter and takes the value; everything else gets the default of the current version. A carried value that the current version refuses refuses the rerun. Assumption A3. | Concept (silent); 159 A7 and its note for the person; 013 Q9 (a rerun request has no `params`) |
| D9 | Source root, version, hash, copy and the variables of the space are those of the moment of the rerun, exactly as for `start_run`. | 032 (`RunContext::source_root`); 200 R3, R5, R11 |
| D10 | Nothing is copied. The run task makes one symbolic link per reused step, at the place of the step's output folder in the new run, to the output folder of the run in `reused_from`. | 200 A1, D13; 110 note for 203; 113 A10, choice (c) not taken; 203 section 9 |
| D11 | A step that names a reused step in its `needs` and cannot open that output as a folder fails at its start, with a reason that says so. | 113 A10 as the person confirmed it: “fail the step with a reason that says so”; assumption A8 |
| D12 | `adopt` is unchanged. Every run task makes the links that are missing, so a rerun is taken up after a restart at every point. 203 TU8 and K9 stand. | 203 AD10, TU8, TU10, K9 |
| D13 | The run context is the audit record of a rerun (`started_by`, `trigger`). The engine writes no audit event. | 111 D14, A9; 200 section 8, “304” |
| D14 | The gate is asked as for every run: `Gate::run` once, `Gate::step` for every attempt that starts. A reused step asks for nothing. The overlap rule and the limit are decided by the caller before the call, through the seam of 200 R9. | Concept: “limits, pools and history apply”; 200 D24, R9 |
| D15 | The close is that of every run. A notification fires by 202 HS1 with the rerun at its place in the order of run ids, which is its creation time. Assumption A5. | 202 NF1 to NF5, HS1 |
| D16 | A step of the base whose wrapper still runs is not started by a rerun: the call is refused. Assumption A7. | `CLAUDE.md`: steps survive a restart; concept, needs attention; 204 design (read only, not approved): GU3, KL5, KL9 |
| D17 | No new dependency, no new member of `Engine`, no new type parameter, no change of a seam. | `CLAUDE.md`, lightness budget; 200 section 8 |

## 3. Words

- *The base*: the run that `Rerun::new` names. *The new run*: the run that `rerun` creates.
- *The current version*: what `WorkflowStore::accepted_workflow` answers at the call, checked with `pero_workflow::check_bytes`.
- *A step* is a step of the current version unless the text says otherwise. *The state of a step in the base* is the step state of the base whose key is `StepKey::Step` of the same id, if the base has one.
- *The origin* of a reused step: the run in its `reused_from`.
- `OUT(R, x)`: `RunStore::step_files(R, StepKey::Step(x)).output_dir`.

## 4. Interface

All in `pero-engine`, exported from the crate root: `Rerun`, `RerunError`. `StepStartError` gets one variant.

```rust
/// The rerun of one run from one step.
#[derive(Debug, Clone)]
pub struct Rerun { /* private */ }

impl Rerun {
    /// A rerun of the run `base` from the step `from_step`, asked for by `started_by`.
    /// `entropy` is the random value of the run id, as in `RunStart`.
    pub fn new(base: RunRef, from_step: StepId, started_by: Actor, entropy: u32) -> Rerun;
}

impl<S, P, L, G, H> Engine<S, P, L, G, H>
where
    S: RunStore + WorkflowStore + 'static,
    P: SecretProvider + 'static,
    L: StepLauncher + 'static,
    G: Gate + 'static,
    H: HistoryStore + 'static,
{
    /// Creates the rerun of a finished run and starts driving it. Must be called on the
    /// local runtime.
    pub async fn rerun(&self, rerun: Rerun) -> Result<StartedRun, RerunError>;
}
```

The bounds are those of the block that holds `start_run`; section 8 says what 205 adds to them. `StartedRun` is the type of 200: `summary()`, `run_ref()`, `end()`.

```rust
/// Why a rerun was not started.
#[derive(Debug, thiserror::Error)]
pub enum RerunError {
    #[error("the space {space} is not known")]
    UnknownSpace { space: SpaceName },
    #[error("the workflow {workflow} has no accepted version in the space {space}")]
    NoWorkflow { space: SpaceName, workflow: WorkflowName },
    #[error("cannot read the accepted workflow {workflow} of the space {space}")]
    ReadWorkflow { space: SpaceName, workflow: WorkflowName, #[source] source: Box<ReadWorkflowError> },
    #[error("the accepted copy of the workflow {workflow} of the space {space}, version {version}, is not valid")]
    Workflow { space: SpaceName, workflow: WorkflowName, version: u32, #[source] source: Box<FileError> },
    #[error("the workflow {} of the space {} has no run {}", .run.workflow, .run.space, .run.run_id)]
    NoRun { run: RunRef },
    #[error("cannot read the documents of the run {}", .run.run_id)]
    ReadBase { run: RunRef, #[source] source: Box<ReadStateError> },
    #[error("the workflow {workflow} has no step {step}")]
    NoStep { workflow: WorkflowName, step: StepId },
    #[error("the run {} of the workflow {} is not finished and cannot be the base of a rerun", .run.run_id, .run.workflow)]
    NotFinished { run: RunRef, status: RunStatus },
    #[error("the run {} has no run context", .run.run_id)]
    NoContext { run: RunRef },
    #[error("the run {} of the workflow {} has the largest run attempt and cannot be the base of a rerun", .run.run_id, .run.workflow)]
    LastAttempt { run: RunRef },
    #[error("the step {step} of the run {} still runs and cannot be started by a rerun", .run.run_id)]
    StepAlive { run: RunRef, step: StepId },
    #[error("the value that the run {} has for the parameter {name} is refused by the current version of the workflow {}", .run.run_id, .run.workflow)]
    Param { run: RunRef, name: ParamName, #[source] source: Box<ParamValueError> },
    #[error("cannot create a run of the workflow {workflow} of the space {space}")]
    Create { space: SpaceName, workflow: WorkflowName, #[source] source: Box<CreateRunError> },
    #[error("no free run id for the workflow {workflow} of the space {space} after {tried} tries")]
    IdsTaken { space: SpaceName, workflow: WorkflowName, tried: u32 },
}
```

In every variant `run` is the address of the base. The texts of `NoWorkflow`, `NoRun`, `NoStep`, `NotFinished`, `LastAttempt` and `IdsTaken` are the messages M1, M2, M6, M8, M9 and M12 of 159. The value is at most 128 bytes (104 in the probe). As in 200, 4.6: a test never matches an error enum of the engine exhaustively.

```rust
pub enum StepStartError {
    // … the variants of 200 …
    /// A reused step that the step needs has no output that can be opened.
    #[error("the output of the step {step}, reused from the run {run}, cannot be reached at {path}")]
    ReusedOutput { step: StepId, run: RunId, path: String, #[source] source: std::io::Error },
}
```

`step` is the reused step, `run` its origin, `path` the place of its output in the run that starts.

**For 304, the answer of the API for every answer of `rerun`:**

| Answer | API | Message of 159 |
| --- | --- | --- |
| `Ok(run)` | `RunResponse` with `run.summary()` | |
| `UnknownSpace` | `not_found` | that of an unknown space, as for `run_start` |
| `NoWorkflow` | `not_found` | M1 |
| `NoRun` | `not_found` | M2 |
| `NoStep` | `invalid` | M6 |
| `NotFinished` | `conflict` | M8 |
| `LastAttempt` | `conflict` | M9 |
| `StepAlive`, `Param` | `conflict` | none: the text of the error (013: “the earlier run cannot be the base in its state”) |
| `ReadWorkflow`, `Workflow`, `ReadBase`, `NoContext`, `Create` | `internal` | |
| `IdsTaken` | `internal` | M12 |

The limit on parallel runs (M7) is not an answer of the engine (D14). The engine's own answers come in the order of 013 B5 and 159 RR1 (RR1 below).

## 5. Behaviour

“The store is asked” names a method of `RunStore` or `WorkflowStore`. “A look” is one call of `std::fs::symlink_metadata`.

### 5.1 The call

- RR1. `rerun` does this in the order of the list and answers at the first refusal:
  1. The space of the base is looked up in the `Spaces` of the engine. Unknown: `UnknownSpace`.
  2. `accepted_workflow(space, workflow)` of the base's address. `Ok(None)`: `NoWorkflow`. An error: `ReadWorkflow`. The bytes are checked with `pero_workflow::check_bytes`; a failure: `Workflow`, with the version of the record.
  3. `run_state(base)`. `Ok(None)`: `NoRun`. An error: `ReadBase`.
  4. `from_step` is not the id of a step of the current version: `NoStep`.
  5. The status of the base is not finished: `NotFinished`, with that status.
  6. `run_context(base)`. `Ok(None)`: `NoContext`. An error: `ReadBase`. Its `run_attempt` is `u32::MAX`: `LastAttempt`.
  7. `step_states(base)`. An error: `ReadBase`.
  8. The steps that are reused are decided (5.3).
  9. The question of BA6. A wrapper that lives: `StepAlive`.
  10. The parameters (NR4). A refused value: `Param`.
  11. `create_run`, with the tries of RR4. `Create` or `IdsTaken`.
- RR2. The store is asked for the four reads of RR1, each at most once and in that order, and for `create_run`. It is asked for nothing else, and for nothing after a refusal. `workflow_copy` is never asked: the workflow of the base is not read (BA7).
- RR3. When `rerun` answers `Ok`, the only writes that the store was asked for are the calls of `create_run`, of which the last succeeded. The new run has the status `queued`, and its run task has done nothing: no gate and no provider was called, nothing was started, and no link was made. This is 200 R9 for a rerun.
- RR4. The id is `RunId::new(now, entropy)` with `now` from the clock at that moment. A `CreateRunError::IdTaken` is answered as 200 R7 and R8 say for `start_run`: the next try has the time of its own moment and the entropy plus the number of tries, and after `RUN_ID_TRIES` tries the answer is `IdsTaken`.
- RR5. When `rerun` answers an error, no run was created, nothing was written, and no gate, no provider and no history was called. The launcher was asked nothing but the questions of BA6 and started nothing.
- RR6. The base is never written, by `rerun` or by the new run: every file of its folder has the bytes it had. No link is made in it.
- RR7. The new run is in the list of the engine (203 RG1) from the moment it is created, as a run of `start_run` is.

### 5.2 The base

- BA1. The new run has the space and the workflow of the base's address. There is no rerun into another space or workflow.
- BA2. A run that the store does not answer for is no base: one that never was, one that the cleanup removed, and one that the cleanup has moved aside and not yet removed (113 PR3) all answer `NoRun`.
- BA3. A base with the status `success`, `failed` or `cancelled` is accepted. `queued`, `running` and `needs_attention` are `NotFinished`. `ended_at` and `requests` of the run state are not looked at.
- BA4. A cancelled run is a base like a failed one, whoever wrote that status. What its steps read decides what is reused (5.3); no state of a step refuses a base, except through BA6.
- BA5. The version and the hash of the base play no part: nothing is compared. Steps that the current version added, removed or renamed, and needs that it changed, are answered by 5.3 alone.
- BA6. **A wrapper that still runs.** For every step that 5.3 leaves to run, in the order of the workflow file: when the last attempt of its state in the base has a `process` and either no `ended_at` or the reason `lost`, the engine asks `StepLauncher::is_alive(process)` once. `Ok(true)` refuses the call with `StepAlive` and that step; no later step is asked about. `Ok(false)` goes on. An error goes on as well and is logged at the level `warn`, with the base and the step. No other step is asked about: for a base whose attempts have all ended with another reason, `is_alive` is never called.
- BA7. The workflow copy of the base is not read, and the base need not have one that passes the check.

### 5.3 Which steps are reused

- RU1. **The result of a step in the base.** A step has a *usable result* when its state in the base has the status `success`, with the base as the origin, or the status `reused` and a `reused_from`, with that run as the origin, and a look at `OUT(origin, step)`, with the space and the workflow of the base, shows a folder. A symbolic link there is no folder.
- RU2. Every other state is no usable result: `failed`, `lost`, `not_run`, `skipped`, `waiting`, `running`, `waiting_for_retry`, a `reused` state without `reused_from`, and a step that has no state in the base.
- RU3. A step *runs again* when one of these holds: it is `from_step`; it has no usable result; it names in its `needs` a step that runs again. The third rule is applied until nothing changes, so it reaches every step that needs such a step through other steps. The graph is that of the current version.
- RU4. Every other step is *reused*, and its origin is that of RU1. So a step that the base reused keeps the origin that the base names, and a rerun of a rerun never names a run in between.
- RU5. A look is made for a step only when its state is `success` or `reused` with a `reused_from`, and never for `from_step`. A look that answers an error shows no folder.
- RU6. States of the base whose key is no step of the current version, entries of a close included, take no part.
- RU7. `from_step` always runs again. A rerun in which every other step is reused is the smallest one.

### 5.4 The new run

- NR1. The run state: status `queued`, `started_at` from the clock as RR4 says, no `ended_at`, no request.
- NR2. The step states, one for every step of the current version in the order of the file. A step that runs again: as 200 R6, status `waiting` and nothing else. A reused step: status `reused`, `reused_from` with its origin, no attempt, no `invocation`, no `not_run`, no `retry_at`. No state is built for an entry.
- NR3. The run context: `trigger` is `Trigger::Rerun { based_on, from_step }` with the id of the base and the step of the call; `started_by` is the actor of the call; `interval` is that of the base's context; `run_attempt` is that of the base's context plus 1; `started_at` as NR1.
- NR4. **Parameters.** `params` has one entry for every parameter that the current version declares. For a name that is in `overridden` of the base's context and has a value there that is a string, a number or a boolean, `ParamDef::check_value` of the current definition is asked: when it accepts, the entry is that value and the name is in `overridden` of the new run; when it refuses, the call answers `Param` with the first such name in the order of the names. Every other entry is the default of the current version and is not in `overridden`. A name of the base that the current version does not declare is dropped.
- NR5. `workflow_version`, `workflow_hash`, the workflow copy and `source_root` are those of the record and the bytes that RR1 read, and `vars` those of the space at the call, exactly as 200 R3, R5 and R11 say for `start_run`. Nothing of them comes from the base.
- NR6. The engine writes no audit event and nothing outside the new run: its context is the record of who asked for the rerun, of which run and from which step.
- NR7. The summary of the answer is `RunSummary::new` of the state and the context that were created.
- NR8. The run task is that of every run. It awaits `Gate::run` once, writes `running`, and asks `Gate::step` for every step that is ready, with its pool. Nothing is ever asked for a reused step, and no reused step is ever written again: its state is written once, by `create_run`.
- NR9. A reused step is a need that is met (203 TU8), at the start of the run task and in the verdict: a run whose steps are all `success` or `reused` is `success`.

### 5.5 The output of a reused step

- LK1. **The link.** Every run task, of a run that was started, rerun or adopted, does this once, after the write of 200 O1 or the permit of 203 TU1 and before anything else of the take-up (203 TU2 to TU7), unless that write was refused: for every step state with the status `reused` and a `reused_from`, in the order of the workflow file, it calls `std::os::unix::fs::symlink(OUT(origin, x), OUT(run, x))`, where the origin has the space and the workflow of the run. The text of the link is the path that the store gives, unchanged. It is made whatever is at the target, also nothing.
- LK2. When something is already at the place of the link, it is left as it is and nothing is logged: a link of an earlier take-up stays. Every other error of the call is logged at the level `warn` and changes nothing else: the run goes on.
- LK3. **The check at a start.** In the start sequence of a step (200, 5.6), after the output folder of the step and before the secrets: for every step in its `needs`, in the order in which they are written, whose state has the status `reused` and a `reused_from`, the engine opens `OUT(run, needed)` with `std::fs::read_dir` and drops the handle. The first that fails is a start failure with `StepStartError::ReusedOutput`: the attempt ends as 200 says for a failed check of a start, with the reason `start_failed` and `error_line` of the error as its `detail`, and the launcher is not called. 201 decides about a retry as for every start failure.
- LK4. The check is made at every start of an attempt of a step, in every run. It is made for the steps that the step names itself, not for those that they need in turn, and never for an entry of a close.
- LK5. Nothing is copied and no environment changes: `PERO_INPUTS_DIR` is the steps folder of the new run (200 A1), and the output of a reused step `x` is read at `$PERO_INPUTS_DIR/x/output`, through the link.
- LK6. **Writers.** The store writes the marker, the workflow copy, the context, the step states and the run state of the new run. The engine makes the links of LK1 and the output folders of the steps that start (200 A3). The wrapper writes results and logs. The store opens nothing at or below the output of a step, so no store method goes through a link (113 A5). Every state file keeps its one writer.
- LK7. **The cleanup.** Nothing keeps a run that a rerun reads (113 D22, A10). When the run of an origin is removed or moved aside while the new run works, the link names nothing, and a step that needs the reused step fails by LK3. A step that does not name it starts. A later rerun finds no folder by RU1 and runs the step again. When the cleanup removes the new run, its links are removed as links (113 PK3) and the folders they name stay.
- LK8. The engine touches the file system in three places: the output folder of a command (200 A3), the lookup of the working directory (200 W1), and the output of a reused step, which is the look of RU1, the link of LK1 and the open of LK3. Everything else goes through the store.

### 5.6 Restart

- RS1. `Engine::adopt` is unchanged: 203 AD1 to AD13 hold for a rerun word for word. It reads nothing of another run, makes no link and looks at no output (203 K9 stands), and a `reused` state passes AD8 as before.
- RS2. The run task of an adopted rerun begins with LK1, like every run task, so the links that an earlier daemon did not make are made, and those that it made stay (LK2).
- RS3. What a daemon that dies leaves, and what the next one does:

  | The daemon died | What is on disk | What happens |
  | --- | --- | --- |
  | Inside `create_run` | What 110 K1 says: a marker without a run state, or no marker | `adopt` answers `Leftover` or the run is not listed: there is no rerun, and the caller got no answer |
  | After `create_run`, before `Gate::run` answered | A `queued` run with `reused` and `waiting` states, no link | Adopted as `queued`: `Gate::run`, `running`, then LK1 and the take-up |
  | After the write of `running`, before or between the links | Some links or none | LK1 makes the missing ones |
  | Later | A state of the tables of 200, 201, 202 and 203 | 203 TU1 to TU10, after LK1 |

- RS4. 203 TU8 stands: the run task counts a `reused` state as a need that is met, whatever the origin holds. What is new is LK3: the step that names it is not launched when the output cannot be opened.

### 5.7 Hooks and notifications

- HN1. A rerun is closed like every run (202 CL1, CL2): the hook of its verdict, `always`, and the notification. The entries get the environment of 202, with `PERO_INPUTS_DIR` of the new run. LK3 is not made for an entry.
- HN2. The notification is decided by 202 NF1 to NF5 and HS1 unchanged: the health before the rerun is that of the newest earlier run of the workflow by run id that says one. A run id begins with the time of creation, so the rerun stands after every run that was created before it, whatever their intervals are. So `recovered` fires for a rerun that succeeds when the newest run before it had failed, which is the case of a rerun made right after the failure; it does not fire when a run of a later interval has succeeded in between; and `failed` fires for a rerun that fails after a run that succeeded.

## 6. Statements of 200 to 203 that this task changes

| Statement | Was | Is |
| --- | --- | --- |
| 200 Y3, 203 DC1 | The engine touches the file system in two places | Three (LK8) |
| 200 5.6, the checks of a start | Five | Six for a step: LK3 stands between the output folder and the secrets |
| 200 section 8, “203” | Rerun adds a constructor to `RunStart` | A method of its own (D1) |
| 203, take-up | TU1, then TU2 | TU1, then LK1, then TU2 |
| 203 K9 | `adopt` does not check a reused step's output; 207 says what reaches it | `adopt` still does not; the run task makes the link, and a start checks it (LK3) |
| 159 RR6, second point | A finished base below `u32::MAX` is accepted when nothing else refuses | Also refused by `StepAlive` and `Param`. No seed made with the functions that 159 names reaches `StepAlive`, because the stub writes no step state; `Param` needs a run that was started with an override and a later version that refuses that value |
| 159 RR8 (shown) | A rerun gets the defaults, none overridden | NR4 |

## 7. One frozen test changes its meaning

`tests/acceptance/tests/engine_adopt/take_up.rs`, `case_21_a_reused_step_and_a_state_that_the_workflow_does_not_know`, lines 777 to 816. The case seeds a run whose step `a` is `reused` from the run `2026-12-24T03-00-00Z_0007`, which does not exist, and expects `b`, which needs `a`, to be launched. By LK3 `b` is not launched then. The probe shows it: with LK3 this case alone fails, at the wait for the launch of `b`.

The change that this design asks the design review to rule on, as a specification review: between the seeding (line 791) and `kit.engine()` (line 792), the case creates the folder `OUT(R0, a)` with `std::fs::create_dir_all`, where `R0` is the run `2026-12-24T03-00-00Z_0007` of `demo/w`. Nothing else of the case changes: the list of events, the states and the verdict stay, and it checks 203 TU8 and AD8 as before. The scenario that the case had, an origin that is gone at an adoption, becomes case 44 of this task with the result of LK3. The acceptance test author makes the change in step 2a; it touches no file that 204 changes.

No other frozen test changes: with the prototype, the other 116 cases of `engine_adopt`, and `engine_core` (72), `engine_retries` (27), `engine_hooks` (64) and the four targets with a real wrapper pass unchanged.

## 8. The designs beside this one

Read: the specification of 204 in its own worktree, which is not approved. Not read: anything of 205 and 206; what follows about them rests on the words of the main session.

- **206** adds `notice.rs` with a pattern that names every member of `Engine`. This task adds no member, so neither touches the other.
- **205** adds a sixth type parameter `C` to `Engine`. `rerun.rs` has one `impl` header with the five parameters. Whichever of 205 and 207 lands second adds `C` and its bound to that header; nothing else of `rerun` names the parameters. 205's result check runs in the end sequence of an attempt: a reused step has no attempt and is never checked, and LK3 stands in the start sequence, which 205 does not change.
- **204**, cancel:
  - A cancelled run is a base (BA4). The states that 204 HO7 lists for it are answered by RU1 and RU2: `success` and `reused` are reused, `failed`, `lost` and `not_run` run again. A run that was given up (204 GU3) can hold `running` and `waiting` states: they run again as well, and BA6 refuses the rerun while a wrapper of such a step lives. BA6 is worded on the step states alone and holds whether or not 204 lands as designed.
  - A rerun is cancelled like every run. A `reused` state is neither `waiting` nor open, so nothing of 204 marks or stops it.
  - 204 RS3 lets a cancelling take-up make only TU1 and TU4. LK1 stays in such a take-up: it stands before TU2 and is no part of what RS3 drops, and the entries of `always` read the outputs. Whichever of 204 and 207 lands second writes that sentence into its take-up.
  - Both tasks edit `run.rs` (`run_admitted`, `prepare`), `engine.rs` (the creation), `error.rs` and `lib.rs`; the second to land merges by hand. `launch.rs`, `held.rs`, `adopt.rs` and `watch.rs` are not touched here.

## 9. Words for other rows

Each paragraph is for the row that it names.

- **208:** From 207 design 1: a run that needs attention is no base of a rerun, it is resumed or cancelled first (207 BA3); a rerun that comes to need attention is resumed like every run, its reused steps are closed states that a resume never starts, and the run task of a resumed run makes the links of 207 LK1 again as every run task does; resume adds nothing to Rerun and needs nothing of it.
- **211:** From 207 design 1: a rerun asks Gate::run once as a queued run like any other and Gate::step only for the steps that start, never for a reused step; Engine::rerun keeps the seam of 200 R9, so the limit on parallel runs and the overlap rule are decided by the caller before the call and bound to the run before its next await; two reruns of one base are two runs of one interval with the same run attempt, and nothing in the engine keeps them apart (207 A4).
- **212:** From 207 design 1: nothing new: a rerun is adopted through Engine::adopt like every run, adopt reads nothing of another run, and the run task makes the missing links of the reused steps by itself (207 RS1 to RS3).
- **304:** From 207 design 1: run_rerun calls Engine::rerun with Rerun::new of the address of the request, its step, the actor of the admitted identity and an entropy from getrandom, and answers RunResponse with summary() for Ok; UnknownSpace, NoWorkflow and NoRun are not_found, NoStep is invalid, NotFinished, LastAttempt, StepAlive and Param are conflict, and ReadWorkflow, Workflow, ReadBase, NoContext, Create and IdsTaken are internal (207 section 4); the texts of NoWorkflow, NoRun, NoStep, NotFinished, LastAttempt and IdsTaken are the messages M1, M2, M6, M8, M9 and M12 of 159; the limit is decided before the call through the seam of 200 R9 as for run_start, and 304 says how its own conflict keeps the order of 013 B5 behind the answers of the engine; the second point of 159 RR6 and the model 159 RR8 change as 207 section 6 says; the run context is the audit record; no contract changes.
- **300:** From 207 design 1: nothing new is wired: Engine::new is unchanged, and Engine::rerun uses the store, the spaces, the clock and the launcher that the engine already has.
- **232:** From 207 design 1: nothing is asked of the installation; while a rerun works, its run folder holds symbolic links whose targets are absolute paths below the data root, so a data root that is moved while runs are active breaks them, as it breaks the paths that running wrappers hold.

For the main session, beside the rows: no contracts task is needed; one frozen file of 203 changes by the ruling that section 7 asks for.

## 10. The shape in code

| File | What | Lines, about |
| --- | --- | --- |
| `rerun.rs`, new | `Rerun`; `Engine::rerun` (RR1); `plan_reuse`, a pure function over the workflow, the states of the base and a closure that answers RU1's look; `rerun_params` (NR4) | 270 |
| `engine.rs` | The creation of a run behind `create` becomes one function that `create` and `rerun` share: it takes the trigger, the actor, the interval, the run attempt, the parameters and the origin of every step | +40 |
| `error.rs` | `RerunError`; `StepStartError::ReusedOutput` | +110 |
| `attempt.rs` | The link of LK1 and LK2; the look of RU1 | +25 |
| `run.rs` | LK1 before the take-up; LK3 in the start sequence | +55 |
| `lib.rs` | The exports; the crate text: three places of the file system, and rerun is no longer missing | +15 |

About 500 lines of product code, 250 of unit tests, and about 1 000 of acceptance tests in two new targets.

**The probe.** A scratch copy of the tree of main `5f5a608` with a prototype of all of the above was built and run on macOS, in a build folder of its own: `cargo build -p pero-engine`; `cargo clippy -p pero-engine --lib -- -D warnings`; the unit tests of the crate (99 pass; `RerunError` is 104 bytes); a target `engine_rerun` with five cases that takes in `engine_core/support.rs` and `engine_adopt/kit.rs` with `#[path]`, unchanged (5 pass); a target `engine_rerun_real` with the case 58 (1 passes); and the eight frozen engine targets, with the result of section 7. Section 16 lists what the probe did not show.

## 11. How it is tested

### 11.1 Two targets

- `tests/acceptance/tests/engine_rerun/`: in the test process, with stand-ins. Its module `support` is the frozen file `tests/acceptance/tests/engine_core/support.rs`, and its module `kit` the frozen file `tests/acceptance/tests/engine_adopt/kit.rs`, both taken in unchanged with `#[path]` and `#[allow(dead_code)]` on the `mod` line, never copied. What the target adds lives in a module of its own.
- `tests/acceptance/tests/engine_rerun_real/`: with a real wrapper, for the one thing that needs one: a real command reads a file of a reused step. Its module `support` is the frozen file `tests/acceptance/tests/engine_core_real/support.rs`, taken in the same way.

The acceptance test author adds these two folders and makes the change of section 7. Nothing else under `tests/acceptance/` changes. No case uses `pero_exe`, `get_program`, `get_envs` or `current_exe`.

### 11.2 The harness of `engine_rerun`

- TR1. Every await of a test goes through `pero_acceptance::within`, directly or through a function of the two frozen files. No test sleeps, and no test uses the polling helper of the harness. Time is the `ManualClock` of the fixture.
- TR2. **The base.** `B(s)` is the run of `demo/w` with the id `RunId::new(T0 − s s, 7)`. It is seeded as 203 TA3 says, through `Kit::seed_with`: the documents of a run of the body that the case names, with that id and `started_at`, then the step states of the case with that run id, then one run state with the status of the case and, for a finished status, `ended_at` one second after the start. The files of a run are named as 110 names them (`run.json`, `context.json`, `workflow.yaml`, `steps/<step>/state.json`). No event of the fixture records it. For every seeded state with the status `success`, the test creates `OUT(B(s), x)` with `std::fs::create_dir_all` and writes the file `made.txt` there, which holds the id of the step. A case says so when a folder is left out or removed.
- TR3. **The new run is `RID`:** the clock shows T0 and the entropy is 7, so the helpers of the two frozen files, which address the run `RID`, address the new run. `rerun(B, x)` in a case is `Engine::rerun(Rerun::new(B, step x, alice(), 7))` under `within`.
- TR4. The engine is `Kit::engine()` unless the case names a gate or the recording history. Its launcher is the launcher of the frozen kit: it answers `is_alive` from the script of the case and counts the questions by process (203 TA5).
- TR5. The current version is `HEAD` + the body that the kit was made with. “Version 2 is W” means `Fixture::accept(W, None)` before the call.
- TR6. “`x` ends with code c at T0 + n s” is `Kit::ends`. “Nothing follows” is 203 TA7: the test waits for the last event that the case expects, calls `Fixture::settle`, and compares. A link is read with `std::fs::read_link`, and “`x` has no link” is a look that finds nothing.
- TR7. A document of the base is broken with `kit::write_file` (bytes that are no JSON) and taken away with `kit::remove_file`; the paths are those of `RunStore::run_files` and `step_files` of the fixture's store, with `state.json` as 110 names the file of a step state.
- TR8. The workflow bodies are those of the two frozen files (`ONE`, `CHAIN`, `DIAMOND`, `JOIN`, `FORK`, `PAR`, `PARAMS`, `POOL`, `PAIR`, `NOTE`, `CHAINH`) and those that `test-cases.md` defines.
- TR9. A tree with unfinished code of this crate runs `cargo test -p pero-engine --lib` and the engine targets only (200 Q6), each under a time limit.

### 11.3 Real processes

200 Q1 to Q7 hold. The one case runs the base as a real run of the engine (`Real::run_to_its_end`), moves the clock of the engine by one second, and calls `rerun`; every command ends by itself at once, and no test sends a signal.

### 11.4 Unit tests

The developer's, in `pero-engine`: the table of `plan_reuse`, the parameters of NR4, the texts of `RerunError`, the link helper, `IdsTaken`, the variables of the space and the source root. `test-cases.md` lists them after the acceptance cases. Until `209-engine-unit-bench-bound` is merged, a unit test that waits on a stand-in hangs when it fails, so every run of the unit tests of the crate is started under a time limit.

## 12. Files and dependencies

The task owns `pero-engine`. It may touch:

- `crates/pero-engine/src/`: a new `rerun.rs`; `engine.rs`, `error.rs`, `attempt.rs`, `run.rs`, `lib.rs`; and the unit tests there.
- `tasks/207-engine-rerun-reuse/notes.md`.

The acceptance test author: the two new folders of 11.1 and the change of section 7.

No new dependency and no new feature of one. `std::os::unix::fs::symlink` is part of `std`; Linux and macOS are the only systems (`CLAUDE.md`), and `pero-platform` is not needed for it: nothing differs between the two.

Nothing is needed in another crate, and no contract changes: `RunRerunRequest`, `RunResponse`, `Trigger::Rerun`, `StepStatus::Reused`, `StepState::reused_from` and `RunContext::run_attempt` are used as they are.

## 13. Split

The task is not split. Its size is that of section 10: smaller than 203, over one concern.

## 14. Known limits

- KL1. **The cleanup can take the input of a rerun away** (LK7). The rerun then fails at the step that needs it, with the reason of LK3, and its own rerun runs the step again.
- KL2. **A step that reads an output it does not name in `needs`** is not protected by LK3: it finds a link that names nothing, and fails or not as its command decides.
- KL3. **A step whose definition changed between the versions is reused like any other** (A9): the person names the step to start from.
- KL4. **Two reruns of one base** have the same run attempt and may run side by side (A4).
- KL5. **What stands at the place of a link is left** (LK2). Pero makes nothing there but the link; a folder that someone else made there is read as the output.
- KL6. **A base whose step state holds an open attempt without a `process`**, which only a run that was given up can have, is not asked about (BA6): the step runs again.
- KL7. **The answer “unknown” of `is_alive` does not refuse** (BA6): the rerun is a command of a person, as a resume is.
- KL8. **A data root that is moved** leaves the links of finished reruns pointing at the old place. Nothing of Pero reads them after the run has ended: a later rerun takes the place from the store (RU1).
- KL9. **A rerun cannot change a parameter** (013 Q9), and a value that the current version refuses refuses the rerun (NR4): the interval is then run with `run_start`.

## 15. Assumptions

The full entries, with the choices, are in `docs/open-questions.md` under `## 207-engine-rerun-reuse`. Six are for the person: A1, A2, A3, A5, A7 and A8.

- A1. The wider reuse rule (D4, RU3).
- A2. An output that is gone makes the step run again; a run that is gone is no base (D6, RU1, BA2).
- A3. The overrides of the base are carried, the defaults are the current ones, a refused value refuses the rerun (D8, NR4).
- A4. Two reruns of one base are not kept apart (KL4).
- A5. `recovered` and `failed` of a rerun go by the order of creation, not by the interval (D15, HN2).
- A6. A run that needs attention is no base; a cancelled run is one (D2, BA3, BA4).
- A7. A rerun is refused while a wrapper of a step that it would start lives; “unknown” goes on (D16, BA6).
- A8. A step whose reused input cannot be opened fails at its start; one frozen case of 203 changes (D11, LK3, section 7).
- A9. A changed step is reused like any other (KL3).
- A10. The link is symbolic, its target is the absolute path of the store, and it is made by the run task (D10, LK1).
- A11. LK3 looks at the steps that a step names itself (LK4).
- A12. `skipped` in the base is no usable result (RU2).

## 16. Verified and not verified

Verified by the probe of section 10, on macOS only: the interface compiles and passes the linter of the library; `RerunError` is 104 bytes; the frozen files `engine_core/support.rs` and `engine_adopt/kit.rs` can be taken into a new target with `#[path]`; a rerun of a failed chain reuses the first step, names the base in `reused_from`, has the run attempt 2 and the trigger, makes the link before the first step starts, and ends `success` without a start of the reused step; a step whose reused input was removed fails with `start_failed` and the text of LK3, and nothing is launched; a rerun of a rerun names the run that holds the output; `NoRun` and `NoStep` write nothing; a seeded rerun without links is adopted and gets them; a real command reads a file of a reused step through the link; the eight frozen engine targets pass, but for the one case of section 7, which passes with the change that section 7 describes.

Not built in the prototype, so shown by no run: nothing of BA6 was exercised (the code is there, no case asked); NR4 beyond the defaults; RR4; the order of RR1 beyond two cases; LK2 for something that is no link; the gate; the notifications; LK7's removal of the new run by the store.

Not run: anything on Linux; `cargo clippy` for the tests; the whole acceptance crate; `scripts/check.sh`.

Not verified by anybody: how 205 and 206 look in code, which the designer did not read; that 204 lands as its unapproved design says; the line counts of section 10, which are estimates; that `std::fs::remove_dir_all`, which the store uses, removes the link of LK1 as a link on both systems (113 PK3 says so and has frozen cases; case 47 checks it for a rerun).
