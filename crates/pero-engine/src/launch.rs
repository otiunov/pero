//! The launcher seam: what the engine hands over for one attempt, and who takes it.

use std::collections::BTreeMap;
use std::fmt;
use std::process::ExitStatus;

use pero_contracts::state::{ProcessRef, StepKey};
use pero_contracts::{Duration, RunId};
use pero_wrapper::{
    ProcessRefError, StartError, StartedStep, StepStart, StopError, StopRequest, WaitError,
};

/// One attempt of one command of a run, as the engine hands it to the launcher.
/// `Debug` shows `run_id`, `step`, `attempt`, `workdir`, the names of `env` and the number
/// of values in `mask`. It shows no value of `env`, no value of `mask` and not `command`.
#[non_exhaustive]
#[derive(Clone)]
pub struct StepLaunch {
    /// The run of the attempt.
    pub run_id: RunId,
    /// The command of the run.
    pub step: StepKey,
    /// `Attempt::number`.
    pub attempt: u32,
    /// The text for `sh -c`.
    pub command: String,
    /// The resolved working directory, an absolute path.
    pub workdir: String,
    /// The whole environment of the command, the secrets of the step included.
    pub env: BTreeMap<String, String>,
    /// The timeout of the command. The engine hands over no step without one.
    pub timeout: Option<Duration>,
    /// The wait after the termination signal.
    pub grace: Duration,
    /// Where the wrapper writes the step result: `AttemptFiles::result_file`.
    pub result_file: String,
    /// Where the wrapper writes the log: `AttemptFiles::log_file`.
    pub log_file: String,
    /// The values that the wrapper masks in the log: the secret values of this attempt.
    pub mask: Vec<String>,
}

impl fmt::Debug for StepLaunch {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("StepLaunch")
            .field("run_id", &self.run_id)
            .field("step", &self.step)
            .field("attempt", &self.attempt)
            .field("workdir", &self.workdir)
            .field("env_names", &self.env.keys().collect::<Vec<_>>())
            .field("mask_values", &self.mask.len())
            .finish_non_exhaustive()
    }
}

/// Asks the wrapper of one started attempt to stop its command. The run task that started
/// the attempt calls it at most once, when its run is cancelled.
pub type StopFn = Box<dyn Fn() -> Result<StopRequest, StopError>>;

/// Starts attempts.
pub trait StepLauncher {
    /// What a start gives back.
    type Started: StartedAttempt;

    /// Starts the wrapper for one attempt. Returns when the wrapper process has the attempt.
    async fn start(&self, launch: StepLaunch) -> Result<Self::Started, StartError>;

    /// Whether the wrapper process that a step state names still runs. An error means
    /// "unknown", never "gone".
    fn is_alive(&self, process: &ProcessRef) -> Result<bool, ProcessRefError> {
        pero_wrapper::wrapper_is_alive(process)
    }

    /// Asks the wrapper process that a step state names to stop its command, when that
    /// process still runs. It does not wait for the command to end, and it is never a kill.
    fn request_stop(&self, process: &ProcessRef) -> Result<StopRequest, StopError> {
        pero_wrapper::request_stop(process)
    }
}

/// A started attempt.
pub trait StartedAttempt {
    /// The wrapper process, for `Attempt::process`.
    fn process(&self) -> Option<&ProcessRef>;

    /// A handle that asks the wrapper to stop the command.
    fn stopper(&self) -> StopFn;

    /// Completes when the wrapper process has ended.
    async fn wait(self) -> Result<ExitStatus, WaitError>;
}

impl StepLauncher for pero_wrapper::Launcher {
    type Started = StartedStep;

    async fn start(&self, launch: StepLaunch) -> Result<StartedStep, StartError> {
        let mut step = StepStart::new(
            launch.run_id,
            launch.step,
            launch.attempt,
            launch.command,
            launch.workdir,
            launch.result_file,
        )
        .env(launch.env)
        .grace(launch.grace)
        .log_file(launch.log_file)
        .mask(launch.mask);
        if let Some(timeout) = launch.timeout {
            step = step.timeout(timeout);
        }
        // The method of the launcher itself, not this one: an inherent method comes first.
        pero_wrapper::Launcher::start(self, step).await
    }
}

impl StartedAttempt for StartedStep {
    fn process(&self) -> Option<&ProcessRef> {
        StartedStep::process(self)
    }

    fn stopper(&self) -> StopFn {
        let stopper = StartedStep::stopper(self);
        Box::new(move || stopper.request_stop())
    }

    async fn wait(self) -> Result<ExitStatus, WaitError> {
        StartedStep::wait(self).await
    }
}
