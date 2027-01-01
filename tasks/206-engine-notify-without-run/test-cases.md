# 206-engine-notify-without-run: test cases

Design iteration 1. The statements are those of `spec.md`: section 5 (XC, XL, XA, XP, XV, XS, XE, XR, XN, XT, XI, XD), section 4 and section 9 (TN). A statement of `tasks/200-engine-core/spec.md` is cited as “200 E3”, one of `tasks/117-state-probe-files/spec.md` as “117 U4”.

## Kinds

| Kind | Who writes or runs it | Where | Cases |
| --- | --- | --- | --- |
| **acceptance, in-process** | The acceptance test author, from the specification alone; frozen | `tests/acceptance/tests/engine_notice/` | 1 to 26 |
| **acceptance, real wrapper** | The same | `tests/acceptance/tests/engine_notice_real/` | 27 and 28 |
| **unit** | The developer | `crates/pero-engine/src/tests/` | 29 to 37 |
| **reading** | The code reviewer, by reading the code | | 38 to 44 |
| **command** | The integration tester, by running a command | | 45 to 50 |

The cases 6, 7 and 24 call a function or build a value directly and need no engine.

Every case compares something that a wrong engine gets wrong. Where that is not plain, the case says so under *Catches*. No case passes by counting cases, no case depends on a permission that root ignores (TN7), and no case waits for real time (TN6). A case that waits does so through `within`, so a wrong engine ends the test by the watchdog and cannot hang it.

A test never matches an error enum of the engine exhaustively: it uses `matches!` or `let … else` (TN11).

## The fixture of `engine_notice`

Every case from 1 to 26 that drives an engine starts from `Fixture::with_space_file(text)` or `Fixture::bare()` of the frozen file `tests/acceptance/tests/engine_core/support.rs` (TN3): `ROOT`, the configuration with the spaces root `ROOT/spaces`, the apps root `ROOT/apps`, the data root `ROOT/data` and the path `/usr/bin:/bin`, the space `demo`, and the `ManualClock` at T0 = `2026-12-25T03:00:00.000Z`. Nothing is accepted unless the case says so. In addition, from the module of TN4:

- **The engine** is `Engine::new` over `fixture.files`, the `FileStore`, with `fixture.spaces`, `fixture.provider`, the launcher of TN4, the clock and `Fixture::settings()`. The recording store `fixture.store` is not used.
- **The events** are those that the frozen stand-ins record: `start K` for a launch and `fetch` for a call of the provider. No write is an event here; what a case says of the disk it reads from the disk.
- **A command** is named by the text of its key: `K0` is `notify_failed.0`, `K1` is `notify_failed.1`, `K2` is `notify_failed.2`.
- **`TEXT`** is `the workflow file pero/w.yaml is rejected`. **`NOTE`** is `Notice::new(demo(), TEXT, 7).workflow(w())`. The entropy of every notice is 7.
- **`ID(s, n)`** is `RunId::new(T0 + s s, 7 + n)`: the id number n of a call, made when the clock stood at T0 + s s. `ID(0, 0)` is `2026-12-25T03-00-00Z_0007`, `ID(0, 1)` is `2026-12-25T03-00-00Z_0008`, and `ID(5, 1)` is `2026-12-25T03-00-05Z_0008`. A test makes an id with `RunId::new` and not from a text.
- **`COMMANDS`** is `ROOT/data/commands`. **`PLACE(id)`** is `COMMANDS/<id>`; its result file is `PLACE(id)/result.json` and its log file `PLACE(id)/output.log` (117).
- **`ENV(W, M)`** is the map that a case expects as the environment of a command, written by hand: `PATH` = `/usr/bin:/bin`, `PERO_EVENT` = `notify_failed`, `PERO_MESSAGE` = M, `PERO_SPACE` = `demo`, `PERO_WORKFLOW` = W, and nothing else. W is written `""` for the empty text.
- **“The call”** means: the test starts `engine.notify_failed(notice)` in a task with `tokio::task::spawn_local` and, after the last end that the case names, awaits its answer through `within`.
- **“The command `K` ends with E at T0 + s s”** is TN5: the result is written to `result_file` of the launch of `K` with the id of that launch, the key `K` and the attempt 1, the clock is set, and the wait of `K` is ended with `Ok`. “Ends with code c” is `exited` with that code. **“The wait of `K` ends with no result at T0 + s s”** sets the clock and ends the wait with `Ok` without a file. **“The wait of `K` fails at T0 + s s”** sets the clock and ends the wait with `Err(WaitError::Wait { .. })`. Before a test ends a command it has awaited its launch (`fixture.seen("start K")`).
- **An attempt** is compared as the value of `pero_contracts::state::Attempt`. A member that a case does not name is absent. “The process” is the one that the stand-in launcher gives, `support::process()`.
- “Nothing follows” means: the test gives the runtime 32 turns (`fixture.settle()`) and compares (TN6).
- Every secret value is made up and holds `not-real` (TN7): `HOOK_VALUE` is `hook-206-not-real`, `ZED_VALUE` is `zed-206-not-real`.

## The space files

The space files of `demo`, given to `Fixture::with_space_file`. Every line ends with a line feed.

| Name | Text |
| --- | --- |
| S_ONE | `[[notify.failed]]`<br>`run = "echo n0"`<br>`timeout = "30s"` |
| S_PAIR | `[[notify.failed]]`<br>`run = "echo n0"`<br>`timeout = "30s"`<br>(an empty line)<br>`[[notify.failed]]`<br>`run = "echo n1"`<br>`timeout = "30s"` |
| S_THREE | the text of S_PAIR, an empty line, and<br>`[[notify.failed]]`<br>`run = "echo n2"`<br>`timeout = "30s"` |
| S_TWO | `[vars]`<br>`TEAM = "data"`<br>(an empty line)<br>`[[notify.failed]]`<br>`run = "echo n0"`<br>`timeout = "30s"`<br>(an empty line)<br>`[[notify.failed]]`<br>`run = "echo n1"`<br>`timeout = "45s"`<br>`workdir = "jobs"`<br>`secrets = ["HOOK_TOKEN"]` |
| S_SECRET | `[[notify.failed]]`<br>`run = "echo n0"`<br>`timeout = "30s"`<br>`secrets = ["ZED_TOKEN", "HOOK_TOKEN"]`<br>(an empty line)<br>`[[notify.failed]]`<br>`run = "echo n1"`<br>`timeout = "30s"` |
| S_RESERVED | `[[notify.failed]]`<br>`run = "echo n0"`<br>`timeout = "30s"`<br>`secrets = ["HOOK_TOKEN", "PERO_Y", "PERO_X"]`<br>(an empty line)<br>`[[notify.failed]]`<br>`run = "echo n1"`<br>`timeout = "30s"` |
| S_SRC | `[[notify.failed]]`<br>`run = "echo n0"`<br>`timeout = "30s"`<br>`workdir = "./ops"`<br>(an empty line)<br>`[[notify.failed]]`<br>`run = "echo n1"`<br>`timeout = "30s"` |
| S_NOWHERE | `[[notify.failed]]`<br>`run = "echo n0"`<br>`timeout = "30s"`<br>`workdir = "missing"`<br>(an empty line)<br>`[[notify.failed]]`<br>`run = "echo n1"`<br>`timeout = "30s"` |

With `Fixture::bare()` the space `demo` has no default notification.

A case with S_TWO makes the folder `ROOT/apps/jobs` first (`fixture.folder("apps/jobs")`) and gives the provider `HOOK_TOKEN` = `HOOK_VALUE`. A case with S_SECRET gives the provider `HOOK_TOKEN` = `HOOK_VALUE` and `ZED_TOKEN` = `ZED_VALUE`, unless it says that the provider refuses.

## Acceptance cases, `engine_notice`: the call and the list

**1. Two commands run in order, each in a place of its own.** *Start:* S_TWO. *Action:* the call with `NOTE`. When `start K0` is seen: nothing follows. `K0` ends with code 0 at T0 + 5 s. When `start K1` is seen, the test looks at the disk. `K1` ends with code 0 at T0 + 9 s. *Expect:* `Ok(report)`, and `report.commands` is exactly

| Key | Attempt |
| --- | --- |
| `notify_failed.0` | `number` 1, `started_at` T0, `ended_at` T0 + 5 s, `exit_code` 0, the process |
| `notify_failed.1` | `number` 1, `started_at` T0 + 5 s, `ended_at` T0 + 9 s, `exit_code` 0, the process |

Both answer `succeeded()` with `true`. The events are exactly `start notify_failed.0`, `fetch`, `start notify_failed.1`, and while `K0` ran the list held the first of them only. The launcher was called

| For | `run_id` | `attempt` | `command` | `workdir` | `env` | `timeout` | `grace` | `result_file`, `log_file` | `mask` |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `K0` | `ID(0, 0)` | 1 | `echo n0` | `ROOT/apps` | `ENV(w, TEXT)` and `PERO_VAR_TEAM` = `data` | `Some` of 30 s | 60 s | those of `PLACE(ID(0, 0))` | empty |
| `K1` | `ID(5, 1)` | 1 | `echo n1` | `ROOT/apps/jobs` | the same and `HOOK_TOKEN` = `HOOK_VALUE` | `Some` of 45 s | 60 s | those of `PLACE(ID(5, 1))` | `[HOOK_VALUE]` |

each with its key as `step`. When `start K0` was seen, `PLACE(ID(0, 0))` was a folder. When `start K1` was seen, `PLACE(ID(0, 0))` did not exist and `PLACE(ID(5, 1))` was a folder. After the answer `COMMANDS` is a folder that holds nothing. *Catches:* an engine that starts the commands together, that gives both the same id, or that removes the places only at the end. *Checks:* XC4, XL1, XL3, XA1, XA3, XA5, XP1, XP2, XP4, XV2, XV3, XS2, XS3, XE3, XR1, XR3.

**2. An empty list answers at once and touches nothing.** *Start:* `Fixture::bare()`. *Action:* `notify_failed(NOTE)`, awaited through `within`. *Expect:* `Ok` with a report whose `commands` is empty. The list of events is empty. The tree below `ROOT/data` is empty: `COMMANDS` was not made. *Checks:* XC3.

**3. An unknown space is the error of the call, and nothing ran.** *Start:* S_PAIR. *Action, first form:* `notify_failed(Notice::new(space("nowhere"), TEXT, 7))`, awaited through `within`. *Expect:* `Err(NoticeError::UnknownSpace { space })` with the space `nowhere`; its text is `the space nowhere is not known`. The list of events is empty and the tree below `ROOT/data` is empty. *Second form:* the test makes the future of `notify_failed(NOTE)` and drops it without a poll. *Expect:* nothing follows: no event, and the tree below `ROOT/data` is empty. *Checks:* XC1, XC7, XT1.

**4. Nothing is asked of the gate or of the history, and nothing is kept.** *Start:* S_PAIR. The workflow `HEAD` + `steps:`, `  - {id: a, run: echo a}`, `notify:`, `  mode: replace`, `  failed:`, `    - {run: echo own}` is accepted as version 1 of `w` (`fixture.accept`). The engine is `Engine::new(…)` of the fixture with `.with_gate(fixture.gate_at_once())` and `.with_history(the recording history of TN4)`. `BEFORE` is `fixture.data_tree()`. *Action:* the call with `NOTE`; `K0` ends with code 1 at T0 + 5 s; `K1` ends with code 0 at T0 + 6 s. *Expect:* `Ok` with two commands, the first with the reason `exit_code`. The events are exactly `start notify_failed.0`, `start notify_failed.1`: no `ask …`, no `grant` and no `drop …`. The recording history was called 0 times. The commands of the two launches are `echo n0` and `echo n1`. At both launches the stand-in found no state of a step and no output folder (`held` is `None`, `output_dir` is `false`). `fixture.data_tree()` is `BEFORE` and the one entry `commands`, a folder; every entry of `BEFORE` has the bytes it had. The store lists no active run. *Catches:* an engine that takes a permit for every command or looks into the history, as the notification of a run does; one that writes a state for the command; one that reads the `notify` block of the workflow, which would run `echo own` alone. *Checks:* XN1, XN3, XC2, TN10.

**5. The environment of a command: four variables more than the base, none of a run.** *Start:* S_TWO. *Action, first form:* the call with `Notice::new(demo(), TEXT, 7)`; `K0` ends with code 0 at T0 + 5 s; `K1` ends with code 0 at T0 + 6 s. *Expect:* `env` of the launch of `K0` is exactly the map

| Key | Value |
| --- | --- |
| `PATH` | `/usr/bin:/bin` |
| `PERO_EVENT` | `notify_failed` |
| `PERO_MESSAGE` | `the workflow file pero/w.yaml is rejected` |
| `PERO_SPACE` | `demo` |
| `PERO_VAR_TEAM` | `data` |
| `PERO_WORKFLOW` | the empty text |

So it has none of the keys `PERO_RUN_ID`, `PERO_RUN_DIR`, `PERO_RUN_STATUS`, `PERO_FAILED_STEP`, `PERO_OUTPUT_DIR`, `PERO_INPUTS_DIR`, `PERO_INTERVAL_START`, `PERO_INTERVAL_END` and `PERO_CONTEXT_FILE`, no key that begins with `PERO_PARAM_`, and no value that holds `ROOT/data`. `env` of `K1` is that map and `HOOK_TOKEN`. The `mask` of `K0` is empty: the text of the notice is in no mask. *Second form:* the notice is `Notice::new(demo(), TEXT, 7).workflow(other).workflow(w())`, where `other` is the workflow name `other`. *Expect:* `PERO_WORKFLOW` is `w` in both launches; nothing is accepted in the fixture, and the call answers `Ok` all the same. *Third form:* the text of the notice is `line one`, a line feed, `line two`. *Expect:* `PERO_MESSAGE` is `line one`, U+FFFD, `line two` in both launches. *Fourth form:* the text is 5000 times `a`. *Expect:* `PERO_MESSAGE` is 4093 times `a` and `...` in both launches, and the call answers `Ok`. *Checks:* XV1, XV2, XV3, XP5, XS6, XC2, XC6.

**6. `notice_environment` is the base and four variables.** *Action:* `notice_environment("/opt/bin:/bin", {REGION: eu, TEAM: data}, demo, Some(w), "rejected")`. *Expect:* exactly `PATH` = `/opt/bin:/bin`, `PERO_EVENT` = `notify_failed`, `PERO_MESSAGE` = `rejected`, `PERO_SPACE` = `demo`, `PERO_VAR_REGION` = `eu`, `PERO_VAR_TEAM` = `data`, `PERO_WORKFLOW` = `w`. It is `base_environment("/opt/bin:/bin", the same map)` with four entries more. With `None` for the workflow, `PERO_WORKFLOW` is a key with the empty text. With an empty map of variables the answer has five keys. *Checks:* XV1.

**7. The text is made one line and is cut at 4096 bytes.** *Action:* `notice_environment` with each text of the table; the case reads `PERO_MESSAGE`. *Expect:*

| Text | `PERO_MESSAGE` |
| --- | --- |
| the empty text | the empty text |
| `a`, a line feed, `b`, a tab, `c`, U+0000, `d`, a carriage return | `a`, U+FFFD, `b`, U+FFFD, `c`, U+FFFD, `d`, U+FFFD |
| `x`, U+0085, `y`, U+007F, `z` | `x`, U+FFFD, `y`, U+FFFD, `z` |
| 4096 times `a` | unchanged |
| 4097 times `a` | 4093 times `a`, then `...` |
| 2048 times `é` (4096 bytes) | unchanged |
| 2049 times `é` (4098 bytes) | 2046 times `é`, then `...` (4095 bytes) |
| 4092 times `a`, `é`, 3 times `a` (4097 bytes) | 4092 times `a`, then `...` (4095 bytes) |
| 4095 times `a`, a line feed (4096 bytes) | 4093 times `a`, then `...` |

No value has more than `NOTICE_TEXT_MAX` bytes. *Catches:* a cut inside a character; a length that is measured before the control characters are replaced, which the last row tells apart. *Checks:* XV1.

**8. A command that fails does not stop the next one.** *Start:* S_THREE. *Action:* the call with `NOTE`; `K0` ends with code 3 at T0 + 1 s; `K1` ends with `signaled` 9 at T0 + 2 s; `K2` ends with code 0 at T0 + 3 s. *Expect:* `Ok`, three commands in the order of the list with their keys:

| Key | Attempt | `succeeded()` |
| --- | --- | --- |
| `notify_failed.0` | `number` 1, `started_at` T0, `ended_at` T0 + 1 s, `exit_code` 3, `reason` `exit_code`, the process | `false` |
| `notify_failed.1` | `number` 1, `started_at` T0 + 1 s, `ended_at` T0 + 2 s, `signal` 9, `reason` `signal`, the process | `false` |
| `notify_failed.2` | `number` 1, `started_at` T0 + 2 s, `ended_at` T0 + 3 s, `exit_code` 0, the process | `true` |

The launches are `K0`, `K1`, `K2`, in that order, one for each. *Checks:* XC4, XL2, XL3, XE3, XE6.

## Acceptance cases, `engine_notice`: the end of a command

**9. The result decides.** *Start:* S_ONE, once for every row. *Action:* the call with `NOTE`; `K0` ends at T0 + 5 s with the result of the row. *Expect:* one command; its attempt has `number` 1, `started_at` T0, `ended_at` T0 + 5 s, the process, and

| Row | `exit` and the other members of the result | The attempt also has | `succeeded()` |
| --- | --- | --- | --- |
| a | `exited` 0 | `exit_code` 0 | `true` |
| b | `exited` 3 | `exit_code` 3, `reason` `exit_code` | `false` |
| c | `signaled` 15 | `signal` 15, `reason` `signal` | `false` |
| d | `not_started` with the error `cannot run sh: no such file` | `reason` `start_failed`, `detail` `cannot run sh: no such file` | `false` |
| e | `signaled` 15, `stop` `timeout` | `signal` 15, `reason` `timeout` | `false` |
| f | `signaled` 9, `stop` `requested` | `signal` 9, `reason` `stopped` | `false` |
| g | `exited` 0, `log_stop` `write_failed` | `exit_code` 0, `log_stop` `write_failed` | `true` |

*Checks:* XE3, XE6.

**10. A command that left no result is lost, and the list goes on.** *Start:* S_PAIR. *Action:* the call with `NOTE`; the wait of `K0` ends with no result at T0 + 5 s; `K1` ends with code 0 at T0 + 6 s. *Expect:* `Ok`. The attempt of `K0` is `number` 1, `started_at` T0, `ended_at` T0 + 5 s, `reason` `lost`, `detail` `DETAIL_NO_RESULT`, the process: no exit code and no signal. `K1` was launched and succeeded. After the answer `COMMANDS` holds nothing. *Checks:* XE4, XL2, XR1.

**11. A wait that fails changes nothing: the result decides.** *Start:* S_PAIR. *Action, first form:* the call with `NOTE`; the wait of `K0` fails at T0 + 5 s, and no result was written; `K1` ends with code 0 at T0 + 6 s. *Expect:* `Ok`; the attempt of `K0` is the lost attempt of case 10; `K1` was launched with the id `ID(5, 1)` and succeeded; `COMMANDS` holds nothing. *Second form:* the test writes the result `exited` 0 with `ended_at` T0 + 4 s to the result file of `K0`, and then the wait of `K0` fails at T0 + 5 s. *Expect:* the attempt of `K0` has `exit_code` 0, `ended_at` T0 + 4 s and no reason. *Catches:* an engine that stops the list, or holds the place back, when a wrapper was not seen to end. *Checks:* XE1, XE4, XE5.

**12. A result that cannot be used.** *Start:* S_PAIR, once for every row. *Action:* the call with `NOTE`; the test puts what the row says at the result file of `K0`, sets the clock to T0 + 5 s and ends the wait of `K0` with `Ok`; `K1` ends with code 0 at T0 + 6 s. Every result of the table is a valid step result with `ended_at` T0 + 4 s and `exited` 0. *Expect:* the attempt of `K0` is `number` 1, `started_at` T0, `ended_at` T0 + 5 s, `reason` `lost`, the process, no exit code, and the `detail` of the row. `K1` was launched and succeeded, and `COMMANDS` holds nothing after the answer.

| Row | At the result file | `detail` |
| --- | --- | --- |
| a | the bytes `{not json` | begins with `DETAIL_BAD_RESULT` and holds the path of the result file |
| b | a result with the `run_id` `ID(0, 40)` | begins with `DETAIL_BAD_RESULT` |
| c | a result with the id of the launch, the step `notify_failed.1` and the attempt 1 | exactly `the step result cannot be used: the result is of the command notify_failed.1, attempt 1` |
| d | a result with the id of the launch, the step `notify_failed.0` and the attempt 2 | exactly `the step result cannot be used: the result is of the command notify_failed.0, attempt 2` |

*Catches:* an engine that takes whatever result is in its place, or that takes the end time of a result it refuses. *Checks:* XE4, XL2, XR1.

**13. A launch that is refused.** *Start:* S_PAIR; `fixture.launcher.refuse("notify_failed.0")`. *Action:* the call with `NOTE`; when `start K1` is seen the test looks at the disk; `K1` ends with code 0 at T0 + 5 s. *Expect:* `Ok`. The attempt of `K0` is `number` 1, `started_at` T0, `ended_at` T0, `reason` `start_failed` and a `detail` that begins with `cannot start the wrapper: ` and ends with `no such program`; it has no process. The events are exactly `start notify_failed.0`, `start notify_failed.1`. The launch of `K1` has the id `ID(0, 1)`. When `start K1` was seen, `PLACE(ID(0, 0))` did not exist. After the answer `COMMANDS` is a folder that holds nothing. *Checks:* XA4, XA6, XR1, XL2, XP1.

## Acceptance cases, `engine_notice`: the checks of a start

**14. The secrets reach the command and its mask, and are fetched after the place is made.** *Start:* S_SECRET; `fixture.provider.watch(PLACE(ID(0, 0)))`. *Action:* the call with `NOTE`; `K0` ends with code 0 at T0 + 5 s; `K1` ends with code 0 at T0 + 6 s. *Expect:* `Ok`. The events are exactly `fetch`, `start notify_failed.0`, `start notify_failed.1`. The `fetch` has the space `demo`, the names `[ZED_TOKEN, HOOK_TOKEN]` and `watched` `Some(true)`: the place was a folder when the provider was called. `env` of `K0` is `ENV(w, TEXT)` and `HOOK_TOKEN` = `HOOK_VALUE` and `ZED_TOKEN` = `ZED_VALUE`; its `mask` is `[HOOK_VALUE, ZED_VALUE]`, the order of the names. `env` of `K1` is `ENV(w, TEXT)` and its `mask` is empty. The `Debug` text of the report holds neither value. *Catches:* an engine that fetches before it has a place, and so holds a value while the store works; one that asks the provider for a command without secrets. *Checks:* XS1, XS2, XS3, XS5, XA2.

**15. Secrets that cannot be fetched.** *Start:* S_SECRET; `fixture.provider.refuse()`; `fixture.provider.watch(PLACE(ID(0, 0)))`. *Action:* the call with `NOTE`; when `start K1` is seen the test looks at the disk; `K1` ends with code 0 at T0 + 5 s. *Expect:* `Ok`. The attempt of `K0` is `number` 1, `started_at` T0, `ended_at` T0, `reason` `start_failed` and a `detail` that begins with `cannot fetch the secrets: `; it has no process. The events are exactly `fetch`, with `watched` `Some(true)`, and `start notify_failed.1`: the launcher was not called for `K0`. The launch of `K1` has the id `ID(0, 1)`. When `start K1` was seen, `PLACE(ID(0, 0))` did not exist. After the answer `COMMANDS` holds nothing. *Checks:* XS2, XA6, XR1, XL2, XP1.

**16. A secret with a reserved name.** *Start:* S_RESERVED; the provider has `HOOK_TOKEN`, `PERO_X` and `PERO_Y`, each with a value that holds `not-real`. *Action:* the call with `NOTE`; when `start K1` is seen the test looks at the disk; `K1` ends with code 0 at T0 + 5 s. *Expect:* `Ok`. The attempt of `K0` is `number` 1, `started_at` T0, `ended_at` T0, `reason` `start_failed`, `detail` exactly `the secret PERO_Y has a reserved name and cannot be passed to a step`, no process. The events are exactly `start notify_failed.1`: no `fetch`. The launch of `K1` has the id `ID(0, 0)`, and when it was seen `COMMANDS` held that one entry. *Catches:* an engine that names the reserved name that sorts first; one that makes a place for a command it refuses. *Checks:* XS4, XA2, XA6, XP4.

**17. A working directory below the source root.** *Start:* S_SRC; the folder `ROOT/clone/ops` (`fixture.folder("clone/ops")`). *Action, first form:* the call with `NOTE.source_root(ROOT/clone)`; `K0` ends with code 0 at T0 + 5 s; `K1` ends with code 0 at T0 + 6 s. *Expect:* `Ok`, both succeeded; `workdir` of the launch of `K0` is `ROOT/clone/ops`, and that of `K1` is `ROOT/apps`. *Second form:* the call with `NOTE`, without a source root; `K1` ends with code 0 at T0 + 5 s. *Expect:* the attempt of `K0` is `number` 1, `started_at` T0, `ended_at` T0, `reason` `start_failed`, `detail` exactly `cannot find the working directory: the working directory "./ops" is relative to the source of the workflow, and the workflow has no source root`, no process. The events are exactly `start notify_failed.1`, and its launch has the id `ID(0, 0)`. *Third form:* the notice is `NOTE.source_root(ROOT/elsewhere).source_root(ROOT/clone)`. *Expect:* as the first form: the last call wins. *Checks:* XA2, XA6, XP4, XC6, 4.2.

**18. A working directory that is not found.** *Start:* S_NOWHERE. *Action:* the call with `NOTE`; `K1` ends with code 0 at T0 + 5 s. *Expect:* `Ok`. The attempt of `K0` is `number` 1, `started_at` T0, `ended_at` T0, `reason` `start_failed` and a `detail` that begins with `cannot find the working directory: `; no process. The events are exactly `start notify_failed.1`; its launch has the id `ID(0, 0)`. *Checks:* XA2, XA6, XP4, XL2.

**19. The place cannot be made.** *Start:* S_SECRET. The test makes the folder `ROOT/data` and writes a regular file with the bytes `x` at `COMMANDS`. *Action:* `notify_failed(NOTE)`, awaited through `within`: no command is launched, so the call answers by itself. *Expect:* `Ok` with two commands. Each attempt is `number` 1, `started_at` T0, `ended_at` T0, `reason` `start_failed` and a `detail` that begins with `cannot make the place of the command: `; no process. The list of events is empty: no launch, and no `fetch` for `K0`, whose secrets come after its place. `COMMANDS` is the file with its bytes. *Catches:* an engine that answers with an error of the call, or that stops the list at the first refusal of the store. *Checks:* XP2, XA2, XA6, XL2, XC4.

**20. A taken id gives the next one.** *Start:* S_ONE. The test calls `fixture.files.create_command(&ID(0, 0))` itself. *Action:* the call with `NOTE`; `K0` ends with code 0 at T0 + 5 s. *Expect:* `Ok`, one command that succeeded. Its launch has the id `ID(0, 1)` and the files of `PLACE(ID(0, 1))`. After the answer `COMMANDS` holds exactly the entry `ID(0, 0)`, the place of the test. *Catches:* an engine that removes a place it did not make. *Checks:* XP2, XP3, XR1, XR3.

**21. Sixteen taken ids end one command, and the count goes on.** *Start:* S_PAIR. The test calls `fixture.files.create_command` for `ID(0, 0)` to `ID(0, 15)`. *Action:* the call with `NOTE`; `K1` ends with code 0 at T0 + 5 s. *Expect:* `Ok`. The attempt of `K0` is `number` 1, `started_at` T0, `ended_at` T0, `reason` `start_failed`, `detail` exactly `no free command id after 16 tries`, no process. The events are exactly `start notify_failed.1`. Its launch has the id `ID(0, 16)`, which is `RunId::new(T0, 23)`, `2026-12-25T03-00-00Z_000n`. After the answer `COMMANDS` holds exactly the sixteen entries of the test. *Catches:* an engine that starts the count again for every command and so gives `K1` sixteen taken ids too; one that tries without a bound. *Checks:* XP1, XP2, XP3, XL2, XA6.

## Acceptance cases, `engine_notice`: the task, and values

**22. Two calls at once do not share a place, and a later equal call runs the list again.** *Start:* S_ONE. *Action:* two calls with `NOTE`, each in its task; the test waits for two events `start notify_failed.0` (`seen_times`) and looks at the launches; it ends both commands with code 0 at T0 + 5 s, each through its own launch, and awaits both answers. Then a third call with `NOTE`; its `K0` ends with code 0 at T0 + 6 s. *Expect:* the two launches have the ids `ID(0, 0)` and `ID(0, 1)`, as a set, and different result files; both places were folders at that moment. Both answers are `Ok` with one command that succeeded. The third call launched `K0` again, with the id `ID(5, 0)`, and answered `Ok`. After it `COMMANDS` holds nothing. *Catches:* an engine that remembers a notice and stays silent for an equal one. *Checks:* XT5, XP2, XN4.

**23. A call that is dropped still runs every command and removes every place.** *Start:* S_PAIR. *Action:* the test starts the call with `NOTE` in a task, waits for `start K0`, aborts the task and awaits its handle, which answers that the task was cancelled. Nothing follows, and `PLACE(ID(0, 0))` is still a folder. `K0` ends with code 0 at T0 + 5 s; the test waits for `start K1`; `K1` ends with code 0 at T0 + 6 s; the test gives the runtime 32 turns. *Expect:* the events are exactly `start notify_failed.0`, `start notify_failed.1`; the launch of `K1` has the id `ID(5, 1)`; at the end `COMMANDS` is a folder that holds nothing. *Catches:* an engine that runs the list inside the future of the call, which would leave the place of `K0` and never start `K1`. *Checks:* XT1, XT2, XR1.

**24. The values of the interface.** *Action and expect:*

- `NOTICE_ID_TRIES` is 16 and `NOTICE_TEXT_MAX` is 4096.
- `NoticeCommand::new(key, attempt)` has these two as its public members. `succeeded()` is `true` for an attempt without a reason, also when its exit code is 3, and `false` for one with the reason `lost`.
- `NoticeReport::new(commands)` has them as its public member, in their order.
- Two notices that are built alike are equal. A notice differs from one with another space, another text, another entropy, a workflow, or a source root. A notice is `Clone` and `Debug`.
- The texts: `NoticeError::UnknownSpace { space: demo }` is `the space demo is not known`; `NoticeError::Gone { space: demo }` is `the task of the notification of the space demo ended without an answer`; `NoticeCommandError::IdsTaken { tried: 16 }` is `no free command id after 16 tries`; `NoticeCommandError::ForeignResult { step: notify_failed.1, attempt: 2 }` is `the result is of the command notify_failed.1, attempt 2`; `NoticeCommandError::Place(…)` with a `CommandError::NotOwned` inside is `cannot make the place of the command`, and its `source()` is `Some`.

*Checks:* 4.2, 4.3, XE6.

**25. The engine sets no timer and stops nothing.** *Start:* S_ONE. *Action:* the call with `NOTE`; the test waits for `start K0`, sets the clock to T0 + 1 day, which is far beyond the timeout of 30 s and the grace, and gives the runtime 32 turns. Then `K0` ends with `signaled` 15 and `stop` `timeout` at T0 + 1 day + 1 s. *Expect:* after the 32 turns the task of the call has not finished, the events are exactly `start notify_failed.0`, and `PLACE(ID(0, 0))` is a folder. After the end: `Ok`; the attempt of `K0` is `number` 1, `started_at` T0, `ended_at` T0 + 1 day + 1 s, `signal` 15, `reason` `timeout`, the process. No event `stop …` is in the list; the fixture checks that when it is dropped. *Catches:* an engine with a deadline of its own, which would call the stopper or give the command up as lost when the timeout has passed. *Checks:* XT3, XE3.

**26. A launcher that names no process.** *Start:* S_ONE; `fixture.launcher.without_process()`. *Action:* the call with `NOTE`; `K0` ends with code 0 at T0 + 5 s. *Expect:* `Ok`; the attempt of `K0` is `number` 1, `started_at` T0, `ended_at` T0 + 5 s, `exit_code` 0, and it has no process. *Checks:* XA5.

## Acceptance cases, `engine_notice_real`: a real wrapper

Both cases start from `Real::with_space_file(body, space file)` of the frozen file `tests/acceptance/tests/engine_core_real/support.rs` (TN3), with the body `steps:`, `  - {id: a, run: echo a}`, and use `real.engine()`. `APPS` is the apps root of the sandbox and `DATA` its data root. The call is awaited through `within`. Every command ends by itself at once; no case asserts a time (TN8).

| Name | Text |
| --- | --- |
| R_TWO | `[vars]`<br>`TEAM = "data"`<br>(an empty line)<br>`[[notify.failed]]`<br>`run = 'env > seen.txt'`<br>`timeout = "30s"`<br>(an empty line)<br>`[[notify.failed]]`<br>`run = 'test "$HOOK_TOKEN" = "hook-206-not-real" && exit 3'`<br>`timeout = "30s"`<br>`secrets = ["HOOK_TOKEN"]` |
| R_SRC | `[[notify.failed]]`<br>`run = 'echo "[$PERO_WORKFLOW][$PERO_EVENT]" > where.txt'`<br>`timeout = "30s"`<br>`workdir = "./ops"` |

**27. Two real commands: the environment, a secret, a failure, and nothing kept.** *Start:* R_TWO; the provider has `HOOK_TOKEN` = `hook-206-not-real`. `BEFORE` is `pero_acceptance::tree(DATA)`. *Action:* `real.engine().notify_failed(Notice::new(demo(), TEXT, 7).workflow(w()))`. *Expect:* `Ok` with two commands. The first has the key `notify_failed.0`, `succeeded()`, `exit_code` 0 and a process. The second has the key `notify_failed.1`, the reason `exit_code` and `exit_code` 3, which it gives only when the secret arrived. The file `APPS/seen.txt` has one line `NAME=value` for every variable that the command saw: every entry of `ENV(w, TEXT)` with `PATH` = `/usr/bin:/bin`, and `PERO_VAR_TEAM` = `data`, is among them, and every other name is one of `PWD`, `OLDPWD`, `SHLVL` and `_`, which `sh` sets itself. So no variable of a run, no `HOOK_TOKEN` of the other command and no variable of the test process reached it. The provider was asked once, for `[HOOK_TOKEN]`. `tree(DATA)` is `BEFORE` and the one entry `commands`, a folder. No file below `DATA` holds the bytes of the secret value. *Checks:* XA3, XA5, XV3, XS1, XS2, XS5, XE3, XL2, XR1, XN3.

**28. A real command below the source root, without a workflow.** *Start:* R_SRC; the test makes the folder `clone/ops` beside `APPS`, in the sandbox. `BEFORE` is `tree(DATA)`. *Action:* `notify_failed(Notice::new(demo(), TEXT, 7).source_root(the folder clone))`. *Expect:* `Ok` with one command that succeeded. The file `clone/ops/where.txt` holds `[][notify_failed]` and a line feed. `tree(DATA)` is `BEFORE` and the entry `commands`. *Checks:* XA2, XA3, XV1, XC6, XN3.

## Unit cases, `pero-engine`

The developer writes them in `crates/pero-engine/src/tests/`, with stand-ins of that folder. Where a case pins an order that no statement gives, the test says so in a comment (9.3).

**29. A command without a timeout does not start.** *Start:* no loaded space has such a command (XA2), so the test calls the function of `notice.rs` that runs one command, with a `Hook` whose `timeout` is `None`. *Expect:* the attempt is `number` 1, `ended_at` equal to `started_at`, `reason` `start_failed`, `detail` `the step notify_failed.0 has no timeout`; no call of the store, of the provider and of the launcher. *Checks:* XA2, XA6.

**30. The store is asked exactly what the statements say.** *Start:* a recording `CommandStore` around a `FileStore`; a space with two commands. *Action, first form:* both commands end with a result. *Expect:* the calls are `create_command`, `command_result`, `remove_command` for the first id, then the same three for the second, each once; `command_log` and `sweep_commands` are never called. *Second form:* the launcher refuses the first command. *Expect:* for it `create_command` and `remove_command`, and no `command_result`. *Checks:* XE2, XR1, XN2, XL3.

**31. A removal that fails.** *Start:* the recording store answers the first `remove_command` with an error. *Expect:* the report is what it is without the failure; `remove_command` is called once for that id; the second command starts; one line at `warn` names the space, the id and the line of the error. *Checks:* XR2, XI4.

**32. An error of the store that is not `IdTaken`, and the count of the ids.** *First form:* the store answers the first `create_command` with `CommandError::NotAFolder`. *Expect:* one call of `create_command` for that command; its `detail` is `cannot make the place of the command: ` and the text of the error; the second command is tried. *Second form:* the store answers `IdTaken` twice and then `Ok` for the first command. *Expect:* the ids of the calls are number 0, 1 and 2; the second command asks for number 3. *Checks:* XP1, XP2.

**33. The method is there on an engine with every collaborator replaced.** *Start:* an engine on which every `with_…` method that `Engine` has was called: `with_gate` and `with_history` on this branch, and `with_checker` once 205 is merged. *Action:* `notify_failed` with a space without a default command. *Expect:* it compiles and answers `Ok` with an empty report. *Catches:* an `impl` block that leaves a type parameter of `Engine` at its default, so that the engine of the daemon has no such method (section 7). *Checks:* XD6.

**34. A task that ends without an answer.** *Start:* a launcher stand-in whose `start` panics. *Action:* `notify_failed` for a space with one command. *Expect:* `Err(NoticeError::Gone { space })` with the space of the notice. *Checks:* XC5.

**35. The lines of the log.** *Start:* a capturing logger. *Expect:* a call with two commands, of which one ends with code 3, writes one line at `info` with the space, the workflow and the number 2, and one line at `warn` with the space, the workflow, the key, `exit_code`; a lost command adds its detail to its line; a wait that fails writes one more line at `warn` with the key and the line of the error. A call for an unknown space and a call with an empty list write no line. No line holds the command text, the text of the notice, a value of a variable or a secret value. *Checks:* XI1, XI2, XI3, XI5, XC1, XC3, XE1.

**36. The bounds are the three of the specification.** *Start:* an `Engine` built in the test by a struct literal, with a store that implements `CommandStore` and neither `RunStore` nor `WorkflowStore`, a gate that is no `Gate` and a history that is no `HistoryStore`. *Action:* `notify_failed` on it. *Expect:* it compiles and runs one command to its end. *Catches:* a wider bound on the block, and a body that reaches for the gate or the history. *Checks:* 4.2, XN1, XD6.

**37. A runtime that is dropped stops nothing and removes nothing.** *Start:* a plain test that builds its own local runtime; a recording store and a recording launcher. *Action:* the call is started, the test runs the runtime until the command is launched, and drops the runtime. *Expect:* the stopper of the stand-in was never called, `remove_command` was not called, and the place is still on disk. *Checks:* XT6, XT3.

## Reading cases

**38. The `impl` block.** It is in `crates/pero-engine/src/notice.rs`, names every type parameter that `Engine` has, and has exactly the bounds `S: CommandStore + 'static`, `P: SecretProvider + 'static`, `L: StepLauncher + 'static`. `notify_failed` takes `self` apart with a struct pattern that names every member of `Engine` and has no `..`, under a comment that says what a task with a new collaborator does there. *Checks:* 4.2, XD6.

**39. Nothing that exists is changed.** The diff against main in `crates/pero-engine` is: the new file `src/notice.rs`; in `src/lib.rs` the line `mod notice;`, the exports and the text at the head; files under `src/tests/`. No existing `impl` block, trait, public type, public signature or error enum is different. `Engine::new` has its signature and its bounds. *Checks:* XD5, section 10.

**40. Nothing blocks the thread of the runtime.** The lookup of the working directory runs in `tokio::task::spawn_blocking`; the three store methods are awaited in place; the start and the wait are awaited. `notice.rs` has no `std::fs`. *Checks:* XT4, XD1.

**41. What the code does not name.** `notice.rs` has no `command_log`, `sweep_commands`, `stopper`, `StopFn`, `sleep`, `sleep_until`, `send_signal`, `std::process`, `std::env`, and calls no method of `RunStore`, `WorkflowStore`, `HistoryStore` or `Gate`. Every moment comes from the clock of the engine. *Checks:* XN1, XN2, XT3, XD2, XD3.

**42. Secret values and the log.** `SecretValue::expose()` is called only where `env` and `mask` of the launch are built, and the values are moved into the launch. No `log` macro has the command text, a value of the environment, the text of the notice or a secret value among its arguments; every text of an error in a line or in a `detail` comes from `error_line`. *Checks:* XS5, XI5.

**43. Nothing is held.** `Engine` has no new member; the crate has no new `static` and no cache; what a call holds lives in its task. *Checks:* XD4, XN4.

**44. The acceptance targets.** `engine_notice` and `engine_notice_real` take their `support` module in with `#[path]` from the frozen files, with `#[allow(dead_code)]` on that line, and those files are unchanged. Nothing else under `tests/acceptance/` is changed. No test names `adopt` or `with_checker`, and none matches an error enum of the engine exhaustively. *Checks:* TN2, TN3, TN10, TN11.

## Command cases

Every run of an engine test has a time limit.

**45.** `cargo test -p pero-engine --lib` passes. *Checks:* the unit cases.

**46.** `cargo test -p pero-acceptance --test engine_notice` passes. *Checks:* the cases 1 to 26.

**47.** `cargo test -p pero-acceptance --test engine_core --test engine_retries --test engine_hooks` passes, and `git diff --exit-code main -- tests/acceptance/tests/engine_core tests/acceptance/tests/engine_retries tests/acceptance/tests/engine_hooks tests/acceptance/tests/engine_core_real tests/acceptance/tests/engine_retries_real tests/acceptance/tests/engine_hooks_real` shows nothing. *Checks:* XD5, the frozen stand-ins.

**48.** `cargo test -p pero-acceptance --test engine_notice_real --test engine_core_real --test engine_retries_real --test engine_hooks_real` passes, with a time limit of at least ten minutes and without being interrupted (200 Q7). Afterwards `pgrep -fl "pero wrapper"` finds nothing that the session started (200 Q5). *Checks:* the cases 27 and 28, TN8.

**49.** `scripts/check.sh` passes.

**50.** `git diff --exit-code main -- crates/pero-engine/Cargo.toml Cargo.lock Cargo.toml` shows nothing, and `git diff --stat main -- crates` names only files under `crates/pero-engine/src`. *Checks:* section 10.

## Statements without a case of this task

- XO1 to XO7 (section 6) say what the merged parts do with a command that a daemon left running; this task builds nothing for them. The sweep, the wrapper in a place that was removed under it and the silence of `pero prune` are cases of 117.
- XB1 to XB8 (section 8) bind the tasks 222 and 300, whose designs turn them into cases.
- XT4 and XD1 to XD5 are reading cases (38 to 43), because a test cannot show what code does not do.

## Statements and their cases

| Statements | Cases |
| --- | --- |
| XC1 to XC7 | 1, 2, 3, 4, 5, 8, 17, 19, 28, 34, 35 |
| XL1 to XL3 | 1, 8, 10, 12, 13, 15, 18, 19, 21, 27, 30 |
| XA1 to XA6 | 1, 13 to 19, 21, 26, 27, 28, 29 |
| XP1 to XP5 | 1, 5, 13, 15 to 22, 32 |
| XV1 to XV3 | 1, 5, 6, 7, 27, 28 |
| XS1 to XS6 | 1, 5, 14, 15, 16, 27, 42 |
| XE1 to XE6 | 1, 8 to 12, 24, 25, 27, 30, 35 |
| XR1 to XR3 | 1, 10, 12, 13, 15, 20, 23, 27, 30, 31 |
| XN1 to XN4 | 4, 22, 27, 28, 30, 36, 41, 43 |
| XT1 to XT6 | 3, 22, 23, 25, 37, 40, 41 |
| XI1 to XI5 | 31, 35, 42 |
| XD1 to XD6 | 33, 36, 38 to 43, 47 |
| TN2, TN3, TN10, TN11 | 4, 44 |
