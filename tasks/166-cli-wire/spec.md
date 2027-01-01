# 166-cli-wire: specification

The four client commands of 152 in the binary, what they do as processes, and the error line of every command through `safe_text`.

Design 2, after design review 1 (`design-review-1.md`); `notes.md` says what changed for each finding. Written on main `d19ed58`, in which 152 is merged (pull request 68). Main is `d9a292e` since then (231), and nothing of it changes this design (section 3).

## 1. Scope

The line of the board:

> Proposed by the 152 design (section on the split) and ruled by its design review 1 (bf1f420): confirmed. The four variants `status`, `reload`, `secrets`, `vars` in the binary, the process-level cases (exit 1 of a rejected reload, exit 2, help, `reads_config`, `--config`) and the error line of every command through `safe_text`. P3-9: that error line touches lines that frozen cases of 020 and 233 look at; the design of 166 checks them first. Starts right after 152 merges. From 152 code review 1 (d58fc1a), what cannot be known before 166: the four commands as processes (help, exit 2 through the binary's parser, `--config`, exit 1 of a rejected reload with its line on standard error); standard output through a pipe and a closed pipe; the error line through `safe_text`, which until then carries three raw texts of the daemon (the version text in `OtherVersion`, the member name that `serde_json` quotes in `unknown field`, an `ApiError` message), and the frozen error lines of 020 and 233; whether a real daemon names `pero_api::cli::VERSION`; a real daemon's order of spaces, pools in two spaces, and an administrator's empty reload; `Transport` through a command. From 152 integration 1 (5f3c20f, P3-1; specification 5.8, RN2): the help line of `pero run` in `crates/pero/src/main.rs` still says that it prints its run id, although `--json` prints the answer; 166 corrects it.

In scope:

- The variants `Status`, `Reload`, `Secrets` and `Vars` of the top-level command of the binary, each with its arm, and their answers of `reads_config`.
- What the four commands do as processes: the help, a wrong usage with the code 2, a failure with the code 1 and one line on standard error, a rejected reload, standard output into a file, into a pipe and into a pipe that nobody reads.
- The error line of every command of the binary (`daemon`, `status`, `reload`, `secrets`, `vars`, `run`, `prune`, `wrapper`) through `pero_api::cli::safe_text`.
- The help line of `pero run`.
- One rule for adding a command to the binary (section 7), which 172 and the tasks that wire `ui`, `mcp` and `install` repeat.
- A small addition to the acceptance harness: a process whose standard output is a pipe (section 5.4).

Out of scope:

- Anything in `pero-api`. The functions, the argument types, the texts and `safe_text` are those of 152 and are not changed. The commands of 167 to 171 are wired by 172.
- The configuration of a client. The socket still comes from the stub `settings::client`, which reads `PERO_DAEMON_SOCKET` alone; 300 replaces it. `--config` stays a wrong usage with a client command until then (CF1).
- The answers of `clap`: the help, the version and a wrong usage are written as `clap` writes them (EL5, assumption A3).
- The log of the daemon (300).
- Ending quietly when the reader of a pipe has gone (300; SO3, assumption A4).
- `pero mcp`, `pero ui`, `pero install`.

## 2. What exists

- `crates/pero/src/main.rs` has the commands `daemon`, `run`, `prune` and the hidden `wrapper`, the global option `--config`, and the functions `parse`, `command_of`, `refusal`, `config_count`, `reads_config`, `chain`, `main`, `run` and `command`. `main` writes `pero: `, `chain(error)` and a line feed to standard error with one call and exits with 1.
- `pero_api::cli` (152) has `VERSION`, `OutputArgs`, `RunArgs`, `StatusArgs`, `ReloadArgs`, `SecretsArgs`, `VarsArgs`, the functions `run`, `status`, `reload`, `secrets`, `vars`, the function `safe_text` and the error `CliError`. Section 5.9 of `tasks/152-cli/spec.md` names the variants and the help lines that this task wires.
- The daemon of main is the skeleton of 020: it serves `run_start` and `workflow_schema` and answers the other seventeen commands, the four of this task among them, with `unavailable` and the message `the skeleton does not serve the command <name>`.
- The harness starts `pero` only through `Sandbox`, and `Sandbox::run` takes the standard output and the standard error into files. `Served` serves a `Dispatch` of a test on the socket of a sandbox. `HeldChild::spawn` refuses a command of `pero prune` (233, WG1).
- `tests/acceptance/tests/cli/` (152, frozen) runs the four functions in the test process and `pero run` as a process.

## 3. The frozen error lines, checked first

**The answer: no frozen test changes.** Routing the text behind `pero: ` through `safe_text` changes no byte that a frozen case looks at.

Why: `safe_text` changes a text only where it holds one of the 76 unsafe characters (152, section 5.4), and a text without one is returned as it is (EL4). Four frozen targets look at an error line of the binary, two more than the board names:

| Target | Cases | What they compare | An unsafe character in it |
| --- | --- | --- | --- |
| `skeleton` (020) | 07, 08: the test clock file; 09, 11: no daemon; 29: a space that is not there; 30: a socket path that exists | That the line starts with `pero: `, is one line, and holds a path of the sandbox or the word `nope` | None |
| `ops_wire_prune` (233) | 23 to 33: the refusals and failures of `pero prune` | The whole standard error, `pero: <text>` and a line feed, or one line that starts with a text | None: the texts hold paths of the sandbox, quotes and back quotes |
| `api_server` (150) | 04 to 11 of `socket_file.rs`: `pero daemon` on a socket path that cannot be bound | The whole line `pero: cannot listen on the socket <path>: <cause>` or its start | None |
| `cli` (152) | 49 and 51 of `run.rs`: an error of the daemon and an answer that does not read, through `pero run` | The whole standard error | None: the message is one of the stub, and the body is `{"added_later":true}` |

Every path in these lines lies below the temporary folder of its test. A line would change only if that folder itself had an unsafe character in its path, and no run has such a folder. One-line checks become stronger: a line feed inside a text is now the two characters `\n`.

It was also run. In a scratch copy of main `d19ed58` with the product change applied (the four variants, the error line through `safe_text`, the help line of `pero run`), on macOS 27.3 with the pinned toolchain: case 67 of `ops_wire_prune` alone and first, then the unit tests of the crate `pero` and every test program of the acceptance crate. All passed: 33 unit tests of `pero`, `skeleton` 42 of 42, `ops_wire_prune` 47 of 47, `api_server` 48 of 48, `cli` 54 of 54, and no test program failed. Nothing of it ran on Linux (section 13).

Main moved on while this design was written: `d9a292e` merged 231 with one more acceptance target, `ops_system_space`. It compares one standard error of a `pero` process, that of a `pero prune` which succeeds, and expects it empty (`step.rs`); it looks at no error line. Design review 1 (ruling 1) read every frozen target on that main and ran them with the product change of this design: case 67 alone and first, then the unit tests of `pero` and the whole acceptance crate, 65 results and all of them `ok`, with `ops_system_space` 41 of 41. So the answer holds for that main too, and case 44 runs the five targets again on the branch.

## 4. Decisions

- **D1. The four variants are those of section 5.9 of the 152 specification**: the names, the argument types and the help lines. The binary adds no option, no alias and no default to a command (`CLAUDE.md`, “Commands”: the crate that owns a command exposes its arguments type and its function; only `pero` defines the top-level command and parses).
- **D2. Each arm is the arm of `Run`**: a client on the socket of the setting `socket`, the locked standard output as the writer, the function of `pero_api::cli`, and `?` (`CLAUDE.md`, “Output and log”: a command writes to a writer it is given; design rule “thin clients of one API”). The client is built in one private function of `main.rs`, so that 300 gives every client command the configuration by changing one place (assumption A8).
- **D3. The exit codes are 0, 1 and 2 and nothing else** (`CLAUDE.md`, “Commands”; 152, A2). A reload with a rejected entry is a failure: its entries on standard output, one line on standard error, the code 1 (152, RL8).
- **D4. The error line of every command goes through `safe_text`**, in one function, `error_line` (152, section 13 and A4; its code review 1, P3-1). It is the line of the binary and not of a command, so every command gets it, the daemon and the wrapper too.
- **D5. Only the text behind `pero: ` is escaped.** An answer of `clap` and a record of the log are written as before (assumption A3).
- **D6. No frozen test changes** (section 3).
- **D7. The help line of `pero run`** says both outputs: `Starts a run of a workflow and prints its run id, or with --json the answer of the daemon` (152 integration 1, P3-1; assumption A2).
- **D8. The order of the variants is the order of the help**, and it has a rule (section 7, AD3): the daemon first, then the client commands in the order of the table in section 4 of the 152 specification, then the other commands, then the hidden wrapper. The concept names no order (assumption A1).
- **D9. `reads_config` is `false` for the four**, as for `run`, until 300 gives the clients the configuration (152, section 5.9). The refusal of `--config` with them is held by unit cases and by no acceptance case: 300 lifts it, and a frozen test would stand in its way. It is the reason 233 gave for WC5 (its `test-cases.md`; assumption A5). What does not change with 300, `--config` twice, has an acceptance case.
- **D10. A pipe that nobody reads is a failure like any other**: `pero: cannot write the output: <cause>` and the code 1, as for `pero run` today and as case 33 of 233 holds for `pero prune`. 300 may decide that the binary ends quietly for that one cause (152, section 13); it then changes case 26 of this task through its specification review (assumption A4).
- **D11. The cases of a pipe need the harness**: `Sandbox::run` takes the output into files. Two functions in a new file of the harness, written by the acceptance test author inside this task, as 233 added its helper (the rule of `tests/acceptance/src/lib.rs`: a later task puts its helpers into a file of its own; assumption A6).
- **D12. The case against a real daemon process compares with what that daemon itself answers**, and not with a text of the skeleton. So it holds today, when the daemon answers `unavailable`, and after 300, when it answers for real (`CLAUDE.md`, “Tests”: the skeleton must build and pass after every task; assumption A7).
- **D13. The acceptance cases are a new target, `cli_wire`**, with helpers of its own. Every `pero` process is started through the harness, and no file of the target names the executable (152, section 7; 027, section 12).
- **D14. No new dependency** (`CLAUDE.md`, “Dependencies”).
- **D15. The unit tests of the crate read no variable of their process, start no process and open no socket** (233, WT7). So no unit test calls `command` with a client command; what a client command does is seen by the acceptance cases.
- **D16. The task fits one pull request**; there is no split (section 10).

## 5. Interface

### 5.1 The top-level command

`crates/pero/src/main.rs`. The enum after this task, with the doc comments that are the lines of the help:

```rust
#[derive(Debug, Subcommand)]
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
    /// Runs the command of one step. The daemon starts it; it is not for a person.
    #[command(hide = true)]
    Wrapper(pero_wrapper::WrapperArgs),
}
```

A type of `pero_api` or `pero_wrapper` may be written with its path or imported; a name of `pero_ops` keeps its path (233, WW3). `Cli`, its option `--config` and the attributes of the command do not change.

The functions that the unit tests of 020 and 233 call keep their signatures: `parse(args: &[OsString]) -> Result<Cli, clap::Error>`, `reads_config(command: &Commands) -> bool`, `config_count(args: &[OsString]) -> usize`, `chain(error: &dyn Error) -> String` and `command(command: Commands, config: Option<PathBuf>, clock: SharedClock) -> Result<(), CommandError>`. `CommandError` gains no variant: an error of the four is a `CliError`, which it holds already.

### 5.2 The error line

```rust
/// The line that a failed command leaves on standard error: `pero: `, the chain of the
/// error as a terminal may show it, and a line feed.
pub(crate) fn error_line(error: &dyn std::error::Error) -> String;
```

In `crates/pero/src/main.rs`. `S` is `pero_api::cli::safe_text` (152, section 5.4).

### 5.3 The texts of the four commands

The lines of the help, as `clap` writes them, without the full stop:

| Command | Line |
| --- | --- |
| `status` | `Shows the daemon: its version, its load and the spaces that you see` |
| `reload` | `Makes the daemon read the workflow files of folder-managed spaces now` |
| `secrets` | `Lists the names of the secrets that a step of a space may name` |
| `vars` | `Lists the variables of a space` |
| `run` | `Starts a run of a workflow and prints its run id, or with --json the answer of the daemon` |

The usages:

| Command | The full usage |
| --- | --- |
| `status` | `Usage: pero status [OPTIONS]` |
| `reload` | `Usage: pero reload [OPTIONS] [SPACE]` |
| `secrets` | `Usage: pero secrets [OPTIONS] <SPACE>` |
| `vars` | `Usage: pero vars [OPTIONS] <SPACE>` |

`clap` writes the full usage in the help and in most wrong usages. In some it writes a shorter one that names only what the arguments gave, such as `Usage: pero vars --json <SPACE>` for a missing space and `Usage: pero status --json` for `--json=yes`. So a case compares the full usage only where this specification names it, and otherwise looks for a line that starts with `Usage: pero <command>`.

The two wrong usages of the binary that a case of this task compares (233, section 5.3):

- `TWICE`: `error: the argument '--config <FILE>' cannot be used multiple times`
- `COMMAND(name)`: `error: the argument '--config <FILE>' cannot be used with the command '<name>': the command reads no configuration file`

### 5.4 The addition to the harness

A new file, `tests/acceptance/src/piped.rs`, and two lines in `tests/acceptance/src/lib.rs`: `mod piped;` and `pub use piped::{run_closed_stdout, run_piped};`. No other file of the harness changes. The acceptance test author writes both.

```rust
/// Runs the command to its end with its standard output in a pipe, which the harness
/// reads to its end while the process runs.
pub fn run_piped(command: std::process::Command) -> Output;

/// Runs the command to its end with a standard output that nobody reads: the writing end
/// of a pipe whose reading end was closed before the start.
pub fn run_closed_stdout(command: std::process::Command) -> Output;
```

`Output` is `pero_acceptance::Output`. A test gives the functions a command that `Sandbox::command` built: `run_piped(sb.command(&["vars", "team"]))`. The statements PH1 to PH6 say what they do. The module comment of the file says, as the one of `tests/acceptance/src/prune.rs` does, how the rule of `lib.rs` (“Start `pero` only through `Sandbox`”) is kept: the two functions build no command, and a test gives them one that `Sandbox::command` built.

### 5.5 The acceptance target

`tests/acceptance/tests/cli_wire/`: `main.rs`, `support.rs` and the modules of the cases. The target includes no file of another target. Its `support.rs` holds its own copy of the helpers of `tests/acceptance/tests/cli/support.rs` that its cases use (`Canned`, `canned`, `stub`, `On` with `msg`, `post` and `assert_requests`, `unread`, `assert_safe_lines`, `is_unsafe`, the seeds and the constants); the file of 152 is frozen and is not touched. `tests/acceptance/Cargo.toml` does not change.

## 6. Behaviour

“The socket” is the path that the setting `socket` gives, today the value of `PERO_DAEMON_SOCKET`. “The four” are `status`, `reload`, `secrets` and `vars`. A *failed command* is a process of the binary that exits with 1. The texts for a person and the JSON of the four are those of sections 5.5 to 5.7 of the 152 specification.

### The commands

- CM1. The binary has the commands `status`, `reload`, `secrets` and `vars`. None is hidden, and none has an alias.
- CM2. Their grammar is that of their argument types (152, section 5.1 and G6): `pero status [--json]`, `pero reload [SPACE] [--json]`, `pero secrets SPACE [--json]`, `pero vars SPACE [--json]`. `--json` may stand before or behind a space.
- CM3. A command of the four creates the clock, installs the logger and builds the runtime as every command does, builds a `Client` on the socket, and calls its function of `pero_api::cli` (`status`, `reload`, `secrets`, `vars`) with its arguments, that client and the locked standard output. It does nothing else: it reads no file, writes no log record and starts no process. The requests that reach the daemon are those of the function (152: ST1, RL1, RL5, RL6, SE1, VA1).
- CM4. The process exits with 0 when the function returns `Ok`, and with 1 and the error line (EL2) when it returns an error.
- CM5. `pero reload` with at least one rejected entry writes what the function writes, the entries and the line of the counts or with `--json` the answer, to standard output, writes the one line `pero: the reload has rejected entries: <r> of <n>` to standard error, and exits with 1.
- CM6. The variants of `Commands` stand in the order of section 5.1: `Daemon`, `Status`, `Reload`, `Secrets`, `Vars`, `Run`, `Prune`, `Wrapper`.
- CM7. Every `Client` that the binary builds is built by one private function of `main.rs`: today for `run` and the four, later for every command that needs one, the commands of 172, `ui` and `mcp` among them (AD5). The text `settings::client(` stands once in that file.

### The help

- HP1. `pero --help` exits with 0 and writes nothing to standard error. Its standard output lists the commands: for each command of the table in section 5.3 it has a line whose first word is the name of the command and whose rest, without the spaces around it, is the line of the table. The names `daemon`, `status`, `reload`, `secrets`, `vars`, `run` and `prune` are the first words of lines that stand in this order; a later task may put other names between them.
- HP2. For each of the four, `pero <command> --help`, `pero <command> -h` and `pero help <command>` exit with 0 and write nothing to standard error. The first line of the standard output is the line of the table, and the output has the full usage of section 5.3 as a line and a line that holds `--json` and `Print the answer of the daemon as one line of JSON, for a script`.
- HP3. The line of `run` in `pero --help`, and the first line of `pero run --help`, is the line of the table. No help holds `and prints its run id` at the end of a line.
- HP4. No help of the binary holds the text `wrapper` (020, M1; 233, WC1).
- HP5. A help is an answer of `parse`: no clock is created, the setting `socket` is not read and no request is sent.

### A wrong usage

- WU1. A wrong usage of one of the four exits with 2, writes nothing to standard output, and writes the answer of `clap` to standard error: a first line that starts with `error: ` and a line that starts with `Usage: pero <command>`. No line starts with `pero: `.
- WU2. It is found before anything else is done (020, M3 and M4; 233, WC8): with `PERO_TEST_CLOCK` naming a file that does not exist the code is still 2, and no request is sent.
- WU3. A space that is no name (`Team`, an empty text) is a wrong usage that shows the refused value between single quotes and the full usage of the command, which `parse` adds (233, WC9).
- WU4. Every answer of `parse` to arguments of the four that `Cli::try_parse_from` refuses with a usage of its own is the text that `Cli::try_parse_from` gives, unchanged.

### The option `--config`

- CF1. `reads_config` answers `false` for `Status`, `Reload`, `Secrets` and `Vars`. Its `match` still names every command and has no wildcard arm.
- CF2. `--config <FILE>` with one of the four, in front of the command or behind it, is the wrong usage `COMMAND(name)` with the full usage of that command (233, WC5).
- CF3. `--config` more than once with one of the four is the wrong usage `TWICE` with the full usage of that command (233, WC4). The order of the refusals is unchanged (233, WC7).

### The error line

- EL1. `error_line(error)` is the text `pero: `, then `S(chain(error))`, then one line feed. `chain` is unchanged.
- EL2. When a command fails, `main` writes `error_line` of its error to standard error with one call and exits with 1. That holds for every command of the binary. No other code of the crate writes the error of a command; the text `"pero: ` stands once in `main.rs`, in `error_line`.
- EL3. The line holds no unsafe character before its line feed and exactly one line feed, its last character: a line feed inside a text of the error is the two characters `\n`. At the log levels `error`, `warn` and `info` the standard error of a failed command of the four and of `run` is that one line (152, section 5.9).
- EL4. For an error whose chain holds no unsafe character the line is the one that the binary wrote before this task, byte for byte.
- EL5. An answer of `clap`, the help, the version or a wrong usage, is not an error line and is written as `clap` writes it. It can hold an argument of the caller as the caller gave it. It is also the one place where the binary ends quietly today: a help whose standard output is a pipe that nobody reads exits with 0 and writes nothing, because `clap` drops the error of its write. No case holds that, because it is an answer of `clap` and no decision of this task; whoever decides the closed pipe (SO3, assumption A4) should know it.
- EL6. The records of the log are not changed by this task.

### Standard output

- SO1. What one of the four writes to standard output is what its function wrote, byte for byte, whatever the standard output is: a file, a pipe or a terminal. A failed command has written nothing to standard output, with the one exception of CM5.
- SO2. An output that is longer than a pipe holds arrives whole and in order through a pipe whose reader takes it, and the process exits with 0.
- SO3. When the standard output is a pipe that nobody reads, a command that has something to write fails: nothing is read from the pipe, the standard error is the one line that starts with `pero: cannot write the output: `, and the process exits with 1. It is not ended by a signal. That holds also for a reload with a rejected entry: the line is the one of the write. A help is no such command: it is an answer of `clap` (EL5).
- SO4. With such a standard output, a command that has nothing to write (152, SE1 and VA1: a space without a secret or without a variable) exits with 0 and an empty standard error, and a command whose request fails writes the error line of that failure and exits with 1.

### A daemon process

In RD1 and RD2 “the daemon” is whatever answers on the socket: a `pero daemon` process of the same build, or a server of a test.

- RD1. For a command of the four whose API command the daemon answers with an error that is neither `unknown_command` nor `bad_request`: the process exits with 1, writes nothing to standard output, and its standard error is `pero: `, `S` of the message of that error and a line feed.
- RD2. For a command of the four whose API command the daemon answers with the status 200, for `reload` with an answer that has no rejected entry: the process with `--json` exits with 0, writes nothing to standard error, and its standard output is one line that reads as the JSON value of the answer of the daemon.
- RD3. A `pero daemon` process is not disturbed by the four: after them it ends on its signal with the code 0, and its standard error holds no line that starts with `pero: `.

### The harness functions

- PH1. `run_piped(command)` gives the command its standard input from `/dev/null`, the writing end of a new pipe as its standard output, and a temporary file of the harness as its standard error. It starts the command through `HeldChild::spawn`, so a command of `pero prune` is refused before a process is started, with the panic of 233, WG1. After the start the harness holds no writing end of the pipe: the command holds that end, so the function drops the command before it waits. Without that the reader of PH2 never meets the end.
- PH2. A thread of the harness reads the reading end to its end while the process runs. The function waits for the end of the process with `wait_for`, as `Sandbox::run` does, and then for the end of the reader with `wait_for`. It returns the exit code (`None` for a process that a signal ended), every byte that was read as `Output::stdout`, and the content of the file as `Output::stderr`.
- PH3. `run_closed_stdout(command)` does the same with a pipe whose reading end it has closed before the start. Nothing is read, and `Output::stdout` is empty.
- PH4. When the watchdog of `wait_for` ends a wait, a child that is still held is ended and collected before the panic goes on (020, H11 and H15).
- PH5. Neither function adds, changes or removes an argument, a variable or the working folder of the command. Neither sends a signal but the one of PH4, and neither sleeps but through `wait_for`.
- PH6. `lib.rs` changes by the two lines of section 5.4. No test that is frozen today changes its result.

### The work

- WK1. The diff of the developer touches `crates/pero/src/main.rs`, `crates/pero/src/tests.rs` and `tasks/166-cli-wire/notes.md`, and nothing else. `crates/pero/Cargo.toml` and `Cargo.lock` do not change.
- WK2. The guards of 233 hold: `crates/pero/src/prune.rs` is not touched, no `.rs` file below `crates/pero` holds `use pero_ops` or `CARGO_BIN_EXE`, and the crate gets no library target (233, WW3 and WW6; its case 67).
- WK3. The module documentation of `main.rs` names the four commands beside the others and says that the error line is written in one place.
- WK4. The unit tests of the crate read no variable of their process, start no process and open no socket. None calls `command` with `Status`, `Reload`, `Secrets`, `Vars` or `Run`.
- WK5. No file of the target `cli_wire` holds `pero_exe`, `get_program`, `get_envs` or `current_exe`, and none builds a `Command` of its own on a path of the binary or on the name `pero` (027, section 12). The one `Command` that a harness unit test of `piped.rs` builds on the name `pero` is never started: it is the command that PH1 refuses.

## 7. Adding a command to the binary

The one place for it. 172 repeats these steps for each command it wires, and so do the tasks that wire `ui`, `mcp` and `install`.

- AD1. The crate that owns the command exposes its `clap` arguments type and its async function (`CLAUDE.md`, “Commands”). The binary adds no option, no alias and no default, and parses nothing itself.
- AD2. The command is a variant of `Commands` that holds the arguments type. Its doc comment is the line of the help, one sentence, taken from the specification of the task that built the command. No help text holds the word `wrapper` (HP4): two frozen cases fail on it.
- AD3. The place of the variant. `Daemon` is first. Then come the client commands, in the order of the table in section 4 of `tasks/152-cli/spec.md`: `status`, `reload`, `secrets`, `vars`, `run`, `rerun`, `resume`, `cancel`, `runs`, `show`, `logs`, `workflows`, `workflow`, `schema`, `pause`, `unpause`, `check`, `apply`, `delete`. Then come the commands that are not in that table, in this order: `prune`, `install`, `ui`, `mcp`; the two of Operations stand together, and the two that serve another program, a browser and an agent, come last. A command that is not yet there leaves no gap: `ui` stands behind `install` when `install` is there and behind `prune` when it is not. The hidden `Wrapper` is last. The order is the same whichever task merges first. In the enum and in the two `match`es each command has lines of its own, so tasks that add variants in different places of this order do not meet in one line there. Two things they do share: the tasks that wire `install`, `ui` and `mcp` add behind the same line, and every wiring task adds a line to the list of AD9. So two wiring tasks are not in development at the same time, or the later one takes main in before its code review.
- AD4. `reads_config` gets an arm for the variant; the `match` has no wildcard, so a command without an arm does not compile. A command that builds a `Client`, whether the table of 152 lists it or not (`ui` and `mcp` are clients outside it), answers what `Run` answers: `false` today, `true` from 300 on.
- AD5. `command` gets an arm. A command that builds a `Client` takes it from the one function of CM7 and from nowhere else, `ui` and `mcp` too, so that 300 has one place to change. For a command of `pero_api::cli` the arm is two statements: that client, and the function of the command with the locked standard output, followed by `?`. `CommandError` gains a variant only for an error type that it does not hold yet, as `#[error(transparent)]`.
- AD6. The exit codes are 0, 1 and 2. A command that needs more defines them in its own specification and says there how `main` gives them.
- AD7. The error line needs nothing: every error of every command leaves through `error_line`.
- AD8. No global option is added without a change of the harness: `is_cleanup` of `tests/acceptance/src/prune.rs` passes over the value of `--config` alone, and the value of another global option would be read as the word of the command.
- AD9. Unit cases in `crates/pero/src/tests.rs`: the arguments parse into the variant; the answer of `reads_config` and the refusal of `--config` while it is `false`; a wrong usage has the code 2, goes to standard error and shows a usage; the help names the command with its line; the list of the names of the commands, which is compared whole (case 37 of this task), has the new name at its place. That list stands in the test one name to a line, as the lines of one text literal, which the formatter does not repack: an array of short texts would be packed several to a line, and every wiring task would then edit the same line.
- AD10. Acceptance cases in a target of the wiring task, with every process started through the harness: the help and a wrong usage; against `Served` with the stub engine or a `Dispatch` of the target, a success as text and with `--json`, the requests that arrive, and a failure with the code 1 and its one line; against a `pero daemon` process, a case of the form of RD1 and RD2, which compares with what that daemon answers and not with a text of the skeleton. Such a case sends each request twice, once itself and once through `pero`, and compares the two answers. So every row of it names a request that any daemon answers the same twice: a read, or a change of something that is not there. A change that a daemon would carry out, a `rerun`, a `pause` or an `apply` of something that exists, is no row: it would be answered twice differently on the day 300 serves the command, in a frozen case. A thread of a case that stands in for the daemon reads a request whole before it answers or closes (the rule of `test-cases.md` of this task).
- AD11. The module documentation of `main.rs` names the command.
- AD12. The guards of WK2 and the rule of WK4 hold for every such task.

## 8. A real daemon: what this task shows, and what only 300 can show

**What this task shows against a `pero daemon` process as it is on main.** Case 21 starts the daemon of a sandbox and runs the four against it. The daemon of main is the skeleton, so each of the four ends with the code 1, an empty standard output and the one line `pero: the skeleton does not serve the command <daemon_status, daemon_reload, secret_names or space_vars>`. That shows, end to end through a real socket of a real daemon: that each command reaches the daemon with the request of its own API command, `reload` with `daemon_reload` first, because the message names the command; that an error of the daemon becomes the one line and the code 1; and that the daemon goes on and ends cleanly. The case does not compare the text of the skeleton: it asks the daemon itself and compares with its answer (RD1), so it still holds when 300 replaces the skeleton. The success side of the same comparison (RD2) runs today against the stub engine, in case 22.

**What only 300 can show.** For the board, as one list:

1. Whether a real daemon names `pero_api::cli::VERSION` as its version: `pero status` against the daemon of the same build writes `daemon version <VERSION>`, and an answer that does not read from that daemon is not blamed on its version (016, B35; 152 design review 1, P3-1). The skeleton serves no `daemon_status`, so `Client::daemon_version` is `None` against it.
2. `pero status` against a real daemon: the order of the spaces, pools in two spaces, the levels and the modes as the configuration gives them.
3. `pero reload` by an administrator that changes nothing, and that the levels and modes of `daemon_status` are those by which the daemon chose the spaces it reloaded (152, RL5).
4. The real answers of the four: the names of the secrets of a configured space, the variables with what a space inherits, the entries of a reload with real paths and the findings of the real preflight, and the code 1 of a reload that the real gate rejects.
5. `--config` and `PERO_CONFIG` with the client commands once `reads_config` answers `true` for them, the socket from the file, `PERO_DAEMON_SOCKET` over it, and the default socket in the data root. Unit case 33 of this task is the one that 300 changes.
6. Access through the real check: a caller that is not the user of the daemon, the socket for a group, and a refusal by level as a line of the CLI.
7. The standard error of a failed command at the log levels `debug` and `trace`, where records of other code may stand in front of the line (130, its note for the clients).
8. Whether the binary ends quietly when the reader of its pipe has gone (152, section 13). Case 26 of this task holds today's answer, the line and the code 1.

Two things beyond that list, from design review 1 (ruling 8). The list itself is unchanged, because the line of the board for 300 names it.

- The records of the daemon's log are written raw (EL6, A3): a name that a request carries can reach the terminal of the person who reads the log. 300 decides whether they go through `safe_text`; this task decides nothing about them.
- The first half of entry 6, a caller that is not the user of the daemon, needs a second account of the system. The loop cannot make one, so 300 cannot show it either, and it stays with the person.

## 9. Files, the crate, dependencies

The task owns the crate `pero`.

| Who | Files |
| --- | --- |
| Developer | `crates/pero/src/main.rs`, `crates/pero/src/tests.rs`, `tasks/166-cli-wire/notes.md` |
| Acceptance test author | `tests/acceptance/tests/cli_wire/` (new), `tests/acceptance/src/piped.rs` (new), `tests/acceptance/src/lib.rs` (the two lines of section 5.4), `tasks/166-cli-wire/notes.md` |
| Designer | `tasks/166-cli-wire/spec.md`, `test-cases.md`, `notes.md`, and the section `## 166-cli-wire` of `docs/open-questions.md` |

The files for the freeze record of the board, after step 2a: everything below `tests/acceptance/tests/cli_wire/`, `tests/acceptance/src/piped.rs` and `tests/acceptance/src/lib.rs`. `git diff main -- tests/acceptance/src/lib.rs` shows two added lines and nothing else (design review 1, ruling 2).

No new dependency, in the crate `pero` and in the acceptance crate: `pero` depends on `pero-api` already, and the harness uses `std::io::pipe` of the standard library and `tempfile`, which it has.

No change is needed in another crate or in the contracts, and no task is proposed.

## 10. Size and split

The task fits one pull request that a reviewer can read in one session. The product change is one file: four variants, four arms of two statements each, four arms of `reads_config`, one function of three lines and one doc comment. The unit cases are additions to one file. The acceptance target has 27 cases with helpers that are copies of frozen ones, and the harness file is about a hundred lines with three unit cases. There is no split.

## 11. Notes for other tasks

- **172-cli-wire-rest.** Section 7 is your recipe. The help lines and the usages come from the specifications of 167 to 171. Your cases live in a target of your own; `support.rs` of `cli_wire` is frozen with this task and is copied, not included. Unit case 37 compares the whole list of the names of the commands, one name to a line: each of your cuts puts its names into it. Every row of your case against a `pero daemon` process names a request that any daemon answers the same twice (AD10). The cut that wires `pero logs` needs 173.
- **162-dashboard-wire-ui, 153-mcp and the task that wires it, 232-ops-install.** AD3 says where your variant stands: behind `prune` in the order `install`, `ui`, `mcp`, in front of the hidden wrapper. AD4 says that `reads_config` needs its arm, and AD5 that a `Client` comes from the one function of CM7. For `pero mcp`: standard output belongs to the protocol, and the binary writes there nothing of its own; the error line goes to standard error (EL2).
- **Every wiring task.** All of them edit `Commands`, `reads_config`, `command` and the list of unit case 37. Two of them are not in development at the same time, or the later one takes main in before its code review (AD3).
- **300-assembly.** The list of section 8 and the two things behind it. You turn `reads_config` to `true` for the client commands in one place each, replace `settings::client` at the one place that names it (CM7), and change unit case 33. If you decide that a closed pipe ends quietly, case 26 of this task and case 33 of 233 change through your specification review; a help into such a pipe ends with 0 and no line already (EL5). Case 21 compares with what your daemon answers and needs no change: for `status` it will take the side of RD2. Case 27 needs none either.
- **The acceptance test author.** In case 14 the thread reads the whole request before it closes. `piped.rs` drops the command after the start (PH1), and its module comment says how the rule of `lib.rs` is kept (section 5.4).
- **The developer.** The list of unit case 37 stands one name to a line (AD9).
- **The main session.** Before the merge, beside the freeze check: the frozen targets of section 3 pass unchanged (case 44), and the search of 027 finds nothing in the new target (case 42).

## 12. Assumptions

The concept says that the CLI is a thin client of the API and names no command line, no help and no exit code for these commands. Each entry is also in `docs/open-questions.md`, in the section `## 166-cli-wire`.

- A1. The order of the commands in the help is the rule of AD3. Since design 2 it names the order of the commands that are still to come behind `prune`: `install`, `ui`, `mcp`.
- A2. The help line of `pero run` is the one of D7.
- A3. Only the error line is escaped. An answer of `clap` shows an argument of the caller as the caller gave it, and the records of the log are left to 300.
- A4. A pipe that nobody reads is a failure with its line and the code 1, until 300 decides otherwise.
- A5. `--config` with the four is a wrong usage until 300, and only unit cases hold it.
- A6. The harness addition is part of this task and no task of its own.
- A7. The case against a real daemon compares with the answer of that daemon.
- A8. Every `Client` of the binary is built in one place.

## 13. Not verified

- Nothing of this design ran on Linux. The prototype and the frozen targets ran on macOS 27.3 (arm64) with the pinned toolchain. The first run on Linux is the check on GitHub of the published task. What could differ there is the text of a cause that the system gives, such as `Broken pipe (os error 32)` or `No such file or directory (os error 2)`; no case compares such a text, only the start of its line.
- Of the unit cases only 36 and 37 were written and run, as one test of the prototype; 31 to 35 were not. The prototype held the product change and a check for every kind of acceptance case.
- The prototype of the harness file is a draft in a scratch folder, and the acceptance test author writes the file from PH1 to PH6.
- The seeded faults of the cases 47 to 50 were not seeded.
- Case 14 in its form of design 2 ran as a probe, 6 000 rounds on macOS, and in every round the thread read the whole request and the line had the same cause. How the two events fall on a runner of GitHub was not seen; the new form does not depend on it, because the thread closes only after the request has arrived.
- A window that no test can close, known and not changed (design review 1, P3-8): on macOS the standard library makes a pipe and sets close-on-exec on its ends afterwards. A child that another thread of the same test program starts between those calls inherits the reading end, and while that child lives the pipe of `run_closed_stdout` has a reader. It was not seen to happen, and `PruneCall::closed_stdout` of 233 has had the same window since it was frozen. If it ever shows as a flaky test, the cure is a harness task: one lock around the making of a pipe and the start of a child.
