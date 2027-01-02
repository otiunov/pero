# 208-engine-resume: notes

## Publish

Publish, attempt 1, by a developer session whose only job was to publish. No code and no test was changed.

### The merge

Main had moved since integration 1: `origin/main` at abf5bfc, with 175-mcp-wire. `git fetch origin`, then `git merge --no-edit origin/main` into the branch at 23cb73d: merge commit 18a7fac, no conflict, one file auto-merged (`docs/open-questions.md`). The merge brings nothing into `crates/pero-engine`.

### What ran on the merged tree

On the Mac, in the worktree, always `--locked`, each command under a time limit, one at a time, the output under `target/publish-208/`:

| # | Command | Result |
| --- | --- | --- |
| a | `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first | 1 passed, 0 failed, 46 filtered out |
| b | `cargo test -p pero-engine --lib` | 193 passed, 0 failed |
| b | `cargo test -p pero-acceptance --test engine_resume` | 86 passed, 0 failed |
| b | `cargo test -p pero-acceptance --test engine_resume_real`, its own command under `timeout 600`, not interrupted | 2 passed, 0 failed; `pgrep -fl "pero wrapper"` afterwards found nothing |
| c | `scripts/check.sh`, whole, under `timeout 2400` | exit 0, last line `==> all checks passed`; 111 test programs ok, 5543 passed, 0 failed, 0 ignored. Inside it `engine_resume` 86, `engine_resume_real` 2 and every frozen engine target at the numbers of integration 1 |

On Linux, one container (`docker run --rm --init --name pero-linux-publish-208` under `timeout 3300`, image `ubuntu:26.04`, kernel `7.0.12-linuxkit` aarch64, `rustc 1.101.0`): the worktree read-only at `/src`, `pero-linux-cargo` at `/cargo`, `pero-linux-target-137` at `/tgt` with the build in `/tgt/u208p`, `--tmpfs /t:exec,mode=1777`, `target/publish-208/linux/` at `/out` for the two scripts and the logs. None of `--privileged`, host network, `--cap-add`, `--security-opt`, `mount`, `unshare`; no new volume. Root installed `ca-certificates`, `build-essential`, `procps` and `tzdata` and made the user `tester` (1001); the rest ran as that user, offline.

| # | Command | Result |
| --- | --- | --- |
| d | `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0, no warning and no error |
| d | `cargo clean` of `/tgt/u208p` | exit 0, 2499 files, 858.5 MiB removed; the folder itself is gone |

The script of the container ended with the exit code 2 only because its last line lists the build folder, which `cargo clean` had removed.

Disk: 140 GiB free at the start, 139 GiB before the container. No other container ran when this one started.

### What was checked on the merged head

- `git status --short`: clean.
- The freeze: `git diff --exit-code 96f6c9a HEAD -- tests/acceptance/tests/engine_resume tests/acceptance/tests/engine_resume_real` is empty.
- `git diff --name-status origin/main HEAD`: under `tests/acceptance/` only the 14 new files of `tests/engine_resume/` and `tests/engine_resume_real/`; under `crates/` only `crates/pero-engine/src/` (11 files); beside them `docs/open-questions.md` and the seven files of this task folder. No manifest and no lock file.
- The diff against main was searched with `git diff -G` for a home path of macOS, a home path of Linux, an at sign and the account name of the machine: no line found.
- `ls -d ~/.pero`: no such folder, at the start.

### What was not run

- The whole check on Linux on the merged tree: only the lint ran there. The whole check on Linux ran in integration 1, before the merge of 175; on the merged tree it runs on GitHub.
- The other engine targets as commands of their own; they ran inside the check.

### Leftovers, slips and refused commands

- `target/publish-208/` in the worktree, git-ignored: the logs of the runs, `pr-body.txt`, and `linux/` with the two scripts and the logs of the container.
- No container is left (`docker run --rm`), and nothing of this step is left in the build volume.
- Refused commands: none.
- Slips: result lines of the logs were collected with `grep`, and those of the check log were summed with `target/it1-208/sum.py` of the integration tester, because the check log is too large for one read.

## Development 1

Step 3, iteration 1, on 8673eee. `Engine::resume` and `ResumeError` as the approved specification says, all inside `crates/pero-engine`. No file under `tests/acceptance/` was touched, no contract type, no public trait of the engine and no `Gate` was changed, and no dependency was added. The prototype of the designer, the probes of the reviewers and the stand-in of the test author (`target/design1-208`, `target/design2-208`, `target/dr1-208`, `target/dr2-208`, `target/acc-208`) were not read.

### What was built, file by file

Product code:

- `src/resume.rs` (new). `Engine::resume(&self, run, by)`: the work runs in a task of its own (DR1), and a task that ends without an answer gives `Gone`. `resume_run` looks at the list of held runs: a driven run is answered from its shared state without a store call (RE3), a run that is being taken up is waited for (RE2), a resting run is taken back with its permit, an absent run is taken from the store. `resumed_plan` is the order of RE6: `take_run`, `run_state`, the status, the cancel request, the marker, the space, `run_context`, `workflow_copy` with the check, `step_states` with the check of 203 AD8, then the question `is_alive` for each lost step with a process in the order of the file (WD2; an error of the question is logged at `warn` and the step goes on), then the writes: each lost step back to `waiting_for_retry` with `retry_at` at the end of its last attempt (WR1), then one write of the run state, `running` with the request `resume` and the time of one read of the clock (WR2, TM1). After an error a run that rested rests again with its permit, unless the answer is `NotFound` or `NotWaiting` with a finished status (RE7). One `info` line for a recorded request (AU2).
- `src/error.rs`. `ResumeError`, the fifteen variants of section 4.3.
- `src/lib.rs`. The module, the export of `ResumeError`, the crate documentation.
- `src/run.rs`. The run task counts the `resume` requests of the state it starts from (R), and an entry of `on_failure` is due while it has at most R attempts (HF1, HF2). The cancel path is not touched (D14).
- `src/run/close.rs`. The close of a run task with R above 0 (NT3 to NT5): no look back; a close that says `failing` fires nothing; a close that says `healthy` fires `recovered` only when the look ahead finds no later run with an outcome. The lines of the log for the three ways the look ahead keeps the notification back.
- `src/notify.rs`. `look_ahead` and its answer `LookAhead`: at most `NOTIFY_LOOK_BACK` queries of the run history, each with the limit 1, the first without `after`.

Unit tests:

- `src/tests/resume.rs` (new): the unit cases 52 to 58 and 60 to 63, and the tests the acceptance test author asked for: `f30_the_store_calls_of_every_refusal` (every call of the store for each refusal of RE6, with the marker and the stored state compared afterwards) and `f40_an_adoption_of_a_half_done_resume_starts_nothing`. F19 is case 52.
- `src/run/tests.rs`: case 59 (the table of the due entries for every R) and the count of the resume requests.
- `src/tests/support.rs` (the bench): the store records every call of the run store in `all`, can fail `run_state`, `run_context` and `workflow_copy`, and can answer as a store that lost its runs (`lose`); the launcher answers `is_alive` as the test says (`Alive`) and records the questions.
- `src/tests/closing.rs`: `ScriptHistory` and three helpers became visible to the sibling test module. `src/tests/mod.rs`: the new module.

### Departures

From the specification: none.

From the text of a test case, one, in the unit case 55 (a). The case says that a `resume` that waited for an `adopt` of a run that needs attention answers `Ok` once the adopted run rests. In the engine the waiting call is woken when the adoption hands the run to its run task, before that task has had a turn, so it finds the run driven with the status `needs_attention` and answers `NotAtRest`, which is what RE3 says for that state (and what the acceptance row of a run that is not at rest yet expects). A `resume` issued after the adopted run rests answers `Ok`. The unit test asserts both. Making the waiting call wait further, for the rest, would be a rule the specification does not have. For the code reviewer to judge.

### Numbers

On the Mac, in the worktree, always `--locked`:

- `ops_wire_prune case_67` alone, before the engine runs: 1 passed (twice in this session).
- `cargo test -p pero-engine --lib`: 193 passed (main: 166).
- In-process targets: `engine_resume` 86, `engine_core` 72, `engine_retries` 27, `engine_hooks` 64, `engine_adopt` 116, `engine_cancel` 109, `engine_check` 48, `engine_notice` 56, `engine_rerun` 75; none failed. `engine_resume` ran six times in all (once against the product code alone, once with the others, once inside the check, three repeats): 86 of 86 each time.
- Real-wrapper targets, each as its own command under `timeout 600`: `engine_resume_real` 2, `engine_core_real` 8, `engine_retries_real` 2, `engine_hooks_real` 3, `engine_adopt_real` 3, `engine_cancel_real` 3, `engine_notice_real` 2, `engine_rerun_real` 1; none failed. `pgrep -fl "pero wrapper"` found nothing afterwards.
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: clean.
- `scripts/check.sh`: green, exit 0; 109 test programs, none failed. Output in `target/dev1-208/check-1.log`.
- `~/.pero` did not exist at the start and does not exist at the end.

On Linux, one container (`docker run --rm --init --name pero-linux-dev1-208` under `timeout 3300`, `ubuntu:26.04`, kernel `7.0.12-linuxkit` aarch64, `rustc 1.101.0`; the worktree read-only at `/src`, `pero-linux-cargo` at `/cargo`, `pero-linux-target-137` at `/tgt` with the build in `/tgt/u208d/t`, `--tmpfs /t:exec,mode=1777`; root installed `ca-certificates`, `build-essential`, `procps`, `tzdata` and made the user `tester` (1001), everything else ran as that user with `--locked --offline`):

- `cargo clippy --workspace --all-targets --locked -- -D warnings`: clean.
- `cargo test -p pero-engine --lib`: 193 passed.
- `engine_resume`: 86 passed.
- `engine_resume_real`, as its own command under `timeout 600`: 2 passed. `pgrep -fl "pero wrapper"` found nothing.
- `cargo clean` of the build folder: 8970 files, 3.7 GiB removed.

A second, short container under the same name listed `/cargo` and `/tgt` (both read-only) before that run, to find the toolchain.

### A first run that did not pass

The first run of the unit tests had one failing test and three that did not end; it was ended by its `timeout` after 580 s. All four were faults of the new tests, not of the engine: three seeded a step lost at T0 + 5 s and did not move the clock, so the restart waited for its time (the clock was then set), and one counted the reads of the whole bench where it meant those of the call. The product code was not changed after its first build, except by `cargo fmt`.

### What was not run

- The whole check on Linux (only the four commands above ran there).
- The frozen engine targets on Linux.
- No fault was seeded into the engine by this session.

### Leftovers

- `target/dev1-208/` in the worktree, git-ignored: the logs of every run, and `linux/` with the two scripts of the container and `out/`.
- In the build volume `pero-linux-target-137`: the empty folder `u208d`.
- No container is left (`docker run --rm`).

### Slips and refused commands

- Refused commands: none.
- Slip: the first `engine_resume` run was started, and the test bench of the engine crate was edited while it built. The run used product code only and passed; every number above is from runs made after the last edit.

## Acceptance tests

Step 2a, from the approved specification (`design-review-2.md`, approved; design 2 at fd86628), before development. No product code is on the branch, so the two new targets do not compile there; they were proved against a stand-in of the author in a scratch copy (below). The developer does not read that stand-in. The prototype of the designer and the probes of the reviewers (`target/design1-208`, `target/design2-208`, `target/dr1-208`, `target/dr2-208`) were not read.

### The update from main

`git merge --no-edit origin/main` (b160ce5, with 210) into the task branch at 6315400: merge commit f15f722, no conflict. Nothing was fetched and nothing was pushed.

### Files

Added, and nothing else under `tests/acceptance/` is changed (`tests/acceptance/Cargo.toml` needs no entry: a folder `tests/<name>/main.rs` is a target by itself):

| File | What it holds |
| --- | --- |
| `tests/acceptance/tests/engine_resume/main.rs` | The target: its modules, and the three frozen files taken in with `#[path]` |
| `tests/acceptance/tests/engine_resume/kit.rs` | What the frozen files lack for this task (TC4): `resume` under `within`, `bob`, RSM, BACK, “rests after the loss”, “launched again”, “the run ends”, a later run, LOOK, the asking launcher, FAIL2 |
| `tests/acceptance/tests/engine_resume/plain.rs` | Cases 1 to 7 |
| `tests/acceptance/tests/engine_resume/word.rs` | Cases 8 to 13 |
| `tests/acceptance/tests/engine_resume/refused.rs` | Cases 14 to 25 |
| `tests/acceptance/tests/engine_resume/cancel.rs` | Cases 26 to 31 |
| `tests/acceptance/tests/engine_resume/died.rs` | Cases 32 to 34 |
| `tests/acceptance/tests/engine_resume/hooks.rs` | Cases 35 to 39 |
| `tests/acceptance/tests/engine_resume/notify.rs` | Cases 40 to 46 and 88 |
| `tests/acceptance/tests/engine_resume/permits.rs` | Cases 47 to 49 |
| `tests/acceptance/tests/engine_resume/half_done.rs` | Cases 81 to 87 |
| `tests/acceptance/tests/engine_resume_real/main.rs` | The real-wrapper target: its modules, and the two frozen files taken in with `#[path]` |
| `tests/acceptance/tests/engine_resume_real/kit.rs` | The workflow of case 50, `resume` under `within`, and the state of case 51 written through a `FileStore` value of its own |
| `tests/acceptance/tests/engine_resume_real/cases.rs` | Cases 50 and 51 |

### How the two targets are built, and what TX1 came to

- `engine_resume` takes in, unchanged and with `#[path]`, `engine_core/support.rs` (as `support`), `engine_adopt/kit.rs` (as `adopt_kit`) and `engine_cancel/kit.rs` (as `cancel_kit`). The fixture of every case is the `Rig` of the last (TC3). No frozen file is copied or changed.
- `engine_resume_real` takes in, unchanged and with `#[path]`, `engine_core_real/support.rs` (as `support`) and `engine_adopt_real/kit.rs` (as `adopt_kit`). **TX1: the two real kits can be taken in together**, because the kit of 203 imports only `crate::support::{HEAD, Real, RealEngine, demo, key, rid_ref, w}`, which the support file of 200 gives. So nothing of the frozen kits had to be built again. The kit of the target adds only what neither has: the workflow text of case 50, `resume` and the stored run state under `within`, and `recorded_as_lost`, which writes `a` as `lost` and the run as `needs_attention` through a `FileStore` value of its own that takes the run with `take_run` and is dropped before the engine is used.
- The names `pero_exe`, `get_program`, `get_envs` and `current_exe` appear in neither target (searched).
- Every await goes through `pero_acceptance::within` or a frozen helper that does (TC1). No test sleeps, and none reads the system time.

### The tests, and the case each one covers

`engine_resume`: 86 tests for the 57 cases 1 to 49 and 81 to 88. A case with forms has one test for each form; the number and the letter of the form are in the name.

| Case | Tests |
| --- | --- |
| 1 | `plain::case_01_a_run_that_rests_is_resumed_and_ends` |
| 2 | `plain::case_02_a_a_run_that_the_engine_does_not_hold`, `plain::case_02_b_the_answer_does_not_wait_for_the_run_permit` |
| 3 | `plain::case_03_a_run_that_was_adopted_and_rests_is_resumed_on_a_clone` |
| 4 | `plain::case_04_two_lost_steps_are_written_in_the_order_of_the_file` |
| 5 | `plain::case_05_a_step_that_waits_for_its_retry_after_a_failure_keeps_its_time` |
| 6 | `plain::case_06_the_new_attempt_starts_whatever_the_budget_says` |
| 7 | `plain::case_07_a_failed_step_beside_the_lost_one` |
| 8 | `word::case_08_the_wrapper_of_the_lost_attempt_still_runs` |
| 9 | `word::case_09_of_two_wrappers_that_live_the_first_in_the_file_is_named` |
| 10 | `word::case_10_a_lost_attempt_without_a_process` |
| 11 | `word::case_11_a_an_error_of_the_question_goes_on`, `word::case_11_b_a_wrapper_that_lives_after_an_error_of_the_question` |
| 12 | `word::case_12_a_step_that_was_written_back_is_not_asked_about_again` |
| 13 | `word::case_13_a_lost_entry_is_left_to_the_run_task` |
| 14 | `refused::case_14_a_a_run_that_runs`, `refused::case_14_b_a_run_that_is_queued`, `refused::case_14_c_a_run_that_reads_running_on_disk` |
| 15 | `refused::case_15_a_a_run_that_succeeded`, `refused::case_15_b_a_run_that_failed`, `refused::case_15_c_a_run_that_was_cancelled` |
| 16 | `refused::case_16_a_a_run_that_is_not_known`, `refused::case_16_b_a_marker_that_a_creation_left` |
| 17 | `refused::case_17_during_the_attention_close` |
| 18 | `refused::case_18_while_another_step_still_runs` |
| 19 | `refused::case_19_a_a_finished_run_that_kept_its_marker`, `refused::case_19_b_a_resting_run_whose_state_was_replaced_by_a_finished_one` |
| 20 | `refused::case_20_a_a_run_that_needs_attention_and_has_no_marker`, `refused::case_20_b_the_cancel_request_comes_before_the_marker` |
| 21 | `refused::case_21_a_space_that_is_not_configured` |
| 22 | `refused::case_22_a_a_run_without_its_context_and_then_without_its_run_state`, `refused::case_22_b_a_run_state_that_does_not_read`, `refused::case_22_c_a_workflow_copy_that_does_not_pass_the_check`, `refused::case_22_d_a_step_state_that_cannot_be_taken_up`, `refused::case_22_e_a_step_state_that_does_not_read` |
| 23 | `refused::case_23_a_run_that_rested_rests_again_after_a_refusal` |
| 24 | `refused::case_24_the_store_refuses_the_write_of_the_run_state` |
| 25 | `refused::case_25_the_store_refuses_the_write_of_a_step_state` |
| 26 | `cancel::case_26_a_cancel_request_that_was_found_on_disk` |
| 27 | `cancel::case_27_a_run_that_is_being_cancelled` |
| 28 | `cancel::case_28_a_cancel_before_the_step_of_the_resume_starts` |
| 29 | `cancel::case_29_a_cancel_while_the_new_attempt_runs` |
| 30 | `cancel::case_30_a_second_resume` |
| 31 | `cancel::case_31_a_second_loss_and_a_second_resume` |
| 32 | `died::case_32_before_the_write_of_the_run_state` |
| 33 | `died::case_33_after_the_write_of_the_run_state` |
| 34 | `died::case_34_a_an_entry_that_ran_after_the_resume_is_not_due`, `died::case_34_b_an_entry_that_has_not_run_after_the_resume_is_due`, `died::case_34_c_the_count_is_not_applied_to_always`, `died::case_34_d_the_attention_close_of_an_adoption_after_a_resume`, `died::case_34_e_nothing_is_due_in_that_attention_close` |
| 35 | `hooks::case_35_on_failure_runs_once_more_in_the_finish_close` |
| 36 | `hooks::case_36_a_second_attention_close_and_a_third_attempt` |
| 37 | `hooks::case_37_a_resumed_run_that_succeeds` |
| 38 | `hooks::case_38_two_entries_in_their_order_and_one_of_them_fails` |
| 39 | `hooks::case_39_the_cancel_close_of_a_resumed_run` |
| 40 | `notify::case_40_a_resumed_run_that_succeeds_sends_recovered` |
| 41 | `notify::case_41_a_a_resumed_run_that_fails_says_nothing`, `notify::case_41_b_a_resumed_run_that_needs_attention_again_says_nothing` |
| 42 | `notify::case_42_a_later_run_that_succeeded_keeps_recovered_back`, `notify::case_42_a_later_run_that_failed_keeps_recovered_back`, `notify::case_42_a_later_run_that_needs_attention_keeps_recovered_back` |
| 43 | `notify::case_43_a_later_run_that_was_cancelled_is_passed_over`, `notify::case_43_a_later_run_that_is_queued_is_passed_over`, `notify::case_43_a_later_run_that_runs_is_passed_over` |
| 44 | `notify::case_44_a_the_look_ahead_reaches_the_run_with_its_last_query`, `notify::case_44_b_nothing_fires_at_the_bound_of_the_look_ahead` |
| 45 | `notify::case_45_without_a_history` |
| 46 | `notify::case_46_a_a_run_that_never_notified_and_fails`, `notify::case_46_b_a_run_that_never_notified_and_succeeds` |
| 47 | `permits::case_47_the_new_attempt_asks_with_the_pool_of_its_step` |
| 48 | `permits::case_48_a_reused_step_is_left_alone` |
| 49 | `permits::case_49_a_the_link_of_a_reused_step_is_made_by_the_run_task`, `permits::case_49_b_a_link_to_a_folder_that_is_not_there` |
| 81 | `half_done::case_81_a_a_cancel_after_a_resume_of_an_attempt_without_a_process`, `half_done::case_81_b_a_cancel_after_a_resume_while_the_old_wrapper_lives_after_all` |
| 82 | `half_done::case_82_a_a_cancel_of_a_step_that_was_written_back_found_on_disk`, `half_done::case_82_b_a_cancel_of_a_run_at_rest_after_a_refused_write`, `half_done::case_82_c_a_cancel_between_two_step_writes_of_a_resume` |
| 83 | `half_done::case_83_a_the_status_comes_before_the_space`, `half_done::case_83_b_the_cancel_request_comes_before_the_space` |
| 84 | `half_done::case_84_an_open_attempt_of_on_failure_is_watched_to_its_end_and_counts` |
| 85 | `half_done::case_85_a_step_that_is_safe_to_restart_is_not_restarted_after_a_resume` |
| 86 | `half_done::case_86_a_run_that_rests_and_whose_run_state_is_gone` |
| 87 | `half_done::case_87_a_close_in_the_state_that_a_half_done_resume_left` |
| 88 | `notify::case_88_a_later_run_that_cannot_be_listed_is_passed_over` |

`engine_resume_real`: 2 tests for the 2 cases.

| Case | Test |
| --- | --- |
| 50 | `cases::case_50_a_wrapper_that_is_gone_and_the_new_attempt_with_a_real_wrapper` |
| 51 | `cases::case_51_a_wrapper_that_lives_refuses_and_its_late_result_is_not_read` |

The unit cases 52 to 63, the reading cases and the command cases are not the author's.

### The eight rulings of design review 2, and how the tests follow them

1. At the answer a test reads only the first events after the call, which are the writes of the call; everything later is awaited as an event first (`launched_again`, `Fixture::seen`, `end()`).
2. `ask`, `grant` and `drop` are compared only in the cases that name a gate.
3. “No new sleep” compares `Rig::sleeps` read where the case says and at the end (81, 82 (b)); in 82 (a) the count is zero for the whole case.
4. A count of questions is read at the moment that the case names. In 82 (c) the questions of P2 are read when the engine has looked and not at the end. Case 85 reads the questions of Q as 2 right after the answer of the second resume.
5. Case 87 compares the first launch of `on_failure.0` with `henv("on_failure.0", "needs_attention", "")`: `PERO_FAILED_STEP` is there with the empty text.
6. `Rig::ends_cancelled` is used in case 82 (a, b) and in the start of 15 (c), which is a run that was cancelled and never resumed. The cases 28, 29, 39 and 81 compare their lists themselves.
7. No test reads a log line, the text of an error, the answer `Gone` or a number of turns.
8. TX1: see above; nothing had to be built again.

### Beyond the case texts

For the design reviewer. The first item departs from a word of the fixture; the others are small additions or readings. Nothing else in the two targets asserts more than the words of its case, the words of the fixture of `test-cases.md` and the eight rulings.

1. **`active_runs` in the cases 42 (form `needs_attention`), 43 (forms `queued` and `running`) and 88.** “The run ends `success`” includes, by the fixture words, “`active_runs` is empty”. In these forms the later run that the case itself made is not finished, so its marker is there and the word cannot hold. The tests assert instead that `active_runs` holds that later run and no other (`kit::run_ends_beside`); every other part of “the run ends” is asserted as written. It rests on the fixture word for a later run (“created through the `FileStore` of the fixture … and then written once with the status X”) and on KL9 of the specification: “the store removes a marker only with the write of a finished state”. If the reviewer wants less, the smallest change is to leave `active_runs` out of these four tests.
2. **A process in the second attempt (cases 50 and 51).** “A process that is not that of the first” is asserted as two things: the second attempt has a process, and it differs from that of the first.
3. **The order of the queries in case 44 (a).** “Each next one with the address of the run that the query before found” is written out by the test as LOOK(None), LOOK(N(114)), …, LOOK(N(100)): the newest later run first, which is the order in which the file store of the fixture answered the queries LOOK in the runs against the stand-in. The test writes the addresses out and does not read them from the answers of the history, so a store that listed in another order would make the test wrong and not the engine.
4. **States of the fixture that a test asserts before its action.** `active_runs` is `[RID]` before the call in 16 (b) and 19 (a), and empty before `run.json` is replaced in 20; they show that the seeding made the state that the case names and say nothing about `resume`.
5. **Events that are awaited to keep an order.** Case 47 awaits `b success` and then `c success` before the next end, so that the two ends are recorded in the order of the case. The cases 13 and 27 await “the engine has looked” (`Rig::looked`, `Rig::looked_and_settled`) where the text says “one sleep is pending, the watch of the entry” and “the run task of the cancel waits for Q”. An engine that never gets there ends the test through the watchdog.
6. **Whole documents where the case says “as it was” or “unchanged”.** Case 1 compares the first write with LOST(a) changed in `status` and `retry_at` only (WR1: “everything else unchanged”); case 2 (b) compares the whole stored run state with `run_state(running, None)` with the requests `[RSM(100)]`, as the text of case 1 does (WR2: “Nothing else of it changes”); case 15 compares the stored run state and every stored step state before and after; case 51 compares the stored `a` and the stored run state with what was seeded; the cases 48, 49 (b) and 87 compare the stored step with the seeded state.
7. **Refused writes (cases 24 and 25).** “The refused `run running`” and “the refused `b waiting_for_retry`” are asserted through the flag of the event: in case 24 the list of the whole case has one refused event and it is the last; in case 25 the flags of the two events are not refused, refused.
8. **“No question was asked” in case 23** is asserted as: the launcher was asked no question in the whole case up to that point (`all_questions()` is 0).
9. **Times that a case does not give** are chosen by the test and compared nowhere: the resume of case 15 at T0 + 50 s; the ends of `a`, `b` and `c` in the cases 8, 10, 11, 12, 23, 24, 25, 31, 32, 33 and 86 and of the entries in case 34, each a second after the one before.

### The stand-in

A scratch copy of the tree at f15f722 in `target/acc-208/copy/` (git-ignored), with its own build folder `target/acc-208/build/`. In it, in `crates/pero-engine/src/`: `ResumeError` in `error.rs`; a new `resume.rs` with `Engine::resume` in the order of RE6; `run.rs`, `run/close.rs` and `notify.rs` changed for the count of HF2, the look ahead of NT5, the restart rule after a resume and D14. To write it, and to place the faults, the author read merged engine code in that copy (`run.rs`, `run/close.rs`, `notify.rs`, `adopt.rs`, `lib.rs`); that code is of merged tasks, not of this one. Each fault is a switch in the stand-in that one environment variable turns on, so one build serves all fault runs and only one fault is on in a run.

### What was run

On the Mac (macOS, `rustc 1.101.0`), in the scratch copy, every command with `--offline` and under `timeout`, its output in `target/acc-208/logs/`:

| What | Result |
| --- | --- |
| `ops_wire_prune case_67` alone, first | 1 passed |
| `cargo test -p pero-engine --lib` with the stand-in | 166 passed |
| `engine_resume`, no fault | 86 passed, 0 failed, no warning; the same after every change of the stand-in and after the last change of the tests |
| The frozen in-process engine targets against the stand-in | `engine_core` 72, `engine_retries` 27, `engine_hooks` 64, `engine_adopt` 116, `engine_cancel` 109, `engine_check` 48, `engine_notice` 56, `engine_rerun` 75: all pass, the numbers of main |
| `engine_resume_real`, after all of the above was green, as its own command under `timeout 600`, not interrupted, no fault | 2 passed; `pgrep -fl "pero wrapper"` found nothing afterwards |
| Each of the two real-wrapper cases alone, the same way | 1 passed each; no `pero wrapper` afterwards |
| `cargo clippy -p pero-acceptance --all-targets` (without `-D warnings`, because the stand-in itself has three warnings in its `resume.rs`) | no warning in the acceptance crate, the two new targets included |

The first run of `engine_resume_real` took 4.8 s and case 50 alone 3.5 s, which is long for two commands that end at once. A timed run of case 50 in the scratch copy (prints added there only, and taken out again) took 0.7 s, of which 0.6 s were the start and the end of the wrapper with the command `true` and 0.05 s the resume with its new attempt. So the time is the first start of a freshly built `pero` binary and not a wait of the test or of the stand-in.

On Linux, one container (`docker run --rm --init --name pero-linux-acc-208` under `timeout 3300`, image `ubuntu:26.04`, kernel `7.0.12-linuxkit` aarch64, 12 processors, `rustc 1.101.0`): the scratch copy read-only at `/src`, `pero-linux-cargo` at `/cargo`, `pero-linux-target-137` at `/tgt` with the build in `/tgt/u208a/t`, `--tmpfs /t:exec,mode=1777` for the home and the temporary folders. None of `--privileged`, host network, `--cap-add`, `--security-opt`, `mount`, `unshare`; no new volume. Root in the container installed `ca-certificates`, `build-essential`, `procps` and `tzdata` and made the user `tester` (1001); everything else ran as that user with `--locked --offline`, each command under `timeout`, a real-wrapper target as its own command under `timeout 600`. No fault was seeded there. The scripts are `target/acc-208/linux/root.sh` and `user.sh`, the output is in `target/acc-208/linux/out/`. Disk before it: 79 GiB free.

| What, in this order | Result |
| --- | --- |
| `ops_wire_prune case_67` alone | 1 passed |
| `cargo test -p pero-engine --lib` | 166 passed |
| `engine_resume` | 86 passed, 0 failed |
| The frozen in-process engine targets | `engine_adopt` 116, `engine_cancel` 109, `engine_check` 48, `engine_core` 72, `engine_hooks` 64, `engine_notice` 56, `engine_rerun` 75, `engine_retries` 27: all pass |
| `engine_resume_real` | 2 passed |
| The frozen real-wrapper engine targets, one command each | `engine_core_real` 8, `engine_retries_real` 2, `engine_hooks_real` 3, `engine_adopt_real` 3, `engine_cancel_real` 3, `engine_notice_real` 2, `engine_rerun_real` 1: all pass |
| `pgrep -fl "pero wrapper"` at the end; `ls -d` of `.pero` in the home of the tester | nothing found; no such folder |
| `cargo clean` of `/tgt/u208a/t` | exit code 0; `/tgt/u208a` is empty |

`cargo fmt -p pero-acceptance` in the worktree leaves the new files as committed and changes no frozen file. The test folders of the worktree and of the scratch copy were compared with `diff -r` after the last run: no difference. `ls -d ~/.pero` at the start and at the end: no such folder.

### Faults

Seeded one at a time in the stand-in, against `engine_resume` only; no fault ran against a real-wrapper target. A gross fault first: **G0**, `resume` answers `NotFound` at once: 76 of the 86 tests fail; the 10 that pass make no call of `resume` (33, 34 (a) to (e), 82 (a), 82 (c), 84) or expect `NotFound` (16 (a)).

| Fault of section O | Tests that failed |
| --- | --- |
| F1 | 1, 2 (a), 4, 8, 9, 11 (a, b), 12, 24, 25, 28, 30, 31, 81 (b), 82 (b), 85 |
| F2 | 9, 11 (b) |
| F3 | 9 |
| F4 | 11 (a), 11 (b) |
| F5 | 27 tests, with 4 and 25 |
| F6 | 27 tests, with 1 and 28 |
| F7 | 1, 4, 6, 24, 31 |
| F8 | 17 tests, with 1, 3 and 47 |
| F9 | 8, 23, 24, 82 (b), 86 |
| F10 | 8, 23, 24, 82 (b), 86 |
| F11 | 20 (b), 26, 27, 83 (b) |
| F12, in a narrower form: a run that is driven and needs attention is answered `NotWaiting` in place of `NotAtRest`; the run is not resumed and no request is recorded | 17, 18 |
| F13 | 13, 34 (b), 34 (d), 35, 36, 38, 87 |
| F14 | 34 (c), 41 (a), 41 (b) |
| F15 | 40, 42 (all), 43 (all), 44 (a, b), 45, 46 (a, b), 88; not 41 (a), because the stand-in applies 203 CT3 before it would look back, and 41 (a) fails under F14 |
| F16 | 40, 42 (all), 43 (all), 44 (a, b), 46 (b), 88 |
| F17 | 43 (all), 44 (a, b) |
| F18, both halves (fires at the bound; no bound) | 44 (b) each |
| F20 | 19 (a), 19 (b), 83 (a) |
| F21 | 15 (a, b, c), 20 (b), 27 |
| F22 | 22 (d) |
| F23, first half (the status stays `needs_attention`) | 54 tests, with 1 |
| F23, second half (`running` without the request) | 35 tests, with 1 |
| F24 (the request names who started the run) | 18 tests, with 1 |
| F25 | 9 |
| F26, as “the lost entry is written by the call” | 13 |
| F27, as “a run that is driven and runs is answered `NotAtRest`” in place of `NotWaiting` | 14 (a), 14 (b), 27, 30 |
| F28 (the call awaits a run permit) | 19 tests, with 2 (b) and 28 |
| F29 | 37 |
| F31 | 6, 31, 36, 85 |
| F32 | 5 |
| F33 | 12, 24, 25, 32, 87 |
| F34 | 48, 49 (b) |
| **F35** | 28, 81 (a), 81 (b), 82 (a), **82 (b)**, 82 (c). 82 (b) fails because the run does not end (“the watchdog of 60 seconds has passed while waiting for the end of the run”). The frozen `engine_cancel` under F35: 108 passed, 1 failed, its case 30, as the designer found |
| F36 | 83 (a), 83 (b) |
| F37, as “an attempt that was open when the run was taken up is never counted” | 84 |
| F38, as “the restart rule does not look at the attempts before the resume” | 85 |
| F39 | 22 (a), 86 |
| F40, first half (the close names the step that was written back) | 87 |
| F41, as “a page with an address that is not listed reads as a run that has spoken” | 88 |
| F42 | 49 (b) |

Every case that section O names for a fault that was seeded failed under it, but for 41 (a) under F15 (above).

Faults of the author, for the tests that no fault of section O reached:

| Fault | Tests that failed |
| --- | --- |
| X10: a lost attempt without a process refuses | 10, 81 (a) |
| X14: a run that reads `running` on disk and is not in the list is resumed | 14 (c) |
| X16a: no run state and no marker is answered `NotActive` | 16 (a) |
| X16b: a marker that a creation left is answered `NoRunState` | 16 (b) |
| X20: the marker is not looked for | 20 (a) |
| X21: the space is not looked up | 21 |
| X21b: the place in the list of a run that was refused and was not held is never given up | 9, 14 (c), 16 (a), 19 (a), 21, 22 (a), 25 |
| X22: `Read` and `Workflow` are answered `NoRunState` | 22 (b), 22 (c), 22 (e), 23 |
| X33: the run task of a resumed run asks about the wrapper of a step that was written back | 33 and 16 others |
| X34a: an entry is due with at most R + 1 attempts | 34 (a), 34 (c), 34 (e), 84 |
| X39: `on_failure` runs in the cancel close of a resumed run | 39 |
| X49: no link of a reused step is made in a resumed run | 48, 49 (a), 49 (b) |

### Survivors, and what is asked of the developer

**No test survives:** each of the 86 fails under at least one fault other than G0. Two first seedings caught nothing and were made again, as the table says: F37 as “only ended attempts count” (in the stand-in the close decides after the watch has ended the open attempt) and F41 as “an empty page with a later `next` reads as spoken”.

Not seeded, because the stand-in cannot carry them:

- **F19** (the work is done in the call). It is the unit case 52, which is the developer's.
- **F30** (a refused call removes the marker). The store interface gives the engine no way to remove a marker but the write of a finished run state, and that write is F20, which the cases 19 (a), 19 (b) and 83 (a) caught. No fault was seeded that removes the marker of a run that is not finished, so no run shows that the assertions on `active_runs` after the refusals of the cases 9, 21, 22, 25, 26, 83 (b) and 86 fail for it. Asked of the developer: in the unit case 57 (“the calls of the store”), list every call of the store that a refused `resume` makes, for each refusal of RE6, so that a write or a removal shows there.
- **The second half of F40** (the adoption of a run in the state of GP1 starts the step). Case 32 compares the list after that adoption with `ask run`, `grant`, so it would fail; no run showed it. Asked of the developer: a unit test that an adoption of a `needs_attention` run with a step `waiting_for_retry` launches nothing.

Weak seedings, where the fault of section O was seeded in a narrower form than its words: F12, F26, F27 and F38, each as the table says.

### What was not run, and what nobody has shown

- The new targets were never built on the branch itself: they need `Engine::resume` and `ResumeError`.
- `scripts/check.sh` was not run: it cannot build the acceptance crate on the branch, for the same reason. In the scratch copy the two targets build without a warning of the compiler and of clippy; `-D warnings` was not used there, because of the stand-in.
- The real-wrapper cases ran against the stand-in without a fault only, so nothing shows that they fail for a wrong engine.
- Whether the tests are stable under load was not measured. Without a fault `engine_resume` ran six times on the Mac and once on Linux, 86 of 86 each time; `engine_resume_real` ran once whole and once case by case on the Mac and once on Linux.
- The stand-in is one reading of the specification by the author of the tests. Where the tests and the stand-in share a wrong reading, no run shows it.

### Left on disk

Under `target/acc-208/` of the worktree, git-ignored, and not removable without `rm`: `copy/` (the scratch copy with the stand-in), `tree.tar` (the export it was made from), `logs/` (the output of every run), `linux/` (the two scripts of the container and `out/`). The build folder `target/acc-208/build/` was removed with `cargo clean` (22 480 files, 4.1 GiB). In the build volume `pero-linux-target-137` the folder `u208a` was emptied with `cargo clean` inside the container; the empty folder remains. No container of this step is left (`docker run --rm`).

### Slips and refused commands

No command was refused by the permission check. Slips: a few `grep` calls named a file that is not there and were run again with the right path; two faults were first seeded in a form that could not fire (above).

## Design, iteration 2

After `design-review-1.md` (changes requested: one P2, nine P3). The task branch was updated first: `git fetch origin` and an ordinary merge of `origin/main` (6495c0f, with 207), merge commit f7d5745, with no conflict.

### Every finding of design review 1, and where it is answered

| Finding | How it is resolved | In `spec.md` | In `test-cases.md` |
| --- | --- | --- | --- |
| **F1 (P2):** a resume makes an uncertain loss count as certain; a later cancel neither stops nor waits for the old attempt; the design did not say so and no case pinned it | Resolution (a) of the review is taken: the behaviour stays and is stated, pinned and put before the person. It does not contradict the concept (“on the caller’s responsibility”); resolution (b) is weighed and left as a task of its own | D14 and “D14, weighed”; WD7; RC9; the parenthesis of WD4; RC2 (pointer); the new row of table 6.1 and the gaps of table 6.3; section 9, the rows for 200 C7, 200 C8, 204 HO2 and ST2.3, 204 RS4; KL15, with the form of GP1 and WR5 in which no request names anybody; A2 and A5 (section 15, and `docs/open-questions.md` with the plain words for an operator and choice (e)); section 1, out of scope; section 7, “The cancel path is not touched” | Cases 81 (a, b) and 82 (a, b, c), with exact lists; two assertions added to case 28; fault F35, which the designer seeded; the sentence added to the reading case 73; section N, the rows WD7 and RC9 |
| **P3-1:** WD3 omits that a loss by the time rule can answer `Ok(true)` now | Taken in | WD3; the first row of table 6.1 | Section N, row WD3 (cases 51 and 9) |
| **P3-2:** the row of 304 must say that the stub of 159 records a resume of a run with a cancel request | Taken in, with the reviewer's text | Section 4.5, last paragraph; section 9, the row for 159 RE4; section 10, the row of 304 | |
| **P3-3:** the task of words in the contracts is needed, not optional | Taken in | Section 4.5; section 9, the row for 013; section 10 (the new row and “needed, not optional”); A11 | |
| **P3-4:** what `PERO_FAILED_STEP` and `run_show` show in the state of GP1 and WR5 | Taken in, and that it takes two faults for a command to be told so | GP5; table 6.3; section 9, the row for 202 CV2 | Case 87; fault F40 |
| **P3-5:** R should say resume requests | Taken in | The words at the top (R); HF1 | |
| **P3-6:** NT5 is silent on pages that are cut and on addresses that are not listed | Taken in: both are read as the look-back reads them; the consequence is a known limit | The last paragraph of NT5; KL16 | Case 88 (an address that is not listed); the forms added to the unit case 60 (a cut page, an unlisted address); fault F41 |
| **P3-7:** KL3 and KL4 should name the shared output folder | Taken in | KL3, KL4 | |
| **P3-8:** say in RE7 that the permit is dropped while the marker of a finished run stays | Taken in | RE7; KL9; A8 | Case 19 (b), unchanged, already expects it |
| **P3-9 (i):** no case for the order of RE6, steps 3 and 4 before 6 | Taken in | | Case 83; fault F36 |
| **P3-9 (ii):** no case for an open attempt of `on_failure` that an adoption finds | Taken in | | Case 84; fault F37 |
| **P3-9 (iii):** no case for UP5 on a resumed step that is safe to restart | Taken in | | Case 85; fault F38 |
| **P3-9 (iv):** RE7 `NotFound` for a resting run has no case | Taken in, in another form than asked: see “Not taken in as asked” | RE7 (for which store the branch is there) | Case 86 (the answer that the file store gives, `NoRunState`); the form added to the unit case 58 (`NotFound`, with a bench store); fault F39 |
| **The note on point 3:** the design never records through `held::Shared`, although the row of the board expected it | Said in so many words | RC8; section 7, “`resume.rs` never records through `held::Shared`” | The sentence added to the reading case 66 |
| **The rows for the board** | The reviewer's texts, word for word: 304, 211, 212, the new `0NN-contracts-run-resume-words` (needed) and the new `2NN-engine-cancel-dropped-call` (backlog); the note on a resume of a driven run | Section 10 | |
| **207 is merged** | Section 8 is brought in line with the merged code, and the statements that said “before this task is developed” are changed | Section 8 (new title, “207, which is merged”); section 2; RN2; section 16 | Case 49, forms (a) and (b); the header; the reading case 74 |
| **“What nobody has verified”** | Case 49 and RN2 ran on the tree with 207, and so did every probe of design 1; what is still open is listed below and in section 16 | Sections 7 and 16 | |

### Not taken in as asked

- **Resolution (b) of F1** (the cancel settles a step that a resume wrote back) is not taken. It changes the run task of 204 and its frozen case 30; the seeded fault F35 showed that case failing. It is choice (e) of A2 for the person, and a task of its own if the person asks for it.
- **P3-9 (iv).** The review asked for a case of RE7 `NotFound` for a resting run, “reachable only by removing files”. The probe showed that it is not reachable so: the file store answers `Owned` for a run that its value holds, without a look at the files, so a resting run whose `run.json` is removed answers `NoRunState` and rests again. RE7 now says that, case 86 pins it, and the `NotFound` branch has a unit case with a store of the bench that loses a run (58).
- **P3-6, a page that was cut,** has a unit form only (60). An acceptance case would need more than thirty runs of a workflow whose state does not read.
- **No log line was added for D14.** The review did not ask for one, and the cancel path is not touched.

### Numbers

No statement and no case of iteration 1 has a new number. New: the decision D14; the statements WD7, GP5 and RC9; the limits KL15 and KL16; the acceptance cases 81 to 88 (section P of `test-cases.md`); the faults F35 to F42. Changed in place: case 28 (two assertions), case 49 (a second form), the unit cases 58 and 60 (forms), the reading cases 66 and 73 (one sentence each). “F1” is a finding in the review and a fault in list O of the test cases; the test cases say “F1 of design review 1” where they mean the finding.

### What ran in design 2

Everything ran in a scratch copy of the task branch at f7d5745 (main at 6495c0f, with 207): the tracked files, taken out of an archive into `target/design2-208/copy/`, with a build folder of its own, `target/design2-208/build/`, through `CARGO_TARGET_DIR`. Every cargo command had `--locked --offline`, ran in the background under a time limit of ten minutes, one at a time, and was awaited by its notification. On macOS only. In the test process only: no real wrapper was started, and the one fault was seeded against in-process targets. No cargo command ran in the crates of the worktree or in the main checkout. The `pero` binary was never started by hand. The scratch of the reviewer under `target/dr1-208/` was not read.

| What | Result |
| --- | --- |
| `ls -d ~/.pero` at the start and at the end | nothing found, both times |
| `df -h /System/Volumes/Data` before the first build | 89 GiB free |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked --offline`, alone, before any other run of the acceptance crate on that tree | 1 passed |
| The third probe target, `probe_resume3`, first run (11 cases) | 9 passed, 2 failed. Both were faults of the probe: one counted the sleeps from before the resume, and the wait of the take-up of the step that was written back is such a sleep; one read a launch through a helper of the frozen kit that is for a key that was launched once |
| `probe_resume3`, after the two corrections (11 cases), then with a case for a process that lives after all (12), then with a case for one step written back and one still lost and more assertions for case 49 (b) (13) | 11, 12 and 13 passed |
| `cargo test -p pero-engine --lib` against the prototype, with the 4 unit probes | 170 passed: the 166 of main and the 4 probes |
| The two probe targets of design 1 and the eight frozen in-process engine targets, in one command, first run | did not compile: one line of `probe_resume` matched `StepAlive` in the shape of the prototype of design 1 |
| The same after that line was changed: `probe_resume` (21), `probe_resume2` (25), `engine_core` (72), `engine_retries` (27), `engine_hooks` (64), `engine_adopt` (116), `engine_check` (48), `engine_cancel` (109), `engine_notice` (56), `engine_rerun` (75) | all passed: 46 probes and 567 frozen tests, no frozen file changed |
| The seeded fault F35 (in the scratch `run.rs`, `Driver::is_unsettled` also for the status `waiting_for_retry`): `probe_resume3`, `engine_cancel`, `probe_resume`, `probe_resume2` | `probe_resume3` (its 11 cases of that moment): `q1` (case 81 a) and `q2` (case 82, which ends at its form (a)) failed, each by the watchdog while it waited for the end of the run, and 9 passed; `engine_cancel`: case 30 failed in the same way, 108 passed; `probe_resume` and `probe_resume2`: 46 passed, so no case of design 1 caught it |
| After the fault was taken out: `probe_resume3` and `engine_cancel` | 12 and 109 passed |
| `cargo clean` with the scratch build folder | 16 023 files removed, 3.2 GiB |
| The fault F35 once more, after a new build, against the whole of `probe_resume3` (13 cases), because the probes of 81 (b) and 82 (c) were written after the first fault run | 4 failed, 9 passed: `q1` (81 a), `q1c` (81 b) and `q2` (82, at its form (a)) by the watchdog while they waited for the end of the run; `q2b` (82 c) on its stop requests, which were `request_stop P1` and `request_stop P2`. The form 82 (b) stands behind (a) in one probe and did not run against the fault. The fault was taken out of the scratch file again |
| `cargo clean` with the scratch build folder, a second time | 6 539 files removed, 1.3 GiB; the build folder is gone |

The prototype of design 2 is that of design 1, carried to the tree with 207, with `StepAlive { run, step: StepId }` as the specification has it. It still writes no log line and never answers `Gone`.

Which probe of `probe_resume3` ran which case (its start and the expectations that `test-cases.md` gives; the lists of events, the answers and the counts of questions, stop requests, sleeps and history queries of those cases were taken from what the probe printed or asserted):

| Cases | Probe |
| --- | --- |
| 81 (a) | `q1`; the contrast without a resume, `q1b` |
| 81 (b), and the assertions added to case 28 | `q1c` |
| 82 (a) and (b), and the contrast with the step still `lost` | `q2` |
| 82 (c) | `q2b` |
| 83 | `q4` |
| 84 | `q5` |
| 85 | `q6` |
| 86 | `q7` |
| 87 | `q8` |
| 88 | `q9` |
| 49 (a), also for a run that was adopted first; 49 (b) | `q3`, `q3b` |

### Where the probe of design 2 corrected what was written or read

- The wait of the take-up of a step that was written back is a sleep of the clock although its moment has passed. A case counts the sleeps from after the resume has been taken up (the fixture words of `test-cases.md`).
- An adoption makes the links of a rerun already. “Nothing stands at `OUT(RID, a)` before the call” holds for a run that is resumed from disk, which is what case 49 (a) is.
- With the file store a resting run is never answered `NotFound` (RE7, case 86).
- No case of design 1 failed under the fault F35: the cancel of case 28 meets a process that is gone, so the lists are the same with and without the settling. Case 28 now also asserts the stop requests and the questions.

### What was only read in design 2, and what was not run

- **Read:** `design-review-1.md` in full; of the merged 207, `run.rs` (`Driver::run`, `link_reused`, the check at a start), `error.rs` (`RerunError`), `lib.rs`, and the names of the functions of `attempt.rs`; of 204, the statements ST2, MK1, HO1 to HO3, RS4 and HK11, ruling 1 of its code review 1, and `Driver::is_unsettled`; 200 C7 and C8; 202 CV2 and HS3 to HS6; `notify.rs`; of `pero-state`, the page of the run list (`cut`, `unlisted`, the number of addresses that one call examines) and `take_run` of the file store; 159 RE1 to RE5, M2 and M10.
- **Searched only:** the specifications of 205 and 206, for a resume; neither names one. `rerun.rs` and `engine.rs` of 207, for the names that section 8 cites.
- **Not built in the prototype:** the log lines; `Gone`; an error of the history, a page that was cut and a row of unlisted addresses at the look ahead; the unit cases 53 (second form) and 55 to 63 as they are written.
- **Not run:** the two cases with a real wrapper (50 and 51) and TX1, of which nothing was prototyped; anything on Linux; `cargo clippy` and `cargo fmt` on the prototype; the whole acceptance crate; the targets with a real wrapper; `scripts/check.sh`; the faults F36 to F42.
- **Still verified by the designer's prototype alone:** the rule of the failure hook with R (HF2 to HF6) and the look ahead (NT3 to NT6). The reviewer of design 1 read them and did not run them.
- **Not read:** `docs/later.md`; the scratch of the reviewer.

### How the scratch was made, and slips

- The copy was made with `git archive` of the head of the task branch into `target/design2-208/tree.tar` and `tar -xf` into `target/design2-208/copy/`. The files of the prototype and the two probe targets of design 1 were carried over from `target/design1-208/copy/` with `cp`, and then changed with the file tools. `target/design2-208/base/` holds the engine sources of the tree of design 1, taken out of its archive for a comparison. Every new file and every change of a scratch file was made with the file tools; no content was written with a shell redirect. The output of the commands went to log files by a redirect.
- The logs were searched with `grep` through the shell, as in design 1, and read with the file tool where more than the result lines was needed.
- One slip: while the last run was under way, a waiting command with a shell loop and a sleep was started in the background, against the rules for commands (no shell loop, wait by the notification). It was stopped at once by its task id; it had touched nothing but read a log. The run itself was awaited by its notification.
- No command was refused.

### Left on disk by design 2

All of it under the git-ignored `target/` of the task worktree, beside what design 1 left (below); nothing of it can be removed without `rm`:

- `target/design2-208/copy/`: the scratch copy with the prototype and the three probe targets.
- `target/design2-208/base/`: engine sources of the tree of design 1.
- `target/design2-208/tree.tar`: the archive from which the copy was made.
- `target/design2-208/logs/`: ten logs of the runs above.

The scratch build folder was emptied with `cargo clean`, twice, and no longer exists. No process of this session is left: every run ended by itself, and the one waiting command of the slip above was stopped by its task id.

## Design, iteration 1

### What was written

- `tasks/208-engine-resume/spec.md` and `tasks/208-engine-resume/test-cases.md`.
- The section `## 208-engine-resume` at the end of `docs/open-questions.md`, with the assumptions A1 to A13; A1 to A4 are for the person.
- This file.

No product code, no test and no contract was changed. Nothing under `crates/` or `tests/` of the worktree was touched.

### What ran

Everything ran in a scratch copy of the task branch (main at a2f0d1e, without 207): the tracked files, taken out of an archive into `target/design1-208/copy/`, with a build folder of its own, `target/design1-208/build/`, through `CARGO_TARGET_DIR`. Every cargo command had `--locked --offline`, ran in the background under a time limit, and was awaited by its notification. On macOS only. In the test process only: no real wrapper was started by a probe, and no fault was seeded against a target with a real wrapper. No cargo command ran in the crates of the worktree or in the main checkout. The `pero` binary was never started by hand.

| What | Result |
| --- | --- |
| `ls -d ~/.pero` at the start and at the end | nothing found, both times |
| `df -h /System/Volumes/Data` | 127 GiB free at the start, 117 GiB before the first build |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked`, alone, before any other run of the acceptance crate on that tree | 1 passed |
| The probe target `probe_resume` (21 cases) against the prototype | 21 passed, after one case of the probe was corrected (below) |
| The probe target `probe_resume2` (25 cases) against the prototype | 25 passed: 21 in one run of the whole target together with `probe_resume`, the last 4 (added afterwards) in a run by their names. Two cases were corrected before (below) |
| 4 unit probes on the bench of the crate (`resume_probe`) | 4 passed, after one compile error of the probe was fixed |
| The seven frozen in-process engine targets against the prototype: `engine_core` (72), `engine_retries` (27), `engine_hooks` (64), `engine_adopt` (116), `engine_check` (48), `engine_cancel` (109), `engine_notice` (56) | 492 passed, no file of them changed |
| `cargo test -p pero-engine --lib` against the prototype, without the unit probes | 146 passed, as on main |
| `cargo clean` with the scratch build folder | 14 273 files removed, 2.9 GiB; the build folder is gone |

The prototype: `resume.rs` with the call in a task of its own, the loop over the four places of a run in the list and the take-up in the order of RE6; `ResumeError`; R in the run task with the rule of HF2; the branch of NT3 to NT5 in the close; the look ahead in `notify.rs`. It differs from the specification in one place: its `StepAlive` carries a `StepKey` and the number of the attempt, where the specification has a `StepId`. It writes no log line and never answers `Gone`.

Which probe ran which case of `test-cases.md` (its start and its main expectation; not every assertion of the case):

| Cases | Probe |
| --- | --- |
| 1 | `p1` |
| 2 | `p8`, `p45` |
| 3 | `p33` (a run that an adoption holds), `p40` (a clone) |
| 4 | `p10`, `p24` |
| 5 | `p12` |
| 6, 7 | `p27`, `p26` |
| 8 | `p2`, `p43` |
| 9, 10, 11 | `p10`, `p11`, `p30` |
| 12, 13 | `p39`, `p16` |
| 14 to 17 | `p6`, `p23` |
| 18 | `p29` |
| 19, 20 | `p14`, `p44`, `p42` |
| 21, 22 | `p23` |
| 23 | `p22` |
| 24, 25 | `p9`, `p24` |
| 26, 27 | `p6`, `p14`, `p42`, `u4` |
| 28, 29 | `p7`, `p28` |
| 30, 31 | `p40`, `u2`, `p4b`, `p41` |
| 32, 33 | `p3a`, `p3b` |
| 34 | `p4c`, `p37` |
| 35, 36 | `p4a`, `p4b`, `p32` |
| 37, 38, 39 | `p25`, `p36`, `p34` |
| 40, 41 | `p5a`, `p5b`, `p32` |
| 42, 43 | `p5c`, `p18`, `p20` |
| 44, 45, 46 | `p21`, `p19`, `p33` |
| 47 | `p31` |
| 48 | `p38` |
| 52, 53 (its first form), 54 | `u1`, `u2`, `u3` and `u4` |

Where a probe ran a case, the lists of events, the stored states, the answers and the counts of questions and of history queries that `test-cases.md` gives for it were taken from what the probe printed or asserted. What a case says beyond that, such as the bytes of the run context, was written from the specification and ran nowhere.

### Where the probe corrected the design

- The run task can act before `resume` answers. No statement says that nothing has happened at the answer (RE9), and a case asserts “at the answer” for the two writes of the call only (TC5).
- The steps that are ready ask the gate before the steps that were written back. No order is promised between the two groups (UP4).
- The seeding store removes the marker together with a finished state. Case 19 therefore seeds a running run and replaces `run.json`.
- The store removes a marker that a creation left by itself, in `take_run`. The engine removes no marker in `resume` (RE6.1, RE7).
- A workflow copy with other bytes than the context names is a read error of the store, not `Workflow`. `Workflow` needs a copy that has the hash and fails the check (RE6.8, case 22).
- Sixteen history queries take more turns of the runtime than `Fixture::settle` gives. A probe that counted turns ran into the watchdog; a case awaits the launch that it expects, or the end of the run when it expects none (TC5, the fixture words of `test-cases.md`).
- `StopError` and `StopRequest` are items of `pero_wrapper`, not of `pero_engine`. The launcher of case 11 names them from there.

### What was only read, and what was not run

- **207** is not on the task branch. Read through `git show task/207-engine-rerun-reuse:<path>`, without a checkout: its specification, its design review 2, its code review 1 (at eedabcf), and of its code the run task (`run.rs`: the links before the take-up in `Driver::run`, the check at a start). Its `rerun.rs`, `engine.rs`, `attempt.rs` and `error.rs` were not read; what the specification says of them is from the code review. Case 49 and RN2 lean on that code and ran nowhere. The prototype was not built on a tree with 207.
- **The two cases with a real wrapper** (50 and 51) were not prototyped. The two frozen kits that they take in were read: that `FileStore::new` over the data root of the sandbox and the public items of both kits are enough for the seeding of case 51 was read, not built.
- **Not built in the prototype:** `StepAlive` with a `StepId`; the log lines; `Gone`; an error of the history at the look ahead; the unit cases 53 (second form) and 55 to 63 as they are written.
- **Not run:** anything on Linux; `cargo clippy` and `cargo fmt` on the prototype; the whole acceptance crate; the targets with a real wrapper; `scripts/check.sh`.
- **Read:** the statements of the specifications of 200 to 204 that this task cites, section 9 of 203, the code review 1 of 204, design review 1 of 202 (F7) and code review 1 of 202 (finding 4), the code of `crates/pero-engine/src/` on main (`run.rs`, `held.rs`, `cancel.rs`, `adopt.rs`, `run/close.rs`, `engine.rs`, `error.rs`, `notice.rs`, `launch.rs`, `notify.rs`), the three frozen kits that the new target takes in, the contracts of the request, the run state and the answer, and the sections of the concept on runs that need attention, hooks and notifications.
- **Read in part only:** the design reviews 1 and 2 of 203 and of 204 (every place that names 208 or a resume, found by a search, and the rulings for the rows); the specifications of 205 and 206 (neither names a resume; 205 forbids a workflow with a `check` in the targets of this task, which TC9 keeps); `tasks/159-api-stub-run-changes/spec.md` (RE2, M2, M10); the test cases of 203 and of 207; the kits of `engine_hooks` and `engine_check`; the cases of `engine_cancel_real`.
- **Not read:** `docs/later.md`. No decision of this task touches a later feature.

### The notes of the main session on 207

The main session sent, during the design, what the code review of 207 found in the code as built. Each point was checked against the code review and the run task of 207 and is in the specification, section 8: the links of 207 LK1 in `Driver::run` directly before the take-up, also for the run task of a resumed run; the member `needs` of `Command`, which this task never sets because it builds no command; the check of 207 LK3 at every start, also of a resumed step (KL14); a `reused` state that is written once and never started (RN1, case 48); a run that needs attention as no base of a rerun (RN3); `create_run` as the one creation path, which this task does not use.

### Slips of this session

- Three probe cases were appended to a scratch file under `target/design1-208/copy/` with a shell redirect and not with the file tool. It was no file of the repository; every later change of that file was made with the file tool.
- Copies of files of the branch of 207 were written under `target/design1-208/read/` with `git show … > file`, and the logs were searched with `grep` through the shell.
- No command was refused. One search failed inside the search tool for the size of its pattern and was made again with a simpler one.

### Left on disk

All of it under the git-ignored `target/` of the task worktree; nothing of it can be removed without `rm`, so it stays for the main session's report:

- `target/design1-208/copy/`: the scratch copy with the prototype and the two probe targets.
- `target/design1-208/tree.tar`: the archive from which the copy was made, 34 MB.
- `target/design1-208/read/`: five files read from the branch of 207.
- `target/design1-208/logs/`: fifteen logs of the runs above.

The scratch build folder was emptied with `cargo clean` and no longer exists. No process of this session is left: every run ended by itself.
