Verdict: approved

# 120-wrapper-run: code review 2

Reviewed at commit ef27867, as the local diff between main (657cad7) and the task branch, `git diff origin/main...HEAD`. Development iteration 2 is `git diff eec2c72 ef27867`: 7 lines in `crates/pero-wrapper/src/sequence.rs`, the two test files `src/tests/sequence.rs` and `src/tests/stopping.rs`, and `notes.md`. Every other file of the crate is byte for byte what review 1 read at 14cebcf, so that reading stands and was not repeated; the safety reading of point 4 was. Read against `spec.md` (section 6 first), `code-review-1.md`, the section “Development, iteration 2” of `notes.md` and `CLAUDE.md`. The branch is not pushed.

No P0, P1 or P2 finding is open. Four P3 findings are open, for the backlog: the rest of finding 4 of review 1, and three new ones.

| Level | Open |
| --- | --- |
| P0 | 0 |
| P1 | 0 |
| P2 | 0 |
| P3 | 4: finding 4 of review 1 in part, and the new findings 6, 7 and 8 |

## The findings of review 1

| # | Level | State | How it was checked |
| --- | --- | --- | --- |
| 1 | P1 | **Closed** | Point 1 below: Tokio's sources, a probe of the listener (40 of 40), and the real `pero wrapper` writing `stop` `requested` with a timeout of `0s` |
| 2 | P3 | **Closed** | New test `a_shell_that_has_ended_when_the_grace_has_passed_is_not_killed` (`tests/sequence.rs:530`). Mutant S14 now fails it, and only it |
| 3 | P3 | **Closed** | The scripted shell keeps what is asked for after the collection (`tests/sequence.rs:57-61`, `:107-112`), and `Scene::outcome` asserts for every scripted case that it is nothing (`:289`). Mutant S11 now fails 13 tests on that assertion |
| 4 | P3 | **Open in part** | A sequence that waits for an event that never comes is now a failed assertion: S08 fails 6 tests, and S05, S06 and S19, which left tests waiting in round 1, now end with 9, 15 and 3 failed tests. Still open: a fault that makes the sequence spin without going back to the runtime (`>` for `>=` at the deadline, S02, and at the end of the grace, S15; the kill that is not sent once only, S12, by reading) and the lock of Q6 kept across the wait (L04) still show as a test binary that never ends. I did not run these four in this round, as instructed; the developer ran S02 and S15, and they never ended |
| 5 | P3 | **Closed** | Case 55 lets each stand-in end before its `StartedStep` goes. 31 runs of the recorder tests and `scripts/check.sh` printed no line “No such file or directory”, and no temporary folder of a test was left in the temp directory |

## New findings

### P3 (backlog)

6. **P3, `crates/pero-wrapper/src/sequence.rs:57-62`. R5, second sentence; `CLAUDE.md`, “Technical decisions” (Dependencies, Async runtime). Owner: developer, and whoever raises the version of Tokio.** The first look now finds the request because of what Tokio 1.55.1 does when the one task yields: the waker goes to a deferred list, and the scheduler wakes it only after it has polled the driver once without waiting (`runtime/scheduler/current_thread/mod.rs:424-512`). The documentation of `yield_now` names exactly this as something it does not promise (“the runtime will not drive the IO driver between every poll of a task”). No test would notice a version of Tokio that behaves otherwise: the listener of the new unit test is fired by a second task and not by the driver, and no test may send a real signal (X2). So a later change of the Tokio version can bring finding 1 back unseen. The comment at the turn does not name this dependency. With the version that `Cargo.lock` holds the statement is met.

7. **P3, `crates/pero-wrapper/src/tests/stopping.rs:78-83`. `CLAUDE.md`, “Tests and time” (a wait for an event of a real process has a watchdog); specification 7.2. Owner: developer.** `ended_by_itself` reads `process_start` in a loop without a bound. A stand-in that did not end, or a system that did not report an ended, uncollected child as “not running”, would make case 55 spin for ever, where before the change it could only fail. This is the kind of finding 4, in a new place. As the code stands the wait cannot hang (point 3), and a unit test of this crate cannot have a watchdog (7.2).

8. **P3, `crates/pero-wrapper/src/tests/sequence.rs:508-524`. T4. Owner: developer.** The test is named “… gives timeout at the first look” and its comment says “without a sleep on the clock”, but its only check of that, `pending_sleeps() == 0`, is made after the sequence has ended, when no sleep can be pending whatever the sequence did. The test holds the cause `timeout`, not the look at which it was found. Nothing in the specification is unheld by this: a later look would give the same result file.

## The points of this round

### 1. Finding 1: is the request found at the first look? Yes.

**The change.** `sequence::run` begins with `tokio::task::yield_now().await` (`sequence.rs:62`), after the shell is started and before the first look.

**By reading, Tokio 1.55.1 and mio 1.2.6, the versions of `Cargo.lock`.** The same code serves both systems down to the one system call.

| Step | Where |
| --- | --- |
| `yield_now` hands the waker of the task to the scheduler (`context::defer`) and returns pending | `tokio/src/task/yield_now.rs:55` |
| The wrapper is the future of `block_on` on the one `LocalRuntime` (`crates/pero/src/main.rs:137-142`), which runs the current-thread scheduler. It has started no task, so the loop of `block_on` goes to `park` | `runtime/scheduler/current_thread/mod.rs:928-991`, `:965` |
| `park` finds pending work, the deferred waker, and so polls the driver without waiting; only after that poll are the deferred wakers woken | `:424-427`, `:479-488`, `:490-512` (`driver.park_timeout` at `:504`, `defer.wake()` at `:507`) |
| The zero wait goes down through the time driver, the process driver and the signal driver to the I/O driver | `runtime/time/mod.rs:205-219`, `runtime/process.rs:36-39`, `runtime/signal/mod.rs:96-99`, `runtime/io/driver.rs:197-216` |
| The system call: `kevent` with a time of zero on macOS, `epoll_wait` with a timeout of 0 on Linux. Both return what is ready and do not wait | `mio/src/sys/unix/selector/kqueue.rs:95-117`, `epoll.rs:46-69` |
| An event of the self-pipe sets `signal_ready`; the signal driver then empties the pipe and tells every listener whose signal was recorded | `runtime/io/driver.rs:251-252`, `runtime/signal/mod.rs:105-127`, `signal/registry.rs:85-93` |
| The task is polled again, `yield_now` is ready, and the one poll of `has_arrived` finds the new value of the listener | `signal/mod.rs:67-88`, `crates/pero-wrapper/src/signals.rs:89-104` |

What this rests on outside Tokio: the handler has run before that poll of the driver. The handler only records the signal and writes one byte into the pipe (`signal/unix.rs:253-260`). A signal that is pending for a process with one thread is handled before that thread returns from a system call, and the start of the shell is at least one system call; the wrapper process starts no thread (`thread::spawn` and `spawn_blocking` appear nowhere in `crates/pero`, `pero-platform`, `pero-wrapper` and `pero-contracts`). So for a request “that arrived between the installation of the listeners and the start of the shell”, which is the case of R5, the byte is in the pipe before the turn. That the write makes the other end ready within the same call, on a socket pair under kqueue and under epoll, and that `epoll_wait` with a timeout of 0 cannot answer “interrupted”, is from knowledge of the two kernels, not from sources read here.

One request stays outside this, and outside R5: a signal that the process receives while that very poll runs is found one look later.

**Measured, macOS: the listener.** `target/review-120-c2/sigprobe/`, by X8. A child of the probe, built as `main.rs` builds the runtime, installs the two listeners in the order of R2, receives one SIGTERM while its only thread is blocked in a read, starts a shell as `HeldShell::start` does (`/bin/sh -c 'exit 0'`, never signalled), and looks as S1 does.

| Child | Rounds | The request at the first look |
| --- | --- | --- |
| One `yield_now` before the look (ef27867) | 40 | shown, 40 of 40 |
| The look at once (14cebcf, the control) | 40 | not shown, 40 of 40 |

**Measured, macOS: the real `pero wrapper` of the unchanged tree.** `target/review-120-c2/e2e/`, by X8: it uses only the public `Launcher`, `StepStart` and `Stopper`, starts a step with a timeout of `0s` and the command `exec /bin/sleep 3`, and asks once for a stop, through the `Stopper` of the `StartedStep` it holds, a swept number of microseconds after `Launcher::start` returned. With a timeout of `0s` the cause is decided at the first look, so `requested` can only come from a request found at that look; the code of 14cebcf could not write it.

| Sweep | Rounds | Wrapper ended by signal 15, no result (R3: before the listeners) | `stop` `requested` | `stop` `timeout` |
| --- | --- | --- | --- | --- |
| 0 to 3 ms, step 0.1 ms | 186 | 186 | 0 | 0 |
| 0 to 100 ms, step 5 ms | 63 | 6 | 0 | 57 |
| 4 to 12 ms, step 0.1 ms | 486 | 27 | 8 | 451 |

The 8 results hold `"exit": {"kind": "signaled", "signal": 15}, "stop": "requested"`, with both times at T0. They lie where the rounds change from “ended by signal 15” to `timeout`, which is where the window between the listeners and the first look is. This shows R5, R6 and T4 together in the product. It does not show that no request in the window was missed: a round with `timeout` cannot tell a late request from a missed one. For that I rely on the probe of the listener and on the reading above.

**What else the turn changes: nothing that a statement names.**
- The order of R2 is untouched: the listeners, `started_at`, the shell (`command.rs:57-82`). The turn is between the start of the shell and the first look, inside `sequence::run`.
- No time passes that a clock sees: no timer, no sleep, no read of the clock. T6 speaks of waiting for a moment, and this waits for none. `started_at` is read before the shell is started, as T1 says, and the deadline is still `started_at` and the timeout.
- A shell that ends in that turn is found by (a) at the first look and ended by itself, as S1 says, whatever else is true. In the probe the shell `exit 0` had not ended at the first look in 80 of 80 rounds.
- D2 holds through the turn. The poll of the driver collects only children whose `Child` value was dropped, each by its own `try_wait` (`tokio/src/process/unix/orphan.rs`, `reap_orphans` and `drain_orphan_queue`); it never waits for “any child”, and the shell is held.
- The frozen acceptance cases pass as before, case 15 (a timeout of `0s` without a request gives `timeout`) and case 20 included.

### 2. The new unit test of finding 1

`a_request_shown_only_after_a_turn_of_the_runtime_is_found_at_the_first_look` (`tests/sequence.rs:486-506`), with `Scene::request_stop_shown_after_a_turn` (`:243-255`).

- **Does it model the listener of the system?** In the one respect that matters, yes. The notification exists from the start, and the listener shows it only once the code of the wrapper has gone back to the runtime: the scripted listener is fired by a second task that is queued behind the task of the wrapper and waits until that task has begun to run. With the system the same moment is the poll of the driver. What the model cannot see is finding 6: a runtime that runs its tasks but does not poll its driver before it resumes a task that yielded.
- **Does it fail without the fix?** Yes, and for the right reason. Mutant M1, the turn removed, fails this test and no other (`stop` is `timeout`). Mutant M2, the turn moved behind the first look, fails it too, so the test holds the place of the turn and not only its presence. Mutant S01, the deadline looked at before the request, fails it and case 38.
- It sends no signal and starts no process.

### 3. Findings 2, 3, 5 and 4; the wait of case 55

The mutants are in the table below. On the wait of case 55, `ended_by_itself`:

- **It cannot hang as the code stands.** The stand-in `record-wrapper.sh` ends by itself as soon as its standard input is at its end, and `Launcher::start` has closed that input before it returns (`launcher.rs:94-102`). While the `StartedStep` is held nothing collects the stand-in: Tokio collects a child only when its wait is polled or when its `Child` value is dropped. So the id stays the stand-in's own, and `process_start` answers `Ok(None)` from its end on: on macOS by the state `SZOMB` (`pero-platform/src/sys/macos.rs:67`), on Linux by the state `Z` of `/proc/<pid>/stat` (`sys/procfs.rs:78`). An error of the look, or a missing start, is an `unwrap` and fails the test; it does not hang it.
- **Linux.** The same statement, 014 PS5, is held on Linux by the platform's acceptance case 40 (`tests/acceptance/tests/platform/process.rs:182`), which runs in the pull request check and was green when 014 was merged. The stop sequence of the product rests on it too (S7).
- It only reads, for a child that the test started and holds (X2, X11).
- A remark on `notes.md`, no finding: it says that a stand-in dropped after its end “stays uncollected … until Tokio collects its orphans or the test binary ends”. By Tokio's source the drop itself collects a child that has ended (`process/unix/reap.rs:122-129`, `pidfd_reaper.rs:203-210`), so nothing is left even for a moment. `Drop for StartedStep` ends the held state before that (`launcher.rs:236-242`), as Q2 asks.
- 30 runs of the recorder tests in a row on the loaded machine: 30 green, 44 passed each.

### 4. Safety. No finding.

The reading of review 1 was repeated on ef27867.

- The product names `pero_platform::send_signal` in one place, `signals.rs:24`. `Sender::system()` is taken in three places (`command.rs:37`, `launcher.rs:35`, `adopted.rs:38`), and a sender is called in three (`shell.rs:99`, `launcher.rs:170`, `adopted.rs:70`).
- Every id that reaches a send is one of X1: the id of the shell, read once from its `Child` at the spawn (`shell.rs:145`, `:70`) and refused by the gate once the shell is collected (`shell.rs:89-94`, `:169-175`); the id that the spawn of the wrapper gave, `None` after `wait` has its answer and after a drop (`launcher.rs:139`, `:223-241`); the id of a `ProcessRef` after the four checks of L3 in their order (`adopted.rs:47-65`).
- `Signal::Kill` appears at `sequence.rs:154`, `:155` and `:179` only, and `SignalTarget::Group` at `shell.rs:96` only.
- No `Child::kill`, `start_kill`, `kill_on_drop`, `libc`, `unsafe`, `cfg(target_os)`; the only programs started are `/bin/sh` and the `pero` executable.
- Iteration 2 adds no send, no id and no target. The turn does not let anything collect the shell (point 1), so no id can be free when the stop sequence sends.
- The tests: no test calls `send_signal` or runs a program that signals; every path of the new tests that could send holds a recorder over the id 2147483647; `Launcher::new` and `run_wrapper` appear only in `tests/real.rs`; the new look of case 55 only reads.

No way to signal a foreign process was found.

## What was run

All on macOS. Nothing ran on Linux. Every output is in `target/review-120-c2/`; every command had a time limit and wrote to a file.

On the unchanged tree at ef27867 (the tree was clean; the test binary and `target/debug/pero` are newer than the last change of a source file):

| Command | Result |
| --- | --- |
| The recorder tests: the unit test binary, started itself with `--skip real::` under an alarm | green, 44 passed, 9 filtered out; then 30 more runs, 30 green |
| `cargo test -p pero-wrapper --lib --locked -- real::` | green, 9 passed; then 5 more runs, 5 green |
| `cargo test -p pero-acceptance --locked --test wrapper_run` | green, 22 passed, 1.68 s; then 3 more runs, 22 passed each (1.58 s, 1.37 s, 1.41 s) |
| `scripts/check.sh` | green, “all checks passed”, 1001 tests passed, 0 failed |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | green |
| `git diff --exit-code 0f7ab0f61df6daaadd65f9671e9d9e8a01445ae2 HEAD -- tests/acceptance/` | no output, exit 0 |
| `crates/pero/` against main | unchanged |
| Files changed against main outside `crates/pero-wrapper/`, `tasks/120-wrapper-run/` and the frozen acceptance files | `Cargo.lock` (the two lines: `pero-wrapper` under `pero-acceptance`, `log` under `pero-wrapper`) and `docs/open-questions.md` |
| `pgrep -fl` for `pero wrapper`, `pero daemon`, `pero_wrapper-`, `sigprobe`, `e2eprobe`, after every batch | nothing of mine, each time |

One run of mine failed and is no finding: I first started `real::` from the test binary itself, outside cargo, and 1 of the 9 tests failed on its own precondition, that the test process has `CARGO_PKG_NAME` in its environment (`tests/real.rs:176`). Through cargo, as the check runs it, all 9 pass.

**Mutants.** In a scratch copy of the crate under `target/review-120-c2/mut/`, never in `crates/`. For each, the test binary was built with `cargo test --lib --offline --no-run` and then started itself with `--skip real::` under `perl -e 'alarm shift; exec @ARGV' 60`, so the limit was on the test binary. No `real::` test, no acceptance test, no `cargo test --workspace` and no `scripts/check.sh` ran on a mutant. No mutant touched how an id is obtained or named the system sender. S02, S12, S15 and L04 were not run. Every run ended by itself, in under a second.

| Mutant | Fault | Result (44 tests) |
| --- | --- | --- |
| B0 | none, the copy as it is | 44 passed |
| M1 | no turn before the first look (the code of 14cebcf) | 1 failed: the new test of finding 1 |
| M2 | the turn behind the first look | 1 failed: the same |
| S01 | the deadline looked at before the request (R6) | 2 failed: case 38 and the new test of finding 1 |
| S14 | the clock read before the shell is asked (S3, S5) | 1 failed: the new test of finding 2. Round 1: passed unnoticed |
| S11 | one more kill asked for after the collection (S8) | 13 failed, on the new assertion. Round 1: passed unnoticed |
| S08 | no kill of the shell itself (S4) | 6 failed. Round 1: no assertion failed, tests never ended |
| S05 | the grace ignored | 9 failed. Round 1: tests never ended |
| S06 | the termination signal to the process, not the group | 15 failed. Round 1: tests never ended |
| S19 | a look that fails counts as an ended shell | 3 failed. Round 1: tests never ended |

**Probes**, both by X8, described under point 1. The probe of the listener signals only its own child, started in a process group of its own and held, once, through `pero_platform::send_signal`, after the child said that its listeners are installed. The second probe sends nothing itself: it asks the product's `Stopper` of a `StartedStep` it holds, once per round, as acceptance case 20 does. Every child ended by itself: 80 of 80 and 735 of 735.

I ran `kill`, `pkill` and `killall` on nothing, sent no signal by hand, and ran no `rm`.

## Unverified

- **Everything on Linux.** What the first Linux run could break:
  - The turn. I found no difference in the sources: the same code of Tokio stands above `epoll_wait` with a timeout of 0. If one turn were not enough there, R5's corner would give `timeout` again, and no test of the check would fail, because no test can see it.
  - Case 55: if an ended, uncollected child were not “not running” there, the test would spin until the job reaches its limit of 30 minutes (finding 7). The platform's case 40 holds the statement on Linux.
  - As in review 1: the order of SIGCHLD and the state in `/proc` (U1; cases 9, 10, 15, 17 and 18 would fail on the watchdog), what `dash` does with the trap commands (U7), the output of `/bin/ps -o pgid=`, and the two races of cases 14 and 20, where both outcomes are allowed.
- **A request in the window that is missed, in the real wrapper.** The sweep shows the cause `requested` 8 times and cannot tell a late request from a missed one in the other rounds.
- The kernel side of point 1 (a write that makes the pipe ready within the call; no “interrupted” from a poll that does not wait) is from knowledge, not from sources.
- The faults S02, S12, S15 and L04 against the new tests: not run by me. S12 is from reading alone.
- Two threads on the lock of Q6, and K-L10: as in review 1.

## Process and leftovers

- **The two processes of development iteration 2**, pid 28393 and pid 29634, the recorder test binary of the faults S02 and S15: not mine, not signalled by me. They were there when I began and were gone when I looked at 23:10 local time; someone else ended them. No run of mine rebuilt their binary (its time is still 22:49:30). No rule of section 6 was broken by them: the binary holds only recorders and the ids of X11, so nothing could be signalled; the developer wrote them down and did not signal them, as X9 says. Their cause is the open part of finding 4.
- A remark, no finding: the developer made its six faults in the working tree itself and restored the file. The tree is clean, and the binaries in `target/` were built after the restore.
- **Mine: no process.** Under `target/` of the worktree, ignored by git and in no commit: `target/review-120-c2/`, 5.6 MB, with the outputs, the driver `mutate2.py`, the sources of the scratch copy `mut/` and of the two probes `sigprobe/` and `e2e/`, and the 735 small folders of the second probe under `e2e-work/`. The build output of the three was removed with `cargo clean --manifest-path`. The rest goes with a `cargo clean` of the worktree.
