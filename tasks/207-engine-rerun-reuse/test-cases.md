# 207-engine-rerun-reuse: test cases

Design iteration 1. The statements are those of `spec.md`, section 5; the harness is its section 11.

Cases 1 to 57 are acceptance tests of the target `engine_rerun`. Case 58 is the acceptance test of the target `engine_rerun_real`. U1 to U12 are unit tests of `pero-engine`, left to the developer. One frozen case of 203 changes as `spec.md`, section 7, says; it is listed at the end.

## Words of the cases

- `B(s)`: the base of TR2, created `s` seconds before T0. “Base W, S: states” seeds it with the body W, the run status S and these step states; a step that is not named keeps the state `waiting`. The states are written as in the frozen kit: `a: success`, `b: failed`, `c: not_run`, `a: lost`, `b: open(P1)` (status `running`, one open attempt with the process `p1()`), `b: lost(P1)`, `a: reused(R)` (status `reused`, `reused_from` R, no attempt).
- Every `success` state of a base has its output folder with `made.txt` (TR2) unless the case says otherwise.
- `rerun(B, x)`: TR3. The new run is `RID`.
- `OUT(R, x)`: the output folder of the step `x` of the run `R`, from `RunStore::step_files` of the fixture's store.
- *Nothing was written*: the list of events of the fixture is empty, and `Fixture::data_tree()` is what it was before the call.
- *The quartet of `k`*: `k waiting`, `k running`, `start k`, `k running`, as in the frozen kit; for a step the first of the four is missing, because `create_run` wrote its state.
- `HEAD_LK3(x, R)`: the text `the output of the step x, reused from the run R, cannot be reached at `, with which the `detail` of the attempt begins.

Bodies that the target defines:

- `PARAMS2`: `params:` `region: {type: string, default: eu}`, `limit: {type: number, default: 5}`, `mode: {type: string, default: x}`; `steps:` `{id: a, run: echo a}`.
- `PARAMS3`: `params:` `region: {type: choice, choices: [eu, apac], default: eu}`; `steps:` `{id: a, run: echo a}`.
- `ONLY_AB`: `steps:` `{id: a, run: echo a}`, `{id: b, run: echo b, needs: [a]}`.
- `READS`, for case 58: `a` runs `echo made > "$PERO_OUTPUT_DIR/made.txt"`; `b` needs `a` and runs `cat "$PERO_INPUTS_DIR/a/output/made.txt" > "$PERO_OUTPUT_DIR/copy.txt"`.

## The call and the new run

| # | Start | Action | Expected | Statements |
| --- | --- | --- | --- | --- |
| 1 | `CHAIN` accepted. Base `CHAIN`, `failed`: `a: success`, `b: failed`, `c: not_run`, as `B(60)` | `rerun(B, b)` | `Ok`. The summary: run `RID`, status `queued`, run attempt 2, trigger `rerun` with `B(60)` and `b`, the interval of the base, started by `alice()`. The store holds: the run state `queued`; `a` with the status `reused`, `reused_from` `B(60)`, no attempt and no invocation; `b` and `c` `waiting` with nothing else. The events are exactly `create`. Nothing is at `OUT(RID, a)`. Every file of the folder of `B(60)` has its bytes | RR1, RR3, RR6, NR1, NR2, NR3, NR7, RU3, RU4 |
| 2 | As case 1, after the call | `b` ends with code 0 at T0 + 1 s, `c` with code 0 at T0 + 2 s | The run ends `success`. The events: `create`, `run running`, the quartet of `b`, `b success`, the quartet of `c`, `c success`, `run success`. No `start a` and no write of `a`; the stored state of `a` is the one of case 1 | NR8, NR9 |
| 3 | `CHAIN` accepted. Base as case 1, but its context has the interval from T0 − 3 days to T0 − 2 days and the run attempt 3 | `rerun(B, b)` | The context of `RID` has that interval and the run attempt 4 | NR3 |
| 4 | `CHAIN` accepted. Base `CHAIN`, `success`: all three `success` | `rerun(B, a)` | `Ok`; `a`, `b` and `c` are `waiting`, none is `reused`, no state has `reused_from` | RU3, RU7, BA3 |
| 5 | As case 4 | `rerun(B, c)` | `a` and `b` are `reused` from `B(60)`; `c` is `waiting` | RU3 |
| 6 | As case 1, and a finished run with the id `RID` is seeded as well | `rerun(B, b)` | `Ok`; the new run has the id `RunId::new(T0, 8)`, and its three step states carry that id | RR4 |
| 7 | As case 1; `RecStore::fail_create` | `rerun(B, b)` | `Err(Create)`. No run folder of `RID`; no write but the refused creation; the gate and the launcher were not called | RR1, RR5 |
| 8 | As case 1 | `rerun(B, b)`; the clock is set to T0 + 1 s; `rerun(B, b)` again | Both `Ok`, with two ids; both contexts have the run attempt 2 and name `B(60)` | NR3, spec KL4 |

## Refusals

For every case of this part: nothing was written, `is_alive` was never asked unless the case says so, and no gate was asked.

| # | Start | Action | Expected | Statements |
| --- | --- | --- | --- | --- |
| 9 | `CHAIN` accepted | `rerun` of a run of the space `other` | `Err(UnknownSpace)` with `other` | RR1 |
| 10 | Nothing accepted (`Kit::bare`). Base as case 1 | `rerun(B, b)` | `Err(NoWorkflow)` | RR1 |
| 11 | As case 1; the store refuses the read of the accepted workflow, with `RecStore::fail_accepted` as the frozen case of `engine_core` for `StartRunError::ReadWorkflow` uses it | `rerun(B, b)` | `Err(ReadWorkflow)` | RR1 |
| 12 | `CHAIN` accepted; no run `B(60)` | `rerun(B, b)` | `Err(NoRun)` with the address `B(60)`; its text is `the workflow w of the space demo has no run ` and the id | RR1, BA2 |
| 13 | As case 1; the test renames the folder of `B(60)` to the name that 113 PR3 gives a run that is moved aside, `.<run id>.removed` in the same folder | `rerun(B, b)` | `Err(NoRun)` | BA2 |
| 14 | As case 1. Then the same with a base whose status is `running` | `rerun(B, x)` | `Err(NoStep)` with `w` and `x`, both times; the text is `the workflow w has no step x` | RR1 |
| 15 | `CHAIN` accepted. Base `CHAIN` with the status `queued`; then `running`; then `needs_attention` (three tests) | `rerun(B, b)` | `Err(NotFinished)` with that status; the text is `the run <id> of the workflow w is not finished and cannot be the base of a rerun` | BA3 |
| 16 | `CHAIN` accepted. Base `CHAIN`, `cancelled`: `a: success`, `b: not_run`, `c: not_run` | `rerun(B, b)` | `Ok`; `a` `reused`, `b` and `c` `waiting` | BA3, BA4 |
| 17 | As case 1; the test removes the context file of `B(60)` | `rerun(B, b)` | `Err(NoContext)` | RR1 |
| 18 | As case 1; bytes that are no JSON in the run state of `B(60)`; then in its context; then in the state of `a` (three tests) | `rerun(B, b)` | `Err(ReadBase)` with the address `B(60)`, each time | RR1 |
| 19 | As case 1, but the context of the base has the run attempt `u32::MAX` | `rerun(B, b)` | `Err(LastAttempt)`; the text is `the run <id> of the workflow w has the largest run attempt and cannot be the base of a rerun` | RR1 |
| 20 | `CHAIN` accepted. (a) No run `B(60)`, step `x`. (b) Base with the status `running` and the run attempt `u32::MAX`, step `b` | `rerun` | (a) `Err(NoRun)`. (b) `Err(NotFinished)` | RR1 |

## A wrapper that still runs

| # | Start | Action | Expected | Statements |
| --- | --- | --- | --- | --- |
| 21 | `CHAIN` accepted. Base `CHAIN`, `cancelled`: `a: success`, `b: open(P1)`, `c: waiting`. The script: P1 is alive | `rerun(B, c)` | `Err(StepAlive)` with `B(60)` and `b`. P1 was asked once. Nothing was written | BA6, RR5 |
| 22 | As case 21; the script: P1 is gone | `rerun(B, c)` | `Ok`; `a` `reused`, `b` and `c` `waiting`. P1 was asked once | BA6, RU2 |
| 23 | As case 21; the script: P1 is unknown | `rerun(B, c)` | `Ok`, as case 22 | BA6 |
| 24 | `CHAIN` accepted. Base `CHAIN`, `cancelled`: `a: success`, `b: lost(P1)`, `c: not_run`. The script: P1 is alive | `rerun(B, b)` | `Err(StepAlive)` with `b` | BA6 |
| 25 | (a) `ONLY_AB` accepted. Base `CHAIN`, `cancelled`: `a: success`, `b: success`, `c: open(P1)`; P1 is alive. (b) `CHAIN` accepted. Base `CHAIN`, `failed`: `a: success`, `b: failed` with an ended attempt that has the process P1 and the exit code 1; P1 is alive | (a) `rerun(B, b)`. (b) `rerun(B, b)` | Both `Ok`. P1 was asked 0 times in both | BA6, RU6 |

## Which steps are reused

| # | Start | Action | Expected | Statements |
| --- | --- | --- | --- | --- |
| 26 | `JOIN` accepted. Base `JOIN`, `failed`: `a: failed`, `b: failed`, `c: not_run` | `rerun(B, a)` | `Ok`; all three `waiting`: `b` runs again although it is neither the chosen step nor behind it | RU2, RU3 |
| 27 | `FORK` accepted. Base `FORK`, `failed`: `a: success`, `b: failed`, `c: not_run` | `rerun(B, b)` | `a` `reused` from `B(60)`; `b` and `c` `waiting` | RU3, RU4 |
| 28 | `DIAMOND` accepted. Base `DIAMOND`, `failed`: `a: success`, `b: success`, `c: failed`, `d: not_run` | `rerun(B, c)` | `a` and `b` `reused`; `c` and `d` `waiting` | RU3 |
| 29 | `CHAIN` accepted. Base `CHAIN`, `failed`: `a: failed`, `b: not_run`, `c: not_run` | `rerun(B, c)` | All three `waiting` | RU2, RU3 |
| 30 | `FORK` accepted. Base `FORK`, `failed`: `a: lost`, `b` with the status `reused` and no `reused_from`, `c: waiting` | `rerun(B, c)` | All three `waiting` | RU2 |
| 31 | `CHAIN` accepted. Base as case 4. (a) The folder `OUT(B, a)` is not created. (b) A symbolic link to an existing folder stands at `OUT(B, a)` | `rerun(B, c)` | In both: `a` and `b` are `waiting`, `c` is `waiting` | RU1, RU3 |
| 32 | `CHAIN` accepted. `B(120)`: `CHAIN`, `failed`: `a: success`, `b: failed`, `c: not_run`. `B(60)`: `CHAIN`, `failed`: `a: reused(B(120))`, `b: success`, `c: failed`, run attempt 2 | `rerun(B(60), c)` | `a` `reused` from `B(120)`; `b` `reused` from `B(60)`; `c` `waiting`; the run attempt is 3. After the launch of `c`, the link of `a` names `OUT(B(120), a)` and that of `b` names `OUT(B(60), b)` | RU1, RU4, NR3, LK1 |
| 33 | As case 32, but nothing is seeded as `B(120)` | `rerun(B(60), c)` | `a` and `b` are `waiting` (`b` needs `a`), `c` is `waiting` | RU1, RU3, LK7 |
| 34 | `CHAIN` accepted, then version 2 is `DIAMOND`. Base `CHAIN`, `success`: all three `success`, with the version 1 in its context | `rerun(B, b)` | `a` `reused`; `b` `waiting`; `c` `reused` (it has no needs in version 2); `d` `waiting` (the base has no state of it). The context has the version 2 | BA5, RU3, RU6, NR5 |
| 35 | `DIAMOND` accepted, then version 2 is `CHAIN`. Base `DIAMOND`, `success`: all four `success` | `rerun(B, c)` | `a` and `b` `reused`, `c` `waiting`; the new run has no state of `d` | RU6, NR2 |

## Parameters and the version

| # | Start | Action | Expected | Statements |
| --- | --- | --- | --- | --- |
| 36 | `PARAMS` accepted. Base `PARAMS`, `failed`: `a: failed`; its context has `region` `us` and `overridden` with `region` | `rerun(B, a)` | The context: `region` `us`, `limit` 3, `full` false; `overridden` is `region` alone | NR4 |
| 37 | As case 36, then version 2 is `PARAMS2` | `rerun(B, a)` | The context: `region` `us`, `limit` 5, `mode` `x`, no `full`; `overridden` is `region` alone | NR4 |
| 38 | As case 36, then version 2 is `PARAMS3` | `rerun(B, a)` | `Err(Param)` with `B(60)` and `region`. Nothing was written | NR4, RR5 |
| 39 | `CHAIN` accepted without a source root; base as case 1; then `Fixture::accept(DIAMOND, Some(S))` with a folder `S` of the fixture | `rerun(B, b)` | The context has the version 2, the hash of `HEAD` + `DIAMOND` and the source root `S`; the workflow copy of `RID` is those bytes | NR5 |

## The output of a reused step

| # | Start | Action | Expected | Statements |
| --- | --- | --- | --- | --- |
| 40 | As case 1, after the call | The test waits for the launch of `b` | `OUT(RID, a)` is a symbolic link whose text is `OUT(B(60), a)`; the file `made.txt` read through it holds `a`; `PERO_INPUTS_DIR` of the launch of `b` is the steps folder of `RID`; nothing was at `OUT(RID, a)` right after the call (case 1) | LK1, LK5, RR3 |
| 41 | As case 1, after the call | The test removes the folder of `B(60)` with `std::fs::remove_dir_all`, then awaits the end of the run | The run ends `failed`. `b` is `failed` with one attempt: the reason `start_failed`, a `detail` that begins with `HEAD_LK3(a, B(60))`, no process. `c` is `not_run`. The launcher was never called | LK3, LK7 |
| 42 | `CHAIN` accepted. Base as case 4. `rerun(B, c)` answered | The test removes `OUT(B(60), a)`, then `c` ends with code 0 | `c` is launched and the run ends `success`: `c` names `b` alone | LK4 |
| 43 | `JOIN` accepted. Base `JOIN`, `failed`: `a: success`, `b: success`, `c: failed`. `rerun(B, c)` answered. (a) The test removes `OUT(B(60), b)`. (b) It removes both output folders | The end of the run | `c` is `failed` with `start_failed`; the `detail` begins with `HEAD_LK3(b, B(60))` in (a) and with `HEAD_LK3(a, B(60))` in (b) | LK3 |
| 44 | Nothing accepted. Seeded, as the changed frozen case 21 of `engine_adopt` was before: the run `RID` of `CHAIN`, `running`, with `a: reused(R0)` for the run `R0` = `2026-12-24T03-00-00Z_0007`, which does not exist | `adopt` at T0 + 100 s | `Ok(Driven)`. The run ends `failed`: `b` `failed` with `start_failed` and a `detail` that begins with `HEAD_LK3(a, R0)`; `c` `not_run`; `a` unchanged. The launcher was never called | LK3, RS4 |
| 45 | As case 1, after the call and before the test awaits anything | The test creates a folder at `OUT(RID, a)`; then `b` ends with code 0 and `c` with code 0 | `b` is launched; `OUT(RID, a)` is still a folder and no link; the run ends `success` | LK2 |
| 46 | `PAIR` accepted. Base `PAIR`, `failed`: `a: success`, `b: failed`. `rerun(B, b)` answered | The test removes the folder of `B(60)`; `b` ends with code 0; the entry `always.0` ends with code 0 | `b` is launched: it names no step. The run ends `success`, and `always.0` was launched: an entry is not checked | LK4, HN1 |
| 47 | As case 2, after the end of the run | `PruneStore::remove_run(RID, T0 + 1 day)` of the `FileStore` of the fixture | The answer is `RunRemoval::Removed`, and the folder of `RID` is gone. `OUT(B(60), a)` is a folder, and `made.txt` in it holds `a` | LK7 |
| 48 | `POOL` accepted. Base `POOL`, `failed`: `a: success`, `b: failed`, `c: success`. The engine has the gate by hand | `rerun(B, b)`; then the run is granted; then `b` | Before the grant the events are `create` and `ask run`, and nothing is at `OUT(RID, a)`. After it: `run running`, `ask b`. The list never holds `ask a` or `ask c`. After the grant of `b` and its end with code 0 the run ends `success` | NR8, LK1, RR3 |

## Restart

| # | Start | Action | Expected | Statements |
| --- | --- | --- | --- | --- |
| 49 | `CHAIN` accepted. Base as case 1. Seeded: the run `RID` as case 1 left it on disk, `queued`, without a link | `adopt` at T0 + 100 s; then `b` and `c` end with code 0 | `Ok(Driven)`. Right after the answer nothing is at `OUT(RID, a)`. Then `run running`; at the launch of `b` the link of case 40 is there; the run ends `success` | RS1, RS2, RS3 |
| 50 | As case 49, but the seeded run is `running` and the test has made the link of case 40 itself | `adopt`; `b` and `c` end with code 0 | The link is the one the test made; `b` is launched; the run ends `success`; no `run running` is written | LK2, RS2, RS3 |
| 51 | `CHAIN` accepted. Base as case 1. Seeded: the run `RID` of a rerun with the status `needs_attention`: `a: reused(B(60))`, `b: lost`, `c: waiting`, without a link | `adopt`; the end of the run task | The answer of the task is `needs_attention`; nothing was launched; the link of `a` is there | LK1, RS2 |

## Hooks and notifications

The engine has the `FileStore` of the fixture as its history. “The entry of `recovered`” and “of `failed`” are the entries of the notification lists of `NOTE`, with the keys that 202 gives them.

| # | Start | Action | Expected | Statements |
| --- | --- | --- | --- | --- |
| 52 | `NOTE` accepted. Base `NOTE`, `failed`: `a: failed`, as `B(60)`; no other run | `rerun(B, a)`; `a` ends with code 0; the entry ends with code 0 | The run ends `success`, and the entry of `recovered` was launched once; none of `failed` | HN2 |
| 53 | `NOTE` accepted. Base `NOTE`, `failed`, as `B(120)`; an earlier run `P(60, success)` of the frozen kit | `rerun(B(120), a)`; `a` ends with code 0 | The run ends `success`; no entry of a notification has a state | HN2 |
| 54 | `NOTE` accepted. Base `NOTE`, `success`: `a: success`, as `B(60)`; no other run | `rerun(B, a)`; `a` ends with code 1; the entry ends with code 0 | The run ends `failed`, and the entry of `failed` was launched once | HN2 |
| 55 | `CHAINH` accepted. Base `CHAINH`, `failed`: `a: success`, `b: failed` | `rerun(B, b)`; `b` ends with code 0; `always.0` ends with code 0 | `always.0` is launched with `PERO_RUN_STATUS` `success` and `PERO_INPUTS_DIR` the steps folder of `RID`; no entry of `on_failure` has a state; the run ends `success` | HN1 |

## More of the base and of the engine

| # | Start | Action | Expected | Statements |
| --- | --- | --- | --- | --- |
| 56 | As case 1; bytes that are no workflow in the workflow copy of `B(60)`; its run state has no `ended_at` | `rerun(B, b)` | `Ok`, with the states of case 1 | BA3, BA7, RR2 |
| 57 | As case 1, after the call | `adopt` of `RID` with the same engine | `Err(AdoptError::Held)`; the run goes on and ends `success` when `b` and `c` end with code 0 | RR7 |

## With a real wrapper

| # | Start | Action | Expected | Statements |
| --- | --- | --- | --- | --- |
| 58 | `Real::new(READS)`; `run_to_its_end()` answered `success` for the run `RID` | The clock of the engine is set to T0 + 1 s; `rerun(RID, b)` with `alice` and the entropy 7; the end of the new run, under `within` | The new run has another id and ends `success`. Its state of `a` is `reused` from `RID` with no attempt. `OUT(new, a)` is a symbolic link. The file `copy.txt` in `OUT(new, b)` holds `made` and a line end: the real command read the file of the reused step through `PERO_INPUTS_DIR` | LK1, LK5, NR8 |

## Unit tests

| # | What | Statements |
| --- | --- | --- |
| U1 | `plan_reuse` over a table: for every status of a state in the base, with and without `reused_from`, with and without a folder, as the chosen step and as another | RU1, RU2, RU3, RU4 |
| U2 | `plan_reuse` with a step that stands in the file before a step it needs: the closure reaches it | RU3 |
| U3 | `plan_reuse` asks for a look only for `success` and `reused` with `reused_from`, and never for the chosen step | RU5 |
| U4 | The parameters: a value of the base that is no scalar is not carried; of two refused values the first name in the order of the names is answered | NR4 |
| U5 | The texts of `RerunError` for sample values, those of M1, M2, M6, M8, M9 and M12 of 159 among them; its size is at most 128 bytes | spec 4 |
| U6 | The link helper: it makes a link; a link that is there keeps its text; a folder that is there stays; a missing parent is only logged | LK1, LK2 |
| U7 | `IdsTaken` after `RUN_ID_TRIES` answers `IdTaken` of a stand-in store | RR4 |
| U8 | The variables of the space at the call are in the context; an accepted copy that does not pass the check is `Workflow` | NR5, RR1 |
| U9 | A step with retries whose reused input cannot be opened: every attempt ends `start_failed`, and 201 decides the wait | LK3 |
| U10 | A run task whose write of `running` is refused makes no link | LK1 |
| U11 | `error_line` of `StepStartError::ReusedOutput` begins with the text of LK3 and names the step, the run and the path | LK3 |
| U12 | A counting store: the four reads of RR1 once each and in their order, none after a refusal, `workflow_copy` never | RR2 |

## The frozen case that changes

`tests/acceptance/tests/engine_adopt/take_up.rs`, `case_21_a_reused_step_and_a_state_that_the_workflow_does_not_know`: before the adoption the case creates the folder `OUT(R0, a)` for the run `R0` = `2026-12-24T03-00-00Z_0007` of `demo/w`. Its expectations stay as they are. It goes through the design review as a specification review (`spec.md`, section 7).
