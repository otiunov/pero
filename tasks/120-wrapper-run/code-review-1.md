Verdict: changes requested

# 120-wrapper-run: code review 1

Reviewed at commit 14cebcf, as the local diff between main (657cad7) and the task branch, `git diff main...HEAD`; the product code is `git diff 0f7ab0f 14cebcf`. The branch is not pushed. Read against `spec.md` (section 6 twice), `test-cases.md`, `design-review-2.md`, the section “Development, iteration 1” of `notes.md` and `CLAUDE.md`. The review was paused once by the person and finished in the same session.

One P1 finding is open. Four P3 findings are listed for the backlog. Nothing was found against section 6 of the specification: no P0.

| Level | Count |
| --- | --- |
| P0 | 0 |
| P1 | 1 |
| P2 | 0 |
| P3 | 4 |

Everything else of the review came out clean: the code sends a signal in three places only, each with an id that X1 allows; the stop sequence follows S1 to S11; `scripts/check.sh` is green; the frozen acceptance tests are unchanged and pass for the right reasons. The one P1 is a corner of R5: a stop request that arrives before the shell is started is found one look late, and with a timeout of `0s` that changes the cause in the result.

## What was run

All on macOS. Nothing ran on Linux. Every output is in `target/review-120-c1/`; every command had a time limit and wrote to a file.

On the unchanged tree at 14cebcf, in the order of X7:

| Command | Result |
| --- | --- |
| `cargo test -p pero-wrapper --lib --locked -- --skip real::` | green, 41 passed, 9 filtered out, 0.05 s |
| `cargo test -p pero-wrapper --lib --locked -- real::` | green, 9 passed, 0.06 s |
| `cargo test -p pero-acceptance --locked --test wrapper_run` | green, 22 passed, 1.58 s (1.41 s inside the check) |
| `scripts/check.sh` | green, “all checks passed”, 998 tests passed, 0 failed |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | green |
| `cargo build --workspace --locked` | green |
| `git diff --exit-code 0f7ab0f61df6daaadd65f9671e9d9e8a01445ae2 HEAD -- tests/acceptance/` | no output, exit 0 |
| `git diff origin/main...HEAD -- Cargo.lock` | two lines: `pero-wrapper` under `pero-acceptance`, `log` under `pero-wrapper` |
| `crates/pero/` against main | unchanged; the changed crate files are all under `crates/pero-wrapper/` |
| `pgrep -fl "pero wrapper"`, `"pero daemon"`, `"pero_wrapper-"`, more than 30 s after the last run | nothing, each time |

Mutants: 49 deliberate faults in a scratch copy of the crate under `target/review-120-c1/mut/`, never in `crates/`. On that copy the only test command that ran was `cargo test --manifest-path target/review-120-c1/mut/Cargo.toml --lib --offline -- --skip real::`. No `real::` test, no acceptance test, no `cargo test --workspace` and no `scripts/check.sh` ran on a mutant. No mutant touched how an id is obtained, added a call that reaches the system, or changed `pero-platform`. After every run that ended on its time limit I waited 31 seconds and looked with `pgrep`; nothing was left. The results are under point 11.

One probe, by X8: `target/review-120-c1/sigprobe/`, a scratch program for finding 1. It starts itself as a child in a process group of its own, holds it, and sends that child one termination signal through `pero_platform::send_signal`; the child ends by itself. 40 rounds, output in `target/review-120-c1/12-sigprobe.txt`. It does not use the crate `pero-wrapper`.

I ran `kill`, `pkill` and `killall` on nothing, sent no signal by hand, and ran no `rm`.

## Findings

### P1

**1. A stop request that arrived before the shell was started is not found at the first look.**
`crates/pero-wrapper/src/sequence.rs:61-74` (the first look), with `crates/pero-wrapper/src/signals.rs:94-104` (the listener of the system) and `crates/pero-wrapper/src/command.rs:57-82` (nothing between the installation and the first look lets the runtime turn).
Specification: R5, second sentence (“A request that arrived between the installation of the listeners and the start of the shell is found at the first look, right after the shell is started”); S1 (b); R6 and A8; T4.

A listener of `tokio::signal::unix::signal` does not show a signal when the process receives it. The handler only records it; the listener learns of it when the runtime turns its driver, which happens when the wrapper waits. Between the installation of the listeners and the first look the wrapper never waits: it reads the clock, starts the shell and looks. So at the first look `has_arrived` answers “no” for a request that has arrived, and the request is found at the second look, after the first wait of S1 (d).

Measured with the probe, which builds the runtime as `crates/pero/src/main.rs` does and looks as `signals::has_arrived` does, after a SIGTERM that the process had certainly received:

| Rounds | First look | Second look at once | Then |
| --- | --- | --- | --- |
| 20 of 20 | not shown | not shown | shown after one turn of the runtime (`yield_now`) |
| 20 of 20 | not shown | not shown | notified at the first wait |

What follows in the product is from reading the lines named above, not from a run:

| Step | Request | R5, R6 and S1 say | The code writes |
| --- | --- | --- | --- |
| Timeout `0s` | Arrived after the listeners were installed and before the first look | `stop` `requested`: the request is found at the first look, and a request and a passed deadline at one look give `requested` | `stop` `timeout`: (b) finds nothing, (c) finds the deadline |
| No timeout, or a deadline that has not passed | The same | `stop` `requested` | `stop` `requested`, found at the second look; a shell that ended between the two looks ended by itself, which S1 (a) allows |

So the signals of the stop are the same, and the difference is the cause in the result file, in the first row only. The window is the time from the installation of the listener to the first look, which is little more than the start of the shell. It is a small corner; it is a P1 because the result contradicts numbered statements, the same kind of finding as finding 1 of code review 1 of 012-contracts-state.

No test can see it. Case 38 (`tests/sequence.rs:416`) holds R6 for the sequence, but its listener, `Notify` (`tests/support.rs:197-227`), shows a notification at the very next poll, which the listener of the system does not. The acceptance cases of R5 (17 to 20) have no deadline that has passed. The prototype of the design (U3) saw the results of R5 and could not see at which look.

To close it, the product has to find such a request at its first look, and a unit test has to hold that with a listener that shows a notification only after a turn of the runtime, as the system's does; such a test needs no signal. If the answer is to change the sentence of R5 instead, that is a change of the specification and not the developer's to make.

### P3 (backlog)

2. **P3, `crates/pero-wrapper/src/sequence.rs:118-152`, tests `tests/sequence.rs` cases 33 to 35. S3 (“it asks first whether the shell has ended and only then reads the clock”), S5 (“unless the shell has ended in between”). Owner: developer.** No unit case has a shell that has ended and a grace that has passed at one look. Mutant S14, which looks at the clock before the shell and so sends the kill of S4 for a shell that has ended, passes all 41 tests. The code is right.

3. **P3, `crates/pero-wrapper/src/sequence.rs:178-183`, `tests/support.rs` (the scripted shell). S8 (“from the moment the shell is collected the wrapper sends no signal”), K4. Owner: developer.** The scripted shell sends through the product's `SignalGate`, so a sequence that asks for a signal after the collection leaves no record: the gate refuses it. Mutant S11, one more group kill asked for after the collection, passes all tests. The product stays safe through the gate, which case 47 holds; what no test holds is that the sequence does not ask.

4. **P3, `tests/sequence.rs` and `tests/stopping.rs:129`. T3, S4, S5, Q6; `CLAUDE.md`, “Tests”. Owner: developer.** Five faults show only as unit tests that never end, with no failed assertion: `>` for `>=` at the deadline (S02), no kill of the shell itself (S08), a kill that is not sent once only (S12), `>` at the end of the grace (S15), and the lock of Q6 kept across the wait (L04). In the pull request check such a regression is a job that runs into its time limit with no message. The same kind of finding as finding 5 of code review 1 of 020.

5. **P3, `crates/pero-wrapper/src/tests/stopping.rs:76-96`, case 55. `CLAUDE.md`, “Tests” (temporary folders). Owner: developer.** The test drops two stand-in scripts that still run and removes their temporary folder under them. A green run prints ten lines “No such file or directory” on its standard error, and a write that lands during the removal can leave a folder behind. The developer names it in `notes.md`. The six folders that such lines of my runs name were gone afterwards.

## The points of the review

**1. Safety. No finding.** The product names `pero_platform::send_signal` in one place, `signals.rs:24` (`Sender::system`). That sender is taken in three places (`command.rs:37`, `launcher.rs:35`, `adopted.rs:38`) and called in three:

| Call | Signal and target | Where the id comes from | What stands before the send |
| --- | --- | --- | --- |
| `shell.rs:99`, `SignalGate::send` | `Terminate` or `Kill` to `Group(P)`, `Kill` to `Process(P)` | P is `Pid::new` of `Child::id()` of the shell, read once at the spawn (`shell.rs:145`, `:70`) | The gate refuses a collected shell and a shell without a usable id (`shell.rs:89-94`) |
| `launcher.rs:170`, `Held::request_stop` | `Terminate` to `Process(W)` | W is the id the spawn of the wrapper gave (`launcher.rs:82`, `:139`) | The lock of Q6; the id is `None` after `wait` is ready and after a drop |
| `adopted.rs:70` | `Terminate` to `Process(pid)` | `ProcessRef::pid` | The checks of L3 in their order: `Pid::new`, not 1 and not the own id, the start, liveness |

- The id cannot be 0 (`Pid::new` refuses it), 1 (`send_signal` refuses it, and so does L3), or negative (a `Pid` is unsigned; the negation for a group happens inside `pero-platform`, which refuses what would become −1).
- A group signal exists only at `shell.rs:96`, and only for the shell. The shell is started with `process_group(0)` (`shell.rs:140`); `std` sets the group in the child before the exec and reports a failure as a failed spawn, so a shell that runs leads its own group, and P is never the group of the wrapper or of the daemon. The wrapper is itself started with `process_group(0)` (`launcher.rs:66`), and `SignalTarget::Group` is never built for it.
- Nothing is sent for an id that the system could have given away. `Signal::Kill` appears only at `sequence.rs:147`, `:148` and `:172`; each follows a look that does not collect or a collection that answered “not ended”, and after the collection nothing is asked for. The shell is looked at with `process_start` during the stop and collected only at `shell.rs:169`.
- No `Child::kill`, no `start_kill`, no `kill_on_drop`, no `libc`, no `nix`, no `unsafe`, no `Command` but `/bin/sh` and the `pero` executable. A dropped Tokio `Child` goes to the orphan queue and is collected later; nothing is signalled.

**2. Unit tests against X2, X4, X6, X11. No finding.** No test calls `send_signal` or runs a command that signals. Every refusal case hands in a recorder. The ids are 2147483647, 0, 1, the own id, none, or a held child (cases 53 and 56). `Launcher::new` and `run_wrapper` appear only in `tests/real.rs`, which has no timeout, no grace, no stopper and no stop request. The public `request_stop` is called by no unit test.

**3. Stop sequence. No finding but finding 1.** S1 to S11 are as specified: the termination signal to the group, the wait on the clock, the kill of the group and then of the shell, the sweep only for a shell that has ended and is held, nothing after the collection. The interim is marked with task 122 at the head of `sequence.rs` and at S3, S4, S6, S8, S10 list 1 and T6. The four readings of the developer are sound:
- Case 46 at `command::supervise`: `run_with` writes the file only from its `Ok` value (`command.rs:82-83`), so “the error is returned” is “no result file”.
- Case 42 with two “not ended” answers: the notification of the end is still kept at the first collection, so one more try at once is what S8 gives.
- Case 34 without “no sleep pending”: a sleep to a moment that has passed is not pending in `ManualClock`; the four records with the clock standing still say the same.
- One look after the kill of S4: S7 asks for a look when a wait begins. Without it the notification that is kept leads to the same look, so the outcome is the same either way (mutant S13 passes every test).

**4. `StartedStep`, `Stopper`, Q6. No finding.** The lock is taken inside each poll (`launcher.rs:223-231`) and never held across an await; mutant L04 makes the F15 test wait without an end. The held state ends in the ready poll and in `Drop`, before the `Child` is dropped. `request_stop(&ProcessRef)` and `wrapper_is_alive` read the id and the start before anything else.

**5. Result file and the rest. No finding.** One writer through `write_atomic` (`command.rs:164-170`); `ended_at` is read after the collection (`:120`); a listener that cannot be installed gives `NotStarted` with the text of R4 and both times at the moment it is found; the environment of the shell is `env_clear` and the variables of the step, and `PERO_TEST_CLOCK` reaches only the wrapper; three `Stdio::null()`; the only argument is `wrapper`; three process groups.

**6. Frozen acceptance tests. No finding.** The freeze holds. I read cases 9 to 15 and 17 to 20 against the code. None passes for a wrong reason: a 25 second command that ended by itself would give `exited` with the code 0 and no `stop`, each case asserts `stop` and the signal, and the whole target runs in about 1.5 seconds. Case 20 allows both outcomes of its race, and its outcome (i) does not depend on the look at which the request is found, so finding 1 does not touch it. Case 15, the timeout of `0s` without a request, gives `timeout` at the first look, as T4 says.

**7. Kind U table. No finding.** Every kind U case has a named test that checks its case; case 67 is withdrawn; the test for F15 of design review 2 is there.

**8. Workspace rules. No finding.** No `unwrap`, `expect`, `panic` or printing outside tests; no `unsafe`, no `cfg(target_os)`; typed errors; messages through `log`; time only from the clock; Tokio on one thread; no new package.

**9. Linux, by reading only.** The Linux side of what the wrapper calls reads right: `process_start` answers `Ok(None)` for the states `Z`, `X` and `x` of `/proc/<pid>/stat`, and the kernel sets the state before it notifies the parent; `try_wait` collects only when called. What the first Linux run could break:
- The order of SIGCHLD and the state in `/proc` (U1): were it the other way round, a stop would end only at the end of the grace, and cases 9, 10, 15, 17 and 18 would fail on the watchdog.
- What `dash` does with the trap commands of the stop cases (U7).
- The output of `/bin/ps -o pgid=` in `real` case 64 and in the stand-in script.
- Tokio uses a pidfd for a child on Linux, so the first poll of `StartedStep::wait` can be pending for one turn; the harness and the F15 test allow that.
- The races of cases 14 and 20 can fall the other way; both outcomes are allowed.

**10. Checks.** Above; all green.

**11. Mutants.** 49 faults, judged only by the 41 tests outside `real`.

| Result | Count | Which |
| --- | --- | --- |
| Failed an assertion, the run ended | 32 | S01, S07, S09, S10, S16, S24, S25, H01, H02, H04, L01, L03, L05, L06, L07, A01 to A07, A09, C01, C02, C04, C10, D01, D02, D04, D05, D06 |
| Failed an assertion, and other tests never ended | 7 | S04, S05, S06, S19, C05, C08, D03 |
| No assertion failed; tests never ended | 5 | S02, S08, S12, S15, L04 (finding 4) |
| Passed unnoticed | 5 | S11 (S8, finding 3), S14 (S3 and S5, finding 2), S13 (equivalent: the notification that is kept leads to the same look), L02 (equivalent on one thread: `Drop` ends the held state right after the ready poll), H05 (K4: `HeldShell::try_collect` does not mark the shell as collected; no unit test can build a `HeldShell` without a process, and the code reads right) |
| Did not compile | 1 definition | The first form of L01 (`let _ = self.lock();`, lint `let_underscore_lock`); redefined and then caught |

Judged by reading and not made as mutants, because they touch how a group is formed or only a `real` or acceptance test could catch them: `process_group(0)` removed from `HeldShell::start` (`real` and acceptance cases 1 and 2 would catch it) or from `Launcher::start` (`real` case 64, acceptance cases 1, 2 and 22); the answers of `HeldShell::has_ended` swapped (the acceptance stop cases); `started_at` read before the listeners (R2, by reading only); `env_clear` removed (the `real` test of the environment, which names every variable it allows).

## Unverified

- Everything on Linux.
- Finding 1 in the product end to end: the listener was measured, the rest is read. On Linux the same code of Tokio applies; not measured there.
- Two threads on the lock of Q6: one thread was tested, the rest is from reading.
- K-L10 was not looked for.

## Leftovers

No process. Under `target/` of the worktree, ignored by git and in no commit: `target/review-120-c1/` with the outputs of the checks and of the mutant runs, `mutate.py`, the scratch copy `mut/` and the probe `sigprobe/`. The build output of the two, in `mut/target/`, was removed with `cargo clean --manifest-path target/review-120-c1/mut/Cargo.toml`. The rest goes with a `cargo clean` of the worktree.
