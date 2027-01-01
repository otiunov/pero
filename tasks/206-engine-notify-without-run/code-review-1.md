Verdict: approved

# 206-engine-notify-without-run: code review 1

Reviewed: the local diff `origin/main...HEAD` of the branch `task/206-engine-notify-without-run` at `38dd028` (code `974a917`, merge of main `2f2a588`, main at `5f5a608`). The code of the change is five files under `crates/pero-engine/src`: `notice.rs` (new), `tests/notice.rs` (new), `tests/support.rs`, `lib.rs`, `tests/mod.rs`.

No P0, P1 or P2 finding. `scripts/check.sh` is green. Four P3 findings for the backlog, all about tests, and one note for another crate.

## Findings

**R1. P3. Unit case 35 compares only the lines that name one of its spaces with the secret value.** `crates/pero-engine/src/tests/notice.rs:528`, `:550`, `:583`. Reference: the ruling of design review 1, B.1 (“compares every captured line with that value”), XS5, XI5. The lines are taken with `RECORDER.lines_of("told35")` and `lines_of("lost35")`, so a line that holds a secret value and does not name the space is not compared. The seeded fault `secret_log_without_space` (a `debug` line with the values and without the space) survived both levels. The code has no such line (reading case 42 holds). Owed, at the unit level: the loop also runs over every line of the recorder; no test of the program may log the value of the bench.

**R2. P3. Unit case 31 cannot tell whether the line of XI4 names the id of the place.** `crates/pero-engine/src/tests/notice.rs:342`. Reference: XI4 (“the space, the id of the place, and `error_line` of the error”), test case 31. The stand-in fails the removal with `CommandError::NotOwned { command }`, whose own text holds the id, so `line.contains(id)` holds also when the engine does not name the id. The seeded fault `remove_error_log_no_id` survived. Owed, at the unit level: an error whose text holds no id, or the id asked for twice in the line.

**R3. P3. No test tells the order of the second and the third check of XA2.** `crates/pero-engine/src/notice.rs:374` to `:389`; no test. Reference: XA2; F5 of design review 1, which is still open after the development. The code has the order of XA2 (the reserved name before the lookup). The seeded fault `workdir_before_reserved` survived both levels. Owed: one unit test with a command that has a reserved secret name and a working directory that is not found, whose detail is that of the reserved name; or a form of acceptance case 16 through specification review.

**R4. P3. Unit case 29 catches a missing timeout check only by never ending.** `crates/pero-engine/src/tests/notice.rs:187`. Reference: XA2, test case 29; `CLAUDE.md`, “Tests and time” (a watchdog ends a failing test). The launcher of its bench is given no end for the command, so an engine that starts a command without a timeout waits for ever; with the seeded fault `no_timeout_check` the test ended on my time limit (exit code 124) and not on an assertion. The unit tests of the crate have no watchdog, which is older than this task. Owed, at the unit level: `auto` on the launcher of case 29, so that its assertions fail.

**Note for the crate `pero-state`, no finding against this change.** `crates/pero-state/src/command_store.rs:54` says that a caller calls `remove_command` once more after `CommandError::RemoveFolder`. XR2 of this specification and U5 of the 117 specification say that the call is not repeated and the place stays until the next start of the daemon. The code follows XR2 (`crates/pero-engine/src/notice.rs:342`). One of the two texts should follow the other; that is a task of the state crate or a question for the person.

## 1. The change against the specification

No departure found. Statement by statement:

- **4.2, 4.3.** The two constants, `Notice` with private members and its three methods, `NoticeReport`, `NoticeCommand` (`#[non_exhaustive]`, with `new` and `succeeded`), `notice_environment`, the two error enums with their messages, and the derives are the text of the specification (`notice.rs:22` to `:174`). All eight items are exported from the root (`lib.rs:81`). The `impl` block has five type parameters and exactly the three bounds (`notice.rs:192`).
- **Section 7, XD6.** The pattern names all nine members of `Engine` and has no `..`; it ends with `held: _` (`notice.rs:208`), under the comment of the specification. The struct literal of the unit tests names `held` too (`tests/notice.rs:166`).
- **XC1 to XC7.** An unknown space and an empty list return before any call, any task and any line of the log (`notice.rs:220` to `:229`); the list is read once; the answer of the task is the report, a task that ended without one is `Gone` (`:268`). Nothing is checked of the text, the workflow or the source root.
- **XL1 to XL3.** One loop, one command at a time, whatever its end (`:316`); one attempt with the number 1.
- **XA1 to XA6.** The clock is read for `started_at` (`:330`); the five checks are in the order of XA2 (timeout, reserved name, lookup on a blocking thread, place, secrets); the launch has the fields of XA3 (`:491`); `start` is called once; a start failure is recorded with `record_start_failure` and `error_line`.
- **XP1 to XP5.** The id number n is `RunId::new(self.clock.now(), self.entropy.wrapping_add(self.made))`, the count is raised for every id that is made, whatever the store answered, and one command makes at most `NOTICE_ID_TRIES` ids (`:395` to `:406`). An error that is not `IdTaken` ends the command at once. The paths of a place go into the launch only.
- **XV1 to XV3.** `notice_environment` is `base_environment` and the four variables; `PERO_WORKFLOW` is always set, with the empty text for no workflow; `PERO_MESSAGE` is the line of the text, cut at `NOTICE_TEXT_MAX` − 3 bytes between two characters with `...` after it, and the length is that of the line (`:178`). It is called once for a call. No variable of a run is set.
- **XS1 to XS6.** The provider is called only for a command with secrets, once, after the place is made; the values go into `env` and `mask`, in the order of the keys of the answer, and are moved into the launch (`:478` to `:503`).
- **XE1 to XE6.** An error of the wait is logged and the result decides; `command_result` is read once; a usable result is one with the key and the attempt of the command; everything else is lost with the moment of the clock after the read and the three details of XE4 (`:446` to `:465`).
- **XR1 to XR3.** One `remove_command` for every place, on every path after the place was made; an error is one line and nothing more (`:342`).
- **XN1 to XN4, XT1 to XT6.** The task gets clones of the store, the provider, the launcher and the clock and nothing of the gate, the history or the held list; it is started with `spawn_local` at the first poll; no timer, no sleep, no stopper; nothing is remembered.
- **XI1 to XI5.** Four lines, at the levels and with the parts that the statements list; every text of an error goes through `error_line`.
- **XD1 to XD5.** The file has no `std::fs`, `std::env`, `std::process`, `send_signal`, no `static`; nothing that existed is changed.

Behaviour that the specification does not ask for: none found.

## 2. The developer's readings

- **The wording of the lines of the log is the developer's own.** Agrees: the specification fixes the level and the parts of each line and no text. Each line holds the parts of its statement; the lines of XI3 and XI4 name the space and not the workflow, as the statements list.
- **The line of XI1 is written by the call, before the task starts.** Agrees: no statement places it, and XT1 gives the task 5.2 to 5.8, which the log (5.11) is not part of. A call that is dropped after its first poll, and a call that ends as `Gone`, have written it.
- **After `Gone` the place of the command under way stays.** Agrees: XR3 speaks of `Ok` only. It is F3 of design review 1; nothing is built for it, and the sweep at the next start removes it.
- **`notice.rs` has 505 lines against the 300 of section 11.** Agrees: section 11 gives a guess of the size and no limit. It is one file that is read in one sitting; about 190 lines are types, errors and comments.
- The readings 3 to 6 and 8 of the notes (the sixteen tries, the attempt compared with the number of the attempt, the moment of a lost command, the removal after a start failure, `one_line` for F8) agree with XP2, XE3, XE4, XR1 and XV1.

## 3. The two unit tests of the ruling, and secret values

- **B.1, `case_35_the_lines_of_the_log`.** Real. The first command names `TOKEN`, the test asserts that the value was fetched and is the mask of the launch, and the loop at `tests/notice.rs:583` compares the lines. With the fault `secret_in_warn_line` (the ordinary line of XI2 with the value after it) the test fails at `tests/notice.rs:584` with `a secret value: … ended with exit_code [tok-unit-not-real]`; with `secret_in_detail` it fails at the same line; with `secret_log_with_space` it fails on the count of the lines. Its one gap is R1.
- **B.4, `case_32_an_error_of_the_store_that_is_not_id_taken`.** Real. With the fault `id_no_count_on_error` it fails at `tests/notice.rs:377`: the second command asked for the id number 0 again. No acceptance test sees this fault, as the ruling said.
- **Secret values.** `SecretValue::expose()` is called in one function, where `env` and `mask` are built (`notice.rs:487`), and both are moved into the launch. No `log` macro has a secret value, the text of a command, the text of the notice or a value of a variable among its arguments. No error of this task holds one. The engine writes no state file for a notice; the wrapper writes the result and the masked log into the place, which is removed.

## 4. The shared test support

`tests/support.rs`: `Bench::with_space` and `Bench::provider` are new; the body of the private `Bench::build` moved into the private `Bench::assemble`. `Bench::bare()` and `Bench::with_own_apps_root()` make the same folders, the same space file and the same configuration as before, and `Bench::engine()` gets the same provider. No older unit test changes its meaning; the 98 older tests pass. Section 10 says that the file “may get additions”: the move is more than an addition in the letter and changes nothing.

## 5. Interplay with 202 and 203

- The notice shares with a run the helpers of the crate (`open`, `record_result`, `record_lost`, `record_start_failure`, `one_line`, `error_line`, `is_reserved`, `base_environment`), `StepStartError` and the two detail texts, so a command of a notice ends with the same words as a command of a run.
- It shares nothing else: not `notify_commands` and the silence of 202 (the list is `Space::notify_failed()` alone), not the gate, the history or the held list, not `Engine::adopt`. A notice has no marker and is never adopted.
- **An id or a place.** A place is `commands/<id>` in the data root; the folder of a run is another tree, and the store keeps the ids of places apart from runs, so a notice and a run with an equal id do not meet. Another user of `commands` (the probe of a check) that made the same id gives `IdTaken`, and the notice takes its next id (XP2). Two calls at once are acceptance case 22.

## 6. Errors

`NoticeError` and `NoticeCommandError` are `thiserror` enums named `…Error`, not `#[non_exhaustive]`, with the failing value in the fields and the cause of `Place` as `#[source]`. The messages start in lower case, have no full stop, name the value and hold no secret value. No `anyhow`, no `Box<dyn Error>` and no `String` as an error in a signature. No `unwrap`, `expect`, `panic`, `todo`, `unreachable`, `unsafe` or print outside the tests.

## 7. Seeded faults

All faults were seeded in a scratch copy of the tree, into `crates/pero-engine/src/notice.rs` only, chosen at run time by an environment variable, built into a build folder of its own. They ran against the eleven unit tests of the notice, each in a process of its own under a time limit, and against `engine_notice`. No fault ran against `engine_notice_real`. The copy without a fault passes everything (11 unit tests, 56 of 56).

**Seeded 94: 91 at run time and 3 that must not compile. Caught 91. Survivors 3.**

The table holds the 91 that were caught; the three survivors follow it.

| Group | Faults | Caught by |
| --- | --- | --- |
| The call | an unknown space answers with an empty report; an unknown space or an empty list writes a line; an empty list makes a place; an equal notice is answered from memory; no task is started; `Gone` answered as `Ok` | unit 33, 34, 35; acceptance 2, 3, 22, 23 |
| The list | the list stops after a failed command; the report in reverse order; keys counted from 1 | unit 29 to 32, 35 to 37; acceptance 1, 4, 5, 8 to 23, 25, 26 |
| The notice | the first workflow wins; the first source root wins; `succeeded` by the exit code | acceptance 5, 17, 24 |
| The start | no timeout check; the place before the checks; the reserved name by sorting; a reserved name let through; no source root for the lookup; the secrets before the place; `started_at` from the time of the call; attempt 2; a fixed timeout; no grace; no process recorded | unit 29, 30 to 32, 35, 36; acceptance 1, 8 to 12, 14 to 19, 25 |
| The ids | the count starts again for every command; always the same id; 15 tries; 17 tries; a saturating sum; the time of the call for every id; a further id after an error that is not `IdTaken`; the id of such an error not counted; one count for all calls | unit 30 to 32; acceptance 1, 11, 13, 15, 19 to 23 |
| The environment | `PERO_RUN_ID` set; `PERO_WORKFLOW` left out; the length measured before the replacement; cut at 4096 and the mark after it; the cut moved up to the next character; no mark; the path of the place in the environment | acceptance 1, 5, 6, 7, 14 |
| Secrets | a value in the line of XI2; in a line with the space; in the detail; an empty mask; the mask in the order of the command; the provider called without secrets; the values not in the environment; the text of the notice in the mask; the values of one command given to the next | unit 35, 37; acceptance 1, 4, 5, 13 to 18, 21, 23, 25 |
| The end | a foreign result taken; a lost command ended at its start; at the end of the foreign result; the wait decides; an error of the wait stops the list; the result read twice; `command_log` called; `sweep_commands` called; the result read after a refused launch; the stopper called | unit 30 to 32, 35, 37; acceptance 1, 4, 5, 8 to 18, 20 to 23, 25, 26 |
| The removal | twice; again after an error; an error stops the list; an error changes the attempt; none after a lost command; none after a start failure; all at the end of the call; a guard removes the place when the task is dropped | unit 30, 31, 32, 37; acceptance 1, 10 to 13, 15 |
| The log | no line of XI1; at `warn`; without the workflow; a wrong count; with the text of the notice; with the variables; no line of XI2; at `info`; for a command that ended well; without the detail, the workflow, the reason, the key; with the text of the command; no line of XI3; with the raw text of the error; without the key; no line of XI4; without the space; at `info`; without the text of the error | unit 31, 35 |
| The bounds, compile | a bound `Gate` on the gate; `RunStore` on the store; `HistoryStore` on the history | the unit tests do not compile (`E0599`) |

Of the 88 caught at run time, 37 are caught by the unit tests alone (every fault of the log, the calls of the store, the removal that fails, B.1 and B.4), 32 by `engine_notice` alone and 19 by both.

**Survivors.**

| Fault | Statement | A test is owed |
| --- | --- | --- |
| `workdir_before_reserved`: the lookup before the check of the reserved names | XA2 | Yes, one unit test, or a form of acceptance case 16 through specification review (R3; F5 of the design review) |
| `secret_log_without_space`: a `debug` line with the secret values and without the space | XS5, XI5, ruling B.1 | Yes, at the unit level: case 35 over every line of the recorder (R1) |
| `remove_error_log_no_id`: the line of XI4 without the id of the place | XI4 | Yes, at the unit level: case 31 with an error whose text holds no id (R2) |

One fault, `no_timeout_check`, is caught only because the test never ends (R4).

## Reading cases 38 to 44

- **38.** Holds: the block, the three bounds, the pattern without `..` under its comment.
- **39.** Holds: `git diff --stat origin/main HEAD -- crates Cargo.toml Cargo.lock` names only the five files; in `lib.rs` the line `mod notice;`, the exports and the text at the head.
- **40.** Holds: `spawn_blocking` for the lookup, the three store methods awaited in place, no `std::fs`.
- **41.** Holds: a search of `notice.rs` for `command_log`, `sweep_commands`, `stopper`, `StopFn`, `sleep`, `send_signal`, `std::process`, `std::env`, `SystemTime`, `Instant` finds nothing; every moment is `self.clock.now()`.
- **42.** Holds, as section 3 above says.
- **43.** Holds: `Engine` has no new member, the crate no new `static`; what a call holds lives in its task.
- **44.** Holds: both targets take `support` in with `#[path]` and `#[allow(dead_code)]`; `git diff --exit-code 7b59430 HEAD -- tests/acceptance/tests/engine_notice tests/acceptance/tests/engine_notice_real` shows nothing; the branch adds exactly those eleven files under `tests/acceptance/` and changes no other; no file of the two folders holds `adopt`, `with_checker`, `pero_exe`, `get_program`, `get_envs` or `current_exe`, and none matches an error enum of the engine exhaustively.

## Notes for later tasks

- **205, the result check.** Whichever of 205 and 206 reaches main second changes four places: the first line of the `impl` block in `crates/pero-engine/src/notice.rs` gets the parameter `C` without a bound; the pattern in `notify_failed` gets the member of the checker, as `_`, and the crate does not compile until then (`E0027`); the struct literal of `bare` in `crates/pero-engine/src/tests/notice.rs` gets the member, with the alias `Bare` beside it naming the type of the checker or leaving it at its default; `case_33_the_method_is_there_with_every_collaborator_replaced` calls `with_checker`. The last one is the only test that shows the method on an engine with another checker, because the frozen tests build the engine with `Engine::new`, `with_gate` and `with_history` only. A command of a notice has no result check, so `notify_failed` does not ask the checker. If 205 reaches main first, the developer of 206 makes these changes at the update from main, which is a change of code after this approval and goes through code review again.
- **204, cancel.** Nothing of a notice is a run: it is not in the held list, its stopper is never taken, and a cancel cannot reach a command of a notice; its timeout and its grace under the wrapper bound it (XT3, XO2). A task that gives `Engine` one more member names it in the pattern of `notify_failed` and in the struct literal of `bare`.
- **222.** One call for every rejected file, the calls of one reload one after another from one task of its own, because the engine asks no gate and every call at once is one more wrapper outside every limit (F2 of the design review). The text is one line without a secret value, of the form that 220 gives, because `char::is_control` leaves U+2028 and the like in `PERO_MESSAGE` (F8). `.workflow(name)` for a valid name, `.source_root(root)` with the root of the rejected file, a fresh `getrandom` value for every call. The engine writes the lines of XI1 to XI4 itself; 222 writes its own text and what it wants of the report to the daemon log and into no answer of the API, because a detail may name a path of the data root. `Err(Gone)`: how far the list came is not known, and a place may stay until the next start. The engine remembers nothing: what is told once is built by 222.
- **300.** The engine is built over the one `FileStore`, which is what gives it `notify_failed`; on an engine over a store that is no `CommandStore` the call does not compile. `sweep_commands` at the start (117 U8) is what removes a place that a stopped daemon, a `Gone` or a failed removal left. The system space must be in the `Spaces` of the engine, or the answer is `UnknownSpace`. The call runs on the local runtime, in a task of its own, so that the start does not wait for the commands.
- **Publishing.** The whole workspace has not run on Linux for this task, neither in development nor in this review; the check of GitHub Actions is its first run there.

## What was run

All on the Mac of the loop (macOS, arm64). Every run had a time limit; the outputs are files under `target/cr1-206/`.

- In the worktree: `cargo test --locked -p pero-acceptance --test ops_wire_prune case_67`, first and alone: 1 passed.
- In the worktree: `scripts/check.sh` under `timeout 3000`: exit code 0, `all checks passed`, 100 test programs with `test result: ok`, none failed. In it: the unit tests of `pero-engine` 109 passed, `engine_notice` 56 passed, `engine_notice_real` 2 passed. The worktree stayed clean.
- `engine_notice_real` ran only there, once, on the committed tree, not interrupted; `pgrep -fl "pero wrapper"` found nothing before and after.
- In a scratch copy of the tracked tree, with its own build folder, `--locked --offline`: `case_67` first and alone (1 passed); the build of the unit tests and of `engine_notice`; the copy without a fault (11 and 56 passed); the faults of section 7; three `cargo check -p pero-engine --tests` for the bounds.
- The git checks of the reading cases 39 and 44.

## What was not run

- Nothing on Linux, and no container. The developer ran there the format check, the lint, `case_67`, the unit tests of the engine and three rounds of the two new targets on the same commit, and the change has no code that differs by system. The whole workspace on Linux is left to the check at publishing.
- No fault against `engine_notice_real` (ruling, part C), and no second run of it.
- The faults did not run against the 98 older unit tests or the older acceptance targets.
- The `pero` binary was never started by hand.

## Left on disk

Nothing of these can be removed without `rm`, so it stays, all under `target/cr1-206/` in the worktree, ignored by git:

- `tree/`: the scratch copy of the tracked tree, in which `crates/pero-engine/src/notice.rs` is the file with the seeded faults; its first line says so.
- `run/` (the script and the lists of the faults), `logs/`, `faults-0/` and `faults-2/` (the results).

The scratch build folder was removed with `cargo clean` (1.9 GiB). The build output of the worktree's own `target` was not cleaned. No container was started and no volume touched. `~/.pero` does not exist, at the start and at the end.

## Rules and slips

- Nothing was pushed, no pull request, no `rm`, no `kill`. No command was refused by the permission check. No tracked file other than this review was written.
- **The order before the real target.** I started `scripts/check.sh` without first running the unit tests and `engine_notice` by themselves in my session; I relied on the developer's green runs of both on the same commit. Inside the check cargo ran `engine_notice`, then `engine_notice_real`, and the unit tests of the engine after them. All were green.
- **A fault that failed for the wrong reason.** The first form of my known fault `secret_in_warn_line` also dropped the detail of the line, so case 35 failed on another assertion. I repaired the fault, built again and ran it again; `faults-2/` holds the result that counts, and the entry of that fault in `faults-0/` does not.
- Five `grep` commands printed far more than I needed, and three commands named files that do not exist.
