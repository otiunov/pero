# 230-ops-prune: notes

## For every reviewer and for the integration tester: what is P0 in this task

This task removes files. Please treat as **P0**, in the specification, in the tests and in the code:

- any way for the command to remove, cut or write a file that lies outside the data root;
- any way for it to remove anything of a run that is active, which is a run with a marker, or of a run that is being created;
- any test, command or probe of this task that removes or trims at a path it did not make itself in a temporary folder, or that could do harm when it runs as the user root.

Section 6 of `spec.md`, “Removal safety”, holds what the code and the tests promise (OS1 to OS6, OT1 to OT8), and the statements OR1 to OR11, OL3, OL5 and ON1 to ON8 hold the checks. The promise has the limits that 113 wrote down and that the person accepted (113, A16): the store is as strong as the rights of the owner of the data root against a process that swaps folders during a call, and the two premises of 113 (the owner of the data root is the user of the daemon; nobody else can write below it) are not checked by the code beyond the owner. A finding that shows a way around a check without such a swap is P0.

When you run anything for this task: never as root, never on a data root that was not made for the run in a temporary folder, and never with `rm`. Once the command is in a binary (233), never start a bare `pero prune`: it works on `.pero/data` in the home folder of the account. OT8 of the specification binds every test that starts the command as a process to the sandbox with all three roots inside its `TempDir`.

## Design 1

Design pass 1, iteration 1, 2026-12-30. Written: `spec.md`, `test-cases.md`, the section `## 230-ops-prune` of `docs/open-questions.md`, and this file. No file under `crates/` or `tests/` was changed.

### What was decided

The reasons and the rejected alternatives are in section 3 of the specification, D1 to D25.

- **What the command is.** `pero prune` is a short process of the same binary that works on the data root through `pero_state::PruneStore`. It is no client of the API: the concept says that the cleanup is done “by a system workflow, not by the daemon itself”. The layout stays known to `pero-state` alone; `pero-ops` builds one path, that of the log of the daemon (D1).
- **One writer, a daemon beside it, two cleanups.** The cleanup writes no state file; a removal is the rename and removal of the store, which the readers were shown to tolerate in 113 (D2). Nothing in the command stops two cleanups: no lock. The limit of one run of the workflow keeps the runs of `system/prune` apart; a cleanup by hand beside one is possible and removes nothing that one alone would keep (D3).
- **Two uses.** By hand, the command loads the configuration as the daemon does. As a step, with `--step`, it reads the data root and the rules from variables of the system space, `PERO_VAR_PRUNE_DATA_ROOT`, `PERO_VAR_PRUNE_KEEP_LOGS`, `PERO_VAR_PRUNE_KEEP_RUNS` and `PERO_VAR_PRUNE_MAX_SIZE_MB`, strictly; `step_vars` gives 231 the pairs (D4 to D6).
- **The rules.** Exactly the three of the concept, for the whole daemon, none by default, none of a space; no dry run and no rule by a count (D7). A time rule counts from the end of a run and also asks the run id (D8). `keep_runs` removes the run folder, `keep_logs` the log files of the attempts (D9). One walk from the oldest every time, nothing remembered (D10). The size rule comes after the time rules, removes whole runs from the oldest, measures once and estimates, and has no floor (D11).
- **Never removed.** A run with a marker; a run that is not finished; a blocked run; a young folder without a run state; a run that is created during the walk; everything that is not a run folder or a log (D12, D13, statements ON1 to ON8). Every removal is one call of the store, which looks at the marker again by itself.
- **Failures and the end.** A failure at one run is counted and passed; the cleanup stops only where going on is useless or unsafe. Exit codes 0, 1 and 2; a size rule that cannot be met is 1 (D15, D16).
- **Visible in history.** The run of `system/prune` and its step log, which is the report; the last line is the space that was freed. A cleanup by hand leaves no record (D17, A1 for the person).
- **Inside the data root.** Five checks before anything is touched: the text; not `/`; exists and is a folder; not the home folder of the caller or above it; owned by the user of the process. The command builds its own store over the root it checked (D18 to D20).
- **The log of the daemon.** On macOS, `daemon.log` at the top of the data root; above 16 MiB it is cut to its last 4 MiB, in place, by copying the tail to the head and cutting. It needs a writer in append mode, which 232 sets up and verifies. On Linux nothing is looked at. The system is a value of the context, and the trim is `std` alone, so **no function of `pero-platform` is needed** (D21).
- **Time.** One `now` in the context; no clock and no file date (D22).

### Readings that a reviewer should know of

- **“Commands” of `CLAUDE.md`.** The crate exposes `PruneArgs` and the async function `prune`, but `prune` takes `PruneSettings` and not the arguments: turning `--step` into settings needs the environment and the main file, which only the binary reads. Section 5.10 is the code the binary runs. This is the reading of D23, as 160 read the rule for `pero ui`.
- **The name of the log file.** The note of 130 for 230 leaves the name to 232. This design fixes it, because the command is built before 232 and must find the file; 232 takes the path from `pero_ops::daemon_log_path` (D21, A6).
- **The binary is not touched.** So there is no case of kind I, no test starts a process, and the exit codes of the process are cases of `233-ops-wire-prune` or 300.
- **Two cases name `/`.** Cases 15 and 16 give `/`, and a link to `/`, as the data root and expect the refusal; they fail at their start for the user 0 (OT3). Every other path of a test lies in the test’s own `TempDir`.
- **A data root that is the home folder of the daemon’s user** is refused by hand and cleaned by the step, which has no `HOME`. Recorded as a cost in A8 and as a note for 232.

### What was prototyped and measured, and how

A throwaway program, `target/design1-230/proto/` (ignored by git, no part of the task), built against the merged `pero-state`, `pero-contracts` and `pero-platform` of this worktree. It made every folder it worked on itself, below `target/design1-230/scratch/`, removed only through `FileStore` there, and ran as the normal user. macOS, Apple silicon, APFS, toolchain 1.101.0, release build, one run each, on a machine that other sessions used.

- `proto230 looks` (`looks-1.log`): `Path::components` of `/`, `//`, `/.` and `/./` is the root alone; `canonicalize` of a link to `/` is `/`; the owner of a folder and of `/`; a file with two names reports 2; a named pipe is no regular file for a look, and an open of it for reading and writing returned at once.
- `proto230 cost 2000 20` and `proto230 cost 30000 100` (`cost-small-1.log`, `cost-1.log`): the walks of D8 to D12 over 30 000 finished runs in 100 workflows, each with one log, plus one active run and one unfinished run. The sweep with nothing to do: 14 ms. `keep_logs`, first night: 7.3 s for 30 000 logs. The night after: 4.2 s, 0.14 ms a run. `runs_size`: 2.9 s for 210 111 entries. The size rule removing 3 001 runs: 5.0 s. `keep_runs` removing 26 999 runs: 40.8 s. The night after: 4 ms. Most memory of the process: 3.4 MB.
- `proto230 trim` (`trim-1.log`): the trim of OL5 to OL10 with bounds of 4 MiB and 1 MiB while a second handle in append mode wrote lines of 100 bytes at full speed. 200 trims, the longest 5.5 ms, 6 406 084 lines written. The file at the end: 10 524 whole lines, none broken, none out of order, the last line written is the last line of the file; 5 lines lost, in one place.
- `proto230 trim-slow` (`trim-slow-2.log`): the same with a pause of 100 µs after a line, 6 trims: no line lost. The first attempt (`trim-slow-1.log`) had too many rounds and was ended by its time limit of 120 s after three trims, with no verdict; it was run again with 6 rounds.
- `proto230 trim-noappend` (`trim-noappend-1.log`): a writer that is not in append mode, 20 trims: the file was 4.6 MB at the end and later trims kept about 20 KB each. The bound does not hold without append mode (OL12).
- `man launchd.plist`: `StandardErrorPath` is opened for reading and writing and created when missing; the page does not say that it is opened for appending.
- Read, not run: the logger of the binary (`crates/pero/src/logger.rs`) writes a line with one `write_all`, which is what “kept whole or lost whole” of OL12 rests on.
- The statement names of the two files were compared by a script (`consistency-1.txt`, `consistency-2.txt`): every statement that `test-cases.md` names exists; every statement but OB3 is named in the “Checks” column of a case, and OB3 states the absence of a bound.

### What was not run

- Nothing on Linux. The checks of the data root and the trim use `std` alone; the acceptance tests run them on Linux in the check of the pull request, with both values of `Platform`.
- Nothing as the user root and nothing as a second user. A refusal for another user is tested with a user id in the context that is not the real one. The cases with real users are handed to 301.
- No two cleanups as two processes, no cleanup beside a real daemon, nothing under launchd. Whether launchd opens the log file in append mode is for 232 to verify (A7).
- The specification and the test cases were not compiled: there is no product code. The signatures of section 5 were written against the public items of the merged crates as read in this worktree.

### Questions for the person

In `docs/open-questions.md`, section `## 230-ops-prune`, with the choices: A1 (a cleanup by hand leaves no record), A3 (what a time rule compares and what `keep_logs` removes), A4 (the size rule has no floor, and a rule that is not met is the exit code 1), A6 (the name of the log file and the bounds of 16 MiB and 4 MiB), A7 (the trim in place can lose the lines of one instant and needs append mode), A8 (the checks of the data root, no check of modes, no proof that a folder is a data root).

### Proposed tasks

- `233-ops-wire-prune`, part Assembly, crate `pero`: the command in the binary as section 5.10 gives it. Depends on 230. Nothing waits for it; 300 wires the command if the main session strikes it.
- No task in another crate, and no split. The tasks that follow only from an answer of the person are in section 12 of the specification.

### Leftovers

All below `target/design1-230/` of this worktree, ignored by git. They go with `cargo clean` in the worktree or with the worktree; nothing was removed with `rm`.

- `proto/`: the source of the prototype (48 KB).
- `scratch/`: what the probes left, 8.5 MB: `looks-17386/`, `cost-17401/`, `cost-17641/`, `trim-20901/`, `trim-21378/`, `trim-22603/`, `trim-noappend-22500/`.
- The logs and text files of the design: `build-1.log`, `build-2.log`, `clean-1.log`, `looks-1.log`, `cost-small-1.log`, `cost-1.log`, `trim-1.log`, `trim-slow-1.log`, `trim-slow-2.log`, `trim-noappend-1.log`, `grep-230.txt`, `reread-1.txt` to `reread-3.txt`, `ot-refs.txt`, `consistency-1.txt`, `consistency-2.txt`.
- The build folder of the prototype, `build/`, was cleared with `cargo clean --target-dir`.

## Design 2

Design pass 1, iteration 2, 2026-12-30, on `design-review-1.md` (one P0, one P2, fourteen P3). Changed: `spec.md`, `test-cases.md`, the section `## 230-ops-prune` of `docs/open-questions.md`, and this file. No file under `crates/` or `tests/` was changed. No decision, statement, assumption or case lost or changed its number; what is new has a new number, and the head of `spec.md` and of `test-cases.md` lists what changed.

### The findings, one by one

- **F1 (P0), the home check passed by a second name: closed.** Every check that compares the data root with another folder now compares what the folders are, the device number and the file number of `std::fs::metadata`, and not how they are spelled: D26; OR5 for `/`; OR6 for the home folder and every folder above it by its canonical path; the new OR10 for the other direction, the data root joined with every tail of that path, because `/System/Volumes/Data` is on no chain above a home folder and the home folder lies below it all the same (measured). OR11 says at which moment the looks are made and that nothing holds the folder afterwards; OR4 to OR10 say what a look that fails gives. L6 makes the comparison testable with identities of the test. A8 is reworded. Cases: 106 (the path of the review, both ways), 107 (a folder above the home folder by a second spelling), 20 (a link to the home folder; (d) is new), 108 (OR10), 110 (a home folder that cannot be looked at), 114 (unit, on both systems), 116 (by reading). How a test names such a path without touching anything real: `ALIAS` in the conventions of `test-cases.md`, with OT1, OT2 and OT4; the path leads into the test’s own `TempDir`, which the case proves by device and file number before it calls the product. What OR6 and OR10 still do not find is written into OR10, and the marker (below) is the check that closes it.
- **F2 (P2), two cleanups and the size rule: closed by a remedy, with what the merged store returns and no task elsewhere.** The size pass lists the oldest runs before it measures (OZ2) and ends at the first run of its listing that is gone (OZ7, OZ8): `BySize::yielded`, the line `yielded:`, a fourth text of `Incomplete`, the exit code 1. D3, D11, section 9 and A10 no longer say that two cleanups keep what one alone would keep; section 9 gives the bound that remains, exactly. Cases: 111 (acceptance: a writer of the test removes a run through the store after the pass has listed and measured; a build without OZ7 removes one megabyte too much), 115 (unit), 73 and 79 (the order of the calls).
- **F3, a read that gives no byte: taken.** OL16, with OL8 and OL9: the trim ends with `Changed`, is not cut, and tries no read again. Case 83 (f) and (g).
- **F4, two trims understated: taken.** Section 9, “The log of the daemon”: more than the lines of one instant can go, and a cut above the present length adds zero bytes. Also in A7 and A10.
- **F5, three gaps in the cases of the checks: taken.** Case 15 has a home folder of the test, so a build without OR2 answers `HomeFolder`; case 16 has one, so OR5 before OR6 is held; case 20 (d) holds OR6 before OR7, and case 108 (b) OR10 before OR7. OR4 names `NotFound` as “nothing there”; case 109 holds `Inspect` with a path through a regular file.
- **F6, the home check rests on `HOME`: taken as a statement.** D18, OR3, sections 5.4 and 5.10, A8: no check without `HOME`, with an empty one or with one that is no absolute path; a home folder that does not exist is passed over; one that cannot be looked at refuses the cleanup; with `sudo -u` it can be the caller’s. Cases 21 (c), (d), (e) and (g), and 110. The home folder from the user database is not asked for: see “Left for the backlog”.
- **F7, the notification fires once: taken.** D16, A4 with its choices (a) and (c), the notes for 231, and the entry in `docs/open-questions.md`.
- **F8, `daemon_log` on an early stop: taken.** `DaemonLog::NotReached`; OL1 and OE3; cases 1, 57 (b) and 81.
- **F9, three gaps in the cases of the trim: taken.** Case 112 copies a kept part that overlaps its target over three buffers; case 113 holds `Io` with a log file of the mode `0o400`; the paragraph on file systems names the cases 36, 43 and 49 beside 44 to 51.
- **F10, the wording of D19: taken.** D19 and the comment of `PruneContext::user` say that the field must be the effective user and what a wrong value could do to the trim.
- **F11, no function takes `PruneArgs`: resolved by 233**, as the review rules. Section 12 gives 233 in the form of the board with its cases; section 5.10 says which inputs they hold.
- **F12, the notes for 231: taken.** A timeout is required; the variables of the main file are kept out of the system space, or a `[vars]` key that begins with `PRUNE_` is refused at the load.
- **F13, the cost is not linear: taken.** Section 10, OB2, A13 and the note for 231 on the timeout.
- **F14, the archive and `remove_run_logs`: taken.** One sentence in D24.
- **F15, `daemon.log` as a taken name: taken.** D21, “Notes for the owner of the state store” in section 12, and the scope of 117.
- **F16, the third premise: taken.** D20, OR11, L5 and the notes for 232.

### The rulings of the review

- **233-ops-wire-prune** is in section 12 in the form of the board. The rule for process tests is OT8 and is written as binding into the notes for 233, 300 and 301: the sandbox, the environment cleared, all three roots inside the `TempDir`.
- **No root configured** is D27 and A15: the default of 130, a missing one refused and never created, no treatment of its own, and no proof that it is a data root until the marker exists.
- **The marker** is D28 and A16: `117-state-root-marker` (State store) and `235-ops-prune-root-marker` (Operations) in the form of the board, with the check that 235 adds written out in section 12, so that it needs no new design. 230 waits for neither; 232 waits for both.

### What was measured or run, and what not

All on macOS, as the normal user, under `target/design2-230/` of this worktree.

- `looks-1.log`, with `stat`, looking only: a scratch folder and the same path with `/System/Volumes/Data` in front have one device and file number; `/bin/realpath` and the `realpath` of Python return the second spelling unchanged; `/Users/..` and `/System/Volumes/Data/Users/..` are both `/`; `/System/Volumes/Data` has a file number of its own; `/private/var/folders` and `/System/Volumes/Data/private/var/folders` are one folder.
- `probe/home.rs`, built with `rustc`, a program that only looks (`metadata`, `canonicalize`) and writes nothing; `home-1.log`. OR5, OR6 and OR10 as specified, on folders and links made for it below `scratch/alias-1/`: the home folder, its second spelling, the second spelling of two folders above it and a link to it are refused by OR6; a data root below which a link leads to the home folder under its own names is refused by OR10; `/System/Volumes/Data` and `/System/Volumes` were looked at only: the first is found by OR10, the second is not, which is the limit that OR10 states; a path through a regular file refuses with `NotADirectory`; a home folder that does not exist with `NotFound`; one behind a folder of the mode 0 with `PermissionDenied` (the mode was set back).
- Read, not run: `crates/pero-state/src/file/prune.rs`, for what a removal answers when somebody else took the run (`Kept(Absent)` at each of its four steps) and for what `runs_size` counts.
- Not run: two cleanups as two processes and two trims at once (section 9 is by reading); anything on Linux, as the user root or as a second user; the product, which does not exist; whether `sudo` keeps `HOME` on macOS. No real path was written to, created in or removed from.

### Left for the backlog, with the reason

- The home folder from the user database and not from `HOME` (F6): a function of `pero-platform` with `unsafe`. Not asked for, because 235 answers the question behind the check for every caller.
- What OR6 and OR10 do not find: a folder above the home folder under a name that the system does not report, such as `/System/Volumes`; a home folder below the data root under other names; one export mounted twice. The marker closes them.
- The rest of F2: the weight of one run in the usual case, and what the other cleanup removed during one measurement in two rare layouts (section 9). Closing it takes a lock or a measurement before every removal.
- Two trims at once (F4): stated, not prevented.
- OT8 and OB3 have no case in this task: the first binds later tasks, the second says that there is no bound.

### Leftovers of iteration 2

Under `target/design2-230/` of this worktree, ignored by git, 0.6 MB; they go with `cargo clean` in the worktree or with the worktree. Nothing was removed with `rm`.

- `probe/home.rs` and the program built from it.
- `scratch/alias-1/`: a few folders, two links to folders beside them and one empty file.
- `looks-1.log`, `home-1.log`, `build-home-1.log`, `consistency-1.txt`, `reread-root.txt`, and `edit1.py` to `edit8.py`, the scripts that replaced text in the two files and in `docs/open-questions.md`.

## Acceptance tests

Step 2a, from the specification of design 2 (approved in design review 2). Written without the product, which does not exist yet: the target does not compile in the workspace until the developer has built the interface of section 5, and it was made to compile by no stub and no product code.

### Files

Added or changed under `tests/acceptance/`, and nothing else there; no line of another target and no line of the harness under `tests/acceptance/src/` is changed.

- `tests/acceptance/Cargo.toml`: one line under `[dev-dependencies]`, `pero-ops = { workspace = true }` (OX3).
- `Cargo.lock` (at the root, not under `tests/acceptance/`): one line, `"pero-ops"` in the dependencies of the package `pero-acceptance`, written by `cargo metadata --offline`. Nothing else in it changed.
- `tests/acceptance/tests/ops_prune/`, new, 9 files, 5506 lines, 93 test functions for the 80 cases of kind A:

| File | Lines | Tests | Cases |
| --- | --- | --- | --- |
| `main.rs` | 81 | 0 | the module list and the rules of the target: OT1 to OT7 as applied, the "did not run" rule |
| `support.rs` | 1782 | 0 | the conventions of `test-cases.md`: `Tmp` (`TMP`, `ROOT`, `clean`, `ALIAS`, `SIZE()`), `Out`, `Proof`, the fixtures, the pictures, the guard of OT6 |
| `interface.rs` | 655 | 4 | 1, 2, 3 |
| `settings.rs` | 434 | 10 | 4 to 13 |
| `root.rs` | 633 | 25 | 14 to 25, 106 to 110 |
| `age.rs` | 623 | 18 | 26 to 43 |
| `size.rs` | 407 | 9 | 44 to 51, 111 |
| `output.rs` | 375 | 9 | 52 to 60 |
| `daemon_log.rs` | 516 | 18 | 61 to 72, 112, 113 |

### The tests, by case

A test is named `case_<number>_…`; the number has two digits below 100. A case that the test cases split into tests has one function for each, `_a_`, `_b_` and so on. Cases 19, 21, 24, 25, 45, 57, 106 and 107 have their variants inside one function, each on a fresh start where the case asks for one.

`interface.rs`:

- 1: `case_01_every_name_of_section_5_is_exported_with_its_form_its_value_and_its_text`
- 2 (a): `case_02_a_outside_a_runtime_the_future_is_ready_at_its_first_poll`
- 2 (b): `case_02_b_on_a_runtime_the_result_is_the_same`
- 3: `case_03_the_path_of_the_log_of_the_daemon_and_the_default_bounds`

`settings.rs`:

- 4: `case_04_from_config_gives_the_data_root_and_the_three_rules_of_the_configuration`
- 5: `case_05_from_step_reads_the_four_variables_and_passes_every_other_pair_over`
- 6: `case_06_the_data_root_must_be_set`
- 7: `case_07_a_value_that_is_not_utf_8_and_an_empty_value_are_faults`
- 8: `case_08_a_time_rule_is_a_duration_that_is_not_zero`
- 9: `case_09_the_size_rule_is_a_whole_number_of_mebibytes_from_1_to_4294967295`
- 10: `case_10_a_name_with_the_prefix_that_is_none_of_the_four_is_unknown`
- 11: `case_11_of_several_faults_the_first_in_the_order_is_reported`
- 12: `case_12_step_vars_gives_the_pairs_that_from_step_reads_back`
- 13: `case_13_a_rule_of_zero_is_refused_before_anything_is_looked_at`

`root.rs`:

- 14: `case_14_a_text_that_is_no_absolute_path_without_dots_and_control_characters_is_refused`
- 15: `case_15_the_root_of_the_file_system_is_refused_by_its_text_before_the_home_folder`
- 16: `case_16_a_link_to_the_root_of_the_file_system_is_refused_by_what_it_is`
- 17 (a): `case_17_a_nothing_at_the_data_root_is_missing_and_nothing_is_created`
- 17 (b): `case_17_b_a_link_that_leads_nowhere_is_missing`
- 18 (a): `case_18_a_a_regular_file_at_the_data_root_is_not_a_folder`
- 18 (b): `case_18_b_a_link_to_a_regular_file_is_not_a_folder`
- 19: `case_19_a_data_root_that_is_the_home_folder_or_above_it_as_a_text_is_refused`
- 20 (a): `case_20_a_a_link_to_the_home_folder_is_the_home_folder`
- 20 (b): `case_20_b_a_home_folder_that_is_given_as_a_link_to_the_data_root_is_found`
- 20 (c): `case_20_c_a_link_to_a_folder_above_the_home_folder_is_refused`
- 20 (d): `case_20_d_the_home_folder_is_found_before_the_owner_is_asked`
- 21: `case_21_a_data_root_below_the_home_folder_passes_and_so_does_no_home_folder`
- 22: `case_22_a_user_that_does_not_own_the_data_root_is_refused_and_nothing_is_touched`
- 23 (a): `case_23_a_a_data_root_that_is_a_link_to_a_folder_is_cleaned_where_the_link_leads`
- 23 (b): `case_23_b_a_data_root_behind_a_link_is_cleaned_where_the_link_leads`
- 24: `case_24_the_text_of_the_data_root_is_taken_as_it_is_given`
- 25: `case_25_the_order_of_the_checks`
- 106: `case_106_a_second_spelling_of_the_home_folder_is_the_home_folder`
- 107: `case_107_a_second_spelling_of_a_folder_above_the_home_folder_is_refused`
- 108 (a): `case_108_a_a_home_folder_below_the_data_root_under_its_own_names_is_refused`
- 108 (b): `case_108_b_the_home_folder_below_the_data_root_is_found_before_the_owner_is_asked`
- 108 (c): `case_108_c_without_the_link_the_data_root_beside_the_home_folder_is_cleaned`
- 109: `case_109_a_data_root_behind_a_regular_file_cannot_be_looked_at`
- 110: `case_110_a_home_folder_that_cannot_be_looked_at_refuses_the_cleanup`

`age.rs`:

- 26: `case_26_the_time_rules_remove_an_old_run_and_the_logs_of_a_younger_one`
- 27: `case_27_a_run_falls_under_a_rule_when_its_end_is_exactly_the_rule_before_now`
- 28: `case_28_the_walk_ends_at_the_first_run_whose_id_is_too_young`
- 29: `case_29_a_rule_counts_from_the_end_of_a_run_and_not_from_its_start`
- 30: `case_30_the_start_time_stands_for_the_end_of_a_finished_run_that_has_none`
- 31: `case_31_a_run_state_with_an_old_time_never_makes_a_run_go_earlier_than_its_id_allows`
- 32: `case_32_keep_logs_never_touches_a_run_folder_without_a_usable_run_state`
- 33: `case_33_keep_runs_removes_a_run_folder_without_a_usable_run_state`
- 34: `case_34_keep_logs_that_is_longer_than_keep_runs_is_no_error_and_never_acts`
- 35: `case_35_every_standing_is_met_by_the_time_rules_as_the_specification_says`
- 36: `case_36_nothing_of_a_run_with_a_marker_is_removed_by_any_rule`
- 37: `case_37_a_young_folder_without_a_run_state_stays_whatever_the_rule`
- 38: `case_38_the_walk_asks_for_the_next_page_after_a_thousand_runs`
- 39: `case_39_the_walk_goes_over_every_workflow_and_leaves_their_folders`
- 40: `case_40_a_second_cleanup_finds_nothing_to_do_and_no_trace_of_the_first`
- 41: `case_41_with_no_rule_set_no_run_folder_and_no_log_is_removed`
- 42: `case_42_every_cleanup_begins_with_the_sweep_whatever_the_rules`
- 43: `case_43_a_run_that_is_created_while_the_cleanup_works_is_reached_by_no_rule`

`size.rs`:

- 44: `case_44_the_size_rule_removes_the_oldest_runs_until_the_estimate_is_within_the_rule`
- 45: `case_45_a_size_within_the_rule_removes_nothing`
- 46: `case_46_one_byte_above_the_rule_removes_one_run`
- 47: `case_47_a_rule_that_cannot_be_met_removes_every_finished_run_and_is_a_failure`
- 48: `case_48_the_size_is_taken_after_the_time_rules_have_worked`
- 49: `case_49_a_run_that_both_passes_keep_is_counted_by_both_and_noted_once`
- 50: `case_50_the_size_rule_removes_a_run_folder_without_a_usable_run_state`
- 51: `case_51_the_oldest_run_goes_first_whatever_its_space_and_its_workflow`
- 111: `case_111_a_size_pass_that_meets_a_run_that_is_gone_leaves_the_rule_to_the_other_cleanup`

`output.rs`:

- 52: `case_52_a_run_that_cannot_be_removed_is_one_failure_and_the_walk_goes_on`
- 53: `case_53_a_regular_file_at_runs_stops_the_cleanup_at_the_sweep`
- 54: `case_54_a_link_at_runs_stops_the_cleanup_and_is_not_gone_through`
- 55: `case_55_a_regular_file_at_active_stops_the_cleanup`
- 56: `case_56_what_is_not_of_the_layout_is_counted_named_and_left`
- 57: `case_57_the_first_line_is_written_before_anything_is_touched`
- 58: `case_58_a_control_character_in_a_path_is_written_as_the_replacement_character`
- 59: `case_59_the_report_names_twenty_runs_and_counts_all`
- 60: `case_60_a_link_at_the_steps_of_a_run_blocks_its_logs_and_is_not_gone_through`

`daemon_log.rs`:

- 61: `case_61_on_linux_nothing_at_the_path_of_the_log_is_looked_at`
- 62: `case_62_nothing_at_the_path_of_the_log_is_absent_and_nothing_is_created`
- 63 (a): `case_63_a_a_log_of_exactly_the_bound_is_not_trimmed`
- 63 (b): `case_63_b_an_empty_log_is_not_trimmed`
- 64: `case_64_a_log_above_its_bound_is_cut_to_its_last_whole_lines_in_place`
- 65: `case_65_a_log_without_a_line_feed_is_cut_at_the_bound`
- 66: `case_66_a_line_feed_that_is_the_last_byte_begins_no_kept_part`
- 67: `case_67_keep_bytes_above_max_bytes_is_taken_as_max_bytes`
- 68 (a): `case_68_a_a_link_at_the_path_of_the_log_is_never_opened`
- 68 (b): `case_68_b_a_folder_at_the_path_of_the_log_is_refused`
- 68 (c): `case_68_c_a_log_with_a_second_name_is_refused`
- 69 (a): `case_69_a_a_log_of_exactly_16_mib_is_within_the_default_bound`
- 69 (b): `case_69_b_a_log_one_line_above_16_mib_is_cut_to_its_last_4_mib_of_whole_lines`
- 70: `case_70_the_trim_comes_before_the_sweep_and_the_rules_and_counts_as_freed`
- 71: `case_71_only_the_file_with_the_name_of_the_log_at_the_top_of_the_data_root_is_the_log`
- 72: `case_72_a_trim_that_keeps_nothing_leaves_the_file_with_no_bytes`
- 112: `case_112_a_kept_part_that_overlaps_the_place_it_is_copied_to_is_copied_whole`
- 113: `case_113_a_log_that_cannot_be_opened_is_one_failure_and_the_cleanup_goes_on`

### Safety, as built

- Every call of `prune` goes through `Tmp::prune_into` (`clean` and `call` use it) or, in case 2 (b) alone, stands directly behind `Tmp::assert_inside`. `prune_into` first proves what its `Proof` names, and only then calls:
  - `Inside`, the usual one: the canonical path of the data root lies below the canonical path of the `TempDir` that the test holds, and is not that path (OT4).
  - `Alias(folder)`, cases 106 and 107: the folder is `Inside`, and the second spelling has its device number and file number; otherwise the test fails without the call.
  - `NoFolder`, the cases that expect `Missing`, `NotAFolder`, `Inspect` or a refusal before the root is looked at: the text lies below `TMP`, has no `..`, and no folder is at it.
  - `NamesNothing`, cases 14 and 25 (d): the test fails for the user 0, and it fails where anything is at the text, absolute or not. The test only looks; it never joins such a text to a folder.
  - `FileSystemRoot`, cases 15 and 16 alone: the test fails for the user 0. Both tests also call `fail_for_user_0` as their first statement after the `TempDir`.
- A store of the test is built only by `Tmp::store_over`, which proves that the folder above the data root is in the `TempDir`. The meddling writer of case 111 removes through that store. No test calls `remove_dir`, `remove_file` or `set_len`; the `TempDir` removes itself.
- A link that leads beside the data root leads into `Out`, a second `TempDir`, whose picture is taken before and compared after (cases 54, 56, 60, 68 (a)). The pictures and `pero_acceptance::tree` follow no link; case 16 takes no picture after it made its link to `/`.
- No test reads or sets a variable of its process, starts a process, sends a signal, sleeps or reads a clock. The home folder is `PruneContext::home`, and the step variables are pairs handed to `PruneSettings::from_step`. Case 2 (b) starts one scoped thread, to call the product where no runtime is.
- A mode that a case changes is under `ModeGuard`, which sets it back when the test ends, also when it fails, and sets no mode through a symbolic link (cases 52, 110, 113).

### "Did not run"

A case that cannot run fails; none passes silently.

- The user 0: cases 14, 15, 16, 25 (d), 52, 110 and 113 fail before the product is called.
- Permission bits that are not honoured: cases 52, 110 and 113 probe them (a write into the folder of the mode `0o555`, a look below the folder of the mode `0o000`, an open for writing of the file of the mode `0o400`) and fail when the probe succeeds.
- Blocks: `big` fails where a synced file of 1 MiB reports less than 1 MiB on disk; `SIZE()` fails where two readings differ; cases 36, 43 and 49 fail where what stays weighs no more than 1 byte on disk.
- `ALIAS`: the helper writes one line directly to standard error, also when the test passes, that says which form the case ran with and, for the link form, that the case then does not tell a comparison of folders from one of canonical paths.

### Readings

Where a case left a choice, this is what the test does. None of them is a flaw of the specification.

- Case 2: the two cleanups work in two `TempDir`s, so the first line differs and, with delayed allocation, the bytes on disk may. "The same lines" is tested as: each call wrote exactly the five lines of case 26 with the numbers of its own report; the counts and the weights (`≡`) of the two reports are equal; the two trees are equal.
- Case 7: beside the eight calls of the case, the data root as the only pair with the byte `0xFF` and with the empty value is tested too; it is the same sentence of OV5.
- Case 14: the start condition of `NamesNothing` above is added by the test.
- Case 21 (f): nothing is at `TMP/dat`.
- Case 30: `context.json` is written beside `run.json`, as `hand` does.
- Counts that a case does not name and that follow from it are asserted where they make the case sharper: the counts beside those that the case names (27, 28, 31), `by_size.visited` 3 in case 43 (OZ4), `yielded` false in 36, 44 and 47, `swept.failed` 0 in the second call of 52, `freed_bytes()` in 69.
- Lines: where a case names the place of a line, the place is asserted; the whole list only where the case says "exactly" (26, 41, 42, 44, 53, 62, 64, 68, 70) and in 63 (a), where it follows from section 5.8. A `failure:` or `kept:` line is asserted to stand before the line of its part, as section 5.8 says.
- Case 1 holds the derives of section 5 (`Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Default` as the specification writes them), the `From` conversions and the boxed report, beside what the case lists.

### The findings of design review 2

- F17: nothing changed. Cases 20 (d) and 108 (b) expect `HomeFolder` for a user that does not own the data root, the order as specified (OR6 and OR10 before OR7). A later fix of F17 that moves OR7 changes `case_20_d_…` and `case_108_b_…`, through specification review.
- F18: no case of kind A; it is about OL7 with OL16 and unit case 83.
- F19: no change. No test asserts that nothing below the data root was looked at; the cases that expect `Root` assert that no line was written and that nothing changed.
- F20: the ids of later tasks; nothing for the tests.
- F21: nothing now. For (b): the data roots of this target are made in `support.rs` (`Tmp::store_over` and the by-hand fixtures of `Layout`) and by the `folder(…)` and `write(…)` calls of the tests that build a data root by hand, most of them in `output.rs` and `daemon_log.rs`; a marker will need a change in those places, through specification review.
- F22: answered in `Tmp::alias`: the line on standard error names the form, and the device and file number are compared before the product is called. On this Mac both cases ran with the first form.
- F23: wording of the documents; nothing for the tests.

### What could not be written as specified

Nothing. No sentence of the specification or of the test cases had to be guessed, and the specification gives the home folder and the step variables as values, so no case needs the environment.

One observation for the designer, P3, not a flaw of a test: case 107 does not by itself hold D26 in OR6. In both of its variants the home folder lies below the data root under its own names, so OR10 refuses a build whose OR6 compares canonical paths; against the model, that fault alone failed case 106 only, and case 107 failed once OR10 was taken out as well. Case 106 and unit case 114 hold D26.

### What was checked

All on macOS, as the normal user (502), offline, with time limits.

- `cargo fmt --all -- --check` in the worktree: clean.
- The 80 cases of kind A each have a test: counted by the case number in the names.
- In the workspace, `cargo check --offline --locked -p pero-acceptance --test ops_prune` fails as it must: every error is an unresolved name of `pero_ops`, or follows from one. `--locked` holds, so `Cargo.lock` is whole.
- A throwaway model of `pero_ops`, written from section 5 and section 8 of the specification, in a workspace of its own under `target/acc-230/model/`, not committed. Its public items are those of section 5, text for text, without `clap`. Against it the target builds, clippy with `-D warnings` and the `clippy.toml` of the workspace is clean, and **all 93 tests pass**, run first one file at a time and then together. Both `ALIAS` cases ran with the first form.
- What the runs found: no fault of the model. The first run of `root.rs` failed three tests (22, 24, 106) on a fault of `support.rs`: the text of a line of `LINES(n)` was 40 bytes before its line feed. Fixed in the helper.
- Whether the tests can fail: 33 faults were put into the model, one at a time, each inside what a `TempDir` holds (no fault touched OR1, OR2 or OR5, so `/` was refused throughout). 31 were caught: a comparison of canonical paths in OR6 (106); no OR10 (108); OR7 before OR6 (20 (d), 108 (b)); no OR7 (22); every refusal of a look as `Missing` (109); an unreadable home folder passed over (110); the text check of OR3 dropped (19, 25); the rules of zero checked behind the root (13, 25); the cut not at a line feed, the bound taken as `<`, the names not counted, the trim on Linux, the trim before the first line, the trimmed bytes not in `freed:` (cases among 24, 57, 61 to 72 and 112; the trim on Linux failed eight cases outside the log cases as well); the end of a run ignored, the bound of "past" taken as `<`, the walk not ended at a young run, the logs removed where the run falls under `keep_runs`, a leftover removed by `keep_logs`, a run without logs counted in `logs` (the cases of the time rules); a size equal to the rule not taken as met (45); no yield (111); an unmet size rule taken as complete (1, 36, 43, 47, 49, 111); notes beyond 20 (59); a control character written as it is (58); no `foreign:` line (56, 58); no `stopped:` line (53); an error of the writer ignored (57); `daemon_log_path` with the `/` characters kept (3); an unknown step variable passed over (10, 11); a size of 0 accepted (9, 11). Two were not caught, and both need failures that no case of kind A makes: more than 20 `failure:` lines (unit case 80) and the failures of the sweep not counted (unit case 78).

### What was not run

- The product: it does not exist. No test of this target has run against anything but the model, and no file outside a `TempDir` of a test was removed or trimmed.
- Linux: nothing. There the two `ALIAS` cases run with the link form.
- The user 0, a second real user, a file system that does not honour permission bits or does not report blocks: the start conditions for them are written and were never met.
- `scripts/check.sh`: red until the developer has built the interface, because this target does not compile.

### Leftovers

Under `target/acc-230/` of this worktree, ignored by git; nothing was removed with `rm`, and nothing I started still runs.

- `model/`, under 100 KB: the throwaway model (`pero-ops/src/lib.rs`, with the switch for the faults set to 0), the stand-in package whose test target points at the real `main.rs`, and `mutants.sh`. Not to be committed.
- `build/`, about 740 MB: the build output of that workspace. It goes with `cargo clean --target-dir target/acc-230/build`, with `cargo clean` in the worktree, or with the worktree.
- `out/`: the output of the builds, the runs, clippy and the faults.

## Development 1

Step 3, iteration 1, 2026-12-30, on the acceptance tests frozen at 84b8cd3. Built in `crates/pero-ops/` alone; no file under `tests/acceptance/` and no file of another crate was changed (`git diff --exit-code 84b8cd3 HEAD -- tests/acceptance/` prints nothing).

### What was built, and where

| File | Lines | What |
| --- | --- | --- |
| `Cargo.toml` | | The dependencies of OX1 and no other: `clap`, `pero-config`, `pero-contracts`, `pero-platform`, `pero-state`, `thiserror`; for the tests `tempfile` and `tokio` with `macros` and `rt`. `Cargo.lock` gained the list of these names under the package `pero-ops` and no `[[package]]` entry |
| `src/lib.rs` | 77 | The crate documentation of L5 and the exports of L1; no public module |
| `src/prune.rs` | 82 | `PruneArgs`, `PruneContext`, `prune`: the rules of zero (OV10), the checks of the root, the one `FileStore` over the text that passed them (OR9), then the cleanup |
| `src/prune/root.rs` | 278 | OR1 to OR7 and OR10 as one function, `check`, over the trait `Looks` (L6): `metadata` and `canonicalize`, a path in, the answer of the system out. `SystemLooks` is `std::fs`; it only looks |
| `src/prune/settings.rs` | 200 | `PruneSettings`, `from_config`, `from_step`, `step_vars`, the constants of the variables |
| `src/prune/cleanup.rs` | 482 | The trim call, the sweep and the two walks, generic over `S: PruneStore` (L2), with the lines written as they arise |
| `src/prune/daemon_log.rs` | 255 | `daemon_log_path`, the bounds, and the trim of OL2 to OL16 |
| `src/prune/report.rs` | 355 | `PruneReport` and its parts, and every line of section 5.8 |
| `src/prune/error.rs` | 307 | The errors of sections 5.3 and 5.7 |
| `src/prune/tests.rs` and `src/prune/tests/` | 3 116 | The unit tests: `root.rs`, `script.rs` (`SCRIPT`), `walks.rs`, `daemon_log.rs`, `texts.rs`, `args.rs`, `settings.rs` |

How the points of safety are built:

- **The order in `prune`.** `check_rules`, then `root::check`, then `FileStore::new` over `settings.data_root`, then `cleanup`. Before `check` has returned `Ok`, nothing is written to `out`, no store exists and the trim is not reachable. A look that fails refuses, but for a home folder that is not there and a tail of OR10 that is not there or lies behind something that is no folder.
- **Removal.** The crate has no call of `remove_file`, `remove_dir`, `remove_dir_all`, `rename` or of anything that creates. What goes below the data root goes through `remove_run`, `remove_run_logs` and `sweep_leftovers` of the store that `prune` built.
- **The one file that is written** is the one at `daemon_log_path(settings.data_root)`, and only for `Platform::Macos` in the context: a look with `symlink_metadata`, an open for reading and writing without `create`, `truncate` and `append`, the comparison of what was opened with the look, reads and writes at positions, one `set_len` to a length that is less than the length read last.
- **The platform** is the value of the context: both branches are compiled and tested on both systems, and the crate has no `cfg(target_os)`.
- **Every look once (OR11).** `check` keeps the answers it got, so a path that comes up twice, the data root as a folder above the canonical home folder and `/` at the end of that chain, is looked at once and compared with the answer of OR4 or OR5.

### Departures from the specification

None in behaviour that a statement fixes. Four points that the specification leaves open were taken the simplest way and are in `docs/open-questions.md`, section `## 230-ops-prune`, "Development 1":

1. **A read of the search of OL7 that gives no byte** ends the trim with `Changed` at once (design review 2, F18). The specification names only the reads of OL8 and OL9 in OL16; a search that went on would get the same answer one read later. Unit case 83 (f) holds both moments.
2. **A writer that fails at the line `stopped:` or at the last line after the store stopped the cleanup:** the answer stays `Stopped` with the cause of the store.
3. **`by_age` is `Some`, with all counts 0, when the first listing of the time rules fails:** the pass has begun when it is entered.
4. **A removal that keeps a run with the standing `Finished`** counts nowhere; the merged store gives no such answer.

Two smaller things a reviewer should know:

- The size pass asks for a further page only while its rule is not met (OZ3: it compares before every run, and so before the listing that would bring the next one). Unit case 74 (f) therefore has `met` false at its stop: a later listing of a pass whose estimate is within the rule is never asked.
- The doc comment of `from_step` holds the text `std::env::vars_os()`, word for word from section 5.3, so command 94 matches that one comment line. The crate reads no variable.

### The unit cases of kind U

All in `src/prune/tests/`; a test is named by its case.

| Case | Tests |
| --- | --- |
| 73 | `walks::case_73_the_calls_of_a_cleanup_in_their_order` |
| 74 | `walks::case_74_a_…` to `case_74_g_…`, seven tests; (e) runs on `#[tokio::test(flavor = "local")]`, because only a runtime makes the `JoinError` of `PruneError::Worker` |
| 75 | `walks::case_75_a_failure_at_one_run_is_counted_and_the_walk_goes_on` |
| 76 | `walks::case_76_a_run_that_is_gone_is_counted_nowhere_by_the_time_rules` |
| 77 | `walks::case_77_a_removal_that_keeps_a_run_counts_it_by_its_new_standing` |
| 78 | `walks::case_78_the_failures_of_the_sweep_are_counted_and_the_first_is_named` |
| 79 | `walks::case_79_the_size_rule_removes_until_its_estimate_is_within_the_rule` |
| 80 | `walks::case_80_the_report_holds_twenty_failures_and_counts_all` |
| 81 | `walks::case_81_a_writer_that_fails_stops_the_cleanup_where_it_failed`, and `case_81_on_linux_…` |
| 82 | `walks::case_82_a_run_is_noted_once_and_the_report_names_twenty_runs` |
| 83 | `daemon_log::case_83_a_…` to `case_83_g_…`, seven tests; "no read was tried again" is held by `a_read_that_gives_no_byte_ends_the_copy_at_once`, over a file of the test that records its reads |
| 84 | `root::case_84_the_text_of_a_data_root_follows_the_rules_of_the_configuration_for_a_path` |
| 85 | `args::case_85_the_command_has_the_one_flag_step_and_nothing_else` |
| 86 | `walks::case_86_what_is_foreign_is_what_the_first_listing_of_the_cleanup_saw` |
| 87 | `walks::case_87_the_walk_of_the_time_rules_asks_page_after_page_and_ends_at_a_young_run` |
| 88 | `texts::case_88_…`, four tests |
| 89 | `walks::case_89_a_rule_that_passes_the_largest_time_reaches_no_run` |
| 114 | `root::case_114_a_…` to `case_114_g_…`, seven tests, over a table of the test |
| 115 | `walks::case_115_a_b_…` and `case_115_c_…` |

Beside the cases there are tests of what the cases leave: a path that is looked at once, the checks of the text that look at nothing, the looks of the system over folders of a `TempDir`, the copy in rising order with short reads, the sums that stop at the largest number, the step variables that are no UTF-8, the order of the rules of zero.

Reading for case 84: for the texts `/` and `/.` the load of the configuration answers `Overlap`, because the data root then holds the other two roots. That is no `ValueError`, so the test takes it as "the text passed the rules for a path", which is what the check of OR1 says of both.

Reading for case 83 (c): the test keeps the first file open before it moves the other file over the name, so that it can prove afterwards that neither was written.

### Safety of the unit tests (OT1 to OT7)

- The walks run over `SCRIPT`, which touches no file; their data root is a text that names nothing and that nothing looks at, because the context has `Platform::Linux`. The one walk with `Platform::Macos`, case 81, has a data root in its own `TempDir`, with no log, and asserts at its end that the folder is still empty.
- The trim runs only on a file `data/daemon.log` in the `TempDir` of its test. What a test does to such a file itself, it does as a writer or a hand would: it appends, cuts with `set_len`, and in case 83 (c) moves another file of the same folder over the name.
- The checks of the root run over a table of the test, or over folders and links of the test's `TempDir`; they only look. `/` is named as a data root in one test, `the_checks_of_the_text_look_at_nothing`, which fails at its start for the user 0, expects the refusal, and gives the checks a table without an entry, so that a look would be recorded and fail the test.
- No test reads or sets a variable of its process, starts a process, sends a signal, changes a mode, sleeps or reads a clock. No path comes from an argument, the working directory, `$HOME`, the repository or `target/`.

### What ran

All on macOS, as the normal user (502), each run with a time limit and its output in a file under `target/dev1-230/`. The order was the one asked for: the checks of the root were written first, and only their unit tests and the frozen tests with `root` in their name ran until both were green; then the rest.

| What | Times | Result |
| --- | --- | --- |
| `cargo test -p pero-ops`, with the tests of the root checks alone | 3 | 11 of 12 at first: case 84 of the test met `Overlap` for the text `/` (see the reading above), a fault of the test; then 12 of 12 |
| `cargo test -p pero-acceptance --test ops_prune -- root` | 1 | 28 passed: the 25 of `root.rs` and 3 whose name holds the word |
| `cargo test -p pero-acceptance --test ops_prune` | 1 whole, then every file 3 times | 93 passed at the first run of the product, and in each of the 21 runs by file: 4, 10, 25, 18, 9, 9 and 18 |
| `cargo test -p pero-ops` | 1, and once more inside the check | 58 passed |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 1, and once more inside the check | Clean |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | 1 | Clean |
| `scripts/check.sh` (case 90) | 1 | Green: 65 lines `test result: ok.`, 3 283 tests passed in sum, which is the 3 132 of main, the 93 frozen tests and the 58 unit tests; no line `FAILED` |
| Commands 93, 94 and 96 | 1 | 93: no match of the first list outside test code; of the second, outside test code, only `OpenOptions`, `set_len` and `write_all_at` in `src/prune/daemon_log.rs`. 94: two comment lines at first, the doc comment of `from_step` named above and the word "unsafe" in a sentence of `cleanup.rs`, which was reworded; no match in code. 96: `FileStore` only in `src/prune.rs`; no other trait of the store is named |
| Command 95 | 1 | Only files of section 11; `Cargo.lock` gains no `[[package]]` entry |

Both `ALIAS` cases, 106 and 107, ran with the first form in every run: the line of the helper names `/System/Volumes/Data`.

No run showed anything looked at, removed or trimmed outside the temporary folder of a test, and I have no reason to suspect one.

### What did not run

- Nothing on Linux: no container was started. The Linux build is held by clippy for the Linux target alone; the tests run there first in the check of the pull request.
- Nothing as the user 0 or as a second user; no `pero prune` as a command, which the binary does not have; two cleanups as two processes; anything under launchd.
- The frozen tests were not run against a product with faults put in: the acceptance test author did that against the model.

### Leftovers

Under `target/dev1-230/` of this worktree, ignored by git: the logs of the runs above (`unit-root-1.log` to `unit-root-3.log`, `acc-root-1.log`, `acc-all-1.log`, `acc-files.log`, `unit-1.log`, `clippy-mac-1.log`, `clippy-linux-1.log`, `check-1.log`). They go with `cargo clean` or with the worktree. Nothing was removed with `rm`, nothing I started still runs, and no test left a folder behind that I know of: every `TempDir` removes itself.

## Code review 1

The findings, the seeded faults and what ran are in `code-review-1.md`. Verdict: approved, with six P3 findings for the backlog.

### Leftovers

- `target/cr1-230/` of this worktree, ignored by git: the logs of the check and of the test runs, the driver of the seeded faults (`mutate.py`, `faults.py`, `faults2.py`, `faults3.py`) with the diff and the output of each of the 94 faults under `mut/`, and the scripts and logs of the Linux runs under `linux/`. It goes with `cargo clean` or with the worktree.
- The Docker volume `pero-linux-target-230`, made for this review: the build output of the Linux runs. No session of this loop may remove a volume, so it stays for the person: `docker volume rm pero-linux-target-230`.
- The empty folder `cr1-230` at the top of the Docker volume `pero-linux-ext4`, the temporary folder of the Linux test runs on ext4. The tests left nothing in it.

No source file was changed and put back wrongly: every seeded fault was undone with `git checkout -- <file>`, and `git status --porcelain` was empty after each. Nothing was removed with `rm`, no container is left, and nothing that I started still runs.

## Integration 1

The verdict, the runs and their output are in `integration-1.md`. Verdict: approved.

### Leftovers

- `target/it1-230/` of this worktree, ignored by git: the logs and the scripts of the runs. They go with `cargo clean` or with the worktree.
- Three empty folders in the Docker volume `pero-linux-ext4`: `it1-230/20261230T201137-run-1`, `it1-230/20261230T201137-run-2` and `it1-230/20261230T201137-run-3`, with their parent `it1-230`. They were the temporary folders of the Linux runs on ext4; the tests left nothing in them. No session of this loop runs `rm`, so they stay for the person.
- The Docker volume `pero-linux-target-230` now also holds the Linux build of the whole workspace.

## Publish

Attempt 1, on macOS, before the one push. No product code and no test was changed.

- `git fetch origin`, then `git merge origin/main` (`6f11752`, the merge of task 123 in `pero-wrapper`): clean, the merge commit is `1425053`. The only file both sides touched was `docs/open-questions.md`, merged automatically.
- `scripts/check.sh` on the merged tree: green, "all checks passed". 3 327 tests passed in 67 lines `test result: ok.`, none failed, none ignored.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: clean.
- `cargo build --workspace --locked`: clean, so `Cargo.lock` is complete.
- The freeze: `git diff --exit-code 84b8cd3 HEAD -- tests/acceptance/tests/ops_prune/ tests/acceptance/Cargo.toml` is empty. Against `origin/main` the branch adds the nine files of `tests/acceptance/tests/ops_prune/` and one line, `pero-ops = { workspace = true }`, in `tests/acceptance/Cargo.toml`, and changes nothing else under `tests/acceptance/`.
- Not run: `pero prune` itself, and anything on Linux; the tests run on Linux first in the check of the pull request.

### Leftovers

`target/publish-230/` of this worktree, ignored by git: the logs of the runs above and the text of the pull request. They go with `cargo clean` or with the worktree. Nothing was removed with `rm`, and nothing I started still runs.
