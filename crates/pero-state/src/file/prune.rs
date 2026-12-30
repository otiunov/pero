//! The cleanup of the file store: the run folders with the oldest first, how one run stands,
//! and the only removals of run folders and of logs that the crate has.
//!
//! What is removed is exactly this, and nothing is written and no folder is created:
//!
//! - a run folder, by one rename to its parked name `.<run id>.removed` in the same workflow
//!   folder and the removal of the tree at that name;
//! - a parked folder that an earlier cleanup left, directly inside a workflow folder;
//! - a regular file with a log name or a temporary log name, directly inside a step folder
//!   of a finished run;
//! - a regular file with the temporary name of a marker, directly inside `active`, whose run
//!   id is older than the grace period.
//!
//! Every path is built by the layout module from the data root, from names that their
//! contract types accepted and from names that a listing returned. No path comes from the
//! content of a file: of `run.json` only the status, the two times and the three names are
//! used, and the names are only compared with the address.
//!
//! A run that has a marker is never touched. The marker is looked at before the run state is
//! read and once more after it, whatever the state says. No marker is written or removed.
//!
//! No link is followed below the data root: a folder is listed only after a look or a
//! listing of the same call showed a folder there, and a file is read or removed only after
//! a look of the same call showed a regular file. The three methods that remove work only
//! for the user that owns the data root, which is the first thing each of them asks.
//!
//! The only time this module knows is the `now` argument of a call and the creation time in
//! a run id. It reads no file date.

#[cfg(test)]
mod tests;

use std::cmp::Ordering;

use pero_contracts::api::RunRef;
use pero_contracts::state::{ReadError, RunState, StateFile};
use pero_contracts::{RunId, SpaceName, Timestamp, WorkflowName};

use crate::error::{ListRunsError, PruneError, StorageError};
use crate::history_store::ForeignEntries;
use crate::prune_store::{
    BlockReason, LogsRemoval, OLD_RUNS_MAX, OldRuns, OldRunsQuery, PRUNE_GRACE, PruneStore,
    RunRemoval, RunStanding, Sweep, TreeSize,
};

use super::FileStore;
use super::blocking;
use super::history::Foreign;
use super::io::{Io, Kind};
use super::layout::{self, Layout};

/// The oldest-first order of two addresses: the run ids, then the spaces, then the
/// workflows, each rising in the order of its type.
fn oldest_first(one: &RunRef, other: &RunRef) -> Ordering {
    one.run_id
        .cmp(&other.run_id)
        .then_with(|| one.space.cmp(&other.space))
        .then_with(|| one.workflow.cmp(&other.workflow))
}

/// Whether a run id is old at `now`: its creation time lies at least the grace period
/// before `now`. A creation time so late that the grace period cannot be added is young.
fn is_old(run_id: &RunId, now: Timestamp) -> bool {
    run_id
        .start()
        .checked_add(PRUNE_GRACE)
        .is_some_and(|end_of_grace| end_of_grace <= now)
}

/// The first addresses of the oldest-first order among those it is offered, at most `size`
/// of them. What it holds does not grow with the number of offers.
#[derive(Debug)]
struct Oldest {
    /// The most addresses that are held.
    size: usize,
    /// The addresses, the oldest first, each once.
    held: Vec<RunRef>,
}

impl Oldest {
    fn new(size: usize) -> Oldest {
        Oldest {
            size,
            held: Vec::with_capacity(size),
        }
    }

    /// Offers one address. An address that is held already is no offer.
    fn offer(&mut self, run: &RunRef) {
        let full = self.held.len() >= self.size;
        if full
            && self
                .held
                .last()
                .is_none_or(|last| oldest_first(last, run) != Ordering::Greater)
        {
            // It does not come before the last one that is held, and no place is free.
            return;
        }
        let Err(place) = self.held.binary_search_by(|held| oldest_first(held, run)) else {
            return;
        };
        if full {
            // The last one makes room first, so the selection never holds more than its
            // size. The new address comes before it, so its place is still there.
            self.held.pop();
        }
        self.held.insert(place, run.clone());
    }
}

/// `old_runs`: one look at `runs`, and one listing of it, of every space folder and of
/// every workflow folder. No file is read.
fn old_runs(io: &Io, layout: &Layout, query: &OldRunsQuery) -> Result<OldRuns, ListRunsError> {
    let limit = usize::try_from(query.limit.clamp(1, OLD_RUNS_MAX)).unwrap_or(usize::MAX);
    let runs_dir = layout.runs_dir();
    match io.inspect(&runs_dir)? {
        None => {
            return Ok(OldRuns {
                runs: Vec::new(),
                next: None,
                foreign: ForeignEntries::default(),
            });
        }
        Some(Kind::Folder) => {}
        Some(Kind::File | Kind::Other) => {
            return Err(ListRunsError::NotAFolder { path: runs_dir });
        }
    }
    let after = query.after.as_ref();
    let mut foreign = Foreign::default();
    // One more than the page: the address that says whether a run folder follows the page.
    let mut oldest = Oldest::new(limit.saturating_add(1));

    // A folder that is gone when it is listed gives no entries.
    let mut spaces: Vec<SpaceName> = Vec::new();
    io.each_entry(&runs_dir, |name, kind| {
        if layout::is_hidden(name) {
            return;
        }
        match layout::space_of_folder_name(name) {
            Some(space) if kind == Kind::Folder => spaces.push(space),
            _ => foreign.add(&runs_dir, name),
        }
    })?;
    for space in &spaces {
        let space_dir = layout.runs_space_dir(space);
        let mut workflows: Vec<WorkflowName> = Vec::new();
        io.each_entry(&space_dir, |name, kind| {
            if layout::is_hidden(name) {
                return;
            }
            match layout::workflow_of_folder_name(name) {
                Some(workflow) if kind == Kind::Folder => workflows.push(workflow),
                _ => foreign.add(&space_dir, name),
            }
        })?;
        for workflow in &workflows {
            let workflow_dir = layout.runs_workflow_dir(space, workflow);
            // One address for every candidate of the folder: only its run id changes, so a
            // candidate that the selection does not take costs no copy of the two names.
            let mut candidate: Option<RunRef> = None;
            io.each_entry(&workflow_dir, |name, kind| {
                if layout::is_hidden(name) {
                    return;
                }
                let run_id = match layout::run_of_folder_name(name) {
                    Some(run_id) if kind == Kind::Folder => run_id,
                    _ => return foreign.add(&workflow_dir, name),
                };
                let run = match &mut candidate {
                    Some(run) => {
                        run.run_id = run_id;
                        run
                    }
                    empty => empty.insert(RunRef {
                        space: space.clone(),
                        workflow: workflow.clone(),
                        run_id,
                    }),
                };
                if after.is_none_or(|after| oldest_first(after, run) == Ordering::Less) {
                    oldest.offer(run);
                }
            })?;
        }
    }

    let mut runs = oldest.held;
    let next = if runs.len() > limit {
        runs.truncate(limit);
        runs.last().cloned()
    } else {
        None
    };
    Ok(OldRuns {
        runs,
        next,
        foreign: foreign.0,
    })
}

/// How a run stands: the looks of one examination, in their order, and the one read.
///
/// The folders from `runs` down to the run folder, `active`, the marker, `run.json`, the
/// read, and the marker once more. Only `Absent` and `Blocked` are answered without a look
/// at the marker after the last look at the run.
fn examine(io: &Io, layout: &Layout, run: &RunRef) -> Result<RunStanding, StorageError> {
    let run_dir = layout.run_dir(run);
    for folder in [
        layout.runs_dir(),
        layout.runs_space_dir(&run.space),
        layout.workflow_dir(run),
        run_dir.clone(),
    ] {
        match io.inspect(&folder)? {
            None => return Ok(RunStanding::Absent),
            Some(Kind::Folder) => {}
            Some(Kind::File | Kind::Other) => {
                return Ok(RunStanding::Blocked {
                    path: folder,
                    reason: BlockReason::NotAFolder,
                });
            }
        }
    }

    let marker = layout.marker(run);
    let active = layout.active_dir();
    match io.inspect(&active)? {
        // No folder of markers: there is no marker.
        None => {}
        Some(Kind::Folder) => {
            // Anything at the place of the marker is one. Its content is never read.
            if io.inspect(&marker)?.is_some() {
                return Ok(RunStanding::Marked);
            }
        }
        Some(Kind::File | Kind::Other) => {
            return Ok(RunStanding::Blocked {
                path: active,
                reason: BlockReason::NotAFolder,
            });
        }
    }

    let path = layout.run_state(run);
    let standing = match io.inspect(&path)? {
        None => RunStanding::Leftover,
        Some(Kind::File) => match io.read(&path)? {
            // The file went between the look and the read.
            None => match io.inspect(&run_dir)? {
                None => return Ok(RunStanding::Absent),
                Some(_) => RunStanding::Leftover,
            },
            Some(bytes) => match RunState::from_json(&bytes) {
                Err(ReadError::Invalid { .. }) => RunStanding::Damaged { path },
                Err(ReadError::Unsupported { .. }) => {
                    return Ok(RunStanding::Blocked {
                        path,
                        reason: BlockReason::NewerFormat,
                    });
                }
                Ok(state) => {
                    if state.space != run.space
                        || state.workflow != run.workflow
                        || state.run_id != run.run_id
                    {
                        return Ok(RunStanding::Blocked {
                            path,
                            reason: BlockReason::Misplaced,
                        });
                    }
                    if state.status.is_finished() {
                        RunStanding::Finished {
                            status: state.status,
                            started_at: state.started_at,
                            ended_at: state.ended_at,
                        }
                    } else {
                        RunStanding::Unfinished {
                            status: state.status,
                        }
                    }
                }
            },
        },
        Some(Kind::Folder | Kind::Other) => {
            return Ok(RunStanding::Blocked {
                path,
                reason: BlockReason::NotAFile,
            });
        }
    };

    // The marker once more, after the last look at the run and whatever the run state
    // says, also when nothing was at `active` before: the daemon may have written it since.
    if io.inspect(&marker)?.is_some() {
        return Ok(RunStanding::Marked);
    }
    Ok(standing)
}

/// The first file operation of every method that removes: the owner of the data root is
/// the user of the process, or the call ends. With no data root there is nothing to compare.
fn check_owner(io: &Io, layout: &Layout) -> Result<(), PruneError> {
    let Some(owner) = io.owner(layout.root())? else {
        return Ok(());
    };
    let user = io.user();
    if owner != user {
        return Err(PruneError::NotOwner {
            path: layout.root().to_owned(),
            owner,
            user,
        });
    }
    Ok(())
}

/// What the looks at the folders above a run folder or a parked folder found, directly
/// before the rename or the tree removal.
enum Above {
    /// The three are folders.
    Folders,
    /// Nothing is at one of them.
    Gone,
    /// Something that is no folder is at this path.
    NotAFolder(String),
}

/// Looks at `runs`, the space folder and the workflow folder, in this order.
fn look_above(
    io: &Io,
    layout: &Layout,
    space: &SpaceName,
    workflow: &WorkflowName,
) -> Result<Above, StorageError> {
    for folder in [
        layout.runs_dir(),
        layout.runs_space_dir(space),
        layout.runs_workflow_dir(space, workflow),
    ] {
        match io.inspect(&folder)? {
            None => return Ok(Above::Gone),
            Some(Kind::Folder) => {}
            Some(Kind::File | Kind::Other) => return Ok(Above::NotAFolder(folder)),
        }
    }
    Ok(Above::Folders)
}

/// `remove_run`: the owner, the examination, the weight, the three looks, the rename and
/// the tree removal. Nothing lies between the three looks, the rename and the removal.
fn remove_run(
    io: &Io,
    layout: &Layout,
    run: &RunRef,
    now: Timestamp,
) -> Result<RunRemoval, PruneError> {
    check_owner(io, layout)?;
    let standing = examine(io, layout, run)?;
    let goes = match &standing {
        RunStanding::Finished { .. } => true,
        RunStanding::Leftover | RunStanding::Damaged { .. } => is_old(&run.run_id, now),
        RunStanding::Absent
        | RunStanding::Marked
        | RunStanding::Unfinished { .. }
        | RunStanding::Blocked { .. } => false,
    };
    if !goes {
        return Ok(RunRemoval::Kept(standing));
    }

    // The long part comes first: the walk of the tree for its weight.
    let run_dir = layout.run_dir(run);
    let Some(weight) = io.weigh(&run_dir)? else {
        return Ok(RunRemoval::Kept(RunStanding::Absent));
    };
    match look_above(io, layout, &run.space, &run.workflow)? {
        Above::Folders => {}
        Above::Gone => return Ok(RunRemoval::Kept(RunStanding::Absent)),
        Above::NotAFolder(path) => {
            return Ok(RunRemoval::Kept(RunStanding::Blocked {
                path,
                reason: BlockReason::NotAFolder,
            }));
        }
    }
    // The one step at which the run stops existing for every reader.
    let parked = layout.parked_dir(run);
    if !io.rename(&run_dir, &parked)? {
        return Ok(RunRemoval::Kept(RunStanding::Absent));
    }
    // A parked folder that is gone already was removed by someone else: the run is gone,
    // and its weight was taken.
    io.remove_tree(&parked)?;
    Ok(RunRemoval::Removed {
        standing,
        freed: weight.whole(),
    })
}

/// Looks at one file and removes it when the look shows a regular file. The weight of the
/// file when it was removed by this call; `None` when it is left or was gone.
fn remove_regular_file(io: &Io, path: &str) -> Result<Option<TreeSize>, StorageError> {
    match io.look_with_length(path)? {
        Some((Kind::File, weight)) => Ok(io.remove_file_found(path)?.then_some(weight)),
        Some((Kind::Folder | Kind::Other, _)) | None => Ok(None),
    }
}

/// `remove_run_logs`: the owner, the examination, and for a finished run every regular file
/// with a log name or a temporary log name in its step folders.
fn remove_run_logs(io: &Io, layout: &Layout, run: &RunRef) -> Result<LogsRemoval, PruneError> {
    check_owner(io, layout)?;
    let standing = examine(io, layout, run)?;
    if !matches!(standing, RunStanding::Finished { .. }) {
        return Ok(LogsRemoval::Kept(standing));
    }
    let mut freed = TreeSize::default();
    let steps_dir = layout.steps_dir(run);
    match io.inspect(&steps_dir)? {
        None => return Ok(LogsRemoval::Removed { freed }),
        Some(Kind::Folder) => {}
        Some(Kind::File | Kind::Other) => {
            return Ok(LogsRemoval::Kept(RunStanding::Blocked {
                path: steps_dir,
                reason: BlockReason::NotAFolder,
            }));
        }
    }
    // The step folders: what the listing shows as a folder under the name of a step key.
    // Everything else in `steps` is passed over with what it holds.
    let mut steps = Vec::new();
    io.each_entry(&steps_dir, |name, kind| {
        if kind == Kind::Folder
            && let Some(step) = layout::step_of_folder_name(name)
        {
            steps.push(step);
        }
    })?;
    for step in &steps {
        let step_dir = layout.step_dir(run, step);
        let mut logs = Vec::new();
        io.each_entry(&step_dir, |name, kind| {
            if kind == Kind::File
                && (layout::is_log_name(name) || layout::is_temporary_log_name(name))
            {
                logs.push(layout::listed_entry(&step_dir, name));
            }
        })?;
        for log in &logs {
            if let Some(weight) = remove_regular_file(io, log)? {
                freed.add(weight);
            }
        }
    }
    Ok(LogsRemoval::Removed { freed })
}

/// Counts one refusal that a sweep goes past, and keeps the first.
fn went_past(sweep: &mut Sweep, error: PruneError) {
    sweep.failed = sweep.failed.saturating_add(1);
    if sweep.first_failure.is_none() {
        sweep.first_failure = Some(error);
    }
}

/// Removes one parked folder: its weight, the three looks at the folders above it, and the
/// removal of the tree, with nothing between the looks and the removal. The weight when
/// this call removed it; `None` when it, or a folder above it, was gone.
fn remove_parked(
    io: &Io,
    layout: &Layout,
    space: &SpaceName,
    workflow: &WorkflowName,
    parked: &str,
) -> Result<Option<TreeSize>, PruneError> {
    let Some(weight) = io.weigh(parked)? else {
        return Ok(None);
    };
    match look_above(io, layout, space, workflow)? {
        Above::Folders => {}
        Above::Gone => return Ok(None),
        Above::NotAFolder(path) => return Err(PruneError::NotAFolder { path }),
    }
    Ok(io.remove_tree(parked)?.then(|| weight.whole()))
}

/// The parked folders of one workflow folder, which the listing of its space folder showed
/// to be a folder.
fn sweep_workflow(
    io: &Io,
    layout: &Layout,
    space: &SpaceName,
    workflow: &WorkflowName,
    sweep: &mut Sweep,
) {
    let workflow_dir = layout.runs_workflow_dir(space, workflow);
    let listed = io.each_entry(&workflow_dir, |name, kind| {
        if kind != Kind::Folder || layout::run_of_parked_name(name).is_none() {
            return;
        }
        let parked = layout::listed_entry(&workflow_dir, name);
        match remove_parked(io, layout, space, workflow, &parked) {
            Ok(Some(weight)) => {
                sweep.parked = sweep.parked.saturating_add(1);
                sweep.freed.add(weight);
            }
            Ok(None) => {}
            Err(error) => went_past(sweep, error),
        }
    });
    if let Err(error) = listed {
        went_past(sweep, error.into());
    }
}

/// The parked folders below `runs`, which a look showed to be a folder. Nothing is held
/// but the counters of the sweep and the open folders of one path.
fn sweep_runs(io: &Io, layout: &Layout, sweep: &mut Sweep) {
    let runs_dir = layout.runs_dir();
    let listed = io.each_entry(&runs_dir, |name, kind| {
        if kind != Kind::Folder {
            return;
        }
        let Some(space) = layout::space_of_folder_name(name) else {
            return;
        };
        let space_dir = layout.runs_space_dir(&space);
        let listed = io.each_entry(&space_dir, |name, kind| {
            if kind != Kind::Folder {
                return;
            }
            if let Some(workflow) = layout::workflow_of_folder_name(name) {
                sweep_workflow(io, layout, &space, &workflow, sweep);
            }
        });
        if let Err(error) = listed {
            went_past(sweep, error.into());
        }
    });
    if let Err(error) = listed {
        went_past(sweep, error.into());
    }
}

/// The temporary files of markers in `active`, which a look showed to be a folder: regular
/// files with the temporary name of a marker whose run id is old at `now`.
fn sweep_active(io: &Io, layout: &Layout, now: Timestamp, sweep: &mut Sweep) {
    let active = layout.active_dir();
    let listed = io.each_entry(&active, |name, kind| {
        if kind != Kind::File {
            return;
        }
        let Some(run) = layout::run_of_temporary_marker_name(name) else {
            return;
        };
        if !is_old(&run.run_id, now) {
            return;
        }
        match remove_regular_file(io, &layout::listed_entry(&active, name)) {
            Ok(Some(weight)) => {
                sweep.temporary = sweep.temporary.saturating_add(1);
                sweep.freed.add(weight);
            }
            Ok(None) => {}
            Err(error) => went_past(sweep, error.into()),
        }
    });
    if let Err(error) = listed {
        went_past(sweep, error.into());
    }
}

/// What a look at `runs` or at `active` found for a sweep or for the size: whether a
/// folder is there. Something that is no folder ends the call.
fn top_folder(io: &Io, path: String) -> Result<bool, PruneError> {
    match io.inspect(&path)? {
        None => Ok(false),
        Some(Kind::Folder) => Ok(true),
        Some(Kind::File | Kind::Other) => Err(PruneError::NotAFolder { path }),
    }
}

/// `sweep_leftovers`: the owner, the looks at `runs` and at `active`, and then nothing ends
/// the call.
fn sweep_leftovers(io: &Io, layout: &Layout, now: Timestamp) -> Result<Sweep, PruneError> {
    check_owner(io, layout)?;
    // Both looks come before anything is removed, `runs` first.
    let runs = top_folder(io, layout.runs_dir())?;
    let active = top_folder(io, layout.active_dir())?;
    let mut sweep = Sweep {
        parked: 0,
        temporary: 0,
        freed: TreeSize::default(),
        failed: 0,
        first_failure: None,
    };
    if runs {
        sweep_runs(io, layout, &mut sweep);
    }
    if active {
        sweep_active(io, layout, now, &mut sweep);
    }
    Ok(sweep)
}

/// `runs_size`: one look at `runs` and one walk below it. `runs` itself is not counted.
fn runs_size(io: &Io, layout: &Layout) -> Result<TreeSize, PruneError> {
    let runs_dir = layout.runs_dir();
    if !top_folder(io, runs_dir.clone())? {
        return Ok(TreeSize::default());
    }
    // A link that took the place of `runs` since the look is weighed as a link: it has
    // nothing inside.
    Ok(io
        .weigh(&runs_dir)?
        .map_or_else(TreeSize::default, |weight| weight.inside))
}

/// `run_standing` does its work in place: its future is ready at the first poll. Each of
/// the other five does all its file operations in one piece of work that it hands to
/// `blocking::off_thread`, the examination of the run included, so no change of thread lies
/// between the examination and the rename.
impl PruneStore for FileStore {
    async fn old_runs(&self, query: &OldRunsQuery) -> Result<OldRuns, ListRunsError> {
        let layout = self.layout.clone();
        let asked = query.clone();
        blocking::off_thread(&self.io, move |io| old_runs(io, &layout, &asked))
            .await
            .map_err(|source| ListRunsError::Worker { source })?
    }

    async fn run_standing(&self, run: &RunRef) -> Result<RunStanding, StorageError> {
        examine(&self.io, &self.layout, run)
    }

    async fn remove_run(&self, run: &RunRef, now: Timestamp) -> Result<RunRemoval, PruneError> {
        let layout = self.layout.clone();
        let run = run.clone();
        blocking::off_thread(&self.io, move |io| remove_run(io, &layout, &run, now))
            .await
            .map_err(|source| PruneError::Worker { source })?
    }

    async fn remove_run_logs(&self, run: &RunRef) -> Result<LogsRemoval, PruneError> {
        let layout = self.layout.clone();
        let run = run.clone();
        blocking::off_thread(&self.io, move |io| remove_run_logs(io, &layout, &run))
            .await
            .map_err(|source| PruneError::Worker { source })?
    }

    async fn sweep_leftovers(&self, now: Timestamp) -> Result<Sweep, PruneError> {
        let layout = self.layout.clone();
        blocking::off_thread(&self.io, move |io| sweep_leftovers(io, &layout, now))
            .await
            .map_err(|source| PruneError::Worker { source })?
    }

    async fn runs_size(&self) -> Result<TreeSize, PruneError> {
        let layout = self.layout.clone();
        blocking::off_thread(&self.io, move |io| runs_size(io, &layout))
            .await
            .map_err(|source| PruneError::Worker { source })?
    }
}
