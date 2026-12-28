# 130-config-main: notes

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` at commit 6cbc293, design iteration 2, approved in `design-review-2.md`, before any code of the task exists. No file of `crates/pero-config/` was opened apart from its manifest, to see that the crate is empty. Nothing in the specification was missing for a test, and no case contradicts it. The section “Open points” below lists what a case leaves unsaid and what the test does there; none of it changes an expected value.

### Files to freeze

Added or changed under `tests/acceptance/`:

- `tests/acceptance/Cargo.toml` (changed): the one line of section 3 of the specification, `pero-config = { workspace = true }` under `[dev-dependencies]`, between `jsonschema` and `schemars`. Nothing else in the file changed.
- `tests/acceptance/tests/config_main/main.rs` (added): the module list of the one test target, `config_main`, and the rules of the tests.
- `tests/acceptance/tests/config_main/support.rs` (added): the conventions of `test-cases.md` as helpers (`env`, `HOME`, `FIVE`, `FULL`, `file`, `load`, `chain`, `secs`, `BAD`, `at`, `with`); no tests.
- `tests/acceptance/tests/config_main/surface.rs` (added)
- `tests/acceptance/tests/config_main/defaults.rs` (added)
- `tests/acceptance/tests/config_main/main_file.rs` (added)
- `tests/acceptance/tests/config_main/which_file.rs` (added)
- `tests/acceptance/tests/config_main/file_faults.rs` (added)
- `tests/acceptance/tests/config_main/file_values.rs` (added)
- `tests/acceptance/tests/config_main/variables.rs` (added)
- `tests/acceptance/tests/config_main/order.rs` (added)
- `tests/acceptance/tests/config_main/roots.rs` (added)
- `tests/acceptance/tests/config_main/client.rs` (added)
- `tests/acceptance/tests/config_main/general.rs` (added)
- `tests/acceptance/tests/config_main/iteration2.rs` (added)

`tests/acceptance/src/` is untouched, and so is every test file of another task. Outside `tests/acceptance/`, `Cargo.lock` changed by one line: `"pero-config"` in the dependency list of the package `pero-acceptance`, written by `cargo metadata --offline`; no `cargo update` ran and no package is new.

Run them with `cargo test -p pero-acceptance --test config_main`.

### Tests and the cases they cover

62 tests, one for every case of kind A: the cases 1 to 55 and 68 to 74. The number in a test name is the number of its case.

#### `tests/acceptance/tests/config_main/surface.rs`

- `case_01_the_crate_root_exports_the_interface_and_the_constants_have_their_values`: case 1
- `case_02_the_types_have_the_traits_and_the_loads_the_signatures_of_the_specification`: case 2
- `case_03_every_error_prints_the_text_of_the_specification`: case 3
- `case_04_the_table_starts_with_the_ten_settings_and_every_row_names_its_variable`: case 4

#### `tests/acceptance/tests/config_main/defaults.rs`

- `case_05_with_only_a_home_folder_every_setting_has_its_default`: case 5
- `case_06_the_home_folder_is_taken_without_the_slashes_at_its_end`: case 6
- `case_07_without_a_usable_home_folder_the_roots_have_no_default`: case 7
- `case_08_the_first_root_without_a_default_is_reported_and_a_home_not_needed_is_ignored`: case 8
- `case_09_the_default_socket_is_in_the_data_root_without_the_slashes_at_its_end`: case 9
- `case_10_the_five_variables_of_a_sandbox_are_enough_for_the_daemon_and_for_a_client`: case 10

#### `tests/acceptance/tests/config_main/main_file.rs`

- `case_11_a_main_file_with_every_setting_gives_every_value`: case 11
- `case_12_a_main_file_that_sets_nothing_is_valid`: case 12
- `case_13_a_setting_that_the_main_file_leaves_out_has_its_default`: case 13
- `case_14_a_variable_overrides_the_main_file_for_its_setting_only`: case 14
- `case_15_a_variable_with_an_empty_value_overrides_nothing`: case 15

#### `tests/acceptance/tests/config_main/which_file.rs`

- `case_16_the_option_names_the_main_file_and_the_variable_only_without_it`: case 16
- `case_17_no_file_at_a_usual_place_in_the_home_folder_is_read`: case 17
- `case_18_a_relative_path_is_opened_as_it_is_given_and_returned_unchanged`: case 18
- `case_19_a_main_file_that_is_missing_or_a_folder_or_not_utf8_is_an_error`: case 19
- `case_20_a_path_of_the_main_file_that_is_not_utf8_is_an_error_that_names_its_origin`: case 20

#### `tests/acceptance/tests/config_main/file_faults.rs`

- `case_21_an_unknown_key_is_reported_with_its_place_and_its_name`: case 21
- `case_22_the_keys_of_later_waves_and_keys_in_another_spelling_are_unknown`: case 22
- `case_23_a_value_of_the_wrong_toml_type_is_reported_at_the_value`: case 23
- `case_24_a_text_that_is_not_a_toml_document_is_reported_with_its_line`: case 24
- `case_25_the_message_of_a_fault_holds_no_control_character`: case 25
- `case_26_an_integer_that_does_not_fit_64_bits_is_refused`: case 26

#### `tests/acceptance/tests/config_main/file_values.rs`

- `case_27_a_path_in_the_main_file_is_checked_and_reported_with_its_place`: case 27
- `case_28_a_path_and_a_text_are_taken_exactly_as_they_are_written`: case 28
- `case_29_the_path_of_steps_is_any_text_without_a_control_character`: case 29
- `case_30_a_count_in_the_main_file_is_an_integer_from_1_that_fits_32_bits`: case 30
- `case_31_a_time_in_the_main_file_is_a_duration_that_is_not_zero`: case 31
- `case_32_a_level_in_the_main_file_is_one_of_the_five_texts`: case 32

#### `tests/acceptance/tests/config_main/variables.rs`

- `case_33_a_variable_with_the_prefix_that_names_no_setting_is_an_error`: case 33
- `case_34_a_variable_that_is_not_set_or_has_another_prefix_is_never_an_error`: case 34
- `case_35_a_path_and_a_text_in_a_variable_are_checked_by_the_rule_of_the_main_file`: case 35
- `case_36_a_count_in_a_variable_is_digits_only_from_1_that_fit_32_bits`: case 36
- `case_37_a_time_and_a_level_in_a_variable_are_checked_by_the_rule_of_the_main_file`: case 37
- `case_38_an_environment_keeps_what_the_configuration_reads_and_the_last_pair_of_a_name`: case 38

#### `tests/acceptance/tests/config_main/order.rs`

- `case_39_a_load_reports_the_first_failure_in_the_order_of_the_steps`: case 39

#### `tests/acceptance/tests/config_main/roots.rs`

- `case_40_a_data_root_that_overlaps_another_root_is_refused`: case 40
- `case_41_roots_and_sockets_that_do_not_overlap_are_accepted`: case 41
- `case_42_a_parent_component_is_refused_and_no_link_is_followed`: case 42
- `case_43_a_client_does_not_compare_the_roots`: case 43

#### `tests/acceptance/tests/config_main/client.rs`

- `case_44_a_client_reads_the_socket_and_the_log_level_from_the_same_sources`: case 44
- `case_45_the_socket_of_a_client_needs_the_home_folder_only_as_the_last_default`: case 45
- `case_46_a_client_reports_every_fault_that_the_daemon_reports_before_the_defaults`: case 46
- `case_47_where_the_daemon_succeeds_a_client_succeeds_with_the_same_values`: case 47

#### `tests/acceptance/tests/config_main/general.rs`

- `case_48_nothing_is_kept_between_two_loads`: case 48
- `case_49_a_load_creates_nothing_and_does_not_look_at_the_roots`: case 49
- `case_50_the_size_in_bytes_is_the_number_of_mebibytes_times_1048576`: case 50
- `case_51_a_log_level_has_one_text_and_the_levels_are_ordered`: case 51
- `case_52_the_chain_of_every_error_of_a_load_is_one_line`: case 52
- `case_53_no_text_of_a_main_file_makes_a_load_panic`: case 53
- `case_54_a_line_with_the_path_of_steps_is_a_valid_file_alone_and_in_front_of_another`: case 54
- `case_55_the_source_of_the_crate_reads_nothing_of_the_process_and_has_no_code_by_system`: case 55

#### `tests/acceptance/tests/config_main/iteration2.rs`

- `case_68_a_socket_that_overlaps_a_root_other_than_by_lying_in_the_data_root_is_refused`: case 68
- `case_69_the_roots_are_compared_before_the_socket_and_a_client_compares_neither`: case 69
- `case_70_a_parent_component_is_refused_in_a_root_in_the_socket_and_in_the_home_folder`: case 70
- `case_71_a_main_file_that_is_no_regular_file_is_refused_and_a_link_is_followed`: case 71
- `case_72_a_named_pipe_is_refused_without_being_opened`: case 72
- `case_73_a_main_file_may_have_1048576_bytes_and_not_one_more`: case 73
- `case_74_a_control_character_in_a_path_or_a_name_is_replaced_in_the_message_only`: case 74

### Open points

No expected value is open. What a case does not say, and what its test does:

- **Case 39, loads (f) and (g).** The case does not say whether `HOME` is set. By G1 the result is the same, so the test makes both loads with and without it.
- **Cases 20, 70 and 74.** For a load whose error comes from step 1 or step 5 of G1, the case does not name the rest of the environment. The tests use `FIVE` (case 20, the load by `PERO_CONFIG`) and `HOME` (the others).
- **Case 7.** “Also holds in a test process that has a `HOME` of its own” cannot be asserted without reading the environment of the process, which no test does. It is checked whenever the tests run with a `HOME`, as they do here and in GitHub Actions: a stand-in that read the `HOME` of the process failed cases 7, 8, 39, 45 and 52.
- **Devices.** The message of the main session names `/dev/zero`; the conventions of `test-cases.md` forbid it, and the tests keep to the conventions: the only device is `/dev/null` (case 71). A load without the question about the kind reads nothing from it and returns at once, and the test fails.
- **Assertions beyond the “Expected” column**, each fixed by a statement: the origin (line 1 and the column of the value, or the variable) of every refused value in cases 29, 31, 32, 35, 36 and 37 (V1); the texts in `Overlap` and `SocketOverlap` for every load of cases 40 and 68 (O1, O4, R5); `file` in the `NotAFile` and `Read` errors of case 71 (P5, P6); `file()` of the third load of case 48 and of the loads of case 47 (R6); the roots and the socket as they were given in the loads of case 41 (R5).
- **Design review 2, finding 2.** No test asks for a second look at the opened file. **Finding 4.** Cases 28 and 41 test the socket paths that end in `/` as they are written. **Finding 5.** Case 72: the thread is started with `std::thread::spawn` and never joined, a poll that finds the channel closed fails the test at once, and `mkfifo` is run to its end with `Command::status`.

### How the tests were checked

The crate does not exist, so `scripts/check.sh` is red on this branch until development: the test target `config_main` does not compile. Checked: `cargo fmt --all -- --check` passes, and `cargo check -p pero-acceptance --test config_main --locked` fails only with unresolved imports from `pero_config` and their follow-on errors. `scripts/check.sh` itself was not run.

A stand-in for `pero-config` was written from the specification in a scratch workspace, `target/accept-probe-130/root/`, whose test crate builds the frozen files in place, by a `[[test]]` path, and mirrors the layout so that case 55 scans the source of the stand-in. On 2026-12-28, on macOS 27.3 with the toolchain 1.101.0:

- The 62 tests compile without a warning and pass `cargo clippy --all-targets -- -D warnings` with the `clippy.toml` of the workspace (`CLIPPY_CONF_DIR`); a `std::thread::sleep` in a scratch test was rejected there, so the configuration was in force.
- All 62 pass on the stand-in: 15 runs in parallel and one with `--test-threads=1`, each in about 0.1 seconds. All 62 also pass on the prototype of the designer, `target/design-probe-130/`, used as a second stand-in.
- 36 deliberate faults of the stand-in, one at a time, each made at least one test fail: no question about the kind of the file (cases 19, 71, 74); no bound (73); the size after the content (73); `..` accepted (7, 42, 70); no check of the socket (68); the socket before the roots (39, 40, 69); a socket that holds a root accepted (68); the values of the file in the order of the file (39); a client that checks only what it uses (46); a value in the file skipped when a variable overrides it (39, 46); control characters not replaced (3, 74); the raw message of the reader (25, 52); `HOME` not trimmed (6); the data root not trimmed for the socket (9, 45); the first pair of a name wins (38); an empty value counts as set (15, 16, 34, 38); a dropped pair in the `Debug` text (38); the last unknown variable reported (33); unknown variables ignored (33, 39, 46, 52, 74); a count read leniently (36, 52); a zero duration accepted (31, 37, 46, 52); a level in any case (32, 51); bytes as a million per unit (11, 50); the overlap by text prefix (40, 41, 68); a file at a usual place read (17); a cache between loads (48, 73); the data root created (49); `NoHome` in another order (7, 8, 70); a client that always needs `HOME` (9, 10, 43, 44, 45, 47, 69); `PERO_CONFIG` before the option (16); `..` refused in `path` (28, 70); the `HOME` of the process read (7, 8, 39, 45, 52); two rows of `SETTINGS` swapped (4); another default of `max_steps` (1, 5, 10, 12, 16, 17, 54); a relative path of the main file made absolute (18); columns counted from 0 (21, 22, 23, 27, 29, 30, 31, 32, 53, 70, 74).
- Case 55, with a scratch file in the source of the stand-in: `env::var_os` in a nested folder, `target_os`, and a forbidden text after code on the same line each failed the test; a file of comment lines that name the texts passed.
- Case 72 with a wrong load. A load that panics on the pipe: the test fails at once with “the thread of Config::load ended without a result”. A load that opens the pipe: the test fails when the watchdog of `wait_for` ends it, after 60 seconds, the other 61 tests pass, the run ends by itself with “finished in 60.05s”, and no process and no temporary folder is left. Nothing opened the pipe for writing, and nothing was signalled.

Not checked: nothing ran on Linux. Case 72, and the cases with a device, a socket and file names with control characters, first run there in GitHub Actions.

### Scratch files and leftovers

- `target/accept-probe-130/` in the task worktree: the scratch workspace with the stand-in, 84 KB of sources after `cargo clean` there; the second target folder, of the check in the real workspace, was removed with `cargo clean --target-dir`. It is under `target/`, ignored by git, and goes with the next `cargo clean` in the worktree. The three scratch folders of the design and of the reviews were read and not changed.
- Only `rm` can remove these two, so they stay, in the scratch folder of the session: `/private/tmp/claude-502/s/192299795534/scratchpad/probe-acceptance.Cargo.toml.keep`, a copy of a manifest of the scratch workspace, and `/private/tmp/claude-502/s/192299795534/scratchpad/names-130.md`, the list of test names above. The system clears that folder by itself.
- The tests wrote only into temporary folders of `tempfile` and removed them, the named pipe, the socket and the files with control characters in their names included. No process is left.

## Design, iteration 2

Revised after `design-review-1.md`: `spec.md`, `test-cases.md`, and the section `## 130-config-main` of `docs/open-questions.md`. All ten findings are closed; none is left for the backlog. The points of the review that it found sound (2, 3, 4, 5, 8 and 9 of its answers) were not reopened.

### Changed statements and cases

No decision, statement, assumption or case of iteration 1 was removed or changed its number.

| What | Change | Finding |
| --- | --- | --- |
| O4 | New: the socket against the three roots | 1 |
| O2 | Changed: the socket may lie anywhere that O4 does not refuse | 1 |
| O3 | Changed: the client makes neither check | 1 |
| G1 | Changed: step 7 is the roots and then the socket; step 2 says that of several faults of the reader it is not fixed which one is reported | 1, 4 |
| V2 | Changed: a `..` component is refused | 3 |
| R2 | Changed: a `HOME` with `..` gives no home folder; every root and socket of a load is a path of V2 | 3 |
| O1 | Changed: the sentence about `..` is replaced; the comparison is exact up to links | 3 |
| F3 | Changed: the message of an unknown key starts with `unknown field`, in place of “contains” | 5 |
| G5 | Changed: the one line holds for every input, without the condition of iteration 1 | 6 |
| P5 | Changed: a folder is no longer `Read`; the order of the failures of reading | 7 |
| P6, P7 | New: the main file is a regular file, and at most `MAX_FILE_BYTES` bytes | 7 |
| G2, G4 | Changed: the one question about the kind of the file; no path makes a load wait or read without a bound | 7 |
| I2 | Changed: one clause, “as long as it keeps to the bound of P7” | 7 |
| R1 | Changed: one more sentence, the known limit that a variable cannot take a value away | 8 |
| Section 5.4 | New constant `MAX_FILE_BYTES` | 7 |
| Section 5.5 | New variants `ConfigError::NotAFile`, `FileTooLarge`, `SocketOverlap` and `ValueError::ParentComponent`; the rule for control characters in `{file}`, `{path}` and `{variable}` | 1, 3, 6, 7 |
| Decisions | New D23 to D26; D8, D9, D10, D13, D15, D19 and D20 got a sentence | 1, 2, 3, 6, 7, 8, and the decisions of the review |
| Assumptions | New A14 to A18; A7, A8 and A9 reworded | 1, 2, 3, 7, 8 |
| Section 3, section 10 | The start order is decided, not asked; the notes for other tasks are rewritten | 9, and the decisions of the review |
| Case 1 | Changed: the eighth constant | 7 |
| Case 3 | Changed: the texts of the four new variants, and three values with a control character | 1, 3, 6, 7 |
| Cases 6, 7 | Changed: `HOME=/h/./x y` in place of `/h/../x y`; `HOME=/h/../x` gives `NoHome` | 3 |
| Case 19 | Changed: the folder is `NotAFile` | 7 |
| Cases 21, 22, 25 | Changed: “starts with” in place of “contains” | 5 |
| Case 28 | Changed: values without `..` in a root, and a socket that is not `/` | 1, 3 |
| Case 41 | Changed: the socket `/s`, which is the spaces root, is gone; six sockets that are accepted | 1 |
| Case 42 | Changed: the two loads with `..` are `Value` errors; a fourth load with a socket behind a link | 1, 3 |
| Case 64 | Changed: the one question about the kind of the main file is allowed | 7 |
| Cases 68, 69 | New: the socket that is refused; the order with O1 and the client | 1 |
| Case 70 | New: `..` in a path and in `HOME` | 3 |
| Cases 71, 72, 73, 75 | New: not a regular file; a named pipe; the size bound; the review of the reading code | 7 |
| Case 74 | New: control characters in the path of the main file and in the name of a variable | 6 |
| Conventions | New: one fault of the reader in a file; paths that never end; `with` | 4, 7, 1 |

### Findings

1. **P2, the socket in the roots. Closed, with one thing more than the review asked.** New statement O4, decision D23, assumption A14 (in `docs/open-questions.md` too), variant `ConfigError::SocketOverlap`, G1 step 7, and O2 and O3 reworded. `Config::load` refuses a socket that is one of the three roots, lies inside the spaces root or the apps root, or holds a root; a socket inside the data root is accepted, and a default socket is never refused. Case 41 lost its socket `/s`; cases 68 and 69 are new, and case 42 got a load. The addition to the reviewer’s way out is “holds a root”, for example the socket `/srv/pero` with the data root `/srv/pero/data`. The reason: it is the same mistake as a socket that is a root, seen from the other side; it can never work, because one path would be a socket file and a folder; and the comparison of O1 finds it for nothing. No setting that can work is refused by it.
2. **P3, the departure from “Errors”. Closed.** Assumption A17, in section 11 of the specification and in `docs/open-questions.md`, worded as 013 worded its exception for `ApiError`; one sentence in D15.
3. **P3, `..` and links. Closed; the refusal was taken.** A root and the socket with a `..` component are refused (`ValueError::ParentComponent`, V2), and a `HOME` with one gives no home folder (R2): decision D24, assumption A15, A7 and A8 reworded. The texts cannot be normalized, because with a link `x/..` does not lead where it seems to; without `..` the comparison of O1 and O4 is exact for every overlap that no link hides. Links are passed on: the note for 300 asks for the comparison of the canonical paths when the daemon starts, and the note for 131 says that the rules of “The roots” hold for a space with an explicit path and for an apps root of a space. Cases 6, 7, 28 and 42 changed, and case 70 is new. The `PATH` of steps may hold `..`: it is not compared with anything.
4. **P3, which of several faults. Closed.** One sentence in step 2 of G1, and a convention of the test cases.
5. **P3, “contains” or “starts with”. Closed.** “Starts with” in F3 and in cases 21, 22 and 25; section 7 already said so. The prototype confirmed it for all nine keys of these cases, the table `[tokens]` and the key in quotes included.
6. **P3, the one-line rule. Closed by the replacement, not by `{:?}`.** In a message, `{file}`, the `{path}` of `FilePathNotUtf8` and the `{variable}` of `UnknownVariable` are written with every control character replaced by U+FFFD; the fields keep the texts as they were given (section 5.5). G5 lost its condition. `{:?}` would have put every path of every message into quotes and changed the frozen texts of the 020 kind (`cannot read the configuration file <path>`); U+FFFD is the character that these fields already use for a sequence that is not UTF-8. Cases 3 and 74.
7. **P3, the main file has no bound. Closed, for both halves of the finding.** P6: the main file is a regular file, and a load asks for its kind before it opens it, because the open itself waits on a named pipe; a folder, a device, a pipe and a socket are `ConfigError::NotAFile`. P7: a load reads at most `MAX_FILE_BYTES + 1` bytes, and a larger file is `ConfigError::FileTooLarge`. Decision D25, assumption A16, P5, G2, G4 and I2 changed. The price is recorded in A16: `--config /dev/null` and a process substitution of the shell are refused. Cases 1, 3, 19 and 64 changed; cases 71, 72, 73 and 75 are new. The tests are safe against a load that does not keep the rule: none names `/dev/zero`, the device is `/dev/null`, and the pipe of case 72 is waited for with the watchdog of `wait_for`.
8. **P3, the retention settings. Closed by two sentences, with no change of behaviour.** A variable cannot remove a rule that the main file sets: stated as a known limit in R1, D13 and A9. A value that means “none” was not introduced: it would be a new text to freeze for a case that taking the key out of the file covers. The log file of the daemon on macOS: assumption A18 says that no setting of this task bounds it, and the note for 230 and 231 and the note for 232 give the bound to 230 and the name to 232.
9. **P3, the notes. Closed, all five sentences.** The names that the frozen tests use as unknown are now in a note for every later task of this crate, with the keys and variable names with control characters added. The note for 300 defines `--config` as a global option, accepted before and after the command, and the note for 232 writes it before the command. The note for 300 says what a client does with `ClientConfig::log_level()` and how 020 M5 reads at `debug`. It says that `pero wrapper` loads nothing. And it says that the test with a `HOME` in a temporary folder takes the folder from `/tmp` when the socket path would pass 100 bytes, and that the mode of the folder of the data root is fixed by 110 and 300.
10. **P3, the strict choices for the person. Closed.** A fourth note for the person in `docs/open-questions.md` (A5, A6), and a fifth for the roots without `HOME` (A2), which the review lists under “For the person”.

### Decisions of the review that were taken over

- The default of the socket stays `<data root>/pero.sock`. Section 3 and the notes for 150 and 300: the daemon creates the folder of the data root, with nothing in it, and then binds; the unit cases 71 and 82 of 020 move with 300.
- The access keys go to 133-config-access. Decision D26: this task keeps no place free; until 133 such a key is unknown and refused, because a name that is accepted and ignored would let a person write an access rule that nothing enforces. The note for 133 says what it changes, and the note for 140 that it takes the mapping as a value.
- `pero prune` as a step goes to 230 with 231. Nothing changed in 130. The note for 230 and 231 names the values and their form: `Config::data_root()` as written, `keep_logs()` and `keep_runs()` as `Option<Duration>` with `to_string()` and `from_str` as the text form, `max_size_bytes()` or `max_size_mb()` in decimal digits, and no variable for a rule that is `None`.

### What was checked, and how

The prototype of iteration 1, `target/design-probe-130/`, was brought up to this specification: the three new `ConfigError` variants, `ParentComponent`, the question about the kind of the file, the bounded read, the check of O4, and the replacement of control characters in messages. Its tests of iteration 1 were changed where a case changed (6, 7, 19, 28, 41, 42), and a file `tests/iter2.rs` with 12 tests holds the new cases. On 2026-12-28, on macOS 27.3 with the toolchain 1.101.0, all 34 tests passed: 14, 6, 12 and 2. Every expected value of the changed and the new cases of kind A comes from these runs.

- The run that reads `/dev/zero` and the run with the named pipe had a time limit of 30 seconds for the whole test binary. The read of `/dev/zero` goes through the bound and stops after 1 048 577 bytes; the test of the pipe waits at most 3 seconds for the thread that loads. Both ended at once.
- 016 is on main now. Its specification was read there: `StepLoad::limit` is a `u32`, so decision D12 stands, and the open point of iteration 1 is closed.
- Seen in these runs: the question about the kind does not wait on a named pipe; a text of exactly 1 048 576 bytes with one comment line of a megabyte is read; a path with a NUL gives `Read` with a cause of one line; of two faults of the reader, `zzz = 1` before `socket = 5` and `zzz = 1` before `aaa = 1`, the reader reports the second line, which is why G1 fixes nothing there.

### What was not checked

- Nothing ran on Linux. `mkfifo` and `/dev/null` exist there, and the crate still has no code that differs by system; case 72 first runs on Linux in GitHub Actions.
- Case 72 was run with `recv_timeout` in place of `wait_for`: the prototype does not depend on the acceptance crate.
- `scripts/check.sh` was not run: this step changes no code.
- Cases of kind U, C and R were not run.

### Scratch files and leftovers

- `target/design-probe-130/` in the task worktree: the prototype, 132 KB of sources after `cargo clean` there. `target/review-probe-130/` is the scratch crate of design review 1 and was not touched. Both are under `target/`, ignored by git, and go with the next `cargo clean` in the worktree.
- Only `rm` can remove these two, so they stay: `/var/folders/mz/nygtq4y91z9c06h2r53k5rkr0000gp/T/probe130/` with its two small files, left by iteration 1 and listed below; and six small Python scripts of this iteration, with which the three documents were edited, in the scratch folder of the session, `/private/tmp/claude-502/s/192299795534/scratchpad/` (`spec_edit_1.py`, `spec_edit_2.py`, `spec_edit_3.py`, `oq_edit.py`, `tc_edit.py`, `notes_edit.py`). They hold text of the specification only. The system clears both folders by itself.
- The tests of the prototype wrote into temporary folders of `tempfile` and removed them; nothing else was left outside the worktree.

## Design review 2: scratch files and leftovers

Written by the design reviewer; the review itself is `design-review-2.md`.

- `target/review2-probe-130/` in the task worktree: the scratch crate of design review 2, 40 KB of sources after `cargo clean` there. It is under `target/`, ignored by git, and goes with the next `cargo clean` in the worktree. The build output of `target/design-probe-130/`, which the review built again to run its 34 tests, was removed with `cargo clean` in that folder; its sources were not touched.
- Only `rm` can remove these three, so they stay: `/private/tmp/claude-502/s/192299795534/scratchpad/spec1.md` and `/private/tmp/claude-502/s/192299795534/scratchpad/tc1.md`, the specification and the test cases of iteration 1 as `git show` wrote them, and `/private/tmp/claude-502/s/192299795534/scratchpad/t0.txt`, one number. The system clears that folder by itself.
- The tests of the scratch crate wrote into temporary folders of `tempfile` and removed them, the named pipe of the run of case 72 included; nothing else was left outside the worktree.

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, and the section `## 130-config-main` of `docs/open-questions.md`, with the assumptions A1 to A13, two questions that are passed on (the access keys, and how `pero prune` finds its settings as a step) and three notes for the person (no usual place for the main file, no retention by default, the default place of the socket).

No split. Nothing is needed from a contracts task.

### What was checked, and where

Everything below ran on 2026-12-28 on macOS 27.3 on Apple silicon, with the pinned toolchain 1.101.0, in a throwaway crate: a prototype of the interface of section 5 of the specification, and the test cases of kind A written out as tests. The prototype depends on `pero-contracts`, `serde`, `thiserror` and `toml` with the features of the workspace list, and on `tempfile` for its tests.

- 22 tests, all passed on the last run: 14 that hold the cases 5 to 54, 2 for the bounds and the exact texts of every error (cases 2 and 3), and 6 added while the test cases were written (the one-line chains of case 52, the name that is not UTF-8 of case 33, the lines of case 54, the link of case 42, both loads with the same arguments for case 46, and a print of what the TOML reader says about a byte order mark, a key in quotes and a setting written as a table).
- The scan of case 55 was run with `grep` over the source of the prototype and found nothing.
- Every expected value of kind A in `test-cases.md` comes from these runs. The cases of kind U, C and R were not run: they are about private functions, the manifest and the diff of the developer.

What the prototype taught, which is now in the specification:

- `toml::de::Error` prints a drawing of several lines; its `message()` is one line, and `span()` gives the place. So `ConfigError::File` keeps a line, a column and the message, and has no `#[source]` (decision D15).
- `toml::Spanned<T>` works together with `#[serde(deny_unknown_fields)]`, so a value that this crate refuses can be reported with its place, by the same `ValueError` as a value of a variable.
- An unknown key, a value of the wrong type and a key that comes twice all carry a place. A setting that is written as a table is reported at line 1, column 1, so statement F3 fixes no place for it.
- A byte order mark is accepted by the reader, and the column of a later fault then counts it; statement F1 fixes nothing for such a file.
- An integer beyond 64 bits is refused by the reader, as a wrong type. Statement F4 leaves the variant open.
- The first default of the socket, `pero.sock` in `<home>/.pero`, would have asked the daemon to create a folder outside the data root. The default is now in the data root; what that asks of the start of the daemon is in section 3 of the specification and is reported to the main session as a finding against statement D2 of 020.

### What was not checked

- Nothing ran on Linux. The design has no code that differs by system, and the acceptance tests compare no text that the system writes.
- `scripts/check.sh` was not run: this step changes no code.
- The specification of 016, which is not on main yet, was read in its worktree. `StepLoad::limit` is a `u32` there; if that changes in its code review, decision D12 is to be looked at again.

### Scratch files

- `target/design-probe-130/` in the task worktree: the throwaway crate, 108 KB of sources after `cargo clean` there. It is under `target/`, ignored by git, and goes with the next `cargo clean` in the worktree. It is not the implementation: the developer writes the crate from `spec.md`.

### Leftover that only `rm` can remove

- `/var/folders/mz/nygtq4y91z9c06h2r53k5rkr0000gp/T/probe130/`, in the system temp directory, with the two files `pero.toml` (55 bytes) and `bad.toml` (3 bytes). The first run of the prototype wrote them there by a fixed name and not through `tempfile`. They hold test settings only. The system clears that directory by itself in time; until then the folder stays.

## Development, iteration 1

### What was built

The crate `pero-config`, as the specification describes it, in seven private modules whose public items are exported from the crate root:

| File | Holds |
| --- | --- |
| `src/lib.rs` | The crate documentation, the module list and the exports of sections 5.4 and 5.5 |
| `src/settings.rs` | The eight constants, `SettingInfo` and `SETTINGS` |
| `src/environment.rs` | `Environment` (E1) |
| `src/level.rs` | `LogLevel` and `LogLevelError` (L1, L2) |
| `src/error.rs` | `ConfigError`, `PathOrigin`, `ValueOrigin`, `ValueError`, and the replacement of control characters in the three texts of section 5.5 |
| `src/value.rs` | The checks of the five kinds of value (V2 to V6) |
| `src/file.rs` | The private file type with `deny_unknown_fields`, the bounded read of the main file (P5 to P7), the TOML read (F2, F3) and the function that turns a byte offset into a line and a column |
| `src/load.rs` | `Config`, `ClientConfig`, the steps of G1, the defaults (R2, R3, C2) and the two overlap checks (O1, O4) |

Points the reviews left, and where they are met:

- The environment is a value: the crate names `std::env` only in one documentation comment, and no unit test reads or changes the environment of its process.
- The main file: `file::read` asks `std::fs::metadata` once, returns `NotAFile` before any open, and reads through `Read::take(MAX_FILE_BYTES + 1)` whatever the path names. Nothing reads a file without the bound.
- One line: `ConfigError` and `ValueOrigin` write `{file}`, `{path}` and `{variable}` through one function that replaces control characters by U+FFFD; the fields keep the original text. `ConfigError::File` is built from `message()` and `span()` of the reader's error, never from its `Display`.
- The overlap rule uses `std::path::Path::starts_with`, which compares components, so a `/` at the end, a repeated `/` and a `.` do not count, and `/srv/pero/data2` is not inside `/srv/pero/data`. A socket that ends in `/` is taken as it is written.
- No code that differs by system, nothing for the platform module, no process started and no signal sent.

### Kind U cases and their tests

| Case | Test |
| --- | --- |
| 56 | `file::tests::place_counts_lines_from_line_feeds_and_columns_in_characters` |
| 57 | `value::tests::every_control_character_is_refused_in_a_path_and_in_a_text` (the control characters, for a path and for a text) and `value::tests::the_limits_of_a_count_are_exact` (`u32::MAX` and `u32::MAX + 1` as texts and as integers, `i64::MIN`, `i64::MAX`) |
| 58 | `load::tests::the_socket_name_is_joined_to_a_data_root_without_its_last_slashes` and `load::tests::the_home_folder_loses_its_last_slashes` |

The other unit tests (19 in all) cover private pieces beyond the three cases: the environment, the level, the message of an error with a control character, the bounded read, the place of an unknown key, the precedence, and the two overlap checks.

### Departures from the specification

None. No acceptance test defect was found: all 62 frozen tests pass unchanged.

One thing for the reviewer to know: an integer of the main file is read as a TOML integer of 64 bits, so `max_steps = 99999999999999999999` is reported by the reader as `ConfigError::File`; F4 leaves open which of the two errors reports it.

### Checks

Run on macOS; the outputs are under `target/dev-130/`.

| Check | Result |
| --- | --- |
| `scripts/check.sh` | Exit 0. `config_main` 62 passed; `pero-config` unit tests 19 passed; the skeleton target 43 passed; every other target passed, none failed |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Exit 0 |
| `cargo build --workspace --locked` | Exit 0 |
| `cargo test -p pero-acceptance --locked --test config_main`, three runs, the third with `-- --test-threads=1` | 62 passed each time. The test binary takes 0.06 to 0.07 s in parallel and 0.15 s on one thread, so case 72 adds no wait |
| `git diff --exit-code 95ad9f95a4260fb577b2d3b33a4f12580b8cf188 HEAD -- tests/acceptance/` | Prints nothing |
| `cargo tree -p pero-config -e normal --depth 1` | `pero-contracts`, `serde`, `thiserror`, `toml` |
| `Cargo.lock` | Against main: the line `"pero-config"` in the list of `pero-acceptance` (step 2a) and the five lines of the dependency list of `pero-config` (`pero-contracts`, `serde`, `tempfile`, `thiserror`, `toml`). No package is new |

### Scratch files and leftovers

Only the check outputs under `target/dev-130/`, which `cargo clean` removes. No process was left running, and nothing was written outside the worktree's `target/`.

## Development, iteration 1: update with main 6bc7175

Main moved to 6bc7175 when task 110 was merged, so the branch was updated before code review, with `git merge origin/main` (merge commit fd301da; no rebase, no amend).

### The conflict

One file conflicted, `tests/acceptance/Cargo.toml`: under `[dev-dependencies]` this branch had added `pero-config = { workspace = true }` and main had added `pero-state = { workspace = true }` at the same place. This is the conflict that section 10 of the specification expected. It was resolved by keeping both lines, in alphabetical order, between `jsonschema` and `schemars`; nothing else in the file changed. `Cargo.lock` and `docs/open-questions.md` merged by themselves, and no other file conflicted.

- `git diff 95ad9f95a4260fb577b2d3b33a4f12580b8cf188 HEAD -- tests/acceptance/Cargo.toml` shows exactly one added line, `pero-state = { workspace = true }`, which is the change of main.
- `git diff --exit-code 95ad9f95a4260fb577b2d3b33a4f12580b8cf188 HEAD -- tests/acceptance/tests/config_main/` prints nothing.
- `cargo metadata --locked --format-version 1` accepted the merged `Cargo.lock` as it is. Against the lock file of main it differs only by the line `"pero-config"` in the list of `pero-acceptance` and by the dependency list of `pero-config` (`pero-contracts`, `serde`, `tempfile`, `thiserror`, `toml`). No package is new.

### Checks after the merge

Run on macOS; the outputs are under `target/dev-130/`, with the prefix `merge-`.

| Check | Result |
| --- | --- |
| `scripts/check.sh` | Exit 0; 39 test results, all ok. `config_main` 62 passed, `state_runs` 76 passed, the skeleton 43 passed, the unit tests of `pero-config` 19 passed |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Exit 0 |
| `cargo build --workspace --locked` | Exit 0 |
| `cargo test -p pero-acceptance --locked --test config_main` | 62 passed |
| `cargo test -p pero-acceptance --locked --test state_runs` | 76 passed |

No leftover: only the outputs under `target/dev-130/`, and no process left running.

## Code review 1

Written by the code reviewer; the review itself is `code-review-1.md`, at 07b200f. Verdict: approved, with seven P3 findings for the backlog and none above.

### What ran

On macOS 27.3 with the toolchain 1.101.0; the outputs are under `target/review-130-c1/`.

- `scripts/check.sh`: exit 0, 39 test results, 932 tests passed. The linter for the target `x86_64-unknown-linux-gnu`, `cargo build --workspace --locked`, `cargo test -p pero-config --locked` (19 passed) and `config_main` twice (62 passed, the second time on one thread): all exit 0.
- 161 mutants in a scratch copy of the sources, `target/review-130-c1/mut/`, against the 19 unit tests and the 62 frozen tests: 156 fail a test, none fails to compile, 5 pass unnoticed (findings 1 to 4 of the review). The mutant that opens a named pipe ran against case 72 only and was ended by the watchdog after 60 seconds. The list is `target/review-130-c1/mutants/results.tsv`.
- A probe program in the scratch workspace: the messages for 45 main files, nine kinds of deep nesting, and the time and the memory of one load.

Nothing ran on Linux.

### Scratch files and leftovers

- `target/review-130-c1/` in the task worktree, 6 MB: the outputs of the checks, the scratch workspace `mut/` with the copy of the sources and the probe, the runner `mutants.py` with its logs, and three files of a megabyte each in `bench/`. It is under `target/`, ignored by git, and goes with the next `cargo clean` in the worktree.
- The build output of the scratch workspace and of one more scratch target folder was removed with `cargo clean --manifest-path target/review-130-c1/mut/Cargo.toml` and `cargo clean --target-dir target/review-130-c1/td`.
- Nothing was written outside the worktree except temporary folders of `tempfile`, which removed themselves. No process is left, and nothing needs `rm`.

## Integration tests, iteration 1

Verdict approved, in `integration-1.md`. Main had not moved (origin/main still 6bc7175). `scripts/check.sh` is green (932 tests). The Linux-target clippy, the build, five runs of `config_main` (62 passed each time, the test binary at most 0.15 s), `pero-config`, `state_runs`, `skeleton`, the freeze and lock file checks, and the run with a hostile environment (test binary run directly) all passed. Nothing was flaky.

### Scratch files and leftovers

- `target/integration-130-1/` in the task worktree holds the output of every command. It is ignored by git and goes with the next `cargo clean`.
- `$TMPDIR/.tmppL9uig` (a daemon-style folder with `pero.sock`, dated 16:50) was already there before this session and is not from this task's tests. It was left untouched. Nothing needs `rm` from this session, and no process is left.

## Publish, attempt 1

Written by the developer session that publishes the task. No code and no test was changed.

- `git fetch origin`, `git merge origin/main`: already up to date, origin/main is still 6bc7175 (the branch holds it since fd301da).
- `scripts/check.sh` at 2b70a27, on macOS: exit 0, 39 test results, 932 tests passed, none failed or ignored; `config_main` 62 passed.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0.
- `cargo build --workspace --locked`: exit 0.
- Freeze: `git diff --exit-code 95ad9f9 HEAD -- tests/acceptance/tests/config_main/` prints nothing. Against origin/main the branch changes `tests/acceptance/Cargo.toml` (one added line, `pero-config = { workspace = true }`) and adds the 14 files of `tests/acceptance/tests/config_main/`, nothing else under `tests/acceptance/`.
- The outputs are under `target/publish-130/`, ignored by git; they go with the next `cargo clean`. Nothing needs `rm`.

The push, the pull request and the result of the check on GitHub are in the report of this session to the main session: after the push the branch gets no further commit from this session unless the Linux job runs and fails.
