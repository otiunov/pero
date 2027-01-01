# 153-mcp: test cases

Design iteration 1. The statement names refer to section 6 of `spec.md` (AR1, B1 to B7, FR1 to FR7, MS1 to MS10, ER1 to ER5, DI1 to DI4, TL1 to TL6, TC1 to TC6, TR1 to TR5, DV1 to DV3, ID1 and ID2), “D” and a number to its section 3, and “5.2” to “5.4” to its sections.

Kinds, and who runs a case:

- **A**: acceptance test, written by the acceptance test author from the specification, before development, in the new target `tests/acceptance/tests/mcp/`. It runs in `scripts/check.sh`.
- **U**: unit test next to the code, written by the developer, in `crates/pero-api/src/tests/mcp.rs`.
- **R**: read by the code reviewer in the local diff between main and the task branch.
- **C**: a command that the integration tester runs in the task worktree; it changes no tracked file.
- **F**: a seeded fault. The code reviewer changes the product code in a scratch copy under `target/`, runs the named cases there, sees them fail, and commits nothing.

Counts: 67 A (the cases 1 to 67), 9 U, 7 R, 4 C, 6 F.

## What an acceptance case may check

- Every text of section 5 of the specification is the interface of this task and is compared whole: the errors of 5.2, the results of 5.3, `INSTRUCTIONS`, `NOTE` and `LARGE`.
- A text that `serde_json` or the operating system words is never a literal of this document. The sentence of an answer that does not read is computed by the case as the specification builds it (`unread`, below); the sentence of a request without an answer is compared by how it starts.
- A case that runs against the stub compares no text that only the model of the stub gives. What the bridge passes on is compared with what the same server answers to the same request of the case itself (`direct`, below); that comparison is the statement TR5 and rests on nothing of the model. No case rests on what 159 (design review 1, F2), 151 (FS2), 155 (F2), 156 (F2) or 158 (FS2) name as the stub’s own. Two cases read a member of an answer of the stub: case 66 reads the code of an error where the contracts fix it (`forbidden` for a level that is too low, `bad_request` for a request that does not read), and case 67 reads who accepted a version and through what, which 016 defines. The design reviewer checks both against F2 of 156 and of 159.
- A seed of this document is written as the specifications 154 to 159 describe a seed. When the stub refuses one as it is written here, the acceptance test author changes the seed, never the expectation, and says so in `notes.md`.
- No case compares two messages as bytes. A message is read with `serde_json` and compared as a value, so the order of the members of an object is free (5.2).

## Safety and waiting

- No case starts a process and none starts a daemon. No case names the executable or builds a `Command`. No case sends a signal.
- No case uses the network. The only sockets are Unix sockets of a `Sandbox`, in its temporary folder.
- No case sleeps and none measures time: the bridge waits for nothing. The waits are those of `Served::start`, of `wait_for` in case 62 and of `within`, which have the watchdog of the harness.
- The bridge reads its input on the thread of the test, and the watchdog of `within` cannot end a read that blocks. So no reader of a case blocks: every reader answers at once, from memory.
- No case depends on the user that runs it: a seed names the user id of the test itself, whatever it is. Every case runs on Linux and on macOS, as any user. None is skipped.
- Every name of a secret is made up, and no case has a value of a secret.

## Conventions

The helpers are in `tests/acceptance/tests/mcp/support.rs`. The support file of the target `cli` is frozen and is not taken in; the helpers `Canned`, `canned`, `stub`, “Requests”, `ME`, `S`, `HELLO`, `rec`, `parse` and “refused” have the meaning that `tasks/152-cli/test-cases.md` gives them, written anew for this target.

- `sb` is a `Sandbox::new()`; `client` is `Client::new(sb.socket())`. `nobody()` is such a pair with nothing on the socket. `canned(c)` and `stub(seed)` serve on the socket of a new sandbox, as in 152.
- `bridge(input)` runs `pero_api::mcp::mcp(McpArgs {}, &client, &mut input, &mut out)` inside `within("the bridge", …)` in a test of the flavor `local`. `out` is a writer of the target that keeps the bytes of every call of `write` as an entry of its own and records every call of `flush` in the same list. It gives the result of the function and that list.
- `talk(lines)` is `bridge` with a `std::io::Cursor` over the lines, each followed by one line feed. A case that needs other bytes says so and builds the input itself.
- A write is *clean* when its bytes are UTF-8, end with a line feed, hold no other line feed and no carriage return, read without the line feed as one JSON object whose member `jsonrpc` is the string `2.0`, and are followed in the list by one `flush` before the next write. **Every case checks that every write is clean.**
- “Answers: `[a, b, …]`” means: the result is `Ok(())`, there are exactly as many writes as values, and the k-th write, read as JSON, equals the k-th value. “Nothing is written” means `Ok(())` and no call of `write`.
- `META` is `{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":{}}`.
- `req(id, method)` is `{"jsonrpc":"2.0","id":id,"method":method}`, and `req(id, method, params)` has the member `params` too. `mreq(id, method, params)` is `req` with one more member in `params`, `"_meta":META`; `mreq(id, method)` has the params `{"_meta":META}`. `note(method)` and `note(method, params)` are the same without `id`.
- `call(id, name)` is `req(id, "tools/call", {"name":name})`, and `call(id, name, args)` has the member `"arguments":args` too. `mcall` is the same with `mreq`.
- `res(id, x)` is `{"jsonrpc":"2.0","id":id,"result":x}`. `err(id, E)` is `{"jsonrpc":"2.0","id":id,"error":{"code":c,"message":m}}` with the code and the message of the row `E` of 5.2, and `err0(E)` is the same without the member `id`.
- `INFO`, `CAPABILITIES`, `M(x)`, `GOOD(body)`, `BAD(body)` and `NOTE` are those of 5.3 and 5.4. `FAIL(text)` is `{"content":[{"type":"text","text":text}],"isError":true}` with the text as the case gives it. `ACK(id)` is the message of DI4.
- `TOOLS` is computed by the case from `pero_contracts::api::COMMANDS` as 5.4 says: for every entry, `serde_json::to_value((info.request_schema)())` as `inputSchema`, its member `description` as `description`, and `{"readOnlyHint":info.read_only}` as `annotations`.
- `direct(name, J)` is the answer that `http_request(sb.socket(), "POST", &command_path(name), &[], J)` gets from the server of the case: a status and a body.
- `unread(name, status, body)` is `safe_text` of the text of `ResponseError::Malformed { command: name, status, source }`, where `source` is the error of `serde_json::from_slice::<serde_json::Map<String, serde_json::Value>>(body)` when the status is 200 and of `serde_json::from_slice::<ErrorBody>(body)` otherwise. The case asserts that the read fails.
- `VERSION` is `pero_api::cli::VERSION`. `OTHER` is the body `{"version":"9.9.9-other","steps":{"limit":8,"running":0,"waiting":0},"spaces":[],"added_later":true}` and `SAME` is `{"version":"<VERSION>","steps":{"limit":8,"running":0,"waiting":0},"spaces":[]}`. `ONE` is the body `{"version":"0.9.0-test","steps":{"limit":8,"running":0,"waiting":0},"spaces":[{"space":"team","level":"member","managed_by":"folder","timezone":"UTC","schedules_on":true,"pools":{}}]}`.
- A name such as `team`, `sandbox`, `hello`, `ghost`, `REPORT_KEY` or `REGION` stands for the value of its base type.
- `Steps` is a reader of the target for a case that acts between two messages: a list of lines and of actions. Its `fill_buf` gives the unread rest of the current line, with its line feed. When nothing is left of that line, it first runs the actions that stand before the next line, in their order, and then takes that line; behind the last entry it gives an empty buffer. An action is a closure of the case. It can look at the writes so far, because the `out` of such a case shares its list with the case. B3 is what makes the moment of an action exact.
- A *body* of this document is a JSON text; inside a body, `\n` and `\u001b` are escapes of JSON unless a case says that a character is raw.

## Arguments (A)

| # | Action | Expected | Statement |
| --- | --- | --- | --- |
| 1 | `parse::<McpArgs>` of `[]` | `Ok` | AR1 |
| 2 | `parse::<McpArgs>` of `["extra"]`, `["--json"]`, `["--socket", "x"]`, `["--read-only"]`; and of `["--help"]` | The first four refused; the last an `Err` whose `exit_code()` is 0 | AR1 |

## Lines (A)

All on `nobody()`.

| # | Input | Expected | Statement |
| --- | --- | --- | --- |
| 3 | No byte | Nothing is written | FR5 |
| 4 | The bytes of four messages in one input: an empty line; a line of one space; a line of a tab and a carriage return; and two spaces without a line feed at the end | Nothing is written | FR2, FR5 |
| 5 | `talk([req(1, "ping")])` | Answers: `[res(1, {})]` | B4, FR1, DI3 |
| 6 | (a) `req(1, "ping")` without a line feed behind it. (b) `req(1, "ping")`, a carriage return and a line feed, `req(2, "ping")`, a carriage return and a line feed | (a) `[res(1, {})]`. (b) `[res(1, {}), res(2, {})]` | FR1, FR2 |
| 7 | The lines `hello`; `{"jsonrpc":"2.0","id":1,"method":"ping"` (cut before its end); `{"a":1}{"b":2}`; `req(2, "ping")` | `[err0(E_PARSE), err0(E_PARSE), err0(E_PARSE), res(2, {})]` | FR4 |
| 8 | A line of the two bytes `0xFF 0xFE`; and a line that is `req(1, "ping")` with the byte `0xC3` put inside the text of its method | `[err0(E_PARSE), err0(E_PARSE)]` | FR4 |
| 9 | With `N` for `MAX_MESSAGE_BYTES`, which the case asserts to be 4 194 304: (a) `req(1, "ping")` followed by spaces up to `N` bytes, then a line feed. (b) the same with one more space, then `req(2, "ping")`. (c) `N + 1` bytes `a` and the end of the input, without a line feed. (d) a line of `3 * N + 7` bytes `a`, then `req(3, "ping")` | (a) `[res(1, {})]`. (b) `[err0(E_LONG), res(2, {})]`. (c) `[err0(E_LONG)]`. (d) `[err0(E_LONG), res(3, {})]` | FR3 |
| 10 | `talk([req(1, "ping"), req("b", "ping"), req(3, "ping")])` | `[res(1, {}), res("b", {}), res(3, {})]`: three writes, in this order | B3, B4 |
| 11 | `canned` with `daemon_status` → 200 `{"ok":1}`. `Steps`: the line `call(1, "daemon_status")`; an action; the line `req(2, "ping")`; a second action | The first action finds exactly one write, which is clean and is `res(1, GOOD({"ok":1}))`, and one call in `calls()`. The second finds two writes. Answers: `[res(1, GOOD(…)), res(2, {})]` | B3 |
| 12 | A reader that gives the line `req(1, "ping")` and then fails with `std::io::Error::other("the pipe broke")` | `Err(McpError::Input(_))`; `L` of it is `cannot read the input: the pipe broke`; one write, `res(1, {})` | FR6 |
| 13 | `canned` with `daemon_status` → 200 `{}`. The lines `req(1, "ping")` and `call(2, "daemon_status")`, with (a) a writer whose `write` fails with `std::io::Error::other("the host is gone")`; (b) a writer whose `write` takes everything and whose `flush` fails with that error | Both: `Err(McpError::Output(_))`; `L` of it is `cannot write the output: the host is gone`; requests `[]` | FR7 |
| 14 | The conversation below | As below | B4, B5 |

**14.** No byte outside a message. `canned` with `daemon_status` → 200 and the body `{"version":"9.9.9-other","note":"a\nb\r\u001b[31m é \u2028"}`, in which `é` and U+2028 are raw characters and the other three are escapes; `run_start` → the error `bad_request` with the message `the request was refused`; `run_show` → 200 and the body of the two lines `not json` and `at all`, with a real line feed between them. The input is these lines in this order, the last without a line feed:

1. an empty line
2. `hello`
3. `[]`
4. `req(1, "ping")`
5. `note("notifications/initialized")`
6. `mreq(2, "server/discover")`
7. `req(3, "initialize", {"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"host","version":"1"}})`
8. `req(4, "tools/list")`
9. `mreq(5, "tools/list")`
10. `call(6, "daemon_status")`
11. `call(7, "run_start", {})`
12. `call(8, "nope")`
13. `mreq(9, "subscriptions/listen", {"notifications":{"toolsListChanged":true}})`
14. `call(10, "run_show", {})`
15. `mreq(11, "resources/list")`
16. `res(99, {})`
17. `req(12, "ping")`

Expected: `Ok(())`; exactly 14 writes, each clean. The first two have no member `id`. The others, in their order: the ids 1, 2, 3, 4, 5, 6, 7 and 8; a message without `id` whose `method` is `notifications/subscriptions/acknowledged`; the ids 10, 11 and 12. The lines 1, 5 and 16 have no write. The case compares no more than this: every message of it is compared whole by another case.

## The shape of a message (A)

On `nobody()` unless a case names a server.

| # | Input | Expected | Statement |
| --- | --- | --- | --- |
| 15 | The lines `[]`; a list that holds `req(1, "ping")`; `"ping"`; `7`; `null`; `true` | Six times `err0(E_REQUEST)` | MS1 |
| 16 | `req(id, "ping")` for the ids `0`, `-7`, `18446744073709551615`, `1.5`, `"abc"`, `""` and `"7"` | `res(id, {})` for each, with the `id` as the same JSON value: the answer to `"7"` has a string and the answer to `0` a number | MS2, MS7 |
| 17 | `{"jsonrpc":"2.0","id":X,"method":"ping"}` for `X` in `null`, `true`, `[1]`, `{}` | Four times `err0(E_REQUEST)` | MS2, MS6 |
| 18 | `note("notifications/initialized")`; `note("notifications/cancelled", {"requestId":1,"reason":"x"})`; `note("notifications/never/heard/of")`; `note("ping")`; `note("initialize", {"protocolVersion":"2025-11-25"})`; `{"method":"ping"}`; `{"jsonrpc":"1.0","method":"tools/list"}`; and, on `canned` with `daemon_status` → 200 `{}`: `note("tools/call", {"name":"daemon_status"})` and `note("tools/call", {"name":"daemon_status","_meta":META})` | Nothing is written; requests `[]` | MS4 |
| 19 | `res(1, {})`; `{"jsonrpc":"2.0","id":1,"error":{"code":-1,"message":"x"}}`; `{"jsonrpc":"2.0","id":null,"result":{}}`; `{"result":{}}` | Nothing is written | MS3 |
| 20 | `{"id":1,"method":"ping"}`; `{"jsonrpc":"1.0","id":2,"method":"ping"}`; `{"jsonrpc":2.0,"id":"c","method":"ping"}`; `{"jsonrpc":null,"id":4,"method":"ping"}` | `[err(1, E_REQUEST), err(2, E_REQUEST), err("c", E_REQUEST), err(4, E_REQUEST)]` | MS5 |
| 21 | `{}`; `{"jsonrpc":"2.0","id":5}`; `{"jsonrpc":"2.0","id":6,"method":7}`; `{"jsonrpc":"2.0","method":null}`; `{"jsonrpc":"2.0","id":[1],"method":7}` | `[err0(E_REQUEST), err(5, E_REQUEST), err(6, E_REQUEST), err0(E_REQUEST), err0(E_REQUEST)]` | MS6 |
| 22 | (a) `req(1, "ping", X)` for `X` in `[]`, `"x"`, `7`, `true`, and `req(2, "nope", [])`. (b) `{"jsonrpc":"2.0","id":3,"method":"ping","params":null}`. (c) `req(4, "tools/list", {"_meta":X})` for `X` in `[]`, `"x"`, `7`. (d) `req(5, "tools/list", {"_meta":null})` | (a) `err(1, E_PARAMS)` four times and `err(2, E_PARAMS)`. (b) `res(3, {})`. (c) `err(4, E_META)` three times. (d) `res(5, {"tools":TOOLS})` | MS8, MS9 |
| 23 | (a) `req(1, "ping", {"extra":true,"_meta":{"progressToken":"t","com.example/x":1}})`. (b) `req(2, "server/discover", {"more":[1],"_meta":m})` with `m` being `META` and four more members: `"io.modelcontextprotocol/clientInfo":{"name":"host","version":"1"}`, `"io.modelcontextprotocol/logLevel":"debug"`, `"progressToken":7`, `"traceparent":"00-0af7651916cd43dd8448eb211c80319c-00f067aa0ba902b7-01"`. (c) `req(3, "initialize", {"protocolVersion":"2025-11-25"})`, without capabilities and without the information about the client | (a) `res(1, {})`. (b) the answer of case 24 with the id 2. (c) the answer of case 35 for `2025-11-25` with the id 3 | MS10 |

## The modern era (A)

All on `nobody()`. `VERS` is `["2026-07-28","2025-11-25","2025-06-18"]`.

| # | Input | Expected | Statement |
| --- | --- | --- | --- |
| 24 | `mreq(1, "server/discover")` | `[res(1, M({"supportedVersions":VERS,"capabilities":{"tools":{}},"instructions":I,"ttlMs":300000,"cacheScope":"public"}))]`, where `I` is the text of 5.3 written in the case as a literal. The case also asserts: `INSTRUCTIONS` equals `I`; `MODERN_VERSION` is `2026-07-28`; `LEGACY_VERSIONS` is `["2025-11-25","2025-06-18"]`; `SUPPORTED_VERSIONS` is `VERS`; `CACHE_TTL_MS` is 300 000; `SERVER_NAME` is `pero`; `SHOWN_CHARS` is 128 | DI1, ER5, 5.1 |
| 25 | For each version `v` in `1900-01-01`, `2025-11-25`, `2025-06-18`, `2026-07-29` and the empty text, and for each of the methods `server/discover`, `tools/list`, `tools/call` (with the name `daemon_status`) and `no/such/method`: the request of that method with `_meta` being `META` with the version `v` in place of its own | Each: `err(id, E_UNSUPPORTED)` with the third member `"data":{"supported":VERS,"requested":v}` | ER2, 5.2 |
| 26 | As case 25 for `tools/list`, with a version of 200 characters `v`, and with one of 130 characters `é` | `requested` is the first 128 characters of the version, in both | 5.2 |
| 27 | `tools/list` and `no/such/method`, each with `_meta` being `META` with the version replaced by `7`, by `null`, by `{}` and by `["2026-07-28"]` | Eight times `err(id, E_VERSION_TYPE)` | ER1, ER2 |
| 28 | `server/discover` and `no/such/method`, each with `_meta` (a) without the member of the capabilities, (b) with `null`, `[]` and `"x"` for it. (c) `server/discover` with the version `1900-01-01` and without the member of the capabilities | (a) and (b): `err(id, E_CAPABILITIES)` each. (c) `err(id, E_UNSUPPORTED)`: the version is checked first | ER2 |
| 29 | `mreq(id, m)` for `m` in `initialize`, `ping`, `resources/list`, `prompts/list`, `logging/setLevel`, `tools/call/x`, `TOOLS/LIST` and the empty text | `err(id, E_METHOD)` each | ER3 |
| 30 | `mreq(7, "subscriptions/listen", {"notifications":{"toolsListChanged":true,"resourceSubscriptions":["file:///x"]}})`; `mreq("s", "subscriptions/listen")`; `note("notifications/cancelled", {"requestId":7})`; `req(1, "ping")` | `[ACK(7), ACK("s"), res(1, {})]`: no write is an answer with the id 7 or `"s"` | DI4, B5 |
| 31 | `mreq(1, "tools/list")` | `[res(1, M({"tools":TOOLS,"ttlMs":300000,"cacheScope":"public"}))]` | TL2 to TL5, ER5 |
| 32 | The `tools` of case 31, looked at by the case itself | As many tools as `COMMANDS` has entries, in its order of names; every name is there once and has 1 to 128 characters of letters, digits, `_`, `-` and `.`; every tool has exactly the members `name`, `description`, `inputSchema` and `annotations`; every `inputSchema` has the member `type` with the text `object`; every `description` is a text that is not empty and equals `inputSchema.description`; `run_start`, `workflow_check` and `workflow_apply` have `readOnlyHint` false, and `run_log`, `workflow_show` and `daemon_status` have it true | TL3, TL5; 013, 016 |
| 33 | Every `inputSchema` of case 31, given to `jsonschema::validator_for` | Each builds a validator. The one of `run_start` accepts `{"space":"team","workflow":"hello"}` and refuses `{}` and `{"space":"team","workflow":"hello","extra":1}`; the one of `daemon_status` accepts `{}` and refuses `{"x":1}`. A failure here is a finding against the contracts, which this task passes on unchanged | TL4; 013 |
| 34 | `mreq(1, "tools/list", {"cursor":"abc"})`; `req(2, "tools/list", {"cursor":""})`; `req(3, "tools/list", {"cursor":7})`; `req(4, "tools/list", {"cursor":null})` | `[err(1, E_CURSOR), err(2, E_CURSOR), err(3, E_CURSOR), res(4, {"tools":TOOLS})]` | TL1, MS8 |

## The legacy era (A)

On `nobody()` unless a case names a server.

| # | Input | Expected | Statement |
| --- | --- | --- | --- |
| 35 | `req(1, "initialize", {"protocolVersion":v,"capabilities":{},"clientInfo":{"name":"host","version":"1"}})` for `v` in `2025-11-25`, `2025-06-18`, `2025-03-26`, `2024-11-05`, `2026-07-28`, `2099-01-01`, `1.0.0` and the empty text | `res(1, {"protocolVersion":n,"capabilities":{"tools":{}},"serverInfo":INFO,"instructions":I})`, where `n` is `v` for the first two and `2025-11-25` for the other six | DI2, ER5 |
| 36 | `req(1, "initialize")`; `req(2, "initialize", {})`; `req(3, "initialize", {"protocolVersion":7})`; `req(4, "initialize", {"protocolVersion":null})` | `err(id, E_VERSION_TYPE)` each | DI2 |
| 37 | `req(1, "ping")`; `req(2, "ping", {})` | `[res(1, {}), res(2, {})]` | DI3 |
| 38 | `req(1, "tools/list")`; `req(2, "tools/list", {})`; `req(3, "tools/list", {"_meta":{"progressToken":5}})` | `res(id, {"tools":TOOLS})` each: the result has the one member | TL2, ER1, ER5 |
| 39 | `req(id, m)` for `m` in `resources/list`, `resources/subscribe`, `prompts/list`, `logging/setLevel`, `completion/complete`, `tasks/list` and `nope`; and for `m` in `server/discover` and `subscriptions/listen` | `err(id, E_METHOD)` for the seven, `err(id, E_VERSION_MISSING)` for the two | ER4 |
| 40 | Nothing is kept. One input: `req(1, "tools/list")` as the first message; `req(2, "initialize", {"protocolVersion":"2025-06-18"})`; `req(3, "initialize", {"protocolVersion":"2025-11-25"})`; `req(4, "tools/list")`; `mreq(5, "tools/list")`; `req(6, "tools/list")` | The answers 1, 4 and 6 are `res(id, {"tools":TOOLS})`; 2 names `2025-06-18` and 3 names `2025-11-25`; 5 is the answer of case 31 with the id 5 | B2, D3 |
| 41 | A whole session of a host that opens with `initialize`. `canned` with `daemon_status` → 200 `ONE`. The lines: the `initialize` of case 35 with `2025-11-25`; `note("notifications/initialized")`; `req(2, "tools/list")`; `call(3, "daemon_status", {})`; `req(4, "ping")` | Four answers: the one of case 35; `res(2, {"tools":TOOLS})`; `res(3, GOOD(ONE))`; `res(4, {})`. Requests: `[("daemon_status", {})]` | D1, ER5, TC6 |
| 42 | Both eras in one input. `canned` with `secret_names` → 200 `{"space":"team","secrets":["REPORT_KEY"]}`, called `B`. The lines: `mreq(1, "server/discover")`; `req(2, "tools/list")`; `mcall(3, "secret_names", {"space":"team"})`; `call(4, "secret_names", {"space":"team"})` | The answer 3 is `res(3, M(GOOD(B)))`; the answer 4 is `res(4, GOOD(B))`, whose result has exactly the members `content`, `structuredContent` and `isError`. Requests: `secret_names` twice | ER5, TR1, B2 |
| 43 | `canned` without an answer. One input: `mreq(1, "tools/list")`; `req(2, "tools/list")`; `mreq(3, "server/discover")`; the `initialize` of case 35 for `2025-11-25` with the id 4; `req(5, "ping")`; `mreq(6, "subscriptions/listen")` | Six writes; requests `[]` | TL6, B6 |

## The call of a tool (A)

| # | Starting state | Action | Expected | Statement |
| --- | --- | --- | --- | --- |
| 44 | `canned` with, for every entry of `COMMANDS`, the answer 200 `{"tool":"<name>","n":1}` | One input with, for every entry, `call(k, name, {"k":"<name>","nested":{"a":[1,2.5,"x",null,true]},"z":"é"})` | For every entry `res(k, GOOD(body))` with the body of that tool. Requests: one for every entry, in the order of the table, each with the arguments of its call | TC5, TR1, D4 |
| 45 | `canned` with `daemon_status` → 200 `{}` | `call(1, "daemon_status")`; `req(2, "tools/call", {"name":"daemon_status","arguments":null})`; `call(3, "daemon_status", {})` | Three times `GOOD({})`. Requests: three times `("daemon_status", {})` | TC3, MS8 |
| 46 | The server of case 45 | `call(id, "daemon_status", X)` for `X` in `[]`, `"x"`, `7`, `true` | `err(id, E_ARGUMENTS)` each; requests `[]` | TC3, TC4 |
| 47 | The server of case 45 | (a) `req(1, "tools/call")`; `req(2, "tools/call", {})`; and the params `{"name":7}`, `{"name":null}`, `{"name":["run_start"]}`. (b) `call(id, n)` for `n` in `nope`, `Run_Start`, `run_start` with a space behind it, `../run_start`, `v1/run_start` and the empty text. (c) a name of 200 characters `x`, and one of 130 characters `é`. (d) `req(id, "tools/call", {"name":"nope","arguments":[]})` and `req(id, "tools/call", {"name":7,"arguments":[]})` | (a) `err(id, E_NAME)` each. (b) the code −32602 and the message `Unknown tool: ` followed by the name, each. (c) the message names the first 128 characters. (d) the first is the message `Unknown tool: nope`, the second `E_NAME`. Requests `[]` | TC1, TC2, TC4, 5.2 |
| 48 | `canned` with `run_show` → 200 and the body `RAW` below | `call(1, "run_show", {})` | One write. `result.content` has one entry, and its `text` equals the body as a text, character for character; `result.structuredContent` equals what `serde_json::from_str` reads from the body; `isError` is false | TR1, TR5, B4 |
| 49 | `canned` with `daemon_reload` → 200 `{"files":[{"space":"team","outcome":"rejected","findings":[]}]}` | `call(1, "daemon_reload", {})` | `GOOD` of that body; `structuredContent.files[0]` has exactly the members `space`, `outcome` and `findings` | TR5; 030 |
| 50 | `canned` with `run_log` → 200 `{"text":"<3 145 728 characters a>"}` | `call(1, "run_log", {})` | `GOOD` of that body, in one write | TR1 |
| 51 | `canned` with `workflow_check` → 200 `{"ok":true}`. `MAX` is `MAX_REQUEST_BYTES`. `A(k)` is `{"space":"team","yaml":"<k characters a>"}`, and `k0` is the `k` for which `serde_json::to_vec(&A(k))` has exactly `MAX` bytes | `call(1, "workflow_check", A(k0))`; `call(2, "workflow_check", A(k0 + 1))` | `res(1, GOOD({"ok":true}))`; `res(2, FAIL("the request of workflow_check has 1048577 bytes, more than the 1048576 that a request may have"))`. `calls()` has one entry, whose body has `MAX` bytes | TC5 |
| 52 | `canned` with `run_log` → 200 `{"attempt":1,"entries":[],"next":"120","more":false,"ended":false}` | `call(1, "run_log", {"space":"team","workflow":"hello","run_id":"2026-12-25T03-00-00Z_k7f2","step":"hello","attempt":1,"after":"100"})` | `GOOD` of that body. Requests: exactly the one `run_log`: the bridge does not follow a log by itself | D11, B6 |

`RAW` of case 48, as a Rust literal. The body has spaces that a writer would leave out, members that are not in the order of the alphabet, a real line feed between two members, two escapes inside a text, the raw characters U+00E9 and U+2028 in it, and two numbers that another writer would write differently:

```rust
const RAW: &str = "{ \"b\" : 1.50,\n \"a\" : \"x\\u001b[31m\\nlin\u{e9}\u{2028}\" , \"c\":1e2 }";
```

## An error of the API (A)

| # | Starting state | Action | Expected | Statement |
| --- | --- | --- | --- | --- |
| 53 | For each `code` of `ErrorCode::ALL` but `unknown_command` and `bad_request`: `canned` with `run_start` → `encode_error(&ApiError::new(code, "the request was refused"))`, whose body is `B`, and `daemon_status` → 200 `OTHER` | `call(1, "run_start", {"space":"team","workflow":"hello"})`; and once more on a new server of the same kind with `mcall` | `res(1, BAD(B))`, in which `structuredContent` is `{"error":{"code":"<code>","message":"the request was refused"}}`; with `mcall`, `res(1, M(BAD(B)))`. Requests: the one `run_start` and no other | TR2, D8, DV3 |
| 54 | `canned` with `run_show` → the status 404 and the body `{"error":{"code":"conflict","message":"m"}}`; and `run_list` → the status 200 and the body `{"error":{"code":"internal","message":"m"}}` | `call(1, "run_show", {})`; `call(2, "run_list", {})` | `res(1, BAD(…))` with its body; `res(2, GOOD(…))` with its body | TR1, TR2 |
| 55 | `canned` with `space_vars` → the status 404 and the body `{"error":{"code":"not_found","message":"no \u001b[31mspace\nhere \u202e"}}`, all three as escapes | `call(1, "space_vars", {"space":"team"})` | `BAD` of that body: the text is the body, and `structuredContent.error.message` is the text with the three real characters | TR2, TR5, D7 |

## The version of the daemon (A)

`R` is the request `call(1, "run_show", {})`, and `B(code)` the body of `encode_error(&ApiError::new(code, "the request was refused"))`.

| # | Starting state | Expected of `R` | Statement |
| --- | --- | --- | --- |
| 56 | For `code` in `bad_request` and `unknown_command`: `canned` with `run_show` → that error, and `daemon_status` → 200 `OTHER` | `res(1, r)`, where `r` is `BAD(B(code))` with a second entry in `content`: `{"type":"text","text":"the daemon has the version 9.9.9-other and this pero has the version <VERSION>, so the daemon has to be restarted"}`. Requests: `[("run_show", {}), ("daemon_status", {})]` | DV1, DV2 |
| 57 | `run_show` → the error `bad_request`, and `daemon_status` (a) → 200 `SAME`; (b) without an answer of the case; (c) → 200 `{"steps":{}}` | Each: `res(1, BAD(B(bad_request)))`, with one entry in `content`. Requests as in case 56 | DV3 |
| 58 | `run_show` → the error `bad_request`, and `daemon_status` → 200 `{"version":"9\u001b[0m\n9"}`, both as escapes | The second entry of `content` has the text `the daemon has the version 9\u{1b}[0m\n9 and this pero has the version <VERSION>, so the daemon has to be restarted`, in which `\u{1b}` is six characters and `\n` is two | D9, DV2 |
| 59 | For each pair of a status and a body, as the answer of `run_show`: 200 and `[]`; 200 and `"x"`; 200 and `not json`; 200 and no byte; 200 and the one byte `0xFF`; 500 and `oops`; 500 and `{"error":{"code":"brand_new","message":"m"}}`; 409 and `{"error":{"code":"conflict","message":"m"},"ex\u001btra":1}`, with the escape. Each with `daemon_status` → 200 `SAME`, and the first and the last also with `daemon_status` → 200 `OTHER` | With `SAME`: `res(1, FAIL(unread("run_show", status, body)))`: one entry, no member `structuredContent`. With `OTHER`: the same with the second entry of case 56. Every text holds no unsafe character (152, 5.4) and starts with `the answer of run_show with the status <status> is not valid: `. Requests as in case 56 | TR3, DV1, DV2, D9 |

## No answer (A)

`P` is the path of the socket of the case as a text.

| # | Starting state | Action | Expected | Statement |
| --- | --- | --- | --- | --- |
| 60 | `nobody()` | `talk([call(1, "daemon_status"), req(2, "ping"), mcall(3, "run_list", {})])` | `Ok(())` and three writes. The first and the third are results with `isError` true, without `structuredContent`, with one entry in `content` whose text starts with `cannot connect to the daemon on the socket P: `; the third has `resultType` and `_meta`. The second is `res(2, {})` | TR4, TC6, D14 |
| 61 | The case binds a `std::os::unix::net::UnixListener` at the socket of a sandbox and drops it, so the file stays and nobody listens | `talk([call(1, "daemon_status")])` | As the first write of case 60 | TR4 |
| 62 | The form of case 14 of 166. The case binds a listener at the socket. A thread of the case waits with `wait_for` for one connection, sets it to blocking, reads one whole request from it (the head up to the empty line, then as many bytes as its `content-length` names) and only then closes it, without a byte written | `talk([call(1, "daemon_status"), req(2, "ping")])`; then the thread is joined | The first write is a result with `isError` true, without `structuredContent`, whose one text starts with `the daemon on the socket P did not answer the request /v1/daemon_status: `. The second is `res(2, {})`. What the thread read starts with `POST /v1/daemon_status HTTP/1.1` and a carriage return and line feed. No second connection waits at the listener: nothing was sent again, and the version was not asked | TR4, B6, DV3 |
| 63 | `nobody()`, and `Steps`: the line `call(1, "daemon_status")`; an action that serves a `Canned` with `daemon_status` → 200 `ONE` on the socket; the line `call(2, "daemon_status")`; an action that stops that server; the line `call(3, "daemon_status")`; the line `req(4, "ping")` | `bridge` with it | Four answers in this order: a result that starts as in case 60; `res(2, GOOD(ONE))`; a result that starts as in case 60; `res(4, {})` | D14, TC6, TR4 |

## Against the stub engine (A)

`team` is folder-managed and `sandbox` is API-managed. `BASE` is `ME.space(&team, ManagedBy::Folder).grant(&team, "tester", AccessLevel::Member).space(&sandbox, ManagedBy::Api).grant(&sandbox, "tester", AccessLevel::Member).workflow(rec("team", "hello", 1, HELLO, F), HELLO).secret(&team, REPORT_KEY).var(&team, REGION, "eu")`, where `F` is `/srv/pero/spaces/team/portal/pero/hello.yaml`. Every path is a text: the stub reads no file.

**64.** What a read-only tool passes on is what the daemon answers. `stub(BASE)`. For each pair: `daemon_status` and `{}`; `workflow_list` and `{"space":"team"}`; `workflow_show` and `{"space":"team","workflow":"hello"}`; `workflow_schema` and `{}`; `secret_names` and `{"space":"team"}`; `space_vars` and `{"space":"team"}`; `run_list` and `{}`. With `d` for `direct(name, J)`, whose status the case asserts to be 200: `call(k, name, J)` → `res(k, GOOD(the body of d))`, and `decode_response::<C>(200, …)` of the text is `Ok` for the command of the name (TR1, TR5, D7).

**65.** A start, and the run behind it. `stub(BASE)`. `talk([call(1, "run_start", {"space":"team","workflow":"hello"})])` → one result with `isError` false whose text reads as a `RunResponse`. With the run id of that answer and `J` for `{"space":"team","workflow":"hello","run_id":"<id>"}`, a second `talk` on the same server: `call(2, "run_show", J)` → `res(2, GOOD(the body of direct("run_show", J)))` (TR1, TC5; two bridges, one daemon).

**66.** An error of the stub is passed on as it is. In each, `d` is `direct(name, J)`, which the case makes first and whose status it asserts not to be 200, and the answer of `call(1, name, J)` is `res(1, BAD(the body of d))`:

- (a) `stub(BASE)`, `run_start` and `{"space":"team","workflow":"ghost"}`.
- (b) `stub` of `BASE` with `tester` as a `Reader` of `team` in place of a member, `run_start` and `{"space":"team","workflow":"hello"}`: the code in `structuredContent` is `forbidden`. A `tools/list` on the same server is `res(id, {"tools":TOOLS})`, with `run_start` in it (ID2).
- (c) `stub(Seed::new())`, which has no user, `daemon_status` and `{}`.
- (d) `stub(BASE)`, `run_show` and `{}`: the code is `bad_request`, and `content` has one entry, because the stub names the version of this pero.
- (e) `stub(BASE.version("9.9.9-other"))`, `run_show` and `{}`: `content` has the second entry of case 56.

(TR2, DV1 to DV3, ID2.)

**67.** Who did it. `stub(BASE)`. `call(1, "workflow_apply", {"space":"sandbox","yaml":HELLO})` → a result with `isError` false whose text reads as a `WorkflowApplyResponse`; in it `accepted.accepted_by` is `Actor::User { name: "tester" }` and `accepted.through` is `AcceptedThrough::Apply`. The answer of `direct("workflow_show", {"space":"sandbox","workflow":"hello"})` reads as a `WorkflowDetail` with the same `summary.accepted.accepted_by`. So the record of a change through the bridge names the user of the process that ran the bridge, here the test itself, and nothing else (ID1; 016; the concept, “Access to spaces”).

## Unit cases (U)

| # | Case | Statement |
| --- | --- | --- |
| U1 | The conversation of case 14 through a reader that gives one byte for each call of `fill_buf`: the same writes as with all bytes at once | FR1 |
| U2 | A reader whose `fill_buf` fails once with `ErrorKind::Interrupted` before every line: every line is answered, and the result is `Ok(())` | FR6 |
| U3 | A reader that makes a line of 64 MiB on the fly, in pieces of 64 KiB, and then `req(1, "ping")`: `E_LONG` and the answer. The reader holds no line, so what grows in the test is the bridge alone; the case asserts the answers, and R3 reads the bound | FR3 |
| U4 | A writer that takes one byte for each call of `write`: every message arrives whole and in order. A writer that fails inside the second message: `McpError::Output`, and the first message is whole | B4, FR7 |
| U5 | The table of commands as the bridge needs it: the names are unique and are tool names of the protocol; every request schema and every answer schema has the root type `object`; every request schema has a root description | TL3, TR1; 013 |
| U6 | For a text `d`, the text of `CliError::OtherVersion { daemon: d, client: VERSION, error }` ends with `: ` and `NOTE` for `d` | DV2; 152, V3 |
| U7 | `LARGE("daemon_status", MAX_REQUEST_BYTES + 1)` is the message of the error that `decode_request::<DaemonStatusRequest>` returns for a body of that many spaces | TC5; 013 |
| U8 | The first `SHOWN_CHARS` characters of a name of 127, 128 and 129 characters, with characters of one, two and four bytes | 5.2 |
| U9 | Where the code has one place that turns a failed write of an answer as JSON into `E_INTERNAL`, a test gives that place a failure. Where it has none, R5 reads why none is needed | B7 |

## Reading (R)

| # | What is read | Statement |
| --- | --- | --- |
| R1 | The module names no file, no environment variable, no process, no thread, no task, no clock, no timer, no signal and no macro of `log` | B1, D19 |
| R2 | The module holds no name of a command and no text of a schema. The only source of a schema is `(info.request_schema)()`, and no `match` decides by the name of a tool | D4, TL4 |
| R3 | The reader of lines never holds more than `MAX_MESSAGE_BYTES` bytes of a message | FR3 |
| R4 | Nothing outlives a message but the reader, the writer and the client | B2 |
| R5 | Every place where `serde_json` can fail either answers `E_INTERNAL` or has a written reason why it cannot fail; the module has no `unwrap` and no `expect` | B7 |
| R6 | Every sentence of `INSTRUCTIONS` is true of the merged contracts: the names of the three tools, `summary.accepted.version`, `base_version`, and the form of an error | 5.3 |
| R7 | The public items of `pero_api::mcp` are those of 5.1 and no other; nothing of `cli/`, `client.rs`, `server/` and `stub/` changed | 5.1, section 9 |

## Commands (C)

**C1.** `scripts/check.sh` passes (`CLAUDE.md`, “Commands”).

**C2.** `git diff --name-only main...HEAD` lists only files of section 9 of the specification, and none under `crates/pero/`, `crates/pero-contracts/`, `crates/pero-api/src/cli/`, `crates/pero-api/src/server/`, `crates/pero-api/src/stub/` or `tests/acceptance/src/`.

**C3.** `cargo test -p pero-acceptance --test mcp`, under a time limit, twice in a row: both runs pass.

**C4.** The search of 027 finds nothing in the target `tests/acceptance/tests/mcp/`: no case names the executable or builds a `Command` (027, section 12).

## Seeded faults (F)

| # | The fault | Cases that must fail |
| --- | --- | --- |
| F1 | `mcp` writes a line of text to `out` before its first answer | 5, 14 |
| F2 | A notification is answered with `E_METHOD` | 18, 41 |
| F3 | The text of `GOOD` is written from the value that was read and not from the body | 48 |
| F4 | An error of the API becomes a JSON-RPC error | 53, 66 |
| F5 | `resultType` is left out of a modern result | 24, 31, 42 |
| F6 | The bridge keeps the era of its first request | 40, 42 |
