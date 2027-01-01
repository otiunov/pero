# 210-scheduler-schedule: specification

Design iteration 1.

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
- D3. **The run first, the file second.** At a fire time the scheduler has the run created and then writes the last interval file. A crash between the two leaves an active run whose context names the fire time, and the next start reads that and starts no second run (D4). The other order would lose the run with nothing left to show it. Reason: the brief of the task, "neither loses the run silently nor starts it twice"; the concept, "It is needed from the first version". **Assumption A2.**
- D4. **At the start the mark is the later of the file and of the active scheduled runs.** `load` reads the markers of the active runs once and, only for a workflow whose mark is behind, the contexts of its active runs. Reason: `CLAUDE.md`, "After a restart the daemon reads only the active run markers, never the whole history". It runs before the first adoption, because an adoption can finish a run and remove its marker (203, A13).
- D5. **A workflow that comes onto the schedule is owed nothing.** When the scheduler finds a workflow on the schedule that it did not have there, it writes the interval that the latest scheduled run would have had as the last interval, and starts nothing. That covers a workflow that is new, one that is resumed, one whose `enabled` became true, and one that returned after a removal. Reason: the concept promises the missed run for a daemon that "was down at a scheduled moment", and a pause "stops only the schedule"; nothing says that a resume makes up for the pause. **Assumption A3.**
- D6. **A workflow that leaves the schedule loses its last interval file.** The file exists for the workflows that were on the schedule when the daemon last looked. So a workflow that was paused or switched off while the daemon was down at a fire time starts nothing at the next start, and a space whose schedule default is turned on does not start one run of every workflow at once. Reason: D5 across a restart; 016 B34, "the daemon starts runs on schedule exactly while `active` is true". 111 leaves the decision to this task (111, section 12). **Assumption A3.**
- D7. **A change of the schedule starts nothing by itself.** When a new version of a workflow that is on the schedule has another `cron` or `timezone`, the mark moves forward to the latest fire time of the new schedule that has passed; it never moves back. A new version with the same two fields keeps the mark, so a fire time that is due at that moment is not lost. Reason: D5; 102 A13. **Assumption A4.**
- D8. **The scheduler is told, it does not look.** `Scheduler::changed(space, workflow)` is a synchronous call without a payload. The scheduler reads the workflow again from the store before its next decision. Reason: `CLAUDE.md`, "No file system event subscriptions"; the store is the one source, so the caller cannot hand over a stale value, and 016 B34 holds to the letter: a pause that was written before a turn begins stops the run of that turn. **Assumption A10.**
- D9. **A failed start is logged and not tried again in the same process.** The last interval file is not written for it, so the next start of the daemon sees the fire time as missed and tries once. Reason: the concept defines no retry of a start; a retry loop would be a second timer. **Assumption A5.**
- D10. **A workflow that cannot be read or whose zone is unknown is not scheduled**, is logged at `error`, and keeps its last interval file. It never falls back to UTC. Reason: 102 R1. **Assumption A8.**
- D11. **The scheduler keeps no workflow.** Per workflow on the schedule it keeps the two names, the `Timetable`, the text of `cron` and `timezone`, the mark, `max_runs` and `on_overlap`. A workflow is parsed, looked at and dropped. Reason: the lightness budget; 100 design review 1, finding 12; 102 R9.
- D12. **One timer.** The scheduler sleeps until the earliest next fire time of all workflows. It wakes for that, for `changed` and for `release`, and for nothing else. Reason: the lightness budget, "close to zero CPU".
- D13. **The crate starts no task.** `Scheduler::run` is a future that the assembly starts with `tokio::task::spawn_local`. `Scheduler::turn` is one pass of it, which the tests call directly. Reason: `CLAUDE.md`, "Async runtime"; a test then needs no task and no waiting.
- D14. **A manual run without dates of a workflow without a schedule covers the empty interval at the present time.** With a schedule it covers `Timetable::last_interval(now)`, also when the workflow is paused or switched off. Reason: the concept, "the same one the latest scheduled run had or would have had"; 020 A9, which this task owns and confirms. **Assumption A6.**
- D15. **The spaces are fixed while the daemon runs.** The scheduler holds the `Spaces` it was given. Reason: 131 D21, every change of the configuration takes a restart.
- D16. **The timetable is built again whenever a workflow is read**: at `load` and at every `changed`. There is no rebuild on a timer. Reason: D12; 102 R8 asks for a rebuild "at each reload and periodic check", and 222 calls `changed` only for a workflow that changed. So an update of the zone database is followed at the next start of the daemon or the next change of the workflow. **Assumption A7.**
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

    /// The earliest fire time of the workflow that is later than its mark. `None` when
    /// the workflow has no entry, and when its timetable has no such fire time.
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
    Read { space: SpaceName, workflow: WorkflowName, #[source] source: ReadWorkflowError },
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

If `IntervalError` or `ParseError` is exported under another path, the developer uses that path. Neither enum is `#[non_exhaustive]`.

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

- S19. The states that a crash or a stop can leave at a fire time `F` of a workflow whose file ends at an earlier fire time `E`, and what the next `load` and the first turn after `release` make of each:

  | # | Left on disk | At the next start |
  | --- | --- | --- |
  | K1 | The file ends at `E`. No run for `F` | `F` is later than the mark: one run is started for the latest fire time that has passed |
  | K2 | The file ends at `E`. A marker of a creation that did not complete: `run_context` answers `None` | As K1. The marker is 212's to handle |
  | K3 | The file ends at `E`. An active run whose context has `trigger: schedule` with `scheduled_for: F` | The mark becomes `F`, the file is written with the interval of that context, and no run is started for `F`. If a later fire time has passed, one run is started for the latest |
  | K4 | The file ends at `F`. The run for `F` exists, active or finished | Nothing is started for `F` |

- S20. `load` calls `RunStore::active_runs` once. For an entry whose mark comes from the file and is earlier than its base at `now`, it calls `run_context` for every active run of that space and workflow. For each context whose trigger is `Trigger::Schedule { scheduled_for }` with `scheduled_for` later than the mark, the mark becomes `scheduled_for`. When that raised the mark, the file is written with the `interval` of the context that gave the final mark.
- S21. `load` reads no run that has no marker and lists no run folder. It calls `run_context` for no run of a workflow whose mark is not behind, and for no run of a workflow that has no entry.
- S22. A context that cannot be read (`run_context` answers `Err`), or that is `None`, raises no mark. The first is logged at `warn`.
- S23. When the write of the file fails, the mark stays as it is in memory, the failure is logged at `error`, and the write is tried again in every later turn (S14) until it succeeds, until a later write of the file of the same workflow replaces it, or until the workflow loses its entry. No sleep is added for it.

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

- S40. `changed` reads nothing and writes nothing. It records the two names and wakes `run`. Several calls for one workflow before a turn are one. A call for a space that is not in the `Spaces` of the scheduler is logged at `warn` when the turn takes it up, and changes nothing.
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

- S48. When `start_scheduled` answers `Err`, the failure is logged at `error`, the mark stays at the fire time, and the file is left as it was. Nothing is tried again for that fire time in this process. After a restart S9 finds the fire time later than the end of the file and starts one run, for the latest fire time that has passed.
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
  | The file cannot be read (S27); the file ends in the future (S34); a context cannot be read (S22); `changed` names an unknown space (S40) | `warn` |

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

- The acceptance tests are one target, `tests/acceptance/tests/scheduler_schedule/`, in process: `pero_state::FileStore` in a temporary folder, `pero_contracts::ManualClock`, `Spaces` read from configuration files in a temporary folder, and a stand-in for `StartRuns` that records every `DueRun` with its entropy and answers what the case tells it to. No case starts a `pero` process.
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

### 211 (limits and pools), in this crate

A scheduled start goes through `StartRuns`. 211 adds a type that implements it around the engine: it reads `max_runs` and `on_overlap` from the `DueRun`, which are those of the copy the scheduler read last and may be one version behind the copy the run gets (200, R9); it reserves a place or answers `Started::Skipped` before it calls `Engine::start_run`; after the call it binds the reservation to `StartedRun::run_ref()` before its next `await` and answers `Started::Run`. The assembly then gives that type to `Scheduler::load` in place of the engine. Nothing of 210 changes: `Scheduler` is generic over `StartRuns`, and a `Skipped` fire time is settled like a started one (S13). A run that waits in a queue of one is a run that exists and waits at `Gate::run`, so its answer is `Started::Run`. 211 logs why it skipped; 210 logs that a fire time was skipped. The command `run_start` of 304 does not go through `StartRuns`; what it shares with 211 is 211's to offer.

### 212 (recovery), in this crate

The order at the start of the daemon is: build the engine; `Scheduler::load`; adopt every active run; `Scheduler::release`. `load` has to complete before the first `Engine::adopt`, because it reads the contexts of active runs to see which fire time already has a run (S20), and an adoption can finish a run and remove its marker. `release` is the one call by which 212 says that every marker was handled; until then no turn starts a run, and the missed run of each workflow is started by the first turn after it (S24, S25). 212 calls `release` also when an adoption failed: what it does with that run is its own decision, and the schedule does not wait for it. `active_runs` is read by both tasks; 210 reads it once, in `load`.

### 222 (the reload gate and the periodic check)

After every call of the store that accepts a version of a workflow or removes a workflow, 222 calls `Scheduler::changed(space, workflow)` for that workflow, before its next `await`: then no turn can run between the two. It hands over no workflow and no schedule. It calls `changed` only for a workflow whose accepted version changed or that was removed or returned; a call for an unchanged workflow is harmless and costs one read. 210 has no timer for the periodic check and does not decide when it runs: that is 222's, which waits on the clock by itself (the line of 134, section 10, that gives the timing to 210 is replaced by this). A workflow that returns after a removal is an entry like a new one and is owed nothing (S45), which answers finding 9 of 111 design review 1. The paused state of a removed workflow is not touched by the scheduler (S46).

### 300 (the assembly)

It holds one `Rc<Scheduler<FileStore, R>>`, where `R` is the engine or, after 211, the type of 211. The order at the start: spaces with the system space; the store; the engine; the first pass of 222 and the acceptance of the system workflow by 231, so that the accepted copies are current; `Scheduler::load`, whose error ends the start of the daemon; the adoption of 212 and `release`; `tokio::task::spawn_local` of `scheduler.run()`; then the socket. The handlers of `workflow_pause`, `workflow_resume`, `workflow_apply` and `workflow_delete` call `changed` right after their call of the store or of `pero_preflight` returns, also after a `DeleteError` whose `removed()` is true (221, section 13). The entropy source is `getrandom::u32` with a fallback of the assembly's choice when it fails, for example the low bits of the clock: the engine tries other ids when one is taken. On a stop the task of `run` is dropped; that is safe at any point (S4). The scheduler is the only writer of the last interval file while the daemon runs, apart from the removals of 221.

### 304 (the run commands of the daemon)

`run_start` without dates takes its interval from `pero_scheduler::manual_interval(store, spaces, space, workflow, now)` and hands it to `RunStart::manual`. It maps `UnknownSpace` and `NoWorkflow` to `not_found`, as the engine's errors of the same name, and the rest to `internal`; a workflow whose zone is unknown cannot be started by hand until the zone is fixed (A8). The copy is read once here and once by the engine; a version accepted between the two gives the run the interval of the older schedule, which is the same allowance as in 200, R9. A manual run does not move the mark and does not write the last interval file.

### The stub of 159, in `pero-api`

The stub gives every manual run the empty interval at the time of creation (159, D6). That agrees with D14 for a workflow without a schedule and differs for a workflow with one. A small task in `pero-api` follows (section 10).

### The contracts

None is needed. One gap is recorded for the person (A8): `ScheduleStatus::active` is `true` for a workflow whose zone is unknown, and the API has no place to say that it will not run.

## 10. Split

The task is not split: it is one state machine with one public type, and its parts cannot be reviewed apart. If the design review finds it too large, the one part that can leave is `manual_interval` (4.3, 5.6), which only 304 uses.

Tasks that follow, for the main session:

- `2NN-scheduler-manual-interval` (only if the review asks for the split): the function `manual_interval` with its error enum and the statements S35 to S39. Crate `pero-scheduler`. Depends on 102 and 111. It is not on the critical path for 211; the rest of 210 is.
- `1NN-api-stub-manual-interval`: the stub engine of `pero-api` gives a manual run of a workflow with a schedule the interval `Timetable::last_interval(now)` in the zone of the schedule or of the stub's space, and keeps the empty interval for a workflow without a schedule, so that the stub and the daemon agree (210, D14). Crate `pero-api`. Depends on 102 and 159. It changes frozen tests of 159, so it goes through the specification review of that task.

## 11. Later features

Nothing of `docs/later.md` is built. The design leaves room for it in these ways. Catch-up needs the fire times between the mark and the present; the mark is on file, so a later task can walk `Timetable::next_after` from it where this task takes only the latest. `run_after` gives a dependent run the interval of the run before it, which is in that run's context. Run for a period passes dates to `RunStart::manual` and does not touch the scheduler. The coordinator needs a switch that stops the schedule: `release` is the place where its opposite would go.

## 12. Cost

- Memory. An entry is under 1 KB without the zone rules: a `Timetable` is 440 bytes (102, integration 1), the names and the two texts are short strings, the rest is a few words. 102 measured 100 timetables in 100 zones at 0.4 to 0.5 MB, most of it zone rules, which one zone shares among its workflows. So 100 workflows cost about 0.1 MB in one zone and about 0.6 MB in 100 zones, against the 30 MB of the whole idle daemon. During `load` one accepted copy and its parsed `Workflow` are alive at a time: about 0.5 MB for a workflow at both limits (100 design review 1, finding 12), freed before the next.
- CPU. Idle, the scheduler is one pending sleep. A turn costs one search in the timetable per due entry and one file write.
- Start. Per workflow `load` reads the accepted copy, checks its hash, parses it, builds the timetable and reads two small files. A workflow that is new to the schedule costs one write, once.
- None of these was measured for the scheduler (section 14). The developer adds a unit test that bounds the size of the entry type at 1024 bytes, so that a later change cannot grow it unseen.

## 13. Known limits

- K5. When the write of the file fails after a run was created (S23), and the daemon stops before a later write succeeds, and the run has finished by then, the next start finds no sign of the run and starts a second run for the same interval.
- K6. A failed start is not tried again before the next start of the daemon (S48). A workflow that cannot be read stays off the schedule until a `changed` or a restart (S50), also when the cause was passing.
- K7. Between a command and the turn that takes it up lie milliseconds. A daemon that stops in them leaves: after a resume, no file, so the workflow is taken up at the next start as one that is owed nothing; after a pause, a removal or a switch-off, a file, which is removed at the next start unless the workflow is back on the schedule by then, in which case one run may be started for a fire time that passed.
- K8. A schedule that was changed while the daemon was down is compared with the mark of the old schedule (S29): if the new schedule has a fire time between that mark and the start, one run is started. The same change while the daemon runs starts nothing (D7).
- K9. A file that ends in the future, which a clock that was wrong can leave, holds the schedule of that workflow until that moment (S34). A pause and a resume reset it.
- K10. The guard against a clock that moves backwards is the mark, and a workflow that leaves the schedule loses it (D6). A clock that steps back over a fire time, with a pause and a resume of the workflow after it, can start the run of that fire time again.
- K11. A space that is taken out of the configuration keeps its files in the data root. When it is configured again, each of its workflows is compared with the old file and may start one run at that start.
- K12. An update of the zone database is followed at the next start of the daemon or the next change of the workflow (D16).
- K13. How soon a real sleep notices a step of the system time is the property of the clock of `pero-platform`, which reads the time again at least every `SystemClock::MAX_TIMER_WAIT`; the scheduler adds nothing to it.

## 14. Unverified

The designer built nothing and ran nothing: no prototype, no test, nothing on Linux. The design rests on reading the merged code of `pero-engine`, `pero-state`, `pero-workflow`, `pero-config` and the clocks, and the specifications named in the text. The exact fire times of the test cases are the fixtures UTC-1 and WAW-1 to WAW-4 of 102, which the acceptance tests of 102 hold on Linux and macOS. Not shown by anything: that the implementation of `StartRuns` for `Engine` compiles with the bounds of 4.1 as written; that `tokio::sync::Notify` and `select!` give S4 without the feature `rt`; the numbers of section 12.

## 15. For the person

The assumptions that change what a user sees, each with its default. All are in `docs/open-questions.md`.

- A1. The interval of a run is never joined to the last interval on file. After a change of the schedule or a time without runs there can be a gap or an overlap between two intervals. Default: as stated.
- A2. At a fire time the run is created before the last interval file is written. A crash between the two never loses a run and, with one narrow exception (K5), never starts one twice. Default: as stated. The other choice is the file first: never twice, but a crash in the window loses the run silently.
- A3. A resume, a switch of `enabled` to true, a return after a removal and a first acceptance start nothing for the time before; only a daemon that was down at a fire time of a workflow that was on the schedule owes a run. Default: as stated.
- A4. A change of `cron` or `timezone` while the daemon runs starts nothing by itself. Default: as stated. See K8 for the same change made while the daemon is down.
- A5. A scheduled start that fails is logged and is tried again only at the next start of the daemon. Default: as stated.
- A6. A manual run without dates of a workflow without a schedule covers the empty interval at the present time (020, A9, confirmed). Default: as stated.
- A7. The zone database is read again for a workflow only when the workflow is read again. Default: as stated.
- A8. A workflow whose zone the system does not know is not scheduled and cannot be started by hand without dates, while the API shows its schedule as active. Default: as stated; a contract task could add the reason to the answer of `workflow_show`.
- A9. A last interval file that ends in the future holds the schedule until then. Default: as stated.

A10 (the scheduler is told of a change with `Scheduler::changed`) and A11 (the schedule is held by `load` and let go by `release`) are decisions about the interface that no user sees; they are recorded in the same place.
