# 233-ops-wire-prune: notes

## For every session of this task: what is P0, and what nobody runs

This task puts a command that removes files into the binary. A bare `pero prune` works on the real data root of the account that runs it, `.pero/data` in its home folder by the built-in default: it sweeps there, removes runs and logs by the rules that are set, and on macOS trims `daemon.log` there.

Please treat as **P0**, in the specification, in the tests and in the code:

- any way for the binary to hand `pero_ops::prune` a data root that the caller did not name: a default of its own, a fallback from `--step` to the configuration or back, settings that replace settings that could not be taken;
- a writer for the report that the binary buffers: the cleanup must stop at the first line it cannot write, which is before anything is removed (case 33 is the one test that sees it);
- any test, command or probe that starts `pero prune` in another way than through `pero_acceptance::PruneSandbox`, or that could do harm when it runs as the user root;
- any change of `pero-ops`: the checks of the data root (OR1 to OR11 of 230) are the product’s own barrier, and this task leaves them as they are.

Nobody types a command line that hands the word `prune` to the `pero` binary: not `pero prune`, not `cargo run -p pero -- prune`, not `target/debug/pero prune`, with whatever arguments, and also not with `--help` or `--step`. A slip of one option makes it the bare command. What may be run, each with a time limit, in the worktree, never as root:

- `scripts/check.sh`
- `cargo build -p pero`, `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test -p pero`
- `cargo test -p pero-acceptance --test ops_wire_prune`, also with `-- --nocapture` or with the name of one test
- `cargo test -p pero-acceptance --test skeleton`
- the `git grep` and `git diff` commands of the test cases 52 to 55

Who wants to see what the command prints runs one test of the target with `-- --nocapture`: the helper writes every call and its output to the standard error of the test (WH7). Who needs a call that no case makes adds a case. No `rm`, in a script neither; what a failed test leaves behind stays and is recorded here.

Section 6 of `spec.md`, “Removal safety”, is the binding text: WR1 to WR4 for the code, WH1 to WH8 for the helper, WT1 to WT9 for the tests.

## Design 1

Design pass 1, iteration 1, 2026-12-31. Written: `spec.md`, `test-cases.md`, the section `## 233-ops-wire-prune` of `docs/open-questions.md`, and this file. No file under `crates/` or `tests/` was changed.

### What was decided

The reasons are in section 3 of the specification, D1 to D16.

- **The command.** `Commands::Prune(pero_ops::PruneArgs)`, and its arm is the call of section 5.10 of 230 and nothing more: the settings, the context, the locked standard output, one `pero_ops::prune(..).await` (D1, section 5.5).
- **`--config` is global from this task on**, and accepted only where a configuration file is read. Today that is `prune` without `--step`. With `daemon`, `run` and `wrapper` it is a wrong usage until 300 lifts that for the first two: a named file that is silently ignored would start a daemon on other roots than the caller named (D2, D3, A1).
- **`--config` with `--step` is a wrong usage**, and with `--step` nothing of the configuration is read: no file, not `PERO_CONFIG`, no `PERO_DAEMON_` variable. The variables are not looked at and fail nothing; only the option is refused (D4, A2).
- **`--config` at most once**, also with one in front of the command and one behind it. `clap` accepts that form and takes the one behind; for a command that removes, two named files are refused instead (D5, A3).
- **Every wrong usage shows a usage.** `clap` leaves it out for an option without a value; `parse` adds it for every answer with the exit code 2 that has none (D6, A4).
- **The environment is read in `main.rs` alone**: `std::env::vars_os()` once and `std::env::var_os("HOME")` once. The module `src/prune.rs` has three pure functions, `settings`, `home` and `context`, which the unit tests reach (D7, section 5.4).
- **The whole `Config::load`** gives the settings without `--step`, so every rule of 130 holds for a cleanup as for the daemon; the spaces are not loaded (D8).
- **The time** is read once from the clock of the binary, so a test sets it with `PERO_TEST_CLOCK` (D9).
- **The writer** is `std::io::stdout().lock()` with no buffer of the binary in front of it. An error is one line on standard error; the report lines written before it stay on standard output (D10).
- **Exit codes** 0, 1 and 2 (D11). **No log record**, no warning about the test clock, `log_level` not applied (D12, A5).
- **A short process**: nothing of the daemon is started, no signal handler (D13).
- **One helper for every test that starts the command**, `PruneSandbox`, which checks a call before it starts it (D14, section 6).
- **No test with a root left to its default**, also not with the `HOME` of the sandbox; the default is a unit test of `settings`. The case without `HOME` names the data root inside the sandbox (D15, A6).
- **Runs of a test are made through `pero_state::FileStore`**, as in 230, so a test holds what the daemon writes and does not spell out the layout; by hand only what the store cannot make: the log of an attempt, a file in the place of a folder, `daemon.log`, a large file in an output folder (D16).

### How the sandbox is made, and what holds it

`PruneSandbox::new()` makes one `TempDir` with `spaces`, `apps`, `output`, `home` (with a file `keep`) and the test clock file; nothing is at `data` until a test makes it. A call is `S.call().front(..).behind(..).env(..).run()`. Before the process starts, `run` makes six checks (WH5) and refuses with a panic:

1. the user is not 0;
2. no argument and no value of a variable has a part `..`, and each that holds a `/` begins, from its first `/` on, with the path of the sandbox;
3. the test clock is the one of the helper;
4. `HOME` is a folder of the sandbox, or it is absent and `PERO_DAEMON_DATA_ROOT` names a path of the sandbox;
5. a call without `--step` names its configuration;
6. a configuration file that the call names is one that `write_config` wrote, unchanged, or nothing is at its path.

The environment of the process is cleared and then holds `HOME`, `PERO_TEST_CLOCK` and what the case gave; the working directory is the sandbox. So the built-in defaults, were they used, lie in `home/.pero` of the sandbox, where nothing is. The output of a call is reached only through `unchanged()` or `changed(gone, rewritten)`, which compare the whole folder before and after, and both types are `#[must_use]`. Every case compares the whole standard output, whose first line names the data root, the whole standard error and the exit code; every case that expects a refusal starts from a data root that the rules of the call would change. Case 37 holds the refusals of the helper, case 35 the comparison of the folder, the cases 53 and 54 the search that nothing else starts the command.

What the helper cannot hold, and what holds it instead: a test that calls `std::process::Command` itself (case 54, a search of the target, and case 53 for the word `prune`); a workflow of a later task whose step runs `pero prune` (section 6 binds 231, and its daemon is a daemon of a sandbox); a person at a shell (the rule above).

### Readings that a reviewer should know of

- **The rule of the acceptance library, “start `pero` only through `Sandbox`”.** `PruneSandbox` is a second sandbox of the library, for this one command. It does not wrap `Sandbox`: `Sandbox::command` sets five `PERO_DAEMON_` variables that a cleanup must not get by default, and `Sandbox::run` gives the process a file as its standard output, so the case of a closed standard output could not go through it. The helper starts the process with the private `HeldChild` and waits with `wait_for`, as `Sandbox::run` does (WH3, WH6). `lib.rs` changes by its two lines only, as its own rule asks.
- **`--config` for `daemon` and `run` is refused, not ignored.** 230 and 130 say that the option becomes global here and that 300 gives the daemon its configuration. Between the two tasks the option has nothing to do for those commands. The refusal is an interim rule with a unit test and no acceptance test, so 300 lifts it without touching a frozen file (A1).
- **A frozen text of 020 changes.** With a global option the usage of `run` is `Usage: pero run [OPTIONS] <SPACE> <WORKFLOW>`. Section 7 of 020 gives the line without `[OPTIONS]` as an example, and the unit test of M3 in `crates/pero/src/tests.rs` compares it; the developer changes that unit test (WC9). The acceptance tests of the skeleton compare no usage line of `run` word for word: case 51 runs the target to show it.
- **`pero --config <FILE>` without a command** is answered by `clap`, and its text lists the commands with the hidden `wrapper` among them. No help contains the word, which is what M1 of 020 asks. Left as it is and handed to 300 (A8).
- **No acceptance case for the built-in default root** and none for the user of the context. The default is a unit test (case 45), and the user is held by every case that cleans, because the checks of 230 refuse a data root of another owner. A data root of another owner, the user root and a second user stay with 301.
- **The helper refuses `/nonexistent-pero-233`.** It is the one text of the tests that is not below the temporary folder; nothing is at that path, and no process is started with it (case 37, WT4).

### What was prototyped, and how

A throwaway package, `target/design1-233/proto/` (ignored by git, no part of the task, no member of the workspace), built against the merged crates of this worktree with `cargo build --offline` into `target/design1-233/build/`.

- `proto233` is the wiring of sections 5.2 to 5.5 as a program of its own, with one more barrier that the product does not have: it refuses to go on unless the variable `PROTO233_TMP` names a folder and the data root of the settings lies below it.
- `drive233` is the helper of section 6 in small, with the checks of the user and of the paths. It made every folder itself with `tempfile` below `target/design1-233/scratch/`, started `proto233` with a cleared environment, `HOME` inside the folder and the test clock file, and printed the output and the difference of the folder before and after. The folders removed themselves; `scratch/` is empty.
- `clap233` asks the parser alone: it starts no process and touches no file.
- `size233` prints the sizes of the three library errors.

No `pero prune` was started: the binary of this worktree does not have the command. Nothing ran as root, nothing outside the worktree was named, and no `rm` was run.

What the runs showed, on macOS as a normal user (`target/design1-233/logs/`):

- `drive-1.log`, `drive-2.log` (both exit 0): the helps; every wrong usage of the cases 2 to 6 with its text and the exit code 2, the folder unchanged; the reports of the cases 7 to 20 line by line, with the entries that went; the failures of the cases 21 to 30 with their texts; the stop at a file in the place of `runs`; the unmet size rule; the closed standard output (`cannot write the report: Broken pipe (os error 32)`, nothing removed); the log of the daemon at 16 777 200 bytes (`daemon log: 16777200 bytes, not trimmed`) and at 16 777 240 bytes (trimmed to 4 194 280).
- `clap-1.log`, `clap-2.log`: `clap` takes `--config` in front of the command and behind it and, given both, keeps the one behind; it refuses two in one place with `the argument '--config <FILE>' cannot be used multiple times`; an option without a value or with an empty value has no usage in its answer; a value never begins with `-`, so `config_count` is exact for every accepted command line; `pero --config x` without a command names `wrapper` in its list.
- `size-1.log`, `clippy-1.log`: `ConfigError` 120 bytes, `StepVarsError` 48, `CleanupError` 96, an enum of the three 120; the linter accepts a `Result` with that enum.
- `consistency-1.txt`: every statement that `test-cases.md` names exists in `spec.md`, every statement of sections 6 and 7 is named by a case, and the cases are numbered 1 to 57 without a gap.
- The search commands of the cases 53 to 55 were tried on main as it is: the patterns work with `git grep`, and they find nothing today but the three lines of `std::env` that case 55 names. (`grep` on this machine is another program that reads `--include=*.rs` differently; the cases use `git grep` for that reason.)

### What was not run

- Nothing on Linux. The acceptance tests run there in the check of the pull request. Case 34 compares what the platform gives, and writes which of the two it compared.
- Nothing as the user root and nothing as a second user (301).
- The real binary with the command: it does not exist yet. The texts of `clap` come from the prototype, which has the same top-level command, the same `clap` version and the same features as `crates/pero`.
- The size of the whole `CommandError` with its six variants of today was not measured; section 5.6 says what the developer does if the linter refuses it.
- The helper as specified. `drive233` had the check of the user, the check of the paths (1 and 2 of WH5), the writer of the configuration, the cleared environment and the comparison of the folder; the checks 3 to 6, `Pruned` and the refusals of case 37 were not prototyped. The specification and the test cases were not compiled.

## For the acceptance test author

- Write the helper first: `tests/acceptance/src/prune.rs`, and the two lines in `lib.rs` (`mod prune;` and `pub use prune::{PruneCall, PruneSandbox, Pruned};`). Then the target `tests/acceptance/tests/ops_wire_prune/` with its own `main.rs` and `support.rs`. `tests/acceptance/Cargo.toml` needs no change: a target under `tests/<name>/main.rs` is found by Cargo, and the helper uses only what the library already depends on (`tempfile`, `pero-platform`, `pero-contracts`).
- One place starts a process. `closed_stdout` differs only in what the process gets as its standard output: the writing end of `std::io::pipe()`, with the reading end dropped before the start. Start with `HeldChild::spawn`, wait with `wait_for(.., || child.collect_if_ended())`, and on a panic of the watchdog call `kill_and_collect()` and go on with the panic, exactly as `Sandbox::run` does. Build the command with `Command::new(pero_exe())`, `env_clear()`, then the variables of WH4, `current_dir(TMP)`, `stdin(Stdio::null())`.
- The checks of WH5 come before anything is created for the call, and the check of the user is the first: `pero_platform::current_uid() == 0` is a panic. `started()` counts only processes that were started, so the sandbox needs a `Cell<u32>` or an atomic, and a list of the files that `write_config` wrote. A test that catches a panic of the helper therefore needs `std::panic::AssertUnwindSafe` (cases 35 and 37).
- `write_config` writes TOML basic strings, which is why `new` refuses a temporary folder whose path holds `"`, `\` or a control character.
- `tree(TMP)` gives every entry below the folder; leave out `output` and what is below it before you compare. The file of case 34 has 16 MiB and is read twice; that is fine.
- The seeding helpers (`store`, `ready`, `r`, `state`, `context`, `full`, `YAML`, `LOG`, `LINES`, the generator of `NOISE`) are those of `tests/acceptance/tests/ops_prune/support.rs`. Copy what you need into the support file of the new target; do not include the file of the other target and do not change it. The target must not name `pero_ops` (case 54): take the platform from `pero_platform::Platform::current()`.
- Case 32 fails at its start, with a message, when the file system does not report the blocks of the synced file; it does not skip. Every case fails as the user 0, in a container too.
- The numbers `<n>` and `<b>` of a report are not fixed: they are what the file system reports. Compare the lines with the digits taken out, and compare the two places of one number with each other.
- No case sets a timeout, sleeps or reads a clock; the watchdog of `wait_for` is the only limit. Every test sets the clock with `S.clock().set(..)` before its first call.
- List the tests and their cases in this file when you are done.

## For the developer

- The files are those of section 9. `crates/pero/Cargo.toml` gains `pero-config` and `pero-ops` with `workspace = true`; `Cargo.lock` gains two lines in the entry of `pero`.
- Write every name of `pero_ops` with its path, no `use pero_ops` (WW3). `std::env::vars_os()`, never `std::env::vars()`, which panics on a variable that is not UTF-8 (D7, case 17).
- `parse`: the usage is now added to every answer of `clap` with the exit code 2 that has none, not only to `ErrorKind::ValueValidation`; the walk that finds the command of the arguments stays. The three wrong usages of the binary are made with `Command::error(ErrorKind::ArgumentConflict, ..)` on the built command of the arguments, which gives the usage, the hint, the stream and the exit code of `clap`.
- The unit tests that exist change in two places: the line of M3 becomes `Usage: pero run [OPTIONS] <SPACE> <WORKFLOW>`, and the test that lists the commands of the top-level command gains `prune`. The test of the unchanged answers keeps its lists and gains two (case 43).
- No help text may contain `wrapper`. The doc comment of `Cli::config` is the help of the option; keep it as section 5.2 gives it.
- If `clippy::result_large_err` refuses `CommandError`, box the largest error and write its `From` by hand (section 5.6). Do not add an `allow`.
- The unit tests never call `pero_ops::prune` and start no process (WT7). `settings` is tested with files in a `tempfile::TempDir` of the test and with variables that the test builds; `crates/pero` has `tempfile` as a development dependency already.
- Do not run the command by hand; the acceptance target is how you see it work.

## For the code reviewer and the integration tester

- The commands you may run are at the top of this file. Cases 50 to 55 are the integration tester’s; cases 56 and 57 are read by the code reviewer.
- Case 52: the diff may touch no file of `crates/pero-ops`, `crates/pero-config`, `crates/pero-state`, `crates/pero-platform` or `crates/pero-contracts`.
- The integration tester has no test to add that starts the command outside `PruneSandbox`. A cleanup beside a real daemon, under launchd or as another user is 301.

## For other tasks

The specification has these in section 11; they are repeated here because a session of another task reads this file.

- **300.** Lift the wrong usage `COMMAND` for `daemon` and `run` when they load the configuration: take them out of the check in `parse` and out of its unit test (case 41), and pass `Cli::config` to their loads. `wrapper` stays refused. `TWICE` and `STEP` stay. No acceptance test of this task freezes anything about `--config` with `daemon` or `run`. `pero daemon --help` lists `--config <FILE>` from this task on. `pero --config <FILE>` without a command names the hidden `wrapper` in the list that `clap` writes: decide there whether that list is to be replaced (A8). The command logs nothing, so `log_level` has nothing to apply to here. A test of 300 that starts `pero prune` uses `PruneSandbox`.
- **231.** The binary has `pero prune --step` after this task. The command of the step must not carry `--config`: that is a wrong usage with the exit code 2. With `--step` the home check is made only when the environment of the step holds `HOME`. A step never gets `PERO_TEST_CLOCK`, so a cleanup through the workflow runs at the real time; a case that needs a chosen time calls the command through `PruneSandbox`. A workflow of a test whose step runs `pero prune` is a way to start the command that the search cases of this task do not see: the daemon that runs it is a daemon of a sandbox with its three roots inside the temporary folder of the test, and its system space gets a data root of that folder.
- **232.** A cleanup outside the workflow is `pero --config <file> prune`, run as the user of the daemon. The option may stand in front of the command or behind it, never in both places. `--step` is for the built-in workflow alone. A bare `pero prune` takes the built-in defaults of the account that runs it; a call that the installation writes should name the file, with the option or with `PERO_CONFIG`.
- **301.** The exit codes 0, 1 and 2 of the real process are held by this task. What remains of the list of 230, section 12: a cleanup beside a real daemon, a second real user, the user root, the step of `system/prune`, the log of the daemon under launchd, two cleanups as two processes. Each uses `PruneSandbox` or a sandbox with the same rules.

No task is proposed: nothing in `pero-ops`, `pero-config` or the contracts has to change for this wiring.

## Leftovers

Nothing was removed with `rm`. Under `target/design1-233/` in this worktree, ignored by git, about 432 MB:

- `proto/` (the manifest, a copy of the workspace `Cargo.lock`, four small programs), `logs/`, and the empty folder `scratch/`;
- `build/`, the build output of the prototype, about 431 MB.

`cargo clean` in the worktree removes `target/` with all of it, and so does the removal of the worktree by the main session. No file was written outside the worktree, and no process of the prototype is running.
