# 152-cli: notes

## Design 1

Written on main `07828a7`, in the task worktree, branch `task/152-cli`.

### What was decided, and why

The decisions and their references are D1 to D18 of `spec.md`, section 3. The ones that a reader may want the reason of first:

- **The slice.** The whole CLI is nineteen commands with their texts; one pull request cannot hold it. The first slice is the part that every later command needs (the output, the errors, the exit codes, the version of the daemon, the text that is safe for a terminal) and the daemon group, because the board line names `pero reload` and asks for its acceptance case in this task. The other commands are proposed as 167 to 171, and the wiring as 166 and 172 (`spec.md`, section 11).
- **No file of the crate `pero`.** The line was drawn twice already: 160 and 162 for `pero ui`, 230 and 233 for `pero prune`. `pero run --json` still reaches the binary with this task, because `RunArgs` is a variant of the binary today and its two fields and the signature of `run` stay. Checked in the source: `crates/pero/src/main.rs` names `RunArgs` and `CliError` only as types, and no file outside `crates/pero-api/src/tests.rs` builds a `RunArgs` as a literal. The usage line of `pero run` already has `[OPTIONS]`, from the global `--config`, so the unit tests of the binary that compare it stay true.
- **One failure rule.** The binary turns every `Err` into one line and the code 1. So a reload with a rejected entry is an `Err` of its own (`Rejected`), written after the entries. No second way to choose an exit code is needed.
- **The version check.** 013 asked the CLI to say “the daemon may be of another version” for an answer that does not read; 016 added the request that finds it out. The design makes the claim only when `daemon_status` names another version. The check lives in `Client::daemon_version`, so that 153 says the same.
- **`Unreadable`.** 013, N7 puts the text of the `serde_json` error into the `Display` of `ResponseError::Malformed` and into its source. The binary writes a chain, so by the two rules a `pero run` that gets such an answer writes that text twice; this was read in the code and in 013, not run. The new variant carries the error as part of its text and has no source.
- **`(no file)`.** 030 suggested a sentence for the `removed` entry of an applied workflow. The board line asks for “of any outcome”; the type allows an absent file with every outcome, and a client must not guess why it is absent. One neutral form for all three is the smallest rule that never prints an empty path.
- **A reload without entries.** The second request, `daemon_status`, is made only then and only for a person. When it fails the command fails: saying either sentence would be a guess, and a reload can be repeated.
- **Following a log and the root of a clone** are decided as the start of 169 and 171 (`spec.md`, section 11), because the main session asked this design for them; their exact statements belong to those tasks.

### The notes of earlier tasks

`spec.md`, section 12, lists each with what was done. Two were handed over by the main session:

- **159, design review 1, F2.** No acceptance case of this slice rests on a behaviour that only the stub has. The two cases that start a run (47 and 48) compare the space, the workflow and the run id, and nothing of the status, the interval or a second start. The messages of the stub are never literals: `msg` of `test-cases.md` takes them from the answer of the same request.
- **159, design review 1, ruling 4.** The marker “(Text of 159: …)” is placed in this commit at the four sentences that F1 of that review lists: `tasks/151-api-runs/spec.md` (section 7, the row “013, B7”, and section 12), `tasks/154-api-stub/spec.md` (section 7, the same row) and `tasks/158-api-stub-run-log/spec.md` (section 7, the same row). No statement and no test changes.
- **027, section 12.** The cases start the binary only through `Sandbox::pero`, for `pero run`; every other command runs in the test process (`spec.md`, section 7). Nothing of `tests/acceptance/src/` is needed or changed. One line of `tests/acceptance/Cargo.toml` is asked for: `clap` as a development dependency.

### What was run

- `ls -d ~/.pero` at the start and at the end: the folder does not exist.
- `df -h /System/Volumes/Data` before the one build: 83 GB free.
- A scratch crate, `target/design1-152/proto/` (its own manifest with an empty `[workspace]`, a copy of the lock file, and `clap` with the features of the workspace), built and run once with its own build folder `target/design1-152/build`, offline; its output is `target/design1-152/proto-run.txt`. It shows that a generic `clap::Parser` that flattens an argument type compiles and parses; that `--json` twice, `--json=true`, an unknown option and a surplus argument are errors of `clap` with the exit code 2, meant for standard error; that `--help` is an error with the exit code 0 whose text names `--json`; and that the flag is accepted before and after a positional argument. The build folder was cleared with `cargo clean` (259 files, 55.7 MiB).
- One `python3 -c` command that laid out the four tables of `test-cases.md` by the rule of `spec.md`, 5.4, to get their widths, and one that counted the column separators of every table row of the two documents.
- Read-only commands otherwise: `git status`, `git show` of the specification of 027 on its branch, `grep`, `ls`, `wc`, `find`.

Nothing of the product was built, and no test was run. `pero` was never started.

### Not verified

- No line of the expected texts was produced by code of the product: the product code does not exist yet. The tables were laid out by the rule, in the `python3` command above.
- The bodies of `test-cases.md` were written by hand against the contract types. Every case whose body is meant to read asserts that first, so a fault of a body shows as a fault of the document and not of the product.
- That a seed without any user is accepted by `Stub::new` (case 12) was read in the checks of the seed, not run.
- That `run_list` of the stub lists a run that `run_start` created (cases 47 and 48) is taken from 159 and 151 and was not run.

### Open points, for the design review

1. **The split** (`spec.md`, section 11): seven proposed tasks, 166 to 172, and the dependency of 153 on this slice alone.
2. **`clap` in `tests/acceptance/Cargo.toml`** (`spec.md`, section 7), with the fallback if it is refused.
3. **The markers in three merged specifications** (D18): placed by the designer, as ruling 4 of the design review of 159 assigned it.
4. **Exit code 0 for “no space was reloaded”** (A6), and the failure of the command when the second request fails.
5. **`pero unpause`** (A9), which is also an entry for the person.
6. **The doubled text of `ResponseError::Malformed`** (013, N7): kept out of the CLI here; a contracts task is suggested, not asked for.

### Leftovers

Under `target/`, which git ignores; nothing of them is build output, so `cargo clean` of the scratch build did not remove them:

- `target/design1-152/proto/Cargo.toml`
- `target/design1-152/proto/Cargo.lock`
- `target/design1-152/proto/src/main.rs`
- `target/design1-152/proto-run.txt`

## Acceptance tests

Step 2a, written after design review 1 was approved, on the task branch. Main was merged into the branch twice, both times cleanly: `2535fd8` at the start (merge commit `e6de3bb`), and `e354354` near the end (merge commit `e93d0ba`), which brought task 027 and with it the harness in which `pero_exe()` is private to the library. No test had to change for 027: the target starts the binary only through `Sandbox::pero`, and the four words of case 64 of `test-cases.md` do not occur in it.

Nothing of `crates/pero-api/src/` was read: the tests are written from `spec.md`, `test-cases.md`, design review 1, the contracts crate, the specifications of merged tasks and the harness.

### Files

Changed:

- `tests/acceptance/Cargo.toml`: one line under `[dev-dependencies]`, `clap = { workspace = true }`.
- `Cargo.lock`, outside `tests/acceptance/`: the one line that follows from the manifest line, `"clap",` in the dependencies of `pero-acceptance`. `scripts/check.sh` runs Cargo with `--locked`, which refuses a lock file that the manifests have outrun. The line is the one that Cargo wrote in the scratch copy (the two files are equal byte for byte), and `cargo metadata --locked --offline` in the worktree accepts it. No version and no other package changes: `clap` is in the lock file already.

Added, the target `cli`:

- `tests/acceptance/tests/cli/main.rs`: the rules of the target and its modules.
- `tests/acceptance/tests/cli/support.rs`: the helpers of `test-cases.md`, “Conventions” (the wrapper that parses an argument type, the writer that counts its writes, `call`, the `Canned` dispatch, `On` with `stub`, `canned`, `msg`, `answer_of` and `assert_requests`, the bodies `NONE`, `ONE`, `OTHER` and `BAD`, and `assert_safe_lines`).
- `tests/acceptance/tests/cli/arguments.rs`
- `tests/acceptance/tests/cli/status.rs`
- `tests/acceptance/tests/cli/secrets_vars.rs`
- `tests/acceptance/tests/cli/reload_canned.rs`
- `tests/acceptance/tests/cli/reload_stub.rs`
- `tests/acceptance/tests/cli/reload_empty.rs`
- `tests/acceptance/tests/cli/version.rs`
- `tests/acceptance/tests/cli/run.rs`

Nothing under `tests/acceptance/src/` is changed, and no other target is touched.

### Tests

54 tests: one for each of the 52 acceptance cases, with the number of the case in its name, and two that are not in the list (see “Departures”). Only the six tests of `run.rs` start the binary, through `Sandbox::pero`; every other test runs the command in the test process with a writer of its own.

`arguments.rs` (cases 1 to 6):

- `case_01_status_takes_no_argument_and_the_flag_json`
- `case_02_status_refuses_an_argument_a_second_json_a_value_and_an_unknown_option`
- `case_03_reload_takes_an_optional_space_with_json_before_or_after_it`
- `case_04_a_surplus_argument_a_name_that_is_no_space_and_a_missing_space_are_refused`
- `case_05_secrets_vars_and_run_take_their_names_and_the_flag_json`
- `case_06_the_help_of_every_argument_type_ends_with_0_and_names_json`

`status.rs` (cases 7 to 14, and one added test):

- `case_07_the_status_of_the_stub_is_two_lines_and_the_table_of_its_space`
- `case_08_the_status_has_a_table_of_the_spaces_and_a_table_of_the_pools`
- `case_09_the_status_without_a_space_says_so_and_has_no_table`
- `case_10_the_status_with_json_is_the_answer_on_one_line`
- `case_11_a_control_character_of_a_time_zone_is_written_as_its_escape`
- `added_5_5_a_control_character_of_the_version_is_written_as_its_escape` (no case of the list; `spec.md`, 5.5, line 1, and G3)
- `case_12_an_error_of_the_daemon_fails_the_command_with_its_message_and_writes_nothing`
- `case_13_without_a_daemon_every_command_fails_with_a_line_that_names_the_socket`
- `case_14_the_status_sends_one_request_with_an_empty_object`

`secrets_vars.rs` (cases 15 to 22):

- `case_15_the_secrets_are_one_name_on_a_line_in_the_order_of_the_answer`
- `case_16_a_space_without_a_secret_or_a_variable_writes_nothing`
- `case_17_the_secrets_with_json_are_the_answer_on_one_line`
- `case_18_a_space_that_the_caller_does_not_see_fails_with_the_message_of_the_daemon`
- `case_19_the_variables_are_one_name_and_value_on_a_line_and_the_answer_with_json`
- `case_20_no_unsafe_character_of_a_variable_reaches_the_output`
- `case_21_the_variables_of_a_space_without_one_are_an_empty_object_with_json`
- `case_22_secrets_and_vars_send_one_request_each_for_their_space`

`reload_canned.rs` (cases 23 to 27; case 23 is the case that the board line asks for):

- `case_23_an_entry_without_a_file_has_no_file_in_the_place_of_the_path`
- `case_24_an_entry_without_a_file_of_the_other_outcomes`
- `case_25_a_reload_with_json_writes_the_answer_and_still_fails_for_a_rejected_entry`
- `case_26_no_unsafe_character_of_a_path_or_of_a_finding_reaches_the_output`
- `case_27_two_entries_of_one_file_are_two_lines_in_the_order_of_the_answer`

`reload_stub.rs` (cases 28 to 36):

- `case_28_a_new_file_is_accepted_and_a_second_reload_says_that_nothing_changed`
- `case_29_an_unreadable_path_is_a_rejected_entry_with_its_finding_and_fails_the_reload`
- `case_30_a_folder_that_cannot_be_read_fails_every_reload`
- `case_31_a_workflow_whose_file_is_gone_is_a_removed_entry_with_its_last_version`
- `case_32_a_reload_of_a_space_that_is_not_managed_through_its_folder_says_so`
- `case_33_a_reload_by_a_member_of_no_folder_managed_space_says_so`
- `case_34_a_reload_of_one_space_reloads_that_space_and_one_without_a_space_every_space`
- `case_35_a_reload_of_a_space_that_the_caller_does_not_see_fails_with_the_message`
- `case_36_a_reload_by_a_reader_fails_with_the_message_of_the_daemon`

`reload_empty.rs` (cases 37 to 39):

- `case_37_a_reload_without_entries_asks_the_status_unless_json_is_given`
- `case_38_a_status_that_fails_after_a_reload_without_entries_fails_the_command`
- `case_39_a_reload_that_reloaded_no_space_says_why`

`version.rs` (cases 40 to 46, and the case of design review 1, P3-3):

- `case_40_an_answer_that_does_not_read_from_a_daemon_of_another_version_says_so`
- `case_41_an_answer_that_does_not_read_from_a_daemon_of_this_version_is_unreadable`
- `case_42_unknown_command_and_bad_request_from_another_version_say_so`
- `case_43_unknown_command_and_bad_request_from_this_version_are_the_error_itself`
- `case_44_every_other_code_is_the_error_itself_and_the_version_is_not_asked`
- `case_45_a_daemon_that_names_no_version_leaves_the_answer_unreadable`
- `case_46_the_check_of_the_version_holds_for_status_secrets_and_vars`
- `review_p3_3_the_status_request_of_a_reload_without_entries_is_checked_for_the_version` (no case of the list; V5 and RL5)

`run.rs` (cases 47 to 52, each starts the binary):

- `case_47_run_with_json_prints_the_answer_on_one_line`
- `case_48_run_without_json_prints_the_run_id_as_before`
- `case_49_an_error_of_the_daemon_is_one_line_with_its_message_also_with_json`
- `case_50_json_given_twice_is_a_wrong_usage_and_starts_no_run`
- `case_51_run_checks_the_version_of_the_daemon_after_an_answer_that_does_not_read`
- `case_52_the_help_of_run_names_json`

On the branch the target does not compile until the developer adds `pero_api::cli` as `spec.md`, 5.1 to 5.3, gives it: that is expected.

### What ran, and against what

The product code does not exist, so the tests ran against a stand-in: a scratch copy of the branch under `target/acc-152/copy/`, made with `git archive`, in which the one file `crates/pero-api/src/cli.rs` is replaced by my own model of `spec.md`, sections 5 and 6. No other file of `crates/` differs from the branch (`diff -rq`), so the binary of the copy is built from `crates/pero/src/main.rs` as it is: the claim of the design that the binary needs no change for `pero run --json` held in the build. The copy has its own build folder, and every command ran offline. Because Cargo does not find a test folder that is a symbolic link, the manifest of the copy, and only that one, names the target in a `[[test]]` entry.

On the tree of the first merge (`e6de3bb`):

- The target `cli` against the stand-in: seven runs, each all green. Four with the 53 tests of the first version, one of them with `--test-threads=1`; three with the final 54 tests, one of them with `--test-threads=1`.
- `cargo clippy -p pero-acceptance --test cli -- -D warnings`: clean, twice.
- `cargo test -p pero-acceptance --no-run`: every target of the acceptance crate builds with the `clap` line, 60 test programs, no warning.
- The whole fault sweep (below).

On the tree of the second merge (`e93d0ba`), after the archive of the new head was unpacked over the copy (`diff -rq` against the worktree: only the stand-in and the scratch manifest differ):

- `cargo test -p pero-acceptance --no-run`: 62 test programs, no warning. The targets of the other tasks were built and not run.
- The target `cli`: three runs with the 54 tests, one of them with `--test-threads=1`, each all green.
- `cargo clippy -p pero-acceptance --test cli -- -D warnings`: clean.
- 18 of the fault runs again, with the same results (below).

Also: `rustfmt --edition 2024 --check` on the target is clean. `ls -d ~/.pero` at the start and at the end: the folder does not exist. `df -h /System/Volumes/Data` before each build: between 75 and 86 GB free. One slip: a `grep` whose pattern held backticks inside double quotes made the shell try to start the program `R`; it refused to start without an option and did nothing. The search was repeated with single quotes.

### Deliberate faults

86 faults were seeded into the stand-in, one at a time (numbers 1 to 69, 71 to 73 and 75 to 88; 70 and 74 were never defined). A fault is chosen by an environment variable, which only the test process sees, or by a scratch file, which also reaches the binary that the sandbox starts with a cleared environment; two faults of the argument types (87 and 88) were edits of the stand-in. Every fault that can show in `pero run` was run from the file.

- **Caught: 83 of 86**, against the final tests. Every one of the 54 tests fails for at least one fault.
- The three seeded faults that `test-cases.md` lists as its cases 65 to 67 (in the sweep they have the numbers 1, 43 and 55): that of case 65 (`S` returns its text) fails cases 11, 20 and 26, and the added test of the version; that of case 66 (a rejected reload returns `Ok`) fails cases 23, 24, 25, 29 and 30, and 26; that of case 67 (the check of the version is skipped) fails cases 40, 42, 46 and 51, and 41, 43, 45 and the case of P3-3.
- The fault “no check of the version at the `daemon_status` of RL5” is caught by the case of P3-3 alone.

The first version of the tests (53) let six faults through. Three of them are now caught by the additions listed under “Departures”: the version of the daemon written without `S`; `R` not restricted to the space that the command named; a short option `-j`.

**Survivors: 3.** Each is already a unit case of `test-cases.md`, so the proposal is that unit case, and nothing more is asked of the acceptance tests:

| Fault | Why no acceptance case sees it | Proposal |
| --- | --- | --- |
| The width of a column counts bytes and not characters | No cell of an acceptance case holds a character outside ASCII | Unit case 55 |
| `Client::daemon_version` accepts a status other than 200 whose body names a version | No acceptance case answers `daemon_status` with such a body | Unit case 57 |
| `pero run` writes its output in two writes | A process case sees the bytes and not the writes | Unit case 56 (the writer that counts) |

One fault was wrong as first written: the “two writes” fault of `run` also ignored `--json` and so failed case 47 for the wrong reason. It was corrected and run again; it is the third survivor.

On the tree of the second merge 18 faults were run again: the ten that were run from the file and so reach the binary, the three that `test-cases.md` names, the three that the additions closed, the one that only the case of P3-3 catches, and the three survivors (some are in two of these groups). The results are the same. The other 68 faults were run on the tree of the first merge only. Between the two merges nothing of `pero-api` or of the contracts changed, and in `tests/acceptance/src/` only `exe.rs`, `lib.rs` and `prune.rs`, for the visibility of the function that names the binary; those 68 faults show in tests that run in the test process.

### Design review 1, P3-3 to P3-7

- **P3-3.** Written as the review gives it: `review_p3_3_…` in `version.rs`. `daemon_reload` answers 200 `NONE` and `daemon_status` 200 `OTHER`; the result is `CliError::OtherVersion`, nothing is written, the line is the text of the `decode_response` error of `daemon_status` for `OTHER` followed by the tail, and the requests are `daemon_reload`, `daemon_status`, `daemon_status`.
- **P3-4.** Read, no case: a case for `Transport` needs a listener that accepts and closes, which `Canned` is not, and the harness is not changed.
- **P3-5.** Case 7 compares no default of the seed as a literal. Lines 1 and 2 are formatted from `DEFAULT_VERSION` and `DEFAULT_STEPS`; the time zone and `on` or `off` of the row are taken from the answer that the same server gives to `daemon_status`, and the column is as wide as its widest cell by the rule of 5.4.
- **P3-6.** Read, no case: the specification does not say what stands for an empty version or time zone, so no test holds either. The added test of the version has a version that is not empty.
- **P3-7.** Read, no case for the tail `version <n>` without a workflow. Case 39 (b) is written as `test-cases.md` gives it, with a comment that no daemon gives that answer.

### Departures from `test-cases.md`

1. **No `[[test]]` entry in the manifest, and one line in `Cargo.lock`.** The acceptance crate names no test target: Cargo finds `tests/<name>/main.rs` by itself, as for every other target of the crate. The manifest gets the one line that `spec.md`, section 7, asks for. The specification does not name the lock file; its line follows from the manifest line (see “Files”).
2. **Case 2 refuses one more usage, `["-j"]`.** `spec.md`, 5.1: “`OutputArgs` has no short option”. Found by the fault sweep.
3. **Case 5 has one more accepted usage, `["demo", "--json", "hello"]`.** G6: the flag may stand anywhere among the arguments.
4. **Case 39 has a part (c).** The status names `team` (folder, member) and `sandbox` (API, member); `reload sandbox` writes `no space was reloaded: the space sandbox is not managed through its folder`. `spec.md`, 5.7: “when the command named a space, only that space can be in `R`”. Found by the fault sweep: parts (a) and (b) cannot tell a command that ignores the named space from one that honours it.
5. **One added test, `added_5_5_a_control_character_of_the_version_is_written_as_its_escape`.** The body of case 9 with U+001B in the version; line 1 is `daemon version 0.9.0\u{1b}[2J`. `spec.md`, 5.5, line 1 (`S(a.version)`), and G3. Found by the fault sweep: no case of the list has a version that `S` changes.
6. **The case of P3-3**, as above.
7. **Case 7**, as P3-5 above.
8. Where a case compares a text for a person that came from an answer with unsafe characters, it also asserts with `assert_safe_lines` that no unsafe character is in the output and that the number of lines is right. Every server that a test starts is stopped with `stop()` of the harness.

Departures 2, 4 and 5 add assertions that the design review did not see. Each rests on one sentence of `spec.md`, quoted above; a specification review may strike any of them with a `test-change-N.md`.

### Not verified

- Nothing ran against the CLI of the product, which does not exist. The stand-in is my reading of `spec.md`: where I read a statement wrongly, the test and the stand-in agree with each other and both are wrong.
- The target was never built on the branch itself, where it cannot compile yet; it was built only in the scratch copy.
- 68 of the 86 faults were not run again after the second merge, as said above.
- Linux: nothing ran there. No case is specific to one system, and no container was started.
- The targets of the other tasks were built in the copy and not run.
- `scripts/check.sh` was not run: on the branch it cannot pass before development, because the new target does not compile.

### Leftovers

Under `target/acc-152/`, which git ignores. The build folder `target/acc-152/build` was cleared with `cargo clean` (53707 files, 4.8 GiB) and is gone. What stays, because only `rm` removes it:

- `target/acc-152/head.tar` and `target/acc-152/head2.tar`: the archives of the branch after the first and the second merge.
- `target/acc-152/copy/`: the scratch copy with the stand-in, and in it the symbolic link `target/acc-152/copy/tests/acceptance/tests/cli`, which points to the target in the worktree.
- `target/acc-152/fault.txt`, `target/acc-152/failed-all.txt`, `target/acc-152/failed-uniq.txt`.
- `target/acc-152/out/`: the output of the builds, of the runs and of every fault run.

## Development 1

Development, iteration 1, on the frozen head `1f4546d`, which holds main `e354354`. The stand-in of the acceptance test author under `target/acc-152/` was not read: the code is written from `spec.md`.

### What was built, file by file

- `crates/pero-api/src/cli.rs` became `crates/pero-api/src/cli/mod.rs` (`git mv`; git shows a deletion and an addition, because most of the file is new). It holds `VERSION`, `OutputArgs`, `RunArgs` with the new field `output`, `run` with `--json`, `CliError` with the four new variants as 5.2 gives them, and three private functions: `ask` (one request of a command), `explain` (the one place that calls `Client::daemon_version`, V2 to V4) and `emit` (the one `write_all` of a command; an empty text is not written). It re-exports the items of the two modules below, so every public name is `pero_api::cli::…` as 5.1 says.
- `crates/pero-api/src/cli/text.rs`, new: `safe_text` (`S`), `json_line` (`J`) and `table` (5.4). The two last are `pub(crate)`; the module is `pub(crate)` so that the unit tests reach them.
- `crates/pero-api/src/cli/daemon.rs`, new, private: `StatusArgs`, `ReloadArgs`, `SecretsArgs`, `VarsArgs` and `status`, `reload`, `secrets`, `vars` (5.5 to 5.7).
- `crates/pero-api/src/client.rs`: `Client::daemon_version` (5.3). The diff of the file has added lines only; the function names the two contract items by their full path so that no `use` line changes.
- `crates/pero-api/src/lib.rs`: the text of the crate.
- `crates/pero-api/src/tests.rs`: the module line `mod cli_commands;`, `OutputArgs` in one `use` line, and the field `output` in the literal of `RunArgs`.
- `crates/pero-api/src/tests/cli_commands.rs`, new: seven unit tests (below).
- `docs/open-questions.md`: one assumption, under `## 152-cli` (below).
- `crates/pero-api/Cargo.toml` is unchanged: `json_line` is generic over the command, whose answer type the contract already bounds with `Serialize`, so `serde` is not listed. `Cargo.lock` is unchanged by this step.

### The unit tests

In `crates/pero-api/src/tests/cli_commands.rs`:

- `safe_text_escapes_the_unsafe_characters_and_no_other`: unit case 53.
- `the_json_line_holds_no_unsafe_character_and_reads_back`: unit case 54.
- `a_table_counts_characters_and_ends_no_line_with_a_space`: unit case 55.
- `a_writer_that_fails_gives_the_output_error_of_every_command` and `every_command_writes_once_or_not_at_all`: unit case 56. The second also holds the tail `version <n> stays` of an entry with a version and without a workflow (design review 1, P3-7, first corner).
- `daemon_version_reads_the_version_of_a_200_answer_and_nothing_else`: unit case 57.
- `an_unreadable_answer_names_another_version_only_when_the_daemon_has_one`: not in the list; it holds that `Unreadable` and `OtherVersion` have no source and that the text of the cause stands once in the line.

The three faults that survived the acceptance tests were seeded into the product code together, once, and the unit tests run: the column width counted in bytes fails the test of case 55, `pero run` writing in two writes fails `every_command_writes_once_or_not_at_all`, and `daemon_version` accepting every status fails the test of case 57; the other four tests passed. The faults were then taken out again, and `git diff` against the staged state was empty before the whole check ran.

### Departures from the specification

None in behaviour or in the interface. Three points for the reviewer:

- **Design review 1, P3-2.** `Unreadable` and `OtherVersion` are built as 5.2 says: the cause is the field `error`, part of the text, and not a `#[source]`. Each variant has a comment with the reason. This is outside the letter of `CLAUDE.md`, “Errors” (“the cause kept as `#[source]`”), and inside the approved specification; it can change when the contracts take the cause out of one of the two places of `ResponseError::Malformed`.
- **Design review 1, P3-6.** The specification says that a cell is never empty, and nothing makes it so. The code writes an empty version or time zone as it is. Recorded as an assumption in `docs/open-questions.md`, under `## 152-cli`.
- **Design review 1, P3-4 and P3-7.** `Transport` passes through a command unchanged (`explain` returns `CliError::Client` for it and asks no version); no unit test of a command reaches it, as no acceptance case does. Case 39 (b) and (c) are met by the rule of 5.7 as written: only the named space can be in `R`.

The layout of the module (`cli/mod.rs` with `text.rs` and `daemon.rs`) is the one that section 9 allows.

### Acceptance test defects

None. No frozen test was changed, and none made me stop. The three assertions of the author that go beyond `test-cases.md` (`-j` refused, case 39 (c), the version through `S`) pass.

### For other tasks

- **166:** the version text of the daemon in `OtherVersion` (`daemon`) is written as the daemon gave it, inside the text of the error. It reaches the terminal through the error line of the binary, which 166 puts through `safe_text` (section 13 of the specification). Nothing outside `crates/pero-api` had to change.

### What ran

All on macOS, in the worktree, each with its output under `target/dev1-152/`:

- `ls -d ~/.pero` at the start and at the end: the folder does not exist. `df -h /System/Volumes/Data`: 82 GB free at the start, 83 GB before the whole check.
- `cargo test -p pero-api --locked cli_commands`: 7 tests, green; once more with the three faults (3 red, 4 green).
- `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67`, alone, before the whole check: green.
- `cargo test -p pero-acceptance --locked --test cli`: three runs, each 54 passed.
- `scripts/check.sh`, once, whole: green, 117 test programs, 4371 tests passed, none failed, none ignored. In `platform_walk`, swap case 23 answered `Changed` once in 100000 calls, which that case allows; case 24 never.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: clean.
- `git diff --exit-code 1f4546d HEAD -- tests/acceptance`, after the commit: exit code 0.

One slip of the session: the command that started the whole check was chained with `;` behind a `git diff --stat` and in front of an `echo`, against the rule of one command after `cd`. Nothing else ran in that chain.

### Not verified

- Nothing ran on Linux: the Linux lint checks that the code compiles and is clean for that target, and no test ran there.
- The four new commands were never run as processes: the binary does not have them before 166. `pero run --json` ran as a process in the cases 47 to 52.
- The seeded faults 65 to 67 of `test-cases.md` are the code reviewer's; only the three survivors were seeded here.
- The three runs of the target `cli` and the whole check ran once each against the final code; the unit tests of the crate ran inside the whole check after the faults were taken out.

### Leftovers

Under `target/dev1-152/`, which git ignores; only `rm` removes them: `fmt.txt`, `unit-1.txt`, `case67.txt`, `cli-1.txt`, `cli-2.txt`, `cli-3.txt`, `faults.txt`, `check-1.txt`, `clippy-linux.txt`. The build output of the worktree's `target` (the `debug` folder and the folder of the Linux target, `target/x86_64-unknown-linux-gnu`) stays as the build folder; `cargo clean` was not run.

## Code review 1

The review is `tasks/152-cli/code-review-1.md`: changes requested, for one P2 on the tests (seven seeded faults that no test catches) and four P3.

### Leftovers

Under `target/cr1-152/`, which git ignores; only `rm` removes them, about 60 MB:

- `target/cr1-152/copy/`: the scratch copy of the tree with the seeded faults, all switched off.
- `target/cr1-152/head.tar`: the archive of the branch that the copy was made from.
- `target/cr1-152/fault.txt`: the switch of the faults, which holds `0`.
- `target/cr1-152/out/`: the output of the check, of the lint and of every fault run.

The build folder `target/cr1-152/build/` was cleared with `cargo clean` (17498 files, 2.4 GiB) and is gone. `cargo clean` was not run on the worktree's own `target`.

## Development 2

Development, iteration 2, on `d58fc1a` (code review 1, changes requested). The one blocking finding is P2-1: seven seeded faults passed every test. It is closed with five unit tests. No product line changed: the files under `crates/pero-api/src/cli/` and `crates/pero-api/src/client.rs` are byte for byte those of the reviewed commit (`git diff --exit-code d58fc1a -- crates/pero-api/src/cli crates/pero-api/src/client.rs` exits 0). No new test showed a fault of the code.

### What was added

Five tests at the end of `crates/pero-api/src/tests/cli_commands.rs`, each on the statement that the review names:

| Fault of the review | Statement | Test that holds it |
| --- | --- | --- |
| 112, an administrator does not count for `R` | 5.7, RL5 | `a_reload_without_entries_by_an_administrator_says_that_nothing_changed`: the status names one folder-managed space with the caller as its administrator; the line is `nothing changed: …`, without a named space and with it |
| 72, only the pools of the first space with one | 5.5, part 5 | `the_status_keeps_the_order_of_the_answer_and_writes_the_pools_of_every_space`: a status whose spaces are `zeta` and then `alpha`, both with pools, compared whole |
| 73, the spaces with pools in the opposite order | 5.5, part 5 | the same test |
| 67, the rows sorted by the name of the space | 5.5, parts 4 and 5 | the same test |
| 44, versions equal by prefix | V3 | `a_version_that_differs_only_at_its_end_is_another_version`: a daemon that names `VERSION` and one more digit, and one that names `VERSION` without its last character, both give `OtherVersion` |
| 119, `no accepted version` for every outcome | 5.7, part 4, last sentence | `only_a_rejected_entry_says_that_it_has_no_accepted_version`: an accepted, a removed and a rejected entry, each with a workflow and without a version |
| 132, `VERSION` is another text | 5.1 | `the_version_of_the_client_is_the_version_of_the_package`: the constant equals `env!("CARGO_PKG_VERSION")` of the crate |

Each of the seven is said by the specification; none was left for the reviewer.

Also: the empty line before the heading `## 036-platform-walk-bound-macos-26` in `docs/open-questions.md` (code review 1, P3-4). The line before that heading is one that this branch added, so the fix is in the part of the branch. The other three P3 findings are not touched.

### The faults, seeded one at a time

Each fault was put into the product code alone, the unit tests of the module run (`cargo test -p pero-api --locked cli_commands`, 12 tests), and the code put back. Each time exactly one test failed and the other eleven passed:

| Fault | How it was seeded | The test that failed | Output |
| --- | --- | --- | --- |
| 112 | `R` counts the level `member` only | `a_reload_without_entries_by_an_administrator_says_that_nothing_changed` | `target/dev2-152/fault-112.txt` |
| 119 | the arm of `no accepted version` matches every outcome | `only_a_rejected_entry_says_that_it_has_no_accepted_version` | `target/dev2-152/fault-119.txt` |
| 72 | the pool rows are taken from the first space that has a pool | `the_status_keeps_the_order_of_the_answer_and_writes_the_pools_of_every_space` | `target/dev2-152/fault-072.txt` |
| 73 | the spaces are walked in reverse for the pool rows | the same test | `target/dev2-152/fault-073.txt` |
| 67 | the spaces are sorted by name before both tables | the same test | `target/dev2-152/fault-067.txt` |
| 44 | `!daemon.starts_with(VERSION)` in the place of `daemon != VERSION` | `a_version_that_differs_only_at_its_end_is_another_version` | `target/dev2-152/fault-044.txt` |
| 132 | `VERSION` is the literal `0.1.0-fault` | `the_version_of_the_client_is_the_version_of_the_package` | `target/dev2-152/fault-132.txt` |

After the last one `git diff --exit-code` against the staged state was empty, and so was the diff of the product files against `d58fc1a`, before anything else ran.

### What ran

All on macOS, in the worktree, output under `target/dev2-152/`:

- `ls -d ~/.pero` at the start and at the end: the folder does not exist. `df -h /System/Volumes/Data`: 58 GB free at the start, 55 GB before the whole check.
- `cargo test -p pero-api --locked cli_commands` without a fault: 12 passed. Seven more runs, one for each fault, as above.
- `cargo test -p pero-acceptance --locked --test cli`, once: 54 passed.
- `scripts/check.sh`, whole, once, after the faults were out: green, 117 test programs, 4376 tests passed, none failed, none ignored. No swap case of `platform_walk` answered `Changed`.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: clean.
- `git diff --exit-code 1f4546d HEAD -- tests/acceptance`, after the commit: exit code 0.

No command was chained with `;`.

### Not verified

- Nothing ran on Linux: the lint for the Linux target only.
- The faults were seeded by my own edits at the places the review names, not with the switch of the reviewer's scratch copy, which I did not read; a fault of the review that differs in form from mine is the reviewer's to run again.
- The frozen target `cli` ran once in this iteration, alone, and once more inside the whole check.

### Leftovers

Under `target/dev2-152/`, which git ignores; only `rm` removes them: `unit-clean.txt`, `fault-112.txt`, `fault-119.txt`, `fault-072.txt`, `fault-073.txt`, `fault-067.txt`, `fault-044.txt`, `fault-132.txt`, `cli.txt`, `check.txt`, `clippy-linux.txt`. The files of iteration 1 under `target/dev1-152/` stay. `cargo clean` was not run.

## Code review 2

The review is `tasks/152-cli/code-review-2.md`: approved. P2-1 of code review 1 is closed, fault by fault, and P3-4 too; P3-1 to P3-3 stay on the backlog.

### Leftovers

Under `target/`, which git ignores; only `rm` removes them:

- `target/cr2-152/out/`: the output of the runs of this review, about 250 kB.
- `target/cr1-152/`, as code review 1 left it, with two changes in `target/cr1-152/copy/`: the test file of the new head, and eight more faults behind the switch, all switched off.

The build folder `target/cr2-152/build/` was cleared with `cargo clean` (3076 files, 664.5 MiB) and is gone. `cargo clean` was not run on the worktree's own `target`.

## Integration 1

The report is `tasks/152-cli/integration-1.md`: approved, on macOS and on Linux, with one P3 for 166 (the help line of `pero run`).

### Leftovers

- Under `target/it1-152/`, which git ignores; only `rm` removes them, about 2 MB: the outputs of the runs, the two scripts of the container and its log (`target/it1-152/linux/`).
- In the Docker volume `pero-linux-target-137`: the folder `/tgt/u152`, whose build folder was cleared with `cargo clean` (22294 files, 11.3 GiB). Only `docker volume rm` or `rm` inside a container removes the folder itself; neither was run.

`cargo clean` was not run on the worktree's own `target`.

## Publish

Publish, attempt 1, on `5f3c20f`. No code and no test changed.

After `git fetch origin`, `origin/main` is still `e354354`, which the branch holds. So nothing was merged, and the whole check was not run again: integration 1 ran it on this tree, on macOS and in a Linux container, and the one commit since then adds only its report and a section of this file.

Confirmed before the push:

- The tree is clean, and the branch does not exist on the remote yet.
- `git diff --exit-code 1f4546d HEAD -- tests/acceptance` exits 0: the frozen acceptance tests are unchanged. Against main the branch changes `tests/acceptance/Cargo.toml` and adds the ten files of `tests/acceptance/tests/cli/`, and nothing else under `tests/acceptance/`.
- Outside `tests/acceptance/`, `tasks/` and `docs/` the branch changes only files of `crates/pero-api/src/` (`cli.rs` removed; `cli/mod.rs`, `cli/text.rs`, `cli/daemon.rs` and `tests/cli_commands.rs` added; `client.rs`, `lib.rs` and `tests.rs` changed) and one added line of `Cargo.lock`.
- The added lines of the diff against main hold no path of a home folder, no account name and no email address. The character `@` stands in two added lines, both a binding of a Rust pattern (`error @ …`).

The scratch of this step is under `target/publish-152/`, which git ignores: the body of the pull request and the log of the check on GitHub. Only `rm` removes them.
