# 211-scheduler-limits: specification

Design iteration 2. Part: Scheduler. Crate: `pero-scheduler`. Depends on 210, which is merged.

What iteration 2 changed after design review 1 is listed in section 17. The numbers of iteration 1 stand; what is new has the numbers E6, L52 to L54, X11 to X13, and the cases 69 to 90.

## 1. Scope

The row of the board: “Global limit, pools shared with the parent space, parallel runs of one workflow with skip or a queue of one”, with what the design reviews of 200, 202, 203, 204, 205, 207, 208 and 210 added to it.

In scope:

- `Limits`, the gate of the daemon. It fills the trait `pero_engine::Gate` as it is on main: the global limit on concurrent steps, the pools of the spaces, and the limit on parallel runs of one workflow. It overrides `run_again` and `step_again`.
- The decision “start, wait in the queue of one, or skip” for a new run, taken before the run is created: `Limits::reserve`, with `Reservation::bind`.
- `LimitedStarts`, which implements `pero_scheduler::StartRuns` around the engine: the scheduled start with that decision.
- What a recovery needs from the gate: it starts held, it is told of the runs that were adopted (`Limits::adopted`) and it is released (`Limits::release`).
- The numbers of `daemon_status`: `Limits::steps` and `Limits::pools_of`, in the contract type `StepLoad`.
- Two unit tests that the code review of 210 left for the next task in this crate (section 9.4).

Out of scope, each with its owner:

- The recovery itself: reading the markers, calling `Engine::adopt`, what becomes of a run whose adoption failed, the release of the schedule. That is 212. 211 gives it three calls.
- The commands `run_start`, `run_rerun`, `run_cancel`, `run_resume` and `daemon_status` of the daemon. That is 304. 211 gives it `reserve`, `bind` and the two load functions.
- Building the gate from the configuration and handing `LimitedStarts` to `Scheduler::load`. That is 300.
- Any change of `pero-engine`, of the contracts or of the code of 210. None is needed (section 7).
- Catch-up, run for a period, priorities, a limit on the runs of the whole daemon, measurements: not first wave or not in the concept.

## 2. What is merged and what this design rests on

Read on main at b160ce5.

- `pero_engine::Gate` (`crates/pero-engine/src/gate.rs`): `run`, `step`, and `run_again` and `step_again` with a body. “A future of a gate must hold nothing when it is dropped before it completes.” The permits are `'static`.
- `pero_scheduler::StartRuns`, `DueRun`, `Started` (`crates/pero-scheduler/src/start.rs`), and `impl StartRuns for Engine<S, P, L, G, H, C>` for every gate `G`. So the starter of 211 is a type of its own; a second implementation for the engine would collide with that one.
- `Engine::start_run` and `Engine::rerun` answer `Ok` when the run exists as `queued` and its run task has done nothing yet (200 R9, 207). `StartedRun::end(self)` completes when the run task has ended.
- `pero_config::Spaces`: `Space::pools()` gives for every pool that the steps of the space may name its owner and its limit; “two spaces see the same pool exactly when the owner and the name are equal”. Every space sees the pools of the main file (`PoolOwner::Daemon`), then those of its parent, then its own; a later one replaces an earlier one of the same name. `Config::max_steps()` is at least 1 (default 8). The spaces do not change while the daemon runs.

Six properties of the engine carry the design. Each was read in the code; the acceptance cases with the real engine hold them (section 6).

- **E1.** A queued run asks `Gate::run` in its run task, not inside `start_run` or `rerun`; a run that has a cancel request at the first poll of its run task never polls the future of `Gate::run` (204 QR1; `run.rs`, `unless_requested`).
- **E2.** An adopted run whose status is not `queued` asks `Gate::run_again` as the first thing its run task does, and then `Gate::step_again` for every attempt that was left open, before it asks `Gate::step` for anything (`run.rs`, `Driver::run`, `take_up`; the order of the slots in `pending.rs`).
- **E3.** Between that `run_again` and those `step_again` calls the run task awaits only writes of the store (`write_run_state`, `write_step_state`) and the lock of its own run state, also when the run has a cancel request (`run.rs`, `take_up`, `cancel_turn`). `FileStore` completes every call without giving way (code review 1 of 210, section 9; `CLAUDE.md`, “reading and writing small state files is done in place”), so nobody holds that lock while another task runs, and the cooperative budget of Tokio, which is new at every poll of a task, does not refuse a lock among the first operations of a poll. So with the file store an adopted run makes its `run_again` call and all its `step_again` calls in one poll of its run task, and no other task runs in between. All `step_again` calls of one run come in one poll in any case: they are the first polls of the futures that the take-up has put into the set of the run task (`pending.rs`). E3 is a property of the store and not of the trait; K3 says what holds without it.
- **E4.** A step permit is held from the answer of the gate until the end of the attempt is recorded, through a result check (205 CK11); a run permit until the run task ends; for a run that rests in needs attention the engine keeps it (203 RG4).
- **E5.** The engine asks the gate for every command: once for each attempt of a step, with the pool of the step, and once for each start of a hook or notification command, with `StepKey::Entry` and no pool (202 CG1). A notice without a run (`Engine::notify_failed`, 206) asks no gate.
- **E6.** A run for which `Engine::adopt` answers `Adoption::Driven` and whose status is not `queued` has a run task that asks `Gate::run_again` as the first thing of its first poll, before any call of the store and whatever else holds: with a cancel request too (204 RS2; `run.rs`, `Driver::run`: “A request does not end the wait for the place of a run that runs”). The engine gives a run up only in place of driving it: `adopt` then answers `Adoption::Finished` and hands out no `StartedRun`, and `cancel` gives up only a run that no run task drives (`adopt.rs`; `cancel.rs`, `take`). Nothing in the engine aborts a run task, and a `StartedRun` that is dropped leaves its task running.

## 3. Decisions

Each with the place it follows from. A decision that the concept does not cover is an assumption: it is listed in section 12 and in `docs/open-questions.md`.

- **D1. One value, three limits.** `Limits` holds the three limits in one state behind one `RefCell`. Concept, “Resources and concurrency”; `CLAUDE.md`, “Async runtime” (one thread, no `Send`).
- **D2. The gate never refuses.** `Gate::run` and `Gate::step` only wait. Skipping is decided before the run exists, by `reserve`: the API contract says of a refused run “No run is created” (013, `run_start`), and 210 asks for `Started::Skipped` before `Engine::start_run`.
- **D3. A place is reserved before the run is created and bound to the run afterwards.** `reserve` is synchronous; the caller then awaits `Engine::start_run` or `Engine::rerun` and binds the reservation to the `StartedRun` before its next `await`. 200 R9 and section 8; 207 (the row).
- **D4. A bound reservation ends by what the run does, not by what the caller remembers.** It ends when the run asks `Gate::run`, or when the run task has ended without asking (E1). The gate learns the second from the `StartedRun` itself, which it polls once at the next `reserve` for that workflow, outside the cooperative budget of Tokio (L37); there is no task and no timer for it. Lightness budget.
- **D5. Every command takes a place of the global limit**, a hook or notification command too (A1). Concept: “Global limit on concurrent steps per daemon”, and of hooks: “ordinary steps with a command and a timeout that run at the end”. Only a step has a pool.
- **D6. A step with a pool needs a place of the global limit and a place of its pool and takes both at one moment.** A request that waits holds neither, so no two requests can hold each other up. Concept: “A step names its pool, the pool has a limit, and extra steps wait in a queue.”
- **D7. A pool is one pool for everyone who sees it.** The key is the owner and the name that `pero-config` gives. Concept: “Pools are shared, not copied. A pool with a limit of two is two for the parent and all its children together.”
- **D8. Order of arrival.** Waiting requests are served in the order in which they arrived; a step request whose pool is full does not hold back a later one that can run (A4).
- **D9. What a restart found running is counted at once and never waits**, above a limit if need be: 203 (the row), 204 HO1 and KL12, 208 KL12.
- **D10. The gate starts held.** It admits nothing through `run` and `step` until it is released and every adopted run that already ran has told its place (section 5.6). The run that tells last opens the gate inside its `run_again`: for runs at once, and for steps only when that run has also told its open attempts, which it does after `run_again` has answered (E2). So that opening serves no step; it wakes the steps that wait, and the first of them that is polled makes the pass (L52, L53). 203 (the row: “211 says how its counts stay right”); design review 1, finding 1.
- **D11. A run that needs attention keeps its place.** The engine keeps its run permit (203 RG4), so the gate counts it with no rule of its own. It is the open question A18 of 200, for the person; what it means under a limit is A2.
- **D12. Manual starts and reruns fall under the same rule as scheduled ones** (013, `run_start` and `run_rerun`: `conflict`; 207 A4). 304 makes the same two calls as `LimitedStarts`.
- **D13. No task, no timer, no clock, no I/O.** A waiting request is a waker in a list. Lightness budget; `CLAUDE.md`, “Clock”.
- **D14. No new dependency.**

## 4. Interface

Everything below is public in `pero_scheduler` and exported from its root. Nothing that exists changes.

### 4.1 Types of other crates that appear

`pero_engine::{Engine, Gate, StartedRun, StartRunError, RunStart, StepLauncher, ResultChecker}`; `pero_config::{Spaces, SecretProvider}`; `pero_state::{RunStore, WorkflowStore, HistoryStore}`; `pero_contracts::{SpaceName, WorkflowName}`; `pero_contracts::api::{RunRef, StepLoad}`; `pero_contracts::state::StepKey`; `pero_contracts::workflow::{OnOverlap, PoolName, Workflow}`.

### 4.2 The gate

```rust
/// The limits of one daemon: the gate of the engine.
pub struct Limits { /* private */ }

impl Limits {
    /// A gate that is held, with no place taken. `max_steps` is `Config::max_steps()`.
    pub fn new(max_steps: u32, spaces: Rc<Spaces>) -> Limits;

    /// Decides whether a new run of the workflow may be created, and keeps its place.
    pub fn reserve(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
        max_runs: NonZeroU32,
        on_overlap: OnOverlap,
    ) -> Result<Reservation, OverlapError>;

    /// Tells the gate of a run that `Engine::adopt` answered `Adoption::Driven` for.
    pub fn adopted(&self, started: StartedRun);

    /// Says that no further run will be adopted. The second call does nothing.
    pub fn release(&self);

    /// Whether the gate admits new runs and new attempts.
    pub fn is_open(&self) -> bool;

    /// The load under the global limit.
    pub fn steps(&self) -> StepLoad;

    /// The load of every pool that the steps of the space may name. Empty for a space
    /// that is not configured.
    pub fn pools_of(&self, space: &SpaceName) -> BTreeMap<PoolName, StepLoad>;
}

impl pero_engine::Gate for Limits {
    type RunPermit = RunPermit;
    type StepPermit = StepPermit;

    async fn run(&self, run: &RunRef, workflow: &Workflow) -> RunPermit;
    async fn step(&self, run: &RunRef, step: &StepKey, pool: Option<&PoolName>) -> StepPermit;
    async fn run_again(&self, run: &RunRef, workflow: &Workflow) -> RunPermit;
    async fn step_again(&self, run: &RunRef, step: &StepKey, pool: Option<&PoolName>)
    -> StepPermit;
}

/// One place of a workflow. Dropping it frees the place.
#[derive(Debug)]
pub struct RunPermit { /* private */ }

/// One place of the global limit and, for a step with a pool, one place of that pool.
/// Dropping it frees both.
#[derive(Debug)]
pub struct StepPermit { /* private */ }

/// The place of a run that is about to be created. Dropping it gives the place back.
#[must_use]
#[derive(Debug)]
pub struct Reservation { /* private */ }

impl Reservation {
    /// Ties the place to the run that was created for it.
    pub fn bind(self, started: StartedRun);
}
```

`Limits` is not `Clone`; it is shared as `Rc<Limits>`, which is what `Engine::with_gate` takes. `Limits`, both permits and `Reservation` are `'static` and not `Send`. A permit and a reservation stay valid when every `Rc<Limits>` is gone: they hold the state of the gate themselves.

### 4.3 The error

In `crates/pero-scheduler/src/error.rs`.

```rust
/// Why a new run of a workflow is not created now.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum OverlapError {
    /// `on_overlap: skip`, and the workflow has no place for a further run.
    #[error(
        "workflow {workflow} in the space {space} is at its limit of parallel runs ({max_runs}): a further run is skipped"
    )]
    Busy {
        space: SpaceName,
        workflow: WorkflowName,
        max_runs: NonZeroU32,
    },
    /// `on_overlap: queue`, and a run already waits.
    #[error(
        "workflow {workflow} in the space {space} is at its limit of parallel runs ({max_runs}) and a run already waits: the queue holds one run"
    )]
    QueueTaken {
        space: SpaceName,
        workflow: WorkflowName,
        max_runs: NonZeroU32,
    },
}
```

The fields are the arguments of the `reserve` call that was refused.

### 4.4 The starter

In `crates/pero-scheduler/src/start.rs`.

```rust
/// The engine behind the limits: the starter of the schedule.
pub struct LimitedStarts<S, P, L, H, C> { /* private */ }

impl<S, P, L, H, C> LimitedStarts<S, P, L, H, C>
where
    S: RunStore + WorkflowStore + 'static,
    P: SecretProvider + 'static,
    L: StepLauncher + 'static,
    H: HistoryStore + 'static,
    C: ResultChecker + 'static,
{
    /// Puts `limits` into the engine as its gate, with `Engine::with_gate`. The engine
    /// must not have started or adopted a run.
    pub fn new<G: Gate + 'static>(
        engine: Engine<S, P, L, G, H, C>,
        limits: Rc<Limits>,
    ) -> LimitedStarts<S, P, L, H, C>;

    /// The engine whose gate is `limits()`. A clone of it is the same engine.
    pub fn engine(&self) -> &Engine<S, P, L, Limits, H, C>;

    /// The gate.
    pub fn limits(&self) -> &Rc<Limits>;
}

impl<S, P, L, H, C> StartRuns for LimitedStarts<S, P, L, H, C>
where /* the same bounds */
{
    type Error = StartRunError;

    async fn start_scheduled(&self, due: &DueRun, entropy: u32) -> Result<Started, StartRunError>;
}
```

The implementation of `StartRuns` for `Engine` stays as it is (210 does not change); the daemon does not use it.

### 4.5 How a caller starts a run under the limits

The three lines that `LimitedStarts` makes for a scheduled run and 304 makes for `run_start` and `run_rerun`:

```rust
let reservation = limits.reserve(&space, &workflow, max_runs, on_overlap)?; // no await
let started = engine.start_run(start).await?;   // or engine.rerun(rerun).await?
reservation.bind(started);                      // before the next await
```

`max_runs` and `on_overlap` are `Workflow::max_runs()` and `Workflow::on_overlap()` of the accepted copy as the caller read it. What the caller needs of the `StartedRun` (`run_ref()`, `summary().clone()`) it takes before `bind`, which consumes it.

## 5. Behaviour

Numbered statements; a test case names the statement it checks.

### 5.1 Words

- **The gate** is one `Limits` value with everything that shares its state.
- **To ask**: the first poll of the future that a method of `Gate` returned. A future that was never polled has asked nothing, holds nothing and is counted nowhere.
- **A request**: a future of `Gate::run` or `Gate::step` that has asked and has not completed. **The order of arrival** is the order in which requests asked.
- **A place**: one unit of a limit. **Serving** a request gives it its places; from that moment the places count as taken, and the future completes at its next poll, or in its present poll when that poll is what served it.
- **The workflow of a run** is the pair `(run.space, run.workflow)`. The same name in two spaces is two workflows.
- **Held** and **open**: the two states of the gate (5.6).

### 5.2 General

- **L1.** `Limits::new(max_steps, spaces)` answers a gate that is held: `is_open()` is `false`, `steps()` is `StepLoad { limit: max_steps, running: 0, waiting: 0 }`, and every pool of every space has `running: 0, waiting: 0`.
- **L2.** The gate starts no task and no thread, sets no timer, reads no clock, opens no file and logs nothing but the lines of 5.9. Every method but the four of `Gate` is synchronous.
- **L3.** A future of the gate holds nothing before it asks. A request that is dropped leaves the order of arrival and holds nothing; when it had been served, its places are freed as by the drop of a permit (L8, L20).
- **L4.** The gate calls a waker only when its state is consistent and it holds no borrow of it, so a waker may call any method of the gate.
- **L5.** A permit or a reservation that is dropped after the last `Rc<Limits>` frees its place as always; nothing panics.

### 5.3 Steps and the global limit

- **L6.** On an open gate `Gate::step` with `pool: None` completes at its first poll when fewer than `max_steps` places of the global limit are taken. Its permit holds one place.
- **L7.** Otherwise the request waits. The key does not matter: a `StepKey::Step` and a `StepKey::Entry` take one place each (A1).
- **L8.** Dropping a step permit frees its places inside the call of `drop`, and inside the same call the gate makes one pass of L9.
- **L9. The pass.** Whenever a place of the global limit or of a pool is freed, a step request asks, a step request that waits is polled again (L53), or the gate opens inside `release()` (L29), the gate goes through the waiting step requests in the order of arrival and serves each one for which, at that moment, a place of the global limit is free and, when it has a pool, a place of that pool is free. A request that cannot be served stays where it is in the order. A gate that opens inside `Gate::run_again` makes no pass in that call (L52).
- **L10.** So a request that needs only the global limit is never served before an earlier one that needs only the global limit, and a request of a pool never before an earlier one of the same pool.
- **L11.** With `max_steps` 0 no `Gate::step` completes; `step_again` still answers (L24). The configuration never gives 0.

### 5.4 Pools

- **L12.** For `pool: Some(name)` the gate looks the pool up as `spaces.get(&run.space)` and then `pools().get(name)`. The pool is identified by its owner and its name, and its limit is the one found there.
- **L13.** Such a request is served only when a place of the global limit and a place of the pool are both free, and takes both in the same moment. While it waits it holds neither: a waiting request of a full pool takes no place of the global limit.
- **L14.** Two spaces that see the same pool share its places: a pool of the main file is one pool for every space, and a pool of a parent is one pool for the parent and every child that does not define the name itself. A pool with the limit 2 admits 2 steps of all of them together.
- **L15.** A child that defines a pool under a name that its parent also has owns a pool of its own: the steps of the child count there and not in the pool of the parent.
- **L16.** When the space of the run is not configured, or the space has no pool of that name, the request is treated as one with `pool: None`: it needs a place of the global limit only, and the gate logs one line at `warn` (L47). A6.
- **L17.** The permit of a step with a pool frees both places in one call of `drop`, and then one pass of L9 follows.

### 5.5 Runs of one workflow

- **L18.** On an open gate `Gate::run(run, workflow)` completes at its first poll when fewer than `workflow.max_runs()` places of the workflow of the run are taken and no earlier request of the same workflow waits. Its permit holds one place of that workflow.
- **L19.** Otherwise the request waits. Requests of one workflow are served strictly in the order of arrival: the first waiting request is served when the places taken are fewer than the `max_runs` of the `workflow` argument of that request, and no later request of the workflow is served before it, whatever its own `max_runs`.
- **L20.** Dropping a run permit frees its place inside the call of `drop`, and inside the same call the gate serves the waiting requests of that workflow as far as L19 allows.
- **L21.** Workflows do not affect one another, and there is no limit on the number of runs of the daemon. A run permit takes no place of the global limit on steps.
- **L22.** The gate never refuses and never completes a `Gate::run` for a reason other than a free place. A run that asks without a reservation waits in the order like every other.

### 5.6 What a restart found, and the held gate

- **L23.** `Gate::run_again` completes at its first poll, always: on a held and on an open gate, with or without a free place, with or without waiting requests. It takes one place of the workflow of the run; the places taken may then be more than `max_runs`. Its permit is an ordinary `RunPermit`.
- **L24.** `Gate::step_again` completes at its first poll, always. It takes one place of the global limit and, for a pool that is found as in L12, one place of that pool, above the limits if need be; an unknown pool is handled as in L16. Its permit is an ordinary `StepPermit`.
- **L25.** While more places are taken than a limit allows, nothing is served under that limit; serving goes on when enough permits were dropped (L9, L19). `StepLoad::running` may be greater than `StepLoad::limit`.
- **L26.** While the gate is held, no `Gate::run` and no `Gate::step` completes. They are requests: they keep their order of arrival and count as waiting.
- **L27.** `adopted(started)`, by `started.summary()`:
  - status `running` or `needs_attention`, on a held gate: the run is **awaited**, unless this run has already asked `Gate::run_again` since `new`. An awaited run stops being awaited when it asks `Gate::run_again`. On an open gate nothing happens for such a run.
  - status `queued` without `cancel_requested`, on a held or an open gate: the run gets a bound reservation of its workflow, as if `reserve` had allowed it and `bind(started)` had been called; nothing is decided and nothing is refused. An `adopted` that comes after such a run has asked `Gate::run` is the mistake of L38: the reservation then counts beside the request or the permit of the same run, one waiting run too many for its workflow, until the run task has ended and L37 removes it. That is why the caller hands the `StartedRun` over before its next `await`.
  - anything else: nothing.

  In every case the gate does not keep the run from ending: it only drops the `StartedRun` or keeps it for L37.
- **L28.** The gate opens when `release()` has been called and no run is awaited. That is inside the call of `release()`, or inside the call of `Gate::run_again` of the last awaited run, before that call completes. In the second case the place of that `run_again` is taken before anything is served (L52).
- **L29.** When the gate opens, inside the same call, it serves the waiting run requests of every workflow (L19). A gate that opens inside `release()` also makes one pass of L9 inside that call. A gate that opens inside `Gate::run_again` serves no step request inside that call: L52 and L53 say what it does.
- **L30.** An open gate stays open: `adopted` and `release` never hold it again, and no run is awaited on an open gate.
- **L31.** `Gate::run_again` and `Gate::step_again` of a run that `adopted` never named, which a cancel or a resume from outside the list of the engine makes (204 RS2, 208 PM2), are L23 and L24 like every other.

With E2 and E3 the counts are complete whenever a step request is served after the opening.

- At an opening inside `release()` every adopted run that already ran has asked `run_again` in an earlier poll of its run task, and made its `step_again` calls in that same poll (E3). The pass inside the call sees them all.
- At an opening inside `Gate::run_again` the run that opens has not told its open attempts yet: it makes its `step_again` calls after `run_again` has answered (E2), in the same poll of its run task (E3). Places count as taken from the moment a request is served, not from its next poll, so nothing may be served for steps inside that call. The pass is made by the first event of L53, and each of them comes after those `step_again` calls: a step request that waits belongs to another run task, which is polled later; a step request of the opening run asks only after its `step_again` calls (E2); and a place is freed either by another task, which is polled later, or by the opening run itself when it records the end of an attempt that had ended while the daemon was down, which it does only after the poll of its set in which all its `step_again` calls were made (E3). Every other adopted run asked `run_again` earlier and has its counts in, as at an opening inside `release()`.

The run places need neither E3 nor the later pass: an awaited run stops being awaited exactly by asking `run_again`, so at either opening every run that was found running holds its place, and the place of the run that opens is taken first (L52).

What holds when a store gives way inside a take-up is K3.

### 5.7 The decision before a run is created

For one workflow:

- **holding**: its run permits that are alive, its requests that were served and whose future has not been polled since, and its awaited runs (L27);
- **waiting**: its requests at `Gate::run` that were not served, and its reservations (L34 to L37).

- **L32.** `reserve` is synchronous and does not look at whether the gate is held or open, nor at whether the space or the workflow is configured.
- **L33.** `reserve(space, workflow, max_runs, on_overlap)` is allowed exactly when `waiting < free + queue`, where `free` is `max_runs − holding`, or 0 when that is negative, and `queue` is 1 for `OnOverlap::Queue` and 0 for `OnOverlap::Skip`. A refusal is `OverlapError::Busy` for `Skip` and `OverlapError::QueueTaken` for `Queue`, and changes nothing in the gate.

  | `max_runs` | `on_overlap` | holding | waiting | answer |
  | --- | --- | --- | --- | --- |
  | 1 | skip | 0 | 0 | allowed |
  | 1 | skip | 1 | 0 | `Busy` |
  | 1 | skip | 0 | 1 | `Busy` |
  | 1 | queue | 1 | 0 | allowed: the run will wait |
  | 1 | queue | 1 | 1 | `QueueTaken` |
  | 1 | queue | 0 | 1 | allowed |
  | 1 | queue | 0 | 2 | `QueueTaken` |
  | 2 | skip | 1 | 0 | allowed |
  | 2 | skip | 1 | 1 | `Busy` |
  | 2 | queue | 2 | 0 | allowed |
  | 1 | queue | 3 | 0 | allowed: the queue holds one run also above the limit |
  | 1 | queue | 3 | 1 | `QueueTaken` |

- **L34.** A reservation counts as waiting from the answer of `reserve`. It is not in the order of arrival: it never delays or blocks a request at `Gate::run`.
- **L35.** Dropping a reservation that was not bound removes it.
- **L36.** `bind(started)` ties the reservation to the run `started.run_ref()`. It is removed when that run asks `Gate::run`: the request takes its place, so `waiting` does not change.
- **L37.** A bound reservation whose run task has ended is removed without the run having asked. The gate finds this out at the next `reserve` of that workflow and nowhere else: before it counts, it looks once at every bound reservation of the workflow and removes those whose run task has ended. The look is one poll of `StartedRun::end()` with a waker that does nothing, made outside the cooperative budget of Tokio (`tokio::task::coop::unconstrained`): under the budget the handle of a task that has ended answers as not ended once the calling task has used its budget up, and `reserve` would refuse a run for a place that is free. So a run that was cancelled before it asked (E1) does not keep its workflow at its limit. The rule does not ask why the run task ended; in the engine as it is merged, a cancel before the first poll is the only way a run task ends without asking.
- **L38.** A `bind` that comes after its run has asked `Gate::run` is a mistake of the caller: the reservation is then not removed by L36 and stays until L37 finds the run task ended; until then it counts as one waiting run beside the request or the permit of the same run. The caller avoids it by binding before its next `await` (section 4.5). The same holds for an `adopted` of a `queued` run that comes late (L27).

### 5.8 The scheduled start

- **L39.** `LimitedStarts::new(engine, limits)` keeps the engine that `engine.with_gate(Rc::clone(&limits))` answers; `engine()` gives it and `limits()` the same `Rc`.
- **L40.** `start_scheduled(due, entropy)` first calls `reserve(&due.space, &due.workflow, due.max_runs, due.on_overlap)`. When it is refused, the answer is `Ok(Started::Skipped)`: `Engine::start_run` is not called, the store is not called, no run exists, and one line is logged (L46).
- **L41.** When it is allowed, it calls `Engine::start_run(RunStart::scheduled(due.space.clone(), due.workflow.clone(), due.scheduled_for, due.interval, entropy))`. An error is handed on unchanged, and the reservation is dropped before the answer.
- **L42.** On `Ok` it binds the reservation to the started run with no `await` in between and answers `Ok(Started::Run(run_ref))`.
- **L43.** It awaits nothing but that one call of `start_run`, so it never waits for a place: a run that has none exists as `queued` and waits at `Gate::run` inside its own run task. It uses the one entropy value it was given and takes none itself.

### 5.9 The load and the log

- **L44.** `steps()` is `StepLoad { limit: max_steps, running, waiting }`: `running` counts the places of the global limit that are taken, `waiting` every step request that was not served, whether it waits for the global limit, for its pool or for the opening of the gate.
- **L45.** `pools_of(space)` has one entry for every pool of `spaces.get(space)?.pools()`, under the name by which the space sees it: `limit` is the limit of the pool, `running` the places of that pool that are taken, by whatever space, and `waiting` the step requests of that pool that were not served, from whatever space. Two spaces that share a pool show the same numbers. A space that is not configured gives an empty map.
- **L46.** A skipped scheduled start (L40) is logged once at `info`, with the space, the workflow, the fire time and the text of the `OverlapError`. It is the second line at `info` for that fire time: the scheduler of 210 logs that the fire time was skipped, without a reason (`scheduler.rs`), and that line does not change. The line of L46 stays at `info` because it is the one that says why; with the defaults and a run that needs attention (A2) these are two lines for every fire time.
- **L47.** A pool that is not found (L16) is logged once for each call at `warn`, with the space, the workflow, the run id, the key of the step and the name of the pool.
- **L48.** The opening of the gate is logged once at `info`, with the number of run places that are taken when the run requests of the opening have been served. The line names no number of step places: at an opening inside `run_again` the attempts of the run that opens are not counted yet (L52).
- **L49.** No line holds more than names, ids, numbers and the fixed texts above.

### 5.10 Memory

- **L50.** What the gate keeps for a workflow exists only while the workflow has a permit, a request, a reservation or an awaited run; what it keeps for a pool only while a place of the pool is taken. When the last of them is gone, nothing of the workflow or the pool is left in the gate. While the gate is held it keeps one more thing, which L27 needs: a note of every run that has asked `Gate::run_again` since `new`, so that a late `adopted` does not await it. These notes are dropped, all of them, when the gate opens, and none is made on an open gate.
- **L51.** A gate on which nothing runs and nothing waits holds the `Rc<Spaces>` it was given, the number `max_steps` and empty collections: its size does not depend on the number of workflows or of pools.

### 5.11 Added in iteration 2: the opening inside `run_again`

- **L52. What that opening does.** Inside the call of `Gate::run_again` that opens the gate, in this order: the place of the run is taken (L23); the gate is open, and `is_open()` says so from then on; the waiting run requests of every workflow are served (L19), against a count that already holds that place; every step request that waits is woken, and none is served. After the call these step requests still wait: they keep their order of arrival and count in `StepLoad::waiting`, also when places are free.
- **L53. The pass after it.** A step request that waits makes one pass of L9 whenever it is polled, before it answers, and completes in that poll when the pass serves it. On a held gate the pass serves nothing (L26), and on an open gate whose counts have not changed since the last pass it serves nothing either, so it shows only after an opening inside `run_again`. The pass that such an opening left out is made by the first of these that comes: the poll of a step request that waits, which the wake of L52 brings about with no further event; a step request that asks (L9); a freed place (L8). Whichever makes it, the requests are served in the order of arrival (L10). `Gate::step_again`, `Gate::run`, `Gate::run_again`, a run permit that is dropped and the synchronous methods of `Limits` other than `release` serve no step request. For `step_again` this is what the whole rule is for: a run that opens the gate tells its attempts one by one, and a pass between two of them would be measured against a count that lacks the later ones (cases 78 and 90).
- **L54. An awaited run always asks.** By E6 the run task of every run that the gate awaits asks `Gate::run_again` at its first poll. So a cancel of an awaited run does not keep the gate held: the run asks, its open attempts are told and hold their places until they have ended, and the gate opens as for every other run. A run that the engine gave up was never handed to `adopted`, because no `StartedRun` exists for it, and a give-up of a run that nobody adopted asks no gate and changes nothing in it. The gate has no other way out of the held state: a `release()` that is never called, or an `adopted` with the `StartedRun` of an engine that has another gate, holds it for good (section 8, the rows of 212 and 300).

An implementation may keep a mark that a pass is owed, or make the pass at every poll of a waiting request; the two cannot be told apart from outside, and L53 is written in the second form.

## 6. With the engine

What follows from section 5 and E1 to E6, and what the acceptance cases with the real engine show.

- **X1.** With `max_steps` 1, of two steps that are ready the second command is started only after the end of the first attempt was recorded; until then the step reads `waiting`, and `steps()` says `running: 1, waiting: 1`.
- **X2.** A hook command waits for a place of the global limit like a step, and gets it in the order of arrival.
- **X3.** With a pool of the limit 1, the step of a second run that names the pool waits while the steps of that run without a pool start.
- **X4.** With `max_runs: 1` and `on_overlap: skip`, a scheduled start while a run of the workflow is active answers `Started::Skipped`, and no run is created; after that run has ended, the next start creates one.
- **X5.** With `on_overlap: queue`, the second start creates a run that stays `queued` and starts nothing, the third is skipped, and the queued run goes to `running` when the first has ended. A run that waits so is cancelled like every queued run, and its place in the queue is free afterwards.
- **X6.** A run that rests in needs attention keeps its workflow at its limit until a cancel has ended it (D11).
- **X7.** A run that is cancelled before its run task asked for a place does not keep its workflow at its limit (L37).
- **X8.** After a restart, with the adoptions in any order: a run that was found `queued` stays `queued` while a run of the same workflow that was found `running` holds the only place, and a step that is ready is not started while an attempt that was found running holds the only place of the global limit or of its pool.
- **X9.** Between the adoptions and the first poll of any run task, `reserve` already counts every adopted run (L27).
- **X10.** Through the real `Scheduler`: a fire time that is skipped is settled like one that started a run (210 S13), the turn does not wait for a place, and a run that waits in the queue of one is `Started::Run`.
- **X11.** Added in iteration 2; it says the second half of X8 for the run that X8 did not name. After a restart, with the adoptions in either order: a step that is ready in a run that was found `running`, which is the state of every run that waited for a place when the daemon stopped, is not started while an attempt that was found running in another run holds the only place of the global limit or of its pool. `steps()` then says one running and one waiting, and for a pool `pools_of` says the same of the pool. The step is started when that attempt has ended. When a place is free at the opening, the step is started with no further event (L52, L53).
- **X12.** Added in iteration 2. A cancel of a run that was found running, made while the gate is held, does not keep the gate held (L54), and the attempt of that run holds its place until it has ended. A run that `Engine::adopt` gives up, and a run that `Engine::cancel` gives up while the gate is held for another run, neither hold the gate nor take a place.
- **X13.** Added in iteration 2. The `always` commands of a run that is cancelled wait for a place of the global limit like every command (A1), so the cancel lasts until they got one and ended (K7).

## 7. What does not change, and what is not built

- `pero_engine::Gate` is filled as it is. No statement of this design asks for a change of `pero-engine`. Open point, not a task, and about a store that gives way and about nothing else: with the file store the step counts are complete before anything is served after the opening (L52, L53, E3). Over a store that gives way to other tasks inside a write of a take-up, which the first version does not have, they can come late (K3). A signal from the engine that an adopted run has told all its counts would remove that dependency; it would be a task of `pero-engine` of its own, for the backlog, when such a store is built. This design does not ask for it.
- From 208 (resume), whose design was approved while this one was written: nothing is built. A run that rests keeps its run permit through a resume and asks no gate (PM1, PM4, PM5); a run that is resumed from outside the list asks `Gate::run_again`, which is L23 and L31, and that it answers at once is what keeps such a run from reading `running` while nothing of it starts (PM2, KL12); the new attempt of a lost step asks `Gate::step` like every attempt (PM3, L6).
- The contracts do not change: `StepLoad` is used as it is.
- `crates/pero-scheduler/src/scheduler.rs`, `read.rs`, `manual.rs` do not change. `start.rs` and `error.rs` get the additions of 4.3 and 4.4; `lib.rs` gets the module, the exports and a paragraph of its documentation. `Cargo.toml` gets one feature of a dependency it already has (section 10).
- No frozen file under `tests/acceptance/` changes.

## 8. Rows for the board

For each task, first the paragraph that its row gets, in board form, for the design reviewer to confirm; then what the designer of that task may want to know beyond it. The three row texts and the line for the follow-up list are those of design review 1, section 4, word for word; the resolution of finding 1 that iteration 2 took changes nothing that they say.

### 212 (recovery), in this crate

For the row: From 211 design 1: the gate of the daemon is pero_scheduler::Limits, and it starts held: it admits nothing through Gate::run and Gate::step and counts Gate::run_again and Gate::step_again at once. For every Adoption::Driven 212 hands the StartedRun to Limits::adopted in the turn in which adopt answered, before its next await, because a queued run that is handed over after it has asked Gate::run is counted twice until it ends; after the last adopt call, also when one failed, it calls Limits::release once, before Scheduler::release. The gate opens by itself when every adopted run whose status is not queued has asked Gate::run_again. A run whose adoption failed is not named to the gate, so no limit counts its steps; 212 says what becomes of it. Its tests with the real engine show that after the recovery Limits::is_open is true, that a run found queued does not overtake a run found running of the same workflow, and that a ready step of a run found running is not started while an attempt found running holds the only place, with the markers in both orders.

Beyond the row. `adopted` consumes the `StartedRun`; what 212 wants of it (the summary, the run reference) it takes first. A late `adopted` cannot hold the gate for a run that already ran: a run that has asked `run_again` is not awaited (L27). For a run that was found `queued` a late `adopted` is the mistake of L38: the run is then counted twice, as a request or a permit and as a bound reservation, until its run task has ended, which is the reason the row gives for the call before the next `await`. `release` before `Scheduler::release` is not needed for the counts, which `reserve` has from `adopted` on (X9); it keeps the order readable. `release` may come while requests of adopted runs already wait: it opens the gate only when no run is awaited, and serves inside the call only then (L29, case 80). A cancel that arrives during the recovery needs nothing of 212 for the gate (L54, X12). Nothing of 211 waits for 204 or 208: a cancel or a resume that takes up a run outside the list asks `run_again` and is counted at once (L31).

### 304 (the run commands of the daemon)

For the row: From 211 design 1: run_start and run_rerun call Limits::reserve with max_runs and on_overlap of the accepted copy they read, before Engine::start_run or Engine::rerun, and Reservation::bind with the StartedRun before their next await; a refusal of reserve is the conflict of 013 for both commands, with the text of the OverlapError, and the order of the checks of 013 (not found, invalid, conflict) is kept by 304, which answers the conflict only when the engine would not have refused the call for an earlier reason. A run that waits in the queue of one is answered as a run with the status queued. run_cancel and run_resume call nothing of 211. daemon_status takes DaemonStatus.steps from Limits::steps and the pools of each space from Limits::pools_of.

Beyond the row. `reserve` is synchronous and cheap, so 304 may call it, drop the reservation and call it again. One way to keep the order of 013: make the checks that lead to `not_found` and `invalid` first, then `reserve`, then the engine call; an error of the engine after a successful `reserve` drops the reservation (4.5). The values that 304 reads may be one version behind the copy the run gets, the allowance of 200 R9 (K2).

### 300 (the assembly)

For the row: From 211 design 1: the assembly builds one Rc of Limits from Config::max_steps and the Rc of Spaces that the engine has, with the system space in it, and one LimitedStarts around the engine before the engine starts or adopts anything; Scheduler::load gets the LimitedStarts as its starter, and 212, 304 and every other user get the engine of LimitedStarts::engine and the gate of LimitedStarts::limits, never an engine with another gate. The gate starts held and admits nothing until Limits::release is called, which the recovery of 212 does; an assembly that runs no recovery calls it itself before the first start. Its acceptance tests show one scheduled run that is skipped because its workflow is at its limit, and one step that waits for a pool that a workflow of the parent space holds. The lightness tests run with the gate in place.

Beyond the row. `Engine::with_gate` gives an engine with an empty list of runs, which is why the gate goes in first. The gate has no task to spawn and nothing to stop. A gate that is never released admits nothing: every run that is created stays `queued` and every step `waiting`, with no error and no log line, which is why the row names who calls `release` (L54).

### For the follow-up list, not a row

For the list: Of the unit tests that the code review of 210 left for 211 and 212, 211 takes the findings 2 and 4; the findings 3, 5 and 6 stay on the list, for 212 or the backlog.

The reason. Finding 2 and finding 4 (section 9.4) are both about what a start and its `max_runs` and `on_overlap` get. Findings 3, 5 and 6 (a paused state that cannot be read, a write that waits, three log and order statements) have nothing to do with limits.

For the contracts owner, not a row and nothing for this task (design review 1, finding 11): if A1 stands, the documentation of `StepLoad` in `crates/pero-contracts/src/api/daemon.rs`, “The steps that are running now”, should say that the numbers of the daemon also count hook and notification commands.

## 9. How it is tested

### 9.1 One new acceptance target

`tests/acceptance/tests/scheduler_limits/`, a folder with `main.rs`; the manifest of the acceptance crate needs no change. Everything is in process, on `#[tokio::test(flavor = "local")]`, with `ManualClock` where a clock is needed; no case starts a `pero` binary or a real wrapper, and none waits for real time.

It takes four frozen support files in unchanged, by path and never as a copy. The module names are fixed by the files themselves: the kit of 203 refers to `crate::support`, and the kit of 204 to `crate::support` and `crate::adopt_kit`.

```rust
#[path = "../engine_core/support.rs"]
#[allow(dead_code)]
mod support;

#[path = "../engine_adopt/kit.rs"]
#[allow(dead_code)]
mod adopt_kit;

#[path = "../engine_cancel/kit.rs"]
#[allow(dead_code)]
mod cancel_kit;

#[path = "../scheduler_schedule/support.rs"]
#[allow(dead_code)]
mod bench;
```

- `bench::Bench::with_spaces(now, main, space_files)` reads `Spaces` from configuration text, which is how a case gets pools, a parent and a child (`[pools]` and `parent = "…"` in a space file, `[pools]` in the main file). It also gives the `FileStore` and the recording store around it for the cases through the real `Scheduler`.
- `support::Fixture` gives the recording store, the spaces (`fixture.spaces`, which the gate of an engine case is built over) and a launcher whose attempts the test ends by hand, for several runs of the one workflow `w` of the space `demo` (`start_with`, `launch_of`, `end_of`). `support::workflow_of(body)` gives a `Workflow` for the direct cases; `max_runs` and `on_overlap` are the two members of the block `concurrency` of the workflow text, as in `concurrency: {max_runs: 2, on_overlap: queue}` before `steps:`.
- `adopt_kit::Kit` seeds runs as an earlier daemon left them (`seed_with` takes any `NewRun`, so a case can seed two runs of `w`) and builds an engine for any gate (`engine_gated`), for the cases of a restart. `Kit::with_space_file` with `[pools]` and then `Fixture::accept` is how a restart case gets a pool in the space `demo`.
- `cancel_kit::Rig` is the kit around both with a launcher that can be asked to stop; a case that calls `Engine::cancel` uses it, because the recording launcher of the fixture fails a case at a stop. It serves every other engine case as well. Its engine takes the gate through `LimitedStarts::new(rig.engine(), limits)` or `with_gate`. The rig has no constructor with a space file, so an engine case with a pool stands on the kit or the fixture.

The target adds its own files beside `main.rs` for what the four do not have: a helper that polls a future once, builders for a `RunRef` of any space and workflow, and, for the cases through the real `Scheduler`, a secret provider without secrets and a launcher that ends an attempt when it is asked to stop and never otherwise.

Some cases of iteration 2 (74 to 78) make the gate calls of a run by hand. They adopt one run with the real engine, which is the only way to a `StartedRun` for `adopted`, and after that they do not let the tasks run: nothing in the case gives way, so the run task is never polled and the case itself calls `Gate::run_again` and `Gate::step_again` for that run, with the run reference and the workflow of the seed. This shows what one call of the gate does, which a case that lets the engine run cannot separate.

### 9.2 Direct cases

Most cases call the gate directly: they build `Limits`, call the four methods of `Gate` with run references and workflows made by hand, poll the futures once or to completion and drop permits, and read `steps()`, `pools_of()`, `is_open()` and the answers of `reserve`. No engine and no store take part.

### 9.3 Cases with the engine

The statements X1 to X13, through `Fixture`, `Kit`, `Rig` and the real `Scheduler`. They also hold E1 to E6 against the merged engine.

### 9.4 Unit tests

In `crates/pero-scheduler/src/`, written by the developer: the log lines (L46 to L48), L4, L50 and L51, which only the inside of the crate shows, and the two tests from the code review of 210:

- finding 2: the starter of the unit bench gets a switch that makes `start_scheduled` wait; a turn that is dropped inside the start and a second turn make one call for that fire time (210 S4, S13);
- finding 4: two changes of a schedule in a row, and `max_runs` and `on_overlap` of the `DueRun` follow a copy with another schedule (210 S41, S47).

## 10. Files and dependencies

The task owns the crate `pero-scheduler` and touches:

- `crates/pero-scheduler/src/limits.rs`, new, and files below `crates/pero-scheduler/src/limits/` if the developer splits it;
- `crates/pero-scheduler/src/start.rs` (4.4), `error.rs` (4.3), `lib.rs`, `tests.rs` or a test file of the new module;
- `crates/pero-scheduler/Cargo.toml`: the feature `rt` of `tokio` under `[dependencies]`, for `tokio::task::coop::unconstrained` (L37). `tokio` is already a dependency of the crate and `rt` is built into every binary of the workspace, so nothing new is compiled. No dependency is added, and the features `rt-multi-thread` and `full` stay off.

The acceptance test author owns `tests/acceptance/tests/scheduler_limits/`. Nothing else changes; what other crates need is in section 8.

## 11. Split

None. The gate, the reservation and the starter are one mechanism with one state, and each is small; a reviewer reads them in one session. Should code review not converge, the cut is the held gate (5.6 with `adopted` and `release`), which could move to a task of its own before 212; it is not proposed now.

## 12. Assumptions

Also in `docs/open-questions.md`, section “211-scheduler-limits”. A1, A2 and A6 are for the person.

- **A1, for the person.** A hook or notification command takes a place of the global limit like a step. Choices: (a) as assumed; (b) only steps count, and hooks and notifications run beside the limit, at most one at a time for each run that is closing.
- **A2, for the person.** A run that needs attention keeps the place of its workflow (200 A18, 203 A2). Under this task it means: a workflow with `max_runs: 1` starts no further run, by the schedule or by hand, until that run is resumed or cancelled; with `on_overlap: skip` every fire time in between is skipped and logged, with `queue` one run waits.
- **A3.** When the queue of one is taken, the new run is skipped and the run that waits stays. Nothing replaces a run that exists.
- **A4.** Requests are served in the order of arrival; there are no priorities and no fairness between workflows or spaces beyond that order. A step request whose pool is full is passed by later requests that can run.
- **A5.** There is no limit on the number of runs of the daemon; only steps have a global limit.
- **A6, for the person.** A step that names a pool which its space no longer has, which can only come from a change of the configuration under an accepted workflow, runs under the global limit alone, and the daemon logs a warning for each start. Choices: (a) as assumed; (b) the step waits until the pool exists again, which is until a restart with another configuration; (c) the attempt fails, which needs a refusing gate and so a change of `pero-engine`.
- **A7.** `reserve` measures against the `max_runs` and `on_overlap` that its caller read; `Gate::run` measures against the `max_runs` of the copy of the run. They differ only when a version was accepted in between (K2).
- **A8.** With `on_overlap: queue` one run may wait also when more runs hold a place than `max_runs` allows, which only a restart or a lowered `max_runs` brings about.
- **A9.** A manual start and a rerun are refused by the same rule as a scheduled start is skipped (013). A rerun gets no rule of its own (207 A4).
- **A10.** `StepLoad::waiting` counts also what waits only because the gate is still held at a start of the daemon.

## 13. Known limits

- **K1.** A notice without a run (`Engine::notify_failed`, 206) asks no gate, so its commands run beside the global limit. It is the engine’s statement; 211 cannot count what it is not asked for.
- **K2.** A version of the workflow that is accepted between the caller’s reading and the creation of the run can give the run a lower `max_runs` than `reserve` measured against. The run then waits at `Gate::run` although `on_overlap` is `skip`, or two runs wait although the queue holds one. Nothing is lost; the allowance is that of 200 R9.
- **K3.** It is about a store that gives way and about nothing else. Over a store that gives way to other tasks inside a write of a take-up, an adopted run can stand between its `run_again` and its `step_again` calls while another task is polled. A step request that is served in that gap, by the pass of an opening inside `release()` or by a pass of L53, is measured against counts that lack the open attempts of that run, so for a while more steps can run than a limit allows, by at most the number of attempts that were found open. The file store never gives way (E3), and the first version has no other store. What design 1 had with the file store too, a step served inside the `run_again` call that opens the gate, is removed by L52. The run limit does not depend on any of this.
- **K4.** A run whose adoption failed is unknown to the gate, and its steps, if any still run, are counted by no limit (212).
- **K5.** A bound reservation whose run ended without asking is removed at the next `reserve` of its workflow (L37), not earlier. Until then the gate keeps one small entry and the `StartedRun`; nothing decides on it in between, because only `reserve` reads it. The look itself does not depend on how much the task that calls `reserve` has done in its poll (L37).
- **K6.** A step that waits for a place reads `waiting`, or `waiting_for_retry` with a `retry_at` that has passed (208 PM3), and the run state does not say what it waits for. `daemon_status` shows the numbers.
- **K7.** A cancel of a run whose `always` commands wait for a place of the global limit lasts until they got one and ended (204 HK4 with A1).

## 14. Later features

Nothing is built for them. Catch-up and run for a period “within the limit on parallel runs” need more than a queue of one or feed their runs one at a time; the gate itself orders any number of requests (L22), so neither changes the gate. The coordinator reads the load of a daemon through the API, which `steps()` and `pools_of()` feed.

## 15. Cost

- Memory: `Limits` is one allocation of fixed size plus empty collections while nothing runs. For 100 workflows at rest it holds nothing per workflow (L50, L51). While a workflow has a run, it costs one entry with its two names and three small collections; a waiting request costs one entry with a waker.
- CPU: nothing runs while nothing asks. A freed place costs one pass over the waiting requests. An opening inside `run_again`, which happens at most once in the life of a daemon, wakes each waiting step request once; with a mark that a pass is owed the first of them makes the one pass, and without the mark each makes one (L53).
- Nothing waits or polls while the daemon is idle: the gate has no task, no timer and no sleep (L2). The pass that an opening leaves out is made by a request that was woken, not by a task of the gate (D13).

## 16. Verified and not verified

The designer built a throwaway prototype of the interface of section 4 in a scratch copy of the tree at main b160ce5, once for each iteration, and ran it on macOS only (rustc 1.101.0, offline, a build folder of its own). The developer does not read it, and it is not the implementation. The design reviewer wrote a prototype of their own from iteration 1 and ran it; what that showed is named as theirs.

### 16.1 Iteration 2

The prototype of iteration 2 has the opening of L52 and L53 and the look of L37 outside the budget. Shown by a run:

- Eleven probe tests in the crate, on the gate alone: the eight of iteration 1 again, and three new ones. An opening inside `release()` serves inside the call (L29, case 31). A served request of a pool that is dropped before its next poll gives both places on (L3, case 87). The handle of a run task that has ended answers as not ended to a task that has used up its cooperative budget, and as ended through `tokio::task::coop::unconstrained`: finding 5 of design review 1, which the review stated without a run, holds as stated, and so does its remedy.
- Twenty-eight probe tests with the merged engine in the test process, on the four frozen support files taken in by path, all passing. The store of these probes is the file store, behind the recording store of the fixture, which passes every call on to it and adds no point at which a task gives way (E3):
  - finding 1: a run found `running` with a step that is ready and a run found `running` with an open attempt, adopted in both orders; for the global limit `steps()` is `{1, 1, 1}` and nothing is launched, for a pool the pool says `{1, 1, 1}` and the daemon `{8, 1, 1}`; the step is launched after the attempt that was found has ended (cases 69 to 72). With two places the step is launched with no further event, in both orders (case 73);
  - the opening by hand, call by call: no step is served inside the `run_again` that opens, also with a place free; the place of that run is taken before a run request is served; a waiting request that is polled makes the pass, in the order of arrival, and completes in the poll that serves it; a new request makes the pass and does not overtake; a freed place makes the pass; `step_again`, `Gate::run`, a dropped run permit and the synchronous methods make none (cases 74 to 78);
  - the neighbours of the fault: the first opening with no run to wait for, with a run found `queued` and with nothing adopted (cases 79 and 2); `release` while requests of adopted runs already wait, in both orders (case 80); a cancel of an awaited run while the gate is held (case 81); a run that `adopt` gives up, and a run that `cancel` gives up while the gate is held for another (cases 82 and 83); a run that opens the gate and has an attempt that ended while the daemon was down, so that it frees a place in the poll of the opening (case 89); a run that opens the gate with two open attempts under a limit of two (case 90); the last two in both orders;
  - statements that had no case: the `always` command of a cancelled run waits for a place (case 84), a `bind` that comes late (case 85), `adopted` on an open gate (case 86), the look of L37 made by a task that has used up its budget (case 88), and the launcher of case 67, whose attempt ends when it is asked to stop: a cancelled run then reads `cancelled` and the next scheduled start creates a run.
- Four seeded faults, each run against the twenty-eight, so the probes are not empty:
  - a step served inside the `run_again` that opens, which is design 1: ten fail, namely the forms of the cases 69, 71, 89 and 90 with the ready run adopted first, five of the six by hand (74, both forms of 75, 77, 78) and the cancel of an awaited run (81);
  - the wake of L52 left out: one fails, by its watchdog, the step that should start with no further event (case 73 with the ready run first);
  - a pass made inside `step_again`: two fail, the cases 78 and 90, the second with `steps()` at `{2, 3, 1}`: a step started beside the two attempts that were found;
  - the look of L37 made under the budget: one fails, case 88: the start after a run that was cancelled before it asked is skipped.

### 16.2 The design reviewer, on iteration 1

By the review (section 7 there): the fault of finding 1 in two of three forms; a prototype written from section 4 alone compiles against the unchanged `Gate` and `StartRuns`; the four `#[path]` lines build together and are clean under `cargo clippy -- -D warnings`; and the forms of the cases 44, 51, 58, 59, 60, 61 and 62, which iteration 1 listed as not shown. X10 through the real `Scheduler` with a run that never ends (the form of cases 63 and 64) ran there too.

### 16.3 Iteration 1

Shown by a run:

- `Limits` compiles against `pero_engine::Gate` as it is, with the four methods as `async fn` and permits that hold the state; `LimitedStarts` compiles against `StartRuns` with `Engine::with_gate` inside `new`, and no implementation collides with the one of `Engine`.
- Eight probe tests in the crate, on the gate alone: the order of arrival of steps (cases 5 to 7), a served request that is dropped and a future that never asked (cases 3 and 10), a pool shared with the parent and a pool of a child under the same name (cases 16 and 17, with `pools_of` of a space that is not configured), a full pool that is passed and the earlier request of the pool going first (case 14), the strict order of runs with two values of `max_runs` (case 26), the held gate that counts `run_again` and `step_again` before it admits (case 33), the twelve rows of the table of L33 (case 34), a reservation that is given back and delays no request, with the text of `Busy` (cases 38 and 39).
- Three probe tests with the merged engine in the test process, on the rig of the cancel target, which also show that the four frozen support files can be taken in by path under the module names of section 9.1: (1) a scheduled start, a cancel of that run before its run task was polled, `Skipped` while the task has not ended, and `Run` afterwards, which is L37 with one poll of `StartedRun::end()` under a waker that does nothing; then `Skipped` while a run is active, one run that waits with `queue`, the next skipped, and the queue free after a cancel of the run that waits (X4, X5, X7, E1); (2) a restart with a run found `queued`, adopted first, and a run found `running` with an open attempt, `max_runs` 2 and a global limit of 1: `reserve` counts both before any task ran, the gate is held after `release` and open after the tasks ran, the attempt that was found running holds the place and the step of the other run waits, `steps()` being `{1, 1, 1}` (X8, X9, E2, E3); (3) the same two runs with `max_runs` 1: the run found `queued` stays `queued` (X8).

### 16.4 Not shown by any run

- anything on Linux; `cargo fmt` and `scripts/check.sh` on a prototype; `cargo clippy` on the prototype of the designer; the whole acceptance crate;
- the cases 43, 45, 47, 48 and 65 to 68 in any form, and the cases 54 and 56 in their exact form;
- the unit cases U1 to U9: the log lines, L4 and the memory statements L50 and L51, which no prototype has a test for;
- a store that gives way (K3);
- the numbers of section 15, which are reasoned and not measured.

## 17. Changes in iteration 2

After design review 1 (`design-review-1.md`). `notes.md` has the table of the findings; this is the list by place.

- **The opening of the held gate (finding 1, P1).** D10, E3, L9, L28, L29, the paragraph after L31 and L48 are changed; E6, L52, L53, L54 and X11 are new. The opening inside `Gate::run_again` serves no step request: it wakes those that wait, and the pass is made by the first poll of one of them, by the next request that asks or by the next freed place. It is the resolution the review names, written without a state of its own (the last paragraph of 5.11). K3, the open point of section 7 and the note in `docs/open-questions.md` now name a store that gives way and nothing else.
- **The cases of finding 2 (P2).** Cases 69 to 73, with the adoptions in both orders for the global limit and for a pool, and cases 74 to 78, which show each clause of L52 and L53 by one call.
- **The neighbours** that the main session asked for: cases 79 to 83, with L54 and X12, and two that the work on them turned up: cases 89 and 90, a run that opens the gate and frees a place in the same poll, and one that opens it with two open attempts.
- **P3 findings taken in.** L27 and L38 (3), L28 and L52 (4), L37, D4 and K5 with the feature `rt` of `tokio` in section 10 and case 88 (5), L46 (6), L50 (7), cases 84 to 87 and the corrected last sentence of L37 (8), sections 9.1 and 9 of the test cases (9), case 52 (10), a line for the contracts owner in section 8 (11), section 16 (12).
- **Not taken from finding 8**, with the reason in `notes.md`: a case with a result check under a limit, and a case through `Engine::rerun`.
- **Section 8** has the row texts of the review, word for word.
- No statement and no case of iteration 1 was renumbered or removed. Cases changed in their text: 52 (settling), 67 (the launcher), and U3 (what the line of L48 names).
