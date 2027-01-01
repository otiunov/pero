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
//! folder `spaces.d` next to the main file; the set of spaces that a load returns, which are
//! those with a space file and those found as folders of the spaces root (the built-in
//! system space is added afterwards, see below); and for every space its management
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
//! Built by task 132-config-secrets: one more key of a space file, `secrets_file`, which names
//! the secrets file of the space; the interface that every user of secrets calls,
//! [`SecretProvider`], with the names that a space offers and the values of the names that
//! one step asks for; its one implementation, [`EnvFileSecrets`], which reads an env file of
//! `NAME=value` lines strictly and anew at every call, refuses a file that the group or
//! others may reach, and gives a space the secrets of its parent too, the own value first;
//! and [`SecretValue`], the type of one value. [`Spaces::load`] checks the text of the path
//! of a secrets file and never looks at the file.
//!
//! A secret value leaves the crate only through [`SecretValue::expose`]. No error, no
//! `Debug` or `Display` text and no panic message of the crate holds a value or the text of
//! a line of a secrets file; an error names the file, the space, the line and the name. The
//! crate writes no log. One thing follows from the format and cannot be helped by the
//! reader: the text in front of the first `=` of a line is a name whenever it has the form of
//! one, also when a person meant it as a value, so a value never stands on a line of its own
//! (see [`SecretLineError`]).
//!
//! Built by task 134-config-sources: what lies inside the folder of a folder-managed space.
//! [`scan_space`] finds the sources of a space folder and the workflow files of their `pero`
//! folders, and gives each file its path, the root of its source and a [`FileStamp`] that
//! moves when the file changes; the entries that it could not read stand beside the result
//! as faults. [`WorkflowFile::read`] gives the bytes of one file through a bound that the
//! caller names, [`SpaceScan::same_as`] tells the periodic check whether anything moved, and
//! [`SpaceScan::hides`] tells the reload which workflows it must not remove.
//! [`resolve_workdir`] finds the folder that a working directory names: under the source
//! root when it starts with `./`, otherwise in the apps roots in their search order. These
//! functions are synchronous too, read no YAML, write nothing and keep nothing between two
//! calls; the caller chooses the thread on which they block.
//!
//! Built by task 133-config-access: who may do what, as plain data. One more key of the main
//! file, `administrators`, names the administrators of the daemon, and one more key of a
//! space file, `access`, gives users and groups the level `reader` or `member` in that
//! space; [`Config::administrators`] and [`Space::access`] return them, with an
//! [`AccessSubject`] for a user or a group of the operating system. A name is the text of
//! the file, byte for byte: only an empty name and a control character are refused, and no
//! name is looked up, so a name that nobody has is accepted and gives nobody anything. The
//! access is the own value of a space: nothing comes from its parent, from a child or from
//! the main file, and a space that names nobody is reached by the administrators and the
//! owners of the daemon only. Neither key has an environment variable. Both loads of the
//! main file check `administrators`. The crate that checks a caller turns this data into
//! its own mapping; this crate does not depend on it. A change of either key takes effect
//! at the next start of the daemon.
//!
//! Built by task 136-config-open: the read of a secrets file and [`WorkflowFile::read`] may
//! lead through a symbolic link that is replaced by a rename while the daemon runs, such as
//! the `current` link of a deploy. Both read the symbolic links of their path themselves and
//! never ask the system to follow one, look once at what the path then names, and open a
//! regular file without waiting, through `pero_platform::open_regular`. A read then answers
//! for the old target of the link or for the new one and never for a third file, and the
//! kind, the owner, the mode, the size and the bytes are those of one opened file. A secrets
//! file must belong to the user that the daemon runs as ([`SecretsError::ForeignOwner`]). A
//! path is followed through at most 40 symbolic links; a path that ends in a link of another
//! user, in a folder that every user may write and that has the sticky bit, is not read; and
//! a link whose text the user of the daemon may not read is refused by its name.
//!
//! Built by task 137-config-scan-links: [`scan_space`] and [`resolve_workdir`] read the
//! symbolic links on their way themselves too, with the same walk, and never ask the system
//! to follow one. One call is at most two attempts. An attempt has one text for every link,
//! asks about every entry below the path that it walked, and reads every link again at its
//! end; an attempt whose links changed is thrown away. So while a link on the way is
//! replaced by a rename, a scan or a lookup answers for the old state or for the new one,
//! or refuses with a `Read` error whose cause has the text `a symbolic link changed during
//! each of the two attempts to read it`, and never with a mix of two trees. The lookup
//! still returns the path as given, with the link in it.
//!
//! Built by task 142-config-system-space: the built-in system space, the API-managed space
//! named `system` that holds the workflows of the daemon itself, such as the cleanup. No
//! file and no folder makes it: the daemon adds it with [`Spaces::add_system`], once,
//! directly behind [`Spaces::load`] and in front of everything that is built from the
//! spaces, such as the secret provider and the access map. Each of its values has one
//! origin. Fixed: the name, which the caller passes and which must be `system`; the mode
//! `api`; no space file, no folder and so no source, no parent and so no inheritance in
//! either direction, no secrets file and so no secret; an empty access, so only the
//! administrators and the owners of the daemon reach it; and schedules that are on, whatever
//! the setting of the daemon is. Passed by the daemon in a [`SystemValues`], and stored as
//! they are passed: the variables and the two lists of default notification commands.
//! Nothing of `[vars]` or `[notify]` of the main file reaches the space unless the daemon
//! passes it. Taken from the [`Config`] of the call: the main apps root as its one apps
//! root, the time zone, and the pools of the daemon. The call checks the form of what it is
//! given, in one order, and a refused call ([`SystemSpaceError`], [`SystemCommandError`])
//! leaves the spaces as they were; it reads no file and keeps nothing. The name stays
//! reserved for files and folders: [`Spaces::load`] still refuses a space file
//! `system.toml` and the parent `system`, still ignores a folder `system` of the spaces
//! root, and never returns a space of that name.

mod access;
mod environment;
mod error;
mod file;
mod level;
mod links;
mod load;
mod secret_text;
mod secrets;
mod settings;
mod sources;
mod spaces;
mod system;
mod tables;
mod value;
mod workdir;

pub use access::AccessSubject;
pub use environment::Environment;
pub use error::{ConfigError, PathOrigin, SecretLineError, SecretsError, ValueError, ValueOrigin};
pub use level::{LogLevel, LogLevelError};
pub use load::{ClientConfig, Config};
pub use secret_text::MAX_SECRET_BYTES;
pub use secrets::{EnvFileSecrets, SecretProvider, SecretValue};
pub use settings::{
    CONFIG_ENV, DEFAULT_LOG_LEVEL, DEFAULT_MAX_STEPS, DEFAULT_PATH, DEFAULT_SCHEDULES_ON,
    DEFAULT_TIMEZONE, ENV_PREFIX, HOME_ENV, HOME_FOLDER, MAX_FILE_BYTES, SETTINGS,
    SPACE_FILE_SUFFIX, SPACE_FILES_FOLDER, SYSTEM_SPACE, SettingInfo,
};
pub use sources::{
    FileStamp, MAX_SCAN_ENTRIES, ScanEntryError, ScanError, SpaceScan, WORKFLOWS_FOLDER,
    WorkflowFile, WorkflowFileError, scan_space,
};
pub use spaces::{IgnoredFolder, IgnoredReason, Pool, PoolOwner, Space, Spaces};
pub use system::{SystemCommandError, SystemSpaceError, SystemValues};
pub use workdir::{WorkdirError, resolve_workdir};
