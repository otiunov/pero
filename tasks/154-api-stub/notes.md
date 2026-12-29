# 154-api-stub: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, the new section `154-api-stub` of `docs/open-questions.md`, and five entries at the end of its section `150-api-server` (one line that says who recorded them, and the assumptions A18 to A21 that code review 1 of 150 asked for in its finding 8). No product code and no test was written, and no tracked file outside these places was changed. The change of `docs/open-questions.md` only adds lines.

The design splits the board line (`spec.md`, section 11). This task is the frame of the stub engine and eight commands. `workflow_check`, `workflow_apply` and `workflow_delete` become 156-api-stub-apply, which depends on 154; 155 then depends on 156 in place of 154.

Test cases: 59 A, 6 U, 8 C, 1 I.

### What was built and run

Everything here ran on this Mac (Darwin 27.3.0, Rust 1.101.0), offline, against the lock file of the workspace. Nothing ran on Linux, and nothing ran as root.

One prototype, a scratch crate with a workspace of its own under `target/design-154/proto/`, built into `target/design-154/proto-target/`. It depends on the crates of this worktree by path (`pero-api`, `pero-access`, `pero-contracts`, `pero-workflow`, and for its tests `pero-acceptance` and `pero-platform`) and changes none of them. It holds a throwaway stub with the whole interface of `spec.md`, section 5 (`src/stub.rs`, 679 lines), two test files and one small binary.

- `cargo build --offline` of the library: exit 0. So the interface compiles as written: the seed with its functions, the seven variants of `SeedError` with `pero_access::AccessMapError` and `pero_workflow::ParseError` as sources, `Stub: Clone + Send + Sync + 'static`, the nineteen implementations of `Handle`, the stub as `Backend` and as `pero_access::Authenticator`, and the call of `pero_access::admit`.
- `cargo test --offline --test cases -- --test-threads=1`: 11 passed, 0 failed, in the last of four runs (the earlier runs added tests). What they showed:
  - The answers of the stub for the seed `BASE` equal the texts of 016 byte for byte: the second text of `Ex18` (`workflow_list`), the first text of `Ex15` and the second of `Ex16` (a summary and a detail), the first value of `Ex22` (`daemon_status`), and the first and third texts of `Ex24` (`secret_names`, `space_vars`).
  - `pero_workflow::parse` reads the four workflow files of the test cases (`YML`, `YM2`, `YM3`, `YM4`), and refuses the text `BROKEN` of case 9.
  - Every text of the section “Values” of `test-cases.md` was written by a test of the prototype (`values_md`, into `target/design-154/values.md`), not by hand. The seven status texts, the five summaries and the four details are what the throwaway stub answered.
  - The seed is a value: the bounds of case 13 compile, and samples of cases 2 to 4 hold (a later call takes the place of an earlier one, the order of the calls does not matter, a `schedules_on` set to `true` changes nothing and a time zone set to `UTC` does).
  - The checks of a seed fail in the order of S6 with the variants and the fields of cases 6 to 10; the seed of case 11 is accepted.
  - A pause and a resume record what W7 says: cases 34 to 40 with the five steps of case 39 and the states of the snapshot, and cases 12, 14, 32 and 42.
  - Each of the eight served commands is complete at the first poll of its future (G5, case 14).
  - The test `dump` wrote 291 answers into `target/design-154/values.txt`: for `BASE`, every caller, the user ids 1999 and 0 among them, with every read command and every space, and the pauses and resumes at `T(100)`; and the calls that the cases make over `MORE`, `INHERIT`, `PLAIN` and the empty seed. The expected results of the cases that are not named in this list were read from that dump; the prototype holds no assertion for them.
  - Through `Served` of the harness on a socket in a temporary folder: the stub crosses to the server thread, the snapshot is read on the thread of the test while the server runs, a resume is recorded with the time of the test’s `ManualClock` and the name seeded for the user id of the test, a seed without users answers 401 with that user id, a reader gets 403 and a caller without a level 404 (cases 56 to 59).
- `cargo test --offline --test bound`: 3 passed. The helper `bounded` of `spec.md`, section 8 gives up with the stated text for a `rest` whose peer stays silent and for an `until` that never holds, and it does not cut short a transfer of 4 MiB over a socket pair. Run alone, three times, that transfer needed 1 022 passes each time. A first number, 99 999, was wrong: the counter is shared by the tests of one process, and the two tests that give up had run first.
- `cargo build --offline --bin nostub`, debug and release: exit 0 both. The binary links the library and names nothing of its module `stub`. `nm` of both binaries: no symbol of the module `stub`, none of `pero_access`, none of `pero_workflow`, and one of the function that the binary does call. This is the measurement behind decision D1 and statement M2, and it shows that the search of test case 69 finds what it looks for.
- `grep -rn "stub::" crates/pero/src crates/pero-api/src/server crates/pero-api/src/client.rs crates/pero-api/src/cli.rs`: no match today (test case 68).
- `pgrep -fl proto-target` after the runs and once more at the end of the session: no process.

No daemon was started and no signal was sent. The socket tests of the prototype served the stub inside the test process, on sockets in folders that `tempfile::tempdir_in("/tmp")` made.

### What was not run, and what was only worked out by hand

- `scripts/check.sh`, and any build or test of the workspace itself. The design changes no code.
- Linux. The stub has no code that differs by system; the four socket cases lean on `Served`, which the tests of 150 already run on Linux.
- A run as root. Cases 56 to 59 seed the user id of the test, whatever it is, so they do not depend on it; that was read, not run.
- The pass counts of the real unit tests of `pero-api`. The 1 022 passes are of the prototype’s own transfer. The developer measures the real ones (T3).
- That `nm target/debug/pero` shows no symbol of the stub. It was measured with the stand-in binary, not with `pero`, because the module does not exist yet.
- The sizes in `spec.md`, section 11. They are estimates from the prototype (679 lines without doc comments and without the unit tests) and from the size of the acceptance tests of 150.

### Hints for the developer

Not part of the specification; the statements are.

- The access data never changes after `Stub::new`: keep the `AccessMap` and the table of users outside the lock, in an `Arc`, and implement `Authenticator` for that value. Then `admit(&access, &access.map, caller, &request).await` runs before the lock is taken, and no guard lives across an `.await` (G6).
- Read the definitions once, in `Stub::new`, with `pero_workflow::parse`, and keep them next to the seed. A command then never parses.
- `Mutex::lock` returns a `Result`; `unwrap_or_else(PoisonError::into_inner)` keeps the code free of `unwrap`.
- One private function for the eleven unserved commands keeps N1 in one place, and the task that serves a command removes one call.
- `snapshot()` is a clone of the seed inside the state. The paused states live in the seed, so W7 changes the seed itself and V3 needs no second structure.
- For Q6 and Q8, build the map from the daemon’s entries, then `extend` with the parent’s, then with the space’s: the later one takes the place of the earlier one.
- `bounded` of section 8 with `tokio::select!` and `biased` polls the wait first in every pass, so a wait that is ready never loses to the count.

### Notes for other tasks

`spec.md`, section 12 holds them, for 156, 155, 151, 152, 153, 160, 161, 300 and the contracts owner. The ones that change a board line or need a decision:

- The main session: add 156-api-stub-apply (depends on 154). 155 depends on 156 in place of 154. 151, 152, 153, 160 and 161 keep their lines. The board line of 154 may name 140 and 100 next to 150 and 016; all four are merged.
- The board notes for 154 from code review 1 of 150: findings 4 and 5 are covered by `spec.md`, section 8 and test cases 64, 65 and 73; finding 8 is recorded in `docs/open-questions.md` under `150-api-server`, as A18 to A21.
- 300 removes nothing of the stub: it is no part of the binary. It keeps M2 (no file of the crate `pero` names `pero_api::stub`) and removes the skeleton backend.

### For the main session and the acceptance test author

- The acceptance target is new: `tests/acceptance/tests/api_stub/`, found by Cargo by its folder. No manifest, no file of the harness and no frozen file of another task changes. The freeze list of this task is that folder alone.
- Between step 2a and the end of development the target `api_stub` does not build on this branch, because `pero_api::stub` does not exist yet. The other targets of the acceptance crate build, since each target is compiled on its own; `scripts/check.sh` is red on the branch in that time.
- The texts of “Values” in `test-cases.md` are long. They can be copied from there; `target/design-154/values.md` in this worktree is the same text as the prototype wrote it, as long as nobody runs `cargo clean`.
- The acceptance tests start no process and write no file. Cases 56 to 59 need a `Sandbox` only for the path of its socket.

### For the person

Marked in `docs/open-questions.md`, section `154-api-stub`: A1 (the stub is a plain public module of `pero-api`, with no cargo feature; it stays out of the binary because nothing of `pero` names it, which a check by command verifies), A2 (two new dependencies inside the workspace, `pero-api` on `pero-access` and on `pero-workflow`), A4 (a command that the stub does not serve yet is answered `unavailable`, because the contracts have no code for “not implemented”) and A5 (the split, with one more task on the board).

### Leftovers

Scratch files of this design. None is tracked, and nothing of them is in the source tree. They can only be removed with `rm` or with `cargo clean`, so they stay:

- `target/design-154/` in this worktree: the prototype `proto/`, its build output `proto-target/` (881 MB), the logs of the builds and the test runs, a copy of the board, a copy of the specification of 101 read from its branch, and the drafts from which `test-cases.md` and the two blocks of `docs/open-questions.md` were put together. `cargo clean` removes all of it with the rest of `target/`.

Nothing was left in the system temp directory. One thing to say plainly: the two socket tests of the prototype made their folders with `tempfile` under `/tmp`, and `tempfile` removed each folder when its test ended, as the tests of the workspace do with theirs; `Served::stop` removed its own socket file before that. No other file was deleted in this session, `rm` was not run, and no process was signalled.

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` at design review 1 (approved), on top of the merge of main 030dc41 into the branch (31ba5b4). No implementation code of this task was read: none exists. One new test target, `api_stub`, in `tests/acceptance/tests/api_stub/`; Cargo finds it by its folder. No manifest, no file of the harness and no file of another target changed.

59 tests, one for every case of kind A. The number in a test name is the number of its case.

### Files

All under `tests/acceptance/tests/api_stub/`, all new:

| File | Holds |
| --- | --- |
| `main.rs` | The rules of the target and the list of its modules |
| `support.rs` | The conventions of `test-cases.md`: the names, `t`, `load`, the seeds `BASE`, `MORE`, `INHERIT`, `PLAIN`, `start`, `call`, the expected errors, the comparisons |
| `values.rs` | The 26 texts of the section “Values” of `test-cases.md`, one constant each. A script copied them from that file (`target/acc-154/gen_values.py`); none was typed by hand |
| `seed.rs` | Cases 1 to 12 |
| `value.rs` | Cases 13 and 14 |
| `callers.rs` | Cases 15 to 21 |
| `workflows.rs` | Cases 22 to 33 |
| `pause.rs` | Cases 34 to 42 |
| `daemon.rs` | Cases 43 to 55 |
| `socket.rs` | Cases 56 to 59 |

### Tests

| Test | Case |
| --- | --- |
| `seed::case_01_a_new_seed_is_the_default_and_has_no_user_no_space_and_the_default_load` | 1 |
| `seed::case_02_a_later_call_with_the_same_key_takes_the_place_of_the_earlier_one` | 2 |
| `seed::case_03_the_order_of_the_calls_does_not_matter` | 3 |
| `seed::case_04_two_seeds_are_equal_exactly_when_they_hold_the_same_values` | 4 |
| `seed::case_05_the_readers_return_what_workflow_and_paused_set` | 5 |
| `seed::case_06_a_seed_that_names_a_space_without_defining_it_is_refused` | 6 |
| `seed::case_07_a_space_that_is_its_own_parent_and_a_parent_with_a_parent_are_refused` | 7 |
| `seed::case_08_administrators_and_grants_that_the_access_map_refuses_are_refused` | 8 |
| `seed::case_09_a_workflow_whose_file_does_not_read_or_does_not_fit_its_record_is_refused` | 9 |
| `seed::case_10_the_checks_of_a_seed_come_in_their_order` | 10 |
| `seed::case_11_a_seed_with_what_this_task_does_not_check_is_accepted` | 11 |
| `seed::case_12_a_paused_state_without_a_record_is_kept_and_is_no_workflow` | 12 |
| `value::case_13_the_stub_is_a_shared_value_whose_snapshot_is_its_state` | 13 |
| `value::case_14_every_served_command_is_complete_at_the_first_poll` | 14 |
| `callers::case_15_a_user_id_that_the_seed_does_not_have_is_nobody` | 15 |
| `callers::case_16_the_request_is_read_before_the_caller_is_looked_at` | 16 |
| `callers::case_17_a_space_without_a_level_and_a_space_that_does_not_exist_answer_alike` | 17 |
| `callers::case_18_a_reader_may_not_pause_and_may_not_resume` | 18 |
| `callers::case_19_the_first_failing_check_answers` | 19 |
| `callers::case_20_an_administrator_has_every_space_without_a_grant` | 20 |
| `callers::case_21_a_caller_with_a_level_in_no_space_gets_what_a_daemon_without_spaces_gives` | 21 |
| `workflows::case_22_workflow_list_without_a_space_lists_every_space_of_the_caller` | 22 |
| `workflows::case_23_workflow_list_without_a_space_holds_nothing_of_another_space` | 23 |
| `workflows::case_24_workflow_list_with_a_space_lists_that_space` | 24 |
| `workflows::case_25_a_space_without_workflows_is_an_empty_list_and_never_not_found` | 25 |
| `workflows::case_26_the_list_is_ordered_by_space_and_then_by_name` | 26 |
| `workflows::case_27_workflow_list_is_a_success_or_a_hidden_space_for_every_caller` | 27 |
| `workflows::case_28_workflow_show_answers_the_record_the_definition_and_the_text` | 28 |
| `workflows::case_29_workflow_show_of_an_applied_and_of_a_built_in_workflow` | 29 |
| `workflows::case_30_the_text_is_kept_byte_for_byte_and_the_workflow_is_the_one_of_the_space` | 30 |
| `workflows::case_31_workflow_show_of_a_workflow_that_the_space_does_not_have_is_not_found` | 31 |
| `workflows::case_32_workflow_show_answers_alike_for_every_state_of_a_workflow` | 32 |
| `workflows::case_33_workflow_schema_is_the_same_answer_for_every_caller_and_every_seed` | 33 |
| `pause::case_34_a_resume_records_the_time_of_the_clock_and_the_name_of_the_caller` | 34 |
| `pause::case_35_a_pause_of_a_paused_workflow_succeeds_and_records_nothing` | 35 |
| `pause::case_36_a_pause_records_a_state_also_when_the_default_of_the_space_already_pauses` | 36 |
| `pause::case_37_a_resume_records_a_state_also_when_the_default_of_the_space_already_runs` | 37 |
| `pause::case_38_a_pause_of_a_workflow_that_runs_on_its_schedule_switches_it_off` | 38 |
| `pause::case_39_a_command_that_asks_for_what_the_last_one_set_keeps_its_time_and_its_name` | 39 |
| `pause::case_40_a_workflow_without_a_schedule_to_pause_is_paused_and_resumed_all_the_same` | 40 |
| `pause::case_41_a_pause_and_a_resume_of_a_workflow_that_the_space_does_not_have_are_not_found` | 41 |
| `pause::case_42_a_resume_changes_nothing_but_the_paused_state_of_the_one_workflow` | 42 |
| `daemon::case_43_daemon_status_shows_the_spaces_of_the_caller_with_what_they_inherit` | 43 |
| `daemon::case_44_daemon_status_has_the_level_of_the_caller_and_hides_a_parent_without_one` | 44 |
| `daemon::case_45_a_space_takes_its_zone_and_its_pools_from_the_nearest_that_has_them` | 45 |
| `daemon::case_46_a_space_with_nothing_set_has_the_defaults` | 46 |
| `daemon::case_47_the_version_and_the_global_load_are_the_same_for_every_caller` | 47 |
| `daemon::case_48_daemon_status_is_a_success_with_exactly_the_spaces_of_the_caller` | 48 |
| `daemon::case_49_secret_names_answers_the_names_of_the_parent_and_of_the_space` | 49 |
| `daemon::case_50_secret_names_of_a_parent_of_its_children_and_of_a_space_alone` | 50 |
| `daemon::case_51_secret_names_is_a_success_or_a_hidden_space_for_every_caller` | 51 |
| `daemon::case_52_space_vars_answers_the_variables_where_the_nearer_one_wins` | 52 |
| `daemon::case_53_space_vars_of_the_daemon_of_a_parent_and_of_a_space` | 53 |
| `daemon::case_54_space_vars_is_a_success_or_a_hidden_space_for_every_caller` | 54 |
| `daemon::case_55_the_read_commands_of_the_daemon_change_nothing` | 55 |
| `socket::case_56_the_stub_is_served_by_the_real_server` | 56 |
| `socket::case_57_a_resume_on_the_socket_is_read_back_while_the_server_runs` | 57 |
| `socket::case_58_the_peer_of_a_connection_is_nobody_for_a_seed_without_users` | 58 |
| `socket::case_59_the_peer_of_a_connection_has_the_level_that_the_seed_gives_its_name` | 59 |

### Where a test is not word for word the case

No case was put into another form because a later task would break it: none of the 59 walks `COMMANDS`, counts commands, compares a list of command names or calls one of the eleven commands that this task leaves unserved. “The eight commands” of the cases 14 to 16 are the eight names of `support::SERVED`. Every difference below adds an assertion that the specification states, and none takes one away.

- **Case 17, one more pair.** `carol` and `nowhere`, with `no_space("nowhere")` for each of the six commands: design review 1, finding 5, on the word of the review; X2 and X3 state it. Seeded fault 31 below is caught by this pair alone.
- **Cases 1 to 55, the call.** `call` polls the future of `Commands::dispatch` once, with `Waker::noop()`, and fails when it is pending. That is G5 and the sentence “Cases 1 to 55 wait for nothing” of `test-cases.md`. So these tests have no runtime and none can hang; case 14 makes the same poll in the open, as the case says.
- **Case 13.** The text of `format!("{stub:?}")` holds `Stub` and none of four seeded texts (`portal-export`, `alice`, `PORTAL_TOKEN`, `Europe/Warsaw`): section 5.4, “prints the name of the type and nothing of the state”. The case asks only that it compiles. The snapshot of the copy is compared too (V3).
- **Case 14.** The eight names are in the order of `COMMANDS`, checked by their places in the table, which compares no count and no list.
- **Cases 9 and 10.** Where the case names only the variant, the fields that S6 fixes are compared too: `recorded` and `found` of the second `Hash`, the source of `Access`, the workflow of `Workflow`.
- **Case 21.** The answer of `workflow_schema` is compared with `EXPECTED` of case 33 and not only with the status 200 (W6).
- **Case 32.** Before the pause, `summary.schedule.paused` of `tidy` is false, and every detail names the space that was asked for.
- **Case 39.** After each of the five rows the whole state is compared, not only the one paused state (W9).
- **Case 42.** The list before the resume is the list of case 26.
- **Case 48.** The spaces are compared in the order of their names (Q1), and for `BASE` each with the level of the caller (Q2).
- **Case 57.** It ends with the state: the seed with the recorded paused state (W9).
- **Design review 1, finding 4.** No change, as the review says: case 6 is written as it stands, and no test compares a seed that names an undefined space with one that does not.

### How they were checked

The target cannot build on the branch until `pero_api::stub` exists. So the tests ran against a stand-in, in a scratch workspace under `target/acc-154/ws/`, built into `target/acc-154/ws-target/`: a package `pero-api` whose `lib.rs` takes `cli.rs`, `client.rs` and `server/` of the real crate by path and adds a module `stub` (the throwaway stub of the designer’s prototype, read against sections 5 and 6 of the specification, with fault switches added), and a package `pero-acceptance` whose library is the real harness and whose one test target is `tests/acceptance/tests/api_stub/main.rs`, both by path. So the files that ran are the committed files, byte for byte. Nothing of the stand-in is tracked. Everything ran on this Mac (Darwin 27.3.0, Rust 1.101.0), offline.

- `cargo test --offline -p pero-acceptance --test api_stub --no-run` in the scratch workspace: exit 0, no warning.
- The built test binary, under `perl -e 'alarm shift; exec @ARGV' 300`: 59 passed, 0 failed, in 0.03 s. Three runs in a row and one with `--test-threads=1`: 59 passed each time, with the same list of tests.
- `cargo clippy --offline -p pero-acceptance --all-targets -- -D warnings` in the scratch workspace, with `CLIPPY_CONF_DIR` at the root of the worktree so that `clippy.toml` holds: exit 0.
- In the worktree itself: `cargo fmt --all -- --check` exit 0; `cargo build --workspace --locked` exit 0; `cargo test -p pero-acceptance --test api_stub --no-run --locked` exit 101, as expected, with five errors, all `unresolved import pero_api::stub`, one for each file that names the module, and no other error. `scripts/check.sh` is red on the branch until development ends, for this reason alone; it was not run.
- `pgrep -fl 'api_stub-|pero_api-'` after the runs: no process with the path of this worktree.

### Seeded faults

The stand-in has 96 faults, one at a time, switched on by an environment variable that only the stand-in reads (`target/acc-154/ws/pero-api/src/stub.rs`; the runs are in `target/acc-154/faults/`, the summary in `target/acc-154/faults-final.log`). Without a fault all 59 tests pass. **94 of 96 are caught**; the two that are not are the gaps below.

What the caught faults are, by group, with the cases that fail:

- **The seed as a value (10).** A later `user` or `workflow` does not replace the earlier one; `space` resets the other values; a `schedules_on` that was set differs from one that was not; a second `secret` changes the seed; the order of the calls matters; `paused_state` is `None` without a record; `workflow_yaml` trims; `Seed::new()` has another load; `Seed::default()` is not `Seed::new()`. Cases 1 to 5, 12, 42, 45, 46, 55.
- **The check of a seed (16).** The greatest name in `NoSpace`; the second argument of `parent`, the space of a paused state, and `schedules_on(space, true)` not counted as naming a space; the workflows before the spaces; the access map before the parents; no check of `OwnParent`; the fields of `ParentHasParent` swapped; no hash check; no name check; the hash before the parse; the name before the hash; and four checks that S7 forbids (a time zone, a grant without a user, a paused state without a record, two user ids with one name). Cases 6, 7, 9 to 12.
- **The stub as a value (4).** The clones do not share a state; `snapshot()` is the seed of the start; `Debug` prints the state; a command is pending at its first poll. Cases 13 and 14, every case of a pause or a resume that records, and for the pending command every case of the cases 1 to 55 that calls it.
- **Callers and levels (13).** The user id 0, or the user that runs the test, is special; every caller is an owner; a level in a parent gives one in the child, and in a child one in the parent; an administrator gets past the map for a space that does not exist (case 17, the added pair, alone); a reader may pause; the workflow is looked for before the level; the space before the caller; `workflow_schema` without authentication; a hidden space is `forbidden`; a space that does not exist has a message of its own; `workflow_list` without a space is `not_found` for a caller without a level. Cases 1, 15, 17 to 19, 21, 23, 27, 43 to 45, 48, 51, 54, 55, 58, 59.
- **`workflow_list` and `workflow_show` (10).** Every space of the seed in a list; the space of the request ignored; the list reversed; a space without workflows is `not_found`; the list drops a paused state without a record; the text trimmed; a workflow of another space shown; the paused state or the default of the space not looked at; the default of the parent used. Cases 1, 12, 20 to 32, 42, 56.
- **`workflow_pause` and `workflow_resume` (16).** Nothing is recorded; a second pause records again, or answers with a new time; nothing is recorded when the default already gives what was asked; the time of the start of the stub; the time cut to the minute; the daemon as the actor; the other paused states cleared; the version of the record raised; a state recorded for a workflow that does not exist; `conflict` in a folder-managed space, for a pause and for a resume; `invalid` without a schedule; the summary before the command as the answer; `not_found` with the code `invalid`, and with another text. Cases 12 to 14, 31 to 42, 57.
- **The daemon commands (25).** Every space of the seed in the status; the parent named without a level in it; the time zone of the parent only with a level in it, or before the own one; another default zone; `schedules_on` of the parent; the pools of the parent missing, shown with zeros, or winning over the own pool; a pool of the daemon winning over a nearer one; the version and the load not those of the seed; the level always `reader`; the management mode swapped; the spaces reversed; the status or `space_vars` changing the state; the secrets of the parent missing, shown only with a level in the parent, or those of a child shown in the parent; a variable of the daemon winning, or missing; an empty value left out; the own variable losing to the parent’s; a secret shown among the variables with a made-up value. Cases 1, 11, 14, 20, 21, 43 to 55, 59.

### Gaps

Two faults pass all 59 tests. Closing either needs one more seed in a case of `test-cases.md`, which is not mine to add: each is a unit test for the developer.

1. **S6, step 2, “the least such space”.** Case 7 has one space that is its own parent, so a stub that reports the greatest one passes (fault 93). A unit test: `Seed::new().space(a, Folder).space(b, Folder).parent(b, b).parent(a, a)` gives `OwnParent { space: a }`.
2. **S6, step 5, “in the order of its space and then its name”.** In case 10 the workflow of the first space also has the first name, so a stub that goes by the name and then the space passes (fault 17). A unit test: with `s = Seed::new().space(a, Folder).space(b, Folder)`, `X` equal to `AW` with the space `a`, and `Y` equal to `AA` with the space `b`, `s.workflow(Y, BROKEN).workflow(X, YM2)` gives `Hash` for the space `a` and the workflow `portal-export`, not `Workflow` for `b` and `adhoc-report`: `a` comes before `b`, although `adhoc-report` comes before `portal-export`.

What no acceptance test can show, and which stays with the cases of kind U and C: N1 and N2 (cases 60 to 62), the messages of `SeedError` (case 63), G6 and M3 (case 71), X5 (case 70), M1 and M2 (cases 68 and 69).

### Not run

- `scripts/check.sh`: red on the branch until `pero_api::stub` exists.
- The tests against the real stub, which does not exist yet.
- Linux, and a run as the user id 0. The cases 56 to 59 seed the user id of the test, whatever it is; that was read, not run.
- No case is skipped for any user id: none of the 59 needs a user id other than 0.

### Leftovers

Scratch of this step. None is tracked, and nothing of it is in the source tree:

- `target/acc-154/` in this worktree, 710 MB: the scratch workspace `ws/` with the stand-in, its build output `ws-target/`, the generator of `values.rs`, the script and the logs of the fault runs, and the logs of the builds. `cargo clean --manifest-path target/acc-154/ws/Cargo.toml --target-dir target/acc-154/ws-target` removes the build output, and `cargo clean` of the worktree removes all of it with the rest of `target/`.

Nothing was left in the system temp directory: every `Sandbox` of the cases 56 to 59 removed its own folder. `rm` was not run, no file was deleted in any other way, no process was signalled, and no `pero` was started.

## Development, iteration 1

Started from b4a1b5e, after a clean merge of main b0d8281 (114-state-history) into the branch: b21486f. Everything ran on this Mac (Darwin 27.3.0, the pinned toolchain), offline. Nothing ran on Linux, and nothing ran as the user id 0.

### What was built, and where

- `crates/pero-api/src/stub.rs` (new, 830 lines): the module `pero_api::stub` of `spec.md`, section 5. The three constants; `Seed` with its sixteen recording functions and three readers; `SeedError` with the seven variants and the texts of 5.3; `Stub` with `new`, `snapshot`, a `Debug` that prints `Stub { .. }`, and `Handle<C>` for the nineteen request types. The eight served commands each call `pero_access::admit` (the stub is the `Authenticator` over the users of the seed, the `AccessMap` is built in the check) before the lock is taken; the eleven others are one macro list, `not_served!`, from which a later task takes its request type. The seeded files are read once, in `Stub::new`, with `pero_workflow::parse`. The state is the seed itself plus the read definitions, behind a `std::sync::Mutex`; a pause or a resume inserts one `PausedState` into the seed, and `snapshot()` is a clone of that seed. The module holds none of the three messages of 140, no `spawn`, no thread, no process, no file, no environment variable, and reads the time only as `clock.now()` in the pause.
- `crates/pero-api/src/lib.rs`: the line `pub mod stub;` with no `cfg`, and two lines of the doc comment of the crate.
- `crates/pero-api/src/tests/stub.rs` (new, 469 lines): ten unit tests of the stub, listed below. None uses a runtime: a command is polled once with `Waker::noop()` and must be complete (T5, G5).
- `crates/pero-api/src/tests.rs`, `tests/limits.rs`, `tests/server.rs`: section 8 of the specification, below.
- `docs/open-questions.md`: four entries, A15 to A18, added at the end of the section `154-api-stub`, which is the last section of the file.

Nothing else was touched: no file of `crates/pero`, `pero-contracts`, `pero-access`, `pero-workflow`, of `server/`, `client.rs` or `cli.rs`, of `tests/acceptance/`, and not the root `Cargo.toml`. No public item of 150 changed.

### The manifest and the lock, line by line

`crates/pero-api/Cargo.toml`, two lines under `[dependencies]`, each in its place in the alphabet:

```text
+pero-access = { workspace = true }
+pero-workflow = { workspace = true }
```

`Cargo.lock`, two lines, both in the list of `pero-api`; no package was added:

```text
+ "pero-access",
+ "pero-workflow",
```

No `[features]` table. `cargo build --workspace --locked` passes, so the lock is the one that the manifests ask for.

### Where the specification was read one way among several

Each is also an assumption in `docs/open-questions.md`, section `154-api-stub`.

- **A15, S4 against S6, step 1 (design review 1, finding 4).** A space that a function names as its first argument is part of the value of the seed from then on: `Seed::new().schedules_on(ghost, true)` differs from `Seed::new()` and is refused with `NoSpace`, and `schedules_on(space, true)` changes nothing for a space that the seed already names. A space that is named only as the second argument of `parent`, by a record or by a paused state leaves nothing but that value, which case 2 needs (`parent(team, x).parent(team, y)` equals `parent(team, y)`). The unit test `a_space_that_is_only_named_is_part_of_the_seed` holds this reading.
- **A16, the reach of T1 (finding 7).** See “Finding 7” below.
- **A17, G7.** The clock is read only when a paused state is recorded, once, under the lock. A pause that records nothing does not read it.
- **A18, a poisoned lock.** The stub goes on with the state as it is (`PoisonError::into_inner`): every change is one insertion, so no holder leaves the state half changed.
- **Not an assumption, a detail of the code.** `daemon_status`, `secret_names` and `space_vars` have a branch for a space that the scope of `admit` names and the seed does not hold; it gives no entry, or the empty set or map. It cannot be reached: the `AccessMap` is built from the spaces of the seed, and no command changes them.

### The unit tests of the stub

| Test in `tests/stub.rs` | Holds |
| --- | --- |
| `a_command_that_is_not_served_is_unavailable_for_every_caller` | Case 60 |
| `a_command_that_is_not_served_still_reads_its_request_first` | Case 61 |
| `the_table_of_commands_is_the_served_and_the_unserved_commands` | Case 62; it compares the two lists of names, in the order of `COMMANDS`, and the numbers 8 and 11 |
| `the_messages_of_a_refused_seed` | Case 63: the seven texts and which variants have a source |
| `a_refused_seed_names_what_is_wrong` | The same texts and sources as `Stub::new` gives them for three seeds |
| `of_two_spaces_that_are_their_own_parent_the_least_is_named` | Gap 1 of the acceptance test author |
| `the_workflows_of_a_seed_are_checked_by_their_space_and_then_by_their_name` | Gap 2 |
| `a_space_that_is_only_named_is_part_of_the_seed` | A15 |
| `a_new_seed_has_the_defaults_and_a_printed_stub_shows_no_state` | S1 and 5.4 |
| `a_resume_is_recorded_once_and_a_refusal_never` | W7 and G3 in one walk |

The two gaps, each derived from S6 before the test was written:

1. **S6, step 2.** `Seed::new().space(a, Folder).space(b, Folder).parent(b, b).parent(a, a)`: both spaces are their own parent, the least in the order of `SpaceName` is `a`, so the result is `OwnParent { space: a }`. A stub that names the greatest gives `b` and fails the test.
2. **S6, step 5.** Spaces `a` and `b`. In `a` the record of `portal-export` has the hash of another text than its file (the file reads); in `b` the file of `adhoc-report` does not read. The workflows are checked by space first, so `(a, portal-export)` comes before `(b, adhoc-report)` although `adhoc-report` is the earlier name: its text reads, its hash differs, and the result is `Hash` for `a` and `portal-export`, with the hash of the record as `recorded` and the hash of the text as `found`. A stub that goes by the name first gives `Workflow` for `b`. The test has a second part for the order inside one space: in `a`, `adhoc-report` (does not read) comes before `portal-export` (wrong hash), so the result is `Workflow`.

### Section 8: the bounds (T1 to T3)

- `MAX_PASSES` is one constant of `tests.rs`, 100 000. `bounded(what, wait)` is the helper of the specification, word for word. `until(what, condition)` counts its own passes and gives up with the same text.
- Bounded: `until`, `send`, `rest`, `exchange` (the connect and the writing; the reading after it is `rest`, with its own bound), `Served::stop` and every other wait for the end of the test server (the new helper `ended`, used at four more places of `tests/server.rs`).
- All 24 calls of `until` give a text that says what is waited for at that place.
- Case 64 is four tests in `tests.rs`, each with `#[should_panic(expected = "gave up after 100000 passes waiting for …")]`: `until_gives_up_after_its_passes`, `rest_gives_up_after_its_passes` (a socket pair whose other end stays open and silent), `send_gives_up_after_its_passes` (4 MiB into a socket pair that nobody reads) and `exchange_gives_up_after_its_passes` (4 MiB to a listener that never accepts). A fifth, `a_wait_that_ends_is_not_cut_short`, shows that a condition that holds at the last pass is not cut short.
- **T3, measured.** With a counter that was in the helpers only for the measurement (the file was put back from a copy afterwards, and `git diff` shows no trace of it): the largest number of passes of one wait in a passing run of the unit tests is **255** (`send`, “the peer to take the bytes of a connection”); the next is 6. The same in three runs on one thread and in one run in parallel; 106 waits a run. 100 000 is 392 times 255, above the 20 times that T3 asks for, so the constant stays. The number is of macOS; on Linux the buffers of a socket differ, and the margin is what covers that.

### Finding 7 of design review 1: what is bounded and what is not

Bounded beyond the list of T1: `Conn::open` (“a connection to the test server”), `Conn::request` (“the answer to a request on a connection of the test”), and the one direct wait on a task that is no server (`waiting` in `tests/server.rs`, “the answer of the command that was released”).

Not bounded, and left so: the tests that await `Client::post`, `Client::call` or `cli::run` in their own body (`tests.rs` and `tests/server.rs`), and the direct `UnixStream::connect`, `accept` and `readable` of a socket that the test itself owns. They are calls of the product or of Tokio in the body of a test and not helpers; T1 names five helpers, and wrapping every such call would change 150’s tests beyond “the helpers of section 8 with their call sites” (section 10). A server that never answers a well-formed request of the client would still hang those tests. Assumption A16; a P3 for the backlog if the reviewer wants them wrapped.

### Finding 8 of design review 1, and T4: what a green check does and does not say

`with_owner_a_peer_that_is_not_the_user_of_the_daemon_is_closed_unread` now returns first of all for the user id 0, before it opens a connection or starts a server, with a line on standard error that names the test and says why. The test harness of Rust has no skip at run time, so the test is counted as `ok` in that case, like the three of `tests/socket.rs` that 150 skips the same way.

So a reader of a green check can tell: for a run as any user but 0, that the test ran in full. A reader cannot tell from the count alone whether the run was as the user id 0; in such a run four unit tests of `pero-api` pass without asserting anything, and only `--nocapture` shows their four lines. The runs of this session were as a user that is not 0, so all of them ran in full here. The check on GitHub runs as a user that is not root either (1001, by design review 1); that was not run by me.

### Runs

Logs are in `target/dev1-154/`.

| Run | Result |
| --- | --- |
| `cargo test -p pero-acceptance --test api_stub --locked --no-run` | exit 0, no warning |
| The built `api_stub` binary under `perl -e 'alarm shift; exec @ARGV' 300`, three times | 59 passed, 0 failed each time, the same list of tests; 0.02 s to 0.04 s |
| The built unit test binary of `pero-api` under an alarm of 400 s | 59 passed, 0 failed, 1.4 s (44 before this task, 5 for the bounds, 10 for the stub) |
| `scripts/check.sh`, whole | exit 0, “all checks passed”; 1 921 tests in 50 results, 0 failed, 0 ignored (main alone: 1 847; plus 59 of `api_stub` and 15 unit tests). In it: `api_server` 48, `api_stub` 59, `skeleton` 43, the unit tests of `pero-api` 59 |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | exit 0 |
| `cargo build --workspace --locked` | exit 0 |
| `git diff --exit-code b4a1b5e HEAD -- tests/acceptance/tests/api_stub` | empty |
| `git diff --name-status origin/main...HEAD -- tests/acceptance/` | the 10 files of `api_stub`, nothing else |

No frozen test failed against the real stub at any point: the first run of the 59 was green, so no test was held against the specification as a suspect.

Checks by command, for the reviewer (cases 68 to 70, findings 1 to 3):

- `grep -rn "stub::" crates/pero/src crates/pero-api/src/server crates/pero-api/src/client.rs crates/pero-api/src/cli.rs`: nothing. `grep -rn "pero_access" …` over the same paths: nothing. `pero_workflow` is found in `crates/pero/src/backend.rs` and `crates/pero/src/tests.rs` only, which is the skeleton backend of 020, and not in `server/`, `client.rs` or `cli.rs`.
- `grep -rn "is visible to the caller\|needs the level\|no user has the user id" crates/pero-api/src/stub.rs`: nothing.
- `nm target/debug/pero` after the build, for the real binary (finding 2): 0 symbols with `8pero_api4stub`, 816 with `pero_api6server`, 0 with an item of `pero_access` (`11pero_access` followed by a path). 19 symbols carry the bare text `pero_access`: generic functions of `core` and `alloc` (`drop_glue`, `Argument::new_display`) that were compiled in that crate, as the review foresaw. The release build was not looked at.
- The texts `unsafe_code` and `target_os` are nowhere under `crates/pero-api/src`.

### Not run

- Linux, other than the linter for the Linux target. The check on GitHub runs at the publish.
- A run as the user id 0.
- `nm` on a release build of `pero`.
- The 96 seeded faults of the acceptance test author: their stand-in under `target/acc-154/` is gone (the build output was cleared before this session).

### Left behind

- `target/dev1-154/` in this worktree, 324 KB: the logs of the builds and the runs, and `tests.rs.keep`, the copy from which `tests.rs` was put back after the measurement. `cargo clean` removes it with the rest of `target/`.
- No process: `pgrep -fl 'pero_api-|api_stub-'` shows none with the path of this worktree. `rm` was not run, nothing was deleted in any other way, no process was signalled, and no `pero daemon` was started outside a test’s own temporary folder.

## Publish

Attempt 1. No code and no test was changed.

- Main at the publish: `ba6a6c4` (101-workflow-validate). It was merged into the task branch locally, without a conflict: merge commit `6279a0b`.
- The head that was checked: `6279a0b`.
- `scripts/check.sh`, whole, on macOS: exit 0, "all checks passed"; 2 106 tests in 51 results, 0 failed, 0 ignored (main alone: 2 032; plus 59 of `api_stub` and 15 unit tests of `pero-api`).
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0.
- `cargo build --workspace --locked`: exit 0.
- Freeze: `git diff --exit-code b4a1b5e HEAD -- tests/acceptance/tests/api_stub` is empty; against `origin/main` the branch adds the 10 files of `tests/acceptance/tests/api_stub/` and changes nothing else under `tests/acceptance/`.
- `Cargo.lock` differs from main by the two added lines `"pero-access",` and `"pero-workflow",`; the one manifest in the diff is `crates/pero-api/Cargo.toml`, with its two added lines.

Not run before the push: nothing on Linux, other than the linter for the Linux target, so the check on GitHub is the first run of this code on Linux; and nothing as the user id 0.

Left behind: `target/publish-154/` in this worktree, the logs of this publish. `cargo clean` removes it with the rest of `target/`.
