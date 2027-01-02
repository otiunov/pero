//! Helpers shared by the test modules of this task: the conventions of `test-cases.md`.
//!
//! What a helper of this file never does: compare two messages as bytes, or compare a text
//! that only the model of the stub gives. A message that the bridge wrote is read with
//! `serde_json` and compared as a value, so the order of the members of an object is free
//! (specification, 5.2).

use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};
use std::error::Error;
use std::io::{self, BufRead, Cursor, Read, Write};
use std::path::Path;
use std::rc::Rc;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use pero_acceptance::{HttpAnswer, Sandbox, Served, http_request, t0, within};
use pero_api::cli::{VERSION, safe_text};
use pero_api::client::Client;
use pero_api::mcp::{McpArgs, McpError, mcp};
use pero_api::server::{Commands, Dispatch, Limits, SocketAccess};
use pero_api::stub::{Seed, Stub};
use pero_contracts::ManualClock;
use pero_contracts::api::{
    ApiError, COMMANDS, Caller, CommandInfo, ErrorBody, ErrorCode, ResponseError, command,
    command_path, encode_error,
};
use serde_json::{Map, Value, json};

// ---------------------------------------------------------------------------------------
// Texts of the specification
// ---------------------------------------------------------------------------------------

/// The member of `_meta` that makes a request modern (ER1).
pub const VERSION_KEY: &str = "io.modelcontextprotocol/protocolVersion";
/// The member of `_meta` that holds the capabilities of the client (ER2).
pub const CAPABILITIES_KEY: &str = "io.modelcontextprotocol/clientCapabilities";
/// The member of `_meta` of a modern result that holds `INFO` (5.3).
pub const SERVER_INFO_KEY: &str = "io.modelcontextprotocol/serverInfo";
/// The member of `_meta` of the acknowledgement that holds the `id` of the request (DI4).
pub const SUBSCRIPTION_KEY: &str = "io.modelcontextprotocol/subscriptionId";

/// `I`: the text of `INSTRUCTIONS` as section 5.3 of the specification has it, on one line.
pub const I: &str = "Pero runs workflows: YAML files whose steps are shell commands. Every tool is one command of the API of the local Pero daemon, and the daemon sees you as the operating system user that started this server. Call daemon_status first: it lists the spaces you may use, your level in each and how each is managed. workflow_apply and workflow_delete work only in a space that is managed through the API. Before you change a workflow, read it with workflow_show and send summary.accepted.version as base_version of workflow_apply, so that a change of somebody else is not overwritten unseen. A command that fails is a tool result with isError true that holds the answer of the daemon, an object with error.code and error.message; when no answer could be read, it holds one sentence that says why.";

/// A row of the table of errors (5.2): its code and its message.
#[derive(Debug, Clone, Copy)]
pub struct Row {
    pub code: i64,
    pub message: &'static str,
}

pub const E_PARSE: Row = Row {
    code: -32700,
    message: "Parse error",
};
pub const E_LONG: Row = Row {
    code: -32600,
    message: "Invalid Request: the message has more than 4194304 bytes",
};
pub const E_REQUEST: Row = Row {
    code: -32600,
    message: "Invalid Request",
};
pub const E_METHOD: Row = Row {
    code: -32601,
    message: "Method not found",
};
pub const E_PARAMS: Row = Row {
    code: -32602,
    message: "Invalid params: params must be an object",
};
pub const E_META: Row = Row {
    code: -32602,
    message: "Invalid params: _meta must be an object",
};
pub const E_VERSION_TYPE: Row = Row {
    code: -32602,
    message: "Invalid params: the protocol version must be a string",
};
pub const E_VERSION_MISSING: Row = Row {
    code: -32602,
    message: "Invalid params: the protocol version is missing",
};
pub const E_CAPABILITIES: Row = Row {
    code: -32602,
    message: "Invalid params: the client capabilities must be an object",
};
pub const E_CURSOR: Row = Row {
    code: -32602,
    message: "Invalid params: the cursor is not one of this server",
};
pub const E_NAME: Row = Row {
    code: -32602,
    message: "Invalid params: the name of the tool must be a string",
};
pub const E_ARGUMENTS: Row = Row {
    code: -32602,
    message: "Invalid params: arguments must be an object",
};
/// The code of `E_TOOL`; its message is `Unknown tool: ` and the name.
pub const E_TOOL_CODE: i64 = -32602;
/// The code and the message of `E_UNSUPPORTED`; the row has a member `data` too.
pub const E_UNSUPPORTED: Row = Row {
    code: -32022,
    message: "Unsupported protocol version",
};

/// `ONE`: a status with the one space `team`, folder-managed, in which the caller is a member.
pub const ONE: &str = r#"{"version":"0.9.0-test","steps":{"limit":8,"running":0,"waiting":0},"spaces":[{"space":"team","level":"member","managed_by":"folder","timezone":"UTC","schedules_on":true,"pools":{}}]}"#;

/// The version that `OTHER` names.
pub const OTHER_VERSION: &str = "9.9.9-other";

/// `OTHER`: a status of a daemon of another version.
pub const OTHER: &str = r#"{"version":"9.9.9-other","steps":{"limit":8,"running":0,"waiting":0},"spaces":[],"added_later":true}"#;

/// `SAME`: a status that names the version of this pero.
pub fn same() -> String {
    let version = serde_json::to_string(VERSION).unwrap();
    format!(r#"{{"version":{version},"steps":{{"limit":8,"running":0,"waiting":0}},"spaces":[]}}"#)
}

/// The message of the errors that the cases serve with `Canned::error`.
pub const REFUSED: &str = "the request was refused";

// ---------------------------------------------------------------------------------------
// Messages of a client
// ---------------------------------------------------------------------------------------

/// `VERS`: every revision, the newest first.
pub fn vers() -> Value {
    json!(["2026-07-28", "2025-11-25", "2025-06-18"])
}

/// `META`.
pub fn meta() -> Value {
    json!({ VERSION_KEY: "2026-07-28", CAPABILITIES_KEY: {} })
}

/// `META` with this value in the place of its version.
pub fn meta_version(version: Value) -> Value {
    json!({ VERSION_KEY: version, CAPABILITIES_KEY: {} })
}

/// `META` without the member of the capabilities.
pub fn meta_without_capabilities(version: &str) -> Value {
    json!({ VERSION_KEY: version })
}

/// `META` with this value in the place of its capabilities.
pub fn meta_capabilities(capabilities: Value) -> Value {
    json!({ VERSION_KEY: "2026-07-28", CAPABILITIES_KEY: capabilities })
}

/// The params with one more member, `_meta`.
#[track_caller]
pub fn with_meta(params: Value, meta: Value) -> Value {
    let Value::Object(mut members) = params else {
        panic!("the params of a request of a case are an object, not {params}");
    };
    members.insert("_meta".to_owned(), meta);
    Value::Object(members)
}

/// `req(id, method)`.
pub fn req(id: impl Into<Value>, method: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id.into(), "method": method })
}

/// `req(id, method, params)`.
pub fn req_with(id: impl Into<Value>, method: &str, params: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id.into(), "method": method, "params": params })
}

/// `mreq(id, method)`: the params are `{"_meta":META}`.
pub fn mreq(id: impl Into<Value>, method: &str) -> Value {
    req_with(id, method, json!({ "_meta": meta() }))
}

/// `mreq(id, method, params)`: `req` with one more member in `params`, `"_meta":META`.
#[track_caller]
pub fn mreq_with(id: impl Into<Value>, method: &str, params: Value) -> Value {
    req_with(id, method, with_meta(params, meta()))
}

/// `note(method)`.
pub fn note(method: &str) -> Value {
    json!({ "jsonrpc": "2.0", "method": method })
}

/// `note(method, params)`.
pub fn note_with(method: &str, params: Value) -> Value {
    json!({ "jsonrpc": "2.0", "method": method, "params": params })
}

/// `call(id, name)`.
pub fn call(id: impl Into<Value>, name: &str) -> Value {
    req_with(id, "tools/call", json!({ "name": name }))
}

/// `call(id, name, args)`.
pub fn call_with(id: impl Into<Value>, name: &str, args: Value) -> Value {
    req_with(id, "tools/call", json!({ "name": name, "arguments": args }))
}

/// `mcall(id, name, args)`.
pub fn mcall_with(id: impl Into<Value>, name: &str, args: Value) -> Value {
    mreq_with(id, "tools/call", json!({ "name": name, "arguments": args }))
}

// ---------------------------------------------------------------------------------------
// Messages of the bridge
// ---------------------------------------------------------------------------------------

/// `res(id, x)`.
pub fn res(id: impl Into<Value>, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id.into(), "result": result })
}

/// `err(id, E)`.
pub fn err(id: impl Into<Value>, row: Row) -> Value {
    json!({ "jsonrpc": "2.0", "id": id.into(), "error": { "code": row.code, "message": row.message } })
}

/// `err0(E)`: the same without the member `id`.
pub fn err0(row: Row) -> Value {
    json!({ "jsonrpc": "2.0", "error": { "code": row.code, "message": row.message } })
}

/// The error `E_TOOL` for this name as the message shows it (5.2).
pub fn unknown_tool(id: impl Into<Value>, shown: &str) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id.into(),
        "error": { "code": E_TOOL_CODE, "message": format!("Unknown tool: {shown}") },
    })
}

/// The error `E_UNSUPPORTED` with its member `data` for this version as it is shown (5.2).
pub fn unsupported(id: impl Into<Value>, requested: &str) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id.into(),
        "error": {
            "code": E_UNSUPPORTED.code,
            "message": E_UNSUPPORTED.message,
            "data": { "supported": vers(), "requested": requested },
        },
    })
}

/// `INFO`.
pub fn info() -> Value {
    json!({ "name": "pero", "version": VERSION })
}

/// `M(x)`: `x` with `resultType` and `_meta`.
#[track_caller]
pub fn m(result: Value) -> Value {
    let Value::Object(mut members) = result else {
        panic!("a result is an object, not {result}");
    };
    members.insert("resultType".to_owned(), json!("complete"));
    members.insert("_meta".to_owned(), json!({ SERVER_INFO_KEY: info() }));
    Value::Object(members)
}

/// The result of `server/discover` (5.3).
pub fn discovered() -> Value {
    m(json!({
        "supportedVersions": vers(),
        "capabilities": { "tools": {} },
        "instructions": I,
        "ttlMs": 300_000,
        "cacheScope": "public",
    }))
}

/// The result of `initialize` with this negotiated version (5.3).
pub fn initialized(negotiated: &str) -> Value {
    json!({
        "protocolVersion": negotiated,
        "capabilities": { "tools": {} },
        "serverInfo": info(),
        "instructions": I,
    })
}

/// `TOOLS`, computed from `COMMANDS` as 5.4 says.
pub fn tools() -> Value {
    let list = COMMANDS
        .iter()
        .map(|info| {
            let schema = serde_json::to_value((info.request_schema)()).unwrap();
            let mut tool = Map::new();
            tool.insert("name".to_owned(), json!(info.name));
            // TL3: a schema without a root description that is a string gives no member.
            if let Some(description) = schema.get("description").and_then(Value::as_str) {
                tool.insert("description".to_owned(), json!(description));
            }
            tool.insert("inputSchema".to_owned(), schema);
            tool.insert(
                "annotations".to_owned(),
                json!({ "readOnlyHint": info.read_only }),
            );
            Value::Object(tool)
        })
        .collect();
    Value::Array(list)
}

/// The legacy result of `tools/list`: the one member `tools`.
pub fn listed() -> Value {
    json!({ "tools": tools() })
}

/// The modern result of `tools/list`.
pub fn listed_modern() -> Value {
    m(json!({ "tools": tools(), "ttlMs": 300_000, "cacheScope": "public" }))
}

/// The JSON value of a body of a case, which must be one.
#[track_caller]
pub fn value_of(body: &str) -> Value {
    match serde_json::from_str(body) {
        Ok(value) => value,
        Err(error) => panic!("the body {body:?} of the case is no JSON: {error}"),
    }
}

/// `GOOD(body)`.
#[track_caller]
pub fn good(body: &str) -> Value {
    json!({
        "content": [{ "type": "text", "text": body }],
        "structuredContent": value_of(body),
        "isError": false,
    })
}

/// `BAD(body)`.
#[track_caller]
pub fn bad(body: &str) -> Value {
    json!({
        "content": [{ "type": "text", "text": body }],
        "structuredContent": value_of(body),
        "isError": true,
    })
}

/// `FAIL(text)`, with the text as the case gives it.
pub fn fail(text: &str) -> Value {
    json!({ "content": [{ "type": "text", "text": text }], "isError": true })
}

/// `NOTE` for this version of the daemon, before `S`.
pub fn note_text(daemon: &str) -> String {
    format!(
        "the daemon has the version {daemon} and this pero has the version {VERSION}, so the daemon has to be restarted"
    )
}

/// A tool result with the note of DV2: a second entry in `content` with this text.
#[track_caller]
pub fn noted(result: Value, text: &str) -> Value {
    let mut result = result;
    match result.get_mut("content").and_then(Value::as_array_mut) {
        Some(content) => content.push(json!({ "type": "text", "text": text })),
        None => panic!("a tool result has a list `content`: {result}"),
    }
    result
}

/// `ACK(id)`: the message of DI4.
pub fn ack(id: impl Into<Value>) -> Value {
    json!({
        "jsonrpc": "2.0",
        "method": "notifications/subscriptions/acknowledged",
        "params": { "_meta": { SUBSCRIPTION_KEY: id.into() }, "notifications": {} },
    })
}

/// `unread(name, status, body)`: `safe_text` of the text of `ResponseError::Malformed` for
/// the error of the read that the specification names: a map when the status is 200, an
/// `ErrorBody` otherwise. The read must fail.
#[track_caller]
pub fn unread(name: &str, status: u16, body: &[u8]) -> String {
    let Some(info) = command(name) else {
        panic!("{name} is no command");
    };
    let source = if status == 200 {
        serde_json::from_slice::<Map<String, Value>>(body).err()
    } else {
        serde_json::from_slice::<ErrorBody>(body).err()
    };
    let Some(source) = source else {
        panic!(
            "the body {:?} with the status {status} reads, and the case needs one that does not",
            String::from_utf8_lossy(body)
        );
    };
    let error = ResponseError::Malformed {
        command: info.name,
        status,
        source,
    };
    safe_text(&error.to_string())
}

/// Whether the character is unsafe (152, 5.4): a control character, one of the two separators
/// U+2028 and U+2029, or a character that reorders text.
pub fn is_unsafe(character: char) -> bool {
    matches!(
        character,
        '\u{0}'..='\u{1f}'
            | '\u{7f}'..='\u{9f}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202a}'..='\u{202e}'
            | '\u{2066}'..='\u{2069}'
    )
}

/// `L(e)`: the text of the error followed, for every source in turn, by `: ` and its text.
pub fn chain(error: &dyn Error) -> String {
    let mut text = error.to_string();
    let mut source = error.source();
    while let Some(cause) = source {
        text.push_str(": ");
        text.push_str(&cause.to_string());
        source = cause.source();
    }
    text
}

// ---------------------------------------------------------------------------------------
// Comparing two messages
// ---------------------------------------------------------------------------------------

/// The most characters of a value that a failure shows.
const SHOWN: usize = 600;

fn shown(value: &Value) -> String {
    let text = value.to_string();
    match text.char_indices().nth(SHOWN) {
        Some((end, _)) => format!("{}… ({} bytes)", &text[..end], text.len()),
        None => text,
    }
}

/// The first place where two values differ: its path, and what each value has there.
fn difference(path: &str, found: &Value, expected: &Value) -> Option<String> {
    match (found, expected) {
        (Value::Object(f), Value::Object(e)) => {
            for (name, value) in e {
                match f.get(name) {
                    Some(other) => {
                        if let Some(text) = difference(&format!("{path}.{name}"), other, value) {
                            return Some(text);
                        }
                    }
                    None => {
                        return Some(format!(
                            "{path} has no member {name:?}; expected there: {}",
                            shown(value)
                        ));
                    }
                }
            }
            f.iter()
                .find(|(name, _)| !e.contains_key(*name))
                .map(|(name, value)| {
                    format!(
                        "{path} has the member {name:?}, which is not expected: {}",
                        shown(value)
                    )
                })
        }
        (Value::Array(f), Value::Array(e)) => {
            if f.len() != e.len() {
                return Some(format!(
                    "{path} has {} entries and not {}: {}",
                    f.len(),
                    e.len(),
                    shown(found)
                ));
            }
            f.iter()
                .zip(e)
                .enumerate()
                .find_map(|(at, (f, e))| difference(&format!("{path}[{at}]"), f, e))
        }
        _ if found == expected => None,
        _ => Some(format!(
            "{path} is {} and not {}",
            shown(found),
            shown(expected)
        )),
    }
}

/// The two values are equal as JSON values. A failure names the first place where they
/// differ and not the whole values, which can have megabytes.
#[track_caller]
pub fn assert_same(found: &Value, expected: &Value, what: &str) {
    if found != expected {
        let place = difference("$", found, expected).unwrap_or_else(|| "nowhere".to_owned());
        panic!("{what}: {place}");
    }
}

// ---------------------------------------------------------------------------------------
// The writer and the readers of the target
// ---------------------------------------------------------------------------------------

/// One call of the writer of a case.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entry {
    /// A call of `write`, with its bytes.
    Write(Vec<u8>),
    /// A call of `flush`.
    Flush,
}

/// `out` of the test cases: a writer that keeps the bytes of every call of `write` as an
/// entry of its own and records every call of `flush` in the same list. Its clones share the
/// list, so an action of `Steps` can look at the writes so far.
#[derive(Clone, Default)]
pub struct Out {
    entries: Rc<RefCell<Vec<Entry>>>,
}

impl Out {
    pub fn new() -> Out {
        Out::default()
    }

    /// Every call so far, in its order.
    pub fn entries(&self) -> Vec<Entry> {
        self.entries.borrow().clone()
    }
}

impl Write for Out {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.entries.borrow_mut().push(Entry::Write(bytes.to_vec()));
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.entries.borrow_mut().push(Entry::Flush);
        Ok(())
    }
}

/// The number of calls of `write` in the list.
pub fn write_count(entries: &[Entry]) -> usize {
    entries
        .iter()
        .filter(|entry| matches!(entry, Entry::Write(_)))
        .count()
}

/// “Every write is clean”: the bytes of every write are UTF-8, end with a line feed, hold no
/// other line feed and no carriage return, read without the line feed as one JSON object
/// whose member `jsonrpc` is the string `2.0`, and are followed in the list by one `flush`
/// before the next write. Returns the objects in their order.
#[track_caller]
pub fn clean(entries: &[Entry]) -> Vec<Value> {
    let mut messages = Vec::new();
    let mut at = 0;
    while at < entries.len() {
        let Entry::Write(bytes) = &entries[at] else {
            // A flush that follows no write: nothing was written by it.
            at += 1;
            continue;
        };
        let number = messages.len() + 1;
        let text = match std::str::from_utf8(bytes) {
            Ok(text) => text,
            Err(error) => panic!("the write {number} is not UTF-8: {error}"),
        };
        let Some(line) = text.strip_suffix('\n') else {
            panic!(
                "the write {number} does not end with a line feed: {}",
                shown(&json!(text))
            );
        };
        assert!(
            !line.contains('\n') && !line.contains('\r'),
            "the write {number} holds a line feed or a carriage return inside its line: {}",
            shown(&json!(line))
        );
        let message: Value = match serde_json::from_str(line) {
            Ok(message) => message,
            Err(error) => panic!(
                "the write {number} is no JSON: {error}: {}",
                shown(&json!(line))
            ),
        };
        assert!(
            message.is_object(),
            "the write {number} is no JSON object: {}",
            shown(&message)
        );
        assert_eq!(
            message.get("jsonrpc"),
            Some(&json!("2.0")),
            "the write {number} has no member jsonrpc that is the string 2.0: {}",
            shown(&message)
        );
        let flushes = entries[at + 1..]
            .iter()
            .take_while(|entry| **entry == Entry::Flush)
            .count();
        assert_eq!(
            flushes,
            1,
            "the write {number} is followed by {flushes} calls of flush before the next write, and not by one: {}",
            shown(&message)
        );
        messages.push(message);
        at += 1 + flushes;
    }
    messages
}

/// What `bridge` gives: the result of the function and the list of the writer.
pub struct Talked {
    pub result: Result<(), McpError>,
    pub entries: Vec<Entry>,
}

impl Talked {
    /// The messages that were written, each checked to be a clean write.
    #[track_caller]
    pub fn messages(&self) -> Vec<Value> {
        clean(&self.entries)
    }

    /// The result is `Ok(())`.
    #[track_caller]
    pub fn assert_ok(&self) {
        if let Err(error) = &self.result {
            panic!("the bridge ended with an error: {}", chain(error));
        }
    }

    /// `Ok(())`, every write clean, and exactly this many writes. Returns the messages.
    #[track_caller]
    pub fn written(&self, count: usize) -> Vec<Value> {
        let messages = self.messages();
        self.assert_ok();
        assert_eq!(
            messages.len(),
            count,
            "the bridge wrote {} messages and not {count}: {}",
            messages.len(),
            shown(&Value::Array(messages.clone()))
        );
        messages
    }

    /// “Answers: `[a, b, …]`”: the result is `Ok(())`, there are exactly as many writes as
    /// values, every write is clean, and the k-th write, read as JSON, equals the k-th value.
    #[track_caller]
    pub fn assert_answers(&self, expected: &[Value]) {
        let messages = self.written(expected.len());
        for (at, (found, expected)) in messages.iter().zip(expected).enumerate() {
            assert_same(
                found,
                expected,
                &format!("the answer {} of the bridge", at + 1),
            );
        }
    }

    /// “Nothing is written”: `Ok(())` and no call of `write`.
    #[track_caller]
    pub fn assert_nothing_written(&self) {
        self.assert_ok();
        assert_eq!(
            write_count(&self.entries),
            0,
            "the bridge wrote: {:?}",
            self.messages()
        );
    }
}

/// One entry of `Steps`.
enum Step {
    Line(Vec<u8>),
    Action(Box<dyn FnOnce()>),
}

/// `Steps` of the test cases: a reader for a case that acts between two messages, a list of
/// lines and of actions.
///
/// Its `fill_buf` gives the unread rest of the current line, with its line feed. When nothing
/// is left of that line, it first runs the actions that stand before the next line, in their
/// order, and then takes that line; behind the last entry it gives an empty buffer. It answers
/// at once, from memory, and never blocks.
#[derive(Default)]
pub struct Steps {
    steps: VecDeque<Step>,
    line: Vec<u8>,
    read: usize,
}

impl Steps {
    pub fn new() -> Steps {
        Steps::default()
    }

    /// The next entry is this message as one line, followed by one line feed.
    #[must_use]
    pub fn line(mut self, message: &Value) -> Steps {
        let mut bytes = message.to_string().into_bytes();
        bytes.push(b'\n');
        self.steps.push_back(Step::Line(bytes));
        self
    }

    /// The next entry is this action.
    #[must_use]
    pub fn action(mut self, action: impl FnOnce() + 'static) -> Steps {
        self.steps.push_back(Step::Action(Box::new(action)));
        self
    }
}

impl BufRead for Steps {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        if self.read == self.line.len() {
            self.line.clear();
            self.read = 0;
            while let Some(step) = self.steps.pop_front() {
                match step {
                    Step::Action(action) => action(),
                    Step::Line(bytes) => {
                        self.line = bytes;
                        break;
                    }
                }
            }
        }
        Ok(&self.line[self.read..])
    }

    fn consume(&mut self, count: usize) {
        self.read = (self.read + count).min(self.line.len());
    }
}

impl Read for Steps {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        let rest = self.fill_buf()?;
        let count = rest.len().min(into.len());
        into[..count].copy_from_slice(&rest[..count]);
        self.consume(count);
        Ok(count)
    }
}

/// The bytes of these messages, each on one line and followed by one line feed.
pub fn lines(messages: &[Value]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for message in messages {
        bytes.extend_from_slice(message.to_string().as_bytes());
        bytes.push(b'\n');
    }
    bytes
}

/// Runs `pero_api::mcp::mcp(McpArgs {}, client, input, out)` inside `within` of the harness,
/// on the runtime of the test.
pub async fn run(
    client: &Client,
    input: &mut dyn BufRead,
    out: &mut dyn Write,
) -> Result<(), McpError> {
    within("the bridge", mcp(McpArgs {}, client, input, out)).await
}

/// `bridge(input)` with a writer that the case keeps a clone of.
pub async fn bridge_into(client: &Client, input: &mut dyn BufRead, out: &Out) -> Talked {
    let mut writer = out.clone();
    let result = run(client, input, &mut writer).await;
    Talked {
        result,
        entries: out.entries(),
    }
}

// ---------------------------------------------------------------------------------------
// `Canned`: a `Dispatch` of the target
// ---------------------------------------------------------------------------------------

#[derive(Default)]
struct CannedState {
    answers: BTreeMap<String, (u16, Vec<u8>)>,
    calls: Vec<(String, Vec<u8>)>,
}

/// `Canned` of the test cases: a `Dispatch` that answers a command with the status and the
/// body that the case gives, and records the name and the body of every request. Its clones
/// share one state. A command without an answer gets the error `internal` with the message
/// `nothing is canned for <name>`.
#[derive(Clone, Default)]
pub struct Canned {
    state: Arc<Mutex<CannedState>>,
}

impl Canned {
    pub fn new() -> Canned {
        Canned::default()
    }

    fn lock(&self) -> MutexGuard<'_, CannedState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Fixes the status and the body that every request of the command `name` gets.
    #[must_use]
    pub fn answer(self, name: &str, status: u16, body: impl Into<Vec<u8>>) -> Canned {
        self.lock()
            .answers
            .insert(name.to_owned(), (status, body.into()));
        self
    }

    /// `answer` with `encode_error(&ApiError::new(code, message))`.
    #[must_use]
    pub fn error(self, name: &str, code: ErrorCode, message: &str) -> Canned {
        let (status, body) = encode_error(&ApiError::new(code, message));
        self.answer(name, status, body)
    }

    /// The name and the body of every request so far, in their order.
    pub fn calls(&self) -> Vec<(String, Vec<u8>)> {
        self.lock().calls.clone()
    }
}

impl Dispatch for Canned {
    async fn dispatch(
        &self,
        command: &'static CommandInfo,
        _caller: &Caller,
        body: &[u8],
    ) -> (u16, Vec<u8>) {
        let mut state = self.lock();
        state.calls.push((command.name.to_owned(), body.to_vec()));
        match state.answers.get(command.name) {
            Some(answer) => answer.clone(),
            None => encode_error(&ApiError::new(
                ErrorCode::Internal,
                format!("nothing is canned for {}", command.name),
            )),
        }
    }
}

/// `B(code)`: the body of `encode_error(&ApiError::new(code, "the request was refused"))`.
pub fn refused(code: ErrorCode) -> String {
    let (_, body) = encode_error(&ApiError::new(code, REFUSED));
    String::from_utf8(body).unwrap()
}

// ---------------------------------------------------------------------------------------
// A socket of a sandbox, with or without a server of the test
// ---------------------------------------------------------------------------------------

/// A `Served` of the harness that serves a clone of this dispatch on the socket, with a clock
/// at `t0()`.
pub fn serve(socket: &Path, canned: &Canned) -> Served {
    let served_canned = canned.clone();
    Served::start(
        socket,
        SocketAccess::Owner,
        ManualClock::new(t0()),
        Limits::default(),
        move || served_canned,
    )
}

/// The socket of a sandbox with a client of it, and the server of the test when there is one.
pub struct On {
    // The server comes first: it is dropped, and with that told to stop, before the folder of
    // its socket goes.
    served: Option<Served>,
    /// The dispatch that is served, when it is a `Canned`.
    canned: Option<Canned>,
    /// `client` of the test cases: `Client::new(sb.socket())`.
    pub client: Client,
    /// `sb` of the test cases, made for its temporary folder and the path of its socket.
    pub sb: Sandbox,
}

/// `nobody()` of the test cases: a sandbox and a client of its socket, with nothing on it.
pub fn nobody() -> On {
    let sb = Sandbox::new();
    On {
        served: None,
        canned: None,
        client: Client::new(sb.socket()),
        sb,
    }
}

/// `canned(c)` of the test cases: a clone of the dispatch served on the socket of a new
/// sandbox, with a clock at `t0()`.
pub fn canned(canned: Canned) -> On {
    let sb = Sandbox::new();
    let served = serve(sb.socket(), &canned);
    On {
        served: Some(served),
        canned: Some(canned),
        client: Client::new(sb.socket()),
        sb,
    }
}

/// `stub(seed)` of the test cases: a clock at `t0()`, a stub of this seed, which must be
/// accepted, and `Commands::new(stub)` served on the socket of a new sandbox.
#[track_caller]
pub fn stub(seed: Seed) -> On {
    let sb = Sandbox::new();
    let clock = ManualClock::new(t0());
    let stub = match Stub::new(seed, Arc::new(clock.clone())) {
        Ok(stub) => stub,
        Err(error) => panic!("the seed is refused: {}", chain(&error)),
    };
    let served = Served::start(
        sb.socket(),
        SocketAccess::Owner,
        clock,
        Limits::default(),
        move || Commands::new(stub),
    );
    On {
        served: Some(served),
        canned: None,
        client: Client::new(sb.socket()),
        sb,
    }
}

impl On {
    /// `P`: the path of the socket of the case as a text.
    pub fn socket(&self) -> String {
        self.sb.socket().to_str().unwrap().to_owned()
    }

    /// `bridge(input)` of the test cases, with a writer of its own.
    pub async fn bridge(&self, input: &mut dyn BufRead) -> Talked {
        bridge_into(&self.client, input, &Out::new()).await
    }

    /// `bridge` with a `std::io::Cursor` over these bytes.
    pub async fn talk_bytes(&self, bytes: Vec<u8>) -> Talked {
        self.bridge(&mut Cursor::new(bytes)).await
    }

    /// `talk(lines)` of the test cases: `bridge` with a `std::io::Cursor` over the lines, each
    /// followed by one line feed.
    pub async fn talk(&self, messages: &[Value]) -> Talked {
        self.talk_bytes(lines(messages)).await
    }

    /// `direct(name, J)` of the test cases: the answer that the server of the case gives to
    /// one request of the test itself, `POST` of the command `name` with the body `J`.
    pub fn direct(&self, name: &str, body: &Value) -> HttpAnswer {
        http_request(
            self.sb.socket(),
            "POST",
            &command_path(name),
            &[],
            body.to_string().as_bytes(),
        )
    }

    /// The name and the body of every request that the served `Canned` got, in their order.
    #[track_caller]
    pub fn calls(&self) -> Vec<(String, Vec<u8>)> {
        match &self.canned {
            Some(canned) => canned.calls(),
            None => panic!("the requests are recorded only by a Canned"),
        }
    }

    /// “Requests: `[(name, J), …]`”: the served `Canned` has exactly these calls in this
    /// order, and each body, read as JSON, equals the value `J`. A body of zero bytes counts
    /// as `{}`.
    #[track_caller]
    pub fn assert_requests(&self, expected: &[(&str, Value)]) {
        let found: Vec<(String, Value)> = self
            .calls()
            .into_iter()
            .map(|(name, body)| {
                let body = if body.is_empty() {
                    b"{}".to_vec()
                } else {
                    body
                };
                match serde_json::from_slice::<Value>(&body) {
                    Ok(value) => (name, value),
                    Err(error) => panic!(
                        "the body {:?} of a request of {name} is no JSON: {error}",
                        String::from_utf8_lossy(&body)
                    ),
                }
            })
            .collect();
        let expected: Vec<(String, Value)> = expected
            .iter()
            .map(|(name, body)| ((*name).to_owned(), body.clone()))
            .collect();
        assert_eq!(found, expected, "the requests that the server got");
    }

    /// Stops the server of the case, when there is one: every case ends with it, so a server
    /// thread that has ended with a panic fails the case.
    pub fn stop(self) {
        if let Some(served) = self.served {
            served.stop();
        }
    }
}
