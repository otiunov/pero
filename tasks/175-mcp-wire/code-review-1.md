Verdict: approved

# 175-mcp-wire: code review 1

Reviewed: the local diff between main (`57ee0d5`) and the head `cf188c5` of `task/175-mcp-wire`, on macOS (arm64) and in one Linux container (aarch64). No P0, no P1 and no P2 finding. Four P3 findings, which do not block.

The product change is three files: `crates/pero/src/main.rs` (+16 −1), `crates/pero/src/tests.rs` (+128 −1) and `tasks/175-mcp-wire/notes.md`. The rest of the diff is the task folder, the section of `docs/open-questions.md`, and the nine frozen files under `tests/acceptance/`.

## Findings

### P0, P1, P2

None.

### P3-1. The paragraph of the module documentation was extended and not wrapped again

`crates/pero/src/main.rs`, lines 8 to 13. WK3.

The new sentence is there and says what WK3 asks: it names `mcp` and says that its standard output belongs to the protocol. Line 12 now ends in the middle of the old sentence, at “reads”, far short of the width of the paragraph. Cosmetic; 300 rewrites this paragraph when the stubs go.

### P3-2. A report of a write is paired with the call by its place in a channel

`tests/acceptance/src/conversation.rs`, lines 125 to 158 and 365 to 382. CV3.

`send_bytes` sends one job and takes the next report that the writing thread has put on the channel `written`. That is right as long as every call waits for its own report, which holds for every test that can be written without catching a panic. A test that catches the watchdog panic of one `send_bytes`, keeps the conversation and sends again would read the report of the earlier write for the later one. No test does that, and the drop at a panic makes it hard to do. It is a note for the task that next changes the file; the file is frozen and changes only through specification review.

### P3-3. “The file does not name `Child::kill`” is true by word and false by plain search

`tests/acceptance/src/conversation.rs`, lines 27 and 41. Reading case 40; CV10; design review 1, the row of CV10.

The module comment names `HeldChild::kill_and_collect` twice, and that name holds the text `Child::kill`. The file calls no `Child::kill` and ends a child through `HeldChild` alone, so the statement holds as it is meant. A source guard that a later task writes for it has to search by word, or it fails on the comment.

### P3-4. A conversation reaches one process, not a group

`tests/acceptance/src/conversation.rs`, lines 446 to 453 (`terminate`), 462 to 480 (`end`) and 486 to 490 (the drop). CV6, CV7, CV9.

The child of a conversation is started in the process group of the test. `terminate` and the drop reach that one process. A command that starts children of its own would leave them behind at a drop, and `end` would wait for the end of the output until the watchdog while a grandchild holds the writing end; the comment at line 468 says the second half. For `pero mcp` it is no flaw: MW3 says that the command starts no process. It is a limit that the next user of the file has to know; see “For 173”.

## The product change, statement by statement

| Statement | Where | How I know |
| --- | --- | --- |
| 5.1, D1, D2, MW1, MW2 | `main.rs`, lines 79 and 80 | The variant and its doc comment are those of section 5.1, letter for letter, behind `Prune` and in front of the hidden `Wrapper`. No alias, not hidden. Unit cases 28, 31 and 33; case 1; faults 47, 201, 203, 204 |
| 5.2, D5 | `main.rs`, lines 99 and 100 | `Mcp(#[from] pero_api::mcp::McpError)` as `#[error(transparent)]`, behind `Cli`. `error_line` and `chain` are unchanged. Unit case 32; case 15 (a); fault 205 |
| 5.3, D4, D6 to D8, MW3 | `main.rs`, lines 342 to 347 | The four statements of section 5.3 and nothing else: the client from `client(&env)`, the locked input, the locked output, the call. No buffer, no task, no thread, no clock, no log record, no signal handler. Read; the faults 1, 44, 103, 107 and 110 show that the cases feel each departure that can be felt |
| MW4 | `main.rs`, line 141 | `settings::client(` stands once in the file. Read only: no frozen test guards it |
| MC1, D3 | `main.rs`, line 274 | `Commands::Mcp(_) => false`, with the client commands; the `match` names every variant and has no wildcard arm. Unit case 29; fault 46 |
| MC2, MC3 | the parser of 233, unchanged | Unit case 29; case 4 |
| MH1 to MH4 | `clap`, through `parse` | Unit case 31; cases 1 and 2 |
| MU1 to MU3 | `clap`, through `parse` | Unit case 30; case 3 |
| ME1, ME5 | the bridge | Cases 5 to 13; fault 112 |
| ME2, D13 | the arm and `error_line` | Case 15; faults 45, 101, 102, 105, 205 |
| ME3 | `CommandError::Mcp`, `error_line` | Unit case 32 holds the line. Through a process it is read only: no case gives the command an input that cannot be read (design review 1, P3-6) |
| ME4 | the start of the process, unchanged | Case 16 for the clock. The branches of the runtime and of the setting `socket` are read only |
| ME6, D9 | no handler | `tokio::signal` is named in `daemon.rs` alone. Case 14 (a) and (b); fault 48 |
| MO1 to MO3 | the arm | Cases 5 to 13; faults 44 and 103 |
| MO4, MO5 | `logger.rs`, line 62 | The one logger is built on `std::io::stderr()`. `std::io::stdout()` is named only in the arms of `command` and in `prune.rs`, line 86. Fault 107 |
| MO6, D12 | nothing reads the variable today | Case 17; it has teeth only for a record on standard output at that level (fault 114) |
| MD1 to MD7 | the bridge and the client | Cases 6, 9 to 13, 18; fault 110. MD4 is left to case 62 of 153, as the statement says |
| WK1, WK2 | the list of changed files | `cf188c5` touches the three files of WK1. No manifest, no lock file, nothing below `crates/pero-api/`, not `prune.rs`. Case 67 of `ops_wire_prune` passes |
| WK3 | `main.rs`, lines 8 to 12 | Read. P3-1 is about its wrapping only |
| WK4 | `tests.rs`, lines 1824 to 1936 | The five new tests call `parse`, `reads_config`, `error_line` and `Cli::command()`. None reads a variable, starts a process, opens a socket or calls `command` |
| WK5 | `tests/acceptance/tests/mcp_wire`, `conversation.rs` | The search of reading case 38 finds nothing. `Command::new` stands three times in `conversation.rs`, all in unit tests: `/bin/cat`, `/bin/sh`, the name `pero` of case 24 |
| WK6 | `main.rs`, line 135 | `"pero: ` stands once, in `error_line` |

The rules of `CLAUDE.md` that the change touches hold. Thin client of the one API: the arm builds the one `Client` on the socket and hands everything to the bridge; it reads no file and knows no layout. “Commands”: only `pero` defines the top-level command; the exit codes are 0, 1 and 2. “Output and log”: the binary writes nothing of its own to standard output; the log and the error line go to standard error. “Errors”: the new variant is typed and transparent, with no text of its own. Nothing is passed in arguments. The added lines hold no `unwrap`, `expect`, `panic!`, `println!`, `eprintln!` or `dbg!`. No new dependency (D18).

Nothing under `tests/acceptance/` was changed by the developer: the diff from `940a607` to the head over `tests/acceptance/src` and `tests/acceptance/tests/mcp_wire` is empty, the seven frozen targets and `tests/acceptance/Cargo.toml` are as on main, and the branch changes exactly nine files under `tests/acceptance/`.

## The harness file, read as code

`tests/acceptance/src/conversation.rs`, whole (755 lines), with `child.rs`, `wait.rs`, `daemon.rs`, `piped.rs`, `sandbox.rs`, `exe.rs` and `lib.rs` beside it. CV1 to CV12 hold. No flaw that has to go back through specification review; P3-2 to P3-4 are notes for the next change.

- **The lock of CV11.** The static `STARTING` (line 73) is taken at line 305, before the first pipe, and let go behind the drop of the command. A poisoned lock is taken with `PoisonError::into_inner`, so a panic during one start closes nothing for later starts; unit case 24 holds that.
- **`terminate` only while the child is held.** Line 447 looks at `is_held` first; then the target is built from the id that `std` gave and the sender is called, with no call on the child between them.
- **Where the child is collected.** Only in `end`, through `collect_if_ended` in each poll, and in the drop, through `kill_and_collect`. `end` takes the conversation, so no call of `terminate` that a test can write meets a collected child.
- **The reading thread.** It is started before the child and reads to the end of the pipe. `take_in` sets `ended` only when the channel is empty and the thread has gone. `start_unread` has no thread and an output that has ended from the start.
- **The watchdog paths.** Every wait on the thread of the test is a `wait_for`: in `send_bytes`, in `close_input`, in `line` and twice in `end`. The writes are made by a thread, so a process that does not take its input cannot hold a test. The drop joins nothing and does not panic, so a panic of the watchdog ends and collects the child while it goes on.
- **The file names** no `send_signal` and no `sleep`; for `Child::kill` see P3-3.

The three sentences that the ruling asks me to read with reading case 40:

- **`end` names neither the input nor the sender** (fault 75). True: lines 462 to 480 name `self.child`, `self.heard`, `self.errors` and `self.what` only. Probe: `end` of a `cat` whose input is open ends by the watchdog after 60 seconds, and the child is gone behind the drop.
- **`line` returns a line only at a line feed** (fault 85). True: `line` returns what `Heard::next_line` gives, and that function gives a line only from the arm that found a line feed. Probe: the unit case that P3-8 of the design review describes, written in the scratch copy, passes against the frozen file.
- **`end` returns only behind the end of the output** (fault 88). True: the second wait of `end` returns only when `ended` is set. Read only; no test can hold it, as the ruling says.

Two more probes in the scratch copy, each ended by the watchdog after 60 seconds with the child gone behind the drop: a `send_bytes` of 4 MiB that the process does not take, and a `line` that does not come. The four probes together: 4 passed in 60.03 s.

## The tests as the product

The five new unit tests against the unit cases 28 to 33, `crates/pero/src/tests.rs`:

| Unit case | Test | Covers its row |
| --- | --- | --- |
| 28 | `the_command_mcp_parses_into_its_variant` | Yes |
| 29 | `mcp_reads_no_configuration_and_refuses_the_option_config` | Yes: `reads_config` for `Mcp`, the three places of `--config` and the option given twice. It holds fault 46, and it alone |
| 30 | `an_argument_behind_mcp_is_a_wrong_usage_with_the_text_of_the_parser` | Yes: the seven arguments, the text of `Cli::try_parse_from`, and no line that starts with `pero: ` |
| 31 | `the_helps_name_mcp_with_its_line` | Yes |
| 32 | `the_errors_of_the_bridge_are_one_line_each` | Yes: the three lines |
| 33 | `the_commands_stand_in_the_order_of_the_help_and_only_the_wrapper_is_hidden`, with the line `mcp` in `COMMAND_NAMES` | Yes: the exact order, no alias, only `wrapper` hidden |

### Seeded faults

In a scratch copy of the tree with a build folder of its own, on the Mac. With no fault: 22 and 20 passed. A fault for a process case was compiled in; the structural ones were separate builds.

| Fault | What | What fails |
| --- | --- | --- |
| gross | The arm returns at once | Cases 6 to 13, 14 (a), 14 (b), 15 (a), 17, 18 |
| 44 | A line on standard output before the bridge | Cases 5 to 13, 14 (a), 14 (b), 17, 18 |
| 45 | The error of the bridge is dropped | Case 15 (a) alone; unit case 32 passes, as the row says |
| 46 | `reads_config` true for `Mcp` | Unit case 29 alone; all 20 cases of `mcp_wire` pass, as D3 says |
| 47 | `Mcp` in front of `Prune` | Unit case 33 and case 1 |
| 48 | A handler for the termination signal that nothing acts on | Cases 14 (a) and 14 (b), by the watchdog |
| 49 | `start_unread` keeps the reading end | Unit case 21 (a) of the harness; case 15 (a) by the watchdog |
| neighbour | A failure of the bridge exits with 2 | Case 15 (a) |
| neighbour | A failure of the bridge writes its line and exits with 0 | Case 15 (a) |
| neighbour | A failure of the bridge leaves as another variant of `CommandError` | Case 15 (a) |
| neighbour | `CommandError::Mcp` with a text of its own, not transparent | Unit case 32 and case 15 (a) |
| neighbour | A line on standard output behind the bridge | Cases 5 to 13, 17, 18 |
| neighbour | `main` writes the error line to standard output too | Case 16 alone |
| neighbour | A log record at `info` at the start of the command | Cases 5 to 13, 14 (a), 14 (b), 15 (a), 15 (b), 18 |
| neighbour | With `PERO_DAEMON_LOG_LEVEL=trace`, a record on standard output | Case 17 alone |
| neighbour | The client on another socket path | Cases 9 to 13, 14 (a) by the watchdog, 17, 18 |
| neighbour | The end of the input is a failure with the code 1 | Cases 5 to 13, 15 (b), 17, 18 |
| neighbour | `Mcp` behind the hidden `Wrapper` | Unit case 33 alone |
| neighbour | `Mcp` hidden | Unit cases 31 and 33, and case 1 |
| neighbour | An alias on `Mcp` | Unit case 33 alone |

**Survivors: none.** Every seeded fault is caught by at least one test, and the faults 44 to 49 fail where their rows say. Three are held by one unit test and by no acceptance case, by design: `reads_config` for `Mcp` (unit case 29), a variant behind the wrapper and an alias (unit case 33). An error line that also goes to standard output is held by case 16 alone.

Not seeded, because no test could tell and the statement rests on reading: a buffer, a thread or a clock in the arm that changes nothing a process shows (MW3); a second function that builds the same client (MW4); ME3 through a process; the branches of ME4 for the runtime and the socket; fault 88 of the harness; the lock of CV11; `terminate` for a collected child.

## What I ran

On the Mac, in the worktree, with `--locked`:

- Case 67 of `ops_wire_prune`, alone and first: 1 passed.
- The unit tests of `pero`: 45 passed.
- The unit tests of the harness: 22 passed.
- `mcp_wire`: 20 passed in parallel, 20 one at a time, and 20 in two more parallel runs.
- The seven frozen targets: `skeleton` 42, `api_server` 48, `cli` 54, `cli_wire` 27, `mcp` 93, `ops_wire_prune` 47, `ops_system_space` 41.
- `cargo fmt --all --check`: clean. `cargo clippy --workspace --all-targets --locked -- -D warnings`: clean.
- `scripts/check.sh`, whole: green, 109 lines `test result: ok`, none failed.
- The freeze and the reading cases 34 to 40, with the searches that they name.

In one Linux container (`ubuntu:26.04`, aarch64, `/bin/sh` is dash, an ordinary user, the source read-only, `/usr/bin/curl` present):

- `cargo fmt --all --check` and the linter: clean.
- Case 67 alone: 1 passed. The unit tests of `pero`: 45. The unit tests of the harness: 22, and its nine `conversation` tests one at a time: 9.
- `mcp_wire`: 20 in parallel, 20 one at a time, 20 in three more parallel runs.
- The seven frozen targets: `skeleton` 42, `api_server` 48 with its case 37 through `curl`, `cli` 54, `cli_wire` 27, `mcp` 93, `ops_wire_prune` 47, `ops_system_space` 41.

No `.pero` folder in the home folder at the start or at the end, on the Mac and in the container.

## What I only read

The specification, the test cases, design review 1 with its ruling, the notes; `crates/pero/src/main.rs`, `tests.rs` and `logger.rs`; the seven files of `tests/acceptance/tests/mcp_wire/` and `tests/acceptance/tests/mcp/support.rs`; the statements listed under “Not seeded”; the developer's logs.

## What nobody has verified

- A real agent host speaking to `pero mcp`.
- Linux on x86-64, and the whole of `scripts/check.sh` on Linux: the check on GitHub does both at the publish.
- The level `trace` in a `pero mcp` process: nothing reads the setting before 300.
- The window that CV11 narrows, happening.
- A standard input that cannot be read, and a standard stream that is closed and not merely unread.
- A termination signal during a write to a full pipe.
- What the daemon does with a command whose client has gone.
- Fault 88 of the harness by a test.
- The copy of the support file that D15 describes: the include stands by the ruling (P3-7 of the design review).

## Notes for later tasks

For 300: keep the `Mcp` arm as it is. Fault 46 shows that `mcp_reads_no_configuration_and_refuses_the_option_config` is the one test that turns when `reads_config` answers `true` for `Mcp`. Case 17 fails today only for a record that reaches standard output at the level `trace`; it proves nothing about the log until a `pero mcp` process writes a record at that level. A record at `info` for every command fails 14 of the 20 cases of `mcp_wire`. Case 15 (a) holds the failure on a closed pipe: the line and the code 1. The paragraph of the module documentation can be wrapped again when the stubs go (P3-1).

For 172: a command of 172 goes in front of `prune`, in `Commands` and in `COMMAND_NAMES`. Only the unit test `the_commands_stand_in_the_order_of_the_help_and_only_the_wrapper_is_hidden` holds the exact order, “no alias” and “only `wrapper` hidden”; no acceptance case of 175 fails for a variant behind the wrapper or for an alias. `reads_config` has no wildcard arm, so a new variant does not compile without its line there.

For 162: the variant of `ui` goes between `prune` and `mcp`; nothing goes between `mcp` and `wrapper`. The same unit test is the only guard of that place.

For 232: the variant of `install` goes between `prune` and `mcp`; as for 162.

For 173: use `Conversation` and build no second helper. Add the unit case of P3-8 of the design review when the file changes; written as a probe here, it passes against the frozen file. Know three limits: a conversation reaches one process and not a group (P3-4); a report of a write is paired with its call by its place in a channel (P3-2); `Output::stdout` and `line` read the bytes as UTF-8 with replacement, so a case about bytes that are no UTF-8 cannot compare them. A guard for “the file does not name `Child::kill`” searches by word (P3-3). The window of CV11 is the one of P3-4 of the design review.

## Left on disk

Only `rm` removes these; nothing of them is tracked.

- `target/cr1-175/` in the worktree: the scratch copy `tree/` (sources only, with the fault switch and the four probes), `linux/root.sh`, `linux/user.sh`, `fault.txt` and 35 log files. Its build folder was cleared with `cargo clean` (2.9 GiB).
- The empty folder `u175c` in the Docker build volume `pero-linux-target-137`; its build was cleared with `cargo clean` (4.6 GiB).
- One file that the tool wrote for an oversized search result of mine, outside the repository, in the tool results of the session.

## Refused commands, and slips

No command was refused. No `rm`, no `kill`, no push, no branch switch, nothing as root on the Mac; the `pero` binary was never started by hand, and no tracked file was edited for a probe.

One slip: a search of mine over the log of the whole check had wrong options and printed the log instead of a few lines. It changed nothing.
