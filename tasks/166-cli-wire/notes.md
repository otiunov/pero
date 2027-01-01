# 166-cli-wire: notes

## Design 1

Written on main `d19ed58`. The files of the design are `spec.md` and `test-cases.md` of this folder and the section `## 166-cli-wire` of `docs/open-questions.md`. That section stands behind the section of 152 and not at the end of the file, so that it meets no section that main appends there.

### The six points the design had to settle

1. **The four variants.** As section 5.9 of the 152 specification names them, each with the arm of `Run`; exit codes 0, 1 and 2 (spec 5.1, CM1 to CM7).
2. **As processes.** The help, a wrong usage with the code 2 before the clock is created, `--config`, a rejected reload with the code 1, a pipe and a pipe that nobody reads (spec HP, WU, CF, SO).
3. **The error line.** One function, `error_line`, for every command (spec 5.2, EL1 to EL6). The three raw texts of the daemon are the cases 16, 17 and 18.
4. **The help line of `pero run`.** `Starts a run of a workflow and prints its run id, or with --json the answer of the daemon` (D7).
5. **A real daemon.** Section 8 of the specification has both lists.
6. **Size.** One pull request; no split and no proposed row (section 10).

### The frozen error lines

No frozen test changes. Four frozen targets look at an error line of the binary, two more than the row names: `skeleton` (020), `ops_wire_prune` (233), `api_server` (150) and `cli` (152). None compares a text with an unsafe character, and `safe_text` returns every other text as it is. Section 3 of the specification has the cases. It was read first and then run.

### What was run

Everything ran in a scratch copy of the tree of main `d19ed58`, made with `git checkout-index -a --prefix=target/design1-166/copy/`, with the build folder `target/design1-166/build`, on macOS 27.3 (arm64) with the pinned toolchain. Nothing ran in the tracked tree. The disk had 88 GiB free.

The prototype in the copy: the four variants, their arms with one function for the client, their arms of `reads_config`, `error_line` and the new help line of `pero run` in `crates/pero/src/main.rs`; one unit test in `crates/pero/src/tests.rs` for the unit cases 36 and 37; a draft of `tests/acceptance/src/piped.rs` with its two lines in `lib.rs`; and a target `cli_wire` with ten checks and a copy of the helpers of the target of 152.

| What | Result |
| --- | --- |
| `cargo build -p pero --locked` | Built |
| The helps of `pero`, of the four and of `run`, by hand | The texts and the usages of section 5.3 of the specification |
| Five wrong usages by hand, and one with the character U+001B in a space name | Code 2; the usages of section 5.3; `clap` repeats the character as it is, the message of the contracts escapes it (assumption A3) |
| The four against a `pero daemon` of a sandbox | Code 1, empty standard output, `pero: the skeleton does not serve the command <name>` |
| The four against the stub engine, text and `--json`; a rejected reload; an accepted reload and a second one | The texts of the test cases 6 to 11 |
| The three raw texts (version, member name, message) through `status`, `run`, `secrets` and `vars` | One line each, every unsafe character escaped, a backslash kept |
| A listener that accepts and does not answer | `pero: the daemon on the socket <path> did not answer the request /v1/daemon_status: connection closed before message completed`, one connection |
| No daemon | `pero: cannot connect to the daemon on the socket <path>: No such file or directory (os error 2)` |
| A body of 1 044 025 bytes through `run_piped`, as text and with `--json`, and into a file | 1 028 000 bytes of text, whole; the body and a line feed; the same text in the file |
| `run_closed_stdout`: a long and a short output, `status`, a rejected reload; a command with nothing to write; a command that fails | Code 1 and `pero: cannot write the output: Broken pipe (os error 32)`; code 0 and nothing; the line of the failure |
| The harness functions with `/bin/sh`: 300 000 bytes, a standard error and the code 3; a closed pipe with and without a write; a command of `pero prune` | All three results; the code 4, and `None` for the write; the refusal of 233 |
| A test clock path with unsafe characters, for `daemon`, `run`, `status` and `wrapper` | One escaped line each |
| `--config` twice and `--config` with one of the four, as processes | Code 2, the lines `TWICE` and `COMMAND` with the full usage |
| The comparison `SHOWS` of the test cases against the daemon and against the stub | The error side four times against the daemon; both sides against the stub |
| `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67`, alone and first | Passed |
| `cargo test -p pero-acceptance -p pero --locked --no-fail-fast` | 65 results, all `ok`: 33 unit tests of `pero`; `skeleton` 42, `ops_wire_prune` 47, `api_server` 48, `cli` 54; every other test program of the acceptance crate; the prototype target |
| The exact forms of the cases 8 (d), 13, 15 (b) and (c), 20, 27 (b) and 28 | As the test cases say |
| `error_line` of the four errors of unit case 36, and the list of the names of unit case 37, in one unit test of the copy | Passed, with the 33 others |

### Not verified

- Nothing ran on Linux, and no container was started. No case compares the text of a cause that the system gives, only the start of its line.
- The unit cases 31 to 35 were not written; 36 and 37 were, as one test. The existing unit tests of the crate passed with the product change.
- `scripts/check.sh`, the formatter and the linter were not run on the prototype: it is a draft and not the code of the task.
- The whole acceptance crate ran once, before `error_line` and the one function for the client were moved into functions of their own in the copy; after that move the unit tests of `pero` and the prototype target ran again, and the other targets did not.
- The seeded faults of the cases 47 to 50 were not seeded.
- Main moved to `d9a292e` (231) while the design was written. Its new acceptance target `ops_system_space` was read on that commit and not run with the prototype: it compares one standard error of a `pero` process, an empty one of a `pero prune` that succeeds, and no error line. Its 39 new lines of `docs/open-questions.md` stand in front of the section of 027, more than a hundred lines above the section of this task, so the two do not meet; the file has a union merge besides (`.gitattributes`).

### Slips of the rules

- Twelve processes of the prototype binary were started by hand outside a sandbox: six helps and six wrong usages. Each ended in the parser with the code 0 or 2, before the clock is created and before any setting is read, so none read a configuration, a socket or a folder. Every process that got past the parser was started by the harness in a sandbox of a test.
- One read-only `git grep` had its options in the wrong place and failed with a usage error of git; it was run again in the right form.

### What is left under `target/`

Nothing of it can be removed without `rm`, so it stays:

- `target/design1-166/copy/`: the scratch copy of the tree with the prototype.
- `target/design1-166/build-pero.log`, `proto-cli-wire.log`, `proto-case67.log`, `proto-acceptance.log`, `proto-edges.log`, `proto-mirror.log`, `proto-unit.log`, `proto-last.log` and `clap-esc.txt`: the outputs of the runs. They hold paths of the machine and are not for a commit.

The build folder `target/design1-166/build/` is gone: `cargo clean` removed it, 5.1 GiB.

`~/.pero` did not exist at the start and does not exist at the end. No `pero` process of the prototype is left.

## Design 2

After `design-review-1.md` (changes requested: one P2, eight P3). The decisions, the interface, the numbers of the statements and the numbers of the cases are those of design 1; one reading case was added as case 51.

### The findings and what changed

| Finding | What changed | Where |
| --- | --- | --- |
| P2-1: case 14 depends on which of two events comes first | The thread of case 14 reads one whole request, the head up to the empty line and the body of the length that the head names, and only then closes, without an answer. The expected column is unchanged. A rule for every acceptance case says it in general | `test-cases.md`: case 14, and the new rule under “Rules for every acceptance case”. `spec.md`: AD10, last sentence, for the tasks that repeat the form |
| P3-1: PH4 has no case, and half of PH5 has none | Taken. Reading case 51: `piped.rs` and the diff of `lib.rs` against PH1 to PH6. PH1 now says that the function drops the command after the start, and section 5.4 what the module comment says | `test-cases.md`: case 51. `spec.md`: PH1, section 5.4 |
| P3-2: a row of the daemon case must be answered the same twice | Taken. AD10 says it, and `SHOWS` says it for its rows. The side of RD2 in `SHOWS` now excepts a reload with a rejected entry, as RD2 does | `spec.md`: AD10. `test-cases.md`: `SHOWS` |
| P3-3: `ui` and `mcp` are clients outside the table of 152 | Taken. AD4 and AD5 speak of a command that builds a `Client`; CM7 and A8 say “every `Client` that the binary builds” | `spec.md`: AD4, AD5, CM7, A8. `docs/open-questions.md`: A8 |
| P3-4: the order of `install`, `ui` and `mcp`, and the list of case 37 | Taken. AD3 names the order behind `prune`: `install`, `ui`, `mcp`, and says which lines the wiring tasks share. AD9 and unit case 37 put the list one name to a line, as one text literal. Assumption A1 changed with it | `spec.md`: AD3, AD9, A1, section 11. `test-cases.md`: case 37. `docs/open-questions.md`: A1 |
| P3-5: the first line of `pero run --help` is held by a unit case only | Taken. Case 2 has three more rows: `pero run --help`, `pero run -h`, `pero help run` | `test-cases.md`: case 2 |
| P3-6: a help into a closed pipe is not named | Taken. EL5 says that a help into such a pipe exits with 0 and writes nothing, and SO3 points to it. The entry for the person has the sentence too. No case, because it is an answer of `clap` | `spec.md`: EL5, SO3. `docs/open-questions.md`: “a closed pipe” |
| P3-7: two conventions describe the helpers of 152 other than they are | Taken. The conventions say which names are constants and which are functions of `tests/acceptance/tests/cli/support.rs` (`me_seed()`, `team_seed()`, `same()`, `tail()`), that `unread` returns two texts, and that `UNSAFE_VARS` is a private constant of another file of that target | `test-cases.md`: “Conventions” |
| P3-8: the window of the closed pipe on macOS | No change was asked and none was made. Section 13 of the specification records the window and its cure, a harness task if it ever shows | `spec.md`: section 13 |
| Ruling 1: section 13 may drop its last entry | Done. Section 3 cites the run of the review (65 results, `ops_system_space` 41 of 41), and case 44 names the 41 tests | `spec.md`: sections 3 and 13. `test-cases.md`: case 44 |
| Ruling 8: two things that the list of section 8 misses | The list of eight entries is unchanged, because the line of the board for 300 names it. A paragraph behind it has the two: the records of the daemon's log are written raw, and a caller that is not the user of the daemon needs a second account | `spec.md`: section 8, section 11 |

Backlog after this: nothing of the list is left open. Two things are held by a reading only and by no test: the watchdog path of the harness functions (PH4), and that they leave the working folder of a command alone (PH5); both are in case 51.

### The other cases, checked for the pattern of P2-1

The pattern: a thread of a test that answers or closes before it has read the request, so that the order of two events decides the result.

- Case 14 was the only case with a thread that stands in for the daemon. It is changed.
- Cases 1 to 11, 13, 15 to 18, 20 and 22 to 27 use `Served` with a `Canned` or with the stub engine. That is the server of `pero-api`: it reads a request whole before it calls the `Dispatch`, and `Canned` records the request before it answers. So an assertion on the requests that a server got cannot come before the request.
- Cases 12 and 19 have nothing at the socket, and case 21 has a `pero daemon` process.
- `SHOWS` (cases 21 and 22) sends its own request and reads the answer to its end before it starts `pero`: one after the other.
- The last assertion of case 14, that no second connection waits, is made after the process has ended. A connection to a Unix socket is in the queue of the listener when `connect` returns, so every connection of a process that has ended is there to be found.
- Cases 23 to 27 and the unit cases 28 to 30: the reader of `run_piped` reads to the end of the pipe, which comes when the child has ended and the harness holds no writing end (PH1). The reading end of `run_closed_stdout` is closed before the start, so the first write of the child meets no reader whatever the order of anything else. What is left is the window of P3-8.
- The cases 1 to 5 end with an assertion that no request was sent. It is made after every process has ended, and a process that had sent a request would have waited for its answer, which the server gives after it has recorded the request.

### What the lines of the board rest on

The review wrote lines for the rows 172, 167 to 171, 153, 162, 232 and 300. What design 2 changed of the things they name:

- Section 7: AD3, AD4, AD5, AD9 and AD10 each gained sentences, as P3-2, P3-3 and P3-4 asked. Nothing was taken away. AD3 now names the order `prune`, `install`, `ui`, `mcp`; the lines of the board say “behind `prune` and in front of the hidden wrapper” and “the place of the variant (AD3)”, which stay true.
- Section 8: the list of eight entries is unchanged. A paragraph behind it names the two things that the line for 300 calls “beyond that list”.
- CM7: wider in its words, every `Client` of the binary and not only that of a client command. The line for 153 and the one for 162 already read it so.
- Unit case 33: unchanged. Unit case 37: the same list, and now the form of the list in the test, one name to a line.
- Cases 21, 26 and 27: unchanged. `SHOWS`, which case 21 uses, gained a guard for a reload with a rejected entry and the sentence on rows; no row of this task meets either.

### What was run

In a scratch copy of the tree of the branch (main `d19ed58` and the files of the design), made with `git checkout-index -a --prefix=target/design2-166/copy/`, with the prototype `crates/pero/src/main.rs` of design 1 copied over it and a probe target `tests/acceptance/tests/probe_d2/` added, with the build folder `target/design2-166/build`, on macOS 27.3 (arm64) with the pinned toolchain. Nothing ran in the tracked tree. The disk had 98 GiB free. Every `pero` process was started through `Sandbox`; none was started by hand.

| What | Result |
| --- | --- |
| `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67`, alone and first | Passed |
| Case 14 in its new form, 3 000 rounds with an `accept` that is polled through `wait_for` and 3 000 rounds with a blocking `accept`, the two at the same time | In all 6 000 rounds the thread read the whole request, `POST /v1/daemon_status HTTP/1.1` with the body `{}`; the code was 1 and the standard output empty; the line was `pero: the daemon on the socket <socket> did not answer the request /v1/daemon_status: connection closed before message completed`, the same cause every time; no second connection waited |
| `pero run --help`, `pero run -h`, `pero help run`, through `Sandbox::pero` | Code 0, an empty standard error, the first line is the help line of `run` of section 5.3, no line ends with `and prints its run id`, no `wrapper` |

The review had run the old form of case 14: 3 of 6 300 rounds without a request, and 244 of 300 with a blocking `accept`. The blocking `accept` is the hard case, and the new form passes it.

### Not verified

- Nothing ran on Linux, and no container was started.
- The whole acceptance crate was not run again in design 2: no product text and no harness text of the design changed, and the review ran it on main `d9a292e` with the product change (65 results, all `ok`).
- A help into a closed pipe was not run again: design 1 saw it in its prototype target, through `run_closed_stdout`, and the review saw it in its own run.
- The seeded faults of the cases 47 to 50 and the unit cases 31 to 35 stay as they were: not seeded, not written.

### Slips of the rules

None in design 2.

### What is left under `target/`

Nothing of it can be removed without `rm`, so it stays:

- `target/design2-166/copy/`: the scratch copy with the prototype `main.rs` and the probe target.
- `target/design2-166/case67.log`, `probe-1.log` and `probe-2.log`: the outputs of the runs. They hold paths of the machine and are not for a commit.

The build folder `target/design2-166/build/` is gone: `cargo clean` removed it, 1.8 GiB. `target/design1-166/` and `target/dr1-166/` were read and not written.

`~/.pero` did not exist at the start and does not exist at the end. No process of the scratch copy is left.

## Acceptance tests

Step 2a, from the specification and the test cases that design review 2 approved. The branch was first updated with main `d9a292e` by an ordinary merge, which was clean. No product code was written and no file of `crates/pero` was changed.

### The files

These are the files of the freeze record (design review 2, section 5). Nothing else below `tests/acceptance/` changed, `tests/acceptance/Cargo.toml` included.

| File | State | Tests |
| --- | --- | --- |
| `tests/acceptance/src/piped.rs` | New | 3 unit tests (cases 28 to 30) |
| `tests/acceptance/src/lib.rs` | Two added lines: `mod piped;` and `pub use piped::{run_closed_stdout, run_piped};` | None |
| `tests/acceptance/tests/cli_wire/main.rs` | New: the rules of the target and its modules | None |
| `tests/acceptance/tests/cli_wire/support.rs` | New: the support file of the target | None |
| `tests/acceptance/tests/cli_wire/help.rs` | New | 5 (cases 1 to 5) |
| `tests/acceptance/tests/cli_wire/answers.rs` | New | 6 (cases 6 to 11) |
| `tests/acceptance/tests/cli_wire/failures.rs` | New | 4 (cases 12 to 15) |
| `tests/acceptance/tests/cli_wire/error_line.rs` | New | 5 (cases 16 to 20) |
| `tests/acceptance/tests/cli_wire/daemon.rs` | New | 2 (cases 21 and 22) |
| `tests/acceptance/tests/cli_wire/pipe.rs` | New | 5 (cases 23 to 27) |

The target `cli_wire` has 27 tests, one for each acceptance case. Cargo finds the target by its folder, so `Cargo.toml` needed no entry.

### The test of each case

| Case | Test |
| --- | --- |
| 1 | `help::case_01_the_help_of_pero_lists_the_four_commands_in_their_order` |
| 2 | `help::case_02_each_of_the_four_and_run_has_its_help_in_three_forms` |
| 3 | `help::case_03_a_wrong_usage_of_the_four_has_the_code_2_and_the_answer_of_the_parser` |
| 4 | `help::case_04_a_space_that_is_no_name_is_shown_with_the_full_usage` |
| 5 | `help::case_05_the_option_config_twice_is_a_wrong_usage_with_the_full_usage` |
| 6 | `answers::case_06_status_writes_the_daemon_and_its_spaces_and_with_json_the_answer` |
| 7 | `answers::case_07_secrets_writes_one_name_on_a_line_and_with_json_the_answer` |
| 8 | `answers::case_08_vars_writes_one_name_and_value_on_a_line_and_no_unsafe_character` |
| 9 | `answers::case_09_reload_accepts_a_new_file_and_a_second_reload_says_that_nothing_changed` |
| 10 | `answers::case_10_a_reload_with_a_rejected_entry_writes_its_entries_and_exits_with_1` |
| 11 | `answers::case_11_each_command_sends_the_requests_of_its_function` |
| 12 | `failures::case_12_without_a_daemon_each_command_fails_with_one_line_that_names_the_socket` |
| 13 | `failures::case_13_an_error_of_the_daemon_is_the_one_line_also_with_json` |
| 14 | `failures::case_14_a_daemon_that_takes_the_request_and_does_not_answer_is_one_line` |
| 15 | `failures::case_15_an_answer_that_does_not_read_is_checked_against_the_version_of_the_daemon` |
| 16 | `error_line::case_16_the_version_of_another_daemon_is_escaped_in_the_line` |
| 17 | `error_line::case_17_the_name_of_a_member_that_the_daemon_sent_is_escaped_in_the_line` |
| 18 | `error_line::case_18_the_message_of_an_error_of_the_daemon_is_escaped_in_the_line` |
| 19 | `error_line::case_19_the_path_of_the_test_clock_is_escaped_for_every_command` |
| 20 | `error_line::case_20_a_line_without_an_unsafe_character_is_written_as_it_is` |
| 21 | `daemon::case_21_the_four_show_what_a_daemon_process_answers_and_do_not_disturb_it` |
| 22 | `daemon::case_22_the_same_comparison_takes_both_sides_against_the_stub` |
| 23 | `pipe::case_23_an_output_that_is_longer_than_a_pipe_holds_arrives_whole` |
| 24 | `pipe::case_24_the_long_output_is_the_same_with_json_and_into_a_file` |
| 25 | `pipe::case_25_a_rejected_reload_writes_its_entries_into_a_pipe_and_exits_with_1` |
| 26 | `pipe::case_26_a_command_that_writes_into_a_pipe_that_nobody_reads_fails_with_one_line` |
| 27 | `pipe::case_27_a_pipe_that_nobody_reads_does_not_touch_a_command_that_writes_nothing` |
| 28 | `piped::tests::case_28_run_piped_reads_a_long_output_whole_and_leaves_the_command_as_it_is` |
| 29 | `piped::tests::case_29_run_closed_stdout_gives_an_output_that_nobody_reads` |
| 30 | `piped::tests::case_30_both_functions_refuse_a_command_of_the_cleanup_before_a_start` |

The cases 31 to 43 and 51 belong to the developer and the code reviewer, and the command cases 46 to 50 to the roles that their rows name. The command cases 44 and 45 were run here, as below.

### What was run

Everything ran in a scratch copy of the tree of the branch, `target/acc-166/copy/`, made with `git checkout-index -a --prefix=target/acc-166/copy/` after the merge of main, with the build folder `target/acc-166/build`, on macOS 27.3 (arm64) with the pinned toolchain. The stand-in of the design is the prototype `crates/pero/src/main.rs` of design 2, copied over the file of the copy; it differs from the file of the branch by the change of the design and nothing else. Nothing of the stand-in is in the tracked tree. The disk had 96 GiB free at the first build and 84 GiB before the container run. Every `pero` process was started through `Sandbox` or through a command that `Sandbox::command` built; none was started by hand, and none with `prune`.

| What | Result |
| --- | --- |
| `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67`, alone and first, on each of the three states of the copy (the branch, the branch with the new tests, the stand-in) | Passed each time |
| Command case 45, before: the whole acceptance crate on the branch without the harness change | 3 274 tests, all `ok` |
| Command case 45, after: the whole crate with `piped.rs`, the two lines of `lib.rs` and the target `cli_wire`, without the stand-in | 3 304 tests. Every test that was there has the same result. The 30 new names are the 27 of `cli_wire` and the 3 of `piped.rs`. The 3 unit cases pass. All 27 cases of the target fail, as the next section says |
| The whole crate with the new tests against the stand-in | 3 304 tests, all `ok`: the 27 cases and the 3 unit cases pass, and so does every other target |
| Command case 44: the targets `skeleton`, `api_server`, `cli`, `ops_wire_prune` and `ops_system_space` with the stand-in | 42, 48, 54, 47 and 41 tests, all `ok`. No frozen file of them is changed: the branch differs from main below `tests/acceptance/` only by the files of the table above |
| The target `cli_wire` and the unit tests of the harness against the stand-in, three times more, and once with `--test-threads=1` | 27 of 27 and 13 of 13 each time |
| `cargo clippy -p pero-acceptance --all-targets --locked -- -D warnings` in the copy, and `cargo fmt --all -- --check` in the tracked tree | Clean |
| Linux: one container of `ubuntu:26.04` (kernel 7.0.12, arm64), the copy with the stand-in mounted read-only, the tests as an ordinary user: case 67 alone, the unit tests of the harness, `cli_wire` three times and once with `--test-threads=1`, and the five targets of case 44 | Case 67 passed; 13 of 13; 27 of 27 four times; 42, 48, 54, 47 and 41. No case answers differently on Linux than on macOS |

### The target before development

On the branch all 27 cases of `cli_wire` fail, because every case starts at least one of the four commands, which the binary does not have:

- Case 1: the help of `pero` lists none of the four.
- Cases 2 to 13, 15 to 18 and 20 to 27: `pero` answers a command of the four with `error: unrecognized subcommand` and the code 2, where the case expects another code, another text or a usage of the command.
- Case 14: the same answer, and nothing connects to the listener of the case. The thread of the case ends on the watchdog of `wait_for`, so on a binary without `status` this one case takes 60 seconds.
- Case 19: the rows `daemon` and `run demo hello` start commands that exist. They fail because the error line of today is written raw: the escape character, the override character and the line feed of the path are in the line as they are.

### The seeded faults

Each fault was put into the stand-in or into `piped.rs` of the scratch copy, one at a time unless the row says otherwise, and the target and the unit tests of the harness were run. The faults of the stand-in were switched by a number in a file of the scratch folder, so that one build served them all.

| Fault | Cases that fail |
| --- | --- |
| The error line without `safe_text` (command case 47) | 16, 17, 18, 19; case 20 passes |
| The error line escaped with `escape_debug`, which escapes more than `safe_text` | 18, 20 |
| The error line written twice | 10, 12 to 22, 25, 26, 27 |
| The error line starts with `error: ` | 10, 12 to 22, 25, 26, 27 |
| The error line goes to standard output | 10, 12 to 22, 25, 26, 27 |
| A failure exits with 2 | 10, 12 to 22, 25, 26, 27 |
| The arm of `reload` drops the error of its function (command case 48) | 10, 25, and 12, 21, 22, 26, whose rows of `reload` fail for another reason than a rejected entry |
| A reload with a rejected entry exits with 0 | 10, 25 |
| The arm of `reload` does not hand the space on | 11, 22 |
| The arm of `secrets` calls the function of `vars` | 7, 11, 15, 17, 20, 21, 22 |
| A closed pipe is answered quietly, with the code 0 | 26 |
| The output of `vars` is cut at 64 KiB | 23, 24 |
| A line feed is written behind every output of a success | 6, 7, 8, 9, 22, 23, 24, 27 |
| The clock is created before the arguments are parsed | 1, 2, 3, 4, 5 |
| A wrong usage of a value parser is left without its usage | 3, 4 |
| `--config` twice is accepted | 5 |
| `reads_config` answers `true` for `status` (command case 49) | None: see below |
| The old help line of `run` | 1, 2 |
| `run` stands in front of the four in the enum | 1 |
| `vars` is hidden from the help | 1 |
| Another help line for `secrets` | 1, 2 |
| The four variants are missing: the branch itself | 1 to 27 |
| `piped.rs`: the command is kept after the start, so the harness holds a writing end | 28, 23, 24, 25 |
| `piped.rs`: `run_closed_stdout` does not close the reading end (command case 50) | 29, 26 |
| `piped.rs`: `run_piped` clears the environment of the command | 28, 23, 24, 25 |
| `piped.rs`: `run_closed_stdout` does not take the standard error (in one run with the fault above; the two touch different functions) | 29, 26, 27 |
| `piped.rs`: the start does not go through `HeldChild::spawn` | 30 |
| `piped.rs`: `run_piped` starts its reader only after the process has ended (in one run with the fault above) | 28, 23, 24 |

27 faults besides the branch itself: 26 are caught, and every one of the 30 tests fails under at least one of them. One survives, as the design says it must: `reads_config` answering `true` for `status` changes nothing that an acceptance case can see, because a named configuration file is only refused or ignored; unit case 33 of the developer holds it (D9, command case 49).

Three faults of the harness end on the watchdog of 60 seconds (the kept command, the open reading end with a long output, the late reader). That is the watchdog ending a failing test; no passing run comes near it.

### What a later step must know

- The tests are frozen. The names of the four commands, their arguments and every text come from section 5 of the specification and from the 152 specification; the developer changes none of these files.
- `support.rs` of the target is its own copy of the helpers that the target `cli` of 152 has (`Canned`, `On`, `stub`, `canned`, `unread`, the seeds, the constants). The file of 152 is not touched and not shared.
- Every process of the cases 1 to 5 is started with `PERO_TEST_CLOCK` set to a file that is not there: a binary that creates the clock before it has parsed the arguments fails these cases with the line of the clock.
- Case 14: the listener does not block, so that `wait_for` can poll it; the connection is set to blocking. The thread reads to the empty line and then the body of the length that the header `content-length` names, with the name compared without regard to the case of its letters. A head that names no length has no body: the thread returns at the empty line (design review 2, P3-9). It writes nothing and closes by dropping the connection. The case joins the thread and only then looks for a second connection, with an `accept` that does not block.
- Case 21 asserts no side of `SHOWS`. If a daemon ever answers a row of it with a rejected reload, with the code `unknown_command` or `bad_request`, or with something that is no error body, the helper panics with “the case cannot judge”, as the conventions of the test cases say; no row of this task meets that.
- Case 30 builds its command as the case says, the program `pero` with the one argument `prune`, and also clears its environment and sets `PATH` to an empty temporary folder. A harness that had lost the refusal would then find no program to start, whatever is installed on the machine, and the case would fail on the other panic. The fault that bypasses `HeldChild::spawn` showed exactly that.
- Case 28 uses only what the shell has built in, so it does not depend on a `PATH`.
- `run_piped` starts its reader before the process and joins it after the process was collected, with a second `wait_for`. `run_closed_stdout` reads nothing. Both drop the command right after the start (PH1).
- The window of the closed pipe on macOS (design review 1, P3-8) did not show: case 26 and unit case 29 passed in every run, on macOS and on Linux.

### What a test could not hold as written

Nothing. Every acceptance case is held as its row says, with the additions named above for the cases 14 and 30, which narrow nothing.

### Slips of the rules

- To see that the stand-in is the branch plus the change of the design, `diff` was run between the prototype `main.rs` of design 2 and `crates/pero/src/main.rs` of the branch. Its output shows lines of the file of the branch, which is a file of the crate of the task. They are lines that the prototype, which the step was told to read, holds as well; nothing else of `crates/pero` was read.
- Four times a turn ended while a long run went on in the background, and the session went on when the run ended. During the first of these runs its output file was looked at a few times with `grep` and `tail`; nothing was polled in a loop.
- No `rm`, no push, no chained command besides `cd` in front of one `cargo` command, and no process stopped by name.

### What is left under `target/` and in the container volume

Nothing of it can be removed without `rm`, so it stays:

- `target/acc-166/copy/`: the scratch copy with the stand-in `main.rs`, the new tests and the two scripts of the Linux run, `acc-linux-root.sh` and `acc-linux-user.sh`.
- `target/acc-166/standin-main.rs`, `faults-main.rs`, `fault.txt` and `compare.py`: the stand-in, the stand-in with the switch of the faults, the switch, and the script that compares two outputs by test name.
- `target/acc-166/out/`: the outputs of the runs. They hold paths of the machine and are not for a commit.

The build folder `target/acc-166/build/` is gone: `cargo clean` removed it, 5.1 GiB. In the volume `pero-linux-target-137` the folder `/tgt/u166` is left with an emptied build folder `/tgt/u166/t`: `cargo clean` ran there at the end of the container run. The container was started with `--rm` and is gone. `target/design1-166/` and `target/design2-166/` were read and not written; `target/dr2-166/` was not opened.

`~/.pero` did not exist at the start and does not exist at the end, on the Mac and in the container. No process of the scratch copy is left.

## Development 1

Development, iteration 1, on the branch at `3ddb371` (main `d9a292e`). There is no code review and no integration report yet, so no finding was to close.

### What was done

The diff touches `crates/pero/src/main.rs`, `crates/pero/src/tests.rs` and this file, and nothing else (WK1). No dependency, `Cargo.toml` or `Cargo.lock` changed, and no file under `tests/acceptance/`.

`crates/pero/src/main.rs`:

- The variants `Status`, `Reload`, `Secrets` and `Vars` of `Commands`, with the argument types of `pero_api::cli` and the doc comments of section 5.1, in the order of CM6. The types of the enum are written with their paths, as section 5.1 shows them, so the imports of `RunArgs` and `WrapperArgs` went.
- The new help line of `pero run` (D7).
- `error_line`: `pero: `, `safe_text` of `chain`, a line feed. `main` writes it with one call. The text `"pero: ` stands once in the file.
- The private function `client`, which builds every `Client` of the binary. The text `settings::client(` stands once in the file (CM7). The arm of `Run` takes its client from it too.
- Four arms of `command`, each two statements: the client, and the function of `pero_api::cli` with the locked standard output, followed by `?`. The arm of `Run` has the same form now.
- Four arms of `reads_config`, all `false`; the `match` still has no wildcard.
- The module documentation names the four commands, the one place of the error line and the one place of the client (WK3).

The file was written against the specification line by line. It was then compared with the prototype of design 2: the code is the same but for the documentation, which the prototype did not have. The stand-in of step 2a was not used.

`crates/pero/src/tests.rs`, seven tests at the end of the file:

| Case | Test |
| --- | --- |
| 31 | `the_four_client_commands_parse_into_their_variants` |
| 32 | `a_wrong_usage_of_the_four_shows_the_usage_of_its_command` |
| 33 | `the_four_read_no_configuration_and_refuse_the_option_config` |
| 34 | `the_option_config_twice_with_one_of_the_four_is_refused_with_its_usage` |
| 35 | `the_helps_name_the_four_and_run_with_their_lines` |
| 36 | `the_error_line_is_one_line_that_a_terminal_may_show` |
| 37 | `the_commands_stand_in_the_order_of_the_help_and_only_the_wrapper_is_hidden` |

- Case 37 (design review 1, P3-4): the expected list is the constant `COMMAND_NAMES`, one text literal with one name to a line. The test also asserts that no command has an alias (CM1).
- Case 33 was checked with the fault seeded in the tracked file and taken out again: `reads_config` answering `true` for `Status` fails case 33 and no other of the 40 unit tests (command case 49), and `true` for `Vars`, the last round of the loop of the test, fails it as well. `Reload` and `Secrets` go through the same loop and were not seeded.
- Case 36 holds “the line feed is the only unsafe character” by comparing each line without its line feed with `safe_text` of itself, which returns a text unchanged only when it holds no unsafe character, and by looking for the three characters that the errors carry.
- None of the seven reads a variable of its process, starts a process, opens a socket or calls `command` with a client command (WK4).

### Departures from the specification

None.

### What a frozen test asks that the specification does not

Nothing. No acceptance test defect was found.

### What was run

On macOS 27.3 (arm64) with the pinned toolchain, in the task worktree. Every `pero` process was started by the harness.

| What | Result |
| --- | --- |
| `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67`, alone and first | Passed |
| `cargo test -p pero --locked` | 40 of 40: the 33 of before and the 7 new |
| `cargo test -p pero-acceptance --locked --test cli_wire`, three times, and once with `--test-threads=1` | 27 of 27 each time |
| `cargo test -p pero-acceptance --locked --lib` | 13 of 13 |
| The targets `skeleton`, `ops_wire_prune`, `api_server`, `cli`, `ops_system_space` | 42, 47, 48, 54 and 41, all `ok` |
| `scripts/check.sh` | The first run stopped at the formatter, on two places of the new tests; after `cargo fmt --all` the second run ended with `all checks passed`, with 4 463 Rust tests `ok`, none failed and none ignored |
| Linux: one container of `ubuntu:26.04` (kernel 7.0.12, arm64), the worktree mounted read-only, as an ordinary user: case 67 alone and first, `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`, the unit tests of `pero`, the unit tests of the harness, `cli_wire` | Passed; clean; 40 of 40; 13 of 13; 27 of 27 |

### Not run

- The whole test suite on Linux: only the lint and the three test programs above ran there.
- The seeded faults of the command cases 47, 48 and 50, which belong to the code reviewer.

### Slips of the rules

- The output of the first command, case 67, was written to `target/dev1-166-case67.log`, beside the scratch folder and not in it, because the folder did not exist yet. The file was moved to `target/dev1-166/case67.log` with `mv` right after.

### What is left under `target/` and in the container volume

Nothing of it can be removed without `rm`, so it stays:

- `target/dev1-166/`: the outputs of the runs (`case67.log`, `unit.log`, `seed-vars.log`, `seed-status.log`, `cli-wire-1.log` to `cli-wire-3.log`, `cli-wire-serial.log`, `harness-lib.log`, `frozen-five.log`, `check.log`, `linux.log`) and the two scripts of the Linux run, `linux-root.sh` and `linux-user.sh`. The outputs hold paths of the machine and are not for a commit.
- The build output of the worktree in `target/` was left for the code reviewer.

In the volume `pero-linux-target-137` the folder `/tgt/u166` is left with its build folder `/tgt/u166/t` emptied by `cargo clean` at the end of the container run. The container was started with `--rm` and is gone. The scratch of the earlier steps was read and not written.

`~/.pero` did not exist at the start and does not exist at the end, on the Mac and in the container.

## Publish

Publish, attempt 1, on the branch at `94d565e`. No code and no test changed in this step; this section is its only change.

- **Main was not merged.** After `git fetch origin`, `origin/main` is still `d9a292e`, which is the merge base of the branch. So nothing was merged, and no second whole check and no container run were made.
- **The runs the publish rests on** are those of integration 1 (`integration-1.md`), made at `95cb300`. The head `94d565e` differs from that commit only by `tasks/166-cli-wire/integration-1.md`, and this section adds only this file, so the tested tree of code and tests is the pushed one.
  - macOS: `scripts/check.sh` ended with `all checks passed`, 4463 tests passed, none failed, none ignored.
  - Linux, in a container: the linter over the whole workspace without a warning, and the tests of the whole workspace, 4460 passed, none failed, none ignored.
  - The target `cli_wire`: 27 of 27 in every run on both systems.
- **Confirmed before the push:**
  - The tree was clean.
  - `git diff --exit-code 3ddb371 HEAD -- tests/acceptance` exits 0.
  - Under `tests/acceptance/` the branch differs from `origin/main` only by `src/piped.rs` (new), two added lines of `src/lib.rs` (`mod piped;` and the `pub use` of its two functions) and the eight new files of `tests/cli_wire/`.
  - No added line of `git diff origin/main...HEAD` holds a path of the machine, an account name or an email address. The search found one line, the home folder of the container's user in `integration-1.md`, which is none of these.
  - `ls -d ~/.pero`: the folder does not exist.
- **Left under `target/`:** `target/publish-166/` with `branch.diff` (the diff that was searched) and `pr-body.txt` (the body of the pull request). Only `rm` removes them. The build output of the worktree was not cleared.

The push, the pull request and the result of the check on GitHub are in the final report of this step and not here, because nothing is committed after the push.
