# 122-wrapper-grace-group: test cases

Design iteration 1. The statements are those of `spec.md`; “120 S7” and “121 H3” are statements of the two merged specifications of the crate.

**Read section 6 of `spec.md`, and section 6 of the 120 specification, before you run anything.** No test sends a signal itself, every scripted shell and every recorder is built over the id 2147483647, and on a tree with unfinished code only the two commands of XG6 may be run.

Kinds:

- **A**: acceptance test, written by the acceptance test author from this file and frozen before development. Target `tests/acceptance/tests/wrapper_grace_group/`.
- **U**: unit test, written by the developer in `crates/pero-wrapper/src/tests/`, outside the module `real`.
- **R**: checked by the code reviewer by reading.
- **C**: a command that the developer runs, in the order given, and that the code reviewer may repeat.
- **I**: run by the integration tester.

## Common to all cases

- T0 is `2026-12-25T03:00:00.000Z`, the `t0()` of the harness and of the unit test support. “T0 + n s” is that time plus n seconds.
- “The limits” are `timeout` `1m` and `grace` `10s`, as in the examples of the specifications.
- `T→G`, `K→G`, `K→P` are the three signals of the stop sequence for the shell P, as a recorder writes them (`TERMINATE_GROUP`, `KILL_GROUP`, `KILL_PROCESS` of the unit test support).
- `GROUP_POLL` is `pero_wrapper::GROUP_POLL`, one second.

## The commands of the acceptance cases

Each is the `command` of a step, run by `/bin/sh -c` in the folder `work` of its case, with `PATH` set to `pero_acceptance::STEP_PATH` and nothing else in its environment. Each ends by itself after at most 200 rounds of a tenth of a second, 23 seconds as measured, whatever the wrapper does (XG5), and so does the process it leaves when its shell dies. None contains `kill`.

**LINGER.** A shell, whose process id is in `shell.txt`, that dies of the termination signal, and a child, whose process id is in `child.txt`, that ignores it. The child answers `ping1.txt` with `pong1.txt` and `ping2.txt` with `pong2.txt`, and writes `survived.txt` only when nothing has killed it.

```
echo $$ > shell.txt; (trap '' TERM; sh -c 'echo $PPID' > child.txt; echo ready > ready.txt; i=0; while [ $i -lt 200 ]; do for n in 1 2; do if [ -f ping$n.txt ] && [ ! -f pong$n.txt ]; then echo pong > pong$n.txt; fi; done; sleep 0.1; i=$((i+1)); done; echo survived > survived.txt) & wait
```

**FINISH.** The same shell, and a child that notes the termination signal in `term.txt`, goes on until the test writes `go.txt`, then writes `saved.txt` and ends.

```
echo $$ > shell.txt; (trap 'echo term > term.txt' TERM; sh -c 'echo $PPID' > child.txt; echo ready > ready.txt; i=0; while [ ! -f go.txt ] && [ $i -lt 200 ]; do sleep 0.1; i=$((i+1)); done; echo saved > saved.txt) & wait
```

**LINGERLOG.** LINGER with output: the shell writes the line `before`, the child writes the line `alive` when the test writes `ping.txt`, and the line `survived` only when nothing has killed it.

```
echo before; echo $$ > shell.txt; (trap '' TERM; sh -c 'echo $PPID' > child.txt; echo ready > ready.txt; i=0; while [ $i -lt 200 ]; do if [ -f ping.txt ] && [ ! -f pong.txt ]; then echo alive; echo pong > pong.txt; fi; sleep 0.1; i=$((i+1)); done; echo survived) & wait
```

The three texts were run as they stand under `/bin/sh` and `/bin/dash` of macOS, to their own end and with a stop (`notes.md`).

## What the support of the new target gives

`tests/acceptance/tests/wrapper_grace_group/support.rs`, written anew; it includes nothing of another target.

- **A case**: a `Sandbox`, its launcher from `pero_acceptance::launcher`, and the folders `work` and `attempt` below the apps root, both created. The result file is `attempt/attempt-1.result.json`, the log file is `attempt/attempt-1.log`.
- **The step of COMMAND**: `StepStart::new(run_id, step_key, 1, COMMAND, <work>, <result file>)` with `.env({"PATH": STEP_PATH})`, where the run id is `RunId::new(t0(), 7)` and the step key is the step `s`. A case adds `.timeout(…)`, `.grace(…)` and `.log_file(<log file>)` where it names them.
- **Start**: `launcher.start(step).await`, which must be `Ok`.
- **Wait for `x.txt`**: `wait_for` until the file exists in `work`. **Write `x.txt`**: `std::fs::write` of an empty file in `work`.
- **The process of `x.txt`**: the number in the file, as a `Pid`, with its start read once by `pero_platform::process_start`, which must give one. **It has ended**: `wait_for` until `pero_platform::process_is_alive(pid, &start)` is `Ok(false)`. The id is only looked up (XG10).
- **Move the clock by n s**: `sandbox.clock().advance(…)`.
- **No result yet**: the result file does not exist at this moment.
- **The result**: `wait_for` until the result file exists, then `StepResult::from_json` of its bytes, which must give `format` `StepResult::FORMAT`, the run id, the step, the attempt 1 and `started_at == T0`.
- **The log**: read as 121 says (its section 8.3): the header of 11 bytes, then every piece that ends with a line feed as a `LogEntry::Line`; a line is written here as (time, stream, continued, text).
- **`checked`** (TR1 to TR3), for example `fn checked<T>(case: &Case, started: &pero_wrapper::StartedStep, checks: impl FnOnce() -> T) -> T`: runs the checks of a case inside `std::panic::catch_unwind`, with the closure wrapped in `std::panic::AssertUnwindSafe`. When they panic, it takes `started.process()`, converts the id with `Pid::new` and the start with `ProcessStart::from_str` as `wait_wrapper` does, and calls `wait_for`, inside a second `catch_unwind`, with a look that moves the clock by 3600 seconds and then answers whether `pero_platform::process_is_alive(pid, &start)` is `Ok(false)`; a step without a process, and an id or a start that does not convert, leave nothing to wait for. Then it calls `std::panic::resume_unwind` with the first panic. It sends no signal.
- **The wrapper ends with 0**: `pero_acceptance::wait_wrapper(started).await` gives a status with the code 0.

Every acceptance case below is `#[tokio::test(flavor = "local")]`, and its steps 2 to the last but one run inside `checked`.

## Acceptance cases

### 1 (A). The wrapper waits for a child that outlives the shell, and kills the group when the grace has passed

Statements: GW2, GW3, GW4, GW6, GW8, GW10 (list 1), GE1, GE2, GE3 (row 3), GD1.

Starting state: a new case.

1. Start the step of LINGER with the limits.
2. Wait for `ready.txt`. Take the process of `shell.txt` and the process of `child.txt`.
3. Move the clock by 60 s.
4. The process of `shell.txt` has ended.
5. Write `ping1.txt`. Wait for `pong1.txt`.
6. No result yet.
7. Move the clock by 10 s.
8. The result: `exit == Exit::Signaled { signal: 15 }`, `stop == Some(StopCause::Timeout)`, `ended_at == T0 + 70 s`.
9. The process of `child.txt` has ended. `survived.txt` does not exist.
10. The wrapper ends with 0.

What a wrong wrapper does: one that kills the group as soon as the shell has ended (the interim of 120) never writes `pong1.txt`, and the case fails at step 5 on the watchdog. One that waits for the child and never kills lets the child write `survived.txt`.

### 2 (A). When the child has finished its work, the stop ends one poll later, long before the end of the grace

Statements: GW2, GW3 (1), GW4, GW8, GE2, GE3 (row 1), GD4.

1. Start the step of FINISH with the limits.
2. Wait for `ready.txt`. Take the process of `shell.txt` and the process of `child.txt`.
3. Move the clock by 60 s.
4. The process of `shell.txt` has ended. Wait for `term.txt`.
5. No result yet.
6. Write `go.txt`. Wait for `saved.txt`. The process of `child.txt` has ended.
7. Move the clock by `GROUP_POLL`.
8. The result: `exit == Exit::Signaled { signal: 15 }`, `stop == Some(StopCause::Timeout)`, and `ended_at` is `T0 + 60 s` or `T0 + 61 s`.
9. The content of `saved.txt` is `saved\n`.
10. The wrapper ends with 0.

Why two values in step 8: the test cannot see the moment of the wrapper’s first look after the end of the shell. Nearly always that look comes before step 6, finds the child, and sets the poll to T0 + 61 s, which step 7 reaches. When the machine is so slow that the look comes only after the child has ended, it finds the group empty at T0 + 60 s. The exact arithmetic of the poll is pinned by unit cases 12 and 16. What this case pins is that no result exists while the child works (step 5), and that the stop ends without the clock ever reaching the end of the grace, T0 + 70 s.

### 3 (A). A second stop request during the wait for the group changes nothing

Statements: GR1, GR2, GW6, GE3 (row 3), GD11; 120 Q3, Q5.

1. Start the step of LINGER with `grace` `10s` and no timeout. Take `started.stopper()`.
2. Wait for `ready.txt`. Take the process of `shell.txt` and the process of `child.txt`.
3. `stopper.request_stop()` is `Ok(StopRequest::Sent)`.
4. The process of `shell.txt` has ended.
5. Write `ping1.txt`. Wait for `pong1.txt`. No result yet.
6. `stopper.request_stop()` is `Ok(StopRequest::Sent)`.
7. Write `ping2.txt`. Wait for `pong2.txt`. No result yet.
8. Move the clock by 10 s.
9. The result: `exit == Exit::Signaled { signal: 15 }`, `stop == Some(StopCause::Requested)`, `ended_at == T0 + 10 s`.
10. The process of `child.txt` has ended. `survived.txt` does not exist.
11. The wrapper ends with 0.

### 4 (A). What a member writes while the wrapper waits for it reaches the log

Statements: GC1, GC2, GW6, GE3 (row 3); 121 O3, H5.

1. Start the step of LINGERLOG with the limits and with the log file.
2. Wait for `ready.txt`. Take the process of `shell.txt`.
3. Wait until the log has 1 line. It is `(T0, Out, false, "before")`.
4. Move the clock by 60 s.
5. The process of `shell.txt` has ended.
6. Write `ping.txt`. Wait until the log has 2 lines. The second is `(T0 + 60 s, Out, false, "alive")`.
7. No result yet.
8. Move the clock by 10 s.
9. The result: `exit == Exit::Signaled { signal: 15 }`, `stop == Some(StopCause::Timeout)`, `ended_at == T0 + 70 s`.
10. The wrapper ends with 0. The clock is not moved again: the kill ended every process that held the pipes, so the capture ended with its pipes and not with its bound.
11. The log, read after the wrapper has ended, ends with a line feed and is exactly `[(T0, Out, false, "before"), (T0 + 60 s, Out, false, "alive")]`.

### 5 (A). The poll is one second

Statement: 4.1.

`pero_wrapper::GROUP_POLL == pero_contracts::Duration::from_secs(1)`. No process is started.

## Unit cases

All of them run the sequence over a scripted shell, a recorder and a `ManualClock` that starts at T0, as the cases 30 to 48 of 120 do, outside the module `real`. The scripted id is 2147483647. Unless a case says otherwise the step has the limits, and the test first sets the clock to T0 + 60 s, which begins the stop with `timeout`.

A script says what its shell does and what its group answers. The answers are given by the time of the clock (7.2 of `spec.md`): “a member until T” means *a member* at every look while the clock reads less than T and *no member* from T on; “always a member” and “always cannot tell” mean that answer at every look; a script that says nothing about its group answers *no member*. The scripted shell notes every look at its group together with what the recorder held at that moment.

“Sleeps, next T” means: after the runtime has turned, the sequence has not ended, `clock.pending_sleeps() == 1` and `clock.next_deadline() == Some(T)`. “Ends” means: after the runtime has turned, the sequence has ended; the values that follow are those of its result. No case awaits something that only a correct sequence brings about.

Two assertions belong to every case that runs a stop, and are made in one place of the test support:

- every look at the group was made while the recorder held exactly `[T→G]` (GK4: none after a kill, none before the termination signal);
- nothing was asked of the shell or of the group, and nothing was sent, after the collection (GW9; 120 S8).

| No. | Kind | Script | Steps and expected values | Statements |
| --- | --- | --- | --- | --- |
| 10 | U | The shell dies of `T→G`. | Clock T0 + 60 s: ends. Records `[T→G, K→G]`. The group was asked at least once. `exit` signaled 15, `stop` timeout, `ended_at` T0 + 60 s. `pending_sleeps() == 0`. This is case 32 of 120 with the new assertion. | GW2, GW3 (1), GW8, GW10 |
| 11 | U | No timeout, `grace` `1m`. The shell dies of `T→G`. | A stop request: ends. Records `[T→G, K→G]`. The group was asked at least once. `stop` requested, `ended_at` T0. This is case 37 of 120 with the new assertion. | GW3 (1), GW10 |
| 12 | U | The shell dies of `T→G`. A member until T0 + 62 s. | T0 + 60 s: sleeps, next T0 + 61 s; records `[T→G]`. T0 + 61 s: sleeps, next T0 + 62 s; records `[T→G]`. T0 + 62 s: ends; records `[T→G, K→G]`; `exit` signaled 15; `ended_at` T0 + 62 s. | GW4, GW3 (1), GE2 |
| 13 | U | The shell dies of `T→G`. Always a member. | T0 + 60 s: sleeps, next T0 + 61 s. Then for n = 61 to 69: clock T0 + n s: sleeps, next T0 + (n + 1) s; records `[T→G]`. T0 + 70 s: ends; records `[T→G, K→G]`, with no `K→P`; `exit` signaled 15; `stop` timeout; `ended_at` T0 + 70 s. | GW4, GW6, GD8, GW10 (list 1) |
| 14 | U | As 13. | T0 + 60 s: sleeps, next T0 + 61 s. The clock is set straight to T0 + 70 s: ends; records `[T→G, K→G]`; `ended_at` T0 + 70 s. | GW3 (2), GW6 |
| 15 | U | `grace` `0s`. The shell dies of `T→G`. Always a member. | T0 + 60 s: ends; records `[T→G, K→G]`; `pending_sleeps() == 0`; `ended_at` T0 + 60 s. | GW11, GW6 |
| 16 | U | The shell dies of `T→G`. Always a member. | The clock is set to `2026-12-25T03:01:00.500Z`: sleeps, next `2026-12-25T03:01:01.500Z`. The clock is set to `2026-12-25T03:01:10.200Z`: sleeps, next `2026-12-25T03:01:10.500Z`. The clock is set to that time: ends; records `[T→G, K→G]`; `ended_at` `2026-12-25T03:01:10.500Z`. | GW1, GW4 (the poll counts from the look; the smaller of the two) |
| 17 | U | The shell dies of `T→G`. The group: cannot tell with `ProcessGroupError::Unsettled { group: P, lists: 16 }` while the clock reads less than T0 + 61 s, then no member. | T0 + 60 s: sleeps, next T0 + 61 s; records `[T→G]`. T0 + 61 s: ends; records `[T→G, K→G]`; `ended_at` T0 + 61 s. | GW12, GD5 |
| 18 | U | The shell dies of `T→G`. The group: always cannot tell. Run once for each of the five variants of `ProcessGroupError`, built by hand over P. | T0 + 60 s: sleeps, next T0 + 61 s. T0 + 65 s: sleeps, next T0 + 66 s; records `[T→G]`. T0 + 70 s: ends; records `[T→G, K→G]`; `exit` signaled 15; `stop` timeout; `ended_at` T0 + 70 s. | GW12, GW6, GD5 |
| 19 | U | The scripts of cases 33, 34, 35, 40 and 41 of 120 (a shell that only `K→P` ends), each with a group that would always answer a member. | Every value of those five cases as 120 has it: the records, `next_deadline()` T0 + 70 s, T0 + 610 s, T0 + 10 s, the results. In each the group was asked zero times. | GD3, GW2 (b), GW7, GK4, GN3 |
| 20 | U | The shell ends only when the test says so. A member until T0 + 64 s. | T0 + 60 s: sleeps, next T0 + 70 s; records `[T→G]`; the group was asked zero times. The clock is set to T0 + 63 s and the shell ends with the code 0: sleeps, next T0 + 64 s; records `[T→G]`. T0 + 64 s: ends; records `[T→G, K→G]`; `exit` exited 0; `stop` timeout; `ended_at` T0 + 64 s. | GW4 (both rules for `wake`), GW5, GE3 (row 2) |
| 21 | U | The shell ends only when the test says so. Run twice: with no member, and always a member. | T0 + 60 s: sleeps, next T0 + 70 s. Then both before the sequence looks again: the clock is set to T0 + 70 s and the shell ends with the code 0. Ends; records `[T→G, K→G]`, with no `K→P`; `exit` exited 0; `ended_at` T0 + 70 s. With no member this is the test of 120 “a shell that has ended when the grace has passed is not killed”. | GW3 (order), GW6, GD8 |
| 22 | U | No timeout, `grace` `10s`. The shell dies of `T→G`. Always a member. | A stop request: sleeps, next T0 + 1 s; records `[T→G]`. The number of looks at the group is noted. A second stop request, and the runtime turns: sleeps, next T0 + 1 s; records `[T→G]`; the number of looks at the group is the same. T0 + 10 s: ends; records `[T→G, K→G]`; `stop` requested; `ended_at` T0 + 10 s. | GR1, GW5 |
| 23 | U | The shell dies of `T→G`. The look at the shell: always cannot tell. | T0 + 60 s: sleeps, next T0 + 61 s; records `[T→G]`. T0 + 70 s: ends; records `[T→G, K→G, K→P]`; `exit` signaled 15; `stop` timeout; `ended_at` T0 + 70 s. The group was asked zero times. Replaces case 43 of 120. | GW12, GW6, GW7, GW10 (list 3) |
| 24 | U | The shell dies of `K→P` only. The look at the shell: always cannot tell. | T0 + 60 s: sleeps, next T0 + 61 s. T0 + 70 s: ends; records `[T→G, K→G, K→P]`; `exit` signaled 9; `ended_at` T0 + 70 s. The group was asked zero times. Replaces case 44 of 120. | GW12, GW7, GW10 (list 3) |
| 25 | U | The shell dies of `T→G`. The look at the shell: cannot tell while the clock reads less than T0 + 61 s, then it tells. | T0 + 60 s: sleeps, next T0 + 61 s; records `[T→G]`; the group was asked zero times. T0 + 61 s: ends; records `[T→G, K→G]`; `ended_at` T0 + 61 s; the group was asked at least once. | GW12 (an error that passes) |
| 26 | U | The shell dies of `K→P` only. The look at the shell tells while the clock reads less than T0 + 70 s, and cannot tell from then on. | T0 + 60 s: sleeps, next T0 + 70 s. T0 + 70 s: ends; records `[T→G, K→G, K→P]`; `exit` signaled 9. | GW6 (cannot tell at the end of the grace), GW7 |
| 27 | U | The shell dies of `T→G`. A member until T0 + 61 s. The first collection after the shell has ended says “not ended”, as the system can (case 42 of 120 has it twice, because there the notification of the end is still waiting). | T0 + 60 s: sleeps, next T0 + 61 s. T0 + 61 s: the sequence has not ended; records `[T→G, K→G]`; `pending_sleeps() == 0`. A notification of an ended child: ends; records still `[T→G, K→G]`; `exit` signaled 15. | GW8 (once), GW9 |
| 28 | U | The shell ends only when the test says so. A member until T0 + 61 s. | T0 + 60 s: sleeps. From now on the collection fails; the shell ends with the code 0: sleeps, next T0 + 61 s; records `[T→G]`. T0 + 61 s: the sequence ends with `WrapperError::Wait`; records `[T→G, K→G]`; `pending_sleeps() == 0`. | GW8, GW9; 120 E6 |
| 29 | U | The recorder answers every signal with an error. The shell ends only when the test says so. Always a member. | T0 + 60 s: sleeps, next T0 + 70 s; records `[T→G]`. The clock is set to T0 + 63 s and the shell ends with the code 0: sleeps, next T0 + 64 s. T0 + 70 s: ends; records `[T→G, K→G]`; `exit` exited 0; `stop` timeout; `ended_at` T0 + 70 s. | GW14; 120 S11 |
| 30 | U | The recorder answers every signal with “no such process”. The shell ends only when the test says so. | T0 + 60 s: sleeps, next T0 + 70 s; records `[T→G]`. T0 + 70 s: the sequence has not ended; records `[T→G, K→G, K→P]`; `pending_sleeps() == 0`. The shell ends with the signal 9: ends; records `[T→G, K→G, K→P, K→G]`; `exit` signaled 9. | GW14, GW7, GW10 (list 2) |
| 31 | U | Case 25 of 120 as it is: a shell whose start gave no id, the id 0, or the id 2147483648. The scripted shell answers the look at the shell as the type of the product does for such a shell: with its refusal “no usable id”, not with an error of the system. | Its values as 120 has them: the recorder stays empty, the sequence waits beyond T0 + 70 s and ends when the shell ends. In addition, at T0 + 60 s: sleeps, next T0 + 70 s; and the group was asked zero times. | GW13; 120 K3 |
| 32 | U | The scripts of cases 30, 31 and 39 of 120 (a shell that ended by itself), each with a group that would always answer a member. | Their values as 120 has them: the recorder stays empty, `stop` is absent. The group was asked zero times, and so was the look at the shell that does not collect. | GR4, GD10; 120 S1, S12 |
| 33 | U | No process: the type that holds the shell, or the part of it that decides, built over a given id with a recorder as its sender. | Over P, not collected: the look at the group is allowed, for the `Pid` P. Over P, marked collected: it is refused. Built over no id, over 0 and over 2147483648: it is refused. In no case is anything recorded. | GK2, GD9 |
| 34 | U | A scripted stop next to a capture with pipes in memory, as the capture tests of 121 run them. The shell dies of `T→G`. A member until T0 + 61 s. The writing end of the standard output stays open. | T0 + 60 s: the sequence sleeps on T0 + 61 s. The test writes `alive\n` into the pipe, and the runtime turns: the sink holds the line `(T0 + 60 s, Out, false, "alive")`, and the sequence has not ended. T0 + 61 s: the records are `[T→G, K→G]`, the capture has not ended, and `next_deadline()` is T0 + 62 s, which is `ended_at + LOG_DRAIN`. T0 + 62 s: the capture ends; the result has `ended_at` T0 + 61 s. | GC1, GC2; 121 O3, H3 |
| 35 | U | As 34, always a member, and a scripted source of the standard output that gives nothing until the test says so, is then readable at every read for 50 reads of one line each, and then waits again. | T0 + 60 s, after the runtime has turned: the sequence sleeps on T0 + 61 s; the number of looks at the group and the number of looks at the shell are noted. The test lets the source go, and the runtime turns until the sink holds the 50 lines: both numbers are the same as before, the records are `[T→G]`, and the sequence still sleeps on T0 + 61 s. The wait for the 50 lines is bounded by a number of turns, and the test fails at the bound. | GC3, GW5 |

Cases 30 to 48 and 25 of 120 that this table does not name stay as they are and keep passing (9.4 of `spec.md`). The “Interim” notes of cases 32, 37, 42, 43 and 45 go (GK6).

## Review cases

| No. | Kind | What the reviewer checks | Statements |
| --- | --- | --- | --- |
| 40 | R | `grep -rn process_group_has_members crates/pero-wrapper/src` outside `src/tests` finds exactly one function that names it, in the module of the type that holds the shell, and that function passes the `Pid` of 120 K3 and no other value. No other crate of the workspace but `pero-platform` names it. | GK1, GN1 |
| 41 | R | That function refuses, without calling the system, for a collected shell and for a shell without a usable id. | GK2, GD9 |
| 42 | R | In the stop sequence the group is asked only when the same look found the shell ended, and no path asks it after a `Signal::Kill` was sent, after the collection, or outside the stop sequence. | GW2, GW7, GW9, GK4, GR4 |
| 43 | R | Between the look that decided the last kill, the last kill, and the first `try_wait` there is no other look, no wait and no read of the clock. The last kill is sent once on each path. | GW8 |
| 44 | R | Before the kill of GW6 no path calls `try_wait` for a shell that has a usable id. | GD5, GW12 |
| 45 | R | The only waits of the sequence are `clock.sleep_until` and the notification of an ended child; no `std::thread`, no `spawn_blocking`, no `spawn_local`, no `tokio::spawn`, no `tokio::time` outside the tests of the crate. | GW15, GK5 |
| 46 | R | `git diff main -- crates/pero-wrapper/src/capture.rs` is empty, and so is the diff of `launcher.rs`, `adopted.rs`, `signals.rs`, `document.rs`, `encoder.rs`, `mask.rs` and `logfile.rs`. | GC4, 9.3 |
| 47 | R | `grep -rni interim crates/pero-wrapper` finds nothing that speaks of 122; the head comment of the module of the stop sequence describes the wait for the group; `lib.rs` has the sentence of GK7 and exports `GROUP_POLL` with the value and the type of 4.1. | GK6, GK7, 4.1 |
| 48 | R | The three log lines of GE4 exist, each is written at most once in one stop, each names the step key, and none can hold the command or a value of the environment. | GE4; 120 S13 |
| 49 | R | The crate still holds no `unsafe`, no `cfg(target_os)`, no `Child::kill`, no `start_kill`, no `kill_on_drop(true)`, no waiting `Child::wait` on the shell; `Signal::Kill` appears only in the stop sequence; `SignalTarget::Group` is built in one place. `crates/pero-wrapper/Cargo.toml` and `Cargo.lock` are unchanged. | 120 K1 to K5; section 10 |
| 50 | R | Every scripted shell, recorder and gate of the new unit tests is built over 2147483647; no new test is in `real`; no test calls `send_signal` or `process_group_has_members`. | XG2, XG3, XG4 |
| 51 | R | The frozen files are unchanged: `git diff --exit-code main -- tests/acceptance/src tests/acceptance/Cargo.toml tests/acceptance/tests/wrapper_run tests/acceptance/tests/wrapper_logs tests/acceptance/tests/wrapper_logs_pure` gives no output. | GD14, 7.5 |
| 52 | R | In the new target every case that starts a wrapper runs its checks inside `checked`; `checked` moves the clock and reads the state of one process and does nothing else; no file of the target names `send_signal`, `request_stop(` of the crate root, `kill`, `Launcher::new` or `StartedStep::wait`. | TR1 to TR4, XG2, XG10 |

## Commands, in this order

| No. | Kind | Command | Expected |
| --- | --- | --- | --- |
| 60 | C | `cargo test -p pero-wrapper --lib -- --skip real::` | Green. It is the first test command on a tree with changed code, and it is run again after every change to the stop sequence or to the type that holds the shell (XG6). |
| 61 | C | `cargo test -p pero-acceptance --test wrapper_grace_group case_1 -- --test-threads 1`, output to a file | Green: case 1 is the first run of a real wrapper with the new sequence (GU2). Then the looks of XG8. |
| 62 | C | `cargo test -p pero-acceptance --test wrapper_grace_group`, output to a file | 5 tests pass. Then the looks of XG8. |
| 63 | C | `cargo test -p pero-acceptance --test wrapper_run` and `--test wrapper_logs`, output to files | 22 and 25 tests pass, unchanged (7.5). |
| 64 | C | `scripts/check.sh`, output to a file | Green. |
| 65 | C | The lint for the other system, as 017 W4 and case 42 of 017 give the command | Green: the crate holds no code that only one system compiles. |

## Integration cases

| No. | Kind | What the integration tester does | Expected |
| --- | --- | --- | --- |
| 70 | I | Case 51 of this file, first. | No output. |
| 71 | I | `scripts/check.sh`, output to a file. | Green. |
| 72 | I | The target `wrapper_grace_group` ten times in a row, each run with its output in a file of its own, and the looks of XG8 after each run. | 5 tests pass in each run. No leftover. A run that fails is not repeated before the looks are made and the cause is written down. |
| 73 | I | The targets `wrapper_run` and `wrapper_logs` ten times each, in the same way. | 22 and 25 tests pass in each run, as before this task. No leftover. |
| 74 | I | The skeleton target of 020 (`--test skeleton`). | Its 43 tests pass: the engine stub starts steps that end by themselves, and the normal path is unchanged. |
| 75 | I | After the last run and 30 seconds: the looks of XG8. | Nothing that the session started is left. |
| 76 | I | Timing by eye, not asserted: the run time of `wrapper_run` and `wrapper_logs` against main. | No run is slower by the length of a grace or of a watchdog: a frozen case that now waits for a poll that never comes would show here as a failure on its watchdog after 60 seconds, not as a slow pass. |

No case of this task runs on one system only (7.4 of `spec.md`).

## Statements and the cases that check them

| Statement | Cases |
| --- | --- |
| GW1 | 16; 120 cases 32, 35 |
| GW2 | 1, 10, 19, 20, 42 |
| GW3 | 1, 2, 10, 12, 14, 21 |
| GW4 | 2, 12, 13, 16, 20 |
| GW5 | 20, 22, 35 |
| GW6 | 1, 3, 13, 14, 15, 21, 26 |
| GW7 | 19, 23, 24, 26, 30 |
| GW8 | 10, 27, 28, 43 |
| GW9 | 27, 28, the two assertions of every unit case |
| GW10 | 10, 13, 23, 24, 30 |
| GW11 | 15; 120 case 34 |
| GW12 | 17, 18, 23, 24, 25, 44 |
| GW13 | 31 |
| GW14 | 29, 30 |
| GW15 | 45 |
| GE1, GE3 | 1, 2, 3, 4, 13, 20 |
| GE2 | 1, 2, 3, 12, 16 |
| GE4 | 48 |
| GE5 | 20, 21 (a shell that ends by itself after the stop has begun) |
| GR1, GR2 | 3, 22 |
| GR3 | 120 case 41, within 19 |
| GR4 | 32; frozen case 16 of 120 |
| GC1, GC2 | 4, 34 |
| GC3 | 35 |
| GC4 | 46 |
| GN1 to GN4 | 40, 19, 32, 13 |
| GK1 to GK7 | 40, 41, 33, 42, 45, 47 |
| XG1 to XG11 | 50, 52, 60, 72, 75 |
| TR1 to TR4 | 52 |
| 7.5 | 51, 63, 73 |
