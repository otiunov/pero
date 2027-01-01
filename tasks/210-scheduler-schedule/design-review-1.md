Verdict: changes requested

# 210-scheduler-schedule: design review 1

Reviewed at commit e348ea0: `spec.md` (S1 to S58, K1 to K13, D1 to D18), `test-cases.md` (74 cases), `notes.md`, and the section `## 210-scheduler-schedule` of `docs/open-questions.md` (A1 to A11). The designer built nothing, so this review built a prototype of the whole of sections 4 and 5 under `target/dr1-210/`, wrote the 66 acceptance cases against it from `test-cases.md` alone, and seeded 30 faults into it. What was run is in “What was run”.

In short. The design is sound: one rule for a due run, one timer, no workflow kept, and the seams for 211 and 212 hold. Section 4 compiles against main as written. All 66 acceptance cases pass on macOS and on Linux, so every expected fire time, interval and file value in `test-cases.md` is right, the summer gap and the repeated hour included. Each of the six faults the main session named is caught by a case. Three things block, and each is resolved by words in the specification and a handful of cases, with no change of structure:

- Finding 1 (P1): one crash window inside `create_run` loses a scheduled run silently.
- Finding 2 (P2): `ManualIntervalError` as written fails the linter of `scripts/check.sh`.
- Finding 3 (P2): seven behaviour statements have no case that can fail; six seeded faults pass all 66 cases.

Eleven P3 findings follow for the backlog.

## Findings

### 1. P1. A creation that was interrupted after the context was written loses the scheduled run

Specification: S19 row K2, S20, S22, D3, D4, A2 (“A run is never lost”). Concept, “Intervals and memory between runs”: “If the daemon was down at a scheduled moment, the most recent missed run of a workflow still fires at startup”. 110: N5, K1, D11.

`create_run` works in this order (110 N5): the marker, the workflow copy, the context, one state file per step, and the run state last, which is what makes the run exist. A death after the context and before the run state leaves a marker and a context with `trigger: schedule` and `scheduled_for: F`, and no run. Row K2 covers only the part of that window in which `run_context` answers `None`. In the rest of it S20 reads the context, raises the mark to `F` and writes the file. The adoption then gets `Take::Leftover` from `take_run`, which removes the marker (110 K1), and after `release` nothing is due. The run of `F` never existed and is never started, and neither the disk nor the log says so. The window is one file write per step wide.

Shown by the prototype on macOS and on Linux (probe `context-without-run`): the file is `I(23, 24)`, a run is created for `T(25)` and its run state is taken away, the clock is `2026-12-25T03:05:00.000Z`. After `load` the file is `I(24, 25)`; `take_run` answers `Leftover`; after `release` and a turn there is no call.

Resolved by:

- S20 counts a context only for a run that exists: one whose `RunStore::run_state` does not answer `Ok(None)`. That is one more small read per active run of a workflow whose mark is behind.
- Row K2 reads “a marker whose run does not exist: `run_state` answers `None`”, and S22 says what an `Err` of `run_state` does. The file is there and damaged (110, note for 212), so the run existed: counting it is the reading that never starts a run twice.
- S21 and the cases 18 and 24 get their call counts from the new order of the two reads.
- One new case: the run `X(25)`, with FS told to answer `None` from `run_state` for it. After `load` the file is still `I(23, 24)` and `next_fire_of` is `T(25)`; the turn after `release` makes one call, `scheduled_for: T(25)`, `interval: I(24, 25)`.

With this remedy in the prototype the probe passes, and of the 66 cases only case 18 changes (its count of `run_context` calls).

### 2. P2. `ManualIntervalError` as written does not pass the linter

Specification: 4.3, 4.4. `CLAUDE.md`, “Commands” (`cargo clippy --workspace --all-targets -- -D warnings`), and “Errors”.

The variant `Read { space, workflow, source: ReadWorkflowError }` makes the enum at least 136 bytes. `clippy::result_large_err` has its limit at 128 bytes, so `manual_interval` fails the check with the interface exactly as section 4.4 gives it. Shown: `cargo clippy -p pero-scheduler --lib -- -D warnings` on the prototype ends with exit code 101 on that lint, and with exit code 0 once the source is boxed. Nothing else of section 4 trips a lint.

Resolved by one of two lines in 4.4, and the specification must say which, because the acceptance tests are written against this type before the developer meets the lint: `source: Box<ReadWorkflowError>`, which is what `pero_engine::StartRunError` does with the same source; or the sentence that the developer puts `#[expect(clippy::result_large_err, reason = "...")]` on `manual_interval`, as `pero-state` does once.

### 3. P2. Seven statements have no case that can fail

Specification: S4, S9, S10, S14, S18, S20, S24, S38, S41; `test-cases.md`, sections 2, 4, 5, 6, 8 and 11. Role file: the test cases cover every behaviour statement.

Six of the seeded faults pass all 66 acceptance cases. Each row below names the statement, the fault that nothing catches, and a case that catches it. Every case in the last column was written in process as a probe and passes against the design as specified.

| Statement | Fault that no case catches | Case to add or change |
| --- | --- | --- |
| S4, “turns of one scheduler never overlap” | No lock: a second turn runs while the first waits in `start_scheduled` | REC gets one more order in section 2 of the bench: wait inside `start_scheduled` until the case lets it go. Case 1 after `load`, released, clock `T(25)`. Turn A is started with `spawn_local` and waits in REC. Write `paused: true`, `changed(team, daily)`, start turn B. Expected: B does not complete and FS sees no call; the file is still `I(23, 24)` (this also pins the order of S13 directly). Let REC go: A answers `T(26)`, B answers `None`, `scheduled()` is 0, the file is gone |
| S4, “a call that came while the turn was in flight counts”; S14, last sentence | A wake that finds nobody waiting is lost | With `run` and the waiting REC: clock to `T(25)`; when REC has its call, accept `team/hourly` (H), `changed(team, hourly)`, let REC go, `wait_for_pending(1)`. Expected: `next_deadline()` is `2026-12-25T04:00:00.000Z`, not `T(26)` |
| S24, “the calls of `changed` are kept and taken up by the first turn after `release`” | What was named while the schedule is held is forgotten | No workflow, clock `2026-12-24T12:00:00.000Z`, `load`. Accept `team/new` (D), `changed(team, new)`, `turn` (answers `None`), `release`, `turn`. Expected: the second turn answers `T(25)` and `scheduled()` is 1 |
| S41, third row, for `timezone` | A new version that differs in `timezone` only is taken for the same schedule | Case 1 after `load`, released. Clock to `2026-12-25T02:30:00.000Z`; accept `WF(daily, WAW)`; `changed`; `turn`. Expected: no call; the file is `2026-12-24T02:00:00.000Z` to `2026-12-25T02:00:00.000Z`; the turn answers `2026-12-26T02:00:00.000Z` |
| S10, “and never otherwise” | The entropy source is asked in a turn that starts nothing | Case 15 names the entropy of its one call: 8. Or case 7 adds “the entropy source was not asked” |
| S20, only `Trigger::Schedule` counts | The interval end of a manual run raises the mark | Case 22 names the interval of its manual run: `I(24, 25)`, which is what a manual run at that clock has by D14 |
| S18; S9, “has no mark”; S38, second half | None was seeded. Cases 16 and 74 are kind U, and case 16 cannot be built as written: `Timestamp` has no value before `1970-01-01T00:00:00.000Z` | One acceptance case in place of 16 and 74. `team/daily` (D), clock `1970-01-01T00:00:00.000Z`, `load`: `scheduled()` is 1 and there is no file. Released; clock to `1970-01-01T03:00:00.000Z`, `turn`: no call. Clock to `1970-01-02T03:00:00.000Z`, `turn`: one call with the interval `1970-01-01T03:00:00.000Z` to `1970-01-02T03:00:00.000Z`. `manual_interval` at `1970-01-01T01:00:00.000Z` and at `1970-01-01T03:00:00.000Z` answers the empty interval at that moment |

The last paragraph of `test-cases.md`, section 11, says that the second half of S38 “needs a clock before 1970”. It does not: `manual_interval` takes `now` as an argument, and the row above shows it.

### P3, for the backlog

4. **P3. K5 is wider than “narrow”, and S23 does not say when the retry comes.** Specification S23, K5, A2, section 15. A failed write is tried again “in every later turn”, and with `run` the next turn comes at the next fire time of any workflow or the next `changed`. For a lone daily workflow that is a day: shown by the probe `retry-moment`, where at `2026-12-26T02:59:59.000Z` the file is still `I(23, 24)` and the one sleep ends at `T(26)`. A restart in that day, after the run finished, starts the fire time a second time (probe `k5`). Resolved by saying the width in K5 and in A2, or by letting a write that waits ask for an earlier pass through the same one sleep.
5. **P3. A limit that section 13 does not list: a first file that could not be written.** S26, S41 first row, S23. When the baseline write fails and the daemon is then down at the next fire time, the next start finds no file, takes the workflow as one that is owed nothing, and the missed run is not started (probe `baseline-write-fails-then-restart`). It is the mirror of K5. Resolved by one line in section 13.
6. **P3. A limit that section 13 does not list: the file of a workflow that the first pass of a start removed.** D5, D6, S28, S45; 111 D9. `load` looks only at `workflow_names`, and nobody can call `changed` before there is a scheduler, so the file of a workflow that the reload at a start removed stays. When the workflow returns during another downtime, the old file makes one run due at that start, against D5 (probe `removed-while-down-returns`). Resolved in the note for 300: after `load` the assembly calls `changed` for every workflow that the first pass removed. The row for 300 below carries it.
7. **P3. The note for 222 cannot be kept as worded.** Section 9, “222”. 222 lives in `pero-preflight`, which depends neither on `pero-scheduler` nor on `pero-engine`, and should not start to. Resolved by wording: 222 hands the names to a callback or returns them, and the assembly calls `changed`. The row for 222 below carries it.
8. **P3. “The line of 134, section 10, … is replaced by this.”** Section 9, “222”; `docs/open-questions.md`, the line on the note of 134. 210 replaces nothing in a merged specification. The ruling already exists: 134 design review 1, finding 4, and 023, section 12, the notes for 210, point 1 (“The periodic check of file dates is built by 222, not by 210”). Resolved by citing those two. `notes.md` does not list 023 among the notes it answered; its points 2 and 3 for 210 are kept by S5, which reads only the accepted copy.
9. **P3. The follow-up `1NN-api-stub-manual-interval` contradicts 159 and is not needed.** Section 9, “The stub of 159”; section 10; A6; the line on tasks that follow in `docs/open-questions.md`. 159 D6 decides that the stub “has no scheduler: it evaluates no cron expression and looks no time zone up”, gives the empty interval to every manual run “and says so”, and leaves one door open: “a later task may add a way for a seed to state an interval”. 154 holds the same (“there is no scheduler”). The stub is a stand-in for the clients, which show the interval they are given. The proposed task would reverse a merged decision and change frozen tests of 159 for no gain. Resolved by dropping it from all four places.
10. **P3. The difference between D7 and K8 is an accident of the mechanism.** D7, S29, K8, A4, case 34. The file does not say under which schedule it was written, so the same change starts nothing while the daemon runs and may start one run when it is found at a start. Case 34 pins such a run for `2026-12-24T15:00:00.000Z`, a moment at which the daemon may well have been up under the old schedule. A rule that holds both ways needs no contract change: at `load`, when the interval on file is not `timetable.last_interval(end of the file)` of the schedule in force, the schedule changed, and the third row of S41 applies. The default as designed is acceptable because K8 states it; it goes to the person with A4.
11. **P3. The note for 304 prescribes `internal` for a schedule whose zone is unknown.** Section 9, “304”; A8. That state is one the user repairs, and which answer of the API fits is 304's to decide. Resolved by leaving the mapping of `Read`, `Parse` and `Schedule` to 304.
12. **P3. A name can be lost with a dropped turn.** S4, S14, S40. S4 promises that dropping the future of `turn` leaves the scheduler usable. A turn that has taken the names out and is dropped before it took them up loses them. With `FileStore` a turn never gives way, so this cannot happen today. Resolved by one sentence: a name is forgotten only when its take-up completed.
13. **P3. A passing read failure takes a workflow, or a whole space, off the schedule until a restart.** S33, S50, K6. K6 lists the workflow; the space of S33 is not in section 13, although one failed `workflow_names` at a start leaves a space without a schedule behind one `error` line, while a failed `active_runs` ends the start (S32). Resolved by listing S33 in section 13, or by keeping the name for the next turn so that the cause can pass.
14. **P3. Two references name the wrong statement.** D10 and A8 cite 102 R1 for “it never falls back to UTC”. That rule is 102 R2.

## The questions of the main session

1. **Does it build.** Yes, as written, with the one lint of finding 2. `cargo build -p pero-scheduler` passed on the first try against main: the generics, `Rc`, no `Send` bound, `async fn` in the trait, and `impl StartRuns for Engine<S, P, L, G, H, C>` with the bounds of 4.1. On main the engine has `Engine::start_run(&self, start: RunStart) -> Result<StartedRun, StartRunError>`, `RunStart::scheduled(space, workflow, scheduled_for, interval, entropy)` and `StartedRun::run_ref()`; dropping the `StartedRun` lets the run go on. The wake: `tokio` 1.55.1 with only `sync` and `macros` gives `Notify`, the async `Mutex` and `select!`, shown by a package of its own whose feature tree has no `rt`. `ManualClock` drives `run` with no real waiting (cases 65 to 67 and three probes). Dependencies: `log`, `pero-config`, `pero-contracts`, `pero-engine`, `pero-state`, `pero-workflow`, `thiserror`, `tokio`, all in `[workspace.dependencies]`; none is new.
2. **The crash windows.** “Run first, file second” (A2) is right against the concept and is not a question for the person: the other order loses the run of a daemon that died at the scheduled moment, which the concept promises. The windows:
   - Before the marker: nothing is left, and the run is started at the next start (K1).
   - Marker without a context: K2 as written, one run.
   - Context without a run state: the run is lost. This is finding 1.
   - Run created, file not written: K3 repairs it, provided `load` completes before the first adoption.
   - Run created, ran and finished before the file was written: with `FileStore` there is no point between `start_scheduled` and the write at which another task runs, so this arises only through a failed write. That is K5, a second start of the same fire time, and its width is finding 4.
   - Failed first write and a downtime: the mirror, finding 5.
   - Two daemons never exist, and nothing in the design needs them to.
3. **The fire times.** No acceptance case has a wrong value: 66 of 66 on macOS and on Linux (tzdata 2026f), cases 9 to 12, 35 and 41 for the gap and the repeated hour, case 61 for `0 0 30 2 *` (no entry, no file), case 62 for the last fire time of the range. The one defective case is 16 (kind U), which cannot be built (finding 3).
4. **The missed run.** The four sentences of the concept are kept: S25 with S16 for the missed run, S36 for the manual run, S42 and S46 for the pause, S6 for `enabled`, the pause and the space default (it is `ScheduleStatus::new`). A3 agrees with the concept, which promises the missed run for a daemon that “was down at a scheduled moment” and not for a workflow that was off the schedule; it remains a product choice for the person. Removing the file does not lose the missed run of a workflow that was paused for a minute across a restart: the resume writes the baseline again, and a fire time that passed while the workflow was paused is owed nothing (probe `pause-resume-across-restart`). The exceptions are the milliseconds of K7 and finding 5. A4 is coherent as stated but is an accident of the mechanism (finding 10).
5. **Who writes what.** The scheduler writes the last interval file only with `write_last_interval` and removes it only with `remove_last_interval`; it never writes a paused state (S46; cases 32, 53, 54). 221 also removes the file, inside the same daemon. On one thread a turn over `FileStore` never gives way, so a handler cannot run inside it. With a store that did give way the races are benign: a pause that lands during a turn is taken up by the next one, and a file written after a delete is removed at the next `changed`.
6. **`changed`.** The seam holds for 222, 300 and 304. A call that comes after an `await` is the same as a command that arrived a moment later. A forgotten call lasts until the next start of the daemon: a paused workflow would go on running. So the tests of 300 must show, for each command and for a reload, that the schedule follows without a restart; the row for 300 says so. 222 cannot make the call itself (finding 7). The notes of 111 (section 12, and design review 1, finding 9), 131, 134, 016 (section 11), 102 (section 10, A13) and 110 (section 12) are answered. No merged specification is changed by the word of 210 (finding 8).
7. **The seam for 211 and 212.** Both can do what their rows ask without a change of 210. The row of 212 needs the order added: `load` before the first `Engine::adopt`, `release` after the last. `load` reading the contexts of active runs does not contradict the concept, which says “the daemon reads only these markers and the folders of those runs”; and “reads no run folder itself” binds 212, not 210.
8. **The lightness budget.** Per workflow the scheduler keeps the two names, the `Timetable`, the two texts, the mark, `max_runs`, `on_overlap` and one pending interval: 536 bytes for the entry type, 1,280 bytes kept per workflow (128,092 bytes for 100 workflows in one zone, 130,602 with 20 zones). The number is the same for workflow texts of 152 and of 14,463 bytes, so no text is kept. The peak during `load` is 146,576 bytes above the start for small texts and 273,855 for texts of 200 steps. One timer and no polling: case 65 shows 100 workflows with exactly one pending sleep.
9. **The test cases.** Every numbered statement is named by a case, and every acceptance case could be written in process from the text alone, with exact values. Which case catches which seeded fault is in “What was run”; the six that nothing catches are finding 3.
10. **The size.** The task fits one pull request: the prototype of the whole interface is 921 lines. No split; `manual_interval` stays.
11. **The assumptions.** A1 follows from the concept and from 102 D14; for information. A2 follows from the concept; the person is told K5 with its real width. A3, A4, A5 and A8 are truly for the person, with the defaults as designed. A6 confirms 020 A9, without its sentence on the stub (finding 9). A7 is the simplest reading of 102 R8, which says “for example”. A9, A10 and A11 are the simplest decisions and contradict nothing. The follow-up in `pero-api` is not needed and would change frozen tests of 159 (finding 9).

## Rows for the board

Each row is one paragraph in board form. The text for 211 and 212 is the existing row, which stays, and the sentences to add after it.

**211, confirmed, to add:** “From 210: a scheduled start reaches 211 through the trait StartRuns of pero-scheduler, which 211 implements around the engine and 300 hands to Scheduler::load in place of the engine. The DueRun carries max_runs and on_overlap of the copy the scheduler read last. 211 answers Started::Skipped before it calls Engine::start_run, and Started::Run for a run that waits in the queue of one. A skipped fire time is settled by the scheduler like a started one and is not offered again. 210 itself does not change.”

**212, corrected, to add:** “From 210: Scheduler::load must have completed before the first Engine::adopt, because load reads which fire time already has an active run and an adoption can remove a marker. After the last adoption, also when one failed, 212 calls Scheduler::release, and no turn starts a run before that. Its tests show that a scheduled run that was created before a crash and whose last interval file was not written is not started a second time, whether the adoption finds it alive or dead, and that a marker whose creation was interrupted leads to one run for its fire time.”

**222, to add:** “From 210: after every acceptance of a new version, every removal and every return of a workflow, by the reload command or by the periodic check, the name reaches Scheduler::changed before the next await. 222 lives in pero-preflight, which does not depend on pero-scheduler, so it hands the names to a callback or returns them, and the assembly makes the call. It hands over no workflow and no schedule. The periodic check waits on the clock by itself; 210 has no timer for it. The first pass at the start runs before Scheduler::load and reports the workflows it removed.”

**300, to add:** “From 210: one Rc of the Scheduler over the file store and the starter, which is the engine or the type of 211. The order at the start: the spaces with the system space, the store, the engine, the first pass of 222 and the system workflow of 231, Scheduler::load, whose error ends the start, Scheduler::changed for every workflow the first pass removed, the adoption of 212 and Scheduler::release, spawn_local of Scheduler::run, then the socket. The handlers of workflow_pause, workflow_resume, workflow_apply and workflow_delete call Scheduler::changed right after their call of the store or of pero-preflight returns, also after a delete that failed after it removed the workflow. The acceptance tests of 300 show for each of these commands and for a reload that the schedule follows without a restart. The entropy comes from getrandom with a fallback. On a stop the task of run is dropped.”

**304, to add:** “From 210: run_start without dates takes its interval from pero_scheduler::manual_interval and hands it to RunStart::manual. UnknownSpace and NoWorkflow map to not_found. 304 decides the answer for a schedule whose zone the machine does not know. A manual run does not move the schedule and writes no last interval file.”

**New tasks:** none. `1NN-api-stub-manual-interval` is not to be opened (finding 9). `2NN-scheduler-manual-interval` is not needed, because the task is not split.

## For the person

Each with the default that holds meanwhile.

- **A3.** What is owed to a workflow that comes onto the schedule: one that is resumed, switched on, accepted for the first time or returned. Default: nothing; its next run is at its next fire time. The other choice is one run of the latest interval at a resume.
- **A4.** Does a change of `cron` or `timezone` start a run. Default: not while the daemon runs; the same change found at a start may start one run (K8). A rule that is the same both ways is possible without a contract change (finding 10).
- **A5.** A scheduled start that fails. Default: logged at `error`, not tried again before the next start of the daemon, and no notification, because the `stalled` event is second wave.
- **A8.** A workflow whose zone the machine does not know. Default: not scheduled, a manual run without dates is refused, and the API still shows the schedule as active. A contract task could add the reason to `workflow_show`; it is not opened.
- **K5, with A2.** After a failed write of the last interval file, a restart before the next turn can start a fire time a second time if its run has finished. The window lasts until the next fire time of any workflow, up to a day for a lone daily one. Default: accepted and logged at `error`.
- **For information:** A1 (intervals are never joined to the file, so a changed schedule can leave a gap or an overlap), A6 (a manual run of a workflow without a schedule covers the empty interval at the present time), A9 (a file that ends in the future holds the schedule until then).

## What was run

Everything ran on a copy of the tracked tree under `target/dr1-210/tree/`, with the prototype in its `crates/pero-scheduler`, a build folder of its own, `--offline`, and a time limit on every command. The acceptance crate was not run and the `pero` binary was never started.

**macOS** (rustc 1.101.0):

- Build of `pero-scheduler`: passed.
- The 66 acceptance cases against the design as specified: 66 pass.
- The probes against the design as specified. Fail: `context-without-run` (finding 1), `k5` and `retry-moment` (finding 4), `baseline-write-fails-then-restart` (finding 5), `removed-while-down-returns` (finding 6). Pass: `epoch`, `entropy`, `manual-run-interval`, `wake-before-wait`, `pause-resume-across-restart`, `turns-do-not-overlap`, `wake-during-turn`, `changed-while-held`, `timezone-only-change`, `order-of-start-and-file`.
- With the remedy of finding 1: `context-without-run` passes, and of the 66 cases only case 18 fails.
- Memory, with a counting allocator: the numbers of question 8.
- `tokio` with `sync` and `macros` only: builds; the feature tree shows no `rt`.
- `cargo clippy` on the library: fails as written, passes with the boxed source (finding 2).
- The seeded faults and the acceptance cases that catch each:

  | Seeded fault | Caught by the cases |
  | --- | --- |
  | The file is written before the start | 26, 57, 58, 60, 69 |
  | The mark comes from the file only | 18, 19, 20, 23, 24, 68 |
  | A resume fires the missed run | 52, 53, 54, 55, 56 |
  | A step back of the clock fires twice | 15, 38, 51 |
  | The zone of the configuration, not of the space | 4, 9, 10, 11, 12, 35, 37 |
  | The system space follows the setting of the daemon | 3 |
  | A held scheduler starts runs | 28, 65 |
  | The oldest missed fire time, not the latest | 14, 20, 29 |
  | The interval is joined to the file | 14, 20, 29, 34, 51 |
  | A failed start is tried again | 57, 58 |
  | A failed write is not tried again | 26 |
  | A changed schedule does not raise the mark | 50 |
  | The file is kept at `load` for a workflow off the schedule | 32, 39 |
  | A skipped fire time is not settled | 59 |
  | Every new version is taken as a new entry | 28, 49, 51, 60 |
  | The space default wins over an explicit resume | 2 |
  | A mark in the future is not trusted | 38 |
  | Due runs are handled before the changes | 26, 27, 49, 52, 60, 68 |
  | The file of an unreadable workflow is removed | 56, 60, 61 |
  | The next fire time is counted from the clock | 15, 17, 18, 25, 38 |
  | One sleep for every entry | 65, 66, 67 |
  | The file is kept when a workflow leaves the schedule | 52, 53, 54, 55 |
  | The mark follows a new schedule backwards | 51 |
  | An unknown zone falls back to UTC | 56, 61 |
  | A change of `timezone` only is not seen | none |
  | The entropy is taken without a start | none |
  | The interval of a manual run raises the mark | none |
  | A `changed` while held is forgotten | none |
  | Turns overlap | none |
  | A wake during a turn is lost | none |

**Linux** (one container, `ubuntu:26.04`, rustc 1.101.0, tzdata 2026f, an ordinary user, the source read-only, `--locked --offline`): exit code 0. 66 of 66 cases pass. The probes and the fault table are the same as on macOS, for the state of the prototype at that time. Memory: 128,028 bytes kept for 100 workflows, 536 bytes for the entry.

## Not verified by anyone

- The time and the CPU of a turn, and the 30 MB budget of the whole daemon with the scheduler wired in.
- Behaviour over a store whose calls give way to other tasks; `FileStore` never does.
- The log lines of S52: cases 63 and 64 are kind U and R.
- The claim of section 12 for 100 zones; 20 were measured.
- On Linux: the two probes written last (`removed-while-down-returns`, `baseline-write-fails-then-restart`), the boxed error type, and the linter.
- The linter on the tests of the prototype.

## Left on disk

- In the worktree, untracked and ignored: `target/dr1-210/` with `tree/` (the copy and the prototype), `probe/`, `logs/` and `out/`. Its build folder was removed with `cargo clean` (6,314 files, 1.4 GiB). Only `rm` can remove the rest.
- On the Docker volume `pero-linux-target-137`: the empty folder `u210r`, after `cargo clean` there.
- `~/.pero` did not exist at the start and does not exist at the end.

## Slips and refused commands

- Two cargo commands ran with `--offline` and without `--locked`: the first build of the copy, whose lock file had to take the dependency edges of the new crate, and the build of the feature probe, which had no lock file. The tracked `Cargo.lock` was not touched.
- The output of the container is under `target/dr1-210/out/`, the folder that was mounted into it, and not under `logs/`.
- The probe for finding 1 moves one `run.json` aside with a rename inside the temporary folder of the test. Nothing was deleted.
- No command was refused.
