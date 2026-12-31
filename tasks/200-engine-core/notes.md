# 200-engine-core: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, and the section `## 200-engine-core` of `docs/open-questions.md`. No file under `crates/` or `tests/` of the worktree was changed.

### What the design started from

- The branch was created from main `666bd27`. 024 and 137 were merged into main while the design was written (`3499369`, `12fe303`); the worktree was not updated. Their documents were read in the main checkout, read-only. The next role merges main first.
- `Attempt::log_stop` is not in the contracts of this branch. The specification is written against the type as 024 states it.

### The prototype

A scratch copy of the workspace was made under `target/design1-200/ws/` (`crates/`, `tests/`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `clippy.toml`). In it, only `crates/pero-engine` was changed: its `Cargo.toml`, `src/lib.rs` (the interface of section 4 with a simple run loop) and `tests/proto.rs` (one test). The crate `pero` of the copy was not changed, and no `pero` binary was built or started.

| Command, in the scratch copy | Result |
| --- | --- |
| `df -h /System/Volumes/Data` | 146 GiB free |
| `cargo test -p pero-engine`, twice | 1 test passed each time, in 0.01 s after the build |
| `cargo clippy -p pero-engine --all-targets -- -D warnings`, first | Failed: `result_large_err` for two error types of 192 and 136 bytes, and `clone_on_copy` |
| The same, after every cause was boxed | The library is clean; what is left are `unwrap` and `assert_eq!` with a literal in the scratch test file |
| `cargo clean` | 4 318 files, 708.6 MiB removed |

What the test showed: a run of four steps is driven on one thread, under `#[tokio::test(flavor = "local")]`, with `spawn_local`, `spawn_blocking` for the lookup, a `ManualClock`, a stand-in launcher, a real `FileStore`, a configuration and spaces built from an `Environment`, and a test `SecretProvider`. The run id is `2026-12-25T03-00-00Z_0007` for the entropy 7; two ready steps start in the order of the file; the secret is in the launch and not in the step state nor in the `Debug` text; a failed step gives two `not_run` steps and the run `failed`; the marker is gone. `impl StepLauncher for pero_wrapper::Launcher` compiles.

The first linter run is the reason for decision D20: the causes in the error types are boxed.

### Not run

- No `cargo test --workspace`, no acceptance target, no `scripts/check.sh`.
- No `pero` binary and no wrapper; nothing was signalled.
- Nothing on Linux; no container was started.
- Not prototyped: a gate with pending requests, a store that fails a write, the harness functions `within` and `poll_until`, the engine with a real wrapper, `base_environment`, `param_text`, `StartRunError::ParamNul`, `RunError::Stuck`, the two `DETAIL_` constants, and `Attempt::log_stop`. `spec.md`, section 15 lists them as unverified.

### Checks of the session

- `ls -d ~/.pero` at the start and at the end: it does not exist.
- `pgrep -fl "pero wrapper"` at the end: nothing.

### For the design reviewer

- `spec.md`, Q1: in `engine_core_real` the product code of the engine awaits `StartedStep::wait` in the test process, under the watchdog `within`. 120 X10 names `wait_wrapper` as the one place that awaits it.
- `spec.md`, H1: `within` and `poll_until` are a second place of the harness that uses real time, as a watchdog and as the pause between two polls.
- The split: cancel becomes `204-engine-cancel`, after 203.

## Design, iteration 2

Written after `design-review-1.md` (“changes requested”: 2 findings of level P2, 12 of level P3). Changed: `spec.md`, `test-cases.md`, and the section `## 200-engine-core` of `docs/open-questions.md`. No file under `crates/` or `tests/` of the worktree was changed. The branch was not merged with main and not rebased; main (`40cd2fb`, with 024, 137 and 117) was read through `git show main:…` and `git grep … main` in the worktree.

### What the main session ruled, and where it is

- Finding 2 is closed in way 1: `032-contracts-run-source-root` is a board task, and this task depends on it from step 2a on. `spec.md`, section 11.2, is the one place that says what 200 needs of 032, as a note for its designer.
- The split of cancel is taken: `204-engine-cancel` is a row, and 304 depends on it. Section 7 stays as the decisions for 204.
- K1 stays a limit, made safe by the rule RC1 of section 6 and not by a change of the wrapper.
- The readings U6 and U7 are allowed, under Q1 to Q7 and H5 to H7.

### The interface

Section 4 of the specification stands as design review 1 read it, with **one addition: the variant `StepStartError::NoTimeout { step: StepKey }`** (finding 14). No signature, no trait and no other type changed.

### How each finding was resolved

| # | Level | Resolved by |
| --- | --- | --- |
| 1 | P2 | Case 16 uses the new workflow LIMITS: `a` with `timeout: 5m, grace: 10s`, `b` with neither, so `b` shows 60 s from `defaults` and the default grace of 60 s. Case 72 has no `grace`. Every workflow text of `test-cases.md` is now written out in full, and each was run through `check_bytes` of main `40cd2fb` (below); the text of case 4 fails as its case expects |
| 2 | P2 | Way 1. R5 writes `record.source_root` of the copy that R2 read into the member `source_root` of 032; R11 and W2 read it from the run's own document; the run task holds it in no other place (D16, Y6, reading case 98). The wording fits the run context and the run state; section 11.2 states what 200 needs and why it prefers the context. Cases 35, 37, 51 and the new case 96 read the member; case 36 shows the absent member. Section 12, A7 and the entry in `docs/open-questions.md` are rewritten |
| 3 | P3 | Taken. K1 is an accepted limit with the rule RC1 (section 6): an open attempt without a process and without a result is lost only after its timeout, its grace and `LOG_DRAIN` have passed on the clock of the daemon that found it, counted from that daemon's start. It binds 203 and 212. D25 and K1 say that no launcher in two phases is left open, and what it would cost. A20 puts the choice before the person |
| 4 | P3 | Taken. Case 58 asserts nothing about the run permit. G4 says that the drop for a run that needs attention is what the code does and no statement. The question is A18 in `spec.md` and in `docs/open-questions.md`, for the person, with the cautious answer as the assumption; 203 and 211 build it |
| 5 | P3 | Taken. Section 8 opens with four rules for 201 to 204 and 211: a new collaborator is a new type parameter with a default and a `with_…` method; a seam gets only methods with a body; members and constructors may be added to the private types; an error enum may get a variant, and the frozen tests match none exhaustively (4.6, `test-cases.md`, “Kinds”). Not compiled (U8) |
| 6 | P3 | Taken in section 8, “211” and “304”, and as D24: R9 is the seam for a run that must be skipped; the caller binds what it reserved to `run_ref()` before its next `await`, and reads `max_runs` and `on_overlap` from a reading of its own. The method of `Gate` that may refuse was weighed and not taken; the reasons are there, and rule 2 lets 211 add it with a body |
| 7 | P3 | Taken. (a) Q7: never interrupt a running `engine_core_real` binary, a time limit of ten minutes at least, leftovers first after a cut-off run; the command cases 86 to 88 say the same. (b) H5: `within.rs` uses `WATCHDOG` and `POLL_PAUSE` of `wait.rs`, and no file of the two targets carries an `allow` of the lint. (c) H6: the four stale texts with their wording today and after; the acceptance test author corrects exactly these. H7 lists everything the author may add or change under `tests/acceptance/` |
| 8 | P3 | Taken, both ways at once: case 72 leaves the grace at its default of 60 s, and it asserts the reason `timeout` and the signal that the result names, 15 or 9 (Q4) |
| 9 | P3 | Taken. New acceptance cases: 91 (A8 after a failed check of A2), 92 (A8 after a refused launch), 93 (a broken run drops its pending requests and asks nothing more), 94 (an attempt that fails after needs attention marks what needs it), 95 (`StartRunError::ReadWorkflow`). Cases 13, 60 and 61 use the recording gate in its new mode “at once”, so that “the gate was not asked” can fail. The crash table of section 6 has the row for a daemon that died between the lost step and `needs_attention` |
| 10 | P3 | Taken. F4 names the two processes that can outlive the finished state for a moment and write nothing. E1 and A17 say that an attempt whose wait failed may be `lost` while its wrapper lives, and that `wrapper_is_alive` decides before 203 starts the step again and before 204 writes `cancelled` (C8) |
| 11 | P3 | Taken. Section 8, “223”, names 223 as the task that adds the check of reserved secret names to the preflight with `is_reserved`; the note for the board is in `docs/open-questions.md` |
| 12 | P3 | Taken. Section 8, “203”: the output of a reused step is in the old run, and 203 makes it reachable under `$PERO_INPUTS_DIR/x/output`. A1 says so for the person, in `spec.md` and in `docs/open-questions.md` |
| 13 | P3 | Taken. C9 and C10 in section 7 are the note for 204: the request is recorded without waiting for a start sequence, and an adopted run with a recorded request is cancelled. K7 states the limit. C11: 201, 202 and 203 each say how a cancel meets the wait they add |
| 14 | P3 | Taken. (a) The first check of A2: a step whose settings give no timeout is a start failure, `StepStartError::NoTimeout` (D23, A19, unit case 97); the launcher adapter still passes on what it is given. (b) A7 and K5 say that a failed check leaves no `invocation` whichever check failed. (c) Section 10: `rt` and `sync` are needed, the developer may add `macros` for `select!`, and no other feature |

No P3 finding was passed on without a change of the design. What the findings leave to other tasks is written where those tasks will read it: section 7 for 204, section 8 for 201, 202, 203, 211, 223 and 304, and the entry “notes for the board” in `docs/open-questions.md` for the main session.

Also taken from the body of the review: A3 and A10 are marked for the person, with what a user sees (`1e3` arrives as `1000.0`; after a failed state write a run is driven by nobody until the daemon is restarted); 202 offers 222 the start of a command without a run; the board row of 203 should name the engine's side of the adoption; the cut to take if a code reviewer finds the task too large is `engine_core_real` with P1 to P3 and section 9.4 (section 11.1).

### What was run

A scratch copy of main `40cd2fb` under `target/design2-200/ws/`, made with `git archive main` of `crates`, `tests`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml` and `clippy.toml`. In it only `crates/pero-engine` was changed: its `Cargo.toml` (development dependencies on `pero-contracts`, `pero-workflow` and `serde_json`) and one test file, `tests/yaml200.rs`. The build compiled `pero-contracts` and `pero-workflow` only; no `pero` binary was built or started.

| Command | Result |
| --- | --- |
| `ls -d ~/.pero`, at the start and at the end | It does not exist |
| `df -h /System/Volumes/Data` | 145 GiB free |
| `cargo test -p pero-engine --test yaml200`, first run (`yaml-1.log`) | 5 passed |
| The same with two more tests (`yaml-2.log`) | 7 passed |
| `cargo clean` in the scratch copy | 1 682 files, 323.8 MiB removed |
| `pgrep -fl "pero wrapper"`, at the end | Nothing |

What the tests showed, against `check_bytes` and the types of main:

- Valid: ONE, PAR, CHAIN, DIAMOND, JOIN, FORK, PARAMS, SECRET, POOL, LIMITS, RESERVED, TEXT, WD with each of `nope`, `jobs/export`, `./scripts`, `locked/x` and `./s`, the second version of case 37, and the texts of the cases 66 to 72. Each command of 66 to 72 and of TEXT reads back as the command text that its case expects, character for character.
- `steps: []` fails with `fault 1 of 1: the workflow has no steps` (case 4).
- `defaults: {timeout: 1m, grace: 10s}`, the text of iteration 1, fails with `line 3, column 25: unknown field "grace": the fields here are timeout, retries`. That is finding 1.
- LIMITS gives `a` 300 s and 10 s, and `b` 60 s and 60 s (case 16).
- Numbers: `3` stays `3`, `2.5` stays `2.5`, `1000` stays `1000`, `1e3` and `1.0e3` become `1000.0`, `0.10` becomes `0.1`, both as a default in the YAML text and as a JSON value of a caller (A3, case 49).
- A workflow value without a timeout can be read with `serde_json`, and `step_settings` then gives no timeout and a grace of 60 s; `check_bytes` refuses the same workflow (unit case 97).

### Not run

- No `cargo test --workspace`, no acceptance target, no `scripts/check.sh`, no linter.
- No `pero` binary and no wrapper; nothing was signalled. Nothing on Linux; no container.
- Not prototyped in either iteration: a gate with pending requests, a store that fails a write, `within` and `poll_until`, the engine with a real wrapper, `Attempt::log_stop`, the member of 032 (it does not exist yet), `StepStartError::NoTimeout` with the first check of A2, and the four rules of section 8 for later tasks. `spec.md`, section 15, lists them.

### The cases by kind

| Kind | Cases | Count |
| --- | --- | --- |
| Acceptance, `engine_core` | 1 to 64, 91 to 96 | 70 |
| Acceptance, `engine_core_real` | 65 to 72 | 8 |
| Unit | 73 to 82, 97 | 11 |
| Reading | 83 to 85, 98 | 4 |
| Command | 86 to 90 | 5 |
| All | | 98 |

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` of iteration 2 (design review 2, approved). The code of `crates/pero-engine` was not read: on this branch the crate is empty.

### What the step started from

- Main `723da82` was merged into the branch first (merge commit `d7dca52`, no conflict). It brought 024, 032, 117, 137, 139, 034 and 005.
- 032 as merged is what this specification assumes (section 11.2): `RunContext::source_root` is an `Option<String>`, the last member of the run context, left out when absent and read as absent when missing; the format of the context did not change; `NewRun` and the store interface did not change; no API answer carries the member. It lies in the run context, the place that 200 preferred, so “the run's document” of the cases 37 and 96 is the run context, and the clause of case 96 that begins “If the member lies in the run state” does not arise.

### Files

Harness, exactly what `spec.md` H7 allows:

- `tests/acceptance/src/within.rs`, new: `within` and `poll_until` (H1, H5).
- `tests/acceptance/src/lib.rs`: the lines `mod within;` and `pub use within::{poll_until, within};`, and text 3 of H6.
- `tests/acceptance/src/wait.rs`: texts 1 and 2 of H6. `tests/acceptance/src/daemon.rs`: text 4 of H6. No line of code changed in either.
- `tests/acceptance/Cargo.toml`: `pero-engine` under `[dev-dependencies]`, and the feature `time` in the `tokio` entry under `[dependencies]` (H4).

The target `engine_core`, new, in `tests/acceptance/tests/engine_core/`: `main.rs`, `support.rs`, `creating.rs`, `one_run.rs`, `attempt_end.rs`, `start_failures.rs`, `environment.rs`, `log_stop.rs`, `gate.rs`, `broken.rs`.

The target `engine_core_real`, new, in `tests/acceptance/tests/engine_core_real/`: `main.rs`, `support.rs`, `commands.rs`, `timeout.rs`.

No existing test file of another task changed. `Cargo.lock` is not changed either: it is outside `tests/acceptance/`, and H7 does not name it. See “For the developer”.

### The tests, by case

The number in a test name is the number of the case. `engine_core` has 72 tests for its 70 cases: one test for each case, and three for case 55, one for each kind of attempt without a usable result. `engine_core_real` has 8 tests for its 8 cases.

| File | Tests |
| --- | --- |
| `engine_core/creating.rs` | `case_01_a_run_is_created`, `case_02_an_unknown_space`, `case_03_no_accepted_version`, `case_04_an_accepted_copy_that_is_not_valid`, `case_05_parameters_take_their_defaults`, `case_06_parameters_that_the_caller_gave`, `case_07_a_parameter_that_the_workflow_does_not_have`, `case_08_a_value_of_the_wrong_type`, `case_09_a_text_with_a_nul`, `case_10_a_run_of_the_schedule`, `case_11_a_run_id_that_is_taken`, `case_12_no_free_run_id`, `case_13_the_store_refuses_the_creation`, `case_95_a_record_that_does_not_read`, `case_96_the_source_root_is_written_with_the_run_and_stays` |
| `engine_core/one_run.rs` | `case_14_one_step_that_succeeds`, `case_15_what_the_launcher_gets`, `case_16_the_timeout_and_the_grace_of_a_step`, `case_17_steps_without_a_dependency_run_together_in_the_order_of_the_file`, `case_18_a_step_starts_when_what_it_needs_has_succeeded`, `case_19_a_failed_step_and_what_is_not_run`, `case_20_not_run_through_other_steps`, `case_21_two_failed_steps`, `case_63_a_started_run_that_is_dropped_goes_on`, `case_64_two_runs_of_one_engine` |
| `engine_core/attempt_end.rs` | `case_22_a_signal`, `case_23_a_command_that_was_not_started`, `case_24_an_error_text_with_a_line_feed`, `case_25_the_code_0_after_a_timeout`, `case_26_a_signal_after_a_stop_request`, `case_27_another_code_after_a_timeout`, `case_28_the_wrapper_ends_without_a_result`, `case_29_a_lost_attempt_while_another_runs`, `case_30_a_result_that_does_not_read`, `case_31_a_result_of_another_attempt`, `case_32_a_result_with_a_member_that_is_not_known`, `case_94_an_attempt_that_fails_after_the_run_needs_attention_marks_what_needs_it` |
| `engine_core/start_failures.rs` | `case_33_a_working_directory_that_does_not_exist`, `case_34_a_working_directory_in_the_apps_root`, `case_35_a_working_directory_in_the_source_of_the_workflow`, `case_36_a_working_directory_in_the_source_and_no_source_root`, `case_37_a_run_keeps_its_source_root_and_its_workflow`, `case_38_a_folder_on_the_way_that_may_not_be_read`, `case_39_a_secret_with_a_reserved_name`, `case_40_the_provider_refuses`, `case_41_something_else_is_at_the_place_of_the_output_folder`, `case_42_the_output_folder_exists_already`, `case_43_the_wrapper_cannot_be_started`, `case_44_a_launcher_that_names_no_process` |
| `engine_core/environment.rs` | `case_45_a_step_gets_its_secrets_and_nothing_else_holds_them`, `case_46_a_step_without_secrets_does_not_ask`, `case_47_variables_parameters_and_the_interval`, `case_48_an_empty_path`, `case_49_the_functions_of_the_environment`, `case_50_a_command_text_is_passed_as_it_is`, `case_51_a_source_root_with_a_control_character` |
| `engine_core/log_stop.rs` | `case_52_a_result_with_the_member`, `case_53_a_failed_attempt_with_the_member`, `case_54_a_result_without_the_member`, `case_55_a_lost_attempt_has_no_log_stop_and_a_late_result_changes_nothing`, `case_55_a_start_failure_has_no_log_stop`, `case_55_a_refused_launch_has_no_log_stop` |
| `engine_core/gate.rs` | `case_56_a_run_waits_for_its_admission`, `case_57_a_step_that_waits_for_its_permit_holds_back_nothing`, `case_58_a_lost_attempt_drops_the_pending_requests`, `case_91_a_start_that_fails_gives_its_permit_back`, `case_92_a_launch_that_is_refused_gives_its_permit_back`, `case_93_a_broken_run_drops_its_pending_requests` |
| `engine_core/broken.rs` | `case_59_the_first_state_of_an_attempt`, `case_60_the_end_of_an_attempt_while_another_runs`, `case_61_the_run_state_running`, `case_62_the_finished_run_state` |
| `engine_core_real/commands.rs` | `case_65_one_command`, `case_66_what_a_command_finds_in_its_environment`, `case_67_where_a_command_runs`, `case_68_the_context_file`, `case_69_the_output_of_an_earlier_step`, `case_70_a_secret_in_the_output`, `case_71_a_command_that_fails` |
| `engine_core_real/timeout.rs` | `case_72_the_timeout_of_a_step` |

### One difference from the text of a case

Case 37 starts from WD(`./scripts`) and expects the launch of `b` in `<ROOT>/one/scripts`. WD(x) as `test-cases.md` writes it gives the working directory only to `a`; `b` has none and runs in the apps root, whatever the source root is, so its launch would say nothing about the source root. The test uses a workflow of its own, `both_in_scripts`, in which `b` has `workdir: ./scripts` as well; the second version differs in the command of `b`, as the case says. Everything the case expects is asserted as written. The text of the case needs that one word corrected; that is a note for the designer, and no other case uses the working directory of `b`.

### How the tests read the cases

- A request to the gate is recorded as `ask …` when the future of the stand-in is polled for the first time, and as `grant` when it completes. A request that is dropped before it completes is recorded as `drop ask …`.
- A test waits for an event of the list, never for a number of turns of the runtime. Where a case says that something does not happen, the test first waits for the last event that the case expects, then gives the runtime 32 turns (`Fixture::settle`) and compares. No expectation depends on the number 32: it only gives a wrong engine room. Events that are drops are awaited through `within` before a list is compared (design review 2, finding 3), and case 13 gives the runtime turns before it asserts that the gate was never asked (finding 4).
- “`end()` only after …” (cases 29, 60, 94) is checked with `end()` as a task of its own: it has not finished while the other attempt runs.
- The cases 1, 41, 42 and 96 read the store right after `start_run`, “before the test awaits anything”. The read is itself awaited; it relies on `FileStore` answering at the first poll, so the run task gets no turn in between.
- Case 37 holds R11 by a count: the stand-in store counts `accepted_workflow` and `accepted_record`, and after the run the count is what it was when `create_run` was called.
- The fixture fails a test at its end when any `StopFn` was called (Y2).
- Assertions beyond the words of a case, each from a rule the case checks or a rule of the same section: the document of `run running` in case 14 (O1); in case 40 `Ok(Failed)` (F1), no write `b not_run` and `b` stored as `success` (N4: `b` still waits when `a` fails); and the count of case 37 (R11).
- Case 38 takes the read permission of a folder away, so it cannot hold for root. The tests ran as an ordinary user on both systems.
- Case 72 accepts the signal 15 or 9 and asserts nothing about the number of clock moves (Q4). Its command ends by itself after 25 seconds, so an engine that passes no timeout fails the case and leaves no process.

### What was run

The tests cannot compile against this branch. They were run against a model of the engine, written from the specification into a scratch copy of the workspace under `target/acc-200/ws/` (ignored by git, never committed, not in the crates of the worktree). The files under `tests/acceptance/` of the scratch copy were compared with those of the worktree before the last runs: no difference.

- macOS: `engine_core` 72 passed; `engine_core_real` 8 passed, with `--test-threads=1`, never interrupted; `cargo clippy -p pero-acceptance --all-targets -- -D warnings` clean, with every existing target; `cargo fmt --check` clean in the worktree.
- Linux, in a container, as an ordinary user: `engine_core` 72 passed; `engine_core_real` 8 passed, twice in a row.
- `cargo test -p pero-acceptance --test ops_wire_prune case_67` alone, in the scratch copy, before anything else: passed.
- `pgrep -fl "pero wrapper|pero daemon"` after every run of `engine_core_real`, on macOS and in the container: nothing.
- `ls -d ~/.pero` at the start and at the end: it does not exist.

### Seeded faults

110 faults were seeded in the model, each a single wrong decision of the engine: 106 in the engine itself, run against `engine_core`, and 4 in the adapter of the real launcher (the mask, the environment, the timeout or the log file is not passed on), run against `engine_core_real`. A fault is a switch in the model that an environment variable turns on; a scratch program under `target/acc-200/runner/` ran the test program once for each fault, one run after the other, and one run without a fault before and after. 97 were caught: 93 of the 106, and 4 of the 4. Two of the 93 were caught only after an assertion was added, to case 37 and to case 40, as “How the tests read the cases” says.

Thirteen survived `engine_core`. Four of them have a unit case already:

| Fault | Why no acceptance case sees it | Unit case |
| --- | --- | --- |
| `RunError::Stuck` is never answered | Z4: a checked workflow cannot reach it | 80 |
| The check for a timeout is left out, or stands after the check of the secret names | A2: a checked workflow always has a timeout | 97 |
| A symbolic link to a folder is accepted as the output folder | The case is a unit case | 77 |

Two are orders that the specification does not fix, so no test may assert them: a permit and the end of an attempt that are there at the same moment, handled in either order; and a permit that is there at the same moment as the end of a lost attempt, whose step the model then starts or does not start.

Seven are rules that no case of `test-cases.md` reaches. Each is a unit test to ask the developer for:

1. **N1, with a step that is written before the step it needs.** 101 W4 allows it, and no workflow of the cases has it. The test: the steps `c` (needs `b`), `b` (needs `a`), `a`, in this order in the file; `a` fails; `c` and `b` become `not_run`, both name `a`, written in the order `c`, `b`. The same workflow, with every step succeeding, runs in the order `a`, `b`, `c` (O2).
2. **L1, a second lost step.** Two attempts of one run are lost one after the other: the run state `needs_attention` is written once.
3. **Z1, point 2.** In a broken run, an attempt that fails afterwards is written, and the steps that need it are not marked; an attempt that is lost afterwards does not write the run state.
4. **G4, a broken run.** The run permit of a broken run is dropped when its task ends. The cases 60 and 93 do not compare the drop of the run permit.
5. **R5, the version.** A run of a workflow whose record has the version 2 writes `workflow_version` 2. Every case runs version 1.
6. **E3, the end time.** The fixture ends an attempt with the clock at the time that the result names, so `ended_at` from the clock passes `engine_core`. Case 72 caught it in the one run made here; whether it does depends on whether the test moved the clock once more after the wrapper wrote its result. The test: the result names T0 + 5 s while the clock stands at T0 + 9 s; the attempt has T0 + 5 s.
7. **G6.** `Unlimited` completes both requests at the first poll. The tests wait for events and cannot see a turn of the runtime in between; a unit test polls both futures once.

A weaker form of N4 stays open as well. Case 40 now holds that a step that waits for its start sequence is not marked when another step fails. No case has a step that waits for a step it needs while a step it does not need fails; FORK, with `a` failing while `b` runs, would be that scene.

### Not run

- No test against the engine of the developer: it does not exist.
- No `scripts/check.sh`, no `cargo test --workspace` and no cargo command besides `cargo fmt` in the worktree itself.

### For the developer

- `Cargo.lock` needs the entry `pero-engine` in the dependencies of `pero-acceptance`. Cargo writes it at the first command without `--locked`; `scripts/check.sh` runs with `--locked` and fails until it is committed.
- Q6 and Q7 of the specification: until `engine_core` is green, run only `cargo test -p pero-engine --lib` and `cargo test -p pero-acceptance --test engine_core`. Never interrupt a run of `engine_core_real`.

## Development 1

Step 3, iteration 1. The branch started at `7bb5502`, the freeze of the acceptance tests. Nothing under `tests/acceptance/` was changed, and no crate other than `pero-engine` was changed. Main was not merged; the publish step does that.

### What was built

All of it in `crates/pero-engine`, plus the lines Cargo added to `Cargo.lock`.

- `Cargo.toml`: the dependencies `log`, `pero-config`, `pero-contracts`, `pero-state`, `pero-workflow`, `pero-wrapper`, `serde_json`, `thiserror` and `tokio` with the feature `rt` only; for the tests `tempfile` and `tokio` with `macros` and `rt`. All come from `[workspace.dependencies]`.
- `src/lib.rs`: the description of the crate and the public names of section 4.
- `src/error.rs`: `StartRunError`, `StepStartError` and `RunError` as in 4.6, with the causes boxed so that a value stays small (D20), and the two detail texts `DETAIL_NO_RESULT` and `DETAIL_BAD_RESULT`.
- `src/environment.rs`: `base_environment`, `step_environment`, `param_text`, `is_reserved` and `error_line` (the rules V and the one-line text of an error).
- `src/gate.rs`: the trait `Gate` and `Unlimited` (the rules G).
- `src/launch.rs`: `StepLaunch` with a `Debug` text that names the variables but holds no value, `StepLauncher`, `StartedAttempt`, `StopFn`, and their implementations for the launcher of `pero-wrapper`. `log_cap` is never set.
- `src/pending.rs`: the set of the futures one run task waits for, the requests to the gate and the waits for attempts. It is polled inside the run task, so a dropped request is gone at once.
- `src/attempt.rs`: what is written into an attempt: its opening, the table of E3 for a result, a lost attempt, a start failure, and the creation of the output folder (A2, the fourth check).
- `src/engine.rs`: `Engine`, `EngineSettings`, `RunStart`, `StartedRun` and the creation of a run (R1 to R11).
- `src/run.rs`: the run task (O, A, E, N, L, F, Z and I): the graph, the start sequence with its five checks, the end of an attempt, the marking of `not_run`, the lost step, a broken run and the end of the run.
- `src/tests/`: the unit tests and their stand-ins (`support.rs`).

### Departures from the specification

None in behaviour. One in the manifest:

- Section 10 names the features `rt` and `sync` of `tokio`. The crate turns on `rt` only: the answer of a run task reaches `StartedRun::end` through the `JoinHandle` of the task and not through a channel, so nothing of `sync` is used, and `CLAUDE.md`, “Dependencies”, asks a crate to turn on only the features it uses.

Choices the specification leaves open, for the reviewer:

- The run task is one task with a set of futures of its own (`src/pending.rs`), written without `tokio::select!` and without a `JoinSet`; section 10 names both as possible ways and prescribes neither. Finding 3 of design review 2 is met by it: the pending requests are dropped before `end()` completes.
- When ends of attempts and permits are ready in the same poll, the ends are handled first, then the permits in the order of the file (O, case 78).
- A permit that arrives for a run that needs attention or is broken is dropped without a start.
- A lost step whose step state the store refuses writes no run state: the run is broken first (Z1).
- Y1 lists `Signal` among the names the crate does not use. The crate names `FailureReason::Signal` and `Exit::Signaled` of the contracts, to read a result; it does not name `pero_platform::Signal` and sends no signal.
- The unit tests have no watchdog: they wait only for events of the stand-ins on a `ManualClock`.

### The unit tests

`cargo test -p pero-engine --lib`: 35 tests.

| Test | Covers |
| --- | --- |
| `order::case_73_a_chain_of_max_steps_runs_to_its_end`, `order::case_73_a_failure_of_the_first_step_marks_the_whole_chain` | Case 73 |
| `order::steps_written_before_what_they_need_run_after_it`, `order::steps_written_before_what_they_need_become_not_run_in_the_order_of_the_file` | N1, asked by the author (1) |
| `order::case_78_permits_that_are_there_together_start_in_the_order_of_the_file` | Case 78 |
| `order::a_step_that_waits_for_what_it_needs_is_not_marked_by_another_failure` | N4, the scene FORK with `a` failing while `b` runs |
| `ends::case_74_the_table_of_the_results` | Case 74 |
| `ends::the_log_stop_of_a_result_is_copied_and_decides_nothing` | T |
| `ends::an_attempt_without_a_result_is_lost_or_a_start_failure` | E, L |
| `ends::the_end_time_of_an_attempt_comes_from_the_result_and_not_from_the_clock` | E3, asked by the author (6) |
| `ends::case_81_after_an_error_of_the_wait_the_result_decides`, `ends::case_81_after_an_error_of_the_wait_no_result_is_a_lost_attempt` | Case 81 |
| `ends::a_second_lost_step_does_not_write_the_run_state_again` | L1, asked by the author (2) |
| `ends::a_lost_step_whose_state_is_refused_breaks_the_run` | L, Z1 |
| `broken::in_a_broken_run_a_later_failure_marks_nothing_and_a_later_loss_writes_no_run_state` | Z1 point 2, asked by the author (3) |
| `broken::a_broken_run_drops_its_run_permit`, `broken::a_run_that_breaks_at_its_first_write_drops_its_run_permit` | G4, asked by the author (4) |
| `broken::case_80_steps_that_need_each_other_end_the_run_as_stuck`, `broken::case_80_a_step_that_nothing_can_start_ends_the_run_as_stuck` | Case 80 |
| `broken::case_79_the_log_names_the_run_and_holds_nothing_secret`, `broken::the_end_of_a_run_is_logged` | Case 79, I |
| `starting::case_76_a_second_try_of_a_run_id_has_the_time_of_its_own_moment`, `starting::a_start_gives_up_after_the_tries_of_a_run_id` | Case 76, R |
| `starting::a_run_of_the_second_version_names_the_version_2` | R5, asked by the author (5) |
| `starting::case_97_a_step_without_a_timeout_does_not_start`, `starting::a_reserved_secret_is_refused_before_the_working_directory_is_looked_up` | Case 97 and the order of the checks of A2 |
| `starting::case_77_a_symbolic_link_at_the_place_of_the_output_folder_is_refused` | Case 77 |
| `texts::case_75_the_texts_of_the_errors`, `texts::an_error_value_is_small` | Case 75, D20 |
| `texts::case_82_the_debug_text_of_a_launch` | Case 82 |
| `texts::the_gate_that_admits_everything_answers_at_the_first_poll` | G6, asked by the author (7) |
| `pending::tests::*` (4 tests) | The set of futures of the run task |

### Frozen tests

No frozen test was found wrong: both targets pass against the code as built to the specification.

### What was run

On macOS (arm64), in the worktree:

- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone: 1 passed. It ran after the first run of `engine_core`, not before it as the main session asked.
- `cargo test -p pero-engine --lib`: 35 passed.
- `cargo test -p pero-acceptance --test engine_core`: 72 passed, four separate runs, the first of them the first run of the frozen tests against the code.
- `cargo test -p pero-acceptance --test engine_core_real -- --test-threads=1`: 8 passed, three separate runs, none interrupted. `pgrep -fl "pero wrapper|pero daemon"` found nothing before the first run and nothing after each run.
- `scripts/check.sh`, whole, once, at the commit of the code: green, “all checks passed”; 82 test programs, none failed.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: clean.
- A search of `crates/pero-engine` for `send_signal`, `process::Command`, `Launcher::new`, `log_cap`, `std::env`, the system time and absolute paths of the machine: nothing outside what the tests may use (`unwrap` in tests only).

On Linux (aarch64, the container `pero-linux-dev1-200` of the image `ubuntu:26.04`, the worktree read-only, as an ordinary user, the temporary folder on a tmpfs), one container run at the commit of the code:

- `cargo test -p pero-engine --lib --locked`: 35 passed.
- `cargo test -p pero-acceptance --test engine_core --locked`: 72 passed, twice.
- `cargo test -p pero-acceptance --test engine_core_real --locked -- --test-threads=1`: 8 passed, twice; `pgrep` found no process afterwards.
- The build output in the volume was removed with `cargo clean` (2.6 GiB); the folder `u200` is empty.
- The whole workspace was not run on Linux, only the unit tests of the crate and the two targets of the task.

`~/.pero` did not exist at the start of the session and does not exist at its end.

### Not run

- The lightness budget and the other targets ran only as part of the one run of `scripts/check.sh`.
- No seeded faults against the unit tests.

### Proposed tasks for other crates

None.

## Development 2

Step 3, iteration 2, after `code-review-1.md` (two P2 findings, both missing unit tests). No product line changed except one comment in `crates/pero-engine/src/run.rs` (finding 10). Nothing under `tests/acceptance/`, no other crate, and neither `spec.md` nor `test-cases.md` was changed.

### The findings

| Finding | Level | Taken | What closes it |
| --- | --- | --- | --- |
| 1. A halted run starts nothing more | P2 | Closed | `src/tests/halted.rs`, three tests: `a_step_that_becomes_ready_in_a_run_that_needs_attention_is_not_asked_for` (L2, G5, A9), `a_step_that_becomes_ready_in_a_broken_run_is_not_asked_for` (Z1 point 1, G5), `a_permit_that_comes_with_the_end_of_a_lost_attempt_starts_nothing` (L2, Z1 point 1) |
| 2. The apps roots of the space, whole and in order | P2 | Closed | `src/tests/starting.rs`: `a_folder_under_both_apps_roots_is_taken_from_the_root_of_the_space` and `a_folder_under_one_apps_root_is_found_whichever_root_has_it` (W3, the design rule). The bench got `Bench::with_own_apps_root()`: a space file with the key `apps_root`, so `Space::apps_roots()` has two entries; the first test asserts that list too |
| 3. The sort of the permits | P3 | Taken | `order::a_later_request_for_an_earlier_step_starts_first_when_both_permits_are_there` (O5) |
| 4. An attempt whose `process` write is refused | P3 | Taken | `broken::an_attempt_whose_process_write_is_refused_is_still_awaited` (Z1 point 2); the stand-in store got `refuse_after` |
| 5. The permit of a lost step | P3 | Taken | The third test of `halted.rs` compares the drop of the permit of the lost attempt, before the run state is written (E6, A8) |
| 6. The result is read once | P3 | Taken | `ends::the_result_of_an_attempt_is_read_once` (E2); the stand-in store records every call of `step_result` |
| 7. The order of the third and the fourth start check | P3 | Taken | `starting::the_output_folder_is_not_created_when_the_working_directory_is_refused` (A2) |
| 8. The grace on the real path | P3 | Not mine | For the acceptance test author, through specification review |
| 9. A unit test that waits for an event that never comes hangs | P3 | Not taken | Stays on the backlog. The waits of the bench are unchanged. The new tests are built so that their own faults fail and do not hang: the step that must not start ends at once if it starts (`TestLauncher::at_once`), and the gate holds its permit ready. All ten fault runs below ended by themselves |
| 10. The comment at `run.rs:173` | P3 | Taken | The comment now says: the ends of attempts in the order in which their attempts were started, then the permits in the order of the file |
| 11. `Graph::new` is quadratic | P3 | Not taken | Stays on the backlog, as the main session ruled |

### The seeded faults

In a scratch copy of the head `8ea17a3` (`target/dev2-200/ws/`, with a build folder of its own, never in the files of the worktree), each fault behind a switch that one environment variable turns on, one run of the unit tests per fault. Without a fault: 44 passed. Every run ended by itself.

| Fault | What it does | The tests that fail |
| --- | --- | --- |
| 21 | `halted` ignores needs attention | `halted::a_step_that_becomes_ready_in_a_run_that_needs_attention_is_not_asked_for`, `halted::a_permit_that_comes_with_the_end_of_a_lost_attempt_starts_nothing` |
| 22 | `halted` ignores a broken run | `halted::a_step_that_becomes_ready_in_a_broken_run_is_not_asked_for` |
| 67 | A permit for a halted run starts its step | `halted::a_permit_that_comes_with_the_end_of_a_lost_attempt_starts_nothing` |
| 48 | The apps roots reversed | `starting::a_folder_under_both_apps_roots_is_taken_from_the_root_of_the_space` |
| 49 | Only the last apps root | `starting::a_folder_under_both_apps_roots_is_taken_from_the_root_of_the_space`, `starting::a_folder_under_one_apps_root_is_found_whichever_root_has_it` |
| 5 | Permits not sorted by the order of the file | `order::a_later_request_for_an_earlier_step_starts_first_when_both_permits_are_there` |
| 86 | The attempt dropped when the `process` write fails | `broken::an_attempt_whose_process_write_is_refused_is_still_awaited` |
| 66 | The permit of a lost attempt never dropped | `halted::a_permit_that_comes_with_the_end_of_a_lost_attempt_starts_nothing` |
| 74 | The result read twice | `ends::the_result_of_an_attempt_is_read_once` |
| 112 | The output folder before the lookup | `starting::the_output_folder_is_not_created_when_the_working_directory_is_refused` |

The faults are my own writing of what the review describes, not the reviewer's patches. The third test of `halted.rs` pins the choice that the ends of attempts are handled before the permits of the same poll (by reading, fault 68 of the review would fail it now; that fault was not run); the specification leaves that order open, so a later task that changes it changes this test with it.

### What was run

On macOS (arm64), in the worktree, at `8ea17a3`:

- `cargo test -p pero-engine --lib`: 44 passed (35 before, 9 new).
- `cargo clippy -p pero-engine --all-targets --locked -- -D warnings`: clean.
- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone, before the whole check: 1 passed.
- `cargo test -p pero-acceptance --test engine_core`: 72 passed.
- `cargo test -p pero-acceptance --test engine_core_real -- --test-threads=1`, not interrupted: 8 passed; `pgrep -fl "pero wrapper|pero daemon"` found nothing after it.
- `scripts/check.sh`, whole, once: exit code 0, “all checks passed”; 82 test programs, none failed. The notes of this section were not yet committed when it ran; no code changed after it.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: clean.

On Linux (aarch64, the container `pero-linux-dev2-200` of the image `ubuntu:26.04`, the worktree read-only, as an ordinary user): `cargo test -p pero-engine --lib --locked`, 44 passed. The build output in the volume was removed with `cargo clean`.

`~/.pero` did not exist at the start of the session and does not exist at its end.

### Not run

- The two acceptance targets and the whole workspace on Linux in this iteration; no product code changed since they ran there.
- The acceptance targets against the seeded faults: the faults were run against the unit tests only.

## Publish

Publish, attempt 1. No product code and no test changed.

- `ls -d ~/.pero`: it does not exist. `df -h /System/Volumes/Data`: 69 GiB free.
- `git fetch origin`: `origin/main` is still `f0ba9cf`, which is already an ancestor of the branch (merged as `d4e58ae`). So there was no merge and no new run of `scripts/check.sh`: integration 1 ran the whole check on this tree, on macOS and in a Linux container, and the only commit since is its report.
- Freeze: `git diff --name-only origin/main...HEAD -- tests/acceptance/` lists exactly the nineteen frozen files, and `git diff --exit-code 7bb55029dbf13c6593a02d7f6d5a0d7db47c1565 HEAD` over those nineteen files exits 0.
- The repository is public: the added lines of `git diff origin/main...HEAD` (11 626 lines in 47 files) were searched for an absolute path of the machine, a user or account name and an email address. Nothing was found, so nothing was replaced.
- The head that is pushed: the commit that adds this section, directly on top of `4c30c44`. One push, without force; the pull request is opened after it.

## Leftovers

Cannot be removed without `rm`; ignored by git:

- `target/design1-200/` in the worktree, 9.0 MiB: the scratch copy `ws/` of iteration 1 without build output, and the logs `proto-1.log`, `proto-2.log` and `proto-clippy.log`.
- `target/design2-200/` in the worktree, 18 MiB: `main.tar` (the archive of main `40cd2fb`), the scratch copy `ws/` without build output, with the scratch test `ws/crates/pero-engine/tests/yaml200.rs`, and the logs `yaml-1.log` and `yaml-2.log`.
- `target/acc-200/` in the worktree, 20 MiB, from step 2a: `head.tar` (the archive of the branch after the merge of main), the scratch copy `ws/` without build output, with the model engine in `ws/crates/pero-engine/`, the fault runner `runner/` without build output, the two scripts of the container run, and the outputs of the runs in `out/`. The build outputs were removed with `cargo clean`.
- In the docker volume `pero-linux-target-137`: the empty folder `u200`. Its build output was removed with `cargo clean` inside the container.
- `target/dev1-200/` in the worktree, from development 1: the outputs of the runs and the two scripts of the container run, a few hundred kilobytes.
- `target/dev2-200/` in the worktree, from development 2: `head.tar` (the archive of `8ea17a3`), the scratch copy `ws/` with the seeded faults and without build output (removed with `cargo clean`, 628 MiB), the two scripts of the container run, and the outputs of the runs.
- `target/publish-200/` in the worktree, from the publish: `task.diff` (the diff of the branch against main), the text of the pull request and, if the check on GitHub is red, its log.
