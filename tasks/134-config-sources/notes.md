# 134-config-sources: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, and the section `## 134-config-sources` of `docs/open-questions.md` (twenty-one assumptions, A1 to A21, and nine entries for the person).

### What to know first

- The task adds two functions to `pero-config`: `scan_space`, which reads the sources and the workflow files of a space folder, and `resolve_workdir`, which finds the folder of a working directory. With them come `WorkflowFile::read`, `SpaceScan::hides` and `SpaceScan::same_as`, three types and four error enums.
- No dependency is new. `crates/pero-config/Cargo.toml`, `Cargo.lock` and `tests/acceptance/Cargo.toml` do not change. The crate gets no Tokio and nothing of `pero-platform`: the functions are synchronous and use `std` only, and the caller chooses the thread (spec D3, D4).
- The task does not wait for 101 and does not depend on `pero-workflow`: it reads no YAML, and the size limit of a workflow file is passed in by the caller (spec D2).
- No contract change is needed, and no frozen test of 130, 131 or 132 has to change.
- The task is not split. One proposal goes to the board: widen 135-config-secrets-open so that the open that does not wait, which needs `pero-platform`, also serves `WorkflowFile::read` (spec D19 and section 10).
- The two findings of 131, design review 1, that the board passed on: finding 5 (space folders that hold one another) is spec D22 and case 58; finding 3 (a volume that ignores case) is spec D21 and case 59. In both the scan adds no rule of its own, and the report at the start is passed on to 300.
- One decision goes beyond the advice of 131: a working directory is found only when it is a folder that the user of the daemon may enter (spec D26, `WorkdirError::CannotEnter`). It costs one more question for the folder that is found and lets the check see a clone with a wrong mode before a step fails on it.
- The cases that depend on where the tests run say so on standard error and pass: case 26 does not run on macOS (a name that is not UTF-8 cannot be created there), and the cases 20, 21, 57 and the second part of 28 do not run as the user id 0. Case 59 runs everywhere and asks the volume which of its two expectations holds.

### What was checked with a prototype

A throwaway implementation of the specification in a scratch package that is no member of the workspace, with the acceptance cases written out as tests and a second test file of probes and timings. It ran on macOS only (APFS, a volume that ignores case); nothing ran on Linux.

- `cargo build --offline` and `cargo clippy --offline --lib -- -D warnings`, with the lints against `unwrap`, `expect`, `panic` and printing denied on the command line: both pass. The library has 550 lines without documentation comments.
- The 45 scratch tests of the cases pass (`cases-run-5.log`). They cover every case of kind A, so every expected value of `test-cases.md` came out of a run, including every message of the cases 3 to 6. What differs from the cases as written: the scratch tests wait for the two pipe cases with `recv_timeout` in the place of `wait_for`, print where a case writes to standard error, and group the cases differently.
- The probes (`probe-run-2.log`) gave the facts that the design rests on, on this machine: a folder `Pero` answers for the text `pero`; a name that is not UTF-8 cannot be created (error 92); a link that leads nowhere gives `NotFound`, one that leads in a circle gives error 62, a path through a file `NotADirectory`; a folder of mode `0o000` can be asked about and not listed, one of mode `0o400` can be listed while every question about an entry is refused; a question about the entry `.` of a folder is refused exactly when the folder cannot be searched (modes `0o000`, `0o400`, `0o600`) and answered for mode `0o100`; `set_modified` takes dates from before 1970 to 2100 and moves the change date; a rewrite in place with the same size and the same modification date gave another stamp here, through the change date, which the specification does not promise (T4); a replacement by rename with the same size and date gives another stamp; a read leaves the stamp alone; two Unicode forms of one name are one file here, listed with the bytes it was created with.
- Timings, a release build, the files in the cache of the system, the best of 20 scans: 100 files in one source 0.16 to 0.18 ms; 1 000 files 1.6 ms; 10 000 files 20 ms; 50 sources with 2 files each 1.2 ms. Reading every file once: 3.6 ms, 20 ms and 250 ms. A `WorkflowFile` is 104 bytes and a `FileStamp` 56; with the two texts of a path of about 95 bytes, a scan of 100 files holds about 25 KB. The error enums are 32 to 64 bytes.

Not checked by a run: anything on Linux; a volume that keeps case; a name that is not UTF-8; the user id 0; a file system that keeps whole seconds only; a network drive; a listing that fails at an entry, which no test can provoke (case 68 leaves it to the reviewer).

The acceptance test author does not read the scratch implementation: the tests are written from the specification. The developer may read it, and is free to ignore it.

### What ran, in order

All inside `target/design-134/proto` of the task worktree, each under `perl -e 'alarm shift; exec @ARGV'` with a limit, the output in a file. No run hit its limit, and no process of mine was left behind.

| Command | Result | Output |
| --- | --- | --- |
| `cargo build --offline` | passed | `build-1.log` |
| `cargo test --offline --release --test probe --no-run`, then the built binary | 2 passed | `probe-build.log`, `probe-run-1.log` |
| `cargo test --offline --release --test cases --no-run`, then the built binary | 42 passed, 1 failed: an expected size that I had written as 31 for a text of 30 bytes | `cases-build-1.log`, `cases-run-1.log` |
| The same after the correction, with the cases for letters and nested folders added | 45 passed | `cases-build-2.log`, `cases-run-2.log` |
| The same after `CannotEnter` was added | 45 passed | `cases-build-3.log`, `cases-run-3.log` |
| `cargo clippy --offline --lib -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::panic -D clippy::print_stdout -D clippy::print_stderr` | passed | `clippy-1.log` |
| `cargo test --offline --release --tests --no-run`, after the bound of `read` became a `usize` | failed to build: the probe file still had the old name of a type | `cases-build-4.log` |
| The same after the correction, then both built binaries | 45 passed; 2 passed | `cases-build-5.log`, `cases-run-5.log`, `probe-run-2.log` |

Not run: `scripts/check.sh` and the tests of the workspace. This step changes no code and no test, only the three files of the task folder and `docs/open-questions.md`.

### Leftovers

Nothing was removed with `rm` or in any other way. The build output of the scratch package was removed with `cargo clean`, run inside it. What is left is scratch under `target/`, which git ignores:

- `/Users/otiun/Projects/20k_experiment/pero/.worktrees/134-config-sources/target/design-134/proto/`: the scratch package (`Cargo.toml`, `Cargo.lock`, `src/lib.rs`, `tests/cases.rs`, `tests/probe.rs`).
- `/Users/otiun/Projects/20k_experiment/pero/.worktrees/134-config-sources/target/design-134/`: the logs named above with `clean.log`, and two copies made for reading, `board.md` (the board, from `git show board:tasks/board.md`) and `spec-101.md` (the specification of 101, from its task branch).

`cargo clean` in the task worktree removes all of it, with the rest of `target/`. Nothing was written to the system temp directory except the temporary folders of the test runs, which the tests removed themselves.

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` as approved by design review 1, without implementation code of the task (none exists). The branch was first updated with main b0d8281 (merge commit 1b2c805, clean).

One new test target, `config_sources`: 60 tests, one for every case of kind A, 1 to 60. The number in a test name is the number of the case. No manifest and no harness line changed: Cargo finds `tests/acceptance/tests/config_sources/main.rs` by itself, as it finds the other targets.

### Files and tests

All under `tests/acceptance/tests/config_sources/`.

| File | Cases | Tests |
| --- | --- | --- |
| `main.rs` | | The rules of the target and the list of modules |
| `support.rs` | | The conventions of `test-cases.md`: the case folder, `dir`, `file`, `link`, `pipe`, `mode` with a guard, `date`, the look for a user whom permissions do not stop, the wait on a thread, the checks of sources, files, faults and errors, the record of a tree |
| `surface.rs` | 1 to 6 | `case_01_the_crate_root_exports_the_items_and_the_two_constants`, `case_02_the_types_have_the_traits_and_the_functions_the_signatures_of_the_specification`, `case_03_the_messages_of_scan_error`, `case_04_the_messages_of_scan_entry_error_and_its_path`, `case_05_the_messages_of_workflow_file_error`, `case_06_the_messages_of_workdir_error` |
| `folder.rs` | 7 to 12 | `case_07_a_folder_that_is_no_absolute_path_is_refused`, `case_08_a_folder_that_is_not_there_is_missing_with_the_text_as_given`, `case_09_a_file_and_a_link_to_a_file_are_not_a_folder`, `case_10_a_question_that_fails_in_another_way_is_a_read_error`, `case_11_a_space_folder_that_is_a_link_keeps_its_text_in_every_path`, `case_12_the_slashes_at_the_end_of_the_folder_do_not_reach_the_paths` |
| `sources.rs` | 13 to 21 | `case_13_a_space_folder_with_a_pero_folder_is_the_one_source`, `case_14_an_empty_space_folder_is_an_empty_result_and_an_empty_pero_folder_is_a_source`, `case_15_the_direct_subfolders_with_a_pero_folder_are_the_sources`, `case_16_a_file_named_pero_in_the_space_folder_does_not_make_it_a_source`, `case_17_sources_and_files_come_in_the_byte_order_of_their_paths`, `case_18_links_are_followed_and_the_paths_go_through_them`, `case_19_a_link_that_cannot_be_followed_is_a_fault_of_its_entry`, `case_20_a_space_folder_that_cannot_be_searched_or_listed`, `case_21_a_source_that_cannot_be_read_is_a_fault_beside_the_sound_ones` |
| `files.rs` | 22 to 28 | `case_22_which_entries_of_a_pero_folder_are_workflow_files`, `case_23_a_folder_and_a_named_pipe_with_the_name_of_a_workflow_file_are_faults`, `case_24_a_workflow_file_that_is_a_link`, `case_25_a_name_with_a_control_character_is_a_fault`, `case_26_a_name_that_is_not_utf8_is_a_fault`, `case_27_the_names_are_those_of_the_listing`, `case_28_the_scan_opens_no_file_and_the_read_reports_a_file_that_cannot_be_opened` |
| `limit.rs` | 29, 30 | `case_29_ten_thousand_entries_are_scanned_and_one_more_is_too_many`, `case_30_the_count_runs_over_the_space_folder_and_every_pero_folder` |
| `result.rs` | 31 to 33 | `case_31_hides_is_true_at_and_below_the_path_of_a_fault`, `case_32_same_as_compares_sources_files_stamps_and_faults`, `case_33_nothing_on_the_disk_is_created_removed_or_changed` |
| `stamps.rs` | 34 to 38 | `case_34_a_file_that_did_not_change_has_an_equal_stamp_and_a_read_does_not_change_it`, `case_35_another_modification_date_is_another_stamp`, `case_36_another_size_is_another_stamp`, `case_37_a_replacement_by_rename_is_another_stamp`, `case_38_a_date_in_the_future_or_before_1970_is_a_value_like_any_other` |
| `reading.rs` | 39 to 42 | `case_39_the_bytes_come_unchanged_when_they_are_at_most_the_bound`, `case_40_one_byte_over_the_bound_is_too_large`, `case_41_the_read_gives_what_is_at_the_path_now_and_not_what_the_scan_saw`, `case_42_a_file_that_became_a_named_pipe_is_refused_without_being_opened` |
| `workdir.rs` | 43 to 57 | `case_43_the_empty_text_and_a_control_character_are_refused_first`, `case_44_an_absolute_path_is_refused`, `case_45_a_parent_component_is_refused`, `case_46_nothing_else_in_the_text_has_a_meaning`, `case_47_the_apps_roots_are_searched_in_the_order_of_the_list`, `case_48_empty_parts_and_dots_are_left_out_of_the_path`, `case_49_a_command_that_names_no_working_directory_runs_in_the_first_apps_root`, `case_50_something_that_is_there_and_is_no_folder_ends_the_search`, `case_51_a_working_directory_relative_to_the_source`, `case_52_without_a_source_root_a_path_relative_to_the_source_names_no_folder`, `case_53_a_root_of_the_lookup_that_is_no_absolute_path_is_refused`, `case_54_no_apps_root_and_roots_with_slashes_at_their_end`, `case_55_links_are_followed_and_the_path_goes_through_them`, `case_56_no_text_makes_the_lookup_panic`, `case_57_a_folder_is_found_when_the_user_may_enter_it` |
| `volumes.rs` | 58 to 60 | `case_58_space_folders_that_hold_one_another_are_scanned_as_they_are`, `case_59_the_system_decides_what_a_text_names`, `case_60_the_example_of_the_specification` |

### What is written in another form than `test-cases.md`

On the word of design review 1, with the exact text of its findings:

- Case 19 (d), finding 2: no `dir(S/d)`, no `link(S/d/pero, <t>/nothing)`, no statement about `S/d`. Nothing is frozen about a `pero` link of a subfolder that leads nowhere, in either direction.
- Case 18, finding 9 (a): a part (d), `file(S/a/pero/x.yaml)`, `link(S/b, S/a)`: two sources, two files with their own paths and roots, equal stamps, unequal `WorkflowFile` values.
- Case 25 (a), finding 9 (c): one more entry, `link(S/pero/c<LF>d.yaml, <t>/nothing)`, and its fault `ControlCharacter`, the second of two.
- Case 26, finding 9 (b): a second part in a new case folder, the folders `x<0xFF>` (with `pero/a.yaml`) and `q<0xFF>` (with `readme.md`) beside `good`: the one fault `NotUtf8(S/x�)`, which hides `S/x�/pero/a.yaml`.
- Case 26, finding 10 (a): when the file system refuses the name and `pero_platform::Platform::current()` is `Platform::Linux`, the test fails and says so. On any other system it writes its line and passes. One line for the case: the second part is not reached when the first did not run.
- The cases 20, 21 and 57 and the second part of case 28, finding 10 (b): the look at a folder of the mode `0o000` passes the case over only when the listing succeeds and `pero_platform::current_uid()` is 0. When it succeeds for another user, the test fails and names the temporary folder as a volume that does not keep modes.

Small things of my own, each inside what the specification says:

- A mode is held by a guard that gives it back when it is dropped, so a folder gets its mode back also when the call under test panics. The order of the convention stays: call, keep the result, give the mode back, check.
- The cases 3 to 6 also check, for every row, that the text starts in lower case, has no full stop at its end and no control character (G2), and that the chain is the text, or the text and `: made up` (5.1).
- For every fault, `source()` is checked beside `path()`: the cause for `Read`, nothing for the others (5.3). For `ScanError::Read`, `WorkdirError::Read` and `WorkdirError::NotFound` likewise.
- Case 12 (a) also compares the roots, and “no two `/` in a row” is checked in both parts on the part of each path below `<t>`, so that a `TMPDIR` with two `/` cannot fail the case.
- Case 32 (1) also names the fault of the first scan, `Read(S/gone, NotFound)` (S6, step 1). In (6) and (7) the two faults are compared as lists.
- Case 33 checks that the scan has its two files and that the reads give `x` and `y`, so that the case cannot pass without having read.
- Case 28: the line of a run as the user id 0 names the second part, `config_sources: case 28 did not run: its second part, the read of a file of the mode 0o000: …`.
- Case 53: the last two calls pass no source root, which the case leaves open.
- Case 56: “returns an `Err` of any variant” is checked as “does not return `Ok`”; a panic fails the test by itself.

No case was left out and none is weaker than `test-cases.md`.

### Task 135

No case of kind A depends on the order “question, then open” of B2, so none changes when 135 makes the open one that does not wait. Checked case by case: 24 (a link to a file is read), 28 (a file of the mode `0o000` is `Read` with `PermissionDenied`), 33 (nothing on the disk changes), 39 and 40 (bounds), 41 (a missing file is `Read` with `NotFound`, a folder is `NotAFile`), 42 (a named pipe is `NotAFile` and the call returns). Each expects the same from an open that does not wait.

### How the tests were checked

The target cannot build before development: `cargo test -p pero-acceptance --test config_sources --no-run --locked` finds the target and fails with 12 errors, all of them unresolved imports of the new items of `pero_config` or a consequence of one (`real-target-build.log`). So `scripts/check.sh` is red on the branch until development ends; that is expected.

What does pass in the worktree: `cargo build --workspace --locked` exits with 0 (`workspace-build.log`), and `cargo fmt --all -- --check` exits with 0.

The tests ran against two implementations in a scratch workspace, `target/acc-134/ws`, which is no member of the workspace and is not committed: a copy of the sources of `pero-config` with one module added, a package `pero-acceptance` that holds only `wait_for` of the harness (its file is included by path), and the folder of the tests through a link, so the files that ran are the committed ones. The lints are those of `tests/acceptance` (`unsafe_code = "forbid"`, `clippy.toml` of the workspace).

- A stand-in that I wrote from `spec.md` alone (`pero-config/src/standin.rs`): 60 passed, 1.3 s (`run-1.out`, `run-final.out`).
- The designer's prototype, `target/design-134/proto/src/lib.rs`, as a second implementation: 60 passed (`run-proto.out`).
- `cargo clippy --offline -p pero-acceptance --all-targets -- -D warnings` in the scratch workspace: exit 0 (`clippy-final.log`). One finding before that, `type_complexity` in case 2, closed with a type alias.

Every command had a time limit, every built test binary ran under `perl -e 'alarm shift; exec @ARGV'`, and none hit its limit. After the runs `pgrep -fl 'config_sources-|pero_config-'` showed no process of this worktree.

### Seeded faults

85 faults, each one change of the stand-in, turned on by a variable of the scratch build, the whole target run for each (`target/acc-134/logs/faults/`). 77 are caught, 8 are not.

Caught, by the part of the specification: the space folder (not absolute, a link that leads nowhere, a file, a resolved path, the `/` at the end: 7, 8, 9, 11, 12); sources (the space folder listed although it is the one source, hidden names, a file named `pero`, links not followed, links followed twice as one, the order, a fault that is passed over or returned as an error, a source without its root: 13 to 21); workflow files (the ending in any case, hidden names, `.yaml` in the middle of a name, a subfolder that is read, a folder or a pipe that is passed over, a link asked about without following, the stamp of the link itself, the name judged after the question, a control character in a name that is no source: 22 to 25); the limit (10 000 itself refused, hidden entries or the space folder not counted: 29, 30); `hides` (no `/` after the prefix, the path alone, the folders above a fault: 31); `same_as` (without sources, without stamps, without faults, without the variant of a fault, with the cause of a fault: 32, 35); the order of the faults; stamps (no dates, a date compared by order: 35, 38); the read (the bound off by one, an overflow for `usize::MAX`, `read(0)` of an empty file, bytes decoded, a folder as `Read`: 39 to 42); something written by the scan (33); the lookup (every rule of L1, `.` and `.config`, the first component as the application, a file or a failed question that moves on, no question about `/.`, a listing in its place, a resolved result, a rest that is not cleaned, a root with `/` at its end, a root checked late or when it is not used, the source root searched too, the candidates, the field `workdir` cleaned, an absent working directory that is not looked for, a link that leads nowhere as an error: 43 to 57); the messages without U+FFFD (3 to 6, 10, 25, 56).

Two faults make a function wait on a named pipe: a scan that opens a candidate before it asks, and a read that opens without asking. The cases 23 and 42 then fail by the watchdog of `wait_for` after 60 s, the test binary ends, and no process is left (`f80.out`, `f42.out`).

Not caught. None can be closed without a change of `test-cases.md`; each is a unit test for the developer or a point for the code reviewer (cases 68, 69 and 71):

1. **The read judges the size by the kept stamp when the file shrank** (B3). Case 41 only lets a file grow. Unit test: `file(A, "new and longer")`, scan, keep the value, write `old` to `A`, `read(10)` of the kept value gives the 3 bytes and not `TooLarge`.
2. **An error value with the stem in the place of the text as given** (C3, N1, S4). The cases 29, 30 and 20 (c) call `scan_space(S)` without a `/` at the end. Unit tests: over the limit, `scan_space("S/")` gives `TooManyEntries { folder: "S/" }`; with `mode(S, 0o300)`, `scan_space("S/")` gives `Read { path: "S/" }`.
3. **A question about an entry of a workflows folder that is no candidate** (F1, “without a question about it”). No case has such an entry that cannot be asked about. Unit test: `file(S/pero/a.yaml)`, `link(S/pero/notes.txt, <t>/nothing)`: no fault.
4. **A question about an entry of the space folder whose name starts with `.`** (S5). Unit test: `file(S/a/pero/x.yaml)`, `link(S/.gone, <t>/nothing)`: no fault.
5. **A stamp without the device and the file number** (T1, T3). Case 37 does not catch it on APFS: the two files also differ in their change dates, which are kept to the nanosecond. It catches it only where the change date is coarse. For the reviewer (case 71).
6. **A stamp without the change date** (T1). T4 promises nothing that would show it. For the reviewer.
7. **A stamp with the access date in it** (T1, T2). Case 34 does not catch it here: the read does not move the access date of a file whose modification date lies in the past. Unit test on macOS, where by design review 1, finding 7, setting the access date alone does not move the change date: scan, `File::set_times` with another access date, scan, equal stamps.
8. **Dates cut to whole seconds** (T1, T3, “by any amount that the file system keeps”). `date` sets whole seconds. Unit test: two modification dates 1 ms apart, on a volume that keeps milliseconds, give different stamps; the change date moves with them, so the test tells only a stamp that cuts both dates.

Not reachable by any test, as `test-cases.md` says: a listing that fails at an entry (S4, F3; case 68).

### What did not run on this Mac

macOS, APFS, a volume that ignores case, the user id 502. Standard error of a run holds exactly one line:

```text
config_sources: case 26 did not run: the file system refuses a name that is not UTF-8 (part a, on Macos): Illegal byte sequence (os error 92)
```

- **Case 26, both parts**: did not run; says so with the line above, written directly to `std::io::stderr()`. On Linux a refused name fails the test; that branch is read, not run.
- **Case 59**: ran with `folds` true. The branch for a volume that keeps case is read, not run.
- **The cases 20, 21, 57 and the second part of 28**: ran. Their two other branches are read, not run: the line `config_sources: case N did not run: the user id is 0, …` and the failure for another user who can list a folder of the mode `0o000`.
- **Case 38**: ran whole, the date before 1970 included; its line `config_sources: case 38 did not run for a date before 1970: <error>` was not written.
- Nothing ran on Linux. The expected values that could differ there are those that `test-cases.md` already leaves out; I went through the cases for Linux by reading and found no other.

### Leftovers

No `rm` was run and nothing was deleted in another way, except by the tests inside their own temporary folders, which they removed themselves; no temporary folder of a test is left in the system temp directory. The build output of the scratch workspace was removed with `cargo clean`, run inside it. Left, all under `target/`, which git ignores, and removed with it by `cargo clean` at the root of the worktree:

- `/Users/otiun/Projects/20k_experiment/pero/.worktrees/134-config-sources/target/acc-134/ws/`: the scratch workspace (`Cargo.toml`, `Cargo.lock`, `clippy.toml`, `rust-toolchain.toml`, `pero-config/` with the copy of the sources, `standin.rs` and `proto.rs`, `acceptance/` with its manifest, `src/lib.rs` and the link `tests/config_sources`).
- `/Users/otiun/Projects/20k_experiment/pero/.worktrees/134-config-sources/target/acc-134/logs/`: the logs named above, and `faults/` with the output of every seeded fault.
- `/Users/otiun/Projects/20k_experiment/pero/.worktrees/134-config-sources/target/debug/` and `target/tmp/`: the build output of `cargo build --workspace --locked` and of the build of the target that failed.

## Development, iteration 1

The branch was first updated with main ba6a6c4 (merge commit 5c1d5d3, clean).

### What was built

- `crates/pero-config/src/sources.rs` (new): `WORKFLOWS_FOLDER`, `MAX_SCAN_ENTRIES`, `scan_space`, `SpaceScan` (`sources`, `files`, `faults`, `hides`, `same_as`), `WorkflowFile` (`path`, `source_root`, `stamp`, `read`), `FileStamp` (`size`), and the enums `ScanError`, `ScanEntryError` (with `path`) and `WorkflowFileError`, with 17 unit tests.
- `crates/pero-config/src/workdir.rs` (new): `resolve_workdir` and `WorkdirError`, with 5 unit tests.
- `crates/pero-config/src/lib.rs`: the two `mod` lines, the export lines, and the documentation of the crate, which now says what this task built.
- `docs/open-questions.md`: four assumptions of development at the end of `## 134-config-sources`.

No manifest and no lock file changed. The product code uses `std` and `thiserror` only: `std::fs::metadata` and `std::fs::read_dir` in the scan and the lookup, and one `File::open` in `read`. No `symlink_metadata`, no `canonicalize`, no `static`, no thread, nothing of the process. The messages reuse `one_line` of `error.rs` (130) for a path without quotes.

How the code is shaped, for the reviewer:

- `scan_space` is `scan_within(folder, MAX_SCAN_ENTRIES)`; the limit is a value only so that a unit test reaches it with three files.
- The count of N1 (`Counter::one_more`) is taken for every entry right after the listing returned it, before its name is looked at.
- The name of an entry of a workflows folder is judged by `candidate` on the bytes of the name, before any question; the name of a source by `source_root`, after the two questions, as S6 orders it. Both are pure and are what case 61 tests.
- A question about an entry of the space folder is asked with the real name of the entry (an `OsString`), so a folder whose name is not valid UTF-8 is still asked about, as S6, steps 1 to 3, wants before step 4. The text with U+FFFD is used only in the path of a fault.
- The files and faults of one workflows folder are collected apart and added only when its listing ended, so a listing that fails at an entry gives the one fault of F3 and nothing else.
- `SpaceScan::new` sorts the three lists; every `SpaceScan` is made by it.
- `read` computes the bound as a `u64`, `max_bytes + 1` with saturation, and reads through `Read::take`; nothing is allocated from the size that the file claims.

### Where the specification was read one way among several

1. **Faults with one path (design review 1, finding 11).** R1 names the path as the order and nothing for a tie. A second key contradicts no statement, so the faults with one path stand in the order of the variants of section 5.3. Two faults with one path and one variant are equal for R3, so the list no longer depends on the order of a listing. Unit test `faults_with_one_path_do_not_depend_on_the_order_of_the_listing`, and with real names on a system that takes them `real_names_that_are_not_utf8_are_faults_in_a_fixed_order`. Recorded as an assumption.
2. **The `pero` link that leads nowhere (finding 2).** The code follows the numbered statements. For a subfolder `d` whose `pero` is such a link, the question about `d/pero` answers "nothing is there", and `d` is passed over (S6, step 3): no fault, `hides` is false below it. For the space folder whose own `pero` is such a link, S2 lists the space folder and S6, step 1, gives the fault `Read` at `<S>/pero`. So D9 and A5 are true for the second and not for the first. Unit test `a_pero_link_that_leads_nowhere` holds both, so that a change of either is seen. Recorded as an assumption.
3. **The limit inside a workflows folder.** N1 (the error of the scan) and F3 (a fault of the source for a listing that fails) could both be read to apply; the code returns `TooManyEntries`, because F3 speaks of a failure of the listing. An entry at which a listing fails is not counted. Recorded as an assumption.
4. **The listing of the space folder** is asked with the text as given, as the question of C2 is; S4 names that text for its error.
5. **A root of the lookup** is checked only for its first character (L4). The empty root is "not absolute". A root with a control character is not refused by a rule of its own: the system answers, and a NUL gives `Read` with the cause of the system.
6. **A space folder whose text holds a NUL** gives `ScanError::Read` (C2, "fails in any other way").

### The eight gaps of the acceptance tests

| Gap | What the specification says | Unit test |
| --- | --- | --- |
| 1. A read after the file shrank | B3: the read does not use the stamp | `a_file_that_shrank_since_the_scan_is_read_by_its_size_now` |
| 2. The text as given in an error | C3, N1, S4 | `the_errors_keep_the_text_of_the_folder_as_given` (`TooManyEntries` and `Missing` with `/` at the end), `a_space_folder_that_cannot_be_listed_keeps_its_text_as_given` (`Read`, mode `0o300`; says so on standard error and passes when permissions do not stop the user) |
| 3. A link that leads nowhere and is no candidate | F1: no question about it | `an_entry_that_is_passed_over_by_its_name_gives_no_fault` |
| 4. A dot entry that leads nowhere | S5, F1 | the same test: `.gone` in the space folder, `.hidden.yaml` and `.b.yml` in a workflows folder |
| 5. A stamp without the device and the file number | T1, T3 | `every_part_of_a_stamp_decides_its_equality` (a stamp built in the test, each of the seven numbers changed alone), `a_stamp_holds_what_the_system_says_about_the_file` (compared with the answer of the system) |
| 6. A stamp without the change date | T1 | the same two tests |
| 7. A stamp with the access date | T1 | `the_access_date_is_not_in_a_stamp`: sets the access date alone and expects equal stamps where the change date did not move (macOS). Where it moved (Linux, by design review 1, finding 7; not run) the test says so on standard error. **The specification does not decide** whether such a change keeps the stamp: T1 keeps the access date out, T2 counts "its dates" among what moves a stamp. Nothing is frozen for that system beyond the size of a stamp, 56 bytes, which is section 8 |
| 8. Dates cut to whole seconds | T1, T3 | `a_millisecond_of_the_modification_date_is_another_stamp` (says so and passes on a volume that keeps no milliseconds), and the first test of gap 5 for the fraction of each date |

### Design review 1

- **Finding 2**: above, point 2.
- **Finding 7**: the documentation of `FileStamp` names the five things, what is promised (T2, T3) and, as not promised in either direction, the unseen changes (a write in place, a date put back on a volume with no or a coarse change date, a network cache) and the moves without other bytes (mode, owner, a second name, a rename, an extended attribute, an access date set by a tool, a remount). `same_as` says that it promises what a stamp promises and no more.
- **Finding 8**: the documentation of `read` names both ways in which the call can wait without an end. D19 is built as the specification has it: question, open, question to the opened file, bounded read. Nothing of 135 is built.
- **Finding 11**: above, point 1.

### Names that are not UTF-8

Case 61 is `a_name_that_is_not_utf8_is_a_fault_with_the_replacement_character`, pure, and runs everywhere. `real_names_that_are_not_utf8_are_faults_in_a_fixed_order` makes real names; `pero-platform` is no dev-dependency of the crate, so it decides by the result of creating the name: when the file system refuses it, the test writes one line directly to `std::io::stderr()` and passes. It did not run on this Mac; its first run is the Linux check of the pull request, as for the frozen case 26. Case 62 is `the_paths_of_the_folder_that_is_the_root_of_the_file_system` and `the_candidates_of_roots_that_are_nothing_but_slashes`.

### Runs

macOS, APFS, the user id 502. Output under `target/dev1-134/`.

| Command | Result |
| --- | --- |
| `cargo test -p pero-config --locked` | 72 passed (50 before, 22 new) |
| the built binary of `config_sources`, three times, each under an alarm of 400 s | 60 passed, 60 passed, 60 passed, about 1.3 s each; no test failed in any run |
| `scripts/check.sh` | exit 0, 2 114 tests passed, none failed: `config_main` 62, `config_spaces` 72, `config_secrets` 64, `config_sources` 60, `skeleton` 43 among them |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | exit 0 |
| `cargo build --workspace --locked` | exit 0 |
| `cargo tree -p pero-config -e normal --locked` | none of `tokio`, `pero-platform`, `pero-workflow`, `log`, `clap` |

Two lines on standard error of a run: the one of the frozen case 26, and `pero-config: a unit test of the scan did not run with a real name: …`.

No frozen test contradicts the specification: all 60 passed at their first run against this code, and no test under `tests/acceptance/` was touched.

Not run: anything on Linux (the tests; the linter did run for the Linux target), so both tests with real names that are not UTF-8, the Linux branch of the access date test, a volume that keeps case, the user id 0, a volume without milliseconds, a listing that fails at an entry.

### Leftovers

No `rm` and no other deletion, except by the tests inside their own temporary folders. No run hit its limit, and `pgrep -fl 'pero_config-|config_sources-'` showed no process of this worktree. Left under `target/`, which git ignores: `/Users/otiun/Projects/20k_experiment/pero/.worktrees/134-config-sources/target/dev1-134/` with the logs, and the build output in `target/debug/` and `target/x86_64-unknown-linux-gnu/`. `cargo clean` removes all of it.

## Publish

- Main was merged locally, without a conflict: `origin/main` at 2ffd336 (154-api-stub), merge commit 4a07b80. No code and no test was changed.
- Checked on the head 4a07b80, macOS: `scripts/check.sh` exit 0, 2 188 tests passed, none failed, none ignored; `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` exit 0; `cargo build --workspace --locked` exit 0.
- Freeze: `git diff --exit-code b16e4e9 HEAD -- tests/acceptance/tests/config_sources` is empty; against main the branch adds only the 12 files of `tests/acceptance/tests/config_sources/` under `tests/acceptance/`; it changes no `Cargo.toml` and no `Cargo.lock`.
- Not run before the push: nothing on Linux. The frozen case 26 and the unit test with real names that are not UTF-8 cannot run on macOS (the file system refuses such a name, and each test says so on standard error) and get their first verdict from the Linux check of the pull request.
- Left under `target/`, which git ignores: `target/publish-134/` with the logs of this session.
