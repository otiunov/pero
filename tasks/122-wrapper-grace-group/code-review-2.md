Verdict: changes requested

# Code review 2 of 122-wrapper-grace-group

Reviewed: the branch `task/122-wrapper-grace-group` at `b48e1c6` (development 2), as `git diff 3fd99bb b48e1c6` on top of what review 1 read: `crates/pero-wrapper/src/tests/trace.rs` (new, 91 lines), `src/tests/sequence.rs` (+395, −1), `src/tests/mod.rs` (+5) and the section “Development 2” of `notes.md`. Everything was run on macOS; nothing was run on Linux.

In short. Finding F1 of review 1 is closed, by unit tests alone, and F3 is closed. The product code is byte for byte that of `42e2069`, which review 1 found right; it still has no finding. What blocks is one new finding about the tests, of the same kind as F1 and found the same way: the wait after the kill of GW6 is seen by the tests through the record of the signals only, so four seeded faults against GW7 and GE4 pass every test. It is P2 by the rule that the main session gave for seeded faults. Two short unit tests close it with the support that development 2 built; no line of the product has to change.

## The findings of review 1

| Finding | State |
| --- | --- |
| F1 (P2), no test observes the log lines of GE4 or the reads of the clock | Closed. Point 1 below |
| F2 (P3), the text of GE4 still says “before it sends” | Open, the designer’s, backlog. The new test `the_line_of_the_grace_follows_the_signals_and_is_written_once` now holds the ruling of design review 1 (send, then log) on both branches, so the text of GE4 and a test of the task say opposite things until the text is corrected |
| F3 (P3), a spinning fault makes the unit tests run without end | Closed. Point 3 below |
| F4 (P3), the line of the grace for a shell without a usable id | Open, backlog, as before |

## Findings

### F5 (P2). The wait after the kill of GW6 is seen through the record of the signals only: four seeded faults pass every test

Where: `crates/pero-wrapper/src/tests/sequence.rs`. The tests that reach this wait are `no_such_process_does_not_end_the_wait` (1495), `after_the_kill_a_shell_that_cannot_be_described_is_waited_for` (1546), `after_the_kill_a_shell_that_is_then_seen_as_ended_gets_the_last_kill` (1574), `after_the_kill_a_collection_that_fails_ends_the_sequence` (1601), `a_shell_that_cannot_be_described_is_logged_once_in_a_stop` (1948) and the second part of `the_line_of_the_grace_follows_the_signals_and_is_written_once` (1855 to 1882). The lines of the product that are therefore held by reading only: `crates/pero-wrapper/src/sequence.rs` 261 to 275, the loop after the kill.

References: GW7 (“waits for the end of the shell without a limit … it reads no clock, waits on no clock and never asks (b)”), GE4 second point with GW12 (the first error of (a), once in a stop), GW8 and GW10 list 2 (the last kill follows a look that has seen the shell as ended); `CLAUDE.md`, “Findings and limits” (P2: a significant flaw in tests); the rule of the main session for seeded faults (a fault that no test catches is P2 when it breaks a statement of the specification).

What is wrong: each of these four faults leaves all 107 unit tests green, and no acceptance case can see it, because the cases read results and step logs only.

- (a) Fault n20, the wait after the kill given up by the clock. In the arm “the shell has not ended” the wrapper reads the clock and, when another grace has passed, leaves the wait: it sends the last kill for a shell that no look has seen as ended and goes to the collection. That breaks “without a limit” and “reads no clock” of GW7, and GW8. No test moves the clock after the kill, and none sends a notification that finds a described shell still running.
- (b) Fault n22, the first error of the look at the shell not logged when it first comes after the kill (GE4, GW12). The one test that reads this line uses `Look::Fails` from the start, so the line is written before the kill by the other call (`sequence.rs` 210), and the call at 268 is never the first.
- (c) Faults n05 and n06, a read of the clock in the wait after the kill, while the shell runs and when it cannot be described (GW7, “it reads no clock”). The only exact trace that passes through this wait is the one of line 1877, where the shell ends at the kill and the first look sees it as ended; the other five tests assert records, results or lines.

On the level. Taken alone I would call (c) minor: a value that is read and dropped changes nothing that a caller, a file or a signal can show. (a) and (b) change what is sent and what is logged, they are statements of this specification about code that this task wrote, and the rule is the one by which F1 was P2. I keep one rule for both reviews. What the tests do hold of GW7: nothing waits on the clock after the kill (fault n19, five tests fail), the group is not asked (fault 16, eight tests) and the collection stands in for a shell that cannot be described (fault 19, seven tests).

What closes it: unit tests only, with what exists (`Look::FailsFrom`, `scene.child.fire()`, the trace). I ran both scenes through my reference model, which is written from the specification alone; the traces below are what it gives (`target/cr2-122/model-scenes-2.txt`).

1. A described shell that runs after the kill. `Script::with_limits()`, the clock to T0 + 60 s and to T0 + 70 s, the trace taken. Then the clock far past another grace (the model used T0 + 1 h) and `scene.child.fire()`: the sequence still waits without the clock, the records are still the three, and the trace is exactly `[shell?]`. Then the shell ends with the signal 9: the trace is exactly `[shell?, send Kill to Group, collect, now]`, the records are the four. This fails with n05 and with n20.
2. A shell that cannot be described only after the kill. `look: Look::FailsFrom(after(71))`: the look at T0 + 70 s tells, so the two kills and the line of the grace follow. Then the clock to T0 + 71 s and a notification: the trace is exactly `[shell?, the line “cannot see whether the shell …”, collect]`; one more notification: `[shell?, collect]`; the shell ends: `[shell?, collect, now]`, the records are the three. The lines of the whole stop are the line of the grace and then the line of the shell, each once. This fails with n06 and with n22.

### F6 (P3). Two `warn` lines that 120 brought are read by no test

Where: `crates/pero-wrapper/src/shell.rs` 256 to 258 (“… was not sent to the …”), code of 120 that this branch does not touch; `crates/pero-wrapper/src/sequence.rs` 203, the line for a shell without a usable id in a stop.

References: GW14 (“120 S11, unchanged”: a signal that the system refuses is logged at `warn`), 120 S11 and K3; GW13.

Fault n18 (no line for a signal that was not sent) and fault n23 (no line for a shell without a usable id) pass all 107 unit tests. The first is a gap in the tests of 120, already on main, in code outside the diff of this task, so it is not a finding against this branch; the second is no statement of this specification, because GW13 puts the collection in the place of (a). For the backlog. With the trace of development 2 the first is one assertion in `signals_that_the_system_refuses_do_not_change_the_wait_for_the_group` or in `nothing_is_sent_for_a_shell_without_a_usable_id`, if the developer wants to take it along.

### F7 (P3). The one logger is installed with `unwrap` inside a `Once`

Where: `crates/pero-wrapper/src/tests/trace.rs` 38 to 45.

Reference: `CLAUDE.md`, “Output and log” (the `log` facade has one logger for a process) and “Findings and limits” (P3: minor).

Today this is right: nothing else in the test binary installs a logger (I searched the crate, `pero-contracts` and `pero-platform` for `set_logger`, `set_boxed_logger` and `set_max_level`: only these two lines). If a later test module installs one of its own, the `unwrap` panics inside `call_once`, the `Once` is poisoned and every test that starts a trace fails, or passes, by the order in which the tests happened to run. A sentence in the comment of `start` that this logger must stay the only one of the test binary would do. No action is needed now.

No other finding. Nothing of the levels P0 or P1.

## The six points

### 1. Is F1 closed?

Yes. Every item of “What closes it” of review 1 is held by a test, the four faults of F1 each fail at least one test, and the expected values of the six new tests are those of the specification.

The four faults, seeded again with my own diffs of review 1 (the unit tests without `real::`, 107 tests):

| Fault | Tests that fail |
| --- | --- |
| 1, the clock read before the two looks (GW2) | `at_a_look_the_clock_is_read_after_the_shell_and_its_group`, `an_empty_group_ends_the_wait_before_the_clock_is_read`, `the_line_of_the_grace_follows_the_signals_and_is_written_once` |
| 10, the line of the grace before the signals (ruling F1, GW8) | `the_line_of_the_grace_follows_the_signals_and_is_written_once` |
| 12, the end of the grace tried before the empty group (GW3, GE4) | `an_empty_group_ends_the_wait_before_the_clock_is_read` |
| 17, every error of a look logged (GW12, GE4) | `a_group_that_cannot_be_told_is_logged_once_in_a_stop`, `a_shell_that_cannot_be_described_is_logged_once_in_a_stop` |

This is what the developer reports, test for test.

The neighbours. I seeded 24 more, one at a time; 18 are caught, 6 are not (4 are F5, 2 are F6).

| Fault | Statement | Tests that fail |
| --- | --- | --- |
| n01, a second line of the grace at the last kill after the kill of a running shell | GE4 (once) | `the_line_of_the_grace_…` |
| n02, the line of the grace for an empty group | GE4, GW3 (1) | `a_stop_that_finds_its_group_empty_writes_no_line`, `an_empty_group_…` |
| n03, a read of the clock between the look that found the group empty and the last kill | GW8 | `an_empty_group_…` |
| n04, a read of the clock between the last kill and the collection | GW8 | `an_empty_group_…`, `the_line_of_the_grace_…` |
| n05, a read of the clock after the kill while the shell runs | GW7 | None: F5 |
| n06, a read of the clock after the kill when the shell cannot be described | GW7 | None: F5 |
| n07, no line of the grace for an ended shell | GE4 | `a_group_that_cannot_be_told_…`, `the_line_of_the_grace_…` |
| n08, no line of the grace for a running shell | GE4 | `a_shell_that_cannot_be_described_…`, `the_line_of_the_grace_…` |
| n09, the line of the group without the source of the error | GE4 third point | `a_group_that_cannot_be_told_…` |
| n10, the clock of GW1 read after the termination signal | GW1 | `at_a_look_…` |
| n11, the line before the two kills of a running shell | ruling F1 | `the_line_of_the_grace_…` |
| n12, the line before the last kill of an ended shell | ruling F1, GW8 | `the_line_of_the_grace_…` |
| n13, every error of the look at the shell logged | GW12 | `a_shell_that_cannot_be_described_…` |
| n14, every error of the look at the group logged | GW12 | `a_group_that_cannot_be_told_…` |
| n15, the clock read twice at a look | GW2 | `at_a_look_…`, `the_line_of_the_grace_…` |
| n16, a look at the shell between the last kill and the collection | GW8 | `an_empty_group_…`, `the_line_of_the_grace_…` |
| n17, the line of the grace at the level `info` | GE4 (`warn`) | `a_group_that_cannot_be_told_…`, `a_shell_that_cannot_be_described_…`, `the_line_of_the_grace_…` |
| n18, no line for a signal that was not sent | GW14, 120 S11 | None: F6 |
| n19, a poll on the clock after the kill | GW7 | `a_shell_that_cannot_be_described_…`, `after_the_kill_a_shell_that_cannot_be_described_is_waited_for`, `after_the_kill_a_shell_that_is_then_seen_as_ended_gets_the_last_kill`, `no_such_process_does_not_end_the_wait`, `nothing_is_sent_for_a_shell_without_a_usable_id` |
| n20, the wait after the kill given up by the clock | GW7, GW8 | None: F5 |
| n21, a shell without a usable id polled every second | GW13 | `nothing_is_sent_for_a_shell_without_a_usable_id` |
| n22, the first error of the look at the shell after the kill not logged | GE4, GW12 | None: F5 |
| n23, no line for a shell without a usable id | 120 K3 | None: F6 |
| n24, the last kill sent again at every try of the collection | GW8 | `a_collection_that_is_not_ready_waits_for_the_next_notification`, `the_last_kill_is_sent_once_when_the_collection_is_not_ready` |

The three neighbours that the main session named, a second line of the grace, a line for an empty group and a clock read between the look and the last kill, are n01, n02 and n03: all caught.

The expected values against the model and the specification. I let my reference model of review 1, written from the specification alone, play the scenes of the six tests and compared its traces with the expected values by eye (`target/cr2-122/model-scenes.txt`). They agree in every scene:

- `at_a_look_…`: the stop begins `[now, T→G]` (GW1); a look at an ended shell with a member is `[shell?, group?, now, sleep T0 + 61 s]` and the poll one second later `[shell?, group?, now, sleep T0 + 62 s]` (GW2, GW4); a running shell `[shell?, now, sleep T0 + 70 s]`; a shell that cannot be described `[shell?, now, sleep T0 + 61 s]`.
- `an_empty_group_…`: `[shell?, group?, send Kill to Group, collect, now]` with `ended_at` at that look, at T0 + 63 s, at T0 + 70 s, which is the end of the grace, and with a grace of one second at T0 + 61 s (GW3 (1) before (2), GW8).
- `the_line_of_the_grace_…`: `[shell?, group?, now, K→G, line, collect, now]` and `[shell?, now, K→G, K→P, line, shell?, K→G, collect, now]` (GW6, GW7, GW8, GE4 with ruling F1).
- The two tests of “once in a stop”: the line of the look and then the line of the grace, each once, after ten and twelve failing looks (GW12, GE4). The text of the group line carries the `Display` of the `ProcessGroupError` and of its source, as GE4 asks.
- `a_stop_that_finds_its_group_empty_writes_no_line`: no line.

The values are those of the specification, not merely of the code. One remark: the third test holds “send, then log” on the branch with a running shell too. That is the ruling of design review 1 and not the text of GE4 (F2).

### 2. The trace and the logger

Ruling: not flaky and not dependent on order; nothing reaches a build without tests; the code rules for tests hold. One P3 for the future (F7).

- Another thread. The trace is a thread-local value. The sequence under test runs on the thread of its test (`#[tokio::test(flavor = "local")]` and `spawn_local`), and the crate starts no thread and no `spawn_blocking` (searched). A line from another thread would go to that thread’s trace, or nowhere; a test that waited for it would fail every time, not sometimes.
- A line before the logger is installed. The facade drops it. Every test that reads the trace calls `trace::start()` as its first statement, before the scene exists, so no line of its own stop can come earlier. The other tests read no line.
- Two tests at once. `Once` lets one install and makes the other wait; `set_logger` is called once in the life of the test binary.
- Tests on one thread. `start()` sets the trace of the thread to empty, so a test does not see what an earlier test on the same thread left. A test that does not call `start()` reads nothing.
- Another logger. None exists in the test binary. See F7 for what would happen if one came.
- A destructor at the end of a thread. The logger touches the thread-local only for a target that begins with `pero_wrapper`, and the crate logs from no `Drop` (its one `Drop` is `StartedStep`, without a line), so the logger cannot reach a thread-local that is already gone.
- A build without tests. `lib.rs` 77 to 78 is `#[cfg(test)] mod tests;`, and `trace` is declared only in `tests/mod.rs`. The manifest of the crate is unchanged: `log` was a dependency already.
- Code rules for tests. No system time, no sleep, no timer, no print in `trace.rs` or in the added lines of `sequence.rs` (searched); `unwrap` is in test code; no `unreachable!`, `todo!` or `unimplemented!`; the lint of the check and the lint for Linux are green.

Runs, the built unit test binary of the committed source, each under an alarm:

| Run | Result |
| --- | --- |
| All 118 tests, default threads, 30 times | 30 of 30 green |
| All 118, `--test-threads=1`, 10 times | 10 of 10 green |
| All 118, `--test-threads=64`, 10 times | 10 of 10 green |
| `--skip sequence::`, 3 times | 3 of 3 green, 67 tests |
| `sequence::` alone in one thread, 5 times | 5 of 5 green, 51 tests |
| `capture::` alone, 3 times | 3 of 3 green, 16 tests |
| Each of the six new tests alone with `--exact`, 3 times | 18 of 18 green |

No test failed and then passed. One thing has to be told: in a first batch, before the 53 runs of the first four rows, every run that included the `real` tests showed one failed test, 53 times of 53 and always the same one: `real::start_runs_the_executable_as_the_wrapper_and_hands_the_step_over`, at `real.rs` 178. That test asserts that `CARGO_PKG_NAME` is set, which Cargo does and my direct start of the binary did not. It is code of 120, it is not flaky and it has nothing to do with this change; with the variable set, as in the first four rows, every run is green. The last three rows do not include that test.

### 3. The bound of F3

Closed.

- How near a correct sequence comes. I lowered `MAX_LOOKS` in the test file as a probe and put it back each time: with 64 and with 16 all 107 tests pass, with 12 exactly one fails (`a_shell_that_cannot_be_described_is_logged_once_in_a_stop`, which makes at least twelve looks by design). So the longest script of the suite makes between 13 and 16 looks at the shell, and the bound of 10 000 is more than 600 times that. No correct sequence comes near it.
- Whether a spinning fault fails fast. With fault 13 seeded again the test binary ended by itself after 1.39 seconds with exit 101: 24 tests failed and 83 passed, with 43 panics “the sequence spins” (42 at the look at the shell, 1 at the collection), and no test ran for long. The twelve tests that spun without an end in review 1 are all among the 24. Every loop of the sequence passes one of the three bounded calls on each turn, the looks at the group are stored at most 10 000 times, so the growth of memory is bounded as well. The developer reports 1.3 seconds, 24 and 83: the same.

### 4. Anything the change broke

Nothing.

- The tests that existed. The diff of `tests/sequence.rs` removes one line, `let task_clock = clock.clone();`, which became `trace::NotingClock(clock.clone())`; no assertion of an existing test was changed or removed. The scripted shell gained notes to the trace, which do nothing on a thread that keeps none, the three bounds and a counter of collections. The clock that the sequence gets passes `now` and `sleep_until` on to the same `ManualClock` that the test asks for `pending_sleeps()` and `next_deadline()`.
- The seeded faults of review 1. I ran all 21 again, not a part of them. The sixteen that were caught are still caught, with these numbers of failing tests: faults 2 to 9: 17, 25, 25, 1, 17, 13, 3, 3; fault 11: 2; faults 13 to 16: 24, 9, 9, 8; faults 18 to 20: 1, 7, 49. For every one of them I compared the names with review 1: no test that failed then passes now. Fault 21, the answer of the real look inverted, still passes the unit tests without `real::`, as it must by XG4; acceptance cases 1 and 2 hold it.
- The product. `git diff --stat 42e2069 b48e1c6 -- crates ':!crates/pero-wrapper/src/tests'` is empty, and so is the same for the manifests, the lock file, `tests/acceptance`, `scripts`, `docs`, `clippy.toml`, `rust-toolchain.toml` and `.github`. The freeze holds: `git diff --exit-code 8a0b196eb6f1b3e646e70e53dbb267241f962fdc HEAD -- tests/acceptance/` exits 0. So the ten points of review 1 stand as written, signal safety first: every send goes through the gate to the group or the process of the shell that the wrapper holds uncollected, and the 6 192 148 scripts of the model compared that same source.

### 5. The three P3 of review 1

F3 is closed (point 3). F2 and F4 stay for the backlog; F2 is the designer’s.

### 6. What I ran

All on macOS, on the committed source unless a fault is named.

| What | Result |
| --- | --- |
| `scripts/check.sh`, once, under an alarm of 30 minutes | Green, exit 0, 39 s: 2416 tests passed, 0 failed, 0 ignored |
| Inside the check | `wrapper_grace_group` 5, `wrapper_run` 22, `wrapper_logs` 25, unit tests of `pero-wrapper` 118 (107 without `real::`): all passed |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Green, exit 0; `pero-wrapper` was checked again, no warning |
| `wrapper_grace_group`, the built binary under an alarm of 600 s, 5 times (4 with default threads, 1 with one thread) | 5 passed each time, 0.58 to 1.13 s |
| `wrapper_run`, 3 times | 22 passed each time, 1.43 to 1.45 s |
| `wrapper_logs`, 3 times | 25 passed each time, 2.23 to 2.25 s |
| The unit test binary for flakiness | The table of point 2: 79 runs, all green; the first batch without the variable of Cargo is told there |
| The unit tests without `real::` on 45 trees with one fault each | 21 faults of review 1 and 24 neighbours: 38 caught, 7 not (fault 21 by design, 4 in F5, 2 in F6) |
| The probe of `MAX_LOOKS` with 64, 16 and 12 | Point 3 |
| The reference model on the scenes of the six new tests and on the two scenes of F5 | Agreement with the expected values; point 1 and F5 |

The model was not run again over its 6 192 148 scripts: it compares the product files, and they are unchanged byte for byte since review 1.

A fault was never in `target/debug`: every tree with a fault was built into `target/cr2-122/mut` only, and only the unit tests without `real::` ran on it (XG6). No acceptance target ran on a tree with a fault, and no fault touched an id, a target of a send, `signals.rs` or the gate. Each fault was put back with `git checkout -- <file>`, and the tree was clean after each.

Leftovers. After the acceptance runs and at the end, `pgrep -fl` for `pero wrapper`, `pero daemon`, `pero_wrapper-`, `wrapper_grace_group-`, `wrapper_run-` and `wrapper_logs-` found nothing. Right after the three runs of `wrapper_logs`, `pgrep -fl sleep` showed three pairs of `/bin/sh -c echo before; (sleep 20; echo late) & echo done` with their `sleep 20`. That is the command HOLDER of the frozen tests of 121 (`tests/acceptance/tests/wrapper_logs/support.rs` 92): a child that outlives a shell that ended by itself, which the wrapper leaves alone by GR4. They ended by themselves; 25 seconds later nothing was left. I signalled nothing: no `kill`, `pkill` or `killall`, and no `rm`.

At the end: `git status --porcelain` and `git diff HEAD --stat` are empty before this file was added. After the last fault `target/cr2-122/mut` was rebuilt from the committed source (107 passed), and `cargo build --workspace --locked` and `cargo test --workspace --locked --no-run` rebuilt `target/debug`; the full unit binary then passed 118 of 118.

## What I could not check

- Linux, in every respect. Nothing of this task has run there: not the look at the group over `/proc`, not the stop of a real step, not the unit tests, not the acceptance target. Only the lint for the Linux target was run. The first run is the GitHub check when the task is published.
- The acceptance targets against the seeded faults (XG6). That no acceptance case sees the faults of F5 is reasoning.
- The failure path of `checked` with a real wrapper (TR2): no case failed.
- “Cannot tell” from a real system, for the shell or for the group: I know no way to stage it here without root.
- A wrapper on the system clock with a member that outlives its shell: every test uses the file clock.

One thing of this list in review 1 I can now take off in part. The standard error of the wrappers that the acceptance tests start goes to the output of the test binary, so the lines of GE4 of a real wrapper can be read there. In the run of `wrapper_grace_group` with one thread the line “the grace of the step s has passed: its process group is killed” stands once under each of cases 1, 3 and 4 and not under cases 2 and 5, which is what GE4 asks; every run with default threads has it three times. In `wrapper_run` and `wrapper_logs` the same line is the only `warn` line of a wrapper. No test asserts any of this; I read it.

## For the integration tester

What the acceptance tables do not cover and real processes can show. The rules are those of section 6 of the specification (XG1 to XG11) and of section 6 of 120 (X1 to X11): send no signal yourself, not with `kill -0` either, and look only with `pgrep` or `ps -p`; a probe signals only through the product, and only a step that the probe started; start every test binary under a limit of ten minutes or more and never interrupt a running binary of `wrapper_grace_group`, `wrapper_run` or `wrapper_logs`; output to files, not through a pipe; after every run the six looks of XG8, and a process that is left is recorded with its id and its path and not signalled; a `pero wrapper` whose path is not in this worktree belongs to another session; nothing on a tree with a fault; no command as root. A probe under the test clock that fails must move the clock on its way out, as `checked` does (TR1 to TR4), or its wrapper never ends (XG7). The commands of a probe end by themselves within 30 seconds (XG5).

- The lines of GE4 of a real wrapper. Run `wrapper_grace_group` with `--test-threads=1` and the output in a file: the line of the grace stands once under cases 1, 3 and 4 and under no other case, with the time of the test clock and the step key and without the command. Read `wrapper_run` and `wrapper_logs` the same way: the line appears only where the grace passes, and no line “cannot see whether …” or “… was not sent …” appears anywhere.
- “Cannot tell”. I know no safe way to produce it with real processes, for the shell or for the group: on macOS it needs a process of another user, on Linux a `/proc` that cannot be read, and an unsettled group needs a storm of processes that would endanger a machine other sessions share. Do not force it. It is held by unit cases 16 to 18 and 23 to 26 and by the two new tests of the log. If a Linux machine offers an unprivileged way that stays inside a namespace of its own, a probe is welcome; otherwise leave it and say so.
- A wrapper on the system clock, with no `PERO_TEST_CLOCK`, stopping a step like FINISH: the result should come within about a second after the child has ended, with nothing moved by a test, and for a child that outlives the grace at the end of the grace. No test covers the poll on a real clock. This is a probe, not a test for the repository: it waits for the result as an event, under a watchdog.
- The shape of 017 N6. A step whose member starts a child and ends in the same moment, stopped at that moment, many times: after each stop nothing of the step may be left (look with `pgrep` for a marker in the command, after the 30 seconds of XG5 at the latest). On macOS the look is exact (017 N5); on Linux the look can miss such a child and the last kill reaches it. The window itself cannot be staged; the probe shows only that nothing survives.
- A stopped command whose shell has short-lived children. No frozen case stops GATE, STEPS or PARTS (a loop of `sleep 0.1`). There the shell dies of the termination signal while a `sleep` may still be a member at the wrapper’s first look, and under a standing clock the wrapper then needs one move of `GROUP_POLL` before it ends. Worth a probe, because the tests of the engine and of the assembly will stop such commands: note how often the result comes without a further move of the clock.
- A grace of `0s` with a child that outlives the shell (unit case 15 only): the kill of the group follows at once and the child is gone.
- Cases 73 and 76 of `test-cases.md`: the three targets ten times each, and the run times by eye. Mine were 0.6, 1.4 and 2.2 seconds; a case that waits for a poll that never comes shows as a failure after 60 seconds, not as a slow pass. After `wrapper_logs` the `sleep 20` of HOLDER lives for up to 20 seconds; that is no leftover.
- On Linux, when a machine is at hand: everything above, and the time of one look on a machine with many processes (F5 of the design review).

## For the person

- Nothing of this task has run on Linux. The first run there is the check on GitHub at the publish.
- F2 waits for the designer: the text of GE4 says “before it sends”, the ruling of design review 1 says “send, then log”, and a test of the task now holds the ruling.
- The scratch of the two reviews stays in the task worktree, ignored by git: `target/cr1-122/` (947 MB) and `target/cr2-122/` (828 MB, of which 825 MB are the build folder `mut/`; the rest are the outputs of the runs and, under `faults/`, the diff of every seeded fault with its output). In this review I added one test and one helper to my scratch model, `target/cr1-122/model/src/model.rs`. It all goes with the worktree, or with `cargo clean`. I deleted nothing.
