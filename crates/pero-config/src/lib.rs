//! Config and spaces: the configuration of Pero.
//!
//! What is built so far, by task 130-config-main: the main configuration file, the built-in
//! defaults, the overrides by environment variables with the prefix `PERO_DAEMON_`, and the
//! checks of the values of the ten daemon-wide settings: the three roots, the socket path,
//! the `PATH` of steps, the global limit on concurrent steps, three retention rules and the
//! log level.
//!
//! There are two entry points. [`Config::load`] gives every setting and is for the daemon and
//! for commands that work on the roots themselves. [`ClientConfig::load`] gives the socket and
//! the log level and is for the thin clients. Both are plain synchronous functions: they read
//! at most one file, the main file, once, and they keep nothing between two calls. The crate
//! never reads the environment of the process: the binary builds one [`Environment`] and
//! passes it in.
//!
//! Not built here: the spaces, their files, sources and inheritance belong to task 131, and
//! the secret provider belongs to task 132.

mod environment;
mod error;
mod file;
mod level;
mod load;
mod settings;
mod value;

pub use environment::Environment;
pub use error::{ConfigError, PathOrigin, ValueError, ValueOrigin};
pub use level::{LogLevel, LogLevelError};
pub use load::{ClientConfig, Config};
pub use settings::{
    CONFIG_ENV, DEFAULT_LOG_LEVEL, DEFAULT_MAX_STEPS, DEFAULT_PATH, ENV_PREFIX, HOME_ENV,
    HOME_FOLDER, MAX_FILE_BYTES, SETTINGS, SettingInfo,
};
