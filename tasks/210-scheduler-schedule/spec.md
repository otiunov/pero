# 210-scheduler-schedule: specification

Design iteration 2.

## Changes in iteration 2

Against `design-review-1.md`. No statement and no case changed its number. The structure is as it was.

| Finding | What changed | Where |
| --- | --- | --- |
| 1 (P1), a creation that was interrupted after the context was written | A context counts only for a run that exists: `load` reads `run_state` first, and a run whose state is `None` is not counted and its context is not read. An `Err` of `run_state` is a run that exists. Row K2 is the whole window between the marker and the run state. The windows are listed in words, in the order of the writes | D3, D4, S19 (the paragraph before the table, rows K2 and K3, the list after it), S20, S21, S22; cases 18, 21 and 24 (call counts), new cases 75 and 76 |
| 2 (P2), `ManualIntervalError` and the lint `result_large_err` | The source of the variant `Read` is `Box<ReadWorkflowError>`, as `pero_engine::StartRunError` has it. No `allow` and no `expect` | 4.4; case 44 is unchanged, it names the variant only |
| 3 (P2), statements without a case that can fail | The seven cases of the review are taken with their values: 77 (turns do not overlap, and the order of S13), 78 (a `changed` during a turn is not lost), 79 (a `changed` while held is kept), 80 (a change of `timezone` only), 81 (the start of the range: S9 without a mark, S18, S26, S38 second half). Case 7 and case 15 pin the entropy; case 22 names the interval of its manual run. Cases 16 and 74 are removed: 16 could not be built, and 81 covers both as an acceptance case | `test-cases.md`, sections 2 and 4 to 11; 4.2 says what `next_fire_of` answers for an entry without a mark |
| 4 (P3), K5 is not narrow, and when a failed write is tried again | S23 says when the next turn comes. K5 states the window plainly, and it is an entry for the person with A2. Nothing is called narrow | S23, K5, section 15, A2 |
| 5 (P3), a first file that could not be written | Listed as a limit | K14 |
| 6 (P3), the file of a workflow that the first pass of a start removed | The assembly calls `changed` for every workflow that the first pass removed, after `load`. The limit is listed for the case that it does not | Section 9 (222 and 300), K15 |
| 7 (P3), 222 cannot call `changed` | The note says that 222 hands the names on and the assembly makes the call | Section 9 (222 and 300) |
| 8 (P3), "is replaced by this" | Removed. The ruling that exists is cited: 134 design review 1, finding 4, and 023, section 12, point 1 | Section 9 (222), `notes.md`, `docs/open-questions.md` |
| 9 (P3), the follow-up in `pero-api` | Struck from all four places. What stands: the stub keeps 159 D6 | Section 9 ("The stub of 159"), section 10, A6, `docs/open-questions.md` |
| 10 (P3), D7 and K8 differ by an accident of the mechanism | The behaviour is unchanged. K8 and A4 name the rule that would hold both ways and what it costs, for the person | K8, A4 in section 15 |
| 11 (P3), the answer of 304 for an unknown zone | Left to 304 | Section 9 (304) |
| 12 (P3), a name lost with a dropped turn | A name is forgotten only when its take-up completed | S40 |
| 13 (P3), a space that could not be listed | Listed with K6 | K6 |
| 14 (P3), 102 R1 | Corrected to 102 R2 | D10, `docs/open-questions.md` A8 |

Also changed, from the answers of the review: A1 and A2 are no longer questions for the person (section 15); the numbers of section 12 are those that the review measured; section 14 says what the review has shown.

## 1. Scope

The row of the board: "Schedule from fire times, intervals, the last interval file, the most recent missed run at startup, the interval of a manual run, pause, `enabled` and the space default. From 142 design review 1: the scheduler takes the schedule default and the zone of a space from `Space::schedules_on()` and `Space::timezone()` of every space of `Spaces::all()`, never from the `Config`: the built-in system space answers `true` also on a daemon whose setting `schedules_on` is `false` (142, V6; 231, R6), and it is one more space of `all()` with no special case."

In scope, all in the crate `pero-scheduler`, which is empty today:

- The type `Scheduler`: it reads the accepted workflows of every space once, keeps one small entry per workflow that is on the schedule, starts a run at each fire time, and keeps the last interval file.
- The order of the writes at a fire time, and what a start of the daemon makes of every state that a crash can leave.
- The most recent missed run at startup, held back until the caller says that every active run was adopted.
- How the scheduler learns of a pause, a resume, a new version, a removal and a return: one synchronous call, `Scheduler::changed`.
- The seam `StartRuns`, through which a due run is started, with the implementation for `pero_engine::Engine`.
- The function `manual_interval`, which gives the interval of a manual run without dates.

Out of scope:

- The global limit, pools, parallel runs of one workflow with skip or a queue of one: 211. It adds an implementation of `StartRuns` and fills `pero_engine::Gate`; nothing of this task changes (section 9).
- The adoption of active runs after a restart: 212. It calls `Scheduler::release` when it is done (section 9).
- Finding changed workflow files, the periodic check and the gate on reload: 222. The scheduler never scans a folder and has no timer for the periodic check.
- Building the daemon and wiring the scheduler in: 300. The command `run_start`: 304.
- Catch-up, `run_after`, run for a period (`docs/later.md`): nothing of them is built, and section 11 says why the design does not block them.
- Any change to the contracts, to `pero-engine`, `pero-state`, `pero-config` or `pero-workflow`. None is needed.

## 2. Decisions

Each decision names what it follows from. A decision that the concept does not cover is marked **assumption** and is in `docs/open-questions.md` under `## 210-scheduler-schedule` with the same number.

- D1. **A run is due by one rule.** A workflow that is on the schedule has a *mark*: the latest fire time that is settled. A run is due when the latest fire time at or before the present time is later than the mark. The same rule gives the ordinary run at a fire time, the most recent missed run at startup, one run after a jump of the clock far forward and no run after a step backwards. Reason: the concept, "the most recent missed run of a workflow still fires at startup, even with catch-up off. Older missed intervals run only with catch-up"; 102, note for 210, third point.
- D2. **The interval is a function of the schedule in force and of the fire time**: `Timetable::last_interval(fire time)`. It is never joined to the last interval on file, neither after a change of the schedule nor after a time without runs. Reason: 102 D14 and A13; joining after a downtime would be catch-up under another name. The last interval file is the mark of the scheduler and nothing else reads it. **Assumption A1.**
- D3. **The run first, the file second.** At a fire time the scheduler has the run created and then writes the last interval file. A crash between the two leaves a run that exists and whose context names the fire time, and the next start reads that and starts no second run (D4). The other order would lose the run of a daemon that died at the scheduled moment, which the concept promises ("the most recent missed run of a workflow still fires at startup"). Reason: that sentence of the concept; the brief of the task, "neither loses the run silently nor starts it twice". **Assumption A2.**
- D4. **At the start the mark is the later of the file and of the scheduled runs that exist and are active.** `load` reads the markers of the active runs once and, only for a workflow whose mark is behind, for each of its active runs first whether the run exists, and then its context. A marker alone, or a marker with a context, is no run: the engine writes the run state last (110, N5), and a creation that died before it never started anything (110, K1). Reason: `CLAUDE.md`, "After a restart the daemon reads only the active run markers, never the whole history". `load` runs before the first adoption, because an adoption can finish a run and remove its marker (203, A13).
- D5. **A workflow that comes onto the schedule is owed nothing.** When the scheduler finds a workflow on the schedule that it did not have there, it writes the interval that the latest scheduled run would have had as the last interval, and starts nothing. That covers a workflow that is new, one that is resumed, one whose `enabled` became true, and one that returned after a removal. Reason: the concept promises the missed run for a daemon that "was down at a scheduled moment", and a pause "stops only the schedule"; nothing says that a resume makes up for the pause. **Assumption A3.**
- D6. **A workflow that leaves the schedule loses its last interval file.** The file exists for the workflows that were on the schedule when the daemon last looked. So a workflow that was paused or switched off while the daemon was down at a fire time starts nothing at the next start, and a space whose schedule default is turned on does not start one run of every workflow at once. Reason: D5 across a restart; 016 B34, "the daemon starts runs on schedule exactly while `active` is true". 111 leaves the decision to this task (111, section 12). **Assumption A3.**
- D7. **A change of the schedule starts nothing by itself.** When a new version of a workflow that is on the schedule has another `cron` or `timezone`, the mark moves forward to the latest fire time of the new schedule that has passed; it never moves back. A new version with the same two fields keeps the mark, so a fire time that is due at that moment is not lost. Reason: D5; 102 A13. **Assumption A4.**
- D8. **The scheduler is told, it does not look.** `Scheduler::changed(space, workflow)` is a synchronous call without a payload. The scheduler reads the workflow again from the store before its next decision. Reason: `CLAUDE.md`, "No file system event subscriptions"; the store is the one source, so the caller cannot hand over a stale value, and 016 B34 holds to the letter: a pause that was written before a turn begins stops the run of that turn. **Assumption A10.**
- D9. **A failed start is logged and not tried again in the same process.** The last interval file is not written for it, so the next start of the daemon sees the fire time as missed and tries once. Reason: the concept defines no retry of a start; a retry loop would be a second timer. **Assumption A5.**
- D10. **A workflow that cannot be read or whose zone is unknown is not scheduled**, is logged at `error`, and keeps its last interval file. It never falls back to UTC. Reason: 102 R2. **Assumption A8.**
- D11. **The scheduler keeps no workflow.** Per workflow on the schedule it keeps the two names, the `Timetable`, the text of `cron` and `timezone`, the mark, `max_runs` and `on_overlap`. A workflow is parsed, looked at and dropped. Reason: the lightness budget; 100 design review 1, finding 12; 102 R9.
- D12. **One timer.** The scheduler sleeps until the earliest next fire time of all workflows. It wakes for that, for `changed` and for `release`, and for nothing else. Reason: the lightness budget, "close to zero CPU".
- D13. **The crate starts no task.** `Scheduler::run` is a future that the assembly starts with `tokio::task::spawn_local`. `Scheduler::turn` is one pass of it, which the tests call directly. Reason: `CLAUDE.md`, "Async runtime"; a test then needs no task and no waiting.
- D14. **A manual run without dates of a workflow without a schedule covers the empty interval at the present time.** With a schedule it covers `Timetable::last_interval(now)`, also when the workflow is paused or switched off. Reason: the concept, "the same one the latest scheduled run had or would have had"; 020 A9, which this task owns and confirms. **Assumption A6.**
- D15. **The spaces are fixed while the daemon runs.** The scheduler holds the `Spaces` it was given. Reason: 131 D21, every change of the configuration takes a restart.
- D16. **The timetable is built again whenever a workflow is read**: at `load` and at every `changed`. There is no rebuild on a timer. Reason: D12; 102 R8 asks for a rebuild "at each reload and periodic check", and `changed` is called only for a workflow that changed. So an update of the zone database is followed at the next start of the daemon or the next change of the workflow. **Assumption A7.**
- D17. **The schedule is held until it is released.** `Scheduler::load` answers with a scheduler that starts nothing, and `Scheduler::release` lets it start runs. 212 calls `release` after the last adoption. Reason: the row of 212, "after the engine is built and before the schedule starts a run"; D4 for why `load` comes before the adoption. **Assumption A11.**
- D18. **The mark is trusted also when it is later than the present time.** Nothing is started for a workflow before a fire time later than its mark. Reason: that is what keeps a clock that steps backwards from starting a run twice. **Assumption A9.**

## 3. Words

- **On the schedule.** A workflow is on the schedule exactly when `pero_contracts::api::ScheduleStatus::new(schedule, paused, schedules_on).active` is true, with the three arguments of S5.
- **Entry.** What the scheduler keeps for a workflow that is on the schedule and whose schedule gives a `Timetable`.
- **Mark.** Of an entry: the latest fire time for which the scheduler has settled or given up a run. In memory.
- **Base.** Of a timetable at a moment: `Timetable::last_at_or_before(moment)`.
- **Turn.** One call of `Scheduler::turn`.
- **The file.** The last interval file of a workflow, read with `WorkflowStore::last_interval`, written with `write_last_interval`, removed with `remove_last_interval`.

## 4. Interface

Everything below is public in `pero_scheduler` and exported from the root of the crate. Nothing else is public.

### 4.1 The seam of a start

```rust
use std::num::NonZeroU32;
use pero_contracts::api::RunRef;
use pero_contracts::workflow::OnOverlap;
use pero_contracts::{Interval, SpaceName, Timestamp, WorkflowName};

/// A run that the schedule asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DueRun {
    pub space: SpaceName,
    pub workflow: WorkflowName,
    /// The fire time.
    pub scheduled_for: Timestamp,
    /// The interval that ends at the fire time.
    pub interval: Interval,
    /// `Workflow::max_runs()` of the accepted copy that the scheduler read last.
    pub max_runs: NonZeroU32,
    /// `Workflow::on_overlap()` of the same copy.
    pub on_overlap: OnOverlap,
}

/// What became of a due run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Started {
    /// The run was created.
    Run(RunRef),
    /// No run was created, and none is wanted for this fire time.
    Skipped,
}

/// Who creates the run of a fire time.
pub trait StartRuns {
    type Error: std::error::Error + 'static;

    /// Creates the run of `due`, or decides that it is skipped. `entropy` is the random
    /// part of the run id.
    async fn start_scheduled(&self, due: &DueRun, entropy: u32) -> Result<Started, Self::Error>;
}

impl<S, P, L, G, H, C> StartRuns for pero_engine::Engine<S, P, L, G, H, C>
where
    S: pero_state::RunStore + pero_state::WorkflowStore + 'static,
    P: pero_config::SecretProvider + 'static,
    L: pero_engine::StepLauncher + 'static,
    G: pero_engine::Gate + 'static,
    H: pero_state::HistoryStore + 'static,
    C: pero_engine::ResultChecker + 'static,
{
    type Error = pero_engine::StartRunError;
    // start_scheduled: S57.
}
```

The bounds of the implementation are those of `Engine::start_run`; if a bound there is named differently, the developer copies it from `crates/pero-engine/src/engine.rs` and the meaning of this section does not change.

### 4.2 The scheduler

```rust
use std::rc::Rc;
use pero_config::Spaces;
use pero_contracts::SharedClock;
use pero_state::{RunStore, WorkflowStore};

/// Gives the random part of a run id. Called once for every start.
pub type EntropySource = Box<dyn FnMut() -> u32>;

/// The schedule of one daemon.
pub struct Scheduler<S, R> { /* private */ }

impl<S, R> Scheduler<S, R>
where
    S: WorkflowStore + RunStore + 'static,
    R: StartRuns + 'static,
{
    /// Reads the workflows of every space and answers with a scheduler that is held: it
    /// starts no run before `release`.
    pub async fn load(
        store: Rc<S>,
        spaces: Rc<Spaces>,
        starter: Rc<R>,
        clock: SharedClock,
        entropy: EntropySource,
    ) -> Result<Scheduler<S, R>, LoadError>;

    /// Lets the schedule start runs. The second call does nothing.
    pub fn release(&self);

    /// Whether `release` was called.
    pub fn is_released(&self) -> bool;

    /// Says that something about the workflow may have changed in the store.
    pub fn changed(&self, space: &SpaceName, workflow: &WorkflowName);

    /// One pass: takes up the changes and starts what is due at the present time of the
    /// clock. Answers with the moment at which the next pass is wanted, if there is one.
    pub async fn turn(&self) -> Option<Timestamp>;

    /// Passes for as long as the future is polled. It does not complete.
    pub async fn run(&self);

    /// The earliest value of `next_fire_of` over all entries.
    pub fn next_fire(&self) -> Option<Timestamp>;

    /// The earliest fire time of the workflow that is later than its mark; for an entry
    /// without a mark, the first fire time of its timetable. `None` when the workflow has
    /// no entry, and when its timetable has no such fire time.
    pub fn next_fire_of(&self, space: &SpaceName, workflow: &WorkflowName) -> Option<Timestamp>;

    /// The number of entries.
    pub fn scheduled(&self) -> usize;
}
```

`Scheduler` is not `Clone`; the assembly shares it as `Rc<Scheduler<S, R>>`. No method takes `&mut self`. No item asks for `Send`.

### 4.3 The interval of a manual run

```rust
/// The interval of a manual run of the workflow that is started at `now` without dates.
pub async fn manual_interval<S: WorkflowStore>(
    store: &S,
    spaces: &Spaces,
    space: &SpaceName,
    workflow: &WorkflowName,
    now: Timestamp,
) -> Result<Interval, ManualIntervalError>;
```

### 4.4 Errors

```rust
use pero_contracts::IntervalError;
use pero_state::{ReadWorkflowError, StorageError};
use pero_workflow::{ParseError, ScheduleError};

#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    #[error("cannot list the active runs")]
    ActiveRuns(#[source] StorageError),
}

#[derive(Debug, thiserror::Error)]
pub enum ManualIntervalError {
    #[error("the daemon has no space {space}")]
    UnknownSpace { space: SpaceName },
    #[error("the workflow {workflow} has no accepted version in the space {space}")]
    NoWorkflow { space: SpaceName, workflow: WorkflowName },
    #[error("cannot read the accepted copy of the workflow {workflow} in the space {space}")]
    Read { space: SpaceName, workflow: WorkflowName, #[source] source: Box<ReadWorkflowError> },
    #[error("the accepted copy of the workflow {workflow} in the space {space} is not a workflow")]
    Parse { space: SpaceName, workflow: WorkflowName, #[source] source: ParseError },
    #[error("the schedule of the workflow {workflow} in the space {space} gives no fire times")]
    Schedule { space: SpaceName, workflow: WorkflowName, #[source] source: ScheduleError },
    /// Not reachable: an interval from a moment to the same moment is valid. The variant is
    /// there because the code may not panic.
    #[error("the moment {at} gives no interval")]
    Interval { at: Timestamp, #[source] source: IntervalError },
}
```

Neither enum is `#[non_exhaustive]`. The source of `Read` is boxed because the enum is otherwise larger than the 128 bytes that the lint `clippy::result_large_err` allows, and `scripts/check.sh` runs the linter with `-D warnings`; `pero_engine::StartRunError` keeps the same source in the same way. The crate has no `allow` and no `expect` for that lint. Design review 1 showed that the linter passes with this one box; should a source of another variant grow past the limit later, it is boxed in the same way.

### 4.5 Types of other crates that appear

`pero_contracts`: `Timestamp`, `Interval`, `SpaceName`, `WorkflowName`, `SharedClock`, `api::RunRef`, `api::ScheduleStatus`, `state::{LastInterval, PausedState, RunContext, Trigger}`, `workflow::{Schedule, OnOverlap}`. `pero_workflow`: `parse`, `Timetable`, `ScheduleError`, `ParseError`. `pero_state`: `WorkflowStore`, `RunStore`, `HistoryStore`, `AcceptedCopy`, and the error enums. `pero_config`: `Spaces`, `Space`, `SecretProvider`. `pero_engine`: `Engine`, `RunStart`, `StartRunError`, `StepLauncher`, `Gate`, `ResultChecker`.

## 5. Behaviour

Every statement can be shown by a test or, where marked (reading), by reading the code. `now` is the time of the clock that the scheduler was given.

### 5.1 General

- S1. There is no global state. Two schedulers in one process, each over its own store, do not affect each other.
- S2. The crate starts no task and no thread: it calls neither `spawn_local` nor `spawn_blocking`. `run` and `turn` are futures of the caller. (reading)
- S3. A scheduler that waits holds at most one sleep of the clock: for `next_fire()`. It holds none while it is held, and none when `next_fire()` is `None`. It wakes for that sleep, for `changed` and for `release` only.
- S4. Turns of one scheduler never overlap: a call of `turn` that finds a turn in flight waits for it and then makes its own. `run` is `turn` in a loop: after a turn that answered `Some(moment)` it waits until the clock reaches the moment or until `changed` or `release` is called, after a turn that answered `None` only for the two calls; a call that came while the turn was in flight counts. Dropping the future of `run` or of `turn` at any point leaves on disk what a crash at that point leaves (5.4), and the scheduler can be used again; a fire time whose start was in flight counts as tried (S48).

### 5.2 Which workflows are on the schedule

- S5. `load` looks at every space of `Spaces::all()`, in the order of `all()`, and in each at every name of `WorkflowStore::workflow_names`. For a workflow it reads the accepted copy with `accepted_workflow`, parses it with `pero_workflow::parse`, and reads `paused_state`. The workflow is on the schedule exactly when `ScheduleStatus::new(workflow.schedule.as_ref(), paused.as_ref(), space.schedules_on()).active` is true. The scheduler reads no space folder and no `Config`. It does not validate the copy: the copy was checked when it was accepted, and `Engine::start_run` checks it again, so a copy that parses and is not valid has an entry and fails at its start (S48).
- S6. So, for the accepted copy and the paused state of a workflow:

  | Schedule in the copy | Paused state | `Space::schedules_on()` | On the schedule |
  | --- | --- | --- | --- |
  | none | any | any | no |
  | `enabled: false` | any | any | no |
  | `enabled` absent or `true` | `paused: true` | any | no |
  | `enabled` absent or `true` | `paused: false` | any | yes |
  | `enabled` absent or `true` | none | `true` | yes |
  | `enabled` absent or `true` | none | `false` | no |

- S7. The system space is one more space of `all()`. Its workflows are on the schedule by S6 with its own `schedules_on()`, which is `true` also when the setting `schedules_on` of the daemon is `false`.
- S8. The timetable of a workflow is `Timetable::of(&schedule, space.timezone())`: the zone of the schedule or, when it names none, the zone of its space. An entry is made only when the workflow is on the schedule and this call answers `Ok`.

### 5.3 A fire time

- S9. An entry is due at `now` when `base = timetable.last_at_or_before(now)` exists and is later than its mark, or when it exists and the entry has no mark.
- S10. For a due entry a turn calls `StartRuns::start_scheduled` once, with `DueRun { space, workflow, scheduled_for: base, interval: timetable.last_interval(base), max_runs, on_overlap }` and a value that it has just taken from the entropy source. The entropy source is called once for every such call and never otherwise.
- S11. The interval of a run ends at its fire time and starts at the fire time before it, in UTC. With `0 3 * * *` in the zone `UTC` the run of `2026-12-25T03:00:00.000Z` covers `2026-12-24T03:00:00.000Z` to `2026-12-25T03:00:00.000Z`, and the interval of each run starts where that of the run before ended.
- S12. The switch to summer and winter time is what `Timetable` makes of it (102, F4 and F5). With `0 3 * * *` in `Europe/Warsaw` the runs of `2024-03-31T01:00:00.000Z` and `2024-10-27T02:00:00.000Z` cover 23 and 25 hours. With `30 2 * * *` in `Europe/Warsaw` the run of 31 March 2024, whose local time does not exist, fires once at `2024-03-31T01:00:00.000Z`, and the run of 27 October 2024, whose local time comes twice, fires once at `2024-10-27T00:30:00.000Z`.
- S13. For a due entry, in this order: (1) the mark becomes `base`; (2) `start_scheduled` is called and awaited; (3) when it answers `Ok`, with `Started::Run` or `Started::Skipped`, the file is written with `LastInterval { format: LastInterval::FORMAT, space, workflow, interval }`, the interval of the `DueRun`. When it answers `Err`, the file is not written (S48).
- S14. A turn reads `now` once. It then, in this order: takes up every workflow named by `changed` since the turn before, in ascending order of space name and workflow name (5.7); tries again every file write that failed before and is still wanted (S23); handles every due entry, in the same order of names. A workflow that `changed` names while the turn is in flight is taken up by the next turn.
- S15. `turn` answers `next_fire()` as it is when the turn ends. A turn of a scheduler that is held answers `None`.
- S16. When the clock has moved past several fire times of an entry, one run is started, for the most recent of them. The fire times before it get no run. That is the whole of "no catch-up".
- S17. When the clock moves backwards, nothing is started until a fire time later than the mark is reached. In one process no fire time of a workflow is handed to `start_scheduled` twice, whatever the clock does, as long as the workflow keeps its entry.
- S18. When `timetable.last_interval(base)` is `None` for a due entry, which can only be at the start of the range of `Timetable`, nothing is started and the mark becomes `base`.

### 5.4 What a crash leaves

- S19. At a fire time `F` the engine creates the run in this order (110, N5): the marker, the copy of the workflow, the context, one state for every step, and the run state last. The run exists from the run state on (110, K1). The scheduler writes the file after `start_scheduled` has answered. So a crash or a stop at a fire time `F` of a workflow whose file ends at an earlier fire time `E` leaves one of four states, and the next `load` and the first turn after `release` make of each:

  | # | Left on disk | At the next start |
  | --- | --- | --- |
  | K1 | The file ends at `E`. No marker and no run for `F` | `F` is later than the mark: one run is started for the latest fire time that has passed |
  | K2 | The file ends at `E`. A marker whose run does not exist: `run_state` answers `None`. The context may be there or not | As K1: the run never existed, so it counts for nothing, and its context is not read. The marker is 212's: `take_run` answers `Leftover` and removes it |
  | K3 | The file ends at `E`. A run that exists, with its marker, whose context has `trigger: schedule` with `scheduled_for: F` | The mark becomes `F`, the file is written with the interval of that context, and no run is started for `F`. If a later fire time has passed, one run is started for the latest |
  | K4 | The file ends at `F`. The run for `F` exists, active or finished | Nothing is started for `F` |

  The same in the order of the writes. A death before the marker leaves K1: one run at the next start. A death after the marker and before the run state, whether the copy, the context or some step states were written or not, leaves K2: one run at the next start, and the leftover marker goes when 212 takes it. A death after the run state and before the file leaves K3: the run that exists is adopted by 212, alive or dead, and no second run is started for `F`. A death after the file leaves K4. A run that finished and still has its marker, which a death between the last state and the removal of the marker leaves, exists and counts as in K3. In no order is a run lost. A fire time is started twice only in the case of K5 (section 13) and, for a run that exists and whose context cannot be read, of S22.

- S20. `load` calls `RunStore::active_runs` once. For an entry whose mark comes from the file and is earlier than its base at `now`, it looks at every active run of that space and workflow with two reads, in this order. First `run_state`: when it answers `Ok(None)`, the run does not exist, it raises no mark, and its context is not read. Then, for a run that exists, `run_context`: a context whose trigger is `Trigger::Schedule { scheduled_for }` with `scheduled_for` later than the mark raises the mark to `scheduled_for`. A context with any other trigger raises nothing, whatever its interval is. When the mark was raised, the file is written with the `interval` of the context that gave the final mark.
- S21. `load` reads no run that has no marker and lists no run folder. It calls neither `run_state` nor `run_context` for a run of a workflow whose mark is not behind or of a workflow that has no entry, and it calls `run_context` for no run whose `run_state` answered `Ok(None)`.
- S22. When `run_state` answers `Err`, the state file is there and damaged (110, section 12, the note for 212), so the run existed: it is taken as a run that exists, its context is read as S20 says, and the failure is logged at `warn`. That is the reading that never starts a fire time twice. When `run_context` answers `Err` or `None` for a run that exists, the run raises no mark; an `Err` is logged at `warn`.
- S23. When the write of the file fails, the mark stays as it is in memory, the failure is logged at `error`, and the write is tried again in every later turn (S14) until it succeeds, until a later write of the file of the same workflow replaces it, or until the workflow loses its entry. No sleep is added for it: under `run` the next turn comes at the next fire time of any workflow or at the next `changed`, whichever is first, and not before. K5 says what that costs.

### 5.5 The start of the daemon

- S24. `load` starts no run. Until `release` is called, a turn does nothing and answers `None`; the calls of `changed` are kept and taken up by the first turn after `release`.
- S25. After `release` the first turn starts, for every entry that is due, one run: the run of its latest fire time that has passed. That is the most recent missed run.
- S26. When a workflow that is on the schedule has no file at `load`, the mark becomes its base at `now`, the file is written with `timetable.last_interval(now)`, and nothing is started for it until its next fire time. When that interval is `None`, no file is written. A workflow has no file when it was accepted for the first time, also by the first pass of the reload at this start, when it was not on the schedule at the last look (S28, S41), and when its file was removed by 221 or by hand: in each case it is owed nothing.
- S27. When the file cannot be read at `load` (`last_interval` answers `Err`), it is handled as a missing file (S26), so it is replaced, and the failure is logged at `warn`.
- S28. For a workflow that `load` finds not on the schedule, `remove_last_interval` is called and no entry is made.
- S29. The file says nothing about the schedule it was written under. When the accepted copy at `load` has another schedule than the one the file was written under, the mark is still the end of the file, and S9 is applied with the schedule of the copy.
- S30. A workflow that is paused or switched off at `load` starts nothing, whatever fire times have passed (S28). When it is resumed or switched on later, S41 applies and nothing is started for the time before.
- S31. A missed fire time inside a gap is a fire time like any other. With `30 2 * * *` in `Europe/Warsaw`, a file that ends at `2024-03-30T01:30:00.000Z` and `now` at `2024-03-31T12:00:00.000Z`, the run that is started has `scheduled_for: 2024-03-31T01:00:00.000Z` and covers `2024-03-30T01:30:00.000Z` to `2024-03-31T01:00:00.000Z`.
- S32. When `active_runs` fails, `load` answers `LoadError::ActiveRuns` and there is no scheduler.
- S33. When `workflow_names` fails for a space, that is logged at `error`, the workflows of the space get no entry and keep their files, and the other spaces are loaded.
- S34. When the end of the file is later than `now` at `load`, the mark is that end, and the fact is logged at `warn` with the space, the workflow and the end. Nothing is started for the workflow before a fire time later than that end.

### 5.6 The interval of a manual run

- S35. `manual_interval` reads the accepted copy with `accepted_workflow` and parses it. It reads no paused state and no file, writes nothing, and does not need a `Scheduler`.
- S36. For a workflow with a schedule it answers `Timetable::of(&schedule, space.timezone())?.last_interval(now)`: the interval that ends at the latest fire time at or before `now`. That is the interval that the run of that fire time had, or would have had if none was started. At `now` equal to a fire time it is the interval that ends at `now`.
- S37. `enabled: false`, a paused state and a space with schedules off change nothing in S36.
- S38. For a workflow without a schedule it answers the empty interval `Interval::new(now, now)`. It answers the same for a schedule for which `last_interval(now)` is `None`.
- S39. Its errors: the space is not in `spaces` (`UnknownSpace`); the store has no accepted version (`NoWorkflow`); the copy cannot be read (`Read`); the copy does not parse (`Parse`); `Timetable::of` fails, for example for a zone that the system does not know (`Schedule`). In no case does it answer an interval in UTC for a schedule whose zone is unknown.

### 5.7 Changes while the daemon runs

- S40. `changed` reads nothing and writes nothing. It records the two names and wakes `run`. Several calls for one workflow before a turn are one. A name is forgotten only when a turn has completed its take-up (S41): a turn that is dropped before that leaves the name for the next turn. A call for a space that is not in the `Spaces` of the scheduler is logged at `warn` when the turn takes it up, and changes nothing.
- S41. A turn takes up a named workflow by reading it as S5 and S8 say. Then:

  | What the store says | Entry before | What the turn does |
  | --- | --- | --- |
  | On the schedule, timetable built | none | Makes the entry. The mark becomes its base at `now`. The file is written with `timetable.last_interval(now)` and replaces any file that was there |
  | On the schedule, timetable built, `cron` and `timezone` of the schedule equal, as texts, to those of the entry | yes | Keeps the mark and the file. Takes `max_runs` and `on_overlap` from the copy |
  | On the schedule, timetable built, `cron` or `timezone` differs | yes | Replaces the timetable, `max_runs` and `on_overlap`. The mark becomes the later of the mark and the base of the new timetable at `now`. When that raised the mark, the file is written with `timetable.last_interval(now)` of the new timetable |
  | Not on the schedule, or the store has no accepted version | any | Removes the entry. Calls `remove_last_interval` |
  | The copy or the paused state cannot be read, the copy does not parse, or `Timetable::of` fails | any | Removes the entry. Keeps the file. Logs at `error` (S50) |

- S42. A pause is written by the handler of the command with `WorkflowStore::write_paused_state`, which then calls `changed`. From the next turn on the workflow has no entry. When both have happened before a turn begins, that turn starts no run of the workflow, also when a fire time has just been reached (S14). A pause stops no run that exists.
- S43. A resume is written and told in the same way. The workflow gets its entry by the first row of S41: nothing is started for the fire times that passed while it was paused, and its next run is at its next fire time and covers one interval of the schedule.
- S44. A new version with the same `cron` and `timezone` does not lose a fire time: when the change and a fire time are taken up by one turn, the run of that fire time is started.
- S45. A workflow that was removed, by a delete or by a reload, loses its entry and its file at the next turn after `changed`. A workflow that returns gets an entry by the first row of S41.
- S46. The scheduler never writes and never removes a paused state.
- S47. `max_runs` and `on_overlap` of a `DueRun` are those of the copy that the scheduler read last for the workflow: at `load` or at the last `changed`.

### 5.8 Failures

- S48. When `start_scheduled` answers `Err`, the failure is logged at `error`, the mark stays at the fire time, and the file is left as it was. No notification is sent: there is no run, and the `stalled` event is second wave. Nothing is tried again for that fire time in this process. After a restart S9 finds the fire time later than the end of the file and starts one run, for the latest fire time that has passed.
- S49. A failure for one workflow, in `load` or in a turn, leaves every other workflow as if the failure had not happened: their entries are made, their changes are taken up and their due runs are started in the same `load` or turn.
- S50. A workflow whose accepted copy or paused state cannot be read, whose copy does not parse, or for which `Timetable::of` fails has no entry, and starts nothing until a later `changed` or the next start of the daemon reads it well. Its file is neither written nor removed. The log line names the space, the workflow and the cause.
- S51. An entry whose timetable has no fire time later than its mark answers `None` from `next_fire_of` and asks for no sleep. It is not an error and logs nothing.
- S52. The log, through the `log` facade. Every line names the space and the workflow it is about.

  | Event | Level |
  | --- | --- |
  | A run was started: the fire time and the run id | `info` |
  | A fire time was skipped by `StartRuns`: the fire time | `info` |
  | The file was repaired from an active run (S20): the fire time | `info` |
  | `start_scheduled` failed: the fire time and the error with its sources | `error` |
  | A write of the file failed: the error with its sources | `error` |
  | A workflow cannot be scheduled (S50): the error with its sources | `error` |
  | The workflows of a space cannot be listed (S33) | `error` |
  | A removal of the file failed | `warn` |
  | The file cannot be read (S27); the file ends in the future (S34); a run state or a context of an active run cannot be read (S22); `changed` names an unknown space (S40) | `warn` |

  The scheduler reads no secret, no parameter value and no environment, and a log line holds no text of a workflow file other than its name, so no line can hold a secret value. (reading)

### 5.9 Time

- S53. Every moment that the scheduler keeps, writes or hands on is a `Timestamp` in UTC. A zone is used in one place only: inside `Timetable`, which the scheduler asks for fire times.
- S54. The scheduler takes the time only from its clock, with `Clock::now`, and waits only with `Clock::sleep_until`. (reading, and `clippy.toml`)
- S55. A timetable is built at `load` and whenever a turn takes up the workflow after `changed`, and at no other time.

### 5.10 Memory and the engine

- S56. An entry holds the space name, the workflow name, the `Timetable`, the texts of `cron` and `timezone`, the mark, `max_runs`, `on_overlap` and at most one last interval that waits to be written. The scheduler holds no `Workflow`, no text of a workflow file and no `AcceptedCopy` after the read in which it was used, and `load` holds one at a time.
- S57. `Engine::start_scheduled` calls `Engine::start_run(RunStart::scheduled(due.space.clone(), due.workflow.clone(), due.scheduled_for, due.interval, entropy))`. On `Ok` it answers `Started::Run` with `StartedRun::run_ref()` and drops the `StartedRun`; the run goes on. It never answers `Skipped`. On `Err` it answers the `StartRunError` unchanged. So a scheduled run has `trigger: schedule` with the fire time, `started_by: daemon` and the interval of S10.
- S58. Outside tests the crate has no `unwrap`, `expect`, `panic`, `println!` or `unsafe`, and its public signatures have no `anyhow`, no boxed error and no `String` as an error. (reading, and the lints)

## 6. Examples

`0 3 * * *` in a space whose zone is `UTC`, the file ending at `2026-12-24T03:00:00.000Z`.

1. The daemon runs. The timer is set for `2026-12-25T03:00:00.000Z`. At that moment a run is created with `scheduled_for: 2026-12-25T03:00:00.000Z` and the interval from `2026-12-24T03:00:00.000Z` to `2026-12-25T03:00:00.000Z`, then the file is written with that interval, then the timer is set for `2026-12-26T03:00:00.000Z`.
2. The daemon was down from `2026-12-24T20:00:00.000Z` to `2026-12-27T10:00:00.000Z`. After `release` one run is created, with `scheduled_for: 2026-12-27T03:00:00.000Z` and the interval from `2026-12-26T03:00:00.000Z`. The fire times of 25 and 26 December get no run.
3. The workflow is paused at `2026-12-24T12:00:00.000Z`: the entry and the file go. It is resumed at `2026-12-26T12:00:00.000Z`: the file is written with the interval from `2026-12-25T03:00:00.000Z` to `2026-12-26T03:00:00.000Z` and nothing is started. The next run is at `2026-12-27T03:00:00.000Z`.
4. The daemon crashed at `2026-12-25T03:00:00.000Z` after the run was created and before the file was written. At the next start, at `2026-12-25T03:05:00.000Z`, `load` finds the active run, writes the file with its interval, and after `release` starts nothing.

## 7. How it is tested

- The acceptance tests are one target, `tests/acceptance/tests/scheduler_schedule/`, in process: `pero_state::FileStore` in a temporary folder, `pero_contracts::ManualClock`, `Spaces` read from configuration files in a temporary folder, and a stand-in for `StartRuns` that records every `DueRun` with its entropy, answers what the case tells it to, and can be told to wait inside `start_scheduled` until the case lets it go. No case starts a `pero` process.
- Most cases drive the scheduler with `turn`, after setting the clock. The cases about the one timer and about waking drive `run` on the local runtime and wait with `ManualClock::wait_for_pending`.
- A crash is shown by building on disk what it leaves and calling `load` on a new scheduler. An active scheduled run is made through `RunStore::create_run` or through the real `Engine::start_run` with a launcher that never ends an attempt.
- Failures of the store are shown with a wrapper around `FileStore` that fails chosen calls. The case with the real engine (S57) uses `pero_engine::Engine` with stand-ins for the launcher and the secrets.
- No test waits for real time. The watchdog of the harness (`pero_acceptance::within`) only ends a failing test.

## 8. Files and dependencies

The task owns the crate `pero-scheduler`. It may touch:

- `crates/pero-scheduler/Cargo.toml`, `crates/pero-scheduler/src/**`: the developer.
- `Cargo.lock`, as far as the new dependencies of the two manifests change it: the developer.
- `tests/acceptance/tests/scheduler_schedule/**`, and one line in `tests/acceptance/Cargo.toml` that adds `pero-scheduler = { workspace = true }` under `[dev-dependencies]`: the acceptance test author.
- `tasks/210-scheduler-schedule/**` and the section of this task in `docs/open-questions.md`.

Dependencies of `pero-scheduler`, all from `[workspace.dependencies]`, none new to the workspace:

| Crate | Reason |
| --- | --- |
| `pero-contracts` | The base types, the clock, the state documents, `ScheduleStatus` |
| `pero-workflow` | `parse` and `Timetable` |
| `pero-state` | `WorkflowStore`, `RunStore` and their errors |
| `pero-config` | `Spaces`, and `SecretProvider` in the bounds of S57 |
| `pero-engine` | `Engine`, `RunStart`, `StartRunError` and the traits in the bounds of S57 |
| `log` | The log of the daemon |
| `thiserror` | The two error enums |
| `tokio`, features `sync` and `macros` | `Notify` for the wake of `run`, an async `Mutex` for S4, `select!` to wait for the timer or the wake. No `rt`: the crate starts no task |

Development dependencies: `tokio` with `macros` and `rt`, and `tempfile`.

## 9. Notes for other tasks

For each task, first the paragraph that its row of the board gets, in board form, as design review 1 confirmed or corrected it; then what the designer of that task may want to know beyond it.

### 211 (limits and pools), in this crate

For the row: From 210: a scheduled start reaches 211 through the trait StartRuns of pero-scheduler, which 211 implements around the engine and 300 hands to Scheduler::load in place of the engine. The DueRun carries max_runs and on_overlap of the copy the scheduler read last. 211 answers Started::Skipped before it calls Engine::start_run, and Started::Run for a run that waits in the queue of one. A skipped fire time is settled by the scheduler like a started one and is not offered again. 210 itself does not change.

Beyond the row. The values of the `DueRun` may be one version behind the copy the run gets (200, R9). 211 reserves a place before `Engine::start_run` and binds the reservation to `StartedRun::run_ref()` before its next `await` (200, section 8). A run that waits in the queue of one exists and waits at `Gate::run`. 211 logs why it skipped; 210 logs that a fire time was skipped (S52). The command `run_start` of 304 does not go through `StartRuns`; what it shares with 211 is 211's to offer.

### 212 (recovery), in this crate

For the row: From 210: Scheduler::load must have completed before the first Engine::adopt, because load reads which fire time already has an active run and an adoption can remove a marker. After the last adoption, also when one failed, 212 calls Scheduler::release, and no turn starts a run before that. Its tests show that a scheduled run that was created before a crash and whose last interval file was not written is not started a second time, whether the adoption finds it alive or dead, and that a marker whose creation was interrupted leads to one run for its fire time.

Beyond the row. `load` reads `active_runs` once and, for a workflow whose file is behind, `run_state` and `run_context` of its active runs (S20); it takes no run and removes no marker, so "reads no run folder itself" of the row of 212 binds 212 only. A marker whose run does not exist is left for `take_run`, which answers `Leftover` (S19, K2). What 212 does with a run whose adoption failed is its own decision, and the schedule does not wait for it.

### 222 (the reload gate and the periodic check), in `pero-preflight`

For the row: From 210: after every acceptance of a new version, every removal and every return of a workflow, by the reload command or by the periodic check, the name reaches Scheduler::changed before the next await. 222 lives in pero-preflight, which does not depend on pero-scheduler, so it hands the names to a callback or returns them, and the assembly makes the call. It hands over no workflow and no schedule. The periodic check waits on the clock by itself; 210 has no timer for it. The first pass at the start runs before Scheduler::load and reports the workflows it removed.

Beyond the row. That the periodic check is built by 222 and not by 210 is already ruled: 134 design review 1, finding 4, and 023, section 12, the notes for 210, point 1. A workflow that a reload keeps because its file cannot be read is a workflow like every other for the scheduler (023, the same notes, points 2 and 3): S5 reads only the accepted copy. A name that reaches `changed` for a workflow that did not change is harmless and costs one read. A workflow that returns after a removal is an entry like a new one and is owed nothing (S45), which answers finding 9 of 111 design review 1. The scheduler does not touch the paused state of a removed workflow (S46).

### 300 (the assembly)

For the row: From 210: one Rc of the Scheduler over the file store and the starter, which is the engine or the type of 211. The order at the start: the spaces with the system space, the store, the engine, the first pass of 222 and the system workflow of 231, Scheduler::load, whose error ends the start, Scheduler::changed for every workflow the first pass removed, the adoption of 212 and Scheduler::release, spawn_local of Scheduler::run, then the socket. The handlers of workflow_pause, workflow_resume, workflow_apply and workflow_delete call Scheduler::changed right after their call of the store or of pero-preflight returns, also after a delete that failed after it removed the workflow. The acceptance tests of 300 show for each of these commands and for a reload that the schedule follows without a restart. The entropy comes from getrandom with a fallback. On a stop the task of run is dropped.

Beyond the row. A call of `changed` that is forgotten lasts until the next start of the daemon: a paused workflow would go on running, which is why the row asks for the tests. The calls of `changed` for the workflows that the first pass removed close K15: `load` sees only the names that exist, and the file of a removed workflow would otherwise stay. A call made before `release` is kept (S24). The delete that failed after it removed the workflow is the `DeleteError` whose `removed()` is true (221, section 13). The fallback of the entropy is the assembly's choice, for example the low bits of the clock: the engine tries other ids when one is taken. Dropping the task of `run` is safe at any point (S4). The scheduler is the only writer of the last interval file while the daemon runs, apart from the removals of 221.

### 304 (the run commands of the daemon)

For the row: From 210: run_start without dates takes its interval from pero_scheduler::manual_interval and hands it to RunStart::manual. UnknownSpace and NoWorkflow map to not_found. 304 decides the answer for a schedule whose zone the machine does not know. A manual run does not move the schedule and writes no last interval file.

Beyond the row. Which answer of the API the variants `Read`, `Parse` and `Schedule` get is 304's to decide; an unknown zone is a state that the user repairs (A8). The copy is read once by `manual_interval` and once by the engine; a version accepted between the two gives the run the interval of the older schedule, the same allowance as in 200, R9.

### The stub of 159, in `pero-api`

Nothing follows for it. 159 D6 decides that the stub has no scheduler, evaluates no cron expression and looks no time zone up, gives every manual run the empty interval at the time of creation, and says so. That stands. The stub is a stand-in for the clients, which show the interval they are given; that the daemon gives a workflow with a schedule another interval (D14) is the difference between a stand-in and the daemon, and 159 leaves its own door for it, a way for a seed to state an interval, which nothing in 210 needs.

### The contracts

None is needed. One gap is recorded for the person (A8): `ScheduleStatus::active` is `true` for a workflow whose zone is unknown, and the API has no place to say that it will not run.

## 10. Split

The task is not split: it is one state machine with one public type, and its parts cannot be reviewed apart. Design review 1 confirmed that it fits one pull request, with `manual_interval` in it.

No task follows from this design. The two proposals of iteration 1 are struck: `2NN-scheduler-manual-interval`, because there is no split, and `1NN-api-stub-manual-interval`, because it would reverse 159 D6 and change frozen tests of 159 (section 9, "The stub of 159").

## 11. Later features

Nothing of `docs/later.md` is built. The design leaves room for it in these ways. Catch-up needs the fire times between the mark and the present; the mark is on file, so a later task can walk `Timetable::next_after` from it where this task takes only the latest. `run_after` gives a dependent run the interval of the run before it, which is in that run's context. Run for a period passes dates to `RunStart::manual` and does not touch the scheduler. The coordinator needs a switch that stops the schedule: `release` is the place where its opposite would go.

## 12. Cost

- Memory. Design review 1 measured its prototype of this design with a counting allocator: the entry type is 536 bytes, and 1,280 bytes are kept per workflow, which is 128,092 bytes for 100 workflows in one zone and 130,602 bytes with 20 zones, against the 30 MB of the whole idle daemon. The number is the same for workflow texts of 152 and of 14,463 bytes, so no text is kept. The peak during `load` was 146,576 bytes above the start for small texts and 273,855 bytes for texts of 200 steps: one accepted copy and its parsed `Workflow` are alive at a time. For 100 different zones nothing was measured; 102 measured 100 timetables in 100 zones at 0.4 to 0.5 MB, most of it zone rules.
- CPU. Idle, the scheduler is one pending sleep. A turn costs one search in the timetable per due entry and one file write.
- Start. Per workflow `load` reads the accepted copy, checks its hash, parses it, builds the timetable and reads two small files. A workflow that is new to the schedule costs one write, once. A workflow whose file is behind costs two small reads for each of its active runs.
- The time and the CPU of a turn were measured by nobody (section 14). The developer adds a unit test that bounds the size of the entry type at 1024 bytes, so that a later change cannot grow it unseen.

## 13. Known limits

- K5. A fire time can be started twice. When the write of the file fails after a run was created (S23), the write is tried again only in the next turn, and under `run` that turn comes at the next fire time of any workflow or at the next `changed`. For a daemon whose one workflow runs once a day that is up to a day. When the daemon stops or dies in that time and the run has finished by then, the next start finds the old file and no marker, takes the fire time as missed, and starts a second run for the same interval. The failed write is logged at `error`. This task does not shorten the window: a write that waits could ask for an earlier turn through the same sleep, at the price of a wake that is not a fire time. It is an entry for the person, with A2 (section 15).
- K6. A failed start is not tried again before the next start of the daemon (S48). A workflow that cannot be read stays off the schedule until a `changed` or a restart (S50), also when the cause was passing. A space whose workflows could not be listed at a start (S33) has no schedule until the next start, behind one `error` line, also when the cause was passing.
- K7. Between a command and the turn that takes it up lie milliseconds. A daemon that stops in them leaves: after a resume, no file, so the workflow is taken up at the next start as one that is owed nothing; after a pause, a removal or a switch-off, a file, which is removed at the next start unless the workflow is back on the schedule by then, in which case one run may be started for a fire time that passed.
- K8. A schedule that was changed while the daemon was down is compared with the mark of the old schedule (S29): if the new schedule has a fire time between that mark and the start, one run is started. The same change while the daemon runs starts nothing (D7). The difference comes from the mechanism and not from a wish: the file does not say under which schedule it was written. A rule that holds both ways needs no change of a contract: at `load`, when the interval on file is not `timetable.last_interval(end of the file)` of the schedule in force, the schedule changed, and the third row of S41 applies. It is not taken here because it also gives up the run of a daemon that was down at a fire time and finds a changed schedule at its start, which is a missed run by the words of the concept. The choice is the person's, with A4.
- K9. A file that ends in the future, which a clock that was wrong can leave, holds the schedule of that workflow until that moment (S34). A pause and a resume reset it.
- K10. The guard against a clock that moves backwards is the mark, and a workflow that leaves the schedule loses it (D6). A clock that steps back over a fire time, with a pause and a resume of the workflow after it, can start the run of that fire time again.
- K11. A space that is taken out of the configuration keeps its files in the data root. When it is configured again, each of its workflows is compared with the old file and may start one run at that start.
- K12. An update of the zone database is followed at the next start of the daemon or the next change of the workflow (D16).
- K13. How soon a real sleep notices a step of the system time is the property of the clock of `pero-platform`, which reads the time again at least every `SystemClock::MAX_TIMER_WAIT`; the scheduler adds nothing to it.
- K14. A first file that could not be written. When the write of S26 or of the first row of S41 fails, the workflow has its mark in memory only. When the daemon is then down at the next fire time, the next start finds no file, takes the workflow as one that is owed nothing (S26), and the missed run is not started. It is the mirror of K5: the same cause and the same `error` line, a run too few where K5 has one too many.
- K15. The file of a workflow that the first pass of a start removed. `load` looks only at the names of `workflow_names`, so such a file stays on disk unless the assembly calls `changed` for the workflow after `load`, as the note for 300 asks (section 9). Where that call is missing and the workflow returns during another downtime, the old file makes one run due at that start, against D5.

## 14. Unverified

The designer built nothing and ran nothing, in either iteration: no prototype, no test, nothing on Linux. The design rests on reading the merged code of `pero-engine`, `pero-state`, `pero-workflow`, `pero-config` and the clocks, and the specifications named in the text.

Shown by design review 1, with a prototype of sections 4 and 5 (its section "What was run"): section 4 builds against main as written; `tokio` with `sync` and `macros` only gives the wake of S4; the 66 acceptance cases of iteration 1 pass on macOS and on Linux, so their fire times, intervals and file values are right; the remedy of finding 1 and the boxed source of finding 2; the cases 75 and 77 to 81 and the additions to the cases 7, 15 and 22, each as a probe; the memory numbers of section 12.

Not shown by anything: case 76, which follows the words of the remedy for an `Err` of `run_state` and was no probe; the call counts of the cases 18, 21 and 24 as they are written now, of which the review names only that case 18 changes; the time and the CPU of a turn, and the 30 MB of the whole daemon with the scheduler in it; behaviour over a store whose calls give way to other tasks, which `FileStore` never does; the log lines of S52; memory with 100 different zones.

## 15. For the person

Each with the default that holds meanwhile. All are in `docs/open-questions.md`.

Questions:

- A3. What is owed to a workflow that comes onto the schedule: one that is resumed, switched on, accepted for the first time or returned after a removal. Default: nothing; its next run is at its next fire time, and only a daemon that was down at a fire time of a workflow that was on the schedule owes a run. The other choice is one run of the latest interval at a resume.
- A4. Does a change of `cron` or `timezone` start a run. Default: not while the daemon runs; the same change found at a start may start one run (K8). A rule that is the same both ways is possible without a change of a contract, and K8 says what it gives up.
- A5. A scheduled start that fails. Default: logged at `error`, not tried again before the next start of the daemon, and no notification, because the `stalled` event is second wave.
- A8. A workflow whose zone the machine does not know. Default: not scheduled, a manual run without dates is refused, and the API still shows the schedule as active. A contract task could add the reason to `workflow_show`; none is opened.
- K5, with A2. After a failed write of the last interval file, a restart before the next turn starts a fire time a second time if its run has finished. The window lasts until the next fire time of any workflow, up to a day for a lone daily one. Default: accepted, and the failed write is logged at `error`.

For information, no decision is asked:

- A1. The interval of a run is never joined to the last interval on file, so a changed schedule can leave a gap or an overlap between two intervals. It follows from the concept and from 102 D14.
- A2. At a fire time the run is created before the last interval file is written. It follows from the concept: the other order loses the run of a daemon that died at the scheduled moment. No run is lost; K5 above is where one can be started twice.
- A6. A manual run without dates of a workflow without a schedule covers the empty interval at the present time (020, A9, confirmed).
- A9. A last interval file that ends in the future holds the schedule until then.

A7 (the zone database is read again for a workflow only when the workflow is read again), A10 (the scheduler is told of a change with `Scheduler::changed`) and A11 (the schedule is held by `load` and let go by `release`) are the simplest decisions and are recorded in the same place.
