# 020-skeleton: specification

Design iteration 1. Board line: “End-to-end skeleton: the daemon on the socket, one step, one CLI command, one passing end-to-end test, the acceptance test harness”. Depends on 013 and 014.

## 1. Scope

In scope:

- The binary `pero` with three commands: `pero daemon`, `pero run <SPACE> <WORKFLOW>` and the hidden `pero wrapper`. One Tokio `LocalRuntime`, the clock from `pero_platform::clock_from_env()`, the logger, the exit codes.
- The one path: `pero run` calls `run_start` on the Unix socket; the daemon reads the workflow file, creates the run, answers, runs the one step of the workflow through `pero wrapper` and records the end in state files of the 012 types.
- The seams between crates that this path needs: the server and the client of `pero-api`, the command `run` of `pero-api`, the two ends of `pero-wrapper`, `pero_workflow::parse`.
- The acceptance test harness, the library of `tests/acceptance/`, and the acceptance tests of this task in `tests/acceptance/tests/skeleton/`.

Out of scope, each with its owner:

- Reading YAML with clear errors, validation, later-wave fields: 100, 101. Cron: 102.
- The state store interface, the final layout of the data root, active run markers, the accepted workflow copy with its version, the audit record, logs: 110, 111, 112.
- The timeout, the termination signal, the wait and the group kill, liveness of a process, log capture, masking: 120, 121. **This task signals no process from product code** (decision D9).
- The configuration file, built-in defaults, `--config` and `PERO_CONFIG`, space files, sources, variables, secrets: 130, 131, 132.
- The authentication and authorization interfaces and the access check: 140.
- The complete server (every command, graceful shutdown, a stale socket file), the stub engine of the API part, the other CLI commands, `pero mcp`: 150 to 153. `pero ui`: 160, 161.
- More than one step, dependencies, parameters, the context file handed to a step, working directory resolution, retries, hooks, notifications, rerun, cancel: 200 to 203. The schedule, limits, recovery after a restart: 210 to 212. Preflight, apply, reload: 220 to 222. Prune, the system space, install: 230 to 232.
- Joining the real parts and removing the stubs of this task; the final form of the daemon log: 300. Failure tests and the lightness budget tests: 301.

## 2. Decisions

- **D1. The path is `run_start`.** The one CLI command is `pero run <SPACE> <WORKFLOW>`, the one API command is `run_start` of 013, and the one step is the single step of the workflow the command names. Reason: it is the only command of 013 that makes the daemon run a step, and section 11 of the 013 specification names it for this task. The syntax of the CLI command is not in the concept: assumption A1.
- **D2. A seam in a part crate is as small as the path needs, and grows by addition.** The public items of section 5.2 to 5.6 are the seams. The task that owns a part (section 4) may add to its seam freely. It changes or removes an item of section 5 only in a pull request that also adapts the call site in `crates/pero/src/`, and its specification then lists that file. Reason: `CLAUDE.md`, “Roles and the loop” (work inside the crate your task owns) and “Tests” (the skeleton must build and pass after every task).
- **D3. What no part crate can offer yet stays private to `pero`.** The settings, the access rule, the backend, the run of the one step and the writing of state files are private modules of the crate `pero`, one module per later owner (section 4). They are not interfaces: 110, 130, 140 and 200 design theirs freely, and 300 deletes these modules when it joins the parts. Reason: a public stub interface in `pero-state`, `pero-config`, `pero-access` or `pero-engine` would fix a design that the owner has not made, with nothing behind it to test it against. The crates `pero-state`, `pero-config`, `pero-access`, `pero-engine`, `pero-scheduler`, `pero-preflight`, `pero-ops` and `pero-dashboard` are not touched.
- **D4. The transport does not know which commands a backend serves.** `pero_api::server::serve` takes a `Dispatch`, which gets the routed command, the caller and the body, and returns a status and a body. The skeleton gives it a `Dispatch` with one arm; 150 adds to `pero-api` a `Dispatch` with an arm for every entry of `COMMANDS` over the backend traits of 013 and 016, and `pero` keeps compiling with its own one until 300 switches. Reason: D2; the note for 150 in section 11 of the 013 specification (“a `match` on `info.name` picks the command”) then needs no change of this seam.
- **D5. Acceptance tests of this task freeze only what stays true in the finished product.** The skeleton test “must build and pass after every task” (`CLAUDE.md`, “Tests”), and acceptance tests are frozen. So an acceptance case asserts only behaviour that the concept, `CLAUDE.md` or an earlier specification already fixes, or that an assumption of section 11 names for its owner. Behaviour that exists only because something is a stub (an unserved command, a workflow the stub cannot run, a missing setting, the provisional layout) is checked by unit tests inside the crate that holds the stub, which the owner changes together with the stub. Acceptance tests read state through the 012 types and never through a path below the data root.
- **D6. Access before 140.** The backend admits every caller that the socket lets in, checks no level and never answers `forbidden`; it records as the actor the user that `pero_platform::user_by_uid` finds for the user id of the caller. This follows the advice of section 11 of the 013 specification and answers design review 1 of 013, finding 5. To keep “every caller that the socket lets in” narrow until 140 exists, the server gives the socket file the mode `0600`. 013 B1 holds; of B2 the half “the space does not exist” holds; B3 is not kept. No acceptance test relies on a caller being refused. Assumption A7.
- **D7. The workflow is read from the space folder when the run starts.** The file is `<spaces root>/<space>/pero/<workflow>.yaml`; the run gets `workflow_version` 1 and the hash of the bytes read; the bytes are copied into the run folder and the run uses these bytes. There is no accepted copy, no reload and no gate. This is a stub of what “Design rules” of `CLAUDE.md` asks (runs start from the accepted copy); 111, 221 and 222 build it and 300 joins it. Assumption A8.
- **D8. A workflow the stub cannot run is refused, not half run.** The stub runs a workflow that has one step with `id`, `run` and `timeout` and nothing else. Any other valid workflow is answered `unavailable`. The `timeout` is read and not enforced (120). Reason: a stub that runs one step of three and reports `success` would lie.
- **D9. No product code of this task sends a signal.** Stopping a step, the timeout and the group kill are 120. The daemon, when it is told to stop, exits and leaves a running wrapper and its step alone, which is also what “Steps survive a daemon restart” asks. `pero_platform::send_signal` is called only by the harness, under the rule of statement H11.
- **D10. The wrapper gets its work on standard input.** `pero wrapper` takes no arguments and reads one JSON document from standard input. Reason: `CLAUDE.md`, “One binary and the wrapper” (nothing secret in arguments; what passes between the two ends is private to `pero-wrapper`). Assumption A5.
- **D11. The shape of a command.** A crate that owns a command exposes `#[derive(clap::Args)] pub struct <Name>Args` and `pub async fn <name>(args: <Name>Args, …, out: &mut dyn std::io::Write) -> Result<(), <Name>Error>`, where `…` are the things the command needs, built by `pero`: a client, a clock. A command that prints nothing has no `out`. `pero` maps `Ok` to the exit code 0 and `Err` to one line on standard error and the exit code 1. This answers the note for 020 in section 9 of the 010 specification. Reason: `CLAUDE.md`, “Commands” and “Output and log”.
- **D12. The harness finds the binary by building it.** The acceptance crate cannot name the binary of another package: `CARGO_BIN_EXE_pero` exists only for tests of the package `pero`, artifact dependencies need the unstable `-Z bindeps` (checked with Cargo 1.101), and the place of a test executable below `target/` is not a fixed distance from `target/debug/pero`. So the harness runs `cargo build --workspace --bin pero --message-format=json` once per test process and takes the path from the output. A probe showed that this works from inside `cargo test`, takes about 30 ms when the binary is fresh, and builds the binary when it is not. With `--workspace` the features of the dependencies are unified as in the `cargo build --workspace` of `scripts/check.sh`, so that build is reused. The cost for `scripts/check.sh` is small: its build step has already built the binary, every acceptance test of this task has its own sandbox and daemon, so the tests run in parallel, and none waits for time to pass (X4).
- **D13. No split.** Section 10 gives the estimate.

Answers to the notes passed to this task:

| Note | Answer |
| --- | --- |
| 014: the runtime must enable the timer | M6 |
| 014: `clock_from_env()` returns a `Result` | M4 |
| 010, design review 2, finding 18: the watchdog helper holds the pause between polls | H1 |
| 010: the harness side of `PERO_TEST_CLOCK`; 014, design review 1, finding 9: an absolute path | H2, H4 |
| 010: the shape of “arguments type plus run function” | D11 |
| 010: a warning in the log when the daemon runs on the test clock | D3 of section 6 |
| 013: serve `run_start` with `route`, `decode_request`, `Handle<RunStartRequest>`, `encode_response`; call it with `command_path` and `decode_response`; S1 to S6 | T2 to T6, K2, E1 |
| 013, design review 1, finding 5: B1 to B3 before 140 | D6, E2, E3 |
| Safety of `send_signal` | D9, H11, and the conventions of `test-cases.md` |

## 3. Changes outside the crates

- `docs/open-questions.md` gets the section `## 020-skeleton` with the assumptions of section 11.
- `CLAUDE.md`, the root `Cargo.toml`, `clippy.toml`, `scripts/check.sh` and the contracts crate do not change.

## 4. Layout and ownership

| Crate | What this task adds | Real or stub | Who grows or replaces it |
| --- | --- | --- | --- |
| `pero` | `main.rs`: the top-level command, the clock, the runtime, the exit codes | Real | 300 adds the other commands as their crates deliver them |
| `pero` | `logger.rs` | Real, minimal | 300 (the final form of the daemon log); 130 names the log level setting |
| `pero` | `settings.rs`: five settings from the environment | Stub | 130; removed by 300 |
| `pero` | `backend.rs`: the `Dispatch` with one arm, the access rule of D6, the checks of `run_start` | Stub | 140 (access), 151 (the run commands against a stub engine, inside `pero-api`); removed by 300 |
| `pero` | `engine.rs`: the run of the one step | Stub | 200; removed by 300 |
| `pero` | `store.rs`: the provisional layout and the writing of state files | Stub | 110; removed by 300 |
| `pero` | `daemon.rs`: start, the two signals, stop | Real, minimal | 300; 212 (recovery), 232 (the service setup) |
| `pero-api` | `server`: the listener, one request, `Dispatch`, `answer` | Real, minimal | 150 |
| `pero-api` | `client`: `Client` | Real, minimal | 152; used by 153 and 160 |
| `pero-api` | `cli`: `RunArgs` and `run` | Real, minimal | 152 |
| `pero-wrapper` | `Launcher`, `StepStart`, `StartedStep`, `WrapperArgs`, `run_wrapper` | Stub behind the final seam | 120, 121 |
| `pero-workflow` | `parse` | Stub behind the final seam | 100 |
| `pero-acceptance` (`tests/acceptance`) | The harness in `src/`, the tests in `tests/skeleton/` | Real | Every later task extends the harness through its acceptance test author |

A stub module of `pero` may be replaced before 300 by the task that owns the part, when the specification of that task lists the file; otherwise 300 does it.

## 5. Interface

Everything in the code blocks is public unless a block says otherwise. The comments are the meaning of the items; the developer keeps them as documentation comments. No type is `#[non_exhaustive]`. Error enums derive `Debug` and `thiserror::Error`; the text after `#[error]` is the exact message.

### 5.1 The binary

```text
pero daemon
pero run <SPACE> <WORKFLOW>
pero wrapper                      (hidden from help)
pero --help | -h | --version | -V
```

The top-level `clap` type is private to `pero`: a `Parser` with the name `pero`, the version of the package, `arg_required_else_help`, and a `Subcommand` with `Daemon`, `Run(pero_api::cli::RunArgs)` and `Wrapper(pero_wrapper::WrapperArgs)`, the last one with `hide = true`. `clap` keeps its own `help` command and its help and version flags.

Exit codes: 0 success, 1 failure, 2 wrong usage (`CLAUDE.md`, “Commands”). No command of this task defines another.

Environment variables the binary reads, and nothing else from the environment:

| Variable | Read by | Meaning |
| --- | --- | --- |
| `PERO_TEST_CLOCK` | every command, through `clock_from_env()`; `daemon` also to pass it to the wrapper and to warn | The test clock file (014) |
| `PERO_DAEMON_SPACES_ROOT` | `daemon` | The spaces root: an absolute path |
| `PERO_DAEMON_APPS_ROOT` | `daemon` | The apps root: an absolute path |
| `PERO_DAEMON_DATA_ROOT` | `daemon` | The data root: an absolute path |
| `PERO_DAEMON_SOCKET` | `daemon`, `run` | The path of the Unix socket: an absolute path |
| `PERO_DAEMON_PATH` | `daemon` | The `PATH` that a step gets, taken as it is |

The setting names are `spaces_root`, `apps_root`, `data_root`, `socket` and `path` (assumption A2). In this task every one of them must be set where it is read: there is no file and no default (assumption A3).

Output forms, each pinned by an example in section 7:

- `pero run` on success writes the run id and a line feed to standard output.
- A command that fails writes one line to standard error: `pero: `, the `Display` text of the error, then for every source of the error in turn `: ` and its `Display` text, then a line feed.
- A log line is the `Display` text of the clock time, a space, the level as `ERROR`, `WARN` or `INFO`, a space, the message, a line feed. Lines of the levels `debug` and `trace` are not written.

### 5.2 `pero_api::server`

```rust
/// A Unix socket the daemon listens on.
pub struct Listener { /* private */ }

impl Listener {
    /// Creates the socket file at `socket` and listens on it. Called on the runtime.
    pub fn bind(socket: impl Into<std::path::PathBuf>) -> Result<Listener, BindError>;
    /// The path given to `bind`.
    pub fn socket(&self) -> &std::path::Path;
}

pub enum BindError {
    #[error("cannot listen on the socket {}", socket.display())]
    Bind { socket: std::path::PathBuf, #[source] source: std::io::Error },
    #[error("cannot set the permissions of the socket {}", socket.display())]
    Permissions { socket: std::path::PathBuf, #[source] source: std::io::Error },
}

/// Answers the requests that the server has routed.
pub trait Dispatch {
    /// The status and the body of the answer to one request. `command` is the entry that
    /// `pero_contracts::api::route` returned, `caller` the peer of the connection and `body`
    /// the whole body of the request, of at most `MAX_REQUEST_BYTES` bytes.
    async fn dispatch(
        &self,
        command: &'static pero_contracts::api::CommandInfo,
        caller: &pero_contracts::api::Caller,
        body: &[u8],
    ) -> (u16, Vec<u8>);
}

/// What a `Dispatch` does for the command `C`: reads the request, calls the backend and
/// writes the answer (013, statement S4).
pub async fn answer<C, B>(backend: &B, caller: &pero_contracts::api::Caller, body: &[u8]) -> (u16, Vec<u8>)
where
    C: pero_contracts::api::Command,
    B: pero_contracts::api::Handle<C>;

/// Serves the socket until `shutdown` completes.
pub async fn serve<D: Dispatch + 'static>(
    listener: Listener,
    dispatch: std::rc::Rc<D>,
    shutdown: impl std::future::Future<Output = ()>,
) -> Result<(), ServeError>;

pub enum ServeError {
    #[error("cannot accept a connection on the socket {}", socket.display())]
    Accept { socket: std::path::PathBuf, #[source] source: std::io::Error },
}
```

### 5.3 `pero_api::client`

```rust
/// A client of the daemon on a Unix socket.
#[derive(Debug, Clone)]
pub struct Client { /* private */ }

impl Client {
    pub fn new(socket: impl Into<std::path::PathBuf>) -> Client;
    /// The path given to `new`.
    pub fn socket(&self) -> &std::path::Path;
    /// Sends `POST <target>` with this body and returns the status and the body of the answer.
    pub async fn post(&self, target: &str, body: Vec<u8>) -> Result<(u16, Vec<u8>), ClientError>;
    /// Calls the command `C`.
    pub async fn call<C: pero_contracts::api::Command>(&self, request: &C) -> Result<C::Response, ClientError>;
}

pub enum ClientError {
    #[error("cannot connect to the daemon on the socket {}", socket.display())]
    Connect { socket: std::path::PathBuf, #[source] source: std::io::Error },
    #[error("the request {target:?} cannot be built")]
    Request { target: String, #[source] source: hyper::http::Error },
    #[error("the daemon on the socket {} did not answer the request {target}", socket.display())]
    Transport { socket: std::path::PathBuf, target: String, #[source] source: hyper::Error },
    #[error("the request of {command} cannot be written as JSON")]
    Encode { command: &'static str, #[source] source: serde_json::Error },
    #[error(transparent)]
    Response(#[from] pero_contracts::api::ResponseError),
}
```

### 5.4 `pero_api::cli`

```rust
/// Starts a run of a workflow and prints its run id.
#[derive(Debug, Clone, clap::Args)]
pub struct RunArgs {
    /// The space of the workflow.
    pub space: pero_contracts::SpaceName,
    /// The name of the workflow.
    pub workflow: pero_contracts::WorkflowName,
}

/// The command `pero run`.
pub async fn run(args: RunArgs, client: &crate::client::Client, out: &mut dyn std::io::Write) -> Result<(), CliError>;

pub enum CliError {
    #[error(transparent)]
    Client(#[from] crate::client::ClientError),
    #[error("cannot write the output")]
    Output(#[source] std::io::Error),
}
```

Both arguments are positional and required. `clap` reads them with `FromStr` of the two name types.

### 5.5 `pero_wrapper`

```rust
/// Starts steps through `pero wrapper`: the end of the wrapper that the daemon holds.
#[derive(Debug, Clone)]
pub struct Launcher { /* private */ }

impl Launcher {
    /// `executable` is the path of the `pero` executable. `test_clock` is the value of
    /// `PERO_TEST_CLOCK` in the daemon, when it is set.
    pub fn new(executable: impl Into<std::path::PathBuf>, test_clock: Option<std::ffi::OsString>) -> Launcher;
    /// Starts one attempt of one command. Returns when the wrapper process is started and has
    /// been given the step.
    pub async fn start(&self, step: StepStart) -> Result<StartedStep, StartError>;
}

/// One attempt of one command of a run, as the wrapper needs it.
#[derive(Debug, Clone)]
pub struct StepStart { /* private */ }

impl StepStart {
    /// `command` is given to `sh` as it is. `workdir` is the working directory, an absolute
    /// path. `result_file` is the absolute path of the file the wrapper writes the step result
    /// to; its folder exists. The environment is empty until `env` is called.
    pub fn new(
        run_id: pero_contracts::RunId,
        step: pero_contracts::state::StepKey,
        attempt: u32,
        command: impl Into<String>,
        workdir: impl Into<String>,
        result_file: impl Into<String>,
    ) -> StepStart;
    /// The whole environment of the command.
    pub fn env(self, env: std::collections::BTreeMap<String, String>) -> StepStart;
}

/// A started attempt.
#[derive(Debug)]
pub struct StartedStep { /* private */ }

impl StartedStep {
    /// The wrapper process: its id and its start as `pero_platform::process_start` gives it.
    /// `None` when the platform could not tell the start.
    pub fn process(&self) -> Option<&pero_contracts::state::ProcessRef>;
    /// Waits until the wrapper process has ended. The step result is then in the result file,
    /// or the attempt is lost.
    pub async fn wait(self) -> Result<std::process::ExitStatus, WaitError>;
}

pub enum StartError {
    #[error("cannot start the wrapper {}", executable.display())]
    Spawn { executable: std::path::PathBuf, #[source] source: std::io::Error },
    #[error("the step {step} cannot be written for the wrapper")]
    Encode { step: pero_contracts::state::StepKey, #[source] source: serde_json::Error },
    #[error("cannot give the step {step} to the wrapper process {pid}")]
    Handover { step: pero_contracts::state::StepKey, pid: u32, #[source] source: std::io::Error },
}

pub enum WaitError {
    #[error("cannot wait for the wrapper process {pid}")]
    Wait { pid: u32, #[source] source: std::io::Error },
}

/// The arguments of `pero wrapper`: none.
#[derive(Debug, Clone, clap::Args)]
pub struct WrapperArgs {}

/// The command `pero wrapper`: reads one step from `input`, runs its command and writes the
/// step result. `Ok` means that the result file is written.
pub async fn run_wrapper(
    args: WrapperArgs,
    clock: pero_contracts::SharedClock,
    input: &mut dyn std::io::Read,
) -> Result<(), WrapperError>;

pub enum WrapperError {
    #[error("cannot read the step from standard input")]
    Read(#[source] std::io::Error),
    #[error("standard input does not hold a step")]
    Input(#[source] serde_json::Error),
    #[error("cannot wait for the command of the step {step}")]
    Wait { step: pero_contracts::state::StepKey, #[source] source: std::io::Error },
    #[error("the step result cannot be written as JSON")]
    Encode(#[source] pero_contracts::state::WriteError),
    #[error("cannot write the step result file {path}")]
    Write { path: String, #[source] source: pero_platform::AtomicWriteError },
}
```

The document that `start` writes and `run_wrapper` reads is private to the crate. It is one JSON object that holds what `StepStart` holds, read with `deny_unknown_fields`.

### 5.6 `pero_workflow`

```rust
/// The workflow that the text of a workflow file holds.
pub fn parse(text: &str) -> Result<pero_contracts::workflow::Workflow, ParseError>;

pub enum ParseError {
    #[error("the workflow file is not valid")]
    Invalid(#[source] serde_saphyr::Error),
}
```

A caller outside the crate uses only `Display` and `source` of a `ParseError`, so 100 is free to replace its variants.

### 5.7 Private to `pero`

Nothing here is an interface between crates. The paths and messages are pinned because unit tests of `pero` and a reviewer check them.

The provisional layout of the data root (110 replaces it):

```text
<data root>/runs/<space>/<workflow>/<run id>/workflow.yaml       the bytes of the workflow file
<data root>/runs/<space>/<workflow>/<run id>/context.json        RunContext
<data root>/runs/<space>/<workflow>/<run id>/run.json            RunState
<data root>/runs/<space>/<workflow>/<run id>/steps/<step key>/state.json    StepState
<data root>/runs/<space>/<workflow>/<run id>/steps/<step key>/result.json   StepResult, written by the wrapper
```

The messages of the backend:

| Code | Message |
| --- | --- |
| `unauthenticated` | `no user has the user id <uid>` |
| `not_found`, the space | `no space <space> is visible to the caller` |
| `not_found`, the workflow | `the workflow <workflow> has no accepted version in the space <space>` |
| `unavailable`, the workflow | `the skeleton cannot run the workflow <workflow>: it runs one step with id, run and timeout, and nothing else` |
| `invalid` | `the workflow <workflow> has no parameter <name>` |
| `unavailable`, the command | `the skeleton does not serve the command <name>` |

The messages of the settings: `the setting <name> is not set: set the environment variable <VARIABLE>`; `the setting <name> is not valid UTF-8`; `the setting <name> is not an absolute path: <value>`.

The messages of the server (section 5.2) that no function of the contracts gives: `the request of <name> has more than 1048576 bytes` with the code `too_large`; `cannot read the user id of the peer of the connection` with the code `unauthenticated`.

### 5.8 The harness: the library `pero_acceptance`

Every item is exported from the root of the crate. A failure of a harness function is a panic with a message that names what failed; no function returns a `Result`. `Timestamp`, `Duration`, `RunId` and the state types are those of `pero_contracts`.

```rust
/// How long a wait may take before it ends a failing test.
pub const WATCHDOG: std::time::Duration = std::time::Duration::from_secs(60);
/// The pause between two polls of a wait.
pub const POLL_PAUSE: std::time::Duration = std::time::Duration::from_millis(5);
/// The time every sandbox starts at: `2026-12-25T03:00:00.000Z`.
pub fn t0() -> Timestamp;
/// The `PATH` that a step gets in a sandbox.
pub const STEP_PATH: &str = "/usr/bin:/bin";
/// A variable that every `pero` process of a sandbox gets, with the value `1`, and that no
/// step may see.
pub const CANARY_ENV: &str = "PERO_ACCEPTANCE_CANARY";

/// Calls `probe` until it returns `Some` and returns the value; pauses `POLL_PAUSE` between
/// two calls; panics with `what` when `WATCHDOG` has passed.
pub fn wait_for<T>(what: &str, probe: impl FnMut() -> Option<T>) -> T;

/// The path of the `pero` executable of this workspace, built on the first call.
pub fn pero_exe() -> &'static std::path::Path;

/// A test clock file.
pub struct TestClock { /* private */ }
impl TestClock {
    /// Creates the file with this time. `path` is absolute.
    pub fn create(path: impl Into<std::path::PathBuf>, now: Timestamp) -> TestClock;
    pub fn path(&self) -> &std::path::Path;
    /// The time the file holds.
    pub fn now(&self) -> Timestamp;
    /// Replaces the file with one that holds this time.
    pub fn set(&self, now: Timestamp);
    /// `set(now() + by)`; returns the new time.
    pub fn advance(&self, by: Duration) -> Timestamp;
}

/// What a `pero` process left behind.
#[derive(Debug, Clone)]
pub struct Output {
    /// The exit code; `None` when a signal ended the process.
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

/// A temporary folder with everything one daemon needs.
pub struct Sandbox { /* private */ }
impl Sandbox {
    pub fn new() -> Sandbox;
    pub fn spaces_root(&self) -> &std::path::Path;
    pub fn apps_root(&self) -> &std::path::Path;
    pub fn data_root(&self) -> &std::path::Path;
    pub fn socket(&self) -> &std::path::Path;
    pub fn clock(&self) -> &TestClock;
    /// Writes `<spaces root>/<space>/pero/<name>.yaml` with this text and returns its path.
    pub fn write_workflow(&self, space: &str, name: &str, yaml: &str) -> std::path::PathBuf;
    /// `pero` with these arguments and the environment of the sandbox, not started.
    pub fn command(&self, args: &[&str]) -> std::process::Command;
    /// Runs the command to its end.
    pub fn run(&self, command: std::process::Command) -> Output;
    /// `run(command(args))`.
    pub fn pero(&self, args: &[&str]) -> Output;
    /// Starts the command as a daemon and does not wait for it.
    pub fn spawn_daemon_with(&self, command: std::process::Command) -> Daemon;
    /// `spawn_daemon_with(command(&["daemon"]))`.
    pub fn spawn_daemon(&self) -> Daemon;
    /// `spawn_daemon()` and `wait_ready()`.
    pub fn start_daemon(&self) -> Daemon;
    /// `pero run <space> <workflow>`: checks the exit code 0 and returns the run id it printed.
    pub fn run_start(&self, space: &str, workflow: &str) -> RunId;
    /// Waits until the run state of this run has a finished status, and returns it.
    pub fn wait_finished(&self, run_id: &RunId) -> RunState;
    /// `StateDocs::read(data_root())`.
    pub fn state(&self) -> StateDocs;
}

/// A running `pero daemon` that the harness started.
pub struct Daemon { /* private */ }
impl Daemon {
    pub fn pid(&self) -> u32;
    /// Waits until the daemon accepts a connection on the socket. Panics with the standard
    /// error of the daemon when it exits first.
    pub fn wait_ready(&mut self);
    /// The standard error of the daemon so far.
    pub fn stderr(&self) -> String;
    /// Waits until the daemon has exited by itself.
    pub fn wait_exit(self) -> Output;
    /// Sends the termination signal to the daemon process and waits until it has exited.
    pub fn terminate(self) -> Output;
}
impl Drop for Daemon;

/// The answer to one HTTP request.
#[derive(Debug, Clone)]
pub struct HttpAnswer {
    pub status: u16,
    /// The headers in the order of the answer, the names in lower case.
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}
impl HttpAnswer {
    /// The value of the first header with this name, given in lower case.
    pub fn header(&self, name: &str) -> Option<&str>;
}

/// Sends one HTTP/1.1 request over a new connection to the socket and reads the answer.
pub fn http_request(
    socket: &std::path::Path,
    method: &str,
    target: &str,
    headers: &[(&str, &str)],
    body: &[u8],
) -> HttpAnswer;

/// Every state document found below a folder.
#[derive(Debug, Clone)]
pub struct StateDocs {
    pub runs: Vec<RunState>,
    pub contexts: Vec<RunContext>,
    pub steps: Vec<StepState>,
    pub results: Vec<StepResult>,
    pub markers: Vec<ActiveRunMarker>,
}
impl StateDocs {
    pub fn read(root: &std::path::Path) -> StateDocs;
    pub fn run(&self, run_id: &RunId) -> Option<&RunState>;
    pub fn context(&self, run_id: &RunId) -> Option<&RunContext>;
    /// `step` is the text of a step key.
    pub fn step(&self, run_id: &RunId, step: &str) -> Option<&StepState>;
    pub fn result(&self, run_id: &RunId, step: &str, attempt: u32) -> Option<&StepResult>;
}

/// Every entry below `root`, by its path relative to `root` with `/` between the parts:
/// the bytes of a file, `None` for anything else. Empty when `root` does not exist.
pub fn tree(root: &std::path::Path) -> std::collections::BTreeMap<String, Option<Vec<u8>>>;
```

## 6. Behaviour

T0 is `2026-12-25T03:00:00.000Z`. “013 S1” and “013 B1” are statements of section 7 of the 013 specification. “The chain” of an error is its `Display` text followed, for every source in turn, by `: ` and the `Display` text of the source. The letters of the statements: M the binary, D the daemon, T the server, K the client, C the command `pero run`, E the backend, R the run, W the wrapper, P reading a workflow, H the harness, X the workspace.

### The binary

- M1. `pero --help` exits with 0, writes nothing to standard error, and its standard output names the commands `daemon` and `run` and does not contain the text `wrapper`.
- M2. `pero --version` exits with 0 and writes `pero `, the version of the workspace package and a line feed to standard output.
- M3. A wrong usage exits with 2, writes nothing to standard output and a message that contains `Usage` to standard error. These are wrong usages: no command; a command that does not exist; `run` with fewer or more than two arguments; `run` with a space or a workflow that `SpaceName` or `WorkflowName` refuses, and standard error then contains the refused value; `daemon` or `wrapper` with an argument. A wrong usage is found before anything else is done: no environment variable of section 5.1 is read, no file is created and no connection is made.
- M4. After the arguments are read, every command creates its clock with `pero_platform::clock_from_env()`, once. When that returns an error, the command exits with 1 and writes `pero: ` and the chain of the `ClockError` to standard error; it has then read no setting, created no file and made no connection.
- M5. A command that fails after M4 writes nothing to standard output, writes to standard error exactly one line that starts with `pero: `, which is that text followed by the chain of its error, and exits with 1. That line is the last line of standard error. The commands `run` and `wrapper` write no log record of the level `info` or above before it, so for them it is the only line; the daemon writes its log lines to standard error too.
- M6. The binary builds exactly one runtime, with `tokio::runtime::Builder::new_current_thread()`, `enable_io()`, `enable_time()` and `build_local`, and each of the three commands runs inside `block_on` of it. No other thread is started by the code of this task.
- M7. Before a command runs, the binary installs one logger for the `log` facade. It writes every record of the level `info`, `warn` or `error` as one line of the form of section 5.1 to standard error, with the time that the clock of M4 gives when the record is written. With the clock at T0, `log::info!("listening on the socket {}", "/tmp/p.sock")` gives the line `2026-12-25T03:00:00.000Z INFO listening on the socket /tmp/p.sock`.
- M8. Only the crate `pero` parses arguments, reads environment variables, writes to standard output and standard error, and calls `std::env::current_exe()`. It writes through `std::io::Write`, never with `println!` or `eprintln!`. The library crates of this task receive what they need as arguments.

### The daemon

- D1. `pero daemon` reads the five settings of section 5.1. For the first one, in the order of that table, that is missing or empty, not valid UTF-8, or (for the three roots and the socket) not an absolute path, it fails by M5 with the message of section 5.7, and has then created nothing.
- D2. Then it reads the path of its own executable and the host name, binds the socket (T1), creates the data root with every missing parent folder, and serves. When binding fails it fails by M5 with the chain of the `BindError`, and the data root is not created.
- D3. When `PERO_TEST_CLOCK` is set, the daemon logs at the level `warn`, as the first thing it does after M4 and so before D1: `the time comes from the test clock file <value of the variable>, not from the system clock`. After binding it logs at the level `info`: `listening on the socket <socket>`.
- D4. A second `pero daemon` with the same socket, started while the first one runs, exits with 1 by D2, and its `pero: ` line contains the path of the socket. The first daemon keeps serving and the socket file stays.
- D5. On the signal SIGTERM or SIGINT the daemon stops accepting connections, removes the socket file, logs at the level `info` `stopping on the signal SIGTERM` or `stopping on the signal SIGINT`, and exits with 0. It does not wait for a run or a request in flight. It signals nothing: a wrapper and a step that run go on, and the wrapper writes its step result.
- D6. Apart from the socket file, the daemon creates, changes and removes nothing outside the data root. In particular it changes nothing in the spaces root and in the apps root.
- D7. No code of the crates `pero`, `pero-api`, `pero-wrapper` and `pero-workflow` calls `pero_platform::send_signal`, `Child::kill`, `Child::start_kill` or `Command::kill_on_drop(true)`.

### The server

- T1. `Listener::bind(socket)` binds a Unix stream socket at the path and gives the socket file the mode `0600`. When the path exists, whatever it is, the result is `BindError::Bind`, and the path is left as it was. When the mode cannot be set, the socket file is removed and the result is `BindError::Permissions`.
- T2. For one HTTP request the server works in this order and answers with the first failure: `route` (013 S1), the caller (T3), the body (T4), `Dispatch::dispatch` (T5). `route` gets the method and the request target exactly as the request line has them: a query is part of the target, nothing is decoded. On an error of `route` the answer is `encode_error` of that error, and neither the body is read nor `dispatch` called.
- T3. The caller is `Caller::Local { uid }` with the user id that the operating system reports for the peer of the connection (013 S2), read once per connection. When it cannot be read, every request of the connection that `route` accepts is answered with `encode_error` of the code `unauthenticated` and the message of section 5.7.
- T4. The server reads the body up to `MAX_REQUEST_BYTES` bytes. A body of more bytes is answered with `encode_error` of the code `too_large` and the message of section 5.7, and `dispatch` is not called (013 S3). A body of exactly `MAX_REQUEST_BYTES` bytes is passed on whole. The `Content-Type` of a request is not looked at.
- T5. Otherwise the server calls `dispatch(command, &caller, &body)` once and answers with the status and the body it returns, unchanged (013 S5). `answer::<C, B>(backend, caller, body)` returns `encode_response::<C>` of `backend.handle(caller, request).await` when `decode_request::<C>(body)` reads the request, and `encode_response::<C>(&Err(error))` of its error otherwise, without calling the backend (013 S4).
- T6. Every answer of T2 to T5 has the header `Content-Type: application/json` and a `Content-Length`. An answer with the status 405 that comes from `route` also has the header `Allow: POST`.
- T7. A connection can carry several requests, one after another. Connections are served independently: while `dispatch` of one request has not returned, a request on another connection is answered.
- T8. When `shutdown` completes, `serve` stops accepting, removes the socket file and returns `Ok(())`; requests in flight get no answer. When accepting a connection fails, `serve` removes the socket file and returns `ServeError::Accept`. After `serve` has returned, the path of the socket does not exist.
- T9. No bytes that a peer sends make the server panic or end `serve`. What is not an HTTP/1.1 request is answered by `hyper` or by closing the connection, and no rule of this section covers it.

### The client

- K1. `Client::post(target, body)` opens one new connection to the socket, sends one HTTP/1.1 request with the method `POST`, the target as given, the headers `Host: pero`, `Content-Type: application/json` and `Content-Length`, and the body; it returns the status and the whole body of the answer. When the connection cannot be opened, the result is `ClientError::Connect` with the path of the socket; when the target is not one that an HTTP request can have, `ClientError::Request`; when the exchange fails after that, `ClientError::Transport`.
- K2. `Client::call::<C>(&request)` is `post(&command_path(C::NAME), serde_json::to_vec(&request))` followed by `decode_response::<C>(status, &body)`. An answer that is an error of the API gives `ClientError::Response(ResponseError::Api(error))` with the code and the message of the answer; an answer that does not read gives `ClientError::Response(ResponseError::Malformed { .. })`.

### The command `pero run`

- C1. `run(args, client, out)` calls `run_start` with the space and the workflow of the arguments and no parameters. On success it writes the `run_id` of the answer and a line feed to `out` and returns `Ok(())`. It does not wait for the run.
- C2. `pero run <SPACE> <WORKFLOW>` reads the setting `socket` and no other setting, by the rules of D1, and runs C1 with a client of that socket and its standard output. On success it exits with 0 and writes nothing to standard error.
- C3. When the daemon answers with an error, the command fails by M5; the line is `pero: ` and the message of the error.
- C4. When no daemon listens on the socket, the command fails by M5; the line starts with `pero: cannot connect to the daemon on the socket <socket>: `.

### The backend

- E1. The `Dispatch` of the daemon answers `run_start` with `answer::<RunStartRequest, _>` of its backend. Every other command that `route` finds is answered with `encode_error` of the code `unavailable` and the message of section 5.7, whatever the body is.
- E2. The backend checks a `run_start` request in the order of E2 to E6 and answers with the first failure (013 B5). First the actor: `pero_platform::user_by_uid(uid)` of the caller. `Ok(Some(user))` gives `Actor::User { name: user.name }`; `Ok(None)` gives `unauthenticated`; an error gives `internal` (013 B1).
- E3. The space exists when `<spaces root>/<space>` is a folder. Otherwise the answer is `not_found` with the message of the space (013 B2). No level is checked and no answer is `forbidden` (D6).
- E4. The workflow file is `<spaces root>/<space>/pero/<workflow>.yaml`. The answer is `not_found` with the message of the workflow when the file does not exist, when it is not valid UTF-8, when `pero_workflow::parse` refuses its text, or when the `name` it holds is not the workflow of the request. Any other failure to read the file gives `internal`.
- E5. The answer is `unavailable` with the message of the workflow when `serde_json::to_value` of the parsed workflow has a member other than `format`, `name`, `description` and `steps`, or `steps` does not have exactly one step, or that step has a member other than `id`, `run` and `timeout`.
- E6. When the request names parameters, the answer is `invalid` with the message of section 5.7 and the first name in the order of the map.
- E7. Otherwise the backend creates the run, with `now` equal to `clock.now()` read once and `bytes` the bytes of the workflow file as E4 read them:
  1. The run id is `RunId::new(now, entropy)` with a random `u32` from the source of randomness that the backend was built with (`getrandom` in the binary). When the run folder of that id exists already, it draws again, at most 16 times, and then answers `internal`.
  2. It writes, in this order: `workflow.yaml` with `bytes`; `context.json`; the `state.json` of the step; `run.json`. The values are those of section 7, “The run at its creation”.
  3. It starts the run of R1 as a task of its own and returns `RunResponse { run: RunSummary::new(&state, &context) }` with the `RunState` and the `RunContext` it wrote. So the answer has the status `queued`, and the state is recorded before the answer is sent (013 B6).
- E8. A request that is answered with a code other than `internal` has created and changed no file (013 B6).
- E9. A failure of the daemon itself, such as a folder that cannot be created or a file that cannot be written, is answered `internal` with a message that names what failed (013 B7).

### The run

- R1. The task of a run does this, in order:
  1. It writes `run.json` with the status `running`.
  2. It reads `t = clock.now()` and calls `Launcher::start` with `StepStart::new(run_id, StepKey::Step(id), 1, run, workdir, result_file).env(env)`, where `id` and `run` are those of the step, `workdir` is the apps root as the setting gives it, `result_file` is the `result.json` of the step, and `env` holds exactly `PATH` with the value of the setting `path` and `PERO_RUN_ID` with the run id.
  3. On success it writes the `state.json` of the step with the status `running`, `invocation` equal to `Invocation { command: run, workdir, machine, env }` with the host name read at the start of the daemon, and one attempt: `number` 1, `started_at` `t`, `process` what `StartedStep::process()` gives, and nothing else.
  4. It waits with `StartedStep::wait`; an error of the wait is logged at the level `warn` and treated as the end of the wrapper.
  5. It reads the result file and ends the attempt, the step and the run by R2.
- R2. The result is usable when the file exists, `StepResult::from_json` reads it, and its `run_id`, `step` and `attempt` are those of the attempt. The end is written in this order: the `state.json` of the step with the status of the table and the attempt completed; then `run.json` with the status of the table and `ended_at` equal to `clock.now()` at that moment.

  | What happened | The attempt gets | Step status | Run status |
  | --- | --- | --- | --- |
  | The result has `Exit::Exited { code: 0 }` | `ended_at` of the result, `exit_code` 0 | `success` | `success` |
  | The result has `Exit::Exited { code }`, not 0 | `ended_at` of the result, `exit_code`, `reason` `exit_code` | `failed` | `failed` |
  | The result has `Exit::Signaled { signal }` | `ended_at` of the result, `signal`, `reason` `signal` | `failed` | `failed` |
  | The result has `Exit::NotStarted { error }` | `ended_at` of the result, `reason` `start_failed`, `detail` `error` | `failed` | `failed` |
  | No usable result | `ended_at` `clock.now()`, `reason` `lost`, `detail` that says why the result is not usable, in one line | `lost` | `failed` |
  | `Launcher::start` returned an error | no `process`; `ended_at` `t`, `reason` `start_failed`, `detail` the chain of the error | `failed` | `failed` |

  In the last row step 3 of R1 is skipped, and the `state.json` written at the end has the `invocation` of step 3.
- R3. Every file of E7 and R1 is written with `pero_platform::write_atomic`. The daemon writes `workflow.yaml`, `context.json`, `run.json` and `state.json` and never the result file; the wrapper writes the result file and nothing else. The paths are those of section 5.7.
- R4. A run does not block the daemon: while the step of one run runs, the daemon answers other requests and starts other runs. A failure inside the task of a run is logged at the level `error`, ends that task and leaves the daemon serving.
- R5. The skeleton writes no active run marker, no audit record and no log file, and after a restart it does not look at runs that were not finished.

### The wrapper

- W1. `Launcher::start(step)` starts the executable with the one argument `wrapper`; with an environment that holds `PERO_TEST_CLOCK` with the value given to `Launcher::new` when one was given, and nothing else; with standard output closed to `/dev/null` and standard error inherited from the caller; and without changing the process group of the wrapper process. It writes the document of the step to the standard input of the process and closes it. Nothing of the step is in the arguments.
- W2. When the executable cannot be started, the result is `StartError::Spawn` and nothing runs. When the document cannot be handed over, the result is `StartError::Handover`; the wrapper process then ends by W6 without running a command.
- W3. `StartedStep::process()` is `Some` with the process id of the wrapper process and the text of `pero_platform::process_start` for it, read once in `start`; it is `None` when that call returned an error or `None`. `wait` returns the exit status of the wrapper process. Dropping a `StartedStep` signals nothing and leaves the wrapper running.
- W4. `run_wrapper` reads `input` to its end and reads the document. Then it starts `/bin/sh` with the two arguments `-c` and the command of the step: in the working directory of the step; with an environment that holds exactly the variables of the step; in a new process group whose id is the process id of that `sh`; with standard input, standard output and standard error connected to `/dev/null`. It waits until `sh` has ended.
- W5. Then it writes, with `pero_platform::write_atomic`, the result file of the step: `StepResult` with `format` `StepResult::FORMAT`, the `run_id`, the `step` and the `attempt` of the document, `started_at` the time of the clock just before `sh` was started, `ended_at` the time of the clock after `sh` had ended, `stop` absent, and `exit`: `Exited { code }` when `sh` exited with a code; `Signaled { signal }` when a signal ended it; `NotStarted { error }` with the `Display` text of the error when `sh` could not be started, for example because the working directory does not exist, and then `ended_at` equals `started_at`.
- W6. `run_wrapper` returns `Ok(())` exactly when the result file is written, whatever the command did. It returns `WrapperError::Read` or `WrapperError::Input` when `input` holds no document, and has then started nothing and written nothing. The command `pero wrapper` calls it with the clock of M4 and its standard input, and exits with 0 for `Ok` and by M5 otherwise.
- W7. The wrapper enforces no timeout, sends no signal and captures no output.
- W8. `PERO_TEST_CLOCK` and the `PERO_DAEMON_` variables reach a step only when the environment of the step names them, which the daemon of this task never does.

### Reading a workflow

- P1. `pero_workflow::parse(text)` returns what `serde_saphyr::from_str::<Workflow>(text)` returns, with an error wrapped in `ParseError::Invalid`.

### The harness

- H1. `wait_for` is the only code of the harness and of the tests of this task that reads real time or sleeps; it holds the watchdog and the pause between polls. It carries `#[allow(clippy::disallowed_methods)]` with the reason. It calls `probe` at least once, returns the first `Some`, and panics with a message that contains `what` once `WATCHDOG` has passed. Every other wait of the harness goes through it, or is a blocking read on a socket with a read timeout of `WATCHDOG`.
- H2. `TestClock::create` panics for a path that is not absolute. `create` and `set` write the `Display` text of the timestamp with `pero_platform::write_atomic`, so the file is replaced by a rename. `now` reads the file back.
- H3. `pero_exe()` runs, on its first call in a process, `build --workspace --bin pero --message-format=json` with the program named by the environment variable `CARGO`, or `cargo` when it is not set, in the root of the workspace, which is two levels above `CARGO_MANIFEST_DIR` of the acceptance crate. It returns the `executable` of the `compiler-artifact` message whose target has the name `pero` and a kind `bin`. When the build fails it panics with the standard error of the build. Later calls return the same path and build nothing.
- H4. `Sandbox::new()` creates a temporary folder and uses its canonical path. In it: the folders `spaces` and `apps`, which exist; the path `data`, which does not exist; the clock file `clock`, created at T0. The socket is `pero.sock` in the same folder when that path has at most 100 bytes, and otherwise `pero.sock` in a second temporary folder created directly in `/tmp`. Dropping the sandbox removes both folders.
- H5. `Sandbox::command(args)` is `pero_exe()` with the arguments, a cleared environment, and exactly these variables: the five of section 5.1 with the three roots, the socket and `STEP_PATH`; `PERO_TEST_CLOCK` with the absolute path of the clock file; `CANARY_ENV` with the value `1`.
- H6. `Sandbox::run(command)` starts the command with standard input from `/dev/null` and standard output and standard error into files of the sandbox, waits for its end with `wait_for`, and returns the exit code and the two texts. When the watchdog ends the wait, it kills that child and panics.
- H7. `spawn_daemon_with(command)` starts the command as H6 does and as the leader of a new process group (`process_group(0)`). `wait_ready` returns when a connection to the socket succeeds, and panics with the standard error of the daemon when the daemon has exited.
- H8. `wait_exit` waits with `wait_for` until the daemon has exited and returns its `Output`. `terminate` first sends `Signal::Terminate` to `SignalTarget::Process` of the daemon and then does what `wait_exit` does.
- H9. Dropping a `Daemon` that was not consumed by `wait_exit` or `terminate` sends `Signal::Kill` to `SignalTarget::Group` of the daemon and then waits for the child. It never panics. This also happens when the test panics, so no test leaves its daemon running.
- H10. `run_start` panics unless the command exits with 0 and its standard output is one run id and a line feed. `wait_finished(run_id)` waits with `wait_for` until `state().run(run_id)` has a status for which `RunStatus::is_finished` is true.
- H11. Harness and test code of this task sends a signal at exactly three places: `Child::kill` in H6, and `pero_platform::send_signal` in H8 and in H9. Each time the target is a child process that the same harness value started and has not yet waited for: in H8 and H9 the process id is `Child::id()` of a daemon started by H7, which leads its own process group. An id is never read from a file, from the output of a program or from a state document, and no command of a test workflow sends a signal.
- H12. `http_request` writes the request line with the method and the target as given, the header `Host: pero`, `Connection: close`, `Content-Length` of the body and the given headers, then the body; an error while writing the body is ignored. It reads the answer to the end of the connection, with a read timeout of `WATCHDOG`, and panics when the answer is not an HTTP/1.1 answer with a `Content-Length`.
- H13. `StateDocs::read(root)` walks every folder below `root` without following symbolic links. A file whose name ends with `.json` and does not start with a dot is read and tried as `RunState`, `RunContext`, `StepState`, `StepResult` and `ActiveRunMarker`, in this order, with `StateFile::from_json`; it is added to the list of the first type that reads it and ignored when none does. A file that disappears during the walk is ignored. The four lookups return the first document with the given run id and, for a step, the given step key and attempt.
- H14. `tree(root)` follows no symbolic link and lists every entry below `root`.

### Workspace

- X1. `scripts/check.sh` passes in the task worktree, on Linux and on macOS.
- X2. The manifests are those of section 8, and `Cargo.lock` changes only by the packages they bring in. No crate outside `[workspace.dependencies]` is named in a manifest.
- X3. The branch changes only files that section 9 lists.
- X4. No acceptance test of this task asserts how long something takes, and none depends on a real time: every time it compares comes from the test clock.
- X5. Every public item of sections 5.2 to 5.6 has a documentation comment with the meaning that section 5 gives it. The module documentation of each of `pero_api::server`, `pero_api::client`, `pero_api::cli`, `pero_wrapper` and `pero_workflow` says which task owns the growth of the module (section 4), and each private module of `pero` that is a stub says which task replaces it.

## 7. Examples

A session, with the daemon of a sandbox running and the clock at T0:

```text
$ pero run demo hello
2026-12-25T03-00-00Z_k7f2
$ pero run nope hello
pero: no space nope is visible to the caller
$ pero run Demo hello
error: invalid value 'Demo' for '<SPACE>': …
Usage: pero run <SPACE> <WORKFLOW>
```

Without a daemon, with the socket `/tmp/x/pero.sock`, on Linux:

```text
$ pero run demo hello
pero: cannot connect to the daemon on the socket /tmp/x/pero.sock: No such file or directory (os error 2)
```

With `PERO_TEST_CLOCK=/tmp/x/none`:

```text
$ pero run demo hello
pero: cannot read the test clock file /tmp/x/none: No such file or directory (os error 2)
```

The standard error of a daemon that is started and then stopped, with `PERO_TEST_CLOCK=/tmp/x/clock`:

```text
2026-12-25T03:00:00.000Z WARN the time comes from the test clock file /tmp/x/clock, not from the system clock
2026-12-25T03:00:00.000Z INFO listening on the socket /tmp/x/pero.sock
2026-12-25T03:00:00.000Z INFO stopping on the signal SIGTERM
```

The workflow file `<spaces root>/demo/pero/hello.yaml`, called HELLO in the test cases:

```yaml
format: 1
name: hello
steps:
  - id: hello
    run: echo hello > hello.txt
    timeout: 1m
```

One exchange on the socket:

```text
POST /v1/run_start HTTP/1.1
Host: pero
Content-Type: application/json
Content-Length: 35

{"space":"demo","workflow":"hello"}

HTTP/1.1 200 OK
content-type: application/json
content-length: …

{"run":{"space":"demo","workflow":"hello","run_id":"2026-12-25T03-00-00Z_k7f2","status":"queued",…}}
```

**The run at its creation** (E7), for the caller `alice`, with `now` equal to T0 and `id` the run id. Each file is `StateFile::to_json` of the value.

```rust
RunContext {
    format: RunContext::FORMAT,
    run_id: id, space: "demo", workflow: "hello",
    workflow_version: 1,
    workflow_hash: ContentHash::of(bytes),
    trigger: Trigger::Manual,
    started_by: Actor::User { name: "alice" },
    started_at: now,
    interval: Interval::new(now, now),
    run_attempt: 1,
    params: {}, overridden: {}, vars: {},
}
StepState {
    format: StepState::FORMAT,
    run_id: id, step: StepKey::Step("hello"),
    status: StepStatus::Waiting,
    not_run: None, reused_from: None, retry_at: None, invocation: None,
    attempts: [],
}
RunState {
    format: RunState::FORMAT,
    run_id: id, space: "demo", workflow: "hello",
    status: RunStatus::Queued,
    started_at: now, ended_at: None,
    requests: [],
}
```

**The same run at its end**, with the clock still at T0, the apps root `/tmp/x/apps` and the host `etl-1`:

```rust
StepState {
    format: StepState::FORMAT,
    run_id: id, step: StepKey::Step("hello"),
    status: StepStatus::Success,
    not_run: None, reused_from: None, retry_at: None,
    invocation: Some(Invocation {
        command: "echo hello > hello.txt",
        workdir: "/tmp/x/apps",
        machine: "etl-1",
        env: { "PATH": "/usr/bin:/bin", "PERO_RUN_ID": "2026-12-25T03-00-00Z_k7f2" },
    }),
    attempts: [Attempt {
        number: 1, started_at: T0, ended_at: Some(T0),
        exit_code: Some(0), signal: None, reason: None, detail: None,
        process: Some(ProcessRef { pid: 4242, start: "…" }),
    }],
}
StepResult {
    format: StepResult::FORMAT,
    run_id: id, step: StepKey::Step("hello"), attempt: 1,
    started_at: T0, ended_at: T0,
    exit: Exit::Exited { code: 0 },
    stop: None,
}
RunState { status: RunStatus::Success, ended_at: Some(T0), ..as at the creation }
```

The file `/tmp/x/apps/hello.txt` then holds `hello` and a line feed.

## 8. Dependencies

No crate is new to the workspace: each is in `[workspace.dependencies]`, and each is first used by the crate named here. The lightness budget is kept by the feature lists: no `rt-multi-thread`, no `full`, HTTP/1 only.

`crates/pero/Cargo.toml`, under `[dependencies]`:

| Dependency | Features | Why |
| --- | --- | --- |
| `clap` | workspace | The top-level command |
| `getrandom` | workspace | The random part of a run id |
| `log` | workspace | The logger and the log lines |
| `pero-api`, `pero-contracts`, `pero-platform`, `pero-workflow`, `pero-wrapper` | | The seams and the types |
| `serde_json` | workspace | The check of E5 and the maps of `RunContext` |
| `thiserror` | workspace | The private error enums |
| `tokio` | `rt`, `time`, `signal`, `macros` | The runtime with its timer (`enable_time` needs `time`), SIGTERM and SIGINT, `select!` |

`crates/pero-api/Cargo.toml`: `bytes`; `clap`; `http-body-util`; `hyper` with `server` and `client`; `hyper-util`; `log`; `pero-contracts`; `serde_json`; `thiserror`; `tokio` with `rt`, `net` and `macros` (`select!` between a connection and the shutdown).

`crates/pero-wrapper/Cargo.toml`: `clap`; `pero-contracts`; `pero-platform`; `serde` and `serde_json` (the private document); `thiserror`; `tokio` with `rt`, `process` and `io-util`.

`crates/pero-workflow/Cargo.toml`: `pero-contracts`; `serde-saphyr`; `thiserror`.

A crate may add under `[dev-dependencies]`, for its unit tests: `tempfile`; `tokio` with `macros`; `pero-platform`. A dependency of these lists that the code turns out not to use is left out, and one of `[workspace.dependencies]` that the code needs beyond them is recorded in `notes.md` with its reason.

`tests/acceptance/Cargo.toml` changes in exactly this way, made by the acceptance test author, and is one of the frozen files:

- A new table `[dependencies]` before `[dev-dependencies]`, with the comment `# The harness in src/ uses these, and the tests use them too.` and the four lines `pero-contracts = { workspace = true }`, `pero-platform = { workspace = true }`, `serde_json = { workspace = true }`, `tempfile = { workspace = true }`.
- The same four lines are removed from `[dev-dependencies]`. Nothing else changes.

## 9. Files this task may touch

- `crates/pero/**`, `crates/pero-api/**`, `crates/pero-wrapper/**`, `crates/pero-workflow/**`: the manifests, `src/`, and the crate's own tests and their fixtures in `tests/`.
- `Cargo.lock`.
- By the acceptance test author only: `tests/acceptance/Cargo.toml`, `tests/acceptance/src/**`, `tests/acceptance/tests/skeleton/**`.
- `docs/open-questions.md`, `tasks/020-skeleton/**`.

Nothing else. A change that turns out to be needed in `pero-contracts` or `pero-platform` is recorded in `notes.md` as a task for its owner.

## 10. Split and notes for other tasks

### Split

No split. The estimate: about 1 500 lines of product code in four crates and 500 lines of unit tests, about 500 lines of harness and 800 lines of acceptance tests. The pull requests of 010 to 015 each changed 5 900 to 8 500 lines, so this one is within what the loop has reviewed in one session. Cutting the path at the wrapper, as the main session offered, would leave a first part whose daemon answers for a run that nothing executes, and the frozen end-to-end test would come only with the second part.

### Notes for other tasks

The main session passes these on.

- **All tasks that use the harness.** Start `pero` only through `Sandbox`, wait only through `wait_for`, and keep H11: no signal to anything but a daemon the test started. A command in a test workflow ends by itself within a few seconds and signals nothing; a task that needs a step that runs long (120, 200, 212, 301) designs how its test ends that step, and says so in its specification. The harness is a frozen file of this task: a later task changes it through its own acceptance test author, and the main session records the new commit.
- **All part tasks.** D2 and D3: grow your seam by addition; the private stubs of `pero` are not interfaces.
- **100.** Replace the body of `parse` and the variants of `ParseError`; keep the signature. The test workflows of this task are valid by the rules of 011 and have a `timeout`.
- **110.** The layout of section 5.7 is provisional and no acceptance test knows it: `StateDocs` finds state files by their content. Keep the nine kinds of state files apart by content, or tell the harness how to find them.
- **120, 121.** The seam is `Launcher`, `StepStart`, `StartedStep`, `WrapperArgs`, `run_wrapper`. Open points left to 120: `/bin/sh` or `sh` from the `PATH` of the step (A4); whether the wrapper leads the process group of the step; where the wrapper stands relative to the process group of the daemon (today it inherits it, so the harness cleanup of H9 reaches it, and a step does not); how the daemon finds a wrapper again after a restart. Frozen by cases 15 to 18: the environment of a step holds no `PERO_TEST_CLOCK`, no `PERO_DAEMON_` variable and no variable of the daemon; the process group of a step is not that of the daemon; the parent of the shell of a step is `pero wrapper`; `Attempt::process` is the wrapper process.
- **130.** The names `spaces_root`, `apps_root`, `data_root`, `socket` and `path`, and their `PERO_DAEMON_` variables, are what `Sandbox::command` sets (A2). With a file and defaults, a daemon and a client started with only these variables must still work.
- **131.** A space is found as the folder `<spaces root>/<space>` and a workflow as `pero/<name>.yaml` in it (A8); the frozen tests write these files before the daemon starts and change nothing in a space file.
- **140, 300.** The frozen tests run as the user that runs the daemon and need that user to be at least a member of the space `demo`, with no access configuration at all. If the access design does not give that, the harness must write the configuration that does.
- **150.** Owns `pero_api::server` from here. Left to it: a stale socket file after a crash, graceful shutdown, the permissions of the socket for several users (the mode `0600` is interim, D6), what an accept error does, the full `Dispatch`. T2 to T6 are frozen by cases 20 to 28.
- **152.** Owns `pero_api::client` and `pero_api::cli`. Frozen by cases 1 to 9, 12 and 29: `pero run <SPACE> <WORKFLOW>` with two positional arguments; the run id alone on the first line of standard output; the exit codes 0, 1 and 2; the prefix `pero: ` of an error line. Options may be added freely.
- **200.** `PERO_RUN_ID` is the only variable of a run that a step gets today (A6). The working directory without `workdir` is the apps root as configured, without resolving links.
- **210.** The interval of a manual run is empty at the creation time (A9); no acceptance test looks at it.
- **232.** A wrapper inherits the process group of the daemon today; the service setup must not kill it (`KillMode=process`), and on macOS launchd must leave the group alone.
- **300.** Removes `settings.rs`, `backend.rs`, `engine.rs` and `store.rs` of `pero`, and decides the final log format; case 10 freezes only that the warning line holds the clock time, `WARN` and the path of the clock file.
- **301.** Stopping the daemon while a step runs is specified here (D5) and tested there, with a step that runs long.

## 11. Assumptions

Each is recorded in `docs/open-questions.md` under `## 020-skeleton`.

- A1. The CLI command is `pero run <SPACE> <WORKFLOW>`, it prints the run id alone, and it does not wait for the run. 152 owns the CLI.
- A2. The settings are named `spaces_root`, `apps_root`, `data_root`, `socket` and `path`, so their variables are `PERO_DAEMON_SPACES_ROOT` (named by the concept), `PERO_DAEMON_APPS_ROOT`, `PERO_DAEMON_DATA_ROOT`, `PERO_DAEMON_SOCKET` and `PERO_DAEMON_PATH`. A client command reads the socket from the same setting. 130 owns the names.
- A3. Until 130, every setting must be set in the environment: there is no file, no default, no `--config` and no `PERO_CONFIG`.
- A4. The wrapper starts `/bin/sh`, by this fixed path. 120 owns it.
- A5. The wrapper gets the step as one JSON document on standard input.
- A6. A step gets `PATH` and `PERO_RUN_ID`. The name `PERO_RUN_ID` is used in the examples of 012 and 013 and is not in the concept. 200 owns the variables of a step.
- A7. Until 140, the backend admits every caller that the socket lets in, and the socket file has the mode `0600`.
- A8. Until 111, 131 and 222, a workflow is the file `<spaces root>/<space>/pero/<name>.yaml`, read when a run starts, with the version 1; a file that does not parse or carries another name is answered as a workflow without an accepted version.
- A9. The interval of a manual run is the empty interval at the creation time. 210 owns it.
- A10. The log line is the time, the level and the message; the level is fixed at `info`. 300 owns the format and 130 the level setting.
- A11. A failure of a command is one line `pero: ` with the chain of the error and the exit code 1, also for every error of the API. 152 may define more exit codes.
- A12. When it is stopped, the daemon exits with 0, removes its socket file, drops requests in flight and leaves running steps alone. A socket path that exists at start is an error. 150 owns both.
- A13. The server answers a body that is too long with its own message, without the number of bytes.
- A14. The wrapper process stays in the process group of the daemon. 120 owns it.
- A15. The layout of the data root of section 5.7 is provisional. 110 owns it.
- A16. A workflow that needs more than the stub can run is answered `unavailable`, and a command the skeleton does not serve too.
- A17. The harness builds the binary with a nested `cargo build`, waits at most 60 seconds for an event and pauses 5 milliseconds between polls.
- A18. A test process that is killed, not failed, leaves its daemon running: the harness stops a daemon in `Drop`, which a kill skips. The daemon then idles on a socket in a temporary folder.
