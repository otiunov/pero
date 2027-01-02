# 212-scheduler-recovery: test cases

Design iteration 2. The statement numbers (R, G, KL) are those of `spec.md`. Against iteration 1 the cases 45 and 46 and the unit case U5 are new, section 1 has the paragraph “The history”, and the table of the faults has the rows F9 and F10 and longer lists for F2, F3 and F7. No acceptance case of iteration 1 changed; the unit case U2 is narrowed to the errors other than `Held`, and RD3 has one more sentence. The numbers of the cases are kept, so case 45 stands in section 6 and case 46 in section 2.

Cases 1 to 46 are acceptance tests (kind A), in the new target `tests/acceptance/tests/scheduler_recovery/`. Cases U1 to U5 are unit tests (kind U) in `crates/pero-scheduler/src/`, written by the developer. Cases RD1 to RD3 are checked by reading the code (kind R), by the code reviewer.

Where a general rule of a brief differs from this document, this document wins.

## 1. How the acceptance tests are built

**In process.** Every acceptance case runs in the test process, on `#[tokio::test(flavor = "local")]`. No case starts a `pero` binary, and no case starts a real wrapper: the attempts are those of the stand-in launchers of the kits, which the case ends by hand. The restart of a real daemon process is a test of 300.

**Time.** The clock is the `ManualClock` of the fixture (`fixture.clock`), set with `set`. The waits of the watch pass with `Kit::waits_pass(n)`. Nothing sleeps and nothing depends on how long something takes; a wait for a task is bounded by the watchdog of the harness (`pero_acceptance::within`), which only ends a failing test. T0 is `support::at(0)`, 2026-12-25T03:00:00Z, and `at(s)` is T0 + s seconds.

**Support files.** The target takes five frozen files in unchanged, by path and never as a copy. The module names are fixed by the files themselves: `own.rs` refers to `crate::support`, `crate::adopt_kit`, `crate::cancel_kit` and `crate::bench`.

```rust
#[path = "../engine_core/support.rs"]
#[allow(dead_code)]
mod support;

#[path = "../engine_adopt/kit.rs"]
#[allow(dead_code)]
mod adopt_kit;

#[path = "../engine_cancel/kit.rs"]
#[allow(dead_code)]
mod cancel_kit;

#[path = "../scheduler_schedule/support.rs"]
#[allow(dead_code)]
mod bench;

#[path = "../scheduler_limits/own.rs"]
#[allow(dead_code)]
mod own;
```

The target adds its own files beside `main.rs` for what the five lack: the stage (below), the seed of a scheduled run, the write of a last interval file, and for the cases 3 and 4 a secret provider without secrets and a launcher that starts nothing. The kit of 208 is not taken in: case 37 calls `Engine::resume` itself.

**The stage: a daemon at its start.** Built after the seeds of the case, so that the store value of the case has created none of the runs, as in a new daemon:

1. `limits = own::gate(n, &fixture.spaces)`: a held `Limits` with `max_steps` n. “Gate(n)” in a case names n.
2. `starter = Rc::new(LimitedStarts::new(engine, Rc::clone(&limits)))`, where `engine` is `rig.engine()` on `cancel_kit::Rig` and `kit.engine()` on `adopt_kit::Kit`. Case 45 alone takes another engine on the rig (“The history”, below).
3. `scheduler = Scheduler::load(Rc::clone(&fixture.store), Rc::clone(&fixture.spaces), Rc::clone(&starter), fixture.clock.clone(), bench::Entropy::default().source())`, which the case expects to answer `Ok`.

“The recovery” is `scheduler.recover()` under `within`, which the case expects to answer `Ok` unless it says otherwise. “The report” is its answer, written as a list of address and outcome; an `AdoptError` is named by its variant alone, so `Failed(AdoptError::Held)` stands for `Failed(AdoptError::Held { .. })`. “At the return” means: read after the recovery with nothing else awaited in between. `is_open()` is `limits.is_open()`, `is_released()` is `scheduler.is_released()`, and “`reserve` is refused as `Busy`” is `own::assert_busy(…, &limits, 1)`: `reserve` of `demo/w` with `max_runs` 1 and `Skip`.

Every case stands on the rig, which serves every engine case and whose launcher can be asked to stop. Two kinds stand elsewhere: the cases 22 and 23 on the kit, because the rig has no constructor with a space file, and the cases 3, 4 and 46 on the bench of `scheduler_schedule`, whose store can fail a call and add an address.

**The runs.** The workflow is `w` of the space `demo`. R is the run `RID` of the fixture (`support::rid_ref()`, id `2026-12-25T03-00-00Z_0007`). N is a newer run, `own::second()` (id `…_0008`), and O an older one, `own::run_w(6)` (id `…_0006`). The helpers that end an attempt that was found (`res`, `stop_result`, `open_with`, `waits_pass`, `own::found_ends`) are tied to R. So the run with an open attempt is always R, and “in both orders” is made by giving the other run the id N or the id O: the recovery adopts in the order of the ids (R3).

**The seeds.** Each is built with the kit, as an earlier daemon left it:

- *found running with an open attempt that is alive*: `launcher.alive(&p1())` on the rig (`launcher.script(&p1(), Liveness::Alive)` on the kit), then `seed(body, RunStatus::Running, &[open_with("a", &p1())])`;
- *… that is gone*: the same with `launcher.gone(&p1())`;
- *… whose result is there*: the same seed with no answer scripted for the process, and `res("a", 1, 5, 0)` before the stage;
- *found queued*: `own::seed_queued(&kit, body, &run)`;
- *found running with a step that is ready*: `own::seed_ready(&kit, body, &run)`;
- *found in needs attention*: `seed(body, RunStatus::NeedsAttention, &[lost("a", 5)])`;
- *with a cancel request*: `Rig::seed_requested(body, status, &states, &[50])`;
- *finished with its marker*: `seed(body, RunStatus::Running, &[success("a", 5)])`, then `replace_run_json(&run_state(RunStatus::Success, Some(at(9))))`;
- *a marker without a run*: `seed_with(&new_run, &[], &[])`, then the file `run_json(&run)` is removed;
- *in the space `other`*, which is not configured: the `NewRun` of `adopt_kit::new_run(body)` with `other` as the space of its state and of its context, seeded with `seed_with` and one run state that names `other`. Its address is R with the space `other`, written R′;
- *a scheduled run for T0*: the `NewRun` of `adopt_kit::new_run(body)` whose context has `trigger: Trigger::Schedule { scheduled_for: at(0) }`, `started_by: Actor::Daemon` and the interval of the hour before T0, seeded with `seed_with(&new, &[states], &[run_state(RunStatus::Running, None)])`.

**The schedule.** “The hourly workflow” is the body `bench::H` (`schedule: {cron: "0 * * * *"}`) followed by the steps of the case; the space `demo` of the fixture has the zone UTC and its schedules on, and T0 is a fire time. “The file ends at X” means: before the stage, `WorkflowStore::write_last_interval` on `fixture.files` with a `LastInterval` of `demo/w` whose interval is the hour before X. “A turn” is `scheduler.turn()` under `within`. “No run was created” is `fixture.count("create") == 0`: the fixture counts the runs that were created through its store, and the seeds are not among them.

**Settled, and what is waited for.** By the ruling on the acceptance tests of 211: a settling (`Fixture::settle()`) bounds only what is reached on the thread of the runtime, which for a step, a hook and an `always` command is everything up to the answer of the gate. A launch comes after a lookup on a blocking thread. So a case reads `is_open()`, `steps()`, `pools_of`, stored states and “nothing is launched” after a settling, and the last only where the gate has not admitted the command or the engine asks no gate for it. A case waits for a launch (`Rig::launched_in(&run_id, key)`, `Fixture::seen("start a")`), or for a state that is written after one (`own::run_written(&fixture, status, times)`), by its event under the watchdog.

**The history.** The sentence of the ruling in full: “A launch comes after a lookup on a blocking thread, and the commands of a notification ask the gate only after a read of the run history, which the file store also makes on a blocking thread.” The second half matters here beyond the launches. A close whose notification list for its event is not empty reads the run history before it decides anything, so over the file store the run task gives way there, before the finished state is written, whether or not a notification fires (`spec.md`, KL5 (b)). Which history the engine of a case has:

- `rig.engine()`, the engine of every case on the rig but case 45: `NoHistory`, whose answer is ready at once. A close on it never leaves the thread of the runtime for the history, whatever the workflow says of notifications.
- `kit.engine()`, the cases 22 and 23: the file store of the fixture. Their workflow `TWO_DB` has no `notify` block and the space file `DB1` has no notification default, so the history is not asked.
- Case 45 alone: `rig.engine().with_history(Rc::clone(&rig.history))`. `rig.history` is the recording history of the adopt kit (`adopt_kit::RecHistory`), which passes every query on to the file store of the fixture, as the history of the daemon does, and counts the queries (`asked()`).
- The engine that the target builds over the bench for the cases 3, 4 and 46, with `Engine::new`: `NoHistory`. It adopts no run that exists.

No workflow of a case has a notification list and no space file of a case has a notification default: the texts of the adopt kit that have a `notify` block (`PAIR`, `NOTE`, `NOTE2`, `NOTE_PAR`) and its space file `SPACE_N` are not used. The two cases whose run has hooks, 42 and 44, are runs with a cancel request and take no turn of the schedule.

What no case of this task shows, said plainly. A fire time that was missed beside a run whose last step ended while the daemon was down, in a workflow whose close has a hook to run or a notification list for its event: with `skip` the run of that fire time is not started (KL5), and whether it should be is A8, for the person. No case freezes it, because the answer of the person would change the case. A case on `rig.engine()` could not show it either: over `NoHistory` a workflow with a list gets its run, which is not what the daemon does. Who shows what: case 45 shows the workflow without a hook and without a list, over the file history; 300 shows the same start with a real daemon; the start with a hook or a list is frozen by the task that builds the answer to A8, or by 300 if the answer keeps the default. The runs of the designer and of the design reviewer for it are in `spec.md`, section 17, and in `design-review-1.md`.

“The attempt that was found ends” is `own::found_ends(&kit)`: the result of attempt 1 of `a` of R is written with exit 0, and one wait of the watch passes. Loads are written `{limit, running, waiting}`.

**The workflow texts.** `ONE`, one step `a`, with `max_runs` 1 and `skip` by default (`support`); `SAFE`, the step `a` with `safe_to_restart: true` and a step `b` that needs it, and `HOOKS`, one step with one command each of `on_success`, `on_failure` and `always` (`adopt_kit`); `FAILB`, four steps (`cancel_kit`); `TWO`, `max_runs: 2` and one step, `TWO_DB`, the same with the step in the pool `db`, `QUEUE1`, `max_runs: 1` with `on_overlap: queue`, and `DB1`, the space file with `db = 1` (`own`).

## 2. The call and its answers

| # | Kind | Start | Action | Expected | Checks |
| --- | --- | --- | --- | --- | --- |
| 1 | A | `ONE` accepted; no run; gate(8) | Read `is_open()` and `is_released()`; the recovery; read both, the report and the events of the fixture | False and false before. The report is empty. True and true at the return. No event was recorded by the recovery | R8, R9, R10 |
| 2 | A | `ONE`; R finished with its marker, as `success`; N a marker without a run; gate(8) | The recovery; read the report, `is_open()`, the active runs and the names of the events since the stage | The report is R `Finished(success)`, then N `Leftover`. `is_open()` is true at the return. No run is active. One event, `run success` | R3, R6, R9, R10 |
| 3 | A | The bench at 02:30 with the hourly workflow `h` of `team` accepted; `fs.add_active` of an address of `team/h` that has no marker and no run; an engine over `bench.fs` with the stand-ins of the target; gate(8); `bench.load_over` | Read `fs.count_of("active_runs")`; the recovery; read it again, `fs.count_of("take_run")`, the report, `is_open()` and `is_released()` | 1 before and 2 after: the recovery listed once. One `take_run`. One entry, that address, `NotActive`. Both true | R1, R4, R6, R9 |
| 4 | A | As case 3 without the added address; after the load `fs.fail("active_runs")` | The recovery; read; `fs.lift("active_runs")`; the recovery again; read | `Err(RecoverError::ActiveRuns(_))`; `is_open()` and `is_released()` are false, and `fs.count_of("take_run")` is 0. The second call answers `Ok` with an empty report, and both are true | R2, R12 |
| 5 | A | `ONE`; R found running with an open attempt that is alive; gate(8); the recovery; settle | The recovery again; read the report and `is_open()`; the attempt that was found ends; wait for `run success` | One entry, R `Failed(AdoptError::Held)`. `is_open()` is true. The run ends as `success`: the second call did not disturb it | R12 |
| 46 | A | The bench of case 3 without its added address; `fs.add_active` of three addresses that have no marker and no run and share one run id, `own::run(space, workflow, 5)`, added in this order: `team/h`, `alpha/z`, `team/b`; the engine, the gate and the load as in case 3 | The recovery; read the report, `fs.count_of("take_run")`, `is_open()` and `is_released()` | Three entries, in the order `alpha/z`, `team/b`, `team/h`: the space first, then the workflow. Each is `NotActive`. Three `take_run`. Both true | R3, R9 |

## 3. A run whose adoption failed

| # | Kind | Start | Action | Expected | Checks |
| --- | --- | --- | --- | --- | --- |
| 6 | A | `ONE`; R′ in the space `other`, found running, its step `success`; N found queued; gate(8) | The recovery; read the report, `is_open()`, `is_released()`; wait for the launch of `a` of N; read the active runs | The report is R′ `Failed(AdoptError::UnknownSpace)`, then N `Driven` as `queued`. Both true at the return. `a` of N is launched. The active runs are R′ and N: the marker stays | R7, R8, R9, R13 |
| 7 | A | As case 6 with O in place of N | As case 6 | The report is O `Driven` as `queued`, then R′ `Failed(AdoptError::UnknownSpace)`. `is_open()` is true. `a` of O is launched. The active runs are O and R′ | R7, R9, R13 |
| 8 | A | `ONE`; R found running with an open attempt that is alive; then `run.json` of R is replaced by an empty file; gate(8) | The recovery; read the report, `is_open()`, `is_released()`, the active runs, the questions that the launcher was asked, and `reserve` of `demo/w` with `max_runs` 1 and `Skip` | R `Failed(AdoptError::Read)`. Both true. R is active. The launcher was asked nothing (`all_questions()` is 0). `reserve` is allowed: no limit counts the run | R7, R8, R13, R14, R15 |
| 9 | A | `ONE`; R found running with an open attempt that is alive; then its context file (`fixture.run_files().context_file`) is removed; gate(8) | The recovery; read | R `Failed(AdoptError::NoContext)`. `is_open()` is true. R is active | R7, R13 |
| 10 | A | `ONE` accepted; R seeded with `seed_with` from the `NewRun` of `ONE` whose workflow bytes are `HEAD` and `steps: 7`, whose context names the hash of those bytes and which has no step, with the run state `running`; gate(8) | The recovery; read | R `Failed(AdoptError::Workflow)`. `is_open()` is true. R is active | R7, R13 |
| 11 | A | `FAILB`; R seeded `running` with the step states of `Rig::unusable()`; gate(8) | The recovery; read the report, `is_open()`, the active runs, the stop requests and the questions | R `Failed(AdoptError::StepState)`. `is_open()` is true. R is active. No stop request, no question | R7, R13, R14, R17 |
| 12 | A | `ONE`; R finished with its marker; gate(8); after the stage `fixture.store.fail_write("run success")` | The recovery; read | R `Failed(AdoptError::Write)`. `is_open()` is true. R is active | R7, R13 |
| 13 | A | As case 11 | The recovery; settle; read the number of `run cancelled` events, the active runs and the requests of the stored run state; then `Engine::cancel` of R by `alice` on `starter.engine()`; read the answer, the active runs and `is_open()` | Before the cancel: no `run cancelled`, R is active, and its run state holds no request. The cancel answers `Ok(Cancel::GivenUp(summary))` with the status `cancelled`. No run is active. `is_open()` is true | R17, R18 |

## 4. Finished, still alive, lost

| # | Kind | Start | Action | Expected | Checks |
| --- | --- | --- | --- | --- | --- |
| 14 | A | `ONE`; R found running with an open attempt whose result is there; gate(8) | The recovery; wait for `run success` | The report is R `Driven` as `running`. `a` reads `success`. Nothing was launched. No run is active. `is_open()` is true. The launcher was asked nothing | R31, R5 |
| 15 | A | `ONE`; R found running with an open attempt that is alive; gate(8) | The recovery; settle; read; the attempt that was found ends; wait for `run success`; read | After the settling: `is_open()` is true, `steps()` is `{8, 1, 0}`, nothing is launched, `a` and the run read `running`, R is active. Afterwards no run is active and `steps()` is `{8, 0, 0}` | R32, R10 |
| 16 | A | `ONE`; R found running with an open attempt that is gone; gate(8) | The recovery; wait for `run needs_attention`; read | The run reads `needs_attention` and `a` reads `lost`. Nothing is launched. `is_open()` is true. `reserve` is refused as `Busy`. R is active | R33, R25 |
| 17 | A | `SAFE`; R found running with an open attempt of `a` that is gone; gate(8) | The recovery; wait for the launch of `a` of R; read | The run reads `running`. One launch, `a` of R. The stored state of `a` has two attempts | R34 |

## 5. The gate

| # | Kind | Start | Action | Expected | Checks |
| --- | --- | --- | --- | --- | --- |
| 18 | A | `ONE`; R found running with an open attempt that is alive; N found queued; gate(8) | The recovery; read at the return the report, `is_open()`, `is_released()` and `reserve`; settle; read `is_open()`, the status of N and the launches; the attempt that was found ends; wait for `run success`; read R; wait for the launch of `a` of N; read N and the launches | The report is R `Driven` as `running`, then N `Driven` as `queued`. At the return `is_open()` is false, `is_released()` is true, and `reserve` is refused as `Busy`. After the settling `is_open()` is true, N is `queued` and nothing is launched. Then R is `success`, N is `running`, and the one launch is `a` of N | R3, R5, R10, R20, R21 |
| 19 | A | As case 18 with O in place of N | As case 18 | The report is O `Driven` as `queued`, then R `Driven` as `running`. The rest as case 18, for O | R3, R21 |
| 20 | A | `TWO`; R found running with an open attempt that is alive; N found running with a step that is ready; gate(1) | The recovery; read `is_open()` at the return; settle; read `is_open()`, `steps()`, the launches and the stored steps of N; the attempt that was found ends; wait for the launch of `a` of N; read the launches | Two entries. False at the return, true after the settling. `{1, 1, 1}`. Nothing is launched, and the one step of N reads `waiting`. Then the one launch is `a` of N | R22, R10 |
| 21 | A | As case 20 with O in place of N | As case 20 | As case 20, for O | R22 |
| 22 | A | The kit made with `Kit::with_space_file(DB1)`; `TWO_DB` accepted with `Fixture::accept`; R found running with an open attempt that is alive; N found running with a step that is ready; gate(8) | The recovery; read `is_open()` at the return; settle; read `is_open()`, the pool `db` of `pools_of(demo)`, `steps()` and the launches; the attempt that was found ends; wait for `start a` and settle; read | False at the return, true after the settling. `db` is `{1, 1, 1}` and `steps()` is `{8, 1, 1}`. Nothing is launched. Then the one launch is `a` of N, and `db` is `{1, 1, 0}` | R23 |
| 23 | A | As case 22 with O in place of N | As case 22 | As case 22, for O | R23 |
| 24 | A | `TWO`; N and O each found running with a step that is ready, and no attempt open; gate(1) | The recovery; wait for the launch of `a` of O; settle; read the report, the launches and `steps()` | The report is O, then N, both `Driven` as `running`. The one launch is `a` of O. `{1, 1, 1}` | R3, R24 |
| 25 | A | `ONE`; R found in needs attention; gate(8) | The recovery; read the report and `is_open()`; settle; read `is_open()`, the run, the launches, the events since the stage and `reserve` | R `Driven` as `needs_attention`. False at the return, true after the settling. The run reads `needs_attention`. Nothing is launched and no event was recorded. `reserve` is refused as `Busy` | R35, R25, R10 |

## 6. The schedule

The workflow is the hourly workflow with the step of `ONE`, unless the case names another. Gate(8) everywhere.

| # | Kind | Start | Action | Expected | Checks |
| --- | --- | --- | --- | --- | --- |
| 26 | A | The file ends at T0 − 1 h; no run; the clock at T0 + 5 min | A turn; read; the recovery; a turn; read the active runs | The first turn answers `None`, and no run was created. The report is empty. The second turn answers T0 + 1 h. One run is active, and its context has the trigger `schedule` with `scheduled_for` T0 | R26 |
| 27 | A | As case 26; the scheduler in an `Rc`; `spawn_local` of `Scheduler::run`; settle | Read; the recovery; wait for `start a` and settle; read; abort the task | No run was created before the recovery. Afterwards one run was created and one is active | R26 |
| 28 | A | The file ends at T0 − 1 h; R a scheduled run for T0, found running with an open attempt that is alive; the clock at T0 + 5 min | Read the file; the recovery; a turn; read | After the load the file ends at T0 (210 S20). The turn answers T0 + 1 h. R is the one active run. No run was created | R27 |
| 29 | A | As case 28, with the result of the attempt there in place of a live process | The recovery; wait for `run success`; a turn; read | The turn answers T0 + 1 h. No run is active. Nothing was launched. No run was created | R27, R31 |
| 30 | A | As case 28, with a process that is gone | The recovery; wait for `run needs_attention`; a turn; read | The turn answers T0 + 1 h. R is the one active run and reads `needs_attention`. Nothing was launched. No run was created | R27, R33 |
| 31 | A | The file ends at T0 − 1 h; R a scheduled run for T0 with its step `success`, then finished with its marker; the clock at T0 + 5 min | Read the file; the recovery; a turn; read | After the load the file ends at T0. The report is R `Finished(success)`. The turn answers T0 + 1 h. No run is active. No run was created | R27, R6 |
| 32 | A | The file ends at T0 − 1 h; a marker without a run, made from the scheduled `NewRun` for T0 with the id of R; the clock at T0 + 5 min | Read the file; the recovery; a turn; read the active runs and the file | After the load the file still ends at T0 − 1 h. The report is R `Leftover`. The turn answers T0 + 1 h. One run is active; it is not R, and its context has `scheduled_for` T0. The file ends at T0 | R28 |
| 33 | A | As case 28; then `run.json` of R is replaced by an empty file | The recovery; a turn; read | R `Failed(AdoptError::Read)`. The turn answers T0 + 1 h. R is the one active run. No run was created | R29, R16 |
| 34 | A | The file ends at T0; R a scheduled run for T0, found running with an open attempt that is alive; the clock at T0 + 1 h + 5 min | The recovery and then a turn, with nothing else awaited between the two calls; read | The turn answers T0 + 2 h. R is the one active run. The file ends at T0 + 1 h: the fire time is settled | R30, R20 |
| 35 | A | As case 34 with the hourly workflow of `QUEUE1` | The recovery; a turn; settle; read the active runs, the new run, the launches and the file; the attempt that was found ends; wait for the launch of `a` of the new run; read it | The turn answers T0 + 2 h. Two runs are active; the new one reads `queued`, and nothing is launched. The file ends at T0 + 1 h. Then `a` of the new run is launched and the run reads `running` | R30 |
| 36 | A | As case 34, with the result of the attempt there in place of a live process | The recovery; wait for `run success`; a turn; read | The turn answers T0 + 2 h. One run is active, and its context has `scheduled_for` T0 + 1 h | R30 |
| 45 | A | As case 36, with the engine of the stage `rig.engine().with_history(Rc::clone(&rig.history))` (section 1, “The history”) and the scheduler in an `Rc` | The recovery; then, with nothing awaited in between, `spawn_local` of `Scheduler::run`; wait for `start a` and settle; read the runs that were created, `rig.history.asked()`, R, the active runs, the context of the active run, the launches and `is_open()`; abort the task. The case makes no turn by hand and does not wait for `run success` | One run was created. The history was not asked: `asked()` is 0. R reads `success`. One run is active; it is not R, and its context has the trigger `schedule` with `scheduled_for` T0 + 1 h. The one launch is `a` of that run. `is_open()` is true | R50, R30 |

## 7. What 204 and 208 ask of the recovery

| # | Kind | Start | Action | Expected | Checks |
| --- | --- | --- | --- | --- | --- |
| 37 | A | `ONE`; R found in needs attention; `launcher.gone(&p1())`; the clock at `at(100)`; gate(8) | The recovery; settle; read `is_open()`; `Engine::resume` of R on `starter.engine()`; wait for the launch of `a` of R; read | `is_open()` is true. The resume answers `Ok`. `a` is launched; the run and `a` read `running` | R35 |
| 38 | A | `ONE`; R found in needs attention with the step `a` as `waiting_for_retry`, `retry_at` at `at(5)` and one lost attempt (`lost_attempt(1, 0, 5)`); the clock at `at(100)`; gate(8) | The recovery; settle; read | `is_open()` is true. The run reads `needs_attention` and `a` reads `waiting_for_retry`. Nothing is launched | R36 |
| 39 | A | `ONE`; R seeded with `seed_with` from `new_run(ONE)`, the step state of case 38 and a run state that is `running` with one resume request by `alice` at `at(50)`; the clock at `at(100)`; gate(8) | The recovery; wait for the launch of `a` of R; read | The one launch is `a` of R. The run reads `running` | R37 |
| 40 | A | `ONE`; R found running with an open attempt that is alive, with a cancel request; gate(8) | The recovery; settle; read the report and the stop requests; `stop_result("a", 101)`, `launcher.gone(&p1())` and one wait of the watch; wait for `run cancelled`; read `is_open()` | R `Driven`, and its summary has `cancel_requested: true`. One stop request, for the process of the attempt. The run reads `cancelled`. `is_open()` is true | R38 |
| 41 | A | `ONE`; R found queued with a cancel request and no step state beside it; gate(8) | The recovery; read the report and `is_open()`; wait for `run cancelled`; read | R `Driven` as `queued`. `is_open()` is true at the return. Nothing is launched. No run is active | R39, R10 |
| 42 | A | `ONE` accepted; R′ in the space `other`, made from `new_run(HOOKS)`, its step `success`, its run state `running` with a cancel request (`cancel_kit::requested`); gate(8) | The recovery; wait for `run cancelled`; read | R′ `Driven` as `running`. No run is active. Nothing was launched. `is_open()` is true | R40 |
| 43 | A | `FAILB`; R seeded `running` with a cancel request and the step states of `Rig::unusable()`; gate(8) | The recovery; read | R `Finished(cancelled)`. `is_open()` is true at the return. No run is active | R41, R6, R10 |
| 44 | A | `HOOKS`; R found running with a cancel request; `a` and `on_success.0` read `success`, and `always.0` has an open attempt whose process is alive; the clock at `at(100)`; gate(8) | The recovery; `looked_and_settled`, one wait of the watch, `looked_and_settled`; read the stop requests and the run; `res("always.0", 1, 120, 0)` and one wait of the watch; wait for `run cancelled`; read the stop requests | No stop request, and the run reads `running`. Then the run reads `cancelled`, still with no stop request | R42 |

## 8. Unit tests and reading

| # | Kind | What | Expected | Checks |
| --- | --- | --- | --- | --- |
| U1 | U | The lines of the outcomes `Finished`, `Leftover` and `NotActive` | One line at `info` each, with the run id, the workflow and the space, and for `Finished` the status | R44 |
| U2 | U | The line of a failed adoption, for an `AdoptError` other than `Held` that has a source, such as `Take` with a `StorageError` | One line at `error` with the run id, the workflow, the space, the text of the error and the text of its source; it says that the run keeps its marker and is tried again at the next start | R45 |
| U3 | U | The line at the end | One line at `info` with the number of markers and the number of each outcome; a recovery without a marker logs it with zeros | R46 |
| U4 | U | `RecoverError::ActiveRuns` | Its text is “cannot list the active runs”: lower case at the start, no full stop, no secret. Its source is the `StorageError`. `recover` logs nothing for it | R2, R47 |
| U5 | U | The line of `Failed(AdoptError::Held)`, which a second call meets for a run that the engine holds | One line at `warn` with the run id, the workflow and the space and the words that the engine of this daemon already holds the run. No line at `error`, and no words that the run keeps its marker or is tried again at the next start | R45, R12 |
| RD1 | R | The code between the answer of `Engine::adopt` and `Limits::adopted` | No `await` stands between them; the `StartedRun` is not kept for a later loop | R5 |
| RD2 | R | The code after the last adoption | No `await` stands between the last `adopted` and `Limits::release`, or between the two releases; both are reached on every path that answers `Ok` | R8 |
| RD3 | R | The whole of `recover` | It calls nothing that R11 excludes, spawns nothing, reads no clock, logs nothing for `Driven`, keeps nothing in the scheduler or the gate, and awaits only `active_runs` and `adopt`. The order of the adoptions is a sort that names the three keys of R3, not the list of the store as it came or turned round | R3, R11, R44, R48, R49 |

## 9. Statements and their cases

| Statement | Cases |
| --- | --- |
| R1 | 3 |
| R2 | 4, U4 |
| R3 | 2, 6, 7, 18, 19, 24 for the run id; 46 for the space and the workflow; RD3 |
| R4 | 3, and every case that adopts |
| R5 | 14, 18, RD1 |
| R6 | 2, 3, 31, 43 |
| R7 | 6 to 12 |
| R8 | 1, 6, 8, RD2 |
| R9 | 1, 2, 3, 6, 7, 46 |
| R10 | 1, 2, 15, 18, 20, 25, 41, 43 |
| R11 | RD3; 13 for the cancel; 36 and 45 for the turn (fault F10) |
| R12 | 4, 5, U5 |
| R13 | 6 to 12 |
| R14 | 8, 11 |
| R15 | 8 |
| R16 | 33 |
| R17 | 11, 13 |
| R18 | 13, for the row of the give-up. The other rows are statements of 204 and 208, held by their frozen cases |
| R19 | None: the views are 304’s |
| R20 | 18, 34 |
| R21 | 18, 19 |
| R22 | 20, 21 |
| R23 | 22, 23 |
| R24 | 24 |
| R25 | 16, 25 |
| R26 | 26, 27 |
| R27 | 28 (a), 29 (b), 30 (c), 31 (d) |
| R28 | 32 |
| R29 | 33 |
| R30 | 34, 35, 36, 45 |
| R31 | 14, 29 |
| R32 | 15 |
| R33 | 16, 30 |
| R34 | 17 |
| R35 | 25, 37 |
| R36 | 38 |
| R37 | 39 |
| R38 | 40 |
| R39 | 41 |
| R40 | 42 |
| R41 | 43 |
| R42 | 44 |
| R43 | None: 207 holds it |
| R44 | U1, RD3 |
| R45 | U2, U5 |
| R46 | U3 |
| R47 | U4 |
| R48, R49 | RD3 |
| R50 | 45 |

## 10. Deliberate faults

Each fault was put into the prototype of the designer, one at a time, and the probes of the cases were run against it. “Fails” lists the cases that were seen to fail; a developer or a reviewer who seeds the fault must see at least these fail. In iteration 2 all ten faults were run against probes of all 46 cases, so every list is whole: a case that is not in a list was seen to pass under that fault. For F1 to F8 and the 44 cases of iteration 1 the lists are those that design review 1 saw with an implementation of its own.

| # | The fault | Fails |
| --- | --- | --- |
| F1 | `Limits::adopted` is not called: the `StartedRun` is dropped | 18 to 23, 25, 34 |
| F2 | `Limits::release` is not called | 1 to 25, 27, 35, 37 to 43, 45, 46 |
| F3 | `Scheduler::release` is not called | 1, 3, 4, 6, 8, 18, 19, 26 to 36, 45, 46 |
| F4 | The recovery stops at the first adoption that fails, and then releases | 6 |
| F5 | The addresses are adopted in the order of the list, the newest first | 2, 6, 7, 18, 19, 24 |
| F6 | `Limits::release` is called before the adoptions | 18 to 23, 25, 34 |
| F7 | The daemon cancels a run whose adoption failed: `Engine::cancel` with `Actor::Daemon`, awaited after every error | 5, 6, 7, 10, 11, 12, 13 |
| F8 | The gate and the schedule are released although the list could not be read | 4 |
| F9 | The list of the store is turned round in place of the sort of R3 | 46 |
| F10 | `recover` takes a turn of the schedule itself, after the two releases | 36, 45 |

What the table shows about the cases.

- Under F1, case 22, in which the ready run is the newer one, fails only at the reading of `is_open()` at the return: a probe of it without that reading passed, because the later readings hold by the order of the first polls alone. Case 20 is built in the same way. So that reading is not to be left out of the cases 20 to 23. Case 34 fails under F1 and F6 because its turn comes before any run task was polled.
- Under F4 only a failing run that is older than a good one shows the fault, which is case 6 and not case 7.
- Under F7 both orders fail, case 6 and case 7: the run that is cancelled ends in the first poll of its run task, before the launch of the other run is seen, so its marker is gone whichever of the two is older. Iteration 1 listed case 7 as passing; that was wrong (design review 1, F3).
- F5 and F9 are the two ways to leave the sort out, and no case sees both. The store answers the newest run id first and, for one run id, the space and then the workflow in rising order (`RunRef::list_order`). The list as it came is wrong in the run id and right in the other two keys, so F5 fails the cases with two run ids and passes case 46. The list turned round is right in the run id and wrong in the other two, so F9 passes those cases and fails case 46 alone. A sort by the run id alone that keeps the order of equal ids gives the order of R3 over every store that answers in `list_order`; no case can tell it from R3, and RD3 reads the three keys.
- F10 is the turn that R11 excludes. It comes before the run task of any adopted run was polled, so it skips the fire time that the cases 36 and 45 expect to be started. The other cases of the schedule, 26 to 35, pass under it: the turn inside `recover` decides what their own first turn after the recovery would have decided. So the turn is held by RD3 and by these two cases.

The order of D12 is the assembly’s and not a fault of this crate, so it has no row. Case 45 holds it from the side of the test: it spawns the loop after the recovery. The same start with the loop spawned before the recovery and not polled before it creates no run, with a correct `recover` (a probe of the designer and of design review 1).

Two faults of the order cannot be seen from outside over the file store, because no task is polled inside `recover` (G6): the `StartedRun`s handed to `adopted` in a second loop after the adoptions, and `Scheduler::release` called before the adoptions. They are left to RD1 and RD2.
