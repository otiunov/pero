//! The file implementation of the state store.

mod blocking;
mod commands;
mod history;
mod io;
mod layout;
mod logs;
mod prune;
#[cfg(test)]
mod tests;
mod workflows;

use std::cell::RefCell;
use std::collections::BTreeSet;

use pero_contracts::api::RunRef;
use pero_contracts::state::{
    ActiveRunMarker, RunContext, RunState, StateFile, StepKey, StepResult, StepState, WriteError,
};
use pero_contracts::{ContentHash, RunId};

use crate::error::{CreateRunError, DataRootError, ReadStateError, StorageError, WriteStateError};
use crate::store::{AttemptFiles, NewRun, RunFiles, RunStore, StepFiles, Take};

use io::{Created, Io, Kind};
use layout::Layout;

/// The file implementation of the state store, over one data root.
///
/// One value is made for a data root, at the start of the daemon, and shared by reference
/// or as `Rc<FileStore>`. Which runs the value owns lives in the value.
#[derive(Debug)]
pub struct FileStore {
    /// Every path below the data root.
    layout: Layout,
    /// The file operations.
    io: Io,
    /// The runs that this value created or took and has not finished, each by the name of
    /// its marker, which is its address. Nothing on disk records an owner.
    owned: RefCell<BTreeSet<String>>,
    /// The commands without a run whose place this value made and has not removed, each by
    /// its id. Nothing on disk records an owner.
    commands: RefCell<BTreeSet<RunId>>,
}

impl FileStore {
    /// A store over the data root. No input or output: the root need not exist.
    pub fn new(data_root: impl Into<String>) -> Result<FileStore, DataRootError> {
        let path = data_root.into();
        if !path.starts_with('/') {
            return Err(DataRootError::NotAbsolute { path });
        }
        Ok(FileStore {
            layout: Layout::new(&path),
            io: Io::default(),
            owned: RefCell::new(BTreeSet::new()),
            commands: RefCell::new(BTreeSet::new()),
        })
    }

    /// The data root, without the slashes that ended it; `/` stays `/`.
    pub fn data_root(&self) -> &str {
        self.layout.root()
    }

    fn owns(&self, run: &RunRef) -> bool {
        self.owned.borrow().contains(&layout::marker_name(run))
    }

    fn own(&self, run: &RunRef) {
        self.owned.borrow_mut().insert(layout::marker_name(run));
    }

    fn disown(&self, run: &RunRef) {
        self.owned.borrow_mut().remove(&layout::marker_name(run));
    }

    /// `create_run`: the checks of the values, the bytes of every document, then the storage.
    #[expect(
        clippy::result_large_err,
        reason = "the fields of CreateRunError are fixed by the specification (section 5.4); \
                  HashMismatch holds the address and two hashes, 136 bytes"
    )]
    fn create(&self, new: &NewRun) -> Result<(), CreateRunError> {
        let run = new.run_ref();

        // The values, in the order of the specification (N2). Nothing is touched before
        // all of them hold.
        if new.state.status.is_finished() {
            return Err(CreateRunError::Finished {
                run,
                status: new.state.status,
            });
        }
        if new.context.run_id != run.run_id
            || new.context.space != run.space
            || new.context.workflow != run.workflow
        {
            return Err(CreateRunError::ContextMismatch { run });
        }
        let mut keys = BTreeSet::new();
        for step in &new.steps {
            // An element with both faults is reported for its run id.
            if step.run_id != run.run_id {
                return Err(CreateRunError::StepMismatch {
                    run,
                    step: step.step.clone(),
                    found: step.run_id.clone(),
                });
            }
            if !keys.insert(&step.step) {
                return Err(CreateRunError::DuplicateStep {
                    run,
                    step: step.step.clone(),
                });
            }
        }
        let found = ContentHash::of(&new.workflow);
        if found != new.context.workflow_hash {
            return Err(CreateRunError::HashMismatch {
                run,
                expected: new.context.workflow_hash,
                found,
            });
        }

        // The bytes of every document (N3): the context, the step states as listed, the run
        // state. The marker is built by the store and comes last.
        let encode = |bytes: Result<Vec<u8>, WriteError>| {
            bytes.map_err(|source| CreateRunError::Encode {
                run: run.clone(),
                source,
            })
        };
        let context = encode(new.context.to_json())?;
        let mut steps = Vec::with_capacity(new.steps.len());
        for step in &new.steps {
            steps.push((&step.step, encode(step.to_json())?));
        }
        let state = encode(new.state.to_json())?;
        let marker = encode(
            ActiveRunMarker {
                format: ActiveRunMarker::FORMAT,
                space: run.space.clone(),
                workflow: run.workflow.clone(),
                run_id: run.run_id.clone(),
            }
            .to_json(),
        )?;

        // The storage (N5).
        // 1. The folder of the workflow, with the folders above it.
        self.io.create_folders(&self.layout.workflow_dir(&run))?;
        // 2. The folder of the markers, before the run folder: a failure here must not
        //    take the run id.
        self.io.create_folders(&self.layout.active_dir())?;
        // 3. The run folder, alone. Creating it takes the run id.
        match self.io.create_folder(&self.layout.run_dir(&run))? {
            Created::New => {}
            Created::Existed => return Err(CreateRunError::IdTaken { run }),
        }
        // 4. The marker, before any file of the run.
        let marker_path = self.layout.marker(&run);
        self.io.write(&marker_path, &marker)?;
        // 5 to 8. The files of the run, the run state last.
        if let Err(error) = self.write_new_run(&run, &new.workflow, &context, &steps, &state) {
            // The run does not exist, so its marker goes again (N7). When that fails too,
            // the first failure is the one reported, and `take_run` clears the marker later.
            let _ = self.io.remove_file(&marker_path);
            return Err(error.into());
        }
        self.own(&run);
        Ok(())
    }

    /// Steps 5 to 8 of the creation of a run (N5): the workflow copy, the context, the folder
    /// `steps` with every step state, and the run state last, which makes the run exist.
    fn write_new_run(
        &self,
        run: &RunRef,
        workflow: &[u8],
        context: &[u8],
        steps: &[(&StepKey, Vec<u8>)],
        state: &[u8],
    ) -> Result<(), StorageError> {
        // 5.
        self.io.write(&self.layout.workflow_copy(run), workflow)?;
        // 6.
        self.io.write(&self.layout.context_file(run), context)?;
        // 7.
        self.io.create_folder(&self.layout.steps_dir(run))?;
        for (step, bytes) in steps {
            self.io.create_folder(&self.layout.step_dir(run, step))?;
            self.io.write(&self.layout.step_state(run, step), bytes)?;
        }
        // 8.
        self.io.write(&self.layout.run_state(run), state)
    }

    /// `write_run_state`.
    fn write_run(&self, state: &RunState) -> Result<(), WriteStateError> {
        let run = RunRef {
            space: state.space.clone(),
            workflow: state.workflow.clone(),
            run_id: state.run_id.clone(),
        };
        // W1, then W2.
        if !self.owns(&run) {
            return Err(WriteStateError::NotOwned { run });
        }
        let bytes = match state.to_json() {
            Ok(bytes) => bytes,
            Err(source) => return Err(WriteStateError::Encode { run, source }),
        };
        // W3: the state first.
        self.io.write(&self.layout.run_state(&run), &bytes)?;
        if state.status.is_finished() {
            // W4: the marker goes after the finished state is written. W5: when it cannot
            // be removed the run stays owned, so that the same call can be made again.
            self.io.remove_file(&self.layout.marker(&run))?;
            self.disown(&run);
        }
        Ok(())
    }

    /// `write_step_state`.
    fn write_step(&self, run: &RunRef, state: &StepState) -> Result<(), WriteStateError> {
        // W7: the run id of the state, the ownership, the bytes.
        if state.run_id != run.run_id {
            return Err(WriteStateError::StepMismatch {
                run: run.clone(),
                step: state.step.clone(),
                found: state.run_id.clone(),
            });
        }
        if !self.owns(run) {
            return Err(WriteStateError::NotOwned { run: run.clone() });
        }
        let bytes = state.to_json().map_err(|source| WriteStateError::Encode {
            run: run.clone(),
            source,
        })?;
        // W8: the two folders, each alone, so a run folder that is gone is not made again
        // (W9). What has the name of one of them already is not looked at: when it is no
        // folder, the write below fails.
        self.io.create_folder(&self.layout.steps_dir(run))?;
        self.io
            .create_folder(&self.layout.step_dir(run, &state.step))?;
        self.io
            .write(&self.layout.step_state(run, &state.step), &bytes)?;
        Ok(())
    }

    /// Reads one document. `None` when nothing is at the path; an error when the file is
    /// not a whole document of its kind or when `placed` says that it names another place.
    fn read_document<T: StateFile>(
        &self,
        path: String,
        placed: impl FnOnce(&T) -> bool,
    ) -> Result<Option<T>, ReadStateError> {
        let Some(bytes) = self.io.read(&path)? else {
            return Ok(None);
        };
        let document = match T::from_json(&bytes) {
            Ok(document) => document,
            Err(source) => return Err(ReadStateError::Document { path, source }),
        };
        if !placed(&document) {
            return Err(ReadStateError::Misplaced {
                path,
                kind: T::KIND,
            });
        }
        Ok(Some(document))
    }

    fn read_step(&self, run: &RunRef, step: &StepKey) -> Result<Option<StepState>, ReadStateError> {
        self.read_document(self.layout.step_state(run, step), |state: &StepState| {
            state.run_id == run.run_id && state.step == *step
        })
    }

    /// `workflow_copy`.
    fn read_copy(&self, context: &RunContext) -> Result<Vec<u8>, ReadStateError> {
        let run = RunRef {
            space: context.space.clone(),
            workflow: context.workflow.clone(),
            run_id: context.run_id.clone(),
        };
        let path = self.layout.workflow_copy(&run);
        let Some(bytes) = self.io.read(&path)? else {
            return Err(ReadStateError::CopyMissing { path });
        };
        let found = ContentHash::of(&bytes);
        if found != context.workflow_hash {
            return Err(ReadStateError::CopyHash {
                path,
                expected: context.workflow_hash,
                found,
            });
        }
        Ok(bytes)
    }

    /// `step_states`.
    fn read_steps(&self, run: &RunRef) -> Result<Vec<StepState>, ReadStateError> {
        let Some(entries) = self.io.list(&self.layout.steps_dir(run))? else {
            return Ok(Vec::new());
        };
        let mut keys: Vec<StepKey> = entries
            .iter()
            .filter(|entry| entry.kind == Kind::Folder)
            .filter_map(|entry| layout::step_of_folder_name(&entry.name))
            .collect();
        keys.sort();
        let mut states = Vec::with_capacity(keys.len());
        for key in &keys {
            if let Some(state) = self.read_step(run, key)? {
                states.push(state);
            }
        }
        Ok(states)
    }

    /// `active_runs`: the names in the folder of the markers, and nothing else.
    fn list_active(&self) -> Result<Vec<RunRef>, StorageError> {
        let Some(entries) = self.io.list(&self.layout.active_dir())? else {
            return Ok(Vec::new());
        };
        let mut runs: Vec<RunRef> = entries
            .iter()
            .filter(|entry| entry.kind == Kind::File)
            .filter_map(|entry| layout::run_of_marker_name(&entry.name))
            .collect();
        runs.sort_by(RunRef::list_order);
        Ok(runs)
    }

    /// `take_run`, in the order of T1.
    fn take(&self, run: &RunRef) -> Result<Take, StorageError> {
        if self.owns(run) {
            return Ok(Take::Owned);
        }
        let marker = self.layout.marker(run);
        if self.io.inspect(&marker)? != Some(Kind::File) {
            return Ok(Take::NotActive);
        }
        // The run state is looked at, not read: whatever is there, the run is taken (T2).
        if self.io.inspect(&self.layout.run_state(run))?.is_none() {
            self.io.remove_file(&marker)?;
            return Ok(Take::Leftover);
        }
        self.own(run);
        Ok(Take::Taken)
    }
}

/// Every method does its work in place: its future is ready at the first poll.
impl RunStore for FileStore {
    async fn create_run(&self, new: &NewRun) -> Result<(), CreateRunError> {
        self.create(new)
    }

    async fn write_run_state(&self, state: &RunState) -> Result<(), WriteStateError> {
        self.write_run(state)
    }

    async fn write_step_state(
        &self,
        run: &RunRef,
        state: &StepState,
    ) -> Result<(), WriteStateError> {
        self.write_step(run, state)
    }

    async fn run_state(&self, run: &RunRef) -> Result<Option<RunState>, ReadStateError> {
        self.read_document(self.layout.run_state(run), |state: &RunState| {
            state.space == run.space && state.workflow == run.workflow && state.run_id == run.run_id
        })
    }

    async fn run_context(&self, run: &RunRef) -> Result<Option<RunContext>, ReadStateError> {
        self.read_document(self.layout.context_file(run), |context: &RunContext| {
            context.space == run.space
                && context.workflow == run.workflow
                && context.run_id == run.run_id
        })
    }

    async fn workflow_copy(&self, context: &RunContext) -> Result<Vec<u8>, ReadStateError> {
        self.read_copy(context)
    }

    async fn step_state(
        &self,
        run: &RunRef,
        step: &StepKey,
    ) -> Result<Option<StepState>, ReadStateError> {
        self.read_step(run, step)
    }

    async fn step_states(&self, run: &RunRef) -> Result<Vec<StepState>, ReadStateError> {
        self.read_steps(run)
    }

    async fn step_result(
        &self,
        run: &RunRef,
        step: &StepKey,
        attempt: u32,
    ) -> Result<Option<StepResult>, ReadStateError> {
        self.read_document(
            self.layout.result_file(run, step, attempt),
            |result: &StepResult| {
                result.run_id == run.run_id && result.step == *step && result.attempt == attempt
            },
        )
    }

    async fn active_runs(&self) -> Result<Vec<RunRef>, StorageError> {
        self.list_active()
    }

    async fn take_run(&self, run: &RunRef) -> Result<Take, StorageError> {
        self.take(run)
    }

    fn run_files(&self, run: &RunRef) -> RunFiles {
        RunFiles {
            dir: self.layout.run_dir(run),
            context_file: self.layout.context_file(run),
            steps_dir: self.layout.steps_dir(run),
        }
    }

    fn step_files(&self, run: &RunRef, step: &StepKey) -> StepFiles {
        StepFiles {
            dir: self.layout.step_dir(run, step),
            output_dir: self.layout.output_dir(run, step),
        }
    }

    fn attempt_files(&self, run: &RunRef, step: &StepKey, attempt: u32) -> AttemptFiles {
        AttemptFiles {
            result_file: self.layout.result_file(run, step, attempt),
            log_file: self.layout.log_file(run, step, attempt),
        }
    }
}
