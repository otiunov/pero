# 210-scheduler-schedule: test cases

Design iteration 2. The statements S1 to S58 and the rows K1 to K4 are those of `spec.md`.

Changes in iteration 2, against `design-review-1.md`: the cases 75 to 81 are new (section 11); the cases 7, 15, 18, 21, 22 and 24 say more than before; the cases 16 and 74 are removed and their numbers stay unused. No other case changed, and no case changed its number.

## 1. Kinds

- **A**: an acceptance test in `tests/acceptance/tests/scheduler_schedule/`, in process. No case starts a `pero` process, and none waits for real time.
- **U**: a unit test of the developer in `crates/pero-scheduler`.
- **R**: shown by reading the code in code review; no test.

## 2. The bench of the acceptance tests

- **Store.** `pero_state::FileStore` in a temporary folder. **FS** is a wrapper around it that implements `WorkflowStore` and `RunStore` by handing every call on, counts the calls by name, and can be told to fail a named call (always, or the next time only), to answer `None` from `run_state` for a named run, or to add an address to the answer of `active_runs`.
- **Clock.** `pero_contracts::ManualClock`, handed to the scheduler as `SharedClock`.
- **Spaces.** Read with `pero_config` from configuration files in a temporary folder: `team` (zone `UTC`, schedules on), `waw` (zone `Europe/Warsaw`, schedules on), `quiet` (zone `UTC`, schedules off). A case that needs other spaces says so.
- **Starter.** **REC** implements `StartRuns`: it records every `DueRun` with its entropy, in order, and answers `Started::Run(RunRef { space, workflow, run_id: RunId::new(due.scheduled_for, entropy) })` without creating anything, unless the case tells it to answer `Started::Skipped` or an error for a workflow. A case can also tell it to wait inside `start_scheduled`, after it has recorded the call, until the case lets it go; the case can wait for the moment at which REC has its call.
- **Entropy.** A source that gives 7, 8, 9 and so on, and that the test can ask how often it was called.
- **A workflow text** `WF(name, lines)` is:

  ```yaml
  format: 1
  name: <name>
  defaults: {timeout: 1m}
  <lines>
  steps:
    - {id: only, run: "true"}
  ```

  The schedule lines: **D** is `schedule: {cron: "0 3 * * *"}`; **H** is `schedule: {cron: "0 * * * *"}`; **D15** is `schedule: {cron: "0 15 * * *"}`; **G** is `schedule: {cron: "30 2 * * *"}`; **OFF** is `schedule: {cron: "0 3 * * *", enabled: false}`; **MARS** is `schedule: {cron: "0 3 * * *", timezone: Mars/Olympus}`; **WAW** is `schedule: {cron: "0 3 * * *", timezone: Europe/Warsaw}`. "No schedule" is `WF` without a schedule line.
- **Accepted** means: handed to `WorkflowStore::accept_workflow` without a base version. **The file** of a workflow is read with `WorkflowStore::last_interval` and put there, where a case starts with one, with `write_last_interval`. A paused state is put there with `write_paused_state`.
- **Moments.** `T(d)` is `2026-12-<d>T03:00:00.000Z`, and `I(a, b)` is the interval from `T(a)` to `T(b)`. Every other moment is written in full. "An interval `x` to `y`" has the start `x` and the end `y`.
- **Driving.** Unless a case says "with `run`", the test sets the clock and calls `turn` itself. "A new scheduler" means `Scheduler::load` over the same store, with a new REC and a new entropy source, as after a restart. "Released" means `release` was called.
- **A call** means one recorded call of `REC::start_scheduled`. "No call" means that the record did not grow.

## 3. Which workflows, and the first look

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 1 | `team/daily` is `WF(daily, D)`, accepted. No paused state, no file. Clock `2026-12-24T12:00:00.000Z` | `load` | `scheduled()` is 1. `next_fire_of(team, daily)` and `next_fire()` are `T(25)`. The file is `I(23, 24)`. No call. `is_released()` is false | S5, S8, S26 | A |
| 2 | Accepted: `team/none` (no schedule); `team/off` (OFF) with a paused state `paused: false`; `team/paused` (D) with `paused: true`; `quiet/resumed` (D) with `paused: false`; `team/plain` (D) without a state; `quiet/plain` (D) without a state. Clock as in 1 | `load` | `scheduled()` is 2. `next_fire_of` is `T(25)` for `quiet/resumed` and `team/plain` and `None` for the four others. Exactly those two have a file | S5, S6 | A |
| 3 | The configuration of the daemon has `schedules_on = false` and the zone `UTC`; the spaces are `team`, which inherits it, and the system space, added with `Spaces::add_system`. Accepted: `WF(prune, schedule: {cron: "30 4 * * *"})` in the system space and `team/plain` (D). Clock as in 1 | `load`, `release`, clock to `2026-12-25T04:30:00.000Z`, `turn` | `scheduled()` is 1 after `load`. One call, for the system space and `prune`, with `scheduled_for: 2026-12-25T04:30:00.000Z` and the interval `2026-12-24T04:30:00.000Z` to `2026-12-25T04:30:00.000Z`. No call for `team/plain` | S7, S6 | A |
| 4 | Accepted: `waw/local` (D), `team/named` (WAW), `team/utc` (D). Clock `2024-03-29T12:00:00.000Z` | `load` | `next_fire_of` is `2024-03-30T02:00:00.000Z` for `waw/local` and for `team/named`, and `2024-03-30T03:00:00.000Z` for `team/utc` | S8, S53 | A |
| 5 | The code of the crate | Read it | It opens no file and no folder by itself, reads no `Config`, and reaches a workflow only through `WorkflowStore` | S5 | R |

## 4. A fire time

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 6 | Case 1 after `load`, released | Clock to `T(25)`, `turn`; clock to `T(26)`, `turn` | First turn: one call with `DueRun { space: team, workflow: daily, scheduled_for: T(25), interval: I(24, 25), max_runs: 1, on_overlap: Skip }` and the entropy 7; the file is `I(24, 25)`; the turn answers `T(26)`. Second turn: one call with `scheduled_for: T(26)`, `interval: I(25, 26)`, the entropy 8; the file is `I(25, 26)`; the turn answers `T(27)` | S9, S10, S11, S13, S15 | A |
| 7 | Case 1 after `load`, released | Clock to `2026-12-25T02:59:59.999Z`, `turn` | No call. The turn answers `T(25)`. The file is `I(23, 24)`. The entropy source was not called | S9, S10 | A |
| 8 | Case 6 after its first turn | `turn` again at `T(25)`; clock to `2026-12-25T20:00:00.000Z`, `turn` | No call in either. Both answer `T(26)` | S9, S17 | A |
| 9 | Accepted: `waw/local` (D). Clock `2024-03-29T12:00:00.000Z`. `load`, released | Turns at `2024-03-30T02:00:00.000Z`, `2024-03-31T00:00:00.000Z`, `2024-03-31T01:00:00.000Z`, `2024-04-01T01:00:00.000Z` | Calls at the first, third and fourth, none at the second. Their intervals: `2024-03-29T02:00:00.000Z` to `2024-03-30T02:00:00.000Z`; `2024-03-30T02:00:00.000Z` to `2024-03-31T01:00:00.000Z` (23 hours); `2024-03-31T01:00:00.000Z` to `2024-04-01T01:00:00.000Z`. Each `scheduled_for` is the end of its interval | S12, S11 | A |
| 10 | Accepted: `waw/local` (D). Clock `2024-10-25T12:00:00.000Z`. `load`, released | Turns at `2024-10-26T01:00:00.000Z`, `2024-10-27T01:00:00.000Z`, `2024-10-27T02:00:00.000Z`, `2024-10-28T02:00:00.000Z` | Calls at the first, third and fourth, none at the second. Their intervals: `2024-10-25T01:00:00.000Z` to `2024-10-26T01:00:00.000Z`; `2024-10-26T01:00:00.000Z` to `2024-10-27T02:00:00.000Z` (25 hours); `2024-10-27T02:00:00.000Z` to `2024-10-28T02:00:00.000Z` | S12, S11 | A |
| 11 | Accepted: `waw/gap` is `WF(gap, G)`. Clock `2024-03-29T12:00:00.000Z`. `load`, released | Turns at `2024-03-30T01:30:00.000Z`, `2024-03-31T00:30:00.000Z`, `2024-03-31T01:00:00.000Z`, `2024-03-31T01:30:00.000Z`, `2024-04-01T00:30:00.000Z` | Calls at the first, third and fifth only. The third has `scheduled_for: 2024-03-31T01:00:00.000Z` and the interval `2024-03-30T01:30:00.000Z` to `2024-03-31T01:00:00.000Z`; the fifth has the interval `2024-03-31T01:00:00.000Z` to `2024-04-01T00:30:00.000Z` | S12 | A |
| 12 | Accepted: `waw/gap` (G). Clock `2024-10-25T12:00:00.000Z`. `load`, released | Turns at `2024-10-26T00:30:00.000Z`, `2024-10-27T00:30:00.000Z`, `2024-10-27T01:30:00.000Z`, `2024-10-28T01:30:00.000Z` | Calls at the first, second and fourth only. The second has the interval `2024-10-26T00:30:00.000Z` to `2024-10-27T00:30:00.000Z`; the fourth has `2024-10-27T00:30:00.000Z` to `2024-10-28T01:30:00.000Z` | S12 | A |
| 13 | Accepted: `team/b` (H), `team/a` (H), `waw/a` (H), in that order. Clock `2026-12-24T12:30:00.000Z`. `load`, released | Clock to `2026-12-24T13:00:00.000Z`, `turn` | Three calls, in the order `team/a`, `team/b`, `waw/a`, with the entropy 7, 8, 9, each with the interval `2026-12-24T12:00:00.000Z` to `2026-12-24T13:00:00.000Z`. The turn answers `2026-12-24T14:00:00.000Z` | S14, S10 | A |
| 14 | Case 1 after `load`, released | Clock to `2026-12-30T10:00:00.000Z`, `turn` | One call: `scheduled_for: T(30)`, `interval: I(29, 30)`. The file is `I(29, 30)`. The turn answers `T(31)` | S16 | A |
| 15 | Case 6 after its first turn (the mark is `T(25)`) | Clock back to `2026-12-24T12:00:00.000Z`, `turn`; clock to `T(25)`, `turn`; clock to `T(26)`, `turn` | No call in the first two turns, and both answer `T(26)`. One call in the third, `scheduled_for: T(26)`, `interval: I(25, 26)`, with the entropy 8: the source was called twice in all | S17, S10 | A |

Case 16 is removed: it asked for a clock before `1970-01-01T00:00:00.000Z`, and `Timestamp` has no such value. Case 81 shows S18 as an acceptance test.

## 5. What a crash leaves

Every case starts with `team/daily` (D) accepted and a first scheduler that is gone. "The run `X(d)`" is an active run of `team/daily`, created with `RunStore::create_run` and not finished, whose context has `trigger: schedule` with `scheduled_for: T(d)`, `started_by: daemon` and `interval: I(d-1, d)`.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 17 | The file is `I(23, 24)`. No run. Clock `2026-12-25T03:05:00.000Z` | A new scheduler; then `release`, `turn` | After `load`: `next_fire_of` is `T(25)`, no call, the file is `I(23, 24)`. After the turn: one call, `scheduled_for: T(25)`, `interval: I(24, 25)`; the file is `I(24, 25)` | K1, S19, S25 | A |
| 18 | As 17, and FS adds to `active_runs` the address of `team/daily` with the run id `RunId::new(T(25), 7)`, which no folder has | As 17 | As 17. `run_state` was called once, for that address, and `run_context` was not called | K2, S19, S20, S21 | A |
| 19 | The file is `I(23, 24)`. The run `X(25)`. Clock `2026-12-25T03:05:00.000Z` | A new scheduler; then `release`, `turn` | After `load`: the file is `I(24, 25)` and `next_fire_of` is `T(26)`. No call in the turn, which answers `T(26)` | K3, S19, S20 | A |
| 20 | As 19, clock `2026-12-27T10:00:00.000Z` | As 19 | After `load`: the file is `I(24, 25)`. The turn makes one call: `scheduled_for: T(27)`, `interval: I(26, 27)` | K3, S20, S25 | A |
| 21 | The file is `I(24, 25)`. The run `X(25)`. Clock `2026-12-25T03:05:00.000Z` | As 19 | No call. Neither `run_state` nor `run_context` was called. `active_runs` was called once | K4, S19, S21 | A |
| 22 | The file is `I(23, 24)`. Two active runs: one of `team/daily` whose trigger is `manual` and whose interval is `I(24, 25)`, which is what a manual run at that clock has by S36, and one of another accepted workflow `team/other` (D), whose own file is `I(24, 25)`, with `trigger: schedule` and `scheduled_for: T(25)`. Clock as in 19 | As 19 | One call, for `team/daily` with `scheduled_for: T(25)`. No call for `team/other` | S20 | A |
| 23 | The file is `I(22, 23)`. The runs `X(24)` and `X(25)`. Clock as in 19 | A new scheduler | The file is `I(24, 25)`. `next_fire_of` is `T(26)` | S20 | A |
| 24 | Accepted also: `team/current` (D) with the file `I(24, 25)` and one active scheduled run, and `team/paused` (D) with `paused: true`, a file `I(23, 24)` and one active scheduled run. `team/daily` has the file `I(23, 24)` and the run `X(25)`. Clock as in 19 | A new scheduler | `active_runs` was called once. `run_state` was called once and `run_context` was called once, both for `X(25)` | S21, S20 | A |
| 25 | As 19, and FS fails `run_context` | As 19 | One call in the turn, `scheduled_for: T(25)`. Nothing else differs from case 17 | S22 | A |
| 26 | Case 1 after `load`, released. FS fails the next `write_last_interval` | Clock to `T(25)`, `turn`; `turn` again | First turn: one call; the file is still `I(23, 24)`; the turn answers `T(26)`. Second turn: no call; the file is `I(24, 25)` | S23, S13 | A |
| 27 | As 26, but FS fails every `write_last_interval` until the test lifts it after the first turn | Clock to `T(25)`, `turn`; lift; clock to `T(26)`, `turn` | One call in each turn. After the second the file is `I(25, 26)` | S23 | A |

## 6. The start of the daemon

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 28 | As case 17 after `load` | `turn`; `changed(team, daily)`; `turn`; `release`; `release`; `turn` | The first two turns answer `None` and make no call, and FS saw no read between them. `is_released()` is false before and true after the first `release`. The third turn makes one call, `scheduled_for: T(25)` | S24, S15, S25 | A |
| 29 | `team/daily` (D) accepted, the file `I(23, 24)`. Clock `2026-12-27T10:00:00.000Z` | A new scheduler, `release`, `turn` | One call: `scheduled_for: T(27)`, `interval: I(26, 27)`. The file is `I(26, 27)`. The turn answers `T(28)` | S25, S16 | A |
| 30 | Case 1 after `load` (the file `I(23, 24)` was written by it). The scheduler is gone. Clock `2026-12-25T10:00:00.000Z` | A new scheduler, `release`, `turn` | One call: `scheduled_for: T(25)`, `interval: I(24, 25)` | S26, S25 | A |
| 31 | `team/daily` (D) accepted with the file `I(23, 24)`. FS fails `last_interval`. Clock `2026-12-27T10:00:00.000Z` | A new scheduler, `release`, `turn` | No call. The file is `I(26, 27)`. `next_fire_of` is `T(28)` | S27 | A |
| 32 | `team/paused` (D) accepted with `paused: true` and the file `I(20, 21)`. Clock `2026-12-27T10:00:00.000Z` | A new scheduler, `release`, `turn` | `scheduled()` is 0. The file is gone. No call. The paused state is as it was | S28, S30, S46 | A |
| 33 | Case 32 after its turn | Write the paused state `paused: false`; `changed(team, paused)`; `turn` | No call. The file is `I(26, 27)`. `next_fire_of` is `T(28)` | S30, S43 | A |
| 34 | `team/daily` accepted first as D, the file `I(23, 24)`, then accepted as D15. Clock `2026-12-24T18:00:00.000Z` | A new scheduler, `release`, `turn` | One call: `scheduled_for: 2026-12-24T15:00:00.000Z`, the interval `2026-12-23T15:00:00.000Z` to `2026-12-24T15:00:00.000Z` | S29 | A |
| 35 | `waw/gap` (G) accepted, the file `2024-03-29T01:30:00.000Z` to `2024-03-30T01:30:00.000Z`. Clock `2024-03-31T12:00:00.000Z` | A new scheduler, `release`, `turn` | One call: `scheduled_for: 2024-03-31T01:00:00.000Z`, the interval `2024-03-30T01:30:00.000Z` to `2024-03-31T01:00:00.000Z` | S31 | A |
| 36 | Any store. FS fails `active_runs` | `Scheduler::load` | `Err(LoadError::ActiveRuns(_))` | S32 | A |
| 37 | `team/daily` (D) with the file `I(20, 21)` and `waw/local` (D), accepted. FS fails `workflow_names` for `team`. Clock `2026-12-24T12:00:00.000Z` | `load`, `release`, clock to `2026-12-25T02:00:00.000Z`, `turn` | `load` answers `Ok`. `scheduled()` is 1. The file of `team/daily` is `I(20, 21)`. One call, for `waw/local` | S33, S49 | A |
| 38 | `team/daily` (D) accepted, the file `2027-01-01T03:00:00.000Z` to `2027-01-02T03:00:00.000Z`. Clock `2026-12-24T12:00:00.000Z` | A new scheduler, `release`, clock to `T(25)`, `turn` | No call. `next_fire_of` is `2027-01-03T03:00:00.000Z`. The file is as it was | S34 | A |
| 39 | `team/daily` (D) accepted with the file `I(23, 24)`. First the spaces have `team` with schedules off, then with schedules on. Clock `2026-12-27T10:00:00.000Z` | A new scheduler with the first spaces; then another new scheduler with the second spaces, `release`, `turn` | After the first `load` the file is gone. After the second the file is `I(26, 27)`. No call | S28, S26 | A |

## 7. The interval of a manual run

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 40 | `team/daily` (D) accepted | `manual_interval` at `2026-12-25T10:00:00.000Z`, at `T(25)`, and at `2026-12-25T02:59:59.999Z` | `I(24, 25)`, `I(24, 25)`, `I(23, 24)` | S36 | A |
| 41 | `waw/local` (D) accepted | `manual_interval` at `2024-03-31T12:00:00.000Z` | `2024-03-30T02:00:00.000Z` to `2024-03-31T01:00:00.000Z` | S36 | A |
| 42 | Accepted: `team/off` (OFF); `team/paused` (D) with `paused: true`; `quiet/plain` (D) | `manual_interval` for each at `2026-12-25T10:00:00.000Z` | `I(24, 25)` for each | S37 | A |
| 43 | `team/none` (no schedule) accepted | `manual_interval` at `2026-12-25T10:00:00.000Z` | The interval `2026-12-25T10:00:00.000Z` to `2026-12-25T10:00:00.000Z`; `is_empty()` is true | S38 | A |
| 44 | `team/daily` (D) accepted; `team/mars` (MARS) accepted; `team/broken` accepted with the text `not a workflow` | `manual_interval` for the space `nowhere`; for `team/absent`; for `team/broken`; for `team/mars`; for `team/daily` while FS fails `accepted_workflow` | `UnknownSpace`, `NoWorkflow`, `Parse`, `Schedule`, `Read`, each with the names that were asked for | S39 | A |
| 45 | Case 40, with a paused state and a file for `team/daily` | `manual_interval` | FS saw one call, `accepted_workflow`. Every file under the data root is as before | S35 | A |

## 8. Changes while the daemon runs

Every case starts with a scheduler that is loaded and released.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 46 | Case 1 after `load` | `changed(team, daily)` twice; then `turn` | Between the two `changed` calls and the turn FS saw no call. The turn reads the accepted copy once. No call to REC, the file is as before | S40, S41 | A |
| 47 | Case 1 after `load` | `changed` for the space `nowhere` and the workflow `daily`; `turn` | `scheduled()` is 1, the file is as before, no call | S40 | A |
| 48 | No workflow. Clock `2026-12-24T12:00:00.000Z` | Accept `team/new` (D); `changed(team, new)`; `turn` | `scheduled()` is 1. The file is `I(23, 24)`. No call. The turn answers `T(25)` | S41, S45 | A |
| 49 | Case 1 after `load` | Clock to `T(25)`; accept `WF(daily, D and concurrency: {max_runs: 3, on_overlap: queue})`; `changed(team, daily)`; `turn` | One call: `scheduled_for: T(25)`, `interval: I(24, 25)`, `max_runs: 3`, `on_overlap: Queue` | S41, S44, S47 | A |
| 50 | Case 1 after `load` | Clock to `2026-12-24T18:00:00.000Z`; accept `WF(daily, D15)`; `changed`; `turn`; clock to `T(25)`, `turn`; clock to `2026-12-25T15:00:00.000Z`, `turn` | First turn: no call; the file is `2026-12-23T15:00:00.000Z` to `2026-12-24T15:00:00.000Z`; the turn answers `2026-12-25T15:00:00.000Z`. Second turn: no call. Third turn: one call with the interval `2026-12-24T15:00:00.000Z` to `2026-12-25T15:00:00.000Z` | S41 | A |
| 51 | `team/daily` accepted as `WF(daily, H)`. Clock `2026-12-24T11:30:00.000Z`. `load`, released; clock to `2026-12-24T12:00:00.000Z`, `turn` (one call) | Clock to `2026-12-24T12:30:00.000Z`; accept `WF(daily, D)`; `changed`; `turn`; clock to `T(25)`, `turn` | First turn: no call; the file is still `2026-12-24T11:00:00.000Z` to `2026-12-24T12:00:00.000Z`; the turn answers `T(25)`. Second turn: one call, `scheduled_for: T(25)`, `interval: I(24, 25)` | S41 | A |
| 52 | Case 1 after `load` | Clock to `T(25)`; write the paused state `paused: true`; `changed`; `turn` | No call. `scheduled()` is 0. The file is gone. The turn answers `None` | S42, S41, S14 | A |
| 53 | Case 1 after `load` | Write `paused: true`, `changed`, `turn`; clock to `2026-12-26T12:00:00.000Z`; write `paused: false`, `changed`, `turn`; clock to `T(27)`, `turn` | First turn: the file is gone. Second turn: no call; the file is `I(25, 26)`. Third turn: one call, `scheduled_for: T(27)`, `interval: I(26, 27)`. The paused state is the document that the test wrote last | S43, S46 | A |
| 54 | Case 1 after `load`, with a paused state `paused: false` | `WorkflowStore::remove_workflow` for `team/daily`; `changed`; `turn`; clock to `2026-12-26T12:00:00.000Z`; accept `WF(daily, D)` again; `changed`; `turn` | First turn: `scheduled()` is 0, the file is gone, the paused state is still there. Second turn: `scheduled()` is 1, the file is `I(25, 26)`, no call | S45, S46 | A |
| 55 | Case 1 after `load` | Accept `WF(daily, OFF)`; `changed`; `turn`; clock to `2026-12-26T12:00:00.000Z`; accept `WF(daily, D)`; `changed`; `turn` | First turn: `scheduled()` is 0 and the file is gone. Second turn: the file is `I(25, 26)`, no call | S41 | A |
| 56 | Case 1 after `load` | Accept `WF(daily, MARS)`; `changed`; `turn`; clock to `T(25)`, `turn`; accept `WF(daily, D)`; `changed`; `turn` | First turn: `scheduled()` is 0; the file is still `I(23, 24)`. Second turn: no call. Third turn: `scheduled()` is 1; the file is `I(24, 25)`; no call | S41, S50 | A |

## 9. Failures

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 57 | Case 1 after `load`, released. REC answers an error for `team/daily` | Clock to `T(25)`, `turn`; `turn` again; REC answers well again; clock to `T(26)`, `turn` | First turn: one call; the file is still `I(23, 24)`; the turn answers `T(26)`. Second turn: no call. Third turn: one call, `scheduled_for: T(26)`; the file is `I(25, 26)` | S48, S13 | A |
| 58 | Case 57 after its first turn. The scheduler is gone. Clock `2026-12-25T09:00:00.000Z` | A new scheduler, `release`, `turn` | One call: `scheduled_for: T(25)`, `interval: I(24, 25)` | S48 | A |
| 59 | Case 1 after `load`, released. REC answers `Skipped` for `team/daily` | Clock to `T(25)`, `turn`; then a new scheduler at `2026-12-25T09:00:00.000Z`, `release`, `turn` | First turn: one call; the file is `I(24, 25)`. The new scheduler makes no call | S13 | A |
| 60 | Accepted: `team/a`, `team/b`, `team/c`, `team/d` (all H). Clock `2026-12-24T12:30:00.000Z`. `load`, released. REC answers an error for `team/a`. FS fails `accepted_workflow` for `team/c` from now on | `changed(team, c)`; `changed(team, d)`; clock to `2026-12-24T13:00:00.000Z`; `turn` | Calls for `team/a`, `team/b` and `team/d`, none for `team/c`. The files of `team/b` and `team/d` end at `2026-12-24T13:00:00.000Z`; those of `team/a` and `team/c` end at `2026-12-24T12:00:00.000Z`. `scheduled()` is 3 | S49, S50, S48 | A |
| 61 | Accepted: `team/mars` (MARS) with the file `I(20, 21)`; `team/never` with `WF(never, schedule: {cron: "0 0 30 2 *"})`; `team/broken` with the text `not a workflow`; `team/daily` (D). Clock `2026-12-24T12:00:00.000Z` | `load`, `release`, clock to `T(25)`, `turn` | `scheduled()` is 1. One call, for `team/daily`. The file of `team/mars` is `I(20, 21)`; `team/never` and `team/broken` have no file | S50, S49, S8 | A |
| 62 | `team/last` accepted with `WF(last, schedule: {cron: "0 0 1 1 *"})`. Clock `3999-06-01T00:00:00.000Z`. `load`, released | Clock to `4000-01-01T00:00:00.000Z`, `turn` | After `load`, `next_fire_of` is `4000-01-01T00:00:00.000Z`. The turn makes one call, with the interval `3999-01-01T00:00:00.000Z` to `4000-01-01T00:00:00.000Z`, and answers `None`. `next_fire_of` is `None` and `scheduled()` is 1 | S51 | A |
| 63 | A logger that keeps the records. Case 57's first turn; case 59's first turn; case 61's `load` | Read the records | An `error` record that names `team` and `daily` and the fire time for the failed start; an `info` record for the skipped fire time; an `error` record that names `team` and `mars`. No record of any case holds the text of a workflow file | S52 | U |
| 64 | The code of the crate | Read it | It reads no secret, no parameter and no environment variable; the log lines are those of S52 | S52 | R |

## 10. One timer, the real engine, and the rest

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 65 | 100 workflows `team/w000` to `team/w099`, accepted; the workflow number `i` has `schedule: {cron: "<i mod 60> <3 + i div 60> * * *"}`, so `w000` fires at 03:00, `w059` at 03:59, `w060` at 04:00 and `w099` at 04:39. Clock `2026-12-24T12:00:00.000Z`. `load`. With `run`, started with `spawn_local` | (a) Let the task run once (`tokio::task::yield_now`). (b) `release`, then `wait_for_pending(1)`. (c) Clock to `T(25)`, `wait_for_pending(1)`. (d) Clock to `2026-12-25T05:00:00.000Z`, `wait_for_pending(1)` | (a) `pending_sleeps()` is 0 and there is no call. (b) `pending_sleeps()` is 1 and `next_deadline()` is `T(25)`; no call; `scheduled()` is 100. (c) One call, for `w000`; `pending_sleeps()` is 1; `next_deadline()` is `2026-12-25T03:01:00.000Z`. (d) 100 calls in all, one for each workflow; `pending_sleeps()` is 1; `next_deadline()` is `T(26)` | S3, S4, D12 | A |
| 66 | No workflow. Clock `2026-12-24T12:00:00.000Z`. `load`, released. With `run`, started with `spawn_local`; the task has run once | Accept `team/new` (D); `changed(team, new)`; `wait_for_pending(1)` | Before: `pending_sleeps()` is 0. After: `pending_sleeps()` is 1 and `next_deadline()` is `T(25)` | S3, S4, S40 | A |
| 67 | As 66 after it. Abort the task of `run` | Clock to `T(25)`; `turn` | `pending_sleeps()` is 0 after the abort. The turn makes one call, `scheduled_for: T(25)` | S4 | A |
| 68 | `team/daily` (D) accepted, the file `I(23, 24)`. The starter is a real `pero_engine::Engine` over FS, with a launcher that never ends an attempt. Clock `2026-12-25T03:05:00.000Z`. The entropy source gives 7. FS fails the next `write_last_interval` | `load`, `release`, `turn`. Then a new scheduler with REC over the same store, `release`, `turn` | After the first turn: `active_runs` has one run, of `team/daily`, with the run id `RunId::new` of the clock and 7; its context has `trigger: schedule` with `scheduled_for: T(25)`, `started_by: daemon` and `interval: I(24, 25)`; the file is still `I(23, 24)`. After the second `load`: the file is `I(24, 25)`. No call to REC | S57, S19, S20 | A |
| 69 | As 68 without the failing write, and `team/twice` accepted with the file `I(23, 24)`: its text has the schedule D and is one that `pero_workflow::parse` reads and `pero_workflow::check_bytes` refuses, for example `WF` with the step `{id: only, run: "true"}` twice | `load`, `release`, `turn` | `scheduled()` is 2 after `load`. After the turn: one active run, of `team/daily`; the file of `team/daily` is `I(24, 25)`; the file of `team/twice` is still `I(23, 24)` | S57, S48, S49 | A |
| 70 | Two stores in two temporary folders, each with `team/daily` (D) accepted and a scheduler of its own with its own clock and REC. Both at `2026-12-24T12:00:00.000Z`, released | The first clock to `T(25)`; `turn` on both | One call in the first REC, none in the second. The file of the second store is `I(23, 24)` | S1 | A |
| 71 | The entry type | `size_of` | At most 1024 bytes | S56 | U |
| 72 | The code of the crate | Read it | No `Workflow`, no text of a workflow file and no `AcceptedCopy` is a member of any type that the scheduler keeps; `load` drops each before it reads the next | S56 | R |
| 73 | The code of the crate | Read it | No `spawn_local`, `spawn_blocking` or thread; no `Send` bound; time only through `Clock::now` and `Clock::sleep_until`; `Timetable::of` is called only when a workflow is read; every kept moment is a `Timestamp`; a name that `changed` recorded is forgotten only after its take-up completed; no `unwrap`, `expect`, `panic`, print or `unsafe` outside tests | S2, S40, S54, S55, S53, S58 | R |

Case 74 is removed: it was a unit case for an entry without a mark, and case 81 shows the same as an acceptance test.

## 11. Added in iteration 2

The cases that design review 1 asked for (findings 1 and 3), with its values. The bench is that of section 2.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 75 | `team/daily` (D) accepted, the file `I(23, 24)`, and the run `X(25)` of section 5. FS answers `None` from `run_state` for that run, as after a creation that died before the run state was written. Clock `2026-12-25T03:05:00.000Z` | A new scheduler; then `release`, `turn` | After `load`: the file is still `I(23, 24)`, `next_fire_of` is `T(25)`, `run_state` was called once and `run_context` was not called. The turn makes one call: `scheduled_for: T(25)`, `interval: I(24, 25)` | K2, S19, S20, S21 | A |
| 76 | As case 19, and FS fails `run_state` for `X(25)` | As case 19 | After `load`: the file is `I(24, 25)`, `next_fire_of` is `T(26)`, and `run_context` was called once. No call in the turn | S22, S20 | A |
| 77 | Case 1 after `load`, released. REC is told to wait inside `start_scheduled`. Clock `T(25)` | Start turn A with `spawn_local` and wait until REC has its call. Write the paused state `paused: true`; `changed(team, daily)`; start turn B with `spawn_local` and let the runtime run it (`tokio::task::yield_now`). Then let REC go and await both turns | While REC waits: B has not completed, the scheduler has made no call of FS since REC got its call, and the file is still `I(23, 24)`. After REC is let go: A answers `T(26)`, B answers `None`, `scheduled()` is 0, and the file is gone | S4, S13, S14 | A |
| 78 | Case 1 after `load`, released. With `run`, started with `spawn_local`; `wait_for_pending(1)`. REC is told to wait inside `start_scheduled` | Clock to `T(25)`; wait until REC has its call; accept `team/hourly` as `WF(hourly, H)`; `changed(team, hourly)`; let REC go; `wait_for_pending(1)` | One call, for `team/daily`. `scheduled()` is 2. `next_deadline()` is `2026-12-25T04:00:00.000Z` | S4, S14, S40 | A |
| 79 | No workflow. Clock `2026-12-24T12:00:00.000Z`. `load`, not released | Accept `team/new` (D); `changed(team, new)`; `turn`; `release`; `turn` | The first turn answers `None`, and `scheduled()` is still 0. The second turn answers `T(25)`; `scheduled()` is 1; the file is `I(23, 24)`; no call | S24, S40 | A |
| 80 | Case 1 after `load`, released | Clock to `2026-12-25T02:30:00.000Z`; accept `WF(daily, WAW)`; `changed(team, daily)`; `turn` | No call. The file is `2026-12-24T02:00:00.000Z` to `2026-12-25T02:00:00.000Z`. The turn answers `2026-12-26T02:00:00.000Z` | S41 | A |
| 81 | `team/daily` (D) accepted. Clock `1970-01-01T00:00:00.000Z` | `load`; `release`; clock to `1970-01-01T03:00:00.000Z`, `turn`; clock to `1970-01-02T03:00:00.000Z`, `turn`. Also `manual_interval` for `team/daily` at `1970-01-01T01:00:00.000Z` and at `1970-01-01T03:00:00.000Z` | After `load`: `scheduled()` is 1 and `team/daily` has no file. First turn: no call. Second turn: one call, with the interval `1970-01-01T03:00:00.000Z` to `1970-01-02T03:00:00.000Z`. `manual_interval` answers the empty interval `1970-01-01T01:00:00.000Z` to `1970-01-01T01:00:00.000Z`, and the empty interval `1970-01-01T03:00:00.000Z` to `1970-01-01T03:00:00.000Z` | S9, S18, S26, S38 | A |

## 12. Statement to cases

| Statement | Cases |
| --- | --- |
| S1 | 70 |
| S2 | 73 |
| S3 | 65, 66 |
| S4 | 65, 66, 67, 77, 78 |
| S5 | 1, 2, 5 |
| S6 | 2, 3 |
| S7 | 3 |
| S8 | 1, 4, 61 |
| S9 | 6, 7, 8, 81 |
| S10 | 6, 7, 13, 15 |
| S11 | 6, 9, 10 |
| S12 | 9, 10, 11, 12 |
| S13 | 6, 26, 57, 59, 77 |
| S14 | 13, 52, 77, 78 |
| S15 | 6, 28 |
| S16 | 14, 29 |
| S17 | 8, 15 |
| S18 | 81 |
| S19 (K1 to K4) | K1: 17. K2: 18, 75. K3: 19, 20, 68. K4: 21 |
| S20 | 18, 19, 20, 22, 23, 24, 68, 75, 76 |
| S21 | 18, 21, 24, 75 |
| S22 | 25, 76 |
| S23 | 26, 27 |
| S24 | 28, 79 |
| S25 | 17, 20, 28, 29, 30 |
| S26 | 1, 30, 39, 81 |
| S27 | 31 |
| S28 | 32, 39 |
| S29 | 34 |
| S30 | 32, 33 |
| S31 | 35 |
| S32 | 36 |
| S33 | 37 |
| S34 | 38 |
| S35 | 45 |
| S36 | 40, 41 |
| S37 | 42 |
| S38 | 43, 81 |
| S39 | 44 |
| S40 | 46, 47, 66, 73, 78, 79 |
| S41 | 46, 48, 49, 50, 51, 52, 55, 56, 80 |
| S42 | 52 |
| S43 | 33, 53 |
| S44 | 49 |
| S45 | 48, 54 |
| S46 | 32, 53, 54 |
| S47 | 49 |
| S48 | 57, 58, 60, 69 |
| S49 | 37, 60, 61, 69 |
| S50 | 56, 60, 61 |
| S51 | 62 |
| S52 | 63, 64 |
| S53 | 4, 73 |
| S54 | 73 |
| S55 | 73 |
| S56 | 71, 72 |
| S57 | 68, 69 |
| S58 | 73 |

Not covered by a test, with the reason: the variant `ManualIntervalError::Interval`, which cannot be reached (4.4); the `warn` and `info` lines of S52 other than those of case 63, which are read (case 64); the last sentence of S40, a name that a dropped turn leaves for the next one, which cannot happen over `FileStore`, whose calls never give way, and is read with case 73.
