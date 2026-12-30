//! What passes between the two ends of the wrapper: one attempt of one command.

use std::collections::BTreeMap;
use std::fmt;

use pero_contracts::state::StepKey;
use pero_contracts::workflow::DEFAULT_GRACE;
use pero_contracts::{Duration, RunId};
use serde::{Deserialize, Serialize};

/// The document that `Launcher::start` writes and `run_wrapper` reads: one JSON object.
///
/// It holds the values of the environment and the values to mask, so its `Debug` text is
/// written by hand and shows neither.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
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
    /// The timeout of the step, counted from the start of the command. Absent: no timeout.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) timeout: Option<Duration>,
    /// The wait after the termination signal. Always written; a document without it, which
    /// an executable of the form before this member wrote, means the default.
    #[serde(default = "default_grace")]
    pub(crate) grace: Duration,
    /// The absolute path of the log file of the attempt. Absent: the step has no log, and
    /// the output of its command goes to `/dev/null`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) log_file: Option<String>,
    /// The values that must not reach the log. Written only when it is not empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) mask: Vec<String>,
    /// The cap of the log of the attempt in bytes, as it was given: the bounds are applied
    /// where the log is created. Absent: `DEFAULT_LOG_CAP`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) log_cap: Option<u64>,
}

impl fmt::Debug for Document {
    /// Shows the names of the variables and the number of values to mask: never a value of
    /// the environment, never a value to mask, and not the command.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Document")
            .field("run_id", &self.run_id)
            .field("step", &self.step)
            .field("attempt", &self.attempt)
            .field("workdir", &self.workdir)
            .field("result_file", &self.result_file)
            .field("env_names", &self.env.keys().collect::<Vec<_>>())
            .field("timeout", &self.timeout)
            .field("grace", &self.grace)
            .field("log_file", &self.log_file)
            .field("mask_values", &self.mask.len())
            .field("log_cap", &self.log_cap)
            .finish_non_exhaustive()
    }
}

/// The grace of a document that names none.
fn default_grace() -> Duration {
    DEFAULT_GRACE
}

/// One attempt of one command of a run, as the wrapper needs it.
///
/// Its `Debug` text shows the names of the environment variables and the number of values to
/// mask, and never a value.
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
                timeout: None,
                grace: DEFAULT_GRACE,
                log_file: None,
                mask: Vec::new(),
                log_cap: None,
            },
        }
    }

    /// The whole environment of the command.
    pub fn env(mut self, env: BTreeMap<String, String>) -> StepStart {
        self.document.env = env;
        self
    }

    /// The timeout of the step, counted from the moment the wrapper starts the command.
    /// Without this call the wrapper enforces no timeout.
    pub fn timeout(mut self, timeout: Duration) -> StepStart {
        self.document.timeout = Some(timeout);
        self
    }

    /// How long the wrapper waits after the termination signal before it kills the process
    /// group. Without this call it is `pero_contracts::workflow::DEFAULT_GRACE`, 60 seconds.
    pub fn grace(mut self, grace: Duration) -> StepStart {
        self.document.grace = grace;
        self
    }

    /// The log file of the attempt: an absolute path whose folder exists. The wrapper
    /// creates the file and writes the output of the command to it. Without this call the
    /// output of the command goes to `/dev/null`.
    pub fn log_file(mut self, log_file: impl Into<String>) -> StepStart {
        self.document.log_file = Some(log_file.into());
        self
    }

    /// The values that must not reach the log: every place where the output of the command
    /// holds one of them is written as `MASK_TEXT`. An empty value is ignored.
    pub fn mask<I, S>(mut self, values: I) -> StepStart
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.document.mask = values.into_iter().map(Into::into).collect();
        self
    }

    /// The cap of the log of the attempt, in bytes: the log file never has more. Past it
    /// the wrapper keeps the head and the tail of the log and drops the middle. A value
    /// below `MIN_LOG_CAP` or above `MAX_LOG_CAP` is taken as that bound. Without this call
    /// the cap is `DEFAULT_LOG_CAP`. It has no effect without `log_file`.
    pub fn log_cap(mut self, bytes: u64) -> StepStart {
        self.document.log_cap = Some(bytes);
        self
    }
}
