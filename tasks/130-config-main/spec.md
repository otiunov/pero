# 130-config-main: specification

Design iteration 2. Board line: “Main TOML file, built-in defaults, `PERO_DAEMON_` overrides, the three roots, socket path, global limit, retention rules, PATH, log level”. Part: Config and spaces, crate `pero-config`. Depends on 020.

Iteration 2 answers design review 1; `notes.md`, section “Design, iteration 2”, says for each finding what changed. No decision, statement or assumption of iteration 1 was removed or changed its number. New are the decisions D23 to D26, the statements P6, P7 and O4, the assumptions A14 to A18, the constant `MAX_FILE_BYTES`, and the error variants `NotAFile`, `FileTooLarge`, `SocketOverlap` and `ValueError::ParentComponent`.

## 1. Scope

In scope:

- The library `pero-config`: reading the main configuration file, the built-in defaults, the `PERO_DAEMON_` overrides, and the checks of the values.
- Ten daemon-wide settings: the three roots, the socket path, the `PATH` of steps, the global limit on concurrent steps, three retention rules and the log level (section 5.1).
- Two entry points: all settings for the daemon, and the socket with the log level for a client command.
- Where `pero install` finds the `PATH` setting, and what it can rely on when it writes it (statements I1 and I2).

Out of scope, each with its owner:

- Space files, their folder, the discovery of spaces and explicit paths, sources, the management mode, the parent and inheritance, variables, pools, the time zone, default notifications, the schedule default, the apps root override and its search order, and every key of the main file that gives a default for all spaces: 131.
- The secret provider interface and its env-file implementation, and the setting that names a secrets file: 132.
- The keys that hold the mapping of identities to spaces and the administrators: 133-config-access, a task of this crate that depends on 131 and 140. Until 133 this crate knows no such key, and the main file refuses one as it refuses every unknown key (decision D26).
- The option `--config`, reading the environment of the process, calling this crate from the binary and removing the stub `crates/pero/src/settings.rs`: 300. This task does not touch the crate `pero`.
- Creating the roots and the socket, what the daemon does when a root is missing, and the comparison of the roots by their canonical paths once the folders exist: 150, 131, 300.
- What exactly each retention rule deletes, and how much of the daemon’s own log file on macOS is kept: 230. How `pero prune`, run as a step, learns the data root and the rules: 230 with 231. Writing the main file: 232.
- The settings of later waves (the network port, TLS, tokens, the heartbeat, S3, Postgres). The main file rejects their keys as unknown.

## 2. Decisions

Each decision names the rule it follows from. A decision that the concept does not cover is an assumption of section 11 and is recorded in `docs/open-questions.md`.

- **D1. A library with two entry points and no command.** `Config::load` gives every setting and is for the daemon and for commands that work on the roots themselves. `ClientConfig::load` gives the socket and the log level and is for the thin clients, which must not fail because a root has no default on their side. Reason: `CLAUDE.md`, “Design rules” (the CLI, the dashboard and MCP are thin clients) and the lightness budget: the configuration is read at every start of every command.
- **D2. The environment is a value.** The crate never reads the environment of the process. The binary builds one `Environment` from `std::env::vars_os()` and passes it in. Reason: 020, statement M8 (only the crate `pero` reads environment variables); tests run in parallel and cannot change the environment of their process.
- **D3. Which file.** The path of the main file comes from the option `--config` or, without it, from the variable `PERO_CONFIG`; without both, no file is read. Reason: the concept, “Layout on disk and configuration” (“Its path comes from the --config option or the PERO\_CONFIG environment variable”, “the file is optional”). That the option wins, that there is no usual place, and that a named file must be readable: assumption A1.
- **D4. Precedence.** For every setting: the variable, then the main file, then the built-in default. Reason: the concept, “Layout on disk and configuration”, the point “Order of precedence”; `CLAUDE.md`, “Design rules”, “Settings”.
- **D5. Names.** A setting is one top-level key of the main file, and its variable is `PERO_DAEMON_` followed by the key in upper case. There are no tables for daemon-wide settings. The five names of the skeleton keep their names and their meaning: `spaces_root`, `apps_root`, `data_root`, `socket`, `path`. Reason: the concept, “Layout on disk and configuration”, the point “Environment overrides” (“PERO\_DAEMON\_ plus the setting name”); 020, assumption A2 and its note for 130. The five new names: assumption A4.
- **D6. Strict reading.** A key of the main file that is no setting is an error, and so is a variable with the prefix `PERO_DAEMON_` that names no setting. The settings of later waves are rejected in this way. Reason: `CLAUDE.md`, “Serialization” (a type read from a file rejects unknown fields) and “Scope”. For the variables it is assumption A5.
- **D7. Everything that is present is checked.** A value in the main file is checked also when a variable overrides it, and a client command checks the whole file and every `PERO_DAEMON_` variable, also for settings that it does not use. So a fault is reported by every command, and by the first one that runs. Assumption A6.
- **D8. Defaults.** Every setting has a default (section 5.1). The three roots default to folders in `.pero` in the home folder of the user, and the socket to `pero.sock` in the data root. The defaults are the same on Linux and on macOS, so the crate has no code that differs by system and does not depend on `pero-platform`. Reason: the concept, “Layout on disk and configuration”, the point “Order of precedence” (“Every setting has a default”). The values: assumptions A2 and A3. The socket is in the data root because that is the one folder the daemon is entitled to create (`CLAUDE.md`, “Design rules”: the daemon writes only into the data root), so a first start with the defaults needs nothing that a person made by hand. It has one consequence outside this crate, which section 3 names: the daemon must create the data root before it binds the socket. Design review 1 kept the default and decided that order (its point 1).
- **D9. Paths.** A root and the socket are absolute paths in UTF-8 without control characters and without a `..` component (D24). They are taken as they are written: nothing is normalized, and nothing is asked of the file system about them. Reason: `CLAUDE.md`, “Paths”; the lightness budget. The control characters: assumption A7.
- **D10. The data root overlaps no other root.** The data root may not be the spaces root or the apps root, lie inside one of them or hold one of them. Reason: `CLAUDE.md`, “Design rules” (“The daemon writes only into the data root”); the concept, “Layout on disk and configuration” (its table of the three roots names the daemon as the writer of the data root only). A data root inside the spaces root would also be read as a space. The check compares the texts of the paths; D24 makes that comparison exact for every overlap that no link hides. Assumption A8.
- **D11. The `PATH` of steps** is the setting `path`: one text in the form of the variable `PATH`, taken as it is. Reason: the concept, “Environments” (“PATH from the configuration”); 020, section 5.1. The default: assumption A3.
- **D12. The global limit** is the setting `max_steps`, a whole number from 1 that fits a `u32`, the type of the member `limit` of `StepLoad` in the specification of 016. Reason: the concept, “Resources and concurrency”. The name and the default 8: assumption A4.
- **D13. Retention** is three settings: `keep_logs` and `keep_runs`, each a `pero_contracts::Duration`, and `max_size_mb`, a whole number of mebibytes. A rule that is not set deletes nothing. Reason: the concept, “Cleanup and retention”; `CLAUDE.md`, “Time” (a configured length of time is a `Duration`). The names, the unit and “no rule by default”: assumption A9. A variable can give a rule another value and cannot take away a rule that the main file sets (statement R1): a known limit, recorded in A9. `keep_logs` is about the logs of steps; the log file of the daemon on macOS, which the concept lets `pero prune` trim, gets no setting here: assumption A18.
- **D14. The log level** is the setting `log_level` with the five levels of the `log` crate, `info` by default. Reason: the concept, “Daemon supervision”; 020, assumption A10. Assumption A10.
- **D15. Errors.** `ConfigError` says what failed and where, and `ValueError` says why a value is refused. One departure from the letter of `CLAUDE.md`, “Errors”: a fault that the TOML reader reports is kept as a line, a column and a message in the fields of `ConfigError::File`, and not as a `#[source]` of the type `toml::de::Error`. That type prints a drawing of several lines, and a command reports a failure as one line (020, statement M5). Nothing of the cause is lost. The departure is recorded for the person in `docs/open-questions.md`: assumption A17. One more rule keeps the one line for every input: in a message, the path of the main file and the name of a variable are written with their control characters replaced (section 5.5, statement G5).
- **D16. Read once, never written by the daemon.** A load reads the main file once. The crate keeps nothing between two loads and watches nothing. The daemon loads its configuration at its start, and a change of the main file or of a variable is seen at the next start. The daemon never writes the main file. Reason: `CLAUDE.md`, “Design rules” (the daemon writes only into the data root; no file system event subscriptions); 016, statement B38 (`daemon_reload` does not read the configuration again). Assumption A11.
- **D17. No format version in the main file.** `CLAUDE.md` asks for one in workflow YAML and in state files. Assumption A12.
- **D18. Plain functions.** The two loads are synchronous and the crate does not depend on Tokio. Reason: `CLAUDE.md`, “Async runtime” (small files are read in place).
- **D19. Acceptance tests run in process.** They call the crate with temporary folders and with an `Environment` built from pairs. None starts `pero`, none reads the environment of its process, and none changes its environment or its current directory. Reason: the binary does not use this crate before 300. One of them, test case 72, runs a load on a thread and waits for its result with `wait_for` of the harness of 020. With a correct load the result is there at once; the watchdog only ends the test of a load that waits on a named pipe, which is the use that `CLAUDE.md`, “Tests and time”, allows.
- **D20. Types that grow by addition.** `Config` and `ClientConfig` have private fields and are read through methods, and the file type is private. 131, 132 and 133 add keys, methods, error variants and rows of `SETTINGS`; they do not change what section 5 defines.
- **D21. The size cap of a step log is not a setting.** 015 passed “the value of the size cap” on to the configuration tasks. The concept gives the cap as an example and does not list it among the settings. Assumption A13.
- **D22. No split.** Section 10 gives the estimate.
- **D23. The socket and the roots.** The socket is the one file that the daemon creates outside the data root, and only when the setting says so: the default lies inside the data root (D8). Wherever it lies, it is no root and holds no root, because one path cannot be a folder and a socket, and it does not lie in the spaces root or in the apps root, which the daemon only reads. `Config::load` refuses every other socket (statement O4). Reason: the concept, “Layout on disk and configuration” (“the daemon writes only into the data root”; the spaces root: “The daemon only reads this root”); 020, statement D6; design review 1, finding 1. The review asked to refuse a socket that is a root or lies inside one of the two roots that are only read. This design also refuses a socket that holds a root, such as `/srv/pero` with the data root `/srv/pero/data`: it is the same mistake seen from the other side, it can never work, and the same comparison finds it. Assumption A14.
- **D24. No `..` in a root or in the socket.** A path with a `..` component is refused, and a `HOME` with one gives no home folder. Reason: the checks of D10 and D23 compare texts, and with a `..` a text does not say where a path leads. `/srv/x/../pero` and `/srv/pero` are two texts for one folder, unless `x` is a link, and then they are two folders; so the texts cannot be normalized either. Without `..` the comparison is exact for every overlap that no link hides; 300 looks for those once the folders exist (section 10). The `PATH` of steps is not compared with anything and may hold `..`. Design review 1, finding 3. Assumption A15.
- **D25. The main file is a regular file of at most 1 048 576 bytes.** A load asks what the path names before it opens it, refuses everything but a regular file, and reads through a bound. So no path makes a load wait or fill the memory: not a named pipe, on which the open itself waits for a writer, and not `/dev/zero`, which never ends. The bound is the size limit of an API request (013, assumption A18), far above any main file that a person writes. Reason: statement G4 promises that no input harms a load; design review 1, finding 7. The question about the kind is one more system call at a start, which the lightness budget does not notice. Assumption A16.
- **D26. The access keys belong to 133.** The concept puts the administrators and the access to each space into the daemon configuration (“Access to spaces”). Design review 1 gave both to a new task, 133-config-access, which comes after 131 and 140 so that the keys carry the model that 140 designs. This task keeps no place free for them: until 133, a key for the administrators is an unknown key of the main file and is refused (F2), and a variable for it is an unknown variable (E2). A name that is accepted and ignored would let a person write an access rule that nothing enforces. Section 10 says what 133 changes.

Answers to the notes passed to this task:

| Note | Answer |
| --- | --- |
| 020, section 10: the five names; a daemon and a client started with only these variables must still work | D5, R1, C2, test case 10 |
| 020, A10: 130 owns the log level setting | D14 |
| 015: the value of the size cap and the retention of logs | D21, D13 |
| 016, section 11: is a changed configuration seen without a restart | D16 for the main file; for spaces the question stays with 131 |
| 232 writes the `PATH` of the installing user | D11, D16, I1, I2 |
| The lightness budget | D1, D18, G2 |
| Tests with the environment as a value | D2, D19 |
| `pero-platform` for default locations | D8: the defaults do not differ by system |
| Design review 1, point 1: the default of the socket stays, and the daemon creates the folder of the data root before it binds | D8, section 3, the notes for 150 and 300 |
| Design review 1, point 6: the access keys go to 133, and `pero prune` as a step goes to 230 with 231 | D26; the notes for 133, 140, 230 and 231 |

## 3. Changes outside the crate

- `docs/open-questions.md` gets the section `## 130-config-main` with the assumptions of section 11.
- `tests/acceptance/Cargo.toml` gets one line, made by the acceptance test author: `pero-config = { workspace = true }` under `[dev-dependencies]`, in alphabetical order.
- `Cargo.lock` changes only in the dependency lists of the packages `pero-config` and `pero-acceptance`. No package is new.
- `CLAUDE.md`, the root `Cargo.toml`, `clippy.toml`, `scripts/check.sh`, the contracts crate, `pero-platform` and the crate `pero` do not change.

Needed from other tasks, and built by none of this task’s code:

- **The order of the start of the daemon (150 and 300, which own the start by assumption A21 of 020).** With the default socket, the socket file lies in the data root, so the folder of the data root must exist before the socket is bound. The stub of 020 binds first and creates the data root after (its statement D2, steps 3 and 4), and its note for 300 says that the order stays. That order works only for a socket outside the data root, which is what the harness of 020 uses. Design review 1 decided the question (its point 1): the default stays, and the daemon creates the folder of the data root, with nothing in it, and then binds. Step 3 of statement D2 of 020 (“the data root is not created”) and the unit cases 71 and 82 of 020, which are in `crates/pero/src/tests.rs`, change with 300. Decision D14 of 020 wants a second daemon on the same socket to fail before it touches the data root; that still holds for a data root that exists, because creating a folder that exists changes nothing, and a second daemon with a data root of its own leaves one empty folder behind. The frozen tests of 020 start every daemon with a socket outside the data root, and none of them asserts that the data root is missing after a failed bind: the two assertions of that kind, in `binary.rs`, are about failures before the settings are read. Until 300 joins the parts nothing changes: the binary does not use this crate.

## 4. Layout and ownership

Everything public is exported from the crate root, and no module is public. The developer chooses the files. Advice: one file for each of the environment, the file type, the value checks, the two loads, the errors and the log level, so that 131 and 132 add files of their own and touch `src/lib.rs` only by the lines that declare and export them.

The documentation of the crate says what this task built, and that 131 owns the spaces and 132 the secrets.

## 5. Interface

### 5.1 The settings

“Table order” below is the order of these rows.

| Setting | Variable | Kind | Default |
| --- | --- | --- | --- |
| `spaces_root` | `PERO_DAEMON_SPACES_ROOT` | path | `<home>/.pero/spaces` |
| `apps_root` | `PERO_DAEMON_APPS_ROOT` | path | `<home>/.pero/apps` |
| `data_root` | `PERO_DAEMON_DATA_ROOT` | path | `<home>/.pero/data` |
| `socket` | `PERO_DAEMON_SOCKET` | path | `<data root>/pero.sock` |
| `path` | `PERO_DAEMON_PATH` | text | `/usr/local/bin:/usr/bin:/bin` |
| `max_steps` | `PERO_DAEMON_MAX_STEPS` | count | `8` |
| `keep_logs` | `PERO_DAEMON_KEEP_LOGS` | time | none |
| `keep_runs` | `PERO_DAEMON_KEEP_RUNS` | time | none |
| `max_size_mb` | `PERO_DAEMON_MAX_SIZE_MB` | count | none |
| `log_level` | `PERO_DAEMON_LOG_LEVEL` | level | `info` |

What each setting means:

- `spaces_root`, `apps_root`, `data_root`: the three roots of the concept.
- `socket`: the path of the Unix socket that the daemon listens on and that a client connects to.
- `path`: the `PATH` that a step gets.
- `max_steps`: the most steps that run at the same time, over all spaces.
- `keep_logs`: how long the step logs of a finished run are kept. `keep_runs`: how long the folder of a finished run is kept. `max_size_mb`: the most disk space that the kept runs may take, in mebibytes. A rule that is not set deletes nothing. 230 defines what each rule deletes and in which order.
- `log_level`: the least severe level of the daemon’s own log that is written.

The kinds, which statements V2 to V6 define: a *path* is an absolute path without a `..` component; a *text* is any text; a *count* is a whole number from 1 to 4 294 967 295; a *time* is a `pero_contracts::Duration` that is not zero; a *level* is one of `error`, `warn`, `info`, `debug`, `trace`.

`<home>` is the home folder (statement R2). “None” means that the setting has no value unless the main file or a variable gives one.

### 5.2 The main file

One TOML document in UTF-8. Every top-level key is the name of a setting, every key is optional, and nothing else may be in the document. A path, a text, a time and a level are written as a TOML string; a count is written as a TOML integer.

```toml
spaces_root = "/srv/pero/spaces"
apps_root = "/srv/pero/apps"
data_root = "/var/lib/pero"
socket = "/run/pero/pero.sock"
path = "/home/etl/.local/bin:/usr/local/bin:/usr/bin:/bin"
max_steps = 16
keep_logs = "30d"
keep_runs = "90d"
max_size_mb = 20480
log_level = "warn"
```

This text is called FULL in the test cases.

### 5.3 Other variables

| Variable | Meaning |
| --- | --- |
| `PERO_CONFIG` | The path of the main file, when the option `--config` is not given |
| `HOME` | The home folder of the user, for the defaults of the three roots |

A variable whose value is empty counts as not set, everywhere in this specification.

### 5.4 Public items

The comments are the meaning of the items; the developer keeps them as documentation comments. No type is `#[non_exhaustive]`. Every public type is `Send + Sync + 'static`, and has the derived traits that are written here and in section 5.5.

```rust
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

/// The daemon-wide settings. The first ten rows are those of section 5.1, in table order.
pub const SETTINGS: &[SettingInfo];

/// The variables of a process, as far as the configuration reads them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Environment { /* private */ }

impl Environment {
    /// Keeps, of these pairs of a name and a value, what the configuration reads. The binary
    /// calls it once, with `std::env::vars_os()`.
    pub fn new<I, K, V>(vars: I) -> Environment
    where
        I: IntoIterator<Item = (K, V)>,
        K: Into<std::ffi::OsString>,
        V: Into<std::ffi::OsString>;
}

/// A level of the daemon's own log. A record is written when its level is not greater than
/// the configured one: `Error < Warn < Info < Debug < Trace`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LogLevel { Error, Warn, Info, Debug, Trace }

impl LogLevel {
    /// The text of the level, as the main file writes it.
    pub const fn as_str(self) -> &'static str;
}
impl std::fmt::Display for LogLevel { /* writes `as_str()` */ }
impl std::str::FromStr for LogLevel { type Err = LogLevelError; }

/// Why a text is not a log level.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LogLevelError {
    #[error("{value:?} is not a log level: expected error, warn, info, debug or trace")]
    Unknown { value: String },
}

/// The settings of the daemon, every one with its value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config { /* private */ }

impl Config {
    /// Reads the settings. `option` is the value of the option `--config`, when it was given.
    pub fn load(option: Option<&std::path::Path>, env: &Environment) -> Result<Config, ConfigError>;
    /// The path of the main file that was read, as it was given; `None` when none was named.
    pub fn file(&self) -> Option<&str>;
    pub fn spaces_root(&self) -> &str;
    pub fn apps_root(&self) -> &str;
    pub fn data_root(&self) -> &str;
    pub fn socket(&self) -> &str;
    /// The setting `path`: the `PATH` that a step gets.
    pub fn path(&self) -> &str;
    pub fn max_steps(&self) -> u32;
    pub fn keep_logs(&self) -> Option<pero_contracts::Duration>;
    pub fn keep_runs(&self) -> Option<pero_contracts::Duration>;
    pub fn max_size_mb(&self) -> Option<u32>;
    /// `max_size_mb` in bytes: the number times 1 048 576.
    pub fn max_size_bytes(&self) -> Option<u64>;
    pub fn log_level(&self) -> LogLevel;
}

/// What a client command needs of the settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientConfig { /* private */ }

impl ClientConfig {
    /// Reads the settings of a client command, from the same sources as `Config::load`.
    pub fn load(option: Option<&std::path::Path>, env: &Environment) -> Result<ClientConfig, ConfigError>;
    /// As `Config::file`.
    pub fn file(&self) -> Option<&str>;
    pub fn socket(&self) -> &str;
    pub fn log_level(&self) -> LogLevel;
}
```

A method without a comment returns the value of the setting of the same name.

### 5.5 Errors

The text after `#[error]` is the exact message, with the one addition of the next paragraph. `{value:?}` writes a text as the `Debug` of a Rust string does: in double quotes, with a control character, a quote and a backslash escaped, so a message stays on one line.

Three texts are written without quotes and with every control character replaced by U+FFFD, the character that also stands for a sequence that is not UTF-8: `{file}`, in every variant and in `ValueOrigin::File`; `{path}` of `FilePathNotUtf8`; and `{variable}` of `UnknownVariable`. The fields keep their control characters; only the message replaces them. So `ConfigError::Read` whose `file` is `/e/a`, a line feed and `b.toml` writes `cannot read the configuration file /e/a\u{fffd}b.toml`, with the character U+FFFD itself. The other texts that a message writes without quotes are a `message` (statement F3) and the roots and the socket of `Overlap` and `SocketOverlap`, which hold no control character when a load builds the error (statement V2).

```rust
/// Why the settings cannot be read.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    /// The path of the main file is not valid UTF-8. `path` holds it with every invalid
    /// sequence replaced by U+FFFD.
    #[error("the path of the configuration file, given by {given_by}, is not valid UTF-8: {path}")]
    FilePathNotUtf8 { given_by: PathOrigin, path: String },
    /// The main file cannot be read: the question about its kind, the open or the read failed.
    #[error("cannot read the configuration file {file}")]
    Read { file: String, #[source] source: std::io::Error },
    /// The path of the main file names something that is not a regular file: a folder, a
    /// device, a named pipe or a socket.
    #[error("the configuration file {file} is not a regular file")]
    NotAFile { file: String },
    /// The main file has more than `MAX_FILE_BYTES` bytes.
    #[error("the configuration file {file} has more than 1048576 bytes")]
    FileTooLarge { file: String },
    /// The bytes of the main file are not valid UTF-8.
    #[error("the configuration file {file} is not valid UTF-8")]
    FileNotUtf8 { file: String },
    /// The main file is not a TOML document, has a key that is no setting, or gives a
    /// setting a value of the wrong TOML type.
    #[error("the configuration file {file} is not valid at line {line}, column {column}: {message}")]
    File { file: String, line: usize, column: usize, message: String },
    /// A variable with the prefix `PERO_DAEMON_` names no setting. `variable` holds the name
    /// with every invalid sequence replaced by U+FFFD.
    #[error("the environment variable {variable} names no setting")]
    UnknownVariable { variable: String },
    /// A setting has a value that it does not accept.
    #[error("the setting {setting} is not valid in {origin}")]
    Value { setting: &'static str, origin: ValueOrigin, #[source] source: ValueError },
    /// A setting is set nowhere, and its default cannot be built without the home folder.
    #[error("the setting {setting} is not set, and its default is a path in the home folder, which the environment variable HOME does not name: set {setting} in the configuration file or with the environment variable {variable}")]
    NoHome { setting: &'static str, variable: &'static str },
    /// The data root and another root overlap. `setting` is `spaces_root` or `apps_root`,
    /// and `path` its value.
    #[error("the data root {data_root} and the folder {path} of the setting {setting} overlap: neither may be the other or lie inside it")]
    Overlap { data_root: String, setting: &'static str, path: String },
    /// The socket and a root overlap in a way that statement O4 refuses. `setting` is
    /// `spaces_root`, `apps_root` or `data_root`, and `path` its value.
    #[error("the socket {socket} and the folder {path} of the setting {setting} overlap: the socket may lie inside the data root and in no other root, and it may not be a root or hold one")]
    SocketOverlap { socket: String, setting: &'static str, path: String },
}

/// What named the main file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathOrigin {
    /// Writes `the option --config`.
    Option,
    /// Writes `the environment variable PERO_CONFIG`.
    Variable,
}
impl std::fmt::Display for PathOrigin;

/// Where a refused value stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValueOrigin {
    /// In the main file. Writes `the configuration file {file}, line {line}, column {column}`.
    File { file: String, line: usize, column: usize },
    /// In the variable of the setting. Writes `the environment variable {variable}`.
    Variable { variable: &'static str },
}
impl std::fmt::Display for ValueOrigin;

/// Why a setting does not accept a value.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ValueError {
    #[error("the value is not valid UTF-8")]
    NotUtf8,
    #[error("the value is empty")]
    Empty,
    #[error("{value:?} holds a control character")]
    ControlCharacter { value: String },
    #[error("{value:?} is not an absolute path")]
    NotAbsolute { value: String },
    #[error("{value:?} holds the path component \"..\"")]
    ParentComponent { value: String },
    #[error("{value:?} is not a whole number from 1 to 4294967295")]
    NotACount { value: String },
    #[error(transparent)]
    Duration(#[from] pero_contracts::DurationError),
    #[error("the duration {value:?} is zero: leave the setting out for no rule")]
    ZeroDuration { value: String },
    #[error(transparent)]
    LogLevel(#[from] LogLevelError),
}
```

The crate defines no command, so it defines no exit code.

## 6. Behaviour

Words. *The table* is the table of section 5.1. A variable is *set* in an `Environment` when the value holds it; by E1 its value is then not empty. *The chain* of an error is its `Display` text followed, for every source in turn, by `: ` and the `Display` text of the source. Unless a statement names one of the two loads, it holds for both, with `Config::load` and `ClientConfig::load` giving the same error for the same arguments.

### The environment

- E1. `Environment::new(vars)` keeps a pair when its name is `PERO_CONFIG`, is `HOME`, or starts with `PERO_DAEMON_`, compared byte for byte, and drops every other pair. When a name comes more than once, the last pair counts. A pair that counts and has an empty value leaves the variable not set, as if no pair had that name. Two values are equal exactly when the same variables are set in them with the same values, and `Environment::default()` has none set. The `Debug` text shows no name and no value of a dropped pair.
- E2. A variable that is set, starts with `PERO_DAEMON_` and is not the variable of a row of `SETTINGS` is an error: `ConfigError::UnknownVariable` with its name. Names are compared byte for byte, so `PERO_DAEMON_socket` and `PERO_DAEMON_` alone are unknown. Of several unknown variables the one that is first in the byte order of the names is reported. A variable that is not set is never an error, whatever its name.
- E3. A load reads nothing of the process: not its environment, not its user and not its current directory, except that the system resolves a relative path of the main file against that directory (P3). Its result depends only on its two arguments and on the main file.

### Which file

- P1. The main file is the one that `option` names when `option` is `Some`. Otherwise it is the one that `PERO_CONFIG` names, when that variable is set. Otherwise there is no main file. With an option, `PERO_CONFIG` is not looked at, whatever it holds.
- P2. A path of the main file that is not valid UTF-8 is `ConfigError::FilePathNotUtf8`, with `given_by` equal to `PathOrigin::Option` or `PathOrigin::Variable`. Nothing is read then.
- P3. The path is opened as it is given, so a relative path is relative to the current directory of the process. `file()` returns the text as it was given, unchanged.
- P4. Without a main file no file is opened: no file at a usual place is looked for, such as `pero.toml` in `<home>/.pero`, in the current directory or in `/etc/pero`.
- P5. A main file that cannot be read is `ConfigError::Read` with the path and the error of the system; for a path at which nothing exists the kind of that error is `NotFound`. It is the error when the question of P6 fails, when the file cannot be opened and when reading it fails. A file whose bytes are not valid UTF-8 is `ConfigError::FileNotUtf8`. The failures of reading are looked for in this order: `Read` from the question of P6; `NotAFile` (P6); `Read` from the open or the read; `FileTooLarge` (P7); `FileNotUtf8`; and then the faults of F2.
- P6. The main file is a regular file. Before a load opens the path, it asks the system once what the path names, with links followed. A path that names anything but a regular file is `ConfigError::NotAFile` with the path, and it is not opened: a folder, a device such as `/dev/null`, a named pipe, a socket. A link to a regular file is read as that file. The question comes before the open because the open itself waits on a named pipe that nobody writes to. What becomes of a path that is changed between the question and the open is not fixed.
- P7. A load reads at most `MAX_FILE_BYTES + 1` bytes of the main file. A file with more than `MAX_FILE_BYTES` bytes is `ConfigError::FileTooLarge` with the path, whatever its bytes are. A file with exactly `MAX_FILE_BYTES` bytes is read like any other.

### The main file

- F1. The text is read as one TOML document. A document that sets nothing is valid: an empty file, or one with only comments and empty lines. Nothing is fixed for a file that starts with a byte order mark, except G4.
- F2. `ConfigError::File` is the error for a text that is not a TOML document, among them a key that comes twice; for a top-level key or table that is not the name of a setting; and for a setting whose value has the wrong TOML type. The names are compared byte for byte, so `Socket` and `max-steps` are unknown.
- F3. `line` and `column` count from 1; a line ends with a line feed, and a column counts characters. For an unknown key they are the place of the first character of the key: for a key in quotes that is the quote, and for a table it is the first character of the name between the brackets. For a value of the wrong type that is written after `=` they are the place of the first character of the value. For any other fault they are the place that the TOML reader reports, or 1 and 1 when it reports none; a test checks only the line. For a setting that is written as a table, with `[socket]` or with a dotted key such as `socket.a`, only the variant is fixed and not the place. `message` is the message of the TOML reader without its drawing of the line, with every control character replaced by a space. For an unknown key it starts with `unknown field`, a space and the key between two grave accents; what the reader writes after that is not fixed.
- F4. The TOML type of a path, a text, a time and a level is a string, and that of a count is an integer. Any other TOML type is the wrong type: a number, a boolean, a date, an array or a table for the first four, and a string, a float or a boolean for a count. An integer is written as TOML writes one, so `+7`, `0x10` and `1_000` are the numbers 7, 16 and 1000. An integer that does not fit 64 bits is refused; which of the two errors reports it is not fixed.

### Values

- V1. A value is checked by the rule of its kind, V2 to V6, and the rule is the same for the main file and for a variable. Every value that is present is checked, by both loads: a value in the main file also when a variable overrides it, and a value of a setting that the load does not return. A value that the rule refuses is `ConfigError::Value` with the name of the setting, the `ValueError` of the rule as the source, and the origin: `ValueOrigin::File` with the path of the main file as it was given and the place of the first character of the value, which for a string is the quote that opens it; or `ValueOrigin::Variable` with the variable of the setting.
- V2. A path. Refused, in this order: the empty text (`Empty`); a text that holds a control character, which is a character for which `char::is_control` is true (`ControlCharacter`); a text that does not start with `/` (`NotAbsolute`); a text with a `..` component, where the components are the texts that the `/` characters separate (`ParentComponent`). So `/a/../b`, `/..` and `/a/..` are refused, and `/a/..b` and `/a/.../c` are not. Every other text is taken exactly as it is: nothing is trimmed, and `/x//y/./z/` stays as it is written.
- V3. A text. Refused: the empty text and a text with a control character, as in V2. Every other text is taken as it is, so `bin` and a single space are values of `path`.
- V4. A count. In the main file: an integer from 1 to 4 294 967 295; any other integer is `NotACount` with the number in decimal digits, with a `-` before a negative one. In a variable: one or more of the digits `0` to `9` and nothing else, with a value from 1 to 4 294 967 295; leading zeros are allowed. Any other text is `NotACount` with the text: `0`, `+8`, `-1`, `8.0`, `1_000`, `0x10`, a digit with a space, `4294967296`.
- V5. A time. The text is read with `Duration::from_str`. A text that it refuses is `ValueError::Duration` with its error. A text that it reads as zero is `ZeroDuration` with the text. Every other duration is taken: `30d`, `36h`, `90m`, `1s`.
- V6. A level. Exactly the texts `error`, `warn`, `info`, `debug` and `trace`. Any other text is `ValueError::LogLevel` with `LogLevelError::Unknown` of the text: `INFO`, `warning`, `off`.
- V7. A variable of a setting whose value is not valid UTF-8 is `ConfigError::Value` with `ValueError::NotUtf8`.

### The values of the settings

- R1. A setting has the value of its variable when the variable is set; otherwise the value in the main file, when there is a main file with the key; otherwise its default. An empty variable overrides nothing (E1). So a variable gives a setting another value and never takes its value away: when the main file sets `keep_logs`, `keep_runs` or `max_size_mb`, no value of the variable gives “no rule”, because an empty value counts as not set and a zero is refused (V4, V5). The key is taken out of the file instead.
- R2. The defaults are those of the table. The home folder is the value of `HOME` when that variable is set, its value is valid UTF-8 and V2 accepts it as a path: it starts with `/` and holds no control character and no `..` component. `<home>` is that value without the `/` characters at its end, so with `HOME` equal to `/` the default data root is `/.pero/data`. `<data root>` is the value that R1 gives the setting `data_root`, without the `/` characters at its end: with the data root `/srv/pero/` and no socket set, the socket is `/srv/pero/pero.sock`. So every root and every socket that a load returns, set or default, is a path that V2 accepts.
- R3. When a setting that the load returns has no value from a variable or from the main file, and its default needs a home folder that R2 does not give, the load fails with `ConfigError::NoHome` with the name and the variable of the setting. `Config::load` reports the first of `spaces_root`, `apps_root` and `data_root` for which this holds. For `ClientConfig::load` see C2.
- R4. When no default needs the home folder, `HOME` is not looked at: a value of `HOME` that R2 does not accept is no error.
- R5. The methods return the values exactly as they were given in the main file or in the variable. `max_size_bytes()` is `max_size_mb()` times 1 048 576. Two `Config` values are equal exactly when `file()` and the ten settings are equal.
- R6. `file()` is the path of P1 as it was given, and `None` when there is no main file.

### The roots

- O1. `Config::load` compares the data root with the spaces root and then with the apps root, with the values of R1 and R2. Two paths *overlap* when one is the other or lies inside it: when the components of one are the first components of the other. The components are those of `std::path::Path::components`, so a `/` at the end, a repeated `/` and a `.` do not count, and `/srv/pero/data2` is not inside `/srv/pero/data`. No path that is compared holds a `..` (V2, R2), so the comparison is exact for the texts. Nothing is asked of the file system, so a link is not followed: an overlap that only a link makes is not found here (section 10, the note for 300). The first overlap is `ConfigError::Overlap` with the data root, the name of the other setting and its value.
- O2. The spaces root and the apps root are not compared with each other: they may be one folder or lie inside each other. A socket that O4 does not refuse may lie anywhere: inside the data root, at any depth, or outside all three roots.
- O3. `ClientConfig::load` makes neither the check of O1 nor that of O4: a client may have no roots at all (C2).
- O4. After O1, `Config::load` compares the socket, whichever of R1 and R2 gave it its value, with the spaces root, then with the apps root, then with the data root, by the comparison of O1. The socket is a file that the daemon creates, so the load refuses it in two cases:
  1. The socket overlaps the spaces root or the apps root: it is that root, lies inside it or holds it.
  2. The socket is the data root or holds it.

  A socket *holds* a root when the root lies inside the path of the socket. A socket inside the data root is accepted. The first refusal, in that order of the roots, is `ConfigError::SocketOverlap` with the socket, the name of the setting of the root and the value of the root. The default socket is never refused: it lies inside the data root, and next to a data root that passed O1 it overlaps no other root.

### The client

- C1. `ClientConfig::load` finds the main file, reads it, and checks every value of it and every variable exactly as `Config::load` does: for arguments that fail one of the steps 1 to 5 of G1, both loads return the same error.
- C2. The socket of a client is the value of R1 for `socket` or, without one, `pero.sock` in the data root, where the data root is the value of R1 for `data_root` when a variable or the main file gives one, and `<home>/.pero/data` otherwise. When that last default is needed and R2 gives no home folder, the load fails with `ConfigError::NoHome` with `socket` and `PERO_DAEMON_SOCKET`. No other setting needs a default here, so a client whose socket is set never fails with `NoHome`.
- C3. For arguments with which `Config::load` succeeds, `ClientConfig::load` succeeds too, and its `file()`, `socket()` and `log_level()` equal those of the `Config`.

### Order and general rules

- G1. A load reports the first failure of these steps:
  1. The path of the main file (P2).
  2. Reading the main file and reading its text as TOML (P5 to P7, F2). Of several faults of F2 in one file it is not fixed which one is reported: the TOML reader does not report them in the order of the file.
  3. The values in the main file, in table order and not in the order of the file (V1).
  4. Unknown variables (E2).
  5. The values of the variables, in table order (V1, V7).
  6. The defaults (R3, C2).
  7. The roots (O1) and then the socket (O4), for `Config::load` only.
- G2. A load opens at most one file, the main file, reads it once, and creates, changes and removes nothing. The one other thing that it asks of the file system is the kind of the main file (P6). It does not look at whether a root or the socket exists.
- G3. Nothing is kept between two loads. Two loads with equal arguments and an unchanged main file give equal results, and a load after the main file was replaced gives the values of the new file.
- G4. No input makes a load panic: no bytes of a main file, no path and no variable. No path of the main file makes a load wait for another process or read more than `MAX_FILE_BYTES + 1` bytes (P6, P7).
- G5. Every message of section 5.5 starts in lower case and has no full stop at its end. The chain of an error that a load returns is one line without a control character, whatever the path of the main file, the variables and the bytes of the file are. Every text that this crate puts into a message is written in quotes with its control characters escaped (`{value:?}`), or with its control characters replaced (section 5.5; for `message`, F3), or is a root or a socket that V2 accepted, or is the name of a setting or of its variable. The cause of `ConfigError::Read` is the text of the system and of the standard library, which is one line.

### The log level

- L1. `as_str`, `Display` and `FromStr` use the five texts of V6: `as_str` of a level parses back to that level, and any other text gives `LogLevelError::Unknown` with the text.
- L2. The levels are ordered `Error < Warn < Info < Debug < Trace`.

### The table and the constants

- T1. The first ten rows of `SETTINGS` are those of section 5.1, in table order. For every row of `SETTINGS`, `variable` is `PERO_DAEMON_` followed by `name` in upper case, and no name comes twice.
- T2. The constants have the values of section 5.4.

### What `pero install` can rely on

- I1. A main file that holds one line, `path = ` followed by a TOML string, is valid, and gives the setting `path` the text of that string.
- I2. For a valid main file without the key `path` and without a byte order mark, the text that starts with such a line and goes on with the bytes of that file is a valid main file, as long as it keeps to the bound of P7. It gives `path` the text of the string and every other setting the value that the file gave it.

### Workspace

- W1. `scripts/check.sh` passes in the task worktree.
- W2. The manifest of the crate is that of section 8, and `Cargo.lock` changes as section 3 says.
- W3. The branch changes only files that section 9 lists.
- W4. No line of a file below `crates/pero-config/src`, other than a comment line, contains one of the texts `env::var`, `env::home_dir`, `env::current_dir`, `env::set_var`, `env::remove_var` or `target_os`. A comment line is one whose first characters after the white space are `//`.
- W5. Every public item has a documentation comment with the meaning that section 5 gives it.

## 7. Examples

With `HOME=/home/alice` and nothing else, `Config::load(None, &env)` gives:

| Method | Value |
| --- | --- |
| `file()` | `None` |
| `spaces_root()` | `/home/alice/.pero/spaces` |
| `apps_root()` | `/home/alice/.pero/apps` |
| `data_root()` | `/home/alice/.pero/data` |
| `socket()` | `/home/alice/.pero/data/pero.sock` |
| `path()` | `/usr/local/bin:/usr/bin:/bin` |
| `max_steps()` | `8` |
| `keep_logs()`, `keep_runs()`, `max_size_mb()`, `max_size_bytes()` | `None` |
| `log_level()` | `LogLevel::Info` |

With the five variables of a sandbox of 020 and nothing else, no `HOME` either, the five settings have the values of the variables and the other five their defaults. This is the environment in which the frozen tests of 020 start the daemon.

With the main file FULL at `/etc/pero/pero.toml` and the variables `PERO_DAEMON_MAX_STEPS=4` and `PERO_DAEMON_LOG_LEVEL=debug`, `max_steps()` is 4, `log_level()` is `Debug`, `keep_logs()` is 30 days, `max_size_bytes()` is 21 474 836 480, and the other values are those of the file.

The chains of some errors, each on one line:

```text
cannot read the configuration file /etc/pero/pero.toml: No such file or directory (os error 2)
the configuration file /etc/pero/pero.toml is not valid at line 3, column 1: unknown field `sockt`, expected one of `spaces_root`, …
the setting data_root is not valid in the configuration file /etc/pero/pero.toml, line 2, column 15: "data" is not an absolute path
the setting max_steps is not valid in the environment variable PERO_DAEMON_MAX_STEPS: "+8" is not a whole number from 1 to 4294967295
the setting keep_logs is not valid in the configuration file /etc/pero/pero.toml, line 7, column 13: the duration "0d" is zero: leave the setting out for no rule
the setting keep_runs is not valid in the environment variable PERO_DAEMON_KEEP_RUNS: duration "1w" is malformed: expected a whole number and a unit, such as 30s, 10m, 3h or 1d
the environment variable PERO_DAEMON_PORT names no setting
the data root /srv/pero and the folder /srv/pero/spaces of the setting spaces_root overlap: neither may be the other or lie inside it
the configuration file /etc/pero is not a regular file
the configuration file /etc/pero/pero.toml has more than 1048576 bytes
the setting data_root is not valid in the environment variable PERO_DAEMON_DATA_ROOT: "/srv/x/../pero" holds the path component ".."
the socket /srv/pero/spaces/pero.sock and the folder /srv/pero/spaces of the setting spaces_root overlap: the socket may lie inside the data root and in no other root, and it may not be a root or hold one
```

The text after `cannot read the configuration file …: ` is that of the system. In the second line the message of the TOML reader goes on with the names of the settings; F3 fixes only its start. The third line belongs to this file, in which the value starts at column 15 of line 2:

```toml
spaces_root = "/x"
  data_root = "data"
```

## 8. Dependencies

No crate is new to the workspace, and no package is new to `Cargo.lock`. `crates/pero-config/Cargo.toml` gets:

```toml
[dependencies]
pero-contracts = { workspace = true }
serde = { workspace = true }
thiserror = { workspace = true }
toml = { workspace = true }

[dev-dependencies]
tempfile = { workspace = true }
```

| Dependency | Why |
| --- | --- |
| `pero-contracts` | `Duration` and `DurationError` |
| `serde` | Reading the main file into its private type |
| `thiserror` | The error enums |
| `toml` | The TOML reader, as `CLAUDE.md`, “Serialization”, decides |
| `tempfile` | Unit tests that read a main file |

The crate does not depend on Tokio, `pero-platform`, `clap` or `log`. A dependency of this list that the code turns out not to use is left out.

## 9. Files this task may touch

- `crates/pero-config/Cargo.toml`, `crates/pero-config/src/**`, `crates/pero-config/tests/**`.
- `Cargo.lock`.
- By the acceptance test author only: `tests/acceptance/Cargo.toml`, by the one line of section 3, and `tests/acceptance/tests/config_main/**`. The harness in `tests/acceptance/src/` is not touched; the tests use one function of it, `wait_for`, in test case 72.
- `docs/open-questions.md`, `tasks/130-config-main/**`.

Nothing else.

## 10. Split and notes for other tasks

### Split

No split. The estimate: about 600 lines of product code and 300 lines of unit tests in one crate, and about 1 700 lines of acceptance tests. Design review 1 put the acceptance tests of iteration 1 at about 1 500 lines and found that this fits one pull request (its point 9); iteration 2 adds seven cases.

### What design review 1 decided

Iteration 1 passed three questions to the main session. Design review 1 answered them, and this specification follows the answers.

- **The start order of the daemon.** The default of `socket` stays `<data root>/pero.sock`. The daemon creates the folder of the data root, with nothing in it, and then binds (section 3; the notes for 150 and 300).
- **The access mapping and the administrators.** A new task, 133-config-access, in this crate, which depends on 131 and 140. 140 gets no new dependency: it takes the mapping as a value (decision D26; the notes for 133 and 140).
- **`pero prune` as a step.** 230 with 231: the daemon gives the step the data root and the retention rules that it resolved, as variables of the step. Nothing changes in this task (the note for 230 and 231).

One conflict is still to be expected. This task and 110, which runs in parallel, each add one line at the same place of `[dev-dependencies]` in `tests/acceptance/Cargo.toml`. The second of the two to be published meets a conflict there whose answer is to keep both lines.

### Notes for other tasks

The main session passes these on.

- **Every later task of this crate: 131, 132, 133 and those after them.** Add your keys to the private file type, your methods to `Config` or types of your own, and your variants to `ConfigError`; keep the signatures of section 5 (D20). A key of the main file that gets a variable becomes a row of `SETTINGS`, after the first ten; a key without a row has no variable, and its `PERO_DAEMON_` name stays unknown (E2). Put your checks into the steps of G1 after those of this task. A folder or a file that a key of yours names is a path of V2: absolute, without a control character and without `..`. The frozen tests of this task use these as names that no first version knows, so none of you defines them: the keys `sockt`, `Socket`, `max-steps`, `log level`, `port`, `tls`, `tokens`, `heartbeat`, and every key that holds a control character; the variables `PERO_DAEMON_SOCKT`, `PERO_DAEMON_PORT`, `PERO_DAEMON_ZZZ`, `PERO_DAEMON_TLS_CERT`, `PERO_DAEMON_HEARTBEAT`, `PERO_DAEMON_SOCKET_` and `PERO_DAEMON_` alone; and every variable whose name holds a lower-case letter, a control character or a byte that is not UTF-8. The frozen tests never match an error enum of this crate exhaustively and never count the rows of `SETTINGS`, so a new variant and a new row break none of them.
- **131.** `Config::file()` is the path of the main file as it was given, from which you find the folder of the space files; without a main file there is no such folder. The rules of “The roots” hold for what you add. A space with an explicit path is a folder that the daemon only reads, like the spaces root, and an apps root of a space is like the apps root: the data root may not overlap either of them (O1), and the socket may not be one of them, hold it or lie inside it (O4). Say so in your specification and extend the two checks. Read a space file as the main file is read: a regular file, through a bound (P6, P7); `MAX_FILE_BYTES` can serve for both. The main file is read once, at the start (D16); whether a space file is read again without a restart stays your question. The access key of a space file is not yours: 133 adds it.
- **132.** A message of this crate never holds a secret value; `ValueError` quotes values, so the value of a secret never goes through it. The setting that names a secrets file is a path of V2, and the file is read as P6 and P7 say.
- **133.** You define the key of the main file that names the administrators and the key of a space file that holds the access to the space, with the model of identities, groups and levels that 140 designs, and you return them as plain data with `AccessLevel` and `SpaceName` of the contracts. This task keeps no place for them: until you add them, both keys are unknown and are refused (D26). What you change here: the private file type gets your key, so the strict reader accepts it; `Config` gets a method, or you add a type of your own; `ConfigError` gets your variants; and your checks come after those of this task in G1. `ClientConfig::load` reads the same file strictly, so from then on it accepts your key too; D7 says that a client checks every value of this task, and whether it checks yours is for you to say. If the administrators get a variable, it is a row of `SETTINGS`; without a row its name stays unknown (E2). No frozen test of this task uses a name for access or administrators as an unknown one, so you are free in your names as long as you keep off the list above.
- **140.** You read no file and get no new dependency. The mapping of identities to spaces and the administrators reach your implementation as a value when it is built: 133 builds that value from the configuration, and 300 hands it over. Say what holds with no mapping at all, which the frozen tests of 020 need (its note for 140 and 300).
- **121.** The size cap of a step log is not a setting (D21). You fix its value; if it is to become a setting, that is a new row of the table and a task for this crate.
- **150.** The socket is `Config::socket()`. With the defaults it lies in the data root, so the daemon creates the folder of the data root, with nothing in it, before it binds the socket (section 3); design review 1 decided that order. `Config::load` has refused a socket that is a root, holds a root or lies in the spaces root or the apps root (O4), as far as the texts of the paths show it. For a daemon that several users reach, the socket belongs outside the data root, so that the permissions of the socket do not open the state files; that is a matter of the settings that `pero install` writes, not of the default. This crate does not check the length of a socket path: `bind` reports a path that is too long.
- **152, 153, 160.** A client command calls `ClientConfig::load`. It fails when the main file or a `PERO_DAEMON_` variable has a fault, also in a setting that the client does not use (D7). `ClientConfig::log_level()` is for the logger of the client process; the note for 300 says what follows from it.
- **200, 211.** `Config::path()` and `Config::apps_root()` are taken as they are written, without resolving links. `Config::max_steps()` is the limit of `StepLoad`.
- **110, 230.** With the defaults the socket file lies in the data root, next to your folders, as the log file of the daemon does on macOS by the concept (“Daemon supervision”). So the top of the data root holds entries that are no state, and a socket that a person sets may lie anywhere inside the data root (O2). With the default socket, the mode of the folder of the data root, and of the folders above it, decides who reaches the socket. 110 and 300 fix the mode with which that folder is created; for the default, which is one user, `0700` is right. The retention rules are `keep_logs()`, `keep_runs()` and `max_size_bytes()`; a rule that is `None` deletes nothing. 230 defines from which moment the age of a run counts, what `max_size_mb` measures, and in which order runs are deleted. `keep_logs` may be longer than `keep_runs`; that is not an error.
- **230, 231: `pero prune` as a step.** A step inherits nothing from the daemon, so it has no `PERO_CONFIG`, no `PERO_DAEMON_` variable and no `HOME`. Design review 1 decided how the command learns its settings: as variables of its step, with values that the daemon resolved. 230 names the variables and reads them, and 231 makes the system space supply them. They are not `PERO_CONFIG` and not `PERO_DAEMON_` variables: the concept keeps these from steps, and the command must work on the data root of the daemon that started it. The values, and the form in which `Config` gives them:
  - The data root: `Config::data_root()`, a `&str`. It is an absolute path in UTF-8, without a control character and without `..`, exactly as the setting was written: it may end with `/`, and no link in it is resolved.
  - `keep_logs` and `keep_runs`: `Config::keep_logs()` and `Config::keep_runs()`, each an `Option<pero_contracts::Duration>` that is never zero. `Duration::to_string()` gives the text for a variable, such as `30d`, `36h` or `45s`, and `Duration::from_str` reads that text back to the same value.
  - The size: `Config::max_size_bytes()`, an `Option<u64>` in bytes, from 1 048 576 to 4 503 599 626 321 920; or `Config::max_size_mb()`, an `Option<u32>` from 1. Written in decimal digits, each reads back with `str::parse`.
  - A rule that is `None` is a rule that is not set. Leave its variable out, and invent no text for “none”.

  Run by hand, `pero prune` calls `Config::load` (D1). If the command needs the checks of V4 and V5 for the text of a variable, making them public is a small task for this crate. The log file of the daemon on macOS, which `pero prune` trims by the concept, has no setting in this task (A18): `keep_logs` is about the logs of steps. 230 fixes how much of that file is kept, as a constant, and 232 fixes its name in the data root. If the bound is to become a setting, that is a new row of the table and a task for this crate.
- **232.** The `PATH` of the installing user is the setting `path`, a top-level key of the main file: one TOML string that holds the value of `PATH` as it is. I1 and I2 say what a written file can rely on: a new file with that one line is valid, and so is that line in front of a file that has no `path`. In front and not at the end: 131 may add tables to the main file, and a key after a table header would belong to that table. This crate has no function that writes; if you need one that changes a key in place, it is a task for this crate. Write the three roots and the socket into the file as well, so that the service does not depend on `HOME`, which a system service often does not have. Write them without `..`, and the socket outside the spaces root and the apps root (V2, O4). Name the file to the daemon with the option, before the command: `pero --config <file> daemon`. That place is right whether or not the option is also accepted after the command (the note for 300). The file is a regular file of at most 1 048 576 bytes (P6, P7). Other users must be able to read the file to find the socket; it holds no secret. The daemon never writes it. For the log file of the daemon on macOS see the note for 230 and 231.
- **300.** Define `--config <FILE>` as a global option of the top-level command (`clap`: `global = true`), so that it is accepted before and after the command: `pero --config f daemon` and `pero daemon --config f` mean the same, and 232 writes the first. Build one `Environment` from `std::env::vars_os()`; call `Config::load` for `daemon` and `ClientConfig::load` for the client commands; remove `settings.rs`. `pero wrapper` loads no configuration: with the environment that the daemon gives it, a load would fail with `NoHome`. What the wrapper needs of the settings reaches it from the daemon, in what `pero-wrapper` passes between its two ends. A value for your tests of other crates is `Config::load(None, &Environment::new([…]))` with the three roots set: it needs no `HOME` and no file.
  - **The start.** The daemon creates the folder of the data root, with nothing in it, and then binds the socket (section 3). Step 3 of statement D2 of 020 and its unit cases 71 and 82, in `crates/pero/src/tests.rs`, change with you. Add a test that starts the daemon with no setting but a `HOME` that names an empty temporary folder, which is the first start of a new user, and check that it listens on `<home>/.pero/data/pero.sock`. That path is the `HOME` and 21 more bytes, and on macOS a socket path has at most 104 bytes while the usual temporary folder already has about 70: take the temporary folder from `/tmp` directly when the path would pass 100 bytes, as the harness does for its socket (020, H4). With the default socket, the mode of the folder of the data root decides who reaches the socket; fix it together with 110.
  - **Links.** `Config::load` compares the texts of the paths (O1, O4). Once the folders exist, compare their canonical paths when the daemon starts, by the same two rules: the data root with the spaces root and the apps root, and the socket, with the canonical path of its folder, with the three roots. On macOS `/tmp` and `/private/tmp` are one folder, and only this comparison sees it. A daemon that finds such an overlap does not start.
  - **The log level.** It is known only after the load, so the logger starts at `info`, which keeps the warning line of 020, statement D3. `LogLevel` maps to `log::LevelFilter` by name. The setting governs the one logger of the binary (020, M7) in every process that loads a configuration, so a client command gives `ClientConfig::log_level()` to it. At `error`, `warn` and `info` a client writes what 020 M5 describes: no record before its one line of a failure. At `debug` and `trace` it may write records to standard error before that line, and never to standard output. M5 speaks of records “of the level `info` or above”, so it stays true as it is written; a task that words a statement about the standard error of a client (152, 153, 160 and you) says for which level it holds.

## 11. Assumptions

Each is recorded in `docs/open-questions.md` under `## 130-config-main`. A14 to A18 are new in iteration 2, and A7, A8 and A9 were reworded.

- A1. The main file is named by `--config` or by `PERO_CONFIG`, and the option wins. There is no usual place that is read without being named. A file that is named and cannot be read is an error. A relative path is taken as it is given.
- A2. The three roots default to `spaces`, `apps` and `data` in the folder `.pero` of the home folder, which `HOME` names, the same on Linux and on macOS. Without a usable `HOME` these three settings have no default and must be set. The user database is not asked.
- A3. The socket defaults to `pero.sock` in the data root. The `PATH` of steps defaults to `/usr/local/bin:/usr/bin:/bin`.
- A4. The five new settings are named `max_steps`, `keep_logs`, `keep_runs`, `max_size_mb` and `log_level`, and are top-level keys like the first five. The global limit defaults to 8.
- A5. A variable with the prefix `PERO_DAEMON_` that names no setting is an error. A variable with an empty value counts as not set.
- A6. A value is checked also when it is overridden or not used, and a client command checks the whole main file.
- A7. A path and the `PATH` of steps hold no control character. Apart from that a path has to be absolute and without a `..` component (A15); nothing is checked on disk.
- A8. The data root may not be, hold or lie inside the spaces root or the apps root. The check compares the texts of the paths and follows no link; 300 compares the canonical paths when the daemon starts.
- A9. Retention has no rule by default: nothing is deleted until a rule is set. A time of zero is refused. The size is a whole number of mebibytes. A variable can give a rule another value and cannot remove a rule that the main file sets.
- A10. The log levels are `error`, `warn`, `info`, `debug` and `trace`, with `info` as the default. There is no level that switches the log off.
- A11. The main file is read once, at the start of a process. The daemon sees a change at its next start, and it never writes the file.
- A12. The main file has no format version.
- A13. The size cap of a step log is not a setting; 121 fixes its value.
- A14. The socket is the one file that the daemon creates outside the data root, and only when the setting says so. It is no root, holds no root, and does not lie in the spaces root or in the apps root. Anywhere else it is accepted, also anywhere inside the data root.
- A15. A root and the socket hold no `..` component, and a `HOME` with one gives no home folder. The `PATH` of steps may hold `..`.
- A16. The main file is a regular file of at most 1 048 576 bytes. A folder, a device, a named pipe and a socket are refused before they are opened, so `/dev/null` cannot stand for an empty file.
- A17. `ConfigError::File` keeps a fault that the TOML reader reports as a line, a column and a message, and not as a source: a departure from the letter of `CLAUDE.md`, “Errors” (D15).
- A18. The log file of the daemon on macOS has no setting in this task: `keep_logs` is about the logs of steps. 230 fixes how much of that file is kept, and 232 its name.
