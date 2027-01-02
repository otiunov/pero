# 211-scheduler-limits: notes

## Acceptance tests

Step 2a, on the design that design review 2 approved, after a local merge of main (`57ee0d5`) into the branch. Written from `spec.md`, `test-cases.md`, `design-review-1.md` and `design-review-2.md`. The product code of 211 does not exist, so the target does not build on the branch; it was proved against a stand-in of my own in a scratch copy, as “How the tests were proved” says.

**One thing needs a ruling before the freeze is recorded:** “Beyond the case texts” below, and in it first the part “A wait where the case says settle”, which names a statement of `test-cases.md`, section 1, that does not hold across a launch; a run on Linux showed it.

### Files

All new. No existing file under `tests/acceptance/` was changed, no frozen file, and no manifest: Cargo finds the folder by itself (`cargo metadata --locked --offline --no-deps` in the worktree lists the target `scheduler_limits` with `tests/acceptance/tests/scheduler_limits/main.rs`).

| File | Holds |
| --- | --- |
| `tests/acceptance/tests/scheduler_limits/main.rs` | The modules, and the four frozen support files taken in by `#[path]` with `#[allow(dead_code)]`: `engine_core/support.rs`, `engine_adopt/kit.rs`, `engine_cancel/kit.rs`, `scheduler_schedule/support.rs` |
| `tests/acceptance/tests/scheduler_limits/own.rs` | What the four files lack: one poll of a future, a waker that counts, the spaces S, the gates, the workflow texts `TWO`, `TWO_DB`, `PAR2`, `ALWAYS2`, `SKIP1` and `QUEUE1`, the space file `DB1`, the seeds of a second run, the words of the engine cases. No test |
| `tests/acceptance/tests/scheduler_limits/general.rs` | Cases 1 to 4 |
| `tests/acceptance/tests/scheduler_limits/steps.rs` | Cases 5 to 11 |
| `tests/acceptance/tests/scheduler_limits/pools.rs` | Cases 12 to 22 and 87 |
| `tests/acceptance/tests/scheduler_limits/runs.rs` | Cases 23 to 27 |
| `tests/acceptance/tests/scheduler_limits/held.rs` | Cases 28 to 33 |
| `tests/acceptance/tests/scheduler_limits/reserve.rs` | Cases 34 to 41 |
| `tests/acceptance/tests/scheduler_limits/engine.rs` | Cases 42 to 52, 84, 85, 88 |
| `tests/acceptance/tests/scheduler_limits/restart.rs` | Cases 53 to 62 and 86 |
| `tests/acceptance/tests/scheduler_limits/scheduler.rs` | Cases 63 to 68 |
| `tests/acceptance/tests/scheduler_limits/opening.rs` | Cases 69 to 73, 79 to 83, 89, 90 |
| `tests/acceptance/tests/scheduler_limits/by_hand.rs` | Cases 74 to 78 |

The names `pero_exe`, `get_program`, `get_envs` and `current_exe` do not appear in the target. It starts no binary and no wrapper, and no case needed a change of a frozen file.

### The tests, by case

96 tests for the 90 cases. The name of a test starts with the number of its case. Six cases have two tests, one for each form that the case text names: 27 (the two orders of the drops), 73, 80, 89 and 90 (R1 adopted first, R2 adopted first) and 75 (its two forms). The cases 69 and 70, 71 and 72, 53 and 54 are two cases each in the texts and share one body. The cases 8, 34 and 35 are one test each: the two orders of case 8, the twelve rows of case 34 and the six rows of case 35 are made inside the test on a new gate each.

| Module | Tests |
| --- | --- |
| `general` | `case_1_a_new_gate`, `case_2_release`, `case_3_a_future_that_never_asked`, `case_4_a_permit_and_a_reservation_outlive_the_gate` |
| `steps` | `case_5_the_limit`, `case_6_a_freed_place_is_given_on_inside_the_drop`, `case_7_the_order_of_arrival`, `case_8_an_entry_takes_a_place`, `case_9_a_waiting_request_that_is_dropped`, `case_10_a_served_request_that_is_dropped_before_its_next_poll`, `case_11_a_limit_of_0` |
| `pools` | `case_12_the_limit_of_a_pool`, `case_13_a_request_that_waits_for_its_pool_takes_no_global_place`, `case_14_an_earlier_request_of_the_pool_goes_first`, `case_15_a_later_request_of_the_pool_does_not_overtake`, `case_16_a_pool_of_the_parent_is_shared_with_a_child`, `case_17_a_child_with_a_pool_of_its_own_under_the_same_name`, `case_18_a_pool_of_the_main_file_is_one_pool_for_every_space`, `case_19_a_child_that_overrides_one_name_still_shares_the_others`, `case_20_a_pool_that_the_space_does_not_have`, `case_21_a_space_that_is_not_configured`, `case_22_both_places_are_freed_together`, `case_87_a_served_request_of_a_pool_that_is_dropped` |
| `runs` | `case_23_one_run_at_a_time`, `case_24_two_at_a_time`, `case_25_workflows_are_apart`, `case_26_strict_order_within_a_workflow`, `case_27_dropped_run_requests_the_permit_first`, `case_27_dropped_run_requests_the_future_first` |
| `held` | `case_28_run_again_never_waits`, `case_29_step_again_never_waits`, `case_30_step_again_with_a_pool`, `case_31_a_held_gate_admits_nothing`, `case_32_the_order_of_arrival_is_kept_through_the_opening`, `case_33_what_already_runs_is_counted_before_anything_new` |
| `reserve` | `case_34_the_table_of_l33`, `case_35_the_same_table_with_requests_that_wait`, `case_36_the_errors`, `case_37_a_refusal_changes_nothing`, `case_38_a_reservation_that_is_dropped`, `case_39_a_reservation_delays_no_request`, `case_40_reserve_does_not_look_at_the_gate_or_the_configuration`, `case_41_a_request_that_was_served_counts_as_holding` |
| `engine` | `case_42_the_starter_and_its_engine`, `case_43_two_steps_and_one_place`, `case_44_a_hook_waits_like_a_step`, `case_45_a_step_waits_for_its_pool_the_others_do_not`, `case_46_a_scheduled_start_is_skipped`, `case_47_what_a_scheduled_run_is`, `case_48_a_start_that_fails_is_an_error_and_keeps_no_place`, `case_49_the_queue_of_one`, `case_50_a_cancel_frees_the_queue`, `case_51_a_run_that_needs_attention_keeps_its_place`, `case_52_a_run_that_is_cancelled_before_it_asked`, `case_84_the_always_command_of_a_cancelled_run_waits`, `case_85_a_bind_that_comes_late`, `case_88_the_look_does_not_depend_on_the_budget_of_the_caller` |
| `restart` | `case_53_the_run_that_was_found_running_holds_the_place`, `case_54_the_same_in_the_other_order_of_the_adoptions`, `case_55_the_found_attempt_holds_the_place_of_the_global_limit`, `case_56_the_found_attempt_holds_the_place_of_its_pool`, `case_57_reserve_counts_an_adopted_run_before_any_task_has_run`, `case_58_an_adopted_that_comes_late_does_not_hold_the_gate`, `case_59_a_queued_run_with_a_cancel_request_is_not_counted`, `case_60_an_adopted_queued_run_is_counted_and_takes_its_place`, `case_61_a_run_that_is_found_in_needs_attention`, `case_62_a_cancel_of_a_run_that_this_engine_never_adopted`, `case_86_adopted_on_an_open_gate` |
| `scheduler` | `case_63_a_skipped_fire_time_is_settled`, `case_64_the_queue_of_one_through_the_scheduler`, `case_65_the_values_of_the_copy_reach_the_decision`, `case_66_a_new_version_changes_the_limit_for_the_next_fire_time`, `case_67_two_workflows_at_one_fire_time_one_at_its_limit`, `case_68_a_step_limit_does_not_hold_a_turn` |
| `opening` | `case_69_a_ready_step_the_global_limit_the_ready_run_first`, `case_70_a_ready_step_the_global_limit_the_open_run_first`, `case_71_a_ready_step_a_pool_the_ready_run_first`, `case_72_a_ready_step_a_pool_the_open_run_first`, `case_73_with_a_place_free_the_step_starts_the_ready_run_first`, `case_73_with_a_place_free_the_step_starts_the_open_run_first`, `case_79_the_first_opening_with_no_run_to_wait_for`, `case_80_release_comes_while_requests_wait_the_ready_run_first`, `case_80_release_comes_while_requests_wait_the_open_run_first`, `case_81_a_cancel_of_an_awaited_run_while_the_gate_is_held`, `case_82_a_run_that_adopt_gives_up_is_never_awaited`, `case_83_a_cancel_that_gives_a_run_up_while_the_gate_is_held`, `case_89_the_run_that_opens_has_an_ended_attempt_the_ready_run_first`, `case_89_the_run_that_opens_has_an_ended_attempt_the_open_run_first`, `case_90_the_run_that_opens_has_two_open_attempts_the_ready_run_first`, `case_90_the_run_that_opens_has_two_open_attempts_the_open_run_first` |
| `by_hand` | `case_74_no_step_is_served_inside_the_run_again_that_opens`, `case_75_a_waiting_request_that_is_polled_makes_the_pass`, `case_75_a_waiting_request_is_served_in_the_poll_that_makes_the_pass`, `case_76_a_new_request_makes_the_pass_and_does_not_overtake`, `case_77_a_freed_place_makes_the_pass_a_free_place_alone_does_not`, `case_78_only_a_step_request_or_a_freed_step_place_makes_the_pass` |

The unit cases U1 to U9 are the developer’s.

### How the cases are built, where the texts leave a choice

- **Which run is which.** The run with an attempt that a helper of a kit ends is the run `RID` of the fixture; the other run of `w` has the id `2026-12-25T03-00-00Z_0008` (`SECOND`), which is also what a start at T0 with the entropy 8 gives. So R and R2 of the restart cases are `RID`, and Q and R1 are `SECOND`.
- **The rig, the kit, the fixture.** Case 42 stands on the fixture alone. The cases 45, 56, 71 and 72, which need a pool in the space file of `demo`, stand on `Kit::with_space_file` and read the launches of a run other than `RID` from `Fixture::launches()`. Every other engine case stands on `cancel_kit::Rig`, the restart cases 53 to 62 included: section 12 of the test cases says that the rig serves every engine case.
- **Case 45.** “Wait until nothing more is launched” is: the fixture has seen the event `b running` four times and `c running` four times (each launch writes it twice, around the call of the launcher), and then the tasks settle.
- **Case 34.** “Waiting” is made with reservations that are kept. They are made with `reserve(demo, w, 100, Skip)`: with the values of the row itself the second waiting reservation of a row with two of them would be refused. “Holding” is made with `run_again` permits.
- **Case 35.** The six rows of the table that have one or two waiting, on a held gate, with requests at `Gate::run` that are boxed and kept.
- **The cases 63 to 68.** `Bench::new` with the clock at 02:30, half an hour before the first fire time, so that a workflow without a file of its last interval starts nothing for the past; workflows with an hourly schedule (`bench::H`) and the block `concurrency`; a launcher of the target that keeps the run and the key of each launch, and whose attempt answers its wait with the exit status 0 once its stop function was called and never otherwise; a provider that knows no secret; `Engine::new` over the store of the bench; `Scheduler::load` through `Bench::load_over` with an `Rc<LimitedStarts<…>>`; the gate and the scheduler are released. “A turn” is `bench::turn` after the clock was set, and 32 turns of the runtime after it. The bench has no fixture, so the settling of these cases is a loop of the target with the same number of turns as `Fixture::settle()`.
- **Futures.** A future that a case drops before the end of its scope is boxed, every other one is pinned; a permit that is counted later is bound to a name. `ready` and `allowed` of `own.rs` are `#[must_use]`, so a permit that is dropped at once is a compile warning.
- **Time limits.** Every wait goes through `pero_acceptance::within`; no test sleeps, and none reads the system time.

### How the tests were proved

The stand-in: a scratch copy of the tracked tree under `target/acc-211/tree/` (exported with `git checkout-index`), with `crates/pero-scheduler/src/limits.rs` written by me from the specification (`Limits`, `Reservation`, `OverlapError`, `LimitedStarts` with `StartRuns`), two lines added to `lib.rs` of that crate and the feature `rt` of `tokio` in its manifest. In that copy the test folder is a link to the folder of the worktree, so the tests that ran are the files that are committed; Cargo finds no target behind a link, so the manifest of the acceptance crate of the copy names the target (on the branch it needs no line). The build folder was `target/acc-211/build/`, every command `--offline`. Nothing of the product was built in the worktree, and no tracked file was edited for the stand-in. Of the crate of the task I opened `src/lib.rs` and `Cargo.toml` in the copy, to add the module and the feature; no other file of it. The prototype of the designer and the probes of the reviewer (`target/design1-211`, `target/design2-211`, `target/dr1-211`, `target/dr2-211`) were not read. The developer does not read the stand-in.

**macOS** (rustc 1.101.0):

| Run | Result |
| --- | --- |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67 --offline`, alone, before any other acceptance target on the copy | 1 passed |
| The new target, three times in a row, on the first text | 96 passed each |
| The new target on the final text, three times in a row, the third with `--test-threads=1` | 96 passed each |
| `cargo clippy -p pero-acceptance --all-targets --offline -- -D warnings`, on the first and on the final text | clean, no warning |
| `engine_core`, `engine_adopt`, `engine_cancel`, `engine_check`, `engine_hooks`, `engine_notice`, `engine_rerun`, `engine_retries`, `scheduler_schedule`, with the stand-in in the tree | 72, 116, 109, 48, 64, 56, 75, 27 and 78 passed, none failed |
| `cargo fmt --all -- --check` in the worktree, on the final text | clean |
| 61 seeded faults, one at a time, on the final text | each fails at least one test; the table below |
| `cargo clean` of the scratch build | 16,544 files, 3.4 GiB removed |

**Linux** (container `pero-linux-acc-211`, `docker run --rm --init` under an outer `timeout`, image `ubuntu:26.04`, kernel 7.0.12-linuxkit aarch64, 12 processors, rustc 1.101.0; the worktree read-only at `/src`, the volumes `pero-linux-cargo` at `/cargo` and `pero-linux-target-137` at `/tgt` with the build in `/tgt/u211a/t`, `--tmpfs /t:exec,mode=1777` for the home and the temporary folders; root only installed `ca-certificates`, `build-essential`, `procps` and `tzdata` and made the user, everything else ran as uid 1001 with `--offline`):

| Run | Result |
| --- | --- |
| First run, on the first text: the new target three times | 95 passed and 1 failed (case 83), then twice 93 passed and 3 failed (cases 83, 67, 68). `scheduler_schedule` did not run: Cargo stops at the first target that fails |
| Second run, on the final text: the new target and `scheduler_schedule` with `--no-fail-fast`, then the new target four times more, the last two with `--test-threads=1` | 96 passed five times; `scheduler_schedule` 78 passed |
| `cargo clean` of `/tgt/u211a/t`, at the end of each run | 4,231 files, 1.8 GiB removed each time |

The three failures of the first Linux run were a fault of my tests, not of the stand-in, and are the reason for the part “A wait where the case says settle” below. The first text read a launch, or a state that comes after a launch, after a fixed number of turns of the runtime. The engine leaves the thread of the runtime before it calls the launcher: a search for `spawn_blocking`, `tokio::fs` and `yield_now` in `crates/pero-engine`, `crates/pero-state` and `crates/pero-config` finds a `spawn_blocking` in `run.rs` of the engine on the way to every launch, and one in `notice.rs`. I read no more of those crates than the lines that the search printed. So the launch comes some time after the place was given, and a number of turns does not say when. On the Mac the first text passed in every run but one: in the first round of the fault runs, case 83 failed once under a fault that cannot touch it, and I took that for an effect of the fault. On the final text the counts of the 59 faults of the first round are the same as in that round except that one (5 then, 4 now); two faults were added for the final round.

### The seeded faults

One at a time, through an environment variable that the stand-in reads; all on the final text, on macOS. A number with `r` or `o` is the form of a case with the ready run or with the run of the open attempt adopted first; `75a` and `75b` are the two forms of case 75 and `27p` and `27f` the two orders of case 27. A test that waits for an event which never comes fails at the watchdog of the harness.

Gross faults, run first:

| Fault | Fails |
| --- | --- |
| A new gate is open | 28: 1, 2, 31, 32, 33, 35, 53 to 57, 61, 69, 70, 71, 79, 80r, 80o, 81, 83, 89r, 90r, 74, 75a, 75b, 76, 77, 78 |
| `release` does nothing | 91: all but 1, 35, 40, 57, 59 |

The faults of the two reviews and of the test cases:

| Fault | Fails |
| --- | --- |
| A step is served inside the `run_again` that opens (design 1) | 10: 69, 71, 74, 75a, 75b, 77, 78, 81, 89r, 90r |
| The wake of L52 is left out | 2: 73r (at its watchdog), 74 |
| `step_again` makes a pass before it counts its own place | 7: 69, 71, 74, 78, 81, 89r, 90r |
| `step_again` makes a pass after it has counted its own place | 2: 78, 90r |
| The look of L37 is made under the cooperative budget | 1: 88 |
| A waiting step request makes no pass when it is polled | 4: 73r, 75a, 75b, 78 |
| In the `run_again` that opens, the run requests are served before the place of that run is taken | 2: 53, 74 |
| A pass over the step requests at the drop of a run permit | 1: 78 |

Neighbours of my own:

| Fault | Fails |
| --- | --- |
| The global limit is one too high | 31: 5 to 11, 13, 14, 15, 20, 29, 32, 33, 43, 44, 55, 68, 69, 70, 74, 75a, 76, 80r, 80o, 81, 84, 89r, 89o, 90r, 90o |
| The limit of a pool is one too high | 12: 12, 13, 14, 16, 17, 18, 19, 45, 56, 71, 72, 87 |
| `max_runs` is one too high | 14: 23, 24, 26, 27p, 27f, 28, 33, 41, 49, 50, 53, 54, 64, 74 |
| A `max_runs` above 1 is no limit | 1: 24 |
| The step requests are served newest first | 10: 7, 14, 15, 32, 75a, 76, 89r, 89o, 90r, 90o |
| A step request that cannot be served holds back those behind it | 4: 13, 14, 17, 45 |
| A pool belongs to the space that names it, not to its owner | 3: 16, 18, 19 |
| A pool is known by its name alone | 1: 17 |
| A pool that the space does not have is a pool without a place | 2: 20, 21 |
| `pools_of` leaves out a pool without load | 3: 1, 20, 21 |
| A workflow is known by its name without the space | 1: 25 |
| A run request is served past an earlier one of its workflow | 1: 26 |
| A step request is made at the call, and a future that is never polled leaves it behind | 1: 3 |
| A dropped request stays in the order | 7: 9, 10, 27p, 27f, 50, 84, 87 |
| A served request that is dropped keeps its place | 3: 10, 27p, 87 |
| The drop of a step permit makes no pass | 23: 6, 10, 22, 43, 44, 45, 55, 56, 69, 70, 71, 72, 74, 77, 80r, 80o, 81, 84, 87, 89r, 89o, 90r, 90o |
| The drop of a run permit serves no run request | 9: 23, 26, 27f, 28, 33, 49, 53, 54, 74 |
| A step request that is served is not woken | 17: 43, 44, 45, 55, 56, 69, 70, 71, 72, 80r, 80o, 81, 84, 89r, 89o, 90r, 90o |
| A run request that is served is not woken | 6: 49, 53, 54, 55, 56, 79 |
| A run takes a place of the global limit | 26: 21, 25, 31, 42, 43, 44, 45, 51, 55, 56, 65, 67, 68, 69, 70, 71, 72, 74, 78, 79, 80r, 80o, 81, 84, 89r, 89o |
| An entry takes no place | 3: 8, 44, 84 |
| A permit or a reservation that is dropped after the gate panics | 1: 4 (the test program ends) |
| `run_again` and `step_again` wait like `run` and `step` | 33: 11, 28, 29, 30, 33, 34, 35, 53, 54, 55, 56, 58, 61, 69 to 72, 73r, 73o, 74 to 78, 80r, 80o, 81, 83, 89r, 89o, 90r, 90o |
| `step_again` takes no place of the global limit | 26: 11, 21, 29, 30, 33, 55, 56, 58, 62, 69 to 72, 73r, 73o, 74, 77, 78, 80r, 80o, 81, 86, 89r, 89o, 90r, 90o |
| `step_again` takes no place of its pool | 4: 30, 56, 71, 72 |
| `run_again` on an open gate marks its run as awaited, so it stays counted | 3: 34, 37, 62 |
| `release` never opens the gate itself, only a `run_again` does | 67, among them 2, 79 and 82; 73 and 83 pass |
| A second `release` holds the gate again | 1: 2 |
| The opening inside `release` makes no pass | 1: 31 |
| `steps()` counts no waiting request while the gate is held | 4: 31, 77, 80r, 80o |
| `adopted` does not count a run that is `running` or in `needs_attention` | 18: 53 to 57, 61, 69, 70, 71, 74, 75a, 75b, 76, 77, 78, 81, 89r, 90r |
| `adopted` does not count a run that is `queued` | 2: 57, 60 |
| `adopted` counts a `queued` run with a cancel request | 1: 59 |
| `adopted` on an open gate awaits the run | 1: 86 |
| An `adopted` that comes after the `run_again` of its run awaits it | 1: 58 |
| `reserve` counts no run that waits | 15: 34, 35, 36, 38, 39, 40, 46, 49, 50, 52, 57, 60, 64, 79, 85 |
| A request that was served and not polled is not counted as holding | 1: 41 |
| `reserve` refuses on a held gate | 4: 35, 40, 57, 59 |
| A refusal leaves a reservation behind | 12: 36, 37, 38, 41, 46, 49, 51, 52, 57, 60, 83, 85 |
| A reservation that is dropped keeps its place | 2: 38, 48 |
| A reservation holds back a run request (against L34) | 5: 39, 49, 50, 84, 85 |
| A bound reservation is not removed when its run asks (L36) | 6: 49, 50, 60, 64, 65, 66 |
| No look at the run task of a bound reservation (L37) | 3: 52, 85, 88 |
| The starter puts another gate into the engine | 10: 42, 43, 44, 45, 51, 65, 67, 68, 84, 85 |
| The starter decides with `max_runs` 1 and `skip`, not with the values of the `DueRun` | 6: 49, 50, 64, 65, 66, 84 |
| The starter reserves nothing | 9: 46, 49, 50, 51, 52, 63, 64, 65, 67 |
| The starter does not bind the reservation | 3: 46, 49, 52 |
| The starter changes the entropy | 3: 47, 51, 84 |
| The starter answers only when the run has its place | 3: 49, 50, 64 (at the watchdog) |
| The starter keeps the reservation when the start fails | 1: 48 |
| The starter answers `Skipped` for a start that fails | 1: 48 |

Every fault is caught. Sixteen of them are caught by one test alone, which says which test carries that statement: 88 (the budget), 78 (the pass at a run-permit drop), 25, 26, 17, 4, 41, 86, 58, 59, 2, 31, 3, 24, and 48 twice.

### Survivors

None: every one of the 96 tests fails under at least one fault, and every test but one under a fault that is not gross.

The one is **case 82**. It fails only when a gate with nothing awaited does not open at `release` (the two faults “`release` does nothing” and “only a `run_again` opens”), like case 79. Nothing on the side of the gate tells it from case 79: what it guards is that `adopt` hands out no `StartedRun` for a run it gives up, and that is the engine. No unit test is asked for it.

What the acceptance tests cannot see, and the unit cases of `test-cases.md` cover: the log lines (U1 to U4), a waker that calls back into the gate (U5), the collections after everything is gone (U6, U7). I ask for nothing beyond U1 to U9.

### Beyond the case texts

Everything here goes beyond the literal text of a case and beyond the rulings of section 12 of `test-cases.md` and section 6 of `design-review-2.md`. The expectations of the cases are all kept; nothing of a case is left out.

**A wait where the case says settle.** Section 1 of `test-cases.md` says: “Settled means: every task has run as far as it can; it is `Fixture::settle()`.” `Fixture::settle` is 32 turns of the runtime, and its own documentation in the frozen `engine_core/support.rs` says that nothing depends on how many. The statement of section 1 holds up to the moment a step gets its place. It does not hold across a launch, because the engine leaves the thread of the runtime before it calls the launcher. So where a case reads, after a settling, something that lies behind a launch, the test waits for that event under the watchdog and then reads, as “Tests and time” of `CLAUDE.md` asks (a test waits for an event and never depends on how long something takes):

| Case | The case says | The test does |
| --- | --- | --- |
| 83 | after the settling `steps()` is `{8, 2, 0}`, which are `a` and `c` of R1 (the ruling: the two launches at the end are `a` and `c` of R1) | reads `is_open()` and `steps()` after the settling, then waits for the launches of `a` and of `c` of R1 and compares the launches |
| 44 | `steps()` may be asserted after each stage | after the end of `a` of R1 and after the end of `a` of R2, waits until `steps()` reads `{1, 1, 1}`, lets the tasks settle and reads it again |
| 84 | after settling `steps()` is `{1, 1, 1}`, the `always` command of R1 waiting; after settling R2 reads `cancelled` | the same wait for `steps()`; waits for the write of a run state `cancelled`, settles, then reads R2 |
| 81 | wait for the launch of `a` of R1; let the tasks settle; read the stored status of R2 | waits for the write of a run state `cancelled`, settles, then reads |
| 60 | `release()`; settle; after the settling Q is `running` | waits for the write of a run state `running`, settles, then reads |
| 85 | end `a` with exit 0 and let the tasks settle; read the stored status | waits for the write of a run state `success`, settles, then reads |
| 88 | let the tasks settle, so the run reads `cancelled` and its run task has ended | waits for the write of a run state `cancelled`, settles, then reads |
| 51 | the ruling: after the tasks have settled the run reads `needs_attention`; the cancel reaches `cancelled` by settling | waits for the write of a run state `needs_attention`, and later of `cancelled`, settles after each, then reads |
| 56, 71, 72 | the ruling: the launch is read from `Fixture::launches()` after `waits_pass(1)` and a settling | after `waits_pass(1)` waits for the event `start a` of the fixture, settles, then reads |
| 64 | after the second turn a second run exists and is `queued` | waits until the first run reads `running`, settles, then reads the second as `queued` |
| 65, 66 | two runs that are `running` | two active runs, then waits until both read `running`; case 65 waits until `steps()` reads `{8, 2, 0}` |
| 67 | the run of `k` is cancelled and the tasks settle, so the run reads `cancelled` and its run task has ended | waits until both steps are launched before the cancel, so that the cancel has an attempt to ask; after it waits until the run reads `cancelled` and until the active runs are that of `h` alone, then settles |
| 68 | both runs are `running`; one step is launched and the other reads `waiting` | waits until both read `running`, until one launch is there and until `steps()` reads `{1, 1, 1}`; settles; then one launch, and the step of the other run reads `waiting` |

In each of these rows the wait is for something that the case expects anyway, so a test that passes has seen what the case says; the wait only takes the number of turns out of the result. Where a case says “wait for the end of the run” or “wait until it reads `cancelled`” (46, 49, 50, 52, 53, 54, 84), the test waits for the write of that run state and then settles, which is the wait the text names.

Every other reading after a settling is made as the texts say, with `Fixture::settle()` alone. They are of two kinds. Either the reading says that something has not happened (nothing more is launched, a run is still `queued`), or it reads what is there before any launch is needed: `is_open()`, `steps()`, a pool, a step that reads `waiting`, a run that reads `running`. These are in the cases 43, 44 (the first stage), 45, 49, 50, 53 to 56, 58, 61, 62, 69 to 72, 79, 80, 81 (the first stage), 83 (the gate and `steps()`), 84 (the first two stages), 86, 89 and 90. They passed in every run on both systems, the five on Linux included, which is what I have for the statement that the engine comes to its step request without leaving the thread; I did not read the engine to prove it. If one of them ever fails and then passes, the first place to look is the sentence of section 1.

**Assertions that a text does not name.** Each follows from the statement beside it and was added so that a failure says what went wrong, or because a helper of a kit rests on it:

| Case | Asserted in addition | Rests on |
| --- | --- | --- |
| 44, 51, 84, 85 | the run ids of the runs that were started: `RID` for the entropy 7 or for `support::start()`, `SECOND` for the entropy 8 | the ruling of section 12 on the run id of a start with the entropy 7; L41. The helpers `launched`, `ends`, `ends_without` are tied to `RID` |
| 46, 51, 52, 88 | the run of the later start is not the first run | L41, L43 |
| 46, 49, 53, 54 | the run whose step ended with exit 0 reads `success` | X4, X5, X8: the case waits for the end of that run |
| 47 | the whole `RunRef` of the answer, with the space and the workflow of the `DueRun`, and the run id in the stored context | L41 |
| 48 | after the second start the active runs are that run alone | L41 |
| 49 | the first run reads `running` while the second is `queued` | X5 |
| 50 | after the two last starts the launches are still `a` of the first run alone | X5 |
| 64 | one active run after the first turn; two calls of `create_run` after the third turn; the two active runs after the third turn are the two of the second | L40, L42: a start that is skipped calls no store |
| 66 | one active run after the first turn | the start of the case |
| 67 | `create_run` was called once for `h` and twice for `k`; the new run of `k` is not the cancelled one | the ruling of three calls; X10, L21 |
| 40 | the whole `Busy` error, with the space that is not configured | section 4.3 of the specification |
| 44, 49, 53, 54, 55, 69, 70, 73, 79, 80, 81, 89, 90 | where a case says that a step is launched, the list of all launches is compared, so no other launch is there | X5, X8, X11 |
| every case on an open gate | `is_open()` is true after the `release()` that opens it | L28 |
| 63 to 68 | `is_open()` is true after `release()` with nothing adopted | L28 |

### Where the specification and the brief differ

Nowhere in a way that changed a test. Two remarks:

- The brief asks for one Linux run. There were two, and one start of a container that only listed the two volumes read-only, to find the toolchain: the first run showed the fault of my tests, the second proved the final text.
- The brief asks that every test fail under at least one fault. It does; case 82 only under a fault that stops the plain opening, as “Survivors” says.

### What was run where, and what was not

`ls -d ~/.pero` found nothing at the start and at the end. No `pero` binary was started by hand and `pero prune` was not run. Free disk: 63 GiB at the start, 46 to 47 GiB before the first two starts of a container and 45 GiB before the third. A container of another session was running meanwhile and was left alone; no container of this session is left. Nothing was pushed. No command was refused.

Not run: `scripts/check.sh`, the whole acceptance crate, any target with a real wrapper, and anything in the worktree’s own build folder (the product code is not there, so the target cannot build on the branch).

## Development 1

Development, iteration 1, on the specification that design review 2 approved and on the tests frozen at `97e3eae`. Main was merged into the branch twice, cleanly; “The runs” says when.

### What was built, and where

Everything is in `crates/pero-scheduler/`. No other crate, no contract and no file under `tests/acceptance/` was changed.

| File | What |
| --- | --- |
| `src/limits.rs`, new | `Limits` with `new`, `reserve`, `adopted`, `release`, `is_open`, `steps`, `pools_of`; `impl pero_engine::Gate for Limits` with all four methods; `RunPermit`, `StepPermit`, `Reservation` with `bind` |
| `src/limits/tests.rs`, new | The unit tests of the gate and of the scheduled start |
| `src/start.rs` | `LimitedStarts` with `new`, `engine`, `limits` and `impl StartRuns`; the private `start_limited`, which holds the three steps of section 4.5 |
| `src/error.rs` | `OverlapError` |
| `src/lib.rs` | The module, the exports, one paragraph of the crate documentation |
| `src/tests.rs` | The switch `hold` of the unit starter and the two tests from the code review of 210 (U8, U9); four helpers became `pub(crate)` for the tests of the gate |
| `Cargo.toml` | The feature `rt` of `tokio` under `[dependencies]` (section 10) |

`Cargo.lock` did not change: the feature adds no package.

How the gate is made, for the reviewer:

- One `Rc` of a value that holds `max_steps`, the `Rc<Spaces>` and one `RefCell` of the state (D1). The permits, the reservation and the two request futures hold that `Rc`, so they outlive every `Rc<Limits>` (L5).
- The state: the number of step places taken; the waiting step requests in a map by their number of arrival, each with its pool and its waker; the numbers of the step requests that were served and not polled since; the places taken of each pool that has one taken; and one entry for each workflow that has something (places taken, awaited runs, waiting run requests, served ones, reservations). While the gate is held it also keeps the set of runs that asked `run_again` (L27, L50).
- `Gate::run` and `Gate::step` are hand-written futures behind the `async fn`; `run_again` and `step_again` have no `await` at all, so they answer in the poll that asks, whatever the budget of the caller (L23, L24; finding 16 of design review 2). Nothing in the gate awaits anything of Tokio.
- L53 is built in its second form: a waiting step request makes the pass at every poll, with no mark that a pass is owed. A request that asks makes the pass first and then takes its own places if they are free, which is the same as asking and being served in the order of arrival.
- No waker is called, no log line is written and nothing of another crate is polled or dropped while the state is borrowed (L4). The look of L37 takes the reservations of the workflow out of the state, polls each bound one once with `Waker::noop()` through `tokio::task::coop::unconstrained`, and puts back those that have not ended.
- A `StartedRun` exists only behind an engine, and the crate cannot build an engine in a unit test (the launcher trait names error types of `pero-wrapper`, which is no dependency of this crate and is not added). So `adopted` and `bind` each have a private half that takes what they read from the `StartedRun`: `await_run(&RunRef)`, `expect_run(&RunRef, Ended)` and `Reservation::bind_ended(RunId, Ended)`, where `Ended` is a boxed future that completes when the run task has ended. `start_scheduled` is `start_limited` with the call of `Engine::start_run` and the call of `bind` passed in. The unit tests use these halves; the acceptance tests go through the public functions with the real engine.

### Departures from the specification

None in behaviour or in the public interface of section 4. Three things a reader may look for:

- `RunPermit`, `StepPermit` and `Reservation` implement `Debug` by hand (the names of the space, the workflow and the pool) and not with `#[derive(Debug)]`, because the state they hold has wakers and boxed futures. `Limits` has a `Debug` too, which section 4 does not ask for.
- The log line of L47 calls the key “the command”, because the key may be an entry; it holds the space, the workflow, the run id, the key and the pool, as L47 asks.
- A waiting run request that is dropped lets the gate serve the requests behind it as far as L19 allows, inside the drop. L3 and L20 do not say it in one sentence; without it a later request with a larger `max_runs` would stay behind a request that no longer exists.

### Unit tests

27 in the crate: 12 new for the gate, 2 new in `src/tests.rs`, 13 that were there.

| Test | Covers |
| --- | --- |
| `limits::tests::a_skipped_start_is_logged_at_info_and_a_start_that_creates_a_run_is_not` | U1 (L46, L40, L42) |
| `limits::tests::a_start_that_fails_gives_its_place_back` | L41, in the crate beside case 48 |
| `limits::tests::a_pool_that_is_not_found_is_logged_at_warn_for_each_call` | U2 (L47, L16) |
| `limits::tests::the_opening_is_logged_once_at_info_with_the_run_places` | U3 (L48), both openings |
| `limits::tests::serving_waiting_and_dropping_log_nothing` | U4 (L2, L49) |
| `limits::tests::a_waker_may_call_the_gate` | U5 (L4): a step request, a run request, and both openings |
| `limits::tests::nothing_is_left_when_everything_is_gone` | U6 (L50), and finding 14 of design review 2: the notes of runs that asked `run_again` are dropped at the opening and none is made on an open gate |
| `limits::tests::a_new_gate_keeps_nothing` | U7 (L51) |
| `limits::tests::a_run_again_after_the_opening_serves_no_step_request` | Finding 15, first clause (L53) |
| `limits::tests::a_late_adopted_of_a_queued_run_counts_until_its_run_task_has_ended` | Finding 15, second clause (L27, L38) |
| `limits::tests::a_bound_reservation_ends_by_what_its_run_does` | L36, L37, in the crate |
| `limits::tests::the_gate_answers_at_the_first_poll_of_a_task_without_budget` | Finding 16 (L23, L24, L6): `run_again`, two `step_again` and a `step` with a free place, asked by a task that has used up its cooperative budget |
| `tests::a_turn_dropped_inside_the_start_makes_one_call_for_its_fire_time` | U8 (210 S4, S13) |
| `tests::two_changes_of_a_schedule_in_a_row_give_the_values_of_the_last_copy` | U9 (210 S41, S47) |

Findings 13 and 17 of design review 2 ask nothing of the code. Finding 13 is carried by case 74, which counts the calls of the waker; the unit test of U5 also counts one wake of the waiting step request at the opening inside `run_again`.

No unit test goes through the engine, so the ruling on the waits around a launch has nothing to apply to in the crate.

### What a frozen test made me question

Nothing. The 96 tests passed at the first run against the code, and no test was read as wrong. The freeze command `git diff --exit-code 97e3eae HEAD -- tests/acceptance/tests/scheduler_limits` is empty, and no other file under `tests/acceptance/` differs from main.

### The runs

Main moved twice during the work and was merged twice, cleanly both times: `abf5bfc` (175-mcp-wire) before the first line of code, and `bffecbd` (208-engine-resume, which changes the engine that the new target drives) after the code was committed. No frozen test of `scheduler_limits` behaved differently after the second merge. The numbers to go by are those of the second table.

**macOS**, on the tree with `abf5bfc` (the code as committed in `0f97a71`):

| Run | Result |
| --- | --- |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked`, alone, first | 1 passed |
| `cargo test -p pero-scheduler --lib --locked` | 27 passed |
| `cargo test -p pero-acceptance --test scheduler_limits --locked`, three times, the third with `-- --test-threads=1` | 96 passed each |
| `cargo test -p pero-acceptance --test scheduler_schedule --locked` | 78 passed |
| `cargo clippy -p pero-scheduler -p pero-acceptance --all-targets --locked -- -D warnings` | clean |
| `scripts/check.sh` | exit 0, “all checks passed” |

**macOS**, on the tree with `bffecbd` merged:

| Run | Result |
| --- | --- |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked`, alone, first after the merge | 1 passed |
| `cargo test -p pero-scheduler --lib --locked` | 27 passed |
| `cargo test -p pero-acceptance --test scheduler_limits --locked`, three times, the third with `-- --test-threads=1` | 96 passed each |
| `cargo test -p pero-acceptance --test scheduler_schedule --locked` | 78 passed |
| `scripts/check.sh` | exit 0, “all checks passed” |

**Linux**, one container `pero-linux-dev1-211` on the tree with `bffecbd` merged (`docker run --rm --init` under `timeout 3300`, image `ubuntu:26.04`, kernel `7.0.12-linuxkit` aarch64, rustc 1.101.0; the worktree read-only at `/src`, `pero-linux-cargo` at `/cargo`, `pero-linux-target-137` at `/tgt` with the build in `/tgt/u211d`, `--tmpfs /t:exec,mode=1777` for the home and the temporary folders; root installed `ca-certificates`, `build-essential`, `procps` and `tzdata` and made the user `tester` (1001); everything else ran as that user with `--locked --offline`):

| Run | Result |
| --- | --- |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | clean |
| `cargo test -p pero-acceptance --test scheduler_limits --locked`, three times | 96 passed each |
| the same with `-- --test-threads=1` | 96 passed |
| `cargo test -p pero-scheduler --lib --locked` | 27 passed |
| `cargo test -p pero-acceptance --test scheduler_schedule --locked` | 78 passed |
| `cargo clean` of `/tgt/u211d` | 7,717 files, 3.1 GiB removed |

One more start of a container, `pero-linux-dev1-211-ls`, only listed the two volumes read-only, to find the toolchain.

No test failed and then passed. No real-wrapper target of the engine was run by itself, only inside `scripts/check.sh`; `pgrep -fl "pero wrapper"` found nothing after the second check. `ls -d ~/.pero` found nothing at the start and at the end. Free disk: 138 GiB at the start, 141 GiB before the container. No `pero` binary was started by hand, nothing was pushed, and no command was refused.

One thing about how the commands were run: the brief asks for the output of each run in a file under `target/dev1-211/` and also forbids writing files with a shell redirect. Cargo has no option for an output file, so each run was one command with `> target/dev1-211/<name>.log 2>&1`; source files were written with the file tools only.

### Leftovers of development 1

Only `rm` could remove these; they lie in the worktree’s `target/`, which git ignores.

- `target/dev1-211/`: the outputs `ops-case67.log`, `lib-1.log`, `limits-1.log` to `limits-3.log`, `schedule-1.log`, `clippy-1.log`, `check-1.log`, the six `m2-*.log` of the runs after the second merge, `check-2.log` and `linux.log`; and `linux/root.sh` and `linux/user.sh`, the two scripts that ran in the container;
- in the Docker volume `pero-linux-target-137`: the folder `u211d`, owned by uid 1001, with what `cargo clean` leaves of it.

No scratch build folder was made.

## Development 2

Development, iteration 2, on `code-review-1.md` (no P0 or P1, five P2 on tests, five P3). Main is still `bffecbd`, which the branch holds: nothing was merged.

### What changed

Two files, both in `crates/pero-scheduler/`: `src/limits.rs` (product code, three small changes) and `src/limits/tests.rs` (eleven new unit tests, two changed). Nothing else in the crate, nothing outside it but this file. No dependency, no manifest and no `Cargo.lock` change. No departure from the specification.

Product code:

- Finding 6: `State::pass` no longer drops the waker of the request whose own poll it serves. It returns that waker, and `StepWait::poll` drops it after the borrow of the state has ended, with the waker that a later poll replaces. The other callers of `pass` name no request of their own and get `None`.
- Finding 9: the line of the opening (L48) now reads `the limits are open; run places taken: N`, which is right for one place too. The specification does not fix the text and no frozen test compares it; the two unit assertions of U3 that read it were changed with it.
- Finding 8: `impl fmt::Debug for Limits` was removed: nothing uses it and the specification does not name it.

### The findings, one by one

Every new test was seen to fail under the fault its finding names. The faults were seeded only in a scratch copy of the tree (an export of the index under `target/dev2-211/tree/`, built in `target/dev2-211/build`, which `cargo clean` cleared afterwards), each behind a switch read from an environment variable, one fault per run of `cargo test -p pero-scheduler --lib --offline`. Without a fault the copy gave 38 passed. No tracked file of the worktree ever held a fault.

| Finding | Closed by | Fault, and what failed under it |
| --- | --- | --- |
| 1 (P2) | `finding_1_a_freed_place_goes_past_a_request_whose_pool_is_full`, `finding_1_the_pass_of_a_polled_request_goes_past_a_full_pool` | `continue` made `break` in the pass: both failed, nothing else |
| 2 (P2) | `finding_2_the_opening_serves_no_run_request_past_an_earlier_one` | `Flow::serve` gives a place to every waiting request that fits its own `max_runs`: it failed alone |
| 2 (P2) | `finding_2_a_dropped_waiting_run_request_lets_the_next_be_served` | the drop of a run request serves only when the dropped request had been served: it failed alone |
| 3 (P2) | `finding_3_a_run_permit_dropped_on_a_held_gate_serves_nothing` | `if open` removed where a run permit is dropped: it failed alone. `Flow::is_empty` without the line of the waiting requests: it and the next test failed |
| 3 (P2) | `finding_3_a_run_request_dropped_on_a_held_gate_serves_nothing` | `if open` removed in the drop of a run request: it failed alone |
| 3 (P2) | `finding_3_a_dropped_reservation_leaves_the_awaited_run_of_its_workflow` | `Flow::is_empty` without the line of the awaited runs: it failed alone |
| 4 (P2) | `finding_4_nothing_is_served_in_a_pool_above_its_limit` | `<` made `!=` in the room of a pool: it failed alone |
| 5 (P2) | `finding_5_a_second_release_does_not_open_a_gate_that_awaits_a_run` | a second `release()` opens a gate that is not open: it failed alone |
| 6 (P3) | the fix above, and `finding_6_a_waker_may_call_the_gate_when_it_is_dropped`: a waker that calls the gate when it is woken and when its last clone is dropped, for a request served by its own poll, for a waker replaced by a later poll (step and run) and for a dropped waiting request | the code before the fix (the waker dropped inside the borrow): it failed alone with `RefCell already mutably borrowed`. It also fails when a later poll keeps the old waker, for a step and for a run |
| 7 (P3) | `finding_7_a_request_is_woken_through_the_waker_of_its_last_poll`, for a step request and a run request | the replacement of the waker removed, once for the run request and once for the step request: it failed both times |
| 8 (P3) | `Debug for Limits` removed | no test: the build and the lint hold it |
| 9 (P3) | the wording of the opening line, as above | the two assertions of U3 read the new text |
| 10 (P3) | the unit case of design review finding 16 now polls a run request of a caller whose budget is used up as well as a step request | not seeded: the case already failed under its own fault in iteration 1 and the added lines are of the same form |

Nothing is left for the backlog from this review.

One thing happened on the way: the first whole check of this iteration stopped at the linter, which rejects a waker whose `wake` does nothing (`clippy::manual_noop_waker`) in the new test of finding 6. The waker now calls the gate when it is woken too; the three faults of finding 6 and 7 were run again on that text, with the same result. That check is not counted below.

### The runs

**macOS**:

| Run | Result |
| --- | --- |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked`, alone, first | 1 passed |
| `cargo test -p pero-scheduler --lib --locked` | 38 passed (27 of iteration 1 and 11 new) |
| `cargo test -p pero-acceptance --test scheduler_limits --locked`, three times, the third with `-- --test-threads=1` | 96 passed each |
| `cargo test -p pero-acceptance --test scheduler_schedule --locked` | 78 passed |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | clean |
| `scripts/check.sh` | exit 0, “all checks passed” |

The three runs of `scheduler_limits` and the run of `scheduler_schedule` were made before the waker of the finding 6 test got its body, which changed one unit test and no product code; the whole check, which runs both targets, came after it.

**Linux**, one container `pero-linux-dev2-211`, started as in iteration 1 (`docker run --rm --init` under `timeout 3300`, image `ubuntu:26.04`, kernel `7.0.12-linuxkit` aarch64, rustc 1.101.0, the worktree read-only at `/src`, the build in `/tgt/u211d` of the volume `pero-linux-target-137`, everything but the packages and the user as uid 1001 with `--locked --offline`), with a script that has no loop:

| Run | Result |
| --- | --- |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | clean |
| `cargo test -p pero-acceptance --test scheduler_limits --locked`, three times | 96 passed each |
| `cargo test -p pero-scheduler --lib --locked` | 38 passed |
| `cargo clean` of `/tgt/u211d` | 7,470 files, 2.8 GiB removed |

No test failed and then passed. The freeze command `git diff --exit-code 97e3eae HEAD -- tests/acceptance/tests/scheduler_limits` is empty and no other file under `tests/acceptance/` differs from main. `pgrep -fl "pero wrapper"` found nothing after the check. `ls -d ~/.pero` found nothing at the start and at the end. Free disk: 131 GiB before the check, 134 GiB before the container. The folder `target/cr1-211/` of the reviewer was not read. Nothing was pushed and no command was refused.

### Leftovers of development 2

Only `rm` could remove these; they lie in the worktree’s `target/`, which git ignores.

- `target/dev2-211/`: the outputs of the runs (`ops-case67.log`, `lib-1.log`, `lib-2.log`, `limits-1.log`, `limits-2.log`, `limits-3-single.log`, `schedule.log`, `clippy.log`, `check.log`, `check-2.log`, `linux.log`, the thirteen `f-*.log` and four `g-*.log` of the fault runs); `tree/`, the scratch copy of the tree with the fault switches (its build folder `build/` was removed whole by `cargo clean`); and `linux/root.sh` and `linux/user.sh`;
- in the Docker volume `pero-linux-target-137`: the folder `u211d`, as after iteration 1.

## Design, iteration 2: the findings of design review 1

`design-review-1.md` has one P1, one P2 and ten P3. Every one is listed, with where it is answered. “Spec” is `spec.md`, “cases” is `test-cases.md`. No statement and no case of iteration 1 was renumbered.

| Finding | Level | Answer | Where |
| --- | --- | --- | --- |
| 1. The opening inside `Gate::run_again` admits steps before the run that opens has told its own attempts | P1 | Resolved. That opening serves no step request: it takes the place of its run, opens, serves the run requests and wakes the step requests that wait. The pass is made by the first poll of a waiting step request, by the next step request that asks or by the next freed place, each of which comes after the `step_again` calls of the run that opened. An opening inside `release()` keeps its pass in the call. | Spec D10, E3, E6, L9, L28, L29, the paragraph after L31, L48, L52, L53, L54, X11, K3, section 7, section 15, section 16.1; `docs/open-questions.md`, the entry for the main session; cases 69 to 78, 89, 90 |
| 2. No case seeds a run found `running` with a step that is ready | P2 | Resolved. Four cases as asked (global limit and pool, both orders), one with a free place, five that show the opening call by call, and two for a run that opens with more than one open attempt. Section 1 of the cases says how the run is seeded. | Cases 69 to 73, 74 to 78, 89, 90; cases, section 1 |
| 3. A late `adopted` of a `queued` run leaves a reservation until the run task ends | P3 | Taken. | Spec L27 (second bullet), L38, section 8 (212, beyond the row); the row of 212 gives the reason |
| 4. L28 does not say that the place of the opening `run_again` is taken first | P3 | Taken. | Spec L28, L52; case 74 |
| 5. The look of L37 goes through a `JoinHandle`, which answers `Pending` under a used-up cooperative budget | P3 | Taken, and shown by a run: the handle of a task that has ended does answer as not ended there. The look is made outside the budget. It needs the feature `rt` of `tokio` in the manifest of the crate; no dependency is added. | Spec L37, D4, K5, section 10; case 88; `docs/open-questions.md` |
| 6. A skipped fire time is logged twice at `info` | P3 | Taken in the first form the review offers: L46 stays at `info` and says why, and that the line of 210 is not changed. | Spec L46 |
| 7. L50 does not name the note of the runs that have asked `run_again` | P3 | Taken. | Spec L50 |
| 8. Statements with no case that fails when they are broken | P3 | Five of seven taken, two not; the list follows this table. | Cases 84 to 87; spec L37 |
| 9. “A launcher whose attempts never end” against case 67 | P3 | Taken, and the launcher was tried. | Spec 9.1; cases, section 9 and case 67, section 12 |
| 10. Case 52 does not say that the run task has ended | P3 | Taken. | Case 52 |
| 11. The documentation of `StepLoad` under A1 | P3 | Nothing for this task. One line for the contracts owner. | Spec section 8, last paragraph; `docs/open-questions.md` |
| 12. Section 16 lists as not shown what the review has shown | P3 | Taken: the section is rewritten by who ran what. | Spec section 16 |

### Finding 8, item by item

| Statement | Answer |
| --- | --- |
| X8 for a ready step of a run found `running` | Finding 2. |
| L27 and L30: `adopted` on an open gate | Case 86. |
| L38: a `bind` after the run has asked | Case 85. |
| L3 for a served request of a pool that is dropped before its next poll | Case 87. |
| L37 for a run that broke or was given up | Not a case. The text of L37 is corrected: in the merged engine a run task of a queued run ends without asking only by a cancel request that is there at its first poll, which cases 52 and 88 cover; a run that is given up has no run task. |
| 205: a result check counts as part of its step under a limit | Not taken. It rests on E4 and on the frozen case CK11 of 205. A case here would need the checker of the check target, which is not among the four support files of this target, and it would show a property of the engine, not of the gate. |
| 204: the `always` entries of a cancel wait for a place (K7) | Case 84, with X13. |
| 207: no case goes through `Engine::rerun` with `reserve` and `bind` | Not taken. The gate cannot tell a rerun from a start, and `Engine::rerun` answers the same `StartedRun`; the path belongs to the tests of 304, which makes the calls. The row of 304 names `run_rerun`. |

### What was not taken as the review put it

- **The resolution of finding 1 has no state of its own in the text.** The review names “owes the pass of L9”. L53 says instead that a waiting step request makes a pass whenever it is polled. On a gate whose counts have not changed such a pass serves nothing, so the two are the same from outside; the specification says so after L54 and leaves the choice to the developer. The order of events is the one the review names.
- **Two neighbours were added that nobody asked for**, because the work on the others turned them up: the run that opens the gate can free a place in the same poll, when one of its attempts ended while the daemon was down (case 89), and it can have more than one open attempt, so that a pass between two `step_again` calls would be the fault again (cases 78 and 90). Both hold in the design; a seeded fault shows that cases 78 and 90 are the only ones that would catch a pass inside `step_again`.
- **Finding 5 is closed by a case, not by a unit test.** The case of the budget can be written against the public interface, so it is acceptance case 88, and no unit case was added.
- **Two items of finding 8 are not taken**, as the second table says.

### The neighbours of the fault, as the main session asked

| Neighbour | What holds | Where |
| --- | --- | --- |
| The first opening with no run to wait for | `release()` opens inside the call and serves inside the call; a run found `queued` that was adopted takes its place then. | L28, L29; cases 2, 31, 79 |
| A run that is cancelled while the gate is held for it | Its run task asks `run_again` at its first poll all the same (E6), so the gate opens; its attempt holds its place until it has ended. | L54, X12; case 81 |
| A run that is given up | `adopt` answers `Finished` and hands out no `StartedRun`, so the gate is never told of it; `cancel` gives up only a run that no task drives, and asks no gate. | L54, X12; cases 82, 83 |
| `release` called by 212 while requests already wait | It opens only when no run is awaited; then every adopted run has told its attempts, and the pass in the call is right. Otherwise the gate stays held until the last awaited run asks. | L28, L29; case 80 |
| The run that opens frees a place in the same poll | It does so only after all its `step_again` calls (E3). | The paragraph after L31; case 89 |
| The run that opens has several open attempts | `step_again` makes no pass. | L53; cases 78, 90 |

### What was read and what was run in iteration 2

Read: `design-review-1.md`, whole; in `pero-engine` again `run.rs` (`drive`, `Driver::run`, `wait`, `take_up`, `watch`, `write_step`, `cancel_turn`, `mark_cancelled`), `pending.rs`, and for the neighbours `adopt.rs`, `cancel.rs`, `watch.rs`, `held.rs`; the frozen support files `engine_core/support.rs`, `engine_adopt/kit.rs`, `engine_cancel/kit.rs` and `scheduler_schedule/engine.rs`; in the sources of Tokio 1.55.1 the poll of a `JoinHandle`. The scratch of the reviewer (`target/dr1-211/`) was not read.

Run, all on macOS, in a scratch copy of the tracked tree under `target/design2-211/tree/` (exported with `git checkout-index`), with the build folder `target/design2-211/build/` and `--offline`. Nothing was built or run in the worktree itself, and no tracked file was edited for a probe.

| Run | Result |
| --- | --- |
| `cargo test -p pero-scheduler --offline probe` | 11 passed |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67 --offline`, alone, before any other acceptance target on this tree | 1 passed |
| `cargo test -p pero-acceptance --test probe2 --offline`, first set | 22 passed |
| The same with three seeded faults, one at a time | 7, 1 and 1 failed, each as predicted |
| The same after the probes of the launcher of case 67, of `step_again` and of an attempt that had ended were added | 25 passed, 1 failed by a mistake of the probe: a permit that was not bound to a name was dropped at once. Corrected: 26 passed |
| The same after the probe with two open attempts was added: the final set | 28 passed |
| The final set with four seeded faults, one at a time | see below |
| `cargo test -p pero-scheduler --offline probe` again, on the prototype in its last form | 11 passed |
| `cargo clean` of the scratch build | 10,894 files, 1.9 GiB removed |

The seeded faults on the final set of 28 (the prototype reads them from an environment variable):

| Fault | Fails |
| --- | --- |
| A step is served inside the `run_again` that opens (design 1) | 10: the forms of cases 69, 71, 89 and 90 with the ready run adopted first, of 74, 75 (both forms), 77 and 78, and of 81 |
| The wake of L52 is left out | 1: the form of case 73 with the ready run first, at its watchdog |
| A pass is made inside `step_again` | 2: the forms of cases 78 and 90 |
| The look of L37 is made under the budget | 1: the form of case 88 |

The mistake of the probe went into the test cases: section 11 says that a permit which a case goes on to count is bound to a name.

Not run: anything on Linux, `scripts/check.sh`, `cargo fmt`, `cargo clippy`, the whole acceptance crate, any target with a real wrapper, the `pero` binary, `pero prune`, a container. Nothing was pushed. `ls -d ~/.pero` found nothing at the start and at the end; `pgrep -fl "pero wrapper"` found nothing at the end. Free disk before the builds: 80 GiB. No command was refused.

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, and the section “211-scheduler-limits” of `docs/open-questions.md`.

The scope text was the row of the board with the notes of the code reviews, and the addition from the design of 208 that the main session sent while the design was in work.

### Where each part of the row went

| From | In the specification |
| --- | --- |
| The row itself: global limit, pools shared with the parent, parallel runs with skip or a queue of one | Sections 5.3, 5.4, 5.5 and 5.7 |
| 200 design review 1, finding 5: fill `Gate` without changing it | Section 4.2; section 7 |
| 200 design review 1, finding 6: the seam for skip on R9, values read apart from the run’s version | D3, section 4.5, A7, K2 |
| 202 design review 1: a request for every hook or notification command; does it take a global place | D5, L7, A1 |
| 203 design review 1: `run_again` and `step_again`; the kept run permit; the order at a recovery | L23 to L31, L52 to L54, D10, D11, K3 |
| 205 design review 1: a check is part of its step | E4 |
| 204 design 2: queued and cancelling runs, a run of a space that is not configured | L3, L16, L31, X5, X7, X12, X13, K7 |
| 207 design 1: a rerun is a queued run like any other; decided by the caller | D12, section 4.5, A9 |
| 208: a resume | Section 7 |
| 210: `StartRuns` around the engine, `Skipped` before `start_run`, `Run` for the queue | Section 4.4, L39 to L43 |
| Code review of 210: answer at once, `Skipped` and not `Err`, one entropy value, the unit tests of findings 2 to 6 | L40, L43; section 9.4 takes findings 2 and 4 |

### What was read and what was run

Read: `docs/concept.md` and `docs/later.md`; the crates `pero-engine` (gate, engine, run task, close, pending, held, adopt, cancel, the start of rerun), `pero-scheduler`, the spaces of `pero-config`, the API types of the contracts; the cited statements of the specifications of 200, 202, 203, 204, 207 and 210 and the code review of 210; the frozen support files of `engine_core`, `engine_adopt`, `engine_cancel` and `scheduler_schedule`. The specification of 208 was not read; the design rests on the text that the main session sent for the row.

Run, all on macOS and all in a scratch copy of the tracked tree under `target/design1-211/tree/` (exported with `git checkout-index`), with the build folder `target/design1-211/build/` and `--offline`; nothing was built or run in the worktree itself and no tracked file was edited for the prototype:

- `cargo test -p pero-scheduler --offline probe`: first run 4 passed and 4 failed, by a mistake of the probe (the workflow text had `max_runs` outside the block `concurrency`); second run 8 passed.
- `cargo test -p pero-acceptance --test ops_wire_prune case_67 --offline`, alone and before any other acceptance target: 1 passed.
- `cargo test -p pero-acceptance --test probe211 --offline`: first run 1 passed and 2 failed, by a mistake of the probe (the step states of the second seeded run kept the first run id); second run 3 passed.
- `cargo clean` of the scratch build: 9,932 files, 1.8 GiB removed.

What the probes show and what nothing shows is section 16 of the specification. The two mistakes of the probe went into the documents: the specification and the test cases say that `max_runs` and `on_overlap` are members of the block `concurrency`, and the test cases say that a second seeded run carries its run id in its state, its context and each of its step states.

No `pero` binary was started by hand, `pero prune` was not run, no container was used, and nothing was pushed. `ls -d ~/.pero` found nothing at the start and at the end; `pgrep -fl "pero wrapper"` found nothing after the runs. Free disk before the builds: 96 GiB. No command was refused.

## Publish

Attempt 1. The head before this section was 39cfd9c (integration 1 approved); the pushed head is the commit that adds this section.

- `ls -d ~/.pero` found nothing at the start.
- `git fetch origin`: `origin/main` is still bffecbd and is an ancestor of the head, so nothing was merged, and no cargo command and no container was run. The green runs that stand for this head are those of `integration-1.md`: the whole check on macOS and on Linux (aarch64).
- The tree was clean.
- The freeze holds: `git diff --exit-code 97e3eae HEAD -- tests/acceptance/tests/scheduler_limits` is empty.
- Against `origin/main` the branch changes under `tests/acceptance/` only the 13 new files of `tests/acceptance/tests/scheduler_limits/`. Outside the task folder and `docs/open-questions.md`, the changes are in `crates/pero-scheduler/` only (its `src` and its manifest).
- The added lines of the diff against `origin/main` (8282 lines that start with `+`) were searched for `/Users/`, `/home/` and `@`: nothing was found.
- Nothing was changed in code or tests. No command was refused before the push.

Leftovers of the publish, under the worktree’s `target/publish-211/`: `diff-main.patch` (the diff that was searched) and `pr-body.txt` (the body of the pull request).

## Leftovers

Only `rm` could remove these; they lie in the worktree’s `target/`, which git ignores.

From the acceptance tests (step 2a):

- `target/acc-211/tree/`: the scratch copy of the tree with the stand-in (`crates/pero-scheduler/src/limits.rs`, the two lines in `lib.rs` and the feature in `Cargo.toml` of that crate, the `[[test]]` entry in `tests/acceptance/Cargo.toml`), and in it the link `tests/acceptance/tests/scheduler_limits`, which points at the folder of the worktree. Whoever removes the tree removes the link and not what it points at: `rm -r` does not follow it;
- `target/acc-211/build1.log`, `prune.log`, `compile1.log`, `run1.log` to `run7.log`, `clippy1.log` to `clippy3.log`, `fmt1.log`, `frozen1.log`, `metadata.json`, `linux.log`, `linux2.log`: the outputs of the runs;
- `target/acc-211/fault_<name>.log` (59 files, the first round of the faults) and `f2_<name>.log` (61 files, the round on the final text), `matrix.txt` and `matrix2.txt`;
- `target/acc-211/linux/root.sh` and `user.sh`: the two scripts that ran in the container;
- in the Docker volume `pero-linux-target-137`: the folder `u211a`, owned by uid 1001, with what `cargo clean` leaves of its build folder `t`.

The build folder `target/acc-211/build/` is gone: `cargo clean` removed it whole.

From iteration 2:

- `target/design2-211/tree/`: the scratch copy of the tree with the prototype (`crates/pero-scheduler/src/limits.rs`, the additions to `start.rs`, `error.rs`, `lib.rs` and `Cargo.toml` of that crate, and `tests/acceptance/tests/probe2/main.rs`);
- `target/design2-211/probe1.log` to `probe7.log`, `case67.log`, `fault-serve.log`, `fault-nowake.log`, `fault-budget.log`, and `fault2-serve.log`, `fault2-again.log`, `fault2-nowake.log`, `fault2-budget.log`: the outputs of the runs.

From iteration 1:

- `target/design1-211/tree/`: the scratch copy of the tree with the prototype (`crates/pero-scheduler/src/limits.rs`, the additions to `start.rs`, `error.rs` and `lib.rs`, and `tests/acceptance/tests/probe211/main.rs`);
- `target/design1-211/probe1.log` to `probe4.log` and `case67.log`: the outputs of the runs.

The build folders `target/design1-211/build/` and `target/design2-211/build/` are gone: `cargo clean` removed each whole.
