# 131-config-spaces: specification

Design iteration 1. Board line: “Space files, space discovery and explicit paths, sources, management mode, parent and one-level inheritance, variables, pools, time zone, default notifications, schedule default, apps root override and search order”. Part: Config and spaces, crate `pero-config`. Depends on 130 and 016.

This task builds on 130. A statement of `tasks/130-config-main/spec.md` is cited with the number of the task in front, as “130 P6” or “130 V2”; a statement without such a number is one of this file. The same holds for 016 (“016 B38”) and 011.

## 1. Scope

In scope:

- Five more settings of the main file, which give a default to all spaces: `timezone`, `schedules_on`, `vars`, `pools` and `notify`. The first two have a variable.
- The space files: their folder next to the main file, one file for a space, their nine keys, and how they are read.
- The set of spaces: the spaces that have a space file and the spaces that are found as folders of the spaces root; a space with an explicit folder; what is passed over and what is reported as ignored.
- For every space: the management mode, the parent, and the values that the order of the concept gives it (built-in default, main file, parent space, the space’s own file): the time zone, the schedule default, the variables, the pools and the default notifications.
- The apps root of a space, and the search order of the apps roots as data.
- The checks of the paths that a space file names, against the data root and the socket.
- One new entry point, `Spaces::load`, which only the daemon calls.

Out of scope, each with its owner:

- What lies inside a space folder: which folders are sources, which files are workflow files, and the lookup that turns the working directory of a step into a path by the search order. These ask the file system while the daemon runs, and they are split off: 134-config-sources (section 10, “Split”).
- The secret provider, the key that names a secrets file, and the inheritance of secrets: 132.
- The keys that hold the access to a space and the administrators: 133. Until then they are unknown keys and are refused (130 D26).
- The system space: 231. This task only keeps its name free (decision D11).
- Reading the configuration again while the daemon runs: nobody builds it in the first version (decision D21).
- Using the values: the answers of the API (150), the environment of a step and the pools (200, 211), the notifications (202), the schedule (210), the check (220), the reload (222), and calling this crate from the binary (300).
- The comparison of folders through links and on a volume that ignores upper and lower case: 300 (section 10).
- The settings of later waves. A space file and the main file refuse their keys as unknown: tokens, the runner and draft levels, workflows kept on S3, the coordinator.

## 2. Decisions

Each decision names the rule it follows from. A decision that the concept does not cover is an assumption of section 11 and is recorded in `docs/open-questions.md`.

- **D1. One more entry point, and the two of 130 stay as they are.** `Spaces::load(&Config)` reads the space files and the spaces root and returns every space with its values. `Config::load` and `ClientConfig::load` keep their signatures and still open the main file and nothing else (130 G2). Reason: a client command needs no space, and the configuration is read at every start of every command (130 D1; the lightness budget).
- **D2. The space files lie in the folder `spaces.d` next to the main file.** The folder is found from the text of the path of the main file. Without a main file there are no space files. Reason: the concept, “Layout on disk and configuration” (“Each space has its own small file in a folder next to the main configuration file”); 130, section 10, the note for 131. The name: the default spaces root is `<home>/.pero/spaces`, so a main file in `<home>/.pero` must not have a folder `spaces` for its space files. Assumption A1.
- **D3. One file for a space, named after it.** The space `prod` has the file `prod.toml`. So two space files for one name cannot exist, and the name of a space is written in one place. An entry of the folder with another kind of name is passed over. Assumption A2.
- **D4. A space file is read as the main file is read.** A regular file of at most `MAX_FILE_BYTES` bytes, in UTF-8, one TOML document, read strictly, with the same error variants and the same form of the place of a fault. Reason: 130 P5 to P7, F1 to F3, D15; `CLAUDE.md`, “Serialization” (unknown fields are rejected). The concept says nothing else for a space file.
- **D5. The keys follow the names of the contracts.** `managed_by`, `parent`, `timezone`, `schedules_on`, `vars`, `pools` and `notify` are the names of the members of `SpaceStatus` and `SpaceVarsResponse` of 016 and of the `notify` block of 011; `apps_root` is the name of the setting of 130; `folder` names the explicit folder. Assumption A3.
- **D6. Which settings have a default in the main file.** The time zone, the schedule default, the variables, the pools and the default notifications. Reason: the concept, “Layout on disk and configuration” (“The main file gives defaults for all spaces and a space file overrides them”), “Parameters, context and variables” (“in the main configuration file or in a space’s settings”), and the paragraph after the example workflow (“Pools, the global limit and a space’s default notifications are set in the daemon and space configuration”). The management mode, the parent and the explicit folder exist only in a space file: the concept says so for the parent, and a mode or a folder for all spaces has no meaning. The apps root of the main file is the main apps root. A setting that is one value gets a variable, by 130 D5; a table gets none. Assumption A4.
- **D7. Files are read strictly, folders are read leniently.** A fault in a space file, in its name or in what it refers to fails the load: a person with the rights of an administrator wrote it. A folder of the spaces root that cannot be a space does not fail the load: it is listed as ignored, and the daemon writes it to its log. Reason: the spaces root is written from outside, usually by git (concept, “Layout on disk and configuration”), and one folder with a capital letter in its name must not keep the daemon from starting; 010, assumption A7, left the report to this task. Assumption A5.
- **D8. A space exists when it has a space file or a folder in the spaces root.** A folder alone is a folder-managed space with the defaults. A file alone is a space too: its folder may come later, and an API-managed space never has one. Reason: the concept, “Layout on disk and configuration” (“Normally every space is a subfolder of the spaces root”); 020, section 10, the note for 131 (the frozen tests find a space as `<spaces root>/<space>` with no configuration at all). Assumption A6.
- **D9. The explicit folder is the key `folder` of the space file.** Reason: the concept, same section (“As a fallback, the configuration can register a space by name with an explicit path”). Assumption A7.
- **D10. The management mode is the key `managed_by`, `folder` when it is absent.** An API-managed space has no folder that the daemon reads: its workflow files are kept in the data root (111), so `folder` is refused next to `managed_by = "api"`, and a folder of that name in the spaces root is ignored. Reason: the concept, “How the daemon learns about changes” (“Each space has one management mode. The default is the folder mode”); `CLAUDE.md`, “Design rules”.
- **D11. The name `system` is kept free.** No space file and no folder makes a space of that name, and no space names it as its parent. After this task `Spaces` never holds it. Reason: the concept, “Cleanup and retention” (“A built-in, API-managed space named system”); 231 builds it and decides how it enters, and refusing the name now lets 231 open it later without breaking a file that somebody wrote. Assumption A8.
- **D12. One level of inheritance, checked when the files are read.** A parent must exist and must have no parent itself; a cycle is a case of the second. Reason: the concept, “Space inheritance” (“One level only. … A parent cannot have a parent”).
- **D13. What is inherited from the parent.** The variables, the pools and the time zone (and the secrets, with 132). The schedule default, the default notifications, the apps root, the management mode and the folder are not. Reason: the concept, “Space inheritance” (“What is inherited: variables, secrets, pools and the time zone”, and “Notifications are not inherited, so a developer’s test failures do not reach the team’s channel”). For the schedule default the concept has no sentence of its own: its list of what is inherited does not name it, and “Pausing a workflow” describes it space by space (“Production spaces have them on. A developer’s personal space has them off”); a child that took it from its parent would start with the schedules of production on. Assumption A12 for the schedule default. A space that does not set one of the two takes the daemon value, as the order of the concept says for every setting.
- **D14. A pool has an owner, and a pool of the main file is one pool of the daemon.** A pool is known by its owner and its name. The owner is the daemon for a pool of the main file and a space for a pool of a space file. A space sees the pools of the daemon, those of its parent and its own; of two pools with one name the nearer one is the pool of that name for the space. A pool that is seen by several spaces is one pool: its limit holds for all of them together. Reason: the concept, “Space inheritance” (“Pools are shared, not copied”) and “Development on a shared machine” (“One shared daemon gives shared limits and pools”). This answers the question that 016 B36 passed on. Assumption A9.
- **D15. A variable is a name of the type `VarName` and a text.** The text may be empty (016 J3) and holds no control character. Reason: 011 (the name rule); 130 V3 for the control characters. Assumption A10.
- **D16. A time zone is checked in two steps.** Its text is checked wherever it is read: not empty, no control character. Whether the zone exists is asked of the time zone database of the system, through `jiff`, by `Spaces::load` only, so that a daemon with an unknown zone does not start, and so that the two loads of 130 keep to their rule of opening one file. Reason: the concept, “Time zones” (“The default zone is set per space. If it is not set, UTC applies”); `CLAUDE.md`, “Time” (the zone rules of the system’s zoneinfo database); 130 G2 and E3. Assumption A11.
- **D17. Schedules are on by default.** Reason: the concept, “Pausing a workflow” (“Production spaces have them on”); 011, assumption A9 (`enabled` is on when absent). Assumption A12.
- **D18. A default notification is a command of the type `Hook` with a timeout of its own.** The two events are `failed` and `recovered`. `timeout` is required here, although it is optional in a workflow: there it falls back to `defaults.timeout` of the workflow, and the notification that the gate on reload sends has no workflow (concept, “Notifications”, the last point; 011 design review 1). A space file replaces the list of the main file for each event that it names, also with an empty list. Reason: the concept, “Notifications”; 011, section 9, the note for 131. Assumption A13.
- **D19. The search order of the apps roots is data.** `Space::apps_roots()` gives the folders in the order in which an application is looked for: the apps root of the space, when it has one, and then the main one. The lookup itself is 134. Reason: the concept, “Spaces and sources”, “Apps root search order”; `CLAUDE.md`, “Design rules”.
- **D20. The paths of a space file are compared as texts, with the data root and with the socket only.** `folder` and `apps_root` are paths of 130 V2: absolute, without a control character and without `..`. Neither may overlap the data root, and the socket may not be one of them, hold it or lie inside it. Nothing else is compared, and nothing is asked of the file system about them. Reason: 130 D10, D23, D24 and its note for 131; `CLAUDE.md`, “Design rules” (the daemon writes only into the data root). Section 10 says what is left to 300. Assumption A14.
- **D21. The spaces are read once, at the start of the daemon.** A new, a changed and a removed space file, a new folder of the spaces root and a change of the main file take effect at the next start. Nothing reads the configuration while the daemon runs: not `daemon_reload` (016 B38), not the periodic check, which is about the dates of workflow files. Reason: 130 D16 for the main file; a restart is cheap by design, because steps survive it (`CLAUDE.md`, “Design rules”); and a set of spaces that never changes under a running daemon asks nothing of the scheduler, the engine and the API. This answers the question of 016. Assumption A15, marked for the person.
- **D22. A change of the management mode needs no rule in this crate.** It happens across a restart, and what becomes of the accepted workflows follows from the rules that exist (section 10, the note for 221 and 222). This answers the second question of 016 B38. Assumption A16.
- **D23. A space file has no format version and no variable.** As the main file has none (130 D17). A `PERO_DAEMON_` variable overrides a daemon-wide setting; a setting of one space is changed in its file. Assumption A17.
- **D24. Errors.** `Spaces::load` returns `ConfigError`. The variants of 130 for a file are used for a space file, with its path. A value that is refused is always `ConfigError::Value`, with the place in the file, and `ValueError` gets the new reasons. No variant of 130 changes: the frozen tests of 130 build them by name. Reason: 130 D15, D20.
- **D25. Plain functions.** `Spaces::load` is synchronous, and the crate still does not depend on Tokio. Reason: 130 D18; `CLAUDE.md`, “Async runtime”.
- **D26. Split.** The task is split in two (section 10).
- **D27. Acceptance tests run in process**, on temporary folders, without a clock, as those of 130 do (130 D19).

Answers to the questions that were passed to this task:

| Question | Answer |
| --- | --- |
| 016: is a change of the configuration seen without a restart, and by what | Only by a restart: D21. What 222 and 300 do: section 10 |
| 016 B36: is a pool of the main file one pool of the daemon or one for each space | One pool of the daemon: D14, Q9 |
| 016 B38: what becomes of the accepted workflows when the management mode changes | D22; section 10, the note for 221 and 222 |
| 016 B38: which files are workflow files | 134 (section 10, “Split”), with the intended answer |
| 130 design review 2, finding 3: what is checked for the paths that this task adds | D20, X1 to X4; what is left to 300: section 10 |
| 130: the file rules | D4, S5: followed without a change |
| A parent that does not exist, a parent with a parent, a cycle | H1, H2 |
| Two space files for one name | Cannot exist: D3, S3 |
| A space name that is no `SpaceName` | S4 for a file, N4 for a folder |
| A built-in or reserved name | D11, S4, N4, K8 |
| 011 A22: must the name of a workflow file equal the name of the workflow | 134, with the intended answer: no |
| 011 design review 1: the timeout of a default notification | D18, K6 |
| 010 A7: how a folder with a name that is no space name is reported | D7, N4 |
| What 132, 133, 140, 150, 200, 210, 222 and 300 get | Section 10 |

## 3. What this task adds and what it changes

What `pero-config` is after 130: the two loads, ten settings, the file rules and the errors. This task adds to it and changes nothing that a frozen test of 130 checks.

Added:

- Five rows of the table of settings (section 5.1), two of them rows of `SETTINGS`.
- Six methods of `Config`.
- The types `Spaces`, `Space`, `Pool`, `PoolOwner`, `IgnoredFolder` and `IgnoredReason`, and five constants.
- Five variants of `ConfigError` and thirteen of `ValueError`.
- The dependency `jiff` of the crate, which is not new to the workspace (section 8).

Changed, all by extension:

- 130 R5 says that two `Config` values are equal exactly when `file()` and the ten settings are equal. It now holds for the fifteen settings (M6).
- 130 G1: its steps 3 and 5 go on with the new rows of the table (M5).
- 130 E2: the variables of the two new rows of `SETTINGS` are no longer unknown.
- The private type of the main file gets five keys, so `ClientConfig::load` accepts them too and checks their values (130 C1 holds as it is written).
- `ValueOrigin::File` and the variants `Read`, `NotAFile`, `FileTooLarge`, `FileNotUtf8` and `File` of `ConfigError` name the main file or a space file. Their fields and their messages do not change.

Not changed: the signatures of 130, section 5; 130 G2 and E3 (the two loads open one file and read nothing of the process); 130 I1 and I2; every name that the frozen tests of 130 use as an unknown one. `tests/acceptance/tests/config_main/` passes unchanged (Y2).

Outside the crate:

- `docs/open-questions.md` gets the section `## 131-config-spaces`.
- `Cargo.lock` changes by one line: `jiff` in the dependency list of the package `pero-config`. No package is new.
- `tests/acceptance/tests/config_spaces/` is added by the acceptance test author. `tests/acceptance/Cargo.toml` does not change: the crate already depends on `pero-config`, `pero-contracts` and `tempfile`.
- `CLAUDE.md`, the root `Cargo.toml`, `clippy.toml`, `scripts/check.sh`, the contracts crate, `pero-platform` and the crate `pero` do not change. No contract change is needed.

## 4. Layout and ownership

Everything public is exported from the crate root, and no module is public (130, section 4). The developer chooses the files. Advice: one file for reading a space file, one for the set of spaces and the spaces root, one for the values of a space, and the reading of the three tables (`vars`, `pools`, `notify`) in one place that the main file and a space file share. `src/lib.rs` changes by the lines that declare and export. 130 left a backlog finding (code review, finding 5): nothing ties a row of `SETTINGS` to the code that reads its variable. Two rows are added here, so this is the moment to tie them; it is advice, not a statement.

The documentation of the crate says what this task built, and that 132 owns the secrets, 133 the access and 134 the sources.

## 5. Interface

### 5.1 The settings of the main file

The table of 130, section 5.1, goes on with five rows. “Table order” is the order of the fifteen rows.

| Setting | Variable | Kind | Default |
| --- | --- | --- | --- |
| `timezone` | `PERO_DAEMON_TIMEZONE` | zone | `UTC` |
| `schedules_on` | `PERO_DAEMON_SCHEDULES_ON` | switch | `true` |
| `vars` | none | variables | no variable |
| `pools` | none | pools | no pool |
| `notify` | none | notifications | no command for either event |

What each setting means:

- `timezone`: the time zone in which a schedule that names none is evaluated, in a space that sets none and inherits none.
- `schedules_on`: whether schedules are on by default, in a space that does not say.
- `vars`: variables that every space has.
- `pools`: pools of the daemon, which every space sees.
- `notify`: the default notifications of a space that sets none. They reach every such space, a child included, so the channel of one team belongs into the file of its space and not here.

The kinds are defined by the statements K2 to K6. In the main file `timezone` is a TOML string, `schedules_on` a TOML boolean, and `vars`, `pools` and `notify` are TOML tables:

```toml
timezone = "Europe/Berlin"
schedules_on = false

[vars]
REGION = "eu"
BUCKET = "main"

[pools]
db = 4
net = 8

[[notify.failed]]
workdir = "hooks"
run = "./slack.sh failed"
timeout = "1m"
secrets = ["SLACK_TOKEN"]

[[notify.recovered]]
run = "echo recovered"
timeout = "30s"
```

This text is called MAIN in the test cases. The keys of 130 stand before the first table header, as in every TOML document.

### 5.2 A space file

The folder of the space files is `spaces.d` next to the main file (S1). The file of the space `prod` is `prod.toml` in that folder. It is one TOML document in UTF-8; every key is optional, and nothing else may be in the document.

| Key | TOML type | Kind | Meaning | When absent |
| --- | --- | --- | --- | --- |
| `managed_by` | string | mode | Who owns the workflow files: `folder` or `api` | `folder` |
| `parent` | string | space name | The parent space | No parent |
| `folder` | string | path | The folder of a folder-managed space | `<spaces root>/<name>` |
| `apps_root` | string | path | The apps root of the space, searched before the main one | Only the main apps root |
| `timezone` | string | zone | As in the main file, for this space | The parent’s own, then the main file’s |
| `schedules_on` | boolean | switch | As in the main file, for this space | The main file’s |
| `vars` | table | variables | Variables of this space | None of its own |
| `pools` | table | pools | Pools of this space | None of its own |
| `notify` | table | notifications | The default notifications of this space | The main file’s, for each event |

```toml
# prod.toml
apps_root = "/srv/prod/apps"
timezone = "America/New_York"
schedules_on = true

[vars]
BUCKET = "prod"
TEAM = "data"

[pools]
db = 2
browsers = 2

[[notify.failed]]
run = "./page.sh"
timeout = "2m"
```

```toml
# dev.toml
managed_by = "api"
parent = "prod"

[vars]
BUCKET = "test"

[pools]
browsers = 1
```

These two texts are called PROD and DEV in the test cases, without their first line.

### 5.3 Public items

The comments are the meaning of the items; the developer keeps them as documentation comments. No type is `#[non_exhaustive]`. Every public type is `Send + Sync + 'static` and has the derived traits that are written here. The types of the contracts are `pero_contracts::SpaceName`, `pero_contracts::api::ManagedBy` and `pero_contracts::workflow::{Hook, PoolName, VarName}`.

```rust
/// The name of the folder of the space files, next to the main file.
pub const SPACE_FILES_FOLDER: &str = "spaces.d";
/// What the name of a space file ends with.
pub const SPACE_FILE_SUFFIX: &str = ".toml";
/// The name of the built-in space. No space file and no folder makes a space of this name.
pub const SYSTEM_SPACE: &str = "system";
/// The default of the setting `timezone`.
pub const DEFAULT_TIMEZONE: &str = "UTC";
/// The default of the setting `schedules_on`.
pub const DEFAULT_SCHEDULES_ON: bool = true;

impl Config {
    /// The setting `timezone`, as it was written. Whether the zone exists is asked by
    /// `Spaces::load`.
    pub fn timezone(&self) -> &str;
    /// The setting `schedules_on`.
    pub fn schedules_on(&self) -> bool;
    /// The setting `vars`: the variables that every space has.
    pub fn vars(&self) -> &std::collections::BTreeMap<VarName, String>;
    /// The setting `pools`: the pools of the daemon, each with its limit.
    pub fn pools(&self) -> &std::collections::BTreeMap<PoolName, u32>;
    /// The commands of `notify.failed` of the main file, in the order of the file.
    pub fn notify_failed(&self) -> &[Hook];
    /// The commands of `notify.recovered` of the main file, in the order of the file.
    pub fn notify_recovered(&self) -> &[Hook];
}

/// The spaces of the daemon, each with its values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spaces { /* private */ }

impl Spaces {
    /// Reads the space files next to the main file of `config` and the spaces root.
    pub fn load(config: &Config) -> Result<Spaces, ConfigError>;
    /// The folder of the space files; `None` when `config` had no main file. The folder
    /// need not exist.
    pub fn files_folder(&self) -> Option<&str>;
    /// Every space, in the byte order of the names.
    pub fn all(&self) -> &[Space];
    /// The space of this name.
    pub fn get(&self, name: &SpaceName) -> Option<&Space>;
    /// What was found in the spaces root and is no space, in the byte order of the paths.
    /// The daemon writes each to its log.
    pub fn ignored(&self) -> &[IgnoredFolder];
}

/// One space with the values that the settings give it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Space { /* private */ }

impl Space {
    pub fn name(&self) -> &SpaceName;
    /// The path of the space file; `None` for a space that has none.
    pub fn file(&self) -> Option<&str>;
    pub fn managed_by(&self) -> ManagedBy;
    pub fn parent(&self) -> Option<&SpaceName>;
    /// The folder that holds the sources of a folder-managed space; `None` for an
    /// API-managed space. The folder need not exist.
    pub fn folder(&self) -> Option<&str>;
    /// The apps roots, in the order in which an application is looked for. Never empty.
    pub fn apps_roots(&self) -> &[String];
    /// The time zone of a schedule that names none.
    pub fn timezone(&self) -> &str;
    /// Whether schedules are on by default.
    pub fn schedules_on(&self) -> bool;
    /// Every variable that a step of the space receives, with its value.
    pub fn vars(&self) -> &std::collections::BTreeMap<VarName, String>;
    /// Every pool that a step of the space may name.
    pub fn pools(&self) -> &std::collections::BTreeMap<PoolName, Pool>;
    /// The default notification commands for a failure, in their order.
    pub fn notify_failed(&self) -> &[Hook];
    /// The default notification commands for a recovery, in their order.
    pub fn notify_recovered(&self) -> &[Hook];
}

/// A pool as one space sees it. Two spaces see the same pool exactly when the owner and the
/// name are equal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pool {
    /// Whose pool it is.
    pub owner: PoolOwner,
    /// The most steps that hold a place in the pool at the same time, from 1.
    pub limit: u32,
}

/// Who defines a pool.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PoolOwner {
    /// The main file: a pool of the daemon.
    Daemon,
    /// The space file of this space.
    Space(SpaceName),
}

/// An entry of the spaces root that is no space.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IgnoredFolder {
    /// The path of the entry: the spaces root, a `/` and the name of the entry, with every
    /// sequence that is not UTF-8 replaced by U+FFFD.
    pub path: String,
    /// Why it is no space.
    pub reason: IgnoredReason,
}
/// Writes `{path} in the spaces root is ignored: {reason}`, with every control character of
/// the path replaced by U+FFFD.
impl std::fmt::Display for IgnoredFolder;

/// Why an entry of the spaces root is no space.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IgnoredReason {
    /// The system does not say what the entry names. Writes `it cannot be read`.
    Unreadable,
    /// A folder whose name is no space name. Writes `its name is not the name of a space`.
    InvalidName,
    /// A folder named `system`. Writes `the name system belongs to the built-in space`.
    Reserved,
    /// A folder with the name of an API-managed space. Writes `the space of this name is
    /// managed through the API and keeps its workflow files in the data root`.
    ApiManaged,
    /// A folder with the name of a space whose file names another folder. Writes `the space
    /// of this name has another folder, set in its space file`.
    ExplicitFolder,
}
impl std::fmt::Display for IgnoredReason;
```

A method of `Space` without a comment returns what statement Q1, Q2 or Q3 says. `SETTINGS` gets two rows after its first ten: `timezone` with `PERO_DAEMON_TIMEZONE`, and `schedules_on` with `PERO_DAEMON_SCHEDULES_ON`.

### 5.4 Errors

The rules of 130, section 5.5, hold: the text after `#[error]` is the exact message; `{value:?}` and `{parent:?}` write a text as the `Debug` of a Rust string does; and `{file}`, `{folder}` and `{path}` are written without quotes and with every control character replaced by U+FFFD, while the fields keep their characters. `{data_root}` and `{socket}` are values that 130 V2 accepted and hold no control character.

New variants of `ConfigError`:

```rust
/// The folder of the space files cannot be listed.
#[error("cannot read the folder of the space files {folder}")]
ReadSpaceFiles { folder: String, #[source] source: std::io::Error },
/// The name of a space file, without `.toml`, is no space name. `file` holds its path with
/// every sequence that is not UTF-8 replaced by U+FFFD.
#[error("the name of the space file {file} is not the name of a space followed by .toml")]
SpaceFileName { file: String, #[source] source: pero_contracts::NameError },
/// A space file for the built-in space.
#[error("the space file {file} is for the space system, which is built in and has no space file")]
ReservedSpace { file: String },
/// The spaces root cannot be listed.
#[error("cannot read the spaces root {path}")]
ReadSpacesRoot { path: String, #[source] source: std::io::Error },
/// The setting `timezone` of the daemon names a zone that does not exist.
#[error("the setting timezone names the time zone {value:?}, which is not in the time zone database of the system")]
UnknownTimeZone { value: String },
```

New variants of `ValueError`:

```rust
/// A text that is no pool name or no space name.
#[error(transparent)]
Name(#[from] pero_contracts::NameError),
/// A text that is no variable name or no secret name.
#[error(transparent)]
EnvName(#[from] pero_contracts::workflow::EnvNameError),
#[error("{value:?} is not true or false")]
NotABoolean { value: String },
#[error("the time zone {value:?} is not in the time zone database of the system")]
UnknownTimeZone { value: String },
#[error("{value:?} is not a management mode: expected folder or api")]
NotAManagementMode { value: String },
#[error("a space that is managed through the API has no folder: its workflow files are kept in the data root")]
FolderOfApiSpace,
#[error("{value:?} and the data root {data_root} overlap: neither may be the other or lie inside it")]
OverlapsDataRoot { value: String, data_root: String },
#[error("{value:?} and the socket {socket} overlap: the socket may not be this folder, hold it or lie inside it")]
OverlapsSocket { value: String, socket: String },
#[error("the timeout {value:?} is zero")]
ZeroTimeout { value: String },
#[error("there is no space {value:?}")]
UnknownSpace { value: String },
#[error("the space {value:?} cannot be its own parent")]
OwnParent { value: String },
#[error("the built-in space system cannot be the parent of a space")]
SystemParent,
#[error("the space {value:?} has a parent itself, {parent:?}, and a parent cannot have a parent")]
ParentHasParent { value: String, parent: String },
```

`ConfigError` and `ValueError` keep the derived traits of 130, and `ValueError` stays `Clone + PartialEq + Eq`. The crate defines no command and no exit code.

## 6. Behaviour

Words. *The daemon value* of a setting is what `Config` returns for it. *A space file names* a key when the key is in the file. *The own value* of a space for a key is the value in its space file, when the space has a file and the file names the key. Two paths *overlap*, and one path *holds* another, as 130 O1 and O4 define it: by their components, as texts. *The chain* of an error is that of 130, section 6.

### The main file

- M1. The table of 130 goes on with the five rows of section 5.1. `SETTINGS` has twelve rows: the ten of 130, then `timezone` and `schedules_on`, each with its variable (130 T1 holds for all twelve).
- M2. `timezone` and `schedules_on` get their value as 130 R1 says: the variable, then the main file, then the default. `vars`, `pools` and `notify` have no variable: their value is that of the main file, and empty without the key. A variable `PERO_DAEMON_VARS`, `PERO_DAEMON_POOLS` or `PERO_DAEMON_NOTIFY` that is set is an unknown variable (130 E2).
- M3. The keys `managed_by`, `parent` and `folder` are no keys of the main file and are refused there as unknown (130 F2), and their `PERO_DAEMON_` names are unknown variables.
- M4. Both loads check the five settings by K2 to K6, in the main file and in the variables, with the place of K1. Neither load asks whether a time zone exists: `Config::load` and `ClientConfig::load` accept every zone that K2 accepts by its text.
- M5. In 130 G1, step 3 goes on after `log_level` with `timezone`, `vars`, `pools` and `notify`, in this order, and step 5 with `timezone` and `schedules_on`. A `schedules_on` of the main file has no fault that step 3 finds: a value that is no boolean is a fault of step 2.
- M6. The six methods of `Config` return the values of the five settings. `vars()` and `pools()` hold the entries of the main file; `notify_failed()` and `notify_recovered()` hold the commands of the two events in the order of the file, each as K6 builds it. Two `Config` values are equal exactly when `file()` and the fifteen settings are equal.
- M7. 130 I1 and I2 hold for a main file with the new keys and tables: a line `path = …` in front of a valid main file without the key `path` gives a valid main file with the same values for every other setting.

### Kinds of values

- K1. The place of a fault. A value that a rule of this section or of 130 V2 refuses is `ConfigError::Value` with `setting` equal to the top-level key (`timezone`, `vars`, `pools`, `notify`, `managed_by`, `parent`, `folder` or `apps_root`), the `ValueError` of the rule as the source, and `ValueOrigin::File` with the path of the file, the main file or a space file, and the place of the first character of the text that is refused. That text is the value after `=`; or one element of an array; or, for a name that is the key of a table, the key. For a string and for a key in quotes the place is that of the quote that opens it. A value in a variable has `ValueOrigin::Variable`, as in 130 V1; that is the only place in which a `schedules_on` is refused as a value (K3), with `setting` equal to `schedules_on`.
- K2. A zone. Refused by its text, in this order: the empty text (`Empty`) and a text with a control character (`ControlCharacter`). Every other text is taken exactly as it is written. A zone *exists* when its text is `UTC`, or when `jiff::tz::TimeZone::get` finds it and the zone that it returns has a name (`iana_name()` is `Some`). So `Europe/Berlin` exists on a system with the time zone database, and `Mars/Olympus`, `+02:00`, `Europe/Berlin` with a space after it and `Etc/Unknown` do not. Only `Spaces::load` asks whether a zone exists (S7, Z1). The text `UTC` is never looked up.
- K3. A switch. In a file it is a TOML boolean, and every other TOML type is a fault of 130 F2. In a variable it is exactly the text `true` or the text `false`; any other text is `NotABoolean` with the text: `TRUE`, `1`, `yes`, `true` with a space.
- K4. Variables. `vars` is a table. Every key is a variable name: a text that `VarName::new` refuses is `ValueError::EnvName` with its error, at the place of the key. Every value is a TOML string; a value with a control character is `ControlCharacter`, at the place of the value. The empty text is a value, and every other text is taken as it is written. The entries are checked in the byte order of their keys, and for each the key before the value. A value of another TOML type, and a `vars` that is no table, are faults of 130 F2.
- K5. Pools. `pools` is a table. Every key is a pool name: a text that `PoolName::new` refuses is `ValueError::Name` with its error, at the place of the key. Every value is a count of 130 V4, written as a TOML integer: an integer that is not from 1 to 4 294 967 295 is `NotACount`, at the place of the value. The entries are checked as in K4. A value of another TOML type is a fault of 130 F2.
- K6. Notifications. `notify` is a table with at most the keys `failed` and `recovered`. Each is an array of tables, one for a command, in either form of TOML: `[[notify.failed]]` or an array of inline tables. A command has the keys `run` (a string, required), `timeout` (a string, required), `workdir` (a string, optional) and `secrets` (an array of strings, optional). Another key of `notify` or of a command, a command without `run` or without `timeout`, and a value of the wrong TOML type are faults of 130 F2; for a missing key the message starts with `missing field`, a space and the key between two grave accents, and the line of the fault is the line on which the command starts: that of its `{` or of its `[[…]]` header. The values are checked for the commands of `failed` in their order and then for those of `recovered`, and in a command in this order:
  1. `run`: the empty text is `Empty`. Every other text is taken as it is written; it may have several lines.
  2. `workdir`: the empty text is `Empty`, and a text with a control character is `ControlCharacter`. Every other text is taken as it is written; what it leads to is not looked at here.
  3. `timeout`: read with `Duration::from_str`; a text that it refuses is `ValueError::Duration` with its error, and a text that it reads as zero is `ZeroTimeout` with the text.
  4. `secrets`: every element is a secret name; a text that `SecretName::new` refuses is `ValueError::EnvName` with its error, at the place of the element. A name that comes twice is kept twice. Whether the secret exists is not looked at here.

  A command becomes a `Hook` with `run`, `workdir` and `secrets` as written and with `timeout` equal to `Some` of the duration. An event whose key is absent has no command in the file; an event with an empty array is named and has none either, which matters for Q10.
- K7. A mode. Exactly the text `folder` or the text `api`. Any other text is `NotAManagementMode` with the text: `API`, `git`, the empty text.
- K8. A parent. The text is a space name: a text that `SpaceName::new` refuses is `ValueError::Name` with its error. Then the text `system` is `SystemParent`, and the name of the space of the file is `OwnParent` with the name. H1 and H2 check the rest when all files are read.

### Space files

- S1. The folder of the space files. When `config.file()` is `Some`, it is the text of that path up to and including its last `/`, followed by `spaces.d`; for a path without a `/` it is the text `spaces.d`. So `/etc/pero/pero.toml` gives `/etc/pero/spaces.d`, `conf//pero.toml` gives `conf//spaces.d`, and `pero.toml` gives `spaces.d`. Nothing is resolved: a main file that is a link has its space files next to the link. When `config.file()` is `None`, there is no such folder, no space file is read, and `files_folder()` is `None`.
- S2. `Spaces::load` lists the folder once. A folder that does not exist gives no space file and is no error. Any other failure of the listing is `ConfigError::ReadSpaceFiles` with the folder and the error of the system: a `spaces.d` that is a file, or a folder that may not be read.
- S3. An entry of the folder is a *space file* when its name does not start with `.` and ends with `.toml`, compared byte for byte. Every other entry is passed over, whatever it is: `README`, `prod.toml.bak`, `prod.TOML`, `.prod.toml`, a folder `old`. The name of an entry is read with every sequence that is not UTF-8 replaced by U+FFFD. The *name* of a space file is the name of the entry without `.toml`, and its *path* is the folder of S1, a `/` and the name of the entry.
- S4. The name of a space file is the name of its space. A name that `SpaceName::new` refuses is `ConfigError::SpaceFileName` with the path and that error: `Prod.toml`, `a.b.toml`, `-x.toml`. The name `system` is `ConfigError::ReservedSpace` with the path. Neither file is opened.
- S5. A space file is read as 130 P5 to P7 and F1 to F3 say for the main file, with the path of S3 in the place of the path of the main file: a regular file, asked once before the open, links followed (`NotAFile` for a folder, a named pipe, a socket and a device, none of which is opened); at most `MAX_FILE_BYTES` bytes (`FileTooLarge`); UTF-8 (`FileNotUtf8`); one TOML document whose top-level keys are those of section 5.2 (`File`, with the line, the column and the message of 130 F3); `Read` for a failure of the system. A file that sets nothing is valid. The keys of the main file that are no key of a space file are unknown here: `spaces_root`, `data_root`, `socket`, `path`, `max_steps`, `keep_logs`, `keep_runs`, `max_size_mb`, `log_level`.
- S6. The TOML types are those of section 5.2. Any other type is a fault of 130 F2, at the place of the value when the value is written after `=`.
- S7. The values of one space file are checked in this order, and the first fault is reported: `managed_by` (K7); `parent` (K8); `folder` (130 V2); `apps_root` (130 V2); `timezone` (K2: its text, then whether the zone exists, which is `ValueError::UnknownTimeZone` with the text); `vars` (K4); `pools` (K5); `notify` (K6); then X1; then X2; then X3.
- S8. No variable changes a value of a space file, and a space file has no format version: a key `format` is unknown.

### The set of spaces

- N1. The spaces are those that have a space file and those that N2 to N5 find in the spaces root. A space of both kinds is one space. `all()` holds each once, in the byte order of the names, and `get` finds a space by its name.
- N2. `Spaces::load` lists the spaces root, `Config::spaces_root()`, once. A spaces root that does not exist gives no folder and is no error. Any other failure of the listing is `ConfigError::ReadSpacesRoot` with the path and the error of the system.
- N3. An entry whose name starts with `.` is passed over. For every other entry the load asks the system once what it names, with links followed. When the question fails, for whatever reason, the entry is ignored with `Unreadable`: a link that leads nowhere. An entry that is no folder is passed over. An entry that is a folder, or a link to one, is dealt with by N4.
- N4. A folder whose name `SpaceName::new` refuses is ignored with `InvalidName`: `Docs`, `my team`, a name that is not UTF-8. A folder named `system` is ignored with `Reserved`. Every other folder is the folder of the space of its name; N5 has two exceptions.
- N5. When the space of that name has a space file with `managed_by = "api"`, the folder is ignored with `ApiManaged`. When the space file names a `folder` whose components differ from those of the path of the entry, the folder is ignored with `ExplicitFolder`.
- N6. `ignored()` holds one `IgnoredFolder` for every entry that N3 to N5 ignore, in the byte order of the paths. The path of an entry is `Config::spaces_root()` without the `/` characters at its end, a `/` and the name of the entry. An entry that is passed over is not listed.

### Parents

- H1. The parent of a space must be a space of N1. A `parent` that names no space is `ConfigError::Value` with the setting `parent`, the place of the value in the file of the child, and `UnknownSpace` with the name. A folder that N4 or N5 ignores is no space.
- H2. The parent of a space must have no parent. Otherwise the error is as in H1 with `ParentHasParent`, with the name of the parent as `value` and the name of the parent of the parent as `parent`. Two spaces that name each other are a case of this.
- H3. H1 and H2 are checked for the spaces that name a parent, in the byte order of their names, and for each H1 before H2.

### The values of a space

- Q1. `name()` is the name of the space. `file()` is the path of its space file (S3), and `None` for a space that has none.
- Q2. `managed_by()` is the own value, and `ManagedBy::Folder` without one.
- Q3. `parent()` is the own value, and `None` without one.
- Q4. `folder()` is `None` when `managed_by()` is `Api`. Otherwise it is the own value of `folder`, exactly as it is written, and without one the path of N6 for the name of the space. The load does not look at whether that folder exists, except that a folder of the spaces root can be what made the space (N4).
- Q5. `apps_roots()` holds the own value of `apps_root` and then `Config::apps_root()`, both as they are written; without an own value it holds `Config::apps_root()` alone. The apps root of a parent is not in it.
- Q6. `timezone()` is the own value; without one the own value of the parent; without that the daemon value.
- Q7. `schedules_on()` is the own value, and without one the daemon value. The parent is not looked at.
- Q8. `vars()` holds the entries of `Config::vars()`, then the own entries of the parent, then the own entries of the space, where a later entry takes the place of an earlier one with the same name.
- Q9. `pools()` holds a `Pool` for every entry of `Config::pools()`, with the owner `PoolOwner::Daemon`; then one for every own pool of the parent, with the owner `PoolOwner::Space` of the parent; then one for every own pool of the space, with the owner `PoolOwner::Space` of the space; a later one takes the place of an earlier one with the same name. `limit` is the limit of the entry. So a pool of the daemon is one pool for every space that has no nearer pool of that name, and a pool of a parent is one pool for the parent and for every child that defines none of that name.
- Q10. `notify_failed()` holds the commands of `notify.failed` of the space file when the file names that key, also when the array is empty; otherwise it is `Config::notify_failed()`. `notify_recovered()` likewise. The parent is not looked at.
- Q11. A space without a space file has no own value. A parent has no parent (H2), so Q6, Q8 and Q9 are the order of the concept: the daemon, the parent, the space.

### Paths

- X1. A space file that names `folder` and has `managed_by = "api"` is `ConfigError::Value` with the setting `folder`, the place of the value of `folder`, and `FolderOfApiSpace`.
- X2. The own values of `folder` and of `apps_root`, in this order, may not overlap `Config::data_root()`. The first that does is `ConfigError::Value` with its setting, the place of its value, and `OverlapsDataRoot` with the value and the data root.
- X3. `Config::socket()` may not overlap the own value of `folder` or of `apps_root`, checked in this order after X2: the socket is not that folder, does not lie inside it and does not hold it. The first overlap is `ConfigError::Value` with the setting, the place of its value, and `OverlapsSocket` with the value and the socket.
- X4. Nothing else is compared: not `folder` and `apps_root` with each other, with the spaces root, with the main apps root, or with those of another space. The comparison is exact for the texts and follows no link (130 O1). The path of N6 for a space is inside the spaces root, which 130 O1 and O4 have compared.

### Order and general rules

- Z1. `Spaces::load` reports the first failure of these steps:
  1. The daemon value of `timezone` does not exist (K2): `ConfigError::UnknownTimeZone` with the text.
  2. Listing the folder of the space files (S2).
  3. The space files, one after the other in the byte order of their names (S3). The name is that of S3, without `.toml`: `a.toml` comes before `a-b.toml`, and `Zeta.toml` before `alpha.toml`. For each: its name (S4), reading it and its TOML (S5, S6), then its values (S7). Of several faults of 130 F2 in one file it is not fixed which one is reported.
  4. Listing the spaces root (N2).
  5. The parents (H1 to H3).
- Z2. `Spaces::load` asks this of the file system and nothing else: one listing of the folder of the space files; for every space file the question about its kind and one read of at most `MAX_FILE_BYTES + 1` bytes; one listing of the spaces root; and for an entry of it whose name does not start with `.` at most one question about what it names. It asks `jiff` only about a zone text other than `UTC`: at most once for the daemon value and once for every space file that names a zone. It does not look at whether the folder of a space or an apps root exists, at anything below a space folder, or at the data root. It creates, changes and removes nothing.
- Z3. The crate keeps nothing between two calls. Two calls with equal `Config` values and an unchanged file system give equal results, and a call after a space file was replaced gives the values of the new file. (`jiff` keeps its own copy of the time zone database.)
- Z4. No input makes `Spaces::load` panic: no bytes of a space file, no name of an entry, no `Config` that a load of 130 returned. No space file makes it wait for another process or read more than `MAX_FILE_BYTES + 1` bytes of it.
- Z5. Every message of section 5.4 starts in lower case and has no full stop at its end. The chain of an error that `Spaces::load` returns is one line without a control character, and so is the text of an `IgnoredFolder`.
- Z6. `Spaces::load` reads nothing of the process except what `jiff` reads to find the time zone database: not the environment, the user or the current directory, except that the system resolves a relative path of the main file against that directory (130 P3).

### Workspace

- Y1. `scripts/check.sh` passes in the task worktree.
- Y2. The frozen acceptance tests of 130 are unchanged and pass: `git diff --exit-code main -- tests/acceptance/tests/config_main` shows nothing, and `cargo test -p pero-acceptance --test config_main` passes.
- Y3. The manifest of the crate is that of section 8, and `Cargo.lock` changes as section 3 says.
- Y4. The branch changes only files that section 9 lists.
- Y5. 130 W4 holds for every file below `crates/pero-config/src`, the new ones too: no line other than a comment line names `env::var`, `env::home_dir`, `env::current_dir`, `env::set_var`, `env::remove_var` or `target_os`. A frozen test of 130 checks it.
- Y6. Every public item has a documentation comment with the meaning that section 5 gives it.

## 7. Examples

A main file `/etc/pero/pero.toml` with the text MAIN after four lines that set the three roots to `/srv/pero/spaces`, `/srv/pero/apps` and `/var/lib/pero` and the socket to `/run/pero/pero.sock`; the space files `/etc/pero/spaces.d/prod.toml` and `/etc/pero/spaces.d/dev.toml` with the texts PROD and DEV; and the folders `prod` and `other` in the spaces root. `Spaces::load` gives three spaces and nothing ignored:

| | `dev` | `other` | `prod` |
| --- | --- | --- | --- |
| `file()` | `/etc/pero/spaces.d/dev.toml` | `None` | `/etc/pero/spaces.d/prod.toml` |
| `managed_by()` | `Api` | `Folder` | `Folder` |
| `parent()` | `prod` | `None` | `None` |
| `folder()` | `None` | `/srv/pero/spaces/other` | `/srv/pero/spaces/prod` |
| `apps_roots()` | `/srv/pero/apps` | `/srv/pero/apps` | `/srv/prod/apps`, `/srv/pero/apps` |
| `timezone()` | `America/New_York` | `Europe/Berlin` | `America/New_York` |
| `schedules_on()` | `false` | `false` | `true` |
| `vars()` | `BUCKET=test`, `REGION=eu`, `TEAM=data` | `BUCKET=main`, `REGION=eu` | `BUCKET=prod`, `REGION=eu`, `TEAM=data` |
| `pools()` | `browsers`: `dev`, 1; `db`: `prod`, 2; `net`: daemon, 8 | `db`: daemon, 4; `net`: daemon, 8 | `browsers`: `prod`, 2; `db`: `prod`, 2; `net`: daemon, 8 |
| `notify_failed()` | `./slack.sh failed` | `./slack.sh failed` | `./page.sh` |
| `notify_recovered()` | `echo recovered` | `echo recovered` | `echo recovered` |

`dev` takes the zone, two variables and the pool `db` from its parent, and the schedule default and the notifications from the main file. The pool `db` of `prod` is one pool with two places for `prod` and `dev` together; the pool `db` of the daemon is another pool, with four places, for `other`; and `browsers` are two pools, one of `prod` and one of `dev`.

The chains of some errors, each on one line:

```text
the name of the space file /etc/pero/spaces.d/Prod.toml is not the name of a space followed by .toml: the space name "Prod" has the character 'P' at position 0: a name is made of a to z, 0 to 9, '-' and '_', and starts with a letter or a digit
the space file /etc/pero/spaces.d/system.toml is for the space system, which is built in and has no space file
the configuration file /etc/pero/spaces.d/dev.toml is not valid at line 1, column 1: unknown field `socket`, expected one of `managed_by`, …
the setting parent is not valid in the configuration file /etc/pero/spaces.d/dev.toml, line 2, column 10: there is no space "prdo"
the setting parent is not valid in the configuration file /etc/pero/spaces.d/dev.toml, line 2, column 10: the space "prod" has a parent itself, "base", and a parent cannot have a parent
the setting folder is not valid in the configuration file /etc/pero/spaces.d/prod.toml, line 1, column 10: "/var/lib/pero/prod" and the data root /var/lib/pero overlap: neither may be the other or lie inside it
the setting timezone is not valid in the configuration file /etc/pero/spaces.d/prod.toml, line 2, column 12: the time zone "Europe/Berlinn" is not in the time zone database of the system
the setting vars is not valid in the configuration file /etc/pero/pero.toml, line 8, column 1: the variable name "region" has the character 'r' at position 0: such a name is made of A to Z, 0 to 9 and '_', and starts with a letter
the setting notify is not valid in the configuration file /etc/pero/pero.toml, line 14, column 11: the timeout "0s" is zero
the setting schedules_on is not valid in the environment variable PERO_DAEMON_SCHEDULES_ON: "yes" is not true or false
the setting timezone names the time zone "Mars/Olympus", which is not in the time zone database of the system
cannot read the spaces root /srv/pero/spaces: Not a directory (os error 20)
```

The text of an ignored folder: `/srv/pero/spaces/Docs in the spaces root is ignored: its name is not the name of a space`.

## 8. Dependencies

No crate is new to the workspace, and no package is new to `Cargo.lock`. `crates/pero-config/Cargo.toml` gets one line under `[dependencies]`, in alphabetical order:

```toml
jiff = { workspace = true }
```

| Dependency | Why |
| --- | --- |
| `jiff` | Asking whether a time zone exists (K2), with the workspace features `std` and `tzdb-zoneinfo`. `CLAUDE.md`, “Time”, makes it the one library for time zones; the daemon links it in any case, for the schedule. Measured on macOS with a scratch program: the first question of a process costs about 1 ms, because `jiff` lists the names of the time zone database once; every further one costs less than 0.5 ms. Only `Spaces::load` asks, so a client command pays nothing, and a daemon whose zones are all `UTC` pays nothing either. |

The crate still does not depend on Tokio, `pero-platform`, `clap` or `log`. The other dependencies are those of 130.

## 9. Files this task may touch

- `crates/pero-config/Cargo.toml`, `crates/pero-config/src/**`, `crates/pero-config/tests/**`.
- `Cargo.lock`, by the one line of section 3.
- By the acceptance test author only: `tests/acceptance/tests/config_spaces/**`. `tests/acceptance/tests/config_main/**`, `tests/acceptance/Cargo.toml` and the harness in `tests/acceptance/src/` are not touched.
- `docs/open-questions.md`, `tasks/131-config-spaces/**`.

Nothing else.

## 10. Split and notes for other tasks

### Split

The board line does not fit one pull request. What is read once, when the daemon starts, stays here. What asks the file system again and again while the daemon runs is a task of its own. The estimate for this task after the split: about 900 lines of product code and 300 lines of unit tests in one crate, and about 2 000 lines of acceptance tests for 72 cases, which is a little more than 130 was. The throwaway implementation of this design (`notes.md`) added 760 lines to the 1 567 of the crate, without documentation comments. With the scan and the lookup it would be about 1 300 lines of product code and more than 100 acceptance cases.

| Id | Part | Scope | Depends on |
| --- | --- | --- | --- |
| 134-config-sources | Config and spaces, crate `pero-config` | The sources of a space folder and their workflow files, each with its path and the root of its source (016 B38), as the scan that the reload and the periodic check call; and the lookup of a working directory: `./` against the source root, everything else through `Space::apps_roots()` in their order, with the path that was found | 131 |

Changes of other rows that follow:

- 200-engine-core and 220-preflight-layers get 134 in “Depends on”: both turn a working directory into a path, and 220 needs the root of a source. 222 reaches 134 through 221 and 220.
- 134 touches files of its own and `src/lib.rs` by export lines only, and it needs nothing of 132 or 133. The rule of the board that tasks of one crate run one at a time is kept when 134 runs right after 131 or after 132; behind 133 it would wait for 140 and hold back 200.
- The board line of 131 loses “sources” and keeps “apps root override and search order” as data.

The intended design of 134, as advice to its designer, who decides:

- `scan(folder: &str)` takes `Space::folder()`. When the folder holds a folder `pero`, the space folder is the one source. Otherwise every direct subfolder that holds a folder `pero` is a source. So no source lies inside another source of the same space. Links are followed; a name that starts with `.` is passed over.
- A workflow file is a regular file directly in `pero/` whose name ends with `.yaml` or `.yml` and does not start with `.`; subfolders of `pero/` are not read. The name of the file need not be the name of the workflow: the name is the field `name` of the YAML, and 016 B39 already says what several files with one name give. This is the intended answer to 011 A22.
- The paths are joined as texts and are not resolved, and the result is in the byte order of the paths, so that a reload does not depend on the order of the listing (016 B39).
- A space folder that does not exist or cannot be read is an error and never an empty result: an empty result would make the reload remove every workflow of the space (016 B39, step 4). A folder that exists and holds no source is an empty result.
- The lookup of a working directory: without one, the first apps root; one that starts with `./` lies below the source root; any other is looked for in the apps roots in their order, and the first in which the folder exists wins. An absolute path, a `..` component, a control character and the empty text are refused.

### Notes for other tasks

The main session passes these on.

- **Every later task of this crate (132, 133, 134).** Add your keys to the private types of the main file and of a space file, your methods to `Config` and `Space` or types of your own, and your variants to `ConfigError` and `ValueError`; keep the signatures of section 5. Put your checks of a space file after X3 in S7, and what needs every file after H3 in Z1. The frozen tests of this task use these as names that the first version does not know, so none of you defines them: in a space file the keys `timezon`, `Parent`, `managed-by`, `format` and `tokens`, and the nine keys of the main file that S5 lists; in the main file the keys `parent`, `managed_by` and `folder`; in `notify` the key `stalled`, and in a command the key `retries`; and the variables `PERO_DAEMON_VARS`, `PERO_DAEMON_POOLS`, `PERO_DAEMON_NOTIFY`, `PERO_DAEMON_PARENT`, `PERO_DAEMON_MANAGED_BY` and `PERO_DAEMON_FOLDER`. No frozen test uses a name for secrets or for access as an unknown one. The frozen tests never match an error enum exhaustively and never count the rows of `SETTINGS`.
- **132.** The key that names the secrets file is a key of a space file, a path of 130 V2, checked against the data root and the socket as X2 and X3 do. `Space::parent()` gives the space whose secrets are inherited. A default notification names its secrets as `SecretName` (K6); this task does not look at whether they exist, and a command of the main file runs in every space, so its secrets must exist in each. Whether a secrets file that changes is read again without a restart is yours to say; the space files are not (D21).
- **133.** The access key of a space file and the administrators key of the main file are yours; until then both are unknown and refused. A change of them takes effect at the next start of the daemon, as every change of the configuration does (D21): taking access away needs a restart, and `docs/open-questions.md` marks this for the person. A space that has only a folder has no file and so no access key; say who reaches it. The frozen tests of 020 need the user of the daemon to be a member of the space `demo`, which is such a space.
- **140.** Nothing new: you read no file. The mapping reaches you as a value that 133 builds.
- **150.** A `SpaceStatus` (016 B37) is built from a `Space`: `space` is `name()`, `managed_by`, `parent` and `schedules_on` are the methods of the same names, `timezone` is `timezone()`, and `pools` has the names of `pools()` with the limit of each. `SpaceVarsResponse.vars` is `vars()` (016 B43). A space that is not in `Spaces` does not exist for the API.
- **200, 202.** The environment of a step gets `PERO_VAR_` plus the name for every entry of `Space::vars()`; an empty value is passed as an empty value. `Space::apps_roots()` is the search order, for the lookup of 134. The default notifications are `notify_failed()` and `notify_recovered()`, to be extended or replaced by `Workflow::notify_mode()`; every such `Hook` has a timeout, so `Workflow::hook_timeout` is not needed for it. The gate on reload sends `notify_failed()` of the space (222). What a `workdir` that starts with `./` means for a default notification is yours to say, with 134.
- **210.** `Space::timezone()` is the zone of a schedule that names none. It exists: `Spaces::load` asked `jiff`, and `jiff::tz::TimeZone::get` with the same text returns it. `Space::schedules_on()` is the value that 016 B23 passes to `WorkflowSummary::new`.
- **211.** One counter for every pool, keyed by `(PoolOwner, PoolName)`: the pools of the daemon are `Config::pools()`, and the pools of a space are the entries of its `pools()` whose owner is that space. A step that names the pool `p` in the space `s` takes a place in `s.pools()[p]`; a name that is not there is refused by layer 2 of the check (016 B37). The numbers of 016 B36 are those of the one pool, whichever space asks.
- **212.** After a restart an active run can belong to a space that is no longer configured. This crate keeps nothing about such a space; its files in the data root are untouched. What becomes of the run is yours to say.
- **220.** `Space::pools()` is the set of pool names that a step may name, and `Space::vars()` the set of variables. The commands of the default notifications are checked by nobody when the configuration is read: whether their working directories and programs exist is a check of layer 2, for the notifications that a workflow ends up with.
- **221, 222.** The set of spaces and every value of a space are fixed while the daemon runs (D21): hold the `Spaces` that 300 gives you and read no configuration. For a folder-managed space, `Space::folder()` is the folder that 134 scans. A change of the management mode comes with a restart. From `folder` to `api`: the accepted workflows stay as they are and are from then on changed by apply and delete only; nothing is converted, because in an API-managed space the accepted copy is the workflow file (111). From `api` to `folder`: a reload deals with a record without `source_file` as 016 B39 says for a record that has no file: a file with the same name and the same bytes becomes the file of the record, one with other bytes is the next version, and a workflow that no file names is removed, with a `removed` entry that has no `file`, unless the reload rejected a file in layer 1 or a path that it could not read in that space: then the workflow stays until a reload rejects none. (Text of 030: 016 B38 to B40 cover such a record from the merge of 030; the sentence was “the first reload treats a record without `source_file` as a record whose file is none of the files of this reload, and 016 B39 does the rest: … and a workflow that no file names is removed.”) A space that leaves the configuration keeps its files in the data root, and they are found again when it comes back.
- **231.** `Spaces` does not hold the system space, and the name is free: no file and no folder can take it, and `SYSTEM_SPACE` is its name. How the space enters, with which values (the daemon values are the natural ones) and whether it may have a space file later, is yours to design; what must change in this crate is a small task of this crate.
- **232, 302.** A change of the main file, of a space file or of the folders of the spaces root takes effect when the daemon is restarted; running steps survive the restart. Say so where a person reads it. `pero install` may create the folder `spaces.d` next to the main file that it writes.
- **102.** The zone of a workflow is checked by you. The rule of this task is K2: `UTC`, or a zone that `jiff::tz::TimeZone::get` finds and that has a name.
- **300.** Call `Config::load` and then `Spaces::load(&config)` before the daemon accepts a connection; fail the start on an error of either, with the chain on one line; write every entry of `ignored()` to the log at the level `warn`. Give the `Spaces` to the parts as a value that does not change.
  - **Folders that are one folder.** This crate compares texts: X2 and X3 for the folders of a space file, 130 O1 and O4 for the roots. That is exact for the texts and blind to links and, on a volume that ignores upper and lower case, to names that differ only by case. So compare the canonical paths at the start, by the same rules, for the data root and the socket against: the spaces root, the main apps root, every `Space::folder()` that is `Some`, and every entry of every `Space::apps_roots()`. Do it before the data root is created: for a path that does not exist yet, take the canonical path of its deepest folder that exists and add the rest. A folder of a space that does not exist at the start is compared in the same way. A daemon that finds an overlap does not start.

## 11. Assumptions

Each is recorded in `docs/open-questions.md` under `## 131-config-spaces`.

- A1. The space files lie in `spaces.d` next to the main file, found from the text of its path. Without a main file there are none.
- A2. The file of a space is its name and `.toml`. Other entries of the folder are passed over without a word.
- A3. The keys of a space file are `managed_by`, `parent`, `folder`, `apps_root`, `timezone`, `schedules_on`, `vars`, `pools` and `notify`.
- A4. The main file gives a default for `timezone`, `schedules_on`, `vars`, `pools` and `notify`, under the same names; the first two have a variable, the tables have none. The management mode has no default for all spaces.
- A5. A fault of a space file fails the load; a folder of the spaces root that cannot be a space is ignored and reported.
- A6. A space exists when it has a space file or a folder of the spaces root. A space file without a folder is no error.
- A7. A space is registered with an explicit path by the key `folder` of its space file.
- A8. The name `system` is reserved: no space file, no folder and no parent of that name.
- A9. A pool of the main file is one pool of the daemon, shared by every space that has no nearer pool of that name. A child may define a pool with the name of a pool of its parent and then has a pool of its own.
- A10. The value of a variable is any text without a control character, the empty text included.
- A11. A time zone must exist in the time zone database of the system when the daemon starts; the two loads of 130 check only its text. The lookup is that of `jiff`, which does not look at upper and lower case. `Etc/Unknown` is refused.
- A12. Schedules are on by default, in every space that does not say otherwise and whose main file does not, a child included. The schedule default is not inherited from the parent. (That the notifications are not inherited is the concept’s own sentence.)
- A13. A default notification must name its timeout. A space file replaces the commands of the main file for each event that it names.
- A14. The folder and the apps root of a space are compared, as texts, with the data root and the socket only. Two spaces may name one folder.
- A15. The configuration is read once, at the start of the daemon. Every change of it takes a restart.
- A16. A change of the management mode converts nothing; the rules of the reload do the rest.
- A17. A space file has no format version, and no variable overrides a value of it.
