Verdict: approved

# Code review 1 of 202-engine-hooks-notify

Reviewed: the local diff `main...HEAD` of the branch `task/202-engine-hooks-notify` at `a9b0fb9`. The product change is the one commit `a9b0fb9` on the frozen tests of `a9bc4b4`: `crates/pero-engine/src/notify.rs` (new), `src/run/close.rs` (new), `src/run.rs`, `src/engine.rs`, `src/environment.rs`, `src/error.rs`, `src/lib.rs`, and the unit tests `src/tests/closing.rs` (new), `tests/support.rs`, `tests/texts.rs`, `tests/mod.rs`.

No P0, P1 or P2 finding. Six P3 findings, all for the backlog: five are gaps of the tests, one is a remark on the code. `scripts/check.sh` is green on the tree as it is. Of 92 faults seeded in a scratch copy, 89 are caught by the unit tests or by `engine_hooks`; the three that survive are the findings 1 to 3.

## Findings

### P0, P1, P2

None.

### P3 (backlog)

1. **P3. No test holds "a broken run has no close" for a run that is broken before its finish close.** `crates/pero-engine/src/run.rs:699`. Specification CL7 (first sentence), CE8. The seeded fault `broken_closes_finish` (a run that a refused write broke while its steps ran is closed all the same, with its hooks) passes the 77 unit tests and the 64 tests of `engine_hooks`. Case 14 holds the rule for a run that needs attention only. A test would be: HOOKS, the write of `a success` refused, `Err(WriteStepState)`, no event of an entry.
2. **P3. No test holds the reading that a stuck run has no close.** `crates/pero-engine/src/run.rs:716`. Specification CL1, CL7; 200 Z4; `notes.md`, "Where the specification leaves room". The seeded fault `close_for_stuck` (the close of a failed run is made before `RunError::Stuck`) passes everything. `tests::broken::case_80_*` make a stuck run, but their workflows have no hook.
3. **P3. The `warn` line for a failed wait of an entry has no test.** `crates/pero-engine/src/run/close.rs:238`. 200 E1 and I1, which 5.12 keeps; specification CE6. The seeded fault `no_wait_error_warn` (the line is not logged) passes everything. Cases 32 and 37 make the wait of an entry fail and do not read the log.
4. **P3. The branch for an entry that already has a state, and an attempt number above 1, cannot be reached in this task and have no test.** `crates/pero-engine/src/run/close.rs:148` and `:169`. Specification CE3, CE4; design review 1, F4. The code follows the two statements as they are written and decides nothing from "no state". Task 203 is the first that reaches the branch, and it should bring the test with it.
5. **P3. A regression in a close makes a unit test wait for ever and not fail.** `crates/pero-engine/src/tests/support.rs:135` (`Events::seen_times`), used by the new `crates/pero-engine/src/tests/closing.rs`. `CLAUDE.md`, "Tests and time" (a watchdog that only ends a failing test); specification 10.3. 13 of the 92 seeded faults left a unit test waiting for an event that never comes; for three of them (`always_in_attention`, `attention_close_twice`, `gate_asked_twice`) that was the only sign in the unit tests. `scripts/check.sh` then never ends, and the only sign is the line of the test harness that a test has been running for over 60 seconds. The acceptance harness ends such a test after 60 seconds with a failure. The bench is that of 200, so the property is older than this task; this task adds 18 tests on it.
6. **P3. The lists of a close are chosen with a wildcard arm.** `crates/pero-engine/src/run/close.rs:54`. Specification CL3, CL4. Only three statuses reach the `match` (the guard of line 40), so the behaviour is right. A status added later that gets a `Health` would silently get the lists of the attention close; naming `RunStatus::NeedsAttention` and returning for the rest would make the compiler ask.

## The nine points of the main session

**1. Secrets.** Holds. A secret value exists only between `SecretProvider::fetch` and the launch in `Driver::prepare` (`run.rs:491` to `:517`), and goes into `StepLaunch::env` and `StepLaunch::mask` and nowhere else. `close_environment` gets the path setting, the run context, the file names of the store, the list, the status and the id of the failed step: no secret. `Invocation::env` is built before the fetch and is the map without the secrets. A secret cannot take the place of one of the six variables: a name with the prefix `PERO_` is a start failure (`is_reserved`, case 06 row 3). No log line of the new code is built from a `StepLaunch`, an environment or a `detail`: the lines name the run, the key, the number of the attempt, the reason, the list, a count, and `error_line` of a `ListRunsError` or of the error of a wait. `RunError::Unsettled` holds a run address and a key. The new types: `Told` and `Command` have no `Debug`; `Health`, `NotifyEvent`, `NoHistory` and `LookBack` hold no value of a run. Seeded: `secret_in_invocation`, `secret_in_log`, `empty_mask`, `secret_not_passed`, all caught. Case 30 of the real target finds the value in no file of the run folder.

**2. Hooks run every time; only notifications have a space default.** Holds. The hooks of a close run before the look-back and do not depend on it (`close.rs:45` to `:66`). A hook that fails, cannot start or is lost does not stop the list (`run_list`). A hook is not run in four places only, each by a statement: a broken run (CL7), after CU1, `always` in the attention close (CL4), and a stuck run (finding 2, the developer's reading, which follows CL1 and 200 Z4). The default commands of a space are read in one place (`close.rs:71` to `:80`) and go into `notify_commands` only. Seeded: `hooks_silenced`, `default_as_hook`, `stop_at_failed_entry`, `stop_at_lost_entry`, `no_hooks_in_attention`, `no_always_when_failed`, all caught.

**3. The order and the writes.** Holds against section 5 and the table of section 6. For an entry: the permit, then the `waiting` write (only when the run task holds no state of the entry), then the start checks, then the `running` write with the invocation and the open attempt before the launcher is called, then the write with the process, then the wait, one read of the result, and the write of the end; the permit is a local of `run_entry` and is dropped after that. The engine is the one writer of these documents, through `RunStore::write_step_state`. The finished write comes after the close and reads the clock after it (`run.rs:732` to `:736`), and it is not made for a broken run. What a daemon that dies leaves: before the `waiting` write no state of the entry; after it `waiting` without an attempt; after the `running` write an open attempt without a process; after the launch an open attempt with a process; after the end a closed attempt; after the last entry the run still `running` with its marker. That is the table of section 6. F4: no code takes "no state" for "not started"; the presence of a state decides only whether `waiting` is written, and the number of the attempt comes from the attempts (finding 4).

**4. The look-back.** Holds. It is made once per close and not once per entry (`close.rs:85`), after the hooks, and not at all when the list of the event is empty (`close.rs:81`). One call asks for one run (`limit: 1`, `active_only: false`, the scope of the workflow), the first from the address of the run itself, each next one from `next`; it ends at the first run with a `Health`, at a page without `next`, at an error, or after `NOTIFY_LOOK_BACK` = 16 calls. A page without a run, a cut page, a page that names an unlisted run and a run that is queued, running or cancelled are passed over. The engine awaits `HistoryStore::list_runs` and does no pass of its own; the pass over the run folders is made by `FileStore::list_runs` on a blocking thread (`crates/pero-state/src/file/history.rs`), which is what "Async runtime" asks. Nothing calls the look-back but `close`, and this task has no restart code. Seeded: 18 faults on the look-back, on what it counts and on its two log lines, all caught.

**5. Time.** Holds. The new code reads the time with `self.engine.clock.now()` only: twice for an entry (`close.rs:174` for the start of its attempt, `close.rs:249` for its end) and once for the finished state (`run.rs:735`). It awaits no sleep and sets no timer; the one sleep of the crate is still the wait for a retry. The 18 unit tests use the `ManualClock` and wait for events, never for time.

**6. The fifth type parameter and the errors.** Holds. `Engine<S, P, L, G = Unlimited, H = NoHistory>`; the bounds of `S`, `P`, `L` and `G` are those of main; `gate.rs` and `launch.rs` are not touched, so no seam trait has a new method; `Engine::new` has its parameters and, with the defaults, its return type; `with_history` is as section 4.2 writes it; no `Send` bound. `RunError::Unsettled { run, step }` has the text of 4.6, held by `tests/texts.rs`. The product code has no `unwrap`, `expect`, `panic!`, `todo!`, `unimplemented!` or `unreachable!` (`unwrap_or` and `unwrap_or_default` only); the lint of `scripts/check.sh` is clean, tests included.

**7. The tests as a product.** See "Seeded faults" and "The unit tests" below. 92 faults, 89 caught, 3 survive (findings 1 to 3). Every decision D2 to D17 has at least one fault, and each of those is caught. The six survivors of the frozen tests are each caught by a unit test.

**8. Reading cases 38 to 42.** All hold; see below.

**9. Size and shape.** `run.rs` has 779 lines and stays readable: the close is a child module (`run/close.rs`, 312 lines) that reads the private state of the driver, `finish` has the two closes in some fifty lines (`run.rs:698` to `:750`), and `prepare` is one start sequence for a step and an entry, chosen by `Command::told`. Nothing of 206 is built (no `CommandStore`, no method for a notification without a run). Nothing of 203 (no resume, no adoption, no `safe_to_restart`) and nothing of 204 (no cancel, no call of a `StopFn`).

## Seeded faults

All in a scratch copy of the tracked tree under `target/cr1-202/`, switched at run time by an environment variable, one build. Each fault was run against the 77 unit tests of `pero-engine`; 77 of the 92 were also run against `engine_hooks`. "Caught" means a test failed, or a test hung until the time limit.

| | Unit tests | `engine_hooks` | Either |
| --- | --- | --- | --- |
| Run | 92 | 77 | 92 |
| Caught | 64 | 65 | 89 |
| Not caught | 28 | 12 | 3 |

Short names of the unit tests of `tests::closing`: 32a `case_32_…_holds_the_finished_state_back`, 32b `case_32_…_is_an_entry_like_any_other`, 32c `case_32_…_does_not_stop_an_attention_close`, 33 `case_33_…`, 34a `case_34_the_look_back_passes_over_pages_that_say_nothing`, 34b `case_34_each_page_that_says_nothing_is_passed_over`, 34c `case_34_…_at_an_error_and_at_its_bound`, F `a_failure_behind_pages_that_say_nothing_silences_the_notification`, R `a_recovery_is_reported_across_each_page_that_says_nothing`, O `the_look_back_is_made_once_for_a_notification_with_two_commands`, W `a_write_refused_inside_an_attention_close_breaks_the_run`, N `a_refused_write_of_a_notification_entry_breaks_a_run_that_needs_attention`, E `the_end_of_an_entry_is_written_in_a_run_that_is_already_broken`, 35 `case_35_the_failed_step`, 36a `case_36_the_lines_of_the_log`, 36b `case_36_a_look_back_that_ends_at_its_bound_is_logged`, 37a `case_37_the_result_of_an_entry_is_read_once_…`, 37b `case_37_the_permit_of_an_entry_that_cannot_start_…`. For `engine_hooks` the column names the first cases that fail and, in brackets, how many tests fail. "pass" means no test failed; "-" means not run.

| Decision | Fault | Unit tests | `engine_hooks` |
| --- | --- | --- | --- |
| The six survivors of the frozen tests | `look_back_per_entry` (NF5) | O, 36b | pass |
| | `attention_refused_ok` (CL7) | W, N | pass |
| | `no_end_write_when_broken` (CL7) | E | pass |
| | `stop_at_empty_page` (HS3) | 34a, 34b, 34c, F, R, 36b | pass |
| | `stop_at_cut_page` (HS3) | 34a, 34b, F, R | pass |
| | `stop_at_unlisted_page` (HS3) | 34a, 34b, F, R | pass |
| D2 | `no_output_dir` | pass | case 01 (1) |
| | `start_failure_lost` | 33, 37b | case 06 rows 1 and 3 (5) |
| | `no_running_write_before_launch` | 33, W, 37b, a hang | case 09 row 2 (22) |
| | `process_not_written_at_once` | 33, 37b, a hang | cases 12, 13 (21) |
| | `result_read_twice` (CE6) | 37a, E | - |
| | `end_written_twice` | 32a, 32c, 33, 37b, E | - |
| D3 | `always_first` | 32a, 32b, E, a hang | case 09 row 1 (28) |
| | `notify_first` | W, 32c, 36a | case 19 row 01 (12) |
| | `both_hooks_on_failure` | pass | case 19 rows 01, 03 (10) |
| | `no_always_when_failed` | pass | case 19 rows 01, 03 (13) |
| | `only_first_notify_command` | O, 36b | - |
| D4 | `hook_fail_fails_run` | 33, 37b | case 06 rows 1, 2 (6) |
| | `stop_at_failed_entry` | 33, 37b, 36a | cases 03, 24 (6) |
| | `stop_at_lost_entry` | pass | case 03 (1) |
| | `lost_entry_attention` | 32a, 32c | cases 03, 13 (2) |
| | `entry_retry_at` | 33, 37b | case 06 row 1 (9) |
| D5 | `finished_before_close` | ten tests, a hang | (49) |
| | `ended_at_before_close` | pass | cases 01, 03 (3) |
| | `close_twice` (CL9) | F, R, O, 33, 36a, 36b, a hang | (47) |
| D6 | `no_attention_close` | W, N, a hang | case 12 (4) |
| | `finish_after_attention` | W, N, 32c, six tests of 200 and 201 | cases 12, 13 (4) |
| | `attention_status_written_again` | W, 32c, four tests of 200 and 201 | - |
| | `attention_close_twice` (CL9) | 32c hangs | cases 12, 13 (4) |
| D7 | `always_in_attention` | 32c hangs | case 12 (3) |
| | `no_hooks_in_attention` | W, a hang | cases 12, 13 (4) |
| | `no_notify_in_attention` | N, 32c | case 12 (2) |
| D8 | `no_waiting_write` | nine tests, a hang | (49) |
| | `waiting_before_permit` | 37b | case 08 (1) |
| D9 | `no_timeout_starts` | 33 | pass |
| | `own_timeout_ignored` | 33 | case 21 (5) |
| | `wrong_grace` | pass | cases 05, 21 (3) |
| D10 | `env_status_on_disk` | pass | cases 13, 21 (12) |
| | `attention_status_failed` | pass | cases 12, 13 (3) |
| | `seventh_variable` | pass | cases 13, 21 (14) |
| | `failed_step_absent` | pass | cases 05, 21 (5) |
| | `no_failed_step_in_attention` | pass | cases 12, 13 (3) |
| | `failed_step_first_failed` (CV2) | 35 | case 13 (1) |
| | `failed_step_last` (CV2) | 35 | cases 12, 13 (2) |
| D11 | `event_every_failure` | F | cases 15, 19 row 03 (8) |
| | `event_first_success_recovers` | pass | cases 15, 22 row 6 (6) |
| | `cancelled_counts_failing` | 34a, 34c | cases 15, 26 (8) |
| | `cancelled_counts_ok` | 34a, 34c | - |
| | `health_attention_ok` | N, 32c | cases 15, 19 row 04 (5) |
| D12 | `limit_two` (HS1) | 34a | case 22 (23) |
| | `active_only` (HS1) | 34a | - |
| | `after_not_moved` (HS3) | 34a, 34b, F | cases 19 row 10, 26 (7) |
| | `stop_at_silent_run` (HS3) | 34a, 34b | - |
| | `bound_15` (HS4) | 34c, 36b | case 26, both forms (2) |
| | `bound_17` (HS4) | 34c, 36b | case 26 (1) |
| | `bound_reads_failing` (HS4) | 36b | case 26 (1) |
| | `error_reads_failing` (HS5) | 36a | case 25 (2) |
| | `look_back_before_hooks` (NF5) | 36a, 36b | case 22 rows 3, 4 (6) |
| | `history_for_empty_list` (NF3) | pass | case 22 rows 3, 4 (5) |
| D13 | `defaults_first` | pass | case 21 (3) |
| | `replace_ignored` | pass | case 22 rows 1, 3 (5) |
| | `replace_only_named` | pass | case 22 rows 2, 3 (4) |
| D14 | `defaults_swapped` | pass | case 21 (5) |
| | `no_defaults` | pass | case 21 (7) |
| | `default_as_hook` | pass | cases 21, 22 row 3 (6) |
| | `entry_no_source_root` (NL4) | pass | cases 07, 23 (2) |
| D15 | `cu1_off` (CU1) | 32a | pass |
| | `cu1_no_lost_write` (CU1) | 32a | - |
| | `cu1_in_attention` (CU2) | 32c | pass |
| | `cu1_always` (CU3) | 37a | case 03 (1) |
| | `cu1_whatever_the_result` (200 E1) | 32b, a hang | - |
| D16 | `gate_not_asked` | 37b | cases 08, 13 (3) |
| | `gate_asked_twice` | 37b hangs | cases 08, 13, 27 (3) |
| | `permit_dropped_early` | 37b | case 08 (1) |
| D17 | `secret_in_invocation` | pass | cases 05, 23 (3) |
| | `secret_in_log` | 36a, 36b | pass |
| | `secret_not_passed` | pass | cases 05, 23 (2) |
| | `empty_mask` | 36a | cases 05, 23 (2) |
| The rule "hooks run every time" | `hooks_silenced` (NF7) | F, 33, 36a, 36b, 37b, a hang | (28) |
| The log (CI1 to CI3) | `no_warn_line` | 36a | - |
| | `detail_in_warn` | 36a | - |
| | `no_info_line` | 36a | - |
| | `no_bound_warn` | 36b | - |
| | `no_history_error_warn` | 36a | - |
| | `no_wait_error_warn` | **pass** | - |
| A broken run (CL7) | `close_goes_on_when_broken` | W, 32a, E | case 09 rows 1, 2 (3) |
| | `finished_written_when_broken` | 32a, E | case 09 rows 1, 2 (3) |
| | `finished_write_retried` | pass | case 09 row 4 (1) |
| | `finished_error_swallowed` | pass | case 09 row 4 (1) |
| | `broken_closes_attention` | pass | case 14 (1) |
| | `broken_closes_finish` | **pass** | **pass** |
| A stuck run | `close_for_stuck` | **pass** | **pass** |

D1, D18 and D19 are not faults of behaviour: D1 and D19 are held by reading (point 9), D18 by reading case 42 and by the frozen targets of 200 and 201, which build against `Engine::new` unchanged.

The three survivors were not run against `engine_hooks_real`, `engine_core` and `engine_retries`; those cannot catch them, because no workflow of 200 and 201 has a hook, and the three real cases have no refused write, no stuck run and no failing wait.

## The unit tests

The 18 tests of `tests/closing.rs` are true to their names. They read what the engine shows from outside: the order of the writes, the requests and the launches, the states in the store, the queries of a scripted history, and the lines of the log. Three of them call `look_back` and `failed_step` of the crate directly, against the statements HS1 to HS5 and CV2, with values of their own. None restates the implementation. Every one of the 18 is failed by at least one seeded fault. None waits for real time.

Two remarks that are not findings. `case_37_the_result_of_an_entry_is_read_once_and_its_log_stop_is_recorded` also holds CU3 (an entry without a result after a wait that answered `Ok` is only lost), which its name does not say and its comment does. `case_36_a_look_back_that_ends_at_its_bound_is_logged` also holds the developer's reading that a look-back that finds the end of the list logs nothing.

## The developer's readings where the specification leaves room

| Reading | Judgement |
| --- | --- |
| A stuck run has no close | Follows CL1 ("neither needs attention nor is broken") and 200 Z4. No test: finding 2 |
| The default commands are read after the hooks | NL1, "read when the close runs". The `Spaces` of an engine do not change, so no other place would show a difference |
| `started_at` is read after the `waiting` write | CE4. Right |
| An error of the wait of an entry is logged at `warn` | Asked by 200 E1 and I1 through CE6, not an addition. No test: finding 3 |
| A look-back that reaches the end of the list logs nothing | CI2 names HS4 and HS5 only. Held by the second half of test 36b |
| CU1 whose `lost` write is refused answers with that first error | CL7 and 200 Z1: `break_run` keeps the first error and logs the later one at `warn`. Right by reading; no test |

## Reading cases 38 to 42

- **38 (CD1, CD4).** Holds. Outside the tests the crate touches the file system in `ensure_output_dir` and in the lookup of `pero_config::resolve_workdir`, both in `prepare` and both older than this task. The history is read through `HistoryStore::list_runs` only, in `notify::look_back`.
- **39 (CD2, CL6).** Holds. `close.rs` and `notify.rs` start no task and no thread, set no timer, await no sleep and name no `StopFn`. A close awaits the gate, the store, the lookup, the provider, the launcher, the wait of an attempt and the history, and nothing else. The one blocking call is the lookup.
- **40 (NL5, CD3, CD4).** Holds. The defaults are read through `Space::notify_failed()` and `Space::notify_recovered()` only (`close.rs:76` and `:77`). The crate names no `Config`. Of an answer of the history only the `Health` of its first run and its `next` are read, inside `look_back`.
- **41 (SC2, CI3).** Holds. See point 1.
- **42 (4.2; 200 section 8, rules 1 and 2).** Holds. See point 6.

Cases 45 and 47, read with three dots as design review 1, F1, asks: `git diff --exit-code main...HEAD` over the four frozen engine test folders, `tests/acceptance/src`, `tests/acceptance/Cargo.toml`, `crates/pero-engine/Cargo.toml` and `Cargo.lock` shows nothing. `git diff --exit-code a9bc4b4 HEAD -- tests/acceptance` shows nothing.

## What was run

On macOS, in the worktree, on the tree as it is:

| Command | Result |
| --- | --- |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67` | 1 passed |
| `scripts/check.sh` | `==> all checks passed`: 93 test programs, 4511 tests passed, none failed, none ignored. In it: the unit tests of `pero-engine` 77, `engine_hooks` 64, `engine_hooks_real` 3, `engine_core` 72, `engine_retries` 27, `engine_core_real` 8, `engine_retries_real` 2 |
| `engine_hooks_real`, `engine_core_real` and `engine_retries_real` once more, under `timeout 900` | 3, 8 and 2 passed; `pgrep -fl "pero wrapper"` found nothing afterwards |

On Linux, one container `pero-linux-cr1-202` (`docker run --rm --init`, `ubuntu:26.04`, kernel `7.0.12-linuxkit aarch64`, `rustc 1.101.0`), the worktree read-only, as an ordinary user, under `timeout`, with `--locked --offline`: the four frozen engine targets, which had not run on Linux on this tree. `engine_core` 72, `engine_retries` 27, `engine_core_real` 8, `engine_retries_real` 2 passed. No `pero` process was left.

In the scratch copy: the unit tests and `engine_hooks` without a fault (77 and 64 passed), then 92 runs of the unit tests and 77 runs of `engine_hooks`, each with one fault.

## Not verified

- The whole `scripts/check.sh` on Linux. There the developer ran the lint of the two crates, the unit tests and the two new targets, and this review the four frozen engine targets. The check on GitHub runs the whole when the task is published.
- The faults were not run against the targets with the real wrapper, nor against the frozen targets of 200 and 201.
- The reading that CU1 answers with the first error when its `lost` write is refused was judged by reading only; no fault was seeded for it.
- Nothing was measured for the lightness budget beyond the tests of `scripts/check.sh`. By reading, a run task holds the states of the entries of its close and nothing else that is new.

## What only a later task can show

- **203.** The branch of finding 4: a second attempt of an `on_failure` entry in the finish close of a resumed run, and the number of that attempt. That an entry with the state `waiting` and no attempt is started (design review 1, F4; section 8 of the specification still says "due when it has no state"). What is taken up after a daemon died in a close (section 6). `wrapper_is_alive` after CU1. That a look-back is not made for a run that was in needs attention.
- **204.** A cancel during a close. `run_entry` awaits the wait of an entry inside the run task, and the run task reads nothing else while a close runs (CL6); the `StartedAttempt` of an entry is a local of that function. 204 has to change that to reach the `StopFn` of an entry (HC1 to HC3).
- **211.** Whether a request for an entry takes a place of the global limit, and what a gate that lets an entry wait does to the next run of the workflow (CG1, CG2).
- **300.** `with_history` with the one `FileStore` of the daemon; the lines of the log through the real logger; a failed run of the built-in workflow of the system space.

## The rules of the loop

No slip of this session is known. Nothing was pushed, no `rm` was run, no tracked file but this one was changed, no `pero` binary was started by hand, and `~/.pero` did not exist at the start and does not exist at the end. The developer's notes name two slips of the development session (one edit through a script, one output through a pipe); neither touches the product.

What stays on disk, none of it tracked, for the person to delete:

- `target/cr1-202/tree/`: the scratch copy with the faults, and `target/cr1-202/`: the outputs of the runs and the script of the Linux run, 32 MB together. The build folder `target/cr1-202/build` was cleared with `cargo clean`.
- In the Docker volume `pero-linux-target-137`: the empty folder `/tgt/u202`; `cargo clean` inside the container cleared its build folder. The volume `pero-linux-cargo` was used as it was. No container is left.
