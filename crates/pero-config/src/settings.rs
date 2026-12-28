//! The table of the daemon-wide settings and the constants of the crate.

use crate::level::LogLevel;

/// The environment variable that names the main configuration file.
pub const CONFIG_ENV: &str = "PERO_CONFIG";
/// The prefix of the environment variables that override settings.
pub const ENV_PREFIX: &str = "PERO_DAEMON_";
/// The environment variable that names the home folder of the user.
pub const HOME_ENV: &str = "HOME";
/// The folder in the home folder that holds the default roots.
pub const HOME_FOLDER: &str = ".pero";
/// The default of the setting `path`.
pub const DEFAULT_PATH: &str = "/usr/local/bin:/usr/bin:/bin";
/// The default of the setting `max_steps`.
pub const DEFAULT_MAX_STEPS: u32 = 8;
/// The default of the setting `log_level`.
pub const DEFAULT_LOG_LEVEL: LogLevel = LogLevel::Info;
/// The most bytes that the main file may have.
pub const MAX_FILE_BYTES: u64 = 1_048_576;

/// One daemon-wide setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettingInfo {
    /// The name of the setting: its key in the main file.
    pub name: &'static str,
    /// The environment variable that overrides it.
    pub variable: &'static str,
}

/// The setting `spaces_root`.
pub(crate) const SPACES_ROOT: SettingInfo = SettingInfo {
    name: "spaces_root",
    variable: "PERO_DAEMON_SPACES_ROOT",
};
/// The setting `apps_root`.
pub(crate) const APPS_ROOT: SettingInfo = SettingInfo {
    name: "apps_root",
    variable: "PERO_DAEMON_APPS_ROOT",
};
/// The setting `data_root`.
pub(crate) const DATA_ROOT: SettingInfo = SettingInfo {
    name: "data_root",
    variable: "PERO_DAEMON_DATA_ROOT",
};
/// The setting `socket`.
pub(crate) const SOCKET: SettingInfo = SettingInfo {
    name: "socket",
    variable: "PERO_DAEMON_SOCKET",
};
/// The setting `path`.
pub(crate) const PATH: SettingInfo = SettingInfo {
    name: "path",
    variable: "PERO_DAEMON_PATH",
};
/// The setting `max_steps`.
pub(crate) const MAX_STEPS: SettingInfo = SettingInfo {
    name: "max_steps",
    variable: "PERO_DAEMON_MAX_STEPS",
};
/// The setting `keep_logs`.
pub(crate) const KEEP_LOGS: SettingInfo = SettingInfo {
    name: "keep_logs",
    variable: "PERO_DAEMON_KEEP_LOGS",
};
/// The setting `keep_runs`.
pub(crate) const KEEP_RUNS: SettingInfo = SettingInfo {
    name: "keep_runs",
    variable: "PERO_DAEMON_KEEP_RUNS",
};
/// The setting `max_size_mb`.
pub(crate) const MAX_SIZE_MB: SettingInfo = SettingInfo {
    name: "max_size_mb",
    variable: "PERO_DAEMON_MAX_SIZE_MB",
};
/// The setting `log_level`.
pub(crate) const LOG_LEVEL: SettingInfo = SettingInfo {
    name: "log_level",
    variable: "PERO_DAEMON_LOG_LEVEL",
};

/// The daemon-wide settings. The first ten rows are the three roots, the socket, the `PATH`
/// of steps, the global limit, the three retention rules and the log level, in the order of
/// the table of the specification. A later task adds its rows after them.
pub const SETTINGS: &[SettingInfo] = &[
    SPACES_ROOT,
    APPS_ROOT,
    DATA_ROOT,
    SOCKET,
    PATH,
    MAX_STEPS,
    KEEP_LOGS,
    KEEP_RUNS,
    MAX_SIZE_MB,
    LOG_LEVEL,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_variable_is_the_prefix_and_the_name_in_upper_case() {
        for row in SETTINGS {
            assert_eq!(
                row.variable,
                format!("{ENV_PREFIX}{}", row.name.to_uppercase())
            );
        }
    }
}
