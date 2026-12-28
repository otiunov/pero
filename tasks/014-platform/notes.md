# 014-platform: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, and the section `## 014-platform` of `docs/open-questions.md`, with the assumptions B1 to B10, one question for 120-wrapper-run and two notes for the person.

### What was checked, and where

Everything below ran on 2026-12-27 on macOS 27 on Apple silicon, with the pinned toolchain 1.101.0, in a throwaway workspace: a prototype of the interface of section 5, and the test cases of kinds A and U written out as tests.

- The prototype passes `cargo clippy --all-targets -- -D warnings` with the lint tables of the root `Cargo.toml`, with `#![deny(clippy::undocumented_unsafe_blocks)]`, and with `libc`, `pero-contracts`, `thiserror` and `tokio` (feature `time`) as its only dependencies.
- An `unsafe` block without its `// SAFETY:` comment fails with “unsafe block missing a safety comment”; one without `#[allow(unsafe_code)]` fails with “usage of an `unsafe` block”.
- Every expected value of the cases of kind A and U was produced by the prototype. The process and signal tests ran forty times in a row; every run finished in under 0.1 seconds and left no process behind.
- Measured: `write_atomic` of 1 KiB takes 4.8 ms with the flush to disk and 0.44 ms without; `process_start` 1.7 µs; `user_by_uid` 0.1 ms.

Three things the prototype taught, which are now in the specification:

- macOS answers “not permitted” to a signal for a group whose processes have all ended and are not collected yet, and to `proc_pidinfo` for a process of another user. Statements SG6, PS6 and PS9 follow from that.
- On macOS a signal for a group can miss a process that is being created at that moment: 1 time in 300 with the first test script, which made one test run take 30 seconds. The script of case 47 prints its line after its last `&`, and 600 rounds with it missed nothing. Statement SG4, the note for 120 and case 82 follow from that.
- A sleep written as an `async` block around `tokio::time::sleep` reads the time only after a timer has fired. Statements SC2 and FC5 ask for a read at every poll, as `ManualClock` does, so the sleep is a future written by hand; cases 13 and 23 tell the two apart.

### What was not checked

This paragraph describes iteration 1. Since iteration 2 the Linux branch is type-checked and linted on the Mac; see “Design, iteration 2” below.

No Linux machine was at hand: Docker was not running, and the toolchain has no Linux target installed. Nothing of the Linux branch was compiled or run. What the specification says about Linux comes from the documentation of the kernel and of glibc; `test-cases.md` lists, under “What only one system can check”, the cases whose Linux expectation GitHub Actions checks first.

### Scratch files

- `target/design-probe-014/` in the task worktree: the throwaway workspace, 180 KB of sources after `cargo clean` there. It is under `target/`, ignored by git, and goes with the next `cargo clean` in the worktree. It is not the implementation: the developer writes the crate from `spec.md`.

### Leftovers

Cannot be removed without `rm`:

- `/private/tmp/claude-502/s/192299795534/scratchpad/sys-mod-backup-014.rs`: 7 KB, a backup copy of one file of the prototype, in the system temp directory.

## Design, iteration 2

Changed after `design-review-1.md` (verdict: changes requested, two P2 and nine P3): `spec.md`, `test-cases.md`, the section `## 014-platform` of `docs/open-questions.md`, and this file.

### How each finding was resolved

| Finding | Level | Resolution |
| --- | --- | --- |
| 1. The Linux half has no local check that matches what the Linux runner runs | P2 | Resolved. New statement W5: `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` exits with 0, with `aarch64-apple-darwin` on a Linux machine. Section 8, “The other system, before the push”, makes it a required step of the developer (before every hand-over), the code reviewer (every iteration) and the integration tester, with the line each writes, and with “not checked” for a machine without the target. Test case 83 is that command in place of `cargo check`. Section 3.3 asks the acceptance test author to lint the tests for both systems against the stub. Section 2, the first paragraph of `test-cases.md`, this file and the note for the person now say that the Linux branch is type-checked and linted locally and that only its run waits for the runner |
| 2. The flush before the rename is not asked for by the rule, and its cost is not judged against the start budget | P2 | Resolved by dropping the flush. Decision D12 gives the reason and the arithmetic against the start budget. AW2 and AW8 no longer flush; new statement AW11 says what the death of the process leaves and that nothing is promised after a crash of the whole machine; new rule L6 and test case 77 keep `sync_all` and `sync_data` out of the crate; new test case 84 kills a writer in the middle and checks what it leaves; test case 73 is reversed. Section 11 tells 110, 111, 120, 212 and 221 that a file they cannot read is to be expected after such a crash, and the note for 020 lost its remark on the price. B8 and the note for the person in `docs/open-questions.md` say what is lost, what the flush would cost and how to overrule |
| 3. Case 52 may test nothing on Linux | P3 | Resolved. Test case 52 runs `ps` with one `-o` for each column: `-A -o pid= -o ruid= -o uid=`. On macOS both forms print the same three columns |
| 4. Case 2 as written fails the linter | P3 | Resolved. Test case 2 writes `<SystemClock as Default>::default()`. In the prototype that form passes the lint with warnings as errors for macOS and for Linux, and `SystemClock::default()` fails it with “use of `default` to create a unit struct” |
| 5. The soundness conditions are not in one place | P3 | Resolved, because the code rule asks for a written reason next to every `unsafe`: section 9 has the table “What makes each foreign call sound”, with one row for each of the seven calls and three conditions that hold for all. It holds the two conditions that were written nowhere (`pw_name` and `gr_name` are copied before their buffer is grown, dropped or reused; after `getgrouplist` returns -1 the count is not used) and the one that was only in case 60 (the host name may have no zero byte). L2 and test case 78 refer to it |
| 6. Case 41 contradicts PS6 where `/proc` hides other users’ processes | P3 | Resolved. The Linux branch of test case 41 expects `Ok(_)` or `Err(ProcessError::NotPermitted { .. })` from `process_start`, as PS6 allows. No statement of the specification changed |
| 7. A stale temporary file can break AW3 and AW5 | P3 | Not changed: backlog, as the main session said |
| 8. The text of a process start must not change for a live process between versions | P3 | Partly. The note for 012 in section 11 and B1 in `docs/open-questions.md` now say that the contract is settled, that it stores the text unchecked and that the pattern is a rule of this crate alone. The sentence for PS3 is left for the backlog |
| 9. A relative path in `PERO_TEST_CLOCK` | P3 | Not changed: backlog |
| 10. SC7 can have a test | P3 | Not changed: backlog |
| 11. PS5 on Linux and a first thread that has ended | P3 | Not changed: backlog |

Findings 3, 4 and 6 are in test cases of kind A, which step 2a turns into frozen tests as they are written. The first commit of this iteration left them for the backlog; the main session then asked for them before design review 2, and a second commit made the three changes in `test-cases.md`. `spec.md` did not change for them.

### The decision on the flush

The person had been told of the cost and had not decided. By the rule of `CLAUDE.md` the simplest decision that does not contradict the concept was taken: `write_atomic` flushes nothing. The concept and the design rule ask for a temporary file and a rename, so that a half-written file never exists when the daemon dies mid-write; the rename alone gives that, and test case 84 checks it. What is lost is protection against a crash of the whole machine, which the concept does not ask for. What the flush would cost is almost half of the start budget on a first start with 100 workflows. It is assumption B8, with a note for the person who can overrule it.

### What was checked in iteration 2

On the same machine as iteration 1, with the target `x86_64-unknown-linux-gnu` installed for the pinned toolchain. Nothing ran on Linux.

- The command of W5 passes on the task branch as it is before development.
- `cargo clippy -p pero-platform --all-targets --target x86_64-unknown-linux-gnu -- -D warnings` passes for the prototype without the flush, and so does the same lint for macOS. The whole prototype workspace, with the cases written out as tests, type-checks for Linux.
- For a target that is not installed Cargo stops with ``error[E0463]: can't find crate for `core` ``, the note “the `<target>` target may not be installed”, and exit code 101. Tried with `aarch64-unknown-linux-gnu`.
- Measured in a release build, three runs: 200 writes of 1 KiB to one name take 37 to 53 ms without the flush and 0.79 to 0.90 s with it; 100 new files of 2 KiB take 15 to 18 ms without and 0.44 to 0.47 s with. `process_start` takes 1.4 to 2.5 µs and `user_by_uid` about 0.1 ms.
- Test case 84 written out as a test: eight runs of 40 rounds passed, seven of them in under half a second and one in 1.1 seconds; the kill left the temporary file behind in 13 to 23 of 40 rounds. The same check caught a writer that writes in place, without the rename, in 15 to 23 of 40 rounds. A child that nobody kills ends after 19 seconds.
- All other tests of the prototype still pass without the flush.
- Read in the manual pages of macOS: `getgrouplist` returns -1 for a list that is too small, `gethostname` leaves the name without a zero byte when the space is too small, and `getpwuid_r` and `getgrgid_r` set the result to null when nothing is found or an error occurs.

Not checked: the command of W5 for a Linux machine, with `--target aarch64-apple-darwin`; what a crash of the whole machine leaves on any file system. The statement about ext4 in the note for the person comes from the kernel documentation.

### Scratch files of iteration 2

- `target/design-probe-014/`: the prototype now writes without the flush, and it has two more test files, `accept/tests/noflush.rs` (the measurement) and `accept/tests/killed.rs` (test case 84). As before, it is not the implementation.
- `target/aarch64-unknown-linux-gnu/`: build output of the try with a target that is not installed. It goes with the next `cargo clean` in the worktree.

No new leftover outside `target/`.

## Design review 2

The verdict and the findings are in `design-review-2.md`, which also lists the scratch files of the review under `target/`.

### Leftovers

Cannot be removed without `rm`, in the system temp directory:

- `/private/tmp/claude-502/s/192299795534/scratchpad/ps-multi.txt`: 13 KB, the output of `ps` in the form of test case 52.
- `/private/tmp/claude-502/s/192299795534/scratchpad/ps-comma.txt`: 13 KB, the output of `ps` in the form with commas.
- `/private/tmp/claude-502/s/192299795534/scratchpad/bins.txt`: 1 KB, a list of the test executables of the prototype.

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` at commit 898981d, without any code of the crate. The designer’s prototype and the probes of the reviews under `target/` were not opened. Nothing in the specification was missing for a test.

### Files to freeze

Added or changed under `tests/acceptance/`:

- `tests/acceptance/Cargo.toml` (changed): the three lines of section 3.3 under `[dev-dependencies]`, each in its alphabetical place, and nothing else.
- `tests/acceptance/tests/platform/main.rs` (added): the module list of the one test target, `platform`.
- `tests/acceptance/tests/platform/support.rs` (added): the conventions of `test-cases.md` as helpers, no tests.
- `tests/acceptance/tests/platform/skeleton.rs` (added)
- `tests/acceptance/tests/platform/system.rs` (added)
- `tests/acceptance/tests/platform/system_clock.rs` (added)
- `tests/acceptance/tests/platform/file_clock.rs` (added)
- `tests/acceptance/tests/platform/clock_from_env.rs` (added)
- `tests/acceptance/tests/platform/process.rs` (added)
- `tests/acceptance/tests/platform/signal.rs` (added)
- `tests/acceptance/tests/platform/users.rs` (added)
- `tests/acceptance/tests/platform/atomic_write.rs` (added)
- `tests/acceptance/tests/platform/workspace.rs` (added)

`tests/acceptance/src/lib.rs` and `Cargo.lock` are unchanged. The helpers need `pero-platform` and `pero-contracts`, which are dev-dependencies, so they live in `support.rs` of the test target, as in task 010.

Run them with `cargo test -p pero-acceptance --test platform`.

### What the developer must add before the workspace loads

Since this commit no `cargo` command works on the task branch, `cargo fmt` included: Cargo stops with ``error inheriting `pero-platform` from workspace root manifest's `workspace.dependencies.pero-platform` ``. That is what section 3.3 of the specification expects. The workspace loads again once the developer has added:

1. The crate `crates/pero-platform`, with the manifest of section 4.
2. The two lines of section 3.1 in `[workspace.dependencies]` of the root `Cargo.toml`: `pero-platform = { path = "crates/pero-platform" }` after the line of `pero-ops`, and `libc = { version = "0.2.192", default-features = false }` after the line of `jsonschema`.
3. `Cargo.lock`, updated by Cargo. It was not touched in this step, because Cargo cannot run.

The row of section 3.2 in `CLAUDE.md` is not needed for the build; test case 75 checks it.

The developer adds nothing to `tests/acceptance/Cargo.toml`. This step added all of it:

```toml
pero-platform = { workspace = true }
tempfile = { workspace = true }
tokio = { workspace = true, features = ["macros", "rt", "test-util"] }
```

Task 011 adds `jsonschema = { workspace = true }` one line above `pero-contracts`; if the merge with main shows a conflict there, the lines of both sides are kept (section 10).

### The tests

64 test functions: 62 for the 62 cases of kind A (1 to 3, 5, 7 to 12, 18 to 30, 32 to 41, 46 to 52, 54 to 57, 59, 61 to 72, 74 to 77, 84), and two helpers that are not test cases. The number in a test name is the number of the test case it covers.

| File | Test | Case |
| --- | --- | --- |
| `skeleton.rs` | `skeleton::case_01_the_crate_root_exports_every_item_of_section_5` | 1 |
| | `skeleton::case_02_the_types_have_the_derives_and_the_bounds_of_section_5` | 2 |
| | `skeleton::case_03_every_error_prints_the_text_of_section_5_and_keeps_its_source` | 3 |
| `system.rs` | `system::case_05_the_platform_is_the_system_that_uname_names` | 5 |
| | `system::case_59_the_host_name_is_what_uname_prints` | 59 |
| `system_clock.rs` | `system_clock::case_07_now_is_the_wall_clock_of_the_system` | 7 |
| | `system_clock::case_08_a_sleep_that_is_due_completes_at_its_first_poll_without_a_runtime` | 8 |
| | `system_clock::case_09_a_pending_sleep_is_woken_once_in_every_longest_timer_wait` | 9 |
| | `system_clock::case_10_a_pending_timer_is_kept_and_the_waker_of_the_latest_poll_is_woken` | 10 |
| | `system_clock::case_11_the_timer_is_set_for_the_time_that_is_left` | 11 |
| | `system_clock::case_12_the_largest_duration_and_the_latest_deadline_do_not_panic` | 12 |
| `file_clock.rs` | `file_clock::case_18_now_is_what_the_file_says_at_every_call` | 18 |
| | `file_clock::case_19_a_file_that_cannot_be_read_keeps_the_last_time` | 19 |
| | `file_clock::case_20_clones_read_the_same_file_and_share_the_last_time` | 20 |
| | `file_clock::case_21_open_fails_for_a_file_that_cannot_be_read_or_holds_no_timestamp` | 21 |
| | `file_clock::case_22_a_sleep_that_is_due_completes_at_its_first_poll_without_a_runtime` | 22 |
| | `file_clock::case_23_real_time_alone_completes_nothing_and_the_file_is_read_at_every_poll` | 23 |
| | `file_clock::case_24_a_pending_sleep_is_woken_within_two_poll_intervals` | 24 |
| | `file_clock::case_25_sleep_fixes_its_deadline_when_it_is_called` | 25 |
| | `file_clock::case_26_a_task_that_sleeps_finishes_once_the_file_shows_the_deadline` | 26 |
| | `file_clock::case_27_the_largest_duration_does_not_panic` | 27 |
| `clock_from_env.rs` | `clock_from_env::case_28_with_the_variable_set_the_clock_reads_the_file` | 28 |
| | `clock_from_env::case_29_with_the_variable_set_a_bad_file_is_an_error_and_never_the_system_clock` | 29 |
| | `clock_from_env::case_30_without_the_variable_the_clock_is_the_system_clock` | 30 |
| | `clock_from_env::helper_print_the_clock_of_this_process` | The child of cases 28 to 30; no case |
| `process.rs` | `process::case_32_a_process_id_is_a_number_from_one_to_the_largest_id` | 32 |
| | `process::case_33_ids_print_as_decimal_order_as_numbers_and_know_the_own_process` | 33 |
| | `process::case_34_the_text_of_a_process_start_is_kept_as_it_is` | 34 |
| | `process::case_35_any_other_text_is_not_a_process_start` | 35 |
| | `process::case_36_the_own_process_has_a_start_that_stays_the_same` | 36 |
| | `process::case_37_the_text_is_what_the_system_records_for_the_process` | 37 |
| | `process::case_38_a_child_is_alive_until_it_has_ended` | 38 |
| | `process::case_39_an_id_that_no_process_has_is_not_running` | 39 |
| | `process::case_40_a_process_that_has_ended_and_is_not_collected_is_not_running` | 40 |
| | `process::case_41_a_process_that_may_not_be_inspected_is_not_alive` | 41 |
| `signal.rs` | `signal::case_46_a_signal_for_a_process_ends_it_with_that_signal` | 46 |
| | `signal::case_47_a_signal_for_a_group_reaches_every_process_of_the_group` | 47 |
| | `signal::case_48_a_signal_for_a_process_does_not_touch_the_other_members_of_its_group` | 48 |
| | `signal::case_49_an_id_that_no_process_has_is_an_outcome_and_not_an_error` | 49 |
| | `signal::case_50_process_1_and_its_group_are_never_signalled` | 50 |
| | `signal::case_51_a_process_or_a_group_that_has_ended_and_is_not_collected_gives_no_error` | 51 |
| | `signal::case_52_a_process_of_root_may_not_be_signalled_by_another_user` | 52 |
| `users.rs` | `users::case_54_the_current_user_id_is_the_one_that_id_prints` | 54 |
| | `users::case_55_the_current_user_has_the_name_and_the_groups_that_id_prints` | 55 |
| | `users::case_56_root_has_the_name_and_the_groups_that_id_prints` | 56 |
| | `users::case_57_a_user_id_that_no_user_has_gives_nothing` | 57 |
| `atomic_write.rs` | `atomic_write::case_61_the_file_holds_exactly_the_bytes_and_no_temporary_file_is_left` | 61 |
| | `atomic_write::case_62_the_old_content_stays_in_every_other_name_of_the_old_file` | 62 |
| | `atomic_write::case_63_a_temporary_file_of_an_interrupted_write_does_not_stand_in_the_way` | 63 |
| | `atomic_write::case_64_a_symbolic_link_is_replaced_and_its_target_is_not_changed` | 64 |
| | `atomic_write::case_65_the_written_file_has_the_permissions_of_a_new_file` | 65 |
| | `atomic_write::case_66_a_path_without_a_file_name_is_refused_and_nothing_is_written` | 66 |
| | `atomic_write::case_67_a_missing_folder_is_not_created` | 67 |
| | `atomic_write::case_68_a_folder_that_holds_the_temporary_name_stays_with_what_is_in_it` | 68 |
| | `atomic_write::case_69_a_folder_that_may_not_be_written_keeps_the_old_file` | 69 |
| | `atomic_write::case_70_a_folder_at_the_path_fails_the_rename_and_stays_as_it_is` | 70 |
| | `atomic_write::case_71_a_file_name_that_leaves_no_room_for_the_temporary_name_cannot_be_written` | 71 |
| | `atomic_write::case_72_a_reader_never_sees_a_missing_file_or_a_part_of_one` | 72 |
| | `atomic_write::case_84_a_writer_that_is_killed_leaves_a_whole_file` | 84 |
| | `atomic_write::helper_write_one_file_over_and_over` | The child of case 84; no case |
| `workspace.rs` | `workspace::case_74_the_root_manifest_lists_the_crate_and_libc` | 74 |
| | `workspace::case_75_the_crate_table_of_claude_md_has_the_row_of_the_crate` | 75 |
| | `workspace::case_76_the_manifest_of_the_crate_is_the_one_of_section_4` | 76 |
| | `workspace::case_77_the_source_of_the_crate_follows_the_rules_of_section_4` | 77 |

The two helpers are started by their cases as a child process, the test executable itself with `--exact <name> --nocapture --test-threads=1`, so their names are part of what is frozen. In an ordinary run each returns at once, because its marker variable (`PERO_ACCEPTANCE_014_PRINT_CLOCK`, `PERO_ACCEPTANCE_014_WRITE_TO`) is not set.

### Before the developer runs them: cases 50 and 52

- Case 50 calls `send_signal` for process 1 and for group 1. A signal for group 1 that reached the system would be `kill(-1, …)`, which goes to every process the user may signal. Write the refusal of SG3 before running the tests. The test calls the process before the group and ends at the first answer that is not `Protected`, so an implementation with no refusal at all fails before the call for the group; an implementation that refuses only the process does not.
- Case 52 sends the termination signal to a process of root, as the case says. It returns at once when `current_uid()` is 0.

### Choices where a test case left one

Each is the one that does not depend on how busy the machine is, or the literal reading.

- `ended(pid)`: polls until `process_start(pid)` is `Ok(None)`. Any other answer, an error included, counts as “not yet” and the loop goes on; after ten million rounds the test fails and prints the last answer. The case does not say that an error ends the wait.
- Case 72: the writes begin after the reader has read once (a channel, so an event and not a duration), so the reader is running when the first write comes. The test asserts nothing about how many reads there were. The results of the writes are looked at after the flag is set and the reader is joined, so a failed write cannot leave the reader running.
- Case 84: written as the case says, with 40 rounds and 200 calls of `yield_now` times the number of the round. The child flushes its standard output after the line `CHILD started`; the test keeps its end of the pipe open until the child is collected.
- A child that a test starts is held in a guard that kills and collects it when the test ends early. The helper processes `sleep` and `true` get no standard input, output or error of the test, so a `sleep 30` that is left over cannot hold the output of the test run open.
- Case 50: the order of the calls, as said above.
- Case 55 and 56: when `id -Gn` or `id -gn` cannot be run, its output counts as empty, and the comparison decides. The lists are compared as the case says, sorted and without removing repeated pieces.
- Case 75: the row is compared as a whole line, with its indentation of two spaces, and so is the row of `pero-contracts` before it.
- Case 77: “contains the line” is a line that equals the text after the whitespace around it is removed.
- Case 7: the time of the last change is `Metadata::modified()`, in whole milliseconds since 1970.
- Case 59: `uname -n` that cannot be run fails the test; both systems have it.

### Where a test asserts more than the row of its case

The extra comes from the statement or the section that the case checks.

- Case 1, G1 and section 5: the eight functions are assigned to function pointers with the signatures of section 5, so a changed signature fails to compile.
- Case 2, “derives are listed in full”: the derives of `Platform`, `Pid`, `Signal`, `SignalTarget`, `SignalOutcome`, `ProcessStart`, `User`, `PidError`, `ProcessStartError`, `SystemClock` and `FileClock` are asserted as bounds.
- Case 50, SG2: `pid()` is also read for `SignalTarget::Process`.
- Case 56, US3: the groups of root are also checked for order and repeats, as in case 55.
- Case 71, AW1: the file with the name of 250 bytes is read back.
- Case 76, W2: the two entries of `dev-dependencies` are checked for `workspace = true` too.

### How the tests were checked

The crate does not exist yet. So the tests were checked in a scratch workspace under `target/` (see “Scratch files” below): the root `Cargo.toml` and `CLAUDE.md` with the lines of section 3, a copy of `crates/pero-contracts` and of the acceptance crate, and a throwaway implementation of section 5 that I wrote from the specification. It is not the crate of the task, nobody reviewed it, and the developer writes the crate from `spec.md`.

There, on the pinned toolchain 1.101.0, on macOS 27 on Apple silicon with 12 cores:

- `cargo test -p pero-acceptance --test platform`: 64 passed. The 92 tests of `contracts_foundation` still pass next to them.
- `cargo clippy --workspace --all-targets -- -D warnings` passes, and so does the same command with `--target x86_64-unknown-linux-gnu`, which is the command of W5. `cargo build --workspace` prints no line with “unused”.
- `rustfmt --edition 2024 --check` passes on the real files, and `cargo fmt --all -- --check` reports nothing for the copy of the acceptance crate.
- 53 deliberate defects in the throwaway implementation and in the copied root files, one at a time: each made at least one test fail. They cover every group of cases: the timers of both clocks, the test clock file, `clock_from_env`, the range of `Pid`, the text of `ProcessStart`, liveness, both signals and both targets, the exception of SG6, users and groups, the host name, every statement of the atomic write that has a case, and cases 74 to 77. Two more changed no test result, because on this machine they change no behaviour: a host name in upper case (the host name here has no lower-case letter), and a macOS reading without the check for `SZOMB` (this macOS answers “no such process” for a process that has ended and is not collected, before the status is looked at).
- A writer that writes in place, without the rename, fails case 84 in its first round, and failed case 72 in six of seven runs.
- A signal for a group that reaches only the leader fails cases 47 and 48; case 47 then ends after 30 seconds, when the `sleep 30` ends, as section 8 says.
- Repeated on the idle machine: 600 runs of everything but case 84, all passed, each in 0.07 to 0.34 s, and no `sleep` was left behind; 30 runs of case 84 alone, all passed, each in 0.27 to 0.40 s; 20 runs of the whole target, each in 0.33 to 0.39 s.

### What ran here and what was only written

- All 64 tests ran on macOS, against the throwaway implementation.
- Nothing ran on Linux. The acceptance crate uses no `cfg(target_os)`, so no test is compiled for one system only: every test was type-checked and linted for Linux, with the command of W5. What was only written is the Linux branch inside two tests, case 37 (the text compared with `/proc`) and case 41 (`Ok(_)` or `NotPermitted`), and the Linux behaviour behind the cases that `test-cases.md` lists under “Linux branch”: 36, 38, 39, 40, 51, 52, 55 and 56. GitHub Actions runs them first when the task is published.
- Not root: cases 41, 52 and 69 ran with their assertions here. As root they return at once.

### For the main session: case 84 and case 82 (design review 2, finding 12)

Case 84 is written as `test-cases.md` states it. Its verdict was stable. Its duration depends on the load of the machine, as finding 12 says, and I measured the same:

- Idle: 0.27 to 0.40 s for case 84, 0.33 to 0.39 s for the whole target.
- With 24 busy processes on the 12 cores: the whole target took 3.8 to 22.1 s in ten runs, seven of them above the 10 seconds of case 82. Case 84 alone took 5.8 to 19.0 s; everything else together took 0.2 to 0.5 s under the same load.
- All 13 runs under load passed, which is 520 rounds of case 84.

So under load case 82 can report a slow run that no code caused. Case 82 is of kind C and is not frozen; case 84 is, and it can be made lighter only through specification review, with fewer rounds as finding 12 proposes. Two places of case 84 depend on a duration in principle and did not fail in any run: the 200 calls of `yield_now` times the round number choose the moment of the kill, and a child that nobody kills ends by itself after 100 000 writes, so a round fails if the test is held up for longer than the child needs for all of them, about 20 seconds on this machine.

Finding 15 is about case 83, of kind C; no acceptance test depends on it.

### Scratch files

- `target/acceptance-probe-014/` in the task worktree, 428 KB after `cargo clean` there: the scratch workspace described above, with the throwaway implementation in `crates/pero-platform/` and the script `mutate.py` that applied the deliberate defects. It is under `target/`, ignored by git, and goes with the next `cargo clean` in the worktree. It is not a leftover.
- Nothing was written outside `target/`. The tests create their own temporary folders and remove them. The 24 busy processes of the measurement under load were stopped by their process ids.

## Development, iteration 1

Written from `spec.md` alone; the prototype and the probes under `target/` were not opened and went with one `cargo clean` in the worktree once the workspace loaded.

### What was done

- The crate `crates/pero-platform`, with the manifest of section 4 and the files of its table: `lib.rs`, `os.rs`, `clock.rs`, `process.rs`, `signal.rs`, `user.rs`, `host.rs`, `fs.rs`, `sys/mod.rs`, `sys/linux.rs`, `sys/macos.rs`, `sys/procfs.rs`.
- The root `Cargo.toml`: the two lines of section 3.1. `CLAUDE.md`: the row of section 3.2. `Cargo.lock`: updated by Cargo alone (no `cargo update`); it gained `pero-platform`, `tokio`, `tokio-macros`, `pin-project-lite`, `tempfile` and what `tempfile` needs (`fastrand`, `once_cell`, `rustix`, `bitflags`, `errno`, `linux-raw-sys`, `windows-link`, `windows-sys`).
- Nothing under `tests/acceptance/` was touched: `git diff --exit-code 22cb969 HEAD -- tests/acceptance/` is empty. No acceptance test defect was found.

### Results

- `scripts/check.sh`: exit 0. Acceptance tests: `platform` 64 passed, `contracts_foundation` 92 passed. Unit tests: `pero-platform` 31 passed, `pero-contracts` 48 passed.
- Lint for `x86_64-unknown-linux-gnu` (W5, test case 83), run after `scripts/check.sh`: `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` exited with 0.
- Test case 81: `cargo build --workspace --locked 2>&1 | grep -c "unused"` prints 0.
- Test case 82: ten runs of `cargo test -p pero-acceptance --test platform` in a row, all 64 passed each time, in 0.35 to 0.39 s. No slow run, so nothing was repeated. No `sleep 30` was left behind.
- Nothing ran on Linux. The Linux branch (`sys/linux.rs`, `sys/procfs.rs`, the type of the group list) was linted for the Linux target and read; the unit tests of `procfs.rs` run on the Mac against a folder.

### The kind U cases and their unit tests

| Case | Unit test |
| --- | --- |
| 13 | `clock::tests::case_13_the_time_is_read_at_every_poll_and_a_jump_is_noticed_within_the_longest_wait` |
| 14 | `clock::tests::case_14_a_clock_that_is_set_back_keeps_the_sleep_waiting` |
| 15 | `clock::tests::case_15_the_timer_is_set_for_the_time_that_is_left` |
| 16 | `clock::tests::case_16_a_system_time_becomes_a_timestamp_within_the_range` |
| 42 | `sys::procfs::tests::case_42_the_start_is_the_boot_id_and_field_22` |
| 43 | `sys::procfs::tests::case_43_other_stat_lines_that_are_read` (parts a to d) |
| 44 | `sys::procfs::tests::case_44_what_cannot_be_read_is_an_error_and_not_a_dead_process` (parts a to e; e returns when the user is root) |

The time source of cases 13 to 15 is a `pero_contracts::ManualClock` that the test sets; the tests run under the paused Tokio timer and never await the sleep.

### For the reviewer

- **SG3 is kept twice.** `send_signal` refuses the id 1 first (`signal::is_protected`), before anything else. `sys::kill` computes its number with `sys::kill_argument`, which gives nothing for the id 1, and checks the number once more against -1, 0 and 1; its answer `KillAnswer::Refused` becomes `SignalError::Protected`. Both guards have unit tests that are pure functions and do not reach the system: `signal::tests::process_one_and_its_group_are_protected`, `sys::tests::the_id_one_has_no_number_for_kill`, `sys::tests::the_number_for_kill_is_the_id_or_its_negation_and_never_near_zero`. No build without the refusal was ever run.
- **Finding 14 of design review 2** is followed: the `passwd`, the `group` and the `proc_bsdinfo` are `MaybeUninit::zeroed()`, the result pointer of the two lookups is null before the call, and the fields are read through the result pointer.
- **The waiting loop** (`clock::WaitUntil`) holds its deadline, its time source, its timer and one more small value, the rule for the length of the timer (`TimerWait`: the time that is left with a longest wait, or a fixed interval), so that both clocks share the one loop of L5.
- **The system time and the timer** are used in three functions of `clock.rs` with the `allow` and its reason: `system_now`, `new_timer`, and nothing else. The unit tests use `tokio::time::advance` only, which is not a disallowed method.
- Small decisions where the specification is silent, none of which changes a statement: a user entry whose name pointer is null gives `UserError::Lookup`; a group entry whose name pointer is null is a group without a name and is left out (US3); the primary group id of the user is added to the group list before the names are looked up, so it is there whatever the system's list holds; a timer that fires at its first poll wakes the sleep at once and is not kept; on macOS a `proc_pidinfo` that writes some bytes but not the whole structure is `ProcessError::Os`; `Pid::current()` trusts the id that `std::process::id()` gives.
- The group list of `getgrouplist` has the type `gid_t` on Linux and `c_int` on macOS; the two modules give the type and the two conversions, without an `as` cast.

### Scratch files

- `target/check-014.log` in the worktree: the output of `scripts/check.sh`. It goes with the next `cargo clean`.
- Nothing was written outside `target/`. No leftover.

## Development, iteration 2

One job: bring the latest main (4fe2eb6, with task 011-contracts-workflow) into the branch and let Cargo complete `Cargo.lock`. No source file was changed by hand; `git diff 1b969ce HEAD -- crates/pero-platform` is empty.

### What was done

- `git fetch origin`, then `git merge origin/main`. The only conflict was `Cargo.lock`; `docs/open-questions.md` and `tests/acceptance/Cargo.toml` merged by themselves. The merge commit is 724d6ee.
- `Cargo.lock`: `git checkout --theirs Cargo.lock` (the file of origin/main), then `cargo metadata --format-version 1`, without `--locked`. Cargo reported "Locking 9 packages" and nine `Adding` lines. No `cargo update`, no edit by hand.

### The lock file, compared

Packages are counted as pairs of name and version.

| File | Packages |
| --- | --- |
| origin/main (4fe2eb6) | 125 |
| the branch before the merge (1b969ce) | 88 |
| the merged file | 135 |

- **Against origin/main: entries were only added.** All 125 packages of main are in the merged file with the same version. Ten were added: `errno 0.3.15`, `fastrand 2.5.0`, `linux-raw-sys 0.12.1`, `pero-platform 0.1.0`, `rustix 1.1.7`, `tempfile 3.27.0`, `tokio-macros 2.7.2`, `windows-link 0.101.0`, `windows-sys 0.61.2`, `windows-sys 0.101.0` (nine from the registry, which Cargo listed, and the workspace member). One line of main changed its text and not its meaning: in the dependencies of `parking_lot_core`, `"windows-link"` became `"windows-link 0.2.1"`, because the file now holds two versions of `windows-link` and Cargo has to name the one it means. `windows-link 0.2.1` itself is unchanged.
- **Against 1b969ce: no version changed.** All 88 packages the branch had are in the merged file with the same version; the ten above came back with exactly the versions they had. 47 packages are new to the branch, and every one of them is a package of main. The lines that differ for a package the branch already had are again the naming of one of two versions: seven `"syn"` became `"syn 3.0.11"`, because main brings `syn 2.0.119` beside it.

### Results

- `scripts/check.sh`: exit 0. Acceptance tests: `platform` 64 passed, `contracts_foundation` 92 passed, `contracts_workflow` 74 passed. Unit tests: `pero-platform` 31 passed, `pero-contracts` 80 passed.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0.
- `cargo build --workspace --locked`: exit 0, no "unused" line, so the lock file is complete.
- Each of the three ran under `timeout 600`.

### The acceptance tests

Nothing under `tests/acceptance/` was touched by this session. The merge brought the tests of 011 and its one line in the manifest:

- `git diff 22cb969e26f6a25aadc5a3a83523c59e3304b4a2 HEAD -- tests/acceptance/Cargo.toml` shows one added line, `jsonschema = { workspace = true }`, which is the line of 011 on main.
- `git diff --name-status origin/main...HEAD -- tests/acceptance/` shows `M tests/acceptance/Cargo.toml` and the twelve added files of `tests/acceptance/tests/platform/`, the same set as before the merge.

### Safety

The refusal SG3 is as reviewed: `signal.rs` and `sys/` are unchanged, and the only things that ran are the reviewed tests through `scripts/check.sh`.

### Scratch files

- In `target/` of the worktree: `check-014.log`, `lint-linux-014.log`, `build-locked-014.log`, `lock-014.log`, `lock-main.txt`, `lock-old.txt`, `lock-new.txt`. They go with the next `cargo clean`.
- Nothing was written outside `target/`. No leftover.

## Code review 2

The verdict and the findings are in `code-review-2.md`, which also lists the scratch files of the review under `target/`.

### Leftovers

Cannot be removed without `rm`, in the system temp directory. The review wrote neither on purpose: the tooling keeps the output of a command that runs in the background there.

- `/private/tmp/claude-502/-Users-otiun-Projects-20k-experiment-pero/cd09c99c-bfc4-40bd-acd7-1a98cde6c20c/tasks/b7193wpfk.output`: 158 bytes, the last lines of the run of `scripts/check.sh`.
- `/private/tmp/claude-502/-Users-otiun-Projects-20k-experiment-pero/cd09c99c-bfc4-40bd-acd7-1a98cde6c20c/tasks/bcu9rzv8t.output`: 338 bytes, the last lines of the lint and build runs.

## Publish, attempt 1

No code and no test was changed in this step.

- Merge: `git merge origin/main` (b67fbc8, with tasks 012-contracts-state and 015-contracts-log) into 09a40dd was clean, with no conflict. Merge commit f2baaf1. `Cargo.lock` did not change.
- `scripts/check.sh`: green, "all checks passed".
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: green.
- `cargo build --workspace --locked`: green. `git status` was clean after the builds.
- Frozen acceptance tests: no difference from 22cb969 in `tests/acceptance/tests/platform/`; `tests/acceptance/Cargo.toml` differs by the one added line `jsonschema = { workspace = true }`, which came from main; compared with origin/main the branch changes `tests/acceptance/Cargo.toml` and adds the 12 files in `tests/acceptance/tests/platform/`, nothing else.
- Scratch files, in `target/publish-014/` of the worktree: `check.log`, `clippy-linux.log`, `build.log`. They go with the next `cargo clean`. No leftover outside `target/`.
