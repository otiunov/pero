# 020-skeleton: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, and the section `## 020-skeleton` of `docs/open-questions.md` with the assumptions A1 to A18.

### Probes

Run in a throwaway Cargo workspace under `target/design-020/bindep-probe/`, with Cargo 1.101.0 on macOS, to settle how an acceptance test finds the `pero` executable (decision D12):

- A dependency with `artifact = "bin"` is refused: it needs the unstable `-Z bindeps`.
- A test executable of the acceptance package is at `target/debug/build/<package>/<hash>/out/<name>-<hash>`, so the binary of another package is not at a fixed place relative to it, and `cargo test -p <acceptance package>` alone does not build that binary.
- A nested `cargo build --message-format=json` started by a running test works: it does not block on the build lock, takes about 30 ms when the binary is fresh, builds it when it is not, and names the executable in a `compiler-artifact` message. `cargo build --workspace --bin <name>` builds only that binary.
- At run time a test has `CARGO` and `CARGO_MANIFEST_DIR` in its environment.

Nothing else was prototyped. The other seams rest on documented behaviour of the crates of `[workspace.dependencies]`: `hyper` 1 HTTP/1 connections need no `Send` and run under `spawn_local`; `tokio::net::UnixStream::peer_cred` gives the user id of the peer on Linux and macOS; `tokio::process::Command::process_group(0)`; `tokio::runtime::Builder::build_local` is stable in Tokio 1.55 and `enable_time` needs the feature `time`.

### Leftover

- `target/design-020/` in the task worktree: nine small source files of the probe, 32 KB, under the ignored `target/` folder. Its own build output was removed with `cargo clean`. The files go away with the next `cargo clean` of the worktree or with the worktree itself; no `rm` was run.

No process was left running: the probes started only `cargo`, which ended by itself.

## Design review, iteration 1

Written: `design-review-1.md`. What was run is in its section “Experiments”.

### Leftover

- `target/review-020/probe/` in the task worktree: ten small source files of the nested build probe, 40 KB, under the ignored `target/` folder. Its own build output was removed with `cargo clean`. The files go away with the next `cargo clean` of the worktree or with the worktree itself; no `rm` was run.
- `/private/tmp/claude-502/s/192299795534/scratchpad/sock/reset_probe.py`: one Python script in the temp folder of the review session, outside the repository.

No process was left running: the probes started only `cargo` and `python3`, which ended by themselves.

## Design, iteration 2

Revised after `design-review-1.md`: `spec.md`, `test-cases.md`, and the section `## 020-skeleton` of `docs/open-questions.md`. All fifteen findings were taken; none is left for the backlog.

### Findings

1. P0, the kill after the child is collected. Changed. A child of the harness is held or collected, and a signal is sent only while it is held: new statement H15, with a table that says for every function of the harness what it calls and what state it leaves, and with the sender that a unit test replaces. H6 to H9 and H11 are rewritten on it; H11 says which id is signalled, whose it is, what holds before the group exists and after the child is collected, and what that rests on. Decision D16, D9, assumption A18. New cases 44 to 46 (kind A, unit tests of the harness with a sender that only records, so no signal is sent to anything that could be foreign), case 100 (kind R) extended. A daemon that ended by itself and was collected is not signalled; the wrappers it may have left end by themselves.
2. P1, the lost step. Changed, following the concept: the row “No usable result” of R2 gives the step `lost` and the run `needs_attention`, without `ended_at`, and the run stays there. Decision D17, assumption A19 (in `docs/open-questions.md` too), note for 203, cases 80, 81 and 98.
3. P2, readiness. Changed. D2 is now a fixed order of five steps (the signal handlers before the bind, the data root after it, the first accepted connection last), D5 says what a signal at each moment does, new statement D8 says that nothing is answered before the start is done and that an idle daemon writes nothing by itself. H7: ready is a whole HTTP answer to a `GET /` probe, not a connection. Decision D14, assumption A21, notes for 150, 212, 222, 231 and 300, cases 10 and 11 reworded, new cases 82 (kind U) and 105 (kind R).
4. P2, the moment of the process start. Changed. W1 and W3: `process_start` is called once, right after the spawn and before the first byte of the document is written, and W3 says why a working wrapper cannot have ended by then. Case 80 uses a fixture script that reads its input to the end, case 65 says the same of its script, case 104 (kind R) checks the order, and a safety rule of `test-cases.md` asks it of every fixture script. Note for 120 and 121.
5. P2, the answer before the request is read. Changed on both sides. The server reads the body, up to the first byte beyond the limit, before any answer and never answers from `Content-Length` alone (T2, T4, T7, decision D15, assumption A20). The harness writes the request in one write, ignores an error of that write, reads exactly one answer by its `Content-Length` and nothing after it (H12); the client counts an answer as whole in the same way (K1). New case 43 (kind A: a listener that answers with the body unread, the path that resets on Linux), new case 83 (kind U: a connection is reused after a refused request with a body), cases 53, 58 and 97 changed. A safety rule: no test sends a body of more than `MAX_REQUEST_BYTES + 1` bytes. Notes for 150 and 152.
6. P3, A6 and A9. Changed: A6 names the five variables and `PERO_CONTEXT_FILE` of the concept and says that the skeleton passes the first; A9 is limited to a workflow without a schedule. In section 11, in `docs/open-questions.md` and in the notes for 200 and 210.
7. P3, `exit 3` and `exit 0`. Changed: the workflow `fail` runs `sh -c 'exit 3'` and `noop` runs `"true"`; note for 220.
8. P3, frozen texts. Changed: cases 9 and 11 freeze only the prefix `pero: ` and the path of the socket; the full text of C4 is checked by unit case 58. The notes for 150 and 152 list every frozen case.
9. P3, the client seam. Changed: D2 says that the items of section 5.3 are only added to until 300; note for 152.
10. P3, a step without `timeout`. Changed: E5 refuses it, and case 75 has the workflow.
11. P3, the `Date` header. Changed: T6 (no `Date` header, `auto_date_header(false)`, no `hyper` timer), cases 52 and 97, note for 150.
12. P3, the mode mask. Changed: one sentence in A7 and the note for 150, which owns the permissions.
13. P3, statements without a case. Changed: D2 says what a failed step of the start gives and that the socket file is removed; section 5.7 has the messages; case 70 has the setting that is not UTF-8, case 58 has `ClientError::Request` and `Transport`, new case 82 the data root that cannot be created; `BindError::Permissions` and the `internal` arm of E2 are kind R, in cases 97 and 98.
14. P3, one frozen library for many tasks. Changed: the note “All tasks that use the harness” asks for a file of its own per task in `tests/acceptance/src/` and only the declaring lines in `lib.rs`.
15. P3, `new_without_default`. Changed: `impl Default for Sandbox` in section 5.8.

### Numbers

No statement, assumption or case changed its number or was removed. New: decisions D14 to D17; statements D8 and H15; assumptions A19 to A21; cases 43 to 46 (kind A), 82 and 83 (kind U), 105 (kind R). The header of `test-cases.md` lists the cases whose expectation changed.

### What was checked, and how

- Read in the source, not run: `std` 1.101 (`Child::kill` sends nothing once a status is stored; `try_wait` and `wait` store the status only on success, which is why H15 also counts an error; `process_group` is applied in the child before the program is executed, on both spawn paths); Tokio 1.55.1 (`tokio::signal::unix::signal` installs the handler when it is called); `hyper` 1.13.1 (`auto_date_header`, the one read before the close, the header timeout that needs a timer).
- Linux was not run: the Docker daemon of this machine was not running, and it was not started. What statements T4, H12 and decision D15 say about Linux comes from `net/unix/af_unix.c` of Linux 6.12, downloaded with `curl` and read: a socket closed with unread bytes sets “connection reset” on its peer, and a read returns the bytes that are queued before it reports that error. So a reader that takes exactly the answer never meets it. Case 43 is the test of this on Linux, and it first runs there in GitHub Actions.
- One probe was run, on macOS only: a Python script with a Unix listener in a thread of the same process, which answers with the request body unread, for bodies of 0, 35, 300 000 and 1 048 577 bytes. The write of the two long bodies failed with “broken pipe”; in all four the answer was whole when read by its length. That is what case 43 expects on macOS. The script started no other process and signalled nothing; it removed its own socket file and its own temporary folder when it ended.
- No `cargo` command was run in this iteration.

### Leftover

Outside the repository, in the temp folder of the session; no `rm` was run:

- `/private/tmp/claude-502/s/192299795534/scratchpad/kernel/af_unix.c`: the kernel source file, 91 KB.
- `/private/tmp/claude-502/s/192299795534/scratchpad/probe/early_answer.py`: the probe script, 2 KB.

No process was left running: this iteration started only `python3` and `curl`, which ended by themselves.

## Design review, iteration 2

Written: `design-review-2.md`, approved, with three new P3 findings (16 to 18) for the backlog.

Nothing was built and no probe was run. The review read the sources of `std` 1.101.0, Tokio 1.55.1 and `hyper` 1.13.1, and the copy of `af_unix.c` that the design session left in its temp folder. Linux was not run: `docker info` reported that no Docker daemon is running, and it was not started.

### Leftover

None from this session: no file was written outside `tasks/020-skeleton/`, and no process was left running.

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` at commit 44876c7, before any code of the task exists. No file of `crates/pero`, `crates/pero-api`, `crates/pero-wrapper` or `crates/pero-workflow` was opened, apart from the empty `crates/pero/src/main.rs` and its manifest, to learn what the binary does today. Nothing in the specification was missing for a test, no case contradicts it, and the harness could be written as specified: H15 is met with `std::process::Child` and `pero_platform` as they are on main, without `unsafe`.

### Files to freeze

Added or changed under `tests/acceptance/`:

- `tests/acceptance/Cargo.toml` (changed): exactly the two changes of section 8. The new table `[dependencies]` with its comment and the four lines, before `[dev-dependencies]`, and the same four lines removed there.
- `tests/acceptance/src/lib.rs` (changed): the module list and the exports of the harness.
- `tests/acceptance/src/wait.rs` (added): `WATCHDOG`, `POLL_PAUSE`, `wait_for` (H1).
- `tests/acceptance/src/clock.rs` (added): `t0`, `TestClock` (H2).
- `tests/acceptance/src/exe.rs` (added): `pero_exe` (H3).
- `tests/acceptance/src/child.rs` (added): the private `HeldChild`, the held or collected state of a child (H15). The only file that calls `try_wait`, `wait` and `Child::kill`.
- `tests/acceptance/src/sandbox.rs` (added): `Sandbox`, `Output`, `STEP_PATH`, `CANARY_ENV` (H4 to H6, H10).
- `tests/acceptance/src/daemon.rs` (added): `Daemon`, the sender, and the unit tests of cases 44 to 46 (H7 to H9, H11, H15). The only file that names `send_signal`.
- `tests/acceptance/src/http.rs` (added): `HttpAnswer`, `http_request` (H12).
- `tests/acceptance/src/state.rs` (added): `StateDocs`, `tree` (H13, H14).
- `tests/acceptance/tests/skeleton/main.rs` (added): the module list of the one test target, `skeleton`, and the safety rules.
- `tests/acceptance/tests/skeleton/support.rs` (added): the conventions of `test-cases.md` as helpers, and the six workflow files; no tests.
- `tests/acceptance/tests/skeleton/binary.rs` (added)
- `tests/acceptance/tests/skeleton/daemon.rs` (added)
- `tests/acceptance/tests/skeleton/run.rs` (added)
- `tests/acceptance/tests/skeleton/protocol.rs` (added)
- `tests/acceptance/tests/skeleton/harness.rs` (added)

`Cargo.lock` is unchanged: the four packages only move from the dev-dependencies of the acceptance crate to its dependencies, and the lock file does not record that difference. Every command below ran with `--locked`. No other file under `tests/acceptance/` was touched.

Run them with `cargo test -p pero-acceptance --lib --test skeleton` (case 91).

### Tests and the cases they cover

46 test functions, one per kind A case: 43 in the test target `skeleton` and 3 unit tests in the library.

| Test | Case |
| --- | --- |
| `binary::case_01_help_names_daemon_and_run_and_hides_the_wrapper` | 1 |
| `binary::case_02_version_prints_the_name_and_the_version_of_the_workspace` | 2 |
| `binary::case_03_no_command_is_a_wrong_usage` | 3 |
| `binary::case_04_wrong_commands_and_wrong_numbers_of_arguments_are_wrong_usages` | 4, all six inputs |
| `binary::case_05_a_name_that_is_refused_is_a_wrong_usage_that_shows_the_value` | 5, both inputs |
| `binary::case_06_the_usage_is_checked_before_the_clock` | 6 |
| `binary::case_07_a_clock_that_cannot_be_created_fails_the_command_with_one_line` | 7, all three inputs |
| `binary::case_08_a_daemon_whose_clock_cannot_be_created_exits_and_creates_nothing` | 8 |
| `binary::case_09_run_without_a_daemon_fails_with_one_line_that_names_the_socket` | 9 |
| `daemon::case_10_a_daemon_that_has_answered_has_done_its_start` | 10 |
| `daemon::case_11_the_termination_signal_stops_the_daemon_cleanly` | 11 |
| `run::case_12_run_prints_the_run_id_and_the_run_ends_in_success` | 12 |
| `run::case_13_the_context_of_the_run_says_what_it_was_started_with` | 13 |
| `run::case_14_the_step_ran_through_the_wrapper_and_left_its_state_and_its_result` | 14 |
| `run::case_15_a_step_gets_its_own_environment_and_nothing_of_the_daemon` | 15 |
| `run::case_16_a_step_is_not_in_the_process_group_of_the_daemon` | 16 |
| `run::case_17_the_parent_of_the_shell_of_a_step_is_the_wrapper` | 17 |
| `run::case_18_the_process_of_an_attempt_is_the_wrapper_process` | 18 |
| `run::case_19_a_step_that_exits_with_3_fails_its_run` | 19 |
| `protocol::case_20_run_start_is_answered_with_the_run_and_the_run_is_recorded_first` | 20 |
| `protocol::case_21_another_method_is_answered_405_with_the_allow_header` | 21, both methods |
| `protocol::case_22_a_target_that_is_no_command_is_answered_404` | 22, all six requests |
| `protocol::case_23_a_body_that_is_no_request_is_answered_400_with_the_error_of_the_contracts` | 23, all six bodies |
| `protocol::case_24_a_body_of_one_byte_more_than_the_limit_is_too_large_and_the_limit_itself_is_not` | 24 |
| `protocol::case_25_a_space_that_does_not_exist_is_answered_404` | 25 |
| `protocol::case_26_a_workflow_that_is_missing_or_not_valid_is_answered_404` | 26, both workflows |
| `protocol::case_27_a_parameter_that_the_workflow_does_not_have_is_answered_422` | 27 |
| `protocol::case_28_the_content_type_of_a_request_is_not_looked_at` | 28 |
| `daemon::case_29_an_error_of_the_daemon_fails_the_command_with_one_line` | 29 |
| `daemon::case_30_a_second_daemon_on_the_same_socket_fails_and_the_first_keeps_serving` | 30 |
| `daemon::case_31_runs_take_their_ids_and_their_times_from_the_clock` | 31 |
| `daemon::case_32_the_daemon_changes_nothing_in_the_spaces_root_and_in_the_apps_root` | 32 |
| `harness::case_33_dropping_a_daemon_ends_its_process_and_waits_for_it` | 33 |
| `harness::case_34_a_test_that_panics_leaves_no_daemon_running` | 34 |
| `harness::case_35_the_test_clock_is_a_file_that_is_replaced` | 35 |
| `harness::case_36_wait_for_returns_the_first_value_of_the_probe` | 36 |
| `harness::case_37_a_sandbox_has_its_paths_its_clock_and_its_environment` | 37 |
| `harness::case_38_state_documents_are_found_by_their_content_and_a_tree_lists_every_entry` | 38 |
| `harness::case_39_the_executable_is_built_once_and_runs` | 39 |
| `harness::case_40_http_request_sends_one_request_and_reads_one_answer` | 40 |
| `harness::case_41_run_gives_the_code_and_keeps_the_two_outputs_apart` | 41 |
| `daemon::case_42_bytes_that_are_not_http_leave_the_daemon_serving` | 42, which runs case 20 again |
| `harness::case_43_an_answer_that_comes_before_the_request_is_read_is_still_one_whole_answer` | 43 |
| `pero_acceptance::daemon::tests::case_44_terminate_sends_nothing_for_a_daemon_that_wait_ready_collected` | 44 |
| `pero_acceptance::daemon::tests::case_45_drop_sends_nothing_for_a_daemon_that_wait_ready_collected` | 45 |
| `pero_acceptance::daemon::tests::case_46_drop_of_a_held_daemon_signals_its_group_and_ends_it` | 46 |

Every kind A case has a test. The cases of kind U (50 to 83), C (90 to 93) and R (94 to 105) are not mine.

### What passes now and what waits for development

The binary `pero` on this branch is still `fn main() {}`: it exits with 0 at once, whatever its arguments are. The harness builds it and starts it, so every test compiles and runs today. No test names an item of `pero-api`, `pero-wrapper` or `pero-workflow`: the tests use only `pero_acceptance`, `pero_contracts` and `pero_platform`, so nothing waits for an interface to compile.

- **Pass now, 9:** cases 35, 36, 37, 38, 39, 40, 43, 44 and 45. Case 39 passes for a weak reason today (the empty binary exits with 0 for `--version` too); cases 2 and 41 are the ones that look at what `--version` prints.
- **Fail until development is done, 37:** cases 1 to 34 and 41, 42 and 46. 27 of them fail in `wait_ready` with “the daemon has ended before it answered a request, with the exit code 0”, which is the harness saying that `pero daemon` exited; the others fail on the first assertion about the output or the exit code of `pero`. I read the reason of every failure in the output of the run; none fails for a reason inside the test or the harness.

### How it was checked

On macOS (aarch64), Rust 1.101.0, each command with a time limit and its output under `target/020-acceptance/`:

- `cargo fmt --all -- --check`: passes.
- `cargo clippy -p pero-acceptance --lib --locked -- -D warnings`: passes, also with `--target x86_64-unknown-linux-gnu`.
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: passes, also with `--target x86_64-unknown-linux-gnu`. This covers the test target `skeleton` and the unit tests of the library.
- `cargo build --workspace --locked`: no warning, so no dependency of the manifest is unused.
- The test targets of the merged tasks, with `cargo test -p pero-acceptance --locked --no-fail-fast --test …`: `contracts_foundation` 92 passed, `contracts_workflow` 74, `contracts_state` 50, `contracts_step_log` 57, `contracts_api` 85, `platform` 64. None failed.
- Cases 44 and 45 first and by their names, before the harness started anything else, as `test-cases.md` asks: `cargo test -p pero-acceptance --lib --locked case_44`, then `case_45`. Both passed.
- `cargo test -p pero-acceptance --lib --test skeleton --locked --no-fail-fast`: 9 passed and 37 failed, as listed above.
- The seven cases of the target `skeleton` that pass now, twenty runs in a row: all passed each time.
- Nothing ran on Linux. Case 43 first runs there in GitHub Actions, as `test-cases.md` says.

`scripts/check.sh` is red now, and only in its last step: the dashboard steps, the formatting, the linter and the build pass, and `rust: tests` stops at the first failing target, the unit tests of `pero-acceptance` (case 46, which needs the daemon). Behind it the 36 failing tests of the target `skeleton` wait, for the same reason. It turns green when the binary of this task exists.

Four things were tried once and are not part of the commit. The first, the second and the fourth lived in a file under `target/020-acceptance/` that a temporary `#[path]` line pulled into the crate, and the line was removed again; the third was a temporary change of `daemon.rs`:

- The harness with a recording sender and `/bin/sleep 2`, a process that ends by itself: `terminate` of a held child records exactly `(SignalTarget::Process(pid), Signal::Terminate)`, the drop of a held child records exactly `(SignalTarget::Group(pid), Signal::Kill)` and ends the child, and `wait_ready` returns only after a whole answer: a listener of the test closed its first connection without an answer and answered the second one (finding 16 of design review 2).
- After that, the sender of `Sandbox` once, again on `/bin/sleep 2` that the test started and held: `terminate` returned an `Output` without an exit code, the drop of a held child left no process, and a child that had exited with 4 was collected by `wait_exit` with that code. No other real signal was sent in this session, and none to an id that was not a child the test held.
- Cases 44 and 45 against a harness without the look at the state: with the two checks `is_held` removed from `Daemon`, case 44 failed with the record `[(Process, Terminate), (Group, Kill)]` and case 45 with `[(Group, Kill)]`. The sender only recorded, so nothing was signalled. The file was restored and compared byte for byte.
- The six workflow texts of `support.rs` read with `serde_saphyr` as `pero_contracts::workflow::Workflow`: the five that must run have exactly the members `format`, `name` and `steps` and a step with `id`, `run` and `timeout`, with the commands of the table (`noop` reads as the text `true`), and `bad` is refused.

### For the developer and the reviewer

- **Where the rule of H15 lives.** `child.rs` holds the state and is the only file that calls `try_wait` and `wait`; each of the two calls is the right side of the assignment that writes the state, for a status and for an error alike. `Daemon::signal` in `daemon.rs` is the one function that passes a signal to the sender; it looks at the state first and builds the target from `HeldChild::pid`, which is `Child::id()` read in `HeldChild::spawn`. `system_sender` is the only place that names `send_signal`.
- **The watchdog in `Sandbox::run`.** `wait_for` panics by itself (H1), and H6 asks `run` to kill and collect its child before the panic goes on. So `run` catches the panic of `wait_for`, calls `Child::kill` and `Child::wait` through `HeldChild::kill_and_collect`, and resumes the panic. Nothing else is caught.
- **The output files** of `Sandbox::run` and of a `Daemon` are in a folder `output` of the sandbox, next to `spaces`, `apps` and `clock`. H4 does not name it; H6 says “files of the sandbox”.
- **`StateDocs::read`** reads regular files only; a symbolic link is not followed and not read. **`tree`** leaves out a file that disappears between the listing and the read, and panics for any other failure to read a file.
- **`http_request`** refuses an answer whose header has more than 65 536 bytes; nothing in the specification sends one.
- **The sender is `Send`**, so a `Daemon` can move to another thread; the specification does not ask for it and nothing depends on it.
- **Sockets of the tests.** Cases 40 and 43 bind their listener at `socket()` of a `Sandbox`: that is a path in a temporary folder that does not exist and is at most 100 bytes long, so the cases do not depend on the length of the system temp folder.
- **Case 14** checks that `env` of the invocation holds `PATH` and `PERO_RUN_ID` with their values, not that it holds nothing else, as the case says (“holds”) and decision D5 asks: 200 adds variables.
- **Case 22** sends the body `REQ` with the five `POST` requests and no body with the one `GET`.
- **Case 39** runs the executable through `Sandbox::run`, as every `pero` process of a test is run (H15: no `Command::status`).
- **Case 42** does not look at the result of its write and of the shutdown of the writing side: the expectation is about the read alone, and a daemon may close before it has taken the bytes.
- **Drop order.** In every test the `Daemon` is declared after its `Sandbox`, so it is stopped before the folder goes.

### Leftover

- `target/020-acceptance/` in the task worktree, under the ignored `target/` folder: the outputs of the commands above, the three scratch files (`scratch.rs`, `scratch_wf.rs`, `daemon.rs.orig`) and the folder `ps/` with three small text files of a shell check of the `ps` commands. They go away with the next `cargo clean` of the worktree or with the worktree itself; no `rm` was run.
- Nothing outside the worktree, and nothing in the source tree.

No process was left running: `pgrep -fl "pero daemon|pero wrapper"` and `pgrep -fl "/bin/sleep 2"` found nothing after the last run.

## Development, iteration 1

Implemented sections 4 to 6 of the specification in the four crates of section 9. No file under `tests/acceptance/` was touched: `git diff --exit-code cf6f9efa3815a146eafe633f81bacc8a5dfe52c4 HEAD -- tests/acceptance/` prints nothing. No acceptance test defect and no contradiction between the frozen tests and the specification was found.

### What was done

- `pero-workflow`: `parse` and `ParseError` (`src/lib.rs`).
- `pero-wrapper`: `src/document.rs` (`StepStart` and the private document), `src/launcher.rs` (`Launcher`, `StartedStep`, `StartError`, `WaitError`), `src/command.rs` (`WrapperArgs`, `run_wrapper`, `WrapperError`), `src/tests.rs`, and the fixture `tests/fixtures/record-wrapper.sh` (executable bit set in git).
- `pero-api`: `src/server.rs` (`Listener`, `BindError`, `Dispatch`, `answer`, `serve`, `ServeError`), `src/client.rs` (`Client`, `ClientError`), `src/cli.rs` (`RunArgs`, `run`, `CliError`), `src/tests.rs`.
- `pero`: `src/main.rs` (the top-level command, the clock, the one runtime, the exit codes, the chain of an error), `logger.rs`, `settings.rs`, `store.rs`, `engine.rs`, `backend.rs`, `daemon.rs`, `src/tests.rs`, and the fixture `tests/fixtures/silent-wrapper.sh` (executable bit set in git).

The public items are exactly those of sections 5.2 to 5.6. Product code sends no signal: there is no call of `send_signal`, `kill`, `start_kill` or `kill_on_drop` in the four crates.

### Decisions the specification leaves to the code

None of them is visible in a seam.

- **The order in `Launcher::start`.** The document is written as JSON before the wrapper is started, so `StartError::Encode` means that nothing runs. After the spawn the order is that of W1: the start of the process, the write, the close.
- **Connections of `serve`.** They are tasks of a `tokio::task::JoinSet` that `serve` owns, so they end when `serve` returns (T8: requests in flight get no answer). The `select!` of `serve` is biased and looks at `shutdown` first.
- **The target given to `route`** is `Uri::to_string()` of the request, which for the origin form of a request line is the path and the query as they were sent.
- **A status that is no HTTP status.** If a `Dispatch` returns a number that `hyper` cannot send (below 100 or above 999), the server answers 500 with an `internal` error. No statement covers it; T5 holds for every status that can be sent.
- **A status of `sh` with neither a code nor a signal** cannot come from a wait; it would be written as `Exit::Signaled { signal: 0 }`.
- **The detail of a lost attempt** is one of: `the wrapper process ended without a step result`; `the step result does not read: <chain>`; `the step result is for the attempt <n> of the step <step> of the run <id>`; `cannot read the step result: <error>`. Line breaks are replaced by spaces.
- **`internal` messages of the backend** are the chain of the error that failed (`cannot create the folder <path>: …`, `cannot write the file <path>: …`), `cannot read the workflow file <path>: …`, and `no free run id was found for the workflow <name> in 16 draws`.
- **A run folder is taken by creating it** (`create_dir`, where “exists already” means draw again), so two requests cannot take the same id.
- **Test hook.** `Backend` has one field under `#[cfg(test)]`, the task of the run that was started last, so that cases 75 and 77 to 80 can let it finish without waiting for time.
- **The command descriptions** in `pero --help` are the documentation comments of the three variants; the one of `wrapper` is hidden.

### An observation about a message of section 5.7

The start of the daemon gives `cannot read the host name` followed by its cause. `pero_platform::HostNameError::Os` has the same text, so for that variant the line reads `pero: cannot read the host name: cannot read the host name: <error of the system>`. The code follows section 5.7 as written. Nothing tests it, and 300 owns the module.

### Kind U cases and their tests

| Case | Test |
| --- | --- |
| 50 | `pero-api` `tests::bind_creates_a_socket_for_the_user_alone_and_refuses_a_path_that_exists` |
| 51 | `pero-api` `tests::a_request_that_route_refuses_is_answered_without_the_dispatch` |
| 52 | `pero-api` `tests::a_routed_request_is_dispatched_once_and_its_answer_is_passed_on_unchanged` |
| 53 | `pero-api` `tests::a_body_beyond_the_limit_is_too_large_and_the_limit_itself_is_passed_on_whole` |
| 54 | `pero-api` `tests::answer_reads_the_request_calls_the_backend_and_writes_its_result` |
| 55 | `pero-api` `tests::a_connection_carries_several_requests_and_connections_do_not_wait_for_each_other` |
| 56 | `pero-api` `tests::serve_returns_and_removes_the_socket_file_when_shutdown_completes` |
| 57 | `pero-api` `tests::bytes_that_are_not_http_leave_the_server_serving` |
| 58 | `pero-api` `tests::post_returns_the_answer_or_says_what_failed` |
| 59 | `pero-api` `tests::call_returns_the_answer_of_the_command_or_its_error` |
| 60 | `pero-api` `tests::run_prints_the_run_id_alone_and_does_not_hide_a_failure` |
| 83 | `pero-api` `tests::a_connection_is_used_again_after_a_refused_request_with_a_body` |
| 61 | `pero-wrapper` `tests::the_wrapper_writes_the_result_of_a_command_that_exits` |
| 62 | `pero-wrapper` `tests::the_command_gets_its_folder_its_environment_and_its_own_process_group` |
| 63 | `pero-wrapper` `tests::a_command_that_cannot_be_started_is_reported_as_not_started` |
| 64 | `pero-wrapper` `tests::an_input_that_holds_no_step_starts_nothing_and_writes_nothing` |
| 65 | `pero-wrapper` `tests::start_runs_the_executable_as_the_wrapper_and_hands_the_step_over` |
| 66 | `pero-wrapper` `tests::an_executable_that_does_not_exist_gives_a_spawn_error` |
| 67 | `pero-workflow` `tests::parse_returns_what_serde_saphyr_reads_and_wraps_its_error` |
| 68 | `pero` `logger::tests::a_record_is_one_line_with_the_clock_time_and_debug_is_not_written` |
| 69 | `pero` `tests::the_top_level_command_has_three_commands_and_refuses_a_wrong_usage` |
| 70 | `pero` `settings::tests::the_settings_come_from_the_environment_and_the_first_bad_one_is_named` |
| 71 | `pero` `tests::a_socket_path_that_exists_ends_the_start_before_anything_is_created` |
| 82 | `pero` `tests::a_data_root_that_cannot_be_created_ends_the_start_and_removes_the_socket_file` |
| 72 | `pero` `tests::every_command_but_run_start_is_answered_unavailable` |
| 73 | `pero` `tests::a_caller_without_a_user_is_unauthenticated` |
| 74 | `pero` `tests::a_space_or_a_workflow_that_is_not_there_is_not_found` |
| 75 | `pero` `tests::a_workflow_that_the_stub_cannot_run_is_unavailable` |
| 76 | `pero` `tests::a_parameter_that_the_workflow_does_not_have_is_invalid` |
| 77 | `pero` `tests::a_run_is_recorded_before_the_answer_and_before_its_task_runs` |
| 78 | `pero` `tests::a_run_id_that_is_taken_is_drawn_again_and_at_most_16_times` |
| 79 | `pero` `tests::a_wrapper_that_cannot_be_started_fails_the_step_and_the_run` |
| 80 | `pero` `tests::a_wrapper_that_leaves_no_result_loses_the_step_and_the_run_needs_attention` |
| 81 | `pero` `engine::tests::an_attempt_ends_as_the_table_of_the_specification_says` |

Beyond the cases:

- Design review 2, finding 17 (P3): case 51 also sends `POST /v1/nope` with 1 048 577 bytes and expects 404, and a target with a query.
- Design review 2, finding 16 (P3), the half that belongs to `pero`: `tests::a_shutdown_that_is_complete_already_ends_the_start_cleanly` runs the start from step 3 with a `shutdown` that is complete already. The harness half of that finding and finding 18 are not the developer’s.
- `pero-api` `tests::every_command_of_the_table_reaches_the_dispatch` and `pero` `tests::the_chain_of_an_error_names_every_source`.

Case 81 has four inputs for “no usable result”: the three of the case and a result file that cannot be read. Its run end is taken at a later time than T0, to show that the end of the run comes from the clock and the end of the attempt from the result.

No unit test sleeps or reads real time. Case 55 waits for the first request to reach the dispatch by yielding to the runtime until the recording shows it, which is a wait for an event of the same process. The only processes that unit tests start are `/bin/sh` for the commands `exit 0`, `exit 3`, `echo …` and the command of case 62, and the two fixture scripts; each ends by itself at once, and nothing is signalled.

### Dependencies added to the manifests

All with `workspace = true`; each is in `[workspace.dependencies]` and in section 8.

- `pero`: `clap`, `getrandom`, `log`, `pero-api`, `pero-contracts`, `pero-platform`, `pero-workflow`, `pero-wrapper`, `serde_json`, `thiserror`, `tokio` (`rt`, `time`, `signal`, `macros`). Dev: `tempfile`.
- `pero-api`: `bytes`, `clap`, `http-body-util`, `hyper` (`server`, `client`), `hyper-util`, `log`, `pero-contracts`, `serde_json`, `thiserror`, `tokio` (`rt`, `net`, `macros`). Dev: `pero-platform`, `tempfile`.
- `pero-wrapper`: `clap`, `pero-contracts`, `pero-platform`, `serde`, `serde_json`, `thiserror`, `tokio` (`rt`, `process`, `io-util`). Dev: `tempfile`, `tokio` (`macros`).
- `pero-workflow`: `pero-contracts`, `serde-saphyr`, `thiserror`.

Nothing of section 8 was left out and nothing beyond it was needed.

`Cargo.lock` changed. `cargo update` was not run: the first build after the manifests changed ran once with `--offline` in place of `--locked`, which resolved the new packages from the local registry cache; every command after that ran with `--locked`. Added packages, all brought in by the dependencies above: `atomic-waker`, `bytes`, `clap`, `clap_builder`, `clap_derive`, `clap_lex`, `futures-core`, `http`, `http-body`, `http-body-util`, `httparse`, `httpdate`, `hyper`, `hyper-util`, `mio`, `signal-hook-registry`, `socket2`, `strsim`, `try-lock`, `want`, `wasi`. The other changes are the dependency lists of the four workspace crates and of `tokio`. No package that was in the file changed its version.

### How it was checked

On macOS (aarch64), Rust 1.101.0, each command with a time limit of ten minutes and its output under `target/dev-020/`:

- `scripts/check.sh`: ends with `all checks passed`. Unit tests: `pero` 17, `pero-api` 13, `pero-wrapper` 6, `pero-workflow` 1, `pero-contracts` 143, `pero-platform` 31. Acceptance: the library 3, `skeleton` 43, `contracts_api` 85, `contracts_foundation` 92, `contracts_state` 50, `contracts_step_log` 57, `contracts_workflow` 74, `platform` 64. None failed.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: passes.
- `cargo build --workspace --locked`: passes without a warning.
- `cargo test -p pero-acceptance --lib --test skeleton --locked --no-fail-fast`, five runs in a row: 3 and 43 passed in each, no test ever failed.
- The unit tests of the four crates, ten runs in a row: no test ever failed.
- Nothing ran on Linux. Case 43 and the Linux branch of the platform module first run in GitHub Actions.

The binary was not started by hand; it ran only through the acceptance tests and the unit tests.

### For the reviewer and the integration tester

- Case 91: `cargo test -p pero-acceptance --lib --test skeleton`. Case 92: `git diff --name-only main...HEAD`. Case 93: `cargo tree -p pero -e normal -f '{p} {f}'`; the line of `tokio` shows `io-util, macros, net, process, rt, signal, sync, time` and their helpers (`sync` is turned on by `hyper`), and the line of `hyper` shows `client, http1, server`.
- Case 94: `crates/pero/src/main.rs`, the function `run`. Case 95: `current_exe` is called once, in `daemon::run`; `std::env::var_os` only in `main.rs`, in the closure `env` that the daemon and the settings read through (`clock_from_env` of `pero-platform` reads `PERO_TEST_CLOCK` itself). Case 96 and 105: `crates/pero/src/daemon.rs`, `run` for steps 1 and 2 and `start` for steps 3 to 5; the log line of D5 is written after `serve` has returned, so after the socket file is removed.
- Case 97: `crates/pero-api/src/server.rs`: `connection` reads the caller once; `respond` reads the body with `read_body` before any answer on all four paths.
- Case 98: `backend.rs` (`internal`, `store_failed`, the `spawn_local` at the end of `handle`) and `engine.rs` (`Engine::run` logs at `error`, the `warn` after `wait`, `end_attempt`).
- Case 99: the writers are `store::write_bytes` and `store::write_state` in `pero`, and the end of `run_wrapper` in `pero-wrapper`.
- Case 104: `crates/pero-wrapper/src/launcher.rs`, `Launcher::start`, and the `match status.code()` in `command.rs`.

### Leftover

- `target/dev-020/` in the task worktree, under the ignored `target/` folder: the outputs of the commands above. It goes away with the next `cargo clean` or with the worktree; no `rm` was run.
- Nothing outside the worktree and nothing in the source tree.

No process was left running: `pgrep -fl "pero daemon|pero wrapper"` found nothing after the last run.

## Code review, iteration 1

The review is `code-review-1.md`: approved, 0 P0, 0 P1, 0 P2, 8 P3 for the backlog. Nothing in the source tree was changed, and no file under `tests/acceptance/` was touched.

### How it was done

- `scripts/check.sh`, the clippy run for the Linux target and `cargo build --workspace --locked` ran in the task worktree.
- Mutants and probes ran in a copy of the tree, made with `git archive HEAD` under `target/cr1-020/ws`, with its own target folder. Only product code was changed there, one change at a time, and each file was put back after its run. The harness was never changed, and no mutant and no probe sends a signal: the only signals were those of the unchanged harness for daemons it held.
- Mutant Y (the data root is not created) made the unit test of case 82 wait for ever, as finding 5 of the review describes. That one test process, started by this session in the copy of the tree, was stopped by its own process id after its command line was checked. Nothing else was signalled by this session.

### Leftover

No `rm` was run.

- `target/cr1-020/` in the task worktree, under the ignored `target/` folder, 4 MB: the outputs of the commands (`check.log`, `clippy-linux.log`, `build.log`, `tree.txt`, `main-lock-names.txt`, `base-unit.log`, `base-acc.log`, `probe.log`, `probe2.log`), `mutants/` with the change and the test output of each mutant, `stress/` with the twenty loaded runs, and `ws/`, the copy of the tree with the two probe files `tests/acceptance/tests/probe.rs` and `tests/acceptance/tests/probe2.rs`. The build output of the copy was cleared with `cargo clean` inside it. The rest goes away with the next `cargo clean` in the worktree or with the worktree.
- In the system temp directory, which this session cannot delete from: `/private/tmp/claude-502/s/192299795534/scratchpad/cr1/runmut.sh` (the script that ran one mutant) and `/private/tmp/claude-502/s/192299795534/scratchpad/fds-baseline.txt` (ten bytes). The other files of that `cr1` folder are dated four hours before this session started; it did not make them and did not touch them.
- Nothing in the source tree.

No process was left running: `pgrep -fl "pero daemon"`, `pgrep -fl "pero wrapper"` and `pgrep -fl "cr1-020/ws"` found nothing after the last run.

## Integration, iteration 1

Result in `integration-1.md`.

### Leftover

- `/tmp/pi.axId`: the temporary folder of the pass by hand (spaces, apps and data roots and the captured outputs). Left in place, no `rm` was run.
- `target/integration-020-1/` in the task worktree, under the ignored `target/` folder: the command outputs and the scratch target folders `load-target` and `load-target-release` of the load builds. They go away with `cargo clean` or with the worktree.

No process was left running: `pgrep -fl "pero daemon"` and `pgrep -fl "pero wrapper"` found nothing after the last run.

## Development, iteration 2

Closes F1 of `integration-1.md` (P1, specification M3 and section 7) and changes nothing else.

### What was done

- `crates/pero/src/main.rs`: `main` no longer calls `Cli::parse()`. It collects the arguments and calls the new private function `parse(&[OsString]) -> Result<Cli, clap::Error>`, and on an error calls `clap::Error::exit`, which is what `Cli::parse()` did: the message to standard error and exit code 2 for a wrong usage, standard output and 0 for the help and the version.
- `parse` is `Cli::try_parse_from` plus one addition. When the error has the kind `ValueValidation` (a value that the parser of an argument refuses, here `SpaceName` and `WorkflowName`) and carries no usage, it puts the usage of the command the arguments name into the error (`ContextKind::Usage`), so `clap` itself renders it in its usual place, between the error line and the hint. The command is found by walking the arguments from the top-level command down through the commands they name. Every other answer of `clap` passes through untouched.
- No public item, no seam of `pero_api::cli`, no message that the specification fixes and no manifest changed. `Cargo.lock` is unchanged.
- `crates/pero/src/tests.rs`: two unit tests.
  - `tests::a_refused_name_is_a_wrong_usage_that_shows_the_value_and_the_usage`: for `run Demo hello`, `run demo Hello` and `run demo "Hello World"`, the answer has exit code 2, goes to standard error only (`use_stderr`, so standard output is empty), holds the refused value in quotes and the line `Usage: pero run <SPACE> <WORKFLOW>`. It was run once with the addition switched off and failed there (the assertion on the `Usage` line); it passes with the fix.
  - `tests::the_other_answers_of_the_parser_are_unchanged`: for no command, `frob`, `--frob`, `run demo`, `run a b c`, `daemon x`, `wrapper x`, `--help` and `--version`, the answer of `parse` has the same text as that of `Cli::try_parse_from`, the expected exit code (2, or 0 for the help and the version) and the expected stream, and every wrong usage contains `Usage`.

### The three inputs after the fix

Each: exit code 2, standard output 0 bytes, standard error as shown.

```text
$ pero run Demo hello
error: invalid value 'Demo' for '<SPACE>': the space name "Demo" has the character 'D' at position 0: a name is made of a to z, 0 to 9, '-' and '_', and starts with a letter or a digit

Usage: pero run <SPACE> <WORKFLOW>

For more information, try '--help'.

$ pero run demo Hello
error: invalid value 'Hello' for '<WORKFLOW>': the workflow name "Hello" has the character 'H' at position 0: a name is made of a to z, 0 to 9, '-' and '_', and starts with a letter or a digit

Usage: pero run <SPACE> <WORKFLOW>

For more information, try '--help'.

$ pero run demo "Hello World"
error: invalid value 'Hello World' for '<WORKFLOW>': the workflow name "Hello World" has the character 'H' at position 0: a name is made of a to z, 0 to 9, '-' and '_', and starts with a letter or a digit

Usage: pero run <SPACE> <WORKFLOW>

For more information, try '--help'.
```

### How it was checked

- The binary of 6787327/d5a6a89 and the new binary were run on 17 command lines (`target/dev-020-2/probe.sh`, outputs `before.txt` and `after.txt`): no command, `frob`, `--frob`, `run`, `run demo`, `run a b c`, `run --frob`, `daemon x`, `wrapper x`, `--help`, `--version`, `run --help`, `help`, `help run` and the three refused names. The only differences are the three added `Usage` blocks above (and the program name in the old outputs, because the old binary was run from a copy named `pero-before`). Exit codes and streams are the same everywhere.
- `scripts/check.sh`: exit 0, "all checks passed"; the crate `pero` has 19 unit tests (17 before). Output in `target/dev-020-2/check.log`.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0, no warning (`clippy-linux.log`).
- `cargo build --workspace --locked`: exit 0, no warning (`build.log`).
- `git diff --exit-code cf6f9efa3815a146eafe633f81bacc8a5dfe52c4 HEAD -- tests/acceptance/` prints nothing.
- No daemon was started.

### For the reviewer

- In the usage that `parse` adds, the program name is always `pero`, the name of the command. In the usages `clap` adds itself it is the file name of the executable, which is also `pero` unless somebody renames the binary. P3 at most; the specification writes `Usage: pero run <SPACE> <WORKFLOW>`.

### Leftover

- `target/dev-020-2/` in the task worktree, under the ignored `target/` folder: the logs, the probe script, a copy of the old binary (`pero-before`) and a copy of `main.rs`. It goes away with `cargo clean` or with the worktree.

## Code review, iteration 2

The review is `code-review-2.md`: approved, 0 P0, 0 P1, 0 P2, 4 new P3 for the backlog. F1 of `integration-1.md` is closed. Nothing in the source tree was changed, and no file under `tests/acceptance/` was touched.

### How it was done

- `scripts/check.sh`, the clippy run for the Linux target and `cargo build --workspace --locked` ran in the task worktree.
- The old binary (`main.rs` and `tests.rs` of `d5a6a89`), the new binary and the mutants were built in a copy of the tree, made with `git archive HEAD` under `target/cr2-020/ws`, with its own target folder `target/cr2-020/scratch-target`. Only `crates/pero/src/main.rs` and `tests.rs` of the copy were replaced, one change at a time, and the copy was put back to the sources as committed after the last run.
- The binaries were run by hand on 61 command lines with an empty environment and standard input from `/dev/null`. No daemon was started by hand: no line can start one. The acceptance tests of `skeleton` ran in the copy against two mutants and once more against the restored copy; their daemons were started and ended by the unchanged harness. This session sent no signal.

### Leftover

No `rm` was run.

- `target/cr2-020/` in the task worktree, under the ignored `target/` folder, 96 MB: the outputs of the commands (`check.log`, `clippy-linux.log`, `build.log`), the scripts `probe.sh`, `mutants.sh` and `mutate.py`, the answers of the binaries (`before.txt`, `after.txt`, `mutD.txt`, `mutF.txt`), the logs of the mutants, five copies of the binary (`oldbin/`, `newbin/`, `mutD/`, `mutF/`, `renamed/`), `old-src/` with the two versions of the two changed files, and `ws/`, the copy of the tree. The build output of the copy was cleared with `cargo clean` (`scratch-target`). The rest goes away with the next `cargo clean` in the worktree or with the worktree.
- In the system temp directory, which this session cannot delete from: `/tmp/cr2-020.dLjr2Z`, about 1 MB, the two output files of every command line of the probe for the four binaries.
- Nothing in the source tree.

No process was left running: `pgrep -fl "pero daemon"`, `pgrep -fl "pero wrapper"` and `pgrep -fl "cr2-020"` found nothing after the last run.

## Integration tests, iteration 2

The result is `integration-2.md`: approved. F1 of `integration-1.md` is fixed; nothing failed, nothing was flaky. Nothing in the source tree was changed, and no file under `tests/acceptance/` was touched.

### Leftover

No `rm` was run.

- `/tmp/pj.Lhah`, about 44 KB, in the system temp directory: the spaces, apps and data roots of the pass by hand, the daemon's pid and outputs, and the client outputs.
- `target/integration-020-2/` in the task worktree, about 140 KB, under the ignored `target/` folder: the logs and the outputs of the three refused names. It goes away with `cargo clean` or with the worktree.

No process was left running: the one daemon started by hand, 95948, ended on one `kill`, and `pgrep -fl "pero daemon"` and `pgrep -fl "pero wrapper"` found nothing afterwards.

## Publish, attempt 1

Done by the developer session with the step “publish”. No product code and no test was changed.

- `git fetch origin`, then `git merge origin/main`: main was still 7e5a6b6, the commit the branch is based on, so the merge answered “Already up to date” and the head stayed e4665d9.
- `scripts/check.sh`: green, “all checks passed”; 681 tests passed, 0 failed, 0 ignored, the 43 skeleton tests among them.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: green.
- `cargo build --workspace --locked`: green.
- Frozen acceptance tests: `git diff --exit-code cf6f9ef HEAD -- tests/acceptance/` printed nothing, and `git diff --name-status origin/main...HEAD -- tests/acceptance/` listed exactly the 17 files of this task (2 changed, 15 added).

### Leftover

No `rm` was run. `target/publish-020/` in the task worktree, under the ignored `target/` folder, holds the output of the commands above. It goes away with `cargo clean` or with the worktree.

## Publish, update with main 58cbdbb

The first push put 94c4d29 on origin and opened pull request 12. In its first run the job `check (ubuntu-latest)` passed, which was the first run of this code on Linux; the job `check (macos-latest)` was still waiting for a runner when main moved.

Main moved to 58cbdbb: pull request 11 makes the pull request check Linux only and moves macOS to a nightly run. Main asks for a branch that is up to date, so the branch was updated once more. No product code and no test was changed.

- `git merge origin/main`: a clean merge commit, ece1489. It brought only main's change: `.claude/agents/developer.md`, `.github/workflows/check.yml`, `.github/workflows/check-macos.yml`, `CLAUDE.md`, `docs/kickoff.md` and `docs/open-questions.md`.
- `scripts/check.sh`: green, “all checks passed”; 681 tests passed, 0 failed, 0 ignored.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: green.
- `cargo build --workspace --locked`: green.
- Frozen acceptance tests: no difference since cf6f9ef, and the same 17 files compared with main.

### Leftover

No `rm` was run. `target/publish-020/` holds the output of these commands too.
