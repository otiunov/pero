//! The tools: one for every entry of the table of commands, and the call of one.
//!
//! Nothing here names a command. The list is made from the table, and a call is sent to the
//! path of the entry whose name was asked for.

use pero_contracts::api::{
    COMMANDS, CommandInfo, ErrorBody, ErrorCode, MAX_REQUEST_BYTES, ResponseError, STATUS_OK,
    command, command_path,
};
use serde_json::{Map, Value};

use super::message::{Fault, object, present};
use crate::cli::{VERSION, safe_text};
use crate::client::Client;

/// The list of the tools, in the order of the table.
///
/// The input schema of a tool is the request schema as `schemars` generated it, unchanged.
pub(crate) fn list() -> Result<Value, serde_json::Error> {
    COMMANDS.iter().map(tool).collect()
}

fn tool(info: &CommandInfo) -> Result<Value, serde_json::Error> {
    let schema = serde_json::to_value((info.request_schema)())?;
    let mut tool = object([("name", Value::from(info.name))]);
    if let Some(description) = schema.get("description").and_then(Value::as_str) {
        tool.insert("description".to_owned(), Value::from(description));
    }
    tool.insert("inputSchema".to_owned(), schema);
    tool.insert(
        "annotations".to_owned(),
        Value::Object(object([("readOnlyHint", Value::from(info.read_only))])),
    );
    Ok(Value::Object(tool))
}

/// The sentence for a daemon of another version than this pero.
pub(crate) fn note(daemon: &str) -> String {
    format!(
        "the daemon has the version {daemon} and this pero has the version {VERSION}, so the daemon has to be restarted"
    )
}

/// The sentence for arguments that are larger than a request of the API may be. It is the
/// sentence of `pero_contracts::api::decode_request` for such a body.
pub(crate) fn large(name: &str, bytes: usize) -> String {
    format!(
        "the request of {name} has {bytes} bytes, more than the {MAX_REQUEST_BYTES} that a request may have"
    )
}

/// The text of an error followed, for every source in turn, by `: ` and its text.
fn chain(error: &dyn std::error::Error) -> String {
    let mut text = error.to_string();
    let mut source = error.source();
    while let Some(cause) = source {
        text.push_str(": ");
        text.push_str(&cause.to_string());
        source = cause.source();
    }
    text
}

fn text_entry(text: &str) -> Value {
    Value::Object(object([
        ("type", Value::from("text")),
        ("text", Value::from(text)),
    ]))
}

/// A tool result that passes the answer of the daemon on: the body as it is, and its value.
fn passed(body: &[u8], value: Value, is_error: bool) -> Map<String, Value> {
    // A body that `serde_json` has read is UTF-8, so no character is replaced here.
    let text = String::from_utf8_lossy(body);
    object([
        ("content", Value::Array(vec![text_entry(&text)])),
        ("structuredContent", value),
        ("isError", Value::from(is_error)),
    ])
}

/// A tool result that holds one sentence of the bridge.
fn failed(sentence: &str) -> Map<String, Value> {
    object([
        (
            "content",
            Value::Array(vec![text_entry(&safe_text(sentence))]),
        ),
        ("isError", Value::from(true)),
    ])
}

/// Calls a tool. Once the name and the arguments have passed, the call ends with a tool
/// result, whatever happens after.
pub(crate) async fn call(
    client: &Client,
    params: Option<&Map<String, Value>>,
) -> Result<Map<String, Value>, Fault> {
    let Some(name) = present(params, "name").and_then(Value::as_str) else {
        return Err(Fault::name());
    };
    let Some(info) = command(name) else {
        return Err(Fault::tool(name));
    };
    let none = Map::new();
    let arguments = match present(params, "arguments") {
        None => &none,
        Some(Value::Object(arguments)) => arguments,
        Some(_) => return Err(Fault::arguments()),
    };
    // The arguments are not compared with the schema: the daemon reads them.
    let body = serde_json::to_vec(arguments).map_err(|_| Fault::internal())?;
    if body.len() > MAX_REQUEST_BYTES {
        return Ok(failed(&large(info.name, body.len())));
    }
    match client.post(&command_path(info.name), body).await {
        Ok((status, body)) => Ok(read(client, info, status, &body).await),
        Err(error) => Ok(failed(&chain(&error))),
    }
}

/// The tool result for an answer of the daemon.
///
/// A body with the status 200 is read as an object and not as the answer type of its command:
/// the bridge passes the JSON on, and a daemon of another build is told apart by its version
/// and not by a schema. Every other body is read as an `ErrorBody`.
async fn read(client: &Client, info: &CommandInfo, status: u16, body: &[u8]) -> Map<String, Value> {
    let unread = |source| ResponseError::Malformed {
        command: info.name,
        status,
        source,
    };
    let problem = if status == STATUS_OK {
        match serde_json::from_slice::<Map<String, Value>>(body) {
            Ok(value) => return passed(body, Value::Object(value), false),
            Err(source) => unread(source),
        }
    } else {
        match serde_json::from_slice::<ErrorBody>(body) {
            // The value is read from the body itself, so nothing is added to it or left out.
            Ok(error) => match serde_json::from_slice::<Value>(body) {
                Ok(value) => {
                    let result = passed(body, value, true);
                    return match error.error.code {
                        ErrorCode::UnknownCommand | ErrorCode::BadRequest => {
                            with_note(client, result).await
                        }
                        _ => result,
                    };
                }
                Err(source) => unread(source),
            },
            Err(source) => unread(source),
        }
    };
    with_note(client, failed(&problem.to_string())).await
}

/// Asks the version of the daemon once and, when it is another than the one of this pero,
/// adds the sentence that says so as a second entry of `content`.
async fn with_note(client: &Client, mut result: Map<String, Value>) -> Map<String, Value> {
    match client.daemon_version().await {
        Some(daemon) if daemon != VERSION => {
            if let Some(Value::Array(content)) = result.get_mut("content") {
                content.push(text_entry(&safe_text(&note(&daemon))));
            }
            result
        }
        Some(_) | None => result,
    }
}
