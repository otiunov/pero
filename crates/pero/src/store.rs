//! The provisional layout of the data root, and the writing of state files.
//!
//! A stub of task 020-skeleton: it is no interface. Task 110 designs the state store and its
//! layout, and task 300 removes this module. The layout here:
//!
//! ```text
//! <data root>/runs/<space>/<workflow>/<run id>/workflow.yaml
//! <data root>/runs/<space>/<workflow>/<run id>/context.json
//! <data root>/runs/<space>/<workflow>/<run id>/run.json
//! <data root>/runs/<space>/<workflow>/<run id>/steps/<step key>/state.json
//! <data root>/runs/<space>/<workflow>/<run id>/steps/<step key>/result.json
//! ```
//!
//! The daemon writes every file but `result.json`, which only the wrapper writes. Every write
//! goes through `pero_platform::write_atomic`.

use std::path::Path;

use pero_contracts::state::{StateFile, StepKey, WriteError};
use pero_contracts::{RunId, SpaceName, WorkflowName};
use pero_platform::{AtomicWriteError, write_atomic};

/// The paths of one run folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RunPaths {
    dir: String,
}

impl RunPaths {
    /// The run folder of this run below the data root.
    pub(crate) fn new(
        data_root: &str,
        space: &SpaceName,
        workflow: &WorkflowName,
        run_id: &RunId,
    ) -> RunPaths {
        RunPaths {
            dir: format!("{data_root}/runs/{space}/{workflow}/{run_id}"),
        }
    }

    /// The run folder.
    pub(crate) fn dir(&self) -> &str {
        &self.dir
    }

    /// The copy of the workflow file.
    pub(crate) fn workflow_file(&self) -> String {
        format!("{}/workflow.yaml", self.dir)
    }

    /// The run context.
    pub(crate) fn context_file(&self) -> String {
        format!("{}/context.json", self.dir)
    }

    /// The run state.
    pub(crate) fn run_file(&self) -> String {
        format!("{}/run.json", self.dir)
    }

    /// The folder of one command of the run.
    pub(crate) fn step_dir(&self, step: &StepKey) -> String {
        format!("{}/steps/{step}", self.dir)
    }

    /// The step state.
    pub(crate) fn step_state_file(&self, step: &StepKey) -> String {
        format!("{}/state.json", self.step_dir(step))
    }

    /// The step result, written by the wrapper.
    pub(crate) fn result_file(&self, step: &StepKey) -> String {
        format!("{}/result.json", self.step_dir(step))
    }
}

/// Creates the run folder with its missing parents. `Ok(false)` when a run folder of this id
/// exists already; nothing is changed then.
pub(crate) fn create_run_dir(paths: &RunPaths) -> Result<bool, StoreError> {
    let dir = Path::new(paths.dir());
    if let Some(parent) = dir.parent() {
        create_dir_all(parent)?;
    }
    match std::fs::create_dir(dir) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => Ok(false),
        Err(source) => Err(StoreError::CreateDir {
            path: paths.dir().to_owned(),
            source,
        }),
    }
}

/// Creates a folder with its missing parents.
pub(crate) fn create_dir_all(path: &Path) -> Result<(), StoreError> {
    std::fs::create_dir_all(path).map_err(|source| StoreError::CreateDir {
        path: path.display().to_string(),
        source,
    })
}

/// Writes bytes to a file, through a temporary file and a rename.
pub(crate) fn write_bytes(path: &str, bytes: &[u8]) -> Result<(), StoreError> {
    write_atomic(Path::new(path), bytes).map_err(|source| StoreError::Write {
        path: path.to_owned(),
        source,
    })
}

/// Writes a state document to its file.
pub(crate) fn write_state<T: StateFile>(path: &str, value: &T) -> Result<(), StoreError> {
    let bytes = value.to_json().map_err(|source| StoreError::Encode {
        path: path.to_owned(),
        source,
    })?;
    write_bytes(path, &bytes)
}

/// The bytes of a file; `None` when the file does not exist.
pub(crate) fn read_optional(path: &str) -> Result<Option<Vec<u8>>, std::io::Error> {
    match std::fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// Why the daemon could not record something in the data root.
#[derive(Debug, thiserror::Error)]
pub(crate) enum StoreError {
    /// A folder could not be created.
    #[error("cannot create the folder {path}")]
    CreateDir {
        path: String,
        #[source]
        source: std::io::Error,
    },
    /// A document could not be written as JSON.
    #[error("cannot write the document for the file {path}")]
    Encode {
        path: String,
        #[source]
        source: WriteError,
    },
    /// A file could not be written.
    #[error("cannot write the file {path}")]
    Write {
        path: String,
        #[source]
        source: AtomicWriteError,
    },
}
