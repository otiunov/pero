# 175-mcp-wire: specification

Design iteration 1. The task wires the command `pero mcp` into the binary. The bridge itself is `pero_api::mcp` of task 153-mcp and is not changed here.

## 1. Scope

The line of the board, in short: the task wires `pero mcp` into the binary from section 5.6 of `tasks/153-mcp/spec.md` and repeats section 7 of `tasks/166-cli-wire/spec.md`. The variant `Mcp(pero_api::mcp::McpArgs)` stands behind `prune` and in front of the hidden wrapper; its `Client` comes from the one private function of `main.rs`; `reads_config` answers for it what it answers for `run`; the arm gives the locked standard input and the locked standard output to `pero_api::mcp::mcp` and installs no signal handler; the binary writes nothing of its own to standard output; the exit codes are 0, 1 and 2. The harness gets one helper file that can drive a process over its standard input, and the acceptance cases start a real `pero mcp` process through it.

In scope:

1. The product change in `crates/pero/src/main.rs`: one variant of `Commands`, one arm of `command`, one arm of `reads_config`, one variant of `CommandError`, and the module documentation.
2. The unit cases of section 7 of 166 (AD9) in `crates/pero/src/tests.rs`.
3. The harness: a new file `tests/acceptance/src/conversation.rs` with the type `Conversation`, and the two lines of `tests/acceptance/src/lib.rs` that declare and export it.
4. The acceptance target `tests/acceptance/tests/mcp_wire/`.

Out of scope:

- Everything in `pero-api`. The bridge stays as 153 merged it: its messages, its answers when the daemon is not there, its bounds and its texts. This specification names the statement of 153 for each of them and decides none.
- The configuration of a client process: the socket from a file, its default, `--config` with a client command, and the setting `log_level`. All of it is 300-assembly. Until then the socket is the value of `PERO_DAEMON_SOCKET` and the level of the log is `info`.
- Whether a command ends quietly when the reader of its standard output has gone (166, D10; assumption A4 of 166). Today it is a failure, and this task keeps that.
- A signal handler, a time limit for a call, and the cancelling of a call (153, D12 and assumption A6).
- A run against a real agent host. No host was started for this design (section 14, and “For the person”).
- The commands `install` and `ui`, and the commands of 172.
- The three notes of the code review of 153 that ask nothing of the wiring: the characters that an error of an unknown tool leaves unescaped, the memory that one long line can take, and the in-place read (section 2).

## 2. What exists

Read for this design; nothing of it is changed unless section 9 lists the file.

- **The bridge** (`crates/pero-api/src/mcp.rs`, merged with 153): `pero_api::mcp::McpArgs {}`, `pero_api::mcp::McpError` with the variants `Input` and `Output`, and

  ```rust
  pub async fn mcp(
      args: McpArgs,
      client: &Client,
      input: &mut dyn std::io::BufRead,
      out: &mut dyn std::io::Write,
  ) -> Result<(), McpError>;
  ```

  From the code review of 153, for this task: `mcp` reads its input with blocking calls inside the async function, so while it waits for a line nothing else runs on the one thread of the runtime; it calls `write_all` once and `flush` once for each message and never otherwise; the end of the input returns `Ok`, a reader error `McpError::Input` and a writer error `McpError::Output`, each with the system error as its source. Before this task the bridge has never read a real standard input or written a real standard output.
- **The binary** (`crates/pero/src/main.rs`, as 166 left it): `Commands` with `Daemon`, `Status`, `Reload`, `Secrets`, `Vars`, `Run`, `Prune` and the hidden `Wrapper`; the one function `client(&env)` that builds every `Client`; `reads_config` with a `match` without a wildcard; `error_line`; `parse`, which answers a help and a wrong usage before anything else is done. `run` creates the clock, installs the logger and builds the runtime for every command. The logger (`crates/pero/src/logger.rs`) writes to `std::io::stderr()` and has the fixed level `info`. The stub `settings::client` reads `PERO_DAEMON_SOCKET` and nothing else.
- **The harness** (`tests/acceptance/src/`): `Sandbox::command` builds a `pero` command with a cleared environment, the settings of the sandbox and `PERO_TEST_CLOCK`. `Sandbox::run`, `run_piped` and `run_closed_stdout` give the process `/dev/null` as its standard input, so none of them can drive the bridge. `HeldChild` holds the state “held or collected” of a child and refuses a command of `pero prune`. `daemon.rs` has `pub(crate) type Sender` and `pub(crate) fn system_sender()`, the only place that names `send_signal`. `wait_for` is the one blocking wait, with the watchdog of 60 seconds. `Served` serves a `Dispatch` on a socket from a thread of the test.

## 3. The frozen tests, checked first

**The help.** Three frozen targets look at a help of the binary or at its list of commands. None of them changes.

| Frozen case | What it fixes | With `mcp` |
| --- | --- | --- |
| `skeleton`, case 01 | `pero --help`: code 0, an empty standard error, the texts `daemon` and `run`, and no text `wrapper` | The line of `mcp` holds no `wrapper` |
| `cli_wire`, case 01 (166, HP1, HP3, HP4) | For `status`, `reload`, `secrets`, `vars` and `run` a line whose first word is the name and whose rest, without the spaces around it, is the line of the command; the first words `daemon`, `status`, `reload`, `secrets`, `vars`, `run`, `prune` on lines in this order, “a later task may put other names between them”; `--config <FILE>`; no `wrapper`; no line that ends with `and prints its run id` | `mcp` stands behind `prune`. Its name has three letters, so the column of the names keeps its width, and the build has no `wrap_help`, so no line is folded |
| `cli_wire`, case 02; `cli`, the help of `run`; `ops_wire_prune`, the help of `prune` | The help of one command each | Not touched: a command does not appear in the help of another |

The unit case 37 of 166 in `crates/pero/src/tests.rs` compares the whole list of the names. It is a unit test of the developer and not a frozen acceptance test, and 166 (AD9) says that every wiring task adds its line to it.

**The harness.** `tests/acceptance/src/lib.rs` is in the freeze record of earlier tasks. This task adds two lines to it and changes nothing else, by the rule that the file itself states (“a later task puts its helpers into a file of its own in this folder and touches this file only by the lines that declare and export that file”), as 166 did with the ruling of its design review 1 (ruling 2). **This is the one frozen file that the task touches, and it needs the design reviewer's word.** No other file below `tests/acceptance/` that exists today is changed.

One sentence of a frozen file becomes inexact and is not touched: the comment of `Daemon::signal` in `tests/acceptance/src/daemon.rs` calls it “the one function that passes a signal to the sender”. With this task `Conversation::terminate` passes one too, to the same sender, under the same rule (CV6). The sentence of `lib.rs`, “the module `daemon` [holds] the one function that sends”, stays true: `system_sender` is still the only place that names `send_signal`.

**Run in a scratch copy** with the product change of section 5 and a draft of the harness file (notes, “What was run”): case 67 of `ops_wire_prune` alone and first, then the unit tests of `pero` (all pass; only the list of unit case 37 was edited), then the frozen targets `skeleton` (42 tests), `api_server` (48), `cli` (54), `cli_wire` (27), `mcp` (93), `ops_wire_prune` (47) and `ops_system_space` (41). All passed unchanged.

So: **no frozen test of another task changes**, and no help line of 166 or of 020 has to change.

## 4. Decisions

Each names what it follows from. A decision that the concept does not cover is an assumption, repeated in section 12.

- **D1. The variant and the arm are those of section 5.6 of 153, letter for letter.** The doc comment of the variant is the help line that 153 gives. `CLAUDE.md`, “Commands” (“only the `pero` crate defines the top-level command and parses the arguments”); 166, AD1 and AD2.
- **D2. The place.** `Mcp` stands behind `Prune` and in front of the hidden `Wrapper`. When `install` and `ui` are wired they stand between `prune` and `mcp`. 166, AD3.
- **D3. `reads_config` answers `false` for `Mcp`**, as for `Run`, so `--config` with `mcp` is the wrong usage of 233 until 300 turns the client commands to `true` in one place each. Only unit cases hold that refusal, because a frozen acceptance case would have to change on the day of 300. 166, AD4 and D9.
- **D4. The `Client` comes from the one function `client(&env)`.** The arm names `settings` nowhere. 166, CM7 and AD5; 153, D18 (the command has no option of its own).
- **D5. `CommandError` gains the variant `Mcp(#[from] pero_api::mcp::McpError)` as `#[error(transparent)]`.** It is an error type that the enum does not hold yet. 166, AD5; `CLAUDE.md`, “Errors”.
- **D6. The arm passes the locked standard input and the locked standard output as they are.** `StdinLock` is a `BufRead`. The standard output of `std` passes a write that ends with a line feed on to the system at once, and the bridge writes each message with one `write_all` that ends with a line feed and flushes behind it (153, B4), so a message leaves the process when it is written. The arm puts no buffer of its own around either: one around the output would be safe (code review of 153) and would buy nothing.
- **D7. The arm passes no clock.** The bridge never polls and never sleeps (153, D11 and B1). The clock is still created for the process, with the logger and the runtime, as for every command (166, CM3; `CLAUDE.md`, “Clock”), so a `pero mcp` that a test starts takes `PERO_TEST_CLOCK` as every `pero` process does.
- **D8. The arm starts nothing beside the bridge**: no task, no thread, no timer. The bridge blocks the one thread while it waits for a line, so nothing beside it would run (153, D13; code review of 153).
- **D9. No signal handler.** A termination signal ends the process by the default action of the system. 153, section 5.6. The concept does not say how the bridge ends; assumption A3.
- **D10. The exit codes are 0, 1 and 2 and no other.** 0 when the input has ended, 1 with the one error line when the bridge or the start of the command fails, 2 for a wrong usage. `CLAUDE.md`, “Commands”; 166, AD6; 153, sections 5.5 and 5.6.
- **D11. Standard output belongs to the protocol.** The binary writes there nothing of its own, before, between or after the messages; the log and the error line go to standard error. `CLAUDE.md`, “Output and log” (“which keeps the standard output of `pero mcp` clean for the protocol”); 166, EL2 and its note for `pero mcp`. How the cases prove it is section 8.
- **D12. The case at the log level `trace` is frozen now and becomes a proof with 300.** Today the binary cannot be given a level: the logger has the fixed level `info`. The case sets `PERO_DAEMON_LOG_LEVEL=trace`, the variable of the setting `log_level` of 130, and holds the standard output alone. Until 300 reads the setting, the case shows nothing that the case without the variable does not show. Assumption A1.
- **D13. A standard output that nobody reads is a failure**: the line `pero: cannot write the output: …` and the code 1, as for every command (166, D10 and SO3; 153, section 5.6). Assumption A2, which is A4 of 166 carried on.
- **D14. The harness gets `Conversation`, in a file of its own.** It starts a command that `Sandbox::command` built through `HeldChild::spawn`, writes its standard input, reads its standard output line by line while it runs, closes the input, and hands a termination signal to the sender of the harness only while the child is held. The rules of `lib.rs`, H11 and H15 of 020; 153 design review 1, F10.
- **D15. The cases live in a target of their own, `mcp_wire`.** Its `support.rs` is written anew from the frozen files of the target `mcp`, which are copied and not included. 166, AD10 and its note for 172.
- **D16. One case runs against a `pero daemon` process and compares with what that daemon answers**, not with a text of the skeleton, so it holds when 300 replaces the skeleton. 166, AD10, RD1 and RD2.
- **D17. Nothing changes in `pero-api`.** The wiring needs nothing that the crate does not offer: the prototype of this design built and ran the arm of D1 against the merged bridge.
- **D18. No new dependency, no manifest change, no global option.** 166, AD8; `CLAUDE.md`, “Dependencies”.

## 5. Interface

### 5.1 The top-level command

In `crates/pero/src/main.rs`, `Commands` becomes:

```rust
enum Commands {
    /// Runs the daemon: it serves the API on the Unix socket and runs the workflows.
    Daemon,
    /// Shows the daemon: its version, its load and the spaces that you see.
    Status(pero_api::cli::StatusArgs),
    /// Makes the daemon read the workflow files of folder-managed spaces now.
    Reload(pero_api::cli::ReloadArgs),
    /// Lists the names of the secrets that a step of a space may name.
    Secrets(pero_api::cli::SecretsArgs),
    /// Lists the variables of a space.
    Vars(pero_api::cli::VarsArgs),
    /// Starts a run of a workflow and prints its run id, or with --json the answer of the daemon.
    Run(pero_api::cli::RunArgs),
    /// Removes what the retention rules no longer keep.
    Prune(pero_ops::PruneArgs),
    /// Serves the commands of the daemon to an agent as MCP tools, over standard input and output.
    Mcp(pero_api::mcp::McpArgs),
    /// Runs the command of one step. The daemon starts it; it is not for a person.
    #[command(hide = true)]
    Wrapper(pero_wrapper::WrapperArgs),
}
```

Only the variant `Mcp` and its doc comment are new. On a branch that has taken in a main with more commands, `Mcp` is the last variant in front of `Wrapper` (166, AD3).

The texts, as the prototype printed them:

- `LINE`: `Serves the commands of the daemon to an agent as MCP tools, over standard input and output`. It is the doc comment without its full stop, which `clap` drops.
- `USAGE`: `Usage: pero mcp [OPTIONS]`. The one option is the global `--config`.

`pero --help` after the change:

```
Pero: a lightweight workflow orchestrator

Usage: pero [OPTIONS] <COMMAND>

Commands:
  daemon   Runs the daemon: it serves the API on the Unix socket and runs the workflows
  status   Shows the daemon: its version, its load and the spaces that you see
  reload   Makes the daemon read the workflow files of folder-managed spaces now
  secrets  Lists the names of the secrets that a step of a space may name
  vars     Lists the variables of a space
  run      Starts a run of a workflow and prints its run id, or with --json the answer of the daemon
  prune    Removes what the retention rules no longer keep
  mcp      Serves the commands of the daemon to an agent as MCP tools, over standard input and output
  help     Print this message or the help of the given subcommand(s)

Options:
      --config <FILE>  The main configuration file. Without it the environment variable PERO_CONFIG names the file, and without both no file is read
  -h, --help           Print help
  -V, --version        Print version
```

`pero mcp --help`, `pero mcp -h` and `pero help mcp`:

```
Serves the commands of the daemon to an agent as MCP tools, over standard input and output

Usage: pero mcp [OPTIONS]

Options:
      --config <FILE>  The main configuration file. Without it the environment variable PERO_CONFIG names the file, and without both no file is read
  -h, --help           Print help
```

A wrong usage, here `pero mcp extra`:

```
error: unexpected argument 'extra' found

Usage: pero mcp [OPTIONS]

For more information, try '--help'.
```

The two blocks of help are shown whole so that a reader sees them. A case fixes of them only what MH1 and MH2 say: a later task adds lines, and a longer name widens the column of the names.

### 5.2 The error of the command

`CommandError` gains one variant, behind `Cli`:

```rust
#[error(transparent)]
Mcp(#[from] pero_api::mcp::McpError),
```

`error_line` and `chain` do not change. With `S` for `pero_api::cli::safe_text`, the lines of the two errors of the bridge are:

- `pero: cannot read the input: <cause>` and a line feed, for `McpError::Input`;
- `pero: cannot write the output: <cause>` and a line feed, for `McpError::Output`;

where `<cause>` is `S` of the text of the system error, for a closed pipe on Linux and on macOS `Broken pipe (os error 32)`. No case compares a cause that the system words; a case compares the start of the line.

### 5.3 The arm

In `command`, behind the arm of `Prune`:

```rust
Commands::Mcp(args) => {
    let client = client(&env)?;
    let mut input = std::io::stdin().lock();
    let mut out = std::io::stdout().lock();
    pero_api::mcp::mcp(args, &client, &mut input, &mut out).await?;
}
```

In `reads_config`, with the client commands:

```rust
Commands::Mcp(_) => false,
```

### 5.4 The addition to the harness

A new file `tests/acceptance/src/conversation.rs`:

```rust
/// A process whose standard input a test writes and whose standard output it reads line by
/// line while the process runs.
pub struct Conversation { /* private */ }

impl Conversation {
    /// Starts the command with a pipe as its standard input and a pipe as its standard
    /// output, which the harness reads while the process runs.
    pub fn start(command: std::process::Command) -> Conversation;

    /// As `start`, with a standard output that nobody reads: the writing end of a pipe
    /// whose reading end was closed before the start.
    pub fn start_unread(command: std::process::Command) -> Conversation;

    /// Writes the text and one line feed to the standard input of the process.
    pub fn send(&mut self, line: &str);

    /// Writes the bytes to the standard input of the process as they are.
    pub fn send_bytes(&mut self, bytes: &[u8]);

    /// Closes the standard input of the process. A second call does nothing.
    pub fn close_input(&mut self);

    /// The next line of the standard output of the process, without its line feed.
    pub fn line(&mut self) -> String;

    /// Hands the termination signal for the process to the sender of the harness, while
    /// the harness holds the process.
    pub fn terminate(&mut self);

    /// Waits for the end of the process and of its standard output, and returns what it
    /// left behind.
    pub fn end(self) -> pero_acceptance::Output;
}
```

The file also has one constructor that only its unit tests call, `pub(crate)`, which takes the sender as `crate::daemon::Sender`; `start` and `start_unread` pass `crate::daemon::system_sender()`.

`tests/acceptance/src/lib.rs` gains the two lines

```rust
mod conversation;
pub use conversation::Conversation;
```

each at its place in the alphabetical order of its block, and nothing else in that file changes.

The module comment of `conversation.rs` says how the rules of `lib.rs` are kept, as the one of `piped.rs` does: the file builds no command; a test gives it one that `Sandbox::command` built; the only signal beside the `Child::kill` of a held child is the one that `terminate` hands to the sender of `daemon.rs`; the only pauses are those of `wait_for`. A failure of a function of the file is a panic that names what failed.

### 5.5 The acceptance target

`tests/acceptance/tests/mcp_wire/`, with `main.rs`, `support.rs` and the case modules. `tests/acceptance/Cargo.toml` does not change: a folder with a `main.rs` is a target, and the crate has every dependency the target needs (`pero-api`, `pero-contracts`, `pero-platform`, `serde_json`, `tempfile`).

## 6. Behaviour

“The socket” is the path that the setting `socket` gives, today the value of `PERO_DAEMON_SOCKET`. “The daemon” is whatever answers on the socket. `P` is the path of the socket as a text. `S(text)` is `pero_api::cli::safe_text(text)`. `GOOD`, `BAD` and `FAIL` are the tool results of section 5.4 of 153. A *message* is one JSON object on one line.

### The command

- MW1. The binary has the command `mcp`. It is not hidden and has no alias. Its grammar is `pero mcp`: `McpArgs` has no argument and no option (153, AR1).
- MW2. The variants of `Commands` stand in the order of 166, AD3: on main as it is, `Daemon`, `Status`, `Reload`, `Secrets`, `Vars`, `Run`, `Prune`, `Mcp`, `Wrapper`. `Mcp` stands behind `Prune` and is the last in front of `Wrapper`. Only `Wrapper` is hidden.
- MW3. `pero mcp` creates the clock, installs the logger and builds the runtime as every command does, builds a `Client` on the socket, locks the standard input and the standard output of the process, and calls `pero_api::mcp::mcp` with its arguments, that client, the locked input and the locked output. It does nothing else: it reads no file, passes no clock, writes no log record, starts no process, no thread and no task, installs no signal handler, and puts no buffer of its own around the input or the output.
- MW4. Every `Client` that the binary builds is still built by the one private function of `main.rs`. The text `settings::client(` stands once in that file (166, CM7).

### The help

- MH1. `pero --help` exits with 0 and writes nothing to standard error. Its standard output has a line whose first word is `mcp` and whose rest, without the spaces around it, is `LINE`. The names `prune`, `mcp` and `help` are the first words of lines that stand in this order; a later task may put other names between them.
- MH2. `pero mcp --help`, `pero mcp -h` and `pero help mcp` exit with 0 and write nothing to standard error. The first line of the standard output is `LINE`, and the output has the line `USAGE`.
- MH3. No help of the binary holds the text `wrapper` (166, HP4).
- MH4. A help is an answer of `parse`: no clock is created, the setting `socket` is not read, no request is sent and the standard input is not read. It is the one thing that a `pero mcp …` process writes to standard output that is no message of the protocol, and the bridge is not started for it.

### A wrong usage

- MU1. Every argument behind `mcp` but a help flag and `--config` is a wrong usage: the process exits with 2, writes nothing to standard output, and writes the answer of `clap` to standard error, whose first line is `error: unexpected argument '<argument>' found` and which has the line `USAGE`. No line starts with `pero: `. That holds for `extra`, `--json`, `--socket`, `-x`, `help`, `--version`, and for `x` behind `--`.
- MU2. A wrong usage is found before anything else is done (166, WU2): with `PERO_TEST_CLOCK` naming a file that does not exist the code is still 2, no request is sent, and the standard input is not read, so a process whose standard input stays open still ends.
- MU3. Every answer of `parse` to arguments of `mcp` that `Cli::try_parse_from` refuses with a usage of its own is the text that `Cli::try_parse_from` gives, unchanged (166, WU4).

### The option `--config`

- MC1. `reads_config` answers `false` for `Mcp`. Its `match` names every command and has no wildcard arm.
- MC2. `--config <FILE>` with `mcp`, in front of the command or behind it, with a space or with an equals sign, is the wrong usage whose first line is `error: the argument '--config <FILE>' cannot be used with the command 'mcp': the command reads no configuration file`, with the line `USAGE` and the code 2 (233, WC5). 300 lifts it; only unit cases hold it.
- MC3. `--config` more than once with `mcp` is the wrong usage whose first line is `error: the argument '--config <FILE>' cannot be used multiple times`, with the line `USAGE` and the code 2. It comes before MC2 (233, WC4 and WC7).

### The exit

- ME1. When the standard input has ended, the process exits with 0, after the last message was answered (153, FR5): whether or not anything was written, whether or not a call has failed, and whether or not a daemon was ever on the socket.
- ME2. When a message cannot be written, the standard error is the one line `pero: cannot write the output: <cause>` and the process exits with 1 (153, FR7; 166, EL2). It is not ended by a signal. What the bridge does not have to write does not fail: a process whose standard output nobody reads and whose input holds nothing that is answered exits with 0.
- ME3. When the input cannot be read, the standard error is the one line `pero: cannot read the input: <cause>` and the process exits with 1 (153, FR6).
- ME4. A failure before the bridge is started, of the clock, of the runtime or of the setting `socket`, is the error line of that failure and the code 1. Nothing was read from the standard input and nothing was written to the standard output. For a test clock file that is not there the line starts with `pero: cannot read the test clock file `.
- ME5. The process has no other end of its own: it does not end because the daemon is not there, because a message is wrong, or after a time (153, section 5.5).
- ME6. A termination signal ends the process by the default action of the system: there is no exit code, and the process writes nothing to either stream because of the signal. That holds while the bridge waits for a line and while a call waits for the answer of the daemon. A call that the daemon has already taken is not undone (153, section 5.6).

### Standard output and standard error

- MO1. What a running `pero mcp` writes to standard output is what the bridge wrote, byte for byte and in its order: messages, each followed by one line feed (153, B4). The binary writes nothing of its own there, before, between or after them.
- MO2. A message leaves the process when the bridge has written it: the answer to a request can be read while the standard input is still open.
- MO3. A message that is longer than a pipe holds passes whole, in both directions: a request on the standard input and an answer on the standard output.
- MO4. The log of the process goes to standard error and nowhere else, at every level: the one logger of the binary is built on `std::io::stderr()`.
- MO5. At the levels `error`, `warn` and `info` the standard error of `pero mcp` is empty while it runs and after the code 0, and is the one error line after the code 1 (153, D19; 166, EL3).
- MO6. With `PERO_DAEMON_LOG_LEVEL=trace` in the environment of the process, its standard output and its exit code are what they are without it. The standard error at that level is not defined by this task (166, section 8, entry 7).

### The daemon

The bridge decides these; the statements say what holds through the process, with the place in 153.

- MD1. At its start `pero mcp` asks nothing of the daemon. `server/discover`, `initialize`, `ping` and `tools/list` are answered with no daemon on the socket and no file at its path (153, D14, B6 and TL6).
- MD2. A call while nothing answers on the socket is a tool result, `FAIL` with one sentence that starts with `S("cannot connect to the daemon on the socket P: ")`, and the process goes on (153, TR4 and TC6).
- MD3. Every call opens its own connection: a call works once a daemon has come, and fails as in MD2 once it has gone again (153, D14; 150, N1).
- MD4. A daemon that takes a request and closes the connection without an answer gives `FAIL` with a sentence that starts with `S("the daemon on the socket P did not answer the request /v1/<name>: ")`, and the process goes on (153, TR4; its case 62). No case of this task repeats it.
- MD5. A daemon that takes a request and does not answer keeps the call waiting, with no limit of time (153, D12 and assumption A6). Nothing is written for the call. Only the end of the process ends the wait (ME6).
- MD6. What reaches the daemon is one request for each call that passed the checks of the bridge, with the arguments as its body, and nothing for any other message (153, TC5, B6 and ID1). The daemon sees the operating system user of the `pero mcp` process (153, ID1).
- MD7. Against a `pero daemon` process of the same build, a call is answered with the tool result of what that daemon answers to the same request: `GOOD(body)` when its status is 200 and `BAD(body)` otherwise. The daemon is not disturbed: afterwards it ends on its signal with the code 0, and its standard error holds no line that starts with `pero: `.

### The harness: `Conversation`

- CV1. `start(command)` gives the command the reading end of a new pipe as its standard input, the writing end of a second new pipe as its standard output, and a temporary file of the harness that has no name as its standard error. It starts the command through `HeldChild::spawn`, so a command of `pero prune` is refused before a process is started, with the panic of 233, WG1. After the start the harness holds neither the reading end of the input nor the writing end of the output: the command holds them, so it is dropped behind the start.
- CV2. A thread of the harness reads the standard output from before the start to its end, so the process is never kept waiting for a reader.
- CV3. `send_bytes(bytes)` writes the bytes to the standard input as they are, and `send(line)` writes the text and one line feed. The write is made by a thread of the harness, and the call waits for it through `wait_for`: a process that does not take its input ends the test by the watchdog and never holds it for ever. The call returns when the bytes are written, not when the process has read them. A write that fails, and a `send` behind `close_input`, is a panic.
- CV4. `close_input()` closes the writing end, so the process meets the end of its input behind everything that was sent. A second call does nothing. No other function closes the input: `end` leaves it open.
- CV5. `line()` returns the next line that the process has written whole: the bytes up to the next line feed, without it, read as UTF-8 with replacement. The lines come in their order, each once. The call waits through `wait_for`. When the output ends before a further whole line, it panics with the bytes behind the last line and the standard error so far.
- CV6. `terminate()` hands the sender the pair `(SignalTarget::Process(pid), Signal::Terminate)`, with the process id that `std` gave at the start, when the child is held, and does nothing when it is collected. It does not wait. Between the look at the state and the sender no call is made that could collect the child. No function of the file collects the child but `end` and the drop, and `end` takes the conversation, so every call of `terminate` that a test can write finds the child held (H11, H15).
- CV7. `end()` waits through `wait_for` for the end of the process and collects it, then for the end of its standard output. It returns the exit code (`None` for a process that a signal ended), as `Output::stdout` every byte that was read from the first on, the lines that `line` has returned among them, and the content of the file as `Output::stderr`. It closes no input and sends no signal: a process that still waits for its input ends the test by the watchdog.
- CV8. `start_unread(command)` does the same with an output pipe whose reading end it has closed before the start. Nothing is read, `Output::stdout` is empty, and `line()` panics.
- CV9. When a conversation is dropped, a child that is still held is ended with `Child::kill` and collected, and nothing is done for one that is collected. The drop never panics and waits for no thread. So when the watchdog ends a wait of this file, the child is ended and collected while the panic goes on.
- CV10. No function of the file adds, changes or removes an argument, a variable or the working folder of the command. The only signals are the one of CV6 and the `Child::kill` of CV9, and the only pauses are those of `wait_for`. The file does not name `send_signal`.
- CV11. The two pipes are made and the child is started under one lock of the file, so no child of a conversation is started between the making of another conversation's pipe and the marking of its ends. This narrows the window of 166 (design review 1, P3-8) and does not close it: a child that another function of the harness starts in that moment can still inherit an end.
- CV12. `lib.rs` changes by the two lines of section 5.4. No test that is frozen today changes its result.

### The work

- WK1. The diff of the developer touches `crates/pero/src/main.rs`, `crates/pero/src/tests.rs` and `tasks/175-mcp-wire/notes.md`, and nothing else. No `Cargo.toml` and not `Cargo.lock` change. Nothing below `crates/pero-api/` changes.
- WK2. The guards of 233 hold: `crates/pero/src/prune.rs` is not touched, no `.rs` file below `crates/pero` holds `use pero_ops` or `CARGO_BIN_EXE`, and the crate gets no library target (166, WK2; case 67 of `ops_wire_prune`).
- WK3. The module documentation of `main.rs` names the command `mcp` and says that its standard output belongs to the protocol.
- WK4. The unit tests of the crate read no variable of their process, start no process and open no socket. None calls `command` with `Commands::Mcp`: it would read the standard input of the test program.
- WK5. No file of the target `mcp_wire` holds `pero_exe`, `get_program`, `get_envs` or `current_exe`, and none builds a `Command` of its own. `conversation.rs` builds commands only in its unit tests: on `/bin/sh`, on `/bin/cat`, and for the refusal of CV1 on the name `pero`, which is never started.
- WK6. The text `"pero: ` still stands once in `main.rs`, in `error_line`, and `std::io::stdout()` is named in the crate only in the arms of `command` and in `prune.rs`.

## 7. Section 7 of 166, step by step

| Step of 166 | Here |
| --- | --- |
| AD1: the owning crate exposes the arguments type and the function | `pero_api::mcp::McpArgs` and `pero_api::mcp::mcp`, merged with 153. The binary adds no option |
| AD2: a variant with the help line as its doc comment | Section 5.1. `LINE` holds no `wrapper` |
| AD3: the place | MW2 |
| AD4: the arm of `reads_config` | MC1 |
| AD5: the arm of `command`, the client from the one function, a variant of `CommandError` only for a new error type | Sections 5.2 and 5.3, MW4 |
| AD6: the exit codes | ME1 to ME6; no code beyond 0, 1 and 2 |
| AD7: the error line | Nothing is added; ME2 to ME4 leave through `error_line` |
| AD8: no global option | None is added |
| AD9: the unit cases | Test cases 28 to 33 |
| AD10: the acceptance cases | Test cases 1 to 18; the case against a `pero daemon` process is case 18, and its two requests are a read and a start of a workflow that is not there |
| AD11: the module documentation | WK3 |
| AD12: the guards | WK2 and WK4 |

The form “a success as text and with `--json`” of AD10 has no place here: the command has no such output. Its place is taken by the conversations of the cases 9 and 10.

## 8. What the cases show, and what only 300 can show

**That no byte but protocol lines reaches standard output.** Three things together:

1. Every case that talks to a `pero mcp` process ends with the same check: the whole standard output of the process, from its first byte to its end, is exactly the lines that the test read while the process ran, each followed by one line feed, and each of those lines reads as one JSON object whose `jsonrpc` is `2.0`. The number of lines is the number of messages that the case expects an answer for. A banner, an empty line, a record of the log or a text behind the last message would fail it. A case in which nothing is to be written compares the standard output with the empty text.
2. The case with `PERO_DAEMON_LOG_LEVEL=trace` makes the same check (MO6, D12).
3. By reading (test case 36): the logger is built on `std::io::stderr()` in one place, `std::io::stdout()` is named only in the arms of `command` and in `prune.rs`, and the lints of the workspace deny `println!`, `eprintln!` and `dbg!` in the crate.

**What only 300 can show.**

1. The standard output of `pero mcp` at the level `trace` once the binary reads the setting `log_level`: case 17 of this task then becomes the proof and must pass unchanged. What the standard error holds at that level is for 300 (166, section 8, entry 7).
2. `--config` and `PERO_CONFIG` with `mcp`, the socket from the file and its default. The unit case 29 of this task is the one that 300 turns.
3. `pero mcp` against the real daemon: the real answers of the tools, the levels, and a refusal by level as a tool result. Case 18 compares with what the daemon answers and needs no change.
4. Whether a command ends quietly when the reader of its standard output has gone (166, section 8, entry 8). Case 15 (a) of this task holds today's answer.

**What no task of the loop shows.** A real agent host. The cases send the messages that the specification of 153 lists; no host program was started against the binary (“For the person”).

## 9. Files, the crate, dependencies

The task owns the crate `pero`.

| Who | Files |
| --- | --- |
| Developer | `crates/pero/src/main.rs`, `crates/pero/src/tests.rs`, `tasks/175-mcp-wire/notes.md` |
| Acceptance test author | `tests/acceptance/tests/mcp_wire/` (new), `tests/acceptance/src/conversation.rs` (new), `tests/acceptance/src/lib.rs` (the two lines of section 5.4), `tasks/175-mcp-wire/notes.md` |
| Designer | `tasks/175-mcp-wire/spec.md`, `test-cases.md`, `notes.md` |

The files for the freeze record of the board, after step 2a: everything below `tests/acceptance/tests/mcp_wire/`, `tests/acceptance/src/conversation.rs` and `tests/acceptance/src/lib.rs`. `git diff main -- tests/acceptance/src/lib.rs` shows two added lines and nothing else.

No new dependency, in the crate `pero` and in the acceptance crate: `pero` depends on `pero-api` already, and the harness file uses `std::io::pipe`, `std::sync::mpsc` and `std::thread` of the standard library, `tempfile` and `pero-platform`, which the crate has.

No change is needed in another crate or in the contracts, and no task is proposed.

## 10. Size and split

The task fits one pull request that a reviewer can read in one session. The product change is one file: one variant, one arm of five lines, one arm of `reads_config`, one variant of `CommandError` and a sentence of documentation. The unit cases are additions to one file. The harness file is about 250 lines with nine unit cases, and the target has 18 cases whose helpers are copies of frozen ones. There is no split.

## 11. Rows for the board

For the row of 300-assembly:

“From 175 design 1: 300 keeps the `Mcp` arm as 175 wrote it. Its change of the one client function (166, CM7) and of `reads_config` reaches `pero mcp` with the other client commands, and it turns unit case 29 of 175, the refusal of `--config` with `mcp`, as it turns unit case 33 of 166. When it makes the binary read the setting `log_level`, case 17 of 175, a conversation with `PERO_DAEMON_LOG_LEVEL=trace`, becomes the proof that no record of the log reaches the standard output of `pero mcp`: it passes unchanged, and 300 decides in its own cases what the standard error holds at that level. If 300 lets a command end quietly on a closed pipe (166, D10), case 15 (a) of 175 changes through specification review. No frozen case of 175 rests on a socket that is not set. Case 18 of 175 compares with what the daemon of 300 answers and needs no change.”

For the rows of the tasks that add a command to `crates/pero/src/main.rs` (172, 162, and the wiring of `install` in 232):

“From 175 design 1: `mcp` is wired. The variant of `install` and the variant of `ui`, with their arms and their lines in the list of unit case 37 of 166, go between `prune` and `mcp`; a command of 172 goes in front of `prune`; nothing goes between `mcp` and the hidden wrapper (166, AD3). The help case of 175 fixes only that `mcp` stands behind `prune` and in front of `help`, so a name between them changes no frozen case. Such a task is not in development at the same time as 175, or it takes main in before its code review.”

For a later task that has to drive a process over its standard input:

“From 175 design 1: the harness has `Conversation` in `tests/acceptance/src/conversation.rs`: a process whose standard input a test writes and whose standard output it reads line by line while the process runs, with `close_input`, `terminate` and `end`. A later task uses it and builds no second one.”

For the row of 175 itself, at the freeze record:

“From 175 design 1: the files of the freeze record are everything below `tests/acceptance/tests/mcp_wire/`, `tests/acceptance/src/conversation.rs` and `tests/acceptance/src/lib.rs`, whose difference from main is two added lines and nothing else.”

## 12. Assumptions

The concept says of the bridge only this: “MCP locally: the pero mcp command starts a short-lived bridge process. The agent talks to it over standard input and output, and the bridge talks to the daemon over the socket.” It names no exit code, no signal, no help and no closed pipe. `docs/open-questions.md` is not edited by this session: the main session records the entries.

- A1. The case at the log level `trace` is frozen before the binary can be given that level (D12). Until 300 it repeats the plain conversation.
- A2. A standard output that nobody reads is a failure with its line and the code 1 (D13), until 300 decides otherwise. An agent host that goes away and closes the input of the bridge as well gives the code 0 when nothing more was to be written.
- A3. A termination signal ends the bridge by the default action: no line, no exit code, and a call that the daemon has taken is not undone (D9).
- A4. `--config` with `mcp` is a wrong usage until 300, and only unit cases hold it (D3).
- A5. The harness addition is part of this task and no task of its own (D14), as `piped.rs` was part of 166.
- A6. The one case against a `pero daemon` process compares with the answer of that daemon (D16).
- A7. Without `PERO_DAEMON_SOCKET` the command fails at its start with the line of the setting, before it reads a message. That is the stub of the settings and ends with 300; no case holds it.

## 13. For the person

- **No real agent host was tried.** The bridge was driven by a test harness with the messages that 153 lists, in both eras. Whoever first connects a real host to `pero mcp` should record what it sends and what it shows. This repeats finding F8 of the design review of 153.
- **The log level `trace` cannot be set yet** (A1). The proof that the row of the board asks for is complete only when 300 reads the setting; until then it rests on the whole-output check at the level `info` and on reading the code.
- **A host that stops reading ends the bridge with the code 1 and one line on standard error** (A2). A host that closes the input ends it with 0. A host that sends a termination signal ends it at once, in the middle of a call too, and the daemon carries out what it has already taken (A3).
- **One long line can make the bridge hold about 72 MiB** for the time of that message (code review of 153, P3-3). The lightness budget of the concept speaks of the idle daemon; nothing bounds the bridge below the 4 MiB line that 153 allows.
- **The name of an unknown tool and a requested version come back with some control characters unescaped** (code review of 153, P3-1). It is a finding of 153, in `pero-api`, and this task does not touch it.

## 14. What was verified, and what was not

Verified in a scratch copy of the tree, on macOS 27.3 (arm64) with the pinned toolchain; the commands are in `notes.md`:

- The texts of section 5.1 and 5.2, printed by a test of the prototype: both helps, the wrong usages of MU1, MC2 and MC3, and the two error lines.
- The unit tests of `pero` and the seven frozen targets of section 3 with the product change.
- A draft of `Conversation` with `/bin/cat` and `/bin/sh`: lines in both directions, 300 000 bytes in one line, an output that nobody reads, `terminate` with a recording sender and with the real one, and the panic of `line` at the end of the output.
- Through that draft, a real `pero mcp` process of the prototype: a standard input of `/dev/null` (code 0, nothing written); a legacy and a modern conversation against a served `Canned` and against the stub engine, with the record of an applied workflow naming the user of the process; no daemon, a daemon that comes and one that goes; an output that nobody reads (the code 1 and `pero: cannot write the output: Broken pipe (os error 32)`, and the code 0 when nothing is to be written); a termination signal in a call whose request a thread of the test had read and held, and while idle (no exit code, an empty standard error); a body of 840 013 bytes that came back as one line of 1 800 138 bytes and a request of 300 000 bytes; a test clock file that is not there with the input left open (the code 1); lines that are no JSON and no UTF-8; and the skeleton daemon (`unavailable` for `daemon_status`, `not_found` for the start of a workflow in a space that is not there, each passed on as `BAD`).

Not verified:

- Nothing ran on Linux. The first run there is the check on GitHub of the published task. What could differ is the text of a cause that the system gives; no case compares one.
- The watchdog paths of `Conversation` were not run: they take 60 seconds each by design (test case 40 reads them).
- The window of CV11 was not seen to happen, with or without the lock.
- The unit cases 28 to 33 were not written as the developer will write them; one test of the prototype printed the texts they compare.
