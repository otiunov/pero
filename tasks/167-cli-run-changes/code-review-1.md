Verdict: approved

# Code review 1 of 167-cli-run-changes

Reviewed: the local diff between main (`b160ce5`) and the head of the task branch, `1450e90` (development 1), on `56d587e` (the frozen acceptance tests). The developer's part is six files: `crates/pero-api/src/cli/run_changes.rs` (new, 308 lines), `crates/pero-api/src/cli/mod.rs` (11 added, 5 removed), `crates/pero-api/src/tests/cli_run_changes.rs` (new, 793 lines), one line in `crates/pero-api/src/tests/cli_commands.rs`, two lines in `crates/pero-api/src/tests.rs`, and the notes.

No finding of the levels P0, P1 or P2 is open. Three P3 findings go to the backlog.

## Findings

### P0, P1, P2

None.

### P3, for the backlog

- **P3-1. `ParamArgs` does not hand on `Args::group_id`.** `crates/pero-api/src/cli/run_changes.rs`, lines 106 to 114. Reference: specification, section 5.2 (“One way to build `ParamArgs`”), and `CLAUDE.md`, code rules (“no `unwrap`, `expect` or `panic`” outside tests). The hand-written `impl Args` hands `augment_args` and `augment_args_for_update` to the private struct, as the specification says, and leaves `group_id` at its default, `None` (a probe printed it). The derive of `clap` 4.6 calls `group_id().expect(…)` for a field `#[command(flatten)] Option<T>`, so a later type that flattens `Option<ParamArgs>` compiles and then panics when its command is built. Nobody does that today and an empty map already says “no parameter”; either hand `group_id` on, or say in the doc comment of the type that it is flattened as itself.
- **P3-2. The private struct gives two generic names to every command it is flattened into.** `crates/pero-api/src/cli/run_changes.rs`, lines 74 to 79. Reference: specification, section 5.2. The derive makes the struct name the id of an argument group and the field name the id of the argument: a probe of `RunArgs` shows the groups `RunArgs`, `OutputArgs`, `Occurrences` and the arguments `space`, `workflow`, `json`, `params`. Both are unique today. A second flattened type with a group `Occurrences` or an argument `params` in the same command is found only by a debug assertion of `clap` at run time, so only in a debug build. A name that says `param` would make the collision unlikely.
- **P3-3. Three test helpers are written a second time.** `crates/pero-api/src/tests/cli_run_changes.rs`, lines 29 to 107, against `crates/pero-api/src/tests/cli_commands.rs`, lines 25 to 93. Reference: specification, WRK4. `Canned`, `Counting` and `Refusing` are copies (the new `Canned` has two more methods). WRK4 allows one line in the file of 152, so this task could not share them; with the unit test files of 168 to 171 there would be up to six copies. One small task, or the specification of the next slice, should move the three into `crates/pero-api/src/tests.rs`.

## The code against the specification

Read statement by statement; nothing contradicts it, and nothing is built that it does not ask for.

| Statements | Where | How it holds |
| --- | --- | --- |
| Section 5.1, ARG1 to ARG7 | `run_changes.rs` 24 to 29 and 198 to 238; `mod.rs`, `RunArgs` | The four types, their derives, fields, order and doc comments are those of section 5.1, character for character. `params` is the last field of `RunArgs`. No short option, no `env`, no alias. Cases 1 to 10 |
| Section 5.2, PAR1 to PAR6 | `run_changes.rs` 31 to 134 | Split at the first `=` with `split_once`, nothing trimmed; the two reasons of the table, the one of the name through `#[error(transparent)]`, so its text is unchanged; the error of a name that stands twice is built with `clap::Error::new(ErrorKind::ArgumentConflict)` and the two context values, with `<VALUE>` in the place of the value and no usage. Cases 1 to 4, 62, 63; unit tests 40 and 41 |
| Section 5.3, CNV1 to CNV6 | `run_changes.rs` 136 to 196 | `value_of` is the table: a boolean only for exactly `true` and `false`; a number only when the first character is `-` or an ASCII digit, the last an ASCII digit, and `serde_json` reads it; every other text as a string; no error. `typed` reads `definition.params` of the answer and nothing else. Cases 11, 12, 15 to 17 and 29 to 31; unit tests 39 and 43 |
| RUN1 to RUN5 | `mod.rs`, `run`; `run_changes.rs` 173 to 196 | Without a parameter `typed` returns at once and sends nothing; with one, `workflow_show` and then `run_start`, and `?` ends the command when the first fails. The signature and the three earlier fields of 152 are as on main |
| RER1, RER2, RES1, RES2, CAN1 to CAN3 | `run_changes.rs` 240 to 308 | One request each, the run id of the answer in the text, `J` with `--json`; `cancel` compares nothing |
| ALL1 to ALL4, section 5.5 | the whole file | Every request goes through `ask` of `cli/mod.rs`; the file calls neither `Client::call` nor `Client::daemon_version`; each function ends in one `emit`; no new variant of `CliError`, no exit code. Cases 34 to 38; the three unit tests of case 42 |
| SEC1 to SEC3, HLP1, HLP2 | the whole file | The text of a value goes from the parser into `values` and from there into the `run_start` request and to no other place; it is in no `format!` and in no error (the error of a name that stands twice writes `<VALUE>`). The file reads no file, no environment variable, no standard input and no clock, and has no log record and no print macro. The line of `--param` is the one of section 5.2 |
| BIN1 to BIN5 | crate `pero`, unchanged | Cases 61 to 65, which start the binary |
| WRK1 to WRK4 | the diff | `git diff --numstat 56d587e HEAD` names the six files and no other. The diff of `cli/mod.rs` is the five places of WRK2 and nothing else; the one line more than the prototype of the specification is a fifth line in the doc comment of `run`. The two `RunArgs` literals got their one line, `tests.rs` its `mod` line |

Against the concept (“Rerun from a step”, “Needs attention”, “Parameters, context and variables”, the API table) and the rules of `CLAUDE.md`: the four commands are thin clients of the one API and read nothing else; the arguments types are `clap` derives and the crate `pero` alone parses; the functions write to the writer they are given; the errors are typed (`ParamError`, in lower case, no full stop, naming the argument); no `unwrap`, `expect`, `panic`, `unreachable!`, `println!`, `eprintln!` or `dbg!` in the product file; no new dependency, no manifest and no lock file changed; the concept's “the daemon checks types before the start” is kept, because the CLI judges no value.

The reading cases 44 to 49 of `test-cases.md` hold by reading.

## `ParamArgs`

Read with the sources of `clap_derive` 4.6.9 and probed in the scratch copy (a test that prints what each command line gives).

- **A parameter twice.** `ArgumentConflict`, code 2, on the standard error, with `InvalidArg` and `PriorArg` both `--param <name>=<VALUE>` and no `Usage`; also with equal values and when the two are not neighbours. It comes after everything `clap` refuses itself: `--param a=1 --param a=2 --param =3` is refused for `=3`, and with `--bogus` behind it for `--bogus`. The binary adds `Usage: pero run [OPTIONS] <SPACE> <WORKFLOW>` (case 62).
- **An empty name.** `=5` and `=` are refused with the text of `ParamName::new("")`, code 2. `--param=` and `--param ""` are refused as an argument without `=`.
- **`=` in a value.** `label=a=b` has the value `a=b`, `a==b` the value `=b`, `a=1,b=2` the one value `1,b=2`. `--param a=1 b=2` refuses `b=2` as an unexpected argument: one occurrence takes one value.
- **Values that look like options.** The value stands in the same word as the name, so `--param limit=-3` and `--param b=--json` are read as the values `-3` and `--json`, and `--json` behind them is still the flag. Only a word that itself begins with `-` is taken by `clap`: `--param -x=1` is `unexpected argument '-x'` with the code 2 (and a tip of `clap` to use `-- -x`), and `--param=-x=1` reaches the parser and is refused as no parameter name. No valid parameter is lost, because a parameter name cannot begin with `-`. `--par a=1` and `-p a=1` are unknown: there is no abbreviation and no short option.
- **The help text.** One line, the 94 characters of section 5.2, behind the line of `--json` in the help of `pero run` (cases 10 and 65). The private struct has an ordinary comment and no doc comment, so it gives no command an `about`.
- **The update functions.** Both replace the value with what the reading function returns, as section 5.2 says: an update with no `--param` empties the map (by reading; the unit test updates with three and with one), and an update that fails leaves what was there. `augment_args_for_update` builds the same option.

## The tests as the product

### The unit cases 39 to 43

The seven unit tests cover the five cases as written.

| Case | Test | What I compared |
| --- | --- | --- |
| 39 | `the_conversion_gives_each_text_the_value_of_its_type_and_refuses_nothing` | 38 texts: the 24 rows of the two tables of section 5.3, the ten rows that the case adds (`-9223372036854775809`, `-9223372036854775808`, `1e-7`, `1.0e0`, `0.30000000000000004`, the digits U+0661 U+0662, `-`, `1 2`, `250` with a line feed, a tab in front of `250`), and four words of the other types; each for `number`, for `bool`, and for `string`, `choice` and no definition. A number is also compared with what a daemon reads from the same text |
| 40 | `one_param_is_split_at_its_first_equals_sign_and_nothing_is_trimmed` | `a=b`, `a==b`, `a=`, a value with `é` and with U+1D11E, `=` and `=x`, the three names with a space or a capital, and the reason for `abc`, the empty text and `a b`, compared whole |
| 41 | `param_args_collects_the_occurrences_and_refuses_a_name_that_stands_twice` | none, three, both update functions, the command for an update, three ways of a name twice through both reading functions, the two context values, no `Usage`, no value in the rendered error |
| 42 | `a_writer_that_fails_gives_the_output_error_of_every_command`, `every_command_writes_once_when_it_succeeds`, `a_command_that_fails_writes_nothing_and_sends_nothing_more` | the five ways to call the four functions, with and without `--json`; one write for a success; no write for the five failures of the cases 34 to 37 at each of the six places where a request can fail, with the exact list of the requests that were sent |
| 43 | `run_asks_the_definitions_first_and_stops_when_they_do_not_come` | the order and the bodies of the two requests, the one request without a parameter, a definition without parameters with `x=1`, and a 503 that is no JSON |

They wait for no real time, use no network (a Unix socket in a temporary folder, as the unit tests of 152 do) and touch nothing outside their temporary folders.

### Seeded faults

In a scratch copy of the tree under `target/cr1-167/`, with its own build folder, on macOS. A fault is chosen by a switch in the copy of `run_changes.rs`: an environment variable for the cases that run in the test process, and a constant compiled into the binary for the process cases 61 to 65. The copy with every fault off passed the new target (43), the target `cli` (54) and the unit tests of `pero-api` (143), before the faults and after them.

The twelve faults of `test-cases.md`. Every one fails every case that its row names.

| Fault | Acceptance cases that fail | Unit tests that fail |
| --- | --- | --- |
| 54 every value as a text | 11, 12, 16, 17, 29, 30, 31, 34 to 37; compiled in: 61 | 39, 43 |
| 55 a name twice is accepted | 4; compiled in: 62 | 41 |
| 56 `run_start` although `workflow_show` failed | 34 to 37 | 42 (failures), 43 |
| 57 the run id of the arguments | 32, 33 | 42 (one write) |
| 58 the text of a number is trimmed | 15, 30 | 39 |
| 59 `rerun` with `Client::call` | 35, 36, 37 | 42 (failures) |
| 60 `workflow_show` without `--param` | 28, 33, 34 to 37; compiled in: case 51 of the frozen target `cli` | 42 (all three), 43, and three tests of 152 |
| 66 the name is trimmed | 3 | 40 |
| 67 the text of a `bool` is trimmed | 30 | 39 |
| 68 the text of a `choice` is trimmed | 30 | 39 |
| 69 a second `run_cancel` | 32 | none |
| 70 `params` in front of `output` | 10, 65 | not run |

Faults of my own.

| Fault | Acceptance cases that fail | Unit tests that fail |
| --- | --- | --- |
| Gross: each of the four functions returns `Ok` at once | 11 to 38; compiled in: also 61 and 64 | 42 (all three), 43, and three tests of 152 |
| An update adds to the values | none | 41 |
| `update_from_arg_matches_mut` does nothing | none | 41 |
| `from_arg_matches` skips the check of a name twice | none | 41 |
| `augment_args_for_update` adds no option | none | 41 |
| A prefix in front of the text of a name error | none | 40 |
| No check of the first character of a number | 15, 30 | 39 |
| No check of the last character of a number | 30 | 39 |
| A number read through `f64` | 11, 30, 31, 34 to 37 | 39, 43 |
| A name without a definition is left out | 15, 29, 30 | 43 |
| The error of a name twice shows the value | 4 | 41 |
| The error of a name twice built with `Error::raw` | 4 | 41 |
| An argument without `=` is accepted | 2, 4; compiled in: 63 | 40 |
| Split at the last `=` | 1, 11 | 40 |
| The value is trimmed | 1, 15, 30 | 40 |
| Another sentence for `resume` | 22, 32, 33 | 42 (one write) |
| Two writes for one output | 11 to 14, 18, 19, 22 to 25, 28 to 30, 32, 33 | 42 (one write), 43, and three tests of 152 |
| A failing `rerun` writes a line | 20, 21, 34 to 38 | 42 (failures) |
| The CLI refuses a text that is no number | 15, 30; compiled in: 64 | none |
| `rerun` ignores `--json` | 19, 33 | 42 (one write) |
| A boolean in any case | 15, 30 | 39 |
| `workflow_show` without the check of the version | 35, 36, 37 | 42 (failures), 43 |
| `workflow_show` asked twice | 29, 30, 31, 33 to 37 | 42 (all three), 43 |
| The help line of `--param` without its warning | 10, 65 | not run |
| `--param` takes several values | 1, 2, 4, 5, 63 | not run |
| `--from` of `rerun` with a default | 7, 10 | not run |

**Survivors: none.** Every fault fails at least one test. Five of mine are held by the unit tests alone (the three of the update functions and of the second reading function, the command for an update, and the prefix of a name error, which case 3 lets pass because it asks that the text holds the text of the name error); fault 69, fault 70 and “the CLI refuses a text that is no number” are held by the acceptance cases alone. That is the division of work that the unit tests name in their header.

## What I ran

On macOS, in the worktree, at `1450e90`:

- `ops_wire_prune`, case 67 alone, first: 1 passed, 46 filtered out.
- `scripts/check.sh`, whole: exit 0, `all checks passed`. The formatting step printed nothing and the lint finished without a warning; these are `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings`, which I did not run a second time on their own.
- The new target `cli_run_changes`: 43 passed.
- The frozen targets: `cli` 54, `cli_wire` 27, `skeleton` 42 passed.
- The unit tests: `pero` 40, `pero-api` 143 passed.

On Linux, one container `pero-linux-cr1-167` (`ubuntu:26.04`, aarch64, the source read-only, an ordinary user, the build folder `/tgt/u167c`), exit 0:

- case 67 of `ops_wire_prune` alone, first: passed;
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: clean;
- `cli_run_changes` 43, `cli` 54, `cli_wire` 27, `skeleton` 42 passed;
- the unit tests of `pero` 40 and of `pero-api` 143 passed;
- no `.pero` in the home folder before or after.

`ls -d ~/.pero` on the Mac found nothing at the start and at the end. Free disk was between 77 and 85 GiB.

The developer's note on the first builds (“Compiling for every crate, yet finished in about 11 s”): that is the real time of a cold build here. My own cold builds into an empty folder took 13.9 s for the acceptance target and 10.8 s for the unit tests of `pero-api`, with no compiler wrapper and no cache in the environment. Nothing is wrong.

## Is it one pull request for one session

Yes. The product change is one file of 308 lines and 16 lines in `cli/mod.rs`. The unit tests are one file of 793 lines, mostly tables. The acceptance target is nine files with about 2,450 lines that repeat a few shapes, and one line in a frozen file. The rest is documents.

## For the tasks that follow

- **For 172:** each of the variants `Rerun`, `Resume` and `Cancel` needs its own doc comment. A probe shows that `RerunArgs::augment_args` alone leaves the doc comment of the arguments type, “The arguments of pero rerun”, as the `about` of the command; only the doc comment of the variant, which the derive applies last, replaces it. The process cases for the help line of each command hold this.
- **For 172:** a wrong usage that `clap` finds itself can carry a tip of `clap` (`--param -x=1` and, by the same rule, `--from -x`: `tip: to pass '-x' as a value, use '-- -x'`). A process case should compare the lines it needs and not the whole standard error.
- **For 168, 169, 170, 171:** a type that is flattened into a command adds its struct name as a group and its field names as argument ids. `RunArgs` now holds the groups `RunArgs`, `OutputArgs`, `Occurrences` and the arguments `space`, `workflow`, `json`, `params` (P3-2). A type that is flattened beside another must repeat none of them; `clap` finds a repeat only at run time in a debug build.
- **For 168, 169, 170, 171:** `Canned`, `Counting` and `Refusing` now exist twice in the unit tests of `pero-api` (P3-3). A specification that allows one more change in `tests/cli_commands.rs` and `tests/cli_run_changes.rs` could move them to `tests.rs` instead of asking for a third copy.
- **For 170:** a default that is printed as `serde_json` writes it can be copied behind `NAME=`: every number that `serde_json` writes begins with `-` or a digit and ends with a digit, so the conversion reads it back as a number (`1000.0`, `-0.0`, `1e-7`), and `true` and `false` are the two words. Unit case 39 compares what is sent with what a daemon reads from the same text.
- **For 304:** what arrives, as tested here: `-0` as `-0.0`, `1e3` as `1000.0`, a whole number beyond 64 bits as a number with a fraction, `3` and `3.0` as two values; a text that is no value of its type (`True`, `+5`, ` 250`) and every value of a name that the workflow does not declare as a JSON string, which must be answered `invalid`.
- **For 304:** with `--param`, a workflow that is not there is answered by `workflow_show`, and without it by `run_start`. The person sees whichever message comes, so the two messages should name the workflow in the same way.
- **For 300:** nothing beyond section 11 of the specification. The cases 61 to 65 start the binary against the stub; nothing of this task ran against a `pero daemon` process.

## What I ran, what I only read, what nobody has verified

- **Ran:** everything under “What I ran”, the seeded faults and the probe of the command lines.
- **Only read:** the reading cases 44 to 49; the acceptance target (I ran it and seeded faults against it, and did not review it line by line as code: it is frozen); the derive of `clap` for `group_id`, for the order in which an `about` is set, and for the group and the argument ids, each then confirmed by the probe except the panic of `Option<ParamArgs>`, which I did not trigger.
- **Nobody has verified:** the seeded faults on Linux; the whole `scripts/check.sh` on Linux (that is the required check on GitHub, at publishing); `pero rerun`, `pero resume` and `pero cancel` as processes (172); anything against a real daemon, for example that a value reaches a step (300, 304); an argument of `--param` that is not UTF-8; a start request larger than `MAX_REQUEST_BYTES` (A9); a release build.

## Left on disk

All under `target/cr1-167/` in the worktree, ignored by git; only `rm` could remove them.

- `head-1450e90.tar`, 35 MB: the archive of the head that the scratch copy was made from.
- `copy/`: the scratch copy. Its `crates/pero-api/src/cli/run_changes.rs` is the instrumented file with the switch, every fault off; `crates/pero-api/src/cli/mod.rs` has two scratch edits; `crates/pero-api/src/tests/cli_run_changes.rs` has one appended probe test that always fails, to print its report.
- `logs/`: the logs of the runs. `linux/`: the two scripts of the container and its log.

The build folder `target/cr1-167/build` was cleared with `cargo clean` and is gone. In the volume `pero-linux-target-137` the folder `/tgt/u167c` was cleared with `cargo clean` and is gone. No container is left. No tracked file of the worktree was edited for a probe.

## Slips and refused commands

- One slip: I listed the failed tests of one of my own logs with `grep` and not with the Read tool (no pipe; the log of fault 60). Every other log was read with the Read tool.
- No command was refused.
