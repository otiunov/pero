Verdict: changes requested

# 212-scheduler-recovery: design review 1

Reviewed: `spec.md` and `test-cases.md` of design iteration 1 at 01d4ca0, with `notes.md` and the section “212-scheduler-recovery” of `docs/open-questions.md`. Read against `docs/concept.md`, `CLAUDE.md`, the specification of 211 in full, the parts of the specifications and reviews of 203, 204, 208 and 210 that the row and section 9 name, the row of the task, and the code on main at e30dee5. The specifications of 200 and 207 I did not open: what the design takes from them (G2, R43) I checked in `run.rs` and `adopt.rs`.

In short. The call, its types and its 44 cases are sound: an implementation that I wrote from section 4 and section 5 alone compiles against main, and all 46 probes of the designer pass against it. Five of the eight faults fail exactly the cases that the table names; F2 and F3 fail in addition cases that the designer had no probe for when those faults ran, and F7 fails one case more. Two things block, and both are words in the specification, in the row of 300 and in the text of A8 for the person, with at most one case more. They are about one sentence of the concept: “the most recent missed run of a workflow still fires at startup”. The specification leaves an order to the assembly that decides whether that run is started, and it tells the person too little about which workflows lose it.

## 1. Findings

### F1. P2. The moment at which the loop of `Scheduler::run` is spawned is left free, and it decides whether a missed fire time is started

Where: `spec.md`, section 6, step 5 (“`spawn_local` of `Scheduler::run`, before or after step 4”); section 8, the row of 300 (“The task of Scheduler::run may be spawned before or after recover”); A8 in `docs/open-questions.md` (“A workflow without hooks and notifications gets its missed run in that case, because its run closes before the schedule takes its first turn”); KL5.

Against: concept, “Intervals” (“If the daemon was down at a scheduled moment, the most recent missed run of a workflow still fires at startup”); 210, section 9, the row of 300 (“the adoption of 212 and Scheduler::release, spawn_local of Scheduler::run, then the socket”); G7 of the specification itself.

What is wrong. A loop that is spawned before `recover` and not yet polled stands before the run tasks of the adopted runs in the local queue, so its first turn comes before any of them was polled. A run whose last attempt ended while the daemon was down still counts then as it was found, and with `max_runs` 1 and `skip`, the defaults, the fire time that was missed is skipped and settled. Over the file store `load` and `recover` each complete in one poll (G6), so “spawned before” in the assembly is exactly this order. Shown by a run, with the start of case 36 (the hourly workflow, R a scheduled run for T0 found running with the result of its attempt there, the clock at T0 + 1 h + 5 min) and the loop in place of the turn by hand; the number is the runs created for T0 + 1 h:

| The loop of `Scheduler::run` | `ONE` | `HOOKS` |
| --- | --- | --- |
| spawned after `recover` has returned | 1 | 0 |
| spawned before, and the tasks settled before `recover` (case 27) | 1 | 0 |
| spawned before, not polled before `recover` | 0, and no run is active afterwards | not run |

So the two orders that the row calls equal are not, the sentence of A8 is false in one of them, and the row of 212 loosens what the row of 210 had fixed for 300. No case holds the sentence either: case 36 waits for `run success` and then makes the turn by hand, and the two probes of the designer for KL5 only print.

What resolves it. Fix the order: the loop is spawned only after `recover` has returned. Say it in section 6, step 5, in the row of 300 and in A8, with the reason from G7. The second half of R26 and case 27 can stay as a statement about the held schedule; they are then not an order that the daemon uses. Add one statement to section 5.5 and one case for it: with the loop spawned after the recovery, the workflow without a hook whose run was found with the result of its last attempt gets one run for the missed fire time, with no wait for `run success` in between.

### F2. P2. KL5 and A8 name too few workflows: a notification list is enough, also when no notification fires

Where: `spec.md`, KL5 (“a run whose steps have all ended but which still has a hook or a notification command to run”, “where the same workflow without hooks gets it”); A8 in `docs/open-questions.md` (“which only has a hook or a notification command left to run”); `test-cases.md`, section 1, “Settled, and what is waited for”; `spec.md`, section 9, the last row.

Against: the row of 212, the ruling on the acceptance tests of 211 (“the commands of a notification ask the gate only after a read of the run history, which the file store also makes on a blocking thread”); the code on main: `crates/pero-engine/src/run/close.rs` (a close whose notification list for its event is not empty looks back in the run history before it decides), `crates/pero-state/src/file/history.rs` (`list_runs` hands its pass to a blocking thread).

What is wrong. The close of a run whose workflow or space has a notification list for the event of that close, `recovered` after a success and `failed` after a failure, reads the run history first. The run task gives way there, the first turn of the schedule comes, the run still counts, and the missed fire time is skipped, although no notification fires and no command is left to run. Shown by a run, loop spawned after the recovery, the start of case 36 with the workflow `NOTE` of the adopt kit (one step and a `notify` block, the first run of its workflow):

| The engine of the probe | `ONE` | `NOTE` |
| --- | --- | --- |
| `rig.engine()`, whose history is `NoHistory` | 1 | 1 |
| `rig.engine().with_history(rig.history)`, which passes on to the `FileStore` | 1, the history is not asked | 0: the history is asked once, nothing is launched, and no run is active afterwards |

The daemon has the file history, so the second row is the daemon. With a notification default of the space, which is how the concept expects notifications to be configured (“Only notifications have a space default”), that is every workflow of the space; this last step I took from `notify_commands` by reading and did not run. The cases of 212 cannot meet any of it: every case on the rig builds its engine with `NoHistory`, the two cases on the kit have no notification list, and the two on the bench adopt no run. The sentence of the ruling about the run history is the one text of the row that section 1 of the test cases does not carry.

What resolves it. Say in KL5 and in A8 what holds: a hook of the close, or a notification list for the event of the close, the workflow’s own or the default of its space, whether or not a command runs. The person then decides A8 on its real extent, which is wider than the text of iteration 1. Carry the sentence of the ruling in `test-cases.md`, section 1, and say there which history the engine of the rig and of the kit has. A case over the file history is the choice of the designer: A8 says that no case freezes the start with hooks, and the same reason can hold here.

### F3. P3. The fault table: three rows are short, and the reason in the notes for F7 is wrong

Where: `test-cases.md`, section 10; `notes.md`, “What the probes corrected in the design”, the last entry. Reference: `CLAUDE.md`, “Tests”.

With the faults seeded in my implementation and all probes run: F2 also fails the cases 14 and 15, and case 30 passes; F3 also fails case 30, and 14 and 15 pass; F4 and F5 leave 14, 15 and 30 alone. F7, seeded as the table words it, fails case 7 as well as case 6: the run that is cancelled ends in the first poll of its run task, before the launch of the older run is seen, so the marker is gone in both orders. The pass of case 7 that the designer saw is not reproduced, and the reason given for it does not hold. The rows F2, F3 and F7 and the sentence about the three probes that came later should say so.

### F4. P3. The row of 304 says that a cancel answers a typed error for a space that is not configured

Where: `spec.md`, section 8, the row of 304 (“both answer a typed error, which 304 maps, when its run state or its context is missing or does not read or when its space is not configured”). Against: R18, first row of the table; 204 CA6 and KL7; `crates/pero-engine/src/cancel.rs`, which has no such error.

`Engine::resume` answers `UnknownSpace`; `Engine::cancel` drives such a run and cancels it, and no command reaches the space at all. The row in section 3 of this review drops the clause.

### F5. P3. R19 says of every failed adoption that the views show the run with the status of its run state

Where: `spec.md`, R19. Against: R18, second row (`run.json` does not read).

A run whose run state does not read has no status to show. “As its files read” is enough; what 304 answers for it is 304’s.

### F6. P3. The words of R45 do not fit `AdoptError::Held`

Where: `spec.md`, R45 with R12. At a second call a run that the engine drives is reported as `Failed(Held)`, and its line would say that the run keeps its marker and is tried again at the next start. Only a test makes a second call, so it is for the backlog: one sentence in R12 or R45.

### F7. P3. The second and the third key of R3 have no case

Where: `spec.md`, R3; `test-cases.md`, section 9, the row of R3. No case has two addresses with the same run id, so an order by the run id alone passes every case. One case, or a line in RD3.

## 2. The nine points

1. **The row.** Every text of 203, 204, 207, 208, 210 and 211 is answered, and section 9 points to the right statement for each. I checked the answers statement by statement against 203 (AD1 to AD13, K8, A17), 210 (S13, S19 to S25, S32 and its rows) and 211 (L23 to L31, L54, X9, K4 and its rows), and against `adopt.rs`, `limits.rs`, `start.rs` and `scheduler.rs` on main. The answers for 204 and 208 I checked against the texts of the row and, for the table of R18, against `cancel.rs` and `resume.rs` on main and 204 CA6, KL7 and its row of 304. One answer is wrong in a detail, in the row of 304 (F4). One text is answered in part only: the sentence of the ruling on the acceptance tests of 211 about the read of the run history (F2). The row of 210 for 300 is answered more loosely than it was written (F1).
2. **The concept.** The design holds all three states, and they stay the engine’s: finished (R31, cases 14 and 29), still alive (R32, cases 15 and 28), lost (R33 and R34, cases 16, 17 and 30). `recover` reads the list of the markers once, the second listing of a start, and nothing else; the folders of the runs are read by `Engine::adopt`. No history is read by the recovery. The look-back of F2 belongs to the close of 202 and reads a bounded number of pages of the run list of one workflow.
3. **A1 and A2.** They stand. They are the defaults that 203 (K8, A17), 204 (A3, A4) and 211 (K4) already approved, they are the simplest decision, and they break no rule: the concept says nothing of a run that cannot be taken up, the cost at a start is one line of the log, and “every view shows it as active” is the text of the row itself. A failed adoption is not a way to exceed a limit at every restart. The excess exists once, while processes of that run that were alive at the start still run, and the wrapper ends each at its timeout; a run that nobody drives starts nothing new, so the next start finds only a marker. What the person must know: (a) only the log tells of such a run, with one `error` line at every start; (b) until its processes have ended, `max_steps` and the pools count too little, and at the next fire time a second run of a workflow with `max_runs` 1 can start beside it; (c) a run whose adoption failed for a passing reason, such as one failed call of the store, is whole on disk and still stays undriven, its later steps never start, until the next start of the daemon or a cancel by a person; (d) under A2 a run whose run state or context is missing or damaged is ended by nothing: its marker stays until a person repairs the file or removes the marker by hand in the data root, and `pero prune` does not touch it.
4. **A8 and KL5.** Right against 210 and 211: it is S13 and the rule of `reserve` with nothing bent, and case 34 holds it. Against the concept it keeps the letter of “An extra run waits or is skipped”, because a run that is closing is still in progress. In effect it takes back “the most recent missed run still fires at startup” for a run that was in flight when the daemon stopped, in every workflow with a hook or a notification list, and that is wider than the text says (F2). It was right to put it to the person. The default may stand for this task, because the other choice is a task of its own, once F1 and F2 are resolved.
5. **The order at the start.** No command and no fire time reaches the engine before an adopted run is counted: at the return of `recover` every run is awaited or has its bound reservation, `reserve` counts both on a held gate (case 18 and fault F1), a turn before the release answers `None` (case 26), and a turn right after it is measured against what was found (case 34). “The socket does not wait for `is_open`” is sound over the file store: the gate opens in the first polls of the run tasks, which need no event from outside, and until then requests wait in their order (211 L26). The one order that is not sound is the one of F1.
6. **The interface.** The bound holds against main: my implementation compiles with the signature of 4.2, and clippy with warnings denied is clean on it. It forces nothing awkward: the store type of the scheduler and of the engine must be one type, which the assembly and the fixtures have, and an engine with another history still has `recover`. Nothing is public that need not be; `store` and `starter` of `Scheduler` become `pub(crate)`. `RecoverError` is as the Errors decision asks and has the text of its twin `LoadError::ActiveRuns`.
7. **The test cases.** Each of the 44 cases can be written from the document: each has a probe that passes against an implementation that was written without the prototype of the designer. The five frozen files build together in one target under the five module names, with no clash. Every behaviour statement has a case, a unit case or a reading, with the gaps of F1 (the sentence of A8) and F7. Every fault fails at least the cases that its row names (F3).
8. **Size.** It fits one pull request that a reviewer reads in one session: my implementation is one file of about 160 lines with the three types, the log lines and the switches of the faults, beside one error and one acceptance target of 44 cases that share one stage.
9. **Rows.** Section 3. They are drafts: nothing is copied from this review.

## 3. Rows for the board

Changes are requested, so the main session copies none of these. The approving review repeats them, changed where iteration 2 changes the design. Each is one paragraph in board form.

### 300

“From 212 design 2: the recovery is one call, Scheduler::recover, on the Scheduler whose starter is the LimitedStarts of 211. The engine and the scheduler are built over the same Rc of the file store. The order at the start is: the gate and the LimitedStarts around the engine, the first pass of 222, Scheduler::load, Scheduler::changed for what the first pass removed, then Scheduler::recover, awaited to its end exactly once, then spawn_local of Scheduler::run, then the socket. The loop of Scheduler::run is spawned only after recover has returned, as the row of 210 orders: a loop that is spawned between load and recover takes its first turn before the run task of any adopted run was polled, and with max_runs 1 and on_overlap skip a fire time that was missed is then skipped beside a run whose last step had ended while the daemon was down. No command is served before recover has returned, and the socket is opened without waiting for Limits::is_open. An error of recover, which means that the list of the markers could not be read, ends the start with the exit code 1 like an error of load; an Ok whose report holds failed adoptions does not. Nothing else in the daemon calls Engine::adopt, Limits::adopted, Limits::release or Scheduler::release. The acceptance tests of 300 show a real daemon process that is stopped while a step runs and started again: the step is not started a second time and its run ends; a step that ended while the daemon was down; a step whose wrapper was killed meanwhile, with and without safe_to_restart; the error line in the log for a run whose adoption failed; and a fire time that passed while the daemon was down beside a run whose last step ended meanwhile, in a workflow without a hook and without a notification list of its own or of its space: the run of that fire time is started. The same start with a hook or a notification list is not frozen while A8 of 212 waits for the person.”

### 304

“From 212 design 2: no command takes part in the recovery, and the socket serves commands only after Scheduler::recover has returned, so a command never meets a run that is being adopted at the start. A run whose adoption failed keeps its marker, is held by no engine and is known to no gate; the views show it as its files read, and no answer says that it was not adopted. run_cancel and run_resume of such a run go to Engine::cancel and Engine::resume as for every run: a cancel gives the run up when its workflow copy or its step states are unusable, and both answer a typed error, which 304 maps, when its run state or its context is missing or does not read. A run of a space that is not configured is reached by no command (204 KL7). Limits::reserve counts every adopted run from the return of recover on, also while Limits::is_open is still false, so run_start and run_rerun need no wait for the gate. A resume of a run that was found in needs attention answers NotAtRest only while the run task of its adoption still watches an attempt or runs its attention close (208 RC6). daemon_status has no member for runs that were not adopted.”

### 212, for the acceptance test author

“From 212 design 2: the target tests/acceptance/tests/scheduler_recovery takes the five frozen support files in by path and unchanged, under the module names support, adopt_kit, cancel_kit, bench and own; they build together in one target with no clash of names, shown by a run. Every case is in process on the local test flavor with the ManualClock of the fixture, and none starts the pero binary or a real wrapper. The engine of the rig has NoHistory and the engine of the kit has the file store as its history. What a case reads at the return it reads with nothing awaited after recover, and the reading of is_open at the return is not left out of the cases 20 to 23. A launch, and a state that is written after one, is waited for by its event under the watchdog and never read after a settling alone.”

### 212, for the developer

“From 212 design 2: recover is one function in crates/pero-scheduler/src/recover.rs with the names of the specification, sections 4.2 to 4.4; RecoverError stands in error.rs. The fields store and starter of Scheduler become pub(crate) or get two accessors, and nothing else of scheduler.rs, limits.rs or start.rs changes. No await stands between the answer of Engine::adopt and Limits::adopted, between the last adopted and Limits::release, or between the two releases, and a list that cannot be read releases nothing. Nobody has run the unit cases U1 to U4 or the wording of the log lines, and nothing ran on Linux. An implementation of the design reviewer with this shape passed clippy with warnings denied, the 38 unit tests of the crate and the frozen targets scheduler_limits and scheduler_schedule.”

### 212, for the code reviewer

“From 212 design 2: RD1 to RD3 are held by reading alone, because two faults of the order cannot be seen over the file store: the StartedRuns handed to Limits::adopted in a second loop after the adoptions, and Scheduler::release called before the adoptions. The faults F1 to F8 of test-cases.md, section 10, are seeded one at a time; beside the cases that the table of design 1 names, design review 1 saw F2 fail the cases 14 and 15, F3 fail case 30 and F7 fail case 7. The log lines hold no secret value, and the line of a failed adoption names every source of the AdoptError.”

### For the follow-up list, not a row

“Of the unit tests that the code review of 210 left for 211 and 212, 212 takes none: the findings 3, 5 and 6 are about the schedule and not about the recovery, and stay on the list for the backlog.” Confirmed against `tasks/210-scheduler-schedule/code-review-1.md`: the three are about the paused state, a write that waits, and the log and the order of the take-ups.

### No other row

The failure test of the service setup stays with the task of `pero install`, as the specification says. I did not read the board, so I cannot say whether that row already names it.

## 4. What I ran, and what I only read

Everything ran on macOS, offline and locked, in a scratch copy of the tracked files under `target/dr1-212/` with its own build folder. Nothing ran on Linux. No target that starts a real wrapper was started, and the `pero` binary was never started.

- **My own implementation** of section 4 and section 5, written before I read the prototype of the designer: `recover.rs`, `RecoverError` in `error.rs`, the two fields `pub(crate)`. It compiles against the merged `Scheduler`, `LimitedStarts`, `Limits` and `Engine`.
- `cargo test -p pero-scheduler`: 38 pass.
- `cargo clippy -p pero-scheduler --all-targets -- -D warnings`: clean.
- The frozen targets with it: `scheduler_limits` 96 pass, `scheduler_schedule` 78 pass.
- **The probe target of the designer**, copied as it stands, against my implementation: all 46 pass. The prototype of the designer names the outcome type `Outcome` and defines `RecoverError` in `recover.rs`; the probes ran through an alias, and the names of 4.3 and 4.4 are compiled by my implementation.
- **Eleven probes of my own** in that target, 57 tests in the last run, all passing: two that print the events of the cases 6 and 7, seven for the order of F1 and two for the history of F2. Their numbers are in the two tables of section 1.
- **The eight faults**, each switched on in my implementation and run against all probes:

  | Fault | Cases that failed | Against the table |
  | --- | --- | --- |
  | F1 | 18 to 23, 25, 34 | the same |
  | F2 | 1 to 25, 27, 35, 37 to 43 | the table, and 14 and 15 |
  | F3 | 1, 3, 4, 6, 8, 18, 19, 26 to 36 | the table, and 30 |
  | F4 | 6 | the same |
  | F5 | 2, 6, 7, 18, 19, 24 | the same |
  | F6 | 18 to 23, 25, 34 | the same |
  | F7 | 5, 6, 7, 10, 11, 12, 13 | the table, and 7 |
  | F8 | 4 | the same |

  Under F3 the two probes of the designer for KL5 fail as well, by the watchdog.
- **The question of F7** is settled by these runs: with `Engine::cancel` as `Actor::Daemon` awaited after every error, both case 6 and case 7 fail.

Only read: the concept, `docs/later.md` for section 15, the specifications and reviews named at the top, `crates/pero-scheduler/src/`, `crates/pero-engine/src/engine.rs`, `run.rs` in the part of the run task, `run/close.rs`, `notify.rs`, `cancel.rs`, `resume.rs`, `adopt.rs`, `crates/pero-state/src/file/history.rs` and `blocking.rs`, the five frozen support files, and the output of the designer’s run of F7.

## 5. What nobody has verified

- Anything on Linux, by the designer or by me.
- The unit cases U1 to U4 and the wording of the log lines: my implementation writes the lines, and no test reads them.
- A store that gives way inside its calls (KL6, KL7), and the two faults of the order that cannot be seen over the file store.
- The order of F1 in a real assembly, a real daemon process and a real wrapper: 300 does not exist yet, and my probes stand for it in process.
- F2 with a notification default of the space and with a close that failed: both follow from `notify_commands` and `close.rs` by reading.
- How the designer seeded F7 when case 7 passed.
- `cargo fmt`, `scripts/check.sh` and the whole acceptance crate on a prototype; a recovery with more than three markers; the numbers of section 16 of the specification.

## 6. Left on disk

Under `target/`, which git ignores; neither can be removed without `rm`:

- `target/dr1-212/tree/`: the scratch copy with my implementation and probes;
- `target/dr1-212/out/`: the outputs of the runs.

The build folder `target/dr1-212/build/` was cleared with `cargo clean` and is gone. The scratch of the designer under `target/design1-212/` is as I found it. `~/.pero` did not exist at the start and does not exist at the end, and `pgrep` finds no process of a wrapper.

## 7. Slips and refused commands

No command was refused. One slip against the command rules: I read one output file under `target/dr1-212/out/` once with `grep` and not with the Read tool; nothing followed from it.
