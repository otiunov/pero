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

## Acceptance tests: paused

Step 2a was paused by the person before it was finished. **Nothing is frozen by this commit.** The section “Acceptance tests” with the full lists is not written yet; this section is the record to continue from.

### What is written

- The branch was updated with main first: merge commit `7bbf8e6`.
- The target `tests/acceptance/tests/mcp/`, all new, 92 tests for the 67 cases: `main.rs`, `support.rs`, `arguments.rs` (cases 1, 2; 2 tests), `lines.rs` (3 to 14; 16), `shape.rs` (15 to 23; 15), `modern.rs` (24 to 34; 13), `legacy.rs` (35 to 43; 9), `call.rs` (44 to 52; 13), `errors.rs` (53 to 55; 4), `version.rs` (56 to 59; 7), `no_answer.rs` (60 to 63; 4), `stub.rs` (64 to 67; 9). No manifest line is needed and none was added; no other file under `tests/acceptance/` and nothing under `crates/` is changed.
- Cases with several forms: 6 (a, b), 9 (a to d), 13 (a, b), 18 (1, 2), 22 (a to d), 23 (a to c), 28 (a to c), 47 (a to d, and a form e from finding F9 of design review 1: a modern call that fails the three checks), 53 (1, 2), 57 (a to c), 59 (1, 2), 66 (a to e).

### What ran, against a stand-in of my own

The stand-in is `target/acc-153/tree/crates/pero-api/src/mcp.rs` in a scratch copy of the tracked tree, written from the specification alone; the scratch copy also has one line more in `crates/pero-api/src/lib.rs` (`pub mod mcp;`) and one `[[test]]` entry in `tests/acceptance/Cargo.toml` that points at the test files of the worktree. Neither the designer's nor the reviewer's scratch was read. Every command had `--locked --offline` and a time limit.

- macOS: `ops_wire_prune case_67` first and alone, 1 passed; the target `mcp`, 92 passed, twice; `cargo fmt --all -- --check` clean after corrections by hand; `cargo clippy -p pero-acceptance --all-targets -- -D warnings` clean after two type aliases in the tests (`lines.rs`, `stub.rs`) and three corrections of the stand-in.
- Linux, one container `pero-linux-acc-153` (`ubuntu:26.04`, rustc 1.101.0, the worktree read-only, the tests as the user 1001): `ops_wire_prune case_67` 1 passed; `mcp` 92 passed three times and once on one thread; the faults `banner`, `keep_era`, `text_from_value`, `api_error_as_error`, `no_result_type` and `notification_answered` fail the cases that F1 to F6 of `test-cases.md` name; no process and no `.pero` left; `/tgt/u153a/t` cleared with `cargo clean` (1.6 GiB).
- Faults on macOS, one run of the test program for each (`target/acc-153/faults-1/summary.tsv`, `failed.tsv`): 146 seeded, 143 caught, 3 survivors:
  - `text_trimmed` (the text of a result is the body without the white space at its ends): no body of a case has white space at an end. Proposal: a further form of case 48 with a line feed behind the object (TR5).
  - `empty_body_for_no_arguments` (a call without arguments sends a body of zero bytes): “Requests” counts zero bytes as `{}`, as in 152. Proposal: one line in case 45 that the three bodies are the two bytes `{}` (TC5), or a unit test of the developer.
  - `success_by_body` (an answer is read as an error by its body and not by its status): case 54 has a 200 whose body is an error, which this fault reads right; no case has a status other than 200 with a body that is no error and reads as an object. Proposal: a further pair in case 59 or case 54, such as 500 and `{"ok":true}`, which TR3 makes `UNREAD`.
- **Not run after the last change:** `errors.rs` was changed after all of the runs above (the count of the codes of case 53 is now `ErrorCode::ALL.len() - 2` and not the literal 9). That file has not been built since.

### What is not done, and the exact next step

1. In the scratch copy (`target/acc-153/tree`, build folder `target/acc-153/build` through `CARGO_TARGET_DIR`): `cargo fmt --all -- --check`, `cargo clippy -p pero-acceptance --all-targets -- -D warnings`, then the target `mcp` three times and once with `--test-threads=1`, because of the change of `errors.rs`; then the container once more (`target/acc-153/run/linux-outer.sh` and `linux-inner.sh`, log `target/acc-153/logs/07-linux.log`).
2. Write the section “Acceptance tests” of this file: the files, the tests by case, what ran, the fault table from `failed.tsv`, the survivors, what is left on disk, the slips, and the list below in full.
3. `cargo clean` of `target/acc-153/build`, `ls -d ~/.pero`, the commit that the freeze will name, and the hand-back.

### For the list “Assertions beyond the words of the cases” (draft, to be completed)

- “Clean” asks for exactly one `flush` behind every write, the last one too, and fails on two; a `flush` before the first write is not counted (B4).
- Every case is one input unless it says otherwise, also where its requests share an id (B2, B3): 22 (a), 22 (c), 35.
- Case 13: exactly one call of `write` in both forms, and in (b) the one write is clean with the failed `flush` behind it (FR7, B4).
- Case 16: the lines are written as texts, and the expected id is what `serde_json` reads from the text of the id (MS7).
- Cases 26 and 28 (c): the error is compared whole, with `data` (5.2).
- Case 32: “letters” are the ASCII letters.
- Case 40: the answers 2 and 3 are compared whole; case 42: the answers 1 and 2 are compared whole (DI1, DI2, TL2, 5.3).
- Case 47 form e, added from F9 of design review 1 (ER2, ER3, TC1 to TC4).
- Cases 48, 58 and 65: the whole message is compared as well (5.4, TR5); case 58 also checks its literal note against `safe_text`.
- Case 51: `MAX_REQUEST_BYTES` is asserted to be 1 048 576, and the one request is named `workflow_check`.
- Case 53: the loop has `ErrorCode::ALL.len() - 2` codes.
- Cases 60 to 63: after the check of how the text starts, the result is compared whole as `FAIL` of the text that was found, in case 60 the third as `M` of it (5.3, 5.4); the expected start goes through `safe_text`. Case 61 asserts that the socket file is there.
- Case 64: one stub, the seven requests of the test first, then one input with the seven calls. Case 65: `direct("run_show", J)` is made before the second bridge. Case 66 (b): the `tools/list` has the id 2. The requests of a stub are not asserted: only a `Canned` records them.
- Cases 65 and 67: the status of `direct` is asserted to be 200.
- “Requests” has the meaning of 152: a body of zero bytes counts as `{}`. A `Canned` without an answer for a command answers the error `internal`.
- `TOOLS` of the support file leaves `description` out when the schema has none (TL3); case 32 asserts that every tool has one.
- Every case with a server ends with `stop()`, so a server thread that ended with a panic fails the case.

### Questions for the specification review (draft)

- Case 55 says “all four as escapes” and “the four real characters”; its body has three escapes (`\u001b`, `\n`, `\u202e`). The test uses the body as it is given.
- F9 of design review 1, first item (a line of more than the bound that holds only spaces): no test, as the review says.
- No disagreement between a case and a statement was found.

### Left on disk, and slips

- `target/acc-153/` in the worktree, ignored by git and kept to continue from: `tree/` (the scratch copy with the stand-in), `build/` (the build folder, not cleared), `run/` (the fault script and list, the two container scripts), `logs/`, `faults-1/`.
- Docker: the empty folder `/tgt/u153a` in the volume `pero-linux-target-137`. No container is left: the one run was `docker run --rm --init` under an outer time limit. No process is left, and the home folder has no `.pero`.
- Slips: one `grep` whose pattern held backticks inside double quotes, so the shell tried to run three words as commands, with no effect; one `pgrep` with an option it does not have, which failed as a wrong usage; one `sleep 100` while waiting for a background run, where the rule asks to wait for the notification. No command was refused.
