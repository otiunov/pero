# 201-engine-retries-check: test cases

Design iteration 2. The statements are those of `spec.md`: section 5 (RT, DL, WT, HL, NC, FR, GT, LG, DS), section 4 and section 9 (TH). A statement of `tasks/200-engine-core/spec.md` is cited as “200 E6”.

The cases of the result check left this file with it. `for-205.md` has them, under the numbers that design iteration 1 gave them. The cases 1 to 24 kept their numbers; `notes.md`, “Design, iteration 2”, has the map of the others.

## Kinds

| Kind | Who writes or runs it | Where | Cases |
| --- | --- | --- | --- |
| **acceptance, in-process** | The acceptance test author, from the specification alone; frozen | `tests/acceptance/tests/engine_retries/` | 1 to 25 |
| **acceptance, real wrapper** | The same | `tests/acceptance/tests/engine_retries_real/` | 26, 27 |
| **unit** | The developer | `crates/pero-engine/src/` | 28 to 33 |
| **reading** | The code reviewer, by reading the code | | 34 to 38 |
| **command** | The integration tester, by running a command | | 39 to 46 |

The cases 1 to 24 drive the engine with the stand-ins of 200. Case 25 calls `retry_delay` directly and needs no engine.

Every case compares something that a wrong engine gets wrong. Where that is not plain, the case says so under *Catches*. No case passes by counting cases, and no case depends on a permission that root ignores (TH8).

A test never matches an error enum of the engine exhaustively: it uses `matches!` or `let … else` (200, 4.6).

## The fixture of `engine_retries`

Every case from 1 to 24 starts from the fixture of `engine_core` (`tasks/200-engine-core/test-cases.md`, “The fixture of `engine_core`”): `ROOT`, the configuration, the recording store around a `FileStore`, the `ManualClock` at T0 = `2026-12-25T03:00:00.000Z`, the engine with the stand-ins, the start whose run id is `RID`, the list of events with its names, the two modes of the recording gate, `ENV(x)`, `RUN`, `STEP(x)`. The gate is `Unlimited` unless the case names the recording gate. In addition:

- `ATT(x, n)` is `attempt_files` of the attempt n of the step `x`, and `OUT(x)` is `STEP(x).output_dir`.
- “Attempt n of `x` ends with E at T0 + s s” means: the test writes the result `{ format, run_id: RID, step: x, attempt: n, started_at, ended_at: T0 + s s, exit: E }` to `ATT(x, n).result_file`, as the wrapper would, with one rename; sets the clock to T0 + s s; and ends the wait of `x` (TH4). A `stop` or a `log_stop` is in the result only when the case names it. “Ends with code c” is `exited` with that code. TH3 and TH4 say how this is built from the public items of the frozen support file of 200.
- “The wait of attempt n of `x` ends with no result at T0 + s s” means: the clock is set, and the wait is ended without a file at `ATT(x, n).result_file`.
- “The clock is moved to T0 + s s” is `ManualClock::set`. Before a test moves the clock it has awaited what the case names before the move: an event, or a pending sleep of the clock through `wait_for_pending`.
- “Nothing follows” means: the test gives the runtime 32 turns and compares the list of events (TH6).
- The stand-in launcher gives every attempt that it starts the process `{"pid":2147483647,"start":"stand-in"}`, written `{…}` in an attempt below. `{…}` in the place of an invocation is the invocation of the step in the fixture.
- A document is compared as the value of its type. A JSON text below is that value in compact form; a member that the text does not show is absent.
- Every secret value is made up and holds `not-real` (TH7).

## The workflows

Every workflow text is `HEAD` of 200 followed by the text of the table, with a line feed at the end of every line. `HEAD` is:

```yaml
format: 1
name: w
defaults: {timeout: 1m}
```

`CHAIN` is the text of that name in the test cases of 200.

| Name | Text after `HEAD` |
| --- | --- |
| RETRY2 | `steps:`<br>`  - {id: a, run: echo a, retries: {attempts: 2}}`<br>`  - {id: b, run: echo b, needs: [a]}` |
| RETRY3 | `steps:`<br>`  - {id: a, run: echo a, retries: {attempts: 3, delay: 30s, backoff: 2}}`<br>`  - {id: b, run: echo b, needs: [a]}` |
| WAIT2 | `steps:`<br>`  - {id: a, run: echo a, retries: {attempts: 2, delay: 30s}}`<br>`  - {id: b, run: echo b, needs: [a]}` |
| SIDE | `steps:`<br>`  - {id: a, run: echo a, retries: {attempts: 2, delay: 30s}}`<br>`  - {id: b, run: echo b}` |
| THREE | `steps:`<br>`  - {id: a, run: echo a, retries: {attempts: 2, delay: 30s}}`<br>`  - {id: b, run: echo b}`<br>`  - {id: c, run: echo c}` |
| BOTH | `steps:`<br>`  - {id: a, run: echo a, retries: {attempts: 2, delay: 30s}}`<br>`  - {id: b, run: echo b, retries: {attempts: 2, delay: 30s}}` |
| WDR | `steps:`<br>`  - {id: a, run: echo a, workdir: jobs, retries: {attempts: 2, delay: 30s}}` |
| SECR | `steps:`<br>`  - {id: a, run: echo a, secrets: [TOKEN], retries: {attempts: 2, delay: 30s}}` |
| POOLR | `steps:`<br>`  - {id: a, run: echo a, pool: db, retries: {attempts: 2, delay: 30s}}` |
| FAR | `steps:`<br>`  - {id: a, run: echo a, retries: {attempts: 2, delay: 213503982334601d}}` |

So a step with `retries: {attempts: 2}` has no delay, and a step without `backoff` has the multiplier 1. The delay of FAR is 18 446 744 073 709 526 400 s, the largest that the format reads in days.

No workflow of an acceptance case has a `check`, a hook (`on_success`, `on_failure`, `always`), `notify` or `safe_to_restart` (TH11): 205, 202 and 203 change what such a workflow does, and these cases are frozen.

## Acceptance cases, `engine_retries`: retries

**1. A failed attempt is retried after its delay.** *Start:* RETRY3. *Action:* `start_run`. Attempt 1 of `a` ends with code 1 at T0 + 5 s. When the clock holds one pending sleep, the test reads `next_deadline()`, moves the clock to T0 + 34 s, and sees that nothing follows. It moves the clock to T0 + 35 s; when `a` is launched again, attempt 2 ends with code 1 at T0 + 40 s. When the clock holds one pending sleep, the test reads `next_deadline()` and moves the clock to T0 + 100 s; attempt 3 ends with code 0 at T0 + 103 s; `b` is launched and ends with code 0 at T0 + 104 s; `end()`. *Expect:* `Ok(RunStatus::Success)`. The events are exactly `create`, `run running`, `a running`, `start a`, `a running`, `a waiting_for_retry`, `a running`, `start a`, `a running`, `a waiting_for_retry`, `a running`, `start a`, `a running`, `a success`, `b running`, `start b`, `b running`, `b success`, `run success`. The two deadlines that the test read are T0 + 35 s and T0 + 100 s; at T0 + 34 s the clock still held one pending sleep; at the end it holds none. The documents:

| Write | Document |
| --- | --- |
| the first `a waiting_for_retry` | `{"format":1,"run_id":"2026-12-25T03-00-00Z_0007","step":"a","status":"waiting_for_retry","retry_at":"2026-12-25T03:00:35.000Z","invocation":{…},"attempts":[A1]}`, where A1 is `{"number":1,"started_at":"2026-12-25T03:00:00.000Z","ended_at":"2026-12-25T03:00:05.000Z","exit_code":1,"reason":"exit_code","process":{…}}` |
| the third `a running` | `{…,"status":"running","invocation":{…},"attempts":[A1,{"number":2,"started_at":"2026-12-25T03:00:35.000Z"}]}`, with no `retry_at` |
| the second `a waiting_for_retry` | `{…,"status":"waiting_for_retry","retry_at":"2026-12-25T03:01:40.000Z","invocation":{…},"attempts":[A1,A2]}`, where A2 is `{"number":2,"started_at":"2026-12-25T03:00:35.000Z","ended_at":"2026-12-25T03:00:40.000Z","exit_code":1,"reason":"exit_code","process":{…}}` |
| `a success` | `{…,"status":"success","invocation":{…},"attempts":[A1,A2,{"number":3,"started_at":"2026-12-25T03:01:40.000Z","ended_at":"2026-12-25T03:01:43.000Z","exit_code":0,"process":{…}}]}`, with no `retry_at` |

The launcher was called three times for `a`, with `attempt` 1, 2 and 3, and with `result_file` and `log_file` of `ATT(a, 1)`, `ATT(a, 2)` and `ATT(a, 3)`. Everything else is the same in the three: `command` `echo a`, `workdir` `<ROOT>/apps`, `env` equal to `ENV(a)`, `timeout` `Some` of 60 s, `grace` 60 s, an empty `mask`. At the second call the store held the third `a running`, and `OUT(a)` was a folder. *Checks:* RT1, RT3, RT4, RT6, RT8, DL1, DL3, WT1, WT3, WT4, WT5.

**2. The last failure is final.** *Start:* RETRY3. *Action:* as case 1, but the three attempts end with the codes 1, 2 and 3, at T0 + 5 s, T0 + 40 s and T0 + 105 s; `end()`. *Expect:* `Ok(Failed)`. After the third launch the events are `a failed`, `b not_run`, `run failed`, and the list holds exactly one event `b not_run` and no write of `b` before it. The document of `a failed` has no `retry_at` and three attempts with the `exit_code` 1, 2 and 3, each with the reason `exit_code`; the first two are equal to what the two writes `a waiting_for_retry` held. `b` is `not_run` with `{"kind":"step_failed","step":"a"}`. The run state has `ended_at` T0 + 105 s. After `a failed` the clock holds no pending sleep. *Checks:* RT3, RT4, RT6, RT7, WT9, 200 N1.

**3. A step without retries fails at once.** *Start:* CHAIN. *Action:* `start_run`; `a` ends with code 1 at T0 + 5 s; `end()`. The test reads `pending_sleeps()` after the launch, after `a failed` and after `end()`. *Expect:* `Ok(Failed)`. The events after the launch are `a failed`, `b not_run`, `c not_run`, `run failed`. No event is named `a waiting_for_retry`; the document of `a failed` has no `retry_at`; the three readings are 0. *Catches:* an engine that makes every failed step wait, or that holds a sleep for a run without retries. *Checks:* RT3, RT4, WT9, 5.11.

**4. A delay of zero.** *Start:* RETRY2. *Action:* `start_run`; attempt 1 of `a` ends with code 1 at T0 + 5 s. The test never moves the clock by itself. When `a` is launched again, attempt 2 ends with code 0 at T0 + 6 s; `b` ends with code 0 at T0 + 7 s; `end()`. *Expect:* `Ok(Success)`. After the first launch the events are `a waiting_for_retry`, `a running`, `start a`, `a running`, `a success`, and then those of `b` and `run success`. The document of `a waiting_for_retry` has `retry_at` `2026-12-25T03:00:05.000Z`, equal to the `ended_at` of attempt 1. Attempt 2 has `started_at` `2026-12-25T03:00:05.000Z`. *Checks:* WT8, DL2, RT4.

**5. A run is not finished while a step waits.** *Start:* SIDE. *Action:* `start_run`; the test starts `end()` as a task of its own. Both steps are launched. Attempt 1 of `a` ends with code 1 at T0 + 5 s; `b` ends with code 0 at T0 + 6 s. The test sees that nothing follows `b success`, and reads the store. It moves the clock to T0 + 35 s; attempt 2 of `a` ends with code 0 at T0 + 40 s; the task of `end()` is awaited. *Expect:* at the read the run is `running`, `a` is `waiting_for_retry`, `b` is `success`, `active_runs()` holds the run, and the task of `end()` has not finished. The writes of the run state are `run running` and `run success` and no other; `run success` is the last event and has `ended_at` T0 + 40 s. `Ok(Success)`. *Checks:* WT2, WT7, RT7.

**6. The reasons that are retried.** *Start:* WAIT2. *Action, for every row:* `start_run`; attempt 1 of `a` ends at T0 + 5 s with the result of the row; the clock is moved to T0 + 35 s; attempt 2 ends with code 0 at T0 + 40 s; `b` ends with code 0 at T0 + 41 s; `end()`. *Expect, for every row:* the event after the first launch is `a waiting_for_retry`, with `retry_at` `2026-12-25T03:00:35.000Z` and an attempt 1 that has `ended_at` T0 + 5 s and the members of the row; the list never holds `b not_run`; `Ok(Success)`; in the last state of `a`, attempt 1 is as it was written first.

| Result of attempt 1 | `exit_code` | `signal` | `reason` | `detail` |
| --- | --- | --- | --- | --- |
| `exited`, code 3 | 3 | absent | `exit_code` | absent |
| `signaled`, signal 9 | absent | 9 | `signal` | absent |
| `exited`, code 0, `stop: timeout` | 0 | absent | `timeout` | absent |
| `signaled`, signal 15, `stop: timeout` | absent | 15 | `timeout` | absent |
| `not_started`, error `no such shell` | absent | absent | `start_failed` | `no such shell` |

The fifth retried reason, `check_failed`, has no row: no run of this task produces it (NC2). The cases 28 and 38 hold it. *Checks:* RT2, RT4, RT6, DL4, 5.7.

**7. A stopped attempt is not retried.** *Start:* WAIT2. *Action, for each of the two results:* attempt 1 of `a` ends at T0 + 5 s with `exited`, code 0, `stop: requested`; and with `signaled`, signal 15, `stop: requested`; `end()`. *Expect:* `Ok(Failed)`. The events after the launch are `a failed`, `b not_run`, `run failed`. The attempt has the reason `stopped`; the state has no `retry_at`; one launch; the clock holds no pending sleep after `a failed`. *Checks:* RT2, RT9.

**8. A lost attempt is not retried.** *Start:* WAIT2. *Action:* the wait of attempt 1 of `a` ends with no result at T0 + 5 s; `end()`. *Expect:* `Ok(NeedsAttention)`. The events after the launch are `a lost`, `run needs_attention`, and nothing more. The state of `a` has the status `lost`, no `retry_at`, and one attempt with the reason `lost` and the `detail` `DETAIL_NO_RESULT`. `b` is `waiting`; one launch; the clock holds no pending sleep. *Checks:* RT2, RT9, 200 L1.

**9. A later attempt that is lost.** *Start:* WAIT2. *Action:* attempt 1 of `a` ends with code 1 at T0 + 5 s; the clock is moved to T0 + 35 s; when `a` is launched again, the wait of attempt 2 ends with no result at T0 + 40 s; `end()`. *Expect:* `Ok(NeedsAttention)`. The last events are `a lost`, `run needs_attention`. The state of `a` has two attempts: the first as it was written with `a waiting_for_retry`, and `{"number":2,"started_at":"2026-12-25T03:00:35.000Z","ended_at":"2026-12-25T03:00:40.000Z","reason":"lost","detail":"the process is gone and left no result","process":{…}}`. Two launches. *Catches:* an engine that reads the result of attempt 1 for attempt 2: that file is there and says `exited`, code 1. *Checks:* RT9, WT4, WT5, 200 E2.

**10. A launcher that refuses every start.** *Start:* RETRY3; the launcher refuses `a` as in case 43 of 200. *Action:* `start_run`; after each `a waiting_for_retry` the clock is moved to its `retry_at`; `end()`. *Expect:* `Ok(Failed)`. The events are exactly `create`, `run running`, `a running`, `start a`, `a waiting_for_retry`, `a running`, `start a`, `a waiting_for_retry`, `a running`, `start a`, `a failed`, `b not_run`, `run failed`. The two `retry_at` are `2026-12-25T03:00:30.000Z` and `2026-12-25T03:01:30.000Z`. The state `a failed` has the invocation and three attempts, which started at T0, T0 + 30 s and T0 + 90 s; each is `{"number":n,"started_at":t,"ended_at":t,"reason":"start_failed","detail":"cannot start the wrapper: cannot start the wrapper /nonexistent/pero: no such program"}`. The launcher was called with `attempt` 1, 2 and 3. *Checks:* RT1, RT2, RT4, DL3, WT4, 200 A6.

**11. A working directory that appears between two attempts.** *Start:* WDR; the folder `ROOT/apps/jobs` does not exist. *Action:* `start_run`; when `a waiting_for_retry` is written, the test creates the folder and moves the clock to T0 + 30 s; attempt 2 ends with code 0 at T0 + 33 s; `end()`. *Expect:* `Ok(Success)`. The events are exactly `create`, `run running`, `a waiting_for_retry`, `a running`, `start a`, `a running`, `a success`, `run success`. The first state of `a` is `{"format":1,"run_id":"…","step":"a","status":"waiting_for_retry","retry_at":"2026-12-25T03:00:30.000Z","attempts":[{"number":1,"started_at":"2026-12-25T03:00:00.000Z","ended_at":"2026-12-25T03:00:00.000Z","reason":"start_failed","detail":"<D>"}]}`, with no `invocation`; D is `error_line(&StepStartError::Workdir(e))`, where `e` is the error that `resolve_workdir(Some("jobs"), apps_roots, None)` gives the test before the folder exists. The one launch has `attempt` 2, the files of `ATT(a, 2)` and the working directory `<ROOT>/apps/jobs`, which is also `invocation.workdir` of the states after it. The last state has both attempts, the first unchanged. *Checks:* RT1, RT2, WT5, 200 W1, 200 W5.

**12. Start failures use up the attempts.** *Start:* WDR; the folder never exists. *Action:* `start_run`; after `a waiting_for_retry` the clock is moved to T0 + 30 s; `end()`. *Expect:* `Ok(Failed)`. The events are exactly `create`, `run running`, `a waiting_for_retry`, `a failed`, `run failed`: no `a running` and no `start`. The state `a failed` has no `invocation`, no `retry_at`, and two attempts with the reason `start_failed`, which started and ended at T0 and at T0 + 30 s. *Checks:* RT3, RT4, WT4.

**13. The secrets are fetched at every attempt.** *Start:* SECR; the provider has `TOKEN` = `one-201-not-real`. *Action:* `start_run`; attempt 1 of `a` ends with code 1 at T0 + 5 s; the test gives the provider `TOKEN` = `two-201-not-real` and moves the clock to T0 + 35 s; attempt 2 ends with code 0 at T0 + 40 s; `end()`. *Expect:* `Ok(Success)`. The events are exactly `create`, `run running`, `fetch`, `a running`, `start a`, `a running`, `a waiting_for_retry`, `fetch`, `a running`, `start a`, `a running`, `a success`, `run success`. The first launch has `TOKEN` = `one-201-not-real` in `env` and that one value in `mask`; the second has `two-201-not-real` in both, and `one-201-not-real` in neither. No file below `ROOT/data` and no document of a write holds `201-not-real`. *Checks:* WT5, 200 S2, 200 S5.

**14. The settings of a step come from `defaults` too.** *Start:* nothing is accepted by the fixture; the test accepts this whole text as version 1 of `w`, through the `FileStore` of the fixture and with the other values that the fixture uses:

```yaml
format: 1
name: w
defaults: {timeout: 1m, retries: {attempts: 2, delay: 10s}}
steps:
  - {id: a, run: echo a}
  - {id: b, run: echo b, retries: {attempts: 1}}
```

*Action:* `start_run`; both steps are launched; attempt 1 of `a` ends with code 1 at T0 + 5 s; `b` ends with code 1 at T0 + 6 s; the clock is moved to T0 + 15 s; attempt 2 of `a` ends with code 1 at T0 + 20 s; `end()`. *Expect:* `Ok(Failed)`. After the launches the events are `a waiting_for_retry`, `b failed`, `a running`, `start a`, `a running`, `a failed`, `run failed`. The `retry_at` of `a` is `2026-12-25T03:00:15.000Z`. `b` has one attempt and never waits. *Checks:* RT3, DL3.

**15. Retries that are due together start in the order of the file.** *Start:* BOTH. *Action:* `start_run`; both steps are launched; attempt 1 of `b` ends with code 1 at T0 + 5 s, then attempt 1 of `a` ends with code 1 at T0 + 5 s. When the clock holds two pending sleeps, it is moved to T0 + 35 s in one move. Both second attempts end with code 0 at T0 + 40 s; `end()`. *Expect:* after the two `waiting_for_retry` writes, of which that of `b` is the first, the events are `a running`, `start a`, `a running`, `b running`, `start b`, `b running`. `Ok(Success)`. The same start with the recording gate, by hand: after the move the list gets a second `ask a` and a second `ask b`, in this order. *Checks:* WT3, WT6, 200 O5.

**16. A delay that does not fit.** *Start:* FAR. *Action:* `start_run`; attempt 1 of `a` ends with code 1 at T0 + 5 s. When the clock holds one pending sleep, the test reads `next_deadline()` and the store; it moves the clock to T0 + 1 000 000 000 s and sees that nothing follows. The run is left as it is: the test does not await its end. *Expect:* the `retry_at` of the state and the deadline are both `9998-12-31T23:59:59.999Z`, which is `Timestamp::MAX`; the run is `running`; after the move the clock still holds one pending sleep, and there is one `start a`. *Checks:* DL1, DL3.

**17. The output folder is kept, and a step does not learn the number of its attempt.** *Start:* WAIT2. *Action:* `start_run`; after the first launch the test writes the file `OUT(a)/kept.txt` with the text `one`; attempt 1 ends with code 1 at T0 + 5 s; the clock is moved to T0 + 35 s; after the second launch the test reads the file. *Expect:* at the second call of the launcher `OUT(a)` was a folder; the file still holds `one`; the `env` of the second launch is equal to `ENV(a)`, name for name, as the `env` of the first is. *Checks:* WT5.

### The gate

**18. The gate is asked once per attempt.** *Start:* POOLR; the recording gate, by hand. *Action:* `start_run`; the test grants the run and, at `ask a`, the step. Attempt 1 of `a` ends with code 1 at T0 + 5 s. After `drop a` the test sees that nothing follows. It moves the clock to T0 + 35 s and awaits the second `ask a`; it sees that nothing follows, and reads the store. It moves the clock to T0 + 50 s and grants `a`; attempt 2 ends with code 0 at T0 + 55 s; `end()`. *Expect:* `Ok(Success)`. The events are exactly `create`, `ask run`, `grant`, `run running`, `ask a`, `grant`, `a running`, `start a`, `a running`, `a waiting_for_retry`, `drop a`, `ask a`, `grant`, `a running`, `start a`, `a running`, `a success`, `drop a`, `run success`, `drop run`. Both requests for `a` name the pool `db`. At the read `a` is `waiting_for_retry` with `retry_at` `2026-12-25T03:00:35.000Z`. Attempt 2 has `started_at` `2026-12-25T03:00:50.000Z`. *Catches:* a step that keeps its permit through the wait, a request that is made before the retry is due, and a run permit that is given back during the wait. *Checks:* GT1, GT2, GT3, WT1, WT3, 200 A1, 200 A8.

**19. A retry that waits for its permit when the run needs attention.** *Start:* SIDE; the recording gate, by hand. *Action:* the run is admitted; the test grants `a` and `b`, and both are launched. Attempt 1 of `a` ends with code 1 at T0 + 5 s; the clock is moved to T0 + 35 s; the test awaits the second `ask a` and does not grant it. The wait of `b` ends with no result at T0 + 40 s; `end()`. *Expect:* `Ok(NeedsAttention)`. After `run needs_attention` the events hold `drop ask a`, and no `ask`, no `start` and no write follows. There is one `start a`. The store holds `a` as `waiting_for_retry` with `retry_at` `2026-12-25T03:00:35.000Z` and one attempt. The case compares no event `drop run` (200 G4). *Checks:* HL1, HL3, 200 G5.

### A run that needs attention or is broken

**20. A wait is dropped when the run needs attention.** *Start:* THREE. *Action:* `start_run`; the three steps are launched. Attempt 1 of `a` ends with code 1 at T0 + 5 s; when the clock holds one pending sleep, the wait of `b` ends with no result at T0 + 6 s. After `run needs_attention` the test gives the runtime 32 turns and reads `pending_sleeps()`. It moves the clock to T0 + 35 s and sees that nothing follows. `c` ends with code 0 at T0 + 40 s; `end()`. *Expect:* the reading is 0, while `c` still runs. The events after the launches are `a waiting_for_retry`, `b lost`, `run needs_attention`, `c success`, and nothing more. `Ok(NeedsAttention)`, which `end()` gives only after `c success`. The store holds `a` as `waiting_for_retry` with `retry_at` `2026-12-25T03:00:35.000Z` and one attempt. Three launches. *Checks:* HL1, HL3.

**21. An attempt that fails after the run needs attention.** *Start:* SIDE. *Action:* `start_run`; both steps are launched; the wait of `b` ends with no result at T0 + 5 s; then attempt 1 of `a` ends with code 1 at T0 + 9 s; `end()`, with no move of the clock. *Expect:* `Ok(NeedsAttention)`. The events after the launches are `b lost`, `run needs_attention`, `a waiting_for_retry`, and nothing more. The state of `a` has `retry_at` `2026-12-25T03:00:39.000Z` and the attempt with the reason `exit_code`. After that write the clock holds no pending sleep. *Checks:* HL2, HL3, RT5.

**22. The store refuses the write of the decision.** *Start:* WAIT2; the store fails the write `a waiting_for_retry` with `WriteStateError::NotOwned`. *Action:* `start_run`; attempt 1 of `a` ends with code 1 at T0 + 5 s; `end()`. *Expect:* `Err(RunError::WriteStepState)` with the step `a`. No event follows the failed write. The store holds `a` as `running`, `b` as `waiting` and the run as `running`; `active_runs()` holds the run; one launch; the clock holds no pending sleep. *Checks:* HL4, 200 Z1.

**23. The store refuses the first state of the next attempt.** *Start:* WAIT2. *Action:* `start_run`; attempt 1 of `a` ends with code 1 at T0 + 5 s; after `a waiting_for_retry` the test tells the store to fail the next write `a running`, and moves the clock to T0 + 35 s; `end()`. *Expect:* `Err(RunError::WriteStepState)` with the step `a`. The list holds one `start a`. The store holds `a` as `waiting_for_retry` with `retry_at` `2026-12-25T03:00:35.000Z` and one attempt, `b` as `waiting` and the run as `running`. *Checks:* HL4, 200 Z1.

**24. An attempt that fails in a broken run.** *Start:* SIDE; the store fails the write `b success`. *Action:* `start_run`; both steps are launched; `b` ends with code 0 at T0 + 5 s; then attempt 1 of `a` ends with code 1 at T0 + 9 s; `end()`. *Expect:* `Err(RunError::WriteStepState)` with the step `b`, which `end()` gives only after the event `a waiting_for_retry`. That write passed: the store holds `a` as `waiting_for_retry` with `retry_at` `2026-12-25T03:00:39.000Z`, `b` as `running` and the run as `running`. The clock holds no pending sleep; there is one `start a`. *Checks:* HL2, HL3, 200 Z1.

## Acceptance case, `engine_retries`: the function

**25. `retry_delay`.** A plain `#[test]` function. *Action:* `retry_delay(Duration::from_secs(d), b, n)` for every row. *Expect:* `Duration::from_secs` of the last column.

| `d` | `b` | `n` | Seconds |
| --- | --- | --- | --- |
| 30 | 2 | 1 | 30 |
| 30 | 2 | 2 | 60 |
| 30 | 2 | 3 | 120 |
| 30 | 2 | 0 | 30 |
| 30 | 1 | 1 000 | 30 |
| 0 | 7 | 5 | 0 |
| 0 | 4 294 967 295 | 4 294 967 295 | 0 |
| 1 | 1 | 4 294 967 295 | 1 |
| 1 | 2 | 64 | 9 223 372 036 854 775 808 |
| 1 | 2 | 65 | `u64::MAX` |
| 1 | 2 | 66 | `u64::MAX` |
| 1 | 4 294 967 295 | 2 | 4 294 967 295 |
| 1 | 4 294 967 295 | 3 | 18 446 744 065 119 617 025 |
| 1 | 4 294 967 295 | 4 | `u64::MAX` |
| `u64::MAX` | 1 | 9 | `u64::MAX` |
| `u64::MAX` | 2 | 2 | `u64::MAX` |
| 3 | 3 | 4 294 967 295 | `u64::MAX` |

*Checks:* DL1, DL2.

## Acceptance cases, `engine_retries_real`

The fixture is that of `engine_core_real`: a `Sandbox`, the configuration from its three roots, a `FileStore` on its data root, a `ManualClock` at T0 for the engine, the launcher `pero_acceptance::launcher(&sandbox)`, the gate `Unlimited`, and the same start. The wrappers take their time from the clock file of the sandbox, which shows T0 until a test moves it. The workflow of a case is `HEAD` and the text that the case shows. `OUT(x)` is the output folder of the step `x`. Every command ends by itself at once (TH9).

**26. A command that succeeds at its third attempt.** *Workflow:*

```yaml
steps:
  - id: a
    retries: {attempts: 3}
    run: n=$(cat "$PERO_OUTPUT_DIR/n" 2>/dev/null || echo 0); n=$((n + 1)); echo $n > "$PERO_OUTPUT_DIR/n"; echo "try $n"; test $n -ge 3
  - id: b
    needs: [a]
    run: cat "$PERO_INPUTS_DIR/a/output/n" > "$PERO_OUTPUT_DIR/copy"
```

*Action:* `start_run`; `end()`. No clock is moved. *Expect:* `Ok(Success)`. `a` has three attempts, numbered 1 to 3, each with a `process`: the first two have `exit_code` 1 and the reason `exit_code`, the third has `exit_code` 0 and no reason. For n from 1 to 3, `step_result(run, a, n)` of the store is a result with `attempt` n, and the log of attempt n, read through the store, has one entry with the text `try n`. `OUT(a)/n` and `OUT(b)/copy` both hold `3` and a line feed. `active_runs()` is empty. *Checks:* RT4, WT4, WT5, WT8.

**27. The wait between two attempts.** *Workflow:*

```yaml
steps:
  - id: a
    retries: {attempts: 2, delay: 30s}
    run: test -f "$PERO_OUTPUT_DIR/seen" || { touch "$PERO_OUTPUT_DIR/seen"; exit 3; }
```

*Action:* `start_run`; the test starts `end()` as a task of its own; `poll_until` the store holds `a` as `waiting_for_retry`; the test reads the state; it sets the clock of the sandbox to the `retry_at` of the state, and then the clock of the engine to the same moment; the task of `end()` is awaited through `within`. *Expect:* at the read, `a` has one attempt with `exit_code` 3 and the reason `exit_code`; `retry_at` is the `ended_at` of that attempt plus 30 s; the clock of the engine holds one pending sleep whose deadline is `retry_at`; the task of `end()` has not finished. Then `Ok(Success)`; attempt 2 has `started_at` equal to `retry_at`, `exit_code` 0 and no reason. *Checks:* RT4, DL3, WT1, WT3, TH5.

## Unit cases

None of these is frozen: they are the developer's, and a later task that changes a statement changes its case.

| # | Case | Checks |
| --- | --- | --- |
| 28 | The decision, from a step state and the settings alone: every reason of 5.7 with an attempt left and without one, `check_failed` among them, which no run of this task produces; a step whose earlier attempts are start failures; `lost` and `stopped` with attempts left | RT2 to RT5, RT9 |
| 29 | With a store that counts, the result of an attempt is read once: for an attempt that succeeds, for one that is retried and for one that fails for good | 200 E2; code review 1 of 200, point 6 |
| 30 | The twin of the third test of `halted.rs` for a broken run: a permit that comes in the same poll as an end whose write is refused starts nothing. And the same with a retry that is due in that poll. The test says in a comment which of its orders no statement gives | HL4, 200 Z1; code review 2 of 200, findings 1 and 2 |
| 31 | With a logger that records: one line at `info` for every write of `waiting_for_retry`, with the run, the step, the number of the attempt, the reason and `retry_at`; no line holds a `detail`, a command text or a secret value | LG1, LG2, 200 I2 |
| 32 | Three steps whose waits complete by one move of the clock are asked for and started in the order of the file, whatever the order in which their attempts ended | WT3 |
| 33 | A step with a `check` is not checked. The workflow is `HEAD` and a step `{id: a, run: echo a, check: {file: result.json, schema: schema.json}, retries: {attempts: 2, delay: 30s}}`; neither file exists. Attempt 1 ends with code 0: the step is `success` with one attempt that has no reason and no `detail`, nothing is written `waiting_for_retry`, and the clock holds no pending sleep. The same start with code 1: the step is `waiting_for_retry` with the reason `exit_code`, as a step without a `check` is. 205 replaces this case | NC1, NC2 |

## Reading cases

| # | Case | Checks |
| --- | --- | --- |
| 34 | The only sleep that the crate awaits is `Clock::sleep_until` with the `retry_at` of a written state; nothing calls `Clock::sleep`, and nothing of `tokio::time` is named. For a step that waits, the run task holds that one sleep and starts no task and no thread | DS2, DS3, WT1 |
| 35 | No item of 200 section 4 has changed: no type parameter, no bound, no trait method, no member of `StepLaunch`, `RunStart`, `EngineSettings` or `StartedRun`, no variant of the three error enums of 200; `Engine::new` has its six arguments; and the crate has one new public item, `retry_delay`. Nothing that the task added calls `StartedAttempt::stopper` or a `StopFn`, sends a signal or keeps a secret value | 4.4, D23, DS4, 200 section 8 |
| 36 | `retry_delay` has no loop over the attempts; outside tests there is no `unwrap`, `expect`, `panic!` or `unreachable!` | DL2, `CLAUDE.md` |
| 37 | A unit test that pins an order which no statement of 200 or of this task gives says so in a comment | 9.3 |
| 38 | Outside its tests the code of the crate reads no `check` member of a step and names neither `ResultCheck` nor `jsonschema`; it touches the file system only in the two places of 200 Y3; nothing writes the reason `check_failed`; and the decision of RT4 has `check_failed` among its retried reasons | NC1, NC2, FR1, DS1, RT2 |

## Command cases

Every command that runs `engine_retries_real` or `engine_core_real`, alone or within the workspace, has a time limit of ten minutes at least, and the session never interrupts the test binary while it runs (200 Q7). `main...HEAD` in a command is the change of the task branch since it left main, whatever main has got since.

| # | Command | Expect | Checks |
| --- | --- | --- | --- |
| 39 | `cargo test -p pero-acceptance --test engine_retries`, on macOS and on Linux | Green; no line of standard error starts with `did not run` | TH1, TH10 |
| 40 | `cargo test -p pero-acceptance --test engine_retries_real`, three times in a row, one run at a time; then `pgrep -fl "pero wrapper"` | Green every time; a failure that does not repeat is recorded as flaky; nothing that the session started is found | TH9, 200 Q5 |
| 41 | `cargo test -p pero-acceptance --test engine_core --test engine_core_real`, and `git diff --exit-code main...HEAD -- tests/acceptance/src tests/acceptance/Cargo.toml tests/acceptance/tests/engine_core tests/acceptance/tests/engine_core_real` | Green; the diff is empty | 5.11, TH2 |
| 42 | `git diff --exit-code main...HEAD -- Cargo.lock Cargo.toml crates/pero-engine/Cargo.toml` | Empty: the task adds no dependency | section 10, D23 |
| 43 | `scripts/check.sh`, after `cargo test -p pero-acceptance --test ops_wire_prune case_67` has passed alone on that tree | Green | `CLAUDE.md` |
| 44 | `git diff --stat main...HEAD` | Only paths below `crates/pero-engine/src/`, `tests/acceptance/tests/engine_retries/`, `tests/acceptance/tests/engine_retries_real/` and `tasks/201-engine-retries-check/`, and the file `docs/open-questions.md` | section 10, TH2 |
| 45 | `ls -d ~/.pero` before and after | It does not exist | |
| 46 | `grep -rn -E 'check:\|on_success:\|on_failure:\|always:\|notify:\|safe_to_restart:' tests/acceptance/tests/engine_retries tests/acceptance/tests/engine_retries_real` | Nothing is found: no workflow text of the two targets has one of these keys | TH11 |
