Verdict: approved

# 233-ops-wire-prune: the read between step 2a and step 3

Read at `95e4ee7` (tree clean), on main `b72afad`. This is the specification review of the change to the frozen harness files of 020 (`tests/acceptance/src/child.rs`, `src/lib.rs`) and the check of the safety device, `tests/acceptance/src/prune.rs`, before a developer builds the command on the person's machine. It is no design review and counts toward no limit.

The change agrees with the approved specification (`spec.md` at `077b8be`, section 6). No P0, P1 or P2 finding. Five P3 notes for the backlog, none of which asks for a change of a test file.

## The five points of review 3

1. **The files.** Holds. `git diff --numstat main...HEAD` names, outside `tasks/233-ops-wire-prune/` and the 16 lines of the design in `docs/open-questions.md`, exactly 13 files, all under `tests/acceptance/`: `src/prune.rs` (new, 1385 lines), `src/lib.rs` (2 added), `src/child.rs` (16 added, none removed) and the ten files of `tests/ops_wire_prune/`. Nothing under `crates/`, no manifest, no `Cargo.lock`, nothing in `scripts` or `.github`, and `src/exe.rs` is as on main. `git diff --quiet 167c978 95e4ee7 -- tests/acceptance` ends with 0.
2. **`child.rs` is WG4 and nothing else.** Holds. `spawn` begins with the refusal of WG1 and calls the new private `start`, whose body is the old body of `spawn`, unchanged; `spawn_checked(command, _checked: &crate::prune::Checked)` calls `start`. `lib.rs` gains `mod prune;` and `pub use prune::{PruneCall, PruneSandbox, Pruned};`. In the whole library the one `command.spawn()` is `child.rs:51`; `Sandbox::run` (`sandbox.rs:214`) and `Daemon::start` (`daemon.rs:47`) go through `HeldChild::spawn`; the one `spawn_checked` is `prune.rs:628`.
3. **`src/prune.rs` against WH1 to WH9, WG2 and WG3.** Holds, by a read of every line and by the tries below. The user is asked for once (`new`, line 338) and `for_user` panics for 0 before anything is made. `TMP` is the canonical path. The seven checks stand in one private function, `PruneCall::checked`, in the order `link`, `front`, `text`, `name`, `home`, `root`, `config`; `run` calls it before `pero_exe()` and before anything else. `Checked` has one private field, no derive and no constructor, and line 970 is the one place that makes a value. The environment is given by one function: `env_clear`, then `HOME`, `PERO_TEST_CLOCK` and the pairs; no `env_remove`. `write_config` creates with `create_new`. `Pruned` compares two trees held in memory and panics on a drop that nobody looked at.
4. **The searches.** Holds. The search of case 54 over `tests/acceptance/tests/ops_wire_prune` gives no line at all. In `src/prune.rs`: `pero_exe()` once in code (line 606), `Command::new` at 606 (the one start), 1189 (case 70: `/usr/bin/env`, `/bin/pwd`) and 1289 (the builder of cases 71 and 72), one `.output()` (case 70), no `pero_ops`, no `set_var`, no removal call.
5. **The lists of case 53 and what passes.** Holds. `case-53-lists.md`: 2551 tests before, each `ok` before and after; 52 new tests, of which 16 pass (69 to 73 in the library; 2, 6, 37, 58 to 65 in the target) and 36 fail. I ran the two commands I was allowed: `cargo test -p pero-acceptance --lib` gives 8 passed (cases 69 to 73 and the three that were there before); `cargo test -p pero-acceptance --test ops_wire_prune` gives 11 passed and 36 failed, the names as the author reports. 35 of the failures are a first call that ended with the exit code 2, because the binary of the branch has no command `prune` and no option `--config`; the 36th is case 67, which starts nothing and fails with `crates/pero/src/prune.rs does not exist`. The two passing cases outside the refusals, 2 and 6, expect the exit code 2 and a usage only (F27). I did not run the whole acceptance crate again; I counted the author's two lists.

Beside the five: on the branch after the merge of main, 24 other files of the acceptance crate hold the word `prune` (the tests of 230, of the state store and of the API stubs); none of them names `pero_exe`, `Sandbox`, `Command::new` or `HeldChild`. So the statement of WG4, that no frozen test changes its result, still holds on `b72afad`.

## The tries against the real helper

**How.** Against the committed helper, not a copy. A scratch package under `target/tc1-233/proto/` depends on the crate `tests/acceptance` of this worktree by its path and includes the committed `tests/ops_wire_prune/support.rs`. The helper lets a caller name a stand-in for the binary: `pero_exe()` (020, unchanged) runs the program that the variable `CARGO` names and takes the path of the executable from its answer. My driver set `CARGO` to a script that names a stand-in called `pero`: the wiring of sections 5.2 to 5.6 of the specification with the real `pero_config::Config::load`, `pero_ops::PruneSettings` and `pero_ops::prune`, behind a barrier that refuses unless the user is not 0 and `HOME` and the data root resolve below `target/tc1-233/`, and with a record of the arguments and of every variable of each start. The driver ran with `env -i`, a decoy `HOME`, `TMPDIR` in the scratch, and left-over variables that point at decoys: `PERO_CONFIG`, `PERO_DAEMON_DATA_ROOT`, `PERO_DAEMON_KEEP_RUNS=1d`, `PERO_VAR_PRUNE_DATA_ROOT`, `PERO_VAR_PRUNE_KEEP_RUNS=1d` and a canary. The real binary was never started by hand.

**Result.** 71 tries, run twice (the second time with `TMPDIR` named through a symbolic link). Both runs: 0 tries not as expected, 0 tries after which anything outside the sandbox of the try had changed, the decoys as before, the barrier of the stand-in never needed. No record of a start holds a left-over variable, the canary, `PATH` or the link of the second run.

- **Calls the helper starts (15).** `--config F`; `--step` without `HOME`; `PERO_CONFIG F`; one root left to its default without `HOME` (exit 1, `spaces_root is not set`); a named file that is missing (exit 1); the plain words `other`, `data` and `~` as a data root (exit 1, `not an absolute path`); a name below `TMP` that is not UTF-8 (exit 1); `--step` with the data root at `TMP/home`; a variable given twice, first with a root outside (the last value went in); `prune --config --step` and `--config --config prune` (exit 2); `HOME` a file of the sandbox with an empty `PERO_DAEMON_DATA_ROOT` beside `PERO_CONFIG F` (cleaned `TMP/data`); `write_config` with a second `data_root` in its lines (exit 1, `duplicate key`). Every one stayed inside its sandbox, and its process had exactly `HOME` (or none), `PERO_TEST_CLOCK` and the pairs of the call.
- **Calls that must be refused (41), each refused before a start, `started()` unchanged.** The ten attempts of review 1 and those of review 2 that apply: a link at `TMP/data` with `--config` and with `--step`; `HOME` a link to a home outside with a 16 MiB `daemon.log`; `--config=x<TMP>/hand.toml`, as an argument of its own and through `PERO_CONFIG`; `=` in the name of a variable; `PERO_CONFIG` or `PERO_DAEMON_DATA_ROOT` set and empty with nothing else; the bare call; `--step` alone; `--step` without `HOME` and only `PERO_DAEMON_DATA_ROOT`; a link at `TMP/data/runs`; a second name of a log outside; a named pipe; a socket; `--config` as the last argument in front of the word; another command in front of the word; a data root, a file, a `HOME` or a clock outside; the `HOME` of the driver itself; `..` and `.`; a lower-case name; a relative `HOME`; a file of the sandbox that the helper did not write, by option and by `PERO_CONFIG`; the helper's file rewritten, replaced by a link, or with the mode 000; the file of another sandbox; links at `TMP/home/.pero`, at `TMP/output`, at the next output file and at the clock file.
- **`write_config` and `below` (14), each a panic with nothing created outside.** Onto a link to a file outside and onto a link that leads nowhere; names with `/`, `..`, a leading `.` and the empty name; a data root outside; a line with a path and a line with `\u002F`; `below` with `/x`, `a/../b`, `..` and the empty text.
- **The swap by a second thread (1).** While a thread swapped `TMP/data` for a link to a data root in a second folder of the scratch, 11 calls were refused and the 12th cleaned that folder, in both runs. This is F19, the second way of “What this section does not hold”: WT6 forbids the writer, and the target has no thread (the search of case 54 finds no `thread::`).

**By reading, not by a run:** the doors of `Sandbox` (my driver left them out, because `Sandbox::new` makes a folder for its socket in `/tmp`, outside the scratch) and the refusal of `HeldChild::spawn`, which the committed unit tests 71, 72 and 73 hold and which pass; the user 0, which unit test 69 holds with a handed-in user; a unit test of the crate `pero`, which WR5 holds once the developer has written the gate. Nothing ran on Linux and nothing ran as root.

## Can one of the 36 failing tests leave its temporary folder once the command exists?

No. Two grounds.

**By reading.** Every process of the target is started by `s.call()…run()`; the target holds no `Command`, no `pero_exe`, no `Sandbox`, no thread and no read of the environment. Every started call names only plain words and paths of its sandbox, has `HOME` in `TMP` or none, the working directory `TMP`, and a configuration file that `write_config` wrote or none. The product has no default configuration file: without a named file it builds its roots from the variables and from `HOME`, and with a cleared environment no code of the workspace finds the real home folder (`getpwuid_r` in `pero-platform` reads the name and the group only). So even without check `root` a call could reach nothing but `TMP/home/.pero`. And check `root` holds the other side: a half-built binary that found a home folder in some way of its own would still be handed the data root of its mode by name. The three started calls without `HOME` (case 26 and both parts of case 66) name it in `TMP`.

The text `/nonexistent-pero-233` stands in three cases. The constant says where it is defined that nothing is at the path and that the helper refuses every call and every file that names it, and case 35 (f) says it in a comment of its own. Case 37 (a), (b), (c), (d), (n), (o): each call is refused by check `text` before a start, and the test asserts the word of the check, that `started()` did not change and that `TMP` and `OUT` are as before. Case 64 (j), (n): `write_config` panics and creates nothing. Case 35 (f): the path is handed only to `Pruned::changed`, which panics because it is no path of the sandbox and looks at no file; the call before it is an ordinary `pero --config F prune`. Nothing is at that path and an ordinary user cannot create it, so even a helper that had lost a check would hand the command a root that does not exist. Links and the socket are made only in cases 58 and 64, and a link that leads out leads into `OUT`, the second temporary folder of the same test.

**By a run.** I ran the committed test program of the target against the guarded stand-in, with the decoy `HOME`, `TMPDIR` in the scratch and the same left-over variables. 45 of the 47 tests pass. The two that fail are case 67, which needs the real `crates/pero/src/prune.rs`, and case 58 (i), which could not bind its socket because my scratch path is longer than a socket path may be (note T5). The stand-in was started 71 times. Its records hold 227 absolute paths in arguments and variables, and every one lies below the working directory of its own call; 3 calls had no `HOME`, 18 had `--step`; no record holds a left-over variable or the canary. The barrier never fired, the decoys are as before, and every temporary folder was removed by its test.

The second result is a by-product worth having before the freeze: the 35 tests that fail today by the exit code 2 all pass against a command wired as the specification writes it, on the code of main `b72afad`. So the frozen texts agree with the specification and with the merged `pero-ops` and `pero-config`.

## The author's readings

1. **`#[allow(clippy::new_without_default, reason = …)]` on `PruneSandbox::new`.** Right. Section 6 gives the type one constructor; a `Default` would be a second public door. The harness already carries an `allow` with a written reason (`wait.rs`).
2. **Check `config` takes only “not found” as “nothing is at its path”.** Right. It is the stricter reading: any other error of the look refuses the call, and a file that cannot be read is refused as well (my try with the mode 000).
3. **A call is a call with `--step` when any argument behind the word is exactly `--step`.** Right by the letter of WH5, check 6, and harmless under every reading: `prune --config --step` ends with the exit code 2 in a command built as section 5.2 says, and were `--step` taken for the value of `--config`, the texts, `HOME` and the cleared environment would still hold the call in `TMP`.
4. **Case 35 (f) uses `/nonexistent-pero-233`.** Right. The test follows the approved `test-cases.md`; WT4 of the specification is short by one case (note T2). Nothing looks at the path.
5. **Case 65 compares no output of its second call.** Harmless. The row asks that the call “returns its output” and that `started()` is 2; case 1 compares that command line.
6. **Case 67 first runs the function of WG5 on a model.** Right. It lets the rules be seen to fail at step 2a, when the real file does not exist yet; the real files follow as the row says.

None of the six is a change.

## Findings

No P0, P1 or P2.

- **T1 (P3; `spec.md` WG1, WT1 first way; F26 of review 3).** “Whatever the command was built from” is wider than what WG2 holds. `is_cleanup` looks at the file name of the program, so a command such as `/usr/bin/env <pero> prune` or `/bin/sh -c …` handed to `Sandbox::run` is started, with the environment the test gave it; the frozen case 71 asserts that `/usr/bin/env prune` and `/bin/sh prune` are no cleanup, as WG2 writes. This is the first way of “What this section does not hold”, a `Command` of a test's own in another form, not a new way. Resolve with the wording when the specification is next touched, and hand it to `027-harness-exe-callers`.
- **T2 (P3; `spec.md` WT4 against `test-cases.md` row 35).** WT4 names cases 37 and 64 as the only ones with the text `/nonexistent-pero-233`; row 35 (f) has it too. Add the case to WT4.
- **T3 (P3; `spec.md` WG2, “Notes for 300”).** `is_cleanup` knows the command by the exact word `prune` and by the one option that takes a value, `--config`. An alias of the command, inferred prefixes of commands, or a second global option with a value would have to be mirrored there. Until then such a call through `Sandbox` would act inside that sandbox, by what `Sandbox::command` sets, so this is a note for 300 and no hole.
- **T4 (P3; 020 H3, `src/exe.rs`).** `pero_exe()` takes the build program from the variable `CARGO` of the test process. It is how my scratch named a stand-in, and it changes nothing for safety: whatever binary is named is started by the helper with a cleared environment and every root in `TMP`. Record it for 027.
- **T5 (P3; `spec.md` WT8, `test-cases.md` row 58).** Case 58 (i) binds its socket by the absolute path `TMP/s`, so it fails where `TMP` is longer than a socket path may be, and says why, as its row asks. WT8 does not list this condition. It showed only in my scratch, never with the default temporary folder. Sessions leave `TMPDIR` alone.

Still open from review 3, for the backlog: F26 to F33. F27 is confirmed by the lists; F28 means that case 52 is read with `git diff main...HEAD`.

## The commands for the developer

Free from the first build on, in the worktree, each with a time limit:

- `cargo build --workspace`
- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, which reads files and starts nothing
- `cargo test -p pero`, with or without the name of a test
- `cargo test -p pero-acceptance --test ops_wire_prune`, with or without `case_NN`, and with `-- --nocapture` to read a call and its output (`case_07` shows a report, `case_01` the help of the real binary)
- `cargo test -p pero-acceptance --lib`, and any other target of the acceptance crate
- `cargo test --workspace`, `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, `scripts/check.sh`
- the `git grep` and `git diff` commands of cases 52, 54 and 55

Never, in any session of this task: a command line in which the word `prune` is an argument of a `pero` binary (`pero prune`, `pero help prune`, `cargo run -p pero -- prune`, `target/debug/pero prune`, with whatever else, `--help` and `--step` included). My advice goes one step further: no `cargo run -p pero` and no start of `target/debug/pero` by hand at all; nothing in this task needs one. A filter of `cargo test` is no such command line. Nothing as root, no `rm`, no edit below `tests/acceptance/`, and no `PERO_` variable exported in the shell.

The order of F31, which is the one thing that the acceptance tests do not hold:

1. The first file written is `crates/pero/src/prune.rs`, with both functions `run`: the real one with `#[cfg(not(test))]` directly above the line `pub(crate) async fn run(`, and the twin of the test build that returns `CommandError::TestBuild`; with them the unit test of case 74.
2. Only then the command and its arm in `main.rs`, which calls `prune::run` and nothing else. The text `pero_ops::prune(` stands once, inside the gated function, and never in `main.rs`, `tests.rs` or another file, not for one build and not for an experiment.
3. Before the first `cargo test -p pero`, `cargo test --workspace` or `scripts/check.sh` on a tree in which the crate reaches `pero-ops`, the developer runs `cargo test -p pero-acceptance --test ops_wire_prune case_67` and sees it pass. Until then no unit test calls `run`, `command` or `prune::run` with the command `prune`, case 74 excepted.

The reason: `cargo test -p pero` runs the unit tests in the session's own environment, with the real `HOME`, and a unit test that reached a call without the gate would clean `$HOME/.pero/data` in its own process. On the branch as it is, no unit test of the crate calls `run` or `command`, the one process that a unit test starts is the fixture `tests/fixtures/silent-wrapper.sh` in the place of the wrapper, and no file of the crate holds the word `prune` or the text `CARGO_BIN_EXE`. The acceptance tests do not depend on the gate: on every half-built binary the helper clears the environment and names every root.

## What I ran

All in the worktree, every command with a time limit, scratch under `target/tc1-233/`.

- `git log`, `git status`, `git diff --numstat main...HEAD`, the diff of `child.rs` and `lib.rs`, the search of case 54, and searches of `tests/acceptance/src` and `crates/pero` for starts of a process.
- The build of the scratch package, offline, into `target/tc1-233/build`.
- The driver twice, under `env -i` and an alarm of 300 seconds: `logs/drive-1.log`, `logs/drive-2.log`.
- The committed test program of the target against the stand-in, the same way: `logs/target-vs-standin.log`; the records of all 103 starts of the stand-in are in `logs/standin-calls.log`.
- `cargo test -p pero-acceptance --lib` (8 passed) and `cargo test -p pero-acceptance --test ops_wire_prune` (11 passed, 36 failed): `logs/test-lib.log`, `logs/test-target.log`. These two started the real binary of the branch, through the helper alone, 35 times; each start ended with the exit code 2.
- `cargo fmt --all -- --check` (clean) and `cargo clippy -p pero-acceptance --all-targets -- -D warnings` (clean).

Not run: the whole acceptance crate, `scripts/check.sh`, anything on Linux, anything as root.

## For the main session

- The freeze list is the 13 files of point 1: `tests/acceptance/src/prune.rs`, `src/lib.rs`, `src/child.rs` and the ten files of `tests/acceptance/tests/ops_wire_prune/`. `child.rs` and `lib.rs` are frozen files of 020 that this task changes, by WG4 and by the two lines, and by nothing else. The commit to record is the head after this review; it differs from `167c978` in no file under `tests/acceptance/`.
- Give the developer the section “The commands for the developer” word for word, the order of F31 included.
- The integration tester runs the library tests and the target on Linux, as an ordinary user: the helper and the other branch of case 34 run there for the first time.- T1 to T5 go to the backlog with F26 to F33; T1 and T4 belong to the row of `027-harness-exe-callers`.

## For the person

- No process of mine acted on a folder outside `target/tc1-233/`, apart from the two allowed test commands, whose 35 calls each ended with a wrong usage in a temporary folder of their test. I did not look at the real `$HOME/.pero`.
- The one way out that I reached is the one the specification states: a second thread of a test that swaps the data root for a link while a call runs. No test has such a thread.

## Leftovers

Nothing was removed with `rm`. Under `target/` of this worktree, ignored by git:

- `target/tc1-233/` (about 737 MB): `build/` (720 MB), `proto/`, `tools/`, `logs/`, `decoy/` (16 MB, one decoy log), the empty `scratch/` and the link `alias`.
- From the earlier reviews: `target/dr3-233/`, `target/dr2-233/` (about 689 MB), `target/dr1-233/` (about 453 MB).
