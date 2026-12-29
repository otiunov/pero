# 131-config-spaces: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, and the section `## 131-config-spaces` of `docs/open-questions.md`. No product code and no test in the source tree.

### What was built and run

Everything below lies under `target/design-probe-131/` in the task worktree, which git ignores. All of it ran on macOS; nothing ran on Linux.

1. **A probe program**, `target/design-probe-131/probe/`: a package of its own (an empty `[workspace]` table in its manifest, so that it is no member of the workspace) with `toml`, `serde`, `jiff` and `pero-contracts`. Built with `cargo build --offline --release` and run. It gave:
   - The places that `toml` 1.2 reports, for every text of the test cases that names a line and a column: a key of a table (its first character, the quote for a key in quotes), a value, an element of an array, an unknown key (column 2 for a `[table]` header), a missing key of a command (the line of its `{` or of its `[[…]]` header), a key that comes twice.
   - That a table read into `BTreeMap<Spanned<String>, Spanned<T>>` gives its keys in byte order with the place of each.
   - `jiff::tz::TimeZone::get`: the first call of a process took about 1 ms (7 ms on a cold cache), because the names of the time zone database are listed once, and each later call less than 0.5 ms. The lookup does not look at upper and lower case. `Etc/Unknown` returns a zone without a name. `Mars/Olympus`, `+02:00`, `Europe/Berlin` followed by a space, `localtime` and `posix/Europe/Berlin` are refused.
2. **A throwaway implementation**, `target/design-probe-131/pero-config/`: a copy of `crates/pero-config` brought up to the design (five more settings of the main file, two more rows of `SETTINGS`, the new error variants, `Spaces::load` with its five steps). It added 760 lines to the 1 567 of the crate, without documentation comments. `cargo test --offline` in that folder:
   - Its unit tests pass: the 19 of 130 and one new, for case 26.
   - `tests/config_main/`, a copy of the frozen acceptance tests of 130: 61 of 62 pass. The one that fails is case 55 of 130, which reads `crates/pero-config/src` two folders above the manifest of the acceptance crate; from the place of the copy that folder does not exist. The rule that the case checks was looked at with `grep` on the sources of the copy: no line names one of the six texts.
   - `tests/config_spaces/`: the 72 cases of kind A written out, as 77 test functions (some cases share a function, some have two). All pass. Every expected value of kind A in `test-cases.md` comes from this run, except where the list below says otherwise.
3. **Three facts of the file system**, tried in the session’s scratch folder: a file with a name that is not UTF-8 cannot be created on macOS (error 92); listing a regular file gives `ErrorKind::NotADirectory`; asking about a link that leads nowhere gives `ErrorKind::NotFound`.

### What was only worked out by hand

- Everything about Linux: that listing a regular file gives `ErrorKind::NotADirectory` there too, that the Linux image of the check has the two zones of the tests (the package `tzdata`), and that `mkfifo` is at hand (the frozen case 72 of 130 already needs it).
- Case 73 (a name that is not UTF-8): macOS does not let a test create such a name, so no run covers it. It is of kind U and works on the name as a value.
- The cases of kind C: the workspace was never built with the change. That `Cargo.lock` changes by one line and that no package is new follows from reading it: `jiff` is a package of the lock file already, and `pero-contracts` depends on it.
- The estimate of the size of the task (specification, section 10) beyond the 760 lines that were counted.
- The cost of `Spaces::load` as a whole was not measured; only the calls of `jiff` were.

### Decisions that a reader should know first

- The task is split: 134-config-sources takes the scan of a space folder and the lookup of a working directory (specification, section 10). The board line of 131 loses “sources”.
- The configuration is read once, at the start of the daemon (D21). This is the answer to the question of 016, and `docs/open-questions.md` marks it for the person.
- Whether a time zone exists is asked only by `Spaces::load` (D16). The first plan was to ask in the two loads of 130 as well; that would have widened 130 G2 and E3 (a load opens one file and reads nothing of the process), because `jiff` reads the time zone database and the variable `TZDIR`.
- Nothing that 130 froze is changed. Two things of 130 that this task would have chosen otherwise, and keeps: an unknown zone of the daemon is not reported as `ConfigError::Value` with the place where it was written, because a `Config` holds the values and not their places, and two `Config` values are equal by their values alone (130 R5); so it is `ConfigError::UnknownTimeZone` with the text, and the message names the setting; and the variants of `ConfigError` for a file say “the configuration file” for a space file too, with its path.

### Leftovers

No `rm` was run. What is left:

- `target/design-probe-131/` in the task worktree: the sources of the two scratch packages, 37 files and about 400 kB. Their build output was removed with `cargo clean` in each; to run them again, `cargo test --offline` in `target/design-probe-131/pero-config/` builds it anew. `cargo clean` at the root of the worktree removes the folder with the rest of `target/`.
- `/private/tmp/claude-502/s/192299795534/scratchpad/p131.6xKUV6/`: an empty file `afile` and a link `dangling` that leads nowhere, from the third point above. It lies in the temporary folder of the system and can only be removed with `rm`.

## Design review, iteration 1

The review is `design-review-1.md`; it says what was run.

### Leftovers

No `rm` was run. The build output of the review was removed with `cargo clean` in `target/review-131/proto`, in `target/review-131/ws/crates/pero-config` and in `target/design-probe-131/pero-config`, where the review ran the designer’s tests. What is left:

- `target/review-131/` in the task worktree: the sources of two scratch packages (`proto/`, and `ws/crates/pero-config/`, a copy of the designer’s probe with one more test file) and `fs-scratch/` with the file `afile`, the folder `CaseProbe` and the link `dangling`, which leads nowhere. `cargo clean` at the root of the worktree removes it with the rest of `target/`.
- `target/review-131-board.md` in the task worktree: a copy of the board, made with `git show board:tasks/board.md`. Removed by the same command.
- `/private/tmp/claude-502/-Users-otiun-Projects-20k-experiment-pero/cd09c99c-bfc4-40bd-acd7-1a98cde6c20c/tasks/ba3eg96vm.output`: the output of one test run, 7 kB. It lies in the temporary folder of the system and can only be removed with `rm`.

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` at commit 65317b1, design iteration 1, approved in `design-review-1.md`, before any code of the task exists. `crates/pero-config/src` was not opened. Nothing in the specification was missing for a test, and no case contradicts it. The designer's own write-up of the cases (`target/design-probe-131/pero-config/tests/config_spaces/`) was not read: the tests come from the two documents, so that they pass on the designer's implementation is a second reading of the cases and not a copy.

### Files to freeze

Added under `tests/acceptance/`, all new, twelve files of one test target, `config_spaces`:

- `tests/acceptance/tests/config_spaces/main.rs`: the module list and the rules of the tests.
- `tests/acceptance/tests/config_spaces/support.rs`: the conventions of `test-cases.md` as helpers (the case folder with `main`, `space`, `entry`, `folders`, `config`, `client`, `spaces`, `MF`, `SF`, `Ignored`; `MAIN`, `PROD`, `DEV`; `hook`, `SLACK`, `daemon`, `of`; `Value` and `File`; the chain); no tests.
- `tests/acceptance/tests/config_spaces/surface.rs`
- `tests/acceptance/tests/config_spaces/main_file.rs`
- `tests/acceptance/tests/config_spaces/files_folder.rs`
- `tests/acceptance/tests/config_spaces/file_text.rs`
- `tests/acceptance/tests/config_spaces/file_values.rs`
- `tests/acceptance/tests/config_spaces/paths.rs`
- `tests/acceptance/tests/config_spaces/spaces_root.rs`
- `tests/acceptance/tests/config_spaces/parents.rs`
- `tests/acceptance/tests/config_spaces/values.rs`
- `tests/acceptance/tests/config_spaces/general.rs`

Nothing else changed: `tests/acceptance/Cargo.toml`, `tests/acceptance/src/`, `tests/acceptance/tests/config_main/` and `Cargo.lock` are as on main (`git diff --exit-code main -- tests/acceptance/tests/config_main tests/acceptance/Cargo.toml tests/acceptance/src Cargo.lock` prints nothing). No manifest line was needed: the tests use `pero-config`, `pero-contracts`, `tempfile` and, for one check of the support file, `jiff`, which the acceptance crate already has under `[dev-dependencies]`.

Run them with `cargo test -p pero-acceptance --test config_spaces`.

### Tests and the cases they cover

72 tests, one for every case of kind A: the cases 1 to 25, 27 to 72 and 79. The number in a test name is the number of its case. Where a case is a table of loads, the test goes through the rows and names the row in the message of a failure.

#### `tests/acceptance/tests/config_spaces/surface.rs`

- `case_01_the_crate_root_exports_the_spaces_and_the_constants_have_their_values`: case 1
- `case_02_the_types_have_the_traits_and_the_methods_the_signatures_of_the_specification`: case 2
- `case_03_every_new_error_and_every_ignored_folder_prints_the_text_of_the_specification`: case 3
- `case_04_the_table_goes_on_with_the_time_zone_and_the_schedule_default`: case 4

#### `tests/acceptance/tests/config_spaces/main_file.rs`

- `case_05_without_the_five_settings_every_one_has_its_default`: case 5
- `case_06_a_main_file_with_the_five_settings_gives_their_values`: case 6
- `case_07_the_three_tables_may_be_written_in_every_form_of_toml`: case 7
- `case_08_the_two_variables_override_the_main_file_and_an_empty_one_overrides_nothing`: case 8
- `case_09_a_switch_in_a_variable_is_exactly_true_or_false`: case 9
- `case_10_a_switch_in_the_main_file_is_a_toml_boolean`: case 10
- `case_11_a_zone_is_refused_by_its_text_in_the_main_file_and_in_the_variable`: case 11
- `case_12_the_two_loads_of_130_do_not_ask_whether_a_zone_exists`: case 12
- `case_13_a_variable_is_a_variable_name_and_a_text_without_a_control_character`: case 13
- `case_14_a_pool_is_a_pool_name_and_a_count_written_as_an_integer`: case 14
- `case_15_a_default_notification_is_checked_value_by_value_and_read_strictly`: case 15
- `case_16_the_values_of_a_command_are_taken_as_they_are_written`: case 16
- `case_17_the_new_settings_are_checked_after_the_log_level_in_the_order_of_the_table`: case 17
- `case_18_the_tables_and_the_keys_of_a_space_file_have_no_variable`: case 18
- `case_19_the_keys_that_only_a_space_file_has_are_unknown_in_the_main_file`: case 19
- `case_20_a_client_accepts_the_five_settings_and_reports_their_faults_as_the_daemon_does`: case 20
- `case_21_two_configs_are_equal_exactly_when_the_five_settings_are_equal_too`: case 21
- `case_22_a_line_with_the_path_of_steps_in_front_of_the_tables_changes_no_other_setting`: case 22

#### `tests/acceptance/tests/config_spaces/files_folder.rs`

- `case_23_without_a_main_file_there_is_no_space_file_and_a_folder_is_a_space_with_the_defaults`: case 23
- `case_24_the_folder_of_the_space_files_need_not_exist_and_may_be_empty`: case 24
- `case_25_the_folder_is_found_from_the_text_of_the_path_of_the_main_file`: case 25
- `case_27_a_folder_of_the_space_files_that_is_a_file_cannot_be_listed`: case 27
- `case_28_an_entry_that_is_no_space_file_is_passed_over_whatever_it_is`: case 28
- `case_29_the_name_of_a_space_file_is_a_space_name`: case 29
- `case_30_a_space_file_for_the_built_in_space_is_refused_without_being_opened`: case 30
- `case_31_a_space_file_is_a_regular_file_of_bounded_size_in_utf8_and_a_link_is_followed`: case 31
- `case_79_a_pipe_a_socket_and_a_device_are_refused_or_passed_over_without_being_opened`: case 79

#### `tests/acceptance/tests/config_spaces/file_text.rs`

- `case_32_a_text_that_is_no_toml_document_or_has_an_unknown_key_is_refused`: case 32
- `case_33_a_value_of_the_wrong_toml_type_is_reported_at_the_value`: case 33
- `case_34_a_space_file_that_sets_nothing_gives_the_space_the_values_of_a_space_without_a_file`: case 34

#### `tests/acceptance/tests/config_spaces/file_values.rs`

- `case_35_a_mode_is_exactly_folder_or_api`: case 35
- `case_36_a_parent_is_a_space_name_other_than_system_and_the_name_of_the_space_itself`: case 36
- `case_37_the_folder_of_a_space_is_a_path_and_is_kept_as_it_is_written`: case 37
- `case_38_the_apps_root_of_a_space_is_a_path_and_is_searched_before_the_main_one`: case 38
- `case_39_the_zone_of_a_space_is_checked_by_its_text_and_must_exist`: case 39
- `case_40_the_zone_of_the_daemon_must_exist_and_is_asked_before_anything_is_listed`: case 40
- `case_41_the_three_tables_of_a_space_file_are_checked_as_those_of_the_main_file`: case 41
- `case_42_the_values_of_one_space_file_are_checked_in_the_order_of_the_specification`: case 42
- `case_43_the_space_files_are_read_in_the_byte_order_of_their_names`: case 43

#### `tests/acceptance/tests/config_spaces/paths.rs`

- `case_44_a_space_that_is_managed_through_the_api_has_no_folder_and_may_have_an_apps_root`: case 44
- `case_45_the_folder_and_the_apps_root_of_a_space_may_not_overlap_the_data_root`: case 45
- `case_46_the_socket_may_not_be_the_folder_or_the_apps_root_of_a_space_hold_it_or_lie_in_it`: case 46
- `case_47_the_paths_of_a_space_file_are_compared_with_nothing_else`: case 47

#### `tests/acceptance/tests/config_spaces/spaces_root.rs`

- `case_48_a_folder_of_the_spaces_root_is_a_space_and_other_entries_are_passed_over`: case 48
- `case_49_a_folder_that_cannot_be_a_space_is_ignored_and_listed_with_its_reason`: case 49
- `case_50_a_folder_named_system_makes_no_space`: case 50
- `case_51_a_link_is_followed_and_one_that_leads_nowhere_is_ignored`: case 51
- `case_52_a_space_with_a_file_and_a_folder_is_one_space`: case 52
- `case_53_a_folder_with_the_name_of_an_api_managed_space_is_ignored`: case 53
- `case_54_a_folder_with_the_name_of_a_space_that_names_another_folder_is_ignored`: case 54
- `case_55_the_path_of_a_folder_is_the_spaces_root_without_the_slashes_at_its_end`: case 55
- `case_56_a_spaces_root_that_does_not_exist_gives_no_folder_and_is_no_error`: case 56
- `case_57_a_spaces_root_that_is_a_file_cannot_be_listed`: case 57

#### `tests/acceptance/tests/config_spaces/parents.rs`

- `case_58_a_parent_is_a_space_with_a_folder_or_with_a_file`: case 58
- `case_59_a_parent_that_names_no_space_is_refused_at_its_place_in_the_file_of_the_child`: case 59
- `case_60_a_parent_cannot_have_a_parent_and_the_children_are_checked_by_name`: case 60
- `case_61_the_values_of_every_file_are_checked_before_the_parents`: case 61

#### `tests/acceptance/tests/config_spaces/values.rs`

- `case_62_the_example_of_the_specification_gives_every_space_its_values`: case 62
- `case_63_the_time_zone_is_the_own_one_then_that_of_the_parent_then_that_of_the_daemon`: case 63
- `case_64_the_schedule_default_is_the_own_one_or_that_of_the_daemon_and_never_of_the_parent`: case 64
- `case_65_the_variables_are_those_of_the_daemon_then_of_the_parent_then_of_the_space`: case 65
- `case_66_a_pool_has_an_owner_and_the_nearer_of_two_pools_with_one_name_is_seen`: case 66
- `case_67_a_space_file_replaces_the_default_notifications_for_each_event_that_it_names`: case 67
- `case_68_the_apps_root_the_folder_and_the_mode_of_a_parent_are_not_inherited`: case 68
- `case_69_the_spaces_stand_in_the_byte_order_of_their_names_and_are_found_by_name`: case 69

#### `tests/acceptance/tests/config_spaces/general.rs`

- `case_70_nothing_is_kept_between_two_loads_and_nothing_is_created`: case 70
- `case_71_the_chain_of_every_error_and_the_text_of_an_ignored_folder_are_one_line`: case 71
- `case_72_no_text_of_a_space_file_makes_a_load_panic`: case 72

### How the points of the design review were honoured

- **Finding 1, an array in the place of a table.** No expectation is frozen in either direction. The only text with an array in the place of a table whose result is compared is the one a numbered case states: case 15 (s), `notify = []`, expected as `ConfigError::File` at line 1 as the case says, with no column and no message. `vars = [[]]` stands only in case 72, which asks that the call returns and nothing more.
- **Finding 6, an integer outside the range of the reader.** Nothing beyond the cases: `db = 4294967296` is `NotACount` (case 14), and `db = 99999999999999999999` stands only in case 72, which asks for no panic.
- **Finding 9, the time zone database.** Zones that exist: `UTC`, `Europe/Berlin` and `America/New_York`, and no other. Zones that do not exist, exactly the four that the cases 39 and 40 name: `Mars/Olympus`, `Europe/Berlin` followed by a space, `+02:00` and `Etc/Unknown`. `europe/berlin` is given to `Config::load` only (case 12), never to `Spaces::load`. Case 71 uses `Mars/Oly`, U+0007 and `mpus`, which is refused by its text. No test looks at an offset or a rule of a zone. A test that gives `Europe/Berlin` or `America/New_York` to `Spaces::load` (cases 34, 39, 40, 62, 63 and 70) first calls `require_the_zone_database` of the support file, which asks `jiff` for the two zones and fails with a message that names the missing database and the package `tzdata`; the other 66 tests pass on a machine without the database.
- **Findings 3 and 5, upper and lower case.** No test creates two entries of one folder whose names differ only by case, and none expects such names to be one entry or two. `<t>/spaces/Prod` in case 54 and the parent `docs` next to the folder `Docs` in case 59 are texts in a space file; nothing with these names is created.
- **Findings 2, 4, 7 and 8.** Nothing is frozen beyond the numbered cases: no test for a report of a passed-over entry, for a warning about a missing spaces root, for a NUL in `run`, or for a parent whose folder N5 ignores.

### Open points

No expected value is open. What a case leaves unsaid, and what its test does:

- **Assertions beyond the “Expected” column**, each fixed by a statement of the specification and none of them a guess:
  - case 3: `source()` of every new variant is some or none as section 5.4 gives it, the two `From` conversions into `ValueError::Name` and `ValueError::EnvName`, the text of an `IgnoredReason` alone, and that the fields keep the control characters which the texts replace;
  - cases 9 and 11: the origin of the refused value is the variable (K1);
  - case 17: the place and the fault of the loads (1), (4), (5), (8) and (10);
  - case 23: `name()` of the space; case 25 (b): `files_folder()` (S1);
  - case 34: the names of the spaces and the folder of `plain`;
  - case 40: the folder in `ReadSpaceFiles`, and `ignored()` is empty;
  - case 42: the fault of every load, and the names of load (13);
  - case 43: the file in `SpaceFileName`, `NotAFile` and `ReservedSpace`;
  - case 46: the place and the fault of the last two loads;
  - case 47: the folder of `c`; case 57: the path in the second `ReadSpacesRoot`; case 58 (b): the parents;
  - case 70: the listing of the case folder is the same before and after the loads, and `/srv/repos/prod` exists afterwards exactly when it did before, so the test does not depend on the machine;
  - case 71: the reason `InvalidName`, the whole text of the ignored folder, and `all()` is empty.
- **Case 69, one assertion more.** `get` with the name `a-`, which no space has although two names start with it, is `None` (N1: `get` finds a space by its name). A seeded fault, a `get` that finds by the start of a name, passed the case as it is written.
- **Case 72.** The case says “new” for each text: the test takes a new case folder for each, runs `spaces()` with the entry `x.toml` next to the empty main file, then writes the same bytes to the main file and runs `config()`.

### How the tests were checked

The interface does not exist, so the committed tree does not compile the test target `config_spaces`, and `scripts/check.sh` is red on this branch until development. In the real workspace: `cargo fmt --all -- --check` passes; `cargo check --offline -p pero-acceptance --test config_spaces --locked` fails with 138 errors, all of them names of section 5 that `pero-config` does not have yet: unresolved imports, missing methods and variants, and four missing `From` conversions. `scripts/check.sh` itself was not run.

Against a stand-in, on 2026-12-29, on macOS 27.3.1 with the toolchain 1.101.0:

- **The stand-in.** A scratch workspace, `target/accept-131/ws/`: a copy of the root `Cargo.toml` and `Cargo.lock`, links to `clippy.toml`, `rust-toolchain.toml` and to every crate but `pero-config`, and a folder `tests/acceptance` with links to the real `Cargo.toml`, `src` and `tests`, so the test files that were compiled are the committed ones, with the manifest and the lints of the acceptance crate. `crates/pero-config` there is the manifest of the real crate with the line `jiff = { workspace = true }` and the sources of the designer's throwaway implementation, `target/design-probe-131/pero-config/src` (the copy of the reviewer in `target/review-131/ws/` has the same sources, `diff -r` shows nothing), with one line in front that turns the lints off for the stand-in. The lock file of the scratch workspace differs from the real one by the one line `"jiff",` of section 3.
- **Compiled and run.** `cargo test --offline -p pero-acceptance --test config_spaces`: 72 passed at the first run. After the last change of a test (the assertion of case 69): 72 passed in 15 runs in parallel and in one with `--test-threads=1`, each under 0.3 seconds. `cargo test --offline -p pero-acceptance --test config_main`, the frozen target of 130, in the same workspace: 62 passed, case 55 among them, which there reads the sources of the stand-in.
- **Linted.** `cargo clippy --offline -p pero-acceptance --test config_spaces --test config_main -- -D warnings`: no warning, for macOS and with `--target x86_64-unknown-linux-gnu`. The `clippy.toml` of the workspace was in force: a `std::thread::sleep` in a scratch function of the stand-in was rejected with its reason, “wait with the clock”.
- **Seeded faults.** A script, `target/accept-131/mutate.py`, changed the stand-in by one fault at a time and ran the 72 tests. Of 125 faults 123 made at least one test fail. First round, 113 seeds: 109 caught; 3 were no valid seeds (two did not change the order they were named for, one did not compile) and were seeded again; 1 survived, the `get` by the start of a name, and is caught since the assertion in case 69. Second round, 16 seeds (the 4 again and 12 new): 14 caught. The two that no test catches change nothing that a test can see on this machine: the path of a space file built from the folder with the slashes at its end cut off, which gave the same path in every test; and `UTC` looked up like any other zone, which only shows on a machine without the database and belongs to case 74, of kind R. The log of the first round, with the cases that caught each fault, is `target/accept-131/mutation-run.log`; the lines of the second round were printed and are not kept in a file, its 16 faults are the last 16 of the script. What was seeded, by group: the five steps of Z1 and their order; which entries are space files, their names and the order of the files; the kinds K2 to K8 with their places; the order of S7 and X1 to X3; the overlap rules; N3 to N6 for every kind of entry; H1 to H3; every rule of Q2 to Q10, each also as “inherited from the parent” where it is not and “not inherited” where it is; the strict reading (unknown keys, an optional timeout); the bound and the kind of a file; the messages; the two rows of `SETTINGS` and the two variables.
- **Case 79 with a wrong load.** A stand-in that does not ask for the kind of a file opens the named pipe: the tests of cases 31, 43 and 79 fail, case 79 when the watchdog of `wait_for` ends it, the run ended by itself after 62 seconds, and `pgrep -fl config_spaces` showed no process afterwards. Nothing was signalled.

Not checked: nothing ran on Linux; for Linux the tests were only compiled and linted. The cases with a named pipe, a socket, a device, file names with a line feed and the time zone database first run there in GitHub Actions. No command hit its time limit.

### Scratch files and leftovers

No `rm` was run, and no process was signalled.

- `target/accept-131/` in the task worktree: the scratch workspace `ws/` (sources and links, its build output removed with `cargo clean` there), `pristine-src/` (the sources of the stand-in, from which the script restores after every fault), `mutate.py`, its log and result files, and `names.md`, the list of test names above; 324 kB. It is under `target/`, ignored by git, and goes with the next `cargo clean` at the root of the worktree. The scratch folders of the design and of the review were read and not changed.
- The check in the real workspace left ordinary build output in `target/debug/` of the worktree, which the next build uses.
- The tests wrote only into temporary folders of `tempfile` and removed them, the named pipes, the socket and the files with a line feed in their names included. Folders named `.tmp…` that were seen in the temporary folder of the system while this session ran (two at one time, later one, `.tmpBJQwYG`) are sandboxes of the acceptance harness (they hold `apps`, `clock`, `output` and `pero.sock`), which the tests of this task never make: they belong to test runs of other sessions and were left alone.
- The output file of the background run of the script, `/private/tmp/claude-502/-Users-otiun-Projects-20k-experiment-pero/cd09c99c-bfc4-40bd-acd7-1a98cde6c20c/tasks/b23whwy2b.output`, is outside the worktree and can only be removed with `rm`; it stays.

## Development, iteration 1

### What was built

All of it in `crates/pero-config`; nothing outside the crate changed except the one line of `Cargo.lock` that section 3 of the specification names (`"jiff",` in the dependency list of `pero-config`).

- `Cargo.toml`: `jiff = { workspace = true }`, with the features of the workspace list and none added.
- `src/settings.rs`: the five constants of section 5.3 and the rows `timezone` and `schedules_on` of `SETTINGS` (twelve rows).
- `src/error.rs`: the five variants of `ConfigError` and the thirteen of `ValueError`, with the messages of section 5.4. No variant of 130 changed.
- `src/tables.rs`, new: what the main file and a space file share. `Source` builds `ConfigError::Value` with the place of a value; `tables` checks `vars`, `pools` and `notify` by K4 to K6; `TableOnly` is the reader of `notify` and of a command (see “Design review findings”).
- `src/file.rs`: the private type of the main file has the five new keys; `parse` is generic over the type that names the keys, so a space file is read by the same `read` and `parse` as the main file (S5).
- `src/value.rs`: `switch`, the rule of K3 for a variable.
- `src/load.rs`: the six methods of `Config`; the five settings in both loads, in the order of M5. `file_value` now builds its error through `Source`.
- `src/spaces.rs`, new: `Spaces`, `Space`, `Pool`, `PoolOwner`, `IgnoredFolder`, `IgnoredReason`, and `Spaces::load` with the five steps of Z1.
- `src/lib.rs`: the module and export lines, and the crate documentation (what 131 built; 132 owns the secrets, 133 the access, 134 the sources).

`Config::load` and `ClientConfig::load` keep their signatures and reach no code that names `jiff`: `zone_exists` is called only from `Spaces::load` and from `own_values`, which only `Spaces::load` calls.

### Unit tests and their cases

31 unit tests in the crate: the 19 of 130, unchanged, and 12 new.

| Case | Test |
| --- | --- |
| 26 | `spaces::tests::the_folder_of_the_space_files_is_found_from_the_text_of_the_path` |
| 73 | `spaces::tests::a_name_that_is_not_utf8_is_read_with_the_replacement_character` (on the names as values), and `spaces::tests::a_folder_with_a_name_that_is_not_utf8_is_ignored_where_it_can_be_created` (on the file system; it returns early on macOS, where the folder cannot be created, and first runs to its end on Linux) |

The other new tests cover no numbered case: `spaces::tests::an_entry_is_a_space_file_by_its_name_alone` (S3, S4), `utc_exists_without_a_lookup_and_a_zone_without_a_name_does_not` (K2), `two_paths_are_one_folder_by_their_components` (N5), `a_space_file_and_a_folder_give_one_space_with_the_values_of_both` (N1, N5, Q4, Q7 to Q9); `tables::tests::the_three_tables_are_read_with_their_values`, `a_fault_is_reported_at_the_key_or_at_the_value`, `an_array_in_the_place_of_a_table_is_refused_by_the_reader`, `a_command_without_a_required_key_is_reported_at_the_line_on_which_it_starts` (K1, K4 to K6); `value::tests::a_switch_is_exactly_true_or_false` (K3).

### Departures from the specification

None. Two choices where the specification leaves room:

- An error of the system on one entry while a folder is listed (the iterator of the listing fails after the listing was opened) is reported as the failure of the listing: `ReadSpaceFiles` or `ReadSpacesRoot`.
- The error enums keep the form of section 5.4. `clippy` does not report `result_large_err`, for macOS and for Linux.

### Design review findings

- **Finding 1, closed.** `notify` and a command of it are read through `tables::TableOnly`, a reader that takes a TOML table and refuses an array as a value of the wrong type, as K6 says: `notify = [[], []]`, `notify = [[{ run = "a", timeout = "1m" }], []]` and `failed = [["a", "1m"]]` are `ConfigError::File`, the last at the place of the inner array. `vars` and `pools` are maps and never read from an array. The unit test `an_array_in_the_place_of_a_table_is_refused_by_the_reader` holds these texts. It costs about 25 lines; the places of the faults of the frozen cases 15, 33 and 41 are unchanged, because the reader hands the table of `toml` on as it is.
- **Findings 2 to 9**: not touched. Finding 6: an integer outside the range of the reader is `ConfigError::File` at the value, as the probe had it. Finding 7 (a NUL in `run`) is loaded, as K6 says.
- The advice of section 4 to tie a row of `SETTINGS` to the code that reads its variable was not followed; the backlog finding of 130 stays open.

### What was run

On macOS, each with a time limit; none hit it, and `pgrep -fl "config_spaces|config_main|skeleton"` showed nothing afterwards. The outputs are `target/dev131-*.log`.

| Command | Result |
| --- | --- |
| `cargo test -p pero-config` | 31 passed |
| `cargo test -p pero-acceptance --test config_spaces` | 72 passed, at the first run |
| `cargo test -p pero-acceptance --test config_main` | 62 passed |
| `cargo test -p pero-acceptance --test skeleton` | 43 passed |
| `scripts/check.sh` | exit 0, “all checks passed” |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | no warning |
| `cargo build --workspace --locked` | built |

### Not verified, and what may differ on Linux

Nothing ran on Linux; for Linux the code was only compiled and linted.

- **The zone database.** `Spaces::load` asks `jiff`, which reads the zoneinfo files of the system. On an image without `tzdata` every zone but `UTC` is refused, and the frozen cases 34, 39, 40, 62, 63 and 70 fail with the message of their support file. Names such as `posixrules`, `Factory`, `localtime`, `posix/…` and `right/…` are found on one system and not on the other; no test uses one.
- **A name that is not UTF-8.** The second test of case 73 creates such a folder only on Linux, so its assertions first run in GitHub Actions.
- **The case rules of the volume.** The code compares names and paths as texts and never asks the file system whether two names are one entry, so the result of a load does not depend on the volume. What does depend on it is finding 3 of the design review, which is for 134 and 300.
- **Kinds and modes of files.** The cases with a named pipe, a socket, `/dev/null` and a regular file in the place of a folder passed on macOS; the kinds of the system errors (`NotADirectory`, `NotFound`) are expected to be the same on Linux and were not seen there. No test of this task depends on a file mode or on the user.

### Leftovers

No `rm` was run and no process was signalled. `target/` of the worktree holds the build output and the seven logs `target/dev131-*.log`; `cargo clean` removes them. Nothing was written outside `target/` and the temporary folders of the tests, which the tests remove.

## Code review, iteration 1

`code-review-1.md`: approved at d94361f. Open: 0 P0, 0 P1, 0 P2, 6 P3 for the backlog. Five are gaps in the tests, found by the mutants; one is the wording of a message of the TOML reader.

### What was run

On macOS 27.3.1, toolchain 1.101.0, on the unchanged tree; every test binary was started directly under `perl -e 'alarm shift; exec @ARGV' 300`, none reached the limit, and `pgrep -fl "config_spaces-|config_main-|pero_config-"` showed nothing after each batch.

| Command | Result |
| --- | --- |
| `cargo test -p pero-config` | 31 passed |
| `cargo test -p pero-acceptance --test config_spaces` | 72 passed |
| `cargo test -p pero-acceptance --test config_main` | 62 passed |
| `cargo test -p pero-acceptance --test skeleton` | 43 passed |
| `scripts/check.sh` | exit 0, “all checks passed”, 1016 tests |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | exit 0, no warning |
| `git diff --exit-code 32140905e0831bb2e209a85885f0457485da693a HEAD -- tests/acceptance/` | exit 0, empty |

- **Mutants:** 165 faults in a scratch copy of the sources; 152 fail a test, none fails to compile, 13 pass. Ten of the 13 are the findings 1 to 5; three change no result that a test on this machine can see.
- **Hostile inputs:** a scratch program that depends on the crate by path: pipes, sockets, links, link loops and a device in every place that the load reads, 7 500 entries, files of the limit size, deep nesting, zone texts that try to leave the database. No panic, no wait, no read beyond the bound.
- **Lightness:** 100 spaces load in 2.8 to 6.0 ms the first time and in 2.2 ms later; about 1 MB of memory; no descriptor and no thread is left.

### For the next roles

- **Nothing ran on Linux.** The first run there is the pull request check. The cases 34, 39, 40, 62, 63 and 70 need the time zone database of the runner, and lines 773 to 786 of `crates/pero-config/src/spaces.rs` (the second test of case 73) run for the first time; by reading they pass.
- **The findings of the design review:** finding 1 is closed and guarded by a unit test only; the findings 2 to 9 are as the review saw them.
- **For 134:** a link in the spaces root that leads to the root itself, to `.` or to `/` becomes a space whose folder is that link (N3).
- **For whoever logs configuration errors:** a message holds the refused value whole, up to the megabyte of a file.

### Leftovers

No `rm` was run and no process was signalled. Nothing in the tree was changed but `code-review-1.md` and this section.

- **Inside the worktree:** `target/cr1/`, 1.4 GB, ignored by git: the outputs of the checks, the scratch workspace `ws/` and the probe program `probe/` with their build output, `mutate.py` with `mutation.log`, and `tmp/` with the case folders of the probe (named pipes, links, link loops, a socket file, 7 500 folders, files of a megabyte). `cargo clean` in the worktree removes all of it.
- **Outside the worktree, removable only with `rm`:**
  - `/private/tmp/claude-502/-Users-otiun-Projects-20k-experiment-pero/cd09c99c-bfc4-40bd-acd7-1a98cde6c20c/tasks/bqhfs3o3t.output`
  - `/private/tmp/claude-502/-Users-otiun-Projects-20k-experiment-pero/cd09c99c-bfc4-40bd-acd7-1a98cde6c20c/tasks/b6z2ggvgj.output`
  - `/Users/otiun/.claude/projects/-Users-otiun-Projects-20k-experiment-pero/cd09c99c-bfc4-40bd-acd7-1a98cde6c20c/tool-results/b902dowfp.txt`

## Publish

- Merged `origin/main` at 353f3be (task 120-wrapper-run) into the branch at 71eb19c: a clean merge, commit 1efb82a. No code and no test was changed.
- `scripts/check.sh` on the merged tree, on macOS: all checks passed, 1085 tests, 0 failed, 0 ignored. Among them `config_spaces` 72, `config_main` 62, `wrapper_run` 22, the unit tests of `pero-config` 31 and of `pero-wrapper` 53.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: no warnings.
- `cargo build --workspace --locked`: built.
- Freeze: no difference from 32140905 in `tests/acceptance/tests/config_spaces/`, and compared with main the branch adds only the 12 files of that folder under `tests/acceptance/`.
- The outputs are in `target/publish-131/`.
