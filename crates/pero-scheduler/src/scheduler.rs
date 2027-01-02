//! The scheduler: the entries, the start of the daemon, a turn and the loop.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::num::NonZeroU32;
use std::rc::Rc;

use pero_config::{Space, Spaces};
use pero_contracts::api::RunRef;
use pero_contracts::state::{LastInterval, StateFile, Trigger};
use pero_contracts::workflow::OnOverlap;
use pero_contracts::{Interval, SharedClock, SpaceName, Timestamp, WorkflowName};
use pero_state::{RunStore, WorkflowStore};
use pero_workflow::Timetable;
use tokio::sync::{Mutex, Notify};

use crate::error::{Chain, LoadError};
use crate::read::{Found, Plan, read};
use crate::start::{DueRun, StartRuns, Started};

/// Gives the random part of a run id. Called once for every start.
pub type EntropySource = Box<dyn FnMut() -> u32>;

/// The address of a workflow: the order of the entries and of a turn.
type Key = (SpaceName, WorkflowName);

/// What the scheduler keeps for a workflow that is on the schedule. Its two names are the
/// key of the entry.
pub(crate) struct Entry {
    timetable: Timetable,
    /// `schedule.cron` of the copy that was read last.
    cron: String,
    /// `schedule.timezone` of the same copy.
    timezone: Option<String>,
    /// The latest fire time for which a run is settled or given up. `None` only while the
    /// clock is before the first fire time of the timetable.
    mark: Option<Timestamp>,
    max_runs: NonZeroU32,
    on_overlap: OnOverlap,
    /// A last interval that is wanted in the file and is not written yet.
    waiting: Option<Interval>,
}

impl Entry {
    fn new(plan: Plan, mark: Option<Timestamp>) -> Entry {
        Entry {
            timetable: plan.timetable,
            cron: plan.cron,
            timezone: plan.timezone,
            mark,
            max_runs: plan.max_runs,
            on_overlap: plan.on_overlap,
            waiting: None,
        }
    }

    /// The fire time that is due at `now`: the latest one at or before `now`, when it is
    /// later than the mark or the entry has no mark.
    fn due_at(&self, now: Timestamp) -> Option<Timestamp> {
        let base = self.timetable.last_at_or_before(now)?;
        self.mark.is_none_or(|mark| base > mark).then_some(base)
    }

    /// The earliest fire time later than the mark; without a mark, the first fire time of
    /// the timetable.
    fn next_fire(&self) -> Option<Timestamp> {
        match self.mark {
            Some(mark) => self.timetable.next_after(mark),
            None => self
                .timetable
                .last_at_or_before(Timestamp::UNIX_EPOCH)
                .or_else(|| self.timetable.next_after(Timestamp::UNIX_EPOCH)),
        }
    }
}

/// The schedule of one daemon.
pub struct Scheduler<S, R> {
    pub(crate) store: Rc<S>,
    spaces: Rc<Spaces>,
    pub(crate) starter: Rc<R>,
    clock: SharedClock,
    entropy: RefCell<EntropySource>,
    entries: RefCell<BTreeMap<Key, Entry>>,
    /// The workflows that `changed` named and no turn has taken up yet, each with the
    /// number of the call that named it last.
    named: RefCell<BTreeMap<Key, u64>>,
    /// The number of the last call of `changed`.
    calls: Cell<u64>,
    released: Cell<bool>,
    /// Wakes `run`. A call that comes while no `run` waits is kept for its next wait.
    wake: Notify,
    /// Held by the turn in flight.
    turns: Mutex<()>,
}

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
    ) -> Result<Scheduler<S, R>, LoadError> {
        let active = store.active_runs().await.map_err(LoadError::ActiveRuns)?;
        let now = clock.now();
        let mut entries = BTreeMap::new();
        for space in spaces.all() {
            let names = match store.workflow_names(space.name()).await {
                Ok(names) => names,
                Err(error) => {
                    log::error!(
                        "space {}: cannot list the workflows, none of them is scheduled: {}",
                        space.name(),
                        Chain(&error)
                    );
                    continue;
                }
            };
            for workflow in names {
                if let Some(entry) = load_entry(&*store, space, &workflow, &active, now).await {
                    entries.insert((space.name().clone(), workflow), entry);
                }
            }
        }
        Ok(Scheduler {
            store,
            spaces,
            starter,
            clock,
            entropy: RefCell::new(entropy),
            entries: RefCell::new(entries),
            named: RefCell::default(),
            calls: Cell::new(0),
            released: Cell::new(false),
            wake: Notify::new(),
            turns: Mutex::new(()),
        })
    }

    /// Lets the schedule start runs. The second call does nothing.
    pub fn release(&self) {
        if !self.released.replace(true) {
            self.wake.notify_one();
        }
    }

    /// Whether `release` was called.
    pub fn is_released(&self) -> bool {
        self.released.get()
    }

    /// Says that something about the workflow may have changed in the store.
    pub fn changed(&self, space: &SpaceName, workflow: &WorkflowName) {
        let call = self.calls.get().wrapping_add(1);
        self.calls.set(call);
        self.named
            .borrow_mut()
            .insert((space.clone(), workflow.clone()), call);
        self.wake.notify_one();
    }

    /// One pass: takes up the changes and starts what is due at the present time of the
    /// clock. Answers with the moment at which the next pass is wanted, if there is one.
    pub async fn turn(&self) -> Option<Timestamp> {
        // A turn that finds another in flight waits here. Dropping a turn frees the place.
        let _turn = self.turns.lock().await;
        if !self.released.get() {
            return None;
        }
        let now = self.clock.now();

        // The changes, in the order of the names. A name is forgotten only when its
        // take-up has completed, and only if no later call named it again meanwhile.
        let named: Vec<(Key, u64)> = self
            .named
            .borrow()
            .iter()
            .map(|(key, call)| (key.clone(), *call))
            .collect();
        for (key, call) in named {
            self.take_up(&key, now).await;
            let mut named = self.named.borrow_mut();
            if named.get(&key) == Some(&call) {
                named.remove(&key);
            }
        }

        // The file writes that failed before and are still wanted.
        let waiting: Vec<(Key, Interval)> = self
            .entries
            .borrow()
            .iter()
            .filter_map(|(key, entry)| Some((key.clone(), entry.waiting?)))
            .collect();
        for (key, interval) in waiting {
            self.write_file(&key, interval).await;
        }

        // The due entries, in the order of the names.
        let due: Vec<Key> = self
            .entries
            .borrow()
            .iter()
            .filter(|(_, entry)| entry.due_at(now).is_some())
            .map(|(key, _)| key.clone())
            .collect();
        for key in due {
            self.fire(&key, now).await;
        }

        self.next_fire()
    }

    /// Passes for as long as the future is polled. It does not complete.
    pub async fn run(&self) {
        loop {
            match self.turn().await {
                Some(moment) => {
                    let sleep = self.clock.sleep_until(moment);
                    tokio::select! {
                        biased;
                        () = self.wake.notified() => {}
                        () = sleep => {}
                    }
                }
                None => self.wake.notified().await,
            }
        }
    }

    /// The earliest value of `next_fire_of` over all entries.
    pub fn next_fire(&self) -> Option<Timestamp> {
        self.entries
            .borrow()
            .values()
            .filter_map(Entry::next_fire)
            .min()
    }

    /// The earliest fire time of the workflow that is later than its mark; for an entry
    /// without a mark, the first fire time of its timetable. `None` when the workflow has
    /// no entry, and when its timetable has no such fire time.
    pub fn next_fire_of(&self, space: &SpaceName, workflow: &WorkflowName) -> Option<Timestamp> {
        self.entries
            .borrow()
            .get(&(space.clone(), workflow.clone()))
            .and_then(Entry::next_fire)
    }

    /// The number of entries.
    pub fn scheduled(&self) -> usize {
        self.entries.borrow().len()
    }

    /// Reads a workflow that `changed` named and brings its entry in line with the store.
    async fn take_up(&self, key: &Key, now: Timestamp) {
        let (space_name, workflow) = key;
        let Some(space) = self.spaces.get(space_name) else {
            log::warn!(
                "workflow {workflow} in the space {space_name}: a change was reported for a \
                 space that the daemon does not have"
            );
            return;
        };
        let plan = match read(&*self.store, space, workflow).await {
            Ok(Found::On(plan)) => *plan,
            Ok(Found::Off) => {
                self.entries.borrow_mut().remove(key);
                remove_file(&*self.store, space_name, workflow).await;
                return;
            }
            Err(error) => {
                self.entries.borrow_mut().remove(key);
                log::error!(
                    "workflow {workflow} in the space {space_name}: it cannot be scheduled: {}",
                    Chain(&error)
                );
                return;
            }
        };
        let write = {
            let mut entries = self.entries.borrow_mut();
            match entries.get_mut(key) {
                // It comes onto the schedule and is owed nothing for the time before.
                None => {
                    let base = plan.timetable.last_at_or_before(now);
                    let interval = plan.timetable.last_interval(now);
                    entries.insert(key.clone(), Entry::new(plan, base));
                    interval
                }
                Some(entry) => {
                    let same = entry.cron == plan.cron && entry.timezone == plan.timezone;
                    let mut write = None;
                    if !same {
                        // Another schedule starts nothing by itself: the mark moves forward
                        // to its latest fire time that has passed, and never back.
                        let base = plan.timetable.last_at_or_before(now);
                        if base > entry.mark {
                            entry.mark = base;
                            write = plan.timetable.last_interval(now);
                        }
                        entry.cron = plan.cron;
                        entry.timezone = plan.timezone;
                    }
                    entry.timetable = plan.timetable;
                    entry.max_runs = plan.max_runs;
                    entry.on_overlap = plan.on_overlap;
                    write
                }
            }
        };
        if let Some(interval) = write {
            self.write_file(key, interval).await;
        }
    }

    /// Handles an entry that is due at `now`: the mark first, then the start, then the file.
    async fn fire(&self, key: &Key, now: Timestamp) {
        let due = {
            let mut entries = self.entries.borrow_mut();
            let Some(entry) = entries.get_mut(key) else {
                return;
            };
            let Some(base) = entry.due_at(now) else {
                return;
            };
            // From here on the fire time counts as tried, whatever becomes of the start.
            entry.mark = Some(base);
            // Only the first fire time of the range has no interval: nothing is started.
            let Some(interval) = entry.timetable.last_interval(base) else {
                return;
            };
            DueRun {
                space: key.0.clone(),
                workflow: key.1.clone(),
                scheduled_for: base,
                interval,
                max_runs: entry.max_runs,
                on_overlap: entry.on_overlap,
            }
        };
        let entropy = (self.entropy.borrow_mut())();
        match self.starter.start_scheduled(&due, entropy).await {
            Ok(Started::Run(run)) => log::info!(
                "workflow {} in the space {}: started the run {} for the fire time {}",
                due.workflow,
                due.space,
                run.run_id,
                due.scheduled_for
            ),
            Ok(Started::Skipped) => log::info!(
                "workflow {} in the space {}: the fire time {} was skipped",
                due.workflow,
                due.space,
                due.scheduled_for
            ),
            Err(error) => {
                log::error!(
                    "workflow {} in the space {}: the start for the fire time {} failed and is \
                     not tried again: {}",
                    due.workflow,
                    due.space,
                    due.scheduled_for,
                    Chain(&error)
                );
                return;
            }
        }
        self.write_file(key, due.interval).await;
    }

    /// Writes the last interval file of an entry. Until the write has succeeded the
    /// interval waits in the entry, so a write that fails, or a turn that is dropped in
    /// it, is made up for by the next turn.
    async fn write_file(&self, key: &Key, interval: Interval) {
        match self.entries.borrow_mut().get_mut(key) {
            Some(entry) => entry.waiting = Some(interval),
            None => return,
        }
        if write_interval(&*self.store, &key.0, &key.1, interval).await
            && let Some(entry) = self.entries.borrow_mut().get_mut(key)
            && entry.waiting == Some(interval)
        {
            entry.waiting = None;
        }
    }
}

/// The entry of one workflow at the start of the daemon, when it is on the schedule.
async fn load_entry<S: WorkflowStore + RunStore>(
    store: &S,
    space: &Space,
    workflow: &WorkflowName,
    active: &[RunRef],
    now: Timestamp,
) -> Option<Entry> {
    let space_name = space.name();
    let plan = match read(store, space, workflow).await {
        Ok(Found::On(plan)) => *plan,
        Ok(Found::Off) => {
            remove_file(store, space_name, workflow).await;
            return None;
        }
        Err(error) => {
            log::error!(
                "workflow {workflow} in the space {space_name}: it cannot be scheduled: {}",
                Chain(&error)
            );
            return None;
        }
    };
    let base = plan.timetable.last_at_or_before(now);
    let file = match store.last_interval(space_name, workflow).await {
        Ok(file) => file,
        Err(error) => {
            log::warn!(
                "workflow {workflow} in the space {space_name}: the last interval file cannot \
                 be read and is replaced: {}",
                Chain(&error)
            );
            None
        }
    };
    let Some(file) = file else {
        // It was not on the schedule at the last look: it is owed nothing.
        let mut entry = Entry::new(plan, base);
        if let Some(interval) = entry.timetable.last_interval(now)
            && !write_interval(store, space_name, workflow, interval).await
        {
            entry.waiting = Some(interval);
        }
        return Some(entry);
    };

    let mut mark = file.interval.end();
    if mark > now {
        log::warn!(
            "workflow {workflow} in the space {space_name}: the last interval file ends at \
             {mark}, which is in the future; nothing is started before a later fire time"
        );
    }
    let mut repair = None;
    if base.is_some_and(|base| mark < base) {
        // The file is behind. A scheduled run that exists settles its fire time.
        let runs = active
            .iter()
            .filter(|run| run.space == *space_name && run.workflow == *workflow);
        for run in runs {
            match store.run_state(run).await {
                // The creation of this run was interrupted: it never existed.
                Ok(None) => continue,
                Ok(Some(_)) => {}
                // The state file is there and damaged, so the run existed.
                Err(error) => log::warn!(
                    "workflow {workflow} in the space {space_name}: the state of the active \
                     run {} cannot be read, the run is taken as one that exists: {}",
                    run.run_id,
                    Chain(&error)
                ),
            }
            match store.run_context(run).await {
                Ok(Some(context)) => {
                    if let Trigger::Schedule { scheduled_for } = context.trigger
                        && scheduled_for > mark
                    {
                        mark = scheduled_for;
                        repair = Some(context.interval);
                    }
                }
                Ok(None) => {}
                Err(error) => log::warn!(
                    "workflow {workflow} in the space {space_name}: the context of the active \
                     run {} cannot be read, the run settles no fire time: {}",
                    run.run_id,
                    Chain(&error)
                ),
            }
        }
    }
    let mut entry = Entry::new(plan, Some(mark));
    if let Some(interval) = repair {
        log::info!(
            "workflow {workflow} in the space {space_name}: the last interval file was repaired \
             from an active run for the fire time {mark}"
        );
        if !write_interval(store, space_name, workflow, interval).await {
            entry.waiting = Some(interval);
        }
    }
    Some(entry)
}

/// Writes the last interval file. Answers whether it is written; a failure is logged.
async fn write_interval<S: WorkflowStore>(
    store: &S,
    space: &SpaceName,
    workflow: &WorkflowName,
    interval: Interval,
) -> bool {
    let last = LastInterval {
        format: LastInterval::FORMAT,
        space: space.clone(),
        workflow: workflow.clone(),
        interval,
    };
    match store.write_last_interval(&last).await {
        Ok(()) => true,
        Err(error) => {
            log::error!(
                "workflow {workflow} in the space {space}: the last interval file was not \
                 written and is tried again at the next turn: {}",
                Chain(&error)
            );
            false
        }
    }
}

/// Removes the last interval file of a workflow that is not on the schedule.
async fn remove_file<S: WorkflowStore>(store: &S, space: &SpaceName, workflow: &WorkflowName) {
    if let Err(error) = store.remove_last_interval(space, workflow).await {
        log::warn!(
            "workflow {workflow} in the space {space}: the last interval file was not removed: {}",
            Chain(&error)
        );
    }
}

/// The size of what one workflow costs in the map of the entries: the entry and its key.
#[cfg(test)]
pub(crate) fn entry_bytes() -> usize {
    size_of::<Entry>() + size_of::<Key>()
}
