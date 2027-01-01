# 202-engine-hooks-notify: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, and the section `## 202-engine-hooks-notify` of `docs/open-questions.md`. The branch was made from main `e354354`.

The section of `docs/open-questions.md` stands after the section of 201 and not at the end of the file. Main has gained one commit since the branch was made (152), which appends a section at the end of that file; a section in another place does not meet it when the branch is updated.

### What was decided, in short

- 202 keeps the whole close of a run: the three hooks and the notifications of a run. The notification without a run is proposed as `206-engine-notify-without-run` (section 12 of the specification); its decisions are fixed in section 9.
- The state before comes from the run history of 114 through a new type parameter of the engine, `H = NoHistory`, with `with_history`. Nothing new is written, and a restart changes nothing.
- The state store and the contracts lack nothing. `025-contracts-notify-order` is no dependency.
- One deviation from what an earlier task wrote: 200 (section 8) places the hook on entering needs attention before the write of the status. This design runs it after that write, when no attempt of the run runs any more (D6, assumption A6). The design reviewer may rule the other place.

### What was read

- `CLAUDE.md`; in `docs/concept.md` the parts on hooks, notifications, the step environment, the limits and the YAML format draft. `docs/later.md` was searched for hooks, notifications and the stalled notification and has no line on them.
- `tasks/200-engine-core/spec.md` with its design review 1 and its test cases; `tasks/201-engine-retries-check/spec.md` and the first part of its test cases.
- `tasks/101-workflow-validate/spec.md` (section 10), `tasks/110-state-runs/spec.md` (D9, W8, section 12), `tasks/114-state-history/spec.md` (section 12), `tasks/117-state-probe-files/spec.md`, `tasks/122-wrapper-grace-group/spec.md`, `tasks/134-config-sources/spec.md` (section 10), `tasks/220-preflight-layers/spec.md` (D7, K1).
- The specification of 231 on its branch, with `git show` (sections 3, 5 and 7).
- In the code of main: `crates/pero-engine/src/` (`run.rs`, `engine.rs`, `lib.rs`, `error.rs`, `launch.rs`, the unit test support), `crates/pero-state/src/history_store.rs`, `store.rs` and `error.rs`, the contract types of hooks, `notify`, the step key and the run list, and the two frozen support files `tests/acceptance/tests/engine_core/support.rs` and `tests/acceptance/tests/engine_core_real/support.rs`.

### What was run

Everything ran in a scratch copy, `target/design1-202/tree`, an export of the tracked files of main `e354354`, with the build folder `target/design1-202/build`. Nothing was built in the source tree of the worktree. The free space of the disk was read before every build (54 GB, 54 GB, 54 GB, 53 GB, and 72 GB before the last one).

The prototype in the copy: the engine with a fifth type parameter `H = NoHistory`, a field for the history and `with_history`; a module with `NoHistory`, `Health::of` and a look-back of the form of HS1 to HS4; and four unit test files. The close itself was not built.

| # | Command, in the scratch copy | Result |
| --- | --- | --- |
| 1 | `cargo check -p pero-engine --all-targets` | Passed: the engine with the fifth parameter and its own unit tests type-check |
| 2 | `cargo check -p pero-acceptance --test engine_core --test engine_retries` | Passed: the frozen targets type-check against that engine, unchanged |
| 3 | `cargo test -p pero-engine --lib` | 60 passed: the 59 unit tests of main and one prototype test (the look-back over a real `FileStore`, and the folder of an entry) |
| 4 | `cargo test -p pero-engine --lib texts202` | 2 passed: the workflow texts and the space files of the cases are read by `check_bytes` and by `Config::load` with `Spaces::load` |
| 5 | `cargo clean` | Removed 5175 files, 912.0 MiB |
| 6 | `cargo test -p pero-engine --lib`, after `test-cases.md` was written | 64 passed: as 3 and 4, with the texts of the cases as they are now (CHAINH and the changed REAL_HOOKS among them), and two more prototype tests: earlier runs seeded as TK5 says, and the bound of the look-back (case 26) |
| 7 | `cargo clean` | Removed 3600 files, 646.2 MiB |

What the prototype tests showed is in section 16 of the specification.

### What was only read, not run

- The close: no case of `test-cases.md` was run as a test.
- The frozen targets of 200 and 201 as tests against the prototype; they were type-checked.
- Every target with a real wrapper, and the `pero` binary: nothing of them was built or started.
- The `impl` block of section 9 of the specification, whose store also is a `CommandStore`.
- Linux: nothing ran there. No decision of this design rests on a difference between the systems, so no container was used.
- That the helpers of the frozen support files give the acceptance test author what TK3 and TK5 say (U6, U7 of the specification).

### A slip of this session

The first three shell commands of the session chained several read commands with `&&` and `;` behind a `cd`, which the rules of the launch allow only for one `cargo` command. They read files and made one scratch folder in the temporary folder of the session; they changed nothing in the repository. Every later command was a single command, and `cargo` ran only as `cd <scratch copy> && cargo …`.

### What stays on disk

Nothing of it is tracked; `target/` is ignored by git. It can only be removed with `rm`, so it stays for the person:

- `target/design1-202/tree/`: the scratch copy with the prototype, 29 MB.
- `target/design1-202/`: seven small files with the output of the commands above (`check-engine.txt`, `check-frozen.txt`, `test-engine-lib.txt`, `test-texts.txt`, `clean.txt`, `test-engine-lib-2.txt`, `clean-2.txt`).
- In the temporary folder of the session, outside the repository: a copy of the board and a copy of the specification of 231, both read-only reads.

The build folder `target/design1-202/build` was removed by `cargo clean`.

`~/.pero` did not exist at the start of the session and does not exist at its end. No `pero` process was started.

## Acceptance tests

Step 2a, written from the approved `spec.md` and `test-cases.md` before any product code of the task exists. The branch was first updated with main: the merge commit is `9ed1b00` (main was `d9a292e`), without a conflict.

### Files

Two new folders under `tests/acceptance/tests/`, fourteen files, and no other change under `tests/acceptance/`.

`tests/acceptance/Cargo.toml` is **not** changed. The manifest has no line per target: Cargo finds a target in every `tests/<name>/main.rs` of the crate, as it does for the targets of 200 and 201, and TK2 says the same. Both targets use only dependencies that the manifest already lists.

| File | Tests | Holds |
| --- | --- | --- |
| `tests/acceptance/tests/engine_hooks/main.rs` | 0 | The module list; takes in `../engine_core/support.rs` by path, unchanged |
| `tests/acceptance/tests/engine_hooks/kit.rs` | 0 | The helpers of this target (below) |
| `tests/acceptance/tests/engine_hooks/hooks.rs` | 6 | Cases 1, 2, 3, 4, 11 |
| `tests/acceptance/tests/engine_hooks/entries.rs` | 7 | Cases 5, 6, 7 |
| `tests/acceptance/tests/engine_hooks/gate.rs` | 3 | Cases 8, 10 |
| `tests/acceptance/tests/engine_hooks/broken.rs` | 5 | Cases 9, 14 |
| `tests/acceptance/tests/engine_hooks/attention.rs` | 5 | Cases 12, 13, 28 |
| `tests/acceptance/tests/engine_hooks/functions.rs` | 3 | Cases 15, 16, 17 |
| `tests/acceptance/tests/engine_hooks/notify.rs` | 18 | Cases 18, 19, 20, 24 |
| `tests/acceptance/tests/engine_hooks/defaults.rs` | 10 | Cases 21, 22, 23 |
| `tests/acceptance/tests/engine_hooks/history.rs` | 7 | Cases 25, 26, 27 |
| `tests/acceptance/tests/engine_hooks_real/main.rs` | 0 | The module list; takes in `../engine_core_real/support.rs` by path, unchanged |
| `tests/acceptance/tests/engine_hooks_real/kit.rs` | 0 | The helpers of this target (below) |
| `tests/acceptance/tests/engine_hooks_real/commands.rs` | 3 | Cases 29, 30, 31 |

`engine_hooks` has 64 tests for the cases 1 to 28; `engine_hooks_real` has 3 tests for the cases 29 to 31. The cases 32 to 48 are unit, reading and command cases and have no test here.

### The test of each case

`engine_hooks`:

| Case | Test |
| --- | --- |
| 1 | `hooks::case_01_a_run_that_succeeds_runs_on_success_then_always` |
| 2 | `hooks::case_02_a_run_that_fails_runs_on_failure_then_always_after_the_steps_are_marked`, `hooks::case_02_second_form_a_failed_run_does_not_run_on_success` |
| 3 | `hooks::case_03_entries_are_independent_and_keep_their_order` |
| 4 | `hooks::case_04_a_hook_that_fails_does_not_change_a_run_that_succeeded` |
| 5 | `entries::case_05_the_settings_of_an_entry` |
| 6 | `entries::case_06_row_1_no_working_directory`, `entries::case_06_row_2_the_provider_refuses`, `entries::case_06_row_3_a_reserved_secret_name`, `entries::case_06_row_4_the_launcher_refuses` |
| 7 | `entries::case_07_a_working_directory_below_the_source_of_the_workflow`, `entries::case_07_second_form_no_source_root` |
| 8 | `gate::case_08_the_gate_is_asked_for_every_entry_one_at_a_time` |
| 9 | `broken::case_09_row_1_the_first_state_of_an_entry_is_refused`, `broken::case_09_row_2_the_running_state_of_an_entry_is_refused`, `broken::case_09_row_3_the_end_of_an_entry_is_refused`, `broken::case_09_row_4_the_finished_state_is_refused` |
| 10 | `gate::case_10_nothing_to_close`, `gate::case_10_second_form_nothing_to_close_after_a_failure` |
| 11 | `hooks::case_11_the_hooks_wait_for_the_last_attempt_of_a_step_that_is_retried` |
| 12 | `attention::case_12_the_attention_close_waits_until_nothing_runs`, `attention::case_12_second_form_two_lost_steps_have_one_close` |
| 13 | `attention::case_13_the_failed_step_is_the_lost_one_and_the_gate_is_asked`, `attention::case_13_second_form_the_first_failed_step_when_none_is_lost` |
| 14 | `broken::case_14_a_run_that_needs_attention_and_is_broken_has_no_close` |
| 15 | `functions::case_15_the_decision_and_what_stands_beside_it` |
| 16 | `functions::case_16_notify_commands` |
| 17 | `functions::case_17_close_environment` |
| 18 | `notify::case_18_the_first_failure_notifies_after_the_hooks` |
| 19 | `notify::case_19_row_01_the_first_run_fails`, `…row_02_a_failure_after_a_success`, `…row_03_a_failure_after_a_failure`, `…row_04_a_failure_after_needs_attention`, `…row_05_a_success_after_a_failure`, `…row_06_a_success_after_needs_attention`, `…row_07_a_success_after_a_success`, `…row_08_the_first_run_succeeds`, `…row_09_a_failure_after_a_cancelled_run_after_a_failure`, `…row_10_a_success_after_a_cancelled_run_after_a_failure`, `…row_11_a_failure_after_a_cancelled_run_after_a_success`, `…row_12_a_success_after_a_running_run_after_a_failure`, `…row_13_a_success_after_a_queued_run_after_a_success`, `…row_14_a_failure_after_nothing_but_a_cancelled_run`, `…row_15_a_success_after_nothing_but_a_cancelled_run` |
| 20 | `notify::case_20_fail_fail_succeed_succeed_through_the_engine_alone` |
| 21 | `defaults::case_21_the_default_commands_of_the_space_extend_the_list`, `defaults::case_21_second_form_the_default_recovered_command_follows_that_of_the_workflow` |
| 22 | `defaults::case_22_row_1_replaced_a_failure_runs_the_command_of_the_workflow_alone`, `…row_2_replaced_a_recovery_runs_nothing_and_reads_nothing`, `…row_3_muted_a_failure`, `…row_4_muted_a_recovery`, `…row_5_a_workflow_without_the_block_gets_the_default_command`, `…row_6_a_workflow_without_the_block_that_succeeds_first` |
| 23 | `defaults::case_23_a_default_command_runs_in_the_space_of_the_run`, `defaults::case_23_second_form_no_source_root` |
| 24 | `notify::case_24_a_notification_command_that_fails` |
| 25 | `history::case_25_a_history_that_fails_reads_as_no_run_before_a_failure`, `history::case_25_second_form_a_history_that_fails_reports_no_recovery`, `history::case_25_third_form_without_a_history_every_failure_notifies`, `history::case_25_fourth_form_without_a_history_no_recovery_is_reported` |
| 26 | `history::case_26_the_look_back_has_a_bound`, `history::case_26_second_form_the_sixteenth_call_still_counts` |
| 27 | `history::case_27_the_history_is_read_after_the_hooks` |
| 28 | `attention::case_28_needs_attention_is_silenced_like_a_failure` |

`engine_hooks_real`:

| Case | Test |
| --- | --- |
| 29 | `commands::case_29_hooks_run_as_commands` |
| 30 | `commands::case_30_a_hook_that_fails_the_entry_after_it_and_a_masked_secret` |
| 31 | `commands::case_31_the_default_notification_of_a_space_fired_silenced_recovered` |

### The helpers

`engine_hooks/kit.rs`, all of it the target's own:

- **`EndLauncher`** (design review 1, F2). A launcher stand-in around the frozen `RecLauncher`: the inner launcher records `start K` and refuses by name as before, and the wrapper keeps every open attempt with its run id and the text of its key, so that a test can end the wait of any attempt of any run. The frozen helpers `Fixture::end`, `end_without` and `end_of` are not used in this target; `Bench::end`, `end_without` and `end_at` take their place and follow TK4: the result is written with one rename, the clock is set, the wait is ended. A wait always answers `Ok`, so CU1 and CU2 are not held here (they are the unit case that F12 names).
- **`RecHistory`** (TK6): a `HistoryStore` around the `FileStore` of the fixture that records every query and the `next` of every answer, and that can be told to fail its next call with `ListRunsError::NotAFolder`.
- **`Bench`**: the fixture of 200 with the launcher and the history above, the three engines (with the `FileStore` as history, with the recording history, without a history), `HENV(K, S, F)` built by hand from `ENV(a)` of 200, the earlier runs `P(s, X)` of TK5 (`create_run` and one `write_run_state`; nothing is written for `queued`), the later runs of cases 20 and 24, and `run_out`, which drives a run whose order of events the case does not fix: it ends every attempt that is awaited, one second later each, until the run ends.
- `sequence(&[…])` writes a list of events in which `*K` stands for the quartet of `K`.

`engine_hooks_real/kit.rs`: the engine of `Real` with the `FileStore` as its history, a start that awaits the run to its end, the readers of a state, a result and a log by the key of an entry, and `set_clocks`, which moves the clock file of the wrappers first and then the clock of the engine (F11), as the frozen `engine_retries_real/retries.rs` does.

### Where a test says more than the text of its case

- **Case 30.** The text asks that the log line of `on_failure.0` starts with `bad a ` and does not hold the value. An engine that never gives the secret to the command passes that: the line is then `bad a ` alone. The test also asks that something stands in the place of the value (the line is not `bad a` alone). It does not name the text of the mask.
- **Case 25, second form.** The test also asks that the history got exactly one query, as the first form does.
- **Case 31.** Both clocks are moved, the clock file first (F11).

Nothing else was added, and no case was left out or changed in meaning.

### What the tests need from the developer

Neither target compiles on the branch until the interface of section 4 of the specification exists. The names that the tests use: `Engine::with_history`, the fifth type parameter of `Engine` with the default `NoHistory`, `NoHistory` as a `HistoryStore`, `Health` and `Health::of`, `NotifyEvent` and `NotifyEvent::list`, `notify_event`, `notify_commands`, `NOTIFY_LOOK_BACK`, `close_environment`, and `RunError::Unsettled { run, step }` with its text (case 15). Until then `scripts/check.sh` is red on the branch, as it was for 200 and 201 at this step.

A test that fails because the engine does not go on ends at the watchdog of the harness, after 60 seconds; a run of the target with such a fault takes one or two minutes and not seconds.

### What was verified

The tests were written from the specification first. A stand-in of the design was then built in a scratch copy of the tree, `target/acc-202/tree/` (an export of `9ed1b00`; only `crates/pero-engine/src/` differs), by a fork of this session, from the specification; the stand-in was read by this session only afterwards, to place the faults. Nothing of it is tracked.

- **macOS, the stand-in without a fault:** `engine_hooks` 64 passed, `engine_hooks_real` 3 passed. `cargo clippy -p pero-acceptance --test engine_hooks --test engine_hooks_real -- -D warnings` is clean, and `cargo fmt --all` changes nothing.
- **Linux, the stand-in without a fault:** one container `pero-linux-acc-202` (`docker run --rm --init`, `ubuntu:26.04`, kernel `7.0.12-linuxkit aarch64`, `rustc 1.101.0`), the scratch copy read-only at `/src`, the tests as the user `tester`, under `timeout`, with `--locked --offline`: `engine_hooks` 64 passed, `engine_hooks_real` 3 passed. No `pero` process was left.
- **The frozen targets of 200 and 201** pass against the stand-in unchanged (`engine_core` 72, `engine_retries` 27), so the interface of this task can be added without touching them.
- After every run with a real wrapper on the Mac, no `pero wrapper` process was left.

### Faults

The stand-in got a switch that turns on one fault by name, and each target was run once per fault. 108 faults were seeded for `engine_hooks`: **102 are caught, 6 survive.** Every one of the 64 tests fails under at least one fault, and every test fails under a fault that breaks the decision its case holds.

| Decisions | Faults | Caught |
| --- | --- | --- |
| The order and the lists of a close (CL1, CL3, CL9, NF6, NF7) | `always` before the hook of the verdict; both hooks in a failed run; no `always` in a failed run; the notification before the hooks; the close run twice; the finished state written before the close; `ended_at` read before the close; the hooks before the steps are marked `not_run`; the hooks at every failed attempt; `on_failure` because a hook failed; a silenced notification silences the hooks | 11 of 11 |
| The attention close (CL2, CL4, CL9, CG3, NF1) | `always` runs; the status told is `failed`; no hooks; no notification; the close at the moment a step is lost, once, and once for every lost step; the close once per lost step at the end; no close; the run finished after it; the status written again; the run says `Ok` now; the gate not asked; **a write refused inside the close answers `Ok`** | 12 of 13 |
| One entry (CE1 to CE8, CU3) | No `waiting` write; the `waiting` write before the permit; no `running` write before the launch; the process never recorded; the process not written at once; a start failure without an attempt; a start failure written `lost`; an entry retried; an entry written `waiting_for_retry`; the list, or the close, stopped at a failed entry; the close stopped at a lost entry; a lost entry breaks the run; a lost entry makes the run `needs_attention`; a failed entry makes the run `failed` | 15 of 15 |
| The settings of an entry (CE5, NL4, SC1) | The own timeout ignored; the default timeout ignored; a wrong grace; a reserved secret name let through; the secrets fetched first; the secrets not fetched; an empty mask; the secret in the invocation; no source root; the apps root of the space left out; no output folder | 11 of 11 |
| The environment (CV1 to CV3) | Each of `PERO_SPACE`, `PERO_WORKFLOW` missing; a wrong `PERO_RUN_DIR`; a wrong `PERO_EVENT`; `PERO_FAILED_STEP` absent when there is none; a seventh variable; the first failed step although one is lost; the last failed step; no failed step in an attention close | 9 of 9 |
| The gate (CG1, CG2) | Asked with a pool; asked twice; asked for all entries at once; the permit of the entry dropped before the write of its end; the run permit dropped before the close | 5 of 5 |
| A broken run (CL7) | The close goes on after a refused write; the finished state written after one; the finished write tried again; its error swallowed; a broken run closes; **the end of an entry not written in a run that is already broken** | 5 of 6 |
| When a notification fires (NF2 to NF5) | Five wrong answers of `Health::of`; six wrong rows of `notify_event`; every close fires; the history read for an empty list; the look-back before the hooks; the look-back twice; **the look-back once for every notification entry**; both events under one list | 16 of 17 |
| The list of a notification (NL1 to NL3) | The lists of the two events swapped, in the workflow and in the space; `replace` ignored; `replace` only for an event the workflow names; `extend` only for an event it does not name; the defaults first; no defaults; only the first command runs | 8 of 8 |
| The look-back (HS1 to HS5) | A wrong scope; `active_only`; no `after` at the first call; `after` never moved on; `limit` 2; the bound at 15 and at 17; an error read as failing; an error tried again; the look-back stopped at a run that says nothing; **at a page without a run; at a page that was cut; at a page that names an unlisted run** | 10 of 13 |

The six survivors, and why no test holds them:

1. **The look-back once for every notification entry** (NF5). Case 27 names it under "Catches", but its workflow, ALL, in a fixture without a space file has one notification entry, so the two engines make the same queries. The cases with two entries (21 and 24) have the `FileStore` as history by the rule of the fixture, which counts nothing. A change that would hold it: case 27 on `Fixture::with_space_file(SPACE_N)`, or "the history got one query" in case 21 with the recording history.
2. **A write refused inside an attention close answers `Ok(NeedsAttention)`** (CL7). No case refuses a write inside an attention close (F12).
3. **The end of an entry is not written in a run that is already broken** (CL7: "the entry that runs is awaited and the write of its end is tried once"). Only a refused second `running` write leaves an entry running in a broken run, and no case refuses that write (F12).
4. **A page without a run**, 5. **a page that was cut** and 6. **a page that names an unlisted run end the look-back** (HS3). The histories of the cases are the `FileStore` and the recording history around it, with runs that all have a state, so no page of these kinds comes. F12 names the unlisted run.

Survivors 2, 3 and 6 are the backlog of F12; nothing was added for them, because no case of `test-cases.md` asks for the behaviour. Survivors 1, 4 and 5 are reported here for the same reason. Each needs a change of `test-cases.md` through specification review.

`engine_hooks_real`: 17 of the faults above were run against it; 14 are caught, and each of the three tests fails under at least one. The three that pass there are caught in `engine_hooks`, and no case of the real target holds them: the order of `always` and the hook of the verdict, a failed hook that makes the run `failed` (the run of case 30 has failed already), and `PERO_FAILED_STEP` absent in the place of empty (a shell reads both as the empty text).

### What the stand-in decided where the specification leaves room

The tests rest on none of these; they are for the developer and the reviewer:

- A run that stays stuck (200 Z3) has no close.
- The default commands of the space are read after the hooks, just before the look-back; a space that the `Spaces` of the engine do not know gives no default command.
- `started_at` of the attempt of an entry is read after the `waiting` write.
- A look-back that ends because the list has no `next` logs nothing; only HS4 and HS5 log.

### Rules

No slip: every shell command was one command, `cargo` ran only as `cd <worktree or scratch copy> && cargo …`, nothing was pushed, no `rm` was run, and no frozen file of another task was edited. `~/.pero` did not exist at the start and does not exist at the end.

### What stays on disk

Nothing of it is tracked. It can only be removed with `rm`, so it stays for the person:

- `target/acc-202/tree/`: the scratch copy with the stand-in, its fault switch, a copy of the two test folders and the script of the Linux run (`acc-linux.sh`), 30 MB.
- `target/acc-202/`: the output of the commands, one small file per run (`f-<fault>.txt`, `r-<fault>.txt`, `final-macos.txt`, `linux.txt`, `clippy-*.txt`, `build-*.txt`, `test-*.txt`, `fork-*.txt`, `narrow.txt`).
- In the Docker volume `pero-linux-target-137`: the empty folder `/tgt/u202`; `cargo clean` inside the container cleared its build folder. The volume `pero-linux-cargo` was used as it was. No container is left.

The build folder `target/acc-202/build` was cleared with `cargo clean`.

## Development 1

Sections 4 and 5 of the specification are built, in `crates/pero-engine` only. No dependency is added, `Cargo.toml` and `Cargo.lock` are untouched, no file under `tests/acceptance/` is changed, and nothing of section 9 (task 206) is built. The stand-in of the acceptance step (`target/acc-202/`) was not read, except its script for the Linux run.

### What was built

| File | Lines | What |
| --- | --- | --- |
| `crates/pero-engine/src/notify.rs` (new) | 169 | `NoHistory`, `Health`, `NotifyEvent`, `notify_event`, `notify_commands`, `NOTIFY_LOOK_BACK`; inside the crate the look-back (HS1 to HS5) and the choice of the failed step (CV2) |
| `crates/pero-engine/src/run/close.rs` (new) | 312 | The close: the lists of a finish close and of an attention close, the notification, one entry from the request to the gate to the write of its end, CU1 and CU2, the lines of CI1 and CI2 |
| `crates/pero-engine/src/run.rs` | 779 | The type parameter `H`; the place of the two closes in `finish`; `prepare` takes a command that is a step or an entry, so the start sequence of 200 is one piece of code for both; `record_end` is a free function for the same reason |
| `crates/pero-engine/src/engine.rs` | 474 | The fifth type parameter with the default `NoHistory`, the field, `with_history`; `Engine::new` keeps its signature |
| `crates/pero-engine/src/environment.rs` | 130 | `close_environment` |
| `crates/pero-engine/src/error.rs` | 198 | `RunError::Unsettled` |
| `crates/pero-engine/src/lib.rs` | 58 | The exports and the crate text |
| `crates/pero-engine/src/tests/closing.rs` (new) | 823 | The unit tests below |
| `crates/pero-engine/src/tests/support.rs` | 846 | `key(x)` reads the text of any step key, so the helpers of the bench serve an entry |
| `crates/pero-engine/src/tests/texts.rs` | 282 | The text of `Unsettled` |
| `crates/pero-engine/src/tests/mod.rs` | 12 | The module line |

The close is a child module of the run task (`run/close.rs`), so it reads the private state of the driver without making it wider.

### Where the specification leaves room

None of these is asked by a frozen test; each is the simplest reading.

- A run that is stuck (200 Z4) has no close: it is broken before a verdict exists (CL7).
- The default commands of the space are read after the hooks, just before the look-back (NL1: “read when the close runs”). A space that the `Spaces` of the engine do not know gives no default command; `start_run` refuses such a space, so this is not reached.
- `started_at` of the attempt of an entry is read after the `waiting` write (CE4: that write comes “before anything else of the start”).
- An error of the wait of an entry is logged at `warn` as for a step (200 E1 and I1, which 5.12 keeps), in addition to the line of CI1 when the attempt then ends with a reason. So an entry that is lost after a failed wait has two lines.
- A look-back that ends because the list is over logs nothing; only HS4 and HS5 log (CI2).
- CU1 when the write of `lost` is itself refused: the run is already broken by that write, `end()` answers with it (the first error, CL7), and `Unsettled` is logged at `warn` as a later failure (200 Z1).
- F4 of the design review: the engine looks for the state of an entry among those that this run task holds and numbers the attempt from the attempts of that state (CE3). It writes `waiting` only when there is no state (CE4); it has no code that takes “no state” for “not started”. In this task an entry never has a state before its start.

No departure from the specification is known.

### Unit tests

`cargo test -p pero-engine --lib`: 77 tests (59 of main, and 18 in `tests/closing.rs`).

| Case | Test in `tests::closing` |
| --- | --- |
| 32 | `case_32_an_entry_whose_wait_fails_without_a_result_holds_the_finished_state_back`, `case_32_an_entry_whose_wait_fails_with_a_result_is_an_entry_like_any_other`, `case_32_an_entry_whose_wait_fails_does_not_stop_an_attention_close` |
| 33 | `case_33_an_entry_without_a_timeout_does_not_start` |
| 34 | `case_34_the_look_back_passes_over_pages_that_say_nothing`, `case_34_each_page_that_says_nothing_is_passed_over`, `case_34_the_look_back_ends_at_the_end_of_the_list_at_an_error_and_at_its_bound` |
| 35 | `case_35_the_failed_step` |
| 36 | `case_36_the_lines_of_the_log`, `case_36_a_look_back_that_ends_at_its_bound_is_logged` |
| 37 | `case_37_the_result_of_an_entry_is_read_once_and_its_log_stop_is_recorded`, `case_37_the_permit_of_an_entry_that_cannot_start_is_given_back_after_its_last_write` |

The six faults that survive the frozen tests. Each was seeded in the product code of this branch, the tests of `tests::closing` were run, and the fault was taken out again; the outputs are `target/dev1-202/fault-*.txt`.

| # | Fault | Tests that fail under it |
| --- | --- | --- |
| 1 | A look-back for every notification entry (NF5) | `the_look_back_is_made_once_for_a_notification_with_two_commands` (and `case_36_a_look_back_that_ends_at_its_bound_is_logged`) |
| 2 | A write refused inside an attention close answers `Ok` (CL7) | `a_write_refused_inside_an_attention_close_breaks_the_run` (the `waiting`, the `running` and the end write of `on_failure.0`), `a_refused_write_of_a_notification_entry_breaks_a_run_that_needs_attention` |
| 3 | The end of an entry is not written in a run that is already broken (CL7) | `the_end_of_an_entry_is_written_in_a_run_that_is_already_broken`: the second `running` write is refused, the entry is awaited, its end is written once, nothing more starts |
| 4 | The look-back stops at a page without a run | `case_34_each_page_that_says_nothing_is_passed_over`, `case_34_the_look_back_passes_over_pages_that_say_nothing`, and through the engine `a_failure_behind_pages_that_say_nothing_silences_the_notification` and `a_recovery_is_reported_across_each_page_that_says_nothing` |
| 5 | The look-back stops at a page that was cut | The same four |
| 6 | The look-back stops at a page that names an unlisted run (HS3) | The same four |

All six are held by a unit test; none had to be left out. The histories of these tests answer from a script, so a page of each kind comes without a `FileStore` that would have to be damaged.

One order that no statement gives is pinned: `case_36_the_lines_of_the_log` compares the `warn` lines of a run as a list, so it holds the order “hook entries, then the look-back”, which follows from CL3 and NF5.

### For the reviewer

- Reading cases 38 to 41: the close adds no file system access (the output folder and the lookup are those of `prepare`), starts no task and no thread, awaits no sleep and calls no `StopFn`. The history is read in `notify::look_back` only. The default commands are read in one place, `run/close.rs`, through `Space::notify_failed()` and `Space::notify_recovered()`.
- Reading case 42: the bounds of `S`, `P`, `L` and `G` are as on main; `StepLauncher`, `StartedAttempt` and `Gate` are untouched.
- The permit of an entry is a local of `run_entry` and is dropped when that function returns, which is after the last write of the entry on every path.

### Results

On macOS, in the worktree; the outputs are under `target/dev1-202/`.

| # | Command | Result |
| --- | --- | --- |
| 1 | `cargo test -p pero-acceptance --test ops_wire_prune case_67` | 1 passed (`case67.txt`) |
| 2 | `cargo test -p pero-acceptance --test engine_hooks`, three times | 64 passed each time (`hooks-1.txt` to `hooks-3.txt`); the first of them was the first run of the product code as it was first written |
| 3 | `cargo test -p pero-acceptance --test engine_hooks_real`, three times, under `timeout 900` | 3 passed each time (`real-1.txt` to `real-3.txt`); `pgrep -fl "pero wrapper"` found nothing after each |
| 4 | `cargo test -p pero-acceptance --test engine_core --test engine_retries --test engine_core_real --test engine_retries_real` | 72, 27, 8 and 2 passed, unchanged (`frozen.txt`) |
| 5 | `cargo test -p pero-engine --lib` | 77 passed (`unit-2.txt`) |
| 6 | `cargo clippy -p pero-engine --all-targets -- -D warnings` | Clean (`clippy-engine.txt`) |
| 7 | `scripts/check.sh` | `==> all checks passed`: 93 test programs, 4511 tests passed, none failed, none ignored (`check.txt`) |
| 8 | Linux, one container `pero-linux-dev1-202` (`docker run --rm --init`, `ubuntu:26.04`), the worktree read-only at `/src`, as the user `tester`, under `timeout`, with `--locked --offline`: `cargo clippy -p pero-engine -p pero-acceptance --all-targets -- -D warnings`, `cargo test -p pero-engine --lib`, `cargo test -p pero-acceptance --test engine_hooks --test engine_hooks_real` | Kernel `7.0.12-linuxkit aarch64`, `rustc 1.101.0`: the lint is clean; 77 unit tests passed; `engine_hooks` 64 passed; `engine_hooks_real` 3 passed; no `pero` process was left and the home of the tester has no `.pero` (`linux.txt`) |

Not run: the whole `scripts/check.sh` on Linux (the lint there covers the two crates that this task touches or adds tests to, not the workspace); the reading cases 38 to 42 and the command cases with `git diff` (45, 47), which are the reviewer's and the integration tester's.

### Slips of the rules

- The first edit of the session, the type parameter in `engine.rs`, was made with a Python script in a heredoc and not with the file tools. Every later edit was made with the file tools.
- One `cargo check` wrote its output through a pipe to `tail`; every later build and test wrote to a file under `target/dev1-202/`.

Nothing was pushed, no `rm` was run, no file outside `crates/pero-engine/` and this file was changed, and no `pero` binary was started by hand. `~/.pero` did not exist at the start and does not exist at the end.

### What stays on disk

Nothing of it is tracked; it can only be removed with `rm`, so it stays for the person:

- `target/dev1-202/`: the outputs named above, `fault-4.txt`, `fault-5.txt`, `fault-6.txt`, `fault-123.txt`, `unit-1.txt`, `linux.txt`, and the script of the Linux run, `linux.sh`.
- The build output of the worktree in `target/`, left for the code reviewer.
- In the Docker volume `pero-linux-target-137`: the empty folder `/tgt/u202`; `cargo clean` inside the container removed its build folder (3.0 GiB). The volume `pero-linux-cargo` was used as it was. No container is left.

## Publish

Attempt 1, on 2027-01-01. No code and no test was changed.

### Main

`git fetch origin` brought nothing: `origin/main` is still `457c1e9`, which the branch holds through the merge commit `204a8d5` of integration 1 (`git merge-base --is-ancestor origin/main HEAD` exits 0). So nothing was merged in this step, and no second whole check was run: the check of integration 1 on that merged tree stands (`scripts/check.sh` on macOS, `all checks passed`, 94 test programs, 4548 tests; on Linux in a container the lint and the whole workspace, 4545 tests).

### What was checked

| Check | Result |
| --- | --- |
| `git status --short --branch` | The tree is clean; the branch is 8 commits ahead of `origin/main` and none behind |
| `git diff --exit-code a9bc4b4 HEAD -- tests/acceptance/tests/engine_hooks tests/acceptance/tests/engine_hooks_real` | Exit 0: the frozen tests are unchanged |
| `git diff --name-status origin/main...HEAD -- tests/acceptance/` | The 14 added files of `tests/acceptance/tests/engine_hooks/` and `tests/acceptance/tests/engine_hooks_real/`, and nothing else |
| A search of `git diff origin/main...HEAD` for a home folder, a user name, a machine path or a mail address | One line matches the pattern and is none of them: `integration-1.md` names `/home/tester/.pero`, the home of the test user inside the Linux container. Nothing of the loop machine is in the diff |

### What is pushed

The head before this section was `97a9508`. The head that is pushed is the one commit that adds this section on top of it; it changes this file only. The branch is pushed once, without force, and the pull request is opened against main. Nothing is committed after the push; the result of the check on GitHub is in the report of this session to the main session.

`~/.pero` did not exist at the start of the session. The body of the pull request is the scratch file `target/publish-202/pr-body.txt`, which is not tracked and stays on disk for the person.
