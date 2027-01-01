Verdict: approved

# Code review 1 of 201-engine-retries-check

Iteration 1. Reviewed: the local diff `main...HEAD` of the branch `task/201-engine-retries-check` at `04cfc11`, with main at `07828a7`. Development is `f34d628` (the code and the unit tests) and `04cfc11` (the notes and two assumptions in `docs/open-questions.md`).

No P0, P1 or P2 finding. Six P3 findings for the backlog. `scripts/check.sh` is green. The code does what the specification says, statement by statement, and nothing that it does not ask for.

## Findings

### P3

**1. P3. The line of LG1 is tested only in a run that never halts, and no test holds assumption 1 of the development.** `crates/pero-engine/src/tests/retries.rs:394` (`case_31_every_write_of_waiting_for_retry_is_logged_once`). LG1 with HL2; unit case 31; `docs/open-questions.md`, "development, 1". HL2 writes `waiting_for_retry` in a run that needs attention or is broken, and LG1 asks for the line "for every write". The code logs it there (`crates/pero-engine/src/run.rs:562`, before the check of `run.rs:569`), but the test has three writes of one run that never halts. Two seeded faults pass all 59 unit tests: no line in a halted run (`no_log_halted`), and a line also for a write that the store refused (`log_refused`). The acceptance targets cannot see the log. For the backlog: one test with an attempt that fails after the run needs attention, and one with a refused write of the decision, each comparing the `info` lines.

**2. P3. Two unit tests and one sentence of the open questions say that an order is pinned which cannot be observed.** `crates/pero-engine/src/tests/retries.rs:331-333` and `:353-354`; `docs/open-questions.md`, "development, 2", last sentence. Section 9.3 of the specification; reading case 37; HL1. The comments say that the tests pin "the ends first" against "the retry first", because with the retry first "the gate would have been asked before the run broke". It would not: a request is a future that is first polled at the next `Pending::ready` (`crates/pero-engine/src/run.rs:226-239`, `crates/pero-engine/src/pending.rs:72-75`), so a request that is added and then dropped in the same pass never reaches the gate. The seeded fault `due_first`, which asks for the due retries before the ends of the pass are taken, passes all unit tests and both targets. What the two tests do hold is HL1 itself: they fail when the check of `run.rs:196` is taken away, whole or by half (`due_in_halt`, `due_in_broken`, `due_in_attention`). The first test of case 30 (`retries.rs:265-269`, an end and a permit) pins its order for real. For the backlog: the two comments and the sentence say that this order cannot be seen from outside and that the tests hold the check for a halted run.

**3. P3. No test repeats a lookup of the working directory that has succeeded.** `crates/pero-engine/src/run.rs:397-414`. WT5 ("at every attempt the working directory is looked up anew"), 200 W1. The cases 11 and 12 repeat a lookup that was refused, and they fail when the first answer is kept whatever it was (`keep_workdir`). When only a found folder is kept for the later attempts (`keep_workdir_ok`), all unit tests and both targets pass. This is a gap of the approved cases and not of the development: no case of `test-cases.md` asks for it. For the backlog: a case in which the folder of attempt 1 is gone, or another one has appeared under the space's own apps root, before attempt 2.

**4. P3. No test reaches a fourth wait through the decision.** `crates/pero-engine/src/retry.rs:59`; `crates/pero-engine/src/tests/retries.rs:120` and `:190`. DL3. `retry_delay` itself is compared with the whole table of DL2, by the frozen case 25 and by `retries.rs:156`. That the decision hands the number of the ended attempt to it is tested up to the third wait: a decision whose power stops growing after the third ended attempt (`cap3`) passes everything. One more row in the test of `retries.rs:120` would hold it.

**5. P3. A wrong engine makes unit tests wait without an end.** `crates/pero-engine/src/tests/support.rs` (`seen`, `seen_times`). `CLAUDE.md`, "Tests and time"; code review 1 of 200, point 9, still open. Six of my 36 fault runs of the unit tests did not end by themselves (`one_too_many`, `no_start_failed`, `keep_permit`, `finish_waiting`, `first_result_file`, `wait_not_dropped`) and had to run under a time limit. With retries there are more ways to leave a bench waiting than in 200. Nothing new is asked of this task; the backlog entry of 200 gains weight.

**6. P3. `Pending::wait` and `Pending::request` are the same function, and the member that marks both is still named `request`.** `crates/pero-engine/src/pending.rs:54`, `:73-81`, `:105`. HL1. The doc comments say what is meant, and `drop_requests` says that it drops the waits too, so nothing is wrong. A name such as `dropped_when_halted` for the member would say what the set does with a slot.

## The code against the specification

- **RT1, RT4, 5.11 (one write).** The three places of RT1 all end in `attempt_failed` (`run.rs:320`, `:347`, `:524`). It takes the decision, sets the status and `retry_at`, and makes one call of `write_step` (`run.rs:534-551`, or `step_failed` at `:637` for `failed`). No write lies between the end of the attempt and the decision. Cases 1, 2, 10, 12.
- **RT2, RT3, RT9.** `is_retried` (`retry.rs:31-40`) is an exhaustive `match`, so a new reason breaks the build. `lost` never reaches the decision (`run.rs:508-523`), and the function refuses it as well. Cases 6, 7, 8, 9 and unit case 28; the faults on every reason are caught.
- **RT5, DL3, DL4 (what design review 2 left to this review, G1).** `retry_at(state, settings)` is a function of the step state and the settings and of nothing else (`retry.rs:49-61`): it reads `ended_at` and `number` of the last attempt in the state, which for an attempt with a result is `StepResult::ended_at` (`attempt.rs`, `record_result`). The clock does not enter. The second test of case 6 and case 16 fail when the moment is counted from the clock (`at_from_clock`) or the sleep is a length from now (`sleep_from_now`).
- **DL1, DL2.** `retry_delay` (`retry.rs:16-27`): no loop, `checked_pow` and `checked_mul`, `u64::MAX` when either does not fit, zero for a delay of zero, `ended` 0 as 1. I checked every row of the table of DL2 by hand against the code. It is the one new public item (`lib.rs`), D23.
- **WT1, WT6, WT9, DS2, DS3.** After the write the permit is dropped, then one `sleep_until(retry_at)` is held in the set of the run task (`run.rs:551-577`). This is the only sleep of the crate; nothing calls `Clock::sleep`, names `tokio::time` or starts a task or a thread (reading case 34). A step that succeeds, is lost or has no attempt left creates none.
- **WT3, GT1, GT2, GT3.** A completed wait becomes a request to the gate, with the pool of the step, in the order of the file (`run.rs:196-199`, `:226-239`). Case 18 holds once per attempt and no permit through the wait; `keep_permit` is caught by the cases 18 and 15.
- **WT4.** The number is the count of attempts plus 1 (`run.rs:308`); the write of A5 clears `retry_at` (`run.rs:327`); after a start failure before the launch, `invocation` stays as it was (`run.rs:313-322`).
- **WT5.** `prepare` runs whole at every attempt: the lookup, the output folder accepted as found, the secrets fetched, the files of `attempt_files(run, key, number)`, the same environment with no variable for the number (`run.rs:383-463`). Nothing in the crate removes or empties the output folder. Cases 1, 9, 11, 13, 17, 26, 27.
- **WT7, 5.11 (O8, Z4).** The run task ends when its set is empty, and a wait is in the set. Case 5; `finish_waiting` fails 20 of 27 tests.
- **WT8.** A delay of zero is written and waited for like any other. Case 4.
- **HL1 to HL4.** `drop_requests` drops the waits with the requests (`pending.rs:105`); a retry that comes due in the pass in which the run halts is not asked for (`run.rs:196`); an attempt that fails in a halted run gets the same document and no wait (`run.rs:569`); a refused write of the decision starts no wait (`run.rs:553`). Cases 19 to 24 and unit case 30.
- **NC1, NC2, FR1, DS1.** Outside the tests the crate reads no `check` and names neither `ResultCheck` nor `jsonschema`; `CheckFailed` stands only in `is_retried`; the file system is touched only in the two places of 200 Y3 (reading case 38, unit case 33).
- **LG1, LG2.** One line at `info` after the write has passed, with the run, the step, the number, the reason and `retry_at`, and no detail (`run.rs:556-568`).
- **D20, D23, section 10.** `engine.rs`, `gate.rs`, `launch.rs` and `error.rs` are not in the diff; no manifest and no lock file changed; no dependency added (reading case 35, command cases 42 and 44).
- **Code rules.** No `unwrap`, `expect`, `panic!`, `unreachable!`, `unsafe`, printing, system time or real sleep in the added product lines (reading case 36); `unwrap_or` and `unwrap_or_default` are the only matches.

## The two assumptions of the development

**1. The line of LG1 is written after the write has passed, not when the store refuses it.** It stands as an assumption. LG1 says "for every write of RT4 with `waiting_for_retry`", and a write that the store refused left nothing on disk that says a retry is due; the refusal is logged as the failure of the engine that it is (200 Z1, `break_run`). It contradicts neither the specification nor the concept. In a run that needs attention or is broken the line is written when the write passed, which is what LG1 with HL2 asks. The wording holds the decisions "Output and log" and "Errors": it goes through the `log` facade, starts in lower case, has no full stop, names the run as 200 I2 does, the step, the number of the attempt, the reason and `retry_at`, and holds no detail, no command text and no secret value (unit case 31 compares the whole lines and searches them for the three). Finding 1 is that no test holds the assumption.

**2. Inside one pass of the run task: the ends of attempts, then the due retries are asked for, then the permits start.** It stands as an assumption. WT3 gives the order of due retries among themselves and 200 O5 that of permits, and the code keeps both (`run.rs:197`, `:200`); no statement gives the order between the three kinds. Ends before permits is the order of 200 and is pinned by the first test of case 30. Ends before due retries cannot be observed at all (finding 2), so the assumption is weaker than its text says: what matters, and what is tested, is that the due retries are asked for after the check for a halted run, which HL1 wants.

## The unit tests of 200 that changed

- `crates/pero-engine/src/tests/broken.rs` (18 lines): `Recorder`, `RECORDER` and `record_the_log` became `pub(super)`, and `Recorder` got the method `lines_of(id)`, which gives the lines that name one run. No test body and no assertion changed.
- `crates/pero-engine/src/tests/support.rs` (5 lines): `TestLauncher::launch` takes the last launch of a step (`rfind`) where it took the first (`find`), and two doc comments say so. Every unit test of 200 has one launch per step, so both give the same launch there.
- `crates/pero-engine/src/tests/mod.rs`: one line, `mod retries;`.

No assertion of 200 was weakened. The 44 unit tests of 200 pass unchanged, as do the frozen targets `engine_core` (72) and `engine_core_real` (8).

## Design rules

- **One writer, through the state store interface.** Every write of this task is `RunStore::write_step_state` with the whole document (`write_step`). The engine opens no state file, and the result is still read once through `RunStore::step_result` (unit case 29; `read_first` and `first_result_file` are caught).
- **Steps survive a restart; only the active run markers are read.** The specification places the adoption in 203 and 212 (sections 1 and 6) and asks of this task the documents and the function. The code builds nothing for a restart, which matches. What a dead daemon leaves for a step that waited: the step state with `waiting_for_retry`, `retry_at` and its attempts; the run state `running` with its marker, which only a finished status removes. The sleep lives in the run task and is gone with the daemon; nothing of it is on disk and nothing needs to be. No attempt is lost or added: the decision is in the write that records the end, the next number comes from the state, and the wait is until a recorded moment. For an end that was never recorded, `retry_at` gives the later daemon the same decision from the state and the settings. This task adds no read at start.
- **Time only from the clock.** `clock.now()` for the start of an attempt and `clock.sleep_until(retry_at)`; nothing else.
- **One thread.** No new task, no `spawn_local`, no thread; the wait is a future in the set that the run task polls itself. The only `spawn_blocking` is the lookup of 200.
- **No `Send` bound asked of a caller.** `Pending::wait` takes `impl Future + 'static`; `retry_delay` is a plain function.
- **Secrets.** The decision, the log line and the state hold no secret value; case 13 searches every file below the data root and every written document.
- **Scope.** Nothing of the result check, of hooks, of cancel or of recovery is built.

## Lightness

A step that waits costs one slot in the set of its run task (a flag behind an `Arc`, and a boxed future that holds the sleep of the clock and an index): a few hundred bytes, the same from the first second of the wait to the last. Nothing grows with the waiting time. There is no task, no thread, no timer outside the clock and no loop that asks whether the moment has come.

With the system clock a sleep holds its deadline and one Tokio timer, which it sets again at most every 30 seconds (`SystemClock::MAX_TIMER_WAIT` in `pero-platform`), replacing the old one. So a waiting step wakes its run task at most once in 30 seconds, and a wake walks the slots of that run and polls the one future that was woken. A run with 1 000 waiting steps, the most that a workflow can have, is about 33 wakes a second, each a walk over 1 000 flags: far below one percent of a processor. A delay that does not fit (case 16) costs the same one wake in 30 seconds until the run is cancelled. The cadence belongs to the platform clock and not to this task.

## Seeded faults

All in a scratch copy of `HEAD` under `target/cr1-201/ws/`, never in the files of the worktree. Each fault is a switch in the copy, turned on alone by an environment variable, so one build serves all. Without a switch the copy gives 59, 27 and 2 passed. "Did not end" is a unit test that waited until the time limit of 90 seconds.

| Fault | What the copy does | Unit tests | `engine_retries` | `engine_retries_real` |
| --- | --- | --- | --- | --- |
| `due_in_halt` | A retry that comes due in the pass in which the run halts is asked for | 2 failed (case 30) | passed | passed |
| `due_in_broken` | The same, only for a broken run | 1 failed (case 30) | passed | passed |
| `due_in_attention` | The same, only for a run that needs attention | 1 failed (case 30) | passed | passed |
| `due_first` | The due retries are asked for before the ends of the pass | passed | passed | passed |
| `due_unsorted` | Due retries are asked for in the order their attempts ended | 1 failed (case 32) | case 15 | passed |
| `due_reversed` | Due retries are asked for in the reverse order of the file | 1 failed (case 32) | case 15 | passed |
| `linear` | The decision uses delay × (1 + (n − 1) × (backoff − 1)) | 2 failed (case 28) | passed | passed |
| `mul_n` | The decision uses delay × backoff × (n − 1) from the second wait | 1 failed (case 28) | passed | passed |
| `double` | The decision uses delay × 2^(n − 1), whatever the multiplier | 1 failed (case 28) | passed | passed |
| `cap3` | The power stops growing after the third ended attempt | passed | passed | passed |
| `wrap_add` | A sum beyond `Timestamp::MAX` falls back to `ended_at` | 1 failed (case 28) | case 16 | passed |
| `at_from_clock` | `retry_at` counts from the clock at the write | passed | cases 6, 16 | passed |
| `sleep_from_now` | The sleep is a length from now, not until `retry_at` | passed | cases 6, 16 | passed |
| `one_too_many` | A step gets one attempt more than `attempts` | 4 failed, 6 did not end | cases 2, 3, 10, 12, 14 | passed |
| `retry_stopped` | `stopped` is retried | 1 failed (case 28) | case 7 | passed |
| `retry_lost` | `lost` is retried by the decision | 2 failed (case 28) | not run | not run |
| `no_check_failed` | `check_failed` is not retried | 1 failed (case 28) | not run | not run |
| `no_start_failed` | `start_failed` is not retried | 2 failed, 1 did not end | cases 6, 10, 11, 12 | passed |
| `no_timeout` | `timeout` is not retried | 1 failed (case 28) | case 6 | passed |
| `halted_fails` | An attempt that fails in a halted run is written `failed` | passed | cases 21, 24 | passed |
| `wait_in_halt` | A wait is started in a halted run | passed | cases 21, 24 | passed |
| `wait_not_dropped` | A halting run keeps its waits | 1 did not end | case 20 | passed |
| `keep_permit` | The permit is kept through the wait | 4 did not end | cases 15, 18 | passed |
| `finish_waiting` | The run finishes while a step waits | 7 failed, 3 did not end | 20 failed, case 5 among them | cases 26, 27 |
| `keep_retry_at` | The write of A5 keeps `retry_at` | 1 failed (case 33) | cases 1, 4, 6, 9, 11, 18 | cases 26, 27 |
| `first_log` | Every attempt gets the log file of attempt 1 | passed | cases 1, 11 | case 26 |
| `first_result_file` | Every attempt gets the result file of attempt 1 | 3 failed, 2 did not end | 12 failed | cases 26, 27 |
| `read_first` | The result of attempt 1 is read for every attempt | 5 failed | 13 failed | cases 26, 27 |
| `keep_workdir` | The first answer of the lookup is kept | passed | cases 11, 12 | passed |
| `keep_workdir_ok` | A found working directory is kept | passed | passed | passed |
| `empty_out` | The output folder is emptied before a later attempt | passed | case 17 | cases 26, 27 |
| `keep_secrets` | The secrets of attempt 1 are used again | passed | case 13 | passed |
| `log_refused` | The line of LG1 also for a refused write | passed | not run | not run |
| `no_log_halted` | No line of LG1 in a halted run | passed | not run | not run |
| `no_log` | No line of LG1 | 1 failed (case 31) | not run | not run |
| `log_detail` | The line of LG1 holds the detail | 1 failed (case 31) | not run | not run |

What this shows:

- Both survivors of the acceptance author are caught by the new unit tests: `due_in_halt` by the two tests of case 30 with a due retry, `linear` by two tests of case 28. Their neighbours are caught too, except `due_first` and `cap3`.
- The three faults that nobody had seeded are each caught by the cases that assert them: a run that finishes while a step waits by case 5 (and 19 others); the secrets of the first attempt by case 13; the working directory of the first attempt by the cases 11 and 12; the output folder by case 17 and both cases of the real wrapper. WT5 keeps the output folder between attempts, so the fault is the emptying.
- Five faults survive everything. `due_first` changes nothing that can be observed (finding 2). `log_refused` and `no_log_halted` are finding 1, `keep_workdir_ok` is finding 3, `cap3` is finding 4. None is a fault that an approved case should have caught and did not: the approved cases that name these statements pass for a reason the case text allows.

## What I ran

On macOS 27 (aarch64), the worktree at `04cfc11`:

- `cargo test -p pero-acceptance --test ops_wire_prune case_67` alone: 1 passed. Then `scripts/check.sh` whole, once: exit 0, 88 test programs, 4293 passed, 0 failed, 0 ignored.
- The unit tests of `pero-engine`: 59 passed, three times, once with one thread.
- `engine_retries`: 27 passed, three times, once with one thread. `engine_retries_real`: 2 passed, three times, twice with one thread. No line "did not run".
- `engine_core`: 72 passed. `engine_core_real`: 8 passed.
- The scratch copy with no switch: 59, 27 and 2 passed. Then 36 faults: the unit tests for each, and both frozen targets for 30 of them.

On Linux (aarch64, the container `pero-linux-cr1-201` of the image `ubuntu:26.04`, the tree read-only, an ordinary user, the temporary folder on ext4, each command under a time limit):

- The unit tests of `pero-engine`: 59 passed. `engine_retries`: 27 passed, twice, once with one thread. `engine_retries_real`: 2 passed, twice, once with one thread. `engine_core`: 72 passed. `engine_core_real`: 8 passed. No wrapper or daemon process was left, and the temporary folder was empty.

By reading and by command:

- The frozen tests: `git diff --exit-code 66ab84a HEAD -- tests/acceptance` is empty, and against main the branch adds the eleven files of the two new targets and changes nothing else under `tests/acceptance/`.
- Command cases 39 to 46 hold: no manifest and no lock file in the diff; the diff names only the paths that case 44 allows; no workflow text of the two targets has a key of case 46.
- Reading cases 34 to 38 hold; case 37 with the remark of finding 2.
- `~/.pero` does not exist, before and after. After all runs, `pgrep -fl "pero wrapper|pero daemon"` finds nothing.

One incident: my first fault run of the unit tests (`one_too_many`) had no time limit and did not end. It was my own background command and I stopped it with the stop function of the session's own task runner, without `kill`. Every later fault run of the unit tests ran under `timeout 90`. Nothing was left of it.

## What I did not run

- Nothing on GitHub: no push, no pull request, no workflow.
- `scripts/check.sh` on Linux: the container ran the unit tests of the crate and the four engine targets, not the whole check. Nothing on x86-64.
- The two frozen targets against six faults: the four of the log line, which no acceptance test can see, and `retry_lost` and `no_check_failed`, which no run of this task can reach.
- A fault inside `retry_delay` itself: the growth faults sit in the decision, with the function left right. The function is compared with the whole table of DL2 by the frozen case 25 and by the unit test at `retries.rs:156`; I read both and did not seed against them.
- No measurement of memory or processor time for a run with many waiting steps: the section "Lightness" is from reading the code.

## Leftovers

Nothing of the worktree's tracked files was changed except this review. No `rm` was run.

- `target/cr1-201/` in the worktree, ignored by git: `ws/` (the scratch copy with the switches), `head.tar`, `out/` (the outputs of every run), `linux-root.sh`, `linux-user.sh`. The build folder `t/` is gone: `cargo clean` removed it (13 115 files, 2.2 GiB).
- In the Docker volume `pero-linux-ext4`: the folder `cr1-201` with an empty `tmp`. In the volume `pero-linux-target-137`: the folder `u201`, empty after `cargo clean` in the container (7 725 files, 2.9 GiB removed). The container itself is gone (`--rm`).
- No process of mine is left.
