//! The two loads: every setting for the daemon, and the socket with the log level for a
//! client command.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use pero_contracts::Duration;
use pero_contracts::workflow::{Hook, PoolName, VarName};
use toml::Spanned;

use crate::access::{self, AccessSubject};
use crate::environment::Environment;
use crate::error::{ConfigError, PathOrigin, ValueError, ValueOrigin};
use crate::file::{self, FileSettings};
use crate::level::LogLevel;
use crate::settings::{
    APPS_ROOT, CONFIG_ENV, DATA_ROOT, DEFAULT_LOG_LEVEL, DEFAULT_MAX_STEPS, DEFAULT_PATH,
    DEFAULT_SCHEDULES_ON, DEFAULT_TIMEZONE, HOME_ENV, HOME_FOLDER, KEEP_LOGS, KEEP_RUNS, LOG_LEVEL,
    MAX_SIZE_MB, MAX_STEPS, PATH, SCHEDULES_ON, SETTINGS, SOCKET, SPACES_ROOT, SettingInfo,
    TIMEZONE,
};
use crate::tables::{self, Source, Tables};
use crate::value;

/// The name of the socket file in the data root, for the default of the setting `socket`.
const SOCKET_FILE: &str = "pero.sock";
/// The bytes of one mebibyte.
const MEBIBYTE: u64 = 1_048_576;

/// The settings of the daemon, every one with its value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    file: Option<String>,
    spaces_root: String,
    apps_root: String,
    data_root: String,
    socket: String,
    path: String,
    max_steps: u32,
    keep_logs: Option<Duration>,
    keep_runs: Option<Duration>,
    max_size_mb: Option<u32>,
    log_level: LogLevel,
    timezone: String,
    schedules_on: bool,
    vars: BTreeMap<VarName, String>,
    pools: BTreeMap<PoolName, u32>,
    notify_failed: Vec<Hook>,
    notify_recovered: Vec<Hook>,
    administrators: BTreeSet<AccessSubject>,
}

impl Config {
    /// Reads the settings. `option` is the value of the option `--config`, when it was given.
    ///
    /// For every setting the variable in `env` wins, then the main file, then the built-in
    /// default. Every value that is present is checked, also one that is overridden. The
    /// data root may not overlap the spaces root or the apps root, and the socket may not
    /// lie in one of these two, be a root or hold one.
    pub fn load(option: Option<&Path>, env: &Environment) -> Result<Config, ConfigError> {
        let (file, values) = gather(option, env)?;
        let home = home(env);
        let root = |value: Option<String>, setting: SettingInfo, folder: &str| match (value, home) {
            (Some(value), _) => Ok(value),
            (None, Some(home)) => Ok(default_root(home, folder)),
            (None, None) => Err(no_home(setting)),
        };
        let spaces_root = root(values.spaces_root, SPACES_ROOT, "spaces")?;
        let apps_root = root(values.apps_root, APPS_ROOT, "apps")?;
        let data_root = root(values.data_root, DATA_ROOT, "data")?;
        let socket = values.socket.unwrap_or_else(|| default_socket(&data_root));

        for (setting, path) in [(SPACES_ROOT, &spaces_root), (APPS_ROOT, &apps_root)] {
            if overlap(&data_root, path) {
                return Err(ConfigError::Overlap {
                    data_root,
                    setting: setting.name,
                    path: path.clone(),
                });
            }
        }
        let refused = if overlap(&socket, &spaces_root) {
            Some((SPACES_ROOT, &spaces_root))
        } else if overlap(&socket, &apps_root) {
            Some((APPS_ROOT, &apps_root))
        } else if holds(&socket, &data_root) {
            Some((DATA_ROOT, &data_root))
        } else {
            None
        };
        if let Some((setting, path)) = refused {
            return Err(ConfigError::SocketOverlap {
                socket,
                setting: setting.name,
                path: path.clone(),
            });
        }

        Ok(Config {
            file,
            spaces_root,
            apps_root,
            data_root,
            socket,
            path: values.path.unwrap_or_else(|| DEFAULT_PATH.to_owned()),
            max_steps: values.max_steps.unwrap_or(DEFAULT_MAX_STEPS),
            keep_logs: values.keep_logs,
            keep_runs: values.keep_runs,
            max_size_mb: values.max_size_mb,
            log_level: values.log_level.unwrap_or(DEFAULT_LOG_LEVEL),
            timezone: values
                .timezone
                .unwrap_or_else(|| DEFAULT_TIMEZONE.to_owned()),
            schedules_on: values.schedules_on.unwrap_or(DEFAULT_SCHEDULES_ON),
            vars: values.tables.vars,
            pools: values.tables.pools,
            notify_failed: values.tables.failed.unwrap_or_default(),
            notify_recovered: values.tables.recovered.unwrap_or_default(),
            administrators: values.administrators,
        })
    }

    /// The path of the main file that was read, as it was given; `None` when none was named.
    pub fn file(&self) -> Option<&str> {
        self.file.as_deref()
    }

    /// The setting `spaces_root`: the root that holds the spaces.
    pub fn spaces_root(&self) -> &str {
        &self.spaces_root
    }

    /// The setting `apps_root`: the root that holds the applications that steps run.
    pub fn apps_root(&self) -> &str {
        &self.apps_root
    }

    /// The setting `data_root`: the one root that the daemon writes into.
    pub fn data_root(&self) -> &str {
        &self.data_root
    }

    /// The setting `socket`: the path of the Unix socket that the daemon listens on.
    pub fn socket(&self) -> &str {
        &self.socket
    }

    /// The setting `path`: the `PATH` that a step gets.
    pub fn path(&self) -> &str {
        &self.path
    }

    /// The setting `max_steps`: the most steps that run at the same time, over all spaces.
    pub fn max_steps(&self) -> u32 {
        self.max_steps
    }

    /// The setting `keep_logs`: how long the step logs of a finished run are kept. `None`
    /// is no rule: nothing is deleted.
    pub fn keep_logs(&self) -> Option<Duration> {
        self.keep_logs
    }

    /// The setting `keep_runs`: how long the folder of a finished run is kept. `None` is no
    /// rule: nothing is deleted.
    pub fn keep_runs(&self) -> Option<Duration> {
        self.keep_runs
    }

    /// The setting `max_size_mb`: the most disk space that the kept runs may take, in
    /// mebibytes. `None` is no rule: nothing is deleted.
    pub fn max_size_mb(&self) -> Option<u32> {
        self.max_size_mb
    }

    /// `max_size_mb` in bytes: the number times 1 048 576.
    pub fn max_size_bytes(&self) -> Option<u64> {
        self.max_size_mb.map(|size| u64::from(size) * MEBIBYTE)
    }

    /// The setting `log_level`: the least severe level of the daemon's own log that is
    /// written.
    pub fn log_level(&self) -> LogLevel {
        self.log_level
    }

    /// The setting `timezone`, as it was written. Whether the zone exists is asked by
    /// `Spaces::load`.
    pub fn timezone(&self) -> &str {
        &self.timezone
    }

    /// The setting `schedules_on`: whether schedules are on by default, in a space that does
    /// not say.
    pub fn schedules_on(&self) -> bool {
        self.schedules_on
    }

    /// The setting `vars`: the variables that every space has.
    pub fn vars(&self) -> &BTreeMap<VarName, String> {
        &self.vars
    }

    /// The setting `pools`: the pools of the daemon, each with its limit.
    pub fn pools(&self) -> &BTreeMap<PoolName, u32> {
        &self.pools
    }

    /// The commands of `notify.failed` of the main file, in the order of the file.
    pub fn notify_failed(&self) -> &[Hook] {
        &self.notify_failed
    }

    /// The commands of `notify.recovered` of the main file, in the order of the file.
    pub fn notify_recovered(&self) -> &[Hook] {
        &self.notify_recovered
    }

    /// The setting `administrators`: the subjects that the main file names as
    /// administrators of the daemon. Empty without the key.
    pub fn administrators(&self) -> &BTreeSet<AccessSubject> {
        &self.administrators
    }
}

/// What a client command needs of the settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientConfig {
    file: Option<String>,
    socket: String,
    log_level: LogLevel,
}

impl ClientConfig {
    /// Reads the settings of a client command, from the same sources as `Config::load`.
    ///
    /// The main file and every variable are checked as `Config::load` checks them, also for
    /// the settings that a client does not use, the administrators among them. The roots are not compared, and only the
    /// socket may need the home folder for its default.
    pub fn load(option: Option<&Path>, env: &Environment) -> Result<ClientConfig, ConfigError> {
        let (file, values) = gather(option, env)?;
        let socket = match (values.socket, values.data_root) {
            (Some(socket), _) => socket,
            (None, Some(data_root)) => default_socket(&data_root),
            (None, None) => match home(env) {
                Some(home) => default_socket(&default_root(home, "data")),
                None => return Err(no_home(SOCKET)),
            },
        };
        Ok(ClientConfig {
            file,
            socket,
            log_level: values.log_level.unwrap_or(DEFAULT_LOG_LEVEL),
        })
    }

    /// The path of the main file that was read, as it was given; `None` when none was named.
    pub fn file(&self) -> Option<&str> {
        self.file.as_deref()
    }

    /// The setting `socket`: the path of the Unix socket that the client connects to.
    pub fn socket(&self) -> &str {
        &self.socket
    }

    /// The setting `log_level`, for the logger of the client process.
    pub fn log_level(&self) -> LogLevel {
        self.log_level
    }
}

/// The checked values of the settings from one source, or from both; `None` where the
/// source does not set the setting.
#[derive(Debug, Default)]
struct Values {
    spaces_root: Option<String>,
    apps_root: Option<String>,
    data_root: Option<String>,
    socket: Option<String>,
    path: Option<String>,
    max_steps: Option<u32>,
    keep_logs: Option<Duration>,
    keep_runs: Option<Duration>,
    max_size_mb: Option<u32>,
    log_level: Option<LogLevel>,
    timezone: Option<String>,
    schedules_on: Option<bool>,
    /// The three tables. They have no variable, so only the main file gives them.
    tables: Tables,
    /// The administrators. They have no variable either.
    administrators: BTreeSet<AccessSubject>,
}

impl Values {
    /// The values of `self`, which are those of the variables, and, where it has none, those
    /// of `below`, which are those of the main file. The tables and the administrators are
    /// those of `below`.
    fn over(self, below: Values) -> Values {
        Values {
            spaces_root: self.spaces_root.or(below.spaces_root),
            apps_root: self.apps_root.or(below.apps_root),
            data_root: self.data_root.or(below.data_root),
            socket: self.socket.or(below.socket),
            path: self.path.or(below.path),
            max_steps: self.max_steps.or(below.max_steps),
            keep_logs: self.keep_logs.or(below.keep_logs),
            keep_runs: self.keep_runs.or(below.keep_runs),
            max_size_mb: self.max_size_mb.or(below.max_size_mb),
            log_level: self.log_level.or(below.log_level),
            timezone: self.timezone.or(below.timezone),
            schedules_on: self.schedules_on.or(below.schedules_on),
            tables: below.tables,
            administrators: below.administrators,
        }
    }
}

/// What both loads share: the path of the main file, the file, its values, the unknown
/// variables and the values of the variables, in that order. Returns the path of the main
/// file as it was given and, for every setting, the value of its variable or else of the
/// main file.
fn gather(
    option: Option<&Path>,
    env: &Environment,
) -> Result<(Option<String>, Values), ConfigError> {
    let file = file_path(option, env)?;
    let from_file = match &file {
        Some(file) => {
            let text = file::read(file)?;
            let settings: FileSettings = file::parse(file, &text)?;
            file_values(file, &text, &settings)?
        }
        None => Values::default(),
    };
    unknown_variable(env)?;
    let from_env = env_values(env)?;
    Ok((file, from_env.over(from_file)))
}

/// The path of the main file: the option, or else the variable `PERO_CONFIG`.
fn file_path(option: Option<&Path>, env: &Environment) -> Result<Option<String>, ConfigError> {
    let (path, given_by) = match option {
        Some(path) => (path.as_os_str(), PathOrigin::Option),
        None => match env.get(CONFIG_ENV) {
            Some(path) => (path, PathOrigin::Variable),
            None => return Ok(None),
        },
    };
    match path.to_str() {
        Some(path) => Ok(Some(path.to_owned())),
        None => Err(ConfigError::FilePathNotUtf8 {
            given_by,
            path: path.to_string_lossy().into_owned(),
        }),
    }
}

/// The values of the main file, checked in table order, with the administrators last.
fn file_values(file: &str, text: &str, settings: &FileSettings) -> Result<Values, ConfigError> {
    let path = |setting, value: &Option<Spanned<String>>| {
        file_value(file, text, setting, value, |value| {
            value::check_path(value).map(|()| value.clone())
        })
    };
    let count = |setting, value: &Option<Spanned<i64>>| {
        file_value(file, text, setting, value, |value| {
            value::count_from_integer(*value)
        })
    };
    let time = |setting, value: &Option<Spanned<String>>| {
        file_value(file, text, setting, value, |value| value::time(value))
    };
    Ok(Values {
        spaces_root: path(SPACES_ROOT, &settings.spaces_root)?,
        apps_root: path(APPS_ROOT, &settings.apps_root)?,
        data_root: path(DATA_ROOT, &settings.data_root)?,
        socket: path(SOCKET, &settings.socket)?,
        path: file_value(file, text, PATH, &settings.path, |value| {
            value::check_text(value).map(|()| value.clone())
        })?,
        max_steps: count(MAX_STEPS, &settings.max_steps)?,
        keep_logs: time(KEEP_LOGS, &settings.keep_logs)?,
        keep_runs: time(KEEP_RUNS, &settings.keep_runs)?,
        max_size_mb: count(MAX_SIZE_MB, &settings.max_size_mb)?,
        log_level: file_value(file, text, LOG_LEVEL, &settings.log_level, |value| {
            value::level(value)
        })?,
        timezone: file_value(file, text, TIMEZONE, &settings.timezone, |value| {
            value::check_text(value).map(|()| value.clone())
        })?,
        // A switch of the main file is a TOML boolean: it has no fault that is found here.
        schedules_on: settings.schedules_on,
        tables: tables::tables(
            Source { file, text },
            settings.vars.as_ref(),
            settings.pools.as_ref(),
            settings.notify.as_ref(),
        )?,
        administrators: access::administrators(
            Source { file, text },
            settings.administrators.as_ref(),
        )?,
    })
}

/// One value of the main file, checked by the rule of its kind.
fn file_value<V, T>(
    file: &str,
    text: &str,
    setting: SettingInfo,
    value: &Option<Spanned<V>>,
    check: impl Fn(&V) -> Result<T, ValueError>,
) -> Result<Option<T>, ConfigError> {
    Source { file, text }.optional(setting.name, value, check)
}

/// Refuses a variable that is set, starts with `PERO_DAEMON_` and is the variable of no
/// setting. Of several, the first in the byte order of the names is reported.
fn unknown_variable(env: &Environment) -> Result<(), ConfigError> {
    let unknown = env
        .overrides()
        .filter(|name| !SETTINGS.iter().any(|setting| *name == setting.variable))
        .min_by(|a, b| a.as_encoded_bytes().cmp(b.as_encoded_bytes()));
    match unknown {
        Some(name) => Err(ConfigError::UnknownVariable {
            variable: name.to_string_lossy().into_owned(),
        }),
        None => Ok(()),
    }
}

/// The values of the variables, checked in table order.
fn env_values(env: &Environment) -> Result<Values, ConfigError> {
    let path = |setting| {
        env_value(env, setting, |value| {
            value::check_path(value).map(|()| value.to_owned())
        })
    };
    Ok(Values {
        spaces_root: path(SPACES_ROOT)?,
        apps_root: path(APPS_ROOT)?,
        data_root: path(DATA_ROOT)?,
        socket: path(SOCKET)?,
        path: env_value(env, PATH, |value| {
            value::check_text(value).map(|()| value.to_owned())
        })?,
        max_steps: env_value(env, MAX_STEPS, value::count_from_text)?,
        keep_logs: env_value(env, KEEP_LOGS, value::time)?,
        keep_runs: env_value(env, KEEP_RUNS, value::time)?,
        max_size_mb: env_value(env, MAX_SIZE_MB, value::count_from_text)?,
        log_level: env_value(env, LOG_LEVEL, value::level)?,
        timezone: env_value(env, TIMEZONE, |value| {
            value::check_text(value).map(|()| value.to_owned())
        })?,
        schedules_on: env_value(env, SCHEDULES_ON, value::switch)?,
        tables: Tables::default(),
        administrators: BTreeSet::new(),
    })
}

/// The value of the variable of one setting, checked by the rule of its kind.
fn env_value<T>(
    env: &Environment,
    setting: SettingInfo,
    check: impl Fn(&str) -> Result<T, ValueError>,
) -> Result<Option<T>, ConfigError> {
    let Some(value) = env.get(setting.variable) else {
        return Ok(None);
    };
    value
        .to_str()
        .ok_or(ValueError::NotUtf8)
        .and_then(check)
        .map(Some)
        .map_err(|source| ConfigError::Value {
            setting: setting.name,
            origin: ValueOrigin::Variable {
                variable: setting.variable,
            },
            source,
        })
}

/// The home folder: the value of `HOME` when it is set, is valid UTF-8 and is a path that the
/// rule of a path accepts, without the `/` characters at its end.
fn home(env: &Environment) -> Option<&str> {
    let home = env.get(HOME_ENV)?.to_str()?;
    value::check_path(home).ok()?;
    Some(home.trim_end_matches('/'))
}

/// The default of a root: a folder in the folder `.pero` of the home folder.
fn default_root(home: &str, folder: &str) -> String {
    format!("{home}/{HOME_FOLDER}/{folder}")
}

/// The default of the socket: `pero.sock` in the data root, which is taken without the `/`
/// characters at its end.
fn default_socket(data_root: &str) -> String {
    format!("{}/{SOCKET_FILE}", data_root.trim_end_matches('/'))
}

/// The error of a setting whose default needs a home folder that the environment does not
/// give.
fn no_home(setting: SettingInfo) -> ConfigError {
    ConfigError::NoHome {
        setting: setting.name,
        variable: setting.variable,
    }
}

/// Whether one path is the other or lies inside it: whether the components of one are the
/// first components of the other. A `/` at the end, a repeated `/` and a `.` do not count.
/// Only the texts are compared: nothing is asked of the file system.
pub(crate) fn overlap(a: &str, b: &str) -> bool {
    holds(a, b) || holds(b, a)
}

/// Whether `inner` is `outer` or lies inside it, by the components of the two texts.
fn holds(outer: &str, inner: &str) -> bool {
    Path::new(inner).starts_with(Path::new(outer))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(pairs: &[(&str, &str)]) -> Environment {
        Environment::new(pairs.iter().copied())
    }

    // Test case 58.
    #[test]
    fn the_socket_name_is_joined_to_a_data_root_without_its_last_slashes() {
        assert_eq!(default_socket("/d"), "/d/pero.sock");
        assert_eq!(default_socket("/d/"), "/d/pero.sock");
        assert_eq!(default_socket("/d//"), "/d/pero.sock");
        assert_eq!(default_socket("/"), "/pero.sock");
    }

    // Test case 58.
    #[test]
    fn the_home_folder_loses_its_last_slashes() {
        let data_root = |value: &str| {
            let env = env(&[("HOME", value)]);
            home(&env).map(|home| default_root(home, "data"))
        };
        assert_eq!(data_root("/").as_deref(), Some("/.pero/data"));
        assert_eq!(data_root("//").as_deref(), Some("/.pero/data"));
        assert_eq!(data_root("/h/").as_deref(), Some("/h/.pero/data"));
        assert_eq!(data_root("h"), None);
        assert_eq!(data_root("/h/../x"), None);
        assert_eq!(data_root("/a\nb"), None);
        assert_eq!(home(&Environment::default()), None);
    }

    #[test]
    fn overlap_compares_components_and_not_text_prefixes() {
        assert!(overlap("/srv/pero", "/srv/pero/spaces"));
        assert!(overlap("/srv/pero/spaces", "/srv/pero"));
        assert!(overlap("/srv/pero/", "/srv//pero/."));
        assert!(overlap("/", "/spaces"));
        assert!(!overlap("/srv/pero/data2", "/srv/pero/data"));
        assert!(!overlap("/srv/pero/data", "/srv/pero/dat"));
        assert!(holds("/d", "/d/pero.sock/"));
        assert!(!holds("/d/pero.sock/", "/d"));
    }

    #[test]
    fn a_variable_wins_over_the_main_file_and_the_file_over_the_default() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("pero.toml");
        std::fs::write(
            &file,
            "data_root = \"/f/data\"\nmax_steps = 2\nkeep_logs = \"30d\"\n",
        )
        .unwrap();
        let env = env(&[
            ("HOME", "/home/alice"),
            ("PERO_DAEMON_MAX_STEPS", "4"),
            ("PERO_DAEMON_MAX_SIZE_MB", "1"),
        ]);
        let config = Config::load(Some(&file), &env).unwrap();
        assert_eq!(config.file(), file.to_str());
        assert_eq!(config.spaces_root(), "/home/alice/.pero/spaces");
        assert_eq!(config.data_root(), "/f/data");
        assert_eq!(config.socket(), "/f/data/pero.sock");
        assert_eq!(config.max_steps(), 4);
        assert_eq!(config.keep_logs(), Some(Duration::from_secs(2_592_000)));
        assert_eq!(config.keep_runs(), None);
        assert_eq!(config.max_size_bytes(), Some(1_048_576));
        assert_eq!(config.log_level(), LogLevel::Info);

        let client = ClientConfig::load(Some(&file), &env).unwrap();
        assert_eq!(client.file(), config.file());
        assert_eq!(client.socket(), config.socket());
        assert_eq!(client.log_level(), config.log_level());
    }

    #[test]
    fn a_value_of_the_main_file_is_checked_also_when_a_variable_overrides_it() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("pero.toml");
        std::fs::write(&file, "max_steps = 2\n  socket = \"rel\"\n").unwrap();
        let env = env(&[("HOME", "/home/alice"), ("PERO_DAEMON_SOCKET", "/ok")]);
        match Config::load(Some(&file), &env) {
            Err(ConfigError::Value {
                setting,
                origin: ValueOrigin::File { line, column, .. },
                source,
            }) => {
                assert_eq!(setting, "socket");
                assert_eq!((line, column), (2, 12));
                assert_eq!(
                    source,
                    ValueError::NotAbsolute {
                        value: "rel".to_owned()
                    }
                );
            }
            other => panic!("unexpected result: {other:?}"),
        }
    }

    #[test]
    fn the_socket_is_refused_in_a_root_that_is_only_read_and_accepted_in_the_data_root() {
        let with = |socket: &str| {
            Config::load(
                None,
                &env(&[
                    ("PERO_DAEMON_SPACES_ROOT", "/s"),
                    ("PERO_DAEMON_APPS_ROOT", "/a"),
                    ("PERO_DAEMON_DATA_ROOT", "/d"),
                    ("PERO_DAEMON_SOCKET", socket),
                ]),
            )
        };
        for (socket, setting) in [
            ("/s/pero.sock", "spaces_root"),
            ("/a", "apps_root"),
            ("/d/", "data_root"),
            ("/", "spaces_root"),
        ] {
            match with(socket) {
                Err(ConfigError::SocketOverlap { setting: found, .. }) => {
                    assert_eq!(found, setting, "{socket}");
                }
                other => panic!("unexpected result for {socket}: {other:?}"),
            }
        }
        for socket in ["/d/pero.sock", "/d/run/pero.sock/", "/d2", "/run/pero.sock"] {
            assert_eq!(with(socket).unwrap().socket(), socket);
        }
    }
}
