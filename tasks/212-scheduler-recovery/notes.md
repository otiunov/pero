# 212-scheduler-recovery: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, this file, and the section “212-scheduler-recovery” at the end of `docs/open-questions.md`. Nothing else in the repository was changed: no code, no test, no contract.

### What the design rests on

Read on main at e30dee5: the row of the task (the copy that the main session left under `target/main-session/`), `CLAUDE.md`, the concept (“Process tracking”, “Daemon supervision”, the limits and the schedule), the approved specifications, test cases, design reviews and notes of 200, 203, 204, 207, 208, 210 and 211, the code of `pero-scheduler` and `pero-engine`, the run store in `pero-state` and `pero-contracts`, and the frozen support files of the acceptance targets `engine_core`, `engine_adopt`, `engine_cancel`, `engine_resume`, `scheduler_schedule` and `scheduler_limits`.

The engine already does the whole of “finished, still alive, lost” for one run, in `Engine::adopt` and the run task of an adopted run (203, 204, 208). The gate of 211 already has the two calls that a recovery needs (`adopted`, `release`), and the schedule of 210 the one (`release`). So the task is the one function that joins them in the right order, the decision of what becomes of a failed adoption, and the acceptance tests that show the three merged parts together at a start.

### The prototype

A throwaway copy of the tracked files at e30dee5 under `target/design1-212/tree/`, built offline and locked into a build folder of its own under `target/design1-212/build/`. macOS only. It is not the implementation, and the developer does not read it.

- `crates/pero-scheduler/src/recover.rs` with the signature of the specification, section 4, the module and the exports in `lib.rs`, and the two fields of `Scheduler` made `pub(crate)`.
- A probe target `tests/acceptance/tests/probe212/` (`main.rs`, `more.rs`, `third.rs`) that takes the five frozen support files in by path under the module names of `test-cases.md`, section 1, with 46 probes: one for each acceptance case 1 to 44, and two that only print what they find, for KL5.

What ran, each as one command with a time limit, the output in a file under `target/design1-212/out/`:

| Run | Result |
| --- | --- |
| `cargo test -p pero-scheduler` with the prototype | 38 unit tests pass |
| The frozen targets `scheduler_limits` and `scheduler_schedule` with the prototype | 96 and 78 tests pass |
| `cargo clippy -p pero-scheduler --all-targets -- -D warnings` | clean |
| `cargo clippy` on the probe target | a lint in the probe code only, none in the five support files |
| The probe target, last run, after every fault was taken out | 46 pass |
| The probe target with each of the eight faults of `test-cases.md`, section 10 | the cases listed there fail, the others pass |

The two probes for KL5, with the loop of `Scheduler::run` after the recovery: a workflow of one step whose run ended while the daemon was down gets one run for the missed fire time; the same workflow with an `on_success` command gets none, and the command of the found run is launched. That is what KL5 and A8 say.

Probe and case: p01 is case 1, p09 2, p37 3, p26 4, p15 5, p07 6, p38 7, p08 8, p39 9, p40 10, p24 11, p41 12, p36 13, p45 14, p46 15, p17 16, p18 17, p02 18, p03 19, p04 20, p05 21, p29 22, p30 23, p06 24, p19 25, p31 26, p32 27, p10 28, p11 29, p44 30, p33 31, p12 32, p13 33, p14 34, p34 35, p35 36, p43 37, p20 38, p21 39, p16 40, p42 41, p22 42, p23 43, p25 44; p27 and p28 are the probes for KL5.

### What the probes corrected in the design

- A run that is created through the store of the fixture is recorded as the event `create`, not as `run queued`. The first probes counted `run queued` and so asserted nothing about new runs; they were corrected, and `test-cases.md` names `fixture.count("create")`.
- `Engine::resume` of a run that was found in needs attention answers `Ok` once the tasks have settled after the recovery, and also right after the recovery: the run task of the adoption comes to rest in its first poll, before the task of the resume runs (208 RE3). A first draft of case 37 expected `NotAtRest`; the case now settles and expects `Ok`, and `NotAtRest` is left to the frozen cases of 208.
- Under the fault F1 a case with a ready step in the newer run fails only at the reading of `is_open()` at the return. So that reading stays in the cases 20 to 23 (`test-cases.md`, section 10).
- Under the fault F7 the probe of case 7 passed while that of case 6 failed. Both read the active runs after the launch of the step of the good run. The likely reason, which no run checked, is the order: in case 7 the failing run is the later one, so its cancel need not have ended when the launch of the older run is seen. The table lists what was seen to fail, so case 7 is not in the list of F7. **Corrected in iteration 2:** this entry is wrong. With the fault seeded as the table words it, case 7 fails as well, and the reason given here does not hold; see “The fault F7 and case 7” below.

### Not verified

See the specification, section 17. In short: nothing ran on Linux; `cargo fmt`, `scripts/check.sh` and the whole acceptance crate were not run on the prototype; no target with a real wrapper was started and the `pero` binary was never started; the unit cases U1 to U4 and the wording of the log lines have no probe; a store that gives way inside its calls was not tried.

### Checks around the work

- `ls -d ~/.pero` at the start and at the end: the folder does not exist.
- `pgrep -fl "pero wrapper"` at the end: nothing found.
- `df -h /System/Volumes/Data` before the builds: 94 GB free.
- No command was refused.

### Slips

- Once an output file under `target/design1-212/out/` was read with `grep` and not with the file reading tool. Nothing followed from it.
- The first probes held the empty assertions on `run queued` described above; they were found by a probe that failed and corrected before the cases were written down.

### Leftovers

The build folder of the prototype was cleared with `cargo clean` (19539 files, 2.7 GiB) and is gone. What is left can only be removed with `rm`, so it stays, under the ignored `target/` of the worktree, and goes with the worktree when the main session removes it:

- `target/design1-212/tree/`: the copy of the tracked files with the prototype and the probe target;
- `target/design1-212/out/`: 29 output files of the runs above.

`target/main-session/` is the main session’s and was only read.

## Design, iteration 2

Design review 1 (`design-review-1.md`) asked for changes: two findings at P2 and five at P3. All seven are resolved in `spec.md`, `test-cases.md` and the section “212-scheduler-recovery” of `docs/open-questions.md`. Nothing else in the repository was changed: no code, no test, no contract. The interface of section 4 of the specification is as in iteration 1, and no case of iteration 1 changed.

### Changes in iteration 2

For each finding: how it was resolved, and the sections, rules and cases that changed. “Spec” is `spec.md`, “cases” is `test-cases.md`.

| Finding | How it was resolved | Spec | Cases | Elsewhere |
| --- | --- | --- | --- | --- |
| F1, P2: the moment at which the loop of `Scheduler::run` is spawned was left free | The order is fixed: the loop is spawned only after `recover` has returned. One statement and one case were added for the workflow that then gets its missed run | Section 1, the line of 300. D12, new. 4.2, the comment of `recover`. 4.5. R26, the last sentence. R50, new. Section 6, steps 5 to 7 and “Why this order”. Section 8, the row of 300 and “Beyond the row”. Section 9, the row “210, its row of 300”. A8 in section 13. KL9, new. Section 17 | Case 45, new, in section 6. Section 9, the rows R11, R30 and R50. Section 10, the fault F10 and the paragraph on D12 | `docs/open-questions.md`: A8 and the entry on the rows |
| F2, P2: KL5 and A8 named too few workflows | Both now say what holds: a hook of the close that is due, or a notification list for the event of the close, the workflow’s own or the default of its space, whether or not a notification fires. The sentence of the ruling on the run history is carried in the test cases, with the history of every engine and with what no case shows and who shows it. No case freezes the start with a hook or a list, because A8 asks the person exactly that; case 45 freezes the start without either, over the file history | KL5, rewritten with (a) and (b) and the possible third place. A8 in section 13. Section 9, the last row. Section 10, the paragraph “What no case of this task shows, and who shows it”. Section 8, the row for the acceptance test author. Section 17, the table of runs | Section 1: “The history”, new; the stage, item 2. Case 45 | `docs/open-questions.md`: the introduction and A8, rewritten in plain words |
| F3, P3: three rows of the fault table were short, and the reason in these notes for F7 was wrong | All ten faults were run again against probes of all 46 cases, and the table says what was seen. The row of F2 gained 14 and 15, the row of F3 gained 30, the row of F7 gained 7. The sentence about three probes that came later is gone. The wrong entry above is marked and corrected below | Section 8, the row for the code reviewer. Section 17 | Section 10: the first paragraph, the rows F2, F3 and F7, the list under the table | This file: the entry under “What the probes corrected in the design”, and “The fault F7 and case 7” |
| F4, P3: the row of 304 said that a cancel answers a typed error for a space that is not configured | The clause is dropped. The row says that such a run is reached by no command | R18, the first row of the table. Section 8, the row of 304 and “Beyond the row” | None | None |
| F5, P3: R19 said that the views show every such run with the status of its run state | “As its files read”; what the views answer for a run state that does not read is 304’s | R19. Section 8, the row of 304 and “Beyond the row” | None | None |
| F6, P3: the words of R45 did not fit `AdoptError::Held` | `Held` has a line of its own, at `warn`, which says that the engine already holds the run and promises no second try | R12. R45. Section 8, the row for the developer | U5, new. U2, narrowed to the other errors. Section 9, the rows R12 and R45 | None |
| F7, P3: the second and the third key of R3 had no case | One case with three addresses of one run id, and a line in RD3 for the sort that no case can tell from R3 | None: R3 is unchanged | Case 46, new, in section 2. RD3. Section 1, the sentence on the bench. Section 9, the rows R3 and R9. Section 10, the fault F9 and the entry on F5 and F9 | None |

Changed beyond the findings, each small:

- Section 8 of the specification has a new part “212 itself”, with the three rows that the review drafted for the acceptance test author, the developer and the code reviewer, brought in step with this iteration.
- The fault F10, a turn of the schedule taken inside `recover`: R11 excludes it, and the cases 36 and 45 now show it.
- KL5 names a possible third place at which a close gives way, the result check of the step whose result was found. The only checker on main outside the unit tests of the engine is `NoChecker`, so it is reasoned and not run. R50 names the checker in its condition, and “Beyond the row” of 300 asks for a step without a result check in the test of the missed fire time.
- The line of R45 for `Held` says “holds” and not “drives”: the engine answers `Held` also for a run that it holds at rest.
- `test-cases.md`, section 1, says that an `AdoptError` is named by its variant alone: `AdoptError::Held` is a variant with a field.
- The numbers: 46 acceptance cases (44), 5 unit cases (4), 3 readings (3), 10 faults (8). The statements R1 to R50 (R49); D1 to D12 (D11); KL1 to KL9 (KL8). A1 to A10 are the same ten; A8 is wider.

### The fault F7 and case 7

Iteration 1 said that the probe of case 7 passed under F7 and gave a reason for it. Design review 1 did not reproduce the pass. In iteration 2 the fault was seeded again as the table words it, `Engine::cancel` as `Actor::Daemon` awaited after every failed adoption, inside the loop. The probes of the cases 5, 6, 7, 10, 11, 12 and 13 fail, which is what the reviewer saw. In both orders the run that is cancelled ends in the first poll of its run task, before the launch of the other run is seen, so its marker is gone. How the fault was seeded in iteration 1 when case 7 passed cannot be reconstructed: the source of that seeding was not kept. The reason given then was an inference that no run had checked, and it was wrong.

### The prototype of iteration 2

A copy of the prototype of iteration 1, under `target/design2-212/tree/`, with a build folder of its own under `target/design2-212/build/`, offline and locked, macOS only. Changed against iteration 1: the types have the names of the specification, sections 4.3 and 4.4, `RecoverError` stands in `error.rs`, the line of the log for `Held` is at `warn`, and the ten faults are switches that are read at run time, so one build served every run. The probe target has a fourth file with the probes for D12 and KL5.

Probe and case, added to the list of iteration 1: p47 is case 45 and p48 is case 46. p49 to p57 are not cases: they assert what the order of D12 and KL5 say (the table of the specification, section 17). p27 and p28 are the two of iteration 1 that only print.

What ran, each as one command with a time limit, the output in a file under `target/design2-212/out/`:

| Run | Result |
| --- | --- |
| The probe target, no fault (`probe-1.txt`) | 57 pass |
| The probe target with each fault F1 to F10 (`fault-1.txt` to `fault-10.txt`) | the cases of `test-cases.md`, section 10, fail and the other cases pass |
| The probe target, no fault, after the fault runs (`probe-2.txt`) | 57 pass |
| `cargo test -p pero-scheduler` with the prototype (`unit-scheduler.txt`) | 38 unit tests pass |

Under some faults probes that are not cases fail as well: p49 under F1 and F6, all of p27, p28 and p49 to p57 under F3, and p51, p53, p54 and p57 under F10. They are not in the table of the faults, which lists cases.

Shown by a run, and reasoned:

- **F1.** Run: the loop spawned after `recover` creates the run of the missed fire time (p47, case 45); spawned before and polled before it, the same (p57); spawned before and not polled, no run is created and no run is active afterwards (p49). Reasoned: that the assembly will meet exactly the third order when it spawns early, from G6 and G7; no assembly exists.
- **F2.** Run: the eight rows of the table in the specification, section 17, among them the default of the space, which design review 1 had taken by reading, and a close that failed, with and without a list. Reasoned, from `crates/pero-engine/src/run/close.rs` and `notify.rs`: a hook of `on_failure` or `always` after a failure, an `always` command alone after a success, and `notify.mode: replace` under a default of the space. Reasoned and not runnable: the result check as a third place.
- **F3.** Run: all ten faults against probes of all 46 cases.
- **F4 and F5.** Read: `Engine::cancel` has no error for a space that is not configured (`crates/pero-engine/src/cancel.rs`; 204 CA6, HK5, KL7). Nothing was run for them; the probe of case 42 shows the run with a cancel request in such a space.
- **F6.** Run: the prototype writes the line at `warn`, and the probe of case 5 passes with it. Not run: no probe reads a log line, so U5 is unverified like U1 to U4.
- **F7.** Run: p48 (case 46) passes; of the two faults of the order it fails under F9 and passes under F5. Reasoned: a sort by the run id alone that keeps the order of equal ids gives the order of R3 over a store that answers in `list_order`.

Not run in iteration 2: anything on Linux; `cargo fmt`, `scripts/check.sh` and `cargo clippy` on this prototype, which carries the switches of the faults; the frozen targets `scheduler_limits` and `scheduler_schedule`, which ran in iteration 1 and in design review 1 against the same shape; the whole acceptance crate; any target with a real wrapper; the `pero` binary.

### Checks around the work, iteration 2

- `ls -d ~/.pero` at the start and at the end: the folder does not exist.
- `pgrep -fl "pero wrapper"` at the end: nothing found.
- `df -h /System/Volumes/Data` before the build: 99 GB free.
- No command was refused.
- The scratch of the design reviewer under `target/dr1-212/` was not opened; of the review only `design-review-1.md` was read.

### Slips, iteration 2

- The switch of the fault F7 first stood only in the arm of the errors other than `Held`, so case 5 would not have met it. It was moved to every failed outcome before the first run of the faults; no result came from the first form.
- The wrong reason for case 7 under F7, from iteration 1, described above.
- One search of the documents for leftover wording of iteration 1 was written too wide and matched many lines of other sections of `docs/open-questions.md`. Its output was cut off by the tool and not used, and the search was repeated over the two task documents alone.

### Leftovers, iteration 2

The build folder `target/design2-212/build/` was cleared with `cargo clean` (9671 files, 2.0 GiB) and is gone. What is left can only be removed with `rm`, so it stays, under the ignored `target/` of the worktree, beside the leftovers of iteration 1:

- `target/design2-212/tree/`: the copy of the tracked files with the prototype and the probe target of iteration 2;
- `target/design2-212/out/`: 15 files, the 13 outputs of the runs above and two diffs of the documents that were read before the commit.
