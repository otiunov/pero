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
