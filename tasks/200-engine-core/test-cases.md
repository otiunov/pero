# 200-engine-core: test cases

Design iteration 2. The statements are those of `spec.md`, section 5 (R, O, A, V, W, S, E, N, L, F, T, G, Z, I, Y), section 4 (P) and section 9 (H, Q).

The cases 1 to 90 keep the numbers of iteration 1, which design review 1 cites. The cases 91 to 98 are new in iteration 2 and stand at the end of their kind. Changed in iteration 2: the workflow texts, which are now written out in full; the names of the gate events; and the cases 4, 11, 13, 15, 16, 35 to 37, 39, 49 to 51, 56, 58, 60, 61, 67, 72 and 86 to 88.

## Kinds

| Kind | Who writes or runs it | Where | Cases |
| --- | --- | --- | --- |
| **acceptance** | The acceptance test author, from the specification alone; frozen | `tests/acceptance/tests/engine_core/` | 1 to 64, 91 to 96 |
| **acceptance, real** | The same | `tests/acceptance/tests/engine_core_real/` | 65 to 72 |
| **unit** | The developer | `crates/pero-engine/src/` | 73 to 82, 97 |
| **reading** | The code reviewer, by reading the code | | 83 to 85, 98 |
| **command** | The integration tester, by running a command | | 86 to 90 |

A case that cannot run where it must run fails, or writes a line that starts with `did not run` to standard error; the command case 86 looks for such lines. No case passes by counting cases.

A test never matches an error enum of the engine exhaustively: it uses `matches!` or `let … else`, so that a variant which a later task adds breaks no frozen test (`spec.md`, 4.6).

The acceptance tests are written after `032-contracts-run-source-root` is merged (`spec.md`, 11.2). “The run's document” in a case is the document that 032 gives the member `source_root` to, the run context or the run state, read through the store.

## The fixture of `engine_core`

Every acceptance case starts from this unless it says otherwise.

- `ROOT` is the canonical path of a temporary folder, with the folders `ROOT/spaces/demo` and `ROOT/apps`.
- The configuration is `Config::load(None, …)` with `PERO_DAEMON_SPACES_ROOT = ROOT/spaces`, `PERO_DAEMON_APPS_ROOT = ROOT/apps`, `PERO_DAEMON_DATA_ROOT = ROOT/data` and `PERO_DAEMON_PATH = /usr/bin:/bin`; the spaces are `Spaces::load` of it. So the space is `demo`, with no variable.
- The store is the recording store of 9.3 around `FileStore::new(ROOT/data)`. The workflow text of the case is accepted as version 1 of the workflow `w` of `demo`: `accepted_at` T0, `accepted_by` the daemon, `through` reload, no source root, no source file.
- The clock is `ManualClock::new(T0)`, T0 = `2026-12-25T03:00:00.000Z`.
- The engine is `Engine::new(store, spaces, provider, launcher, clock, EngineSettings::new("/usr/bin:/bin", "testhost"))` with the stand-ins of 9.3. The launcher gives every attempt the process `{ "pid": 2147483647, "start": "stand-in" }`. The gate is `Unlimited` unless the case names the recording gate.
- The start is `RunStart::manual(demo, w, Actor::User { name: "alice" }, Interval::new(T0 − 1 day, T0), 7)`. Its run id is `RID` = `2026-12-25T03-00-00Z_0007`.
- `RUN` is `run_files` of the run, `STEP(x)` is `step_files` of the step `x`, `ATT(x)` is `attempt_files` of its attempt 1, and `HASH` is the text of `ContentHash::of` of the workflow text.
- “`x` ends with E at T0 + n s” means: the test sets the clock to T0 + n s, the stand-in writes the result `{ format: 1, run_id: RID, step: x, attempt: 1, started_at: T0, ended_at: T0 + n s, exit: E }` to `ATT(x).result_file` and ends the wait of `x`. A `stop` or a `log_stop` is in the result only when the case names it.
- A document is compared as the value of its type. A JSON text below is that value in compact form; a member that the text does not show is absent. So every document of a case without a source root has no member `source_root`, whichever document 032 gives it to. The number of `format` in a text is that of main `40cd2fb`; a test takes it from the constant of the type.
- Every await of a test is inside `within` (H2). At the end of every case the list of events holds no call of a `StopFn` (Y2).

The events of the list are written like this: `create` (`create_run`), `run S` (a write of the run state with the status S), `x S` (a write of the state of the step `x` with the status S), `start x` (the launcher is called for `x`), `fetch` (the provider is called), and for the recording gate `ask run` and `ask x` (a request), `grant` (the request named before it got its permit), `drop x` (the permit of the step `x` was dropped), `drop run` (the run permit was dropped) and `drop ask x` (a request for `x` was dropped before it got a permit).

The recording gate has two modes (9.3), and a case names one: *by hand*, where a request waits until the test grants it, and *at once*, where every request gets its permit when it is first polled, so that `ask …` is directly followed by `grant`.

`ENV(x)` is this map, the environment of the step `x` in the fixture:

```
PATH=/usr/bin:/bin
PERO_CONTEXT_FILE=<RUN.context_file>
PERO_INPUTS_DIR=<RUN.steps_dir>
PERO_INTERVAL_END=2026-12-25T03:00:00.000Z
PERO_INTERVAL_START=2026-12-24T03:00:00.000Z
PERO_OUTPUT_DIR=<STEP(x).output_dir>
PERO_RUN_ID=2026-12-25T03-00-00Z_0007
```

## The workflows

Every workflow text of this file is `HEAD` followed by the text that the table or the case gives, with a line feed at the end of every line. `HEAD` is these three lines:

```yaml
format: 1
name: w
defaults: {timeout: 1m}
```

Every text below was run through `pero_workflow::check_bytes` of main `40cd2fb` in a scratch copy, and passes; the text of case 4 fails, as the case expects (`notes.md`, iteration 2). The format has no `grace` in `defaults`: the grace is a member of a step, and a step without one has 60 s.

**ONE**

```yaml
steps:
  - {id: a, run: echo a}
```

**PAR**

```yaml
steps:
  - {id: a, run: echo a}
  - {id: b, run: echo b}
  - {id: c, run: echo c}
```

**CHAIN**

```yaml
steps:
  - {id: a, run: echo a}
  - {id: b, run: echo b, needs: [a]}
  - {id: c, run: echo c, needs: [b]}
```

**DIAMOND**

```yaml
steps:
  - {id: a, run: echo a}
  - {id: b, run: echo b, needs: [a]}
  - {id: c, run: echo c}
  - {id: d, run: echo d, needs: [b, c]}
```

**JOIN**

```yaml
steps:
  - {id: a, run: echo a}
  - {id: b, run: echo b}
  - {id: c, run: echo c, needs: [a, b]}
```

**FORK**

```yaml
steps:
  - {id: a, run: echo a}
  - {id: b, run: echo b}
  - {id: c, run: echo c, needs: [b]}
```

**PARAMS**

```yaml
params:
  region: {type: string, default: eu}
  limit: {type: number, default: 3}
  full: {type: bool, default: false}
steps:
  - {id: a, run: echo a}
```

**SECRET**

```yaml
steps:
  - {id: a, run: echo a, secrets: [TOKEN, API_KEY]}
  - {id: b, run: echo b}
```

**POOL**

```yaml
steps:
  - {id: a, run: echo a, pool: db}
  - {id: b, run: echo b}
  - {id: c, run: echo c}
```

**LIMITS**

```yaml
steps:
  - {id: a, run: echo a, timeout: 5m, grace: 10s}
  - {id: b, run: echo b}
```

**RESERVED**

```yaml
steps:
  - {id: a, run: echo a, secrets: [TOKEN, PERO_RUN_ID, PATH]}
```

**TEXT.** The command is in double quotes, and `\t` is the two characters of the YAML escape, which the reader turns into a tab.

```yaml
steps:
  - id: a
    run: "printf 'a\tb'; echo ü"
```

**WD(x)**, for a working directory `x`. The cases use `nope`, `jobs/export`, `./scripts`, `locked/x` and `./s`.

```yaml
steps:
  - {id: a, run: echo a, workdir: x}
  - {id: b, run: echo b, needs: [a]}
```

No acceptance workflow has `retries`, `check`, a hook, `notify` or `safe_to_restart`, and no space of a case has default notifications: 201 to 203 change what such a workflow does.

## Acceptance cases, `engine_core`

### Creating a run

**1. A run is created.** *Start:* ONE. *Action:* `start_run`; nothing is awaited afterwards. *Expect:* `Ok`. The events are exactly `create`. `summary()` equals `RunSummary::new` of the two documents below, and its status is `queued`; `run_ref()` names `demo`, `w` and `RID`. The store holds:

- the run state `{"format":1,"run_id":"2026-12-25T03-00-00Z_0007","space":"demo","workflow":"w","status":"queued","started_at":"2026-12-25T03:00:00.000Z","requests":[]}`;
- the context `{"format":1,"run_id":"2026-12-25T03-00-00Z_0007","space":"demo","workflow":"w","workflow_version":1,"workflow_hash":"<HASH>","trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"alice"},"started_at":"2026-12-25T03:00:00.000Z","interval":{"start":"2026-12-24T03:00:00.000Z","end":"2026-12-25T03:00:00.000Z"},"run_attempt":1,"params":{},"overridden":[],"vars":{}}`;
- the one step state `{"format":1,"run_id":"2026-12-25T03-00-00Z_0007","step":"a","status":"waiting","attempts":[]}`;
- `workflow_copy(context)` equal to the bytes of ONE; `active_runs()` equal to the one run.

The file `RUN.context_file` holds the bytes of `to_json()` of that context. *Checks:* R3, R5 to R9, V6.

**2. An unknown space.** *Start:* ONE. *Action:* `start_run` for the space `other`. *Expect:* `StartRunError::UnknownSpace { space: other }`; no event; the tree below `ROOT/data` is as before. *Checks:* R1, R10.

**3. No accepted version.** *Start:* nothing is accepted. *Action:* `start_run`. *Expect:* `StartRunError::NoWorkflow { space: demo, workflow: w }`; no event. *Checks:* R2, R10.

**4. An accepted copy that is not valid.** *Start:* the accepted text is `HEAD` and the line `steps: []`. *Action:* `start_run`. *Expect:* `StartRunError::Workflow` with `version` 1 and a `source` whose text equals that of the error of `check_bytes(text).result`, which is `fault 1 of 1: the workflow has no steps`; no event. *Checks:* R3, R10.

**5. Parameters take their defaults.** *Start:* PARAMS. *Action:* `start_run` without `params`. *Expect:* the context has `"params":{"full":false,"limit":3,"region":"eu"}` and `"overridden":[]`. *Checks:* R5.

**6. Parameters that the caller gave.** *Start:* PARAMS. *Action:* `start_run` with `region` = the text `us` and `limit` = the number `2.5`. *Expect:* `"params":{"full":false,"limit":2.5,"region":"us"}` and `"overridden":["limit","region"]`. *Checks:* R4, R5.

**7. A parameter that the workflow does not have.** *Start:* PARAMS. *Action:* `start_run` with `zzz` = `1`, `aaa` = `1` and `region` = the number `5`. *Expect:* `StartRunError::UnknownParam { workflow: w, name: aaa }`; no event. *Checks:* R4, R10.

**8. A value of the wrong type.** *Start:* PARAMS. *Action:* `start_run` with `limit` = the text `many`. *Expect:* `StartRunError::ParamValue { workflow: w, name: limit, .. }` whose source has the text of `check_value` of that parameter for that value; no event. *Checks:* R4.

**9. A text with a NUL.** *Start:* PARAMS. *Action:* `start_run` with `region` = the three characters `a`, U+0000, `b`. *Expect:* `StartRunError::ParamNul { workflow: w, name: region }`; no event. *Checks:* R4.

**10. A run of the schedule.** *Start:* ONE. *Action:* `start_run(RunStart::scheduled(demo, w, T0, Interval::new(T0 − 1 day, T0), 7))`. *Expect:* the context has `"trigger":{"kind":"schedule","scheduled_for":"2026-12-25T03:00:00.000Z"}` and `"started_by":{"kind":"daemon"}`; every other member is as in case 1. *Checks:* R5.

**11. A run id that is taken.** *Start:* ONE; the recording gate, by hand, which the test never grants. *Action:* `start_run` twice with the entropy 7, the clock at T0. *Expect:* the ids are `2026-12-25T03-00-00Z_0007` and `2026-12-25T03-00-00Z_0008`; both runs are `queued`; the events that are calls of the store are `create` three times, of which the second failed. *Checks:* R7, R9.

**12. No free run id.** *Start:* as case 11. *Action:* `start_run` 17 times with the entropy 7. *Expect:* the first 16 succeed, the last id being `2026-12-25T03-00-00Z_000m`; the 17th is `StartRunError::IdsTaken { space: demo, workflow: w, tried: 16 }`, and `RUN_ID_TRIES` is 16. *Checks:* R7.

**13. The store refuses the creation.** *Start:* ONE; the store fails `create_run`; the recording gate, at once. *Action:* `start_run`. *Expect:* `StartRunError::Create` whose source is `CreateRunError::ContextMismatch`; the events are `create`; the gate is never asked. *Checks:* R7, R8.

### One run

**14. One step that succeeds.** *Start:* ONE. *Action:* `start_run`; when the launcher has been called, `a` ends with `exited`, code 0, at T0 + 5 s; `end()`. *Expect:* `Ok(RunStatus::Success)`. The events are exactly `create`, `run running`, `a running`, `start a`, `a running`, `a success`, `run success`. The documents of the four writes after `create` whose text matters:

- `a running`, the first: `{"format":1,"run_id":"2026-12-25T03-00-00Z_0007","step":"a","status":"running","invocation":{"command":"echo a","workdir":"<ROOT>/apps","machine":"testhost","env":<ENV(a)>},"attempts":[{"number":1,"started_at":"2026-12-25T03:00:00.000Z"}]}`;
- `a running`, the second: the same with `"process":{"pid":2147483647,"start":"stand-in"}` in the attempt;
- `a success`: status `success`, the same invocation, and the attempt `{"number":1,"started_at":"2026-12-25T03:00:00.000Z","ended_at":"2026-12-25T03:00:05.000Z","exit_code":0,"process":{"pid":2147483647,"start":"stand-in"}}`;
- `run success`: `{"format":1,"run_id":"2026-12-25T03-00-00Z_0007","space":"demo","workflow":"w","status":"success","started_at":"2026-12-25T03:00:00.000Z","ended_at":"2026-12-25T03:00:05.000Z","requests":[]}`.

Afterwards `active_runs()` is empty, and the bytes of `RUN.context_file` are those of case 1. *Checks:* O1, A1, A4 to A6, E1 to E3, E6, F1 to F3, T2, V6.

**15. What the launcher gets.** *Start:* ONE. *Action:* as case 14, up to the call of the launcher. *Expect:* the `StepLaunch` has `run_id` RID, `step` `a`, `attempt` 1, `command` `echo a`, `workdir` `<ROOT>/apps`, which is what `resolve_workdir(None, apps_roots, None)` answers, `env` equal to `ENV(a)`, `timeout` `Some` of 60 s, `grace` 60 s, `result_file` `ATT(a).result_file`, `log_file` `ATT(a).log_file`, and an empty `mask`. At the moment of the call the store held the first `a running` of case 14, and `STEP(a).output_dir` was a folder. *Checks:* A2 to A5, V1, V4, W1, W3, W4.

**16. The timeout and the grace of a step.** *Start:* LIMITS. *Action:* `start_run`, until both steps are launched. *Expect:* the launch of `a` has `timeout` `Some` of 300 s and `grace` 10 s, both from the step; that of `b` has `timeout` `Some` of 60 s, from `defaults`, and `grace` 60 s, the default of the format. *Checks:* A4.

**17. Steps without a dependency run together, in the order of the file.** *Start:* PAR. *Action:* `start_run`, until three launches are recorded; no attempt has ended. *Expect:* the events after `run running` are `a running`, `start a`, `a running`, `b running`, `start b`, `b running`, `c running`, `start c`, `c running`. Then `c`, `a`, `b` end in that order with code 0: `end()` is `Ok(Success)`. *Checks:* O3, O5, O6.

**18. A step starts when what it needs has succeeded.** *Start:* DIAMOND. *Action:* `start_run`; `a` and `c` are launched; `c` ends with code 0; then `a`; then `b`; then `d`. *Expect:* after the end of `c` no launch follows; after the end of `a` the launch of `b` follows; after the end of `b` the launch of `d`. The launches are `a`, `c`, `b`, `d`. `end()` is `Ok(Success)`. *Checks:* O2, O7, O8.

**19. A failed step, and what is not run.** *Start:* DIAMOND. *Action:* `start_run`; `a` ends with `exited`, code 3, at T0 + 5 s; then `c` ends with code 0 at T0 + 6 s. *Expect:* the events after the launches are `a failed`, `b not_run`, `d not_run`, `c success`, `run failed`. The attempt of `a` is `{"number":1,"started_at":"2026-12-25T03:00:00.000Z","ended_at":"2026-12-25T03:00:05.000Z","exit_code":3,"reason":"exit_code","process":{…}}`. The states of `b` and `d` are `{"format":1,"run_id":"…","step":"b","status":"not_run","not_run":{"kind":"step_failed","step":"a"},"attempts":[]}` and the same for `d`. The run state has `failed` and `ended_at` T0 + 6 s. There are two launches. `end()` is `Ok(RunStatus::Failed)`; `active_runs()` is empty. *Checks:* E3, N1, N3, N4, F1, F2.

**20. Not run through other steps.** *Start:* CHAIN. *Action:* `a` ends with code 1. *Expect:* `b` and `c` are `not_run` and both name `a`; one launch; `Ok(Failed)`. *Checks:* N1.

**21. Two failed steps.** *Start:* JOIN. *Action:* `a` ends with code 1; then `b` ends with code 1. *Expect:* `c` is written once, after `a failed`, and names `a`; after `b failed` no write of `c` follows. *Checks:* N1, N2.

### How an attempt ends

Each case starts from ONE and ends `a` at T0 + 5 s with the result named. The expected attempt has `number`, `started_at`, `ended_at` T0 + 5 s and `process` as in case 14, and the members named; the step has the status named.

| # | The result | The attempt | Step | Checks |
| --- | --- | --- | --- | --- |
| 22 | `signaled`, signal 9 | `signal: 9`, `reason: signal` | `failed` | E3 |
| 23 | `not_started`, error `No such file or directory (os error 2)` | `reason: start_failed`, `detail` that text | `failed` | E3 |
| 24 | `not_started`, error `bad`, a line feed, `line` | `reason: start_failed`, `detail` `bad`, U+FFFD, `line` | `failed` | E3 |
| 25 | `exited`, code 0, `stop: timeout` | `exit_code: 0`, `reason: timeout` | `failed` | E3 |
| 26 | `signaled`, signal 15, `stop: requested` | `signal: 15`, `reason: stopped` | `failed` | E3 |
| 27 | `exited`, code 7, `stop: timeout` | `exit_code: 7`, `reason: timeout` | `failed` | E3 |

In each of them the run ends as `failed`.

### A lost attempt

**28. The wrapper ends without a result.** *Start:* CHAIN. *Action:* the clock is set to T0 + 5 s and the wait of `a` ends with no result file; `end()`. *Expect:* `Ok(RunStatus::NeedsAttention)`. The events after the launch are `a lost`, `run needs_attention`, and nothing more. The attempt of `a` is `{"number":1,"started_at":"2026-12-25T03:00:00.000Z","ended_at":"2026-12-25T03:00:05.000Z","reason":"lost","detail":"the process is gone and left no result","process":{…}}`. The run state is `needs_attention` without `ended_at`. `b` and `c` are `waiting`. `active_runs()` still holds the run. One launch. *Checks:* E4, L1, L2, L5, T2.

**29. A lost attempt while another runs.** *Start:* DIAMOND. *Action:* `a` and `c` are launched; the wait of `a` ends with no result at T0 + 5 s; the test reads the store; then `c` ends with code 0 at T0 + 9 s; `end()`. *Expect:* at the read the run is `needs_attention` and `c` is `running`. The events after the launches are `a lost`, `run needs_attention`, `c success`. `b` and `d` are `waiting`; two launches; `Ok(NeedsAttention)`, which `end()` gives only after `c success`. *Checks:* L1 to L3, L5.

**30. A result that does not read.** *Start:* ONE. *Action:* the file `ATT(a).result_file` gets the bytes `{"format":1,`; the wait ends at T0 + 5 s. *Expect:* `a` is `lost`; the `detail` is `DETAIL_BAD_RESULT` followed by `error_line` of the error that `step_result` of the store gives for that attempt; the run is `needs_attention`. *Checks:* E4, T6.

**31. A result of another attempt.** *Start:* ONE. *Action:* the result file of `a` holds a result that is whole and names `attempt: 2`. *Expect:* as case 30, with the error that the store gives. *Checks:* E4.

**32. A result with a member that is not known.** *Start:* ONE. *Action:* the result file of `a` holds the JSON of a result with `exited`, code 0, and one more member `"later": true`. *Expect:* `a` is `lost`, not `success`. *Checks:* E4, T6.

### Attempts that do not start

**33. A working directory that does not exist.** *Start:* WD(`nope`). *Action:* `start_run`; `end()`. *Expect:* `Ok(Failed)`. The events are `create`, `run running`, `a failed`, `b not_run`, `run failed`: no `a running`, no `start`, no `fetch`. The state of `a` is `{"format":1,"run_id":"…","step":"a","status":"failed","attempts":[{"number":1,"started_at":"2026-12-25T03:00:00.000Z","ended_at":"2026-12-25T03:00:00.000Z","reason":"start_failed","detail":"<D>"}]}`, where D is `error_line(&StepStartError::Workdir(e))` and `e` the error of `resolve_workdir(Some("nope"), apps_roots, None)`. D starts with `cannot find the working directory: `. *Checks:* A2, A7, W5, N1, T2.

**34. A working directory in the apps root.** *Start:* WD(`jobs/export`); the folder `ROOT/apps/jobs/export` exists. *Expect:* the launch of `a` and its `invocation` have the working directory `<ROOT>/apps/jobs/export`. *Checks:* W1, W3, W4.

**35. A working directory in the source of the workflow.** *Start:* WD(`./scripts`), accepted with the source root `ROOT/clone`; the folder `ROOT/clone/scripts` exists. *Expect:* the working directory of `a` is `<ROOT>/clone/scripts`. The member `source_root` of the run's document, read from the store, is `<ROOT>/clone`. *Checks:* W2, R5, R11.

**36. A working directory in the source, and no source root.** *Start:* WD(`./scripts`), accepted without a source root. *Expect:* `a` is `failed` with `start_failed`, and its `detail` is `error_line` of `StepStartError::Workdir` with the error of `resolve_workdir(Some("./scripts"), apps_roots, None)`, which is `WorkdirError::NoSourceRoot`. The run's document has no member `source_root`. *Checks:* W2, W5.

**37. A run keeps its source root and its workflow.** *Start:* WD(`./scripts`) accepted with the source root `ROOT/one`; the folders `ROOT/one/scripts` and `ROOT/two/scripts` exist. *Action:* `start_run`; when `a` is launched, the test accepts a second version of `w` with the source root `ROOT/two`, which is WD(`./scripts`) with the command `echo changed` for `b`; the test reads the run's document; then `a` ends with code 0; when `b` is launched it ends with code 0; `end()`; the test reads the run's document again. *Expect:* the launch of `b` has the working directory `<ROOT>/one/scripts` and the command `echo b`. At both reads the member `source_root` is `<ROOT>/one`, and the context has `workflow_version` 1. `Ok(Success)`. *Checks:* W2, R3, R5, R11.

**38. A folder on the way that may not be read.** *Start:* WD(`locked/x`); `ROOT/apps/locked/x` exists and `ROOT/apps/locked` has the mode 000. The test gives the mode 755 back before its folder is removed, also when it fails. When the test can list `ROOT/apps/locked` all the same, because it runs as root, it writes `did not run` to standard error. *Expect:* the error of `resolve_workdir(Some("locked/x"), apps_roots, None)` is `WorkdirError::Read`; `a` is `failed` with `start_failed` and the `detail` of that error; the step has exactly one attempt, and the launcher was not called. *Checks:* W5.

**39. A secret with a reserved name.** *Start:* RESERVED. *Expect:* `a` is `failed` with `start_failed` and the `detail` `the secret PERO_RUN_ID has a reserved name and cannot be passed to a step`; no `fetch`, no `start`. *Checks:* S4, A2.

**40. The provider refuses.** *Start:* SECRET; the provider answers `SecretsError::UnknownSpace { space: demo }`. *Expect:* `a` is `failed` with `start_failed` and the `detail` `cannot fetch the secrets: there is no space demo`; no `start a`; `b` is launched all the same, since it does not need `a`. *Checks:* S2, A2, A7, N4.

**41. Something else is at the place of the output folder.** *Start:* ONE. *Action:* `start_run`; before the test awaits anything, it writes a regular file at `STEP(a).output_dir`; `end()`. *Expect:* `a` is `failed` with `start_failed`; its `detail` is `error_line(&StepStartError::OutputDir { path, source })` with that path and the error that `std::fs::create_dir(path)` gives the test; no `fetch`, no `start`. *Checks:* A3, R9.

**42. The output folder exists already.** *Start:* ONE. *Action:* as case 41, with a folder that holds the file `kept.txt`. *Expect:* `a` is launched; `kept.txt` is still there. *Checks:* A3.

**43. The wrapper cannot be started.** *Start:* CHAIN; the launcher refuses `a` with `StartError::Spawn { executable: /nonexistent/pero, source }`, where `source` is an `std::io::Error` of the kind `NotFound` with the text `no such program`. *Expect:* the events are `create`, `run running`, `a running`, `start a`, `a failed`, `b not_run`, `c not_run`, `run failed`. The state `a failed` has the invocation of `a running`, and the attempt `{"number":1,"started_at":"2026-12-25T03:00:00.000Z","ended_at":"2026-12-25T03:00:00.000Z","reason":"start_failed","detail":"cannot start the wrapper: cannot start the wrapper /nonexistent/pero: no such program"}`. *Checks:* A5, A6, N1, T2.

**44. A launcher that names no process.** *Start:* ONE; the launcher gives an attempt without a process. *Action:* as case 14. *Expect:* the events are `create`, `run running`, `a running`, `start a`, `a success`, `run success`; the attempt has no `process`. *Checks:* A6.

### Secrets

**45. A step gets its secrets, and nothing else holds them.** *Start:* SECRET; the provider has `TOKEN` = `tok-200-not-real` and `API_KEY` = `key-200-not-real`. *Action:* `start_run`; both steps are launched; both end with code 0; `end()`. *Expect:*

- one `fetch`, for `demo` with the names `TOKEN`, `API_KEY` in that order, after `a`'s output folder exists and before `a running`;
- the launch of `a` has `env` equal to `ENV(a)` with `API_KEY=key-200-not-real` and `TOKEN=tok-200-not-real`, and `mask` equal to `key-200-not-real`, `tok-200-not-real` in that order;
- the launch of `b` has `env` equal to `ENV(b)` and an empty `mask`;
- `invocation.env` of `a` equals `ENV(a)`;
- the `Debug` text of the launch of `a` holds neither value and not `echo a`, and it holds `TOKEN` and `API_KEY`;
- no file below `ROOT/data` holds either value, when the run has ended.

*Checks:* S1 to S3, S5, V4, P3.

**46. A step without secrets does not ask.** *Start:* ONE. *Action:* as case 14. *Expect:* no `fetch`. *Checks:* S1.

### The environment

**47. Variables, parameters and the interval.** *Start:* PARAMS; the configuration is read from the main file `ROOT/conf/pero.toml`, which is empty, with the same four variables, and the space file `ROOT/conf/spaces.d/demo.toml` holds `[vars]`, `REGION = "eu"`, `BUCKET = "main"`. *Action:* `start_run` with `region` = `us`, `limit` = `2.5`; until the launch. *Expect:* the context has `"vars":{"BUCKET":"main","REGION":"eu"}`. The `env` of the launch and `invocation.env` are both `ENV(a)` and

```
PERO_PARAM_FULL=false
PERO_PARAM_LIMIT=2.5
PERO_PARAM_REGION=us
PERO_VAR_BUCKET=main
PERO_VAR_REGION=eu
```

and nothing else. `step_environment("/usr/bin:/bin", &context, &RUN, &STEP(a))` returns the same map. *Checks:* V1, V4, V5, R5.

**48. An empty PATH.** *Start:* ONE; the settings are `EngineSettings::new("", "testhost")`. *Expect:* the `env` of the launch has `PATH` with the empty text. *Checks:* V1.

**49. The functions of the environment.** No fixture. *Expect:*

- `base_environment("/bin", {A: "1", B_2: ""})` is exactly `PATH=/bin`, `PERO_VAR_A=1`, `PERO_VAR_B_2=` ;
- `param_text` gives `eu` for `"eu"`, `a b"c` for `"a b\"c"`, the empty text for `""`, `3` for `3`, `2.5` for `2.5`, `true` for `true`, `false` for `false`, `null` for `null`; and for the value that `serde_json` reads from the text `1e3` it gives `1000.0`, for the one it reads from `1000` it gives `1000`;
- `is_reserved` holds for `PATH`, `PERO_`, `PERO_RUN_ID`, `PERO_X`, and not for `PATHS`, `MY_PATH`, `PERO`, `XPERO_A`, `TOKEN`;
- `error_line` of `StartRunError::IdsTaken { demo, w, 16 }` is `no free run id for the workflow w of the space demo after 16 tries`; of `StepStartError::OutputDir { path: "/x", source }`, with a source of the text `first`, a tab, `second`, it is `cannot create the output folder /x: first`, U+FFFD, `second`.

*Checks:* V2, V3, 4.5.

**50. A command text is passed as it is.** *Start:* TEXT. *Expect:* `command` of the launch and of the invocation is `printf 'a`, a tab, `b'; echo ü`, character for character. *Checks:* A4.

**51. A source root with a control character.** *Start:* WD(`./s`), accepted with the source root `ROOT/cl`, U+001B, `one`; the folder `s` exists in it. When the file system refuses such a name, the case fails with a message that says so. *Expect:* the `workdir` of the launch and of the invocation that the store gives back is that path with `/s`, character for character; the member `source_root` of the run's document, read from the store, is that root, character for character; no value of `env` holds `ROOT/cl`. *Checks:* W4, V5, R5.

### The log stop of an attempt

**52. A result with the member.** *Start:* ONE. *Action:* `a` ends with `exited`, code 0, and `log_stop: write_failed`, at T0 + 5 s. *Expect:* the events are those of case 14. The write `a success` has the attempt `{"number":1,"started_at":"2026-12-25T03:00:00.000Z","ended_at":"2026-12-25T03:00:05.000Z","exit_code":0,"process":{…},"log_stop":"write_failed"}`; the two writes `a running` have no `log_stop`. The step is `success`, the run `success`, and `Ok(Success)`: as in case 14. `RunDetail::new` of the stored run state, context and step states, with the workflow of ONE, shows `log_stop: write_failed` in the attempt of `a`. *Checks:* T1, T4.

**53. A failed attempt with the member.** *Start:* DIAMOND. *Action:* as case 19, and the result of `a` has `log_stop: write_failed`. *Expect:* everything of case 19, and the attempt of `a` has `log_stop: write_failed`, the reason `exit_code` and no `detail`. *Checks:* T1, T4.

**54. A result without the member.** *Start:* ONE. *Action:* as case 14. *Expect:* the JSON text of the stored state of `a` has no member `log_stop`. *Checks:* T1.

**55. Attempts without a usable result.** *Start and action:* those of the cases 28, 33 and 43. *Expect:* the JSON text of the stored state of `a` has no member `log_stop`. In case 28 the test then writes a whole result with `log_stop: write_failed` to `ATT(a).result_file`: no event follows, and the stored state is unchanged. *Checks:* T2, T3.

### The gate

**56. A run waits for its admission.** *Start:* ONE; the recording gate, by hand. *Action:* `start_run`; the test awaits the event `ask run`, reads the store, grants, awaits `ask a`, grants, and goes on as case 14. *Expect:* at the read the run is `queued` and nothing was launched. The events are `create`, `ask run`, `grant`, `run running`, `ask a`, `grant`, `a running`, `start a`, `a running`, `a success`, `drop a`, `run success`, `drop run`. `Gate::run` got the `RunRef` of the run and a workflow with the one step `a`. *Checks:* O1, G1 to G4, A8.

**57. A step that waits for its permit holds back nothing.** *Start:* POOL; the recording gate, by hand. *Action:* the run is admitted; the test awaits three `ask` events; it grants `b`; `b` is launched and ends with code 0; then it grants `a` and `c` and ends both. *Expect:* the gate was asked for `a` with the pool `db`, then for `b` and `c` without a pool. While `a` and `c` wait, their states are `waiting`, and `b success` is written. The launches are `b`, `a`, `c`. `Ok(Success)`. *Checks:* O3 to O5, G2.

**58. A lost attempt drops the pending requests.** *Start:* PAR; the recording gate, by hand. *Action:* the run is admitted; the test grants `a` only; the wait of `a` ends with no result; `end()`. *Expect:* after `run needs_attention` the events hold `drop ask b` and `drop ask c`, and no `ask` and no `start` follows; `b` and `c` are `waiting`; one launch; `Ok(NeedsAttention)`. The case asserts nothing about the run permit: it compares no event `drop run`, neither its presence nor its absence (G4, A18). *Checks:* L2, G5.

### A store that refuses a write

In each case the store fails the write named with `WriteStateError::NotOwned`.

**59. The first state of an attempt.** *Start:* CHAIN. *The write:* the first `a running`. *Expect:* `end()` is `Err(RunError::WriteStepState)` with the step `a` and that source. No `start`. The store holds the run as `running`, `a`, `b` and `c` as `waiting`; `active_runs()` holds the run. No event follows the failed write. *Checks:* Z1, A5.

**60. The end of an attempt, while another runs.** *Start:* DIAMOND; the recording gate, at once. *The write:* `a success`. *Action:* `a` and `c` are launched; `a` ends with code 0; then `c` ends with code 0. *Expect:* before the failed write the gate was asked for the run, for `a` and for `c`. After the failed write, the events that are writes, launches or requests are `c success` and nothing more: no `ask b`, no launch of `b`, no write of the run. Events that are drops of permits are not compared. The store holds `a` as `running`, `c` as `success`, `b` and `d` as `waiting`, the run as `running`. `end()` is `Err(RunError::WriteStepState)` with the step `a`, and it returns only after `c success`. *Checks:* Z1.

**61. The run state `running`.** *Start:* ONE; the recording gate, at once. *The write:* `run running`. *Expect:* `Err(RunError::WriteRunState)`; the only request is `ask run`: no `ask a`, no launch; the store holds the run as `queued`. *Checks:* Z1, O1.

**62. The finished run state.** *Start:* ONE. *The write:* `run success`. *Action:* as case 14. *Expect:* `Err(RunError::WriteRunState)`; the store holds `a` as `success` and the run as `running`; that write was tried once. *Checks:* Z1, Z2.

### The started run

**63. A started run that is dropped goes on.** *Start:* ONE. *Action:* `start_run`; the `StartedRun` is dropped; the launch of `a` is awaited; `a` ends with code 0; the test awaits the event `run success`. *Expect:* the events of case 14. *Checks:* 4.4.

**64. Two runs of one engine.** *Start:* ONE. *Action:* `start_run` with the entropy 7 and, on a clone of the engine, with the entropy 9; both `a` end with code 0. *Expect:* two runs, `…_0007` and `…_0009`, both `success`; every write of a step names the run it belongs to. *Checks:* D1, R7.

### Added in iteration 2

**91. A start that fails gives its permit back.** *Start:* WD(`nope`); the recording gate, at once. *Action:* `start_run`; `end()`. *Expect:* `Ok(Failed)`. The events are `create`, `ask run`, `grant`, `run running`, `ask a`, `grant`, `a failed`, `b not_run`, `run failed`, `drop run`, and one `drop a`, which stands after `a failed` and before `run failed`. There is no `ask b`. *Checks:* A7, A8, G3, N3.

**92. A launch that is refused gives its permit back.** *Start:* CHAIN; the launcher refuses `a` as in case 43; the recording gate, at once. *Action:* `start_run`; `end()`. *Expect:* `Ok(Failed)`. The events are `create`, `ask run`, `grant`, `run running`, `ask a`, `grant`, `a running`, `start a`, `a failed`, `b not_run`, `c not_run`, `run failed`, `drop run`, and one `drop a`, which stands after `a failed` and before `run failed`. There is no `ask b` and no `ask c`. *Checks:* A6, A8, G3, N3.

**93. A broken run drops its pending requests.** *Start:* PAR; the recording gate, by hand; the store fails the write `a success` with `WriteStateError::NotOwned`. *Action:* the run is admitted; the test awaits three `ask` events and grants `a` only; `a` is launched and ends with code 0; `end()`. *Expect:* `Err(RunError::WriteStepState)` with the step `a`. After the failed write the events hold `drop ask b` and `drop ask c`, and no `ask`, no `start` and no write follows. The store holds `a` as `running`, `b` and `c` as `waiting` and the run as `running`; one launch. *Checks:* Z1, G5.

**94. An attempt that fails after the run needs attention marks what needs it.** *Start:* FORK. *Action:* `start_run`; `a` and `b` are launched; the wait of `a` ends with no result at T0 + 5 s; then `b` ends with `exited`, code 1, at T0 + 9 s; `end()`. *Expect:* the events after the launches are `a lost`, `run needs_attention`, `b failed`, `c not_run`, and nothing more. The state of `c` is `not_run` with `{"kind":"step_failed","step":"b"}`. The run state is `needs_attention` without `ended_at`, written once. Two launches. `Ok(NeedsAttention)`, which `end()` gives only after `c not_run`. *Checks:* L1, L3, L5, N1.

**95. A record that does not read.** *Start:* ONE; the store answers `accepted_workflow` with `ReadWorkflowError::CopyMissing { path: "/gone" }`. *Action:* `start_run`. *Expect:* `StartRunError::ReadWorkflow { space: demo, workflow: w, .. }`, and `error_line` of it is `cannot read the accepted workflow w of the space demo: the accepted copy /gone is missing`; no `create`, no other event; the tree below `ROOT/data` is as before. *Checks:* R2, R10.

**96. The source root is written with the run and stays.** *Start:* ONE, accepted with the source root `ROOT/clone`; that folder exists. *Action:* `start_run`; before the test awaits anything it reads the run's document from the store; then as case 14; after `end()` it reads the document again. *Expect:* at both reads the member `source_root` is `<ROOT>/clone`. The documents that the event `create` recorded hold the same value in that member. If the member lies in the run state, the documents of the writes `run running` and `run success` hold it too. Everything else is as in case 14: a step without a `./` working directory runs in the apps root, whatever the source root is. *Checks:* R5, R11.

## Acceptance cases, `engine_core_real`

The fixture: a `Sandbox`; the configuration from its three roots with `PERO_DAEMON_PATH` = `STEP_PATH`; the space `demo` as a folder in its spaces root; a `FileStore` on its data root; a `ManualClock` at T0 for the engine; the launcher `pero_acceptance::launcher(&sandbox)`; the provider of 9.3; the gate `Unlimited`. A workflow is accepted as in the other fixture, and the start is the same. Every `end()` is awaited through `within`. The workflow of a case is `HEAD` and the text that the case shows.

**65. One command.** *Workflow:* ONE. *Action:* `start_run`; `end()`. *Expect:* `Ok(Success)`. The attempt of `a` has a `process`, `exit_code: 0`, no reason, and `ended_at` equal to `ended_at` of the result that the store reads. The log of the attempt, read through the store, has one entry with the text `a`. `active_runs()` is empty. *Checks:* P1, P2, A6, E3.

**66. What a command finds in its environment.** *Workflow:*

```yaml
params:
  region: {type: string, default: eu}
  limit: {type: number, default: 3}
  full: {type: bool, default: false}
steps:
  - id: a
    run: env > "$PERO_OUTPUT_DIR/env.txt"
    secrets: [TOKEN]
```

The variables of case 47, with the main file and the space file in the sandbox; `region` = `us`; the provider has `TOKEN` = `tok-200-not-real`. *Expect:* the file holds every line of `ENV(a)`, the five lines of case 47 with `PERO_PARAM_LIMIT=3`, and `TOKEN=tok-200-not-real`. Every other name in it is one of `PWD`, `OLDPWD`, `SHLVL` and `_`. No name starts with `PERO_DAEMON_`, and `PERO_TEST_CLOCK` and `PERO_ACCEPTANCE_CANARY` are not among the names. *Checks:* V1, V4, V5, S2.

**67. Where a command runs.** *Workflow:*

```yaml
steps:
  - id: a
    workdir: jobs
    run: pwd -P > "$PERO_OUTPUT_DIR/pwd.txt"
```

The folder `jobs` exists in the apps root. *Expect:* the file holds the canonical path of that folder and a line feed, and `invocation.workdir` is the path that `resolve_workdir` answers. *Checks:* W4.

**68. The context file.** *Workflow:*

```yaml
steps:
  - id: a
    run: cat "$PERO_CONTEXT_FILE" > "$PERO_OUTPUT_DIR/context.json"
```

*Expect:* the file holds the bytes of `to_json()` of the context that the store reads. *Checks:* V1, V6.

**69. The output of an earlier step.** *Workflow:*

```yaml
steps:
  - id: a
    run: echo 42 > "$PERO_OUTPUT_DIR/n.txt"
  - id: b
    needs: [a]
    run: cat "$PERO_INPUTS_DIR/a/output/n.txt" > "$PERO_OUTPUT_DIR/copy.txt"
```

*Expect:* `Ok(Success)`; `STEP(b).output_dir/copy.txt` holds `42` and a line feed. *Checks:* V1, A3, O2.

**70. A secret in the output.** *Workflow:*

```yaml
steps:
  - id: a
    run: echo "token=$TOKEN"
    secrets: [TOKEN]
```

The provider has `TOKEN` = `tok-200-not-real`. *Expect:* the log of the attempt has one entry with the text `token=***`; no file below the data root holds `tok-200-not-real`. *Checks:* S3, S5, P1.

**71. A command that fails.** *Workflow:*

```yaml
steps:
  - {id: a, run: exit 3}
  - {id: b, run: echo b, needs: [a]}
  - {id: c, run: echo c, needs: [b]}
```

*Expect:* `Ok(Failed)`; `a` has `exit_code: 3` and the reason `exit_code`; `b` and `c` are `not_run` and name `a`. *Checks:* E3, N1.

**72. The timeout of a step.** *Workflow:*

```yaml
steps:
  - id: a
    run: echo ready > "$PERO_OUTPUT_DIR/ready.txt"; exec sleep 25
```

So `a` has the timeout of `HEAD`, 1 minute, and the default grace, 60 s. *Action:* `start_run`; the test starts `end()` as a task of its own with `spawn_local`; `poll_until` the file `ready.txt` exists; the clock of the sandbox is set to T0 + 60 s; `poll_until` that task has finished, and at every poll that finds it unfinished the clock of the sandbox moves forward by `GROUP_POLL`. *Expect:* `Ok(Failed)`. The attempt of `a` has the reason `timeout`, no `exit_code`, the `signal` of the result that the store reads, which is 15 or 9, and `ended_at` equal to that of the result and not before T0 + 60 s. Nothing is asserted about the number of moves, and nothing about which of the two signals it was. *Checks:* E3, D17, Q2 to Q4.

## Unit cases

| # | Case | Checks |
| --- | --- | --- |
| 73 | A chain of `MAX_STEPS` steps runs to its end, and a failure of its first step marks all others, without a deep stack | O9, N1 |
| 74 | The table of E3 for every pair of the three exits and the three values of `stop` | E3 |
| 75 | The `Display` text of every variant of the three error types, as section 4.6 writes it, `NoTimeout` included | 4.6 |
| 76 | The clock moves between two tries of a run id: the second id has the later time, and `started_at` of both documents is that time | R7 |
| 77 | A symbolic link to a folder at the place of the output folder is refused | A3 |
| 78 | Several permits that are there at the same moment start in the order of the file | O5 |
| 79 | With a logger that records, a run with a secret, a failed write and a lost attempt logs no secret value, no command text and no line with a control character; the broken run is logged once at `error` | I1, I2, Z1 |
| 80 | A run state in which a step waits and nothing can start it ends as `RunError::Stuck` | Z4 |
| 81 | An error of `StartedAttempt::wait` is the end of the attempt: the result decides | E1 |
| 82 | The `Debug` text of a `StepLaunch` | P3, S5 |
| 97 | A step without a timeout does not start. The workflow value is read with `serde_json` from `{"format":1,"name":"w","steps":[{"id":"a","run":"echo a"}]}`, which `check_bytes` refuses, and handed to the run task: `a` becomes `failed` with `start_failed` and the `detail` `the step a has no timeout`; no lookup of a working directory, no `fetch`, no launch, and no state `running` is written | A2, A7, D23 |

## Reading cases

| # | Case | Checks |
| --- | --- | --- |
| 83 | The crate names none of `send_signal`, `Signal`, `std::process::Command`, `Launcher::new`, `log_cap`, `std::env`; nothing calls `stopper` or a `StopFn` | Y1, Y2 |
| 84 | The lookup of the working directory is inside `spawn_blocking`; no secret value is kept after the call of the launcher; every `detail` comes from `error_line`, from E3 or from the two constants | W1, Y5, D21 |
| 85 | Outside tests there is no `unwrap`, `expect`, `panic!`, `unreachable!`; every document takes `format` from its constant; the file system is touched only as Y3 says | Y3, `CLAUDE.md` |
| 98 | The source root that `resolve_workdir` gets is read from the document value of the run, the one that `create_run` was given; the run task has no member, no variable and no captured value that holds it besides that document; nothing reads `accepted_workflow` after `create_run`; no `source_root: None` is written where the record has a value | R5, R11, W2 |

## Command cases

Every command that runs `engine_core_real`, alone or within the workspace, has a time limit of ten minutes at least, and the session never interrupts the test binary while it runs (Q7).

| # | Command | Expect | Checks |
| --- | --- | --- | --- |
| 86 | `cargo test -p pero-acceptance --test engine_core --test engine_core_real`, on macOS and on Linux | Green; no line of standard error starts with `did not run` | Q6, Q7 |
| 87 | `cargo test -p pero-acceptance --test engine_core_real`, five times in a row, one run at a time | Green every time; a failure that does not repeat is recorded as flaky | Q4, Q7 |
| 88 | `pgrep -fl "pero wrapper"` after 86 and 87, and 30 seconds after a run that failed on a watchdog or was cut off | Nothing that the session started; what is found is reported and not signalled | Q5, Q7 |
| 89 | `scripts/check.sh` | Green; the frozen tests of 020 pass unchanged | section 8 |
| 90 | `ls -d ~/.pero` before and after | It does not exist | |
