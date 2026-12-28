Verdict: approved

# 020-skeleton: code review 2

Reviewed: what changed since code review 1 and integration 1, `git diff d5a6a89 HEAD`, on the local branch `task/020-skeleton` at `8355cfa` (main at `7e5a6b6`). The change is one commit: `parse` and the new start of `main` in `crates/pero/src/main.rs`, two unit tests in `crates/pero/src/tests.rs`, and the developer's section of `notes.md`. Checked against statement M3 and sections 5.1 and 7 of `tasks/020-skeleton/spec.md`, and against `CLAUDE.md`.

Open: 0 P0, 0 P1, 0 P2, 4 new P3. The P3 findings do not block; they are listed for the backlog, each with its owner. The 8 P3 findings of code review 1 are untouched by this change and stay in the backlog as they are.

`scripts/check.sh` is green. The frozen tests are unchanged: `git diff --exit-code cf6f9efa3815a146eafe633f81bacc8a5dfe52c4 HEAD -- tests/acceptance/` prints nothing. `Cargo.lock` and every manifest are unchanged since `d5a6a89`.

## Earlier findings

Code review 1 had no P0, P1 or P2 finding.

**F1 of `integration-1.md` (P1, M3 and section 7): closed.** A refused name now gives what M3 asks, shown by running the binary:

```text
$ pero run Demo hello            # exit 2, standard output 0 bytes
error: invalid value 'Demo' for '<SPACE>': the space name "Demo" has the character 'D' at position 0: a name is made of a to z, 0 to 9, '-' and '_', and starts with a letter or a digit

Usage: pero run <SPACE> <WORKFLOW>

For more information, try '--help'.
```

The same holds for `run demo Hello` and `run demo "Hello World"`, and for 21 more forms of a refused name that I tried (see “Old binary against new binary”). In each one the exit code is 2, standard output is empty, standard error holds the refused value in quotes (the first one, when both names are refused), and the usage is that of `run`, the line of section 7 character for character. With `PERO_TEST_CLOCK` set to a file that does not exist the exit code is still 2, so the usage is still checked before anything else.

## Findings

### P0, P1, P2

None.

### P3 (backlog)

1. **P3, `crates/pero/src/main.rs:90-92` and `:104`. Section 5.1 (“a `Parser` with the name `pero`”), section 7, M3. Owner: the developer who next changes `parse` (152 or 300).** The usage that `parse` adds names the program by the name of the command, `pero`. The usages that `clap` adds itself take the file name of the executable. Under the name `pero` the two are the same, and the line is the one of section 7. With the executable copied as `pero-x` they differ: `pero-x run demo` prints `Usage: pero-x run <SPACE> <WORKFLOW>`, and `pero-x run Demo hello` prints `Usage: pero run <SPACE> <WORKFLOW>`. No statement of the specification covers a renamed executable, and exit code, stream and refused value are right in both. The developer reported this in `notes.md`; I agree with the level.

2. **P3, `crates/pero/src/main.rs:93-101`. M3 and section 7 (the usage of the command that was named); `CLAUDE.md`, “Commands”. Owner: the designer of the task that adds the first option above a command, or a command below a command (152 or 300).** The command whose usage is shown is found by a second reading of the arguments: every leading argument that names a command of the command before it leads one level down, and the first that names none ends the walk. For the three commands of this task that is exact: none has an option with a value and none has a command below it (61 command lines, below). It is not what `clap` parsed. Once an option may stand before a command name, as in `pero --some-option value run Demo hello`, the walk stops at the option and the answer shows the usage of `pero` and not of `pero run`; a value of such an option that equals a command name leads it the wrong way. The task that adds such an option should give `a_refused_name_is_a_wrong_usage_that_shows_the_value_and_the_usage` a line with it.

3. **P3, `crates/pero/src/tests.rs:307-336`. M3; role rule “unit tests cover the logic”. Owner: developer.** `the_other_answers_of_the_parser_are_unchanged` cannot tell `parse` from a `parse` that puts its own usage into every answer. Mutant D (the check of the kind removed, `main.rs:89`) and mutant F (`if true`) pass all 19 unit tests, and F passes the 43 acceptance tests of `skeleton` too. The reason: the test names the program `pero`, so for its nine lines the usage that `parse` would write has the same text as the one of `clap`. In the binary, F changes two of my 61 lines: `pero help frob` shows `Usage: pero help [COMMAND]` in place of `Usage: pero <COMMAND>`, and `pero help run Demo` shows `Usage: pero help run` in place of `Usage: pero run <SPACE> <WORKFLOW>`. D changes none: today a refused value is the only answer that has neither a usage nor a ready text. So the kind check is pinned by no test. A tenth line, `["pero", "help", "frob"]`, would pin it. Exit codes and streams are the same under both mutants, which is why this is P3.

4. **P3, `tests/acceptance/tests/skeleton/binary.rs:75-89` and case 5 of `test-cases.md`. M3. Owner: designer and acceptance test author, through a specification review.** Case 5 checks the exit code, the empty standard output and the refused value, and not `Usage`, although M3 asks for `Usage` in every wrong usage; cases 3 and 4 check it for the others. That is how F1 passed the acceptance tests and code review 1. After the fix, no test that runs the binary holds the `Usage` line of a refused name: it is held by the unit test of `parse` together with the dead-code lint. Mutant G (`main` calls `Cli::parse()` again and `parse` stays) passes all 19 unit tests and is stopped only by `cargo clippy … -D warnings`: `error: function parse is never used`. The lint is part of `scripts/check.sh`, so the regression cannot be merged; case 5 should still ask for `Usage` as cases 3 and 4 do.

## The change, read

- **`main`.** `Cli::parse()` is `command().get_matches()`, which is `try_get_matches_from_mut(env::args_os())` and, on an error, `Error::exit()` (`clap_builder` 4.6.10, `derive.rs:31-43`, `command.rs:663-767`). The new code collects `std::env::args_os()`, calls `Cli::try_parse_from`, which is the same `try_get_matches_from_mut` (`derive.rs:71-78`, `command.rs:813-819`), and on an error calls the same `Error::exit()`. `Error::exit` prints to standard output with exit code 0 for the help and the version, and to standard error with exit code 2 for everything else (`error/mod.rs:218-249`). So the path of every answer that `parse` does not change is the path it was, and the comparison of the binaries shows it.
- **`parse`.** Only an error of the kind `ValueValidation` that carries no usage is changed, and only by one more context value, the usage. `clap` then renders it itself, in its usual place between the error line and the hint (`error/format.rs:121-126`). In `clap_builder` 4.6.10 a value validation error is built without a usage in every place: `Error::value_validation` adds none (`error/mod.rs:668-684`), and `with_cmd`, which every caller applies, sets only the styles, the colour and the help flag (`error/mod.rs:149-154`, `builder/value_parser.rs:894`). Every other wrong usage that the three commands can give carries one. `Command::build` gives the command `run` the usage name `pero run` from the name of the top-level command (`command.rs:4594-4628`).
- **After the parser.** `run(cli)` and everything below it are unchanged. The clock is still created once, after the arguments are parsed and before anything else (case 94, M4).

## Old binary against new binary

Both were built in one scratch copy of the tree (`git archive HEAD` under `target/cr2-020/ws`, with its own target folder): the old one with `main.rs` and `tests.rs` of `d5a6a89`, the new one with those of `8355cfa`. Both were run under the file name `pero`, with an empty environment (`env -i`), standard input from `/dev/null`, and the two outputs kept apart. The script is `target/cr2-020/probe.sh`, the outputs are `before.txt` and `after.txt`. No daemon was started: no line can start one.

61 command lines. For 37 the exit code, standard output and standard error are byte for byte the same. For the other 24, all with a refused name, the only difference is the added empty line and `Usage: pero run <SPACE> <WORKFLOW>` in standard error, 36 bytes each; exit code 2 and the empty standard output are as before.

| Group | Lines | Old and new |
| --- | --- | --- |
| No command; `frob`; `--frob`; `Run demo hello` | 4 | Same: exit 2, standard error with `Usage: pero <COMMAND>` |
| `run`; `run demo`; `run a b c`; `run --frob`; `run -x hello` | 5 | Same: exit 2, `Usage: pero run <SPACE> <WORKFLOW>` |
| `daemon x`; `daemon --frob`; `wrapper x`; `wrapper --frob` | 4 | Same: exit 2, `Usage: pero daemon` or `Usage: pero wrapper` |
| `--help`; `-h`; `help`; `help run`; `help daemon`; `help wrapper`; `help help`; `run --help`; `run -h`; `daemon --help`; `wrapper --help`; `run --help Demo` | 12 | Same: exit 0, standard output only. The top-level help names `daemon`, `run` and `help` and does not contain `wrapper` (M1) |
| `--version`; `-V`; `--version run Demo x` | 3 | Same: exit 0, `pero 0.1.0` and a line feed on standard output (M2) |
| `help frob`; `help run Demo` | 2 | Same: exit 2, with a usage |
| A name that is not UTF-8, as space and as workflow | 2 | Same: exit 2, `invalid UTF-8`, with the usage of `run` |
| A refused name: `Demo`; `Hello`; `Hello World`; `a b`; an empty space; an empty workflow; both refused; `run Demo` alone; `run Demo hello extra`; `run Demo --help`; `run Demo hello --help`; after `--`; `-x` and `-y` after `--`; `run run Demo`; `run help Demo`; a name of 300 characters, as space and as workflow; `Démo`; a name with a line feed; `Usage:` | 21 | Differ only by the added usage |
| `run Demo hello` with `PERO_TEST_CLOCK` set to a missing file; `run Demo hello` and `run demo Hello` with `PERO_DAEMON_SOCKET` set | 3 | Differ only by the added usage; exit 2, so neither the clock nor the socket was asked for |
| After the parser: `run demo hello` with no setting, with a missing clock file, with a socket that does not exist; `daemon` with no setting; `wrapper` with an empty input | 5 | Same: exit 1 and the one line `pero: …` of sections 5.7 and 7 |

## The two unit tests

Mutants, each one change of `main.rs` in the scratch copy, followed by `cargo test -p pero --locked` there. The script is `target/cr2-020/mutants.sh` with `mutate.py`; the outputs are `mutant-<letter>.log`.

| Mutant | Result |
| --- | --- |
| A. The addition is switched off (`if false`) | `a_refused_name_…` fails at `tests.rs:297`, the `Usage` line. 18 pass |
| B. `command.build()` removed | `a_refused_name_…` fails: the line is `Usage: run <SPACE> <WORKFLOW>` |
| C. The walk removed | `a_refused_name_…` fails: `Usage: pero <COMMAND>` |
| H. The walk starts at the program name (`skip(1)` removed) | `a_refused_name_…` fails: `Usage: pero <COMMAND>` |
| D. The check of the kind removed | Passes all 19. The binary gives the same 61 answers: equal in behaviour today (finding 3) |
| F. The usage is put into every answer (`if true`) | Passes all 19 and the 43 acceptance tests. The binary differs in two of 61 answers (finding 3) |
| E. The check `is_none()` removed | Passes all 19, as expected: in this version of `clap` a value validation error never has a usage |
| I. The walk goes on after an argument that names no command | Passes all 19, as expected: `run` has no command below it |
| G. `main` calls `Cli::parse()` again | Passes all 19; `cargo clippy -p pero --all-targets --locked -- -D warnings` fails with `function parse is never used` (finding 4) |
| J. `main` prints the answer and returns exit code 1 instead of `error.exit()` | Acceptance cases 1 to 6, 39 and 41 fail |

So `a_refused_name_is_a_wrong_usage_that_shows_the_value_and_the_usage` fails without the fix and fails for every part of the fix that matters: the addition, the built command and the walk. It asserts the exit code and the stream through `exit_code()` and `use_stderr()`, which are what `Error::exit` acts on; the binary itself is held by acceptance cases 5 and 6. `the_other_answers_of_the_parser_are_unchanged` passes with and without the fix, as a test of what stays the same should; what it shows is that for its nine lines the text, the exit code and the stream are those of plain `clap`. Its limit is finding 3.

Both tests are pure: no time, no network, no file.

## Rules in the changed code

- No `unwrap`, `expect` or `panic` outside the tests; `error.exit()` ends the process as `Cli::parse()` did. The tests use `panic!`, as the rules ask.
- Only the crate `pero` parses the arguments and prints. The change is in `crates/pero/src/main.rs` and its tests and nowhere else.
- `parse` is private. No public item and no seam of `pero_api::cli` changed: no file outside `crates/pero/src/` changed apart from `notes.md`.
- No new dependency and no new feature: `clap::error` and `CommandFactory` come with the features the workspace already lists (`error-context`, `usage`, `derive`).
- `std::env::args_os()` is the arguments, read in `pero`, before the clock; no environment variable is read before the usage is checked (M3, M8).
- Comments and documentation are in English and say what the code does.
- The commit message is one imperative line and a body, with no co-author line.

## Commands

Each ran in the task worktree with a time limit of ten minutes, on macOS (aarch64); the outputs are under `target/cr2-020/`.

| What | Result |
| --- | --- |
| `scripts/check.sh` | Exit 0, ends with `all checks passed` (`check.log`). Unit tests: `pero` 19 (17 before), `pero-api` 13, `pero-wrapper` 6, `pero-workflow` 1, `pero-contracts` 143, `pero-platform` 31. Acceptance: library 3, `skeleton` 43, `contracts_api` 85, `contracts_foundation` 92, `contracts_state` 50, `contracts_step_log` 57, `contracts_workflow` 74, `platform` 64. None failed |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Exit 0, no warning (`clippy-linux.log`). Answered from the cache of the developer's run of the same sources |
| `cargo build --workspace --locked` | Exit 0, no warning (`build.log`) |
| `git diff --exit-code cf6f9efa3815a146eafe633f81bacc8a5dfe52c4 HEAD -- tests/acceptance/` | Prints nothing, exit 0 |
| `git diff --exit-code d5a6a89 HEAD -- Cargo.lock` | Prints nothing, exit 0 |
| `git diff --name-only d5a6a89 HEAD` | `crates/pero/src/main.rs`, `crates/pero/src/tests.rs`, `tasks/020-skeleton/notes.md` |

Nothing of this change is specific to a system; as in code review 1, nothing of the branch has run on Linux yet.

## Leftover

Recorded in `notes.md`, section “Code review, iteration 2”. No process is left: `pgrep -fl "pero daemon"`, `pgrep -fl "pero wrapper"` and `pgrep -fl "cr2-020"` find nothing. The tracked files are as committed.
