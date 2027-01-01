# 207-engine-rerun-reuse: specification

Design iteration 2. It answers design review 1 on a tree that holds main `1133b0d`, with the result check of 205; `notes.md` says how each finding was answered.

## 1. Scope

The board row:

> Rerun from a step with reused steps: a new run of the current accepted version from an earlier run, with its interval, `run_attempt` + 1 and the trigger `rerun`; which steps are reused and get `reused_from`; the output of a reused step reachable under `PERO_INPUTS_DIR` of the new run (200 design review 1, finding 12; 110 and 113, notes for 203: nothing is copied, and the cleanup does not look at `reused_from`); which run can be the base and which parameter values and source root the new run gets (013, 032). Input: section 9 of the 203 specification, the notes for the designers of 207 and 208; 203 already reads `reused` as a need that is met (TU8) and does not check the output of a reused step at an adoption (K9). Depends on 203. 304 depends on it.

In scope, all in `pero-engine`:

- `Engine::rerun`: the one call that creates a rerun and starts its run task, with `Rerun` and `RerunError`.
- The rule for the base, the rule for reused steps, and the documents of the new run.
- The link that makes the output of a reused step reachable, and the check of it at the start of a step.

Out of scope:

- The API command `run_rerun`, its access check, its answer texts and the limit on parallel runs: 304 and 211. Section 9 has the words for their rows.
- Resume (208) and cancel (204). The result check (205) is on main and is not changed; 5.8 says what holds of it for a rerun.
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
| D11 | A step that names a reused step in its `needs` starts only when the place of that output in its run holds the link to the origin and the folder behind it opens. Otherwise it fails at its start, with a reason that says so. | 113 A10 as the person confirmed it: “fail the step with a reason that says so”; assumption A8 |
| D12 | `adopt` is unchanged. Every run task makes the links that are missing, so a rerun is taken up after a restart at every point. 203 TU8 and K9 stand. | 203 AD10, TU8, TU10, K9 |
| D13 | The run context is the audit record of a rerun (`started_by`, `trigger`). The engine writes no audit event. | 111 D14, A9; 200 section 8, “304” |
| D14 | The gate is asked as for every run: `Gate::run` once, `Gate::step` for every attempt that starts. A reused step asks for nothing. The overlap rule and the limit are decided by the caller before the call, through the seam of 200 R9. | Concept: “limits, pools and history apply”; 200 D24, R9 |
| D15 | The close is that of every run. A notification fires by 202 HS1 with the rerun at its place in the order of run ids, which is its creation time. Assumption A5. | 202 NF1 to NF5, HS1 |
| D16 | A step of the base whose wrapper still runs is not started by a rerun: the call is refused. Assumption A7. | `CLAUDE.md`: steps survive a restart; concept, needs attention; 204 design (read only, not approved): GU3, KL5, KL9 |
| D17 | No new dependency, no new member of `Engine`, no new type parameter, no change of a seam. | `CLAUDE.md`, lightness budget; 200 section 8 |
| D18 | A reused step is never checked, and a step that runs again is checked as in every run. The result check belongs to the end of an attempt, a reused step has no attempt, and `success` in the base is a state after its check. | 205 CK1, CK13; assumption A9 |

## 3. Words

- *The base*: the run that `Rerun::new` names. *The new run*: the run that `rerun` creates.
- *The current version*: what `WorkflowStore::accepted_workflow` answers at the call, checked with `pero_workflow::check_bytes`.
- *A step* is a step of the current version unless the text says otherwise. *The state of a step in the base* is the step state of the base whose key is `StepKey::Step` of the same id, if the base has one.
- *The origin* of a reused step: the run in its `reused_from`.
- `OUT(R, x)`: `RunStore::step_files(R, StepKey::Step(x)).output_dir`.

## 4. Interface

All in `pero-engine`, exported from the crate root: `Rerun`, `RerunError`. `StepStartError` gets two variants.

```rust
/// The rerun of one run from one step.
#[derive(Debug, Clone)]
pub struct Rerun { /* private */ }

impl Rerun {
    /// A rerun of the run `base` from the step `from_step`, asked for by `started_by`.
    /// `entropy` is the random value of the run id, as in `RunStart`.
    pub fn new(base: RunRef, from_step: StepId, started_by: Actor, entropy: u32) -> Rerun;
}

impl<S, P, L, G, H, C> Engine<S, P, L, G, H, C>
where
    S: RunStore + WorkflowStore + 'static,
    P: SecretProvider + 'static,
    L: StepLauncher + 'static,
    G: Gate + 'static,
    H: HistoryStore + 'static,
    C: ResultChecker + 'static,
{
    /// Creates the rerun of a finished run and starts driving it. Must be called on the
    /// local runtime.
    pub async fn rerun(&self, rerun: Rerun) -> Result<StartedRun, RerunError>;
}
```

The six parameters and their bounds are those of the block of main that holds `start_run` (`engine.rs`, `impl<S, P, L, G, H, C> Engine<S, P, L, G, H, C>`). So `rerun` is there on every engine on which `start_run` is: on one with the defaults `Unlimited`, `NoHistory` and `NoChecker`, and on one on which `with_gate`, `with_history` and `with_checker` were called, in any combination. `StartedRun` is the type of 200: `summary()`, `run_ref()`, `end()`.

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
    /// A reused step that the step needs has no output that can be opened through the
    /// link of the run.
    #[error("the output of the step {step}, reused from the run {run}, cannot be reached at {path}")]
    ReusedOutput { step: StepId, run: RunId, path: String, #[source] source: std::io::Error },
    /// The link at the place of the output of a reused step names another place.
    #[error("the output of the step {step}, reused from the run {run}, cannot be reached at {path}: the link there names {found}")]
    ReusedLink { step: StepId, run: RunId, path: String, found: String },
}
```

In both, `step` is the reused step, `run` its origin and `path` the place of its output in the run that starts the step, `OUT(run that starts, step)`. `found` is the text of the link that stands there. Both texts begin alike, and `error_line` (200) of the first adds the words of the system after `: `, so the `detail` of an attempt begins with the same words for both.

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

“The store is asked” names a method of `RunStore` or `WorkflowStore`. “A look” is one call of `std::fs::symlink_metadata`. There are 48 statements: RR1 to RR7, BA1 to BA7, RU1 to RU7, NR1 to NR9, LK1 to LK8, RS1 to RS4, HN1, HN2 and RC1 to RC4.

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
- RR6. The engine and the store never write into the base. `rerun` asks the store for no write of the base, and the run task of the new run asks for none, makes no file and no folder in the folder of the base, and makes no link there. So after a call that was refused, and after a rerun none of whose commands writes through a link of LK1, every file of the folder of the base has the bytes it had. What a command of the new run does is not in the hands of the engine: KL10.
- RR7. The new run is in the list of the engine (203 RG1) from the moment it is created, as a run of `start_run` is.

### 5.2 The base

- BA1. The new run has the space and the workflow of the base's address. There is no rerun into another space or workflow.
- BA2. A run that the store does not answer for is no base: one that never was, one that the cleanup removed, and one that the cleanup has moved aside and not yet removed (113 PR3) all answer `NoRun`.
- BA3. A base with the status `success`, `failed` or `cancelled` is accepted. `queued`, `running` and `needs_attention` are `NotFinished`. `ended_at` and `requests` of the run state are not looked at.
- BA4. A cancelled run is a base like a failed one, whoever wrote that status. What its steps read decides what is reused (5.3); no state of a step refuses a base, except through BA6.
- BA5. The version and the hash of the base play no part: nothing is compared. Steps that the current version added, removed or renamed, and needs that it changed, are answered by 5.3 alone.
- BA6. **A wrapper that still runs.** For every step that 5.3 leaves to run, in the order of the workflow file: when the last attempt of its state in the base has a `process` and either no `ended_at` or the reason `lost`, the engine asks `StepLauncher::is_alive(process)` once. `Ok(true)` refuses the call with `StepAlive` and that step; no later step is asked about, so of two such steps whose wrappers both live the first in the file is named and the process of the second is never asked about. `Ok(false)` goes on. An error goes on as well and is logged at the level `warn`, with the base and the step. No other step is asked about: for a base whose attempts have all ended with another reason, `is_alive` is never called.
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

- LK1. **The link.** Every run task, of a run that was started, rerun or adopted, does this once, after the write of 200 O1 or the permit of 203 TU1 and before anything else of the take-up (203 TU2 to TU7), unless that write was refused: for every step of the workflow copy of the run, in the order of the file, whose state has the status `reused` and a `reused_from`, it calls `std::os::unix::fs::symlink(OUT(origin, x), OUT(run, x))`, where the origin has the space and the workflow of the run. The text of the link is the path that the store gives, unchanged. It is made whatever is at the target, also nothing. A `reused` state whose key is no step of that workflow gets no link.
- LK2. When something is already at the place of the link, it is left as it is and nothing is logged: a link of an earlier take-up stays, and so does a folder, a file or a link with another text. Whether a step may read what stands there is decided by LK3, at the start of a step that needs it. Every other error of the call is logged at the level `warn` and changes nothing else: the run goes on.
- LK3. **The check at a start.** In the start sequence of a step (200, 5.6), after the output folder of the step was made and before the provider is asked for the secrets: for every step in its `needs`, in the order in which they are written, whose state has the status `reused` and a `reused_from`, the engine does two things with the place `OUT(run, needed)`:
  1. `std::fs::read_link(place)`. An error, which is what the system answers when nothing is there and when what is there is no link, is a start failure with `StepStartError::ReusedOutput` and that error. A text that is not `OUT(origin, needed)`, as the store gives it, is a start failure with `StepStartError::ReusedLink` and the text that was found.
  2. `std::fs::read_dir(place)`, whose handle is dropped at once. An error is a start failure with `ReusedOutput` and that error.

  The first needed step that fails decides. The attempt ends as 200 says for a failed check of a start, with the reason `start_failed` and `error_line` of the error as its `detail`; neither the provider nor the launcher is called. 201 decides about a retry as for every start failure. So a step reads a reused output only through the link that names the origin of the state: a folder that someone made at the place is refused, and so is a link with another text, such as one that was made for a data root at another path.
- LK4. The check is made at every start of an attempt of a step, in every run. It is made for the steps that the step names itself, not for those that they need in turn, and never for an entry of a close.
- LK5. Nothing is copied and no environment changes: `PERO_INPUTS_DIR` is the steps folder of the new run (200 A1), and the output of a reused step `x` is read at `$PERO_INPUTS_DIR/x/output`, through the link.
- LK6. **Writers.** The store writes the marker, the workflow copy, the context, the step states and the run state of the new run. The engine makes the links of LK1 and the output folders of the steps that start (200 A3). The wrapper writes results and logs. The store opens nothing at or below the output of a step, so no store method goes through a link (113 A5). Every state file keeps its one writer.
- LK7. **The cleanup.** Nothing keeps a run that a rerun reads (113 D22, A10). When the run of an origin is removed or moved aside while the new run works, the link names nothing, and a step that needs the reused step fails by LK3. A step that does not name it starts. A later rerun finds no folder by RU1 and runs the step again. A finished rerun whose origin was removed keeps a link that names nothing, and its `reused_from` still says where the output was. When the cleanup removes the new run, its links are removed as links (113 PK3) and the folders they name stay.
- LK8. The crate touches the file system in four places: the three of 205 DC1, which are the output folder of a command (200 A3), the lookup of the working directory (200 W1) and the files of the result check (`check_result`), and the output of a reused step, which is the look of RU1, the link of LK1 and the two calls of LK3. Everything else goes through the store.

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

- RS4. 203 TU8 stands: the run task counts a `reused` state as a need that is met, whatever the origin holds. What is new is LK3: the step that names it is not launched when the output cannot be reached through the link of the run.

### 5.7 Hooks and notifications

- HN1. A rerun is closed like every run (202 CL1, CL2): the hook of its verdict, `always`, and the notification. The entries get the environment of 202, with `PERO_INPUTS_DIR` of the new run. LK3 is not made for an entry.
- HN2. The notification is decided by 202 NF1 to NF5 and HS1 unchanged: the health before the rerun is that of the newest earlier run of the workflow by run id that says one. A run id begins with the time of creation, so the rerun stands after every run that was created before it, whatever their intervals are. So `recovered` fires for a rerun that succeeds when the newest run before it had failed, which is the case of a rerun made right after the failure; it does not fire when a run of a later interval has succeeded in between; and `failed` fires for a rerun that fails after a run that succeeded.

### 5.8 The result check

205 is on main. Nothing of it changes; these statements say what it means for a rerun.

- RC1. A reused step is never checked. The checker of the engine is asked only in the end sequence of an attempt (205 CK1), and a reused step has no attempt. The `check` that the current version gives a reused step is not applied to the result of the origin (KL3, A9).
- RC2. The status `success` of a step in the base is a state after its check: a step whose check failed reads `failed` there and runs again by RU2. So the check changes nothing of RU1, and `rerun` reads no `check` of any version.
- RC3. A step that runs again is checked as in every run, by the checker of the engine on which `rerun` was called, with the request of 205 for that step: its own output folder in the new run, its working directory and its `check`. With `NoChecker` a check that is due fails the attempt (205 CK13).
- RC4. The request of RC3 never names a link of LK1: the result file of a check lies below the output folder of the step that is checked, which is a folder that the engine made for that step (200 A3), and the schema below its working directory (205 CR3). LK3 stands in the start sequence, which 205 does not change, and the check in the end sequence, which this task does not change.

## 6. Statements of earlier tasks that this task changes

| Statement | Was | Is |
| --- | --- | --- |
| 205 DC1, which stands in the place of 200 Y3, 201 DS1 and 202 CD1; 203 DC1 | The crate touches the file system in three places | Four (LK8). The fourth is reached by code that runs for an engine, as the first two are |
| 200 5.6, the checks of a start | Five | Six for a step: LK3 stands between the output folder and the secrets |
| 110, the layout table, the row `…/steps/<step key>/output/` | Not the store. The task that gives a step its output folder (200) creates it | For a step that starts, as before. For a reused step the run task of the engine makes a symbolic link at this place (LK1); the store makes nothing there and opens nothing at or below it |
| 113 PK5, second point | The daemon and the wrapper create and remove what 110 and 121 say; a step writes below its own step folder | The daemon also makes the link of LK1 at `steps/<step>/output` of a reused step. That place is below a step folder and is none of the places that the point lists, so the rest of the point stands. A step of a rerun can write below the output folder of another run, through the link (KL10) |
| 200 section 8, “203” | Rerun adds a constructor to `RunStart` | A method of its own (D1) |
| 203, take-up | TU1, then TU2 | TU1, then LK1, then TU2 |
| 203 K9 | `adopt` does not check a reused step's output; 207 says what reaches it | `adopt` still does not; the run task makes the link, and a start checks it (LK3) |
| 159 RR6, second point | A finished base below `u32::MAX` is accepted when nothing else refuses | Also refused by `StepAlive` and `Param`. No seed made with the functions that 159 names reaches `StepAlive`, because the stub writes no step state; `Param` needs a run that was started with an override and a later version that refuses that value |
| 159 RR8 (shown) | A rerun gets the defaults, none overridden | NR4 |

## 7. One frozen test changes its meaning

`tests/acceptance/tests/engine_adopt/take_up.rs`, `case_21_a_reused_step_and_a_state_that_the_workflow_does_not_know`: on main `1133b0d` the attribute is line 777, the `fn` line 778 and the closing brace line 816. The case seeds a run whose step `a` is `reused` from the run `2026-12-24T03-00-00Z_0007`, which does not exist, and expects `b`, which needs `a`, to be launched. By LK3 `b` is not launched then. The probe shows it: with LK3 this case alone fails, at the wait for the launch of `b`.

Design review 1 ruled on the change, as a specification review (its finding F2), and fixed its form. These eight lines are put between line 791 (`.await;`) and line 792 (`let engine = kit.engine();`), and nothing else of the file changes, no import line either:

```rust
    // 207 LK3: the run that `reused_from` names holds the output folder of `a`.
    let origin = crate::support::run_of("2026-12-24T03-00-00Z_0007");
    let output =
        pero_state::RunStore::step_files(&*kit.fx.store, &origin, &crate::support::key("a"))
            .output_dir;
    if let Err(error) = std::fs::create_dir_all(&output) {
        panic!("cannot create the folder {output}: {error}");
    }
```

The list of events, the states and the verdict of the case stay, and it checks 203 TU8 and AD8 as before. The scenario that the case had, an origin that is gone at an adoption, is case 44 of this task with the result of LK3. The acceptance test author makes the change in step 2a; it touches no file that 204 changes. With LK3 as iteration 2 words it the changed case passes as well: the run task makes the link at `OUT(RID, a)` by LK1, its text is the folder that the eight lines create, and that folder opens.

After the change, these four checks hold, and the acceptance test author runs them:

1. `git diff --numstat main -- tests/acceptance/tests/engine_adopt/take_up.rs` prints 8 added lines and 0 removed.
2. `git diff --stat main -- tests/acceptance/` names that file and the files of the two new folders `engine_rerun` and `engine_rerun_real`, and nothing else.
3. `cargo fmt --all -- --check` passes, and `cargo clippy -p pero-acceptance --test engine_adopt -- -D warnings` passes.
4. The target `engine_adopt` runs as many tests as on main of that moment, 117 at `1133b0d`, and all pass: before the code of this task is there, because the eight lines only create a folder that nothing reads, and with it.

No other frozen test changes. In all nine frozen engine targets this case is the only one that seeds a `reused` state (design review 1). With the prototype of iteration 2 the other 116 cases of `engine_adopt`, and `engine_core` (72), `engine_retries` (27), `engine_hooks` (64), `engine_check` (48) and the four targets with a real wrapper pass unchanged. The two statements of 159 that section 6 changes are shown by no frozen test.

## 8. The designs beside this one

The state at iteration 2: 205 is on main (`1133b0d`) and in the tree of this task; 206 is not on main; 204 is not approved. Read of 205 on main: `engine.rs`, `checker.rs`, the frozen kit of `engine_check`, and the statements CK1 to CK3, CK13, CR3 and DC1 of its specification. Read of 204: its specification in its own worktree at iteration 1, and of its iteration 2 only that the five statements named below (HO7, GU3, RS3, KL5, KL9) still stand. Not read: anything of 206.

- **205**, the result check, is no design beside this one any more. What it means for a rerun are the statements RC1 to RC4 of 5.8, and these follow for the code and the tests:
  - `Engine` has six type parameters, and `rerun` stands in a block with all six (section 4). Nothing else of `rerun.rs` names the parameters.
  - The crate touches the file system in four places (LK8).
  - There are nine frozen engine targets: `engine_check` is the ninth (TR9, section 7).
  - The engine alias of the frozen kit of 203, `Adopting<G, H>`, has five parameters, which is `NoChecker`, and `Kit::engine()` and `Kit::engine_gated` answer it. With `NoChecker` a step with a `check` that ends with the code 0 fails (RC3), so a case of this task whose workflow has a `check` builds its engine with `with_checker` (TR4). Case 59 and the unit case U13 call `rerun` on an engine on which `with_gate`, `with_history` and `with_checker` were all called.
- **206** adds `notice.rs` with a pattern that names every member of `Engine`. This task adds no member (D17), so neither touches the other, whichever lands first.
- **204**, cancel:
  - A cancelled run is a base (BA4). The states that 204 HO7 lists for it are answered by RU1 and RU2: `success` and `reused` are reused, `failed`, `lost` and `not_run` run again. A run that was given up (204 GU3) can hold `running` and `waiting` states: they run again as well, and BA6 refuses the rerun while a wrapper of such a step lives. BA6 is worded on the step states alone and holds whether or not 204 lands as designed.
  - A rerun is cancelled like every run. A `reused` state is neither `waiting` nor open, so nothing of 204 marks or stops it.
  - 204 RS3 lets a cancelling take-up make only TU1 and TU4. LK1 stays in such a take-up: it stands before TU2 and is no part of what RS3 drops, and the entries of `always` read the outputs. Whichever of 204 and 207 lands second writes that sentence into its take-up and brings the one case that shows it: a cancelling take-up of a rerun makes the links of LK1 before an entry of `always` starts.
  - Both tasks edit `run.rs` (`run_admitted`, `prepare`), `engine.rs` (the creation), `error.rs` and `lib.rs`; the second to land merges by hand. `launch.rs`, `held.rs`, `adopt.rs` and `watch.rs` are not touched here.

## 9. Words for other rows

Each paragraph is for the row that it names.

- **208:** From 207 design 1: a run that needs attention is no base of a rerun, it is resumed or cancelled first (207 BA3); a rerun that comes to need attention is resumed like every run, its reused steps are closed states that a resume never starts, and the run task of a resumed run makes the links of 207 LK1 again as every run task does; resume adds nothing to Rerun and needs nothing of it.
- **211:** From 207 design 1: a rerun asks Gate::run once as a queued run like any other and Gate::step only for the steps that start, never for a reused step; Engine::rerun keeps the seam of 200 R9, so the limit on parallel runs and the overlap rule are decided by the caller before the call and bound to the run before its next await; two reruns of one base are two runs of one interval with the same run attempt, and nothing in the engine keeps them apart (207 A4).
- **212:** From 207 design 1: nothing new: a rerun is adopted through Engine::adopt like every run, adopt reads nothing of another run, and the run task makes the missing links of the reused steps by itself (207 RS1 to RS3).
- **304:** From 207 design 1: run_rerun calls Engine::rerun with Rerun::new of the address of the request, its step, the actor of the admitted identity and an entropy from getrandom, and answers RunResponse with summary() for Ok; UnknownSpace, NoWorkflow and NoRun are not_found, NoStep is invalid, NotFinished, LastAttempt, StepAlive and Param are conflict, and ReadWorkflow, Workflow, ReadBase, NoContext, Create and IdsTaken are internal (207 section 4); the texts of NoWorkflow, NoRun, NoStep, NotFinished, LastAttempt and IdsTaken are the messages M1, M2, M6, M8, M9 and M12 of 159; the limit is decided before the call through the seam of 200 R9 as for run_start, and 304 says how its own conflict keeps the order of 013 B5 behind the answers of the engine; the second point of 159 RR6 and the model 159 RR8 change as 207 section 6 says; the run context is the audit record; no contract changes.
- **300:** From 207 design 1: nothing new is wired: Engine::new is unchanged, and Engine::rerun uses the store, the spaces, the clock and the launcher that the engine already has.
- **232:** From 207 design 1: nothing is asked of the installation; while a rerun works, its run folder holds symbolic links whose targets are absolute paths below the data root, so a data root that is moved while runs are active breaks them, as it breaks the paths that running wrappers hold.
- **116** (`116-state-links`): From 207 design 1: the run task of the engine makes one symbolic link in a run folder, at steps/<step>/output of a reused step, whose text is the absolute path of the output folder of that step in another run of the same workflow (207 LK1); no method of the store opens that place or anything below it, the cleanup weighs it as one entry and removes it as a link, and the folder it names stays (113 PK3; a probe of 207 design review 1 on macOS); 116 keeps it so and does not count a link at that one place as a fault of a run folder.
- **204**, for its designer and its row: From 207 design 1: a cancelled run is the base of a rerun like a failed one, and what its steps read decides what is reused (207 BA4, RU1, RU2); a step of the base whose last attempt is open or lost and names a process refuses the rerun while its wrapper lives (207 BA6); the entries of a cancelled base take no part (207 RU6); a rerun is cancelled like every run, and a cancelling take-up of a rerun still makes the links of 207 LK1 before anything of the close starts, which the second of 204 and 207 to land writes into its take-up, with one case.

The six paragraphs for 208, 211, 212, 304, 300 and 232 are those of iteration 1, word for word: nothing that iteration 2 changed reaches them. The paragraphs for 116 and 204 are new, in the words that design review 1 offered.

For the main session, beside the rows: no contracts task is needed; one frozen file of 203 changes by the ruling of design review 1, in the form of section 7.

## 10. The shape in code

| File | What | Lines, about |
| --- | --- | --- |
| `rerun.rs`, new | `Rerun`; `Engine::rerun` (RR1); `plan_reuse`, a pure function over the workflow, the states of the base and a closure that answers RU1's look; `rerun_params` (NR4) | 270 |
| `engine.rs` | The creation of a run behind `create` becomes one function that `create` and `rerun` share: it takes the trigger, the actor, the interval, the run attempt, the parameters and the origin of every step | +40 |
| `error.rs` | `RerunError`; `StepStartError::ReusedOutput` and `ReusedLink` | +125 |
| `attempt.rs` | The link of LK1 and LK2; the look of RU1; the two calls of LK3 | +45 |
| `run.rs` | LK1 before the take-up; LK3 in the start sequence | +45 |
| `lib.rs` | The exports; the crate text: four places of the file system, and rerun is no longer missing | +15 |

About 520 lines of product code, 270 of unit tests, and about 1 150 of acceptance tests in two new targets.

**The probe of iteration 2.** A scratch copy of the tree of this task after the merge of main `1133b0d`, so with 205, with a prototype of the interface and of 5.1 to 5.5 in the six-parameter shape, was built and run on macOS, in a build folder of its own, with `--locked --offline`: `cargo clippy -p pero-engine --lib -- -D warnings`; the unit tests of the crate (114 pass: the 113 of main and one that bounds `RerunError` at 128 bytes); a target `engine_rerun` with fifteen cases that takes in `engine_core/support.rs`, `engine_adopt/kit.rs` and `engine_check/kit.rs` with `#[path]`, unchanged (15 pass); a target `engine_rerun_real` with two cases (2 pass); `cargo clippy -p pero-acceptance --test engine_adopt --test engine_rerun --test engine_rerun_real -- -D warnings`; and the nine frozen engine targets with the eight lines of section 7 in place. Section 16 lists what it showed and what it did not.

## 11. How it is tested

### 11.1 Two targets

- `tests/acceptance/tests/engine_rerun/`: in the test process, with stand-ins. Its module `support` is the frozen file `tests/acceptance/tests/engine_core/support.rs`, and its module `kit` the frozen file `tests/acceptance/tests/engine_adopt/kit.rs`, both taken in unchanged with `#[path]` and `#[allow(dead_code)]` on the `mod` line, never copied. For the one case with a checker it takes in a third frozen file the same way, `tests/acceptance/tests/engine_check/kit.rs`, as a module with another name, `check_kit`: that file names nothing of its target but `crate::support`, so it compiles beside the kit of 203 (the probe shows it). What the target adds lives in a module of its own.
- `tests/acceptance/tests/engine_rerun_real/`: with a real wrapper, for the one thing that needs one: a real command reads a file of a reused step. Its module `support` is the frozen file `tests/acceptance/tests/engine_core_real/support.rs`, taken in the same way.

The acceptance test author adds these two folders and makes the change of section 7. Nothing else under `tests/acceptance/` changes. No case uses `pero_exe`, `get_program`, `get_envs` or `current_exe`.

### 11.2 The harness of `engine_rerun`

- TR1. Every await of a test goes through `pero_acceptance::within`, directly or through a function of the three frozen files. No test sleeps, and no test uses the polling helper of the harness. Time is the `ManualClock` of the fixture.
- TR2. **The base.** `B(s)` is the run of `demo/w` with the id `RunId::new(T0 − s s, 7)`. It is seeded as 203 TA3 says, through `Kit::seed_with`: the documents of a run of the body that the case names, with that id and `started_at`, then the step states of the case with that run id, then one run state with the status of the case and, for a finished status, `ended_at` one second after the start. The files of a run are named as 110 names them (`run.json`, `context.json`, `workflow.yaml`, `steps/<step>/state.json`). No event of the fixture records it. For every seeded state with the status `success`, the test creates `OUT(B(s), x)` with `std::fs::create_dir_all` and writes the file `made.txt` there, which holds the id of the step. A case says so when a folder is left out or removed.
- TR3. **The new run is `RID`:** the clock shows T0 and the entropy is 7, so the helpers of the two frozen files, which address the run `RID`, address the new run. `rerun(B, x)` in a case is `Engine::rerun(Rerun::new(B, step x, alice(), 7))` under `within`.
- TR4. The engine is `Kit::engine()` unless the case names a gate, the recording history or a checker. Its launcher is the launcher of the frozen kit: it answers `is_alive` from the script of the case and counts the questions by process (203 TA5). The engine alias of the kit of 203, `Adopting<G, H>`, has five parameters, so its checker is `NoChecker`; `adopt_of` and `Kit::driven_at` take such an engine, so every case that adopts uses one. *The engine with all three* is `kit.engine_gated(&kit.gate_at_once()).with_checker(checker)`, where `checker` is `check_kit::Scripted::new(&kit.fx, instructions)`: the gate of the kit that grants at once, the `FileStore` of the fixture as the history, and the scripted checker of 205, which records every request and answers from the instructions of the case. The helper of the target that calls `rerun` is generic over the gate, the history and the checker.
- TR5. The current version is `HEAD` + the body that the kit was made with. “Version 2 is W” means `Fixture::accept(W, None)` before the call.
- TR6. “`x` ends with code c at T0 + n s” is `Kit::ends`. “Nothing follows” is 203 TA7: the test waits for the last event that the case expects, calls `Fixture::settle`, and compares. A link is read with `std::fs::read_link`, and “`x` has no link” is a look that finds nothing.
- TR7. A document of the base is broken with `kit::write_file` (bytes that are no JSON) and taken away with `kit::remove_file`; the paths are those of `RunStore::run_files` and `step_files` of the fixture's store, with `state.json` as 110 names the file of a step state.
- TR8. The workflow bodies are those of the three frozen files (`ONE`, `CHAIN`, `DIAMOND`, `JOIN`, `FORK`, `PAR`, `PARAMS`, `POOL`, `PAIR`, `NOTE`, `CHAINH`, and `CHK2` of the check kit) and those that `test-cases.md` defines.
- TR9. **The order of the runs.** A tree with unfinished code of this crate runs `cargo test -p pero-engine --lib` and the engine targets only (200 Q6), each run under an explicit time limit, because a regression makes an engine test hang and not fail. First the targets in the test process: `engine_rerun` and the five frozen ones, `engine_core`, `engine_retries`, `engine_hooks`, `engine_adopt` and `engine_check`. Only when all of them are green on that tree, `engine_rerun_real` and the four frozen targets with a real wrapper (`engine_core_real`, `engine_retries_real`, `engine_adopt_real`, `engine_hooks_real`) are run, as a command of their own, under a limit of at least ten minutes, and never interrupted; after it `pgrep -fl "pero wrapper"` must list nothing. That is nine frozen engine targets and two new ones.

### 11.3 Real processes

200 Q1 to Q7 hold. The one case, 58, runs the base as a real run of the engine (`Real::run_to_its_end`), moves the clock of the engine by one second, and calls `rerun`; every command ends by itself at once, and no test sends a signal. The engine of `Real` has no checker, and the body of the case has no `check`. The limit KL10 gets no case: a frozen test would turn a limit into a promise.

### 11.4 Unit tests

The developer's, in `pero-engine`: the table of `plan_reuse`, the parameters of NR4, the texts of `RerunError`, the link helper and the two calls of LK3, `IdsTaken`, the variables of the space and the source root, and `rerun` on an engine with a gate, a history and a checker. `test-cases.md` lists them after the acceptance cases. Until `209-engine-unit-bench-bound` is merged, a unit test that waits on a stand-in hangs when it fails, so every run of the unit tests of the crate is started under a time limit.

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

- KL1. **The cleanup can take the input of a rerun away** (LK7). The rerun then fails at the step that needs it, with the reason of LK3, and its own rerun runs the step again. A finished rerun whose origin was removed keeps a link that names nothing; its `reused_from` still says where the output was, and nothing of Pero reads the link after the run has ended.
- KL2. **A step that reads an output it does not name in `needs`** is not protected by LK3: it finds a link that names nothing, and fails or not as its command decides.
- KL3. **A step whose definition changed between the versions is reused like any other** (A9): the person names the step to start from. A `check` that the current version gives such a step is not applied to the old result (RC1).
- KL4. **Two reruns of one base** have the same run attempt and may run side by side (A4).
- KL5. **What stands at the place of a link is left, and is not read as the output** (LK2, LK3). Pero makes nothing there but the link. A folder, a file or a link with another text that someone put there stays, and a step that needs the reused step then fails at its start, with a `detail` that names the place; a person removes what stands there and reruns.
- KL6. **A base whose step state holds an open attempt without a `process`**, which only a run that was given up can have, is not asked about (BA6): the step runs again.
- KL7. **The answer “unknown” of `is_alive` does not refuse** (BA6): the rerun is a command of a person, as a resume is.
- KL8. **A data root that is moved** to another path leaves every link of LK1 with the text of the old place. For a finished rerun nothing of Pero reads it: a later rerun takes the place from the store (RU1). In a rerun that is still active, a step that needs a reused step then fails at its start by LK3, with the text that the link holds, also when the old place still holds the files.
- KL9. **A rerun cannot change a parameter** (013 Q9), and a value of the base that the current version refuses refuses the rerun (NR4). No command then runs that interval again: `RunStartRequest` has no interval, so `run_start` makes a run of another interval. The base can be rerun again once a version is accepted that takes the value. And `overridden` of a rerun holds names whose values the caller of the first run of the chain gave, not the caller of the rerun, who can give none; contract 012 words the field as the names of the parameters whose value the caller gave.
- KL10. **The output of a reused step is shared and not protected from the commands.** The link gives the commands of the new run the folder of the origin itself. A command that writes below `$PERO_INPUTS_DIR/x/output` changes files of the origin run, and every other run that reuses that output reads the change. The engine and the store do not write there (RR6); nothing more is promised. Protecting the folder would take a copy or a mount, which D10 decided against.

## 15. Assumptions

The full entries, with the choices, are in `docs/open-questions.md` under `## 207-engine-rerun-reuse`. Six are for the person: A1, A2, A3, A5, A7 and A8.

- A1. The wider reuse rule (D4, RU3).
- A2. An output that is gone makes the step run again; a run that is gone is no base (D6, RU1, BA2).
- A3. The overrides of the base are carried, the defaults are the current ones, a refused value refuses the rerun (D8, NR4).
- A4. Two reruns of one base are not kept apart (KL4).
- A5. `recovered` and `failed` of a rerun go by the order of creation, not by the interval (D15, HN2).
- A6. A run that needs attention is no base; a cancelled run is one (D2, BA3, BA4).
- A7. A rerun is refused while a wrapper of a step that it would start lives; “unknown” goes on (D16, BA6).
- A8. A step whose reused input cannot be reached through the link of its run fails at its start; one frozen case of 203 changes (D11, LK3, section 7).
- A9. A changed step is reused like any other, and its result is not checked again (KL3, RC1).
- A10. The link is symbolic, its target is the absolute path of the store, and it is made by the run task; the folder behind it is shared with the origin and not protected from the commands (D10, LK1, KL10).
- A11. LK3 looks at the steps that a step names itself (LK4).
- A12. `skipped` in the base is no usable result (RU2).

## 16. Verified and not verified

Verified by the probe of iteration 2 (section 10), on macOS only, on the tree with 205:

- The interface in the six-parameter shape compiles and passes the linter of the library, and `RerunError` is at most 128 bytes (104 in the probe of iteration 1, on the same definition).
- The three frozen files `engine_core/support.rs`, `engine_adopt/kit.rs` and `engine_check/kit.rs` are taken into one new target with `#[path]`, unchanged, and that target passes the linter with `-D warnings`.
- A rerun on an engine on which `with_gate`, `with_history` and `with_checker` were all called: the base of `CHK2` with `a: success` and `b: failed`, rerun from `b`, asks the scripted checker once, with the request of `b`, and never for `a`; the run ends `success` (case 59).
- A rerun of a failed chain reuses the first step, names the base in `reused_from`, has the run attempt 2 and the trigger, makes the link before the first step starts, and ends `success` without a start of the reused step.
- LK3 as iteration 2 words it: with the origin removed, `b` fails with `start_failed` and the head of the text, its own output folder is there, the provider was not asked and nothing is launched; with a folder at the place of the link it fails the same way and the folder stays; with a link to another folder that opens it fails with the text `the link there names` and that folder; with the right link made beforehand the run goes on and the link stays.
- LK3 stands before the secrets: for a step with `secrets` whose reused input is gone, the events hold no `fetch` and the output folder of the step is there (case 62).
- BA6 and its order: of two steps of `PAR` whose wrappers both live, the first is named, its process was asked about once and the second never (case 60); a wrapper that lives is answered before a value that the current version refuses, and with the wrapper gone the answer is `Param` (case 61).
- After a rerun that ended, the entries of `Fixture::data_tree()` outside the folder of the new run are those from before the call, bytes included (case 2).
- A rerun of a rerun names the run that holds the output; `NoRun` and `NoStep` write nothing; a seeded rerun without links is adopted and gets them; one that was seeded with one link of two gets the other and keeps the first (case 63); a `reused` state whose key is no step of the workflow is adopted, gets no link and is not written (case 64).
- With a real wrapper: a real command reads a file of a reused step through the link; and a real command that appends below `$PERO_INPUTS_DIR/a/output` changes the file of the origin run (KL10).
- The nine frozen engine targets pass with the eight lines of section 7 in place: `engine_core` 72, `engine_retries` 27, `engine_hooks` 64, `engine_adopt` 117, `engine_check` 48, `engine_core_real` 8, `engine_retries_real` 2, `engine_adopt_real` 3, `engine_hooks_real` 3. After the real targets no `pero wrapper` process was left.
- The form of section 7: the eight lines are 8 added and 0 removed lines against the file of main; `cargo fmt --all -- --check` reports nothing for that file; `cargo clippy -p pero-acceptance --test engine_adopt -- -D warnings` passes.

Verified by design review 1, not by the designer: `PruneStore::remove_run` removes a finished run whatever the time is; a run folder with a link at `steps/<step>/output` is removed, the link counts as one entry, and the folder it names stays, on macOS.

Not built in the prototype, so shown by no run: NR4 beyond the defaults and one refused value; RR4; the order of RR1 beyond four cases; the gate by hand; the notifications; the unit case U13, whose claim case 59 shows from outside the crate. The prototype keeps the creation of the run inside `rerun.rs`; the shared function of section 10 is not built.

Not run: anything on Linux; the whole acceptance crate; `scripts/check.sh`.

Not verified by anybody: how 206 looks in code, which the designer did not read; that 204 lands as its unapproved design says; the line counts of section 10, which are estimates; what `std::fs::read_link` answers for a place that is no link on Linux (on macOS it is an error, which is all that LK3 needs; the words of the system after the head of the `detail` are compared by no case).
