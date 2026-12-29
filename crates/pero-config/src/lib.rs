//! Config and spaces: the configuration of Pero.
//!
//! Built by task 130-config-main: the main configuration file, the built-in defaults, the
//! overrides by environment variables with the prefix `PERO_DAEMON_`, and the checks of the
//! values of the daemon-wide settings: the three roots, the socket path, the `PATH` of steps,
//! the global limit on concurrent steps, three retention rules and the log level.
//!
//! Built by task 131-config-spaces: five more settings of the main file, which give a default
//! to all spaces (the time zone, the schedule default, the variables, the pools of the daemon
//! and the default notifications); the space files, one `<name>.toml` for a space in the
//! folder `spaces.d` next to the main file; the set of spaces, which are those with a space
//! file and those found as folders of the spaces root; and for every space its management
//! mode, its parent, its folder, its apps roots in their search order, and the values that
//! the order of the settings gives it: the built-in default, the main file, the parent space,
//! the space's own file.
//!
//! There are three entry points. [`Config::load`] gives every daemon-wide setting and is for
//! the daemon and for commands that work on the roots themselves. [`ClientConfig::load`]
//! gives the socket and the log level and is for the thin clients. Both read at most one
//! file, the main file, once. [`Spaces::load`] takes a [`Config`] and reads the space files
//! and the spaces root; only the daemon calls it, once, at its start. All three are plain
//! synchronous functions and keep nothing between two calls. The crate never reads the
//! environment of the process: the binary builds one [`Environment`] and passes it in.
//!
//! Not built here: the secret provider and the inheritance of secrets belong to task 132, the
//! access to a space and the administrators to task 133, and what lies inside a space folder,
//! its sources and their workflow files, to task 134.

mod environment;
mod error;
mod file;
mod level;
mod load;
mod settings;
mod spaces;
mod tables;
mod value;

pub use environment::Environment;
pub use error::{ConfigError, PathOrigin, ValueError, ValueOrigin};
pub use level::{LogLevel, LogLevelError};
pub use load::{ClientConfig, Config};
pub use settings::{
    CONFIG_ENV, DEFAULT_LOG_LEVEL, DEFAULT_MAX_STEPS, DEFAULT_PATH, DEFAULT_SCHEDULES_ON,
    DEFAULT_TIMEZONE, ENV_PREFIX, HOME_ENV, HOME_FOLDER, MAX_FILE_BYTES, SETTINGS,
    SPACE_FILE_SUFFIX, SPACE_FILES_FOLDER, SYSTEM_SPACE, SettingInfo,
};
pub use spaces::{IgnoredFolder, IgnoredReason, Pool, PoolOwner, Space, Spaces};
