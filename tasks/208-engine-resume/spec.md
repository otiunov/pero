# 208-engine-resume: specification

Design iteration 2, after design review 1 (`design-review-1.md`): `notes.md` names, for every finding of it, the statement and the case that answer it. Crate: `pero-engine`. The test cases are in `test-cases.md`, the open questions in `docs/open-questions.md` under `## 208-engine-resume`, and what the designer ran and what was only read in `notes.md`. The task branch holds main at 6495c0f, with 200 to 207 (section 8). No statement and no case of iteration 1 has a new number; what iteration 2 adds has numbers of its own: D14, WD7, GP5, RC9, KL15 and KL16, and the cases 81 to 88.

Words used below. A *command* of a run is a step or an entry of a hook or notification list (202). An attempt is *open* when it has no `ended_at`. A step is *closed* when its status is `success`, `failed`, `not_run`, `reused` or `lost`. *The list* is the engine's list of held runs (203 RG1); a run in it is *driven* (a run task of this engine drives it), *resting* (203 RG3) or *being taken up* (204 CA1). *The request* is a `RunRequest` of the kind `resume` in `RunState::requests`; a *cancel request* is one of the kind `cancel`. A *resumed run* is a run whose state holds at least one request. *R* of a run task is the number of requests, which are the resume requests alone, in the run state with which that run task begins; a cancel request does not count. A step is *written back* when a resume wrote it as WR1 says.

## 1. Scope

The row of the board: the resume of a run that needs attention: the request in the run state; the lost steps started again as new attempts on the caller's responsibility, after the question about the old process; the steps that wait for a retry or for a restart after a loss taken up; the run taken from the list with its run permit; the closes and the notification of a resumed run; a resume that meets a cancel, a close or another resume.

In scope:

- One method, `Engine::resume`, with its answer and its error type, for a run that rests in this engine and for a run that needs attention on disk and that no run task drives.
- On whose word a lost step starts again, and what the engine asks before it does.
- What the call writes, in which order, and what a daemon that dies between two of those writes leaves behind.
- The run permit and the step permits of a resumed run.
- The hooks and the notification of the closes of a resumed run.
- A resume against a run with a cancel request, a run that a run task still drives, a finished run and a run that is not known; two resumes at once; a call whose future is dropped.
- What a resume does with a rerun that has reused steps (207).

Out of scope:

- The API command `run_resume`, the check of the caller's level and the texts of its answers: 304. The engine writes no audit event (AU1).
- The gate that counts (211), the recovery at the start of the daemon (212), the rerun (207), the cancel (204).
- A resume of a run that a run task still drives (assumption A1), and a look for a result that a lost attempt wrote late (assumption A2).
- A cancel that stops or waits for the old attempt of a step that a resume wrote back: the cancel of 204 is not changed (D14, KL15).
- Any change of a contract: the request, the run state and the answer of the API exist (012 C19, 013).
- Nothing of the second or third wave.

## 2. What is merged and what this design rests on

Main at 6495c0f, as read and as run by the probes of section 7 (that of design 1 on a2f0d1e, before 207; that of design 2 on 6495c0f):

- `Engine<S, P, L, G = Unlimited, H = NoHistory, C = NoChecker>` with the ten members `store`, `spaces`, `secrets`, `launcher`, `gate`, `history`, `checker`, `clock`, `settings` and `held`. `adopt` and `cancel` are each in an `impl` block with all six parameters.
- `held.rs`: the three places of a run in the list; `Hold::take` notes a run that is not in the list as being taken up; `Hold::take_back` takes a resting run out of its rest, hands its run permit back without its type and leaves the run in the list as being taken up; `Hold::rest` puts a run to rest with a permit; a `Hold` that is dropped takes its run out of the list. The list wakes a call that waits for a change.
- `Engine::spawn(plan, hold, kept)` starts the run task of a run from its documents. A run task that begins with a status other than `queued` uses the kept run permit when it is given one and asks `Gate::run_again` otherwise (203 TU1, 204 RS1, RS2), and then makes the take-up of 203 TU2 to TU7.
- The take-up starts every step that reads `waiting_for_retry` through its wait `Clock::sleep_until(retry_at)` (203 TU6), in a run that does not need attention. A step that the daemon restarts by itself after a loss is written `waiting_for_retry` with `retry_at` equal to the `ended_at` of the lost attempt (203 LS3, LS5). The daemon writes that only after a loss that is certain: `is_alive` answered `Ok(false)` (203 LS1, LS2).
- A cancel asks a command to stop and settles it only while its state reads `lost` (`Driver::is_unsettled`; 204 ST2.4, HO1, MK1, RS4, its frozen case 30, and ruling 1 of code review 1 of 204, which reads 204 HO2 and ST2.3 so). A step that reads `waiting_for_retry` is written `failed` and holds nothing back.
- An entry of a close is due when it has no state or no attempt (203 CT1). A notification is decided with the look-back over the run list (202 NF4, HS3), unless its list has fired (203 CT3) or the run task did not bring the run to its attention close (203 CT5).
- The contracts: `RunRequestKind::Resume`; `RunState::requests`; 012 C19 (a run that runs again after a resume has the status `running` and the request); 012 A19 (a resume is no audit event, the run state names who did it); 013 for `run_resume` (answer `RunResponse { run: RunSummary }`; `not_found`; `conflict` when the status is not `needs_attention`; B6). `RunSummary` has no member that says a run was resumed.
- 159 RE2 (frozen from 016 B32): the command needs no record of the workflow, and a run of a deleted workflow is resumed.

## 3. Decisions

| # | Decision | Follows from |
| --- | --- | --- |
| D1 | **One method, `Engine::resume(run, by)`, answered with the `StartedRun` of the run task that it started.** It answers when the request is in the run state on disk, and waits for no step. No member is added to `Engine`. | 013 B6 (a success has recorded its effect before the answer; it does not wait for a run or a step); 200 section 8, the four rules; the style of `Engine::cancel` (204 D1, D15) |
| D2 | **Only a run that no run task drives is resumed:** one that rests in the list, or one that needs attention on disk and is not in the list. A run that needs attention while a run task still works on it (another attempt runs, its attention close runs) is refused with `NotAtRest`. Assumption A1, a question for the person. | Concept, “The run waits for one of two commands”; 202 design review 1, F7; 013 B6; 204 D2 (one writer of the run state at a time). The alternatives are weighed below the table |
| D3 | **A lost step starts again on the word of the caller alone.** The engine asks one thing first, `StepLauncher::is_alive` of the process that the lost attempt names, and refuses only when it answers that the wrapper lives. A lost attempt without a process, and one whose question answers an error, is started again. Assumption A2, a question for the person. | Concept, “resume, which runs that step again on the caller’s responsibility”; the row; 203 K3, K11; 207 BA6 (the same question with the same three answers) |
| D4 | **The call writes each lost step as the restart of 203 LS3, and then the run state once:** the step `waiting_for_retry` with `retry_at` equal to the `ended_at` of its lost attempt and its attempts kept, the run `running` with the request. No new document and no new state on disk: a resume is the restart that the daemon makes by itself for a step that is safe to restart, made on the caller's word. | 203 LS3, LS5, TU6; 012 C19; `CLAUDE.md`, “Every state file has exactly one writer”; 203 TU10 (a death leaves a state of the tables) |
| D5 | **The steps are written before the run state.** So a run that reads `running` never holds a `lost` step that the resume found, and a daemon that dies between two writes leaves a run that still needs attention, whose steps a later resume completes. | 203 TU2 (a running run with a lost step is written `needs_attention` at a take-up); section 6.3 |
| D6 | **The run task of a resumed run is the run task of every run,** started through `Engine::spawn`; nothing of the take-up changes. A run that rested keeps its run permit through `Hold::take_back` of 204, and no second way out of the list is added. | The row (204 section 7, CA5); 203 RG4; 204 RS1 |
| D7 | **A run whose state holds a cancel request is never resumed:** `CancelRequested`. A cancel of a resumed run is the cancel of 204, unchanged: a step that was written back and has not started becomes `failed` (204 MK1), so the question of the row about a step that waits with its attempts kept does not arise. | 204 RQ6, TR3, MK1; 200 C7 |
| D8 | **`on_failure` runs once more for every resume, in the next close that runs that list:** an entry of `on_failure` is due when its state has at most R attempts. Every other list keeps 203 CT1. Assumption A3, a question for the person. | Concept, “Entering this status fires the failure hook” and “The on_success, on_failure and always hooks run every time”; `CLAUDE.md`, “Hooks run every time”; 202 section 8 (“203”); 202 code review 1, finding 4 |
| D9 | **For the notification of a resumed run the state before is `failing`, with no look-back.** A close that says `failing` fires nothing. A close that says `ok` fires `recovered`, unless a later run of the workflow has spoken since: the engine looks ahead through the run list for that. Assumption A4, a question for the person. | Concept, “Notifications are a separate notify block that fires on a state change”; 202 NF4, HS3; the row (“weighed against a later run that already recovered”) |
| D10 | **A call that was polled once runs to its end also when its future is dropped.** Its work is done in a task of its own, and the call awaits that task. | 204 code review 1, P3 number 1; 013 B6 |
| D11 | **A refused call writes nothing** but what a refused write left (WR5), and removes no marker, also not that of a finished run (unlike 204 CA6.3). | 013 B6 |
| D12 | **A resume adds nothing to a rerun and needs nothing of it.** A reused step is closed; the links of 207 LK1 are made by the run task, as for every run. | The row (207 design 1); 207 NR8, LK1 |
| D13 | **The task is not split** (section 11). | `CLAUDE.md`, “A task fits one pull request” |
| D14 | **From the first write of a resume on, the loss of a step that it writes back counts as certain,** whatever the question answered and also when nothing could be asked. So a cancel that follows neither asks the wrapper of the lost attempt to stop nor waits for it: it writes the step `failed`, as 204 does for every step that waits for its restart. The run task of 204 and its frozen cases are untouched. Part of assumption A2, a question for the person. | Concept, “resume, which runs that step again on the caller’s responsibility”; 203 LS1, LS2; 204 MK1, HO1 and ruling 1 of its code review 1; design review 1, F1 |

**D2, weighed.** Three ways were looked at for a run that needs attention and is still driven. (a) *Record the request in the shared run state and let the run task act on it at its last look, in the place of its rest.* The request would be on disk with the status `needs_attention` until the run task gets there, which can be hours when another step runs. A daemon that dies in between leaves a state that cannot be told from that of a run that was resumed earlier and came to need attention again: both read `needs_attention` with a resume request. So an adoption could not know whether the request is still owed, and a resume that was answered with a success would be lost without a trace, against 013 B6. Closing that needs a new member of the run state, which is a contracts task. (b) *Wait inside the call until the run rests.* The call could then take as long as a step, against 013 B6 (“it does not wait for a run or a step to finish”). (c) *Refuse.* Nothing is recorded, the caller learns why and asks again. (c) is taken. Its price is KL1.

**D8, weighed.** 202 section 8 proposed the rule “due when none of its attempts started after the last resume request”. It compares two times of the clock, and one step of the system clock backwards between the attention close and the resume makes the earlier attempt look later than the request: the failure hook of the resumed run would then be passed over, with no second fault needed. The count needs no clock. Its own weak point needs two faults (KL8). Writing the entries back to `waiting` in the call was looked at as well: it adds one write for every entry to the call, and a daemon that dies between those writes and the write of the run state would run the hook once more for a run that was never resumed.

**D9, weighed.** Without the look ahead a run that is resumed after a later run of the workflow has already succeeded would send `recovered` a second time, and after a later run has failed it would send `recovered` for a workflow whose newest run says `failing`. With one run of a workflow at a time (the default, and 203 A2: a run that needs attention keeps the place of its workflow) no later run can have spoken, the look ahead is one query, and the rule is exact. What it does not close with more runs at a time is KL6.

**D14, weighed.** In merged code the status `waiting_for_retry` after a loss says that the loss was certain (203 LS1, LS2), and the cancel of 204 settles a command only while it reads `lost`. WR1 writes that status also for a step that could not be asked about (WD3), so a cancel that follows a resume treats the old attempt as gone: no stop request, no question, no wait (design review 1, F1). Three ways were looked at. (a) *Say so, and pin it with cases:* the resume is the caller's word that the old attempt is gone, and from the first write of WR1 on every part of the engine reads it so. (b) *Make the cancel settle such a step:* the run task of 204 would have to ask about the lost attempt of a step that reads `waiting_for_retry`, which changes 204 ST2.4, HO1 and MK1 and its frozen case 30, in which exactly such a step holds nothing back. That is a task of its own, with a specification review of a frozen case. (c) *Mark in the step state that the loss was uncertain:* a new member of a state file, which is a contracts task, and the cancel change of (b) on top of it. (a) is taken. It does not contradict the concept: the new attempt of a resumed step already starts beside an old command that may still run (WD3, KL3, KL4), on the caller's responsibility, and a cancel that does not stop or wait for that old command adds no second risk of another kind. Its price is KL15, and the person sees it in A2.

## 4. Interface

Everything of 200 to 207 stays but what section 9 names. `Engine::new`, `with_gate`, `with_history` and `with_checker` keep their signatures, and `Engine` keeps its six type parameters and its ten members. No trait changes: `StepLauncher`, `Gate`, `ResultChecker` and the store traits are untouched.

### 4.1 Types of other crates that appear

`pero_contracts::api::{RunRef, RunSummary}`; `pero_contracts::state::{Actor, RunRequest, RunRequestKind, RunStatus, StepKey}`; `pero_contracts::StepId`; `pero_state::{ReadStateError, StorageError, WriteStateError}`; `pero_workflow::FileError`.

### 4.2 The engine

In a new `impl` block, in a new file `resume.rs`, with exactly the parameters and the bounds of the blocks of `adopt` and of `cancel` on main: all six type parameters of `Engine`, none left at its default.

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
    /// Resumes a run that needs attention: its lost steps start again as new attempts, on
    /// the responsibility of `by`. Must be called on the local runtime. It answers when the
    /// request is in the run state, and waits for no step, no hook and not for the end of
    /// the run. A call that was polled once runs to its end also when its future is dropped.
    pub async fn resume(&self, run: &RunRef, by: Actor) -> Result<StartedRun, ResumeError>;
}
```

`StartedRun` is the type of 200: `summary()`, `run_ref()` and `end()`; dropping it leaves the run task running. The summary of the answer is `RunSummary::new` of the run state that the call wrote and of the context of the run: the status `running`, no `ended_at`, `cancel_requested: false`. `ResumeError` is exported from the crate root.

### 4.3 Errors

`RunError`, `StartRunError`, `StepStartError`, `AdoptError` and `CancelError` are unchanged. One new enum, in `error.rs`, with every cause boxed:

```rust
/// Why a run was not resumed.
#[derive(Debug, thiserror::Error)]
pub enum ResumeError {
    /// The store has no such run.
    #[error("the run {} is not known", .run.run_id)]
    NotFound { run: RunRef },
    /// The run does not need attention.
    #[error("the run {} has the status {status} and does not need attention", .run.run_id)]
    NotWaiting { run: RunRef, status: RunStatus },
    /// The run needs attention and its state holds a cancel request.
    #[error("the run {} has a cancel request and cannot be resumed", .run.run_id)]
    CancelRequested { run: RunRef },
    /// The run needs attention and a run task of this engine still works on it: an attempt
    /// of it runs, or its close runs.
    #[error("the run {} needs attention and is not at rest yet", .run.run_id)]
    NotAtRest { run: RunRef },
    /// The wrapper of the lost attempt of a step still runs.
    #[error("the wrapper of the lost step {step} of the run {} still runs", .run.run_id)]
    StepAlive { run: RunRef, step: StepId },
    /// The run has a state that needs attention and no marker.
    #[error("the run {} needs attention and has no marker", .run.run_id)]
    NotActive { run: RunRef },
    /// The store could not take the run.
    #[error("cannot take the run {}", .run.run_id)]
    Take { run: RunRef, #[source] source: Box<StorageError> },
    /// The configuration has no space of the run.
    #[error("the space {} of the run {} is not known", .run.space, .run.run_id)]
    UnknownSpace { run: RunRef },
    /// A document of the run could not be read.
    #[error("cannot read the documents of the run {}", .run.run_id)]
    Read { run: RunRef, #[source] source: Box<ReadStateError> },
    /// The run has a marker and no run state.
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
    /// The store refused a write of the resume: that of a step state or that of the run state.
    #[error("cannot write the states of the run {}", .run.run_id)]
    Write { run: RunRef, #[source] source: Box<WriteStateError> },
    /// The task that did the work of the call ended without an answer.
    #[error("the resume of the run {} ended without an answer", .run.run_id)]
    Gone { run: RunRef },
}
```

`StepAlive` has the shape of `RerunError::StepAlive` of 207. As in 200, 4.6: a test never matches an error enum of the engine exhaustively.

### 4.4 What changes in what is merged

Nothing of a public signature. Inside the crate: the rule by which a close finds an entry due takes R (HF2); the notification of a close has a branch for R above 0 (NT3 to NT5); `notify.rs` gets the look ahead. `lib.rs` gets the module, the export and a paragraph of the crate documentation.

### 4.5 How 304 carries the answer

No contract changes. `run_resume` of 304 calls `engine.resume(&run, admitted.identity.actor())` and answers:

| Answer of the engine | Answer of the API |
| --- | --- |
| `Ok(started)` | `RunResponse { run: started.summary().clone() }`; 304 may drop the `StartedRun` |
| `Err(NotFound)` | `not_found`, with the message M2 of 159 |
| `Err(NotWaiting)` | `conflict`, with the message M10 of 159: `the run <run_id> of the workflow <workflow> does not need attention and cannot be resumed` |
| `Err(CancelRequested)`, `Err(NotAtRest)`, `Err(StepAlive)` | `conflict`, each with a message of 304 that names its cause, so that a caller can tell the three apart; the message of `NotAtRest` says that the call can be repeated when nothing of the run runs any more |
| `Err(NotActive)`, `Err(Take)`, `Err(UnknownSpace)`, `Err(Read)`, `Err(NoRunState)`, `Err(NoContext)`, `Err(Workflow)`, `Err(StepState)`, `Err(Write)`, `Err(Gone)` | `internal` |

013 names one cause of `conflict` for `run_resume`, a status that is not `needs_attention` (the row of `run_resume` in section 7 of its specification). The three further causes are a status that is `needs_attention` and a run that still cannot be resumed; `conflict` is the code of 013 for a command that the state of its object refuses. So the words of the contract are too narrow for what 304 answers, and a task of words in `pero-contracts` is needed, not optional: it names the three causes in the documentation of `run_resume` and of `RunResumeRequest` and in that row of 013 (section 10; assumption A11). No type changes, and 304 does not wait for it.

The stub of 159 records a resume of a run that needs attention and holds a cancel request (159 RE4, frozen), and the engine refuses it (RC1). So the answers of the daemon differ from those of the stub there, and 304 names the frozen cases of 159 that end with the stub (section 10).

013 B6 with these answers: every `Err` but `Write` and `Gone` has written nothing. Before `Err(Write)` a step can have been written back (WR5), and after `Err(Gone)` nothing is known; both are `internal`, after which 013 B6 lets a part of the effect be recorded. `Ok` is answered after the write of the run state.

## 5. Behaviour

The statements hold for a run that was started, rerun or adopted. Where a statement of 200 to 207 is named, it holds unchanged unless section 9 lists it.

### 5.1 `resume` and its answers

- RE1. `resume` looks for the run in the list: it is driven, resting, being taken up, or not in the list.
- RE2. **Being taken up** (an `adopt`, a `cancel` or another `resume` reads its documents). The call waits until the list changes and looks again (204 CA4). The call that holds the run answers after its store calls, so the wait ends.
- RE3. **Driven.** Nothing is written and nothing of the run task is touched. The call reads the run state that the engine holds for the run, inside the order of the writes of that run (204 RQ3), and answers with the first of these that holds:
  1. the status is not `needs_attention`: `Err(NotWaiting { run, status })`;
  2. the state holds a cancel request: `Err(CancelRequested)`;
  3. otherwise: `Err(NotAtRest)`.

  When the run task of that run has ended in the meantime (204 RQ5), the call answers none of the three and looks at the list again: the run now rests or has left the list.
- RE4. **Resting.** The run is taken out of its rest with `Hold::take_back`, together with its run permit, and is in the list as being taken up. Then RE6, where `take_run` answers `Owned`.
- RE5. **Not in the list.** The run is noted in the list as being taken up with `Hold::take`, before anything is awaited. Then RE6.
- RE6. **The take-up.** In this order; the first step that refuses ends the call, and nothing is written before step 10:
  1. `RunStore::take_run(run)`. An error is `Take`. `Leftover` is `NotFound`; the store has then removed the marker that a creation left, as it does for every caller.
  2. `RunStore::run_state(run)`. An error is `Read`. `Ok(None)` is `NotFound` after `NotActive`, and `NoRunState` after `Taken` or `Owned`.
  3. A status other than `needs_attention` is `NotWaiting { run, status }`, whatever `take_run` answered. Nothing is written, also not for a finished run that kept its marker (D11).
  4. A state that holds a cancel request is `CancelRequested`.
  5. When `take_run` answered `NotActive`: `NotActive`.
  6. When the space of the run is not configured: `UnknownSpace`.
  7. `RunStore::run_context(run)`. An error is `Read`, `Ok(None)` is `NoContext`.
  8. `RunStore::workflow_copy(context)` with `pero_workflow::check_bytes`: an error of the read is `Read`, which is also what the store answers for a copy whose bytes do not have the hash that the context names; a copy that has that hash and fails the check is `Workflow`. Then `RunStore::step_states(run)` with the check of 203 AD8: an error is `Read`, and a state that cannot be taken up is `StepState` with the first such command in the order of 203 AD8.
  9. The question of 5.2. A wrapper that lives is `StepAlive`.
  10. The writes of 5.3. A refused write is `Write`.
  11. The run task is started with `Engine::spawn` (UP1), the run is noted as driven, and the answer is `Ok(started)`.
- RE7. After an answer `Err`: a run that rested rests again, with its run permit, unless the answer is `NotFound` or `NotWaiting` with a finished status (`success`, `failed`, `cancelled`), after which it leaves the list and its permit is dropped. A resting run can only be answered so when its run state on disk was changed behind the engine. Every other run is not in the list. The engine removes no marker in `resume`: so after such a `NotWaiting` the run permit is dropped while the marker of the finished run stays on disk, until the next `adopt` or `cancel` of the run removes it (D11, KL9). With the file store a run that rests is never answered `NotFound`: the store answers `Owned` for a run that its value holds, without a look at the files, so a resting run whose `run.json` was removed is answered `NoRunState` and rests again. The branch for `NotFound` is there for a store that can lose a run that it holds.
- RE8. Until the call answers, the engine asked the store for what RE6 lists, each at most once, with one `write_step_state` for each lost step and one `write_run_state`, and for nothing else on behalf of the call. The call asks no gate, no provider and no history, looks up no working directory and does not read the workflow record (159 RE2). It calls the launcher for the question of 5.2 only. It waits for nothing but those store calls, the wait of RE2 and the order of the writes in RE3.
- RE9. **The answer and the run task are not ordered.** When `resume` answers `Ok`, the run task may already have asked the gate, written states and started attempts. The writes of 5.3 come before everything that the run task does. A caller that needs more of an order waits for an event of the run.
- RE10. Every clone of an engine shares the list, so `resume` on any clone finds the run (203 RG1).

### 5.2 On whose word

- WD1. A lost step starts again on the word of the caller, whom the request names (012, `RunState::requests`: “A resume request names who took the responsibility for running a lost step again”). The engine checks WD2 and nothing else.
- WD2. **The question.** Before anything is written: for every step of the workflow copy, in the order of the file, whose state has the status `lost` and whose last attempt has a `process`, the engine calls `StepLauncher::is_alive(process)` once. `Ok(true)` refuses the call with `StepAlive { run, step }` and that step; no later step is asked about, so of two such steps whose wrappers both live the first in the file is named. `Ok(false)` goes on. An error goes on as well and is logged at the level `warn`, with the run, the step and the number of the attempt.
- WD3. A lost step whose last attempt has no `process` is not asked about and starts again. A step that was recorded as lost by the time rule (203 WA4 to WA6) and whose last attempt has a process is asked about as WD2 says, and the question has its three answers now as well: an error, as it answered then, goes on; `Ok(false)` goes on; and `Ok(true)`, which it can answer now although it could not be answered then, refuses the call with `StepAlive`. This is the answer to 203 K3: such a step starts again on the caller's word unless the engine now learns that its wrapper lives, and its earlier command may still run (KL3, KL4).
- WD4. Nothing else is asked about: not a step that reads `waiting_for_retry` (its loss was certain when the daemon wrote it, 203 LS2, or its attempt ended with a result, or a resume wrote it back on the word of its caller, WD7), not a closed step, not an entry. A lost entry is settled by the run task before a close, as 203 TU5 and CT6 say. For a run without a lost step the call never calls `is_alive`.
- WD5. Every call asks anew. A refused call leaves no trace, and the next call asks about every step that is still `lost`.
- WD6. A result that a lost attempt wrote after it was recorded is not read: the attempt stays as it was recorded (200 T3), and the step runs again (KL2).
- WD7. **The word stands from the first write on.** From the write of WR1 on, the loss of a step that was written back counts as certain for every part of the engine, as that of a step that the daemon restarts by itself does (203 LS2): whether the question answered `Ok(false)`, answered an error, or could not be asked. Nothing in the state of the step says which of the three it was, and nothing asks about the process of its lost attempt again: not a later resume (WD4), not an adoption, not a cancel (RC9). This holds also where the write of WR2 did not follow (WR5, GP1): the step then reads `waiting_for_retry` in a run that needs attention and whose state names nobody who gave the word (KL15).

### 5.3 The writes

- WR1. **The steps.** Every step with the status `lost` is written once, in the order of the workflow file: the status `waiting_for_retry`, `retry_at` equal to the `ended_at` of its last attempt, and everything else unchanged: its attempts, its `invocation`, its other members. It is the document of 203 LS3. A lost state always has an ended last attempt (203 AD8), so `retry_at` is there.
- WR2. **The run.** Then the run state is written once: the status `running`, and `RunRequest { kind: RunRequestKind::Resume, by, at }` with `at` = `Clock::now()` at the end of `requests`. Nothing else of it changes: `started_at` stays, there is no `ended_at`, and earlier requests stay.
- WR3. The call writes nothing else: no step that reads `waiting_for_retry`, `waiting` or `running`, no closed step, no `reused` step, no entry, no context.
- WR4. Every write of WR1 comes before the write of WR2.
- WR5. **A refused write.** The answer is `Err(Write)`. What was written stays, nothing further is written, and the run rests again or leaves the list as RE7 says. Its state still reads `needs_attention` without the request, and the steps that were written back read `waiting_for_retry`: the state of 203 LS5, in which nothing starts. A later `resume` asks about the steps that are still `lost` (WD4), writes them, and writes the run state.
- WR6. A run that needs attention and has no lost step (one that WR5 or GP1 left) is resumed with the write of WR2 alone.
- WR7. Every successful resume adds one request, so the number of requests of a run is the number of its successful resumes.

### 5.4 The run task of a resumed run, and its permits

- UP1. The run task is that of every run (200; 203, 5.4), started with `tokio::task::spawn_local` through `Engine::spawn`, with the documents that the call read and wrote. It begins with the status `running`.
- PM1. **A run that rested** keeps its run permit: the run task gets the permit that `Hold::take_back` handed back, and neither `Gate::run` nor `Gate::run_again` is asked (204 RS1).
- PM2. **A run that was not in the list** asks `Gate::run_again` once, as every take-up of a run that is not `queued` does (203 TU1).
- UP2. Then the take-up of 203 TU2 to TU7, unchanged. No step is `lost`, so TU2 writes nothing. Every step that reads `waiting_for_retry` gets its wait, `Clock::sleep_until(retry_at)`, in the order of the file (TU6): for a step that the resume wrote back and for a step of 203 LS5 that moment has passed, and the gate is asked at once; a step that waited for its retry after a failure when the run came to need attention (201 HL1, HL2) waits until its `retry_at`, as in every run. Every step that is ready is asked for (TU7). An open attempt, which only a run from outside the list can have, is watched (TU4). A lost entry is settled (TU5).
- PM3. Every attempt that the run task starts asks `Gate::step` once, with the pool of its step (201 GT1). That holds for the new attempt of a step that was lost: the permit of its lost attempt was dropped when the loss was recorded (200 A8).
- UP3. The new attempt of such a step has the number of its attempts plus one, a new lookup of the working directory and new secrets, as 203 LS3 says. `retries.attempts` is not read for this start (203 LS6); after it 201 RT3 counts every attempt of the state, so a failure of the new attempt is retried only while the number of attempts is below `attempts`.
- UP4. Among the steps that read `waiting_for_retry`, and among the steps that are ready, the gate is asked in the order of the workflow file. Between the two groups no order is promised.
- UP5. From then on the run is a run like any other. It ends `success` or `failed` by its verdict (200 F1), with a finish close (202). A step that was `failed` or `not_run` when the resume arrived stays so, so a run with a failed step ends `failed`. A new loss brings it to need attention again (200 L1, 203 LS4), and a step whose attempt before the lost one was lost is not restarted by the daemon (203 LS2).
- PM4. A resumed run that comes to need attention again rests again with its run permit (203 RG3, RG4), and can be resumed or cancelled again.
- PM5. A call that is refused asks no gate, and a run that rested keeps its permit through the refusal (RE7).

### 5.5 A daemon that dies

- GP1. **Before the write of WR2.** The run reads `needs_attention` and holds no request of this call; some or all of its lost steps read `waiting_for_retry` with a `retry_at` that has passed. An adoption takes the run up as a run at rest: `Gate::run_again`, nothing of a step starts (203 TU6, TU9), its attention close finds what is due, and the run rests. The caller got no answer. A later `resume` completes the run as WR5 says.
- GP2. **After the write of WR2.** The run reads `running` with the request, and no step that the resume found reads `lost`. An adoption takes it up as every running run: the steps that read `waiting_for_retry` start by 203 TU6. Nothing of the resume is done again, and R is read from the run state (HF1).
- GP3. **Later.** Everything after WR2 is the work of a run task, and 203 TU10 holds for it.
- GP4. The call writes only documents that the daemon writes without a resume: the step of 203 LS3 and the run state of 200 O1 with one more request. So no death leaves a state outside the tables of 200 to 204.
- GP5. **What the state of GP1 and of WR5 shows.** The run needs attention, and no step of it reads `lost` when every lost step was written back. A close that runs in that state tells its commands the failed step as 202 CV2 says for the states as they read: the first step in the order of the file that reads `lost`, else the first that reads `failed`, else the empty text. So `PERO_FAILED_STEP` can be the empty text in the attention close that an adoption makes for such a run, or name a step other than the one that was lost. It takes two faults for a command to be told so: the state comes only from a write that the store refused or from a death of the daemon inside the call, a run that rests after a refused write runs no close, and the attention close of an adoption has an entry that is due only when the attention close before it was cut short as well (203 CT1, HF2, KL10). `run_show` shows a run that needs attention with a step that reads `waiting_for_retry`, whose `retry_at` has passed and whose last attempt has the reason `lost`, and with no resume request of that call. A resume ends the state (WR6), and the closes after it name the failed step as for every run.

### 5.6 Hooks

- HF1. R is read once, from the run state with which a run task begins: the number of its requests of the kind `resume`. A cancel request does not count, so a cancel changes no rule of this section. R does not change while that run task lives, because a driven run is not resumed (RE3).
- HF2. **Due.** An entry of the list `on_failure` is due in a close when it has no state, or its state has at most R attempts. An entry of every other list (`on_success`, `always`, `notify.failed`, `notify.recovered`) is due as 203 CT1 says: when it has no state or no attempt. With R = 0 this is 203 CT1 for every list.
- HF3. **The finish close of a resumed run that failed** runs the entries of `on_failure` once more, in the order of 202 CL5, and then those of `always`. For an entry that ran in the attention close the start writes no second `waiting` state (202 CE4); its attempt has the number of its attempts plus one and its own files `ATT(k, n)`; the two `running` writes hold every attempt and the `invocation` of the new one; the command is told `PERO_RUN_STATUS=failed` and the failed step as 202 says for that close.
- HF4. **A resumed run that comes to need attention again** runs the entries of `on_failure` once more in that attention close, told `needs_attention`. A run that is resumed twice and then fails has three attempts of each such entry.
- HF5. **A resumed run that succeeds** runs `on_success` and `always` (202 CL3). `on_failure` does not run, and its entries keep their attempts.
- HF6. **After a death in a close.** An entry of `on_failure` that got its attempt after the last resume has R + 1 attempts and is not due; one that has not is due. An open attempt of an entry is watched to its end (203 TU4) and counts.
- HF7. 202 CE7 and CU1 to CU3 are unchanged: the further attempt is a new run of the hook for a new close, never a retry of an attempt. The cancel close of a resumed run is that of 204: `always` alone.

### 5.7 The notification

- NT1. 203 CT3 stands first and unchanged: when an entry of the list of the event that can fire has a state in the run, the event has fired; the entries of that list that are due by 203 CT1 run, and nothing is read. So a resumed run that notified `failed` when it first needed attention runs no command of `notify.failed` again, whatever follows.
- NT2. 203 CT5 stands unchanged: an attention close of a run task that did not bring the run to that close decides nothing.
- NT3. **The state before.** Where 202 NF4 and 203 CT4 make the look-back, a run task with R above 0 does not make it: the state before is `failing`, because the run itself said so when it needed attention.
- NT4. So a close of such a run task that says `failing`, which is a finish close with the verdict `failed` and an attention close, fires nothing and does not ask the history.
- NT5. **The look ahead.** A finish close of such a run task with the verdict `success` fires `recovered` unless a later run of the workflow has spoken. The engine asks the history for the run list of the workflow from its newest run on, one run a page: `RunQuery { scope: RunScope::Workflow { space, workflow }, active_only: false, after, limit: 1 }`, first with `after: None`, then with the `next` of the answer before, at most `NOTIFY_LOOK_BACK` queries. For each answer, the first of these that holds:
  1. it holds a run that is this run, or one that comes after this run in the order of the list (`RunRef::list_order`): `recovered` fires;
  2. it holds a run that comes before this run in that order, which is a later run, and whose status says something (`success`, `failed` or `needs_attention`, 202 HS3): nothing fires, and one line is logged at the level `info`;
  3. the answer has no `next`, or its `next` does not come before this run in that order: `recovered` fires;
  4. otherwise the later run says nothing (`queued`, `running`, `cancelled`), or the page is empty: the next query.

  When `NOTIFY_LOOK_BACK` queries have decided nothing, nothing fires, and one line is logged at the level `warn`. When the history answers an error, nothing fires, and one line is logged at the level `warn` (202 HS5 for the look-back): what is not known never claims a recovery.

  Of an answer the engine reads the first run of its page and its `next`, and nothing else, as the look-back does (202 HS3). A page that the store cut short, and a page that names an address it could not list, are read in the same way: a cut page without a run is an empty page, which rule 4 follows through its `next`, and it is one of the queries; an address that the page names as not listed is no run of the page and is passed over, as a run that says nothing is, so a later run whose state does not read keeps no `recovered` back (KL16).
- NT6. With `NoHistory` the look ahead finds no later run, so a resumed run that succeeds fires `recovered`.
- NT7. `recovered` runs its list as 202 says for every run.
- NT8. A run task with R = 0 decides as 202 and 203 say. What later runs read of a resumed run is unchanged as well: its status (202 HS3).

### 5.8 A cancel, a close, another resume

- RC1. A run whose state holds a cancel request is never resumed (RE3.2, RE6.4): whether a run task cancels it at that moment, or the request was found on disk. Nothing is written, and the question of 5.2 is not asked.
- RC2. **A cancel after a resume.** A `cancel` that arrives while a `resume` takes the run up waits (204 CA4) and then finds what the resume left. After `Ok` the run is driven: the request of the cancel is recorded in its state (204 RQ1), its answer is `Cancel::Requested` with the status `running`, and the run task cancels the run as 204 says. A step that the resume wrote back and that has not started becomes `failed`, with no `retry_at`, and its last attempt keeps the reason `lost` (204 MK1, 201 CN3); the requests read the resume and then the cancel. What that cancel does not do for such a step is RC9. After a refused resume the run rests again, and the cancel takes it as 204 CA5 says.
- RC3. **A resume after a cancel.** A `resume` that arrives while a `cancel` takes a resting run up waits (RE2) and then answers `CancelRequested` while the run task cancels the run, and `NotWaiting` with `cancelled` afterwards.
- RC4. 204 MK1 stands as it is. A step that a resume wrote back reads `waiting_for_retry`, never `waiting` with attempts, so the branch of MK1 for a waiting step meets no step with attempts. The branch that it does meet, for a step that waits for its restart, writes the step `failed` and settles nothing, which narrows 200 C7 and C8 for a step whose loss was not certain (RC9, section 9).
- RC5. **Two resumes.** The second waits (RE2). When the first answered `Ok`, the second answers `NotWaiting` with `running`, and one request is recorded. When the first was refused, the second takes the run up itself and is answered on its own.
- RC6. **A close, or an attempt that still runs.** A `resume` of a run that needs attention while its attention close runs (202 design review 1, F7), while an attempt of another step still runs, or while the run task of its adoption has not come to rest, answers `NotAtRest`. The close and the attempts are not disturbed. When the run rests, a `resume` is answered as RE4 says.
- RC7. `adopt` of a run that a `resume` takes up or has resumed answers `Held` (203 RG5). A `resume` that arrives during an `adopt` waits (RE2) and is answered by what the adoption left.
- RC8. A `resume` never wakes a run task and never ends a wait of one. **The call never records through the shared run state of a driven run** (`held::Shared`), although the row of the board expected that (204 RQ3): a driven run is never resumed (D2), so of that shared state the call only reads, under its lock, to answer a refusal (RE3). The one write of the run state that it makes (WR2) is a plain write of the store, made while no run task of the run exists and while the list notes the run as being taken up, so no other writer of that state exists at that moment. The run task that follows begins with the state that was written, so every later write of the run state holds the request, which is what 204 RQ3 asks for, and the last look of 204 RQ5 is unchanged: a run task never finds a resume request at its last look, because none is recorded while it lives.
- RC9. **A cancel of a run with a step that was written back** (D14, WD7). Such a step reads `waiting_for_retry` with a lost last attempt, in one of three states of its run: the run reads `running` with the request and the new attempt has not started; the run rests in needs attention after a refused write (WR5); or the run was found on disk in the state of GP1. In each of them a cancel makes no stop request for the process of the lost attempt, asks no question about it, makes no wait of the watch for it, and writes the step `failed` with no `retry_at` and its attempts unchanged (204 MK1); the run is written `cancelled` as soon as the rest of 204 HO1 holds, at once when nothing else of the run is unsettled. That holds also when the lost attempt has no process, or has a process whose wrapper in fact still lives. Before the first write of WR1 the same cancel is that of 204, unchanged: a step that reads `lost` with a process is asked to stop once and the run waits until it is settled (204 HO2), and one without a process holds the run by the time rule (204 case 40). So the resume is the moment from which a cancel no longer stops or waits for the old attempt.

### 5.9 A call that is dropped

- DR1. A call that was polled once does everything that RE1 to RE7 say, also when its future is dropped before it answers: what it would have written is written, the run that it would have started is driven, and a run that it would have refused rests again or leaves the list as RE7 says. Only the answer is lost. So the list never loses a run that rests on disk with its permit, which is what a dropped `cancel` can do today (204 code review 1, P3 number 1).
- DR2. A future of `resume` that was never polled did nothing.
- DR3. When the task that does the work ends without an answer, because the runtime is shut down, the call answers `Err(Gone)`.

### 5.10 A rerun with reused steps

- RN1. A step with the status `reused` is closed. A resume never asks about it, never writes it and never starts it, and the run task of the resumed run reads it as a need that is met (203 TU8, 207 NR8, NR9).
- RN2. *Leans on 207, which is merged.* The run task of a resumed run makes the links of 207 LK1 as every run task does, after its run permit and before the take-up, and the check of 207 LK3 is made at every start of an attempt. Nothing of this task adds to it or repeats it. The run task of an adoption makes them as well, so a rerun that was adopted before it is resumed has its links already, and the run task of the resume changes none of them.
- RN3. A run that needs attention is no base of a rerun (207 BA3). A rerun that needs attention is resumed like every run; its context with `Trigger::Rerun` is untouched.

### 5.11 The record and the log

- AU1. The engine writes no audit event. The request in the run state is the record of who resumed the run and when (012 A19), and the context of the run is not written: `started_by` still names who started it.
- AU2. One line at the level `info` when the request is recorded, with the run, the workflow, the space and who resumed.
- AU3. The line of WD2 at the level `warn`, and the lines of NT5.
- AU4. No line holds a secret value. A name that a caller gave is written through the one-line form that the crate has for the log.

### 5.12 Time

- TM1. `Clock::now()` is read once by a call that comes to WR2, for `at`. A call that is refused before WR2 does not read the clock. `retry_at` of WR1 is copied from the state, not read from the clock.
- TM2. The call sleeps nowhere and compares no two readings of the clock. The run task of a resumed run makes the sleeps of every run task (UP2).

### 5.13 Discipline of the code

- DC1. `resume` is in an `impl` block with all six type parameters, so the engine of the daemon, which has a gate, a history and a checker, has it.
- DC2. `Engine` gets no member and no bound gets wider. `Engine::notify_failed` in `notice.rs` and `bare` of its tests, which name every member, are untouched.
- DC3. A resting run leaves the list in `resume.rs` through `Hold::take_back` alone. No second list, and no second way out of a rest.
- DC4. Outside tests no `unwrap`, `expect` or `panic`; the errors are typed, with boxed causes; nothing prints.
- DC5. The crate touches the file system in the places it did (205 DC1, 207 LK8). `resume.rs` goes through the store and the launcher seam only.
- DC6. No feature of `tokio` is added and no dependency (section 13).

## 6. The tables

### 6.1 A step, by its state when the resume arrives

For a run that is resumed. “Asked” is the question of WD2.

| State of the step | Asked | Written by the call | What the run task does | Never |
| --- | --- | --- | --- | --- |
| `lost`, its last attempt has a process | once; a wrapper that lives refuses the whole call, also when the loss was recorded by the time rule (WD3) | `waiting_for_retry`, `retry_at` = `ended_at` of the lost attempt, attempts kept (WR1) | its wait ends at once; `Gate::step`; a new attempt with the next number | started without the question; an attempt removed or changed |
| `lost`, its last attempt has no process | no | as the row above | as the row above | refused |
| `lost`, the question answers an error | once; logged | as the row above | as the row above | refused |
| `waiting_for_retry` after a loss (203 LS5; left by WR5 or GP1) | no | nothing | as the row above | asked; written again |
| any of the four rows above, once the step is written back, and a cancel arrives before its new attempt | no (RC9) | by the cancel of 204: `failed`, no `retry_at`, attempts kept | nothing of it starts | a stop request for the lost attempt; a wait for it |
| `waiting_for_retry` after a failure (201 HL1, HL2) | no | nothing | its wait until `retry_at`; `Gate::step`; a new attempt | started before its `retry_at` |
| `waiting`, its needs met | no | nothing | `Gate::step`; its first attempt (203 TU7) | |
| `waiting`, a need not met | no | nothing | starts when its needs are met; `not_run` when a step that it needs fails (200 N1) | |
| `running` with an open attempt (only in a run that was not in the list) | no | nothing | `Gate::step_again`; watched to its end (203 TU4) | stopped; started again |
| `success`, `failed`, `not_run`, `reused` | no | nothing | nothing; a `failed` step keeps the verdict `failed` | started again |

An entry of a hook or notification list is never asked about and never written by the call. The run task settles a lost one (203 CT6), watches an open one, and finds each due or not by HF2.

### 6.2 A run, by its state when the resume arrives

| State of the run | Answer of `resume` | What happens | The run afterwards |
| --- | --- | --- | --- |
| At rest in needs attention, in the list | `Ok` | taken back with its permit; the question; the writes; a run task | `running`, with the request |
| Needs attention on disk with its marker, not in the list | `Ok` | as the row above; the run task asks `Gate::run_again` | as the row above |
| Either of the two, and the wrapper of a lost step lives | `Err(StepAlive)` | nothing is written | unchanged; the first rests again |
| Needs attention, driven: an attempt of it runs, its attention close runs, or its adopted run task has not come to rest | `Err(NotAtRest)` | nothing | unchanged |
| Needs attention with a cancel request, driven or on disk | `Err(CancelRequested)` | nothing | unchanged; 204 cancels it |
| Being taken up by an `adopt`, a `cancel` or a `resume` | (the call waits) | answered by what that call left | |
| `queued` or `running`, driven or on disk | `Err(NotWaiting)` | nothing | unchanged |
| Finished | `Err(NotWaiting)` | nothing; a marker that was left stays (D11) | unchanged |
| Not known | `Err(NotFound)` | nothing | none |
| Needs attention on disk without a marker | `Err(NotActive)` | nothing | unchanged |
| Its space is not configured | `Err(UnknownSpace)` | nothing | unchanged; the marker stays |
| Its run state, context, workflow copy or step states are missing or do not read | `Err(NoRunState)`, `Err(NoContext)`, `Err(Workflow)`, `Err(StepState)`, `Err(Read)` | nothing is written | unchanged; the marker stays |
| The store refuses a write | `Err(Write)` | the steps written so far stay (WR5) | `needs_attention` without the request |

### 6.3 The order of the writes, and the gaps

1. The state of every lost step, `waiting_for_retry`, in the order of the workflow file (the call).
2. The run state, `running` with the request (the call).
3. Everything else is written by the run task: for each attempt the two `running` writes and its end, the entries of a close, the last write of the run.

| The daemon dies | What a restart finds | What it does |
| --- | --- | --- |
| before 1 | the run as it was | adopts it; it rests. A cancel asks the wrapper of a lost attempt to stop and settles it (204) |
| between two writes of 1, or between 1 and 2 | `needs_attention`, no request of this call; the steps that were written read `waiting_for_retry`, the others `lost` | adopts it; nothing starts; its attention close tells the failed step as GP5 says; it rests (GP1). A later resume writes the other steps and the run state. A cancel writes the steps that were written back `failed` and neither stops nor waits for their old attempts (RC9), and settles those that still read `lost` as 204 says |
| after 2, before the run task wrote | `running` with the request; no step of the resume reads `lost` | adopts it; the steps start through their waits (GP2). A cancel before a start: RC9 |
| later | a state of a run that runs | 203 TU10 |

## 7. The shape in the code, and the probe

What the design asks of the code, none of which a test of the acceptance crate can see:

- **`resume.rs`**, about 200 lines: the call, which starts its work with `tokio::task::spawn_local` on a clone of the engine and awaits that task (DR1; an error of the join is `Gone`); the loop over the four places of RE1, as `cancel.rs` has it; the take-up of RE6 in one function that either answers the documents of a run task or an error; and the code around it that starts the run task or puts the run back (RE7).
- **Nothing is awaited between the write of WR2 and `Engine::spawn`,** so no other call can see the run as being taken up with a state that already reads `running`.
- **`resume.rs` never records through `held::Shared`.** A developer who comes from `cancel.rs` will look for it, and the row of the board names it: `cancel` records its request in the shared run state of a driven run under its lock, because a run task writes that state at the same time. `resume` refuses every driven run, so of `held::Shared` it only reads, under that lock, the status and the requests for the refusals of RE3. Its write of the run state is `RunStore::write_run_state` called directly, while the `Hold` of the call notes the run as being taken up and no run task exists (RC8). Nothing is added to `held.rs`.
- **The cancel path is not touched** (D14, RC9). `Driver::is_unsettled` keeps asking for the status `lost`, so a step that a resume wrote back is not settled by a cancel; no code of this task makes that so, it is what the merged run task does with the document of WR1.
- **The run task** gets one value, R, when it begins (HF1), and the rule of HF2 takes it. The branch of NT3 to NT5 stands in `run/close.rs` between the rules of 203 CT3 and CT5, which come first, and the look-back, which a run task with R above 0 never reaches.
- **The look ahead** is a function beside the look-back in `notify.rs`, with the same bound.
- `held.rs`, `engine.rs`, `adopt.rs`, `cancel.rs`, `pending.rs`, `watch.rs`, `launch.rs` and `notice.rs` need no change, and neither do `rerun.rs` and `attempt.rs` as 207 leaves them.

**The probe of design 1.** The designer built a prototype of this shape in a scratch copy of the task branch (main at a2f0d1e, without 207) and ran it on macOS:

- the prototype in `pero-engine`: `resume.rs` as above, `ResumeError`, R in the run task with the rule of HF2, the branch of NT3 to NT5 and the look ahead;
- two probe targets beside the frozen ones, of 21 and of 25 cases, which take in the frozen files `tests/acceptance/tests/engine_core/support.rs`, `tests/acceptance/tests/engine_adopt/kit.rs` and `tests/acceptance/tests/engine_cancel/kit.rs` with `#[path]`, unchanged, and use the fixture, the launcher, the seeding and the recording history of the cancel kit; and 4 unit cases on the bench of the crate, whose store gives way where a test holds a call;
- all 50 passed. The seven frozen engine targets that run in the test process passed unchanged against the prototype: `engine_core` (72 tests), `engine_retries` (27), `engine_hooks` (64), `engine_adopt` (116), `engine_check` (48), `engine_cancel` (109) and `engine_notice` (56). The 146 unit tests of the crate passed unchanged.

**The probe of design 2.** The prototype was carried to the task branch as it is now (main at 6495c0f, with 207), with `StepAlive` in the shape of 4.3, and ran on macOS:

- the two probe targets of design 1 (21 and 25 cases) and the 4 unit probes passed on that tree, with one line of a probe changed for the new shape of `StepAlive`;
- a third probe target of 13 cases ran the cases 81 to 88 in every form, the two added assertions of case 28, case 49 in both forms, and the contrasts that section 16 names; all passed;
- the eight frozen engine targets that run in the test process passed unchanged against the prototype: `engine_core` (72 tests), `engine_retries` (27), `engine_hooks` (64), `engine_adopt` (116), `engine_check` (48), `engine_cancel` (109), `engine_notice` (56) and `engine_rerun` (75). The 166 unit tests of the crate passed unchanged;
- one fault was seeded in the scratch copy, resolution (b) of D14 without its own task: a run task that settles a step that waits for its restart after a loss. The probes of the cases 81 (a, b) and 82 (a, c) failed: three because the run did not end, and that of 82 (c) because `request_stop P1` was made. So did the frozen case 30 of `engine_cancel`, alone of its 109.

What the probes showed, and where they corrected what the designer had only read, is in section 16 and in `notes.md`. The targets with a real wrapper were not run, and nothing with a real wrapper was prototyped.

## 8. 207, which is merged

207 is merged (main at 6495c0f), and the task branch holds it: the developer of 208 builds on the tree as it is. For design 2 the designer read the merged code of 207 and ran the prototype of section 7 on that tree.

- **Statements that lean on what 207 added:** RN2 (the links of 207 LK1 and the check of 207 LK3, which the run task makes) and the shape of `StepAlive` (4.3), which is that of `RerunError::StepAlive { run: RunRef, step: StepId }` in `error.rs`. RN1 and RN3 held before 207 as well: a `reused` step is a need that is met since 203 TU8.
- **207 as it is merged,** from its code, and where the probe of design 2 ran it:
  - The links of 207 LK1 are made in `Driver::run` (`link_reused` in `run.rs`), after the run permit and directly before `take_up()`, whenever the run is not broken; a second pass changes nothing. So every run task that `Engine::spawn` starts makes the missing ones, also that of a run that rested and is resumed and that of an adoption, and `resume.rs` has nothing to do for RN2. The probe showed both: a rerun that is resumed from disk has its link when the new attempt starts, and a rerun that was adopted first has it after the adoption already.
  - The check of 207 LK3 (`check_reused_output` in `attempt.rs`) runs at every start of an attempt of a step, so also at the attempt that a resume starts: a resumed step that needs a reused step whose output is gone fails its start with the reason `start_failed`, is not launched, and the run ends `failed` (KL14; the probe showed it).
  - `Command` has a member `needs` that every place that builds a command must set. 208 builds no command: the run task builds them, as before.
  - A `reused` state is written once, at the creation of the run, and `ensure_output_dir` refuses a link at the place of an output. So a resume must never write or start a reused step. WR1 writes steps with the status `lost` alone, and the run task starts what the take-up of 203 starts, which is never a `reused` step (RN1; test case 48).
  - A run that needs attention is no base of a rerun (`RerunError::NotFinished`) until it is resumed or cancelled (RN3).
  - A new run is created only through `create_run` in `engine.rs`. 208 creates no run and does not edit `engine.rs`.
  - The crate has 166 unit tests on this tree, and the targets of 207 are `engine_rerun` (75 tests) and `engine_rerun_real` (1).
- **Test case 49** leans on 207 LK1. Every other case is independent of 207; case 48 passes with and without it.
- **Files of the crate that 207 edited and that 208 edits too:** `run.rs` (207: the links before the take-up and the check at a start; 208: R and the rule of HF2), `run/close.rs` (207: one line, an entry names no step; 208: the branch of the notification), `error.rs` (`RerunError`, and `ResumeError` after it), `lib.rs` (the module `rerun` and its exports, and the module `resume` with its export beside them), the list of test modules of the crate, and `docs/open-questions.md`. 208 does not edit `engine.rs`, `attempt.rs` or `rerun.rs`.
- Nothing of 208 asks for a change of what 207 merged (207 design review 2: the row of 208 stands).

## 9. The statements of earlier tasks that this task changes

| Statement | Change |
| --- | --- |
| 202 CE3 (“In this task it is always 1”) | an entry of `on_failure` of a resumed run gets a further attempt for each resume (HF2 to HF4) |
| 203 CT1 | for an entry of `on_failure` in a run task with R above 0: due with at most R attempts (HF2). Unchanged for every other list and for R = 0 |
| 202 section 8, “203” (the rule by the time of the last resume request) | replaced by the count of HF2 (D8) |
| 202 NF4; 203 CT4 | a run task with R above 0 makes no look-back: the state before is `failing` (NT3), and `recovered` is decided with the look ahead (NT5) |
| 202 HS6 | with `NoHistory` a resumed run that succeeds fires `recovered` (NT6) |
| 203 section 9, the note for 208 (a resumed step written `waiting` with its attempts) | the step is written `waiting_for_retry` (WR1) |
| 203 RG4; 203 K6 | `resume` takes a resting run and its permit back out of the list (RE4); a resume ends the rest of a run |
| 203 K3 | answered by WD3: such a step starts again on the caller's word |
| 203 LS6; 201 RT3 | the new attempt of a resumed step starts whatever `retries.attempts` says (UP3) |
| 200 L5 | a run can come to rest more than once (PM4) |
| 200 C7 (“When no wrapper of the run is alive, the run state is written as `cancelled`”) | read with D14: the wrapper of the lost attempt of a step that a resume wrote back counts as gone, on the word of the caller of the resume. The cancel does not ask about it, and `cancelled` can be written while it in fact still lives (RC9, KL15) |
| 200 C8 (“its lost step stays `lost`”; `wrapper_is_alive` of the `process` of every lost attempt before `cancelled`) | holds for a step that reads `lost`. A step that a resume wrote back reads `waiting_for_retry`: a cancel writes it `failed`, and the process of its lost attempt is not asked about, also in a run that still needs attention (WR5, GP1; RC9) |
| 204 HO2, ST2.3 (read as ruling 1 of code review 1 of 204 reads them: a command with the status `lost`) | unchanged in the code. With a resume, a step that waits for its restart after a loss is no longer always a step whose loss was certain: one that a resume wrote back may have a lost attempt that nobody could ask about. It is not asked to stop and is not settled all the same (WD7, RC9) |
| 204 RS4 | unchanged for a run that rests with a step that reads `lost`. A resting run can now hold a step that a resume wrote back (WR5): it is among “those that are `waiting_for_retry`”, becomes `failed`, and the process of its lost attempt is not asked to stop (RC9) |
| 204 MK1 | unchanged; its branch for a waiting step meets no step with attempts (RC4) |
| 204 CA4 | a `cancel` also waits for a `resume` that takes the run up (RC2); the code of 204 does that already |
| 013 B6 | read with WR5: before `Err(Write)`, which is `internal`, a step can have been written back |
| 013, the row of `run_resume` in section 7 (one cause of `conflict`) | three further causes, which the words task of section 10 writes into the contract (4.5) |
| 159 RE4 (the stub records a resume of a run that needs attention and holds a cancel request) | the engine refuses such a resume (RC1). The stub and its frozen cases are untouched by this task; 304 names the cases that end with the stub (section 10) |
| 202 CV2 (the failed step that a close tells its commands) | unchanged; in the state of GP1 and WR5 it can be the empty text or name another step than the one that was lost (GP5) |

No frozen acceptance test of another task changes (section 12.1).

## 10. Rows for the board

One text for each row, to be added to the row as it stands. The main session puts no text on the board before the design is approved.

The texts are those that design review 1 gives, word for word; they assume F1 settled as D14 does.

To be added to the rows that exist:

- **304:** “From 208: run_resume calls Engine::resume with the address of the run and the actor of the admitted identity and answers RunResponse with the summary of the StartedRun for Ok, whose status is running and which holds no cancel request; ResumeError::NotFound is not_found with the message M2 of 159; NotWaiting is conflict with the message M10 of 159; CancelRequested, NotAtRest and StepAlive are conflict as well, each with a message of 304 that names its cause, and the message of NotAtRest says that the call can be repeated when nothing of the run runs any more; NotActive, Take, UnknownSpace, Read, NoRunState, NoContext, Workflow, StepState, Write and Gone are internal (208 section 4.5); every error but Write and Gone has written nothing, and after Write a lost step can already read waiting_for_retry while the run still needs attention and holds no request, which a later resume completes (208 WR5); the stub of 159 records a resume of a run that holds a cancel request (159 RE4) and the engine refuses it, so the design of 304 names the frozen cases of 159 that end with the stub and takes each change through specification review; the answer comes when the request is in the run state and waits for no step; the StartedRun may be dropped; a call that is dropped after its first poll still runs to its end, so a client that goes away has resumed the run all the same (208 DR1), while Engine::cancel is still awaited to its end (204 code review 1, P3 number 1); a cancel that follows a resume does not ask the wrapper of the attempt that was lost to stop and does not wait for it (208 design review 1, F1); the engine writes no audit event, because the request in the run state names who resumed (012 A19); the workflow record is not read, so a run of a deleted workflow is resumed (159 RE2); resume is there on an engine with a gate, a history and a checker (208 DC1); no contract type changes, and the words of run_resume change in the task 0NN-contracts-run-resume-words.”
- **211:** “From 208: a run that rests keeps its run permit through a resume, and no gate is asked for its place (208 PM1); a run that is resumed without having rested in this engine asks Gate::run_again once (208 PM2); every attempt that a resumed run starts asks Gate::step once with the pool of its step, also the new attempt of a step that was lost, whose earlier permit was dropped when the loss was recorded (208 PM3); while such a step waits for its permit it reads waiting_for_retry with a retry_at that has passed; a resumed run that comes to need attention again keeps its run permit and rests again (208 PM4); a resume that is refused asks no gate, and a resting run keeps its permit through the refusal (208 PM5).”
- **212:** “From 208: the recovery never calls Engine::resume; a run found in needs attention is adopted and rests, and a later resume finds it in the list (203 RG3; 208 RE4); a run found in needs attention with a step that already reads waiting_for_retry is such a run as well: nothing of it starts, a later resume completes it (208 GP1), and a cancel of it writes that step failed and asks no wrapper to stop (208 design review 1, F1); a run found running with a resume request is a run like any other, whose steps that wait for their restart start by 203 TU6 (208 GP2); a resume that arrives while a run is being adopted waits for the adoption, and answers NotAtRest while the adopted run task still watches an attempt or runs its attention close (208 RE2, RC6); a run whose adoption failed is not resumed either: resume answers UnknownSpace, NoContext, Workflow, StepState or Read for the same reason and leaves the marker (208 RE6).”

Two new rows:

- **`0NN-contracts-run-resume-words`** (needed; words only): “From 208: in pero-contracts the documentation of run_resume and of RunResumeRequest, and the row of run_resume in section 7 of the specification of 013, name the three further causes of conflict that the engine answers for a run whose status is needs_attention: the run holds a cancel request, the run is not at rest yet, the wrapper of a lost step still runs; nothing is recorded then. No type changes. Where these words reach a published schema or a description of an MCP tool, the stored copy of that text changes with them, and the task names the frozen cases that compare it. Depends on 208 approved. 304 does not wait for it.”
- **`2NN-engine-cancel-dropped-call`** (backlog): “From 204 code review 1 (P3 number 1) and 208 DR1: the work of Engine::cancel runs in a task of its own, as that of Engine::resume does, so that a cancel call that is dropped after its first poll neither takes a resting run out of the list nor gives its run permit back; until then 304 awaits cancel to its end.”

For the main session, beside the rows:

- **The words task is needed, not optional:** 013 gives `run_resume` one cause of `conflict`, and 304 answers four (4.5). It changes no type, so neither 208 nor 304 waits for it.
- **A resume of a run that a run task still drives** (KL1) gets a row only if the person asks for it; it needs a contracts task first (D2, weighed).
- **No contract type changes for this task, and no frozen test of another task changes.**

## 11. Split

The task is not split. Its size, estimated: about 450 lines of product code (`resume.rs` about 200, `ResumeError` about 60, the rule of HF2 with R about 30, the branch of the notification about 50, the look ahead about 50, `lib.rs` and the documentation about 60), about 350 lines of unit tests, and about 2 300 lines of acceptance tests in two new targets, for 57 cases in the test process (1 to 49 and 81 to 88) and 2 with a real wrapper. That is below 204. Design 2 adds no product code: D14 is what the merged run task does with the document of WR1.

Should code review not converge, the part that can be cut is the notification of a resumed run (NT3 to NT6, the test cases 40 to 46, 60 and 88): without it a resumed run decides its notification with the look-back of 202, which is wrong in the ways D9 names and breaks nothing else. It would become a task `2NN-engine-resume-notify` that depends on 208. 304 needs the rest: the call, its answers and its errors. It is not proposed now.

## 12. How it is tested

### 12.1 Two targets

- `tests/acceptance/tests/engine_resume/`: in the test process, with stand-ins.
- `tests/acceptance/tests/engine_resume_real/`: with a real wrapper.

The acceptance test author adds these two folders. Nothing else under `tests/acceptance/` changes: no file of the harness in `src/`, no entry of `Cargo.toml`, no file of another target.

### 12.2 The harness of `engine_resume`

- TC1. Every await of a test goes through `pero_acceptance::within`, directly or through a function of a frozen file or of the kit of the target. No test polls, and none sleeps. So no case can only hang.
- TC2. The target takes in three frozen files with `#[path]` and `#[allow(dead_code)]`, unchanged and never copied: `tests/acceptance/tests/engine_core/support.rs` as the module `support`, `tests/acceptance/tests/engine_adopt/kit.rs` as the module `adopt_kit`, and `tests/acceptance/tests/engine_cancel/kit.rs` as the module `cancel_kit`. The first two names are fixed, because the cancel kit names them. The probe of section 7 built a target in this way.
- TC3. **The fixture** is the `Rig` of the cancel kit, with its launcher, its provider, its seeding, its recording history and its list of records. Its launcher answers `is_alive` from a script, alive or gone, and counts the questions; every attempt that it starts has the process `Q`, which is gone unless a case says that it lives. The launcher and the engines of the adopt kit are used in no case.
- TC4. **The kit of the target** adds what the frozen files lack, from their public items: `resume` under the watchdog; the actor `bob` and the request `RSM(s)`; the state BACK; a later run; the workflow FAIL2; and one launcher for case 11, which stands around the launcher of the cancel kit, passes every call on, and answers `is_alive` with an error for a process that the case names (the error that `pero_wrapper::wrapper_is_alive` gives for the process id 0, as the adopt kit makes it). The engine of case 11 is built with `Engine::new` on the store, the spaces and the provider of the rig with that launcher. The probe built each of these. The cases 81 to 88 need nothing more of the kit than a later run whose `run.json` is replaced by an empty file (case 88): the launcher that gives its attempts no process, the list of records with its stop requests, the count of the sleeps of the clock, the workflow SAFE, the attempts of a seeded state (lost, ended, open, with a process), the result file of an attempt that the test did not start, and the seeding of a run in another space are public items of the frozen files. The probe of design 2 built each of these cases from them.
- TC5. **After `resume` has answered, the run task may have acted** (RE9). A case that compares a list of events waits for the last event that it expects, gives the runtime its turns with `Fixture::settle`, and then compares. “At the answer” is asserted for the first two events of a resume only, which are the writes of the call. A case that expects a command to start awaits its launch and never a number of turns: the look ahead of NT5 with sixteen queries takes more turns than `Fixture::settle` gives, as the probe showed. A case that expects nothing to start awaits `end()` of the run.
- TC6. **The seeding** of a run as an earlier daemon left it is that of 203 TA3, through a `FileStore` value of its own. A state that the store does not write by itself (a finished run with its marker, a run that needs attention without a marker) is made by replacing `run.json` after the seeding, as the adopt kit does.
- TC7. “An attempt ends with a result” is 202 TK4. “An attempt ends without a result” ends the wait with the exit status 0 and writes no result, which the engine records as a loss. “Nothing follows” is 203 TA7. “One wait of the watch passes” is 203 TA6.
- TC8. The gate is `Unlimited`, or the recording gate of the frozen support file where a case names requests and permits; with it `run_again` shows as `ask run`.
- TC9. Every process of a case is made up (`P1`, `P2`, `Q`), no case starts a process, and no case reaches the body of `StepLauncher::is_alive` in the trait. No workflow has a `check`, and no secret value is needed.
- TC10. A tree with unfinished code of this crate runs `cargo test -p pero-engine --lib` and the engine targets only (200 Q6), each under a time limit. The target with real wrappers runs in a command of its own, only after the in-process targets are green on that tree, under a time limit of ten minutes at least, and is never interrupted (200 Q7).

### 12.3 Real processes

- TX1. 200 Q1 to Q7 and 203 TA11 to TA13 hold for `engine_resume_real`. Its module `support` is the frozen file `tests/acceptance/tests/engine_core_real/support.rs`, and it takes in `tests/acceptance/tests/engine_adopt_real/kit.rs` for the seeding of a run and the start of a wrapper through the launcher of the sandbox, both with `#[path]`, unchanged. What that kit does not seed, which is the lost step of case 51, the kit of the target writes after the seeding of the frozen kit, through a `FileStore` value of its own over the data root of the sandbox, from the state that the frozen kit wrote; that value is dropped before the engine is used (203 TA3).
- TX2. No test sends a signal, and no case makes the product send one: a resume signals nothing. The one process that the product asks about is a wrapper that the test itself started through the launcher of the sandbox.
- TX3. Every command of a test ends by itself within 60 seconds, also when the test fails: the one command that waits counts its turns (`WAITS_FOR_GO` of the frozen kit).
- TX4. The engine has a `ManualClock`, the wrappers the clock file of the sandbox. No test sleeps or reads real time.

### 12.4 Unit tests

The developer's, in `pero-engine`, on the bench of the crate, whose store gives way where a test holds a call: a call that is dropped (DR1); two resumes at once; a cancel and a resume that meet in both orders; a resume that waits for an adopt; a resume during a write of the run state of a driven run; the store calls of a resume in their order; `Take` and `Read` from a store that refuses; `NotFound` for a run that rests, from a store that loses a run that it holds (RE7); the rule of HF2 and the look ahead as functions; an error of the history, a page that was cut and an address that is not listed at the look ahead; the texts of `ResumeError`; the log lines; `resume` on an engine on which every `with_…` method was called. `test-cases.md` lists them after the acceptance cases. Every run of the unit tests of the crate is started under a time limit.

## 13. Files and dependencies

The task owns `pero-engine`. It may touch:

- `crates/pero-engine/src/`: a new `resume.rs`; `error.rs`, `lib.rs`, `run.rs`, `run/close.rs`, `notify.rs`; and the unit tests there.
- `tasks/208-engine-resume/notes.md`.

The acceptance test author: the two new folders of 12.1.

No new dependency. `crates/pero-engine/Cargo.toml`, the root `Cargo.toml` and `Cargo.lock` do not change: `tokio` has the features `macros`, `rt` and `sync` for this crate since 204, and the probe built with `--locked`. Nothing is needed in another crate.

## 14. Known limits

- KL1. **A run that needs attention is resumed only when it rests.** While another step of it runs, which can be hours, or while its failure hook runs, `resume` answers `NotAtRest`, and the caller asks again. `run_show` tells a caller when nothing of the run runs any more.
- KL2. **A result that a lost attempt wrote late is not read** (WD6). A step whose first command in fact ended well runs again after a resume. It can only be so when the loss was recorded early (203 K3).
- KL3. **The question sees the wrapper, not the group of the command** (203 K11). When a wrapper was killed, its command can still run when the new attempt starts. The two then share the output folder of the step, which is one for all attempts of a step: the old command can still write into it while the new one runs, and a later step reads what both left. The result file and the log are kept for each attempt, and those of the lost attempt are never read (WD6).
- KL4. **A step that cannot be asked about starts without any check** (WD3): a lost attempt without a process, and a process that cannot be asked about. Its old command, and here also its old wrapper, can still run beside the new attempt and write into the shared output folder of the step, as KL3 says.
- KL5. **`StepAlive` names one step**, the first in the file. A caller that waits for it can meet the next one.
- KL6. **The notification with more than one run of a workflow at a time.** A later run that ended while the resumed run ran again passed over it, because a run that is `running` says nothing (202 HS3). When that later run succeeded, the resumed run that succeeds afterwards fires nothing (NT5.2), and `recovered` is never sent although `failed` was. When that later run failed after a run before the resumed one had succeeded, it sent `failed` a second time. Closing both needs the summary of a run to say that it was resumed, which is a contracts task. With one run at a time neither can happen.
- KL7. **A failure that was never notified stays so.** A run whose attention close was cut short by a death of the daemon before its notification (203 K4) and that fails after a resume fires nothing (NT4). When such a run succeeds after a resume, it sends `recovered` (NT5) although `failed` was never sent: the state of the workflow did change from `failing` to `ok`, and the engine does not know which notification reached anybody.
- KL8. **A hook that missed a whole close can run twice after a further death.** When an attention close was cut short at a lost entry (202 CU1), the entries behind it have fewer attempts than the others. After a resume they are due in the next close that runs the list, as they should be, and they are still due by the count when the daemon dies in that close after their attempt and the run is adopted.
- KL9. **A finished run that kept its marker keeps it through a `resume`** (D11). The next `adopt` or `cancel` removes it. When such a run rested in this engine, because its state was changed behind the engine, the refused `resume` takes it out of the list and drops its run permit while the marker stays (RE7): the store removes a marker only with the write of a finished state, and `resume` writes none.
- KL10. **A run that was never adopted and is resumed from disk** has the closes that its earlier daemon made. When that daemon died before the attention close, `on_failure` never ran for the first loss, and it runs once in the next close of that list.
- KL11. **An answer of the question that was an error is in the log only** (WD2). The caller is answered `Ok`.
- KL12. **A run from outside the list waits for `Gate::run_again`** after `resume` has answered. Until the gate answers, the run reads `running` and nothing of it starts. 203 asks a gate to answer `run_again` without the wait of a new run.
- KL13. **An entry that is lost and whose wrapper lives holds the close of the resumed run** until it is settled (203 CT6, 204 KL3). The steps of the run start meanwhile.
- KL14. **The output of a reused step can be gone when a rerun is resumed.** A rerun can need attention for a long time, and nothing keeps the run that its reused steps name (207 LK7). The new attempt of a step that needs such a step then fails its start by 207 LK3, and the run ends `failed`.
- KL15. **After a resume, a cancel of the run does not stop or wait for a wrapper of the old attempt that may still be alive** (D14, WD7, RC9), because the resume was the caller's word that it is gone. Before the resume a cancel of the run asks that wrapper to stop and writes `cancelled` only when it is gone or the time rule has passed; after the first write of the resume it writes the step `failed` and the run `cancelled` at once. It matters only where the engine could not learn that the old wrapper is gone: a lost attempt without a process, and one whose question answered an error. Then a run can read `cancelled` while a command of it still runs, which nothing of Pero stops any more. The same holds in the state that a refused write or a death of the daemon inside the call leaves (WR5, GP1): there a step was written back and the run state holds no resume request, so the run names nobody who gave the word, and a cancel of it still does not stop or wait for the old attempt. Making the cancel settle such a step changes the run task of 204 and a frozen case of it, and is a task of its own if the person asks for it (D14, weighed).
- KL16. **A later run that the run list cannot list keeps no `recovered` back** (NT5). A later run of the workflow whose state does not read is named by the page as not listed and is passed over, as the look-back of 202 passes it over; when it in fact failed or succeeded, the resumed run that succeeds sends `recovered` all the same. A long row of such addresses cuts a page short, because the store examines a bounded number of addresses in one call (`pero_state::RUN_LIST_SLACK`), and each cut page is one of the sixteen queries.

## 15. Assumptions

The full entries, with the choices and what the acceptance tests freeze, are in `docs/open-questions.md` under `## 208-engine-resume`.

### For the person

- A1. A run is resumed only at rest. While a run task still works on it, `resume` answers `NotAtRest`, which 304 carries as a `conflict` (D2, KL1).
- A2. A lost step starts again on the caller's word. The engine refuses only when it knows that the wrapper of the lost attempt still runs; an attempt without a process, and a process that cannot be asked about, is started again. A result that the lost attempt wrote late is not read (D3, WD2, WD3, WD6). **And the word stands afterwards** (D14, WD7, RC9, KL15; design review 1, F1): after a resume, a cancel of the run does not stop or wait for a wrapper of the old attempt that may still be alive, because the resume was the caller's word that it is gone. What an operator can see: a run that was resumed and then cancelled reads `cancelled` at once, while a command of the attempt that was lost can still be running on the machine when the engine could not ask about it; before the resume the same cancel would have asked that wrapper to stop and waited for it. The same holds for a run that a failed resume left half done (a refused write, or a death of the daemon inside the call), whose state names nobody who resumed it.
- A3. `on_failure` runs once more for every resume, in the next close that runs that list: the finish close of a resumed run that failed, and the attention close of one that needs attention again. It does not run for a resumed run that succeeds (D8, HF2 to HF5).
- A4. For the notification of a resumed run the state before is `failing`. A resumed run that fails or needs attention again says nothing new. One that succeeds sends `recovered`, unless a later run of the workflow has succeeded, failed or come to need attention since (D9, NT3 to NT5, KL6).

### The others

- A5. A resumed step is written `waiting_for_retry`, as the daemon writes a step that it restarts by itself. A later cancel writes it `failed` (D4, RC2). This document is the cause of what A2 says about a cancel after a resume: in merged code it means that the loss was certain, and the resume writes it also where the engine could not learn that (D14, WD7, RC9).
- A6. A run with a cancel request is refused. Nothing takes a cancel request back (D7).
- A7. The new attempt of a resumed step starts whatever `retries.attempts` says; a failure after it is retried by the count of 201 RT3 (UP3).
- A8. A refused resume writes nothing and removes no marker (D11); a resting run that is refused because its state was changed to a finished one behind the engine gives its run permit back while its marker stays (RE7, KL9).
- A9. A call that is dropped after its first poll runs to its end (D10).
- A10. A run that needs attention on disk and that the engine does not hold is resumed from its documents, as `cancel` takes such a run (RE5).
- A11. The three further causes of a refusal are `conflict` at the API (4.5). The contract names one cause today, so a task of words in the contracts is needed (section 10); no type changes.
- A12. With `NoHistory` a resumed run that succeeds sends `recovered` (NT6).
- A13. `resume` waits for an `adopt`, a `cancel` or another `resume` of the same run that is under way, and does not answer an error for a moment that passes by itself (RE2; 204 A10).

## 16. Verified and not verified

**Design 1.** Verified by the probe of design 1 (section 7), on macOS only, on the task branch with main at a2f0d1e and without 207; all of it ran again in design 2 on the tree with 207, with the same results. In the prototype: a resting run is resumed with the permit it kept and ends; the first two events of a resume are the step write and the run write, and the run task can have asked the gate before the answer; a wrapper that lives refuses, nothing is written, the run rests again, and a second call asks again; of two live wrappers the first in the file is named and the second is not asked; a lost attempt without a process starts unasked; a refused write of the run state leaves the step written back and the run at rest, and the second call asks nothing and writes the run state alone; the two gaps of 6.3 are taken up by an adoption as GP1 and GP2 say; a step that waits for its retry after a failure keeps its time; a run that the engine does not hold is resumed and asks `Gate::run_again`; `on_failure` gets its attempt 2 in the finish close, with no second `waiting` write, and its attempt 3 after a second resume; an adoption finds an entry with R + 1 attempts not due and one with R attempts due; a lost entry whose wrapper lives is not asked about by the call and holds the close until it is gone; a resumed run that succeeds fires `recovered` with one query; one that fails asks no history; a later run that succeeded keeps `recovered` back; a later run that still runs is passed over with a second query; with `NoHistory` `recovered` fires; the refusals for a run that runs, a finished run, a run that is not known, a run in its attention close, a run with a cancel request that a run task cancels and one that was seeded, a finished run that kept its marker (which a later `adopt` then removes), and a run that needs attention without a marker; a cancel of a resumed run before its step starts writes the step `failed`; a call that is dropped at a held read still resumes the run; of two resumes at once the second answers `NotWaiting`; a cancel that arrives during the take-up of a resume is recorded after it and the run is cancelled without a start; a resume that arrives while a cancel takes a resting run up answers `CancelRequested`. The seven frozen in-process engine targets and the 146 unit tests of the crate pass unchanged against the prototype.

The second probe target added, in the prototype as well: an error of the question goes on, the step starts, and the next step is still asked (case 11); a step that was written back is not asked about again (case 12); every call asks anew (case 8); a refused write of a step state leaves the steps before it written back, and the second call writes the rest (case 25); a resting run that is refused for its documents rests again with its permit and is resumed afterwards (case 23); the refusals `UnknownSpace`, `NoContext`, `NoRunState`, `Read`, `Workflow` and `StepState`, a marker that a creation left, and a queued run (cases 14, 16, 21 and 22); a cancel request is answered before any question (case 26); a resume while another step of the run still runs (case 18); a resting run whose state on disk was replaced by a finished one (case 19); the answer does not wait for the run permit of a run from outside the list (case 2); the new attempt starts whatever the budget says, and a failed step stays failed (cases 6 and 7); a cancel while the new attempt runs (case 29); a second resume on a clone, and a second loss with a second resume under a recording gate (cases 30 and 31); a resumed run that succeeds runs `on_success` and `always` and gives `on_failure` no attempt (case 37); two entries of `on_failure` in their order (case 38); the cancel close of a resumed run (case 39); the count of HF2 at an adoption (case 34); a second attention close asks no history and fires nothing (cases 36 and 41); a later run by each of its six statuses (cases 42 and 43); the bound of the look ahead, with fifteen and with sixteen later runs (case 44); a run that never notified (case 46); the pool of the new attempt (case 47); a reused step beside a lost one (case 48).

So every case from 1 to 48 has a probe case that ran its start and its main expectation in the prototype. Not every assertion of every case ran: the probe compared the lists of events, the stored states, the answers and the counts of questions and queries that `test-cases.md` gives, and the cases of that file add assertions that the probe did not make, such as the bytes of the run context.

Where the probe corrected the design as it was first read: the run task can act before `resume` answers (RE9, TC5), so no statement says that nothing has happened at the answer; the steps that are ready ask the gate before the steps that were written back (UP4), so no order is promised between the two groups; the seeding store removes the marker with a finished state, so case 19 replaces `run.json`; the store removes a marker that a creation left by itself, so the engine removes none (RE6.1, RE7); a workflow copy with other bytes is a read error of the store and not `Workflow` (RE6.8); sixteen queries of the look ahead take more turns than `Fixture::settle` gives, so a case awaits a launch and never counts turns (TC5).

**Design 2.** Verified by the probe of design 2 (section 7), on macOS only, on the task branch with main at 6495c0f, with 207. In the prototype:

- *F1 of design review 1.* A cancel after a resume of a step whose lost attempt has no process writes the step `failed` and the run `cancelled` at once, with no stop request, no question and no new sleep (case 81 a); the same cancel without the resume holds the run by the time rule, as 204 froze it. The same with a process Q that is made alive after the resume: no `request_stop Q`, the questions of Q stay at 1 (case 81 b, and the two assertions added to case 28). A cancel of the seeded state of GP1 with P1 alive asks nothing of P1, makes no stop request and no sleep, and cancels at once (case 82 a); the same run with the step still `lost` gets `request_stop P1` and one question, and is cancelled only when P1 is gone, with the step still `lost`. A run at rest after a refused write of the run state, whose wrapper is then made alive, is cancelled at once with no new question (case 82 b). With one step written back and one still `lost`, both wrappers alive, the cancel stops and settles the second alone (case 82 c).
- *The seeded fault.* With a run task that settles a step that waits for its restart after a loss, the probes of the cases 81 (a, b) and 82 (a, c) fail, the frozen case 30 of `engine_cancel` fails, and the 46 probes of design 1 pass: no case of design 1 pinned D14, as the review found. The probe of case 82 ends at its form (a), so its form (b) did not run against the fault.
- *207.* A rerun that is resumed from disk has the link of its reused step when the new attempt starts, and the reused state is untouched (case 49 a); a rerun that is adopted first has the link after the adoption already. With the output of the origin run missing, the resumed step fails its start with the reason `start_failed`, is not launched, and the run ends `failed` (case 49 b).
- *The gaps that the review named.* An unconfigured space answers `NotWaiting` for a finished state and `CancelRequested` for a cancel request, and the marker stays (case 83). An open second attempt of `on_failure` is watched to its end, is not launched again, and `always` follows (case 84). A step that is safe to restart is restarted by the daemon after its first loss, needs attention after its second, and after a resume the loss of the new attempt is not restarted; a second resume ends the run (case 85). A resting run whose `run.json` is removed answers `NoRunState` and rests again, and is resumed when the file is back (case 86). The attention close of an adopted run in the state of GP1 tells its command the empty failed step, and the close after the resume names `a` (case 87). A later run whose state does not read is passed over with one query, and `recovered` fires (case 88).

Where the probe of design 2 corrected what was written or only read: the wait of the take-up of a step that was written back is counted as a sleep of the clock although its moment has passed, so a case counts the sleeps from after the resume has been taken up (the fixture of the test cases says so); an adoption makes the links of a rerun already, so case 49 (a) is a run that is resumed from disk; with the file store a run that rests is never answered `NotFound`, so RE7 says for which store that branch is there, and case 86 expects `NoRunState`.

Not built in the prototype, so shown by no run: the log lines (AU2 to AU4); `Gone`; an error of the history, a page that was cut and a row of unlisted addresses at the look ahead (NT5); the unit cases 53 (its second form) and 55 to 63 as they are written (of the unit cases, the behaviour of 52, of the first form of 53 and of 54 ran as four probes on the bench of the crate).

Not run: anything on Linux; `cargo clippy` and `cargo fmt` on the prototype; the whole acceptance crate; the targets with a real wrapper; `scripts/check.sh`. The faults F36 to F42 of the test cases were not seeded.

Not verified by anybody: the two cases with a real wrapper (50 and 51), of which nothing was prototyped; that the two kits of the real targets can be taken in together as TX1 says, which was read and not built; that the run task of a resumed run reads the workflow record nowhere (case 1 asserts it at the answer only); anything on Linux; the sizes of section 11, which are estimates. The hook rule with R and the look ahead (HF2 to HF6, NT3 to NT6) ran in the designer's prototype only, in both designs; the reviewer of design 1 read them and did not run them. The specifications of 205 and 206 name no resume; they were searched for it in design 2 and not read in full, and their frozen targets passed against the prototype.
