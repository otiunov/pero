# 202-engine-hooks-notify: test cases

Design iteration 1. The statements are those of `spec.md`: section 5 (CL, CE, CV, CU, NF, NL, HS, SC, CG, CI, CD), section 4 and section 10 (TK). A statement of `tasks/200-engine-core/spec.md` is cited as “200 E6”, one of `tasks/201-engine-retries-check/spec.md` as “201 WT7”.

## Kinds

| Kind | Who writes or runs it | Where | Cases |
| --- | --- | --- | --- |
| **acceptance, in-process** | The acceptance test author, from the specification alone; frozen | `tests/acceptance/tests/engine_hooks/` | 1 to 28 |
| **acceptance, real wrapper** | The same | `tests/acceptance/tests/engine_hooks_real/` | 29 to 31 |
| **unit** | The developer | `crates/pero-engine/src/` | 32 to 37 |
| **reading** | The code reviewer, by reading the code | | 38 to 42 |
| **command** | The integration tester, by running a command | | 43 to 48 |

The cases 15, 16 and 17 call a function directly and need no engine.

Every case compares something that a wrong engine gets wrong. Where that is not plain, the case says so under *Catches*. No case passes by counting cases, and no case depends on a permission that root ignores (TK8).

A test never matches an error enum of the engine exhaustively: it uses `matches!` or `let … else` (200, 4.6).

## The fixture of `engine_hooks`

Every case from 1 to 28 that drives an engine starts from the fixture of `engine_core` (`tasks/200-engine-core/test-cases.md`, “The fixture of `engine_core`”): `ROOT`, the configuration, the recording store around a `FileStore`, the `ManualClock` at T0 = `2026-12-25T03:00:00.000Z`, the engine with the stand-ins, the start whose run id is `RID` = `2026-12-25T03-00-00Z_0007`, the list of events with its names, the two modes of the recording gate, `ENV(x)`, `RUN`, `STEP(x)`. The gate is `Unlimited` unless the case names the recording gate. In addition:

- **An entry** is named by the text of its key, such as `on_success.0`; `K` stands for such a name. `STEP(K)`, `OUT(K)` and `ATT(K, n)` are `step_files`, its `output_dir`, and `attempt_files` of the attempt n, asked of the store with the `StepKey::Entry` of `K`.
- **The events of an entry** have the names of 200: `K waiting`, `K running`, `K success`, `K failed` and `K lost` for a write of its state, `start K` for a launch, and with the recording gate `ask K` and `drop K`. “The quartet of `K`” is `K waiting`, `K running`, `start K`, `K running`: the first state, the state of 200 A5, the launch, and the state with the process.
- **“The entry `K` ends with E at T0 + s s”** is TK4: the result is written to `result_file` of the launch of `K`, the clock is set, and the wait of `K` is ended. “Ends with code c” is `exited` with that code. “The wait of `K` ends with no result at T0 + s s” sets the clock and ends the wait without a file. A step ends as in the cases of 200 and 201. Before a test ends an entry or a step it has awaited its launch.
- **`HENV(K, S, F)`** is the map that the case expects as the environment of `K`, written by hand: the variables of `ENV(x)` of 200 with `PERO_OUTPUT_DIR` = `OUT(K)`, and `PERO_SPACE` = `demo`, `PERO_WORKFLOW` = `w`, `PERO_RUN_DIR` = `RUN.dir`, `PERO_EVENT` = the list of `K`, `PERO_RUN_STATUS` = S, `PERO_FAILED_STEP` = F. F is written `""` for the empty text.
- **The history.** The engine of a case has the `FileStore` of the fixture as its history (`with_history`), unless the case names *the recording history* (TK6) or says *without a history*.
- **An earlier run `P(s, X)`** is TK5: a run of `demo/w` with the id of T0 − s s and the entropy 7, created in the `FileStore` and written once with the status X; for `queued` nothing is written after the creation. `P(3600, X)` has the id `2026-12-25T02-00-00Z_0007`, and `P(7200, X)` the id `2026-12-25T01-00-00Z_0007`.
- **A later run.** Where a case starts a second run in the same fixture, it first sets the clock to the moment that the case names and starts with the entropy 7; the id of that run is that of the moment.
- “Nothing follows” means: the test gives the runtime 32 turns and compares the list of events (TK7).
- The stand-in launcher gives every attempt that it starts the process `{"pid":2147483647,"start":"stand-in"}`, written `{…}` below.
- A document is compared as the value of its type. A JSON text below is that value in compact form; a member that the text does not show is absent.
- Every secret value is made up and holds `not-real` (TK8).

## The workflows and the space files

Every workflow text is `HEAD` of 200 followed by the text of the table, with a line feed at the end of every line. `HEAD` is:

```yaml
format: 1
name: w
defaults: {timeout: 1m}
```

| Name | Text after `HEAD` |
| --- | --- |
| ONE | `steps:`<br>`  - {id: a, run: echo a}` |
| HOOKS | `steps:`<br>`  - {id: a, run: echo a}`<br>`on_success:`<br>`  - {run: echo ok}`<br>`on_failure:`<br>`  - {run: echo bad}`<br>`always:`<br>`  - {run: echo end}` |
| CHAINH | `steps:`<br>`  - {id: a, run: echo a}`<br>`  - {id: b, run: echo b, needs: [a]}`<br>`on_failure:`<br>`  - {run: echo bad}`<br>`always:`<br>`  - {run: echo end}` |
| TWO | `steps:`<br>`  - {id: a, run: echo a}`<br>`on_failure:`<br>`  - {run: echo f0}`<br>`  - {run: echo f1}`<br>`always:`<br>`  - {run: echo e0}`<br>`  - {run: echo e1}` |
| SET | `steps:`<br>`  - {id: a, run: echo a}`<br>`on_success:`<br>`  - {run: echo ok, workdir: jobs, timeout: 90s, secrets: [TOKEN]}`<br>`  - {run: echo ok2}` |
| SRC | `steps:`<br>`  - {id: a, run: echo a}`<br>`on_success:`<br>`  - {run: echo ok, workdir: ./hooks}` |
| RESERVED_HOOK | `steps:`<br>`  - {id: a, run: echo a}`<br>`on_success:`<br>`  - {run: echo ok, secrets: [PERO_X]}`<br>`  - {run: echo ok2}` |
| RETRY | `steps:`<br>`  - {id: a, run: echo a, retries: {attempts: 2, delay: 30s}}`<br>`on_failure:`<br>`  - {run: echo bad}`<br>`always:`<br>`  - {run: echo end}` |
| THREE | `steps:`<br>`  - {id: a, run: echo a}`<br>`  - {id: b, run: echo b}`<br>`  - {id: c, run: echo c}`<br>`on_failure:`<br>`  - {run: echo bad}` |
| PAIR | `steps:`<br>`  - {id: a, run: echo a}`<br>`  - {id: b, run: echo b}`<br>`on_failure:`<br>`  - {run: echo bad}`<br>`always:`<br>`  - {run: echo end}`<br>`notify:`<br>`  failed:`<br>`    - {run: echo nf}` |
| NOTE | `steps:`<br>`  - {id: a, run: echo a}`<br>`notify:`<br>`  failed:`<br>`    - {run: echo nf}`<br>`  recovered:`<br>`    - {run: echo nr}` |
| REPLACE | `steps:`<br>`  - {id: a, run: echo a}`<br>`notify:`<br>`  mode: replace`<br>`  failed:`<br>`    - {run: echo nf}` |
| MUTE | `steps:`<br>`  - {id: a, run: echo a}`<br>`notify: {mode: replace}` |
| ALL | the text of HOOKS, and after it<br>`notify:`<br>`  failed:`<br>`    - {run: echo nf}`<br>`  recovered:`<br>`    - {run: echo nr}` |

The space files of `demo`, given to `Fixture::with_space_file`:

| Name | Text |
| --- | --- |
| SPACE_N | `[[notify.failed]]`<br>`run = "echo df"`<br>`timeout = "30s"`<br>(an empty line)<br>`[[notify.recovered]]`<br>`run = "echo dr"`<br>`timeout = "30s"` |
| SPACE_S | `[[notify.failed]]`<br>`run = "echo df"`<br>`timeout = "45s"`<br>`workdir = "./ops"`<br>`secrets = ["HOOK_TOKEN"]` |

Without a space file the space `demo` has no default notification.

The names ONE and `HEAD` are those of the frozen file `tests/acceptance/tests/engine_core/support.rs`, with the same text. No other name of the table is a name of that file; RESERVED_HOOK is not its RESERVED.

No workflow of an acceptance case has a `check` or `safe_to_restart` (TK11).

## Acceptance cases, `engine_hooks`: the hooks

**1. A run that succeeds runs `on_success`, then `always`.** *Start:* HOOKS. *Action:* `start_run`; `a` ends with code 0 at T0 + 5 s; `on_success.0` ends with code 0 at T0 + 6 s; `always.0` ends with code 0 at T0 + 7 s; `end()`. *Expect:* `Ok(RunStatus::Success)`. The events are exactly `create`, `run running`, `a running`, `start a`, `a running`, `a success`, the quartet of `on_success.0`, `on_success.0 success`, the quartet of `always.0`, `always.0 success`, `run success`. The four writes of `on_success.0`:

| Write | Document |
| --- | --- |
| `on_success.0 waiting` | `{"format":1,"run_id":"2026-12-25T03-00-00Z_0007","step":"on_success.0","status":"waiting","attempts":[]}` |
| the first `on_success.0 running` | `{…,"status":"running","invocation":{"command":"echo ok","workdir":"<ROOT>/apps","machine":"testhost","env":HENV(on_success.0, success, "")},"attempts":[{"number":1,"started_at":"2026-12-25T03:00:05.000Z"}]}` |
| the second `on_success.0 running` | the same, with `"process":{…}` in the attempt |
| `on_success.0 success` | `{…,"status":"success","invocation":{…},"attempts":[{"number":1,"started_at":"2026-12-25T03:00:05.000Z","ended_at":"2026-12-25T03:00:06.000Z","exit_code":0,"process":{…}}]}`, with no `retry_at` |

The launcher was called for `on_success.0` with `attempt` 1, `command` `echo ok`, `workdir` `<ROOT>/apps`, `env` equal to `HENV(on_success.0, success, "")`, `timeout` `Some` of 60 s, `grace` 60 s, `result_file` and `log_file` of `ATT(on_success.0, 1)`, and an empty `mask`. At that call the store held the first `on_success.0 running`, and `OUT(on_success.0)` was a folder. The launch of `always.0` has the `command` `echo end`, `env` equal to `HENV(always.0, success, "")` and the files of `ATT(always.0, 1)`; its attempt has `started_at` T0 + 6 s. The run state of `run success` has `ended_at` T0 + 7 s, and it is the last event. The store has no state of `on_failure.0`, and `STEP(on_failure.0).dir` does not exist. No run is active. *Checks:* CL1, CL3, CL5, CL9, CE1, CE3, CE4, CE5, CE6, CV2, CV3, 5.12.

**2. A run that fails runs `on_failure`, then `always`, after the steps are marked.** *Start, first form:* CHAINH. *Action:* `a` ends with code 1 at T0 + 5 s; `on_failure.0` ends with code 0 at T0 + 6 s; `always.0` ends with code 0 at T0 + 7 s; `end()`. *Expect:* `Ok(Failed)`. After the launch of `a` the events are `a running`, `a failed`, `b not_run`, the quartet of `on_failure.0`, `on_failure.0 success`, the quartet of `always.0`, `always.0 success`, `run failed`. The launch of `on_failure.0` has the `command` `echo bad` and `env` equal to `HENV(on_failure.0, failed, a)`; that of `always.0` has `env` equal to `HENV(always.0, failed, a)`. *Second form:* HOOKS with the same action. *Expect:* `Ok(Failed)`; the entries that were launched are `on_failure.0` and `always.0`, in that order; the store has no state of `on_success.0`. *Catches:* an engine that runs both hooks, or the hooks before the steps that are not run are marked. *Checks:* CL1, CL3, CE1, CV2, 200 N1.

**3. Entries are independent and keep their order.** *Start:* TWO; the stand-in launcher refuses every launch of `on_failure.1`. *Action:* `a` ends with code 1 at T0 + 5 s; `on_failure.0` ends with code 3 at T0 + 6 s; the wait of `always.0` ends with no result at T0 + 7 s; `always.1` ends with code 0 at T0 + 8 s; `end()`. *Expect:* `Ok(Failed)`. After `a failed` the events are exactly: the quartet of `on_failure.0`, `on_failure.0 failed`, `on_failure.1 waiting`, `on_failure.1 running`, `start on_failure.1`, `on_failure.1 failed`, the quartet of `always.0`, `always.0 lost`, the quartet of `always.1`, `always.1 success`, `run failed`. The last states:

| Entry | Status | Its one attempt |
| --- | --- | --- |
| `on_failure.0` | `failed` | `exit_code` 3, `reason` `exit_code`, `ended_at` T0 + 6 s |
| `on_failure.1` | `failed` | `reason` `start_failed`, `ended_at` equal to `started_at` (T0 + 6 s), a `detail` that is not empty, no `process`; the `invocation` of its `running` write stays |
| `always.0` | `lost` | `reason` `lost`, `detail` `DETAIL_NO_RESULT`, `ended_at` T0 + 7 s |
| `always.1` | `success` | `exit_code` 0, `ended_at` T0 + 8 s |

No state of an entry has a `retry_at`, and no event is named `… waiting_for_retry` or `… not_run` for an entry. The writes of the run state are `run running` and `run failed` and no other; `run failed` has `ended_at` T0 + 8 s. The launcher was called once for each of the four entries. *Catches:* an engine that stops the close at the first entry that fails; one that retries an entry; one that takes a lost hook for a lost step and writes `needs_attention`. *Checks:* CL5, CE6, CE7, CE8, CU3.

**4. A hook that fails does not change a run that succeeded.** *Start:* HOOKS. *Action:* `a` ends with code 0 at T0 + 5 s; `on_success.0` ends with code 1 at T0 + 6 s; `always.0` ends with code 0 at T0 + 7 s; `end()`. *Expect:* `Ok(Success)`; the last event is `run success`; `on_success.0` is `failed` with the reason `exit_code`; the launch of `always.0` has `env` equal to `HENV(always.0, success, "")`; the store has no state of `on_failure.0`. *Catches:* an engine that makes the run `failed`, or that starts `on_failure` because a hook failed. *Checks:* CE7, CL3.

**5. The settings of an entry.** *Start:* SET; the folder `<ROOT>/apps/jobs` exists; the provider has `TOKEN` = `tok-202-not-real`. *Action:* `a` ends with code 0 at T0 + 5 s; both entries end with code 0, at T0 + 6 s and T0 + 7 s; `end()`. *Expect:* `Ok(Success)`. The launch of `on_success.0` has `workdir` `<ROOT>/apps/jobs`, `timeout` `Some` of 90 s, `grace` 60 s, an `env` that is `HENV(on_success.0, success, "")` and `TOKEN` = `tok-202-not-real`, and the `mask` `["tok-202-not-real"]`. The provider was asked exactly once, for the space `demo` and the names `[TOKEN]`, and that `fetch` lies between `on_success.0 waiting` and the first `on_success.0 running`. The invocation in every write of `on_success.0` has the `workdir` `<ROOT>/apps/jobs` and an `env` equal to `HENV(on_success.0, success, "")`, without `TOKEN`. The launch of `on_success.1` has `timeout` `Some` of 60 s, `workdir` `<ROOT>/apps` and an empty `mask`. The text `tok-202-not-real` is in no document of any write of the run and not in the `Debug` text of a `StepLaunch`. *Checks:* CE5, CV3, SC1.

**6. An entry that cannot start.** *For every row:* the start of the row; `a` ends with code 0 at T0 + 5 s; `on_success.1` ends with code 0 at T0 + 6 s; `end()`. *Expect, for every row:* `Ok(Success)`; between `a success` and the quartet of `on_success.1` the events are those of the row; `on_success.0` is `failed` with one attempt that has `started_at` and `ended_at` T0 + 5 s, the reason `start_failed` and a `detail` that is not empty; `on_success.1` is `success`.

| Start | Events of `on_success.0` | And |
| --- | --- | --- |
| SET; no folder `<ROOT>/apps/jobs` | `on_success.0 waiting`, `on_success.0 failed` | No `fetch`; the state has no `invocation`; `OUT(on_success.0)` is no folder |
| SET; the folder exists; the provider refuses every call | `on_success.0 waiting`, `fetch`, `on_success.0 failed` | The state has no `invocation` |
| RESERVED_HOOK | `on_success.0 waiting`, `on_success.0 failed` | No `fetch`; the `detail` holds `PERO_X` |
| SET; the folder exists; the provider has `TOKEN` = `tok-202-not-real`; the launcher refuses every launch of `on_success.0` | `on_success.0 waiting`, `fetch`, `on_success.0 running`, `start on_success.0`, `on_success.0 failed` | The `invocation` of the `running` write stays, and the attempt has no `process` |

In the first three rows the launcher was never called for `on_success.0`, and no state `running` was written for it. *Catches:* an engine that skips the first state and fails at the output folder; one that stops the close after a start failure. *Checks:* CE4, CE5, CE8, 200 A6, 200 A7.

**7. A working directory below the source of the workflow.** *Start, first form:* SRC, accepted with the source root `<ROOT>/src`; the folder `<ROOT>/src/hooks` exists. *Action:* `a` ends with code 0 at T0 + 5 s; `on_success.0` ends with code 0 at T0 + 6 s; `end()`. *Expect:* the launch of `on_success.0` has the `workdir` `<ROOT>/src/hooks`; `Ok(Success)`. *Second form:* SRC, accepted without a source root. *Expect:* `on_success.0` is `failed` with the reason `start_failed`; the launcher was not called for it; `Ok(Success)`. *Checks:* CE5.

**8. The gate is asked for every entry, one at a time.** *Start:* HOOKS; the recording gate by hand. *Action:* `start_run`; the run and `a` are granted; `a` ends with code 0 at T0 + 5 s. The test sees that nothing follows `ask on_success.0`. It grants `on_success.0`; the entry ends with code 0 at T0 + 6 s. It sees that nothing follows `ask always.0`, grants it, and `always.0` ends with code 0 at T0 + 7 s; `end()`. *Expect:* `Ok(Success)`. After `a success` the events are `drop a`, `ask on_success.0`, and at the first look nothing more: no write of an entry. After the grant: `grant`, the quartet of `on_success.0`; after its end `on_success.0 success`, `drop on_success.0`, `ask always.0`, and at the second look nothing more. After the second grant: `grant`, the quartet of `always.0`, `always.0 success`, `drop always.0`, `run success`, `drop run`. The requests for `on_success.0` and `always.0` name the run, the key of the entry and no pool, and each was made once. *Catches:* an engine that asks for all entries at once, that writes the first state before it has the permit, or that gives the run permit back before the close. *Checks:* CE2, CE4, CG1, CG2, CL5, CL6.

**9. A write that the store refuses inside a close.** *Start:* HOOKS. *For every row:* the store is told to fail the write of the row once; `a` ends with code 0 at T0 + 5 s; every entry that is launched ends with code 0; `end()`.

| The refused write | `end()` | What was launched of the entries | The last event |
| --- | --- | --- | --- |
| `on_success.0 waiting` | `Err(RunError::WriteStepState)` with the key `on_success.0` | Nothing | The refused write |
| the first `on_success.0 running` | The same | Nothing | The refused write |
| `on_success.0 success` | The same | `on_success.0` | The refused write |
| `run success` | `Err(RunError::WriteRunState)` | `on_success.0`, `always.0` | The refused write |

In every row the run is still active, and the run state in the store is `running`. No event of `always.0` follows a refused write of `on_success.0`. *Checks:* CL7, 200 Z1, 200 Z2.

**10. Nothing to close.** *Start:* ONE; the recording gate at once; the recording history. *Action:* the action of 200 case 14: `a` ends with code 0 at T0 + 5 s; `end()`. A second form, in a fixture of its own: `a` ends with code 1. *Expect:* `Ok(Success)`, and in the second form `Ok(Failed)`. The writes and the launches are exactly `create`, `run running`, `a running`, `start a`, `a running`, then `a success` and `run success`, or `a failed` and `run failed`. The gate was asked twice, for the run and for `a`. The recording history got no query. The clock holds no pending sleep. *Catches:* an engine that reads the history for a workflow that has no notification, or that writes states of entries that do not exist. *Checks:* CL8, NF3, 5.12.

**11. The hooks wait for the last attempt of a step that is retried.** *Start:* RETRY. *Action:* attempt 1 of `a` ends with code 1 at T0 + 5 s. When the clock holds one pending sleep, the test sees that nothing follows `a waiting_for_retry`. It moves the clock to T0 + 35 s; attempt 2 of `a` ends with code 1 at T0 + 40 s; `on_failure.0` ends with code 0 at T0 + 41 s; `always.0` ends with code 0 at T0 + 42 s; `end()`. *Expect:* `Ok(Failed)`. No event of an entry comes before `a failed`. After `a failed`: the quartet of `on_failure.0`, `on_failure.0 success`, the quartet of `always.0`, `always.0 success`, `run failed`. The launcher was called once for `on_failure.0`, and its attempt has `started_at` T0 + 40 s. *Catches:* an engine that fires the failure hook at every failed attempt. *Checks:* CL1, 201 WT7.

**12. A run that comes to need attention: the close waits until nothing runs.** *Start:* PAIR. *Action:* `start_run`; both steps are launched; the wait of `a` ends with no result at T0 + 5 s. The test sees that nothing follows `run needs_attention`, and reads the store. `b` ends with code 0 at T0 + 9 s; `on_failure.0` ends with code 0 at T0 + 10 s; `notify_failed.0` ends with code 0 at T0 + 11 s; `end()`. *Expect:* `Ok(RunStatus::NeedsAttention)`. After the launches the events are `a lost`, `run needs_attention`; at the read the run is `needs_attention` in the store and no entry has a state. Then `b success`, the quartet of `on_failure.0`, `on_failure.0 success`, the quartet of `notify_failed.0`, `notify_failed.0 success`, and nothing more. The launch of `on_failure.0` has `env` equal to `HENV(on_failure.0, needs_attention, a)`, and its attempt has `started_at` T0 + 9 s; the launch of `notify_failed.0` has the `command` `echo nf` and `env` equal to `HENV(notify_failed.0, needs_attention, a)`. No event names `always.0`, and the store has no state of it. The writes of the run state are `run running` and `run needs_attention` and no other; the run is still active, and its state has no `ended_at`. *A second form:* the wait of `b` ends with no result as well, at T0 + 9 s. *Expect:* `b lost` in the place of `b success`; one write `run needs_attention`; the launcher was called once for `on_failure.0` and once for `notify_failed.0`. *Catches:* an engine that runs `always` on entering needs attention, that finishes the run, that starts the hook while `b` runs, or that runs the close once for every lost step. *Checks:* CL2, CL4, CL9, CV2, NF1, NF4, NF6.

**13. The failed step that a hook is told.** *Start:* THREE; the recording gate at once. *First form:* `a` ends with code 0 at T0 + 5 s; `b` ends with code 1 at T0 + 6 s; the wait of `c` ends with no result at T0 + 7 s; the wait of `on_failure.0` ends with no result at T0 + 8 s; `end()`. *Expect:* `Ok(NeedsAttention)`. After `c lost` and `run needs_attention` the gate was asked for `on_failure.0`, without a pool; the launch of `on_failure.0` has `env` equal to `HENV(on_failure.0, needs_attention, c)`; the entry is `lost`; the run state in the store is `needs_attention`. *Second form:* `a` ends with code 0, `b` with code 1 at T0 + 6 s and `c` with code 2 at T0 + 7 s; `on_failure.0` ends with code 0 at T0 + 8 s. *Expect:* `Ok(Failed)`; the launch of `on_failure.0` has `env` equal to `HENV(on_failure.0, failed, b)`. *Catches:* an engine that names the first failed step although a step is lost; one that makes no request to the gate for a run that needs attention. *Checks:* CV2, CG3, CE7, CU3.

**14. A run that needs attention and is broken has no close.** *Start:* PAIR; the store is told to fail the write `run needs_attention` once. *Action:* the wait of `a` ends with no result at T0 + 5 s; `b` ends with code 0 at T0 + 9 s; `end()`. *Expect:* `Err(RunError::WriteRunState)`. The last event is `b success`; no event names an entry; the launcher was called for `a` and `b` only. *Checks:* CL7.

## Acceptance cases, `engine_hooks`: the functions

**15. `notify_event`, `Health::of` and `NotifyEvent::list`.** *Action:* the calls. *Expect:* `notify_event` gives the six rows of NF4 and nothing else: `(None, Failing)` and `(Some(Ok), Failing)` give `Some(Failed)`; `(Some(Failing), Ok)` gives `Some(Recovered)`; `(Some(Failing), Failing)`, `(Some(Ok), Ok)` and `(None, Ok)` give `None`. `Health::of` gives `Some(Ok)` for `success`, `Some(Failing)` for `failed` and for `needs_attention`, and `None` for `queued`, `running` and `cancelled`. `NotifyEvent::Failed.list()` is `CommandList::NotifyFailed`, and `NotifyEvent::Recovered.list()` is `CommandList::NotifyRecovered`. `NOTIFY_LOOK_BACK` is 16. `NoHistory.list_runs` answers a query of the form of HS1 with `Ok` and a page that has no run, no `next`, `cut` false, no unlisted run and a `foreign` equal to `ForeignEntries::default()`. The text of `RunError::Unsettled` with the run `RID` and the key `on_success.0` is `the command on_success.0 of the run 2026-12-25T03-00-00Z_0007 left no result and its wrapper was not seen to end`. *Checks:* NF2, NF4, 4.3, 4.4, 4.6.

**16. `notify_commands`.** *Start:* the workflows as `pero_workflow::check_bytes` reads them; `DF` is the `Hook` with `run` `echo df` and the timeout 30 s, `DR` the one with `echo dr`. `nf` and `nr` stand for the entries of the workflow with `echo nf` and `echo nr`. *Expect:*

| Workflow | Event | `defaults` | Answer |
| --- | --- | --- | --- |
| ONE | `Failed` | `[DF]` | `[DF]` |
| ONE | `Failed` | `[]` | `[]` |
| NOTE | `Failed` | `[DF]` | `[nf, DF]` |
| NOTE | `Recovered` | `[DR]` | `[nr, DR]` |
| NOTE | `Failed` | `[]` | `[nf]` |
| REPLACE | `Failed` | `[DF]` | `[nf]` |
| REPLACE | `Recovered` | `[DR]` | `[]` |
| MUTE | `Failed` | `[DF]` | `[]` |
| MUTE | `Recovered` | `[DR]` | `[]` |

*Catches:* a list with the default commands first; a `replace` that is applied only to an event that the workflow names. *Checks:* NL2, NL3.

**17. `close_environment`.** *Start:* the run context of the fixture with `vars` `{REGION: eu}` and `params` `{day: 3}`; `RUN` and `STEP(on_failure.0)` of the fixture. *Action:* the call with the path `/usr/bin:/bin`, that context, `RUN`, `STEP(on_failure.0)`, the list `OnFailure`, the status `failed` and the step `a`. *Expect:* exactly fifteen variables: the nine that `step_environment` gives for these values (`PATH`, `PERO_RUN_ID`, `PERO_OUTPUT_DIR` = `OUT(on_failure.0)`, `PERO_INPUTS_DIR`, `PERO_INTERVAL_START`, `PERO_INTERVAL_END`, `PERO_CONTEXT_FILE`, `PERO_VAR_REGION` = `eu`, `PERO_PARAM_DAY` = `3`), each with the value of 200 V1, and `PERO_SPACE` = `demo`, `PERO_WORKFLOW` = `w`, `PERO_RUN_DIR` = `RUN.dir`, `PERO_EVENT` = `on_failure`, `PERO_RUN_STATUS` = `failed`, `PERO_FAILED_STEP` = `a`. With `None` for the step, `PERO_FAILED_STEP` is there with the empty text. `PERO_EVENT` is `on_success`, `on_failure`, `always`, `notify_failed` and `notify_recovered` for the five lists, and `PERO_RUN_STATUS` is `success`, `failed` and `needs_attention` for those three statuses. *Checks:* CV1.

## Acceptance cases, `engine_hooks`: the notifications

**18. The first failure notifies, after the hooks.** *Start:* ALL; no earlier run. *Action:* `a` ends with code 1 at T0 + 5 s; `on_failure.0`, `always.0` and `notify_failed.0` end with code 0 at T0 + 6 s, T0 + 7 s and T0 + 8 s; `end()`. *Expect:* `Ok(Failed)`. After `a failed` the events are the quartet and the end of `on_failure.0`, then of `always.0`, then of `notify_failed.0`, then `run failed`. The launch of `notify_failed.0` has the `command` `echo nf`, `timeout` `Some` of 60 s and `env` equal to `HENV(notify_failed.0, failed, a)`. The store has no state of `notify_recovered.0` and none of `on_success.0`. *Checks:* CL3, NF1, NF3, NF4, NF6.

**19. Which change of state fires.** *Start:* ALL; the recording history; the earlier runs of the row. *Action, for every row:* `a` ends with the code of the row at T0 + 5 s; every entry that is launched ends with code 0; `end()`. *Expect, for every row:* the hook of the verdict and `always.0` were launched, in that order; the notification entries that were launched are those of the row, after `always.0`; every query of the history has the scope `RunScope::Workflow` of `demo` and `w`, `active_only` false and `limit` 1, and the first has `after` = the address of `RID`.

| # | Earlier runs, newest first | `a` ends with | Notification entries | Queries |
| --- | --- | --- | --- | --- |
| 1 | none | 1 | `notify_failed.0` | 1 |
| 2 | `P(3600, success)` | 1 | `notify_failed.0` | 1 |
| 3 | `P(3600, failed)` | 1 | none | 1 |
| 4 | `P(3600, needs_attention)` | 1 | none | 1 |
| 5 | `P(3600, failed)` | 0 | `notify_recovered.0` | 1 |
| 6 | `P(3600, needs_attention)` | 0 | `notify_recovered.0` | 1 |
| 7 | `P(3600, success)` | 0 | none | 1 |
| 8 | none | 0 | none | 1 |
| 9 | `P(3600, cancelled)`, `P(7200, failed)` | 1 | none | 2 |
| 10 | `P(3600, cancelled)`, `P(7200, failed)` | 0 | `notify_recovered.0` | 2 |
| 11 | `P(3600, cancelled)`, `P(7200, success)` | 1 | `notify_failed.0` | 2 |
| 12 | `P(3600, running)`, `P(7200, failed)` | 0 | `notify_recovered.0` | 2 |
| 13 | `P(3600, queued)`, `P(7200, success)` | 0 | none | 2 |
| 14 | `P(3600, cancelled)` | 1 | `notify_failed.0` | not compared |
| 15 | `P(3600, cancelled)` | 0 | none | not compared |

In the rows with two queries the second has `after` = the `next` of the first answer. *Catches:* an engine that notifies at every failure; one that takes a cancelled run for a success or for a failure; one that silences the hooks with the notification; one that reads more than one run per page. *Checks:* NF2, NF4, NF5, NF7, HS1, HS2, HS3.

**20. Fail, fail, succeed, succeed, through the engine alone.** *Start:* NOTE. *Action:* four runs in one fixture, each started when the one before has ended. Run 1 is `RID`: `a` ends with code 1. Run 2 starts at T0 + 3600 s: `a` ends with code 1. Run 3 starts at T0 + 7200 s: `a` ends with code 0. Run 4 starts at T0 + 10800 s: `a` ends with code 0. Every entry that is launched ends with code 0. *Expect:* the answers are `Ok(Failed)`, `Ok(Failed)`, `Ok(Success)`, `Ok(Success)`. The launcher was called for exactly two entries: `notify_failed.0` of run 1, with the `command` `echo nf`, and `notify_recovered.0` of run 3, with the `command` `echo nr` and `PERO_RUN_STATUS` = `success`. The store has no state of an entry in run 2 and in run 4. *Catches:* a decision that does not rest on what the engine itself wrote for the run before. *Checks:* NF4, HS1, HS2.

**21. The default commands of the space extend the list.** *Start:* `Fixture::with_space_file(SPACE_N)`; NOTE. *First form:* no earlier run; `a` ends with code 1; both entries end with code 0. *Expect:* `Ok(Failed)`; the entries that were launched are `notify_failed.0` and `notify_failed.1`, in that order; the first has the `command` `echo nf` and `timeout` `Some` of 60 s, the second the `command` `echo df` and `timeout` `Some` of 30 s; both have `grace` 60 s, the `workdir` `<ROOT>/apps` and `PERO_EVENT` = `notify_failed`. *Second form:* `P(3600, failed)`; `a` ends with code 0. *Expect:* `Ok(Success)`; `notify_recovered.0` with `echo nr` and 60 s, then `notify_recovered.1` with `echo dr` and 30 s. *Catches:* the default commands first; the timeout of the workflow given to a default command. *Checks:* NL1, NL2, NL3, NL4, NF6.

**22. Replaced, muted, and a workflow without the block.** *Start:* `Fixture::with_space_file(SPACE_N)`; the recording history; the workflow and the earlier run of the row. *Action:* `a` ends with the code of the row; every entry that is launched ends with code 0; `end()`.

| # | Workflow | Earlier run | `a` ends with | Entries that were launched | Queries |
| --- | --- | --- | --- | --- | --- |
| 1 | REPLACE | none | 1 | `notify_failed.0` with `echo nf` and 60 s; no `notify_failed.1` | 1 |
| 2 | REPLACE | `P(3600, failed)` | 0 | none | 0 |
| 3 | MUTE | none | 1 | none | 0 |
| 4 | MUTE | `P(3600, failed)` | 0 | none | 0 |
| 5 | ONE | none | 1 | `notify_failed.0` with `echo df`, 30 s and the `workdir` `<ROOT>/apps` | 1 |
| 6 | ONE | none | 0 | none | 1 |

*Catches:* an engine that reads the history although the list that could run is empty; one that runs the default `recovered` command for a workflow that replaced the defaults. *Checks:* NL2, NF3, NF5, NL4.

**23. A default command runs in the space of the run.** *Start:* `Fixture::with_space_file(SPACE_S)`; ONE; the provider has `HOOK_TOKEN` = `hook-202-not-real`. *First form:* the workflow is accepted with the source root `<ROOT>/src`, and the folder `<ROOT>/src/ops` exists; `a` ends with code 1; `notify_failed.0` ends with code 0. *Expect:* `Ok(Failed)`; the launch of `notify_failed.0` has the `workdir` `<ROOT>/src/ops`, `timeout` `Some` of 45 s, an `env` that is `HENV(notify_failed.0, failed, a)` and `HOOK_TOKEN` = `hook-202-not-real`, and the `mask` `["hook-202-not-real"]`; the provider was asked once, for the space `demo` and `[HOOK_TOKEN]`; the value is in no document of a write. *Second form:* the workflow is accepted without a source root. *Expect:* `Ok(Failed)`; `notify_failed.0` is `failed` with the reason `start_failed`; the launcher was not called for it; the provider was not asked. *Checks:* NL4, CE5, SC1.

**24. A notification command that fails.** *Start:* `Fixture::with_space_file(SPACE_N)`; NOTE. *Action:* run 1 is `RID`: `a` ends with code 1; `notify_failed.0` ends with code 7; `notify_failed.1` ends with code 0. Run 2 starts at T0 + 3600 s: `a` ends with code 1. *Expect:* run 1 answers `Ok(Failed)`; `notify_failed.0` is `failed` with `exit_code` 7, and `notify_failed.1` was launched after it and is `success`. Run 2 answers `Ok(Failed)`, and the launcher was called for no entry of it. *Catches:* an engine that stops the list at a failed command; one that notifies again because the command of the run before failed. *Checks:* CE7, CE8, NF4.

**25. A history that fails, and no history.** *First form:* ALL; the recording history, told to fail its next call; `P(3600, failed)`; `a` ends with code 1. *Expect:* `Ok(Failed)`; `notify_failed.0` was launched; the history got one query. *Second form:* the same with `a` ending with code 0. *Expect:* `Ok(Success)`; no notification entry was launched. *Third form:* ALL; an engine without a history; `P(3600, failed)`; `a` ends with code 1. *Expect:* `notify_failed.0` was launched. *Fourth form:* the same with `a` ending with code 0. *Expect:* no notification entry was launched. *Checks:* HS5, HS6.

**26. The look-back has a bound.** *Start:* NOTE; the recording history; sixteen earlier runs `P(60 × k, cancelled)` for k from 1 to 16, and `P(3600, failed)`. *Action:* `a` ends with code 1; `end()`. *Expect:* `notify_failed.0` was launched; the history got exactly sixteen queries. *Second form:* fifteen cancelled runs, k from 1 to 15, and `P(3600, failed)`. *Expect:* no notification entry was launched; sixteen queries. *Checks:* HS3, HS4.

**27. The history is read after the hooks.** *Start:* ALL; the recording gate by hand; the recording history; no earlier run. *Action:* the run and `a` are granted; `a` ends with code 1 at T0 + 5 s; `on_failure.0` is granted and ends with code 0. The test waits for `ask always.0` and reads the number of queries. It grants `always.0`, which ends with code 0, waits for `ask notify_failed.0` and reads the number again. It grants `notify_failed.0`, which ends with code 0; `end()`. *Expect:* 0 at the first reading and 1 at the second; `Ok(Failed)`, and the history got one query in all. *Catches:* an engine that looks back before the hooks, or once for every notification entry. *Checks:* NF5.

**28. Needs attention is silenced like a failure.** *Start:* PAIR; `P(3600, failed)`. *Action:* the action of case 12 up to the end of `on_failure.0`; `end()`. *Expect:* `Ok(NeedsAttention)`; `on_failure.0` was launched; no notification entry was launched, and nothing follows `on_failure.0 success`. *Checks:* NF1, NF4, NF7.

## Acceptance cases, `engine_hooks_real`

The fixture is that of `engine_core_real` (`Real`), with the `FileStore` of the fixture as the history of the engine. A log is read through the store, by the key of the entry and the number of the attempt. Both clocks show T0 unless a case moves one.

The workflows, after `HEAD`:

```yaml
# REAL_HOOKS
steps:
  - id: a
    run: echo a > "$PERO_OUTPUT_DIR/data"
on_success:
  - run: echo "$PERO_EVENT $PERO_RUN_STATUS $PERO_SPACE $PERO_WORKFLOW [$PERO_FAILED_STEP]"; echo "$PERO_RUN_DIR"; cat "$PERO_INPUTS_DIR/a/output/data"
always:
  - run: echo "$PERO_EVENT" > "$PERO_OUTPUT_DIR/seen"
```

```yaml
# REAL_FAIL
steps:
  - id: a
    run: exit 1
on_success:
  - run: echo never
on_failure:
  - secrets: [TOKEN]
    run: echo "bad $PERO_FAILED_STEP $TOKEN"; exit 3
  - run: echo "$PERO_EVENT $PERO_RUN_STATUS"
always:
  - run: echo end
```

```yaml
# REAL_NOTE
steps:
  - id: a
    run: test "$PERO_PARAM_OK" = yes
params:
  ok: {type: string, default: "yes"}
```

The space file `SPACE_REAL`:

```toml
[[notify.failed]]
run = 'echo "$PERO_EVENT $PERO_RUN_STATUS $PERO_SPACE $PERO_WORKFLOW [$PERO_FAILED_STEP]"'
timeout = "30s"

[[notify.recovered]]
run = 'echo "$PERO_EVENT $PERO_RUN_STATUS [$PERO_FAILED_STEP]"'
timeout = "30s"
```

**29. Hooks run as commands.** *Start:* REAL_HOOKS. *Action:* the run is started and awaited to its end. *Expect:* `Ok(Success)`. `on_success.0` is `success` with one attempt that has a process and `exit_code` 0; the store has the result of that attempt, with the key `on_success.0` and the attempt 1; its log has exactly the three lines `on_success success demo w []`, the text of `RUN.dir`, and `a`. `always.0` is `success`, and the file `seen` in `OUT(always.0)` holds `always` and a line feed. No run is active. *Checks:* CE5, CE6, CV1, CV2.

**30. A hook that fails, the entry after it, and a masked secret.** *Start:* REAL_FAIL; the provider has `TOKEN` = `tok-202-not-real`. *Action:* the run is started and awaited to its end. *Expect:* `Ok(Failed)`. The store has no state of `on_success.0`. `on_failure.0` is `failed` with `exit_code` 3 and the reason `exit_code`; its log has one line, which starts with `bad a ` and does not hold `tok-202-not-real`. `on_failure.1` is `success` with the log line `on_failure failed`. `always.0` is `success` with the log line `end`. No file below `RUN.dir` holds the bytes of `tok-202-not-real`. *Checks:* CE7, CE8, CV2, SC1.

**31. The default notification of a space: fired, silenced, recovered.** *Start:* `Real::with_space_file(REAL_NOTE, SPACE_REAL)`. *Action:* four runs, each started when the one before has ended, the clock of the engine moved to T0 + 3600 s, T0 + 7200 s and T0 + 10800 s before the second, the third and the fourth start. Run 1 and run 2 get the parameter `ok` = `no`; run 3 and run 4 get no parameter. *Expect:* the answers are `Ok(Failed)`, `Ok(Failed)`, `Ok(Success)`, `Ok(Success)`. In run 1 `notify_failed.0` is `success`, and its log has the one line `notify_failed failed demo w [a]`. Run 2 has no state of `notify_failed.0`. In run 3 `notify_recovered.0` is `success`, with the one log line `notify_recovered success []`. Run 4 has no state of an entry. *Checks:* NF4, NL1, NL4, HS1, HS2.

## Unit cases

**32. An entry whose wait fails.** With a launcher of the unit tests whose wait for an entry answers with an error. *First form:* HOOKS; `a` succeeds; the wait of `on_success.0` fails and no result is there. *Expect:* the entry is written `lost`; `end()` is `Err(RunError::Unsettled)` with the key `on_success.0`; `always.0` is not started; no finished state is written; the run is still active. *Second form:* the same, with a result with code 0 in place. *Expect:* `on_success.0` is `success`, `always.0` runs, `Ok(Success)`. *Third form:* PAIR; `a` is lost; `b` succeeds; the wait of `on_failure.0` fails and no result is there. *Expect:* the entry is `lost`; `notify_failed.0` is started all the same; `Ok(NeedsAttention)`. *Checks:* CU1, CU2, 200 E1.

**33. An entry without a timeout.** With a workflow value that no check has seen, through `Engine::create`: no `defaults.timeout`, and the first of two `on_success` entries without a timeout of its own. *Expect:* that entry is `failed` with the reason `start_failed` and a `detail` that names its key; the launcher is not called for it; the second entry starts. *Checks:* CE5.

**34. The pages of the look-back.** With a history that answers from a script and records its queries. *Expect:* a page without a run that has a `next` is followed by a query with `after` = that address, whether or not it was cut; so is a page whose run has no `Health`; a page that names an unlisted run and no run is passed over in the same way; a page without a run and without a `next` ends the look-back with `None`, after one query; an error ends it with `None`; and no look-back makes more than `NOTIFY_LOOK_BACK` queries. *Checks:* HS2, HS3, HS4, HS5.

**35. The failed step.** From step states alone. *Expect:* the first lost step in the order of the file, also when a failed step stands before it; the first failed step when none is lost; `None` when there is neither, whatever the other statuses are. *Checks:* CV2.

**36. The lines of the log.** *Expect:* one line at `warn` for an attempt of an entry that ends with a reason, with the run, the key, the number and the reason; one at `info` when a notification fires, with the event and the number of commands; one at `warn` for a look-back that ends by HS4 or HS5. No line holds a command text, a value of a variable or a `detail`. *Checks:* CI1, CI2, CI3.

**37. The end of an entry.** *Expect:* the result of an entry is read once, also when its wait failed; a `log_stop` of its result is recorded in the attempt; the permit of an entry is dropped after the last write of a start that failed. *Checks:* CE6, 200 E2.

## Reading cases

**38.** Outside its tests the crate touches the file system in the two places of 200 Y3 and nowhere else; the read of the history goes through `HistoryStore::list_runs`. *Checks:* CD1, CD4.

**39.** The close starts no task and no thread of its own, sets no timer, awaits no sleep and calls no `StopFn`; the one blocking call is the lookup of the working directory. *Checks:* CD2, CL6.

**40.** The default commands are read through `Space::notify_failed()` and `Space::notify_recovered()` only; the crate names no `Config` and reads no setting; nothing of an answer of the history is kept beyond the look-back. *Checks:* NL5, CD3, CD4.

**41.** A secret value of an entry is held only between the answer of the provider and the call of the launcher, and no log line is built from a `StepLaunch`, an environment or a `detail`. *Checks:* SC2, CI3.

**42.** No bound of `S`, `P`, `L` or `G` is wider than on main; `StepLauncher`, `StartedAttempt` and `Gate` have no new method; `Engine::new` has the signature of 200. *Checks:* 4.2; 200, section 8, rules 1 and 2.

## Command cases

**43.** `cargo test -p pero-engine --lib` passes.

**44.** `cargo test -p pero-acceptance --test engine_hooks` passes.

**45.** `cargo test -p pero-acceptance --test engine_core --test engine_retries` passes, and `git diff --exit-code main -- tests/acceptance/tests/engine_core tests/acceptance/tests/engine_core_real tests/acceptance/tests/engine_retries tests/acceptance/tests/engine_retries_real tests/acceptance/src tests/acceptance/Cargo.toml` shows nothing. *Checks:* TK2, 5.12.

**46.** `cargo test -p pero-acceptance --test engine_hooks_real --test engine_core_real --test engine_retries_real` passes, with a time limit of ten minutes at least and never interrupted; afterwards `pgrep -fl "pero wrapper"` finds nothing that the session started. *Checks:* TK9.

**47.** `git diff --exit-code main -- crates/pero-engine/Cargo.toml Cargo.lock` shows nothing. *Checks:* section 11.

**48.** `scripts/check.sh` passes.
