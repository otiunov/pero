# 204-engine-cancel: specification

Design iteration 2, after `design-review-1.md`; `notes.md` says how each finding was answered. Crate: `pero-engine`. The test cases are in `test-cases.md`, the open questions in `docs/open-questions.md` under `## 204-engine-cancel`. The task branch holds main at 1133b0d, with 205.

Words used below. A *command* of a run is a step or an entry of a hook or notification list (202). An attempt is *open* when it has no `ended_at`. A step is *closed* when its status is `success`, `failed`, `not_run`, `reused` or `lost`. *The request* is a `RunRequest` of the kind `cancel` in `RunState::requests`. *The list* is the engine's list of held runs (203 RG1).

## 1. Scope

The row of the board: the cancel of a run in `pero-engine`: what it does to running, waiting and not yet started steps, the states it writes, and what it leaves to the wrapper (termination signal, grace, the group).

In scope:

- One method, `Engine::cancel`, with its answer and its error type, for a run that this engine drives, for one that rests in needs attention, and for one that no run task drives.
- The request in the run state: who writes it, that no later write loses it, and that it survives a restart of the daemon.
- What a run task does once its run has the request: the stops, the marks, the ends of attempts, what holds the run open, the close, the last write.
- Hooks and notifications at a cancel (202 HC1 to HC6, F3).
- A cancel while a result check is under way (205 CC1 to CC6): 205 is on main, so this is behaviour of this task, with cases of its own (5.15).
- The replacement of 203 AD6: a run that is found with the request at a start of the daemon is adopted and cancelled.
- A run whose documents cannot be taken up, and a run of a space that is not configured.
- The way a run that rests is taken back out of the list with its run permit (203 RG4), which 208 uses as well.

Out of scope:

- The API command `run_cancel`, the check of the caller's level and the audit: 304. The engine writes no audit event (200 section 8, “304”).
- The termination signal, the grace and the kill of the process group: `pero-wrapper` (120, 122). The engine sends no signal.
- Resume (208), rerun (207), the gate that counts (211), the recovery at the start of the daemon (212), the result check itself and its process (205, 213, 214), the notification without a run (206).
- Nothing of the second or third wave.

## 2. What is merged and what this design rests on

Main at 1133b0d holds 200 to 203 and 205, and the task branch was updated from it before this iteration. What the design uses of it:

- `Engine<S, P, L, G = Unlimited, H = NoHistory, C = NoChecker>` with the members `store`, `spaces`, `secrets`, `launcher`, `gate`, `history`, `checker`, `clock`, `settings` and `held`; `with_gate`, `with_history` and `with_checker`; the run task in `run.rs` and `run/close.rs`; `adopt` in `adopt.rs`, in an `impl` block with all six parameters; the watch and the settle in `watch.rs`.
- The end sequence of an attempt awaits the result check in place, under `CHECK_TIME_LIMIT` on the clock of the engine, between the read of the result and the one write of the end (205 CK3, CK6, CK8). From that read to that write the run task does nothing else for the run.
- The merged run task never takes `StartedAttempt::stopper()`: no stop is requested anywhere.
- `held.rs` notes a run as held or resting; it cannot hand a resting run and its permit back, and it keeps the permit as `Box<dyn Any>`. A resting run keeps its entry and its permit until the engine is dropped (203 RG4; 203 code review 1).
- `pero_wrapper::Stopper::request_stop()` and `pero_wrapper::request_stop(&ProcessRef)` are synchronous, answer `Result<StopRequest, StopError>`, may be repeated and are never a kill. The second looks at the process first (the same id with the same start) and sends nothing when it is gone; it refuses the process 1 and the calling process.
- The wrapper, asked to stop, sends the termination signal to the group of the command, waits the grace on its own clock, kills the group, and writes a result with `stop: requested` (120, 122). A wrapper that the termination signal ended without a result after a stop request started no command (120 section 10).
- The API contract of `run_cancel` (013, 159): `RunCancelRequest { space, workflow, run_id }`, the answer `RunResponse { run: RunSummary }`, `not_found` for a run that is not known, `conflict` for a finished run, success without a new record for a run that already has the request.

205 is on main: its section 8 binds this design with CC1 to CC4 and proposes CC5 and CC6, and 5.15 holds what this task makes of them. 206 is not on main; section 8 says what 204 and 206 ask of each other, which is nothing.

## 3. Decisions

| # | Decision | Follows from |
| --- | --- | --- |
| D1 | **One method, `Engine::cancel`. It records the request and answers; the run task does the rest.** The answer comes when the request is in the run state on disk, not when the run has ended. | 200 C1, C9; 013 and 159 (the command answers with the run as it is now) |
| D2 | **`cancel` writes the request itself, into the one run state that the engine holds for the run**, which the run task and `cancel` share. The engine has one write of the run state of a run under way at a time, and each writes the state of its moment, so no later write loses the request. This orders the daemon's own writes in memory; it is no lock on a file. | 200 C9 (“204 keeps the request from being overwritten”); `CLAUDE.md`, “Every state file has exactly one writer: the daemon writes run state and step state” |
| D3 | **Only the run task acts on the request, at its next turn.** A sequence that is under way (a start sequence, an end sequence) is not interrupted; the stops go out when it has ended. | 200 C9, K7; 200 design review 1, finding 13; 205 CC1, CC4 |
| D4 | **Every stop goes through the wrapper.** An attempt that this run task started is stopped through its `StopFn`; an attempt that is watched, or was recorded as lost, through the process of its state, by a method of the launcher seam whose body is `pero_wrapper::request_stop`. The engine sends no signal, sets no timer and never asks for a kill. | `CLAUDE.md`, “Stopping sends a termination signal, waits 1 minute by default, then kills the whole group”; 200 C3; 203 AC2; 203 design review 2 |
| D5 | **201 CN3, CN4 and CN6 are confirmed.** A step that waits for its retry, or for its restart after a loss, becomes `failed`; an attempt that ends after the request is never written as waiting. | 201 section 7; 203 AC1 |
| D6 | **200 C5:** an attempt whose wrapper the termination signal ended without a result, after this engine asked it to stop, is `stopped`, and its step `failed`. Assumption A5. | 200 C5; 120 section 10 |
| D7 | **From the request on, the one reason that the engine writes for a step that did not run is `cancelled`.** A step that fails after the request marks nothing `step_failed`. Assumption A6. | 200 C6 |
| D8 | **A run with the request never comes to need attention and restarts nothing.** A lost step stays `lost`. What was recorded as lost while its wrapper may live is asked to stop and is settled before `cancelled` is written. | 200 C7, C8; 203 AC4; 203 design review 2 (K1, K3) |
| D9 | **`always` runs for a cancelled run**, told `PERO_RUN_STATUS=cancelled`, before the write of `cancelled`. `on_success`, `on_failure` and the notifications do not run (202 HC4 confirmed). A cancel during a finish close ends the run as `cancelled` (202 HC6 confirmed). Assumption A1, a question for the person. | Concept, “Hooks and notifications are separate. The on_success, on_failure and always hooks run every time, with no silencing; they are for work on data”; `CLAUDE.md`, “Hooks run every time”; 202 HC1 to HC6 |
| D10 | **A cancelled run says nothing** (202 NF2 unchanged), also when it notified `failed` before. Assumption A2, a question for the person. | 202 NF2, design review 1 of 202, F3 |
| D11 | **A run that rests is taken back out of the list with its run permit** and gets a run task that cancels it. No second list. | 203 RG3, RG4, AC6 |
| D12 | **A run that no run task drives is taken by `cancel` itself.** When its workflow copy or its step states cannot be taken up, the run is *given up*: the request is recorded, the processes that its step states name are asked to stop, and the run state is written `cancelled` at once. Assumption A3, a question for the person. | The row (“so that such a run does not keep its marker for ever”); 203 K8 |
| D13 | **203 AD6 is replaced:** `adopt` adopts a run that has the request, also when its space is not configured, and its run task cancels it from its first turn. | 200 C10; 203 AC5 |
| D14 | **205 CC5 and CC6 are confirmed:** a check that is under way is not dropped, and an attempt whose check failed after the request is `failed`, not waiting (it is D5 for a check). The request is read after the await of the check. | 205 section 8 (CC1 to CC6); 5.15 |
| D15 | **No member is added to `Engine`, no bound gets wider, one trait method with a body is added.** `cancel` is in an `impl` block with all six type parameters of `Engine`, so the engine of the daemon, which has a checker, has it. The features `sync` and `macros` of `tokio` are turned on for the product code; 200 section 10 lists both. | 200 section 8, the four rules; 200 design review 1, finding 5; design review 1 of this task, F1 and F13 |
| D16 | **The task is not split, and it proposes no follow-up row:** the cases of a cancel with a check are its own (section 12). | `CLAUDE.md`, “A task fits one pull request”; design review 1, F1 |
| D17 | **An entry of `always` is asked to stop only by the run task that started it, and only when it was running at the request.** A run task that takes a run up with the request watches an open `always` entry to its end and settles a lost one, and asks neither to stop. So a restart of the daemon does not stop the cleanup of a cancelled run; the price is in HK11. | `CLAUDE.md`, “Steps survive a daemon restart” and “Hooks run every time”; design review 1, F2 |
| D18 | **A start sequence of an entry is ended at the request as that of a step is:** after its lookups and before its open attempt. The entry then keeps its first state, `waiting` with no attempt, which is the state that a restart leaves as well. No command of a hook starts after the look. | 200 A5; 203 CT1; design review 1, F10 |

## 4. Interface

Everything of 200 to 203 and of 205 stays but what 4.6 names. `Engine::new`, `with_gate`, `with_history` and `with_checker` keep their signatures, and `Engine` keeps its six type parameters and its members.

### 4.1 Types of other crates that appear

`pero_contracts::api::{RunRef, RunSummary}`; `pero_contracts::state::{Actor, ProcessRef, RunRequest, RunRequestKind, RunStatus}`; `pero_state::{ReadStateError, StorageError, WriteStateError}`; `pero_wrapper::{StopError, StopRequest}`.

### 4.2 The launcher seam

`StepLauncher` gets one method with a body. Nothing else of `launch.rs` changes, and the implementation for `pero_wrapper::Launcher` does not override it.

```rust
pub trait StepLauncher {
    type Started: StartedAttempt;

    async fn start(&self, launch: StepLaunch) -> Result<Self::Started, StartError>;

    fn is_alive(&self, process: &ProcessRef) -> Result<bool, ProcessRefError> {
        pero_wrapper::wrapper_is_alive(process)
    }

    /// Asks the wrapper process that a step state names to stop its command, when that
    /// process still runs. It does not wait for the command to end, and it is never a kill.
    fn request_stop(&self, process: &ProcessRef) -> Result<StopRequest, StopError> {
        pero_wrapper::request_stop(process)
    }
}
```

`StartedAttempt`, `StopFn`, `StepLaunch` and `Gate` are unchanged. The documentation line of `StopFn` (“Nothing in this task calls it”) is corrected.

### 4.3 The engine

In a new `impl` block, with exactly the parameters and the bounds of the block of `adopt` on main: all six type parameters of `Engine`, none left at its default. A block that left `C` out would compile and give `cancel` only to an engine with `NoChecker`, and the engine of the daemon has a checker.

```rust
impl<S, P, L, G, H, C> Engine<S, P, L, G, H, C>
where
    S: RunStore + WorkflowStore + 'static,
    P: SecretProvider + 'static,
    L: StepLauncher + 'static,
    G: Gate + 'static,
    H: HistoryStore + 'static,
    C: ResultChecker + 'static,
{
    /// Records the cancel request of a run and sees to it that the run is cancelled. Must be
    /// called on the local runtime. It answers when the request is recorded, and waits for
    /// no step, no hook and not for the end of the run.
    pub async fn cancel(&self, run: &RunRef, by: Actor) -> Result<Cancel, CancelError>;
}

/// What `Engine::cancel` did.
#[derive(Debug)]
pub enum Cancel {
    /// A run task of this engine drives the run. The request is in the run state, and the
    /// run task acts on it.
    Requested(RunSummary),
    /// No run task drove the run: it rested in needs attention, or the engine did not hold
    /// it. The request is in the run state, and the run has a run task that cancels it.
    Driven(StartedRun),
    /// The documents of the run could not be taken up. The run state was written as
    /// cancelled, and nothing drives the run.
    GivenUp(RunSummary),
}

impl Cancel {
    /// The run as it is after the command.
    pub fn summary(&self) -> &RunSummary;
}
```

`Cancel` and `CancelError` are exported from the crate root. `StartedRun` is the type of 200: `summary()`, `run_ref()` and `end()`; dropping it leaves the run task running.

### 4.4 Errors

`RunError`, `StartRunError` and `StepStartError` are unchanged. One new enum, in `error.rs`, with every cause boxed:

```rust
/// Why a run was not cancelled.
#[derive(Debug, thiserror::Error)]
pub enum CancelError {
    /// The store has no such run.
    #[error("the run {} is not known", .run.run_id)]
    NotFound { run: RunRef },
    /// The run is finished.
    #[error("the run {} is finished as {status} and cannot be cancelled", .run.run_id)]
    Finished { run: RunRef, status: RunStatus },
    /// The run has a state that is not finished and no marker.
    #[error("the run {} has the status {status} and no marker", .run.run_id)]
    NotActive { run: RunRef, status: RunStatus },
    /// The store could not take the run.
    #[error("cannot take the run {}", .run.run_id)]
    Take { run: RunRef, #[source] source: Box<StorageError> },
    /// The run state or the context of the run could not be read.
    #[error("cannot read the documents of the run {}", .run.run_id)]
    Read { run: RunRef, #[source] source: Box<ReadStateError> },
    /// The run has a marker and no run state.
    #[error("the run {} has no run state", .run.run_id)]
    NoRunState { run: RunRef },
    /// The run has no context.
    #[error("the run {} has no run context", .run.run_id)]
    NoContext { run: RunRef },
    /// The store refused a write of the run state.
    #[error("cannot write the state of the run {}", .run.run_id)]
    Write { run: RunRef, #[source] source: Box<WriteStateError> },
}
```

As in 200, 4.6: a test never matches an error enum of the engine exhaustively.

### 4.5 The constant

In `error.rs`, beside `DETAIL_NO_RESULT`, exported from the crate root:

```rust
/// `Attempt::detail` of an attempt whose wrapper was stopped before it started the command.
pub const DETAIL_STOPPED_EARLY: &str = "the wrapper was stopped before it started the command";
```

### 4.6 What changes in what is merged

- `AdoptError` loses the variant `CancelRequested` (5.10). Nothing else of its variants changes.
- `Adoption::Finished(RunStatus::Cancelled)` is also the answer for a run that `adopt` gave up (AP4). The type is unchanged.
- `AdoptError::Write` is also the answer when the store refuses the write of a run that `adopt` gives up (AP4). The variant and its text are unchanged; its documentation line names both writes.

### 4.7 How 304 carries the answer

No contract changes. `run_cancel` of 304 calls `engine.cancel(&run, admitted.identity.actor())` and answers:

| Answer of the engine | Answer of the API |
| --- | --- |
| `Ok(answer)`, every variant | `RunResponse { run: answer.summary().clone() }` |
| `Err(NotFound)` | `not_found`, with the text that 159 has for a run that is not known |
| `Err(Finished)` | `conflict`, with the text of 159: `the run <run_id> of the workflow <workflow> is finished and cannot be cancelled` |
| `Err(NotActive)`, `Err(Take)`, `Err(Read)`, `Err(NoRunState)`, `Err(NoContext)`, `Err(Write)` | `internal` |

The summary of `Requested` and `Driven` has the status that the run had (`queued`, `running` or `needs_attention`) and `cancel_requested: true`; the summary of `GivenUp` has the status `cancelled` and an `ended_at`. 304 may drop the `StartedRun` of `Driven`.

Two of these answers follow a write, and 013 B6 (“a command that is answered with an error other than `internal` has changed nothing”) is read with them in mind. Before `Err(Finished)` the engine may have written the unchanged state of a finished run that had kept its marker once more (CA6.3): that removes the marker and changes nothing of the run, so `conflict` still tells the truth. After `Err(Write)` the request can be on disk (GU5) or a marker can be left as it was; it is `internal`, after which 013 B6 lets a part of the effect be recorded.

## 5. Behaviour

The statements hold for a started run and for an adopted one. Where a statement of 200 to 203 or of 205 is named, it holds unchanged unless section 10 lists it.

### 5.1 `cancel` and its answers

- CA1. `cancel` looks for the run in the list. The run is *driven* (a run task of this engine drives it), *resting* (203 RG3), *being taken up* (an `adopt` or another `cancel` reads its documents), or not in the list.
- CA2. **Driven.** The request is recorded as 5.2 says, and the answer is `Ok(Cancel::Requested(summary))`, where the summary is `RunSummary::new` of the run state as the engine holds it after the record and of the context of the run. When that state already holds the request, the answer is the same, nothing is written and the clock is not read (200 C1).
- CA3. **Finished.** A run whose finished state (`success`, `failed`, `cancelled`) the store holds answers `Err(Finished { run, status })`, whether or not the list still holds it. `Finished` is never the answer for a finished state that the store refused.
- CA4. **Being taken up.** `cancel` waits until the list changes and looks again. The call that holds the run answers after its store calls (203 AD10; CA8), so the wait ends.
- CA5. **Resting.** The run is taken out of its rest together with its run permit and is in the list as being taken up. Then CA6, where `take_run` answers `Owned`.
- CA6. **Not in the list** (and CA5). The run is noted in the list as being taken up before anything is awaited. Then, in this order:
  1. `RunStore::take_run(run)`. An error is `Take`. `Leftover` is `NotFound`.
  2. `RunStore::run_state(run)`. An error is `Read`. After `NotActive`: `Ok(None)` is `NotFound`; a state with a finished status is `Finished`; a state with another status is `NotActive`. After `Taken` or `Owned`: `Ok(None)` is `NoRunState`.
  3. When the status of the state is finished, the engine writes the state again, unchanged, as 203 AD5 does, and answers `Finished`; the store removes the marker with that write. A refused write is `Write`.
  4. `RunStore::run_context(run)`. An error is `Read`, `Ok(None)` is `NoContext`.
  5. When the state holds no request, the request is added and the state is written (RQ1). A refused write is `Write`.
  6. `RunStore::workflow_copy(context)` with `pero_workflow::check_bytes`, then `RunStore::step_states(run)` with the check of 203 AD8. When all of it passes, the engine starts a run task with `tokio::task::spawn_local`, notes the run as driven, and answers `Ok(Cancel::Driven(started))`; `started.summary()` is `RunSummary::new` of the state with the request and of the context. When any of it fails, the run is given up (5.9).

  The space of the run is not looked up: `cancel` needs nothing of it.
- CA7. After an answer `Err`: a run that rested rests again, with its run permit, unless the answer is `Finished`; every other run is not in the list. The marker stays, except after the write of CA6.3.
- CA8. Until `cancel` answers, the store was asked for what CA6 lists, each at most once, and for nothing else; for a driven run it was asked for one write, or for nothing (CA2). No gate, no provider and no history was called, no working directory was looked up, and the workflow record was not read. The launcher was called only for a run that is given up (GU2). `cancel` waits for nothing but those calls, a write of the run state of that run that is under way (RQ3), and the wait of CA4: not for a step, an entry, a permit, a check, a sequence of the run task or the end of the run (200 C9). For a driven run that is the order of the writes and one write of the store. When no write of that run is under way and the write of the store completes at its first poll, as every write of a state does with the file store and with the recording store of the tests, the call has recorded the request and has answered before any other task of the runtime runs, the run task of that run included, as long as the budget of the task that calls it is not used up (a lock of `tokio` that nobody holds gives way only then).
- CA9. Every clone of an engine shares the list, so `cancel` on any clone finds the run (203 RG1).

### 5.2 The request in the run state

- RQ1. The request is `RunRequest { kind: RunRequestKind::Cancel, by, at }` with `at` = `Clock::now()`, read once for a request that is recorded. It is added at the end of `RunState::requests`. The write that records it changes nothing else of the state: the status stays.
- RQ2. A state that holds the request gets no second one: not from a second `cancel`, and not from a `cancel` of a run that was adopted with the request.
- RQ3. **One write at a time.** The engine never has two calls of `write_run_state` for one run under way. Every such call writes the run state as the engine holds it at the moment the call begins. So every write of the run state that begins after the request was recorded holds the request, the last write of the run included. `cancel` waits for a write of that run that is under way; with the file store no write of a state gives way, so there is nothing to wait for.
- RQ4. When the store refuses the write that records the request, the answer is `Err(Write)`, the state that the engine holds has no request, and the run goes on as if `cancel` had not been called: its run task is not told, and the run is not broken.
- RQ5. **The last look.** Before a run task ends with `Ok(NeedsAttention)`, and before it writes the finished state `success` or `failed`, it looks at the requests once more. The look is made while the order of the writes (RQ3) is held, and the order is given up only when what follows the look is done: the write of the finished state, or the note in the list that the run rests or that its run task has ended. So nothing of `cancel` comes between that look and what follows it; a look that was made before the order is taken could be overtaken, because taking the order can give way. The same holds for the look before the write of `running` for a run that was `queued` (TR2.1). So a `cancel` either records the request before the look, and the run task then takes the cancel turn (TR3) and neither rests nor writes that finished state; or it finds the run as it is after it: resting (CA5), finished (CA3), or ended with an error (CA6).
- RQ6. The engine writes no run state that holds the request and has a status other than the one the run had when the request was recorded, or `cancelled`. So a run with the request is never written `success` or `failed` (200 C7), is never written `needs_attention` and never comes to rest, and a run that was `queued` is never written `running` (QR1).
- RQ7. The request survives a restart of the daemon: it is in `run.json`, the adoption reads it (AP2), and the run task of the adopted run starts with it.

### 5.3 The turns of the run task

- TR1. `cancel` stops nothing, marks nothing and writes no step state; the one exception is a run that it gives up (5.9). Everything else is done by the run task of the run.
- TR2. The run task looks at the requests:
  1. at its start, before it asks for its place and before the take-up, and once more before it writes `running` for a run that was `queued`;
  2. whenever it waits: for its place at `Gate::run`; in its main wait for permits, ends of attempts, retries and watches; for the permit of an entry; for the wrapper of an entry. A request that is recorded ends such a wait at once. The wait at `Gate::run_again` is not among them (RS2);
  3. after every start sequence and after every end sequence;
  4. inside a start sequence, of a step or of an entry, once: when the lookups of the start have answered (the working directory, the secrets, the environment) and before the write of the open attempt (200 A5);
  5. at the last look (RQ5).
- TR3. The first look that finds the request makes **the cancel turn** (5.4), once in a run task. From then on the run is *cancelling*: no start sequence begins, no request for a step is made to the gate and no wait for a retry is made, as in a run that needs attention or is broken (200 L2, Z1).
- TR4. A sequence that is under way is not interrupted: a start sequence that waits in a lookup, for the provider or in the launch, and an end sequence, one that awaits its check included (5.15). The turn comes when the sequence has ended, or at TR2.4. Until then nothing is stopped and nothing is marked, and `cancel` has answered all the same (CA8; 200 design review 1, finding 13).
- TR5. At TR2.4 with the request: the start ends there. No attempt is recorded, also when a lookup had failed; no state of the command is written; the launcher is not called; the step permit is dropped. A step keeps the status it had (`waiting` or `waiting_for_retry`) until the marks of the turn, which follows at once. An entry keeps its first state, `waiting` with no attempt (HK2).
- TR6. A start sequence that has written its open attempt goes on to its end (200 A5 to A7): the launch is made and the process is written. The attempt is then an attempt that runs, and the turn that follows stops it (ST2). When the launch fails, EN9 holds.

### 5.4 The cancel turn

In this order.

- ST1. The pending requests to `Gate::step` for steps are dropped, and so is every wait for a retry (200 C2; 201 CN1; 203 AC1). A request to `Gate::step_again` is not dropped: it is part of the watch of an open attempt (203 TU4), and that attempt runs whether or not its permit is there.
- ST2. **The stops**, first the steps in the order of the workflow file, then the entries in the order of their keys. A command is asked to stop at most once in a run task, by ST2 and HO4 together; for each command at most one of:
  1. An attempt that this run task started and whose end it has not recorded: the `StopFn` of its `StartedAttempt::stopper()`, called once (200 C3). The run task takes the handle when the launch has answered and keeps it until the end of the attempt is recorded. The wrapper of such an attempt may have ended already (XC6); the call then changes nothing.
  2. An open attempt that the take-up found (203 TU4) and that has a `process`, whether or not its `Gate::step_again` has answered: `StepLauncher::request_stop(process)`, once (203 AC2). An entry of `always` is excepted (HK11).
  3. A command whose last attempt has the reason `lost` and a `process`, unless this run task knows that the wrapper of that attempt has ended (HO2): `StepLauncher::request_stop(process)`, once. An entry of `always` is excepted (HK11).
  4. Nothing for an attempt without a `process` (2 and 3), and nothing for a step that waits (201 CN2).
- ST3. An answer `Err` of a stop request, from a `StopFn` as from `StepLauncher::request_stop`, is logged (LG2) and the request is not repeated; such an attempt ends by itself or by its timeout. The answers `Ok(Sent)` and `Ok(NotSent)` are not told apart.
- ST4. The engine calls `pero_wrapper::request_stop` nowhere but in the body of `StepLauncher::request_stop`. It sends no signal, sets no timer for a stop and never asks for a kill: the grace and the kill of the group are the wrapper's (200 C3).
- ST5. A watch is never dropped, and its count of the time rule goes on (203 AC3).
- MK1. **The marks**, after the stops, in the order of the workflow file, one write for each step:
  - a step with the status `waiting_for_retry` becomes `failed`, with no `retry_at` and its attempts unchanged; the reason of its last attempt stays, `lost` included (201 CN3, CN6; 203 AC1);
  - a step with the status `waiting` becomes `not_run` with `not_run: { kind: cancelled }` (200 C6).
- MK2. The turn writes nothing else: no state of a step that runs, is watched, is `lost` or is closed, no state of an entry, and not the run state.
- MK3. A broken run (200 Z1) makes the stops and no mark. A mark whose write the store refuses breaks the run: the marks that were still to be made are not made, the attempts that run are still ended and recorded (200 Z1), `cancelled` is not written, `end()` answers `RunError::WriteStepState`, and the marker stays (RS5).

### 5.5 An attempt that ends after the request

- EN1. These hold for every end sequence (200 5.7; 203 WA7) that forms the write of its attempt while the state of the run holds the request. The run task reads the requests for this at the last moment before it forms that write, so a request that was recorded while the sequence ran counts, also when the cancel turn has not been made yet.
- EN2. The result decides as 200 E3 says (200 C4). A result with `stop: requested` gives the reason `stopped` and the step `failed`. A result of an attempt that ended by itself gives what it gives without a cancel: an attempt with the exit code 0 makes its step `success`.
- EN3. No step is written `waiting_for_retry` (201 CN4): an attempt that failed makes its step `failed` with no `retry_at`, whatever its reason and however many attempts are left. The request is the one further input of the decision of 201 RT5 and 203 LS7.
- EN4. **200 C5.** When the attempt was started by this run task, the run task called its `StopFn`, `StartedAttempt::wait` answered `Ok(status)` with `status.signal() == Some(15)`, and the read of 200 E2 answered `Ok(None)`: the attempt gets `ended_at` from the clock at that moment, the reason `stopped` and the detail `DETAIL_STOPPED_EARLY`, and no `exit_code`, no `signal` and no `log_stop`; the step is `failed`. In every other case an attempt without a usable result is lost, as 200 E4 says. That includes a watched attempt that was asked to stop through its process (ST2.2) and whose wrapper is then gone without a result: it is `lost` (203 WA7). 200 C5 speaks of every wrapper that ended without a result after a stop request, but only the parent of a wrapper sees how it ended, and a later daemon is not its parent: it cannot tell a wrapper that the termination signal ended early from one that died.
- EN5. A lost attempt of a step: the step is written `lost`, with the attempt as 200 E4 records it. The step is not restarted by the daemon (203 LS2 and LS3 are not applied, and `is_alive` is not asked for that decision), and the run state is not written `needs_attention` (RQ6).
- EN6. A step that is written `failed` or `lost` marks no other step: 200 N1 is not applied. The steps that have not started get MK1.
- EN7. The permit of the attempt is dropped after the write that records its end (200 A8).
- EN8. For an entry the end is that of 202 CE6, with the one change of EN4: an entry for which EN4 holds is written with the reason `stopped` and the status `failed`, not `lost`, and 202 CU3 is not applied to it.
- EN9. **A launch that fails after the request.** EN3 and EN6 hold as well for a start sequence that fails after its open attempt is written (200 A6; TR6), when the state of the run holds the request at the moment the write of that failure is formed: the step is written `failed` with the reason `start_failed` and no `retry_at`, whatever attempts are left, and it marks no other step. It is never written `waiting_for_retry` first.

### 5.6 What holds the run open, and the last write

- HO1. The cancel close (HK4) begins, and after it the run state `cancelled` is written, only when all of these hold: the end of every attempt that this run task started is recorded; no attempt is watched, and none that the take-up found open still waits for its `Gate::step_again`; every command that must be settled is settled (200 C7, C8; 202 HC3; 203 AC4). A step that waited holds nothing back (201 CN7).
- HO2. A command *must be settled* when its last attempt has the reason `lost`, unless this run task knows that the wrapper of that attempt has ended. It knows that for a loss that it recorded itself after a wait that answered `Ok`, at the end of a watch (203 WA9), or after `is_alive` answered `Ok(false)` for it (203 LS1). It does not know it for a loss that it found in the documents of the run, and not for one that it recorded after a wait that answered an error.
- HO3. Settling is 203 CT6, for a step as for an entry: with a `process`, `StepLauncher::is_alive` is asked once at a look, and `Ok(false)` settles the command; after a look that did not settle it the engine awaits one `Clock::sleep(WATCH_POLL)`; a look that cannot ask is blind, the waits are counted from the first blind look, and the command is settled when the count has reached `waits_until_lost(timeout, grace)` with the times of 203 WA6, and at once when there is no timeout. Nothing is written for it: a step that was recorded as `lost` stays `lost` (200 C8). The stop request of ST2.3 is made before the first look.
- HO4. A loss of a step that this run task records after a wait that answered an error, while the state holds the request, is asked to stop through its `process` once if its `StopFn` was not called, and is then settled. The turn that follows does not ask it again (ST2). HO4 is for a step; for an entry that this run task started, 202 CU1 holds (HK9).
- HO5. **The last write.** The run state with the status `cancelled`, `ended_at` = `Clock::now()` read after the cancel close, and the requests unchanged. It is the last write of the run (200 C7), and the store removes the marker with it. When the store refuses it, the run is broken as 200 Z1 says: `end()` answers `RunError::WriteRunState` and the marker stays (RS5).
- HO6. The run task answers `Ok(RunStatus::Cancelled)`, the run leaves the list (203 RG2), and its run permit is dropped after the last write (200 G4).
- HO7. In a run that a run task wrote as `cancelled`, every step has one of the statuses `success`, `failed`, `lost`, `not_run` and `reused`. No step is `waiting`, `running` or `waiting_for_retry`. An entry of a hook or notification list of such a run has no state, or a state with the status `success`, `failed` or `lost`, or the status `waiting` with no attempt, which says that the entry never started (HK2, HK12). No entry has an open attempt.

### 5.7 A run that is queued

- QR1. A run with the status `queued` whose run task finds the request before it has written `running` is cancelled as a queued run: at the start of the task, and then `Gate::run` is never asked; while it waits at `Gate::run`, and then the request to the gate is dropped (200 C2); or when the gate has just answered, and then the run permit is dropped at once.
- QR2. For such a run: no `running` state is written and no take-up is made; every step is marked as MK1 says, in the order of the file; no close runs and no entry starts (HK5); then the last write (HO5).
- QR3. For such a run `Gate::step` is not asked, and no provider, no launcher and no history is called.

### 5.8 A run that has no run task

- RS1. A run that rested gets its run task with the run permit that it kept: neither `Gate::run` nor `Gate::run_again` is asked for it (203 RG4).
- RS2. Every other run that `cancel` takes up, and every run that is adopted with the request, asks `Gate::run_again` when its status is `running` or `needs_attention` (203 TU1), and is a queued run (5.7) when its status is `queued`. The wait at `Gate::run_again` is not ended by the request, and nothing of the take-up or of the turn is made before it answers: a run that runs keeps its place, and 203 asks of a gate that it answers this call without the wait of a new run. A gate that does not answer it holds the cancel of that run (KL12).
- RS3. **The take-up of a run task that starts with the request** (one that `cancel` started, and one of a run that was adopted with the request) makes, of 203 TU1 to TU7, only TU1 as RS1, RS2 and QR1 say, and TU4: the open attempts are watched, each from the moment its `Gate::step_again` has answered. It does not write `needs_attention` (TU2), marks nothing `step_failed` (TU3), makes no wait for a retry (TU6) and asks for no step (TU7). The cancel turn follows at once and does not wait for an answer of `Gate::step_again`: the stop requests of ST2.2 go out for every open attempt that the take-up found. The run stays open until each of them has its permit, was watched and has ended (HO1). The entries are treated as HK12 says, and the lost ones of TU5 are settled as 5.6 says.
- RS4. So for a run that rested in needs attention: the process of its lost attempt is asked to stop once, the step is settled and stays `lost`; its steps that are `waiting` become `not_run`, those that are `waiting_for_retry` become `failed`; then the cancel close and the last write.
- RS5. **A broken run.** While its run task still waits for its attempts, `cancel` records the request (CA2), the stops are made and nothing is marked (MK3); the run task ends with its error, and the marker stays. When its run task has ended, the run is not in the list, and a `cancel` takes it up through CA6: `Driven`. The same holds after a refused last write (HO5).

### 5.9 A run that is given up

- GU1. A run is given up when, in CA6.6, the workflow copy cannot be read or does not pass the check, `step_states` answers an error, or a state cannot be taken up (203 AD8). Its run state and its context were read, and the request is recorded.
- GU2. For every step state that `step_states` answered, in the order of the answer, whose last attempt is open or has the reason `lost` and has a `process`: `StepLauncher::request_stop(process)`, once. An answer `Err` is logged (LG2). When `step_states` answered an error, nothing is asked. A state of an entry of `always` is passed over (HK11): also here no such entry is asked to stop through its process.
- GU3. Then the run state is written with the status `cancelled`, `ended_at` = `Clock::now()` and the requests unchanged; the store removes the marker. No step state is written: the states stay as they were found, so a step of a run that was given up can read `running` or `waiting`. No gate is asked, and no entry starts. The run permit of a run that rested is dropped after the write.
- GU4. The answer is `Ok(Cancel::GivenUp(summary))` with `RunSummary::new` of the written state and of the context. The run is not in the list.
- GU5. When the store refuses the write of GU3, the answer is `Err(Write)`. The request stays recorded (CA6.5), and CA7 holds: a run that rested rests again with its run permit, and every other run is not in the list. A later `cancel` or `adopt` of the run gives it up again, with the stop requests of GU2 once more; a stop request may be repeated (section 2).
- GU6. Nothing waits for the processes of GU2: the run is written `cancelled` while a wrapper of it may still run (assumption A3).

### 5.10 The adoption of a run that has the request

These replace 203 AD6 and change 203 AD3.

- AP1. `adopt` refuses no run for its request, and `AdoptError::CancelRequested` is removed.
- AP2. A run whose state holds the request is adopted as every other run (203 AD1, AD2, AD4, AD5, AD7 to AD13): the answer is `Ok(Adoption::Driven(started))`, `started.summary()` has `cancel_requested: true`, and the run task is that of RS3. No second request is recorded (RQ2).
- AP3. For such a run the space is not looked up (203 AD3): a run with the request is adopted also when its space is not configured. A run without the request in such a space answers `UnknownSpace`, unchanged.
- AP4. For such a run, when the workflow copy cannot be read or does not pass the check, `step_states` answers an error, or a state cannot be taken up: `adopt` gives the run up as GU2 and GU3 say, and answers `Ok(Adoption::Finished(RunStatus::Cancelled))`. A refused write is `AdoptError::Write`: the marker stays, the run is not in the list, and a later `adopt` gives it up again (GU5).
- AP5. A run with the request whose run state or context is missing or does not read answers as 203 says (`Read`, `NoRunState`, `NoContext`), and keeps its marker. `adopt` gives up no run that has no request.

### 5.11 Hooks and notifications

- HK1. An entry that this run task started and that runs when the request is found is stopped through its `StopFn`, once (202 HC1). Its end is recorded by 202 CE6 and EN8.
- HK2. No further entry of the close that was under way starts (202 HC2, read as its design review 1 reads it, F8). A request to the gate for an entry is dropped, and nothing is written for that entry. The look of an entry is made when its permit is there and before its first write (202 CE4); with the request the permit is dropped and nothing is written. An entry whose first state is written is in its start sequence, and that sequence is ended as the start of a step is (TR2.4, TR5): when its lookups have answered and before its open attempt, the start ends, the launcher is not called, the permit is dropped, and the entry keeps its first state, `waiting` with no attempt. So no command of a hook or of a notification starts after that look. An entry of `always` that is left so is due in the cancel close (203 CT1; HK4); an entry of another list stays as it is (HK7, HO7). Only an entry whose open attempt is written is launched (TR6); it is then an entry that runs and is stopped as HK1 says, when its start sequence has ended, the write of its process included (KL11).
- HK3. The close that was under way ends there: its other lists do not run, its notification is not decided and the history is not read, and the finished state of its verdict is not written (202 HC6). The cancel turn follows.
- HK4. **The cancel close.** When HO1 holds, the engine runs the entries of `always` that are due (203 CT1: an entry without a state, or with a state and no attempt), in the order of the list, each as 202 5.2 says, with `Gate::step` asked once for each (202 CG1). Their environment is that of 202 CV1 with `PERO_EVENT=always`, `PERO_RUN_STATUS=cancelled`, and `PERO_FAILED_STEP` as 202 CV2 gives it for the step states of that moment, so it can name a step that the cancel stopped. It is the one close that a cancelling run task begins, and it runs before the last write.
- HK5. The cancel close does not run for a run that was cancelled as a queued run (QR2), for a run whose space is not configured (AP3; CA6), for a broken run (202 CL7) and for a run that is given up (GU3). The run task sees that the space is not configured in the list of spaces that the engine holds, when the close is due: an entry needs the apps roots of its space, and nothing else of a cancelling run needs the space.
- HK6. Nothing of Pero stops an entry of the cancel close: a second `cancel` records nothing and stops nothing (CA2), and a run task that takes the run up later does not ask it to stop (HK11). Such an entry ends by itself or by its timeout (202 CE5).
- HK7. A cancelling run task starts no entry of `on_success` and none of `on_failure`. It decides no notification, reads no history and starts no entry of `notify_failed` or `notify_recovered` (202 HC4).
- HK8. `Health::of(RunStatus::Cancelled)` stays `None` (202 NF2): a cancelled run says nothing, also when an earlier close of it notified `failed`. The look-back of a later run passes over it (202 HS3).
- HK9. 202 CU1 holds for every entry that a cancelling run task started itself, in the close that the cancel cut short (HK1) as in the cancel close: an entry without a usable result after a wait that answered an error is written `lost`, the run is broken with `RunError::Unsettled`, no further entry starts, the cancel close does not begin or goes no further, `cancelled` is not written and the marker stays. HO4 is not applied to an entry, and 202 CU2 is not applied to an entry of an attention close that the cancel cut short: a run that is about to be finished is in the case of CU1. A `cancel` or an adoption that takes such a run up settles the entry (HK12). 202 CE8 holds in the cancel close: whatever else the end of an entry was, the next one starts. A write that the store refuses in the cancel close breaks the run (202 CL7): no further entry starts, `cancelled` is not written, and the marker stays.
- HK10. An entry that ended before the request is not touched, and an `always` entry that has an attempt is not run again.
- HK11. **An entry of `always` and a later run task.** ST2.2 and ST2.3 are not applied to an entry of `always`: no run task asks such an entry to stop through its process. A run task that takes a run up with the request (RS3), after a restart of the daemon or through a `cancel` of a broken run (RS5), watches an `always` entry that it finds with an open attempt to its end (203 TU4, WA7) and settles one that it finds lost (HO3); the run is held open for both (HO1). So the one stop that an `always` entry ever gets is that of HK1: from the run task that started it in a finish or attention close, when the request found it running. **The price.** A run task cannot tell from the documents of a run whether an open `always` entry belongs to the cancel close or to a close that the cancel cut short. So three `always` entries of a close that a cancel cuts short are not stopped: one whose stop had not gone out when the daemon died, one whose run was broken before, and one that an adoption had found open before the request came, because a run task that watches it did not start it. Each runs to its end, told the status of its own close, and the cancel waits for it, up to its timeout. For the first the window is the time between the record of the request and the next turn of the run task, which is long only while a sequence is under way (TR4).
- HK12. **The entries that a take-up with the request finds**, by their state:

  | State of the entry | An entry of `always` | An entry of `on_success`, `on_failure`, `notify_failed` or `notify_recovered` |
  | --- | --- | --- |
  | No state | due: it runs in the cancel close (HK4) | not started, and gets no state (HK7) |
  | A state and no attempt | due: it runs in the cancel close, told `cancelled`, with no second `waiting` write and the attempt number 1 (203 CT1) | not started; it keeps its state, `waiting` (HO7) |
  | An open attempt | watched to its end; not asked to stop (HK11) | watched, and asked to stop through its process, once (ST2.2): only a close that the cancel cut short can have left it |
  | An attempt that ended | nothing; not run again (HK10) | nothing |
  | A last attempt with the reason `lost` | settled (HO3); not asked to stop (HK11) | asked to stop through its process, once, and settled (ST2.3, HO3) |

  The cancel close begins when HO1 holds, as in every run, and HK5 says for which runs it does not run at all.

### 5.12 Time

- TM1. `cancel` answers when the request is recorded, found or refused (CA8). The caller of the API waits for that and for nothing of the run.
- TM2. The engine creates no sleep for a cancel but the sleeps of `WATCH_POLL` of the watches and of the settles (203 WA3, CT6). It holds no timer for the grace.
- TM3. The clock is read once for a request that is recorded, and by the run task where 200 to 203 read it. Nothing reads the system time.

How long a run stays open after the answer, which is a description and no statement of its own:

| What holds the run open | Until | Bound |
| --- | --- | --- |
| A start sequence or an end sequence under way | it has ended | a start sequence has none (200 K7, KL4); an end sequence lasts up to `CHECK_TIME_LIMIT`, the time limit of its check (XC5) |
| `Gate::run_again` or `Gate::step_again` that has not answered | it answers | none of the engine (RS2, HO1, KL12); 203 asks a gate to answer both without the wait of a new run |
| An attempt that this run task started | its wrapper has written the result and ended | the grace of the command (1 minute by default), `pero_wrapper::GROUP_POLL` and `pero_wrapper::LOG_DRAIN`, on the clock of the wrapper, from the stop request |
| A watched attempt with a process | a look of the watch finds the result | the same, and one `WATCH_POLL` |
| A watched attempt without a process, or one whose stop request failed | it ends by itself, by its timeout, or by the time rule | the timeout and the grace of the command |
| A command that must be settled and can be asked about | `is_alive` answers `Ok(false)` | as for a watched attempt with a process |
| A command that must be settled and cannot be asked about | the time rule | `lost_after(timeout, grace)`, counted from the first look of the settle |
| An `always` entry that a take-up found open or lost (HK11) | it has ended, or is settled | the timeout and the grace of the entry; for one that cannot be asked about, the time rule |
| The cancel close | every due `always` entry has ended | the timeout and the grace of each entry, one after another |

Several attempts that have ended are checked one after another, so `cancelled` is held back by up to `CHECK_TIME_LIMIT` for each of them, and the stops by the one end sequence that is under way (XC5).

### 5.13 The log of the daemon

- LG1. At the level `info`, once for a request that is recorded: the run, the workflow, the space and who asked.
- LG2. At the level `warn`: a stop request that answered an error, with the run, the key of the command and the line of the error; and a run that is given up, with the run and the reason.
- LG3. The line of 200 for the end of a run names the status `cancelled`.
- LG4. No line holds a secret value.

### 5.14 Discipline of the code

- DC1. `Engine` gets no member. No bound of an existing `impl` block gets wider, and `cancel` has the six type parameters and the bounds of `adopt`: it is there on an engine on which `with_gate`, `with_history` and `with_checker` were called.
- DC2. `StepLauncher` gets one method with a body; `StartedAttempt` and `Gate` get none; no trait gets an associated type.
- DC3. The run task holds, for a run, one run state (shared with `cancel`), and for every attempt that it started and that has not ended one `StopFn`. It holds no thread and no handle of a process for a cancel.
- DC4. The code rules of `CLAUDE.md` hold: no `unwrap`, `expect` or `panic` outside tests, no `unsafe`, no print, typed errors, and no time but that of the clock.

### 5.15 A cancel and a result check

205 is on main: the end sequence of an attempt that exited with 0 and whose step has a `check` awaits the answer of the checker, under `CHECK_TIME_LIMIT`, before its one write (205 CK1 to CK8). 205 CC1 to CC4 bind this task; CC5 and CC6 are confirmed (D14).

- XC1 (205 CC1). A request that arrives while an end sequence awaits its check is recorded and answered at once (CA2, CA8). The run task acts on it when that end sequence has written its attempt (TR4): until then nothing is stopped, nothing is marked, and the attempt that is being checked is not written.
- XC2 (205 CC2, CC5). Nothing is stopped for a check, and no check is dropped for a cancel: the future of a check that is under way is awaited to its answer or to its time limit, as 205 CK4 says.
- XC3 (205 CC3). The answer of the check stands. `Passed` makes the step `success`; a check that failed, could not be made or gave no answer in time gives the attempt the reason `check_failed`. A step with a `check` is never `success` without the answer `Passed`: EN2 does not make a step `success` whose check was due. A check is due as 205 CK1 says, so not for a result with `stop: requested`: an attempt that the cancel stopped is not checked.
- XC4 (205 CC6; EN1, EN3). The requests are read after the await of the check, when the write of the attempt is formed. An attempt whose check did not pass while the state holds the request makes its step `failed` with no `retry_at`, whatever attempts are left; no `waiting_for_retry` state is written and no sleep for a retry is made.
- XC5 (205 CC4). The run task makes one end sequence at a time (205 CK8) and looks at the requests after each (TR2.3). Every attempt whose wrapper has ended is ended through an end sequence of its own, with its check when one is due, before HO1 holds. So the stops of the turn wait for the one check that is under way, at most `CHECK_TIME_LIMIT`, and `cancelled` waits for the check of every attempt that has ended and is still to be checked, one after another: at most `CHECK_TIME_LIMIT` for each of them.
- XC6. The turn can come between two end sequences, when the wrapper of another attempt has ended and its end is not recorded yet. Such an attempt still gets its stop request (ST2.1); the request reaches a wrapper that is gone and changes nothing. Its result has no `stop`, so its check is made (XC3).

## 6. The two tables

### 6.1 A step, by its state when the request is recorded

| State of the step | What the cancel does | What it asks of the wrapper, and how | What is written, and when | Never |
| --- | --- | --- | --- | --- |
| Not started: `waiting`, its needs not met | marked at the turn | nothing | `not_run`, `cancelled` (MK1) | started; marked `step_failed` after the request |
| Waiting for a permit | the request to the gate is dropped (ST1); marked | nothing | `not_run`, `cancelled` | a permit taken for it |
| In its start sequence, before the open attempt is written | the start ends when its lookups have answered (TR5); marked | nothing: no wrapper is started | `not_run`, `cancelled`, or `failed` for a retry | an attempt recorded for that start |
| In its start sequence, after the open attempt is written | the launch is completed (TR6), then as the next row | as the next row | the two `running` writes of the start, then as the next row | the launch cut short |
| Running, started by this run task | stopped at the turn (ST2.1) | its `StopFn`, once: the wrapper sends the termination signal to the group, waits the grace, kills the group | the end of the attempt, when the wrapper has ended: `stopped` and `failed` for a result with `stop: requested`; the state of its result when it ended by itself (EN2); `stopped` and `failed` by EN4 | a signal of the engine; a second stop; `waiting_for_retry` |
| Running, watched after an adoption, with a process | asked to stop at the turn (ST2.2), whether or not its `Gate::step_again` has answered; the watch goes on | `StepLauncher::request_stop(process)`, once | the end, when a look finds the result or the wrapper gone (203 WA7) | the watch dropped |
| Running, watched, without a process | nothing; the watch goes on | nothing: it cannot be asked | the end, when the attempt ends by itself, by its timeout or by the time rule | `cancelled` before that end |
| Waiting for its retry | the wait is dropped (ST1); marked | nothing: it has no wrapper | `failed`, no `retry_at`, attempts unchanged (MK1) | a new attempt |
| Waiting for its restart after a loss | as the row above | nothing | `failed`; the last attempt keeps the reason `lost` | a new attempt |
| `lost`, its wrapper may live | asked to stop (ST2.3) and settled (HO3) | `StepLauncher::request_stop(process)`, once, when it has a process | nothing: it stays `lost` | `cancelled` before it is settled; a restart |
| Ended, its end sequence under way | the sequence completes, with its check when one is due and with the request as its input (EN1, 5.15) | nothing, and nothing for the check | the end of the attempt, before every mark and before `cancelled` | `waiting_for_retry`; a mark of `step_failed`; `success` without a check that passed; a check dropped |
| Closed | nothing | nothing | nothing | a second write |

An entry of a close that is under way: one that waits for its permit is dropped without a write; one in its start sequence before its open attempt is ended there and keeps its first state, `waiting`; one that runs is stopped through its `StopFn`; one that a take-up found open is watched and, unless it is an entry of `always`, asked to stop through its process; one that is lost is settled (5.11, 5.6). The table of HK12 gives every state of an entry that a take-up with the request can find.

### 6.2 A run, by its state when the request is recorded

| State of the run | Answer of `cancel` | What happens | Final state |
| --- | --- | --- | --- |
| `queued`, waiting for its place | `Requested` | it leaves the wait; no `running` write; no close (5.7) | run `cancelled`; every step `not_run`, `cancelled` |
| `running` | `Requested` | the cancel turn; the ends; the cancel close | run `cancelled`; steps by 6.1 |
| In its finish close | `Requested` | the entry that runs is stopped; no further entry of that close; the cancel close runs the `always` entries that are due | run `cancelled`, whatever the verdict was; the steps as they were |
| In its attention close | `Requested` | as the row above; its lost step is settled | run `cancelled`; the lost step `lost` |
| At rest in needs attention | `Driven` | taken out of the list with its permit; the process of the lost attempt is asked to stop; settled; the marks; the cancel close (RS4) | run `cancelled`; the lost step `lost`; `waiting` steps `not_run`, `cancelled` |
| Adopted, driven | `Requested` | as `running`, with the stops of ST2.2; an `always` entry that the adoption found open is watched to its end and not stopped (HK11) | as `running` |
| Found with the request at an adoption | (`adopt` answers `Driven`) | cancelled from the first turn (RS3); its entries by HK12: an open `always` entry is watched to its end and not stopped | as `running` |
| Broken, its run task still there | `Requested` | the stops; no mark; the run task ends with its error | run as it was, with the request; marker stays |
| Not held: broken earlier, or refused by `adopt` for its space | `Driven` | taken up and cancelled; no cancel close for a space that is not configured | run `cancelled` |
| Not held, its workflow copy or step states cannot be taken up | `GivenUp` | the processes of its step states are asked to stop; the run is written `cancelled` at once (5.9) | run `cancelled`; the steps as they were found |
| Not held, its run state or context missing or unreadable | `Err(Read)`, `Err(NoRunState)`, `Err(NoContext)` | nothing | unchanged; marker stays (KL6) |
| Finished | `Err(Finished)` | nothing; a marker that was left is removed (CA6.3) | unchanged |
| Not known | `Err(NotFound)` | nothing | none |

### 6.3 The order of the writes of a run that is cancelled while it runs

1. The run state with the request, its status unchanged, by `cancel`.
2. The write of a sequence that was under way, if one was.
3. The marks, in the order of the workflow file (MK1). The stops come before them and write nothing.
4. The end of every attempt that ran or was watched, one write each, in the order in which they end.
5. The entries of the cancel close: for each its first state, the two `running` writes and its end (202, section 6).
6. The run state `cancelled` with `ended_at`. The store removes the marker.

A daemon that dies anywhere in this order leaves the request in `run.json` and states of the tables of 200 to 203; the next adoption takes the run up and goes on (AP2, RS3). After a death in step 2 to 4 the marks that were not made are made, the attempts that were open are watched and asked to stop again, and a step that was written `failed` or `lost` stays. After a death in step 5 the table of HK12 holds: an `always` entry that was running is watched to its end and not stopped, one that had its first state and no attempt runs, one that had ended is not run again, and the entries that had no state yet run as in a cancel close that was never begun. After step 6 the run is finished, and `adopt` answers `NotActive`.

## 7. The shape in the code, and the probe

What the design asks of the code, none of which a test can see:

- **The list.** An entry of the list is in one of three places: being taken up, driven, resting. A driven entry holds what the run task and `cancel` share: the run state, what orders its writes, what wakes the run task, and whether the run task has taken its last look. A resting entry holds the run permit without its type, as today. One new operation takes a resting run back out, with its permit, and leaves it in the list as being taken up; the run task that is then started gets the permit back in its type with `Box<dyn Any>::downcast::<G::RunPermit>()`. The downcast cannot fail in one engine, whose gate has one type; the branch exists all the same and does not panic (DC4): the boxed value is dropped, a line is logged at the level `error`, and the run task asks `Gate::run_again` as for a run that did not rest (RS2). `Engine` gets no member: the list it has is enough.
- **The order of the writes.** One lock for each driven run, held across every write of its run state and across the looks of RQ5 and of TR2.1 together with what follows them. `cancel` takes it for its one write. It is taken in no other place, and nothing but the store is awaited while it is held.
- **The run task.** The run state moves from the run task into the value that the list shares. The main wait, the wait at `Gate::run` and the two waits of an entry also end when `cancel` wakes the run task. The run task answers with its run permit as an option, because a run that was cancelled as a queued run has none.
- **`tokio`.** The product code of `pero-engine` gets the features `sync` (`Mutex`, `Notify`) and `macros` (`tokio::select!`, for a wait that a request ends). On main its `[dependencies]` line has `rt` alone, and `macros` is on under `[dev-dependencies]` only. After this task the line under `[dependencies]` reads `tokio = { workspace = true, features = ["macros", "rt", "sync"] }`, and the line under `[dev-dependencies]` stays `tokio = { workspace = true, features = ["macros", "rt"] }`. 200 section 10 lists `rt` and `sync` for this crate and allows `macros`. No new crate.

**The probe.** The designer built a prototype of this shape in a scratch copy and ran it on macOS, in iteration 1 on main at 5f5a608 and in iteration 2 again on the task branch with main at 1133b0d, which holds 205:

- the prototype in `pero-engine`: a new `cancel.rs` with `cancel`, `Cancel` and `CancelError`, in an `impl` block with six type parameters; `held.rs` with the three places and the take-back; `StepLauncher::request_stop` with its body; the run task with the shared run state, the turns, the cancel turn, EN3, EN4 for steps, the read of the request after the await of the check, the cancel close and the last look; the cancel-aware waits of an entry; the exception of HK11 in the stops of the turn; `adopt` without the refusal of AD6. The variant `AdoptError::CancelRequested` was kept, unreturned, so that the frozen target `engine_adopt` still compiled;
- a test target of twelve cases beside the frozen ones, whose `support` is the frozen `tests/acceptance/tests/engine_core/support.rs` taken in with `#[path]`, with a launcher of its own around the recording one. It takes the three frozen kits in as well, each with `#[path]`, unchanged, beside `support`: `tests/acceptance/tests/engine_check/kit.rs`, `tests/acceptance/tests/engine_hooks/kit.rs` and `tests/acceptance/tests/engine_adopt/kit.rs`. Four of the cases are those of a cancel with a check, on an engine that got the scripted checker with `with_checker`; one of them has the recording gate, the recording history of the hooks kit and the scripted checker, so none of the six type parameters of its engine is at its default. Two cases seed a run with the request through the seeding of the adopt kit: an `always` entry with an open attempt is watched and no stop request is made for it, and an open entry of `on_success` is asked to stop once;
- in iteration 2 `pero-engine` built without a warning; the twelve cases passed; of the nine frozen engine targets, `engine_core` (72 tests), `engine_retries` (27), `engine_hooks` (64), `engine_check` (48), `engine_core_real` (8), `engine_retries_real` (2), `engine_hooks_real` (3) and `engine_adopt_real` (3) passed unchanged, and `engine_adopt` passed 116 tests and failed one, case 7 (section 9), as it must. The four targets with real wrappers ran before the exception of HK11 was added to the prototype, and the five in-process targets again after it.

So the frozen stand-ins of 200 to 203 and of 205 compile unchanged beside the shape with six type parameters, the three frozen kits can be taken in beside the frozen support file in one target, and no frozen case but that one sees the change. The probe also showed XC6: in the case with two attempts that had ended, the turn came after the write of the first and called the stop handle of the second, whose wrapper had ended. Section 17 lists what the prototype did not build.

## 8. 205, which is merged, and 206

**205 is on main, and 204 is the second of the two.** What iteration 1 left to “the second of 204 and 205” is work of this task, on the task branch as it stands:

- **The type parameter.** `cancel` is in an `impl` block with all six type parameters of `Engine` (4.3, DC1), and every type of the run task that this task adds or changes names all six. A unit case calls `cancel` on an engine on which every `with_…` method was called (test case 105).
- **The read of the request (EN1)** comes after the await of the check, at the moment the write of the attempt is formed. In the merged end sequence that is after the call of the check and before the end is recorded.
- **The behaviour** of a cancel with a check is 5.15 (XC1 to XC6), with 205 CC1 to CC6 behind it: the request is recorded at once and acted on after the end sequence has written its attempt; nothing is stopped for a check and no check is dropped; the answer of the check stands; an attempt whose check failed after the request is `failed`; `cancelled` waits for one check after another.
- **The cases** are in this task's own target, `engine_cancel`: test cases 88 to 91. They use the scripted checker of the frozen file `tests/acceptance/tests/engine_check/kit.rs`, taken in with `#[path]`, on the engine of this target's kit (TC2, TC11).
- **The frozen tests of 205** (`engine_check`, 48 tests) never cancel a run and are not changed.

**206 is not on main.** Its pattern in `notice.rs` names every member of `Engine` without `..`. This task adds no member (DC1), so neither task changes anything for the other, whichever is merged first. The method of 206 and `cancel` are each in an `impl` block of their own with six type parameters.

## 9. The replacement of 203 AD6 and the frozen tests of 203

**What changes in `adopt`.** The check for the request and the variant `AdoptError::CancelRequested` are removed (AP1). The lookup of the space is skipped for a run with the request (AP3). A run with the request whose workflow copy or step states cannot be taken up is given up (AP4). The unit tests in `crates/pero-engine/src/adopt.rs` that name the variant are the developer's and change with the code.

**Which frozen tests name AD6.** A search of `tests/acceptance/tests/engine_adopt/` and `tests/acceptance/tests/engine_adopt_real/` for the variant, for `RunRequest` and for a cancel finds one test:

- `tests/acceptance/tests/engine_adopt/adopting.rs`, `case_07_a_run_with_a_cancel_request_is_not_adopted`: the section comment at line 457, the test at lines 459 to 484, the variant at line 477. Two imports are used by this test alone: `RunRequest, RunRequestKind` in line 8 and `alice` in line 17.

`engine_adopt_real` has no such test. Line 37 of `engine_adopt/main.rs` (“no case resumes, reruns or cancels a run”) stays true.

**The change, as design review 1 ruled it.** The removal stands. The exact change, which the acceptance test author makes in step 2a, in that file and in no other frozen file:

1. Lines 457 to 485 are removed: the section comment of case 7, the empty line after it, the attribute, the test (its `fn` line is 460, the variant is named in line 477, its closing brace is line 484) and the empty line 485. Line 456 stays, so one empty line stands before the comment of case 8.
2. Line 8 becomes `use pero_contracts::state::{RunState, RunStatus, StepStatus};`.
3. Lines 17 and 18 become, as the formatter writes them:

```rust
    CHAIN, HEAD, ONE, PAR, assert_status, at, context, ended, names, rid_ref, run_state, space,
    waiting,
```

Nothing else changes: the first line of the file and the doc comment of `main.rs` (“cases 1 to 45”) stay, and the ruling with this section is the record that case 7 is withdrawn. Every other name that the test used (`RunState`, `run_state`, `at`, `new_run`, `p1`, `Liveness`, `names`, `rid_ref`, `AdoptError`, `ONE`) is used by other tests of the file. The change is 29 lines removed and 3 changed (8, 17 and 18): with `alice` gone the formatter moves `space` from line 18 up to line 17. The behaviour that replaces the test is tested in the new target (`test-cases.md`, cases 29 to 35, case 29 from the very seed of case 7).

What is checked afterwards, by the main session when it records the frozen files of 204, and by whoever reviews the step:

- `git diff --numstat main -- tests/acceptance/tests/engine_adopt/adopting.rs` prints 3 added and 32 removed lines.
- `git diff --stat main -- tests/acceptance/` names that file and the new folders of the task, and nothing else.
- `cargo fmt --all -- --check` passes.
- The target `engine_adopt` builds without a warning and runs 116 tests, none of them case 7.
- `git grep CancelRequested -- tests/acceptance` finds nothing.

The line numbers are those of the file on main at 1133b0d; 205 did not change it.

**How it goes through specification review.** A frozen test changes only by a ruling of a design review and by the hand of the acceptance test author (`CLAUDE.md`, “Tests”). Design review 1 gave the ruling; it takes effect when the design is approved, and this iteration changes nothing of 5.10 that it rests on. The acceptance test author of this task makes the change in step 2a, together with the new targets, and the main session records `adopting.rs` among the files of 204 on the board, with the new commit. The designer changes no file under `tests/acceptance/`.

**The alternatives, and what each costs.**

| Alternative | Frozen lines | Cost |
| --- | --- | --- |
| Remove case 7 (chosen, and ruled by design review 1) | 29 removed, 3 changed | one ruling |
| Keep AD6: `adopt` refuses, and 212 calls `cancel` for the refused run | none | contradicts 203 AC5 and the row; two calls at every start for such a run; 212 would have to read the error of `adopt` as a command |
| Keep the variant, never returned | the same 32, because the test fails at its assertion | a dead variant in a public enum as well |
| Rewrite case 7 in place for the new behaviour | about 25 changed | the launcher of that target's kit passes a stop on to the recording launcher, whose fixture fails a test that records a stop, and it has no `request_stop` of its own, so the body of the trait would run against a made-up process; the kit, a second frozen file, would have to change |

## 10. The statements of earlier tasks that this task changes

| Statement | Change |
| --- | --- |
| 013 B6 | read with CA6.3: before `Err(Finished)` the unchanged state of a finished run that kept its marker may be written once more (4.7) |
| 200 A6; 201 RT4 | a launch that fails after the request makes its step `failed`, never `waiting_for_retry` (EN9) |
| 200 C5 | held for an attempt that this run task started (EN4); a watched attempt whose wrapper is gone without a result is `lost` |
| 200 C6, C7 | not held for a run that is given up: its steps are not marked, and `cancelled` is written while a wrapper of it may run (GU3, GU6, KL5) |
| 200 C8 | narrowed by HO2: `is_alive` is not asked for a loss that this run task recorded after a wait that answered `Ok`, at the end of a watch, or after `is_alive` answered `Ok(false)` |
| 200 O1 | a run that is `queued` and has the request is not written `running` (QR1) |
| 200 N1 | not applied from the request on (EN6) |
| 200 E4 | one exception: EN4 |
| 200 L1, 203 LS4 | a run with the request is not written `needs_attention` (EN5) |
| 200 F1, F2; 202 CL1 | a run with the request has no verdict and no finish close; its last write is `cancelled` (HO5) |
| 200 Y2 | the engine calls a `StopFn` at a cancel, and only then |
| 200 section 8, “204” | 204 adds no list: it uses that of 203 (203 AC6) |
| 201 RT5; 203 LS7 | the request is one further input of the decision (EN3) |
| 202 CE4, CE5 | the start of an entry can end after its first state and before its open attempt; the entry then stays `waiting` with no attempt (HK2) |
| 202 CE6, CU3 | the exception of EN8 for an entry that was stopped before it started its command |
| 202 CU2 | not applied to an entry of an attention close that the cancel cut short: 202 CU1 holds for it (HK9) |
| 202 CL2, CL9 | an attention close that a cancel cuts short is not run again; the cancel close follows |
| 203 AD3 | not applied to a run with the request (AP3) |
| 203 AD6 | removed (AP1) |
| 203 AD10 | for a run with the request that is given up, `adopt` calls `StepLauncher::request_stop` and writes the run state once (AP4) |
| 203 TU2, TU3, TU5 to TU7 | not made by a take-up that starts with the request (RS3) |
| 203 LS2, LS3 | not applied while the state holds the request (EN5) |
| 203 AC2 | not applied to an entry of `always`: it is watched and not asked to stop (HK11) |
| 203 CT6 | also for a step (HO3) |
| 205 CK5 (with 201 RT4) | an attempt whose check did not pass while the state holds the request is `failed` with no `retry_at` (XC4; 205 CC6) |
| 203 RG4 | `cancel` takes the run and its permit back out of the list (CA5) |
| 203 K6, K8 | a cancel ends the rest of a run; a run with the request is adopted without its space |

## 11. What other tasks get

One line for each row of the board, to be added to the row as it stands. The lines are those of design review 1 where it gave one (211, 212, 304, 300), with what this iteration changed: the answer to its finding F4 in the line of 211, the rule for an `always` entry (F2) in the line of 212, the entries of a cancelled run (F10) in the line of 207. The line of 208 has the words of iteration 1. The main session puts no line on the board before the design is approved.

- **208:** From 204 design 2: a resume takes a resting run out of the engine's list with its run permit through the take-back that 204 adds (204 section 7, CA5) and adds no second way; a resume request is recorded through the one shared run state of the run, so that no write loses it (204 RQ3), and the run task takes its last look before it rests (204 RQ5); a run state that holds a cancel request is never resumed, because a run task that finds one starts no step (204 RQ6, TR3), so 208 refuses such a resume or says what else it does; a step that a resume writes back to waiting with its attempts kept is written not_run with the reason cancelled by a later cancel (204 MK1), and 208 says whether that stands.
- **207:** From 204 design 2: a cancelled run has steps that are success, failed, lost, not_run or reused (204 HO7), and a run that was given up can hold steps that still read running or waiting (204 GU3); an entry of a hook or notification list of a cancelled run can read waiting with no attempt, which says that it never started (204 HO7, HK12); 207 says whether a cancelled run can be the base of a rerun and what it does with such states.
- **211:** From 204 design 2: a queued run that is cancelled drops its request at Gate::run, or drops its run permit at once when the gate answered in the turn in which the run task found the request, and starts nothing (204 QR1); a cancelling run drops its pending Gate::step requests, drops the step permit of a start that it ends before the attempt is recorded, and asks Gate::step once for each always entry of its cancel close (204 ST1, TR5, HK4); a run that rested keeps its run permit through its cancel and drops it after the write of cancelled, and Gate::run_again is not asked for it (204 RS1); a run that cancel takes up without having held it asks Gate::run_again when its status is running or needs_attention and asks no gate for its place when it is queued, and its open attempts ask Gate::step_again as at every take-up (204 RS2, RS3); a run that is given up asks no gate (204 GU3); a run with a cancel request is adopted also when its space is not configured, so the gate can be asked for a run of a space that it does not know (204 AP3); a cancelling run does not end its wait at Gate::run_again and stops nothing before it answers, never drops a request to Gate::step_again, asks an open attempt to stop without waiting for its step_again, and writes cancelled only when every step_again has answered and its attempt has ended (204 RS2, ST1, ST2, HO1, KL12), so 211 keeps both from waiting, as 203 asks.
- **212:** From 204 design 2: AdoptError::CancelRequested is gone; a run found with a cancel request answers Driven and cancels itself, also when its space is not configured, and then without its always hooks, and answers Finished(cancelled) when its workflow copy or its step states cannot be taken up (204 AP2 to AP4, HK5); an always entry that such a run has open is watched to its end and is not asked to stop, so a restart does not stop the cleanup of a cancelled run (204 HK11, HK12); for a run whose adoption failed with another error 212 may call Engine::cancel with Actor::Daemon, which drives and cancels a run whose space is not configured, gives the run up when its workflow copy or its step states are unusable, and answers a typed error and leaves the marker when its run state or its context is missing or does not read (204 CA6, GU, KL6); whether the daemon does that by itself is a question for the person (204 A3, A4), and the default of 204 is that it does not.
- **304:** From 204 design 2: run_cancel calls Engine::cancel with the actor of the admitted identity and answers RunResponse with Cancel::summary() for every Ok; CancelError::NotFound is not_found, Finished is conflict with the text of 159, and NotActive, Take, Read, NoRunState, NoContext and Write are internal (204 section 4.7); the answer comes when the request is recorded, never when the run has ended; the StartedRun of Driven may be dropped; a given-up run answers with the status cancelled; before it answers Finished the engine may write the unchanged state of a finished run that had kept its marker once more, which removes the marker and changes nothing of the run (204 CA6.3; 013 B6); cancel is there on an engine with a checker, as the engine of the daemon is (204 DC1); no contract changes.
- **300:** From 204 design 2: nothing new is wired: Engine::new is unchanged and pero_wrapper::Launcher answers request_stop through the body of the trait; the daemon handles the termination signal and never sets it to ignored, because a wrapper inherits an ignored signal until it installs its own handling, and a stop request that arrives in that window would be lost without a trace (204 EN4, KL1; 120 R3; reasoned by design review 1 of 204, not tested).

For the main session, beside the rows:

- **205** is merged, and the task branch holds it. **206:** 204 adds no member to `Engine`, so neither changes anything for the other (section 8).
- **No contracts task is needed.**
- **No follow-up row is proposed.** Design review 1 rejected `2NN-engine-cancel-check-cases`: its cases are the cases 88 to 91 of this task.
- **One frozen file of 203 changes**, by the ruling of design review 1 in the form of section 9: `tests/acceptance/tests/engine_adopt/adopting.rs`.

## 12. Split

The task is not split, and it proposes no follow-up row. Its size: about 700 lines of product code (`cancel` and the errors about 250, the list about 80, the run task and the closes about 320, `adopt` and the launcher seam about 50), about 350 of unit tests, and about 2 600 of acceptance tests in two new targets, for 80 cases in the test process and 3 with a real wrapper. That is somewhat more than 203, over one concern; the counts are estimates.

Design review 1 agreed that a split would only lengthen the critical path, because 208, 212 and 304 each need a different part of the task. The cases that iteration 2 adds are about 500 lines of tests, and add no product code but the rule for an `always` entry (HK11), the end of an entry's start (HK2) and EN9.

Should code review not converge, the cut that design review 1 names is the part “a run that no run task drives”: CA5 to CA7 in part, 5.8, 5.9 and AP4, with the cases 38 to 49, 97 to 99 and 35 (a) in part. It would become a task `2NN` of its own that depends on the rest of 204, and 208 and 212 would wait for it. It is not proposed now.

## 13. How it is tested

### 13.1 Two targets

- `tests/acceptance/tests/engine_cancel/`: in the test process, with stand-ins. Its module `support` is the frozen file `tests/acceptance/tests/engine_core/support.rs`, taken in unchanged with `#[path]` and `#[allow(dead_code)]` on that one `mod` line, never copied.
- `tests/acceptance/tests/engine_cancel_real/`: with a real wrapper. Its module `support` is the frozen file `tests/acceptance/tests/engine_core_real/support.rs`, taken in the same way.

The acceptance test author adds these two folders and makes the change of section 9. Nothing else under `tests/acceptance/` changes: no file of the harness in `src/`, no entry of `Cargo.toml`, no file of another target.

### 13.2 The harness of `engine_cancel`

- TC1. Every await of a test goes through `pero_acceptance::within`, directly or through a function of the frozen support file or of the kit of the target. No test uses the polling helper of the harness, and none sleeps. So no case can only hang.
- TC2. The kit of the target adds what the frozen file lacks, from its public items. The frozen kits `tests/acceptance/tests/engine_hooks/kit.rs`, `tests/acceptance/tests/engine_adopt/kit.rs` and `tests/acceptance/tests/engine_check/kit.rs` may be taken in with `#[path]`, unchanged and never copied, for what they already have (the workflows, the recording history, the earlier runs, the seeding, the scripted checker with its instructions, its `answer` and the wait for a held check, and the end of an attempt by its number), but their launchers and their engines are used in no case of this target: each of those engines has the recording launcher, whose stop fails the fixture (TC3.1). The bench of the hooks kit and the kit of the adopt kit each give their fixture and their recording history as public members, so a case builds its engine on that fixture with the launcher of this target's kit. The probe of section 7 took the three kits in beside the support file in one target and built engines that way.
- TC2a. **The checker of the cases 88 to 91** is the scripted checker of the check kit, `Scripted::new(&fixture, instructions)`, given to the engine of this target's kit with `with_checker`. A check that is *held* stays pending until the test gives its answer; “the check of `x` is held” is awaited with the function `held` of that kit. No file of a check needs to exist. In every other case the engine has no checker, and no workflow has a `check`.
- TC3. **The launcher of the kit** stands around the recording launcher of the fixture. It differs from the launchers of the frozen kits in four points, and every case of this target uses it:
  1. `StartedAttempt::stopper()` of what it starts returns a `StopFn` of the kit, which records the stop in a list of the kit and answers what the case scripted (`Ok(StopRequest::Sent)` unless told otherwise). It never passes the call on to the recording launcher: the fixture of the frozen file fails, when it is dropped, every test whose list of events holds a stop (200 Y2).
  2. It overrides `StepLauncher::request_stop`: the call is recorded with its process in the list of the kit and answers what the case scripted. The body of the trait, which would ask the operating system about a made-up process, is reached by no case of this target.
  3. It answers `is_alive` from a script, by process: alive, gone, unknown, and counts the questions, as 203 TA5 says.
  4. It can end the wait of a key with a chosen answer: the exit status 0, an exit by a signal with a number that the case names, or an error of the wait; and it can hold back the answer of a `start` of a key until the test releases it, with the started attempt or with a refusal (`StartError`), as the case says.
- TC4. **The order of stops and writes.** Every record of the kit's list notes how many events the list of the fixture held at that moment, so that a test can read the stops and the events of the fixture as one list. The names in `test-cases.md`: `stop k` for a call of the `StopFn` of the command `k`, `request_stop P` for a call of `StepLauncher::request_stop` with the process P.
- TC5. **The provider of the kit** stands around the recording provider and can hold back the answer of a `fetch` until the test releases it. It is how a case holds a start sequence before its open attempt.
- TC6. **The seeding** of a run as an earlier daemon left it is that of 203 TA3, through a `FileStore` value of its own that is dropped before the engine is used; a run state with the request is written that way.
- TC7. **After `cancel` has answered, the run task has not acted yet.** A case that expects a stop or a mark awaits an event of the turn (`seen`, or the kit's wait for a stop) before it ends an attempt, unless the case is about an attempt that ends before the turn.
- TC8. “An attempt ends with a result” is 202 TK4: the test writes the result as the wrapper would, with one rename, sets the clock and ends the wait. A result of a stopped command has `stop: requested`.
- TC9. “Nothing follows” is 203 TA7: the test waits for the last event that the case expects, gives the runtime 32 turns with `Fixture::settle`, and compares the two lists. “One wait of the watch passes” is 203 TA6.
- TC10. The gate is `Unlimited`, or the recording gate of the frozen file where a case names requests and permits. With the recording gate `run_again` and `step_again` show as `ask run` and `ask k`.
- TC11. Every secret value is made up and holds `not-real`. No case depends on a permission that root ignores. Only the workflows of the cases 88 to 91 have a `check` (TC2a), and no case resumes or reruns a run.
- TC12. A tree with unfinished code of this crate runs `cargo test -p pero-engine --lib` and the engine targets only (200 Q6), each under a time limit. The target with real wrappers runs in a command of its own, only after the in-process target is green on that tree, under a time limit of ten minutes at least, and is never interrupted (200 Q7).

### 13.3 Real processes

- TX1. 200 Q1 to Q7 and 203 TA11 to TA13 hold for `engine_cancel_real`. A test waits for a state that a real process brings with `poll_until`, and for a future with `within`.
- TX2. **What the product may signal.** In every case the one process that the product is asked to signal is the wrapper of an attempt that the test itself caused to start through the launcher of the sandbox and that is still held: by the run task of the engine of the test (cases 64 and 65), or by the test, which holds its `StartedStep` until `wait_wrapper` (case 66). This is 120 X3. No test sends a signal itself.
- TX3. Every command of a test ends by itself within 30 seconds, also when the test fails and nothing stops it (120 X5): a loop counts its turns.
- TX4. The wrapper has the clock file of the sandbox, the engine a `ManualClock`. The grace passes only when the test moves the clock of the sandbox. A test moves it at every poll that finds the run unfinished, as the frozen case 72 of `engine_core_real` does, and asserts nothing about how many moves that takes.
- TX5. Where the signal that ended a command depends on how fast the machine is, the case says which signals it accepts.
- TX6. The kit may take in `tests/acceptance/tests/engine_adopt_real/kit.rs` with `#[path]`, unchanged, for the seeding and the start of a wrapper.

### 13.4 Unit tests

The developer's, in `pero-engine`: the list with its three places and the take-back; the order of two writes of the run state with a store that gives way; the last look against a `cancel`; a `cancel` that waits for an `adopt` or another `cancel` of the same run, with a store whose reads give way; the tie at `Gate::run`; `cancel` on an engine on which every `with_…` method was called; the texts of `CancelError`, and `Take` with a store that refuses `take_run`; the unit tests of `adopt.rs` that named AD6. `test-cases.md` lists them after the acceptance cases. Until `209-engine-unit-bench-bound` is merged, a unit test that waits on a stand-in hangs when it fails, so every run of the unit tests of the crate is started under a time limit.

## 14. Files and dependencies

The task owns `pero-engine`. It may touch:

- `crates/pero-engine/Cargo.toml`: the features `macros` and `sync` of `tokio` under `[dependencies]`.
- `crates/pero-engine/src/`: a new `cancel.rs`; `held.rs`, `engine.rs`, `run.rs`, `run/close.rs`, `adopt.rs`, `pending.rs`, `watch.rs`, `error.rs`, `launch.rs`, `lib.rs`; and the unit tests there.
- `tasks/204-engine-cancel/notes.md`.

The acceptance test author: the two new folders of 13.1 and the change of section 9.

No new dependency. Under `[dependencies]`, `tokio` gets the feature `sync`, which 200 section 10 lists for this crate (`tokio::sync::Mutex` orders the writes of one run state, and `tokio::sync::Notify` wakes a run task), and the feature `macros`, which that section allows (`tokio::select!`, for the waits that a request ends); on main that line has `rt` alone. The line becomes `tokio = { workspace = true, features = ["macros", "rt", "sync"] }`; the line under `[dev-dependencies]` stays as it is. All of it is part of the `tokio` that the workspace builds already, `tokio-macros` included, which the tests of this crate use today; `Cargo.lock` does not change, and the probe built with `--locked`. `time`, `process`, `signal`, `fs`, `net`, `io-util`, `rt-multi-thread` and `full` stay off.

Nothing is needed in another crate.

## 15. Known limits

- KL1. **A stop request is made once.** When it answers an error, or the wrapper does not act on it, nothing repeats it: a second `cancel` records nothing and stops nothing. The attempt then runs to its own end or its timeout.
- KL2. **An entry of the cancel close cannot be stopped through Pero** (HK6): not by a second cancel and not by a restart of the daemon. It ends by its timeout at the latest. The same rule lets an `always` entry of a close that the cancel cut short run to its end when the daemon died, or the run broke, before its stop went out (HK11).
- KL3. **A command that must be settled and cannot be asked about** holds the run open for the whole of `lost_after(timeout, grace)`, counted from the first look of the settle and not from the loss, which can be days old: the engine compares no two readings of the clock (203 WA4).
- KL4. **A start sequence that hangs holds the cancel** of its run (200 K7): nothing is stopped until the lookup, the provider or the launch has answered. `cancel` itself answers.
- KL5. **A run that is given up is written `cancelled` while a wrapper of it may still run** (GU6): 200 C7 is not held for it. Such a wrapper writes only its result and its log, into a run that nothing reads for a state any more.
- KL6. **A run whose run state or context is missing or does not read cannot be cancelled**: `cancel` answers a typed error and the marker stays. No command of the engine ends such a run.
- KL7. **A run of a space that is not configured is reached by no API command**, so only a request that was recorded earlier cancels it (AP3), or a call of `Engine::cancel` that 212 may make (assumption A4).
- KL8. **The process of a stop request by its state** is looked at and then signalled: between the two its id could be given to another process. This is the window that `pero_wrapper::request_stop` documents; a `StopFn` has none.
- KL9. **A lost step in a cancelled run** can hide a command that still runs when its wrapper was killed (203 K11): the settle sees the wrapper, not the group.
- KL10. **A cancel waits for a check** that is under way, up to `CHECK_TIME_LIMIT`, before it stops anything, and `cancelled` waits for one check after another (XC5).
- KL11. **A command whose open attempt is written is launched although the run has the request** (TR6, HK2), and is stopped at once; its command can start and receive the termination signal. A start that has not written its open attempt is ended instead (TR5).
- KL12. **A gate that does not answer `run_again` or `step_again` holds the cancel.** Nothing of the turn is made before `Gate::run_again` has answered, and `cancelled` is not written while an open attempt waits for its `Gate::step_again` (RS2, HO1). 203 asks a gate to answer both without the wait of a new run, and `Unlimited` does.
- KL13. **An entry of a hook or notification list can read `waiting` in a cancelled run** (HO7): it never started. Nothing of the first version starts it later.
- KL14. **A watched attempt whose wrapper the stop request ended before it started the command reads `lost`**, not `stopped` (EN4): the daemon that asked is not the parent of that wrapper.

## 16. Assumptions

The full entries, with the choices, what each costs and what the acceptance tests freeze, are in `docs/open-questions.md` under `## 204-engine-cancel`. Four are for the person: A1 to A4.

- A1. `always` runs for a cancelled run, told `cancelled`; not for a run that was cancelled as a queued run. An `always` command that runs when the cancel arrives is stopped and is not run again. An entry of the cancel close cannot be stopped by a second cancel, and no `always` entry is stopped after a restart of the daemon (D9, D17, HK1, HK4 to HK6, HK10, HK11).
- A2. A cancelled run says nothing, also after it notified `failed`; no `recovered` follows from it, and the next failure of the workflow notifies `failed` again (D10, HK8).
- A3. A run whose workflow copy or step states cannot be taken up is given up and written `cancelled` at once (D12, 5.9).
- A4. Nothing cancels a run of a space that is not configured by itself; the engine can, when 212 or a later command asks (KL7).
- A5. The state of 200 C5 is `failed` with the reason `stopped` and a fixed detail (D6, EN4).
- A6. After the request, a step that did not run is `not_run` with the reason `cancelled`, also when a step that it needs failed after the request (D7, EN6).
- A7. The request is acted on at the next turn of the run task and not inside a sequence (D3, TR4).
- A8. A stop request that fails is not repeated (KL1).
- A9. The answer of a given-up run carries the status `cancelled` in the summary of the API (4.7).
- A10. `cancel` waits for an `adopt` or another `cancel` of the same run that is under way, and does not answer an error (CA4).
- A11. The start of a hook or notification entry is ended at the request as the start of a step is; the entry then reads `waiting` with no attempt in the cancelled run (D18, HK2, HO7).
- A12. A watched attempt that was asked to stop and whose wrapper is gone without a result is `lost`, not `stopped` (EN4, KL14).
- A13. A launch that fails after the request makes its step `failed`; it does not wait for a retry (EN9).
- A14. The request does not end the wait at `Gate::run_again`, and no request to `Gate::step_again` is dropped for it (RS2, ST1, KL12).

## 17. Verified and not verified

Verified by the probe of section 7, on macOS only, in iteration 2 on the task branch with main at 1133b0d: the shape with six type parameters compiles beside the nine frozen engine targets; eight of them pass unchanged and the ninth, `engine_adopt`, fails in case 7 alone; the three frozen kits are taken in beside the frozen support file in one target; in the prototype a running step is stopped once and the rest is marked, a queued run leaves `Gate::run`, a resting run is driven again with the permit it kept and without a second request to the gate, a wrapper that the termination signal ended without a result gives `stopped`, a step that waits for its retry becomes `failed`, `always` runs told `cancelled` while the other hooks do not, nothing is stopped or marked while a check is held, an attempt whose check fails after the request is `failed` with no wait for a retry, two attempts that have ended are checked one after another before `cancelled`, `cancel` is there on an engine with none of its six type parameters at its default, and a run that is found with the request and an `always` entry with an open attempt watches that entry to its end without a stop request, while an open entry of `on_success` is asked to stop once (two cells of the table of HK12).

Not built in the prototype, so shown by no run. Of what iteration 2 added: the other cells of the table of HK12 (an `always` entry with a state and no attempt, a lost one, and the entries of the other lists that stay `waiting`); the end of an entry's start (HK2 as D18 has it: the prototype launches an entry whose first state is written); EN9; the watched attempt of EN4 that reads `lost`; the stop before the answer of `Gate::step_again` (ST2.2, RS3); 202 CU1 in a cancelling run (HK9); the look under the order of the writes (RQ5 as it now stands). Of iteration 1, still: EN8 (200 C5 for an entry); AP4 (`adopt` gives a run up); the exception of HO2 (the prototype settles every lost step); RS3 in full (the prototype's take-up still asks for steps and waits for retries, and drops them at the turn); the tie of QR1; CA3 for a refused last write; EN5's “`is_alive` is not asked”; HO4; `CancelError::NotActive`; GU for a run that rested.

Not run: anything on Linux; `cargo clippy` and `cargo fmt` on the prototype; the unit tests of `pero-engine` against the prototype; the whole acceptance crate; `scripts/check.sh`.

Not verified by anybody: the three cases with a real wrapper, of which nothing was prototyped; the cases 93, 94 and 96 to 104 and most forms of the cases 92 and 95, which rest on statements that the prototype does not build; that `cancel` of a driven run completes without giving way in the product code (CA8: design review 1 measured the two calls of the probe, not the method); the sentence of the row of 300 on an ignored termination signal, which design review 1 reasoned and did not test; Linux, where design review 1 saw the early end of EN4 on macOS only; the counts of section 12, which are estimates. The code of 206 was read for its pattern and its unit case alone.
