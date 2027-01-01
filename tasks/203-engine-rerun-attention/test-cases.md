# 203-engine-rerun-attention: test cases

Design iteration 2, after `design-review-1.md`. The cases 1 to 68 keep their numbers; the cases that iteration 2 adds are 69 to 75, and `notes.md` (“Design 2”) lists every case that changed. The statements are those of `spec.md`: section 5 (AD, TU, WA, LS, CT, RG, GA, AL, DC), section 4 and section 10 (TA). A statement of `tasks/200-engine-core/spec.md` is cited as “200 E6”, one of `tasks/201-engine-retries-check/spec.md` as “201 WT7”, one of `tasks/202-engine-hooks-notify/spec.md` as “202 CL2”.

## Kinds

| Kind | Who writes or runs it | Where | Cases |
| --- | --- | --- | --- |
| **acceptance, in-process** | The acceptance test author, from the specification alone; frozen | `tests/acceptance/tests/engine_adopt/` | 1 to 45, and 69 to 75 |
| **acceptance, real wrapper** | The same | `tests/acceptance/tests/engine_adopt_real/` | 46 to 48 |
| **unit** | The developer | `crates/pero-engine/src/` | 49 to 53, with 53a |
| **reading** | The code reviewer, by reading the code | | 54 to 61, with 58a |
| **command** | The integration tester, by running a command | | 62 to 68 |

The cases 44 and 45 call a function directly and need no engine. The cases 1 to 43 and 69 to 75 start no process. Only the cases 46 to 48 need a real `pero wrapper`; they start it through the launcher of the harness, and every command in them ends by itself within a bound that the command holds (TA11, TA12).

Every case compares something that a wrong engine gets wrong. Where that is not plain, the case says so under *Catches*. No case passes by counting cases, and no case depends on a permission that root ignores (TA9).

A test never matches an error enum of the engine exhaustively: it uses `matches!` or `let … else` (200, 4.6).

**No case of this file waits without a bound.** Every await of an acceptance case goes through `pero_acceptance::within` (TA1). No unit case waits for an event of a run task (spec, 10.4).

**The frozen tests of 200, 201 and 202 stay as they are**: the targets `engine_core`, `engine_core_real`, `engine_retries`, `engine_retries_real`, `engine_hooks` and `engine_hooks_real` are not changed, and there is no `frozen-change.diff` (spec, 10.1). Case 63 holds that.

## The fixture of `engine_adopt`

Every case from 1 to 43 and from 69 to 75 starts from the fixture of `engine_core` (`tasks/200-engine-core/test-cases.md`, “The fixture of `engine_core`”): `ROOT`, the configuration, the recording store around a `FileStore`, the `ManualClock` at T0 = `2026-12-25T03:00:00.000Z`, the list of events with its names, `RID` = `2026-12-25T03-00-00Z_0007`, `ENV(x)`, `RUN`, `STEP(x)`, `ATT(x, n)`; and it uses `HENV(K, S, F)`, the names of the events of an entry, “the quartet of `K`”, “an earlier run `P(s, X)`” and “the recording history” as `tasks/202-engine-hooks-notify/test-cases.md` defines them. In addition:

- **Nothing is accepted.** The fixture is `Fixture::bare()`: the store has no workflow, unless the case says *accepted*, which is `Fixture::new` with the workflow of the case, or names a *space file*, which is `Fixture::with_space_file`.
- **The engine** is built by the kit from the store, the spaces, the provider and the clock of the fixture, with the launcher of the kit (TA5) and `Fixture::settings()`. Its gate is `Unlimited` unless the case names *the gate*, which is the gate of the kit (TA5a) around the recording gate in the mode the case says, *by hand* or *at once*. Its history is the `FileStore` of the fixture unless the case names *the recording history*.
- **A seeded run** (TA3) is written as “Seeded: W; run S; then the states”. The run `RID` of `demo/w` is created through the seeding store from the run state `run_state(queued, None)`, the context `context(W)`, the bytes of `HEAD` + W and the state `waiting` of every step of W. Then the seeding store writes the states that the case names, in the order of the case, and last, when S is not `queued`, the run state `run_state(S, None)`. The seeding store is dropped before the engine is built. A step that the case does not name is `waiting`.
- **The states of a seeded command.** `x` is a step or the key of an entry. Every state that has an attempt has the invocation `SEEDED` = `{"command":"echo seeded","workdir":"<ROOT>/apps","machine":"oldhost","env":{}}`, so that a test can see that a write of the engine left it as it was.

  | Written | Status | Attempts |
  | --- | --- | --- |
  | `x: open` | `running` | `[{"number":1,"started_at":T0}]` |
  | `x: open(P)` | `running` | the same with `"process":P` |
  | `x: success(s)` | `success` | `[{"number":1,"started_at":T0,"ended_at":T0 + s s,"exit_code":0}]` |
  | `x: failed(s)` | `failed` | `[{"number":1,"started_at":T0,"ended_at":T0 + s s,"exit_code":1,"reason":"exit_code"}]` |
  | `x: lost(s)` | `lost` | `[{"number":1,"started_at":T0,"ended_at":T0 + s s,"reason":"lost","detail":DETAIL_NO_RESULT}]` |
  | `x: lost(s, P)` | `lost` | the same with `"process":P` |
  | `K: waiting` | `waiting` | none, and no invocation |

- **The processes.** P1 = `{"pid":4000001,"start":"seed-1"}` and P2 = `{"pid":4000002,"start":"seed-2"}` are made up. Q = `{"pid":4000009,"start":"kit"}` is what the launcher of the kit gives an attempt where a case says so; otherwise it gives the process of the stand-in, written `{…}`. “P is alive”, “P is gone”, “P is unknown” set the script of `is_alive` (TA5); a process that no case names is unknown. *The questions of P* is how often `is_alive` was asked for P.
- **A result on disk**, `RES(x, n, s, c)`, is TA4: the result of the attempt n of `x` of the run `RID`, started at T0, ended at T0 + s s, `exited` with the code c, with no `stop` and no `log_stop`, at `ATT(x, n).result_file`. **A result that the storage refuses to read** is an empty directory at that path (TA4); the test removes it with `std::fs::remove_dir` before it writes a result there.
- **“`adopt` at T0 + s s”** sets the clock to T0 + s s and calls `engine.adopt(&rid_ref())` under `within`. Unless the case says otherwise the answer is `Ok(Adoption::Driven(run))`, and `end()` is `run.end()` under `within`.
- **“`x` ends with code c at T0 + s s”**, for an attempt that the launcher of the kit started: the test writes the result of that attempt, with the number of the launch, to `result_file` of the launch, with one rename; sets the clock; and ends the wait. “The wait of `x` ends with no result at T0 + s s” sets the clock and ends the wait without a file; “with an error” makes the wait answer an error. Before a test ends an attempt it has awaited its launch.
- **A wait of the watch passes** (TA6): the test awaits `wait_for_pending(k)` under `within`, with k = 1 unless the case says, and calls `advance(WATCH_POLL)`. “n waits pass” does that n times. When that returns, the n-th wait has completed on the clock and the run task has not run yet: **the look that follows a wait is made only when the test awaits again.** The looks of a watch are counted from 0: look 0 is the one at the take-up, and look n follows the n-th wait.
- **The engine has looked**: the test awaits `wait_for_pending(k)` under `within` once more. It returns when the engine has made the look of that moment and waits again, so it is used only where that look leaves the watch running. Three rules follow, and every case of this file is written by them:
  1. *Before a change.* Before a test changes anything that a look reads for an attempt that is watched or an entry that is being settled (the script of a process, a result file, a directory in its place), the engine has looked: after `adopt`, and after the waits that the case lets pass before the change. So the look after those waits sees what was there before the change, and the change is seen at the look after the next wait. A case writes “the engine has looked” where this applies.
  2. *Before a comparison.* Where a case says that nothing was written after some waits, or gives a number of questions at that point, the engine has looked, and the test then gives the runtime 32 turns.
  3. *Where the watch ends.* Where the look after the last wait of a case ends the watch, no sleep is pending after it. The test then awaits the event that the case expects, or `end()`, and never `wait_for_pending`.
- **N** is `waits_until_lost(60 s, 60 s)` = 63, the number for a command with the timeout of `HEAD` and the default grace.
- “Nothing follows” is TA7. A document is compared as the value of its type; a JSON text below is that value in compact form, and a member that the text does not show is absent.
- With the gate `Unlimited` the events of a case are the writes, the launches and the calls of the provider. With the gate of the kit they also hold `ask …`, `grant` and `drop …`, and *the list of the gate* holds `again run` and `again K` (TA5a).

## The workflows and the space files

Every workflow text is `HEAD` of 200 followed by the text of the table, with a line feed at the end of every line.

| Name | Text after `HEAD` |
| --- | --- |
| ONE, CHAIN, PAR, JOIN, DIAMOND, POOL, SECRET | as in the frozen file `tests/acceptance/tests/engine_core/support.rs` |
| HOOKS, CHAINH, PAIR, NOTE | as in `tasks/202-engine-hooks-notify/test-cases.md` |
| SAFE | `steps:`<br>`  - {id: a, run: echo a, safe_to_restart: true}`<br>`  - {id: b, run: echo b, needs: [a]}` |
| SAFE2 | `steps:`<br>`  - {id: a, run: echo a, safe_to_restart: true, retries: {attempts: 2, delay: 30s}}` |
| SAFE3 | `steps:`<br>`  - {id: a, run: echo a, safe_to_restart: true, retries: {attempts: 3, delay: 30s}}` |
| PAIR_SAFE | `steps:`<br>`  - {id: a, run: echo a}`<br>`  - {id: b, run: echo b, safe_to_restart: true}` |
| RETRY1 | `steps:`<br>`  - {id: a, run: echo a, retries: {attempts: 2, delay: 30s}}` |
| RETRY_PAIR | `steps:`<br>`  - {id: a, run: echo a, retries: {attempts: 2, delay: 30s}}`<br>`  - {id: b, run: echo b}` |
| TIMES | `steps:`<br>`  - {id: a, run: echo a, timeout: 10s, grace: 4s}` |
| SET1 | `steps:`<br>`  - {id: a, run: echo a}`<br>`on_success:`<br>`  - {run: echo ok, timeout: 90s}` |
| NOTE2 | `steps:`<br>`  - {id: a, run: echo a}`<br>`notify:`<br>`  failed:`<br>`    - {run: echo nf0}`<br>`    - {run: echo nf1}` |
| NOTE_PAR | `steps:`<br>`  - {id: a, run: echo a}`<br>`  - {id: b, run: echo b}`<br>`notify:`<br>`  failed:`<br>`    - {run: echo nf}` |
| SRCP | `params:`<br>`  region: {type: string, default: eu}`<br>`steps:`<br>`  - {id: a, run: echo a, workdir: ./jobs}` |

The space file SPACE_N is that of 202: a default command `echo df` for `failed` and `echo dr` for `recovered`, each with the timeout `30s`.

## Acceptance cases, `engine_adopt`: `adopt` and its answers

**1. A run without a marker is not active.** *Start, first form:* no run. *Second form:* Seeded: ONE; run `running`; `a: success(5)`; then the seeding store writes the run state `success` with `ended_at` T0 + 5 s, which removes the marker. *Action:* `adopt` at T0 + 100 s, twice. *Expect:* both answers are `Ok(Adoption::NotActive)`; the list of events is empty; `data_tree()` is what it was before the first call. *Checks:* AD2, AD10.

**2. A marker that a creation left.** *Start:* Seeded: ONE; run `queued`; then the file `run.json` of `RUN.dir` is removed. `active()` holds `RID`. *Action:* `adopt` at T0 + 100 s, twice. *Expect:* the first answer is `Ok(Adoption::Leftover)` and the second `Ok(Adoption::NotActive)`; after the first, `active()` is empty; the list of events is empty; the run folder is as it was. *Checks:* AD2.

**3. A finished run that still has its marker.** *Start:* Seeded: HOOKS; run `running`; `a: success(5)`; then `run.json` is replaced with the bytes of `run_state(success, Some(T0 + 5 s))`. `active()` holds `RID`. *Action:* `adopt` at T0 + 100 s. *Expect:* `Ok(Adoption::Finished(RunStatus::Success))`. The events are exactly `run success`, and its document is the seeded finished state, with `ended_at` T0 + 5 s. `active()` is empty. Nothing follows: no launch, no state of an entry. A second `adopt` answers `Ok(NotActive)`. *The same for* a seeded state `failed` and for `cancelled`, with `Finished(Failed)` and `Finished(Cancelled)`. *Second form:* the store is told to fail the write `run success`. *Expect:* `Err(AdoptError::Write { .. })`; `active()` still holds `RID`; a second `adopt` answers `Ok(Finished(Success))`, and `active()` is empty then. *Catches:* an engine that gives a finished run a run task and starts `on_success`, or that writes a new `ended_at`; one that holds the run after the error. *Checks:* AD5, AD11, RG1.

**4. A run that the engine holds.** *First form:* Seeded: ONE; run `running`; `a: open(P1)`; P1 is alive. *Action:* `adopt` at T0 + 100 s; the test awaits `wait_for_pending(1)`; `adopt` again; `RES(a, 1, 101, 0)`; one wait passes; `end()`; `adopt` a third time. *Expect:* the second answer is `Err(AdoptError::Held { .. })`, it added no event, and `pending_sleeps()` is still 1; `end()` is `Ok(Success)`; the third answer is `Ok(NotActive)`. *Second form:* ONE accepted. *Action:* `start_run`; `adopt` of `run_ref()` of the started run; `a` ends with code 0 at T0 + 5 s; `end()`. *Expect:* `Err(Held)` with no event added; `Ok(Success)`. *Third form, a run that broke:* Seeded as in the first form, with P1 gone; the store is told to fail the write `a lost`. *Action:* `adopt` at T0 + 100 s; `end()`; `adopt` again; `end()` of the second. *Expect:* the first `end()` is an `Err`; the second `adopt` is `Ok(Driven)`; the events are exactly `a lost` (failed), `a lost`, `run needs_attention`; the second `end()` is `Ok(NeedsAttention)`; the questions of P1 are 2. *Checks:* AD1, AD11, AD13, RG1, RG2, RG5.

**5. A space that is not configured.** *Start:* a run of `other/w` with the id `RID`, created through the seeding store from the documents of the fixture with the space changed; run `running`. *Action:* `adopt` of that address, twice. *Expect:* both answers are `Err(AdoptError::UnknownSpace { .. })`; the list of events is empty; `active()` holds the run. *Second form, added in iteration 2:* the same run, and then the file `run.json` of its folder is replaced with the bytes of its run state with the status `success` and `ended_at` T0 + 5 s, as in case 3. *Action:* `adopt` of that address, twice. *Expect:* the first answer is `Ok(Adoption::Finished(RunStatus::Success))`; the events are exactly `run success`, with `ended_at` T0 + 5 s; `active()` is empty; the second answer is `Ok(NotActive)`. *Catches:* an engine that looks the space up before it looks at the status, so that a finished run of a space that was removed keeps its marker for ever. *Checks:* AD3, AD5, AD11, K8.

**6. Documents that cannot be taken up.** *For every row:* the start of the row; `adopt` at T0 + 100 s, twice. *Expect, for every row:* both answers are the error of the row; the list of events is empty; `active()` holds `RID`; `record_reads()` is 0.

| Start | Error |
| --- | --- |
| Seeded: ONE; run `running`; then `run.json` is replaced with an empty file | `Read` |
| Seeded: ONE; run `running`; then `RUN.context_file` is removed | `NoContext` |
| Seeded: ONE; run `running`; then `RUN.context_file` is replaced with an empty file (added in iteration 2) | `Read` |
| Seeded: ONE; run `running`; then the file `workflow.yaml` of `RUN.dir` is removed (added in iteration 2) | `Read` |
| Seeded: ONE; run `running`; then the file `state.json` of `STEP(a).dir` is replaced with an empty file (added in iteration 2) | `Read` |
| A run created from the bytes `HEAD` + `steps: 7`, with the hash of those bytes in its context and no step state; run `running` | `Workflow` |
| CHAIN, created with the states of `a` and `c` only; run `running` | `StepState` with the step `b` |
| Seeded: ONE; run `running`; `a` with the status `running` and no attempt | `StepState` with `a` |
| Seeded: ONE; run `running`; `a` with the status `waiting` and the open attempt 1 | `StepState` with `a` |
| CHAIN, created with the states of `a` and `c` only; run `running`; `c` with the status `running` and no attempt | `StepState` with `b`, the first in the order of the file |
| Seeded: HOOKS; run `running`; `a: success(5)`; `always.0` with the status `success` and the open attempt 1 | `StepState` with `always.0` |

*One more row, with three calls:* Seeded: ONE; run `running`; `RUN.context_file` removed. The first `adopt` answers `NoContext`. Then `run.json` is removed. The second answers `Err(AdoptError::NoRunState { .. })` and not `Ok(Leftover)`: the store owns the run since the first call. `active()` holds `RID`. *Catches:* an engine that takes a run up from half of its documents, or that holds a run after an error. *Checks:* AD4, AD7, AD8, AD10, AD11.

**7. A run with a cancel request.** *Start:* Seeded: ONE; run `running`, whose state has the request `{kind: cancel, by: alice, at: T0 + 50 s}`; `a: open(P1)`; P1 is alive. *Action:* `adopt` at T0 + 100 s. *Expect:* `Err(AdoptError::CancelRequested { .. })`; the list of events is empty; the questions of P1 are 0; `active()` holds `RID`. *Checks:* AD6.

**8. `adopt` writes nothing and asks nothing; the run task does.** *Start:* the gate, by hand. Seeded: CHAIN; run `running`; `a: success(5)`; `b: open(P1)`; P1 is alive. *Action and expect, step by step:*

1. `adopt` at T0 + 100 s answers `Ok(Driven(run))`. Before the test awaits anything else: the list of events and the list of the gate are empty, the questions of P1 are 0, `record_reads()` is 0 and `pending_sleeps()` is 0. `run.run_ref()` is `rid_ref()`, and `run.summary()` is `RunSummary::new` of the seeded run state and context.
2. After `seen("ask run")` and 32 turns: the events are exactly `ask run`; the list of the gate is exactly `again run`; the questions of P1 are 0.
3. The test grants `run`. After `seen("ask b")` and 32 turns: the events are `ask run`, `grant`, `ask b`; the list of the gate is `again run`, `again b` with no pool; the questions of P1 are 0 and `pending_sleeps()` is 0.
4. The test grants `b` and awaits `wait_for_pending(1)`: the questions of P1 are 1.
5. `RES(b, 1, 101, 0)`; one wait passes; the test grants `c` when it is asked; `c` ends with code 0 at T0 + 110 s; `end()` is `Ok(Success)`.

The events of the whole case are exactly `ask run`, `grant`, `ask b`, `grant`, `b success`, `drop b`, `ask c`, `grant`, `c running`, `start c`, `c running`, `c success`, `drop c`, `run success`, `drop run`. There is no `run running`. The list of the gate is still `again run`, `again b`: `c` was asked for through `Gate::step`. *Catches:* an `adopt` that works before it answers; a watch that begins before its permit; a run that waits at `Gate::run` like a new one. *Checks:* AD9, AD10, TU1, TU4, TU7, GA1, GA2.

**9. The documents of the run are its source.** *Start:* the fixture accepts PAR as version 1 of `w`, with the source root `<ROOT>/other`. The folder `<ROOT>/clone/jobs` exists. A run is created through the seeding store from the bytes of `HEAD` + SRCP and `context(SRCP)` with `workflow_version` 2, `source_root` `<ROOT>/clone`, `params` `{region: "us"}` and `overridden` `[region]`; run `queued`. *Action:* `adopt` at T0 + 100 s; `a` ends with code 0 at T0 + 101 s; `end()`. *Expect:* `Ok(Success)`. The launcher was called once, for `a`, with the `command` `echo a`, the `workdir` `<ROOT>/clone/jobs` and an `env` that holds `PERO_PARAM_REGION` = `us`. The invocation of `a` in the store has that `workdir`. `record_reads()` is 0. *Catches:* an engine that reads the accepted record at an adoption: it would run the three steps of PAR, or look for `./jobs` under `<ROOT>/other`, or give `eu`. *Checks:* AD7, AD10, AD12; 032.

## Acceptance cases, `engine_adopt`: the take-up of steps

**10. A run that was created and not admitted.** *Start:* the gate, at once. Seeded: CHAIN; run `queued`. *Action:* `adopt` at T0 + 100 s; `a`, `b` and `c` end with code 0 at T0 + 101 s, T0 + 102 s and T0 + 103 s; `end()`. *Expect:* `Ok(Success)`. The events are exactly `ask run`, `grant`, `run running`, then for `a`, `b` and `c` in turn `ask x`, `grant`, `x running`, `start x`, `x running`, `x success`, `drop x`, then `run success`, `drop run`. The list of the gate is empty. The document of `run running` has `started_at` T0. The attempt of `a` has `started_at` T0 + 100 s. *Checks:* TU1, TU7, GA1; 200 O1.

**11. A run that was admitted and had started nothing.** *Start:* the recording gate of the fixture itself, at once, which overrides neither new method. Seeded: CHAIN; run `running`. *Action:* as in case 10. *Expect:* `Ok(Success)`; the events are those of case 10 without `run running`; the writes of the run state are exactly `run success`. *Second form:* the gate of the kit, at once. *Expect:* the same events, and the list of the gate is exactly `again run`. *Catches:* an engine that writes `running` a second time; a default body of `run_again` that does not call `run`. *Checks:* TU1, TU10, GA1, GA3.

**12. An open attempt whose result is there.** *For every row:* the start of the row; `adopt` at T0 + 100 s; what the row says; `end()`. *Expect, for every row:* the questions of P1 are 0, and `pending_sleeps()` is 0 when the test ends.

| Start | Expect |
| --- | --- |
| Seeded: ONE; run `running`; `a: open(P1)`; on disk the result of attempt 1 of `a`, ended at T0 + 5 s with code 0 and a `log_stop` that the case makes up | `Ok(Success)`; the events are exactly `a success`, `run success`. The state of `a`: `success`, the invocation `SEEDED`, the attempt `{"number":1,"started_at":T0,"ended_at":T0 + 5 s,"exit_code":0,"process":P1}` with that `log_stop`. `run success` has `ended_at` T0 + 100 s |
| Seeded: RETRY1; run `running`; `a: open(P1)`; `RES(a, 1, 5, 1)`. Then `a` ends with code 0 at T0 + 105 s | `Ok(Success)`; the events are exactly `a waiting_for_retry`, `a running`, `start a`, `a running`, `a success`, `run success`. `a waiting_for_retry` has `retry_at` T0 + 35 s and the attempt 1 with `ended_at` T0 + 5 s, `exit_code` 1 and the reason `exit_code`. The launch has `attempt` 2 and the files of `ATT(a, 2)`; the attempt 2 has `started_at` T0 + 100 s |
| Seeded: CHAIN; run `running`; `a: open(P1)`; `RES(a, 1, 5, 1)` | `Ok(Failed)`; the events are exactly `a failed`, `b not_run`, `c not_run`, `run failed` |
| Seeded: ONE; run `running`; `a: open(P1)`; the result file of attempt 1 of `a` holds the one byte `{` | `Ok(NeedsAttention)`; the events are exactly `a lost`, `run needs_attention`; the `detail` of the attempt starts with `DETAIL_BAD_RESULT`; `ended_at` is T0 + 100 s |

*Catches:* an engine that asks for the process before it looks for the result; one that records the end without the retry decision or without `log_stop`. *Checks:* TU4, WA1, WA7; 200 E3, E4, T1, T3; 201 RT4, WT3, WT4.

**13. A wrapper that still runs is waited for.** *Start:* Seeded: ONE; run `running`; `a: open(P1)`; P1 is alive. *Action:* `adopt` at T0 + 100 s; the engine has looked; 70 waits pass; the engine has looked; `RES(a, 1, 239, 0)`; one wait passes; `end()`. *Expect:* after the first “has looked”, `pending_sleeps()` is 1 and `next_deadline()` is T0 + 102 s. After the 70 waits and the second “has looked” nothing was written, the state of `a` is the seeded one, and the run is `running`. Then the events are exactly `a success`, `run success`, and `end()` is `Ok(Success)`; `a` has `ended_at` T0 + 239 s and `run success` has `ended_at` T0 + 242 s. The questions of P1 are 71: one at each of the looks 0 to 70, which found no result, and none at look 71, which found it. *Catches:* an engine that gives up a live wrapper after the time of the time rule; one that looks at another pace than `WATCH_POLL`. *Checks:* WA1, WA2, WA3, WA4, WA11, K7.

**14. A wrapper that is gone: the step is lost.** *Start:* Seeded: ONE; run `running`; `a: open(P1)`; P1 is gone. *Action:* `adopt` at T0 + 100 s; `end()`; `adopt` again. *Expect:* `Ok(NeedsAttention)`. The events are exactly `a lost`, `run needs_attention`. The state of `a`: `lost`, the invocation `SEEDED`, the attempt `{"number":1,"started_at":T0,"ended_at":T0 + 100 s,"reason":"lost","detail":DETAIL_NO_RESULT,"process":P1}`. The run state has no `ended_at`. The questions of P1 are 1, and no sleep was pending at any moment the test looks. `active()` holds `RID`. The second `adopt` is `Err(Held)`. *Checks:* WA2, WA7, LS4, RG3, RG5; 200 E4, L1, L5.

**15. A wrapper that is gone, and a step that is safe to restart.** *Start:* the gate, at once. Seeded: SAFE; run `running`; `a: open(P1)`; P1 is gone. *Action:* `adopt` at T0 + 100 s; `a` ends with code 0 at T0 + 105 s; `b` ends with code 0 at T0 + 106 s; `end()`. *Expect:* `Ok(Success)`. The writes and launches are exactly `a waiting_for_retry`, `a running`, `start a`, `a running`, `a success`, `b running`, `start b`, `b running`, `b success`, `run success`; no event is `run needs_attention`. The document of `a waiting_for_retry`: `retry_at` T0 + 100 s, the invocation `SEEDED`, and the one attempt `{"number":1,"started_at":T0,"ended_at":T0 + 100 s,"reason":"lost","detail":DETAIL_NO_RESULT,"process":P1}`. The first `a running` after it has no `retry_at` and a second attempt `{"number":2,"started_at":T0 + 100 s}`. The launch of `a` has `attempt` 2 and the files of `ATT(a, 2)`. The list of the gate is `again run`, `again a`; `ask a` is there twice and `drop a` twice, the first `drop a` between `a waiting_for_retry` and the second `ask a`. The questions of P1 are 1. *Checks:* LS1, LS2, LS3, GA2; 201 WT1, WT3, WT4.

**16. A result that arrives while the wrapper is asked about.** *Start:* Seeded: ONE; run `running`; `a: open(P1)`. The script of P1: at the first question the kit writes `RES(a, 1, 99, 0)` and answers gone. *Action:* `adopt` at T0 + 100 s; `end()`. *Expect:* `Ok(Success)`; the events are exactly `a success`, `run success`; `a` has `ended_at` T0 + 99 s and no reason. *Catches:* an engine that records a loss from the answer “gone” without reading the result once more. *Checks:* WA7, WA8.

**17. What a failed step leaves not run is marked again.** *For every row:* the start; `adopt` at T0 + 100 s; what the row says; `end()`. *Expect, for every row:* `Ok(Failed)`, and `run failed` is the last event.

| Start | Events, exactly |
| --- | --- |
| Seeded: CHAIN; run `running`; `a: failed(5)` | `b not_run`, `c not_run`, `run failed`. Both name `{kind: step_failed, step: a}` |
| Seeded: JOIN; run `running`; `a: failed(5)`; `b: failed(4)` | `c not_run`, `run failed`. `c` names `a`, the first in the order of the file |
| Seeded: CHAIN; run `running`; `a: failed(5)`; `b` with the status `not_run` and `{kind: step_failed, step: a}` | `c not_run`, `run failed` |
| Seeded: DIAMOND; run `running`; `a: failed(5)`; `c: open(P1)`; P1 is alive. Then the engine has looked; `RES(c, 1, 101, 0)`; one wait passes | `b not_run`, `d not_run`, `c success`, `run failed` |

*Checks:* TU3, TU10; 200 N1, N3, N4.

**18. A lost step that a daemon did not get to answer.** *First form:* the recording history. Seeded: PAIR; run `running`; `a: lost(5, P1)`; `b: success(6)`. *Action:* `adopt` at T0 + 100 s; `on_failure.0` ends with code 0 at T0 + 101 s; `notify_failed.0` ends with code 0 at T0 + 102 s; `end()`. *Expect:* `Ok(NeedsAttention)`. The events are exactly `run needs_attention`, the quartet of `on_failure.0`, `on_failure.0 success`, the quartet of `notify_failed.0`, `notify_failed.0 success`. The run state has no `ended_at`. The launch of `on_failure.0` has `env` equal to `HENV(on_failure.0, needs_attention, a)`. The history was asked once. No state of `always.0` exists. The questions of P1 are 0. *Second form:* Seeded: SAFE; run `running`; `a: lost(5, P1)`; P1 is gone. *Expect:* `Ok(NeedsAttention)`; the events are exactly `run needs_attention`; the state of `a` is the seeded one; nothing was launched. *Third form:* Seeded: PAR; run `running`; `a: lost(5)`; `b: open(P1)`; `c: success(4)`; P1 is alive. *Action:* `adopt` at T0 + 100 s; the engine has looked; `RES(b, 1, 101, 0)`; one wait passes; `end()`. *Expect:* `Ok(NeedsAttention)`; the events are exactly `run needs_attention`, `b success`. *Catches:* an engine that restarts a step that was recorded as lost; one that finishes such a run; one that writes `needs_attention` after the watch. *Checks:* TU2, TU4, TU9, CT5; 200 L1, L3; 202 CL2, CL4.

**19. A step that waits for its retry.** *For every row:* Seeded with the workflow of the row; run as the row says; `a` with the status `waiting_for_retry`, the `retry_at` of the row, the invocation `SEEDED` and the attempt `{"number":1,"started_at":T0,"ended_at":T0 + 5 s,"exit_code":1,"reason":"exit_code"}`.

| Workflow, run, `retry_at` | Action | Expect |
| --- | --- | --- |
| RETRY1, `running`, T0 + 35 s; the gate at once | `adopt` at T0 + 20 s; 32 turns; the clock is set to T0 + 35 s; `a` ends with code 0 at T0 + 40 s; `end()` | After the turns: the events are `ask run`, `grant`; `pending_sleeps()` is 1 and `next_deadline()` is T0 + 35 s. Then `ask a`, `grant`, `a running`, `start a`, `a running`, `a success`, `drop a`, `run success`, `drop run`; the attempt 2 has `started_at` T0 + 35 s; `Ok(Success)`. The list of the gate is `again run` |
| RETRY1, `running`, T0 + 35 s | `adopt` at T0 + 100 s; `a` ends with code 0 at T0 + 105 s; `end()` | No sleep is pending at any moment; the attempt 2 has `started_at` T0 + 100 s; `Ok(Success)` |
| RETRY1, `running`, no `retry_at` | the same | the same |
| RETRY_PAIR, `needs_attention`, T0 + 35 s; `b: lost(6)` | `adopt` at T0 + 100 s; `end()` | `Ok(NeedsAttention)`; the list of events is empty; `pending_sleeps()` is 0; the state of `a` is the seeded one |

*Checks:* TU6, TU9; 201 WT1, WT3, HL1, GT1, GT2.

**20. Two open attempts, the gate and the pool.** *First form:* the gate, at once. Seeded: POOL; run `running`; `a: open(P1)`; `b: open(P2)`; `c: success(3)`; `RES(a, 1, 5, 0)`; `RES(b, 1, 6, 0)`. *Action:* `adopt` at T0 + 100 s; `end()`. *Expect:* `Ok(Success)`. The writes are exactly `a success`, `b success`, `run success`, in that order. The list of the gate is exactly `again run`, `again a` with the pool `db`, `again b` with no pool. `drop a` follows `a success`, `drop b` follows `b success`, and `drop run` is the last event. *Second form:* the gate, by hand, with the same seed. *Action:* `adopt`; the test grants `run`; after `seen("ask b")` and 32 turns it grants `b`; after `seen("b success")` it grants `a`; `end()`. *Expect:* both `ask a` and `ask b` are there before any grant of a step, in that order; the writes are exactly `b success`, `a success`, `run success`. *Checks:* TU4, WA10, GA2; 200 O4.

**21. A step that is `reused`, and a state that the workflow does not know.** *Start:* CHAIN, created with one state more, `waiting`, for a step `zz`; run `running`; `a` with the status `reused` and `reused_from` `2026-12-24T03-00-00Z_0007`. *Action:* `adopt` at T0 + 100 s; `b` and `c` end with code 0 at T0 + 101 s and T0 + 102 s; `end()`. *Expect:* `Ok(Success)`. The events are exactly `b running`, `start b`, `b running`, `b success`, `c running`, `start c`, `c running`, `c success`, `run success`. No event names `a` or `zz`; their states are the seeded ones. *Checks:* TU8, AD8.

## Acceptance cases, `engine_adopt`: the time rule

**22. An attempt without a process is lost after its time, and not before.** *Start:* Seeded: ONE; run `running`; `a: open`. *Action:* `adopt` at T0 + 100 s; N − 1 waits pass; the engine has looked; one more wait passes; `end()`. *Expect:* after the N − 1 waits nothing was written, the state of `a` is the seeded one and the run is `running`. After the last wait the events are exactly `a lost`, `run needs_attention`; the attempt has `ended_at` T0 + 226 s, the reason `lost`, the `detail` `DETAIL_NO_RESULT` and no `process`. `Ok(NeedsAttention)`. `is_alive` was never asked. *Second form:* `adopt` at T0 + 100 s; 10 waits pass; the engine has looked; the test writes `RES(a, 1, 119, 0)`; one wait passes; `end()`. *Expect:* `Ok(Success)`; the events are exactly `a success`, `run success`; `a` has `ended_at` T0 + 119 s, and `run success` has `ended_at` T0 + 122 s: the result was found at look 11. *Third form, changed in iteration 2 (design review 1, F1):* Seeded: SAFE; run `running`; `a: open`. *Action:* `adopt` at T0 + 100 s; N − 1 waits pass; the engine has looked; one more wait passes; `end()`. *Expect:* nothing is written before the last wait. Then the events are exactly `a lost`, `run needs_attention`, and `end()` is `Ok(NeedsAttention)`. The state of `a` is `lost` with no `retry_at` and one attempt, with `ended_at` T0 + 226 s and the reason `lost`; `b` is `waiting`; nothing was launched; no event is `a waiting_for_retry`. *Catches:* an engine that takes such an attempt for lost at once, which is what RC1 forbids; one that never gives it up; one that starts a step again on nothing but the time that has passed, while its first command may still run. *Checks:* WA4, WA6, WA7, LS1, LS2, LS4; 200 RC1.

**23. The times of the rule.** *For every row:* the start of the row, with the open attempt without a process that the row names as `K`; `adopt` at T0 + 100 s; n − 1 waits pass; the engine has looked; one more wait passes. *Expect, for every row:* after the n − 1 waits no state of `K` was written; after the last, `K lost` is written, with `ended_at` T0 + 100 s + 2 n s.

| Start | `K` | n |
| --- | --- | --- |
| Seeded: ONE; run `running`; `a: open` | `a` | 63 |
| Seeded: TIMES; run `running`; `a: open` | `a` | 10 |
| Seeded: SET1; run `running`; `a: success(5)`; `on_success.0: open` | `on_success.0` | 78 |
| Seeded: HOOKS; run `running`; `a: success(5)`; `on_success.0: open` | `on_success.0` | 63 |
| The space file SPACE_N. Seeded: ONE; run `running`; `a: failed(5)`; `notify_failed.0: open` | `notify_failed.0` | 48 |

In the last three rows the close then goes on: the test ends an entry that starts with code 0, no event is `run needs_attention`, and the last event is the finished state of the run. The test takes every n from `pero_engine::waits_until_lost` and compares it with the number of the table. In the first row the run needs attention after the loss, and in the second as well. *Checks:* WA4, WA6 (`hook_timeout` for every entry), CT8, D14; `waits_until_lost`.

**24. A clock that jumps does not shorten the time.** *Start:* Seeded: ONE; run `running`; `a: open`. *Action:* `adopt` at T0 + 100 s; the test awaits `wait_for_pending(1)` and calls `advance` with 3600 s, which is the first wait; then N − 2 waits pass; the engine has looked; then one more wait passes; `end()`. *Expect:* after the jump and the N − 2 waits nothing was written, and the run is `running`. After the last wait the events are exactly `a lost`, `run needs_attention`, and the attempt has `ended_at` T0 + 3824 s: the jump completed one wait and no more, so look N came after N waits. *Catches:* an engine that measures the time rule with one sleep for the sum or by two readings of the clock: for it the jump alone ends the wait. *Checks:* WA4, DC2, D6.

**25. A process that cannot be asked.** *For every row:* Seeded: ONE; run `running`; `a: open(P1)`; `adopt` at T0 + 100 s; the action of the row.

| The script of P1, and the action | Expect |
| --- | --- |
| Unknown. N − 1 waits pass; the engine has looked; one more | Nothing is written before the last wait; then `a lost`, `run needs_attention`, with `ended_at` T0 + 226 s. The questions of P1 are N + 1: one at each of the looks 0 to N |
| Unknown. 5 waits pass; the engine has looked; P1 is gone; one wait passes | Nothing is written before the last wait; then `a lost` with `ended_at` T0 + 112 s: look 5, at T0 + 110 s, still got “unknown”, and look 6 got “gone” |
| Unknown. The engine has looked; P1 is alive; 70 waits pass; the engine has looked; P1 is unknown; one wait passes | Nothing is written during the 70 waits. Then `a lost`, with `ended_at` T0 + 242 s: the count began at look 0, was not set back by the looks 1 to 70, which found the process alive, and stood at 71 at look 71 |
| Alive. 70 waits pass; the engine has looked; P1 is unknown; N waits pass; the engine has looked; one more | Nothing is written before the last wait; then `a lost`, with `ended_at` T0 + 368 s: the looks 0 to 70 found the process alive, the first look that could not ask was look 71, and N waits were counted from it, so look 71 + N ended the watch |

*One more form, added in iteration 2 (design review 1, F1):* the third row with SAFE in the place of ONE. *Expect:* the same: nothing is written during the 70 waits; then the events are exactly `a lost`, `run needs_attention`, with `ended_at` T0 + 242 s; `end()` is `Ok(NeedsAttention)`; nothing was launched, `b` is `waiting`, and no event is `a waiting_for_retry`. *Catches:* an engine that starts a safe step again two seconds after its wrapper was seen alive, because the time of the rule has passed.

*Checks:* WA2, WA4, WA12 (that the watch goes on after the answer), LS1, LS4.

## Acceptance cases, `engine_adopt`: closes that are taken up

**26. An entry that did not start.** *Start:* Seeded: HOOKS; run `running`; `a: success(5)`; `on_success.0: waiting`. *Action:* `adopt` at T0 + 100 s; `on_success.0` ends with code 0 at T0 + 101 s; `always.0` ends with code 0 at T0 + 102 s; `end()`. *Expect:* `Ok(Success)`. The events are exactly `on_success.0 running`, `start on_success.0`, `on_success.0 running`, `on_success.0 success`, the quartet of `always.0`, `always.0 success`, `run success`. No event is `on_success.0 waiting`. The launch of `on_success.0` has `attempt` 1 and `env` equal to `HENV(on_success.0, success, "")`; its state has one attempt, with the number 1 and `started_at` T0 + 100 s. *Catches:* an engine that passes such an entry over as started; one that writes a second first state. *Checks:* CT1, CT2; 202 CE3, CE4, design review 1 F4.

**27. A finish close that had not begun.** *Start:* Seeded: HOOKS; run `running`; `a: success(5)`. *Action:* as in case 26. *Expect:* `Ok(Success)`; the events are exactly the quartet of `on_success.0`, `on_success.0 success`, the quartet of `always.0`, `always.0 success`, `run success`; `run success` has `ended_at` T0 + 102 s; the store has no state of `on_failure.0`. *Checks:* TU10, CT2; 200 F1; 202 CL1, CL3.

**28. A finish close between two entries.** *Start:* Seeded: CHAINH of 202, with the steps `a` and `b`, `on_failure` and `always`; run `running`; `a: failed(5)`; `b` with the status `not_run` and `{kind: step_failed, step: a}`; `on_failure.0: success(6)`. *Action:* `adopt` at T0 + 100 s; `always.0` ends with code 0 at T0 + 101 s; `end()`. *Expect:* `Ok(Failed)`; the events are exactly the quartet of `always.0`, `always.0 success`, `run failed`; the launcher was called once; the launch has `env` equal to `HENV(always.0, failed, a)`; the state of `on_failure.0` is the seeded one. *Catches:* an engine that runs a hook a second time after a restart. *Checks:* CT1, CT2.

**29. An open attempt of an entry.** *First form, the gate at once:* Seeded: CHAINH; run `running`; `a: failed(5)`; `b` `not_run` as in case 28; `on_failure.0: success(6)`; `always.0: open(P1)`; `RES(always.0, 1, 7, 0)`. *Action:* `adopt` at T0 + 100 s; `end()`. *Expect:* `Ok(Failed)`; the events are exactly `ask run`, `grant`, `ask always.0`, `grant`, `always.0 success`, `drop always.0`, `run failed`, `drop run`; the list of the gate is `again run`, `again always.0` with no pool; `always.0` has `ended_at` T0 + 7 s. *Second form:* Seeded: HOOKS; run `running`; `a: success(5)`; `on_success.0: open(P1)`; P1 is gone. *Action:* `adopt` at T0 + 100 s; `always.0` ends with code 0 at T0 + 101 s; `end()`. *Expect:* `Ok(Success)`; the events are exactly `on_success.0 lost`, the quartet of `always.0`, `always.0 success`, `run success`. The state of `on_success.0` is `lost` with no `retry_at`; no event is `run needs_attention`. *Checks:* TU4, WA7, CT8, LS8; 202 CE6, CE7, CE8.

**30. A finish close decides its notification from the history.** *For every row:* the recording history; the earlier run of the row; Seeded: NOTE; run `running`; the state of `a` of the row; `adopt` at T0 + 100 s; an entry that starts ends with code 0 at T0 + 101 s; `end()`.

| `a` | Earlier run | Expect |
| --- | --- | --- |
| `failed(5)` | `P(3600, success)` | `Ok(Failed)`; the events are exactly the quartet of `notify_failed.0`, `notify_failed.0 success`, `run failed` |
| `failed(5)` | `P(3600, failed)` | `Ok(Failed)`; the events are exactly `run failed` |
| `success(5)` | `P(3600, failed)` | `Ok(Success)`; the events are exactly the quartet of `notify_recovered.0`, `notify_recovered.0 success`, `run success` |

In every row the history was asked exactly once, with `after` equal to the address of the run. *Checks:* CT4, DC5; 202 NF4, HS1.

**31. A list that has fired is not decided again.** *For every row:* the recording history; the earlier run `P(3600, failed)`, for which a look-back would fire nothing; the seed of the row; `adopt` at T0 + 100 s; an entry that starts ends with code 0 at T0 + 101 s; `end()`. *Expect, for every row:* the history was never asked.

| Seeded | Expect |
| --- | --- |
| NOTE; run `running`; `a: failed(5)`; `notify_failed.0: waiting` | `Ok(Failed)`; the events are exactly `notify_failed.0 running`, `start notify_failed.0`, `notify_failed.0 running`, `notify_failed.0 success`, `run failed`. No event is `notify_failed.0 waiting`; the attempt has the number 1; the launch has `env` equal to `HENV(notify_failed.0, failed, a)` |
| NOTE2; run `running`; `a: failed(5)`; `notify_failed.0: success(6)` | `Ok(Failed)`; the events are exactly the quartet of `notify_failed.1`, `notify_failed.1 success`, `run failed`; the launch has the `command` `echo nf1` |
| PAIR; run `needs_attention`; `a: lost(5)`; `b: success(6)`; `on_failure.0: success(7)`; `notify_failed.0: waiting` | `Ok(NeedsAttention)`; the events are exactly `notify_failed.0 running`, `start notify_failed.0`, `notify_failed.0 running`, `notify_failed.0 success`; the launch has `env` equal to `HENV(notify_failed.0, needs_attention, a)` |

*Catches:* an engine that decides again and drops a notification that a daemon had begun; one that reads the history for a list that fired. *Checks:* CT1, CT3, DC5; 202 design review 1 F4, F6.

**32. A run that is found at rest in needs attention.** *First form:* the gate, at once; the recording history; the earlier run `P(3600, success)`, for which a look-back would fire. Seeded: PAIR; run `needs_attention`; `a: lost(5, P1)`; `b: success(6)`; `on_failure.0: success(7)`; P1 is gone. *Action:* `adopt` at T0 + 100 s; `end()`; 32 turns; `adopt` again. *Expect:* `Ok(NeedsAttention)`. The events are exactly `ask run`, `grant`; the list of the gate is `again run`. Nothing was written and nothing launched; `data_tree()` is what it was before the adoption; the history was never asked; the questions of P1 are 0; `pending_sleeps()` is 0. No event is `drop run`. The second `adopt` is `Err(Held)`. `active()` holds `RID`. *Second form:* the gate `Unlimited`. Seeded: NOTE; run `needs_attention`; `a: lost(5)`; the same earlier run. *Expect:* `Ok(NeedsAttention)`; the list of events is empty; the history was never asked. *Catches:* an engine that reads the history at every restart for every run that rests; one that runs `on_failure` again at every restart. *Checks:* CT5, TU9, TU10, RG3, RG4, RG5, DC4, DC5; 202 design review 1 F6.

**33. An attention close that had not run its hook.** *For every row:* the recording history; the earlier run of the row; the seed of the row; `adopt` at T0 + 100 s; an entry that starts ends with code 0, at T0 + 101 s and T0 + 102 s; `end()`. *Expect, for every row:* `Ok(NeedsAttention)`; no event is `run needs_attention`; no state of `always.0` exists; the history was asked exactly once, after `on_failure.0 success`.

| Earlier run | Seeded | Events, exactly |
| --- | --- | --- |
| `P(3600, success)` | PAIR; run `needs_attention`; `a: lost(5)`; `b: success(6)` | the quartet of `on_failure.0`, `on_failure.0 success`, the quartet of `notify_failed.0`, `notify_failed.0 success` |
| `P(3600, failed)` | the same | the quartet of `on_failure.0`, `on_failure.0 success` |
| `P(3600, success)` | the same, and `on_failure.0: waiting` | `on_failure.0 running`, `start on_failure.0`, `on_failure.0 running`, `on_failure.0 success`, the quartet of `notify_failed.0`, `notify_failed.0 success` |

*Checks:* CT1, CT2, CT5; 202 CL4, NF4, NF5.

**34. An attention close after an attempt that this daemon saw end.** *First form:* the recording history; the earlier run `P(3600, success)`. Seeded: NOTE_PAR; run `needs_attention`; `a: lost(5)`; `b: open(P1)`; P1 is alive. *Action:* `adopt` at T0 + 100 s; the test awaits `wait_for_pending(1)` and gives the runtime 32 turns; `RES(b, 1, 101, 0)`; one wait passes; `notify_failed.0` ends with code 0 at T0 + 103 s; `end()`. *Expect:* before the result is written, the list of events is empty and the history was not asked. Then the events are exactly `b success`, the quartet of `notify_failed.0`, `notify_failed.0 success`; `Ok(NeedsAttention)`; the history was asked once. *Second form:* the same with `P(3600, failed)`. *Expect:* the events are exactly `b success`; the history was asked once. *Checks:* CT5, TU4, TU9; 200 L3; 202 CL2.

**35. A lost entry is settled before the run is finished.** *For every row:* Seeded: HOOKS; run `running`; `a: success(5)`; the state of `on_success.0` of the row; `RES(on_success.0, 1, 6, 0)` on disk, a result that came late; `adopt` at T0 + 100 s; the action of the row; when `always.0` starts it ends with code 0 one second later; `end()`. *Expect, for every row:* `Ok(Success)`; no event names `on_success.0`, and its state is the seeded one, `lost` and without a `log_stop`; the events are exactly the quartet of `always.0`, `always.0 success`, `run success`.

| `on_success.0` | Action | Expect |
| --- | --- | --- |
| `lost(6, P1)`; P1 is alive | 3 waits pass; the engine has looked; P1 is gone; one wait passes | Nothing is written before the last wait. The questions of P1 are 5: the looks 0 to 3 got “alive”, and look 4 got “gone” |
| `lost(6, P1)`; P1 is gone | none | No sleep is pending at any moment. The questions of P1 are 1 |
| `lost(6)` | N − 1 waits pass; the engine has looked; one more | Nothing is written before the last wait. `is_alive` was never asked |
| `lost(6, P1)`; P1 is unknown | N − 1 waits pass; the engine has looked; one more | Nothing is written before the last wait. The questions of P1 are N + 1 |

*One more form, a run that needs attention:* Seeded: PAIR; run `needs_attention`; `a: lost(5)`; `b: success(6)`; `on_failure.0: lost(7, P1)`; P1 is alive. *Action:* `adopt`; `end()`. *Expect:* `Ok(NeedsAttention)`; the list of events is empty; the questions of P1 are 0; `pending_sleeps()` is 0. *Catches:* an engine that writes the finished state while the wrapper of a hook may still write; one that reads a late result into an attempt that was recorded as lost. *Checks:* CT6, TU5; 200 T3, E1; 202 section 6, “After CU1”.

**36. A default command that today's list does not have.** *For every row:* no space file, so the space has no default command today; Seeded: ONE; run `running`; `a: failed(5)`; the state of `notify_failed.0` of the row; `adopt` at T0 + 100 s; the action; `end()`. *Expect, for every row:* `Ok(Failed)`; nothing was launched.

| `notify_failed.0` | Action | Events, exactly |
| --- | --- | --- |
| `open` | none | `notify_failed.0 lost`, `run failed`; the attempt has `ended_at` T0 + 100 s; no sleep is pending at any moment |
| `open(P1)`; P1 is alive | 3 waits pass; the engine has looked; P1 is gone; one wait passes | Nothing before the last wait; then `notify_failed.0 lost`, `run failed`; the attempt has `ended_at` T0 + 108 s, and the questions of P1 are 5 |
| `success(6)` | none | `run failed`; the state of the entry is the seeded one |

*Checks:* WA5, WA6, CT7, CT8, D14, K5; 202 design review 1 F5.

## Acceptance cases, `engine_adopt`: a lost step in a run that this daemon started

In these cases the workflow is accepted, the run is started with `start_run`, and the launcher of the kit gives every attempt the process Q.

**37. A lost step that is safe to restart is started again.** *Start:* SAFE accepted. *Action:* `start_run`; the wait of `a` ends with no result at T0 + 5 s; `a` ends with code 0 at T0 + 9 s; `b` ends with code 0 at T0 + 10 s; `end()`. *Expect:* `Ok(Success)`. The events are exactly `create`, `run running`, `a running`, `start a`, `a running`, `a waiting_for_retry`, `a running`, `start a`, `a running`, `a success`, `b running`, `start b`, `b running`, `b success`, `run success`. The document of `a waiting_for_retry`: `retry_at` T0 + 5 s and the one attempt `{"number":1,"started_at":T0,"ended_at":T0 + 5 s,"reason":"lost","detail":DETAIL_NO_RESULT,"process":Q}`. The launcher was called twice for `a`, with `attempt` 1 and 2 and the files of `ATT(a, 1)` and `ATT(a, 2)`; the second attempt has `started_at` T0 + 5 s. The state of `a` at the end has two attempts and no `retry_at`. `is_alive` was never asked. *Catches:* an engine that bounds the restart by `retries.attempts`, which is 1 here. *Checks:* LS1, LS2, LS3, LS6; concept, “If true, the daemon retries on its own”.

**38. A second loss in a row needs attention.** *Start:* SAFE accepted. *Action:* `start_run`; the wait of `a` ends with no result at T0 + 5 s; the wait of its second attempt ends with no result at T0 + 9 s; `end()`. *Expect:* `Ok(NeedsAttention)`. After the second launch of `a` the events are exactly `a running`, `a lost`, `run needs_attention`. The state of `a`: `lost`, no `retry_at`, two attempts with the reason `lost`, ended at T0 + 5 s and T0 + 9 s. `b` is `waiting`. The launcher was called twice. *Second form:* the second wait ends with an error and no result. *Expect:* the same, and `is_alive` was never asked. *Checks:* LS2, LS4, K2; `restart_after_loss`.

**39. A lost attempt counts for the retries after it.** *For every row:* the workflow accepted; `start_run`; the wait of `a` ends with no result at T0 + 5 s; the second attempt of `a` ends with code 1 at T0 + 9 s.

| Workflow | Expect |
| --- | --- |
| SAFE2 | `a failed` is written, with two attempts and no `retry_at`; `end()` is `Ok(Failed)`; the launcher was called twice |
| SAFE3 | `a waiting_for_retry` is written, with `retry_at` equal to T0 + 9 s + `retry_delay` of the settings of the step for the second attempt. The clock is set to that moment; the third attempt of `a` ends with code 0 two seconds later; `end()` is `Ok(Success)`; the launcher was called three times |

*Checks:* LS6; 201 RT3, RT4, DL3.

**40. A wait that failed: the liveness decides.** *For every row:* SAFE accepted; the script of the row; `start_run`; the wait of `a` ends with an error and no result at T0 + 5 s.

| The process of the attempt | Expect |
| --- | --- |
| Q; Q is gone | `a waiting_for_retry` is written and `a` is launched a second time; no event is `run needs_attention`. The questions of Q are 1 |
| Q; Q is alive | `a lost`, `run needs_attention`; `end()` is `Ok(NeedsAttention)`; the launcher was called once. The questions of Q are 1 |
| Q; Q is unknown | the same |
| none: the launcher gives no process | the same, and `is_alive` was never asked |

In the first row the test then ends the second attempt of `a` and `b` with code 0, and `end()` is `Ok(Success)`. *Catches:* an engine that starts a command again while its first wrapper may still run. *Checks:* LS1, LS2, K1; 200 E1, design review 1 finding 10.

**41. A step that is not safe to restart is never asked about.** *Start:* CHAIN accepted; Q is gone. *First form:* the wait of `a` ends with an error and no result at T0 + 5 s. *Second form:* it ends with no result and no error. *Expect, both:* the events after the launch of `a` are exactly `a running`, `a lost`, `run needs_attention`; `Ok(NeedsAttention)`; `b` and `c` are `waiting`; `is_alive` was never asked. *Checks:* LS1, LS4; 200 L1, L2.

**42. A safe step that is lost in a run that needs attention.** *Start:* PAIR_SAFE accepted. *Action:* `start_run`; both steps are launched; the wait of `a` ends with no result at T0 + 5 s; the wait of `b` ends with no result at T0 + 6 s; `end()`. *Expect:* `Ok(NeedsAttention)`. After the two launches the writes are exactly `a lost`, `run needs_attention`, `b waiting_for_retry`. The state of `b` has `retry_at` T0 + 6 s and one attempt with the reason `lost`. The launcher was called twice in all; `pending_sleeps()` is 0. *Checks:* LS3, LS5; 201 HL2.

**43. A run at rest keeps its run permit.** *Start:* the gate, at once; ONE accepted. *Action:* `start_run`; the wait of `a` ends with no result at T0 + 5 s; `end()`; 32 turns; `adopt` of the run; then the engine and every copy of it are dropped. *Expect:* `Ok(NeedsAttention)`. After the turns the events hold `drop a` and no `drop run`. `adopt` answers `Err(Held)`. After the engine is dropped, `drop run` is the last event and is there once. *Checks:* RG3, RG4, RG5; the open question 200 A18, answer (a).

## Acceptance cases, `engine_adopt`: the functions

**44. `restart_after_loss`.** `L` is an attempt that ended with the reason `lost`, `F` one with the reason `exit_code`.

| `earlier` | `safe_to_restart` | `certain` | Answer |
| --- | --- | --- | --- |
| empty | true | true | true |
| empty | false | true | false |
| empty | true | false | false |
| empty | false | false | false |
| `[F]` | true | true | true |
| `[L]` | true | true | false |
| `[L, F]` | true | true | true |
| `[F, L]` | true | true | false |
| `[L]` | false | true | false |

*Checks:* LS2, 4.5.

**45. `lost_after`, `waits_until_lost` and the constants.** `WATCH_POLL` is 2 s, and `LOST_ROOM` is 5 s.

| `timeout`, `grace` | `lost_after` | `waits_until_lost` |
| --- | --- | --- |
| 60 s, 60 s | 126 s | 63 |
| 0 s, 0 s | 6 s | 3 |
| 1 s, 0 s | 7 s | 4 |
| 10 s, 4 s | 20 s | 10 |
| `u64::MAX` s, 60 s | `u64::MAX` s | 9223372036854775808 |
| `u64::MAX` − 3 s, 0 s | `u64::MAX` s | 9223372036854775808 |

*Checks:* 4.5, WA4, D6.

## Acceptance cases, `engine_adopt`: added in iteration 2

These cases belong to the target `engine_adopt` and use its fixture. They have the numbers 69 to 75 so that the cases 1 to 68 keep theirs. The cases 69 to 72 and 75 seed a run and adopt it. The cases 73 and 74 are of the kind of the cases 37 to 43: the workflow is accepted, the run is started with `start_run`, and the launcher of the kit gives every attempt the process Q.

**69. A read of a result that the storage refuses.** *First form. Start:* Seeded: SAFE; run `running`; `a: open(P1)`; P1 is alive; at `ATT(a, 1).result_file` there is an empty directory, a result that the storage refuses to read. *Action:* `adopt` at T0 + 100 s; 5 waits pass; the engine has looked; the test removes the directory and writes `RES(a, 1, 109, 0)`; one wait passes; `b` ends with code 0 at T0 + 113 s; `end()`. *Expect:* after the 5 waits nothing was written, the state of `a` is the seeded one, the run is `running`, and the questions of P1 are 6, one at each of the looks 0 to 5. Then `end()` is `Ok(Success)`, and the events are exactly `a success`, `b running`, `start b`, `b running`, `b success`, `run success`. `a` has one attempt, with `ended_at` T0 + 109 s, `exit_code` 0 and no reason. The launcher was called once, for `b`. No event is `a lost`, `a waiting_for_retry` or `run needs_attention`. *Second form. Start:* Seeded: ONE; run `running`; `a: open`, which has no process; the same directory. *Action:* `adopt` at T0 + 100 s; N − 1 waits pass; the engine has looked; one more wait passes; `end()`. *Expect:* nothing is written before the last wait. Then the events are exactly `a lost`, `run needs_attention`; the attempt has `ended_at` T0 + 226 s, the reason `lost` and a `detail` that starts with `DETAIL_BAD_RESULT`: the read after the watch is refused as well, and there 200 E4 holds. `is_alive` was never asked. *Third form. Start:* Seeded: ONE; run `running`; `a: open(P1)`; P1 is gone; the same directory. *Action:* `adopt` at T0 + 100 s; `end()`. *Expect:* the events are exactly `a lost`, `run needs_attention`; the attempt has `ended_at` T0 + 100 s and a `detail` that starts with `DETAIL_BAD_RESULT`; the questions of P1 are 1; no sleep was pending at any moment the test looks. *Catches:* an engine that takes a refused read for a result: in the first form it ends the watch at look 0, records `a` as lost and starts the command of a safe step a second time beside a wrapper that lives; in the second it writes `a lost` at T0 + 100 s; in the third it never asks about the process. *Checks:* WA1, WA2, WA4, WA7, LS1, A20; design review 1, F2.

**70. A second loss in a row, found after a restart.** *Start:* Seeded: SAFE; run `running`; `a` with the status `running`, the invocation `SEEDED` and the two attempts `{"number":1,"started_at":T0,"ended_at":T0 + 5 s,"reason":"lost","detail":DETAIL_NO_RESULT}` and `{"number":2,"started_at":T0 + 5 s,"process":P1}`; P1 is gone. *Action:* `adopt` at T0 + 100 s; `end()`. *Expect:* `Ok(NeedsAttention)`. The events are exactly `a lost`, `run needs_attention`. The state of `a`: `lost`, no `retry_at`, the first attempt as it was seeded, and the second `{"number":2,"started_at":T0 + 5 s,"ended_at":T0 + 100 s,"reason":"lost","detail":DETAIL_NO_RESULT,"process":P1}`. Nothing was launched; `b` is `waiting`; the questions of P1 are 1. *Catches:* an engine that keeps “this step was restarted once” in memory and not in the attempts of the state: it passes case 38 and starts the step a third time here. *Checks:* LS2, LS4, K2, TU4.

**71. A step that waits for its restart after a loss.** *Start:* Seeded: SAFE; run `running`; `a` with the status `waiting_for_retry`, `retry_at` T0 + 5 s, the invocation `SEEDED` and the one attempt `{"number":1,"started_at":T0,"ended_at":T0 + 5 s,"reason":"lost","detail":DETAIL_NO_RESULT}`: what LS3 writes, found by the next daemon. *First form. Action:* `adopt` at T0 + 100 s; `a` ends with code 0 at T0 + 105 s; `b` ends with code 0 at T0 + 106 s; `end()`. *Expect:* `Ok(Success)`. The events are exactly `a running`, `start a`, `a running`, `a success`, `b running`, `start b`, `b running`, `b success`, `run success`. The first `a running` has no `retry_at`, the seeded attempt unchanged and a second attempt `{"number":2,"started_at":T0 + 100 s}`. The launch of `a` has `attempt` 2 and the files of `ATT(a, 2)`. No sleep is pending at any moment the test looks. *Second form. Action:* `adopt` at T0 + 100 s; the wait of the second attempt of `a` ends with no result at T0 + 105 s; `end()`. *Expect:* `Ok(NeedsAttention)`. After `start a` the events are exactly `a running`, `a lost`, `run needs_attention`. The state of `a` is `lost` with two attempts that have the reason `lost`; the launcher was called once; `is_alive` was never asked. *Checks:* TU6, LS2, LS3, LS4; 201 WT1, WT3, WT4.

**72. A result that does not read, for a step that is safe to restart.** *Start:* Seeded: SAFE; run `running`; `a: open(P1)`; the result file of attempt 1 of `a` holds the one byte `{`. *Action:* `adopt` at T0 + 100 s; `a` ends with code 0 at T0 + 105 s; `b` ends with code 0 at T0 + 106 s; `end()`. *Expect:* `Ok(Success)`. The events are exactly `a waiting_for_retry`, `a running`, `start a`, `a running`, `a success`, `b running`, `start b`, `b running`, `b success`, `run success`. The document of `a waiting_for_retry` has `retry_at` T0 + 100 s and the one attempt with `ended_at` T0 + 100 s, the reason `lost`, a `detail` that starts with `DETAIL_BAD_RESULT`, and the process P1. The launch of `a` has `attempt` 2. The questions of P1 are 0: a result that is there ends the watch, and the wrapper wrote it as its last act. *Checks:* WA1, WA7, LS1, LS2, LS3.

**73. A safe step that is lost in a run that broke.** *Start:* PAIR_SAFE accepted; the store is told to fail the write `a lost`. *Action:* `start_run`; both steps are launched; the wait of `a` ends with no result at T0 + 5 s; the wait of `b` ends with no result at T0 + 6 s; `end()`. *Expect:* `end()` is an `Err`. After the two launches the writes are exactly `a lost` (failed), `b waiting_for_retry`: no run state is written after `run running`. The document of `b waiting_for_retry` has `retry_at` T0 + 6 s and one attempt with the reason `lost`. The launcher was called twice in all; `pending_sleeps()` is 0. *Catches:* an engine that decides the restart from the state of the run and not from the step alone. *Checks:* LS5; 200 Z1; 201 HL2.

**74. A result that arrives after a wait that failed.** *Start:* SAFE accepted. The script of Q: at the first question the kit writes the result of the attempt 1 of `a`, `exited` with the code 0, started at T0 and ended at T0 + 4 s, to the result file of its launch, with one rename, and answers gone. *Action:* `start_run`; the wait of `a` ends with an error and no result at T0 + 5 s; `b` ends with code 0 at T0 + 6 s; `end()`. *Expect:* `Ok(Success)`. After `start a` the events are exactly `a running`, `a success`, `b running`, `start b`, `b running`, `b success`, `run success`. `a` has one attempt, with `ended_at` T0 + 4 s, `exit_code` 0 and no reason. The launcher was called once for `a`. The questions of Q are 1. No event is `a waiting_for_retry` or `a lost`. *Catches:* an engine that records the loss from the answer “gone” without reading the result once more: it runs a command a second time that has ended. *Checks:* LS1, WA8; design review 1, F5.

**75. An adopted run takes its secrets from the daemon that adopts.** *Start:* Seeded: SECRET, the frozen workflow of `engine_core`, whose step `a` names the secrets `TOKEN` and `API_KEY` and whose step `b` names none; run `running`. Before the engine is built, the provider of the fixture is given `TOKEN` = `tok-203-not-real` and `API_KEY` = `key-203-not-real`. *Action:* `adopt` at T0 + 100 s; both steps are launched; `a` and `b` end with code 0 at T0 + 101 s and T0 + 102 s; `end()`. *Expect:* `Ok(Success)`. The launch of `a` has an `env` that holds `TOKEN` = `tok-203-not-real` and `API_KEY` = `key-203-not-real`, and a `mask` that holds those two values and nothing else. The launch of `b` holds neither name, and its `mask` is empty. The provider was asked once. No file under the data root holds either value (`data_tree()`). *Checks:* AD12; 200 S1, S2, S3, S5.

## Acceptance cases, `engine_adopt_real`

The fixture is that of `engine_core_real` (`tests/acceptance/tests/engine_core_real/support.rs`, taken in unchanged): a sandbox, a `FileStore` over its data root, the engine with `pero_wrapper::Launcher` from `pero_acceptance::launcher`, a `ManualClock` for the engine and the clock file of the sandbox for the wrappers. A wrapper that a test starts itself is started through that launcher and collected through `pero_acceptance::wait_wrapper` (TA11). The seeding is TA3, with a `FileStore` of its own over the data root of the sandbox. No case sends a signal, and no case relies on a timeout (TA12).

**46. A result that was written while no daemon watched.** *Start:* ONE accepted. The test creates the run through the seeding store and the output folder of `a`, and starts a wrapper for the attempt 1 of `a`: the command `echo a`, the working directory the apps root, the environment `ENV(a)`, the timeout 60 s, the grace 60 s, and the result file and log file of `ATT(a, 1)`. The seeding store writes `a` as `running` with the open attempt 1, `started_at` T0 and the process of that wrapper, and the run as `running`. The test collects the wrapper with `wait_wrapper`. *Action:* `adopt`; `end()`. *Expect:* `Ok(Adoption::Driven)`, then `Ok(Success)`. The state of `a` is `success` with one attempt: `exit_code` 0, the process of the wrapper, `ended_at` and `log_stop` equal to those of the result that the store reads. No sleep of the engine's clock was pending when `end()` answered. No run is active. *Checks:* TU4, WA1, WA7; 200 T3; the row “After 6” of 200 section 6.

**47. A wrapper that still runs when the run is adopted.** *Start:* a workflow with one step `a` whose command waits for a file in its output folder and gives up by itself: `i=0; while [ ! -e "$PERO_OUTPUT_DIR/go" ] && [ "$i" -lt 600 ]; do i=$((i+1)); sleep 0.1; done; echo done`. The test seeds and starts the wrapper as in case 46, with that command, and does not collect it. *Action:* `adopt`; the test awaits `wait_for_pending(1)` on the clock of the engine; it reads the state of `a`; it creates the file `go`; it collects the wrapper with `wait_wrapper`; it calls `advance(WATCH_POLL)`; `end()`. *Expect:* at the read, `a` is `running` with its open attempt: the real liveness check answered that the wrapper lives, for a process reference with a real start time. `end()` is `Ok(Success)`; `a` is `success` with `exit_code` 0 and one attempt. *Catches:* a liveness check that takes a live wrapper for gone, on either system. *Checks:* WA2, WA3, D5; `CLAUDE.md`, “The liveness check compares the PID and the process start time”.

**48. A wrapper that is gone, and a restart with a real wrapper.** *Start:* a workflow with the one step `{id: a, run: 'echo again > "$PERO_OUTPUT_DIR/out"', safe_to_restart: true}`, accepted. The test starts a wrapper with the command `true` whose result file and log file lie in a scratch folder of the sandbox, outside the run, and collects it with `wait_wrapper`: its process reference now names a process that has ended. The run is seeded with `a` as `running`, the open attempt 1 with that process reference, and no result in `ATT(a, 1)`; run `running`. *Action:* `adopt`; `end()`. *Expect:* `Ok(Success)`. The state of `a` has two attempts: the first with the reason `lost` and the `detail` `DETAIL_NO_RESULT`, the second with `exit_code` 0 and a process of its own. The file `out` in the output folder of `a` holds `again` and a line feed. No run is active. *Checks:* WA2, LS1, LS2, LS3, D5.

## Unit cases

The developer writes them in `crates/pero-engine/src/`. None of them waits for an event of a run task (spec, 10.4): each calls a function and compares its answer. Where the code has no such function, the case is covered by the acceptance case named.

**49. `lost_after` and `waits_until_lost` at their edges.** Every sum that passes `u64::MAX` gives `u64::MAX` seconds; the division rounds up for an odd sum; no input panics. *Checks:* 4.5. (Acceptance: 45.)

**50. `restart_after_loss` for every input.** Every combination of the two flags with `earlier` of the lengths 0, 1, 2 and 3 over the reasons `lost`, `exit_code`, `timeout` and none: the answer is true exactly when both flags are true and the last element does not have the reason `lost`. *Checks:* LS2. (Acceptance: 44.)

**51. The check of the step states.** The part of `adopt` that finds the first state that cannot be taken up, over a workflow and a list of states: the three refusals of AD8, their order over steps and entries, and a state of a step that the workflow does not have. *Checks:* AD8. (Acceptance: 6, 21.)

**52. What a take-up marks as not run.** The part that finds the steps of TU3 over a workflow and a list of states: a chain, two failed steps that one step needs, a step that is already `not_run`, a step with an attempt. *Checks:* TU3. (Acceptance: 17.)

**53. Whether an entry is due, and whether a list has fired.** The parts of CT1 and CT3 over a list of states: no state, a state without an attempt, a state with an open attempt, a state with an ended attempt; a list with no state, with one state, with a state of another list only. *Checks:* CT1, CT3. (Acceptance: 26, 28, 31.)

**53a, added in iteration 2. What a look found.** The part that sorts the answer of `step_result` at a look: `Ok(Some(_))`, `ReadStateError::Document` and `ReadStateError::Misplaced` find a result; `Ok(None)`, `ReadStateError::Storage` and the two variants for the workflow copy do not. *Checks:* WA1. (Acceptance: 12, 69, 72.)

## Reading cases

The code reviewer checks them by reading the diff.

**54.** The crate calls `Clock::sleep` with `WATCH_POLL` and with nothing else, and `Clock::sleep_until` with a `retry_at` and with nothing else. It subtracts or compares no two readings of the clock, and no sleep is created for the sum of the time rule. *Checks:* DC2, WA3, WA4, D6.

**55.** Outside `launch.rs` the crate does not name `wrapper_is_alive`; the engine asks about a process through `StepLauncher::is_alive` only. Nothing of the diff sends a signal, calls a `StopFn` or names `request_stop`. *Checks:* DC3; 200 Y1, Y2.

**56.** The diff adds no place where the engine touches the file system, no dependency in `crates/pero-engine/Cargo.toml`, no type parameter of `Engine` and no bound on an existing one. The three new trait methods have bodies, and nothing else of `StepLauncher` and `Gate` changes. *Checks:* DC1, D17, 4.2, 4.3; 200 section 8.

**57.** `adopt` and the take-up call neither `WorkflowStore::accepted_workflow` nor `accepted_record`. Until it answers, `adopt` asks the store for `take_run`, `run_state`, `run_context`, `workflow_copy` and `step_states` at most once each, and writes only in AD5; the frozen store records no read, so this count is held by reading alone. The space is looked up after the status of the run state (AD5 before AD3). No method of the history is called outside a close, and in a close only where CT4 and CT5 say. *Checks:* AD3, AD5, AD10, DC5.

**58.** The lines of the log: one at `info` for an adoption, with the status that the run was found in, and one for every restart after a loss; at `warn` a lost attempt, a liveness that is unknown and a look that the storage refused, each once for an attempt, and a watch that ended not known. No line holds a command text, a value of a variable or a `detail`. *Checks:* AL1, AL2, AL3, WA12.

**58a, added in iteration 2.** In a watch, only `Ok(Some(_))`, `ReadStateError::Document` and `ReadStateError::Misplaced` end the watch as a result; the match on the answer of the look sends every other answer, `ReadStateError::Storage` among them, to the liveness and the time rule. The read of the end sequence after a watch treats every error as 200 E4 says. After a wait that failed and the answer `Ok(false)`, the result is read once more before anything is written. A loss whose watch ended by the time rule reaches `restart_after_loss` with `certain` false. *Checks:* WA1, WA7, LS1, LS2.

**59.** `AdoptError`: every cause is boxed, every message starts in lower case, has no full stop and names the run; the enum is not `#[non_exhaustive]`. Outside tests the diff has no `unwrap`, `expect`, `panic`, `todo!` or `unreachable!`. *Checks:* 4.6; `CLAUDE.md`, “Errors”.

**60.** A watched attempt costs the run task one sleep and one number: no thread, no task of its own, no handle of a process. A run at rest costs one entry of the list. The list is private, and no public item of the crate shows it. The documentation of `with_gate` and of `with_history` says that they are called before the engine starts or adopts a run. *Checks:* WA11, DC4, RG1, RG6.

**61.** No unit test that the diff adds waits on the bench of `crates/pero-engine/src/tests/support.rs` for an event that a regression would keep away. *Checks:* spec 10.4; 202 code review 1, finding 5.

## Command cases

The integration tester runs them in the worktree of the task.

**62.** `scripts/check.sh` ends with the exit code 0.

**63.** `git diff --exit-code main -- tests/acceptance/src tests/acceptance/tests/engine_core tests/acceptance/tests/engine_core_real tests/acceptance/tests/engine_retries tests/acceptance/tests/engine_retries_real tests/acceptance/tests/engine_hooks tests/acceptance/tests/engine_hooks_real` shows nothing, and each of the six targets passes with `cargo test -p pero-acceptance --test <target>`. *Checks:* spec 10.1.

**64.** `cargo test -p pero-acceptance --test engine_adopt` passes.

**65.** `cargo test -p pero-acceptance --test engine_adopt_real` passes three times in a row, and after each run no `pero` process of the run is left.

**66.** `cargo test -p pero-engine --lib` passes, run under a time limit of the tester's own: a run that does not end is a finding, not a wait. *Checks:* spec 10.4.

**67.** The cases 64 to 66 pass on Linux as well, in the way the loop runs Linux: the liveness check reads another source there.

**68.** `git diff --exit-code main -- Cargo.lock` shows nothing: the task adds no crate. *Checks:* D17.
