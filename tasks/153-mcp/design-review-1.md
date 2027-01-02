Verdict: approved

# 153-mcp: design review 1

Reviewed: `tasks/153-mcp/spec.md`, `tasks/153-mcp/test-cases.md`, `tasks/153-mcp/notes.md` and the section `153-mcp` of `docs/open-questions.md`, at the head `eaf332e` of the task branch.

No P0, P1 or P2 finding is open. Ten P3 findings go to the backlog; none of them changes a behaviour that an acceptance case holds.

The protocol in one paragraph. I read the published specification at `modelcontextprotocol.io` myself on 2027-01-01, page by page, and did not judge from memory. Every protocol statement that the design builds on is confirmed by a page, and the section “The protocol, statement by statement” names the page for each. Three places are not the letter of a revision, and the design says so for one of them only: a request without the modern `_meta` is served although no `initialize` came before it (F1); an error without `id` is outside the schema of `2025-06-18` (F3); and wrong arguments are a protocol error in `2025-06-18` and a tool result here (F4). None of the three makes the bridge unusable for a client that keeps to its own revision. Nobody has tried a real agent host or the MCP Inspector against anything, because there is no code yet; the last section lists what stays unverified.

## Findings

### F1 (P3). A request without the modern `_meta` is served as legacy also when no `initialize` came before it

`spec.md`: D3, ER1, ER4, A2; `test-cases.md`, case 40 (its first message). Rule: `CLAUDE.md`, “Source of truth” (an assumption is recorded with what it departs from); the protocol, revision `2026-07-28`, “Overview”, `_meta`, and “Versioning and Compatibility”, the end of the compatibility matrix.

The modern revision says: “A request missing any required field is malformed; the server MUST reject it with JSON-RPC error code `-32602`”. For a dual-era server it says that the behaviour is selected “from how the client opens”: a request with the modern `_meta`, or an `initialize` request, which “selects legacy semantics, scoped to the stdio process”. A `tools/list` or a `tools/call` that comes with neither is covered by neither sentence, and the bridge answers it in the legacy form. D3 gives the reason for the legacy side (the order of the handshake is a duty of the client) and does not name the sentence of the modern side. No client that keeps to a revision sends such a request, so no client fails; a check of conformance with the modern revision that sends a bare `tools/list` would see a result where it expects `-32602`.

The strict answer costs one bit of state (“an `initialize` was seen in this process”) and the sequence cases that D3 wanted to avoid. I accept the design as it is. What resolves the finding: the entry A2 of `docs/open-questions.md` quotes the sentence above and names that price, so that the choice is visible.

### F2 (P3). D12 and the entry A6 leave out three consequences of “one message at a time”

`spec.md`: D12, B3, A6; `docs/open-questions.md`, the entry A6. Rule: the concept, “API and MCP” (“The agent talks to it over standard input and output”); the protocol, “Ping” of `2025-11-25` and of `2025-06-18`, “stdio” and “Overview”, “Statelessness” of `2026-07-28`.

D12 names two consequences: a cancellation is read after the answer, and the end of the input is seen between two messages. Three more follow, and the person who answers A6 should see them:

- A `ping` of a legacy host that arrives during a call is answered after the call. Both legacy revisions say: “The receiver MUST respond promptly with an empty response.” One call can be long: `workflow_check` runs the probes of the workflow “and answers when they have ended” (016, section 7 and B25). A host that pings with a time limit of its own may give the server up in that time.
- “Servers SHOULD exit promptly when their standard input is closed” (stdio). During a call the end of the input is seen only after the answer of the daemon.
- The modern revision lets a client “interleave unrelated requests on the same transport”. The bridge serves them in their order, so one slow call holds every request behind it.

All three are inside A6, which is put to the person, and the way out exists: the host ends the process. What resolves the finding: D12 and the entry A6 name them.

### F3 (P3). The error without `id` is outside the schema of `2025-06-18`

`spec.md`: 5.2, FR3, FR4, MS1, MS6, A16, and statement 2 of section 13. Rule: the protocol, “Overview” of the three revisions, and their schema.

I read the three places. `2026-07-28` and `2025-11-25` make `id` optional in an error answer (“except in error cases where the ID could not be read due to a malformed request”). `2025-06-18` does not: “Responses MUST include the same ID as the request they correspond to”, and its error type has a required `id`. So what A16 assumes holds for two of the three revisions. For a client that negotiated `2025-06-18` such an error is a message outside its schema; what it does with one is not known. It is written only for a line that the client itself wrote wrongly, and no better form exists: `null` is in the schema of no revision, and the era of a line that does not read cannot be known. What resolves the finding: A16 and statement 2 of section 13 say what was found.

### F4 (P3). Wrong arguments are a protocol error in `2025-06-18` and a tool result here

`spec.md`: D8, D15, TC5, TR2. Rule: the protocol, “Tools”, “Error Handling” of `2025-06-18` and of `2025-11-25`, and the changelog of `2025-11-25`.

The Tools page of `2025-06-18` lists “Invalid arguments” among the protocol errors. `2025-11-25` moved input validation errors to the tool execution errors, so that the model can correct itself, and `2026-07-28` keeps that. The bridge answers a `bad_request` of the daemon as a tool result in every era. That is the better choice for an agent, and a result is a form that every revision has. What resolves the finding: one sentence at D8 that says so for `2025-06-18`.

### F5 (P3). MS10 and D7 do not name the rule for unknown fields

`spec.md`: MS10, A15, D7 and the sentence above TR1. Rule: `CLAUDE.md`, “Serialization” (“A type that is read from a file or a request rejects unknown fields”).

The bridge ignores every member of a protocol message that it does not know, and it reads an answer of the daemon with the status 200 as a map and not as its contract type. Both are right: the protocol leaves `params`, `_meta` and a result open on purpose, and 030 (design review 1) decided that MCP passes the JSON on. The arguments of a call are still read strictly, by the daemon. But the specification does not say why the rule of `CLAUDE.md` does not apply to these two reads, and a code review will ask. What resolves the finding: one sentence at MS10 and one at D7.

### F6 (P3). The reason of D13 is true, and it is half of the reason

`spec.md`: D13, A7, and statement 6 of section 13. Rule: `CLAUDE.md`, “Async runtime” (“Work that blocks for long … goes to `tokio::task::spawn_blocking`”).

I checked statement 6 with a probe (see “What was verified”). A runtime that is built as the binary builds it and is dropped while a blocking thread sits in a read that never returns does not end: it was still waiting after three seconds. Ended with `shutdown_background`, it returns at once. So the sentence of D13 holds for the binary as it is today, which drops its runtime, and the other way to end a runtime lives in `crates/pero`, which this task does not touch.

Two things are missing from the reason. The merged code already reads a standard input in place: the arm of the hidden wrapper in `crates/pero/src/main.rs` locks it and hands it to an async function. And the read starves nothing, which I confirmed by reading: `Client::post` starts no task and drops its connection when it returns, and B3 forbids a read while a call is open, so nothing of the process waits on the runtime while the thread sits in the read. With that, D13 agrees with what the rule of `CLAUDE.md` protects. What resolves the finding: D13 names the two, and statement 6 moves to what was verified.

### F7 (P3). MS7 promises more than `serde_json` keeps

`spec.md`: MS2, MS7, A15; `test-cases.md`, case 16. Rule: `CLAUDE.md`, “Serialization” (`serde_json` with `float_roundtrip`, and no arbitrary precision); the protocol, “Overview”, “Requests” (“Requests MUST include a string or integer ID”).

“A number stays a number of the same value” holds for what `serde_json` holds exactly. A whole number beyond the 64 bits, such as `18446744073709551616`, is read as a floating point number and comes back in another text. Case 16 stops at the largest number of 64 bits, so no case fails. The protocol asks for a string or a whole number; the bridge also takes `1.5`, which A15 records. What resolves the finding: MS7 says “as `serde_json` reads it”.

### F8 (P3). What an agent host makes of the schemas and the descriptions is untried

`spec.md`: D4, TL3, TL4, and “Not run” of section 13. Rule: `CLAUDE.md`, “JSON Schema”; the protocol, “Overview”, “JSON Schema Usage”.

The input schemas go out as `schemars` wrote them: with `$schema`, `title`, for some commands `$defs` with `$ref`, and `dependentRequired`. The descriptions hold the line feeds of the wrapped comments of the contracts. All of it is inside the protocol: the dialect 2020-12 is its default, and every `$ref` is local. Some hosts hand a tool schema on to a model interface that takes a narrower dialect, and no host was tried. Nothing here is for 153 to change: TL4 passes the schema on unchanged, and the schemas belong to the contracts. No role session can try a host, because a test uses no network and no session installs a program. What resolves the finding: the report for the person names it, so that whoever first connects a real host or the MCP Inspector to the wired binary lists the tools once and records what was seen; a fault found there is a contracts task.

### F9 (P3). Small gaps and slips

`spec.md` and `test-cases.md`, as named in each point. Rule: `CLAUDE.md`, “Findings and limits” (P3 goes to the backlog).

- FR2 against FR3: a line of more than `MAX_MESSAGE_BYTES` bytes that holds nothing but spaces is skipped by the one and answered with `E_LONG` by the other. Case 9 (b) has a request in front of the spaces. Advice: FR3 decides, because the size is known before the content.
- No case sends a modern `tools/call` that ends in `E_NAME`, `E_TOOL` or `E_ARGUMENTS`; case 47 is legacy throughout. The form of an error is the same in both eras, so one line in case 47 is enough.
- ID1 says that the bridge sends no header of its own, and no case looks at a header: the harness records the name and the body of a request. R7 holds it, because `client.rs` does not change. ID1 should say that.
- DI2 answers an `initialize` without `protocolVersion` with `E_VERSION_TYPE`, whose text is “must be a string”, while `E_VERSION_MISSING` exists. The words only.
- Section 12, “The later waves” names `docs/later.md` for the tokens, the levels and the network port. That file does not hold them; the concept does, in “API and MCP” and “Authentication and authorization providers”. The statement itself is right.
- 2.2 and D6 give 112 335 bytes for the list with output schemas. The second run in the scratch folder of the design shows 109 026 for a variant without descriptions and annotations. Both are in the scratch; the decision does not depend on which.

### F10 (P3). The row of section 11 does not know the pipe helper of 166

`spec.md`: section 11; `tests/acceptance/src/piped.rs`, `tests/acceptance/src/lib.rs` (H11, H15). Rule: `CLAUDE.md`, “Tests” and “Roles and the loop”.

The proposed row asks for “one helper file that gives a process its standard input and reads its standard output while it runs”. Three facts of the harness belong into it. `piped.rs` (166) already runs a process with its standard output in a pipe, and both of its functions give the process an empty standard input; the bridge writes nothing for an empty input, so neither can drive it. For the same reason the case of a standard output that nobody reads needs one line of input, or the process ends with the code 0 before it writes. And the harness sends a signal “only for a child process that it started and still holds”, through one sender that today only the daemon handle uses, so the case with the termination signal is a small extension of the harness and has to say that it keeps H11 and H15. The corrected row is below.

## The protocol, statement by statement

Read on 2027-01-01. “Modern” is the revision `2026-07-28`; “legacy” are `2025-11-25` and `2025-06-18`. Each line gives the statement, where the design uses it, and the page that confirms it.

1. The current revision is `2026-07-28`, and there is no handshake (2.3, D1). **Confirmed:** “Versioning” of the specification (“The current protocol version is 2026-07-28”), and “Versioning and Compatibility” of the revision (“There is no negotiation handshake. Every request carries its protocol version”).
2. The version and the capabilities of the client travel in `params._meta` of every request, under `io.modelcontextprotocol/protocolVersion` and `io.modelcontextprotocol/clientCapabilities`, both required; a request that lacks one is answered with `-32602` (ER1, ER2, `E_CAPABILITIES`, `E_VERSION_MISSING`). **Confirmed:** “Overview”, `_meta`, “Per-request protocol fields”.
3. `server/discover` is required (D1, DI1). **Confirmed:** “Versioning and Compatibility” (“Servers MUST implement `server/discover`”) and “Discovery”.
4. Every result carries `resultType`, and the value of a finished request is `complete` (5.3, ER5). **Confirmed:** “Overview”, “Result Responses” and “ResultType”. The same place says that a client treats a missing `resultType` as `complete`.
5. `initialize`, `notifications/initialized` and `ping` are gone from the modern revision (2.3, ER3). **Confirmed:** the changelog of `2026-07-28` and its schema, which has none of the three.
6. The terms modern, legacy and dual-era, the sentence on what a dual-era server does, and the compatibility matrix (2.3, D1). **Confirmed** word for word: “Versioning and Compatibility”, “Terminology” and “Compatibility Matrix”, with “A dual-era server MAY serve both eras concurrently on the same endpoint or process”.
7. The MCP Inspector opens with `initialize` by default (2.3, D1). **Confirmed:** the page “Protocol eras” of the Inspector documentation.
8. One message per line, no line feed inside a message, and nothing on standard output that is no message (B4, FR1). **Confirmed:** “stdio” of `2026-07-28`, “Transports” of `2025-11-25` and of `2025-06-18`.
9. A modern server writes no request to the client (B5). **Confirmed:** “stdio” of `2026-07-28`.
10. “Servers MUST NOT rely on prior requests over the same connection to establish context” (D3). **Confirmed:** “Overview”, “Statelessness”.
11. The legacy revisions do not oblige a server to refuse a request before `initialize` (D3). **Confirmed in part:** “Lifecycle” of both legacy revisions puts the order on the client (“SHOULD NOT send requests other than pings before the server has responded”). For what the modern revision says of such a request, see F1.
12. The result of `server/discover`: `supportedVersions`, `capabilities`, `instructions`, `ttlMs`, `cacheScope` (DI1, 5.3). **Confirmed:** “Discovery” and the schema, `DiscoverResult`.
13. The information about the server in `_meta` of a result (5.3, `M`). **Confirmed:** “Overview”, “Per-response protocol fields” (“Servers SHOULD include … in every result's `_meta`”).
14. `ttlMs` and `cacheScope` are required on the results of `server/discover` and of `tools/list`, and `public` means that nothing depends on the user (A13, TL6). **Confirmed:** “Caching”.
15. The error `-32022` with `data.supported` and `data.requested`, and the range `-32020` to `-32099` that only the specification fills (5.2, ER2). **Confirmed:** “Versioning and Compatibility” and “Overview”, “Error Codes”. The example of the specification itself lists a legacy revision in `supported`.
16. Every implementation supports the message patterns; a subscription is answered first with the acknowledgement, which names the types that are honoured and carries the id of the request in `_meta`; no result follows unless the server ends the subscription (D17, DI4). **Confirmed:** “Overview” (“All implementations MUST support the base protocol, versioning, and the message patterns”), “Subscriptions” (“Notification types the server does not support are omitted”), and the schema, `SubscriptionsAcknowledgedNotification`.
17. A server may ignore a cancellation for a request that is finished or cannot be cancelled (D12). **Confirmed:** “Cancellation” of `2026-07-28` and of `2025-11-25`.
18. The tool object (`name`, `description`, `inputSchema`, `annotations`), the result of `tools/list`, and the names of tools (5.4, TL2, TL3). **Confirmed:** “Tools” of the three revisions and the schema, `Tool` and `ListToolsResult`.
19. The defaults of the hints: not read-only, destructive, not idempotent, open world (D5). **Confirmed:** the schema, `ToolAnnotations`, of `2026-07-28` and of `2025-11-25`.
20. With an output schema a server must give structured results that conform to it (D6). **Confirmed:** “Tools”, “Output Schema”.
21. A tool that returns structured content should also return the JSON as a text block; `structuredContent` and `isError` (D7, 5.4). **Confirmed:** “Tools”, “Structured Content”, and the schema, `CallToolResult`. In the legacy revisions `structuredContent` is an object, which TR1 and TR2 guarantee.
22. A failure of a tool is a result with `isError`; an unknown tool is the protocol error `-32602` with the message `Unknown tool: <name>` (D8, `E_TOOL`). **Confirmed:** “Tools”, “Error Handling”, and the schema. For wrong arguments in `2025-06-18`, see F4.
23. An invalid cursor is `-32602` (TL1). **Confirmed:** “Pagination” (“Invalid cursors SHOULD result in an error with code -32602”).
24. The result of `initialize` and the rule for the version in it (DI2). **Confirmed:** “Lifecycle” of `2025-11-25` and of `2025-06-18`.
25. `ping` is answered with an empty result (DI3). **Confirmed:** “Ping” of `2025-11-25` and of `2025-06-18`.
26. A legacy result has no `resultType` (ER5). **Confirmed:** the schema of `2025-11-25`.
27. A batch is not served (MS1). **Confirmed:** the changelog of `2025-06-18`, which removes batching.
28. An error without `id` for a message whose `id` could not be read (A16). **Confirmed for `2026-07-28` and `2025-11-25`, not for `2025-06-18`:** F3.

How I read: each page through a fetch that returns the text of the page. The two schema pages are too long for one fetch; I read them in parts and by the names of the types, so the statements on the schema are confirmed by the excerpts of those types and not by a reading of the whole pages. Every request named a public page and nothing else.

### The seven statements that the design lists as unverified

1. `ping` and the framing of `2025-06-18` equal those of `2025-11-25`: **confirmed**; I read both pages of both revisions.
2. A legacy client accepts an error without `id`: **confirmed for the schema of `2025-11-25`, refuted for the schema of `2025-06-18`** (F3). What a real client does is untried.
3. A real host accepts the acknowledgement with an empty filter: **not verified.** The form is the one the specification defines.
4. Which era a particular host speaks: **not verified**, beyond the default of the Inspector, which I read.
5. The library `rmcp`: **confirmed in part.** It is not in `Cargo.lock`. Its page in the documentation of the crate registry, read through a fetch that summarises, lists `futures`, `tokio-util` and `tracing` among its required dependencies; none of the three is in `Cargo.lock`. That its handlers must be `Send`, and which revisions its versions speak, I could not confirm. D2 does not rest on either.
6. A blocking thread of Tokio holds a runtime at its exit: **confirmed by running** (F6).
7. The revisions `2025-03-26` and `2024-11-05`: **not read by anybody**, and not claimed. I read only that batching, which they had, went with `2025-06-18`; a client of such a revision that sends a batch gets `E_REQUEST`.

### The two choices that the notes flag

- **D17, the acknowledgement against `-32601`.** I confirm the acknowledgement. The message patterns are required of every implementation, the acknowledgement is defined as the list of what is honoured, and the Inspector documentation shows “Not acknowledged” as its view of a server that does not send one.
- **A12, the legacy revisions in `supportedVersions` and in `data.supported`.** I confirm it: the example of the specification lists a legacy revision beside the modern one. One wart stays, and A12 names it: a request that names `2025-11-25` in `_meta` gets an error whose `supported` holds the very version that was `requested`. No client of that revision writes such a request.

## The eleven points

1. **Dual-era or simpler.** Dual-era is right. The matrix has one kind of server that works with every client, and a legacy client has, in the words of the specification, “no fall-forward mechanism”. The legacy half is two methods, the plain form of two results and the cases 35 to 43; the modern half is `server/discover`, five rows of errors for `_meta`, the three additions to a result, the acknowledgement and the cases 24 to 34. Of the two single eras the legacy one is the cheaper and the safer today, because a dual-era client falls back to it; it fails every client that is modern alone, and it does not speak the current revision. The modern one alone fails the default of the reference client. The era is decided in one place (ER1), so a later decision for one era removes rows and cases and rewrites none.
2. **By hand, no dependency.** Right by the lightness budget and by “Dependencies”. What is easy to get wrong by hand has a case: a line feed inside a message (the clean check of every case), the `id` as the same value (16), the sorting of requests, notifications and answers (18 to 21), the acknowledgement as a notification and not a result (30), `resultType` also on a failed call (53, 60), the bound of a line without a buffer that grows (9, U3, R3), bytes that are not UTF-8 (8), and the text of the body put in as a JSON string and not written from the value (48, F3).
3. **The tools.** One table-driven path keeps “thin clients of one API”, and TL4 keeps “never written by hand”; R2 reads both. The nineteen tools exist from this task on, whatever 167 to 171, 303 and 304 build: those tasks add commands of the CLI or serve commands in the daemon, and none adds an entry to `COMMANDS`. A new entry is a contracts task; it is then a tool with no change here, which is what 013 asks for. Offering the tools that change something is what the concept says: “Through MCP agents read state, start workflows and write new ones themselves”, and “In the first version an agent with the member level is trusted like its user”. The caller's level bounds them, and a host treats a tool without the read-only hint as one that may destroy something. One thing to know: every answer stands twice in the line, as text and as `structuredContent`. That is the recommendation of the protocol; which of the two reaches the model is the host's choice.
4. **Errors and the stream.** Right as designed. A tool result holds the body of the daemon or one sentence of the bridge, and the sentences go through `safe_text`. Beyond what the API answer holds, two things can reach an agent: the path of the socket in the sentence of a failed connection, which is a setting of the client and not the layout of the data root, and what `serde_json` quotes of a body that does not read. No secret value has a way in: the API gives names of secrets only, and the bridge reads no file and no variable (B1). The bound of 4 194 304 bytes covers a writer that escapes every character outside ASCII, which costs at most three times the bytes.
5. **One message at a time, and the read in place.** Acceptable for a first version and rightly put to the person; F2 for what the entry leaves out. The read in place starves nothing (F6).
6. **The interface.** It follows “Commands” and “Output and log”: an arguments type, an async function, a reader and a writer that are given, typed errors without `anyhow`. It is testable in process, and the cases do exactly that.
7. **Identity and the audit record.** “Design nothing in” is right: the concept fixes the identity as “the operating system user” on the socket, and the tokens that would tell an agent apart are second wave. The bridge reads nothing of the client information, so a later answer meets no earlier meaning.
8. **The test cases.** Every statement of section 6 has a case. B1 and the header part of ID1 are held by reading only (R1, R7), and `E_INTERNAL` by U9 or R5, which is right for a row that nothing reaches. Every method is there in both eras, every tool is called (44), and every row of 5.2 is reached. Every case checks that each write is one clean line, and case 14 mixes everything. No case waits for real time, uses the network or starts a process. I checked the helpers against the harness: `Served::start` and `stop` are blocking functions that a `Steps` action can call (63), the look for a second connection is the one of case 14 of 166 (62), `jsonschema` and `clap` are dependencies of the acceptance crate already (2, 33), and a folder with a `main.rs` under `tests/acceptance/tests/` is a target without a line in a manifest. F9 lists the small gaps.
9. **Size.** One pull request. The 67 cases are mostly rows of one table each, and the code is a line reader, the sorting of a message, two forms of four answers and four results of a call.
10. **The row.** Below.
11. **The five entries for the person.** Below.

### The cases 66 and 67 against F2 of 156 and of 159

Both stand.

- Case 66 compares the answer through the bridge with the answer that the same server gives to the same request, and no state changes between the two: a start of a workflow that does not exist, a start by a reader, and two requests that do not read. It reads two codes. `forbidden` for a level that is too low and `bad_request` for a request that does not read are fixed by 013, not by the model. Point (c) reads no code. Point (d) rests on `DEFAULT_VERSION` of the stub being the version of the crate, which is also `pero_api::cli::VERSION`; I read both.
- Case 67 reads `accepted.accepted_by` and `accepted.through` of an apply. 016, B31 fixes both: “the caller as `accepted_by` (B1), `through` equal to `apply`”. The case reads no version, no message, no `workdir` and no paused state. The text `HELLO` names no working directory, no secret, no variable, no pool and no zone, so nothing of layer 2 of the stub (156, CK3 to CK5) can refuse it.
- Nothing in the cases 64 to 67 rests on the list of 159, F2: no second resume, no status after a resume or a cancel, no second start of one workflow, no parameters of a rerun.

## The row of the wiring task

Part: Assembly. Crate: `pero`, and one helper file of the acceptance harness. Depends on 153 and 166, as proposed; 166 is merged. The row, corrected by F10:

“Wires `pero mcp` into the binary, from section 5.6 of `tasks/153-mcp/spec.md`, and repeats section 7 of `tasks/166-cli-wire/spec.md`: the variant `Mcp(pero_api::mcp::McpArgs)` with the help line of 153 stands behind `prune`, behind `install` and `ui` when they are there, and in front of the hidden wrapper (AD3); its `Client` comes from the one private function of `main.rs` (CM7); `reads_config` answers for it what it answers for `run` (AD4); the arm gives the locked standard input and the locked standard output to `pero_api::mcp::mcp` and installs no signal handler; the binary writes nothing of its own to standard output; a failure is the one line of `error_line` on standard error with the code 1, the end of the input is the code 0, a wrong usage the code 2. The harness gets one helper file beside `tests/acceptance/src/piped.rs`, whose two functions give a process an empty standard input and so cannot drive the bridge: the helper starts a command that `Sandbox::command` built through `HeldChild::spawn`, writes lines to its standard input, reads lines of its standard output while it runs, closes the input, and sends the termination signal only through the sender of the harness and only while the child is held (H11, H15). The acceptance cases start the process through it: a whole conversation in each era against a served stub; the end of the input with the code 0 and nothing but protocol lines on standard output; no daemon on the socket, which is a tool result and not the end of the process; a standard output that nobody reads, with one line of input so that the bridge writes, which gives the code 1 and the one line; a termination signal while a call waits for a daemon that does not answer, which ends the process; standard output that holds protocol lines only at the log level trace; the help text; and the list of command names (166, unit case 37). Depends on 153 and 166. Not in development at the same time as another task that adds a command to `crates/pero/src/main.rs` (172, 162, the wiring of `install`), or it takes main in before its code review.”

For the row of **300**, one sentence: it keeps the `Mcp` arm as the wiring task wrote it; its change of the one client function (CM7) and of `reads_config` reaches `pero mcp` together with the other client commands; and if it lets a command end quietly on a closed pipe (166, D10), the case of the wiring task for a standard output that nobody reads changes through specification review.

For the rows of **167 to 171**: no word is needed. They need nothing from 153 and 153 needs nothing from them; the order among the six is free. Unit case U6 of 153 fails when one of them rewords the sentence of `CliError::OtherVersion`, which is the intended guard. A word belongs on the row of any later **contracts** task that adds a command: the entry is an MCP tool at once, so its request schema needs the root type `object` and a root description, and its name the characters of a tool name (cases 32 and 44 and unit case U5 of 153 run over the whole table).

## The five entries for the person

Each default is the simplest answer that does not contradict the concept, and each entry names the other answers with their price.

- **A1, both eras.** The concept names no revision. Serving both is more code than one era, and it is the only answer with which no current client fails. The entry gives the three choices and what each costs. I would add one fact to choice (c): a client that speaks both eras still works with a legacy server, so (c) fails only clients that are modern alone.
- **A3, all nineteen tools under the names of the API.** It follows two sentences of the concept and the documentation of `Command::NAME`. The entry says what bounds an agent, and that a `--read-only` option can come later without a change of anything that exists.
- **A5, no output schema.** The simplest answer, and the measured price of the other is in the entry. It also keeps the bridge free of a duty that it could not keep against a daemon of another version.
- **A6, no cancel and no time limit.** The simplest answer, and the same as for a command of the CLI. The entry is complete on cancel and on the time limit; it lacks the three consequences of F2, of which the `ping` during a long call is the one a person would want to know before deciding.
- **A11, an agent against a person in the audit record.** The default is the concept's own statement of the identity. The entry gives the three ways forward and says that nothing in 153 stands in the way of either.

## For the acceptance test author and the developer

- The seeds of the cases 64 to 67 are written as 154 to 159 describe them; the rule of `test-cases.md` stands: when the stub refuses a seed, the seed changes and the expectation does not.
- Case 63 starts and stops the server inside the actions of `Steps`, with the blocking functions of the harness; case 62 looks for a second connection as case 14 of 166 does.
- Until the designer says otherwise, a line over the bound that holds nothing but spaces is answered with `E_LONG` (F9). No acceptance case holds either answer.

## What was verified, and how

**By running.** A probe under `target/dr1-153/probe/`, built offline and locked into a build folder of its own, with Tokio 1.55.1 as the workspace pins it and the runtime built as the binary builds it (`new_current_thread`, `build_local`). A blocking thread reads a pipe that never gets a byte. Dropped, the runtime was still waiting after 3 008 ms, when the probe ended itself; ended with `shutdown_background`, it returned at once; without a blocking thread it ended in 0 ms. That is statement 6 of section 13. I ran no test of the repository and not `scripts/check.sh`: the task has no code yet.

**By reading the protocol specification.** The 28 statements above, each with its page, and the statements 1 and 2 of the design's own list.

**By reading the repository.** The concept (“Goal”, “Architecture”, “API and MCP”, “Access” with its subsections, “Secrets”, “UI”, the build plan) and `docs/later.md`; `CLAUDE.md`; `crates/pero-api/src/client.rs`, `cli/mod.rs`, `cli/text.rs`, and of the stub what the cases 64 to 67 rest on; `crates/pero-contracts/src/api/command.rs`, `codec.rs`, `error.rs` and the comments of the requests that become descriptions; `crates/pero/src/main.rs`; the specifications of 152 and of 166 (section 7), the notes for 153 in 013, 016, 030, 130 and 150, and F2 of the design reviews of 156 and of 159; the harness files `served.rs`, `within.rs`, `piped.rs` and the rules H11 and H15; the support file of the target `cli` and case 14 of the target `cli_wire`; the three manifests and the lock file; the scratch output of the design. Every sentence of `INSTRUCTIONS` is true of the merged contracts.

**By nobody.** A real agent host or the MCP Inspector against the bridge, and with it: which era a host speaks, whether it accepts the acknowledgement with an empty filter, what a client of `2025-06-18` does with an error without `id`, what a host makes of schemas with `$defs` and `dependentRequired`, and whether a host pings during a long call. The revisions `2025-03-26` and `2024-11-05`. Whether the handlers of `rmcp` must be `Send`. The size of the binary. Anything on Linux. The measurements of section 2.2 were read from the scratch of the design and not run again.

## Left on disk

Under `target/`, which git ignores; only `rm` removes them, so they stay:

- `target/dr1-153/probe/Cargo.toml`, `target/dr1-153/probe/Cargo.lock`, `target/dr1-153/probe/src/main.rs`

The build folder `target/dr1-153/build/` was cleared with `cargo clean` and is gone. The probe made one pipe in memory and no file. The scratch of the design under `target/design1-153/` was read and not changed.

## Slips and refused commands

No command was refused. Four searches named files of task folders that do not exist under the names I typed; each ended with the code 2 for those names and answered for the others, with no effect. Two pages of the protocol schema came back cut at the size limit of the fetch and were read on in parts.

## Ruling on the acceptance tests of step 2a
Ruling: changes requested

Ruled on: the tree at the commit e33d73e, with the twelve new files of `tests/acceptance/tests/mcp/` and the section “Acceptance tests” of `notes.md`. The verdict at the top of this file stands. I read all twelve files against `spec.md` and `test-cases.md`. No assertion has to go, and no test changes its meaning. The change asked is three additions in two test files, one for each of the three surviving faults, and two words of one case text. I do not need to see the result: the main session may record the freeze when the four conditions of section F hold.

### A. The assertions beyond the words of the cases

Each of the 29 entries is given by a statement of the approved specification, so a bridge that keeps the specification passes. All 29 stand.

Through `support.rs`:

1. **Exactly one `flush` behind every write. It stands, and the tests must not allow more.** B4 says “followed by one call of `flush`”, and the convention of `test-cases.md` says “followed in the list by one `flush` before the next write”. One is a number here and not a lower bound. A further call has no place in the specification either: FR7 makes every failed `flush` the end `McpError::Output`, and FR5 with 5.5 makes the end of the input `Ok(())`, so a `flush` at the end of the input that fails would have to break one of the two. Nothing needs such a call, because every message is flushed when it is written. A bridge that calls `flush` once more when the input has ended is therefore not right in everything else, and the 82 tests fail it rightly. The helper is milder than B4 in one place, and that stays: it lets a `flush` pass that stands in front of the first write, and so one lone `flush` in the cases 3, 4, 18 and 19. B4 gives that call no place either; the code reviewer reads it (the list for the board).
2. **One input for a case, and ids counted from 1.** B2 and B3, and the word “each” of the cases. Stands.
3. **“Requests” as 152 has it, a body of zero bytes counted as `{}`.** The conventions of `test-cases.md` give the helper the meaning of 152, and 152 says it in these words. Stands. What it leaves open for TC5 is closed by the first item of section D.
4. **A `Canned` without an answer answers `internal`.** The same convention of 152. Stands.
5. **Every test that serves ends with `stop()`.** It asks nothing of the bridge. Stands.
6. **`TOOLS` without `description` where the schema has none.** TL3. Stands.
7. **The unsafe characters.** The list of `support.rs` is the one of 152, section 5.4; I compared the two. Stands.

In single tests:

8. Case 9 (b) and (d), the line feeds: FR1 and FR3. Stands.
9. Case 12, the one write is clean: the convention and FR6. Stands.
10. Case 13, exactly one call of `write`: FR7 and B4. The writer of the test takes every byte or fails, so one `write_all` is one `write`. Stands.
11. Case 16, the ids as texts: MS7. Stands.
12. **Case 47, form e. It stands as a frozen test.** `META` passes ER2, ER3 has `tools/call`, TC1 to TC4 give the three answers and no request, and 5.2 gives an error one form: ER5 speaks of a result only. It is the line that F9 asked for. `test-cases.md` is not changed for it; entry 12 of the notes and this paragraph are its text.
13. Cases 26 and 28 (c), the error with `data` and `supported`: 5.2. Stands.
14. Case 32, the letters of ASCII: it is the rule of the protocol, which I read again for this ruling (revision `2025-11-25`, page “Tools”, “Tool Names”: “uppercase and lowercase ASCII letters (A-Z, a-z), digits (0-9), underscore (_), hyphen (-), and dot (.)”). It asks nothing of the bridge, because the names are those of `COMMANDS`. Stands.
15. Cases 40 and 42, answers compared whole: DI1, DI2, TL2 and 5.3 (“A result has exactly the members that its row names”). Stands.
16. Case 47 (b) and (c), the error has two members: 5.2. Stands.
17. Case 48, the whole message: 5.4 and TR5. Stands.
18. Case 51, the constant and the two lengths: they check the start of the case; the one request of `workflow_check` is TC5. Stands.
19. **Case 53, `ErrorCode::ALL.len() - 2`.** It checks the start of the case, asks nothing of the bridge and pins no number of codes. Stands.
20. Case 56, the note against `note_text`: it checks the helper. Stands.
21. Case 58, the whole message and the note against `safe_text`: 5.4, DV2 and D9. `safe_text` is merged code of 152 and not of this task. Stands.
22. Case 59, the two checks on the computed texts: the words of the case. Stands.
23. Cases 60 to 63, the result compared whole as `FAIL` of the text that was found: 5.3, 5.4, ER5 and TR4. `safe_text` works character by character, so the start of a text stays its start. Stands.
24. Case 61, the socket file is there: it checks the start of the case. Stands.
25. Case 62, the listener that does not block: the form of case 14 of 166; B6 and DV3. Stands.
26. Case 64, the seven requests of the test first: B2 and TR5. Stands.
27. Case 65, the first answer whole: TR1 and TR5. Stands.
28. Case 66, the id 2 and the entries of `content`: TR2, DV1 to DV3 and ID2. Stands.
29. Case 67, the status 200: it checks the start of the case. Stands.

The bullets “What a case leaves open”. The seeds of 64 to 67 are `ME`, `rec` and `HELLO` as the conventions of 152 write them; I compared them. Case 8 puts the byte where the case says, inside the method. Case 14 compares what the case names and no more, as the case itself asks. Case 25 gives `tools/call` its name. Case 54 asserts no requests, and the case names none. Case 55 is section B. Case 63 uses the two functions of the harness, as this review said. Each is a reading that the case allows, and none has to change.

Beyond the list of the author I found nothing that fixes what the specification leaves open. Two things of the same kind as the list, both given: case 53 asserts `structuredContent` on the expected value before it compares the message whole (the words of the case), and case 64 asserts that the name of each pair is the `NAME` of the command it is read as (it checks the table of the test).

### B. Case 55

Three. The body has three escapes, `\u001b`, `\n` and `\u202e`, and the test compares with the three real characters. “Four” is a slip of the case text and changes nothing in what is expected. The test stands as it is. The case text changes in two words (change 4 of section E).

### C. The first item of F9

A unit test for the developer, and nothing in the frozen tests. FR2 and FR3 both speak of a line over the bound that holds nothing but white space, and the specification does not say which of them decides. A frozen test would fix what the specification leaves open. The reading of F9 holds until the designer says otherwise: FR3 decides, because the size is known before the content. The developer writes that down as one more unit case, and the code reviewer reads that it is there:

- **U10.** A line of `MAX_MESSAGE_BYTES + 1` spaces and a line feed, then `req(1, "ping")`. Answers: `[err0(E_LONG), res(1, {})]`. (FR3 in front of FR2; F9 of this review.)

### D. The three surviving faults

All three go into the frozen tests now. Each is a statement of section 6 that an acceptance case reaches with the helpers that are there, the expected value is fixed by the statement, and a unit test would be written by the session whose fault it has to catch. Each addition ran as a probe of mine against the stand-in (section G): it passes without a fault, and the fault fails it.

1. **A call without arguments sends a body of zero bytes. Into the frozen tests now, as one more assertion of case 45.** TC3 makes arguments that are not there the empty object, and TC5 makes the body that object as `serde_json` writes it, which is the two bytes `{}`. The daemon reads a body without a byte as `{}` (013, `decode_request`), so the fault does no harm today; TC5 and ID1 still say what is sent. Change 1 of section E.
2. **The text of a result is the body without the white space at its ends. Into the frozen tests now, as a second form of case 48.** TR5 says byte for byte, and no body of a case begins or ends with white space. The form has white space at both ends, so that a bridge that trims one end fails too. Change 2.
3. **A status that is not 200 with a body that is an object and no error is read as a success. Into the frozen tests now, as a ninth pair of case 59.** The sentence above TR1 reads every status but 200 as an `ErrorBody`, and TR3 makes a read that fails `UNREAD`. Of the three this one matters: it shows an agent a failure of the daemon as a result with `isError` false. Change 3.

`test-cases.md` is not changed for the three; for them this section and section E are the text, and the author lists them in the notes behind entry 29.

### E. The changes asked of the acceptance test author

1. `tests/acceptance/tests/mcp/call.rs`, the test of case 45: behind `on.assert_requests(…)` and in front of `on.stop()`, assert that `on.calls()` has three entries and that the body of each is exactly the two bytes `b"{}"`. Nothing else of the test changes.
2. `tests/acceptance/tests/mcp/call.rs`, one new test behind the test of case 48, named `case_48_form_b_the_white_space_at_the_ends_of_a_body_stays_in_the_text`. A constant `ENDS` with the Rust literal `" {\"ok\":1}\n"`: one space, the object and one line feed, ten bytes. `canned` with `run_show` → 200 `ENDS`; `talk([call(1, "run_show", {})])`; one write; the text of the one entry of `content` equals `ENDS`; the whole message equals `res(1, GOOD(ENDS))`; `stop()`. The test of case 48 that is there keeps its name and every line.
3. `tests/acceptance/tests/mcp/version.rs`, the function `unreadable()`: one more pair, the status 500 and the body `{"ok":true}`, directly behind the pair of 500 and `oops`. The list then has nine pairs, and its first and its last are the two of today, so the second form of the case is unchanged. No other line of the file changes.
4. `tasks/153-mcp/test-cases.md`, the row of case 55: “all four as escapes” becomes “all three as escapes”, and “the four real characters” becomes “the three real characters”. No other line of the file changes.
5. `tasks/153-mcp/notes.md`, the section “Acceptance tests”: the counts (`call.rs` 14 tests, 93 in all), the row of case 48 in the table of tests, three entries behind entry 29 for the changes 1 to 3, each with its statement and this ruling, the three faults with the test that now fails each, what was run on the new commit, and the questions marked as answered here.

The author runs, in its scratch copy against its stand-in and on the committed files: the format check and the linter; `cargo test -p pero-acceptance --test mcp` three times and once on one thread; and the test program once with each of the three faults. The other 143 faults need no second run: an added assertion cannot let a fault through that was caught. A run on Linux is welcome when Docker answers and is no condition: the added lines hold nothing that depends on the system, and the integration step runs Linux.

### F. When the freeze may be recorded

The main session may record the freeze, without a further word of mine, when all four hold:

1. Between the commit of this ruling and the new head of the branch exactly four files differ: `tests/acceptance/tests/mcp/call.rs`, `tests/acceptance/tests/mcp/version.rs`, `tasks/153-mcp/test-cases.md` and `tasks/153-mcp/notes.md`.
2. `git diff --numstat` of that range shows no removed line for `call.rs` and for `version.rs`, and one added and one removed line for `test-cases.md`.
3. The section “Acceptance tests” of `notes.md` says of the committed files: 93 passed, three times and once on one thread; the format check and the linter clean; and each of the three faults of section D fails at least one test.
4. Against main the branch changes under `tests/acceptance/` the twelve files of `tests/mcp/` and no other.

If one of them does not hold, the tests come back to me.

### G. Whether the tests cover the cases, and what I ran

**The cover.** Yes. Every case from 1 to 67 has its tests, 92 in all (2, 16, 15, 13, 9, 13, 4, 7, 4 and 9 in the ten files), each with the input and the expectation of its case; where a test says more, it is an entry of section A. One test stands beside the list, form e of case 47. After the changes there are 93.

**By running**, on macOS. A scratch copy of the tracked tree at e33d73e under `target/dr1-153/tree/`, with the stand-in of the author copied in and the line that names its module, built offline and locked into a build folder of its own; 150 GiB were free; every run had a time limit.

- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first: 1 passed.
- `cargo test -p pero-acceptance --test mcp` on the committed files: 92 passed. So the state after the last change of `errors.rs` passes on a second build.
- The same with the three additions of section E in the copy: 93 passed.
- With the fault of the zero-byte body seeded: 92 passed and 1 failed, case 45. With the trimmed text: 92 and 1, the new form of case 48. With the status that is not 200 read as a success: 92 and 1, the first form of case 59.
- `cargo fmt --all -- --check` in the copy with the additions: clean.

The stand-in is the one of the author and shares the reading of the author; there is no second bridge to run against, because the design has a sketch of one conversation and no whole bridge (section 13 of the specification). So the run shows that the committed files pass on another build and that the three additions do what section D says, and no more. Not run: the linter, the other 143 faults, `scripts/check.sh`, anything on Linux, and the tests in the tracked tree, which cannot compile them before development.

**By reading the protocol specification.** The rule for tool names of entry 14, on the page named there.

**By reading the repository.** The twelve test files; the section “Acceptance tests” of the notes; `spec.md` and `test-cases.md` again; the conventions of `tasks/152-cli/test-cases.md` and section 5.4 of its specification; `decode_request` and `ErrorBody` of the contracts; the list of the faults of the author and the three places of the stand-in that seed the survivors.

### H. Left on disk, and slips

- `target/dr1-153/tree/`: the scratch copy, with the stand-in and my three additions in two test files. `target/dr1-153/logs/`: six logs. Both are ignored by git and only `rm` removes them, so they stay, beside the probe of the review.
- The build folder `target/dr1-153/build/` was cleared with `cargo clean` (7142 files, 1.4 GiB) and is gone. The folder `.pero` of the home folder did not exist at the start and does not exist at the end. I started no `pero` process and no container.
- `target/acc-153/` of the author was read and not changed.

No command was refused, and I know of no slip.

### For the board

- The freeze of 153 waits for one more commit of the acceptance test author, with the five changes of section E of this ruling. The main session records it when the four conditions of section F hold. The target then has 93 tests.
- For the developer: B4 is exact. One call of write_all and one call of flush for each message, and no other call on the writer, none in front of the first message and none when the input has ended. The frozen tests count the calls.
- For the developer, one more unit case beside U1 to U9, named U10: a line of MAX_MESSAGE_BYTES plus one spaces and a line feed, then a ping with the id 1. The answers are E_LONG without an id and then the result of the ping. FR3 decides for every line over the bound, also for one that holds only white space.
- For the code reviewer: U10 is among the unit tests. The code calls flush only behind a write, because the frozen tests let one flush pass that stands in front of the first write.
- For the integration tester: the frozen state of the target mcp has run on macOS only. The run of the integration step is its first on Linux. A failure there that is a fault of a test and not of the bridge goes to specification review.
- P3, for the next change of the specification of 153: FR2 and FR3 do not say which of them decides for a line over the bound that holds only white space. The design review reads it as FR3.
- P3, for the same change: form e of case 47, the second form of case 48, the ninth pair of case 59 and the check of the bodies in case 45 are in the frozen tests and in the notes and not in the list of cases.
- Left on disk by this ruling in the worktree of 153: target/dr1-153/tree and target/dr1-153/logs. Only rm removes them.
