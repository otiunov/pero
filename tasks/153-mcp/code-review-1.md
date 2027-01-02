Verdict: approved

# Code review 1 of 153-mcp

Reviewed: the local diff `git diff main...HEAD` of the branch `task/153-mcp` at `d1048b6` (code in `306123d`, notes in `d1048b6`), against `tasks/153-mcp/spec.md`, `test-cases.md`, the ruling at the end of `design-review-1.md`, the sections “API and MCP”, “Investigation commands”, “Access” and “Secrets” of `docs/concept.md`, and `CLAUDE.md`.

No P0, no P1 and no P2 finding. Four P3 findings for the backlog. `scripts/check.sh` is green in the worktree.

## Findings

### P3-1. A text of the caller leaves in two errors without `safe_text`, and no test holds either reading

`crates/pero-api/src/mcp/message.rs:126-128` (`Fault::tool`) and `:130-139` (`Fault::unsupported`). Specification 5.2 (the sentence under the table), D9, B4, 5.4.

The name of an unknown tool (`E_TOOL`) and the version that was asked for (`requested` of `E_UNSUPPORTED`) are cut to their first `SHOWN_CHARS` characters and written as they came. A run shows what leaves for a text that holds ESC `[31m`, a carriage return, a line feed, U+007F, U+009B, U+2028 and U+202E: the first three leave as the JSON escapes `\u001b`, `\r` and `\n`, so the line stays one line (B4); U+007F, U+009B, U+2028 and U+202E leave as their own bytes. The same holds for the `id` that is echoed.

The developer's reading is the literal one of 5.2, which gives both texts as “the first `SHOWN_CHARS` characters” without `S(…)`, where 5.4 writes `S(…)` at every place it means it. The body of D9 speaks of the sentences of a tool result and of texts of the daemon. Only the heading of D9, “a sentence that the bridge writes itself goes through `safe_text`”, reads wider, and `Unknown tool: <name>` is such a sentence. So the code does not contradict the specification, and the specification does not decide the question in one place. The text goes back to the party that sent it, is at most 128 characters long, and D7 (case 55) already lets such a character through inside `structuredContent`; it is no break of security.

Neither reading is held by a test: the two seeded faults that pass both texts through `safe_text` survive the unit tests and the frozen target. The decision is recorded in `notes.md` (“Departures and questions”, 2) and not in `docs/open-questions.md`. For the next change of the specification: say in 5.2 which it is, and add one case with an unsafe character in a tool name and in a version.

### P3-2. The test of the reserved space does not reach the cap, and FR3's bound while a long line is read is held by reading alone

`crates/pero-api/src/tests/mcp.rs:403-432` (`u3_the_reader_of_lines_keeps_nothing_of_a_message_over_the_bound`, the assertion at `:429`) and `crates/pero-api/src/mcp/lines.rs:88-97` (`keep`). Specification FR3, second sentence; `test-cases.md` U3 and R3.

The test feeds pieces of 65 536 bytes. Doubling from 65 536 lands exactly on 4 194 304, so `capacity() <= MAX_MESSAGE_BYTES` holds with and without the `.min(…)` of `keep`: the seeded fault that removes the cap survives. With pieces of another size, which a real standard input gives, the cap is what keeps the reserved space within the bound (pieces of 1 100 000 bytes reserve 4 400 000 bytes without it). A second seeded fault, which keeps every byte of a long line while it is read and only then refuses it, survives too: U3 asserts the answers, as `test-cases.md` says, and R3 leaves the bound to reading.

The code is right: I read it (R3 below) and measured it (a line of 256 MiB: 4 194 304 bytes live at the peak). The gap is in the tests only. For the backlog: one more assertion with pieces that do not double to the bound.

### P3-3. One line within the bound can make the bridge hold up to 18 times the bound

`crates/pero-api/src/mcp/message.rs:243` (`serde_json::from_slice::<Value>`) and `crates/pero-api/src/mcp/tools.rs` (`call`, the arguments written as a body). Specification D16 and A9; `CLAUDE.md`, lightness budget.

D16 bounds the line, and the reason it gives is the memory of the bridge. The line is then read into a `serde_json::Value`, where an element of two bytes of text (`0,`) takes 32 bytes. Measured in a scratch copy with a counting allocator (live bytes, a debug build on macOS arm64): a line of exactly the bound that is a list of the digit 0 is answered with `Invalid Request` after 68.0 MiB were live; a `tools/call` whose arguments are such a list reaches 72.0 MiB, and is then refused with the sentence of a large request without being sent. That is the largest I found. It is finite, as D16 asks, it lasts for one message, and the line comes from the process that started the bridge under the same user; the budget of `CLAUDE.md` is stated for the idle daemon. So it is no finding against the code, which does what the specification says. For the backlog and the next change of the specification: either the bound of D16 is stated as a bound of the line and not of the memory, or a line is checked before a `Value` is built of it.

### P3-4. The notes count 13 new unit tests; there are 12

`tasks/153-mcp/notes.md:558`. `crates/pero-api/src/tests/mcp.rs` holds 12 tests (`u1`, `u2`, two of `u3`, `u4`, `b4`, `u5` to `u10`), and 136 is 124 and 12. The table of the notes above that line lists them rightly.

## The eight points of the main session

1. **Text without `safe_text`.** See P3-1. A control character below U+0020 cannot reach the line raw, because `serde_json` escapes it; a host that reads the JSON gets the character back as it sent it. U+007F to U+009F, U+2028, U+2029 and the characters that reorder text leave raw. The specification allows it by the letter of 5.2 and does not forbid it anywhere; the developer's reading is the specification's, with the heading of D9 as the one sentence that can be read otherwise.
2. **Bounds.** A long line is cut while it is read: at the first piece that would take the held bytes over the bound, what is held is dropped (`lines.rs:59-61`), and the rest of the line is taken from the buffer of the reader and forgotten (`lines.rs:66-67`). Measured: a line of 256 MiB in pieces of 64 KiB, 4 194 304 bytes live at the peak; 64 MiB in pieces of 8 KiB, the same; a line of three times the bound that lies whole in the buffer of the reader, 1 474 bytes. Nesting: `serde_json` is built without `unbounded_depth` (`cargo tree -e features -i serde_json`: alloc, default, float_roundtrip, std), so a message deeper than 128 is `E_PARSE` (the bound in opening brackets: 4.0 MiB live), and the code has no recursion of its own over a message. An `id` that fills the bound is echoed whole (16.0 MiB live, an answer of 4 194 301 bytes). A tool name that fills the bound is shown by 128 characters (8.0 MiB live, 204 bytes written). An object of very many members: 48.5 MiB. An input that never ends a line: nothing beyond the bound is held, nothing is written, and the function returns when the input ends; there is no timer (D19). The largest memory found is the 72.0 MiB of P3-3.
3. **The writer and the log.** `mcp.rs` writes nothing but an encoded answer and its line feed, in one `write_all`, followed by one `flush`. The module has no macro of `log` and no printing macro, so neither a body of the daemon nor an argument of a call can reach a log from here.
4. **One message at a time.** No `spawn_local`, no `spawn_blocking`, no task and no thread. The loop holds the reader, the writer and the client and nothing else between two messages. The end of the input ends the function with `Ok(())`; an error of the reader ends it with `McpError::Input`, an error of `write_all` or of `flush` with `McpError::Output`, each with the error of the system as `#[source]`.
5. **The two eras.** `request` (`message.rs:280-324`) reads the era from the request and from nothing else; no value lives from one message to the next. So an `initialize` behind a modern request is served as the legacy request it is, a second `initialize` is answered as the first was, and a message with a method and without `id` is never answered, whatever stands around it (MS5). The seeded fault that keeps the era of the first request fails cases 40 and 42 and four more.
6. **The tool list.** `tools::list` walks `COMMANDS`; the name, the description, the hints and the two schemas come from the entry, the schemas from the functions of the entry. The module holds no name of a command outside the text of `INSTRUCTIONS`, which 5.3 gives, and no text of a schema; no `match` decides by a tool name.
7. **Code rules.** `McpError` is a `thiserror` enum with the two variants of 5.5 and `#[source]` on both; no `String` as an error, no `anyhow`, no `Box<dyn Error>` in a signature. No `unwrap`, `expect`, `panic!`, `todo!`, `unimplemented!`, `unreachable!` and no `unsafe` outside the tests. A protocol message is read as a `Value` and carries no `deny_unknown_fields`, as the specification says; the error of the API is read as the contract type `ErrorBody`, which has it. The public items of `pero_api::mcp` are those of 5.1 and no other; the three modules `lines`, `message` and `tools` and what the unit tests call are `pub(crate)` and reach no public signature.
8. **Files.** `git diff --name-only main...HEAD` lists 24 files, all of section 9: five new and two changed files under `crates/pero-api/src/`, `docs/open-questions.md`, the twelve files of `tests/acceptance/tests/mcp/`, and four of the task folder. Nothing under `crates/pero/`, `crates/pero-contracts/`, `cli/`, `server/`, `stub/`, `client.rs` or `tests/acceptance/src/`. `Cargo.lock` and every manifest are unchanged; no dependency was added.

## What the ruling of the design review asks

- **U10 is among the unit tests**: `u10_a_line_of_spaces_over_the_bound_is_answered_and_not_skipped` (`tests/mcp.rs:713`). The seeded fault that lets FR2 decide before FR3 fails it and nothing else, so this test alone holds the order.
- **Flush only behind a write.** `mcp.rs` calls `flush` in one place, behind the `write_all` of an answer that succeeded. A flush in front of the first write, which the frozen tests would partly let pass, fails the unit test `b4_…` and five more unit tests, and case 13 (b) of the frozen target.
- **B4 is exact**: one `write_all` and one `flush` for each message, none in front of the first message, none for a blank message, none when the input has ended. The faults “the line feed is a second write”, “no flush”, “two flushes” and “a flush at the end of the input” each fail the unit tests and more than 80 frozen tests.

## The specification, statement by statement

I read every statement of section 6 against the code: AR1, B1 to B7, FR1 to FR7, MS1 to MS10, ER1 to ER5, DI1 to DI4, TL1 to TL6, TC1 to TC6, TR1 to TR5, DV1 to DV3, ID1 and ID2, with the table of 5.2 and the results of 5.4. Each holds. Behaviour that the specification does not ask for: none found. The ten places the developer names as decided by the code (`notes.md`, “Departures and questions”) are readings the specification allows; the second is P3-1.

The cases for reading of `test-cases.md`:

| # | Result |
| --- | --- |
| R1 | Holds. The module names no file, environment variable, process, thread, task, clock, timer, signal or macro of `log`. |
| R2 | Holds. See point 6. |
| R3 | Holds. `held` grows only in `keep`, only while the message is within the bound, and its reserved space is capped at the bound. See P3-2 for what the tests hold of it. |
| R4 | Holds. See point 4. |
| R5 | Holds. `serde_json` can fail in three places: the schema of a tool and the body of a call answer `E_INTERNAL`; the answer itself goes through `encode`, which answers `E_INTERNAL` with the `id` and has a fixed line behind that. No `unwrap` and no `expect`. |
| R6 | Holds. `daemon_status`, `workflow_show`, `workflow_apply` and `workflow_delete` are names of `COMMANDS`; `summary.accepted.version` and `base_version` are fields of the merged contracts; the form of an error is that of 5.4. |
| R7 | Holds. See points 7 and 8. |

The commands of `test-cases.md`: C1 green (below). C2 holds (point 8). C3: the target `mcp` passed twice in a row in the worktree, 93 and 93. C4: my own search of `tests/acceptance/tests/mcp/` for a started process or the path of the executable finds nothing; I did not look up the exact search of 027.

## Seeded faults

In a scratch copy of the tree under `target/cr1-153/tree`, with its own build folder and `--locked --offline`; no file of the worktree was changed. Every fault is a branch behind one switch, so one build served all runs. Each fault ran against the unit tests of `pero-api` with the filter `mcp` (12 tests) and against the frozen target `mcp` (93 tests). Without a fault the copy gave 136 and 93 passed. The gross fault F1 ran first: 90 of the 93 frozen tests failed.

**120 seeded, 116 caught, 4 survive.** 24 are caught by both, 89 by the frozen target alone, 3 by the unit tests alone (an interrupted read that is an error: U2; FR2 before FR3: U10; `encode` without the `id`: U9).

F1 to F6 of `test-cases.md` each fail the cases named there: F1 cases 5 and 14 (90 tests); F2 case 18 in both forms and case 41 (5 tests); F3 case 48 in both forms (11 tests); F4 cases 53 and 66 (14 tests); F5 cases 24, 31 and 42 (7 tests); F6 cases 40 and 42 (6 tests).

The survivors:

| Fault | What it shows |
| --- | --- |
| The unknown tool name goes through `safe_text` | The specification leaves it open. P3-1. |
| `requested` goes through `safe_text` | The same. P3-1. |
| The reserved space of the reader is not capped | A gap in a unit test. P3-2. |
| A long line is held whole while it is read | By design of `test-cases.md` (U3, R3): held by reading and by my measurement, not by a test. P3-2. |

Three faults end in the watchdog of 60 seconds of one frozen case (a call that is sent again or twice, the version asked after no answer): caught, slowly.

## What I ran

On the Mac (macOS on arm64), each run under a time limit, the logs in `target/cr1-153/logs/`:

- `ls -d ~/.pero`: no such folder, at the start and at the end. Free disk: 140 GiB at the start and at the end.
- In the worktree: `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked`, alone and first: 1 passed.
- In the worktree: `scripts/check.sh`, in the background under a limit of forty minutes: exit code 0, “all checks passed”, 102 lines `test result: ok`, none of `test result: FAILED`, `... FAILED` or `panicked at`; the unit tests of `pero-api` 136 passed, the target `mcp` 93 passed.
- In the worktree: the target `mcp` twice more in a row: 93 passed, 93 passed.
- In the copy: `case_67` alone and first, 1 passed; without a fault 136 and 93 passed; the 240 runs of the faults; two probes of my own (memory and echo), 1 passed each.

On Linux, one container `pero-linux-cr1-153` (`docker run --rm --init` under an outer time limit, `ubuntu:26.04`, kernel `7.0.12-linuxkit aarch64`, `rustc 1.101.0`, an ordinary user, the worktree read-only, the build in `/tgt/u153c` of the volume `pero-linux-target-137`), on the code of `d1048b6`:

- `ops_wire_prune case_67`, alone and first: 1 passed.
- `cargo test -p pero-api`: 136 passed.
- `cargo test -p pero-acceptance --test mcp`: 93 passed, 93 passed a second time, 93 passed on one thread.
- No `.pero` in the home at the start and at the end, the temporary folder empty at the end, no process named `pero` left; `failed 0`, `runner exit 0`.

## What nobody has verified

- No agent host and no MCP Inspector has talked to the bridge, and the bridge has never read a real standard input or written a real standard output; that comes with 175-mcp-wire. What section 13 of the specification and the end of design review 1 list as unverified against the published protocol stays so; I read no text of the protocol in this review.
- On Linux the review ran the one case of `ops_wire_prune`, the tests of `pero-api` and the target `mcp`. The whole workspace, the formatter, the linter and `scripts/check.sh` did not run there in this review.
- The figures of memory are live bytes asked of the allocator in a debug build on macOS on arm64. They are not the resident size of a process, they do not count the moment in which a reallocation holds the old and the new block, and they were not measured on Linux.
- The faults are 120 that I chose by hand, not every change a tool could make.
- A very long answer of the daemon was not tried: `Client::post` (152, not of this diff) reads an answer of any length, and the bridge then holds the body, the value read of it and the text.
- The size of the binary was not measured. The `pero` binary was never started by hand.

## Left on disk

Only `rm` removes these, so they stay:

- `target/cr1-153/` in the worktree, ignored by git, 70 MB: `tree/` (the scratch copy with the seeded faults), `run/` (the list of the faults, the script of the sweep, the source of the probes), `faults-1/` (240 logs and `summary.tsv`), `linux/` (`outer.sh`, `inner.sh`), `logs/` (12 logs).
- The scratch build folder `target/cr1-153/build` was removed with `cargo clean` (9 447 files, 1.9 GiB).
- The build output of the worktree's own `target`, which the runs in the worktree updated and which was not cleaned.
- Docker: the empty folder `/tgt/u153c` in the volume `pero-linux-target-137`; its build was removed with `cargo clean` inside the container (5 371 files, 2.2 GiB). No container is left, and no new volume or image.

## Rules and slips

Nothing was pushed and no pull request was opened. No `rm`, no `kill`. No command was refused. No tracked file of the worktree changed but this one. Docker was asked four things: `docker version`, `docker volume ls` and `docker ps` once each, and the one `docker run`.

Slips, none with an effect on a tracked file:

- The first start of the fault sweep named its list and its output folder by relative paths, found neither, and did nothing but create the empty folder `target/cr1-153/faults-1`; the second start used it.
- The first build of the scratch copy failed on a name of mine that a parameter shadowed; corrected in the copy.
- The fault sweep is a script file that holds a loop, and the container ran in the background while the sweep was still running: two background runs at once, each waited for by its notification, with at most two test programs at a time. While waiting I read the line count of the summary file a few times.
- One search named a file that does not exist beside the folder it searched, and was repeated for the folder alone.

## For the board

For the integration tester:

- The check is green on the Mac at d1048b6 with 102 ok lines, and on Linux the tests of pero-api gave 136 passed and the target mcp 93 passed three times.
- The target mcp takes under a second; a frozen case that waits for an answer that never comes ends in its watchdog after 60 seconds, so a run of a minute means a failure and not a slow machine.
- The bridge is not wired into the binary, so there is nothing to start by hand and nothing of this task to try through the pero binary.

For 175-mcp-wire:

- The function mcp reads its input with blocking calls inside an async function, so while it waits for a line nothing else runs on the one thread of the runtime; that is what D12 asks, and the wiring must not expect another task to run beside it.
- The function calls write_all once and flush once for each message and never otherwise, so a buffered writer around the standard output is safe, and a locked standard input with a small buffer keeps the bytes beside the bound small.
- The end of the input returns Ok; an error of the reader returns McpError Input and an error of the writer McpError Output, each with the error of the system as its source. The wiring chooses the exit codes, and a host that goes away shows as an error of the writer.
- The name of an unknown tool, the version that was asked for and the id come back as they were sent, cut to 128 characters for the first two and whole for the id; characters from U+007F to U+009F and the marks that reorder text are not escaped. A test of the wiring that compares bytes should know this.
- One line within the bound of 4 194 304 bytes can make the process hold about 72 MiB for the time of that message.

For the backlog:

- The specification should say in 5.2 whether the tool name of E_TOOL and the requested version of E_UNSUPPORTED go through safe_text, and one case should hold the answer; today both readings pass every test.
- The unit test of the reader of lines should also feed pieces that do not double to the bound, for example pieces of 1 100 000 bytes, so that the cap of the reserved space is held by a test.
- D16 bounds the line and not the memory: a list of short elements takes 16 times its text as a value. Either the statement is reworded or a line is checked before a value is built of it.
- Client post of 152 reads an answer of the daemon of any length; a bound there would also bound the bridge.
- The notes of development 1 say 13 new unit tests where there are 12.
