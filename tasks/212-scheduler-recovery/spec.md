# 212-scheduler-recovery: specification

Design iteration 2. Part: Scheduler. Crate: `pero-scheduler`. Depends on 211, 203 and 014; 204, 207, 208 and 210 are merged as well. Read on main at e30dee5. What changed against iteration 1, finding by finding of design review 1, is in `notes.md`, “Changes in iteration 2”.

## 1. Scope

The row of the board: “Recovery after a restart from the active run markers: finished, still alive, lost”, with what the design reviews of 203, 204, 207, 208, 210 and 211 and the ruling on the acceptance tests of 211 added to it. Section 9 says for each of those texts where this document answers it.

In scope:

- `Scheduler::recover`, the one call that the daemon makes at its start: it lists the active run markers, hands each address to `Engine::adopt`, tells the gate of 211 of every run that was adopted, and then releases the gate and the schedule.
- What becomes of a run whose adoption failed (section 5.3).
- The report of the call: one entry for every marker.
- The acceptance tests of the recovery, in process, with the merged engine, the gate of 211 and the schedule of 210.

Out of scope, each with its owner:

- The engine’s side: `Engine::adopt`, the take-up, the watch of an attempt that was found open, the loss and `safe_to_restart` (203), the cancel (204), the rerun (207), the resume (208). All merged; none changes.
- The gate (211) and the schedule (210). Both merged; their behaviour does not change (section 7).
- Calling `recover` at the start of the daemon, its place between the first pass of the reload and the socket, the spawn of the loop of `Scheduler::run` after it (D12), and the exit code after its error: 300.
- The commands of the daemon: 304.
- A real daemon process that is stopped while a step runs and started again, with a real wrapper: 300. The failure test of the service setup (`KillMode=process`; concept, “Process tracking”) belongs to the task of `pero install`.
- An action that ends a run which no command of the first version can end (section 14, KL2): not built; a question for the person (A2).
- A second try of a failed adoption while the daemon runs, and a cancel of such a run by the daemon itself: not built (A1, A5).
- Anything of `docs/later.md` (section 15).

## 2. What is merged and what this design rests on

Each was read in the code on main; the acceptance cases hold them against the merged crates.

- **G1. `Engine::adopt`** (203 AD1 to AD13, with 204 AP1 to AP5). `adopt(&RunRef) -> Result<Adoption, AdoptError>`. It takes the run with `RunStore::take_run`, reads the run state, the context, the workflow copy of the run and its step states, and answers `Driven(StartedRun)`, `Finished(RunStatus)`, `NotActive` or `Leftover`. Until it answers it calls no gate, no provider, no launcher and no history and writes nothing, with two exceptions: the state of a run that it found finished, which it writes again so that the store removes the marker, and a run with a cancel request whose workflow copy or step states cannot be taken up, which it gives up and writes `cancelled`. When it answers `Driven`, the run task has done nothing yet. After an error the run keeps its marker and the engine does not hold it.
- **G2. What the run task of an adopted run does** (203 TU, WA, LS; 200 RC1). For an attempt that was found open: a result file is there, and its end is recorded; no result and the wrapper answers as alive, and the attempt is watched with one look every `WATCH_POLL` (two seconds of the clock); no result and the wrapper is gone, and the step is lost. A lost step that is `safe_to_restart` is started again once; otherwise the run comes to rest in `needs_attention`. These are the three cases of the concept, and they are the engine’s.
- **G3. The gate** (211 L23 to L31, L52 to L54, E6). `Limits` starts held. `adopted(StartedRun)` makes a run that was found `running` or `needs_attention` awaited and gives a run that was found `queued` without a cancel request a bound reservation. `release()` says that nothing more will be adopted. The gate opens inside `release()` when no run is awaited, otherwise inside the `Gate::run_again` of the last awaited run, which every such run asks as the first thing of the first poll of its run task. There is no other way out of the held state.
- **G4. The schedule** (210 S19 to S25). `Scheduler::load` reads `active_runs()` once and, for a workflow whose last interval file is behind, the run state and the context of its active runs; a scheduled run that exists, or whose run state does not read, raises the mark to its fire time. The scheduler is held until `release()`: a turn before it starts nothing and answers `None`. The first turn after it starts, for every entry that is due, the run of its latest fire time that has passed.
- **G5. The store** (110). `RunStore::active_runs()` answers the runs that have a marker in the order of `RunRef::list_order`, which is the newest run id first. `take_run` answers `Taken`, `Owned`, `NotActive` or `Leftover`; for `Leftover`, a marker whose run state does not exist, it removes the marker.
- **G6. The file store completes every call without giving way** (`CLAUDE.md`, “reading and writing small state files is done in place”; 211 E3). So an `adopt` over the file store completes in one poll, and so does `recover`: no run task is polled between its first `adopt` and its return. It is a property of the store and not of the trait; KL6 says what holds without it.
- **G7. The order of the first polls.** The run tasks of adopted runs are polled for the first time in the order of the `adopt` calls: the engine spawns each with `spawn_local`, and the local queue of Tokio is first in, first out. 203 states it in its line for 211: “every adopted run asks the gate as soon as its run task runs, in the order of the adopt calls”.
- **G8. `LimitedStarts`** (211 L39). `engine()` is the engine whose gate is `limits()`. A caller that has the starter cannot pair the engine with another gate.

## 3. Decisions

Each with the place it follows from. A decision that the concept does not cover is an assumption: it is listed in section 13 and in `docs/open-questions.md`.

- **D1. One call, a method of the loaded scheduler whose starter is `LimitedStarts`.** The three orders that the rows ask for are then held by the type and by one function body and not by the assembly: `load` has completed, because there is no scheduler without it (210, the row); the gate that is told and released is the gate of the engine that adopts (G8; 211 L54: “an `adopted` with the `StartedRun` of an engine that has another gate holds it for good”); and the gate and the schedule are released after the last adoption, in that order. A free function with four arguments, or three calls made by the assembly, would leave each of them to the caller.
- **D2. The recovery reads the markers and nothing else.** Concept, “Process tracking”: “After a restart the daemon reads only these markers and the folders of those runs; it does not touch finished runs”; `CLAUDE.md`, design rules. `recover` itself reads only the list; the folders of the runs are read by `Engine::adopt` (203, the row: “reads no run folder itself”).
- **D3. `recover` decides nothing about a run.** Whether a step finished, still runs or is lost, whether a run is cancelled, given up or at rest: every such decision is the engine’s, from the documents of the run (203 D3). `recover` passes an address in and an answer on.
- **D4. The runs are adopted one after the other, the oldest run id first.** One at a time, because the order is part of the behaviour (G7) and the cost is a handful of small reads for each run. Oldest first, because the gate serves requests in the order in which they asked (211 A4) and a run id starts with the start time of its run: a run that was created earlier asks earlier, as it would have without the restart. Assumption A4.
- **D5. A failed adoption changes nothing and stops nothing.** The run keeps its marker and its documents, the other runs are adopted, and the gate and the schedule are released all the same: one damaged file must not keep every workflow of the daemon from running. The daemon does not cancel such a run by itself; that is the default of 204 (A3, A4 there). Assumption A1, for the person.
- **D6. Nothing is tried again while the daemon runs.** No task and no timer adopts later. A run whose adoption failed is tried again at the next start. Lightness budget; assumption A5.
- **D7. A list that cannot be read ends the start.** `recover` answers an error and releases nothing; the assembly ends with the exit code 1 and the service manager starts the daemon again (concept, “Daemon supervision”). Starting the schedule beside runs that nobody adopted would be worse than not starting. Assumption A6.
- **D8. A report, not only a log.** `recover` answers with what became of every marker. The assembly may use it or drop it; the tests read it. It is a value of the call and not a state that the daemon keeps.
- **D9. No task, no timer, no clock, no state.** `recover` is one future of its caller. It adds no field to `Scheduler` or `Limits` and keeps nothing after it returns. `CLAUDE.md`, “Clock”; lightness budget.
- **D10. The recovery does not wait for the run tasks.** It returns when every marker was handed to the engine, not when the gate has opened or a run has come to rest: a step that was found alive can run for hours. Assumption A7.
- **D11. No new dependency, no change of a contract, no change of `pero-engine`.**
- **D12. The loop of the schedule is spawned only after the recovery has returned.** Concept, “Intervals”: “If the daemon was down at a scheduled moment, the most recent missed run of a workflow still fires at startup”; 210, section 9, the row of 300: “the adoption of 212 and Scheduler::release, spawn_local of Scheduler::run, then the socket”. The order decides whether that run is started (G7, R50): a loop that is spawned between `load` and `recover` and not polled before `recover` stands before the run tasks of the adopted runs in the local queue, takes its first turn before any of them was polled, and with `max_runs` 1 and `skip` skips the fire time that was missed beside a run whose last step ended while the daemon was down (design review 1, F1). Spawned after `recover`, the loop stands behind them. The order is the assembly’s to keep; nothing in this crate refuses the other one (KL9).

## 4. Interface

Everything below is public in `pero_scheduler` and exported from its root. Nothing that exists changes its signature.

### 4.1 Types of other crates that appear

`pero_engine::{AdoptError, Adoption, Engine, ResultChecker, StartedRun, StepLauncher}`; `pero_config::SecretProvider`; `pero_state::{HistoryStore, RunStore, StorageError, WorkflowStore}`; `pero_contracts::api::{RunRef, RunSummary}`; `pero_contracts::state::RunStatus`. Of this crate: `Scheduler` (210), `LimitedStarts` and `Limits` (211).

### 4.2 The call

In `crates/pero-scheduler/src/recover.rs`, a new file.

```rust
impl<S, P, L, H, C> Scheduler<S, LimitedStarts<S, P, L, H, C>>
where
    S: RunStore + WorkflowStore + 'static,
    P: SecretProvider + 'static,
    L: StepLauncher + 'static,
    H: HistoryStore + 'static,
    C: ResultChecker + 'static,
{
    /// The recovery at the start of the daemon: adopts every run that has a marker, tells
    /// the gate of each run that was adopted, and then releases the gate and the schedule.
    /// Must be called on the local runtime. The daemon calls it once, after `load`, before
    /// it spawns the loop of `Scheduler::run` and before it serves a command.
    pub async fn recover(&self) -> Result<Recovery, RecoverError>;
}
```

The bounds are those of `LimitedStarts`. A `Scheduler` whose starter is another type, such as the bare engine that 210 also accepts, has no `recover`. No item asks for `Send`.

### 4.3 The report

```rust
/// What a recovery made of the markers: one entry for each, in the order of the adoptions.
#[derive(Debug)]
pub struct Recovery {
    pub runs: Vec<RecoveredRun>,
}

/// One marker.
#[derive(Debug)]
pub struct RecoveredRun {
    /// The address that the marker names.
    pub run: RunRef,
    pub outcome: RecoveryOutcome,
}

/// What became of one marker.
#[derive(Debug)]
pub enum RecoveryOutcome {
    /// `Adoption::Driven`: the run has a run task again, and the gate was told. The summary
    /// is that of the `StartedRun`: the run as it was found.
    Driven(RunSummary),
    /// `Adoption::Finished`: the run was found finished, or was given up, and has lost its
    /// marker.
    Finished(RunStatus),
    /// `Adoption::Leftover`: the marker of a run that was never created, now removed.
    Leftover,
    /// `Adoption::NotActive`: the marker was gone when the run was taken.
    NotActive,
    /// `Engine::adopt` answered an error. The run keeps its marker and nothing drives it.
    Failed(AdoptError),
}
```

The three types derive `Debug` only: `AdoptError` is neither `Clone` nor `PartialEq`. `RecoveryOutcome` is not `#[non_exhaustive]`.

### 4.4 The error

In `crates/pero-scheduler/src/error.rs`, beside `LoadError`.

```rust
/// Why a recovery did not take place.
#[derive(Debug, thiserror::Error)]
pub enum RecoverError {
    #[error("cannot list the active runs")]
    ActiveRuns(#[source] StorageError),
}
```

Not `#[non_exhaustive]`. It is the shape of `LoadError::ActiveRuns`, and the value is as small.

### 4.5 How the assembly calls it

```rust
let limits = Rc::new(Limits::new(config.max_steps(), Rc::clone(&spaces)));
let starter = Rc::new(LimitedStarts::new(engine, Rc::clone(&limits)));
let scheduler = Rc::new(
    Scheduler::load(Rc::clone(&store), Rc::clone(&spaces), Rc::clone(&starter), clock, entropy)
        .await?,
);
// Scheduler::changed for every workflow that the first pass of the reload removed (210).
let recovery = scheduler.recover().await?;
// Only now spawn_local of Scheduler::run (D12), and then the socket.
```

`store` is the same `Rc` that the engine was built over. The loop of `Scheduler::run` is not spawned before `recover` has returned.

## 5. Behaviour

Every statement can be shown by a test or, where marked (reading), by reading the code.

### 5.1 Words

- **The engine** is `LimitedStarts::engine()` of the starter that `Scheduler::load` was given, **the gate** is `LimitedStarts::limits()` of the same starter, and **the store** is the store that `load` was given.
- **An address** is one `RunRef` of the answer of `active_runs()`.
- A run is **found** with a status: the status of its run state on disk when it is adopted.
- **Settled**: every task of the runtime has run as far as it can without an event from outside the thread of the runtime (the test cases, section 1).

### 5.2 The call

- **R1.** `recover` calls `RunStore::active_runs()` of the store once. It lists nothing else: no run folder, no history, no workflow.
- **R2.** When that call answers an error, `recover` answers `Err(RecoverError::ActiveRuns(source))`. Nothing was taken or adopted, and neither the gate nor the schedule was released. A later call starts from the beginning.
- **R3.** The addresses are adopted in ascending order of the run id, then of the space name, then of the workflow name, by the `Ord` of `RunId`, `SpaceName` and `WorkflowName`. That is the oldest run first, whatever order the store answered in.
- **R4.** For each address, in that order, `recover` calls `Engine::adopt(&address)` of the engine once and awaits the answer before it goes on to the next. It reads no document of a run itself.
- **R5.** For `Ok(Adoption::Driven(started))` it takes `started.summary().clone()` for the report and calls `Limits::adopted(started)` of the gate. Nothing is awaited between the answer of `adopt` and that call. The outcome is `Driven(summary)`.
- **R6.** `Ok(Adoption::Finished(status))` gives the outcome `Finished(status)`, `Ok(Adoption::Leftover)` gives `Leftover`, and `Ok(Adoption::NotActive)` gives `NotActive`. Nothing more is done for such an address: the store has removed the marker inside `adopt`, or there was none.
- **R7.** `Err(error)` gives the outcome `Failed(error)`, and the recovery goes on with the next address. Nothing more is called for that run (section 5.3).
- **R8.** After the last address, also when the list was empty and also when every adoption failed, `recover` calls `Limits::release()` of the gate and then `Scheduler::release()` of itself. Nothing is awaited between the last call of R5 and these two, or between the two.
- **R9.** The answer is `Ok(Recovery { runs })` with exactly one entry for every address of the list, in the order of R3. `run` is the address.
- **R10.** When `recover` has answered `Ok`, `Scheduler::is_released()` is true. Over a store that completes its calls without giving way, as the file store does (G6), `Limits::is_open()` is then true exactly when no run was adopted that was found `running` or `needs_attention`. Otherwise the gate opens when each such run has asked `Gate::run_again`, which is once the tasks have settled (G3), with no further event.
- **R11.** `recover` calls nothing else. In particular it calls neither `Engine::start_run`, `rerun`, `cancel`, `resume` nor `notify_failed`; not `Limits::reserve`; not `Scheduler::turn`, `run` or `changed`; no method of `WorkflowStore`; no method of `RunStore` but `active_runs`; not the clock and not the launcher. It spawns no task and starts no timer. (reading)
- **R12.** A second call is not refused. It reads the list again and adopts: a run that the engine holds answers `AdoptError::Held` and is reported as `Failed(AdoptError::Held)`, with the line of the log that R45 gives for it, which does not say that the run is tried again; a run whose adoption had failed is tried again; the two releases do nothing. The daemon makes one call (section 8, the row of 300).

### 5.3 A run whose adoption failed

- **R13.** `recover` writes and removes nothing for it. Its marker and every document of it are as they were found (203 AD11). The store may own the run from then on, which changes nothing for a later `adopt`, `cancel` or `resume`: they go on through `Take::Owned`.
- **R14.** The engine does not hold it: it has no run task, nothing watches its attempts, and nothing asks about, waits for or stops a process of it. A wrapper of it that still runs goes on to its end and writes its result, which nobody reads until the run is taken up.
- **R15.** The gate is not told of it: no limit counts its run or its steps (211 K4), and the gate does not wait for it (R8).
- **R16.** For the schedule the run is what `load` made of it (G4): a scheduled run that exists, or whose run state does not read, has raised the mark to its fire time, so no second run is started for that fire time. `recover` does not change that, and the schedule is released all the same (R8).
- **R17.** The daemon does nothing more about it while it runs: no cancel, no resume, no request in its run state, no second try. The `recover` of the next start of the daemon tries it again.
- **R18.** What a command then finds is the engine’s to say; it is listed here for 304 and for the person. By the cause of the failure:

  | `AdoptError` | Cause | `Engine::cancel` (204) | `Engine::resume` (208) | The next start |
  | --- | --- | --- | --- | --- |
  | `UnknownSpace` | A run without a cancel request whose space is not configured (203 K8) | The engine has no error for it: a call would drive the run and cancel it, without its `always` commands (204 CA6, HK5). No API command reaches the space (204 KL7), and the daemon does not call it (R17) | `UnknownSpace` | Adopted when the space is configured again; else the same error |
  | `Read`, for the run state | `run.json` does not read | `Read`; the marker stays (204 KL6) | `Read` | The same error, until the file is repaired |
  | `NoRunState` | The run state vanished after the store had taken the run | `NoRunState` | `NoRunState` | `Leftover`: the marker is removed |
  | `NoContext`, or `Read` for the context | The context is missing or does not read | `NoContext` or `Read`; the marker stays (204 KL6) | The same | The same error |
  | `Read` for the copy or a step state, `Workflow`, `StepState` | The workflow copy or the step states cannot be taken up | The run is **given up**: the processes that its step states name are asked to stop, the run is written `cancelled`, and the marker is removed (204 GU1 to GU4) | `Read`, `Workflow` or `StepState` | The same error |
  | `Write` | The state of a finished run, or of a run that is given up, could not be written | Writes again: `Finished`, or gives up again | `NotWaiting` | Tried again; `Finished` when the write succeeds |
  | `Take` | `take_run` failed | `Take` | `Take` | Tried again |
  | `Held` | The engine already holds the run: only at a second call (R12) | The run is driven | The run is driven | Nothing to do |

- **R19.** Every view shows such a run as its files read, and it has its marker, so it is among the active runs. No answer of the API says that it was not adopted; the log says it at every start (R45). What `run_show` and `run_list` answer for a run whose run state does not read is 304’s to say.

### 5.4 The gate

With the engine and the gate of 211. “At the return” means: after `recover` has answered and before anything else is awaited.

- **R20.** At the return every adopted run is known to the gate: `Limits::reserve` counts a run that was found `running`, `needs_attention` or `queued` without a cancel request, before any run task was polled (211 X9).
- **R21.** A run that was found `queued` does not overtake a run of the same workflow that was found `running`: with `max_runs` 1 it stays `queued` and nothing of it is launched until that run has ended, whichever of the two has the older id.
- **R22.** A step that is ready in a run that was found `running` is not started while an attempt that was found running in another run holds the only place of the global limit, whichever of the two runs has the older id. After the settling `steps()` says one running and one waiting. The step is started when that attempt has ended.
- **R23.** The same for the only place of a pool: `pools_of` says one running and one waiting for the pool, and `steps()` one running and one waiting under the global limit.
- **R24.** Of two runs that were found `running`, each with a step that is ready, and one place: the step of the run with the older id is started (R3, G7).
- **R25.** A run that was found in `needs_attention` keeps the place of its workflow after the recovery (203 RG4; 211 X6).

### 5.5 The schedule

With the schedule of 210. The crash states K2 and K3 are those of 210 S19.

- **R26.** No turn starts a run before `recover` has answered `Ok`: a `turn` before it answers `None` and creates nothing, also when a fire time was missed, and a `Scheduler::run` that was spawned before it does nothing until then. After it, the next turn starts what is due. The part about a loop that was spawned before is a statement about the held schedule; it is not an order that the daemon uses (D12, R50).
- **R27.** K3. A scheduled run that was created before a crash and whose last interval file was not written is not started a second time, whatever the adoption finds: (a) its attempt still runs; (b) its attempt ended while the daemon was down; (c) its wrapper is gone and left no result; (d) the run had finished and kept its marker. In each, the turn after the recovery creates no run for that fire time.
- **R28.** K2. A marker whose creation was interrupted, so that its run state does not exist, is reported as `Leftover` and is gone after the recovery, and the turn after the recovery starts one run for its fire time.
- **R29.** A scheduled run whose run state does not read is reported as `Failed(AdoptError::Read)` and keeps its marker, and the turn after the recovery starts no run for its fire time (R16).
- **R30.** A fire time that passed while the daemon was down is decided against what the recovery found, at the first turn after it, also when that turn comes before any run task was polled (R20). With `max_runs` 1: beside a run that was found `running`, `on_overlap: skip` skips it, and the fire time is settled as 210 S13 says; `on_overlap: queue` creates one run, which stays `queued` until the run that was found has ended; and when the run that was found has ended before that turn, one run is started.
- **R50.** (Added in iteration 2.) When the loop of `Scheduler::run` is spawned after `recover` has returned (D12), its first turn comes after the first poll of the run task of every run that was adopted (G7). A run that was found `running` with the result of its last attempt there, in a workflow that has no hook due in the close of that run and whose notification list for the event of that close is empty, the default of its space included, and with a checker of the engine whose answer is ready at once, as `NoChecker` is, ends in that first poll: the end of the attempt is recorded, the close does nothing, the finished state is written and the marker is removed, and the run history is not asked. So with `max_runs` 1 and `skip` the first turn starts one run for the fire time that was missed, with no event from outside the thread of the runtime between the return of `recover` and the creation of that run. KL5 says which workflows do not get that run.

### 5.6 What the engine makes of an adopted run

These are statements of 203, 204 and 208. They are listed because the row asks for them through the recovery, and the cases show each through `recover` with the gate in place.

- **R31. Finished.** A run that was found `running` with an open attempt whose result file is there: the end of the attempt is recorded, nothing is launched a second time, and a run whose last step it was ends; its marker is removed.
- **R32. Still alive.** A run that was found `running` with an open attempt that has no result and whose wrapper answers as alive: nothing is launched, the step reads `running`, and the attempt holds its place under the global limit. When its result is there and one wait of the watch has passed, its end is recorded.
- **R33. Lost, not safe to restart.** No result, and the wrapper is gone: the step reads `lost`, the run comes to rest in `needs_attention` and keeps its marker, and nothing is launched.
- **R34. Lost, safe to restart.** The same for a step with `safe_to_restart: true`: the step is started again, with a second attempt, and the run stays `running`.
- **R35. Found in needs attention.** The run is adopted and rests: nothing is written and nothing is launched. Once its run task has come to rest, which is at the settling, `Engine::resume` of it answers `Ok` and the lost step is started again. The recovery itself never resumes (R11).
- **R36.** A run that was found in `needs_attention` with a step that already reads `waiting_for_retry` (208 GP1): nothing of it starts, whatever the clock says, and it rests.
- **R37.** A run that was found `running` with a resume request and a step that reads `waiting_for_retry` (208 GP2): the step is started.
- **R38.** A run that was found `running` with a cancel request: it is reported as `Driven` with `cancel_requested: true` and cancels itself: its open attempt is asked to stop once, and after the end of that attempt the run reads `cancelled` and has no marker.
- **R39.** A run that was found `queued` with a cancel request: it is reported as `Driven`, the gate does not wait for it, nothing of it is launched, and it reads `cancelled`.
- **R40.** A run with a cancel request whose space is not configured: it is reported as `Driven` and reads `cancelled` afterwards; no `always` command is launched.
- **R41.** A run with a cancel request whose step states cannot be taken up: it is reported as `Finished(cancelled)`, it has no marker after the recovery, and the gate does not wait for it.
- **R42.** An `always` entry that is found open in a run with a cancel request is watched to its end and is not asked to stop.
- **R43.** A rerun is adopted like every run (207 RS1 to RS3). `recover` passes the address only, so nothing of it is particular to a rerun, and no case of this task repeats the cases of 207.

### 5.7 The log

Through the `log` facade. No line holds a secret value: the lines hold ids, names, statuses and the texts of errors of the store and the engine.

- **R44.** For every outcome `Finished`, `Leftover` and `NotActive`, one line at `info` with the run id, the workflow and the space, and for `Finished` the status. For `Driven`, `recover` logs nothing: the engine logs the adoption (203).
- **R45.** For every outcome `Failed` but `Failed(AdoptError::Held)`, one line at `error` with the run id, the workflow and the space, the text of the `AdoptError` and of each of its sources, and the words that the run keeps its marker and is tried again at the next start of the daemon. For `Failed(AdoptError::Held)`, which only a second call meets (R12), one line at `warn` with the run id, the workflow and the space and the words that the engine of this daemon already holds the run; the line does not say that the run keeps its marker or is tried again, and no line at `error` is written for it.
- **R46.** At every answer `Ok`, one line at `info` with the number of markers and the number of each outcome.
- **R47.** For an answer `Err`, `recover` logs nothing: its caller has the error.

### 5.8 Cost

- **R48.** After `recover` has returned, neither the scheduler nor the gate holds anything that it did not hold before, beyond what `adopted` keeps for a run (211 L27). The report belongs to the caller.
- **R49.** `recover` awaits only the calls of the store and of the engine named in R1 and R4. (reading)

## 6. The start of the daemon, step by step

What happens in which order, with the calls. Steps 1 to 3 and 5 are the assembly’s (300); step 4 is this task.

1. The gate: `Limits::new(max_steps, spaces)`. It is held. `LimitedStarts::new(engine, limits)` puts it into the engine.
2. The schedule: `Scheduler::load(store, spaces, starter, clock, entropy)`. It lists the markers once, raises the mark of a workflow for a scheduled run that exists (G4), and is held.
3. `Scheduler::changed` for what the first pass of the reload removed (210). The calls are kept.
4. `scheduler.recover().await`:
   1. `RunStore::active_runs()`; the addresses are sorted (R3).
   2. For each address `Engine::adopt`, and for `Driven` at once `Limits::adopted` (R4, R5). The run tasks are spawned and not yet polled (G6).
   3. `Limits::release()`. The gate opens here when no run is awaited.
   4. `Scheduler::release()`.
5. Only when step 4 has returned: `spawn_local` of `Scheduler::run` (D12). Then the socket.
6. The runtime polls the run tasks, in the order of the adoptions (G7), and after them the loop, which was spawned after them. Each run that was found `running` or `needs_attention` asks `Gate::run_again` and then `Gate::step_again` for every attempt that was found open; the last of them opens the gate. A run that was found `queued` asks `Gate::run`, and a step that is ready asks `Gate::step`; both are served by the rules of 211. A run whose last attempt has its result and whose close has nothing to do ends here (R50).
7. The first turn of the schedule starts what is due, through `LimitedStarts::start_scheduled`, measured against what the gate counts then (R20, R30).

Why this order. `load` before the first `adopt`: an adoption can remove a marker (`Finished`, `Leftover`), and `load` must have seen the marker of a scheduled run that finished to raise the mark for it (R27 (d)). `adopted` before the next `await`: a run that was found `queued` and is handed over after it has asked `Gate::run` is counted twice until it ends (211 L27, L38). `Limits::release` after the last adoption: a gate that is released earlier opens before it knows what was found running (case F6 of the fault table). `Limits::release` before `Scheduler::release`: the counts do not need it, it keeps the order readable (211, section 8). The loop after `recover`: the local queue is first in, first out (G7), so a loop that is spawned between `load` and `recover` and was not polled before `recover` takes its first turn before the run task of any adopted run was polled. A run whose last attempt ended while the daemon was down still counts then as it was found, and with `max_runs` 1 and `skip` the fire time that was missed is skipped and settled, in every workflow. Spawned after `recover`, the loop stands behind the run tasks, and such a run has ended before the first turn unless its close gives way (R50, KL5). A loop that was spawned before and had been polled before `recover` waits for the release and stands behind the run tasks as well (case 27), but whether it was polled is not something the assembly should have to know.

## 7. What does not change, and what is not built

- `pero-engine`, `pero-state`, `pero-config` and the contracts do not change.
- In `pero-scheduler`, `limits.rs`, `start.rs`, `read.rs` and `manual.rs` do not change. `scheduler.rs` changes in one way only: `recover` needs the store and the starter of the scheduler, so the two fields become `pub(crate)`, or the developer gives the module two accessors; no behaviour of `Scheduler` changes. `error.rs` gets `RecoverError`; `lib.rs` gets the module, the exports and a paragraph of its documentation.
- No frozen file under `tests/acceptance/` changes.
- The recovery asks no question of a process itself. The liveness check by PID and process start time is `pero_platform` behind `StepLauncher::is_alive` (014, 203 A8), which the run task of an adopted run calls. That is the whole of the dependency on 014.

## 8. Rows for the board

For each task, first the paragraph that its row gets, in board form, for the design reviewer to confirm; then what the designer of that task may want to know beyond it.

### 300 (the assembly)

For the row: “From 212 design 2: the recovery is one call, Scheduler::recover, on the Scheduler whose starter is the LimitedStarts of 211. The engine and the scheduler are built over the same Rc of the file store. The order at the start is: the gate and the LimitedStarts around the engine, the first pass of 222, Scheduler::load, Scheduler::changed for what the first pass removed, then Scheduler::recover, awaited to its end exactly once, then spawn_local of Scheduler::run, then the socket. The loop of Scheduler::run is spawned only after recover has returned, as the row of 210 orders: a loop that is spawned between load and recover takes its first turn before the run task of any adopted run was polled, and with max_runs 1 and on_overlap skip a fire time that was missed is then skipped beside a run whose last step had ended while the daemon was down. No command is served before recover has returned, and the socket is opened without waiting for Limits::is_open. An error of recover, which means that the list of the markers could not be read, ends the start with the exit code 1 like an error of load; an Ok whose report holds failed adoptions does not. Nothing else in the daemon calls Engine::adopt, Limits::adopted, Limits::release or Scheduler::release. The acceptance tests of 300 show a real daemon process that is stopped while a step runs and started again: the step is not started a second time and its run ends; a step that ended while the daemon was down; a step whose wrapper was killed meanwhile, with and without safe_to_restart; the error line in the log for a run whose adoption failed; and a fire time that passed while the daemon was down beside a run whose last step ended meanwhile, in a workflow without a hook and without a notification list of its own or of its space: the run of that fire time is started. The same start with a hook or a notification list is not frozen while A8 of 212 waits for the person.”

Beyond the row. `recover` logs by itself (R44 to R46); the assembly need not log the report. With the file store `recover` completes in one poll, so nothing else of the assembly runs in between; over another store it would, which is why the socket comes after it. A `recover` whose future is dropped before it completes leaves the gate and the schedule held (KL7): the assembly awaits it. Nothing in `pero-scheduler` refuses a loop that is spawned too early (KL9), so the order of the row is held by the assembly and by its acceptance test for the missed fire time, which is the only test of that order with a real daemon: the case 45 of this task holds the order in process, with the file history. The step of the workflow in that test of 300 should have no result check either: a checker that gives way would be a third place at which the close of the found run lets the first turn pass (KL5), and main has no such checker to try. The failure test of the concept for `KillMode` needs the service setup and belongs to the task of `pero install`; it rests on the same call.

### 304 (the run commands of the daemon)

For the row: “From 212 design 2: no command takes part in the recovery, and the socket serves commands only after Scheduler::recover has returned, so a command never meets a run that is being adopted at the start. A run whose adoption failed keeps its marker, is held by no engine and is known to no gate; the views show it as its files read, and no answer says that it was not adopted. run_cancel and run_resume of such a run go to Engine::cancel and Engine::resume as for every run: a cancel gives the run up when its workflow copy or its step states are unusable, and both answer a typed error, which 304 maps, when its run state or its context is missing or does not read. A run of a space that is not configured is reached by no command (204 KL7). Limits::reserve counts every adopted run from the return of recover on, also while Limits::is_open is still false, so run_start and run_rerun need no wait for the gate. A resume of a run that was found in needs attention answers NotAtRest only while the run task of its adoption still watches an attempt or runs its attention close (208 RC6). daemon_status has no member for runs that were not adopted.”

Beyond the row. A run that was found at rest with nothing open comes to rest in the first poll of its run task, so a resume after the socket is open finds it at rest. `Engine::cancel` has no error for a space that is not configured: it would drive such a run and cancel it (204 CA6); only `Engine::resume` answers `UnknownSpace`. The table of R18 lists the answers of `cancel` and `resume` by the cause of the failed adoption. What `run_show` and `run_list` answer for a run whose run state does not read is 304’s to decide (R19).

### 212 itself

For the acceptance test author: “From 212 design 2: the target tests/acceptance/tests/scheduler_recovery takes the five frozen support files in by path and unchanged, under the module names support, adopt_kit, cancel_kit, bench and own; they build together in one target with no clash of names, shown by a run. There are 46 cases. Every case is in process on the local test flavor with the ManualClock of the fixture, and none starts the pero binary or a real wrapper. The engine of the rig has NoHistory and the engine of the kit has the file store as its history; case 45 alone gives the engine of the rig the recording history of the kit, which passes every query on to the file store, and spawns the loop of Scheduler::run after the recovery with nothing awaited in between. What a case reads at the return it reads with nothing awaited after recover, and the reading of is_open at the return is not left out of the cases 20 to 23. A launch, and a state that is written after one, is waited for by its event under the watchdog and never read after a settling alone. No case shows a missed fire time beside a run with a hook or a notification list: A8 of 212 waits for the person.”

For the developer: “From 212 design 2: recover is one function in crates/pero-scheduler/src/recover.rs with the names of the specification, sections 4.2 to 4.4; RecoverError stands in error.rs. The fields store and starter of Scheduler become pub(crate) or get two accessors, and nothing else of scheduler.rs, limits.rs or start.rs changes. No await stands between the answer of Engine::adopt and Limits::adopted, between the last adopted and Limits::release, or between the two releases, and a list that cannot be read releases nothing. The addresses are sorted by the run id, then the space, then the workflow; the list of the store turned round is not that order (case 46). The line of the log for AdoptError::Held is at warn and promises no second try (R45). recover takes no turn of the schedule and spawns nothing. Nobody has run the unit cases U1 to U5 or the wording of the log lines, and nothing ran on Linux. An implementation of the design reviewer with this shape passed clippy with warnings denied, the 38 unit tests of the crate and the frozen targets scheduler_limits and scheduler_schedule.”

For the code reviewer: “From 212 design 2: RD1 to RD3 are held by reading alone, because two faults of the order cannot be seen over the file store: the StartedRuns handed to Limits::adopted in a second loop after the adoptions, and Scheduler::release called before the adoptions. The faults F1 to F10 of test-cases.md, section 10, are seeded one at a time, and each fails at least the cases that its row names; the designer ran all ten in iteration 2 against probes of all 46 cases, and design review 1 ran F1 to F8 against an implementation of its own with the same result for the 44 cases of iteration 1. The log lines hold no secret value, and the line of a failed adoption names every source of the AdoptError.”

### For the follow-up list, not a row

For the list: “Of the unit tests that the code review of 210 left for 211 and 212, 212 takes none: the findings 3, 5 and 6 are about the schedule and not about the recovery, and stay on the list for the backlog.”

### For the contracts owner, not a row and nothing for this task

If the person answers A1 with a wish to see runs that were not adopted through the API, `DaemonStatus` needs a member for them; that is a contracts task first, and this design does not ask for it.

## 9. The texts of the row, and where each is answered

| From | The text, in short | Where |
| --- | --- | --- |
| 203 | At the start, after the engine is built and before the schedule starts a run, `adopt` for every address of `active_runs()`; reads no run folder itself | R1, R4, R11, R26; D2, D3 |
| 203 | `Driven` needs nothing more; every other answer and every error is logged; an error leaves the marker for the next start | R5 (with the call that 211 added), R44, R45, R13, R17 |
| 203 | What 212 does with a run whose adoption failed; a run of a space that is not configured keeps its marker | Section 5.3; A1 to A3; cases 6 to 13 |
| 203 | How it tells the gate that every marker was adopted | R8: `Limits::release()` |
| 203 | Nothing of 203 makes 212 wait for 204 | Moot: 204 is merged; R38 to R42 |
| 204 | A run found with a cancel request answers `Driven` and cancels itself, also in a space that is not configured and then without `always`; `Finished(cancelled)` when it cannot be taken up | R38 to R41; cases 40 to 43 |
| 204 | An `always` entry that such a run has open is watched and not stopped | R42; case 44 |
| 204 | 212 may call `Engine::cancel` with `Actor::Daemon` for a failed adoption; whether the daemon does is a question for the person; the default is that it does not | R17: it does not. A1, for the person, with that choice. R18; cases 11 and 13 |
| 207 | Nothing new: a rerun is adopted like every run | R43; no case |
| 210 | `load` must have completed before the first `adopt` | D1: the type; section 6 |
| 210 | After the last adoption, also when one failed, `Scheduler::release`; no turn starts a run before | R8, R26; cases 6 to 12, 26, 27 |
| 210, its row of 300 | The adoption of 212 and `Scheduler::release`, then `spawn_local` of `Scheduler::run`, then the socket | D12; section 6, step 5; R50; case 45; the row of 300 in section 8 |
| 210 | The tests show K3, alive or dead, and K2 | R27, R28; cases 28 to 32 |
| 210 | A run whose run state cannot be read counts as a run that exists; 212 reports a failed adoption and keeps the marker | R29, R13, R16; cases 8 and 33 |
| 208 | The recovery never calls `Engine::resume` | R11, R17, R35 |
| 208 | A run found in needs attention is adopted and rests; a later resume finds it | R35, R25; cases 25 and 37 |
| 208 | Needs attention with a step that reads `waiting_for_retry`: nothing starts; the attention close, a later resume and a cancel are as 208 GP5, GP1 and RC9 say | R36; case 38. The rest is shown by the frozen cases of 208 and not repeated |
| 208 | Running with a resume request: the steps that wait for their restart start | R37; case 39 |
| 208 | A resume that arrives while a run is being adopted waits; `NotAtRest` while the adopted run task still works | The engine’s (208 RE2, RC6). Nothing arrives during the recovery: the socket opens after it (section 8, 300). Section 8, 304, beyond the row |
| 208 | A run whose adoption failed is not resumed either | R18 |
| 211 | The gate starts held | G3 |
| 211 | `adopted` in the turn in which `adopt` answered, before the next `await` | R5; case RD1 |
| 211 | `Limits::release` once after the last `adopt`, also when one failed, before `Scheduler::release` | R8; fault F6 |
| 211 | The gate opens by itself when every adopted run that is not queued has asked `run_again` | R10 |
| 211 | A failed adoption is not named to the gate; 212 says what becomes of it | R15; section 5.3 |
| 211 | The tests show `is_open` after the recovery, a queued run that does not overtake, and a ready step that waits for the only place, with the markers in both orders | R10, R21 to R23; cases 18 to 23 |
| The ruling on the tests of 211 | What “settled” bounds, and what is waited for by its event | Test cases, section 1; every case that waits for a launch or for a state written after one |
| The ruling on the tests of 211 | The commands of a notification ask the gate only after a read of the run history, which the file store also makes on a blocking thread | Test cases, section 1, “The history”; KL5 (b), where that read decides what becomes of a missed fire time; case 45 for a workflow without a list |

## 10. How it is tested

One new acceptance target, `tests/acceptance/tests/scheduler_recovery/`, a folder with `main.rs`; the manifest of the acceptance crate needs no change. Everything is in process, on `#[tokio::test(flavor = "local")]`, with `ManualClock`. No case starts a `pero` binary or a real wrapper, and none waits for real time. `test-cases.md` says how the support files are taken in, how a daemon at its start is built, and what “settled” means.

The cases call `Scheduler::recover` on a scheduler that was loaded over the store of the case, with the merged engine behind `LimitedStarts` and a new `Limits`. The state that an earlier daemon left is built on disk by the kits of 203 and 204. So every case runs the real `load`, the real `adopt`, the real gate and, where it makes a turn, the real schedule.

What no case of this task shows, and who shows it. The engine of most cases has `NoHistory`, whose answer is ready at once, so those cases cannot meet the read of the run history that a notification list causes (KL5 (b)). Case 45 has the file history and shows the other side: a workflow without a hook and without a list gets its missed run and the history is not asked. A missed fire time beside a run with a hook or with a notification list is shown by no case of this task, on purpose: it is what A8 asks the person, and a frozen case would be changed by the answer. The designer and the design reviewer have shown it by runs (section 17). With a real daemon, 300 shows the start without a hook and without a list; the start with one is frozen by the task that builds the answer to A8, or by 300 if the answer keeps the default.

Unit tests, in `crates/pero-scheduler/src/`, written by the developer: the log lines (R44 to R47) and the text of `RecoverError`, which are the cases U1 to U5 of `test-cases.md`.

By reading: R5 (nothing is awaited between `adopt` and `adopted`), R8 (nothing between the releases), R11 and R49. A mistake against R5 cannot be seen from outside over the file store, because no task is polled inside `recover` (G6).

## 11. Files and dependencies

The task owns the crate `pero-scheduler` and touches:

- `crates/pero-scheduler/src/recover.rs`, new;
- `crates/pero-scheduler/src/error.rs` (4.4), `lib.rs`, `scheduler.rs` (section 7), and `tests.rs` or a test file of the new module;
- `crates/pero-scheduler/Cargo.toml`: no dependency is added and no feature is turned on. If the developer tests the log lines through `recover` with an engine in the unit tests, `[dev-dependencies]` gains `pero-wrapper = { workspace = true }`, for the three types that a stand-in launcher names (`StartError`, `StopRequest`, `WaitError`); it is a crate of the workspace that `pero-engine` already depends on, so nothing new is compiled. The other way needs nothing: a function inside the module that turns one answer of `adopt` into an outcome and its log line can be tested with answers made by hand, all but `Driven`.

The acceptance test author owns `tests/acceptance/tests/scheduler_recovery/`. Nothing else changes; what other crates need is in section 8.

## 12. Split

None. The product code is one function of about sixty lines, three small types and one error; the acceptance target is 46 cases that share one helper. A reviewer reads it in one session.

No task follows from this design. One may follow from the answer of the person to A2: a way to end a run whose run state or context is missing or does not read, which would be a task of `pero-engine` and perhaps of the contracts. It is not proposed now.

## 13. Assumptions

Also in `docs/open-questions.md`, section “212-scheduler-recovery”, with the choices. A1, A2 and A8 are for the person.

- **A1, for the person.** The daemon does nothing by itself about a run whose adoption failed: the run keeps its marker, no limit counts it, nothing watches or stops its processes, and the log has one `error` line for it at every start (D5).
- **A2, for the person.** A run that no command of the first version can end, because its run state or its context is missing or does not read, stays with its marker until a person repairs or removes the file by hand (KL2).
- **A3.** A run of a space that is not configured is not adopted and keeps its marker, as 203 (A17 there) and 204 (A4 there) left it; it is adopted at the first start after the space is configured again.
- **A4.** The runs are adopted in the order of their ids, the oldest first (D4).
- **A5.** A failed adoption is not tried again while the daemon runs (D6).
- **A6.** A list of markers that cannot be read ends the start of the daemon (D7).
- **A7.** The recovery does not wait for the run tasks or for the gate to open, and the socket is opened without that wait (D10).
- **A8, for the person.** A fire time that was missed while the daemon was down is decided by `on_overlap` against the runs that the recovery found, also against a run whose last step ended while the daemon was down and which is only closing. With the defaults, `max_runs` 1 and `skip`, such a workflow loses the run of the missed fire time when the close of the found run has a hook to run or a notification list for its event, the workflow’s own or the default of its space, whether or not a notification fires; with a notification default that is every workflow of the space that does not replace the defaults (KL5). A workflow with neither gets the run (R50), given the order of D12.
- **A9.** The failure test with a real daemon process is not part of this task: its tests are in process.
- **A10.** A second call of `recover` is not refused (R12).

## 14. Known limits

- **KL1.** A run whose adoption failed reads as active in every view, and nothing but the log tells a person of it (R19). No notification is sent.
- **KL2.** A run whose run state or context is missing or does not read cannot be adopted, cancelled or resumed (204 KL6; 208 RE6). It keeps its marker for good, with one `error` line at every start, until the file is repaired or the marker is removed by hand. `pero prune` does not touch it.
- **KL3.** The steps of a run whose adoption failed, if any still run, are counted by no limit and watched by nobody (211 K4).
- **KL4.** A run of a space that is not configured is reached by no API command (203 K8; 204 KL7).
- **KL5.** With `max_runs` 1 and `on_overlap: skip`, which are the defaults, the run of a fire time that was missed is skipped when the first turn after the recovery finds a run of the workflow that is still active. It is the rule of the concept, “An extra run waits or is skipped”, met at that moment, and for a run that still runs a step it is what a person expects. It also meets a run whose last step ended while the daemon was down, whenever the run task of that run gives way between its first poll and its finished write: the first turn of the schedule then comes while the run still counts. The workflow so loses the run that the concept promises in “Intervals”: “the most recent missed run of a workflow still fires at startup”. On main the run task gives way in two places of the close; section 17 says which forms of each were shown by a run and which follow by reading:
  - (a) **A hook of the close that is due**: a command of `on_success` or `always` after a success, of `on_failure` or `always` after a failure. Its start looks up the working directory on a blocking thread, and then the command runs.
  - (b) **A notification list for the event of the close that is not empty**: `recovered` after a success, `failed` after a failure; the list of the workflow, and after it the default of its space unless the workflow sets `notify.mode` to `replace`. The close reads the run history before it decides whether the notification fires, and the file store reads it on a blocking thread. That is so whether or not the notification fires and whether or not a command runs. A list for the other event alone does not count: a workflow with a `failed` list only, whose run succeeded, asks no history and gets its missed run.

  With a notification default of the space, (b) is every workflow of that space that does not replace the defaults. A workflow with neither (a) nor (b) gets the missed run (R50). With `queue` the missed run waits and runs, in every workflow. A third place is possible and not decided by merged code: the result check of the step whose result was found waits for the checker of the engine. The only checker on main outside the unit tests of the engine is `NoChecker`, which every case of this task has and whose answer is ready at once; a checker that gives way in its call would have the effect of (a) and (b) for a step with a result check. The schedule does not wait for the runs that were found, because one of them can run for hours; whether it should wait for a close is the question of A8.
- **KL6.** Over a store that gives way inside its calls, which the first version does not have, run tasks are polled between two adoptions. The counts of the gate stay right, because the gate is held until after the last adoption and `adopted` still comes before the next `await`; but R10 no longer says when the gate is open at the return, and R24 no longer follows from R3 alone.
- **KL7.** A `recover` whose future is dropped before it completes, which can only happen over such a store, leaves the gate and the schedule held. A second call completes the recovery (R12).
- **KL8.** The order of the adoptions is the order of the run ids, not the order in which the runs had asked for a place before the daemon stopped; nothing on disk records that order.
- **KL9.** Nothing in this crate holds the order of D12. A `Scheduler::run` that is spawned before `recover` works as R26 says, and when it was not polled before `recover` its first turn comes before the run tasks of the adopted runs: the missed fire time of R50 is then skipped in every workflow. The assembly holds the order, and the acceptance test of 300 for the missed fire time shows it with a real daemon.

## 15. Later features

Nothing is built for them. `docs/later.md` says of the coordinator: “A run started from outside is not continued by the daemon on its own after a restart. It waits for a ‘continue’ or ‘release’ command.” That is a decision for one address before `Engine::adopt` and one more outcome in the report; `RecoveryOutcome` is not `#[non_exhaustive]`, so the new variant breaks every `match` that has to handle it. The heartbeat, the stalled notification and the backup do not touch the recovery.

## 16. Cost

- Memory: during the call, the list of the addresses and the report, one `RunRef` and at most one `RunSummary` for each active run. Nothing is kept afterwards (R48). An idle daemon with 100 workflows has no active run: the call is one listing of an empty folder.
- Start time: one listing of the markers, the second of a start (`load` makes the first), and for each active run what `adopt` reads: the run state, the context, the workflow copy and one small file for each step.
- CPU: nothing after the call. The recovery adds no task and no timer to the daemon (D9).

The numbers are reasoned and not measured.

## 17. Verified and not verified

The designer built a throwaway prototype of section 4 in a scratch copy of the tree at main e30dee5 and ran it on macOS only (offline, a build folder of its own). The developer does not read it, and it is not the implementation.

Shown by a run:

- The prototype compiles against the merged `Scheduler`, `LimitedStarts`, `Limits` and `Engine` with the signature of 4.2; `cargo clippy -p pero-scheduler --all-targets -- -D warnings` is clean with it; the 38 unit tests of the crate and the frozen targets `scheduler_limits` (96 tests) and `scheduler_schedule` (78 tests) pass with it.
- The five frozen support files of `test-cases.md`, section 1, build together in one target under the module names given there. `cargo clippy` on that target raised a lint only in the probe code of the designer, in none of the five files.
- Forty-six probe tests in such a target, all passing: each acceptance case 1 to 44 in the form of `test-cases.md`, with two further probes for KL5 that print what they find.

In iteration 2 the prototype was copied into a second scratch, given the names of 4.3 and 4.4 and the log line of R45 for `Held`, and run again in the same way. Shown by a run there:

- Fifty-seven probe tests, all passing: one for each acceptance case 1 to 46, the two of iteration 1 that print, and nine for the order of D12 and for KL5, which assert what they find. The last run, after the fault runs, passed again.
- The order of D12, with the start of case 36 and the workflow of one step. The loop spawned after `recover` has returned: one run is created for the missed fire time (the probe of case 45, over the file history, which is not asked). The loop spawned before `recover` and polled before it, as in case 27: one run. The loop spawned before `recover` and not polled before it: no run, and no run is active afterwards. That is the finding F1 of design review 1, seen again.
- KL5, with the same start and the loop spawned after `recover`; the number is the runs created for the missed fire time:

  | The workflow, and how the found run closed | The history of the engine | Runs | The history was asked |
  | --- | --- | --- | --- |
  | One step, no hook, no list; success | the file store | 1 | not at all |
  | One step, no hook, no list; failure | the file store | 1 | not at all |
  | A `failed` list only; success | the file store | 1 | not at all |
  | A `failed` and a `recovered` list; success | the file store | 0 | once; nothing is launched |
  | A `failed` and a `recovered` list; success | `NoHistory` | 1 | |
  | A `failed` list only; failure | the file store | 0 | once; the notification fires |
  | No `notify` block, and a default of the space for both events; success | the file store | 0 | once |
  | An `on_success`, an `on_failure` and an `always` command; success | the file store | 0 | not at all; `on_success.0` is launched |

  The row with the default of the space is the step that design review 1 had taken by reading.
- Ten seeded faults, each switched on in the prototype and run against all 57 probes; the table is in `test-cases.md`, section 10. For F1 to F8 the cases that fail are those that design review 1 saw fail against an implementation of its own, and the cases 45 and 46 where the table names them.

Not shown by any run:

- anything on Linux; `cargo fmt` and `scripts/check.sh` on the prototype; the whole acceptance crate; any target that starts a real wrapper; `cargo clippy` on the prototype of iteration 2, which carries the switches of the faults;
- the unit cases U1 to U5, which the prototype has no test for, and the wording of the log lines;
- a store that gives way (KL6, KL7); two faults of the order that cannot be seen over the file store (`test-cases.md`, section 10, the last paragraph);
- of KL5: a hook of `on_failure` or `always` after a failure, an `always` command alone after a success, and a workflow with `notify.mode: replace` under a default of the space; each follows from `crates/pero-engine/src/run/close.rs` and `notify.rs` by reading. The third place, a result check, has no checker on main to run;
- the order of D12 in a real assembly, with a real daemon process and a real wrapper: 300 does not exist yet;
- a recovery with more than three markers, and the numbers of section 16.

## 18. Code against the concept

No difference was found between the code on main and the concept in what this task touches. The concept’s “After a restart the daemon reads only these markers and the folders of those runs” is kept by `Scheduler::load`, which reads the list and two documents of an active run whose workflow is behind, by `Engine::adopt`, and by this design, which adds one more read of the list.
