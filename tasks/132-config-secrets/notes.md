# 132-config-secrets: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, and the section `## 132-config-secrets` of `docs/open-questions.md` (sixteen assumptions, A1 to A16, and seven entries for the person).

### What to know first

- The task adds one key of a space file, `secrets_file`, and a trait with two operations, `names` and `fetch`. Nothing is read when the configuration is loaded, and nothing is kept between two calls: a secrets file is read at every use (spec D4, D5).
- No dependency is new, and `crates/pero-config/Cargo.toml` does not change. The trait uses `async fn` and needs no runtime; the env-file provider is ready at the first poll.
- No contract change is needed. No frozen test of 130 or 131 has to change (spec, section 3).
- The task is not split.
- The acceptance test author adds one line to `tests/acceptance/Cargo.toml`, `log = { workspace = true }` under `[dev-dependencies]`, for case 62, which installs a logger for its test process. `Cargo.lock` then gets `log` in the dependency list of `pero-acceptance`. The helper `ready` of the cases is the one that `tests/acceptance/tests/state_runs/support.rs` already has; the new target has its own copy, because test targets share no code.
- Case 29 is the only case that depends on the user who runs the tests. As the user id 0 it ends without a check, after it has seen that it can read a file of the mode `0000` itself.

### What was checked with a prototype

A throwaway implementation of the specification, with the cases of `test-cases.md` written out as tests, in a scratch package that is no member of the workspace. It ran on macOS only; nothing ran on Linux.

- The scratch package is a copy of `crates/pero-config/src` with the changes of this task (two new files of 130 and 374 lines, and 78 lines in `spaces.rs`, `error.rs` and `lib.rs`), and copies of the frozen tests of 130 and 131.
- `cargo build` and `cargo clippy --lib -- -D warnings` pass on it. So the error enums keep to the size that `result_large_err` allows: `SecretsError` 88 bytes, `SecretLineError` 32, `ValueError` 64, `ConfigError` 120.
- The 34 scratch tests of this task pass. They cover every case of kind A, so every expected value of `test-cases.md` came out of a run. Two things differ from the cases as written: the scratch package has no `serde`, so case 5 ran with a trait of the test in the place of `serde::Serialize`; and the scratch tests print where the cases compare.
- The frozen tests against the changed copy: `config_spaces` 72 passed; `config_main` 61 passed and 1 failed. The one failure is case 55, which reads `crates/pero-config/src` by a path relative to the acceptance crate and cannot find it from the place of the copy; it says nothing about the design. The unit tests of the crate: 31 passed.
- A search of the scratch sources for the texts of 130 W4 and for `unsafe_code` and `target_os`: no hit.
- `cargo tree -e normal` of the scratch package names none of `log`, `tokio` and `pero-platform`.
- The compile-time check of case 5 was tried both ways in a second scratch package: it compiles for a type that implements none of the traits and fails with E0283 for one that does.
- The scratch logger of case 62 received no record, as expected of a crate without `log`.

Not checked by a run: anything on Linux; a secrets file on a file system without modes; the user id 0.

The acceptance test author does not read the scratch implementation: the tests are written from the specification. The developer may read it, and is free to ignore it.

### Leftovers

Nothing was removed with `rm`. The build output of the two scratch packages was removed with `cargo clean`, run inside each of them. What is left is scratch under `target/`, which git ignores:

- `/Users/otiun/Projects/20k_experiment/pero/.worktrees/132-config-secrets/target/design-132/pero-config/`: the scratch package (`Cargo.toml`, `Cargo.lock`, `clippy.toml`, `rust-toolchain.toml`, `src/`, `tests/`) and the logs of its runs (`build.log`, `clippy.log`, `clippy-2.log`, `frozen.log`, `patch.log`, `secrets-test.log`, `secrets-test-2.log`, `secrets-test-3.log`, `examples-test.log`, `all-tests.log`, `tree.log`).
- `/Users/otiun/Projects/20k_experiment/pero/.worktrees/132-config-secrets/target/design-132/negative/`: the scratch package of the check of case 5 (`Cargo.toml`, `Cargo.lock`, `src/lib.rs`, `check-passes.log`, `check-fails.log`).

`cargo clean` in the task worktree removes both, with the rest of `target/`. Nothing was written to the system temp directory except the temporary folders of the test runs, which the tests removed themselves.

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` as approved in design review 1, before development. Main was merged first (3423232, merge commit dd2cb0f, no conflict).

### Files

Added, one test target `config_secrets`:

- `tests/acceptance/tests/config_secrets/main.rs`: the rules of the target and the list of its modules.
- `tests/acceptance/tests/config_secrets/support.rs`: the conventions of `test-cases.md`.
- `tests/acceptance/tests/config_secrets/surface.rs`: cases 1 to 8.
- `tests/acceptance/tests/config_secrets/key.rs`: cases 9 to 20.
- `tests/acceptance/tests/config_secrets/reading.rs`: cases 21 to 32.
- `tests/acceptance/tests/config_secrets/text.rs`: cases 33 to 50.
- `tests/acceptance/tests/config_secrets/provider.rs`: cases 51 to 61.
- `tests/acceptance/tests/config_secrets/leaks.rs`: cases 62 to 64.

Changed:

- `tests/acceptance/Cargo.toml`: the one line `log = { workspace = true }` under `[dev-dependencies]`, in its sorted place (spec, sections 3 and 8).
- `Cargo.lock`: the one line `"log",` in the entry of `pero-acceptance`, written by Cargo. `git diff -- Cargo.lock` shows nothing else.

Nothing else under `tests/acceptance/` is touched: `git diff --exit-code origin/main -- tests/acceptance/tests/config_main tests/acceptance/tests/config_spaces tests/acceptance/src` shows nothing. `support.rs` holds copies of helpers of `config_spaces/support.rs` (the case folder with `main`, `space`, `config` and `spaces`, and `env`, `text_of`, `write`, `create_folder`, `link`, `loaded`, `space_name`, `space`, `secret`, `chain`, `has_control`, `in_file`, `assert_value`, `assert_file`, `unknown_field`) and of `state_runs/support.rs` (`ready`), because test targets share no code. `tree` is written anew: it lists the mode of every entry, as the convention “The tree” asks.

### The tests

64 tests, one for each case of kind A, the cases 1 to 64. No case is left out. The number in a test name is the number of the case; a case with several rows is one test that walks its rows and names the failing row in its message.

| Case | Test | Module |
| --- | --- | --- |
| 1 | `case_01_the_crate_root_exports_the_items_and_the_bound_of_a_value_is_32768` | `surface` |
| 2 | `case_02_the_types_have_the_traits_and_the_functions_the_signatures_of_the_specification` | `surface` |
| 3 | `case_03_the_trait_is_implemented_outside_the_crate_and_used_through_generics` | `surface` |
| 4 | `case_04_a_value_keeps_its_text_and_its_debug_form_never_shows_it` | `surface` |
| 5 | `case_05_a_value_cannot_be_printed_copied_compared_written_or_turned_into_a_text` | `surface` |
| 6 | `case_06_every_error_of_the_provider_prints_the_text_of_the_specification` | `surface` |
| 7 | `case_07_every_fault_of_a_line_prints_the_text_of_the_specification` | `surface` |
| 8 | `case_08_the_three_new_faults_of_a_value_print_the_text_of_the_specification` | `surface` |
| 9 | `case_09_the_key_is_kept_as_written_and_the_load_does_not_look_at_the_file` | `key` |
| 10 | `case_10_two_spaces_that_differ_only_in_the_secrets_file_are_not_equal` | `key` |
| 11 | `case_11_a_value_that_is_no_path_is_refused_at_the_place_of_the_value` | `key` |
| 12 | `case_12_a_value_of_another_toml_type_is_a_fault_of_the_file_at_the_value` | `key` |
| 13 | `case_13_the_main_file_and_the_environment_name_no_secrets_file` | `key` |
| 14 | `case_14_no_other_spelling_is_a_key_of_a_space_file` | `key` |
| 15 | `case_15_a_secrets_file_may_not_overlap_the_data_root` | `key` |
| 16 | `case_16_a_secrets_file_may_not_overlap_the_socket` | `key` |
| 17 | `case_17_a_secrets_file_lies_outside_the_spaces_root` | `key` |
| 18 | `case_18_a_secrets_file_lies_outside_the_folder_of_its_space` | `key` |
| 19 | `case_19_the_apps_roots_and_the_folders_of_other_spaces_are_not_compared` | `key` |
| 20 | `case_20_the_faults_of_a_space_file_are_reported_in_the_order_of_the_specification` | `key` |
| 21 | `case_21_a_secrets_file_that_is_named_and_missing_is_an_error_of_every_call_that_needs_it` | `reading` |
| 22 | `case_22_a_folder_is_not_a_secrets_file` | `reading` |
| 23 | `case_23_a_device_and_a_socket_are_not_secrets_files` | `reading` |
| 24 | `case_24_a_named_pipe_is_refused_without_being_opened` | `reading` |
| 25 | `case_25_a_link_is_followed_and_the_error_names_the_path_of_the_space_file` | `reading` |
| 26 | `case_26_a_path_through_a_regular_file_cannot_be_read` | `reading` |
| 27 | `case_27_a_file_that_only_its_owner_may_reach_is_read` | `reading` |
| 28 | `case_28_a_file_that_the_group_or_others_may_reach_is_refused` | `reading` |
| 29 | `case_29_a_file_that_its_owner_may_not_read_cannot_be_read` | `reading` |
| 30 | `case_30_the_kind_is_looked_at_before_the_mode_and_the_mode_before_the_content` | `reading` |
| 31 | `case_31_a_file_of_more_than_1048576_bytes_is_refused_whatever_its_bytes_are` | `reading` |
| 32 | `case_32_bytes_that_are_not_utf8_are_refused_with_the_line_of_the_first_of_them` | `reading` |
| 33 | `case_33_blank_lines_and_comments_define_nothing` | `text` |
| 34 | `case_34_the_ends_of_lines_and_the_byte_order_mark_do_not_change_what_a_file_defines` | `text` |
| 35 | `case_35_a_mark_or_a_carriage_return_in_another_place_is_a_character_of_the_line` | `text` |
| 36 | `case_36_a_bare_value_is_taken_as_it_is_written` | `text` |
| 37 | `case_37_a_value_in_single_quotes_is_the_text_between_them` | `text` |
| 38 | `case_38_a_value_in_double_quotes_has_two_escapes` | `text` |
| 39 | `case_39_export_is_passed_over_and_a_name_is_a_secret_name` | `text` |
| 40 | `case_40_a_line_without_an_equals_sign_is_refused` | `text` |
| 41 | `case_41_a_text_in_front_of_the_equals_sign_that_is_no_secret_name_is_refused` | `text` |
| 42 | `case_42_a_space_or_a_tab_in_a_bare_value_is_refused` | `text` |
| 43 | `case_43_a_quote_that_nothing_closes_is_refused` | `text` |
| 44 | `case_44_a_text_after_the_closing_quote_is_refused` | `text` |
| 45 | `case_45_an_escape_other_than_the_two_is_refused` | `text` |
| 46 | `case_46_a_control_character_in_a_value_is_refused` | `text` |
| 47 | `case_47_an_empty_value_is_refused` | `text` |
| 48 | `case_48_a_value_has_at_most_32768_bytes_counted_as_what_it_stands_for` | `text` |
| 49 | `case_49_a_name_that_is_defined_twice_is_refused_before_its_value_is_looked_at` | `text` |
| 50 | `case_50_the_first_fault_in_reading_order_is_the_one_reported` | `text` |
| 51 | `case_51_a_space_offers_the_names_of_its_own_file_and_of_the_file_of_its_parent` | `provider` |
| 52 | `case_52_fetch_gives_the_asked_names_with_the_own_value_first` | `provider` |
| 53 | `case_53_a_name_that_no_file_of_the_space_defines_fails_the_whole_call` | `provider` |
| 54 | `case_54_the_file_of_the_parent_is_read_only_when_it_is_needed` | `provider` |
| 55 | `case_55_the_own_file_is_read_whole_and_first_and_its_fault_reaches_nobody_else` | `provider` |
| 56 | `case_56_a_file_is_read_at_every_use_and_the_provider_changes_nothing` | `provider` |
| 57 | `case_57_a_provider_reads_nothing_when_it_is_built_and_equals_one_of_the_same_spaces` | `provider` |
| 58 | `case_58_the_secrets_of_a_default_notification_are_fetched_in_the_space_of_the_workflow` | `provider` |
| 59 | `case_59_two_spaces_may_name_one_secrets_file` | `provider` |
| 60 | `case_60_every_name_that_names_answers_can_be_fetched` | `provider` |
| 61 | `case_61_the_examples_of_the_specification` | `provider` |
| 62 | `case_62_no_error_no_debug_text_and_no_log_record_holds_a_value_or_a_text_of_a_line` | `leaks` |
| 63 | `case_63_the_chain_of_every_error_is_one_line_in_lower_case_without_a_full_stop` | `leaks` |
| 64 | `case_64_no_bytes_of_a_secrets_file_make_a_call_panic` | `leaks` |

### What was done for the findings of design review 1

- **Finding 2 (case 62).** Every collected text (of every error its `Display`, `{:?}`, `{:#?}`, the chain and `Display` and `{:?}` of every source; of every `Ok` its two `Debug` forms; the two `Debug` forms of the provider, of the spaces and of the last answer) is searched for four texts: `canary-made-up-7f3a9c`, `7f3a9c`, `canary` and `made-up`. No name of a space or of a secret of the case holds one of them. The path of the temporary folder could, by chance of its random name or by the place of the system's temporary folder: the case takes a new folder when it does, and after eight tries it fails with a message that says to point `TMPDIR` elsewhere.
- **Finding 8 (case 53).** The names of `NotDefined` are compared in the byte order of the names, each once: `[ABSENT, ZED]` for the asked names `ZED, PORTAL_TOKEN, ABSENT, ZED`. The provider of the test in case 3 answers in the same order.
- **Finding 9 (a) (case 29).** When the test can read a file of the mode `0000` or `0200` itself, as the user id 0 can, it sets the mode back, writes one line that starts with `config_secrets, case 29: SKIPPED WITHOUT A CHECK` and ends. The line is written to the handle of the standard error and not with `eprintln!`: the test runner holds back what a passing test prints with the macros, and it does not hold back a write to the handle (tried with a scratch package, `target/at-132/stderr-probe`). So the line shows in every run, without `--nocapture`. Case 29 is the only case that can end without a check.
- **Finding 9 (b).** `set_mode` in `support.rs` sets a mode and reads it back, and `secrets(x, bytes)` and `mode(x, m)` go through it. When the mode that reads back is another one, the test fails with a message that says that the volume of the temporary folder does not keep modes and that `TMPDIR` has to point to one that does.
- **Finding 9 (c).** One row is added to **case 27**, the case of the modes that pass (F2, D8): F4 has no case of kind A of its own, and D8 is the decision that says that the folders above the file are not looked at. The row sets the folder `<t>/secrets` to `0o777` and the file to `0o600`; `names(prod)` gives `A` and `fetch(prod, [A])` gives `made-up-1`. A guard value, `ModeGuard`, puts the mode of the folder back to what it was when it is dropped, also when the test fails. No other test changes the mode of a folder, except case 30 (d), which sets the folder at `EF(prod)` to `0o755`, as the case says.
- **Finding 7** is for the integration tester; nothing was done here.

### Where a test reads a case in one of two possible ways

None of these changes an expected value of the specification.

- **Case 24.** The provider is built on the watched thread, from spaces that the test thread loaded, and both calls use it: it is still one provider. With the provider built on the test thread, an implementation that opened the pipe in `EnvFileSecrets::new` would wait there for ever, outside the watchdog. A seeded fault of that kind showed it: the first form of the test did not end.
- **Case 39.** The value of a row is the one its line has, `made-up-1` or `x`, as the head of the list says; the table says “with the value `x`” for all rows.
- **Case 6.** `Read` and `Line`, which the list “Messages” does not hold, are compared with their texts of section 5.4.
- **Case 20 (f), (g), (h).** The place of the value is compared too, `1:16` or `2:16`, as K2 says.
- **Cases 15 to 19.** For a value that loads, `secrets_file()` of the space is compared with the value as written (K5).
- **Case 62.** One provider for each text of the list, used for its two `Debug` forms and its five calls. The test first sends a record of its own, with the target `config_secrets_case_62`, and checks that its logger got it.
- **Case 63.** Each of the fifteen calls must fail; of the errors only the chain is looked at.

### Linux and macOS

Everything ran on macOS only. No expected value holds the message that the system gives as the cause of an error: only the variant, the space, the path and, where a case says so, `kind()`. The rows that touch the system:

- Case 21, 25 (a), 54 (b), 56 (4): `kind()` is `NotFound`. Case 29: `PermissionDenied`, for every user but the user id 0. Both are the same on the two systems.
- Case 26, a path through a regular file: only the variant `Read`, the space and the path are compared, as the case says; the kind of the cause is not.
- Case 23 (b) binds a Unix socket at `<t>/s`; the path of a socket is bounded to about 100 bytes on both systems, and a very long `TMPDIR` would make the bind fail with a message that names the path.
- Case 23 (a) needs `/dev/null`, case 24 the command `mkfifo`. Both systems have them.
- Cases 21 and 63 compare the chain of a `Read` only by its start and by the three rules of G2; the message of the system for a missing file ends with `)` on both systems.
- Cases 27 to 30 need a temporary folder on a volume that keeps modes (`set_mode` says so when it does not).

### Checked against a stand-in

The tests do not compile on this branch until the code is written: `cargo test -p pero-acceptance --test config_secrets --no-run` fails with unresolved imports from `pero_config` and with nothing else. To check the tests themselves, a stand-in of the new public interface was written under `target/at-132/standin/`, from the specification alone; the throwaway code of the designer and the copy of the reviewer were not read. It was put into `crates/pero-config/src` for the runs and taken back with `git checkout -- crates/pero-config`; `git status --porcelain` shows only the files of this step.

- Without a fault: 64 passed, 0 failed. `cargo clippy -p pero-acceptance --all-targets --no-deps -- -D warnings` is clean, and so is `cargo fmt --all -- --check` after the stand-in was taken back. The frozen targets against the stand-in: `config_main` 62 passed, `config_spaces` 72 passed.
- Seeded faults: 88, switched on one at a time by an environment variable that only the stand-in reads. **All 88 are caught**: each makes at least one test fail. They cover the reading of a file (a missing file read as empty, no check of the kind, the mode checked before the kind, the content before the mode, only the bits of others, the whole mode in the error, no following of links, the size bound off by one in both directions, the encoding before the size, the line numbers counted from 0, the kind of a system error lost, a file created next to the secrets file, a cache), the text (the byte order mark, carriage returns, a last line without a line feed, `export`, blanks around a name and a value, comments after a value, the three forms, every escape rule, the order of the checks of a value, the three ways to count its length, duplicates, a lenient reader, a control character in a comment), the provider (no inheritance, the parent first, the parent wins, the parent always read, a fault of either file passed over, the space of an error, a call without names that looks at the space or at the file, the order of `NotDefined`, a part of the values instead of `NotDefined`, more entries than asked, an unknown space as empty, a future that is pending once, a panic for one line), the leaks (a `Debug` of a value that shows it, a provider that holds the text of the files, a record in the log from the crate, a record of another target with the canary), the messages (a full stop, the mode without its four digits, a control character of the path, the plural), `SecretValue::new` that trims, and the key (each of the four overlaps left out, an overlap of texts, an overlap in one direction, the order of the overlaps, the checks before those of 131 S7, a look at the file system, a path that is normalised, the path of the parent for a child, no path for an API-managed space, the apps root compared). The list with the failing tests of each: `target/at-132/faults-final/summary.txt`.
- Case 5 was tried four times with a stand-in whose `SecretValue` implements one of `Clone`, `serde::Serialize`, `Default` and `AsRef<str>`: each time the test target does not compile, with E0283.
- Not seeded, because the stand-in would need another shape at compile time: a wrong text of a `SecretLineError` or of one of the three `ValueError` variants (cases 7 and 8 compare them letter by letter), `secrets_file` as a key of the main file or another spelling as a key of a space file (cases 13 and 14), an equality of `Space` that passes over the secrets file (case 10), a missing trait of case 2.
- What no test of kind A can see belongs to the checks of the code: that a file is asked about once and read once (case 72), that nothing of a file outlives a call and `names` builds no value (case 73), that `expose` is called nowhere in the crate (case 74), and that `EnvFileSecrets::new` and `Spaces::load` ask nothing about a secrets file as long as they open nothing (cases 73 and 77). Not checked by a run: the user id 0, a volume without modes, Linux.

### Commands for the developer

```sh
cargo test -p pero-acceptance --test config_secrets            # the 64 tests of this task
cargo test -p pero-acceptance --test config_secrets case_24    # one test
cargo test -p pero-acceptance --test config_main --test config_spaces   # the frozen tests of 130 and 131 (W2)
git diff --exit-code main -- tests/acceptance/tests/config_main tests/acceptance/tests/config_spaces
scripts/check.sh
```

`scripts/check.sh` is red on this branch until the code is written, because this test target does not compile. The tests are frozen: the developer does not edit a file under `tests/acceptance/`.

### Leftovers of this step

Nothing was removed with `rm`. All of it is scratch under `target/`, which git ignores, and `cargo clean` in the task worktree removes it:

- `/Users/otiun/Projects/20k_experiment/pero/.worktrees/132-config-secrets/target/at-132/standin/`: the stand-in (`secrets.rs`, its copy `secrets.rs.keep`) and `apply.py`, which puts it into `crates/pero-config` for a run.
- `/Users/otiun/Projects/20k_experiment/pero/.worktrees/132-config-secrets/target/at-132/faults.sh` and the folders `faults/`, `faults-2/` and `faults-final/` next to it: the runs with the seeded faults, one log for each fault and a `summary.txt`.
- `/Users/otiun/Projects/20k_experiment/pero/.worktrees/132-config-secrets/target/at-132/stderr-probe/` and `stderr-probe.log`: the scratch package of finding 9 (a), with its own `target/`.
- `/Users/otiun/Projects/20k_experiment/pero/.worktrees/132-config-secrets/target/at-132/*.log`: the logs of the builds, the runs, clippy, the format check and `cargo metadata`.
- `/Users/otiun/Projects/20k_experiment/pero/.worktrees/132-config-secrets/target/at-132-metadata.log`: one log that landed one level too high.

Nothing was written to the system temp directory except the temporary folders of the test runs, which the tests removed themselves.

## Development, iteration 1

Implemented `spec.md` in `crates/pero-config`. No acceptance test defect was found, no dependency was added, and nothing outside the crate was changed except `docs/open-questions.md` and this file.

### What was built, file by file

- `crates/pero-config/src/secret_text.rs` (new): the text of a secrets file, E1 to E13. `read(text)` gives the `Definitions` (every name with its line and its value) or a `LineFault` (the line and its `SecretLineError`); `line_of_invalid_byte` is the step of F2.6; the constant `MAX_SECRET_BYTES`. `Definitions` and the private `ValueFault` have no `Debug` form, and nothing in the file formats a line or a value. The module is not named `env`, so no path through it holds a text of 130 W4.
- `crates/pero-config/src/secrets.rs` (new): `SecretValue` (`new`, `expose`, a `Debug` that writes `SecretValue(..)`), the trait `SecretProvider` (`names`, `fetch`, both `async fn`), `EnvFileSecrets` (for every space its name, `secrets_file()` and `parent()`, and nothing of a file), and the private `read(space, file)`, which follows F2 step by step: one `std::fs::metadata` (links followed), the kind, the mode from that same answer (`PermissionsExt::mode() & 0o7777`), one `File::open`, one read of at most `MAX_FILE_BYTES + 1` bytes, the size, the encoding, the lines.
- `crates/pero-config/src/error.rs`: `SecretsError`, `SecretLineError`, and the three variants `SecretsFileOverlapsSocket`, `SecretsFileInSpacesRoot` and `SecretsFileInFolder` of `ValueError`, with the texts of section 5.4. The message of `NotDefined` is built by the private function `not_defined`.
- `crates/pero-config/src/spaces.rs`: the key `secrets_file` of a space file, checked as a text at the very end of `own_values` (after X3 of 131 S7) in the order of K2, by the private function `secrets_file`; the field and the method `Space::secrets_file`. `Spaces::load` asks nothing of the file system about the file.
- `crates/pero-config/src/lib.rs`: the two modules, the exports, and the documentation of the crate (what 132 built; 133 and 134 are still named as not built).
- `docs/open-questions.md`, section `## 132-config-secrets`: one more entry for the person, A14 (finding 11 (a)); the count in the first line of the section is now eight.

### The findings of design review 1 that were given to development

- **Finding 3** (a text in the form of a name is a name): said in the documentation of `SecretLineError`, where the reader of a `Line` error looks, and in the documentation of the crate.
- **Finding 5** (the numbers of reading in place): in the documentation of `EnvFileSecrets`, with the source of the numbers (design review 1, macOS, release build) and the sentence about a volume that hangs. They were not measured again.
- **Finding 11 (a)**: the entry in `docs/open-questions.md`.
- `spec.md` and `test-cases.md` were not edited.

### Kind U cases

| Case | Tests, all in `secret_text.rs` |
| --- | --- |
| 65 | `case_65_blank_lines_and_comments_define_nothing` (the texts of case 33), `case_65_line_ends_and_the_byte_order_mark_change_nothing` (34), `case_65_a_mark_or_a_carriage_return_in_another_place_is_a_character` (35), `case_65_the_three_forms_of_a_value_and_the_names` (36 to 39), `case_65_a_line_without_an_equals_sign_or_without_a_name_is_refused` (40, 41), `case_65_every_fault_of_a_value_has_its_variant` (42 to 47), `case_65_a_value_has_at_most_32768_bytes_counted_as_what_it_stands_for` (48), `case_65_a_duplicate_comes_before_the_value_and_the_first_fault_is_reported` (49, 50) |
| 66 | `case_66_the_line_of_bytes_that_are_not_utf8_counts_the_line_feeds_in_front` |

Eight more unit tests without a case number: one in `secret_text.rs` (`Definitions`) and seven in `secrets.rs` (the value, the names, `fetch`, the parent read only when needed, the order kind, mode, size, bytes, nothing kept between two calls, the two messages of `NotDefined`). No unit test opens a named pipe or anything else that can block, none reads the time, and every file is one the test wrote in its own temporary folder.

### Kind C cases, checked by the developer

| Case | Check | Result |
| --- | --- | --- |
| 72 | Read `read` in `secrets.rs` | One `fs::metadata`, then one `File::open` and one `take(MAX_FILE_BYTES + 1).read_to_end`. Nothing else touches the file system; nothing writes, creates, removes or locks; nothing reads the environment, the user, the current directory or the time |
| 73 | Read `EnvFileSecrets` | Its only field is a map from the space name to the path and the parent. No `static`, no cache. `names` builds no `SecretValue`; `fetch` builds one per asked name, in its last statement. `Definitions` and the bytes are local values of the call |
| 74 | Read every place that builds an error; `grep -n expose crates/pero-config/src` | Errors get the space, the path, a line number, the mode, and names that `SecretName::new` accepted. The `EnvNameError` of a refused name is dropped at once (`let Ok(name) = … else`). `expose` is called only below `#[cfg(test)]` of `secrets.rs` |
| 75 | `grep -rn 'log::\|println!\|eprintln!\|dbg!' crates/pero-config/src` | No hit |
| 76 | Read the documentation comments | Every new public item, variant and field has one; `expose` says where the text may go; the crate documentation says what 132 built |
| 77 | Read `Spaces::load` and `own_values` | The value of `secrets_file` goes through `value::check_path` and `overlap`, which compare texts. No call of `fs` was added to `spaces.rs` |

Also for case 71: a search of `crates/pero-config/src` for `unsafe_code`, `target_os` and the five `env::` texts hits one old documentation line (`environment.rs`, `std::env::vars_os()`, a comment line, there since 130).

### Departures and choices

- None departs from the specification. Choices it leaves open: the two file names; `Definitions` as a type without `Debug`; in `fetch`, the asked names are put into a set first, so `NotDefined` lists them in the byte order of the names, each once (case 53, finding 8).
- When a space and its parent name the same secrets file (case 59), `names` reads that file twice and `fetch` reads it twice only when the own read left a name undefined. P2 says so; it costs one small read.
- Between the question and the open the path can change (F3 leaves it open; finding 4 of design review 1). The mode is that of the one question of F2.1, as F2 and F5 fix; the opened handle is not asked again.

### Runs

All on macOS, as an ordinary user; logs in `target/dev-132/`.

| Command | Result |
| --- | --- |
| `cargo test -p pero-config --locked` | 48 passed (31 before this task) |
| `config_secrets`, the built test binary under an alarm of 300 s, three times | 64 passed, three times; about 0.1 s each; case 29 ran with its check (no `SKIPPED` line) |
| `cargo test -p pero-acceptance --locked --test config_main --test config_spaces --test skeleton --test contracts_foundation` | 62, 72, 43 and 92 passed |
| `scripts/check.sh` | exit 0, `all checks passed`; 1570 tests passed, 0 failed, 0 ignored |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | exit 0 |
| `cargo build --workspace --locked` | exit 0 |
| `cargo tree -p pero-config -e normal` | names none of `log`, `tokio`, `pero-platform` |
| `git diff --exit-code 6f42783c2f435fd8e1bd6fc1ce37656f28c8f5c6 HEAD -- tests/acceptance/ Cargo.lock` and the same for `crates/pero-config/Cargo.toml` | nothing |

The first run of `config_secrets` had one failure, case 7: the message of `Escape` had lost its two backslashes while the file was written. Fixed in the code; the three runs above are after the fix. No run hit a time limit, and `pgrep -fl "config_secrets-|deps/pero_config-"` showed no leftover process.

### Not verified

Nothing ran on Linux, as the user id 0, or on a volume that ignores modes. What could differ on Linux:

- The kind of the system error where the path is not what is expected: case 26 (a path through a regular file) gives `NotADirectory` on both systems as far as known, and the test compares only the variant. A folder or a link in place of the file never reaches the open: the kind comes from the one `metadata` call.
- The mode of a new file depends on the mode mask of the process; every test sets the mode itself. A temporary folder on a volume without modes (some CI mounts) would make every reading test fail with `OpenToOthers`; the acceptance support says so in its message, the unit tests of `secrets.rs` would fail without that hint.
- A named pipe: `mkfifo` and the refusal without an open work the same way; only the acceptance case 24 touches one.
- As the user id 0 the mode check still refuses a wide mode, and a file of the mode `0000` is read (case 29 skips itself). No unit test depends on the user.

### Left behind

Nothing was removed with `rm`. Scratch, all ignored by git and removed by `cargo clean`: `/Users/otiun/Projects/20k_experiment/pero/.worktrees/132-config-secrets/target/dev-132/` with `acc-build.log`, `acc-frozen.log`, `acc-secrets-1.log`, `acc-secrets-2.log`, `acc-secrets-3.log`, `build.log`, `check.log`, `clippy-crate.log`, `clippy-linux.log`, `tree.log`, `unit.log`. The scratch folders that the earlier notes list under `target/` were no longer there when this step began (the build output had been cleared).

## Development, iteration 2

Code review 1 found no P0 and no P1 and two P2 findings, both on tests. This iteration adds unit tests and documentation in `crates/pero-config/src/secret_text.rs` and `crates/pero-config/src/secrets.rs`. No product behaviour is changed: outside the test modules the diff holds documentation comments only. The manifest, `Cargo.lock` and everything under `tests/acceptance/` are unchanged.

### How the findings were closed

Each mutant was written by hand as an equivalent of the reviewer's (`target/dev2-132/mutate.py`), applied alone, built with `cargo test -p pero-config --locked --no-run`, and the built unit test binary was started under `perl -e 'alarm shift; exec @ARGV' 300`. After the pass the two files were copied back from the saved good copies and compared with `cmp`; `git diff --stat` before the commit shows only the two files with the intended changes (8 and 75 lines).

| Finding | What was added | Mutant | Result with the mutant on (50 tests) |
| --- | --- | --- | --- |
| 1 (P2) | In `case_65_the_three_forms_of_a_value_and_the_names`: `A='\'` gives `\`, `A='made-up\'` gives `made-up\`, `A='a\\b'` gives `a\\b` with both backslashes. In `case_65_every_fault_of_a_value_has_its_variant`: `A='made\'up'` is `AfterQuote` | T81: `\'` in single quotes stands for a quote | 2 failed: `…three_forms…` (a row is refused as `Unclosed`) and `…every_fault…` (“a text that should be refused is read”) |
| 1 (P2) | The row `A='a\\b'` above | T82: `\\` in single quotes stands for one backslash | 1 failed: `…three_forms…`, the value was `a\b` |
| 2 (P2) | `names_of_a_child_fail_when_the_file_of_the_parent_is_not_there`: after the file of `prod` was renamed to another name inside the temporary folder of the test, `names(dev)` is `Read` with the space `prod`, the path of the file of `prod` and the kind `NotFound` | S64: `names` passes over a file of the parent that does not exist | 1 failed: that test |
| 5 (P3) | The row `export<TAB>A=made-up-1` in `…three_forms…` | T21: `export` is passed over only before a space | 1 failed: `…three_forms…` |
| 5 (P3) | `the_three_bits_above_the_nine_are_reported_and_refuse_nothing`: a file of the mode `0o4640` is `OpenToOthers` with the mode `0o4640` | S29: the reported mode has nine bits | 1 failed: that test |
| 5 (P3) | The same test: a file of the mode `0o4600`, `0o2600` or `0o1600` is read | S66: a bit above `0o777` refuses the file | 1 failed: that test |

Without a mutant all 50 pass. No run reached its alarm.

- **Finding 3 (P3), documentation only.** The documentation of `EnvFileSecrets` and of the private `read` now says that the refusal “without being opened” holds only while the path does not come to name something else between the look and the open, and that the folder of a secrets file must be writable only by the user of the daemon or an administrator. How the file is looked at and opened is unchanged; that is task 135.
- **Finding 5 (P3).** The three rows above. The test of the three upper bits sets each mode and reads it back, and leaves a row out when the system did not keep the mode, so it cannot fail on a system that drops one of these bits for an ordinary user. On this machine (macOS, an ordinary user) all four modes were kept, so all four rows ran; the mutants S29 and S66 failing show it. On Linux I expect the same, but it did not run there; a row that is left out there is left out without a word.
- **Finding 7 (P3).** `Family::mode` in the unit tests of `secrets.rs` reads the mode back and fails with “the volume of the temporary folder does not keep modes”.
- **Findings 4 and 6** are not the developer's and were not touched.

### Runs

All on macOS, as an ordinary user, each under a time limit, logs in `target/dev2-132/`.

| Command | Result |
| --- | --- |
| `cargo test -p pero-config --locked` | 50 passed, 0 failed (48 before) |
| `cargo test -p pero-acceptance --locked --test config_secrets` | 64 passed |
| `cargo test -p pero-acceptance --locked --test config_main` | 62 passed |
| `cargo test -p pero-acceptance --locked --test config_spaces` | 72 passed |
| `scripts/check.sh` | exit 0, `all checks passed`; 1572 tests passed, 0 failed, 0 ignored, in 45 result lines |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | exit 0, no warning; it printed `Checking pero-config` |
| `git diff --exit-code 6f42783c2f435fd8e1bd6fc1ce37656f28c8f5c6 HEAD -- tests/acceptance/ Cargo.lock` | nothing, exit 0 |
| Search of `crates/pero-config/src` for `unsafe_code` and `target_os` | no hit |

Nothing ran on Linux.

### Left behind

- No process: `pgrep -fl 'pero_config-|config_secrets-'` showed nothing of this worktree after the mutant pass and after the last run. No signal was sent.
- No `rm` and no other deletion. The new test renames one file inside its own temporary folder, which `tempfile` removes.
- Scratch, ignored by git, removed by `cargo clean`: `/Users/otiun/Projects/20k_experiment/pero/.worktrees/132-config-secrets/target/dev2-132/` with `mutate.py`, `run.sh`, the folder `good/` (copies of the two source files), for each of `T81`, `T82`, `S64`, `T21`, `S29`, `S66` the files `<id>.diffstat`, `<id>.build.json`, `<id>.build.log`, `<id>.unit.log`, and the logs `unit-1.log`, `build-base.log`, `unit.log`, `acc-secrets.log`, `acc-main.log`, `acc-spaces.log`, `check.log`, `clippy-linux.log`.

## Publish

Attempt 1, on macOS, as an ordinary user. No code and no test was changed.

- Published head: the commit that adds this section, on top of `6c6fdb6`. `origin/main` was `3423232` after `git fetch` and is an ancestor of the branch, so no merge was needed.
- `scripts/check.sh`: exit 0, `all checks passed`; 1572 tests passed, 0 failed, 0 ignored, in 45 result lines.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0, no warning.
- `cargo build --workspace --locked`: exit 0.
- `git diff --exit-code 6f42783c2f435fd8e1bd6fc1ce37656f28c8f5c6 HEAD -- tests/acceptance/ Cargo.lock`: nothing, exit 0.
- `git diff --name-status origin/main...HEAD -- tests/acceptance/`: `tests/acceptance/Cargo.toml` changed and the 8 files of `tests/acceptance/tests/config_secrets/` added, nothing else.
- Nothing ran on Linux before the pull request; the check of GitHub Actions is the first Linux run.
- Left behind: no process of this worktree (`pgrep -fl 'pero_config-|config_secrets-'` showed none). Scratch, ignored by git, removed by `cargo clean`: `target/publish-132/` with `check.log`, `clippy-linux.log`, `build.log`.
