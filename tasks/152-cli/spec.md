# 152-cli: specification

Design iteration 1. Board line: “CLI commands as a thin client of the socket, for people and for scripts. From 030 design review 1: no dependency on 165; its design says what `pero reload` prints for an entry without `file`, of any outcome, and holds it with an acceptance case that serves a `Dispatch` of its own, as `api_server/support.rs` does.” Part: API, CLI, MCP, crate `pero-api`. Depends on 158, 159 and 155 and on what they stand on, all merged.

The whole CLI does not fit one pull request. This task is its first slice; section 11 proposes the others.

## 1. Scope

In scope:

- The rules that every client command of `pero-api` keeps: what a command gets and returns, what it writes for a person and what for a script, how it fails, which exit code follows, and what it does when the daemon is of another version.
- The text rules: which characters never reach a terminal, and the layout of a table.
- One addition to the client: `Client::daemon_version`.
- Four new commands, as argument types and functions of `pero_api::cli`: `status`, `reload`, `secrets` and `vars`.
- One option for the command that exists: `pero run … --json`.
- The map of all commands of the first version (section 4) and the decisions that the later slices start from (section 11).

Out of scope:

- The crate `pero`. This task touches no file of it. The four new commands reach the binary through 166-cli-wire (section 5.9), and 300 takes the wiring over. `pero run --json` reaches the binary with this task, because `RunArgs` is already wired.
- Every other command of section 4: they are the slices 167 to 171.
- `pero daemon`, `pero wrapper`, `pero prune`, `pero install`, `pero ui`, `pero mcp`: commands of other tasks (020 and 300, 120, 230 and 233, 232, 160 and 162, 153).
- The daemon side of every command. The stub engine and the server are used as they are; no file of `crates/pero-api/src/stub/` or `crates/pero-api/src/server/` changes.
- Contracts, configuration, the acceptance harness in `tests/acceptance/src/`.
- Features of the second and third wave (`CLAUDE.md`, “Scope”): the CLI has no command and no option for any of them.

## 2. What exists

- `pero_api::client::Client` (020, 150): `new(socket)`, `socket()`, `post(target, body)`, `call::<C>(&request)`, and `ClientError`. One connection per request. Its items are only added to until 300 (020, D2); 153 and 160 use them.
- `pero_api::cli` (020): `RunArgs { space, workflow }`, `run(args, client, out)`, which calls `run_start` without parameters and writes the run id and a line feed, and `CliError { Client, Output }`.
- The binary (020, 233): `crates/pero/src/main.rs` has the variants `Daemon`, `Run(RunArgs)`, `Prune`, `Wrapper`. For `run` it builds a `Client` from the setting `socket` and calls `pero_api::cli::run` with the locked standard output. An `Err` of any command is written as one line, `pero: ` followed by the text of the error and of every source, joined by `: `, and the exit code is 1. A wrong usage is the answer of `clap` with the exit code 2, and the help and the version have the code 0.
- Frozen by the acceptance cases of 020: `pero run <SPACE> <WORKFLOW>`, the run id alone on the first line of standard output, the codes 0, 1 and 2, the prefix `pero: `, and that the line about a daemon that cannot be reached names the socket.
- The stub engine `pero_api::stub` serves all nineteen commands (154, 151, 155, 156, 158, 159). The server `pero_api::server` serves any `Dispatch`.

## 3. Decisions

- **D1. This task is the first slice.** It holds the rules of all commands and the daemon group, which the board line asks for by name (`pero reload`). `CLAUDE.md`, “A task fits one pull request that a reviewer can read in one session”. Section 11.
- **D2. The crate `pero` is not touched.** A command is a library function, tested in the test process; a small task in the crate `pero` adds the variants. `CLAUDE.md`, “Work inside the crate your task owns”; the same line was drawn for `pero ui` (160, D1, wired by 162) and for `pero prune` (230, wired by 233). Section 5.9 is what the wiring calls.
- **D3. One argument type and one function for each command.** `CLAUDE.md`, “Commands”: a crate exposes the `clap` arguments type of a command and an async function that runs it. The crate exposes no enum of subcommands: the list of commands belongs to the crate `pero`.
- **D4. A command gets a `Client` and never looks for the socket.** The binary builds the client from the setting `socket`: today from its own stub settings (`PERO_DAEMON_SOCKET`), and from 300 on from `pero_config::ClientConfig::load`, which reads the main file that `--config` or `PERO_CONFIG` names, lets `PERO_DAEMON_SOCKET` override it, and defaults to `pero.sock` in the data root (130, its note for the clients). `pero-api` does not depend on `pero-config`, and no command has an option for the socket. `CLAUDE.md`, “Settings”. Assumption A10.
- **D5. Two outputs: a text for a person, and with `--json` the answer of the daemon as one line of JSON.** The concept names no machine output for the CLI; its API is JSON, and the answer types are contracts with a published form, so the answer itself is the one output that a script can rely on. The text for a person is not an interface: a later task may change it. The one exception is the first line of `pero run`, which 020 froze. Assumption A1.
- **D6. Three exit codes and no more: 0, 1 and 2.** A command that fails returns an error, and the binary turns every error into one line and the code 1 (020, A11). The code of an API error does not choose the exit code. `CLAUDE.md`, “Commands”; 013, its note for 152 leaves the choice here. Assumption A2.
- **D7. An error of the daemon is written as its message, and nothing else.** The message of an `ApiError` is a sentence for a person or an agent (013). The code is not written, and `--json` does not change how an error is written. Assumption A3.
- **D8. A failure that a difference of versions explains is checked against `daemon_status`.** 016, its note for 152: after an answer that does not read, or `unknown_command` or `bad_request` for a request that the CLI built, the client asks `daemon_status`, reads the version with `daemon_version`, and says so when it differs. 013, its note for 152, said “the daemon may be of another version”; with the check the CLI says it only when it is true. Assumption A8.
- **D9. No value of an answer reaches a terminal with a character that can change it.** 023, 101, 220, 221, 015 and 158 each hand a value over with that warning: a path, a working directory, a message, a variable. One rule covers all of them, in both outputs. The rule is about what a command writes to its writer. The line of an error is written by the binary, and a message of the daemon can name a value too; `safe_text` is public so that 166 puts that line through the same rule (section 13). Assumption A4.
- **D10. `pero reload` prints every entry in the order of the answer, and an entry without `file` has the words `(no file)` in the place of the path, whatever its outcome.** 030, its note for 152: never an empty path, and such an entry is no failure. 023, its note: a rejected `file` can be a folder, so the line does not call it a workflow file. Assumption A5.
- **D11. `pero reload` fails, with the code 1, exactly when an entry is `rejected`.** 023 and 016, their notes for 152. The entries are written first.
- **D12. An answer of a reload without entries is read with `daemon_status`.** 016, its note: such an answer reads as “everything is accepted”, which is wrong when no space was reloaded. Assumption A6.
- **D13. A command writes its output once, when it has every answer it needs.** So a failure leaves nothing half written, and a test counts the writes. A command that follows a log (169) is the exception that its own specification makes.
- **D14. The names of the commands are flat verbs, one for each API command** (section 4). `pero run` cannot become a group, because 020 froze its form. The schedule is resumed with `pero unpause` and a run with `pero resume`: one verb for both, told apart by a third argument, would resume a schedule when the variable of a script that holds a run id is empty. Assumption A9.
- **D15. The client halves of `pero check`, `pero apply` and `pero delete` belong to this part, in slice 171.** 221 (its scope and A16), 220 (its scope) and 016 (its note for 152) already place them in `pero-api`; the rows of 222, 223 and 225 are the daemon side. Section 11 has the rule for the root of the clone, which 016 left to 152. Assumption A11.
- **D16. No new crate.** Section 8.
- **D17. The acceptance cases start the binary only through `Sandbox`, and only for `pero run`.** Section 7. 027, section 12.
- **D18. The marker of ruling 4 of the design review of 159 is placed by this design.** The sentence “the stub never answers `internal`” in `tasks/151-api-runs/spec.md` (sections 7 and 12), `tasks/154-api-stub/spec.md` (section 7) and `tasks/158-api-stub-run-log/spec.md` (section 7) gets a marker that begins “(Text of 159:”. It changes no statement and no test.

## 4. The commands of the CLI

Every command of the table is a thin client: it reads no state file and knows no file layout, and everything it shows comes from the API on the Unix socket (`CLAUDE.md`, “Design rules”). `pero check` and `pero apply` read one file, the workflow file that the person names. Every command has `--json`.

| Command | Arguments | API command | Slice |
| --- | --- | --- | --- |
| `pero status` | none | `daemon_status` | 152 |
| `pero reload` | `[SPACE]` | `daemon_reload`, and `daemon_status` when the answer has no entry | 152 |
| `pero secrets` | `SPACE` | `secret_names` | 152 |
| `pero vars` | `SPACE` | `space_vars` | 152 |
| `pero run` | `SPACE WORKFLOW`, and `--param NAME=VALUE` any number of times | `run_start`, and `workflow_show` when a parameter is given | exists; `--json` 152; `--param` 167 |
| `pero rerun` | `SPACE WORKFLOW RUN_ID --from STEP` | `run_rerun` | 167 |
| `pero resume` | `SPACE WORKFLOW RUN_ID` | `run_resume` | 167 |
| `pero cancel` | `SPACE WORKFLOW RUN_ID` | `run_cancel` | 167 |
| `pero runs` | `[SPACE [WORKFLOW]] [--active] [--limit N]` | `run_list`, walked by `next` | 168 |
| `pero show` | `SPACE WORKFLOW RUN_ID` | `run_show` | 168 |
| `pero logs` | `SPACE WORKFLOW RUN_ID STEP [--attempt N] [--tail N] [--search TEXT] [--follow]` | `run_log`, and `run_show` once when a follow ends | 169 |
| `pero workflows` | `[SPACE]` | `workflow_list` | 170 |
| `pero workflow` | `SPACE WORKFLOW` | `workflow_show` | 170 |
| `pero schema` | none | `workflow_schema` | 170 |
| `pero pause` | `SPACE WORKFLOW` | `workflow_pause` | 170 |
| `pero unpause` | `SPACE WORKFLOW` | `workflow_resume` | 170 |
| `pero check` | `SPACE FILE [--source-root DIR]` | `workflow_check` | 171 |
| `pero apply` | `SPACE FILE [--source-root DIR] [--base-version N]` | `workflow_apply` | 171 |
| `pero delete` | `SPACE WORKFLOW` | `workflow_delete` | 171 |

The names and the arguments of the slices 167 to 171 are the start of their designs; each is fixed by the specification of its own task.

## 5. Interface

All of it is in the crate `pero-api`.

### 5.1 The module `pero_api::cli`

```rust
/// The version of this build of pero, as `daemon_status` of a daemon of the same build names it.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The option that every client command has.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, clap::Args)]
pub struct OutputArgs {
    /// Print the answer of the daemon as one line of JSON, for a script.
    #[arg(long)]
    pub json: bool,
}

/// The arguments of `pero run`.
#[derive(Debug, Clone, PartialEq, Eq, clap::Args)]
pub struct RunArgs {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The name of the workflow.
    pub workflow: WorkflowName,
    #[command(flatten)]
    pub output: OutputArgs,
}

/// The arguments of `pero status`.
#[derive(Debug, Clone, Default, PartialEq, Eq, clap::Args)]
pub struct StatusArgs {
    #[command(flatten)]
    pub output: OutputArgs,
}

/// The arguments of `pero reload`.
#[derive(Debug, Clone, Default, PartialEq, Eq, clap::Args)]
pub struct ReloadArgs {
    /// Only this space. Without it: every space in which you are a member.
    pub space: Option<SpaceName>,
    #[command(flatten)]
    pub output: OutputArgs,
}

/// The arguments of `pero secrets`.
#[derive(Debug, Clone, PartialEq, Eq, clap::Args)]
pub struct SecretsArgs {
    /// The space.
    pub space: SpaceName,
    #[command(flatten)]
    pub output: OutputArgs,
}

/// The arguments of `pero vars`.
#[derive(Debug, Clone, PartialEq, Eq, clap::Args)]
pub struct VarsArgs {
    /// The space.
    pub space: SpaceName,
    #[command(flatten)]
    pub output: OutputArgs,
}

pub async fn run(args: RunArgs, client: &Client, out: &mut dyn Write) -> Result<(), CliError>;
pub async fn status(args: StatusArgs, client: &Client, out: &mut dyn Write) -> Result<(), CliError>;
pub async fn reload(args: ReloadArgs, client: &Client, out: &mut dyn Write) -> Result<(), CliError>;
pub async fn secrets(args: SecretsArgs, client: &Client, out: &mut dyn Write) -> Result<(), CliError>;
pub async fn vars(args: VarsArgs, client: &Client, out: &mut dyn Write) -> Result<(), CliError>;

/// `S` of section 5.4: the text as a terminal may show it.
pub fn safe_text(text: &str) -> String;
```

`Write` is `std::io::Write`, `Client` is `pero_api::client::Client`, and `SpaceName` and `WorkflowName` are those of `pero_contracts`. No argument type is `#[non_exhaustive]`: a test builds one as a literal. Every field of an argument type is public. `OutputArgs` has no short option. The signature of `run` and the two fields `space` and `workflow` of `RunArgs` are unchanged, so `crates/pero/src/main.rs` compiles as it is. (Text of 167: from the merge of 167 the `RunArgs` of the code above has a fourth field, `#[command(flatten)] pub params: ParamArgs`, declared behind `output`; it holds the values of `--param`, and without `--param` it equals `ParamArgs::default()`. A literal of `RunArgs` names it. The three fields above and the signature of `run` are unchanged, and `crates/pero/src/main.rs` still compiles as it is; 167, section 5.1.)

### 5.2 The error

```rust
/// Why a client command failed.
#[derive(Debug, thiserror::Error)]
pub enum CliError {
    /// The daemon gave no answer, or answered with an error.
    #[error(transparent)]
    Client(#[from] ClientError),

    /// The output could not be written.
    #[error("cannot write the output")]
    Output(#[source] std::io::Error),

    /// The daemon answered with something that this pero does not read, and it names the
    /// version of this pero or none.
    #[error("{error}")]
    Unreadable {
        /// `ResponseError::Malformed`, whose text already holds the text of its cause.
        error: ResponseError,
    },

    /// A request failed in a way that a difference of versions explains, and the daemon
    /// names another version than this pero.
    #[error(
        "{error}: the daemon has the version {daemon} and this pero has the version {client}, so the daemon has to be restarted"
    )]
    OtherVersion {
        /// The version that `daemon_status` names.
        daemon: String,
        /// `VERSION`.
        client: &'static str,
        /// The failure of the request.
        error: Box<ClientError>,
    },

    /// An answer could not be written as JSON.
    #[error("cannot write the answer of {command} as JSON")]
    Json {
        /// `Command::NAME`.
        command: &'static str,
        #[source]
        source: serde_json::Error,
    },

    /// A reload rejected at least one entry. The entries were written.
    #[error("the reload has rejected entries: {rejected} of {entries}")]
    Rejected {
        /// How many entries have the outcome `rejected`.
        rejected: usize,
        /// How many entries the answer has.
        entries: usize,
    },
}
```

The first two variants exist and are unchanged. `Unreadable` and `OtherVersion` have no source: the field `error` is part of the text, so the line of the binary holds the text of a `serde_json` error once (013, N7 puts that text into the `Display` of `Malformed` and into its source, and a chain would write it twice).

The *line* of an error `e`, written `L(e)`, is the `Display` text of `e` followed, for every source in turn, by `: ` and the `Display` text of the source. It is what the binary writes after `pero: ` (020, A11).

### 5.3 The addition to `pero_api::client`

```rust
impl Client {
    /// The version that the daemon names in its answer of `daemon_status`, read without the
    /// rest of the answer. `None` when the daemon gives no such answer.
    pub async fn daemon_version(&self) -> Option<String>;
}
```

Nothing else of `client.rs` changes.

### 5.4 Text

A character is *unsafe* when it is a control character (U+0000 to U+001F and U+007F to U+009F), the line separator U+2028, the paragraph separator U+2029, or a character that reorders text (U+202A to U+202E and U+2066 to U+2069). It is the set that 220 keeps out of its messages.

`S(text)` is the text with every unsafe character replaced by its escape; `safe_text` returns it. The escape of U+000A is the two characters `\n`, of U+000D `\r`, of U+0009 `\t`, and of every other unsafe character `\u{`, its code point in lower-case hexadecimal digits without leading zeros, and `}`: U+001B becomes `\u{1b}` and U+202E becomes `\u{202e}`. No other character changes; a backslash stays one backslash.

`J(value)` is the text that `serde_json::to_string(&value)` gives, in which every unsafe character that is left is replaced by `\u` and its code point in four lower-case hexadecimal digits, followed by one line feed. `serde_json` itself escapes U+0000 to U+001F, so the replacement meets U+007F to U+009F and the eleven unsafe characters from U+2028 on. The result is one line, holds no unsafe character before its line feed, and reads back with `serde_json` as the same value.

A *table* is a header and rows, each a list of the same number of cells; a cell is a text that went through `S` and is never empty. The width of a column is the largest number of characters (`char`) among its cells, the header included. A line is the cells of one row in their order: every cell but the last is followed by spaces up to the width of its column and by two more spaces, and the last cell is followed by a line feed. No line ends with a space. A table without rows is not written.

### 5.5 `pero status`

For a person, with `a` the answer (`DaemonStatus`):

1. The line `daemon version ` and `S(a.version)`.
2. The line `steps: limit <limit>, running <running>, waiting <waiting>`, with the three numbers of `a.steps` in decimal.
3. When `a.spaces` is empty: the line `spaces: none`, and nothing more.
4. Otherwise an empty line and the table with the header `SPACE`, `LEVEL`, `MANAGED BY`, `PARENT`, `TIMEZONE`, `SCHEDULES` and one row for each space in the order of the answer: the name, the level (`reader`, `member`, `administrator`), the mode (`folder`, `api`), the parent or `-`, the time zone, and `on` or `off` for `schedules_on`.
5. When at least one space has a pool: an empty line and the table with the header `SPACE`, `POOL`, `LIMIT`, `RUNNING`, `WAITING` and one row for each pool of each space, the spaces in the order of the answer and the pools of a space in the order of their names: the space, the pool and the three numbers in decimal.

With `--json`: `J(a)`.

### 5.6 `pero secrets` and `pero vars`

`pero secrets SPACE`, for a person: one line for each name of the answer, in its order, with the name alone. Nothing is written when the space has no secret. With `--json`: `J` of the answer (`SecretNamesResponse`).

`pero vars SPACE`, for a person: one line for each variable of the answer, in its order: the name, `=` and `S` of the value. Nothing is written when the space has no variable. With `--json`: `J` of the answer (`SpaceVarsResponse`).

### 5.7 `pero reload`

For a person, one line for each entry of the answer, in the order of the answer, made of these parts:

1. The outcome in eight characters: `accepted`, `rejected`, or `removed` and one space.
2. Two spaces and the name of the space.
3. Two spaces and the *place*: `S(file)` when the entry has a file, and otherwise the nine characters `(no file)`.
4. The *tail*, when it has at least one part: two spaces and its parts, joined by `, `. The first part is `workflow <name>`, when the entry names a workflow. The second part depends on the outcome and the version `n`: `version <n>` with `accepted`, `version <n> stays` with `rejected`, `last version <n>` with `removed`; and for an entry that is `rejected`, names a workflow and has no version: `no accepted version`. An entry that has no version and is not of that last kind has no second part.

After the line of an entry, one line for each of its findings, in their order: four spaces and `S` of the `Display` text of the finding (016: the step key, a colon and a space in front of the message when the finding is about one command).

After the last entry, the line `<a> accepted, <r> rejected, <m> removed`, with the number of entries of each outcome in decimal.

When the answer has no entry, the command asks `daemon_status` and writes one line. `R` is the set of the spaces of that answer that are managed through their folder and in which the caller has the level `member` or `administrator`; when the command named a space, only that space can be in `R`.

- `R` is not empty: `nothing changed: every workflow file of the reloaded spaces is accepted as it is`
- `R` is empty and the command named a space: `no space was reloaded: the space <space> is not managed through its folder`
- `R` is empty and the command named none: `no space was reloaded: you are a member of no space that is managed through its folder`

With `--json`: `J` of the answer (`DaemonReloadResponse`), also when it has no entry; `daemon_status` is not asked.

### 5.8 `pero run`

For a person, as today: the run id and a line feed. With `--json`: `J` of the answer (`RunResponse`).

### 5.9 What 166 and 300 call

The variants of `Commands` in `crates/pero/src/main.rs`, with the lines of the help:

```rust
/// Shows the daemon: its version, its load and the spaces that you see.
Status(pero_api::cli::StatusArgs),
/// Makes the daemon read the workflow files of folder-managed spaces now.
Reload(pero_api::cli::ReloadArgs),
/// Lists the names of the secrets that a step of a space may name.
Secrets(pero_api::cli::SecretsArgs),
/// Lists the variables of a space.
Vars(pero_api::cli::VarsArgs),
```

Each arm is the arm of `Run`: the client from the setting `socket`, the locked standard output, the function of 5.1, and `?`. `reads_config` answers for the four as it answers for `Run`: `false` until 300 gives the clients the configuration. The exit codes are those of `CLAUDE.md` and nothing else: 0 for `Ok`, 1 with the one line `pero: ` and `L(e)` for an `Err`, 2 for a wrong usage. `pero reload` with a rejected entry therefore ends with its entries on standard output, the line `pero: the reload has rejected entries: <r> of <n>` on standard error, and the code 1. The functions and the client write no log record. So at the log levels `error`, `warn` and `info` the standard error of a failed command is that one line; at `debug` and `trace` records of other code may stand before it, and never on standard output (130, its note for the clients).

## 6. Behaviour

“The daemon” is whatever answers on the socket of the client. A *request* is one call of `Client::call` or `Client::post`.

### Every command

- G1. A command function does its work through the `Client` it is given and writes only to `out`. It reads no file, no environment variable and no clock, starts no process, and writes no log record.
- G2. A command writes to `out` at most once, with one call of `write_all`, and only after its last request was answered. When it returns an error it has written nothing, with the one exception of RL8.
- G3. Without `--json` a command writes the text for a person of its section in 5.5 to 5.8. Every text that comes from an answer and is not a name of a base type or a number goes through `S`.
- G4. With `--json` a command writes `J` of the answer of its command and nothing else.
- G5. A write that fails gives `CliError::Output` with the error of the writer.
- G6. `OutputArgs` parses `--json` as a flag without a value. Giving it twice, or with a value, is a wrong usage. The flag may stand before, between or after the positional arguments.
- G7. A wrong usage of an argument type is an error of `clap` whose `exit_code()` is 2 and which is meant for standard error; `--help` is an error of `clap` whose `exit_code()` is 0, and its text names `--json`.
- G8. The CLI has no command, no argument and no option for a feature outside the first version (`CLAUDE.md`, “Scope”).

### Errors

- E1. A request that gets no answer fails the command with `CliError::Client` and the `ClientError` of the request: `Connect` when the socket cannot be connected to, `Transport` when the daemon did not answer. `L` of a `Connect` starts with `cannot connect to the daemon on the socket <path>: `.
- E2. A request that the daemon answers with an error whose code is not `unknown_command` and not `bad_request` fails the command with `CliError::Client(ClientError::Response(ResponseError::Api(error)))`. `L` of it is the message of the error, unchanged. The command sends no further request.
- E3. No answer is retried, and no command waits.

### The version of the daemon

- V1. `Client::daemon_version` sends one request, `POST /v1/daemon_status` with the body `{}`. It returns `Some(version)` when the status of the answer is 200 and `pero_contracts::api::daemon_version` reads a version from the body, and `None` in every other case: no answer, another status, a body without a version. It returns no error.
- V2. When a request of a command fails with `ResponseError::Malformed`, or with an `ApiError` whose code is `unknown_command` or `bad_request`, the command calls `Client::daemon_version` once, and sends nothing after it.
- V3. When that call returns a version that is not equal to `VERSION`, as texts, the command fails with `CliError::OtherVersion { daemon, client: VERSION, error }`, where `error` is the failure of the request.
- V4. Otherwise the command fails as without the check: a `Malformed` gives `CliError::Unreadable { error }`, and an `ApiError` gives the error of E2. A `ResponseError::Malformed` never leaves a command inside `CliError::Client`.
- V5. V2 to V4 hold for every request of a command, the `daemon_status` of `pero status` and of RL5 included. A command calls `Client::daemon_version` at most once.

### `pero status`

- ST1. It sends one request, `daemon_status`, with a request that `serde_json` writes as `{}`.
- ST2. Without `--json` it writes the text of 5.5; with it, `J` of the answer.

### `pero secrets` and `pero vars`

- SE1. `pero secrets SPACE` sends one request, `secret_names`, for that space, and writes what 5.6 says. For a space without a secret it writes nothing without `--json`, and returns `Ok`.
- VA1. `pero vars SPACE` sends one request, `space_vars`, for that space, and writes what 5.6 says. For a space without a variable it writes nothing without `--json`, and returns `Ok`.

### `pero reload`

- RL1. It sends `daemon_reload` first: without a space when the command names none, and with the space that it names.
- RL2. Without `--json` it writes one line for each entry and the lines of its findings, as 5.7 says, in the order of the answer. It sorts nothing and joins nothing: two entries of one file are two lines.
- RL3. An entry without `file` has `(no file)` as its place, with every outcome. No line has an empty place.
- RL4. After the entries it writes the line of the three counts.
- RL5. When the answer has no entry and `--json` is not given, it sends `daemon_status` and writes the one line of 5.7 for `R`. When that request fails, the command fails with the error of that request (E1, E2, V2 to V4) and writes nothing. The reload itself has taken effect; a second `pero reload` is harmless (016, B41).
- RL6. With `--json` it writes `J` of the answer and sends no second request.
- RL7. When no entry is `rejected`, it returns `Ok`, also when no space was reloaded.
- RL8. When at least one entry is `rejected`, it writes its output as RL2 to RL4 or RL6 say and then returns `CliError::Rejected { rejected, entries }` with the two counts.

### `pero run`

- RN1. Without `--json` it does what it did: one request, `run_start`, without parameters, and the run id and a line feed as its output. (Text of 167: from the merge of 167 this is `pero run` without `--param`, for which RN1 to RN3 hold as written; with `--param` the command asks `workflow_show` first and sends the parameters with `run_start`; 167, RUN1 and RUN2.)
- RN2. With `--json` it writes `J` of the answer.
- RN3. E1 to E3 and V2 to V5 hold for it as for every command.

## 7. How the acceptance cases run the commands

The cases are a new target, `tests/acceptance/tests/cli/`. They start no daemon: what answers is a server of the harness in the test process, `Served`, with the stub engine or with a `Dispatch` of the target’s own.

- **A command that the binary does not have yet** (`status`, `reload`, `secrets`, `vars`) runs in the test process: the case calls the function of 5.1 with a `Client` on the socket of a `Sandbox` and a writer of its own, inside `within` of the harness, on a test runtime of the flavor `local`. Arguments are parsed by a wrapper of the target, a `clap::Parser` that flattens the argument type, so a case holds the grammar that 166 will put behind `pero <command>`.
- **`pero run`** runs as a process, through `Sandbox::pero(&["run", …])` and nothing else: the sandbox gives the process its socket, and the case serves that socket with `Served`. No file of the target names the executable, builds a `Command` of its own, or starts `pero` by its name (027, section 12). The search of 027 (`pero_exe`, `get_program`, `get_envs`, `current_exe`) finds nothing in the target.
- **A `Dispatch` of the target’s own**, `Canned` in its `support.rs`, answers a command with a status and a body that the case gives, and records the name and the body of every request. It is how the cases see an entry without `file` (the stub refuses such a record until 165), an answer that does not read, a daemon of another version, and which requests a command sends. `tests/acceptance/tests/api_server/support.rs` has the model, `Script`.
- No case waits for time: a command of this slice never sleeps. The only waits are those of `Served`, of `Sandbox::run` and of `within`, which have the watchdog of the harness.

What the harness needs: nothing in `tests/acceptance/src/`. One line is added to `tests/acceptance/Cargo.toml`, under `[dev-dependencies]`: `clap = { workspace = true }`, for the wrapper. The acceptance test author adds it. If the design review refuses the line, the cases of the arguments (1 to 6 of `test-cases.md`) become unit cases of the developer and every other case builds its argument value as a literal; nothing else changes.

## 8. Dependencies

No crate is new to the workspace.

- `crates/pero-api/Cargo.toml` may list `serde` (`workspace = true`), for the bound `Serialize` of the one function that writes an answer as JSON. It is in the workspace list and already in the build through `serde_json`.
- `tests/acceptance/Cargo.toml` gets `clap` as a development dependency (section 7).

## 9. Files this task may touch

The developer:

- `crates/pero-api/src/cli.rs`, which may become `crates/pero-api/src/cli/mod.rs` with private modules beside it (moved with `git mv`).
- `crates/pero-api/src/client.rs`: the one function of 5.3, and nothing removed or changed.
- `crates/pero-api/src/lib.rs`: the text of the crate.
- `crates/pero-api/src/tests.rs` and files under `crates/pero-api/src/tests/`: the unit tests, and the literal of `RunArgs` in the tests that exist.
- `crates/pero-api/Cargo.toml`: section 8.
- `tasks/152-cli/notes.md`.

The acceptance test author: `tests/acceptance/tests/cli/` and the one line of `tests/acceptance/Cargo.toml`.

This design: `tasks/152-cli/`, `docs/open-questions.md`, and the four markers of D18.

Not touched: every file of `crates/pero`; `crates/pero-api/src/stub/` and `crates/pero-api/src/server/`; every other crate; `tests/acceptance/src/`; the frozen tests of every other task.

## 10. Size

Five argument types, five functions of which four are new, four error variants, one client function, the two text functions and the table. The acceptance target has 52 cases, most of them a seed or a body and one comparison.

## 11. Split

The main session adds these to the board when the design review confirms them. Every slice but 166 and 172 is in `pero-api` and depends on 152 alone: its rules (section 6, “Every command”, “Errors”, “The version of the daemon”) and its text functions are what each of them starts from. None of 167 to 171 depends on another of them, so they can run side by side; they meet in `cli/mod.rs` only by adding a module each.

- **166-cli-wire** (crate `pero`). Adds the four variants of section 5.9 to the binary, with the cases that run `pero status`, `pero reload`, `pero secrets` and `pero vars` as processes: the help that lists them, one success and one failure each, the exit code 1 of a rejected reload with its entries on standard output, and `--config` with them. It also writes the line of an error through `safe_text` (section 13). Depends on 152. Leaves the configuration of the clients to 300.
- **167-cli-run-changes.** `pero run --param`, `pero rerun`, `pero resume`, `pero cancel`. A parameter given as text becomes a `ParamValue` from the definitions that `workflow_show` returns (013 and 011, their notes). Its cases keep off what the stub only models (159, design review 1, F2): a second resume, the status in the answer of a resume or a cancel, a run that stays `queued`, the parameters of a rerun, the texts of 159, 5.5. Depends on 152.
- **168-cli-runs.** `pero runs` and `pero show`. The list is walked until an answer has no `next`, and a short or empty answer is not its end (021, its note). `pero show` prints the context of a run and every attempt of every step, with `log_stop` (024) and the resolved working directory, everything through `S` (101, 220). Depends on 152.
- **169-cli-logs.** `pero logs` with `--attempt`, `--tail`, `--search` and `--follow`. It starts from the decisions below. Depends on 152.
- **170-cli-workflows.** `pero workflows`, `pero workflow`, `pero schema`, `pero pause`, `pero unpause`. Depends on 152.
- **171-cli-check-apply.** `pero check`, `pero apply`, `pero delete`: the client halves (D15). It starts from the decisions below. Depends on 152, and on 163 while the board has that task open, because 163 changes what the stub answers to an apply.
- **172-cli-wire-rest** (crate `pero`). The variants of 167 to 171 in the binary, with cases that run them as processes. Depends on those it wires; the main session may cut it into one task for each slice as they merge.

**153-mcp** depends on 152 and on none of 166 to 172: it needs the client, `Client::daemon_version` and the rule of V2 to V4, and it has its own command.

### Decisions that 169 starts from: following a log

The concept: “A request returns the lines after a given position. A client polls every one or two seconds; there is no streaming connection.”

- The function is `logs(args, client, clock: SharedClock, out)`. It is the one command that gets the clock, and the one that writes more than once: the entries of every answer are written when the answer arrives.
- The first request has no `after` and returns the tail. Every later request names the attempt of the first answer and has `after` equal to the `next` of the answer before it.
- While an answer has `more` true, the next request is sent at once, also after an answer without entries. When `more` is false and `ended` is false, the command sleeps `clock.sleep` for 2 seconds and asks again. It waits at no other place (021, its note).
- When `more` is false and `ended` is true, the follow ends: the command sends one `run_show`, and when the attempt that it followed has a `log_stop`, it writes one more line that says that the log is incomplete and why (024, its note). It returns `Ok`.
- It follows one attempt. A retry of the step is another attempt, which a second command follows.
- A request that fails ends the follow with that error. A person ends it with the interrupt key; the command installs no signal handler.
- A `continued` entry is joined to the entry before it without a line feed; the note of a gap is written in words on a line of its own, and an entry that continues behind a note stands alone (015, 121, 123, 158, their notes). Every text goes through `S`.
- A test drives it without waiting for time. In the test process the clock is a `ManualClock`: the case waits until `pending_sleeps()` is 1, which is an event and not a length of time, changes the run with `Stub::set_run`, and advances the clock by the interval. As a process, the command takes its time from `PERO_TEST_CLOCK`: the case serves a `Dispatch` that records requests, waits for the next `run_log` request, changes the run and moves the clock file. `Sandbox::run` blocks until the process ends, so that case needs a way to act while the process runs; 169 and 172 describe it as a change of the harness for their own design review.

### Decisions that 171 starts from: the file and the root of the clone

- `pero check SPACE FILE` and `pero apply SPACE FILE` read the file and send its text. A file of more than `MAX_REQUEST_BYTES` bytes is refused before anything is sent (020, its note).
- Both send `source_root`. It is the absolute path of the folder that holds the `pero` folder of the file: for `<root>/pero/<name>`, it is `<root>`. `--source-root DIR` names another. A file that does not lie directly in a folder named `pero`, given without the option, is sent without `source_root`. This is the question that 016 left to 152.
- `pero check` fails with the code 1 when the report has a finding, after it has written the report. `pero apply` that is answered `invalid` writes the message and says that `pero check` gives every finding; it does not call `workflow_check` itself (016, its note).
- `pero apply` sends no base version unless `--base-version N` gives one, and its output says which version replaced which and who made the change before (the concept, “Agents working at the same time”).

## 12. The notes of earlier tasks

What each earlier specification handed to 152 or to 153, and what this design does with it.

- **013, section 11.** The conversion of a parameter: 167. The exit code of an error code: D6, one code for all. `pero logs --follow`: 169, with the decisions of section 11. `ResponseError::Malformed` and the version: D8, V2 to V4. Bytes that masking holds back from a follower: 169.
- **016, section 11.** The check of the version after an answer that does not read or after `unknown_command` or `bad_request`: D8, V1 to V5. `pero reload` exits 1 for a rejected entry: D11, RL8. An answer without files when no space was reloaded: D12, RL5. Two entries of one file in the order of the answer: RL2. The file and the root of `pero check` and `pero apply`, `invalid` of an apply, the schema: 171 and 170, with the decisions of section 11.
- **020, D2 and its note.** The items of `client` are only added to: 5.3, and case 58 of `test-cases.md`. What 020 froze of `pero run` stays: RN1. A command that sends a file compares its size first: 171.
- **021.** The walk of a list and the loop of a log: 168 and 169.
- **023.** Every entry is printed and a rejected entry gives the code 1: RL2, RL8. A rejected `file` can be a folder or the folder of the space, without a workflow: the line shows the path and the findings and calls it nothing (5.7). A `file` can hold a control character: `S`. A space whose folder is missing fails every reload: RL8 holds for it as for every rejected entry.
- **024.** `log_stop`: 168 for `pero show`, 169 for the end of a follow.
- **030, section 14.** An entry without `file`: D10, RL3, and the acceptance case that the board line asks for, case 23, with case 24 for the other two outcomes. It is no failure: RL7. Without 165 the stub cannot show it: the cases serve a `Dispatch` of their own.
- **032.** Nothing to show.
- **130 and 133.** A client calls `ClientConfig::load`: D4, done by the binary from 300 on. The statement about standard error and the log level: section 5.9, its last two sentences, and G1.
- **150.** One request on one connection, a refused connection reads as a daemon that does not run, `unavailable` while the daemon stops: E1, E2; nothing is retried (E3).
- **151, section 12, and ruling 4 of the design review of 159.** The hints for seeds and for what a case may not rest on: 167 and 168. The sentence about `internal`: D18.
- **154.** The stub is served with `Served`, and the seed names the user of the test: the conventions of `test-cases.md`. Another version is seeded, or canned: cases 40 to 46.
- **155.** How each answer of a reload is reached: cases 28 to 36. Its F2: no case compares a text of the stub. A finding of an unreadable path is the text that the case seeded; every folder-managed space that a case reloads has its folder stated.
- **156.** 171.
- **158.** 169.
- **159, section 12, and F2 of its design review.** Case 47 and case 48 start one run and compare nothing that a daemon may answer otherwise: not the status, not a second start, not the interval. 167 has the rest.
- **101, 220, 221, 015, 121, 123.** Values that can hold control characters: D9. What each of them prints: 168, 169, 171.
- **011 and 122.** The conversion of an option text is the client’s: 167. The name `pero show`: section 4.

## 13. Notes for other tasks

- **166 and 300:** section 5.9. The line of an error is written by `main` of the binary as it is today, also for `pero run`: a message of the daemon that held a control character would reach the terminal. 166 writes the text behind `pero: ` through `pero_api::cli::safe_text`, for every command of the binary; it is a change of `crates/pero/src/main.rs` and therefore not made here.
- **153:** `Client::daemon_version` and V2 to V4 are the rule for a daemon of another version; use them as they are, so that the CLI and the bridge say the same.
- **167 to 171:** a new command is an argument type with `#[command(flatten)] pub output: OutputArgs` and a function with the signature of 5.1; it keeps G1 to G8, E1 to E3 and V2 to V5, writes every text of an answer through `S`, and lays tables out as 5.4 says. A command that fails after it has written (as `pero check` with findings will) gets a variant of `CliError` of its own, as `Rejected` is.
- **Contracts, not asked for now:** 013, N7 puts the text of the `serde_json` error into the `Display` of `ResponseError::Malformed` and into its source, so a chain writes it twice. This task keeps the doubled text out of the CLI (`Unreadable`). `pero mcp` and `pero ui` meet the same error.
- **300:** a pipe that the reader closed gives `CliError::Output` and the line `pero: cannot write the output: …` with the code 1. Whether the binary ends quietly for that one cause is its decision.

## 14. Assumptions

Recorded in `docs/open-questions.md` under `## 152-cli`.

- A1. The machine output is `--json`: one line, the answer of the API command. The text for a person is no interface.
- A2. The exit codes are 0, 1 and 2 for every client command.
- A3. An error of the daemon is written as its message; its code is not written, and `--json` does not change an error.
- A4. The unsafe characters and their escapes (5.4); a backslash is not doubled; `--json` escapes them too.
- A5. The line of a reload entry, `(no file)`, and the line of the counts (5.7).
- A6. A reload without entries asks `daemon_status`; “no space was reloaded” is no failure; a failure of that second request fails the command.
- A7. The texts of `pero status`, `pero secrets` and `pero vars` (5.5, 5.6); an empty list writes nothing.
- A8. The check of the version: when it is made, its texts, and that `Malformed` leaves a command as `Unreadable`.
- A9. The names of the commands (section 4), `pero unpause` among them.
- A10. No option for the socket.
- A11. `pero check`, `pero apply` and `pero delete` are client commands of this part; the root of the clone is the folder above `pero`, and `--source-root` names another.
- A12. A follow polls every 2 seconds by the clock, follows one attempt, and ends when it has ended or a request fails.
- A13. The split of section 11.
- A14. The acceptance cases parse arguments through a wrapper of their own, with `clap` as a development dependency of the acceptance crate.
