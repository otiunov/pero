//! What passes between the two ends of the wrapper: one attempt of one command.

use std::collections::BTreeMap;

use pero_contracts::RunId;
use pero_contracts::state::StepKey;
use serde::{Deserialize, Serialize};

/// The document that `Launcher::start` writes and `run_wrapper` reads: one JSON object.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Document {
    /// The run of the attempt.
    pub(crate) run_id: RunId,
    /// The command of the run.
    pub(crate) step: StepKey,
    /// The number of the attempt.
    pub(crate) attempt: u32,
    /// The command, given to `sh` as it is.
    pub(crate) command: String,
    /// The working directory, an absolute path.
    pub(crate) workdir: String,
    /// The absolute path of the file the wrapper writes the step result to.
    pub(crate) result_file: String,
    /// The whole environment of the command.
    pub(crate) env: BTreeMap<String, String>,
}

/// One attempt of one command of a run, as the wrapper needs it.
#[derive(Debug, Clone)]
pub struct StepStart {
    pub(crate) document: Document,
}

impl StepStart {
    /// `command` is given to `sh` as it is. `workdir` is the working directory, an absolute
    /// path. `result_file` is the absolute path of the file the wrapper writes the step result
    /// to; its folder exists. The environment is empty until `env` is called.
    pub fn new(
        run_id: RunId,
        step: StepKey,
        attempt: u32,
        command: impl Into<String>,
        workdir: impl Into<String>,
        result_file: impl Into<String>,
    ) -> StepStart {
        StepStart {
            document: Document {
                run_id,
                step,
                attempt,
                command: command.into(),
                workdir: workdir.into(),
                result_file: result_file.into(),
                env: BTreeMap::new(),
            },
        }
    }

    /// The whole environment of the command.
    pub fn env(mut self, env: BTreeMap<String, String>) -> StepStart {
        self.document.env = env;
        self
    }
}
