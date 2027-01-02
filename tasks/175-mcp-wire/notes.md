# 175-mcp-wire: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md` and this file. `docs/open-questions.md` was not edited: the main session records the assumptions of section 12 of the specification.

### Where the questions of the task are answered

| Question | Place in `spec.md` |
| --- | --- |
| The variant, its place, its help line, its usage, and `pero --help` after the change | Section 5.1, MW1, MW2, MH1 to MH4 |
| The frozen help tests and whether one must change | Section 3: none changes |
| What the arm passes; the client; the clock | Section 5.3, D4, D6, D7, MW3 |
| The socket not there, and a daemon that does not answer, at the start and in the middle | MD1 to MD5, each with its place in 153 |
| The exit codes | D10, ME1 to ME6 |
| That standard output stays clean, and how a test proves it | D11, D12, MO1 to MO6, section 8 |
| The acceptance cases | `test-cases.md`, cases 1 to 18 |
| What the task does not do; `pero-api` | Section 1, D17: nothing changes in `pero-api` |
| Notes for 300 and for later wiring tasks | Section 11, “Rows for the board” |
| Assumptions, and what the person should see | Sections 12 and 13 |

### For the design reviewer

Four things are put to the reviewer plainly, because each is a choice and not a consequence:

1. `tests/acceptance/src/lib.rs` is a frozen file of earlier tasks and gains two lines (section 3, CV12). The same was ruled for 166 (its design review 1, ruling 2).
2. The comment of `Daemon::signal` in the frozen `tests/acceptance/src/daemon.rs` calls it “the one function that passes a signal to the sender”. `Conversation::terminate` becomes a second one. The file is not touched (section 3).
3. Case 17, the log level `trace`, is frozen before the binary reads the setting, so today it repeats case 11 (D12, A1).
4. CV11, the lock around the making of the pipes and the start, narrows the window of 166 (design review 1, P3-8) inside the new file and does not close it.

### What was run

Everything below ran in a scratch copy of the tree of the task branch, never in the crates of the worktree and never in the main checkout. `<scratch>` is `target/design1-175` in the worktree, which git ignores. Every cargo command had `CARGO_TARGET_DIR=<scratch>/build` and `CARGO_NET_OFFLINE=true` in front and ran in `<scratch>/tree` with `--offline --locked`. The machine: macOS 27.3 (arm64), the pinned toolchain. Nothing ran on Linux.

The copy:

- `git archive --format=tar --output=<scratch>/tree.tar HEAD`, unpacked with `tar -xf` into `<scratch>/tree`.
- In the copy: the product change of sections 5.1 to 5.3 of the specification in `crates/pero/src/main.rs`; the line `mcp` in the list of unit case 37 and one test that prints the texts of the parser in `crates/pero/src/tests.rs`; a draft `tests/acceptance/src/conversation.rs` with five unit tests and the two lines in `tests/acceptance/src/lib.rs`; a target `tests/acceptance/tests/mcp_wire_probe/main.rs` with twelve tests that start a real `pero mcp` process through the draft, using the frozen `tests/acceptance/tests/mcp/support.rs` by its path.

The runs, in this order, with the file of `<scratch>/out` that holds the output:

1. `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first: 1 passed (`01-case67.txt`).
2. `cargo test -p pero probe_175 -- --nocapture`: the helps, the wrong usages and the two error lines of section 5 (`02-unit-probe.txt`).
3. `cargo test -p pero`: 41 passed, the 40 of main with only the list of unit case 37 edited, and the printing test (`03-unit-all.txt`).
4. `cargo test -p pero-acceptance --lib conversation -- --nocapture`: the unit tests of the draft (`04-harness-probe.txt`).
5. `cargo test -p pero-acceptance --test mcp_wire_probe -- --nocapture --test-threads=1`: nine process tests, eight passed; the one that failed named a tool that does not exist, `secret_list`, a mistake of the probe (`05-process-probe.txt`, 1.3 MB because the failed comparison printed a long value).
6. The same target for the corrected test and for a test against a `pero daemon` process (`06-process-probe-2.txt`).
7. `cargo test -p pero-acceptance --no-fail-fast --lib --test skeleton --test api_server --test cli --test cli_wire --test mcp --test ops_wire_prune --test ops_system_space --test mcp_wire_probe`: the unit tests of the harness 17 passed; `api_server` 48, `cli` 54, `cli_wire` 27, `mcp` 93, `ops_system_space` 41, `ops_wire_prune` 47, `skeleton` 42, and the ten process tests, all passed (`07-frozen-with-change.txt`).
8. The draft changed so that `start_unread` closes the reading end before the start, and two more process tests (the stub engine with `workflow_apply`; a test clock file that is not there with the input left open): all passed (`08-process-probe-3.txt`).
9. One more unit test of the draft for the expectations of the cases 20, 21 (c), 24, 26 and 27, then the unit tests of the harness (18 passed) and the twelve process tests (12 passed) once more, with the tests of each program in parallel (`09-probes-parallel.txt`).
10. `cargo clean` with `CARGO_TARGET_DIR=<scratch>/build`: removed 18 287 files, 2.9 GiB (`10-clean.txt`).

What the runs showed is listed in section 14 of the specification.

The `pero` binary was never started by hand: every process of it was started by a test through `Sandbox` of the harness, in a temporary folder of that test. `ls -d ~/.pero` was run at the start and at the end: the folder does not exist.

### What was only read

- On main `18b3f04`: `CLAUDE.md`, `.claude/agents/designer.md`, the sections of `docs/concept.md` on the architecture, the supervision of the daemon, the API and MCP, and the build plan; `tasks/153-mcp/` (the specification whole, the test cases, the design review 1, the code review 1, the integration report); `tasks/166-cli-wire/` (the specification whole, the test cases, the two design reviews); the rows of 175 and of 300 on the board.
- The code: `crates/pero/src/` (`main.rs`, `tests.rs`, `logger.rs`, `settings.rs`), `crates/pero-api/src/mcp.rs` with its modules, `client.rs` and `lib.rs`, the level of the log in `crates/pero-config/src/`, the manifests.
- The harness: every file of `tests/acceptance/src/`.
- The frozen targets: `skeleton` (the help case), `cli_wire` (whole), `mcp` (`support.rs`, `stub.rs`, `no_answer.rs`), the source guard of `ops_wire_prune`.
- `docs/later.md` was not read: no decision of this task depends on a later feature.

While this design was written, main moved by one commit, `a2f0d1e` (204-engine-cancel). It changes `crates/pero-engine`, two acceptance targets of the engine and the folder of its task, and nothing in `crates/pero`, in `crates/pero-api` or in `tests/acceptance/src/`. The branch was not updated with it, and nothing of this design rests on a file it touches.

Not verified: see section 14 of the specification.

### What is left on disk

In the worktree, below `target/`, which git ignores. Nothing of it can be removed without `rm`, so it stays:

- `target/design1-175/tree/`: the scratch copy of the tree with the prototype, about 33 MB.
- `target/design1-175/tree.tar`: the archive it was unpacked from, 33 MB.
- `target/design1-175/out/`: eleven files, the outputs above and `board-175.txt`, the rows of the board that were read with `git grep`.

The build folder `target/design1-175/build/` is gone: `cargo clean` removed it whole. Nothing was written outside the worktree but the temporary folders of the tests, which the tests removed.

### Refused commands, and slips

- No command was refused.
- One command was wrong and did nothing: `cargo test … p07 p10 -- …` gave two test names in front of `--`, which cargo does not take; it was run again with the names behind `--`.
- No `rm`, no `kill`, no push, no switch of a branch, and nothing as root.

## Acceptance tests

Step 2a, from the specification and the test cases that design review 1 approved. The branch was first updated with main `b160ce5` by an ordinary merge, which was clean (commit `bc74d10`). No product code was written, and no file of `crates/` was changed on the branch.

While the step ran, main moved once more, to `57ee0d5` (167-cli-run-changes). The branch was not updated with it. That commit changes `crates/pero-api/src/cli/`, unit tests of `pero-api`, one line of the frozen `tests/acceptance/tests/cli/arguments.rs` and adds the target `cli_run_changes`; it changes nothing in `crates/pero`, in `tests/acceptance/src/` or in the target `mcp`. Every comparison below is with main `b160ce5`, so `git diff origin/main` shows the files of 167 too until the branch is updated; `git diff b160ce5 -- tests/acceptance` shows the nine files of this step and nothing else.

### The files

These are the files of the freeze record (design review 1, ruling 1). Nothing else below `tests/acceptance/` changed, `tests/acceptance/Cargo.toml` included: Cargo finds the target by its folder, so the manifest needed no line.

| File | State | Tests |
| --- | --- | --- |
| `tests/acceptance/src/conversation.rs` | New: the type `Conversation` | 9 unit tests (cases 19 to 27) |
| `tests/acceptance/src/lib.rs` | Two added lines, `mod conversation;` between `clock` and `daemon`, and `pub use conversation::Conversation;` between the exports of `clock` and of `daemon`. `git diff --numstat` gives `2 0` | None |
| `tests/acceptance/tests/mcp_wire/main.rs` | New: the rules of the target and its modules | None |
| `tests/acceptance/tests/mcp_wire/support.rs` | New: the conventions that are new with this task | None |
| `tests/acceptance/tests/mcp_wire/help.rs` | New | 4 (cases 1 to 4) |
| `tests/acceptance/tests/mcp_wire/lines.rs` | New | 4 (cases 5 to 8) |
| `tests/acceptance/tests/mcp_wire/talks.rs` | New | 4 (cases 9 to 12) |
| `tests/acceptance/tests/mcp_wire/ends.rs` | New | 5 (case 13, and the two forms of the cases 14 and 15) |
| `tests/acceptance/tests/mcp_wire/process.rs` | New | 3 (cases 16 to 18) |

The target `mcp_wire` has 20 tests for the 18 acceptance cases. The unit tests of the harness are 22: the 13 of main and the 9 of `conversation.rs`.

### The test of each case

| Case | Test |
| --- | --- |
| 1 | `help::case_01_the_help_of_pero_lists_mcp_behind_prune_and_in_front_of_help` |
| 2 | `help::case_02_the_help_of_mcp_in_three_forms_is_an_answer_of_the_parser` |
| 3 | `help::case_03_an_argument_behind_mcp_is_a_wrong_usage_before_anything_is_done` |
| 4 | `help::case_04_the_option_config_twice_with_mcp_is_a_wrong_usage` |
| 5 | `lines::case_05_an_input_that_has_ended_is_the_code_0_and_nothing_written` |
| 6 | `lines::case_06_three_answers_are_heard_while_the_input_is_open_and_no_daemon_is_asked` |
| 7 | `lines::case_07_a_last_line_without_a_line_feed_is_answered_with_one` |
| 8 | `lines::case_08_a_line_that_is_no_message_does_not_end_the_process` |
| 9 | `talks::case_09_a_legacy_conversation_against_the_stub_engine` |
| 10 | `talks::case_10_a_modern_conversation_against_the_stub_engine` |
| 11 | `talks::case_11_one_request_reaches_the_daemon_for_each_call_and_none_for_anything_else` |
| 12 | `talks::case_12_a_message_that_is_longer_than_a_pipe_holds_passes_whole_both_ways` |
| 13 | `ends::case_13_a_daemon_that_comes_and_goes_between_the_calls` |
| 14 (a) | `ends::case_14_form_a_a_termination_signal_ends_a_call_that_waits_for_its_answer` |
| 14 (b) | `ends::case_14_form_b_a_termination_signal_ends_a_bridge_that_waits_for_a_line` |
| 15 (a) | `ends::case_15_form_a_an_output_that_nobody_reads_is_one_line_and_the_code_1` |
| 15 (b) | `ends::case_15_form_b_an_output_that_nobody_reads_does_not_fail_what_writes_nothing` |
| 16 | `process::case_16_a_test_clock_that_is_not_there_ends_the_process_before_the_bridge` |
| 17 | `process::case_17_the_level_trace_changes_nothing_of_the_standard_output` |
| 18 | `process::case_18_a_call_is_answered_with_what_a_daemon_process_answers` |
| 19 | `conversation::tests::case_19_lines_pass_both_ways_while_the_process_runs_and_the_end_has_every_byte` |
| 20 | `conversation::tests::case_20_the_command_is_started_as_the_test_gave_it_and_the_end_has_its_code_and_streams` |
| 21 | `conversation::tests::case_21_start_unread_gives_an_output_that_nobody_reads` |
| 22 | `conversation::tests::case_22_terminate_hands_the_sender_the_process_and_the_termination_signal_once` |
| 23 | `conversation::tests::case_23_terminate_ends_a_process_that_waits_for_its_input` |
| 24 | `conversation::tests::case_24_a_command_of_the_cleanup_is_refused_before_a_start_and_holds_up_no_later_start` |
| 25 | `conversation::tests::case_25_line_panics_with_the_rest_when_the_output_ends_before_a_whole_line` |
| 26 | `conversation::tests::case_26_the_drop_ends_a_held_child_and_hands_the_sender_nothing` |
| 27 | `conversation::tests::case_27_a_send_behind_close_input_is_a_panic` |

The cases 28 to 33 belong to the developer, the cases 34 to 40 to the code reviewer, and the command cases 43 to 49 to the roles that their rows name. The command cases 41 and 42 were run here, as below.

### What the review asked of this step

- The module comment of `conversation.rs` names `terminate` as the second function of the harness that passes a signal to the sender of `daemon.rs`, and has the table of where the child is collected, in the form of H15 (P3-3).
- `terminate` looks at `HeldChild::is_held` first and hands the sender nothing for a collected child. The file does not hold the texts `send_signal`, `sleep` or `Child::kill`: it ends a child only through `HeldChild::kill_and_collect`, and `system_sender` of `daemon.rs` stays the only place that names `send_signal`.
- The two pipes, the file of the standard error, the two threads and the start of the child are under the one static lock `STARTING` (CV11). A poisoned lock is taken as it is, which unit case 24 holds.
- A row of the test cases wins over rule 5 (P3-5): the cases 2, 3, 15 and 16 end a conversation and do not make the check `ONLY`, because their rows name another standard output.
- Case 17 is written and kept (P3-2). Against the specification it shows what case 11 shows. It is not without teeth: see the numbers 66 and 67 of the faults below.

### How the tests were proved

The product change is not on the branch, so the proof ran against a stand-in of my own: a scratch copy of the tree of the branch under the ignored `target/acc-175/tree/` (`git checkout-index` of the merge commit, then the nine files of this step), in which `crates/pero/src/main.rs` got the smallest form of sections 5.1 to 5.3 of the specification: the variant `Mcp` with its doc comment behind `Prune`, the variant `CommandError::Mcp`, the arm of `reads_config`, and the arm of four statements. The stand-in also holds the seeded faults. A process fault is compiled in and switched by a number in the file `target/acc-175/fault.txt`, because the harness clears the environment of a process; without that file, as in the container, the number is 0 and no fault is on. Every cargo command there had `CARGO_TARGET_DIR=target/acc-175/build` and `CARGO_NET_OFFLINE=true` in front and ran with `--offline --locked`. The designer's prototype and the reviewer's probes were not read. The developer does not need the stand-in and should not read it.

The machine: macOS 27.3 (arm64) with the pinned toolchain 1.101.0; Linux in one container of `ubuntu:26.04` (aarch64, kernel 7.0.12-linuxkit, the same toolchain, 12 processors), as the ordinary user with the id 1001. The files of `target/acc-175/logs/` that hold the output are named in brackets.

On macOS:

1. Case 67 of `ops_wire_prune` alone and first, on the copy of the branch: 1 passed (`01`). Again on the copy with the stand-in (`05`).
2. Command case 42, before: the whole acceptance crate without the files of this step: 4012 tests in 79 targets, all passed (`02`). The doc test of `exe.rs` is not counted.
3. The target before development, with the harness file and without a product change: the 22 unit tests of the harness pass, the nine new ones at once, because they need nothing of the product; all 20 tests of `mcp_wire` fail, in 0.42 s (`03`). The reason is the one the test cases name: on the branch `mcp` is no command, so every `pero mcp` ends with the code 2 and `error: unrecognized subcommand 'mcp'`. The help cases fail on their first comparison, and a case with a conversation at its first `line()`, whose panic names the end of the output and shows that standard error. No case waits for the watchdog.
4. Command case 42, after: the whole crate with the nine files and no stand-in: 4041 tests in 80 targets; 4021 passed, and the 20 that failed are the 20 of `mcp_wire` (`04`). Compared by name with the run before: no test changed its result, none is gone, and the 29 new names are the 9 of `conversation.rs` and the 20 of `mcp_wire`.
5. Against the stand-in: the 22 unit tests and the 20 tests pass with the tests of a program in parallel (`06`), one at a time with `--test-threads=1` (`07`), and five more times in parallel (`08`).
6. Command case 41: the seven frozen targets against the stand-in keep their numbers: `skeleton` 42, `api_server` 48, `cli` 54, `cli_wire` 27, `mcp` 93, `ops_wire_prune` 47, `ops_system_space` 41, all passed (`09`, and once more at the end with the harness and the new target, `11`). `git diff b160ce5 -- tests/acceptance` names only the nine files of this step, so the diff of case 41 is empty.
7. `cargo clippy -p pero-acceptance --all-targets --offline --locked -- -D warnings` in the copy: no warning (`10`). `cargo fmt --all -- --check` in the worktree: clean.
8. `git grep -n -E 'pero_exe|get_program|get_envs|current_exe|Command::new' -- tests/acceptance/tests/mcp_wire` finds nothing (reading case 38). `conversation.rs` names `Command::new` three times, all in its unit tests: `/bin/cat`, `/bin/sh`, and the name `pero` of case 24, which is never started.

On Linux, one container run against the same copy with the stand-in, the source mounted read-only (`12`): case 67 alone first; the 22 unit tests; `mcp_wire` 20 passed in parallel and 20 passed one at a time; the nine unit tests of the conversation one at a time; five more rounds of both in parallel; then the seven frozen targets with 42, 48, 54, 27, 93, 47 and 41 tests. Everything passed, the signal and pipe cases included (14, 15, 21 to 23, 26). No `.pero` folder was in the home folder of that user at the start or at the end.

### The seeded faults

One at a time, in the scratch copy only; the gross one first. A run is the target `mcp_wire` on macOS, and for a fault of the harness the unit tests of the harness too. “Watchdog” marks a fault that a case shows only by the 60 seconds of `wait_for`.

Faults of the product, in the stand-in (`f-NN`):

| # | Fault | Cases that failed |
| --- | --- | --- |
| 1 | Gross: the arm returns at once and does nothing | 6 to 13, 14 (a), 14 (b), 15 (a), 17, 18 |
| 44 | A line of its own on standard output before the bridge | 5 to 13, 14 (a), 14 (b), 17, 18 |
| 45 | The error of the bridge is dropped, and the arm returns `Ok` | 15 (a) |
| 46 | `reads_config` answers `true` for `Mcp` | None: a survivor, see below |
| 47 | The variant `Mcp` in front of `Prune` | 1 |
| 48 | A handler for the termination signal that nothing acts on | 14 (a), 14 (b), by the watchdog |
| 50 | The arm connects to the socket at its start and fails without it | 5 to 8, 13, 14 (a), 14 (b), 15 (a), 15 (b) |
| 51 | A request of its own, `daemon_status`, at the start | 11, 12, 14 (a) |
| 52 | A record of the log at the start, which the logger writes to standard error | 5 to 13, 14 (a), 14 (b), 15 (a), 15 (b), 18 |
| 53 | The answers are held back until the input has ended | 6, 8 to 13, 14 (a), 14 (b), 15 (a), 17, 18, by the watchdog |
| 54 | Every line of the output ends with a carriage return and a line feed | 6 to 13, 14 (a), 14 (b), 17, 18 |
| 55 | The bridge is given an empty input and not the standard input | 6 to 13, 14 (a), 14 (b), 15 (a), 17, 18 |
| 56 | A failure of the bridge is the exit code 2 | 15 (a) |
| 57 | A line of its own on standard output behind the bridge | 5 to 13, 17, 18 |
| 58 | The end of the input is the exit code 1 | 5 to 13, 15 (b), 17, 18 |
| 59 | The standard input is read to its end before the clock is made | 6 to 13, 14 (a), 14 (b), 15 (a), 16, 17, 18; case 16 among them by the watchdog |
| 60 | The clock is made before the arguments are parsed | 2, 3 |
| 61 | The standard input is read to its end before the arguments are parsed | 2, 3, 6 to 13, 14 (a), 14 (b), 15 (a), 16, 17, 18; 2, 3 and 16 by the watchdog |
| 62 | A handler for the termination signal that ends the process with the code 0 | 14 (a), 14 (b) |
| 63 | The client is built on another socket path | 9 to 13, 14 (a), 17, 18 |
| 64 | The help line without its comma | 1, 2 |
| 65 | The command hidden from the help | 1 |
| 66 | At the level `trace`, a record of the log on standard output | 17 |
| 67 | No fault: at the level `trace`, a record of the log on standard error | None, as it must be: case 17 does not look at the standard error |

Faults of the harness, in the scratch copy of `conversation.rs`, switched by a variable of the test process (`h-NN`):

| # | Fault | Cases that failed |
| --- | --- | --- |
| 49 | `start_unread` keeps the reading end of the output | 21, and 15 (a) by the watchdog |
| 70 | `terminate` hands the sender the kill signal | 22 |
| 71 | `terminate` does nothing | 22; 23, 14 (a) and 14 (b) by the watchdog |
| 72 | `terminate` uses the sender of the system and not the one it was given | 22 |
| 73 | The drop hands the sender a signal | 26 |
| 74 | The drop does not end the child | 26 |
| 75 | `end` closes the input | None: a survivor, see below |
| 76 | `line` keeps the line feed | 19, 22 to 26, and 6 to 13, 14 (a), 14 (b), 17, 18 |
| 77 | `send` writes a carriage return in front of the line feed | 19 to 24, 26. No case of `mcp_wire`: the bridge reads such a line |
| 78 | The standard output of `end` has lost the lines that `line` returned | 19, 23, and 6 to 13, 14 (a), 14 (b), 17, 18 |
| 79 | The command is kept behind the start, so the harness holds ends of the pipes | 19, 20, 22 to 25, 27, and 15 cases of `mcp_wire`, by the watchdog |
| 80 | A poisoned lock is not taken | 24, and 21 in the same run |
| 81 | A second `close_input` panics | 19 |
| 82 | A `send` behind `close_input` is ignored | 27 |
| 83 | The environment of the command is cleared | 20, and 6 to 13, 14 to 18 |
| 84 | The standard error is not kept | 20, 21, 15 (a), 16 |
| 85 | `line` returns a part of a line that has no line feed yet | None in one run: a survivor, see below |
| 86 | `line` of an output that nobody reads does not panic | 21 |
| 87 | `end` hands the sender the termination signal | 20, 21, 22, 27, and 2, 3, 15 (a), 15 (b), 16 |
| 88 | `end` does not wait for the end of the output | None in one run: a survivor, see below |

### Survivors

- **Fault 46**, `reads_config` answers `true` for `Mcp`: no A case fails, as D3 of the specification and the row of fault 46 say. The developer's **unit case 29** is the only test that holds MC1 and MC2: `reads_config(&Commands::Mcp(McpArgs {}))` is `false`, and `--config` once with `mcp`, in its three forms, is the wrong usage with the text of the row.
- **`--config` once with `mcp`** (MC2) and **an input that cannot be read** (ME3) have no A case by design; unit cases 29 and 32 hold them. **The order of the variants** beyond what the help shows, and that only `wrapper` is hidden, is unit case 33; case 1 caught the faults 47 and 65.
- **Fault 75**, `end` closes the input (CV4, CV7): no test can show it without a wait that only the watchdog ends, because the right `end` waits for ever for a process that waits for its input. Left to **reading case 40**.
- **Faults 85 and 88**, a part of a line returned early (CV5) and an `end` that does not wait for the end of the output (CV7): both show only when the harness looks between two writes of the process, which no test can arrange without a pause. Unit case 19 sends `two\nthr` and then `ee\n` and the long line as the row says, and unit case 25 the rest `b`; in the run the bytes were always there in time, so the faults passed. Left to **reading case 40**: `line` returns only at a line feed or panics at the end, and `end` waits through `wait_for` for the end of the output.
- Not seeded, because no test of this step could tell: a `send_bytes` and a `close_input` that do not wait for their thread (CV3, CV4), a `terminate` for a collected child (no test can write that call, CV6), and the lock itself (CV11, whose window was never seen). Reading case 40 names them.

### Beyond the case texts

For the design reviewer to rule on before the freeze is recorded.

1. **The frozen `tests/acceptance/tests/mcp/support.rs` is included, not written anew.** `mcp_wire/main.rs` takes it in unchanged as the module `mcp_support`, with `#[path = "../mcp/support.rs"]` and `#[allow(dead_code)]`. This departs from D15 of the specification (“copied and not included”) and from the first sentence of “Conventions” of the test cases. It follows the instruction of the main session for this step: a new target takes earlier support files in unchanged with `#[path]`, never a copy. So `req`, `res`, `call`, `Canned`, `On`, `nobody`, `canned`, `stub`, `serve`, `TOOLS`, `I`, `ONE`, `E_PARSE`, `E_METHOD` and the rest are the helpers of 153 themselves, and a change of that frozen file, which only a specification review can make, reaches this target. `HELLO` and `BASE` are written anew in `mcp_wire/support.rs`, because the target `mcp` keeps them in `stub.rs`, a file of cases that cannot be included without its tests. If the reviewer rules for D15 as written, the change is a copy of the used helpers into `mcp_wire/support.rs` and the removal of three lines of `main.rs`; no test changes.
2. **Case 18 fails when it cannot judge.** The row asks that neither answer of the daemon is an error with the code `unknown_command` or `bad_request`. The test also fails, with “the case cannot judge”, when an answer that is not 200 does not read as an `ErrorBody`. It rests on the contract of the API, that every answer of the daemon that is not a success is an error body (153, DV2, and `SHOWS` of 166).
3. **Case 2, “the same standard output”**, is read as: equal to the standard output of the first form, `["mcp","--help"]`, of the same case.
4. **Case 1, the order of `prune`, `mcp` and `help`**, is read as: the three stand in this order among the first words of the lines, and other names may stand between them. This is weaker than “directly behind”, and is the text of the row; unit case 33 holds the exact list.
5. **Checks of a case's own premises**, which fail only for a mistake of the test and never for the product: `BIG` has more than 800 000 bytes (case 12); the text of a message that `say` sends has no line feed; nothing is at the path of `NO_CLOCK`.
6. **The thread of case 14 (a)** polls its listener through `wait_for` and gives up when the test has let go before a connection came, so a test that failed early leaves no thread that waits for the watchdog; a thread that ended with a panic fails the case. Both are rules 2 and 5 and assert nothing of the product.

Nothing else asserts more than its row and the rulings of the review.

### For the developer

- The names the tests use: the command `mcp` with no argument of its own; the texts `LINE` and `USAGE` of section 5.1; the exit codes 0, 1 and 2; `pero: cannot write the output: ` and `pero: cannot read the test clock file ` as the starts of the one line on standard error. From `pero-api` the tests use only what is on main.
- All 20 tests of `mcp_wire` fail on the branch until the variant is there, and none waits for the watchdog. With the change of section 5 they pass in under a second.
- A failing conversation case shows, in the panic of `line`, the bytes behind the last line and the standard error of the process so far.

### Slips, and refused commands

- No command was refused.
- To place the stand-in I read `crates/pero/src/main.rs` in the scratch copy. It is the merged code of 166 and holds nothing of this task; the tests rest on the specification alone.
- The outputs of the runs were summarised with `grep` and with two small scripts of my own (`compare.py`, `faults.py`), which read files and print, and not with the Read tool alone.
- The run of harness fault 79 lasted longer than the foreground limit of the tool and was moved to the background by it; its end was waited for by notification.
- No `rm`, no `kill`, no push, no fetch, no switch of a branch, nothing as root on the Mac. The `pero` binary was never started by hand. `ls -d ~/.pero` at the start and at the end: the folder does not exist.

### Leftovers

In the worktree, below the ignored `target/`. Only `rm` removes them, so they stay:

- `target/acc-175/tree/`: the scratch copy of the tree with the stand-in, sources only.
- `target/acc-175/logs/`: 59 files, the outputs named above (`01` to `14`, `f-NN`, `h-NN`).
- `target/acc-175/linux/`: the two scripts of the container run, `root.sh` and `user.sh`.
- `target/acc-175/compare.py`, `target/acc-175/faults.py`, `target/acc-175/fault.txt`.

The build folder `target/acc-175/build/` was cleared with `cargo clean` (7.0 GiB, and once more after the two last fault runs). In the build volume of the Linux container, `cargo clean` removed the build of this step (3.2 GiB); the empty folder `u175a` stays in the volume. Nothing was written outside the worktree but the temporary folders of the tests, which the tests removed, and that folder of the volume.

## Development 1

Development, iteration 1. The branch was first updated with main `57ee0d5` by an ordinary local merge, which was clean (`docs/open-questions.md` merged by union). Nothing was fetched and nothing was pushed. The designer's prototype, the reviewer's probes and the test author's stand-in (`target/design1-175`, `target/dr1-175`, `target/acc-175`) were not read.

### What was built, file by file

- `crates/pero/src/main.rs`, sections 5.1 to 5.3 of the specification, letter for letter:
  - the variant `Mcp(pero_api::mcp::McpArgs)` of `Commands`, behind `Prune` and in front of the hidden `Wrapper`, with the doc comment of section 5.1;
  - the variant `Mcp(#[from] pero_api::mcp::McpError)` of `CommandError`, `#[error(transparent)]`, behind `Cli`;
  - the arm `Commands::Mcp(_) => false` of `reads_config`, with the client commands;
  - the arm of `command`, the four statements of section 5.3 and nothing else, behind the arm of `Prune`;
  - one sentence in the module documentation: it names the command `mcp` and says that its standard output belongs to the protocol (WK3).
- `crates/pero/src/tests.rs`:
  - unit case 33: the line `mcp` in `COMMAND_NAMES`, behind `prune` and directly in front of `wrapper`; the test of unit case 37 of 166 compares the list and that only `wrapper` is hidden;
  - unit case 28: `the_command_mcp_parses_into_its_variant`;
  - unit case 29: `mcp_reads_no_configuration_and_refuses_the_option_config`, the one test that holds MC1 and MC2 (seeded fault 46);
  - unit case 30: `an_argument_behind_mcp_is_a_wrong_usage_with_the_text_of_the_parser`;
  - unit case 31: `the_helps_name_mcp_with_its_line`;
  - unit case 32: `the_errors_of_the_bridge_are_one_line_each`;
  - two lines of the module comment that say where the cases are.
- `tasks/175-mcp-wire/notes.md`: this section.

Nothing else changed: no file below `crates/pero-api/`, no contract type, no `Cargo.toml`, not `Cargo.lock`, not `crates/pero/src/prune.rs`, and no file below `tests/acceptance/`. No dependency was added. No task is proposed.

WK4 holds for the five new tests: none reads a variable of its process, starts a process, opens a socket or calls `command` with `Commands::Mcp`. WK6 holds: the text `"pero: ` stands once in `main.rs`, and `std::io::stdout()` is named only in the arms of `command` and in `prune.rs`. `settings::client(` stands once in `main.rs` (MW4).

### Departures from the specification

None. No statement of the brief differed from the specification.

Unit case 30 also asserts that no line of a wrong usage starts with `pero: `, which is MU1 and not in the row of the case.

### Acceptance test defects

None found. All 20 tests of `mcp_wire` pass unchanged.

### The runs

The outputs are in the ignored `target/dev1-175/`, under the names in brackets. Every cargo command had `--locked`.

On macOS 27.3 (arm64), with the pinned toolchain 1.101.0, in the worktree:

1. `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked`, alone and first: 1 passed (`01-case67.txt`).
2. `cargo test -p pero --locked`: 45 passed, the 40 of main and the five new ones (`02-unit-pero.txt`).
3. `cargo test -p pero-acceptance --locked --no-fail-fast --lib --test mcp_wire`: the unit tests of the harness 22 passed; `mcp_wire` 20 passed (`03-harness-mcp-wire-1.txt`).
4. `mcp_wire` a second and a third time: 20 passed each (`04-mcp-wire-2.txt`, `05-mcp-wire-3.txt`).
5. The frozen targets of section 3 of the specification: `skeleton` 42, `api_server` 48, `cli` 54, `cli_wire` 27 (`06-frozen-a.txt`); `mcp` 93, `ops_wire_prune` 47, `ops_system_space` 41 (`07-frozen-b.txt`). All passed, with their numbers.
6. `cargo fmt --all -- --check`: clean.
7. `scripts/check.sh`, whole: green, “all checks passed”; 109 lines `test result: ok` and no failed one (`08-check.txt`).

On Linux, one container `pero-linux-dev1-175` of `ubuntu:26.04` (aarch64, kernel 7.0.12-linuxkit, rustc 1.101.0), the source mounted read-only, the build in the folder `u175d` of the build volume, temporary folders on a memory file system, builds and tests as the ordinary user with the id 1001 (`09-linux.txt`):

1. `cargo clippy --workspace --all-targets --locked -- -D warnings`: no warning.
2. Case 67 of `ops_wire_prune` alone: 1 passed.
3. `cargo test -p pero --locked`: 45 passed.
4. The unit tests of the harness: 22 passed. `mcp_wire`: 20 passed with its tests in parallel, 20 one at a time (`--test-threads=1`), and 20 in parallel once more. The signal and pipe cases (14, 15, and 21 to 23 and 26 of the harness) are among them.
5. No `.pero` folder was in the home folder of that user at the start or at the end.

### What was not run

- The seven frozen targets and the whole `scripts/check.sh` on Linux: the container ran the linter, the unit tests of `pero`, the unit tests of the harness and `mcp_wire`, as the brief of this step asked.
- Linux on x86-64, which is what the check on GitHub runs.
- The seeded faults of the test cases 44 to 49, which are the code reviewer's.
- The `pero` binary by hand: never. Every process of it was started by a test through the harness.

`ls -d ~/.pero` on the Mac at the start and at the end: the folder does not exist.

### Leftovers

In the worktree, below the ignored `target/`. Only `rm` removes them, so they stay:

- `target/dev1-175/`: the nine output files named above, and `linux/` with the two scripts of the container run, `root.sh` and `user.sh`.

The build of the worktree itself in `target/` was not cleaned, as the brief asked. In the build volume of the Linux container, `cargo clean` removed the build of this step (9862 files, 3.5 GiB); the folder `u175d` stays in the volume with nothing of the build in it. No container is left.

### Refused commands, and slips

- No command was refused.
- One `grep` over the output of the check was written wrongly and read nothing; it was replaced by two counts.
- The outputs of the runs were read with `grep` for their result lines, and not with the Read tool alone.
- No `rm`, no `kill`, no push, no fetch, no switch of a branch, nothing as root on the Mac.

## Publish

Attempt 1, by a developer session whose only job was to publish. No code and no test was changed.

What was checked before the push:

- `git fetch origin`: `origin/main` is still 57ee0d5 and is an ancestor of the branch head ba27264, so nothing was merged and no check was run again. The last whole check is the one of integration 1.
- The working tree was clean.
- The freeze holds: `git diff --exit-code 940a607 HEAD -- tests/acceptance/src tests/acceptance/tests/mcp_wire` is empty.
- Against `origin/main` the branch changes nine files under `tests/acceptance/` and no other: `src/conversation.rs` (new, 755 lines), `src/lib.rs` (two added lines, `mod conversation;` and `pub use conversation::Conversation;`, nothing removed) and the seven new files of `tests/mcp_wire/`.
- The added lines of the whole diff against `origin/main` were searched for `/Users/`, `/home/` and `@`, and for the name of the local account: nothing was found.
- `ls -d ~/.pero` at the start: the folder does not exist.

The pushed head is the commit that adds this section, on top of ba27264. The push is the one push of the task, without force. The pull request and the result of the check on GitHub are in the final message of the session and on the board, because nothing is committed after the push.

Leftovers: `target/publish-175/` in the worktree, below the ignored `target/`, with the diff that was searched and the body of the pull request. Only `rm` removes it, so it stays.
