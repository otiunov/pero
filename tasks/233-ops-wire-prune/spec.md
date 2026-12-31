# 233-ops-wire-prune: specification

Design pass 1, iteration 1.

The board line: crate `pero` (the assembly: the one binary). The command `pero prune` in the `pero` binary, as section 5.10 of `tasks/230-ops-prune/spec.md` says: that section is the whole wiring; `--config` is a global option; with `--step` no configuration is loaded; the report goes to standard output, an error to standard error; the exit codes are those of its section 5.9. `pero-ops`, merged with 230, owns `PruneArgs`, `PruneContext` and the function `prune`; only the crate `pero` defines the top-level command and parses the arguments.

References: “the concept” is `docs/concept.md`; “230” is `tasks/230-ops-prune/spec.md` with its statements (OR, OV, OG, OE, OT) and decisions (D); “130” is `tasks/130-config-main/spec.md`; “020” is `tasks/020-skeleton/spec.md` with its statements M1 to M8 and D3.

## 1. Scope

In scope:

- The command `prune` in the top-level command of the binary, and the call of section 5.10 of 230.
- The option `--config <FILE>` as a global option of the binary, and the rules that say where it may stand.
- A usage in every wrong usage that the new option can cause (M3 of 020).
- Three pure functions of the binary that the unit tests reach: where the settings come from, the home folder, the context.
- The helper `PruneSandbox` of the acceptance crate, which is the one way a test starts `pero prune`, and a new acceptance target that uses it. The acceptance test author writes both.

Out of scope:

- Everything inside `pero-ops`: the checks of the data root (OR1 to OR11, D18, D19, D26), the rules, the report, the trim of the log of the daemon. They are the product’s own barrier and stay as they are. This task changes no line of `pero-ops`, `pero-config`, `pero-state`, `pero-platform` or `pero-contracts`.
- The configuration for the commands `daemon` and `run`, the stub settings of `crates/pero/src/settings.rs`, the log level: task 300.
- The built-in cleanup workflow (231), `pero install` (232), the marker of a data root (117, 235).
- A dry run, a rule by count, a record of a cleanup by hand: 230 decided against them (its A1 and A9).
- A cleanup as a second real user, as the user root, beside a real daemon, under launchd, or as two processes at once: 301 (230, section 12).

## 2. What exists

- `crates/pero/src/main.rs` has the top-level command `Cli { command }` with `Commands::{Daemon, Run(RunArgs), Wrapper(WrapperArgs)}`, the function `parse`, which adds the usage of the command to a value that `clap` refuses, the error `CommandError`, the function `chain`, and `run`, which creates the clock with `pero_platform::clock_from_env()`, installs the logger and builds the one runtime. A failure is written as one line, `pero: ` and the chain of the error, to standard error, with the exit code 1. The binary has no option `--config`, and does not depend on `pero-config` or `pero-ops`.
- `pero_ops` gives `PruneArgs { step: bool }`, `PruneSettings::from_config(&Config)`, `PruneSettings::from_step(vars)`, `PruneContext`, `DaemonLogLimits::default()` and `async fn prune(&PruneSettings, &PruneContext, &mut dyn std::io::Write) -> Result<PruneReport, CleanupError>`.
- `pero_config` gives `Environment::new(vars)`, which keeps `PERO_CONFIG`, `HOME` and every `PERO_DAEMON_` variable, and `Config::load(option: Option<&Path>, env: &Environment) -> Result<Config, ConfigError>`: the file is the one of `option`, otherwise the one that `PERO_CONFIG` names, otherwise none; a root that is not set is `.pero/<name>` in the folder that `HOME` names, and without a usable `HOME` the load fails with `NoHome`. The user database is never asked for a home folder.
- The acceptance harness has `Sandbox`, which starts `pero` with a cleared environment, `TestClock`, `wait_for` with its watchdog of 60 seconds, `tree` and the private `HeldChild`. No acceptance test passes `--config` or starts `pero prune` today.

## 3. Decisions

- D1. The command is the variant `Prune(pero_ops::PruneArgs)` of the top-level command, and its arm makes the call of section 5.10 of 230 and nothing more (`CLAUDE.md`, “Commands”; 230, section 5.10).
- D2. `--config <FILE>` becomes a global option of the binary in this task: it may stand in front of the command or behind it (230, section 12, “Notes for 300 and 233”; 130, note for 300).
- D3. The option is accepted only where a configuration file is read. Today that is `prune` without `--step`. With `daemon`, `run` and `wrapper` it is a wrong usage until 300 gives the first two the configuration. A named file that is silently ignored would start a daemon on other roots than the caller named. **Assumption A1.**
- D4. `--config` together with `--step` is a wrong usage: a step takes its settings from its variables, and an option that is ignored contradicts the call. With `--step` nothing of the configuration is read: no file, not `PERO_CONFIG`, no `PERO_DAEMON_` variable (230, D4 and section 5.10). The variables are simply not looked at; only the option is refused, because only the option is written into the call. **Assumption A2.**
- D5. `--config` is given at most once in a command line, also when one stands in front of the command and one behind it. `clap` refuses two in one place and accepts one in each place, taking the one behind the command; a call that names two files for a command that removes is refused here instead. **Assumption A3.**
- D6. Every wrong usage shows a usage, as M3 of 020 asks. `clap` leaves it out when an option has no value, which no command could cause before this task; `parse` adds it there as it does for a refused value. **Assumption A4.**
- D7. The environment is read in `main.rs` and nowhere else, and reaches the rest as values (M8 of 020; `CLAUDE.md`, “Output and log”). The variables are taken with `std::env::vars_os()`, never with `std::env::vars()`, which panics on a variable that is not UTF-8.
- D8. Without `--step` the settings are those of the whole `Config::load`, so every rule of 130 holds for a cleanup as for the daemon: an unknown key, an unknown `PERO_DAEMON_` variable and roots that overlap refuse the command. The spaces are not loaded: a cleanup has no rule of a space (230, A9).
- D9. The context is the one of section 5.10 of 230, field by field. The time is read from the clock of the binary once (`CLAUDE.md`, “Clock”).
- D10. The report goes to the standard output of the process through its lock, with no buffer of the binary in front of it: the cleanup stops at the first line it cannot write, and that line is written before anything is trimmed or removed (230, OG3 and OE3). A failure is one line on standard error, as for every command (M5 of 020), with one difference that 230 gives: the lines of the report that were written before the failure stay on standard output.
- D11. Exit codes: 0, 1 and 2, as section 5.9 of 230.
- D12. The command writes no log record. The logger is installed as for every command (M7 of 020) and stays silent; the setting `log_level` is not applied; the warning about the test clock is the daemon’s alone (D3 of 020). **Assumption A5.**
- D13. The command is a short process: it starts nothing of the daemon (the lightness rule of `CLAUDE.md`). It installs no signal handler and needs no shutdown future (230, D25).
- D14. Every test that starts `pero prune` goes through one helper of the acceptance crate, `PruneSandbox`, which checks every call before it starts it. Section 6 is binding for this task and for 231, 300 and 301 (230, OT8).
- D15. No test starts the command with a root left to its built-in default, not even with the `HOME` of the sandbox: the default is covered by a unit test of the function that only loads the settings. The case “no `HOME`” of the board line names the data root inside the sandbox, so that a product that found a home folder by another way would still clean there. **Assumption A6.**
- D16. The runs of a test are made through `pero_state::FileStore`, so that a test holds what the daemon writes and does not spell out the layout again; by hand only what the store cannot make (230, conventions of its test cases).

## 4. The crate

The task owns the crate `pero`. The new code is about 60 lines in `src/main.rs`, a module `src/prune.rs` of about 50 lines, and unit tests. Section 9 lists the files.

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
```

`args` are the arguments of the process, the name of the program first. `parse` works in this order:

1. `Cli::try_parse_from(args)`. An answer of `clap` is returned as it is, with one change: when its exit code is 2 and its text has no usage, it gets the usage of the *command of the arguments*. That command is found as today: starting from `pero`, every argument that is the name of a command of the command reached so far leads one level down, and the first argument that is not ends the walk. The help that `clap` writes for `pero` without a command holds a usage and is left as it is.
2. `config_count(args)`: among the arguments behind the name of the program and in front of the first argument that is exactly `--`, the number of those that are exactly `--config` or begin with `--config=`, compared as bytes. A count above 1 is the wrong usage `TWICE`. The count is exact for every command line that `clap` accepted: the option has no short form and no abbreviation, and `clap` takes no argument that begins with `-` as the value of an option, so every such argument is the option itself.
3. `--config` given and the command is `daemon`, `run` or `wrapper`: the wrong usage `COMMAND`.
4. `--config` given and the command is `prune` with `--step`: the wrong usage `STEP`.

The three wrong usages of the binary are made with `clap::Command::error(clap::error::ErrorKind::ArgumentConflict, <message>)` on the built command that the arguments name (`prune`, `daemon`, `run` or `wrapper`), so they have the form, the stream and the exit code of an answer of `clap`: the line `error: <message>`, an empty line, the usage of that command, an empty line, and the hint of `clap`. The messages:

| Name | Message |
| --- | --- |
| `TWICE` | `the argument '--config <FILE>' cannot be used multiple times` |
| `COMMAND` | `the argument '--config <FILE>' cannot be used with the command '<name>': the command reads no configuration file` |
| `STEP` | `the argument '--config <FILE>' cannot be used with '--step': a step takes its settings from its variables` |

`TWICE` is word for word what `clap` says of two in one place. `<name>` is `daemon`, `run` or `wrapper`. The usages: `Usage: pero prune [OPTIONS]`, `Usage: pero daemon [OPTIONS]`, `Usage: pero run [OPTIONS] <SPACE> <WORKFLOW>`, and for `wrapper` what `render_usage` gives, which begins with `Usage: pero wrapper`.

`main` is as today: an answer of `parse` is written and ends the process through `clap::Error::exit`, before the clock is created.

### 5.4 The module `prune` of the binary

A new private module, `crates/pero/src/prune.rs`. It reads no environment variable, no clock and no argument; it is given values.

```rust
/// The settings of a cleanup: those of the step variables with `step`, those of the
/// configuration otherwise. `vars` are the variables of the process.
pub(crate) fn settings(
    step: bool,
    config: Option<&Path>,
    vars: Vec<(OsString, OsString)>,
) -> Result<pero_ops::PruneSettings, CommandError>

/// The home folder that the environment names: the value of `HOME` when it is set, valid
/// UTF-8 and not empty.
pub(crate) fn home(value: Option<OsString>) -> Option<String>

/// What the binary knows and the cleanup must not read itself.
pub(crate) fn context(now: Timestamp, home: Option<String>) -> pero_ops::PruneContext
```

### 5.5 The call

The arm of `Commands::Prune(args)`, inside the one runtime; `config` is `Cli::config` and `clock` the clock of the binary:

```rust
let vars: Vec<(OsString, OsString)> = std::env::vars_os().collect();
let settings = prune::settings(args.step, config.as_deref(), vars)?;
let context = prune::context(clock.now(), prune::home(std::env::var_os("HOME")));
let mut out = std::io::stdout().lock();
pero_ops::prune(&settings, &context, &mut out).await?;
```

The report that `prune` returns is dropped: it is on standard output already.

### 5.6 Errors

`CommandError` gains three variants, each transparent, so the line on standard error is `pero: ` and the chain of the library’s own error:

```rust
#[error(transparent)]
Config(#[from] pero_config::ConfigError),
#[error(transparent)]
StepVars(#[from] pero_ops::StepVarsError),
#[error(transparent)]
Cleanup(#[from] pero_ops::CleanupError),
```

`CommandError::from(error)` exists for each of the three library errors, and the unit tests use it. The three measure 120, 48 and 96 bytes, and an enum of the three alone 120, which is below the 128 bytes at which the linter refuses a `Result` (`clippy::result_large_err`). Should the whole `CommandError` reach that size all the same, the developer puts the largest error behind a `Box` and writes its `From` by hand, so that `CommandError::from(error)` and every text stay as they are; nothing else of this section changes.

The texts are those of 130 (`ConfigError`) and of 230, section 5.7 (`StepVarsError`, `CleanupError` with `RootError`, `SettingsError`, `StopError`). This task defines no text of an error but the three messages of section 5.3.

### 5.7 Exit codes

| Code | When |
| --- | --- |
| 0 | `pero_ops::prune` returned `Ok`; also the help and the version |
| 1 | `pero_ops::prune` returned an error; the settings could not be taken (`ConfigError`, `StepVarsError`); the clock could not be created; the runtime could not be built |
| 2 | Wrong usage: an answer of `clap`, or one of `TWICE`, `COMMAND`, `STEP` |

## 6. Removal safety

A bare `pero prune` acts on the real data root of the account that runs it, `.pero/data` in its home folder by the built-in default: it sweeps there, removes runs and logs by the rules that are set, and on macOS trims `daemon.log` there (230, D27 and OT8). Everything in this section is binding for this task, and the rules for tests and people bind 231, 300 and 301 as well.

### The code

- WR1. For this command the crate `pero` removes nothing, creates nothing and writes no file. It calls `pero_ops::prune` once, and what is removed is decided there, behind the checks OR1 to OR11.
- WR2. The data root of the call is the one of `prune::settings` and nothing else. The binary has no default of its own and no fallback: a configuration that cannot be loaded, or a step variable that is missing, ends the command with the exit code 1 before `pero_ops::prune` is called. It never falls from `--step` to the configuration or from the configuration to the step variables.
- WR3. The user of the context is `pero_platform::current_uid()` and the home folder is what `HOME` of the process names; neither comes from an argument (230, D19).
- WR4. A wrong usage ends the process before the clock is created, so before any variable is read or any file is opened.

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
    /// `TMP/<relative>`. Panics when `relative` begins with `/` or has a part `..`.
    pub fn below(&self, relative: &str) -> PathBuf;
    /// Writes the configuration file `TMP/<name>`, whose three roots lie in `TMP`, and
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
    /// Adds arguments in front of the word `prune`.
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

- WH1. `new` makes one temporary folder with `tempfile::tempdir()`, and `TMP` is its canonical path. In it `new` makes the empty folders `TMP/spaces`, `TMP/apps` and `TMP/output`, the folder `TMP/home` with the file `keep`, and the test clock file `TMP/clock` with `TestClock::create` at `t0()`. Nothing is at `TMP/data`. `new` panics when `TMP` is not UTF-8 or holds `"`, `\` or a control character. Dropping the sandbox removes the folder. The helper holds no `Sandbox` of the harness, which would bring a second way to start a process, and it makes nothing outside `TMP`.
- WH2. `write_config(name, data_root, lines)` writes to `TMP/<name>` exactly these bytes and nothing else: the line `spaces_root = "<TMP>/spaces"`, the line `apps_root = "<TMP>/apps"`, the line `data_root = "<data_root>"`, then `lines` as given. It panics when `name` holds `/`, when `data_root` does not begin with `TMP/` or has a part `..`, or when `lines` holds a `/`: the three roots are the only paths of such a file. The sandbox remembers the path and the bytes of every file it wrote this way; a second file of the same name replaces the first.
- WH3. `run` starts `pero_exe()` with the arguments `<front…>`, the word `prune`, `<behind…>`. This file is the one place of the acceptance crate that hands the word `prune` to a process. The rule of the library, “start `pero` only through `Sandbox`”, speaks to the tests that use the library: `PruneSandbox` is the sandbox of this one command and a part of the library, it starts the process with the private `HeldChild` as `Sandbox::run` does (WH6), and the tests of this task start `pero` only through it.
- WH4. The environment of the process is cleared, and then holds exactly: `HOME` with `TMP/home`, unless `without_home` was called or `env` named `HOME`; `PERO_TEST_CLOCK` with `TMP/clock`, or the path of `clock_file`; and the pairs of `env`. Nothing of the environment of the test reaches the process. The working directory is `TMP`. Standard input is `/dev/null`.
- WH5. Before it starts anything, `run` checks the call, and a call that fails a check is refused with a panic whose message begins with `the sandbox of pero prune refuses this call: `. No process is started for it, and `started()` does not change. The checks:
  1. The effective user is not 0.
  2. No argument, and no value of a variable of the environment of WH4, has a part `..`, where the parts are what the `/` characters separate; and for each that holds a `/`, the text from its first `/` on begins with `TMP/`. The check is made on the bytes, so it holds for a value that is not UTF-8, and it holds for the path of `clock_file` as for any other value.
  3. `env` does not name `PERO_TEST_CLOCK`.
  4. `HOME` is in the environment with a value that begins with `TMP/`; or it is absent, which only `without_home` does, and `PERO_DAEMON_DATA_ROOT` is in the environment with a value that begins with `TMP/`.
  5. A call without the argument `--step` names its configuration: it has an argument that is `--config` or begins with `--config=`, or the variable `PERO_CONFIG`, or the variable `PERO_DAEMON_DATA_ROOT`.
  6. Every configuration file that the call names is a file that `write_config` of this sandbox wrote and that still holds the bytes it wrote, or nothing is at its path. A call names a file with the argument behind an argument that is exactly `--config`, with what follows `--config=` in an argument, and with the value of `PERO_CONFIG`; an empty text names nothing, and a text without `/` is read below `TMP`.
- WH6. `run` takes `pero_acceptance::tree(TMP)` without `output` and what lies below it, starts the process, waits for its end with `wait_for` and its watchdog, as `Sandbox::run` does and with the same care for a child that is still held when the watchdog ends the wait (H11 and H15 of 020), and takes the tree again. It sets no timeout and sleeps nowhere else. Standard output and standard error go to files below `TMP/output`; with `closed_stdout` standard output is the writing end of a pipe whose reading end was closed before the start, and `Output::stdout` is empty.
- WH7. `run` writes to the standard error of the test what it started and what came back: the arguments, the variables, the exit code, the standard output and the standard error. A person reads them with `--nocapture`.
- WH8. `unchanged` and `changed` panic, with the differences and the output, when the two trees do not differ exactly as they say. A path of `gone` or `rewritten` that is not below `TMP`, or at which nothing was before the call, is a panic. There is no other way to the output, and `Pruned` and `PruneCall` are `#[must_use]`, so the check of the workspace refuses a test that drops one.

What holds the sandbox, for every process the helper starts:

- The environment is cleared, so no `HOME`, `PERO_CONFIG` or `PERO_DAEMON_` variable of the account reaches the process (WH4).
- No argument and no variable names a path outside `TMP` (WH5, check 2), and a relative path is read from `TMP` (WH4).
- `HOME` is a folder of `TMP`, so the built-in defaults, were they used, lie in `TMP/home/.pero`, where nothing is; without `HOME` no default can be built, and the data root is named inside `TMP` (WH5, check 4).
- A call without `--step` names its configuration, so no call is left to the defaults (WH5, check 5); with `--step` the data root is the step variable, which check 2 holds inside `TMP`, or the product refuses the call.
- A configuration file that a call names is one the helper wrote: its three roots lie in `TMP`, its other lines name no path, and nobody changed it afterwards (WH2; WH5, check 6).
- The product’s own checks, OR1 to OR11, stand behind all of it.

### Every test

- WT1. A test starts `pero prune` only through `PruneSandbox`. No test hands the word `prune` to `Sandbox::pero`, `Sandbox::command` or a `Command` of its own, and none puts it into the command of a step. Search cases hold this (test cases 53 and 54).
- WT2. Every case compares the whole standard output, the whole standard error and the exit code, and looks at `TMP` through `unchanged` or `changed`. A process that ignored the sandbox and cleaned another folder fails the case three times: the first line of its report names another data root, the entries that the case expects to go are still in `TMP`, or the error it writes names another path.
- WT3. Every case that expects a refusal or a wrong usage starts from a data root that the rules of the call would change, so that a process that cleaned anyway is seen in the tree.
- WT4. No test names a real path. A refused data root is a path of `TMP` at which nothing is, or at which a file is; a home folder is a folder of `TMP`. `/`, the real home folder and a folder of the repository are named by no case. The one text that is not below `TMP` is `/nonexistent-pero-233`, in the case that expects the helper itself to refuse it (case 37), and nothing is at that path. No test makes a link that leads out of `TMP`. A configuration file is written by `write_config` alone; the two files that case 37 writes or changes by hand are there to be refused by the helper, and their roots lie in `TMP` all the same.
- WT5. No test starts the command with the three roots left to their defaults, and the case without `HOME` names the data root inside `TMP` (D15).
- WT6. No acceptance test of this task calls `pero_ops::prune` in its own process, sets a variable of its own process, sends a signal, sleeps, reads a clock or changes a mode. The time of every process is the test clock file.
- WT7. The unit tests of the crate `pero` never call `pero_ops::prune` and start no process. They call `prune::settings` only with values built in the test: paths below a `tempfile::TempDir` of the test, or texts at which nothing is looked. They read no variable of their process.
- WT8. A case that cannot run where it must run fails there and says why: every case as the user 0 (WH5); the case of the size rule on a file system that does not report the blocks of a synced file.
- WT9. Nobody runs `rm`, and nothing is deleted by a script. A temporary folder is removed by the `TempDir` that made it. What a failed test leaves stays and is recorded in `notes.md`.

### What anybody may run

For the developer, the code reviewer and the integration tester, in the worktree of the task, each with a time limit:

- `scripts/check.sh`
- `cargo build -p pero`, `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test -p pero`
- `cargo test -p pero-acceptance --test ops_wire_prune`, also with `-- --nocapture` or with the name of one test
- `cargo test -p pero-acceptance --test skeleton`
- the `git grep` and `git diff` commands of the test cases 52 to 55

Nobody types a command line that hands the word `prune` to the `pero` binary: not `pero prune`, not `cargo run -p pero -- prune`, not `target/debug/pero prune`, with whatever arguments and also not with `--help` or `--step`. A slip of one option makes it the bare command. Who wants to see what the command prints runs one test of the target with `-- --nocapture` (WH7); who needs a call that no case makes adds a case. None of these commands is run as the user root, in a container too.

## 7. Behaviour

Statements are numbered; `test-cases.md` names them. “Wrong usage” means: the exit code 2, nothing on standard output, and on standard error a text with a line that begins with `Usage: `.

### The command line

- WC1. `pero --help` exits with 0, writes nothing to standard error, and its standard output names the commands `daemon`, `run` and `prune`, holds `Removes what the retention rules no longer keep` and `--config <FILE>`, and does not contain the text `wrapper`. `pero prune --help` and `pero help prune` exit with 0, write nothing to standard error, and their standard output holds `Usage: pero prune [OPTIONS]`, `--step` and `--config <FILE>`. A help is an answer of `parse`: no clock is created and nothing is read.
- WC2. `parse` accepts `pero prune`, `pero prune --step`, and `--config <FILE>` or `--config=<FILE>` once, in front of the word `prune` or behind it. `Cli::config` is `Some` of the path in both places and `None` without the option; the command is `Commands::Prune` with the `step` of the arguments.
- WC3. These are wrong usages that `clap` finds: `prune` with an argument that is no option; an option that does not exist; `--step` with a value; `--step` twice; `--config` without a value; `--config` with an empty value; `--config` twice in front of the command or twice behind it; `--config <FILE>` without a command. Their texts are those of `clap`. The last of them lists the commands and names the hidden one among them; M1 of 020 speaks of the help, which still does not (`notes.md` hands the point to 300). **Assumption A8.**
- WC4. `--config` with a count above 1 (section 5.3) is the wrong usage `TWICE`, with the usage of the command. So `pero --config a prune --config b` and `pero --config=a prune --config=b` are refused, for every command.
- WC5. `--config` with `daemon`, `run` or `wrapper`, in front of the command or behind it, is the wrong usage `COMMAND` with the name and the usage of that command.
- WC6. `--config` with `prune --step`, in either place and either order, is the wrong usage `STEP` with the usage of `prune`.
- WC7. The order is that of section 5.3: an answer of `clap` first, then `TWICE`, then `COMMAND`, then `STEP`.
- WC8. Every wrong usage is found before the clock is created: with `PERO_TEST_CLOCK` naming a file that does not exist the exit code is still 2, and nothing below any data root is looked at or changed (WR4; M3 and M4 of 020).
- WC9. After `parse`, every answer with the exit code 2 has a line that begins with `Usage: `. For `pero prune --config` the added line is `Usage: pero prune [OPTIONS]`, and for `pero --config` it is `Usage: pero [OPTIONS] <COMMAND>`. Every answer that `parse` returned unchanged before this task is still the text that `Cli::try_parse_from` gives. The usage that `parse` adds to a refused space or workflow of `run` is now `Usage: pero run [OPTIONS] <SPACE> <WORKFLOW>`: the global option shows as `[OPTIONS]`. That replaces the line of the example in section 7 of 020 and the line that the unit test of M3 in `crates/pero/src/tests.rs` compares.

### Where the settings come from

- WS1. Without `step`, `settings` returns `PruneSettings::from_config` of `Config::load(config, &Environment::new(vars))`. So the file is the one of `--config`, otherwise the one that `PERO_CONFIG` names, otherwise none; a `PERO_DAEMON_` variable overrides the file; and a root that is not set is the default of 130 below the folder that `HOME` names.
- WS2. Without `step`, the variables whose names begin with `PERO_VAR_PRUNE_` change nothing, whatever they hold.
- WS3. With `step`, `settings` returns `PruneSettings::from_step(vars)`. `config` is not looked at, no file is opened, and `PERO_CONFIG`, the `PERO_DAEMON_` variables and `HOME` change nothing of the settings: a `PERO_CONFIG` that names no file and a `PERO_DAEMON_` variable that names no setting do not fail the call.
- WS4. A refusal of `Config::load` or of `from_step` is the error of `settings`, as `CommandError::Config` or `CommandError::StepVars`. There is no fallback (WR2).
- WS5. `settings` creates and changes nothing. A variable of the process whose value is not UTF-8 breaks nothing unless it is one that a library reads and refuses (130; 230, OV5).

### The context and the call

- WX1. `home(value)` is `Some` of the text when `value` is set, valid UTF-8 and not empty, and `None` otherwise.
- WX2. `context(now, home)` is `PruneContext { now, platform: pero_platform::Platform::current(), user: pero_platform::current_uid(), home, daemon_log: pero_ops::DaemonLogLimits::default() }`.
- WX3. The time of the context is read from the clock of the binary once. With `PERO_TEST_CLOCK` it is the time in the file when the process reads it: the first line of the report carries it, and the rules are applied at it.
- WX4. The home folder of the context is `home(std::env::var_os("HOME"))`, with `--step` and without it. So a data root that is the folder `HOME` names, or a folder above it, is refused by the checks of 230 in both modes.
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
- WW3. The crate `pero` writes every name of `pero_ops` with its path and has no `use pero_ops`. The text `pero_ops::prune(` stands once in the crate, in `src/main.rs`.
- WW4. For this command `std::env` is read in `src/main.rs` alone: `vars_os()` once and `var_os("HOME")` once. `src/prune.rs` does not name `std::env`.
- WW5. The module documentation of `src/prune.rs` says what the module is for and that it reads nothing itself; the one of `src/main.rs` names the command `prune` beside the others.

## 8. How it is tested, and what was run

The acceptance tests are a new target, `tests/acceptance/tests/ops_wire_prune/`, which starts the real binary through `PruneSandbox`. The unit tests are in the crate. `test-cases.md` has 57 cases: 37 acceptance tests, 12 unit tests, 8 commands and points of reading.

The design ran a prototype of the wiring and of the helper on macOS, as a normal user, with every root inside a folder below `target/design1-233/scratch/` and a guard in the prototype that refuses a data root outside that folder. It showed every text and every exit code that the test cases name; `notes.md` lists what was run and what was not. Nothing was run on Linux, as the user root or with the real binary, and the helper as section 6 gives it was not built. **Assumption A7.**

## 9. Files this task may touch

The developer:

- `crates/pero/Cargo.toml`
- `crates/pero/src/main.rs`
- `crates/pero/src/prune.rs` (new)
- `crates/pero/src/tests.rs`
- `Cargo.lock`
- `tasks/233-ops-wire-prune/notes.md`

The acceptance test author:

- `tests/acceptance/src/prune.rs` (new)
- `tests/acceptance/src/lib.rs`, by the two lines of section 6
- `tests/acceptance/tests/ops_wire_prune/` (new), with its own `main.rs` and `support.rs`
- `tasks/233-ops-wire-prune/notes.md`

`tests/acceptance/Cargo.toml` needs no change: the target uses `pero-state`, `pero-contracts`, `pero-platform` and `tempfile`, which are there. No file of another acceptance target changes, and the support file of `ops_prune` is neither changed nor included; the new target has its own.

Changes needed elsewhere: none.

## 10. Dependencies

No new package. The crate `pero` gains two crates of the workspace:

- `pero-ops`, which owns the command (`CLAUDE.md`, “Commands”).
- `pero-config`, which loads the configuration that the command takes its settings from.

They bring `pero-state` and `toml` into the binary, which 300 brings in any case when it gives the daemon its configuration and its store. The command loads them only when it runs; an idle daemon is not touched.

## 11. Split, proposed tasks and notes for other tasks

### Split

No split. The product code is about 110 lines in one crate with about 250 lines of unit tests; the helper is one file of about 300 lines and the target about 900.

### Proposed tasks

None. Nothing in `pero-ops` or `pero-config` has to change for this wiring.

### Notes for 300

- Lift D3 for `daemon` and `run` when they load the configuration: remove them from the wrong usage `COMMAND` and from its unit test (case 41), and pass `Cli::config` to their loads. `wrapper` stays refused: it loads no configuration (130). `STEP` and `TWICE` stay.
- The acceptance tests of this task freeze nothing about `--config` with `daemon` or `run`.
- `pero daemon --help` lists `--config <FILE>` from this task on, because the option is global, and refuses it until you lift D3.
- The command logs nothing, so `log_level` has nothing to apply to here (A5).
- Every test of yours that starts `pero prune` uses `PruneSandbox` (section 6).

### Notes for 231

- The binary has `pero prune --step` after this task. The command of the step must not carry `--config`: it is the wrong usage `STEP`, with the exit code 2.
- With `--step` the home check is made when the environment of the step holds `HOME`, and not otherwise (WX4; 230, A8).
- A step never gets `PERO_TEST_CLOCK`, so a cleanup through the workflow runs at the real time (230, notes for 231). A case that needs a chosen time calls the command through `PruneSandbox`.
- A workflow of a test whose step runs `pero prune` is a way to start the command that the search cases of this task do not see. Section 6 binds it: the daemon that runs it is a daemon of a sandbox, with its three roots inside the test’s temporary folder.

### Notes for 232

- A cleanup outside the workflow is `pero --config <file> prune`, as the user of the daemon. `--step` is for the built-in workflow alone.
- The option may stand in front of the command or behind it, never in both places (D5).

### Notes for 301

- The exit codes 0, 1 and 2 of the real process are held by this task. What remains of the list of 230, section 12: a cleanup beside a real daemon, a second real user, the user root, the step of `system/prune`, the log of the daemon under launchd, two cleanups as two processes. Each uses `PruneSandbox` or a sandbox with the same rules.

## 12. Assumptions

Each is an entry of `docs/open-questions.md`, section `## 233-ops-wire-prune`.

- A1. `--config` with `daemon`, `run` or `wrapper` is a wrong usage until 300 gives `daemon` and `run` the configuration (D3).
- A2. `--config` with `--step` is a wrong usage; `PERO_CONFIG` and the `PERO_DAEMON_` variables are not looked at with `--step` and fail nothing (D4).
- A3. `--config` twice in one command line is a wrong usage, also with one in front of the command and one behind it (D5).
- A4. Every wrong usage shows a usage: `parse` adds one where `clap` leaves it out (D6).
- A5. `pero prune` writes no log record and no warning about the test clock, and does not apply `log_level` (D12).
- A6. No test starts the command with a root left to its default; the default data root is covered by a unit test of `settings`, and the case without `HOME` names the data root (D15).
- A7. Nothing of this design was run on Linux, as the user root or with the real binary, which does not have the command yet (section 8).
- A8. `pero --config <FILE>` without a command is answered by `clap` as it stands, and that answer names the hidden command `wrapper` among the commands (WC3).
