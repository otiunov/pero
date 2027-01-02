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

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` as design review 1 approved them, before any code of the task. The branch was first updated with main: merge commit `7bbf8e6` (main at `d379afc`). The designer's scratch (`target/design1-153/`) and the reviewer's (`target/dr1-153/`) were not read. Of the crate of the task I read nine lines, the `pub mod` list of `crates/pero-api/src/lib.rs` in my scratch copy, to put the line of the stand-in there; nothing else of `crates/pero-api/src/`.

The tests do not compile in the worktree until the developer has built `pero_api::mcp` as section 5.1 of the specification gives it. They were checked against a stand-in of my own in a scratch copy (see “What I ran”).

The step was paused once by the person and taken up again. The commit of the pause, `ba32598`, froze nothing; between it and `e33d73e`, the first commit of this section, no test file changed.

The design reviewer ruled on the tests of `e33d73e`: `design-review-1.md`, “Ruling on the acceptance tests of step 2a”, commit `82c11f3`, changes requested. All 29 entries of the list below stand, and no test changes its meaning. Section E of the ruling asks five changes, and they are made behind `82c11f3`: one more assertion in the test of case 45 and one new test behind case 48, both in `call.rs`; one more pair in case 59, in `version.rs`; two words of case 55 in `test-cases.md`; and this section. Where this section says “the ruling”, it is that one.

### Files

All new. No existing file under `tests/acceptance/` is changed: no frozen target, no file of the harness, no entry of `Cargo.toml` (Cargo finds `tests/mcp/main.rs` by itself, as it finds the target `cli`). Nothing under `crates/` is changed.

| File | What it holds | Tests |
| --- | --- | --- |
| `tests/acceptance/tests/mcp/main.rs` | the rules of the target and the modules | |
| `tests/acceptance/tests/mcp/support.rs` | the helpers of “Conventions” of `test-cases.md`: the builders of the messages, the rows of 5.2, the results of 5.3 and 5.4, `TOOLS`, the writer `Out` with “clean”, the reader `Steps`, `Canned`, `nobody`, `canned`, `stub`, `direct`, “Requests”, `unread` | |
| `tests/acceptance/tests/mcp/arguments.rs` | cases 1 and 2 | 2 |
| `tests/acceptance/tests/mcp/lines.rs` | cases 3 to 14 | 16 |
| `tests/acceptance/tests/mcp/shape.rs` | cases 15 to 23 | 15 |
| `tests/acceptance/tests/mcp/modern.rs` | cases 24 to 34 | 13 |
| `tests/acceptance/tests/mcp/legacy.rs` | cases 35 to 43 | 9 |
| `tests/acceptance/tests/mcp/call.rs` | cases 44 to 52 | 14 |
| `tests/acceptance/tests/mcp/errors.rs` | cases 53 to 55 | 4 |
| `tests/acceptance/tests/mcp/version.rs` | cases 56 to 59 | 7 |
| `tests/acceptance/tests/mcp/no_answer.rs` | cases 60 to 63 | 4 |
| `tests/acceptance/tests/mcp/stub.rs` | cases 64 to 67 | 9 |

One target, `mcp`, with 93 tests for the 67 cases (92 at `e33d73e`; the ruling adds the second form of case 48). No test starts a process, names the executable or builds a `Command`; the only sockets are Unix sockets in the temporary folder of a `Sandbox`; no test sleeps. The waits are those of `Served::start`, of `within("the bridge", …)` around every call of the bridge, and of `wait_for` in case 62. The four texts of the search of task 027 (`pero_exe`, `get_program`, `get_envs`, `current_exe`) are in no file of the target, also not in a comment (C4 of `test-cases.md`).

### Tests and their cases

Every test is named `case_NN_…`; a case with several forms has one test for each, named `case_NN_form_X_…`.

| Cases | Tests |
| --- | --- |
| 1, 2 | `arguments::case_01_…`, `arguments::case_02_…` |
| 3, 4, 5 | `lines::case_03_…`, `lines::case_04_…`, `lines::case_05_…` |
| 6 | `lines::case_06_form_a_…`, `…form_b_…` |
| 7, 8 | `lines::case_07_…`, `lines::case_08_…` |
| 9 | `lines::case_09_form_a_…`, `…form_b_…`, `…form_c_…`, `…form_d_…` |
| 10, 11, 12 | `lines::case_10_…`, `lines::case_11_…`, `lines::case_12_…` |
| 13 | `lines::case_13_form_a_…`, `…form_b_…` |
| 14 | `lines::case_14_…` |
| 15, 16, 17 | `shape::case_15_…`, `shape::case_16_…`, `shape::case_17_…` |
| 18 | `shape::case_18_form_1_…` (the seven messages on `nobody()`), `shape::case_18_form_2_…` (the two on the `Canned`) |
| 19, 20, 21 | `shape::case_19_…`, `shape::case_20_…`, `shape::case_21_…` |
| 22 | `shape::case_22_form_a_…`, `…form_b_…`, `…form_c_…`, `…form_d_…` |
| 23 | `shape::case_23_form_a_…`, `…form_b_…`, `…form_c_…` |
| 24 to 27 | `modern::case_24_…`, `modern::case_25_…`, `modern::case_26_…`, `modern::case_27_…` |
| 28 | `modern::case_28_form_a_…`, `…form_b_…`, `…form_c_…` |
| 29 to 34 | `modern::case_29_…` to `modern::case_34_…`, one each |
| 35 to 43 | `legacy::case_35_…` to `legacy::case_43_…`, one each |
| 44, 45, 46 | `call::case_44_…`, `call::case_45_…`, `call::case_46_…` |
| 47 | `call::case_47_form_a_…`, `…form_b_…`, `…form_c_…`, `…form_d_…`, and `call::case_47_form_e_review_f9_a_modern_call_fails_the_same_three_checks`, which is not a form of the case list (see the list below, entry 12) |
| 48 | `call::case_48_the_text_of_an_answer_is_the_body_character_for_character`, and `call::case_48_form_b_the_white_space_at_the_ends_of_a_body_stays_in_the_text`, the second form, which the ruling gives and the case list does not have (see the list below, entry 31) |
| 49 to 52 | `call::case_49_…` to `call::case_52_…`, one each |
| 53 | `errors::case_53_form_1_…` (the legacy call), `errors::case_53_form_2_…` (`mcall`) |
| 54, 55 | `errors::case_54_…`, `errors::case_55_…` |
| 56 | `version::case_56_…` |
| 57 | `version::case_57_form_a_…`, `…form_b_…`, `…form_c_…` |
| 58 | `version::case_58_…` |
| 59 | `version::case_59_form_1_…` (the nine pairs with `SAME`: the eight of the case and the one of the ruling, entry 32), `version::case_59_form_2_…` (the first and the last pair with `OTHER`) |
| 60 to 63 | `no_answer::case_60_…` to `no_answer::case_63_…`, one each |
| 64, 65 | `stub::case_64_…`, `stub::case_65_…` |
| 66 | `stub::case_66_form_a_…` to `…form_e_…` |
| 67 | `stub::case_67_…` |

Nothing is left out: every case from 1 to 67 has its tests, and none needed a change of the harness or of a frozen file. No seed of a case was refused by the stub, so no seed was changed.

### Assertions beyond the words of the cases

Every assertion that says more than its case, and every decision that a case left to me, each with the statement it rests on. The design reviewer rules on this list. The statement names are those of section 6 of the specification; “5.2” to “5.4” are its sections.

The ruling (its section A): the entries 1 to 29 and every bullet stand as they are written here, entry 1 as “exactly one” and entry 12 as a frozen test. The entries 30 to 32 behind entry 29 are the three additions that the ruling asks.

In many tests, through `support.rs`:

1. **“Clean” asks for exactly one `flush` behind every write, the last write too.** The convention says “followed in the list by one `flush` before the next write”; the helper counts the calls of `flush` between a write and the next write or the end of the list, and fails on none and on two. A `flush` before the first write is not counted, because nothing was written before it. Given by B4 (“followed by one call of `flush`”). What it costs: a bridge that is right in everything else and calls `flush` once more when the input has ended fails 82 tests (the fault “one more `flush` at the end of the input” below). If the reviewer reads B4 as “at least one”, the helper changes in one place, the count in `clean`.
2. **A case is one input unless it says otherwise**, also where its requests have the same id, and an `id` that the case writes as `id` counts from 1 in the order of the case. One input each: 15, 17, 19, 20, 21, 22 (a) (five requests, four with the id 1), 22 (c) (three with the id 4), 25 (ids 1 to 20), 27 (1 to 8), 28 (a) (1, 2), 28 (b) (1 to 6), 29 (1 to 8), 35 (eight with the id 1), 36, 39 (1 to 7 for the seven, 8 and 9 for the two), 44 (from 1, in the order of the table), 46 (1 to 4), 47 (a) (1 to 5), 47 (b) (1 to 6), 47 (c) (1, 2), 47 (d) (1, 2). Given by B2 and B3: what a message is answered with does not depend on the message before it. Several inputs, each on a server of its own: 53 (one server for each code and for each form), 56 (one for each code), 59 (one for each pair).
3. **“Requests” has the meaning that 152 gives it**: exactly these requests in this order, each body compared as a JSON value, and a body of zero bytes counts as `{}`. Only a `Canned` records its requests, so no test against the stub (64 to 67) asserts them. The consequence for TC5 is the first of the three surviving faults below, which entry 30 now closes.
4. **A `Canned` that has no answer for a command answers the error `internal`** with the message `nothing is canned for <name>`, as in 152. Case 57 (b) (“without an answer of the case”) and case 43 (“`canned` without an answer”) use it.
5. **Every test that serves ends with `stop()`**, so a server thread that ended with a panic fails the test (the harness, `Served::stop`).
6. **`TOOLS` of the support file leaves `description` out when the request schema has no root description that is a string.** Given by TL3. The convention of `test-cases.md` says “its member `description` as `description`”; case 32 asserts that every tool has one, so with the merged contracts the two readings give the same value.
7. **“Unsafe” in case 59** is the list of 152, section 5.4, written anew in `support.rs`: U+0000 to U+001F, U+007F to U+009F, U+2028, U+2029, U+202A to U+202E and U+2066 to U+2069.

In single tests:

8. Case 9, forms (b) and (d): the long line ends with a line feed, and the request behind it has a line feed of its own. Given by FR3 (“goes on with the message behind its line feed”).
9. Case 12: the one write is checked to be clean although the result is an `Err`. Given by the convention (“every case checks that every write is clean”) and FR6 (“what was written stays written”).
10. Case 13, both forms: exactly one call of `write` reached the writer. In form (b) the one write that the writer took is clean, with the failed call of `flush` as the one behind it. The case names only the result, its text and the requests. Given by FR7 (“at once: nothing more is read, written or sent”) and B4.
11. Case 16: the seven lines are written as texts, so that each id reaches the bridge in the form of the case, and the expected id is what `serde_json::from_str` reads from that text. Given by MS7 (“a number of the same value”).
12. **Case 47, form e: a test that is no form of the case list.** `call::case_47_form_e_review_f9_a_modern_call_fails_the_same_three_checks`: on the server of case 45, one input with `mreq(1, "tools/call", {"name":7})`, `mcall(2, "nope", {})` and `mcall(3, "daemon_status", [])`; the answers are `err(1, E_NAME)`, the error `Unknown tool: nope` with the id 2 and `err(3, E_ARGUMENTS)`; requests `[]`. It comes from finding F9 of design review 1 (“No case sends a modern `tools/call` that ends in `E_NAME`, `E_TOOL` or `E_ARGUMENTS` … one line in case 47 is enough”). Given by ER2, ER3, TC1 to TC4 and 5.2 (an error has the same form in both eras). If the reviewer does not want it among the frozen tests, it is one function of `call.rs` and nothing else refers to it.
13. Cases 26 and 28 (c): the error is compared whole, with its member `data` and with `supported` in it, where case 26 names only `requested` and case 28 (c) writes `err(id, E_UNSUPPORTED)`. Given by 5.2 (“`E_UNSUPPORTED` has `data` …”) and case 25.
14. Case 32: “letters” are the letters of ASCII. Given by the protocol's rule for a tool name, which the case quotes (“1 to 128 characters of letters, digits, `_`, `-` and `.`”).
15. Case 40: the answers 2 and 3 are compared whole, as the result of `initialize` of 5.3 for their version, where the case says that they “name” the version. Case 42: the answers 1 and 2 are compared whole, as the answers of the cases 24 and 38, where the case names only the answers 3 and 4. Given by DI1, DI2, TL2 and 5.3 (“a result has exactly the members that its row names”).
16. Case 47 (b) and (c): the message is compared whole, so the error has the two members `code` and `message` and no other. Given by 5.2 (“`error` has a third member `data` only in the row of `-32022`”).
17. Case 48: beside the three checks of the case the whole message is compared with `res(1, GOOD(RAW))`. Given by 5.4 and TR5.
18. Case 51: `MAX_REQUEST_BYTES` is asserted to be 1 048 576, the number that the sentence of the case holds; the two lengths that define `k0` are asserted; and the one request is asserted to be of `workflow_check`. Given by TC5 and 5.4 (`LARGE`).
19. **Case 53: the number of codes of the loop** is asserted to be `ErrorCode::ALL.len() - 2` and not zero. It checks the start of the case, that both codes the case leaves out are codes of the table, and it pins no number of codes: a later code of the contracts does not fail the test.
20. Case 56: the note, written out in the test as the case gives it, is also compared with the helper `note_text`, which the cases 59 and 66 use. It checks the helper.
21. Case 58: beside the text of the second entry the whole message is compared, as the result of case 56 with this note, and the literal note is compared with `safe_text` of `NOTE` for the version with its two real characters. The requests are not asserted; the case names none. Given by 5.4, DV2 and D9.
22. Case 59: “holds no unsafe character” and “starts with …” are asserted on the sentence and on the note that the test computes, and the whole comparison of the message then holds the written texts to them.
23. Cases 60, 61, 62 and 63: after the check of how the text starts, the result is compared whole, as `FAIL` of the text that was found, and in case 60 the third answer as `M` of it. So the result has no member beyond `content` and `isError`, and the modern one has `resultType` and `_meta` with their values. The expected start goes through `safe_text`, which changes nothing in the path of a sandbox. Given by 5.3, 5.4 (`FAIL(sentence)` holds `S(sentence)`), ER5 and TR4.
24. Case 61: the test asserts that the socket file is there after the listener is dropped. It checks the start of the case.
25. Case 62: the listener does not block, so that `wait_for` can poll for the connection and the look for a second connection returns at once; “no second connection waits” is `accept` answering `WouldBlock` after the bridge has ended. The thread and its reading of one whole request have the form of case 14 of 166.
26. Case 64: one stub; the seven requests of the test (`direct`) are made first and each status is asserted to be 200, then one input holds the seven calls with the ids 1 to 7. Given by B2 and TR5: the seven tools only read.
27. Case 65: the first answer is compared whole, as `res(1, GOOD(text))` of the text that was found, so `structuredContent` is what the text reads as. `direct("run_show", J)` is made before the second bridge, and its status is asserted to be 200. Given by TR1 and TR5.
28. Case 66: in form (b) the `tools/list` has the id 2. In the forms (d) and (e) the request for the version cannot be seen at the stub, so the two forms hold DV1 to DV3 only by the one entry and the two entries of `content`.
29. Case 67: the status of `direct("workflow_show", …)` is asserted to be 200.

Added by the ruling, which is their text together with its sections D and E; `test-cases.md` is not changed for them:

30. **Case 45: the body of each of the three requests is the two bytes `{}`.** Behind the check of the requests and in front of `stop()` the test asserts that `calls()` of the server has three entries and that the body of each is exactly `b"{}"`. “Requests” alone counts a body of zero bytes as `{}` (entry 3). Given by TC3 (arguments that are not there are the empty object) and TC5 (the body is that object as `serde_json` writes it); the ruling, section D, item 1, and section E, change 1.
31. **Case 48, form b: a test that is no form of the case list.** `call::case_48_form_b_the_white_space_at_the_ends_of_a_body_stays_in_the_text`: the constant `ENDS` is one space, the object `{"ok":1}` and one line feed, ten bytes; `canned` with `run_show` → 200 and `ENDS`; one input with `call(1, "run_show", {})`; one write; the text of the one entry of `content` is `ENDS`; the whole message is `res(1, GOOD(ENDS))`. The test of case 48 that was there keeps its name and every line. Given by TR5 (byte for byte); the ruling, section D, item 2, and section E, change 2.
32. **Case 59: a ninth pair, the status 500 and the body `{"ok":true}`**, directly behind the pair of 500 and `oops` in `unreadable()`. The first form expects it as it expects the other pairs: `FAIL` of the sentence of `unread`, and the two requests. The first and the last pair of the list are the two of before, so the second form is unchanged. Given by the sentence above TR1 (every status but 200 is read as an `ErrorBody`) and TR3 (a read that fails is `UNREAD`); the ruling, section D, item 3, and section E, change 3.

What a case leaves open and the test decides (no assertion rests on it, or it is said above):

- **The seeds of the cases 64 to 67** are written as 152 writes them: `ME` is `Seed::new().user(<the user id of the test>, "tester")`; `rec("team", "hello", 1, HELLO, F)` is the record of version 1 with the hash of `HELLO`, accepted at `t0()` by the user `tester` through a reload, with the source file `F` and the source root `F` without `/pero/hello.yaml`; `HELLO` is the text of 020. The stub accepted every seed as written.
- **Case 8:** the byte `0xC3` stands between `pi` and `ng` of the method.
- **Case 14:** only what the case names is compared: 14 clean writes, which of them have an `id` and which id, and the method of the eleventh.
- **Case 25:** the request of `tools/call` has the params `{"name":"daemon_status","_meta":…}`, the other three `{"_meta":…}`.
- **Case 54:** the requests are not asserted; the case names none.
- **Case 55:** the body is the one of the case, with its three escapes (see “Questions for the specification review”; the case text now says three).
- **Case 63:** the first action serves the `Canned` with `Served::start` of the harness on the socket of the sandbox, and the second stops that server with `Served::stop`.

### What I ran

Everything ran in a scratch copy of the tracked tree after the merge, `target/acc-153/tree`, made with `git checkout-index -a --prefix=target/acc-153/tree/`. The copy differs from the tree in three places, none of them tracked: the stand-in `crates/pero-api/src/mcp.rs`, written from the specification alone; the line `pub mod mcp;` in `crates/pero-api/src/lib.rs`; and one `[[test]]` entry in `tests/acceptance/Cargo.toml` whose path points at `tests/acceptance/tests/mcp/main.rs` of the worktree, so the copy builds the very files that are committed. No expected value of a test comes from the stand-in or from any code. Build folder on the Mac: `target/acc-153/build`, given with `CARGO_TARGET_DIR`; in the container `/tgt/u153a/t` of the volume `pero-linux-target-137`. Every command had `--locked --offline` and a time limit.

One test file changed after the first series of runs: `errors.rs`, entry 19 of the list above (before it the count was the literal 9). The second series ran on the committed files of `e33d73e`. The third series ran after the ruling, on the committed files of `e8592ac`, the commit that holds the changes 1 to 4 of its section E: the two test files did not change between that commit and the runs, and the commit behind it changes this file only.

macOS, first series (before the change of `errors.rs`):

| Command | Result |
| --- | --- |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67`, first and alone | 1 passed |
| `cargo test -p pero-acceptance --test mcp`, twice | 92 passed, twice |
| `cargo fmt --all -- --check` | first 13 places in the new test files and 7 in the stand-in; corrected by hand; then clean |
| `cargo clippy -p pero-acceptance --all-targets -- -D warnings` | first three findings in the stand-in, then two in the tests (`type_complexity`, answered with a type alias in `lines.rs` and one in `stub.rs`); then clean |
| the test program once for each of 146 faults | 143 fail at least one test, 3 fail none (see “The faults”) |

macOS, second series, on the committed files:

| Command | Result |
| --- | --- |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67`, first and alone | 1 passed |
| `cargo fmt --all -- --check` | clean |
| `cargo clippy -p pero-acceptance --all-targets -- -D warnings` | passed, no warning |
| `cargo test -p pero-acceptance --test mcp`, three times | 92 passed, three times |
| the same with `-- --test-threads=1` | 92 passed |
| the test program once for each of the 146 faults, again | the same 143 and the same 3, and for every fault the same tests fail as in the first series |
| `ls -d ~/.pero` at the start and at the end of both sittings | no such folder |
| `cargo clean` of the build folder, at the end | 9930 files, 1.8 GiB removed; the folder is gone |

macOS, third series, after the ruling, on the committed files of `e8592ac` (a new build of the whole copy, because the build folder had been cleared):

| Command | Result |
| --- | --- |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67`, first and alone | 1 passed |
| `cargo fmt --all -- --check` | clean |
| `cargo clippy -p pero-acceptance --all-targets -- -D warnings` | passed, no warning |
| `cargo test -p pero-acceptance --test mcp`, three times | 93 passed, three times |
| the same with `-- --test-threads=1` | 93 passed |
| the test program with the fault “a call without arguments sends a body of zero bytes” | 92 passed, 1 failed: `call::case_45_…`, at the new assertion (the body is no byte and not `{}`) |
| with the fault “the text is the body without the white space at its ends” | 92 passed, 1 failed: `call::case_48_form_b_…` (the text is `{"ok":1}` and not `ENDS`) |
| with the fault “a status that is not 200 with a body that is no error is read as a success” | 92 passed, 1 failed: `version::case_59_form_1_…`, at the new pair (the text is `{"ok":true}` and not the sentence of `UNREAD`) |
| `ls -d ~/.pero` at the start and at the end | no such folder |
| `cargo clean` of the build folder, at the end | 8682 files, 1.8 GiB removed; the folder is gone |

So of the committed files: 93 passed, three times and once on one thread; the format check and the linter are clean; and each of the three faults of section D of the ruling fails at least one test. The order: the format check, the one case of `ops_wire_prune`, the linter and one run of the target (93 passed) on the files before they were committed; then, on the committed files, which are the same bytes, the format check and the linter again, the three runs and the run on one thread that the table counts, and the three faults. The stand-in was not edited for the three runs: it reads the name of the fault from the environment, so there was nothing to put back. The other 143 faults were not run a third time: the ruling says that an added assertion cannot let a fault through that was caught.

Linux, one container `pero-linux-acc-153` (`docker run --rm --init` under an outer time limit, `ubuntu:26.04`, kernel `7.0.12-linuxkit`, 12 processors, `rustc 1.101.0`), the worktree read-only at `/src`, the temporary folders on the tmpfs `/t`, the build and the tests as the user `tester` (1001), every `cargo` command under `timeout`. The root of the container installed a C linker with `apt-get` and made the user. **It ran in the first series only, before the change of `errors.rs`:**

| Command | Result |
| --- | --- |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67`, first and alone | 1 passed |
| `cargo test -p pero-acceptance --test mcp`, three times | 92 passed, three times |
| the same with `-- --test-threads=1` | 92 passed |
| the test program with the fault of F1 (a line before the first answer) | 3 passed, 89 failed; the cases 5 and 14 among them |
| with the fault of F2 (a notification is answered) | 5 failed: 14, 18 (both forms), 30, 41 |
| with the fault of F3 (the text is written from the value) | 10 failed: 41, 42, 44, 48, 49, 52, 55, 63, 64, 65 |
| with the fault of F4 (an error of the API becomes a JSON-RPC error) | 14 failed: 53 (both forms), 54, 55, 56, 57 (a to c), 58, 66 (a to e) |
| with the fault of F5 (no `resultType`) | 7 failed: 23 (b), 24, 31, 40, 42, 53 (2), 60 |
| with the fault of F6 (the era of the first request is kept) | 6 failed: 14, 30, 34, 40, 42, 60 |
| `pgrep -l pero` at the end | nothing |
| `ls -d ~/.pero` of the user of the tests, at the start and at the end | no such folder |
| the temporary folder of the tests at the end | empty |
| `cargo clean` | 4035 files, 1.6 GiB removed; `/tgt/u153a` is empty |

### What I did not run

- **Linux on the committed files.** When the step was taken up again the Docker daemon did not answer (`docker version`, once, under a time limit of 20 seconds), and I did not start it. So the state after the change of `errors.rs` has run on the Mac only. The change is one assertion in a helper of case 53 that compares two lengths of the contracts. The integration step runs Linux.
- **Linux after the ruling.** Docker was asked once more (`docker version`, under a time limit of 20 seconds) and again did not answer, so nothing was started. The three additions of the ruling have run on the Mac only, as the change of `errors.rs` has: the frozen state of the target `mcp` has not run on Linux. The run of the integration step is its first there.
- `scripts/check.sh`, the whole workspace, and any acceptance target but `mcp` and the one case of `ops_wire_prune`: the tests do not compile on the branch before development.
- The formatter and the linter on Linux.
- No `pero` process was started, on either system.

### The faults

The stand-in reads the name of one fault from an environment variable, so one build serves every fault run: the test program is started once for each fault. The run without a fault passed, and a known fault (a line of text before the first answer) was shown to fail first: 89 of 92. The sweep ran twice on the Mac, before and after the change of `errors.rs`, with the same result: **146 seeded, 143 caught, 3 survivors.** That is the state of `e33d73e`, and the tables below show it. **After the ruling each of the three survivors fails one test** (the three rows in bold and the list behind the tables), so of the 146 faults none passes every test of `e8592ac`; the 143 others were not run again. A case is named by its number and its form; “53 (2)” is the second form of case 53. The faults of F1 to F6 of `test-cases.md` are marked; each fails the cases that its row there names, and more.

What reaches the writer (B4, B5):

| Fault seeded in the stand-in | Tests that fail |
| --- | --- |
| F1: a line of text before the first answer | 89 tests: all but 1, 2 and 13 (a) |
| a message is written on several lines | 84 tests: every test in which something is written |
| a carriage return before the line feed | the same 84 |
| the line feed is a second write | the same 84 |
| no `flush` | the same 84 |
| two calls of `flush` behind every write | 83 tests: those without 13 (b) |
| one more `flush` at the end of the input | 82 tests: those without 12 and 13 (b), in which the bridge does not come to its end (entry 1 of the list above) |
| all answers are written when the input has ended | 11, 12, 13 (a), 13 (b) |
| an error of `write_all` is ignored | 13 (a) |
| an error of `flush` is ignored | 13 (b) |

Lines (FR1 to FR7):

| Fault | Tests that fail |
| --- | --- |
| the bytes behind the last line feed are dropped | 6 (a), 9 (c), 14 |
| the bound is one byte less | 9 (a) |
| no bound | 9 (b), 9 (c), 9 (d) |
| the bridge ends after a line that is too long | 9 (b), 9 (d) |
| the message behind a long line is swallowed | 9 (b), 9 (d) |
| a carriage return is no white space of an empty message | 4 |
| an empty line is answered with `E_PARSE` | 4, 14 |
| an error of the input ends with `Ok(())` | 12 |
| an error of the input is `McpError::Output` | 12 |

The shape of a message (MS1 to MS10):

| Fault | Tests that fail |
| --- | --- |
| an error without an id has `"id":null` | 7, 8, 9 (b), 9 (c), 9 (d), 14, 15, 17, 21 |
| a batch is served | 14, 15 |
| the id `null` is usable | 17 |
| an id that is a number is answered as a string | 75 tests |
| an answer of the client is answered | 14, 19 |
| F2: a notification is answered with `E_METHOD` | 14, 18 (1), 18 (2), 30, 41 |
| a notification is handled and its answer dropped | 18 (2) |
| `jsonrpc` is not checked | 20 |
| every other object is refused without its id | 21 |
| the method is looked at before `params` | 22 (a), 25, 27, 28 (a), 28 (b) |
| `params` that is `null` is refused | 22 (b) |
| `params` is not checked | 22 (a) |
| a member of `params` that the bridge does not know is refused | 23 (a), 23 (b), 35, 41 |
| `_meta` that is `null` is refused | 22 (d) |
| `_meta` is not checked | 22 (c) |

The two eras (ER1 to ER5, 5.2, 5.3):

| Fault | Tests that fail |
| --- | --- |
| a version that is `null` makes a request legacy | 27 |
| F6: the era of the first request is kept | 14, 30, 34, 40, 42, 60 |
| the method is looked at before the version | 25, 27, 28 (a), 28 (b) |
| the capabilities are not checked | 28 (a), 28 (b) |
| the capabilities are checked before the version | 28 (c) |
| a legacy version in `_meta` is served | 25 |
| the version is not compared | 25, 26, 28 (c) |
| `E_UNSUPPORTED` without `data` | 25, 26, 28 (c) |
| `supported` names the modern version only | 25, 26, 28 (c) |
| a text is shown by its first 128 bytes | 26, 47 (c) |
| a text is shown whole | 26, 47 (c) |
| a legacy request before an `initialize` is refused | 41 tests |
| a legacy `server/discover` is served | 39 |
| a legacy `server/discover` is `E_METHOD` | 39 |
| a modern `initialize` is served | 29 |
| a modern `ping` is served | 29 |
| F5: no `resultType` in a modern result | 23 (b), 24, 31, 40, 42, 53 (2), 60 |
| no `_meta` in a modern result | the same 7 |
| the result of a modern call has the legacy form | 42, 53 (2), 60 |
| the version of the server is not `VERSION` | 23 (b), 23 (c), 24, 31, 35, 40, 41, 42, 53 (2), 60 |

Discovery, the handshake and the rest (DI1 to DI4, B6):

| Fault | Tests that fail |
| --- | --- |
| `server/discover` asks the daemon | 42, 43 |
| `initialize` asks the daemon | 41, 43 |
| `tools/list` asks the daemon | 41, 42, 43 |
| the bridge asks the daemon before the first message | 26 tests (every test that asserts the requests of a `Canned`, and 62) |
| `supportedVersions` names the modern version only | 23 (b), 24, 42 |
| `cacheScope` is `private` | 23 (b), 24, 42 |
| no `ttlMs` in the answer of `server/discover` | 23 (b), 24, 42 |
| `capabilities.tools` has a member | 23 (b), 24, 42 |
| one sentence of `INSTRUCTIONS` is changed | 23 (b), 23 (c), 24, 35, 40, 41, 42 |
| `initialize` answers every version with itself | 35 |
| `initialize` answers `2026-07-28` with itself | 35 |
| `initialize` answers an unknown version with `2025-06-18` | 35 |
| `initialize` without a version is served | 36 |
| `initialize` with a version that is a number is served | 36 |
| `initialize` without `instructions` | 23 (c), 35, 40, 41 |
| `subscriptions/listen` is `E_METHOD` | 14, 30 |
| `subscriptions/listen` is answered with a result | 14, 30 |
| the acknowledgement and a result | 14, 30, 43 |
| the acknowledgement has an `id` | 14, 30 |
| the acknowledgement repeats the filter | 30 |

The list of tools (TL1 to TL6):

| Fault | Tests that fail |
| --- | --- |
| a cursor that is `null` is refused | 34 |
| a cursor is ignored | 34 |
| only a cursor that is a string is refused | 34 |
| the legacy list has `ttlMs` and `cacheScope` | 22 (d), 34, 38, 40, 41, 42, 66 (b) |
| the modern list has neither | 31, 40 |
| `nextCursor` that is `null` | 22 (d), 31, 34, 38, 40, 41, 42, 66 (b) |
| a second hint in `annotations` | the same 8 |
| `$schema` is taken out of `inputSchema` | the same 8 |
| the description is the first line of the one of the schema | those 8 and 32 |
| `description` is taken out of `inputSchema` | those 8 and 32 |
| every tool has an `outputSchema` | those 8 and 32 |
| `readOnlyHint` is false for every tool | those 8 and 32 |
| `readOnlyHint` follows the level of the command | those 8 and 32 |
| no `annotations` | those 8 and 32 |
| the tools are in the order of the alphabet | those 8 and 32 |
| only the tools that read are listed | those 8, 32 and 33 |

The call of a tool (TC1 to TC6, ID1, B6):

| Fault | Tests that fail |
| --- | --- |
| the arguments are checked before the name | 47 (d) |
| the name is trimmed | 47 (b) |
| the name is compared without regard to case | 47 (b) |
| the last segment of the name is looked up | 47 (b) |
| an unknown tool is a tool result | 47 (b), 47 (c), 47 (d), 47 (e) |
| an unknown tool is `-32601` | 47 (b), 47 (c), 47 (d), 47 (e) |
| arguments that are `null` are refused | 45 |
| arguments that are no object are sent as `{}` | 46, 47 (e) |
| the body has a member that names the agent | 22 tests (every test that asserts the requests of a call or reads an answer of the stub) |
| `_meta` of the request is sent to the daemon | 42, 53 (2) |
| the body is written with spaces | 51 |
| the largest request is one byte less | 51 |
| a request that is too large is sent | 51 |
| a request that is too large is a JSON-RPC error | 51 |
| the version is asked for a request that is too large | 51 |
| a daemon that was not there is not asked again | 60, 63 |
| every call is sent twice | 17 tests |
| the path has no `/v1` | 31 tests |
| the bridge follows a log that has not ended | 52 |
| **a call without arguments sends a body of zero bytes** | **none at `e33d73e`; after the ruling: 45** |

The result of a call (TR1 to TR5):

| Fault | Tests that fail |
| --- | --- |
| F3: the text is written from the value that was read | 41, 42, 44, 48, 49, 52, 55, 63, 64, 65 |
| the text goes through `safe_text` | 48 |
| the text of `BAD` is the message of the error | 53 (1), 53 (2), 54, 55, 56, 57 (a to c), 58, 66 (a to e) |
| a `null` where the daemon wrote no member | 49 |
| the message in `structuredContent` goes through `safe_text` | 55 |
| `structuredContent` is the text | 27 tests |
| no `structuredContent` | the same 27 |
| `isError` is left out when it is false | 11, 41, 42, 44, 45, 48, 49, 50, 51, 52, 54, 63, 64, 65, 67 |
| F4: an error of the API becomes a JSON-RPC error | 53 (1), 53 (2), 54, 55, 56, 57 (a to c), 58, 66 (a to e) |
| a 200 whose body reads as an error is `BAD` | 54 |
| a status that is not the one of the code is `UNREAD` | 54 |
| a 200 with any JSON value is `GOOD` | 59 (1), 59 (2) |
| an error body is read as any JSON value | 56, 57 (a to c), 58, 59 (1), 59 (2), 66 (e) |
| `UNREAD` without the status | 59 (1), 59 (2) |
| a sentence is not passed through `safe_text` | 59 (1), 59 (2) |
| `FAIL` has `structuredContent` that is `null` | 51, 59 (1), 59 (2), 60, 61, 62, 63 |
| `FAIL` has `isError` false | the same 7 |
| no answer is a JSON-RPC error | 60, 61, 62, 63 |
| the sentence of no answer is without its causes | 60, 61, 62, 63 |
| a call without an answer is sent again | 62 |
| the version is asked after no answer | 62 |
| **the text is the body without the white space at its ends** | **none at `e33d73e`; after the ruling: 48 (b)** |
| **a status that is not 200 with a body that is no error is read as a success** | **none at `e33d73e`; after the ruling: 59 (1)** |

The version of the daemon (DV1 to DV3):

| Fault | Tests that fail |
| --- | --- |
| the version is asked after `not_found` | 53 (1), 53 (2) |
| the version is asked after every error | 53 (1), 53 (2) |
| the version is not asked after `unknown_command` | 56 |
| the version is not asked after an answer that does not read | 59 (1), 59 (2) |
| the version is never asked | 56, 57 (a to c), 58, 59 (1), 59 (2), 66 (e) |
| the version is asked after every call | 11, 41, 42, 44, 45, 51, 52, 53 (1), 53 (2), 63 |
| the version is asked twice | 56, 57 (a to c), 59 (1), 59 (2) |
| a note when the daemon names no version | 57 (b), 57 (c) |
| a note for a daemon of the same version | 57 (a), 59 (1), 66 (d) |
| the note is not passed through `safe_text` | 58 |
| the note is the first entry | 56, 58, 59 (2), 66 (e) |
| the note replaces the first entry | 56, 58, 59 (2), 66 (e) |
| the note is added to the text of the first entry | 56, 58, 59 (2), 66 (e) |

The three survivors of `e33d73e`, with what I proposed for each. I added no test for them then: a further form is the designer's and the reviewer's to give. The ruling (section D) puts all three into the frozen tests, and each item ends with the test that now fails the fault, as the third series of the runs showed.

1. **A call without arguments sends a body of zero bytes and not `{}`.** TC5 says that the body is the arguments as `serde_json` writes the object, which is the two bytes `{}` for no arguments. Case 45 expects “three times `("daemon_status", {})`”, and “Requests” of 152 counts a body of zero bytes as `{}` (entry 3 of the list above). Proposal: one more assertion in case 45, that each of the three bodies in `calls()` is the two bytes `{}`; it needs no new input. Otherwise a unit test of the developer. **Now caught** by `call::case_45_arguments_that_are_not_there_are_the_empty_object`, at the assertion of entry 30: 92 passed, 1 failed.
2. **The text of a result is the body without the white space at its ends.** TR5 says byte for byte. No body of a case begins or ends with white space: `RAW` of case 48 has its line feed inside. Proposal: a further form of case 48 whose body is an object with a line feed behind it, such as the body `{"ok":1}` and one line feed; the text of the result is then eight characters and a line feed, and B4 still holds, because the line feed is written as an escape inside the message. **Now caught** by `call::case_48_form_b_the_white_space_at_the_ends_of_a_body_stays_in_the_text`, the test of entry 31, whose body has white space at both ends as the ruling gives it: 92 passed, 1 failed.
3. **A status that is not 200 with a body that is an object and no error is read as a success.** TR3 with the sentence above TR1 says that every status but 200 is read as an `ErrorBody`, so such an answer is `UNREAD`. Case 54 holds the other direction (a 200 whose body has the form of an error is `GOOD`), and every pair of case 59 with another status has a body that reads as no object or begins as an error. Proposal: one more pair in case 59, the status 500 and the body `{"ok":true}`, expected as the other pairs are. **Now caught** by `version::case_59_form_1_an_answer_that_does_not_read_is_one_sentence_that_says_why`, at the pair of entry 32: 92 passed, 1 failed.

### Questions for the specification review

No case and no statement of the specification disagree, as far as I found. What I met and did not decide, each with the answer of the ruling; none is open now:

- **Case 55 counted four.** It said “all four as escapes” and “the text with the four real characters”; its body has three escapes, `\u001b`, `\n` and `\u202e`. The test uses the body as the case gives it and compares the message with the three real characters. A word of the case, not a difference in what is expected. **Answered (section B of the ruling): three.** The test stands as it is, and the row of case 55 in `test-cases.md` now says “all three as escapes” and “the three real characters”; no other line of that file changed.
- **F9 of design review 1, first item** (a line of more than the bound that holds nothing but spaces: FR2 or FR3): no test holds either answer, as the review says. Case 9 (b) is a request followed by spaces, which is not that line. **Answered (section C): nothing in the frozen tests.** It is the unit case U10 of the developer, with FR3 in front of FR2.
- **F9, last item** (no modern `tools/call` ends in `E_NAME`, `E_TOOL` or `E_ARGUMENTS`): answered with the test of entry 12. **Answered (section A, entry 12): it stands as a frozen test.**
- **The three survivors** above each asked for one assertion or one form more. **Answered (section D): all three go into the frozen tests**, as the entries 30 to 32.
- **Entry 1 of the list** is the one reading that a developer can meet without a fault of the bridge: whether B4 allows a call of `flush` that follows no write of its own. **Answered (section A, entry 1): exactly one `flush` behind every write, and the tests must not allow more.** The helper is unchanged; it still lets a `flush` pass that stands in front of the first write, which the ruling leaves to the code reviewer.

### Left on disk

- `target/acc-153/` in the worktree, ignored by git; it goes with the worktree, or by hand: `tree/` (the scratch copy of the tracked tree with the stand-in and its two other changes), `run/` (the fault script, the list of the faults, the script that folds the failed tests, the two container scripts), `logs/`, `faults-1/` and `faults-2/` (one log for each fault of each sweep, with `summary.tsv` and `failed.tsv`). After the ruling: `run/faults-3.txt` (the three names), `faults-3/` (the three logs with `summary.tsv` and `failed.tsv`) and ten more logs in `logs/`. The build folder `target/acc-153/build/` was cleared with `cargo clean` at the end of each sitting (9930 files, 1.8 GiB; after the ruling 8682 files, 1.8 GiB) and is gone.
- Docker: the empty folder `/tgt/u153a` in the volume `pero-linux-target-137`; its build folder `t` was removed with `cargo clean` inside the container. No container is left: the one run was `docker run --rm --init`. No new volume and no new image.
- No process is left, and the home folder has no `.pero`.

### Rules and slips

Commits stay local; nothing was pushed and no pull request was opened. No `rm`. Nothing under `crates/` and no file of an earlier task under `tests/acceptance/` is changed. Files were edited with the file tools only, the scratch copy too; the formatter was run as a check and its findings were corrected by hand. No `pero` process was started by hand, and no process was ended with a signal.

No command was refused. Slips, none with an effect on a file:

- One `grep` whose pattern held backticks inside double quotes, so the shell tried to run three words of it as commands and found none.
- One `pgrep` with an option it does not have, which failed as a wrong usage.
- One `sleep 100` while a background run was going, where the rule asks to wait for its notification.

Docker was asked four things and no other: the one `docker run`; `docker ps` once, at the pause, to see that no container of this step was left; `docker version` once, when the step was taken up again, which got no answer; and `docker version` once more after the ruling, which got no answer either.

After the ruling: no command was refused, and I know of no slip. The changes are the five of section E of the ruling and no other; between `82c11f3` and the head the four files `tests/acceptance/tests/mcp/call.rs`, `tests/acceptance/tests/mcp/version.rs`, `tasks/153-mcp/test-cases.md` and this file differ, the two test files without a removed line and `test-cases.md` with one line changed.

## Development 1

Step 3, iteration 1, on the frozen tests of `df10de0`. The code is the commit `306123d`. The designer's prototype (`target/design1-153/`), the reviewer's probes (`target/dr1-153/`) and the stand-in of the acceptance test author (`target/acc-153/`) were not listed and not read. Of the frozen target I read `support.rs` whole and the test of case 12 in `lines.rs`.

### What was built, file by file

- `crates/pero-api/src/mcp.rs` (new, 102 lines): the public items of section 5.1 of the specification and no other (`McpArgs`, the seven constants, `INSTRUCTIONS`, `McpError`, `mcp`), and the loop: take one message, answer it, write the answer with one `write_all` (the object and its line feed) and one `flush`, and go on. `out` gets no other call: nothing in front of the first message, nothing for a message that is skipped, nothing when the input has ended. A `flush` stands only behind a `write_all` that succeeded. When the input ended behind a message without a line feed, the input is not asked again.
- `crates/pero-api/src/mcp/lines.rs` (new, 104 lines): `next`, which takes the bytes up to the next line feed from the `BufRead` with `fill_buf` and `consume`, and `is_blank` (FR2). It returns as soon as it has consumed the line feed (B3). A read that was interrupted is made again (FR6). Of a message over the bound it keeps nothing: the flag is set, what was held is dropped, and the rest is consumed from the buffer of the input up to the line feed (FR3). The space that is reserved for a message grows by doubling and is capped at `MAX_MESSAGE_BYTES` (`keep`), so not only the bytes but also the reserved space stay within the bound (R3).
- `crates/pero-api/src/mcp/message.rs` (new, 392 lines): the fifteen rows of 5.2 (`Fault`), the three forms of a message (`Answer`), the sorting of MS1 to MS9, the era of ER1 and ER2, the methods of ER3 and ER4, and the answers of `server/discover`, `initialize`, `ping`, `tools/list` and `subscriptions/listen`. `encode` is the one place of B7. Every object is built with `serde_json::Map` by hand (`object`), not with the macro `json!`, whose expansion holds an `unwrap`.
- `crates/pero-api/src/mcp/tools.rs` (new, 171 lines): `list` (TL3 to TL5, from `COMMANDS` and `(info.request_schema)()` alone) and `call` (TC1 to TC6, TR1 to TR5, DV1 to DV3), with the three sentences of 5.4. It names no command: the one request for the version goes through `Client::daemon_version`.
- `crates/pero-api/src/lib.rs`: the line `pub mod mcp;` and the sentence of the module documentation.
- `crates/pero-api/src/tests.rs`: the line `mod mcp;` and one sentence of the documentation.
- `crates/pero-api/src/tests/mcp.rs` (new, 731 lines): the unit tests below.

The three private modules are `pub(crate)`, and so are the items that the unit tests call (`lines::next`, `Line`, `Read`, `message::{Answer, encode, shown, object, present, Fault}`, `tools::{list, call, note, large}`): the test module of the crate is no child of `crate::mcp`. Nothing of them is public outside the crate (R7).

No dependency was added, `crates/pero-api/Cargo.toml` and `Cargo.lock` are unchanged, and nothing of `cli/`, `client.rs`, `server/`, `stub/`, `crates/pero/`, the contracts or `tests/acceptance/` was touched. `docs/open-questions.md` is unchanged: nothing was met that the concept and the specification leave undefined beyond the points below.

### The unit tests, by case number

All in `crates/pero-api/src/tests/mcp.rs`, each named by its case:

| Case | Test |
| --- | --- |
| U1 | `u1_one_byte_for_each_read_gives_the_same_writes`: the conversation of case 14 against a served dispatch of the test, once from a `Cursor` and once one byte for each `fill_buf`; the two lists of calls of the writer are equal, and the 14 writes have the ids of case 14 |
| U2 | `u2_an_interrupted_read_is_made_again` |
| U3 | `u3_a_line_of_64_mib_is_refused_and_the_next_message_is_answered`, and `u3_the_reader_of_lines_keeps_nothing_of_a_message_over_the_bound`, which gives the reader of lines a message of the bound plus one and one of exactly the bound and asserts that the reserved space of the second is within the bound |
| U4 | `u4_a_writer_of_one_byte_and_a_writer_that_fails_inside_a_message`: the second writer fails five bytes into the second message; the first message is whole, it was flushed once, and the third line of the input was not read |
| U5 | `u5_the_table_of_commands_is_a_list_of_tools` |
| U6 | `u6_the_note_is_the_tail_of_the_sentence_of_the_cli` |
| U7 | `u7_the_sentence_of_a_large_request_is_the_one_of_decode_request` |
| U8 | `u8_a_text_is_shown_by_its_first_128_characters` |
| U9 | `u9_an_answer_that_cannot_be_written_is_the_internal_error`: `encode` is given a writer that fails once (the answer is `Internal error` with the id of the request) and one that always fails (the fixed line without an id) |
| U10 | `u10_a_line_of_spaces_over_the_bound_is_answered_and_not_skipped`: the case of the ruling, and beside it a line of exactly the bound that holds only spaces, which is skipped |

One test beside the list: `b4_the_writer_gets_one_write_and_one_flush_for_each_message_and_nothing_else`, which asserts that the writer gets no call at all for an input without a byte and for an input of blank messages, and exactly a write and a flush for each answer.

### Departures and questions

No departure from the specification, and no frozen test that I believe is wrong. What the specification leaves open and the code decides, for the code reviewer:

1. **FR2 against FR3** (F9 of design review 1): FR3 decides, as the ruling says. The size of a line is looked at before its content (U10).
2. **`E_TOOL` and `requested` of `E_UNSUPPORTED` do not go through `safe_text`.** 5.2 gives them as the first `SHOWN_CHARS` characters of what was asked for, and D9 speaks of the sentences of a tool result. `serde_json` escapes U+0000 to U+001F in the line; a character such as U+202E that the client sent in a name comes back in the error as it was sent.
3. **An error of the input in the middle of a line** ends the bridge, and the bytes of that line that were read are dropped, not answered (FR6). Only the end of the input makes a message of the bytes behind the last line feed (FR1).
4. **What `serde_json` does not read is `E_PARSE`** (FR4), and that includes a message nested deeper than its recursion limit of 128. So arguments nested that deep cannot be sent through the bridge. Of two members of the same name in one object the last counts, as `serde_json` reads it.
5. **The body of a call** is the arguments as `serde_json` writes its map, which in this build is ordered by member name and not in the order of the agent. It is the same JSON value (TC5).
6. **A body with a status that is not 200 is read twice**: as an `ErrorBody`, which decides between `BAD` and `UNREAD`, and as a value for `structuredContent`, so that the value is what stands in the body (TR5). When the second read fails, which nothing makes happen after the first passed, the result is `UNREAD` with the error of that read.
7. **The text of `GOOD` and `BAD`** is made with `String::from_utf8_lossy`: a body that `serde_json` has read is UTF-8, so nothing is replaced, and no `unwrap` is needed.
8. **B7.** `serde_json` can fail in three places: writing a request schema as a value (`tools/list`) and writing the arguments as a body (`tools/call`) answer the request with `E_INTERNAL`; writing the answer itself goes through `encode`, which answers `E_INTERNAL` with the id of the request and, when that cannot be written either, writes a fixed line without an id.
9. **F7 of design review 1** (an id beyond 64 bits comes back as another text): the code follows the specification, which is `serde_json` as it reads a number.
10. The other findings F1 to F10 name nothing that the code had to decide.

### The runs

On macOS on arm64, in the worktree's own `target`, one at a time, each under a time limit, the logs in `target/dev1-153/logs/`. The tests of points 3 and 4 ran on the tree before the two corrections of point 5, which change no behaviour (four places of formatting, and a closure replaced by the function it called); the whole check and everything behind it ran on the files of `306123d`.

1. `ls -d ~/.pero`: no such folder, at the start and at the end.
2. `df -h /System/Volumes/Data`: 148 GiB free at the start, 140 GiB before the container.
3. `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked`, alone and first: 1 passed.
4. `cargo test -p pero-api --locked`: 136 passed, the 13 new tests among them, green at the first build. `cargo test -p pero-acceptance --test mcp --locked`: 93 passed, at the first run. The same with `-- --test-threads=1`: 93 passed.
5. `cargo fmt --all -- --check`: first four places, three in the new test file and one in `tools.rs`, corrected by hand; then clean. `cargo clippy --workspace --all-targets --locked -- -D warnings`: first `redundant_closure` at two places; then clean.
6. `scripts/check.sh`, whole, in the background and waited for by its notification: exit code 0, “all checks passed”; 102 lines `test result: ok`, no line with `test result: FAILED`, `... FAILED` or `panicked at`.
7. `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: clean.

On Linux, apart from the above: one container `pero-linux-dev1-153` (`docker run --rm --init` under `timeout 3300`, `ubuntu:26.04`, kernel `7.0.12-linuxkit aarch64`, 12 processors, `rustc 1.101.0`, `--memory 12g`), on the code of `306123d`: the worktree read-only at `/src`, `pero-linux-cargo` at `/cargo`, `pero-linux-target-137` at `/tgt` with the build in `/tgt/u153d/t`, a tmpfs at `/t` for the temporary folders. `docker version` answered when it was asked, once. The root of the container installed a C linker and `procps` with `apt-get`, which uses the network, and made the user `tester` (1001); everything else ran as that user with `--locked --offline`, each command under `timeout 1500`:

- `ops_wire_prune case_67`, alone and first: 1 passed.
- `cargo test -p pero-api`: 136 passed.
- `cargo test -p pero-acceptance --test mcp`: 93 passed; with `-- --test-threads=1`: 93 passed.
- The home of the user has no `.pero` at the start and at the end; `/t` is empty at the end; no process named `pero` is left. The run ended with `failed 0` and `runner exit 0`. The log is `target/dev1-153/linux/run-1.log`, the scripts `outer.sh` and `inner.sh` beside it.

So the frozen target `mcp` has now run on Linux once, with this code.

### What has not run, and what nobody has verified

- On Linux: the whole workspace, the formatter and `scripts/check.sh`. There ran the one case of `ops_wire_prune`, the tests of `pero-api` and the target `mcp`; the linter ran for the Linux target on the Mac.
- No fault was seeded into the code, neither against the unit tests nor against the frozen target (F1 to F6 of `test-cases.md` are the code reviewer's).
- No agent host and no MCP Inspector has talked to the bridge, and the bridge has never read a real standard input or written a real standard output: the command is not wired into the binary (175-mcp-wire). What section 13 of the specification and the end of design review 1 list as unverified stays so.
- The size of the binary was not measured.
- The `pero` binary was never started by hand, and `pero prune` was not run.

### Left on disk

None of these can be removed without `rm`, so they stay:

- `target/dev1-153/` in the worktree, ignored by git: `logs/` with ten logs, and `linux/` with `outer.sh`, `inner.sh` and `run-1.log`.
- The build output of the worktree's own `target` (the `debug` folder and `x86_64-unknown-linux-gnu`), which was not cleaned.
- Docker: the empty folder `/tgt/u153d` in the volume `pero-linux-target-137`; its build folder `t` was removed with `cargo clean` inside the container (`Removed 5371 files, 2.2GiB total`). No container is left (`--rm`), and no new volume or image.

### Rules and slips

Nothing was pushed and no pull request was opened. No `rm`, no `kill`. No command was refused. Files were edited with the file tools only; the formatter ran as a check and its findings were corrected by hand. Docker was asked two things: `docker version` once and the one `docker run`. The container of the other session was left alone.

Slips, none with an effect on a file: the first format check and the first run of the linter each failed on the new code, as point 5 says; and the first unit tests and the first two runs of the frozen target ran before those corrections and before the commit, where the whole check and the container ran on the files of the commit.

## Publish

Attempt 1, after code review 1 (`72ea459`) and integration 1 (`c2894e6`) were approved.

- **The head that is pushed** is the commit that adds this section, which stands directly on `c2894e6` and changes this file only. No code and no test changed in this step.
- **main had not moved.** After `git fetch origin`, `origin/main` is `d379afc`, the commit that the branch already holds through the merge commit `7bbf8e6`. So nothing was merged, and `scripts/check.sh` was not run again: integration 1 ran it on the tree of `c2894e6`, on the Mac and on Linux.
- **What was checked before the push**, each with one command:
  - the tree is clean, and the branch is 12 commits ahead of `origin/main` and none behind;
  - `git diff --exit-code df10de0 HEAD -- tests/acceptance/tests/mcp` is silent, so the frozen tests are as they were frozen;
  - `git diff --name-only origin/main HEAD -- tests/acceptance` names the twelve files of `tests/acceptance/tests/mcp/` and no other;
  - no change of `git diff origin/main HEAD` holds a path of a home folder, the user name of this machine or an email address;
  - the home folder has no `.pero`;
  - the repository has no open pull request.
- **What was not run in this step:** no `cargo` command, no container, no `pero` process.
- The branch is pushed once, without force, and the pull request is opened against main. The result of the check `check (ubuntu-latest)` is in the report of this step to the main session, not in this file, because it is known only after the push.

Left on disk: `target/publish-153/pr-body.txt` in the worktree, ignored by git.
