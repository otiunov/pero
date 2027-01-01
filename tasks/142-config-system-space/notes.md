# 142-config-system-space: notes

## Design, iteration 1

### What was written

- `tasks/142-config-system-space/spec.md`: the specification. The interface is in section 4, the numbered statements in section 5, what the daemon does with it (300) in section 6, the board matters in section 11.
- `tasks/142-config-system-space/test-cases.md`: 51 cases: 37 acceptance cases for one new target, `config_system_space`, 3 unit cases, 6 reading cases and 5 command cases.
- `docs/open-questions.md`, the section `## 142-config-system-space`. It stands directly behind the section `## 231-ops-system-space`, whose design it continues, and in front of `## 027-harness-exe-callers`. That is not the end of the file, where main and the other branches append, and the file has the attribute `merge=union`, so a merge keeps both sides in any case.

### The decisions, in short

- One method, `Spaces::add_system(&mut self, name, config, values)`, which changes the loaded value in place and leaves it as it was on an error. `Spaces::load` does not change.
- The caller passes the name, and every name but `system` is refused. The three values of the daemon (the variables as pairs, the two lists of default notification commands) travel in `SystemValues`. The apps root, the zone and the pools come from the `Config` that is passed. `Spaces` keeps nothing new.
- The values are those of 231, R2 to R8, each with one origin (specification, 5.2).
- The name stays reserved in `Spaces::load` as today. No existing error type changes.
- Access needs nothing new: the space has an empty `access()`, and the merged rule of 133 and 140 gives it to administrators and owners alone. No change of `pero-access`, and no task for it.
- No configuration is read again while the daemon runs (131, D21). A later task that builds a `Spaces` anew calls `add_system` on it.
- No new dependency, no split, no new row, no frozen test that changes.

### What was read

- `CLAUDE.md`; in `docs/concept.md` the parts on spaces, settings, access, notifications and “Cleanup and retention”.
- `tasks/231-ops-system-space/` in full; the specifications of 131, 132, 133, 140, 016, 027, 220 and 221 as far as the decisions touch them; the specification of 202 in its own worktree, read only.
- `crates/pero-config/src/`; how `pero-engine`, `pero-preflight`, `pero-access` and `pero-ops` use a `Space`.
- The frozen targets `config_spaces`, `config_access`, `config_secrets` and `ops_system_space` of `tests/acceptance/`.
- The rows of 138, 202, 206, 232, 235 and 300. The board is on the branch `board`; the rows were read through git from this worktree, and no folder of another worktree was opened for them.

### What ran

Everything ran on macOS, in a scratch copy of the tracked tree under `target/design1-142/copy/`, with the build folder `target/design1-142/build/`. The copy holds a prototype of the interface of section 4: `src/system.rs` (170 lines), `add_system` in `src/spaces.rs` (about 60 lines) and the two lines of `src/lib.rs`. Nothing of it is in the tracked tree.

- `df -h /System/Volumes/Data` in front of the first build: 56 GB free.
- `cargo test -p pero-config --test proto_system`: 7 tests passed. What they held is listed in section 13 of the specification.
- `cargo clippy -p pero-config --lib -- -D warnings`: passed.
- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and in front of every other run of the acceptance crate: 1 passed.
- `cargo test -p pero-acceptance --test proto_system_space`: 3 tests passed, in three runs. They held X2, X3, X4 and X5 of the specification; the last one started a real `pero wrapper` through the launcher of the harness, with a script of the test as the program of the step.
- The eight frozen targets of `pero-config`, unchanged, against the prototype: `config_access` 42 passed, `config_main` 62, `config_secrets` 64, `config_spaces` 72, `config_link_premise` 3, `config_links` 20, `config_open` 31, `config_sources` 60; none failed.
- `ls -d ~/.pero` at the start and at the end: no such folder.

### Not verified

- Nothing ran on Linux. No Linux fact decides anything here: the new code asks nothing of the operating system, and its one question to `jiff` is the one that `Spaces::load` asks on both systems.
- No daemon was started, and no `pero` binary by hand. What 300 builds from section 6 was not prototyped.
- `scripts/check.sh` as a whole did not run, and the unit tests inside `pero-config` ran only as far as the targets above build the crate.
- The acceptance cases 1 and 2 of `test-cases.md` (the surface and the texts of values built by hand) have no twin in the prototype; the texts of five refusals were printed by it and are quoted in section 4.

### Slips of the rules

- One search early in the session had a pattern with backticks inside double quotes, so the shell tried to run the word between them as a command (`command not found`, twice) and the search failed. Nothing was started and nothing was changed. The rule asks for single quotes or a pattern file; it was kept from then on.
- No command was refused. No `rm`, no push, no branch switch, no process stopped.

### Left under `target/`

`cargo clean` removed the build folder `target/design1-142/build/` (2.4 GiB). What is left can only be removed with `rm`, so it stays, for the person:

- `target/design1-142/copy/`: the scratch copy of the tracked tree with the prototype (sources only).
- `target/design1-142/`: nine log files, `case67.log`, `frozen-a.log`, `frozen-b.log`, `proto-clippy.log`, `proto-config.log`, `proto-config-2.log`, `proto-cross.log`, `proto-cross-2.log` and `proto-cross-3.log`.

Both lie below `target/`, which git ignores.

## Acceptance tests

Step 2a, written from the approved specification (design review 1) in front of development. The branch was first updated with main 1b86457; the merge was clean.

### Files

One new target, `config_system_space`, found by the acceptance crate from `tests/<name>/main.rs`. No existing file under `tests/acceptance/` changed: no line of `tests/acceptance/Cargo.toml`, nothing in `tests/acceptance/src/`.

- `tests/acceptance/tests/config_system_space/main.rs`: the module list and the rules of the target.
- `tests/acceptance/tests/config_system_space/support.rs`: the conventions of `test-cases.md` (`CFG`, `LOAD`, `BASE`, `VALUES`, `HOOK`, `ADDED`, `REFUSED`, `CHAIN`, the zone helper).
- `tests/acceptance/tests/config_system_space/fixture.rs`: `FIX`, `DVALUES`, the definition text and the script that stands in for the binary in a step.
- `tests/acceptance/tests/config_system_space/surface.rs`, `addition.rs`, `refusals.rs`, `reserved.rs`, `secrets.rs`, `access.rs`, `preflight.rs`, `engine.rs`: the tests.

### The tests

37 tests for the 37 acceptance cases, one each. The unit cases 38 to 40, the reading cases 41 to 46 and the command cases 47 to 51 are not acceptance tests.

| Case | Test | File | Statements |
| --- | --- | --- | --- |
| 1 | `case_01_the_crate_root_exports_the_call_the_values_and_the_two_error_types` | `surface.rs` | L1, section 4 |
| 2 | `case_02_every_error_prints_the_text_of_the_specification` | `surface.rs` | C9 |
| 3 | `case_03_an_addition_gives_the_system_space_its_values` | `addition.rs` | A1, A2, V1 to V7 |
| 4 | `case_04_the_system_space_stands_at_its_place_in_the_byte_order_of_the_names` | `addition.rs` | A2 |
| 5 | `case_05_nothing_else_of_the_spaces_changes` | `addition.rs` | A3, A4 |
| 6 | `case_06_schedules_are_on_whatever_the_daemon_says_and_no_value_comes_from_the_main_file` | `addition.rs` | V6, V8 |
| 7 | `case_07_without_a_main_file_and_without_a_space_the_system_space_is_the_only_one` | `addition.rs` | A1, A2, A3 |
| 8 | `case_08_every_value_of_a_variable_is_kept_byte_for_byte` | `addition.rs` | V2 |
| 9 | `case_09_the_variables_are_the_pairs_alone` | `addition.rs` | V2, V8 |
| 10 | `case_10_each_list_keeps_its_commands_in_their_order` | `addition.rs` | V7 |
| 11 | `case_11_no_default_command_of_the_main_file_reaches_the_system_space` | `addition.rs` | V7, V8 |
| 12 | `case_12_the_system_space_sees_the_pools_of_the_daemon` | `addition.rs` | V5 |
| 13 | `case_13_the_values_of_the_daemon_are_those_of_the_configuration_of_the_call` | `addition.rs` | V3, V4, V5, V9 |
| 14 | `case_14_equal_spaces_with_the_same_addition_are_equal` | `addition.rs` | A4 |
| 15 | `case_15_a_load_after_an_addition_returns_no_system_space` | `addition.rs` | A7, N1 |
| 16 | `case_16_the_system_space_is_added_once` | `addition.rs` | A6, C1, C3 |
| 17 | `case_17_every_name_but_system_is_refused` | `refusals.rs` | C1, C2, A5, N5 |
| 18 | `case_18_a_zone_that_does_not_exist_is_refused_in_front_of_the_variables` | `refusals.rs` | C1, C4, A5 |
| 19 | `case_19_the_zone_utc_is_never_looked_up_and_a_zone_that_exists_is_taken` | `refusals.rs` | C4, V4 |
| 20 | `case_20_a_key_that_is_no_variable_name_is_refused_with_its_place` | `refusals.rs` | C5, C9 |
| 21 | `case_21_a_key_that_comes_twice_is_refused_with_both_places` | `refusals.rs` | C6 |
| 22 | `case_22_a_value_with_a_control_character_is_refused` | `refusals.rs` | C7, C9 |
| 23 | `case_23_the_pairs_are_checked_in_their_order_and_each_in_the_order_key_new_value` | `refusals.rs` | C1, C5 to C7 |
| 24 | `case_24_a_command_that_has_not_the_form_of_one_is_refused_with_its_list_and_place` | `refusals.rs` | C8 |
| 25 | `case_25_the_first_fault_of_a_command_and_the_first_faulty_command_are_reported` | `refusals.rs` | C1, C8 |
| 26 | `case_26_nothing_else_of_a_command_is_looked_at` | `refusals.rs` | C8, V7 |
| 27 | `case_27_a_folder_named_system_stays_ignored_and_is_not_the_folder_of_the_system_space` | `reserved.rs` | N3, A3 |
| 28 | `case_28_a_provider_built_after_the_addition_knows_the_space_and_has_no_name_for_it` | `secrets.rs` | X1 |
| 29 | `case_29_a_provider_built_in_front_of_the_addition_does_not_know_the_space` | `secrets.rs` | X1 |
| 30 | `case_30_the_map_of_the_spaces_gives_the_system_space_to_administrators_and_owners` | `access.rs` | X2 |
| 31 | `case_31_nobody_else_sees_the_system_space` | `access.rs` | X2 |
| 32 | `case_32_a_map_built_in_front_of_the_addition_hides_the_space_from_an_administrator` | `access.rs` | X2 |
| 33 | `case_33_the_target_space_of_apply_has_the_values_of_the_system_space` | `preflight.rs` | X3 |
| 34 | `case_34_the_built_in_definition_passes_the_check_against_the_system_space` | `preflight.rs` | X4 |
| 35 | `case_35_without_values_the_check_names_the_two_variables_of_the_definition` | `preflight.rs` | X4, V8 |
| 36 | `case_36_an_engine_built_in_front_of_the_addition_does_not_know_the_space` | `engine.rs` | X5 |
| 37 | `case_37_an_engine_built_after_the_addition_runs_the_definition_in_the_system_space` | `engine.rs` | X5, V2, V3 |

Every case that expects an error goes through `REFUSED`, which compares the spaces after the call with a clone taken in front of it. So A5 is held by the cases 16 to 25, and not by the cases 17 and 18 alone.

### The four readings of design review 1, as kept

- F1: `MAP` of the cases 30 to 32 is the conversion of 133 without the line that inserts `system` with empty grants. The expected map of case 30 has that entry, built by hand.
- F2: case 36 starts nothing. It builds the engine and the launcher of the harness, asks for a run and gets `UnknownSpace`; the file `P.args` does not exist afterwards. Only case 37 starts a process, a real `pero wrapper` through `pero_acceptance::launcher`, bounded by `pero_acceptance::within`, and the step ends by itself.
- F3: the target holds none of the texts `pero_exe`, `get_program`, `get_envs` and `current_exe`. The search `git grep -n -E 'pero_exe|get_program|get_envs|current_exe' -- tests/acceptance/tests/config_system_space` gives no line; it also gives none with `Command::` and `process::` added. The variable name `PERO_EXE` is written in upper case, which the search does not take.
- F9: the last sentence of case 34 is the report of `check_file` with `TargetSpace::of(&FC, space).environment(names.as_ref(), None)`, compared with the first report.

### Where a test holds more than its case says

Each of these rests on a statement of the specification and fails no code that keeps it.

- Case 2 also asks for the chain of every `Command` value (its text, a colon and a space, and the text of the source), and that a value without a source has a chain equal to its text.
- Case 10 compares the recovered command member by member. Case 12 also asks that `db` of `team` is `Pool { owner: Space(team), limit: 2 }`. Case 14 names the pair that `d` lacks, `A`.
- Case 17 also asks, after each refusal, that `system` is absent and that the spaces are three. Case 18 also asks that `timezone()` of the configuration is the zone of the case.
- The cases 23 (c) and 25 (f) compare the whole `VarKey` value, with the error of `VarName::new("bad")`.
- Case 24 has one call more for each of `E1` to `E5`: values with two valid commands in `notify_failed` and with `HOOK("ok")` and `Ei` in `notify_recovered`, which is refused as `Command` with `NotifyRecovered` and the place 1. C8 says “its place in that list”, and without this call no test told a place counted in its own list from one counted over both lists (the fault 34 below).
- Case 33 also asks that `path` is the `bin` folder of the fixture, a colon and the step path of the harness. Case 34 also asks that `notify_failed` of the space is the one command `tell failed` and that `PRUNE_EXTRA` is no variable of it. Case 35 compares only the step keys of the commands.
- Rule T1: the paths outside a temporary folder that a test names are texts of the cases, and nothing is opened at them: `/opt/pero/bin/pero`, `/elsewhere/apps`, `/s/team.env` and `/abs`.

### What ran

The tests cannot compile against the tracked tree, which has no `add_system`. They ran against a stand-in, in two scratch copies of the tree of the merge commit af7835d below `target/acc-142/`: `copy/` for macOS and `lcopy/` for Linux, each with its own build folder. The stand-in is `crates/pero-config/src/system.rs` (the three types of section 4 with their texts, and the checks C5 to C8), a block at the end of `src/spaces.rs` (`add_system`) and two lines of `src/lib.rs`. It was written from the specification. Nothing of it is in a tracked file, and neither the prototype of the designer in `target/design1-142/` nor that of the reviewer in `target/dr1-142/` was opened.

To write a stand-in that builds a `Space`, these merged lines of `crates/pero-config/src/` were read, and no other line of that crate: the `mod` and `pub use` lines of `lib.rs`; the signatures of the public functions of `load.rs`, `secrets.rs` and `environment.rs`; the two variants of `SecretsError`; and in `spaces.rs` the imports, the members of `Spaces` and of `Space`, `get`, `Pool`, `PoolOwner`, `IgnoredFolder`, the function that asks whether a zone exists and the function that builds a pool. That is merged code of 131 and 133, and the task has no code of its own yet. No expected value of a test comes from it.

macOS, in `copy/`:

- `df -h /System/Volumes/Data` in front of the first build: 98 GiB free; 95 GiB in front of the last container run.
- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first: 1 passed.
- `cargo test -p pero-acceptance --test config_system_space`: 37 passed, none failed, in seven runs. The last three ran the files as they are committed, in 0.41 s, 0.39 s and 0.40 s.
- `cargo fmt -p pero-acceptance -- --check`: no difference. `cargo clippy -p pero-acceptance --all-targets -- -D warnings`: passed.
- The fault 34 alone, after case 24 had its call more: 36 passed, case 24 failed.

Linux, `ubuntu:26.04` in one container at a time, as an ordinary user, `lcopy/` mounted read-only, the build folder `/tgt/u142a/t` in the volume `pero-linux-target-137`:

- `case_67` alone and first: 1 passed.
- The target without a fault, three times, and once more behind the fault runs: 37 passed each time. No `pero` process was left, and the home folder of the user had no `.pero`.
- The container ran three times. The first run had the tests without the added call of case 24; the second had it, with one line that the linter then refused (a clone where a reference was enough); the third ran the files as they are committed. The numbers of the three runs are the same except for the fault 34.

### The faults

The stand-in holds 81 deliberate faults, each switched on by a number in an environment variable of the test process, so no fault needs a build of its own. One run of the target for each fault, on Linux:

- Third run, the committed files: 81 of 81 faults fail at least one test.
- First run, without the added call of case 24: 80 of 81. The survivor was the fault 34, a place in `notify_recovered` that is counted from the length of `notify_failed`. No case has a valid command in `notify_failed` in front of a faulty one in `notify_recovered`, so the call was added to case 24.

What the faults are, and the cases that fail for them:

| Faults | What is wrong | Cases that fail |
| --- | --- | --- |
| 1 to 8 | Every name is taken; the presence of the space is asked in front of the name; a second call replaces the space or is `Ok`; the zone is not asked, is asked behind the values or in front of the presence, or `Etc/Unknown` counts as a zone | 16, 17, 18 |
| 9 to 21 | A key that is no name is skipped; a place counted from 1; of two equal keys the last or the first wins silently; a wrong `first`; the last of three reported; equal values taken; a value not checked, or checked for ASCII control characters alone; the value asked in front of the key; all keys in front of all values; an empty value refused; a value trimmed | 3, 5, 8, 14 to 16, 20 to 23, 25, 28 to 31 |
| 22, 23 | The variables of the main file join the pairs, or win over them | 3, 9, 14, 16, 33, 34, 37 |
| 24 to 31 | A check of a command is off, or two checks are in the other order | 24, 25 |
| 32 to 35, 44 | `notify_recovered` in front of `notify_failed`; the commands in front of the variables; the place over both lists; the other list named; a place counted from 1 | 24, 25 |
| 36 to 39 | More is refused than C8 names: a `run` with a control character, a `workdir` that starts with `/` or with `./`, any secret | 3, 5, 10, 14 to 16, 26, 28 to 31 |
| 40 to 43, 68 | The secrets of a command sorted; the two lists exchanged; the default commands of the main file added; equal commands merged; only the first command kept | 3, 10, 11, 16, 26, 33 to 37 |
| 45 to 56, 67, 82 to 84 | One value of the space is wrong: folder-managed; `schedules_on` from the configuration or `false`; no apps root, one with a slash at its end, or two; the zone `UTC`; no pool, one pool, an owner `Space`, a limit one too high; a folder, a file, a parent, a secrets file or an access entry | 3, 6, 12, 13, 16, 19, 27, 28, 30, 31, 33 to 37 |
| 57 to 59 | The system space at the end, at the start, or in front of a name that only begins alike | 3 to 6, 9, 11 to 16, 27, 29 |
| 60 to 64 | A refused call leaves the space, or a space of the refused name, behind; an accepted call changes `files_folder()`, `ignored()` or another space | 5, 6, 17, 18, 20 to 25, 27 |
| 65 | “Already added” is kept for the process and not in the value | 34 of the 37 |
| 70 to 80 | A text: a value without quotes or not escaped, a full stop, an upper-case start, no list name, exchanged places, a missing source; a `default()` that is not empty | 1, 2, 6, 22 |

No fault survives, so no unit test is asked of the developer on their account. What the tests do not reach is what `test-cases.md` gives to the unit cases 38 to 40 and the reading cases 41 to 46: the place in an empty list, a thousand pairs, no panic for any text, and that the new code asks nothing of the file system, the environment or the clock.

### Not verified

- The tests never ran against an implementation of the task, only against the stand-in. A stand-in written by the author of the tests shares his reading of the specification.
- The faults ran on Linux; on macOS only the fault 34 ran, because a loop over the faults is a script and ran where a script may run.
- `scripts/check.sh` as a whole did not run, and of the acceptance crate only the new target and `case_67` ran. The linter ran over every target of the acceptance crate in `copy/`.
- Case 19 (a) calls no zone helper and is meant to hold on a machine without a time zone database. Both machines have one, so that is not shown.

### Left out, refused, slips

- No case was left out, and nothing is open for the specification review.
- No command was refused. No `rm`, no push, no branch switch, no process stopped, no `pero` started by hand. `ls -d ~/.pero` at the start and at the end: no such folder.
- One command meant to print a commit id printed the merged `crates/pero-config/src/spaces.rs` instead. Its first fifty lines, which were among the lines listed above, were shown; the rest went to a file that was not opened.
- The lint failure of the one added line was found after the second container run had started, so a third run was needed.

### Left under `target/acc-142/`

`cargo clean` removed the two build folders: `target/acc-142/build/` on the Mac (2.2 GiB) and `/tgt/u142a/t` in the volume (2.2 GiB, at the end of each container run). What is left can only be removed with `rm`, so it stays, for the person:

- `src.tar`: the archive of the tree of af7835d.
- `copy/`: the scratch copy for macOS with the stand-in, a scratch line in its `tests/acceptance/Cargo.toml`, and a link at `copy/tests/acceptance/tests/config_system_space` that points to the folder of the tests in the worktree. Cargo does not find a target behind a link by itself, hence the line.
- `lcopy/`: the scratch copy for Linux with the stand-in, a copy of the tests and the two scripts of the container run.
- `out/`: the logs of the runs, twenty files.
- `standin/`: an empty folder.
- In the volume `pero-linux-target-137`: the empty folder `/tgt/u142a`.

All of it lies below `target/`, which git ignores.

## Development 1

Development, iteration 1. The implementation was written from the specification; neither the prototype of the designer (`target/design1-142/`), the copies of the reviewer (`target/dr1-142/`) nor the stand-in of the test author (`target/acc-142/`) was opened.

### Files

Three files of `crates/pero-config`, as L3 asks, and this file. `Cargo.toml`, `Cargo.lock` and everything under `tests/acceptance/` are unchanged.

- `crates/pero-config/src/system.rs`, new: `SystemValues`, `SystemSpaceError` and `SystemCommandError` as section 4 has them, letter for letter; two functions that are visible inside the crate only, `vars` (C5 to C7: the pairs into a map) and `check_commands` (C8, for one list); a private `check_command`; and ten unit tests.
- `crates/pero-config/src/spaces.rs`: the method `Spaces::add_system` behind `ignored()`, two import lines, the comments of `Spaces` and of `Space::managed_by` (L5), and three unit tests with two helpers at the end of the test module. `Spaces::load` and every function that it calls are unchanged, and none got a wider visibility: the method stands in the same file and calls the private `zone_exists` and `pool` as they are.
- `crates/pero-config/src/lib.rs`: the module line, the export line, the paragraph “Built by task 142-config-system-space” at the end of the crate documentation, and one sentence of the paragraph of 131 (below).

### How the statements are held

- C1: `add_system` asks in this order: the name; a binary search for `system`, whose `Err` is the place of the insertion and whose `Ok` is `AlreadyAdded`; the zone; `system::vars`; `check_commands` of `notify_failed`; `check_commands` of `notify_recovered`. The place of a command is counted by `enumerate` over its own list.
- A5: the `Space` is built and inserted behind the last check, and nothing between the checks changes `self`. There is one `insert` and no other write.
- V1 to V9: every member of the new `Space` is set in one struct expression from the origin that the table of 5.2 names; `schedules_on` is the literal `true`.
- L2: the new code has no `std::fs`, no environment, no clock, no log, no indexing; `jiff` is asked through `zone_exists`, at most once.

### Readings

- **Where the body stands.** Section 7 leaves it to the developer. `add_system` is in `src/spaces.rs`, because it builds a `Space` from its private members and uses the two private helpers of that file; the checks that need none of that are in `src/system.rs`. So L4 holds without its exception.
- **A repeated key.** `system::vars` keeps a second map from a key to the place of its first pair, next to the map of the values. It is dropped when the function returns; for the values of 231 it has at most a handful of entries.
- **F5 of design review 1 (`src/load.rs`).** Not changed. The comments of `Config::vars` (“the variables that every space has”) and of `Config::schedules_on` (“in a space that does not say”) are inexact for the system space, but L3 and reading case 42 limit the diff of the crate to three files, and reading case 44 speaks of the comments of `Spaces`, `Space::managed_by`, `add_system` and of the crate documentation only. The new paragraph of the crate documentation says that nothing of `[vars]` reaches the system space unless the daemon passes it and that its schedules are on whatever the setting is. **Proposed follow-up (P3, `pero-config`, comments only):** in `src/load.rs`, `Config::vars` reads “the variables that every space of a load has”, and `Config::schedules_on` gains “the built-in system space is always on”.
- **Reading case 44, the crate documentation.** The paragraph of 131 said “the set of spaces, which are those with a space file and those found as folders of the spaces root”. It now reads “the set of spaces that a load returns, which are … (the built-in system space is added afterwards, see below)”. That is the one sentence of an earlier paragraph that was changed; `src/lib.rs` is a file of the task.
- **Case 24 of the frozen tests.** The added call per `E1` to `E5` passes: a place in `notify_recovered` is counted in that list, from 0.
- **Unit case 38.** Held through `add_system` itself, on loaded spaces: no space; only names in front (`a`, `sys`, `syste`); only names behind (`system-2`, `system_x`, `systems`, `t`); and one on each side.
- **Unit case 40.** The loop goes over 17 texts as key and value (289 pairs, each call twice) and as `run` and `workdir` with three timeouts (867 commands), and compares every answer with the rule, so it also fails for a wrong answer and not only for a panic.

No question for the specification review, and nothing new for `docs/open-questions.md`.

### What ran

macOS, in the worktree with its own build folder:

- `df -h /System/Volumes/Data`: 92 GiB free in front of the first build, 87 GiB in front of the container run.
- `cargo test -p pero-config`: 141 passed, none failed (128 before this task, 13 new).
- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and in front of every other run of the acceptance crate: 1 passed.
- `cargo test -p pero-acceptance --test config_system_space`, three times: 37 passed each time (6.46 s, 0.66 s, 0.51 s); the cases 36 and 37 passed in each.
- The eight frozen targets of `pero-config`, in one command: `config_access` 42, `config_link_premise` 3, `config_links` 20, `config_main` 62, `config_open` 31, `config_secrets` 64, `config_sources` 60, `config_spaces` 72; none failed.
- `scripts/check.sh` as a whole, under `timeout 3000`: “all checks passed”, exit code 0; 95 test targets, 4 598 tests passed, none failed. It holds the formatting, the linter over the workspace and the build.
- `git diff --exit-code 2a5b459 HEAD -- tests/acceptance/tests/config_system_space`: empty.
- No `pero wrapper` process and no `pero` process of a build folder was left (`pgrep` found none). `ls -d ~/.pero` at the start and at the end: no such folder.

Linux, one container `pero-linux-dev1-142` (`docker run --rm --init`, `ubuntu:26.04`, kernel 7.0.12-linuxkit, 12 processors, Rust 1.101.0), the worktree read-only at `/src`, the build in `/tgt/u142d/t` of the volume `pero-linux-target-137`, `/t` as the temporary folder, builds and tests as the user with the id 1001:

- `cargo fmt --all -- --check`: exit code 0.
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: exit code 0.
- `case_67` alone and first: 1 passed.
- `config_system_space`, three times: 37 passed each time (5.69 s, 0.04 s, 0.05 s); the cases 36 and 37 passed in each, case 37 with a real `pero wrapper`.
- `cargo test -p pero-config`: 141 passed.
- Afterwards the process list of the container held the shells of the run and nothing named `pero`; the home folder of the user had no `.pero`.
- `cargo clean` removed the build folder (8 911 files, 3.1 GiB).

### Not run

- No seeded fault against the unit tests; the 81 faults of the test author ran against the acceptance tests, not against this code.
- On Linux: `scripts/check.sh` as a whole, the eight frozen targets and the dashboard checks. The new code asks nothing of the operating system.
- No daemon and no `pero` binary by hand.
- Case 19 (a) on a machine without a time zone database.

### Slips of the rules

- The first log of the session, of the unit tests, was written to `target/dev1-142-unit.log`, one level above the scratch folder `target/dev1-142/`. It is below `target/`, which git ignores, and stays there.
- No command was refused. No `rm`, no push, no branch switch, no process stopped.

### Left on disk

Removable only with `rm`, so it stays, for the person; all of it below `target/`, which git ignores:

- `target/dev1-142/`: the two scripts of the container run (`linux.sh`, `linux-inner.sh`) and seven logs (`case67.log`, `new-1.log` to `new-3.log`, `frozen.log`, `check-mac.log`, `linux.log`).
- `target/dev1-142-unit.log`.
- In the volume `pero-linux-target-137`: the empty folder `/tgt/u142d`.
- The worktree's own build folder `target/debug` was used and not cleared, as the rules of the session ask.

## Publish

Publish, attempt 1, on 2027-01-01. No code and no test was changed.

### What was checked

- `git fetch origin`: `origin/main` is still `1b86457`, and it is an ancestor of the branch. So main was not merged, and no second whole check ran: the check of integration 1 stands (macOS “all checks passed”, 4 598 tests; Linux in a container “all checks passed”, 4 595 tests), on the tree of `5514058`, which differs from the pushed head in this section alone.
- The tree was clean in front of this section.
- `git diff --exit-code 2a5b459 HEAD -- tests/acceptance/tests/config_system_space`: exit code 0.
- `git diff --name-status origin/main...HEAD -- tests/acceptance/`: the eleven added files of `tests/acceptance/tests/config_system_space/` and no other.
- A search of the added lines of `git diff origin/main...HEAD` for a home folder, a user name, a machine path or a mail address: four lines, all in this file, each with the text `ls -d ~/.pero`, which names no machine and no user. Nothing else.
- `ls -d ~/.pero` at the start: no such folder.

### What is pushed

The head that is pushed is the commit that adds this section, directly on top of `5514058`; the branch has nine commits over main `1b86457`. One push, without force, then the pull request against main. Nothing is committed after the push, so the number of the pull request and the result of the check on GitHub are in the report to the main session and not here.

### Left on disk

Below `target/`, which git ignores, removable only with `rm`: `target/publish-142/` with the diff of the branch (`branch.diff`) and the text of the pull request (`pr-body.txt`).
