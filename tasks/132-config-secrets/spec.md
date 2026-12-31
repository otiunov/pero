# 132-config-secrets: specification

Design iteration 1. Board line: “Secret provider interface with the env-file implementation, inheritance from the parent, names without values”. Part: Config and spaces, crate `pero-config`. Depends on 131.

Task 136-config-open changed statements of this specification: the read of a secrets file reads the symbolic links of the path itself, opens the file with `pero_platform::open_regular`, and compares the owner of the file with the user of the daemon. Changed: D7, D8 and D23; the steps 1 to 4 of F2; F3, F4, F5, P8, G3 and W3; the note for 232 and 302; A8. One variant was added to `SecretsError`, `ForeignOwner`; it stands in section 4 of the specification of 136 and not here. The old and the new text of each change stand in section 7 of `tasks/136-config-open/spec.md`. This file holds the new text, and it holds from the merge of 136.

This task builds on 130 and 131. A statement of another task is cited with the number of the task in front, as “130 V2” or “131 S7”; a statement without such a number is one of this file.

## 1. Scope

In scope:

- One more key of a space file, `secrets_file`, which names the secrets file of the space, with the checks of its path.
- The format of a secrets file: an env file, lines of `NAME=value`.
- The interface that every user of secrets calls, `SecretProvider`, with two operations: the names that a space offers, and the values of the names that one step asks for.
- Its one implementation, `EnvFileSecrets`: how a secrets file is read and when, and the inheritance of secrets from the parent space.
- The type that holds one value, `SecretValue`, and the rule that no value leaves this crate in any other way.

Out of scope, each with its owner:

- Building the environment of a step and choosing the name under which a secret is passed: 200 (011, its note for 200).
- Masking values in the log of a step: 121 and 122. This task gives the values; it masks nothing.
- The check that every secret a step names exists (layer 2 of the preflight check): 220. This task gives the names.
- The answer of the API command `secret_names`: 150 and 300, from the names of this task (016 B42).
- Constructing the provider in the binary and what the daemon writes to its log at the start: 300.
- The sources of a space and the lookup of a working directory: 134. The access keys: 133.
- Other providers (the system keychain, an encrypted file, AWS Secrets Manager, Vault): later waves. Nothing of them is built; decision D18 says how they fit.
- Running steps as another operating system user, so that a step cannot read the secrets file of another space: later (concept, “Access to spaces”, known limitation).

## 2. Decisions

Each decision names where it comes from. “Assumption” marks what the concept does not say; those are listed in section 11 and in `docs/open-questions.md`.

- **D1. The key.** `secrets_file`, a key of a space file and of nothing else. The main file has no such key and no variable: `secrets_file` in the main file and `PERO_DAEMON_SECRETS_FILE` stay unknown and are refused. Reason: the concept lists “the secrets file” among the per-space settings (“Layout on disk and configuration”), and “Secrets are bound to a space” (“Secrets”), so there is no secrets file of the daemon that every space would see. Assumption A1.
- **D2. The path.** A path of 130 V2: absolute, without a control character and without `..`, kept as it is written. There is no default place: a space whose file does not name the key has no secrets file. Reason: 130, section 10 (“a folder or a file that a key of yours names is a path of V2”); 130 P4 (no file at a usual place is looked for). Assumption A2.
- **D3. Where the file may not lie.** Compared as texts, as 131 X2 and X3 do: the path may not overlap the data root, the socket, the spaces root, or the folder that the same space file names with `folder`. Reason: concept, “Layout on disk and configuration” (“Secret files live outside the spaces root, because that root is usually a git repository”); the explicit folder of a space is a source of the same kind, outside the spaces root. The daemon writes into the data root and removes from it (`pero prune`), so nothing that a person maintains lies there (`CLAUDE.md`, “The daemon writes only into the data root”). The apps roots and the folders of other spaces are not compared: the concept names the spaces root. Assumption A3.
- **D4. Nothing is asked of the file system when the configuration is read.** `Spaces::load` checks the text of the path and does not look at the file. Reason: 131 Z2 stays as it is; and the file is read anew at every use (D5), so a check at the start would say nothing about the moment a step starts. A daemon starts with a secrets file that is missing or faulty. Assumption A4.
- **D5. When the file is read.** At every call of the provider that needs it: at the start of every step that names a secret, and at every question for the names. Nothing of a file is kept between two calls, not the text, not a name, not a value and not a date. Reason: concept, “At start time the daemon fetches the values and passes them as environment variables to that step only”. A secret is rotated by replacing the file; no restart and no reload is needed, and the next step that starts gets the new value. The lightness budget is served best by holding nothing: the file is small, one read costs far less than starting the process of the step, and the memory of an idle daemon holds no secret value. A cache would need a rule for when it is stale, which is a check of the file date at every use, so it would save little. Assumption A5.
- **D6. A file that is not there is an error.** A space whose space file names a secrets file at which nothing exists does not have “no secrets”: every call that needs the file fails with `SecretsError::Read`. Reason: the path is written in the configuration, so its absence is a fault of the deployment, and “no secrets” would turn into steps that run without their secrets or into a check that reports every name as undefined without saying why. Assumption A6.
- **D7. A regular file, links followed.** The symbolic links of the path are read by the crate itself, and what the path then names is asked once before the open: a folder, a named pipe, a socket and a device are refused and not opened. The kind that decides is that of the file that is then opened (136, X1 to X7). (Text of 136: these two sentences, which stand in the place of “The kind is asked once before the open, with links followed, as 130 P6 does”, with what was refused unchanged.) A link to a regular file is read as that file. Reason: 130, section 10 (“the file is read as P6 and P7 say”). Assumption A7.
- **D8. A file that other users may reach is refused.** When the mode of the file gives any permission to the group or to others (a bit of `0o077`), every call that needs the file fails with `SecretsError::OpenToOthers`. Reason: concept, “an env file per space, separate from workflows, readable only by the daemon’s user”. Refusing is the simplest rule that makes the sentence true and the only one of the three choices that a person cannot overlook: a warning in the log is read by nobody, and ignoring the mode keeps a file with the mode `0644` in use for years. `ssh` does the same with a private key. The owner is compared with the user of the daemon, and a file of another owner is refused with `SecretsError::ForeignOwner` (136 D8); access lists and the modes of the folders above the file are not looked at. The owner and the mode are those of the opened file, as `pero_platform::OpenedFile` gives them. (Text of 136: these two sentences. The old ones said that the owner is not compared, because “a file of another owner that passes this check cannot be opened anyway”, and that the mode is read with `std::os::unix::fs::PermissionsExt`.) Assumption A8.
- **D9. Size and encoding.** At most `MAX_FILE_BYTES` (1 048 576) bytes, read with the bound of 130 P7. The bytes are UTF-8; one byte order mark at the start is passed over. Reason: 130 P7 and F1; one limit for every file of the configuration. Assumption A9.
- **D10. The format.** An env file. A line is blank, a comment that starts with `#`, or `NAME=value` with an optional `export` in front. A value is written bare, in single quotes or in double quotes; section 6, E1 to E11, has the rules. Nothing is expanded and nothing is run: `$NAME`, `$(…)` and a backquote are characters of the value. Reason: concept, “an env file per space”; `CLAUDE.md`, “No templates, expressions or functions”. There is no one format of env files: `sh`, Docker, systemd and the dotenv libraries read the same line in different ways. So the format accepts what they agree on and refuses what they read differently, instead of choosing one reading without a word: a space in a bare value, a comment after a value, a text after the closing quote, and an escape other than `\\` and `\"` in double quotes. A person who gets an error fixes the line; a person whose value was silently read with a `#` or without it has a step that fails with a wrong password. Assumption A10.
- **D11. Strict reading.** The first refused line fails the reading of the whole file: no name of it is offered and no value of it is given. A name that is defined twice in one file is refused. Reason: 131 D7 (files are read strictly: a fault in a file that an administrator wrote is never passed over). A file that is read half would give steps a part of their secrets. Assumption A11.
- **D12. Values.** A value has no control character, so it has one line; it is not empty; and it has at most `MAX_SECRET_BYTES` (32 768) bytes. Reason: an environment variable cannot hold a NUL, and a line feed cannot be written in a format of lines without an escape, which D10 does not have. An empty value is nearly always a line whose value was forgotten, and it cannot be masked: the mask of the wrapper looks for the value in the output (015 F6.8). The bound keeps the memory that the wrapper holds back for masking small (015 L8) and the value inside what one environment variable may hold on Linux (131 072 bytes for one variable). A certificate chain or a key file of a service account has a few thousand bytes. A value of several lines, such as a key in PEM form, is stored in one line, for example as base64, and the task decodes it. Accepting `\n` in double quotes later is a change that breaks no file that is valid now, because the escape is refused today. Assumption A12.
- **D13. Names.** The name in front of `=` is a `pero_contracts::workflow::SecretName`, exactly: upper-case letters, digits and `_`, a letter first, at most 64 characters. A line with any other name is refused, because no step could ask for it (011 N4). Names that collide with what the engine sets itself, such as `PATH` or `PERO_RUN_ID`, are not refused here: the name under which a secret is passed and what a collision gives are decisions of 200 (011, section 11). Assumption A13.
- **D14. An error never repeats a line.** An error of a secrets file names the file, the space, the line and, where the line has one, the name; it never holds the value, a part of the value, or the text of a line. A line without `=` and a line whose name is refused are reported without any of their text, because such a line is often a value itself: the second line of a pasted key, or a token that someone put on a line of its own. `pero_contracts::workflow::EnvNameError` repeats the text it refuses, so it is never the source of an error of this task. Reason: `CLAUDE.md`, “Secret values never appear in YAML, state files, logs or the archive”, and “Errors” (a message never holds a secret value).
- **D15. The type of a value.** `SecretValue` holds one value. The only way to its text is the method `expose`, so every place that reads a value can be found by searching for that name. Its `Debug` writes `SecretValue(..)`, and it has no `Display`, no `Clone`, no `PartialEq`, no `Serialize`, no `AsRef<str>`, no `Deref` and no conversion into a `String`: it cannot be printed, written to a JSON file, compared in an assertion that prints both sides, or copied without a visible call. Reason: `CLAUDE.md`, the same rule; the state files and the API answers are written with `serde`, and a type without `Serialize` cannot be a member of one.
- **D16. Values are not cleared from memory.** A value is dropped like any other text. Reason: clearing memory reliably needs `unsafe` or a new dependency (`zeroize`), cannot be checked by a test, and protects only against a reader of the memory of the daemon, who runs as the user of the daemon and can read the secrets file itself. The lightness budget is the first criterion. Assumption A14.
- **D17. The interface.** A trait, `SecretProvider`, with two operations: `names` for a space, and `fetch` for a space and a list of names. Both are `async fn` and the trait is used through generics, as `CLAUDE.md`, “Interfaces that wait”, says; there is no `Send` bound and no `async-trait`. The answer of `fetch` holds exactly the names that were asked for, so a caller cannot get a value that its step did not name. The errors are one typed enum, `SecretsError`. Reason: concept, “Secret provider, by analogy with storage providers”; `CLAUDE.md`, “Errors”. The trait lives in `pero-config` because the build plan puts “the secret provider with the env-file implementation” into the part “Config and spaces”; `pero-contracts` holds no value of a secret and needs no change.
- **D18. A later provider.** A keychain, an encrypted file, AWS Secrets Manager or Vault is another type that implements `SecretProvider`; it adds variants to `SecretsError` and a key of the space file that chooses it. A caller is generic over the trait and does not change. The inheritance of D19 is a part of what the trait promises, not of the env file: when spaces have stores of different kinds, the binary builds one value that implements the trait and asks the store of the space and then that of its parent. A provider that asks the network waits inside its `async fn`; one that keeps a cache gets the clock when it is built (`CLAUDE.md`, “Clock”). The env-file provider never waits: its futures are ready at the first poll, because a small file is read in place (`CLAUDE.md`, “Async runtime”). Reason: concept, “Secrets”; `docs/later.md` was read for this and nothing of it is built.
- **D19. Inheritance.** A space offers the secrets of its own file and those of the file of its parent; a name that both define has the value of the own file. One level: a parent has no parent (131 H2). A child changes nothing that its parent or another child gets. `fetch` reads the file of the parent only when the own file does not define every name that was asked for, so a value of the parent that is not needed is not read at all. Reason: concept, “Space inheritance” (“What is inherited: variables, secrets, pools and the time zone. The child overrides only what it needs”, “One level only”); “A workflow cannot ask for a secret from another space, except one inherited from its parent space”. Reading the file of the parent only when needed is assumption A15.
- **D20. A call without names.** `fetch` with an empty list answers with an empty map and looks at nothing, not even at whether the space exists. Reason: a step without secrets must never depend on a secrets file or on the provider; this also holds for the system space of 231, which the provider does not know. Assumption A16.
- **D21. A name that is defined nowhere.** `names` does not hold it, and `fetch` fails with `SecretsError::NotDefined`, which lists every asked name that neither file defines. Nothing is given then, also not the values that exist: a step either gets all of its secrets or does not start. Who reports it: before a run, layer 2 of the check (220), which compares the names of the steps and of the commands with `names`; at the start of a step, the engine (200), which gets the error. Reason: concept, “Preflight check”, layer 2 (“Every secret a step names exists in the space or its parent, without showing values”).
- **D22. The secrets of a default notification.** A default notification is a `Hook` that names its secrets (131 K6). They resolve like those of a step: `fetch` with the space of the workflow whose state changed and the `secrets` of the command. So a default notification of a space file uses the secrets of that space and of its parent, and one of the main file runs in every space and needs its secrets in each of them, in the own file or in that of the parent. Nothing checks this when the configuration is read. Reason: 131, section 10, its note for 132; concept, “Secrets are bound to a space”.
- **D23. No log, no runtime, no new dependency.** The crate writes nothing to the log and prints nothing; a caller gets a typed error and decides what to write. The crate still does not depend on `log` or `clap` and still uses no runtime; from 136 on it depends on `pero-platform`, for the open of a file (136 D7). (Text of 136: this sentence, which stands in the place of “The crate still does not depend on `log`, Tokio, `pero-platform` or `clap`.”) Reason: `CLAUDE.md`, “Output and log”; a crate that cannot log cannot log a value.
- **D24. Size.** One pull request: about 600 lines of code, most of them the error texts and the documentation comments, and the tests. No split.

## 3. What this task adds and what it changes

Added:

- One key of a space file, `secrets_file`, and the method `Space::secrets_file`.
- The trait `SecretProvider`, the types `EnvFileSecrets` and `SecretValue`, the error enums `SecretsError` and `SecretLineError`, and the constant `MAX_SECRET_BYTES`.
- Three variants of `ValueError`. `ConfigError` gets none.

Changed, all by extension:

- 131 S7: the checks of one space file go on, after X3, with `secrets_file` (K2). A space file gets a tenth key (131, section 5.2).
- `ValueError::OverlapsDataRoot` is also the fault of a secrets file that overlaps the data root. Its fields and its message do not change.
- Two `Space` values that differ only in `secrets_file()` are not equal.

Not changed: every signature of 130 and of 131; 131 Z1 to Z6 (K4); the dependencies of the crate; `crates/pero-config/Cargo.toml`.

The frozen acceptance tests of 130 and of 131 pass unchanged, and no frozen case has to change:

- No frozen case uses `secrets_file`, or any other name for secrets, as a key that the first version does not know (131, section 10, and a search of `tests/acceptance/tests/config_main` and `tests/acceptance/tests/config_spaces` for `secret`: the hits are the `secrets` of a notification command and nothing else).
- `surface.rs` of 131 asks that `Space` and `ValueError` are `Debug + Clone + PartialEq + Eq + Send + Sync + 'static`. A field of the type `Option<String>` and three variants that hold texts keep that.
- No frozen test matches an error enum exhaustively or counts the rows of `SETTINGS` (131, section 10).
- Case 55 of 130 reads the sources of the crate for six texts (130 W4), and case 81 of 010 for the texts of W5. The new files keep both rules.
- Checked with a throwaway implementation of this specification (`notes.md`): the 72 tests of `config_spaces` pass against it, and so do the tests of `config_main`, except case 55, which could not find the sources from the place of the copy.

Outside the crate:

- `docs/open-questions.md` gets the section `## 132-config-secrets`.
- By the acceptance test author: the new test target `tests/acceptance/tests/config_secrets/`, and one line in `tests/acceptance/Cargo.toml`, `log = { workspace = true }` under `[dev-dependencies]`, for the test that listens to the log (case 62). `Cargo.lock` then changes by one line, `log` in the dependency list of the package `pero-acceptance`; no package is new.
- `CLAUDE.md`, the root `Cargo.toml`, `clippy.toml`, `scripts/check.sh`, the contracts crate, `pero-platform` and the crate `pero` do not change. No contract change is needed.

## 4. Layout and ownership

Everything public is exported from the crate root, and no module is public (130, section 4). The developer chooses the files. Advice: one file for the text of a secrets file (the lines and the values) and one for the provider, the value type and the errors; `spaces.rs` and `error.rs` change by the key, the method and the three variants, and `src/lib.rs` by the lines that declare and export. A module may not be named so that a path through it holds one of the texts of 130 W4: a module `env` with a function whose name starts with `var` would write `env::var` (W5).

The documentation of the crate says what this task built, and that 133 owns the access and 134 the sources.

## 5. Interface

This task adds no command, so no exit code, and no file that Pero writes: a secrets file is written by a person and read by the daemon.

### 5.1 The key of a space file

| Key | TOML type | Meaning | Default |
| --- | --- | --- | --- |
| `secrets_file` | string | The path of the secrets file of the space | None: the space has no secrets file |

```toml
# prod.toml
secrets_file = "/etc/pero/secrets/prod.env"

# dev.toml
parent = "prod"
secrets_file = "/home/alice/.config/pero/secrets/dev.env"
```

### 5.2 A secrets file

```text
# Secrets of the space prod. Mode 0600, owned by the user of the daemon.
PORTAL_TOKEN=made-up-portal-token
S3_KEY='made-up key, with spaces and a # sign'
export SLACK_TOKEN="made-up \"quoted\" value with a \\ in it"
```

This file defines three secrets. The value of `S3_KEY` is `made-up key, with spaces and a # sign`, and that of `SLACK_TOKEN` is `made-up "quoted" value with a \ in it`.

### 5.3 Public items

All are exported from the crate root.

```rust
/// The most bytes that the value of one secret may have: 32 768.
pub const MAX_SECRET_BYTES: usize = 32_768;

/// The value of one secret. `expose` is the only way to its text.
pub struct SecretValue { /* private */ }

impl SecretValue {
    /// Holds the text as it is given. Nothing is checked and nothing is changed.
    pub fn new(value: impl Into<String>) -> SecretValue;
    /// The value itself.
    pub fn expose(&self) -> &str;
}

/// Writes exactly `SecretValue(..)`, also in the alternate form.
impl std::fmt::Debug for SecretValue { /* … */ }

/// Where the daemon gets the secrets of a space.
pub trait SecretProvider {
    /// The names of the secrets that a step of the space may name: those of the space and
    /// those that it inherits from its parent.
    async fn names(
        &self,
        space: &pero_contracts::SpaceName,
    ) -> Result<std::collections::BTreeSet<pero_contracts::workflow::SecretName>, SecretsError>;

    /// The values of these names for one step of the space. The answer has one entry for
    /// every name that was asked for and no other entry.
    async fn fetch(
        &self,
        space: &pero_contracts::SpaceName,
        names: &[pero_contracts::workflow::SecretName],
    ) -> Result<
        std::collections::BTreeMap<pero_contracts::workflow::SecretName, SecretValue>,
        SecretsError,
    >;
}

/// The secret provider that reads one env file for a space.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnvFileSecrets { /* private */ }

impl EnvFileSecrets {
    /// The provider for these spaces. It reads nothing.
    pub fn new(spaces: &Spaces) -> EnvFileSecrets;
}

impl SecretProvider for EnvFileSecrets { /* … */ }

impl Space {
    /// The secrets file that the space file names, as it is written; `None` without one.
    /// It is the own value: a child does not get the path of its parent.
    pub fn secrets_file(&self) -> Option<&str>;
}
```

Traits:

- `SecretValue` is `Send + Sync + 'static` and implements `Debug`. It implements none of `Display`, `Clone`, `PartialEq`, `Default`, `serde::Serialize`, `AsRef<str>`, `AsRef<[u8]>`, `std::borrow::Borrow<str>`, `std::ops::Deref` and `Into<String>`.
- `EnvFileSecrets` and `SecretLineError` are `Debug + Clone + PartialEq + Eq + Send + Sync + 'static`.
- `SecretsError` and `SecretLineError` implement `std::error::Error` and are `Send + Sync + 'static`. `SecretsError` is `Debug` and neither `Clone` nor `PartialEq`, because it holds an error of the system.
- `SecretProvider` has no supertrait, and its futures have no `Send` bound. It can be implemented outside the crate, which a test and a later provider do.

### 5.4 Errors

The text after `#[error]` is the message. `{file}` is written with every control character replaced by U+FFFD, as the paths of 130, section 5.5, are; the field keeps the text as it is. `SpaceName` is `pero_contracts::SpaceName`, and `SecretName` is `pero_contracts::workflow::SecretName`.

```rust
/// Why a provider cannot answer.
#[derive(Debug, thiserror::Error)]
pub enum SecretsError {
    #[error("there is no space {space}")]
    UnknownSpace { space: SpaceName },

    #[error("cannot read the secrets file {file} of the space {space}")]
    Read { space: SpaceName, file: String, #[source] source: std::io::Error },

    #[error("the secrets file {file} of the space {space} is not a regular file")]
    NotAFile { space: SpaceName, file: String },

    #[error("the secrets file {file} of the space {space} has the mode {mode:04o}, which lets other users reach it: only its owner may have a permission, as with the mode 0600")]
    OpenToOthers { space: SpaceName, file: String, mode: u32 },

    #[error("the secrets file {file} of the space {space} has more than 1048576 bytes")]
    FileTooLarge { space: SpaceName, file: String },

    #[error("the secrets file {file} of the space {space} is not valid UTF-8 at line {line}")]
    NotUtf8 { space: SpaceName, file: String, line: usize },

    #[error("the secrets file {file} of the space {space} is not valid at line {line}")]
    Line { space: SpaceName, file: String, line: usize, #[source] source: SecretLineError },

    /// One name: "the secret A is not defined in the space s".
    /// More: "the secrets A, B are not defined in the space s", the names joined by ", ".
    NotDefined { space: SpaceName, names: Vec<SecretName> },
}

/// Why a line of a secrets file is refused. A variant holds nothing of the line except a
/// name that is a secret name.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SecretLineError {
    #[error("the line is not a comment and has no '='")]
    NoEquals,

    #[error("the text in front of '=' is not a secret name: such a name is made of A to Z, 0 to 9 and '_', starts with a letter, has at most 64 characters and stands directly in front of '='")]
    NotAName,

    #[error("the secret {name} is already defined at line {first_line}")]
    Duplicate { name: SecretName, first_line: usize },

    #[error("the value of the secret {name} holds a space or a tab and is not in quotes")]
    Space { name: SecretName },

    #[error("the value of the secret {name} starts with a quote that nothing closes")]
    Unclosed { name: SecretName },

    #[error("the value of the secret {name} goes on after the quote that closes it")]
    AfterQuote { name: SecretName },

    /// The message holds the two escapes as they are written in a file: a backslash and a
    /// backslash, and a backslash and a double quote.
    #[error(r#"the value of the secret {name} is in double quotes and holds a backslash that is not part of \\ or \": these two are the only escapes, and a value in single quotes takes a backslash as it is"#)]
    Escape { name: SecretName },

    #[error("the value of the secret {name} holds a control character")]
    ControlCharacter { name: SecretName },

    #[error("the value of the secret {name} is empty")]
    Empty { name: SecretName },

    #[error("the value of the secret {name} has more than 32768 bytes")]
    TooLong { name: SecretName },
}
```

In every variant of `SecretsError` but `UnknownSpace` and `NotDefined`, `space` is the space whose space file names the file; for a call about a child that may be its parent. In `UnknownSpace` and `NotDefined` it is the space that was asked for. `line` and `first_line` count from 1. `mode` holds the twelve permission bits of the file, the mode `& 0o7777`.

Three new variants of `ValueError`, all for the setting `secrets_file`:

```rust
#[error("{value:?} and the socket {socket} overlap: a secrets file may not be the socket, and neither may lie inside the other")]
SecretsFileOverlapsSocket { value: String, socket: String },

#[error("{value:?} and the spaces root {spaces_root} overlap: a secrets file lies outside the spaces root, which is usually a repository")]
SecretsFileInSpacesRoot { value: String, spaces_root: String },

#[error("{value:?} and the folder {folder} of the space overlap: a secrets file lies outside the folder of its space, which is usually a repository")]
SecretsFileInFolder { value: String, folder: String },
```

`value` is the whole value of `secrets_file`. Clippy bounds the size of an error (`result_large_err`); measured on the throwaway implementation, `SecretsError` has 88 bytes, and `ValueError` and `ConfigError` keep their 64 and 120.

## 6. Behaviour

### The key

- K1. `secrets_file` is a key of a space file with a string as its value; any other TOML type is a fault of 130 F2 at the place of the value (131 S6). It is no key of the main file: there it is an unknown key (130 F2) for both loads of 130, and the variable `PERO_DAEMON_SECRETS_FILE` names no setting (130 E2). `SETTINGS` gets no row. No other spelling is a key: `secret_file` and `SECRETS_FILE` stay unknown in a space file.
- K2. The value is checked after X3 of 131 S7, so every fault of 131 S7 in the same file is reported first. The checks, in this order, the first fault being reported as `ConfigError::Value` with the setting `secrets_file`, the place of the value, and the source named here:
  1. 130 V2: `Empty`, `ControlCharacter`, `NotAbsolute`, `ParentComponent`.
  2. It overlaps `Config::data_root()`: `OverlapsDataRoot` with the value and the data root.
  3. It overlaps `Config::socket()`: `SecretsFileOverlapsSocket` with the value and the socket.
  4. It overlaps `Config::spaces_root()`: `SecretsFileInSpacesRoot` with the value and the spaces root.
  5. The same space file names `folder`, and the value overlaps it: `SecretsFileInFolder` with the value and the folder.

  “Overlap” is the comparison of 130 O1: two paths overlap when one is the other or lies inside it, by their components; a `/` at the end, a repeated `/` and a `.` do not count, `/x/data2` is not inside `/x/data`, and no link is followed.
- K3. Nothing else is compared: not the apps root of the daemon or of the space, not the folder or the secrets file of another space. Two spaces may name one secrets file.
- K4. `Spaces::load` asks nothing of the file system about a secrets file (131 Z2 holds as written): the file need not exist, and a path at which a folder lies loads. 131 Z1 keeps its order: the fault of `secrets_file` in a space file is reported in step 3, before the parents of step 5.
- K5. `Space::secrets_file()` returns the value as it is written, also for an API-managed space, and `None` for a space whose file does not name the key and for a space without a space file. The value of the parent is not returned for a child. Two `Space` values, and two `Spaces` values, that differ in a value of `secrets_file()` are not equal.

### Reading a secrets file

- F1. A call reads a secrets file every time it needs it (P3, P4). The provider keeps nothing of a file between two calls: not the text, not a name, not a value, not a date. A call after the file was replaced answers from the new file, with the same provider value.
- F2. A file is read in these steps, and the first failure is the error of the call:
  1. The symbolic links of the path are read, what the path then names is asked once, and a regular file is opened with `pero_platform::open_regular`, as 136, X1 to X14, say. A failure of a question or of the open is `Read` with the error of the system; for a path at which nothing exists its kind is `NotFound`, and for a file that the user of the daemon may not read it is `PermissionDenied`. Four more errors are `Read` with an error that the crate builds (136, section 4): a path with more than 40 symbolic links, a path that had changed again at the second attempt, a path that ends in a symbolic link of another user in a folder that every user may write, and a symbolic link that the user of the daemon may not read. (Text of 136. The old step read “The system is asked once what the path names, with links followed. A failure is `Read` with the error of the system; for a path at which nothing exists its kind is `NotFound`.”)
  2. Anything but a regular file is `NotAFile`: a folder, a named pipe, a socket, a device. It is not opened. (Text of 136: one exception. An entry of such a kind that comes under the name between the question and the open is opened without waiting, found out and closed; 136 X7.)
  3. The owner of the opened file is not the user of the daemon: `ForeignOwner` with both user ids. Then a mode with a bit of `0o077` is `OpenToOthers` with the mode, which is the twelve permission bits. Both are those of the opened file, and no byte of it was read. The modes `0600` and `0400` pass, and so do `0700` and `0500`. (Text of 136. The old step read “A mode with a bit of `0o077` is `OpenToOthers` with the mode `& 0o7777`. The file is not opened.”, with the same modes that pass.)
  4. At most `MAX_FILE_BYTES + 1` bytes are read from the opened file. A failure is `Read`. (Text of 136: the open is in step 1 now, and with it the kind `PermissionDenied` for a file that its owner may not read, whatever its other bits are; 136 D11.)
  5. More than `MAX_FILE_BYTES` bytes is `FileTooLarge`, whatever the bytes are. Exactly `MAX_FILE_BYTES` bytes are read like any other file.
  6. Bytes that are not UTF-8 are `NotUtf8`; `line` is 1 plus the number of line feeds in front of the first byte that is not valid.
  7. The lines, by E1 to E11: `Line` with the line and its `SecretLineError`.
- F3. A link is followed in step 1, so the kind, the owner and the mode are those of what the link leads to, and `file` in an error is the path as the space file has it. A call acts on one opened file: the kind, the owner, the mode and the bytes are those of the same file, whatever is done to the path during the call. Which file that is when the path changes during the call is said by 136, G1 to G6: when a symbolic link on the path is replaced by a rename, it is the file of the old target or of the new one. (Text of 136: the words “the owner”, and everything after the first sentence, which stands in the place of “What a path gives that is changed between step 1 and step 4 is not fixed.”)
- F4. The owner of the file is compared with the user of the daemon (F2, step 3). Access lists and the folders above the file are not looked at. (Text of 136: the first sentence; the old statement named the owner among what is not looked at.)
- F5. Reading a file asks the system what 136, X1 to X14, name, and nothing else: the text of a link for the parts of the path, for a link at the last part the folder that holds it and, in a folder that every user may write, the link itself, what the path without links names, the open of `pero_platform::open_regular` with its question to the opened file, all of that at most twice, and then the one bounded read of step 4. (Text of 136: this sentence, which stands in the place of “Reading a file asks the system the one question of step 1 and does the one bounded read of step 4, and nothing else.”) No call creates, changes or removes anything, and none takes a lock. Nothing in this crate writes a secrets file.

### The text of a secrets file

- E1. Lines. One byte order mark (U+FEFF) at the very start of the text is passed over. The text is cut at every line feed; what follows the last line feed is a line too. One carriage return at the end of a line is not part of the line. Lines count from 1. An empty text defines nothing and is valid.
- E2. A line that is empty or holds only spaces and tabs is passed over. A line whose first character after its spaces and tabs is `#` is a comment and is passed over, whatever follows. A comment stands on a line of its own: there is none after a value.
- E3. Every other line is an assignment. The spaces and tabs at its start are passed over. If what follows starts with `export` and a space or a tab, that word and the spaces and tabs after it are passed over. The rest is cut at its first `=`. A rest without `=` is `NoEquals`.
- E4. The text in front of the first `=` is the name. It is a name when `SecretName::new` accepts it, with nothing taken away: a space in front of `=` makes it no name. Otherwise the line is `NotAName`. So `export=x` and `exportA=x` have the names `export` and `exportA` and are refused, and `EXPORT=x` defines the secret `EXPORT`.
- E5. A name that an earlier line of the same file defines is `Duplicate` with the name and the number of that line. This is looked at before the value.
- E6. The *value text* is what follows the first `=`, without the spaces and tabs at its two ends. It has one of three forms, by its first character.
- E7. Bare: the value text does not start with `'` or `"`. A space or a tab in it is `Space`. Otherwise it is the value, and every character stands for itself: `#`, `$`, a backslash, a backquote, `=`, and a quote that is not the first character.
- E8. Single quotes: the value text starts with `'`. The value is the text between that quote and the next `'`, and that next quote is the last character of the value text. Without a next quote the line is `Unclosed`; with a character after it, `AfterQuote`. Every character between the quotes stands for itself, so such a value cannot hold `'`.
- E9. Double quotes: the value text starts with `"`. The characters after it are read one by one. A backslash and a backslash stand for one backslash; a backslash and `"` stand for `"`; a backslash in front of any other character or at the end of the line is `Escape`. A `"` without a backslash in front closes the value and is the last character of the value text; a character after it is `AfterQuote`. The end of the line before such a quote is `Unclosed`. The first of these faults in reading order is the one reported. Every other character stands for itself, `'` and `$` among them. Every value that E10 accepts can be written in this form.
- E10. The value, which is what the form stands for and not the value text, is then checked in this order: a character for which `char::is_control` is true is `ControlCharacter`; an empty value is `Empty`; more than `MAX_SECRET_BYTES` bytes in UTF-8 is `TooLong`. A value of exactly `MAX_SECRET_BYTES` bytes is accepted. A fault of E7 to E9 is reported before one of E10.
- E11. Nothing is expanded and nothing is run. `$NAME`, `${NAME}`, `$(command)`, a backquote and `~` are characters. A backslash at the end of a line does not join it to the next line.
- E12. The lines are read in their order, and the first line that is refused fails the reading of the file (F2, step 7). No name and no value of the file is given then.
- E13. Of a line, an error holds its number and, from E5 on, its name. It holds no other text of the file: `NoEquals` and `NotAName` have no field.

### The provider

- P1. `EnvFileSecrets::new` reads nothing and asks nothing of the file system. For every space of `spaces` it keeps the name, `secrets_file()` and `parent()`. Two providers are equal exactly when these are equal for the same set of spaces.
- P2. The *files of a space* are, in this order: its own secrets file, when its space file names one; then the secrets file of its parent, when it has a parent and the space file of the parent names one. No other file is ever read for the space.
- P3. `names(space)`. A space that the provider was not built with is `UnknownSpace`. Otherwise every file of the space is read, by F2 and in the order of P2, and the first failure is the error. The answer is the set of the names that the files define. A space without a file answers with the empty set.
- P4. `fetch(space, names)`:
  1. With an empty `names` the answer is an empty map. Nothing is read and the space is not looked at.
  2. A space that the provider was not built with is `UnknownSpace`.
  3. The own file is read by F2, whole. A failure is the error.
  4. If the own file defines every asked name, the file of the parent is not read. Otherwise it is read by F2, and a failure is the error.
  5. An asked name that neither file defines makes the call fail with `NotDefined`: `space` is the space that was asked for, and `names` holds every such name once, in the order of the names.
  6. The answer has one entry for every asked name and no other. A name that is asked for twice has one entry.
- P5. A name that both files define has the value of the own file, for `fetch`; `names` holds it once.
- P6. What a child defines changes no answer for its parent or for another child of that parent.
- P7. While the files do not change: if `names(space)` succeeds, `fetch` succeeds for every list of names taken from its answer.
- P8. Every future of `EnvFileSecrets` is ready at its first poll, also outside every runtime. A call holds the daemon for the time of its reads and never waits for another process, whatever is done to the path during the call (F2, steps 1 and 2; 136 G5). (Text of 136: the words after “another process”. Until 136 the statement held only for a path that nobody changed between the question and the open: 132, code review 1, finding 4.)
- P9. The secrets of a default notification have no rule of their own: a caller passes the space and `Hook::secrets` to `fetch` (D22).

### Values stay inside

- V1. `SecretValue::new` keeps any text unchanged, and `expose` returns it. `Debug` writes exactly `SecretValue(..)`, in the form `{:?}` and in the form `{:#?}`, whatever the value is.
- V2. `SecretValue` implements none of the traits that section 5.3 lists as not implemented.
- V3. No `Display` and no `Debug` text of an error of this task, of a source in its chain, of an `EnvFileSecrets`, of a `Spaces` or of an answer of the provider holds a value of a secrets file or a part of one, or any text of a line other than a name of E13. This holds for every variant and for every file, valid or not.
- V4. The crate writes no record to the log and prints nothing. It has no dependency on `log`.
- V5. `names` builds no `SecretValue`. `fetch` builds one for every asked name and for no other. What a call has read is dropped when the call returns; the answer of `fetch` is the only thing that holds a value afterwards.

### General rules

- G1. No input makes a call panic: no bytes of a secrets file, no space and no list of names.
- G2. Every message of section 5.4 starts in lower case and has no full stop at its end. The chain of an error of this task is one line without a control character.
- G3. A call reads nothing of the process but its effective user id, which a read of a file compares with the owner of the file (F2, step 3) and with the owner of a symbolic link in a folder that every user may write (136 X13): not the environment and not the current directory. (Text of 136: the user id; the old sentence named “the user” among what is not read.) No clock is needed, and none is taken.

### Workspace

- W1. `scripts/check.sh` passes in the task worktree.
- W2. The frozen acceptance tests of 130 and 131 are unchanged and pass: `git diff --exit-code main -- tests/acceptance/tests/config_main tests/acceptance/tests/config_spaces` shows nothing, and `cargo test -p pero-acceptance --test config_main --test config_spaces` passes.
- W3. `crates/pero-config/Cargo.toml` is unchanged, and `Cargo.lock` changes only as section 3 says. The dependencies of the crate outside tests do not hold `log`. (Text of 136: the old sentence named `tokio` and `pero-platform` too. From 136 on the crate depends on `pero-platform`, and through it the dependency tree holds `libc` and `tokio`; the crate itself still uses no runtime. 136 D7 and W2.)
- W4. The branch changes only files that section 9 lists.
- W5. 130 W4 holds for every file below `crates/pero-config/src`, the new ones too. No file there holds the text `unsafe_code` or `target_os`, in a comment either (case 81 of 010).
- W6. Every public item has a documentation comment with the meaning that section 5 gives it. The documentation of `SecretValue::expose` says that the text may go into the environment of a step and into the mask of the wrapper and nowhere else.

## 7. Examples

With the space files of section 5.1, `/etc/pero/secrets/prod.env` as in section 5.2, and `/home/alice/.config/pero/secrets/dev.env` holding the one line `S3_KEY=made-up-test-key`:

| Call | Answer |
| --- | --- |
| `names(prod)` | `PORTAL_TOKEN`, `S3_KEY`, `SLACK_TOKEN` |
| `names(dev)` | `PORTAL_TOKEN`, `S3_KEY`, `SLACK_TOKEN` |
| `fetch(dev, [S3_KEY])` | `S3_KEY` with `made-up-test-key`; the file of `prod` is not read |
| `fetch(dev, [S3_KEY, PORTAL_TOKEN])` | `S3_KEY` with `made-up-test-key`, `PORTAL_TOKEN` with `made-up-portal-token` |
| `fetch(prod, [S3_KEY])` | `S3_KEY` with `made-up key, with spaces and a # sign` |
| `fetch(dev, [DB_PASSWORD, S3_KEY])` | `NotDefined`: `the secret DB_PASSWORD is not defined in the space dev` |
| `fetch(dev, [])` | an empty map; no file is read |

Chains of errors, each on one line:

```text
the setting secrets_file is not valid in the configuration file /etc/pero/spaces.d/prod.toml, line 1, column 16: "/srv/spaces/prod/.env" and the spaces root /srv/spaces overlap: a secrets file lies outside the spaces root, which is usually a repository
cannot read the secrets file /etc/pero/secrets/prod.env of the space prod: No such file or directory (os error 2)
the secrets file /etc/pero/secrets/prod.env of the space prod has the mode 0644, which lets other users reach it: only its owner may have a permission, as with the mode 0600
the secrets file /etc/pero/secrets/prod.env of the space prod is not valid at line 3: the value of the secret S3_KEY holds a space or a tab and is not in quotes
the secrets file /etc/pero/secrets/prod.env of the space prod is not valid at line 7: the line is not a comment and has no '='
```

Lines and what they give:

| Line | Result |
| --- | --- |
| `A=made-up` | `A` is `made-up` |
| `A=a#b$c\d` | `A` is `a#b$c\d` |
| `A= 'made up' ` | `A` is `made up` |
| `A="it's \"made\" up"` | `A` is `it's "made" up` |
| `A=made up` | `Space` |
| `A=made-up # note` | `Space` |
| `A='made-up' # note` | `AfterQuote` |
| `A="line1\nline2"` | `Escape` |
| `A=` and `A=''` | `Empty` |
| `A =made-up` and `a=made-up` | `NotAName` |
| `made-up` | `NoEquals` |

## 8. Dependencies

None is new: not to the workspace, not to the crate. `crates/pero-config/Cargo.toml` does not change. The mode of a file is read with `std::os::unix::fs::PermissionsExt`, and the futures of the trait need no runtime.

The crate still does not depend on Tokio, `pero-platform`, `clap` or `log`.

For the test that listens to the log, the acceptance crate gets `log` as a dev-dependency (section 3). `log` is in `[workspace.dependencies]` already.

## 9. Files this task may touch

- `crates/pero-config/src/**`, `crates/pero-config/tests/**`.
- By the acceptance test author only: `tests/acceptance/tests/config_secrets/**`; `tests/acceptance/Cargo.toml`, by the one line of section 3; `Cargo.lock`, by the one line that follows from it. `tests/acceptance/tests/config_main/**`, `tests/acceptance/tests/config_spaces/**` and the harness in `tests/acceptance/src/` are not touched.
- `docs/open-questions.md`, `tasks/132-config-secrets/**`.

Nothing else.

## 10. Split and notes for other tasks

### Split

None. The task fits one pull request (D24).

### Notes for other tasks

The main session passes these on.

- **134, 133 (this crate).** Nothing of this task is in your way: the key `secrets_file` stands after X3 in 131 S7, and your checks follow it. Keep the rules of W5 in your files. The frozen tests of this task use these as names that the first version does not know, so neither of you defines them: in a space file the keys `secret_file` and `SECRETS_FILE`; in the main file the key `secrets_file`; and the variable `PERO_DAEMON_SECRETS_FILE`. They never match an error enum exhaustively and never count the rows of `SETTINGS`.
- **200, 202 (the environment of a step, hooks and notifications).** At the start of every attempt of a step, and of every hook and notification command, call `fetch(space of the run, &secrets)` with the `secrets` of that step or command and nothing more. With an error, start no command; the chain of the error is one line and holds no value, so it may go into the state of the step and into the log. `NotDefined` lists every missing name. Put each value into the environment with `expose()`; the name under which it is passed and what a collision with `PATH` or a `PERO_` variable gives are yours to decide (011, section 11), and this task refuses no name. Fetch again for every attempt and keep no value between two attempts: that is what makes a rotated secret arrive without a restart. A value of the env-file provider has 1 to 32 768 bytes and no control character; several large secrets can exceed what the system allows for one process, and the start then fails with the error of the system. In a test, a provider of your own implements `SecretProvider` with `SecretValue::new`. A default notification is fetched the same way, with the space of the workflow (D22).
- **121, 122 (the wrapper).** The values to mask for a step are the values of the one `fetch` for that step. `pero-wrapper` does not depend on `pero-config`: the engine hands the texts over through your start document with `expose()`. Your `StepStart` and its `Document` derive `Debug` over the whole environment today (`crates/pero-wrapper/src/document.rs`); once secrets are in it, its `Debug` must not show them, and the document is never passed in arguments (`CLAUDE.md`, “One binary and the wrapper”). A value of this provider is never empty; your interface takes plain texts, so say what an empty one gives. If you want the type `SecretValue` on your side, that is a contracts task that moves it into `pero-contracts`; `pero-config` would then export it from there, and no caller would change.
- **220 (the check).** Layer 2: call `names(space)` once and report every secret of a step, of a hook and of a notification command that the set does not hold, in the wording of 016 T2 (`the secret PORTAL_TOKEN is not defined in the space archive`). When `names` fails, report one finding of layer 2 whose message is the chain of the error: it is one sentence, starts in lower case, has no full stop and holds no value (016 B28). The probes of layer 3 get their secrets as a step does. The commands of a default notification are checked in the space of the workflow.
- **150, 300 (the API and the assembly).** `SecretNamesResponse.secrets` is the answer of `names` (016 B42). An error of `names` other than `UnknownSpace` is an error of the daemon: the code `internal` with the chain as the message. Build the provider once, with `EnvFileSecrets::new(&spaces)`, after `Spaces::load`; it is a small value that can be cloned for every part that needs it. Nothing has to be reloaded: the reload command does not concern secrets. At the start, call `names` for every space and write each failure to the log at the level `warn`, with the chain; do not fail the start for it (D4). The comparison of paths through links that 131 leaves to you (131 A14) also covers the secrets file: a link outside the spaces root that leads into it is not seen by K2.
- **222 (the reload and the gate).** A change of a secrets file alone checks no workflow again. A workflow that was accepted while a secret existed fails at the start of the step when the secret is gone.
- **231 (the system space).** The provider knows the spaces of `Spaces` only: `names` for `system` is `UnknownSpace`, and `fetch` with no names succeeds for every space (D20). Whether the system space gets secrets is yours to design.
- **232, 302 (install and the documentation).** A secrets file is created by a person, with the mode `0600` and the user of the daemon as its owner, outside every repository. To rotate a secret, write the new file next to the old one and rename it over it: a step that starts while a file is being written in place may read half of it. A change of the path needs a restart, like every change of a space file (131 D21); a change of the content does not. (Text of 136: the daemon now refuses a file whose owner is not its user, and a symbolic link on the path of a secrets file may be replaced by a rename while the daemon runs. What a person must know of both is in 136, section 13.)

## 11. Assumptions

Each is also in `docs/open-questions.md`, section `## 132-config-secrets`.

- A1. The key is `secrets_file`, in a space file only. The main file and the environment name no secrets file.
- A2. The path is absolute, and there is no default place.
- A3. The secrets file may not overlap the data root, the socket, the spaces root or the explicit folder of its own space. The apps roots and the folders of other spaces are not compared.
- A4. Reading the configuration does not look at the secrets file, and the daemon starts without it.
- A5. The file is read at every use and nothing is kept, so a secret is rotated without a restart or a reload.
- A6. A secrets file that is named and missing is an error at every use, not an empty set of secrets.
- A7. A link to a regular file is followed.
- A8. A file whose mode gives a permission to the group or to others is refused. Access lists and the folders above are not checked. (Text of 136: the owner is checked, 136 D8; the old sentence named it among what is not checked.)
- A9. At most 1 048 576 bytes, UTF-8, an optional byte order mark.
- A10. The format of section 6, E1 to E11.
- A11. The first faulty line refuses the whole file, and a name defined twice is a fault.
- A12. A value has one line, is not empty and has at most 32 768 bytes.
- A13. A name is a `SecretName`; reserved names are left to 200.
- A14. Values are not cleared from memory when they are dropped.
- A15. `fetch` reads the file of the parent only when the own file does not define every asked name; a fault in the file of the parent therefore does not stop a step that needs nothing from it.
- A16. `fetch` with no names answers without looking at the space or at a file.
