//! The errors of `pero prune`.

use pero_contracts::api::RunRef;
use pero_state::{ListRunsError, PruneError, StorageError};

use super::report::{PruneReport, address};

/// Why the variables of a step do not give the settings of a cleanup.
///
/// `variable` is the whole name in the environment, for example `PERO_VAR_PRUNE_KEEP_LOGS`;
/// in `Unknown` it is the name as it was found, with bytes that are not UTF-8 written as
/// U+FFFD.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum StepVarsError {
    /// The variable that holds the data root is not set.
    #[error(
        "the step variable {variable} is not set: pero prune --step runs only as a step of the built-in cleanup workflow"
    )]
    Missing {
        /// The whole name of the variable.
        variable: &'static str,
    },
    /// A name has the prefix of the variables of the cleanup and is none of them.
    #[error("the step variable {variable:?} is none of the variables of pero prune")]
    Unknown {
        /// The name as it was found.
        variable: String,
    },
    /// The value of a variable is not valid UTF-8.
    #[error("the value of the step variable {variable} is not valid UTF-8")]
    NotUtf8 {
        /// The whole name of the variable.
        variable: &'static str,
    },
    /// A variable is set and has no value.
    #[error(
        "the step variable {variable} is set and empty: a rule that is not set has no variable"
    )]
    Empty {
        /// The whole name of the variable.
        variable: &'static str,
    },
    /// The value of a time rule is not a duration.
    #[error("the value of the step variable {variable} is not a duration")]
    NotADuration {
        /// The whole name of the variable.
        variable: &'static str,
        /// Why the text is no duration.
        #[source]
        source: pero_contracts::DurationError,
    },
    /// The value of a time rule is a duration of zero.
    #[error(
        "the value {value:?} of the step variable {variable} is a duration of zero: a rule that is not set has no variable"
    )]
    ZeroDuration {
        /// The whole name of the variable.
        variable: &'static str,
        /// The value as it was found.
        value: String,
    },
    /// The value of the size rule is not a number of mebibytes.
    #[error(
        "the value {value:?} of the step variable {variable} is not a whole number from 1 to 4294967295"
    )]
    NotASize {
        /// The whole name of the variable.
        variable: &'static str,
        /// The value as it was found.
        value: String,
    },
}

/// Why `pero prune` did not end with success.
#[derive(Debug, thiserror::Error)]
pub enum CleanupError {
    /// A rule of the settings is zero. Nothing was touched.
    #[error(transparent)]
    Settings(#[from] SettingsError),
    /// The data root is refused. Nothing was touched.
    #[error(transparent)]
    Root(#[from] RootError),
    /// The cleanup could not go on. `report` holds what it had done.
    #[error("the cleanup stopped before its end")]
    Stopped {
        /// Why it could not go on.
        #[source]
        source: StopError,
        /// What the cleanup had done until then.
        report: Box<PruneReport>,
    },
    /// The cleanup reached its end, and something failed or the size rule is not met.
    #[error("the cleanup is not complete: {}", shortfall(.report))]
    Incomplete {
        /// What the cleanup did.
        report: Box<PruneReport>,
    },
}

/// What a cleanup that reached its end is short of: the failures it went past, the size rule
/// that is not met, or both.
pub(crate) fn shortfall(report: &PruneReport) -> String {
    let mut parts = Vec::new();
    if report.failed > 0 {
        parts.push(format!("{} of its steps failed", report.failed));
    }
    match report.by_size {
        Some(pass) if !pass.met && pass.yielded => {
            parts.push("the size rule was left to another cleanup".to_owned());
        }
        Some(pass) if !pass.met => parts.push("the size rule is not met".to_owned()),
        _ => {}
    }
    parts.join(", and ")
}

/// Why the settings of a cleanup are refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum SettingsError {
    /// A rule is zero. `rule` is `keep_logs`, `keep_runs` or `max_size_bytes`.
    #[error("the retention rule {rule} is zero: a rule that is not set is left out")]
    ZeroRule {
        /// The name of the rule.
        rule: &'static str,
    },
}

/// Why a path is not the data root of a cleanup. `path` is the text of the settings; in
/// `Inspect` it is the path that could not be looked at, which is that text, `/`, the home
/// folder, a folder above it or a path below the data root.
#[derive(Debug, thiserror::Error)]
pub enum RootError {
    /// The text is empty.
    #[error("the data root is empty")]
    Empty,
    /// The text holds a control character.
    #[error("the data root {path:?} holds a control character")]
    ControlCharacter {
        /// The text of the settings.
        path: String,
    },
    /// The text does not begin with `/`.
    #[error("the data root {path:?} is not an absolute path")]
    NotAbsolute {
        /// The text of the settings.
        path: String,
    },
    /// The text has a `..` among its parts.
    #[error("the data root {path:?} holds the path component \"..\"")]
    ParentComponent {
        /// The text of the settings.
        path: String,
    },
    /// The data root is the root of the file system, by its text or by what it is.
    #[error("the data root {path:?} is the root of the file system")]
    FileSystemRoot {
        /// The text of the settings.
        path: String,
    },
    /// The data root is the home folder, a folder above it, or a folder below which the home
    /// folder lies under its own names. `home` is the text of the context.
    #[error("the data root {path:?} is the home folder {home:?} or a folder above it")]
    HomeFolder {
        /// The text of the settings.
        path: String,
        /// The home folder, as the context names it.
        home: String,
    },
    /// Nothing is at the path.
    #[error("the data root {path} does not exist")]
    Missing {
        /// The text of the settings.
        path: String,
    },
    /// Something that is no folder is at the path.
    #[error("the data root {path} is not a folder")]
    NotAFolder {
        /// The text of the settings.
        path: String,
    },
    /// The system refused a look that the checks need.
    #[error("cannot look at {path}, which the checks of the data root need")]
    Inspect {
        /// The path that could not be looked at.
        path: String,
        /// The answer of the system.
        #[source]
        source: std::io::Error,
    },
    /// The data root belongs to another user than the one the cleanup runs as.
    #[error(
        "the data root {path} belongs to the user {owner}, and the cleanup runs as the user {user}: run it as the user of the daemon"
    )]
    NotOwner {
        /// The text of the settings.
        path: String,
        /// The user id of the owner of the data root.
        owner: u32,
        /// The user of the context.
        user: u32,
    },
}

/// Why the cleanup could not go on.
#[derive(Debug, thiserror::Error)]
pub enum StopError {
    /// The store gave no page of the run folders.
    #[error(transparent)]
    List(#[from] ListRunsError),
    /// The store could not sweep or measure, or refused the user or lost its thread.
    #[error(transparent)]
    Store(#[from] PruneError),
    /// A line of the report could not be written.
    #[error("cannot write the report")]
    Output(#[source] std::io::Error),
}

/// One thing that failed and that the cleanup went past. In the messages, `<run>` is the
/// space, the workflow and the run id, joined by `/`.
#[derive(Debug, thiserror::Error)]
pub enum FailureError {
    /// A run could not be examined.
    #[error("cannot examine the run {}", address(.run))]
    Standing {
        /// The run.
        run: RunRef,
        /// The answer of the store.
        #[source]
        source: StorageError,
    },
    /// A run folder could not be removed.
    #[error("cannot remove the run {}", address(.run))]
    Run {
        /// The run.
        run: RunRef,
        /// The answer of the store.
        #[source]
        source: PruneError,
    },
    /// The logs of a run could not be removed.
    #[error("cannot remove the logs of the run {}", address(.run))]
    Logs {
        /// The run.
        run: RunRef,
        /// The answer of the store.
        #[source]
        source: PruneError,
    },
    /// The sweep went past `failed` entries; `source` is the first of its failures.
    #[error("the sweep went past {failed} entries that it could not remove")]
    Sweep {
        /// How many entries the sweep went past.
        failed: u32,
        /// The first of its failures.
        #[source]
        source: PruneError,
    },
    /// The log of the daemon was not trimmed.
    #[error(transparent)]
    DaemonLog(#[from] DaemonLogError),
}

/// Why the log of the daemon was not trimmed. `path` is the path of the file.
#[derive(Debug, thiserror::Error)]
pub enum DaemonLogError {
    /// Something that is no regular file is at the path, a link included.
    #[error("the log of the daemon {path} is not a regular file")]
    NotAFile {
        /// The path of the file.
        path: String,
    },
    /// The file has more than one name.
    #[error("the log of the daemon {path} has {names} names")]
    SeveralNames {
        /// The path of the file.
        path: String,
        /// How many names the file has.
        names: u64,
    },
    /// The file belongs to another user than the one the cleanup runs as.
    #[error(
        "the log of the daemon {path} belongs to the user {owner}, and the cleanup runs as the user {user}"
    )]
    NotOwner {
        /// The path of the file.
        path: String,
        /// The user id of the owner of the file.
        owner: u32,
        /// The user of the context.
        user: u32,
    },
    /// The file is not what the look saw, or it became shorter under the trim.
    #[error("the log of the daemon {path} changed while it was trimmed")]
    Changed {
        /// The path of the file.
        path: String,
    },
    /// The system refused the look, the open, a read, a write or the cut.
    #[error("cannot trim the log of the daemon {path}")]
    Io {
        /// The path of the file.
        path: String,
        /// The answer of the system.
        #[source]
        source: std::io::Error,
    },
}
