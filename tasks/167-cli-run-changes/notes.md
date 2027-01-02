# 167-cli-run-changes: notes

## Publish

Publish, attempt 1, by a developer session whose only job is to publish. No code and no test was changed.

- The head before this section is 74897b8: code review 1 approved (ec90231), integration 1 approved (74897b8). The pushed head is the commit that adds this section.
- `git fetch origin`: `origin/main` is still b160ce5 and is an ancestor of the head, so nothing was merged and no check was run again. The green runs of the whole check on macOS and on Linux are the ones integration 1 records.
- The tree was clean before this section was written.
- The freeze holds: `git diff --exit-code 56d587e HEAD -- tests/acceptance` is empty.
- Against `origin/main` the branch changes ten files under `tests/acceptance/`: the nine added files of `tests/acceptance/tests/cli_run_changes/` (`arguments.rs`, `binary.rs`, `canned.rs`, `failures.rs`, `kit.rs`, `main.rs`, `rerun_stub.rs`, `resume_cancel_stub.rs`, `run_stub.rs`) and one added line, with no removed line, in `tests/acceptance/tests/cli/arguments.rs`.
- The added lines of the diff against `origin/main` were searched for a machine path, a user name and an e-mail. No added line holds a path under a home folder of macOS or of Linux, and none holds the account name. One added line holds an at sign, and it is Rust syntax, a binding in a `match` arm of the acceptance tests (`Err(error @ CliError::Output(_))`), not an address.
- No pull request was open in the repository before the push.
- No Pero home folder existed at the start.

## Development 1

Development, iteration 1, from `spec.md` and `test-cases.md` of design 2 and the frozen acceptance tests at 56d587e. The prototype of the designer, the probes of the reviewers and the stand-in of the acceptance test author (`target/design1-167/`, `target/design2-167/`, `target/dr1-167/`, `target/dr2-167/`, `target/acc-167/`) were not read. No file under `tests/acceptance/` was touched.

### What was built, file by file

- `crates/pero-api/src/cli/run_changes.rs` (new, 308 lines): everything of section 5 but `RunArgs` and `run`.
  - `ParamArgs { values }`, with `clap::Args` and `clap::FromArgMatches` written by hand as section 5.2 suggests: a private struct `Occurrences` with `#[derive(clap::Args)]` and the one field `#[arg(long = "param", value_name = "NAME=VALUE")] params: Vec<Param>` builds the option, and `ParamArgs` collects what it read. The two update functions replace the value with what the two reading functions return. `Occurrences` has an ordinary comment and no doc comment, so that only the line of the option is a help text.
  - `Param { name, value }` (`pub(crate)`), the one parsed `--param`, with a `FromStr` that splits at the first `=` and trims nothing, and its error `ParamError` (`pub(crate)`, `thiserror`): `NoEquals { argument }` with the reason of section 5.2, and `Name(ParamNameError)`, transparent, so its text is the text of the name error unchanged.
  - The repeated name: `clap::Error::new(ErrorKind::ArgumentConflict)` with `ContextKind::InvalidArg` and `ContextKind::PriorArg` both `--param <name>=<VALUE>`. The first name that stands a second time, in the order of the command line, is the one that is named. The error holds no value.
  - `value_of(kind: Option<ParamType>, text: String) -> ParamValue` (`pub(crate)`), the conversion of section 5.3, without an error, and the private `number_of`, which checks the first and the last character and then asks `serde_json::from_str::<serde_json::Number>`.
  - `typed(client, space, workflow, params)` (`pub(super)`): no request and an empty map for an empty `ParamArgs`; otherwise `workflow_show` through `ask`, and of the answer only `definition.params`.
  - `RerunArgs`, `ResumeArgs`, `CancelArgs` and `rerun`, `resume`, `cancel`, each one request through `ask`, `json_line` or the text of section 5.4, and `emit`.
- `crates/pero-api/src/cli/mod.rs`: the five places of WRK2 and no other, 11 added and 5 removed lines. `pub(crate) mod run_changes;` (the form that WRK2 allows, because the unit cases 39 and 40 name `Param`, `ParamError` and `value_of`); the `pub use` statement of the seven names; the two lines of the field `params`; the doc comment and the body of `run`, which now gets its map from `run_changes::typed`; and the `use` of `std::collections::BTreeMap` is gone.
- `crates/pero-api/src/tests/cli_run_changes.rs` (new): the unit cases 39 to 43, as seven tests. Case 39 is `the_conversion_gives_each_text_the_value_of_its_type_and_refuses_nothing` (38 texts, each for the four types and without a definition); case 40 is `one_param_is_split_at_its_first_equals_sign_and_nothing_is_trimmed`; case 41 is `param_args_collects_the_occurrences_and_refuses_a_name_that_stands_twice`; case 42 is three tests (`a_writer_that_fails_gives_the_output_error_of_every_command`, `every_command_writes_once_when_it_succeeds`, `a_command_that_fails_writes_nothing_and_sends_nothing_more`, the last one over the six situations, five kinds of failure of the cases 34 to 37, with and without `--json`); case 43 is `run_asks_the_definitions_first_and_stops_when_they_do_not_come`. The file has its own `Canned`, `Counting` and `Refusing`, because those of `tests/cli_commands.rs` are private to that file and WRK4 allows one line there.
- `crates/pero-api/src/tests.rs`: the line `mod cli_run_changes;` behind `mod cli_commands;`, and the line `params: crate::cli::ParamArgs::default(),` in the one `RunArgs` literal (2 added, 0 removed).
- `crates/pero-api/src/tests/cli_commands.rs`: the same one line in its one `RunArgs` literal (1 added, 0 removed).

No file of the crate `pero`, of `stub/`, of `server/`, of the contracts or of another crate changed; `Cargo.toml` and `Cargo.lock` are as they were; no dependency is new.

### Departures from the specification

None. Two places where the specification leaves a choice: the module is `pub(crate) mod run_changes;`, and the conversion function takes the type of the definition (`Option<ParamType>`) and the text, not the whole definition, so that it can read nothing else of it (CNV6). For whole numbers that fit no 64-bit type, case 39 asserts `is_f64()` and no text, as design review 1 advises.

### Acceptance test defects

None found. No acceptance test was changed.

### The runs

macOS (arm64, rustc 1.101.0, `--locked`, in the worktree; the output of each is under `target/dev1-167/`):

| Run | Result | Log |
| --- | --- | --- |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked`, alone and first | 1 passed, 46 filtered out | `01-case67.log` |
| `cargo test -p pero-acceptance --test cli_run_changes --locked`, three times | 43 passed, 0 failed, each time | `02-new-target-1.log`, `03-new-target-2.log`, `04-new-target-3.log` |
| `cargo test -p pero-acceptance --test cli --test cli_wire --test skeleton --locked` | 54, 27 and 42 passed | `05-frozen-targets.log` |
| `cargo test -p pero-api -p pero --locked` | `pero` 40 passed; `pero-api` 143 passed (136 and the seven new ones) | `06-unit.log` |
| `scripts/check.sh`, whole | exit code 0, last line `==> all checks passed` | `07-check.log` |

Every test passed at its first run; no product line changed after the first build.

Linux (one container, `pero-linux-dev1-167`; kernel 7.0.12-linuxkit aarch64, 12 processors, rustc 1.101.0; `docker run --rm --init` under an outer `timeout`, image `ubuntu:26.04`, the volumes `pero-linux-cargo` at `/cargo` and `pero-linux-target-137` at `/tgt` with the build in `/tgt/u167d`, `--tmpfs /t:exec,mode=1777` for the home and the temporary folders, the worktree read-only at `/src`, `target/dev1-167/linux/` for the two scripts and the log `run.log`). Root in the container only installed `ca-certificates`, `build-essential`, `procps`, `tzdata` and `curl`, made the user with the id 1001 and the folder `/tgt/u167d`, and started the rest as that user. Before it: no container was running, and `df -h /System/Volumes/Data` showed 87 GiB free.

| Run | Result |
| --- | --- |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked`, alone and first | 1 passed, 46 filtered out |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | clean, exit code 0 |
| `cargo test -p pero-acceptance --test cli_run_changes --locked` | 43 passed, 0 failed |
| `cargo test -p pero-api --locked` | 143 passed, 0 failed |
| `cargo clean` of `/tgt/u167d` | exit code 0, 8991 files, 3.5 GiB removed; the folder itself is gone |

The container ended with the exit code 0 and is gone.

`ls -d ~/.pero` at the start and at the end on the Mac, and for the user of the container before and after its tests: no such folder.

### What was not run

- The seeded faults 54 to 60 and 66 to 70: they are the code reviewer's.
- On Linux: the targets `cli`, `cli_wire` and `skeleton`, the unit tests of the crate `pero` (no file of it changed) and `scripts/check.sh` as a whole. The new target was run once there, and three times on the Mac.
- `pero rerun`, `pero resume` and `pero cancel` through the binary, which 172 wires, and anything against a `pero daemon` process.

### For the reviewer

- The first build in the worktree and the first build in the container each printed `Compiling` for every crate and finished in about 11 seconds. I did not look for the reason (a compiler cache is one explanation); the new target cannot compile without the product code, and the binary of the cases 61 to 65 is built by the harness from this tree, so the results do not rest on it.
- `ParamError::NoEquals` holds the whole argument. That argument has no `=`, so it holds no value of a parameter (reading case 49).

### Leftovers

Scratch files that only `rm` removes, all under the git-ignored folder `target/` of the task worktree:

- `target/dev1-167/`: the seven logs of the Mac, and `linux/` with `root.sh`, `user.sh` and `run.log`.

The build output of this session on the Mac is in the worktree's own `target`, which is not cleaned. In the Docker volume `pero-linux-target-137` nothing of this session is left.

### Slips and refused commands

No command was refused. One slip: the result lines of four logs (`03` to `06`) were searched with `grep` and not read with the Read tool; every other log was read with the Read tool.

## Acceptance tests

Step 2a, from `spec.md` and `test-cases.md` of design 2, approved by `design-review-2.md`. No implementation code of this task exists, and none was read. The prototype of the designer and the probes of the reviewer (`target/design1-167/`, `target/design2-167/`, `target/dr1-167/`, `target/dr2-167/`) were not read.

Before anything else the branch took main in with an ordinary merge: commit fe95e90, main at b160ce5, no conflict. The tests are the commit behind it, the one that holds this section.

### Files under `tests/acceptance/`

Added, the new target `cli_run_changes`:

- `tests/acceptance/tests/cli_run_changes/main.rs`
- `tests/acceptance/tests/cli_run_changes/kit.rs`
- `tests/acceptance/tests/cli_run_changes/arguments.rs`
- `tests/acceptance/tests/cli_run_changes/run_stub.rs`
- `tests/acceptance/tests/cli_run_changes/rerun_stub.rs`
- `tests/acceptance/tests/cli_run_changes/resume_cancel_stub.rs`
- `tests/acceptance/tests/cli_run_changes/canned.rs`
- `tests/acceptance/tests/cli_run_changes/failures.rs`
- `tests/acceptance/tests/cli_run_changes/binary.rs`

Changed, by the one line that D17 and section 7.1 of the specification rule:

- `tests/acceptance/tests/cli/arguments.rs`: `params: pero_api::cli::ParamArgs::default(),` in the `RunArgs` literal of case 5 of 152. `git diff --numstat` of the file shows `1 0`.

Nothing else under `tests/acceptance/` differs from main. `tests/acceptance/Cargo.toml` has no new line: Cargo finds the target by its folder, and the target needs no dependency that the crate does not have. The helpers of 152 are taken in unchanged, with `#[path = "../cli/support.rs"] #[allow(dead_code)] mod support;` in `main.rs`; nothing is copied. The names `pero_exe`, `get_program`, `get_envs` and `current_exe` stand in no file of the target (searched: no match).

Neither the new target nor the target `cli` compiles on the branch until the product code is there: `ParamArgs`, `RerunArgs`, `ResumeArgs`, `CancelArgs`, `rerun`, `resume`, `cancel` and the field `params` of `RunArgs` are the names of the specification, section 5.1, and are still to come (section 7.1).

### The tests, by case

43 tests, one for each acceptance case; the number of the case is in the name.

`arguments.rs` (parse only, nothing is served):

| Case | Test |
| --- | --- |
| 1 | `arguments::case_01_run_takes_its_two_names_the_flag_json_and_any_number_of_params` |
| 2 | `arguments::case_02_an_argument_of_param_without_an_equals_sign_is_refused_with_its_reason` |
| 3 | `arguments::case_03_a_name_that_is_no_parameter_name_is_refused_with_the_error_of_the_name` |
| 4 | `arguments::case_04_a_name_that_is_given_twice_is_refused_after_what_clap_refuses_itself` |
| 5 | `arguments::case_05_the_other_command_lines_that_run_refuses` |
| 6 | `arguments::case_06_rerun_takes_three_names_the_option_from_and_the_flag_json` |
| 7 | `arguments::case_07_the_command_lines_that_rerun_refuses` |
| 8 | `arguments::case_08_resume_and_cancel_take_three_names_and_the_flag_json` |
| 9 | `arguments::case_09_the_command_lines_that_resume_and_cancel_refuse` |
| 10 | `arguments::case_10_the_help_of_each_type_has_its_usage_and_the_line_of_every_argument` |

`run_stub.rs`, `rerun_stub.rs`, `resume_cancel_stub.rs` (the function in the test process, against the stub engine):

| Case | Test |
| --- | --- |
| 11 | `run_stub::case_11_run_with_four_params_starts_a_run_with_the_typed_values` |
| 12 | `run_stub::case_12_run_with_json_and_a_param_prints_the_answer_on_one_line` |
| 13 | `run_stub::case_13_run_without_a_param_starts_a_run_with_the_defaults` |
| 14 | `run_stub::case_14_an_empty_value_is_sent_as_the_empty_text` |
| 15 | `run_stub::case_15_the_daemon_judges_a_value_and_a_name_and_the_command_fails_with_its_message` |
| 16 | `run_stub::case_16_the_other_errors_of_a_start_are_the_messages_of_the_daemon` |
| 17 | `run_stub::case_17_a_start_that_finds_no_free_run_id_fails_with_internal` |
| 18 | `rerun_stub::case_18_rerun_starts_a_new_run_from_the_step_and_prints_its_run_id` |
| 19 | `rerun_stub::case_19_rerun_with_json_prints_the_answer_on_one_line` |
| 20 | `rerun_stub::case_20_the_errors_of_a_rerun_are_the_messages_of_the_daemon` |
| 21 | `rerun_stub::case_21_a_rerun_that_finds_no_free_run_id_fails_with_internal` |
| 22 | `resume_cancel_stub::case_22_resume_says_that_it_was_requested_and_the_daemon_records_who_asked` |
| 23 | `resume_cancel_stub::case_23_resume_with_json_prints_the_answer_on_one_line` |
| 24 | `resume_cancel_stub::case_24_cancel_says_that_it_was_requested_and_a_second_cancel_succeeds_too` |
| 25 | `resume_cancel_stub::case_25_cancel_with_json_prints_the_answer_on_one_line` |
| 26 | `resume_cancel_stub::case_26_the_errors_of_a_resume_and_of_a_cancel_are_the_messages_of_the_daemon` |
| 27 | `resume_cancel_stub::case_27_a_reader_and_an_unknown_caller_are_refused_a_resume_and_a_cancel` |

`canned.rs` and `failures.rs` (the function in the test process, against canned answers, and on a socket that nobody serves):

| Case | Test |
| --- | --- |
| 28 | `canned::case_28_run_without_a_param_sends_the_one_start_request_of_152` |
| 29 | `canned::case_29_run_with_params_asks_the_definitions_and_sends_each_value_in_its_type` |
| 30 | `canned::case_30_the_rows_of_the_conversion` (the 41 rows) |
| 31 | `canned::case_31_the_type_of_a_param_is_the_one_of_the_definition` |
| 32 | `canned::case_32_rerun_resume_and_cancel_send_one_request_and_name_the_run_of_the_answer` |
| 33 | `canned::case_33_the_output_with_json_is_the_answer_and_no_output_holds_a_value_of_a_param` |
| 34 | `failures::case_34_an_error_of_the_daemon_fails_the_command_with_its_message_and_ends_it` |
| 35 | `failures::case_35_unknown_command_and_bad_request_from_another_version_say_so` |
| 36 | `failures::case_36_unknown_command_and_bad_request_from_this_version_are_the_error_itself` |
| 37 | `failures::case_37_an_answer_that_does_not_read_is_checked_against_the_version_of_the_daemon` |
| 38 | `failures::case_38_without_a_daemon_every_command_fails_with_a_line_that_names_the_socket` |

`binary.rs` (the binary through `Sandbox::pero`, only the command `run`, the stub served by the test process):

| Case | Test |
| --- | --- |
| 61 | `binary::case_61_run_with_two_params_starts_a_run_with_the_typed_values` |
| 62 | `binary::case_62_a_param_given_twice_is_a_wrong_usage_with_the_usage_of_run_and_no_value` |
| 63 | `binary::case_63_an_argument_of_param_without_an_equals_sign_is_a_wrong_usage_with_its_reason` |
| 64 | `binary::case_64_a_value_that_the_daemon_refuses_is_one_line_with_its_message_and_the_code_1` |
| 65 | `binary::case_65_the_help_of_run_has_the_line_of_param_behind_the_line_of_json` |

`kit.rs` holds what `test-cases.md` names as new in this target: the texts `EXPORT`, `FILE`, `SHOW`, `REFUSED`, `STRANGE`, `R`, `R_ODD`, `W`, `W_ODD` and `USAGE_RUN`, character for character as the document writes them; the run ids; the seeds `DEMO`, `RUNS`, `NOBODY` and `FULL`; the bodies `ADDR`, `RERUN` and `START`; `R_ASKED`; `listed`, `shown`, `api`; “refused as `K`” and `T(e)`. The failures of the cases 34 to 38 print the situation and the code of the row they are in, so that a failing row is named in the output of the test.

### How the tests were proved

The tests cannot compile on the branch, so they ran against a stand-in of the product change, written from the specification alone, in a scratch copy of the tree under `target/acc-167/copy/` (the tree of fe95e90, unpacked from an archive), with a build folder of its own. Nothing of it is committed. The stand-in is one file beside `cli/mod.rs` with the four types and the four bodies, the field `params` in `RunArgs`, and the one line in each `RunArgs` literal of the unit tests of `pero-api`. A number turns a seeded fault on: the environment variable of the test process for the cases that call a function, and a constant that is compiled in for the cases that start the binary, because `Sandbox::command` clears the environment. A fault of the grammar is an edit of the stand-in.

One more target existed in the scratch copy only: it asserted that the body `W` of `kit.rs` is, byte for byte, what the stub answers to `workflow_show` with `SHOW` for `DEMO(AccessLevel::Member)`, as `test-cases.md` says of it, that `R` is written back as it is read, and that `EXPORT` is the `yaml` of `W`. Both of its tests passed.

**macOS** (rustc 1.101.0, `--offline`, in the scratch copy):

- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first: 1 passed.
- `cargo test -p pero-acceptance --test cli_run_changes`: 43 passed, 0 failed, no warning. Run again after the last fault was taken out: 43 passed.
- The frozen targets with the one added line, before the faults and after them: `cli` 54 passed, `cli_wire` 27 passed, `skeleton` 42 passed.
- The unit tests of `pero`, unchanged: 40 passed. The unit tests of `pero-api` with the two literals extended: 136 passed.
- `cargo clippy -p pero-acceptance --all-targets -- -D warnings` in the scratch copy: clean.
- In the worktree: `cargo fmt --all --check` is clean; `git diff --numstat -- tests/acceptance` shows the one line `1 0 tests/acceptance/tests/cli/arguments.rs`; `git status` shows that file and the new folder and nothing else.
- The new target and `arguments.rs` of `cli` in the scratch copy were compared with those of the worktree after the last change: no difference.

**Linux** (one container, `pero-linux-acc-167`; kernel 7.0.12-linuxkit aarch64, 12 processors, rustc 1.101.0; builds and tests as the ordinary user with uid 1001, `--locked --offline`):

- Before it: no container existed, `df -h /System/Volumes/Data` showed 93 GiB free.
- The form: `docker run --rm --init` under an outer `timeout`, image `ubuntu:26.04`, the volumes `pero-linux-cargo` at `/cargo` and `pero-linux-target-137` at `/tgt` with the build in `/tgt/u167a/t`, `--tmpfs /t:exec,mode=1777` for the home and the temporary folders, the scratch copy read-only at `/src`, `target/acc-167/linux/` for the two scripts and the output. None of `--privileged`, host network, `--cap-add`, `--security-opt`, `mount`, `unshare`; no new volume. Root in the container only installed `ca-certificates`, `build-essential`, `procps`, `tzdata` and `curl`, made the user and the folder `/tgt/u167a`, and started the rest as that user.
- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first: 1 passed, 46 filtered out.
- `cargo test -p pero-acceptance --test cli_run_changes`: 43 passed, 0 failed.
- `cargo test -p pero-acceptance --test cli --test cli_wire --test skeleton`: 54, 27 and 42 passed.
- `cargo test -p pero`: 40 passed.
- `cargo clean` of `/tgt/u167a/t`: exit code 0, 8312 files, 3.3 GiB removed. The container ended with exit code 0 and is gone.

`ls -d ~/.pero` at the start and at the end: no such folder.

### The seeded faults

Each in the scratch copy only, one at a time, each taken out again. The gross fault came first. The faults 100 and 54 to 57 ran the whole target. After them a fault of a function ran against the cases that call a function (11 to 38); the cases 1 to 10 only parse and the cases 61 to 65 do not see the environment, so they were left out of those runs. The faults 66 and 130 to 135, which change what `--param` accepts, ran against the cases 1 to 10 only. The numbers 54 to 60 and 66 to 70 are those of `test-cases.md`; the others are mine.

| # | The fault | Cases that failed |
| --- | --- | --- |
| 100 | Gross: each of the four functions returns `Ok`, sends nothing and writes nothing | all of 11 to 38; compiled in: 61, 64 |
| 54 | The conversion sends every value as a text | 11, 12, 16, 17, 29, 30, 31, 34, 35, 36, 37; compiled in: 61 |
| 55 | A name that is given twice is accepted | 4; compiled in: 62 |
| 56 | `run_start` is sent although `workflow_show` failed | 34, 35, 36, 37 |
| 57 | `resume` and `cancel` write the run id of their arguments | 32, 33 |
| 58 | The text of a number is trimmed before it is read | 15, 30 |
| 59 | `rerun` sends its request without the check of the version | 35, 36, 37 |
| 60 | `run` asks `workflow_show` also without `--param` | 28, 33, 34, 35, 36, 37 |
| 66 | The name of a parameter is trimmed before it is checked | 3 |
| 67 | The text of a `bool` is trimmed before it is compared | 30 |
| 68 | The text of a `choice` is trimmed before it is sent | 30 |
| 69 | `cancel` sends `run_cancel` a second time when the answer has `cancel_requested` true | 32 |
| 70 | The field `params` of `RunArgs` is declared in front of `output` | 10, 65 |
| 101 | `run` ignores its parameters | 11, 12, 14, 15, 29, 30, 31, 33, 34, 35, 36, 37 |
| 102 | `rerun` writes the run id of its arguments | 18, 32, 33 |
| 103 | `resume` writes another sentence, with the status of the answer | 22, 32, 33 |
| 104 | `rerun`, `resume` and `cancel` ignore `--json` | 19, 23, 25, 32, 33 |
| 105 | A number is read through a float and written back | 11, 30, 31, 34, 35, 36, 37 |
| 106 | The first and the last character of a number are not checked | 15, 30 |
| 107 | `true` and `false` are read in any case of letters | 15, 30 |
| 108 | The type is taken from the `yaml` of the answer | 31 |
| 109 | A value that equals the default is left out of the request | 29, 30 |
| 110 | The text is written with two writes | 11, 12, 13, 14, 18, 19, 22, 23, 24, 25, 28, 29, 30, 32, 33 |
| 111 | A failing command writes a line to its writer | 15, 16, 17, 20, 21, 26, 27, 34, 35, 36, 37, 38 |
| 112 | None of the four functions checks the version | 35, 36, 37 |
| 115 | An `internal` of the daemon is a success | 17, 21, 34 |
| 117 | `resume` sends `run_cancel` | 22, 26, 27, 32, 33, 34, 35, 36, 37 |
| 118 | `cancel` sends `run_resume` | 24, 25, 26, 27, 32, 33, 34, 35, 36, 37 |
| 119 | A socket that nobody serves is a success | 38 |
| 120 | `run` without `--param` asks the definitions and sends the defaults | 13, 28, 33, 34, 35, 36, 37 |
| 121 | An empty value is left out of the request | 14, 15, 30 |
| 122 | The CLI itself refuses a text that is no number | 15, 30; compiled in: 64 |
| 125 | An error of the daemon is returned as `CliError::Unreadable` | 15, 16, 17, 20, 21, 26, 27, 34, 36 |
| 130 | An argument without `=` is accepted, with an empty value | 2, 4; compiled in: 63 |
| 131 | The argument is split at its last `=` | 1 |
| 132 | The value is trimmed when the argument is read | 1 |
| 133 | The error of a repeated name is built with `clap::Error::raw` | 4; compiled in: 62 |
| 134 | A repeated name is refused only when the two are neighbours | 4 |
| 135 | A repeated name with the same value is accepted | 4 |
| 136 | `cancel` writes another sentence | 24, 32, 33 |
| G71 | `--param` also has the short form `-p` | 5 |
| G72 | `--from` of `RerunArgs` has a default | 7, 10 |
| G73 | `RerunArgs` declares the workflow in front of the space | 6, 10 |
| G74 | `ResumeArgs` declares the workflow in front of the space | 8, 10 |
| G75 | `CancelArgs` takes the word `latest` as a run id | 9 |

Every fault of `test-cases.md` failed the cases that its table names there, and with 54, 56, 59 and 60 some more. After the last fault the stand-in was back in its first form and the whole target passed again, on macOS and then on Linux.

### Survivors

None: each of the 43 tests failed under at least one fault other than the gross one, and each fault failed at least one test. So no unit test is asked of the developer beyond the unit cases 39 to 43.

What the runs showed, and what is as the case texts want it: case 23 passes when `resume` sends `run_cancel` (117), because it compares only the run id of the answer; the cases 22, 26, 27 and 32 to 37 fail then. The cases 22 to 25 pass when `resume` and `cancel` write the run id of their arguments (57), because the stub answers with that run id; the cases 32 and 33 fail then. Case 13 passes when `run` asks `workflow_show` without need (60), because the stub shows the same run; the cases 28 and 33 fail then.

### Beyond the case texts

Nothing: no test asserts about the product more than the text of its case and the conventions of `test-cases.md` say. Each comparison was held against the case text once more after the runs.

What a test asserts about its own values, and not about the product, so that a slip of the test cannot pass for a result: the 41 rows of case 30 are counted; the ten texts of case 33 are counted; `R` holds `"cancel_requested":false` exactly once before `R_ASKED` is made from it (case 32); the reason of case 2 for `limit` is the literal of the case; the two arguments of case 3 with a space are eight characters each, as the case says; the text of the `serde_json` cause is not empty before its occurrences are counted (case 37, row ii). In case 33 `assert_safe_lines(text, 1)` runs on the five texts with `--json` for `R` as well as for `R_ODD`; for `R` it follows from the equality with the body, which the case asks for.

### What nobody has verified

- The tests never ran against product code, only against my stand-in. A name or a signature that the stand-in and the tests share by mistake would show only when the developer builds.
- `scripts/check.sh` was not run: the branch does not compile until development.
- The faults 66 and 130 to 135 ran against the cases 1 to 10 only, and 130 and 133 also as the compiled runs of the cases 61 to 65 that the table names. What they do to the cases 11 to 38, which parse their arguments too, was not looked at.
- With a fault compiled in, only the cases 61 to 65 ran.

### Leftovers

Scratch files that only `rm` removes, all under the git-ignored folder `target/` of the task worktree:

- `target/acc-167/head-fe95e90.tar`
- `target/acc-167/copy/`
- `target/acc-167/logs/`
- `target/acc-167/linux/`

The build folder `target/acc-167/build/` is gone: `cargo clean` removed 34233 files, 3.6 GiB. In the Docker volume `pero-linux-target-137` the empty folder `u167a` is left.

### Slips and refused commands

No command was refused. Slips: three times a log was searched or counted with `grep` and not read with the Read tool (the first log of the frozen targets, the log of the unit tests, and the line count of one log of the container); every later log was read with the Read tool.

## Design 2

After design review 1 (`design-review-1.md`, changes requested: one P1 and four P3). Before any edit the branch took main in with an ordinary merge (commit c91d567, main at a2f0d1e). Nothing that the design says about `crates/pero-api/src/lib.rs` or `src/tests.rs` was stale after it: `tests.rs` has one more `mod` line, `mod mcp;`, and the place of `mod cli_run_changes;` behind `mod cli_commands;` is as before; `lib.rs` is not touched by this task.

Rewritten: `spec.md`, `test-cases.md`, and the section `## 167-cli-run-changes` of `docs/open-questions.md`. Three markers that begin “(Text of 167:” were placed in `tasks/152-cli/spec.md` (behind the code of section 5.1, and at RN1) and in `tasks/152-cli/test-cases.md` (case 5).

### Every finding, and where it is answered

| Finding of design review 1 | Answered in |
| --- | --- |
| P1-1, point 1: one arguments type and one function for `pero run`; `RunArgs` gains `params` behind `output`; no `StartArgs`, no `start` | Specification: D1, sections 1, 2, 4 and 5.1, ARG1, RUN1 to RUN5. Test cases: 1 to 5, 10 to 17 and 28 to 38 name `RunArgs` and `run` |
| P1-1, point 2: one added line in the frozen file of 152, written by the acceptance test author in step 2a | Specification: D17 and section 7.1, with the line, who writes it and when, the checks and the freeze record; section 9. Test cases: 52 |
| P1-1, point 3: the crate `pero` needs no change, `pero run --param` is in the binary from the merge on, and process cases hold it | Specification: sections 1 and 5.7, D14, BIN1 to BIN5, section 7. Test cases: 61 to 65, through `Sandbox::pero` |
| P1-1, point 4: the statements and cases that named the second pair | D1; sections 1, 2, 5.1 and 5.7; ARG1; RUN1; RUN5 (what stays of 152); WRK2 with reading case 44 (the five places of `cli/mod.rs`); WRK3 with the cases 51 and 52; case 28 (one call); fault 60; section 9; A1 in the specification and in `docs/open-questions.md`; entry 6 of section 13 |
| P1-1, point 5: what section 9 gains | Section 9 and WRK4: the one line in each of the two `RunArgs` literals of the unit tests for the developer, the one line of `arguments.rs` for the acceptance test author, the markers for the designer. Test cases: 44 and 51 |
| P1-1, point 6: the markers in the documents of 152 | D18; placed in `tasks/152-cli/spec.md` and `tasks/152-cli/test-cases.md` with this iteration |
| P3-1: no case fails when the name of a parameter is trimmed | Taken in. PAR1 and PAR3; case 3 has the two names with a space; fault 66 |
| P3-2: no case fails when the text of a boolean or of a choice is trimmed | Taken in. CNV2 and CNV3; case 30 has three more rows, 41 in all; faults 67 and 68 |
| P3-3: a cancel that sends a second request is seen by no acceptance case | Taken in. Case 32 has a second part with the body `R_ASKED` and the requests compared; fault 69 |
| P3-4: the help line of `--param` is 159 characters | Taken in. The line is now `Give a parameter a value, once for each parameter. Not for a secret: the process list shows it`, 94 characters: sections 5.2 and 5.6, D12, SEC3, A10, the cases 10 and 65 |
| Rulings 1 and 3: the two requests and `--from` are confirmed | The reasons of the review are in D3, D6 and D7, in A5 and A6, and in `docs/open-questions.md` |
| The rows for the board | Section 11 holds the eight final paragraphs of the review as they stand, the row of 167 among them |
| For the person | Section 13 keeps its six entries; entry 6 now says that the review ruled one type and that the person can overrule it. The same in `docs/open-questions.md` |

Nothing of the review was left out.

Numbers: nothing was renumbered. New are the decisions D17 and D18, the statements BIN1 to BIN5 and WRK4, the acceptance cases 61 to 65 and the seeded faults 66 to 70. Fault 70, the two fields of `RunArgs` in the other order, is an addition of this iteration beyond the review.

### What was run

A prototype of the one-type form in a scratch copy of the branch under `target/design2-167/`, with a build folder of its own, `--locked --offline`, on macOS, never committed: the product file, the five places of `cli/mod.rs`, the one line in each of the three `RunArgs` literals, and a target of the acceptance crate that takes `tests/acceptance/tests/cli/support.rs` in with `#[path]`.

1. `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone, first: passed.
2. The prototype target, 36 tests, all passed: what design 1 ran, now through `RunArgs` and `run`, and with it the two names with a space (case 3), the 41 rows of case 30, the second part of case 32, the help with the new line of `--param` behind the line of `--json`, and the five process cases through `Sandbox::pero` with the texts of the cases 61 to 65.
3. The frozen targets with the prototype in place: `cli` with the one added line, 54 passed; `cli_wire`, 27 passed; `skeleton`, 42 passed.
4. The unit tests of the crate `pero`, unchanged: 40 passed. The unit tests of `pero-api` with the two literals extended: 136 passed.
5. `cargo clippy -p pero-api -p pero --all-targets -- -D warnings`: clean. `cargo fmt -p pero-api -p pero -- --check`: clean. `rustfmt --check` of `arguments.rs` with the added line: clean.
6. The differences of the prototype: `cli/mod.rs`, 10 added and 5 removed lines; `tests/acceptance/tests/cli/arguments.rs`, 1 added line.
7. Six seeded faults, one run each, each taken out again: 66, 67, 68 and 69 fail only what this iteration added; 70 fails the cases 10 and 65; 60 fails the cases 28, 33, 34 and 37, and the frozen case 51 of 152.

### What was only read

`design-review-1.md`, whole; `crates/pero-api/src/cli/mod.rs`; `crates/pero/src/main.rs` and the places of its tests that name `Commands::Run`; `tests/acceptance/tests/cli/run.rs` and `tests/acceptance/src/exe.rs`, for how a case starts the binary; the three `RunArgs` literals; the places of `tasks/152-cli/spec.md` and `test-cases.md` that got a marker, and the markers of 159 as the model. The scratch folder of the reviewer, `target/dr1-167/`, was not read.

### What nobody has verified

- Nothing ran on Linux in the designer’s sessions, in this iteration or the first. Design review 1 reports its own runs of the one-type form on Linux.
- No case was run as the acceptance test author will write it.
- The unit cases 39 to 43 and the seeded faults 54 to 59 were not run in this iteration.
- `pero rerun`, `pero resume` and `pero cancel` did not run through the binary, and nothing ran against a `pero daemon` process.
- `scripts/check.sh` was not run on the prototype as a whole.

### Left on disk

Scratch files that only `rm` removes, all under the git-ignored folder `target/` of the task worktree, beside those of design 1:

- `target/design2-167/head.tar`
- `target/design2-167/copy/`
- `target/design2-167/out/`
- `target/design2-167/build/`, emptied with `cargo clean`

### Slips and refused commands

No command was refused. One slip: section 11 of `spec.md` was filled by a short script that copied the eight paragraphs out of `design-review-1.md`, and not with the file tools, which the rules of the session ask for. The result was read back and is the text of the review, character for character; every other edit of this iteration was made with the file tools.

## Design 1

What follows describes the two-type form of design iteration 1, which design 2 replaced.

Written: `spec.md`, `test-cases.md`, and the section `## 167-cli-run-changes` of `docs/open-questions.md`, which stands behind the section of 166.

### The design in short

- Four commands as arguments types and functions of `pero_api::cli`, in one new file, `crates/pero-api/src/cli/run_changes.rs`: `StartArgs` and `start` for `pero run` with `--param`, `RerunArgs` and `rerun`, `ResumeArgs` and `resume`, `CancelArgs` and `cancel`. `cli/mod.rs` gets a `mod` line and one `pub use` statement and nothing else.
- `RunArgs` and `run` of 152 stay as they are, because case 5 of 152 builds `RunArgs` as a literal. 172 changes the variant `Run` of the binary to `StartArgs` and `start`.
- A run is named by `SPACE WORKFLOW RUN_ID`; `pero rerun` needs `--from STEP`.
- `--param NAME=VALUE`, once for each parameter. The CLI refuses an argument without `=`, a name that is no parameter name and a name that is given twice, each as a wrong usage. Everything else is judged by the daemon.
- With a parameter `pero run` asks `workflow_show` first and sends each value in the type that the definition names; a text that is no value of that type is sent as a text, and the daemon answers `invalid`.
- No new variant of `CliError`, no new exit code, no new dependency, no split.

### What was run

A prototype in a scratch copy of the tree under `target/design1-167/`, with a build folder of its own, `--locked --offline`, on macOS, never committed: the product file, the two additions to `cli/mod.rs`, and a target of the acceptance crate that takes `tests/acceptance/tests/cli/support.rs` in with `#[path]`.

1. `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone, first: passed.
2. The prototype target, 29 tests, all passed. They cover: every accepted and every refused command line of the cases 1 to 9 with its kind and its text; the help of the four types, and of a command with the four as subcommands, with the usages of section 5.6 of the specification; the error of a repeated parameter with the usage that `parse` of the binary adds; an error built with `clap::Error::raw`, which is shown with the usage of the top-level command; the conversion for 42 texts and the four types; every case against the stub engine (the cases 11 to 27), with the seeds of `test-cases.md` as they are written there; the requests and the output through canned answers (the cases 28 to 33), with the four literal bodies of `test-cases.md`; the nine error codes, the two codes of another version and an answer that does not read, each for the six situations (the cases 34 to 37); and a socket that nobody serves (case 38).
3. The frozen target `cli` of 152 with the prototype in place: 54 tests passed.
4. `cargo clippy -p pero-api --all-targets -- -D warnings` with the prototype in place: clean.
5. `cargo fmt -p pero-api -- --check`: a difference inside the scratch product file only; none in `cli/mod.rs`, so the formatter leaves the two additions where WRK2 puts them.

### What nobody has verified

- Nothing ran on Linux.
- The prototype checked every acceptance case in substance, in tests of its own shape; no case was run as the acceptance test author will write it.
- The unit cases 39 to 43 and the seeded faults 54 to 60 were not run.
- Nothing ran through the binary or against a `pero daemon` process.
- `scripts/check.sh` was not run on the prototype as a whole.

### Left on disk

Scratch files that only `rm` removes, all under the git-ignored folder `target/` of the task worktree:

- `target/design1-167/head.tar`
- `target/design1-167/copy/`
- `target/design1-167/out/`
- `target/design1-167/build/`, emptied with `cargo clean`

### Slips and refused commands

None. No command was refused.
