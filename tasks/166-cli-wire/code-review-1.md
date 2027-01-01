Verdict: approved

# 166-cli-wire: code review 1

Reviewed: the local diff of main (`d9a292e`) against the task branch at `3cc36cd`. The product change is the one commit `3cc36cd` on the frozen tests of `3ddb371`: `crates/pero/src/main.rs`, `crates/pero/src/tests.rs` (unit cases 31 to 37) and `tasks/166-cli-wire/notes.md`.

No P0, P1 or P2 finding is open. Four P3 findings go to the backlog. `scripts/check.sh` is green on the tree as it is.

## Findings

### P0, P1, P2

None.

### P3, for the backlog

- **P3-1. No test holds that a source of the chain is escaped (EL1).** `crates/pero/src/tests.rs`, lines 1722 to 1789 (unit case 36), and the cases 16 to 19 of `tests/acceptance/tests/cli_wire/error_line.rs`: in every one of them the unsafe character stands in the text of the top error and never in a source. An `error_line` that escapes the top text and appends the sources raw passes all 40 unit tests and all 27 cases of `cli_wire` (seeded fault 7). The code is right: `safe_text` takes the whole `chain` (`crates/pero/src/main.rs`, line 127). Causes that name a value of a file exist, those of `pero_config::ConfigError`, which `pero prune` returns. Row 36 of `test-cases.md` asks for no such error, so the gap is one of the design and not of the developer; one more error in unit case 36, with the unsafe character in its source, closes it.
- **P3-2. No case sends `pero secrets` with something to write, or `pero run`, into a pipe that nobody reads (SO3, D10).** `tests/acceptance/tests/cli_wire/pipe.rs`, case 26: its rows are `vars` twice, `status` and `reload`. An arm of `Secrets` or of `Run` (`crates/pero/src/main.rs`, lines 320 to 323 and 328 to 331) that puts a buffer in front of the standard output, which swallows the failed write of a short output, passes every test: the unit tests, `cli_wire`, and for `run` the frozen targets `cli` and `skeleton` too (seeded faults 11 and 14). The same fault in the arm of `Status`, `Reload` or `Vars` fails case 26. The code is right. A row for the two belongs to a later wiring task, or to 300 when it decides the closed pipe (section 8, entry 8).
- **P3-3. Unit case 35 holds less of `pero run --help` than its row says.** `crates/pero/src/tests.rs`, lines 1707 to 1709: for `pero run --help` the test compares the first line and that the old ending is gone. Row 35 of `test-cases.md` counts that help among "the others", which hold their full usage and `--json`. HP3 asks for the line alone, so no statement is left without a test; the constant `USAGE_RUN` of the file (line 857) is there for the missing comparison.
- **P3-4. The comment above `Commands` is a doc comment, and `clap` reads it as a text of the help (HP4, AD2, section 5.1).** `crates/pero/src/main.rs`, lines 56 to 58. `clap` takes the doc comment of a `Subcommand` enum as the `about` of the command that holds it. Today the `about` of `Cli` (line 46) stands in front of it, so no help shows it, and unit case 35 and case 1 pass. The text holds the word `wrapper`: a probe in the scratch copy, with `about` and the doc comment of `Cli` taken out, gave exactly this text as the about of `pero`. Section 5.1 shows the enum without it. A plain `//` comment says the same and cannot reach a help.

## The eight points of the main session

1. **The error line.** Holds. `main` has one way out with a failure: `crates/pero/src/main.rs`, line 283, writes `error_line(&error)` with one `write_all` and returns `ExitCode::FAILURE`. `error_line` (lines 126 to 128) is `pero: `, `safe_text` of `chain`, one line feed. The text `"pero: ` stands once in the file. Every command, the four, `run`, `prune`, `daemon` and the wrapper, returns its error as a `CommandError` through `run` and `command`, and no arm writes an error itself. The other writers of standard error in the crate are the logger (`crates/pero/src/logger.rs`) and `clap` (`error.exit()`, line 277); both are raw by EL5, EL6 and A3, and neither carries a text of a daemon for a client command: `pero_api::cli` and `pero_api::client` hold no call of the `log` facade, and a record seeded into a client arm fails nine cases (fault 23). `main` returns an `ExitCode` and not a `Result`, so no `Debug` text of an error is printed. No panic path with a text of a daemon was found: the workspace lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented` and `unreachable`, the check is green, and the client functions write only through `safe_text` and `json_line`. A secret value has no way into the line: the commands handle names of secrets only (`SecretName`). What no test holds is in P3-1, and for `prune` and the wrapper the way through `main` is held by reading case 38 and, as a fault, by case 19 alone (fault 8).
2. **Output.** Holds. Each of the four arms, and the arm of `Run`, gives its function the locked standard output and nothing else (lines 312 to 331). Outside tests the crate writes to standard output only there and in `crates/pero/src/prune.rs` (untouched). A rejected reload writes its entries to standard output, the one line to standard error and ends with 1 (cases 10 and 25). A closed pipe ends with 1 and `pero: cannot write the output: ` (case 26); a full pipe gets the whole megabyte in order (cases 23 and 24). A function that wrote to standard error instead fails three cases (fault 13). See P3-2 for the two commands that case 26 does not name.
3. **Exit codes.** Holds. 0 and 2 come from `clap` alone (`error.exit()`), 1 from the one failing way out, 0 from `ExitCode::SUCCESS`. `parse` runs before the clock, the settings and the socket (lines 274 to 278, then `run`); cases 1 to 5 run with a clock file that does not exist and a server that records no request. A clock created before the parse fails cases 1 to 5 (fault 17); a wrong usage that ends with 1 fails cases 3, 4 and 5 (fault 22); a failure that ends with 2 fails 15 cases (fault 10).
4. **`reads_config`, `--config`, the client, the order, the help.** Holds. `reads_config` (lines 254 to 269) names the eight variants, has no wildcard and answers `false` for the four (CF1, AD4); each of the four arms turned to `true` fails unit case 33 and nothing else, as D9 says (faults 3 to 6). `--config` twice is refused first, with the usage of the command (unit case 34, case 5). The one private function `client` (lines 132 to 134) builds every `Client`; `settings::client(` and `Client::new(` stand once (CM7, AD5). The variants stand in the order of AD3 with the doc comments of section 5.1, which are the help lines of section 5.9 of the 152 specification; the help line of `run` is the one of D7; the usages are those of section 5.3. The wrapper is hidden and last, and no help holds `wrapper` (HP4). No command has an alias (unit case 37). See P3-4 for the comment above the enum.
5. **Nothing beyond the task.** Holds. For `run` the arm is the same three steps as before, written through `client`; for `prune`, `daemon` and the wrapper nothing changed but the error line, which is byte for byte the old one for a chain without an unsafe character (EL4, unit case 36 (a), case 20, and the five frozen targets). `CommandError` gained no variant. No manifest and no lock file changed. Nothing of 172, 153, 162 or 300 is in the diff.
6. **Code rules.** Holds. Outside tests the diff has no `unwrap`, `expect`, `panic`, `todo!`, `unimplemented!` or `unreachable!`, no `println!`, `eprintln!` or `dbg!`, no `unsafe` and no time outside the clock; the tests use `panic!` and none of the three denied macros. The linter of `scripts/check.sh` is clean.
7. **The tests as a product.** 36 faults seeded in a scratch copy, 33 caught, 3 survive (7, 11, 14; P3-1 and P3-2). The table is below. Unit cases 31 to 34, 36 and 37 are true to their rows, and 36 and 37 hold a little more (the whole line of (b); no alias). Unit case 35 holds less for `pero run --help` (P3-3). The list of case 37 is one text literal with one name to a line (`COMMAND_NAMES`, lines 1459 to 1468), as P3-4 of design review 1 and AD9 ask.
8. **The reading cases and the command cases of the code reviewer.** All hold; each is answered below.

## Reading cases

- **38.** Holds. `main` writes `error_line(&error)` with one call and exits with 1; `error_line` is `pero: `, `safe_text` of `chain`, a line feed; `"pero: ` stands once in the file; beside the logger and `clap` nothing of the crate writes to standard error.
- **39.** Holds. Each of the four arms calls the function of its own name with the client and the locked standard output and ends with `?`; the client of all five comes from `client`; `settings::client(` stands once; `reads_config` names every variant, has no wildcard and answers `false` for the four.
- **40.** Holds. The variants, their order and their doc comments are those of section 5.1; the module documentation names the four commands and the one place of the error line and of the client. The comment above the enum is an addition (P3-4).
- **41.** Holds. The developer changed `crates/pero/src/main.rs`, `crates/pero/src/tests.rs` and `tasks/166-cli-wire/notes.md` and nothing else. No dependency changed. `crates/pero/src/prune.rs` is untouched; no `.rs` file below `crates/pero` holds `use pero_ops` or `CARGO_BIN_EXE`; the crate has no library target.
- **42.** Holds. The search of 027 finds nothing in `tests/acceptance/tests/cli_wire`. The target builds no `Command` of its own; `tests/acceptance/src/piped.rs` builds commands only in its unit tests, on `/bin/sh` and, for the refusal of case 30, on the name `pero`, which is never started.
- **43.** Holds. None of the seven new unit tests reads `std::env`, starts a process, binds or connects a socket, or calls `command`.
- **51.** Holds. Standard input is `/dev/null`, standard output the writing end of a new pipe, standard error a temporary file; the start goes through `HeldChild::spawn`; the command is dropped after the start and before the first wait; a thread reads the reading end to its end and both waits go through `wait_for`; `run_closed_stdout` closes the reading end before the start and reads nothing; on the watchdog path the child is ended and collected before the panic goes on; neither function touches an argument, a variable or the working folder, sends another signal or sleeps outside `wait_for`; the module comment says how the rule of `lib.rs` is kept; `git diff main -- tests/acceptance/src/lib.rs` shows the two added lines and nothing else.

## Command cases

- **46.** Green. Case 67 ran alone and first and passed; then `scripts/check.sh` ended with "all checks passed": 4463 tests passed, 0 failed, 0 ignored.
- **47.** As expected: unit case 36 and the cases 16, 17, 18 and 19 fail, case 20 passes.
- **48.** As expected: the cases 10 and 25 fail; 12, 21, 22 and 26 fail too, because a `reload` that fails for another reason ends with 0 as well.
- **49.** As expected: unit case 33 fails and no acceptance case does.
- **50.** As expected: unit case 29 and case 26 fail; case 26 ends on the watchdog of the harness.
- **44**, which names the integration tester, was run as well: case 67 first, then `skeleton` 42, `api_server` 48, `cli` 54, `ops_wire_prune` 47 and `ops_system_space` 41, all green; `git diff --exit-code 3ddb371 HEAD -- tests/acceptance` is empty.

## Seeded faults

All in a scratch copy under `target/`, with a build folder of its own; the tracked tree was never changed. 30 faults chosen at run time by a switch in the scratch `main.rs`, 5 that need another build, 1 in the harness copy. The numbers 21, 24 and 29 were not used. "Unit" is a unit case of `crates/pero/src/tests.rs`, "case" an acceptance case of `cli_wire`.

| Fault | Statement | Fails |
| --- | --- | --- |
| 1. `error_line` without `safe_text` (command case 47) | EL1, D4 | Unit 36; cases 16, 17, 18, 19. Case 20 passes |
| 2. The arm of `Reload` drops the error (command case 48) | CM4, CM5, D3 | Cases 10, 12, 21, 22, 25, 26 |
| 3. `reads_config` true for `Status` (command case 49) | CF1, D9 | Unit 33 only |
| 4. `reads_config` true for `Reload` | CF1, D9 | Unit 33 only |
| 5. `reads_config` true for `Secrets` | CF1, D9 | Unit 33 only |
| 6. `reads_config` true for `Vars` | CF1, D9 | Unit 33 only |
| 7. Only the top text escaped, the sources raw | EL1 | **Nothing** |
| 8. `main` uses `error_line` for an error of `pero_api::cli` only | EL2, D4 | Case 19 only |
| 9. The line goes to standard output | EL2, SO1 | 15 cases: 10, 12 to 22, 25, 26, 27 |
| 10. A failure exits with 2 | CM4, D3 | The same 15 cases |
| 11. `secrets` through a buffer, so the failed write is lost | SO3, D10 | **Nothing** |
| 12. The arm of `Vars` calls `secrets` | CM3, D2 | Cases 8, 11, 15, 18, 21, 22, 23, 24, 26 |
| 13. `status` writes to standard error | CM3, SO1 | Cases 6, 22, 26 |
| 14. `run` through a buffer | SO3, D10 | **Nothing**, also in `cli` and `skeleton` |
| 15. A closed pipe answered quietly with 0 | SO3, D10 | Case 26 |
| 16. The answer of `clap` through `safe_text` | EL5, D5 | Cases 1 to 5 |
| 17. The clock created before the parse | WU2, HP5 | Cases 1 to 5 |
| 18. No line feed at the end of the line | EL1, EL3 | Unit 36; the same 15 cases |
| 19. A rejected reload leaves no line | CM5 | Cases 10, 25 |
| 20. Another escape than `safe_text` | EL1, EL4 | Unit 36; cases 18, 20 |
| 22. A wrong usage exits with 1 | WU1, D3 | Cases 3, 4, 5 |
| 23. A client command writes a log record | CM3, EL3 | Cases 6, 12, 13, 14, 15, 16, 21, 22, 26 |
| 25. `--config` twice refused behind the other refusals | CF3 | Unit 34 and two unit tests of 233; case 5 |
| 26. A refused value without the usage | WU3 | Unit 32 and three older unit tests; cases 3, 4 |
| 27. Every wrong usage gets the full usage | WU4 | Unit 32 and one older unit test |
| 28. `vars` through a buffer | SO3 | Case 26 |
| 30. `reload` does not hand the space on | CM3 | Cases 11, 22 |
| 31. The sources dropped from the line | EL1 | Unit 36; cases 12, 14, 19, 26 |
| 32. `status` through a buffer | SO3 | Case 26 |
| 33. `reload` through a buffer | SO3 | Case 26 |
| C1. A hidden alias on `status` | CM1, D1 | Unit 37 only |
| C2. Another help line for `vars` | HP1, HP2, D1 | Unit 35; cases 1, 2 |
| C3. The old help line of `run` | HP3, D7 | Unit 35; cases 1, 2 |
| C4. `run` in front of `vars` | CM6, D8 | Unit 37; case 1 |
| C5. The wrapper not hidden | HP4, CM1 | Units 35, 37 and a unit test of 233; case 1 |
| H. `run_closed_stdout` keeps the reading end (command case 50) | PH3, D11 | Harness unit 29; case 26 |

Caught: 33 of 36. Not caught: 7 (P3-1), 11 and 14 (P3-2). The faults 3 to 6 are caught by unit case 33 alone, which D9 intends. The decisions D6, D13, D14 and D15 take no fault: they are held by the frozen targets and by the reading cases 41 to 43.

## What was run

On macOS 27.3 (arm64), on the tracked tree at `3cc36cd`:

- `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67`, alone and first: passed.
- `scripts/check.sh`, once: exit code 0, "all checks passed"; 92 result lines, 4463 passed, 0 failed, 0 ignored.
- The unit tests of `pero` 40 of 40; the harness unit tests 13 of 13; `cli_wire` 27 of 27; `skeleton` 42, `ops_wire_prune` 47, `api_server` 48, `cli` 54, `ops_system_space` 41.
- `cli_wire` three more times, once with `--test-threads=1`: 27 of 27 each. With the run of the check that is five green runs.

On Linux (`ubuntu:26.04`, aarch64, the pinned toolchain, an ordinary user, the worktree mounted read-only):

- Case 67 alone and first: passed. The unit tests of `pero` 40; the harness unit tests 13; `cli_wire` 27; `skeleton` 42, `ops_wire_prune` 47, `api_server` 48, `cli` 54, `ops_system_space` 41: all green. `cli_wire` with `--test-threads=1`: 27 of 27. It is the first run of the five frozen targets on Linux on this tree.

In the scratch copy, on macOS: the baseline without a fault (40 and 27 green), then the 36 faults, each with the unit tests of `pero` and `cli_wire`, fault 14 also with `cli` and `skeleton`, and the harness fault with the harness unit tests.

The default folder of Pero in the home folder did not exist before the runs and does not exist after them, on both systems.

## What only 300 can show

The list of section 8 of the specification stands as it is, its eight entries and the two things behind it. The review adds nothing to it and found nothing in the code that moves an entry:

1. Whether a real daemon names `pero_api::cli::VERSION`, so that `pero status` against the daemon of the same build writes that version.
2. `pero status` against a real daemon: the order of the spaces, the pools, the levels and the modes.
3. A reload by an administrator that changes nothing, and that the reloaded spaces are chosen by the levels and modes of `daemon_status`.
4. The real answers of the four, with the code 1 of a reload that the real gate rejects.
5. `--config` and `PERO_CONFIG` with the client commands, the socket from the file, `PERO_DAEMON_SOCKET` over it and the default socket: 300 turns the five client arms of `reads_config` and the arm of `Daemon`, changes the one function `client`, and changes unit case 33.
6. Access through the real check: the socket for a group and a refusal by level as a line of the CLI. A caller that is not the user of the daemon needs a second account and stays with the person.
7. The standard error of a failed command at the log levels `debug` and `trace`.
8. Whether the binary ends quietly when the reader of its pipe has gone; case 26 holds today's answer, and the two commands of P3-2 belong to that decision.

Beyond the list: the records of the daemon's log are written raw (EL6, A3), and 300 decides whether they go through `safe_text`.

## Not verified

- The whole `scripts/check.sh` on Linux. On Linux the review ran the unit tests of `pero`, the harness unit tests, `cli_wire` and the five frozen targets; the formatter, the linter, the dashboard and the other crates ran on macOS only. The first whole check on Linux is the one on GitHub of the published task.
- The seeded faults ran on macOS only.
- `support.rs` and `answers.rs` of `cli_wire` were not read line by line; the frozen cases were judged by the faults they catch.
- The watchdog path of `piped.rs` (PH4) was read, and seen once as the failing case 26 under the fault of command case 50; whether a child was left behind there was not looked at.
- A terminal as the standard output (SO1): no test has one. The standard output of the standard library buffers by lines whatever it is, so this is by reading.
- That no panic can carry a text of a daemon is by reading and by the lints, not by a test.
- The window of P3-8 of design review 1 (a pipe made while another thread starts a child, on macOS) was not seen in any run.
- The log levels `debug` and `trace`, and a caller that is not the user of the daemon.

## Rules and leftovers

No rule of the loop was broken as far as the reviewer knows: no push, no pull request, no `rm`, no `pero` process outside the harness, no fault in the tracked tree, no run refused by the permission check.

Left under `target/cr1-166/` of the worktree, about 31 MB, for the person to delete: `copy/` (the scratch copy, with the fault switch in its `crates/pero/src/main.rs` and a probe test in its `tests.rs`), `out/` (the outputs of the runs), `fault.txt`, `linux-root.sh` and `linux-user.sh`. The build folder `target/cr1-166/build/` was cleared with `cargo clean` (2.6 GiB) and is gone. In the Docker volume `pero-linux-target-137` the folder `/tgt/u166` is left, its build output cleared with `cargo clean` (3.4 GiB); the container ran with `--rm` and is gone.
