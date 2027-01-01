Verdict: approved

# Code review 1 of 203-engine-rerun-attention

Reviewed: the local difference `origin/main...HEAD` of the branch `task/203-engine-rerun-attention` at cf11a2a (code at 518ae6c, main 2cc2ba2 merged in). The change of the product is in `crates/pero-engine/src/` only: new `adopt.rs`, `watch.rs`, `held.rs`, `run/tests.rs`; changed `run.rs`, `run/close.rs`, `engine.rs`, `error.rs`, `gate.rs`, `launch.rs`, `lib.rs`, `tests/mod.rs`. No manifest and no lock file changed. The twelve files under `tests/acceptance/` are those of step 2a, and the task folder and the section of `docs/open-questions.md` are the designer's.

No P0, P1 or P2 finding. Seven P3 findings for the backlog. The code follows the statements AD1 to AD13, TU1 to TU10, WA1 to WA12, LS1 to LS8, CT1 to CT8, RG1 to RG6, GA1 to GA3, AL1 to AL3 and DC1 to DC5 as I read them, line by line, and 68 of 76 seeded faults fail a test; the eight that fail none are findings 1 to 5 below.

## Findings

### P0, P1, P2

None.

### P3, for the backlog

1. **P3. `crates/pero-engine/src/run/close.rs:150` to 152, `brought` is set twice.** `run_entry` sets `brought` for an entry of `on_failure`, and `end_entry` (`close.rs:283`) sets it at every end of an entry. Every way through `run_entry` that goes on reaches `end_entry`; the two that return before it have broken the run, which decides nothing. So the first assignment has no effect, and the fault `onfailure_not_brought` (the line removed) fails no test. Reference: CT5, third clause. Either line may go; as the code stands the third clause of CT5 is held only through the second.

2. **P3. No test holds CT5 for the end of a watched entry (`close.rs:283`).** A run found in `needs_attention` with an open attempt of `on_failure.0` and a notification list that has not fired: the watch ends, and by the developer's reading 5 (“an attempt of the run” is one of a step or of an entry) the notification is decided. With the assignment in `end_entry` removed (fault `entry_end_not_brought`) every test passes, so neither the reading nor the other one is held. The reading is the one that the specification allows and that A6 of `docs/open-questions.md` describes (“taken up only where they were under way”); a case for it goes through specification review. Reference: CT5, second clause; cases 33 and 34 of `test-cases.md`.

3. **P3. No test holds CT5, first clause, for a workflow without `on_failure` (`crates/pero-engine/src/run.rs:385` to 390).** When the take-up writes `needs_attention` (TU2) and the workflow has a notification and no `on_failure` hook, only `brought = true` at `run.rs:387` lets the attention close decide. The fault `tu2_not_brought` fails no test: in the first form of case 18 `on_failure.0` starts, which sets the flag on its own; the workflow of the second form has no notification; in the third form the end of `b` sets the flag. Reference: CT5 (“it wrote the status `needs_attention` (TU2, LS4)”), TU2.

4. **P3. Three smaller statements that no test holds.** Each is right by reading; each fault fails no test.
   - TU6, last sentence (`run.rs:421` to 423): in a run that needs attention no wait is started for a step that waits for its retry. Fault `halted_waits` (the wait is started, and the run task stays open until `retry_at`): the fourth row of case 19 adopts such a run after the moment has passed, so the wait of the fault is over at once; no case adopts one whose moment lies ahead.
   - TU4, steps before entries (`run.rs:408` to 419). Fault `entries_first`. No daemon leaves a run with an open attempt of a step and one of an entry, so the order shows only in a state made by hand.
   - LS1, third clause (`run.rs:937`): `is_alive` is not asked when the first read after a failed wait gave a usable result. Fault `alive_with_result` (it is asked all the same): one more question and one more read, and the same document.

5. **P3. The two `info` lines of AL1 are held by reading only (`crates/pero-engine/src/adopt.rs:126` to 132, `run.rs:1044` to 1049).** The faults `adopt_no_log` and `restart_no_log` fail no test; `test-cases.md` gives the lines of the log to the reading case 58, and by reading both are there, with the status the run was found in and with nothing of AL3. One wording: the line “the step is safe to restart and is started again” is also written in a run that starts nothing more (LS5), where this daemon starts nothing and the step only waits for a resume or a later adoption. Reference: AL1, LS5.

6. **P3. `AdoptError::Take` has no test (`adopt.rs:61` to 66; N4 of design review 2).** The store of the unit bench passes `take_run` on (`crates/pero-engine/src/tests/support.rs:289`), and its `refuse` serves writes only. N4 asked for a unit test “if its store can refuse”; it cannot today, and a refusal of `take_run` by the same switch would be a few lines. By reading the arm is right: the error is `Take` with the cause boxed, nothing was written, and the note in the list goes with the hold. Reference: AD2, AD11.

7. **P3. Two rules are held by a unit test alone.** The order AD6 before AD7 and AD8 (fault `cancel_late`: only `adopt::tests::a_run_with_a_cancel_request_and_no_context_answers_cancel_requested` fails, as N6 of design review 2 settled), and TU3 “and no attempt” (fault `tu3_attempts`: only `run::tests::case_52_a_step_that_is_marked_or_has_an_attempt_is_left_as_it_is` fails; no daemon writes `waiting` with an attempt). Nothing is owed; recorded so that a later change of either test is weighed. That a loss whose watch ended *not known* is not certain is also held by a unit test alone (fault `notknown_certain`); no step reaches it, because a step always has a timeout.

## The nine points of the main session

**1. The decisions of an adoption.** `adopt` (`adopt.rs:51` to 144) follows 5.1 in its order: the note in the list (AD1), `take_run` (AD2), `run_state` (AD4), the finished status (AD5), the space (AD3), the cancel request (AD6), `run_context`, `workflow_copy` and `check_bytes` (AD7), `step_states` and `first_unusable` (AD8), the run task (AD9).
- Not active: `take_run` answers `NotActive`. Leftover: it answers `Leftover`. Neither reads anything more.
- Finished: a state that is `success`, `failed` or `cancelled` is written again unchanged, before the space is looked up, and nothing else is read. A refused write is `Write`.
- Taken up: a run that is `queued`, `running` or `needs_attention`, of a known space, without a cancel request, with a context, a workflow copy that passes the check and step states of which each is `running` exactly when its last attempt is open.
- Every `Err` leaves the marker and takes the run out of the list, because the hold is dropped at every return but the last.
- Nothing is written before the run is taken: the store is asked for `take_run` first, each read is called once, and the only write of `adopt` is that of AD5. The order AD6 before AD7 and AD8 is as 5.1 has it (`adopt.rs:95` to 105), and the developer's unit test fails when the check is moved behind AD8.

**2. The lost attempt.**
- F1: `WatchEnd::is_certain` (`watch.rs:88` to 93) is true for a result and for a wrapper that is gone only. A loss by the time rule reaches `restart_after_loss` with `certain` false (`run.rs:933` to 936 and 988), so a safe step is written `lost` and the run needs attention (cases 22 and 25; faults `time_certain`, `alive_blind`, `live_resets`).
- F2: `finds_result` (`watch.rs:59` to 69) sends `ReadStateError::Storage` to the liveness and the time rule, and the refusal is logged once (faults `storage_result`, `storage_skip_alive`).
- F3: a look is the read, then the question, then the rule, then the one sleep, and `TimeRule::waited` counts after the sleep, so “has looked” in the cases is the look after the wait (faults `look_early`, `look_late`, `count_always`, `ask_first`).
- `WATCH_POLL` is 2 s and `LOST_ROOM` 5 s. `lost_after` is the saturating sum with `pero_wrapper::LOG_DRAIN`, `waits_until_lost` the division rounded up; 60 s and 60 s give 126 s and 63 (cases 45 and 49).
- `restart_after_loss` is `safe_to_restart`, `certain` and the last earlier attempt not `lost`, and looks at the last element only (fault `any_lost_earlier`).
- A restart is written `waiting_for_retry` with `retry_at` equal to the `ended_at` of the lost attempt, so it is due at once (`run.rs:1025` to 1054; fault `restart_delay`). It is not bounded by `retries.attempts` (fault `bounded_attempts`), and the second loss in a row needs attention (fault `restart_twice`).
- A step that is not safe is never restarted, and is not asked about after a failed wait (faults `unsafe_restarted`, `alive_unsafe`). A step that is found `lost` stays `lost` whatever its settings say (fault `found_lost_restarted`).
- After a wait that failed, `is_alive` is asked once, and only for a step that would be restarted; `Ok(false)` makes the loss certain and the result is read once more before anything is written (`run.rs:937` to 960; faults `wait_err_certain`, `alive_true_certain`, `alive_err_certain`, `no_reread`).

**3. The watch.** `Watch::look_until_ended` (`watch.rs:165` to 225) is the only loop. It ends when a look finds a result, when `StepLauncher::is_alive` answers `Ok(false)`, when the count of waits reaches `waits_until_lost` at a blind look, or at the first blind look when no time is known. A wrapper that answers alive is watched as long as it lives, which is K3 of the specification; it ends by its own timeout. Every turn awaits `Clock::sleep(WATCH_POLL)`, the one sleep, so the loop cannot spin. Nothing reads the system time, and the crate calls `sleep` with no other length and `sleep_until` with a `retry_at` only (reading case 54). `wrapper_is_alive` is named in `launch.rs:71` only (reading case 55). The end of a watch runs the end sequence of 200 5.7 from E2: for a step through `end_attempt` with the result read once more (WA7, WA8; fault `no_reread_watch`), for an entry through `record_end` and `end_entry`, and a lost watched entry does not break the run (CT8; fault `watched_entry_breaks`). The settling of a lost entry is the same loop without the read (CT6; faults `settle_reads`, `settle_skip`).

**4. `run.rs` and `run/close.rs` against 200, 201 and 202.** Every merged behaviour stands. What changed in meaning for a run that `start_run` started:
- `run_admitted` runs the take-up also after a refused first write; the take-up guards each part on `broken`, and the answer is the same error as before.
- `Graph::new` counts the needs from the states, which for a created run are all `waiting`, so every need counts as before. `reused` is a need that is met and a step that has ended (TU8; the row of 200 O2 and F1 in section 12).
- The run permit comes back from `drive` and is dropped by `spawn`, before the hold, and is kept for a run that ends in `needs_attention` (RG4; the row of 200 G4 in section 12). No frozen case of 200 to 202 compares that permit; cases 32 and 43 of this task hold it.
- `end_attempt` takes the restart decision; for a step without `safe_to_restart` nothing is asked and the document is the one of 200. Under the fault `unsafe_restarted` 18 frozen tests of the three older targets fail, one older unit test fails and eleven wait.
- The close has one rule for both kinds of run.

The readings of the developer, each weighed as a reading or a decision:
- Reading 3, CT1 to CT5 for every close: a reading. For a started run the entries are empty when its one close begins and `brought` is always set before the run reaches its attention close, so 202 NF4 and NF5 hold unchanged, and the targets `engine_hooks` and `engine_hooks_real` pass.
- Reading 4, CT3 “an entry of that list”, whatever its index: the words of CT3.
- Reading 5, the end of an attempt of an entry also brings the run to its close: a reading that CT5 allows and A6 describes. No test holds it (finding 2).
- Reading 7, open attempts are watched in a run that needs attention or is broken: TU4 names no status, and TU9 and WA11 ask for it; a broken run awaits what runs, as in 200.
- Reading 8, TU2 after TU1 for a `queued` run with a lost step: the order of 5.2.
- Reading 11, RG1 for `start_run`: the words of RG1 and the row of 200 G4.
- Reading 12, AD8 checks only the entries that have a state: the words of AD8.
- Readings 1, 2, 6, 9, 10 and 13 are readings as well.

None is a decision that the specification did not take.

**5. The trait methods and the held list.** `Gate::run_again`, `Gate::step_again` and `StepLauncher::is_alive` have bodies as 4.2 and 4.3 give them. No method without a body was added, no bound of `Engine` or of an existing `impl` block changed, and the frozen stand-ins of 200 to 202 compile and pass unchanged. `HeldRuns` (`held.rs`) is one `RefCell<Vec<(RunRef, Option<Box<dyn Any>>)>>`, private to the crate and shared by the clones of an engine. A run is in it from `Hold::take`, before anything is awaited. It leaves when its hold is dropped: at every answer of `adopt` but `Driven`, and when its run task ends in any way but `Ok(NeedsAttention)`, an aborted task included, because the hold lives in the future of the task. A run that rests keeps its entry and its run permit until the list is dropped with the last clone of the engine. `with_gate` and `with_history` give an engine with an empty list and say so (RG6).

**6. State files and writers.** The engine writes through `RunStore::write_run_state` and `RunStore::write_step_state` and nowhere else, so every write is the store's temporary file and rename. It reads results through `step_result` and never writes one. `take_run` is used as 110 gives it: `Taken` and `Owned` go on, `NotActive` and `Leftover` are answers, an error is `Take`. `adopt` reads the documents of the one run that it is given and no list of runs. The history is read in one place, the look-back of a close (`close.rs:93`), and not for a list that has fired nor for a run found at rest. `accepted_workflow` is called by `start_run` only, `accepted_record` nowhere. Secret values still go into the launch and the mask only; the new log lines and the texts of `AdoptError` name the run, the space, the step, the attempt and a status, and an `error_line` of a storage or process error.

**7. Code rules.** The nine added lines with `unwrap()` are all test code: `adopt.rs` 209, 460, 467, 474, 476 and 492 stand in `#[cfg(test)] mod tests` (from line 197), `held.rs` 97 and 114 in `#[cfg(test)] mod tests` (from line 78), and `run/tests.rs` 13 in a file that `run.rs` includes under `#[cfg(test)]`. Outside tests the crate has no `unwrap`, `expect`, `panic!`, `todo!`, `unimplemented!`, `unreachable!`, `unsafe`, no printing and no reading of the system time; the workspace clippy with `-D warnings` is clean on Linux. `AdoptError` is a `thiserror` enum with the ten variants and the texts of 4.6, every cause boxed, not `#[non_exhaustive]`; the developer's test holds its size at 128 bytes at most. The log goes through the `log` facade, with the lines of AL1 and AL2.

**8. The unit tests.** The 21 new tests call a function and compare its answer, as 10.4 asks; each is true to its case (49, 50, 51, 52, 53, 53a) or to the statement it names. Case 50 compares with the sentence of LS2 over every input, which is what the case asks. The one async test awaits `adopt` alone, which waits for nothing but the store, so no new test can wait for ever on the bench (reading case 61). The fault table follows.

**9. Size and shape.** About 2100 lines of product and unit test code, readable in one session. Nothing of 204, 207, 208 or 211 is built beyond what the specification names for them (the refusal of AD6, `reused` as a need that is met, the list with the permit of a resting run, the two gate methods with bodies). Nothing of a later wave, nothing half done, no marker left in the code.

## The fault table

Faults were seeded in a scratch copy of HEAD (`target/cr1-203/tree`, from `git archive`), never in a tracked file: one switch, read from an environment variable, and one build for all faults. A run is the unit tests of the engine and the eight engine targets, each program under a time limit of its own. The run without a fault passes (98, 117, 3, 72, 8, 64, 3, 27, 2), before and after the series. “adopt” is `engine_adopt`, “real” is `engine_adopt_real`; the number is how many tests fail. The six older targets pass under every fault but `unsafe_restarted`.

The nine faults that the acceptance author named, and the order of N6:

| Fault | Statement | Fails |
| --- | --- | --- |
| `time_certain`: a loss by the time rule counts as certain | LS1, F1 | unit 1; adopt 2 (cases 22, 25) |
| `storage_result`: a refused read ends a watch as a result | WA1, F2 | unit 1 (53a); adopt 3 (case 69) |
| `look_early`: the time is up one wait early | WA4 | unit 1; adopt 13 (cases 22, 23, 35, 69) |
| `look_late`: one wait late | WA4 | unit 1; adopt 13 |
| `restart_twice`: restarted after a second loss in a row | LS2 | unit 1 (50); adopt 5 (cases 38, 44, 70, 71) |
| `bounded_attempts`: the restart bounded by `retries.attempts` | LS6 | adopt 11; real 1 (case 48) |
| `adopt_cancel`: a run with a cancel request is adopted | AD6 | unit 1; adopt 1 (case 07) |
| `rest_decided`: a run at rest is decided again | CT5 | adopt 3 (cases 32, 35) |
| `drop_held`: a run that rests leaves the list | RG3 | unit 1; adopt 3 (cases 14, 32, 43) |
| `rest_no_permit`: a run that rests gives its permit back | RG4 | adopt 2 (cases 32, 43) |
| `no_reread`: no second read after a failed wait and “gone” | LS1 | adopt 1 (case 74) |
| `no_reread_watch`: no read after a watch that ended “gone” | WA7, WA8 | adopt 2 (cases 16, 69) |
| `cancel_late`: AD6 behind AD7 and AD8 | 5.1, N6 | unit 1 only |

My own, `adopt.rs`, `held.rs`, `engine.rs`, `launch.rs`:

| Fault | Statement | Fails |
| --- | --- | --- |
| `owned_stop`: `Owned` answers `NotActive` | AD2, AD13 | unit 1; adopt 15 |
| `space_first`: AD3 before AD5 | AD5 | adopt 1 (case 05) |
| `fin_no_write`: a finished run is not written | AD5 | adopt 5 (cases 03, 05) |
| `ad8_skip`: the step states are not checked | AD8 | adopt 5 (case 06) |
| `adopt_no_log`: no line for an adoption | AL1 | **none** (finding 5) |
| `take_dup`: the list takes a run twice | RG5 | unit 2; adopt 5 |
| `hold_kept`: a run never leaves the list | RG2, AD11 | unit 2; adopt 23 |
| `start_not_held`: `start_run` does not note the run | RG1 | adopt 2 (cases 04, 43) |
| `alive_default_true`: the real liveness always “alive” | WA2 | real 1 (case 48, ended by the watchdog) |
| `alive_default_false`: the real liveness always “gone” | WA2 | real 1 (case 47, ended by the watchdog) |

My own, `watch.rs`:

| Fault | Statement | Fails |
| --- | --- | --- |
| `room_off`: `lost_after` without `LOST_ROOM` | 4.5 | unit 1; adopt 12 |
| `waits_floor`: the division rounded down | 4.5 | unit 1; adopt 1 (case 45) |
| `unsafe_restarted`: `safe_to_restart` not read | LS2 | unit: 2 fail and 11 wait, ended by the limit; adopt 11; `engine_core` 8; `engine_hooks` 5; `engine_retries` 5 |
| `any_lost_earlier`: any earlier loss forbids the restart | LS2 | unit 1; adopt 1 (case 44) |
| `document_no_result`: a result that does not read is no result | WA1 | unit 1; adopt 2 (cases 12, 72) |
| `notknown_certain`: a watch that ended not known is certain | LS1 | unit 1 only (finding 7) |
| `notknown_never`: without a time the watch never ends | WA5 | unit 1; adopt 1 (case 36, ended by the watchdog) |
| `count_always`: waits counted before the first blind look | WA4 | unit 1; adopt 1 (case 25) |
| `live_resets`: “alive” sets the count back | WA4 | adopt 2 (case 25) |
| `alive_blind`: “alive” counts as a blind look | WA4, K3 | adopt 5 (cases 13, 25, 36) |
| `unknown_gone`: an unknown liveness is taken for “gone” | WA2 | adopt 6 (cases 25, 35) |
| `ask_first`: the process is asked before the result is read | WA1, WA2 | adopt 6 (cases 12, 13, 72) |
| `storage_skip_alive`: after a refused read the process is not asked | WA2 | adopt 2 (case 69) |
| `poll_pace`: the sleep is 3 s | WA3, DC2 | adopt 26; real 1 (case 47) |
| `settle_reads`: the settling reads the result | CT6 | adopt 4 (case 35) |

My own, `run.rs` and `run/close.rs`:

| Fault | Statement | Fails |
| --- | --- | --- |
| `run_not_again`: `Gate::run` for every run | TU1, GA1 | adopt 7 |
| `queued_again`: `run_again` for a `queued` run | TU1 | adopt 1 (case 10) |
| `running_rewritten`: `running` written again | TU1, TU10 | adopt 56 |
| `tu2_skip`: no `needs_attention` for a lost step that was found | TU2 | adopt 3 (case 18) |
| `tu2_not_brought`: TU2 does not bring the run to its close | CT5 | **none** (finding 3) |
| `found_lost_restarted`: a safe step found `lost` is restarted | TU2 | adopt 1 (case 18) |
| `tu3_skip`: nothing is marked not run | TU3 | adopt 4 (case 17) |
| `tu3_attempts`: a waiting step with an attempt is marked | TU3 | unit 1 only (finding 7) |
| `reused_unmet`: `reused` is not a need that is met | TU8 | unit 1; adopt 1 (case 21) |
| `graph_fresh`: every need counted as unmet | TU8 | unit 1; adopt 1 (case 21) |
| `finish_no_reused`: `reused` is not an ended step | TU8 | adopt 1 (case 21) |
| `halted_not_watched`: no watch in a run that needs attention | TU4, TU9 | adopt 3 (cases 18, 34) |
| `entries_first`: entries watched before steps | TU4 | **none** (finding 4) |
| `step_not_again`: `Gate::step` for a watch | GA2 | adopt 4 (cases 08, 15, 20, 29) |
| `watch_before_permit`: the watch before its permit | TU4 | adopt 1 (case 08) |
| `watch_no_pool`: no pool for a watched step | TU4, GA2 | adopt 1 (case 20) |
| `settle_skip`: lost entries are not settled | TU5, CT6 | adopt 4 (case 35) |
| `halted_settles`: settled also in a run that needs attention | TU5 | adopt 1 (case 35) |
| `halted_waits`: a retry wait in a run that needs attention | TU6 | **none** (finding 4) |
| `no_retry_at_never`: a state without `retry_at` is never due | TU6 | adopt 1 (case 19) |
| `step_grace_default`: the default grace for a step | WA6 | adopt 1 (case 23) |
| `entry_grace_zero`: no grace for an entry | WA6 | adopt 4 (cases 23, 35) |
| `notify_no_defaults`: the list of a notification without the space | WA6 | adopt 1 (case 23) |
| `watched_entry_breaks`: a lost watched entry breaks the run | CT8 | adopt 6 (cases 23, 29, 36) |
| `wait_err_certain`: a failed wait counts as certain | LS1 | adopt 3 (case 40) |
| `alive_true_certain`: “alive” after a failed wait counts as certain | LS1 | adopt 1 (case 40) |
| `alive_err_certain`: an unknown liveness counts as certain | LS1 | adopt 1 (case 40) |
| `alive_unsafe`: the process asked for a step that is not restarted | LS1 | adopt 2 (cases 38, 41) |
| `alive_with_result`: the process asked although a result was read | LS1 | **none** (finding 4) |
| `end_not_brought`: the end of a step attempt does not bring the run | CT5 | adopt 2 (case 34) |
| `restart_delay`: the restart waits a minute | LS3 | adopt 10; real 1 (case 48) |
| `restart_no_log`: no line for a restart | AL1 | **none** (finding 5) |
| `entry_always_due`: an entry with an attempt starts again | CT1 | unit 1; adopt 14 |
| `second_waiting`: a second first state of an entry | CT1 | adopt 4 (cases 26, 31, 33) |
| `fired_lookback`: the history read for a list that fired | CT3 | adopt 3 (case 31) |
| `finish_needs_brought`: a finish close decides only when brought | CT4 | adopt 3 (case 30) |
| `onfailure_not_brought`: the start of `on_failure` does not bring the run | CT5 | **none** (finding 1) |
| `entry_end_not_brought`: the end of an entry does not bring the run | CT5 | **none** (finding 2) |

In the Linux container the run without a fault passed twice, and 22 faults were run: `unsafe_restarted`, `time_certain`, `notknown_certain`, `storage_result`, `look_early`, `look_late`, `restart_twice`, `bounded_attempts`, `adopt_cancel`, `cancel_late`, `rest_decided`, `drop_held`, `rest_no_permit`, `no_reread`, `no_reread_watch`, `ask_first`, `alive_default_true`, `alive_default_false`, `unknown_gone`, `notknown_never`, `halted_not_watched`, `graph_fresh`. For each the same test programs fail as on the Mac.

Ended by a limit: under `unsafe_restarted` the unit test program was ended by its time limit on both systems, with eleven tests of the older modules (`tests::ends`, `tests::closing`, `tests::halted`, `tests::broken`, `tests::retries`) still waiting; I count them as caught by the limit. No other program reached its limit; every other waiting test was ended by the watchdog of the acceptance harness.

## What was run

On the Mac, in the worktree, each under a time limit:
- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first: 1 passed.
- `cargo test -p pero-engine --lib`: 98 passed.
- The eight engine targets: `engine_adopt` 117, `engine_adopt_real` 3, `engine_core` 72, `engine_core_real` 8, `engine_hooks` 64, `engine_hooks_real` 3, `engine_retries` 27, `engine_retries_real` 2, all passed.
- In the scratch copy, built into a folder of its own: the run without a fault, then the 76 faults, one at a time.

In a Linux container (`ubuntu:26.04`, one run, the worktree mounted read-only, an ordinary user, `--locked --offline`):
- `cargo fmt --all -- --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `ops_wire_prune case_67`: 1 passed. The unit tests of the engine: 98 passed. The eight engine targets: all passed, with the numbers of the Mac.
- The scratch copy, in a second build folder: the run without a fault, 22 faults, the run without a fault again.
- No `pero` process was left after the tests, and the home folder of the test user held no `.pero`.

## What was not run

- `scripts/check.sh` as a whole. It is the integration step's, and I have no reason to doubt the developer's run.
- The tests of the other crates on Linux; the other 54 faults on Linux.
- No fault for `AdoptError::Take`, for the count “each once” of AD10 and for the once-for-an-attempt of WA12: no test can show them, and they are held by reading (cases 57, 58 and 59).
- The `pero` binary was never started by hand.

## Notes for later tasks

They bind nobody and are not for the rows of the board.

- **204 (cancel).** It replaces AD6. The developer's unit test in `adopt.rs` pins the order AD6 before AD7 and goes or changes with that statement; case 07 of `engine_adopt` is frozen and changes through specification review. To cancel a run that rests, 204 has to take the run and its permit out of the list: `held.rs` offers `Hold::take`, `Hold::rest` and the drop, and nothing that gives a resting entry back. The permit is kept as `Box<dyn Any>`, so getting it back with its type is a downcast to `G::RunPermit`.
- **207 (rerun with reuse).** `reused` is already a need that is met and an ended step, in the take-up and in the verdict (TU8), held by case 21 and one unit test. Nothing else of a reuse is built, and `reused_from` is not read.
- **208 (resume).** The same list and the same permit as for 204. A safe step that is lost in a run that starts nothing more rests as `waiting_for_retry` with a `retry_at` that has passed (LS5), so a resume finds it due at once. A step that is recorded as lost can still have a living wrapper (N5 of design review 2). `brought` belongs to one run task: the run task of a resumed run starts with it unset, and a finish close does not ask for it (CT4).
- **209 (the bound of the unit bench).** With this task a regression of the restart decision no longer fails the unit tests of the engine, it makes eleven of them wait for ever; `scripts/check.sh` would then hang and not fail. That raises the weight of the row.
- **211 (limits).** `run_again` and `step_again` are asked before anything else of a run task and of a watch, also for a run that needs attention and for an entry (with no pool). A restart after a loss asks `step`, like every start. A run that rests holds its run permit for the life of the engine, so a gate that counts keeps counting it until 204 or 208 takes it (A2 of `docs/open-questions.md`, a question for the person).
- **212 (recovery of the scheduler).** For one marker `adopt` asks the store for `take_run` and for at most four reads (the run state, the context, the workflow copy, the step states). After an `Err` the marker stays and the run is not held, so the next start tries again. `UnknownSpace` is not the only sign of a removed space (N3): a run without a state answers `NoRunState` first. `Held` is the answer for a run that is adopted twice. The order in which 212 adopts is the order in which the gate is asked `run_again`.
- **304 and 300.** `with_gate` and `with_history` must be called before the engine starts or adopts a run (RG6): the assembly builds the engine whole and only then hands it on.
- **The acceptance harness.** `tests/acceptance/src/exe.rs` builds the `pero` binary with a `cargo build` of its own, which follows `CARGO_TARGET_DIR` and not a `--target-dir` option of the outer command. A test run with `--target-dir` therefore leaves a second build folder under the default `target` of the workspace. It showed in my scratch copy only.

## Left on disk

- In the worktree, under `target/cr1-203/` (64 MB): the scratch copy `tree/` with the fault switch, `tree.tar`, `engine.diff`, the scripts `faults.sh`, `faults2.sh`, `summ.sh`, `summ2.sh` and `linux/`, and `logs/`. Its two build folders were cleared with `cargo clean`: `target/cr1-203/t` and the `target` inside the scratch copy, which the harness had made.
- The worktree's own `target` was used for the runs of the branch code and was not cleaned.
- In the Docker volume `pero-linux-target-137`: the folder `u203c` with `t` and `f`, both cleared with `cargo clean`. The container was removed by `--rm`.
- No `.pero` in the home folder, at the start and at the end.

## Slips of the rules

- Four read-only commands ended with a non-zero exit code because they named a file that does not exist or a program that is not installed (`grep` twice and `wc` once on file names that I guessed, `which` once).
- Several `grep` commands printed long output to the terminal and not to a file. One of them was long enough that the tool stored it in a file of its own outside the worktree; I did not choose that place.
- While the fault series ran I read the progress files of my own series a few times, in place of waiting for the notification alone.
- `pgrep -fl pero`, run once at the end, printed the command lines of two shells of another session. Nothing was done to them.
- `origin/main` moved by one commit while the review ran; the branch is one commit behind it. The review is of the difference from the merge base, which that does not change.
- No `rm`, no `kill`, no push, no pull request. No tracked file was changed but this one, and the scratch copy was edited with the file tools only.
