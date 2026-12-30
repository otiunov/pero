//! The command `pero prune`.

mod cleanup;
mod daemon_log;
mod error;
mod report;
mod root;
mod settings;
#[cfg(test)]
mod tests;

use pero_contracts::Timestamp;
use pero_platform::Platform;
use pero_state::FileStore;

pub use daemon_log::{
    DAEMON_LOG_FILE, DAEMON_LOG_KEEP_BYTES, DAEMON_LOG_MAX_BYTES, DaemonLogLimits, daemon_log_path,
};
pub use error::{
    CleanupError, DaemonLogError, FailureError, RootError, SettingsError, StepVarsError, StopError,
};
pub use report::{
    ByAge, BySize, DaemonLog, KeptCounts, KeptRun, PruneReport, REPORT_NOTES_MAX, Swept,
};
pub use settings::{
    DATA_ROOT_VAR, KEEP_LOGS_VAR, KEEP_RUNS_VAR, MAX_SIZE_MB_VAR, PruneSettings, STEP_VAR_PREFIX,
    step_vars,
};

/// Removes what the retention rules no longer keep.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::Args)]
pub struct PruneArgs {
    /// Take the data root and the retention rules from the variables of the step, as the
    /// built-in cleanup workflow does, and not from the configuration.
    #[arg(long)]
    pub step: bool,
}

/// What the binary knows and the command must not read itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PruneContext {
    /// The time of the cleanup, read once from the clock.
    pub now: Timestamp,
    /// The system the process runs on: `Platform::current()`.
    pub platform: Platform,
    /// The effective user of the process: `pero_platform::current_uid()`. It must be that
    /// user; only a test gives another value, to be refused.
    pub user: u32,
    /// The home folder of the caller, when the environment names one: the value of `HOME`.
    /// `None`, an empty text and a text that does not begin with `/` are no home folder.
    pub home: Option<String>,
    /// The bounds of the log of the daemon.
    pub daemon_log: DaemonLogLimits,
}

/// The command `pero prune`: removes what the retention rules no longer keep, trims the
/// log of the daemon on macOS, and writes its report to `out`.
///
/// Nothing is looked at below the data root, and nothing is written to `out`, before the
/// rules of the settings and every check of the data root have passed. The store that
/// removes is built here, over the text that the checks passed, and over nothing else.
///
/// `Ok` is returned exactly when the cleanup reached its end, nothing failed, and the size
/// rule is met or not set: the exit code 0. Every error is the exit code 1.
pub async fn prune(
    settings: &PruneSettings,
    context: &PruneContext,
    out: &mut dyn std::io::Write,
) -> Result<PruneReport, CleanupError> {
    settings::check_rules(settings)?;
    root::check(
        &settings.data_root,
        context.home.as_deref(),
        context.user,
        &root::SystemLooks,
    )?;
    let store =
        FileStore::new(settings.data_root.as_str()).map_err(|_| RootError::NotAbsolute {
            path: settings.data_root.clone(),
        })?;
    cleanup::cleanup(&store, settings, context, out).await
}
