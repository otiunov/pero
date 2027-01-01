# 153-mcp: specification

Design iteration 1. Crate: `pero-api` (the part “API, CLI, MCP” of the build plan).

## 1. Scope

The board row: the `pero mcp` bridge over standard input and output; it depends on 152 alone; the tool answer is the JSON as it is (030, design review 1); its design proposes who wires the `pero mcp` variant into the binary.

In scope:

- The module `pero_api::mcp`: the `clap` arguments type of `pero mcp` and the async function that runs the bridge with the reader, the writer and the `Client` it is given.
- The protocol: the Model Context Protocol over standard input and output, in the revision `2026-07-28` and, for clients that open with `initialize`, in the revisions `2025-11-25` and `2025-06-18`.
- One tool for every command of `pero_contracts::api::COMMANDS`, nineteen today, through one code path that names no command.
- What a failure of the daemon, of the socket, of the input and of the output becomes.
- The row of the task that wires the command into the binary (section 11).

Out of scope:

- The `pero` binary. This task does not touch `crates/pero`: the variant, the help line, the exit codes of the process and the cases that start a process are the wiring task of section 11 (`CLAUDE.md`, “Roles and the loop”: “Work inside the crate your task owns”; 160, D1 took the same decision for `pero ui`).
- Every feature outside the first version: MCP over the network port, tokens, the runner level and the draft level, `advise`, the chat in the dashboard, the workflow editor (`CLAUDE.md`, “Scope”). Section 12 says why nothing here stands in their way.
- Resources, prompts, completion, logging, sampling, elicitation, roots and tasks of the protocol. The bridge has tools only.
- A change of a contract. None is needed (section 12, “Contracts”).
- The CLI commands of 167 to 171.

## 2. What exists, and what was read

### 2.1 In the repository

- `pero_api::client::Client` (020, 150, 152): `new(socket)`, `post(target, body) -> Result<(u16, Vec<u8>), ClientError>` with one connection per call, and `daemon_version() -> Option<String>`. `ClientError::Connect` reads `cannot connect to the daemon on the socket <path>` and `ClientError::Transport` reads `the daemon on the socket <path> did not answer the request <target>`; each keeps its cause as a source.
- `pero_contracts::api`: `COMMANDS: &[CommandInfo]`, `CommandInfo { name, read_only, level, request_schema: fn() -> Schema, response_schema: fn() -> Schema }`, `command(name)`, `command_path(name)` (`/v1/<name>`), `MAX_REQUEST_BYTES` (1 048 576), `ErrorBody`, `ErrorCode` with eleven codes, and `ResponseError::Malformed { command, status, source }`, whose text is `the answer of <command> with the status <status> is not valid: <source>`. `Command::NAME` is documented as “the last part of its path and the name of its MCP tool”.
- `pero_api::cli` (152): `VERSION`, `safe_text`, and the rule V2 to V4 for a daemon of another version, with the sentence `the daemon has the version <daemon> and this pero has the version <client>, so the daemon has to be restarted`.
- What earlier specifications handed to this task is listed in section 12, each with what this design does with it.

### 2.2 Measured for this design

A scratch program under `target/design1-153/` (not committed; `notes.md` has the numbers) showed, with the contracts as merged:

- Every one of the nineteen request schemas has the root `type` `object`, a root `description`, `"additionalProperties": false` and the dialect `https://json-schema.org/draft/2020-12/schema`. Every one of the nineteen answer schemas has the root `type` `object`.
- The answer of `tools/list` as this specification has it is one line of 17 806 bytes. With the answer schemas added as `outputSchema` it is 112 335 bytes.
- The interface of section 5.1 compiles and runs on one thread: an async function that reads a `&mut dyn BufRead` in place, writes a `&mut dyn Write` and awaits `Client::post`. `clap` accepts an arguments type without a field: no argument parses, an extra argument has the exit code 2, `--help` the exit code 0.

### 2.3 The protocol

The published specification at `modelcontextprotocol.io` was read on 2027-01-01. Section 13 lists page by page what was read and names every statement that rests on something else. In short:

- The current revision is `2026-07-28`. It has no handshake: every request carries its protocol version and the capabilities of the client in `params._meta`; a server must implement `server/discover`; every result carries `resultType`; the methods `initialize`, `notifications/initialized` and `ping` are gone. The specification calls it *modern*.
- The revisions up to `2025-11-25` open with an `initialize` request. The specification calls them *legacy*, and a server that speaks both *dual-era*: “A request carrying modern per-request `_meta` is served statelessly according to this revision. An `initialize` request selects legacy semantics.” Its compatibility matrix has a dual-era server working with every client, a modern server failing every legacy client, and a legacy server failing every modern client.
- The reference client of the protocol, the MCP Inspector, opens with `initialize` by default (“`legacy`: The default. Plain `initialize`, no probing at all”).
- On standard input and output a message is one line of JSON: “Messages are delimited by newlines, and MUST NOT contain embedded newlines”, and “The server MUST NOT write anything to its `stdout` that is not a valid MCP message”.

## 3. Decisions

Each names what it follows from. A decision that the concept does not cover is an assumption, repeated in section 12 and in `docs/open-questions.md`, section `153-mcp`.

- **D1. The bridge is dual-era.** It serves a request that carries the modern `_meta` by the revision `2026-07-28`, and a request that does not by the legacy revisions `2025-11-25` and `2025-06-18`. Reason: the task asks for “the smallest server that a current MCP client can use”, and the published matrix has exactly one kind of server that every current client can use. The legacy half costs two methods (`initialize`, `ping`) and the plain form of the results of `tools/list` and of `tools/call`, without `resultType`, `_meta` and the caching hints. Assumption A1, and a question for the person.
- **D2. JSON-RPC by hand with `serde_json`; no MCP library.** The protocol surface is six methods and one line format. A library is weighed in section 8. `CLAUDE.md`, “Lightness budget” (“a new dependency only when it clearly earns its place”) and “Async runtime” (no `Send` bound asked).
- **D3. The bridge keeps no state between messages.** The era is read from each request. A legacy request is served whether or not an `initialize` came before it. Reason: the modern revision demands it (“Servers MUST NOT rely on prior requests over the same connection to establish context”), and for the legacy revisions the order of the handshake is a duty of the client that a server need not police. It also leaves nothing to test in sequences. Assumption A2.
- **D4. One tool for every entry of `COMMANDS`, through a table.** The name is the name of the command, the description is the root `description` of its request schema, and the input schema is the request schema as `schemars` generated it. No command is named in the code of the bridge, so a command that a later task adds to the table is a tool without a change here. 013 (“one MCP tool per entry of `COMMANDS`: the name, the root `description` of the request schema as the description of the tool, and the request schema as its input schema”); `CLAUDE.md`, “JSON Schema” (“generated from the contract types with `schemars` and are never written by hand”); the concept, “Access” (“Through MCP agents read state, start workflows and write new ones themselves”) and “Authentication and authorization providers” (“a member, a person or an agent, changes and runs workflows in its space without approval”), which settle that the tools that change something are offered. Assumption A3 for the person.
- **D5. A tool is marked read-only exactly when `read_only` is true; no other hint is given.** 016 (“A tool is marked as read-only exactly when `read_only` is true, so `workflow_check` is not”). The contracts hold no other property of a command, and a hint written by hand would be a second table. A client therefore treats every tool that is not read-only as one that may destroy something, which is the default of the protocol. Assumption A4.
- **D6. No output schema.** A tool has no `outputSchema`. It would multiply the list by six in the context of every agent (2.2), and the protocol then obliges the server: “Servers MUST provide structured results that conform to this schema”, which the bridge cannot promise for a daemon of another version. 021 left the choice to this task. Assumption A5 for the person.
- **D7. The answer of a tool is the answer of the daemon as it is.** The text block is the body of the HTTP answer byte for byte, and `structuredContent` is the JSON value of that body. Nothing is added, removed or renamed: an entry without `file` has no such member (030; 030 design review 1: “MCP (153) passes the JSON on”; 221: a path “as a JSON string in the structured answer”, never inside a sentence). The bridge does not read the answer as its contract type: a daemon of another build is told apart by DV1 to DV3 and not by a schema.
- **D8. Every failure of a call is a tool result with `isError` true, never a JSON-RPC error.** An error of the API of any code is passed on as it is, so the agent sees `code` and `message`. The protocol: “Any errors that originate from the tool SHOULD be reported inside the result object, with `isError` set to true, not as an MCP protocol-level error response”, with “API failures, input validation errors, business logic errors” as its examples. A JSON-RPC error is kept for what is wrong with the message itself: an unknown tool, arguments that are no object.
- **D9. A sentence that the bridge writes itself goes through `safe_text`.** The text of a tool result is either the body of the daemon, untouched, or one sentence of the bridge; such a sentence can hold a text of the daemon (its version, a member name that `serde_json` quotes), so it is escaped as the error line of the binary is (166, EL; 221; 152, 5.4).
- **D10. The rule of 152 for a daemon of another version, as it is.** After an answer that does not read, or an error with the code `unknown_command` or `bad_request`, the bridge asks `Client::daemon_version` once and, when the version differs, says so with the sentence of the CLI (152, V2 to V4 and its note for 153).
- **D11. A log is followed by calling again.** The tool `run_log` answers once; the agent calls it again with `after` set to the `next` of the answer before, which the description of that member already says. The bridge never polls and never sleeps, so it needs no clock. The concept, “Investigation commands”: “A request returns the lines after a given position. A client polls every one or two seconds; there is no streaming connection.”
- **D12. One message at a time.** The bridge reads a line, answers it, and reads the next. It has no thread, no task and no timer. What follows: a `notifications/cancelled` is read only after the answer of the call it names is written, and the end of the input is seen only between two messages. Both are within the protocol: a server may ignore a cancellation when “processing has already completed” or “the request cannot be cancelled”, and no command of the API can be taken back once the daemon has it. No command of the API waits for a run (013, of a start: “the answer comes at once; the command does not wait for the run to finish”); a check, an apply and a reload answer when the daemon has done its own work, which no client can shorten. Assumption A6 for the person.
- **D13. The input is read in place, on the thread of the runtime.** `CLAUDE.md`, “Async runtime” sends “work that blocks for long” to `spawn_blocking`, so that it does not hold up other tasks; the process of `pero mcp` has no other task, and a blocking thread cannot be ended, so a runtime that waits for one would hold the process at its exit. Assumption A7.
- **D14. The bridge asks nothing of the daemon until a tool is called.** `server/discover`, `initialize` and `tools/list` are answered from the binary. An agent host can start the bridge while the daemon is down; a call then fails as a tool error, and the next call works once the daemon is up, because every call opens its own connection (150, N1). The bridge ends only with its input or with a failure of its input or output. Assumption A8.
- **D15. The arguments of a call are not checked by the bridge.** The daemon reads them and answers `bad_request`, which is a tool error (D8). The one bound the bridge keeps is the size: arguments that are larger than a request of the API may be are not sent. 013, S3 (`MAX_REQUEST_BYTES`).
- **D16. A message has at most `4 * MAX_REQUEST_BYTES` bytes.** The bound keeps the memory of the bridge finite against a line without an end. It is four times the largest body that the API takes, because a JSON text can be written with escapes that a body does not need. Assumption A9.
- **D17. `subscriptions/listen` is acknowledged with an empty filter.** The modern revision says “All implementations MUST support the base protocol, versioning, and the message patterns” and does not say what a server does that has nothing to notify. The acknowledgement with no notification type is the defined way to say “none of these” (“Notification types the server does not support are omitted”). Assumption A10.
- **D18. The command has no option.** The socket comes from the client settings of the binary, as for every client command (166, CM7). `CLAUDE.md`, “Commands”.
- **D19. The bridge writes no log record.** Standard error of `pero mcp` then holds nothing but the one error line of the binary when the command fails (152, G1; 130, its note for the clients).

## 4. The conversation in one picture

```
agent host                      pero mcp (this task)                 daemon
   |  one JSON object per line        |                                  |
   |--------------------------------->|  server/discover, initialize,    |
   |<---------------------------------|  ping, tools/list: answered      |
   |                                  |  from the binary                 |
   |  tools/call run_start {...}      |                                  |
   |--------------------------------->|  POST /v1/run_start {...}        |
   |                                  |--------------------------------->|
   |                                  |<---------------------------------|
   |<---------------------------------|  the body, as it is              |
   |  end of input                    |                                  |
   |--------------------------------->|  Ok(())                          |
```

## 5. Interface

### 5.1 The module `pero_api::mcp`

```rust
/// The arguments of `pero mcp`: none.
#[derive(Debug, Clone, clap::Args)]
pub struct McpArgs {}

/// The revision that a request with the modern `_meta` is served by.
pub const MODERN_VERSION: &str = "2026-07-28";

/// The revisions that an `initialize` request is answered with, the newest first.
pub const LEGACY_VERSIONS: [&str; 2] = ["2025-11-25", "2025-06-18"];

/// Every revision of the two lists, the newest first.
pub const SUPPORTED_VERSIONS: [&str; 3] = ["2026-07-28", "2025-11-25", "2025-06-18"];

/// The most bytes of one message, without its line feed: 4 194 304.
pub const MAX_MESSAGE_BYTES: usize = 4 * pero_contracts::api::MAX_REQUEST_BYTES;

/// How long a client may keep an answer of `server/discover` and of `tools/list`, in
/// milliseconds.
pub const CACHE_TTL_MS: u64 = 300_000;

/// The name that the server gives itself.
pub const SERVER_NAME: &str = "pero";

/// The most characters of a tool name and of a protocol version that an error shows.
pub const SHOWN_CHARS: usize = 128;

/// What the server tells an agent about itself (section 5.3).
pub const INSTRUCTIONS: &str = "…";

/// Why the bridge ended before its input did.
#[derive(Debug, thiserror::Error)]
pub enum McpError {
    /// The input could not be read.
    #[error("cannot read the input")]
    Input(#[source] std::io::Error),

    /// A message could not be written.
    #[error("cannot write the output")]
    Output(#[source] std::io::Error),
}

/// Runs the bridge until `input` ends.
pub async fn mcp(
    args: McpArgs,
    client: &Client,
    input: &mut dyn std::io::BufRead,
    out: &mut dyn std::io::Write,
) -> Result<(), McpError>;
```

`Client` is `pero_api::client::Client`. `McpArgs` is not `#[non_exhaustive]`: a test builds it as the literal `McpArgs {}`. The future of `mcp` is not `Send`, and nothing asks it to be. No other item of the module is public. Nothing of `client.rs`, of `cli/`, of `server/` or of `stub/` changes.

`VERSION` below is `pero_api::cli::VERSION`. `S(text)` is `pero_api::cli::safe_text(text)`. `L(e)` is the text of an error followed, for every source in turn, by `: ` and its text (152, 5.2).

### 5.2 Messages

A message that the bridge writes is one of three forms. The order of the members of an object is not part of this interface, and a test compares messages as JSON values.

- A *result*: `{"jsonrpc":"2.0","id":<id>,"result":<object>}`.
- An *error*: `{"jsonrpc":"2.0","id":<id>,"error":{"code":<integer>,"message":"<text>"}}`. The member `id` is left out when the message that is answered gave no usable one. `error` has a third member `data` only in the row of `-32022`.
- The *acknowledgement* of DI4.

The errors, whole:

| Name | Code | Message |
| --- | --- | --- |
| `E_PARSE` | `-32700` | `Parse error` |
| `E_LONG` | `-32600` | `Invalid Request: the message has more than 4194304 bytes` |
| `E_REQUEST` | `-32600` | `Invalid Request` |
| `E_METHOD` | `-32601` | `Method not found` |
| `E_PARAMS` | `-32602` | `Invalid params: params must be an object` |
| `E_META` | `-32602` | `Invalid params: _meta must be an object` |
| `E_VERSION_TYPE` | `-32602` | `Invalid params: the protocol version must be a string` |
| `E_VERSION_MISSING` | `-32602` | `Invalid params: the protocol version is missing` |
| `E_CAPABILITIES` | `-32602` | `Invalid params: the client capabilities must be an object` |
| `E_CURSOR` | `-32602` | `Invalid params: the cursor is not one of this server` |
| `E_NAME` | `-32602` | `Invalid params: the name of the tool must be a string` |
| `E_ARGUMENTS` | `-32602` | `Invalid params: arguments must be an object` |
| `E_TOOL` | `-32602` | `Unknown tool: <name>` |
| `E_UNSUPPORTED` | `-32022` | `Unsupported protocol version` |
| `E_INTERNAL` | `-32603` | `Internal error` |

In `E_TOOL`, `<name>` is the first `SHOWN_CHARS` characters (`char`) of the name that was asked for. `E_UNSUPPORTED` has `"data":{"supported":["2026-07-28","2025-11-25","2025-06-18"],"requested":"<version>"}`, where `<version>` is the first `SHOWN_CHARS` characters of the version that was asked for. No other code is ever written.

### 5.3 The answers of the methods

`INFO` is `{"name":"pero","version":"<VERSION>"}`. `CAPABILITIES` is `{"tools":{}}`. For an object `x`, `M(x)` is `x` with two more members: `"resultType":"complete"` and `"_meta":{"io.modelcontextprotocol/serverInfo":INFO}`.

`INSTRUCTIONS` is this text, on one line, without a line feed:

```
Pero runs workflows: YAML files whose steps are shell commands. Every tool is one command of the API of the local Pero daemon, and the daemon sees you as the operating system user that started this server. Call daemon_status first: it lists the spaces you may use, your level in each and how each is managed. workflow_apply and workflow_delete work only in a space that is managed through the API. Before you change a workflow, read it with workflow_show and send summary.accepted.version as base_version of workflow_apply, so that a change of somebody else is not overwritten unseen. A command that fails is a tool result with isError true that holds the answer of the daemon, an object with error.code and error.message; when no answer could be read, it holds one sentence that says why.
```

| Method | Era | Result |
| --- | --- | --- |
| `server/discover` | modern | `M({"supportedVersions":["2026-07-28","2025-11-25","2025-06-18"],"capabilities":CAPABILITIES,"instructions":INSTRUCTIONS,"ttlMs":300000,"cacheScope":"public"})` |
| `initialize` | legacy | `{"protocolVersion":"<negotiated>","capabilities":CAPABILITIES,"serverInfo":INFO,"instructions":INSTRUCTIONS}` |
| `ping` | legacy | `{}` |
| `tools/list` | modern | `M({"tools":TOOLS,"ttlMs":300000,"cacheScope":"public"})` |
| `tools/list` | legacy | `{"tools":TOOLS}` |
| `tools/call` | modern | `M(r)` for the tool result `r` of 5.4 |
| `tools/call` | legacy | `r` |
| `subscriptions/listen` | modern | no result: the acknowledgement of DI4 |

A result has exactly the members that its row names.

### 5.4 A tool, and the result of a call

`TOOLS` is a list with one object for every entry `info` of `COMMANDS`, in the order of the table. With `schema` for the JSON value of `(info.request_schema)()`:

```json
{
  "name": "<info.name>",
  "description": "<the member description of schema>",
  "inputSchema": <schema>,
  "annotations": { "readOnlyHint": <info.read_only> }
}
```

A tool result is one of these four objects. `body` is the body of the answer of the daemon as a text, and `value` is the JSON value that `serde_json` reads from it.

| Name | Object |
| --- | --- |
| `GOOD(body)` | `{"content":[{"type":"text","text":body}],"structuredContent":value,"isError":false}` |
| `BAD(body)` | `{"content":[{"type":"text","text":body}],"structuredContent":value,"isError":true}` |
| `FAIL(sentence)` | `{"content":[{"type":"text","text":S(sentence)}],"isError":true}` |
| with the note of DV2 | the object of `BAD` or of `FAIL` with a second entry in `content`: `{"type":"text","text":S(NOTE)}` |

`NOTE` is `the daemon has the version <daemon> and this pero has the version <VERSION>, so the daemon has to be restarted`.

The three sentences of `FAIL`:

- `UNREAD(name, status, reason)`: `the answer of <name> with the status <status> is not valid: <reason>`. It is the text of `ResponseError::Malformed { command: name, status, source }`, where the text of `source` is `<reason>`.
- `NONE(e)`: `L(e)` of the `ClientError` that `Client::post` returned.
- `LARGE(name, n)`: `the request of <name> has <n> bytes, more than the 1048576 that a request may have`. It is the sentence of `pero_contracts::api::decode_request` for such a body (013).

### 5.5 The exit of the command

`mcp` returns `Ok(())` when the input has ended, `McpError::Input` when the input could not be read, and `McpError::Output` when a message could not be written. It has no other end: it does not end because the daemon is not there, because a message is wrong, or after a time.

### 5.6 What the wiring task and 300 call

The variant of `Commands` in `crates/pero/src/main.rs`, with the line of the help:

```rust
/// Serves the commands of the daemon to an agent as MCP tools, over standard input and output.
Mcp(pero_api::mcp::McpArgs),
```

The arm:

```rust
Commands::Mcp(args) => {
    let client = client(&env)?;                 // the one private function of main.rs (166, CM7)
    let mut input = std::io::stdin().lock();
    let mut out = std::io::stdout().lock();
    pero_api::mcp::mcp(args, &client, &mut input, &mut out).await?;
}
```

What section 7 of `tasks/166-cli-wire/spec.md` asks of it: the variant stands behind `prune`, behind `install` and `ui` when they are there, and in front of the hidden wrapper (AD3); `reads_config` answers for it what it answers for `Run` (AD4); the binary writes nothing of its own to standard output, before, between or after the messages; a failure is the one line of `error_line` on standard error, `pero: ` and `S(L(e))`, with the code 1; the end of the input is the code 0; a wrong usage is the code 2. The arm installs no signal handler: a termination signal ends the process by the default action of the system, and a call that the daemon has already taken is not undone. Rust ignores the signal of a closed pipe, so a host that closes the standard output of the bridge gives `McpError::Output` and the code 1.

## 6. Behaviour

“The daemon” is whatever answers on the socket of the client. A *request to the daemon* is one call of `Client::post` or of `Client::daemon_version`.

### Arguments

- AR1. `McpArgs` has no argument and no option. Any argument is a wrong usage: an error of `clap` whose `exit_code()` is 2 and which is meant for standard error. `--help` is an error of `clap` whose `exit_code()` is 0.

### The bridge as a whole

- B1. `mcp` works through `client`, `input` and `out` only. It reads no file, no environment variable and no clock, starts no process, no thread and no task, installs no signal handler and writes no log record.
- B2. It keeps nothing from one message to the next: what a message is answered with depends on that message and on what the daemon answers to it.
- B3. It handles one message at a time, in the order of the input. From the moment it has taken the line feed that ends a message from `input`, or has met the end of the input behind a message without one, until what the message is answered with is written and flushed, it calls no method of `input`.
- B4. Everything it writes to `out` is one message: a JSON object in UTF-8 on one line, written with one call of `write_all` that holds the object and the one line feed that ends it, and followed by one call of `flush`. The line holds no other line feed and no carriage return. It writes nothing else: no banner, no log, no empty line.
- B5. A message it writes is a result, an error or the acknowledgement of DI4. It never writes a request, and never another notification.
- B6. The requests to the daemon are those of TC5 and DV1. No other message opens a connection, no request is sent twice, and nothing waits for a time.
- B7. When the bridge cannot write an answer of its own as JSON, the request is answered with `E_INTERNAL`. Nothing in this specification makes that happen.

### Lines

- FR1. A message is the bytes of `input` up to the next line feed, without it. Bytes after the last line feed, when there are any, are a message as well.
- FR2. A message without a byte, or with nothing but spaces, tabs and carriage returns, is skipped: nothing is written.
- FR3. A message of more than `MAX_MESSAGE_BYTES` bytes is answered with `E_LONG` without `id`, and the bridge goes on with the message behind its line feed. Of such a message the bridge never holds more than `MAX_MESSAGE_BYTES` bytes beside the buffer of `input`. A message of exactly `MAX_MESSAGE_BYTES` bytes is handled as any other.
- FR4. A message that `serde_json` does not read as one JSON value, a message that is not UTF-8 among them, is answered with `E_PARSE` without `id`.
- FR5. The end of the input ends the bridge with `Ok(())`, after the last message was answered.
- FR6. An error of `input` ends the bridge with `McpError::Input` and that error, except that a read that was interrupted (`ErrorKind::Interrupted`) is made again. What was written stays written.
- FR7. A failure of `write_all` or of `flush` ends the bridge with `McpError::Output` and that error, at once: nothing more is read, written or sent.

### The shape of a message

A message that is JSON is sorted by MS1 and MS3 to MS6, and the first of them that applies decides.

- MS1. A JSON value that is no object is answered with `E_REQUEST` without `id`. A list is no object: a batch is not served.
- MS2. The `id` of an object is *usable* when it is a string or a number. Every other value, `null` among them, is not.
- MS3. An object without a member `method` that has a member `result` or `error` is an answer of the client. Nothing is written for it, whatever its `id` is.
- MS4. An object with a member `method` that is a string and without a member `id` is a notification. Nothing is written for it and nothing is sent to the daemon, whatever its method and its other members are: a `tools/call` without `id` calls no tool.
- MS5. An object with a member `method` that is a string and with a usable `id` is a request. When its member `jsonrpc` is not the string `2.0`, it is answered with `E_REQUEST` and its `id`.
- MS6. Every other object is answered with `E_REQUEST`: with its `id` when that is usable, and without `id` otherwise. That is an object with an `id` that is not usable, one whose `method` is no string, and one that has none of `method`, `result` and `error`.
- MS7. An answer to a request carries the `id` of the request as the same JSON value: a string stays a string, and a number stays a number of the same value.
- MS8. For the four members `params`, `params._meta`, `params.cursor` and `params.arguments`, the value `null` counts as a member that is not there.
- MS9. A request whose `params` is there and is no object is answered with `E_PARAMS`. A request whose `params._meta` is there and is no object is answered with `E_META`. Both come before every statement below.
- MS10. No other member of a request is read: the information about the client, a log level, a progress token, the capabilities and the client information of `initialize`, and everything the bridge does not know are ignored and are no error.

### The two eras

- ER1. A request is *modern* when `params._meta` has a member `io.modelcontextprotocol/protocolVersion`, whatever its value. Every other request is *legacy*.
- ER2. Of a modern request three things are checked before its method is looked at, in this order. The version is no string: `E_VERSION_TYPE`. The version is not `2026-07-28`: `E_UNSUPPORTED`. The member `io.modelcontextprotocol/clientCapabilities` of `_meta` is not there or is no object: `E_CAPABILITIES`.
- ER3. The methods of a modern request are `server/discover`, `tools/list`, `tools/call` and `subscriptions/listen`. Any other method, `initialize` and `ping` among them, is answered with `E_METHOD`.
- ER4. The methods of a legacy request are `initialize`, `ping`, `tools/list` and `tools/call`. `server/discover` and `subscriptions/listen` are answered with `E_VERSION_MISSING`. Any other method is answered with `E_METHOD`.
- ER5. The result of a modern request is `M` of the object of its method; the result of a legacy request is the object itself, without `resultType` and without `_meta` (5.3).

### Discovery, the handshake and the rest

- DI1. `server/discover` is answered with the result of 5.3.
- DI2. `initialize`: when `params.protocolVersion` is no string, also when it is not there, the answer is `E_VERSION_TYPE`. Otherwise the result of 5.3, where `<negotiated>` is the version that was asked for when it is one of `LEGACY_VERSIONS`, and `2025-11-25` for every other text.
- DI3. `ping` is answered with the empty object.
- DI4. `subscriptions/listen` is answered with one message and never with a result: `{"jsonrpc":"2.0","method":"notifications/subscriptions/acknowledged","params":{"_meta":{"io.modelcontextprotocol/subscriptionId":<id>},"notifications":{}}}`, with the `id` of the request. The filter of the request is not read.

### The list of tools

- TL1. A `tools/list` whose `params.cursor` is there is answered with `E_CURSOR`.
- TL2. Otherwise it is answered with the result of 5.3. The result has no `nextCursor`.
- TL3. `TOOLS` has one tool for every entry of `COMMANDS`, in that order, and each tool has exactly the four members of 5.4; a tool whose request schema has no root `description` that is a string has no member `description`.
- TL4. `inputSchema` is the JSON value of the request schema as `schemars` gives it, unchanged: no member is added, removed or rewritten.
- TL5. `annotations` is the object with the one member `readOnlyHint`, which is `read_only` of the entry.
- TL6. The list does not depend on the caller, on the daemon or on an earlier message, and answering it sends nothing to the daemon.

### The call of a tool

- TC1. `params.name` is no string, or is not there: `E_NAME`.
- TC2. `params.name` is not the `name` of an entry of `COMMANDS`, compared exactly: `E_TOOL`.
- TC3. `params.arguments` is there and is no object: `E_ARGUMENTS`. Arguments that are not there are the empty object.
- TC4. The three are checked in this order, and a call that fails one of them sends nothing to the daemon.
- TC5. The body of the call is the arguments as `serde_json` writes the object, without spaces. When it has more than `MAX_REQUEST_BYTES` bytes, nothing is sent and the tool result is `FAIL(LARGE(name, n))` with its number of bytes `n`. Otherwise the bridge sends one request, `Client::post(command_path(name), body)`. It reads the arguments no further: it does not compare them with the schema.
- TC6. Once a call has passed TC1 to TC3 it is answered with a result, whatever happens after: `GOOD`, `BAD` or `FAIL`, as TR1 to TR4 say, in the form of its era (ER5). The bridge then goes on with the next message.

### The result of a call

The body of an answer is read with `serde_json::from_slice`: as a `serde_json::Map<String, serde_json::Value>` when the status is 200, and as an `ErrorBody` when it is any other.

- TR1. The status is 200 and the read gives an object: `GOOD(body)`.
- TR2. The status is not 200 and the read gives an `ErrorBody`: `BAD(body)`. The status is not compared with the code (013, `decode_response`).
- TR3. The read fails: `FAIL(UNREAD(name, status, reason))`, where `reason` is the text of the error of that read.
- TR4. No answer, which is an `Err(e)` of `Client::post`: `FAIL(NONE(e))`.
- TR5. In `GOOD` and in `BAD` the text is the body byte for byte, and `structuredContent` is what `serde_json` reads from it. The bridge adds no member to it, removes none and puts no `null` where the daemon wrote no member.

### The version of the daemon

- DV1. After TR3, and after TR2 when the code of the error is `unknown_command` or `bad_request`, the bridge calls `Client::daemon_version` once.
- DV2. When that call returns a version that is not equal to `VERSION`, as texts, the result gets the second entry of 5.4 with `NOTE`.
- DV3. In every other case the result is as without the call. The call is not made after TR1, after TR4, after an error of another code or for `LARGE`, and never twice for one call of a tool.

### Identity

- ID1. A request to the daemon holds nothing that the bridge adds: the body is the arguments, and the bridge sends no member and no header that names the agent, the agent host or the protocol. The daemon therefore sees a call through the bridge as it sees the same call of the CLI: as the operating system user of the process that connected (the concept, “Access to spaces”: “Over the Unix socket it is the operating system user”).
- ID2. The list of tools is not cut to the level of the caller. A tool that the caller may not use is answered by the daemon with `forbidden`, which is `BAD` (TR2).

## 7. Examples

Every block is one line of input (`>`) or of output (`<`), wrapped here for reading.

A host of the modern revision:

```
> {"jsonrpc":"2.0","id":1,"method":"server/discover","params":{"_meta":{
    "io.modelcontextprotocol/protocolVersion":"2026-07-28",
    "io.modelcontextprotocol/clientCapabilities":{}}}}
< {"jsonrpc":"2.0","id":1,"result":{"resultType":"complete",
    "supportedVersions":["2026-07-28","2025-11-25","2025-06-18"],
    "capabilities":{"tools":{}},"instructions":"Pero runs workflows: ...",
    "ttlMs":300000,"cacheScope":"public",
    "_meta":{"io.modelcontextprotocol/serverInfo":{"name":"pero","version":"0.1.0"}}}}
```

A host that opens with `initialize`, and a call that the daemon refuses:

```
> {"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25",
    "capabilities":{},"clientInfo":{"name":"host","version":"1"}}}
< {"jsonrpc":"2.0","id":1,"result":{"protocolVersion":"2025-11-25","capabilities":{"tools":{}},
    "serverInfo":{"name":"pero","version":"0.1.0"},"instructions":"Pero runs workflows: ..."}}
> {"jsonrpc":"2.0","method":"notifications/initialized"}
> {"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"run_start",
    "arguments":{"space":"team","workflow":"ghost"}}}
< {"jsonrpc":"2.0","id":2,"result":{"content":[{"type":"text",
    "text":"{\"error\":{\"code\":\"not_found\",\"message\":\"...\"}}"}],
    "structuredContent":{"error":{"code":"not_found","message":"..."}},"isError":true}}
```

No daemon on the socket:

```
> {"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"daemon_status"}}
< {"jsonrpc":"2.0","id":3,"result":{"content":[{"type":"text",
    "text":"cannot connect to the daemon on the socket /run/pero/pero.sock: No such file or directory (os error 2)"}],
    "isError":true}}
```

## 8. Dependencies

No new dependency, and no new line in `crates/pero-api/Cargo.toml`: `serde_json`, `clap`, `thiserror` and `pero-contracts` are listed there. A `schemars::Schema` is written with `serde_json` through the type that `pero-contracts` returns, so `schemars` is not named. No feature of Tokio is added.

The library that was weighed: `rmcp`, the Rust SDK of the protocol. It is not in the list of the workspace and not in `Cargo.lock`. It was not fetched and not tried (the rule for this session: a crate that is not in the local registry is not fetched by a roundabout way), so what follows rests on memory and on nothing read: it brings a transport layer, a service trait, and crates for async streams and tracing beside Tokio and `serde`; its handlers are asked to be `Send`, which `CLAUDE.md`, “Async runtime” rules out for an interface; and which revision of the protocol a given version of it speaks is not known here. Against that: what the bridge needs of the protocol is six methods, one line format and fifteen error texts, which is less code than the adapter between a library and `Client` would be, and a library would decide the two eras, the statelessness and the write discipline of B4 for us. The lightness budget is the first criterion, and it decides for the code by hand.

The size of the binary was not measured. No crate is added to it; the code of the module is the only growth.

## 9. Files this task may touch

- `crates/pero-api/src/mcp.rs`, and private modules in `crates/pero-api/src/mcp/`: new.
- `crates/pero-api/src/lib.rs`: the line `pub mod mcp;` and the sentence of the module documentation that names it.
- `crates/pero-api/src/tests.rs`: the one line that declares the new test module, and the sentence of its documentation that names it. `crates/pero-api/src/tests/mcp.rs`: new.
- `tests/acceptance/tests/mcp/`: the new target of the acceptance test author. It needs no new dependency of the acceptance crate and no file in `tests/acceptance/src/`.
- `tasks/153-mcp/`, and the section `153-mcp` of `docs/open-questions.md`.

Not touched: `crates/pero/`, `crates/pero-contracts/`, `crates/pero-api/src/cli/`, `crates/pero-api/src/client.rs`, `crates/pero-api/src/server/`, `crates/pero-api/src/stub/`, `crates/pero-api/Cargo.toml`, `Cargo.toml`, `Cargo.lock`, `scripts/`, every existing target under `tests/acceptance/tests/`.

No frozen test of an earlier task changes its meaning.

## 10. Size

One pull request. The tools do not make it larger: D4 is one code path for nineteen commands, so a split by kind of tool would split nothing. What there is to read is the line reader, the sorting of a message, the two forms of four answers, and the four results of a call; the acceptance target is of the size of the one of 152.

## 11. Split, and the rows for the board

No split of this task. One task beside it, which is not a part of it, as 162 stands beside 160. The id is a placeholder; the row goes on the board on the word of the design reviewer.

**1NN-mcp-wire** (crate `pero`):

> Wires `pero mcp` into the binary, from section 5.6 of `tasks/153-mcp/spec.md`, and repeats section 7 of `tasks/166-cli-wire/spec.md`: the variant `Mcp(pero_api::mcp::McpArgs)` with the help line of 153 stands behind `prune`, behind `install` and `ui` when they are there, and in front of the hidden wrapper (AD3); its `Client` comes from the one private function of `main.rs` (CM7); `reads_config` answers what `run` answers; the arm gives the locked standard input and the locked standard output to `pero_api::mcp::mcp` and installs no signal handler; the binary writes nothing of its own to standard output; a failure is the one line of `error_line` on standard error with the code 1, the end of the input is the code 0, a wrong usage the code 2. Its acceptance cases start the process through the harness, which gets one helper file that gives a process its standard input and reads its standard output while it runs: a whole conversation in each era against a served stub, the end of the input with the code 0, no daemon on the socket, a closed standard output with the code 1 and the one line, a termination signal in the middle of a conversation, standard output that holds protocol lines only at the log level trace, the help text, and the list of command names (166, unit case 37). Depends on 153 and 166. Not in development at the same time as another task that adds a command to `crates/pero/src/main.rs` (172, 162, the wiring of `install`), or it takes main in before its code review.

For the row of **300**: it keeps the arm of 5.6 as the wiring task wrote it.

## 12. Notes for other tasks, and assumptions

### The five CLI tasks beside this one (167 to 171)

- **Shared:** `Client`, `VERSION`, `safe_text`, `Client::daemon_version` and the rule V2 to V4 of 152, all as they are on main. This task changes none of them and adds nothing to `cli/`.
- **Needed from them:** nothing. The bridge is driven by the table of commands, so it has every tool before any of the five is built, and a command of the CLI is never what a tool calls.
- **Needed by them:** nothing. No item of `pero_api::mcp` is of use to a command of the CLI.
- **Files in common:** `crates/pero-api/src/lib.rs` and `crates/pero-api/src/tests.rs`, by one line each, and `docs/open-questions.md`, which merges by union. Only one task of the crate is in development at a time, so none of this waits.
- **One sentence in two places:** `NOTE` of 5.4 is the tail of the text of `CliError::OtherVersion`. Unit case U6 holds the two together; a task that rewords one fails it.

### What earlier specifications handed to this task

| From | What | Here |
| --- | --- | --- |
| 013, section 11 | One tool per entry of `COMMANDS`: the name, the root description, the request schema | D4, TL3, TL4 |
| 016 | Read-only exactly when `read_only`; the agent reads `managed_by` and sends `base_version` | D5, TL5; `INSTRUCTIONS` |
| 021 | The walk of `run_list` is told by the description of `after`; an output schema is this task’s to decide | TL4 passes the description on; D6 |
| 023, 030 | The tool answer is the JSON of the answer; an entry without `file` has no such member | D7, TR5 |
| 101, 015, 220, 221 | A text of the daemon can hold control characters; a path goes to the agent as a JSON string | D7, D9 |
| 130 | What a client writes to standard error is said for a log level | D19, B1; section 5.6 |
| 150 | One request per connection; a refused connection reads as a daemon that does not run; `unavailable` while a daemon stops | TR4, TR2 |
| 152, section 13 | `Client::daemon_version` and V2 to V4, as they are | D10, DV1 to DV3 |
| 154 to 159, 151 | How to reach each answer of the stub, and what an acceptance case may not rest on | `test-cases.md`, “What an acceptance case may check” |
| 166, section 7 | What a task that wires a command repeats | Sections 5.6 and 11 |

### The later waves

Nothing here is built for them, and nothing stands in their way (`docs/later.md`). A command that a later wave adds to `COMMANDS` is a tool without a change of the bridge. Tokens and the levels between reader and member live behind the authentication and authorization interfaces of the daemon, which the bridge never sees. MCP over the network port is served by the daemon itself and shares with the bridge only the contracts. The bridge reads no member of the information about the client, so a later decision to record it meets no earlier meaning.

### Contracts

No contracts task is needed. One thing the contracts cannot do today is named in A11: nothing in a request or in `Caller` tells an agent from a person.

### Assumptions

Each is also in `docs/open-questions.md`, section `153-mcp`, where the entries for the person have their other answers and the price of each.

- A1 (for the person). The bridge serves both eras of the protocol (D1).
- A2. The bridge keeps no state, and serves a legacy request without an `initialize` before it (D3).
- A3 (for the person). Every command of the API is a tool, the ones that change something included, under the name of the command (D4).
- A4. The only hint of a tool is `readOnlyHint` (D5).
- A5 (for the person). No tool has an output schema (D6).
- A6 (for the person). One message at a time: no call is cancelled, and a call has no time limit of its own, as a command of the CLI has none (D12).
- A7. The input is read in place on the thread of the runtime (D13).
- A8. The bridge asks nothing of the daemon before a tool is called, and a daemon that is not there ends nothing (D14).
- A9. The bound of a message is `4 * MAX_REQUEST_BYTES`, and arguments over `MAX_REQUEST_BYTES` are refused by the bridge with the sentence of the daemon (D15, D16).
- A10. `subscriptions/listen` is acknowledged with an empty filter and never answered (D17).
- A11 (for the person). The audit record of a change through MCP names the operating system user who started `pero mcp`, and nothing tells it from the same user’s call of the CLI (ID1).
- A12. `supportedVersions` and `data.supported` name all three revisions, the newest first, although a request that names a legacy revision in `_meta` is answered with `E_UNSUPPORTED`: a legacy revision is spoken after `initialize` only.
- A13. The answers of `server/discover` and of `tools/list` may be kept for five minutes and by anyone (`ttlMs` 300000, `cacheScope` `public`): they depend on the binary alone.
- A14. `INSTRUCTIONS` is the text of 5.3.
- A15. A member `null` counts as absent for four optional members (MS8), and an `id` may be any number (MS2).
- A16. An error for a message whose `id` could not be read has no member `id`, as the schema of the modern revision has it.

## 13. What was verified, and what was not

**Read in the published specification on 2027-01-01**, revision `2026-07-28`: the pages “Versioning and Compatibility”, “Overview” of the base protocol (messages, error codes, statelessness, `_meta`, the use of JSON Schema), “stdio”, “Discovery”, “Tools”, “Caching”, “Pagination”, “Subscriptions”, “Cancellation”, the overview of the message patterns, the page on multi round-trip requests, the changelog, the list of deprecated features, and the schema reference for the types named here. Revision `2025-11-25`: “Lifecycle”, “Ping”, “Transports”, the overview of the base protocol, “Tools”, the changelog. Revision `2025-06-18`: “Lifecycle”, “Tools”, the changelog. Of the documentation: the page “Protocol eras” of the MCP Inspector.

**Every statement of this specification about the protocol rests on one of those pages, except these, which rest on memory or on inference and which nobody has verified:**

1. That the `ping` and the framing on standard input and output of `2025-06-18` are those of `2025-11-25`. The two pages of `2025-06-18` were not read; the changelog between the two revisions names no change of either.
2. That a client of a legacy revision accepts an error without a member `id` (A16). The modern schema makes `id` optional; the legacy schemas were not read for it. Such an error is written only for a line that the client itself wrote wrongly.
3. That a real agent host accepts the acknowledgement of D17. Only the documentation of the Inspector was read, which shows a client that copes with a server that does not acknowledge.
4. Which era any particular agent host speaks today. Only the default of the Inspector was read. D1 makes the answer matter less.
5. Everything section 8 says of `rmcp`.
6. That a blocking thread of Tokio cannot be ended and that a runtime waits for it at its exit (D13). It is what the documentation of Tokio says of its standard input, from memory.
7. The revisions `2025-03-26` and `2024-11-05` were not read at all, and the bridge does not claim them: a client that asks for one of them in `initialize` is answered with `2025-11-25` and decides for itself (DI2).

**Run for this design**, on macOS on arm64, offline, in a scratch crate under `target/design1-153/` with a build folder of its own: the measurements of 2.2, and a sketch of `mcp` with a conversation in memory against a socket that nothing serves (a `ping`, empty lines, a line that is no JSON, a line over the bound, a notification, an unknown tool, a call without a daemon, a `tools/list` without a line feed at its end).

**Not run:** no test of the repository and not `scripts/check.sh`; nothing on Linux; the sketch against a served socket; the size of the binary; no agent host and no Inspector against anything.
