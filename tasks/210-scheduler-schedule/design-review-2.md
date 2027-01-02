Verdict: approved

# 210-scheduler-schedule: design review 2

Reviewed at commit 5b02c1f, which answers `design-review-1.md`: `spec.md` (iteration 2, with the section “Changes in iteration 2”), `test-cases.md` (73 acceptance cases, 2 unit cases, 4 reading cases), `notes.md` and the section `## 210-scheduler-schedule` of `docs/open-questions.md`. The designer again built nothing, so this review brought its prototype of review 1 to the rules of iteration 2, wrote the new and the changed cases against it from `test-cases.md` alone, and seeded the faults again. What was run is in “What was run”.

In short. The three blocking findings of review 1 are closed, and all eleven P3 findings were taken. All 73 acceptance cases pass as written, on macOS and on Linux, so no expected value is wrong. Each of the six seeded faults that no case caught in review 1 now fails a named case, and so do the four new faults that stand for the rules of iteration 2. Iteration 2 broke nothing. No P0, P1 or P2 finding is open. Five P3 findings follow for the backlog; none needs a design iteration, and no third iteration is needed.

## The findings of review 1

### 1. P1. A creation that was interrupted after the context was written: closed

Specification D3, D4, S19 (the paragraph before the table, the rows K2 and K3, the list after it), S20, S21, S22; cases 18, 21, 24, 75, 76. `load` now asks `run_state` first, and a run whose state is `None` raises no mark and its context is not read. That is the remedy review 1 named, and it follows 110 (N5, K1): the run state is written last, and the run exists from it on.

Shown here: the probe of review 1 that stages the window on real files (a run created through the file store, its `run.json` moved aside) passes under the rule of iteration 2 and fails under the rule of iteration 1. Case 75 is the same window through the bench, and cases 18 and 24 pin the order and the number of the two reads. Seeded against them: the rule of iteration 1 fails cases 18, 24 and 75; the context read before the run state fails 18, 24, 75 and 76; runs looked at for a workflow whose mark is not behind fail 21 and 24.

### 2. P2. `ManualIntervalError` and the linter: closed

Specification 4.4. The source of `Read` is `Box<ReadWorkflowError>`, with no `allow` and no `expect`, as `pero_engine::StartRunError` has it. `cargo clippy -p pero-scheduler --lib -- -D warnings` passes on the prototype with exactly this enum, on macOS and on Linux. The prototype has one `allow` of another lint, `large_enum_variant`, on a private type of its own that the specification does not have; it says nothing about the interface. Case 44 names the variant only and is unchanged.

### 3. P2. Statements without a case that can fail: closed

`test-cases.md`, section 11 (cases 75 to 81), the additions to cases 7, 15 and 22, and the bench of section 2 (the entropy source that can be asked, REC that can wait inside `start_scheduled`). Cases 16 and 74 are removed, and case 81 shows S18 and the second half of S38 as an acceptance case. Each of the six faults that survived review 1 now fails a named case:

| Seeded fault | Review 1 | Now caught by the cases |
| --- | --- | --- |
| A change of `timezone` only is not seen | none | 80 |
| The entropy is taken without a start | none | 7, 15 |
| The interval of a manual run raises the mark | none | 22 |
| A `changed` while held is forgotten | none | 79 |
| Turns overlap | none | 77 |
| A wake during a turn is lost | none | 78 |

### The eleven P3 findings: all taken

| Finding of review 1 | State | Where |
| --- | --- | --- |
| 4. K5 is not narrow; when a failed write is tried again | Taken | S23, K5, section 15 |
| 5. A first file that could not be written | Taken | K14 |
| 6. The file of a workflow that the first pass of a start removed | Taken | K15, section 9 (222 and 300) |
| 7. 222 cannot call `changed` | Taken | Section 9 (222 and 300), A10 |
| 8. “is replaced by this” | Taken: removed, and 134 design review 1, finding 4, and 023, section 12, point 1 are cited | Section 9 (222), `notes.md`, `docs/open-questions.md` |
| 9. The follow-up in `pero-api` | Taken: struck in all four places | Section 9 (“The stub of 159”), section 10, A6, `docs/open-questions.md` |
| 10. D7 and K8 differ by an accident of the mechanism | Taken: the behaviour stays, and K8 and A4 name the rule that holds both ways and its cost | K8, section 15 |
| 11. The answer of 304 for an unknown zone | Taken: left to 304 | Section 9 (304) |
| 12. A name lost with a dropped turn | Taken | S40 |
| 13. A space that could not be listed | Taken | K6 |
| 14. 102 R1 | Taken: 102 R2 | D10, A8 |

## The rule of S22

The main session asked for a judgement of both sides.

**An `Err` of `run_state` counts as a run that exists: right.** An `Err` means that the state file is there and cannot be used (110, section 12, the note for 212). Every write goes through a temporary file and a rename, so a death of the daemon alone never leaves such a file. What leaves one is a run state of a newer format after a step back to an older Pero, where the run is real and its steps may still be alive, or a crash of the whole machine, which 110 already names for the person (the note on the flush in `docs/open-questions.md`). In the first case a second run beside a living one would be the worse error, because steps survive a restart. The rule also decides nothing by a guess: the existence of the run is taken from the state file, and the fire time from the context, which is read as for every other run. The store reads it the same way: `take_run` looks whether the state file is there and takes the run whatever the file holds (110, T2; `crates/pero-state/src/file.rs`), so the schedule and the adoption agree on which runs exist, and a marker is cleared as a leftover only where the schedule counted no run. A damaged run whose context names a fire time that is not later than the mark raises nothing, and the missed run is still started (probe `unreadable-state-of-older-run`). The price: after a crash of the machine such a run is dead and cannot be adopted (`Engine::adopt` answers `AdoptError::Read` and the run keeps its marker), the schedule starts no second run for its fire time, and the work of that fire time waits for a person. That is a damaged run and not a missed one, so the concept's promise of the most recent missed run is kept. It is acceptable provided 212 reports the failed adoption; the row of 212 below carries that (finding 17).

**An unreadable context of a run that exists raises no mark: right, and not new.** The fire time of such a run is not known. Raising the mark to the base would lose the missed run whenever the unreadable context belongs to an older run or to a manual one, and that loss would be silent; starting gives, at worst, a second run of one fire time behind a `warn` line. Iteration 1 already had the rule, and case 25 pinned the second start then as now. The window needs two things at once: a stop between the run state and the file, and a context that cannot be read, which again no death of the daemon alone leaves. The probe `unreadable-context-starts-twice` shows the second start. The window belongs in section 13, where it is missing (finding 15), and the person is told of it for information, with the entry of 110 on the flush; it asks for no decision of its own.

## New findings

All P3, for the backlog.

15. **P3. Section 13 does not list the second place where a fire time is started twice.** Specification S19 (its last sentence), S22, section 13, section 15 (A2); `docs/open-questions.md`, A2 of 210. S19 says that a fire time is started twice in the case of K5 and, for a run that exists and whose context cannot be read, of S22. Section 13 lists only K5, and A2 says in both places that K5 is where a fire time can be started twice. Resolved by one line in section 13 and the same words in A2.
16. **P3. A limit that no list names: a last interval file that cannot be read.** Specification S27, S26, section 13; case 31; concept, “the most recent missed run of a workflow still fires at startup”. Such a file is handled as a missing one: the workflow gets a baseline and is owed nothing, so a run that was missed while the daemon was down is not started, behind one `warn` line. Case 31 pins exactly that, with the clock three days after the file. Like the windows of S22 it needs a damaged file, which a crash of the whole machine can leave because no file is flushed (110, the note on the flush). The text is unchanged since iteration 1, and review 1 did not raise it. Resolved by one line in section 13 beside K14, which has the same outcome; the person is told with the same entry as for S22.
17. **P3. The row of 212 does not carry the consequence of S22.** Specification S22, section 9 (“212”, also “Beyond the row”); `crates/pero-engine/src/adopt.rs` (`AdoptError::Read`: after an error the run keeps its marker). Since iteration 2 a run whose run state cannot be read holds its fire time, so what 212 does with an adoption that failed decides whether anybody learns that the work of that fire time was not done. Resolved by one sentence in the row; “Rows for the board” below has it.
18. **P3. Case 81 pins less than the specification says.** Specification 4.2 (`next_fire_of` for an entry without a mark), S13, S15, S18; case 81. The case asks neither for `next_fire_of` after `load` nor for the answers of its two turns. The values, shown by the probe `epoch-next-fire` on both systems: after `load`, `next_fire_of(team, daily)` and `next_fire()` are `1970-01-01T03:00:00.000Z`; the first turn answers `1970-01-02T03:00:00.000Z` and leaves no file; the second answers `1970-01-03T03:00:00.000Z` and leaves the file `1970-01-01T03:00:00.000Z` to `1970-01-02T03:00:00.000Z`. They follow from the approved statements, so the acceptance test author may assert them without a change of the specification.
19. **P3. Two sentences have no test.** Specification S22 (“or `None`”), S40 (its fourth sentence); case 25, case 73. A run that exists and whose `run_context` answers `None` cannot be staged by the bench, whose store has no switch for it; case 25 shows the `Err` only. The sentence of S40 on a dropped turn is kind R by design, because `FileStore` never gives way; the probe `dropped-turn-keeps-name` shows that it can be tested with a store whose call waits, and that a name forgotten before its take-up fails it while no acceptance case does. Resolved by two unit tests of the developer over a store of their own.

## The limits K5, K8, K14 and K15

Each is true as stated.

- **K5.** The probes `k5` and `retry-moment` show it: after a failed write the one sleep of a lone daily workflow ends at the next fire time, one second before that moment the file is still the old one, and a restart after the run finished starts `T(25)` a second time. While the run is still active the restart repairs the file from its context (K3), as K5 says with “and the run has finished by then”.
- **K8.** The behaviour is that of iteration 1 and of case 34. The rule that holds both ways is described rightly, and so is its cost: it gives up the run of a daemon that was down at a fire time and finds a changed schedule. By reading, without a probe: the test it names sees no change when the old and the new schedule share the two fire times of the file, which is harmless because the mark is then a fire time of both; and an update of the zone database that moves those two fire times would look like a changed schedule. Both matter only if the person takes that rule.
- **K14.** The probe `baseline-write-fails-then-restart` shows it: no file, a downtime over `T(25)`, and the next start takes the workflow as one that is owed nothing. The window is open until a later turn has written the file (S23).
- **K15.** The probe `removed-while-down-returns` shows the run that the old file makes due when the call of `changed` is missing, and the probe `k15-closed-by-changed` shows that the call the row of 300 asks for removes the file and closes it. A call of `changed` before `release` is kept (S24; case 79).

## The test cases of iteration 2

All 73 acceptance cases pass against the prototype as they are written, on macOS and on Linux. No expected value is wrong.

| Case | What it says now | Result |
| --- | --- | --- |
| 7 | Also: the entropy source was not called | Passes |
| 15 | Also: the entropy 8, the source called twice in all | Passes |
| 18 | Also: `run_state` called once for the address, `run_context` not called | Passes |
| 21 | Also: neither `run_state` nor `run_context` called, `active_runs` once | Passes |
| 22 | The manual run has the interval `I(24, 25)` | Passes |
| 24 | `run_state` once and `run_context` once, both for `X(25)` | Passes |
| 75 | A context without a run state: one run for `T(25)` | Passes |
| 76 | An `Err` of `run_state`: the run counts, no call | Passes |
| 77 | Turns do not overlap, and the order of S13 | Passes |
| 78 | A `changed` during a turn under `run` is not lost | Passes |
| 79 | A `changed` while held is kept | Passes |
| 80 | A change of `timezone` only moves the mark and starts nothing | Passes |
| 81 | The start of the range of `Timestamp` | Passes |

Section 14 of the specification lists as shown by nothing: case 76, and the call counts of cases 18, 21 and 24. Both are shown now.

The statement table (section 12 of `test-cases.md`) names every statement S1 to S58. The seeded faults and the acceptance cases that catch each:

| Seeded fault | Caught by the cases |
| --- | --- |
| The file is written before the start | 26, 57, 58, 60, 69, 77 |
| The mark comes from the file only | 18, 19, 20, 23, 24, 68, 75, 76 |
| A resume fires the missed run | 52, 53, 54, 55, 56, 77 |
| A step back of the clock fires twice | 15, 38, 51 |
| The zone of the configuration, not of the space | 4, 9, 10, 11, 12, 35, 37 |
| The system space follows the setting of the daemon | 3 |
| A held scheduler starts runs | 28, 65, 79 |
| The oldest missed fire time, not the latest | 14, 20, 29 |
| The interval is joined to the file | 14, 20, 29, 34, 51 |
| A failed start is tried again | 57, 58 |
| A failed write is not tried again | 26 |
| A changed schedule does not raise the mark | 50, 80 |
| The file is kept at `load` for a workflow off the schedule | 32, 39 |
| A skipped fire time is not settled | 59 |
| Every new version is taken as a new entry | 28, 49, 51, 60 |
| The space default wins over an explicit resume | 2 |
| A mark in the future is not trusted | 38 |
| A change of `timezone` only is not seen | 80 |
| Due runs are handled before the changes | 26, 27, 49, 52, 60, 68, 77 |
| The file of an unreadable workflow is removed | 56, 60, 61 |
| The entropy is taken without a start | 7, 15 |
| The next fire time is counted from the clock | 15, 17, 18, 25, 38, 75 |
| One sleep for every entry | 65, 66, 67 |
| The interval of a manual run raises the mark | 22 |
| The file is kept when a workflow leaves the schedule | 52, 53, 54, 55, 77 |
| A `changed` while held is forgotten | 79 |
| Turns overlap | 77 |
| A wake during a turn is lost | 78 |
| The mark follows a new schedule backwards | 51 |
| An unknown zone falls back to UTC | 56, 61 |
| New: the context is read without asking whether the run exists (the rule of iteration 1) | 18, 24, 75 |
| New: an `Err` of `run_state` is taken as a run that does not exist | 76 |
| New: the context is read before the run state | 18, 24, 75, 76 |
| New: the runs are looked at also when the mark is not behind | 21, 24 |
| New: a name is forgotten before its take-up | none, by design (case 73 reads it; finding 19) |

## Rows for the board

This section is the one to copy from. Each row is one paragraph in board form. Section 9 of `spec.md` holds the paragraphs of review 1 for 211, 212, 222, 300 and 304 word for word, each after “For the row:” (checked by a search for each whole paragraph). The paragraphs for 211, 222, 300 and 304 below are those, unchanged. The paragraph for 212 has one sentence more at its end, for finding 17.

**211, confirmed, to add:** “From 210: a scheduled start reaches 211 through the trait StartRuns of pero-scheduler, which 211 implements around the engine and 300 hands to Scheduler::load in place of the engine. The DueRun carries max_runs and on_overlap of the copy the scheduler read last. 211 answers Started::Skipped before it calls Engine::start_run, and Started::Run for a run that waits in the queue of one. A skipped fire time is settled by the scheduler like a started one and is not offered again. 210 itself does not change.”

**212, corrected, to add:** “From 210: Scheduler::load must have completed before the first Engine::adopt, because load reads which fire time already has an active run and an adoption can remove a marker. After the last adoption, also when one failed, 212 calls Scheduler::release, and no turn starts a run before that. Its tests show that a scheduled run that was created before a crash and whose last interval file was not written is not started a second time, whether the adoption finds it alive or dead, and that a marker whose creation was interrupted leads to one run for its fire time. A run whose run state cannot be read counts for the schedule as a run that exists, and no second run is started for its fire time, so 212 reports an adoption that failed for such a run and does not remove its marker.”

**222, to add:** “From 210: after every acceptance of a new version, every removal and every return of a workflow, by the reload command or by the periodic check, the name reaches Scheduler::changed before the next await. 222 lives in pero-preflight, which does not depend on pero-scheduler, so it hands the names to a callback or returns them, and the assembly makes the call. It hands over no workflow and no schedule. The periodic check waits on the clock by itself; 210 has no timer for it. The first pass at the start runs before Scheduler::load and reports the workflows it removed.”

**300, to add:** “From 210: one Rc of the Scheduler over the file store and the starter, which is the engine or the type of 211. The order at the start: the spaces with the system space, the store, the engine, the first pass of 222 and the system workflow of 231, Scheduler::load, whose error ends the start, Scheduler::changed for every workflow the first pass removed, the adoption of 212 and Scheduler::release, spawn_local of Scheduler::run, then the socket. The handlers of workflow_pause, workflow_resume, workflow_apply and workflow_delete call Scheduler::changed right after their call of the store or of pero-preflight returns, also after a delete that failed after it removed the workflow. The acceptance tests of 300 show for each of these commands and for a reload that the schedule follows without a restart. The entropy comes from getrandom with a fallback. On a stop the task of run is dropped.”

**304, to add:** “From 210: run_start without dates takes its interval from pero_scheduler::manual_interval and hands it to RunStart::manual. UnknownSpace and NoWorkflow map to not_found. 304 decides the answer for a schedule whose zone the machine does not know. A manual run does not move the schedule and writes no last interval file.”

**New tasks:** none. No split, no follow-up in `pero-api`, no contracts task.

## For the person

The final list, each with the default that holds meanwhile. The first five are in `docs/open-questions.md` under `## 210-scheduler-schedule`.

- **A3.** What is owed to a workflow that comes onto the schedule: one that is resumed, switched on, accepted for the first time, returned after a removal, or in a space whose schedule default is turned on. Default: nothing; its next run is at its next fire time, and only a daemon that was down at a fire time of a workflow that was on the schedule owes a run. The other choice is one run of the latest interval at a resume.
- **A4.** Does a change of `cron` or `timezone` start a run. Default: not while the daemon runs; the same change found at a start may start one run (K8). One rule both ways is possible without a change of a contract; it gives up the run of a daemon that was down at a fire time and finds a changed schedule at its start.
- **A5.** A scheduled start that fails. Default: logged at `error`, not tried again before the next start of the daemon, and no notification, because the `stalled` event is second wave.
- **A8.** A workflow whose zone the machine does not know. Default: not scheduled, a manual run without dates is refused with an answer that 304 chooses, and the API still shows the schedule as active. A contract task could add the reason to `workflow_show` and `workflow_list`; none is opened.
- **K5, with A2 and K14.** After a failed write of the last interval file, a restart before the next turn starts a fire time a second time if its run has finished. The window lasts until the next fire time of any workflow or the next change of a workflow, up to a day for a lone daily one. The mirror: a first file that could not be written, followed by a downtime at the next fire time, loses that missed run. Default: both accepted, and the failed write is logged at `error`. The other choice: a write that waits asks for an earlier turn through the same one sleep, at the price of wakes that are no fire times.
- **Added by this review, for information, with the entry of 110 on the flush.** No file is flushed to disk, so a crash of the whole machine can leave a file that cannot be read, and the schedule then does three things that the person should know. A last interval file that cannot be read is replaced, and the workflow is owed nothing: a run that was missed in that downtime is not started (S27). A scheduled run whose run state cannot be read counts as a run: its fire time is not started again, the run cannot be adopted, and it waits for a person (S22). A run that exists and whose context cannot be read settles nothing: if the last interval file was not written before the crash, its fire time is started a second time (S22). Default: as designed, each behind one `warn` line. The flush that the entry of 110 describes would narrow all three; no decision beyond that entry is asked.
- **For information, no decision asked:** A1 (the interval of a run is never joined to the last interval on file, so a changed schedule can leave a gap or an overlap), A2 (the run is created before the file is written, which follows from the concept), A6 (a manual run without dates of a workflow without a schedule covers the empty interval at the present time), A9 (a last interval file that ends in the future holds the schedule until then).

## What was run

Everything ran on the copy of the tracked tree of review 1 under `target/dr1-210/tree/`, with the prototype in its `crates/pero-scheduler`, a build folder of its own, `--locked --offline`, and a time limit on every command. The copy is main as of d379afc; between that commit and the present main, the crates the prototype uses (`pero-contracts`, `pero-platform`, `pero-workflow`, `pero-state`, `pero-config`, `pero-wrapper`, `pero-engine`, `pero-scheduler`), the root `Cargo.toml`, `Cargo.lock`, `clippy.toml` and `rust-toolchain.toml` do not differ. The acceptance crate was not run and the `pero` binary was never started.

The prototype was changed to iteration 2: `load` reads `run_state` before `run_context` as S20 to S22 say, and a turn forgets a name only after its take-up (S40). The tests got the bench of section 2 as it is now, the six changed cases and the seven new ones.

**macOS** (rustc 1.101.0):

- The 73 acceptance cases against the design as specified: 73 pass.
- The probes against the design as specified. Pass: `context-without-run` (finding 1 of review 1; it fails under the rule of iteration 1), `epoch`, `epoch-next-fire` (finding 18), `entropy`, `manual-run-interval`, `wake-before-wait`, `pause-resume-across-restart`, `turns-do-not-overlap`, `wake-during-turn`, `changed-while-held`, `timezone-only-change`, `order-of-start-and-file`, `k15-closed-by-changed`, `dropped-turn-keeps-name`, `unreadable-state-of-older-run`. Fail, each as the specification says it must: `k5` and `retry-moment` (K5), `baseline-write-fails-then-restart` (K14), `removed-while-down-returns` (K15 without the call of `changed`), `unreadable-context-starts-twice` (S22).
- The seeded faults, 35 in all, each against the 73 cases: the table above. Every fault but the last fails at least one case.
- `cargo clippy -p pero-scheduler --lib -- -D warnings` on the prototype with the enum of 4.4: passes.

**Linux** (one container `pero-linux-dr2-210`, `ubuntu:26.04`, kernel 7.0.12-linuxkit, 12 processors, rustc 1.101.0, tzdata 2026f, the tests as an ordinary user, the source read-only, `--locked --offline`): exit code 0. 73 of 73 cases pass. The results of the probes and the fault table are the same as on macOS. The linter passes on the library. Memory, as in review 1: 128,028 bytes kept for 100 workflows, 536 bytes for the entry type.

## Not verified by anyone

- The time and the CPU of a turn, and the 30 MB budget of the whole daemon with the scheduler wired in.
- Behaviour over a store whose calls give way to other tasks, beyond the one probe `dropped-turn-keeps-name`; `FileStore` never gives way.
- The log lines of S52: cases 63 and 64 are kind U and R.
- Memory with 100 different zones; 20 were measured.
- What a crash of the whole machine really leaves on disk: the files of findings 15 and 16 and of the entry for the person were staged through a store that fails a read, not through a crash.
- The rule of K8 that holds both ways: read, not built.
- That the 73 cases compile inside `tests/acceptance/` with the dependencies of that crate: they were written inside the prototype's own crate.
- The linter on the tests of the prototype.

## Left on disk

- In the worktree, untracked and ignored: `target/dr1-210/` with `tree/` (the copy and the prototype), `probe/`, `logs/`, `out/` (the container of review 1) and `out2/` (the container of this review). Its build folder was removed with `cargo clean` (5,342 files, 1.2 GiB). Only `rm` can remove the rest.
- On the Docker volume `pero-linux-target-137`: the empty folder `u210r`, after `cargo clean` there.
- `~/.pero` did not exist at the start and does not exist at the end.

## Slips and refused commands

- No command was refused.
- Every cargo command of this review ran with `--locked --offline`: the lock file of the copy has had the dependency edges of the new crate since review 1. The tracked `Cargo.lock` was not touched.
- The scratch folder keeps its name of review 1, `target/dr1-210/`. The output of the container is under `target/dr1-210/out2/`, the folder that was mounted into it, and not under `logs/`.
- In the prototype's tests, case 78 waits for the pending sleep with a bound, so that a seeded fault ends the case and does not hang it; the case as written uses `wait_for_pending(1)`, which waits for the same condition.
- The probe for finding 1 of review 1 moves one `run.json` aside with a rename inside the temporary folder of the test. Nothing was deleted.
- A few searches named files that do not exist and answered with an error; nothing followed from them.

Ruling: changes requested

## The ruling on the acceptance tests of step 2a

Asked by the main session before it records the tests as frozen. Ruled on: the head b894036 of the task branch, which adds the eleven files of `tests/acceptance/tests/scheduler_schedule/` (77 tests for the 73 acceptance cases), one line in `tests/acceptance/Cargo.toml` and one line in `Cargo.lock`, with the author's lists in the section “Acceptance tests” of `notes.md`. The verdict line at the top of this file is not touched by the ruling, and the specification is not changed by it.

One change is asked, and it only adds: a second form of case 23, which closes seeded fault 55. Everything else stands as written: the twelve assertions, the nineteen decisions, the three deviations, the bench, the manifest line and the lock line. The gap that the change closes is in case 23 as this review approved it, not in the author's work: the author found it with a seeded fault, said so, and named the remedy.

I do not need to see the result again. The main session can check it with git and the notes; the conditions are at the end of “The one change”.

### The one change

The text of the second form, from which the author writes the test. This text is the source of the form, as finding 18 is the source of the values of case 81; `test-cases.md` is not edited by the author.

> Case 23, second form. `team/daily` (D) is accepted and its file is `I(22, 23)`. It has two active scheduled runs. One is the run `X(25)` of section 5. The other is created in the same way, with `RunStore::create_run`, and differs in this: its run id is `RunId::new(2026-12-25T03:04:00.000Z, 7)`, its `started_at` is `2026-12-25T03:04:00.000Z`, its trigger is `schedule` with `scheduled_for: T(24)`, and its interval is `I(23, 24)`; `started_by` is `daemon`. So the run with the later run id has the earlier fire time, and `RunStore::active_runs` lists it first. The test asserts that order on the file store before `load`, as a premise. Clock `2026-12-25T03:05:00.000Z`. A new scheduler. Expected after `load`: the file is `I(24, 25)`, and `next_fire_of(team, daily)` is `T(26)`. Checks S20. Kind A.

What the author does:

1. In `tests/acceptance/tests/scheduler_schedule/crash.rs`, add one test named `case_23_the_latest_fire_time_counts_whatever_the_order_of_the_run_ids`, directly after the present test of case 23, with the bench as it is: `Bench::active_run` already takes the start time, the trigger, the actor and the interval, and `Bench::active_runs` reads the list of the file store. Lines are added only. No existing line of the file changes; what the test needs beyond the present imports is written with its full path or in a `use` line of its own.
2. No other file of the target changes, and neither do `tests/acceptance/Cargo.toml` and `Cargo.lock`.
3. In `notes.md`, section “Acceptance tests”: the target has 78 tests for the 73 cases, two for case 23 and five for case 44; the row of case 23 in “Tests and their cases” names both tests; in the fault table the row of fault 55 names the new test, and one fault survives, number 64; the paragraph on fault 55 says that this ruling closed it; what the author ran gains the run of the changed target against the stand-in, once without a fault and once with fault 55.
4. That run is asked on one system. The new test names no zone and nothing of the system, so a second run in a container is not asked.
5. The author writes the test from the text above and does not open `target/dr2-210/`, where a test of this form stands in my scratch copy.

The conditions the main session checks, with R the commit that adds this ruling and A the head after the author's commit:

- `git diff --name-only R A` names exactly `tasks/210-scheduler-schedule/notes.md` and `tests/acceptance/tests/scheduler_schedule/crash.rs`.
- `git diff --numstat R A -- tests/acceptance/tests/scheduler_schedule/crash.rs` shows no removed line.
- `crash.rs` has 14 lines `#[tokio::test(flavor = "local")]`, where it has 13 now, and it holds the test name of point 1.
- The added lines hold the start time `2026-12-25T03:04:00.000Z`, the fire time `t(24)` and the interval `i(23, 24)` of the second run, and the two expected values `i(24, 25)` and `t(26)`.
- The notes say that 78 tests passed and none failed without a fault, and that fault 55 fails the new test.

When these hold, the tests stand, and the freeze is recorded at A. The frozen files are the eleven files of the target and `tests/acceptance/Cargo.toml`. `Cargo.lock` is not one of them: it is outside `tests/acceptance/`, and the developer changes it again.

### 1. The assertions beyond the words of the cases

All twelve follow from the approved specification. None fixes what the specification leaves open, so none must go and no sentence of the specification has to be added.

| Entry | What is asserted | Where the specification says it |
| --- | --- | --- |
| 1 | Case 81: the values after `load` and after the two turns | 4.2 (`next_fire_of`), S13, S15, S18. The values are those of finding 18, which the probe `epoch-next-fire` of this review gave on both systems |
| 2 | The whole `LastInterval` document wherever a case reads the file | S13 names every member of the document, and the space and the workflow of a file can be no other |
| 3 | Case 28: no call of the store at all between the two turns, and `is_released()` after the second `release` | S24 (“a turn does nothing”), S40 (“`changed` reads nothing and writes nothing”), 4.2 (“The second call does nothing”) |
| 4 | Case 60: the order of the calls | S14: the due entries in ascending order of space name and workflow name |
| 5 | Case 45: the answer, and a record of exactly one call | S36 and S37 give `I(24, 25)`. S35 allows one read, `accepted_workflow`, and no other call; FS records every method of both store interfaces, so one call in the record is what S35 says |
| 6 | Cases 18 and 21: the counts hold after the turn too | S20 (`active_runs` once, in `load`), S21, and S14 with S41, which give a turn no read of a run |
| 7 | Case 49: all six members of the `DueRun` | S10 |
| 8 | Cases 3, 22, 37 and 61: exactly one call; `scheduled()` after `load` and again after the turn | S14, S33, S49, S50 |
| 9 | Case 39: no call in the first scheduler either | S28: a workflow that is not on the schedule has no entry, and S14 starts a run only for a due entry |
| 10 | Case 65: the one sleep still stands after the runtime ran; one call in (c), one for each name in (d) | S3 (at most one sleep, and a wake for the sleep, `changed` and `release` only), S10 |
| 11 | Case 67: the awaited task of `run` ends as cancelled | 4.2: `run` does not complete, so its task can end by the abort only; S4 for what the drop leaves |
| 12 | The premises of the inputs | They check the bench and the inputs against sections 2 and 5 of the test cases, and say nothing about the scheduler |

Beyond the reading: the prototype of this review, written from the specification before the tests existed and never opened by the author, passes all 77 tests. Two readings of the specification therefore agree on every value that is asserted. That is evidence that the tests ask nothing odd; that each assertion is necessary is the table above.

### 2. The decisions and the deviations

All nineteen decisions stand as written. A word on those that could bind the developer:

- **1, and the first deviation.** The first scheduler of section 5 is not run. Section 7 of the specification says so: “A crash is shown by building on disk what it leaves and calling `load` on a new scheduler”.
- **2.** The active runs are made with `create_run` and have no step state. `load` reads the run state and the context of a run and nothing else of it (S20), so the missing step states bind nothing. The cases 68 and 69 use runs that the engine made.
- **4.** A failed call answers `StorageError::Read`. The specification treats every `Err` of a call alike (S22, S27, S33, S50), so one kind is enough.
- **7 and 8.** The cases 2, 11 and 12 assert what the case gives and no more. That is less than could be asserted, not more; the interval of a first file is fixed by case 1.
- **12 and 13, and the second deviation.** Eight turns of the runtime in place of one. Whatever must happen is awaited by its own event under the watchdog: a pending sleep, a call of REC, the end of a task. What is asserted after the eight turns alone is that something did not happen: no sleep, no call, turn B not finished, no call of the store. So a correct scheduler cannot fail for want of turns, and a wrong one gets more room. It also lets a scheduler pass that makes a sleep and drops it within one poll, which the specification allows.
- **17.** `LoadError` is matched by its one variant (4.4). A second variant breaks the build of the target, which is what `CLAUDE.md` wants of an error enum (“a new variant should break every `match` that has to handle it”), and it would be a change of section 4.
- **18.** Shared starts make a later test fail with the earlier one. That costs a second red test for one fault and hides nothing.
- **14 and 19.** See point 4.

The decisions 3, 5, 6, 9, 10, 11, 15 and 16 arrange the bench or choose inputs that the cases leave free; no statement of the specification depends on them. The third deviation, case 78 with `wait_for_pending(1)` under the watchdog, is the case as written.

### 3. Fault 55 is a fault, not an equivalent

The fault: of the active runs only the first that raises the mark counts. The author asks whether it is equivalent, because `active_runs` answers in the order of `RunRef::list_order` and the run ids of case 23 are in the order of their fire times. It is not:

- S20 states its rule over “every active run of that space and workflow” and writes the file “with the `interval` of the context that gave the final mark”. It has no premise on the order of the list. `RunRef::list_order` is the order of the run ids, and a run id holds the moment of the clock at which the run was created, not its fire time. Nothing in the specification tells the scheduler that the two orders agree.
- In the state of the second form the fault leaves the mark at `T(24)` and the file at `I(23, 24)`. By the rule of a due run the first turn after `release` then starts `T(25)` a second time while `X(25)` exists, and S19 allows a second start of a fire time only under K5 and S22. The file was seen in a run; the second start follows from the mark and was not run.
- Shown by a run: the 77 tests as written pass with the fault seeded in the prototype of this review; a test of the second form passes without the fault and fails with it, on the file, `I(23, 24)` where `I(24, 25)` is expected.
- How a daemon reaches that state: I found no short way. It takes a clock that stepped back and, as far as I can see, a changed schedule as well, because under one schedule a run that is created later by the clock never has the earlier fire time; and the file writes of both runs must be missing. That is why the state is rare. It is not why the fault is harmless: “the list is sorted, so the first scheduled run is the latest” is a shortcut that saves reads and that a developer can take in good faith, and case 23 as approved cannot tell it from S20.
- Unlike the other survivor, fault 64, it can be shown in the bench with one more run. So it belongs in the acceptance target and not with the developer's unit tests of finding 19.

### 4. The support file is rightly the target's own

The kits that earlier targets share with `#[path]` are `tests/acceptance/tests/engine_core/support.rs` (five targets), `tests/acceptance/tests/engine_core_real/support.rs` (four), `tests/acceptance/tests/contracts_workflow/support.rs` and `tests/acceptance/tests/engine_notice/told.rs`. None has what section 2 of the test cases asks of the bench: a store around `FileStore` that records every call of both store interfaces, fails a named call, answers `None` from `run_state` for one run and adds an address to `active_runs`; a stand-in for `StartRuns`; the spaces with their own zone and schedule default.

Two other files of the crate wrap a store. The `RecStore` of `engine_core/support.rs` has the failures that the engine cases need (`fail_write`, `fail_create`, `fail_accepted`) and a log of the events of the engine; it fails no read of a run, of the last interval, of the names of a space or of the active runs, and its fixture is built around its own space `demo` and its own workflow `w`. The `Rec` of `apply_versions/support.rs` is over `WorkflowStore` alone, and the scheduler asks for both interfaces. No file has a stand-in for `StartRuns`.

Taking in the kit of `engine_core` for the two small stand-ins of `engine.rs`, a provider without secrets and a launcher whose attempt never ends, would tie this target to a frozen file of another task and bring in some 1,700 lines it does not use. The kit of `contracts_workflow` holds workflow documents; the one-line constructors it shares with this bench are no reason to take it in. From the harness the target uses `pero_acceptance::within` and `pero_acceptance::tree`, and it copies nothing of them.

### 5. The manifest line and the lock line

Both are right for the author to add.

- The manifest line is the one that section 8 of the specification gives to the acceptance test author, word for word.
- The lock line is by the letter of section 8 the developer's (“`Cargo.lock`, as far as the new dependencies of the two manifests change it: the developer”). It is the one edge that the author's own manifest line needs, and without it no command with `--locked` runs on the branch between this commit and the developer's, the single prune case that every role runs first included. It is what Cargo itself writes for that manifest line, and nothing else in the file differs. Checked: `cargo metadata --locked --offline` passes in the worktree at b894036 and names the target.
- The developer adds the edges of `pero-scheduler` to its own dependencies. In the scratch copy Cargo wrote them as one block under the package `pero-scheduler`, apart from the author's line, so the two changes do not meet.
- P3, for the backlog: the sentence of section 8 could give the acceptance edge of the lock file to the author. Nothing needs to change for this task.

### 6. Real time, the network, folders, and a test that hangs

- **Real time.** None, but the watchdog of the harness. A search of the eleven files for sleeps, the time of the system, threads, sockets, processes and the environment finds only the word in `pending_sleeps` and in comments. Every test takes its time from the `ManualClock` of the bench. `pero_acceptance::within` is `tokio::time::timeout` with the 60 seconds of the harness, and it only ends a failing test.
- **The network and processes.** None. No socket, no `Command`, no `pero` binary; the engine of the cases 68 and 69 runs with a launcher that starts nothing.
- **Folders.** Every file is under the `tempfile::tempdir()` of its bench: the data root, the two other roots and the configuration files. The configuration is read with an explicit `Environment`, not that of the process. The one thing read outside is the zone database of the system, which the specification means to be read; the tests need `Europe/Warsaw` in it, and the bench says so when it is missing. `~/.pero` did not exist before and after the four runs of the whole target.
- **A test that hangs.** Every wait of a test is either under `within` or one of eight `yield_now`. The tasks a test starts (`run`, a turn, the run task of the engine, whose launcher never ends an attempt) end with the runtime of the test. What the watchdog cannot end is a scheduler that spins without giving way to the runtime: on one thread no watchdog inside the process can. That holds for every target that runs in process, and the time limit of the job is the only guard.

### What was run for the ruling

On macOS only (rustc 1.101.0), in a scratch copy of the tracked tree at b894036 under `target/dr2-210/tree/`, with the prototype of this review copied into its `crates/pero-scheduler`, a build folder of its own, a time limit on every command and the output in `target/dr2-210/logs/`:

- `cargo metadata --offline`, once and without `--locked`, so that the lock file of the copy took the edges of the prototype crate. Every later command ran with `--locked --offline`. The tracked `Cargo.lock` was not touched.
- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first: 1 passed.
- `cargo test -p pero-acceptance --test scheduler_schedule`: 77 passed, 0 failed.
- The same with fault 55 seeded in the prototype: 77 passed, 0 failed. The survivor is confirmed against a second implementation.
- The same with a test of the second form of case 23 added in the scratch copy: 78 passed without the fault; with the fault 77 passed and the new test failed, as point 3 says. The premise of the test, the order of `active_runs`, held on the real file store.
- `cargo clippy --no-deps -p pero-acceptance --test scheduler_schedule -- -D warnings` on the copy with the added test: clean.
- In the worktree, two commands that write nothing: `cargo metadata --locked --offline` (passes) and `cargo fmt -p pero-acceptance -- --check` (no difference). The tree was clean afterwards.

Read and not run: the eleven test files in full, the author's section of the notes with its fault table, the statements of the specification and the rows of the test cases they name, the harness, and the kits of the earlier targets.

Not run, and not verified by anyone:

- The target on Linux against anything but the author's stand-in. No container was started for the ruling.
- The author's stand-in and its 65 faults: taken from the notes.
- That a command with `--locked` fails in the worktree without the lock line. It is what Cargo does; it was not tried.
- Whether a daemon can reach the state of the second form of case 23: argued in point 3, not shown.
- The tests against the code of the task, which does not exist yet.

### Left on disk by the ruling

- In the worktree, untracked and ignored: `target/dr2-210/` with `tree/` (the copy, the prototype with fault 55 and the scratch test) and `logs/`. Its build folder was removed with `cargo clean` (8,335 files, 1.5 GiB). Only `rm` can remove the rest. `target/dr1-210/` is as the section “Left on disk” above says.
- No container ran, and no folder was made on a Docker volume.
- `~/.pero` did not exist at the start and does not exist at the end.

### Slips and refused commands of the ruling

- No command was refused.
- One cargo command ran without `--locked`, the first `cargo metadata` in the scratch copy, as said above.
- `rustc --version` was asked once from the folder of the session and not from the worktree. It reads nothing of a tree and builds nothing.
