//! Helpers shared by the test modules of this task: the conventions of `test-cases.md`.

use std::error::Error;
use std::ffi::OsString;
use std::fmt::Debug;
use std::fs;
use std::os::unix::ffi::OsStringExt;
use std::path::{Path, PathBuf};

use pero_config::{
    ClientConfig, Config, ConfigError, Environment, LogLevel, ValueError, ValueOrigin,
};
use pero_contracts::Duration;
use tempfile::TempDir;

/// `HOME` of the test cases.
pub const HOME: (&str, &str) = ("HOME", "/home/alice");

/// `FIVE` of the test cases: the five pairs that a sandbox of 020 sets, in its order.
pub const FIVE: [(&str, &str); 5] = [
    ("PERO_DAEMON_SPACES_ROOT", "/x/spaces"),
    ("PERO_DAEMON_APPS_ROOT", "/x/apps"),
    ("PERO_DAEMON_DATA_ROOT", "/x/data"),
    ("PERO_DAEMON_SOCKET", "/x/pero.sock"),
    ("PERO_DAEMON_PATH", "/usr/bin:/bin"),
];

/// `FULL` of the test cases: the text of section 5.2 of the specification, every line ended
/// by a line feed.
pub const FULL: &str = "\
spaces_root = \"/srv/pero/spaces\"
apps_root = \"/srv/pero/apps\"
data_root = \"/var/lib/pero\"
socket = \"/run/pero/pero.sock\"
path = \"/home/etl/.local/bin:/usr/local/bin:/usr/bin:/bin\"
max_steps = 16
keep_logs = \"30d\"
keep_runs = \"90d\"
max_size_mb = 20480
log_level = \"warn\"
";

/// `env([…])` of the test cases: `Environment::new` with pairs of `&str`.
pub fn env(pairs: &[(&str, &str)]) -> Environment {
    Environment::new(pairs.iter().copied())
}

/// `env([…])` with one more pair, whose name or value need not be a `&str`: a path, or bytes
/// that are not valid UTF-8.
pub fn env_and(
    pairs: &[(&str, &str)],
    name: impl Into<OsString>,
    value: impl Into<OsString>,
) -> Environment {
    let mut all: Vec<(OsString, OsString)> = pairs
        .iter()
        .map(|(name, value)| (OsString::from(name), OsString::from(value)))
        .collect();
    all.push((name.into(), value.into()));
    Environment::new(all)
}

/// The text made of these bytes, which need not be valid UTF-8.
pub fn os(bytes: &[u8]) -> OsString {
    OsString::from_vec(bytes.to_vec())
}

/// `BAD` of the test cases: a `/` and the byte `0xff`.
pub fn bad() -> OsString {
    os(b"/\xff")
}

/// `secs(n)` of the test cases.
pub fn secs(seconds: u64) -> Duration {
    Duration::from_secs(seconds)
}

/// A path as the text that a load is expected to keep. Every path of a test that is given
/// to a load as UTF-8 goes through here.
pub fn text_of(path: &Path) -> &str {
    match path.to_str() {
        Some(text) => text,
        None => panic!("the path {} is not valid UTF-8", path.display()),
    }
}

/// A new temporary folder. It is removed when the value is dropped.
pub fn temp() -> TempDir {
    match tempfile::tempdir() {
        Ok(dir) => dir,
        Err(error) => panic!("cannot create a temporary folder: {error}"),
    }
}

/// Writes a file of a test; panics when that fails.
pub fn write(path: &Path, content: impl AsRef<[u8]>) {
    if let Err(error) = fs::write(path, content) {
        panic!("cannot write {}: {error}", path.display());
    }
}

/// A main file of a test: `pero.toml` in a temporary folder of its own, which lives as long
/// as this value.
pub struct TestFile {
    _dir: TempDir,
    path: PathBuf,
}

impl TestFile {
    /// The path of the file.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The path of the file as a text: what `file()` of a load returns.
    pub fn text(&self) -> &str {
        text_of(&self.path)
    }
}

/// `file(text)` of the test cases: writes `text`, exactly as it is given, to `pero.toml` in a
/// new temporary folder.
pub fn file(text: impl AsRef<[u8]>) -> TestFile {
    let dir = temp();
    let path = dir.path().join("pero.toml");
    write(&path, text);
    TestFile { _dir: dir, path }
}

/// `load(text, pairs)` of the test cases: `Config::load(Some(&file(text)), &env(pairs))`.
pub fn load(text: &str, pairs: &[(&str, &str)]) -> Result<Config, ConfigError> {
    let main_file = file(text);
    Config::load(Some(main_file.path()), &env(pairs))
}

/// As `load`, for the client.
pub fn load_client(text: &str, pairs: &[(&str, &str)]) -> Result<ClientConfig, ConfigError> {
    let main_file = file(text);
    ClientConfig::load(Some(main_file.path()), &env(pairs))
}

/// “The chain” of the specification: the `Display` text of the error followed, for every
/// source in turn, by `: ` and the `Display` text of the source.
pub fn chain(error: &dyn Error) -> String {
    let mut text = error.to_string();
    let mut source = error.source();
    while let Some(cause) = source {
        text.push_str(": ");
        text.push_str(&cause.to_string());
        source = cause.source();
    }
    text
}

/// The parts of a `ConfigError::Value`; any other result fails the test.
pub fn value_error<T: Debug>(
    result: Result<T, ConfigError>,
) -> (&'static str, ValueOrigin, ValueError) {
    match result {
        Err(ConfigError::Value {
            setting,
            origin,
            source,
        }) => (setting, origin, source),
        other => panic!("expected ConfigError::Value, got {other:?}"),
    }
}

/// The parts of a `ConfigError::File`.
#[derive(Debug)]
pub struct FileFault {
    pub file: String,
    pub line: usize,
    pub column: usize,
    pub message: String,
}

/// The parts of a `ConfigError::File`; any other result fails the test.
pub fn file_fault<T: Debug>(result: Result<T, ConfigError>) -> FileFault {
    match result {
        Err(ConfigError::File {
            file,
            line,
            column,
            message,
        }) => FileFault {
            file,
            line,
            column,
            message,
        },
        other => panic!("expected ConfigError::File, got {other:?}"),
    }
}

/// The origin of a value in a main file.
pub fn in_file(file: &str, line: usize, column: usize) -> ValueOrigin {
    ValueOrigin::File {
        file: file.to_owned(),
        line,
        column,
    }
}

/// The origin of a value in the variable of its setting.
pub fn in_variable(variable: &'static str) -> ValueOrigin {
    ValueOrigin::Variable { variable }
}

/// “The column of a value” of the test cases: in a text of the form `<setting> = <value>`
/// the value starts at the column that is the length of the setting plus 4.
pub fn value_column(setting: &str) -> usize {
    setting.len() + 4
}

/// The variable of one of the first ten settings, from the table of section 5.1.
pub fn variable_of(setting: &str) -> &'static str {
    match setting {
        "spaces_root" => "PERO_DAEMON_SPACES_ROOT",
        "apps_root" => "PERO_DAEMON_APPS_ROOT",
        "data_root" => "PERO_DAEMON_DATA_ROOT",
        "socket" => "PERO_DAEMON_SOCKET",
        "path" => "PERO_DAEMON_PATH",
        "max_steps" => "PERO_DAEMON_MAX_STEPS",
        "keep_logs" => "PERO_DAEMON_KEEP_LOGS",
        "keep_runs" => "PERO_DAEMON_KEEP_RUNS",
        "max_size_mb" => "PERO_DAEMON_MAX_SIZE_MB",
        "log_level" => "PERO_DAEMON_LOG_LEVEL",
        other => panic!("section 5.1 has no setting named {other}"),
    }
}

/// The first four settings: those whose kind is a path.
pub const PATH_SETTINGS: [&str; 4] = ["spaces_root", "apps_root", "data_root", "socket"];

/// The ten settings of a `Config`, to compare all of them at once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    pub spaces_root: String,
    pub apps_root: String,
    pub data_root: String,
    pub socket: String,
    pub path: String,
    pub max_steps: u32,
    pub keep_logs: Option<Duration>,
    pub keep_runs: Option<Duration>,
    pub max_size_mb: Option<u32>,
    pub log_level: LogLevel,
}

/// What the ten methods of a `Config` return.
pub fn settings(config: &Config) -> Settings {
    Settings {
        spaces_root: config.spaces_root().to_owned(),
        apps_root: config.apps_root().to_owned(),
        data_root: config.data_root().to_owned(),
        socket: config.socket().to_owned(),
        path: config.path().to_owned(),
        max_steps: config.max_steps(),
        keep_logs: config.keep_logs(),
        keep_runs: config.keep_runs(),
        max_size_mb: config.max_size_mb(),
        log_level: config.log_level(),
    }
}

/// The settings of test case 5: every default, with the home folder `/home/alice`.
pub fn alice() -> Settings {
    Settings {
        spaces_root: "/home/alice/.pero/spaces".to_owned(),
        apps_root: "/home/alice/.pero/apps".to_owned(),
        data_root: "/home/alice/.pero/data".to_owned(),
        socket: "/home/alice/.pero/data/pero.sock".to_owned(),
        path: "/usr/local/bin:/usr/bin:/bin".to_owned(),
        max_steps: 8,
        keep_logs: None,
        keep_runs: None,
        max_size_mb: None,
        log_level: LogLevel::Info,
    }
}

/// The settings of test case 11: those of `FULL`.
pub fn full() -> Settings {
    Settings {
        spaces_root: "/srv/pero/spaces".to_owned(),
        apps_root: "/srv/pero/apps".to_owned(),
        data_root: "/var/lib/pero".to_owned(),
        socket: "/run/pero/pero.sock".to_owned(),
        path: "/home/etl/.local/bin:/usr/local/bin:/usr/bin:/bin".to_owned(),
        max_steps: 16,
        keep_logs: Some(secs(2_592_000)),
        keep_runs: Some(secs(7_776_000)),
        max_size_mb: Some(20480),
        log_level: LogLevel::Warn,
    }
}

/// The `Config` of test case 5: `Config::load(None, &env([HOME]))`.
pub fn config_of_case_5() -> Config {
    Config::load(None, &env(&[HOME])).unwrap()
}

/// `at(data, spaces, apps)` of the test cases: `Config::load(None, …)` with the three roots in
/// their variables and `PERO_DAEMON_SOCKET=/s`, without `HOME`.
pub fn at(data: &str, spaces: &str, apps: &str) -> Result<Config, ConfigError> {
    with(data, spaces, apps, "/s")
}

/// `with(data, spaces, apps, socket)` of the test cases: as `at`, with the socket that it
/// names.
pub fn with(data: &str, spaces: &str, apps: &str, socket: &str) -> Result<Config, ConfigError> {
    Config::load(None, &roots_env(data, spaces, apps, socket))
}

/// The environment of `with`.
pub fn roots_env(data: &str, spaces: &str, apps: &str, socket: &str) -> Environment {
    env(&[
        ("PERO_DAEMON_DATA_ROOT", data),
        ("PERO_DAEMON_SPACES_ROOT", spaces),
        ("PERO_DAEMON_APPS_ROOT", apps),
        ("PERO_DAEMON_SOCKET", socket),
    ])
}

/// Whether a text holds a control character: a character for which `char::is_control` is
/// true.
pub fn has_control(text: &str) -> bool {
    text.chars().any(char::is_control)
}

/// The root of the workspace: two folders up from the acceptance crate.
pub fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
}
