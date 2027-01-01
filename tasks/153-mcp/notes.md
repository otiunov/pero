# 153-mcp: notes

## Design, iteration 1

### What the design is

`spec.md` and `test-cases.md` of this folder, and the section `153-mcp` of `docs/open-questions.md`. In one paragraph: `pero mcp` is a bridge that reads one JSON object per line, answers it, and reads the next. It serves both eras of the Model Context Protocol, the stateless revision `2026-07-28` and the revisions that open with `initialize` (`2025-11-25`, `2025-06-18`), and decides the era for every request from the request itself. It has one tool for every command of `COMMANDS`, through one code path that names none of them; the answer of the daemon is passed on as it is, and every failure of a call is a tool result with `isError`. It is written by hand with `serde_json`, adds no dependency, and does not touch the binary: the wiring is a task of its own, proposed as `1NN-mcp-wire`.

### What was read in the repository

`docs/concept.md` (“API and MCP” with “Investigation commands”, and “Access” with its three subsections “Authentication and authorization providers”, “Access to spaces” and “Agents working at the same time”), `docs/later.md` for what must stay possible, `CLAUDE.md`; the specifications of 152 and of 166, the notes for 153 in the specifications that the table of section 12 of the specification names, section 5.7 of 160; the code of `crates/pero-api/src/` (`client.rs`, `cli/mod.rs`, `lib.rs`, `tests.rs`, the signatures of `stub/mod.rs`), of `crates/pero-contracts/src/api/` (`command.rs`, `codec.rs`, `error.rs`, `access.rs` and the request and answer types), of `crates/pero-contracts/src/state/who.rs`, of `crates/pero/src/main.rs`; the harness files `lib.rs`, `served.rs` and `within.rs` of `tests/acceptance/src/`, the support file of the target `cli` and the failure cases of the target `cli_wire`.

### What was read of the protocol

The published specification at `modelcontextprotocol.io`, on 2027-01-01. The pages are listed in section 13 of the specification, with the seven statements that do not rest on a page. Every request to that site named a page of the public specification and nothing else.

Three facts decided the shape:

- The compatibility matrix of “Versioning and Compatibility”: a dual-era server works with every client; a modern server fails every client that opens with `initialize`; a legacy server fails every modern client.
- The MCP Inspector, the reference client, opens with `initialize` unless it is told otherwise.
- What the current revision obliges a server to do and a legacy revision does not know: to implement `server/discover`, to put `resultType` into every result, and to put the caching hints into the results of `server/discover` and of `tools/list`. With the information about the server in `_meta` of a result, which the revision recommends, these are the whole difference between the two forms of an answer in the specification.

### What was measured

A scratch crate under `target/design1-153/proto/`, built offline into a build folder of its own, on macOS on arm64. It used the lock file of the workspace, copied, so the versions are the pinned ones.

| What | Result |
| --- | --- |
| Request schemas with the root type `object` | 19 of 19 |
| Request schemas with a root description | 19 of 19 |
| Request schemas with `"additionalProperties": false` | 19 of 19 |
| Answer schemas with the root type `object` | 19 of 19 |
| All request schemas together | 13 717 bytes |
| All answer schemas together | 94 225 bytes |
| The line of `tools/list` as specified (legacy form) | 17 806 bytes |
| The same with the answer schemas as `outputSchema` | 112 335 bytes |
| A raw line feed in either line | none |
| `clap` with an arguments type without a field | no argument parses; an extra argument has the exit code 2; `--help` the exit code 0 |
| A sketch of `mcp` with the signature of section 5.1, on a runtime of one thread, a `Cursor` as the input and a socket that nothing serves | compiles and returns `Ok(())`; it answered a `ping`, a line that is no JSON, a line of `MAX_MESSAGE_BYTES + 1` bytes, an unknown tool, a call without a daemon (a tool result with `cannot connect to the daemon on the socket …`) and a `tools/list` without a line feed at its end, and it wrote nothing for an empty line and for a notification |

Not measured: the size of the `pero` binary with the module in it; the sketch against a served socket; anything on Linux.

### What was not run

No test of the repository, not `scripts/check.sh`, no acceptance target, no container. No library was fetched: `rmcp` is not in `Cargo.lock`, and what section 8 of the specification says of it rests on memory.

### For the design reviewer

- The rows for the board are in section 11 of the specification: one new task, `1NN-mcp-wire`, and one sentence for the row of 300. This task is not split.
- Five entries of `docs/open-questions.md` are for the person (A1, A3, A5, A6, A11); none blocks the task.
- Two acceptance cases read a member of an answer of the stub (66 and 67); they are to be checked against F2 of 156 and of 159.
- Two choices that a reviewer may want the other way: D17 (the acknowledgement of `subscriptions/listen`; the other answer is the error `-32601`, which takes the acknowledgement and case 30 out of the design) and A12 (the legacy revisions in `supportedVersions`; the other answer changes two lists).
- Seven statements about the protocol do not rest on a page that was read; section 13 of the specification names them one by one.

### Left on disk

Under `target/`, which git ignores; nothing can remove them but `rm`, so they stay:

- `target/design1-153/proto/` (`Cargo.toml`, `Cargo.lock`, `src/main.rs`)
- `target/design1-153/proto-out.txt`, `proto-out2.txt`, `proto-err.txt`, `proto-err2.txt`

The build folder `target/design1-153/build/` was cleared with `cargo clean` and is gone. The sketch named a socket in the system temporary folder and created nothing there.

### Refused commands and slips

No command was refused. Two slips, neither with an effect: one page of the published specification was asked for under a wrong address and was found through the index of the site; one `git diff` was typed with an option behind the path, failed as a wrong usage and was not needed.
