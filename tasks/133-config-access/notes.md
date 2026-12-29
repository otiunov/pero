# 133-config-access: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, this file, and the section `## 133-config-access` at the end of `docs/open-questions.md`. No product code and no test code is committed.

### The design in short

- Two keys. `administrators` in the main file: a table with the lists `users` and `groups`. `access` in a space file: a table with the tables `users` and `groups`, each from a name to `reader` or `member`. Neither key exists anywhere else, and no environment variable sets either.
- A name is taken as it is written and is never looked up; only the empty text and a control character are refused. The level `administrator` in a space file is refused with a message that points to the main file. A name twice in one list of the administrators is refused.
- The crate returns plain data: `Config::administrators() -> &BTreeSet<AccessSubject>` and `Space::access() -> &BTreeMap<AccessSubject, AccessLevel>`, with `AccessSubject { User(String), Group(String) }`. `pero-config` gets no dependency; 300 turns the data into the `AccessMap` of 140 with six lines, which stand in section 10 of the specification.
- Access is the own value of a space and is never inherited. A space that names nobody, a folder-only space among them, is reached by the administrators and the owners of the daemon only.
- Both loads of 130 check `administrators`, because 130 froze that they return the same error for a fault of the main file.
- Every change takes a restart of the daemon.

### What this task decides about the socket, and what it leaves

Section 10 of the specification has the table. In short: the configuration gets no setting for the socket (decided here); a daemon whose mapping names somebody else and whose socket folder is unsafe does not start (this task’s half of a decision that 140 gave to 300 and 133; 300 builds it); F20 of 140, the mapping that names only `root`, cannot be decided in the configuration and is recommended to 300 as accepted; F21 and F19 stay with 300 and 232; the change of the mode without following a link stays with 018 and the line in `pero-api`.

### Split and proposed tasks

- No split: about 200 lines of code and 41 acceptance cases.
- One proposed task, for the main session: `157-api-connection-share` in `pero-api`, depends on 150, and 300 would wait for it. A bound on the connections that one user id may hold, or a reserve for the user of the daemon, as a constant (150, design review 1, finding 7). The id is a suggestion; 150 to 156 are taken.
- Nothing is needed in `pero-contracts`, `pero-access` or `pero-platform`.

### The backlog

- Taken: 130, code review 1, finding 5 (nothing ties a row of `SETTINGS` to the code that reads its variable). This task adds no row, and case 41 with statement T1 freezes that every existing row is read. The merged code passes it; the developer changes nothing for it.
- Not taken: 134, code review 1, findings 1 to 6 and 8. They are tests and comments of `sources.rs`, which this design does not touch. They stay for 135 or a later task of the crate.

### What was checked by a run, and what by reading

By a run, on macOS, with a throwaway implementation under `target/design1-133/proto/`: a copy of `crates/pero-config/src` with one new file `src/access.rs` (117 lines) and the key, the value and the method added in `file.rs`, `load.rs`, `spaces.rs`, `error.rs` and `lib.rs`. It is a package of its own with its own `[workspace]`, never a member of the workspace, and nothing of it is committed.

- Every expected value of the cases 1 to 42 in `test-cases.md`: the cases are written out as 42 tests in `proto/tests/cases.rs`, against the public items only, and all pass. Where the document fixes less than the test checked, the test held with more: for the three rows of case 11 that are marked with the line only it also asserted the columns 19, 10 and 10, and for the rows of the cases 11 and 27 that are marked with the variant only it asserted the line, 1 or 2. The document follows 130 F3, which fixes less for an element of an array and for a value that is written with a table header.
- The places and messages of about 70 texts, printed by `proto/tests/probe.rs` before the cases were written.
- That the frozen tests of 130, 131, 132 and 134 pass with the two keys: their four folders were copied into `proto/tests/` and run against the implementation.
- That the cases notice wrong implementations: fifteen variants of the implementation, each wrong in one point, were run against the 42 tests. Every one fails at least one case.
- Case 42 ran with `pero_platform::user_by_uid` and printed its line. It read 13 group names of the user of this session and compared them at run time; no name of this machine is in a committed file.
- `cargo tree -p pero-config --edges normal --depth 1` on the task branch: the five lines that case 50 expects.
- The search of case 52 on the task branch: no line.

By reading only:

- That case 55 of 130 (the text rules of 130 W4) holds for the new file. The test could not find the sources from the place of the copy; a search of `proto/src` for its six texts finds one comment line of `environment.rs`, which is on main already.
- Everything about Linux. Nothing ran on Linux, and the prototype was not linted for the Linux target. No expected value depends on the system.
- The estimate of the size, and that no crate outside `pero-config` matches `ValueError` (a search of the other crates for `pero_config` finds no use yet).
- What 140, 150, 130 and 131 say; the references were looked up in their specifications and reviews.

### The runs

Each binary was started under `perl -e 'alarm shift; exec @ARGV' <seconds>`, and every output went to a file under `target/design1-133/`.

| Command | Result | Output |
| --- | --- | --- |
| `cargo test --offline --test probe --no-run`, then the binary | Built; 1 passed, the texts printed | `probe-build-1.log`, `probe-run-1.log` |
| `cargo test --offline --test cases --no-run`, then the binary, first state of the cases | Built; 42 passed, 0 failed | `cases-build-1.log`, `cases-run-1.log` |
| The same after the parts were added to the cases 10, 21 and 30 and case 42 was moved to `pero_platform` | 42 passed | `cases-build-2.log`, `cases-run-2.log` |
| The same after three rows were added to case 27 | 42 passed | `cases-build-3.log`, `cases-run-3.log` |
| The same after the name `e` with U+0301 was added to the cases 7 and 23 | 42 passed | `cases-build-4.log`, `cases-run-4.log` |
| `cargo test --offline --tests --no-run` with the four frozen folders | Built, exit 0 | `frozen-build-1.log` |
| The unit tests of the copy and the four frozen targets, first run | `pero_config` 72 passed; `config_main` 61 passed, 1 failed (case 55, see above); `config_spaces` 72 passed; `config_secrets` 64 passed; `config_sources` 60 passed | `frozen-run-*.log` |
| Ten variants of `access.rs`, each built and run against the cases (`mutants.py`) | Each fails 1 to 10 cases; the unchanged file passes 42 | `mutants-1.log` |
| Three variants of `tables.rs` and `spaces.rs` (`mutants2.py`, `mutants3.py`); the first try of two of them did not build because of a mistake in the variant | Each fails 1 or 2 cases; the unchanged files pass 42 | `mutants-2.log`, `mutants-3.log` |
| Everything once more in the final state: `cargo test --offline --tests --no-run`, then the six binaries | `cases` 42 passed; `pero_config` 72; `config_main` 61 and case 55 failed as before; `config_spaces` 72; `config_secrets` 64; `config_sources` 60 | `final-build.log`, `final-run-*.log` |
| `cargo tree --offline -p pero-config --edges normal --depth 1` in the worktree | `jiff`, `pero-contracts`, `serde`, `thiserror`, `toml` | `tree-1.log` |
| `cargo clean --offline` in `proto/` | Removed 13 358 files, 1.2 GiB | `clean.log` |
| After part i was added to case 34 (a spaces root that is a regular file): `cargo test --offline --test cases --no-run`, then the binary | Built; 42 passed | `cases-build-5.log`, `cases-run-5.log` |
| Two variants of `load.rs` (`mutants4.py`) | Each fails 1 or 4 cases; the unchanged file passes 42 | `mutants-4.log` |
| `cargo clean --offline` in `proto/`, the second time | Removed 4 773 files, 643.2 MiB | `clean-2.log` |

The wrong variants and the cases that failed:

| Variant | Cases that fail |
| --- | --- |
| Accepts the level `administrator` in a space file | 31, 35 |
| Trims a name | 7, 16, 23, 38 |
| Checks groups before users | 17, 34 |
| Accepts a name twice in one list | 16, 17, 19 |
| Reads a level without regard to case | 32 |
| Lowers the case of a name | 5, 7, 9, 16, 20, 23, 38 |
| Reads an unknown level as `reader` | 32, 34, 35, 36 |
| Accepts a control character in a name | 15, 19, 33 |
| Trims a level | 32 |
| Takes a user of the administrators for a group | 5, 6, 7, 8, 9, 16, 37, 38, 39, 40 |
| Reads a table of the two keys from an array too | 11, 27 |
| Gives a space without the key the access of its parent | 24 |
| Adds the access of the parent to that of the space | 24, 37 |
| Checks the administrators before the other values of the main file | 17 |
| Drops the administrators when one of them is refused | 15, 16, 17, 19 |

Not tried as variants: a client load that skips the key, and a check of `access` in another place of 131 S7 or 131 Z1; in the prototype both loads share one function, and the check of a space file would have to be moved between functions. The cases 15 to 17 state the expected errors of the client, and case 34 those of the order in a space file.

### For the acceptance test author

- The target is new: `tests/acceptance/tests/config_access/`, with a `main.rs`. `tests/acceptance/Cargo.toml` has everything the cases need (`pero-config`, `pero-access`, `pero-contracts`, `pero-platform`, `tempfile`), so no manifest and no lock file changes.
- A suggestion for the modules: `support.rs`; `surface.rs` (cases 1 to 3); `administrators.rs` (4 to 19); `access.rs` (20 to 36); `map.rs` (37 to 39); `general.rs` (40, 41); `system.rs` (42).
- Case 42 writes its line with `writeln!(std::io::stderr(), …)`, not with `eprintln!`, which a passing test hides.
- The tests that go through `check` of the map need `pero_access::Authorizer` in scope.

### For the developer

- The two tables are read through `TableOnly`, as the tables of 131 are; without it a reader accepts `administrators = [["carol"], ["ops"]]` by position. The cases 11 and 27 hold a row for it.
- A map from `Spanned<String>` to `Spanned<String>` gives the entries of `access.users` in the byte order of their keys with the place of each, which is what S6 asks.
- The check of `administrators` belongs into the code that both loads share, so that 130 C1 holds without a second call.

### Left under `target/`

`target/design1-133/`, 1.5 MB, ignored by git: the copy of the board that was read (`board.md`), the scratch package `proto/` without its build output, the logs named above, the four scripts of the variants (`mutants.py`, `mutants2.py`, `mutants3.py`, `mutants4.py`) and the four saved originals (`access.rs.orig`, `tables.rs.orig`, `spaces.rs.orig`, `load.rs.orig`). Nothing was deleted with `rm`; the build output of the scratch package was removed with `cargo clean`. The folder goes with the next `cargo clean` of the worktree, or with the worktree. To run the prototype again: `cargo test --offline --tests` in `target/design1-133/proto/`.

Nothing that this session did not create was changed, except `docs/open-questions.md`, which got its new section at the end.

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` as approved in design review 1, before development and without an implementation of this task. The branch was first updated with main 9e0a27d (merge commit 3f398be, clean).

### The files

All new, in the new target `config_access`. Nothing else under `tests/acceptance/` is added or changed: no line of `tests/acceptance/Cargo.toml`, of the harness in `tests/acceptance/src/` or of another target, and `Cargo.lock` is unchanged.

- `tests/acceptance/tests/config_access/main.rs`: the rules of the target and its modules.
- `tests/acceptance/tests/config_access/support.rs`: the conventions of `test-cases.md` (the case folder, `ADMINS`, `TEAM`, `PROD`, `U`, `G`, `Value`, `File`, the chain, `build`, `levels`).
- `tests/acceptance/tests/config_access/surface.rs`: cases 1 to 3.
- `tests/acceptance/tests/config_access/administrators.rs`: cases 4 to 19.
- `tests/acceptance/tests/config_access/access.rs`: cases 20 to 36.
- `tests/acceptance/tests/config_access/mapping.rs`: cases 37 to 39.
- `tests/acceptance/tests/config_access/general.rs`: cases 40 and 41.
- `tests/acceptance/tests/config_access/system.rs`: case 42.

### The tests

42 tests, one for each case 1 to 42. A case that is a list of rows is one test that walks the rows and names the case and the row when it fails.

| Case | Test |
| --- | --- |
| 1 | `surface::case_01_the_crate_root_exports_the_subject_and_the_methods_have_their_signatures` |
| 2 | `surface::case_02_a_subject_has_a_name_an_order_and_the_text_of_the_derive` |
| 3 | `surface::case_03_the_three_new_errors_have_the_texts_of_the_specification_and_no_source` |
| 4 | `administrators::case_04_a_main_file_without_the_key_or_with_an_empty_one_names_nobody` |
| 5 | `administrators::case_05_every_form_of_toml_gives_the_same_administrators` |
| 6 | `administrators::case_06_one_of_the_two_keys_may_stand_alone` |
| 7 | `administrators::case_07_a_name_is_taken_as_it_is_written` |
| 8 | `administrators::case_08_the_same_text_as_a_user_and_as_a_group_names_two_subjects` |
| 9 | `administrators::case_09_a_path_line_in_front_of_the_main_file_changes_the_path_and_nothing_else` |
| 10 | `administrators::case_10_two_configs_are_equal_only_when_their_administrators_are_equal` |
| 11 | `administrators::case_11_a_value_of_the_wrong_type_is_refused_by_the_reader` |
| 12 | `administrators::case_12_an_unknown_key_of_the_table_is_refused_at_the_key` |
| 13 | `administrators::case_13_a_key_or_a_table_that_comes_twice_is_refused_at_the_line_of_the_second` |
| 14 | `administrators::case_14_access_and_the_other_spellings_are_no_keys_of_the_main_file` |
| 15 | `administrators::case_15_an_empty_name_and_a_name_with_a_control_character_are_refused_at_the_element` |
| 16 | `administrators::case_16_a_name_twice_in_one_list_is_refused_at_the_later_element` |
| 17 | `administrators::case_17_the_order_of_the_checks_in_the_main_file` |
| 18 | `administrators::case_18_no_variable_sets_the_key_and_the_table_of_settings_has_no_row_for_it` |
| 19 | `administrators::case_19_the_chains_of_the_errors_of_the_main_file` |
| 20 | `access::case_20_every_form_of_toml_gives_the_same_access` |
| 21 | `access::case_21_a_space_without_the_key_or_with_an_empty_one_names_nobody` |
| 22 | `access::case_22_the_same_text_as_a_user_and_as_a_group_names_two_subjects` |
| 23 | `access::case_23_a_name_is_taken_as_it_is_written` |
| 24, and the part that design review 1 added (F1) | `access::case_24_access_is_the_own_value_of_a_space_and_is_never_inherited` |
| 25 | `access::case_25_a_space_file_with_the_key_and_nothing_else_makes_its_space` |
| 26 | `access::case_26_two_spaces_are_equal_only_when_their_access_is_equal` |
| 27 | `access::case_27_a_value_of_the_wrong_type_is_refused_by_the_reader` |
| 28 | `access::case_28_an_unknown_key_of_the_table_is_refused_at_the_key` |
| 29 | `access::case_29_a_subject_twice_in_one_table_is_refused_at_the_line_of_the_second` |
| 30 | `access::case_30_administrators_and_the_other_spellings_are_no_keys_of_a_space_file` |
| 31 | `access::case_31_the_level_administrator_is_refused_with_an_error_of_its_own` |
| 32 | `access::case_32_every_other_text_is_no_level` |
| 33 | `access::case_33_an_empty_name_and_a_name_with_a_control_character_are_refused_at_the_key` |
| 34 | `access::case_34_the_order_of_the_checks_in_a_space_file` |
| 35 | `access::case_35_the_chains_of_the_errors_of_a_space_file` |
| 36 | `access::case_36_a_fault_of_access_fails_the_load_of_the_spaces_and_no_load_of_the_main_file` |
| 37 | `mapping::case_37_the_example_of_the_specification_builds_the_sample_map_of_140` |
| 38 | `mapping::case_38_what_a_load_returns_always_builds_a_map` |
| 39 | `mapping::case_39_a_configuration_that_names_nobody_and_one_that_names_somebody` |
| 40 | `general::case_40_large_tables_long_names_and_broken_documents_do_not_panic` |
| 41 | `general::case_41_every_row_of_the_table_of_settings_is_read` |
| 42 (kind I) | `system::case_42_the_names_of_the_system_come_back_byte_for_byte` |

Cases left out: none. Every case of kind A and the case of kind I could be written as it stands; no case contradicts the specification, and every expected value held against the stand-in below. The cases 43 (kind U), 44 to 47 (kind R) and 48 to 55 (kind C) are not mine.

Where a test says a little more than the row of the document, each time something that a statement of the specification fixes:

- Case 16, the last text: the set is compared with its four subjects, not only its size (M10, N3, N5).
- Case 21: the eight spaces are compared by their names, sorted by the test (131 D8); the order of `all()` is not asked.
- Case 38: the walk also counts what it walked, ten subjects, so that it cannot pass over nothing (M10, S8).
- Case 40: the 5 000 entries are compared as a map, not only counted (S8).
- Case 42: `access()` of `nobody` is empty (S2).

### What was done with each point of design review 1, “For the acceptance test author”

- **The target and the manifest.** The target is new, and no manifest line and no lock change was needed: the tests use `pero-config`, `pero-access`, `pero-contracts`, `pero-platform`, `tempfile` and `std` only, not the harness.
- **Keep to what the document fixes.** `assert_file` of the helpers takes how much of the place a row fixes: `At::Place(line, column)`, `At::Line(line)` or `At::Anywhere`. The rows `File(MF:2)` of case 11, `File(MF:3)` of case 13 and `File(SF(team):3)` of case 29 compare the file and the line; the rows `File(MF)` of case 11 and `File(SF(team))` of case 27 compare the variant and the file; the six texts of case 40 compare the variant only. None of them compares a column or a message. A message is compared only by its start, and only where a row names an unknown key (cases 12, 14, 28, 30).
- **F1.** Added as the second part of the test of case 24, with a new case folder; the part of the document is unchanged. The file of `alice-dev` ends with `[access.users]<LF>alice = "member"<LF>dana = "reader"<LF>`; expected are `{U(alice): member, G(eng): reader}` for `team`, `{U(alice): member, U(dana): reader}` for `alice-dev` and an empty map for `bare`. This is the one thing in the target that `test-cases.md` does not hold: added by the review. It ran: it passes against the stand-in, and with the seeded fault that adds the access of every child to its parent the part of the document still passes and this part fails.
- **`build()`.** The code of section 10 of the specification, in `support.rs`, with `more` as a list of names that get no entry. `Authorizer` is in scope where `check` is called (`support.rs`, `mapping.rs`).
- **Case 42.** The line is written with `writeln!(std::io::stderr(), …)`. The case never skips: it fails with a message that says why when `user_by_uid` returns an error or no user, and when the name of the user is empty or holds a control character. Every name is written in double quotes with a backslash in front of every backslash and every double quote, and no name of a machine stands in the file.
- **Case 3.** The expected texts are raw strings with a backslash and a letter: `"a\nb"` and `"a\"b\\c\td"`.

### The stand-in

The target cannot be compiled against the real crate before development, so it was compiled and run against a stand-in under `target/accept-133/ws/`, which is ignored by git. Nothing of it is committed, and the committed tree does not depend on it.

- A scratch workspace with two packages. `pero-config` is a copy of `crates/pero-config/src` as merged, with one new file `src/access.rs`, a reader of the two keys that I wrote from `spec.md`, and the lines that hook it into `file.rs`, `load.rs`, `spaces.rs`, `error.rs` and `lib.rs` (`target/accept-133/patch.py`). `accept` is a package whose test target `config_access` has the path of the committed `main.rs`; it depends on the stand-in and, by path, on the real `pero-access`, `pero-contracts` and `pero-platform`. The lock file is a copy of the one of the workspace, and every build ran with `--offline`.
- To place the hooks I read the lines of the merged `file.rs`, `load.rs`, `spaces.rs`, `tables.rs` and `value.rs` that the hooks touch, and the patch script of the design reviewer (`target/dr1-133/patch_mine.py`) for where they go. I did not read the `access.rs` of the designer or of the reviewer. No expected value of a test comes from the stand-in or from the merged code: every one is that of `test-cases.md`.
- Not done with the stand-in: the frozen targets of 130, 131, 132 and 134 were not run against it (the designer and the reviewer did that with theirs); they ran against the real crate, see “The runs”.

### Seeded faults

65 faults were seeded into the stand-in, each wrong in one point: 61 switched by the environment variable `STANDIN_FAULT` of the test process, which only the stand-in reads, and 4 that need another build (features of the stand-in). Without a fault the 42 tests pass. **61 of the 65 make at least one test fail; 4 pass unnoticed.**

| Fault | Cases that fail |
| --- | --- |
| The level `administrator` is accepted in a space file | 31, 35 |
| A name is trimmed | 7, 16, 23, 38 |
| A name is put into lower case | 5, 7, 9, 16, 20, 23, 38 |
| `e` with U+0301 is read as U+00E9 | 7, 23 |
| A name that is not ASCII is refused | 7, 23, 34 |
| A name of digits is refused | 7, 23 |
| A name of spaces only is refused | 7, 23, 38 |
| A name of more than 255 bytes is refused | 40 |
| A table of more than 1 024 entries is refused | 40 |
| The empty name is accepted | 15, 17, 19, 33, 34, 35 |
| A control character in a name is accepted | 15, 19, 33 |
| Only the control characters of ASCII are refused | 15, 33 |
| A level is read without regard to case | 32 |
| A level is trimmed | 32 |
| An unknown level is read as `reader` | 32, 34, 35, 36 |
| A wrong level is an error of the reader (`ConfigError::File`) | 31, 32, 34, 35, 36 |
| `reader` and `member` are exchanged | 20, 22 to 26, 37, 38, 40, 42 |
| The users of `access` become groups and the groups users | 20, 22 to 26, 37, 38, 40, 42 |
| A user of the administrators is taken for a group | 5 to 9, 16, 37 to 40 |
| A name twice in one list is accepted | 16, 17, 19 |
| A name twice is reported at the first of the two elements | 16, 17, 19 |
| The repetitions of a list are checked before the texts of its names | 17 |
| Twice is decided without regard to case | 16 |
| Twice is decided on the trimmed names | 7, 16 |
| One text as a user and as a group counts as twice | 8, 16 |
| Groups before users in `administrators` | 17 |
| Groups before users in `access` | 34 |
| The entries of `access` in the order of the file | 34 |
| The level of an entry before its name | 34 |
| A refused name of `access` is reported at the place of its value | 33, 34, 35 |
| The place is the character after the quote | 15, 16, 17, 19, 31 to 36 |
| A column counts bytes | 34 |
| The setting of an error is `administrators.users`, `access.groups` and so on | 15, 16, 17, 19, 31 to 36 |
| `administrators` is checked before the other values of the main file | 17 |
| `administrators` is checked after the unknown variables | 17 |
| `administrators` is checked after the values of the variables | 17 |
| The client load does not check the key | 15, 16, 17, 19 |
| A refused name empties the administrators and the load succeeds | 15, 16, 17, 19 |
| `PERO_DAEMON_ADMINISTRATORS` and `PERO_DAEMON_ACCESS` are accepted and ignored | 18 |
| `PERO_DAEMON_ADMINISTRATORS_USERS` is accepted and ignored | 18 |
| The variable of one row of `SETTINGS` is accepted and ignored when its value is refused | 41 |
| `access` is checked before `secrets_file` | 34 |
| `access` is checked before every other value of its file | 34 |
| A fault of `access` is reported after all space files are read | 34 |
| A fault of `access` is reported after the listing of the spaces root | 34 |
| A fault of `access` is reported after the parents | 34 |
| A space without entries gets the access of its parent | 24 |
| The access of the parent is added to that of the space | 24, 37 |
| The access of every child is added to that of its parent (F1) | 24, the part added by the review |
| A table of the two keys is read from an array too | 11, 27 |
| One of `users` and `groups` alone is refused | 4, 6, 15, 16, 17, 19, 21, 24 to 26, 31 to 37, 39, 40, 42 |
| An empty list or table is refused | the same |
| The administrators do not count for `==` of two `Config` values | 10 |
| The access does not count for `==` of two `Space` values | 26 |
| The administrators of the first load of a file are kept for the next | 6, 10, 39, 40 |
| The access of the first load of a file is kept for the next | 26, 39, 40 |
| Groups sort before users in a set and in a map | 2, 5, 20 |
| By another build: the two tables accept unknown keys | 12, 28 |
| By another build: the text of `NamedTwice` is another one, with a full stop | 3, 19 |
| By another build: `Debug` of a subject is not that of the derive | 2 |
| By another build: `access` is a key of the main file and `administrators` one of a space file, read and ignored | 14, 30 |

The four that pass unnoticed, each a behaviour that the specification excludes and that no row of `test-cases.md` holds:

| Fault | Statement | Covered by a case of kind U or R |
| --- | --- | --- |
| `Administrator`, `ADMINISTRATOR` and the like give `ValueError::AdministratorLevel` and not `NotAnAccessLevel` | S5 (“Texts are compared byte for byte”) | None. Case 43 (U) reads only the texts of `AccessLevel::as_str`, and no case of kind R names it |
| `administrator` with a space before or after it gives `AdministratorLevel` | S5 | None, as above |
| In one table of `access`, every name is checked before the first level, so `a = "nope"` followed by `"b<TAB>c" = "reader"` reports the name of the second entry and not the level of the first | S6 (“For each entry the name comes first and then the level. The first fault is reported”) | None. Case 34 (a) has the refused name in the entry that comes first in the byte order, so both orders report it |
| A subject that the space and its parent both name gets the higher of the two levels | S8 | Case 46 (R): “The value of `Space::access()` is taken from the own values of the space, with no look at its parent”. In the cases 24 and 37 the one shared subject, `alice`, has the same level in both spaces |

I added no row for these: the tests are those of the reviewed document plus the one row that the review ruled. Each would be one more row (a level `Administrator` in case 32; a part in case 34; another level for `alice` in the child of case 24) and goes through specification review if it is wanted. For the code reviewer: the first three are worth one look at the code of S5 and S6.

Not seeded, because the stand-in cannot be made wrong there without another TOML reader: a key or a table that comes twice is accepted (cases 13 and 29). Not seeded, and held by kind R and C only: a lookup of a name in the user database that changes no result, a read of the environment of the process, a log line (cases 46 and 52).

### The runs

All on macOS, in the task worktree. Every `cargo` command and every test binary ran under `perl -e 'alarm shift; exec @ARGV' <seconds>`, and every output went to a file under `target/accept-133/logs/`.

| Arrangement | Command | Result | Output |
| --- | --- | --- | --- |
| The committed tree | `cargo fmt --all -- --check` | Exit 0 | `fmt-final.log` |
| The real workspace | `cargo build --workspace --locked` | Exit 0: the build does not compile test targets, so it passes before development | `real-build-workspace.log` |
| The real workspace, the 24 other targets | `cargo test --locked -p pero-acceptance --test access --test api_server … --test wrapper_run --no-run`, every target of `tests/acceptance/tests/` but `config_access`; then each of the 24 binaries from `tests/acceptance` | Built without a warning; every target passes, 1 651 tests in all: `config_main` 62, `config_spaces` 72, `config_secrets` 64, `config_sources` 60, `access` 56, `platform_group_members` 15, and the other 18 | `real-build-tests-2.log`, `real-summary.log`, `real/*.log` |
| The real workspace, the new target | `cargo test --locked -p pero-acceptance --test config_access --no-run` | Exit 101, as it must be before development: 44 errors, and every one names an item of section 5 of the specification that does not exist yet (`pero_config::AccessSubject`, `Config::administrators`, `Space::access`, `ValueError::NotAnAccessLevel`, `AdministratorLevel`, `NamedTwice`). No other error | `real-config-access-build.log` |
| The stand-in | `cargo test --offline -p accept-133 --test config_access --no-run` in `target/accept-133/ws/`, then the binary | 42 passed, 0 failed, in 0.11 s; the line of case 42 is printed: `config_access: case 42 ran with the user name and 13 group names; 0 group names were left out` | `test-build-final.log`, `test-run-final.log` |
| The stand-in, ten times in a row | The binary, ten times | 42 passed each time, 0.11 to 0.15 s a run | `ten-run-*.log` |
| The stand-in, 61 faults | `sh target/accept-133/faults.sh <binary>` | 57 fail at least one test, 4 fail none | `faults-summary-final.log`, `faults/*.log` |
| The stand-in, 4 faults by another build | `cargo test --offline -p accept-133 --test config_access --no-run --features <fault>`, then the binary | Each fails 1 or 2 tests | `ct-build-*.log`, `ct-run-*.log` |
| The stand-in, the linter | `CLIPPY_CONF_DIR=<worktree> cargo clippy --offline -p accept-133 --test config_access -- -D warnings` in `target/accept-133/ws/`, so with the `clippy.toml` of the repository and the `[lints.rust]` of the acceptance crate | Exit 0, no warning and no error for the eight files | `clippy-final.log` |
| The stand-in, the linter for Linux | The same with `--target x86_64-unknown-linux-gnu` (case 53 in the arrangement of this step) | Exit 0, no warning | `clippy-linux-final.log` |

The run time of the target is 0.1 s for its 42 tests; the largest files that a test writes have about 100 000 bytes (case 40).

The first run of the 24 targets did not start, because zsh passed the list of `--test` options as one argument (`real-build-tests.log`); it ran through `sh`. No run hit its time limit. `pgrep -fl 'config_access|accept-133'` after the last run shows no process. No file is left outside `target/`: every test folder is a `TempDir` that removed itself.

What did not run:

- The target `config_access` against the real crate: it cannot be compiled before development.
- `scripts/check.sh` as a whole. Until the developer has built the interface, its steps `cargo clippy --workspace --all-targets` and `cargo test --workspace` stop at the new target, as for every task at this step; its formatting step and its build step pass (above).
- Anything on Linux. The linter ran for the Linux target against the stand-in; no test ran there.
- Case 42 on a machine without an entry for the user of the test, and with a user or a group whose name has a backslash, a quote or a control character: the Mac of the loop has none, so the escapes of `quoted` and the count of names that are left out ran with 0 such names.

### Case 42 on the runner of GitHub (design review 1, finding F3)

The case fails by design where the user that runs the tests has no entry in the user database. On the hosted runner `ubuntu-latest` that `check.yml` uses, the steps run as a normal user of the image (`runner`) that has an entry in `/etc/passwd` and groups in `/etc/group`, and the workflow has no `container:` key, so `pero_platform::user_by_uid(current_uid())` returns that user and the case runs: it checks the name of the user and its group names and prints its line. This is from reading `check.yml`, not from a run. If the check is ever moved into a container that is started with a bare user id, or to a machine whose users come from a directory service that is away, the case fails and says which user id has no entry; it is not skipped.

### Words that are also names of the system

No name was taken from this machine. Three texts of `test-cases.md` are names that systems have, and they stand in the files because the document has them: `root` (cases 7, 23, 38, a name in a file), `staff` (case 39, a group in a space file and of an identity that the test builds) and `admin` (cases 3, 32, 35, a text that is no level, never a name). On the Mac of the loop `staff` and `admin` happen to be groups of the session user. Nothing looks any of them up, and no expected value depends on it.

### Cases that are not frozen in their form

- **300 (the assembly).** `build` of `support.rs` is the conversion of section 10 of the specification, written in the test because nothing of this task is wired into the binary. The cases 37, 38, 39 and 42 use it. When 300 owns a conversion of its own, these four still hold as they are, because they ask what `pero-config` returns and what `AccessMap` of 140 makes of it; but they do not test the function of 300, and a rule that 300 adds on top (the narrower rule for a mapping that names only `root`, A10; the system space) does not show in them. If the specification of 300 moves the conversion into a crate that the acceptance crate can call, these cases should call it, through a review of this specification.
- **157 (the share of connections).** No case touches a connection or the socket; none changes.
- **302 (the documentation).** No case reads a document; none changes. The two sentences that finding F2 asks for change no expected value.
- **A task of the second wave** that adds tokens or the runner and draft levels changes the cases 12 and 28 (`tokens`) and 32 (`runner`, `draft_author`, `draft`), as section 10 of the specification says, and the unit case 43.
- **A later setting whose variable accepts every text** changes case 41, and a later key of the names that section 10 lists as unknown changes the cases 14 and 30.

### The three open questions of the person

- **A9, a mapping that names other users with a socket folder that is not safe: refuse to start, or serve the owner alone.** No case of this task changes with either answer. Nothing of section 6 depends on A9, `pero-config` never looks at the folder of the socket, and no case holds it (design review 1, F4). The answer goes to the design of 300.
- **157, build the share of connections or accept the limit.** No case changes with either answer.
- **A4, a name that no user and no group has: accepted without a word, or a warning in the log at the start.** No case of kind A or I changes with either answer. The warning would be written by 300, after a lookup that a new platform task builds; it is never a refusal, so every case that names somebody whom the system does not know (nearly all of them: `carol`, `ops`, `eng` and the others) still loads, and `pero-config` still looks nothing up and writes no log (N4, G5), which the cases 46 (R) and 52 (C) hold. Only an answer that the review did not offer, a lookup or a refusal inside `pero-config`, would change the cases 4 to 10, 16, 20 to 26 and 37 to 40.

### Left under `target/`

`target/accept-133/`, 2.4 MB, ignored by git: the scratch workspace `ws/` without its build output (removed with `cargo clean`: 8 834 files, 1.2 GiB), `patch.py`, `faults.sh`, `faults.txt`, `run-real.sh` and `logs/`. Nothing was deleted with `rm`, and nothing needs it: the folder goes with the next `cargo clean` of the worktree, or with the worktree. `target/debug/` of the worktree holds the build of the real workspace. `target/design1-133/` and `target/dr1-133/` were read and not changed.

To run the stand-in again: `cargo test --offline -p accept-133 --test config_access` in `target/accept-133/ws/`; with a fault, `STANDIN_FAULT=<a line of faults.txt>` in front of it.

No tracked file was changed but this one; the eight files above are new.

## Development, iteration 1

### What was built

- `crates/pero-config/src/access.rs`, new: `AccessSubject` with `name()`; the two private types that the TOML reader fills (`RawAdministrators`, `RawAccess`), both with `deny_unknown_fields`; the two checks, `administrators` and `access`; the private function `level`; the unit tests.
- `error.rs`: the three variants `NotAnAccessLevel { value }`, `AdministratorLevel` and `NamedTwice { value }`, after those of 132, with the texts of section 5.4. `ConfigError` is unchanged.
- `file.rs`: the key `administrators` of the main file, read through `TableOnly`.
- `load.rs`: the value in the private `Values`, checked in `file_values` after the three tables, so after `notify` (M7) and in the code that both loads share (M9); `Config::administrators()`. `ClientConfig` has no new method. `SETTINGS` is unchanged, and no variable is read for the key.
- `spaces.rs`: the key `access` of a space file, read through `TableOnly` (the two inner tables too); checked in `own_values` after `secrets_file` (S7); `Space::access()`, which is a copy of the own value of the space and does not look at the parent (S8).
- `lib.rs`: the module, the export of `AccessSubject`, and a paragraph for this task in the place of the sentence “Not built here …”.

No manifest and no lock file changed, and nothing outside `crates/pero-config/src/` and this file. `docs/open-questions.md` is unchanged: see the next section.

### Readings of the specification

Nothing was left open in a way that needed an assumption, so `docs/open-questions.md` has no new entry. Three places where the code takes the specification by its word and no frozen case holds it:

- S5, “Texts are compared byte for byte”: only the exact text `administrator` gives `ValueError::AdministratorLevel`. `Administrator`, `ADMINISTRATOR` and the word with a space before or after it are `NotAnAccessLevel` with the text, as `Member` and `reader` with a space are. The level texts are those of `AccessLevel::as_str` (D6), not literals of this crate.
- S6, “For each entry the name comes first and then the level. The first fault is reported”: the entries are walked once, in the byte order of their names, and the level of an entry is checked before the name of the entry that follows. So `a = "nope"` followed by `"b<TAB>c" = "reader"` reports the level of `a`. The level of the last user is likewise checked before the name of the first group.
- S8: where a space and its parent name the same subject with different levels, each keeps the level of its own file.

One choice of form: the inner tables `access.users` and `access.groups` go through `TableOnly` as well as `access` itself. For a map it changes no result (a map is not read from an array either way); section 4 says “the tables of both keys”.

### The four seeded faults that the frozen tests do not notice

Each has a unit test now. Each fault was seeded by hand (`target/dev1-133/seed.py <n>`), the unit tests and the frozen target were run, and the files were restored with `git checkout -- crates/pero-config/src`. With every one of the four the frozen target still passes 42 of 42, as the acceptance test author found, and exactly one unit test fails.

| Fault | Statement that gives the result | Unit test that fails |
| --- | --- | --- |
| `Administrator` in another case gives `AdministratorLevel` | S5 | `access::tests::the_word_administrator_in_another_case_or_with_a_space_is_no_level` |
| `administrator` with a space around it gives `AdministratorLevel` | S5 | the same test |
| Every name of a table is checked before the first level | S6 | `access::tests::the_level_of_an_entry_is_checked_before_the_name_of_the_next_entry` |
| A subject shared with the parent gets the higher level | S8 (and case 46, kind R) | `spaces::tests::a_subject_that_a_space_and_its_parent_name_keeps_the_level_of_each_file` |

The seeding ran on commit 6f9ea4a; the commit after it only names a function type (`Kind`) for the linter and changes no behaviour.

Case 43 (kind U) is `access::tests::a_space_gives_the_reader_and_the_member_level_and_never_the_administrator_level`: a `match` over `AccessLevel` without a wildcard arm, and each text of `as_str()` read as a level, directly and through a space file. Three more unit tests: the order of the checks of the administrators, the faults of the reader for both keys, and the order of subjects.

### The runs

All on macOS, in the task worktree, each under `perl -e 'alarm shift; exec @ARGV' <seconds>`, with the output under `target/dev1-133/`.

| Command | Result | Output |
| --- | --- | --- |
| `cargo test -p pero-config --locked` | 79 passed (72 of main and 7 new) | `unit-1.log` |
| `cargo test -p pero-acceptance --locked --test config_access -- --nocapture`, the first run against real code | 42 passed, 0 failed. Case 42 printed its line: the user name and 13 group names, 0 left out | `ca-1.log` |
| The binary of `config_access`, five times | 42 passed each time, 0.10 to 0.14 s | `ca-five-*.log` |
| The four seeded faults | See above | `seed-*-unit.log`, `seed-*-ca.log` |
| `scripts/check.sh`, first run | Red: the linter refused two array types in `access.rs` as too complex (`type_complexity`). Fixed with a type alias | `check-1.log` |
| `scripts/check.sh`, second run | Green, “all checks passed”: 2 291 tests passed, 0 failed (main alone has 2 242; 42 and 7 are new). In it: `pero_config` 79, `config_access` 42, `config_main` 62, `config_spaces` 72, `config_secrets` 64, `config_sources` 60, `access` 56, `skeleton` 43 | `check-2.log` |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Exit 0 | `clippy-linux.log` |
| `cargo build --workspace --locked` | Exit 0 | `build.log` |
| The search of case 52 over `crates/pero-config/src` | No line | |
| `cargo tree --offline -p pero-config --edges normal --depth 1` | `jiff`, `pero-contracts`, `serde`, `thiserror`, `toml` | |
| `git diff --exit-code de72221 HEAD -- tests/acceptance/tests/config_access` | Empty | |
| `git diff --name-status origin/main...HEAD -- tests/acceptance/` | The eight files of the target, all added | |

No frozen test contradicts the specification: all 42 passed at their first run against the code, and the targets of 130, 131, 132 and 134 pass unchanged.

No run hit its time limit. `pgrep -fl 'config_access|/out/pero_config-'` after the last run shows no process.

What did not run: anything on Linux. The linter ran for the Linux target; no test ran there.

### Left under `target/`

`target/dev1-133/`, ignored by git: the logs named above and `seed.py`. Nothing was deleted with `rm`, and nothing needs it. No file is left outside `target/`.

## Publish

Attempt 1, 2026-12-29. No code and no test was changed.

- The branch stood at 5c9fa68 and held main 9e0a27d. Main d602b7c (112-state-logs) was merged into it locally, without a conflict: merge commit 8501f3a. `docs/open-questions.md` has 27 sections after the merge, the 26 of main and the section of this task, each whole. Thirteen headings of that file have no empty line before them; they are the same thirteen as on main, and the merge added none.
- `scripts/check.sh` on the merged tree, on macOS: exit 0, “all checks passed”, 2 383 tests passed, none failed, none ignored, in 58 result lines. That is the 2 334 of main, the 42 of the target `config_access` and the 7 unit tests of this task. The target `config_access`: 42 passed.
- Three lines “did not run” in the local log, none of this task, all because the file system of macOS refuses a name that is not UTF-8: case 26 of `config_sources` (part a), a unit test of the scan in `pero-config` (134), and case 53 of `pero-state`.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0. `cargo build --workspace --locked`: exit 0.
- `git diff --exit-code de72221 HEAD -- tests/acceptance/tests/config_access`: empty. `git diff --name-status origin/main...HEAD -- tests/acceptance/`: the eight files of the target, all added.
- The head that is pushed is the commit that adds this section. Nothing of the task has run on Linux before the check of the pull request.

### Left under `target/`

`target/publish-133/`, ignored by git: `check.log`, `clippy-linux.log`, `build.log`, and the log of the run on GitHub. Nothing was deleted, and nothing is left outside `target/`.
