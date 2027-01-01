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
| 131 and 134, section 10 | The spaces are fixed while the daemon runs (D15). The timing of the periodic check is not 210's: the note for 222 in section 9 |
| 142, V6, and 231, R6 | S7, case 3 |
| 020, A9, and 159 | D14 confirms A9 of 020. The stub agrees for a workflow without a schedule and differs for one with a schedule: the task `1NN-api-stub-manual-interval` in section 10 |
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
