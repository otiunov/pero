//! The limits of one daemon: the gate of the engine.
//!
//! One state behind one `RefCell` holds the three limits: the global limit on concurrent
//! commands, the pools of the spaces and the parallel runs of each workflow. A request that
//! waits is an entry with a waker; the gate has no task, no timer and no clock, and none of
//! its futures awaits anything: each one either answers in the poll that asks or waits to be
//! woken by the call that serves it.
//!
//! No waker is called, no log line is written and no value of another crate is polled or
//! dropped while the state is borrowed: every method collects what it has to wake or drop
//! and does so after the borrow has ended.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fmt;
use std::future::Future;
use std::num::NonZeroU32;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use pero_config::{PoolOwner, Spaces};
use pero_contracts::api::{RunRef, StepLoad};
use pero_contracts::state::{RunStatus, StepKey};
use pero_contracts::workflow::{OnOverlap, PoolName, Workflow};
use pero_contracts::{RunId, SpaceName, WorkflowName};
use pero_engine::{Gate, StartedRun};

use crate::error::OverlapError;

#[cfg(test)]
mod tests;

/// The workflow of a run: the same name in two spaces is two workflows.
type FlowKey = (SpaceName, WorkflowName);

/// A pool is one pool for everyone who sees it: its owner and its name.
type PoolKey = (PoolOwner, PoolName);

/// Completes when the run task of a run has ended. Polled only by the look of `reserve`.
pub(crate) type Ended = Pin<Box<dyn Future<Output = ()>>>;

/// The pool of a step request, as its space sees it.
#[derive(Debug, Clone)]
struct PoolPlace {
    key: PoolKey,
    limit: u32,
}

/// A step request that was not served.
struct StepWaiter {
    pool: Option<PoolPlace>,
    waker: Waker,
}

/// A run request that was not served.
struct RunWaiter {
    /// `max_runs` of the workflow argument of the request.
    max_runs: u32,
    waker: Waker,
}

/// The place of a run that is about to be created, or was created and has not asked yet.
struct Reserved {
    id: u64,
    bound: Option<Bound>,
}

/// The run of a bound reservation.
struct Bound {
    run_id: RunId,
    ended: Ended,
}

/// What the gate keeps for one workflow, while there is something to keep.
#[derive(Default)]
struct Flow {
    /// The run permits that are alive and the requests that were served and not polled since.
    taken: u32,
    /// The runs that `adopted` named and that have not asked `run_again` yet.
    awaited: Vec<RunId>,
    /// The requests at `Gate::run` that were not served, in the order of arrival.
    waiting: BTreeMap<u64, RunWaiter>,
    /// The requests that were served and whose future has not been polled since.
    served: BTreeSet<u64>,
    reservations: Vec<Reserved>,
}

impl Flow {
    fn is_empty(&self) -> bool {
        self.taken == 0
            && self.awaited.is_empty()
            && self.waiting.is_empty()
            && self.served.is_empty()
            && self.reservations.is_empty()
    }

    /// Serves the waiting requests strictly in the order of arrival, as far as the
    /// `max_runs` of the first one allows.
    fn serve(&mut self, woken: &mut Vec<Waker>) {
        while let Some(first) = self.waiting.first_entry() {
            if self.taken >= first.get().max_runs {
                break;
            }
            let (id, waiter) = first.remove_entry();
            self.taken += 1;
            self.served.insert(id);
            woken.push(waiter.waker);
        }
    }
}

struct State {
    open: bool,
    released: bool,
    /// The number of the next request or reservation: the order of arrival.
    next: u64,
    /// The places of the global limit that are taken.
    steps_taken: u32,
    /// The step requests that were not served, in the order of arrival.
    step_waiting: BTreeMap<u64, StepWaiter>,
    /// The step requests that were served and whose future has not been polled since.
    step_served: BTreeSet<u64>,
    /// The places taken of every pool that has one taken.
    pools: BTreeMap<PoolKey, u32>,
    flows: BTreeMap<FlowKey, Flow>,
    /// The number of awaited runs over all workflows.
    awaited: usize,
    /// While the gate is held: the runs that have asked `run_again`.
    told: HashSet<RunRef>,
}

impl State {
    fn number(&mut self) -> u64 {
        let number = self.next;
        self.next += 1;
        number
    }

    fn pool_taken(&self, place: &PoolPlace) -> u32 {
        self.pools.get(&place.key).copied().unwrap_or(0)
    }

    /// Whether a step with this pool could take its places now.
    fn has_room(&self, max_steps: u32, pool: Option<&PoolPlace>) -> bool {
        self.steps_taken < max_steps
            && pool.is_none_or(|place| self.pool_taken(place) < place.limit)
    }

    fn take_step(&mut self, pool: Option<&PoolKey>) {
        self.steps_taken += 1;
        if let Some(key) = pool {
            *self.pools.entry(key.clone()).or_insert(0) += 1;
        }
    }

    fn free_step(&mut self, pool: Option<&PoolKey>) {
        self.steps_taken = self.steps_taken.saturating_sub(1);
        if let Some(key) = pool
            && let Some(taken) = self.pools.get_mut(key)
        {
            *taken = taken.saturating_sub(1);
            if *taken == 0 {
                self.pools.remove(key);
            }
        }
    }

    /// The pass: serves the waiting step requests in the order of arrival, each one for
    /// which a place of the global limit and, when it has a pool, a place of that pool is
    /// free. The waker of the request `own` is not woken, because that request is being
    /// polled: it is the answer, for the caller to drop when the borrow has ended.
    fn pass(&mut self, max_steps: u32, own: Option<u64>, woken: &mut Vec<Waker>) -> Option<Waker> {
        if !self.open {
            return None;
        }
        let mut own_waker = None;
        let mut served = Vec::new();
        for (id, waiter) in &self.step_waiting {
            if self.steps_taken >= max_steps {
                break;
            }
            if !self.has_room(max_steps, waiter.pool.as_ref()) {
                continue;
            }
            self.steps_taken += 1;
            if let Some(place) = &waiter.pool {
                *self.pools.entry(place.key.clone()).or_insert(0) += 1;
            }
            served.push(*id);
        }
        for id in served {
            if let Some(waiter) = self.step_waiting.remove(&id) {
                self.step_served.insert(id);
                if own == Some(id) {
                    own_waker = Some(waiter.waker);
                } else {
                    woken.push(waiter.waker);
                }
            }
        }
        own_waker
    }

    /// Opens the gate and serves the waiting run requests of every workflow. Answers the
    /// number of run places that are taken afterwards.
    fn open_up(&mut self, woken: &mut Vec<Waker>) -> u64 {
        self.open = true;
        self.told = HashSet::new();
        let mut taken = 0;
        for flow in self.flows.values_mut() {
            flow.serve(woken);
            taken += u64::from(flow.taken);
        }
        taken
    }

    fn tidy(&mut self, key: &FlowKey) {
        if self.flows.get(key).is_some_and(Flow::is_empty) {
            self.flows.remove(key);
        }
    }
}

/// What every handle of one gate shares.
struct Shared {
    max_steps: u32,
    spaces: Rc<Spaces>,
    state: RefCell<State>,
}

impl Shared {
    /// Gives a step place back and makes the pass.
    fn free_step(&self, pool: Option<&PoolKey>) {
        let mut woken = Vec::new();
        {
            let mut state = self.state.borrow_mut();
            state.free_step(pool);
            // No request is being polled, so the pass keeps no waker back.
            let _ = state.pass(self.max_steps, None, &mut woken);
        }
        wake(woken);
    }

    /// Gives a run place back and serves the waiting requests of that workflow.
    fn free_run(&self, key: &FlowKey) {
        let mut woken = Vec::new();
        {
            let mut state = self.state.borrow_mut();
            let open = state.open;
            if let Some(flow) = state.flows.get_mut(key) {
                flow.taken = flow.taken.saturating_sub(1);
                if open {
                    flow.serve(&mut woken);
                }
            }
            state.tidy(key);
        }
        wake(woken);
    }
}

fn wake(woken: Vec<Waker>) {
    for waker in woken {
        waker.wake();
    }
}

fn count(number: usize) -> u32 {
    u32::try_from(number).unwrap_or(u32::MAX)
}

fn wide(number: usize) -> u64 {
    u64::try_from(number).unwrap_or(u64::MAX)
}

/// The future that the look of `reserve` polls for a run.
pub(crate) fn ended_of(started: StartedRun) -> Ended {
    // Outside the cooperative budget of Tokio: under it the handle of a task that has ended
    // answers as not ended once the calling task has used its budget up.
    Box::pin(tokio::task::coop::unconstrained(async move {
        // Only the end matters, not what the run came to.
        let _ = started.end().await;
    }))
}

/// The limits of one daemon: the gate of the engine.
pub struct Limits {
    shared: Rc<Shared>,
}

impl Limits {
    /// A gate that is held, with no place taken. `max_steps` is `Config::max_steps()`.
    pub fn new(max_steps: u32, spaces: Rc<Spaces>) -> Limits {
        Limits {
            shared: Rc::new(Shared {
                max_steps,
                spaces,
                state: RefCell::new(State {
                    open: false,
                    released: false,
                    next: 0,
                    steps_taken: 0,
                    step_waiting: BTreeMap::new(),
                    step_served: BTreeSet::new(),
                    pools: BTreeMap::new(),
                    flows: BTreeMap::new(),
                    awaited: 0,
                    told: HashSet::new(),
                }),
            }),
        }
    }

    /// Decides whether a new run of the workflow may be created, and keeps its place.
    pub fn reserve(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
        max_runs: NonZeroU32,
        on_overlap: OnOverlap,
    ) -> Result<Reservation, OverlapError> {
        let key = (space.clone(), workflow.clone());
        self.look(&key);

        let mut state = self.shared.state.borrow_mut();
        let (holding, waiting) = state.flows.get(&key).map_or((0, 0), |flow| {
            (
                u64::from(flow.taken) + wide(flow.awaited.len()),
                wide(flow.waiting.len()) + wide(flow.reservations.len()),
            )
        });
        let free = u64::from(max_runs.get()).saturating_sub(holding);
        let queue = match on_overlap {
            OnOverlap::Queue => 1,
            OnOverlap::Skip => 0,
        };
        if waiting >= free + queue {
            let (space, workflow) = key;
            return Err(match on_overlap {
                OnOverlap::Skip => OverlapError::Busy {
                    space,
                    workflow,
                    max_runs,
                },
                OnOverlap::Queue => OverlapError::QueueTaken {
                    space,
                    workflow,
                    max_runs,
                },
            });
        }
        let id = state.number();
        state
            .flows
            .entry(key.clone())
            .or_default()
            .reservations
            .push(Reserved { id, bound: None });
        Ok(Reservation {
            shared: Rc::clone(&self.shared),
            key,
            id,
            live: true,
        })
    }

    /// Looks once at every bound reservation of the workflow and removes those whose run
    /// task has ended.
    fn look(&self, key: &FlowKey) {
        let mut reservations = {
            let mut state = self.shared.state.borrow_mut();
            match state.flows.get_mut(key) {
                Some(flow) if flow.reservations.iter().any(|one| one.bound.is_some()) => {
                    std::mem::take(&mut flow.reservations)
                }
                _ => return,
            }
        };
        // Polled and dropped while the state is not borrowed.
        let mut context = Context::from_waker(Waker::noop());
        let mut gone = Vec::new();
        let mut index = 0;
        while index < reservations.len() {
            let ended = reservations[index]
                .bound
                .as_mut()
                .is_some_and(|bound| bound.ended.as_mut().poll(&mut context).is_ready());
            if ended {
                gone.push(reservations.remove(index));
            } else {
                index += 1;
            }
        }
        drop(gone);
        let mut state = self.shared.state.borrow_mut();
        if let Some(flow) = state.flows.get_mut(key) {
            // Nothing ran in between, so the list of the flow is still empty.
            reservations.append(&mut flow.reservations);
            flow.reservations = reservations;
        }
        state.tidy(key);
    }

    /// Tells the gate of a run that `Engine::adopt` answered `Adoption::Driven` for.
    pub fn adopted(&self, started: StartedRun) {
        let summary = started.summary();
        match summary.status {
            RunStatus::Running | RunStatus::NeedsAttention => {
                self.await_run(&started.run_ref());
            }
            RunStatus::Queued if !summary.cancel_requested => {
                let run = started.run_ref();
                self.expect_run(&run, ended_of(started));
            }
            _ => {}
        }
    }

    /// A run that was found running: on a held gate it is awaited, unless it has already
    /// asked `run_again`.
    fn await_run(&self, run: &RunRef) {
        let mut guard = self.shared.state.borrow_mut();
        let state = &mut *guard;
        if state.open || state.told.contains(run) {
            return;
        }
        let flow = state
            .flows
            .entry((run.space.clone(), run.workflow.clone()))
            .or_default();
        if !flow.awaited.contains(&run.run_id) {
            flow.awaited.push(run.run_id.clone());
            state.awaited += 1;
        }
    }

    /// A run that was found queued: it gets a bound reservation of its workflow.
    fn expect_run(&self, run: &RunRef, ended: Ended) {
        let mut state = self.shared.state.borrow_mut();
        let id = state.number();
        state
            .flows
            .entry((run.space.clone(), run.workflow.clone()))
            .or_default()
            .reservations
            .push(Reserved {
                id,
                bound: Some(Bound {
                    run_id: run.run_id.clone(),
                    ended,
                }),
            });
    }

    /// Says that no further run will be adopted. The second call does nothing.
    pub fn release(&self) {
        let mut woken = Vec::new();
        let opened = {
            let mut state = self.shared.state.borrow_mut();
            if state.released {
                return;
            }
            state.released = true;
            if state.open || state.awaited > 0 {
                None
            } else {
                let taken = state.open_up(&mut woken);
                state.pass(self.shared.max_steps, None, &mut woken);
                Some(taken)
            }
        };
        if let Some(taken) = opened {
            log_opening(taken);
        }
        wake(woken);
    }

    /// Whether the gate admits new runs and new attempts.
    pub fn is_open(&self) -> bool {
        self.shared.state.borrow().open
    }

    /// The load under the global limit.
    pub fn steps(&self) -> StepLoad {
        let state = self.shared.state.borrow();
        StepLoad {
            limit: self.shared.max_steps,
            running: state.steps_taken,
            waiting: count(state.step_waiting.len()),
        }
    }

    /// The load of every pool that the steps of the space may name. Empty for a space
    /// that is not configured.
    pub fn pools_of(&self, space: &SpaceName) -> BTreeMap<PoolName, StepLoad> {
        let Some(space) = self.shared.spaces.get(space) else {
            return BTreeMap::new();
        };
        let state = self.shared.state.borrow();
        space
            .pools()
            .iter()
            .map(|(name, pool)| {
                let key = (pool.owner.clone(), name.clone());
                let waiting = state
                    .step_waiting
                    .values()
                    .filter(|waiter| waiter.pool.as_ref().is_some_and(|place| place.key == key))
                    .count();
                let load = StepLoad {
                    limit: pool.limit,
                    running: state.pools.get(&key).copied().unwrap_or(0),
                    waiting: count(waiting),
                };
                (name.clone(), load)
            })
            .collect()
    }

    /// The pool of a step as the space of its run sees it. A pool that is not found is
    /// logged, and the step counts under the global limit alone.
    fn place(&self, run: &RunRef, step: &StepKey, pool: Option<&PoolName>) -> Option<PoolPlace> {
        let name = pool?;
        let found = self
            .shared
            .spaces
            .get(&run.space)
            .and_then(|space| space.pools().get(name));
        match found {
            Some(pool) => Some(PoolPlace {
                key: (pool.owner.clone(), name.clone()),
                limit: pool.limit,
            }),
            None => {
                log::warn!(
                    "workflow {} in the space {}: the command {} of the run {} names the pool \
                     {}, which the space does not have; it runs under the global limit alone",
                    run.workflow,
                    run.space,
                    step,
                    run.run_id,
                    name
                );
                None
            }
        }
    }

    /// The whole of `run_again`: the place is taken at once, and the last awaited run
    /// opens a released gate.
    fn again(&self, run: &RunRef) -> RunPermit {
        let key = (run.space.clone(), run.workflow.clone());
        let mut woken = Vec::new();
        let opened = {
            let mut guard = self.shared.state.borrow_mut();
            let state = &mut *guard;
            let flow = state.flows.entry(key.clone()).or_default();
            flow.taken += 1;
            if state.open {
                None
            } else {
                if let Some(index) = flow.awaited.iter().position(|id| *id == run.run_id) {
                    flow.awaited.swap_remove(index);
                    state.awaited = state.awaited.saturating_sub(1);
                }
                state.told.insert(run.clone());
                if state.released && state.awaited == 0 {
                    // The place of this run is taken: the run requests are served against
                    // a count that holds it.
                    let taken = state.open_up(&mut woken);
                    // No step request is served here: this run has not told its open
                    // attempts yet. Those that wait are woken, and the first of them that
                    // is polled makes the pass.
                    woken.extend(state.step_waiting.values().map(|one| one.waker.clone()));
                    Some(taken)
                } else {
                    None
                }
            }
        };
        if let Some(taken) = opened {
            log_opening(taken);
        }
        wake(woken);
        RunPermit {
            shared: Rc::clone(&self.shared),
            key,
        }
    }

    /// The numbers of what the gate keeps, for the tests of the memory statements: the
    /// workflows, the pools, the step requests, and the notes of runs that asked again.
    #[cfg(test)]
    fn kept(&self) -> (usize, usize, usize, usize) {
        let state = self.shared.state.borrow();
        (
            state.flows.len(),
            state.pools.len(),
            state.step_waiting.len() + state.step_served.len(),
            state.told.len(),
        )
    }
}

fn log_opening(taken: u64) {
    log::info!("the limits are open; run places taken: {taken}");
}

impl Gate for Limits {
    type RunPermit = RunPermit;
    type StepPermit = StepPermit;

    async fn run(&self, run: &RunRef, workflow: &Workflow) -> RunPermit {
        RunWait {
            shared: Rc::clone(&self.shared),
            key: (run.space.clone(), run.workflow.clone()),
            run_id: run.run_id.clone(),
            max_runs: workflow.max_runs().get(),
            id: None,
        }
        .await
    }

    async fn step(&self, run: &RunRef, step: &StepKey, pool: Option<&PoolName>) -> StepPermit {
        StepWait {
            shared: Rc::clone(&self.shared),
            pool: self.place(run, step, pool),
            id: None,
        }
        .await
    }

    async fn run_again(&self, run: &RunRef, _workflow: &Workflow) -> RunPermit {
        self.again(run)
    }

    async fn step_again(
        &self,
        run: &RunRef,
        step: &StepKey,
        pool: Option<&PoolName>,
    ) -> StepPermit {
        let pool = self.place(run, step, pool).map(|place| place.key);
        // The place is taken above the limits if need be, and nothing is served here.
        self.shared.state.borrow_mut().take_step(pool.as_ref());
        StepPermit {
            shared: Rc::clone(&self.shared),
            pool,
        }
    }
}

/// A request at `Gate::run`. It exists from the first poll of that future.
struct RunWait {
    shared: Rc<Shared>,
    key: FlowKey,
    run_id: RunId,
    max_runs: u32,
    /// The number of the request while it waits or is served and not answered.
    id: Option<u64>,
}

impl Future for RunWait {
    type Output = RunPermit;

    fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<RunPermit> {
        let this = self.get_mut();
        // Dropped after the borrow: the reservation of this run, or the waker of an
        // earlier poll.
        let mut reservation = None;
        let mut old_waker = None;
        let ready = {
            let mut guard = this.shared.state.borrow_mut();
            let state = &mut *guard;
            match this.id {
                None => {
                    let id = state.number();
                    let flow = state.flows.entry(this.key.clone()).or_default();
                    // The request takes the place of the reservation that was bound to
                    // its run.
                    let bound = flow.reservations.iter().position(|one| {
                        one.bound
                            .as_ref()
                            .is_some_and(|bound| bound.run_id == this.run_id)
                    });
                    if let Some(index) = bound {
                        reservation = Some(flow.reservations.remove(index));
                    }
                    if state.open && flow.waiting.is_empty() && flow.taken < this.max_runs {
                        flow.taken += 1;
                        true
                    } else {
                        flow.waiting.insert(
                            id,
                            RunWaiter {
                                max_runs: this.max_runs,
                                waker: context.waker().clone(),
                            },
                        );
                        this.id = Some(id);
                        false
                    }
                }
                Some(id) => match state.flows.get_mut(&this.key) {
                    Some(flow) => {
                        let served = flow.served.remove(&id);
                        if !served
                            && let Some(waiter) = flow.waiting.get_mut(&id)
                            && !waiter.waker.will_wake(context.waker())
                        {
                            old_waker = Some(std::mem::replace(
                                &mut waiter.waker,
                                context.waker().clone(),
                            ));
                        }
                        served
                    }
                    None => false,
                },
            }
        };
        drop(reservation);
        drop(old_waker);
        if ready {
            this.id = None;
            Poll::Ready(RunPermit {
                shared: Rc::clone(&this.shared),
                key: this.key.clone(),
            })
        } else {
            Poll::Pending
        }
    }
}

impl Drop for RunWait {
    fn drop(&mut self) {
        let Some(id) = self.id else {
            return;
        };
        let mut woken = Vec::new();
        let waiter = {
            let mut guard = self.shared.state.borrow_mut();
            let state = &mut *guard;
            let open = state.open;
            let mut waiter = None;
            if let Some(flow) = state.flows.get_mut(&self.key) {
                waiter = flow.waiting.remove(&id);
                if waiter.is_none() && flow.served.remove(&id) {
                    // It had been served: its place is freed as by the drop of a permit.
                    flow.taken = flow.taken.saturating_sub(1);
                }
                if open {
                    flow.serve(&mut woken);
                }
            }
            state.tidy(&self.key);
            waiter
        };
        drop(waiter);
        wake(woken);
    }
}

/// A request at `Gate::step`. It exists from the first poll of that future.
struct StepWait {
    shared: Rc<Shared>,
    pool: Option<PoolPlace>,
    /// The number of the request while it waits or is served and not answered.
    id: Option<u64>,
}

impl Future for StepWait {
    type Output = StepPermit;

    fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<StepPermit> {
        let this = self.get_mut();
        let max_steps = this.shared.max_steps;
        let mut woken = Vec::new();
        let mut old_waker = None;
        let ready = {
            let mut state = this.shared.state.borrow_mut();
            match this.id {
                None => {
                    // A request that asks makes the pass first, so it never overtakes an
                    // earlier one that can be served.
                    state.pass(max_steps, None, &mut woken);
                    if state.open && state.has_room(max_steps, this.pool.as_ref()) {
                        state.take_step(this.pool.as_ref().map(|place| &place.key));
                        true
                    } else {
                        let id = state.number();
                        state.step_waiting.insert(
                            id,
                            StepWaiter {
                                pool: this.pool.clone(),
                                waker: context.waker().clone(),
                            },
                        );
                        this.id = Some(id);
                        false
                    }
                }
                Some(id) => {
                    if !state.step_served.contains(&id) {
                        // A waiting request that is polled makes the pass before it
                        // answers. When the pass serves this request, its waker comes back
                        // and is dropped after the borrow.
                        old_waker = state.pass(max_steps, Some(id), &mut woken);
                    }
                    if state.step_served.remove(&id) {
                        true
                    } else {
                        if let Some(waiter) = state.step_waiting.get_mut(&id)
                            && !waiter.waker.will_wake(context.waker())
                        {
                            old_waker = Some(std::mem::replace(
                                &mut waiter.waker,
                                context.waker().clone(),
                            ));
                        }
                        false
                    }
                }
            }
        };
        drop(old_waker);
        wake(woken);
        if ready {
            this.id = None;
            Poll::Ready(StepPermit {
                shared: Rc::clone(&this.shared),
                pool: this.pool.as_ref().map(|place| place.key.clone()),
            })
        } else {
            Poll::Pending
        }
    }
}

impl Drop for StepWait {
    fn drop(&mut self) {
        let Some(id) = self.id else {
            return;
        };
        let (waiter, served) = {
            let mut state = self.shared.state.borrow_mut();
            let waiter = state.step_waiting.remove(&id);
            let served = waiter.is_none() && state.step_served.remove(&id);
            (waiter, served)
        };
        drop(waiter);
        if served {
            // It had been served: its places are freed as by the drop of a permit.
            self.shared
                .free_step(self.pool.as_ref().map(|place| &place.key));
        }
    }
}

/// One place of a workflow. Dropping it frees the place.
pub struct RunPermit {
    shared: Rc<Shared>,
    key: FlowKey,
}

impl fmt::Debug for RunPermit {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RunPermit")
            .field("space", &self.key.0)
            .field("workflow", &self.key.1)
            .finish_non_exhaustive()
    }
}

impl Drop for RunPermit {
    fn drop(&mut self) {
        self.shared.free_run(&self.key);
    }
}

/// One place of the global limit and, for a step with a pool, one place of that pool.
/// Dropping it frees both.
pub struct StepPermit {
    shared: Rc<Shared>,
    pool: Option<PoolKey>,
}

impl fmt::Debug for StepPermit {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("StepPermit")
            .field("pool", &self.pool)
            .finish_non_exhaustive()
    }
}

impl Drop for StepPermit {
    fn drop(&mut self) {
        self.shared.free_step(self.pool.as_ref());
    }
}

/// The place of a run that is about to be created. Dropping it gives the place back.
#[must_use]
pub struct Reservation {
    shared: Rc<Shared>,
    key: FlowKey,
    id: u64,
    /// False once the reservation is bound: the gate then removes it by what the run does.
    live: bool,
}

impl fmt::Debug for Reservation {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Reservation")
            .field("space", &self.key.0)
            .field("workflow", &self.key.1)
            .finish_non_exhaustive()
    }
}

impl Reservation {
    /// Ties the place to the run that was created for it.
    pub fn bind(self, started: StartedRun) {
        let run_id = started.run_ref().run_id;
        self.bind_ended(run_id, ended_of(started));
    }

    /// `bind` with the run id and the future that completes when the run task has ended.
    pub(crate) fn bind_ended(mut self, run_id: RunId, ended: Ended) {
        self.live = false;
        let mut state = self.shared.state.borrow_mut();
        let reserved = state
            .flows
            .get_mut(&self.key)
            .and_then(|flow| flow.reservations.iter_mut().find(|one| one.id == self.id));
        if let Some(reserved) = reserved {
            reserved.bound = Some(Bound { run_id, ended });
        }
    }
}

impl Drop for Reservation {
    fn drop(&mut self) {
        if !self.live {
            return;
        }
        let mut state = self.shared.state.borrow_mut();
        if let Some(flow) = state.flows.get_mut(&self.key) {
            // An unbound reservation holds nothing of another crate.
            flow.reservations.retain(|one| one.id != self.id);
        }
        state.tidy(&self.key);
    }
}
