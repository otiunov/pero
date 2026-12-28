# 120-wrapper-run: test cases

Design iteration 2. The statements are those of `spec.md`, section 5 (P, C, T, R, S, E, Q, L, K, N), section 6 (X) and section 7.3 (WH).

The numbers of iteration 1 stand. New cases have new numbers: 23 to 25 (unit), 81 to 83 (review) and 95 (command). Case 67 is withdrawn and its number is not used again. `notes.md` lists every case that changed.

Kinds:

- **A** acceptance test, written by the acceptance test author before development, in the new target `tests/acceptance/tests/wrapper_run/`. Frozen.
- **U** unit test, written by the developer inside `crates/pero-wrapper`.
- **R** checked by the code reviewer by reading.
- **C** a command that the developer and the integration tester run.

## Safety rules for every test

Section 6 of the specification binds every case here. In short:

- No test calls `pero_platform::send_signal`, and no test and no test command runs `kill`, `pkill` or `killall` (X2).
- An acceptance test asks the product to signal only a step or a wrapper that the test itself started and still holds (X3). It passes to the public `pero_wrapper::request_stop` only the unchanged value of `StartedStep::process()`, before the step is given to `wait_wrapper`.
- Every case in which nothing may be sent is a unit test with a recorder, outside the module `real`, and fails by finding a record (X4, X6). None of them is an acceptance test.
- A unit test hands to a path that could send only the id 2147483647, the ids 0 and 1, its own id, or the id of a child it holds at that moment (X11). No unit test stops a real command (X6).
- Every command below ends by itself within 30 seconds, also when the product does nothing (X5). The longest are those that sleep for 25 seconds.
- A process id that a test reads from a file (`child.txt`, `shell.txt`, `wpid.txt`) is only compared or looked up with `pero_platform::process_start` and `process_is_alive`. It is never signalled (X1).
- Every wait of an acceptance test for a real process has the watchdog of `wait_for`, the wait for the end of a wrapper included (X10, WH2).
- On a tree with unfinished or changed code of sections 5.5, 5.7 and 5.8, command case 95 is run and is green before anything else (X7).

## Conventions of the acceptance tests

- `sb` is `Sandbox::new()`. T0 is `t0()`, the time its clock starts at: `2026-12-25T03:00:00.000Z`.
- **Through the launcher.** The test is `#[tokio::test(flavor = "local")]`. `launcher` is `pero_acceptance::launcher(&sb)`. `work` is the folder `work` below `sb.apps_root()`, created by the test, and the result file is `result.json` in `sb.apps_root()`. “The step of COMMAND” is `StepStart::new(RunId::new(t0(), 7), StepKey::Step(StepId::new("s").unwrap()), 1, COMMAND, <the path of work>, <the path of the result file>).env({"PATH": STEP_PATH})`, followed by `.timeout(…)` and `.grace(…)` where the case names them; a case that names no timeout calls neither. “Start” is `launcher.start(step).await`, which must be `Ok`; `started` is its value.
- **Through a daemon.** The workflow file is written with `sb.write_workflow("demo", name, text)`, the daemon is `sb.start_daemon()`, the run is `sb.run_start("demo", name)`. The command runs in `sb.apps_root()`. The text of a workflow file is

  ```yaml
  format: 1
  name: <name>
  steps:
    - id: <step>
      timeout: 1m
      run: |
        <command, on one line>
  ```

- “Wait for `x.txt`” is `wait_for` until the file exists in the working directory of the command. “Write `go.txt`” creates that file there.
- “The process of `x.txt`” is the trimmed text of that file parsed as `u32`, made a `Pid`, together with its start: `pero_platform::process_start` of it, which must be `Ok(Some)` at that moment. “Wait until it has ended” is `wait_for` until `pero_platform::process_is_alive` of that id and that start is `Ok(false)`. Both only look.
- “Move the clock by d” is `sb.clock().advance(d)`. The clock is moved only where a case says so.
- “The result” is: `wait_for` until the result file exists, then `StepResult::from_json` of its bytes. Through a daemon it is `wait_for` until `sb.state().result(&run_id, step, 1)` is found. Every result is also checked for `format == StepResult::FORMAT` and for the `run_id`, the `step` and the attempt 1 of the step, and for `started_at == T0`.
- “The wrapper ends with 0” is `pero_acceptance::wait_wrapper(started).await` giving a status with the code 0. Every launcher case ends with it unless the case says otherwise. No test awaits `StartedStep::wait` itself (X10).
- `exited c`, `signaled n` stand for `Exit::Exited { code: c }` and `Exit::Signaled { signal: n }`.

**When a case fails.** The watchdog of `wait_for` or a failed assertion ends the test. The wrapper and its step are not signalled: the command ends by itself after the time of the table below, and a wrapper that works ends with it. A wrapper that hangs stays and is found by command case 94 (specification, 7.3 and X9).

## The commands

| Name | Command | Ends by itself after |
| --- | --- | --- |
| SLEEP | `echo ready > ready.txt; exec sleep 25` | 25 s |
| TRAP | `trap 'wait; exit 7' TERM; sleep 25 & echo ready > ready.txt; wait` | 25 s |
| STUBBORN | `trap 'echo term > term.txt' TERM; (trap '' TERM; echo ready > ready.txt; exec sleep 25) & wait; wait; wait` | 25 s |
| LEFTOVER | `echo $$ > shell.txt; (trap '' TERM; sh -c 'echo $PPID' > child.txt; echo ready > ready.txt; sleep 25; echo survived > survived.txt) & wait` | 25 s |
| BACKGROUND | `(sleep 1; echo survived > survived.txt) & exit 0` | 1 s |
| GATE(c) | `echo ready > ready.txt; i=0; while [ ! -f go.txt ] && [ $i -lt 200 ]; do sleep 0.1; i=$((i+1)); done; exit c` | 23 s, measured under `/bin/sh` and `/bin/dash` of macOS |
| STDIN | `if read line; then echo data > stdin.txt; else echo eof > stdin.txt; fi` | at once |
| WHO | `ps -o pgid= -p $$ > pgid.txt; echo $PPID > wpid.txt; ps -o pgid= -p $PPID > wpgid.txt; ps -o ppid= -p $PPID > wppid.txt` | at once |
| NOISY | `echo OUT-120-MARK; echo ERR-120-MARK >&2; echo done > done.txt` | at once |
| EARLY | `echo started > started.txt; exec sleep 25` | 25 s |

What they do:

- SLEEP is one process, the shell replaced by `sleep`, and dies of the termination signal.
- TRAP handles the signal: its trap waits until the `sleep`, which dies of the same signal, is gone, and then exits with 7. So when its shell has ended, nothing of its group is left.
- STUBBORN notes the signal in `term.txt` and goes on, and its child ignores it, so only a kill ends it.
- LEFTOVER has a shell, whose process id is in `shell.txt`, that dies of the signal, and a child, whose process id is in `child.txt`, that ignores it.
- BACKGROUND ends at once and leaves a process that writes a file a second later.
- GATE waits until the test writes `go.txt`, and gives up after 200 rounds.
- A number read from a file is the trimmed text parsed as `u32`.

No command depends on whether the shell replaces itself with the last command of a list (specification, 7.4): where one process is needed the command says `exec`, and every other command ends in a builtin.

## Acceptance tests

### Groups and the command

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 1 | Launcher; the step of WHO | Start; the result | `exited 0`, no `stop`. `wpid.txt` equals `started.process()`’s `pid`, which is `Some`. `wpgid.txt` equals `wpid.txt`. `pgid.txt` differs from `wpgid.txt` | P1, P2, P3 | A |
| 2 | Daemon; workflow `who`, step `who`, WHO | Run; `sb.wait_finished` | `wpgid.txt` equals `wpid.txt` and differs from `daemon.pid()`. `wppid.txt` equals `daemon.pid()`. `pgid.txt` differs from `wpgid.txt` and from `daemon.pid()` | P1, P2 | A |
| 3 | Launcher; the step of STDIN | Start; the result | `exited 0`; `stdin.txt` is `eof\n` | C2 | A |
| 4 | Daemon; workflow `noisy`, step `talk`, NOISY | Run; `sb.wait_finished`; then `daemon.terminate()` | `done.txt` exists. Neither `OUT-120-MARK` nor `ERR-120-MARK` is in the standard output or the standard error of the daemon | C2 | A |
| 5 | Launcher; the step of `exit 3` | Start; the result | `exited 3`, no `stop`, `ended_at == T0`. The wrapper ends with 0 | E1, E4, E5, 4.5, WH2 | A |

### Time

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 6 | Launcher; the step of GATE(4), no timeout | Start; wait for `ready.txt`; move the clock by 5 s; write `go.txt`; the result | `exited 4`, no `stop`, `started_at == T0`, `ended_at == T0 + 5 s` | T1, T5, E1 | A |
| 7 | Launcher; the step of GATE(0), timeout `1m` | Start; wait for `ready.txt`; move the clock by 59 s; write `go.txt`; the result | `exited 0`, no `stop`, `ended_at == T0 + 59 s` | T3, S12 | A |
| 8 | Launcher; the step of GATE(0), no timeout | Start; wait for `ready.txt`; move the clock by 1 day; write `go.txt`; the result | `exited 0`, no `stop` | T2 | A |

### The timeout and the stop sequence

Timeout `1m` and grace `10s` unless the case says otherwise.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 9 | Launcher; the step of SLEEP | Start; wait for `ready.txt`; move the clock by 60 s; the result | `signaled 15`, `stop` `timeout`, `ended_at == T0 + 60 s`. The wrapper ends with 0 | T2, T3, S2, C3, E2, E7 | A |
| 10 | Launcher; the step of TRAP | As 9 | `exited 7`, `stop` `timeout`, `ended_at == T0 + 60 s` | E2, E7 | A |
| 11 | Launcher; the step of STUBBORN | Start; wait for `ready.txt`; move the clock by 60 s; wait for `term.txt`; move the clock by 10 s; the result | `signaled 9`, `stop` `timeout`, `ended_at == T0 + 70 s` | S2, S3, S4, T5, E7 | A |
| 12 | Launcher; the step of STUBBORN, grace `0s` | Start; wait for `ready.txt`; move the clock by 60 s; the result | `signaled 9`, `stop` `timeout`, `ended_at == T0 + 60 s` | S5 | A |
| 13 | Launcher; the step of STUBBORN | Start; wait for `ready.txt`; move the clock by 600 s; wait for `term.txt`; move the clock by 10 s; the result | `signaled 9`, `stop` `timeout`, `ended_at == T0 + 610 s`: the grace counted from the signal | S2 | A |
| 14 | Launcher; the step of LEFTOVER | Start; wait for `ready.txt`; take the process of `shell.txt` and the process of `child.txt`; move the clock by 60 s; wait until the process of `shell.txt` has ended; move the clock by 10 s; the result; then wait until the process of `child.txt` has ended | `signaled 15`, `stop` `timeout`, and `ended_at` is `T0 + 60 s` or `T0 + 70 s`. After the last wait, `survived.txt` does not exist | S2, S4, S6, E2, E7 | A |
| 15 | Launcher; the step of `exec sleep 25`, timeout `0s` | Start; the result. The clock is not moved | `signaled 15`, `stop` `timeout`, `ended_at == T0` | T4 | A |
| 16 | Launcher; the step of BACKGROUND | Start; the result; then wait for `survived.txt` | `exited 0`, no `stop`, `ended_at == T0`. `survived.txt` appears: the process left behind was not signalled | S12 | A |

Case 14 is the one case in which a process outlives the shell during a stop. It asserts what holds in this task and with 122 alike: after the stop nothing of the group is left, and the child never reached the end of its `sleep`. In this task the wrapper kills the child as soon as the shell has ended (S6), so the shell is collected at `T0 + 60 s`, or at `T0 + 70 s` when the test has moved the clock before the wrapper read it. With 122 the child is killed when the grace has passed, at `T0 + 70 s`. The test moves the clock the second time only after it has seen that the shell has ended, so the kill of S4 never reaches a running shell and the exit is `signaled 15` either way. A wrapper that does not kill what outlives the shell lets the child live for its 25 seconds; the child then writes `survived.txt` before it ends, and the case fails on that file.

In case 13 a wrapper that counts the grace from the deadline kills at once and gives `T0 + 600 s`.

### The stop request

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 17 | Launcher; the step of SLEEP, timeout `1m` | Start; `stopper = started.stopper()`; wait for `ready.txt`; `stopper.request_stop()`; the result | The request returns `Ok(StopRequest::Sent)`. `signaled 15`, `stop` `requested`, `ended_at == T0`. The wrapper ends with 0 | R1, R5, Q1, Q3, E2 | A |
| 18 | Launcher; the step of SLEEP, no timeout | Start; `p = started.process()` cloned, which is `Some`; wait for `ready.txt`; `wrapper_is_alive(&p)`; `pero_wrapper::request_stop(&p)`; the result; the wrapper ends with 0; then `wrapper_is_alive(&p)` again | `Ok(true)`; `Ok(StopRequest::Sent)`; `signaled 15`, `stop` `requested`; after the end `Ok(false)` | L1, L2, L3, R5 | A |
| 19 | Launcher; the step of STUBBORN, grace `10s`, no timeout | Start; wait for `ready.txt`; `started.stopper().request_stop()`; wait for `term.txt`; move the clock by 10 s; the result | `Ok(Sent)`. `signaled 9`, `stop` `requested`, `ended_at == T0 + 10 s` | S2, S3, S4, R5 | A |
| 20 | Launcher; the step of EARLY, no timeout | Start; at once `started.stopper().request_stop()`; then `status = pero_acceptance::wait_wrapper(started).await` | The request returns `Ok(Sent)`. Then one of two: (i) `status` has the code 0, and the result file holds `signaled 15` with `stop` `requested`; or (ii) `status` has no code and the signal 15, the result file does not exist, and `started.txt` does not exist | R2, R3, R5, 4.5, WH2 | A |

Case 20 has two right outcomes because the request races with the start of the wrapper. Both are checked in full, and any third one fails. Its wait is the `wait_for` inside `wait_wrapper`, so a wrapper that neither ends nor writes a result fails the case on the watchdog.

### The wrapper without its daemon

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 21 | Daemon; workflow `gate`, step `wait`, GATE(0) | Run; wait for `ready.txt`; `daemon.terminate()`; write `go.txt`; the result | The daemon exits with 0. Then the result: `exited 0`, no `stop` | N1, P1 | A |
| 22 | The same | Run; wait for `ready.txt`; drop the `Daemon` while it is held, which kills its process group (020 H9); write `go.txt`; the result | The result: `exited 0`, no `stop`. A wrapper in the group of the daemon would have been killed and would write nothing | N1, P1 | A |

A timeout cannot be tested through a daemon yet: the engine stub of 020 passes none. Cases 9 to 16 run the same wrapper without a daemon.

### What 122 changes

No acceptance case asserts the interim of D4, so 122-wrapper-grace-group has no frozen test of this task to change.

| Cases | Why they hold with 122 as they are |
| --- | --- |
| 1 to 8, 16, 21, 22 | Nothing is stopped |
| 9, 15, 17, 18, 20 | The command is one process, the shell itself. When it has ended, its group is empty |
| 10 | The trap of TRAP waits for the `sleep` before the shell exits. When the shell has ended, its group is empty |
| 11, 12, 13, 19 | The grace passes while the shell still runs. The kill of the group comes at the end of the grace in both designs |
| 14 | It asserts only what both designs give, and allows both values of `ended_at`. 122 may narrow it to `T0 + 70 s`; it need not |

The prototype ran the commands of cases 9 to 15 and 17 to 19 through the stop sequence of this task and through one that waits for the whole group, under `/bin/sh` and `/bin/dash` of macOS: the exit, the cause and `ended_at` were the same, except `ended_at` of case 14 (`notes.md`).

What does change with 122 is in unit tests, which are not frozen: cases 32 and 37 assert list 1 of S10, and cases 42, 43 and 45 script a shell that ends within the grace (specification, 10.2).

## Unit tests

Outside `real` unless marked. “Scripted” means the stop sequence runs against the private interface of K6 with a scripted shell, a recorder in place of the system and a `ManualClock`: no process is started and nothing is sent. `rec` is what the recorder holds. **P, the scripted id, is 2147483647 in every case** (X11).

### The wait and the stop sequence, scripted

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 30 | A shell that ends with the code 0 | Run to the result | `rec` is empty. `exited 0`, no `stop` | S1, S12, E1 | U |
| 31 | A shell that a signal 13 ends | Run | `rec` is empty. `signaled 13`, no `stop` | E1, E7 | U |
| 32 | Timeout `1m`, grace `10s`; a shell that ends when it gets the termination signal | Wait for one pending sleep: `next_deadline()` is `T0 + 60 s`. Set the clock to `T0 + 59 s`: nothing recorded. Set it to `T0 + 60 s` | `rec` is `[Terminate→Group(P), Kill→Group(P)]`. `signaled 15`, `stop` `timeout`, `ended_at == T0 + 60 s` | T2, T3, T6, S2, S6, S10 | U |
| 33 | The same, with a shell that ends only when its process is killed | Set the clock to `T0 + 60 s`; wait for one pending sleep: `next_deadline()` is `T0 + 70 s`, and `rec` is `[Terminate→Group(P)]`. Set the clock to `T0 + 70 s` | `rec` is `[Terminate→Group(P), Kill→Group(P), Kill→Process(P), Kill→Group(P)]`. `signaled 9`, `stop` `timeout`, `ended_at == T0 + 70 s` | S3, S4, S6, S10 | U |
| 34 | As 33 with grace `0s` | Set the clock to `T0 + 60 s` | The same four records, and no sleep was pending between the first and the second | S5 | U |
| 35 | As 33; the clock jumps from `T0` to `T0 + 600 s` | Wait for one pending sleep | `next_deadline()` is `T0 + 610 s` | S2 | U |
| 36 | A timeout of `u64::MAX` seconds | Start; the shell ends | No panic, `rec` is empty, no `stop` | T2 | U |
| 37 | No timeout; a shell that ends when it gets the termination signal | Deliver a stop request | `rec` is `[Terminate→Group(P), Kill→Group(P)]`. `stop` `requested` | R5, S10 | U |
| 38 | Timeout `1m`; the clock is set to `T0 + 60 s` and a stop request is delivered before the wrapper looks | Run | `stop` `requested` | R6 | U |
| 39 | Timeout `1m`; the shell has ended and the clock is at `T0 + 60 s` when the wrapper looks | Run | `rec` is empty; no `stop`; `ended_at == T0 + 60 s`. The scripted shell was never asked for the look of S7: the end was found by `try_wait` | S1, E1 | U |
| 40 | As 33, stopped by a request at `T0`; during the grace a second request is delivered, and the clock is set to `T0 + 5 s` | Then set the clock to `T0 + 10 s` | After the second request `rec` is still `[Terminate→Group(P)]` and `next_deadline()` is still `T0 + 10 s`. At the end the four records of 33 and `stop` `requested` | R7, Q5 | U |
| 41 | Timeout `1m`, grace `2m`; a shell that ends only when killed; a stop request at `T0` | Set the clock to `T0 + 60 s`, then to `T0 + 120 s` | At `T0 + 60 s` nothing new is recorded: the deadline is not looked at once a stop has begun. `stop` `requested`, `ended_at == T0 + 120 s` | T3 | U |
| 42 | A shell that is seen as ended while `try_wait` still says “not ended” once | Stop by timeout | `Kill→Group(P)` of the sweep is recorded once. The wrapper waits for one more notification, collects, and records nothing after the collection | S7, S8 | U |
| 43 | The look at the shell returns an error | Stop by timeout; the shell ends within the grace | `rec` is `[Terminate→Group(P)]`. The result is written | S9, S10 | U |
| 44 | The same; the shell ends only when killed | Stop by timeout; the grace passes | `rec` is `[Terminate→Group(P), Kill→Group(P), Kill→Process(P)]` | S9, S10 | U |
| 45 | The recorder answers every signal with `SignalError::NotPermitted`; a shell that ends by itself during the grace | Stop by timeout | The sequence goes on: the result is written with `stop` `timeout` | S11 | U |
| 46 | `try_wait` returns an error | Run | `WrapperError::Wait` with the step key; no result file; nothing recorded after the error | E6 | U |
| 47 | The part of the type of K4 that decides whether a signal may be sent, built over the id P and marked as collected by the function that the collection calls. No process is started | Ask it to send each of the two signals to each of the two targets | `rec` is empty | K4, X4 | U |
| 48 | A shell that ends by itself after the clock was moved by 5 s | Run | `started_at == T0`, `ended_at == T0 + 5 s` | T1, T5 | U |
| 25 | The same part as in 47, built for a shell without a usable id, three times: no id, the number 0, the number 2147483648. No process is started | Ask it to send each signal to each target | `rec` is empty. Each request is answered as a signal that was not sent, which the stop sequence logs and passes over (S11) | K3, S11, X4 | U |

### The document

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 49 | `StepStart` without `timeout` and `grace` | Write the document | No member `timeout`; `grace` is `"1m"` | 4.1, 4.6 | U |
| 50 | `StepStart` with `.timeout(10m).grace(0s)`, and one with `.timeout(1m).timeout(2m)` | Write and read back | `"10m"` and `"0s"`; the last call wins: `"2m"` | 4.1, 4.6 | U |
| 51 | A document of the 020 form, without the two members | Read | A step with no timeout and a grace of 60 s | 4.6 | U |
| 52 | A document with an unknown member | The private function behind `run_wrapper`, with a recorder | `WrapperError::Input`; nothing started, nothing written | 4.6, 020 W6 | U |

### Stopping from the daemon’s end, with a recorder

W is the process id of the stand-in script, a child that the test started through the launcher and holds while it asks.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 53 | A launcher with a recorder; the stand-in script as the executable | Start; `request_stop()` on a stopper and on its clone while the `StartedStep` is held; then `wait` | Each returns `Ok(Sent)`; `rec` is twice `Terminate→Process(W)`, W as `started.process()` names it. The stand-in ends with its code 7 and not by a signal | Q1, Q3 | U |
| 54 | The same | Start; take a stopper; `wait` | The held state that the stopper shares holds no id any more. `request_stop` is not called here: the id is free (X11) | Q2, Q6 | U |
| 55 | The same, twice | Start; take a stopper; drop the `StartedStep`. The second time: make the future of `wait` and drop it before it is polled | Both times the held state holds no id any more. `request_stop` is not called | Q2 | U |
| 56 | The same; the recorder answers `NoSuchProcess`, then an error | Start; `request_stop()` twice while the `StartedStep` is held; then `wait` | `Ok(NotSent)`, then `StopError::Signal` with the id W and the message `cannot ask the wrapper process <W> to stop` | Q3, 4.3 | U |
| 23 | A `Stopper` over a held state that was built with the id 2147483647, and a recorder. No process is started | `request_stop()`; then end the held state with the function that `wait` and the drop of a `StartedStep` call; then `request_stop()` on the stopper and on a clone | First `Ok(Sent)`, and `rec` is `[Terminate→Process(2147483647)]`. Afterwards `Ok(NotSent)` twice, and `rec` has not grown | Q2, Q4, Q5, X4 | U |
| 24 | A `Stopper` over a held state that was built from a spawn without a usable id, three times: no id, the number 0, the number 2147483648. A recorder; no process is started | `request_stop()` | `Ok(NotSent)`; `rec` is empty | Q4, K3, X4 | U |
| 57 | `request_stop` for a `ProcessRef`, with a recorder and a scripted answer of the liveness look | The id 0 | `StopError::Process(ProcessRefError::Pid)`; `rec` is empty; the look was not asked | L3, L4, X4 | U |
| 58 | The same | The id 1; the own id; each also with a start that cannot be read | `StopError::Refused { pid }` in all four; `rec` is empty; the look was not asked | L3, L4, X4 | U |
| 59 | The same | The id 2147483647 with the start `"Not A Start"` | `StopError::Process(ProcessRefError::Start)`; `rec` is empty; the look was not asked | L3, L4 | U |
| 60 | The same; the id 2147483647 with the start `macos:1` | The look answers `Ok(false)`; then an error | `Ok(NotSent)`; then `StopError::Process(ProcessRefError::Liveness)`; `rec` is empty both times | L3, L4, X4 | U |
| 61 | The same; the id 2147483647 with the start `macos:1` | The look answers `Ok(true)`; the recorder answers `Sent`, then `NoSuchProcess`, then an error | `Ok(Sent)`, `Ok(NotSent)`, `StopError::Signal`. Each time `rec` gains exactly `Terminate→Process(2147483647)` | L3, L5 | U |
| 62 | `wrapper_is_alive`, which only reads | The id 0; the id 2147483647 with a start that cannot be read; the own process with its real start; the own id with the start `macos:1`; the id 2147483647 with the start `macos:1` | `ProcessRefError::Pid`; `ProcessRefError::Start`; `Ok(true)`; `Ok(false)`; `Ok(false)` | L1, L2 | U |

Every error of cases 56 to 62 is also checked for its `Display` text, as section 4.3 gives it, and for having a source where the variant has one.

### The listeners

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 68 | The private function behind `run_wrapper`, with a recorder, a `ManualClock` at T0 and an installation of listeners that answers the error `refused` for SIGTERM. The command of the step would write a file | Run. Then once more with an installation that answers `refused` for SIGCHLD only | Both times `Ok(())`, and the result is `not_started` with `ended_at == started_at == T0` and no `stop`. The error is `cannot listen for SIGTERM: refused` the first time and `cannot listen for SIGCHLD: refused` the second. The file does not exist; `rec` is empty. The first time the installation was not asked for SIGCHLD | R2, R4, E3, K7 | U |

Case 68 was in the module `real` in iteration 1, on a runtime without the I/O driver; Tokio panics there (design review 1, F3). It now needs no special runtime.

### Real processes, in the module `real`

These call the public functions, so the product holds the real sender. None of them makes it send: every command ends at once by itself, and no case sets a timeout or sends a stop request (X6). They have no watchdog (specification, 7.2).

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 63 | The six unit tests of 020 (its cases 61 to 66) | Run, unchanged in what they assert | Pass | C1, P2, E1, E3, 020 W1 to W6 | U |
| 64 | The stand-in script, extended to write `/bin/ps -o pgid= -p $$` | `Launcher::start`; `wait` | The group of the stand-in equals its process id | P1 | U |
| 65 | `run_wrapper` with a command that writes `same` when `/dev/fd/0`, `/dev/fd/1` and `/dev/fd/2` are each the same file as `/dev/null` (`-ef`) | Run | The file holds `same` | C2 | U |
| 66 | `run_wrapper` with `(yes; echo $? > yes.txt) \| head -n 1 > /dev/null` | Run | `yes.txt` holds `141` | C3 | U |
| 67 | Withdrawn in iteration 2. It stopped `exec sleep 30` with a timeout of `0s` inside a unit test, where no watchdog can end a wrapper that hangs. Acceptance case 15 is the same case under the watchdog | | | | |

### The types

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 69 | None | Compile-time checks with generic functions | `Launcher` is `Debug + Clone + Send + Sync`; `StartedStep` is `Debug + Send`; `Stopper` is `Debug + Clone + Send + Sync` | Section 4, Q6 | U |

Task 121 replaces case 65 when the outputs become pipes.

## Review

| # | What the reviewer checks | Checks | Kind |
| --- | --- | --- | --- |
| 70 | `pero_platform::send_signal` is named in exactly one function of the crate; every other path takes the sender as a value | K1 | R |
| 71 | No `Child::kill`, `start_kill`, `kill_on_drop(true)`, waiting `wait` on the shell, `libc`, `unsafe`, `cfg(target_os)`; the only programs started are `/bin/sh` and the `pero` executable. SIGCHLD is never set to be ignored, nothing waits for “any child”, and the `Child` value of the shell is not dropped before the shell is collected | K2, D2 | R |
| 72 | Every `Pid` that reaches a signal comes from the `Child` of a process the code started, or from a `ProcessRef` after L3. No arithmetic on an id, no id from a file or from output. A shell or a wrapper without a usable id is never signalled | K3, X1 | R |
| 73 | `try_wait` on the shell and `SignalTarget::Group` appear in one module, in the type that holds the shell; that type refuses to send for a collected shell, and the collection marks the shell as collected in the statement that calls `try_wait` | K4 | R |
| 74 | `Signal::Kill` appears only in the stop sequence. No `Group` target and no kill for a wrapper process | K5, L5 | R |
| 75 | The order in `run_wrapper`: input, the listener for SIGTERM, the listener for SIGCHLD, `started_at`, start of the shell | R2, R3 | R |
| 76 | The wrapper never reads its parent process id and has no code path that depends on the daemon. No log line holds the command or the environment | N1, N2, S13 | R |
| 77 | No test calls `send_signal` or runs a signalling command; every unit test that calls a public function which holds the real sender is in `real`, and none of those sets a timeout or sends a stop request; every case of X4 is outside `real` and uses a recorder; every test command ends within 30 s | X2, X4, X5, X6 | R |
| 78 | In the acceptance tests: `Launcher::new` and `StartedStep::wait` only in `tests/acceptance/src/wrapper.rs`; the public `request_stop` only with `StartedStep::process()` of a held step; waiting only with `wait_for` and `wait_wrapper`; no line of the frozen harness changed but the two of `lib.rs` | X3, X10, WH1, WH2, section 9 | R |
| 79 | The change touches only the files of section 9; `crates/pero` is unchanged; the dependencies are those of section 9 | Section 9 | R |
| 80 | `SignalOutcome` is not used for a decision in the stop sequence; R8: no listener other than SIGTERM and SIGCHLD | S11, R8 | R |
| 81 | `Stopper::request_stop` looks at the held state and sends under the one lock. `StartedStep::wait` polls the Tokio wait under that lock and ends the held state in the poll that is ready, before the lock is given back. The drop of a `StartedStep` ends the held state before the Tokio `Child` is dropped. No path panics on a poisoned lock | Q2, Q6 | R |
| 82 | `tokio::signal::unix::signal` is named in exactly one function; the code of R2 takes the installation as a value. The documentation of `run_wrapper` states the I/O driver as a condition | K7, R4, 4.5 | R |
| 83 | Every id that a unit test hands to a path that could send is 2147483647, 0, 1, the own id in the refusal cases of L3, or the id of a child that the test holds at that moment. No test calls a `request_stop` after `wait` or after a drop with a real id | X11 | R |

## Commands of the developer and the integration tester

Case 95 is run first.

| # | Command | Expected | Checks | Kind |
| --- | --- | --- | --- | --- |
| 95 | `cargo test -p pero-wrapper --lib -- --skip real::` | Green, before any other test command of this list is run for the first time, and again after every change to the code of sections 5.5, 5.7 and 5.8. In these tests the product never holds the system sender | X7 | C |
| 90 | `scripts/check.sh` | Green | All | C |
| 91 | `cargo test -p pero-acceptance --test skeleton` | The 43 tests of 020 pass | Section 9 | C |
| 92 | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Green: the code compiles and lints for Linux on the Mac | Section 7.4 | C |
| 93 | `cargo test -p pero-acceptance --test wrapper_run`, ten times in a row | Ten green runs. A case that fails once is recorded as flaky by the rule of CLAUDE.md. After a run in which a case failed on a watchdog, case 94 is done before the next run, and the runs stop when it finds a wrapper | U4 of the specification, X9 | C |
| 94 | After everything, and after waiting for the 30 seconds of X5: `pgrep -fl "pero wrapper"` and `pgrep -fl "pero daemon"` | Nothing that the session started. A process that is left is reported with its id and its command line and is not signalled | X9 | C |

No mutation run is asked for. If one is made, X7 binds it: on a tree with a mutant only case 95 is run, and never cases 90, 91 and 93, `cargo test --workspace` or `cargo test -p pero-wrapper` without the filter.

## Which case checks which statement

| Statement | Cases |
| --- | --- |
| P1 | 1, 2, 21, 22, 64 |
| P2 | 1, 2, 63 |
| P3 | 1 |
| C1 | 63 |
| C2 | 3, 4, 65 |
| C3 | 9, 15, 66 |
| T1 | 6, 48 |
| T2 | 8, 9, 32, 36 |
| T3 | 7, 9, 32, 41 |
| T4 | 15 |
| T5 | 6, 11, 48 |
| T6 | 32, 33 |
| R1 | 17, 53 |
| R2, R3 | 20, 68, 75 |
| R4 | 68, 82 |
| R5 | 17, 18, 19, 20, 37 |
| R6 | 38 |
| R7 | 40 |
| R8 | 80 |
| S1 | 30, 39 |
| S2 | 9, 11, 13, 14, 19, 32, 35 |
| S3 | 11, 33 |
| S4 | 11, 19, 33 |
| S5 | 12, 34 |
| S6 | 14, 32, 33 |
| S7, S8 | 42 |
| S9 | 43, 44 |
| S10 | 32, 33, 37, 43, 44 |
| S11 | 25, 45, 80 |
| S12 | 7, 16, 30 |
| S13 | 76 |
| E1 | 5, 6, 30, 31, 39 |
| E2 | 9, 10, 14, 17 |
| E3 | 63, 68 |
| E4, E5 | 5, every result |
| E6 | 46 |
| E7 | 9, 10, 11, 14, 31 |
| Q1, Q3 | 17, 53, 56 |
| Q2 | 23, 54, 55, 81 |
| Q4 | 23, 24 |
| Q5 | 23, 40 |
| Q6 | 54, 69, 81 |
| L1, L2 | 18, 62 |
| L3, L4, L5 | 18, 57 to 61, 74 |
| K1, K2 | 70, 71 |
| K3 | 24, 25, 72 |
| K4 | 25, 47, 73 |
| K5 | 74 |
| K6 | Every scripted case, 30 to 48 |
| K7 | 68, 82 |
| N1, N2 | 21, 22, 76 |
| X1 | 72 |
| X2, X4, X5, X6 | 77 |
| X3, X10 | 78 |
| X7 | 95 |
| X9 | 93, 94 |
| X11 | 83 |
| WH1, WH2 | 5, 20, 78, and every launcher case through “the wrapper ends with 0” |
| Section 4, the traits of the types | 69 |
| Section 4.3, the messages | 56, and the `Display` text of every error of cases 57 to 62 |
| Section 4.5, how the process ends | 5, 20, 82 |
| Section 4.6, the document | 49 to 52 |

X8 binds experiments and has no case: a session that runs one says in its notes what it signalled. WH3 and WH4 are reasons, checked with case 78.
