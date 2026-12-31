# 013-contracts-api: specification

Design pass 1, iteration 2. What changed after design review 1 is listed in `notes.md`, under “Design, iteration 2”.

Task 021-contracts-run-list-next reworded statements of this specification, without a change of a type or of the wire format. For the run list: D13, the comments of `RunListRequest::after` and of `RunListResponse::next` in section 5.8, and B11. For the step log: the comments of `RunLogResponse::next` and of `RunLogResponse::more` in section 5.9, B15 and B17. And the number of files in the note for 110 and 111 in section 11. The old and the new text of each stand in sections 3, 4 and 5 of `tasks/021-contracts-run-list-next/spec.md`. This file holds the new text, and it holds from the merge of 021.

Task 024-contracts-attempt-log-stop gave `Attempt` of 012 the optional member `log_stop`, which the answer of `run_show` carries in `StepView::attempts` (D12 and assumption A8: the views hold the member types of the state documents as they are). No type that this specification defines changes, and no request. B20 got one parenthesis on what a client may conclude from the whole log of an attempt that has the member. The old and the new text stand in section 8 of `tasks/024-contracts-attempt-log-stop/spec.md`. This file holds the new text, and it holds from the merge of 024.

## 1. Scope

Board line: “API requests and responses for the workflow, run and daemon command groups; the error format; the interface between the API server and the engine side.”

The task is split (section 11). This task, the first part, adds to `pero-contracts`, in the folder `src/api/`:

- the frame of the API: how a command is named and called, the table of commands, the error format, the functions that read a request and write and read an answer, and the interface between the API server and the engine side;
- the run command group: start, rerun from a step, resume, cancel, list, show, and the step log with tail, search and following.

The second part, proposed as `016-contracts-api-workflows-daemon`, adds the workflow and the daemon command groups on this frame. The end-to-end skeleton (020) and the run group of the server (151) need only this task.

Who uses it:

| Task | Uses |
| --- | --- |
| 020-skeleton | `route`, `decode_request`, `encode_response`, `Handle<RunStartRequest>`, and on the client side `command_path` and `decode_response` |
| 140-access | `Caller`, `AccessLevel`, and `Command::LEVEL` and `Command::space` as the input of the one check function |
| 150, 151 | The whole frame; the stub engine implements `RunBackend` |
| 152, 153 | The request and answer types; `COMMANDS` with the schemas, for the MCP tools |
| 160, 161 | `CommandInfo::read_only`, for what `pero ui` forwards; the answer types as JSON |
| 110, 111, 112, 200, 203, 210, 211 | The rules of section 7 for what a command does and which error it gives |
| 016 | The frame; it adds commands to `COMMANDS` |

Answers to the notes that were passed to this task:

| Note | Answer |
| --- | --- |
| From 011, design review 1: no task serves the workflow schema | It is a read-only command of the workflow group, named `workflow_schema`, with no inputs, that answers with the schema of `pero_contracts::workflow::workflow_schema()`. Its types are defined in 016 (decision D22); 150 serves it, 152 prints it, 153 offers it to agents |
| Does `serde_json` carry `float_roundtrip` | Yes, for the whole workspace (decision D20, section 3, statements X2 and X3) |
| From 015: an answer of a log command is limited in bytes | `RunLogRequest::max_bytes` and `LogBudget` (decision D16, statements L1 to L7) |
| From 012: the step state holds the process start as a plain string | The run view carries `state::Attempt` as it is, so `process.start` is that string, not interpreted and not checked (decision D21, statement V6) |
| The schemas of the inputs are generated with `schemars` | Every request type derives `JsonSchema`, and `CommandInfo::request_schema` gives the schema of a command (decision D19, statements C3, K1 to K6) |
| From 011, design review 1: who turns the text of a command-line option into a parameter value | The client. A start request carries typed values, and the daemon converts nothing (decision D14) |
| From 011, design review 1: one reading of “a field that may be absent” for lists and maps | One passage in `CLAUDE.md`, which names the two forms of a list, a set or a map (decision D18, section 3) |

Out of scope:

- The workflow group (list, show, the workflow schema, check, apply, delete, pause, resume) and the daemon group (load and pools, reload, secret names, space variables): 016.
- The HTTP server and its routing loop, reading the peer of a socket, the stub engine: 150 and 151. The CLI, the MCP bridge and the dashboard: 152, 153, 160, 161.
- The authentication and authorization interfaces and their local-user implementation: 140. This task defines only what the server knows about a caller, the three levels, and the level each command needs.
- What a command does inside the daemon: the state store and the engine tasks. Section 7 fixes what a client can rely on.
- A command that reads the audit trail. The concept’s command table has none (assumption A13).
- Everything of the later waves: tokens, the network port, the runner and the draft level, a run for a period, a run id given from outside, statistics, comparing two runs. Section 11 says how the frame takes them.

## 2. Decisions

A decision that the concept does not cover is an assumption: it has a number from section 12 and an entry in `docs/open-questions.md`. Every behaviour this specification states was checked against a throwaway implementation of the whole interface, on the pinned toolchain.

| # | Decision | Choice and reason | Follows from |
| --- | --- | --- | --- |
| D1 | Split | This task holds the frame and the run group; 016 holds the workflow and the daemon groups. The whole surface is about twenty commands, too many for one pull request that a reviewer reads in one session. The frame comes first because every later part reads it, and the run group with it because the skeleton (020) starts a run and shows it | `CLAUDE.md` “Main session and the board” (a task fits one pull request). Assumption A2 |
| D2 | How a command is called | `POST /v1/<name>`, with one JSON object as the body. The object is the request type of the command. A success is the status 200 with the answer type as a JSON object. There are no parameters in the path or in a query, and no other method. One strict reader then covers every input, and what the published schema describes is exactly what is read; a query string would need a second, hand-written reader with its own rules for numbers, lists and escapes. It is still called with curl: `curl --unix-socket … -d '{"space":"team","workflow":"portal-export"}' http://pero/v1/run_start`. `v1` is the version of the API; it changes only when a deployed client could misread an answer | Concept “API and MCP” (“HTTP with JSON… so the API can be called with curl”); `CLAUDE.md` “Technical decisions”, “HTTP” (no framework, a route matched by hand). Assumption A1 |
| D3 | One type per request | The request type is the HTTP body, the input of the MCP tool and the source of the published schema, and it is what the engine side receives. Three forms of one command cannot drift apart when there is one type | Concept “Agent friendliness” (MCP is a thin client); `CLAUDE.md` “Design rules” (thin clients of one API) |
| D4 | The table of commands | `COMMANDS` lists every command with its name, whether it is read-only, the level it needs and its schemas. The server routes with it, `pero mcp` lists its tools from it, `pero ui` forwards only the read-only commands, and the access check reads the level from it. A fact about a command is written once | `CLAUDE.md` “Design rules” (one API; the dashboard is read-only); concept “Access” |
| D5 | The error format | An HTTP status and the body `{"error":{"code":"…","message":"…"}}`. `code` is one of eleven texts that a client can act on; `message` is one sentence for a person or an agent, in the style of the workspace errors, and is never parsed. The status follows from the code. `ApiError` is a struct of a code and a message and not an enum with fields, because it crosses the wire: a crate turns its own typed errors into it at the border of the engine side | `CLAUDE.md` “Technical decisions”, “Errors”. Assumption A3 |
| D6 | What a caller may not see looks absent | A space in which the caller has no level gives `not_found`, with the same message as a space that does not exist. `forbidden` is only for a caller who sees the space and whose level is too low. So the API does not tell a stranger which spaces and workflows exist | `CLAUDE.md` “Design rules” (“The daemon acts only within the spaces the caller has access to”). Assumption A3 |
| D7 | Who checks the caller | The engine side. The server passes what the transport knows, `Caller::Local { uid }`, the user id of the peer of the socket, and nothing it has derived. The backend turns it into an identity through the authentication interface and checks the level through the authorization interface, both of 140. The server then cannot forget a check, and a stub backend decides for itself whom it lets in. An implementation of `Handle<C>` can forget one; so the assembly (300) puts every command through one guard and tests it for every entry of `COMMANDS` (section 11). `Caller` is an enum, so the token of the later network port becomes a new variant that every `match` has to handle | `CLAUDE.md` “Design rules” (identity and permission checks go through the two interfaces; the identity is the operating system user on the socket). Assumption A4 |
| D8 | Levels | `AccessLevel` has the three levels of the concept, in rising order. Each command names the least level it needs, as `Command::LEVEL`: `reader` for list, show and log, `member` for start, rerun, resume and cancel. The request says which space it is about, through `Command::space`, so that one check function can serve every command | Concept “Access” (“Reader: sees the space, its history and logs. Member: everything inside the space, that is, run, apply, check, pause, cancel”). Assumption A5 |
| D9 | The interface to the engine side | One trait with one method, `Handle<C: Command>`, implemented once per command, and `RunBackend` as the name for “handles the seven run commands”. The server writes “read the request, call the backend, write the answer” once, as a generic function. The skeleton implements one command without stubs for the others, and 016 adds its groups without a change to this trait. The method is an `async fn`, the trait is used through generics, and no future has to be `Send` | `CLAUDE.md` “Technical decisions”, “Interfaces that wait”, “Async runtime” |
| D10 | The protocol as functions | Finding the command of a request, reading a request, writing an answer and reading an answer are four functions on bytes in memory. The server and the three clients call the same ones, so they agree by construction, and the protocol is tested here without a socket. Nothing in this module opens a socket or reads a clock | `CLAUDE.md` “Technical decisions”, “Contracts” (no input or output) |
| D11 | How a run is named | By space, workflow and run id, three members next to each other. A run id is unique only among the runs of its workflow (010, assumption A8), and the daemon finds a run folder from the three names without a search | Concept “Run folder”. Assumption A6 |
| D12 | What a run looks like in an answer | Two views, `RunSummary` for a list and `RunDetail` for one run, and not the state documents themselves. The documents carry `format` and repeat the names in every file; if they were the answers, the file layout would be the API, which the concept rules out. The views are built from the documents by two functions of this module and reuse the member types of 012: `Actor`, `Trigger`, `Attempt`, `Invocation`, `NotRunReason`, `RunRequest`, `StepKey` and the status enums. The steps of a run come in the order of the workflow file, each with the steps it needs, so that a client can draw the run without the YAML | Concept “API and MCP” (“Only the daemon knows the file layout, so file formats can change without breaking clients”), “Investigation commands” (“Show a run”). Assumption A8 |
| D13 | The run list | Newest first. Filters: a space, a workflow of that space, and “only runs that are not finished”. An answer holds at most 50 runs, or as many as the request asks for, up to 500, and names the address to continue after (“the address” is of 021). Other filters would need a scan of the history, which the daemon avoids | Concept “Run folder” (folders sort by time by name); `CLAUDE.md` “Design rules” (never the whole history). Assumption A7 |
| D14 | Starting a run | A start request carries the values of parameters as JSON scalars, `workflow::ParamValue`, and the daemon checks each against its definition and converts nothing: the text `"250"` is not a number. A client that has only text, such as the CLI, reads the definitions first, through the show command of the workflow group. A start request has no interval (a run for a period is second wave) and no run id. A rerun request names the run and the step and carries no parameters | Concept “Workflow parameters” (“The daemon checks types before the start”), “Rerun from a step”, “Schedule and intervals”. Assumption A11 |
| D15 | The log command | One command, `run_log`, for the tail, the search and following. Without `after` the answer holds the end of the log. With `after` it holds the entries from that position on, and its `next` is the position to send next: that is following, by polling, as the concept describes it. A position belongs to the log of one attempt, so a request with `after` must name the attempt, and every answer says which attempt it read. An answer carries entries with their parts and each with its position (`step_log::LogEntry`, `step_log::LogPosition`) | Concept “Investigation commands” (“Step logs”, “Following a log”); task 015 specification, decisions L2 and L3 and section 10. Assumption A9 |
| D16 | The limits of a log answer | Two: a number of entries (200 when left out, at most 1000) and a number of bytes (262 144 when left out, at most 1 048 576). Bytes are counted as in the log file: the length of the line of an entry with its line feed. That is the unit positions advance in, and the state store knows it before it decodes a line. The JSON of an answer is then at most six times the bytes plus 128 (statement L7), since JSON writes a control character as six bytes. The first entry is always returned, so a reader always moves on. A limit above the maximum is read as the maximum, not refused | Task 015 specification, section 10 (the note for 013); concept “Investigation commands” (“The whole log is never returned”). Assumption A10 |
| D17 | The search | `search` keeps the lines whose text contains the given text, byte for byte, within one entry. It does not join the parts of a long line, so a text that lies across the cut between two entries is not found (015, section 10). The note about a dropped middle is returned whenever the answer passes it, with a search too: a reader must know that lines are missing where it looked | Concept “Investigation commands” (“searches the text”); task 015 specification, statement F8.3. Assumption A9 |
| D18 | Strict reading | Every request and every answer type rejects unknown members. The clients are the same binary as the daemon, so both sides know the same types, and a client that meets a newer daemon fails clearly and does not misread. A member that may be absent is an `Option`, and for it `null` means left out, as in 011 and 012; so `active` of a list request is an `Option<bool>`, like `enabled` and `safe_to_restart` of a workflow, and the function `active_only()` says what an absent value means, as the functions of 011 do for the fields of a workflow (011, decision D11). A list, a set or a map is never wrapped in an `Option` and has one of the two forms that `CLAUDE.md` now names (section 3). In the types of this task `params` of a start request has the optional form, because a person or an agent may leave it out, and every list, set and map of an answer has the required form, because only the daemon writes an answer. No member of this task has a third form | `CLAUDE.md` “Technical decisions”, “Serialization”, “Contracts”; task 011 specification, decision D7; task 012 specification, statement F9. Assumptions A15, A16 |
| D19 | Schemas | Every request and answer type derives `schemars::JsonSchema`, and `CommandInfo` gives the two schemas of a command. Nothing is written by hand except three keywords that the derive cannot know: the upper bound of a whole number, the least length of `search`, and `dependentRequired` for a member that needs another. The documentation comment of a request type and of each member becomes the `description` that an agent reads | `CLAUDE.md` “Technical decisions”, “JSON Schema” |
| D20 | `float_roundtrip` | `serde_json` is built with the feature `float_roundtrip` in every build of the workspace, by one edit of the workspace list. A parameter value travels as JSON several times: the request, the run context, the answer of the show command. Without the feature about one float in ten with 16 or 17 digits changes on a read (`902233.9141763181` becomes `902233.914176318`). The product binary has the feature anyway, because `jsonschema` asks for it and Cargo unifies features; only `pero-contracts` built alone, and a binary built before the result check exists, lack it. With the edit every build behaves the same. The cost is slower parsing of floats, of which Pero reads few; no package is added | `CLAUDE.md` “Technical decisions”, “Dependencies”, “Serialization”; task 011, design review 1, finding 2. Assumption A14 |
| D21 | The start of a process | Nothing new. An attempt in a run view is `state::Attempt`, whose `process` holds the process id and the start as the text that the platform module gave. A client shows it or ignores it | Task 012 specification, statement V7 |
| D22 | The workflow schema command | It is a command of the workflow group: `workflow_schema`, read-only, with no inputs. The daemon answers, not the client from its own copy, because the daemon is what accepts the files. 016 defines its types. This answers assumption A3 of 011 | `CLAUDE.md` “Technical decisions”, “JSON Schema”. Assumption A17 |
| D23 | Dependencies | No new crate. The manifest of `pero-contracts` is not touched; the root manifest gets one feature (D20) | `CLAUDE.md` “Technical decisions”, “Dependencies” |
| D24 | The size of a request | At most 1 048 576 bytes. The largest request of the first version is a workflow file sent by apply, which is a few kilobytes. A body of zero bytes is read as `{}`, so a command without required members can be called without a body | `CLAUDE.md` “Design rules” (lightness budget). Assumption A18 |

## 3. Changes outside the folder

Two files, changed by the developer of this task exactly as written here. `CLAUDE.md` says that a change of a workspace technical decision is a contracts task; this is that task.

The edit of `CLAUDE.md` changes the instructions of every later session. The developer makes it word for word and in no other way: a developer session that is refused the edit blocks the task and records it in `notes.md`. The main session names the two insertions to the person when the task is published.

**The root `Cargo.toml`.** In `[workspace.dependencies]` the line of `serde_json` becomes:

```toml
serde_json = { version = "1.0.157", default-features = false, features = ["std", "float_roundtrip"] }
```

Only the feature list changes. `Cargo.lock` does not change: the feature adds no package.

**`CLAUDE.md`, section “Technical decisions”.** Two insertions are made, one sentence and one passage of eight sentences, and nothing else in the file changes. Each is inserted into the line of its item, with one space before it and one space after it.

The first insertion, in the item “Serialization”, after the sentence that ends with “with `serde_json`.”:

> `serde_json` is built with its feature `float_roundtrip` in every build of the workspace, so a number with a fraction reads back as the value that was written.

The second insertion, in the item “Contracts”, after the sentence that ends with “so that files come out in a stable order.”:

> A field that is a list, a set or a map is the exception to the rule for an absent field: it is never wrapped in an `Option`. It has one of two forms, and the specification that defines its type says which. In the optional form the field reads as empty when it is missing and is left out when it is empty. In the required form it is always written, also when it is empty, and reading fails when it is missing. `null` is an error in both forms, while for an `Option` it reads as absent. The optional form is for what a person or an agent may leave out of a workflow file or of an API request. The required form is for a field that such a document must name, such as `steps` of a workflow, and for every list, set and map in a type that only Pero writes, as the types defined for the state files and for the API answers are. A type keeps the forms of its fields wherever it is used, so a workflow type inside an API answer is written as in a workflow file.

The passage speaks of fields and their types, not of kinds of documents, because types are shared between documents: the show command of 016 answers with `workflow::ParamDef`, whose `choices` stays in the optional form inside an answer. It was checked against every type with a serialized form that 010, 011, 012, 015 and this specification define, by reading each with every member missing, `null` and empty and writing it back, and against a workflow file in YAML:

| Form | Members |
| --- | --- |
| Optional form | 011: `vars`, `params`, `on_success`, `on_failure` and `always` of `Workflow`; `needs` and `secrets` of `Step`; `secrets` of `Hook`; `failed` and `recovered` of `Notify`; `choices` of `ParamDef`. This task: `params` of `RunStartRequest` |
| Required form | 011: `steps` of `Workflow`. 012: `requests` of `RunState`; `params`, `overridden` and `vars` of `RunContext`; `env` of `Invocation`; `attempts` of `StepState`. This task: `needs` and `attempts` of `StepView`; `params`, `overridden`, `vars`, `requests` and `steps` of `RunDetail`; `runs` of `RunListResponse`; `entries` of `RunLogResponse` |
| `Option` | Every other member that may be absent: the 40 of 011 and 012, and in this task `ended_at`, `not_run`, `reused_from`, `retry_at`, `invocation`, `next` of `RunListResponse`, the five members of `RunListRequest` and `attempt`, `after`, `search`, `limit` and `max_bytes` of `RunLogRequest` |

Of the types of 010 and 015 that `serde` reads and writes, none has a member that may be absent, and none has a list, a set or a map. No member of any type of the five tasks has another form: `active` of `RunListRequest` is an `Option<bool>`, and not a `bool` that may be left out.

Not changed: `crates/pero-contracts/Cargo.toml` (it already lists `serde_json` under `[dependencies]`), `crates/pero-contracts/src/lib.rs`, the other folders of the crate, `Cargo.lock` and `tests/acceptance/Cargo.toml`. The acceptance tests need no async runtime: a future of a test backend is polled once with `std::task::Waker::noop()`.

With the feature on, the exception that assumption A11 of 012 describes (“a number with a fraction may differ in its last binary digit after a write and a read”) no longer occurs, and statement J3 of 011 holds in every build. No file of those tasks is changed, and none of their tests depends on it either way.

## 4. Layout and ownership

Task 013 owns `crates/pero-contracts/src/api/**`, under rules K1 to K3 of the 010 specification.

- `src/api/mod.rs` gets the module documentation, the private submodules and the re-exports. The module documentation describes the protocol of section 5.1 and gives the rules of section 7 in short. How the code is split into files is the developer’s choice.
- Every public name of section 5 is reached as `pero_contracts::api::<Name>`, for example `pero_contracts::api::RunStartRequest`. Nothing is re-exported from the crate root.
- The module uses the base types of the crate root and the types of `workflow`, `state` and `step_log` that section 5 names.
- 016 works in the same folder after this task is merged: it adds its types and appends its commands to `COMMANDS`.

## 5. Interface

Everything below is public and lives in `pero_contracts::api`. The comments in the code blocks are the meaning of the items; the developer keeps them as documentation comments. For a request type and its members they are also the `description` of the published schema, so their wording is part of what an agent reads.

Derives:

- `ErrorCode`: `Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema`.
- `ApiError`: `Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, thiserror::Error`. `ErrorBody`: the same without `thiserror::Error`.
- `ResponseError`: `Debug, thiserror::Error`. It holds a `serde_json::Error`, which cannot be compared or cloned.
- `AccessLevel`: `Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema`.
- `Caller`: `Debug, Clone, PartialEq, Eq, Hash`. It has no JSON form: it never leaves the daemon.
- `CommandInfo`: `Debug, Clone, Copy`.
- `RunRef`: `Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema`.
- Every other struct of sections 5.7 to 5.9 except `LogBudget`: `Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema`. `RunListRequest` also derives `Default`.
- `LogBudget`: `Debug, Clone, PartialEq, Eq`. It has no JSON form.
- Every struct with a JSON form has `#[serde(deny_unknown_fields)]`. The enums `ErrorCode` and `AccessLevel` have `#[serde(rename_all = "snake_case")]`.
- Members that may be absent, by the two rules of “Contracts” in `CLAUDE.md` (section 3): a member whose type is an `Option` is left out when it is `None`; `params` of `RunStartRequest` has the optional form; every other list, set and map of this module has the required form. No other member has a `serde` default. Statements V6 and Q1 to Q3 give the behaviour.
- No type is `#[non_exhaustive]`.

### 5.1 The protocol

```rust
/// The path of a command is this text followed by the name of the command.
pub const API_PREFIX: &str = "/v1/";
/// The method of every command.
pub const API_METHOD: &str = "POST";
/// The status of an answer that is a success.
pub const STATUS_OK: u16 = 200;
/// The most bytes that the body of a request may have.
pub const MAX_REQUEST_BYTES: usize = 1_048_576;
/// The most characters that `ApiError::new` keeps of a message.
pub const MAX_MESSAGE_CHARS: usize = 512;
```

One request and one answer:

```text
POST /v1/run_start HTTP/1.1
Content-Length: 43

{"space":"team","workflow":"portal-export"}

HTTP/1.1 200 OK
Content-Type: application/json
Content-Length: …

{"run":{"space":"team","workflow":"portal-export","run_id":"2026-12-10T03-00-02Z_k7f2",…}}
```

An answer that is not a success has the status of its error code and the body `{"error":{"code":"…","message":"…"}}`.

### 5.2 Commands

```rust
/// A command of the API. The type that implements it is the request of the command.
pub trait Command:
    Sized + serde::Serialize + serde::de::DeserializeOwned + schemars::JsonSchema
{
    /// The answer of the command.
    type Response: serde::Serialize + serde::de::DeserializeOwned + schemars::JsonSchema;

    /// The name of the command: the last part of its path and the name of its MCP tool.
    const NAME: &'static str;

    /// True when the command changes nothing in the daemon.
    const READ_ONLY: bool;

    /// The least level the caller needs in the space of the request. For a request that is
    /// about no single space, the rules of its command say where the level is needed.
    const LEVEL: AccessLevel;

    /// The space the request is about. `None` when it is about no single space.
    fn space(&self) -> Option<&SpaceName>;

    /// Checks the rules that span several members. `decode_request` calls it after reading.
    /// An error has the code `bad_request`.
    fn validate(&self) -> Result<(), ApiError> {
        Ok(())
    }
}

/// What the table of commands holds for one command.
pub struct CommandInfo {
    /// `Command::NAME`.
    pub name: &'static str,
    /// `Command::READ_ONLY`.
    pub read_only: bool,
    /// `Command::LEVEL`.
    pub level: AccessLevel,
    /// Gives the schema of the request: `schemars::schema_for!` of the request type.
    pub request_schema: fn() -> schemars::Schema,
    /// Gives the schema of the answer: `schemars::schema_for!` of `Command::Response`.
    pub response_schema: fn() -> schemars::Schema,
}

impl CommandInfo {
    /// The entry of the command `C`.
    pub const fn of<C: Command>() -> CommandInfo;
}

/// Every command of the API. The seven run commands come first, in the order of the table
/// below; a later contracts task appends the commands of the other groups.
pub const COMMANDS: &[CommandInfo];

/// The entry of the command with this name.
pub fn command(name: &str) -> Option<&'static CommandInfo>;

/// The path of the command with this name: `API_PREFIX` and the name. The name is not checked.
pub fn command_path(name: &str) -> String;

/// The command that a request with this method and this request target calls.
pub fn route(method: &str, target: &str) -> Result<&'static CommandInfo, ApiError>;
```

The commands of this task:

| `NAME` | Request type | `Response` | `READ_ONLY` | `LEVEL` |
| --- | --- | --- | --- | --- |
| `run_start` | `RunStartRequest` | `RunResponse` | `false` | `Member` |
| `run_rerun` | `RunRerunRequest` | `RunResponse` | `false` | `Member` |
| `run_resume` | `RunResumeRequest` | `RunResponse` | `false` | `Member` |
| `run_cancel` | `RunCancelRequest` | `RunResponse` | `false` | `Member` |
| `run_list` | `RunListRequest` | `RunListResponse` | `true` | `Reader` |
| `run_show` | `RunShowRequest` | `RunDetail` | `true` | `Reader` |
| `run_log` | `RunLogRequest` | `RunLogResponse` | `true` | `Reader` |

### 5.3 Errors

```rust
/// The kind of a failure. The table below gives the text and the status of each.
pub enum ErrorCode {
    BadRequest,
    Unauthenticated,
    Forbidden,
    NotFound,
    UnknownCommand,
    MethodNotAllowed,
    Conflict,
    TooLarge,
    Invalid,
    Internal,
    Unavailable,
}

impl ErrorCode {
    /// Every code, in the order of declaration.
    pub const ALL: [ErrorCode; 11];
    /// The text of the code, as JSON writes it.
    pub const fn as_str(self) -> &'static str;
    /// The HTTP status of an answer with this code.
    pub const fn status(self) -> u16;
}
impl std::fmt::Display for ErrorCode;

/// Why a command failed.
#[error("{message}")]
pub struct ApiError {
    /// The kind of the failure.
    pub code: ErrorCode,
    /// One sentence for a person or an agent. It starts in lower case, has no full stop at
    /// the end, names the offending value and never holds a secret value.
    pub message: String,
}

impl ApiError {
    /// An error with this code and the first `MAX_MESSAGE_CHARS` characters of the message.
    pub fn new(code: ErrorCode, message: impl Into<String>) -> ApiError;
    /// `self.code.status()`.
    pub const fn status(&self) -> u16;
}

/// The body of an answer that is not a success.
pub struct ErrorBody {
    /// Why the command failed.
    pub error: ApiError,
}
```

| Code | Text | Status | Meaning | Who answers so |
| --- | --- | --- | --- | --- |
| `BadRequest` | `bad_request` | 400 | The body is not a request of the command: not JSON, not an object, an unknown or a missing member, a value of the wrong type, or a rule of `validate` | `decode_request`, from the bytes alone |
| `Unauthenticated` | `unauthenticated` | 401 | The daemon cannot tell who is calling | The server or the backend |
| `Forbidden` | `forbidden` | 403 | The caller sees the space, and its level there is below the level of the command | The backend |
| `NotFound` | `not_found` | 404 | What the request names does not exist, or the caller may not see it: a space, a workflow, a run, a step, an attempt, a log | The backend |
| `UnknownCommand` | `unknown_command` | 404 | The path names no command | `route` |
| `MethodNotAllowed` | `method_not_allowed` | 405 | The path names a command and the method is not `POST` | `route` |
| `Conflict` | `conflict` | 409 | The state of what the request names does not allow the command now | The backend |
| `TooLarge` | `too_large` | 413 | The body has more than `MAX_REQUEST_BYTES` bytes | `decode_request`, or the server before it reads the body |
| `Invalid` | `invalid` | 422 | The request was read, and one of its values does not fit what it names: a parameter the workflow does not declare, a value of the wrong type for its parameter, a step the workflow does not have, a position that is not one of the log | The backend |
| `Internal` | `internal` | 500 | The daemon failed, for example it could not read a state file | The backend or the server |
| `Unavailable` | `unavailable` | 503 | The daemon cannot serve the command now: it is starting or stopping | The backend or the server |

### 5.4 Reading a request, writing and reading an answer

```rust
/// The request of the command `C` that the body of an HTTP request holds.
pub fn decode_request<C: Command>(body: &[u8]) -> Result<C, ApiError>;

/// The status and the body of the answer to the command `C`.
pub fn encode_response<C: Command>(result: &Result<C::Response, ApiError>) -> (u16, Vec<u8>);

/// The status and the body of an answer that is not a success.
pub fn encode_error(error: &ApiError) -> (u16, Vec<u8>);

/// What a client makes of the status and the body of the answer to the command `C`.
pub fn decode_response<C: Command>(status: u16, body: &[u8]) -> Result<C::Response, ResponseError>;

/// Why a client has no answer of a command.
pub enum ResponseError {
    /// The daemon answered with an error.
    #[error(transparent)]
    Api(#[from] ApiError),
    /// The answer is not one that this version of Pero reads.
    #[error("the answer of {command} with the status {status} is not valid: {source}")]
    Malformed {
        /// `Command::NAME`.
        command: &'static str,
        /// The status of the answer.
        status: u16,
        #[source]
        source: serde_json::Error,
    },
}
```

A client writes a request with `serde_json::to_vec`; no function is needed for it.

### 5.5 Who calls

```rust
/// What the server knows about the caller of a request: the input of authentication.
pub enum Caller {
    /// A process on the Unix socket. `uid` is the user id of the peer of the connection, as
    /// the operating system reports it.
    Local { uid: u32 },
}

/// The level of an identity in a space. The order is the order of the levels: a higher level
/// may do everything a lower one may.
pub enum AccessLevel {
    /// Sees the space, its history and its logs.
    Reader,
    /// Everything inside the space: run, apply, check, pause, cancel.
    Member,
    /// All spaces and the daemon settings.
    Administrator,
}

impl AccessLevel {
    /// The text of the level, as JSON writes it.
    pub const fn as_str(self) -> &'static str;
}
impl std::fmt::Display for AccessLevel;
```

### 5.6 The interface between the API server and the engine side

```rust
/// Carries out the command `C` for a caller. The engine side implements it for every command
/// it serves; the server calls it with a request that `decode_request` returned.
pub trait Handle<C: Command> {
    async fn handle(&self, caller: &Caller, request: C) -> Result<C::Response, ApiError>;
}

/// Carries out the seven run commands.
pub trait RunBackend:
    Handle<RunStartRequest>
    + Handle<RunRerunRequest>
    + Handle<RunResumeRequest>
    + Handle<RunCancelRequest>
    + Handle<RunListRequest>
    + Handle<RunShowRequest>
    + Handle<RunLogRequest>
{
}

impl<T> RunBackend for T where
    T: Handle<RunStartRequest>
        + Handle<RunRerunRequest>
        + Handle<RunResumeRequest>
        + Handle<RunCancelRequest>
        + Handle<RunListRequest>
        + Handle<RunShowRequest>
        + Handle<RunLogRequest>
{
}
```

The lint `async_fn_in_trait` is allowed for the workspace, so the trait needs no attribute. What a server does with one request, as an illustration that is not part of the interface:

```rust
async fn serve<B: Handle<C>, C: Command>(backend: &B, caller: &Caller, body: &[u8]) -> (u16, Vec<u8>) {
    let result = match decode_request::<C>(body) {
        Ok(request) => backend.handle(caller, request).await,
        Err(error) => Err(error),
    };
    encode_response::<C>(&result)
}
```

### 5.7 Runs

```rust
/// The address of one run.
pub struct RunRef {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The workflow of the run.
    pub workflow: WorkflowName,
    /// The id of the run.
    pub run_id: RunId,
}

impl RunRef {
    /// The order of the run list: `Less` when `self` comes before `other`. A later run id
    /// comes first; for equal run ids the space decides and then the workflow, in rising order.
    pub fn list_order(&self, other: &RunRef) -> std::cmp::Ordering;
}

/// One run, as a list shows it.
pub struct RunSummary {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The workflow of the run.
    pub workflow: WorkflowName,
    /// The id of the run.
    pub run_id: RunId,
    /// The status of the run.
    pub status: RunStatus,
    /// When the daemon created the run.
    pub started_at: Timestamp,
    /// When the run reached a finished status. Absent before that.
    pub ended_at: Option<Timestamp>,
    /// True when the daemon accepted a cancel command for the run. In a run that is not
    /// finished it means that the run is being stopped.
    pub cancel_requested: bool,
    /// How the run was started.
    pub trigger: Trigger,
    /// Who started it.
    pub started_by: Actor,
    /// The interval the run covers.
    pub interval: Interval,
    /// The version of the workflow the run started from.
    pub workflow_version: u32,
}

impl RunSummary {
    /// The summary of the run that the two documents describe.
    pub fn new(state: &RunState, context: &RunContext) -> RunSummary;
    /// The address of the run.
    pub fn run_ref(&self) -> RunRef;
}

/// One command of a run: a step, or a command of a hook or of a notification.
pub struct StepView {
    /// Which command.
    pub step: StepKey,
    /// The steps that must succeed before this one starts, as the workflow lists them.
    /// Empty for a command of a hook or of a notification.
    pub needs: Vec<StepId>,
    /// The status.
    pub status: StepStatus,
    /// Why the step was not run. Present with the status `not_run`.
    pub not_run: Option<NotRunReason>,
    /// The run whose output this step reuses. Present with the status `reused`.
    pub reused_from: Option<RunId>,
    /// When the next attempt is due. Present with the status `waiting_for_retry`.
    pub retry_at: Option<Timestamp>,
    /// What the latest attempt was started with: the command, the working directory, the
    /// machine and the variables that are not secret. Absent until the first attempt starts.
    pub invocation: Option<Invocation>,
    /// The attempts, oldest first.
    pub attempts: Vec<Attempt>,
}

/// One run with everything the daemon recorded about it.
pub struct RunDetail {
    /// The run.
    pub run: RunSummary,
    /// The hash of the workflow file the run started from.
    pub workflow_hash: ContentHash,
    /// 1 for a run that is not a rerun; for a rerun, the number of the run it is based on plus 1.
    pub run_attempt: u32,
    /// The value of every parameter of the workflow, by parameter name.
    pub params: std::collections::BTreeMap<String, serde_json::Value>,
    /// The names of the parameters whose value the caller gave.
    pub overridden: std::collections::BTreeSet<String>,
    /// The variables of the space as the run started, by key.
    pub vars: std::collections::BTreeMap<String, String>,
    /// The cancel and resume commands the daemon accepted for the run, oldest first.
    pub requests: Vec<RunRequest>,
    /// The steps in the order of the workflow file, then the commands of hooks and
    /// notifications that have a state.
    pub steps: Vec<StepView>,
}

impl RunDetail {
    /// The view of a run. `workflow` is the workflow the run started from, and `steps` the
    /// step states of the run, in any order.
    pub fn new(
        state: &RunState,
        context: &RunContext,
        workflow: &Workflow,
        steps: Vec<StepState>,
    ) -> RunDetail;
}
```

The types `RunState`, `RunContext`, `StepState`, `RunStatus`, `StepStatus`, `StepKey`, `NotRunReason`, `Invocation`, `Attempt`, `RunRequest`, `Actor` and `Trigger` are those of `pero_contracts::state`; `Workflow` is `pero_contracts::workflow::Workflow`.

### 5.8 The run commands

```rust
/// Starts a run of a workflow. The run is created and the answer comes at once; the command
/// does not wait for the run to finish.
pub struct RunStartRequest {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The name of the workflow.
    pub workflow: WorkflowName,
    /// Values for parameters of the workflow, by parameter name. A parameter that is not
    /// named gets its default.
    pub params: std::collections::BTreeMap<ParamName, ParamValue>,
}

/// Starts a new run that runs one step of an earlier run again, and every step after it.
/// The steps before it are reused from the earlier run.
pub struct RunRerunRequest {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The name of the workflow.
    pub workflow: WorkflowName,
    /// The earlier run.
    pub run_id: RunId,
    /// The first step that runs again.
    pub from_step: StepId,
}

/// Continues a run that needs attention: the lost step runs again, on the responsibility of
/// the caller.
pub struct RunResumeRequest {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The name of the workflow.
    pub workflow: WorkflowName,
    /// The run.
    pub run_id: RunId,
}

/// Stops a run that is not finished.
pub struct RunCancelRequest {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The name of the workflow.
    pub workflow: WorkflowName,
    /// The run.
    pub run_id: RunId,
}

/// The answer of the commands that start or change one run.
pub struct RunResponse {
    /// The run as it is after the daemon accepted the command.
    pub run: RunSummary,
}

/// The number of runs in an answer of `run_list` when the request names none.
pub const DEFAULT_RUN_LIST_LIMIT: u32 = 50;
/// The most runs in an answer of `run_list`.
pub const MAX_RUN_LIST_LIMIT: u32 = 500;

/// Lists runs, newest first.
pub struct RunListRequest {
    /// Only runs of this space. Without it: the runs of every space the caller sees.
    pub space: Option<SpaceName>,
    /// Only runs of this workflow. Needs `space`.
    pub workflow: Option<WorkflowName>,
    /// `true`: only runs that are not finished. Left out or `false`: finished runs too.
    pub active: Option<bool>,
    /// The most runs in one answer: 50 when left out, and at most 500.
    pub limit: Option<std::num::NonZeroU32>,
    /// Only the runs that follow this address in the list: send the `next` of the answer
    /// before to read on, until an answer has no `next`. An answer with a `next` can hold
    /// fewer runs than `limit`, also none: only an answer without `next` ends the list.
    pub after: Option<RunRef>,
}

impl RunListRequest {
    /// True when the request asks only for runs that are not finished: `active` is
    /// `Some(true)`.
    pub fn active_only(&self) -> bool;
    /// The most runs the answer may hold: `limit`, or `DEFAULT_RUN_LIST_LIMIT` without it,
    /// and never more than `MAX_RUN_LIST_LIMIT`.
    pub fn effective_limit(&self) -> u32;
}

/// The answer of `run_list`.
pub struct RunListResponse {
    /// The runs, newest first.
    pub runs: Vec<RunSummary>,
    /// The address at which this answer stopped: send it as `after` to read on. Without it
    /// the answer holds the list to its end; with it, nothing says that a run follows.
    /// It is the last run of `runs`, unless the daemon ended the answer early: then it can be
    /// another address, and `runs` can hold fewer runs than the limit, also none.
    pub next: Option<RunRef>,
}

/// Shows one run: what it was started with, and every step with its attempts.
pub struct RunShowRequest {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The name of the workflow.
    pub workflow: WorkflowName,
    /// The run.
    pub run_id: RunId,
}
```

`ParamName` and `ParamValue` are those of `pero_contracts::workflow`.

The comments of `after` of `RunListRequest` and of `next` of `RunListResponse` are as 021 reworded them.

### 5.9 The log command

```rust
/// The number of entries in an answer of `run_log` when the request names none.
pub const DEFAULT_LOG_LIMIT: u32 = 200;
/// The most entries in an answer of `run_log`.
pub const MAX_LOG_LIMIT: u32 = 1_000;
/// The number of bytes of log in an answer of `run_log` when the request names none.
pub const DEFAULT_LOG_BYTES: u32 = 262_144;
/// The most bytes of log in an answer of `run_log`.
pub const MAX_LOG_BYTES: u32 = 1_048_576;

/// Reads the log of one attempt of a step. Without `after` the answer holds the end of the
/// log; with `after` it holds the entries from that position on, which is how a log is followed.
pub struct RunLogRequest {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The name of the workflow.
    pub workflow: WorkflowName,
    /// The run.
    pub run_id: RunId,
    /// The step: a step id, or the key of a command of a hook or of a notification, such as
    /// `on_failure.0`.
    pub step: StepKey,
    /// The number of the attempt. Without it: the latest attempt of the step.
    pub attempt: Option<u32>,
    /// A position in the log: the `next` of the answer before, or `0` for the start of the
    /// log. Needs `attempt`.
    pub after: Option<LogPosition>,
    /// Only the lines whose text contains this text, exactly as written.
    pub search: Option<String>,
    /// The most entries in one answer: 200 when left out, and at most 1000.
    pub limit: Option<std::num::NonZeroU32>,
    /// The most bytes of log in one answer, counted as in the log file: 262144 when left
    /// out, and at most 1048576. The first entry is returned even when it is larger.
    pub max_bytes: Option<std::num::NonZeroU32>,
}

/// One entry of a log with its position.
pub struct LogItem {
    /// The position of the entry in the log. A note about a dropped middle has the position
    /// of the first dropped entry.
    pub position: LogPosition,
    /// The entry: a line of output or a part of one, or the note.
    pub entry: LogEntry,
}

/// The answer of `run_log`.
pub struct RunLogResponse {
    /// The number of the attempt whose log was read.
    pub attempt: u32,
    /// The entries, in the order of the log.
    pub entries: Vec<LogItem>,
    /// The position to send as `after` in order to read on: the end of the log, as it was
    /// read, when `more` is false, and otherwise the position at which the answer stopped.
    pub next: LogPosition,
    /// True when the answer stopped before the daemon had read the log to its end: read on
    /// with `next` as `after`. Either a limit of the request refused the entry at `next`, or
    /// the daemon had read as much of the log as one answer may read; the answer can then
    /// hold few entries or none, and an entry need not follow `next`.
    pub more: bool,
    /// True when the attempt had ended before the log was read. With `more` false, the
    /// answer then reaches the end of the whole log, and nothing will be added to it.
    pub ended: bool,
}

/// The number of bytes that an entry takes in a log file, with its line feed.
pub fn log_entry_bytes(entry: &LogEntry) -> u64;

/// Counts the entries and the bytes of one answer against the two limits of a request.
pub struct LogBudget { /* private */ }

impl LogBudget {
    /// A budget with nothing taken. A limit that is `None` is the default, and a limit above
    /// the maximum is the maximum.
    pub fn new(
        limit: Option<std::num::NonZeroU32>,
        max_bytes: Option<std::num::NonZeroU32>,
    ) -> LogBudget;
    /// `LogBudget::new(request.limit, request.max_bytes)`.
    pub fn of(request: &RunLogRequest) -> LogBudget;
    /// The most entries.
    pub fn limit(&self) -> u32;
    /// The most bytes.
    pub fn max_bytes(&self) -> u32;
    /// How many entries were taken.
    pub fn entries(&self) -> u32;
    /// How many bytes the taken entries have.
    pub fn bytes(&self) -> u64;
    /// Takes the entry into the answer when it fits, and says whether it did.
    pub fn take(&mut self, entry: &LogEntry) -> bool;
}
```

`LogEntry` and `LogPosition` are those of `pero_contracts::step_log`.

The comments of `next` and of `more` of `RunLogResponse` are as 021 reworded them.

## 6. Behaviour

“Reading” a type means `serde_json::from_str` for that type, and “writing” it means `serde_json::to_string`. `Ex1` to `Ex12`, and the inputs `CTX`, `ST`, `SF`, `SL`, `SA`, `SH` and `WF`, are those of section 8. “The request prefix of a command” is the text `the request of `, the name of the command and ` is not valid: `, for example `the request of run_start is not valid: `.

Where no other task is named, D and a number is a decision of section 2 and A and a number an assumption of section 12; no statement has these letters. The letters of the statements: G general, P the protocol, C commands, E errors, R reading a request, N answers, W who calls, H the backend, V the run views, Q the requests, L the log, K schemas, X workspace. Section 7 has the letters S and B.

### General

- G1. No public function of the module panics, whatever it is given: `route` for any two texts; `command` and `command_path` for any text; `decode_request` for any bytes; `decode_response` for any status and any bytes; `encode_response` and `encode_error` for any value; `ApiError::new` for any text; `RunSummary::new` and `RunDetail::new` for any documents; `log_entry_bytes` and `LogBudget::take` for any entry, also one that `LogEntry::encode` refuses.
- G2. Every type of section 5 has the traits of the “Derives” list and is `Send + Sync + 'static`. `ApiError` and `ResponseError` implement `std::error::Error`.
- G3. The module does no input or output, reads no clock and no environment variable, and does not use Tokio.

### The protocol

- P1. `API_PREFIX` is `/v1/`, `API_METHOD` is `POST`, `STATUS_OK` is 200, `MAX_REQUEST_BYTES` is 1 048 576 and `MAX_MESSAGE_CHARS` is 512.
- P2. `command_path(name)` is `API_PREFIX` followed by `name`, for any text: `command_path("run_start")` is `/v1/run_start`, and `command_path("")` is `/v1/`.
- P3. `route(method, target)` returns `Ok(info)` exactly when `target` equals `command_path(info.name)` for an entry `info` of `COMMANDS` and `method` equals `POST`. The result is that entry.
- P4. The target is checked first. When it is not the path of a command, the result is `Err` with the code `unknown_command`, whatever the method is. The comparison is exact, byte for byte: nothing is trimmed, decoded or folded. So these targets name no command: `/v1/nope`; `/v1/run_start/`; `/v1/run_start?x=1`; `/v1/RUN_START`; `/v1//run_start`; `v1/run_start`; `/v2/run_start`; `/run_start`; `/v1/`; `/v1`; `/`; the empty text; `/v1/run%5Fstart`. The message is what `ApiError::new` makes of this text: `no command has the path ` followed by the first 64 characters of the target in the form that `{:?}` writes, for example `no command has the path "/v1/nope"`. So the message is exactly that text where `ApiError::new` cuts nothing, and its first `MAX_MESSAGE_CHARS` characters otherwise: for the target `/v1/` followed by 200 characters U+10FFFF, each of which `{:?}` writes as the ten characters `\u{10ffff}`, the text has 630 characters and the message is its first 512.
- P5. When the target is the path of a command and the method is not exactly `POST`, the result is `Err` with the code `method_not_allowed`: for `GET`, `PUT`, `HEAD`, `post`, `Post`, `POST ` with a space, and the empty text. The message is `the command `, the name, ` is called with POST, not with ` and the first 16 characters of the method in the form that `{:?}` writes, for example `the command run_show is called with POST, not with "GET"`. `ApiError::new` never cuts this text: with a name of at most 64 characters (C5) it has at most 269 characters, and for `run_show` and a method of 40 characters U+10FFFF it has 213.

### Commands

- C1. Each of the seven request types implements `Command` with the `NAME`, the `Response`, `READ_ONLY` and `LEVEL` of the table of section 5.2.
- C2. `space()` returns `Some(&self.space)` for the six requests whose `space` is required, and `self.space.as_ref()` for `RunListRequest`: `None` for the default request.
- C3. `CommandInfo::of::<C>()` has `name` equal to `C::NAME`, `read_only` equal to `C::READ_ONLY` and `level` equal to `C::LEVEL`. `(info.request_schema)()` equals `schemars::schema_for!(C)` and `(info.response_schema)()` equals `schemars::schema_for!(C::Response)`, compared as JSON values. The function is usable in a constant: `const INFO: CommandInfo = CommandInfo::of::<RunShowRequest>();` compiles. All of this holds for a type that implements `Command` outside the crate.
- C4. The first seven entries of `COMMANDS` are the seven commands of the table of section 5.2, in its order. Each equals `CommandInfo::of` of its request type in `name`, `read_only`, `level` and in what the two schema functions return. No statement says how many entries `COMMANDS` has or which names the later entries have: 016 appends to it, and a later wave may add a run command.
- C5. For every entry of `COMMANDS`: the name is 1 to 64 characters from `a` to `z`, `0` to `9` and `_` and starts with a letter; no other entry has the same name; `command(name)` returns the entry; `route("POST", &command_path(name))` returns it.
- C6. `command(name)` is `None` for a text that is not the name of an entry: the empty text, `run`, `RUN_START`, `run_start` followed by a space, `/v1/run_start`.
- C7. `validate` returns `Ok(())` for every value of `RunStartRequest`, `RunRerunRequest`, `RunResumeRequest`, `RunCancelRequest` and `RunShowRequest`, and for a command that does not override it. Q6 and Q7 give the rules of the other two.

### Errors

- E1. The eleven codes have the texts and the statuses of the table of section 5.3. `as_str`, `Display` and the JSON string of a code all give its text, and `status()` its status. `ErrorCode::ALL` holds the eleven codes in the order of the table.
- E2. Reading a code accepts exactly the eleven texts as JSON strings. It rejects every other string, such as `NotFound`, `NOT_FOUND`, `not-found`, `notfound` and the empty string, and a number, a boolean, `null` and a list.
- E3. `ApiError::new(code, message)` has that code. Its message is the given text when the text has at most `MAX_MESSAGE_CHARS` characters, and otherwise the first `MAX_MESSAGE_CHARS` characters of it; characters are counted, not bytes, so the result is valid text for any input. `error.status()` is `error.code.status()`. `Display` of an `ApiError` writes the message and nothing else, and `std::error::Error::source` is `None`.
- E4. An `ApiError` is written as an object with `code` and then `message`, and an `ErrorBody` as an object with the one member `error`: `Ex11`. Reading either rejects an unknown member, a missing member, a code that E2 rejects and a message that is not a string.
- E5. The two types are plain data. Reading keeps a message of any length and any text as it is, also the empty text, and a struct built from its fields is written as it is: only `ApiError::new` cuts.

### Reading a request

- R1. `decode_request::<C>(body)` checks in this order and returns the first failure: the length (R2); that the body is a JSON object (R3, R4); that the object reads as `C` (R5); `C::validate` (R6). When nothing fails it returns `Ok` with the request.
- R2. A body of more than `MAX_REQUEST_BYTES` bytes gives the code `too_large` and the message `the request of `, the name, ` has `, the number of bytes of the body, ` bytes, more than the 1048576 that a request may have`. A body of exactly `MAX_REQUEST_BYTES` bytes is not too large: 1 048 574 spaces followed by `{}` read as the default `RunListRequest`.
- R3. A body of zero bytes is read as `{}`. So `decode_request::<RunListRequest>(b"")` is `Ok(RunListRequest::default())`, and for `RunStartRequest` the empty body fails as `{}` does, by R5.
- R4. When the first byte of the body that is not a space, a tab, a line feed or a carriage return is not `{`, or the body holds only such bytes, the code is `bad_request` and the message is the request prefix followed by `expected a JSON object`. That is the result for `[]`, `["team","portal-export"]`, `null`, `"x"`, `5`, `true`, one space, and `{}` behind a byte order mark.
- R5. When `serde_json::from_slice::<C>` fails on the body, the code is `bad_request`, and the message is what `ApiError::new` makes of the request prefix followed by the `Display` text of the `serde_json` error. This is the result for: text that is not JSON, such as `{"space":`; bytes that are not UTF-8 inside a string; anything but white space after the object; a member the type does not have; a missing required member; a member that occurs twice; a value of the wrong JSON type; and a value that its type refuses. So, where `ApiError::new` cuts nothing, the message is exactly the request prefix followed by the `Display` text of the error that `serde_json::from_slice::<C>` returns for the body, and it contains: for a member the type does not have and for a missing required member, the name of that member; for a name, a run id, a step key, a parameter name or a log position that its type refuses, the `Display` text of the typed error of that type (`NameError`, `RunIdError`, `StepKeyError`, `ParamNameError`, `LogPositionError`). A longer message is cut by R8, and then it need not contain them.
- R6. When `validate` returns an error, `decode_request` returns that error unchanged.
- R7. Reading accepts what is valid and not canonical, and gives the same request: the members in any order, any white space between the tokens, and `null` for a member that may be left out, except for `params` (Q3).
- R8. No message of an error of `decode_request` has more than `MAX_MESSAGE_CHARS` characters: `{"limit":"…"}` with 10 000 letters in the string gives a message of exactly 512 characters.

### Answers

- N1. `encode_error(&error)` returns `error.status()` and the bytes of `serde_json::to_vec(&ErrorBody { error })` for a copy of the error: for the error of `Ex11`, the status 404 and exactly the text of `Ex11`.
- N2. `encode_response::<C>(&Ok(response))` returns `STATUS_OK` and the bytes of `serde_json::to_vec(&response)`. `encode_response::<C>(&Err(error))` returns what `encode_error(&error)` returns.
- N3. When `serde_json::to_vec` fails for the answer, which no type of this module makes it do and which a test shows with a `Command` of its own, `encode_response` returns the status 500 and a body that reads as an `ErrorBody` with the code `internal` and a message that starts with `the answer of `, the name of the command and ` could not be written`.
- N4. `decode_response::<C>(STATUS_OK, body)` returns `Ok(response)` when `body` reads as `C::Response`, and otherwise `Err(ResponseError::Malformed { command: C::NAME, status: 200, .. })`: for an empty body, for an object with an unknown member, and for the body of an error.
- N5. `decode_response::<C>(status, body)` with any other status returns `Err(ResponseError::Api(error))` when `body` reads as an `ErrorBody`, with the error of the body. The body decides and the status is not compared with the code: the status 404 with a body whose code is `conflict` gives an error with the code `conflict`. When the body does not read as an `ErrorBody`, the result is `Err(ResponseError::Malformed { command: C::NAME, status, .. })` with the given status: for an empty body, for the body of a success, for an unknown code and for an unknown member.
- N6. For every `result`, `decode_response::<C>` of what `encode_response::<C>(&result)` returns gives `Ok(response)` with an equal answer for `Ok(response)`, and `Err(ResponseError::Api(error))` with an equal error for `Err(error)`.
- N7. `Display` of `ResponseError::Api(error)` writes the message of the error. `Display` of `Malformed` writes `the answer of `, the command, ` with the status `, the status, ` is not valid: ` and the text of the `serde_json` error, and its `source` is that error. `ApiError` converts into `ResponseError::Api` with `From`.

### Who calls

- W1. The three levels have the texts `reader`, `member` and `administrator`: `as_str`, `Display` and the JSON string give them, and reading accepts exactly these strings. They order `Reader < Member < Administrator`.
- W2. Two `Caller::Local` values are equal exactly when their `uid` is equal.

### The backend

- H1. A type that implements `Handle<C>` for each of the seven request types is a `RunBackend` without a further `impl`. A function with the bound `B: RunBackend` can call `handle` with each of the seven request types, and the type of the request selects the implementation: `backend.handle(&caller, RunListRequest::default())` needs no type annotation.
- H2. The future of `handle` need not be `Send`, and the backend need not be `Send` or `Sync`: an implementation that keeps its state in an `Rc<RefCell<…>>` compiles and works.
- H3. `Handle<C>` can be implemented for one command alone, and for a type that implements `Command` outside the crate. With such a backend, the function `serve` of section 5.6 gives for a body that reads the status and the body of N2, and for a body that does not read the status and the body of the error of `decode_request`, without calling the backend.

### The run views

- V1. A `RunRef` is written as an object with `space`, `workflow` and `run_id`: `Ex6`. `a.list_order(&b)` is `Less` when the run id of `a` is greater than that of `b`, as `RunId` orders; for equal run ids it is the order of the spaces, and for equal spaces the order of the workflows. It is `Equal` exactly when the two values are equal. Sorting the six addresses of section 8 with it gives the order shown there.
- V2. `RunSummary::new(state, context)` takes `space`, `workflow`, `run_id`, `status`, `started_at` and `ended_at` from the state, and `trigger`, `started_by`, `interval` and `workflow_version` from the context. `cancel_requested` is true exactly when `state.requests` holds a request of the kind `cancel`: it is false for no requests and for a resume request alone. Nothing of the two documents is compared: the names, the run id and the start time of the context are not looked at.
- V3. `summary.run_ref()` has the `space`, the `workflow` and the `run_id` of the summary.
- V4. `RunDetail::new(state, context, workflow, steps)` has `run` equal to `RunSummary::new(state, context)`; `workflow_hash`, `run_attempt`, `params`, `overridden` and `vars` equal to those of the context; and `requests` equal to those of the state.
- V5. Its `steps` are built like this:
  1. One view for every step of `workflow.steps`, in the order of that list. Its `step` is `StepKey::Step` of the id, and its `needs` is the `needs` of the step, in the order of the workflow. When `steps` holds a state with that key, `status`, `not_run`, `reused_from`, `retry_at`, `invocation` and `attempts` are those of the state. Otherwise the status is `waiting`, the four optional members are absent and `attempts` is empty.
  2. After them, one view for every other state of `steps`, in the order of their keys (012, statement K6), with `needs` empty and the other members from the state. These are the commands of hooks and notifications, and steps that the workflow does not have.
  3. When `steps` holds two states with the same key, the later one in the vector is used.
  4. The `format` and the `run_id` of a state are not looked at.

  `RunDetail::new(&ST, &CTX, &WF, vec![SH, SA, SL, SF])` is the value of `Ex2`: `fetch`, `load`, `report` in the order of the workflow, `report` without a state, then `archive`, which the workflow does not have, then `always.0`.
- V6. Members of the views and the answers. A member is required when its type is not an `Option`; it is written in the order of the table, an optional member at its place in the declaration of section 5 and only when it has a value.

  | Type | Required members, in the order written | Optional members |
  | --- | --- | --- |
  | `RunRef` | `space`, `workflow`, `run_id` | none |
  | `RunSummary` | `space`, `workflow`, `run_id`, `status`, `started_at`, `cancel_requested`, `trigger`, `started_by`, `interval`, `workflow_version` | `ended_at` |
  | `StepView` | `step`, `needs`, `status`, `attempts` | `not_run`, `reused_from`, `retry_at`, `invocation` |
  | `RunDetail` | `run`, `workflow_hash`, `run_attempt`, `params`, `overridden`, `vars`, `requests`, `steps` | none |
  | `RunResponse` | `run` | none |
  | `RunListResponse` | `runs` | `next` |
  | `LogItem` | `position`, `entry` | none |
  | `RunLogResponse` | `attempt`, `entries`, `next`, `more`, `ended` | none |

  A list, a set or a map of these types (`needs`, `attempts`, `params`, `overridden`, `vars`, `requests`, `steps`, `runs`, `entries`) has the required form of section 3: it is always written, also when it is empty, and reading requires it. A `StepView` without `needs`, and one with `"attempts": null`, is rejected. Reading rejects an unknown member and a missing required member, and takes `null` for an optional member as “no value”. The members whose types come from 012 and 015 are written and read as those specifications say; so the `process` of an attempt is `{"pid":4242,"start":"…"}`, and `start` is any text, kept as it is.
- V7. `serde_json::to_string_pretty` of the value of `Ex1`, of `Ex2` and of `Ex10` gives exactly the text of the example, and reading that text gives an equal value. Writing the values of `Ex8` and `Ex12` gives exactly their texts.

### The requests

- Q1. Members of the requests, with the same meaning of the columns as in V6. `params`, a map in the optional form of section 3, stands with the optional members.

  | Type | Required members, in the order written | Optional members |
  | --- | --- | --- |
  | `RunStartRequest` | `space`, `workflow` | `params` |
  | `RunRerunRequest` | `space`, `workflow`, `run_id`, `from_step` | none |
  | `RunResumeRequest`, `RunCancelRequest`, `RunShowRequest` | `space`, `workflow`, `run_id` | none |
  | `RunListRequest` | none | `space`, `workflow`, `active`, `limit`, `after` |
  | `RunLogRequest` | `space`, `workflow`, `run_id`, `step` | `attempt`, `after`, `search`, `limit`, `max_bytes` |

- Q2. Writing leaves out an `Option` that is `None`, and `params` when it is empty. `active` is an `Option` like the others: `Some(false)` is written as `"active":false`, and only `None` is left out. So the default `RunListRequest` is written as `{}`, and `Ex3` to `Ex7` and `Ex9` are the exact texts of the values that section 8 describes. Reading each of these texts gives the value back.
- Q3. Reading: a member whose type is an `Option` is `None` when it is missing and when it is `null`; so `{"active":null}` reads as the default `RunListRequest`, and `{"active":false}` as a request with `active` equal to `Some(false)`. `active` takes only `true`, `false` and `null`: the string `"true"` and the number `1` are rejected. `params`, the one member of a request in the optional form of section 3, is the empty map when it is missing, and `params` that is `null` is rejected.
- Q4. `params` is an object. A key is a parameter name by the rule of `workflow::ParamName`, and a value is a `workflow::ParamValue`: a string, a number or a boolean. A key that occurs twice is rejected, with a message that contains `the parameter `, the name and ` occurs twice`. A value that is `null`, a list or an object is rejected. A number is kept by value, and a whole number stays apart from a number with a fraction: `{"a":3,"b":3.0}` is written back as `{"a":3,"b":3.0}`. The spelling of a number is not kept: `1e3` is written back as `1000.0`, `1.50` as `1.5` and `-0` as `-0.0`; and a whole number outside the range from -9223372036854775808 to 18446744073709551615, such as `18446744073709551616`, is read as a number with a fraction and written back with an exponent (011, statement P3).
- Q5. `limit` and `max_bytes` are whole numbers from 1 to 4 294 967 295. Reading rejects `0`, `-1`, `4294967296`, `5.0`, `1.5` and the string `"5"`. `attempt` is a whole number from 0 to 4 294 967 295. The number 0 is read, as the `u32` members of the state documents read it (012, statement V6); no attempt has that number, so B12 answers it with `not_found`.
- Q6. `RunListRequest::validate` returns an error exactly when `workflow` is `Some` and `space` is `None`. The error has the code `bad_request` and the message `the request of run_list is not valid: the member workflow needs the member space`. `effective_limit()` is `DEFAULT_RUN_LIST_LIMIT`, 50, without `limit`; the value of `limit` up to `MAX_RUN_LIST_LIMIT`, 500; and 500 for every larger value. `active_only()` is true exactly when `active` is `Some(true)`: it is false for `None` and for `Some(false)`.
- Q7. `RunLogRequest::validate` checks two rules in this order and returns the first failure, with the code `bad_request`: `after` is `Some` and `attempt` is `None`, with the message `the request of run_log is not valid: the member after needs the member attempt`; `search` is the empty text, with the message `the request of run_log is not valid: the member search is empty`.
- Q8. `step` of a `RunLogRequest` is a step key: `fetch` and `on_failure.0` are read, and `fetch.0` is rejected. `from_step` of a `RunRerunRequest` is a step id: `on_failure.0` is rejected.
- Q9. Every request rejects a member that its table does not list. Among them are the members that a later wave may add: `interval` and `run_id` in a start request; and `params` in a rerun request.

### The log

- L1. `DEFAULT_LOG_LIMIT` is 200, `MAX_LOG_LIMIT` is 1000, `DEFAULT_LOG_BYTES` is 262 144 and `MAX_LOG_BYTES` is 1 048 576.
- L2. `log_entry_bytes(entry)` is, for a line, `LINE_PREFIX_LEN + text.len() + 1`, and for a note 43 plus the number of decimal digits of `bytes` plus the number of decimal digits of `lines`. For every entry that `LogEntry::encode` accepts, this is the number of bytes that `encode` appends. For an entry that `encode` refuses the same formula holds: a line of 20 000 bytes gives 20 030, and a note with `bytes` and `lines` equal to 0 gives 45.
- L3. `LogBudget::new(limit, max_bytes)` has `limit()` equal to `DEFAULT_LOG_LIMIT` for `None` and otherwise to the given number or `MAX_LOG_LIMIT`, whichever is smaller; `max_bytes()` equal to `DEFAULT_LOG_BYTES` for `None` and otherwise to the given number or `MAX_LOG_BYTES`, whichever is smaller; and `entries()` and `bytes()` equal to 0. `LogBudget::of(&request)` equals `LogBudget::new(request.limit, request.max_bytes)`.
- L4. `take(entry)` returns true exactly when all of this holds: no earlier call of `take` on this budget returned false; `entries()` is below `limit()`; and `entries()` is 0, or `bytes()` plus `log_entry_bytes(entry)` is at most `max_bytes()`. It then adds 1 to `entries()` and the bytes of the entry to `bytes()`. Otherwise it returns false and changes neither number, and every later call returns false too, also for an entry that would fit.
- L5. So the first entry offered is always taken, also when it is larger than `max_bytes()`; `entries()` never exceeds `limit()`; and `bytes()` exceeds `max_bytes()` only when the first entry alone is larger, and then no second entry is taken.
- L6. A `LogItem` is written as an object with `position`, a string of digits, and then `entry`, in the JSON form of 015. A `RunLogResponse` is written with the members of V6: `Ex10`.
- L7. For a `RunLogResponse` whose entries were all taken by one `LogBudget`, in any order of lines and notes, the text that `serde_json::to_string` writes has at most `6 × bytes() + 128` bytes. The bound is nearly reached by lines of 16 384 characters U+0001: 63 of them fit `MAX_LOG_BYTES`, with `bytes()` equal to 1 034 082, and the answer then has more than 6 190 000 bytes, of the 6 204 620 that the bound allows. An answer with no entries has at most 128 bytes.

### Schemas

- K1. `schemars::schema_for!` of each of the seven request types gives a root with `"type": "object"`, `"additionalProperties": false`, a `description` that is not empty, and `properties` whose names are exactly the members of the table of Q1. Every property has a `description` that is not empty. The `required` list holds exactly the required members of Q1; for `RunListRequest` it is missing or empty.
- K2. In these schemas `limit` and `max_bytes` have `"minimum": 1` and `"maximum": 4294967295`, `attempt` has `"minimum": 0` and `"maximum": 4294967295`, and `search` has `"minLength": 1`.
- K3. The root of the schema of `RunListRequest` has `"dependentRequired": {"workflow": ["space"]}`, and that of `RunLogRequest` has `"dependentRequired": {"after": ["attempt"]}`.
- K4. Checked with `jsonschema` against the schema of its request type, each of these is valid: `Ex3`, `Ex4`, `Ex5`, `Ex6` for each of its three types, both texts of `Ex7`, both texts of `Ex9`, and `{"space":null}` and `{"active":null}` for `RunListRequest`. Each of these is not valid: `"active": "yes"`; a request with an unknown member; a request without a required member; `{"workflow":"w"}` for `RunListRequest`; a `RunLogRequest` with `after` and without `attempt`; `"limit": 0`; `"search": ""`; a start request with `"params": {"Bad-Name": 1}`, with `"params": {"a": null}` and with `"params": null`; a `space` that is `Team`; a `step` that is `fetch.0`.
- K5. A body that `decode_request` accepts is valid against the schema of its request, with one exception, which is not part of the contract: `serde`’s derived readers also take an object given as a list of its members in order, such as `"after": ["team","w","2026-12-10T03-00-02Z_k7f2"]`, and no test relies on it either way. The schema is wider than the reader in these cases, which a client must not rely on: a member that occurs twice; a `null` for the member that another one needs (`{"workflow":"w","space":null}`, and `after` with `"attempt": null`); a run id that has the form of one and names no real time, such as `2026-13-40T25-61-61Z_k7f2`; a position of twenty digits above 18446744073709551615; and a whole number written with a zero fraction, such as `"limit": 5.0`.
- K6. `schemars::schema_for!` of `RunResponse`, `RunListResponse`, `RunDetail`, `RunLogResponse`, `RunSummary`, `StepView`, `RunRef`, `LogItem`, `ApiError` and `ErrorBody` gives a root with `"type": "object"`, `"additionalProperties": false` and a `required` list that holds exactly the required members of V6 or, for the last two, of E4. The values of `Ex1`, `Ex2`, `Ex8`, `Ex10`, `Ex11` and `Ex12` are valid against the schema of their type. The schemas of `ErrorCode` and of `AccessLevel` name exactly the texts of E1 and W1, in one of the two shapes that statement S4 of 012 describes.

### Workspace

- X1. `scripts/check.sh` passes in the task worktree.
- X2. In the root `Cargo.toml`, the entry `serde_json` of `[workspace.dependencies]` has `default-features = false` and a feature list that holds `std` and `float_roundtrip`.
- X3. In every build of the workspace, also of `pero-contracts` alone, a number with a fraction that `serde_json` writes reads back as the same value: a start request whose body holds `"params":{"a":902233.9141763181}` is read and written back with `902233.9141763181`. In a build without the feature it is written back as `902233.914176318`.
- X4. `CLAUDE.md` holds the two insertions of section 3, word for word, at the places it names, and differs from main in nothing else.
- X5. The branch changes, outside `tasks/013-contracts-api/` and `docs/open-questions.md`, only files under `crates/pero-contracts/src/api/` and `tests/acceptance/tests/contracts_api/`, the one line of the root `Cargo.toml` and the two insertions of `CLAUDE.md`. `Cargo.lock`, the manifests of the crates and `crates/pero-contracts/src/lib.rs` are as on main.
- X6. Every public item of the module has a documentation comment with the meaning that section 5 gives it; for a request type and its members the wording is that of section 5. The module documentation describes the protocol of section 5.1 and gives, in short, the rules of section 7: what the server does with a request, the order of the checks of a backend, and the meaning of each error code.

## 7. What the server and the backend keep

No function of this module can check these rules: they say what the server does with a connection and what a backend does with a request. They are part of the contract, because a client relies on them. The tasks named at each group keep them and owe the tests for them; section 11 passes them on.

### The server (150, and 020 for what it serves)

- S1. For one HTTP request the server calls `route` with the method and the request target as they stand in the request line. On an error it answers with `encode_error` and does not read the request further than it must.
- S2. The server builds the `Caller` from the peer of the connection: `Caller::Local` with the user id that the operating system reports for the socket. When it cannot read the user id, it answers with the code `unauthenticated` and calls no backend.
- S3. The server reads at most `MAX_REQUEST_BYTES` bytes of the body. For a longer body it answers with the code `too_large`; it may do so from the `Content-Length` header alone. It does not look at the `Content-Type` of a request.
- S4. The server gives the body to `decode_request`; on an error it answers with `encode_error` and calls no backend. Otherwise it calls `Handle::handle` of the backend with the caller and the request, and answers with `encode_response`.
- S5. The status and the body of an answer are exactly what `encode_response` or `encode_error` returned. The answer has the header `Content-Type: application/json`. An answer with the code `method_not_allowed` also has the header `Allow: POST`.
- S6. A failure of the server itself, such as a backend that is not ready, is answered in the same format, with the code `internal` or `unavailable`.

### Every backend (the stub of 150 and 151, the assembly of 300, and 140 for B1 to B3)

- B1. The backend finds the identity of the caller through the authentication interface. When there is none, for example for a user id without a user, it answers `unauthenticated`. A command that records who did something records `Actor::User` with the name of that identity.
- B2. When `request.space()` is `Some(space)` and the space does not exist, or the caller has no level in it, the backend answers `not_found`, with the same message in both cases. The message is true in both: it says that the caller sees no such space, for example `no space team is visible to the caller`, and does not say that the space does not exist.
- B3. When the level of the caller in that space is below `C::LEVEL`, the backend answers `forbidden`.
- B4. After that: `not_found` when a workflow, a run, a step, an attempt or a log that the request names does not exist; then `invalid` when a value does not fit what the request names; then `conflict` when the state does not allow the command. The table below says which of them each command has.
- B5. The checks are made in the order B1, B2, B3, B4, and the first that fails gives the answer. So a caller who may not see a space learns nothing about what it holds (assumption A20).
- B6. A command that is answered with an error other than `internal` has changed nothing. After `internal` a part of the effect may be recorded, because the daemon failed in the middle of its work: a client reads the state again before it repeats the command. A command that is answered with a success has recorded its effect in the state before the answer is sent; it does not wait for a run or a step to finish.
- B7. `internal` is the answer when the daemon itself fails. The message names what failed and holds no secret value.
- B8. A backend may rely on `validate`: the server gives it only requests that `decode_request` returned.

### The run commands (the stub of 151; 110, 111, 200, 203, 210, 211 for what they implement)

| Command | Effect and answer | `not_found` | `invalid` | `conflict` |
| --- | --- | --- | --- | --- |
| `run_start` | Creates a run of the accepted version of the workflow. Its trigger is `manual` and `started_by` is the caller. A parameter that the request names gets the value of the request and is listed in `overridden`; every other parameter gets its default. A paused workflow starts like any other. The answer is the summary of the new run, with the status `queued` or `running` | The workflow has no accepted version in the space | A parameter that the workflow does not declare; a value that `ParamDef::check_value` refuses | The limit on parallel runs of the workflow refuses the run: it would be skipped, or the queue of one is taken. No run is created |
| `run_rerun` | Creates a new run of the current accepted version, based on the run `run_id`, from the step `from_step` on. Its trigger is `rerun` with `based_on` and `from_step`, its interval that of the earlier run, and its `run_attempt` that of the earlier run plus 1. The earlier run is not changed. The answer is the summary of the new run | The workflow has no accepted version; the run does not exist | `from_step` is not a step of the current version | The earlier run cannot be the base of a rerun in its state; or the limit on parallel runs refuses the new run |
| `run_resume` | Records a resume request of the caller in the run, and the lost step runs again. The answer is the summary of the run | The run does not exist | none | The status of the run is not `needs_attention` |
| `run_cancel` | Records a cancel request of the caller in the run, and the run is being stopped. The answer comes at once, with `cancel_requested` true; the run reaches `cancelled` later. For a run that already has a cancel request the command succeeds and records nothing new (assumption A21) | The run does not exist | none | The run is finished |
| `run_list` | Read-only. See B9 to B11 | none: a workflow without runs gives an empty list | none | none |
| `run_show` | Read-only. The answer is `RunDetail::new` of the run state, the run context, the workflow copy of the run and its step states | The run does not exist | none | none |
| `run_log` | Read-only. See B12 to B20 | The run or the step does not exist; the attempt does not exist (B12); the log was removed (B13) | `after` is not a position of the log (B16) | none |

- B9. `run_list` answers with the runs that match the request, in the order of `RunRef::list_order`. With `space`, those are runs of that space; without it, runs of every space in which the caller has at least the level `reader`. With `workflow`, only runs of that workflow, also when the workflow itself was deleted and its history remains. When `active_only()` is true, only runs whose status is not finished (`RunStatus::is_finished`); `active` equal to `false` filters nothing, like no `active`.
- B10. With `after`, the answer holds only runs for which `after.list_order(&run.run_ref())` is `Less`. A run with the address of `after` need not exist.
- B11. The answer holds at most `effective_limit()` runs, and `next` says where the list goes on. In this rule *the list* is the runs that match the request (B9), as the backend finds them while it answers. A run whose run state or run context the backend cannot use (114 says when) is not a run of the list: it is in no answer, and it is no failure of the command. (Text of 021: everything after the first clause of this rule, the five points below included.)
  1. An answer without `next` holds the list to its end: every run of the list that follows `after`, or every run of the list when the request has no `after`.
  2. An answer with `next` holds every run of the list that follows `after`, when the request has one, and does not follow `next`, and no other run. `next` follows `after`, when the request has one: `after.list_order(&next)` is `Less`. `next` is an address to read on from and promises nothing more: no run need have that address, and no run of the list need follow it.
  3. An answer with `next` is *full* or *cut*. Full: it holds `effective_limit()` runs, at least one more run of the list follows the last of them, and `next` is `run_ref()` of that last run. Cut: the backend stopped at a bound of its own on the addresses of the history that one answer examines (114 sets it); the answer holds the runs of the list that it found until then, `effective_limit()` of them, fewer or none, and `next` is the last address that it examined.
  4. The backend cuts an answer only when, among the addresses that it examined for that answer, more than its bound sets aside for them gave no run of the list: a run that it cannot use, a run that was gone when the backend came to it or, when `active_only()` is true, a run that had finished by then. A backend that meets no such address cuts no answer.
  5. A client reads the list by sending the request again with `after` set to the `next` of the answer before, until an answer has no `next`. It then has every run that was a run of the list from the first of those requests to the last, once and in the order of B9. In a history that does not change the walk ends: every `next` is an address that the history holds (point 3), every `next` follows the one before (point 2), and a history holds finitely many addresses. A walk is not a picture of the list at one moment. A run that is a run of the list for only a part of the walk, for example because it starts, is removed or, when `active_only()` is true, finishes on the way, is in one answer of the walk or in none; no run is in two, and the answers, read one after the other, are in the order of B9. A run that starts during the walk is promised to no answer, and it is in no answer whose `after` its address does not follow; it can be in a later answer all the same, because the order of B9 is one of addresses and not of the moments at which runs start. So a client may conclude neither that every run of its answers was a run of the list when the walk began, nor that a run which is in none of them did not exist while the walk went on.

### The log command (the stub of 151; 112 for the reading)

- B12. The attempt is the one the request names, or the latest attempt of the step when it names none. When the step has no such attempt, also for the number 0 and for a step that has not started, the answer is `not_found`. The answer of a success names the attempt in `attempt` (assumption A22).
- B13. The backend reads the step state first and the log after it. `ended` is true exactly when that attempt had an end time in the state that was read. When the log file of an attempt is missing, the answer is an empty log (no entries, `next` equal to `0`) while the attempt has not ended, and `not_found` after it has ended (assumption A22). A log file that has no header yet is an empty log (015, statement F7.1). Any other log file whose header `LogHeader::decode` refuses, as `Malformed` or as `Unsupported` (015, statement H3), is a failure of the daemon: `internal` (B7).
- B14. Without `after`, the answer holds the last entries of the log, in the order of the log: the backend offers the entries to one `LogBudget::of(&request)` from the last one backwards, and the answer holds those that `take` accepted. `next` is the end of the log and `more` is false.
- B15. With `after`, the answer holds the entries that the procedure of section 5.9 of the 015 specification returns for that position, in order, as far as the budget takes them: the backend offers them to one `LogBudget::of(&request)` from the first one on and stops at the first that `take` refuses. `next` is the position of that refused entry and `more` is true; when no entry was refused and the backend read the log to its end, `next` is the end of the log and `more` is false. The backend may stop before either, at a bound of its own on how much of a log one answer reads (112 sets it), when it has read that much from `after` on: the answer then holds the entries that the budget took until there, which may be none; `next` is the position after the last whole line that the backend read, from which a client reads on as from every `next` (B19); and `more` is true, although nothing says whether an entry follows `next`. Only an answer with `after` ends at that bound: B14 and B17 give an answer without `after` no such end. `next` is never below `after`, and it is above `after` whenever `more` is true. (Text of 021: the clause “and the backend read the log to its end”, the third and the fourth sentence, and the second half of the last.)
- B16. `after` is a position of the log when statement F3 of the 015 specification allows it: the position of an entry, a position inside the dropped middle, or the end of the log. For any other position, such as one inside an entry or beyond the end, the answer is `invalid`.
- B17. With `search`, only the lines whose `text` contains the search text, byte for byte and within one entry, are offered to the budget; the other lines are passed over and count against no limit of the request. The note is offered whenever the read passes it, with a search too. Without `after` the search goes from the end of the log backwards and stops when the budget refuses an entry or the start of the log is reached: the answer holds the last matching lines, and `next` and `more` are as B14 says. With `after` the search goes on until the budget refuses an entry, the log ends or the backend stops at its bound (B15), and `next` and `more` are as B15 says. (Text of 021: “of the request” in the first sentence, and the last sentence.)
- B18. Every entry of an answer carries its position. The note has the position of the first dropped entry, which can be below `after` (015, statement F3); the entry after it has that position plus the `bytes` of the note. The first entry of an answer may have `continued` set.
- B19. One answer is read from one version of the log file (015, statement F8.1). A client that sends back the `next` of each answer as `after`, with the `attempt` of the first answer, gets every line of the log once and in order, apart from the dropped middle, for which it gets the note (015, statement F8.3). This is a promise about the lines that decode: what a line of the file that `LogEntry::decode` refuses gives is decided by 112 (section 11).
- B20. `run_log` never waits for output. A client follows a log by asking again, and has the whole log when an answer has `ended` true and `more` false. (Text of 024: the whole log is the log file as the wrapper wrote it. When the attempt of the answer has the member `log_stop` in the answer of `run_show`, the wrapper gave the log up: the log ends before the end of the output, and the rest of the output is in no log. A client says so with the log and does not show the end of such a log as the end of the output. No answer of `run_log` carries the member; the two answers are joined by the step and the number of the attempt.)

## 8. Examples

Unless the text shows something else, the values use `2026-12-10T03-00-02Z_k7f2` as the run, `team` as the space and `portal-export` as the workflow. A timestamp in an example is the `Timestamp` that its text parses to.

The inputs are read with `serde_json::from_str` for the type named.

`CTX`, a `RunContext`, which is example E1 of the 012 specification:

```json
{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","space":"team","workflow":"portal-export","workflow_version":7,"workflow_hash":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","trigger":{"kind":"schedule","scheduled_for":"2026-12-10T03:00:00.000Z"},"started_by":{"kind":"daemon"},"started_at":"2026-12-10T03:00:02.417Z","interval":{"start":"2026-12-09T03:00:00.000Z","end":"2026-12-10T03:00:00.000Z"},"run_attempt":1,"params":{"full_refresh":false,"limit":250,"region":"eu"},"overridden":["limit","region"],"vars":{"BUCKET":"exports","PORTAL_API_URL":"https://portal.example/api"}}
```

`ST`, a `RunState`, which is example E2 of the 012 specification:

```json
{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","space":"team","workflow":"portal-export","status":"cancelled","started_at":"2026-12-10T03:00:02.417Z","ended_at":"2026-12-10T03:07:11.000Z","requests":[{"kind":"cancel","by":{"kind":"user","name":"alice"},"at":"2026-12-10T03:06:10.000Z"}]}
```

`SF`, `SL`, `SA` and `SH`, four `StepState` documents, for the steps `fetch`, `load` and `archive` and for the command `always.0`:

```json
{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"fetch","status":"failed","invocation":{"command":"uv run fetch.py","workdir":"/srv/pero/apps/tasks/portal","machine":"etl-1","env":{"PATH":"/usr/local/bin:/usr/bin:/bin","PERO_RUN_ID":"2026-12-10T03-00-02Z_k7f2"}},"attempts":[{"number":1,"started_at":"2026-12-10T03:00:03.000Z","ended_at":"2026-12-10T03:07:10.500Z","signal":15,"reason":"stopped","process":{"pid":4242,"start":"linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8412345"}}]}
```

```json
{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"load","status":"not_run","not_run":{"kind":"cancelled"},"attempts":[]}
```

```json
{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"archive","status":"success","attempts":[]}
```

```json
{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"always.0","status":"success","attempts":[]}
```

`WF`, a `pero_contracts::workflow::Workflow`, in its JSON form:

```json
{"format":1,"name":"portal-export","steps":[{"id":"fetch","run":"uv run fetch.py"},{"id":"load","needs":["fetch"],"run":"uv run load.py"},{"id":"report","needs":["load"],"run":"uv run report.py"}],"always":[{"run":"echo done"}]}
```

`Ex1`, the `RunSummary` that `RunSummary::new(&ST, &CTX)` returns. The text is what `serde_json::to_string_pretty` writes, without a line feed at the end:

```json
{
  "space": "team",
  "workflow": "portal-export",
  "run_id": "2026-12-10T03-00-02Z_k7f2",
  "status": "cancelled",
  "started_at": "2026-12-10T03:00:02.417Z",
  "ended_at": "2026-12-10T03:07:11.000Z",
  "cancel_requested": true,
  "trigger": {
    "kind": "schedule",
    "scheduled_for": "2026-12-10T03:00:00.000Z"
  },
  "started_by": {
    "kind": "daemon"
  },
  "interval": {
    "start": "2026-12-09T03:00:00.000Z",
    "end": "2026-12-10T03:00:00.000Z"
  },
  "workflow_version": 7
}
```

`Ex2`, the `RunDetail` that `RunDetail::new(&ST, &CTX, &WF, vec![SH, SA, SL, SF])` returns, written in the same way:

```json
{
  "run": {
    "space": "team",
    "workflow": "portal-export",
    "run_id": "2026-12-10T03-00-02Z_k7f2",
    "status": "cancelled",
    "started_at": "2026-12-10T03:00:02.417Z",
    "ended_at": "2026-12-10T03:07:11.000Z",
    "cancel_requested": true,
    "trigger": {
      "kind": "schedule",
      "scheduled_for": "2026-12-10T03:00:00.000Z"
    },
    "started_by": {
      "kind": "daemon"
    },
    "interval": {
      "start": "2026-12-09T03:00:00.000Z",
      "end": "2026-12-10T03:00:00.000Z"
    },
    "workflow_version": 7
  },
  "workflow_hash": "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
  "run_attempt": 1,
  "params": {
    "full_refresh": false,
    "limit": 250,
    "region": "eu"
  },
  "overridden": [
    "limit",
    "region"
  ],
  "vars": {
    "BUCKET": "exports",
    "PORTAL_API_URL": "https://portal.example/api"
  },
  "requests": [
    {
      "kind": "cancel",
      "by": {
        "kind": "user",
        "name": "alice"
      },
      "at": "2026-12-10T03:06:10.000Z"
    }
  ],
  "steps": [
    {
      "step": "fetch",
      "needs": [],
      "status": "failed",
      "invocation": {
        "command": "uv run fetch.py",
        "workdir": "/srv/pero/apps/tasks/portal",
        "machine": "etl-1",
        "env": {
          "PATH": "/usr/local/bin:/usr/bin:/bin",
          "PERO_RUN_ID": "2026-12-10T03-00-02Z_k7f2"
        }
      },
      "attempts": [
        {
          "number": 1,
          "started_at": "2026-12-10T03:00:03.000Z",
          "ended_at": "2026-12-10T03:07:10.500Z",
          "signal": 15,
          "reason": "stopped",
          "process": {
            "pid": 4242,
            "start": "linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8412345"
          }
        }
      ]
    },
    {
      "step": "load",
      "needs": [
        "fetch"
      ],
      "status": "not_run",
      "not_run": {
        "kind": "cancelled"
      },
      "attempts": []
    },
    {
      "step": "report",
      "needs": [
        "load"
      ],
      "status": "waiting",
      "attempts": []
    },
    {
      "step": "archive",
      "needs": [],
      "status": "success",
      "attempts": []
    },
    {
      "step": "always.0",
      "needs": [],
      "status": "success",
      "attempts": []
    }
  ]
}
```

`Ex3`, a `RunStartRequest` with the three parameters `full_refresh` → `true`, `limit` → `250` and `region` → `"eu"`. This and the following request examples are the text that `serde_json::to_string` writes:

```json
{"space":"team","workflow":"portal-export","params":{"full_refresh":true,"limit":250,"region":"eu"}}
```

`Ex4`, a `RunStartRequest` with no parameters:

```json
{"space":"team","workflow":"portal-export"}
```

`Ex5`, a `RunRerunRequest` from the step `load`:

```json
{"space":"team","workflow":"portal-export","run_id":"2026-12-10T03-00-02Z_k7f2","from_step":"load"}
```

`Ex6`, one text for four types: a `RunResumeRequest`, a `RunCancelRequest`, a `RunShowRequest` and a `RunRef`:

```json
{"space":"team","workflow":"portal-export","run_id":"2026-12-10T03-00-02Z_k7f2"}
```

`Ex7`, two `RunListRequest` values: the default, and one with the space, the workflow, `active` equal to `Some(true)`, `limit` 20 and `after` equal to the `RunRef` of `Ex6`:

```json
{}
```

```json
{"space":"team","workflow":"portal-export","active":true,"limit":20,"after":{"space":"team","workflow":"portal-export","run_id":"2026-12-10T03-00-02Z_k7f2"}}
```

`Ex8`, two `RunListResponse` values: one with no runs and no `next`, written as below; and one whose `runs` holds the summary of `Ex1` and whose `next` is the `RunRef` of `Ex6`, which is written as `{"runs":[`, the text that `serde_json::to_string` writes for `Ex1`, `],"next":`, the text of `Ex6` and `}`:

```json
{"runs":[]}
```

`Ex9`, two `RunLogRequest` values: one with the required members only and the step `fetch`; and one with `attempt` 2, `after` at the position 4096, `search` equal to `ERROR`, `limit` 100 and `max_bytes` 65 536:

```json
{"space":"team","workflow":"portal-export","run_id":"2026-12-10T03-00-02Z_k7f2","step":"fetch"}
```

```json
{"space":"team","workflow":"portal-export","run_id":"2026-12-10T03-00-02Z_k7f2","step":"fetch","attempt":2,"after":"4096","search":"ERROR","limit":100,"max_bytes":65536}
```

`Ex10`, a `RunLogResponse` for attempt 2 with two entries, written with `serde_json::to_string_pretty`: the note of a log whose middle of 1 048 576 bytes in 9000 entries was dropped after the first 45 bytes, and the line after it. The note takes 54 bytes in the file and the line 55, so a budget that took both has `bytes()` equal to 109:

```json
{
  "attempt": 2,
  "entries": [
    {
      "position": "45",
      "entry": {
        "kind": "gap",
        "at": "2026-12-10T03:07:40.000Z",
        "bytes": 1048576,
        "lines": 9000
      }
    },
    {
      "position": "1048621",
      "entry": {
        "kind": "line",
        "at": "2026-12-10T03:00:03.120Z",
        "stream": "err",
        "continued": false,
        "text": "ERROR portal answered 503"
      }
    }
  ],
  "next": "1048676",
  "more": false,
  "ended": true
}
```

`Ex11`, an `ErrorBody` with the code `NotFound`:

```json
{"error":{"code":"not_found","message":"the workflow portal-export does not exist in the space team"}}
```

`Ex12`, the `RunResponse` whose `run` is the summary of `Ex1`. It is written as `{"run":`, the text that `serde_json::to_string` writes for `Ex1`, and `}`.

The six addresses of statement V1, as run id, space and workflow, in the order that sorting with `list_order` gives:

| Run id | Space | Workflow |
| --- | --- | --- |
| `2026-12-11T03-00-02Z_aaaa` | `z` | `z` |
| `2026-12-10T03-00-02Z_k7f3` | `a` | `v` |
| `2026-12-10T03-00-02Z_k7f2` | `a` | `v` |
| `2026-12-10T03-00-02Z_k7f2` | `a` | `w` |
| `2026-12-10T03-00-02Z_k7f2` | `b` | `w` |
| `2025-01-01T00-00-00Z_zzzz` | `a` | `a` |

## 9. Dependencies

No new crate. The module uses `serde`, `serde_json`, `schemars` and `thiserror`, which `pero-contracts` already lists under `[dependencies]`; its manifest is not changed.

One feature is turned on in the workspace list: `float_roundtrip` of `serde_json` (decision D20, section 3). It adds no package, and `Cargo.lock` does not change.

The acceptance tests use `pero-contracts`, `serde`, `serde_json`, `schemars`, `jsonschema` and `toml`, which `tests/acceptance/Cargo.toml` already lists. They need no async runtime.

## 10. Files this task may touch

- `crates/pero-contracts/src/api/**`: the code and its unit tests.
- `Cargo.toml` at the root: the one line of section 3.
- `CLAUDE.md`: the two insertions of section 3.
- `tests/acceptance/tests/contracts_api/**`: the acceptance tests, written by the acceptance test author.
- `tasks/013-contracts-api/**` and the section `## 013-contracts-api` of `docs/open-questions.md`.

Nothing else. A change that another crate needs is a task of its own (section 11).

## 11. Split and notes for other tasks

### Split

The board line does not fit one pull request, so it becomes two tasks. The first row is this task. The second is new and is proposed to the main session; its own design decides whether it splits again.

| Id | Scope | Depends on | Later tasks of the build plan that depend on it |
| --- | --- | --- | --- |
| `013-contracts-api`, this task | In `pero-contracts`, folder `src/api/`: the frame of the API (the protocol, the table of commands, the error format, the functions that read a request and write and read an answer, `Caller` and `AccessLevel`, the interface `Handle<C>`) and the run group (start, rerun from a step, resume, cancel, list, show, the step log) | 011, 012, 015, as on the board | 016. By its types: 020 (the one command of the skeleton), 140 (`Caller`, `AccessLevel`, the level and the space of a command), 150 (the frame, and `RunBackend` for its stub engine), 151 (the run group), 152 and 153 (the run commands and their schemas), 160 (`route` and `read_only`), 161 (the run views and the log answer), 300. By the rules of section 7: 110, 111 and 112 (the run list and the log), 200, 203, 210 and 211 (the effects of the run commands) |
| `016-contracts-api-workflows-daemon`, an id suggestion | In `pero-contracts`, folder `src/api/`, on the frame of 013: the requests and answers of the workflow group (list, show with the parameter definitions and who accepted the version, the workflow schema, preflight check, apply with the optional base version and the clone path, delete, pause and resume of the schedule) and of the daemon group (load and pools with the spaces the caller sees and its level in each, reload, secret names, space variables); the commands appended to `COMMANDS`; the backend traits for the two groups; the rules for what these commands do, in the form of section 7 | 013 | By its types: 150 (it serves the two groups), 152 and 153 (their commands and schemas), 161 (the workflow pages), 300. By its rules: 210 (pause and resume of the schedule), 211 (load and pools), 220 (check), 221 (apply and delete), 222 (reload) |

Changes that the board needs, for the main session:

- A new row for 016, which depends on 013.
- 150 and 161 get 016 in “Depends on”: 150 serves the workflow and the daemon groups, and 161 shows workflows. 152 and 153 reach 016 through 151 and 150.
- 210 and 220 get 016 in “Depends on”: no task they depend on today leads to it. 211 reaches it through 210, 221 and 222 through 220, and 300 through 153.
- Nothing changes for 013 itself: 020 already names it, and every other task of the first row reaches it through 020. 020 and 151 do not need 016.

### How the frame takes the later waves

Nothing of this is built now. A token of the network port becomes a new variant of `Caller`, and the runner and the draft level new variants of `AccessLevel`. A run for a period, a run id given from outside and “with dependents” become optional members of `RunStartRequest`; until then Q9 rejects them. Statistics and the comparison of two runs become new commands. The same protocol serves the network port.

### Notes for existing tasks

The rules of section 7 are part of the contract; the notes only say which task keeps and tests which rule. The rest is advice from this design. The main session passes these notes on.

- 020: serve `run_start` with `route`, `decode_request`, `Handle<RunStartRequest>` and `encode_response`, and call it from the one CLI command with `command_path` and `decode_response`. S1 to S6 hold for what the skeleton serves. B1 to B3 need the two interfaces of 140, which do not exist when the skeleton is built, so the specification of 020 says what its backend does until then. The advice of this design: the backend lets in every caller that the file permissions of the socket let in, checks no level, and records as the actor the user that the platform module finds for the user id of the caller. That is not the access check: 300 replaces this backend, and no test of 020 relies on a caller being refused.
- 140: the one check function takes the identity, `request.space()` and `C::LEVEL`. B1 to B3 and B5 are its rules: a space in which the caller has no level is answered as `not_found`, with the same message as a space that does not exist, and `forbidden` is only for a level that is too low (decision D6). `AccessLevel` has a JSON form and can be read from the configuration with its three texts. The access crate also gives, for an identity, the spaces in which it has a level and the level in each: `run_list` without a space needs them (B9), and so do the commands of 016 whose `space()` is `None`. The message of B2 must be true of a space that does not exist and of one that the caller may not see.
- 150: S1 to S6, with tests on a real socket. The server is generic over `Handle<C>`; a `match` on `info.name` picks the command. The stub engine implements `RunBackend`. Nothing in the types keeps that `match` complete, so 150 owes a test that walks `COMMANDS` and finds an arm for every entry: no command of the table is answered as if the server did not know it.
- 151: the stub keeps B4 to B20 and the table of the run commands, and its tests cover every cell of that table: these are the tests that the clients are later built against.
- 152: a parameter given as text on the command line is turned into a `ParamValue` by the CLI, from the definitions that the show command of the workflow group returns (016). Which exit code an error code gives is for 152 to decide. `pero logs --follow` is B19 and B20. Answers are read strictly and the protocol carries no build version (A16): after the binary is replaced and before the daemon is restarted, a command fails with `ResponseError::Malformed` and the text of a `serde_json` error. The CLI then says that the daemon may be of another version than the client.
- 151 to 153: bytes that the mask of the wrapper holds back are not in the log until the stream goes on (015, statement F6.8). A prompt without a line feed that ends with the first letters of a secret value stays cut short for a follower until then, by fewer bytes than the longest secret value has.
- 153: one MCP tool per entry of `COMMANDS`: the name, the root `description` of the request schema as the description of the tool, and the request schema as its input schema.
- 160: `pero ui` forwards a request to the socket only when `route` finds the command and `read_only` is true, and answers `forbidden` itself otherwise: the dashboard is read-only in the first version.
- 161: the text of a log entry may hold control characters and terminal escape sequences (015, section 10). A note can come with a position below the one that was sent, and more than once.
- 110, 111: the run list of B9 to B11 is read from the run folders and the active run markers, newest first, without reading the whole history for one page. A `RunSummary` needs two documents, the run state and the run context, so the page is chosen from the names of the run folders alone, which sort by time, and only the runs of the page are read, with one run beyond them that decides `next`: at most 1 002 files for the largest page of 500 runs in a data root without foreign, unlisted and passed-over entries (114, statement HB3 and assumption A12; the number is of 021). Without `space`, the names of the folders of every workflow of every space the caller sees are merged by run id; when `active_only()` is true, the page is chosen from the active run markers.
- 112: B12 to B19. The limits are applied with `LogBudget`, so the store and the stub cannot differ in them.
  - Three tests that 112 owes to B13, B18 and B19 (015, design review 2, finding 2): a request whose file is replaced between two of its reads; a request for a file without its header, empty and with a part of the header; a request with a position taken before a drop of the middle.
  - B13 says what a missing file, a file without its header and a header that cannot be read give. What a line that `LogEntry::decode` refuses gives is left to 112 (015, section 10), with the advice that one damaged line should not fail a whole request. When 112 passes such a line over, the line is in no answer, and that is the one exception to B19; 112 records it in its specification.
- 200, 203, 210, 211: the effects of the table of the run commands. 203 decides when a run can be the base of a rerun and which parameter values the new run gets; 210 decides the interval of a manual run; 211 decides when the limit on parallel runs refuses a manual start, which is then `conflict`.
- 300: implements `Handle<C>` for every command by joining the access check, the state store and the engine, and keeps B1 to B8. Nothing in the types keeps one of the implementations from leaving out the check, so 300 puts every command through one guard, a single function that keeps B1 to B3 before the code of the command runs, and owes a test that walks `COMMANDS` twice with requests that name a space: with a caller that has no level in that space, which gives `not_found` for every command, and with a caller whose level there is below `info.level`, which gives `forbidden` for every command that needs more than `reader`. A command whose request names no space follows the rule that 016 writes.
- 016: four things for its design to settle.
  - One rule, in the form of B2 and B3, for a command whose `space()` is `None`: this task says what `LEVEL` means without a space only for `run_list`, in B9.
  - Whether a command of the daemon group reports the version of the daemon, so that a client can say why an answer does not read (A16, and the note for 152).
  - Three tasks will keep rules of 016 and do not reach it on the board: 111 (the list and the show command of the workflow group read what it stores), 131 (space variables) and 132 (secret names). Whether they need 016 in “Depends on” is checked there.
  - Its types follow the passage of section 3. The show command answers with `workflow::ParamDef`, which keeps its form inside an answer: `choices` is left out when it is empty.

## 12. Assumptions

Each is recorded in `docs/open-questions.md` under `## 013-contracts-api`. A20 to A22 were added after design review 1: they record decisions that section 7 already held, and change no rule. A3, A8 and A15 were reworded after the same review.

- A1. Every command is `POST /v1/<name>` with one JSON object as the body. There is no other method and nothing in the path or the query.
- A2. The task is split: the frame and the run group here, the workflow and the daemon groups in a proposed task 016.
- A3. An error is an HTTP status and a body with a code and a message. There are eleven codes. What a caller may not see is answered as `not_found`, with a message that is true of a space that does not exist and of one that the caller may not see. `ApiError` is a struct of a code and a message, and the `serde_json` error of a refused request becomes text in the message: this departs from the letter of the “Errors” decision of `CLAUDE.md`, which asks for error enums with the failing value in the fields and the cause as a source, because the error crosses the wire. `ResponseError`, which stays inside a process, follows the decision.
- A4. The engine side authenticates and authorizes. The server passes only the user id of the peer of the socket.
- A5. The contract names the least level of every command: `reader` for list, show and log, `member` for start, rerun, resume and cancel.
- A6. A run is named by its space, its workflow and its run id.
- A7. The run list is newest first, filtered by space, workflow and “not finished” only, with 50 runs in an answer unless the request asks for up to 500.
- A8. A run is shown through views built from the state documents, with the steps in the order of the workflow and the steps each one needs. The views hold the member types of the state documents as they are (`Attempt`, `Invocation`, `RunRequest`, `Trigger`, `Actor`). That is chosen knowingly: a change of one of these types in a later state format is then a change of the API, and the process id and the start text of the liveness check are part of an answer. With strict reading and clients of the same build (A16) it is acceptable in the first version.
- A9. One log command serves the tail, the search and following. A position needs the number of the attempt. The search is exact, within one entry; the note about a dropped middle is returned with a search too.
- A10. A log answer is limited to 200 entries and 262 144 bytes unless the request asks for up to 1000 entries and 1 048 576 bytes. Bytes are counted as in the log file, and the first entry is always returned.
- A11. A start request carries typed parameter values and the daemon converts no text. It has no interval. A rerun request carries no parameters.
- A12. A manual start or a rerun that the limit on parallel runs refuses is answered with `conflict`, and no run is created.
- A13. No command reads the audit trail. Who started a run is part of the run view; who accepted a workflow version goes to the show command of 016.
- A14. `serde_json` is built with `float_roundtrip` in the whole workspace.
- A15. A member that is a list, a set or a map is never wrapped in an `Option` and has one of two forms, named by the specification of its type: the optional form (it reads as empty when missing and is left out when empty) for what a person or an agent may leave out of a workflow file or a request; the required form (always written, and reading fails without it) for a member that must be named, such as `steps` of a workflow, and for the types that only Pero writes. `null` is an error in both. A type keeps its forms wherever it is used. Every other member that may be absent is an `Option`, so `active` of the run list request is an `Option<bool>`. The passage of section 3 records this in `CLAUDE.md`.
- A16. Requests and answers are read strictly, and the clients come from the same build as the daemon.
- A17. The workflow schema is served by a read-only command of the workflow group, `workflow_schema`, which 016 defines.
- A18. A request has at most 1 048 576 bytes, and a body of zero bytes is read as `{}`.
- A19. A message of an error built by this module has at most 512 characters.
- A20. A backend checks a request in a fixed order and answers with the first failure: who is calling, whether the caller sees the space, whether its level is high enough, whether what the request names exists, whether its values fit, whether the state allows the command (B5).
- A21. A cancel command for a run that already has a cancel request succeeds and records nothing new.
- A22. For the log command, the attempt 0, an attempt that the step does not have and a step that has not started are answered `not_found` (B12). A log file that is missing is an empty log while the attempt has not ended and `not_found` after it has ended (B13).
