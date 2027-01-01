# 201-engine-retries-check: test cases

Design iteration 1. The statements are those of `spec.md`: section 5 (RT, DL, WT, HL, CK, CR, FR, GT, LG, DS), section 4 and section 9 (TH). A statement of `tasks/200-engine-core/spec.md` is cited as “200 E6”.

## Kinds

| Kind | Who writes or runs it | Where | Cases |
| --- | --- | --- | --- |
| **acceptance, in-process** | The acceptance test author, from the specification alone; frozen | `tests/acceptance/tests/engine_retries/` | 1 to 52 |
| **acceptance, real wrapper** | The same | `tests/acceptance/tests/engine_retries_real/` | 53 to 56 |
| **unit** | The developer | `crates/pero-engine/src/` | 57 to 65 |
| **reading** | The code reviewer, by reading the code | | 66 to 73 |
| **command** | The integration tester, by running a command | | 74 to 80 |

The cases 1 to 36 drive the engine with the stand-ins of 200. The cases 37 to 52 call `check_result`, `check_detail` and `retry_delay` directly and need no engine.

Every case compares something that a wrong engine gets wrong. Where that is not plain, the case says so under *Catches*. No case passes by counting cases, and no case depends on a permission that root ignores (TH8).

A test never matches an error enum of the engine exhaustively: it uses `matches!` or `let … else` (200, 4.6).

## The fixture of `engine_retries`

Every case from 1 to 36 starts from the fixture of `engine_core` (`tasks/200-engine-core/test-cases.md`, “The fixture of `engine_core`”): `ROOT`, the configuration, the recording store around a `FileStore`, the `ManualClock` at T0 = `2026-12-25T03:00:00.000Z`, the engine with the stand-ins, the start whose run id is `RID`, the list of events with its names, the two modes of the recording gate, `ENV(x)`, `RUN`, `STEP(x)`. The gate is `Unlimited` unless the case names the recording gate. In addition:

- `ATT(x, n)` is `attempt_files` of the attempt n of the step `x`, and `OUT(x)` is `STEP(x).output_dir`.
- “Attempt n of `x` ends with E at T0 + s s” means: the test writes the result `{ format, run_id: RID, step: x, attempt: n, started_at, ended_at: T0 + s s, exit: E }` to `ATT(x, n).result_file`, as the wrapper would, with one rename; sets the clock to T0 + s s; and ends the wait of `x` (TH4). A `stop` or a `log_stop` is in the result only when the case names it. “Ends with code c” is `exited` with that code.
- “The wait of attempt n of `x` ends with no result at T0 + s s” means: the clock is set, and the wait is ended without a file at `ATT(x, n).result_file`.
- “The clock is moved to T0 + s s” is `ManualClock::set`. Before a test moves the clock it has awaited what the case names before the move: an event, or a pending sleep of the clock through `wait_for_pending`.
- “Nothing follows” means: the test gives the runtime 32 turns and compares the list of events (TH6).
- The stand-in launcher gives every attempt that it starts the process `{"pid":2147483647,"start":"stand-in"}`, written `{…}` in an attempt below. `{…}` in the place of an invocation is the invocation of the step in the fixture.
- A document is compared as the value of its type. A JSON text below is that value in compact form; a member that the text does not show is absent.
- `S` is this schema text, in one line:

  ```json
  {"type":"object","required":["rows"],"properties":{"rows":{"type":"integer","minimum":1}},"additionalProperties":false}
  ```

- In the cases 25 to 36, unless the case says otherwise, the file `ROOT/apps/schema.json` holds `S` before `start_run`, and “the result file” is `OUT(a)/result.json`, which the test writes after the launch of the attempt and before its end.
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
| CHK | `steps:`<br>`  - {id: a, run: echo a, check: {file: result.json, schema: schema.json}}`<br>`  - {id: b, run: echo b, needs: [a]}` |
| CHKR | `steps:`<br>`  - {id: a, run: echo a, check: {file: result.json, schema: schema.json}, retries: {attempts: 2, delay: 30s}}` |
| CHKSIDE | `steps:`<br>`  - {id: a, run: echo a, check: {file: result.json, schema: schema.json}, retries: {attempts: 2, delay: 30s}}`<br>`  - {id: b, run: echo b}` |
| CHKWD | `steps:`<br>`  - {id: a, run: echo a, workdir: jobs/export, check: {file: ./out//result.json, schema: schemas/./s.json}}` |
| CHKBAD | `steps:`<br>`  - {id: a, run: echo a, check: {file: ../result.json, schema: schema.json}, retries: {attempts: 2}}`<br>`  - {id: b, run: echo b, needs: [a]}` |

So a step with `retries: {attempts: 2}` has no delay, and a step without `backoff` has the multiplier 1. The delay of FAR is 18 446 744 073 709 526 400 s, the largest that the format reads in days.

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

*Checks:* RT2, RT4, RT6, DL4, 5.7.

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

## Acceptance cases, `engine_retries`: the result check in a run

**25. A result that matches.** *Start:* CHK. *Action:* `start_run`; after the launch of `a` the result file gets `{"rows":3}`; `a` ends with code 0 at T0 + 5 s; `b` is launched and ends with code 0 at T0 + 6 s; `end()`. *Expect:* `Ok(Success)`. The attempt of `a` is `{"number":1,"started_at":"2026-12-25T03:00:00.000Z","ended_at":"2026-12-25T03:00:05.000Z","exit_code":0,"process":{…}}`: no reason and no `detail`. *Checks:* CK1, CK2, CK3.

**26. A result that does not match.** *Start:* CHK. *Action:* as case 25, with `{"rows":0}` in the result file; `end()`. *Expect:* `Ok(Failed)`. The events after the launch are `a failed`, `b not_run`, `run failed`. The attempt of `a` has `ended_at` T0 + 5 s, `exit_code` 0, no `signal`, the reason `check_failed`, and this `detail`, in which the two paths stand for themselves:

```
the result file <OUT(a)>/result.json does not match the schema file <ROOT>/apps/schema.json at its keyword "/properties/rows/minimum"
```

*Checks:* CK3, FR1, FR2, CR8, 200 N1.

**27. Files that cannot be used.** *Start:* CHK. *Action, for every row:* as case 25, with the two files of the row; `end()`. *Expect, for every row:* `Ok(Failed)`; the attempt of `a` has `exit_code` 0 and the reason `check_failed`; its `detail` is the text of the row, and it is equal to `check_detail` of the error that `check_result(OUT(a), <ROOT>/apps, &check)` gives the test after the run.

| Result file | `ROOT/apps/schema.json` | `detail` |
| --- | --- | --- |
| absent | `S` | starts with `cannot open the result file: cannot walk the path <OUT(a)>/result.json: ` |
| `{"rows":3}` | absent | starts with `cannot open the schema file: cannot walk the path <ROOT>/apps/schema.json: ` |
| `{"rows":` | `S` | `the result file <OUT(a)>/result.json is not JSON: the text ends too early at line 1, column 8` |
| 262 145 times the letter `x` | `S` | `the result file <OUT(a)>/result.json is larger than 262144 bytes` |
| `{"rows":3}` | `{"type":5}` | `the schema file <ROOT>/apps/schema.json is not a JSON Schema: see "/type" in it` |
| `{"rows":3}` | `{"$ref":"https://example.invalid/s.json"}` | `the schema file <ROOT>/apps/schema.json refers to a document, a part or a meta-schema that it does not hold` |

*Checks:* CK3, CR4 to CR7, FR2.

**28. No check for an attempt that failed anyway.** *Start:* CHK; neither the result file nor `ROOT/apps/schema.json` exists. *Action, for every row:* `a` ends at T0 + 5 s as the row says; `end()`. *Expect:* the state of `a` as the row says.

| The end of `a` | Status | `reason` | `exit_code`, `signal` | `detail` |
| --- | --- | --- | --- | --- |
| `exited`, code 3 | `failed` | `exit_code` | 3, absent | absent |
| `signaled`, signal 9 | `failed` | `signal` | absent, 9 | absent |
| `exited`, code 0, `stop: timeout` | `failed` | `timeout` | 0, absent | absent |
| `exited`, code 0, `stop: requested` | `failed` | `stopped` | 0, absent | absent |
| `not_started`, error `no such shell` | `failed` | `start_failed` | absent, absent | `no such shell` |
| the wait ends with no result | `lost` | `lost` | absent, absent | `DETAIL_NO_RESULT` |

*Catches:* a check that is made for every attempt: with no file it would give `check_failed` and a `detail` in every row. *Checks:* CK1, 5.7.

**29. A failed check is retried, and the next attempt is checked again.** *Start:* CHKR. *Action:* `start_run`; the result file gets `{"rows":0}`; attempt 1 of `a` ends with code 0 at T0 + 5 s; the test replaces the result file with `{"rows":3}` and moves the clock to T0 + 35 s; attempt 2 ends with code 0 at T0 + 40 s; `end()`. *Expect:* `Ok(Success)`. The events after the first launch are `a waiting_for_retry`, `a running`, `start a`, `a running`, `a success`, `run success`. The write `a waiting_for_retry` has `retry_at` `2026-12-25T03:00:35.000Z` and attempt 1 with `exit_code` 0, the reason `check_failed` and the `detail` of case 26. The last state has that attempt unchanged, and attempt 2 with `exit_code` 0 and no reason. *Checks:* RT2, RT6, CK5, 5.7.

**30. A file of an earlier attempt passes the check.** *Start:* CHKR. *Action:* the result file gets `{"rows":3}`; attempt 1 of `a` ends with code 1 at T0 + 5 s; the clock is moved to T0 + 35 s; the test writes nothing; attempt 2 ends with code 0 at T0 + 40 s; `end()`. *Expect:* `Ok(Success)`. Attempt 1 has the reason `exit_code` and no `detail`; attempt 2 has no reason. *Checks:* CK1, WT5.

**31. The schema is read at every check.** *Start:* CHKR; `ROOT/apps/schema.json` holds `{"type":"array"}`. *Action:* the result file gets `{"rows":3}`; attempt 1 of `a` ends with code 0 at T0 + 5 s; the test replaces the schema file with `S` and moves the clock to T0 + 35 s; attempt 2 ends with code 0 at T0 + 40 s; `end()`. *Expect:* `Ok(Success)`. Attempt 1 has the reason `check_failed` and a `detail` that ends with `at its keyword "/type"`; attempt 2 has no reason. *Checks:* CK5, CR10.

**32. Where the two files are looked up.** *Start:* CHKWD; the file `ROOT/apps/jobs/export/schemas/s.json` holds `S`, and the file `ROOT/apps/schemas/s.json` holds `true`. *Action:* after the launch the test creates the folder `OUT(a)/out` and writes `{"rows":0}` to `OUT(a)/out/result.json`, and `{"rows":3}` to `OUT(a)/result.json`; `a` ends with code 0 at T0 + 5 s; `end()`. *Expect:* `Ok(Failed)`. `invocation.workdir` is `<ROOT>/apps/jobs/export`. The `detail` is:

```
the result file <OUT(a)>/out/result.json does not match the schema file <ROOT>/apps/jobs/export/schemas/s.json at its keyword "/properties/rows/minimum"
```

The same start with `{"rows":3}` in `OUT(a)/out/result.json` and `{"rows":0}` in `OUT(a)/result.json` gives `Ok(Success)`. *Catches:* a schema that is looked up under the apps root, and a result that is looked up without the folder of its text. *Checks:* CK2, CR3.

**33. Nothing of the result is in a state file.** *Start:* CHK. *Action:* the result file gets `{"rows":3,"tok-201-not-real":"tok-201-not-real"}`; `a` ends with code 0 at T0 + 5 s; `end()`. *Expect:* `Ok(Failed)`; the `detail` ends with `at its keyword "/additionalProperties"`. No file below `ROOT/data` other than `OUT(a)/result.json`, and no document of a write, holds `tok-201-not-real`. *Checks:* CR9.

**34. A text of the check that is refused.** *Start:* CHKBAD; no file is written. *Action:* `start_run`; attempt 1 of `a` ends with code 0 at T0 + 5 s; the test never moves the clock by itself; when `a` is launched again, attempt 2 ends with code 0 at T0 + 6 s; `end()`. *Expect:* `Ok(Failed)`. The events after the first launch are `a waiting_for_retry`, `a running`, `start a`, `a running`, `a failed`, `b not_run`, `run failed`. Both attempts have `exit_code` 0, the reason `check_failed` and the `detail` `check.file "../result.json" holds the path component ".."`. *Checks:* CR2, RT2, WT8.

**35. The log stop of an attempt whose check failed.** *Start:* CHK; no result file. *Action:* `a` ends with `exited`, code 0, and `log_stop: write_failed`, at T0 + 5 s; `end()`. *Expect:* the attempt of `a` has `exit_code` 0, the reason `check_failed`, the `detail` of the first row of case 27, and `log_stop: write_failed`. The same start with `{"rows":3}` in the result file gives `a success` with `log_stop: write_failed` and no reason. *Checks:* CK3, 200 T1, 200 T4.

**36. The check in a run that needs attention.** *Start:* CHKSIDE. *Action:* `start_run`; both steps are launched; the wait of `b` ends with no result at T0 + 5 s; the result file gets `{"rows":0}`; attempt 1 of `a` ends with code 0 at T0 + 9 s; `end()`. *Expect:* `Ok(NeedsAttention)`. The events after the launches are `b lost`, `run needs_attention`, `a waiting_for_retry`, and nothing more. The attempt of `a` has the reason `check_failed` and the `detail` of case 26; the state has `retry_at` `2026-12-25T03:00:39.000Z`; the clock holds no pending sleep. *Checks:* CK7, HL2.

## Acceptance cases, `engine_retries`: the functions

The fixture of the cases 37 to 50: `D` is the canonical path of a temporary folder with the two folders `D/o` and `D/w`. Unless a row says otherwise, `D/o/result.json` holds `{"rows":3}`, `D/w/schema.json` holds `S`, the check is `ResultCheck { file: "result.json", schema: "schema.json" }`, and the action is one call `check_result("<D>/o", "<D>/w", &check)`. `R` is `<D>/o/result.json` and `W` is `<D>/w/schema.json`. “Mismatch at K” is `Err(CheckError::Mismatch { file: R, schema: W, keyword: K })`. These tests are plain `#[test]` functions.

**37. What is judged.**

| `D/w/schema.json` | `D/o/result.json` | Answer |
| --- | --- | --- |
| `S` | `{"rows":3}` | `Ok(())` |
| `S` | `{"rows":3}` and a line feed | `Ok(())` |
| `{"type":"null"}` | `null` | `Ok(())` |
| `{"type":"integer"}` | `3` | `Ok(())` |
| `true` | `{"anything":[1,2]}` | `Ok(())` |
| `{}` | `null` | `Ok(())` |
| `S` | `{"rows":0,"rows":3}` | `Ok(())` |
| `S` | `{"rows":3,"rows":0}` | Mismatch at `/properties/rows/minimum` |

*Checks:* CR6, CR7, CR8.

**38. The texts of the check.** *Start:* `D/o` and `D/w` are empty. *Action:* every text of the table once as `check.file`, with the schema text `schema.json`, and once as `check.schema`, with the file text `result.json`. *Expect:* the error of the row, with `field` `CheckField::File` in the first call and `CheckField::Schema` in the second, and with `text` equal to the text.

| Text | Error |
| --- | --- |
| the empty text | `EmptyPath` |
| `a`, U+0007, `b` | `ControlCharacter` |
| `a`, U+007F, `b` | `ControlCharacter` |
| `/etc/x.json` | `AbsolutePath` |
| `../x.json` | `ParentComponent` |
| `a/../x.json` | `ParentComponent` |
| `a/..` | `ParentComponent` |
| `/a/../b`, U+0007 | `ControlCharacter` |
| `/../x` | `AbsolutePath` |

The `Display` texts of four of them: `check.file is empty`; `check.schema "/etc/x.json" is an absolute path`; `check.file "../x.json" holds the path component ".."`; `check.file "a\u{7}b" holds a control character`, in which `\u{7}` is six characters and no control character. *Catches:* a check that opens the result file before it has judged the text of the schema: the second call of every row would then answer `Open`. *Checks:* CR1, CR2.

**39. Which fault is named.**

| `check.file` | `check.schema` | The files | Answer |
| --- | --- | --- | --- |
| `../r.json` | the empty text | none | `ParentComponent { field: File, .. }` |
| `missing.json` | the empty text | none | `EmptyPath { field: Schema }` |
| `result.json` | `schema.json` | none | `Open { field: File, .. }` |
| the same | the same | result `{"rows":`, schema `{"type":` | `NotJson { field: File, .. }` |
| the same | the same | result 262 145 times `x`, no schema | `TooLarge { field: File, .. }` |
| the same | the same | result `{"rows":0}`, no schema | `Open { field: Schema, .. }` |
| the same | the same | result `{"rows":0}`, schema `{"type":` | `NotJson { field: Schema, .. }` |
| the same | the same | result `{"rows":0}`, schema `{"type":5}` | `NotSchema { .. }` |

*Checks:* CR1.

**40. Files that cannot be opened, and links.** For the result file, and in the same way for the schema file with `field` `Schema`:

| At the place of the file | Answer |
| --- | --- |
| nothing | `Open { field, source }` with `WalkError::Io` whose cause has the kind `NotFound`; `error_line` starts with `cannot open the result file: cannot walk the path <R>: ` (for the schema: `cannot open the schema file: cannot walk the path <W>: `) |
| a folder | `Open { field, source }` with `WalkError::NotRegular` |
| a symbolic link to a regular file in the folder `D/elsewhere`, which holds the good text | `Ok(())` |
| a symbolic link to a name that does not exist | `Open { field, source }` with `WalkError::Io`, kind `NotFound` |
| a symbolic link to a folder | `Open { field, source }` with `WalkError::NotRegular` |

And: with the first argument `<D>/lo`, where `D/lo` is a symbolic link to the folder `D/o`, the answer is `Ok(())`. With the first argument `o`, which is no absolute path, the answer is `Open { field: File, source }` with `WalkError::NotAbsolute`. *Checks:* CR4.

**41. The bound on the size.** `MAX_CHECK_BYTES` is 262 144.

| `D/o/result.json` | `D/w/schema.json` | Answer |
| --- | --- | --- |
| `"`, 262 142 times `a`, `"`: 262 144 bytes | `{"type":"string"}` | `Ok(())` |
| `"`, 262 143 times `a`, `"`: 262 145 bytes | `{"type":"string"}` | `TooLarge { field: File, path: R, limit: 262144 }` |
| 262 145 times `x` | `S` | `TooLarge { field: File, path: R, limit: 262144 }`, and not `NotJson` |
| `1` | `{"description":"`, 262 126 times `a`, `"}`: 262 144 bytes | `Ok(())` |
| `1` | the same with 262 127 times `a`: 262 145 bytes | `TooLarge { field: Schema, path: W, limit: 262144 }` |

The `error_line` of the second row is `the result file <R> is larger than 262144 bytes`. *Checks:* CR5.

**42. Texts that are no JSON.** The schema is `S` in the rows of the result file, and the result is `1` in the rows of the schema file. The answer is `NotJson { field, path, fault, line, column }`; `line` and `column` are compared where the row gives them.

| The file | Its bytes | `fault` | `line`, `column` |
| --- | --- | --- | --- |
| result | none: the file is empty | `Eof` | 1, 0 |
| result | `{"rows":` | `Eof` | 1, 8 |
| result | `{"rows":3} x` | `Syntax` | 1, 12 |
| result | U+FEFF, then `{"rows":3}` | `Syntax` | 1, 1 |
| result | `{"rows":1e999}` | `Syntax` | |
| result | the three bytes `"`, 0xFF, `"` | `Syntax` | |
| result | 200 times `[` | `Syntax` | |
| schema | none: the file is empty | `Eof` | 1, 0 |
| schema | `{"type":` | `Eof` | 1, 8 |

The `error_line` of the second row is `the result file <R> is not JSON: the text ends too early at line 1, column 8`, and that of the third is `the result file <R> is not JSON: a syntax error at line 1, column 12`. *Checks:* CR6.

**43. Documents that are no schema.** The result is `1`. The answer is `NotSchema { path: W, at }`.

| `D/w/schema.json` | `at` |
| --- | --- |
| `5` | the empty text |
| `"text"` | the empty text |
| `null` | the empty text |
| `[]` | the empty text |
| `{"type":5}` | `/type` |
| `{"pattern":"("}` | `/pattern` |
| `{"properties":{"rows":{"minimum":"x"}}}` | `/properties/rows/minimum` |

The `error_line` of the fifth row is `the schema file <W> is not a JSON Schema: see "/type" in it`. *Checks:* CR7.

**44. References.** The result is `1` unless the row names another. In the third and the fourth row the file `D/w/other.json` exists and holds `true`.

| `D/w/schema.json` | Answer |
| --- | --- |
| `{"$ref":"https://example.invalid/other.json"}` | `SchemaReference { path: W }` |
| `{"$ref":"http://example.invalid/other.json"}` | `SchemaReference { path: W }` |
| `{"$ref":"other.json"}` | `SchemaReference { path: W }` |
| `{"$ref":"file://<D>/w/other.json"}` | `SchemaReference { path: W }` |
| `{"$ref":"urn:example:other"}` | `SchemaReference { path: W }` |
| `{"$ref":"#/$defs/none"}` | `SchemaReference { path: W }` |
| `{"$schema":"https://example.invalid/my-meta"}` | `SchemaReference { path: W }` |
| `{"$id":"https://example.invalid/a/s.json","$ref":"sibling.json"}` | `SchemaReference { path: W }` |
| `{"$ref":"https://json-schema.org/draft/2020-12/schema"}`, with the result `{"type":"object"}` | `Ok(())` |
| the same, with the result `{"type":5}` | Mismatch at `/properties/type/anyOf` |

The `error_line` of the first row is `the schema file <W> refers to a document, a part or a meta-schema that it does not hold`. *Catches:* in the third and the fourth row, a check that reads another file for a schema: it would answer `Ok(())`. *Checks:* CR7.

**45. Parts of the same file, drafts and the two boolean schemas.**

| `D/w/schema.json` | `D/o/result.json` | Answer |
| --- | --- | --- |
| `{"$defs":{"n":{"type":"integer"}},"$ref":"#/$defs/n"}` | `1` | `Ok(())` |
| the same | `"x"` | Mismatch at `/$defs/n/type` |
| `{"$id":"https://example.invalid/s.json","$defs":{"n":{"$anchor":"num","type":"integer"}},"$ref":"#num"}` | `1` | `Ok(())` |
| `{"$ref":"#"}` | `{"a":[1,{"b":null}]}` | `Ok(())` |
| `{"type":"object","additionalProperties":{"$ref":"#"}}` | `{"a":{"b":{}}}` | `Ok(())` |
| the same | `{"a":{"b":1}}` | Mismatch at `/type` |
| `{"$schema":"http://json-schema.org/draft-07/schema#","type":"object"}` | `1` | Mismatch at `/type` |
| `{"$schema":"http://json-schema.org/draft-04/schema#","type":"object"}` | `1` | Mismatch at `/type` |
| `{"$schema":"https://json-schema.org/draft/2020-12/schema","type":"object"}` | `{}` | `Ok(())` |
| `false` | `1` | Mismatch at the empty text |
| `{"properties":{"a":false}}` | `{"a":1}` | Mismatch at `/properties/a` |

*Checks:* CR7, CR8.

**46. The keyword of a result that does not match.** Every row differs from a result that matches in one keyword (TH8). `ROWS` is the schema `{"$defs":{"row":{"type":"object","properties":{"id":{"type":"integer"}}}},"type":"object","properties":{"rows":{"type":"array","items":{"$ref":"#/$defs/row"}}}}`.

| `D/w/schema.json` | `D/o/result.json` | Answer |
| --- | --- | --- |
| `S` | `{"rows":0}` | Mismatch at `/properties/rows/minimum` |
| `S` | `{"rows":"3"}` | Mismatch at `/properties/rows/type` |
| `S` | `{}` | Mismatch at `/required` |
| `S` | `{"rows":3,"extra":1}` | Mismatch at `/additionalProperties` |
| `S` | `[1]` | Mismatch at `/type` |
| `ROWS` | `{"rows":[{"id":1},{"id":"x"}]}` | Mismatch at `/$defs/row/properties/id/type` |
| `{"enum":["api","file"]}` | `"x"` | Mismatch at `/enum` |
| `{"type":"string","pattern":"^[a-z]+$"}` | `"X"` | Mismatch at `/pattern` |

The `error_line` of the first row is `the result file <R> does not match the schema file <W> at its keyword "/properties/rows/minimum"`. *Checks:* CR8.

**47. Nothing of the result is in the error.** *Expect, for every row:* the answer of the row, and none of the four texts `format!("{error}")`, `format!("{error:?}")`, `error_line(&error)` and `check_detail(&error)` holds `tok-201-not-real` or `TOK-201-not-real`.

| `D/w/schema.json` | `D/o/result.json` | Answer |
| --- | --- | --- |
| `S` | `{"rows":3,"tok-201-not-real":1}` | Mismatch at `/additionalProperties` |
| `S` | `{"rows":"tok-201-not-real"}` | Mismatch at `/properties/rows/type` |
| `ROWS` | `{"rows":[{"id":1},{"id":"tok-201-not-real"}]}` | Mismatch at `/$defs/row/properties/id/type` |
| `{"enum":["api","file"]}` | `"tok-201-not-real"` | Mismatch at `/enum` |
| `{"type":"string","pattern":"^[a-z]+$"}` | `"TOK-201-not-real"` | Mismatch at `/pattern` |
| `S` | `"tok-201-not-real`, a text that is cut | `NotJson { field: File, fault: Eof, line: 1, column: 17, .. }` |
| `S` | `{"rows":3} tok-201-not-real` | `NotJson { field: File, fault: Syntax, .. }` |
| `S` | `tok-201-not-real` | `NotJson { field: File, fault: Syntax, .. }` |

*Checks:* CR9.

**48. `check_detail`.** `MAX_CHECK_DETAIL_CHARS` is 1 024. The test builds the errors of the first five rows itself.

| Error | `check_detail` |
| --- | --- |
| `SchemaReference { path }` with a path of so many `a` that `error_line` has exactly 1 024 characters | equal to `error_line` |
| the same with one `a` more | the first 1 024 characters of `error_line`, then `...`: 1 027 characters |
| `SchemaReference { path }` with a path of 2 000 times `ü` | the first 1 024 characters of `error_line`, then `...`: 1 027 characters |
| `Unfinished` | `the result check did not finish` |
| `TooLarge { field: File, path: "/d/", U+001B, "x", limit: 262144 }` | `the result file /d/`, U+FFFD, `x is larger than 262144 bytes` |
| the answer of `check_result` for the schema `{"properties":{"<N>":{"type":"integer"}}}` and the result `{"<N>":"x"}`, where N is 2 000 times `k` | it is a `Mismatch` whose `keyword` has 2 017 characters; `check_detail` has 1 027 characters, starts with `the result file <R> does not match` and ends with `...` |

*Checks:* CR12, 200 D21.

**49. Nothing is kept between two calls.** *Action:* `check_result` with the files of the fixture; the test replaces `D/w/schema.json` with `{"type":"array"}` and calls again; it replaces `D/o/result.json` with `[]` and calls again; it removes `D/w/schema.json` and calls again. *Expect:* `Ok(())`; Mismatch at `/type`; `Ok(())`; `Open { field: Schema, .. }`. *Checks:* CR10.

**50. How the two paths are built.**

| The arguments and the check | The files | Answer |
| --- | --- | --- |
| `<D>/o`, `<D>/w/` with a `/` at its end; `file: ./out//result.json`, `schema: schemas/./s.json` | `D/o/out/result.json` holds `{"rows":0}`, `D/w/schemas/s.json` holds `S` | `Mismatch { file: "<D>/o/out/result.json", schema: "<D>/w/schemas/s.json", keyword: "/properties/rows/minimum" }` |
| `<D>/o`, `<D>/w`; `file: .` | those of the fixture | `Open { field: File, source }` with `WalkError::NotRegular` |
| `<D>/o`, `<D>/w`; `file: result.json/` | those of the fixture | `Ok(())` |
| `<D>/o`, `<D>/w`; `file: a..b.json` | `D/o/a..b.json` holds `{"rows":3}` | `Ok(())` |
| `<D>/o`, `<D>/w`; `file: ...` | `D/o/...` is a regular file that holds `{"rows":3}` | `Ok(())` |

*Checks:* CR2, CR3.

**51. The small types.** *Expect:* `CheckField::File.name()` is `check.file` and `CheckField::File.what()` is `result`; `CheckField::Schema.name()` is `check.schema` and `CheckField::Schema.what()` is `schema`. `JsonFault::Syntax` displays as `a syntax error` and `JsonFault::Eof` as `the text ends too early`. *Checks:* 4.3.

**52. `retry_delay`.** *Action:* `retry_delay(Duration::from_secs(d), b, n)` for every row. *Expect:* `Duration::from_secs` of the last column.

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

The fixture is that of `engine_core_real`: a `Sandbox`, the configuration from its three roots, a `FileStore` on its data root, a `ManualClock` at T0 for the engine, the launcher `pero_acceptance::launcher(&sandbox)`, the gate `Unlimited`, and the same start. The wrappers take their time from the clock file of the sandbox, which shows T0 until a test moves it. The workflow of a case is `HEAD` and the text that the case shows. `OUT(x)` is the output folder of the step `x`. Where a case names the schema, the file `schema.json` in the apps root of the sandbox holds `S` before `start_run`. Every command ends by itself at once (TH9).

**53. A command that succeeds at its third attempt.** *Workflow:*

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

**54. A check that fails and then passes.** *Workflow:*

```yaml
steps:
  - id: a
    retries: {attempts: 2}
    check: {file: result.json, schema: schema.json}
    run: if test -f "$PERO_OUTPUT_DIR/seen"; then echo '{"rows":3}' > "$PERO_OUTPUT_DIR/result.json"; else touch "$PERO_OUTPUT_DIR/seen"; echo '{"rows":0}' > "$PERO_OUTPUT_DIR/result.json"; fi
```

The schema is there. *Action:* `start_run`; `end()`. *Expect:* `Ok(Success)`. `a` has two attempts, both with `exit_code` 0. The first has the reason `check_failed` and the `detail` `the result file <OUT(a)>/result.json does not match the schema file <V>/schema.json at its keyword "/properties/rows/minimum"`, where V is `invocation.workdir` of the stored state. The second has no reason and no `detail`. *Checks:* CK1 to CK3, CK5, CR8, RT2.

**55. A command that writes no result.** *Workflow:*

```yaml
steps:
  - id: a
    check: {file: result.json, schema: schema.json}
    run: echo done
  - {id: b, run: echo b, needs: [a]}
```

The schema is there. *Action:* `start_run`; `end()`. *Expect:* `Ok(Failed)`. `a` has one attempt with `exit_code` 0, the reason `check_failed`, and a `detail` that starts with `cannot open the result file: cannot walk the path <OUT(a)>/result.json: `. Its log has one entry with the text `done`. `b` is `not_run` and names `a`. *Checks:* CK3, CR4, FR2, 200 N1.

**56. The wait between two attempts.** *Workflow:*

```yaml
steps:
  - id: a
    retries: {attempts: 2, delay: 30s}
    run: test -f "$PERO_OUTPUT_DIR/seen" || { touch "$PERO_OUTPUT_DIR/seen"; exit 3; }
```

*Action:* `start_run`; the test starts `end()` as a task of its own; `poll_until` the store holds `a` as `waiting_for_retry`; the test reads the state; it sets the clock of the sandbox to the `retry_at` of the state, and then the clock of the engine to the same moment; the task of `end()` is awaited through `within`. *Expect:* at the read, `a` has one attempt with `exit_code` 3 and the reason `exit_code`; `retry_at` is the `ended_at` of that attempt plus 30 s; the clock of the engine holds one pending sleep whose deadline is `retry_at`; the task of `end()` has not finished. Then `Ok(Success)`; attempt 2 has `started_at` equal to `retry_at`, `exit_code` 0 and no reason. *Checks:* RT4, DL3, WT1, WT3, TH5.

## Unit cases

| # | Case | Checks |
| --- | --- | --- |
| 57 | The decision, from a step state and the settings alone: every reason of 5.7 with an attempt left and without one; a step whose earlier attempts are start failures; `lost` and `stopped` with attempts left | RT2 to RT5, RT9 |
| 58 | The rest of a text and the path of a file: an empty rest, parts that are `.`, doubled `/`, a folder with and without a `/` at its end | CR3 |
| 59 | A blocking task of the check that does not return gives `CheckError::Unfinished`, and the attempt is `check_failed` with the `detail` `the result check did not finish` | CK4 |
| 60 | With a store that counts, the result of an attempt is read once: for an attempt without a check, for one whose check passes and for one whose check fails | CK5, 200 E2 |
| 61 | The twin of the third test of `halted.rs` for a broken run: a permit that comes in the same poll as an end whose write is refused starts nothing. And the same with a retry that is due in that poll. The test says in a comment which of its orders no statement gives | HL4, 200 Z1; code review 2 of 200, findings 1 and 2 |
| 62 | With a logger that records: one line at `info` for every write of `waiting_for_retry`, with the run, the step, the number of the attempt, the reason and `retry_at`; no line holds a `detail`, a command text or a secret value; a check that fails logs nothing of its own | LG1, LG2, 200 I2 |
| 63 | Three steps whose waits complete by one move of the clock are asked for and started in the order of the file, whatever the order in which their attempts ended | WT3 |
| 64 | The `Display` text of every variant of `CheckError`, as 4.3 writes it, for both values of `field` | 4.3 |
| 65 | An attempt with a check that ends in a broken run: the check is made, and the one write of the end carries its answer | CK7, HL2 |

## Reading cases

| # | Case | Checks |
| --- | --- | --- |
| 66 | The engine touches the file system in the three places of DS1 and nowhere else; the code of the check opens a file only through `pero_platform::open_walked`, and names no `std::fs` function that opens, reads or asks about a path | DS1, CR4 |
| 67 | The only sleep that the crate awaits is `Clock::sleep_until` with the `retry_at` of a written state; nothing calls `Clock::sleep`, and nothing of `tokio::time` is named | DS2, WT1 |
| 68 | A validator is built only through `jsonschema::options().with_retriever(…).build(…)`, with a retriever that returns an error and does nothing else; `jsonschema` is named only in the code of the check; the crate has no `static`, no `OnceLock` and no cache that holds a schema, a validator or a result | DS5, CR7, CR10 |
| 69 | Of an error of `serde_json` the code reads `classify()`, `line()` and `column()`; of an error of `jsonschema` the variant of its kind, `instance_path()` and `schema_path()`. No `Display`, `Debug` or `masked()` text of either reaches a `CheckError` or the log, and no value of the result is formatted | CR9, LG2 |
| 70 | No item of 200 section 4 has changed: no type parameter, no bound, no trait method, no member of `StepLaunch`, `RunStart`, `EngineSettings` or `StartedRun`, no variant of the three error enums of 200; `Engine::new` has its six arguments | 4.4, 200 section 8 |
| 71 | `retry_delay` has no loop over the attempts; the check runs inside `spawn_blocking` and nowhere else; outside tests there is no `unwrap`, `expect`, `panic!` or `unreachable!` | DL2, CK2, `CLAUDE.md` |
| 72 | A unit test that pins an order which no statement of 200 or of this task gives says so in a comment | 9.3 |
| 73 | A named pipe at the place of one of the two files cannot hold a check: the file is opened by `open_walked`, which does not wait for a writer. No test makes such a pipe, because a test that hangs there could not be ended | CR11 |

## Command cases

Every command that runs `engine_retries_real` or `engine_core_real`, alone or within the workspace, has a time limit of ten minutes at least, and the session never interrupts the test binary while it runs (200 Q7).

| # | Command | Expect | Checks |
| --- | --- | --- | --- |
| 74 | `cargo test -p pero-acceptance --test engine_retries`, on macOS and on Linux | Green; no line of standard error starts with `did not run` | TH1, TH10 |
| 75 | `cargo test -p pero-acceptance --test engine_retries_real`, three times in a row, one run at a time; then `pgrep -fl "pero wrapper"` | Green every time; a failure that does not repeat is recorded as flaky; nothing that the session started is found | TH9, 200 Q5 |
| 76 | `cargo test -p pero-acceptance --test engine_core --test engine_core_real`, and `git diff --exit-code main -- tests/acceptance/src tests/acceptance/Cargo.toml tests/acceptance/tests/engine_core tests/acceptance/tests/engine_core_real` | Green; the diff is empty | 5.11, TH2 |
| 77 | `cargo tree -p pero-engine -e features`, and `git diff main -- Cargo.lock` | `jsonschema` appears without the features `default`, `resolve-http` and `resolve-file`; the lock file has no package `reqwest`, and its diff is the two names `jsonschema` and `pero-platform` in the entry of `pero-engine` | section 10, DS5 |
| 78 | `scripts/check.sh`, after `cargo test -p pero-acceptance --test ops_wire_prune case_67` has passed alone on that tree | Green | `CLAUDE.md` |
| 79 | `git diff --stat main` | Only paths below `crates/pero-engine/`, `tests/acceptance/tests/engine_retries/`, `tests/acceptance/tests/engine_retries_real/` and `tasks/201-engine-retries-check/`, and the two files `Cargo.lock` and `docs/open-questions.md` | section 10, TH2 |
| 80 | `ls -d ~/.pero` before and after | It does not exist | |
