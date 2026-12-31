Verdict: approved

# 233-ops-wire-prune: code review 1

Step 4, iteration 1. Reviewed: the local diff `origin/main...HEAD` of the branch `task/233-ops-wire-prune` at `d1977bd` (main is `b72afad`, the frozen acceptance tests are at `02a58df`). The developer's commit `d1977bd` changes six files: `crates/pero/src/prune.rs` (new), `crates/pero/src/main.rs`, `crates/pero/src/tests.rs`, `crates/pero/Cargo.toml`, `Cargo.lock` and `tasks/233-ops-wire-prune/notes.md`. These are the files of section 9 of the specification and no other (WW2).

No P0, P1 or P2 finding. Three P3 findings for the backlog. `scripts/check.sh` is green. The folder `~/.pero` does not exist, before my work and after it.

## Findings

### P3-1. No test holds the order of the pairs with `--step`

- Where: `crates/pero/src/prune.rs:37`; `crates/pero/src/tests.rs:1249` (case 46).
- Reference: `spec.md` WS3, “`PruneSettings::from_step` of the pairs of `vars` in their order”; `test-cases.md`, case 46.
- What: a seeded fault that hands the pairs to `from_step` in reverse order, so that the first of two pairs of one name counts and not the last, passes all 47 frozen tests of the target and, by reading, every unit test. The helper gives each name once (WH4), and case 46 has no step variable twice. The same property is held for the configuration by case 44 (f) and for `HOME` by case 47.
- Level: P3 and not P2. The fault takes a deliberate `.rev()`; the wrapper builds the environment of a step with each name once; and `from_step` itself is tested for the last pair in `pero-ops`. Case 46 of `test-cases.md` does not ask for the sub-case, so the gap is in the test cases, not in what the developer made of them. One more assertion in case 46 closes it.

### P3-2. Comments that do not sit where they belong

- Where: `crates/pero/src/main.rs:101-104`, `:106-118`, `:4-9`.
- Reference: `spec.md` WW5; the code rule “Code, comments and documents are in English” is kept, this is about form only.
- What: the doc comment “The option that names the main configuration file, as it is written and as an error names it” speaks of two constants and is attached to `CONFIG_OPTION` alone; `CONFIG_ARGUMENT` has none. The doc comment of `parse` announces “the three wrong usages of the binary” and then numbers four points, of which the first is the usage that is added to an answer of `clap`. The paragraph of the module documentation has a line that breaks in the middle (“Only this crate parses arguments, reads”). Nothing of this changes behaviour.

### P3-3. The description of `--config` in the help is compared by no test

- Where: `crates/pero/src/main.rs:40-41`; `crates/pero/src/tests.rs:1054-1072` (case 43).
- Reference: `spec.md` section 5.2, WC1.
- What: the text is the one of section 5.2, word for word. WC1, case 43 and the frozen help case ask only for `--config <FILE>`, so another description would pass everything. Judged by reading. P3: a help text, and the least of the three.

## The check

`scripts/check.sh` in the worktree, macOS, ordinary user: exit code 0, last line `==> all checks passed`. 72 lines `test result: ok`, 3 539 tests, no `FAILED` (`target/cr1-233/logs/check-1.log`). In it: the unit tests of the crate `pero` 33 passed; the library of the acceptance crate 8 passed; the target `ops_prune` 93 passed; the target `ops_wire_prune` 47 passed; the target `skeleton` 43 passed. The numbers agree with the developer's report.

`cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: clean (`clippy-linux-1.log`).

The freeze: `git diff --exit-code 02a58df HEAD -- tests/acceptance/` exits with 0. `git diff --stat 02a58df HEAD` lists the six files above.

## The code against the specification

I read `prune.rs` and `main.rs` whole, and `tests.rs` whole, against sections 5 to 7 and 9.

| Statements | Result |
| --- | --- |
| 5.2 | `Cli` and `Commands` are the text of the section, doc comments included |
| 5.3, WC2 to WC9 | `parse` (`main.rs:119`) works in the four steps and their order: the answer of `clap`, with the usage of the command of the arguments added when the exit code is 2 and the rendered text has no line that begins with `Usage: `; then `TWICE` on `config_count(args) > 1`; then `COMMAND` on `!reads_config`; then `STEP`. The three messages are those of the table, made with `Command::error(ErrorKind::ArgumentConflict, …)` on the command that the walk `command_of` finds. `reads_config` names every variant, has no wildcard arm, and carries the comment for task 300 |
| 5.4, 5.5, WS1 to WS5, WX1 to WX5 | `settings`, `home`, `context` and the two functions `run` are the text of the sections. The real `run` is the six lines of 5.5 and nothing else |
| 5.6, 5.7, WO1 to WO6 | Three transparent variants and `TestBuild` under `#[cfg(test)]`. A wrong usage leaves through `clap::Error::exit` with 2; an error of `run` is one line `pero: <chain>` on standard error and the exit code 1 |
| WR1 to WR5 | The crate removes, creates and writes nothing for the command. One call of the cleanup, behind the gate. `main` parses before the clock is created (`main.rs:235-239`, `:253`) |
| WL1, WL2 | The arm of `prune` (`main.rs:280`) touches no socket, no signal handler, no stub settings and starts nothing. The closure `env` of `command` is built for every command and called only by the arms of `daemon` and `run` |
| WO4 | No `log` call in `pero-ops`, `pero-config`, `pero-state`, `pero-platform` and `pero-contracts`; in the crate `pero` only `daemon.rs` and `engine.rs` have them, which the command does not reach. The frozen cases hold standard error to nothing, or to the one line of the error, for every call that is no wrong usage |
| WW1 to WW6 | Two dependencies, each `workspace = true` and in `[workspace.dependencies]`; two lines in the entry of `pero` of `Cargo.lock`, no `[[package]]`. Every name of `pero_ops` is written with its path. No `CARGO_BIN_EXE`. `std::env` for this command: `prune.rs:83` alone |

The two readings that the developer records in `notes.md` are right: the specification says “its text has no line that begins with `Usage: `”, which is what the code asks of the rendered text; and for a command line that `clap` accepted and that passed `TWICE`, `cli.config.is_some()` is “`--config` given”.

The rules of `CLAUDE.md`: no `unwrap`, `expect` or `panic` outside the tests; `CommandError` is typed, with `thiserror`; nothing is printed but the one line of `main` and what the cleanup writes to the writer it is given; `clap` with derive, and only this crate parses; time comes from the clock once (`clock.now()`, `main.rs:280`); no `unsafe`; no new package. No design rule is touched: the command is the cleanup of 230 behind its own checks, and the binary knows no file layout for it.

The unit tests wait for nothing (the future of case 74 is polled once), open no socket, start no process, read no variable of their process and write only below a `tempfile::TempDir`.

## The gate (WR5, assumption A9)

What I found in the code:

- The text `pero_ops::prune` stands once below `crates/pero`, at `prune.rs:87`, inside `run` under `#[cfg(not(test))]` (line 77). No `use pero_ops`, no function taken as a value, no second caller. The crate has no library target: no `src/lib.rs`, no `[lib]`, and `crates/pero/tests/` holds one shell fixture.
- The twin under `#[cfg(test)]` (line 92) has the same name and signature and is `Err(CommandError::TestBuild)` alone. The two builds differ in the body of this one function and in the variant `TestBuild`; `settings`, `home`, `context`, `parse` and `command` are the same code in both.
- So a unit test of the crate that goes through `run`, `command` or `prune::run` reaches no cleanup, whatever its environment holds. Case 74 calls both ways with `step: true`.
- The twin hides nothing that a frozen test should see. The frozen tests start the binary that `pero_exe()` builds, which is not a test build, so they run the real function; every fault I seeded into its six lines was caught by them (below). What the unit tests cannot see is exactly those six lines, and that is the design.
- In the workspace, the cleanup is called in the process of a test only by the tests of 230 (`pero-ops` and the target `ops_prune`), on roots of their own temporary folders. This task changes none of them.

Faults of the gate, judged by reading only and never built, as the safety rule of this task asks:

| Fault | What catches it |
| --- | --- |
| `#[cfg(not(test))]` taken off the real `run` | A test build does not compile: two functions `run`. Case 67 fails on the text as well |
| The attribute and the twin both removed | Case 67 fails. Case 74 fails with `StepVars` in the place of `TestBuild`; it runs the real function then, which stops at the step variable that is not set, unless the environment of `cargo test` holds `PERO_VAR_PRUNE_DATA_ROOT`. That rest is the one WT7 names |
| The call moved into the function under `#[cfg(test)]` | Case 67: the call must stand between the gated line and its `}` |
| A second call in `main.rs` | Case 67: the text stands once |
| The function taken as a value in a test | Nothing. The stated limit of F20; the code does not do it |

## The environment

What the process reads for this command:

- `PERO_TEST_CLOCK`, by `pero_platform::clock_from_env()`, as for every command.
- One list, `std::env::vars_os()` at `prune.rs:83`, read once. Everything else is taken from that list by functions that are given it.

Without `--step`: `pero_config::Environment::new` keeps `PERO_CONFIG`, `HOME` and the names that begin with `PERO_DAEMON_`; the last pair of a name counts and an empty value is not set. `Config::load` resolves a setting as the built-in default below the folder of `HOME`, then the main file, then the variable `PERO_DAEMON_…`; the file is the one of `--config`, otherwise the one of `PERO_CONFIG`, otherwise none; a `PERO_DAEMON_` name that names no setting is an error. This is the order of the design rule “Settings” and of WS1. The variables `PERO_VAR_PRUNE_…` change nothing (WS2).

With `--step`: `from_step` keeps the names that begin with `PERO_VAR_PRUNE_`. The option, `PERO_CONFIG` and the `PERO_DAEMON_` variables are not looked at, and there is no fallback in either direction (WS3, WR2).

In both modes the home folder of the context is `home(&vars)` of the same list (WX4), by the rule of `Environment`: the last pair named `HOME`, valid UTF-8, not empty. `std::env::var_os("HOME")` is not called. Nothing else of the environment reaches the settings or the context.

## `--config`

- The option is global, long only, with one value; `--config=<FILE>` is the same. No alias, no abbreviation (`infer_long_args` is not set), no argument type of the binary allows a value that begins with a hyphen, so the count of `config_count` is exact, as section 5.3 says.
- With `daemon`, `run` and `wrapper` (A1) the answer is `COMMAND`: `error: the argument '--config <FILE>' cannot be used with the command '<name>': the command reads no configuration file`, the usage of that command, the hint of `clap`, on standard error, exit code 2. The refusal sits in `parse`, so it comes before the clock, before any variable is read and before any file is opened.
- What changed for the other commands, and nothing more: their usage lines show `[OPTIONS]` and their helps list the option; with the option they answer `COMMAND` where they answered the unknown argument of `clap` before, both with the exit code 2. The list of unchanged answers in the unit tests still compares each with `Cli::try_parse_from`. The skeleton tests of 020 pass (43), and so does every other frozen test of the workspace.
- The helps of `daemon` and `run` now offer an option that these commands refuse until 300 gives them the configuration. That follows from A1, which the design reviews accepted; it is in the notes for 300 and is no finding here.

## The unit tests, and the seeded faults

The thirteen unit cases (38 to 49 and 74) are the rows of `test-cases.md`, and each tests what its name says. They call `parse`, `config_count`, `reads_config`, `prune::settings`, `prune::home`, `prune::context` and, in case 74, the twin.

How the faults were run: in a scratch copy of the workspace under `target/cr1-233/ws`, built into `target/cr1-233/build`, with the decoy `HOME=…/target/cr1-233/home` set for the one command, and only through the frozen target `ops_wire_prune`, so every start of the binary went through `PruneSandbox`. No fault touched the gate. The unchanged copy passes 47 of 47 (`mut-00-baseline.log`), and again after the last fault was taken out (`mut-99-restored.log`). The decoy home stayed empty.

I ran no unit test against a fault. Rule 5 of the safety rule lets the other faults run “only through the frozen tests with the sandbox”, and `cargo test -p pero` runs in my own environment. The column “Unit tests” is judged by reading.

| Fault | Where | Frozen target | Unit tests, by reading |
| --- | --- | --- | --- |
| M01: no home folder in the context, `context(now, None)` | `prune.rs:85` | Caught: case 30 | Not visible, the real `run` |
| M02: a `BufWriter` in front of standard output | `prune.rs:86` | Caught: case 33 | Not visible |
| M03: the option not handed on, `settings(args.step, None, &vars)` | `prune.rs:84` | Caught: 21 cases; every error names a root inside its sandbox | Not visible |
| M04: the result of the cleanup dropped | `prune.rs:87` | Caught: cases 28 to 33 and 36 | Not visible |
| M15: the flag `--step` ignored, `settings(false, …)` | `prune.rs:84` | Caught: cases 17 to 22, 30 and 66 | Not visible |
| M18: `std::env::vars()` in the place of `vars_os()` | `prune.rs:83` | Caught: cases 17 and 22, the process panics | Not visible |
| M08: no `STEP` | `main.rs:149` | Caught: case 4 | Caught: case 42 |
| M09: no `TWICE` | `main.rs:134` | Caught: case 5 | Caught: case 40 |
| M11: the usage added only to a value that a parser refused | `main.rs:126` | Caught: case 3 | Caught: case 39 |
| M05: the pairs reversed for `from_step` | `prune.rs:37` | Passes | **Passes.** P3-1 |
| M06: the pairs reversed for `Environment::new` | `prune.rs:39` | Passes | Caught: case 44 (f) |
| M07: `home` takes the first pair named `HOME` | `prune.rs:47` | Passes | Caught: case 47 |
| M10: no `COMMAND` | `main.rs:141` | Passes | Caught: case 41 |
| M12: the walk does not pass over the value of `--config` | `main.rs:171` | Passes | Caught: cases 40, 41 and 43 |
| M14: `config_count` counts behind `--` | `main.rs:209` | Passes | Caught: case 40 |

M05 to M07 were built into one binary and M10, M12 and M14 into another; each binary passed 47 of 47 (`mut-05-06-07-order-of-pairs.log`, `mut-10-12-14-parse-unit-only.log`). The frozen tests cannot see M05 to M07 because the helper gives each name once. They have no case for WC5 on purpose (`test-cases.md`: task 300 lifts the refusal for `daemon` and `run`, and a frozen test would stand in its way), so M10 is held by the unit case 41 alone. M12 changes only which usage line a refusal shows, and the frozen cases of a wrong usage ask for the exit code 2, an empty standard output, the message and the word `Usage`, not for the line of the command; M14 shows only in a command line with `--`, which no frozen case has. The unit cases 40 to 43 compare those lines. One fault survives every test, M05. It is not significant, as P3-1 argues.

That a wrong usage of the binary comes before the clock (WC8) is held by two tests together: the unit cases 40 to 42 find the three refusals in `parse`, and the frozen case 6 fails when the clock is created before `parse`.

## The notes of the design

- F20. The code does not change the picture: no library target, no `use pero_ops`, the cleanup is nowhere taken as a value, and no unit test calls a function of `pero-ops` that cleans. The limit stays a limit of the scan, for 300, 162 and 232 to keep.
- F23 and T3. The binary has one global option with a value, `--config`, no alias of a command and no inferred prefixes, which is what `is_cleanup` of the helper mirrors. Nothing to add for 300 beyond the notes that exist.
- F31. `notes.md` says the order was kept. One commit cannot show it; the end state is the right one, and case 67 passes.
- F26 to F33 and T1 to T5 stay as they are on the board. The code closes none and opens none.

## What was run

All in the worktree, as an ordinary user, on macOS, one command per call. The `pero` binary was never started by hand.

| Command | Result |
| --- | --- |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67`, first | 1 passed, 46 filtered out |
| `scripts/check.sh` | Green: 72 result lines, 3 539 tests |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Clean |
| `git diff --exit-code 02a58df HEAD -- tests/acceptance/` | Exit code 0 |
| The frozen target on the scratch copy, with the decoy home: unchanged, eleven builds with faults, unchanged again | 47 of 47 twice; the faults as in the table |
| Searches with `git grep` and `grep` below `crates/` and `tests/acceptance/` | As quoted above |

Not run by me, and by nobody yet: anything on Linux but the linter, anything as root, the binary by hand, the unit tests against a fault.

## Safety

`ls -d ~/.pero` says `No such file or directory` at the start, after the check and at the end. No variable `PERO_…` was exported; `HOME` and `TMPDIR` of my shell were left alone, and the decoy home was set on the one command line of each scratch run. No file of the worktree's source tree was changed by me; `git status --porcelain` was empty before this file was written. No process of mine is left (`pgrep -fl cr1-233`).

## Leftovers

Nothing was removed with `rm`. All of it is in the worktree, ignored by git, below `target/cr1-233/`:

- `logs/` (about 0.6 MB): `case67-1.log`, `check-1.log`, `clippy-linux-1.log`, `mut-00-baseline.log` to `mut-18-…log`, `mut-99-restored.log`.
- `ws/` (8.6 MB): the scratch copy of the workspace, without `.git`, `tasks`, `docs`, `target` and `node_modules`. Its files equal those of the worktree again (`diff -rq` of `crates` prints nothing).
- `build/` (1.5 GB): the build output of the scratch copy. `cargo clean --target-dir` on it was refused: `missing or invalid CACHEDIR.TAG file`, because I had made the folder before cargo used it. I did not try another way. The `pero` binary in it is built from the unchanged source; the last binary with a fault was replaced by the last run.
- `home/` and `mutants/`: two empty folders.

`target/` of the worktree has no `CACHEDIR.TAG` either, so `cargo clean` there may be refused in the same way; the removal of the worktree takes everything.

## For the person to decide

1. Whether the unit tests of the crate `pero` may be run against a fault that leaves the gate alone, in a scratch copy with a decoy home. I read rule 5 as “no”, so six entries of the table rest on reading.
2. P3-1 to P3-3 go to the backlog; P3-1 is one assertion in case 46 and could ride with task 300, which edits the same file.
3. The 1.5 GB under `target/cr1-233/build` go with the worktree, or by hand earlier.
