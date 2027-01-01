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
