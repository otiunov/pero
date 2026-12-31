Verdict: changes requested

# 233-ops-wire-prune: design review 1

Reviewed at `4a9dedc`: `spec.md`, `test-cases.md` (cases 1 to 57), `notes.md`, and the section `## 233-ops-wire-prune` (A1 to A8) of `docs/open-questions.md`. Read against `docs/concept.md` (“Daemon supervision”, “Layout on disk and configuration”, “Cleanup and retention”), `CLAUDE.md`, the merged specifications of 230 (sections 3, 5.2 to 5.10, 6, 8 and 12), 130 and 020, the merged code of `crates/pero` (`main.rs`, `tests.rs`), `pero-config` (`environment.rs`, `load.rs`), the error texts of `pero-ops`, `pero-config` and `pero-platform`, and the acceptance harness (`tests/acceptance/src/`, `tests/acceptance/tests/skeleton/`).

Three P0, no P1, three P2, ten P3.

The wiring is right. Sections 5.2 to 5.7 make the call of section 5.10 of 230 and nothing more, the settings have one source and no fallback (WR2), the writer is the locked standard output, and the rules of the workspace hold: only `pero` parses, the command writes to a writer it is given, the time is read once from the clock, the exit codes are 0, 1 and 2. I found no way for the binary as designed to hand `pero_ops::prune` a root that the caller did not name. Every finding above P3 is about section 6: what holds a test, a helper or a session away from a real root.

**What is at stake, so that the levels are not misread.** The three P0 are P0 by the instruction for this review: a way, which I built, in which a process of the command acts on a folder outside the temporary folder of its test. None of the 57 cases as they are listed does that. Each way needs an author to break one written rule first: WT4 (no link out of `TMP`, no configuration file written by hand) or WT7 (no unit test runs the cleanup). The design exists so that the helper holds the line where a rule is broken by mistake, in this task and in 231, 300 and 301, which it binds to the same helper; today the rule is all there is, and it is checked by reading at code review, after the tests have run with the real command. Every run of this review used decoys below `target/dr1-233/` and a stand-in of the wiring with a guard; no `pero prune` was started and the real `HOME` was never given to any process.

## Findings

### P0

**F1. A link below `TMP` leads a root out of `TMP`: the helper compares texts.** Specification: WH5 checks 2 and 4, WH2, “What holds the sandbox”, WT4, case 57. Rule: OT8 of 230, which binds this task; OT1 and OT4 of 230, the standard that 230 set for its own helper (“the canonical path of the data root lies below the canonical path of the `TempDir`”); OR8 of 230 (the product follows a link at the data root, by design).

Every check of WH5 and of `write_config` looks at bytes, and the product resolves what the bytes name. Built from the letter of section 6 and run (`drive-2.log`):

- S1: `TMP/data` is a link to a folder outside `TMP`; `F` is `write_config("pero.toml", TMP/data, AGE)`; `pero --config F prune`. All six checks pass. The run `r(0)` and the log of `r(20)` are gone from the folder outside. The report names `TMP/data`, `tree(TMP)` is as before, so `unchanged()` passes: nothing in the result shows it.
- S1b: the same link through `pero prune --step` and `PERO_VAR_PRUNE_DATA_ROOT`. The same result.
- S1c: `HOME` is `TMP/h`, a link to a home folder outside `TMP`, and the call is `pero prune` with `PERO_CONFIG` set and empty (F4). The bare command: the `daemon.log` of the folder outside went from 16 777 240 to 4 194 280 bytes.
- S6: `TMP/pero.toml` is a link to a file outside `TMP`; `write_config("pero.toml", ..)` wrote through it. No process is needed for that one.

A link *below* the data root is stopped by the product itself (S5: `TMP/data/runs` as a link ends with `stopped: the entry … is not a folder`, nothing outside changed). The hole is a link at a root, above it, or at `HOME`.

Resolution: the helper looks at what the paths are. Either it refuses a call when any entry below `TMP` is a link that resolves outside `TMP`; or it resolves, by the longest part that exists, `HOME`, every root that a variable or a configuration file of the call names, and the three defaults below `HOME`, and refuses what does not resolve below `TMP`. `write_config` does not write through a link. Case 37 gets sub-cases with a link that leads into a second `TempDir` of the same test, as OT5 of 230 does it: at `TMP/data`, at a `HOME`, and at the name of a configuration file. WT4 then says that such a link exists only there.

**F2. Check 2 passes a relative text, check 6 then looks in another folder than the process does, and no check looks at the name of a variable.** Specification: WH5 checks 2 and 6, `PruneCall::env`, “What holds the sandbox” (“No argument and no variable names a path outside `TMP`”; “A configuration file that a call names is one the helper wrote”).

Check 2 asks that the text “from its first `/` on” begins with `TMP/`. That is true of `x<TMP>/hand.toml`, which is a relative path. The process reads it below its working directory, `TMP`. Check 6 says how a text without `/` is read and not how a relative text with one is; read as given, which is what I built from the sentence, the helper looks below the working directory of the test, finds nothing, and passes it.

- S2: a file written by hand at `TMP/x<TMP>/hand.toml` with a data root outside `TMP`; `pero --config=x<TMP>/hand.toml prune`. All six checks pass; the folder outside was cleaned. No link is involved.
- S2b: the same file through `PERO_CONFIG`. The same result.
- S3: `env("PERO_DAEMON_DATA_ROOT=<path>", "")`. `std::process::Command` hands the name on as it is, the process reads the variable `PERO_DAEMON_DATA_ROOT` with the value `<path>=`, and a folder of that name outside `TMP` was cleaned. It takes a folder whose name ends in `=`, so it is the least of the three; the cause is the same, a text of the call that no check reads.

Resolution: an argument or a value that holds a `/` begins with `TMP/`, or is `--config=` followed by a text that does; every other text with a `/` is refused. Check 6 reads every relative text below `TMP`, where the process reads it. A name of a variable that is empty or holds `=` is refused. Case 37 gets a sub-case for each: the relative text as an argument, as the value behind `--config`, as `PERO_CONFIG`, and the name with `=`.

**F3. A unit test of the crate `pero` can run the arm of `prune` with the environment of `cargo test`, and only a reading afterwards forbids it.** Specification: WT7, D7, section 5.5, WW4, cases 55 to 57, “What anybody may run” (`cargo test -p pero`, `scripts/check.sh`). Rule: OT8 and D27 of 230.

The unit tests of the crate are a child module of `main.rs` (`#[cfg(test)] mod tests;`) and call `crate::parse` today; `run` and `command` are as easy to call. By section 5.5 the arm reads `std::env::vars_os()` and `HOME` itself. So a test that calls `run(cli)` or `command(Commands::Prune(..), clock)` is the bare command in the account of whoever runs `cargo test -p pero` or `scripts/check.sh`: both are on the list of commands that every role may run. Built with the stand-in (`unit-arm-1.log`): a unit test in the file of the arm called `run`, and the `daemon.log` below the `HOME` of the test process went from 16 777 240 to 4 194 280 bytes. No case finds such a test: case 55 counts the text `pero_ops::prune(`, which stays at one line, and cases 56 and 57 are read at code review, when the developer has already run the tests. Not run with the real binary, which does not have the command.

Resolution: make it structural. One way is to tighten D7: `fn main` alone reads the variables and `HOME` and passes them down as values, so that `run` and `command` take them as arguments, and a unit test has no environment to hand over but one it builds. Another is an arm that refuses in a test build. Either way, add a search case that `tests.rs` and `prune.rs` call neither `run(` nor `command(` (true on main today), and say in “For the developer” that the arm has no unit test.

### P2

**F4. Check 5 is passed by a variable that is set and empty.** Specification: WH5 check 5, D15, WT5, “What holds the sandbox”, fourth point (“so no call is left to the defaults”). `pero_config::Environment::new` takes an empty value as not set. So `pero prune` with `PERO_CONFIG` or `PERO_DAEMON_DATA_ROOT` set and empty passes checks 5 and 6 and is the bare command with all three roots at their defaults, below `TMP/home` (S4, S4b: the report names `TMP/home/.pero/data`). It stays inside `TMP`; with F1 it is S1c. Resolution: a variable names a configuration only with a value that is not empty; two sub-cases in case 37.

**F5. Nothing fails when the environment is not cleared, and nothing tests the check of the user.** Specification: WH4, WH5 check 1, WT8, cases 26, 37 and 57. The cleared environment is what stands between a `PERO_DAEMON_DATA_ROOT` in the shell of a session and every case with `--config F`: a variable overrides the file (130). Case 26 fails without the clear only when `without_home` is built as “not set after the clear”; built with `env_remove("HOME")`, no case fails. A test may not set a variable of its own process (WT6), and `Command::get_env_clear` is not stable in the pinned toolchain (tried). Check 1 has no case, and case 37 passes as the user 0, each call being refused by check 1, where WT8 says that every case fails there. Resolution: the helper builds its `Command` in one private function and makes its six checks in one private function of the user id and the call; unit tests of the acceptance library, which has unit tests already (`daemon.rs`), run the first with `/usr/bin/env` in the place of `pero_exe()` and compare the output with the list of WH4, and call the second with the user 0. Case 37 fails at its start as the user 0. Say in WH4 that `without_home` sets nothing and that the helper never removes a variable.

**F6. The search cases hold the plain mistake in this task's own target, once. Nothing holds it in another target or after this task.** Specification: WT1 (“Search cases hold this”), D14, cases 53 and 54, `notes.md` (“What the helper cannot hold”). Rule: OT8 of 230.

- Case 54 and the first pattern of case 53 search `ops_wire_prune` and `src` alone. The one pattern that searches all of `tests/acceptance`, the second of case 53, reads line by line. Tried on samples (`target/dr1-233/samples/`): it finds `sb.pero(&["prune"])` and `Command::new(pero_exe()).arg("prune")`; it misses the call as `rustfmt` writes it over several lines, which is every call with `--config` and a path, a constant or a variable that holds the word, the word in pieces, and a step `run: pero prune --step` of a workflow. The last one the specification names itself, in “Notes for 231”; the others it does not.
- The cases are commands of the integration tester of this task. Nobody runs them for 231, 300 or 301, and by then the plainest mistake is one line: `Command::new(pero_exe()).arg("prune")` inherits the whole environment of the test.
- A search cannot hold a `Command` that is built from pieces. What can: the harness has one place that starts a process, `HeldChild::spawn` in `child.rs`, through which `Sandbox::run` and `Daemon::start` both go. There the finished command can be looked at, whatever it was built from: refuse a command of `pero_exe()` whose command word is `prune` (the first argument that is not `--config`, its value or `--config=…`; `pero run system prune` must stay allowed), unless the helper of this task starts it. That changes a frozen file of 020 and would be reviewed with the next pass of this specification. For what does not go through the harness, a `Command` of the test's own and the step of a workflow, the search stays a tripwire, and it belongs where every later task runs it: a test of this target that reads the files of `tests/acceptance/`, or a step of `scripts/check.sh`, which is the main session's file.

Resolution: take one of the two, or both, and let WT1 say what the search holds and what it does not.

### P3, for the backlog; the cheap ones can go into the next pass

- **F7.** D15, A6, cases 23 and 26; OT8 of 230 (“all three roots”). Case 26 leaves two roots unset where one is enough: with `PERO_DAEMON_APPS_ROOT` in `TMP` as well, the error is still the one for `spaces_root`. Case 23 names a missing file and no root, so a product that fell back to the defaults there would be held by `HOME` alone, which is what D15 does not want to rest on; name the three roots with variables in it too, with a rule, so that such a product cleans `ROOT` and the case sees it.
- **F8.** Section 5.3 step 1, WC9, case 43. The walk that finds “the command of the arguments” ends at the first argument that is no command, so with the option in front it ends at `--config`: `pero --config a run Demo hello` gets `Usage: pero [OPTIONS] <COMMAND>` and not the usage of `run` (`parse-1.log`). WC9 is true only without the option in front. Let the walk pass over the option and its value, or say so and add the line to case 43.
- **F9.** D3, section 5.3 step 3, section 11. The wrong usage `COMMAND` names a closed list, `daemon`, `run` and `wrapper`. The board starts 162 (`pero ui`) after this task in the same crate: with the list as it is, `pero --config f ui` would be accepted and ignored, which is what D3 argues against. Ask for a `match` on `Commands` without a wildcard, so that a new command has to say whether it reads a configuration file; add a note for 162 to section 11; and ask for a comment at the check that names task 300.
- **F10.** WH8. `#[must_use]` is passed by `let _ = call.run();`, and the folder is then never compared. A `Pruned` that panics when it is dropped without `unchanged` or `changed`, unless the thread is already panicking, holds WT2 for every test.
- **F11.** WH3, `PruneCall::front`. `front(&["run", "demo"])` makes `pero run demo prune`, which the parser takes as the command `run` with a workflow named `prune` (`parse-1.log`): the helper then starts another command than the one it is for. It is harmless in the sandbox, where no socket is. Say which arguments `front` takes, or that it takes any.
- **F12.** Section 6, “What anybody may run”; `notes.md`. The list reads as closed and lacks what a developer needs every hour (`cargo test -p pero <name>`, `cargo clippy -p pero`, and `cargo test --workspace` and `cargo build --workspace` of `CLAUDE.md`). Say that the ban is on handing the word `prune` to a binary, and that a `cargo` command that starts no such process is free. The safe way to see the help of the real binary is the test of case 1 with `-- --nocapture`, and unit case 43 without a process: write that command out once the tests have names.
- **F13.** WS3, WX4, WH5 check 4, cases 18 to 22. No case starts `pero prune --step` without `HOME`, which is the environment the command runs in every night (230, D4). Check 4 allows it when `PERO_DAEMON_DATA_ROOT` names a folder of `TMP`, which changes nothing with `--step`: one row, expecting `CLEANED(ROOT)`.
- **F14.** Section 1, “the marker of a data root (117, 235)”. The marker task is `118-state-root-marker` on the board; 117 is `117-state-probe-files`, another task. Write 118.
- **F15.** Section 6, points the text of the helper leaves open; I had to decide each to build it. A call with both `without_home()` and `env("HOME", ..)`. What `changed` does with a path of `gone` that lies behind a link, which `tree` does not enter. What `write_config` does when something that it did not write is at the name. And in section 5.5 `HOME` is read twice by two rules: `Environment::new` takes the last pair of a name, `std::env::var_os` the first that the system finds; an environment with `HOME` twice would give the defaults one home folder and the home check another. One list for both closes it.
- **F16.** Section 11, “Notes for 301” (“Each uses `PruneSandbox` or a sandbox with the same rules”) and “Notes for 231”. A cleanup beside a real daemon needs the data root of a `Sandbox`, and `PruneSandbox` as specified refuses every path outside its own `TMP`; “a sandbox with the same rules” names no one who checks those rules. Say that 301 gets there by a change of the frozen helper, through specification review, and not by a second helper of its own.

## The questions of the main session

1. **The six checks.** Each is real for plain texts: a root, a `HOME` or a clock outside `TMP`, a `..`, a bare call and a foreign configuration file were refused before any process started (S7; case 37). The interface gives no way round: no public field, no `Command`, one constructor. The ways round are through what a test may put below `TMP`: a link (F1), a relative text (F2), an empty variable (F4). The path check is by text; a link inside the `TempDir` leads a root out of it. The `TempDir` behind a link is handled: `TMP` is the canonical path (WH1), so `/var/folders/…` becomes `/private/var/folders/…`, every text is built from it, and a path in the other spelling is refused by check 2. Tested by a case that fails when the check is removed: checks 2 to 6 yes, each sub-case of case 37 is refused by exactly one check ((a) to (d), (j) to (l) by 2; (h) by 3; (e) to (g) by 4; (i) by 5; (m) to (p) by 6); check 1 and the cleared environment no (F5). The order is fixed by no case and need not be.
2. **Cases 53 and 54.** No, a search cannot hold it against pieces, and as written it holds less than WT1 says: F6, with what would hold it.
3. **`--config` as a global option and the frozen tests.** No frozen acceptance test compares a usage line or a help text that changes. The skeleton compares `contains("Usage")`, exit codes, and that `pero --help` does not contain `wrapper`; all still hold with the option (`parse-1.log`). The texts with `--config` in `config_main` are those of the library. `WrapperArgs` is empty, `RunArgs` has two positions, `UiArgs` has `--port`: no name collides, and the daemon starts `pero wrapper` without arguments. 162 starts after this task by the board and needs the note of F9. 300 lifts `COMMAND` in a unit test alone; the acceptance cases freeze `TWICE`, `STEP` and a standard error that is empty for `prune`, nothing about `daemon` or `run`.
4. **A1.** It is the simplest decision that is safe: choice (b) names a file and ignores it, choice (c) breaks the form that 230 gives the installation. It does not contradict the concept, because 300 gives the daemon the option before anything is released. Its removal is written in section 11, in `notes.md` and in A1; the board has a line for the person and should have one in the row of 300 (below).
5. **The rules of the workspace.** Held: see the second paragraph. `std::env::vars_os()` and not `vars()`; no `unwrap`, `expect` or `panic` is asked for; nothing is logged, and the warning about the test clock is in `daemon.rs` alone.
6. **The helper in the harness.** The text is exact enough: I built all of it from section 6 without any implementation to read, about 300 lines, and had to decide the points of F2, F4 and F15 myself. The freeze list must name `tests/acceptance/src/prune.rs` and `tests/acceptance/src/lib.rs` beside the files of the target: the helper is the barrier, and 231, 300 and 301 are bound to it.
7. **Linux and the user 0.** Not run by the designer or by me: anything on Linux, anything as the user 0, the real binary. To fail, as WT8 says, is right, and better than a line `did not run`: the required check on GitHub runs as a normal user, and a run as the user 0 that passed would be a wrong signal. Case 37 is the exception (F5). On Linux nothing in the cases is of the system but the line of the log of the daemon, which case 34 handles, and case 32, which fails with a reason where a file system reports no blocks. I had no stated question that needed Linux, and used no container.
8. **The list of commands.** Safe on a half-built tree for the acceptance target: with the binary of main every call ends with the exit code 2, and a binary that ignores `--config` or `--step`, or falls back to the defaults after a failed load, is held by `HOME` in `TMP`; only a binary that asks the user database for the home folder gets out, and case 26 is built for it. Not safe by construction for `cargo test -p pero`: F3. Complete: F12. The one safe way to see `pero prune --help` of the real binary is the test of case 1 with `-- --nocapture`.
9. **One pull request.** Yes: about 110 lines of product code, 250 of unit tests, a helper of about 300 and a target of about 900.

## What I tried, to reach a folder outside the temporary folder

Each try used the helper built from the letter of section 6 (`drive233`), which started a stand-in of sections 5.2 to 5.5 (`wire233`) and never `pero`. The folders “outside” were decoys below `target/dr1-233/decoy/`.

| Try | How it ended |
| --- | --- |
| S7: a decoy root in `PERO_DAEMON_DATA_ROOT`, in the step variable, as `HOME`; a bare call; `TMP/data/../../..` | Refused by checks 2, 4 and 5; no process started |
| S1, S1b: a link at `TMP/data` | **Out**: the decoy was cleaned (F1) |
| S1c: a link as `HOME`, `PERO_CONFIG` empty | **Out**: the `daemon.log` of the decoy was trimmed (F1, F4) |
| S2, S2b: a relative text to a file written by hand | **Out**: the decoy was cleaned (F2) |
| S3: `=` in the name of a variable | **Out**: a decoy named `data=` was cleaned (F2) |
| S4, S4b: `PERO_CONFIG` or `PERO_DAEMON_DATA_ROOT` set and empty | Held inside `TMP`: the bare command on `TMP/home/.pero/data` (F4) |
| S5: a link at `TMP/data/runs` | Held by the product: stopped, the decoy unchanged |
| S6: `write_config` onto a link | The helper wrote a file of the decoy (F1) |
| S8: a closed standard output (case 33) | Held: exit code 1, `cannot write the report: Broken pipe (os error 32)`, nothing removed |
| A unit test that calls `run` with `Commands::Prune` | **Out** of any sandbox: it acts on the `HOME` of the test process, here the decoy (F3) |
| By reading: a half-built binary; a missing or unreadable configuration file; a variable left in the caller; the `TempDir` behind `/var` | Held, as question 8 and question 1 say; the cleared environment is not tested (F5) |

## What I ran, and where

All on macOS, as the user 502, in this worktree, each under an alarm; nothing as the user 0, nothing on Linux, no container.

- `target/dr1-233/proto/`: a package of its own, built with `cargo build --offline` into `target/dr1-233/build/`. `wire233` refuses to call `pero_ops::prune` unless `HOME` and the data root resolve, links followed, below `target/dr1-233/`; the folder is fixed when it is compiled.
- `parse233` (`logs/parse-1.log`): the parser of section 5.3 on 28 command lines, no process and no file. It agrees with WC2 to WC7 and with A8, and gave F8 and F11.
- `drive233` (`logs/drive-1.log`, `logs/drive-2.log`), started with an empty environment but `HOME` as `target/dr1-233/decoy/home`: S0 to S8. S0 is case 7, with the report that `test-cases.md` gives.
- The unit test of `wire233` (`logs/unit-arm-1.log`), built with `cargo test --no-run` and started as a program with the same `HOME`.
- `git grep --no-index` with the patterns of cases 53 and 54 on `target/dr1-233/samples/`.
- A snippet for `Command::get_env_clear`, which did not compile on the pinned toolchain: the feature is not stable.
- Read, not rerun: the designer's logs under `target/design1-233/`. The texts of the errors that the cases compare were checked against the merged crates by search.

## The assumptions

A1: agreed as assumed, choice (a). A2, A3, A4, A5: agreed. A6: agreed, and it is right to depart from the board line here; F7 narrows it further. A7: the six checks are now built and run on macOS; Linux, the user 0 and the real binary stay unverified, which is acceptable for this step. A8: agreed, for 300 to decide. None contradicts the concept.

## For the main session

- The row of 300: lift the wrong usage `COMMAND` for `daemon` and `run` (D3, unit case 41), decide A8, keep `pero prune` silent on standard error, and keep whatever F3 leads to.
- The row of 162: its design says what `--config` does with `ui` (F9).
- The rows of 231 and 301: every start of `pero prune` goes through `PruneSandbox`; a test that needs more of it, as 301 will beside a real daemon, asks for a change of the frozen helper through specification review (F16).
- A proposal for the process of this task alone: have `tests/acceptance/src/prune.rs` read against section 6 when step 2a ends and before step 3 begins. At step 2a the binary has no command `prune`, so every call ends with the exit code 2 and case 37, which starts no process, can already be green; the developer's first build is the first moment at which a real cleanup can start on this machine.

## For the person

- A1 is the one question, and the review agrees with the assumption.
- The three P0 need a test that breaks a written rule; the listed cases do not. They are P0 because the helper is the barrier of this task and of the three after it, and it should not rest on that.
- I did not look whether `.pero/data` exists in the home folder of this account.

## Leftovers

Under `target/dr1-233/` of this worktree, ignored by git, about 456 MB; they go with `cargo clean` in the worktree or with the worktree. Nothing was removed with `rm`; the temporary folders of the runs removed themselves, and `scratch/` is empty.

- `build/`, about 452 MB: the build output of the prototype.
- `proto/`: the manifest, a copy of the workspace `Cargo.lock`, `src/lib.rs` and three programs.
- `decoy/home/.pero/data/daemon.log`, 4 MB: what the unit test of `wire233` left.
- `logs/`, `samples/later_target/a.rs`, `snip/envclear.rs`.

No file was written outside the worktree, no process of the prototype is running, and no file of the source tree but this one was changed.
