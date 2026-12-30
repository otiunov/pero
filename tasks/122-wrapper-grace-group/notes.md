# 122-wrapper-grace-group: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, this file, and the section `## 122-wrapper-grace-group` of `docs/open-questions.md`. No product code and no test code was written or committed.

### What the design is, in short

After the termination signal the wrapper looks: first at the shell (`process_start`), and only when the shell has ended at its group (`process_group_has_members` of 017). The wait ends when the group is empty or the grace has passed. While the shell runs it waits for the notification of its end and for the end of the grace, as in 120; once the shell has ended and the group is not known to be empty it also wakes every `GROUP_POLL`, one second, on the clock. Every stop ends with one kill of the group right before the shell is collected. “Cannot tell” is no answer: the wrapper asks again at its next look, and the grace bounds the wait. After the kill at the end of the grace nothing looks at the group and nothing waits on the clock.

### What came from reading

- The concept (Reliability and Stopping, Process tracking, Process group per step, the lightness budget), `CLAUDE.md`, the sections of `docs/later.md` on containers.
- The specifications, the reviews and the test cases of 120, 121 and 017 where they touch the stop sequence, and the note of 132 for the wrapper (it asks nothing of this task).
- The merged code of `crates/pero-wrapper`: `sequence.rs`, `shell.rs`, `command.rs`, `capture.rs`, `signals.rs`, `lib.rs`, and the unit tests in `src/tests/sequence.rs`, `support.rs`, `stopping.rs` and `capture.rs`. Each unit test of the stop sequence was traced by hand against the new statements; section 9.4 of the specification says which change.
- The frozen acceptance targets `wrapper_run` and `wrapper_logs` and the harness (`wrapper.rs`, `wait.rs`, `clock.rs`). Each case that stops a step was traced by hand against the new statements; section 7.5 of the specification is the result.
- Everything about Linux. Nothing of this design was run on Linux.

### What came from a run

All runs were on macOS (Darwin 27.3), on the machine of the loop, under load from other sessions.

**The prototype.** A throwaway program, `target/design1-122/proto/` (one file, 294 lines, with a path dependency on `crates/pero-platform`; not part of the workspace and not committed). It is not a wrapper: it has no clock, no `sequence.rs` and no capture. It starts `/bin/sh -c` or `/bin/dash -c` with `process_group(0)`, holds the child in one value, and carries out by hand the steps that the design puts in a row: the termination signal for the group, looks with `process_start` and `process_group_has_members`, the kill of the group, and the collection. The value that holds the child is the only thing that can signal, it signals only its own child’s id, and collecting consumes it, so nothing can be sent afterwards. Every command of the prototype ends by itself within 5 seconds.

It was run three times: a build, three rounds, and 100 rounds for each shape and each of the two shells (`target/design1-122/run-2.txt`). What the 100 rounds showed:

| Shape | What was looked at | `/bin/sh` | `/bin/dash` |
| --- | --- | --- | --- |
| `exec sleep`, one process | The first look after the shell had ended said “no member” | 100 of 100 | 100 of 100 |
| TRAP of 120 (the trap waits for its child, exits with 7) | The same | 100 of 100 | 100 of 100 |
| Both of the above | The kill of the group whose only process is the ended, held leader is answered “no such process”, and a look after it says “no member” | 100 of 100 | 100 of 100 |
| `sleep 5 \| sleep 5`, stopped right after the start | The first look after the shell had ended said “a member” | 34 of 100 | 32 of 100 |
| The same | The longest time from the end of the shell to an empty group | 5.0 s | 5.0 s |
| `cd . && sleep 5; true` | The first look said “a member” | 7 of 100 | 50 of 100 |
| LINGER (the child ignores the signal) | The first look said “a member”, and so did the looks after `pong1.txt` and `pong2.txt` | 100 of 100 | 100 of 100 |
| LINGER | A look directly after the kill of the group still said “a member” | 12 of 100 | 49 of 100 |
| LINGER | The longest time from that kill to an empty group | 106 ms | 117 ms |
| LINGER | `survived.txt` was written | never | never |
| FINISH (the child ends when `go.txt` is there) | The first look said “a member”, and so did the look after `term.txt` | 100 of 100 | 100 of 100 |
| FINISH | After `saved.txt` the group was empty within | 1 ms | 13 ms |
| STUBBORN of 120, after the kill of the group and of the shell | The first look after the killed shell had ended said “a member” | 0 of 100 | 1 of 100 |

What the design takes from it:

- The frozen cases whose step is one process or TRAP find their group empty at the first look, so they need no move of the clock (specification, 7.5).
- A look right after a kill cannot tell a missed process from a dying one, which is one of the reasons for GD7.
- The 5 seconds of the pipeline are a process that the termination signal missed while it was being created (014 SG4 on macOS). The look sees it as a member; with this design such a stop waits for it and kills it at the end of the grace (GL4).
- A first look that still finds a dying member is common for commands of several processes; such a stop ends one poll later (GL2).
- The cost of a look under load (GN5): the longest of 100 looks at a group with a member and its ended leader took 105 microseconds under `/bin/sh` and 6.4 milliseconds under `/bin/dash`; the longest look at a group whose only process is the ended leader took 1.9 and 24.6 milliseconds. Only the longest look of each series was recorded here; 017 measured 21 to 42 microseconds on a quiet machine.
- In the list `cd . && sleep 5; true` under `/bin/dash` the longest time from the end of the shell to an empty group was 5.0 seconds too, which is taken to have the same cause as in the pipeline; under `/bin/sh` it was under a millisecond.

**The three new commands, to their own end.** LINGER, FINISH and LINGERLOG, with the exact texts of `test-cases.md`, were run once each under `/bin/sh` and under `/bin/dash` with no signal at all, in folders under `target/design1-122/len/`: each ended by itself after 22.8 to 23.0 seconds, wrote `survived.txt` or `saved.txt` at its end, answered its ping, and wrote two different ids to `shell.txt` and `child.txt`; the output of LINGERLOG was `before`, `alive`, `survived`.

### What did not run

- **Linux, entirely** (specification, GU1, GU4, GU5).
- **A real `pero wrapper` with the new sequence**: there is no such code yet. The file clock, the capture next to the wait, and the acceptance cases are first run by the acceptance tests of the developer (GU2).
- **The function `checked` of the new acceptance target** (TR2, GU3).

### Signals

The prototype sent the termination signal and the kill through `pero_platform::send_signal`, only to the process group and the process of a child that it had started itself with `process_group(0)` and still held (120 X8). No signal was sent from a shell, by any command, and none with the signal number 0. No command ran as root. No process of another session was touched.

### Leftover looks

After every run: `pgrep -fl 'design1-122-proto|pero wrapper'`. It found nothing at any time; the last look, after everything was written, found nothing.

### What is left under `target/`

`target/design1-122/`, about 13 MB, ignored by git and not committed:

- `proto/Cargo.toml`, `proto/Cargo.lock`, `proto/src/main.rs`: the prototype. Its build output was removed with `cargo clean --manifest-path target/design1-122/proto/Cargo.toml`.
- `build.txt`, `run-1.txt`, `run-2.txt`: the output of the build and of the two runs.
- `run/`: 1 442 small folders, one for each round, with the files that the commands wrote.
- `len/`: the six runs of the three commands to their own end, and the texts of the commands.

Nothing was deleted with `rm` or in any other way than the one `cargo clean` above. The folder can be removed by a person, or by `cargo clean` of the worktree.

### For the design reviewer

- Section 7.5 of the specification is the argument that no frozen test changes. It rests on reading for the paths and on the prototype for the one fact that reading cannot give: that the group of a one-process step and of TRAP is empty at the first look.
- Three assumptions are marked for the person (GA1 to GA3). None of them has to be answered before development.
- The task proposes no split and needs no task in another crate.

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` at design iteration 1 (approved in `design-review-1.md`), before development. The implementation of the stop sequence was not read. Before the tests were written the branch was updated with main c9908ff by a merge commit, 65e50dd, without a conflict.

### Files

All new, in the new target `tests/acceptance/tests/wrapper_grace_group/`. No file that existed under `tests/acceptance/` was changed, and no manifest and no lock file: Cargo finds the target by its `main.rs`.

| File | What it holds |
| --- | --- |
| `main.rs` | The rules of the target (process safety, time) and the list of its modules |
| `support.rs` | The commands LINGER, FINISH and LINGERLOG, byte for byte as `test-cases.md` has them (compared by a script); the case with its sandbox, its launcher and the folders `work` and `attempt`; the waits for a file, the lookup of a process, the result, the log; `checked` (TR1 to TR3); `wrapper_ends_with_0` (TR4) |
| `wait.rs` | Cases 1 and 2 |
| `request.rs` | Case 3 |
| `output.rs` | Case 4 |
| `poll.rs` | Case 5 |

### Tests

One test for each case of kind A, five in all. Each is `#[tokio::test(flavor = "local")]`.

| Test | Case |
| --- | --- |
| `wait::case_1_a_child_that_outlives_the_shell_is_waited_for_until_the_grace_has_passed` | 1 |
| `wait::case_2_when_the_child_has_finished_its_work_the_stop_ends_one_poll_later` | 2 |
| `request::case_3_a_second_stop_request_during_the_wait_for_the_group_changes_nothing` | 3 |
| `output::case_4_what_a_member_writes_while_the_wrapper_waits_for_it_reaches_the_log` | 4 |
| `poll::case_5_the_poll_is_one_second` | 5 |

**None is skipped on either system.** No test has a condition on the system, an `#[ignore]` or an early return: each of the five runs on Linux and on macOS, and a case that cannot do its work fails.

The filter `case_1` of command case 61 selects the test of case 1 and no other: no other test name and no module name of the target holds that text. After that command the run must say “1 passed” (design review 1, F8).

### How the text of the cases was read

Nothing had to be guessed. Four places where the wording leaves a choice, and what was taken:

- **Which steps run inside `checked`.** `test-cases.md` says “steps 2 to the last but one”, and TR1 says “everything between `Launcher::start` and `wait_wrapper`”. For cases 1 to 3 both give the same. Case 4 has one step after “the wrapper ends with 0”, the read of the final log, so there TR1 decides: steps 2 to 9 run inside `checked`, step 10 is `wait_wrapper`, and step 11 reads the log after it. In case 3 the stopper is taken in step 1, before `checked`, and both requests are made inside it.
- **The assertions on the result and on the processes** (step 8 and 9 of case 1 and the like) are part of the checks and run inside `checked`, so a case that fails on one of them still lets its wrapper go.
- **“Wait until the log has n lines”** waits for at least n lines, as the support of 121 does, and the case then asserts that the look holds exactly n. In step 3 of case 4 the whole look is compared with the one line; in step 6 the count is 2 and the second line is compared.
- **Case 5** starts no process. It is `#[tokio::test(flavor = "local")]` all the same, because `test-cases.md` says so of every acceptance case.

Kept as the design review asks: both values of `ended_at` in step 8 of case 2 (T0 + 60 s or T0 + 61 s), and no move of the clock after step 9 of case 4.

### `checked`

`fn checked<T>(case: &Case, started: &StartedStep, checks: impl FnOnce() -> T) -> T`, as TR1 to TR3 and “What the support of the new target gives” say: the checks run inside `std::panic::catch_unwind` with `AssertUnwindSafe`. When they panic, it takes `started.process()`, converts the id with `Pid::new` and the start with `ProcessStart::from_str`, and calls `wait_for`, inside a second `catch_unwind`, with a look that first moves the clock of the sandbox by 3600 seconds and then answers whether `pero_platform::process_is_alive` is `Ok(false)`. A step without a process, and an id or a start that does not convert, leave nothing to wait for. The panic of the second wait is dropped, and the first one goes on with `std::panic::resume_unwind`. It uses only what exists: `wait_for`, `TestClock::advance`, `StartedStep::process()`.

It was not run (GU3 stays unverified until the developer’s first failing run).

### Signals

The tests send no signal. No file of the target holds the text `kill` in any spelling, `send_signal`, `Launcher::new`, `StartedStep::wait` or the crate-root `pero_wrapper::request_stop` (checked with `grep -i`; review case 52). For that reason the comments of the target say “ended by force” where the specification says “killed”. `request_stop` appears twice, both times as `stopper.request_stop()` in case 3 (XG2). A process id that a command wrote to a file is only looked up with `process_start` and `process_is_alive`. `checked` moves the clock and reads the state of the wrapper process.

### Built, not run

**The new tests were not run**, not against the product and not against a stand-in: the merged wrapper has the old stop sequence, and a wrapper left under a standing test clock never ends by itself (XG7; design review 1, F4). Their first run belongs to the developer, in the order of command cases 60 to 62.

The target cannot build against the product before development, because `pero_wrapper::GROUP_POLL` does not exist yet. No stand-in for it is anywhere in the source tree. So that a frozen test does not fail to compile for another reason, the target was **compiled, and only compiled**, in a scratch workspace that is not part of the workspace of Pero and is not committed: `target/acc-122/check/`. Its package `acc122-check` has one test target whose path is the `main.rs` of the new target; its stand-in crate `standin` re-exports the real `pero-wrapper` by path (`pub use real::*;`) and adds the one constant of section 4.1 of the specification; `pero-acceptance`, `pero-contracts` and `pero-platform` are the real crates by path, and the lock file is a copy of the one of the workspace. There, with `--offline`:

- `cargo check --tests`: no error and no warning.
- `cargo clippy --all-targets -- -D warnings`, with the `clippy.toml` of the workspace (`CLIPPY_CONF_DIR`): green on macOS.
- The same with `--target x86_64-unknown-linux-gnu`: green.
- That the linter really reads the package was tried once with a line in the scratch `lib.rs` that calls `std::thread::sleep`: it was rejected as a disallowed method; the line was taken out again.

No test binary of the new target was built (`cargo test --no-run` was not used), so nothing exists that could be started by mistake.

In the worktree: `cargo fmt --all -- --check` is green with the new files.

### The workspace check between the freeze and development

From this commit until the developer has added `pero_wrapper::GROUP_POLL`, every command that builds all test targets of `pero-acceptance` fails, and for this one reason: `cargo build --workspace --all-targets`, `cargo clippy --workspace --all-targets`, `cargo test --workspace`, `cargo test -p pero-acceptance` without `--test`, and so `scripts/check.sh` (at its step “rust: linter”). This is expected and is no fault of the tree. A single existing target still builds and runs: `cargo test --locked -p pero-acceptance --test wrapper_run`. The exact output of the build on this branch is under “After the commit” below.

### The existing targets

Run to see that nothing of them changed, each from its built test binary under an alarm of 900 seconds, with the output in a file:

- `wrapper_run`: 22 passed, 0 failed (`target/acc-122/existing-wrapper_run.txt`).
- `wrapper_logs`: 25 passed, 0 failed (`target/acc-122/existing-wrapper_logs.txt`).

Neither run reached its limit. `pgrep -fl 'pero wrapper'` and `pgrep -fl 'wrapper_run-|wrapper_logs-|wrapper_grace_group-'` found nothing before the runs and nothing after them.

### Nothing in the specification that could not be turned into a test

All five cases of kind A are written as they stand.

### What is left under `target/`

Ignored by git, not committed, nothing deleted with `rm` or in any other way than `cargo clean`:

- `target/acc-122/check/`: the scratch workspace of the compile check (`Cargo.toml`, `Cargo.lock`, `lib.rs`, `standin/`), and the output files `check-1.txt`, `check-2.txt`, `clippy-macos.txt`, `clippy-linux.txt`, `clippy-probe.txt`. Its build output, `target/acc-122/check/target/`, is left in place too: the loop was paused before it was cleaned, and the pause asks for no deletion. `cargo clean --manifest-path target/acc-122/check/Cargo.toml` removes it.
- `target/acc-122/`: `fmt-check.txt`, `existing-build.txt`, `existing-wrapper_run.txt`, `existing-wrapper_logs.txt`, and `build-after-commit.txt`.
- `target/debug/`: the build output of the worktree.
- `target/design1-122/` and `target/dr1-122/` with `target/dr1-122-frozen-trace.txt`: the designer’s and the design reviewer’s, untouched.

`cargo clean` in the worktree removes all of it.

### After the commit

The tests were committed as 0696b74. After it, once: `cargo build --workspace --all-targets --locked`, output in `target/acc-122/build-after-commit.txt`. It fails with the exit code 101, and for the one expected reason. Its only errors are these two, and it has no warning of its own:

```
error[E0432]: unresolved import `pero_wrapper::GROUP_POLL`
 --> tests/acceptance/tests/wrapper_grace_group/poll.rs:4:5
error[E0432]: unresolved import `pero_wrapper::GROUP_POLL`
  --> tests/acceptance/tests/wrapper_grace_group/wait.rs:13:5
error: could not compile `pero-acceptance` (test "wrapper_grace_group") due to 2 previous errors
```

Every other target of the workspace that the build reached had compiled or was compiling when it stopped; nothing else was reported. So the workspace check is red on this branch between the freeze and development, for this one reason, and turns green on that point when the developer exports `GROUP_POLL` as section 4.1 of the specification says.

### State at the pause of the loop

The main session paused the loop while the build above ran. The build came to its own end; nothing was started after it and nothing was interrupted. The acceptance tests of this step were finished and committed before the pause: the five tests, the support and the list above are complete, and nothing of step 2a is open. The only thing not done is the cleaning of the scratch build output named above, which the pause forbids.

## Development 1

Development, iteration 1. The stop sequence of `pero-wrapper` waits for the whole process group of the step after the termination signal, as `spec.md` section 5.1 says. No departure from the specification.

### Files changed

| File | What changed |
| --- | --- |
| `crates/pero-wrapper/src/sequence.rs` | `GROUP_POLL` (4.1). The function `stop` is rewritten by GW1 to GW15: the wait with its looks, the kill at the end of the grace, the wait after it, the last kill, the collection. The head comment describes the wait for the group. Every “Interim” comment is gone (GK6). |
| `crates/pero-wrapper/src/shell.rs` | The interface `Shell` has a fourth ability, `group_has_member`. `SignalGate::group_to_look_at` is the decision of GK2; `HeldShell::group_has_member` is the one function that names `pero_platform::process_group_has_members` (GK1). The new private error `GroupLookError`. |
| `crates/pero-wrapper/src/lib.rs` | The export of `GROUP_POLL` and the sentence of GK7. |
| `crates/pero-wrapper/src/tests/sequence.rs` | The scripted shell answers by the time of the clock (7.2), the new cases, the changed cases of 9.4. |
| `crates/pero-wrapper/src/tests/capture.rs` | Cases 34 and 35, the call of `Script::parts` with the clock, one comment (“swept”). |

Not changed: `capture.rs` (GC4), `command.rs`, `launcher.rs`, `adopted.rs`, `signals.rs`, `document.rs`, `encoder.rs`, `mask.rs`, `logfile.rs`, every manifest, `Cargo.lock`, everything under `tests/acceptance/`, `docs/open-questions.md` (no new question came up).

### How each send is guarded

Every signal of the sequence goes through `send_or_log`, then `Shell::signal`, then `SignalGate::send`, which refuses for a collected shell and for a shell without a usable id and builds the target only from the `Pid` that the `Child` value of the shell gave. The shell is collected only by `HeldShell::try_collect`, which marks the gate on a status and on an error.

| Send | Where | Why the shell is held |
| --- | --- | --- |
| `T→G` (GW1) | The first statement of `stop` after the read of the clock | `run` enters `stop` only after a `try_collect` that answered “not ended” |
| `K→G`, `K→P` (GW6, shell not ended or not describable) | After the wait loop, for `WaitEnd::GraceWithShell` | The wait loop calls `try_collect` only for a shell without a usable id (GW13), for which the gate sends nothing anyway; for a shell with an id it only looks (`process_start`, `process_group_has_members`), and both only read |
| The last kill `K→G` (GW8) | One place, right before the collection loop | It is reached only after a look that saw the shell as ended by `has_ended` (from the wait loop, or from the loop after the kill), and before the first `try_collect` of the collection loop. In the loop after the kill, a `try_collect` that gives a status or an error returns at once, so that path never reaches the last kill (list 3) |
| After the collection | Nothing | The collection loop only calls `try_collect` and waits for a notification; every return of `stop` follows a collection |

The look at the group (`HeldShell::group_has_member`) takes its id from `SignalGate::group_to_look_at`, which refuses for a collected shell and for one without a usable id, without calling the system. In `stop` it is called in the wait loop only, when the same look said “ended”, and the wait loop ends before any kill is sent (GK4).

Design review 1, F1: on both branches of GW6 the signals are sent first and the line “the grace of the step … has passed: its process group is killed” is written after them. On the branch with an ended shell the line stands between the last kill and the first `try_collect`, as the ruling says; the logger reads the clock there, which the ruling accepts for review case 43.

On the path GW3 (1) the look does not read the clock: (c) is skipped when (b) said “no member” (GW2 says “at most once”), so nothing stands between that look and the last kill.

### Unit tests, by case number

All in `src/tests/sequence.rs` unless noted, outside `real`, over the id 2147483647, a recorder and a `ManualClock`. The two assertions of every stop case (looks at the group only while the recorder holds exactly `[T→G]`; nothing asked or sent after the collection) are `State::assert_discipline`, called from `Scene::outcome`.

| Case | Test |
| --- | --- |
| 10 | `the_timeout_stops_a_shell_that_dies_of_the_termination_signal` (case 32 of 120) |
| 11 | `a_stop_request_stops_a_step_without_a_timeout` (case 37 of 120) |
| 12 | `a_member_that_outlives_the_shell_is_polled_until_the_group_is_empty` |
| 13 | `a_member_that_never_ends_is_polled_every_second_and_killed_when_the_grace_has_passed` |
| 14 | `a_clock_that_jumps_to_the_end_of_the_grace_ends_the_wait_for_the_group` |
| 15 | `a_grace_of_zero_kills_the_group_of_an_ended_shell_without_a_wait` |
| 16 | `the_poll_counts_from_the_look_and_never_passes_the_end_of_the_grace` |
| 17 | `a_group_that_cannot_be_told_once_is_asked_again_at_the_next_look` |
| 18 | `a_group_that_can_never_be_told_is_waited_for_until_the_grace_has_passed` (five variants) |
| 19 | The tests of cases 33, 34, 35, 40 and 41 of 120, each with `Group::Member` and the assertion of zero looks at the group |
| 20 | `a_shell_that_ends_within_the_grace_turns_the_wait_into_a_poll_of_its_group` |
| 21 | `a_shell_that_has_ended_when_the_grace_has_passed_is_not_killed` (both groups) |
| 22 | `a_second_request_during_the_wait_for_the_group_causes_no_look` |
| 23 | `a_shell_that_cannot_be_described_is_waited_for_until_the_grace_has_passed` (replaces 43 of 120) |
| 24 | `a_shell_that_cannot_be_described_and_dies_of_the_kill_gets_the_kill_once` (replaces 44 of 120) |
| 25 | `a_shell_that_cannot_be_described_once_is_asked_again_at_the_next_look` |
| 26 | `a_shell_that_cannot_be_described_at_the_end_of_the_grace_is_killed` |
| 27 | `the_last_kill_is_sent_once_when_the_collection_is_not_ready` |
| 28 | `a_collection_that_fails_is_met_only_after_the_last_kill` |
| 29 | `signals_that_the_system_refuses_do_not_change_the_wait_for_the_group` |
| 30 | `no_such_process_does_not_end_the_wait` |
| 31 | `nothing_is_sent_for_a_shell_without_a_usable_id` (case 25 of 120; its script now answers `LookError::NoUsableId`, design review 1, F8) |
| 32 | The tests of cases 30, 31 and 39 of 120, each with `Group::Member` and zero looks |
| 33 | `the_group_is_looked_at_only_for_a_held_shell_with_a_usable_id` |
| 34 | `tests/capture.rs`: `what_is_written_during_the_wait_for_the_group_is_captured` |
| 35 | `tests/capture.rs`: `reads_of_a_pipe_cause_no_look` |
| F2 (a), row 1 | `after_the_kill_a_shell_that_cannot_be_described_is_waited_for` |
| F2 (a), row 2 | `after_the_kill_a_shell_that_is_then_seen_as_ended_gets_the_last_kill` |
| F2 (b) | `after_the_kill_a_collection_that_fails_ends_the_sequence` |
| F2 (c) | `a_shell_that_can_be_described_again_and_runs_is_waited_for_until_the_grace_ends` |

Cases 42, 45, 46 and the others of 120 keep their values; the “Interim” notes and the word “sweep” are gone from the crate.

### What was run, on macOS

Output files are under `target/dev1-122/`.

- Command case 60, `cargo test --locked -p pero-wrapper --lib -- --skip real::`: 101 passed. It was green before anything else ran, and was run again after the last change to `shell.rs`. Then the whole library target: 112 passed.
- Command case 61: the built binary of `wrapper_grace_group` under an alarm, `case_1 --test-threads 1`: “1 passed” (F8). Then cases 2 to 5 one at a time, each 1 passed.
- Command case 62: the whole target five times in a row from its binary under an alarm, 5 passed each time, and a sixth time inside `scripts/check.sh`.
- Command case 63: `wrapper_run` 22 passed and `wrapper_logs` 25 passed, from their binaries under an alarm, and once more inside the check.
- Command case 64: `scripts/check.sh` green, 2410 tests passed, 0 failed, 0 ignored.
- Command case 65: `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` green.
- Frozen case 81 of 010: `grep -rn 'unsafe_code\|target_os' crates/pero-wrapper/src` finds nothing.

No run failed on a watchdog or hit its limit. After every run `pgrep -fl 'pero wrapper'` found nothing; the last look, with `pero daemon`, `pero_wrapper-`, `wrapper_grace_group-`, `wrapper_run-` and `wrapper_logs-` too, found nothing.

### Signals

No signal was sent by this session from a shell or by any code of its own. The only signals were those of the product inside the acceptance tests and of the frozen tests, for steps that those tests started. No unit test sends a signal or calls a function of the platform that looks at a group.

### What was not tested

- **Linux, entirely.** Nothing ran there; only the lint for the Linux target was run. The first run on Linux is the pull request check (GU1).
- `checked` of the acceptance target (TR2) never had to let a wrapper go, because no case failed (GU3 stays unverified).
- The three log lines of GE4 are checked by reading only (review case 48); the line of the grace was seen in the output of case 1.
- No mutant was run.

### Proposed tasks

None.

### What is left under `target/`

`target/dev1-122/` (output files of the runs above), the build output of the worktree, and the folders of the earlier steps, untouched. Nothing was deleted. `cargo clean` in the worktree removes all of it.

## Development 2

Development, iteration 2, after `code-review-1.md`. Only unit tests changed. **No line of product code changed**: `git diff --stat 42e2069 HEAD` names `src/tests/mod.rs`, `src/tests/sequence.rs`, the new `src/tests/trace.rs` and the task folder, and nothing else.

### F1 (P2): closed with unit tests

What was missing: nothing observed the log lines of the sequence or its reads of the clock.

**How the tests observe them.** A new test module, `src/tests/trace.rs`, keeps one trace of events for the thread of a test, in the order in which they happened:

- the scripted shell notes each look at the shell (`shell?`), each look at the group (`group?`), each try of the collection (`collect`) and each signal it is asked to send (`send Kill to Group`);
- the sequence under test gets a `NotingClock`, a `ManualClock` behind a wrapper that notes each read (`now`) and each sleep with its deadline; the test and the scripted shell read the `ManualClock` itself, so only the reads of the sequence are noted;
- the log lines are noted by one logger of the test binary, installed once, which passes each line of `pero_wrapper` to the trace of the thread that wrote it.

**Why this way.** The sequence receives nothing through which its lines could be seen: it writes to the `log` facade, and a seam for it would be a change of product code, which the review does not ask for. The facade has one logger for the process, and the unit tests run in parallel in one process. So the logger keeps nothing itself: the trace is a `thread_local`, each test runs on a thread of its own, and with `#[tokio::test(flavor = "local")]` the sequence runs on that same thread. A test sees only its own lines, whatever runs next to it and in whatever order; a thread whose test did not call `trace::start()` keeps nothing. The unit tests of `pero-api` capture their log in the same way. Nothing else in the crate installs a logger.

**The new tests**, all in `src/tests/sequence.rs`, over the scripted shell, the recorder and the id 2147483647, with no process and no signal:

| Test | What it holds |
| --- | --- |
| `at_a_look_the_clock_is_read_after_the_shell_and_its_group` | GW1, GW2, GW4: the stop begins with the read of the clock and `T→G`; every look after it is exactly “shell, group, clock, sleep” for an ended shell with a member, “shell, clock, sleep” for a running shell and for one that cannot be described |
| `an_empty_group_ends_the_wait_before_the_clock_is_read` | GW3 (order), GW8, GE4: a look that finds the group empty is followed by the last kill and the collection with no read of the clock and no line between them, also when the clock stands at the end of the grace (the shell ends at T0 + 63 s, at T0 + 70 s, and a member that is gone at a poll that falls on the end of the grace) |
| `the_line_of_the_grace_follows_the_signals_and_is_written_once` | GE4 with ruling F1, GW6, GW8: on the branch with an ended shell the exact order “shell, group, clock, `K→G`, the line, collect”; on the branch with a running shell “shell, clock, `K→G`, `K→P`, the line, shell, `K→G`, collect”; the line once on each, and no line before the grace has passed |
| `a_group_that_cannot_be_told_is_logged_once_in_a_stop` | GW12, GE4: ten and more failing looks at the group write one line, with the step key, the text of the error and of its source; a second run with an error without a source |
| `a_shell_that_cannot_be_described_is_logged_once_in_a_stop` | GW12, GE4: twelve and more failing looks at the shell, before and after the kill, write one line |
| `a_stop_that_finds_its_group_empty_writes_no_line` | GE4: no line in a stop that ends with an empty group within the grace |

**The four faults, seeded one at a time** with the reviewer’s own diffs (`target/cr1-122/faults/*/fault.diff`, applied with `git apply`), each built into a folder of its own (`target/dev2-122/mut`) and run only as the unit test binary without `real::`, under an alarm of 120 seconds; after each the file was put back with `git checkout -- crates/pero-wrapper/src/sequence.rs`. No acceptance target ran on a tree with a fault. Before: each left all tests green. Now, of 107 tests:

| Fault | Tests that fail |
| --- | --- |
| 1, the clock read before the looks | `at_a_look_the_clock_is_read_after_the_shell_and_its_group`, `an_empty_group_ends_the_wait_before_the_clock_is_read`, `the_line_of_the_grace_follows_the_signals_and_is_written_once` |
| 12, the grace tried before the empty group | `an_empty_group_ends_the_wait_before_the_clock_is_read` |
| 10, the line of the grace before the signals | `the_line_of_the_grace_follows_the_signals_and_is_written_once` |
| 17, every error of a look logged | `a_group_that_cannot_be_told_is_logged_once_in_a_stop`, `a_shell_that_cannot_be_described_is_logged_once_in_a_stop` |

The outputs are `target/dev2-122/f01-…/unit.txt` and the like.

### F3 (P3): taken

The scripted shell has a bound, `MAX_LOOKS` (10 000), on its looks at the shell, its looks at the group and its tries of the collection; the call beyond it panics with “the sequence spins”. No script comes near it. With the reviewer’s fault 13 (`now > grace_end`), run in the same way under an alarm of 120 seconds: the binary ended by itself in 1.3 seconds with 24 failed tests and 83 passed, where it ran without an end and grew to 1.5 GB before (`target/dev2-122/f13-grace-end-not-enough/unit.txt`).

### Not taken

F2 is the designer’s (the text of GE4). F4 is as specified and left.

### What was run, on macOS

After the commit, on the committed source (output under `target/dev2-122/`): the numbers are in the final report of the session, because they are measured after this file is committed. The order was: the unit tests without `real::` (107 passed), then all unit tests, then `scripts/check.sh`, the lint for the Linux target, the target `wrapper_grace_group` three times, `wrapper_run` and `wrapper_logs`. The scratch build folder `target/dev2-122/mut` was built again from the committed source, so no binary of a fault is left.

No signal was sent by this session. Nothing was deleted.

### What is left under `target/`

`target/dev2-122/` (outputs, the five fault folders with their outputs, and `mut/`, a build folder), next to what the earlier steps left. `cargo clean` in the worktree removes all of it.

## Development 3

Development, iteration 3, after `code-review-2.md`. Only unit tests changed. **No line of product code changed**: `git diff --name-status 42e2069 HEAD -- crates/` names only files under `crates/pero-wrapper/src/tests/`.

### F5 (P2): closed with the two unit tests of the review

Both are in `src/tests/sequence.rs`, over the scripted shell, the recorder and the id 2147483647, with the trace of development 2. The expected traces are those of the review (its reference model) and of GW7, GW8, GW10, GW12 and GE4; the code gave exactly them at the first run, so nothing was adapted.

| Test | Scene and what it holds |
| --- | --- |
| `after_the_kill_a_shell_that_runs_is_waited_for_without_the_clock` | `Script::with_limits()`; T0 + 60 s, T0 + 70 s: the three signals. Then the clock at T0 + 1 h and a notification: the sequence still waits without the clock, the records are still the three, the trace is exactly `[shell?]`. The shell ends with the signal 9: the trace is exactly `[shell?, send Kill to Group, collect, now]`, the records are the four |
| `a_shell_that_cannot_be_described_only_after_the_kill_is_logged_then_and_once` | `Look::FailsFrom(T0 + 71 s)`; at T0 + 70 s the look tells: the three signals, and the only line so far is the line of the grace. T0 + 71 s and a notification: exactly `[shell?, the line “cannot see whether the shell …”, collect]`. One more notification: `[shell?, collect]`. The shell ends: `[shell?, collect, now]`, the records are the three |

**The four faults, seeded one at a time** with the reviewer’s diffs (`target/cr2-122/faults/n…/fault.diff`, `git apply`), built into `target/dev2-122/mut`, run only as the unit test binary without `real::` under an alarm of 120 seconds, and the file put back with `git checkout -- crates/pero-wrapper/src/sequence.rs` after each. Each fails exactly one of 109 tests:

| Fault | Test that fails |
| --- | --- |
| n05, a read of the clock after the kill while the shell runs | `after_the_kill_a_shell_that_runs_is_waited_for_without_the_clock` |
| n20, the wait after the kill given up by the clock | `after_the_kill_a_shell_that_runs_is_waited_for_without_the_clock` |
| n06, a read of the clock after the kill when the shell cannot be described | `a_shell_that_cannot_be_described_only_after_the_kill_is_logged_then_and_once` |
| n22, the first error of the look at the shell after the kill not logged | `a_shell_that_cannot_be_described_only_after_the_kill_is_logged_then_and_once` |

The outputs are under `target/dev3-122/n…/`.

### F7 (P3): taken as a comment

`trace::start` now says that its logger must stay the only one of the test binary. No code changed there.

### Not taken

F6 (two lines inherited from 120) is not against this branch. F2 and F4 of review 1 stay.

### What was run

On the committed source, on macOS, in this order: the unit tests without `real::` (109 passed), `scripts/check.sh`, the lint for the Linux target, `wrapper_grace_group` three times, `wrapper_run`, `wrapper_logs`; the numbers are in the final report of the session. `target/dev2-122/mut` was built again from the committed source, so no binary of a fault is left. No signal was sent by this session and nothing was deleted.

### What is left under `target/`

`target/dev3-122/` (outputs and four fault folders), next to what the earlier steps left. `cargo clean` in the worktree removes all of it.

## Development 4

Development, iteration 4, after `code-review-3.md`. Only `crates/pero-wrapper/src/tests/sequence.rs` changed, by lines added at its end. **No line of product code changed**: `git diff --name-status 42e2069 HEAD -- crates/` names only files under `crates/pero-wrapper/src/tests/`.

### F8 (P2): closed with two unit tests, one for each scene of the review

Over the scripted shell, the recorder and the id 2147483647, with the trace of development 2. The expected traces are those of the review (its reference model) and of GW2, GW4, GW6, GW7, GW12 and GE4; the code gave exactly them at the first run, so nothing was adapted. At T0 + 60 s the look can be made twice, because the notification of the shell’s end is waiting: the helper `assert_first_looks` asserts the first look exactly, with its line, and every later look of that moment exactly without a line.

| Test | Scene |
| --- | --- |
| `the_line_of_the_group_is_written_in_a_stop_that_logged_the_line_of_the_shell` | `EndsOn::Terminate`, `Look::FailsBefore(T0 + 61 s)`, `Group::CannotTell(unsettled)`. T0 + 60 s: `[now, send Terminate to Group]`, then `[shell?, the line of the shell, now, sleep T0 + 61 s]`. T0 + 61 s: `[shell?, group?, the line of the group, now, sleep T0 + 62 s]`. T0 + 62 s: `[shell?, group?, now, sleep T0 + 63 s]`. T0 + 70 s: `[shell?, group?, now, send Kill to Group, the line of the grace, collect, now]`; records `[T→G, K→G]`; `exit` signaled 15; `ended_at` T0 + 70 s |
| `the_line_of_the_shell_is_written_in_a_stop_that_logged_the_line_of_the_group` | `EndsOn::Terminate`, `Look::FailsFrom(T0 + 62 s)`, `Group::CannotTell(unsettled)`. T0 + 60 s: the first look `[shell?, group?, the line of the group, now, sleep T0 + 61 s]`. T0 + 61 s: `[shell?, group?, now, sleep T0 + 62 s]`. T0 + 62 s: `[shell?, the line of the shell, now, sleep T0 + 63 s]`. T0 + 70 s: `[shell?, now, send Kill to Group, send Kill to Process, the line of the grace, shell?, collect, now]`; the three records; `exit` signaled 15; `ended_at` T0 + 70 s |

**The two faults, seeded one at a time** with the reviewer’s diffs (`target/cr3-122/faults/q0…/fault.diff`, `git apply`), built into `target/dev2-122/mut`, run only as the unit test binary without `real::` under an alarm of 120 seconds, and the file put back with `git checkout -- crates/pero-wrapper/src/sequence.rs` after each. Each fails exactly one of 111 tests:

| Fault | Test that fails |
| --- | --- |
| q03, no line of the group in a stop that logged the line of the shell | `the_line_of_the_group_is_written_in_a_stop_that_logged_the_line_of_the_shell` |
| q04, no line of the shell in a stop that logged the line of the group | `the_line_of_the_shell_is_written_in_a_stop_that_logged_the_line_of_the_group` |

The outputs are under `target/dev4-122/q0…/`. q01 was not seeded; the review does not ask for it.

### Not taken

The P3 backlog (F2, F4, F6, F9, F10, F11), as the main session said. Nothing else was changed.

### What was run

On the committed source, on macOS, in this order: the unit tests without `real::` (111 passed), `scripts/check.sh`, the lint for the Linux target, `wrapper_grace_group` three times, `wrapper_run`, `wrapper_logs`; the numbers are in the final report of the session. `target/dev2-122/mut` was built again from the committed source, so no binary of a fault is left. No signal was sent by this session and nothing was deleted.

### What is left under `target/`

`target/dev4-122/` (outputs and two fault folders), next to what the earlier steps left. `cargo clean` in the worktree removes all of it.

## Publish

Attempt 1, on macOS, before the one push of the task.

- **Merge.** `origin/main` (`29ab853`, with 102-workflow-cron and 021-contracts-run-list-next) merged into the branch without a conflict: the merge commit is `7384055`, on top of `6ba2247`.
- **Check on the merged tree.** `scripts/check.sh`: green, exit 0, **2639 passed, 0 failed, 0 ignored** in 60 test binaries; `wrapper_grace_group` 5 passed. `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: green. `cargo build --workspace --locked`: green. The two lines with “did not run” are those of `pero-config` (a name that is not UTF-8, which the macOS file system refuses); none belongs to this task.
- **Freeze.** `git diff --exit-code 8a0b196 HEAD -- tests/acceptance/tests/wrapper_grace_group`: empty, exit 0. `git diff --name-status origin/main...HEAD -- tests/acceptance/`: only the six added files of `tests/acceptance/tests/wrapper_grace_group/` (`main.rs`, `output.rs`, `poll.rs`, `request.rs`, `support.rs`, `wait.rs`).
- **Processes.** After the check, `pgrep -fl` found no `pero wrapper`, no `pero daemon` and no test binary of the wrapper. This session sent no signal and deleted nothing.
- **Not run.** Nothing ran on Linux: the job `check (ubuntu-latest)` of the pull request is the first Linux run of this code.

The outputs are under `target/publish-122/` (`check.txt`, `clippy-linux.txt`, `build.txt`, `merge.txt`, `fetch.txt`), ignored by git; `cargo clean` in the worktree removes them.
