# 233-ops-wire-prune: specification

Design pass 1, iteration 3, the last. It answers `design-review-2.md`; `notes.md`, “Answers to design review 2” and “Answers to design review 1”, lists each finding and what changed. Against iteration 2: the gate of `pero_exe()` is taken out, with the statements WG6 and WG7 and case 68, whose numbers are not used again; check `front` refuses an option that ends the list (F18); WT6 forbids a writer below `TMP` during a call, and section 6 says what it does not hold (F19, F20); section 11 has the proposed task of the harness and more notes for other tasks. Everything else is as design review 2 read it. Against iteration 1: the wiring of sections 5 and 7 is the same but for D7, the walk of `parse` and the check of the command, section 6 is new in most of its parts, and new are WR5, WH9, WG1 to WG5, WW6 and the decisions D17 to D19. Statements keep their numbers.

The board line: crate `pero` (the assembly: the one binary). The command `pero prune` in the `pero` binary, as section 5.10 of `tasks/230-ops-prune/spec.md` says: that section is the whole wiring; `--config` is a global option; with `--step` no configuration is loaded; the report goes to standard output, an error to standard error; the exit codes are those of its section 5.9. `pero-ops`, merged with 230, owns `PruneArgs`, `PruneContext` and the function `prune`; only the crate `pero` defines the top-level command and parses the arguments.

References: “the concept” is `docs/concept.md`; “230” is `tasks/230-ops-prune/spec.md` with its statements (OR, OV, OG, OE, OT) and decisions (D); “130” is `tasks/130-config-main/spec.md`; “020” is `tasks/020-skeleton/spec.md` with its statements M1 to M8, H1 to H15 and D3.

## 1. Scope

In scope:

- The command `prune` in the top-level command of the binary, and the call of section 5.10 of 230.
- The option `--config <FILE>` as a global option of the binary, and the rules that say where it may stand.
- A usage in every wrong usage that the new option can cause (M3 of 020).
- The module `prune` of the binary: three pure functions that the unit tests reach, and the one function that reads the variables of the process and calls the cleanup, which is not compiled into a test build.
- The helper `PruneSandbox` of the acceptance crate, which is the one way a test starts `pero prune`; the refusal of the harness to start the command in any other way; a test that reads the source of the crate `pero`; and a new acceptance target. The acceptance test author writes all of it.

Out of scope:

- Everything inside `pero-ops`: the checks of the data root (OR1 to OR11, D18, D19, D26), the rules, the report, the trim of the log of the daemon. They are the product’s own barrier and stay as they are. This task changes no line of `pero-ops`, `pero-config`, `pero-state`, `pero-platform` or `pero-contracts`.
- The configuration for the commands `daemon` and `run`, the stub settings of `crates/pero/src/settings.rs`, the log level: task 300.
- The built-in cleanup workflow (231), `pero install` (232), the marker of a data root (118, 235).
- A dry run, a rule by count, a record of a cleanup by hand: 230 decided against them (its A1 and A9).
- A cleanup as a second real user, as the user root, beside a real daemon, under launchd, or as two processes at once: 301 (230, section 12).

## 2. What exists

- `crates/pero/src/main.rs` has the top-level command `Cli { command }` with `Commands::{Daemon, Run(RunArgs), Wrapper(WrapperArgs)}`, the function `parse`, which adds the usage of the command to a value that `clap` refuses, the error `CommandError`, the function `chain`, `run`, which creates the clock with `pero_platform::clock_from_env()`, installs the logger and builds the one runtime, and `command`, which matches the command inside the runtime. A failure is written as one line, `pero: ` and the chain of the error, to standard error, with the exit code 1. The binary has no option `--config`, and does not depend on `pero-config` or `pero-ops`. Its unit tests are the child module `tests` of `main.rs`; they call `parse` today and could call `run` and `command`.
- `pero_ops` gives `PruneArgs { step: bool }`, `PruneSettings::from_config(&Config)`, `PruneSettings::from_step(vars)`, `PruneContext`, `DaemonLogLimits::default()` and `async fn prune(&PruneSettings, &PruneContext, &mut dyn std::io::Write) -> Result<PruneReport, CleanupError>`. Its module `prune` is private, so the path `pero_ops::prune` names the function alone.
- `pero_config` gives `Environment::new(vars)`, which keeps `PERO_CONFIG`, `HOME` and every `PERO_DAEMON_` variable, each only when its value is not empty, the last pair of a name counting; and `Config::load(option: Option<&Path>, env: &Environment) -> Result<Config, ConfigError>`: the file is the one of `option`, otherwise the one that `PERO_CONFIG` names, otherwise none; a root that is not set is `.pero/<name>` in the folder that `HOME` names, and without a usable `HOME` the load fails with `NoHome`. The user database is never asked for a home folder.
- The acceptance harness has `Sandbox`, which builds a command of `pero` with a cleared environment and its three roots, `TestClock`, `wait_for` with its watchdog of 60 seconds, `tree`, and the private `HeldChild`, whose function `spawn` in `tests/acceptance/src/child.rs` is the one place where the harness starts a command that a test gave it: `Sandbox::run` and `Daemon::start` call it, and nothing else does. `pero_exe()` in `tests/acceptance/src/exe.rs` is the one function that gives the path of the built binary: `Sandbox::command` and the launcher of the wrapper take it from there, and it is exported, so a test can take it too. No acceptance test passes `--config` or starts `pero prune` today, and no file of `tests/acceptance` that holds the word `prune` names `Sandbox` or `pero_exe` (`notes.md` has the searches).

## 3. Decisions

- D1. The command is the variant `Prune(pero_ops::PruneArgs)` of the top-level command, and its arm makes the call of section 5.10 of 230 and nothing more (`CLAUDE.md`, “Commands”; 230, section 5.10).
- D2. `--config <FILE>` becomes a global option of the binary in this task: it may stand in front of the command or behind it (230, section 12, “Notes for 300 and 233”; 130, note for 300).
- D3. The option is accepted only where a configuration file is read. Today that is `prune` without `--step`. With `daemon`, `run` and `wrapper` it is a wrong usage until 300 gives the first two the configuration. A named file that is silently ignored would start a daemon on other roots than the caller named. Which commands read a configuration file is said by one function with a `match` that has no wildcard, so a command that a later task adds has to say it too. **Assumption A1.**
- D4. `--config` together with `--step` is a wrong usage: a step takes its settings from its variables, and an option that is ignored contradicts the call. With `--step` nothing of the configuration is read: no file, not `PERO_CONFIG`, no `PERO_DAEMON_` variable (230, D4 and section 5.10). The variables are simply not looked at; only the option is refused, because only the option is written into the call. **Assumption A2.**
- D5. `--config` is given at most once in a command line, also when one stands in front of the command and one behind it. `clap` refuses two in one place and accepts one in each place, taking the one behind the command; a call that names two files for a command that removes is refused here instead. **Assumption A3.**
- D6. Every wrong usage shows a usage, as M3 of 020 asks. `clap` leaves it out when an option has no value, which no command could cause before this task; `parse` adds it there as it does for a refused value, and finds the command of the arguments also when the option stands in front of it. **Assumption A4.**
- D7. The variables of the process are read once for this command, with `std::env::vars_os()`, in the one function of the binary that also calls the cleanup, and they reach everything else as one list of pairs: the settings and the home folder come from the same list, by the same rule for a name that stands twice (M8 of 020; `CLAUDE.md`, “Output and log”). `std::env::vars()` is never used: it panics on a variable that is not UTF-8.
- D8. Without `--step` the settings are those of the whole `Config::load`, so every rule of 130 holds for a cleanup as for the daemon: an unknown key, an unknown `PERO_DAEMON_` variable and roots that overlap refuse the command. The spaces are not loaded: a cleanup has no rule of a space (230, A9).
- D9. The context is the one of section 5.10 of 230, field by field. The time is read from the clock of the binary once (`CLAUDE.md`, “Clock”).
- D10. The report goes to the standard output of the process through its lock, with no buffer of the binary in front of it: the cleanup stops at the first line it cannot write, and that line is written before anything is trimmed or removed (230, OG3 and OE3). A failure is one line on standard error, as for every command (M5 of 020), with one difference that 230 gives: the lines of the report that were written before the failure stay on standard output.
- D11. Exit codes: 0, 1 and 2, as section 5.9 of 230.
- D12. The command writes no log record. The logger is installed as for every command (M7 of 020) and stays silent; the setting `log_level` is not applied; the warning about the test clock is the daemon’s alone (D3 of 020). **Assumption A5.**
- D13. The command is a short process: it starts nothing of the daemon (the lightness rule of `CLAUDE.md`). It installs no signal handler and needs no shutdown future (230, D25).
- D14. Every test that starts `pero prune` goes through one helper of the acceptance crate, `PruneSandbox`. The helper decides by what the paths of a call are and not by how its texts read: nothing below its folder is a link, every text of a call is a plain word or a path of the folder, and a call that fails a check is never started. Every refusal of the helper has a test that fails when the refusal is taken away. Section 6 is binding for this task and for 231, 300 and 301 (230, OT8, OT1 and OT4).
- D15. No test starts the command with a root left to its built-in default, not even with the `HOME` of the sandbox, and the helper refuses such a call: a call names the data root of its mode inside the sandbox. The default is covered by a unit test of the function that only loads the settings. The case “no `HOME`” of the board line names the data root inside the sandbox, so that a product that found a home folder by another way would still clean there. **Assumption A6.**
- D16. The runs of a test are made through `pero_state::FileStore`, so that a test holds what the daemon writes and does not spell out the layout again; by hand only what the store cannot make (230, conventions of its test cases).
- D17. The cleanup is not compiled into a test build of the crate `pero`. The unit tests of the crate are a child module of `main.rs`; a test that called `run` or `command` with the command `prune` would be the bare command in the account of whoever runs `cargo test -p pero` or `scripts/check.sh`. So the one function that reads the variables of the process and calls `pero_ops::prune` carries `#[cfg(not(test))]`, and a test build has in its place a function that refuses. That is a mechanism and no reading rule: no unit test of the crate, of this task or of a later one, can reach the cleanup through the code of the binary (230, OT8 and D27). **Assumption A9.**
- D18. The acceptance harness refuses to start `pero prune` at the one place where it starts a command, and the helper has a door of its own there that no other module can open. This changes `tests/acceptance/src/child.rs`, a file of the frozen harness of 020, by about twenty lines; no test that is frozen today changes its result (WG4). The refusal holds every start through the harness and no other: a `Command` that a test builds on the binary and starts itself does not go through the harness, and no code holds it (WT1). **Assumption A10.**
- D19. One acceptance test of this task reads the source of the crate `pero` and fails when the cleanup gets a second caller there or loses its gate. It is frozen with this task and runs in every check, so it holds 231, 300, 301 and 162 as it holds this task; a search that a session runs once holds nothing after it. It is a search for texts, and “What this section does not hold” says what it does not see. **Assumption A11.**

## 4. The crate

The task owns the crate `pero`. The new code is about 70 lines in `src/main.rs`, a module `src/prune.rs` of about 70 lines, and unit tests. Section 9 lists the files.

## 5. Interface

### 5.1 The command line

```text
pero [--config <FILE>] prune [--config <FILE>] [--step]
```

- `--config <FILE>`, also written `--config=<FILE>`: the main configuration file. At most once in the command line.
- `--step`: the flag of `pero_ops::PruneArgs`. Not together with `--config`.

`pero --help` lists the command `prune` and the option `--config <FILE>`. `pero prune --help` and `pero help prune` show the usage `Usage: pero prune [OPTIONS]` and the two options.

### 5.2 The top-level command

In `crates/pero/src/main.rs`, private to the crate:

```rust
/// The top-level command.
#[derive(Debug, Parser)]
#[command(name = "pero", version, about, arg_required_else_help = true)]
struct Cli {
    /// The main configuration file. Without it the environment variable PERO_CONFIG names
    /// the file, and without both no file is read.
    #[arg(long, global = true, value_name = "FILE")]
    config: Option<PathBuf>,
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Runs the daemon: it serves the API on the Unix socket and runs the workflows.
    Daemon,
    /// Starts a run of a workflow and prints its run id.
    Run(RunArgs),
    /// Removes what the retention rules no longer keep.
    Prune(pero_ops::PruneArgs),
    /// Runs the command of one step. The daemon starts it; it is not for a person.
    #[command(hide = true)]
    Wrapper(WrapperArgs),
}
```

No help text of the binary contains the text `wrapper` (M1 of 020).

### 5.3 Reading the arguments

```rust
/// Parses the arguments of the process, the name of the program first.
fn parse(args: &[OsString]) -> Result<Cli, clap::Error>

/// How many times the arguments give the option `--config`.
fn config_count(args: &[OsString]) -> usize

/// Whether the command reads the main configuration file, so that `--config` may be given
/// with it.
fn reads_config(command: &Commands) -> bool
```

`args` are the arguments of the process, the name of the program first. `parse` works in this order:

1. `Cli::try_parse_from(args)`. An answer of `clap` is returned as it is, with one change: when its exit code is 2 and its text has no line that begins with `Usage: `, it gets the usage of the *command of the arguments*. That command is found by a walk that starts at `pero` and goes over the arguments behind the name of the program: an argument that is exactly `--config` is passed over together with the argument behind it; an argument that begins with `--config=` is passed over; an argument that is the name of a command of the command reached so far leads one level down; the first other argument ends the walk. The help that `clap` writes for `pero` without a command holds a usage and is left as it is.
2. `config_count(args)`: among the arguments behind the name of the program and in front of the first argument that is exactly `--`, the number of those that are exactly `--config` or begin with `--config=`, compared as bytes. A count above 1 is the wrong usage `TWICE`. The count is exact for every command line that `clap` accepted: the option has no short form and no abbreviation, and `clap` takes no argument that begins with `-` as the value of an option, so every such argument is the option itself.
3. `--config` given and `reads_config` of the command is false: the wrong usage `COMMAND`.
4. `--config` given and the command is `prune` with `--step`: the wrong usage `STEP`.

`reads_config` is one `match` on `Commands` that names every variant and has no wildcard arm, so a command that a later task adds does not compile until that task says whether it reads a configuration file. Today `Prune(_)` gives `true`, and `Daemon`, `Run(_)` and `Wrapper(_)` give `false`. A comment at the arm of `Daemon` and `Run` says that task 300 gives them the configuration and turns them to `true`.

The three wrong usages of the binary are made with `clap::Command::error(clap::error::ErrorKind::ArgumentConflict, <message>)` on the built command that the arguments name (`prune`, `daemon`, `run` or `wrapper`), so they have the form, the stream and the exit code of an answer of `clap`: the line `error: <message>`, an empty line, the usage of that command, an empty line, and the hint of `clap`. The messages:

| Name | Message |
| --- | --- |
| `TWICE` | `the argument '--config <FILE>' cannot be used multiple times` |
| `COMMAND` | `the argument '--config <FILE>' cannot be used with the command '<name>': the command reads no configuration file` |
| `STEP` | `the argument '--config <FILE>' cannot be used with '--step': a step takes its settings from its variables` |

`TWICE` is word for word what `clap` says of two in one place. `<name>` is the name of the command, today `daemon`, `run` or `wrapper`. The usages: `Usage: pero prune [OPTIONS]`, `Usage: pero daemon [OPTIONS]`, `Usage: pero run [OPTIONS] <SPACE> <WORKFLOW>`, and for `wrapper` what `render_usage` gives, which begins with `Usage: pero wrapper`.

`main` is as today: an answer of `parse` is written and ends the process through `clap::Error::exit`, before the clock is created.

### 5.4 The module `prune` of the binary

A new private module, `crates/pero/src/prune.rs`. Its first three functions read no environment variable, no clock and no argument; they are given values.

```rust
/// The settings of a cleanup: those of the step variables with `step`, those of the
/// configuration otherwise. `vars` are the variables of the process.
pub(crate) fn settings(
    step: bool,
    config: Option<&Path>,
    vars: &[(OsString, OsString)],
) -> Result<pero_ops::PruneSettings, CommandError>

/// The home folder that these variables name: the value of the last pair named `HOME`,
/// when it is valid UTF-8 and not empty.
pub(crate) fn home(vars: &[(OsString, OsString)]) -> Option<String>

/// What the binary knows and the cleanup must not read itself.
pub(crate) fn context(now: Timestamp, home: Option<String>) -> pero_ops::PruneContext

/// Runs the command: the variables of the process, the settings, the context, the cleanup.
/// It is not compiled into a test build: it is the one function that reads the variables
/// of the process and calls the cleanup, and a unit test must not be able to reach it.
#[cfg(not(test))]
pub(crate) async fn run(
    args: pero_ops::PruneArgs,
    config: Option<&Path>,
    now: Timestamp,
) -> Result<(), CommandError>

/// What stands in the place of `run` in a test build. It reads nothing and refuses.
#[cfg(test)]
pub(crate) async fn run(
    _args: pero_ops::PruneArgs,
    _config: Option<&Path>,
    _now: Timestamp,
) -> Result<(), CommandError>
```

### 5.5 The call

The function `run` of a build that is not a test build, whole:

```rust
let vars: Vec<(OsString, OsString)> = std::env::vars_os().collect();
let settings = settings(args.step, config, &vars)?;
let context = context(now, home(&vars));
let mut out = std::io::stdout().lock();
pero_ops::prune(&settings, &context, &mut out).await?;
Ok(())
```

The report that `prune` returns is dropped: it is on standard output already. The function `run` of a test build is `Err(CommandError::TestBuild)` and nothing else.

`command` of `main.rs` takes the option as a second argument, `async fn command(command: Commands, config: Option<PathBuf>, clock: SharedClock) -> Result<(), CommandError>`, and `run` of `main.rs` passes `cli.config`. The arm, inside the one runtime:

```rust
Commands::Prune(args) => prune::run(args, config.as_deref(), clock.now()).await?,
```

### 5.6 Errors

`CommandError` gains three variants, each transparent, so the line on standard error is `pero: ` and the chain of the library’s own error, and one variant that exists only in a test build:

```rust
#[error(transparent)]
Config(#[from] pero_config::ConfigError),
#[error(transparent)]
StepVars(#[from] pero_ops::StepVarsError),
#[error(transparent)]
Cleanup(#[from] pero_ops::CleanupError),
#[cfg(test)]
#[error("pero prune does not run in a test build of the binary")]
TestBuild,
```

`CommandError::from(error)` exists for each of the three library errors, and the unit tests use it. The three measure 120, 48 and 96 bytes, and an enum of the three alone 120, which is below the 128 bytes at which the linter refuses a `Result` (`clippy::result_large_err`). Should the whole `CommandError` reach that size all the same, the developer puts the largest error behind a `Box` and writes its `From` by hand, so that `CommandError::from(error)` and every text stay as they are; nothing else of this section changes.

The texts are those of 130 (`ConfigError`) and of 230, section 5.7 (`StepVarsError`, `CleanupError` with `RootError`, `SettingsError`, `StopError`). This task defines no text of an error but the three messages of section 5.3 and the text of `TestBuild`, which no process of the binary can write.

### 5.7 Exit codes

| Code | When |
| --- | --- |
| 0 | `pero_ops::prune` returned `Ok`; also the help and the version |
| 1 | `pero_ops::prune` returned an error; the settings could not be taken (`ConfigError`, `StepVarsError`); the clock could not be created; the runtime could not be built |
| 2 | Wrong usage: an answer of `clap`, or one of `TWICE`, `COMMAND`, `STEP` |

## 6. Removal safety

A bare `pero prune` acts on the real data root of the account that runs it, `.pero/data` in its home folder by the built-in default: it sweeps there, removes runs and logs by the rules that are set, and on macOS trims `daemon.log` there (230, D27 and OT8). Everything in this section is binding for this task, and the rules for tests and people bind 231, 300 and 301 as well.

The section holds by construction and not by the care of a test author, in three places: the cleanup is not compiled into the unit tests of the binary (WR5); the helper looks at what the paths of a call are (WH5); and the harness starts the command for nobody but the helper (WG1 to WG3). What construction cannot hold is said in WT1 and in “What this section does not hold”, with what holds it instead.

### The code

- WR1. For this command the crate `pero` removes nothing, creates nothing and writes no file. It calls `pero_ops::prune` once, and what is removed is decided there, behind the checks OR1 to OR11.
- WR2. The data root of the call is the one of `prune::settings` and nothing else. The binary has no default of its own and no fallback: a configuration that cannot be loaded, or a step variable that is missing, ends the command with the exit code 1 before `pero_ops::prune` is called. It never falls from `--step` to the configuration or from the configuration to the step variables.
- WR3. The user of the context is `pero_platform::current_uid()` and the home folder is what `HOME` of the process names; neither comes from an argument (230, D19).
- WR4. A wrong usage ends the process before the clock is created, so before any variable is read or any file is opened.
- WR5. The cleanup is not compiled into a test build of the crate. `prune::run` is the only function of the crate that calls `pero_ops::prune` and the only one that reads the variables of the process for this command, and it carries `#[cfg(not(test))]`. In a test build the function of the same name and signature returns `Err(CommandError::TestBuild)` at once, whatever it is given, and reads no variable, no file and no clock. So a unit test of the crate that calls `run`, `command` or `prune::run` with the command `prune` reaches no cleanup, whatever the environment of `cargo test` holds, in this task and in every later one. The two functions have one name, so the attribute cannot be taken off the real one alone: a test build would not compile. The crate has no unit test of the real function; the acceptance tests are its tests.

### The helper of the acceptance crate

The acceptance test author writes it in a new file, `tests/acceptance/src/prune.rs`, exported from `tests/acceptance/src/lib.rs` by the two lines `mod prune;` and `pub use prune::{PruneCall, PruneSandbox, Pruned};`. It uses `std`, `tempfile`, `pero-platform` and the harness, and no dependency that the library of the acceptance crate does not have. Its module documentation states the rules WT1 to WT3.

```rust
/// A temporary folder in which `pero prune` may run, and the one way a test starts it.
pub struct PruneSandbox { /* private */ }

impl PruneSandbox {
    pub fn new() -> PruneSandbox;
    /// `TMP`: the canonical path of the temporary folder.
    pub fn root(&self) -> &Path;
    /// `TMP/spaces`: an empty folder.
    pub fn spaces_root(&self) -> &Path;
    /// `TMP/apps`: an empty folder.
    pub fn apps_root(&self) -> &Path;
    /// `TMP/data`: nothing is there until a test makes it.
    pub fn data_root(&self) -> &Path;
    /// `TMP/home`: a folder that holds the file `keep` with the bytes `keep\n`.
    pub fn home(&self) -> &Path;
    /// The test clock file `TMP/clock`, at `pero_acceptance::t0()`.
    pub fn clock(&self) -> &TestClock;
    /// `TMP/<relative>`. Panics unless that is a path of the sandbox.
    pub fn below(&self, relative: &str) -> PathBuf;
    /// Creates the configuration file `TMP/<name>`, whose three roots lie in `TMP`, and
    /// returns its path. A call may name no other configuration file.
    pub fn write_config(&self, name: &str, data_root: &Path, lines: &str) -> PathBuf;
    /// A call of `pero prune`, not started.
    pub fn call(&self) -> PruneCall<'_>;
    /// How many processes this sandbox has started.
    pub fn started(&self) -> u32;
}

/// One call: `pero <front…> prune <behind…>`.
#[must_use]
pub struct PruneCall<'a> { /* private */ }

impl PruneCall<'_> {
    /// Adds arguments in front of the word `prune`: the option `--config` and the help.
    pub fn front(self, args: &[&str]) -> Self;
    /// Adds arguments behind the word `prune`.
    pub fn behind(self, args: &[&str]) -> Self;
    /// Sets a variable of the process. A later value of a name replaces an earlier one.
    pub fn env(self, name: &str, value: impl AsRef<OsStr>) -> Self;
    /// Leaves `HOME` out of the environment.
    pub fn without_home(self) -> Self;
    /// Names another test clock file than `TMP/clock`.
    pub fn clock_file(self, path: &Path) -> Self;
    /// Gives the process a standard output that refuses every write.
    pub fn closed_stdout(self) -> Self;
    /// Checks the call, starts the process, waits for its end.
    pub fn run(self) -> Pruned;
}

/// What a call left behind. The output is reached only through a look at the folder.
#[must_use]
pub struct Pruned { /* private */ }

impl Pruned {
    /// Asserts that nothing below `TMP` changed, and gives the output.
    pub fn unchanged(self) -> Output;
    /// Asserts that exactly the entries `gone`, each with everything below it, are gone,
    /// that every path of `rewritten` is a file before and after, and that everything
    /// else below `TMP` is as before. Gives the output.
    pub fn changed(self, gone: &[&Path], rewritten: &[&Path]) -> Output;
}
```

`Output` is `pero_acceptance::Output`. A failure of the helper is a panic that names what failed.

Two words for the texts of a call, each compared as bytes:

- A *plain word* is a text without the byte `/` that is not `.` and not `..`. The empty text is a plain word.
- A *path of the sandbox* is the text of `TMP`, followed one or more times by `/` and a part, where a part is not empty, is not `.` and not `..`, and holds no `/`. `TMP` itself is none, and neither is `TMP/`, `TMP/a/`, `TMP//a`, `TMP/./a` or `TMP/a/../b`.

The statements:

- WH1. `new` panics before it makes anything, with a message that begins with `the sandbox of pero prune does not run as the user root`, when the effective user is 0. The user is asked for in one place, `pero_platform::current_uid()`, and handed to a private function that does the rest, so that a unit test of the library can hand it the user 0. Otherwise `new` makes one temporary folder with `tempfile::tempdir()`, and `TMP` is its canonical path. In it `new` makes the empty folders `TMP/spaces`, `TMP/apps` and `TMP/output`, the folder `TMP/home` with the file `keep`, and the test clock file `TMP/clock` with `TestClock::create` at `t0()`. Nothing is at `TMP/data`. `new` panics when `TMP` is not UTF-8 or holds `"`, `\` or a control character. Dropping the sandbox removes the folder. The helper holds no `Sandbox` of the harness, and it makes nothing outside `TMP`.
- WH2. `write_config(name, data_root, lines)` creates the file `TMP/<name>` with exactly these bytes and nothing else: the line `spaces_root = "<TMP>/spaces"`, the line `apps_root = "<TMP>/apps"`, the line `data_root = "<data_root>"`, then `lines` as given. It creates the file as a new one (`OpenOptions::create_new`), so it never writes through a link and never over an entry: it panics when anything is at the name, a link that leads nowhere included, and a name is written once in the life of a sandbox. It panics, and creates nothing, when `name` is not one or more of the characters `A` to `Z`, `a` to `z`, `0` to `9`, `.`, `_` and `-`, the first of them a letter or a digit; when `data_root` is not a path of the sandbox, or holds `"`, `\` or a control character; or when `lines` holds a `/` or a `\`. So the three roots are the only paths of such a file: no line of `lines` can name a path, with an escape neither. The sandbox remembers the path and the bytes of every file it created this way. `below(relative)` panics unless `TMP/<relative>` is a path of the sandbox and `relative` holds no `"`, `\` or control character.
- WH3. `run` starts `pero_exe()` with the arguments `<front…>`, the word `prune`, `<behind…>`, through the door of WG3. This file is the one place of the acceptance crate that hands the word `prune` to a process. The rule of the library, “start `pero` only through `Sandbox`”, speaks to the tests that use the library: `PruneSandbox` is the sandbox of this one command and a part of the library, and the tests of this task start `pero` only through it.
- WH4. The environment of the process is given to the command by one private function of the helper, which `run` uses for the process and which a unit test of the library uses for another program (case 70). The function clears the environment (`Command::env_clear`), and then sets exactly: `HOME` with `TMP/home`, unless `without_home` was called; `PERO_TEST_CLOCK` with `TMP/clock`, or the path of `clock_file`; and the pairs of `env`, each name once with the last value given, a pair named `HOME` in the place of the value of the helper. `without_home` sets nothing: the helper never takes a variable away from a command (`env_remove`), it only does not set one after the clear. Nothing of the environment of the test reaches the process. The same function sets the working directory to `TMP` and the standard input to `/dev/null`.
- WH5. Before it starts anything, `run` makes the seven checks below, in this order, in one private function. The first check that fails refuses the call with a panic whose message is `the sandbox of pero prune refuses this call: `, the word of the check, `: `, and what was found. No process is started for a refused call, `pero_exe()` is not asked for, and `started()` does not change. The checks, each with its word:
  1. `link`. Every entry below `TMP`, at every depth, is a folder, or a regular file with exactly one name (a link count of 1). The helper walks `TMP` with `symlink_metadata` and follows nothing. A symbolic link, wherever it leads and also when it leads nowhere or stays inside `TMP`, a socket, a pipe, a device, a file with a second name, and an entry that cannot be looked at are refused.
  2. `front`. The arguments in front of the word `prune` are only these: an argument that is exactly `--config`, the one argument directly behind it, which is its value; an argument that begins with `--config=`; `--help`; `help`. An argument that is exactly `--config` and ends the list is refused: its value would be the word `prune`, and the command would be the first argument behind the word. So the helper starts no other command than `prune` and its help.
  3. `text`. Every argument and every value of a variable of the environment of WH4 is a plain word or a path of the sandbox; of an argument that begins with `--config=`, the text behind the `=` is. The path of `clock_file` is a path of the sandbox.
  4. `name`. The name of every pair of `env` is one or more of the characters `A` to `Z`, `0` to `9` and `_`, does not begin with a digit, and is not `PERO_TEST_CLOCK`.
  5. `home`. The value of `HOME` in the environment of WH4 is a path of the sandbox. `HOME` is absent only through `without_home`, and a call that has both `without_home` and a pair named `HOME` is refused.
  6. `root`. The call names the data root of its mode inside the sandbox. A call *names a data root of the configuration* when the variable `PERO_DAEMON_DATA_ROOT` is in its environment with a path of the sandbox, or when a configuration file that the call names (check 7) exists. A call whose arguments behind the word hold no argument that is exactly `--step` must name a data root of the configuration. A call with `--step` must have the variable `PERO_VAR_PRUNE_DATA_ROOT` with a path of the sandbox; if `HOME` is in its environment, it may name a data root of the configuration in its place, which is how a case shows that the step did not fall back to it.
  7. `config`. Every configuration file that the call names is a regular file that `write_config` of this sandbox created and that still holds the bytes it wrote, or nothing is at its path. A call names a file with the argument behind an argument that is exactly `--config`, with what follows `--config=` in an argument, and with the value of `PERO_CONFIG`; an empty text names nothing, and a plain word is read below `TMP`, where the process reads it.
- WH6. `run` takes `pero_acceptance::tree(TMP)` without `output` and what lies below it, starts the process, waits for its end with `wait_for` and its watchdog, as `Sandbox::run` does and with the same care for a child that is still held when the watchdog ends the wait (H11 and H15 of 020), and takes the tree again. It sets no timeout and sleeps nowhere else. Standard output and standard error go to files below `TMP/output`; with `closed_stdout` standard output is the writing end of a pipe whose reading end was closed before the start, and `Output::stdout` is empty.
- WH7. `run` writes to the standard error of the test what it started and what came back: the arguments, the variables, the exit code, the standard output and the standard error. A person reads them with `--nocapture`.
- WH8. `unchanged` and `changed` panic, with the differences and the output, when the two trees do not differ exactly as they say. A path of `gone` or `rewritten` that is not a path of the sandbox, or that is no entry of the tree taken before the call, is a panic. No entry lies behind a link (check `link`), so the tree holds everything below `TMP`.
- WH9. A `Pruned` that is dropped before `unchanged` or `changed` was called panics with a message that begins with `the result of a call of pero prune was dropped`, unless its thread is panicking already. So `let _ = call.run();` fails its test, and `#[must_use]` on `Pruned` and `PruneCall` makes the check of the workspace refuse the plain form of it.

Why the seven checks hold a process inside `TMP`, for every process the helper starts. The checks are a look at one moment, before the start, and the argument holds for a folder that nobody changes between that look and the end of the process; WT6 forbids such a change, and no code holds it:

- `TMP` is a canonical path and no entry below it is a link (check `link`), so a path of the sandbox leads to itself: whatever the process reaches through such a path lies in `TMP`. A regular file with a second name could be a file outside `TMP` under a name inside; it is refused as well.
- Every text of the call is a plain word or a path of the sandbox (check `text`), the names of the variables are those the case wrote and nothing else (check `name`), and the process reads a plain word that it takes for a path below its working directory, `TMP` (WH4). So no argument and no variable names a path outside `TMP`, and the helper and the process read every name of a file at the same place.
- The environment is cleared, so no `HOME`, `PERO_CONFIG` or `PERO_DAEMON_` variable of the account reaches the process (WH4).
- `HOME` is a folder of `TMP` (check `home`), so the built-in defaults, were they used, lie in `TMP/home/.pero`; and no call is left to them, because it names the data root of its mode inside `TMP` (check `root`). Without `HOME` no default can be built, and the root of the mode is named.
- A configuration file that a call names is one the helper created: its three roots lie in `TMP`, its other lines name no path, and nobody changed it afterwards (WH2; check `config`).
- The product’s own checks, OR1 to OR11, stand behind all of it.

### The harness

- WG1. `HeldChild::spawn` refuses a command of `pero prune` before it starts anything, with a panic whose message begins with `the harness starts pero prune only through PruneSandbox: ` and goes on with the command. `Sandbox::run`, `Sandbox::pero` and `Daemon::start`, which `Sandbox::spawn_daemon_with`, `spawn_daemon` and `start_daemon` use, all start their command there, so none of them starts the cleanup, whatever the command was built from.
- WG2. `pub(crate) fn is_cleanup(command: &std::process::Command) -> bool` in `src/prune.rs` says what a command of `pero prune` is: the file name of its program is `pero`, and the first of its arguments that does not begin with `-` and is not the argument directly behind an argument that is exactly `--config` is exactly `prune`. So `pero prune`, `pero prune --help`, `pero --config f prune`, `pero --config=f prune --step`, `pero --help prune` and `pero -x prune` are, and `pero run system prune`, `pero help prune`, `pero --config prune`, `pero daemon`, `pero` without arguments and `/bin/sh prune` are not. The rule is wider than the parser where that costs nothing: any program whose file name is `pero`, and any option in front.
- WG3. The helper starts its process through a second function of `child.rs`, `HeldChild::spawn_checked(command: &mut Command, checked: &crate::prune::Checked) -> HeldChild`, which starts the command without the refusal. `Checked` is a `pub(crate)` type of `src/prune.rs` with one private field, and the private function that makes the seven checks of WH5 is the only code that makes a value of it. No other module of the library can make one, so no other module can go through that door.
- WG4. The change of `tests/acceptance/src/child.rs` is exactly this: the body of `spawn` moves to a private function `start`; `spawn` begins with the refusal of WG1 and then calls `start`; `spawn_checked` calls `start`. Nothing else of that file changes, and it gains no test. No other existing file of the harness changes but `lib.rs`, by its two lines. No test that is frozen today changes its result: the refusal needs a program whose file name is `pero` and an argument that is exactly `prune`; a command of `pero` comes to a frozen test from `Sandbox::command`, and in one place from `pero_exe()` itself, in `skeleton/harness.rs` with the one argument `--version`; and no file of `tests/acceptance` on main that holds the word `prune` names `Sandbox` or `pero_exe`. The acceptance test author confirms it by running the whole acceptance crate before and after the change (case 53).
- WG5. An acceptance test of the new target reads every `.rs` file below `crates/pero` of the workspace and fails unless all of this holds: the text `pero_ops::prune(` stands exactly once in them, in `crates/pero/src/prune.rs`; that file holds exactly once the two lines `#[cfg(not(test))]` and, directly below it, a line that begins with `pub(crate) async fn run(`; the call stands between those lines and the first line after them that is exactly `}`; no file holds the text `use pero_ops`; and no file holds the text `CARGO_BIN_EXE`. The failure names the file and the rule.

### Every test

- WT1. A test starts `pero prune` only through `PruneSandbox`. What holds this, by the way a start could be tried:
  - through the harness (`Sandbox::pero`, `Sandbox::run`, `Sandbox::spawn_daemon_with`): refused by construction, whatever the command was built from (WG1);
  - through `PruneSandbox`: the seven checks (WH5);
  - by a unit test of the crate `pero`: the cleanup is not compiled in (WR5), and a second caller fails the test of WG5 in every check;
  - by a `Command` that `Sandbox::command` built and that the test starts itself: not refused. It is held inside that sandbox by what `Sandbox::command` sets, a cleared environment without `HOME` and the three roots of the sandbox as variables, which override every file; it stays forbidden by this rule and is found by reading;
  - by a `Command` that a test builds on a path of the binary and starts itself, whether the path comes from `pero_exe()`, from `Command::get_program` of a command that `Sandbox::command` built, from `std::env::current_exe()` or is written out: it inherits the environment of the test, and no code refuses it. It is forbidden by this rule and by the rule of the library, “start `pero` only through `Sandbox`”, and it is found by reading;
  - by the command of a step of a workflow that a daemon of a test runs: the daemon builds the environment of a step and hands on nothing of its own (`CLAUDE.md`, “Design rules”), so such a step has no `HOME` and only the variables that the workflow names, and its daemon is the daemon of a `Sandbox`. 231 is bound to that; no search looks for it, because the built-in workflow is such a step by design;
  - by a test of another crate that calls `pero_ops::prune` in its own process: `PruneSettings` has no default, so such a test names its data root itself, and 230 binds it with its OT1 to OT8. This task has no such test (WT6, WT7);
  - by a person at a shell: the rule of “What anybody may run”.
- WT2. Every case compares the whole standard output, the whole standard error and the exit code, and looks at `TMP` through `unchanged` or `changed`; a result that is not looked at fails the test (WH9). A process that ignored the sandbox and cleaned another folder fails the case three times: the first line of its report names another data root, the entries that the case expects to go are still in `TMP`, or the error it writes names another path.
- WT3. Every case that expects a refusal of the product or a wrong usage starts from a data root that the rules of the call would change, so that a process that cleaned anyway is seen in the tree.
- WT4. No test names a real path. A data root that the product refuses is a path of `TMP` at which nothing is, or at which a file is; a home folder is a folder of `TMP`. `/`, the real home folder and a folder of the repository are named by no case. The one text that is not below a temporary folder of its test is `/nonexistent-pero-233`, in the cases that expect the helper to refuse it (37 and 64), and nothing is at that path. A link is made only in the cases 58 and 64, which expect the helper to refuse it; a link that leads out of `TMP` leads into `OUT`, a second `tempfile::tempdir()` of the same test, and nowhere else (230, OT5). One sub-case of 58 makes a socket below `TMP`, to which nothing connects. A configuration file is created by `write_config` alone; the files that the cases 37, 58, 63 and 64 write by hand are there to be refused by the helper, and the roots they name lie in `TMP` or in `OUT`.
- WT5. No test starts the command with the three roots left to their defaults: the helper refuses the call (check `root`), and the cases without `HOME` name the data root inside `TMP` (D15).
- WT6. No acceptance test of this task calls `pero_ops::prune` in its own process, sets a variable of its own process, sends a signal, sleeps, reads a clock or changes a mode. The time of every process is the test clock file. One unit test of the library reads the names of the variables of its own process, to know that it has some (case 70). While a call of the helper runs, from `run` until it returns its `Pruned`, no thread and no process of the test creates, removes or replaces an entry below `TMP`: the checks of WH5 are a look at one moment.
- WT7. The unit tests of the crate `pero` never call `pero_ops::prune` and start no process. They call `prune::settings` only with values built in the test: paths below a `tempfile::TempDir` of the test, or texts at which nothing is looked. They read no variable of their process. The one unit test that calls `prune::run` and `command` with the command `prune` does it with `step: true`, so that a build that had lost its gate would stop at the step variable that is not set and clean nothing (case 74).
- WT8. A case that cannot run where it must run fails there and says why: every case as the user 0, because `new` refuses (WH1); the case of the size rule on a file system that does not report the blocks of a synced file; the case of a file with a second name when `TMP` and `OUT` are not on one file system; the case of the environment when the test process has no variable of its own.
- WT9. Nobody runs `rm`, and nothing is deleted by a script. A temporary folder is removed by the `TempDir` that made it. What a failed test leaves stays and is recorded in `notes.md`.

### What this section does not hold

Three ways to a folder outside `TMP` remain. Each takes code that is written against a rule of this section; none is a slip of a default, of a variable left over in the caller, of a missing file, of a half-built binary or of a failing test. Design review 2 reached the second and the third in its prototype (F19 and F20).

- A `Command` of a test’s own on a path of the binary, the fifth way of WT1. The harness cannot hold it in any form, because a test process can always name the binary. A guard that hands the path of `pero_exe()` only to the files of the harness, by the file of the caller, would hold its plainest form; it is no part of this task, and section 11 proposes it as a task of its own.
- A link that a second thread or a process of the test makes between the walk of check `link` and the end of the process. The helper cannot close this: the product follows a link at the data root by design (230, OR8). WT6 forbids the writer, and it is found by reading.
- A unit test of the crate `pero` that reaches the cleanup past `prune::run`. One that reads the variables of its own process and calls the function of `pero-ops` as a value (`let cleanup = pero_ops::prune;`) is not seen by the test of WG5, which looks for the text of a call; WT7 forbids it. An integration test of a library target of the crate would link the build in which `run` is the real function; the crate has no library target, and section 11 asks 300 to keep it so. The test of WG5 also fails only after the unit tests of the crate have run.

### What anybody may run

One thing is forbidden, for every session of this task and of 231, 300 and 301: a command line that hands the word `prune` as an argument to a `pero` binary. Not `pero prune`, not `cargo run -p pero -- prune`, not `target/debug/pero prune`, with whatever other arguments, and also not with `--help` or `--step`: a slip of one option makes it the bare command.

Every `cargo` command that starts no such process is free, each with a time limit, in the worktree of the task: `scripts/check.sh`, `cargo build`, `cargo test` with any package, target or name of a test, `cargo clippy`, `cargo fmt`, and the `git grep` and `git diff` commands of the test cases. They are safe for a reason and not by care: the unit tests of the binary cannot reach the cleanup through the code of the binary (WR5), and the acceptance tests reach it through the helper alone (WG1, WH5). That reason covers the tests of this task. A `cargo test` of a later task is safe only as far as the tests of that task keep WT1 and WT7; “What this section does not hold” names what no code refuses.

- To see what the command prints: `cargo test -p pero-acceptance --test ops_wire_prune case_07 -- --nocapture`; the helper writes every call and its output to the standard error of the test (WH7).
- To see the help of the real binary: `cargo test -p pero-acceptance --test ops_wire_prune case_01 -- --nocapture`.
- Who needs a call that no case makes adds a case.

None of these commands is run as the user root, in a container too: every case fails there (WT8).

## 7. Behaviour

Statements are numbered; `test-cases.md` names them. “Wrong usage” means: the exit code 2, nothing on standard output, and on standard error a text with a line that begins with `Usage: `.

### The command line

- WC1. `pero --help` exits with 0, writes nothing to standard error, and its standard output names the commands `daemon`, `run` and `prune`, holds `Removes what the retention rules no longer keep` and `--config <FILE>`, and does not contain the text `wrapper`. `pero prune --help` and `pero help prune` exit with 0, write nothing to standard error, and their standard output holds `Usage: pero prune [OPTIONS]`, `--step` and `--config <FILE>`. A help is an answer of `parse`: no clock is created and nothing is read.
- WC2. `parse` accepts `pero prune`, `pero prune --step`, and `--config <FILE>` or `--config=<FILE>` once, in front of the word `prune` or behind it. `Cli::config` is `Some` of the path in both places and `None` without the option; the command is `Commands::Prune` with the `step` of the arguments.
- WC3. These are wrong usages that `clap` finds: `prune` with an argument that is no option; an option that does not exist; `--step` with a value; `--step` twice; `--config` without a value; `--config` with an empty value; `--config` twice in front of the command or twice behind it; `--config <FILE>` without a command. Their texts are those of `clap`. The last of them lists the commands and names the hidden one among them; M1 of 020 speaks of the help, which still does not (`notes.md` hands the point to 300). **Assumption A8.**
- WC4. `--config` with a count above 1 (section 5.3) is the wrong usage `TWICE`, with the usage of the command. So `pero --config a prune --config b` and `pero --config=a prune --config=b` are refused, for every command.
- WC5. `--config` with a command for which `reads_config` is false, today `daemon`, `run` and `wrapper`, in front of the command or behind it, is the wrong usage `COMMAND` with the name and the usage of that command.
- WC6. `--config` with `prune --step`, in either place and either order, is the wrong usage `STEP` with the usage of `prune`.
- WC7. The order is that of section 5.3: an answer of `clap` first, then `TWICE`, then `COMMAND`, then `STEP`.
- WC8. Every wrong usage is found before the clock is created: with `PERO_TEST_CLOCK` naming a file that does not exist the exit code is still 2, and nothing below any data root is looked at or changed (WR4; M3 and M4 of 020).
- WC9. After `parse`, every answer with the exit code 2 has a line that begins with `Usage: `. For `pero prune --config` the added line is `Usage: pero prune [OPTIONS]`, and for `pero --config` it is `Usage: pero [OPTIONS] <COMMAND>`. The usage that `parse` adds to a refused space or workflow of `run` is now `Usage: pero run [OPTIONS] <SPACE> <WORKFLOW>`, with the option in front of the command as well: `pero --config a run Demo hello` and `pero --config=a run Demo hello` get that line and not the usage of `pero`. The global option shows as `[OPTIONS]`; that replaces the line of the example in section 7 of 020 and the line that the unit test of M3 in `crates/pero/src/tests.rs` compares. Every answer that `parse` returned unchanged before this task is still the text that `Cli::try_parse_from` gives.

### Where the settings come from

- WS1. Without `step`, `settings` returns `PruneSettings::from_config` of `Config::load(config, &Environment::new(vars))`, the pairs of `vars` in their order. So the file is the one of `--config`, otherwise the one that `PERO_CONFIG` names, otherwise none; a `PERO_DAEMON_` variable overrides the file; and a root that is not set is the default of 130 below the folder that `HOME` names.
- WS2. Without `step`, the variables whose names begin with `PERO_VAR_PRUNE_` change nothing, whatever they hold.
- WS3. With `step`, `settings` returns `PruneSettings::from_step` of the pairs of `vars` in their order. `config` is not looked at, no file is opened, and `PERO_CONFIG`, the `PERO_DAEMON_` variables and `HOME` change nothing of the settings: a `PERO_CONFIG` that names no file and a `PERO_DAEMON_` variable that names no setting do not fail the call.
- WS4. A refusal of `Config::load` or of `from_step` is the error of `settings`, as `CommandError::Config` or `CommandError::StepVars`. There is no fallback (WR2).
- WS5. `settings` creates and changes nothing. A variable of the process whose value is not UTF-8 breaks nothing unless it is one that a library reads and refuses (130; 230, OV5).

### The context and the call

- WX1. `home(vars)` looks at the last pair of `vars` whose name is `HOME`, the names compared as bytes. It is `Some` of the value when there is such a pair and its value is valid UTF-8 and not empty, and `None` otherwise. That is the rule by which `pero_config::Environment` takes `HOME` from the same pairs.
- WX2. `context(now, home)` is `PruneContext { now, platform: pero_platform::Platform::current(), user: pero_platform::current_uid(), home, daemon_log: pero_ops::DaemonLogLimits::default() }`.
- WX3. The time of the context is read from the clock of the binary once. With `PERO_TEST_CLOCK` it is the time in the file when the process reads it: the first line of the report carries it, and the rules are applied at it.
- WX4. The home folder of the context is `home(vars)` of the one list that gave the settings, with `--step` and without it. So a data root that is the folder `HOME` names, or a folder above it, is refused by the checks of 230 in both modes, and a process without `HOME` makes no home check: with `--step` and its variables, or with a configuration that names the three roots, it cleans all the same.
- WX5. `pero_ops::prune` is awaited once, on the one runtime of the binary (M6 of 020), with the locked standard output as its writer and no buffer of the binary in front of it.

### Output, errors and exit codes

- WO1. When `pero_ops::prune` returns `Ok`, the exit code is 0, standard output holds the lines of the report (230, section 5.8) and nothing else, and standard error is empty.
- WO2. When `pero_ops::prune` returns an error, the exit code is 1 and standard error is exactly one line: `pero: `, the chain of the error, a line feed. Standard output holds what the cleanup wrote before: nothing for a refused data root or a refused rule, the lines up to `stopped:` and the last line for a stop, the whole report for a cleanup that is not complete.
- WO3. When the settings cannot be taken (WS4), when the clock cannot be created or when the runtime cannot be built, the exit code is 1, standard output is empty, standard error is exactly one line of the same form, and `pero_ops::prune` was not called.
- WO4. The command writes no `log` record of any level and nothing to standard error but the line of WO2 or WO3. It does not warn about the test clock.
- WO5. A standard output that refuses the first write stops the cleanup before anything is trimmed or removed: the exit code is 1 and standard error is `pero: the cleanup stopped before its end: cannot write the report: ` and the cause that the system names.
- WO6. The exit codes are those of section 5.7 and no other.

### What the command does not do

- WL1. For `prune` the binary creates the clock, installs the logger and builds the one runtime, as for every command (M4, M6 and M7 of 020), and starts nothing of the daemon: it opens and connects no socket, installs no signal handler, does not read the path of its executable or the name of the machine, does not read the stub settings of `settings.rs`, starts no process and no thread of its own.
- WL2. The process ends when `pero_ops::prune` has returned and the line of an error is written. A signal ends it by the default action of the system (230, D25).

### Workspace

- WW1. `crates/pero/Cargo.toml` gains `pero-config` and `pero-ops`. `Cargo.lock` gains two lines in the entry of `pero` and no `[[package]]`.
- WW2. The diff of the task touches only the files of section 9.
- WW3. The crate `pero` writes every name of `pero_ops` with its path and has no `use pero_ops`. The text `pero_ops::prune(` stands once in the `.rs` files below `crates/pero`: in `src/prune.rs`, in the function `run` that carries `#[cfg(not(test))]`. The attribute stands on the line directly above the line that begins with `pub(crate) async fn run(`, and the function ends with the first line after it that is exactly `}`, which is how `cargo fmt` writes it. A comment names the cleanup in words and not by that text.
- WW4. For this command `std::env` is read in that function alone, with `vars_os()` once. `std::env::var_os("HOME")` is not called for it, and no other function of `src/prune.rs` names `std::env`.
- WW5. The module documentation of `src/prune.rs` says what the module is for, that its first three functions read nothing themselves, and why `run` is not compiled into a test build; the one of `src/main.rs` names the command `prune` beside the others.
- WW6. No `.rs` file below `crates/pero` holds the text `CARGO_BIN_EXE`: no test of the crate starts the built binary. A test that starts the binary is an acceptance test and goes through the harness.

## 8. How it is tested, and what was run

The acceptance tests are a new target, `tests/acceptance/tests/ops_wire_prune/`, which starts the real binary through `PruneSandbox`; the helper and the refusal of the harness have unit tests in the library of the acceptance crate; the unit tests of the wiring are in the crate `pero`. `test-cases.md` has 73 cases, numbered 1 to 67 and 69 to 74: 47 acceptance tests, 5 unit tests of the acceptance library, 13 unit tests of the crate, 8 commands and points of reading.

The design ran a prototype of the wiring, of the helper as section 6 gives it, of the rule of WG2 and of the source scan of WG5, on macOS as a normal user, with every folder a temporary folder below `target/design3-233/scratch/` and a guard in the stand-in of the binary that refuses a data root or a home folder outside `target/design3-233/`. It ran again each of the ten attempts of design review 1 that got out of the temporary folder; each is now refused before a process starts, and `notes.md` names for each the case that fails when its refusal is taken away. Nothing was run on Linux, as the user root or with the real binary, and the helper and the change of `child.rs` were not compiled inside the acceptance crate. **Assumption A7.**

## 9. Files this task may touch

The developer:

- `crates/pero/Cargo.toml`
- `crates/pero/src/main.rs`
- `crates/pero/src/prune.rs` (new)
- `crates/pero/src/tests.rs`
- `Cargo.lock`
- `tasks/233-ops-wire-prune/notes.md`

The acceptance test author:

- `tests/acceptance/src/prune.rs` (new), with its unit tests
- `tests/acceptance/src/lib.rs`, by the two lines of section 6
- `tests/acceptance/src/child.rs`, by the change of WG4 and nothing else
- `tests/acceptance/tests/ops_wire_prune/` (new), with its own `main.rs`, `support.rs` and whatever other files of its own it needs
- `tasks/233-ops-wire-prune/notes.md`

The freeze list of this task names every one of these files of `tests/acceptance`, the three of `src` included: the helper and the refusal are the barrier, and 231, 300 and 301 are bound to them. `tests/acceptance/Cargo.toml` needs no change: the target uses `pero-state`, `pero-contracts`, `pero-platform` and `tempfile`, which are there. No file of another acceptance target changes, and the support file of `ops_prune` is neither changed nor included; the new target has its own.

Changes needed elsewhere: none.

## 10. Dependencies

No new package. The crate `pero` gains two crates of the workspace:

- `pero-ops`, which owns the command (`CLAUDE.md`, “Commands”).
- `pero-config`, which loads the configuration that the command takes its settings from.

They bring `pero-state` and `toml` into the binary, which 300 brings in any case when it gives the daemon its configuration and its store. The command loads them only when it runs; an idle daemon is not touched.

## 11. Split, proposed tasks and notes for other tasks

### Split

No split. The size: about 140 lines of product code in one crate with about 320 lines of unit tests; the helper, one file of about 480 lines with about 160 lines of unit tests; about 20 lines in `child.rs`; and a target of about 1200 lines. That is about 2300 lines, of which 140 are product code; the tasks merged before it had 4500 to 13000. A split into “the guard of the harness first, the wiring second” was weighed and not taken: the first part would be a task of the acceptance crate alone, with no development step and no test that starts the command, and the second would wait for a second design. What the split was to give is given in another way: the helper, the refusal of the harness and every case that expects a refusal are written and green at the end of step 2a, before the binary has the command (`notes.md`, “For the acceptance test author”), and `notes.md` asks the main session to have the three files of `src` read against this section before step 3 begins.

### Proposed tasks

Nothing in `pero-ops`, `pero-config` or the contracts has to change for this wiring, and this task waits for nothing. One task of the acceptance crate alone is proposed, for the person to decide. It is resolution (b) of finding F17 of design review 2, and no part of 233. In the form of the board:

| Id | Part, crate | Scope | Depends on | Who waits for it |
| --- | --- | --- | --- | --- |
| `027-harness-exe-callers` (the number is a suggestion) | Acceptance harness, `tests/acceptance` (`pero-acceptance`); no product code, so it has a design step and an acceptance test author and no developer step | Proposed by the 233 design on the word of its design review 2 (F17, resolution (b)): `pero_exe()` hands the path of the binary to the harness only, by the file of its caller. The function carries `#[track_caller]` and, before anything else, panics unless the file of its caller ends with one of a list written in `exe.rs`: `tests/acceptance/src/sandbox.rs`, `tests/acceptance/src/wrapper.rs`, `tests/acceptance/src/prune.rs` and `tests/acceptance/tests/skeleton/harness.rs`, the files that call it after 233. `src/exe.rs` is not on the list, because a call through a function pointer reports that file. The message has a fixed beginning and names the file and the line of the caller. No source file is read at run time, and only the test that asks fails. The rule is a private function of a text with a unit test over a table; one case of a target calls `pero_exe()` from its own file inside `catch_unwind` and expects the panic, which is harmless without the guard. It changes `tests/acceptance/src/exe.rs`, a frozen file of 020 whose statement H3 says what `pero_exe()` does, so the change goes through specification review, and the whole acceptance crate is run before and after, by the names of the tests. It does not hold a path read off a command of `Sandbox::command`, a path from `std::env::current_exe()` or one that is written out | 233, merged | 231: it must be merged before the acceptance tests of 231 are written, because 231 is the target in which the path of the binary and the word `prune` meet. A later task that needs the path, or the folder of the binary for the `PATH` of a step, asks for it through its own specification review |

What design review 2 prototyped for it (`target/dr2-233/logs/caller-1.log`): `std::panic::Location::caller().file()` gave the test’s own file for a call in a test file and for a call in a closure there, the support file for a call through a wrapper in that file, and the file that defines the function for a call through a function pointer. On main at `3276e18` and on the local branches 018, 158 and 221 no test file calls `pero_exe()` but `skeleton/harness.rs`.

### Notes for 300

- Lift D3 for `daemon` and `run` when they load the configuration: turn their arm of `reads_config` to `true`, change its unit test (case 41), and pass `Cli::config` to their loads. `wrapper` stays refused: it loads no configuration (130). `STEP` and `TWICE` stay.
- The acceptance tests of this task freeze nothing about `--config` with `daemon` or `run`.
- `pero daemon --help` lists `--config <FILE>` from this task on, because the option is global, and refuses it until you lift D3.
- The command logs nothing, so `log_level` has nothing to apply to here (A5).
- Keep the gate of WR5: the test of WG5 fails without it. The arm of `prune` has no unit test, and none is to be added; a unit test that needs the settings calls `prune::settings` with values of its own.
- Every test of yours that starts `pero prune` uses `PruneSandbox`; the harness refuses every other start through it (WG1). A test builds no `Command` on the binary itself (WT1).
- A global option of the binary that takes a value, should you add one, has to be added to `is_cleanup` (WG2), which passes over the value of `--config` alone: with another such option in front, `pero --socket s prune` would be no command of `pero prune` for the harness. That is a change of the frozen helper, through specification review.
- What the frozen test of WG5 (case 67) holds for the whole crate `pero`, also for your work and for that of 162 and 232: the file `crates/pero/src/prune.rs` keeps its name and its place; in it the line `#[cfg(not(test))]` stands directly above a line that begins with `pub(crate) async fn run(`; the text `pero_ops::prune(` stands once in the crate, inside that function; no file of the crate holds the text `use pero_ops`, so a type of that crate is written with its path, as `pero_ops::PruneArgs`; and no file holds the text `CARGO_BIN_EXE`. Everything else is free: the parameters and the body of `run`, the other functions of the module, `main.rs`, new modules and new commands. A change of one of the frozen points goes through specification review of 233.
- The crate `pero` gets no library target, no `src/lib.rs` and no `[lib]` in its manifest: an integration test of the crate would link the build in which `prune::run` is the real function, past the gate of WR5 (“What this section does not hold”).

### Notes for 162

- `pero ui` is a new variant of `Commands`, and `reads_config` does not compile until it has an arm. Its design says whether `--config` is read by `ui`; `false` makes `pero --config f ui` the wrong usage `COMMAND`.
- A global option of the binary that takes a value, should a task add one, has to be added to `is_cleanup` (WG2), which passes over the value of `--config` alone. That is a change of the frozen helper, through specification review.
- The frozen test of WG5 holds for the whole crate; the note for 300 says what it freezes and what is free.

### Notes for 231

- The binary has `pero prune --step` after this task. The command of the step must not carry `--config`: it is the wrong usage `STEP`, with the exit code 2.
- With `--step` the home check is made when the environment of the step holds `HOME`, and not otherwise (WX4; 230, A8).
- A step never gets `PERO_TEST_CLOCK`, so a cleanup through the workflow runs at the real time (230, notes for 231). A case that needs a chosen time calls the command through `PruneSandbox`.
- A workflow of a test whose step runs `pero prune` is a start of the command that the refusal of the harness does not see (WT1). Section 6 binds it: the daemon that runs it is a daemon of a `Sandbox`, with its three roots inside the temporary folder of the test, and the workflow names no path outside that folder.
- A test that starts `pero run system prune` goes through the harness as before: the refusal looks at the command word and not at the name of a workflow (WG2).
- No test of yours builds a `Command` on the binary itself, wherever the path comes from: no code refuses it, and it inherits the environment of the test (WT1). Your target is the one in which the path of the binary and the word `prune` meet; the task proposed above holds the plainest form of that slip and is meant to be merged before your acceptance tests are written.

### Notes for 232

- A cleanup outside the workflow is `pero --config <file> prune`, as the user of the daemon. `--step` is for the built-in workflow alone.
- The option may stand in front of the command or behind it, never in both places (D5).
- With a configuration file that names the three roots the command needs no `HOME` (WX4, case 66), which is what a service has.
- `pero install` is wired in the crate `pero`, where the frozen test of WG5 holds for every file; the note for 300 says what it freezes and what is free.

### Notes for 235

- After 235 the cleanup refuses a data root without the marker of 118, and by the board the store does not write that marker. Every case of the target `ops_wire_prune` that expects a cleanup would then be refused. One function of the support file of that target, `make_root`, makes every data root of its cases, through the store or by hand (`test-cases.md`, conventions). 235 changes that one function, as it changes the support file of `ops_prune`; both files are frozen, so the change goes through specification review.

### Notes for 301

- The exit codes 0, 1 and 2 of the real process are held by this task. What remains of the list of 230, section 12: a cleanup beside a real daemon, a second real user, the user root, the step of `system/prune`, the log of the daemon under launchd, two cleanups as two processes.
- Each starts the command through `PruneSandbox`. Where that needs more than the helper gives, such as a data root that is the one of a `Sandbox` with a daemon, 301 asks for a change of the frozen helper through specification review. It does not write a second helper, and “a sandbox with the same rules” that nobody checks is not enough.
- A daemon in the folder of a call is a writer below `TMP` while the call runs, which WT6 forbids: the checks of the helper are a look at one moment, and a link that appears between the look and the end of the process leads the cleanup out (“What this section does not hold”). The change of the helper that 301 asks for has to answer this: what the daemon may write during a call, and why none of it can be a link.

## 12. Assumptions

Each is an entry of `docs/open-questions.md`, section `## 233-ops-wire-prune`.

- A1. `--config` with `daemon`, `run` or `wrapper` is a wrong usage until 300 gives `daemon` and `run` the configuration (D3).
- A2. `--config` with `--step` is a wrong usage; `PERO_CONFIG` and the `PERO_DAEMON_` variables are not looked at with `--step` and fail nothing (D4).
- A3. `--config` twice in one command line is a wrong usage, also with one in front of the command and one behind it (D5).
- A4. Every wrong usage shows a usage: `parse` adds one where `clap` leaves it out (D6).
- A5. `pero prune` writes no log record and no warning about the test clock, and does not apply `log_level` (D12).
- A6. No test starts the command with a root left to its default, and the helper refuses such a call; the default data root is covered by a unit test of `settings`, and the cases without `HOME` name the data root (D15).
- A7. Nothing of this design was run on Linux, as the user root or with the real binary, which does not have the command yet; the helper and the change of `child.rs` were prototyped outside the acceptance crate (section 8).
- A8. `pero --config <FILE>` without a command is answered by `clap` as it stands, and that answer names the hidden command `wrapper` among the commands (WC3).
- A9. The cleanup is not compiled into a test build of the crate `pero`: the binary has code that differs between its test build and its other builds, and the arm of `prune` has no unit test (D17).
- A10. This task changes `tests/acceptance/src/child.rs`, a file of the frozen harness of 020, so that the harness refuses to start `pero prune` (D18).
- A11. One frozen acceptance test of this task reads the source of the crate `pero` and so sets rules for later tasks: one caller of the cleanup in that crate, behind its gate, in `src/prune.rs`; no `use pero_ops` in the crate; and no test of the crate that starts the built binary (D19). Three ways to a folder outside the sandbox are held by rule and by reading alone (“What this section does not hold”).
