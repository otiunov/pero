# 205-engine-result-check: test cases

Design iteration 2, after `design-review-1.md` of this task. The statements are those of `spec.md`: section 6 (CK, CR, BD, FR, SC, LC, NW, DC), section 5 and section 10 (TC). A statement of `tasks/200-engine-core/spec.md` is cited as “200 E6”, one of `tasks/201-engine-retries-check/spec.md` as “201 RT4”, one of `tasks/202-engine-hooks-notify/spec.md` as “202 TK4”.

Iteration 2 added the acceptance case 67, which stands after case 25 and keeps the number it got so that no other case is renumbered, and reworded the cases 31, 44, 57 and 60 and the last row of the closing table. No expected value of another case changed.

## Kinds

| Kind | Who writes or runs it | Where | Cases |
| --- | --- | --- | --- |
| **acceptance, in-process** | The acceptance test author, from the specification alone; frozen | `tests/acceptance/tests/engine_check/` | 1 to 42, and 67 |
| **unit** | The developer | `crates/pero-engine/src/` | 43 to 51 |
| **reading** | The code reviewer, by reading the code | | 52 to 58 |
| **command** | The integration tester, by running a command | | 59 to 66 |

The cases 1 to 13 drive an engine whose checker judges the two files in the test process. The cases 14 to 25 and case 67 drive an engine whose checker answers what the test tells it, or an engine without a checker. The cases 26 to 42 call `check_result`, `check_detail` and the small types directly and need no engine.

This task has no case with a real process. The hostile documents of the two reviews, with a real check process, are cases of `213-engine-wire-check`; the last section says where each of them is held.

Every case compares something that a wrong engine or a wrong check gets wrong. Where that is not plain, the case says so under *Catches*. No case passes by counting cases, and no case depends on a permission that root ignores (TC8).

A test never matches an error enum of the engine exhaustively: it uses `matches!` or `let … else` (200, 4.6). `CheckError` is matched in the same way.

## The fixture of the cases 1 to 25

Every case from 1 to 25 starts from the fixture of `engine_core` (`tasks/200-engine-core/test-cases.md`, “The fixture of `engine_core`”): `ROOT`, the configuration, the recording store around a `FileStore`, the `ManualClock` at T0 = `2026-12-25T03:00:00.000Z`, the stand-in launcher and provider, the start whose run id is `RID` = `2026-12-25T03-00-00Z_0007`, the list of events with its names, the two modes of the recording gate, `ENV(x)`, `RUN`, `STEP(x)`. The gate is `Unlimited` unless the case names the recording gate. In addition:

- `ATT(x, n)` is `attempt_files` of the attempt n of the step `x`, and `OUT(x)` is `STEP(x).output_dir`.
- “Attempt n of `x` ends with E at T0 + s s” is 201 TH4: the result is written to the result file of that attempt with one rename, the clock is set to T0 + s s, and the wait of `x` is ended. A `stop` or a `log_stop` is in the result only when the case names it. “Ends with code c” is `exited` with that code. “`x` ends …” without a number is attempt 1. “The wait of `x` ends with no result at T0 + s s” sets the clock and ends the wait without a result file. Before a test ends an attempt it has awaited its launch.
- “The clock is moved to T0 + s s” is `ManualClock::set`. Before a test moves the clock it has awaited what the case names before the move: an event, or a pending sleep of the clock through `wait_for_pending` (TC6).
- “Nothing follows” means: the test gives the runtime 32 turns and compares the list of events (TC6).
- The stand-in launcher gives every attempt the process `{"pid":2147483647,"start":"stand-in"}`, written `{…}` in an attempt below. `{…}` in the place of an invocation is the invocation of the step in the fixture.
- A document is compared as the value of its type. A JSON text below is that value in compact form; a member that the text does not show is absent.
- Every secret value is made up and holds `not-real` (TC8).

**The two files.** `S` is this schema text, in one line:

```json
{"type":"object","required":["rows"],"properties":{"rows":{"type":"integer","minimum":1}},"additionalProperties":false}
```

“The schema file” is `ROOT/apps/schema.json`, and “the result file” is `OUT(a)/result.json`. The test writes the result file after the launch of the attempt and before its end. In the cases 1 to 13 the schema file holds `S` before `start_run`, unless the case says otherwise. In the cases 14 to 25 neither file exists, unless the case says otherwise.

`MISMATCH` is this `detail`, in which the two paths stand for themselves:

```
the result file <OUT(a)>/result.json does not match the schema file <ROOT>/apps/schema.json
```

**The engines (TC4, TC5).**

- *The counting clock* passes `now` and `sleep_until` on to the `ManualClock` of the fixture and counts every `sleep_until`. “The sleeps counted” is that number.
- *The judging engine* is `Engine::new` with the store, the spaces, the provider and the launcher of the fixture, the counting clock and `Fixture::settings()`, then `with_checker` with the judging checker, which answers `CheckVerdict::from(check_result(…))` for the members of its request.
- *The scripted engine* is the same with the scripted checker. Its *instructions* are given in the order of the calls: *answer* V; *refuse* with a text; *hold*. A call without an instruction fails the test.
- With the recording gate the engine is `fixture.gated(&gate).with_checker(…)`, on the `ManualClock` of the fixture; such a case counts no sleeps.
- “The requests” are the `CheckRequest` values that the checker got, in their order. Each is kept with the names of the events at that moment. `REQ(x)` is `CheckRequest::new(OUT(x), "<ROOT>/apps", ResultCheck { file: "result.json", schema: "schema.json" })`.
- “The check of `x` is held” means: the instruction for that call is *hold*, the attempt of `x` has ended, and the test has awaited one pending sleep of the clock. “The test answers V” gives the held check its answer. “The drops” are the held checks that were dropped without an answer, each with the names of the events at that moment.

## The workflows

Every workflow text is `HEAD` of 200 followed by the text of the table, with a line feed at the end of every line. `HEAD` is:

```yaml
format: 1
name: w
defaults: {timeout: 1m}
```

`C` stands for `check: {file: result.json, schema: schema.json}`.

| Name | Text after `HEAD` |
| --- | --- |
| ONE | `steps:`<br>`  - {id: a, run: echo a}` |
| CHKONE | `steps:`<br>`  - {id: a, run: echo a, C}` |
| CHK | `steps:`<br>`  - {id: a, run: echo a, C}`<br>`  - {id: b, run: echo b, needs: [a]}` |
| CHKR | `steps:`<br>`  - {id: a, run: echo a, C, retries: {attempts: 2, delay: 30s}}` |
| CHKSIDE | `steps:`<br>`  - {id: a, run: echo a, C, retries: {attempts: 2, delay: 30s}}`<br>`  - {id: b, run: echo b}` |
| CHKPAR | `steps:`<br>`  - {id: a, run: echo a, C}`<br>`  - {id: b, run: echo b}` |
| CHK2 | `steps:`<br>`  - {id: a, run: echo a, C}`<br>`  - {id: b, run: echo b, C}` |
| CHKWD | `steps:`<br>`  - {id: a, run: echo a, workdir: jobs/export, check: {file: ./out//result.json, schema: schemas/./s.json}}` |
| CHKBAD | `steps:`<br>`  - {id: a, run: echo a, check: {file: ../result.json, schema: schema.json}, retries: {attempts: 2}}`<br>`  - {id: b, run: echo b, needs: [a]}` |
| CHKHOOK | `steps:`<br>`  - {id: a, run: echo a, C}`<br>`on_success:`<br>`  - {run: echo ok}`<br>`on_failure:`<br>`  - {run: echo bad}` |

ONE and `HEAD` are those of the frozen file `tests/acceptance/tests/engine_core/support.rs`, with the same text. The check texts of CHKBAD pass the check of the workflow file, which judges only a NUL character in them (120); `pero check` would refuse the workflow in its second layer (220 S1), and the fixture accepts a workflow without it.

## Acceptance cases: the check in a run, with the judging engine

**1. A result that matches.** *Start:* CHK. *Action:* `start_run`; after the launch of `a` the result file gets `{"rows":3}`; `a` ends with code 0 at T0 + 5 s; `b` is launched and ends with code 0 at T0 + 6 s; `end()`. *Expect:* `Ok(RunStatus::Success)`. The events are exactly `create`, `run running`, `a running`, `start a`, `a running`, `a success`, `b running`, `start b`, `b running`, `b success`, `run success`. The attempt of `a` is `{"number":1,"started_at":"2026-12-25T03:00:00.000Z","ended_at":"2026-12-25T03:00:05.000Z","exit_code":0,"process":{…}}`: no reason and no `detail`. The requests are exactly `REQ(a)`, and the events at that request held no `a success`. The sleeps counted are 1, and after `a success` the clock holds no pending sleep. *Checks:* CK1, CK2, CK3, CK4, CK6, CK7, CK12, DC3.

**2. A result that does not match.** *Start:* CHK. *Action:* as case 1, with `{"rows":0}` in the result file; `end()` after the end of `a`. *Expect:* `Ok(Failed)`. The events after the launch are `a failed`, `b not_run`, `run failed`. The document of `a failed` is `{"format":1,"run_id":"2026-12-25T03-00-00Z_0007","step":"a","status":"failed","invocation":{…},"attempts":[{"number":1,"started_at":"2026-12-25T03:00:00.000Z","ended_at":"2026-12-25T03:00:05.000Z","exit_code":0,"reason":"check_failed","detail":"<MISMATCH>","process":{…}}]}`. `b` is `not_run` with `{"kind":"step_failed","step":"a"}`. *Checks:* CK4, CK5, FR1, FR2, CR8, 200 N1.

**3. Files that cannot be used.** *Start:* CHK. *Action, for every row:* as case 1, with the two files of the row; `end()` after the end of `a`. *Expect, for every row:* `Ok(Failed)`; the attempt of `a` has `exit_code` 0, no `signal` and the reason `check_failed`; its `detail` is the text of the row, and it is equal to `check_detail` of the error that `check_result(OUT(a), "<ROOT>/apps", &check)` gives the test after the run.

| Result file | Schema file | `detail` |
| --- | --- | --- |
| absent | `S` | starts with `cannot open the result file: cannot walk the path <OUT(a)>/result.json: ` |
| `{"rows":3}` | absent | starts with `cannot open the schema file: cannot walk the path <ROOT>/apps/schema.json: ` |
| `{"rows":` | `S` | `the result file <OUT(a)>/result.json is not JSON: the text ends too early at line 1, column 8` |
| 262 145 times the letter `x` | `S` | `the result file <OUT(a)>/result.json is larger than 262144 bytes` |
| `{"rows":3}` | `{"type":5}` | `the schema file <ROOT>/apps/schema.json is not a JSON Schema` |
| `{"rows":3}` | `{"$ref":"https://example.invalid/s.json"}` | `the schema file <ROOT>/apps/schema.json refers to a document, a part or a meta-schema that it does not hold` |
| `{"rows":3}` | `{"description":"`, 65 519 times `a`, `"}`: 65 537 bytes | `the schema file <ROOT>/apps/schema.json is larger than 65536 bytes` |

*Checks:* CK4, CR4 to CR7, BD1, BD2, FR2.

**4. No check for an attempt that failed anyway.** *Start:* CHK; neither file exists. *Action, for every row:* `a` ends at T0 + 5 s as the row says; `end()`. *Expect, for every row:* the state of `a` as the row says; no request; the sleeps counted are 0. The answer of `end()` is `Ok(NeedsAttention)` in the last two rows and `Ok(Failed)` in the others.

| The end of `a` | Status | `reason` | `exit_code`, `signal` | `detail` |
| --- | --- | --- | --- | --- |
| `exited`, code 3 | `failed` | `exit_code` | 3, absent | absent |
| `signaled`, signal 9 | `failed` | `signal` | absent, 9 | absent |
| `exited`, code 0, `stop: timeout` | `failed` | `timeout` | 0, absent | absent |
| `exited`, code 0, `stop: requested` | `failed` | `stopped` | 0, absent | absent |
| `not_started`, error `no such shell` | `failed` | `start_failed` | absent, absent | `no such shell` |
| the wait ends with no result | `lost` | `lost` | absent, absent | `DETAIL_NO_RESULT` |
| the result file of the attempt holds the one byte `{` | `lost` | `lost` | absent, absent | starts with `DETAIL_BAD_RESULT` |

*Catches:* a check that is made for every attempt: with no file it would give `check_failed` and another `detail` in every row, and the third and the fourth row would lose their reason. *Checks:* CK1, FR1, 200 E3, 200 E4.

**5. A failed check is retried, and the next attempt is checked again.** *Start:* CHKR. *Action:* `start_run`; the result file gets `{"rows":0}`; attempt 1 of `a` ends with code 0 at T0 + 5 s; when `a waiting_for_retry` is written and the clock holds one pending sleep, the test reads `next_deadline()`, replaces the result file with `{"rows":3}` and moves the clock to T0 + 35 s; attempt 2 ends with code 0 at T0 + 40 s; `end()`. *Expect:* `Ok(Success)`. The events after the first launch are `a waiting_for_retry`, `a running`, `start a`, `a running`, `a success`, `run success`. The write `a waiting_for_retry` has `retry_at` `2026-12-25T03:00:35.000Z`, which is also the deadline that the test read, and attempt 1 with `ended_at` T0 + 5 s, `exit_code` 0, the reason `check_failed` and the `detail` `MISMATCH`. The last state has that attempt unchanged, and attempt 2 with `exit_code` 0 and no reason. The requests are `REQ(a)` twice. The sleeps counted are 3: two checks and one wait. *Checks:* 201 RT2, 201 RT4, 201 RT6, 201 DL3, CK5, CK7, FR3.

**6. A file of an earlier attempt passes the check.** *Start:* CHKR. *Action:* the result file gets `{"rows":3}`; attempt 1 of `a` ends with code 1 at T0 + 5 s; the clock is moved to T0 + 35 s; the test writes nothing; attempt 2 ends with code 0 at T0 + 40 s; `end()`. *Expect:* `Ok(Success)`. Attempt 1 has the reason `exit_code` and no `detail`; attempt 2 has no reason. One request, and the events at it held `a waiting_for_retry`. *Checks:* CK1, 201 WT5, K4.

**7. The schema is read at every check.** *Start:* CHKR; the schema file holds `{"type":"array"}`. *Action:* the result file gets `{"rows":3}`; attempt 1 of `a` ends with code 0 at T0 + 5 s; the test replaces the schema file with `S` and moves the clock to T0 + 35 s; attempt 2 ends with code 0 at T0 + 40 s; `end()`. *Expect:* `Ok(Success)`. Attempt 1 has the reason `check_failed` and the `detail` `MISMATCH`; attempt 2 has no reason. *Checks:* CK7, CR10.

**8. Where the two files are looked up.** *Start:* CHKWD; the file `ROOT/apps/jobs/export/schemas/s.json` holds `S`, and the file `ROOT/apps/schemas/s.json` holds `true`. *Action:* after the launch the test creates the folder `OUT(a)/out` and writes `{"rows":0}` to `OUT(a)/out/result.json`, and `{"rows":3}` to `OUT(a)/result.json`; `a` ends with code 0 at T0 + 5 s; `end()`. *Expect:* `Ok(Failed)`. `invocation.workdir` of the state is `<ROOT>/apps/jobs/export`. The one request is `CheckRequest::new(OUT(a), "<ROOT>/apps/jobs/export", ResultCheck { file: "./out//result.json", schema: "schemas/./s.json" })`: the two texts are those of the workflow, unchanged. The `detail` is:

```
the result file <OUT(a)>/out/result.json does not match the schema file <ROOT>/apps/jobs/export/schemas/s.json
```

The same start with `{"rows":3}` in `OUT(a)/out/result.json` and `{"rows":0}` in `OUT(a)/result.json` gives `Ok(Success)`. *Catches:* a schema that is looked up under the apps root, a result that is looked up without the folder of its text, and an engine that builds the paths itself. *Checks:* CK2, CR3.

**9. Nothing of either file is in a state document.** *Start:* CHK; the two files of the row. *Action, for every row:* `a` ends with code 0 at T0 + 5 s; `end()`. *Expect, for every row:* `Ok(Failed)`; the attempt of `a` has the reason `check_failed`. No file below `ROOT/data` other than `OUT(a)/result.json`, and no document of a write of the list of events, holds the text `205-not-real`.

| Result file | Schema file |
| --- | --- |
| `{"rows":3,"tok-205-not-real":1}` | `S` |
| `{"rows":"tok-205-not-real"}` | `{"type":"object","properties":{"rows":{"const":"key-205-not-real"}},"description":"key-205-not-real"}` |
| `{"rows":3} tok-205-not-real` | `S` |
| `1` | `{"type":5,"description":"key-205-not-real"}` |
| `1` | `{"properties":{"key-205-not-real":{"minimum":"x"}}}` |
| `1` | `{"$ref":"https://example.invalid/key-205-not-real.json"}` |

*Catches:* a `detail` that quotes a value or a member name of the result, a place in the schema, or the address of a reference. *Checks:* SC1, SC2, SC5, CR9.

**10. A text of the check that is refused.** *Start:* CHKBAD; no file is written. *Action:* `start_run`; attempt 1 of `a` ends with code 0 at T0 + 5 s; the test never moves the clock by itself; when `a` is launched again, attempt 2 ends with code 0 at T0 + 6 s; `end()`. *Expect:* `Ok(Failed)`. The events after the first launch are `a waiting_for_retry`, `a running`, `start a`, `a running`, `a failed`, `b not_run`, `run failed`. Both attempts have `exit_code` 0, the reason `check_failed` and the `detail` `check.file "../result.json" holds the path component ".."`. The two requests have `check.file` `../result.json`. *Checks:* CR2, CK2, 201 RT2, 201 WT8, K3.

**11. The log stop of an attempt whose check failed.** *Start:* CHK; no result file. *Action:* `a` ends with `exited`, code 0, and `log_stop: write_failed`, at T0 + 5 s; `end()`. *Expect:* the attempt of `a` has `exit_code` 0, the reason `check_failed`, a `detail` that starts as the first row of case 3, and `log_stop: write_failed`. The same start with `{"rows":3}` in the result file gives `a success` with `log_stop: write_failed` and no reason. *Checks:* CK5, 200 T1, 200 T4.

**12. The check in a run that needs attention.** *Start:* CHKSIDE. *Action:* `start_run`; both steps are launched; the wait of `b` ends with no result at T0 + 5 s; the result file gets `{"rows":0}`; attempt 1 of `a` ends with code 0 at T0 + 9 s; `end()`, with no move of the clock. *Expect:* `Ok(NeedsAttention)`. The events after the launches are `b lost`, `run needs_attention`, `a waiting_for_retry`, and nothing more. The attempt of `a` has the reason `check_failed` and the `detail` `MISMATCH`; the state has `retry_at` `2026-12-25T03:00:39.000Z`; one request; after that write the clock holds no pending sleep, and the sleeps counted are 1. *Checks:* CK9, 201 HL2, 201 HL3.

**13. The check in a broken run.** *Start:* CHKSIDE; the store fails the write `b success`. *Action:* `start_run`; both steps are launched; `b` ends with code 0 at T0 + 5 s; the result file gets `{"rows":0}`; attempt 1 of `a` ends with code 0 at T0 + 9 s; `end()`. *Expect:* `Err(RunError::WriteStepState)` with the step `b`, which `end()` gives only after the event `a waiting_for_retry`. That write passed: the store holds `a` as `waiting_for_retry` with `retry_at` `2026-12-25T03:00:39.000Z` and one attempt with `exit_code` 0, the reason `check_failed` and the `detail` `MISMATCH`; `b` as `running`; the run as `running`. One request; the clock holds no pending sleep; there is one `start a`. *Checks:* CK9, 201 HL2, 200 Z1.

## Acceptance cases: the check in a run, with the scripted engine

**14. An engine without a checker.** *Start:* CHK; the engine is `fixture.engine()`, which has no checker; the schema file holds `S`. *Action:* `start_run`; the result file gets `{"rows":3}`; `a` ends with code 0 at T0 + 5 s; `end()`. *Expect:* `Ok(Failed)`. The events after the launch are `a failed`, `b not_run`, `run failed`. The attempt of `a` has `exit_code` 0, the reason `check_failed` and the `detail` `the result check could not be made: this engine has no result checker`. After `a failed` the clock holds no pending sleep. *A second form:* the same start; `a` ends with code 1. *Expect:* the reason `exit_code` and no `detail`. *Catches:* an engine that judges in its own process when it was given no checker, and one that lets a step with a `check` pass unchecked: the two files match, so both would write `a success`. *Checks:* CK13, CK1, CK4, CR15.

**15. What each answer records.** *Start:* CHK; the scripted engine with the one instruction of the row; neither file exists. *Action, for every row:* `start_run`; `a` ends with code 0 at T0 + 5 s; in the first row `b` is launched and ends with code 0 at T0 + 6 s; `end()`. *Expect, for every row:* the state of `a` as the row says; its attempt has `ended_at` T0 + 5 s, `exit_code` 0 and no `signal`; the requests are exactly `REQ(a)`; the sleeps counted are 1, and after the write of `a` the clock holds no pending sleep; no drop. `end()` answers `Ok(Success)` in the first row and `Ok(Failed)`, after `b not_run`, in the others.

| Instruction | Status | `reason` | `detail` |
| --- | --- | --- | --- |
| answer `CheckVerdict::Passed` | `success` | absent | absent |
| answer `CheckVerdict::Failed(CheckFailure::of(&CheckError::Mismatch { file: "/x/r.json", schema: "/x/s.json" }))` | `failed` | `check_failed` | `the result file /x/r.json does not match the schema file /x/s.json` |
| refuse with `the check process ended without an answer` | `failed` | `check_failed` | `the result check could not be made: the check process ended without an answer` |

*Catches:* an engine that opens the two files itself: none exists, so the first row would fail. *Checks:* CK4, CK5, CK13, SC2.

**16. The time limit.** *Start:* CHK; the scripted engine; the instruction *hold*. *Action:* `start_run`; `a` ends with code 0 at T0 + 5 s; the check of `a` is held. The test reads `next_deadline()`, the requests and the state of `a` in the store. It moves the clock to `2026-12-25T03:00:14.999Z` and sees that nothing follows. It moves the clock to T0 + 15 s; `end()`. *Expect:* the deadline was `2026-12-25T03:00:15.000Z`; at the read there was one request, and the store held `a` as `running` with one attempt that has no `ended_at`; at 14.999 s the list of events still ended with the second `a running` and the clock held one pending sleep. After T0 + 15 s the events are `a failed`, `b not_run`, `run failed`, and `end()` answers `Ok(Failed)`. The attempt of `a` has `ended_at` `2026-12-25T03:00:05.000Z`, `exit_code` 0, the reason `check_failed` and the `detail` `the result check gave no answer within 10s`, which is `DETAIL_CHECK_TIMED_OUT`. There is one drop, and the events at it held no `a failed`. At the end the clock holds no pending sleep, and the sleeps counted are 1. *Catches:* an engine that waits for a check without a limit, one that takes the limit from the end of the attempt and not from its clock, and one that writes the attempt and leaves the check alive. A test of an engine without the limit ends at `within`, not by hanging. *Checks:* CK3, CK4, CK5, CK6, BD4, DC3.

**17. An answer that is there at the limit stands.** *Start:* CHK; the scripted engine; the instruction *hold*. *Action:* `start_run`; `a` ends with code 0 at T0 + 5 s; the check of `a` is held. With no `await` between the two, the test answers `Passed` and moves the clock to T0 + 15 s. `b` is launched and ends with code 0 at T0 + 16 s; `end()`. *Expect:* `Ok(Success)`; the event after the second `a running` is `a success`; the attempt of `a` has no reason and no `detail`; no drop. *Catches:* an engine that polls the sleep before the check, or that lets the limit win when both are ready. *Checks:* CK3, CK4.

**18. A check that ran out of time is retried, counted from the end of the attempt.** *Start:* CHKR; the scripted engine; the instructions *hold*, then answer `Passed`. *Action:* `start_run`; attempt 1 of `a` ends with code 0 at T0 + 5 s; the check of `a` is held; the clock is moved to T0 + 15 s. When `a waiting_for_retry` is written and the clock holds one pending sleep, the test reads `next_deadline()` and moves the clock to T0 + 35 s; attempt 2 ends with code 0 at T0 + 40 s; `end()`. *Expect:* `Ok(Success)`. The write `a waiting_for_retry` has `retry_at` `2026-12-25T03:00:35.000Z`, which is the deadline that the test read, and attempt 1 with `ended_at` T0 + 5 s, the reason `check_failed` and the `detail` `DETAIL_CHECK_TIMED_OUT`. Attempt 2 has `started_at` T0 + 35 s and no reason. Two requests, one drop, and the sleeps counted are 3. *Catches:* a `retry_at` of T0 + 45 s, counted from the moment the check gave up. *Checks:* CK5, CK7, 201 DL3, 201 DL4, FR3.

**19. One check at a time in a run, and the limit counts from the call.** *Start:* CHK2; the scripted engine; the instructions *hold*, *hold*. *Action:* `start_run`; both steps are launched; `a` ends with code 0 at T0 + 5 s; the check of `a` is held; `b` ends with code 0 at T0 + 6 s; the test sees that nothing follows and reads the requests. It moves the clock to T0 + 12 s and answers `Passed` for `a`. When `a success` is written and the clock holds one pending sleep, it reads `next_deadline()` and the requests, and answers `Passed` for `b`; `end()`. *Expect:* at the first read there was one request, `REQ(a)`, and no write of `a` or of `b` after their launches. At the second read the deadline was `2026-12-25T03:00:22.000Z`, and the requests were `REQ(a)` and `REQ(b)`; the events at the second request held `a success`. Then `b success`, `run success` and `Ok(Success)`. The attempt of `b` has `ended_at` `2026-12-25T03:00:06.000Z`. No drop; the sleeps counted are 2. *Catches:* an engine that makes the checks of one run side by side, and a limit counted from the end of the attempt (T0 + 16 s). *Checks:* CK3, CK5, CK8, BD8.

**20. No start sequence while a check is under way.** *Start:* CHKPAR; the recording gate, by hand; the scripted engine; the instruction *hold*. *Action:* `start_run`; the test grants the run and `a`; `a` is launched; the test awaits `ask b` and does not grant it. `a` ends with code 0 at T0 + 5 s; the check of `a` is held. The test grants `b` and sees that nothing follows. It answers `Passed`; `b` is launched and ends with code 0 at T0 + 6 s; `end()`. *Expect:* while the check was held, also after the grant, the events that are writes or launches ended with the second `a running`, and the list held no `drop a`. After the answer the events that are writes or launches are `a success`, `b running`, `start b`, `b running`, `b success`, `run success`, and `drop a` stands after `a success`. `Ok(Success)`. *Checks:* CK8, CK11, 200 O5.

**21. The permit is held and the run is not finished through the check, also at the limit.** *Start:* CHKONE; the recording gate, at once; the scripted engine; the instruction *hold*. *Action:* `start_run`; the test starts `end()` as a task of its own; `a` ends with code 0 at T0 + 5 s; the check of `a` is held; the test sees that nothing follows and reads the store; it moves the clock to T0 + 15 s; the task of `end()` is awaited. *Expect:* while the check was held the list held no `drop a` and no `drop run`; at the read the run was `running`, `active_runs()` held it, and the task of `end()` had not finished, although no step of the run was left to start. Then `a failed` with the `detail` `DETAIL_CHECK_TIMED_OUT`; the one drop of the check happened when the list held no `a failed`, and `drop a` stands after `a failed`. `Ok(Failed)`, and `run failed` is the last write. *Catches:* an engine that counts an attempt whose wrapper has ended as done and finishes the run beside its check. *Checks:* CK4, CK6, CK10, CK11.

**22. Another run is not held.** *Start:* CHKONE; the scripted engine; the instruction *hold*. *Action:* `start_run`; `a` ends with code 0 at T0 + 5 s; the check of `a` is held. The test starts a second run with `start_with(8)` and reads its id from `StartedRun::run_ref()`. When the launcher has been called for `a` of that run, the test writes a result of that run with `exited`, code 1, and ends its wait (`end_of`); it awaits `end()` of the second run. Then it answers `Passed`; `end()` of the first run. *Expect:* the second run answers `Ok(Failed)` while the check of the first is held: at that moment there was one request, and the state of `a` of the first run in the store was `running`. The first run answers `Ok(Success)`. One request in all. *Catches:* a check that holds the runtime and not only its run. *Checks:* CK8, K9.

**23. Nothing for a step without a check.** *Start:* ONE; the scripted engine with no instruction. *Action:* the action of 200 case 14: `a` ends with code 0 at T0 + 5 s; `end()`. *Expect:* `Ok(Success)`; the events are exactly `ONE_RUN`; no request; the sleeps counted are 0. *Checks:* CK12, DC3.

**24. The line of a check that could not be made.** *Start:* CHK; the scripted engine; the instruction *refuse* of the row. *Action, for every row:* `a` ends with code 0 at T0 + 5 s; `end()`. *Expect, for every row:* `Ok(Failed)`; the reason `check_failed`; the `detail` of the row. `P` is `DETAIL_CHECK_NOT_MADE`, the text `the result check could not be made: `, which has 36 characters.

| The error of the checker | `detail` |
| --- | --- |
| the text 988 times `a` | `P` and 988 times `a`: 1 024 characters |
| the text 989 times `a` | `P`, 988 times `a`, `...`: 1 027 characters |
| the text 2 000 times `ü` | `P`, 988 times `ü`, `...`: 1 027 characters |
| the text `a`, U+001B, `b`, U+000A, `c` | `P`, `a`, U+FFFD, `b`, U+FFFD, `c` |
| the text `cannot start the check process`, with a cause whose text is `no such program` | `P` and `cannot start the check process: no such program` |

*Checks:* CK4, CR13, BD6, 200 D21.

**25. A failed check fails the run for its hooks, and an entry is never checked.** *Start:* CHKHOOK; the scripted engine; the one instruction answers `CheckVerdict::Failed(CheckFailure::of(&CheckError::Mismatch { file: "/x/r.json", schema: "/x/s.json" }))`. *Action:* `start_run`; `a` ends with code 0 at T0 + 5 s; the entry `on_failure.0` is launched and ends with code 0 at T0 + 6 s (202 TK4); `end()`. *Expect:* `Ok(Failed)`. After the second `a running` the events are `a failed`, the quartet of `on_failure.0` (`on_failure.0 waiting`, `on_failure.0 running`, `start on_failure.0`, `on_failure.0 running`), `on_failure.0 success`, `run failed`. The launch of `on_failure.0` has `PERO_RUN_STATUS` = `failed` and `PERO_FAILED_STEP` = `a` in its `env`. The store has no state of `on_success.0`. One request, which names `OUT(a)`; the sleeps counted are 1. *A second form:* the instruction answers `Passed`; `on_success.0` ends with code 0 at T0 + 6 s. *Expect:* `Ok(Success)`; `a success`, the quartet of `on_success.0`, `on_success.0 success`, `run success`; one request; the sleeps counted are 1. *Catches:* an engine that asks the checker for a command of a close that ended with 0: the scripted checker has no second instruction. *Checks:* CK1, CK12, FR1, 202 CL3.

**67. A run task that is dropped drops its check.** The number is out of order: the case was added in iteration 2. The test is a plain `#[test]` with a runtime of its own (TC11). *Start:* CHKONE; the scripted engine; the instruction *hold*. *Action:* inside `block_on`: `start_run`; `a` ends with code 0 at T0 + 5 s; the check of `a` is held; the test sees that nothing follows, and reads the requests, the drops and the pending sleeps of the clock; `block_on` returns. Then the test drops the runtime, while the fixture with its engine, its scripted checker and its clock is still alive, and awaits nothing more. *Expect:* before the drop of the runtime there was one request, `REQ(a)`, no drop, and one pending sleep. After it there is one drop, and the events at that drop ended with the second `a running`; the list of events is what it was before and still ends with the second `a running`, so no write of `a` and no write of the run followed; `ManualClock::pending_sleeps()` is 0. *Catches:* an engine that keeps the future of a check in a value of its own and not in the run task: the engine outlives the runtime here, so such a future would not be dropped. And an engine that writes a state when its task is dropped. *Checks:* CK14, CK6, DC3, 200 Z6.

## Acceptance cases: the functions

The fixture of the cases 26 to 39: `D` is the canonical path of a temporary folder with the two folders `D/o` and `D/w`. Unless a row says otherwise, `D/o/result.json` holds `{"rows":3}`, `D/w/schema.json` holds `S`, the check is `ResultCheck { file: "result.json", schema: "schema.json" }`, and the action is one call `check_result("<D>/o", "<D>/w", &check)`. `R` is `<D>/o/result.json` and `W` is `<D>/w/schema.json`. “Mismatch” is `Err(CheckError::Mismatch { file: R, schema: W })`. These tests are plain `#[test]` functions. Every document of these cases is within TC7.

**26. What is judged.**

| `D/w/schema.json` | `D/o/result.json` | Answer |
| --- | --- | --- |
| `S` | `{"rows":3}` | `Ok(())` |
| `S` | `{"rows":3}` and a line feed | `Ok(())` |
| `{"type":"null"}` | `null` | `Ok(())` |
| `{"type":"integer"}` | `3` | `Ok(())` |
| `{"type":"integer"}` | `3.5` | Mismatch |
| `true` | `{"anything":[1,2]}` | `Ok(())` |
| `{}` | `null` | `Ok(())` |
| `false` | `1` | Mismatch |
| `S` | `{"rows":0,"rows":3}` | `Ok(())` |
| `S` | `{"rows":3,"rows":0}` | Mismatch |

*Checks:* CR6, CR7, CR8.

**27. The texts of the check.** *Start:* `D/o` and `D/w` are empty. *Action:* every text of the table once as `check.file`, with the schema text `schema.json`, and once as `check.schema`, with the file text `result.json`. *Expect:* the error of the row, with `field` `CheckField::File` in the first call and `CheckField::Schema` in the second, and with `text` equal to the text where the variant has one.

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

The `Display` texts of four of them: `check.file is empty`; `check.schema "/etc/x.json" is an absolute path`; `check.file "../x.json" holds the path component ".."`; `check.file "a\u{7}b" holds a control character`, in which `\u{7}` is five characters and no control character. *Catches:* a check that opens the result file before it has judged the text of the schema: the second call of every row would then answer `Open`. *Checks:* CR1, CR2.

**28. Which fault is named.** Where a row names no file, the folder is empty.

| `check.file` | `check.schema` | The files | Answer |
| --- | --- | --- | --- |
| `../r.json` | the empty text | none | `ParentComponent { field: File, .. }` |
| `missing.json` | the empty text | none | `EmptyPath { field: Schema }` |
| `result.json` | `schema.json` | none | `Open { field: File, .. }` |
| the same | the same | result `{"rows":`, schema `{"type":` | `NotJson { field: File, .. }` |
| the same | the same | result 262 145 times `x`, no schema | `TooLarge { field: File, .. }` |
| the same | the same | result `{"rows":0}`, no schema | `Open { field: Schema, .. }` |
| the same | the same | result `{"rows":0}`, schema `{"type":` | `NotJson { field: Schema, .. }` |
| the same | the same | result `{"rows":0}`, schema `{"description":"`, 65 519 times `a`, `"}` | `TooLarge { field: Schema, .. }` |
| the same | the same | result `{"rows":0}`, schema `{"type":5}` | `NotSchema { .. }` |
| the same | the same | result `{"rows":0}`, schema `{"$ref":"other.json"}` | `SchemaReference { .. }` |

*Checks:* CR1.

**29. Files that cannot be opened, and links.** For the result file, and in the same way for the schema file with `field` `Schema`:

| At the place of the file | Answer |
| --- | --- |
| nothing | `Open { field, source }` with `WalkError::Io` whose cause has the kind `NotFound`; `error_line` starts with `cannot open the result file: cannot walk the path <R>: ` (for the schema: `cannot open the schema file: cannot walk the path <W>: `) |
| a folder | `Open { field, source }` with `WalkError::NotRegular` |
| a symbolic link to a regular file in the folder `D/elsewhere`, which holds the good text | `Ok(())` |
| a symbolic link to a name that does not exist | `Open { field, source }` with `WalkError::Io`, kind `NotFound` |
| a symbolic link to a folder | `Open { field, source }` with `WalkError::NotRegular` |

And: with the first argument `<D>/lo`, where `D/lo` is a symbolic link to the folder `D/o`, the answer is `Ok(())`. With the first argument `o`, which is no absolute path, the answer is `Open { field: File, source }` with `WalkError::NotAbsolute`. *Checks:* CR4.

**30. The two bounds on the size.** `MAX_RESULT_BYTES` is 262 144 and `MAX_SCHEMA_BYTES` is 65 536.

| `D/o/result.json` | `D/w/schema.json` | Answer |
| --- | --- | --- |
| `"`, 262 142 times `a`, `"`: 262 144 bytes | `{"type":"string"}` | `Ok(())` |
| `"`, 262 143 times `a`, `"`: 262 145 bytes | `{"type":"string"}` | `TooLarge { field: File, path: R, limit: 262144 }` |
| 262 145 times `x` | `S` | `TooLarge { field: File, path: R, limit: 262144 }`, and not `NotJson` |
| `"`, 65 535 times `a`, `"`: 65 537 bytes | `{"type":"string"}` | `Ok(())`: the bound of the schema is not that of the result |
| `1` | `{"description":"`, 65 518 times `a`, `"}`: 65 536 bytes | `Ok(())` |
| `1` | the same with 65 519 times `a`: 65 537 bytes | `TooLarge { field: Schema, path: W, limit: 65536 }` |

The `error_line` of the second row is `the result file <R> is larger than 262144 bytes`, and that of the last is `the schema file <W> is larger than 65536 bytes`. *Checks:* CR5, BD1, BD2.

**31. Texts that are no JSON, and the depth.** The schema is `S` in the rows of the result file unless the row names another, and the result is `1` in the rows of the schema file unless the row names another. Where the row gives a fault, the answer is `NotJson { field, path, fault, line, column }` with these values.

| The file | Its bytes | Answer |
| --- | --- | --- |
| result | none: the file is empty | `Eof`, line 1, column 0 |
| result | `{"rows":` | `Eof`, line 1, column 8 |
| result | a line feed, `{"rows":`, a line feed | `Eof`, line 3, column 0 |
| result | `{"rows":3} x` | `Syntax`, line 1, column 12 |
| result | `{"rows":3}{"rows":3}` | `Syntax`, line 1, column 11 |
| result | U+FEFF, then `{"rows":3}` | `Syntax`, line 1, column 1 |
| result | `{"rows":1e999}` | `Syntax`, line 1, column 13 |
| result | the three bytes `"`, 0xFF, `"` | `Syntax`, line 1, column 2 |
| result | `{"rows":3}` and two line feeds | `Ok(())` |
| result, with the schema `true` | 127 times `[`, then 127 times `]` | `Ok(())` |
| result, with the schema `{}` | the same | `Ok(())` |
| result, with the schema `true` | 128 times `[`, then 128 times `]` | `Syntax`, line 1, column 128 |
| result, with the schema `true` | 200 times `[` | `Syntax`, line 1, column 128 |
| schema | none: the file is empty | `Eof`, line 1, column 0 |
| schema | `{"type":` | `Eof`, line 1, column 8 |
| schema, with the result `[]` | `{"type":"array"}` put 126 times into `{"items":` and `}`: 127 objects, one in the other | `Ok(())` |
| schema, with the result `[]` | the same, put 127 times: 128 objects | `Syntax`, line 1, column 1144 |

The six rows whose document has 127, 128 or 200 levels, four of the result and two of the schema, are judged on a thread of their own with a stack of 8 MiB: the test starts the thread with `std::thread::Builder::stack_size`, calls `check_result` on it and joins it, and a thread that cannot be started or that panics fails the test (TC7). The answers are those of the table. In a debug build the schema of 127 objects needs more than 640 KiB of stack and the result of 127 arrays more than 128 KiB; a test thread has 2 MiB, and nothing was measured on x86-64.

The `error_line` of the second row is `the result file <R> is not JSON: the text ends too early at line 1, column 8`, and that of the fourth is `the result file <R> is not JSON: a syntax error at line 1, column 12`. *Checks:* CR6, BD3, TC7.

**32. Documents that are no schema.** The result is `1`. The answer is `NotSchema { path: W }`.

| `D/w/schema.json` |
| --- |
| `5` |
| `"text"` |
| `null` |
| `[]` |
| `{"type":5}` |
| `{"pattern":"("}` |
| `{"properties":{"rows":{"minimum":"x"}}}` |

The `error_line` of the fifth row is `the schema file <W> is not a JSON Schema`. *Checks:* CR7.

**33. References.** The result is `1` unless the row names another. The file `D/w/other.json` exists and holds `true`.

| `D/w/schema.json` | Answer |
| --- | --- |
| `{"$ref":"https://example.invalid/other.json"}` | `SchemaReference { path: W }` |
| `{"$ref":"http://example.invalid/other.json"}` | `SchemaReference { path: W }` |
| `{"$ref":"other.json"}` | `SchemaReference { path: W }` |
| `{"$ref":"./other.json"}` | `SchemaReference { path: W }` |
| `{"properties":{"a":{"$ref":"other.json"}}}` | `SchemaReference { path: W }` |
| `{"$ref":"file://<D>/w/other.json"}` | `SchemaReference { path: W }` |
| `{"$ref":"urn:example:other"}` | `SchemaReference { path: W }` |
| `{"$ref":"#/$defs/none"}` | `SchemaReference { path: W }` |
| `{"$ref":"#missing"}` | `SchemaReference { path: W }` |
| `{"$schema":"https://example.invalid/my-meta"}` | `SchemaReference { path: W }` |
| `{"$id":"https://example.invalid/a/s.json","$ref":"sibling.json"}` | `SchemaReference { path: W }` |
| `{"properties":{"a":{"$dynamicRef":"https://example.invalid/x#y"}}}` | `SchemaReference { path: W }` |
| `{"$ref":"https://json-schema.org/draft/2020-12/schema"}`, with the result `{"type":"object"}` | `Ok(())` |
| the same, with the result `{"type":5}` | Mismatch |
| `{"$ref":"http://json-schema.org/draft-07/schema#"}`, with the result `{"type":"object"}` | `Ok(())` |
| the same, with the result `{"type":5}` | Mismatch |

The `error_line` of the first row is `the schema file <W> refers to a document, a part or a meta-schema that it does not hold`. *Catches:* in the third to the sixth row, a check that reads another file for a schema: the file is there and holds `true`, so such a check would answer `Ok(())`. The rows with an address do not show by themselves that no connection was tried: a check that asked the network would fail at a name that never resolves and answer the same. That is held by the cases 49, 53 and 62. *Checks:* CR7, NW1, NW4.

**34. Parts of the same file, drafts, the two boolean schemas, a schema that names itself.**

| `D/w/schema.json` | `D/o/result.json` | Answer |
| --- | --- | --- |
| `{"$defs":{"n":{"type":"integer"}},"$ref":"#/$defs/n"}` | `1` | `Ok(())` |
| the same | `"x"` | Mismatch |
| `{"$id":"https://example.invalid/s.json","$defs":{"n":{"$anchor":"num","type":"integer"}},"$ref":"#num"}` | `1` | `Ok(())` |
| the same | `"x"` | Mismatch |
| `{"$ref":"#"}` | `{"a":[1,{"b":null}]}` | `Ok(())` |
| `{"type":"object","additionalProperties":{"$ref":"#"}}` | `{"a":{"b":{}}}` | `Ok(())` |
| the same | `{"a":{"b":1}}` | Mismatch |
| `{"$schema":"http://json-schema.org/draft-07/schema#","type":"object"}` | `1` | Mismatch |
| the same | `{}` | `Ok(())` |
| `{"$schema":"http://json-schema.org/draft-04/schema#","type":"object"}` | `1` | Mismatch |
| the same | `{}` | `Ok(())` |
| `{"$schema":"http://json-schema.org/draft-06/schema#","type":"object"}` | `1` | Mismatch |
| `{"$schema":"https://json-schema.org/draft/2019-09/schema","type":"object"}` | `1` | Mismatch |
| `{"$schema":"https://json-schema.org/draft/2020-12/schema","type":"object"}` | `{}` | `Ok(())` |
| `false` | `1` | Mismatch |
| `{"properties":{"a":false}}` | `{"a":1}` | Mismatch |

*Checks:* CR7, CR8.

**35. Results that do not match.** Every row with the answer Mismatch differs from a result that matches in one keyword. `ROWS` is the schema `{"$defs":{"row":{"type":"object","properties":{"id":{"type":"integer"}}}},"type":"object","properties":{"rows":{"type":"array","items":{"$ref":"#/$defs/row"}}}}`.

| `D/w/schema.json` | `D/o/result.json` | Answer |
| --- | --- | --- |
| `S` | `{"rows":0}` | Mismatch |
| `S` | `{"rows":"3"}` | Mismatch |
| `S` | `{}` | Mismatch |
| `S` | `{"rows":3,"extra":1}` | Mismatch |
| `S` | `[1]` | Mismatch |
| `ROWS` | `{"rows":[{"id":1},{"id":"x"}]}` | Mismatch |
| `ROWS` | `{"rows":[{"id":1},{"id":2}]}` | `Ok(())` |
| `{"enum":["api","file"]}` | `"x"` | Mismatch |
| the same | `"api"` | `Ok(())` |
| `{"type":"string","pattern":"^[a-z]+$"}` | `"X"` | Mismatch |
| the same | `"x"` | `Ok(())` |

The `error_line` of the first row is `the result file <R> does not match the schema file <W>`. *Checks:* CR8.

**36. Nothing of either file is in the error.** *Expect, for every row:* the answer of the row, and none of the four texts `format!("{error}")`, `format!("{error:?}")`, `error_line(&error)` and `check_detail(&error)`, put into lower case, holds `205-not-real`.

| `D/w/schema.json` | `D/o/result.json` | Answer |
| --- | --- | --- |
| `S` | `{"rows":3,"tok-205-not-real":1}` | Mismatch |
| `S` | `{"rows":"tok-205-not-real"}` | Mismatch |
| `ROWS` | `{"rows":[{"id":1},{"id":"tok-205-not-real"}]}` | Mismatch |
| `{"enum":["api","file"]}` | `"tok-205-not-real"` | Mismatch |
| `{"type":"string","pattern":"^[a-z]+$"}` | `"TOK-205-not-real"` | Mismatch |
| `S` | `"tok-205-not-real`, a text that is cut | `NotJson { field: File, fault: Eof, line: 1, column: 17, .. }` |
| `S` | `{"rows":3} tok-205-not-real` | `NotJson { field: File, fault: Syntax, line: 1, column: 12, .. }` |
| `S` | `tok-205-not-real` | `NotJson { field: File, fault: Syntax, line: 1, column: 2, .. }` |
| `{"const":"key-205-not-real"}` | `1` | Mismatch |
| `{"properties":{"key-205-not-real":{"type":"integer"}}}` | `{"key-205-not-real":"x"}` | Mismatch |
| `{"type":5,"description":"key-205-not-real"}` | `1` | `NotSchema { .. }` |
| `{"properties":{"key-205-not-real":{"minimum":"x"}}}` | `1` | `NotSchema { .. }` |
| `{"$ref":"https://example.invalid/key-205-not-real.json"}` | `1` | `SchemaReference { .. }` |
| `{"$ref":"#/$defs/key-205-not-real"}` | `1` | `SchemaReference { .. }` |
| `{"description":"key-205-not-real`, a text that is cut | `1` | `NotJson { field: Schema, fault: Eof, line: 1, column: 32, .. }` |

*Catches:* an error that takes a text of one of the two libraries, a place in the schema, or the address of a reference. *Checks:* CR9, SC1, SC3.

**37. `check_detail`, `CheckFailure` and `CheckVerdict`.** `MAX_CHECK_DETAIL_CHARS` is 1 024. The test builds the errors itself.

| Error | `check_detail` |
| --- | --- |
| `SchemaReference { path }` with a path of so many `a` that `error_line` has exactly 1 024 characters | equal to `error_line` |
| the same with one `a` more | the first 1 024 characters of `error_line`, then `...`: 1 027 characters |
| `SchemaReference { path }` with a path of 2 000 times `ü` | the first 1 024 characters of `error_line`, then `...`: 1 027 characters |
| `TooLarge { field: File, path: "/d/", U+001B, "x", limit: 262144 }` | `the result file /d/`, U+FFFD, `x is larger than 262144 bytes` |
| `Mismatch { file: "/o/r.json", schema: "/w/s.json" }` | `the result file /o/r.json does not match the schema file /w/s.json` |

And for every row: `CheckFailure::of(&error).detail()` is equal to `check_detail(&error)`; two failures of two equal errors are equal, and the failures of the first two rows are not. `CheckVerdict::from(Ok(()))` is `Passed`; `CheckVerdict::from(Err(error))` is equal to `CheckVerdict::Failed(CheckFailure::of(&same))`, where `same` is the error built again. *Checks:* CR12, CR13, CR14, 200 D21.

**38. Nothing is kept between two calls.** *Action:* `check_result` with the files of the fixture; the test replaces `D/w/schema.json` with `{"type":"array"}` and calls again; it replaces `D/o/result.json` with `[]` and calls again; it removes `D/w/schema.json` and calls again. *Expect:* `Ok(())`; Mismatch; `Ok(())`; `Open { field: Schema, .. }`. *Checks:* CR10.

**39. How the two paths are built.**

| The arguments and the check | The files | Answer |
| --- | --- | --- |
| `<D>/o`, `<D>/w/` with a `/` at its end; `file: ./out//result.json`, `schema: schemas/./s.json` | `D/o/out/result.json` holds `{"rows":0}`, `D/w/schemas/s.json` holds `S` | `Mismatch { file: "<D>/o/out/result.json", schema: "<D>/w/schemas/s.json" }` |
| `<D>/o`, `<D>/w`; `file: .` | those of the fixture | `Open { field: File, source }` with `WalkError::NotRegular` |
| `<D>/o`, `<D>/w`; `file: result.json/` | those of the fixture | `Ok(())` |
| `<D>/o`, `<D>/w`; `file: a..b.json` | `D/o/a..b.json` holds `{"rows":3}` | `Ok(())` |
| `<D>/o`, `<D>/w`; `file: ...` | `D/o/...` is a regular file that holds `{"rows":3}` | `Ok(())` |

*Checks:* CR2, CR3.

**40. The small types and the constants.** *Expect:* `CheckField::File.name()` is `check.file`, `CheckField::File.what()` is `result` and `CheckField::File.limit()` is 262 144; `CheckField::Schema.name()` is `check.schema`, `CheckField::Schema.what()` is `schema` and `CheckField::Schema.limit()` is 65 536. `JsonFault::Syntax` displays as `a syntax error` and `JsonFault::Eof` as `the text ends too early`. `MAX_RESULT_BYTES` is 262 144, `MAX_SCHEMA_BYTES` is 65 536 and `MAX_CHECK_DETAIL_CHARS` is 1 024. `CHECK_TIME_LIMIT` is `Duration::from_secs(10)`. `DETAIL_CHECK_TIMED_OUT` is `the result check gave no answer within 10s`, and `DETAIL_CHECK_NOT_MADE` is `the result check could not be made: `. `CheckRequest::new(a, b, c)` has `output_dir` a, `workdir` b and `check` c. *Checks:* 5.2, 5.3.

**41. `NoChecker`.** *Action:* `NoChecker.check(&request)` with a request whose two folders do not exist, polled once with a waker that does nothing. *Expect:* the poll is ready with `Err(NoCheckerError::Absent)`, whose `Display` text is `this engine has no result checker`. *Checks:* CR15.

**42. The documents of the review that are safe to judge.** `TREE` is this schema, of 314 bytes:

```json
{"$ref":"#/$defs/node","$defs":{"node":{"anyOf":[{"$ref":"#/$defs/a"},{"$ref":"#/$defs/b"}]},"a":{"type":"object","required":["kind"],"properties":{"kind":{"const":"a"},"child":{"$ref":"#/$defs/node"}}},"b":{"type":"object","required":["kind"],"properties":{"kind":{"const":"b"},"child":{"$ref":"#/$defs/node"}}}}}
```

`K1` is the schema `{"$ref":"#/$defs/l0","$defs":{…}}` whose definitions are `l0` to `l19`, each `{"anyOf":[N,N]}` where N is `{"$ref":"#/$defs/l<k+1>"}` for the definition `l<k>`, and `l20`, which is `{"type":"string"}`; the definitions stand in that order with a comma between them, and the text has 1 307 bytes.

| `D/w/schema.json` | `D/o/result.json` | Answer |
| --- | --- | --- |
| `TREE` | 15 times `{"kind":"a","child":`, then `{"kind":"c"}`, then 15 times `}`: 327 bytes | Mismatch |
| `TREE` | the same with `{"kind":"a"}` as the innermost object | `Ok(())` |
| `TREE` | `{"kind":"b","child":{"kind":"a","child":{"kind":"b"}}}` | `Ok(())` |
| `K1` | `1` | Mismatch |

These are the two documents for which `Validator::validate` took 238 MiB and 1 299 MiB (`spec.md`, 2.1); with `is_valid` each is judged in microseconds. The case holds the answer. That no other call of the library is used is held by the cases 53 and 63, and not by a measurement of time or memory. *Checks:* CR8, DC4.

## Unit cases

None of these is frozen: they are the developer's, and a later task that changes a statement changes its case.

| # | Case | Checks |
| --- | --- | --- |
| 43 | The rest of a text and the path of a file: an empty rest, parts that are `.`, doubled `/`, a folder with and without a `/` at its end | CR3 |
| 44 | In the place of unit case 33 of 201. Its two tests, `case_33_a_step_with_a_check_succeeds_unchecked` and `case_33_a_failed_attempt_of_a_step_with_a_check_is_retried` in `crates/pero-engine/src/tests/retries.rs`, are removed in the same commit that puts the check into the end sequence, and the tests of this case are added in it: with the check the first of the two never ends and the second fails (`spec.md`, section 13). The workflow is `HEAD` and a step `{id: a, run: echo a, check: {file: result.json, schema: schema.json}, retries: {attempts: 2, delay: 30s}}`; the engine has no checker; neither file exists. Attempt 1 ends with code 0: the step is `waiting_for_retry` with one attempt that has `exit_code` 0, the reason `check_failed` and the `detail` `the result check could not be made: this engine has no result checker`. The same start with code 1: the reason is `exit_code`, and no `detail`. Each test compares at the write `a waiting_for_retry` and does not await the end of the run, which would wait for a retry on a clock that nobody moves | CK13, CK1, 201 RT2 |
| 45 | The `Display` text of every variant of `CheckError`, as 5.2 writes it, for both values of `field`; `NoCheckerError::Absent` | 5.2, 5.3 |
| 46 | With a store that counts, the result of an attempt is read once: for an attempt without a check, for one whose check passes, for one whose check fails and for one whose check runs out of time | CK7, 200 E2 |
| 47 | With a logger that records: one line at `warn` for a check that could not be made, with the run, the key, the number of the attempt and the line of the error; one at `warn` for a check that gave no answer in time, with the limit; none for a check that passed or failed. No line holds a `detail` of a failed check, a command text or a value of a variable | LC1 to LC4, SC4 |
| 48 | `DETAIL_CHECK_TIMED_OUT` is `the result check gave no answer within ` followed by the `Display` of `CHECK_TIME_LIMIT` | 5.3 |
| 49 | The retriever of the check answers an error for an `https:` address, an `http:` address, a `file:` address, a `urn:` and the address that the library makes of a relative reference, and touches nothing | NW1, NW3, CR7 |
| 50 | From a step state without an invocation: the checker is not called, and the attempt gets `check_failed` with the `detail` `the result check could not be made: the step state names no working directory` | CK2 |
| 51 | `with_gate`, `with_history` and `with_checker`, applied in each of their six orders to `Engine::new`, give an engine of the same type, and a run of CHKONE with a scripted checker is checked by it once | 5.4; 200 section 8, rule 1 |

## Reading cases

| # | Case | Checks |
| --- | --- | --- |
| 52 | In the place of reading case 34 of 201. The crate awaits two kinds of sleep and no other: `Clock::sleep_until` with the `retry_at` of a written state, and `Clock::sleep(CHECK_TIME_LIMIT)` around the one call of the checker. Where the two futures of a check are awaited together the check is polled first, by a `biased` selection or by a poll function that asks it first. The sleep of a check is dropped before the write that records the attempt, and the future of the check too when the limit was reached. Nothing of `tokio::time` is named; for a check the run task starts no task, no thread and no blocking task. A close still awaits no sleep (202 CD2) | CK3, CK4, DC2, DC3 |
| 53 | In the place of reading case 38 of 201 and of reading case 38 of 202. The `check` of a step is read in one place, where the request of CK2 is built, and the engine passes its two texts on unchanged. `jsonschema` is named only in the module of `check_result`; a validator is built only through `jsonschema::options().with_retriever(…).build(…)` with a retriever that returns an error and does nothing else, and is asked only through `is_valid`. The crate touches the file system in the three places of DC1; the code of the check opens a file only through `pero_platform::open_walked` and names no `std::fs` function that opens, reads or asks about a path. Outside tests `check_result` has no caller. The reason `check_failed` is written in one place | CK2, CK13, CR4, CR7, DC1, DC4, FR1, NW1 |
| 54 | Of an error of `serde_json` the code reads `classify()`, `line()` and `column()`; of an error of the build of a validator the variant of its kind, without its content. No `Display`, `Debug` or `masked()` text of either library reaches a `CheckError` or the log, and no value of a document is formatted. The crate has no `static`, no `OnceLock` and no cache that holds a schema, a validator or a result | CR9, CR10, DC5, SC3 |
| 55 | No item of 200, 201 and 202 has changed but one: `Engine` has the sixth type parameter `C` with the default `NoChecker`. No bound of `S`, `P`, `L`, `G` or `H` is wider than on main; `StepLauncher`, `StartedAttempt`, `Gate` and `HistoryStore` have no new method; `Engine::new` has its six arguments; no variant was added to an error enum of 200 to 202. Nothing that the task added calls `StartedAttempt::stopper` or a `StopFn`, starts a process, sends a signal or keeps a secret value. `with_checker` keeps the checker as a value of the engine and starts nothing: an engine that drives no run has no task, no timer and no thread for it. `crates/pero-engine/Cargo.toml` has the two new dependencies and no new feature of `tokio` other than, at most, `macros` | 5.4, 5.5, DC6, DC7; section 11; 200 section 8 |
| 56 | A named pipe at the place of one of the two files cannot hold a check: the file is opened by `open_walked`, which does not wait for a writer. No test makes such a pipe, because a test that hangs there could not be ended | CR11 |
| 57 | The branch of CK2 for a state without an invocation does not call the checker. When the run task is dropped, nothing keeps the future of a check alive: it is owned by the end sequence and by nothing else (the acceptance case 67 holds the same by a run). Outside tests there is no `unwrap`, `expect`, `panic!` or `unreachable!` in what the task added, and `CheckError` has no variant that `check_result` cannot return | CK2, CK14, `CLAUDE.md` |
| 58 | A unit test that pins an order which no statement of 200 to 202 or of this task gives says so in a comment | 10.3 |

## Command cases

Every run of the unit tests of the crate has a time limit around it (TC9). `main...HEAD` in a command is the change of the task branch since it left main, whatever main has got since.

| # | Command | Expect | Checks |
| --- | --- | --- | --- |
| 59 | `cargo test -p pero-acceptance --test engine_check`, on macOS and on Linux | Green; no line of standard error starts with `did not run` | TC1, TC9 |
| 60 | On the tree of the task branch after it was updated with main. `ls -d tests/acceptance/tests/engine_*` gives the engine targets that main holds at that moment; “the other targets” are all of them but `engine_check`. Today they are `engine_core`, `engine_core_real`, `engine_retries`, `engine_retries_real`, `engine_hooks` and `engine_hooks_real`, and `engine_adopt` and `engine_adopt_real` join them when 203 is merged. Then: `cargo test -p pero-acceptance` with one `--test` for each of the other targets whose name does not end with `_real`; the same for those whose name ends with `_real`, with a time limit of ten minutes at least and never interrupted; `git diff --exit-code main...HEAD -- tests/acceptance ':(exclude)tests/acceptance/tests/engine_check'`; and `grep -rn 'check:'` over the folders of the other targets | Green; the diff is empty; no line that the search finds is the key `check` of a step in a workflow text, and the tester names every line found with what it is. On the tree of this design the search finds one line, in `tests/acceptance/tests/engine_core/support.rs`: the text of a panic, `does not pass the check: {error}` | section 13, TC2, TC10 |
| 61 | `cargo test -p pero-engine --lib`, under a time limit | Green | TC9 |
| 62 | `cargo tree --workspace -e features -i jsonschema --locked`; `grep -c 'name = "reqwest"' Cargo.lock`; and `git diff main...HEAD -- Cargo.lock Cargo.toml` | The tree names `pero-engine` and `pero-acceptance` as the users of `jsonschema`, and no line of it holds `jsonschema feature`: no feature of the library is on, so neither `default`, `resolve-http`, `resolve-file` nor `tls-aws-lc-rs`. The count is 0. The diff of the lock file is the two names `jsonschema` and `pero-platform` in the entry of `pero-engine`; the root `Cargo.toml` has no diff | NW2, NW3, section 11 |
| 63 | A search of `crates/pero-engine/src`, outside its tests, for `.validate(`, `iter_errors`, `.evaluate(`, `.apply(`, `validator_for`, `jsonschema::is_valid`, `jsonschema::validate`, `spawn_blocking`, `std::net`, `tokio::net`, `tokio::time`, `tokio::process` and `std::process` | Nothing is found | DC2, DC4, DC6, NW5, CK3 |
| 64 | `scripts/check.sh`, after `cargo test -p pero-acceptance --test ops_wire_prune case_67` has passed alone on that tree | Green | `CLAUDE.md` |
| 65 | `git diff --stat main...HEAD` | Only paths below `crates/pero-engine/`, `tests/acceptance/tests/engine_check/` and `tasks/205-engine-result-check/`, and the files `Cargo.lock` and `docs/open-questions.md` | section 11, TC2 |
| 66 | `ls -d ~/.pero` before and after | It does not exist | |

## The hostile documents of the review, and where each is a case

The review of 201 (F1) names documents that end or hold a process that judges them. Section 2.1 of the specification repeats them and adds two, and the review of 205 (F1) adds one that takes the memory of that process. None of them is run in the test process of this task (TC7, 10.4): a test thread has a stack of 2 MiB, a test cannot end a thread that spins, and a test binary that takes hundreds of megabytes starves the other tests. What the engine does with each is a case here, with a stand-in at the place of the check; the document itself, with a real check process, is a case of 213 (`spec.md`, 10.5).

| The document | What the check does | The engine's side, in this task | With a real process, in 213 |
| --- | --- | --- | --- |
| The ring of `$ref` with nested arrays | It overflows the stack of its thread, which ends its process | Case 15, third row, and case 24: the checker answers with an error, the attempt is `check_failed` with `DETAIL_CHECK_NOT_MADE`, and the run goes on | “The ring that overflows”: the child ends, the test process and the engine live |
| The ring of `allOf` that stays on one value | `is_valid` does not return | Cases 16, 18 and 21: the check is held, the clock of the test is moved by `CHECK_TIME_LIMIT`, the attempt is `check_failed` with `DETAIL_CHECK_TIMED_OUT` and the check is dropped. The bound is a moment on the `ManualClock`, not a measured time | “The check that never answers”: the same move of the clock, and no check process is left |
| The tree and K1, which `validate` judges in 0.15 s to 1.4 s with 238 MiB to 1.3 GiB | `is_valid` answers in microseconds | Case 42 holds the answers; cases 53 and 63 hold that `is_valid` is the only call | |
| A schema inside the size bound whose build takes hundreds of megabytes: 2 000 patterns with a repeat count of 2 000, 60 901 bytes, 442 MiB (iteration 2; the review of 205, F1) | It takes them in the check process. Where that process has a limit on its memory (on Linux, BD10) an allocation fails and the process ends without an answer; where it has none (on macOS) the check answers | Case 15, third row, and case 24, for the check that ended without an answer. No case builds the schema: K1 of the specification | “A schema that costs memory”: one case, whose expected result follows the limit that the design of 214 decides. 213 also measures the `pero` binary |
