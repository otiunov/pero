# 210-scheduler-schedule: notes

## Design, iteration 1

### What was written

- `spec.md`: the specification, with the statements S1 to S58 and the crash rows K1 to K4.
- `test-cases.md`: 74 cases, 66 of them acceptance tests in one target, `tests/acceptance/tests/scheduler_schedule/`, all in process.
- `docs/open-questions.md`, section `## 210-scheduler-schedule`: the assumptions A1 to A11 and four lines for the main session.

### What was read

`CLAUDE.md`, the role file, `docs/concept.md` whole, `docs/later.md` whole. The merged code: `pero-engine` (`lib.rs`, `engine.rs`, `error.rs`, `gate.rs`, `launch.rs`, the head of `adopt.rs`), `pero-state` (`workflow_store.rs`, `store.rs`, `history_store.rs`, the error enums), `pero-contracts` (the clock, the time types, the workflow definition, the state documents of a workflow, `ScheduleStatus`), `pero-workflow` (`timetable.rs`, the exports), `pero-config` (`spaces.rs`), the system clock of `pero-platform`, the daemon and the backend of the skeleton in `crates/pero`, and the bench of `tests/acceptance/tests/engine_core`. The notes addressed to 210 in the specifications of 013, 016, 020, 102, 110, 111, 131, 134, 142, 159, 200, 203, 221 and 231, with design review 1 of 102 and of 111 and integration 1 of 102.

### How the notes addressed to 210 were answered

| Note | Answer |
| --- | --- |
| 102, R1 to R9, A13 and design review 1, finding 1 | D2: the interval is `Timetable::last_interval` of the fire time and is never joined. Nothing in this design uses the sentence that finding 1 showed wrong: the cases with a gap take their values from the fixtures WAW-3 and WAW-4. R8: D16 |
| 102, integration 1, point 5 | `0 0 30 2 *` cannot give a timetable (`CronError::NoDate`), so the workflow has no entry (case 61). A timetable that has no further fire time is case 62. An unknown zone: D10, A8 |
| 013 and 016, section 11; the question of 016 on the paused state | The scheduler takes `active` from `ScheduleStatus::new` (S5). It never writes or removes a paused state (S46) |
| 110, section 12 | The run id comes from the engine's clock; the scheduler hands over only the entropy (S10). The marker of a run exists from its creation, which D4 relies on |
| 111, section 12, and design review 1, finding 9 | The scheduler learns of a return through `changed`; a returned workflow is owed nothing (S45). The file is removed when a workflow leaves the schedule (D6) |
| 131 and 134, section 10 | The spaces are fixed while the daemon runs (D15). The periodic check is built by 222 and not by 210, which is already ruled by 134 design review 1, finding 4, and by 023, section 12, point 1 (iteration 2) |
| 023, section 12, the notes for 210 | Point 1: 210 has no timer for the periodic check. Points 2 and 3: a workflow that a reload keeps because its file cannot be read is a workflow like every other, which S5 keeps by reading only the accepted copy; a failed start of such a workflow is S48 (added in iteration 2) |
| 142, V6, and 231, R6 | S7, case 3 |
| 020, A9, and 159 | D14 confirms A9 of 020. The stub of 159 keeps its own decision D6, the empty interval for every manual run, and no task follows (iteration 2; the proposal of iteration 1 is struck) |
| 200, R9 and section 8; 203, section 8 | The seam `StartRuns` (4.1) and the notes for 211 and 212 in section 9 |
| 221, section 13 | The scheduler takes nothing from `Applied`: the handler calls `changed` and the scheduler reads the store (D8) |
| The memory of 100 workflows | D11, S56 and section 12 of the specification |

### What was run, and what nobody has verified

Nothing was built and nothing was run: no prototype, no test, no `cargo` command, nothing on Linux and nothing in a container. The only commands were `git`, `grep`, `ls` and `wc` in the worktree.

- The exact fire times and intervals of the test cases were worked out by hand and agree with the fixtures UTC-1 and WAW-1 to WAW-4 of `tasks/102-workflow-cron/spec.md`, which the acceptance tests of 102 hold on Linux and on macOS. The zone database of this machine was not asked.
- Checked by reading the code, not by running it: `CronExpr::parse` refuses `0 0 30 2 *` with `CronError::NoDate`; the export paths `pero_contracts::IntervalError` and `pero_engine::ResultChecker`; `pero-state` does not depend on `pero-workflow`, so the store takes the text `not a workflow` of cases 44 and 61 without reading it; the validation has `ValidationError::DuplicateStepId`, which case 69 uses as its example.
- Not shown by anything: that the implementation of `StartRuns` for `Engine` compiles with the bounds as written in 4.1; that `tokio::sync::Notify` and `select!` give S4 without the feature `rt`; the numbers of section 12.

### Left on disk

Nothing outside the files named above. No scratch file and no build folder was made; `target/design1-210/` does not exist. `~/.pero` did not exist at the start and does not exist at the end.

### Slips and refused commands

None.

## Design, iteration 2

Against `design-review-1.md` (changes requested: one P1, two P2, eleven P3). Statement and case numbers are as they were; `spec.md` has a section "Changes in iteration 2" at its top with the place of every change.

### How each finding was resolved

| Finding | Level | Resolution |
| --- | --- | --- |
| 1. A creation that was interrupted after the context was written loses the scheduled run | P1 | The remedy of the review is taken as it stands: no better one was found, because the existence of a run is exactly what the run state says (110, K1), and `load` may not take a run. S20 reads `run_state` first; a run whose state is `None` raises no mark and its context is not read. S22: an `Err` of `run_state` is a run that exists. S19 has the order of the writes of `create_run`, row K2 as the whole window between the marker and the run state, and the windows in words. D3 and D4 say "a run that exists". Cases 18, 21 and 24 have the new call counts; case 75 is the case of the review; case 76 shows the `Err` of `run_state` |
| 2. `ManualIntervalError` fails the lint `result_large_err` | P2 | 4.4: the source of `Read` is `Box<ReadWorkflowError>`, as `pero_engine::StartRunError` has it; no `allow`, no `expect` |
| 3. Seven statements have no case that can fail | P2 | All cases of the review are taken with their values: 77 (S4, S13), 78 (S4, S14), 79 (S24), 80 (S41, `timezone` only), 81 (S9 without a mark, S18, S26, S38 second half). Case 7 says that the entropy source was not called, case 15 names the entropy 8, case 22 names the interval of its manual run. Case 16, which could not be built, and case 74 are removed; their numbers stay unused. REC can wait inside `start_scheduled`; FS can answer `None` from `run_state`. The last paragraph of `test-cases.md` no longer says that S38 needs a clock before 1970 |
| 4. K5 is not narrow; when the retry comes | P3, taken | S23 says when the next turn comes; K5 states the window, up to a day for a lone daily workflow; it is an entry for the person with A2; the word narrow is gone. The window itself is not shortened |
| 5. A first file that could not be written | P3, taken | K14 |
| 6. The file of a workflow that the first pass of a start removed | P3, taken | The rows of 222 and 300 in section 9; K15 for the case that the call is missing |
| 7. 222 cannot call `changed` | P3, taken | Section 9, the rows of 222 and 300; A10 in `docs/open-questions.md` |
| 8. "Is replaced by this" | P3, taken | Removed; 134 design review 1, finding 4, and 023, section 12, are cited; the table above lists 023 |
| 9. The follow-up in `pero-api` | P3, taken | Struck from section 9, section 10, A6 and the line for the main session; the stub keeps 159 D6 |
| 10. D7 and K8 differ by an accident of the mechanism | P3, taken as words only | K8 and A4 name the rule that holds both ways and what it gives up: the missed run of a daemon that was down at a fire time and finds a changed schedule. The behaviour and case 34 are unchanged; the choice is the person's |
| 11. The answer of 304 for an unknown zone | P3, taken | The row of 304 leaves it to 304 |
| 12. A name lost with a dropped turn | P3, taken | S40, last sentence; read with case 73 |
| 13. A space that could not be listed | P3, taken as a listed limit | K6. The name is not kept for a later turn |
| 14. 102 R1 | P3, taken | 102 R2 in D10 and in A8 |

`test-cases.md` now has 79 cases under the numbers 1 to 81: 73 acceptance tests, 2 unit tests (63, 71) and 4 readings (5, 64, 72, 73).

Left for the backlog, on purpose: shortening the window of K5 and of K14 (finding 4, second remedy); the rule that makes D7 hold at a start (finding 10); a retry of a failed listing of a space (finding 13, second remedy).

### What was run, and what nobody has verified

Nothing was built and nothing was run in this iteration either: the offer of a prototype under `target/design2-210/` was not used, because every changed statement and every new case but one was shown by the prototype of the review. The commands were `git`, `grep`, `ls` and `wc` in the worktree. The scratch of the review under `target/dr1-210/` was not read and not touched.

- Taken from the review as shown: the remedy of finding 1 (its probe `context-without-run`), the boxed source, the cases 75 and 77 to 81 and the additions to the cases 7, 15 and 22, the memory numbers of section 12.
- Shown by nothing: case 76; the call counts of the cases 18, 21 and 24 in the form they have now, of which the review says only that case 18 changes; that case 75 sees exactly one call of `run_state`; the time and the CPU of a turn; the 30 MB of the whole daemon.

### Left on disk

Nothing of this session beyond the edited files. `target/design2-210/` does not exist. What the review left under `target/dr1-210/` is listed in `design-review-1.md` and is as it was. `~/.pero` did not exist at the start and does not exist at the end.

### Slips and refused commands

None.
