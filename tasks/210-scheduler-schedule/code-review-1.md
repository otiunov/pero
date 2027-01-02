Verdict: approved

# 210-scheduler-schedule: code review 1

Reviewed: the branch `task/210-scheduler-schedule` at `e960616` (code `f303a5e`, on the merge `3bca7e1` of main `a2f0d1e`), as the local diff against main. The code of the task is `crates/pero-scheduler/` (`Cargo.toml`, `src/lib.rs`, `error.rs`, `start.rs`, `read.rs`, `manual.rs`, `scheduler.rs`, `tests.rs`) and 11 lines of `Cargo.lock`.

No P0, P1 or P2 finding. Eleven P3 findings for the backlog. The code was read statement by statement against S1 to S58, `scripts/check.sh` is green, and 96 of 106 seeded faults are caught; the ten that survive are listed with a judgement each, and none of them is a blocking gap.

## 1. What holds

- `scripts/check.sh`: exit code 0, "all checks passed", 105 lines `test result: ok`, none `FAILED`.
- The change stays inside `crates/pero-scheduler/` and `Cargo.lock`. Nothing under `tests/acceptance/` differs from the freeze `5a037e6` in the files of this task, and the branch changes no other file under `tests/acceptance/` compared with main.
- The interface is section 4 word for word: the exports of `src/lib.rs:35-38` and nothing else public, the signatures of 4.2 and 4.3, the two error enums of 4.4 with their messages, no `#[non_exhaustive]`, no `Send` bound, no `&mut self`.
- The code rules: outside `tests.rs` there is no `unwrap`, `expect`, panic macro, print macro, `unsafe`, `allow` or `expect` attribute, no `spawn_local`, `spawn_blocking` or thread, no system time and no Tokio timer. Time comes from `Clock::now` and `Clock::sleep_until` only. Errors are typed with `thiserror`, sources kept. No borrow of a `RefCell` is held across an `await`.
- The design rules: every access to state goes through `WorkflowStore` and `RunStore`; the crate opens no file and no folder and reads no `Config`; the one file it writes, the last interval file, is written through the store; it reads the active run markers once and no history; everything it keeps is a `Timestamp` in UTC; it reads no secret, no parameter and no environment.
- The unit tests wait for no real time (`ManualClock`, turns polled by hand), use no network and work in a temporary folder.

Statements and what shows them:

| Statements | Code | Shown by |
| --- | --- | --- |
| S1, S2 | no static state; no task, no thread | case 70 (fault 52); reading |
| S3, S4 | `scheduler.rs:171-236` | cases 65, 66, 67, 77, 78; faults 12, 32, 33, 39, 51, 111, 112, 131; the last clause of S4 by reading and a probe (finding 2) |
| S5 to S8 | `read.rs:47-82` | cases 1 to 4; faults 7, 8, 9, 22, 58, 103, 104, 105 |
| S9 to S18 | `scheduler.rs:59-75`, `325-377` | cases 6 to 15, 81; faults 2, 6, 10, 14, 15, 27, 28, 34, 45, 47, 60, 106, 107, 108, 109, 114, 124, 125 |
| S19 to S23 | `scheduler.rs:397-498`, `382-393` | cases 17 to 27, 75, 76; faults 3, 4, 17, 29, 36, 37, 38, 54, 55, 61, 65, 135, 136 |
| S24 to S34 | `scheduler.rs:104-145`, `174-176`, `397-448` | cases 28 to 39, 79; faults 13, 19, 23, 31, 46, 48, 53, 56, 57, 110, 113, 132, 133 |
| S35 to S39 | `manual.rs:18-74` | cases 40 to 45; faults 35, 40, 41, 50, 62, 137, 138 |
| S40 to S47 | `scheduler.rs:160-167`, `181-193`, `263-322` | cases 46 to 56, 80; faults 5, 18, 21, 24, 25, 30, 43, 44, 49, 59, 63, 64, 116, 118, 119, 139 |
| S48 to S52 | `scheduler.rs:350-376`, `272-287`, `405-418`; the log lines | cases 57 to 63; faults 11, 16, 20, 26, 101, 117, 126, 127 |
| S53 to S55 | reading | `Timetable::of` is called in `read.rs:74` and `manual.rs:57` only |
| S56 | `scheduler.rs:29-42`, `read.rs:57-64` | case 71; the measurement of section 6 |
| S57 | `start.rs:46-70` | cases 68, 69; faults 42, 141 |
| S58 | reading, the lints | the check |

## 2. Findings

All P3. None blocks.

**1. P3. A write of the file waits from before its `await` (the departure the developer names).** `crates/pero-scheduler/src/scheduler.rs:382-393`. S23 ("When the write of the file fails ... the write is tried again in every later turn"), S4; role rule "behaviour the specification does not ask for is a finding". The ruling is in section 3: it may stand. Nothing is to change in the code; the specification should say it at its next touch.

**2. P3. Nothing holds that a fire time whose start was in flight counts as tried.** `crates/pero-scheduler/src/tests.rs:781-802`; `scheduler.rs:335`. S4, last clause; S13, the order "(1) the mark becomes `base`; (2) `start_scheduled` is called". The test `a_dropped_turn_frees_the_place_for_the_next_one` says in its comment "a turn that is dropped while a start is in flight", and the notes list the write test for "S4: the fire time counts as tried", but both hold `write_last_interval`, which is after the start has answered; the starter of the unit bench cannot wait. Fault 123 (the mark is set after the start has answered) survives everything. The code is right: a probe of mine that drops a turn inside `start_scheduled` and turns again sees no second start. Missing: a switch in the starter and that one test.

**3. P3. A paused state that cannot be read has no test.** `crates/pero-scheduler/src/read.rs:66-69`. S50 and the last row of S41 ("the copy or the paused state cannot be read"). Fault 102 (an `Err` of `paused_state` is taken as no paused state, so a paused workflow goes back onto the schedule by the default of its space) survives everything: three of the four causes of S50 have a test (cases 56, 60, 61), this one has none. The code is right and shares the arms of the other three.

**4. P3. Two changes of a schedule in a row have no test.** `crates/pero-scheduler/src/scheduler.rs:299-314`. S41, second and third row; S44; D7; S47. Fault 120 (a changed schedule leaves the old texts of `cron` and `timezone` in the entry) survives: the next version with the same schedule would then count as another schedule and could swallow a fire time that is due, and a change back would count as the same schedule and start a run at once. Fault 122 (`max_runs` and `on_overlap` are not taken from a copy with another schedule) survives too; case 49 holds them only for the same schedule, and the code has one path for both.

**5. P3. Three properties of a write that waits have no test.** `crates/pero-scheduler/src/scheduler.rs:298-316`, `388-392`, `434-438`, `493-495`. S23 ("until it succeeds, until a later write of the file of the same workflow replaces it, or until the workflow loses its entry"); readings 5 and 10. Surviving: fault 121 (a take-up of the same schedule forgets the write that waits), fault 129 (the interval goes on waiting after a write that succeeded, so the file is written again in every turn), fault 134 (a write of `load` that failed, the first file of S26 or the repair of S20, is not tried again). Each widens the window of K5 or K14 only after a write has already failed, or costs one small write per turn.

**6. P3. Three statements that only the log or the order of the store calls shows have no test.** `crates/pero-scheduler/src/scheduler.rs:516`, `181-193`. S23 and S52 (a failed write is logged at `error`, which K5 names as the one signal the person gets): fault 130 (`warn`) survives; the unit tests hold five lines of S52 and not this one, nor any `warn` line. S40 (the name of an unknown space is forgotten after its take-up): fault 140 survives, it would repeat the `warn` line in every turn. S14 (the take-ups in the order of the names): fault 115 survives, no case names two workflows out of order and looks at the order of the reads.

**7. P3. A write that fails in a take-up is tried a second time in the same turn.** `crates/pero-scheduler/src/scheduler.rs:196-204` with `319-321`. S23 ("tried again in every later turn"); S14. The list of the writes that wait is made after the take-ups, so a write that a take-up of this turn has just failed is in it: two calls of the store and two `error` lines for one failure. Harmless; a write that fails after a start is tried in the next turn only, as S23 says.

**8. P3. The line "was repaired" is written before the write.** `crates/pero-scheduler/src/scheduler.rs:488-496`. S52 ("The file was repaired from an active run"). When the write then fails, the log says that the file was repaired and, in the next line, that it was not written.

**9. P3. A turn searches the timetable of every entry, twice.** `crates/pero-scheduler/src/scheduler.rs:207-213` (`due_at` for every entry) and `239-245` (`next_fire` for every entry). Section 12 ("A turn costs one search in the timetable per due entry and one file write"). Measured in an unoptimized build: a turn over 100 entries with nothing due makes 200 allocations and takes about 2.5 ms. Under `run` a turn comes only at a fire time, a `changed` or the `release`, so the idle budget is not touched; for the backlog, a kept next fire time per entry if the daemon ever shows it in a profile.

**10. P3, for the designer, not for the developer. Two places where the specification contradicts itself, and the code follows the plainer sentence.** (a) S52, last paragraph ("a log line holds no text of a workflow file other than its name") against S50 ("names ... the cause") and the table of S52 ("the error with its sources"): the errors of `pero-workflow` quote a cron expression, a zone or a key, bounded in length (`scheduler.rs:281-284`, `412-415`). (b) S6, first row (no schedule, any paused state: not on the schedule, so S28 removes the file) against S5 and S50 for a workflow without a schedule whose paused state cannot be read: the code reads the paused state of every copy that parses (`read.rs:66-73`), logs at `error` and keeps the file. Readings 3 and 2 of the developer; both stand (section 4).

**11. P3. Two comments of tests say more than the tests show.** `crates/pero-scheduler/src/tests.rs:781-783` (finding 2) and `804-817`: "also when that is the first moment of the range", where the schedule of the test fires first at 03:00, so the branch `last_at_or_before(UNIX_EPOCH)` of `scheduler.rs:69-72` is reached by no test.

## 3. The departure: may it stand

It may stand.

`write_file` notes the interval in the entry before it calls the store and forgets it when the store has answered `Ok` (`scheduler.rs:382-393`).

- For a write that fails, it is S23 to the letter: the same `error` line, the same retry in the next turn, no sleep added, no wake added (S3 holds; faults 12, 39 and 131 are caught).
- It starts nothing: a write that waits calls only `write_last_interval`.
- It never puts an older interval over a newer one: the entry keeps one interval, a newer write replaces it before its own call, and it is forgotten only when it still equals what was written.
- The one case where it differs from the letter is a turn that is dropped between the answer of the start and the answer of the write, on a scheduler that is used again. On disk that is what a crash there leaves, as S4 asks (K3: the run exists, the file is behind). The next turn then writes the file, which is what the next `load` would do by the repair of S20.

What it does to the double-start window that the design puts before the person:

- **K5 with A2.** Unchanged where the person meets it. The window opens when a write fails after a run was created, and it still closes at the next turn, which under `run` is the next fire time of any workflow or the next `changed`. For a turn dropped inside the write the window is shorter than by the letter: it closes at the next turn, not at the next write of a later fire time. In the daemon the task of `run` is dropped only at a stop, after which no turn comes, and `FileStore` never gives way inside a call, so today the departure shows only in the unit test that pins it (`a_turn_dropped_in_the_file_write_is_made_up_for_by_the_next_turn`; fault 128, the letter of S23, fails exactly that test).
- **K14.** Unchanged, and for the same reason never wider: the first file of a take-up waits from before its call too.
- **S22.** Not touched: it is decided in `load`, from the run state and the context of an active run.

## 4. The ten readings

1. **The names are the key of an entry.** No departure. S56 and D11 ask that the two names are kept, not where; the order of the map is the order of S14 and of `Spaces::all()` (case 13; fault 45 is caught), and case 71 measures the entry with its key.
2. **The paused state is read for every copy that parses.** No departure: the order of S5. It costs one small read for a workflow without a schedule. Where S6 and S50 disagree, finding 10 (b).
3. **A log line holds the error with its sources.** No departure in the code: S50 and the table of S52 ask for the cause. No line holds the text of a file (the unit test looks for it), and what the errors quote is bounded by `pero-workflow`. No secret can be in it: the scheduler reads none, and a workflow file holds none by the design rules. The contradiction is finding 10 (a).
4. **`next_fire_of` without a mark.** No departure. Case 81 and a unit test hold the value; fault 109 is caught by both.
5. **A take-up of the same schedule builds the timetable again.** No departure: D16 and S55 ask for it, and the row of S41 is kept, with the mark, the file and a write that waits (S23). That the write is kept has no test (finding 5, fault 121).
6. **A changed schedule that raises the mark where there is no interval.** No departure: the rule of S26 and S18 for the same moment, which only the start of the range has.
7. **When a name is forgotten.** No departure: it is what the last sentence of S14 needs over a store whose calls give way. Fault 116 (the name is forgotten whatever was told meanwhile) is caught, by the unit test of this reading only.
8. **A held turn makes no call.** No departure: S24. It still waits for a turn in flight, as S4 says.
9. **`load` lists the active runs first.** No departure: S32 sets no order, and this one fails before any file is written. Case 36; fault 110 is caught.
10. **A repaired or first file whose write fails waits like any other.** No departure: S23 does not limit itself to a turn, and design review 2 says of K14 that "the window is open until a later turn has written the file (S23)". It has no test (finding 5, fault 134).

## 5. The other points passed to this review

**The manifest and the lock file against section 8.** No departure. Dependencies: `log`, `pero-config`, `pero-contracts`, `pero-engine`, `pero-state`, `pero-workflow`, `thiserror`, `tokio` with `macros` and `sync`; for the tests `tempfile` and `tokio` with `macros` and `rt`. That is the table of section 8 and its last line, no more and no less, all with `workspace = true`. `pero-config` is in the table ("`Spaces`, and `SecretProvider` in the bounds of S57"). Each is used by the product code: `log` (the lines of S52), `pero-config` (`Space`, `Spaces`, `SecretProvider`), `pero-contracts`, `pero-engine` (`start.rs`), `pero-state`, `pero-workflow` (`parse`, `Timetable`, the two errors), `thiserror` (three enums), `tokio` `sync` (`Mutex`, `Notify`) and `macros` (`select!`). `rt` is for the tests only, as the table says. `Cargo.lock`: 12 added lines, the line `pero-scheduler` under `pero-acceptance` and the block of nine names under `pero-scheduler`; no package and no version is new. That the first of them was written by the test author is the accepted P3 of the ruling.

**Finding 19 of design review 2.** Closed. Both unit cases are there: `a_run_that_exists_without_a_context_settles_nothing` (`tests.rs:680-699`; it alone and case 25 catch fault 135) and `a_dropped_turn_leaves_the_name_for_the_next_turn` (`tests.rs:701-730`). Fault 64 (a name is forgotten before its take-up) was seeded here: the unit program fails in exactly that test, and the acceptance program passes all 78, as its history says. Fault 55 is caught by `crash::case_23_the_latest_fire_time_counts_whatever_the_order_of_the_run_ids` alone, the test that the ruling added.

**The engine after 204.** The developer's statement holds. Over the merge of 204, `crates/pero-engine/src/engine.rs` changed in a comment, one `use` and the private `spawn`; `Engine::start_run`, `RunStart::scheduled` and `StartedRun::run_ref` are untouched, and `start.rs:57-69` uses these three and nothing else of the engine. The six bounds of `start.rs:46-54` are those of the `impl` block of `start_run`, so the implementation asks nothing of a caller that `start_run` does not ask already, and `Scheduler<S, R>` asks only `S: WorkflowStore + RunStore + 'static` and `R: StartRuns + 'static`.

**207, whichever of the two is merged later.** On the branch of 207, `start_run` is split and ends in a new `create_run` that `rerun` shares; the signatures of `start_run`, `RunStart::scheduled` and `StartedRun::run_ref` and the bounds of the `impl` block are as on main, and a rerun writes `Trigger::Rerun`, which by S20 settles no fire time. The later of the two looks at three things after its update with main: (1) `crates/pero-scheduler/src/start.rs` still builds with the bounds of `start_run` as they then are; (2) `engine::case_68` and `engine::case_69` of `scheduler_schedule`, the only two cases through the real engine: a scheduled run still has `trigger: schedule` with its fire time, `started_by: daemon`, the interval it was handed and the id from the entropy, and a copy that is not valid still fails at its start alone; (3) the run state is still the last write of a creation (110, N5): K2 and K3 of this task rest on it, and no case of 210 would notice the other order.

## 6. The lightness budget

What the scheduler keeps, read from the code: per workflow on the schedule one `Entry` (`scheduler.rs:29-42`: the timetable, the two texts, the mark, `max_runs`, `on_overlap`, at most one interval that waits) under its key of two names, in one `BTreeMap`. No `Workflow`, no text of a file and no `AcceptedCopy` outlives `read` (`read.rs:57-64`). Besides that: the names that `changed` told and no turn has taken up yet, and a handful of small fields. Per turn: three short lists of keys (the names, the writes that wait, the due entries), dropped at its end.

Measured with a counting allocator in a scratch copy (macOS, unoptimized build, `FileStore` in a temporary folder):

| | This code | The prototype of design review 1 |
| --- | --- | --- |
| The entry type, its key | 536 bytes, 48 bytes | 536 bytes |
| Kept for 100 workflows, one zone | 128,032 bytes (1,280 per workflow) | 128,092 |
| The same with texts of 200 steps | 128,032 bytes | the same as for small texts |
| Kept for 100 workflows, 20 zones | 130,382 bytes | 130,602 |
| Peak during `load`, above the start | 146,422 bytes; 224,978 with 200 steps | 146,576; 273,855 |
| 1000 turns with nothing due | 64 to 384 bytes more in all, so nothing grows per turn | |
| One turn with nothing due, 100 entries | about 2.5 ms, 200 allocations | |
| One turn with 100 due entries | about 26 ms, nothing kept | |

Waking: `run` (`scheduler.rs:222-236`) holds one `sleep_until` of the clock, for `next_fire()`, and none while the scheduler is held or has no next fire time; it wakes for that sleep, for `changed` and for `release`. There is no polling and no second timer. Case 65 shows it for 100 workflows (one pending sleep, its deadline the earliest fire time), and the faults 12 (a sleep of one second), 39 (one sleep per entry), 51 (a sleep while held), 111, 112 and 131 are all caught. After a turn every entry has its next fire time later than the `now` of the turn, so `run` cannot spin; no seeded fault made a test spin either.

## 7. Seeded faults

In a scratch copy of the tracked tree with its own build folder, `--locked --offline`: the product files of the crate with every fault behind a switch, one build for all of them, each fault run against the unit program and the acceptance program under a time limit. Without a fault the copy passes 13 and 78. The gross fault 1 (a due entry never reaches `start_scheduled`) was run first: 6 unit tests and 42 acceptance tests fail.

106 faults: the 65 of the test author's table and 41 of my own (101 to 141). **96 are caught, 10 survive.**

The table of the test author, 1 to 65: all 65 caught. 55 by the one added test of case 23; 64 by the unit test only.

My own:

| # | The fault | Result |
| --- | --- | --- |
| 101 | A copy that cannot be read counts as "not on the schedule": the file is removed | caught (case 60) |
| 102 | A paused state that cannot be read counts as none | **survives** |
| 103 | The zone of the schedule itself is ignored | caught (cases 4, 56, 61, 80, one unit test) |
| 104 | `enabled: false` is ignored | caught (cases 2, 55) |
| 105 | The paused state is ignored | caught (8 tests) |
| 106 | An entry without a mark is never due | caught (case 81) |
| 107 | A fire time exactly at `now` is not due | caught (33 tests) |
| 108 | Due also when the base equals the mark | caught (32 tests) |
| 109 | `next_fire` without a mark is `None` | caught (case 81, one unit test) |
| 110 | `load` goes on when `active_runs` fails | caught (case 36) |
| 111 | `release` does not wake `run` | caught (case 65, by the watchdog) |
| 112 | `changed` does not wake `run` | caught (cases 66, 67, 78, by the watchdog) |
| 113 | A held turn takes up the changes | caught (cases 28, 79) |
| 114 | A turn answers the next fire time as it was at its start | caught (23 tests) |
| 115 | The take-ups in the order of the calls, not of the names | **survives** |
| 116 | A name is forgotten after its take-up whatever was told meanwhile | caught (one unit test only) |
| 117 | "Cannot be scheduled" is logged at `warn` | caught (one unit test only) |
| 118 | A new entry does not replace a file that was there | caught (case 56) |
| 119 | A changed schedule writes the file also when the mark was not raised | caught (case 51) |
| 120 | A changed schedule keeps the old texts in the entry | **survives** |
| 121 | A take-up of the same schedule forgets the write that waits | **survives** |
| 122 | `max_runs` and `on_overlap` are not taken from a copy with another schedule | **survives** |
| 123 | The mark is set after the start has answered | **survives** |
| 124 | At S18 the mark is not set | caught (case 81) |
| 125 | `scheduled_for` is the time of the clock | caught (15 tests) |
| 126 | A failed start is logged at `warn` | caught (one unit test only) |
| 127 | The file is written after a failed start | caught (cases 57, 58, 60, 69) |
| 128 | The departure reverted: the interval waits only after a failed write | caught (its own unit test only) |
| 129 | The interval goes on waiting after a write that succeeded | **survives** |
| 130 | A failed write is logged at `warn` | **survives** |
| 131 | `run` never sets the timer | caught (cases 65, 66, 67, 78, by the watchdog) |
| 132 | A file that cannot be read leaves the workflow without an entry | caught (case 31) |
| 133 | A workflow without a file gets no mark | caught (12 tests) |
| 134 | A write of `load` that failed is not tried again | **survives** |
| 135 | A run whose context is absent or cannot be read settles the base | caught (case 25, one unit test) |
| 136 | The mark of a repair is not kept | caught (6 tests) |
| 137 | `manual_interval` takes UTC, not the zone of the space | caught (case 41) |
| 138 | `manual_interval` answers an error where there is no interval | caught (case 81) |
| 139 | A workflow that cannot be read keeps its entry | caught (cases 56, 60) |
| 140 | The name of an unknown space is never forgotten | **survives** |
| 141 | A refusal of the engine is answered as `Skipped` | caught (case 69) |

The survivors, and whether each is a blocking gap. The measure is the one of earlier reviews: a survivor blocks when it is a rule that a person relies on and that no test at any level holds. None of the ten is: each needs a second failure or a second change before it shows, or shows only in the log or in the number of calls. In every one of the ten places the code was read and is right.

| # | What would go wrong | Blocking | Finding |
| --- | --- | --- | --- |
| 102 | A paused workflow whose paused state is damaged goes back onto the schedule | No: a failure path of one store call, one line, and the three other causes of S50 are held | 3 |
| 115 | Nothing a run shows: due runs start in the order of the names regardless | No | 6 |
| 120 | After two changes of a schedule in a row, a fire time lost or a run started at the change | No: needs the second change, and for the loss a fire time due in the same turn | 4 |
| 121 | The window of K5 stays open longer after a failed write and a `changed` | No: inside a known limit | 5 |
| 122 | Old `max_runs` and `on_overlap` after a changed schedule | No: one code path with the same schedule, which case 49 holds | 4 |
| 123 | A second start of a fire time, on a scheduler whose turn was dropped inside the start and that is used again | No: the daemon drops `run` only at a stop; shown right by a probe | 2 |
| 129 | One needless write of the file per turn | No | 5 |
| 130 | The one line of K5 at the wrong level | No: the log lines of S52 are by reading in the test plan (case 64) | 6 |
| 134 | The window of K14 or K5 stays open longer after a failed write in `load` | No: inside a known limit | 5 |
| 140 | A `warn` line in every turn | No | 6 |

The unit tests for the findings 2 to 6 are small, and 211 and 212 work in this crate next: they are the natural place.

## 8. What ran

**macOS** (rustc 1.101.0), in the worktree with its own `target`, each command under a time limit:

- `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked`, alone and first: 1 passed, 46 filtered out.
- `cargo test -p pero-scheduler --locked`: 13 passed, 0 failed.
- `cargo test -p pero-acceptance --test scheduler_schedule --locked`: 78 passed, 0 failed, in 0.29 s.
- `scripts/check.sh`, once, alone: exit code 0, "all checks passed", 105 lines `test result: ok`, none `FAILED`. After it `pgrep -fl "pero wrapper"` found nothing.
- The scratch copy under `target/cr1-210/`: the unit program and the acceptance program without a fault (13 and 78 passed), two probes of my own on the code as written (a turn dropped inside a start; `run` after a failed start: 2 passed), the measurement of section 6, and the 106 faults of section 7. No run reached its time limit; the runs that took a minute ended by the watchdog of the harness.

**Linux**, one container `pero-linux-cr1-210` (`docker run --rm --init` under an outer time limit, image `ubuntu:26.04`, kernel `7.0.12-linuxkit`, 12 processors, rustc 1.101.0, `tzdata` with `Europe/Warsaw`), the worktree read-only at `/src`, the build in `/tgt/u210c/t`, the temporary folders on the tmpfs, everything as an ordinary user with `--locked --offline`:

- `cargo test -p pero-scheduler`: 13 passed, 0 failed.
- `cargo test -p pero-acceptance --test scheduler_schedule`: 78 passed, 0 failed, in 0.06 s.
- `cargo clean` of the build: 5,213 files, 2.0 GiB removed. The container ended with exit code 0 and is gone.

`ls -d ~/.pero` found nothing at the start and at the end. Free disk: 99 GiB before the check, 93 GiB before the container. No `pero` process was started by hand and `pero prune` was not run.

## 9. What nobody has verified

- The whole workspace on Linux at this head. The developer ran the linter over the workspace and the two programs there; this review ran the two programs. The rest is the integration tester's.
- `run` against the system clock of `pero-platform`: every test drives it with `ManualClock`. How soon a real sleep notices a step of the system time is K13 and the clock's own property.
- The 30 MB, the idle CPU and the start time of a daemon with the scheduler in it: there is no daemon yet. The numbers of section 6 are the scheduler alone, in an unoptimized build; the time of a turn in a release build and the memory with 100 different zones were measured by nobody.
- The ten places of the surviving faults: right by reading, held by no test.
- A store whose calls give way to other tasks, beyond the four unit tests that poll by hand: `FileStore` never does.
- 210 together with 207: section 5 says what to look at.

## 10. For the board

**211 (limits and pools, in this crate).**

- A turn holds its place while `start_scheduled` is awaited, and the due entries are started one after another. A `start_scheduled` that waits, for a free place or for a queue, stops the start of every other workflow, every take-up (a pause among them) and the timer until it answers. So 211 answers at once: `Started::Run` for a run that waits in its queue of one, `Started::Skipped` otherwise.
- The mark is set before the call. An `Err` means: not tried again in this process, no file, and one run after the next restart (S48). A fire time that 211 does not want must be `Skipped`, not `Err`.
- One value of the entropy is taken for every call, also for one that answers `Skipped`.
- `max_runs` and `on_overlap` of a `DueRun` are read again at every take-up, also when the schedule is the same.
- The unit bench of `src/tests.rs` has a store with three switches and a starter that cannot wait. A switch in the starter gives the test of finding 2 in a few lines; the findings 3 to 6 are as small.

**212 (recovery, in this crate).**

- `load` lists the active runs once, first, and its only error is `LoadError::ActiveRuns`. It takes no run and removes no marker. It must have completed before the first adoption.
- Until `release`, a turn reads neither the clock nor the store; the calls of `changed` are kept. `release` is idempotent and wakes `run`.
- A first file or a repair whose write failed in `load` is written by the first turn after `release`, not before. A scheduler that is never released leaves that file behind.
- An active run whose context has `Trigger::Rerun` (207) or `Trigger::Manual` settles no fire time.

**222 (the reload gate and the periodic check).**

- `changed` costs nothing by itself, but every call leads to a turn, and a turn searches the timetable of every entry twice besides reading each named workflow (finding 9). So 222 names what changed and not every workflow at every check; several names before a turn are one turn.
- The scheduler compares the texts of `cron` and `timezone`: a new version with the same two keeps its fire time.
- A name in a space that the scheduler does not have costs one `warn` line.

**304 (the run commands).**

- `manual_interval(store, spaces, space, workflow, now)` takes `now` from the caller, reads the accepted copy once and nothing else, and does not need a `Scheduler`.
- Six variants to map, and the enum is not `#[non_exhaustive]`: `UnknownSpace` and `NoWorkflow` (not found), `Read`, `Parse`, `Schedule` (304 decides; an unknown zone is `Schedule`), and `Interval`, which cannot happen and still needs an arm.

**300 (the assembly).**

- `Scheduler::load(Rc<store>, Rc<Spaces>, Rc<starter>, clock, entropy)`; the engine is a starter as it is. The order of the note in section 9 of the specification stands as written; nothing in the code asks for another.
- `run` never completes; dropping its task is the stop. Its only wake-ups are its one sleep, `changed` and `release`.
- The scheduler alone keeps about 1,280 bytes per workflow and one pending sleep (section 6).
- Its log lines carry an error with its sources, which can quote a cron expression, a zone or a key of a workflow file, never a secret.
- A handler that forgets `changed` is not noticed by anything in this crate; the acceptance tests of 300 for pause, resume, apply, delete and reload are the only guard.
- K5 and K14 are as the specification puts them before the person; the departure of finding 1 does not change them.

**The integration tester.**

- `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked` alone first, as for every task.
- `scripts/check.sh` at the head on the Mac, and the whole workspace on Linux, which nobody has run at this head. The Linux image needs `tzdata`: the bench of the target has a space in `Europe/Warsaw`, and the cases 4, 9 to 12, 35 and 41 are about that zone.
- `cargo test -p pero-scheduler --locked` (13) and `cargo test -p pero-acceptance --test scheduler_schedule --locked` (78), each several times and once with `--test-threads=1`: both are in process and take under a second, so a flaky case shows cheaply.
- No test of this task starts a process: `pgrep -fl "pero wrapper"` finds nothing after the check.
- If 207 is in main by then: `engine::case_68` and `engine::case_69` by name, and the three points of section 5.

## 11. Left on disk

- In the worktree, ignored by git: `target/cr1-210/` with `logs/` (the four runs of the worktree, the two scratch builds, the probes, and one pair of files per fault with the two summaries), `tree/` (the copy of the tracked tree with the instrumented files of the crate and three scratch test files), `faults.sh`, and `linux/` (the script of the container and its logs). Only `rm` removes it. The build folder of the scratch copy was removed with `cargo clean` (9,803 files, 1.9 GiB). The worktree's own `target` was not cleaned.
- On the Docker volume `pero-linux-target-137`: the folder `u210c`, emptied by `cargo clean`.
- `~/.pero` does not exist. No container and no process of this review is left.

## 12. Slips and refused commands

No command was refused.

- Three searches named something that is not there (a program `gtimeout`, a type in the wrong file, the review file of another task) and answered with exit code 1 or 2.
- One search pattern was too long for the search tool and was typed again shorter.
- Two searches read a saved copy of the output of an earlier command of mine, which the tool keeps outside the worktree. Nothing was written there.
- Two assertions of my own scratch probe were wrong before the first build and were corrected in the scratch copy.
