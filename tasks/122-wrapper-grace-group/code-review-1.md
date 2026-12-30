Verdict: changes requested

# Code review 1 of 122-wrapper-grace-group

Reviewed: the branch `task/122-wrapper-grace-group` at `42e2069` (development 1), as the local diff `git diff c9908ff...HEAD`. The code of the task is `crates/pero-wrapper/src/sequence.rs`, `shell.rs`, `lib.rs` and the unit tests `src/tests/sequence.rs` and `src/tests/capture.rs`. Everything was run on macOS; nothing was run on Linux.

In short. The product code has no finding of the levels P0, P1 or P2: every signal goes to the group or to the process of the shell that the wrapper holds uncollected, and the sequence is the one of the specification, statement by statement and over 6 192 148 generated scripts with no difference to a reference model written from the specification alone. The one finding that blocks is about the tests: nothing at any level observes the log of the wrapper or the reads of the clock, so four of 21 seeded faults against statements of the specification pass every test. The level P2 follows the rule the main session gave for seeded faults (a fault that no test catches is P2 when it breaks a statement of the specification). It is closed by unit tests alone; no line of the product has to change.

## Findings

### F1 (P2). No test observes the log lines of GE4 or the reads of the clock: four seeded faults pass every test

Where: `crates/pero-wrapper/src/tests/sequence.rs`, the support of the cases (`State`, lines 91 to 135; `Scene`, lines 379 to 480): it notes the looks at the shell and at the group and what the recorder held, and nothing of the log or of the clock. No unit test of the crate installs a logger, and no acceptance target reads the standard error of a wrapper. The lines of the product that are therefore held by reading only: `crates/pero-wrapper/src/sequence.rs` 139 to 173 (the two lines that are written once), 226 (the read of the clock), 257 and 284 to 286 (the line of the grace).

References: GE4, GW12 (“Later errors of the same question in the same stop are not logged”), GW3 (“tried in this order”), GW2 (“in this order”), GW8, design review 1 F1; review cases 43 and 48 of `test-cases.md`; `CLAUDE.md`, “Findings and limits” (P2: a significant flaw in tests).

What is wrong: each of these four faults leaves all 101 unit tests green, and no acceptance case can see it, because the cases read results and step logs only and their clock does not move during a look.

- (a) Fault 12, the end of the grace tried before the empty group (GW3, GE4). At a look that finds the group empty at or after the end of the grace, which is the “no member” run of unit case 21 and on a real system a shell that ends right at the end of its grace, the wrapper then logs “the grace of the step … has passed: its process group is killed” although the group was empty, and it reads the clock between the look and the last kill (GW8). Unit case 21 names “GW3 (order)”, but its expected values, `[T→G, K→G]` and `ended_at`, are the same in both orders.
- (b) Fault 17, every error of a look logged (GW12, GE4 “each at most once”). A group that cannot be told then writes one `warn` line a second for the whole grace.
- (c) Fault 10, the line of the grace written before the signals (ruling F1 of design review 1; on the branch with an ended shell also GW8: the line then stands between the look and the last kill). On the branch with a running shell the text of GE4 still says “before it sends” (F2 below), so only the branch with an ended shell is a statement that a test can hold today.
- (d) Fault 1, the clock read before the two looks (GW2, order of (a), (b), (c)). No result depends on it while the clock stands during a look, which is why no test sees it.

What closes it: unit tests in `crates/pero-wrapper/src/tests/` that capture the lines of the `log` facade for the sequence under test and a clock double that notes its reads next to the looks. They should hold at least: the line of the grace is written exactly once on both branches of GW6 and never on GW3 (1), also when `now >= grace_end` at that look; the first error of (a) and of (b) is written once in a stop with many failing looks (cases 18 and 23 have the scripts); on GW6 with an ended shell the line follows the last kill; at a look the clock is read after the looks, and nothing is read between the look that found the group empty and the last kill.

### F2 (P3). The text of GE4 still says “before it sends”

Where: `tasks/122-wrapper-grace-group/spec.md`, GE4, first point; `crates/pero-wrapper/src/sequence.rs` 255 to 257 and 283 to 286.

Reference: design review 1, F1 (“send, then log”, on both branches, “until the text is corrected”).

The code follows the ruling and not the text, which is right. The text is not corrected yet; it belongs to the designer, not to the developer. Until then a reader of the specification alone takes the code for wrong.

### F3 (P3). A fault that makes the wait spin does not fail the unit tests, it makes them run without end and grow

Where: `crates/pero-wrapper/src/tests/sequence.rs`, line 99 (`group_looks: Vec<Vec<String>>`) and line 175: every look at the group is noted, without a bound.

Reference: `test-cases.md`, “No case awaits something that only a correct sequence brings about”; `CLAUDE.md`, “Tests and time”.

With fault 13 (`now > grace_end` in the place of `>=`, GW3 (2)) the sleep on a deadline that has been reached returns at once and the sequence looks again without ever giving the runtime a turn. Twelve unit tests then never ended, and the test binary grew to 1.5 GB within four minutes (see “What I ran”). A bound on the number of looks in the scripted shell, with a `panic!` beyond it, would turn such a fault into a failed test.

### F4 (P3). For a shell without a usable id the line says that the group is killed, and nothing was sent

Where: `crates/pero-wrapper/src/sequence.rs` 255 to 257.

Reference: GW13 (“the two signals of GW6 are dropped”), GE4.

At the end of the grace the two kills are refused by the gate and logged as not sent, and the next line says “its process group is killed”. The specification asks for exactly this order of events, so the code is as specified; the wording is untrue in this one case. For the backlog, with F2.

No other finding. In particular nothing of the levels P0 or P1.

## The ten points

### 1. Signal safety

Ruling: safe on every path; no P0.

Every send of the sequence is `send_or_log` (`shell.rs` 246), which calls `Shell::signal`, which for the product is `SignalGate::send` (`shell.rs` 117 to 132). The gate refuses for a collected shell and for a shell without a usable id, and it builds the target only as `SignalTarget::Group(pid)` or `SignalTarget::Process(pid)` from the one `Pid` that was built once from `child.id()` at the start (`shell.rs` 90, 191). `Pid::new` refuses 0 and every number above 2147483647, `pero_platform::send_signal` refuses an id of 1 or less before the system call, and −1 cannot be written as a `u32`. So 0, 1 and −1 cannot reach the system, and no other group than the shell’s can be named: the shell leads its own group (`process_group(0)`), and while it is an uncollected child its id cannot be given to another process or group.

The sends, each with the state of the shell at that instant:

| Send | Line of `sequence.rs` | Is the shell held? |
| --- | --- | --- |
| `T→G` | 187 | Yes. The look of `run` in the same turn called `try_collect`, which said “not ended” and collected nothing (line 83). A shell that ends between that call and the send stays an uncollected child. |
| `K→G`, `K→P` at the end of the grace | 255, 256 | Yes. For a shell with an id nothing between line 187 and here calls `try_collect` (review case 44): the wait uses `has_ended`, which does not collect. |
| The last `K→G` | 283 | Yes. It is reached from the wait (group empty, or grace passed with an ended shell) or from the loop after the kill by `Ok(true) => break`; on none of these paths was `try_collect` called with a result other than “not ended”. The first `try_collect` of the collection is line 292, after it. |

After the one `try_wait` that collects (`shell.rs` 230; a status or an error marks the gate collected) the sequence returns at once on every path: lines 204 to 206, 269 to 271 and 292 to 294 are `return` or `?`. Nothing is sent and neither `process_start` nor `process_group_has_members` is asked after it; `supervise` then only reads the clock and writes the result.

The paths that the point names:

- “Cannot tell” for the shell (`LookError::System`): no collection; the wait polls, and at the end of the grace the two kills go to the held shell. After the kill, `try_collect` is called at each look; a status or an error returns at once (list 3), “not ended” collects nothing.
- “Cannot tell” for the group: changes no state; the last kill at the end of the grace goes to the held shell.
- An error of `try_wait`: the gate is marked collected and the error is returned through `?`; nothing follows.
- A shell without a usable id: `has_ended` and `group_has_member` refuse without calling the system (`shell.rs` 211, 108 to 113), every send is refused by the gate, and the last kill is never reached because `has_ended` never says “ended”.
- A stop request that arrives twice, or during the stop: `stop` never looks at the listener of stop requests (GR1), so it changes nothing.
- A stop request while the command ends by itself: the look of `run` collects first (line 83) and returns without a send (GR4). If the shell ends after that look, `T→G` goes to the group of the held, ended shell, which is GE5.
- The shell ends between two looks: it stays an uncollected child until line 292.

The reference model checks the same independently of my reading: its double notes a violation for any target other than the group or the process of 2147483647, and it checks over every script that nothing is sent, asked or looked at after the collection, that the group is asked only directly after a look that found the shell ended and never after a kill or outside a stop, and that no `try_wait` precedes a kill for a shell with an id. 0 of 6 192 148 scripts break one of these.

### 2. The sequence against the specification

No difference found.

By reading, statement by statement: GW1 (lines 186 to 188: the clock, then `T→G`, `grace_end = t.saturating_add(grace)`); GW2 (197 to 226: the shell, only for an ended shell the group, then the clock); GW3 (219 breaks on the empty group before the clock is read, 227 `now >= grace_end`); GW4 (238 to 248: `grace_end` when the shell runs, otherwise `now.saturating_add(GROUP_POLL).min(grace_end)`, and the wait is the first of the notification of an ended child and `clock.sleep_until(wake)`); GW5 (the first look follows line 188 without a wait; the listener of stop requests and the deadline of the step are not looked at); GW6 (228 to 232 and 251 to 257: `K→G` then `K→P` only when the shell has not ended or cannot be described); GW7 (261 to 275: no clock, no look at the group, `try_collect` only on “cannot tell”); GW8 (283: one last kill, with nothing between the deciding look and it, and nothing between it and line 292); GW9 (291 to 296); GW10 (the three lists, and `[T→G]` alone only for a `try_wait` that fails or a shell without an id); GW11; GW12 (the question is asked again; one line each); GW13 (199 to 208); GW14 (`send_or_log`); GW15; GE4 with the ruling F1 (the signals, then the line, on both branches); GR1; GR4.

One place where the code does less than a literal reading of GW2: at a look that finds the group empty it does not read the clock (c). GW2 says “each at most once” and GW8 forbids a read between that look and the last kill, so this is what the two statements ask together. Not a finding.

The reference model. I wrote the sequence once more as an explicit state machine from sections 5.1 to 5.3 of the specification, without looking at the code, and ran the product’s `sequence::run` and the model over the same scripts of a platform double: the shell ends with or without a notification, a notification alone, a stop request, the clock moves by 0.4, 1 or 10 seconds, the group answers no member, a member or cannot tell, the look at the shell tells or cannot tell, the collection fails or says “not ended”, and the answer of the sender changes; for a stop that begins by timeout, by request, by both or later, for shells that end on the termination signal, on the kill of the process, on the kill of the group or on nothing, with and without a usable id, with graces of 0, 1, 10 and 60 seconds. The comparison is over the full trace: every read of the clock, every sleep with its deadline, every look, every collection, every signal, every log line, and the result.

| Set | Scripts |
| --- | --- |
| Every order of at most four events, each followed by a turn, over 216 ways a stop begins | 1 429 082 |
| Every order of at most three events, each with and without a turn after it | 1 212 868 |
| Every order of at most three events over the other beginnings | 1 550 198 |
| Random scripts of 5 to 16 events, four seeds | 2 000 000 |
| Together | 6 192 148 |

Differences: 0. Scripts that break one of the independent checks of point 1 or of GW10: 0. Every shape was reached: a normal end, the three lists of GW10, an error of the collection, and shells without an id. That the comparison can see a fault is shown by the seeded faults: it reported differences for every one of the 19 faults of the sequence that it was run against (the table below).

### 3. A normal end

Untouched. The diff of `sequence.rs` against main has four hunks: the head comment, the imports with `GROUP_POLL`, the new private types between `run` and `stop`, and `stop`. The function `run` (lines 65 to 117) is the text of main. `command.rs`, `capture.rs`, `launcher.rs`, `adopted.rs`, `signals.rs`, `document.rs`, `encoder.rs`, `mask.rs`, `logfile.rs`, the manifest of the crate and `Cargo.lock` have an empty diff (review case 46). A shell that has ended at a look of `run` is collected and returned with nothing asked and nothing sent; unit case 32 holds that with a group that would answer “a member”, and fault 20 (the group asked in `run`) fails 44 unit tests.

### 4. The frozen tests of 120 and 121

None asserts a replaced statement, and none passes by timing or by an accident of the poll. `wrapper_run` 22 and `wrapper_logs` 25 pass, three direct runs each and twice more inside `scripts/check.sh`, in 1.4 to 1.5 and 2.2 to 2.3 seconds: no case waits on a watchdog.

By the commands: every frozen case that stops a step either leaves an empty group at the moment its shell ends, or runs into the kill at the end of the grace, which the case brings about itself by moving the clock.

- One process: SLEEP, EARLY, SLEEPLOG and the command of case 15 end with `exec sleep 25` (cases 9, 15, 17, 18, 20 of 120; 63, 66, 69 of 121). A request right after the start can meet the shell before the `exec`; it has started no process by then.
- A shell that waits for its child in its trap: TRAP and TRAPLOG (cases 10 and 64). The `wait` of the trap collects the `sleep` before the shell exits, so the first look finds no member.
- A shell that only the kill ends: STUBBORN and STUBBORNLOG (cases 11, 12, 13, 19 and 65). The grace passes while the shell runs, the group is never asked, and the case moves the clock to the end of the grace.
- LEFTOVER, case 14 (design review F4). The shell dies of the termination signal and its child ignores it. The stop began at T0 + 60 s, so `grace_end` is T0 + 70 s whenever the case moves the clock: if the wrapper looks first, it polls on T0 + 61 s and the move to T0 + 70 s ends the wait; if the move comes first, the look finds the end of the grace. `ended_at` is T0 + 70 s either way, which the case accepts. It no longer can be T0 + 60 s.
- The commands with a loop of short sleeps (GATE, STEPS, PARTS) are never stopped by a frozen case. This is the shape that would depend on timing, see the section for the integration tester.

What stays of F4: case 14 does not run inside `checked`. If its test process is ended from outside between its two moves of the clock, its wrapper waits without an end. Already recorded as P3 by the design review; no new finding.

### 5. Time

Product: the only waits of the sequence are the notification of an ended child and `clock.sleep_until` (lines 243 to 248, 274, 295). The text search of review case 45 finds no `std::thread`, `spawn_blocking`, `spawn_local`, `tokio::spawn`, `tokio::time`, `Instant` or `SystemTime` outside the tests of the crate, and the lint with `disallowed-methods` is green.

Tests: the changed unit test files contain no sleep, no `Instant` and no thread; they move a `ManualClock` and turn the runtime a bounded number of times. The new acceptance target waits only with `wait_for` and `wait_wrapper`.

By which sentence a case moves the clock when it fails: cases 1 to 4 run everything between the start and `wait_wrapper` inside `checked` (TR1; `wait.rs` 22 and 56, `request.rs` 21, `output.rs` 19). `checked` (`support.rs` 380 to 402) catches the panic, and then, at every look of a `wait_for`, moves the clock by 3600 seconds and asks `process_is_alive` of the wrapper until it answers `Ok(false)`; then it lets the first panic go on (TR2). It sends nothing (TR3). Case 5 starts nothing. `checked` never had to let a wrapper go in any run of mine either, so its failure path is still unexercised by a run.

### 6. The unit tests

Cases 10 to 35 and the four rows of F2 each match their row of `test-cases.md` in script and in expected values; I compared them one by one. The four rows of F2 are `after_the_kill_a_shell_that_cannot_be_described_is_waited_for`, `after_the_kill_a_shell_that_is_then_seen_as_ended_gets_the_last_kill`, `after_the_kill_a_collection_that_fails_ends_the_sequence` and `a_shell_that_can_be_described_again_and_runs_is_waited_for_until_the_grace_ends`. 22 test functions were added and none removed; 112 unit tests, 101 of them outside `real`.

No unit test of this task sends a real signal or makes a real look: the two changed files name neither `send_signal`, `Sender::system`, `process_start`, `process_group_has_members`, `HeldShell` nor `Command`; every gate is built over 2147483647 with the sender of a recorder, or over no id, 0 and 2147483648 (review case 50). `tests/real.rs` is unchanged.

The tests of `tests/capture.rs` that changed still test what they tested: the changes are the clock handed to the script, the state of the scripted shell in the support type, one comment, and the two new cases 34 and 35. The assertions of the older tests are unchanged, and their scripts answer “no member”, so their stop still ends at the look after the shell’s end.

The two assertions that belong to every case (the group is asked only while the recorder holds exactly `[T→G]`; nothing after the collection) are made in one place, `State::assert_discipline`, and they work: faults 16 and 20 are caught by them.

What the unit tests do not hold is F1.

### 7. Seeded faults

21 faults, one at a time: 20 in `sequence.rs` and 1 in `shell.rs`. None touches the choice of an id or of a target, `signals.rs`, the gate, or the collection that marks the shell collected. 16 are caught by the unit tests, 1 by acceptance cases 1 and 2 by reasoning only, and 4 by no test (F1).

On a tree with a fault I ran one thing only: the unit test binary of `pero-wrapper` without `real::`, which is the first command of XG6, built into a folder of its own (`target/cr1-122/mut`) and started under an alarm. I did not run an acceptance target on a tree with a fault, although the main session allowed it for faults that only change when something is sent: XG6 of the specification forbids it, and a wrapper left under a standing clock could not be ended by me. So the column “acceptance” is by reasoning. After each fault the file was put back with `git checkout -- <file>`. The reference model was then run against a copy of the changed file under `target/cr1-122/`, with the tree clean; it holds only a recorder and starts no process.

| No. | Fault | Statement | Unit tests that fail, of 101 | Model: scripts that differ | Caught |
| --- | --- | --- | --- | --- | --- |
| 1 | The clock is read before the two looks | GW2 | 0 | 5 456 972 | No (F1 d) |
| 2 | The group is asked before the shell, at every look | GW2 (b), GN3 | 14 | 5 456 972 | Yes |
| 3 | No poll: `wake` is always `grace_end` | GW4 | 20 | 1 396 694 | Yes |
| 4 | A poll of two seconds | GW4, 4.1 | 20 | 1 396 694 | Yes |
| 5 | The poll is not capped by `grace_end` | GW4 | 1 (case 16) | 70 964 | Yes |
| 6 | No last kill when the group was found empty | GW8, GW10 | 16 | 166 912 | Yes |
| 7 | `K→P` left out | GW6, GW10 | 12 | 2 617 389 | Yes |
| 8 | “Cannot tell” for the group taken as empty | GW12, GA1 | 2 (cases 17, 18) | 154 392 | Yes |
| 9 | “Cannot tell” for the group waits for a notification only, without the clock | GW12, GW4 | 2 (cases 17, 18) | 257 935 | Yes |
| 10 | The line of the grace before the signals, on both branches | F1 of the design review, GW8 | 0 | 2 753 759 | No (F1 c) |
| 11 | A second stop request restarts the grace | GR1 | 2 (case 22 and the test of 120) | 982 613 | Yes |
| 12 | The end of the grace tried before the empty group | GW3, GE4, GW8 | 0 | 166 912 | No (F1 a) |
| 13 | `now > grace_end` in the place of `>=` | GW3 (2) | 12 never end; 64 had passed when the binary was ended | not run | Yes, as a run without an end (F3) |
| 14 | A grace that passes with an ended shell sends `K→P` too | GW6, GD8 | 8 | 156 302 | Yes |
| 15 | No poll while the shell cannot be described | GW4 | 7 | 1 162 365 | Yes |
| 16 | The group asked after the kill | GW7, GK4 | 7 | 252 864 | Yes |
| 17 | Every error of a look is logged | GW12, GE4 | 0 | 2 678 732 | No (F1 b) |
| 18 | A shell without an id is not collected during the wait | GW13 | 1 (case 31) | 1 061 619 | Yes |
| 19 | After the kill, “cannot tell” does not try the collection | GW7 | 6 | 1 704 839 | Yes |
| 20 | The group asked at every look of `run` | GR4, GN2 | 44 | 6 192 148 | Yes |
| 21 | `shell.rs`: the answer of the real look at the group inverted | GW2 (b), GK1 | 0, by design: no unit test outside `real` builds the type that holds a real shell (XG4) | 0, the model has its own double | By acceptance cases 1 and 2, by reasoning: the child would be killed at the first look, so `pong1.txt` and `saved.txt` never appear |

The eleven faults that the main session named are 1 and 12 (the order), 2, 3, 4, 5, 6, 7, 8, 9, 10 and 11. Of those, the order of the looks and the log before the send are not caught.

Fault 5 is held by one test alone, case 16. That is enough, and worth knowing.

### 8. Code rules

Kept.

- No `unwrap`, `expect`, `panic!`, `todo!`, `unreachable!`, `unimplemented!`, `println!`, `eprintln!` or `dbg!` in the added product lines; clippy with `-D warnings` is green for macOS and for the Linux target.
- Errors: `GroupLookError` (`shell.rs` 62 to 73) is a private `thiserror` enum with the cause of the system as `#[source]`; the sequence still returns `std::io::Result` of the collection, as in 120, and `WrapperError::Wait` wraps it.
- Log through the `log` facade only, at `warn`: the line of the grace, the first error of each look, and a signal that was not sent. Each names the step key. None can hold the command, a value of the environment or a secret: their arguments are the step key, the name of a signal, and the `Display` text of errors of `pero-platform` (an id and a system error).
- No `unsafe`, no `cfg(target_os)`, and the texts `unsafe_code` and `target_os` do not occur under `crates/pero-wrapper/`, comments included (frozen case 81 of 010 passes in the check). No `libc`, no `Child::kill`, `start_kill` or `kill_on_drop`; the one waiting `Child::wait` is the daemon’s end in `launcher.rs`, unchanged. `Signal::Kill` occurs at lines 255, 256 and 283 of `sequence.rs` only, and `SignalTarget::Group` is built at `shell.rs` 125 only (review case 49).
- `pero_platform::process_group_has_members` is named by one function of the crate, `HeldShell::group_has_member` (`shell.rs` 221 to 227), with the `Pid` of the gate; no other crate but `pero-platform` and its acceptance target names it (review cases 40 and 41).
- No word “Interim”, “sweep” or “swept” is left under the crate; the head comment of `sequence.rs` describes the wait; `lib.rs` has the sentence of GK7 and exports `GROUP_POLL` as `Duration::from_secs(1)` (review case 47; acceptance case 5).
- The change stays inside `crates/pero-wrapper/`. The developer’s commit touches five files of the crate and `notes.md`. The files under `tests/acceptance/` are those of the acceptance test author: `git diff --exit-code 8a0b196 HEAD -- tests/acceptance/` is empty, and so is the diff of the frozen files of 120 and 121 against main (review case 51). The new target names no `send_signal`, `kill`, `Launcher::new` or `StartedStep::wait`, and `request_stop(` only as the method of a `Stopper` that the case holds (review case 52).
- No new dependency; no manifest and no lock file changed.

### 9. Lightness

An idle daemon pays nothing: the look is called by the wrapper process only, inside `stop`, and nothing on the daemon’s side of the crate was changed (GN1, review case 40). A wrapper that is not stopping makes no look and has no new wait (GN2).

A stopping wrapper: no look at the group and no poll while the shell runs (GN3; faults 2 and 20 are caught). Once the shell has ended or cannot be described, one look for each second and one for each notification, for the grace at most (GN4), so 60 looks with the default grace.

Measured here, on macOS, with a scratch probe that starts one shell in its own group, sends nothing and lets its `sleep 4` end by itself (two runs, 2000 looks each, load average 16 to 30): the look at a group with one member and its ended leader takes 25 to 28 microseconds, the look at the empty group 52 to 62 microseconds, and `process_start` for the ended shell 0.1 microseconds. That agrees with 017 and with GN5. So a stopping wrapper spends well under a tenth of a millisecond per second on the poll.

Linux is unmeasured (design review F5). There a look reads `/proc`, so its cost grows with the number of processes on the machine; nobody has run it.

### 10. What I ran

All on macOS, on the committed source unless a fault is named. No test failed and then passed; nothing flaky was seen.

| What | Result |
| --- | --- |
| `scripts/check.sh`, under an alarm of 30 minutes, before the faults | Green, exit 0, 27 s: 2410 tests passed, 0 failed, 0 ignored |
| `scripts/check.sh` again, after the last fault was put back | Green, exit 0, 46 s: 2410 passed, 0 failed, 0 ignored. It rebuilt `pero-wrapper` and what depends on it: the binaries under `target/debug` are newer than the restored files |
| Inside each check: `wrapper_grace_group` 5, `wrapper_run` 22, `wrapper_logs` 25, unit tests of `pero-wrapper` 112 | All passed |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Green twice. The first run came from the cache; the second, after the source files had been rewritten by the restores, checked `pero-wrapper` again: exit 0, no warning |
| `wrapper_grace_group`, the built binary under an alarm, 5 times | 5 passed each time, 0.57 to 0.69 s |
| `wrapper_run`, 3 times | 22 passed each time, 1.43 to 1.46 s |
| `wrapper_logs`, 3 times | 25 passed each time, 2.21 to 2.24 s |
| The reference model, three times on the committed source | 6 192 148 scripts, 0 differences, each time |
| The unit tests without `real::` on 21 trees with one fault each | The table of point 7 |
| The probe of point 9, twice | The numbers of point 9 |

One run needs to be told in full. With fault 13 the unit test binary did not fail but ran without an end, twelve tests spinning, and grew to 1.5 GB after 3 minutes 50 seconds. It was ended by a SIGKILL (exit 137) about four minutes after its start, a minute before my alarm of 300 seconds. I did not send it and I do not know who did; the system under memory pressure is my guess. Nothing of it was left. It had started no process, because it ran without `real::`. I then held the model back for this fault, because a sequence that never yields would have grown there much faster, and shortened the alarm for the faults that followed to 120 seconds.

Leftovers: after every run that failed and at the end, `pgrep -fl` for `pero wrapper`, `pero daemon`, `pero_wrapper-`, `wrapper_grace_group-`, `wrapper_run-` and `wrapper_logs-` found nothing, and no `sleep` of mine was left. I ran no `kill`, `pkill` or `killall`, and no `rm`.

At the end: `git status --porcelain` is empty and `git diff HEAD --stat` is empty before this file was added; no fault is in the tree. The two scratch build folders were rebuilt from the committed source as well, so no binary of a fault is left on disk.

## What I could not check

- Linux, in every respect. Nothing of this task has run there: not the look at the group over `/proc`, not the stop of a real step, not the unit tests, not the acceptance target. Only the lint for the Linux target was run. The first run is the GitHub check when the task is published.
- The acceptance targets against the seeded faults (XG6). Which acceptance case catches which fault is reasoning.
- The failure path of `checked` with a real wrapper (TR2): no case failed.
- The log lines of GE4 with a real wrapper. In the model I saw their texts as the product writes them; no test and no run of mine read the standard error of a real wrapper.
- “Cannot tell” from a real system, for the shell or for the group: it cannot be staged here.
- A wrapper on the system clock with a member that outlives its shell: every test uses the file clock.

## For the integration tester

What the acceptance tables do not cover and real processes can show. The rules are those of section 6 of the specification and of section 6 of 120: send no signal yourself, not with `kill -0` either; start every test binary under a limit of ten minutes or more and never interrupt a running binary of `wrapper_grace_group`, `wrapper_run` or `wrapper_logs`; output to files; after every run the six looks of XG8, and a process that is left is recorded and not signalled; nothing on a tree with a fault.

- Cases 73 and 76 of `test-cases.md`: the three targets ten times each, and the run times by eye. Mine were 0.6, 1.4 and 2.2 seconds; a case that waits for a poll that never comes shows as a failure after 60 seconds, not as a slow pass.
- A stopped command whose shell has short-lived children. No frozen case stops GATE, STEPS or PARTS (a loop of `sleep 0.1`). There the shell dies of the termination signal while a `sleep` may still be a member at the wrapper’s first look, and under a standing clock the wrapper then needs one move of `GROUP_POLL` before it ends. Worth a probe, because the tests of the engine and of the assembly will stop such commands: start such a step with a timeout through the launcher of the harness, move the clock to the deadline, wait for the shell’s end, and note how often the result comes without a further move. A probe that fails must move the clock on its way out, as `checked` does.
- A grace of `0s` with a child that outlives the shell (unit case 15 only): the kill of the group follows at once and the child is gone.
- A wrapper on the system clock, with no `PERO_TEST_CLOCK`, stopping a step like FINISH: the result should come within about a second after the child has ended, with nothing moved by a test. No test covers the poll on a real clock.
- The lines of GE4 on the standard error of a real wrapper, in case 1 (the line of the grace, once) and nowhere in case 2.
- On Linux, when a machine is at hand: everything above, and the time of one look on a machine with many processes (F5 of the design review).

## For the person

- Nothing of this task has run on Linux. The first run there is the check on GitHub at the publish.
- The scratch of this review stays under `target/cr1-122/` in the task worktree: 943 MB, of which 571 MB are `mut/` (a build folder) and 366 MB `model/` (the reference model with its build folder); the rest are the outputs of the runs and, under `faults/`, the diff of every seeded fault with its outputs. It is ignored by git and goes with the worktree, or with `cargo clean`. I deleted nothing.
- The SIGKILL of point 10 came from outside this session. If something on the machine ends processes that grow, it is good to know that it did so here; nothing has to be done.
