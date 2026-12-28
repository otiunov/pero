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
