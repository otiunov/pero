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

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` as design review 2 approved them, before any code of the task. The branch was first updated with main: merge commit `d377a40` (main at `18b3f04`), a clean merge. The prototype and the scratch of the design reviewer under `target/dr1-210/` were neither listed nor opened.

The tests do not compile in the worktree until the developer has written the items of section 4 of the specification. They were checked against a stand-in of my own in a scratch copy (see “What I ran”). They were not to be recorded as frozen before the design reviewer had ruled on the two lists below, “Assertions beyond the words of the cases” (12 entries) and “Decisions” (19 entries), and on the proposal for the one surviving fault that is not a survivor by design.

**The ruling** is the section at the end of `design-review-2.md` that starts at the line “Ruling: changes requested” (commit `e696501`). The twelve assertions, the nineteen decisions, the three deviations, the bench, the manifest line and the lock line stand as written. One change was asked, and it only adds: a second test of case 23, written from the case text of the subsection “The one change” of the ruling, which closes seeded fault 55. It is made in the commit after the ruling, which changes `tests/acceptance/tests/scheduler_schedule/crash.rs` (lines added only) and this file and nothing else. What this section says below is the state after that change; the runs of the first round are kept as they were, and the runs of the change are under “What I ran after the ruling”.

### Files

| File | What it holds |
| --- | --- |
| `tests/acceptance/tests/scheduler_schedule/main.rs` | new; the modules and what the target is |
| `tests/acceptance/tests/scheduler_schedule/support.rs` | new; the bench of section 2 of the test cases: FS, REC, the entropy source, the spaces, the workflow texts, the moments |
| `tests/acceptance/tests/scheduler_schedule/which.rs` | new; cases 1 to 4 |
| `tests/acceptance/tests/scheduler_schedule/fire.rs` | new; cases 6 to 15, 70 and 81 |
| `tests/acceptance/tests/scheduler_schedule/crash.rs` | new; cases 17 to 27, 75 and 76 |
| `tests/acceptance/tests/scheduler_schedule/start.rs` | new; cases 28 to 39 and 79 |
| `tests/acceptance/tests/scheduler_schedule/manual.rs` | new; cases 40 to 45 |
| `tests/acceptance/tests/scheduler_schedule/changes.rs` | new; cases 46 to 56 and 80 |
| `tests/acceptance/tests/scheduler_schedule/failures.rs` | new; cases 57 to 62 |
| `tests/acceptance/tests/scheduler_schedule/timer.rs` | new; cases 65 to 67, 77 and 78 |
| `tests/acceptance/tests/scheduler_schedule/engine.rs` | new; cases 68 and 69 |
| `tests/acceptance/Cargo.toml` | changed by one line: `pero-scheduler = { workspace = true }` under `[dev-dependencies]` (specification, section 8) |
| `Cargo.lock` | changed by one line: `"pero-scheduler",` in the dependency list of the package `pero-acceptance`, between `"pero-preflight",` and `"pero-state",`. Nothing else differs |

No other file under `tests/acceptance/` is changed: no frozen target, no file of the harness. The target is found by Cargo by its folder; the manifest has no `[[test]]` entry. No file of an earlier target is taken in with `#[path]`: the bench is the target's own. The four texts of the search of task 027 (`pero_exe`, `get_program`, `get_envs`, `current_exe`) are not in the target, also not in a comment, and neither are `todo!`, `unimplemented!` and `unreachable!`.

On `Cargo.lock`: the specification gives it to the developer “as far as the new dependencies of the two manifests change it”. The one line above is the edge that my manifest line needs, so that `--locked` holds on the branch from this commit on: `cargo metadata --locked --offline` passes in the worktree with it and names the target `scheduler_schedule`. The edges of `pero-scheduler` to its own dependencies are the developer's.

The target has 78 tests for the 73 acceptance cases: one test for each case, two for case 23 (the case as `test-cases.md` gives it, and the second form of the ruling) and five for case 44, one for each of its five errors. Before the ruling it had 77.

### Tests and their cases

The module is the file. Every test name starts with `case_<number>_`.

| Case | Test |
| --- | --- |
| 1 | `which::case_1_load_makes_the_entry_and_writes_the_file` |
| 2 | `which::case_2_only_active_schedules_get_an_entry_and_a_file` |
| 3 | `which::case_3_the_system_space_fires_with_the_daemon_setting_off` |
| 4 | `which::case_4_the_zone_is_that_of_the_schedule_or_of_the_space` |
| 6 | `fire::case_6_a_fire_time_starts_one_run_and_writes_the_file` |
| 7 | `fire::case_7_nothing_starts_before_the_fire_time` |
| 8 | `fire::case_8_a_handled_fire_time_is_not_started_again` |
| 9 | `fire::case_9_the_run_of_the_switch_to_summer_time_covers_23_hours` |
| 10 | `fire::case_10_the_run_of_the_switch_to_winter_time_covers_25_hours` |
| 11 | `fire::case_11_a_local_time_in_the_gap_fires_once` |
| 12 | `fire::case_12_a_local_time_that_comes_twice_fires_once` |
| 13 | `fire::case_13_due_runs_start_in_the_order_of_the_names` |
| 14 | `fire::case_14_only_the_latest_of_several_fire_times_starts` |
| 15 | `fire::case_15_a_clock_that_steps_back_starts_nothing_twice` |
| 17 | `crash::case_17_a_missed_fire_time_starts_once_after_release` |
| 18 | `crash::case_18_a_marker_without_a_run_counts_for_nothing` |
| 19 | `crash::case_19_an_active_scheduled_run_settles_its_fire_time` |
| 20 | `crash::case_20_a_later_missed_fire_time_still_starts` |
| 21 | `crash::case_21_a_workflow_that_is_not_behind_has_no_run_read` |
| 22 | `crash::case_22_a_manual_run_and_another_workflow_settle_nothing` |
| 23 | `crash::case_23_the_latest_active_scheduled_run_gives_the_file`, and for the second form of the ruling `crash::case_23_the_latest_fire_time_counts_whatever_the_order_of_the_run_ids` |
| 24 | `crash::case_24_only_the_runs_of_a_workflow_that_is_behind_are_read` |
| 25 | `crash::case_25_a_context_that_cannot_be_read_settles_nothing` |
| 26 | `crash::case_26_a_failed_write_of_the_file_is_tried_again` |
| 27 | `crash::case_27_a_later_write_replaces_the_one_that_failed` |
| 28 | `start::case_28_a_held_scheduler_starts_nothing_until_release` |
| 29 | `start::case_29_only_the_most_recent_missed_run_starts` |
| 30 | `start::case_30_the_file_of_a_first_load_is_the_mark_of_the_next` |
| 31 | `start::case_31_a_file_that_cannot_be_read_is_replaced` |
| 32 | `start::case_32_a_paused_workflow_loses_its_file_at_load` |
| 33 | `start::case_33_a_resume_after_load_starts_nothing_for_the_past` |
| 34 | `start::case_34_the_mark_of_the_file_is_used_with_the_new_schedule` |
| 35 | `start::case_35_a_missed_fire_time_in_a_gap_starts` |
| 36 | `start::case_36_load_fails_when_the_active_runs_cannot_be_listed` |
| 37 | `start::case_37_a_space_that_cannot_be_listed_leaves_the_others` |
| 38 | `start::case_38_a_file_that_ends_in_the_future_is_the_mark` |
| 39 | `start::case_39_a_space_switched_on_owes_nothing_for_the_past` |
| 40 | `manual::case_40_the_interval_ends_at_the_latest_fire_time` |
| 41 | `manual::case_41_the_interval_follows_the_zone_of_the_space` |
| 42 | `manual::case_42_off_paused_and_a_quiet_space_change_nothing` |
| 43 | `manual::case_43_no_schedule_gives_the_empty_interval_at_the_moment` |
| 44 | `manual::case_44_unknown_space`, `manual::case_44_no_workflow`, `manual::case_44_parse`, `manual::case_44_schedule`, `manual::case_44_read` |
| 45 | `manual::case_45_one_read_and_no_write` |
| 46 | `changes::case_46_changed_reads_nothing_and_two_calls_are_one` |
| 47 | `changes::case_47_changed_for_an_unknown_space_changes_nothing` |
| 48 | `changes::case_48_a_new_workflow_gets_an_entry_and_owes_nothing` |
| 49 | `changes::case_49_a_new_version_with_the_same_schedule_keeps_the_fire_time` |
| 50 | `changes::case_50_another_schedule_raises_the_mark_and_starts_nothing` |
| 51 | `changes::case_51_another_schedule_never_moves_the_mark_back` |
| 52 | `changes::case_52_a_pause_before_the_turn_stops_the_run_of_the_turn` |
| 53 | `changes::case_53_a_resume_starts_at_the_next_fire_time` |
| 54 | `changes::case_54_a_removed_workflow_loses_its_file_and_returns_as_new` |
| 55 | `changes::case_55_a_schedule_switched_off_and_on_owes_nothing` |
| 56 | `changes::case_56_an_unknown_zone_takes_the_entry_and_keeps_the_file` |
| 57 | `failures::case_57_a_failed_start_is_not_tried_again` |
| 58 | `failures::case_58_a_failed_start_is_tried_once_after_a_restart` |
| 59 | `failures::case_59_a_skipped_fire_time_is_settled` |
| 60 | `failures::case_60_a_failure_for_one_workflow_leaves_the_others` |
| 61 | `failures::case_61_workflows_that_cannot_be_scheduled_have_no_entry` |
| 62 | `failures::case_62_an_entry_without_a_next_fire_time_asks_for_nothing` |
| 65 | `timer::case_65_a_hundred_workflows_hold_one_sleep` |
| 66 | `timer::case_66_changed_wakes_run` |
| 67 | `timer::case_67_a_dropped_run_leaves_no_sleep_and_a_usable_scheduler` |
| 68 | `engine::case_68_the_engine_creates_the_run_and_a_restart_adopts_its_fire_time` |
| 69 | `engine::case_69_a_copy_that_is_not_valid_fails_at_its_start_alone` |
| 70 | `fire::case_70_two_schedulers_do_not_affect_each_other` |
| 75 | `crash::case_75_a_run_without_a_run_state_counts_for_nothing` |
| 76 | `crash::case_76_a_run_state_that_cannot_be_read_is_a_run_that_exists` |
| 77 | `timer::case_77_a_second_turn_waits_for_the_turn_in_flight` |
| 78 | `timer::case_78_a_change_during_a_turn_is_taken_up_by_the_next` |
| 79 | `start::case_79_a_change_told_while_held_is_taken_up_after_release` |
| 80 | `changes::case_80_a_change_of_the_zone_alone_is_another_schedule` |
| 81 | `fire::case_81_the_first_fire_time_of_the_range_starts_nothing` |

The cases 63 and 71 (unit) and 5, 64, 72 and 73 (reading) are not acceptance tests. The numbers 16 and 74 are unused.

### The bench in short

`support.rs` holds everything that the cases share. `Bench` is one `FileStore` in a temporary folder, a `ManualClock`, the `Spaces`, and **FS** (`Fs`) around the store. The scheduler, and in the cases 68 and 69 the engine, get FS and nothing else of the store; the test itself reads and writes through the `FileStore`, so the record of FS holds the calls of the code under test only. FS hands every call on, keeps the name and the subject of each, fails a named call (always, the next time only, or for one subject), answers `None` from `run_state` for a named run, and adds an address to the answer of `active_runs`, which it then puts back into the order of `RunRef::list_order` that the store promises. **REC** (`Rec`) records every `DueRun` with its entropy and answers as section 2 says; it can wait inside `start_scheduled`, and a test can wait for its call. `Entropy` gives 7, 8, 9 and counts. A test awaits only through `pero_acceptance::within`; no test sleeps and none reads the time of the system.

The seam of the row of the board: every space of the bench has its own `timezone` and `schedules_on` in its space file, and the main file is empty, so `Config` says “UTC, schedules on” throughout. A scheduler that took the zone from the configuration fails the cases 4, 9 to 12, 35, 37 and 41, and one that took the schedule default from it fails the cases 2, 3 and 39 (faults 7 and 8 below). Case 3 is the other way round: the main file has `schedules_on = false`, `team` inherits it, and the system space, added with `Spaces::add_system`, fires.

The tests need the zone `Europe/Warsaw` in the zone database of the system; on Linux that is the package `tzdata`. A bench on a system without it fails with a message that says so.

### What could not be written as the case gives it

Nothing is left out: every acceptance case has its test, with the values of the case. Three things are not literally as written, each also under “Decisions”:

- Section 5 says that every case starts with “a first scheduler that is gone”. The tests of that section build on disk what that scheduler and its crash leave and start with the new scheduler, as section 7 of the specification describes (“A crash is shown by building on disk what it leaves”). Where a case names what the first scheduler did (30, 58, 59), the test runs it and drops it.
- The cases 65 (a), 66 and 77 let a task run “once (`tokio::task::yield_now`)”. The tests give the runtime eight such turns. For a correct scheduler that changes nothing; a wrong one gets more room to do what the case says must not happen.
- Case 78 waits with `wait_for_pending(1)` as written, under the watchdog of the harness, so a scheduler that loses the wake ends the test after 60 seconds and does not hang it (design review 2, “Slips and refused commands”, the entry on case 78).

Two sentences of the specification have no acceptance test, by finding 19 of design review 2: `run_context` that answers `None` for a run that exists (S22), and a name that a dropped turn leaves for the next one (S40). They are the developer's unit tests.

### Assertions beyond the words of the cases

Each is narrower than a statement of the specification and was passed by my stand-in on both systems.

1. **Case 81: the values of finding 18 of design review 2.** After `load`, `next_fire_of(team, daily)` and `next_fire()` are `1970-01-01T03:00:00.000Z`; the first turn answers `1970-01-02T03:00:00.000Z` and leaves no file; the second answers `1970-01-03T03:00:00.000Z` and leaves the file `1970-01-01T03:00:00.000Z` to `1970-01-02T03:00:00.000Z`. Specification 4.2, S13, S15, S18; the finding says they may be asserted.
2. **Every read of “the file”.** `Bench::file` compares the whole document: besides the interval of the case, `format` is `LastInterval::FORMAT` and `space` and `workflow` are those of the workflow. S13.
3. **Case 28: no call of the store at all.** The case says “FS saw no read between them”. The test asserts that FS saw no call of any kind from before the first turn to after the second, with `changed` in between. S24 (“a turn does nothing”), S40 (“`changed` reads nothing and writes nothing”). It also asserts that `is_released()` is still true after the second `release` (4.2, “The second call does nothing”).
4. **Case 60: the order of the calls.** The case names the calls; the test asserts them in the order `team/a`, `team/b`, `team/d`. S14.
5. **Case 45: the answer, and the whole record.** The test asserts that the answer is `I(24, 25)` (S36, S37), and that the record of FS is exactly one call, `accepted_workflow` for `team/daily` (S35).
6. **Cases 18 and 21: when the counts hold.** The cases say how often `run_state`, `run_context` and `active_runs` were called, not when. Case 18 asserts its two counts after `load` and again after the turn; case 21 asserts its three after the turn, so over `load` and the turn together. S21; K2 (“its context is not read”).
7. **Case 49: the whole `DueRun`.** The case names four members; the test compares all six, with the space `team` and the workflow `daily`. S10.
8. **Cases 3, 22, 37 and 61: “no call for” another workflow.** Besides the one call that the case names, the test asserts that the record of REC holds exactly one call. The cases 37 and 61 assert `scheduled()` after `load` and again after the turn. S14, S49.
9. **Case 39: no call in either scheduler.** Also the first one, whose spaces have `team` off. S24, S28.
10. **Case 65: the sleep still stands after the runtime ran.** In (b), (c) and (d) the test waits with `wait_for_pending(1)`, gives the runtime eight turns and then reads `pending_sleeps()` and `next_deadline()`. In (c) the record of REC is exactly the one call for `w000`; in (d) the subjects of the 100 calls, sorted, are the 100 names. S3.
11. **Case 67: the end of the aborted task.** The test awaits the handle of the aborted task, which must end as cancelled, before it reads `pending_sleeps()`. S4.
12. **Premises of the inputs.** Not assertions about the scheduler, but a failure of one ends a test: the spaces of the bench are `quiet`, `team`, `waw` with the values of section 2; in case 3 the spaces are the system space and `team`, the setting of the daemon is off, `team` inherits it and the system space is on; in case 39 the first spaces have `team` off; the texts of case 2 parse; `not a workflow` does not parse (case 44); the text of case 69 parses and `check_bytes` refuses it; the turn that a case starts from made its one call (cases 8, 15, 51, 57 to 59, 26, 27). Test cases, sections 2 and 5.

### Decisions

1. **The first scheduler of section 5 is not run** (see above). Specification, section 7.
2. **Active runs.** `X(d)` and the other active runs are created with `RunStore::create_run` on the `FileStore`: id `RunId::new(started_at, 7)`, status `running`, no step state, the workflow bytes, the hash and the version of the accepted copy, `run_attempt` 1, no parameters. A scheduled one has `started_at: T(d)` and `started_by: daemon`. The manual run of case 22 is started at the clock of the case by the user `alice`, with the interval `I(24, 25)`.
3. **Who uses FS.** The code under test only (see “The bench in short”). Case 31, which fails `last_interval` in FS, therefore still reads the file for its assertion.
4. **What a failed call answers.** `StorageError::Read` with a made-up path and an `io::Error` of kind `Other`, converted into the error of the call. “FS fails `workflow_names` for `team`”, “`accepted_workflow` for `team/c`” and “`run_state` for `X(25)`” fail the call for that subject only; “FS fails `run_context`”, `last_interval`, `active_runs`, `accepted_workflow` (case 44) and `write_last_interval` fail every call of the name.
5. **The configuration files.** The main file is empty; `team` is `timezone = "UTC"`, `schedules_on = true`; `waw` is `timezone = "Europe/Warsaw"`, `schedules_on = true`; `quiet` is `timezone = "UTC"`, `schedules_on = false`. Case 3: the main file is `timezone = "UTC"`, `schedules_on = false`, the space file of `team` is empty, and the system space is added with `SystemValues::default()`. Case 39: a second folder of configuration files over the same data root, with `team` off.
6. **Who accepts and who pauses.** A workflow is accepted with `through: reload`, `accepted_by: daemon` and the time of the clock; a paused state is written with `changed_by` the user `alice` and the time of the clock; `remove_workflow` is called by `alice`.
7. **Case 2: the two files.** The case says that exactly two workflows have a file. The test asserts that those two have one and the four others have none, and not the interval of the two.
8. **Cases 11 and 12: the calls without values.** For a call of which the case gives no value (the first of each) the test asserts only that it is the one call of its turn; where the case gives the interval only (the fifth of 11, the second and the fourth of 12), only the interval.
9. **Case 45: the start.** The paused state is `paused: true`, the file is `I(20, 21)`, the moment is `2026-12-25T10:00:00.000Z`.
10. **Case 54: the paused state** `paused: false` is written before `load`.
11. **Case 36: “any store”** is a store with `team/daily` (D) accepted.
12. **One turn of the runtime is eight** (see above): `support::let_run`, in the cases 65, 66, 67, 77 and 78.
13. **Case 77: “has not completed”** is `JoinHandle::is_finished()` of turn B after those eight turns; the position in the record of FS is taken right after REC got its call.
14. **Cases 68 and 69: the engine.** `Engine::new` over FS with the spaces and the clock of the bench, `EngineSettings::new("/usr/bin:/bin", "testhost")`, a provider that knows no secret, and a launcher whose `start` answers at once and whose attempt has no process, a stopper that answers `NotSent` and a `wait` that never completes. The apps root of the bench exists. The first scheduler and the engine stay alive while the second scheduler of case 68 is loaded.
15. **Case 69: the text** is `WF(twice, D)` with the step `{id: only, run: "true"}` twice.
16. **Case 44: five tests**, one for each error; `Read` is shown with every `accepted_workflow` failing.
17. **`LoadError`** has one variant and is matched by it, without a second arm for another error.
18. **Shared starts.** The cases 66 and 67, 32 and 33, and 57 and 58 share a function that makes the start and asserts what the earlier case expects, so the later test fails with the earlier one.
19. **No file of an earlier target is taken in.** The launcher and the fixture of `engine_core/support.rs` are tied to its own space and workflow; the two small stand-ins of decision 14 are written here.

### The faults

The stand-in reads the name of one fault from an environment variable, so one build serves every run, and the target ran once for each. 65 faults were seeded: 64 fail at least one test, and 1 survives, number 64. Before the ruling 63 were caught and fault 55 survived as well; the second test of case 23 catches it. The first is the gross fault that must fail many. The counts of the table are those of the 77 tests of the first round; of the 65 faults only fault 55 was run again with the new test.

| # | Fault | Caught by the cases |
| --- | --- | --- |
| 1 | Gross: a turn never calls `start_scheduled` | 42 tests: 3, 6, 8 to 15, 17, 18, 20, 22, 25 to 30, 34, 35, 37, 49 to 51, 53, 57 to 62, 65, 67 to 70, 75, 77, 78, 81 |
| 2 | The file is written before the run is started | 57, 58, 60, 69, 77 |
| 3 | The mark is taken from the file only: `load` looks at no active run | 18, 19, 20, 23, 24, 68, 75, 76 |
| 4 | The context of a run without a run state counts: `run_state` is not asked | 18, 24, 75 |
| 5 | A resume (a new entry by `changed`) starts the missed run | 33, 48, 53, 54, 55, 56, 78, 79 |
| 6 | A step of the clock backwards starts again: due when the base differs from the mark | 15, 38, 51 |
| 7 | The zone of the configuration, not of the space | 4, 9, 10, 11, 12, 35, 37, 41 |
| 8 | The schedule default of the configuration, not of the space | 2, 3, 39 |
| 9 | The system space is skipped | 3 |
| 10 | Two missed runs at the start: the latest and the one before | 14, 20, 29 |
| 11 | A failed start ends the turn for the others | 60 |
| 12 | `run` polls: a short sleep after every turn, in place of one sleep until the next fire time | 65, 66, 67, 78 |
| 13 | A held scheduler starts runs | 28, 65, 79 |
| 14 | The oldest missed fire time, not the latest | 14, 20, 29 |
| 15 | The interval starts at the end of the file | 14, 20, 29, 34, 51 |
| 16 | A failed start is tried again in the next turn | 57, 58 |
| 17 | A failed write of the file is not tried again | 26 |
| 18 | A changed schedule does not raise the mark | 50, 80 |
| 19 | The file is kept at `load` for a workflow off the schedule | 32, 33, 39 |
| 20 | A skipped fire time is not settled | 59 |
| 21 | Every new version is taken as a new entry | 28, 49, 51, 60 |
| 22 | The space default wins over an explicit resume | 2 |
| 23 | A mark in the future is not trusted | 38 |
| 24 | A change of `timezone` only is not seen | 80 |
| 25 | Due runs are handled before the changes | 26, 49, 52, 60, 68, 77 |
| 26 | The file of a workflow whose zone is unknown is removed | 56, 61 |
| 27 | The entropy is taken for every entry, also without a start | 6, 7, 13, 15, 68 |
| 28 | `turn` answers the next fire time after the clock, not after the mark | 15 |
| 29 | A manual run raises the mark with its interval | 22 |
| 30 | The file is kept when a workflow leaves the schedule | 52, 53, 54, 55, 77 |
| 31 | A `changed` while held is forgotten | 79 |
| 32 | Turns overlap | 77 |
| 33 | A wake during a turn is lost | 78 |
| 34 | The mark follows the clock backwards | 15, 38 |
| 35 | An unknown zone falls back to UTC | 44 (`Schedule`), 56, 61 |
| 36 | An `Err` of `run_state` is a run that does not exist | 76 |
| 37 | The context is read before the run state | 18, 24, 75, 76 |
| 38 | The runs are looked at also when the mark is not behind | 21, 24 |
| 39 | One sleep for every entry | 65 |
| 40 | `manual_interval` reads the paused state | 45 |
| 41 | `manual_interval` answers the empty interval for a workflow off the schedule | 42, 45 |
| 42 | The engine starts the scheduled run as a manual one | 68 |
| 43 | Two calls of `changed` for one workflow are two take-ups | 46 |
| 44 | `max_runs` and `on_overlap` are not taken from a new version with the same schedule | 49 |
| 45 | Due runs are handled in the falling order of the names | 13, 60 |
| 46 | `load` starts the due runs itself | 17, 18, 20, 22, 25, 28, 29, 30, 34, 35, 58, 68, 75 |
| 47 | A fire time without an interval (S18) is started with an empty interval | 81 |
| 48 | A space that cannot be listed fails `load` | 37 |
| 49 | The paused state of a workflow off the schedule is removed | 32, 33, 54 |
| 50 | `manual_interval` at a fire time answers the interval before | 40 |
| 51 | `run` sleeps while the scheduler is held | 65 |
| 52 | Global state: the latest time that any scheduler of the thread has seen is the time of all | 70 |
| 53 | A file whose end is no fire time of the present schedule is taken as missing | 34 |
| 54 | The file repaired from an active run gets the interval of the timetable at the clock, not that of the context | 20 |
| 55 | Of the active runs only the first that raises the mark counts | 23, by its second test `case_23_the_latest_fire_time_counts_whatever_the_order_of_the_run_ids` only (none before the ruling) |
| 56 | `load` writes no file for a workflow without one | 1, 2, 7, 26, 30, 31, 39, 46, 47, 56, 57, 58, 60, 70, 77 |
| 57 | The second `release` holds the scheduler again | 28 |
| 58 | A copy that is not valid gets no entry | 69 |
| 59 | `changed` for an unknown space removes the entry of a workflow of that name | 47 |
| 60 | Every interval is 24 hours | 9, 10, 11, 12, 13, 35, 51, 62 |
| 61 | `active_runs` is called again for every run that is looked at | 24 |
| 62 | `manual_interval` answers `NoWorkflow` for a copy that cannot be read | 44 (`Read`) |
| 63 | The mark follows a new schedule backwards | 51 |
| 64 | A name is forgotten before its take-up | **none, by design** |
| 65 | Of the active runs the last one that is later than the file gives the mark, also when it lowers it | 23 |

The ten faults that the main session named are the numbers 2, 3, 4, 5, 6, 7 and 8 (the zone and the schedule default), 9, 10, 11 and 12. Fault 9 skips the system space whatever the setting is, and the faults 7 and 8 take the built-in values `UTC` and `true`, because a stand-in that is given only the `Spaces` cannot read the setting of the daemon; case 3 catches both forms.

The survivors of the first round, each with the proposal made then. The ruling closed the first: one fault survives, number 64.

- **Fault 55: closed by the ruling.** The design reviewer ruled that it is a fault and not an equivalent (ruling, point 3): S20 speaks of every active run and has no premise on the order of `active_runs`. The second form of case 23 is the ruling's own text, and the test `crash::case_23_the_latest_fire_time_counts_whatever_the_order_of_the_run_ids` is written from it: the file `I(22, 23)`, the run `X(25)`, and a second active scheduled run with the run id `RunId::new(2026-12-25T03:04:00.000Z, 7)` for `T(24)` with the interval `I(23, 24)`. It first asserts, on the file store, that the run with the later run id is listed first, then expects the file `I(24, 25)` and the next fire time `T(26)` after `load`. With fault 55 seeded it fails on the file, `I(23, 24)` where `I(24, 25)` is expected, and the 77 other tests pass. What follows is the proposal as it was made before the ruling. `RunStore::active_runs` answers in the order of `RunRef::list_order`, the later run id first, and the ids of `X(24)` and `X(25)` of case 23 are in the order of their fire times. So the first run that raises the mark is also the one with the latest fire time, and the fault does what the specification asks. It differs only when the run with the later id has the earlier fire time, which takes a clock that stepped back between two scheduled starts of one workflow that are both still active. The mirror of the fault, number 65, is caught. Proposal: the design reviewer rules it equivalent within the first version, and nothing changes; or case 23 gets a second form through specification review, with `X(25)` and an active scheduled run for `T(24)` whose run id is later than that of `X(25)` (for example `RunId::new(2026-12-25T03:04:00.000Z, 7)`), and the same expected file `I(24, 25)`. The test is not written.
- **Fault 64.** By design: the store of the bench never gives way inside a call, so a name that is forgotten before its take-up cannot be told from one that is forgotten after it. Design review 2, finding 19, and case 73, which reads it. Proposal: the unit test of the developer over a store whose call waits, as that finding says; no acceptance test.

### What I ran

Everything ran in a scratch copy of the tree, `target/acc-210/tree/`, made with `git checkout-index` from the index of the worktree with my manifest line and my lock line staged. The stand-in of `pero-scheduler` was written into the copy from the specification alone; nothing of it is committed and it is not for the developer. The build folder was `target/acc-210/build/`, through `CARGO_TARGET_DIR`. Every run had an explicit time limit and wrote to a file under `target/acc-210/logs/` or `target/acc-210/linux/`. At most one cargo command ran at a time. No `pero` process was started by hand, and `pero prune` was not run.

Where `--locked` cannot hold, and why: the lock file of the copy, and only that one, had to take the edges of the stand-in to its own dependencies (`log`, `pero-config`, `pero-contracts`, `pero-engine`, `pero-state`, `pero-workflow`, `thiserror`, `tokio`; ten lines, no new package, no new version). One `cargo metadata --offline` without `--locked` in the copy wrote them; `diff` of the two lock files shows exactly those lines. Every later command in the copy ran with `--locked --offline`. The tracked lock file differs from main by the one line named under “Files”.

In the copy on the Mac the test folder of the target is a link to the folder of the worktree, so that the tests that ran are the files that are committed. Cargo does not find a test folder that is a link, so the manifest of the copy, and only that one, names the target in a `[[test]]` entry. That the target is found by its folder is shown twice: `cargo metadata --locked --offline` in the worktree lists it, and the Linux run below uses the manifest of the worktree and the real folder.

**macOS** (rustc 1.101.0):

- `ls -d ~/.pero` at the start: no such folder. `df -h /System/Volumes/Data` before the first build: 116 GiB free.
- `cargo metadata --locked --offline` in the worktree, with the lock line: exit code 0, no warning.
- `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked --offline`, alone and first on the copy: 1 passed, 46 filtered out.
- `cargo test -p pero-acceptance --test scheduler_schedule --locked --offline`: 77 passed, 0 failed, in 0.28 s. Run twice without a fault, after the first build and again with the final files, after the fault series: 77 passed both times.
- `cargo fmt --all --check` on the copy: clean.
- `cargo clippy -p pero-acceptance --all-targets --locked --offline -- -D warnings` on the copy: clean. It lints the stand-in too; the stand-in has one `allow`, for `clippy::large_enum_variant` on a private type of its own.
- The fault series, `target/acc-210/faults.sh`: the target once for each of the 65 faults, 64 in one series and one in a second. The table above.

- `cargo clean` of the build folder at the end: 9174 files, 1.8 GiB removed; the folder `target/acc-210/build/` is gone.
- `ls -d ~/.pero` at the end: no such folder.

**Linux** (one container, `pero-linux-acc-210`; kernel 7.0.12-linuxkit, 12 processors, rustc 1.101.0, the tests as the ordinary user with uid 1001):

- Before it: `docker version` answered, `df -h /System/Volumes/Data` showed 112 GiB free. A container of another session was running and was left alone.
- The form: `docker run --rm --init` under an outer `timeout`, image `ubuntu:26.04`, the volumes `pero-linux-cargo` at `/cargo` and `pero-linux-target-137` at `/tgt`, `--tmpfs /t:exec,mode=1777`, the copy read-only at `/src`, the test folder and the manifest of the worktree read-only, `target/acc-210/linux/` for the two scripts and the output. None of `--privileged`, host network, `--cap-add`, `--security-opt`, `mount`, `unshare`; no new volume. Root in the container only installed `ca-certificates`, `build-essential`, `procps` and `tzdata`, made the user and the folder `/tgt/u210a`, and started the rest as that user.
- The tree that was built is a copy of `/src` in `/t/src`, without the link, with the real test folder and with the manifest of the worktree: the manifest there has no line that names the target (counted: 0), so the target was found by its folder. The zone file `/usr/share/zoneinfo/Europe/Warsaw` is that of the package `tzdata` of the image.
- `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked --offline`, alone and first: 1 passed, 46 filtered out.
- `cargo test -p pero-acceptance --test scheduler_schedule --locked --offline`: 77 passed, 0 failed, in 0.15 s.
- `cargo clean` of `/tgt/u210a/t`: exit code 0, 4034 files, 1.6 GiB removed.
- The container ended with exit code 0 and is gone (`docker ps -a` shows none of that name).

The format check, the linter and the fault series ran on the Mac only.

### What I ran after the ruling

The second test of case 23 was written from the case text of the ruling. The scratch of the design reviewer under `target/dr2-210/`, where a test of that form stands, was neither listed nor opened. The runs used the same scratch copy `target/acc-210/tree/` with the same stand-in, unchanged, and the test folder of the worktree through the link; the build folder `target/acc-210/build/` was built again from nothing. Every command had a time limit, ran with `--locked --offline` and wrote to `target/acc-210/logs/` (numbers 13 to 18) or `target/acc-210/linux2/`.

**macOS** (rustc 1.101.0):

- `ls -d ~/.pero` at the start: no such folder. `df -h /System/Volumes/Data` before the build: 121 GiB free.
- `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked --offline`, alone and first: 1 passed, 46 filtered out.
- `cargo test -p pero-acceptance --test scheduler_schedule --locked --offline`, without a fault: **78 passed, 0 failed**, in 0.32 s. Both tests of case 23 are among them.
- The same with fault 55 seeded in the stand-in: 77 passed, 1 failed. The one that fails is `crash::case_23_the_latest_fire_time_counts_whatever_the_order_of_the_run_ids`, on the file after `load`: `I(23, 24)` where `I(24, 25)` is expected. Its premise, the order of `active_runs` on the file store, held. The first test of case 23 passes with the fault, as before.
- `cargo fmt --all --check` on the copy: clean, no output.
- `cargo clippy -p pero-acceptance --all-targets --locked --offline -- -D warnings` on the copy: clean.
- The 64 other faults were not run again: the change adds one test and changes no line of another.

- `cargo clean` of the build folder at the end: 8690 files, 1.7 GiB removed.
- `ls -d ~/.pero` at the end: no such folder.

**Linux** (one container, `pero-linux-acc-210`, in the form of the first round; kernel 7.0.12-linuxkit, 12 processors, rustc 1.101.0, the tests as the ordinary user with uid 1001). The ruling does not ask for this run (“The one change”, point 4); the main session asked for it.

- Before it: `docker version` answered, no container of that name existed, `df -h /System/Volumes/Data` showed 119 GiB free.
- The tree that was built: the copy with the stand-in, the real test folder of the worktree with the new test, and the manifest of the worktree, which has no line that names the target (counted: 0).
- `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked --offline`, alone and first: 1 passed, 46 filtered out.
- `cargo test -p pero-acceptance --test scheduler_schedule --locked --offline`: **78 passed, 0 failed**, in 0.19 s, both tests of case 23 among them.
- `cargo clean` of `/tgt/u210a/t`: exit code 0, 4034 files, 1.6 GiB removed.
- The container ended with exit code 0 and is gone.

Fault 55, the format check and the linter ran on the Mac only.

### Not verified by anyone

- The tests against an implementation other than my stand-in. The stand-in and the tests have one author, so a misreading of the specification that both share is not found by them; what speaks against one is that the expected values are those of `test-cases.md`, which the prototype of the design reviewer passed independently (design review 2, “What was run”). Since then the ruling reports that the prototype passes the 77 tests of the first round and a test of the second form of case 23 in the reviewer's own scratch copy; that is the reviewer's run, not mine, and the second test as committed ran against my stand-in only.
- `scripts/check.sh` was not run: the worktree does not build the acceptance crate until the developer has written the crate.
- Whether the tests are stable under load was not measured. No test depends on a duration; the only wait on real time is the watchdog of 60 seconds, which ends a failing test.

### Left on disk

All of it is scratch of this session, ignored by git, and only `rm` removes it:

- `target/acc-210/tree/`: the copy of the tree with the stand-in (`crates/pero-scheduler/` there), its lock file, its manifest with the `[[test]]` entry, and the link `tests/acceptance/tests/scheduler_schedule` to the test folder of the worktree. The link points at tracked files: whoever removes the copy removes the link, not what it points at.
- `target/acc-210/logs/`: the logs of the runs on the Mac, one for each fault among them, and the two summaries of the fault series.
- `target/acc-210/linux/`: `outer.sh`, `inner.sh` and the four logs of the container.
- `target/acc-210/linux2/`: the same two scripts and the logs of the container run after the ruling.
- `target/acc-210/faults.sh`, `target/acc-210/faults.txt`, `target/acc-210/faults-2.txt`.
- In the volume `pero-linux-target-137`: the folder `u210a`, owned by uid 1001, emptied by `cargo clean`.

`target/acc-210/build/` was removed by `cargo clean`. The worktree's own `target` was not used by a build of this session. `~/.pero` did not exist at the start and does not exist at the end. No container and no process of this session is left.

### Slips and refused commands

No command was refused. The slips, none of which changed a tracked file or another session's work:

- Four searches named a path that does not exist (a `.cargo` folder, and three guessed file names under `crates/`); `grep` answered with exit code 2 and a warning, and the search was repeated with the right path.
- The first run of the new target on the copy failed with “no test target named `scheduler_schedule`”: Cargo does not find a test folder that is a link. The manifest of the copy got the `[[test]]` entry described above; the committed manifest has none.
- The first run of the linter on the copy failed on the stand-in, which it lints as a path dependency (`clippy::large_enum_variant`); the stand-in got one `allow`. The tests had no finding.
- The first build showed one warning in the tests, an unused helper of the bench, which was removed before the runs that are reported.
- The first fault series left fault 55 alive; its mirror, fault 65, was added and run in a second series. Both are in the table.
- One background command was given a limit of the tool above the tool's usual one; the `timeout` inside the command bounded it.
- The lock file of the copy was changed once without `--locked`, as described under “What I ran”.
- After the ruling: no command was refused and nothing failed that was not meant to. The run with fault 55 ends with exit code 101, which is its purpose.

## Development 1

Development, iteration 1. Written from `spec.md`, `test-cases.md`, the two design reviews and the ruling. Nothing under `target/dr1-210/`, `target/dr2-210/` or `target/acc-210/` was listed or opened.

The branch was first updated with main: merge commit `3bca7e1` (main at `a2f0d1e`, task 204), an ordinary merge without a conflict. The code is commit `f303a5e`. No file outside `crates/pero-scheduler/`, `Cargo.lock` and this file is changed. `git diff --exit-code 5a037e6 HEAD -- tests/acceptance/tests/scheduler_schedule tests/acceptance/Cargo.toml` is silent.

### Files

| File | Lines | What it holds |
| --- | --- | --- |
| `crates/pero-scheduler/Cargo.toml` | 25 | The dependencies of section 8, exactly: `log`, `pero-config`, `pero-contracts`, `pero-engine`, `pero-state`, `pero-workflow`, `thiserror`, `tokio` with `macros` and `sync`; for the tests `tempfile` and `tokio` with `macros` and `rt` |
| `crates/pero-scheduler/src/lib.rs` | 38 | The description of the crate and the exports of section 4, and nothing else public |
| `crates/pero-scheduler/src/error.rs` | 78 | `LoadError`, `ManualIntervalError` as 4.4 has them, and the private `Chain`, which writes an error with its sources into one log line |
| `crates/pero-scheduler/src/start.rs` | 70 | `DueRun`, `Started`, `StartRuns`, and the implementation for `pero_engine::Engine` (S57) |
| `crates/pero-scheduler/src/read.rs` | 82 | Private: one workflow read as S5 and S8 say, shared by `load` and by a take-up |
| `crates/pero-scheduler/src/manual.rs` | 74 | `manual_interval` (S35 to S39) |
| `crates/pero-scheduler/src/scheduler.rs` | 540 | `Scheduler`, `EntropySource`, the private entry, `load`, `turn`, `run` |
| `crates/pero-scheduler/src/tests.rs` | 827 | 13 unit tests with their bench |

### The engine after 204

`StartRuns` for `Engine<S, P, L, G, H, C>` needs only `Engine::start_run`, `RunStart::scheduled` and `StartedRun::run_ref`, and 204 changed none of the three. The bounds of 4.1 are those of the `impl` block of `start_run` in `crates/pero-engine/src/engine.rs` as it is after the merge, word for word. `Engine::spawn` with its third argument is private to the engine and is not touched. Nothing that the text of 210 names in the engine was moved or renamed by 204, so there is no reading to rule on here, and no change in `pero-engine` is needed.

### Readings of the specification

Each is where the text was not plain. For the code reviewer to rule on.

1. **The key of an entry holds the two names (S56, D11).** The entries are a `BTreeMap` from (space name, workflow name) to the entry; the names are in the key and not a second time in the value. The order of the map is the order of S14. The size test of case 71 measures the entry and the key together.
2. **The paused state is read for every copy that parses (S5).** Also for a workflow without a schedule, as the order of S5 says ("reads the accepted copy, parses it, and reads `paused_state`"). A workflow whose store has no accepted version is off the schedule without a second read. So a paused state that cannot be read takes a workflow without a schedule as one that cannot be scheduled (S50): it is logged at `error` and its file is kept, not removed.
3. **A log line holds the error with its sources (S52, the table) and not the text of a file (S52, the last paragraph).** The two sentences meet in the errors of `pero-workflow`: a `ScheduleError` names the cron expression or the zone, and a `ParseError` may quote a key. I log them as the table says, "the error with its sources"; the unit test of case 63 asserts that no record holds the whole text of a workflow file, nor the text `not a workflow`. If "no text of a workflow file other than its name" is meant to the letter, the lines of S50 must drop the cause, which contradicts S50 ("names the space, the workflow and the cause").
4. **`next_fire_of` without a mark (4.2).** "The first fire time of its timetable" is `last_at_or_before(1970-01-01T00:00:00.000Z)` or, when that is `None`, `next_after` of the same moment. Case 81 gives `1970-01-01T03:00:00.000Z`.
5. **A take-up of the same schedule builds the timetable again (S41, second row; D16, S55).** The row says "keeps the mark and the file"; D16 says that the timetable is built whenever a workflow is read. The entry takes the new timetable, `max_runs` and `on_overlap`, and keeps the mark, the file and a write that waits.
6. **A changed schedule that raises the mark where the new timetable has no interval (S41, third row).** Only at the start of the range: the mark is raised and no file is written, as S26 says for the same case.
7. **When a name is forgotten (S40, S14).** After its take-up has completed, and only if no later call of `changed` named the workflow again while the take-up was in flight: every call has a number, and the turn removes the name only when the number is still the one it saw. A store whose calls give way could otherwise lose the second call.
8. **A held turn takes the place of a turn and nothing else (S24).** It reads no clock and makes no call of the store.
9. **`load` lists the active runs before it reads the time and the workflows (S20, S32).** The order is not stated; so a store that cannot list them fails `load` before any file is written.
10. **A repaired file whose write fails (S20, S23).** It waits in the entry and is written by a later turn, like every other failed write; the same for the first file of S26 (K14 says "until a later turn has written the file").

### Departures

One, and it only adds.

- **A write of the file waits from before its `await`, not from its failure (S23, S4).** S23 speaks of a write that failed. The entry notes the interval as waiting before the store is called and forgets it when the call has answered `Ok`. For a write that fails this is S23 to the letter. The difference is a turn that is dropped while the store writes, which only a store whose calls give way can show: on disk it leaves what a crash there leaves, as S4 says, and the next turn of the same scheduler writes the file, where the letter of S23 would leave it for the next fire time. No fire time is started twice by it and none is lost. The unit test `a_turn_dropped_in_the_file_write_is_made_up_for_by_the_next_turn` pins it. If the reviewer wants the letter, it is one line.

Nothing else departs. No dependency beyond section 8, no `allow` and no `expect` attribute in the crate, no `unsafe`, no `spawn_local`, `spawn_blocking` or thread, no `Send` bound, time only through `Clock::now` and `Clock::sleep_until`.

### The unit tests

13, all in `crates/pero-scheduler/src/tests.rs`. Their store is the file store in a temporary folder behind a wrapper whose `accepted_workflow` and `write_last_interval` can wait and whose `run_context` can answer `None`; the tests that need a call to wait poll the turn by hand.

| Test | What it shows |
| --- | --- |
| `an_entry_is_at_most_1024_bytes` | Case 71 (S56) |
| `a_failed_start_is_logged_at_error_with_its_fire_time` | Case 63, first part (S48, S52) |
| `a_skipped_fire_time_is_logged_at_info` | Case 63, second part |
| `workflows_that_cannot_be_scheduled_are_logged_at_error` | Case 63, third part: the `load` of case 61 (S50, S52) |
| `a_started_run_is_logged_at_info_with_its_run_id`, `a_repaired_file_is_logged_at_info` | Two more lines of S52 |
| `a_run_that_exists_without_a_context_settles_nothing` | Design review 2, finding 19: `run_context` answers `None` for a run that exists (S22) |
| `a_dropped_turn_leaves_the_name_for_the_next_turn` | Design review 2, finding 19, and seeded fault 64 of the test author: a turn dropped in the read of its take-up leaves the name; a scheduler that forgets the name before the take-up fails it on `scheduled()` |
| `a_change_told_during_its_own_take_up_is_kept_for_the_next_turn` | Reading 7 |
| `a_turn_dropped_in_the_file_write_is_made_up_for_by_the_next_turn` | The departure; S4: the fire time counts as tried |
| `a_dropped_turn_frees_the_place_for_the_next_one` | S4: a second turn waits for the first, and a dropped turn frees the place |
| `an_entry_without_a_mark_answers_the_first_fire_time` | Reading 4 |
| `an_error_is_written_with_its_sources` | The form of a log line |

The logger of the tests keeps the records of each thread apart, so the tests of one program do not see each other's lines. Fault 64 was not seeded and run; that the test catches it is argued from the code: with the name removed before the read, the second turn of the test takes nothing up and `scheduled()` stays 1 where the test expects 0.

### `Cargo.lock`

One command wrote the edges: the first `cargo build -p pero-scheduler`, without `--locked`. It added 11 lines and removed none: the block `dependencies = [ "log", "pero-config", "pero-contracts", "pero-engine", "pero-state", "pero-workflow", "tempfile", "thiserror", "tokio", ]` under the package `pero-scheduler`. No package and no version is new, and the line of the test author is untouched. Every later cargo command ran with `--locked`.

### What ran

Every command under an explicit time limit, the output in `target/dev1-210/`. No `pero` process was started by hand and `pero prune` was not run.

**macOS** (rustc 1.101.0), in the worktree with its own `target`:

- `ls -d ~/.pero` at the start: no such folder. `df -h /System/Volumes/Data`: 116 GiB free before the first build, 114 GiB before the whole check.
- `cargo test -p pero-scheduler --locked`: 13 passed, 0 failed.
- `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked`, alone and before the first run of the acceptance crate: 1 passed, 46 filtered out.
- `cargo test -p pero-acceptance --test scheduler_schedule --locked`: 78 passed, 0 failed, in 0.28 s, at the first run of the target against this code.
- `cargo clippy -p pero-scheduler -p pero-acceptance --all-targets --locked -- -D warnings`: clean after one fix in a test (see the slips).
- `scripts/check.sh`, once, on the committed code `f303a5e`: exit code 0, "all checks passed"; 105 lines `test result: ok` and none `FAILED` (`target/dev1-210/06-check.txt`). After it `pgrep -fl "pero wrapper"` found nothing.

**Linux**, one container `pero-linux-dev1-210` (`docker run --rm --init` under `timeout 3300`, image `ubuntu:26.04`, kernel `7.0.12-linuxkit` aarch64, 12 processors, rustc 1.101.0, tzdata 2026f), on the code of `f303a5e`: the worktree read-only at `/src`, `pero-linux-cargo` at `/cargo`, `pero-linux-target-137` at `/tgt` with the build in `/tgt/u210d/t`, `--tmpfs /t:exec,mode=1777` for the home and the temporary folders. Root in the container installed `ca-certificates`, `build-essential`, `procps` and `tzdata` and made the user `tester` (1001); everything else ran as that user with `--locked --offline`. `df` before it: 105 GiB free.

- `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`: exit code 0.
- `cargo test -p pero-scheduler`: 13 passed, 0 failed.
- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, before the target: 1 passed, 46 filtered out.
- `cargo test -p pero-acceptance --test scheduler_schedule`: 78 passed, 0 failed, in 0.06 s.
- `cargo clean` of `/tgt/u210d/t`: 7394 files, 2.7 GiB removed. No wrapper process was left. The container ended with exit code 0 and is gone.

### What did not run

- The whole check on Linux: the container ran the linter over the workspace, the unit tests of the crate and the one target, as asked. The other targets ran on the Mac only.
- No seeded fault, fault 64 included.
- No measurement: not the bytes kept per workflow (the size test bounds the entry type at 1024 bytes and does not count the heap), not the time or the CPU of a turn, not the 30 MB of a daemon with the scheduler in it, which no daemon has yet.
- `run` against the system clock of `pero-platform`: the tests drive it with `ManualClock`.

### Left on disk

- In the worktree, ignored by git: `target/dev1-210/` with the logs `01-build.txt` to `06-check.txt`, `df-1.txt`, and `linux/` with the three scripts (`outer.sh`, `root.sh`, `inner.sh`) and the logs of the container. Only `rm` removes it. The worktree's own `target` holds the build of the check and was not cleaned.
- On the Docker volume `pero-linux-target-137`: the folder `u210d`, owned by uid 1001, emptied by `cargo clean`.
- `~/.pero` did not exist at the start and does not exist at the end. No container and no process of this session is left.

### Slips and refused commands

No command was refused.

- The first build command was typed as one line with `;` between its parts (the `df`, the build, the exit code, a `git diff --stat` and a `tail`), against the rule of one command per line. Every later command was one command.
- One search named a file that does not exist (`crates/pero-workflow/src/parse.rs`, and later `tasks/203-engine-adopt/notes.md`); `grep` answered with a warning.
- The first run of the unit tests had one red test, my own: the log line of a copy that does not parse said "is not a workflow", which is the text of the file of case 61 that the test looks for. The private message now says "does not parse". `ManualIntervalError::Parse` keeps the words of 4.4.
- The first run of the linter refused a test that asserted on a constant; the size of the entry is now asked from a function.
- The acceptance target passed at its first run; nothing in it was read as wrong, and there is no entry under "Acceptance test defects".

## Publish

Attempt 1. No code and no test was changed in this step.

### What was merged

The branch was at `5e9b2b2` (code review 1 and integration 1 approved). Main had moved by one commit, to `6495c0f`, which is task 207 (rerun with reuse). `origin/main` was merged into the branch with an ordinary merge commit, `f3d0c94`, without a conflict; git merged `docs/open-questions.md` by itself. The merge changes nothing in `crates/pero-scheduler/`, `crates/pero-state/`, `crates/pero-contracts/`, `Cargo.lock`, `Cargo.toml` or `tests/acceptance/tests/scheduler_schedule/`.

### The three points of code review 1, section 5, for the later of 207 and 210

210 is the later one.

1. **`crates/pero-scheduler/src/start.rs` still builds against the bounds of `start_run`.** It does. The `impl` block of `start_run` in `crates/pero-engine/src/engine.rs` has the same six bounds as before (`S: RunStore + WorkflowStore`, `P: SecretProvider`, `L: StepLauncher`, `G: Gate`, `H: HistoryStore`, `C: ResultChecker`, each `'static`), and `start.rs` has them word for word. The signatures of `Engine::start_run`, `RunStart::scheduled` and `StartedRun::run_ref` are as they were. The crate builds and is clean under the linter on both systems.
2. **`engine::case_68` and `engine::case_69` of `scheduler_schedule` still pass.** Both pass, by name and inside the whole target, on the Mac; inside the whole target on Linux.
3. **The run state is still the last write of a creation.** It is. As 207 left it, `start_run` reads the accepted copy, then calls the private `create`, which builds a `Creation` and calls `create_run`; `rerun` ends in the same `create_run`. `create_run` builds one `NewRun` (the run state, the context, the workflow bytes and every step state, a reused step among them with the status `reused`) and makes exactly one writing call of the store, `RunStore::create_run`, in a loop that only repeats it for a taken id. After that call it writes nothing: it logs, takes the place in the list of the engine and starts the run task. Before it, neither `start_run` nor `rerun` writes anything: `rerun` only reads (`run_state`, `run_context`, `step_states` of the base, the look at the output folders, `is_alive` of the launcher). The order inside that one call is that of `pero-state`, which 207 did not touch: `FileStore::create` writes the marker, then the workflow copy, the context, the step states, and the run state last (`write_new_run`, steps 5 to 8 of N5). So K2 and K3 of the specification rest on what they rested on before. A rerun writes `Trigger::Rerun`, which settles no fire time (S20).

### What ran

Every command under an explicit time limit, the output in `target/publish-210/`. No `pero` process was started by hand and `pero prune` was not run.

**macOS** (rustc 1.101.0), in the worktree with its own `target`, at the merge `f3d0c94`:

- `ls -d ~/.pero`: no such folder. `df -h /System/Volumes/Data`: 86 GiB free before the check, 90 GiB before the container.
- `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked`, alone and first: 1 passed, 46 filtered out.
- `cargo test -p pero-scheduler --locked`: 13 passed, 0 failed.
- `cargo test -p pero-acceptance --test scheduler_schedule --locked`: 78 passed, 0 failed, in 0.27 s.
- The same target with `engine::case_68`, and with `engine::case_69`: 1 passed and 77 filtered out, each.
- `scripts/check.sh`, once: exit code 0, "all checks passed"; 107 lines `test result: ok`, no `FAILED` and no `panicked at` (`target/publish-210/06-check.txt`). The two programs more than in the earlier runs are the targets `engine_rerun` and `engine_rerun_real` of 207. Neither of the two known flaky tests of task 174 failed, so nothing was rerun. After the check `pgrep -fl "pero wrapper"` found nothing.

**Linux**, one container `pero-linux-publish-210` (`docker run --rm --init` under `timeout 3300`, image `ubuntu:26.04`, kernel `7.0.12-linuxkit` aarch64, 12 processors, rustc 1.101.0, tzdata `2026f`), at the same merge: the worktree read-only at `/src`, `pero-linux-cargo` at `/cargo`, `pero-linux-target-137` at `/tgt` with the build in `/tgt/u210p/t`, `--tmpfs /t:exec,mode=1777` for the home and the temporary folders. Root in the container installed `ca-certificates`, `build-essential`, `procps` and `tzdata` and made the user `tester` (1001); everything else ran as that user with `--locked --offline`.

- `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`: exit code 0.
- `cargo test -p pero-scheduler`: 13 passed, 0 failed.
- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, before the target: 1 passed, 46 filtered out. It was not in the list of the main session; it is the usual first program of the acceptance crate.
- `cargo test -p pero-acceptance --test scheduler_schedule`: 78 passed, 0 failed, in 0.05 s.
- `cargo clean` of `/tgt/u210p/t`: 7435 files, 2.8 GiB removed. No wrapper process was left. The container ended with exit code 0 and is gone.

### What was checked

- The tree was clean before the merge and after the runs.
- `git diff --exit-code 5a037e6 HEAD -- tests/acceptance/tests/scheduler_schedule tests/acceptance/Cargo.toml` is silent.
- `git diff --name-only origin/main HEAD -- tests/acceptance` names the eleven files of `tests/acceptance/tests/scheduler_schedule/` and `tests/acceptance/Cargo.toml` and nothing else.
- No changed line of `git diff origin/main HEAD` holds a path of a home folder, the user name of this machine or an email address.
- The home folder has no `.pero`. No pull request was open before this one.

### What was not run

- The whole check on Linux at the merge: the container ran the linter over the workspace and the programs of this task. The whole workspace on Linux is the check of GitHub Actions on the pull request.
- The engine targets of 207 (`engine_rerun`, `engine_rerun_real`) alone or on Linux: they ran inside the check on the Mac only.
- No repeated rounds, no seeded fault, no measurement.

### Left on disk

- In the worktree, ignored by git: `target/publish-210/` with the logs `01-case67.txt` to `06-check.txt`, the body of the pull request, and `linux/` with the three scripts and the logs of the container. Only `rm` removes it. The worktree's own `target` holds the build of the check and was not cleaned.
- On the Docker volume `pero-linux-target-137`: the folder `u210p`, owned by uid 1001, emptied by `cargo clean`.
- No container and no process of this session is left.

### Slips and refused commands

No command was refused. One search named a file that does not exist (a guessed file name in `crates/pero-state/src/`); `grep` answered with a warning.
