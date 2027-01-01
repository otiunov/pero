# 203-engine-rerun-attention: specification

Design iteration 2, after `design-review-1.md`; what changed for each finding is in `notes.md`, “Design 2”. Crate: `pero-engine`. The tree is main `1b86457`, which holds the tasks 200, 201 and 202.

A statement of `tasks/200-engine-core/spec.md` is cited as “200 E6”, one of `tasks/201-engine-retries-check/spec.md` as “201 RT4”, one of `tasks/202-engine-hooks-notify/spec.md` as “202 CL2”. The statements of this file have the letters AD, TU, WA, LS, CT, RG, GA, AL, DC, AC and TA.

## 1. Scope

The row of the board as it stood when the design began, shortened:

> Rerun from a step with reused steps; lost steps, `safe_to_restart`, the needs attention status with resume. From 200 design review 1: also the engine's side of adoption after a restart (212 is another crate); the rule for an open attempt without process and result; whether a run that needs attention holds its workflow's place; `wrapper_is_alive` before it restarts a lost attempt after a failed wait; a reused step's output must be reachable through `PERO_INPUTS_DIR`. Reads the source root from the run's document (032). From 200 design review 2: the rule RC1 measures its time with one sleep of the clock. From 201 design review 1: section 8 of 201 for 203. From 202 design review 1: sections 6 and 8 of 202 with the findings F4 to F7.

The row does not fit one pull request (section 9). Design review 1 confirmed the split, and the board now carries the scope of this task in the words of that review (“Row 203, the new scope”); the list below is the same scope. This task keeps the part that 204 and 212 need first:

1. **The engine's side of the adoption of a run after a restart.** `Engine::adopt` takes a run that has a marker and gives it a run task again, from the documents of the run alone: open attempts are settled by their result, by the liveness of their wrapper or by the time rule RC1; a step that waits for its retry is taken up; the marks that a daemon did not get to write are written; a close that was under way goes on.
2. **Lost steps and `safe_to_restart`.** A lost attempt of a step that is safe to restart is started again by the daemon when the loss is certain; every other lost attempt leads to needs attention, as in 200.
3. **The runs that the engine holds.** A private list of the runs that the engine drives and of the runs that rest in needs attention in it, which 204 and 208 build on, and with it what such a run keeps of the limits.

Out of scope, each with its task (section 8 and section 9):

- Rerun from a step with reused steps: the proposed task 207.
- Resume of a run that needs attention: the proposed task 208.
- Cancel: 204. The result check: 205. The notification without a run: 206. Limits and pools: 211. The scheduler's side of the recovery, which lists the markers and calls `adopt`: 212. The commands of the daemon: 304. The assembly: 300.
- Nothing of the wrapper, of the store or of the contracts changes.

## 2. What is merged and what this design rests on

- 200 gives the run task, the start and the end of an attempt, needs attention for every lost attempt (200 L1 to L5), the table of what a daemon that died leaves (200 section 6) and the rule RC1. 201 gives the retry decision in the one write that records an end (201 RT4) and the wait (201 WT1). 202 gives the close (202 CL1, CL2), its entries and the look-back.
- A run that needs attention has no run task: `StartedRun::end()` answered `Ok(NeedsAttention)` (200 L5, 202 CL2). The frozen tests hold that, so this task keeps it: a run is driven again by a new run task.
- `pero_state::FileStore::take_run` (110 T1 to T3): a store value that did not create a run owns it after `Taken`; `Leftover` removes the marker of a creation that did not complete; reading needs no ownership.
- `pero_wrapper::wrapper_is_alive(&ProcessRef)` answers `Ok(true)`, `Ok(false)` or an error that means “unknown, never gone”. A process that has ended and is not collected is not alive.
- The clock of a real daemon, `pero_platform::SystemClock`, waits against the wall clock: a sleep is a deadline, and it ends when the system time has reached it, also after a step of the system clock. The wrapper holds the timeout of a step as such a moment. D6 and K3 follow from this.
- The contracts already have what this task writes: `StepStatus::WaitingForRetry` (“An attempt failed and the next one is due at `retry_at`”), `StepStatus::Lost`, `FailureReason::Lost`, `StepSettings::safe_to_restart` (false when the step does not set it), `RunState::requests`, `RunContext::source_root`. **No contract changes.**

## 3. Decisions

Each names the rule it follows from. A decision that the concept does not cover is an assumption of section 15 and is in `docs/open-questions.md`.

- D1. **Split.** The row is three pull requests: this one, rerun (207) and resume (208). Reason: `CLAUDE.md`, “A task fits one pull request that a reviewer can read in one session”; 204 and 212 need the adoption, the lost steps and the list of held runs, and neither needs rerun or resume. Section 9.
- D2. **An adopted run gets a new run task, driven by the same loop as a started run.** The take-up (5.2) brings the run task to the state that a run task of the earlier daemon would have had, and from there every statement of 200, 201 and 202 holds. No second way to start, end or close anything (202 section 8, “203 adds no second way to run a hook”).
- D3. **`adopt` reads, the run task writes.** `adopt` takes the run, reads its documents and checks them; it calls no gate, as 200 R9 says for `start_run`, and it writes nothing but the one state of a run that it finds finished (AD5). So 212 can walk the markers quickly, and an `adopt` that fails has changed nothing but the ownership. (Concept, “After a restart the daemon reads only these markers and the folders of those runs”.)
- D4. **An open attempt is watched, and the end sequence of 200 records its end.** Concept, “Process tracking”: a result file means the step finished; no file and a live process means wait and look every one or two seconds; no file and a dead process means lost. The watch only decides when the end sequence runs; the result is then read and recorded as for every attempt, with the retry decision and `log_stop` in the one write (200 T3, 201 RT4).
- D5. **The liveness of a wrapper is asked through the launcher seam**: `StepLauncher::is_alive`, a method with a body that calls `pero_wrapper::wrapper_is_alive` (200 section 8, rule 2). The launcher is what starts wrapper processes, so it is also what can say whether one still runs, and a test stand-in can answer for the processes it made up.
- D6. **RC1 is measured by counting the waits of the watch**, not by one sleep for the sum and not by two readings of the clock. The sum is the timeout, the grace, `pero_wrapper::LOG_DRAIN` and a room of five seconds; the watch looks at the attempt every `WATCH_POLL` anyway, and the attempt is lost when as many of those waits have passed as the sum holds, counted from the first look that could not ask a process (200 RC1). The count starts no earlier than the daemon, so the sum is a lower bound. This departs from the wording of the row, “one sleep of the clock for the sum”, and keeps its aim. 200 design review 2, finding 1, took the sleeps of the clock to be timers that do not follow the wall clock. The clock of `pero-platform` is not that: a sleep of `SystemClock` is a deadline on the wall clock, and it “notices a step of the system clock and a machine that was suspended” (`crates/pero-platform/src/clock.rs`). So one sleep for the sum is ended early by a clock that is set forward, exactly what the finding wanted to exclude, while such a jump, whatever its length, ends at most the one wait of two seconds that is pending: the count loses at most `WATCH_POLL` for each jump, and `LOST_ROOM` has room for one. K3 has what remains. Assumption A10.
- D7. **A lost attempt that the daemon restarts is written `waiting_for_retry` with `retry_at` equal to its end.** The restart is then the retry path of 201 without a change: the wait, the gate, the next attempt number, what a daemon that died leaves (201 section 6) and what a cancel does (201 CN1 to CN3). The status `lost` keeps one meaning: a person has to look. (Concept: “If true, the daemon retries on its own”.)
- D8. **The daemon restarts a lost attempt only when the loss is certain, and only once in a row.** Certain means that the wrapper is known to be gone (LS1); 200 E1 and design review 1, finding 10, ask for that check. A loss that is only inferred from the time that has passed is not certain: nothing is then known about the wrapper, and the concept lets the daemon retry by itself only when “the process is dead” (design review 1 of this task, F1). Once in a row means that a restarted attempt that is lost as well leads to needs attention: a loss that repeats is not an accident of a restart, and an unbounded loop of restarts would run a command again and again without anybody being told. `retries.attempts` does not bound the restart: its default is 1, and with it `safe_to_restart` would do nothing.
- D9. **A lost attempt counts as an attempt** for `retries.attempts`: 201 RT3 is unchanged. The number of attempts in the state is the number that every view shows.
- D10. **The engine keeps a list of the runs it holds**, and a run that rests in needs attention keeps its run permit there (the open question 200 A18, answer (a)). With answer (b) two statements change (RG4, TU1) and nothing else.
- D11. **The gate learns of what a restart found running through two methods with a body**, `Gate::run_again` and `Gate::step_again`, which call `run` and `step` unless a gate overrides them (200 section 8, rule 2: “what 211 needs for a run it admits again”). Without them a run that already runs would wait at the gate like a run that never started.
- D12. **In a close that is taken up, an entry is due when it has no attempt** (202 design review 1, F4): a state `waiting` without an attempt did not start. An entry with an attempt is never started again by this task.
- D13. **A notification is decided again only where a close is under way** (F6). When an entry of the list has a state, the event has fired and no look-back is made. A run that is found at rest in needs attention, with nothing open and no hook due, is not decided again, so a restart reads no history for it (`CLAUDE.md`, “After a restart the daemon reads only the active run markers, never the whole history”).
- D14. **The time of RC1 for an entry** is the timeout of its command, by the expression that gave the wrapper its timeout at the start (`Workflow::hook_timeout`, 202 CE5): the command is that of the workflow copy of the run for a command of the workflow, and that of today's list for a default command of the space (F5). A key that names no command of today's list has no time: its open attempt is lost at once, and the close goes on (K5).
- D15. **A run with a cancel request is not adopted by this task** (`AdoptError::CancelRequested`). No run has such a request before 204 is merged; 204 replaces the statement (200 C10).
- D16. **A step with the status `reused` counts as a need that is met.** One word in two statements, so that 207 does not have to touch the take-up.
- D17. **No new dependency, no new type parameter of `Engine`, no new place in the file system.**

## 4. Interface

Everything of 200, 201 and 202 stays. `Engine::new`, `with_gate` and `with_history` keep their signatures, and `Engine` keeps its five type parameters.

### 4.1 Types of other crates that appear

`pero_contracts::api::RunRef`; `pero_contracts::state::{Attempt, ProcessRef, RunStatus, StepKey}`; `pero_contracts::workflow::{PoolName, Workflow}`; `pero_contracts::Duration`; `pero_state::{ReadStateError, StorageError, WriteStateError}`; `pero_workflow::FileError`; `pero_wrapper::ProcessRefError`.

### 4.2 The launcher seam

`StepLauncher` gets one method with a body. Nothing else of `launch.rs` changes, and the implementation for `pero_wrapper::Launcher` does not override it.

```rust
pub trait StepLauncher {
    type Started: StartedAttempt;

    async fn start(&self, launch: StepLaunch) -> Result<Self::Started, StartError>;

    /// Whether the wrapper process that a step state names still runs. An error means
    /// "unknown", never "gone".
    fn is_alive(&self, process: &ProcessRef) -> Result<bool, ProcessRefError> {
        pero_wrapper::wrapper_is_alive(process)
    }
}
```

### 4.3 The gate seam

`Gate` gets two methods with a body.

```rust
pub trait Gate {
    type RunPermit: 'static;
    type StepPermit: 'static;

    async fn run(&self, run: &RunRef, workflow: &Workflow) -> Self::RunPermit;
    async fn step(&self, run: &RunRef, step: &StepKey, pool: Option<&PoolName>)
    -> Self::StepPermit;

    /// The permit of a run that an earlier daemon admitted: the engine asks for it when it
    /// adopts a run whose status is not `queued`. A gate that counts overrides it and must
    /// not make the run wait for a place.
    async fn run_again(&self, run: &RunRef, workflow: &Workflow) -> Self::RunPermit {
        self.run(run, workflow).await
    }

    /// The permit of an attempt that an earlier daemon started and that is still open. A
    /// gate that counts overrides it and must not make the attempt wait for a place.
    async fn step_again(
        &self,
        run: &RunRef,
        step: &StepKey,
        pool: Option<&PoolName>,
    ) -> Self::StepPermit {
        self.step(run, step, pool).await
    }
}
```

### 4.4 The engine

```rust
impl<S, P, L, G, H> Engine<S, P, L, G, H>
where
    S: RunStore + WorkflowStore + 'static,
    P: SecretProvider + 'static,
    L: StepLauncher + 'static,
    G: Gate + 'static,
    H: HistoryStore + 'static,
{
    /// Takes a run that has a marker and drives it again from its documents.
    pub async fn adopt(&self, run: &RunRef) -> Result<Adoption, AdoptError>;
}

/// What `Engine::adopt` did.
#[derive(Debug)]
pub enum Adoption {
    /// The run has a run task again.
    Driven(StartedRun),
    /// The run was found finished with its marker still there. The engine wrote the state
    /// again, and the store removed the marker.
    Finished(RunStatus),
    /// The run has no marker: it is finished, or it never existed.
    NotActive,
    /// The marker was left by a creation that did not complete, and the store removed it.
    Leftover,
}
```

`StartedRun` is the type of 200: `summary()` is `RunSummary::new` of the run state and the context that `adopt` read, `run_ref()` the address, `end()` the answer of the run task.

### 4.5 The two rules as functions, and the constants

In a new module, exported from the crate root:

```rust
/// How long the engine waits between two looks at an attempt that it watches.
pub const WATCH_POLL: Duration = Duration::from_secs(2);

/// The room that the time rule adds to the timeout, the grace and the log drain: for the
/// last look of the wrapper at the process group and for the write of the result.
pub const LOST_ROOM: Duration = Duration::from_secs(5);

/// After how long an open attempt without a process and without a result is lost:
/// `timeout` + `grace` + `pero_wrapper::LOG_DRAIN` + `LOST_ROOM`, in whole seconds, and
/// `u64::MAX` seconds when the sum is larger.
pub fn lost_after(timeout: Duration, grace: Duration) -> Duration;

/// How many waits of `WATCH_POLL` the time rule lets pass for such an attempt: the seconds
/// of `lost_after(timeout, grace)` divided by the seconds of `WATCH_POLL`, rounded up.
pub fn waits_until_lost(timeout: Duration, grace: Duration) -> u64;

/// Whether the daemon starts a step again after an attempt of it was lost. `earlier` are
/// the attempts of the step before the lost one, oldest first; `certain` says that the
/// loss is certain (LS1).
pub fn restart_after_loss(earlier: &[Attempt], safe_to_restart: bool, certain: bool) -> bool;
```

With a timeout of one minute and the default grace of one minute, `lost_after` is 126 seconds and `waits_until_lost` is 63.

### 4.6 Errors

`RunError`, `StartRunError` and `StepStartError` are unchanged. One new enum, in `error.rs`, with every cause boxed:

```rust
/// Why a run was not adopted.
#[derive(Debug, thiserror::Error)]
pub enum AdoptError {
    /// The engine drives the run, holds it at rest, or another `adopt` of it is under way.
    #[error("the run {} is already held by this engine", .run.run_id)]
    Held { run: RunRef },
    /// The store could not take the run.
    #[error("cannot take the run {}", .run.run_id)]
    Take { run: RunRef, #[source] source: Box<StorageError> },
    /// The configuration has no space of the run.
    #[error("the space {} of the run {} is not known", .run.space, .run.run_id)]
    UnknownSpace { run: RunRef },
    /// A document of the run could not be read.
    #[error("cannot read the documents of the run {}", .run.run_id)]
    Read { run: RunRef, #[source] source: Box<ReadStateError> },
    /// The run has a marker and a run folder and no run state.
    #[error("the run {} has no run state", .run.run_id)]
    NoRunState { run: RunRef },
    /// The run has no context.
    #[error("the run {} has no run context", .run.run_id)]
    NoContext { run: RunRef },
    /// The workflow copy of the run does not pass the check of the workflow format.
    #[error("the workflow copy of the run {} is not valid", .run.run_id)]
    Workflow { run: RunRef, #[source] source: Box<FileError> },
    /// A step of the run has no state, or a state that the engine does not write.
    #[error("the state of the step {step} of the run {} cannot be taken up", .run.run_id)]
    StepState { run: RunRef, step: StepKey },
    /// The run state holds a cancel request. Until 204 such a run is not adopted.
    #[error("the run {} has a cancel request", .run.run_id)]
    CancelRequested { run: RunRef },
    /// The run was found finished, and the store refused the write that removes its marker.
    #[error("cannot write the finished state of the run {}", .run.run_id)]
    Write { run: RunRef, #[source] source: Box<WriteStateError> },
}
```

As in 200, 4.6: a test never matches an error enum of the engine exhaustively.

## 5. Behaviour

“The engine writes X” is one call of `RunStore::write_run_state` or `RunStore::write_step_state` with the whole document. *A command* is a step or an entry of a close. *An open attempt* is the last attempt of the state of a command when it has no `ended_at`.

### 5.1 `adopt`

`adopt(run)` does this, in the order of this list, and returns at the first answer. The statements keep the numbers of iteration 1, which the rows of the board cite; AD3 stands behind AD5 since iteration 2 (design review 1, F9).

- AD1. When the list of the engine (5.6) holds the run, the answer is `Err(Held)`, and nothing is asked of the store. Otherwise the run is noted in the list as being adopted, before anything is awaited, and the note goes away when `adopt` answers with anything but `Ok(Driven)`.
- AD2. `RunStore::take_run(run)`. `NotActive` is `Ok(Adoption::NotActive)`; `Leftover` is `Ok(Adoption::Leftover)`; an error is `Take`. `Taken` and `Owned` go on.
- AD4. `RunStore::run_state(run)`: an error is `Read`, `Ok(None)` is `NoRunState`.
- AD5. When the status of the state is finished (`success`, `failed`, `cancelled`), the engine writes that state again, unchanged, and answers `Ok(Adoption::Finished(status))`; the store removes the marker with that write (110 W4, W5). A refused write is `Write`. Nothing else is read, and the space of the run is not looked up: a finished run of a space that is no longer configured loses its marker as well.
- AD3. The space of the run is looked up in the `Spaces` of the engine. An unknown space is `UnknownSpace`.
- AD6. When the state holds a request of the kind `cancel`, the answer is `CancelRequested`.
- AD7. `RunStore::run_context(run)`: an error is `Read`, `Ok(None)` is `NoContext`. `RunStore::workflow_copy(context)`: an error is `Read`. The bytes are checked with `pero_workflow::check_bytes`; a failure is `Workflow`. The `Workflow` value of that check is the workflow of the run, as in 200 R3.
- AD8. `RunStore::step_states(run)`: an error is `Read`. The answer is `StepState` with the first key, in the order of the workflow file and then in the order of the keys, for which one of these holds: a step of the workflow has no state; a state has the status `running` and no open attempt; a state has an open attempt and another status than `running`. The states that are checked are those of the steps of the workflow and those whose key is an entry (`StepKey::Entry`). A state whose key is a step that the workflow does not have is not checked and takes no part in anything: it is not watched, also when it has an open attempt, it is never written, and it does not hold the run open. No daemon writes such a state, because the workflow of a run never changes. (An entry whose key names no command of today's lists is another matter: CT7.)
- AD9. The engine starts the run task with `tokio::task::spawn_local`, notes the run as driven, and answers `Ok(Adoption::Driven(started))`.
- AD10. Until `adopt` answers, the store was asked for `take_run`, for the reads of AD4, AD7 and AD8, each once, and, in AD5 alone, for one write. No gate, no provider, no launcher and no history was called, no working directory was looked up, and the workflow record was not read: `WorkflowStore::accepted_workflow` and `accepted_record` are called neither by `adopt` nor by the run task of an adopted run.
- AD11. After an answer `Err`, the run keeps its marker and is not in the list. When the store had answered `Taken`, the store owns the run from then on, and a later `adopt` of the same run starts again at AD1 and goes on through `Owned`.
- AD12. The source root of an adopted run is `RunContext::source_root` of the context that AD7 read; its variables and its parameters are those of that context; its workflow is the copy of the run (200 R11, 032). The apps roots, the secrets and the default notification commands are those of the daemon that adopts (200 W3, S2; 202 NL1).
- AD13. `adopt` may be called for a run that the store already owns and the engine does not hold: a run that was broken (200 Z1) in this daemon. It is taken up like any other.

### 5.2 The take-up

The run task of an adopted run does this first, in this order. Then it goes on as 200 O3 to O8, 201 WT1 to WT7 and 202 CL1 and CL2 say.

- TU1. **The run permit.** For a run with the status `queued` the task awaits `Gate::run` and then writes the status `running` (200 O1). For every other status it awaits `Gate::run_again` and writes nothing.
- TU2. **Needs attention again.** When the status is `running` and a step has the status `lost`, the engine writes the run state with the status `needs_attention` (200 L1). A step that is found `lost` stays `lost`, whatever its settings say: LS2 was decided by the write that recorded the loss.
- TU3. **Not run again.** For every step with the status `failed`, in the order of the workflow file: every step that needs it, directly or through other steps, and has the status `waiting` and no attempt becomes `not_run` with `not_run: { kind: step_failed, step }`, written in the order of the workflow file (200 N1). A step is written once: of two failed steps that it needs, it names the first in the order of the file.
- TU4. **Open attempts.** For every command with an open attempt, first the steps in the order of the workflow file, then the entries in the order of their keys, the engine asks `Gate::step_again(run, key, pool)`, with the pool of a step and no pool for an entry. The requests are made in that order and are pending side by side: one that waits holds back nothing else (200 O4). The engine watches an attempt (5.3) from the moment its permit is there, and not before. The permit is dropped after the write that records the end (200 A8).
- TU5. **Lost entries.** When the status is not `needs_attention`: every entry whose last attempt has the reason `lost` is settled as CT6 says.
- TU6. **Waits.** In a run that does not need attention, every step with the status `waiting_for_retry` gets its wait, `Clock::sleep_until(retry_at)`, in the order of the workflow file (201 WT1, section 6 of 201). A state without `retry_at` is due at once. In a run that needs attention nothing is done for such a step (201 HL1).
- TU7. **Ready steps.** In a run that does not need attention, the gate is asked for every step that is ready (200 O2, O3).
- TU8. A need is met when the needed step has the status `success` or `reused`; the run task counts the needs from the step states it starts with, for a started run and for an adopted one. 200 F1 reads a `reused` step as a `success`.
- TU9. A run with the status `needs_attention` is halted as 200 L2 says from the first moment of its run task: nothing of a step starts, and its attention close follows when nothing of it is watched any more (202 CL2, with 5.5).
- TU10. Nothing of TU1 to TU7 is written twice by one take-up, and a take-up that finds nothing to repair writes nothing. A daemon that dies during a take-up leaves a state of the tables of 200, 201 and 202, and the next take-up goes on from it.

### 5.3 The watch of an open attempt

- WA1. *A look* is one call of `RunStore::step_result(run, key, number)`. It *finds a result* when the answer is `Ok(Some(_))`, `Err(ReadStateError::Document { .. })` or `Err(ReadStateError::Misplaced { .. })`: each of the three says that the file is there, whether or not it reads. A look that finds a result ends the watch. Every other answer is a look *without a result*: `Ok(None)`, and `Err(ReadStateError::Storage(_))`, which says that the storage refused the read and nothing about a result (too many open files, an input or output error, a path that cannot be opened). The two variants of `ReadStateError` that are for the workflow copy are no answers of `step_result`; if one came, it would be a look without a result as well.
- WA2. After a look without a result, for an attempt with a `process`, the engine asks `StepLauncher::is_alive(process)` once. `Ok(false)` ends the watch: the wrapper is gone. `Ok(true)` means alive. An error means unknown.
- WA3. After a look that did not end the watch, the engine awaits one `Clock::sleep(WATCH_POLL)` and looks again. A watch has no other sleep.
- WA4. **The time rule (200 RC1).** A look is *blind* when it is without a result and the process could not be asked: the attempt has no `process`, or `is_alive` answered an error. From its first blind look on, the watch counts the waits of WA3 that have completed. A blind look at which that count has reached `waits_until_lost(timeout, grace)`, with the times of WA6, ends the watch: the time is up. So the first blind look never ends a watch by the time rule, and with the count at one less than that number the watch goes on. A look that finds the process alive neither ends the watch nor sets the count back. The engine measures that time in no other way: it creates no sleep for the sum and compares no two readings of the clock, so a clock that jumps forward by any length completes one wait and no more.
- WA5. When the times of WA6 give no timeout, nothing is counted: the first blind look ends the watch, *not known*.
- WA6. **The times.** For a step: `timeout` and `grace` of `Workflow::step_settings(step)` of the workflow of the run. For an entry the grace is `pero_contracts::workflow::DEFAULT_GRACE`, and the timeout is `workflow.hook_timeout(hook)` with the workflow of the run, the expression that the start of every entry uses (202 CE5), where `hook` is the command of the key: the command of the workflow copy for a command of the workflow, and for a default command of the space the one that the list of 202 NL1, read at that moment, has at the index of the key. There is no timeout when the settings of a step give none, when `hook_timeout` gives none, and when that list has no command at the index.
- WA7. When the watch has ended, the end sequence of 200 5.7 runs from E2: the result is read once more, and it decides. A usable result ends the attempt as 200 E3 says, with `log_stop` (200 T1) and, for a step, with the decision of 201 RT4, all in one write. No usable result is a lost attempt (200 E4): `ended_at` from the clock at that moment, `detail` `DETAIL_NO_RESULT` or `DETAIL_BAD_RESULT` with the line of the error. At this read 200 E4 holds unchanged: every error of `step_result`, a refusal of the storage included, is no usable result. What WA1 says of such a refusal is for the looks of the watch alone, which can go on for hours beside a wrapper that lives. An entry ends by 202 CE6 and CE7.
- WA8. So a result that the wrapper wrote between a look and the answer “gone” is found, and the attempt is not lost.
- WA9. In the place of 200 E7 for a watched attempt: its end is written when its result is there, which is the last thing a wrapper writes (200 E1), or when its wrapper is gone, or when its time is up.
- WA10. Watches that end by the same event are recorded in the order of TU4.
- WA11. A watched attempt counts as an attempt that runs (200 O8, L5; 201 WT7; 202 CL1, CL2). For it the run task holds the step permit, one sleep of the poll and one number; no thread, no handle of a process and no `StopFn`.
- WA12. The unknown answer of WA2 is logged at the level `warn`, once for an attempt, with `error_line` of the error. So is a look that the storage refused (WA1), once for an attempt as well.

### 5.4 A lost attempt of a step

These replace 200 L4. They hold for a started run and for an adopted one.

- LS1. **Certain.** A lost attempt is *certainly lost* unless one of these three holds:
  1. Its watch ended *not known* (WA5).
  2. Its watch ended because the time is up (WA4). The time rule infers the end of the wrapper from a count of waits; nothing is known about the wrapper, so such a loss is never certain (D8; A4).
  3. `StartedAttempt::wait` of this engine answered an error, and it is not so that the attempt has a `process` for which `StepLauncher::is_alive` answers `Ok(false)`. For this case the engine asks `is_alive` once, after 200 E2, and only when the other two conditions of LS2 hold. When the answer is `Ok(false)`, the engine calls `RunStore::step_result` once more, and that read decides in the place of the read of 200 E2, as 200 E3 and E4 say: a result that the wrapper wrote between the read and the question ends the attempt as every result does, and the attempt is not lost, as WA8 has it for a watch.

  So a loss is certain after a wait that answered `Ok`; after a wait that failed, when the system says that the wrapper is gone; and after a watch that ended because the wrapper is gone or because a look found a result (WA1; the result is the last thing a wrapper writes, 200 E1). A loss by the time rule, and a loss of an attempt of which nothing is known, is not certain.
- LS2. **The restart decision** is taken in the one write that records the end of a lost attempt of a step. The step is *restarted by the daemon* when all of these hold: `safe_to_restart` of `Workflow::step_settings(step)` is true; the loss is certain; and the attempt before the lost one, if the state has one, does not have the reason `lost`. That is `restart_after_loss(earlier, safe_to_restart, certain)`, which looks at the last element of `earlier` only.
- LS3. A step that is restarted is written with the status `waiting_for_retry` and `retry_at` equal to the `ended_at` of the lost attempt; the attempt has the reason `lost` and the detail of 200 E4. The run does not enter needs attention because of that attempt. Then 201 WT1 to WT6 hold as for every step that waits for its retry: the permit is dropped, the wait is `Clock::sleep_until(retry_at)`, the gate is asked once, and the start sequence runs with the next number, a new lookup of the working directory and new secrets.
- LS4. Every other lost attempt makes its step `lost` and the run `needs_attention`, as 200 L1 to L5 and 202 CL2 say.
- LS5. In a run that needs attention or is broken, the write of LS3 is the same document and no wait is started (201 HL2).
- LS6. `retries.attempts` is not read for LS2. 201 RT3 is unchanged: it counts every attempt of the state, a lost one included. So after a restart a failure is retried only while the number of attempts is below `attempts`.
- LS7. In the place of 201 RT5: the decision of the write that records an end uses the step state, the settings of the step and, for a lost attempt, whether the loss is certain.
- LS8. An entry is never restarted (202 CE7). For an entry LS1 is not asked: 202 CU1 to CU3 decide by the answer of the wait, unchanged.

### 5.5 A close that is taken up

In the run task of an adopted run these hold for every close of that task. A run that `start_run` started closes as 202 says, unchanged.

- CT1. An entry is *due* when it has no state in the run or its state has no attempt. An entry with an attempt is not started again. The first start of an entry that has a state writes no second `waiting` state (202 CE4), and its attempt has the number 1.
- CT2. The lists of the close are those of 202 CL3 and CL4, by the verdict or for needs attention. The close passes over the entries that are not due and runs the others in the order of 202 CL5.
- CT3. **A list that has fired.** The event that can fire is that of 202 NF3, and its list is that of 202 NL1. When that list is empty, nothing fires. When an entry of that list has a state in the run, the event has fired: the entries of the list that are due run, and the history is not read.
- CT4. **A finish close** in which no entry of that list has a state decides as 202 NF4 says, with the look-back.
- CT5. **An attention close** in which no entry of that list has a state decides as 202 NF4 says only when this run task brought the run to the close: it wrote the status `needs_attention` (TU2, LS4), or it recorded the end of an attempt of the run, or it started an entry of `on_failure`. Otherwise nothing fires and the history is not read: a run that was found at rest is not decided again.
- CT6. **A lost entry.** Before the run task finishes a run, every entry whose last attempt has the reason `lost` and was not recorded by this run task is *settled*. It is looked at as a watch looks, without the read of a result: with a `process`, `is_alive` is asked once at a look; `Ok(false)` settles the entry, `Ok(true)` does not, and an error makes the look blind; without a `process` every look is blind. After a look that did not settle it the engine awaits one `Clock::sleep(WATCH_POLL)` and looks again. The waits are counted from the first blind look as in WA4, and a blind look settles the entry when the count has reached `waits_until_lost(timeout, grace)` with the times of WA6, and at once when there is no timeout (WA5). Nothing is written: an attempt that was recorded as lost stays as it is (200 T3). Until it is settled it counts as an attempt that runs.
- CT7. A state of an entry whose key names no command of the lists of this close is left as it is. An open attempt of it is watched and ended like any other (TU4, WA5).
- CT8. 202 CU1 holds for an entry that this run task starts. An entry whose watch ended with no usable result is written `lost` and is then an entry like any other (202 CU3, CE7, CE8): the close goes on, and a finish close ends with the finished state. Its watch ended because its wrapper is gone or its time is up; for the entry of K5 it ended at once.

### 5.6 The runs that the engine holds

- RG1. The engine keeps one private list of runs. A run is in it from the moment `start_run` or `adopt` starts its run task, and during an `adopt` (AD1).
- RG2. A run whose run task ended with a finished status, with an error, or without an answer (200 Z5) leaves the list.
- RG3. A run whose run task ended with `Ok(NeedsAttention)` stays in the list as *resting*.
- RG4. A resting run keeps its run permit: the engine holds it until the engine is dropped. (208 and 204 take it from the list when they drive the run again.) A note for the developer: `Engine` has no bound on `G` where it is defined, and none is added (case 56), so the list holds the permit without its type, which `RunPermit: 'static` allows.
- RG5. `adopt` of a run that is in the list answers `Held` (AD1).
- RG6. `with_gate` and `with_history` are called before the engine starts or adopts a run: the engine they return holds no run. Their documentation says so, and why: an engine with an empty list would adopt a run that the first engine drives.

### 5.7 The gate

- GA1. An adopted run asks `Gate::run` when it was `queued`, and `Gate::run_again` otherwise, once, before anything else of its run task (TU1).
- GA2. `Gate::step_again` is asked once for every open attempt that the take-up finds, with the pool of the step (TU4). `Gate::step` is asked once for every attempt that the run task starts, a restart after a loss included (200 G2, 201 GT1).
- GA3. With `Unlimited`, and with every gate that does not override them, `run_again` is `run` and `step_again` is `step`.

### 5.8 The log of the daemon

- AL1. At the level `info` the engine logs one line when a run is adopted, with the status that it was found in, and one line for every restart of LS3.
- AL2. At the level `warn` it logs a lost attempt (200 I1), a liveness that is unknown and a look that the storage refused (WA12, each once for an attempt), and an attempt whose watch ended *not known*.
- AL3. 200 I2 holds for every line: no command text, no value of a variable, no `detail`.

### 5.9 Discipline of the code

- DC1. 200 Y3 holds: the engine touches the file system in two places only. A look reads through the store.
- DC2. In the place of 201 DS2: the engine awaits two kinds of sleep: `Clock::sleep_until(retry_at)` (201 WT1) and `Clock::sleep(WATCH_POLL)` (WA3, CT6). It calls `Clock::sleep` with no other length. It reads the clock for `started_at` and `ended_at` only, and compares no two readings.
- DC3. The engine asks about a process through `StepLauncher::is_alive` only. Outside `launch.rs` the crate does not name `wrapper_is_alive`. 200 Y1 and Y2 hold: nothing of this task sends a signal or calls a `StopFn`.
- DC4. In the place of 200 Y6: an engine that drives no run and holds no resting run has no task, no timer and no thread. A resting run costs one entry of the list: its address and its run permit. A run task without a watched attempt holds what 200, 201 and 202 say.
- DC5. `adopt` reads the history nowhere, and the run task of an adopted run reads it only in a close, as CT4 and CT5 say.

## 6. What a take-up leaves

The take-up adds no document and no kind of write. Every write of it is one that 200, 201 or 202 defines, at the place where the earlier daemon would have made it:

| The take-up finds | It writes | Then |
| --- | --- | --- |
| Run `queued` | Run `running`, after the permit | The run as 200 |
| Run `running`, a step `lost` | Run `needs_attention` | The attention close, in full |
| A step `failed`, steps `waiting` that need it | Those steps `not_run` | |
| An open attempt with a result | The end of the attempt, with the decision of 201 RT4 | What follows an end |
| An open attempt, no result, the wrapper alive | Nothing, until a look finds a result or the wrapper gone | |
| An open attempt, no result, the wrapper gone | The attempt lost: the step `waiting_for_retry` (LS3), or `lost` and the run `needs_attention` | |
| An open attempt, no result, a process that cannot be asked, the time up | The attempt lost: the step `lost` and the run `needs_attention`, also for a step that is safe to restart (LS1) | |
| A result that the storage refuses to read | Nothing: it is a look without a result (WA1) | The liveness and the time rule decide |
| A step `waiting_for_retry` | Nothing | The wait, then the next attempt |
| Every step ended, run `running` | The entries of the finish close that are due, then the finished state | |
| Run `needs_attention`, nothing open, no hook due | Nothing | The run rests |

A daemon that dies between two of these writes leaves a row of this table again (TU10).

## 7. Cancel: what binds 204

This task builds none of this. 200 C11 asks it to say how 200 C2 and C3 apply to what it adds.

- AC1 (C2). From the cancel request on, nothing of a take-up starts: the waits and the requests are dropped as 200 and 201 say. A step that waits for its retry after a loss (LS3) is a step that waits for its retry: 201 CN1 to CN3 hold for it.
- AC2 (C3). A watched attempt has no `StopFn`. It is asked to stop through `pero_wrapper::request_stop(process)` with the process of its state, once. An attempt without a process, and one whose process is unknown, cannot be asked: it ends by its own timeout at the latest.
- AC3. A cancel never drops a watch: the watch is how the end of the attempt is learnt. Its count of the time rule goes on.
- AC4 (C7, C8). The state `cancelled` is written only when no attempt of the run is watched and every lost entry is settled (CT6).
- AC5 (C10). 204 replaces AD6: a run that is found with a cancel request is adopted and cancelled.
- AC6. A run that rests in needs attention is in the list of the engine, with its run permit (RG3, RG4). 204 adds no list of its own (200 section 8, “204”); it drives such a run again with the take-up of this task.

## 8. What other tasks get

The four rules of 200 section 8 stay. This task uses rule 2 (three methods with a body) and rule 4 (no variant; one new enum).

One line for each row of the board. The lines of 204, 211 and 212 are the texts of design review 1 of this task (“For the board”), which the board carries since that review; the lines of 205, 206, 304 and 300 are those of iteration 1, which the review took as they stand, with its one addition for 304.

- **204:** 204 builds on the engine's list of held runs (203 RG1 to RG5) and on the take-up, and adds no list of its own; 203 AC1 to AC6 bind it; it replaces 203 AD6 (`AdoptError::CancelRequested`), so that a run found with a cancel request is adopted and cancelled (200 C10); an attempt that an adoption watches has no stop handle and is stopped through `pero_wrapper::request_stop` with the process of its state, and one without a known process ends only by its timeout; a step that waits for its restart after a loss is a step that waits for its retry (201 CN1 to CN3). It also says what a cancel does for a run that `adopt` refuses with an error (documents that cannot be taken up, a space that is not configured), so that such a run does not keep its marker for ever.
- **205:** a watched attempt ends through the end sequence of 200 5.7, so the check sits where 201 section 8 puts it also for a result that a later daemon found; how a check that brings the daemon down is kept from doing so at every start is 205's to say (201 design review 1, F1, point 4).
- **206:** nothing of this task concerns it; a command without a run has no marker, so no adoption finds one that a daemon left running, and 206 says what becomes of it.
- **211:** 211 overrides `Gate::run_again` and `Gate::step_again` to count what a restart found running, without making it wait; a run that rests in needs attention keeps its run permit until a resume or a cancel (203 RG4; a question for the person, 200 A18); a restart after a loss asks `Gate::step` like every retry. The order at a recovery is 211's to settle: every adopted run asks the gate as soon as its run task runs, in the order of the `adopt` calls, so a run found `queued` or a step that is ready can ask `run` or `step` before a run or an attempt that already runs has asked `run_again` or `step_again`; 211 says how its counts stay right, for example by admitting nothing through `run` and `step` until 212 has said that every marker was adopted.
- **212:** at the start of the daemon, after the engine is built and before the schedule starts a run, 212 calls `Engine::adopt` for every address of `RunStore::active_runs()` and reads no run folder itself; `Driven` needs nothing more, every other answer and every error is logged, and an error leaves the marker for the next start. 212 says what it does with a run whose adoption failed (no gate counts it, nothing watches its attempts and every view shows it as active until the next start; a run of a space that is not configured keeps its marker, 203 K8), and how it tells the gate of 211 that every marker was adopted. Nothing of 203 makes 212 wait for 204: before 204 no run state holds a cancel request.
- **304:** `run_rerun` waits for 207 and `run_resume` for 208; nothing of this task is a command, and `AdoptError` is never the answer of one. 304 depends on 207 for `run_rerun` and on 208 for `run_resume`, in the place of what it waited for from 203.
- **300:** nothing new is wired: `Engine::new` is unchanged, and `pero_wrapper::Launcher` answers `is_alive` through the body of the trait; the recovery of 212 runs before the API serves a command.

For the main session, beside the rows:

- **The unit bench of `pero-engine`** has no wait that gives up (10.4). It is the row `209-engine-unit-bench-bound`, which design review 1 worded: tests only, it depends on nothing and nothing waits for it, and it needs the person only if no form keeps the “Clock” rule of `CLAUDE.md` as it is.
- **The wall clock in the wrapper's timeout** (K3): the wrapper holds its timeout as a moment on the wall clock, so a clock that is set forward shortens the timeout of a step and one that is set back lengthens it. Closing it is a task of `pero-wrapper` and `pero-platform`, a timeout that does not follow the wall clock. Since iteration 2 this design does not rest on it: a loss by the time rule never starts a command (LS1). It is a limit for the person to weigh.
- **The group of the command** (K11): a wrapper that was killed can leave its command running, and the daemon then starts a safe step again beside it. Closing it is a task of the contracts and the wrapper (record the group of the command, and start again only when it is empty); this design does not ask for it. It is a question for the person (A19).
- **No contracts task is needed.**

## 9. Split

**Size of this task.** About 700 lines of product code (the take-up and `adopt` about 300, the watch and the time rule about 150, the closes that are taken up about 120, the loss decision, the list of runs, the errors and the two gate methods about 130), 300 of unit tests and 2 500 of acceptance tests. With rerun and resume it would be about 1 300 lines of product code over four concerns, and 204 and 212 would wait for all of it.

**The rows.** Design review 1 confirmed the split and worded the rows; the board carries them, and they stand here as that review has them. Each is one line.

- `207-engine-rerun-reuse`, crate `pero-engine`. Rerun from a step with reused steps: a new run of the current accepted version from an earlier run, with its interval, `run_attempt` + 1 and the trigger `rerun`; which steps are reused and get `reused_from`; the output of a reused step reachable under `PERO_INPUTS_DIR` of the new run (200 design review 1, finding 12; 110 and 113, notes for 203: nothing is copied, and the cleanup does not look at `reused_from`); which run can be the base and which parameter values and source root the new run gets (013, 032). Input: section 9 of the 203 specification, the notes for the designers of 207 and 208; 203 already reads `reused` as a need that is met (TU8) and does not check the output of a reused step at an adoption (K9). Depends on 203. 304 depends on it.
- `208-engine-resume`, crate `pero-engine`. Resume of a run that needs attention: the resume request in the run state; the lost steps started again as new attempts on the caller's responsibility, after `StepLauncher::is_alive` of the old process (a wrapper that still runs is a reason to refuse); the steps that wait for a retry or for a restart after a loss taken up (203 LS5, 201 HL1); the run taken from the engine's list of held runs with its run permit (203 RG3, RG4); the finish close of a resumed run, in which `on_failure` runs once more, so that an entry gets an attempt with a number above 1, the branch that 202 code review 1 (finding 4) found without a test; the notification of a resumed run (the reading “the state before is failing, without a look-back”, weighed against a later run that already recovered) and a resume that arrives while an attention close runs (202 design review 1, F7). Input: section 9 of the 203 specification. Depends on 203 and on 204, so that it can say what a resume does with a cancel request and builds on the way 204 drives a resting run again. 304 depends on it.

The critical path stays 203, 204, 212 and gets shorter: 207 is beside it, and 208 follows 204. 304 waits for 204, 207 and 208; 300 waits for 304. The unit bench is the row `209-engine-unit-bench-bound` (section 8).

**Notes for the designers of 207 and 208.** They are what this design found on the way, and they bind nobody.

- 207. The base has to be a finished run: a rerun of a run that still writes would point at outputs that can change. A rule that reuses only what lies before the chosen step and refuses everything else cannot redo two branches that failed side by side; the wider rule is “the chosen step, every step that needs it, and every step whose result the base does not have run again; the rest is reused”. `reused_from` should name the run whose folder holds the output, so a rerun of a rerun copies the member and does not chain. For the output, a symbolic link at `steps/<step>/output` of the new run to the output folder of the earlier run costs nothing and copies nothing; 113 PK3 removes such a link as a link; it is a third place where the engine touches the file system (200 Y3). The cleanup can remove the earlier run while the rerun works (113 D22, A10): a step that then finds no input fails by itself. TU8 of this task already reads `reused` as a need that is met.
- 208. The take-up of this task starts every step that is `waiting` with its needs met, with the number of attempts plus 1. So a resume can write each lost step back to `waiting`, with its attempts kept, and then the run state with the request and the status `running`: a daemon that dies between the two leaves a run that still needs attention and can be resumed again, and one that dies after them leaves a run that an adoption takes up without knowing of the resume. Comparing the time of the request with the end of an attempt does not work: both can be the same instant. For the finish close of a resumed run CT1 is too narrow: `on_failure` has attempts from the attention close and is due once more. For its notification, “the state before is failing, without a look-back” is exact as long as no later run of the workflow ended meanwhile, which answer (a) of 200 A18 gives with `max_runs: 1`; with answer (b), or with `max_runs` above 1, a later run may already have reported, and the resumed run then has to look at the runs after it. A resume that arrives during the attention close finds the run in the list as driven, not resting (RG1, RG3): it can be recorded and taken up when the close has ended. Before a lost step is started again, `is_alive` of its process: a wrapper that still runs is a reason to refuse. A step that was lost by the time rule, or without a `process` in its state, cannot be asked about: its `lost` record can be early (K3), its first command may still run, and 208 says on whose word it starts again.

## 10. How it is tested

### 10.1 Two targets

- `tests/acceptance/tests/engine_adopt/`: the engine in the test process, with the stand-ins of 200 9.3 and a `ManualClock`. A run “as an earlier daemon left it” is written into the data root by the test. It starts no process.
- `tests/acceptance/tests/engine_adopt_real/`: the engine in the test process and a real `pero wrapper`, started through the launcher of the harness sandbox. Three cases.

The frozen targets `engine_core`, `engine_core_real`, `engine_retries`, `engine_retries_real`, `engine_hooks` and `engine_hooks_real` stand as they are: **no frozen test changes, and there is no `frozen-change.diff`.** Why: no workflow of those targets has `safe_to_restart`, so every lost attempt of them gets LS4, which is 200 L1 to L5; no case of them adopts; the three new trait methods have bodies, so every stand-in compiles; no case compares the run permit of a run that needs attention (the comments “Nothing is compared about the run permit” in `engine_core/gate.rs` and `engine_retries/gate.rs`); and `is_alive` is never asked for them (LS1).

### 10.2 The harness of `engine_adopt`

- TA1. Every await of a test goes through `pero_acceptance::within`, directly or through a function of the frozen support file or of the kit of the target. No test uses the polling helper of the harness, and none sleeps.
- TA2. The module `support` is the frozen file `tests/acceptance/tests/engine_core/support.rs`, taken in unchanged with `#[path]`, as `engine_hooks` does. The kit of the target adds what it lacks, from its public items. The frozen file `tests/acceptance/tests/engine_hooks/kit.rs` may be taken in the same way, unchanged, for what it already has: the recording history, the earlier runs, the environment of an entry. No file of another target changes, and nothing in `tests/acceptance/src/`.
- TA3. **The seeding.** A run as an earlier daemon left it is created through a `FileStore` value of its own over `<ROOT>/data`, which is not the one of the fixture: `create_run`, then the writes of the case with `write_run_state` and `write_step_state`. That value is dropped before the engine is used, so the store of the fixture does not own the run and `take_run` answers `Taken`. No event of the fixture records the seeding. What no store writes is made as the frozen cases 79, 81 and 82 of `tests/acceptance/tests/state_runs/` make it, with the file `run.json` of the run folder: a finished run that still has its marker by replacing that file with the bytes of `StateFile::to_json` of the finished state; a marker that a creation left by removing it; a run state that does not read by replacing it with an empty file. A run without a context is made by removing `RunFiles::context_file`, and a context that does not read by replacing that file with an empty one. Two more names are taken from the frozen files of that target, which use them: a state of a step that does not read is the empty file `state.json` in `StepFiles::dir` of the step (`step_state.rs`), and a run without its workflow copy is made by removing `workflow.yaml` in `RunFiles::dir` (`reading.rs`, case 62).
- TA4. **A result on disk** is written as the wrapper would: the whole file under a temporary name in the attempt folder, then one rename to `AttemptFiles::result_file` of the attempt. The test creates the attempt folder when it is missing. **A result that the storage refuses to read** is an empty directory at `AttemptFiles::result_file`: the read of it answers `ReadStateError::Storage` on both systems and for root as well, as the frozen case 59 of `state_runs` holds for a folder in the place of a document. A test removes the directory with `std::fs::remove_dir` before it writes a result there.
- TA5. **The launcher of the kit** stands around the recording launcher of the fixture, as the one of `engine_hooks/kit.rs` does. It can end the wait of every key of every run, with or without an error of the wait; it gives a started attempt the process that the case names; and it answers `is_alive` from a script, by process: *alive*, *gone*, *unknown*, with a hook that the test can set to run at a question. A process that the script does not name is unknown. It counts the questions, by process. The error of an unknown answer is the one that `pero_wrapper::wrapper_is_alive` gives for a process with the id 0.
- TA5a. **The gate of the kit** stands around the recording gate of the fixture. `run` and `step` are passed on. `run_again` and `step_again` note the call in a list of the kit, as `again run` and `again K` with the pool, and then pass it on to `run` and `step` of the recording gate, so the events `ask run`, `ask K`, `grant` and `drop …` of the fixture are as in 200 and a case can hold a permit back by hand.
- TA6. **Seeing a sleep.** A test sees that the engine waits through `ManualClock::wait_for_pending(n)` under `within`, with the number of the case, and moves the time with `set` or `advance`. *One wait of the watch passes* is: the test waits for the pending sleeps of the case and then calls `advance(WATCH_POLL)`. The kit has one function that does this a given number of times, and a case on the time rule takes that number from `pero_engine::waits_until_lost`. Because a sleep of `ManualClock` fixes its deadline when it is created, one `advance` of any length completes one wait of a watch and no more. **After an `advance` the run task has not run yet**: the look that follows the wait is made only when the test awaits again. So *the engine has looked* is one more `wait_for_pending` with the same number, under `within`; it returns when the engine has made the look of that moment and waits again. A test makes sure that the engine has looked before it changes anything that a look reads (the script of a process, a result file, a directory in its place) and before it compares what was written or counted while a watch goes on. Where the look after a wait ends the watch, no sleep is pending after it, and the test awaits the event that the case expects, or `end()`, in the place of `wait_for_pending`.
- TA7. “Nothing follows” is: the test waits for the last event that the case expects, gives the runtime 32 turns with `Fixture::settle`, and compares the list of events.
- TA8. The history of an engine is the recording history of 202 TK6 where a case counts the queries, and the `FileStore` of the fixture otherwise.
- TA9. Every secret value is made up and holds `not-real`. No case depends on a permission that root ignores.
- TA10. No workflow of this target has a `check`, and no case resumes, reruns or cancels a run.

### 10.3 Real processes

- TA11. A wrapper is started only through `pero_acceptance::launcher(&sandbox)`, and its end is awaited only through `pero_acceptance::wait_wrapper`. No test sends a signal.
- TA12. Every command of a test step ends by itself within a bound that the command holds: a loop that waits for a file counts its turns and ends when the count is reached. A wrapper that is left under a stopped test clock does not end by its timeout, so no case relies on a timeout.
- TA13. The engine has a `ManualClock`; the wrapper has the clock file of the sandbox. A test waits for a file of a real process with the watchdog of the harness, and moves the clock of the engine only after that.

### 10.4 Unit tests, and the bench

The unit cases of this task call the two functions of 4.5 and the private parts that need no run task. **Every case of this task that waits for an event is an acceptance case**, where `within` ends a failing test: the bench of the unit tests (`crates/pero-engine/src/tests/support.rs`, `Events::seen_times`) waits without a bound, so a regression makes a test of it wait for ever (202 code review 1, finding 5). This task adds no unit test that can only hang.

What the bench needs is a wait that gives up. It needs real time for that, because the working directory is looked up on a blocking thread, and `CLAUDE.md` (“Clock”) allows real time in three places only. So it is no part of this task: it is the row `209-engine-unit-bench-bound` of the board, which gives every waiting unit case of `pero-engine` a bound that only ends a failing test, first in a form that keeps that rule as it is (design review 1, ruling 9).

The two branches that 202 code review 1 found without a test: the start of an entry that already has a state is reached by CT1 and held by the cases 26, 31 and 33 of `test-cases.md`; an attempt of an entry with a number above 1 cannot be reached by this task either (CT1) and passes to 208.

## 11. Files and dependencies

The task owns `crates/pero-engine`. It may touch:

- `crates/pero-engine/src/`: `engine.rs`, `run.rs`, `run/close.rs`, `launch.rs`, `gate.rs`, `error.rs`, `lib.rs`, `attempt.rs`, `retry.rs`, `pending.rs`, new modules for the adoption and the watch, and `tests/`.
- `tests/acceptance/tests/engine_adopt/` and `tests/acceptance/tests/engine_adopt_real/` (the acceptance test author), with their two entries in `tests/acceptance/Cargo.toml` if the crate lists its targets.
- `tasks/203-engine-rerun-attention/` and the section of this task in `docs/open-questions.md`.

No new dependency. `pero-engine` already depends on `pero-wrapper`, `pero-state`, `pero-config`, `pero-workflow` and `pero-contracts`. Nothing is needed in another crate.

## 12. The statements of 200, 201 and 202 that this task changes

| Statement | As it is | With this task |
| --- | --- | --- |
| 200 L4 | The engine does not read `safe_to_restart` | LS1 to LS7 |
| 200 E4, L1 | A lost attempt makes its step `lost` and the run `needs_attention` | Unless the daemon restarts the step (LS3) |
| 200 E1 | Before 203 starts such a step again, `wrapper_is_alive` decides | LS1, through `StepLauncher::is_alive` |
| 200 E2 | The result is read once | After a wait that failed and the answer “gone” it is read once more, and that read decides (LS1) |
| 200 E4 | Every error of `step_result` is no usable result | Unchanged at the read of the end sequence; at a look of a watch a refusal of the storage is a look without a result (WA1, WA7) |
| 200 E7 | An attempt is written as ended only after its wrapper process has ended | For a watched attempt WA9 |
| 200 O2, F1 | A need is met by `success` | And by `reused` (TU8) |
| 200 G4 | The run permit is dropped when the run task ends | Not for a run that rests in needs attention (RG4) |
| 200 Y6, 202 CD3 | An engine that drives no run holds nothing | DC4 |
| 201 RT5 | The decision uses the step state and the settings | And the certainty of a loss (LS7) |
| 201 RT1, RT9 | No decision is taken for a lost attempt: it makes the step `lost` at any number | The decision of LS2 is taken in that write; the step is `lost` unless LS2 holds |
| 201 DS2, WT9; 202 CD2 | One kind of sleep, and never `Clock::sleep` | DC2: also `Clock::sleep(WATCH_POLL)`, for what a take-up watches or settles |
| 200 RC1 | The three times “have passed, one after the other, on the clock of the daemon” | Counted in waits of `WATCH_POLL`, with `LOST_ROOM` added (WA4, D6) |
| 202 CE3, CE4 | An entry gets its first state at its start | An entry that has a state and no attempt starts without a second one (CT1) |
| 202 NF4, NF5 | The look-back once per close | CT3 to CT5 in a close that is taken up |

For a workflow without `safe_to_restart` in a run that `start_run` started, nothing of this table shows except the run permit of a run that needs attention, which no frozen case compares.

## 13. Answers to the notes of the row

- **The engine's side of adoption after a restart.** 5.1 and 5.2.
- **The rule for an open attempt without process and result; one sleep for the sum, “at least”, with room for `GROUP_POLL`.** WA4, `lost_after`, `waits_until_lost`, D6. “At least” holds, and the room is `LOST_ROOM`, five seconds, which covers `GROUP_POLL` and the write of the result. The count starts at the take-up, which is later than the start of the daemon. **The one point where this design does not follow the words of the row:** the time is not one sleep for the sum but a count of the waits of the watch, because with the clock of `pero-platform` as it is merged one sleep for the sum is a deadline on the wall clock and a clock that is set forward ends it early (D6). The aim of the finding, that a clock step or a suspend does not end the wait early, is kept, and case 24 of `test-cases.md` holds it. Design review 1 of this task ruled that the departure stands (ruling 2). K3 records the clock that is set back; since iteration 2 a loss by this rule never leads to a restart by the daemon (LS1), so what K3 leaves is a `lost` record that can be early.
- **Whether a run that needs attention holds its workflow's place.** RG4 builds answer (a) of 200 A18; it stays a question for the person. With answer (b), RG4 becomes “the permit is dropped when the run task ends”, TU1 asks nothing for a run that is found at rest, and nothing else changes.
- **`wrapper_is_alive` before it restarts a lost attempt after a failed wait.** LS1, with one more read of the result after the answer “gone”.
- **A reused step's output through `PERO_INPUTS_DIR`.** 207 (section 9).
- **Reads the source root from the run's document.** AD12, AD10.
- **201: a step found `waiting_for_retry`; an open attempt whose result is found later; whether `retries.attempts` bounds a restart; a check after a restart.** TU6; WA7; LS6 and D8; section 8, “205”.
- **202 F4.** CT1. **F5.** WA6, WA5, D14, K5. **F6.** CT3 to CT5, K4. **F7.** What a resume does is 208's and what a cancel does is 204's; both find the run in the list as driven while a close runs (RG1, RG3). The reading for a resumed run is weighed in the notes for 208.
- **202 code review 1.** The two branches: 10.4. An entry `waiting` without an attempt: CT1. Recovery after a death in a close: 5.5. `wrapper_is_alive` after CU1: CT6. Finding 5: 10.4.

## 14. Known limits

- K1. An attempt that is lost while its wrapper may live is never restarted by the daemon, also for a step that is safe to restart: the run needs attention. That is a wait that failed with no answer “gone”, and every loss by the time rule (LS1). What it costs: an attempt is blind only when a daemon died between the two `running` writes of a start (200 A5, A6), when the platform could not name the process, or when the liveness call fails, and such a step then needs a person once.
- K2. A step that is safe to restart is restarted once in a row. Two restarts of the machine during one step lead to needs attention.
- K3. **The time rule can record a loss too early.** A loss by the time rule is inferred from a count of waits, and the inference can be wrong in the ways below. What it then costs is bounded by LS1: the attempt is recorded as `lost` and the run needs attention while the first command may still run; the daemon starts no second command, also not for a step that is safe to restart; and a result that the wrapper writes later is not read (200 T3). The wrapper holds its timeout as a moment on the wall clock (`crates/pero-wrapper/src/sequence.rs`, `Limits::deadline`), and a sleep of `SystemClock` is a deadline on the wall clock as well. With the count of WA4:
  - A clock that is set forward, and a machine that was suspended: the wrapper ends its command earlier, and the count of the engine loses at most the one wait that was pending, two seconds for each jump. `LOST_ROOM` is five seconds: one second for `GROUP_POLL`, two for one jump, the rest for the write of the result. The rule stays a lower bound for one jump, and a second jump within one watch eats into the room.
  - A clock that is set back while the engine watches: the timeout of the wrapper moves later by the step, and the one wait of the watch that is pending lasts longer by the same step. The rule stays a lower bound, unless the step falls into the moment of a look, between two waits, when no sleep of the watch is pending: the engine does not see such a step, as in the next case.
  - A clock that was set back between the start of the attempt and the first blind look, for example while no daemon ran: the timeout of the wrapper is later by the step, and the engine does not know it. The `lost` record can then be early by that step.
  - A wrapper that was seen alive at one look and cannot be asked at the next: WA4 does not set the count back after a look that found the process alive, so the attempt is lost at the first blind look at which the count has passed, which can be two seconds after the wrapper was seen alive (case 25, third row).
  - A wrapper that is itself held, by a stop signal or by a debugger, does not end by its timeout at all. With a process that can be asked it is watched for as long as it lives; with one that cannot, it is recorded as lost when the count has passed.

  None of this is closed here. A wrapper that measures its timeout without the wall clock would close the two cases of the clock that is set back; it is a task of `pero-wrapper` and `pero-platform` (section 8, “For the main session”). No test moves a system clock (U6), which is one more reason why a loss by this rule starts nothing.
- K4. A notification can be lost when a daemon dies between the moment an attention close could decide and the first state of a notification entry, in a run with no `on_failure` entry that was still to run: the next daemon finds the run at rest and does not decide again (CT5). The window is the look-back and the wait for the permit of the first notification entry, whose first state is written only after that permit (202 CE2, CE4). With `Unlimited` that request completes at once; under a gate that counts (211; the concept's global limit on concurrent steps) the window lasts as long as the command waits for a place.
- K5. For a default command of the space whose key names no command of today's list, an open attempt without a process and without a result is lost at once (WA5). Its wrapper, if it has one, can then outlive the finished state for at most its own timeout and grace, and writes only its result and its log. The same holds when the timeout of the command was changed between the two daemons.
- K6. Until 208 nothing drives a run that rests in needs attention, and until 204 nothing cancels it. With answer (a) of 200 A18 its workflow starts no further run under a gate that counts.
- K7. An adopted attempt is seen to end up to `WATCH_POLL` after its wrapper wrote the result.
- K8. A run whose space is no longer configured is not adopted (`UnknownSpace`) and keeps its marker until the space is configured again and the daemon starts again; only a run that is found finished loses its marker all the same (AD5). Until then no gate counts such a run, nothing watches or stops its attempts, and no command reaches it, because the space is unknown to the API. 212 logs it at every start, and 204 says what a cancel does for a run that `adopt` refuses (section 8).
- K9. `adopt` does not check a `reused` step's output; 207 says what reaches it.
- K10. A step and a command of the workflow always have a timeout: the workflow copy passed the check of AD7, and such a workflow gives one to each (101 W5; 200 A2; 202 CE5). So WA5 is reached only by the entry of K5. For anything else it is a guard, as `StepStartError::NoTimeout` is in 200: no count runs without a bound, whatever workflow value the engine is handed. Where WA5 is reached, the loss is not certain, so nothing is restarted by the daemon.
- K11. **A wrapper that is gone is not a command that is gone.** “The wrapper is gone” is the condition of the concept (“No file and the process is dead”) and the one this design uses. The command runs in a process group of its own, and a wrapper that dies without ending it (a kill signal, memory pressure) leaves the group running. The daemon then sees a certain loss and starts a step that is safe to restart again, beside the first command. The group of the command is recorded nowhere, so this task cannot see it; closing it is a task of the contracts and the wrapper (record the group, and start again only when it is empty). It is a question for the person (A19).
- K12. A storage that refuses the read of a result for as long as a watch lasts (WA1) keeps an attempt open whose wrapper has ended and written: with a process that can be asked, the answer “gone” ends the watch, and the read of WA7 then decides as 200 E4 says, so the attempt is lost although it ended; with a process that cannot be asked, the time rule ends it the same way.

## 15. Assumptions

Each is also in `docs/open-questions.md` under `## 203-engine-rerun-attention`. **For the person** marks those that change what a user sees.

- A1. The split into 203, 207 and 208 (D1).
- A2. **For the person.** A run that needs attention keeps the place of its workflow: the engine holds its run permit while it rests (RG4; 200 A18, answer (a)).
- A3. **For the person.** The daemon restarts a lost step that is safe to restart once in a row; a second loss in a row needs attention (D8, K2).
- A4. **For the person.** The daemon restarts only after a loss that is certain: the wrapper was seen to end, the system says that its process is gone, or its result is there and does not read. After a wait that failed without the answer “gone”, and after every loss by the time rule, the run needs attention, also for a step that is safe to restart (LS1, K1). The default for the time rule was turned by design review 1 (F1): the rule infers the end of the wrapper from a count, K3 lists the ways in which the inference can be wrong, and no test can show it to be safe. The other answer, “a loss by the time rule counts as certain”, takes the second clause out of LS1 and turns the third form of case 22 and the last form of case 25 back into a restart (`a waiting_for_retry` with `retry_at` equal to the end of the lost attempt); each early `lost` record of K3 is then a second command beside the first. It is reasonable only together with a wrapper whose timeout does not follow the wall clock.
- A5. **For the person.** The restart is at once, with no delay, and `retries.attempts` does not bound it; a lost attempt counts as an attempt for the retries after it (LS3, LS6).
- A6. **For the person.** A run that is found at rest in needs attention is not decided again, so a notification can be lost in the window of K4 (CT5), which under a limit on concurrent steps is as long as the first notification command waits for a place.
- A7. A restarted step is written `waiting_for_retry` with `retry_at` equal to the end of the lost attempt (D7).
- A8. The liveness of a wrapper is asked through `StepLauncher::is_alive` (D5).
- A9. `WATCH_POLL` is two seconds: the concept says “every one or two seconds”, and two is the lighter one.
- A10. The time rule is measured by counting the waits of the watch, not by one sleep for the sum as the row words it (D6, K3); `LOST_ROOM` is five seconds. Design review 1 ruled that the departure stands (ruling 2).
- A11. The time of the time rule for an entry, and an attempt with no time known (D14, K5, K10).
- A12. The gate is told of what a restart found running through `run_again` and `step_again` (D11).
- A13. `adopt` writes nothing but the one state of a run that it finds finished, and returns before the run task has worked; its answers and errors (5.1).
- A14. A run with a cancel request is not adopted until 204 (D15).
- A15. A lost entry is settled before a run is finished (CT6).
- A16. `reused` counts as a need that is met (D16).
- A17. **For the person.** A run whose space is not configured is not adopted and keeps its marker: no command reaches it, nothing stops its steps, and the daemon logs it at every start until the space is configured again; a run that is found finished loses its marker all the same (AD5, K8).
- A19. **For the person.** `safe_to_restart` is read as the concept words it: the daemon starts the step again when the wrapper is gone. A wrapper that was killed can leave its command running, and the two then run side by side (K11). An answer could ask for a task in the contracts and the wrapper, or define the field as “safe also beside a first command that may still run”. (The number A18 is left out, so that it is not mistaken for the open question A18 of 200.)
- A20. A look of a watch that the storage refuses is a look without a result: the liveness and the time rule decide, and only a file that is there ends a watch as a result (WA1; design review 1, F2).

## 16. Verified and not verified

Verified by reading the code of main `1b86457`:

- A second `FileStore` value over one data root owns nothing, and `take_run` answers `Taken` for a run with a marker and a run state (`crates/pero-state/src/file.rs`, `take`; 110 T1 to T3).
- `RunStore::step_states` lists the states of entries as well: the folder name of an entry parses as a `StepKey` (`layout::step_of_folder_name`), and the frozen case 28 of `engine_hooks` reads one through it.
- `ManualClock::sleep` fixes its deadline at the call, a sleep whose deadline is reached does not count as pending, and `wait_for_pending` and `pending_sleeps` are public (`crates/pero-contracts/src/clock.rs`).
- The set of futures of a run task hands over what is ready together in the order in which it was added (`crates/pero-engine/src/pending.rs`), which WA10 rests on.
- No frozen case of the six engine targets awaits or compares the drop of the run permit of a run that needs attention, and none has `safe_to_restart`.
- `pero_wrapper::wrapper_is_alive` answers an error for a process id 0, which gives a stand-in a `ProcessRefError` value.
- A sleep of `pero_platform::SystemClock` completes at the first poll at which the wall clock has reached its deadline, and sets its timer for the time that is left, at most 30 seconds (`crates/pero-platform/src/clock.rs`, `WaitUntil`, `MAX_TIMER_WAIT`); `Clock::sleep(d)` is `sleep_until(now + d)`. The wrapper holds its timeout as a `Timestamp` and compares it with `now` (`crates/pero-wrapper/src/sequence.rs`). D6 and K3 rest on both.
- `StepSettings::timeout` and `Workflow::hook_timeout` are `Option`s in the contracts (`crates/pero-contracts/src/workflow/definition.rs`); that a checked workflow always gives `Some` is taken from 200 A2 and 202 CE5, which cite 101 W5 and 131 K6, and was not read in the code of `pero-workflow`.
- Read for iteration 2: `RunStore::step_result` of the file store answers `Ok(None)` only when nothing is at the path; bytes that do not read are `ReadStateError::Document`, a whole document of another place is `Misplaced`, and every other failure of the read is `Storage` (`crates/pero-state/src/file.rs`, `read_document`; `file/io.rs`, `read`; `error.rs`). The frozen case 59 of `state_runs` holds that a folder in the place of a document is a failure of the storage; the frozen files `step_state.rs` and `reading.rs` of that target name `state.json` and `workflow.yaml`. `Workflow::hook_timeout` is the command's own timeout, then `defaults.timeout` (`crates/pero-contracts/src/workflow/definition.rs`).

Verified by the design reviewer (design review 1, ruling 5), not by the designer: the three trait methods with a body, word for word as 4.2 and 4.3 have them, compile under the lints of the workspace against the stand-ins of the unit bench and of the six frozen targets, on macOS. That closes U2 and U3 of iteration 1.

Not verified:

- U1. Nothing was built and nothing was run by the designer, in either iteration: no prototype, no test, nothing on Linux.
- U2 and U3 are closed by the probe of the reviewer, above. It ran on macOS only; the methods touch no code that differs by system.
- U4. The three real cases: that `wait_wrapper` and a wrapper started outside an engine can be combined with a seeded run as the cases say was read from `tests/acceptance/src/wrapper.rs`, not run.
- U5. The sizes of section 9 are estimates.
- U6. K3 is reasoned from the code of the two clocks and of the wrapper. No test moves a system clock, and none can: the statements about a clock that is set forward or back with the real clock are not verified by a run, here or in the test cases. Case 24 holds the same property on `ManualClock` only.
- U7. The new cases of iteration 2 (69 to 75 of `test-cases.md`) and the rows that iteration 2 reworded were worked by hand against the statements, as the others were; none ran.
