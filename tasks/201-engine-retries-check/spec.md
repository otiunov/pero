# 201-engine-retries-check: retries

Design iteration 2. Crate: `pero-engine`.

The board line: “Retries with delay and multiplier, failure reasons.” With it, from design review 1 of this task: the task is split, 201 keeps retries only, and the result check against a file and a schema is the task 205; the retry decision is in the write that records the end of the attempt (one write); and `check_failed` stays in the list of the retried reasons, so that 205 adds no retry rule. And from design review 1 of 200: a refused working-directory lookup (137) is a start failure that the retries of this task cover; and the task adds to the engine without wider bounds on `S`, `P`, `L`, `G` and without new required trait methods, so that the frozen stand-ins of 200 stand.

The task is the second of the chain 200 → 201 → 202 → 203 → 204 → 212 → 304 → 300. It builds on `tasks/200-engine-core/spec.md`, which this file cites as “200”: “200 E6” is the statement E6 of that file, “200 section 8” its section 8. A statement of this file has two letters and a number (RT1, NC1). Section 5.11 lists every statement of 200 that this task changes.

**What iteration 2 changed.** It follows `design-review-1.md`. Everything of the result check left this file for `for-205.md`, unchanged: the decisions D10 to D19, the sections 4.3, 5.5 and 5.6 as they were, and the statements CK, CR, FR2 and DS5 with their cases. What stayed kept its number, so the numbers of the decisions, the known limits and the assumptions have gaps. New in this iteration: D22 and D23, the statements NC1 and NC2 (5.5), K13, A19, and the paragraph “205” of section 8. `notes.md`, “Design, iteration 2”, lists every other change and answers each finding of the review.

T0 is `2026-12-25T03:00:00.000Z`, the value of `pero_acceptance::t0()`.

## 1. Scope

In scope:

- The retry decision at the end of every attempt of a step: which reasons are retried, how the attempts are counted, the status `waiting_for_retry` with `retry_at`, and the status `failed` when no attempt is left.
- The delay before a retry, from `delay` and `backoff` of the step, and the wait for it through the clock.
- The next attempt: a new pass through the start sequence of 200, with its number from the state.
- The table of the failure reasons after this task, each with the write that records it.
- What a run that needs attention or is broken does with a step that waits for its retry.
- How a cancel meets the wait that this task adds (200 C11): what binds 204, and what is proposed to it.
- What the engine does with a step that has a `check` until 205 exists: nothing (5.5).
- One public function (section 4).

Out of scope, each with the task that owns it:

- The result check: 205. `for-205.md` has what design iteration 1 of this task wrote for it, and section 8, “205”, says where it adds.
- Cancel: 204. Section 7 fixes what it does with a retry wait; nothing of it is built here.
- Hooks and notifications: 202. A hook or notification command has no `retries` (011 A17).
- `safe_to_restart`, rerun from a step, resume, and the adoption of a run after a restart: 203 and 212. This task fixes what they find on disk (section 6) and builds no recovery.
- The limits and the pools: 211. This task only says when the gate is asked (GT1 to GT3).
- An environment variable with the number of the attempt: not built (200 A5 stays).
- Any change of a contract type, of `pero-wrapper`, `pero-state`, `pero-workflow`, `pero-platform`, `pero-preflight` or `crates/pero`: none is needed. No dependency is added (section 10).

## 2. Decisions

D10 to D19 were the decisions of the result check; they are in `for-205.md`.

| # | Decision | Follows from |
| --- | --- | --- |
| D1 | The retry decision is taken when the end of an attempt is recorded, and it is written in that same write: the step becomes `waiting_for_retry` with `retry_at`, or `failed`. No step is ever `failed` on disk and retried afterwards. | `CLAUDE.md`, design rule on one writer and whole documents; 012 `StepStatus::Failed` (“has no attempt left”) and `StepState::retry_at`; 200 section 8, “201” (“where this task makes a failed attempt a failed step, 201 may make the step `waiting_for_retry`”); design review 1 of this task, point 1 (“one write is right, and allowed”), and the board row as it reads since |
| D2 | A failed attempt is retried when its reason is `exit_code`, `signal`, `timeout`, `check_failed` or `start_failed`. `lost` and `stopped` are never retried. | Concept, “Reliability” (retries name no reason that is left out; a failed check makes the step “failed”); 137 (a refused lookup is left to the retries of the step); 200 D9 and L1 to L5 (a lost attempt needs attention; `safe_to_restart` is 203's); 200 C4 (`stopped` is a cancel); the board row (`check_failed` stays in the list). Assumption A1 |
| D3 | The attempts of a step are counted in its step state. Every attempt counts, whatever its reason, a start failure included. | 011 A12 (“`retries.attempts` counts every attempt, the first included”); 200, 5.3 (the number comes from the state); 200 section 8 (“the design of 137 expects that it does”). Assumption A2 |
| D4 | The wait after the attempt number n is `delay` × `backoff`^(n − 1) seconds, in whole seconds, cut to `u64::MAX` seconds. There is no other bound and no random part. | 011, section 3.1 (`delay`: “The wait before the second attempt”; `backoff`: “The multiplier that grows the delay from one retry to the next”) and section 9, which leaves to 201 “how the delay grows from `delay` and `backoff`”; concept, YAML draft (`backoff: 2  # delay multiplier`). Assumptions A3, A4 |
| D5 | The next attempt is due at `retry_at` = the `ended_at` of the failed attempt plus the wait, at most `Timestamp::MAX`. The moment is recorded in the step state, and the engine waits with `Clock::sleep_until(retry_at)`. | 012 `StepState::retry_at` and its example E3 (30 s after the end of the attempt); `CLAUDE.md`, “Clock”, “Tests and time”. A daemon that finds the state waits for the rest and not for the whole delay. Assumption A5 |
| D6 | The gate is asked once per attempt. A step that waits for its retry holds no step permit and has no request pending; it asks again when its retry is due. The run keeps its run permit. | 200 G2, G3, A8 and 4.3 (“held from the admission of an attempt until its end is recorded”); 200 design review 1 (“`Gate::step` is asked per attempt, so a step that waits for its retry holds no place”); concept, “Resources and concurrency” (“extra steps wait in a queue”). The concept does not say it of a retry: assumption A6 |
| D7 | A run that needs attention or is broken starts no retry: its pending waits are dropped as its pending requests are, and the step stays `waiting_for_retry` on disk. The decision of D1 does not look at the state of the run. | 200 L2, G5, Z1. Assumption A15 |
| D8 | Every attempt goes through the whole start sequence of 200: the working directory is looked up anew, the secrets are fetched anew, and the result file and the log are those of its number. A step does not learn the number. | 200 W1, S2, A4, V5 and A5; 110 D6; concept, “Logs” (“a retry does not overwrite the previous attempt”). Assumption A8 |
| D9 | The engine leaves the output folder of a step as it is between two attempts. | 200 A3 (a folder that exists is accepted); 200 section 8 (“201 decides what becomes of the output folder”). Assumption A7 |
| D20 | No type, no bound and no trait of 200 changes: no member is added anywhere, not to `StepLaunch` either, and no variant is added to an error enum of 200. | 200 section 8, rules 1 to 4. Design review 1, point 2, proved it by a build: a prototype of this design in a scratch copy passes the frozen targets of 200 unchanged |
| D21 | A cancel drops a retry wait and stops nothing for it. That much binds 204. What 204 writes for the step that waited is proposed to it and not decided here: `failed`, without a new attempt. | 200 C2, C3, C11; design review 1, F6. Section 7. Assumption A16 |
| D22 | Until 205 the engine makes no result check: a step with a `check` ends as a step without one. | 200 K3 and A12 (what a later task adds is not there before it); the board, rows 201 and 205; no `pero` binary has the engine before 300, which depends on 205. Section 5.5. Assumption A19 |
| D23 | The task adds no dependency to `pero-engine`, and one public item, `retry_delay`. | `CLAUDE.md`, lightness budget and “Dependencies”. The wait needs only the clock, which the engine holds since 200 |

## 3. The parts

```
 the wrapper of attempt n ends
        │
 200 E2 │ RunStore::step_result(run, key, n)            read once
        ├── no usable result ─────────────────────────▶ lost            (200 E4, 5.9; never retried)
        │
        │                                               (205 adds the result check here; until then: NC1)
 200 E3 │ the reason of the attempt
 RT     │ the decision: a retried reason and an attempt left?
 200 E6 │ ONE write: success │ failed │ waiting_for_retry + retry_at    then the permit is dropped
        │
        ├── failed ───────────────────────────────────▶ 200 5.8 (not run)
        └── waiting_for_retry ─▶ Clock::sleep_until(retry_at) ─▶ Gate::step ─▶ 200 5.3, attempt n + 1
```

An attempt that fails before its launch (200 A6, A7) takes the same decision in its one write and the same two ways out.

## 4. Interface

`retry_delay` is added to the root of the crate, next to the items of 200 section 4. Its documentation comment carries its meaning; the developer keeps it.

### 4.1 Types of other crates that appear

`pero_contracts::Duration`, `std::num::NonZeroU32`.

### 4.2 The delay

```rust
/// The wait between the end of the attempt number `ended` of a step and its next attempt:
/// `delay` × `backoff`^(`ended` − 1) seconds, and `u64::MAX` seconds when the product is
/// larger. `ended` counts from 1; 0 is read as 1.
pub fn retry_delay(delay: Duration, backoff: NonZeroU32, ended: u32) -> Duration;
```

### 4.3 The result check

Not in this task. The interface that design iteration 1 had for it is in `for-205.md`.

### 4.4 What does not change

`Engine`, `Engine::new`, `with_gate`, `start_run`, `StartedRun`, `RunStart`, `EngineSettings`, `StepLaunch`, `StopFn`, the traits `StepLauncher`, `StartedAttempt` and `Gate`, `Unlimited`, the functions of 200 4.5, the three error enums of 200 4.6 with their variants, `DETAIL_NO_RESULT`, `DETAIL_BAD_RESULT` and `RUN_ID_TRIES` are as 200 has them. No type parameter is added to `Engine`. The crate gets no public item besides `retry_delay`.

## 5. Behaviour

“The engine writes X” is one call of `RunStore::write_step_state` or `RunStore::write_run_state` with the whole document, as in 200. The statements below are about a step of the workflow, a command whose key is `StepKey::Step`. *The settings* of a step are `Workflow::step_settings(step)` of the workflow of the run (011 E5): `attempts`, `delay` and `backoff` are its members of those names.

### 5.1 The retry decision

- RT1. The decision is taken at the three places where 200 makes a step `failed` after an attempt: the write of 200 A6 after an error of the launcher, the write of 200 A7, and the write of 200 E6 for an attempt that has a reason. It is not taken for a lost attempt (RT9).
- RT2. A reason is *retried* when it is `exit_code`, `signal`, `timeout`, `check_failed` or `start_failed`. `lost` and `stopped` are not. `check_failed` is in the list although nothing writes it before 205 (NC2): the task that adds the check then adds no retry rule.
- RT3. A step *has an attempt left* when the number of attempts in its state, the attempt that has just ended included, is below `attempts` of its settings.
- RT4. When the reason of the ended attempt is retried and the step has an attempt left, that write has the status `waiting_for_retry` and `retry_at` as DL3 says. Otherwise it has the status `failed` and no `retry_at`. It is one write: the attempt with its end, the status and `retry_at` are in the same document.
- RT5. The decision uses the step state and the settings of the step, and nothing else: not the clock, not the other steps, and not whether the run needs attention or is broken (HL2).
- RT6. An attempt that has an `ended_at` is never changed: every later write of the step state carries it as it was written (200 T3).
- RT7. A step that is `waiting_for_retry` is not `failed`: nothing is marked as not run for it (200 N1), the steps that need it stay `waiting`, and the run is not finished (WT7).
- RT8. An attempt without a reason makes the step `success` at any number, and the steps that need it become ready (200 O2).
- RT9. A lost attempt makes the step `lost` and the run `needs_attention` as 200 5.9 says, at any number and whatever attempts are left. An attempt with the reason `stopped` makes the step `failed`, whatever attempts are left.

### 5.2 The delay

- DL1. `retry_delay(delay, backoff, ended)` is `delay` × `backoff`^(`ended` − 1) seconds as a whole number, and `u64::MAX` seconds when that number is larger than `u64::MAX`. `ended` 0 gives what 1 gives.
- DL2. So: a `delay` of zero gives zero for every `backoff` and every `ended`; a `backoff` of 1 gives `delay` for every `ended`; and the function answers for every input, also for `ended` = `u32::MAX`.

  | `delay` | `backoff` | `ended` | Answer in seconds |
  | --- | --- | --- | --- |
  | 30 | 2 | 1, 2, 3 | 30, 60, 120 |
  | 30 | 1 | 1 000 | 30 |
  | 0 | 4 294 967 295 | 4 294 967 295 | 0 |
  | 1 | 2 | 64, 65 | 9 223 372 036 854 775 808, `u64::MAX` |
  | 1 | 4 294 967 295 | 3, 4 | 18 446 744 065 119 617 025, `u64::MAX` |
  | `u64::MAX` | 1 | 9 | `u64::MAX` |
  | `u64::MAX` | 2 | 2 | `u64::MAX` |
  | 3 | 3 | 4 294 967 295 | `u64::MAX` |

- DL3. `retry_at` of RT4 is `ended_at.saturating_add(retry_delay(delay, backoff, n))`: `ended_at` and `n` are the end and the number of the attempt that has just ended, `delay` and `backoff` those of the settings. For an attempt that ended with a result, `ended_at` is `StepResult::ended_at` (200 E3); for a start failure of 200 A6 or A7 it is the `t` of 200 A1. A sum beyond `Timestamp::MAX` is `Timestamp::MAX`.
- DL4. The same rule holds after every retried reason. Nothing else enters: no bound of its own, no random part, and not the time that passes between the end of the attempt and the write that records it.

### 5.3 The wait and the next attempt

- WT1. After a write of RT4 with the status `waiting_for_retry` the permit of the step is dropped, as 200 A8 and E6 say. Then, in a run that neither needs attention nor is broken, the run task holds one wait for the step: `Clock::sleep_until(retry_at)`.
- WT2. While a step waits, the engine goes on with the run as 200 O4 says: it handles the permits and the ends of other steps, and the waits of other steps.
- WT3. When the wait has completed, in a run that neither needs attention nor is broken, the engine asks `Gate::step(run, key, pool)` for the step, once (200 G2), and with the permit it runs the start sequence of 200 5.3. Steps whose waits complete by the same move of the clock are asked for in the order of the workflow file, and 200 O5 holds for their start sequences.
- WT4. The start sequence is that of 200 with three additions. The number of the attempt is the number of attempts in the state plus 1. The write of 200 A5 has no `retry_at`. The write after an error of the launcher (200 A6) and the write of 200 A7 take their status and `retry_at` from RT4; `invocation` is left as it was, which after an attempt that came to a launch is the invocation of that earlier attempt (K5).
- WT5. So at every attempt: the working directory is looked up anew (200 W1) and the secrets are fetched anew (200 S2); the output folder is accepted as it is found, and the engine removes and changes nothing in it (200 A3); `StepLaunch::attempt` is the number, and `result_file` and `log_file` are `RunStore::attempt_files(run, key, number)`; the environment is built by the same rule (200 V4) and holds no variable that says the number.
- WT6. A step never has two of these at once: a wait, a request to the gate, an attempt that runs.
- WT7. The run is finished (200 5.10) when no attempt runs, no request to the gate is pending, no step is ready and no step waits for its retry. Until then the run state stays `running`, and the finished run state is still the last write of the run (110 A7).
- WT8. A delay of zero goes the same way: the step is written `waiting_for_retry` with `retry_at` equal to `ended_at`, and the wait completes as soon as the clock has reached that moment.
- WT9. The engine creates a sleep of the clock for a step that waits for its retry and for nothing else. A step that succeeds, is lost or has no attempt left creates none, so a run of a workflow without `retries` never holds one.

### 5.4 A run that needs attention or is broken

- HL1. When a run enters needs attention (200 L1) or breaks (200 Z1), every pending wait of WT1 is dropped, with the pending requests to the gate, the request of a retry that was due among them (200 L2, G5). Nothing is written for such a step: it stays `waiting_for_retry` with its `retry_at`.
- HL2. An attempt that ends in a run that needs attention or is broken is recorded with the same document as in any run (RT4, RT5): when its reason is retried and the step has an attempt left, the write has `waiting_for_retry` and `retry_at`. No wait is started for it. In a broken run this is the one write that 200 Z1.2 still tries.
- HL3. Such a run ends as 200 L5 and Z1.4 say, when no attempt runs any more. A step that waits for its retry does not hold the run task, and after its end no sleep of the run is alive.
- HL4. A write of RT4 that fails breaks the run (200 Z1): no wait is started. A write of 200 A5 for a later attempt that fails breaks the run, and the launcher is not called (200 Z1.1).

### 5.5 A step with a `check`, until 205

- NC1. The engine makes no result check. Its code reads the `check` of a step nowhere, so a step with a `check` gets every statement of this file and of 200 as a step without one gets it. An attempt with a usable result, `exited` with the code 0 and no `stop`, has no reason and makes the step `success` (200 E3), whatever its output folder holds and whether or not the two files that the `check` names exist. An attempt of such a step that fails is retried by RT4 like any other.
- NC2. So nothing of this task writes the reason `check_failed`, and the engine opens, reads and asks about no file for a `check` (DS1).

205 replaces these two statements, and with them what FR1, DS1 and the row `check_failed` of 5.7 say of them. No statement of 5.1 to 5.4, 5.8 and 5.9 changes with it. Section 8, “205”, says where it adds and what it may rely on.

### 5.6 `check_result`

Not in this task: `for-205.md`.

### 5.7 The failure reasons

Every reason is written in the one write that records the end of its attempt, and is never changed afterwards (RT6).

| Reason | The attempt | Written by | Retried |
| --- | --- | --- | --- |
| `exit_code` | A usable result, `exited` with another code than 0, no `stop` | 200 E6 | Yes |
| `signal` | A usable result, `signaled`, no `stop` | 200 E6 | Yes |
| `timeout` | A usable result with `stop: timeout`, whatever `exit` says | 200 E6 | Yes |
| `stopped` | A usable result with `stop: requested`, whatever `exit` says | 200 E6 | No |
| `check_failed` | A usable result, `exited` with 0, no `stop`, and a result check that failed | Nothing in this task (NC2). With 205: 200 E6 | Yes |
| `start_failed` | A check of 200 A2 failed; the launcher answered with an error; or a usable result with `not_started` | 200 A7; 200 A6; 200 E6 | Yes |
| `lost` | No usable result | 200 E6 | No |

- FR1. This task adds no reason and no place where one is written: the six reasons that 200 writes are written where 200 writes them, and `check_failed` waits for 205. What this task adds to those writes is the status and `retry_at` of RT4.

### 5.8 The gate

- GT1. `Gate::step` is asked once per attempt: for a retry when its wait has completed (WT3), with the pool of the step, and not before.
- GT2. From the drop of the permit after the write of RT4 until that request, the step holds no step permit and has no request pending.
- GT3. The run permit is held through every wait, until the run task ends (200 G4).

### 5.9 The log of the daemon

- LG1. At the level `info` the engine logs one line for every write of RT4 with `waiting_for_retry`: the run as 200 I2 names it, the key of the step, the number of the attempt that ended, its reason and `retry_at`.
- LG2. That line holds no `detail`, and 200 I2 holds for it.

### 5.10 Discipline of the code

- DS1. 200 Y3 holds unchanged: the engine touches the file system in two places only, the output folder (200 A3) and the lookup of `pero-config` (200 W1). This task adds none: outside its tests the code of the crate reads no `check` member of a step and names neither `ResultCheck` nor `jsonschema`.
- DS2 (in the place of 200 Y4). Time comes from the clock that the engine was built with. The engine awaits one kind of sleep, `Clock::sleep_until(retry_at)` of WT1, and never calls `Clock::sleep`.
- DS3 (added to 200 Y6). For a step that waits for its retry a run task holds one sleep of the clock, and no permit of a step and no thread.
- DS4. 200 Y1, Y2 and Y5 hold unchanged: nothing of this task calls a `StopFn`, sends a signal or holds a secret value.

### 5.11 The statements of 200 that this task changes

| 200 | As 200 has it | With this task |
| --- | --- | --- |
| 5.3, its first line | The number of an attempt “is always 1” | The number of attempts in the state plus 1 (WT4) |
| A5 | Status `running`, the invocation, the new attempt | The same, and no `retry_at` (WT4) |
| A6 on an error, A7 | Status `failed`, then 5.8 | The status of RT4; 5.8 only after `failed` |
| E3, E6 | The step is `failed` when the attempt has a reason | The status of RT4 |
| O3 | The gate is asked after the admission of the run and after the recorded end of an attempt | And for a retry when its wait has completed (WT3) |
| O7 | After the end sequence: 5.8 or 5.9, then the ready steps | Or the wait of WT1 |
| O8, F1 | The run is finished when nothing runs, nothing is pending and nothing is ready | And no step waits for its retry (WT7) |
| L2, G5, Z1.1 | Pending requests are dropped | And pending waits (HL1) |
| Z4 | A run with a `waiting` step and nothing that could start it is `Stuck` | A pending wait is something that can start a step |
| Y4 | The engine awaits no sleep | DS2 |
| K3, A12 | One attempt per step until 201 | Closed for retries. The other half, the result check and the reason `check_failed`, stays open until 205 (NC1) |

200 E3 itself is unchanged: `exited` with 0 has no reason, also for a step with a `check` (NC1).

For a workflow without `retries`, nothing of this table shows: `attempts` is 1, so RT4 always gives `failed`, and no wait and no sleep is created (WT9). Every write, every request to the gate and every launch is then what 200 says. No workflow of the frozen tests of 200 has `retries` or `check` (200 `test-cases.md`, “The workflows”), so those tests stand as they are; design review 1 ran them against a prototype of this design.

## 6. The writes of one run, with a retry

The rows 1 to 6 are those of 200 section 6. For a step whose attempt n fails and is retried:

| # | Writer | What |
| --- | --- | --- |
| 7 | Engine | Step state with the end of attempt n, the status `waiting_for_retry` and `retry_at` |
| | | The wait: nothing is written |
| 3′ | Engine | Step state `running` without `retry_at`, with the invocation and the open attempt n + 1 |
| 4′ to 6′ | Wrapper, engine | As 4 to 6, in the files of attempt n + 1 |
| 7′ | Engine | Step state with the end of attempt n + 1: `success`, `failed`, `lost`, or again `waiting_for_retry` |

Every write is a whole document through the store, which writes a temporary file and renames it. The engine stays the one writer of the step state.

What a daemon that died leaves behind, in addition to the table of 200. The recovery itself is 203 and 212.

| The daemon died | On disk | What can be concluded |
| --- | --- | --- |
| After 6 of an attempt, before 7 | An open attempt and its result file | As 200 says for “After 6”: the end can be recorded from the result. With this task the same write carries the decision of RT4, which needs the step state and the settings of the step and nothing else (RT5) |
| After 7 | The step `waiting_for_retry`, with `retry_at` and n attempts | The next attempt has the number n + 1 and is due at `retry_at`. A daemon that finds the step waits with `sleep_until(retry_at)`: for the rest of the delay, or not at all when the moment has passed. No attempt is lost and none is added |
| Inside the start sequence of attempt n + 1, before 3′ | The same | The same. Nothing of the attempt is on disk |
| After 3′ | An open attempt with the number n + 1 | The rows “After 3” to “After 6” of 200, and RC1 |
| While a run that needs attention or is broken had a waiting step | The step `waiting_for_retry`; its `retry_at` may have passed | The retry is still due. When a run that is resumed or adopted takes it up is 203's to say |

## 7. Cancel: what binds 204, and what is proposed to it

This task builds none of this. 200 C11 asks it to say how 200 C2 and C3 apply to the wait that it adds. CN1, CN2 and CN7 are that, and they bind 204. CN3, CN4 and CN6 go beyond it: they say what 204 writes, and they are proposals that the design of 204 confirms or changes (design review 1, F6). CN5 was about a check that runs when the request comes; it left with the check and is in `for-205.md`. The numbers are those of design iteration 1.

Binding:

- CN1 (C2). From the cancel request on, no retry starts: every pending wait of WT1 is dropped, as a pending request to the gate is, and so is the request of a retry that was due.
- CN2 (C3). A step that waits for its retry has no wrapper and no `StopFn`: nothing is stopped for it, and no timer is set.
- CN7 (C7). A step that waits for its retry has no wrapper alive, so it does not hold back the write of `cancelled`.

Proposed to 204:

- CN3. A step that waits for its retry has started, so 200 C6 is not for it. 204 writes it once: status `failed`, no `retry_at`, and its attempts unchanged. No attempt is added, and the reason of its last attempt stays. The steps that need it get 200 C6.
- CN4. An attempt that ends after the cancel request is recorded as 200 C4 says and is not written `waiting_for_retry`: 204 makes the cancel request the one further input of the decision (RT5), and with it the write of RT4 has `failed`, whatever the reason and the attempts left.
- CN6. A run that is adopted with a cancel request (200 C10) and a step `waiting_for_retry` gets CN3.

CN4 is the one proposal that touches a statement of this task: with it 204 amends RT5. Nothing that this task builds has to change for CN1, CN2 and CN7: a wait is dropped as a pending request to the gate is (HL1).

## 8. What other tasks get

The four rules of 200 section 8 stay as they are; this task used none of their openings (D20).

**202.** A hook or notification command has no `retries` (011 A17): its end sequence does not take RT1, and each start of it is one attempt. The place of the hooks is unchanged: a run comes to the write of 200 F2 only when no step waits for its retry (WT7), so what fires at the end of a run fires once, after the last attempt of its last step, and nothing fires when a step becomes `waiting_for_retry`. On entering needs attention nothing changes (200 L1). 200 C11 for a hook that runs is 202's.

**203.** What it finds and may rely on:

- A step that is `waiting_for_retry` has its attempts and `retry_at` in the state; section 6 says what follows. The decision of RT4 and the moment of DL3 are functions of the step state and the settings in this crate.
- An open attempt whose result a later daemon finds is ended with the decision of 5.1, in the one write that 200 T3 asks for. Once 205 is merged a check comes before that decision, and how a check that is made after a restart is contained is 205's to say (design review 1, F1, point 4).
- A lost attempt is never retried by this task. If `safe_to_restart` starts a lost step again, that is a new attempt by 200 5.3 with the next number, and RT3 then counts the lost attempt too; whether `retries.attempts` bounds such restarts is 203's to say.
- A rerun is a new run: its steps have no attempt, so a step that runs again has all its attempts.
- In a run that needed attention a step can be `waiting_for_retry` with a `retry_at` in the past (K10).

**204.** Section 7.

**205.** It adds to this task as this task adds to 200, under the four rules of 200 section 8.

- *The place.* Between 200 E2 and 200 E3, for an attempt of a step with a `check` whose result is usable, `exited` with the code 0 and without `stop` (012 `FailureReason::CheckFailed`: “The command exited with 0 and the result check failed”). In every other case the attempt gets what 200 E3 and E4 give it.
- *What a failed check does.* It gives that attempt the reason `check_failed`, with `exit_code: 0`, in the one write of 200 E6. The status of that write is RT4's. Nothing of 5.1 to 5.4 changes for it: `check_failed` is a retried reason since this task (RT2), DL4 gives it the delay of every retried reason, counted from `ended_at` of the result, so the time that a check takes does not move `retry_at` (DL3), and HL2 gives it the same document in a run that needs attention or is broken. 205 adds no retry rule.
- *What it replaces.* NC1 and NC2, with the row `check_failed` of 5.7, FR1 and DS1, and the unit case 33 and the reading case 38 that hold them. Those two cases are not frozen: they change with 205.
- *What stands.* No workflow of the frozen targets of this task has a `check` (`test-cases.md`, “The workflows”), as none of 200 has. They stand as long as 205 shows nothing for a step without a `check`: no write, no request to the gate, no task, no thread, and no sleep of the clock, which the frozen cases count (WT9).
- *If the check is awaited*, as a blocking task or as a process of its own, 205 says for that wait what this task says for the retry wait: what a run that needs attention or is broken does with it (HL1 to HL3), what a cancel does with it (200 C11; CN5 in `for-205.md`), whether the end sequence stays one piece (CK6 there, and F3 of the review), and that a run is not finished while a check is under way (WT7). A time limit through the clock would be a second kind of sleep: DS2 and WT9 are then amended for a step with a `check`.
- *The output folder* is kept between attempts (WT5), so a check after attempt n can pass on a file that an earlier attempt left (K6). A7 puts that before the person; 205 builds on the answer.
- *Dependencies.* This task adds none. `jsonschema` and `pero-platform` come with 205 if its design keeps them.

**211.** The gate is asked once per attempt (GT1). A step in its wait holds no place of a pool or of the global limit, and is neither “running” nor “ready and waiting” in the numbers of 016 A40 until its retry is due and it asks. The run holds its run permit through every wait: a run whose step waits for a day counts as a run of its workflow for that day (`max_runs`, `on_overlap`).

**210, 212.** A run with a waiting step is an active run: its marker stays until the finished state (WT7). After a restart 212 starts the adoption of 203, which finds section 6.

**300.** Nothing is wired: `Engine::new` is unchanged, there is no new collaborator, and this task brings no new dependency into the binary. 300 depends on 205 and must keep that dependency: until 205 a step with a `check` is not checked (NC1, K13).

**303, 304, 151 to 153, 161.** The views show `waiting_for_retry` with `retry_at` as 013 defines them; the log of an earlier attempt is read by its number (112 AT2).

## 9. How it is tested

### 9.1 Two targets

- `tests/acceptance/tests/engine_retries/`: the engine in the test process with the stand-ins of 200 9.3 and a `ManualClock`, and `retry_delay` called directly. It starts no process.
- `tests/acceptance/tests/engine_retries_real/`: the engine in the test process with `pero_acceptance::launcher(&sandbox)`, as `engine_core_real` has it.

Every test is `#[tokio::test(flavor = "local")]`, or a plain `#[test]` for a case that awaits nothing.

### 9.2 The harness

- TH1. 200 H2 and H3 hold for the two targets: a test of `engine_retries` awaits only through `within` and never calls `poll_until`; a test of `engine_retries_real` waits for a state that a real process brings with `poll_until`, and for a future with `within`.
- TH2. **What the acceptance test author may add under `tests/acceptance/`:** the two folders `tests/engine_retries/` and `tests/engine_retries_real/`, each with its `main.rs` and the modules that it declares. Nothing else changes: no file of the harness in `src/`, no entry of `Cargo.toml`, no file of another target.
- TH3. A target may take the frozen file `tests/engine_core/support.rs`, or `tests/engine_core_real/support.rs`, in as a module with `#[path]`, unchanged, with `#[allow(dead_code)]` on that one `mod` line; or it may have a file of its own. Design review 1 built the first form: it compiles with no harness file and no manifest entry. The frozen file does not pass on the trait `pero_contracts::state::StateFile`, so a module of the new target that calls `to_json` on a result imports that trait itself. What the frozen files lack is added in a module of the new target: their helpers `end`, `end_with` and `end_bytes` write to the result file of the first launch of a step, so they end attempt 1 only (TH4).
- TH4. “Attempt n of `x` ends with E at T0 + s s” means: the test writes the result `{ format, run_id: RID, step: x, attempt: n, started_at, ended_at: T0 + s s, exit: E }` to `attempt_files(x, n).result_file`, as the wrapper would, with one rename; sets the clock to T0 + s s; and ends the wait of `x`. A `stop` or a `log_stop` is in the result only when the case names it. The engine does not read `started_at` of a result (200 E3), so the T0 that the helper `result` of the frozen file writes serves for every attempt. With the frozen file this is built from its public items alone: the path is `result_file` of the `StepLaunch` of `x` in `launches()` whose `attempt` is n, which is the path of `attempt_files(x, n)`; and `end_without(x, s)` sets the clock and ends the wait of whichever attempt of `x` is open.
- TH5. No test waits for real time. A test moves the `ManualClock` of the engine, and before it does, it has waited for the event or the state that the case names. It may read `pending_sleeps()` and `next_deadline()` of that clock, and await its `wait_for_pending` through `within`. In `engine_retries_real` the wrappers take their time from the clock file of the sandbox, which the test moves as well where a case says so.
- TH6. Where a case says that something does not happen, the test waits for the last event that the case expects, gives the runtime 32 turns and compares, as the tests of 200 do.
- TH7. Every secret value of a test is made up and holds the text `not-real`.
- TH8. No case depends on a permission that root ignores.
- TH9. 200 Q1 to Q7 hold for `engine_retries_real`. Every command of a case ends by itself at once; no command sleeps, and the product sends no signal.
- TH10. A tree with unfinished code of this crate runs `cargo test -p pero-engine --lib` and `cargo test -p pero-acceptance --test engine_retries` only (200 Q6).
- TH11. No workflow of the two targets has a `check`, a hook (`on_success`, `on_failure`, `always`), `notify` or `safe_to_restart`: 205, 202 and 203 change what such a workflow does, and these tests are frozen.

### 9.3 Unit tests

The developer's tests in `pero-engine` cover what the acceptance tests cannot reach from outside: the decision of RT4 for every reason with and without an attempt left, from a step state alone, `check_failed` among them, which no run of this task produces; that the result of an attempt is read once (200 E2); the line of LG1; the order of WT3 with three steps; and NC1. A unit test that pins an order which no statement of 200 or of this file gives says so in a comment (200 code review 2, finding 2).

## 10. Files and dependencies

The task owns `crates/pero-engine`: everything under `src/`. It changes no other crate.

**No dependency is added.** `crates/pero-engine/Cargo.toml` and `Cargo.lock` stay as main has them. Retries need the clock, `Duration` and `Timestamp` of `pero-contracts`, the store and the gate, which the engine has since 200; `retry_delay` is integer arithmetic of `std`. `jsonschema` and `pero-platform`, which design iteration 1 added for the result check, are not added by this task.

Under `tests/acceptance/` the acceptance test author adds exactly what TH2 lists.

## 11. Size, and for the board

**Size.** About 300 lines of product code, 350 of unit tests and 1 100 of acceptance tests, in one crate: less than design iteration 1 had, which the review found smaller than 200. It is one pull request.

**For the board.** The rows 201, 203, 204, 205 and 300 are on the board as design review 1 gave them. This iteration adds:

- No new row and no contract task.
- Row 204: CN1, CN2 and CN7 bind; CN3, CN4 and CN6 are proposals. CN5, which the review lists among the binding ones, is a statement about a running check: it went with the check to `for-205.md`, and the design of 205 says what a cancel does with a check (section 7).
- Row 205: it replaces NC1 and NC2 of this file and adds as section 8, “205”, says.
- Row 300: it keeps its dependency on 205. Between the merge of 201 and that of 205, main holds an engine that lets a step with a `check` succeed unchecked (K13).
- Row 203: section 8, “203”.
- Row 211: section 8, “211”.

## 12. Answers to the notes that earlier tasks left

- **“The retry decision is in the write that records the end of the attempt (one write)” (the board, since design review 1).** D1 and RT4. The decision follows the end of the attempt, which 200 E1 to E5 establish, takes the place where 200 made the step `failed`, and is written with the end in the one write of 200 E6. Two writes would put a step on disk as `failed` that is not failed, for every reader and for a daemon that dies between them.
- **“The result check before the status and the reason `check_failed`.”** Task 205. Until then NC1.
- **“A refused lookup (137) is a start failure that the retries then cover.”** RT1, RT2 and WT5: the attempt of 200 A7 uses up one attempt, the step waits its delay, and the next attempt looks the folder up anew.
- **“Without wider bounds and without new required methods” (finding 5 of design review 1 of 200).** D20 and 5.11. The task adds no collaborator and no seam method.
- **How a restart in the middle of a wait neither loses nor adds an attempt.** By three things together: the decision and `retry_at` are in one write with the end (RT4); the number of the next attempt is taken from the state (WT4); and the wait is `sleep_until` a recorded moment (WT1). Section 6 has the states. The adoption itself is 203's; here the documents and the function are tested.
- **110 A7: the finished run state is the last write of a run.** WT7: a run is not finished while a step waits, and no write follows 200 F2.
- **113: the finished state is written only when no wrapper of the run is alive.** Unchanged: a step that waits has no wrapper, and 200 E7 holds for every attempt.
- **The open P3 findings of 200 in code that this task changes.** Taken as unit cases: the twin of the third test of `halted.rs` for a write that is refused (code review 2, finding 1), and “the result is read once” (code review 1, point 6). Left: an attempt whose `process` write is refused (point 4), which this task does not change; and a unit test that waits for an event that never comes (point 9), because ending such a test needs a real-time watchdog, and `CLAUDE.md`, “Clock”, names the only places that may have one. Finding 2 of code review 2 is met by the last sentence of 9.3.
- **The cases 37 and 38 of 200.** No case here takes its workflow by a name that lacks what the case expects, and TH8 rules out the second form.
- **151, the run that was “written to look like yours”.** A step `waiting_for_retry` with `retry_at` inside a run that is `running` is what this task writes.

## 13. Known limits

K1, K2 and K7 to K9 were limits of the result check; they are in `for-205.md`.

- K3. The step state holds every attempt and is written whole at every write. Nothing bounds `retries.attempts` below 4 294 967 295, so a step with a very large number and a command that always fails grows its state file.
- K4. A delay that does not fit gives `retry_at` = `Timestamp::MAX`: the step waits until the run is cancelled. The system clock sets no timer that far: its sleep waits for the time that is left, but for no more than `SystemClock::MAX_TIMER_WAIT`, 30 s, and then reads the time again (`crates/pero-platform/src/clock.rs`).
- K5. After a start failure of a later attempt before its launch, `invocation` is that of an earlier attempt (WT4, 200 K5), while the comment of `StepState::invocation` in the contract reads “What the latest attempt was started with”. No member changes; the comment is on the contracts backlog (design review 1, F8).
- K6. The output folder is kept between attempts (WT5), so a later attempt finds what an earlier one left. With the result check of 205 that has a consequence, in the example that the concept gives for the check: attempt 1 writes a good result file and then fails; attempt 2 is the agent that, in the words of the concept, “can exit with code zero after doing nonsense”, and writes nothing; the check passes on the file of attempt 1, and the step is `success` (A7).
- K10. In a run that needs attention or is broken, a step stays `waiting_for_retry` with a `retry_at` that passes, until 203 or 204 takes the run up.
- K11. A retry can start later than `retry_at`: it waits for its permit, and for a sequence of its run that is under way.
- K12. A start failure that cannot heal, such as a reserved secret name, is retried like every other and fails again. With 205 the same holds for a failed check whose cause lies in the schema file: the command succeeded, and it runs again (A1).
- K13. Until 205 the `check` of a step is not made (NC1): a step whose command exits with 0 is `success`, whatever its result file holds. No `pero` binary has the engine before 300, and 300 depends on 205.

## 14. Assumptions

Each is also in `docs/open-questions.md` under `## 201-engine-retries-check`. **For the person** marks those that change what a user sees. A9 to A14, A17 and A18 were assumptions of the result check; they are in `for-205.md`.

- A1. Retried: `exit_code`, `signal`, `timeout`, `check_failed`, `start_failed`. Not retried: `lost`, `stopped` (D2). With 205 a failed check is retried too, also when its cause is a fault of the schema file, which no rerun of the command heals (K12). **For the person.**
- A2. Every attempt in the state counts against `attempts`, a start failure included (D3).
- A3. The wait after attempt n is `delay` × `backoff`^(n − 1) (D4).
- A4. There is no largest delay and no largest number of attempts (D4, K3, K4). **For the person.**
- A5. The wait counts from the end of the failed attempt and is the same after every retried reason (D5, DL4).
- A6. A step that waits for its retry holds no place of a pool or of the global limit; the run keeps its place (D6). **For the person.**
- A7. The output folder is kept between attempts (D9), and so a result check can pass on a file that an earlier attempt left (K6). **For the person.**
- A8. A step does not learn the number of its attempt (D8; 200 A5).
- A15. In a run that needs attention or is broken a step is still written `waiting_for_retry`, and its wait is dropped (D7, K10).
- A16. A cancel drops the wait of a step that waits for its retry and stops nothing for it; that binds 204. Proposed to 204: it writes such a step `failed` without a new attempt, and nothing is written `waiting_for_retry` after the request (D21, section 7). **For the person.**
- A19. Until 205 exists, a step with a `check` is not checked and ends as a step without one (D22, K13).

## 15. Verified and unverified

Verified:

- By the scratch crates of design iteration 1 (`notes.md` has what they showed): the arithmetic of DL2; that every workflow text of `test-cases.md` passes `pero_workflow::check_bytes` of main `630e6e6`, with the settings that the cases expect; and `Timestamp::saturating_add` with the delay of case 16.
- By design review 1, with a prototype of this design in a scratch copy of the tracked tree (its point 2, and “What was built and run”): the decision inside the write of the end, the wait as a droppable request around `Clock::sleep_until(retry_at)`, the request of a due retry in the order of the file and `retry_at` cleared at 200 A5 fit into `run.rs` with no type parameter, bound, trait or member of 200 changed; the 72 cases of `engine_core`, the 8 of `engine_core_real` and the 44 unit tests of `pero-engine` pass against it; a new target compiles with the frozen support file taken in by `#[path]`; and tests written from the texts of the cases 1, 2, 3, 4, 15 (both forms), 18, 20 and 22 passed. The review also recomputed the moments of the cases 1, 2, 4 to 6, 9 to 12, 14 to 16 and 18 to 24. This closes U1 and U2 of iteration 1.
- By reading, in this iteration: that the sleep of the system clock until a far moment sets a timer of at most 30 s at a time (K4; this closes U5); that the merged engine of 200 reads `check` of a step nowhere, so NC1 is what main does today; and that the prototype of the review needed no dependency for retries: its manifest of `pero-engine` differs from that of main by the two crates of the check and by nothing else.

Not verified. U4, U6 and U7 of iteration 1 were about the result check and are in `for-205.md`.

- U3. Nothing ran on Linux.
- U8. The cases 5 to 14, 16, 17, 19, 21, 23 and 24 and the two cases of `engine_retries_real` were not run as tests by anyone: the prototype of the review ran the cases listed above. No scratch build was made in this iteration, which changed no statement of the retry half.
