//! The run list of the file store: one page of the run history, read from the names of the
//! run folders or of the markers and from the two documents of each run of the page.
//!
//! A call has two parts. The *pass* looks at the folders of the scope and lists them once,
//! and keeps the first addresses of the list order: as many as one call may examine. It
//! opens no file. The *examination* opens the documents of those addresses, in order, until
//! the page is full. Nothing is kept between two calls, and nothing is written or removed:
//! this module creates no folder and changes no file.
//!
//! No link is followed below the data root: a folder is listed only after a look or a
//! listing of the same call showed a folder there, and a file is read only after a look of
//! the same call showed a regular file.

#[cfg(test)]
mod tests;

use std::cmp::Ordering;
use std::collections::BTreeSet;

use pero_contracts::api::{MAX_RUN_LIST_LIMIT, RunListResponse, RunRef, RunSummary};
use pero_contracts::state::{RunContext, RunState, StateFile};
use pero_contracts::{SpaceName, WorkflowName};

use crate::error::{ListRunsError, StorageError, UnlistedRunError};
use crate::history_store::{
    ForeignEntries, HistoryStore, RUN_LIST_SLACK, RunPage, RunQuery, RunScope, UnlistedRun,
};

use super::FileStore;
use super::blocking;
use super::io::{Io, Kind};
use super::layout::{self, Layout};

/// The most runs in the page of a query: its limit, at least 1 and at most the greatest
/// limit of the list command.
fn effective_limit(query: &RunQuery) -> usize {
    let limit = query.limit.clamp(1, MAX_RUN_LIST_LIMIT);
    usize::try_from(limit).unwrap_or(usize::MAX)
}

/// How many addresses one call examines at most: the page, one run beyond it, and the slack.
fn window(query: &RunQuery) -> usize {
    let slack = usize::try_from(RUN_LIST_SLACK).unwrap_or(usize::MAX);
    effective_limit(query)
        .saturating_add(1)
        .saturating_add(slack)
}

/// Whether the address follows the cursor of the query; every address does when there is
/// no cursor.
fn follows(after: Option<&RunRef>, run: &RunRef) -> bool {
    after.is_none_or(|after| after.list_order(run) == Ordering::Less)
}

/// Whether the run belongs to the scope.
fn in_scope(scope: &RunScope, run: &RunRef) -> bool {
    match scope {
        RunScope::Workflow { space, workflow } => run.space == *space && run.workflow == *workflow,
        RunScope::Spaces(spaces) => spaces.contains(&run.space),
    }
}

/// The first addresses of the list order among those it is offered, at most `size` of them.
/// What it holds does not grow with the number of offers.
#[derive(Debug)]
struct Selection {
    /// The most addresses that are kept.
    size: usize,
    /// The addresses, in the order of the list, each once.
    held: Vec<RunRef>,
    /// Whether an address was offered that is not held: one beyond the last of `held`.
    more: bool,
}

impl Selection {
    fn new(size: usize) -> Selection {
        Selection {
            size,
            // One more than the size: an address that enters a full selection is put in
            // before the last one is dropped.
            held: Vec::with_capacity(size.saturating_add(1)),
            more: false,
        }
    }

    /// Offers one address. An address that is held already is no offer.
    fn offer(&mut self, run: &RunRef) {
        if self.held.len() >= self.size
            && let Some(last) = self.held.last()
            && last.list_order(run) == Ordering::Less
        {
            // It comes after everything that is held, and the selection is full.
            self.more = true;
            return;
        }
        let Err(place) = self.held.binary_search_by(|held| held.list_order(run)) else {
            return;
        };
        self.held.insert(place, run.clone());
        if self.held.len() > self.size {
            self.held.pop();
            self.more = true;
        }
    }
}

/// The count of the foreign entries of one call, and the least of their paths.
#[derive(Debug, Default)]
pub(super) struct Foreign(pub(super) ForeignEntries);

impl Foreign {
    /// Counts one entry. It is given as its folder and its name, and nothing is done with
    /// it but to write its path.
    pub(super) fn add(&mut self, dir: &str, name: &str) {
        self.add_path(layout::entry_of(dir, name));
    }

    fn add_path(&mut self, path: String) {
        self.0.count = self.0.count.saturating_add(1);
        // The order of `String` is the order of the bytes.
        if self.0.first.as_ref().is_none_or(|first| path < *first) {
            self.0.first = Some(path);
        }
    }
}

/// What the pass of one call found.
#[derive(Debug)]
struct Found {
    /// The first candidates that follow the cursor, in order: at most the window.
    candidates: Vec<RunRef>,
    /// Whether more candidates follow the cursor than `candidates` holds.
    more: bool,
    /// The foreign entries that the looks and the listings met.
    foreign: ForeignEntries,
}

/// What a look at a folder of the scope found.
enum Place {
    /// A folder.
    Folder,
    /// Nothing, or something that is no folder: there are no runs.
    NoRuns,
}

/// The pass of one call: every look and every listing of the folders of the scope. It opens
/// no file, and it holds the selection and, for a set of spaces, the workflow names of one
/// space at a time.
struct Pass<'a> {
    io: &'a Io,
    layout: &'a Layout,
    after: Option<&'a RunRef>,
    selection: Selection,
    foreign: Foreign,
}

impl Pass<'_> {
    /// Looks at the folder that holds everything of a mode, `runs` or `active`. `false`
    /// when nothing is there.
    fn top(&self, path: String) -> Result<bool, ListRunsError> {
        match self.io.inspect(&path)? {
            None => Ok(false),
            Some(Kind::Folder) => Ok(true),
            Some(Kind::File | Kind::Other) => Err(ListRunsError::NotAFolder { path }),
        }
    }

    /// Looks at the folder of a space or of a workflow of the scope. Something that is no
    /// folder there is foreign.
    fn folder(&mut self, path: String) -> Result<Place, StorageError> {
        match self.io.inspect(&path)? {
            None => Ok(Place::NoRuns),
            Some(Kind::Folder) => Ok(Place::Folder),
            Some(Kind::File | Kind::Other) => {
                self.foreign.add_path(path);
                Ok(Place::NoRuns)
            }
        }
    }

    /// The history mode.
    fn history(&mut self, scope: &RunScope) -> Result<(), ListRunsError> {
        if !self.top(self.layout.runs_dir())? {
            return Ok(());
        }
        match scope {
            RunScope::Workflow { space, workflow } => {
                if let Place::NoRuns = self.folder(self.layout.runs_space_dir(space))? {
                    return Ok(());
                }
                let dir = self.layout.runs_workflow_dir(space, workflow);
                if let Place::NoRuns = self.folder(dir)? {
                    return Ok(());
                }
                self.workflow(space, workflow)?;
            }
            RunScope::Spaces(spaces) => {
                for space in spaces {
                    self.space(space)?;
                }
            }
        }
        Ok(())
    }

    /// Lists the folder of one space of a set and then the folder of each of its workflows.
    fn space(&mut self, space: &SpaceName) -> Result<(), StorageError> {
        let dir = self.layout.runs_space_dir(space);
        if let Place::NoRuns = self.folder(dir.clone())? {
            return Ok(());
        }
        let mut workflows = Vec::new();
        let foreign = &mut self.foreign;
        // A folder that is gone when it is listed gives no entries.
        self.io.each_entry(&dir, |name, kind| {
            if layout::is_hidden(name) {
                return;
            }
            match layout::workflow_of_folder_name(name) {
                Some(workflow) if kind == Kind::Folder => workflows.push(workflow),
                _ => foreign.add(&dir, name),
            }
        })?;
        for workflow in &workflows {
            self.workflow(space, workflow)?;
        }
        Ok(())
    }

    /// Lists the folder of one workflow, which a look or a listing of this call showed to be
    /// a folder. Nothing of it is kept but what the selection takes.
    fn workflow(&mut self, space: &SpaceName, workflow: &WorkflowName) -> Result<(), StorageError> {
        let dir = self.layout.runs_workflow_dir(space, workflow);
        let after = self.after;
        let selection = &mut self.selection;
        let foreign = &mut self.foreign;
        // One address for every candidate of the folder: only its run id changes, so a
        // candidate that the selection does not take costs no copy of the two names.
        let mut candidate: Option<RunRef> = None;
        self.io.each_entry(&dir, |name, kind| {
            if layout::is_hidden(name) {
                return;
            }
            let run_id = match layout::run_of_folder_name(name) {
                Some(run_id) if kind == Kind::Folder => run_id,
                _ => return foreign.add(&dir, name),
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
            if follows(after, run) {
                selection.offer(run);
            }
        })?;
        Ok(())
    }

    /// The active mode: the names of the markers, and nothing below `runs`.
    fn active(&mut self, scope: &RunScope) -> Result<(), ListRunsError> {
        let dir = self.layout.active_dir();
        if !self.top(dir.clone())? {
            return Ok(());
        }
        let after = self.after;
        let selection = &mut self.selection;
        let foreign = &mut self.foreign;
        self.io.each_entry(&dir, |name, kind| {
            if layout::is_hidden(name) {
                return;
            }
            match layout::run_of_marker_name(name) {
                Some(run) if kind == Kind::File => {
                    // A marker of a run outside the scope is no candidate and not foreign.
                    if in_scope(scope, &run) && follows(after, &run) {
                        selection.offer(&run);
                    }
                }
                _ => foreign.add(&dir, name),
            }
        })?;
        Ok(())
    }
}

/// The pass of one call, with the file operations it is given.
fn pass(io: &Io, layout: &Layout, query: &RunQuery) -> Result<Found, ListRunsError> {
    let mut pass = Pass {
        io,
        layout,
        after: query.after.as_ref(),
        selection: Selection::new(window(query)),
        foreign: Foreign::default(),
    };
    if query.active_only {
        pass.active(&query.scope)?;
    } else {
        pass.history(&query.scope)?;
    }
    Ok(Found {
        candidates: pass.selection.held,
        more: pass.selection.more,
        foreign: pass.foreign.0,
    })
}

/// The page of a query that has nothing to list.
fn empty_page() -> RunPage {
    RunPage {
        answer: RunListResponse {
            runs: Vec::new(),
            next: None,
        },
        cut: false,
        unlisted: Vec::new(),
        foreign: ForeignEntries::default(),
    }
}

/// What the examination of one candidate gave: a summary when it is listed, `None` when it
/// is passed over, and the reason when it is unlisted.
type Examined = Result<Option<RunSummary>, UnlistedRunError>;

impl FileStore {
    /// The examination of one call: the documents of the candidates, in order, until the
    /// page is full. It runs from its first look to its end on the calling thread.
    fn examine(&self, query: &RunQuery, found: Found) -> RunPage {
        let limit = effective_limit(query);
        let mut runs: Vec<RunSummary> = Vec::new();
        let mut unlisted: Vec<UnlistedRun> = Vec::new();
        // How many entries of `unlisted` do not follow the last run of a full page.
        let mut unlisted_in_full_page = 0;
        let mut full = false;
        // The folders on the way to the runs that a look of this call showed to be folders.
        let mut way = BTreeSet::new();
        let last = found.candidates.last().cloned();
        for run in found.candidates {
            let examined = if query.active_only {
                self.examine_active(&run, &mut way)
            } else {
                self.examine_history(&run)
            };
            match examined {
                Ok(Some(summary)) => {
                    if runs.len() == limit {
                        // The run beyond the page: it is there, so `next` is true.
                        full = true;
                        break;
                    }
                    runs.push(summary);
                    if runs.len() == limit {
                        unlisted_in_full_page = unlisted.len();
                    }
                }
                Ok(None) => {}
                Err(error) => unlisted.push(UnlistedRun { run, error }),
            }
        }
        let (next, cut) = if full {
            // What was found unlisted beyond the last run of the page is for the next page.
            unlisted.truncate(unlisted_in_full_page);
            (runs.last().map(RunSummary::run_ref), false)
        } else if found.more {
            (last, true)
        } else {
            (None, false)
        };
        RunPage {
            answer: RunListResponse { runs, next },
            cut,
            unlisted,
            foreign: found.foreign,
        }
    }

    /// A candidate of the history mode: its folder is known from the listing.
    fn examine_history(&self, run: &RunRef) -> Examined {
        let path = self.layout.run_state(run);
        let Some(state) = self.listed_document(&path, |state: &RunState| {
            state.space == run.space && state.workflow == run.workflow && state.run_id == run.run_id
        })?
        else {
            // No run state. A folder that is gone too was removed since the pass.
            return match self.io.inspect(&self.layout.run_dir(run))? {
                None => Ok(None),
                Some(_) => Err(UnlistedRunError::NoRunState { path }),
            };
        };
        self.summary(run, &state).map(Some)
    }

    /// A candidate of the active mode: a marker names it, and the folders on the way to it
    /// are looked at first, each once per call when it is a folder.
    fn examine_active(&self, run: &RunRef, way: &mut BTreeSet<String>) -> Examined {
        let path = self.layout.run_state(run);
        for folder in [
            self.layout.runs_dir(),
            self.layout.runs_space_dir(&run.space),
            self.layout.workflow_dir(run),
        ] {
            if way.contains(&folder) {
                continue;
            }
            self.folder_on_the_way(folder.clone(), &path)?;
            way.insert(folder);
        }
        self.folder_on_the_way(self.layout.run_dir(run), &path)?;
        let Some(state) = self.listed_document(&path, |state: &RunState| {
            state.space == run.space && state.workflow == run.workflow && state.run_id == run.run_id
        })?
        else {
            return Err(UnlistedRunError::NoRunState { path });
        };
        if state.status.is_finished() {
            // The marker of a finished run: the run is not active, and it is no finding.
            return Ok(None);
        }
        self.summary(run, &state).map(Some)
    }

    /// Looks at one folder on the way to the run state at `run_state`.
    fn folder_on_the_way(&self, folder: String, run_state: &str) -> Result<(), UnlistedRunError> {
        match self.io.inspect(&folder)? {
            Some(Kind::Folder) => Ok(()),
            None => Err(UnlistedRunError::NoRunState {
                path: run_state.to_owned(),
            }),
            Some(Kind::File | Kind::Other) => Err(UnlistedRunError::NotAFolder { path: folder }),
        }
    }

    /// The summary of a run whose run state was read: the run context is read for it.
    fn summary(&self, run: &RunRef, state: &RunState) -> Result<RunSummary, UnlistedRunError> {
        let path = self.layout.context_file(run);
        let Some(context) = self.listed_document(&path, |context: &RunContext| {
            context.space == run.space
                && context.workflow == run.workflow
                && context.run_id == run.run_id
        })?
        else {
            return Err(UnlistedRunError::NoRunContext { path });
        };
        Ok(RunSummary::new(state, &context))
    }

    /// Looks at one document of a run and reads it when a regular file is there. `None`
    /// when nothing is at the path, also when the file went between the look and the read.
    fn listed_document<T: StateFile>(
        &self,
        path: &str,
        placed: impl FnOnce(&T) -> bool,
    ) -> Result<Option<T>, UnlistedRunError> {
        match self.io.inspect(path)? {
            None => return Ok(None),
            Some(Kind::File) => {}
            Some(Kind::Folder | Kind::Other) => {
                return Err(UnlistedRunError::NotAFile {
                    path: path.to_owned(),
                });
            }
        }
        let Some(bytes) = self.io.read(path)? else {
            return Ok(None);
        };
        let document = T::from_json(&bytes).map_err(|source| UnlistedRunError::Document {
            path: path.to_owned(),
            source,
        })?;
        if !placed(&document) {
            return Err(UnlistedRunError::Misplaced {
                path: path.to_owned(),
                kind: T::KIND,
            });
        }
        Ok(Some(document))
    }
}

impl HistoryStore for FileStore {
    async fn list_runs(&self, query: &RunQuery) -> Result<RunPage, ListRunsError> {
        if matches!(&query.scope, RunScope::Spaces(spaces) if spaces.is_empty()) {
            return Ok(empty_page());
        }
        let layout = self.layout.clone();
        let asked = query.clone();
        let found = blocking::off_thread(&self.io, move |io| pass(io, &layout, &asked))
            .await
            .map_err(|source| ListRunsError::Worker { source })??;
        // From here to the end nothing waits.
        Ok(self.examine(query, found))
    }
}
