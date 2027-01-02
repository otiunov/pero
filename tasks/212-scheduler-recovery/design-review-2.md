Verdict: approved

# 212-scheduler-recovery: design review 2

Reviewed: `spec.md`, `test-cases.md`, `notes.md` and the section “212-scheduler-recovery” of `docs/open-questions.md` of design iteration 2 at 7bb6d8d, against `design-review-1.md`, the concept, `CLAUDE.md`, the rows of 210 and 211 for 300, the statements of 204 and 208 that the row of 304 cites, and the code on main at e30dee5.

In short. All seven findings of review 1 are closed, the two that blocked by the text and by runs of my own. The interface and the 44 cases of iteration 1 did not move. The two new cases can be written from the document, and all ten faults fail exactly the cases that the table names. Four new findings, all P3, for the backlog; two of them I resolve in the rows below. No P0, P1 or P2 is open, so nothing is missing for the approval.

## 1. The findings of design review 1

### F1 (P2, the moment at which the loop is spawned): closed

Where: D12; the comment of `recover` in 4.2 and 4.5; the last sentence of R26; R50; section 6, steps 5 to 7 and “Why this order”; the row of 300; A8; KL9; case 45; fault F10.

The order is fixed as the row of 210 had it: the loop of `Scheduler::run` is spawned only after `recover` has returned. Checked by a run of my own, with my implementation of review 1 and the start of case 36; the number is the runs created for the missed fire time:

| The loop of `Scheduler::run` | `ONE` | `HOOKS` |
| --- | --- | --- |
| spawned after `recover` has returned | 1 | 0 |
| spawned before, and polled before `recover` | 1 | 0 |
| spawned before, not polled before `recover` | 0, and no run is active afterwards | not run |

These are the numbers of review 1. Case 45, which I wrote from `test-cases.md` before I read the probe of the designer, passes; with its one line moved, the loop spawned before the recovery and not polled, it fails by the watchdog of `start a`.

### F2 (P2, KL5 and A8 named too few workflows): closed

Where: KL5 with (a) and (b); A8 in section 13 and in `docs/open-questions.md`; `test-cases.md`, section 1, “The history”; `spec.md`, section 10 and the table of section 17.

The text now says what the engine does. Checked by runs over the file history, loop spawned after the recovery, the start of case 36:

| The workflow, and how the found run closed | Runs | The history was asked |
| --- | --- | --- |
| one step, no hook, no list; success | 1 | not at all |
| one step, no hook, no list; failure | 1 | not at all |
| a `failed` list only; success | 1 | not at all |
| a `failed` and a `recovered` list; success | 0 | once; nothing is launched |
| a `failed` list only; failure | 0 | once; `notify_failed.0` is launched |
| no `notify` block, a default of the space for both events; success | 0 | once |
| three hooks; success | 0 | not at all; `on_success.0` is launched |
| three hooks; failure | 0 | not at all; `on_failure.0` is launched |
| an `always` command alone; success | 0 | not at all; `always.0` is launched |
| `notify.mode: replace` with no list, under that default of the space; success | 1 | not at all |

The first seven rows are the probes of the designer, run against my implementation; the row with the default of the space is the step that I had taken by reading in review 1. The last three rows are probes of mine for the forms that section 17 lists as taken by reading; each is as KL5 says. With `NoHistory` the workflow with both lists gets its run, which is why no case on the rig could have met it.

### F3 (P3, the fault table): closed

The rows F2, F3 and F7 are corrected, and `notes.md` withdraws the reason that it had given for case 7. I ran all ten faults against all probes; section 5 has the table. Every row is exact.

### F4 (P3, the row of 304): closed

The clause is gone from the row; R18, first row, says what `Engine::cancel` does with a run of a space that is not configured. Read against 204 CA6, HK5 and KL7.

### F5 (P3, R19): closed

“As its files read”, and what the views answer for a run state that does not read is left to 304.

### F6 (P3, the words of R45 for `Held`): closed

R12 and R45 give `Failed(AdoptError::Held)` a line of its own at `warn`; U5 holds it and U2 is narrowed. `AdoptError::Held` has public fields, so U5 can be written with an answer made by hand, as section 11 allows.

### F7 (P3, the second and the third key of R3): closed

Case 46, fault F9 and the sentence in RD3. The case, written from the document, passes; it fails under F9 and passes under F5, as the document says.

## 2. New findings

All P3. None blocks.

### N1. P3. The row of 300 leaves two things to “Beyond the row” that the board should carry

Where: `spec.md`, section 8, 300. Against: R50 (“with a checker of the engine whose answer is ready at once”); KL5, the third place; KL9.

The board gets the row and not the paragraph below it. Two sentences of that paragraph decide whether the test of 300 for the missed fire time can be trusted: nothing in `pero-scheduler` refuses the other order, and the step of that test has no result check. The row in section 6 of this review carries both; nothing else of it differs from the text of the specification.

### N2. P3. KL5 and A8 say of a notification default a little more than holds

Where: KL5 (“With a notification default of the space, (b) is every workflow of that space that does not replace the defaults”); A8 in `docs/open-questions.md` (“it is every workflow of the space that does not replace the defaults”). Against: KL5 (b) itself; `crates/pero-engine/src/run/close.rs`, which takes the list of one event.

The sentence holds for a default that has a list for the event of the close. A space whose default names `failed` alone takes nothing from a workflow whose run succeeded; the same with a list of the workflow is the third row of the table above. One more corner, read and not run: the close of a run that was resumed before the stop and fails again returns without a look-back. Both errors are on the careful side. “For the person” below says it exactly; in the documents it is three words for the backlog.

### N3. P3. Case 46: the order in which the case adds its addresses does not reach `recover`

Where: `test-cases.md`, case 46 (“added in this order: `team/h`, `alpha/z`, `team/b`”). Against: the bullet on F5 and F9 in section 10 of the same document.

The store of the bench sorts its answer: a probe printed `alpha/z`, `team/b`, `team/h` for that order of adding. So the case tells R3 from the list turned round and from the two later keys exchanged, and not from a sort by the run id alone, which the bullet and RD3 already say. The case is right as it stands; the row for the acceptance test author says what it can show.

### N4. P3. The order of D12 could be held inside the crate

Where: KL9. Against: D12; concept, “Intervals”.

Section 3.1 has the reasons for which KL9 may stand. For the backlog: a loop of `Scheduler::run` that gives way once after it has seen the release, before its first turn, stands behind the run tasks whatever the order of the assembly. I tried it in the scratch: the wrong order then starts the missed run, all 46 case probes pass, and the frozen target `scheduler_schedule` passes. It is a change of the merged loop of 210 and does nothing for KL5, so it belongs with the answer to A8 and not to this task.

## 3. The questions of this review

### 3.1 KL9: may the crate leave the order to the assembly

Yes. A type cannot hold it without taking away what 210 froze: `Scheduler::run` is public and its acceptance target calls it, and a `recover` that spawned the loop itself would break D9 and R11 and still leave `run` public. A check cannot see it: at its first poll a loop that was spawned before `recover` and not polled finds the schedule released, exactly as a loop that was spawned afterwards does. What remains is N4, which is not needed now.

The row of 300 is exact enough. It names the order twice, gives the reason, and asks for a test with a real daemon of the start that the other order spoils: in process that order creates no run for the missed fire time, and nobody has seen it with a real daemon yet (section 7). The order was already the row of 210; 4.5 and the comment of `recover` repeat it where the developer of 300 will read.

### 3.2 Case 45 and D12

Case 45 is a test of R50, the half of the order that this crate owns: given a loop that is spawned after `recover`, the workflow without a hook and without a list gets its run, over the file history, and the history is not asked. No case of this crate can fail for what the assembly does, because the case itself spawns the loop. What the case does hold:

- it fails when `recover` takes a turn itself (F10), when the schedule is not released (F3) and when the gate is not released (F2);
- the same case with the loop spawned before the recovery and not polled fails, so what it reads tells the two orders apart; it is the model, in process, of the test that the row asks of 300;
- with the loop spawned before and polled before the recovery it passes, as case 27 and the last sentence of R26 say.

It also guards the engine from this side: a later change that lets every close give way would fail it.

### 3.3 The start with a hook or a list is not frozen

That is right, and no statement is left without a test. R30 has the cases 34, 35, 36 and 45, and R50 has case 45. KL5 is not a promise of this task: it is what R30 and the engine’s close make of one start, and case 34 holds the same decision for a run that still counts at the first turn. A frozen case for it would fix an outcome that the concept’s “Intervals” speaks against, would hang on where the close of the engine gives way and not on anything in `recover`, and would be changed by one of the two answers to A8. The owner is named in both branches: the task that builds the answer, or 300 if the default stays.

What the person decides with A8: whether, at a start, the promise of the missed run outranks `on_overlap: skip` when the only run in the way has finished its steps and is only closing. What stays built either way: `recover`, its report and its error, the order of D12, the two releases, and the 46 cases; choice (b) may change the cases 34 and 35 through specification review and no other.

### 3.4 What did not move

- **The interface.** Compared line by line with iteration 1: in section 4 only the comment of `recover` and the comment lines of 4.5 changed. The signature, the three types and `RecoverError` are the same.
- **The 44 cases.** No row of the cases 1 to 44 changed. What changed in `test-cases.md`: the two paragraphs at the top, three sentences of section 1, U2, RD3, six rows of section 9, and in section 10 the first paragraph, three rows and the notes under the table; the rest is added.
- **The nine rulings of review 1.**
  1. The row: every text is answered; the detail of F4 is corrected, the sentence of the ruling on the run history is carried, and the row of 210 for 300 is kept again.
  2. The concept: the three states are held by the engine and shown through `recover`; only the markers are read.
  3. A1 and A2 stand, with what the person must know as review 1 listed it.
  4. A8 stands as the default of this task; its text now has its real extent (N2 for one sentence).
  5. The order at the start is sound; the one order that was not is excluded by D12.
  6. The interface stands.
  7. The test cases: 46, each with a probe that passes; every statement has a case, a unit case or a reading; every fault fails its row.
  8. Size: one pull request. Two cases and one unit case more.
  9. Rows: section 6, final.

## 4. For the person

Three entries of `docs/open-questions.md` are for you. Each names the default that is built, and nothing waits for your answer.

- **A1.** At a start the daemon can find a run that it cannot take up again, because a file of it is damaged or missing or because its space is no longer configured. As built, the daemon leaves that run alone and starts everything else. The run stays listed as active, nothing drives it, no limit counts it and nothing stops its processes. Only the log tells you, with one error line at every start. Until its processes have ended the limits count too little, and the next fire time can start a second run of that workflow beside it. A run that could not be taken up for a passing reason stays undriven until the next start or until someone cancels it.
- **A2.** When the damaged file is the run state or the context, no command of the first version can end that run. Its marker stays until someone repairs the file or removes the marker by hand in the data root; `pero prune` does not touch it.
- **A8.** The concept promises that after a downtime the most recent missed run of a workflow still starts. As built, a workflow loses that one run, without an error and without a notification, when three things come together: a run of it was in flight when the daemon stopped; the last step of that run ended while the daemon was down; and the workflow has a hook to run at that end, or a notification list for that outcome, its own or the default of its space. Such a run is still closing when the schedule takes its first look, and the default `on_overlap: skip` then skips the missed run. A space whose default names only `failed` loses nothing after a run that succeeded. `on_overlap: queue` avoids the loss, `notify.mode: replace` keeps the default of the space out of it, and a manual start before the next fire time gets the same interval. Keeping the promise for these workflows is a task of its own. Whichever way you decide, everything that 212 builds stays.

## 5. What I ran, and what I only read

Everything ran on macOS, offline and locked, in a scratch copy of the tracked files at 7bb6d8d under `target/dr2-212/` with its own build folder. Nothing ran on Linux. No target that starts a real wrapper was started, and the `pero` binary was never started.

- **My implementation of review 1**, with the line of R45 for `Held` at `warn` and the switches of the ten faults. `cargo test -p pero-scheduler`: 38 pass. `cargo clippy -p pero-scheduler --all-targets -- -D warnings`: clean. The frozen targets: `scheduler_limits` 96 pass, `scheduler_schedule` 78 pass.
- **The probe target of the designer of iteration 2**, copied, with a few of its helpers made visible to my own file and nothing else changed: all 57 pass against my implementation.
- **Nineteen probes of my own** in that target: the eleven of review 1, and eight new ones: case 45 as written and with its loop moved twice, case 46 and a print of what the store of the bench lists, all written before I read the probes of the designer for the two cases, and three for KL5. Without a fault every test passes but one, which must fail: case 45 with the loop spawned before the recovery and not polled. The first run had 73 tests, of which 72 pass; the last had 75, with that one left out and the three for KL5 added, and all pass.
- **A gross fault first**, a `recover` that does nothing: 71 of 72 fail; the one that passes does not call `recover`.
- **The ten faults**, each switched on and run against all probes:

  | Fault | Cases that failed | Against the table |
  | --- | --- | --- |
  | F1 | 18 to 23, 25, 34 | the same |
  | F2 | 1 to 25, 27, 35, 37 to 43, 45, 46 | the same |
  | F3 | 1, 3, 4, 6, 8, 18, 19, 26 to 36, 45, 46 | the same |
  | F4 | 6 | the same |
  | F5 | 2, 6, 7, 18, 19, 24 | the same |
  | F6 | 18 to 23, 25, 34 | the same |
  | F7 | 5, 6, 7, 10, 11, 12, 13 | the same |
  | F8 | 4 | the same |
  | F9 | 46 | the same |
  | F10 | 36, 45 | the same |

  Probes that are not cases fail as `notes.md` says: p49 under F1 and F6, p27, p28 and p49 to p57 under F3, and p51, p53, p54 and p57 under F10.
- **After the faults**, no fault: the 75 tests of the last run, named above.
- **The give-way of N4**, as a switch in the scratch copy of `scheduler.rs`: 75 of 76 pass, and the one that fails is the probe of the designer that asserts the skip of the wrong order; `scheduler_schedule` 78 pass.
- **Two comparisons of documents**: the lines of `spec.md` and of `test-cases.md` of iteration 1 that are not in iteration 2 word for word, 28 and 18 lines; section 3.4 rests on them and on the whole diff, which I read.

Only read: the changed parts of the four documents in full, the rows of 210 and 211 for 300, 204 CA6, HK5 and KL7, 208 RC6, `crates/pero-engine/src/run/close.rs`, `notify.rs` and the `AdoptError` in `error.rs`, `crates/pero-scheduler/src/scheduler.rs` in the part of the loop, and the harness file `tests/acceptance/src/within.rs`.

## 6. Rows for the board

Final. Each is one paragraph in board form. The row of 300 differs from the text in section 8 of the specification by two clauses (N1); the rows of 212 differ by what this review ran and by N3; the row of 304 is the text of the specification.

### 300

“From 212 design 2: the recovery is one call, Scheduler::recover, on the Scheduler whose starter is the LimitedStarts of 211. The engine and the scheduler are built over the same Rc of the file store. The order at the start is: the gate and the LimitedStarts around the engine, the first pass of 222, Scheduler::load, Scheduler::changed for what the first pass removed, then Scheduler::recover, awaited to its end exactly once, then spawn_local of Scheduler::run, then the socket. The loop of Scheduler::run is spawned only after recover has returned, as the row of 210 orders: a loop that is spawned between load and recover takes its first turn before the run task of any adopted run was polled, and with max_runs 1 and on_overlap skip a fire time that was missed is then skipped beside a run whose last step had ended while the daemon was down. Nothing in pero-scheduler refuses the other order, so the assembly and its test hold it. No command is served before recover has returned, and the socket is opened without waiting for Limits::is_open. An error of recover, which means that the list of the markers could not be read, ends the start with the exit code 1 like an error of load; an Ok whose report holds failed adoptions does not. Nothing else in the daemon calls Engine::adopt, Limits::adopted, Limits::release or Scheduler::release. The acceptance tests of 300 show a real daemon process that is stopped while a step runs and started again: the step is not started a second time and its run ends; a step that ended while the daemon was down; a step whose wrapper was killed meanwhile, with and without safe_to_restart; the error line in the log for a run whose adoption failed; and a fire time that passed while the daemon was down beside a run whose last step ended meanwhile, in a workflow without a hook, without a result check and without a notification list of its own or of its space: the run of that fire time is started. The same start with a hook or a notification list is not frozen while A8 of 212 waits for the person.”

### 304

“From 212 design 2: no command takes part in the recovery, and the socket serves commands only after Scheduler::recover has returned, so a command never meets a run that is being adopted at the start. A run whose adoption failed keeps its marker, is held by no engine and is known to no gate; the views show it as its files read, and no answer says that it was not adopted. run_cancel and run_resume of such a run go to Engine::cancel and Engine::resume as for every run: a cancel gives the run up when its workflow copy or its step states are unusable, and both answer a typed error, which 304 maps, when its run state or its context is missing or does not read. A run of a space that is not configured is reached by no command (204 KL7). Limits::reserve counts every adopted run from the return of recover on, also while Limits::is_open is still false, so run_start and run_rerun need no wait for the gate. A resume of a run that was found in needs attention answers NotAtRest only while the run task of its adoption still watches an attempt or runs its attention close (208 RC6). daemon_status has no member for runs that were not adopted.”

### 212, for the acceptance test author

“From 212 design 2: the target tests/acceptance/tests/scheduler_recovery takes the five frozen support files in by path and unchanged, under the module names support, adopt_kit, cancel_kit, bench and own; they build together in one target with no clash of names, shown by a run. There are 46 cases. Every case is in process on the local test flavor with the ManualClock of the fixture, and none starts the pero binary or a real wrapper. The engine of the rig has NoHistory and the engine of the kit has the file store as its history; case 45 alone gives the engine of the rig the recording history of the kit, which passes every query on to the file store, and spawns the loop of Scheduler::run after the recovery with nothing awaited in between. What a case reads at the return it reads with nothing awaited after recover, and the reading of is_open at the return is not left out of the cases 20 to 23. A launch, and a state that is written after one, is waited for by its event under the watchdog and never read after a settling alone. In case 46 the store of the bench answers the three addresses in its own list order whatever the order in which the case adds them, so the case tells the order of R3 from that list turned round and from the two later keys exchanged, and not from a sort by the run id alone. No case shows a missed fire time beside a run with a hook or a notification list: A8 of 212 waits for the person.”

### 212, for the developer

“From 212 design 2: recover is one function in crates/pero-scheduler/src/recover.rs with the names of the specification, sections 4.2 to 4.4; RecoverError stands in error.rs. The fields store and starter of Scheduler become pub(crate) or get two accessors, and nothing else of scheduler.rs, limits.rs or start.rs changes. No await stands between the answer of Engine::adopt and Limits::adopted, between the last adopted and Limits::release, or between the two releases, and a list that cannot be read releases nothing. The addresses are sorted by the run id, then the space, then the workflow; the list of the store turned round is not that order (case 46). The line of the log for AdoptError::Held is at warn and promises no second try (R45). recover takes no turn of the schedule and spawns nothing. Nobody has run the unit cases U1 to U5 or the wording of the log lines, and nothing ran on Linux. An implementation of the design reviewer with this shape passed clippy with warnings denied, the 38 unit tests of the crate and the frozen targets scheduler_limits and scheduler_schedule, in design review 1 and again in design review 2.”

### 212, for the code reviewer

“From 212 design 2: RD1 to RD3 are held by reading alone, because two faults of the order cannot be seen over the file store: the StartedRuns handed to Limits::adopted in a second loop after the adoptions, and Scheduler::release called before the adoptions. RD3 also reads that the sort names the three keys of R3, because no case can tell a sort by the run id alone from it. The faults F1 to F10 of test-cases.md, section 10, are seeded one at a time, and each fails at least the cases that its row names; the designer ran all ten in iteration 2 against probes of all 46 cases, and design review 2 ran all ten against an implementation of its own and saw exactly the cases of every row fail. The log lines hold no secret value, and the line of a failed adoption names every source of the AdoptError.”

### For the follow-up list, not rows

“Of the unit tests that the code review of 210 left for 211 and 212, 212 takes none: the findings 3, 5 and 6 are about the schedule and not about the recovery, and stay on the list for the backlog.”

“When the person has answered A8 of 212: if the default stays, 300 gets one acceptance case more, the start with a hook or a notification list, in which the run of the missed fire time is skipped; if the promise of the missed run is to hold there as well, that is a task of its own in pero-scheduler and perhaps pero-engine, which freezes that start and may change the cases 34 and 35 of 212 through specification review. The findings N2 and N4 of 212 design review 2 go with it.”

### No other row

The failure test of the service setup stays with the task of `pero install`, as the specification says. I did not read the board.

## 7. What nobody has verified

- Anything on Linux, by the designer or by me.
- The unit cases U1 to U5 and the wording of the log lines: my implementation writes the lines, and no test reads them.
- D12 and R50 in a real assembly, with a real daemon process and a real wrapper: 300 does not exist yet. In particular nobody has seen that the close of the found run stays on the thread of the runtime with the checker and the secret provider that 300 will wire.
- The result check as a third place of KL5: main has no checker but `NoChecker`.
- Two corners of KL5 (b) that I read in `close.rs` and did not run: a run that was resumed before the stop, and a list one of whose entries had already run.
- A store that gives way inside its calls (KL6, KL7), and the two faults of the order that cannot be seen over the file store.
- `cargo fmt`, `scripts/check.sh` and the whole acceptance crate on a prototype; a recovery with more than three markers; the numbers of section 16 of the specification.
- How the fault F7 was seeded in iteration 1 when case 7 passed: `notes.md` says that it cannot be reconstructed.

## 8. Left on disk

Under `target/`, which git ignores; none can be removed without `rm`:

- `target/dr2-212/tree/`: the scratch copy with my implementation, the switches and the probes of this review;
- `target/dr2-212/out/`: 24 files, the outputs of the runs, three diffs and the two documents of iteration 1;
- `target/dr1-212/tree/` and `target/dr1-212/out/`, from review 1, untouched.

The build folder `target/dr2-212/build/` was cleared with `cargo clean` (12028 files, 2.4 GiB) and is gone. The scratch of the designer under `target/design1-212/` and `target/design2-212/` is as I found it; I copied its probe target and changed only the copy. `~/.pero` did not exist at the start and does not exist at the end, and `pgrep` finds no process of a wrapper.

## 9. Slips and refused commands

No command was refused. Two slips against the command rules, neither with a consequence:

- Two `git diff` commands printed more than I had expected, one of them sent with a stray option. The tool cut both outputs and kept them outside the scratch folder. I used neither and made the comparison another way.
- For that comparison I wrote the two documents of iteration 1 into `target/dr2-212/out/` and searched them with `grep` for the lines that iteration 2 no longer has. They are copies of committed documents and not the output of a run, but the rule names that folder, so it is said here.
