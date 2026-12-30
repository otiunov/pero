//! What a cleanup works on and by which rules, and the variables of the step that carry it.

use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::str::FromStr;

use pero_config::Config;
use pero_contracts::Duration;

use super::error::{SettingsError, StepVarsError};

/// What the name of a variable of a space begins with in the environment of a step.
pub const STEP_VAR_PREFIX: &str = "PERO_VAR_";
/// The key of the variable of the system space that holds the data root.
pub const DATA_ROOT_VAR: &str = "PRUNE_DATA_ROOT";
/// The key of the variable that holds `keep_logs`.
pub const KEEP_LOGS_VAR: &str = "PRUNE_KEEP_LOGS";
/// The key of the variable that holds `keep_runs`.
pub const KEEP_RUNS_VAR: &str = "PRUNE_KEEP_RUNS";
/// The key of the variable that holds `max_size_mb`.
pub const MAX_SIZE_MB_VAR: &str = "PRUNE_MAX_SIZE_MB";

/// What the name of every variable of the cleanup begins with in the environment of a step.
pub(crate) const RESERVED_PREFIX: &str = "PERO_VAR_PRUNE_";
/// The whole names of the four variables in the environment of a step: the prefix and the
/// key.
pub(crate) const DATA_ROOT_NAME: &str = "PERO_VAR_PRUNE_DATA_ROOT";
pub(crate) const KEEP_LOGS_NAME: &str = "PERO_VAR_PRUNE_KEEP_LOGS";
pub(crate) const KEEP_RUNS_NAME: &str = "PERO_VAR_PRUNE_KEEP_RUNS";
pub(crate) const MAX_SIZE_MB_NAME: &str = "PERO_VAR_PRUNE_MAX_SIZE_MB";

/// The bytes of a mebibyte.
const MEBIBYTE: u64 = 1_048_576;

/// What a cleanup works on and by which rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PruneSettings {
    /// The data root, as the configuration or the variable gives it.
    pub data_root: String,
    /// How long the step logs of a finished run are kept; `None` is no rule.
    pub keep_logs: Option<Duration>,
    /// How long the folder of a finished run is kept; `None` is no rule.
    pub keep_runs: Option<Duration>,
    /// The most that everything below `runs` may take on disk, in bytes; `None` is no rule.
    pub max_size_bytes: Option<u64>,
}

impl PruneSettings {
    /// The settings of a cleanup that a person starts: those of the configuration.
    pub fn from_config(config: &Config) -> PruneSettings {
        PruneSettings {
            data_root: config.data_root().to_owned(),
            keep_logs: config.keep_logs(),
            keep_runs: config.keep_runs(),
            max_size_bytes: config.max_size_bytes(),
        }
    }

    /// The settings of a cleanup that runs as a step, from the variables of the process.
    /// The binary calls it with `std::env::vars_os()`.
    pub fn from_step<I, K, V>(vars: I) -> Result<PruneSettings, StepVarsError>
    where
        I: IntoIterator<Item = (K, V)>,
        K: Into<OsString>,
        V: Into<OsString>,
    {
        // Only the names with the prefix count, byte for byte; of a name that comes more
        // than once, the last pair.
        let mut found: BTreeMap<OsString, OsString> = BTreeMap::new();
        for (name, value) in vars {
            let name: OsString = name.into();
            if name
                .as_encoded_bytes()
                .starts_with(RESERVED_PREFIX.as_bytes())
            {
                found.insert(name, value.into());
            }
        }

        // An unknown name, the least in the order of its bytes.
        let known = [
            DATA_ROOT_NAME,
            KEEP_LOGS_NAME,
            KEEP_RUNS_NAME,
            MAX_SIZE_MB_NAME,
        ];
        if let Some(unknown) = found.keys().find(|name| {
            !known
                .iter()
                .any(|known| name.as_os_str() == OsStr::new(known))
        }) {
            return Err(StepVarsError::Unknown {
                variable: unknown.to_string_lossy().into_owned(),
            });
        }

        let data_root = text(&found, DATA_ROOT_NAME)?.ok_or(StepVarsError::Missing {
            variable: DATA_ROOT_NAME,
        })?;
        let keep_logs = time_rule(&found, KEEP_LOGS_NAME)?;
        let keep_runs = time_rule(&found, KEEP_RUNS_NAME)?;
        let max_size_bytes = match text(&found, MAX_SIZE_MB_NAME)? {
            Some(value) => Some(size_rule(value)?),
            None => None,
        };
        Ok(PruneSettings {
            data_root: data_root.to_owned(),
            keep_logs,
            keep_runs,
            max_size_bytes,
        })
    }
}

/// The value of a variable: `None` when it is not set, and a fault when it is not UTF-8 or
/// empty.
fn text<'a>(
    found: &'a BTreeMap<OsString, OsString>,
    variable: &'static str,
) -> Result<Option<&'a str>, StepVarsError> {
    let Some(value) = found.get(OsStr::new(variable)) else {
        return Ok(None);
    };
    let value = value.to_str().ok_or(StepVarsError::NotUtf8 { variable })?;
    if value.is_empty() {
        return Err(StepVarsError::Empty { variable });
    }
    Ok(Some(value))
}

/// A time rule of a variable: a duration that is not zero.
fn time_rule(
    found: &BTreeMap<OsString, OsString>,
    variable: &'static str,
) -> Result<Option<Duration>, StepVarsError> {
    let Some(value) = text(found, variable)? else {
        return Ok(None);
    };
    let length = Duration::from_str(value)
        .map_err(|source| StepVarsError::NotADuration { variable, source })?;
    if length.is_zero() {
        return Err(StepVarsError::ZeroDuration {
            variable,
            value: value.to_owned(),
        });
    }
    Ok(Some(length))
}

/// The size rule of its variable, in bytes: digits alone, with a value from 1 to
/// 4 294 967 295 mebibytes; leading zeros are allowed.
fn size_rule(value: &str) -> Result<u64, StepVarsError> {
    let refused = || StepVarsError::NotASize {
        variable: MAX_SIZE_MB_NAME,
        value: value.to_owned(),
    };
    if !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(refused());
    }
    let digits = value.trim_start_matches('0');
    // More than ten digits is above every `u32`, and too long a text does not fit a number.
    if digits.is_empty() || digits.len() > 10 {
        return Err(refused());
    }
    let mebibytes: u32 = digits.parse().map_err(|_| refused())?;
    Ok(u64::from(mebibytes) * MEBIBYTE)
}

/// The variables that the daemon gives the system space for `pero prune --step`: the key
/// of each, without `PERO_VAR_`, and its value. A rule that is not set has no pair.
pub fn step_vars(config: &Config) -> Vec<(&'static str, String)> {
    let mut vars = vec![(DATA_ROOT_VAR, config.data_root().to_owned())];
    if let Some(length) = config.keep_logs() {
        vars.push((KEEP_LOGS_VAR, length.to_string()));
    }
    if let Some(length) = config.keep_runs() {
        vars.push((KEEP_RUNS_VAR, length.to_string()));
    }
    if let Some(mebibytes) = config.max_size_mb() {
        vars.push((MAX_SIZE_MB_VAR, mebibytes.to_string()));
    }
    vars
}

/// Refuses settings in which a rule is zero: the first of `keep_logs`, `keep_runs` and
/// `max_size_bytes`.
pub(crate) fn check_rules(settings: &PruneSettings) -> Result<(), SettingsError> {
    if settings.keep_logs.is_some_and(Duration::is_zero) {
        return Err(SettingsError::ZeroRule { rule: "keep_logs" });
    }
    if settings.keep_runs.is_some_and(Duration::is_zero) {
        return Err(SettingsError::ZeroRule { rule: "keep_runs" });
    }
    if settings.max_size_bytes == Some(0) {
        return Err(SettingsError::ZeroRule {
            rule: "max_size_bytes",
        });
    }
    Ok(())
}
