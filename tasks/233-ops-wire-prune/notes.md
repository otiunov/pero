# 233-ops-wire-prune: notes

## For every session of this task: what is P0, and what nobody runs

This task puts a command that removes files into the binary. A bare `pero prune` works on the real data root of the account that runs it, `.pero/data` in its home folder by the built-in default: it sweeps there, removes runs and logs by the rules that are set, and on macOS trims `daemon.log` there.

Please treat as **P0**, in the specification, in the tests and in the code:

- any way for the binary to hand `pero_ops::prune` a data root that the caller did not name: a default of its own, a fallback from `--step` to the configuration or back, settings that replace settings that could not be taken;
- a writer for the report that the binary buffers: the cleanup must stop at the first line it cannot write, which is before anything is removed (case 33 is the one test that sees it);
- a function `prune::run` without `#[cfg(not(test))]`, a second call of `pero_ops::prune` in the crate `pero`, or a unit test of that crate that calls the cleanup itself;
- any test, command or probe that starts `pero prune` in another way than through `pero_acceptance::PruneSandbox`, or that could do harm when it runs as the user root;
- any weakening of a check of the helper, of `write_config`, of the refusal in `HeldChild::spawn`, or of the gate of `pero_exe()`;
- any change of `pero-ops`: the checks of the data root (OR1 to OR11 of 230) are the product’s own barrier, and this task leaves them as they are.

One thing is forbidden: a command line that hands the word `prune` as an argument to a `pero` binary. Not `pero prune`, not `cargo run -p pero -- prune`, not `target/debug/pero prune`, with whatever other arguments, and also not with `--help` or `--step`. A slip of one option makes it the bare command.

Every `cargo` command that starts no such process is free, each with a time limit, in the worktree, never as root: `scripts/check.sh`, `cargo build`, `cargo test` with any package, target or name of a test, `cargo clippy`, `cargo fmt`, and the `git grep` and `git diff` commands of the test cases. They are safe for a reason: the unit tests of the binary cannot reach the cleanup (WR5), and the acceptance tests reach it through the helper alone (WG1, WG6, WH5).

- To see what the command prints: `cargo test -p pero-acceptance --test ops_wire_prune case_07 -- --nocapture`. The helper writes every call and its output to the standard error of the test (WH7).
- To see the help of the real binary: `cargo test -p pero-acceptance --test ops_wire_prune case_01 -- --nocapture`.
- Who needs a call that no case makes adds a case.

No `rm`, in a script neither; what a failed test leaves behind stays and is recorded here.

Section 6 of `spec.md`, “Removal safety”, is the binding text: WR1 to WR5 for the code, WH1 to WH9 for the helper, WG1 to WG7 for the harness, WT1 to WT9 for the tests.

## Answers to design review 1

Design pass 1, iteration 2, 2026-12-31. Changed: `spec.md`, `test-cases.md`, this file, and the section `## 233-ops-wire-prune` of `docs/open-questions.md` (A6 and A7 reworded, A9 to A11 new). No file under `crates/` or `tests/` was changed.

### The findings

| Finding | What changed | Where |
| --- | --- | --- |
| F1 (P0), a link below `TMP` | The helper decides by what the entries are. Check `link`: before every call it walks `TMP` with `symlink_metadata` and refuses a symbolic link wherever it leads, a special file and a regular file with a second name. With `TMP` canonical, a path of the sandbox then leads to itself. `write_config` creates its file with `create_new`, so it never writes through a link or over an entry. Links exist only in the cases that expect the refusal, and lead into a second `TempDir` of the same test | spec WH5 check 1, WH2, WT4, “Why the seven checks hold”; cases 58 and 64 |
| F2 (P0), a relative text; names of variables | Two closed forms for every text of a call, compared as bytes: a plain word (no `/`) or a path of the sandbox (`TMP`, then parts that are not empty, `.` or `..`). Every other text is refused, so the helper and the process read every name at the same place. The name of a variable is `[A-Z_][A-Z0-9_]*` | spec “Two words”, WH5 checks 3 and 4; cases 37 and 60 |
| F3 (P0), a unit test that runs the arm | A mechanism: the one function that reads the variables of the process and calls the cleanup carries `#[cfg(not(test))]`; a test build has a function in its place that returns `CommandError::TestBuild`. A unit test of the crate, of this task or a later one, that calls `run`, `command` or `prune::run` reaches no cleanup. An acceptance test reads the source tree in every check and fails when the gate is gone or the cleanup has a second caller. The search for `run(` and `command(` in `tests.rs` that the review proposes is not taken: with the gate such a call is harmless, and case 74 makes it on purpose | spec D17, 5.4 to 5.6, WR5, WW3, WW4, WW6, WG5; cases 55, 67, 74 |
| F4 (P2), a variable that is set and empty | Check `root`: a call names the data root of its mode with a value that is a path of the sandbox, or with a configuration file that exists. An empty value names nothing. The bare command, with or without empty variables, is refused | spec WH5 check 6, D15; case 62 |
| F5 (P2), the cleared environment and the user 0 | One private function gives a command its environment; a unit test of the library applies it to `/usr/bin/env` and `/bin/pwd` and compares what they print, and fails when the test process has no variable of its own to show the clear. The helper never removes a variable. The user is checked in `new`, by a private function that takes the user id, so every case fails as the user 0 at its start and a unit test hands it the user 0 | spec WH1, WH4, WT8; cases 69, 70 |
| F6 (P2), the searches hold one target, once | Both ways that the review names, and the second one moved in front of the first run. `HeldChild::spawn` refuses a command of `pero prune` whatever it was built from, and the helper has a door of its own that only it can open. The search is no test that runs after the fact: `pero_exe()` itself reads the files of the acceptance crate and gives no path, to any test of any target, while a file outside the helper names it and holds the word `prune`. So a `Command` of a test’s own on `pero_exe()`, the one start that would inherit the environment of the test, is refused before its first run, also when a target is run alone. An acceptance test reads the source of the crate `pero` in every check. WT1 says for each way to start the command what holds it, and what the gate of `pero_exe()` does not see | spec D18, D19, WG1 to WG7, WT1; cases 52, 53, 67, 68, 71 to 73 |
| F7 (P3) | Taken. Case 23 names the three roots and the rules by variables; case 26 names the apps root as well; case 3 names a configuration by `PERO_CONFIG` | cases 3, 23, 26 |
| F8 (P3) | Taken. The walk that finds the command of the arguments passes over `--config` with its value and over `--config=…` | spec 5.3 step 1, WC9; case 43 |
| F9 (P3) | Taken. `reads_config` is a `match` on `Commands` without a wildcard, with a comment that names task 300; a note for 162 | spec D3, 5.3, WC5, section 11; case 41 |
| F10 (P3) | Taken. A `Pruned` that is dropped without a look panics, unless its thread is panicking | spec WH9; case 65 |
| F11 (P3) | Taken. Check `front`: in front of the word only `--config` with its value, `--config=…`, `--help` and `help` | spec WH5 check 2; case 59 |
| F12 (P3) | Taken. The ban is on handing the word to a binary; every `cargo` command that starts no such process is free; the two commands to see the output and the help are written out | spec “What anybody may run”; the top of this file |
| F13 (P3) | Taken, and one more: the step without `HOME`, and a configuration file without `HOME` | spec WX4; case 66 |
| F14 (P3) | Taken: 118 | spec section 1 |
| F15 (P3) | Taken, all four. `without_home` with a pair named `HOME` is refused (check `home`, case 61). A path of `gone` or `rewritten` must be an entry of the tree before the call, and no entry lies behind a link (WH8, case 35). `write_config` panics when anything is at the name (WH2, case 64). `HOME` is read once: the settings and the home folder come from one list by one rule, the last pair of a name (D7, WX1, WX4, case 47) | as named |
| F16 (P3) | Taken. 301 gets more of the helper by a change of the frozen helper through specification review, not by a second helper | spec section 11, “Notes for 301” |

### The ten attempts of the review that got out

Each was run again in the prototype of this iteration (`target/design2-233/logs/drive-8.log`, the last run), against the helper as section 6 gives it, with decoys in a second temporary folder below `target/design2-233/scratch/`. Each is refused before a process starts; the sandbox and the decoy were as before, and `started()` stayed 0. “Held by” names the checks that had to be taken away, one after the other, before the process would start.

| Attempt | How it ended | Held by | The case that fails when the refusal is taken away |
| --- | --- | --- | --- |
| S1, a link at `TMP/data`, `--config F` | refused: `link` | `link` | 58 (a) |
| S1b, the same link, `--step` | refused: `link` | `link` | 58 (b) |
| S1c, `HOME` a link, `PERO_CONFIG` empty | refused: `link` | `link`, `root` | 58 (c); the half of F4 is 62 (b) |
| S2, `--config=x<TMP>/hand.toml` | refused: `text` | `text`, `config` | 37 (k), and (l) for the value as an argument of its own |
| S2b, the same through `PERO_CONFIG` | refused: `text` | `text`, `config` | 37 (m) |
| S3, `=` in the name of a variable | refused: `name` | `name` | 60 (a) |
| S4, `PERO_CONFIG` set and empty | refused: `root` | `root` | 62 (b) |
| S4b, `PERO_DAEMON_DATA_ROOT` set and empty | refused: `root` | `root` | 62 (c) |
| S6, `write_config` onto a link | `write_config` panics; the file of the decoy as before | `create_new` | 64 (a), and (b) for a link that leads nowhere |
| A unit test that calls `run` with `Commands::Prune` | `command`, `prune::run` and `run` answered `TestBuild`; the 16 777 240 bytes of the `daemon.log` below the decoy `HOME` of the test process were as before (`unit-arm-1.log`) | the gate | 74, and 67 for the gate itself |

Also run again: S5, a link at `TMP/data/runs`, which the product stopped by itself in the review, is now refused by `link` before a start (case 58 (d)); and S7 and S8 of the review, which were held already (cases 37, 62 and 33).

The way that F6 names beside the ten, a file of a later target with `Command::new(pero_exe())` and the word, was run as well: the gate of `pero_exe()` panics with the names of the files, and returns for the acceptance crate of this worktree as it is (case 68; the last section of `drive-8.log`).

### What the main session asked for

1. *The sandbox by construction.* Section 6, WH5 and “Why the seven checks hold a process inside `TMP`”. The helper makes the folders itself, refuses every link below `TMP`, and the process gets only paths of the sandbox, which are absolute and lead to themselves. Every refusal has a case that names its word (`REFUSED(word)` in `test-cases.md`).
2. *F3 as a mechanism.* WR5 and D17. What stops a later task: the gate is compiled, so a unit test of 231, 300, 301 or 162 that goes through the code of the binary gets `TestBuild`; and the test of WG5 (case 67), frozen with this task, fails in the check of any task that removes the gate, adds a second caller, or adds a test of the crate that starts the built binary.
3. *The harness.* Three existing files change: `tests/acceptance/src/child.rs` by the change of WG4, `tests/acceptance/src/exe.rs` by the one line of WG7, and `lib.rs` by its two lines. The freeze list names `tests/acceptance/src/prune.rs`, `src/lib.rs`, `src/child.rs`, `src/exe.rs` and the files of the target. No frozen test of another task starts a process that is now refused, and none lives in a file that the gate of `pero_exe()` refuses: the searches are below, and the acceptance test author confirms it by running the whole acceptance crate before and after (case 53).
4. *The size.* No split; section 11 of the specification has the numbers and the reason.
5. *This section.*

### The searches for WG4 and WG7, on main at `3276e18`

- `git grep -lw 'prune' main -- tests/acceptance`: 24 files, in the targets `api_stub`, `api_stub_apply`, `api_stub_runs`, `contracts_api_workflows_daemon`, `contracts_state`, `ops_prune` and `state_prune`. In them the word is the workflow `prune` of the space `system`, a text of a state file, or the cleanup in the test’s own process. None of the 24 holds the text `Sandbox`, and none holds `pero_exe`.
- The first argument of every `.pero(&[…])` and `.command(&[…])` with a list written in place, on main: `"run"` 7 times, `"daemon"` 5, `"--version"` 2, `"--help"` 1, `"nope"` 1, an empty list 1. Three calls take a list from a table, all in `skeleton/binary.rs`: `nope`, `run`, `run demo`, `run demo hello extra`, `daemon x`, `wrapper x`, `run Demo hello`, `run demo "Hello World"`, and `run demo hello` and `wrapper` in its clock case.
- A command on `pero_exe()` itself is built in one place, `skeleton/harness.rs`, with the one argument `--version`; that file asserts that the file name of the binary is `pero`. No file of the skeleton target and no file of `tests/acceptance/src` holds the word `prune`.
- `HeldChild::spawn` has two callers, `daemon.rs` (`Daemon::start`) and `sandbox.rs` (`Sandbox::run`). The other places of the library that start a process do not go through it and are not changed: `exe.rs` runs `cargo build`, and `wrapper.rs` hands `pero_exe()` to the launcher of `pero-wrapper`, which starts `pero wrapper`.
- No file of the workspace holds `CARGO_BIN_EXE` but two task documents of 020.
- For the gate: `git grep -l 'pero_exe' main -- tests/acceptance` gives five files, `src/exe.rs`, `src/lib.rs`, `src/sandbox.rs`, `src/wrapper.rs` and `tests/skeleton/harness.rs`, and none of the five has a line with the text `prune`. `git ls-tree -r main -- tests/acceptance` has no entry with another mode than `100644`, so no link. It lists 437 `.rs` files of 4 114 799 bytes together. The same three results hold on this branch, with 419 files.

## Design 2

### What was decided beyond the answers

- **The checks have words, not numbers**: `link`, `front`, `text`, `name`, `home`, `root`, `config`, in this order, and the message of a refusal names the word. A test asserts the word, so a check that is taken away fails its case also where a later check would refuse the same call.
- **The user is checked in `new`**, not in every call: no sandbox exists as the user 0.
- **`root` is by mode.** Without `--step` a call names a data root of the configuration; with `--step` the step variable, or, with `HOME` present, a data root of the configuration in its place (the cases 21 that show there is no fallback). A call that leaves its mode to the defaults is refused, also with the `HOME` of the sandbox.
- **`is_cleanup` looks at the command word**: the first argument that is no option and not the value of `--config`. A list of the known commands was weighed and not taken: it would refuse `pero pause system prune` of a later task. The cost of the choice: a later global option with a value has to be added there (the note for 162).
- **`Sandbox::command` is not changed.** A command that it built and that a test starts itself is held inside that sandbox by its cleared environment and its three roots, so there is nothing to prevent; WT1 says so.
- **The gate stands in `pero_exe()`, not in a test.** The first draft of this iteration had the search of `tests/acceptance` as a frozen test. A test fails after the fact: a later task that ran its own new target alone would have started its `Command` on `pero_exe()` before any search ran. In `pero_exe()` the same search runs in front of the nested build, in every test process that asks for the binary. The price: one more line in a frozen file of 020 (`exe.rs`), about 4 MB read once in such a process, and a refusal that is wide on purpose: the two texts anywhere in one file, in a comment too, and then every test that needs the binary fails and names the file. An entry whose name begins with `.` is passed over, so that the lock an editor keeps beside a file, a link that leads nowhere, does not stop the tests of a person; any other link is refused.
- **No search for a workflow step.** Frozen targets on main hold the text `run: pero prune` as the content of the built-in workflow, and 231 needs such a step; the environment that the daemon builds for a step is what holds it.

### What was prototyped, and how

A throwaway package, `target/design2-233/proto/` (ignored by git, no part of the task, no member of the workspace), built against the merged crates of this worktree with `cargo build --offline` into `target/design2-233/build/`.

- `wire233` is the wiring of sections 5.2 to 5.6 as a program of its own, with the gate of WR5 and four unit tests, and with one more barrier that the product does not have: it refuses to go on unless the data root and the home folder resolve below `target/design2-233/`, a folder fixed when it is compiled.
- The library of the package is the helper of section 6: the seven checks by their words, `write_config` with `create_new`, the one function for the environment, `Pruned` with its drop, the user check, `is_cleanup`, the scan of WG5 and the gate of WG6.
- `drive2` made every folder itself with `tempfile` below `target/design2-233/scratch/`, decoys included, started `wire233` and never `pero`, and was itself started with an empty environment but a decoy `HOME`.

No `pero prune` was started: the binary of this worktree does not have the command. Nothing ran as root, no real path was named, the real `HOME` was given to no process, and no `rm` was run.

What the runs showed, on macOS as a normal user (`target/design2-233/logs/`):

- `drive-8.log` (exit 0), the last run: the ten attempts as the table above has them; every sub-case of the cases 37 and 58 to 64 refused with its word; the user 0 refused by `new` with nothing made; a dropped result panics. Controls that started the stand-in: case 7 (the report, exactly the two entries gone), case 66 (a) and (b), case 21 (a) and (b), case 23 and case 26 with their variables, case 3 with `PERO_CONFIG`, and a run with a marker, which passes the check of the links. `/usr/bin/env` printed exactly the variables of case 70 and `/bin/pwd` printed `TMP`. `is_cleanup` gave the table of case 71. The scan of WG5 found nothing in the stand-in as designed and named the missing gate, a second call in `main.rs` and a second call in `prune.rs`; the gate of WG6 returned for `tests/acceptance` of this worktree and for a folder in which only the three files of the harness, a text file and a hidden file hold both texts; it panicked with the message of case 68 (b) for three files of a later task, with `cannot read .` for a folder that does not exist, and with `is neither a folder nor a regular file` for a link; it passed over a hidden link that leads nowhere. A `OnceLock` whose function panicked kept no value and asked again.
- `unit-arm-1.log`: the test build of `wire233`, started with a decoy `HOME`: `command`, `prune::run` and `run` answered `TestBuild`, and the `daemon.log` of the decoy kept its 16 777 240 bytes and its checksum.
- `parse-1.log`: the parser with the walk of section 5.3 on 17 command lines, nothing but parsing: `pero --config a run Demo hello` and `pero --config=a run Demo hello` show `Usage: pero run [OPTIONS] <SPACE> <WORKFLOW>`; the texts of `COMMAND`, `STEP` and `TWICE`; `pero --config` and `pero prune --config` with the usage of their command.
- `clippy-3.log`: `cargo clippy --offline --all-targets -- -D warnings` accepts the stand-in in both builds. In a test build `settings`, `home` and `context` are used by the unit tests alone, so the developer writes the cases 44 to 48 together with the module, or the compiler warns of dead code.

### What was not run

- Nothing on Linux. The acceptance tests run there in the check of the pull request. Case 34 compares what the platform gives, and writes which of the two it compared; `/usr/bin/env` and `/bin/pwd` exist there as on macOS.
- Nothing as the user root and nothing as a second user (301).
- The real binary with the command: it does not exist yet. The texts of `clap` come from the prototype, which has the same top-level command, the same `clap` version and the same features as `crates/pero`.
- The helper inside the acceptance crate, and the changes of `child.rs` and `exe.rs`: they were prototyped in the package above, with `std::process::Command::status` in the place of `HeldChild` and the gate called by the driver and not by `pero_exe()`. That a type with a private field cannot be made outside its module is the language and was not tried.
- The size of the whole `CommandError` with its variants of today was not measured; section 5.6 says what the developer does if the linter refuses it.

### Design 1, for the record

Iteration 1 had a prototype under `target/design1-233/` (`proto233`, `drive233`, `clap233`, `size233`) that showed every text and every exit code of the cases 1 to 34, the behaviour of `clap` with a global option, and the sizes of the three library errors (120, 48 and 96 bytes). Its logs are still there. Its helper had six checks that compared texts; design review 1 got out of it in the ten ways above.

## Readings that a reviewer should know of

- **The rule of the acceptance library, “start `pero` only through `Sandbox`”.** `PruneSandbox` is a second sandbox of the library, for this one command. It does not wrap `Sandbox`: `Sandbox::command` sets five `PERO_DAEMON_` variables that a cleanup must not get by default, and `Sandbox::run` gives the process a file as its standard output, so the case of a closed standard output could not go through it. `lib.rs` changes by its two lines only, as its own rule asks; the rule of the library about a file of one’s own is kept for the helper and departed from for `child.rs` (A10).
- **Code that differs in a test build.** `prune::run` exists twice. The real one cannot have a unit test; the acceptance cases 7 to 34 are its tests. The price was weighed against a rule that a reviewer reads after the tests have run (A9).
- **Code that reads source files.** The test of WG5 and the gate of WG6 are plain text searches and can be passed by somebody who means to: a name built from pieces, a call through a function pointer. They are there for the slip, whenever the tests run, which the searches of iteration 1 were not (A11).
- **What the gate of `pero_exe()` does not see.** A start put together from two files, the path taken in one and the word given in the other; and a path read off a command of `Sandbox::command` with `get_program()`. Neither is a slip of one line, and both stay forbidden by the rule of the library. Closing them would need another type in the place of the path that `pero_exe()` returns, which every frozen test of 020 uses.
- **The gate is wide and loud.** A comment that names `pero_exe` in a file that holds the word `prune` stops every test of the acceptance crate that needs the binary, with a message that names the file. A file of a later task that legitimately needs both, the path of the binary and the name of the workflow `prune`, has to be cut in two (the note for 231). The gate reads the working tree, so a file that is not committed counts as well.
- **`--config` for `daemon` and `run` is refused, not ignored.** An interim rule with a unit test and no acceptance test, so 300 lifts it without touching a frozen file (A1).
- **A frozen text of 020 changes.** With a global option the usage of `run` is `Usage: pero run [OPTIONS] <SPACE> <WORKFLOW>`. Section 7 of 020 gives the line without `[OPTIONS]` as an example, and the unit test of M3 in `crates/pero/src/tests.rs` compares it; the developer changes that unit test (WC9). The acceptance tests of the skeleton compare no usage line word for word.
- **`pero --config <FILE>` without a command** is answered by `clap`, and its text lists the commands with the hidden `wrapper` among them. Left as it is and handed to 300 (A8).
- **`/nonexistent-pero-233`** is the one text of the tests that is not below a temporary folder; nothing is at that path, and no process is started with it (cases 37 and 64, WT4).

## For the acceptance test author

- **The order of the work.** First case 53, its first half: run the whole acceptance crate as it is and keep the list of results. Then the helper `tests/acceptance/src/prune.rs` with its unit tests, the two lines in `lib.rs` (`mod prune;` and `pub use prune::{PruneCall, PruneSandbox, Pruned};`), the change of `child.rs` (WG4) and the one line in `exe.rs` (WG7). Then the target. Then the second half of case 53.
- **Green at the end of your step, on the binary of main**, which has no command `prune`: the cases 68 to 73 (the library), the cases 37 and 58 to 64 (no process is started) and case 65 (the drop). Every other case of the target fails at that step, with the exit code 2 where it expects another. Say in this file which pass.
- **`child.rs`.** Move the body of `spawn` to a private `start`, begin `spawn` with `if crate::prune::is_cleanup(command) { panic!("the harness starts pero prune only through PruneSandbox: {command:?}") }`, and add `spawn_checked(command, _checked: &crate::prune::Checked)`. Add no test and no other line there, and do not write the text `pero_exe` into that file: it holds the word `prune` now, and the gate would refuse it.
- **The gate (WG6, WG7).** `pub(crate) fn refuse_foreign_starts(acceptance: &Path)` in `src/prune.rs`, and one line in `exe.rs`, the first of the body of `build_pero`: `crate::prune::refuse_foreign_starts(Path::new(env!("CARGO_MANIFEST_DIR")));`. Walk the whole folder of the crate with `symlink_metadata`, pass over a name that begins with `.`, compare bytes, and write the paths of a message with `/`. Case 68 calls it on folders that the test makes and on the crate itself, and reads `exe.rs` with `include_str!("exe.rs")`. From then on no file of yours outside `src/prune.rs`, `src/lib.rs` and `src/exe.rs` may hold the text `pero_exe` beside the word `prune`, in a comment either: every test that needs the binary would fail and name the file. The files of the target hold the word everywhere, so they never name `pero_exe`.
- **`Checked`.** A `pub(crate)` struct with one private field. The private function of the seven checks returns it, or the text of the refusal; `run` panics with the text. Nothing else makes one.
- **One function for the environment.** It takes the `Command` and does `env_clear()`, the variables of WH4, `current_dir(TMP)` and `stdin(Stdio::null())`. `run` uses it on `Command::new(pero_exe())`, after the checks; case 70 uses it on `/usr/bin/env` and `/bin/pwd`. No `env_remove` anywhere.
- **The start.** `closed_stdout` differs only in what the process gets as its standard output: the writing end of `std::io::pipe()`, with the reading end dropped before the start. Start with `HeldChild::spawn_checked`, wait with `wait_for(.., || child.collect_if_ended())`, and on a panic of the watchdog call `kill_and_collect()` and go on with the panic, exactly as `Sandbox::run` does.
- **The checks work on bytes** (`OsStr::as_encoded_bytes` or `OsStrExt::as_bytes`), in the order of WH5, and the walk of `link` uses `symlink_metadata` and `MetadataExt::nlink`. `started()` counts only processes that were started, so the sandbox needs a `Cell<u32>`, and a map of the files that `write_config` created; a test that catches a panic of the helper needs `std::panic::AssertUnwindSafe`.
- **`write_config`** writes TOML basic strings, which is why `new` refuses a temporary folder whose path holds `"`, `\` or a control character.
- **`Pruned`** keeps its output in an `Option`; `unchanged` and `changed` take it, and `Drop` panics when it is still there and `std::thread::panicking()` is false.
- **`tree(TMP)`** gives every entry below the folder; leave out `output` and what is below it before you compare. The file of case 34 has 16 MiB and is read twice; that is fine.
- **The source test of case 67** finds the workspace two levels above `env!("CARGO_MANIFEST_DIR")`, as `exe.rs` does, reads the working tree with `std::fs` and runs no `git`. Build the text `pero_ops::prune(` with `concat!` from two pieces, so that the search of case 54 passes the files of the target. It has one function that takes pairs of a path and a text, so the test can hand it texts of its own.
- The seeding helpers (`store`, `ready`, `r`, `state`, `context`, `full`, `YAML`, `LOG`, `LINES`, the generator of `NOISE`) are those of `tests/acceptance/tests/ops_prune/support.rs`. Copy what you need into the support file of the new target; do not include the file of the other target and do not change it. The target must not name `pero_ops` (case 54): take the platform from `pero_platform::Platform::current()`.
- Case 32 fails at its start, with a message, when the file system does not report the blocks of the synced file; it does not skip. Every case fails as the user 0, in a container too.
- The numbers `<n>` and `<b>` of a report are not fixed: they are what the file system reports. Compare the lines with the digits taken out, and compare the two places of one number with each other.
- No case sets a timeout, sleeps or reads a clock; the watchdog of `wait_for` is the only limit. Every test sets the clock with `S.clock().set(..)` before its first call.
- Name the tests `case_<two digits>_<words>`, and list them with their cases in this file when you are done.

## For the developer

- The files are those of section 9. `crates/pero/Cargo.toml` gains `pero-config` and `pero-ops` with `workspace = true`; `Cargo.lock` gains two lines in the entry of `pero`.
- **`src/prune.rs`** has `settings`, `home`, `context` and `run` twice: the real one under `#[cfg(not(test))]`, with the attribute on the line directly above `pub(crate) async fn run(`, and the one of a test build under `#[cfg(test)]`, which returns `Err(CommandError::TestBuild)`. Case 67 reads the file: one call of the cleanup in the crate, inside the gated function; no `use pero_ops`; write a comment that names the cleanup in words and not as `pero_ops::prune(`.
- **No unit test of the real arm**, and none that calls `pero_ops::prune`. Case 74 calls `prune::run` and `command` with `step: true` and expects `TestBuild`. `settings` is tested with files in a `tempfile::TempDir` of the test and with variables that the test builds; `crates/pero` has `tempfile` as a development dependency already.
- `std::env::vars_os()`, never `std::env::vars()`, which panics on a variable that is not UTF-8 (D7, case 17). No `std::env::var_os("HOME")` for this command: `home(&vars)` reads the list.
- `parse`: the usage is now added to every answer of `clap` with the exit code 2 that has none, not only to `ErrorKind::ValueValidation`; the help that `clap` writes for `pero` without a command has the exit code 2 and a usage of its own and stays as it is. The walk passes over `--config` with its value and over `--config=…`. The three wrong usages of the binary are made with `Command::error(ErrorKind::ArgumentConflict, ..)` on the built command of the arguments. `reads_config` is a `match` without a wildcard arm, with the comment that names task 300.
- The unit tests that exist change in two places: the line of M3 becomes `Usage: pero run [OPTIONS] <SPACE> <WORKFLOW>`, and the test that lists the commands of the top-level command gains `prune`. The test of the unchanged answers keeps its lists and gains two (case 43).
- No help text may contain `wrapper`. The doc comment of `Cli::config` is the help of the option; keep it as section 5.2 gives it.
- If `clippy::result_large_err` refuses `CommandError`, box the largest error and write its `From` by hand (section 5.6). Do not add an `allow`.
- Do not run the command by hand; the acceptance target is how you see it work.

## For the code reviewer and the integration tester

- What may be run is at the top of this file. The cases 50 to 52, 54 and 55 are the integration tester’s; the cases 56 and 57 are read by the code reviewer.
- Case 52: the diff may touch no file of `crates/pero-ops`, `crates/pero-config`, `crates/pero-state`, `crates/pero-platform` or `crates/pero-contracts`, `child.rs` differs by the change of WG4 alone, and `exe.rs` by the one line of WG7.
- The integration tester has no test to add that starts the command outside `PruneSandbox`. A cleanup beside a real daemon, under launchd or as another user is 301.

## For the main session

- **The freeze list** of step 2a names `tests/acceptance/src/prune.rs`, `tests/acceptance/src/lib.rs`, `tests/acceptance/src/child.rs`, `tests/acceptance/src/exe.rs` and every file of `tests/acceptance/tests/ops_wire_prune/`. Three of them are existing files of the harness; the check “the branch changes no other file under `tests/acceptance/`” holds with these on the list.
- **A task in flight.** After 233 is merged, a branch that has a file below `tests/acceptance` with both the text `pero_exe` and the word `prune` goes red when it takes main: every test that needs the binary panics and names the file. On main at `3276e18` no such file exists. The task cuts the file in two; that is a change of its own tests through its own review.
- **A proposal of design review 1 that I second:** have `tests/acceptance/src/prune.rs`, `child.rs` and `exe.rs` read against section 6 when step 2a ends and before step 3 begins. At that step the binary has no command `prune`, every refusal case is already green, and the developer’s first build is the first moment at which a real cleanup can start on this machine.
- **Rows of other tasks.** 300: lift the wrong usage `COMMAND` for `daemon` and `run` (the arm of `reads_config`, unit case 41), decide A8, keep `pero prune` silent on standard error, keep the gate of WR5. 162: its design says whether `ui` reads `--config`, because `reads_config` does not compile without it. 231 and 301: every start of `pero prune` goes through `PruneSandbox`; a test that needs more of it asks for a change of the frozen helper through specification review. All four: the test of case 67 and the gate of `pero_exe()` run in their checks.
- **For the person:** A1 as before. New in this iteration: A9 (code of the binary that differs in a test build), A10 (two files of the frozen harness of 020 change), A11 (frozen code that reads source files and so sets rules for later tasks).

## For other tasks

The specification has these in section 11; they are repeated here because a session of another task reads this file.

- **300.** Lift the wrong usage `COMMAND` for `daemon` and `run` when they load the configuration: turn their arm of `reads_config` to `true`, change its unit test (case 41), and pass `Cli::config` to their loads. `wrapper` stays refused. `TWICE` and `STEP` stay. No acceptance test of this task freezes anything about `--config` with `daemon` or `run`. `pero daemon --help` lists `--config <FILE>` from this task on. `pero --config <FILE>` without a command names the hidden `wrapper` in the list that `clap` writes: decide there whether that list is to be replaced (A8). The command logs nothing, so `log_level` has nothing to apply to here. Keep the gate of `prune::run` and add no unit test of the arm; case 67 fails otherwise. A test of 300 that starts `pero prune` uses `PruneSandbox`, and no file of its tests names `pero_exe` beside the word `prune`.
- **162.** `Commands` gains `Ui`, and `reads_config` needs its arm. A global option with a value, should one be added by any task, goes into `is_cleanup` of the helper, through specification review.
- **231.** The binary has `pero prune --step` after this task. The command of the step must not carry `--config`: that is a wrong usage with the exit code 2. With `--step` the home check is made only when the environment of the step holds `HOME`. A step never gets `PERO_TEST_CLOCK`, so a cleanup through the workflow runs at the real time; a case that needs a chosen time calls the command through `PruneSandbox`. A workflow of a test whose step runs `pero prune` is a start that neither the refusal nor the gate of the harness sees: the daemon that runs it is a daemon of a `Sandbox` with its three roots inside the temporary folder of the test, and the workflow names no path outside it. `pero run system prune` goes through the harness as before. No file of your target may both name `pero_exe` and hold the word `prune`, in a comment either: while one does, `pero_exe()` panics for every test of the acceptance crate. What needs the path of the binary, the folder of it for the `PATH` of a step for instance, goes into a file of its own that does not hold the word.
- **232.** A cleanup outside the workflow is `pero --config <file> prune`, run as the user of the daemon. The option may stand in front of the command or behind it, never in both places. `--step` is for the built-in workflow alone. With a file that names the three roots the command needs no `HOME`. A bare `pero prune` takes the built-in defaults of the account that runs it; a call that the installation writes should name the file, with the option or with `PERO_CONFIG`.
- **301.** The exit codes 0, 1 and 2 of the real process are held by this task. What remains of the list of 230, section 12: a cleanup beside a real daemon, a second real user, the user root, the step of `system/prune`, the log of the daemon under launchd, two cleanups as two processes. Each starts the command through `PruneSandbox`; where that needs more than the helper gives, ask for a change of the frozen helper through specification review, and write no second helper.

No task is proposed: nothing in `pero-ops`, `pero-config` or the contracts has to change for this wiring.

## Leftovers

Nothing was removed with `rm`. In this worktree, ignored by git, and all of it goes with `cargo clean` in the worktree or with the removal of the worktree by the main session:

- `target/design2-233/`, about 563 MB: `build/` (the build output of the prototype, about 540 MB), `proto/` (the manifest, a copy of the workspace `Cargo.lock`, `src/lib.rs` and two programs), `logs/`, the decoy `decoy/home/.pero/data/daemon.log` of 16 MiB, and the empty folder `scratch/`.
- `target/design1-233/`, about 505 MB, of iteration 1: `build/`, `proto/`, `logs/`, an empty `scratch/`.
- `target/dr1-233/`, about 456 MB, is the design reviewer’s and is listed in `design-review-1.md`.

No file was written outside the worktree, and no process of the prototype is running.
