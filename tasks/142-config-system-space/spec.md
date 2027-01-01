# 142-config-system-space: the built-in system space as a `Space` of `Spaces`

Design iteration 1. Crate: `pero-config` (part “Config and spaces” of the build plan).

The row of the board: “the built-in system space as a `Space` of `Spaces` in `pero-config`: a way for the daemon to add it after `Spaces::load`, with the variables that the daemon passes and the two lists of default notification commands that the daemon passes (R1, R7), and the values of section 8 of `tasks/231-ops-system-space/spec.md` as the approved design of 231 has them.” It depends on 131 and 133, which are merged; 231 is merged too. 300 depends on this task.

The input is section 8 of `tasks/231-ops-system-space/spec.md`, the statements R1 to R8. They are quoted here by their numbers and are not reopened: which variables and which notification commands the system space is given is decided and tested by 231 (`system_vars`, `system_notify`), and this task holds no rule of its own about that.

## 1. Scope

In scope, all of it in `pero-config`:

- `Spaces::add_system`: the one call with which the daemon adds the built-in system space to the `Spaces` that `Spaces::load` returned (section 4).
- `SystemValues`: the three values that the daemon passes: the variables as pairs, and the two lists of default notification commands.
- `SystemSpaceError` and `SystemCommandError`: why an addition is refused.
- The values of the system space as the existing methods of `Space` return them (section 5.2).
- The documentation of the crate, of `Spaces` and of `Space::managed_by`, which today say that a space comes from a space file or a folder.

Out of scope:

- What the system space is given: `pero_ops::system_vars` and `pero_ops::system_notify` (231, merged).
- The calls at the start of the daemon, its log lines and what it does on an error: 300. Section 6 says exactly what 300 does with this task.
- The built-in definition in the store: `pero_ops::ensure_built_in` (231, merged).
- Any change of `Spaces::load`, of the reserved name, of `EnvFileSecrets`, of the access data of 133, of an existing error type, of `pero-access`, `pero-preflight`, `pero-engine`, `pero-ops` or the contracts. Section 5.5 shows that none is needed.
- A space file, a secrets file or a parent for the system space. 231 lays that choice before the person (its assumption A3, choice (b)); nothing is built for it.
- Reading the configuration again while the daemon runs: nobody builds it in the first version (131, D21). Section 3, D14 says what holds if a later task does.
- Everything of the second and third waves. `docs/later.md` names one more system workflow, the backup; it would be one more workflow of the same space and needs nothing of this interface beyond what it has.

## 2. What is merged and what this design rests on

- `Spaces::load` never returns a space named `system`: a space file `system.toml` is refused, a folder `system` of the spaces root is ignored, and `parent = "system"` is refused (131, D11, S4, N4, K8). `Space` has private fields and no public constructor, so no other crate can build one. 131 left the way in to “a small task of this crate” (its note for 231).
- A space of `Spaces` is read by these parts, through these methods and no others:
  - the engine (200): `Spaces::get`, then `vars()` and `apps_roots()`; a space that `get` does not find is `StartRunError::UnknownSpace`;
  - the preflight check and apply (220, 221): `name()`, `managed_by()`, `vars()`, `pools()`, `apps_roots()`, `notify_failed()` and `notify_recovered()`, through `CheckEnvironment::of` and `TargetSpace::of`, which both take a `Config` and a `Space`;
  - the secret provider (132): `EnvFileSecrets::new` copies the name, `secrets_file()` and `parent()` of every space of `all()` when it is built;
  - the access map (140), built by the daemon from `name()` and `access()` of every space of `all()` and from `Config::administrators()` (133, section 10);
  - the engine task that runs notifications (202, in code review): `notify_failed()` and `notify_recovered()`;
  - not built yet: the reload (222), which scans the `folder()` of a folder-managed space, and the scheduler (210 to 212), which reads `timezone()` and `schedules_on()`.
- The access map gives a space without grants to the administrators and to the owners of the daemon, and answers everybody else `NotVisible` (133, D9; 140, D17).
- `pero_ops::system_vars` returns pairs of `String`, every key a `VarName`, every key once, no value with a control character (231, V2 and V4). `pero_ops::system_notify` returns commands of `Config::notify_failed()` or `Config::notify_recovered()` unchanged, so each has the form of 131, K6: a `run` that is not empty, a `workdir` that is absent or a text without a control character, and a timeout that is not zero.
- A `SpaceName` is built from text with `SpaceName::new`, which can fail; the code rules allow no `expect` outside tests.
- `pero_contracts::state::CommandList` names the two notification lists, `NotifyFailed` and `NotifyRecovered`, and writes them `notify_failed` and `notify_recovered`.

## 3. Decisions

| # | Decision | Follows from |
| --- | --- | --- |
| D1 | **A method of `Spaces` that changes the value in place: `add_system(&mut self, name, config, values)`.** `Spaces::load` stays as it is, in signature and in every answer. The daemon calls the method once on the value that the load returned, before anything is built from it. In place, so that a refused call leaves the `Spaces` as it was and the caller loses nothing. Assumption A1. | 231, R1 (“The daemon can add the system space to a loaded `Spaces`”, “`Spaces::load` stays as it is, so the frozen tests of 131 hold”); 131, note for 231 |
| D2 | **The caller passes the name, and every name but `system` is refused.** A name is built with a function that can fail, so a function that built it itself would carry an error that cannot happen and that no test reaches. The daemon builds the name once and needs it again for `ensure_built_in`. The refusal of another name is what makes the sentence “this call adds the system space and nothing else” a statement that a test holds. | `CLAUDE.md`, code rules (no `expect`; typed errors); 231, D16, where `ensure_built_in` takes its names for the same reason |
| D3 | **The three values travel in one struct with named fields, `SystemValues`.** Two lists of the same type next to each other are easy to swap in a call; a field name is not. The variables are `Vec<(String, String)>`, the type of `SystemVars::pairs`, so the daemon moves them in. `SystemValues::default()` is “no variables and no default notification”, which is what the daemon passes when `system_vars` refused (231, section 7, step 2). | 231, R1, R4, R7; 231, section 5.2 |
| D4 | **The values of the daemon come from a `Config` that the caller passes: the apps root, the time zone and the pools.** A `Spaces` does not keep the configuration that it was loaded from, and this task does not make it keep one: nothing is added to what an idle daemon holds, and `Spaces` compares as before. The daemon has one `Config` and passes it to both calls, as it passes it to `TargetSpace::of` and `CheckEnvironment::of` next to a `Space`. | 231, R5; `CLAUDE.md`, lightness budget; the shape of `TargetSpace::of(&Config, &Space)` (221) |
| D5 | **The values of the space are those of 231, R2 to R8, and each has exactly one origin** (section 5.2): the name, the mode `api`, no file, no folder, no parent, no secrets file and no access are fixed; the variables and the two lists are the values passed; the apps root, the zone and the pools are those of `config`; schedules are on. Nothing else of the configuration reaches the space: not `[vars]`, not `[notify]`, not `schedules_on`, not `[administrators]`. The main file’s variables and commands are already among the values passed, as far as 231 lets them through. | 231, R2 to R8, D12, D18, A2; concept, “Cleanup and retention” (“A built-in, API-managed space named system”) |
| D6 | **The variables are checked as the variables of a space file are, and a key may come once.** A key that `VarName::new` refuses, a key that an earlier pair has, and a value with a control character are refused, in the order of the pairs. The empty text is a value. | 231, R1; 131, K4 |
| D7 | **A default notification command is checked for the form that a command of the configuration has, and for nothing else.** A `run` that is empty, a `workdir` that is empty or holds a control character, and a timeout that is absent or zero are refused. So every `Space` of a `Spaces` keeps what 131, K6 gives the parts that read the lists: a command that can be started, with a timeout. A secret that a command names is not looked at: whether the system space takes such a command is the rule of 231 (`system_notify`), and a test of 231 builds such a space by hand. What passes is stored exactly as it was passed. Assumption A2. | 131, K6; 231, R7 and the sentence of its section 8 (“holds no rule of its own about what the system space is given”); 202 (in code review), which rests on it for the timeout of an entry: “No accepted workflow and no loaded space gives `None`” |
| D8 | **The time zone of `config` is asked as `Spaces::load` asks it.** The zone is the one value of a `Config` that `Config::load` does not check to its end: whether it exists is asked by `Spaces::load` (131, D16, K2). `add_system` takes a `Config` of its own, so it asks too, by the same rule: `UTC` is never looked up, every other text is asked of `jiff` once. Every `Space::timezone()` of a `Spaces` then names a zone that existed when the space was made, whatever `Config` a caller passes. In the daemon the answer is always yes, because `Spaces::load` asked the same question of the same value a moment earlier. From this task on the sentence of 131, K2 that only `Spaces::load` asks reads “`Spaces::load` and `Spaces::add_system`”; the two loads of 130 still ask nothing. Assumption A3. | 131, D16, K2, Z2 |
| D9 | **The system space is added once.** A second call on a `Spaces` that holds it is refused and changes nothing. There is no call that removes or replaces it: the set of spaces does not change while the daemon runs (131, D21). Assumption A4. | 131, D21; the simplest rule |
| D10 | **A refused call changes nothing**, and the checks have one order, so that the first failure is the same for every caller (section 5.3). | 131, Z1, which gives `Spaces::load` one order for the same reason |
| D11 | **The name stays reserved everywhere else.** Nothing of `Spaces::load` changes: a space file `system.toml` is `ConfigError::ReservedSpace`, a folder `system` of the spaces root is ignored with `IgnoredReason::Reserved`, and `parent = "system"` is `ValueError::SystemParent`. The system space has no parent, so it is nobody’s child, and the last refusal means that it is nobody’s parent. The only way a `Spaces` comes to hold the name is an `Ok` of `add_system`. | 131, D11, S4, N4, K8; 133, S11; 231, D2, R3 |
| D12 | **Who reaches the space is said by its empty access, and by nothing new.** `access()` is empty, so the conversion of 133 gives the space no grant, and the merged rule does the rest: administrators and owners have the level `administrator` there, everybody else does not see it. `pero-access` does not change, and no task is proposed for it. | Concept, “Cleanup and retention” (“Only an administrator can see and change the system space”); 133, D9; 140, D17; 231, D3 |
| D13 | **No secrets.** The space has no secrets file and no parent, so a provider built from the `Spaces` knows it and has no name for it. The provider copies what it needs when it is built, so it is built after the addition. | 231, R8, A3; 132, D1 |
| D14 | **The system space lasts as long as its `Spaces`, and a new `Spaces` gets it by the same call.** No task reads the configuration again while the daemon runs, and `daemon_reload` is about workflow files: it scans the folder of a folder-managed space, and the system space has none. If a later task ever builds a `Spaces` anew, whoever calls `Spaces::load` calls `add_system` on the result before it takes the place of the old value, with `system_vars` and `system_notify` of the configuration it loads from. This task offers what that needs: a call that depends on its arguments alone and keeps nothing. Assumption A5. | 131, D21; 231, section 7 (“it adds the system space again in the same way”) |
| D15 | **At the start of the daemon the addition stands directly behind `Spaces::load` and in front of everything that is built from the spaces**: the secret provider, the access map, and the value that the engine, the scheduler and the API share. All of it is before the bind and reads only (section 6). | 231, section 7, step 4; 020, D14 |
| D16 | **The addition costs a start a few copies and an idle daemon one `Space`.** No file is read and no folder is listed. Section 8 has the list. | `CLAUDE.md`, lightness budget |
| D17 | **The errors are two new types in a new module; no existing error type gains a variant.** A `match` of another crate or of a frozen test over `ConfigError`, `ValueError` or `SecretsError` goes on compiling, and the new code keeps out of the files that task 138 changes (section 10). | `CLAUDE.md`, “Errors” (“a new variant should break every `match` that has to handle it”: here no `match` has to) |
| D18 | **No new dependency.** The list of a refused command is named with `pero_contracts::state::CommandList`; `pero-contracts`, `jiff` and `thiserror` are dependencies of the crate already. | `CLAUDE.md`, “Dependencies” |
| D19 | **No split.** One method, three small types, their tests and one acceptance target (section 11). | `CLAUDE.md` (“A task fits one pull request”) |

**Why not a `Spaces` that remembers its configuration.** The other shape would be `add_system(&mut self, name, values)`, with the apps root, the zone and the pools kept inside `Spaces` since the load. A caller could then not pass a second configuration, and D8 would need no question. It is not taken: it changes what `Spaces::load` returns (a value with one more member, which compares differently), which R1 asks to leave alone, and it makes every daemon keep a copy of values that only one call reads. With D4 and D8 the second configuration is harmless: the space gets the values of the `Config` that was passed, and its zone exists.

**Why not a function that returns a new `Spaces`.** `Spaces::with_system(self, …)` would take the loaded value and return it with one space more. On a refusal the caller would have lost its spaces, or the error would have to carry them back. The daemon must go on without the system space when the addition is refused (231, D15), so it needs the value it had.

## 4. Interface

Everything below is exported from the root of `pero-config`; the crate keeps no public module. `Config`, `Spaces` and `Space` are the merged types.

```rust
/// What the daemon gives the built-in system space.
///
/// `SystemValues::default()` is no variable and no default notification command.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SystemValues {
    /// The variables: the key of each, without `PERO_VAR_`, and its value.
    pub vars: Vec<(String, String)>,
    /// The default notification commands for a failure, in their order.
    pub notify_failed: Vec<pero_contracts::workflow::Hook>,
    /// The default notification commands for a recovery, in their order.
    pub notify_recovered: Vec<pero_contracts::workflow::Hook>,
}

impl Spaces {
    /// Adds the built-in system space, with these values and the values of the daemon
    /// that `config` holds.
    ///
    /// `name` is `SYSTEM_SPACE` as a space name. `config` is the configuration that these
    /// spaces were loaded from. On an error the spaces are as before the call.
    pub fn add_system(
        &mut self,
        name: &pero_contracts::SpaceName,
        config: &Config,
        values: &SystemValues,
    ) -> Result<(), SystemSpaceError>;
}

/// Why the system space is not added. A place is counted from 0.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SystemSpaceError {
    /// The name is not `system`.
    #[error("the built-in space has the name system, and not {name}")]
    NotSystem {
        /// The name that was passed.
        name: pero_contracts::SpaceName,
    },
    /// The spaces hold the system space already.
    #[error("the spaces already hold the built-in space system")]
    AlreadyAdded,
    /// The time zone of the configuration does not exist.
    #[error(
        "the setting timezone names the time zone {value:?}, which is not in the time zone database of the system"
    )]
    UnknownTimeZone {
        /// The whole value.
        value: String,
    },
    /// A key is no variable name.
    #[error("the key of the variable at place {place} of the system space is not a variable name")]
    VarKey {
        /// The place of the pair.
        place: usize,
        /// Why the key is no variable name: the error of `VarName::new`.
        #[source]
        source: pero_contracts::workflow::EnvNameError,
    },
    /// A key comes a second time.
    #[error(
        "the variable {key} of the system space is given twice, at the places {first} and {place}"
    )]
    VarTwice {
        /// The key.
        key: pero_contracts::workflow::VarName,
        /// The place of the first pair with the key.
        first: usize,
        /// The place of the pair that repeats it.
        place: usize,
    },
    /// A value holds a control character.
    #[error(
        "the value {value:?} of the variable {key} of the system space, at place {place}, holds a control character"
    )]
    VarValue {
        /// The key.
        key: pero_contracts::workflow::VarName,
        /// The place of the pair.
        place: usize,
        /// The whole value.
        value: String,
    },
    /// A default notification command has not the form of one.
    #[error(
        "the default notification command at place {place} of the list {list} of the system space is not valid"
    )]
    Command {
        /// The list: `CommandList::NotifyFailed` or `CommandList::NotifyRecovered`.
        list: pero_contracts::state::CommandList,
        /// The place of the command in its list.
        place: usize,
        /// Why the command is refused.
        #[source]
        source: SystemCommandError,
    },
}

/// Why a default notification command of the system space is refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SystemCommandError {
    /// `run` is the empty text.
    #[error("the command is empty")]
    EmptyRun,
    /// `workdir` is the empty text.
    #[error("the working directory is empty")]
    EmptyWorkdir,
    /// `workdir` holds a control character.
    #[error("the working directory {value:?} holds a control character")]
    WorkdirControlCharacter {
        /// The whole value.
        value: String,
    },
    /// `timeout` is absent.
    #[error("the command has no timeout")]
    NoTimeout,
    /// `timeout` is a duration of zero.
    #[error("the timeout is zero")]
    ZeroTimeout,
}
```

`add_system` is a plain synchronous function, as the loads of the crate are.

The chains of five refusals, as the prototype printed them (section 13); a chain is the message of the error and of every source, joined by a colon and a space:

```text
the built-in space has the name system, and not ops
the key of the variable at place 1 of the system space is not a variable name: the variable name "bad" has the character 'b' at position 0: such a name is made of A to Z, 0 to 9 and '_', and starts with a letter
the variable A of the system space is given twice, at the places 0 and 2
the value "x\ty" of the variable B of the system space, at place 1, holds a control character
the default notification command at place 0 of the list notify_failed of the system space is not valid: the command has no timeout
```

The text of an `EnvNameError` is that of the contracts and no part of this interface.

## 5. Behaviour

`S` is a `Spaces` that `Spaces::load` returned, `name` the first argument, `config` the second and `values` the third. “The system space” is the space that `S.get(name)` returns after a call that returned `Ok`.

### 5.1 The addition

- A1. A call with the name `system`, on an `S` that does not hold the system space, with a `config` whose time zone exists (C4) and with values that pass C5 to C8, returns `Ok(())`. Afterwards `S` holds exactly one space more.
- A2. Afterwards `S.get(name)` returns the system space, for every `SpaceName` whose text is `pero_config::SYSTEM_SPACE`. `S.all()` holds every space in the byte order of the names, the system space at its place: behind `sys` and `syste`, in front of `system-2`, `system_x` and `systems`. `get` goes on finding every other space (231, R2).
- A3. Nothing else of `S` changes: for every space that `S` held, `get` returns a value equal to the one before the call, and `files_folder()` and `ignored()` are equal to their values before it.
- A4. Two `Spaces` that were equal and get the same addition are equal. A `Spaces` with the system space is not equal to the one without it, and two that differ in one value of their system spaces are not equal. A clone holds the system space.
- A5. A call that returns an error leaves `S` equal to its value before the call.
- A6. On an `S` that holds the system space, every call with the name `system` returns `AlreadyAdded`, whatever `config` and `values` are, and changes nothing.
- A7. The answer and the space depend on `S` and the three arguments alone, and on the time zone database for a zone other than `UTC`. The crate keeps nothing between two calls: a `Spaces::load` after an addition returns no system space.

### 5.2 The values

For the system space, after an `Ok`:

- V1. `name()` is equal to `name`. `file()` is `None`. `managed_by()` is `ManagedBy::Api`. `parent()` is `None`. `folder()` is `None`. `secrets_file()` is `None`. `access()` is empty (231, R3).
- V2. `vars()` holds exactly one entry for every pair of `values.vars`: the key as a `VarName` and the value as it was passed, byte for byte, also the empty text, a text with spaces, with `$`, with quotes or with `/`. The order of the pairs does not matter for the result. No entry of `config.vars()` is in it unless a pair holds it, and then with the value of the pair (231, R4).
- V3. `apps_roots()` holds one text, `config.apps_root()`, as the configuration has it (231, R5).
- V4. `timezone()` is `config.timezone()` (231, R5).
- V5. `pools()` holds one entry for every entry of `config.pools()`, under its name, equal to `Pool { owner: PoolOwner::Daemon, limit }` with the limit of that entry, and no other. So for a pool of the daemon the system space sees the same pool as a space without a space file does (131, Q9; 231, R5).
- V6. `schedules_on()` is `true`, whatever `config.schedules_on()` is (231, R6).
- V7. `notify_failed()` is equal to `values.notify_failed`: the same commands in the same order, each equal in its four members, also a command that names secrets and a command that comes twice. `notify_recovered()` is equal to `values.notify_recovered`. No command of `config.notify_failed()` or `config.notify_recovered()` is in either unless the values hold it (231, R7).
- V8. With `SystemValues::default()` the space has no variable and no default notification command, whatever the main file holds.
- V9. V3 to V5 read the `config` of the call, also when it is not the configuration that `S` was loaded from; the function does not compare the two. The spaces that `S` held keep the values of their load.

What a caller reads, by topic:

| Topic | Method of `Space` | Value | Origin |
| --- | --- | --- | --- |
| Name | `name()` | `system` | The name passed, which is checked (C2) |
| Management mode | `managed_by()` | `ManagedBy::Api` | Fixed: the concept |
| Space file | `file()` | `None` | Fixed: the name can have no file (131, S4) |
| Sources | `folder()` | `None` | Fixed: an API-managed space keeps its workflow files in the data root, so there is no folder to scan and no source; a workflow of the space has a source root only when `pero apply` sent one |
| Apps root | `apps_roots()` | The main apps root alone | `config.apps_root()`; the space has no apps root of its own |
| Parent and inheritance | `parent()` | `None` | Fixed. Nothing is inherited from a space, and no space inherits from this one (131, K8) |
| Variables | `vars()` | The pairs | `values.vars` alone |
| Secrets | `secrets_file()` | `None` | Fixed: no secrets (X1) |
| Notification defaults | `notify_failed()`, `notify_recovered()` | The two lists | `values` alone |
| Pools | `pools()` | The pools of the daemon | `config.pools()`. The limit on concurrent steps of the daemon is no value of a space |
| Schedule default | `schedules_on()` | `true` | Fixed: 231, A2 |
| Zone of a schedule that names none | `timezone()` | The zone of the daemon | `config.timezone()` |
| Access | `access()` | Empty | Fixed: administrators and owners only (X2) |

Four statements that 131 makes for every space of a load do not describe this space, and each is replaced by a statement above: Q2 (`managed_by()` without an own value is `Folder`; here V1), Q7 (`schedules_on()` without an own value is the daemon value; here V6), Q8 (`vars()` holds the entries of `Config::vars()`; here V2) and Q10 (the two lists are those of the main file unless the space file names the key; here V7). Q1, Q3, Q4, Q5, Q6 and Q9 hold for it as they are written. Q11 (“a space without a space file has no own value”) speaks of the spaces of a load: the system space has no space file, and its values are the fixed ones and the passed ones of this section. No merged part relies on one of the four: each reads the method and not the rule behind it (section 2).

### 5.3 The checks

- C1. The checks run in this order, and the first failure is returned: the name (C2); whether the system space is there (C3); the time zone (C4); the pairs of `values.vars` in their order, and for each pair the key (C5), then whether the key is new (C6), then the value (C7); the commands of `values.notify_failed` in their order; the commands of `values.notify_recovered` in their order (C8).
- C2. A `name` whose text is not `system` is `NotSystem` with a copy of the name, also when `S` holds a space of that name. No space of that name is added or changed.
- C3. When `S` holds the system space, the answer is `AlreadyAdded`.
- C4. When the text `config.timezone()` names no zone that exists, the answer is `UnknownTimeZone` with the text. A zone exists by the rule of 131, K2: the text is `UTC`, which is never looked up, or `jiff::tz::TimeZone::get` finds it and the zone it returns has a name. `Mars/Olympus` and `Etc/Unknown` do not exist.
- C5. A key that `VarName::new` refuses is `VarKey` with the place of the pair and the error of `VarName::new` for that key.
- C6. A key that an earlier pair has is `VarTwice` with the key, the place of the first pair that has it and the place of this pair, whatever the two values are.
- C7. A value for which `char::is_control` is true for one character is `VarValue` with the key, the place and the whole value. The empty text passes.
- C8. A command is refused as `Command`, with its list and its place in that list, and with the first of these as the source: `run` is empty (`EmptyRun`); `workdir` is `Some` of the empty text (`EmptyWorkdir`); `workdir` is `Some` of a text with a character for which `char::is_control` is true (`WorkdirControlCharacter`, with the text); `timeout` is `None` (`NoTimeout`); `timeout` is `Some` of a duration of zero (`ZeroTimeout`). Nothing else of a command is looked at: a `run` with a line feed or a tab, a `workdir` that starts with `./` or with `/`, and any `secrets` pass.
- C9. The messages are those of section 4. Each starts in lower case and has no full stop at its end. The chain of every error that `add_system` returns is one line without a control character, also when a key, a value or a working directory holds one: such a text is written quoted, with the character escaped.
- C10. No input makes `add_system` panic: no name, no `Config` that `Config::load` returned, no pairs and no commands.

### 5.4 The reserved name

- N1. `Spaces::load` is unchanged: its signature, every value and every error that it returns. It never returns a space named `system`.
- N2. A space file `system.toml` is `ConfigError::ReservedSpace` with its path, and the file is not opened (131, S4). There is then no `Spaces` to add to: a configuration with that file does not start a daemon.
- N3. A folder `system` of the spaces root is ignored with `IgnoredReason::Reserved` (131, N4). After an addition the entry is still in `ignored()`, and it is not the folder of the system space: `folder()` is `None`.
- N4. `parent = "system"` in a space file is `ConfigError::Value` for the setting `parent` with `ValueError::SystemParent` (131, K8). So no space is a child of the system space, and the system space has no parent (V1).
- N5. The crate offers no other way to a `Space` named `system`: no public constructor of `Space`, no second adding call, and `add_system` adds no other name (C2).
- N6. `SYSTEM_SPACE` is `system`, as before.

### 5.5 The system space and the merged parts

These statements hold with the merged code of the other crates as it is. A case that fails one of them is a finding against this task when a value of 5.2 is wrong, and otherwise a fix task for the crate that treats the space specially.

- X1. Secrets (231, R8). For an `EnvFileSecrets` built from `S` after the addition: `names` of the system space is `Ok` of an empty set; `fetch` of the system space with no name is `Ok` of an empty map; `fetch` with names is `SecretsError::NotDefined` with the system space and those names, each once, in the byte order of the names. No file is asked about. An `EnvFileSecrets` built from `S` before the addition answers `names` of the system space with `SecretsError::UnknownSpace`.
- X2. Access. The map that the conversion of 133 builds from `config.administrators()` and from `name()` and `access()` of every space of `S.all()`, with nothing added by hand, holds the system space with no grant, and is equal to the map of the note of 133 for 300, which adds the system space by hand to the spaces of the load. In it a user or a member of a group that `[administrators]` names, and an owner (`Identity::owner`), have the level `administrator` in the system space, and a check that names the space succeeds for them at every level. Every other identity, also a member or a reader of every other space, gets `AuthorizationError::NotVisible` with the system space from a check that names it, at the level `reader` too, and a check that names no space does not list it. A map built from `S` before the addition answers an administrator `NotVisible` for the system space.
- X3. Apply. `TargetSpace::of(&config, space)` for the system space has the name `system`, `managed_by` equal to `Api`, the variables of V2, the pools of V5, the one apps root of V3, `path` equal to `config.path()`, and the two lists of V7.
- X4. The check. For the system space that is added with the `pairs` of `pero_ops::system_vars(&config, executable)` and the `commands` of `pero_ops::system_notify` of the two lists of `config`, where the apps root is an existing folder and the program of every default command that names no secret is found in `config.path()`: `check_file(PRUNE_WORKFLOW_YAML.as_bytes(), &CheckEnvironment::of(&config, space, names, None))`, with `names` the answer of X1, has no finding, the layers `file` and `environment`, and as its commands the step `prune` and one entry for each command of the two lists, each in the apps root. A default command of the main file that names a secret is not among them, and a key of `[vars]` that begins with `PRUNE_` is no variable of the space (231, W10, V7). For the system space added with `SystemValues::default()` the same check has exactly two findings, which name `PERO_EXE` and `PRUNE_DATA_ROOT`: no variable reaches the space from anywhere else (231, W4).
- X5. The engine. An engine built with `S` before the addition answers `start_run` in the space `system` with `StartRunError::UnknownSpace`. An engine built with `S` after the addition, over a store in which `ensure_built_in` wrote `PRUNE_WORKFLOW_YAML` for the space `system` with the check of X4, starts the run; the step starts the program that the variable `PERO_EXE` names with the two arguments `prune` and `--step`, in the apps root, and finds in its environment exactly one name with the prefix `PERO_VAR_` for every variable of V2, with its value, and no other name with that prefix; the run ends `success`.

### 5.6 The crate

- L1. `SystemValues`, `SystemSpaceError` and `SystemCommandError` are exported from the crate root, and `add_system` is a public method of `Spaces`. The task adds no other public item. The types have the derives of section 4.
- L2. `add_system`, and every function that only it calls, reads no file, lists no folder and asks nothing about a path; it reads no environment, no clock and no randomness; it writes no log and prints nothing; it has no `unsafe`, no `cfg(target_os)`, no `unwrap`, no `expect` and no panic. It asks `jiff` at most once, about the text `config.timezone()` when that is not `UTC`.
- L3. The task changes three files of the crate, `src/spaces.rs`, `src/lib.rs` and the new `src/system.rs`, and no other. `Cargo.toml` of the crate is unchanged. `ConfigError`, `ValueError`, `SecretsError` and every other merged type keep their variants and members.
- L4. In `src/spaces.rs` the function `Spaces::load` and every function that it calls are unchanged, except that one of them may get a wider visibility inside the crate.
- L5. The documentation says what is new. The comment of `Spaces` says that a space exists when it has a space file, a folder in the spaces root, or is the built-in system space, which the daemon adds with `add_system`. The comment of `Space::managed_by` says that the system space is `Api`. The comment of `add_system` says what section 4 says, the order of C1, and that a secret provider and an access map are built from the spaces after the call. The crate documentation gains a paragraph “Built by task 142-config-system-space”: what the system space is, where each of its values comes from (the table of 5.2 in words), that the name stays reserved for files and folders, and that the daemon calls `add_system` once, directly behind `Spaces::load`.

## 6. What the daemon does (300)

This section is a requirement on 300, not on this task. No case of this task holds it. It fills in step 4 of section 7 of `tasks/231-ops-system-space/spec.md`; the other steps are as 231 has them.

Before the bind, reading only, in this order:

1. `Config::load`, as today.
2. The name of the system space, once: `SpaceName::new(pero_config::SYSTEM_SPACE)`. The same value is the `space` of `ensure_built_in`.
3. Steps 1 to 3 of 231, section 7: the path of the executable, `pero_ops::system_vars(&config, &executable)`, and `pero_ops::system_notify` of `config.notify_failed()` and of `config.notify_recovered()`, with their log lines.
4. `Spaces::load(&config)`. An error refuses the start, as 131 asks in its note for 300.
5. The addition, on the value of step 4:

   ```rust
   let values = pero_config::SystemValues {
       vars,             // the `pairs` of step 3; no pair when `system_vars` refused
       notify_failed,    // the `commands` of `system_notify(config.notify_failed())`
       notify_recovered, // the `commands` of `system_notify(config.notify_recovered())`
   };
   let added = spaces.add_system(&system, &config, &values);
   ```

   With these arguments no variant can come back: the name is the constant; the value of step 4 is new; `Spaces::load` asked about the same zone; the pairs of `system_vars` pass C5 to C7 (231, V2 and V4); and the commands are commands of a loaded configuration (131, K6). The daemon still handles the `Err`: one log line at the level error with the chain, and it goes on without a system space (231, D15). It then skips `ensure_built_in`, which has no space to check against.
6. Only now, from the value of step 5: `EnvFileSecrets::new(&spaces)`; the access map, by the conversion of 133 over `spaces.all()`; and the shared value that the engine, the scheduler and the API hold. Built earlier, the provider would answer `UnknownSpace` for the system space and the access map would hide the space from an administrator (X1, X2). The line of the note of 133 for 300 that inserts the system space into the grants by hand is no longer needed: `all()` holds the space, with an empty `access()`. Leaving the line in changes nothing (X2).

Then the bind, and steps 5 to 7 of 231, section 7, with `space` equal to `spaces.get(&system)`.

What an administrator does afterwards needs nothing more: `pero apply`, delete, pause and a manual start in the space `system` go through `TargetSpace::of(&config, space)` and the engine as in every API-managed space. The note of 221 that 300 builds the `TargetSpace` of the system space by hand is no longer needed.

The daemon reads no configuration after its start (131, D21), so the `Spaces` of step 5 lasts until the daemon ends, and `daemon_reload` leaves it alone. D14 says what a later task does if that changes.

## 7. Files and dependencies

The task owns `pero-config` and may touch:

- `crates/pero-config/src/system.rs`, new: `SystemValues`, the two error types, the checks of C5 to C8, and their unit tests.
- `crates/pero-config/src/spaces.rs`: the method `add_system`, the comments of L5, and unit tests. Whether the body of the method stands here or in `system.rs` is the developer’s choice; the fields of `Spaces` and `Space` stay private to the crate.
- `crates/pero-config/src/lib.rs`: the module, the exports and the crate documentation.
- `tasks/142-config-system-space/`, and `docs/open-questions.md` for a question that development raises.

The acceptance test author adds one target, `tests/acceptance/tests/config_system_space/`, and changes no existing file below `tests/acceptance/`: the manifest of the acceptance crate has every dependency that the cases need and no line for a target. No frozen test changes, and there is no `frozen-change.diff`.

No new dependency, and no new dev-dependency. `Cargo.toml` of the crate does not change.

No change is needed in another crate or in the contracts, and none is proposed as a task.

## 8. Lightness

- At a start: one binary search over the spaces, at most one question to `jiff` about a zone text that `Spaces::load` asked about a moment earlier (`jiff` keeps its own copy of the time zone database: 131, Z3), one copy of the pairs into a map, one copy of the two lists, one copy of the apps root, of the zone text and of the pools of the daemon, and one insertion into the list of spaces. No file is read, no folder is listed, nothing is asked about a path.
- Afterwards: one `Space` more in the `Spaces` that the daemon holds anyway. For the values of 231 that is at most five variables of the daemon and the `[vars]` of the main file, the default commands of the main file that name no secret, one path, one zone text and the pools of the daemon. `Spaces` itself gains no member.
- No thread, no task, no timer, no file handle, no dependency.
- In the prototype the seven tests of the crate, with about thirty additions and refusals and the loads around them, took 0.01 seconds together in an unoptimized build.

## 9. Test rules

- T1. Every file of a test lies in a temporary folder that the test made. No test names a real data root, a home folder or a path of the repository.
- T2. No test needs the network, a real secret or real time. A secret appears as a name only, such as `CHAT_TOKEN`; no test writes a secrets file with a value.
- T3. A test that gives `Spaces::load` or `add_system` a zone other than `UTC` and expects it to exist first fails with a message of its own when the time zone database of the machine does not have that zone, as the helper `require_the_zone_database` of the target `config_spaces` does. The new target writes its own helper: the support files of another target are private to it.
- T4. A test starts a process in one way only: the two cases of X5 start `pero wrapper` through `pero_acceptance::launcher` of a `Sandbox`, as the target `ops_system_space` does. No test builds a `Command`. The program of the step is a shell script that the test writes below the folder of its sandbox and makes executable; it is never the `pero` binary, and no case of this task runs the cleanup.
- T5. The engine of X5 has a `ManualClock` that stands still; the wrapper reads the clock file of the sandbox. Every wait of those cases goes through `pero_acceptance::within`.
- T6. The eight frozen targets of `pero-config` stay unchanged and green: `config_main`, `config_spaces`, `config_secrets`, `config_access`, `config_sources`, `config_open`, `config_links` and `config_link_premise`. The frozen cases that hold N1, N2 and N4 are named in `test-cases.md`.
- T7. Nobody runs `rm`. Before the first whole check on a tree, `cargo test -p pero-acceptance --test ops_wire_prune case_67` runs alone. Nobody starts a `pero` binary by hand.

## 10. Notes for other tasks

- **300 (assembly).** Section 6, whole. Two notes of earlier tasks are superseded there: the insertion of the system space into the grants by hand (133, section 10) and the `TargetSpace` of the system space built by hand (221). What only 300 can show is in section 11.
- **138 (link reading in `pero-config`).** By its row 138 drops `src/links.rs` and calls the walk of `pero-platform` in the two reads (of a secrets file, in `src/secrets.rs`, and of a workflow file, in `src/sources.rs`), in the scan of `src/sources.rs` and in the lookup of `src/workdir.rs`; its design decides whether `SecretsError`, in `src/error.rs`, and `WorkdirError` change. This task changes `src/spaces.rs`, `src/lib.rs` and the new `src/system.rs` (L3), and none of the files above. The one file that both touch is `src/lib.rs`: 138 takes the module line of `links` out, this task adds a module line and an export line, and each adds a paragraph at the end of the crate documentation. The order of the two merges does not matter for behaviour: neither reads what the other writes, and `add_system` follows no link and opens no file. The task that merges second takes main into its branch and keeps both paragraphs. The acceptance targets do not meet: this task adds a folder, and 138 works on the targets of the link reading, such as `config_links`.
- **202 and 206 (notifications).** Nothing to do. The default commands of the system space are `Space::notify_failed()` and `Space::notify_recovered()`, as for every space, and every command has a timeout that is not zero (C8), so the sentence of 202 that no loaded space gives an entry without a timeout holds for this space too. With the values of 231 no command names a secret, so a `fetch` for it has no name.
- **210 to 212 (scheduler).** The system space is one more space of `all()`: its zone is `timezone()`, which is the zone of the daemon, and `schedules_on()` is `true` also on a daemon whose setting is `false` (V6).
- **222 (reload).** The reload scans the `folder()` of a folder-managed space. The system space is API-managed and has none, as every API-managed space of a space file: there is nothing to scan and no special case.
- **The API and the dashboard (016, B37).** `daemon_status` lists the system space for a caller who has a level in it, with `managed_by` equal to `api`, no parent, the zone and the pools of the daemon and `schedules_on` equal to `true`. The values come from the methods of `Space`; nothing tells the space from another one, and nothing has to.
- **232 and 235 (operations).** Nothing from this task. The notes of 231 for 232 stand: the apps root must exist, and the path of the binary must stay valid for steps.
- **The person’s choice (b) of 231, A3: a secrets file for the system space.** It would open the reserved name for one key and is a task of this crate with frozen tests of 131 and 133 to change. The interface of this task stays as it is under that choice: the space would get a `secrets_file`, by one more member of `SystemValues` or from a file, and `add_system` keeps its shape.

## 11. For the board

**No split, and no new row.** About 230 lines of product code with its comments in one crate (the prototype has 230), about 150 lines of unit tests, the documentation of L5, and one acceptance target with 37 cases, two of them with a real wrapper process. No change in another crate.

**No frozen test changes.** The cases of 131, 132 and 133 that pin the refusal of the name pin `Spaces::load`, which is unchanged. The prototype ran the eight frozen targets of `pero-config` against the new code, and all passed (section 13).

**What only 300 can show**, for its row:

- That the daemon calls `add_system` at its start, behind `Spaces::load` and in front of the secret provider, the access map and the engine, all before the bind: under a daemon, `daemon_status` lists the space `system` for an administrator and for the owner, with `managed_by` equal to `api`, no parent, the zone and the pools of the daemon and `schedules_on` equal to `true`; it does not list it for a member of every other space, and a command of that caller that names the space is answered `not_found`.
- That schedules are on in the system space on a daemon with `PERO_DAEMON_SCHEDULES_ON=false`: `system/prune` is due there, and a workflow of another space is not.
- That an administrator applies, deletes, pauses and starts in the space `system` through the API, and that a caller without a level there cannot.
- That a failed run of `system/prune` starts the default command that names no secret, once the engine runs notifications.
- That after a restart with another path of the executable the variable `PERO_EXE` of the space has the new value: the space is built anew at every start.
- That an `Err` of `add_system` is logged at the level error and does not refuse the start. No configuration reaches that branch (section 6, step 5), so it is held by reading the code of 300.

## 12. Assumptions

The same list is in `docs/open-questions.md` under `## 142-config-system-space`. None is for the person: the concept gives the system space four sentences, 231 put the choices that a person would see before the person (its A2, A3, A4, A8 and A9), and what is decided here is the form of one call.

- A1. The way in is a method of `Spaces` that changes the value in place, takes the name and a `Config` from its caller, and returns nothing on success (D1, D2, D4).
- A2. A default notification command is checked for the form of 131, K6, and a secret that it names is not looked at (D7).
- A3. The time zone of the `Config` that is passed is asked again (D8).
- A4. The system space is added once; nothing removes or replaces it (D9).
- A5. No task reads the configuration again while the daemon runs; a task that does calls `add_system` on every new `Spaces` (D14).
- A6. Carried from 231 and not reopened: schedules are on in the system space (its A2, for the person), the space has no secrets and no space file (its A3, for the person), and it sees the pools of the daemon (R5).
- A7. What was run and what was not: section 13.

## 13. What was run

One prototype, in a scratch copy of the worktree under `target/design1-142/` with its own build folder, on macOS. It holds the interface of section 4 as it is written here: `add_system` in `src/spaces.rs`, about 60 lines, and a new `src/system.rs` of 170 lines with the three types, their comments and the checks.

- Seven tests of the crate, against the public interface alone, passed. They held: A1 to A7 with a main file that sets every value of the daemon, a space file and two folders; V1 to V9, with values that hold an empty text, spaces, `$` and quotes, a command with a secret and a command of two lines, and with a second configuration that has another apps root and another pool; A2 with the names `a`, `sys`, `syste`, `system-2`, `system_x`, `systems` and `t` around the space; `schedules_on()` equal to `true` under `PERO_DAEMON_SCHEDULES_ON=false`; a `Config` without a main file; N3 with a folder `system`; N2 and N4 as they are today; every variant of the two error types, each with `S` compared before and after; the zones `Mars/Olympus` and `Etc/Unknown`; a key of 65 characters and a key with a line feed, whose chain is one line; the order of C1 for a second call in front of a refused zone and a refused key, for another name in front of a second call, for a zone in front of a refused key, for a repeated key in front of its refused value, for `failed` in front of `recovered`, and for the variables in front of the commands; X1 with a provider built before and one built after the addition, with one name and with three names of which two are equal. The chains of section 4 are its output.
- `cargo clippy -p pero-config --lib -- -D warnings` passed on the library with the lints of the workspace: the error type is small enough to be returned unboxed.
- Three tests in a scratch target of the acceptance crate passed, after `cargo test -p pero-acceptance --test ops_wire_prune case_67` had passed alone. They held X2 with an administrator by name, one by a group, an owner, a member, a reader and a stranger, with the equality of the two maps and with a map built too early; X3 and both halves of X4, with a main file that has `[vars]` with `REGION` and `PRUNE_EXTRA`, a pool, a default command without a secret and one with `CHAT_TOKEN`, and a recovered command: no finding and the three commands `prune`, `notify_failed.0` and `notify_recovered.0`, and with no values the two findings `the space system has no variable PERO_EXE` and `the space system has no variable PRUNE_DATA_ROOT`; and X5: `UnknownSpace` before the addition, and afterwards a run of `PRUNE_WORKFLOW_YAML` in the space `system`, written by `ensure_built_in` with the real check, through a real `pero wrapper` started by the launcher of the harness with a script of the test as the program, which ended `success` with the arguments `prune` and `--step`, the four variables `PERO_VAR_PERO_EXE`, `PERO_VAR_PRUNE_DATA_ROOT`, `PERO_VAR_PRUNE_KEEP_RUNS` and `PERO_VAR_REGION`, and the apps root as its working directory. The secret provider of that engine was an `EnvFileSecrets` of the spaces.
- The eight frozen targets of `pero-config` passed against the prototype, unchanged.

Not run: nothing on Linux; no daemon; `scripts/check.sh` as a whole; the unit tests of the crate other than through the targets above. No Linux fact decides anything here: the new code asks nothing of the operating system, and the one question to `jiff` is the one that `Spaces::load` asks on both systems.
